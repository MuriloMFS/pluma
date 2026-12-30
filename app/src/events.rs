//! Fila de eventos da thread da interface.
//!
//! Os callbacks do WebView2 só **enfileiram** eventos; o laço principal os
//! processa com acesso exclusivo ao estado do browser. Isso evita reentrância
//! (um callback disparado no meio de outra operação sobre o mesmo estado).
//!
//! Exceção: o bloqueio de requisições precisa responder na hora, então o shield
//! fica numa célula própria ([`SHIELD`]), só lida pelos callbacks.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};

use webview2_com::Microsoft::Web::WebView2::Win32::*;

use crate::model::TabId;
use crate::shortcuts::Shortcut;

pub enum Event {
    Resize,
    /// A janela se moveu ou perdeu o foco: some com a prévia da aba.
    HidePreview,
    Tick,
    /// Hora de abrir outro motor no lugar do que caiu.
    EngineTimer,
    Close,
    ShieldReady,
    /// A thread do disco tem novidades.
    Disk,
    /// A medição de memória chegou.
    Memory,
    /// A janela veio para a frente.
    Activated,
    /// Há ícones de sites baixados esperando na fila.
    IconsReady,
    UiCreated(windows::core::Result<ICoreWebView2Controller>),
    UiMessage(String),
    TabCreated(TabId, windows::core::Result<ICoreWebView2Controller>),
    /// Script de conteúdo registrado: a aba pode navegar.
    TabReady(TabId),
    Source(TabId, String),
    Title(TabId, String),
    History(TabId, bool, bool),
    NavStarting(TabId),
    /// `canceled`: interrompida (por nós ou por outra navegação), e não um erro da página.
    NavCompleted { tab: TabId, ok: bool, canceled: bool },
    Favicon(TabId, String),
    Audio(TabId, bool),
    NewWindow {
        opener: TabId,
        uri: String,
        background: bool,
        args: ICoreWebView2NewWindowRequestedEventArgs,
        deferral: ICoreWebView2Deferral,
    },
    ContentMessage(TabId, String),
    /// Requisição bloqueada (com o endereço, se deixou um espaço a recolher na página).
    Blocked(TabId, Option<String>),
    /// A página tentou abrir uma janela de anúncio.
    PopupBlocked(TabId, String),
    /// Navegação principal barrada: janela de anúncio (`popup`) ou página perigosa.
    NavBlocked { tab: TabId, url: String, popup: bool },
    /// Menu "Bloquear elemento".
    PickElement(TabId),
    /// Endereços recebidos de outra execução do Pluma (links abertos por outros programas).
    OpenExternal(Vec<String>),
    MediaPermission(TabId),
    /// A página pediu um download; a resposta (onde salvar) é dada fora do callback.
    DownloadStarting {
        tab: TabId,
        args: ICoreWebView2DownloadStartingEventArgs,
        deferral: ICoreWebView2Deferral,
    },
    /// Um download andou ou mudou de estado.
    DownloadChanged(u64),
    /// O site quer baixar vários arquivos seguidos: a resposta vem do usuário.
    ManyDownloads {
        tab: TabId,
        args: ICoreWebView2PermissionRequestedEventArgs,
        deferral: ICoreWebView2Deferral,
    },
    /// Mensagem do script de logins, com a origem informada pelo motor (e não pela página).
    Login { tab: TabId, source: String, json: String },
    /// Resposta da janela do Windows que confirma o dono do computador.
    AuthDone(bool),
    /// Zoom da página mudou (Ctrl + roda do mouse, Ctrl e +).
    Zoom(TabId, f64),
    /// "Somente HTTPS": navegação http trocada por https. `again` = o site devolveu para http.
    Upgrade { tab: TabId, url: String, again: bool },
    /// Dados de navegação apagados. `exit` = era a limpeza ao fechar.
    DataCleared { exit: bool },
    /// Permissões dadas ou negadas a sites: (origem, tipo, permitido).
    Permissions(Vec<(String, i32, bool)>),
    /// Sites com cookies: (domínio, quantos).
    SiteData(Vec<(String, usize)>),
    /// (aba, tipo de falha, geração do motor em que ela aconteceu)
    ProcessFailed(TabId, i32, u32),
    Suspended(TabId, bool),
    FullScreen(TabId, bool),
    Shortcut(Shortcut),
    /// Foto da página ativa (data URL JPEG) para o fundo de menus/painéis.
    Backdrop(String),
    /// Foto de uma aba saindo de vista (mostrada se ela dormir e for reaberta).
    Snapshot(TabId, String),
    /// DOMContentLoaded do documento principal.
    DomReady(TabId),
    /// A webview da aba recebeu o foco (clique no outro painel da tela dividida).
    Focused(TabId),
    /// Pré-visualizar link (Shift+clique ou menu de contexto).
    Peek { source: TabId, url: String },
    /// Abrir link em tela dividida (menu de contexto).
    SplitLink { source: TabId, url: String },
    /// Esc pressionado numa página.
    Escape { page: bool },
    /// O teclado foi para a interface (abas, barra, Nova aba).
    UiFocused,
    /// A janela recebeu o teclado (Alt+Tab, por exemplo).
    WindowFocused,
    /// Lista de extensões instaladas.
    Extensions(Vec<crate::views::ExtInfo>),
    /// Resultado de carregar uma extensão (id ou mensagem de erro).
    ExtensionAdded { folder: String, result: Result<String, String> },
}

impl Event {
    /// Nome curto para o registro de lentidão (sem dados de páginas).
    pub fn label(&self) -> String {
        fn field(json: &str, key: &str) -> String {
            let pat = format!("\"{key}\":\"");
            json.find(&pat).map(|i| &json[i + pat.len()..]).and_then(|r| r.split('"').next()).unwrap_or("?").chars().take(40).collect()
        }
        fn cmd_name(json: &str) -> String {
            field(json, "cmd")
        }
        match self {
            Event::Resize => "Resize".into(),
            Event::HidePreview => "HidePreview".into(),
            Event::Tick => "Tick".into(),
            Event::EngineTimer => "EngineTimer".into(),
            Event::Close => "Close".into(),
            Event::ShieldReady => "ShieldReady".into(),
            Event::Disk => "Disk".into(),
            Event::Memory => "Memory".into(),
            Event::Activated => "Activated".into(),
            Event::IconsReady => "IconsReady".into(),
            Event::UiCreated(..) => "UiCreated".into(),
            Event::UiMessage(json) => format!("interface: {}", cmd_name(json)),
            Event::TabCreated(..) => "TabCreated".into(),
            Event::TabReady(..) => "TabReady".into(),
            Event::Source(..) => "Source".into(),
            Event::Title(..) => "Title".into(),
            Event::History(..) => "History".into(),
            Event::NavStarting(..) => "NavStarting".into(),
            Event::NavCompleted { .. } => "NavCompleted".into(),
            Event::Favicon(..) => "Favicon".into(),
            Event::Audio(..) => "Audio".into(),
            Event::NewWindow { .. } => "NewWindow".into(),
            Event::ContentMessage(_, json) => format!("página: {}", field(json, "pluma")),
            Event::Blocked(..) => "Blocked".into(),
            Event::PopupBlocked(..) => "PopupBlocked".into(),
            Event::NavBlocked { .. } => "NavBlocked".into(),
            Event::PickElement(..) => "PickElement".into(),
            Event::OpenExternal(..) => "OpenExternal".into(),
            Event::MediaPermission(..) => "MediaPermission".into(),
            Event::DownloadStarting { .. } => "DownloadStarting".into(),
            Event::DownloadChanged(..) => "DownloadChanged".into(),
            Event::ManyDownloads { .. } => "ManyDownloads".into(),
            Event::Login { .. } => "Login".into(),
            Event::AuthDone(..) => "AuthDone".into(),
            Event::Zoom(..) => "Zoom".into(),
            Event::Upgrade { .. } => "Upgrade".into(),
            Event::DataCleared { .. } => "DataCleared".into(),
            Event::Permissions(..) => "Permissions".into(),
            Event::SiteData(..) => "SiteData".into(),
            Event::ProcessFailed(..) => "ProcessFailed".into(),
            Event::Suspended(..) => "Suspended".into(),
            Event::FullScreen(..) => "FullScreen".into(),
            Event::Shortcut(..) => "Shortcut".into(),
            Event::Backdrop(..) => "Backdrop".into(),
            Event::Snapshot(..) => "Snapshot".into(),
            Event::DomReady(..) => "DomReady".into(),
            Event::Focused(..) => "Focused".into(),
            Event::Peek { .. } => "Peek".into(),
            Event::SplitLink { .. } => "SplitLink".into(),
            Event::Escape { .. } => "Escape".into(),
            Event::UiFocused => "UiFocused".into(),
            Event::WindowFocused => "WindowFocused".into(),
            Event::Extensions(..) => "Extensions".into(),
            Event::ExtensionAdded { .. } => "ExtensionAdded".into(),
        }
    }
}

/// Preferências que os callbacks precisam consultar na hora.
#[derive(Default, Clone)]
pub struct PagePrefs {
    pub https_only: bool,
    /// Global Privacy Control: "não venda nem compartilhe meus dados".
    pub gpc: bool,
    /// Tipos de permissão negados sem perguntar (valores de COREWEBVIEW2_PERMISSION_KIND).
    pub deny: Vec<i32>,
}

thread_local! {
    pub static PAGE_PREFS: RefCell<PagePrefs> = RefCell::new(PagePrefs::default());
    /// Sites sem https que o usuário mandou abrir (vale só nesta execução).
    pub static HTTP_OK: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    /// Última troca de http por https em cada aba (para perceber site que devolve para http).
    pub static UPGRADED: RefCell<HashMap<TabId, (String, std::time::Instant)>> = RefCell::new(HashMap::new());
    static QUEUE: RefCell<VecDeque<Event>> = const { RefCell::new(VecDeque::new()) };
    /// Shield ativo (None até a thread de fundo terminar de carregar).
    pub static SHIELD: RefCell<Option<shield::Shield>> = const { RefCell::new(None) };
    /// Scripts do bloqueador registrados por aba.
    pub static PAGE_SCRIPTS: RefCell<HashMap<TabId, crate::views::PageScripts>> = RefCell::new(HashMap::new());
    /// Abas abertas por uma página e ainda sem conteúdo: aba → endereço de quem abriu.
    pub static POPUPS: RefCell<HashMap<TabId, String>> = RefCell::new(HashMap::new());
    /// Última navegação principal barrada em cada aba.
    pub static NAV_BLOCKED: RefCell<HashMap<TabId, String>> = RefCell::new(HashMap::new());
    /// Hosts que o usuário mandou abrir mesmo assim (vale só nesta execução).
    pub static BYPASS: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    /// URL da navegação principal em curso por aba (para distinguir documento x iframe).
    pub static MAIN_NAV: RefCell<HashMap<TabId, String>> = RefCell::new(HashMap::new());
}

pub fn push(e: Event) {
    QUEUE.with(|q| q.borrow_mut().push_back(e));
}

pub fn pop() -> Option<Event> {
    QUEUE.with(|q| q.borrow_mut().pop_front())
}

/// String Rust → UTF-16 terminada em zero.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
