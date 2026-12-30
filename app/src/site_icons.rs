//! Ícones dos sites (favicons) guardados por host, para mostrar o ícone real
//! na Nova aba, nos favoritos, nas sugestões e no seletor de buscadores.
//!
//! Origem do ícone, em ordem:
//! 1. a própria aba, quando o site é visitado (`GetFavicon`, sem requisição extra);
//! 2. para sites ainda não visitados (ex.: buscadores), `https://<host>/favicon.ico`,
//!    baixado uma vez numa thread de fundo e guardado.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Limite de hosts guardados (cada ícone ~1–6 KB em data URL).
const MAX_HOSTS: usize = 800;
/// Limite de ícones grandes (~5–40 KB cada).
const MAX_LARGE: usize = 60;
/// Ícone maior que isso não é ícone (página de erro, imagem enorme…).
const MAX_BYTES: usize = 200 * 1024;

/// Chave do host: minúsculas, sem "www." (pt.wikipedia.org fica como está).
pub fn host_key(url: &str) -> Option<String> {
    let rest = url.split_once("://").filter(|(s, _)| *s == "http" || *s == "https")?.1;
    let host = rest.split(['/', '?', '#']).next()?.rsplit('@').next()?.split(':').next()?.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
    (!host.is_empty() && host.contains('.')).then_some(host)
}

/// Tipo da imagem pelo conteúdo (não pela extensão): só aceita formatos de imagem.
pub fn sniff(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        Some("image/png")
    } else if bytes.starts_with(&[0, 0, 1, 0]) {
        Some("image/x-icon")
    } else if bytes.starts_with(b"GIF8") {
        Some("image/gif")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        // SVG em <img> não executa scripts; aceita só se começar como SVG de fato.
        let head = String::from_utf8_lossy(&bytes[..bytes.len().min(256)]).to_ascii_lowercase();
        let head = head.trim_start_matches('\u{feff}').trim_start();
        (head.starts_with("<svg") || (head.starts_with("<?xml") && head.contains("<svg"))).then_some("image/svg+xml")
    }
}

/// Converte bytes de imagem em data URL (None se não for imagem ou for grande demais).
pub fn to_data_url(bytes: &[u8]) -> Option<String> {
    if bytes.is_empty() || bytes.len() > MAX_BYTES {
        return None;
    }
    let mime = sniff(bytes)?;
    Some(format!("data:{mime};base64,{}", crate::views::base64(bytes)))
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct SiteIcons {
    pub icons: BTreeMap<String, String>,
    /// Versões grandes (≥ 64 px), só para os atalhos da Nova aba.
    #[serde(default)]
    pub large: BTreeMap<String, String>,
}

/// Um ícone a baixar: o primeiro endereço que devolver uma imagem serve.
#[derive(Debug, Clone)]
pub struct Job {
    pub host: String,
    pub urls: Vec<String>,
    pub large: bool,
}

impl Job {
    pub fn small(host: String) -> Job {
        Job { urls: vec![format!("https://{host}/favicon.ico")], host, large: false }
    }

    /// Endereços convencionais do ícone grande. A página indica o certo quando é visitada.
    pub fn large(host: String, page: &str) -> Job {
        let origin: String = page.splitn(4, '/').take(3).collect::<Vec<_>>().join("/");
        Job { urls: vec![format!("{origin}/apple-touch-icon.png"), format!("{origin}/apple-touch-icon-precomposed.png"), format!("{origin}/favicon.ico")], host, large: true }
    }
}

/// Largura de um PNG/GIF/JPEG não interessa aqui, só o piso: ícone pequeno não vira "grande".
fn is_large(bytes: &[u8]) -> bool {
    match sniff(bytes) {
        Some("image/png") => bytes.get(16..20).is_some_and(|w| u32::from_be_bytes([w[0], w[1], w[2], w[3]]) >= 60),
        Some("image/svg+xml" | "image/webp" | "image/jpeg") => true,
        // ICO com uma versão de 48 px ou mais (0 = 256).
        Some("image/x-icon") => (0..bytes.get(4).copied().unwrap_or(0) as usize).any(|i| bytes.get(6 + 16 * i).is_some_and(|w| *w == 0 || *w >= 48)),
        _ => false,
    }
}

impl SiteIcons {
    pub fn get_for_url(&self, url: &str) -> Option<&String> {
        self.icons.get(&host_key(url)?)
    }

    /// Guarda a versão grande. Cheio: sai um qualquer (volta a ser pedido se ainda for usado).
    pub fn set_large(&mut self, host: String, data_url: String) -> bool {
        if !data_url.starts_with("data:image/") || self.large.get(&host) == Some(&data_url) {
            return false;
        }
        if self.large.len() >= MAX_LARGE && !self.large.contains_key(&host) {
            self.large.pop_first();
        }
        self.large.insert(host, data_url);
        true
    }

    /// Guarda o ícone de um site. Devolve true se mudou algo.
    pub fn set(&mut self, host: String, data_url: String) -> bool {
        if !data_url.starts_with("data:image/") {
            return false;
        }
        if self.icons.get(&host) == Some(&data_url) {
            return false;
        }
        if !self.icons.contains_key(&host) && self.icons.len() >= MAX_HOSTS {
            return false;
        }
        self.icons.insert(host, data_url);
        true
    }
}

/// Baixa o ícone pedido (bloqueante: só na thread de fundo).
#[cfg(windows)]
pub fn fetch(job: &Job, tmp_dir: &std::path::Path) -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Com::Urlmon::URLDownloadToFileW;
    let _ = std::fs::create_dir_all(tmp_dir);
    let file = tmp_dir.join(format!("{}.part", job.host.replace(|c: char| !c.is_ascii_alphanumeric(), "_")));
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    job.urls.iter().find_map(|url| {
        let (u, f) = (wide(url), wide(&file.to_string_lossy()));
        let ok = unsafe { URLDownloadToFileW(None, PCWSTR(u.as_ptr()), PCWSTR(f.as_ptr()), 0, None) }.is_ok();
        let data = ok.then(|| std::fs::read(&file).ok()).flatten();
        let _ = std::fs::remove_file(&file);
        let data = data?;
        if job.large && !is_large(&data) {
            return None;
        }
        to_data_url(&data)
    })
}

#[cfg(not(windows))]
pub fn fetch(_job: &Job, _tmp_dir: &std::path::Path) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_keys() {
        assert_eq!(host_key("https://www.YouTube.com/watch?v=1").as_deref(), Some("youtube.com"));
        assert_eq!(host_key("https://pt.wikipedia.org/wiki/X").as_deref(), Some("pt.wikipedia.org"));
        assert_eq!(host_key("http://user@exemplo.com.br:8080/").as_deref(), Some("exemplo.com.br"));
        assert_eq!(host_key("pluma://settings"), None);
        assert_eq!(host_key("chrome-extension://abc/popup.html"), None);
        assert_eq!(host_key("https://localhost/"), None);
    }

    #[test]
    fn only_real_images_become_icons() {
        assert_eq!(sniff(&[0x89, b'P', b'N', b'G', 1, 2]), Some("image/png"));
        assert_eq!(sniff(&[0, 0, 1, 0, 1, 0]), Some("image/x-icon"));
        assert_eq!(sniff(b"<svg xmlns='x'></svg>"), Some("image/svg+xml"));
        assert_eq!(sniff(b"<!doctype html><html>404</html>"), None, "página de erro não é ícone");
        assert!(to_data_url(b"<html>").is_none());
        assert!(to_data_url(&vec![0x89; MAX_BYTES + 1]).is_none());
        assert!(to_data_url(&[0x89, b'P', b'N', b'G', 0]).unwrap().starts_with("data:image/png;base64,"));
    }

    #[test]
    fn large_icons_must_really_be_large() {
        let png = |w: u32| [&[0x89, b'P', b'N', b'G', 13, 10, 26, 10, 0, 0, 0, 13, b'I', b'H', b'D', b'R'][..], &w.to_be_bytes()].concat();
        assert!(is_large(&png(180)));
        assert!(!is_large(&png(32)));
        assert!(!is_large(b"<html>"));
        assert!(is_large(&[0, 0, 1, 0, 1, 0, 48, 48]) && !is_large(&[0, 0, 1, 0, 1, 0, 32, 32]));
        let j = Job::large("a.com".into(), "https://www.a.com/x/y?z");
        assert_eq!(j.urls[0], "https://www.a.com/apple-touch-icon.png");
        let mut s = SiteIcons::default();
        for i in 0..(MAX_LARGE + 5) {
            assert!(s.set_large(format!("h{i}.com"), "data:image/png;base64,AA".into()));
        }
        assert_eq!(s.large.len(), MAX_LARGE);
    }

    #[test]
    fn store_rejects_non_images_and_is_bounded() {
        let mut s = SiteIcons::default();
        assert!(!s.set("a.com".into(), "javascript:alert(1)".into()));
        assert!(s.set("a.com".into(), "data:image/png;base64,AA".into()));
        assert!(!s.set("a.com".into(), "data:image/png;base64,AA".into()), "sem mudança");
        assert_eq!(s.get_for_url("https://www.a.com/x").map(String::as_str), Some("data:image/png;base64,AA"));
        for i in 0..(MAX_HOSTS + 10) {
            s.set(format!("h{i}.com"), "data:image/png;base64,AA".into());
        }
        assert_eq!(s.icons.len(), MAX_HOSTS);
    }
}
