//! # shield
//!
//! Bloqueador nativo de anúncios, rastreadores e pop-ups do Pluma, sobre o
//! [adblock-rust](https://github.com/brave/adblock-rust) (MPL-2.0).
//!
//! Quatro camadas:
//! 1. **rede** — o que não é baixado não executa nem ocupa memória ([`Shield::check`]);
//!    alguns scripts recebem um substituto inofensivo em vez de erro;
//! 2. **neutralizadores** — desarmam anúncios dentro da página ([`Shield::page`]);
//! 3. **cosmética** — esconde o espaço que sobrou (CSS, seletores procedurais e o que o
//!    próprio usuário mandou esconder);
//! 4. **pop-ups** — janelas abertas por anúncio ([`Shield::blocks_popup`]).
//!
//! Decisões:
//! * As listas de terceiros **não são embutidas** no binário por causa da licença; são
//!   baixadas em tempo de execução ([`lists::CATALOG`]). Uma lista mínima própria
//!   ([`BUILTIN_RULES`]) cobre o primeiro uso offline.
//! * Exceções por site ("este site quebrou") ficam em [`Shield::set_site_allowed`].

pub mod extra;
pub mod lists;
mod resources;

pub use resources::base64_decode;

use std::collections::{BTreeMap, BTreeSet, HashSet};

use adblock::lists::{FilterFormat, FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::Engine;
use serde::{Deserialize, Serialize};

use extra::{Extra, Target};

/// Regras próprias: valem sempre, junto das listas baixadas.
pub const BUILTIN_RULES: &str = r#"! Pluma — regras embutidas
||doubleclick.net^
||doubleclick.net/instream/ad_status.js^$script,xhr,redirect=doubleclick_instream_ad_status.js:5
||googlesyndication.com^
||googleadservices.com^
||google-analytics.com^
||adservice.google.com^
||amazon-adsystem.com^
||adnxs.com^
||criteo.com^
||criteo.net^
||taboola.com^
||outbrain.com^
||scorecardresearch.com^
||moatads.com^
||pubmatic.com^
||rubiconproject.com^
||openx.net^
||hotjar.com^
||quantserve.com^
||connect.facebook.net^$third-party
||popads.net^
||popcash.net^
||propellerads.com^
||adsterra.com^
||exoclick.com^
||popads.net^$popup
||popcash.net^$popup
||propellerads.com^$popup
||adsterra.com^$popup
||exoclick.com^$popup
||doubleclick.net^$popup,third-party
youtube.com,youtube-nocookie.com##+js(pluma-youtube)
! A página troca o vídeo liberado por erro ou aviso: a troca é recusada (ver plumaYoutubeKeep).
www.youtube.com##+js(pluma-youtube-keep)
youtube.com##ytd-ad-slot-renderer
youtube.com##ytd-in-feed-ad-layout-renderer
youtube.com##ytd-promoted-sparkles-web-renderer
youtube.com##ytd-display-ad-renderer
youtube.com##ytd-banner-promo-renderer
youtube.com##ytd-statement-banner-renderer
youtube.com##ytd-engagement-panel-section-list-renderer[target-id="engagement-panel-ads"]
youtube.com###masthead-ad
youtube.com##.ytp-ad-overlay-container
youtube.com##ytd-rich-item-renderer:has(> #content > ytd-ad-slot-renderer)
"#;

/// Um texto de regras e como interpretá-lo.
#[derive(Debug, Clone)]
pub struct Source {
    pub text: String,
    /// Pode usar neutralizadores `trusted-*`.
    pub trusted: bool,
    pub hosts: bool,
}

impl Source {
    pub fn builtin() -> Self {
        Source { text: BUILTIN_RULES.into(), trusted: true, hosts: false }
    }
}

/// Tipo do recurso pedido pela página.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResourceKind {
    Document,
    Subdocument,
    Script,
    Stylesheet,
    Image,
    Font,
    Media,
    Xhr,
    WebSocket,
    Ping,
    Other,
}

impl ResourceKind {
    fn as_adblock_type(self) -> &'static str {
        match self {
            ResourceKind::Document => "document",
            ResourceKind::Subdocument => "subdocument",
            ResourceKind::Script => "script",
            ResourceKind::Stylesheet => "stylesheet",
            ResourceKind::Image => "image",
            ResourceKind::Font => "font",
            ResourceKind::Media => "media",
            ResourceKind::Xhr => "xmlhttprequest",
            ResourceKind::WebSocket => "websocket",
            ResourceKind::Ping => "ping",
            ResourceKind::Other => "other",
        }
    }
}

/// Decisão para uma requisição.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Block,
    /// Bloqueada, mas a página recebe um substituto inofensivo: (tipo MIME, corpo).
    Replace(String, Vec<u8>),
}

/// Extrai o host de uma URL (`https://www.exemplo.com:8080/x` → `www.exemplo.com`).
pub fn host_of(url: &str) -> Option<&str> {
    let rest = url.split_once("://").map(|(_, r)| r)?;
    let rest = rest.rsplit_once('@').map_or(rest, |(_, r)| r);
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let host_port = &rest[..end];
    let host = if host_port.starts_with('[') {
        host_port.split_inclusive(']').next().unwrap_or(host_port)
    } else {
        host_port.split(':').next().unwrap_or(host_port)
    };
    (!host.is_empty()).then_some(host)
}

/// Chave usada nas exceções por site: host em minúsculas, sem "www.".
pub fn site_key(url_or_host: &str) -> String {
    let host = host_of(url_or_host).unwrap_or(url_or_host);
    let host = host.to_ascii_lowercase();
    host.strip_prefix("www.").map(str::to_string).unwrap_or(host)
}

/// Estado persistível do shield (exceções por site).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShieldSettings {
    pub enabled: bool,
    pub allowed_sites: BTreeSet<String>,
    /// Sites em que o usuário permite janelas pop-up.
    #[serde(default)]
    pub popup_sites: BTreeSet<String>,
}

/// O que injetar num documento (calculado antes de ele começar a carregar).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PageRules {
    /// Neutralizadores, já como JavaScript (pode estar vazio).
    pub script: String,
    /// Seletores CSS a esconder.
    pub hide: Vec<String>,
    /// Filtros procedurais/com ação, em JSON (um por item).
    pub procedural: Vec<String>,
}

impl PageRules {
    pub fn is_empty(&self) -> bool {
        self.script.is_empty() && self.hide.is_empty() && self.procedural.is_empty()
    }
}

/// O bloqueador.
pub struct Shield {
    engine: Engine,
    extra: Extra,
    /// Linhas do casador extra (vão para o cache junto do motor).
    extra_text: String,
    /// Seletores genéricos que valem em qualquer site (para separar os específicos).
    everywhere: HashSet<String>,
    /// Elementos escondidos pelo usuário: site → seletores.
    hidden: BTreeMap<String, Vec<String>>,
    settings: ShieldSettings,
    rule_sources: usize,
}

/// Assinatura do cache: muda quando o formato muda.
const MAGIC: &[u8; 8] = b"PLUMASH3";

impl Shield {
    /// Constrói a partir de textos de regras.
    pub fn from_sources(sources: &[Source]) -> Self {
        let mut set = FilterSet::new(false);
        let mut extra_text = String::new();
        for s in sources {
            if s.hosts {
                set.add_filter_list(s.text.clone(), ParseOptions { format: FilterFormat::Hosts, ..Default::default() });
                continue;
            }
            let text = lists::preprocess(&s.text);
            for l in extra::relevant_lines(&text) {
                extra_text.push_str(l);
                extra_text.push('\n');
            }
            let permissions = if s.trusted { resources::TRUSTED } else { Default::default() };
            set.add_filter_list(text, ParseOptions { permissions, ..Default::default() });
        }
        Self::assemble(Engine::new_with_filter_set(set), extra_text, sources.len())
    }

    fn assemble(mut engine: Engine, extra_text: String, rule_sources: usize) -> Self {
        engine.use_resources(resources::all());
        let everywhere = engine.url_cosmetic_resources("https://pagina-sem-regras.invalid/").hide_selectors;
        Shield {
            extra: Extra::from_lines(extra_text.lines()),
            engine,
            extra_text,
            everywhere,
            hidden: BTreeMap::new(),
            settings: ShieldSettings { enabled: true, ..Default::default() },
            rule_sources,
        }
    }

    /// Atalho para textos simples, sem confiança especial.
    pub fn from_lists<S: AsRef<str>>(lists: &[S]) -> Self {
        let sources: Vec<_> = lists.iter().map(|l| Source { text: l.as_ref().to_string(), trusted: false, hosts: false }).collect();
        Self::from_sources(&sources)
    }

    /// Neutralizadores que um texto de regras pede e que ainda não existem aqui: (nome, vezes).
    pub fn missing_scriptlets(text: &str) -> Vec<(String, usize)> {
        let known: HashSet<String> = resources::all().into_iter().flat_map(|r| std::iter::once(r.name).chain(r.aliases)).collect();
        let mut missing: BTreeMap<String, usize> = BTreeMap::new();
        for line in lists::preprocess(text).lines() {
            let Some((_, call)) = line.split_once("##+js(") else { continue };
            let name = call.split([',', ')']).next().unwrap_or("").trim();
            if !name.is_empty() && !known.contains(name) && !known.contains(&format!("{name}.js")) {
                *missing.entry(name.to_string()).or_default() += 1;
            }
        }
        let mut v: Vec<_> = missing.into_iter().collect();
        v.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        v
    }

    /// Shield só com as regras embutidas.
    pub fn builtin() -> Self {
        Self::from_sources(&[Source::builtin()])
    }

    /// Quantas listas foram usadas para construir o motor.
    pub fn list_count(&self) -> usize {
        self.rule_sources
    }

    /// Serializa o motor compilado, para cache em disco (abre mais rápido que reprocessar as listas).
    pub fn serialize_engine(&self) -> Vec<u8> {
        let engine = self.engine.serialize();
        let mut out = Vec::with_capacity(engine.len() + self.extra_text.len() + 20);
        out.extend(MAGIC);
        out.extend((self.rule_sources as u32).to_le_bytes());
        out.extend((engine.len() as u32).to_le_bytes());
        out.extend(engine);
        out.extend(self.extra_text.as_bytes());
        out
    }

    /// Restaura um motor serializado com [`Shield::serialize_engine`].
    pub fn from_serialized(bytes: &[u8]) -> Option<Self> {
        let rest = bytes.strip_prefix(MAGIC)?;
        let (count, rest) = rest.split_first_chunk::<4>()?;
        let (len, rest) = rest.split_first_chunk::<4>()?;
        let (data, text) = rest.split_at_checked(u32::from_le_bytes(*len) as usize)?;
        let mut engine = Engine::default();
        engine.deserialize(data).ok()?;
        Some(Self::assemble(engine, String::from_utf8(text.to_vec()).ok()?, u32::from_le_bytes(*count) as usize))
    }

    pub fn settings(&self) -> &ShieldSettings {
        &self.settings
    }

    pub fn set_settings(&mut self, settings: ShieldSettings) {
        self.settings = settings;
    }

    /// Elementos que o usuário mandou esconder ("Bloquear elemento").
    pub fn set_hidden(&mut self, hidden: BTreeMap<String, Vec<String>>) {
        self.hidden = hidden;
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.settings.enabled = enabled;
    }

    /// Liga/desliga o bloqueio para um site (botão "este site quebrou").
    pub fn set_site_allowed(&mut self, url_or_host: &str, allowed: bool) {
        let key = site_key(url_or_host);
        if allowed {
            self.settings.allowed_sites.insert(key);
        } else {
            self.settings.allowed_sites.remove(&key);
        }
    }

    /// O bloqueio está ativo para a página `page_url`?
    pub fn is_active_for(&self, page_url: &str) -> bool {
        self.settings.enabled && !self.settings.allowed_sites.contains(&site_key(page_url))
    }

    /// Decide uma requisição de `url` feita pela página `page_url`.
    ///
    /// `frame_url` é o documento que pediu (o iframe, quando conhecido): regras "de terceiros"
    /// e `domain=` valem em relação a ele, como nas outras implementações.
    pub fn check_from(&self, url: &str, page_url: &str, frame_url: Option<&str>, kind: ResourceKind) -> Decision {
        self.check_request(url, page_url, frame_url, kind, "GET")
    }

    /// Igual a [`Shield::check_from`], com o método HTTP de verdade: há regras só para GET ou
    /// só para POST (`$method=`), como as do YouTube.
    pub fn check_request(&self, url: &str, page_url: &str, frame_url: Option<&str>, kind: ResourceKind, method: &str) -> Decision {
        if kind == ResourceKind::Document || !self.is_active_for(page_url) {
            return Decision::Allow;
        }
        if !(url.starts_with("http://") || url.starts_with("https://") || url.starts_with("ws")) {
            return Decision::Allow; // data:, blob:, about: etc.
        }
        let source = frame_url.filter(|f| f.starts_with("http")).unwrap_or(if page_url.starts_with("http") { page_url } else { url });
        let Ok(request) = Request::new(url, source, kind.as_adblock_type(), if method.is_empty() { "GET" } else { method }) else {
            return Decision::Allow;
        };
        let r = self.engine.check_network_request(&request);
        if r.should_block() {
            return match r.redirect.as_deref().and_then(parse_data_url) {
                Some((mime, body)) => Decision::Replace(mime, body),
                None => Decision::Block,
            };
        }
        if r.exception.is_none() && self.extra.blocks(&target(&request, url.to_ascii_lowercase().as_str(), source), kind) {
            // Uma exceção das listas também vale para as regras extras.
            if self.engine.check_network_request_subset(&request, true, true).exception.is_none() {
                return Decision::Block;
            }
        }
        Decision::Allow
    }

    pub fn check(&self, url: &str, page_url: &str, kind: ResourceKind) -> Decision {
        self.check_from(url, page_url, None, kind)
    }

    /// O usuário liberou pop-ups neste site?
    pub fn popups_allowed(&self, page_url: &str) -> bool {
        self.settings.popup_sites.contains(&site_key(page_url))
    }

    /// A janela que `opener` quer abrir é de anúncio?
    pub fn blocks_popup(&self, url: &str, opener: &str) -> bool {
        if !self.is_active_for(opener) || !url.starts_with("http") {
            return false;
        }
        let Ok(request) = Request::new(url, opener, "document", "GET") else { return false };
        if self.extra.blocks_popup(&target(&request, url.to_ascii_lowercase().as_str(), opener)) {
            return true;
        }
        // Servidor de anúncio conhecido também não abre janela. O tipo "other" só casa com regras
        // do servidor inteiro (`||anuncio.com^`), não com as de scripts de um site (`*$script,3p`).
        request.is_third_party && Request::new(url, opener, "other", "GET").is_ok_and(|r| self.engine.check_network_request(&r).should_block())
    }

    /// Página inteira bloqueada: regras `$document`/`$all` (golpes, programas maliciosos,
    /// redirecionadores de anúncio).
    pub fn blocks_document(&self, url: &str) -> bool {
        if !self.is_active_for(url) || !url.starts_with("http") {
            return false;
        }
        Request::new(url, url, "document", "GET").is_ok_and(|r| self.extra.blocks(&target(&r, url.to_ascii_lowercase().as_str(), url), ResourceKind::Document))
    }

    /// Regras de página para um documento. Em iframes (`frame`), só o que é específico do
    /// site dele: os seletores genéricos não compensam o custo em cada quadro.
    pub fn page(&self, page_url: &str, document_url: &str, frame: bool) -> PageRules {
        if !self.is_active_for(page_url) || !document_url.starts_with("http") {
            return PageRules::default();
        }
        let r = self.engine.url_cosmetic_resources(document_url);
        let mut hide: Vec<String> = r.hide_selectors.into_iter().filter(|s| !frame || !self.everywhere.contains(s)).collect();
        if !frame {
            let host = site_key(document_url);
            for (site, sels) in &self.hidden {
                if host == *site || host.strip_suffix(site.as_str()).is_some_and(|p| p.ends_with('.')) {
                    hide.extend(sels.iter().cloned());
                }
            }
        }
        hide.sort();
        hide.dedup();
        let mut procedural: Vec<String> = r.procedural_actions.into_iter().collect();
        procedural.sort();
        PageRules { script: r.injected_script, hide, procedural }
    }

    /// Seletores **genéricos** de classe/id (`##.anuncio`) que casam com o que existe na página.
    ///
    /// Essas regras são milhares; em vez de injetar todas, a página informa
    /// as classes e ids que realmente existem nela e recebe só as que casam.
    pub fn generic_selectors<C, I>(&self, page_url: &str, classes: C, ids: I) -> Vec<String>
    where
        C: IntoIterator,
        C::Item: AsRef<str>,
        I: IntoIterator,
        I::Item: AsRef<str>,
    {
        if !self.is_active_for(page_url) {
            return Vec::new();
        }
        let resources = self.engine.url_cosmetic_resources(page_url);
        if resources.generichide {
            return Vec::new();
        }
        let mut selectors = self.engine.hidden_class_id_selectors(classes, ids, &resources.exceptions);
        selectors.sort();
        selectors
    }
}

fn target<'a>(request: &'a Request, url_lower: &'a str, source: &'a str) -> Target<'a> {
    Target { url: url_lower, host: &request.hostname, page_host: host_of(source).unwrap_or(""), third_party: request.is_third_party }
}

/// `data:tipo;base64,...` → (tipo, bytes).
fn parse_data_url(u: &str) -> Option<(String, Vec<u8>)> {
    let (head, body) = u.strip_prefix("data:")?.split_once(',')?;
    Some((head.trim_end_matches(";base64").to_string(), resources::base64_decode(body)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_parsing() {
        assert_eq!(host_of("https://www.exemplo.com:8080/a?b#c"), Some("www.exemplo.com"));
        assert_eq!(host_of("http://user:pw@host.io/x"), Some("host.io"));
        assert_eq!(host_of("https://[::1]:3000/"), Some("[::1]"));
        assert_eq!(host_of("about:blank"), None);
        assert_eq!(site_key("https://WWW.Exemplo.com/x"), "exemplo.com");
        assert_eq!(site_key("exemplo.com"), "exemplo.com");
    }

    #[test]
    fn builtin_blocks_known_trackers() {
        let s = Shield::builtin();
        let page = "https://noticias.exemplo.com.br/artigo";
        assert_eq!(
            s.check("https://securepubads.g.doubleclick.net/tag/js/gpt.js", page, ResourceKind::Script),
            Decision::Block
        );
        assert_eq!(
            s.check("https://www.google-analytics.com/analytics.js", page, ResourceKind::Script),
            Decision::Block
        );
        assert_eq!(
            s.check("https://noticias.exemplo.com.br/app.js", page, ResourceKind::Script),
            Decision::Allow
        );
    }

    #[test]
    fn main_document_is_never_blocked() {
        let s = Shield::builtin();
        assert_eq!(
            s.check("https://doubleclick.net/", "https://doubleclick.net/", ResourceKind::Document),
            Decision::Allow
        );
    }

    #[test]
    fn third_party_option_is_respected() {
        let s = Shield::builtin();
        let fb = "https://connect.facebook.net/en_US/sdk.js";
        assert_eq!(s.check(fb, "https://loja.exemplo.com/", ResourceKind::Script), Decision::Block);
        assert_eq!(s.check(fb, "https://www.facebook.net/", ResourceKind::Script), Decision::Allow);
    }

    #[test]
    fn site_exceptions_and_global_toggle() {
        let mut s = Shield::builtin();
        let ad = "https://ad.doubleclick.net/x.js";
        let page = "https://www.quebrado.com/pagina";
        s.set_site_allowed("https://quebrado.com/", true);
        assert_eq!(s.check(ad, page, ResourceKind::Script), Decision::Allow);
        assert!(!s.is_active_for(page));
        s.set_site_allowed("quebrado.com", false);
        assert_eq!(s.check(ad, page, ResourceKind::Script), Decision::Block);
        s.set_enabled(false);
        assert_eq!(s.check(ad, page, ResourceKind::Script), Decision::Allow);
    }

    #[test]
    fn non_http_urls_are_allowed() {
        let s = Shield::builtin();
        assert_eq!(s.check("data:image/png;base64,AAAA", "https://a.com/", ResourceKind::Image), Decision::Allow);
        assert_eq!(s.check("blob:https://a.com/123", "https://a.com/", ResourceKind::Media), Decision::Allow);
    }

    #[test]
    fn engine_roundtrips_through_cache() {
        let s = Shield::builtin();
        let bytes = s.serialize_engine();
        let restored = Shield::from_serialized(&bytes).expect("deserializa");
        assert_eq!(
            restored.check("https://ad.doubleclick.net/x.js", "https://a.com/", ResourceKind::Script),
            Decision::Block
        );
        assert!(Shield::from_serialized(b"lixo").is_none());
    }

    #[test]
    fn cache_keeps_extra_rules() {
        let s = Shield::from_lists(&["||janela.com^$popup\n*$script,3p,denyallow=ok.com,domain=site.com"]);
        let s = Shield::from_serialized(&s.serialize_engine()).unwrap();
        assert!(s.blocks_popup("https://janela.com/x", "https://a.com/"));
        assert_eq!(s.check("https://ruim.com/a.js", "https://site.com/", ResourceKind::Script), Decision::Block);
        assert_eq!(s.check("https://ok.com/a.js", "https://site.com/", ResourceKind::Script), Decision::Allow);
    }

    #[test]
    fn hides_site_rules_on_that_site_only() {
        let s = Shield::from_lists(&["exemplo.com##.banner-anuncio\n##.ad-generico-xyz\n##a[href^=\"https://ad.\"]"]);
        let p = "https://exemplo.com/";
        assert!(s.page(p, p, false).hide.iter().any(|x| x == ".banner-anuncio"));
        let o = "https://outro.com/";
        let other = s.page(o, o, false).hide;
        assert!(!other.iter().any(|x| x == ".banner-anuncio"));
        assert!(other.iter().any(|x| x.starts_with("a[href")), "genérico complexo vale em todo site");
        assert!(s.page(o, "https://quadro.com/", true).hide.is_empty(), "em iframes só o específico");
    }

    #[test]
    fn user_hidden_elements() {
        let mut s = Shield::from_lists(&[""]);
        s.set_hidden([("site.com".to_string(), vec!["#lateral".to_string()])].into());
        assert_eq!(s.page("https://www.site.com/a", "https://www.site.com/a", false).hide, ["#lateral"]);
        assert!(s.page("https://meusite.com/", "https://meusite.com/", false).hide.is_empty());
    }

    #[test]
    fn generic_selectors_only_for_classes_present_on_page() {
        let s = Shield::from_lists(&["##.ad-generico-xyz\n###topo-anuncio\nexemplo.com#@#.ad-generico-xyz"]);
        let css = s.generic_selectors("https://outro.com/", ["ad-generico-xyz", "conteudo"], ["topo-anuncio"]);
        assert_eq!(css, ["#topo-anuncio", ".ad-generico-xyz"]);
        // Classe ausente na página: nada a injetar.
        assert!(s.generic_selectors("https://outro.com/", ["conteudo"], Vec::<&str>::new()).is_empty());
        // Exceção específica do site.
        assert!(s.generic_selectors("https://exemplo.com/", ["ad-generico-xyz"], Vec::<&str>::new()).is_empty());
    }

    #[test]
    fn scriptlets_respect_trust() {
        let rule = "a.com##+js(set, ads.on, false)\na.com##+js(trusted-set, x, '{\"value\":1}')";
        let script = |trusted| {
            let s = Shield::from_sources(&[Source { text: rule.into(), trusted, hosts: false }]);
            s.page("https://a.com/", "https://a.com/", false).script
        };
        let (no, yes) = (script(false), script(true));
        assert!(no.contains("setConstant(\"ads.on\", \"false\")") && no.contains("function plumaLib("));
        assert!(!no.contains("trustedSetConstant("), "lista comum não usa neutralizador confiável");
        assert!(yes.contains("trustedSetConstant(\"x\","));
        // Site liberado pelo usuário: nada é injetado.
        let mut s = Shield::from_lists(&[rule]);
        s.set_site_allowed("a.com", true);
        assert!(s.page("https://a.com/", "https://a.com/", false).is_empty());
    }

    #[test]
    fn redirects_give_a_harmless_body() {
        let s = Shield::from_lists(&["||ads.com/gpt.js$script,redirect=googletagservices_gpt.js\n||ads.com/p.gif$image,redirect=1x1.gif"]);
        match s.check("https://ads.com/gpt.js", "https://a.com/", ResourceKind::Script) {
            Decision::Replace(mime, body) => {
                assert_eq!(mime, "application/javascript");
                assert!(String::from_utf8(body).unwrap().contains("googletag"));
            }
            d => panic!("{d:?}"),
        }
        assert!(matches!(s.check("https://ads.com/p.gif", "https://a.com/", ResourceKind::Image), Decision::Replace(m, b) if m == "image/gif" && b.starts_with(b"GIF89a")));
    }

    #[test]
    fn method_rules_see_the_real_method() {
        let s = Shield::from_lists(&[r"/\.googlevideo\.com\/videoplayback\?expire=(?:[02-9]\d+|1[1-68-9]\d+|17[1-7]\d+)&/$xhr,3p,method=get,domain=www.youtube.com"]);
        let (fake, page) = ("https://rr2---sn-x.googlevideo.com/videoplayback?expire=9237640296&ip=22.28.31.70", "https://www.youtube.com/watch?v=x");
        assert_eq!(s.check_request(fake, page, None, ResourceKind::Xhr, "GET"), Decision::Block);
        assert_eq!(s.check_request(fake, page, None, ResourceKind::Xhr, "POST"), Decision::Allow);
    }

    #[test]
    fn youtube_ad_status_check_gets_a_stub_not_an_error() {
        // O YouTube carrega este arquivo para saber se há bloqueador: barrar entrega o bloqueio.
        let s = Shield::builtin();
        match s.check("https://static.doubleclick.net/instream/ad_status.js", "https://www.youtube.com/watch?v=x", ResourceKind::Script) {
            Decision::Replace(_, body) => assert!(String::from_utf8(body).unwrap().contains("google_ad_status = 1")),
            d => panic!("{d:?}"),
        }
        assert_eq!(s.check("https://ad.doubleclick.net/x.js", "https://www.youtube.com/", ResourceKind::Script), Decision::Block);
    }

    #[test]
    fn procedural_filters_are_kept() {
        let s = Shield::from_lists(&["a.com##.post:has-text(Patrocinado)\na.com##.x:remove()"]);
        let p = s.page("https://a.com/", "https://a.com/", false).procedural;
        assert_eq!(p.len(), 2, "{p:?}");
        assert!(p.iter().any(|j| j.contains("has-text") && j.contains("Patrocinado")));
    }

    #[test]
    fn documents_and_popups() {
        let s = Shield::from_lists(&["||golpe.com^$document\n||anuncio.com^\n||golpe2.com^$all"]);
        assert!(s.blocks_document("https://golpe.com/x"));
        assert!(s.blocks_document("https://golpe2.com/x"));
        assert!(!s.blocks_document("https://anuncio.com/"), "regra de rede não impede abrir a página");
        assert!(s.blocks_popup("https://anuncio.com/clique", "https://a.com/"));
        assert!(!s.blocks_popup("https://login.google.com/", "https://a.com/"));
        let s = Shield::from_lists(&["*$script,3p,denyallow=cdn.com,domain=filmes.com\n||rede.com^$script"]);
        assert!(!s.blocks_popup("https://login.google.com/", "https://filmes.com/"), "regra de script não vale para janelas");
        assert!(!s.blocks_popup("https://rede.com/", "https://filmes.com/"));
    }

    #[test]
    fn frame_decides_third_party() {
        let s = Shield::from_lists(&["||video.com^$third-party"]);
        let (u, page) = ("https://cdn.video.com/v.js", "https://blog.com/");
        assert_eq!(s.check_from(u, page, None, ResourceKind::Script), Decision::Block);
        assert_eq!(s.check_from(u, page, Some("https://player.video.com/"), ResourceKind::Script), Decision::Allow);
    }
}
