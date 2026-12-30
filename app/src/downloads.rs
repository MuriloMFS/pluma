//! Lista de downloads: os em andamento (objetos do motor) e os terminados (downloads.json).

use std::path::Path;

use serde::{Deserialize, Serialize};

const MAX_KEPT: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Active,
    Paused,
    Done,
    /// Interrompido pela rede ou pelo site.
    Failed,
    Canceled,
    /// O Windows ou o motor considerou o arquivo perigoso.
    Blocked,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: u64,
    pub url: String,
    pub path: String,
    pub state: State,
    #[serde(default)]
    pub received: i64,
    /// Negativo ou zero = o site não informou.
    #[serde(default)]
    pub total: i64,
    pub started: u64,
    #[serde(default)]
    pub can_resume: bool,
    /// Página em que o download começou (para "Ir para a página").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub page: String,
    /// Quando terminou, deu erro ou foi cancelado (segundos Unix); 0 = ainda não.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub ended: u64,
    /// De uma aba privada: não vai para o disco.
    #[serde(skip)]
    pub private: bool,
    /// Bytes por segundo, medidos na última atualização.
    #[serde(skip)]
    pub speed: f64,
    #[serde(skip)]
    pub measured: Option<(std::time::Instant, i64)>,
}

impl Item {
    pub fn new(id: u64, url: String, path: String, total: i64, started: u64, private: bool) -> Self {
        Item { id, url, path, state: State::Active, received: 0, total, started, can_resume: false, page: String::new(), ended: 0, private, speed: 0.0, measured: None }
    }

    pub fn name(&self) -> String {
        Path::new(&self.path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| self.path.clone())
    }

    pub fn running(&self) -> bool {
        matches!(self.state, State::Active | State::Paused)
    }

    /// Novo total recebido; a velocidade é uma média curta, para não ficar pulando.
    pub fn progress(&mut self, received: i64) {
        self.received = received;
        let now = std::time::Instant::now();
        match self.measured {
            Some((t, before)) if now.duration_since(t).as_millis() >= 500 => {
                let s = (received - before).max(0) as f64 / now.duration_since(t).as_secs_f64();
                self.speed = if self.speed > 0.0 { self.speed * 0.6 + s * 0.4 } else { s };
                self.measured = Some((now, received));
            }
            Some(_) => {}
            None => self.measured = Some((now, received)),
        }
    }
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

#[derive(Debug, Default)]
pub struct Downloads {
    pub items: Vec<Item>,
}

impl Downloads {
    pub fn load(dir: &Path) -> Self {
        Downloads { items: crate::storage::load_json(dir, "downloads.json").unwrap_or_default() }
    }

    /// Só os terminados e não privados: um download em andamento pertence à janela que o faz.
    pub fn finished(&self) -> Vec<Item> {
        let mut v: Vec<Item> = self.items.iter().filter(|d| !d.running() && !d.private).cloned().collect();
        v.sort_by_key(|d| std::cmp::Reverse(d.started));
        v.truncate(MAX_KEPT);
        v
    }

    /// Outra janela mudou o arquivo: troca os terminados pelos do disco e mantém os desta janela.
    pub fn refresh(&mut self, mut disk: Vec<Item>) {
        disk.extend(self.items.drain(..).filter(|d| d.running() || d.private));
        self.items = disk;
    }

    /// Id único também entre janelas (a hora vem na frente).
    pub fn next_id(&self, now: u64) -> u64 {
        (now * 1000 + std::process::id() as u64 % 1000).max(self.items.iter().map(|d| d.id + 1).max().unwrap_or(0))
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Item> {
        self.items.iter_mut().find(|d| d.id == id)
    }
}

/// Manda um arquivo para a Lixeira (dá para desfazer, ao contrário de apagar de vez).
#[cfg(windows)]
pub fn to_recycle_bin(path: &str) -> bool {
    use windows::Win32::UI::Shell::{SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE, SHFILEOPSTRUCTW};
    if !Path::new(path).is_file() {
        return false;
    }
    // Lista terminada por dois zeros.
    let from: Vec<u16> = path.encode_utf16().chain([0, 0]).collect();
    let mut op = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: windows::core::PCWSTR(from.as_ptr()),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT).0 as u16,
        ..Default::default()
    };
    unsafe { SHFileOperationW(&mut op) == 0 && !op.fAnyOperationsAborted.as_bool() && !Path::new(path).exists() }
}

#[cfg(not(windows))]
pub fn to_recycle_bin(path: &str) -> bool {
    std::fs::remove_file(path).is_ok()
}

/// Extensões que executam algo ao abrir: pedem confirmação, como nos outros navegadores.
pub fn runs_code(path: &str) -> bool {
    let ext = Path::new(path).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    ["exe", "msi", "msix", "appx", "bat", "cmd", "com", "scr", "ps1", "vbs", "js", "jse", "wsf", "hta", "jar", "reg", "lnk", "cpl", "msc", "iso", "img"].contains(&ext.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_finished_public_items() {
        let mut d = Downloads::default();
        for (i, (state, private)) in [(State::Done, false), (State::Active, false), (State::Done, true), (State::Failed, false)].into_iter().enumerate() {
            let mut it = Item::new(i as u64, "https://a.com/x".into(), format!("C:\\x\\f{i}.zip"), 10, i as u64, private);
            it.state = state;
            d.items.push(it);
        }
        assert_eq!(d.finished().iter().map(|x| x.id).collect::<Vec<_>>(), vec![3, 0]);
        assert_eq!(d.items[0].name(), "f0.zip");
        assert!(d.next_id(0) > 3);
        assert!(runs_code("C:\\a\\Setup.EXE") && !runs_code("foto.png"));
    }
}
