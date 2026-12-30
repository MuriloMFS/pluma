//! Senhas salvas: um cofre local, cifrado pela conta do Windows (DPAPI).
//!
//! O arquivo só abre neste computador e nesta conta de usuário. As senhas nunca vão para a
//! interface em lote: ela recebe sites e usuários, e cada senha só depois de o dono se identificar.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use serde::{Deserialize, Serialize};

const FILE: &str = "passwords.dat";
/// Campos de login são curtos; o resto é lixo (ou abuso) de página.
pub const MAX_FIELD: usize = 1_000;
const MAX_ITEMS: usize = 20_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Login {
    pub id: u64,
    /// "https://exemplo.com" (com porta, se não for a padrão).
    pub origin: String,
    pub user: String,
    pub password: String,
    /// Segundos Unix da última mudança e do último uso.
    #[serde(default)]
    pub changed: u64,
    #[serde(default)]
    pub used: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Vault {
    pub items: Vec<Login>,
    /// Sites em que o usuário escolheu "Nunca salvar".
    #[serde(default)]
    pub never: BTreeSet<String>,
    #[serde(default)]
    next: u64,
}

/// O que fazer com um login que a página acabou de enviar.
#[derive(Debug, PartialEq)]
pub enum Offer {
    Nothing,
    Save,
    /// Este usuário já existe com outra senha.
    Update(u64),
}

/// "https://Exemplo.com:443/login?x" → "https://exemplo.com". Só http/https.
pub fn origin_of(url: &str) -> Option<String> {
    let (scheme, rest) = url.trim().split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    let default_port = match scheme.as_str() {
        "https" => ":443",
        "http" => ":80",
        _ => return None,
    };
    let host = rest.split(['/', '?', '#']).next()?.rsplit('@').next()?.to_ascii_lowercase();
    let host = host.strip_suffix(default_port).unwrap_or(&host);
    (!host.is_empty() && !host.contains(char::is_whitespace)).then(|| format!("{scheme}://{host}"))
}

/// Um login salvo em `saved` pode ser usado em `page`? Só a mesma origem, com duas folgas
/// seguras: "www." e um login guardado em http que agora abre em https (nunca o contrário).
fn same_place(saved: &str, page: &str) -> bool {
    let bare = |o: &str| o.split_once("://").map(|(s, h)| (s.to_string(), h.strip_prefix("www.").unwrap_or(h).to_string()));
    match (bare(saved), bare(page)) {
        (Some((s1, h1)), Some((s2, h2))) => h1 == h2 && (s1 == s2 || (s1 == "http" && s2 == "https")),
        _ => false,
    }
}

impl Vault {
    /// Os mais usados por último primeiro.
    pub fn for_origin(&self, origin: &str) -> Vec<&Login> {
        let mut v: Vec<&Login> = self.items.iter().filter(|l| same_place(&l.origin, origin)).collect();
        v.sort_by_key(|l| std::cmp::Reverse(l.used.max(l.changed)));
        v
    }

    pub fn get(&self, id: u64) -> Option<&Login> {
        self.items.iter().find(|l| l.id == id)
    }

    /// O login pertence a esta página? (A página só recebe o que é dela.)
    pub fn usable(&self, id: u64, origin: &str) -> Option<&Login> {
        self.get(id).filter(|l| same_place(&l.origin, origin))
    }

    pub fn offer(&self, origin: &str, user: &str, password: &str) -> Offer {
        if password.is_empty() || password.len() > MAX_FIELD || user.len() > MAX_FIELD || self.never.contains(origin) {
            return Offer::Nothing;
        }
        let here = self.for_origin(origin);
        if here.iter().any(|l| l.password == password && (l.user == user || user.is_empty())) {
            return Offer::Nothing;
        }
        // Sem usuário na tela (troca de senha): se só há um login no site, é ele.
        let same = here.iter().find(|l| l.user == user).or_else(|| if user.is_empty() && here.len() == 1 { here.first() } else { None });
        same.map_or(Offer::Save, |l| Offer::Update(l.id))
    }

    /// Guarda (ou atualiza, se já houver esse usuário no site). Devolve o id.
    pub fn put(&mut self, origin: &str, user: &str, password: &str, now: u64) -> Option<u64> {
        let origin = origin_of(origin)?;
        if password.is_empty() || password.len() > MAX_FIELD || user.len() > MAX_FIELD {
            return None;
        }
        if let Some(l) = self.items.iter_mut().find(|l| l.user == user && same_place(&l.origin, &origin)) {
            if l.password != password {
                l.password = password.to_string();
                l.changed = now;
            }
            l.used = now;
            return Some(l.id);
        }
        if self.items.len() >= MAX_ITEMS {
            return None;
        }
        self.next = crate::merge::unique_id(self.next.max(self.items.iter().map(|l| l.id).max().unwrap_or(0)));
        self.items.push(Login { id: self.next, origin, user: user.to_string(), password: password.to_string(), changed: now, used: now });
        Some(self.next)
    }

    /// Edição pela tela de Senhas. `password` vazia = manter a atual.
    pub fn edit(&mut self, id: u64, user: &str, password: &str, now: u64) -> bool {
        let Some(l) = self.items.iter_mut().find(|l| l.id == id) else { return false };
        if user.len() > MAX_FIELD || password.len() > MAX_FIELD {
            return false;
        }
        l.user = user.to_string();
        if !password.is_empty() && l.password != password {
            l.password = password.to_string();
            l.changed = now;
        }
        true
    }

    pub fn remove(&mut self, id: u64) {
        self.items.retain(|l| l.id != id);
    }

    pub fn touch(&mut self, id: u64, now: u64) {
        if let Some(l) = self.items.iter_mut().find(|l| l.id == id) {
            l.used = now;
        }
    }

    /// Ids com senha repetida em outro site.
    pub fn reused(&self) -> BTreeSet<u64> {
        let mut by: HashMap<&str, Vec<&Login>> = HashMap::new();
        for l in &self.items {
            by.entry(&l.password).or_default().push(l);
        }
        by.into_values().filter(|v| v.iter().any(|l| l.origin != v[0].origin)).flatten().map(|l| l.id).collect()
    }

    /// Importa um CSV exportado por outro navegador ou gerenciador. Devolve (novos, atualizados);
    /// None se o arquivo não tiver as colunas de site e senha.
    pub fn import_csv(&mut self, text: &str, now: u64) -> Option<(usize, usize)> {
        let rows = parse_csv(text);
        let head: Vec<String> = rows.first()?.iter().map(|h| h.trim().trim_start_matches('\u{feff}').to_lowercase()).collect();
        let col = |names: &[&str]| names.iter().find_map(|n| head.iter().position(|h| h == n));
        let url = col(&["url", "login_uri", "website", "web site", "origin", "hostname", "site", "urls"])?;
        let pass = col(&["password", "login_password", "senha"])?;
        let user = col(&["username", "login_username", "user", "login", "email", "usuário", "usuario"]);
        let (mut new, mut updated) = (0, 0);
        for r in &rows[1..] {
            let cell = |i: usize| r.get(i).map_or("", String::as_str);
            let (u, p) = (user.map_or("", cell), cell(pass));
            let address = cell(url);
            let Some(origin) = origin_of(address).or_else(|| address.contains('.').then(|| origin_of(&format!("https://{address}"))).flatten()) else { continue };
            let before = self.items.iter().find(|l| l.user == u && same_place(&l.origin, &origin)).map(|l| l.password == p);
            if self.put(&origin, u, p, now).is_some() {
                match before {
                    None => new += 1,
                    Some(false) => updated += 1,
                    Some(true) => {}
                }
            }
        }
        Some((new, updated))
    }

    /// CSV no formato que Firefox, Chrome, Edge e gerenciadores importam.
    pub fn to_csv(&self) -> String {
        let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
        let mut out = String::from("url,username,password\r\n");
        for l in &self.items {
            out.push_str(&format!("{},{},{}\r\n", q(&l.origin), q(&l.user), q(&l.password)));
        }
        out
    }
}

/// CSV com aspas (RFC 4180); aceita vírgula ou ponto e vírgula.
fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let first = text.lines().next().unwrap_or("");
    let sep = if first.matches(';').count() > first.matches(',').count() { ';' } else { ',' };
    let (mut rows, mut row, mut cell, mut quoted) = (Vec::new(), Vec::new(), String::new(), false);
    let mut it = text.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '"' if quoted && it.peek() == Some(&'"') => {
                it.next();
                cell.push('"');
            }
            '"' if quoted => quoted = false,
            '"' if cell.is_empty() || cell == "\u{feff}" => quoted = true,
            c if c == sep && !quoted => row.push(std::mem::take(&mut cell)),
            '\r' if !quoted => {}
            '\n' if !quoted => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            c => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows.retain(|r| r.iter().any(|c| !c.is_empty()));
    rows
}

/// Curta, só números ou de uma lista óbvia.
pub fn is_weak(p: &str) -> bool {
    let kinds = [p.chars().any(char::is_lowercase), p.chars().any(char::is_uppercase), p.chars().any(|c| c.is_ascii_digit()), p.chars().any(|c| !c.is_alphanumeric())];
    let n = p.chars().count();
    let low = p.to_lowercase();
    n < 8 || kinds.iter().filter(|k| **k).count() < 2 || (n < 12 && ["senha", "password", "123456", "qwerty", "abc123"].iter().any(|w| low.contains(w)))
}

/// Senha forte: 18 caracteres sem os que se confundem (0/O, 1/l/I), com todos os tipos.
pub fn generate() -> String {
    const SETS: [&[u8]; 4] = [b"abcdefghijkmnopqrstuvwxyz", b"ABCDEFGHJKLMNPQRSTUVWXYZ", b"23456789", b"-_!@#%*+?"];
    let all: Vec<u8> = SETS.concat();
    loop {
        // Descarta bytes do fim da faixa: senão os primeiros caracteres sairiam mais vezes.
        let limit = 256 - 256 % all.len();
        let s: Vec<u8> = random(128).into_iter().filter(|b| (*b as usize) < limit).map(|b| all[b as usize % all.len()]).take(18).collect();
        if s.len() == 18 && SETS.iter().all(|set| s.iter().any(|c| set.contains(c))) && s[0].is_ascii_alphanumeric() {
            return String::from_utf8(s).expect("só ASCII");
        }
    }
}

#[cfg(windows)]
fn random(n: usize) -> Vec<u8> {
    use windows::Win32::Security::Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG};
    let mut b = vec![0u8; n];
    let r = unsafe { BCryptGenRandom(None, &mut b, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    assert!(r.is_ok(), "sem gerador de números aleatórios do sistema");
    b
}

/// O que veio do disco: `Locked` = o arquivo é de outra conta ou computador.
pub enum Loaded {
    Ok(Vault),
    Locked,
}

#[cfg(windows)]
mod dpapi {
    use windows::core::w;
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB};

    fn blob(d: &[u8]) -> CRYPT_INTEGER_BLOB {
        CRYPT_INTEGER_BLOB { cbData: d.len() as u32, pbData: d.as_ptr() as *mut u8 }
    }
    unsafe fn take(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(out.pbData as *mut _)));
        v
    }
    /// Amarra os dados ao Pluma: outro programa da mesma conta precisa saber disto para abrir.
    const ENTROPY: &[u8] = b"pluma/senhas/1";

    pub fn protect(d: &[u8]) -> Option<Vec<u8>> {
        let mut out = CRYPT_INTEGER_BLOB::default();
        unsafe { CryptProtectData(&blob(d), w!("Senhas do Pluma"), Some(&blob(ENTROPY)), None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out).ok().map(|_| take(out)) }
    }
    pub fn unprotect(d: &[u8]) -> Option<Vec<u8>> {
        let mut out = CRYPT_INTEGER_BLOB::default();
        unsafe { CryptUnprotectData(&blob(d), None, Some(&blob(ENTROPY)), None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out).ok().map(|_| take(out)) }
    }
}

#[cfg(windows)]
pub fn load(dir: &Path) -> Loaded {
    let Ok(bytes) = std::fs::read(dir.join(FILE)) else { return Loaded::Ok(Vault::default()) };
    match decode(&bytes) {
        Some(v) => Loaded::Ok(v),
        None => {
            // Guarda o arquivo: pode ser a pasta do Pluma copiada de outro computador.
            let mut to = dir.join("passwords.outra-conta.dat");
            for i in 2..100 {
                if !to.exists() {
                    break;
                }
                to = dir.join(format!("passwords.outra-conta-{i}.dat"));
            }
            let _ = std::fs::rename(dir.join(FILE), to);
            Loaded::Locked
        }
    }
}

/// Abre o conteúdo do arquivo. None = é de outra conta ou computador.
#[cfg(windows)]
pub fn decode(bytes: &[u8]) -> Option<Vault> {
    dpapi::unprotect(bytes).and_then(|b| serde_json::from_slice(&b).ok())
}

/// Conteúdo cifrado, pronto para gravar.
#[cfg(windows)]
pub fn encode(vault: &Vault) -> std::io::Result<Vec<u8>> {
    dpapi::protect(&serde_json::to_vec(vault)?).ok_or_else(|| std::io::Error::other("o Windows não cifrou os dados"))
}

#[cfg(all(windows, test))]
pub fn save(dir: &Path, vault: &Vault) -> std::io::Result<()> {
    let data = encode(vault)?;
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join("passwords.tmp");
    std::fs::write(&tmp, data)?;
    std::fs::rename(tmp, dir.join(FILE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origins() {
        assert_eq!(origin_of("https://Exemplo.com:443/login?x=1").as_deref(), Some("https://exemplo.com"));
        assert_eq!(origin_of("http://localhost:8080/a").as_deref(), Some("http://localhost:8080"));
        assert_eq!(origin_of("https://u:p@site.com/x").as_deref(), Some("https://site.com"));
        assert_eq!(origin_of("file:///c:/x.html"), None);
        assert_eq!(origin_of("android://abc@com.app/"), None);
    }

    #[test]
    fn only_the_same_site_gets_the_login() {
        let mut v = Vault::default();
        v.put("https://www.banco.com/entrar", "ana", "s1", 1).unwrap();
        let id = v.put("http://loja.com", "ana", "s2", 1).unwrap();
        assert_eq!(v.for_origin("https://banco.com").len(), 1);
        assert!(v.for_origin("https://banco.com.golpe.net").is_empty());
        assert!(v.for_origin("https://conta.banco.com").is_empty());
        assert!(v.for_origin("http://banco.com").is_empty(), "https guardado nunca vai para http");
        assert!(v.usable(id, "https://loja.com").is_some());
        assert!(v.usable(id, "https://banco.com").is_none());
    }

    #[test]
    fn offers_to_save_or_update() {
        let mut v = Vault::default();
        assert_eq!(v.offer("https://a.com", "ana", "x"), Offer::Save);
        let id = v.put("https://a.com", "ana", "x", 1).unwrap();
        assert_eq!(v.offer("https://a.com", "ana", "x"), Offer::Nothing);
        assert_eq!(v.offer("https://a.com", "ana", "y"), Offer::Update(id));
        assert_eq!(v.offer("https://a.com", "", "y"), Offer::Update(id));
        assert_eq!(v.offer("https://a.com", "bia", "y"), Offer::Save);
        v.never.insert("https://b.com".into());
        assert_eq!(v.offer("https://b.com", "ana", "x"), Offer::Nothing);
    }

    #[test]
    fn csv_from_other_browsers() {
        let mut v = Vault::default();
        let firefox = "\"url\",\"username\",\"password\",\"httpRealm\"\r\n\"https://a.com\",\"ana\",\"p,1\"\"x\",\r\n";
        assert_eq!(v.import_csv(firefox, 5), Some((1, 0)));
        assert_eq!(v.items[0].password, "p,1\"x");
        let chrome = "name,url,username,password,note\na.com,https://a.com/login,ana,nova,\nb,https://b.com/,bia,z,\n";
        assert_eq!(v.import_csv(chrome, 6), Some((1, 1)));
        let bitwarden = "folder,favorite,type,name,notes,fields,reprompt,login_uri,login_username,login_password,login_totp\n,,login,C,,,0,c.com,leo,w,\n";
        assert_eq!(v.import_csv(bitwarden, 7), Some((1, 0)));
        assert_eq!(v.import_csv("nome,idade\nx,1\n", 8), None);
        let mut again = Vault::default();
        assert_eq!(again.import_csv(&v.to_csv(), 9), Some((3, 0)));
        assert_eq!(again.items[0].password, "nova");
    }

    #[test]
    fn strong_and_weak() {
        let (a, b) = (generate(), generate());
        assert_eq!(a.len(), 18);
        assert_ne!(a, b);
        assert!(!is_weak(&a));
        assert!(is_weak("123456") && is_weak("gatinhos") && is_weak("Senha123"));
        assert!(!is_weak("correia-cavalo-9"));
    }

    #[test]
    fn saved_file_is_encrypted_and_opens_again() {
        let dir = std::env::temp_dir().join(format!("pluma-cofre-{}", std::process::id()));
        let mut v = Vault::default();
        v.put("https://a.com", "ana", "segredo-visivel", 1);
        save(&dir, &v).unwrap();
        let raw = std::fs::read(dir.join(FILE)).unwrap();
        assert!(!raw.windows(15).any(|w| w == b"segredo-visivel"));
        assert!(matches!(load(&dir), Loaded::Ok(x) if x == v));
        std::fs::write(dir.join(FILE), b"outra conta").unwrap();
        assert!(matches!(load(&dir), Loaded::Locked));
        assert!(dir.join("passwords.outra-conta.dat").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn reused_passwords() {
        let mut v = Vault::default();
        let a = v.put("https://a.com", "ana", "igual", 1).unwrap();
        let b = v.put("https://b.com", "ana", "igual", 1).unwrap();
        v.put("https://c.com", "ana", "outra", 1);
        assert_eq!(v.reused().into_iter().collect::<Vec<_>>(), vec![a, b]);
    }
}
