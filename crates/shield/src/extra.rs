//! Regras de rede que o adblock-rust não entende e descarta: `$popup`, `$denyallow=`
//! e `$to=`. São as que mais importam em sites de streaming e download (pop-ups e
//! scripts de terceiros trocados de domínio todo dia).
//!
//! Casador pequeno, indexado por domínio da página e pelo host do padrão.

use std::collections::HashMap;

use crate::ResourceKind;

/// Tipos de recurso como máscara de bits.
const POPUP: u16 = 1 << 11;

fn kind_bit(k: ResourceKind) -> u16 {
    1 << k as u16
}

/// Tudo, menos documento principal e pop-up (o padrão de uma regra sem tipo).
fn default_kinds() -> u16 {
    ((1 << 11) - 1) & !kind_bit(ResourceKind::Document)
}

#[derive(Debug, Clone)]
struct Rule {
    exception: bool,
    kinds: u16,
    /// Some(true) = só terceiros, Some(false) = só o próprio site.
    third_party: Option<bool>,
    domains: Vec<String>,
    not_domains: Vec<String>,
    /// Destinos (host da requisição).
    to: Vec<String>,
    not_to: Vec<String>,
    pattern: Pattern,
}

#[derive(Debug, Clone)]
struct Pattern {
    /// `||host` no começo: casa em fronteira de subdomínio.
    host_anchor: bool,
    start: bool,
    end: bool,
    /// Pedaços separados por `*`, em minúsculas (`^` = separador).
    parts: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Extra {
    rules: Vec<Rule>,
    by_domain: HashMap<String, Vec<u32>>,
    by_host: HashMap<String, Vec<u32>>,
    generic: Vec<u32>,
}

/// O host é `domain` ou subdomínio dele? Aceita `site.*` (qualquer terminação).
fn host_matches(host: &str, domain: &str) -> bool {
    if let Some(entity) = domain.strip_suffix(".*") {
        return suffixes(host).any(|s| s.split_once('.').is_some_and(|_| s.strip_prefix(entity).is_some_and(|r| r.starts_with('.') && r.matches('.').count() <= 2)));
    }
    host.strip_suffix(domain).is_some_and(|r| r.is_empty() || r.ends_with('.'))
}

/// "a.b.com" → "a.b.com", "b.com", "com".
fn suffixes(host: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(host), |h| h.split_once('.').map(|(_, r)| r))
}

fn is_sep(c: u8) -> bool {
    !(c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.' | b'%'))
}

/// Casa um pedaço (com `^`) em `url[at..]`; devolve onde termina.
fn part_at(url: &[u8], at: usize, part: &[u8]) -> Option<usize> {
    let mut i = at;
    for &p in part {
        match url.get(i) {
            Some(&c) if p == b'^' && is_sep(c) => i += 1,
            Some(&c) if p != b'^' && c == p => i += 1,
            None if p == b'^' => {} // `^` também casa com o fim do endereço
            _ => return None,
        }
    }
    Some(i)
}

impl Pattern {
    fn parse(text: &str) -> Option<Pattern> {
        if text.len() > 1 && text.starts_with('/') && text.ends_with('/') {
            return None; // expressão regular: fora do escopo deste casador
        }
        let mut t = text;
        let host_anchor = t.starts_with("||");
        let start = !host_anchor && t.starts_with('|');
        t = t.trim_start_matches('|');
        let end = t.ends_with('|');
        t = t.trim_end_matches('|');
        let parts = t.to_ascii_lowercase().split('*').map(str::to_string).collect();
        Some(Pattern { host_anchor, start, end, parts })
    }

    fn matches(&self, url: &str, host_at: usize, host: &str) -> bool {
        let u = url.as_bytes();
        let first = self.parts[0].as_bytes();
        let tail = |from: usize| -> bool {
            let mut at = from;
            for (n, p) in self.parts.iter().enumerate().skip(1) {
                let p = p.as_bytes();
                if p.is_empty() {
                    if n == self.parts.len() - 1 {
                        return true; // termina em `*`
                    }
                    continue;
                }
                let Some(e) = (at..=u.len()).find_map(|i| part_at(u, i, p)) else { return false };
                at = e;
            }
            !self.end || at == u.len() || self.parts.len() > 1 && u.ends_with(self.parts[self.parts.len() - 1].as_bytes())
        };
        if self.host_anchor {
            // Começos válidos: início do host e depois de cada ponto dele.
            let starts = std::iter::once(0).chain(host.bytes().enumerate().filter(|(_, c)| *c == b'.').map(|(i, _)| i + 1));
            return starts.map(|s| host_at + s).any(|s| part_at(u, s, first).is_some_and(tail));
        }
        if self.start {
            return part_at(u, 0, first).is_some_and(tail);
        }
        (0..=u.len()).any(|i| part_at(u, i, first).is_some_and(tail))
    }

    /// Host do padrão `||host...`, para o índice.
    fn index_host(&self) -> Option<&str> {
        let p = &self.parts[0];
        let end = p.find(['/', '^', '?', ':']).unwrap_or(p.len());
        // Sem terminador, "||ads.exemplo" pode ser só o começo de um host.
        (self.host_anchor && end < p.len() && p[..end].contains('.')).then(|| &p[..end])
    }
}

/// A regra precisa deste casador? (opções que o motor principal rejeita)
fn option_list(line: &str) -> Option<(&str, &str)> {
    let (pat, opts) = line.rsplit_once('$')?;
    let wanted = opts.split(',').any(|o| {
        matches!(o, "popup" | "popunder" | "all" | "document" | "doc") || o.starts_with("denyallow=") || o.starts_with("to=")
    });
    wanted.then_some((pat, opts))
}

fn parse(line: &str) -> Option<Rule> {
    if line.contains("##") || line.contains("#@#") || line.contains("#?#") || line.contains("#$#") {
        return None;
    }
    let (pat, opts) = option_list(line)?;
    let (pat, exception) = match pat.strip_prefix("@@") {
        Some(p) => (p, true),
        None => (pat, false),
    };
    let mut r = Rule {
        exception,
        kinds: 0,
        third_party: None,
        domains: vec![],
        not_domains: vec![],
        to: vec![],
        not_to: vec![],
        pattern: Pattern::parse(pat)?,
    };
    let mut excluded = 0u16;
    // O motor principal já trata a parte de rede; aqui só interessa o que ele perde.
    let mut needs_us = false;
    let split = |v: &str, yes: &mut Vec<String>, no: &mut Vec<String>| {
        for d in v.split('|').filter(|d| !d.is_empty()) {
            match d.strip_prefix('~') {
                Some(d) => no.push(d.to_ascii_lowercase()),
                None => yes.push(d.to_ascii_lowercase()),
            }
        }
    };
    for o in opts.split(',') {
        let (neg, name) = match o.strip_prefix('~') {
            Some(n) => (true, n),
            None => (false, o),
        };
        use ResourceKind as K;
        let bit = match name {
            "popup" | "popunder" => POPUP,
            "script" => kind_bit(K::Script),
            "image" => kind_bit(K::Image),
            "stylesheet" | "css" => kind_bit(K::Stylesheet),
            "font" => kind_bit(K::Font),
            "media" => kind_bit(K::Media),
            "xmlhttprequest" | "xhr" => kind_bit(K::Xhr),
            "subdocument" | "frame" => kind_bit(K::Subdocument),
            "websocket" => kind_bit(K::WebSocket),
            "ping" | "beacon" => kind_bit(K::Ping),
            "object" | "other" => kind_bit(K::Other),
            "document" | "doc" => kind_bit(K::Document) | POPUP,
            "all" => default_kinds() | kind_bit(K::Document) | POPUP,
            "third-party" | "3p" | "strict3p" => {
                r.third_party = Some(!neg);
                continue;
            }
            "first-party" | "1p" | "strict1p" => {
                r.third_party = Some(neg);
                continue;
            }
            "important" | "match-case" | "_" => continue,
            _ => {
                if let Some(v) = name.strip_prefix("domain=").or_else(|| name.strip_prefix("from=")) {
                    split(v, &mut r.domains, &mut r.not_domains);
                    continue;
                }
                if let Some(v) = name.strip_prefix("denyallow=") {
                    needs_us = true;
                    r.not_to.extend(v.split('|').map(str::to_ascii_lowercase));
                    continue;
                }
                if let Some(v) = name.strip_prefix("to=") {
                    needs_us = true;
                    split(v, &mut r.to, &mut r.not_to);
                    continue;
                }
                // `redirect=`, `csp=`, `header=`... : não dá para honrar, melhor ignorar a regra.
                return None;
            }
        };
        if neg {
            excluded |= bit;
        } else {
            r.kinds |= bit;
        }
    }
    if r.kinds == 0 {
        r.kinds = default_kinds() & !excluded;
    }
    if !needs_us {
        // Regra comum com `popup`/`document`: aqui só pop-ups e páginas inteiras (o motor
        // principal aplicaria qualquer `||host^` ao documento, o que é amplo demais).
        r.kinds &= POPUP | kind_bit(ResourceKind::Document);
    }
    // `*$popup` sem nenhuma restrição bloquearia tudo.
    let unbounded = r.pattern.parts.iter().all(|p| p.is_empty()) && r.domains.is_empty() && r.to.is_empty();
    (r.kinds != 0 && !unbounded).then_some(r)
}

/// Linhas que interessam a este casador (guardadas no cache, junto do motor compilado).
pub fn relevant_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().map(str::trim).filter(|l| parse(l).is_some())
}

/// Uma requisição já decomposta.
pub struct Target<'a> {
    /// Em minúsculas.
    pub url: &'a str,
    pub host: &'a str,
    pub page_host: &'a str,
    pub third_party: bool,
}

impl Extra {
    pub fn from_lines<'a>(lines: impl IntoIterator<Item = &'a str>) -> Extra {
        let mut x = Extra::default();
        for r in lines.into_iter().filter_map(parse) {
            let id = x.rules.len() as u32;
            if r.domains.is_empty() || r.domains.iter().any(|d| d.ends_with(".*")) {
                match r.pattern.index_host() {
                    Some(h) => x.by_host.entry(h.to_string()).or_default().push(id),
                    None => x.generic.push(id),
                }
            } else {
                for d in &r.domains {
                    x.by_domain.entry(d.clone()).or_default().push(id);
                }
            }
            x.rules.push(r);
        }
        x
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.rules.len()
    }

    fn hit(&self, t: &Target, bits: u16) -> bool {
        let host_at = t.url.find("://").map_or(0, |i| i + 3);
        let of = |map: &'_ HashMap<String, Vec<u32>>, h: &str| -> Vec<u32> { suffixes(h).filter_map(|s| map.get(s)).flatten().copied().collect() };
        let ids = of(&self.by_domain, t.page_host).into_iter().chain(of(&self.by_host, t.host)).chain(self.generic.iter().copied());
        let mut blocked = false;
        for id in ids {
            let r = &self.rules[id as usize];
            if r.kinds & bits == 0 || (blocked && !r.exception) {
                continue;
            }
            let ok = r.third_party.is_none_or(|tp| tp == t.third_party)
                && (r.domains.is_empty() || r.domains.iter().any(|d| host_matches(t.page_host, d)))
                && !r.not_domains.iter().any(|d| host_matches(t.page_host, d))
                && (r.to.is_empty() || r.to.iter().any(|d| host_matches(t.host, d)))
                && !r.not_to.iter().any(|d| host_matches(t.host, d))
                && r.pattern.matches(t.url, host_at, t.host);
            if ok {
                if r.exception {
                    return false;
                }
                blocked = true;
            }
        }
        blocked
    }

    pub fn blocks(&self, t: &Target, kind: ResourceKind) -> bool {
        self.hit(t, kind_bit(kind))
    }

    pub fn blocks_popup(&self, t: &Target) -> bool {
        self.hit(t, POPUP)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t<'a>(url: &'a str, page: &'a str) -> Target<'a> {
        let host = crate::host_of(url).unwrap();
        Target { url, host, page_host: page, third_party: !host_matches(host, page) && !host_matches(page, host) }
    }

    #[test]
    fn popup_rules() {
        let x = Extra::from_lines([
            "||popads.net^$popup",
            "@@||bom.com^$popup,domain=site.com",
            "||bom.com^$popup",
            "*$popup,3p,domain=filmes.com|series.*",
            "||cfd/file?ajk=$doc,popup",
            "||normal.com^$script", // sem popup: fica com o motor principal
            "*$popup",              // sem limite: ignorada
        ]);
        assert_eq!(x.len(), 5);
        assert!(x.blocks_popup(&t("https://www.popads.net/x", "qualquer.com")));
        assert!(!x.blocks_popup(&t("https://notpopads.net/x", "qualquer.com")));
        assert!(x.blocks_popup(&t("https://bom.com/", "outro.com")));
        assert!(!x.blocks_popup(&t("https://bom.com/", "site.com")), "exceção vence");
        assert!(x.blocks_popup(&t("https://anuncio.xyz/", "www.filmes.com")));
        assert!(x.blocks_popup(&t("https://anuncio.xyz/", "series.tv")));
        assert!(!x.blocks_popup(&t("https://filmes.com/ver", "filmes.com")), "mesmo site abre");
        assert!(x.blocks_popup(&t("https://abc.cfd/file?ajk=1", "q.com")));
        assert!(!x.blocks(&t("https://popads.net/a.js", "q.com"), ResourceKind::Script), "a rede fica com o motor principal");
    }

    #[test]
    fn denyallow_and_to() {
        let x = Extra::from_lines([
            "*$script,3p,denyallow=google.com|jsdelivr.net,domain=filmes.com",
            "/ad*.js|$script,3p,to=~br|~com",
        ]);
        let k = ResourceKind::Script;
        assert!(x.blocks(&t("https://xpto.click/a.js", "filmes.com"), k));
        assert!(!x.blocks(&t("https://cdn.jsdelivr.net/a.js", "filmes.com"), k));
        assert!(!x.blocks(&t("https://xpto.click/a.png", "filmes.com"), ResourceKind::Image));
        assert!(!x.blocks(&t("https://xpto.click/b.js", "outro.com"), k));
        assert!(x.blocks(&t("https://xpto.click/ads/1.js", "outro.com"), k));
        assert!(!x.blocks(&t("https://xpto.com/ads/1.js", "outro.com"), k));
        assert!(!x.blocks(&t("https://xpto.click/ads/1.js?v=2", "outro.com"), k), "`|` no fim");
    }

    #[test]
    fn entities_and_suffixes() {
        assert!(host_matches("www.site.com.br", "site.*"));
        assert!(host_matches("site.tv", "site.*"));
        assert!(!host_matches("meusite.tv", "site.*"));
        assert!(host_matches("a.b.com", "b.com"));
        assert!(!host_matches("ab.com", "b.com"));
    }
}
