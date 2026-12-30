//! Catálogo das listas de filtros e pré-processamento das diretivas `!#if`.
//!
//! As listas não são embutidas no binário (licenças próprias): são baixadas pelo
//! navegador em tempo de execução, direto dos endereços oficiais.

/// Uma lista do catálogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct List {
    /// Nome do arquivo em cache e identificador nas configurações.
    pub id: &'static str,
    pub name: &'static str,
    pub url: &'static str,
    /// Ligada de fábrica.
    pub default_on: bool,
    /// Pode usar neutralizadores `trusted-*` (só a equipe do uBlock Origin).
    pub trusted: bool,
    /// Arquivo no formato "hosts" (um domínio por linha).
    pub hosts: bool,
    /// Grupo mostrado nas configurações.
    pub group: Group,
    /// De quantas em quantas horas baixar de novo.
    pub every_hours: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Ads,
    Privacy,
    Security,
    Regional,
    Annoyances,
}

impl Group {
    pub fn id(self) -> &'static str {
        match self {
            Group::Ads => "ads",
            Group::Privacy => "privacy",
            Group::Security => "security",
            Group::Regional => "regional",
            Group::Annoyances => "annoyances",
        }
    }
}

const fn list(id: &'static str, name: &'static str, url: &'static str, group: Group) -> List {
    List { id, name, url, default_on: true, trusted: false, hosts: false, group, every_hours: 4 * 24 }
}

const fn ubo(id: &'static str, name: &'static str, url: &'static str, group: Group) -> List {
    List { trusted: true, every_hours: 24, ..list(id, name, url, group) }
}

pub const CATALOG: &[List] = &[
    list("easylist", "EasyList", "https://easylist.to/easylist/easylist.txt", Group::Ads),
    ubo("ubo-filters", "uBlock – anúncios", "https://ublockorigin.github.io/uAssetsCDN/filters/filters.min.txt", Group::Ads),
    // As regras do YouTube moram aqui e mudam várias vezes por semana.
    List { every_hours: 6, ..ubo("ubo-quick", "uBlock – correções rápidas", "https://ublockorigin.github.io/uAssetsCDN/filters/quick-fixes.min.txt", Group::Ads) },
    // Traz para o YouTube uma identidade de player a mais, para quando ele recusa o vídeo (erro 282054944).
    List { every_hours: 6, ..ubo("ubo-experimental", "uBlock – experimental (YouTube)", "https://ublockorigin.github.io/uAssetsCDN/filters/experimental.min.txt", Group::Ads) },
    ubo("ubo-unbreak", "uBlock – evita sites quebrados", "https://ublockorigin.github.io/uAssetsCDN/filters/unbreak.min.txt", Group::Ads),
    List { hosts: true, ..list("peter-lowe", "Peter Lowe – servidores de anúncios", "https://pgl.yoyo.org/adservers/serverlist.php?hostformat=hosts&showintro=0&mimetype=plaintext", Group::Ads) },
    list("easyprivacy", "EasyPrivacy", "https://easylist.to/easylist/easyprivacy.txt", Group::Privacy),
    ubo("ubo-privacy", "uBlock – privacidade", "https://ublockorigin.github.io/uAssetsCDN/filters/privacy.min.txt", Group::Privacy),
    ubo("ubo-badware", "uBlock – sites maliciosos", "https://ublockorigin.github.io/uAssetsCDN/filters/badware.min.txt", Group::Security),
    list("adguard-ptes", "AdGuard – português e espanhol", "https://filters.adtidy.org/extension/ublock/filters/9.txt", Group::Regional),
    List { every_hours: 24, ..list("easylist-portuguese", "EasyList – português", "https://easylist-downloads.adblockplus.org/easylistportuguese.txt", Group::Regional) },
    List { default_on: false, ..list("easylist-cookie", "EasyList – avisos de cookies", "https://secure.fanboy.co.nz/fanboy-cookiemonster_ubo.txt", Group::Annoyances) },
    List { default_on: false, ..ubo("ubo-cookies", "uBlock – avisos de cookies", "https://ublockorigin.github.io/uAssetsCDN/filters/annoyances-cookies.txt", Group::Annoyances) },
];

/// Valor de uma condição `!#if` para este motor (None = desconhecida → tratada como falsa).
fn flag(name: &str) -> bool {
    matches!(name, "env_chromium" | "ext_ublock" | "cap_user_stylesheet" | "true")
}

/// Avalia `a && !b || c` (com precedência usual; parênteses não aparecem nas listas usadas).
fn condition(expr: &str) -> bool {
    expr.split("||").any(|or| {
        or.split("&&").all(|t| {
            let t = t.trim().trim_matches(|c| c == '(' || c == ')');
            match t.strip_prefix('!') {
                Some(n) => !flag(n.trim()),
                None => flag(t),
            }
        })
    })
}

/// Resolve `!#if / !#else / !#endif`: sem isso, regras feitas para outros
/// navegadores entrariam junto (o motor trata as diretivas como comentário).
pub fn preprocess(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    // (ativo agora, ativo no nível de fora)
    let mut stack: Vec<(bool, bool)> = Vec::new();
    let mut active = true;
    for line in text.lines() {
        if let Some(d) = line.strip_prefix("!#") {
            let d = d.trim();
            if let Some(expr) = d.strip_prefix("if ") {
                stack.push((condition(expr), active));
                active = active && condition(expr);
            } else if d == "else" {
                if let Some((cond, outer)) = stack.last_mut() {
                    *cond = !*cond;
                    active = *outer && *cond;
                }
            } else if d == "endif" {
                active = stack.pop().is_none_or(|(_, outer)| outer);
            }
            continue;
        }
        if active && !line.is_empty() && !line.starts_with('!') {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preprocessor_keeps_only_rules_for_this_engine() {
        let t = "! Title: x\na\n!#if env_firefox\nff\n!#else\ncr\n!#endif\n!#if !cap_html_filtering\nb\n!#if env_mobile\nmob\n!#endif\nc\n!#endif\nd\n";
        assert_eq!(preprocess(t), "a\ncr\nb\nc\nd\n");
        assert!(condition("env_chromium && !env_mobile"));
        assert!(condition("env_safari || env_chromium"));
        assert!(!condition("ext_ubol"));
    }

    #[test]
    fn catalog_ids_are_unique_and_https() {
        let mut ids: Vec<_> = CATALOG.iter().map(|l| l.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), CATALOG.len());
        assert!(CATALOG.iter().all(|l| l.url.starts_with("https://")));
    }
}
