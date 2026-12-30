//! Mecanismos de busca (como no Firefox): lista fixa, um padrão escolhido pelo usuário,
//! escolha pontual por pesquisa e atalhos por palavra-chave ("@yt gatos").

use serde::Serialize;

use crate::omnibox;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Engine {
    pub id: &'static str,
    pub name: &'static str,
    /// `{q}` é trocado pelo texto codificado. A interface também usa o modelo, para reconhecer
    /// a página de resultados e mostrar o termo pesquisado no lugar do endereço.
    pub template: &'static str,
    pub keyword: &'static str,
    /// Cor e letra do selo exibido na interface (sem logotipos de terceiros embutidos).
    pub color: &'static str,
    pub letter: &'static str,
    /// "web": buscador da web inteira (pode ser o padrão). "site": pesquisa dentro de um site
    /// (YouTube, Wikipédia, Mercado Livre) — só como atalho ou escolha pontual.
    pub kind: &'static str,
}

pub const ENGINES: &[Engine] = &[
    Engine { id: "duckduckgo", name: "DuckDuckGo", template: "https://duckduckgo.com/?q={q}", keyword: "@ddg", color: "#de5833", letter: "D", kind: "web" },
    Engine { id: "google", name: "Google", template: "https://www.google.com/search?q={q}", keyword: "@g", color: "#4285f4", letter: "G", kind: "web" },
    Engine { id: "bing", name: "Bing", template: "https://www.bing.com/search?q={q}", keyword: "@b", color: "#0c8484", letter: "B", kind: "web" },
    Engine { id: "brave", name: "Brave Search", template: "https://search.brave.com/search?q={q}", keyword: "@brave", color: "#fb542b", letter: "B", kind: "web" },
    Engine { id: "ecosia", name: "Ecosia", template: "https://www.ecosia.org/search?q={q}", keyword: "@eco", color: "#36acb8", letter: "E", kind: "web" },
    Engine { id: "startpage", name: "Startpage", template: "https://www.startpage.com/do/search?q={q}", keyword: "@sp", color: "#6573ff", letter: "S", kind: "web" },
    Engine { id: "perplexity", name: "Perplexity", template: "https://www.perplexity.ai/search?q={q}", keyword: "@p", color: "#20808d", letter: "P", kind: "web" },
    Engine { id: "youtube", name: "YouTube", template: "https://www.youtube.com/results?search_query={q}", keyword: "@yt", color: "#ff0033", letter: "Y", kind: "site" },
    Engine { id: "wikipedia", name: "Wikipédia (pt)", template: "https://pt.wikipedia.org/w/index.php?search={q}", keyword: "@w", color: "#6b6b6b", letter: "W", kind: "site" },
    Engine { id: "mercadolivre", name: "Mercado Livre", template: "https://lista.mercadolivre.com.br/{q}", keyword: "@ml", color: "#e6b800", letter: "M", kind: "site" },
];

pub const DEFAULT_ENGINE: &str = "duckduckgo";

pub fn by_id(id: &str) -> &'static Engine {
    ENGINES.iter().find(|e| e.id == id).unwrap_or(&ENGINES[0])
}

/// Buscador padrão válido: só buscadores da web (pesquisa em site nunca é o padrão).
pub fn default_by_id(id: &str) -> &'static Engine {
    ENGINES.iter().find(|e| e.id == id && e.kind == "web").unwrap_or(&ENGINES[0])
}

/// URL de busca de `query` no buscador.
pub fn search_url(engine: &Engine, query: &str) -> String {
    engine.template.replace("{q}", &omnibox::encode_query(query.trim()))
}

/// Converte o texto digitado em URL. Ordem: atalho por palavra-chave ("@yt gatos") →
/// buscador escolhido para esta pesquisa → endereço direto → buscador padrão.
pub fn resolve(text: &str, default_engine: &str, one_off: Option<&str>) -> String {
    let t = text.trim();
    if let Some(rest) = t.strip_prefix('@') {
        let (kw, query) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
        let kw = format!("@{}", kw.to_lowercase());
        if let Some(e) = ENGINES.iter().find(|e| e.keyword == kw) {
            if query.trim().is_empty() {
                // Só o atalho: abre a página do buscador.
                return e.template.split('?').next().unwrap_or(e.template).replace("{q}", "").to_string();
            }
            return search_url(e, query);
        }
    }
    if let Some(id) = one_off {
        if !t.is_empty() {
            return search_url(by_id(id), t);
        }
    }
    // Páginas internas do Pluma.
    if t.to_ascii_lowercase().starts_with("pluma://") {
        return t.to_string();
    }
    // Todos os modelos terminam em {q}: o prefixo é o modelo sem ele.
    let prefix = default_by_id(default_engine).template.replace("{q}", "");
    omnibox::resolve(t, &prefix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_engine_and_addresses() {
        assert_eq!(resolve("gatos fofos", "google", None), "https://www.google.com/search?q=gatos+fofos");
        assert_eq!(resolve("exemplo.com.br", "google", None), "https://exemplo.com.br");
        assert_eq!(resolve("pluma://settings#busca", "google", None), "pluma://settings#busca");
        assert_eq!(resolve("x", "inexistente", None), "https://duckduckgo.com/?q=x");
    }

    #[test]
    fn keywords_like_firefox() {
        assert_eq!(resolve("@yt lofi hip hop", "google", None), "https://www.youtube.com/results?search_query=lofi+hip+hop");
        assert_eq!(resolve("@W Ação", "google", None), "https://pt.wikipedia.org/w/index.php?search=A%C3%A7%C3%A3o");
        assert_eq!(resolve("@ml fone bluetooth", "google", None), "https://lista.mercadolivre.com.br/fone+bluetooth");
        assert_eq!(resolve("@g", "duckduckgo", None), "https://www.google.com/search");
        // Atalho desconhecido: é só texto.
        assert_eq!(resolve("@desconhecido x", "google", None), "https://www.google.com/search?q=%40desconhecido+x");
    }

    #[test]
    fn one_off_engine_wins_over_address_detection() {
        assert_eq!(resolve("rust.org", "google", Some("bing")), "https://www.bing.com/search?q=rust.org");
        assert_eq!(resolve("", "google", Some("bing")), "");
    }

    #[test]
    fn site_searches_are_never_the_default() {
        assert!(ENGINES.iter().all(|e| e.kind == "web" || e.kind == "site"));
        assert_eq!(by_id("youtube").kind, "site");
        assert_eq!(by_id("google").kind, "web");
        assert_eq!(ENGINES[0].kind, "web");
        // Um padrão inválido (pesquisa em site) cai no primeiro buscador da web.
        assert_eq!(resolve("gatos", "youtube", None), "https://duckduckgo.com/?q=gatos");
        // Como escolha pontual ou atalho, continua valendo.
        assert_eq!(resolve("gatos", "google", Some("youtube")), "https://www.youtube.com/results?search_query=gatos");
    }

    #[test]
    fn engines_are_unique() {
        let mut ids: Vec<_> = ENGINES.iter().map(|e| e.id).collect();
        let mut kws: Vec<_> = ENGINES.iter().map(|e| e.keyword).collect();
        ids.sort();
        ids.dedup();
        kws.sort();
        kws.dedup();
        assert_eq!(ids.len(), ENGINES.len());
        assert_eq!(kws.len(), ENGINES.len());
    }
}
