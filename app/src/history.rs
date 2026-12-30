//! Histórico de navegação local (nunca sai da máquina), pesquisável pela paleta.

use serde::{Deserialize, Serialize};

const MAX_ENTRIES: usize = 5_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub url: String,
    pub title: String,
    /// Segundos desde a época Unix da última visita.
    pub last_visit: u64,
    pub visits: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct History {
    pub entries: Vec<Entry>,
}

/// Um atalho da Nova aba.
#[derive(Debug, Clone, PartialEq)]
pub struct Site {
    /// Página inicial do site.
    pub url: String,
    pub host: String,
    pub name: String,
}

/// Páginas de passagem (login, consentimento): aparecem no histórico, mas ninguém quer voltar a elas.
fn is_stopover(host: &str) -> bool {
    let first = host.split('.').next().unwrap_or("");
    host.split('.').count() > 2 && matches!(first, "accounts" | "account" | "consent" | "login" | "auth" | "sso" | "id" | "signin" | "oauth")
}

/// Parte do host que identifica o site: "m.youtube.com" → "youtube", "www1.folha.uol.com.br" → "folha".
fn main_label(host: &str) -> &str {
    let parts: Vec<&str> = host.split('.').collect();
    let n = parts.len();
    // "com.br", "co.uk": segundo nível genérico conta como terminação.
    let tld = if n >= 3 && parts[n - 1].len() == 2 && matches!(parts[n - 2], "com" | "co" | "net" | "org" | "gov" | "edu" | "ac" | "jus" | "blog") { 2 } else { 1 };
    parts.get(n.saturating_sub(tld + 1)).copied().unwrap_or(host)
}

/// Nome do site: o pedaço do título que corresponde ao domínio ("Vídeo X - YouTube" → "YouTube");
/// sem isso, o próprio domínio.
fn site_name<'a>(host: &str, titles: impl Iterator<Item = &'a str>) -> String {
    let label = main_label(host);
    let squash = |s: &str| fold(s).chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    let want = squash(label);
    for title in titles {
        // Sequência de até 4 palavras que, juntas, formam o domínio: "Mercado Livre Brasil" → "Mercado Livre".
        let words: Vec<&str> = title.split(|c: char| c.is_whitespace() || ".|:,–—·•»()".contains(c)).filter(|w| !w.is_empty()).collect();
        for i in 0..words.len() {
            for j in i + 1..=(i + 4).min(words.len()) {
                let joined = words[i..j].join(" ");
                if squash(&joined) == want && words[i] != "-" && words[j - 1] != "-" {
                    return joined;
                }
            }
        }
    }
    // Subdomínio com significado: "docs.google.com" → "Google Docs" fica como "Docs – Google".
    let cap = |s: &str| {
        if s.chars().count() <= 4 && !s.chars().any(|c| "aeiou".contains(c)) {
            return s.to_uppercase(); // "hltv" → "HLTV"
        }
        let mut c = s.chars();
        c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    };
    let first = host.split('.').next().unwrap_or("");
    if first != label && !matches!(first, "www" | "m" | "web" | "app" | "pt" | "br") && !first.starts_with("www") && !host.starts_with(label) {
        return format!("{} {}", cap(label), cap(first));
    }
    cap(label)
}

/// Remove acentos comuns e passa para minúsculas (busca "acao" acha "ação").
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

fn worth_recording(url: &str) -> bool {
    (url.starts_with("http://") || url.starts_with("https://")) && url.len() <= 2048
}

impl History {
    /// Registra uma visita (ou atualiza o título de uma visita existente).
    pub fn visit(&mut self, url: &str, title: &str, now: u64) {
        if !worth_recording(url) {
            return;
        }
        if let Some(e) = self.entries.iter_mut().find(|e| e.url == url) {
            if now.saturating_sub(e.last_visit) > 30 {
                e.visits = e.visits.saturating_add(1);
            }
            e.last_visit = now;
            if !title.is_empty() {
                e.title = title.to_string();
            }
            return;
        }
        self.entries.push(Entry { url: url.to_string(), title: title.to_string(), last_visit: now, visits: 1 });
        if self.entries.len() > MAX_ENTRIES {
            // Remove as menos relevantes (antigas e pouco visitadas).
            self.entries.sort_by_key(|e| std::cmp::Reverse((e.last_visit / 86_400 + e.visits as u64 * 7, e.last_visit)));
            self.entries.truncate(MAX_ENTRIES * 9 / 10);
        }
    }

    /// Atualiza só o título (o título chega depois da navegação).
    pub fn set_title(&mut self, url: &str, title: &str) {
        if let Some(e) = self.entries.iter_mut().find(|e| e.url == url) {
            if !title.is_empty() {
                e.title = title.to_string();
            }
        }
    }

    /// Do mais novo para o mais antigo, com busca simples. Devolve também se há mais.
    pub fn recent(&self, query: &str, limit: usize) -> (Vec<&Entry>, bool) {
        let q = fold(query.trim());
        let terms: Vec<&str> = q.split_whitespace().collect();
        let matches = |e: &Entry| {
            let text = if terms.is_empty() { String::new() } else { format!("{} {}", fold(&e.title), fold(&e.url)) };
            terms.iter().all(|t| text.contains(t))
        };
        let mut v: Vec<&Entry> = self.entries.iter().filter(|e| matches(e)).collect();
        v.sort_by_key(|e| std::cmp::Reverse(e.last_visit));
        let more = v.len() > limit;
        v.truncate(limit);
        (v, more)
    }

    pub fn remove(&mut self, url: &str) {
        self.entries.retain(|e| e.url != url);
    }

    /// Apaga tudo de um site ("Esquecer este site").
    pub fn forget(&mut self, host: &str) {
        self.entries.retain(|e| crate::site_icons::host_key(&e.url).as_deref() != Some(host));
    }

    /// Apaga o que foi visitado desde `since` (0 = tudo).
    pub fn remove_since(&mut self, since: u64) {
        self.entries.retain(|e| e.last_visit < since);
    }

    /// Junta as páginas que **esta** janela visitou (`touched`) ao histórico lido do disco.
    pub fn merge(&mut self, mine: &History, touched: &std::collections::HashSet<String>) {
        for e in mine.entries.iter().filter(|e| touched.contains(&e.url)) {
            match self.entries.iter_mut().find(|x| x.url == e.url) {
                Some(x) => {
                    x.visits = x.visits.max(e.visits);
                    x.last_visit = x.last_visit.max(e.last_visit);
                    x.title.clone_from(&e.title);
                }
                None => self.entries.push(e.clone()),
            }
        }
    }

    /// Busca por título/URL. Pontua: começo do host > palavra no título > trecho; peso por frequência e recência.
    pub fn search(&self, query: &str, limit: usize, now: u64) -> Vec<&Entry> {
        let q = fold(query.trim());
        if q.is_empty() {
            return Vec::new();
        }
        let terms: Vec<&str> = q.split_whitespace().collect();
        let mut scored: Vec<(f64, &Entry)> = self
            .entries
            .iter()
            .filter_map(|e| {
                let title = fold(&e.title);
                let url = fold(&e.url);
                let host = url.split("://").nth(1).unwrap_or(&url).trim_start_matches("www.");
                let mut score = 0.0;
                for t in &terms {
                    let s = if host.starts_with(t) {
                        10.0
                    } else if title.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(t)) {
                        6.0
                    } else if title.contains(t) || url.contains(t) {
                        3.0
                    } else {
                        return None; // todos os termos precisam aparecer
                    };
                    score += s;
                }
                let age_days = now.saturating_sub(e.last_visit) as f64 / 86_400.0;
                let recency = 1.0 / (1.0 + age_days / 7.0);
                Some((score * (1.0 + (e.visits as f64).ln_1p()) * (0.5 + recency), e))
            })
            .collect();
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal).then(a.1.url.cmp(&b.1.url)));
        scored.into_iter().take(limit).map(|(_, e)| e).collect()
    }

    /// Sites para a Nova aba: os mais acessados **e** recentes ("frecency", como no Firefox),
    /// um por site. Cada site soma as visitas de todas as páginas dele; o atalho leva à
    /// página inicial do site, com o nome do site (e não o título da última página vista).
    pub fn top(&self, n: usize, now: u64, hidden: &std::collections::BTreeSet<String>) -> Vec<Site> {
        use std::collections::HashMap;
        let frecency = |e: &Entry| {
            let age_days = now.saturating_sub(e.last_visit) as f64 / 86_400.0;
            // Visitas pesam, mas decaem com o tempo: meia-vida de ~2 semanas.
            (1.0 + e.visits as f64) * 0.5f64.powf(age_days / 14.0)
        };
        let mut by_host: HashMap<String, (f64, Vec<&Entry>)> = HashMap::new();
        for e in &self.entries {
            let Some(host) = crate::site_icons::host_key(&e.url) else { continue };
            if hidden.contains(&host) || is_stopover(&host) {
                continue;
            }
            // Páginas de resultado de busca não são "sites favoritos".
            if e.url.contains("?q=") || e.url.contains("/search?") || e.url.contains("search_query=") {
                continue;
            }
            let slot = by_host.entry(host).or_default();
            slot.0 += frecency(e);
            slot.1.push(e);
        }
        let mut sites: Vec<(f64, u64, Site)> = by_host
            .into_iter()
            .map(|(host, (score, entries))| {
                let latest = entries.iter().max_by_key(|e| e.last_visit).expect("grupo nunca é vazio");
                let origin: String = latest.url.splitn(4, '/').take(3).collect::<Vec<_>>().join("/");
                let name = site_name(&host, entries.iter().map(|e| e.title.as_str()));
                (score, latest.last_visit, Site { url: format!("{origin}/"), host, name })
            })
            .collect();
        sites.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal).then(b.1.cmp(&a.1)).then(a.2.host.cmp(&b.2.host)));
        sites.into_iter().take(n).map(|(_, _, s)| s).collect()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_remove_and_merge_between_windows() {
        let mut h = History::default();
        h.visit("https://a.com/1", "Ação", 100);
        h.visit("https://b.com/", "B", 300);
        h.visit("https://a.com/2", "Dois", 200);
        assert_eq!(h.recent("", 2).0.iter().map(|e| e.title.as_str()).collect::<Vec<_>>(), ["B", "Dois"]);
        assert!(h.recent("", 2).1);
        assert_eq!(h.recent("acao a.com", 9).0.len(), 1);
        // Outra janela apagou b.com; esta visitou a.com/2 nesse meio tempo.
        let mut disk = h.clone();
        disk.remove("https://b.com/");
        disk.remove("https://a.com/2");
        disk.merge(&h, &["https://a.com/2".to_string()].into());
        assert_eq!(disk.entries.len(), 2);
        disk.remove_since(150);
        assert_eq!(disk.entries.len(), 1);
        disk.forget("a.com");
        assert!(disk.entries.is_empty());
    }


    const DAY: u64 = 86_400;

    #[test]
    fn records_only_web_urls_and_dedupes() {
        let mut h = History::default();
        h.visit("about:blank", "", 0);
        h.visit("file:///C:/x.pdf", "x", 0);
        h.visit("https://a.com/", "A", 100);
        h.visit("https://a.com/", "", 200); // visita repetida
        h.visit("https://a.com/", "A2", 210); // < 30 s: recarregar não conta como visita nova
        assert_eq!(h.entries.len(), 1);
        assert_eq!(h.entries[0].visits, 2);
        assert_eq!(h.entries[0].title, "A2");
        h.set_title("https://a.com/", "Título");
        assert_eq!(h.entries[0].title, "Título");
    }

    #[test]
    fn search_ranks_host_prefix_and_ignores_accents() {
        let mut h = History::default();
        h.visit("https://github.com/rust-lang/rust", "rust-lang/rust", 10 * DAY);
        h.visit("https://pt.wikipedia.org/wiki/Ação", "Ação – Wikipédia", 10 * DAY);
        h.visit("https://blog.exemplo.com/git", "Dicas de git", 10 * DAY);
        let r = h.search("git", 10, 10 * DAY);
        assert_eq!(r[0].url, "https://github.com/rust-lang/rust");
        assert_eq!(r.len(), 2);
        let r = h.search("acao", 10, 10 * DAY);
        assert_eq!(r.len(), 1);
        assert!(h.search("   ", 10, 0).is_empty());
        // Todos os termos precisam aparecer.
        assert_eq!(h.search("git dicas", 10, 10 * DAY).len(), 1);
        assert!(h.search("git xyz", 10, 10 * DAY).is_empty());
    }

    #[test]
    fn frequent_and_recent_rank_higher() {
        let mut h = History::default();
        h.visit("https://exemplo.com/velho", "exemplo velho", 0);
        h.visit("https://exemplo.com/novo", "exemplo novo", 100 * DAY);
        let r = h.search("exemplo", 2, 100 * DAY);
        assert_eq!(r[0].url, "https://exemplo.com/novo");
    }

    #[test]
    fn top_sites_one_per_host_by_visits() {
        let mut h = History::default();
        for i in 0..3 {
            h.visit("https://www.a.com/x", "A", i * 100);
        }
        h.visit("https://a.com/y", "A2", 1000);
        h.visit("https://b.com/", "B", 2000);
        h.visit("https://duckduckgo.com/?q=gatos", "gatos", 2000);
        let top: Vec<_> = h.top(5, 2000, &Default::default()).into_iter().map(|s| s.url).collect();
        assert_eq!(top, vec!["https://a.com/", "https://b.com/"], "busca não entra; um por site, sempre a página inicial");
        let hidden = ["a.com".to_string()].into();
        assert_eq!(h.top(5, 2000, &hidden).len(), 1, "site removido dos atalhos não volta");
    }

    #[test]
    fn site_names_come_from_the_site_not_the_last_page() {
        let name = |host: &str, title: &str| site_name(host, [title].into_iter());
        assert_eq!(name("youtube.com", "(3) Um vídeo qualquer - YouTube"), "YouTube");
        assert_eq!(name("google.com", "YouTube"), "Google");
        assert_eq!(name("hltv.org", "Final decidida ontem | HLTV.org"), "HLTV");
        assert_eq!(name("hltv.org", "x"), "HLTV");
        assert_eq!(name("mercadolivre.com.br", "Mercado Livre Brasil - Frete Grátis"), "Mercado Livre");
        assert_eq!(name("web.whatsapp.com", "(20) WhatsApp"), "WhatsApp");
        assert_eq!(name("docs.google.com", "Planilha"), "Google Docs");
        assert_eq!(name("g1.globo.com", "g1 - O portal"), "Globo G1");
        assert_eq!(name("folha.uol.com.br", "x"), "Uol Folha");
        assert!(is_stopover("accounts.google.com") && !is_stopover("google.com") && !is_stopover("id.com"));
    }

    #[test]
    fn top_sites_mix_frequency_and_recency() {
        let mut h = History::default();
        // Muito acessado, mas há 3 meses.
        for i in 0..10 {
            h.visit("https://antigo.com/", "Antigo", i * 60);
        }
        // Acessado 2 vezes, ontem e hoje.
        h.visit("https://recente.com/", "Recente", 90 * DAY);
        h.visit("https://recente.com/", "Recente", 91 * DAY);
        // Acessado 6 vezes nesta semana: lidera.
        for i in 0..6 {
            h.visit("https://favorito.com/", "Favorito", 85 * DAY + i * DAY);
        }
        let top: Vec<_> = h.top(3, 91 * DAY, &Default::default()).into_iter().map(|s| s.name).collect();
        assert_eq!(top, vec!["Favorito", "Recente", "Antigo"]);
    }

    #[test]
    fn is_bounded() {
        let mut h = History::default();
        for i in 0..(MAX_ENTRIES + 10) {
            h.visit(&format!("https://s{i}.com/"), "", i as u64);
        }
        assert!(h.entries.len() <= MAX_ENTRIES);
        // A mais recente sobrevive.
        assert!(h.entries.iter().any(|e| e.url == format!("https://s{}.com/", MAX_ENTRIES + 9)));
    }
}
