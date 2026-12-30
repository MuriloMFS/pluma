//! Arquivos da pasta de dados, fora da thread da janela.
//!
//! O disco pode segurar um pedido por segundos (ponto de restauração do Windows, antivírus). Se a
//! thread da janela esperar por ele, o Pluma congela. Aqui uma thread só grava tudo em ordem e
//! confere se outra janela do Pluma mudou algum arquivo.
//!
//! Duas janelas editam os mesmos arquivos. Por isso uma gravação não troca o arquivo: ela aplica
//! o que a janela mudou desde o conteúdo que ela conhecia (`merge`) sobre o que está no disco.
//! Quando o resultado é diferente do que a janela tem, volta como `News::Changed`.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, SystemTime};

use serde_json::Value;

use crate::merge::merge;

/// Arquivos que mais de uma janela lê e grava.
pub const SHARED: [&str; 5] = ["settings.json", "bookmarks.json", "passwords.dat", "downloads.json", "history.json"];
/// De quanto em quanto tempo ver se outra janela mudou algo (e repetir o que falhou).
const LOOK_EVERY: Duration = Duration::from_secs(1);

enum Job {
    /// `seen`: até qual novidade a janela já tinha aplicado quando gerou este conteúdo.
    Write { name: &'static str, bytes: Vec<u8>, seq: u64, seen: u64 },
    Remove(&'static str),
    /// Quais destes caminhos não existem mais?
    Look(Vec<String>),
    Check,
    /// Responde quando tudo o que veio antes terminou. Falso = algo não foi gravado.
    Sync(Sender<bool>),
}

pub enum News {
    /// O conteúdo a usar: outra janela mudou o arquivo. (Senhas chegam já decifradas.)
    Changed { name: &'static str, bytes: Vec<u8>, number: u64, after: u64 },
    /// Não deu para gravar; a thread continua tentando. Avisa uma vez por falha.
    Failed { name: &'static str, error: String },
    Missing(HashSet<String>),
}

pub struct Disk {
    jobs: Sender<Job>,
    news: Receiver<News>,
    seq: u64,
    /// Por arquivo: nossa última gravação pedida e a última novidade aplicada.
    sent: HashMap<&'static str, u64>,
    seen: HashMap<&'static str, u64>,
}

impl Disk {
    /// `first`: o que a janela tem em memória de cada arquivo (JSON), ao abrir.
    /// `wake` avisa a janela de que há novidade na fila.
    pub fn start(dir: PathBuf, first: Vec<(&'static str, Value)>, wake: impl Fn() + Send + 'static) -> Self {
        let (jobs, inbox) = channel();
        let (out, news) = channel();
        std::thread::spawn(move || {
            let slow = std::env::var("PLUMA_TEST_DISK_MS").ok().and_then(|v| v.parse().ok()).map(Duration::from_millis);
            let files = SHARED.iter().map(|name| (*name, File::default())).collect();
            let mut w = Worker { lock: Lock::new(&dir), dir, out, wake, files, plain: HashMap::new(), failing: HashSet::new(), number: 0, slow };
            for (name, value) in first {
                let f = w.files.get_mut(name).expect("só arquivos compartilhados");
                (f.view, f.disk) = (value.clone(), value);
            }
            w.run(inbox)
        });
        Disk { jobs, news, seq: 0, sent: HashMap::new(), seen: HashMap::new() }
    }

    /// Põe na fila; volta na hora. O conteúdo é o que a janela tem agora, inteiro.
    pub fn write(&mut self, name: &'static str, bytes: Vec<u8>) {
        self.seq += 1;
        self.sent.insert(name, self.seq);
        let _ = self.jobs.send(Job::Write { name, bytes, seq: self.seq, seen: self.seen.get(name).copied().unwrap_or(0) });
    }

    pub fn remove(&self, name: &'static str) {
        let _ = self.jobs.send(Job::Remove(name));
    }

    pub fn look(&self, paths: Vec<String>) {
        let _ = self.jobs.send(Job::Look(paths));
    }

    pub fn check(&self) {
        let _ = self.jobs.send(Job::Check);
    }

    /// Espera a fila esvaziar (só ao fechar). Falso = o prazo acabou ou algo não foi gravado.
    pub fn sync(&self, limit: Duration) -> bool {
        let (tx, rx) = channel();
        self.jobs.send(Job::Sync(tx)).is_ok() && rx.recv_timeout(limit).unwrap_or(false)
    }

    pub fn next(&mut self) -> Option<News> {
        loop {
            let news = self.news.try_recv().ok()?;
            if let News::Changed { name, number, after, .. } = &news {
                // A janela mudou de novo depois disso: usar apagaria a mudança dela. A gravação
                // que está na fila vai trazer outra novidade, com as duas partes.
                if self.sent.get(name).is_some_and(|s| s > after) {
                    continue;
                }
                self.seen.insert(name, *number);
            }
            return Some(news);
        }
    }
}

/// Um arquivo compartilhado, visto pela thread do disco.
#[derive(Default)]
struct File {
    /// Data e conteúdo do que sabemos estar no disco.
    at: Option<SystemTime>,
    disk: Value,
    /// O que falta gravar (já com as duas partes).
    want: Option<Value>,
    /// O que a janela tinha em memória na última gravação ou novidade aplicada.
    view: Value,
    /// Novidades mandadas que ela ainda pode aplicar.
    offers: Vec<(u64, Value)>,
    /// Última gravação dela já considerada.
    seq: u64,
}

struct Worker<W> {
    dir: PathBuf,
    out: Sender<News>,
    wake: W,
    files: HashMap<&'static str, File>,
    /// Arquivos de uma janela só que ainda não foram gravados.
    plain: HashMap<&'static str, Vec<u8>>,
    failing: HashSet<&'static str>,
    number: u64,
    lock: Lock,
    slow: Option<Duration>,
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// Uma gravação seguida de outra do mesmo arquivo não precisa acontecer (a última tem tudo).
fn drop_superseded(jobs: Vec<Job>) -> Vec<Job> {
    let mut later = HashSet::new();
    let mut kept: Vec<Job> = jobs
        .into_iter()
        .rev()
        .filter(|j| match j {
            Job::Write { name, .. } => later.insert(*name),
            Job::Remove(_) | Job::Sync(_) => {
                later.clear();
                true
            }
            _ => true,
        })
        .collect();
    kept.reverse();
    kept
}

/// Lê o conteúdo já com todos os campos (arquivos de versões antigas podem não ter alguns).
#[cfg(not(test))]
fn decode(name: &str, bytes: &[u8]) -> Option<Value> {
    fn full<T: serde::de::DeserializeOwned + serde::Serialize>(bytes: &[u8]) -> Option<Value> {
        serde_json::to_value(serde_json::from_slice::<T>(bytes).ok()?).ok()
    }
    match name {
        "passwords.dat" => serde_json::to_value(crate::passwords::decode(bytes)?).ok(),
        "settings.json" => full::<crate::browser::Settings>(bytes),
        "bookmarks.json" => full::<crate::bookmarks::Bookmarks>(bytes),
        "downloads.json" => full::<Vec<crate::downloads::Item>>(bytes),
        "history.json" => full::<crate::history::History>(bytes),
        _ => serde_json::from_slice(bytes).ok(),
    }
}

#[cfg(test)]
fn decode(_: &str, bytes: &[u8]) -> Option<Value> {
    serde_json::from_slice(bytes).ok()
}

fn encode(name: &str, value: &Value) -> std::io::Result<Vec<u8>> {
    #[cfg(not(test))]
    if name == "passwords.dat" {
        return crate::passwords::encode(&serde_json::from_value(value.clone())?);
    }
    let _ = name;
    Ok(serde_json::to_vec(value)?)
}

impl<W: Fn()> Worker<W> {
    fn run(mut self, inbox: Receiver<Job>) {
        loop {
            let first = match inbox.recv_timeout(LOOK_EVERY) {
                Ok(job) => job,
                Err(RecvTimeoutError::Timeout) => Job::Check,
                Err(RecvTimeoutError::Disconnected) => return,
            };
            let mut batch = vec![first];
            batch.extend(inbox.try_iter());
            for job in drop_superseded(batch) {
                self.handle(job);
            }
        }
    }

    fn tell(&self, news: News) {
        if self.out.send(news).is_ok() {
            (self.wake)();
        }
    }

    fn handle(&mut self, job: Job) {
        // Só para testar: disco que demora (PLUMA_TEST_DISK_MS) em cada gravação ou conferida.
        if let Some(ms) = self.slow.filter(|_| !matches!(job, Job::Sync(_))) {
            std::thread::sleep(ms);
        }
        match job {
            Job::Check => {
                self.retry();
                for name in SHARED {
                    self.settle(name);
                }
            }
            Job::Write { name, bytes, seq, seen } => {
                let Some(f) = self.files.get_mut(name) else {
                    self.plain.insert(name, bytes);
                    return self.retry();
                };
                let Ok(mine) = serde_json::from_slice::<Value>(&bytes) else { return };
                // Se a janela aplicou uma novidade, é dela que o conteúdo partiu.
                if let Some(i) = f.offers.iter().rposition(|(n, _)| *n <= seen) {
                    f.view = f.offers.drain(..=i).next_back().expect("achado acima").1;
                }
                // As outras ela não usou nem vai usar (ver `Disk::next`).
                f.offers.clear();
                f.want = Some(merge(&f.view, &mine, f.want.as_ref().unwrap_or(&f.disk)));
                (f.view, f.seq) = (mine, seq);
                self.settle(name);
            }
            Job::Remove(name) => {
                self.plain.remove(name);
                let _ = std::fs::remove_file(self.dir.join(name));
            }
            Job::Look(paths) => {
                let gone = paths.into_iter().filter(|p| !Path::new(p).exists()).collect();
                self.tell(News::Missing(gone));
            }
            Job::Sync(done) => {
                // Última chance do que falhou (antivírus ou outro programa com o arquivo aberto).
                for _ in 0..20 {
                    self.retry();
                    for name in SHARED {
                        if self.files[name].want.is_some() {
                            self.settle(name);
                        }
                    }
                    if self.failing.is_empty() {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(150));
                }
                let _ = done.send(self.failing.is_empty());
            }
        }
    }

    /// Grava os arquivos de uma janela só que estiverem esperando.
    fn retry(&mut self) {
        for (name, bytes) in std::mem::take(&mut self.plain) {
            let result = self.put(name, &bytes);
            if !self.report(name, result) {
                self.plain.insert(name, bytes);
            }
        }
    }

    /// Avisa na primeira falha de uma série. Verdadeiro = gravou.
    fn report(&mut self, name: &'static str, result: std::io::Result<()>) -> bool {
        match result {
            Ok(()) => {
                self.failing.remove(name);
                true
            }
            Err(e) => {
                if self.failing.insert(name) {
                    self.tell(News::Failed { name, error: e.to_string() });
                }
                false
            }
        }
    }

    /// Junta o que está no disco com o que falta gravar, grava, e avisa a janela se ficou diferente.
    fn settle(&mut self, name: &'static str) {
        let path = self.dir.join(name);
        let now = modified(&path);
        if self.files[name].want.is_none() && (now.is_none() || now == self.files[name].at) {
            return;
        }
        // Entre ler e gravar, nenhuma outra janela mexe.
        let held = self.lock.hold();
        let at = modified(&path);
        let f = self.files.get_mut(name).expect("arquivo compartilhado");
        if at.is_some() && at != f.at {
            let bytes = match std::fs::read(&path) {
                Ok(b) => b,
                Err(e) => {
                    drop(held);
                    if self.files[name].want.is_some() {
                        self.report(name, Err(e));
                    }
                    return;
                }
            };
            match decode(name, &bytes) {
                Some(theirs) => {
                    if let Some(want) = f.want.take() {
                        f.want = Some(merge(&f.disk, &want, &theirs));
                    }
                    f.disk = theirs;
                }
                // Estragado: guarda uma cópia e fica com o que temos.
                None if !bytes.is_empty() => {
                    let _ = std::fs::copy(&path, self.dir.join(format!("{name}.estragado")));
                    let ours = std::mem::take(&mut f.disk);
                    f.want.get_or_insert(ours);
                }
                None => {}
            }
            f.at = at;
        }
        let mut result = None;
        if let Some(want) = f.want.clone() {
            if want == f.disk && at.is_some() {
                f.want = None;
                result = Some(Ok(()));
            } else {
                let r = encode(name, &want).and_then(|bytes| self.put(name, &bytes));
                let f = self.files.get_mut(name).expect("arquivo compartilhado");
                if r.is_ok() {
                    f.at = modified(&path);
                    f.want = None;
                    f.disk = want;
                }
                result = Some(r);
            }
        }
        drop(held);
        if let Some(r) = result {
            self.report(name, r);
        }
        let f = self.files.get_mut(name).expect("arquivo compartilhado");
        let current = f.want.as_ref().unwrap_or(&f.disk);
        if current != f.offers.last().map_or(&f.view, |(_, v)| v) {
            self.number += 1;
            let news = News::Changed { name, bytes: serde_json::to_vec(current).unwrap_or_default(), number: self.number, after: f.seq };
            let current = current.clone();
            f.offers.push((self.number, current));
            self.tell(news);
        }
    }

    /// Grava de forma atômica (arquivo temporário + renomear).
    fn put(&self, name: &str, bytes: &[u8]) -> std::io::Result<()> {
        let path = self.dir.join(name);
        // O número do processo evita que duas janelas usem o mesmo temporário.
        let tmp = self.dir.join(format!("{name}.{}.tmp", std::process::id()));
        std::fs::create_dir_all(&self.dir)?;
        std::fs::write(&tmp, bytes)?;
        let mut result = std::fs::rename(&tmp, &path);
        // Antivírus costuma segurar o arquivo por instantes.
        for _ in 0..4 {
            if result.is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(30));
            result = std::fs::rename(&tmp, &path);
        }
        if result.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        result
    }
}

/// Trava entre as janelas do Pluma que usam a mesma pasta. O Windows a solta se o processo morrer.
pub struct Lock(windows::Win32::Foundation::HANDLE);
unsafe impl Send for Lock {}

pub struct Held<'a>(&'a Lock, bool);

impl Lock {
    pub fn new(dir: &Path) -> Self {
        Self::named(dir, "arquivos")
    }

    pub fn named(dir: &Path, what: &str) -> Self {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf()).to_string_lossy().to_lowercase().hash(&mut h);
        let name: Vec<u16> = format!("Local\\Pluma-{what}-{:016x}", h.finish()).encode_utf16().chain(Some(0)).collect();
        Lock(unsafe { windows::Win32::System::Threading::CreateMutexW(None, false, windows::core::PCWSTR(name.as_ptr())) }.unwrap_or_default())
    }

    fn hold(&self) -> Held<'_> {
        self.hold_for(Duration::from_secs(20))
    }

    /// Espera no máximo `limit`; depois segue sem a trava (melhor arriscar que não gravar).
    pub fn hold_for(&self, limit: Duration) -> Held<'_> {
        use windows::Win32::Foundation::{WAIT_ABANDONED, WAIT_OBJECT_0};
        let r = unsafe { windows::Win32::System::Threading::WaitForSingleObject(self.0, limit.as_millis() as u32) };
        Held(self, r == WAIT_OBJECT_0 || r == WAIT_ABANDONED)
    }
}

impl Held<'_> {
    pub fn ok(&self) -> bool {
        self.1
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        unsafe {
            let _ = windows::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

impl Drop for Held<'_> {
    fn drop(&mut self) {
        if self.1 {
            unsafe {
                let _ = windows::Win32::System::Threading::ReleaseMutex(self.0 .0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const LIMIT: Duration = Duration::from_secs(20);

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pluma-disco-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Uma janela: a cópia dela em memória e a thread do disco.
    struct Window {
        disk: Disk,
        list: Vec<Value>,
        errors: usize,
    }

    impl Window {
        fn open(dir: &Path) -> Self {
            let list = read(dir);
            Window { disk: Disk::start(dir.to_path_buf(), vec![("bookmarks.json", json!(list))], || {}), list, errors: 0 }
        }
        fn save(&mut self) {
            self.disk.write("bookmarks.json", serde_json::to_vec(&self.list).unwrap());
        }
        fn add(&mut self, id: u64) {
            self.list.push(json!({ "id": id }));
            self.save();
        }
        fn listen(&mut self) {
            while let Some(n) = self.disk.next() {
                match n {
                    News::Changed { bytes, .. } => self.list = serde_json::from_slice(&bytes).unwrap(),
                    News::Failed { .. } => self.errors += 1,
                    News::Missing(_) => {}
                }
            }
        }
        fn settle(&mut self) {
            self.disk.check();
            self.disk.sync(LIMIT);
            self.listen();
        }
    }

    fn read(dir: &Path) -> Vec<Value> {
        std::fs::read(dir.join("bookmarks.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
    fn ids(v: &[Value]) -> Vec<u64> {
        let mut v: Vec<u64> = v.iter().map(|x| x["id"].as_u64().unwrap()).collect();
        v.sort();
        v
    }

    #[test]
    fn two_windows_editing_at_full_speed_lose_nothing() {
        let dir = temp("corrida");
        let (mut a, mut b) = (Window::open(&dir), Window::open(&dir));
        for i in 0..150 {
            a.add(i * 2 + 1);
            b.add(i * 2 + 2);
            if i % 3 == 0 {
                a.listen();
            }
            if i % 7 == 0 {
                b.listen();
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        for _ in 0..3 {
            a.settle();
            b.settle();
        }
        let all: Vec<u64> = (1..=300).collect();
        assert_eq!(ids(&read(&dir)), all, "arquivo");
        assert_eq!(ids(&a.list), all, "janela A");
        assert_eq!(ids(&b.list), all, "janela B");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "sem temporários esquecidos");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn what_one_window_clears_stays_cleared() {
        let dir = temp("limpar");
        let mut a = Window::open(&dir);
        for i in 1..=30 {
            a.add(i);
        }
        a.settle();
        let mut b = Window::open(&dir);
        a.add(31); // na fila, com a lista antiga inteira
        b.list.clear();
        b.save();
        for _ in 0..3 {
            a.settle();
            b.settle();
        }
        assert!(ids(&read(&dir)).iter().all(|id| *id == 31), "{:?}", ids(&read(&dir)));
        a.add(32);
        a.settle();
        assert!(ids(&read(&dir)).iter().all(|id| *id >= 31));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn failed_write_is_retried_by_itself() {
        let dir = temp("falha");
        std::fs::create_dir_all(dir.join("bookmarks.json").join("pasta")).unwrap();
        let mut w = Window::open(&dir);
        w.add(1);
        w.add(2);
        w.settle();
        assert_eq!(w.errors, 1, "avisa uma vez só");
        std::fs::remove_dir_all(dir.join("bookmarks.json")).unwrap();
        w.settle();
        assert_eq!(ids(&read(&dir)), [1, 2]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn damaged_file_keeps_a_copy_and_our_content() {
        let dir = temp("estragado");
        let mut w = Window::open(&dir);
        w.add(1);
        w.settle();
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(dir.join("bookmarks.json"), "{{{").unwrap();
        w.settle();
        assert_eq!(ids(&read(&dir)), [1]);
        assert!(dir.join("bookmarks.json.estragado").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn plain_files_last_write_wins_and_removal_is_in_order() {
        let dir = temp("ordem");
        let mut d = Disk::start(dir.clone(), vec![], || {});
        for i in 0..200 {
            d.write("session.json", format!("{i}").into_bytes());
        }
        assert!(d.sync(LIMIT));
        assert_eq!(std::fs::read_to_string(dir.join("session.json")).unwrap(), "199");
        d.remove("session.json");
        assert!(d.sync(LIMIT));
        assert!(!dir.join("session.json").exists());
        let _ = std::fs::remove_dir_all(dir);
    }
}
