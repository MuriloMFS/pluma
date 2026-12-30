//! Pasta de dados, sessão e carregamento do shield em segundo plano.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::model::SessionFile;

/// De quanto em quanto tempo ver se alguma lista venceu (só olha a data dos arquivos).
const LISTS_CHECK: Duration = Duration::from_secs(3600);

/// Pasta de dados: `PLUMA_DATA_DIR` ou `pluma-data` ao lado do executável (modo portátil).
pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("PLUMA_DATA_DIR") {
        return PathBuf::from(dir);
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("pluma-data")
}

pub fn load_session(dir: &Path) -> Option<SessionFile> {
    let text = fs::read_to_string(dir.join("session.json")).ok()?;
    match serde_json::from_str(&text) {
        Ok(s) => Some(s),
        Err(e) => {
            // Guarda a sessão corrompida para diagnóstico em vez de sobrescrevê-la em silêncio.
            let _ = fs::rename(dir.join("session.json"), dir.join("session.corrupt.json"));
            eprintln!("sessão inválida: {e}");
            None
        }
    }
}

/// Abas da última vez que o Pluma foi usado (para "Restaurar sessão anterior").
pub const PREVIOUS: &str = "session.anterior.json";

/// Lê um JSON da pasta de dados (None se não existir ou estiver inválido).
pub fn load_json<T: serde::de::DeserializeOwned>(dir: &Path, name: &str) -> Option<T> {
    serde_json::from_slice(&fs::read(dir.join(name)).ok()?).ok()
}

/// Grava um JSON de forma atômica.
pub fn save_json<T: serde::Serialize>(dir: &Path, name: &str, value: &T) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{name}.tmp"));
    fs::write(&tmp, serde_json::to_vec(value)?)?;
    fs::rename(tmp, dir.join(name))
}

/// Segundos desde a época Unix.
pub fn unix_now() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

use shield::lists::List;

fn selected(ids: &[String]) -> impl Iterator<Item = &'static List> + '_ {
    shield::lists::CATALOG.iter().filter(move |l| ids.iter().any(|i| i == l.id))
}

fn list_file(dir: &Path, l: &List) -> PathBuf {
    dir.join(format!("{}.txt", l.id))
}

/// A cópia desta lista ainda está no prazo? (a data do arquivo é a do último download)
fn is_fresh(dir: &Path, l: &List) -> bool {
    fs::metadata(list_file(dir, l))
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_some_and(|age| age < Duration::from_secs(l.every_hours * 3600))
}

/// Quando as listas em uso foram baixadas pela última vez (segundos Unix; 0 = nunca).
fn lists_date(dir: &Path, ids: &[String]) -> u64 {
    selected(ids)
        .filter_map(|l| fs::metadata(list_file(dir, l)).and_then(|m| m.modified()).ok())
        .filter_map(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .max()
        .unwrap_or(0)
}

/// Baixa as listas vencidas (ou todas, com `force`). Verdadeiro se alguma mudou de conteúdo.
fn update_lists(dir: &Path, ids: &[String], force: bool) -> bool {
    let mut changed = false;
    for l in selected(ids).filter(|l| force || !is_fresh(dir, l)) {
        let path = list_file(dir, l);
        let before = fs::read(&path).ok();
        if !download(l.url, &path) {
            continue; // sem internet: fica a cópia antiga e tentamos de novo na próxima conferida
        }
        // O Windows pode entregar uma cópia guardada, com a data antiga: conta a de agora.
        if let Ok(f) = fs::File::options().write(true).open(&path) {
            let _ = f.set_modified(SystemTime::now());
        }
        changed |= fs::read(&path).ok() != before;
    }
    changed
}

#[cfg(windows)]
fn download(url: &str, dest: &Path) -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::System::Com::Urlmon::URLDownloadToFileW;
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let tmp = dest.with_extension("part");
    let (u, f) = (wide(url), wide(&tmp.to_string_lossy()));
    let ok = unsafe { URLDownloadToFileW(None, PCWSTR(u.as_ptr()), PCWSTR(f.as_ptr()), 0, None) }.is_ok();
    // Uma lista de verdade tem milhares de linhas; resposta minúscula = erro/página de bloqueio.
    let ok = ok && fs::metadata(&tmp).map(|m| m.len() > 10_000).unwrap_or(false);
    if ok {
        fs::rename(&tmp, dest).is_ok()
    } else {
        let _ = fs::remove_file(&tmp);
        false
    }
}

#[cfg(not(windows))]
fn download(_url: &str, _dest: &Path) -> bool {
    false
}

/// Pedidos à thread do bloqueador.
pub enum ShieldJob {
    /// Mudou a seleção de listas.
    Select(Vec<String>),
    /// "Atualizar agora".
    Update,
}

/// Motor novo pronto, com o que a interface mostra sobre ele.
pub struct ShieldUpdate {
    /// None = continua o mesmo motor (nenhuma lista mudou).
    pub shield: Option<shield::Shield>,
    /// Quando as listas foram baixadas (segundos Unix; 0 = só as regras embutidas).
    pub updated: u64,
    /// A thread ainda vai baixar/compilar listas mais novas.
    pub busy: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct EngineMeta {
    lists: Vec<String>,
    /// Versão do Pluma que compilou (regras embutidas e neutralizadores mudam com ela).
    version: String,
}

/// Identifica este executável: um Pluma novo recompila as listas na primeira abertura.
fn build_tag() -> String {
    let stamp = std::env::current_exe().and_then(fs::metadata).map(|m| m.len()).unwrap_or(0);
    format!("{}-{stamp}", env!("CARGO_PKG_VERSION"))
}

/// Laço da thread do bloqueador.
///
/// 1. Entrega na hora o motor em cache, mesmo vencido, ou só as regras embutidas: o navegador
///    nunca fica sem bloqueio esperando a rede.
/// 2. Baixa as listas vencidas (cada uma tem seu prazo) e, se alguma mudou, compila e entrega.
///    Com `refresh` falso (janela extra) e cache, quem atualiza é a janela principal.
/// 3. Fica esperando pedidos; confere os prazos a cada hora.
pub fn shield_worker(dir: &Path, mut ids: Vec<String>, jobs: std::sync::mpsc::Receiver<ShieldJob>, refresh: bool, mut send: impl FnMut(ShieldUpdate) -> bool) {
    let dir = dir.join("shield");
    let _ = fs::create_dir_all(&dir);
    // Formato de versões antigas.
    let _ = fs::remove_file(dir.join("engine.lists"));
    let meta: EngineMeta = load_json(&dir, "engine.json").unwrap_or_default();
    let cached = fs::read(dir.join("engine.dat")).ok().and_then(|b| shield::Shield::from_serialized(&b));
    let mine = refresh || cached.is_none();
    let mut rebuild = mine && (cached.is_none() || meta.lists != ids || meta.version != build_tag());
    let mut check = mine;
    let busy = rebuild || (mine && selected(&ids).any(|l| !is_fresh(&dir, l)));
    let first = match cached {
        Some(shield) => ShieldUpdate { shield: Some(shield), updated: lists_date(&dir, &ids), busy },
        None => ShieldUpdate { shield: Some(shield::Shield::builtin()), updated: 0, busy: true },
    };
    if !send(first) {
        return;
    }
    let mut force = false;
    loop {
        let changed = check && update_lists(&dir, &ids, force);
        let shield = if changed || rebuild { compile(&dir, &ids) } else { None };
        if (check || rebuild) && !send(ShieldUpdate { shield, updated: lists_date(&dir, &ids), busy: false }) {
            return;
        }
        (check, rebuild, force) = match jobs.recv_timeout(LISTS_CHECK) {
            Ok(ShieldJob::Select(new)) => {
                let changed = new != ids;
                ids = new;
                (true, changed, false)
            }
            Ok(ShieldJob::Update) => (true, false, true),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => (refresh && selected(&ids).any(|l| !is_fresh(&dir, l)), false, false),
            Err(_) => return,
        };
    }
}

/// Compila as listas que estão em disco e guarda o motor pronto. None = nada disponível.
fn compile(dir: &Path, ids: &[String]) -> Option<shield::Shield> {
    let mut sources = vec![shield::Source::builtin()];
    for l in selected(ids) {
        // Algumas listas trazem um ou outro byte fora de UTF-8.
        if let Ok(bytes) = fs::read(list_file(dir, l)) {
            sources.push(shield::Source { text: String::from_utf8_lossy(&bytes).into_owned(), trusted: l.trusted, hosts: l.hosts });
        }
    }
    if sources.len() == 1 && !ids.is_empty() {
        return None; // sem rede e sem cópia: continua com o que já estava valendo
    }
    let shield = shield::Shield::from_sources(&sources);
    let tmp = dir.join("engine.tmp");
    if fs::write(&tmp, shield.serialize_engine()).is_ok() && fs::rename(&tmp, dir.join("engine.dat")).is_ok() {
        let _ = save_json(dir, "engine.json", &EngineMeta { lists: ids.to_vec(), version: build_tag() });
    }
    Some(shield)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aged(dir: &Path, id: &str, hours: u64, text: &str) {
        let path = dir.join(format!("{id}.txt"));
        fs::write(&path, text).unwrap();
        fs::File::options().write(true).open(path).unwrap().set_modified(SystemTime::now() - Duration::from_secs(hours * 3600)).unwrap();
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pluma-teste-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn each_list_has_its_own_deadline() {
        let dir = temp("prazo");
        for id in ["ubo-quick", "ubo-filters", "easylist"] {
            aged(&dir, id, 7, "||x.com^");
        }
        let expired = |hours: u64| -> Vec<&str> {
            let ids: Vec<String> = ["ubo-quick", "ubo-filters", "easylist"].map(String::from).to_vec();
            for id in &ids {
                aged(&dir, id, hours, "||x.com^");
            }
            selected(&ids).filter(|l| !is_fresh(&dir, l)).map(|l| l.id).collect()
        };
        assert!(expired(5).is_empty());
        assert_eq!(expired(7), ["ubo-quick"], "as regras do YouTube vencem primeiro");
        assert_eq!(expired(25), ["ubo-filters", "ubo-quick"]);
        assert_eq!(expired(24 * 5).len(), 3);
        assert!(shield::lists::CATALOG.iter().all(|l| (6..=96).contains(&l.every_hours)));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn recompiling_does_not_make_old_lists_look_new() {
        let dir = temp("data");
        let ids = vec!["ubo-quick".to_string()];
        aged(&dir, "ubo-quick", 50, "||anuncio.example^");
        let before = lists_date(&dir, &ids);
        // Um Pluma novo recompila na primeira abertura: a data das listas não pode mudar.
        let shield = compile(&dir, &ids).unwrap();
        assert_eq!(shield.check("https://anuncio.example/a.js", "https://site.com/", shield::ResourceKind::Script), shield::Decision::Block);
        assert!(dir.join("engine.dat").exists());
        assert_eq!(lists_date(&dir, &ids), before);
        assert!(unix_now() - before > 49 * 3600);
        assert!(selected(&ids).any(|l| !is_fresh(&dir, l)), "continua vencida, e será baixada");
        let _ = fs::remove_dir_all(dir);
    }
}
