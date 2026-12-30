//! Interpretação do texto digitado na barra de endereço / paleta de comandos.

/// Prefixo de busca usado nos testes (o padrão real vem de `search::ENGINES`).
#[cfg(test)]
pub const DEFAULT_SEARCH: &str = "https://duckduckgo.com/?q=";

/// Converte o texto digitado em URL: endereço direto ou busca.
pub fn resolve(input: &str, search_prefix: &str) -> String {
    let text = input.trim();
    if text.is_empty() {
        return String::new();
    }
    let lower = text.to_ascii_lowercase();

    // Já tem esquema conhecido.
    for scheme in ["http://", "https://", "file://", "about:", "data:", "edge://", "view-source:"] {
        if lower.starts_with(scheme) {
            return text.to_string();
        }
    }
    // Caminho local do Windows (C:\...).
    let bytes = text.as_bytes();
    if bytes.len() > 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/') {
        return format!("file:///{}", text.replace('\\', "/"));
    }
    if !text.contains(char::is_whitespace) && looks_like_host(&lower) {
        let is_local = lower.starts_with("localhost")
            || lower.starts_with("127.")
            || lower.starts_with("[::1]")
            || lower.split(['/', ':']).next().is_some_and(|h| h.ends_with(".localhost") || h.ends_with(".test"));
        let scheme = if is_local { "http://" } else { "https://" };
        return format!("{scheme}{text}");
    }
    format!("{search_prefix}{}", encode_query(text))
}

fn looks_like_host(lower: &str) -> bool {
    let host_port = lower.split(['/', '?', '#']).next().unwrap_or("");
    let host = if host_port.starts_with('[') {
        return host_port.contains(']');
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    if host == "localhost" {
        return true;
    }
    // Porta precisa ser numérica, se houver.
    if let Some(port) = host_port.split(':').nth(1) {
        if port.is_empty() || !port.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
    }
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() < 2 || labels.iter().any(|l| l.is_empty()) {
        return false;
    }
    let valid_chars = labels
        .iter()
        .all(|l| l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || !c.is_ascii()));
    let tld = labels.last().unwrap();
    let all_numeric = labels.iter().all(|l| l.chars().all(|c| c.is_ascii_digit()));
    valid_chars && (all_numeric && labels.len() == 4 || tld.len() >= 2 && !tld.chars().all(|c| c.is_ascii_digit()))
}

/// Codifica o texto para uso em query string (application/x-www-form-urlencoded).
pub fn encode_query(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(s: &str) -> String {
        resolve(s, DEFAULT_SEARCH)
    }

    #[test]
    fn keeps_full_urls() {
        assert_eq!(r("https://exemplo.com/a b"), "https://exemplo.com/a b");
        assert_eq!(r("  HTTP://x.org "), "HTTP://x.org");
        assert_eq!(r("about:blank"), "about:blank");
    }

    #[test]
    fn adds_https_to_domains() {
        assert_eq!(r("exemplo.com.br"), "https://exemplo.com.br");
        assert_eq!(r("github.com/rust-lang/rust"), "https://github.com/rust-lang/rust");
        assert_eq!(r("sub.dominio.io:8443/x?y=1"), "https://sub.dominio.io:8443/x?y=1");
        assert_eq!(r("café.com.br"), "https://café.com.br");
    }

    #[test]
    fn local_hosts_use_http() {
        assert_eq!(r("localhost:3000"), "http://localhost:3000");
        assert_eq!(r("127.0.0.1:8080/api"), "http://127.0.0.1:8080/api");
        assert_eq!(r("app.localhost"), "http://app.localhost");
        assert_eq!(r("meusite.test/x"), "http://meusite.test/x");
    }

    #[test]
    fn local_paths_become_file_urls() {
        assert_eq!(r(r"C:\Users\x\doc.pdf"), "file:///C:/Users/x/doc.pdf");
    }

    #[test]
    fn everything_else_is_search() {
        assert_eq!(r("como fazer pão"), format!("{DEFAULT_SEARCH}como+fazer+p%C3%A3o"));
        assert_eq!(r("rust"), format!("{DEFAULT_SEARCH}rust"));
        assert_eq!(r("versão 1.2"), format!("{DEFAULT_SEARCH}vers%C3%A3o+1.2"));
        assert_eq!(r("1.5"), format!("{DEFAULT_SEARCH}1.5"));
        assert_eq!(r("a.b c"), format!("{DEFAULT_SEARCH}a.b+c"));
        assert_eq!(r("c++ & rust?"), format!("{DEFAULT_SEARCH}c%2B%2B+%26+rust%3F"));
        assert_eq!(r("host:porta"), format!("{DEFAULT_SEARCH}host%3Aporta"));
        assert_eq!(r(""), "");
    }
}
