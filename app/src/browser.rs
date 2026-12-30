//! O browser: liga o modelo (abas/espaços), as webviews, o shield e a política de memória.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::json;
use tab_policy::{Action, PolicyConfig, Protections, TabInfo, TabState};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{DestroyWindow, GetClientRect, SetWindowTextW};

use crate::events::{wide, Event, BYPASS, MAIN_NAV, NAV_BLOCKED, PAGE_SCRIPTS, POPUPS, SHIELD};
use crate::model::{Model, TabId, WorkspaceId};
use crate::shortcuts::Shortcut;
use crate::history::History;
use crate::bookmarks::{self, Bookmarks};
use crate::site_icons::{self, SiteIcons};
use crate::tab_preview::{self, TabPreview};
use crate::storage::{ShieldJob, ShieldUpdate};
use crate::{default_browser, downloads, passwords, search, storage, views, WindowMode};

#[path = "features.rs"]
mod features;
use features::{OwnerAct, PendingLogin, Prefs};

const UI_HTML: &str = include_str!("../ui/index.html");
const UI_CSS: &str = include_str!("../ui/style.css");
const UI_JS: &str = include_str!("../ui/app.js");
const UI_ICONS_JS: &str = include_str!("../ui/icons.js");
const UI_SEARCH_JS: &str = include_str!("../ui/search-input.js");
const UI_PAGES_JS: &str = include_str!("../ui/pages.js");
const UI_LIBRARY_JS: &str = include_str!("../ui/library.js");
const UI_SETTINGS_JS: &str = include_str!("../ui/settings.js");
const UI_MENU_JS: &str = include_str!("../ui/main-menu.js");
const READER_JS: &str = include_str!("../content/reader.js");
const PICKER_JS: &str = include_str!("../content/picker.js");

/// Altura da faixa superior (abas 42 + barra de ferramentas 44), em DIP.
pub const BAND_DIP: i32 = 86;
/// Faixa no topo da janela (não maximizada) reservada para redimensionar.
pub const TOP_RESIZE_DIP: i32 = 4;

struct View {
    controller: ICoreWebView2Controller,
    webview: ICoreWebView2,
}

#[derive(Default, Clone, Copy)]
struct MemSnapshot {
    browser_private: u64,
    processes: usize,
    sys_total: u64,
    sys_available: u64,
}

impl MemSnapshot {
    fn measure() -> Self {
        let fp = memory_probe::measure_tree(std::process::id());
        let sys = memory_probe::system_memory();
        MemSnapshot {
            browser_private: fp.private_bytes(),
            processes: fp.process_count(),
            sys_total: sys.map_or(0, |s| s.total_bytes),
            sys_available: sys.map_or(0, |s| s.available_bytes),
        }
    }
}

/// Comandos vindos da interface.
#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum Cmd {
    Ready,
    Navigate {
        text: String,
        #[serde(default)]
        new_tab: bool,
        /// Buscador escolhido só para esta pesquisa.
        #[serde(default)]
        engine: Option<String>,
    },
    /// Configurações e preferências.
    OpenSettings {
        #[serde(default)]
        section: String,
    },
    SetEngine { id: String },
    SetMemoryMode { mode: String },
    SetBookmarksBar { on: bool },
    ShieldAllowRemove { site: String },
    /// Liga/desliga uma lista (ou um grupo inteiro) do bloqueador.
    ShieldList { id: String, on: bool },
    ShieldUpdate,
    /// Volta a mostrar o que foi escondido com "Bloquear elemento" num site.
    ShieldUnhide { site: String },
    PickElement,
    /// Abre um pop-up (ou página) que foi bloqueado.
    OpenBlocked { url: String },
    /// Permite/bloqueia pop-ups no site da aba ativa, ou em `site`.
    PopupSite {
        #[serde(default)]
        site: String,
    },
    /// Navegador padrão.
    DefaultBrowser,
    /// "later" (pergunta de novo em alguns dias) ou "never".
    DefaultBrowserDismiss { when: String },
    /// Tira um site dos atalhos da Nova aba.
    TopSiteHide { host: String },
    /// Muda uma preferência (ver `features::Prefs`).
    SetPref { key: String, value: serde_json::Value },
    /// Páginas internas: "history", "downloads", "passwords".
    OpenInternal { page: String },
    NewWindow {
        #[serde(default)]
        private: bool,
    },
    Quit,
    /// "Fechar e cancelar" na pergunta sobre downloads em andamento.
    QuitAnyway,
    /// Resposta à pergunta "baixar vários arquivos?"; `None` = fechou sem responder.
    ManyDownloads {
        id: u64,
        #[serde(default)]
        allow: Option<bool>,
    },
    Print,
    SavePage,
    FindInPage,
    Translate,
    /// -1, +1 ou 0 (volta ao padrão).
    Zoom { step: i32 },
    Fullscreen,
    TaskManager,
    OpenDataDir,
    /// Senhas.
    Passwords,
    PasswordReveal { id: u64 },
    PasswordCopy { id: u64 },
    PasswordSave {
        id: u64,
        #[serde(default)]
        site: String,
        user: String,
        #[serde(default)]
        password: String,
    },
    PasswordRemove { id: u64 },
    PasswordNeverRemove { site: String },
    PasswordGenerate,
    PasswordsImport,
    /// Importar um CSV já lido (testes automatizados).
    PasswordsImportText { text: String },
    PasswordsExport,
    LoginAnswer {
        action: String,
        #[serde(default)]
        user: String,
    },
    /// Downloads.
    Downloads,
    /// A lista está na tela: os arquivos ainda existem?
    DownloadsCheck,
    DownloadAction {
        #[serde(default)]
        id: u64,
        action: String,
    },
    PickDownloadDir,
    /// Histórico e dados de sites.
    HistoryPage {
        #[serde(default)]
        q: String,
        limit: usize,
        #[serde(default)]
        menu: bool,
    },
    HistoryRemove { url: String },
    HistoryForget { host: String },
    ClearData { what: Vec<String>, hours: u32 },
    Permissions,
    /// `allow` ausente = volta a perguntar.
    PermissionSet { origin: String, kind: i32, allow: Option<bool> },
    SiteData {
        #[serde(default)]
        remove: Option<String>,
    },
    OpenInsecure { url: String },
    /// Resposta a "Restaurar as abas?", ou Histórico › Restaurar sessão anterior.
    RestoreSession { yes: bool },
    /// Favoritos.
    /// Favorita a página (ou acha o favorito dela) e abre a janelinha de edição.
    BookmarkStar { url: String, title: String },
    BookmarkAdd { url: String, title: String, parent: u64 },
    BookmarkFolder { title: String, parent: u64 },
    BookmarkRemove { id: u64 },
    BookmarkEdit { id: u64, title: String, #[serde(default)] url: String, parent: u64 },
    BookmarkMove { id: u64, parent: u64, before: Option<u64> },
    /// De quais navegadores dá para importar.
    BookmarkSources,
    /// Importa de um navegador (id) ou de um arquivo HTML ("file").
    BookmarkImport { source: String },
    /// Tira o botão "Importar favoritos" da barra.
    BookmarkImportHide,
    /// Extensões.
    ExtList,
    ExtAdd,
    /// Carregar extensão de uma pasta já conhecida (testes automatizados).
    ExtAddFolder { folder: String },
    ExtToggle { id: String, on: bool },
    ExtRemove { id: String },
    ExtOpen { id: String, page: String },
    /// Mouse parado numa aba: mostra a prévia embaixo dela (posição na interface, em DIP).
    TabPreview { id: TabId, x: f32, w: f32, top: f32, bottom: f32, title: String, url: String, status: String },
    TabPreviewHide,
    Activate { id: TabId },
    Close { id: TabId },
    CloseOthers { id: TabId },
    Duplicate { id: TabId },
    Back,
    Forward,
    Reload,
    Stop,
    Pin { id: TabId, on: bool },
    KeepAwake { id: TabId, on: bool },
    Mute { id: TabId, on: bool },
    /// Menus leves abertos (retângulos em DIP); vazio = nenhum.
    Float { on: bool, rects: Vec<[i32; 8]> },
    Sleep { id: TabId },
    SleepInactive,
    Overlay { open: bool },
    NewTab,
    Window { action: String },
    FocusPage,
    TopSites,
    /// Tela dividida: a aba ativa à esquerda, `id` à direita.
    Split { id: TabId },
    Unsplit,
    /// Clique na foto enquanto a aba recarrega.
    RestoreDone,
    PeekClose,
    PeekOpenTab,
    Reader,
    /// "" = idioma do sistema.
    SetLanguage { lang: String },
    Band { extra: i32 },
    Move { id: TabId, before: Option<TabId> },
    MoveToWorkspace { id: TabId, workspace: WorkspaceId },
    WorkspaceSwitch { id: WorkspaceId },
    WorkspaceCreate {
        name: String,
        icon: String,
        #[serde(default)]
        isolated: bool,
        #[serde(default)]
        private: bool,
    },
    WorkspaceRename { id: WorkspaceId, name: String, icon: String },
    WorkspaceDelete { id: WorkspaceId },
    ShieldSite,
    ShieldGlobal,
    ReopenClosed,
    /// Todas as abas do espaço numa pasta nova de favoritos (`title`).
    BookmarkAll { title: String },
    DevTools,
    Memory,
    HistoryQuery { q: String, seq: u64 },
    HistoryClear,
    WelcomeDone,
}

pub struct Browser {
    hwnd: HWND,
    env: ICoreWebView2Environment,
    ui: Option<View>,
    ui_ready: bool,
    /// O teclado está na interface (e não numa página)?
    ui_focused: bool,
    /// Abrir o "procurar" assim que a página receber o teclado.
    find_pending: bool,
    debug: bool,
    views: HashMap<TabId, View>,
    creating: HashSet<TabId>,
    new_windows: HashMap<TabId, (ICoreWebView2NewWindowRequestedEventArgs, ICoreWebView2Deferral)>,
    /// Downloads em andamento: a aba que pediu e o objeto do motor.
    download_ops: HashMap<u64, (TabId, ICoreWebView2DownloadOperation)>,
    download_list: downloads::Downloads,
    downloads_dirty: bool,
    downloads_sent: Option<Instant>,
    /// Abas fechadas com download em andamento: a página continua viva, escondida, até ele acabar
    /// (fechar a página mataria o download).
    parked: HashMap<TabId, View>,
    /// Perguntas "baixar vários arquivos?" esperando resposta.
    many_asks: HashMap<u64, (ICoreWebView2PermissionRequestedEventArgs, ICoreWebView2Deferral)>,
    /// O usuário já confirmou fechar com downloads em andamento.
    quit_anyway: bool,
    /// A barra de tarefas está mostrando progresso.
    taskbar_busy: bool,
    mode: WindowMode,
    /// (idioma, argumentos) com que o motor foi aberto: outra janela precisa usar os mesmos.
    engine: (String, String),
    disk: crate::disk::Disk,
    /// Downloads cujo arquivo não existe mais, e quando perguntamos.
    missing_files: HashSet<String>,
    missing_asked: std::cell::Cell<Option<Instant>>,
    /// Pedidos e respostas da thread que mede a memória.
    mem_tx: std::sync::mpsc::Sender<u64>,
    mem_rx: Receiver<(u64, MemSnapshot)>,
    mem_asked: u64,
    mem_seen: u64,
    vault: passwords::Vault,
    vault_locked: bool,
    pending_login: Option<PendingLogin>,
    /// Usuário digitado na primeira tela de um login em duas telas: aba → (origem, usuário).
    login_users: HashMap<TabId, (String, String)>,
    unlocked_until: Option<Instant>,
    owner_pending: Option<OwnerAct>,
    /// O Windows tem PIN/rosto/digital? (conferido uma vez)
    hello: Option<bool>,
    /// "Somente HTTPS": endereço http original da navegação em curso, por aba.
    insecure: HashMap<TabId, String>,
    /// Janela minimizada desde quando (ms de `now`).
    minimized: Option<u64>,
    /// Abas da tela congeladas porque a janela está minimizada há tempo.
    asleep: HashSet<TabId>,
    ticks: u32,
    /// Outro programa está na frente desde quando (ms de `now`), e se a memória já foi devolvida.
    away: Option<(u64, bool)>,
    /// Abas fora da tela que ainda vão devolver memória, e em que passo estão (ver `rest_when_unused`).
    to_trim: HashMap<TabId, u8>,
    /// Páginas visitadas por esta janela desde a última gravação do histórico.
    history_touched: HashSet<String>,
    /// Abas da vez anterior, que não foram reabertas.
    previous: Option<crate::model::SessionFile>,
    /// A pergunta "Restaurar as abas?" ainda não foi respondida.
    restore_asking: bool,
    /// Bloqueios ainda não somados ao total gravado.
    blocked_new: u64,
    model: Model,
    policy: PolicyConfig,
    clock: Instant,
    overlay: bool,
    fullscreen: Option<TabId>,
    state_dirty: bool,
    /// Último envio do estado à interface.
    state_sent: Option<Instant>,
    session_dirty: bool,
    data_dir: PathBuf,
    mem: MemSnapshot,
    shield_tx: std::sync::mpsc::Sender<ShieldJob>,
    shield_rx: Receiver<ShieldUpdate>,
    shield_settings: shield::ShieldSettings,
    /// Quando as listas foram baixadas (0 = ainda só as regras embutidas).
    shield_updated: u64,
    /// Baixando/compilando listas agora.
    shield_busy: bool,
    /// Abas prontas esperando o bloqueador carregar (frações de segundo, só na abertura).
    waiting_shield: Vec<TabId>,
    /// Abas cuja primeira página já tem os scripts do bloqueador sendo registrados.
    prepared: HashSet<TabId>,
    /// Endereços bloqueados a recolher na página, por aba (enviados em lote).
    gone: HashMap<TabId, Vec<String>>,
    /// Pop-ups barrados na página atual de cada aba.
    popups: HashMap<TabId, Vec<String>>,
    /// Aba em que o usuário está escolhendo um elemento para esconder.
    picking: Option<TabId>,
    is_default: bool,
    /// O usuário foi à tela do Windows: confere até esta hora se ele confirmou.
    default_pending: Option<Instant>,
    closing: bool,
    /// Memória do browser antes de um lote de descartes (medida no tick seguinte).
    /// Memória antes de um descarte e o número da última medição pedida até ali.
    discard_baseline: Option<(u64, u64)>,
    /// Total medido de memória liberada ao dormir abas.
    freed_bytes: u64,
    /// Posição/estilo da janela antes da tela cheia.
    saved_placement: Option<(windows::Win32::UI::WindowsAndMessaging::WINDOWPLACEMENT, isize)>,
    history: History,
    history_dirty: bool,
    /// Primeiro uso (sem sessão salva): mostra as boas-vindas.
    first_run: bool,
    /// Pedido de sobreposição aguardando a captura da página.
    overlay_pending: bool,
    /// Menus abertos por cima da página viva (DIP: x, y, largura, altura e os 4 raios dos cantos).
    /// A interface cobre a janela, mas recortada só nesses retângulos: o vídeo continua tocando.
    float: Vec<[i32; 8]>,
    float_on: bool,
    /// Janela do motor da interface (para recortar) e se o recorte está aplicado.
    ui_host: Option<windows::Win32::Foundation::HWND>,
    ui_clipped: bool,
    /// Quando a interface foi pedida ao motor (para pedir de novo se não vier).
    ui_asked: Instant,
    /// Quedas recentes do motor, e se falta avisar o usuário da última.
    engine_deaths: Vec<Instant>,
    engine_notice: bool,
    maximized: bool,
    dark: bool,
    /// Altura extra da faixa superior (barra de avisos), em DIP.
    band_extra: i32,
    settings: Settings,
    /// Fotos das abas que saíram de vista (mostradas ao reabrir uma aba que dormiu).
    snapshots: HashMap<TabId, String>,
    snapshot_order: std::collections::VecDeque<TabId>,
    /// Abas saindo de vista que ainda estão sendo fotografadas (escondidas só depois da foto:
    /// o motor não entrega a imagem de uma página escondida).
    leaving: HashMap<TabId, Instant>,
    /// Aba reabrindo atrás da foto, e desde quando.
    restoring: Option<(TabId, Instant)>,
    preview: TabPreview,
    /// O que a prévia está mostrando: (aba, pedido da interface).
    preview_for: Option<(TabId, PreviewAt)>,
    /// Tela dividida: (esquerda, direita).
    split: Option<(TabId, TabId)>,
    peek: Option<Peek>,
    bookmarks: Bookmarks,
    /// Ícone de cada site (por host).
    site_icons: SiteIcons,
    site_icons_dirty: bool,
    /// Pedidos à thread que baixa ícones, e as respostas dela.
    icon_tx: std::sync::mpsc::Sender<site_icons::Job>,
    icon_rx: Receiver<(site_icons::Job, Option<String>)>,
    /// Hosts já pedidos nesta execução (não repete tentativas que falharam).
    icon_requested: HashSet<String>,
}

/// Pedido de prévia: onde está a aba e o que escrever.
#[derive(Clone)]
struct PreviewAt {
    rect: (f32, f32, f32, f32),
    title: String,
    url: String,
    status: String,
}

/// Quantas fotos de abas guardar (cada uma ~100–300 KB; foco em PCs fracos).
const MAX_SNAPSHOTS: usize = 20;

/// Id reservado para a webview da pré-visualização de links (as abas começam em 2).
const PEEK_ID: TabId = 0;
/// Id reservado para a webview da interface (nos avisos de falha).
pub const UI_ID: TabId = TabId::MAX;

/// Temporizador da recuperação do motor.
pub const TIMER_ENGINE: usize = 77;
/// Espera depois da queda: pedido feito enquanto o motor antigo ainda termina se perde sem erro.
const ENGINE_WAIT_MS: u32 = 300;
/// Sem interface depois disto, pede de novo.
const ENGINE_RETRY_MS: u32 = 5_000;

/// Pré-visualização de link aberta sobre a página.
struct Peek {
    url: String,
    source: TabId,
    view: Option<View>,
}

/// Preferências do usuário (settings.json).
#[derive(Default, serde::Serialize, Deserialize)]
pub(crate) struct Settings {
    /// Idioma da interface escolhido pelo usuário (None = o do sistema).
    #[serde(default)]
    language: Option<String>,
    /// Buscador padrão (id em `search::ENGINES`).
    #[serde(default)]
    search_engine: Option<String>,
    /// "auto" (pela RAM), "max" (economia máxima), "balanced" (equilibrado) ou "off".
    #[serde(default)]
    memory_mode: Option<String>,
    #[serde(default)]
    bookmarks_bar: bool,
    /// O botão "Importar favoritos" já foi usado ou dispensado.
    #[serde(default)]
    import_done: bool,
    /// Extensões carregadas: id → pasta (para achar popup/opções no manifest).
    #[serde(default)]
    extensions: std::collections::BTreeMap<String, String>,
    /// Listas do bloqueador que o usuário mudou (id → ligada).
    #[serde(default)]
    shield_lists: std::collections::BTreeMap<String, bool>,
    /// "Bloquear elemento": site → seletores.
    #[serde(default)]
    hidden_elements: std::collections::BTreeMap<String, Vec<String>>,
    /// Anúncios e rastreadores bloqueados desde sempre.
    #[serde(default)]
    blocked_total: u64,
    /// Não perguntar sobre navegador padrão antes desta hora (Unix; u64::MAX = nunca).
    #[serde(default)]
    default_ask_after: u64,
    /// Sites tirados dos atalhos da Nova aba.
    #[serde(default)]
    hidden_sites: std::collections::BTreeSet<String>,
    #[serde(default)]
    prefs: Prefs,
    /// Zoom escolhido em cada site.
    #[serde(default)]
    site_zoom: std::collections::BTreeMap<String, f64>,
    /// Exceções do bloqueador (antes ficavam no arquivo da sessão).
    #[serde(default)]
    shield: Option<shield::ShieldSettings>,
}

impl Settings {
    /// Listas do bloqueador em uso.
    fn shield_ids(&self) -> Vec<String> {
        shield::lists::CATALOG.iter().filter(|l| *self.shield_lists.get(l.id).unwrap_or(&l.default_on)).map(|l| l.id.to_string()).collect()
    }
}

/// "Agora não" na pergunta de navegador padrão: pergunta de novo depois disto.
const DEFAULT_SNOOZE_SECS: u64 = 14 * 24 * 3600;
/// Limite de elementos escondidos por site.
const MAX_HIDDEN_PER_SITE: usize = 200;

/// Páginas internas (desenhadas pela interface, sem motor): pluma://settings etc.
pub fn is_internal(url: &str) -> bool {
    url.starts_with("pluma://")
}

impl Browser {
    pub fn new(
        hwnd: HWND,
        env: ICoreWebView2Environment,
        data_dir: PathBuf,
        policy: PolicyConfig,
        dark: bool,
        mode: WindowMode,
        engine: (String, String),
    ) -> Self {
        let clock = Instant::now();
        let data_dir_for_history = data_dir.clone();
        // Thread que baixa ícones de sites ainda não visitados (ex.: buscadores).
        let (icon_tx, icon_jobs) = std::sync::mpsc::channel::<site_icons::Job>();
        let (icon_done, icon_rx) = std::sync::mpsc::channel::<(site_icons::Job, Option<String>)>();
        {
            let tmp = data_dir.join(if mode == WindowMode::Main { "icons-tmp".into() } else { format!("icons-tmp-{}", std::process::id()) });
            let hwnd_raw = hwnd.0 as isize;
            std::thread::spawn(move || {
                while let Ok(job) = icon_jobs.recv() {
                    let icon = site_icons::fetch(&job, &tmp);
                    if icon_done.send((job, icon)).is_err() {
                        break;
                    }
                    unsafe {
                        let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                            Some(HWND(hwnd_raw as *mut _)),
                            crate::win::WM_ICONS_READY,
                            Default::default(),
                            Default::default(),
                        );
                    }
                }
            });
        }
        let wake = |msg: u32| {
            let hwnd_raw = hwnd.0 as isize;
            move || unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(Some(HWND(hwnd_raw as *mut _)), msg, Default::default(), Default::default());
            }
        };
        // Medir percorre todos os processos da máquina: fora da thread da janela.
        let (mem_tx, mem_jobs) = std::sync::mpsc::channel::<u64>();
        let (mem_done, mem_rx) = std::sync::mpsc::channel();
        let mem_wake = wake(crate::win::WM_MEMORY);
        std::thread::spawn(move || {
            while let Ok(n) = mem_jobs.recv() {
                if mem_done.send((n, MemSnapshot::measure())).is_err() {
                    break;
                }
                mem_wake();
            }
        });
        let settings: Settings = storage::load_json(&data_dir, "settings.json").unwrap_or_default();
        let (shield_tx, shield_jobs) = std::sync::mpsc::channel::<ShieldJob>();
        let (shield_done, shield_rx) = std::sync::mpsc::channel::<ShieldUpdate>();
        {
            let (dir, ids, hwnd_raw) = (data_dir.clone(), settings.shield_ids(), hwnd.0 as isize);
            std::thread::spawn(move || {
                storage::shield_worker(&dir, ids, shield_jobs, mode == WindowMode::Main, |update| {
                    let ok = shield_done.send(update).is_ok();
                    unsafe {
                        let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                            Some(HWND(hwnd_raw as *mut _)),
                            crate::win::WM_SHIELD_READY,
                            Default::default(),
                            Default::default(),
                        );
                    }
                    ok
                });
            });
        }
        let session = storage::load_session(&data_dir);
        let first_run = session.is_none() && mode == WindowMode::Main;
        let shield_settings = settings
            .shield
            .clone()
            .or_else(|| session.as_ref().and_then(|s| s.shield.clone()))
            .unwrap_or(shield::ShieldSettings { enabled: true, ..Default::default() });
        // Janelas extras começam vazias; a principal volta como o usuário escolheu. Sem "Continuar
        // de onde parei", as abas de antes ficam guardadas, e só são oferecidas se o Pluma não
        // foi fechado pelo usuário.
        let (mut previous, mut restore_asking) = (None, false);
        let session = session.filter(|_| mode == WindowMode::Main).map(|mut s| {
            if settings.prefs.on_start != "restore" {
                let had_tabs = features::web_tabs(&s).next().is_some();
                if had_tabs {
                    let _ = storage::save_json(&data_dir_for_history, storage::PREVIOUS, &s);
                    previous = Some(s.clone());
                } else {
                    previous = storage::load_json(&data_dir_for_history, storage::PREVIOUS);
                }
                // `asking`: caiu de novo antes de o usuário responder; as abas são as de antes.
                restore_asking = !s.clean && (had_tabs || s.asking) && previous.is_some();
                s.tabs.retain(|t| t.pinned);
            }
            s
        });
        let model = session.map(|s| Model::from_session(s, 0)).unwrap_or_else(|| {
            let mut m = Model::new();
            m.workspaces[0].name = default_workspace_name().to_string();
            if mode == WindowMode::Private {
                m.make_private(std::process::id() as u64);
            }
            m
        });
        let download_list = downloads::Downloads::load(&data_dir_for_history);
        let history: History = storage::load_json(&data_dir_for_history, "history.json").unwrap_or_default();
        let bookmarks: crate::bookmarks::Bookmarks = storage::load_json(&data_dir_for_history, "bookmarks.json").unwrap_or_default();
        let (vault, vault_locked) = match passwords::load(&data_dir_for_history) {
            passwords::Loaded::Ok(v) => (v, false),
            passwords::Loaded::Locked => (Default::default(), true),
        };
        let json = |v: serde_json::Result<serde_json::Value>| v.unwrap_or_default();
        let known = vec![
            ("settings.json", json(serde_json::to_value(&settings))),
            ("bookmarks.json", json(serde_json::to_value(&bookmarks))),
            ("passwords.dat", json(serde_json::to_value(&vault))),
            ("downloads.json", json(serde_json::to_value(&download_list.items))),
            ("history.json", json(serde_json::to_value(&history))),
        ];
        let disk = crate::disk::Disk::start(data_dir_for_history.clone(), known, wake(crate::win::WM_DISK));
        Browser {
            hwnd,
            env,
            ui: None,
            ui_ready: false,
            ui_focused: true,
            find_pending: false,
            debug: std::env::var_os("PLUMA_DEBUG").is_some(),
            views: HashMap::new(),
            creating: HashSet::new(),
            new_windows: HashMap::new(),
            download_ops: HashMap::new(),
            download_list,
            downloads_dirty: false,
            downloads_sent: None,
            parked: HashMap::new(),
            many_asks: HashMap::new(),
            quit_anyway: false,
            taskbar_busy: false,
            mode,
            engine,
            disk,
            missing_files: HashSet::new(),
            missing_asked: Default::default(),
            mem_tx,
            mem_rx,
            mem_asked: 0,
            mem_seen: 0,
            vault,
            vault_locked,
            pending_login: None,
            login_users: HashMap::new(),
            unlocked_until: None,
            owner_pending: None,
            hello: None,
            insecure: HashMap::new(),
            minimized: None,
            asleep: HashSet::new(),
            ticks: 0,
            away: None,
            to_trim: HashMap::new(),
            history_touched: HashSet::new(),
            previous,
            restore_asking,
            blocked_new: 0,
            model,
            policy,
            clock,
            overlay: false,
            fullscreen: None,
            state_dirty: true,
            state_sent: None,
            session_dirty: false,
            data_dir,
            mem: MemSnapshot::default(),
            shield_tx,
            shield_rx,
            shield_settings,
            shield_updated: 0,
            shield_busy: true,
            waiting_shield: Vec::new(),
            prepared: HashSet::new(),
            gone: HashMap::new(),
            popups: HashMap::new(),
            picking: None,
            is_default: default_browser::is_default(),
            default_pending: None,
            closing: false,
            discard_baseline: None,
            freed_bytes: 0,
            saved_placement: None,
            history,
            history_dirty: false,
            first_run,
            overlay_pending: false,
            float: Vec::new(),
            float_on: false,
            ui_host: None,
            ui_clipped: false,
            ui_asked: Instant::now(),
            engine_deaths: Vec::new(),
            engine_notice: false,
            maximized: false,
            dark,
            band_extra: 0,
            settings,
            snapshots: HashMap::new(),
            snapshot_order: Default::default(),
            leaving: HashMap::new(),
            restoring: None,
            preview: TabPreview::default(),
            preview_for: None,
            split: None,
            peek: None,
            bookmarks,
            site_icons: storage::load_json(&data_dir_for_history, "icons.json").unwrap_or_default(),
            site_icons_dirty: false,
            icon_tx,
            icon_rx,
            icon_requested: HashSet::new(),
        }
    }

    fn now(&self) -> u64 {
        self.clock.elapsed().as_millis() as u64
    }

    /// Inicia a interface e abre as URLs da linha de comando: a primeira em primeiro plano,
    /// as demais carregando em segundo plano (como Ctrl+clique).
    pub fn start(&mut self, open_urls: Vec<String>) {
        self.ask_ui();
        self.ask_memory();
        self.apply_memory_mode();
        // Marca já que o Pluma está aberto: se ele cair antes da primeira gravação, dá para saber.
        self.save_session();
        if self.vault_locked {
            self.warn_vault_locked();
        }
        self.apply_prefs();
        default_browser::repair(self.is_pt());
        if open_urls.is_empty() && self.mode == WindowMode::Main {
            let home = self.settings.prefs.home_url.trim().to_string();
            match self.settings.prefs.on_start.as_str() {
                "home" if !home.is_empty() => return self.open_links(vec![home]),
                // Havia abas fixadas: elas ficam, e a Nova aba vem na frente.
                "home" | "newtab" if self.model.active_tab().is_some() => return self.new_empty_tab(),
                _ => {}
            }
        }
        self.open_links(open_urls);
    }

    fn ask_ui(&mut self) {
        self.ui_asked = Instant::now();
        if let Err(e) = views::create_controller(&self.env, self.hwnd, Event::UiCreated) {
            crate::watchdog::note(&format!("interface não criada: {e}"));
        }
    }

    /// Joga fora a interface; as páginas não são tocadas.
    fn drop_ui(&mut self) {
        if let Some(ui) = self.ui.take() {
            unsafe {
                let _ = ui.controller.Close();
            }
        }
        self.ui_ready = false;
        self.ui_host = None;
        self.ui_clipped = false;
        self.float.clear();
        self.float_on = false;
        self.overlay = false;
        self.overlay_pending = false;
        self.restoring = None;
        self.band_extra = 0;
        self.close_peek();
    }

    fn recreate_ui(&mut self) {
        self.drop_ui();
        self.ask_ui();
        self.layout();
    }

    fn engine_timer(&self, ms: u32) {
        unsafe {
            windows::Win32::UI::WindowsAndMessaging::SetTimer(Some(self.hwnd), TIMER_ENGINE, ms, None);
        }
    }

    /// Abre um motor novo e pede a interface a ele; repete até ela vir.
    fn open_engine(&mut self) {
        if self.ui.is_some() || self.closing {
            return;
        }
        match views::create_environment(&self.data_dir.join("webview2"), &self.engine.1, &self.engine.0) {
            Ok(env) => self.env = env,
            Err(e) => crate::watchdog::note(&format!("motor não abriu: {e}")),
        }
        self.ask_ui();
        self.engine_timer(ENGINE_RETRY_MS);
    }

    /// O processo principal do motor morreu, e com ele todas as páginas e a interface: abre outro
    /// motor, refaz a interface e recarrega a aba em uso (as outras voltam ao serem abertas).
    fn revive_engine(&mut self) {
        if self.closing {
            return;
        }
        views::ENGINE_EPOCH.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.engine_deaths.retain(|t| t.elapsed() < Duration::from_secs(90));
        self.engine_deaths.push(Instant::now());
        crate::watchdog::note("o motor do browser caiu: recriando");
        // Downloads em andamento morreram junto: ficam como interrompidos (dá para baixar de novo).
        for (id, _) in std::mem::take(&mut self.download_ops) {
            if let Some(d) = self.download_list.items.iter_mut().find(|d| d.id == id && d.running()) {
                d.state = downloads::State::Failed;
                d.can_resume = false;
            }
            self.downloads_dirty = true;
        }
        if self.fullscreen.is_some() {
            self.exit_fullscreen();
        }
        self.parked.clear();
        self.many_asks.clear();
        self.creating.clear();
        self.new_windows.clear();
        self.waiting_shield.clear();
        self.asleep.clear();
        self.to_trim.clear();
        let ids: Vec<_> = self.views.keys().copied().collect();
        for id in ids {
            self.drop_view(id);
        }
        self.engine_notice = true;
        self.drop_ui();
        self.engine_timer(ENGINE_WAIT_MS);
        // A aba em uso volta quando a interface estiver pronta (ver `Cmd::Ready`).
        self.changed(true);
    }

    /// Rede de segurança: interface que não veio, ou motor morto sem aviso.
    fn check_engine(&mut self) {
        let dead = match &self.ui {
            Some(ui) => !views::engine_alive(&ui.webview),
            None => self.ui_asked.elapsed() > Duration::from_secs(30),
        };
        if dead {
            self.revive_engine();
        }
    }

    /// Abre endereços pedidos por fora (linha de comando, links clicados em outros programas).
    fn open_links(&mut self, open_urls: Vec<String>) {
        let engine = self.engine_id();
        let urls: Vec<String> = open_urls.iter().map(|u| external_url(u).unwrap_or_else(|| search::resolve(u, &engine, None))).filter(|u| !u.is_empty()).collect();
        let mut urls = urls.into_iter();
        match urls.next() {
            Some(first) => {
                self.open_url(&first, true);
                let mut after = self.model.active_tab();
                for url in urls {
                    let now = self.now();
                    let id = self.model.open_tab(&url, after, false, now);
                    self.create_view(id);
                    after = Some(id);
                }
            }
            None => self.show_active(),
        }
    }

    // =====================================================================
    // Eventos
    // =====================================================================

    pub fn handle(&mut self, event: Event) {
        match event {
            Event::Resize => {
                self.hide_preview();
                self.layout();
            }
            Event::HidePreview => self.hide_preview(),
            Event::Tick => self.tick(),
            Event::EngineTimer => self.open_engine(),
            Event::Close => self.close_window(),
            Event::ShieldReady => self.shield_ready(),
            Event::Disk => self.disk_news(),
            Event::Memory => self.memory_ready(),
            Event::Activated => self.disk.check(),
            Event::UiCreated(result) => self.ui_created(result),
            Event::UiMessage(json) => self.ui_message(&json),
            Event::TabCreated(id, result) => self.tab_created(id, result),
            Event::TabReady(id) => self.tab_ready(id),
            Event::Source(PEEK_ID, url) => {
                if let Some(p) = self.peek.as_mut() {
                    p.url = url.clone();
                    self.post_ui(json!({ "type": "peekUrl", "url": url }));
                }
            }
            Event::Source(id, url) if url.starts_with("chrome-search://local-ntp") || url.starts_with("edge://newtab") => {
                // A página interna de nova aba do motor (ex.: quando a página de uma extensão desligada some):
                // vira a "Nova aba" do próprio Pluma, sem motor carregado.
                self.drop_view(id);
                if let Some(t) = self.model.tab_mut(id) {
                    t.data.url.clear();
                    t.data.title.clear();
                    t.data.favicon = None;
                }
                if self.model.active_tab() == Some(id) {
                    self.show_active();
                }
                self.changed(true);
            }
            Event::Source(id, url) => {
                if let Some(t) = self.model.tab_mut(id) {
                    t.data.url = url;
                }
                self.apply_zoom(id);
                self.changed(true);
            }
            Event::Title(id, title) => {
                let private = self.model.is_private(id);
                if let Some(t) = self.model.tab_mut(id) {
                    t.data.title = title;
                    if !private {
                        self.history.set_title(&t.data.url, &t.data.title);
                        self.history_touched.insert(t.data.url.clone());
                        self.history_dirty = true;
                    }
                }
                if self.model.active_tab() == Some(id) {
                    self.update_title();
                }
                self.changed(true);
            }
            Event::History(id, back, fwd) => {
                if let Some(t) = self.model.tab_mut(id) {
                    t.can_go_back = back;
                    t.can_go_forward = fwd;
                }
                self.changed(false);
            }
            Event::NavStarting(id) => {
                if let Some(t) = self.model.tab_mut(id) {
                    t.loading = true;
                    t.reset_document_signals();
                }
                self.popups.remove(&id);
                self.gone.remove(&id);
                self.picking = self.picking.filter(|p| *p != id);
                self.changed(false);
            }
            Event::OpenExternal(urls) => {
                self.bring_to_front();
                if !urls.is_empty() {
                    self.open_links(urls);
                }
            }
            Event::NavCompleted { tab: id, ok, canceled } => {
                if self.restoring.is_some_and(|(r, _)| r == id) {
                    self.end_restoring();
                }
                if let Some(t) = self.model.tab_mut(id) {
                    t.loading = false;
                }
                self.to_trim.insert(id, 0); // se estiver fora da tela, devolve a memória do carregamento
                // A janela já mostrou uma página: daqui em diante é uma aba como as outras.
                POPUPS.with(|p| p.borrow_mut().remove(&id));
                if let (true, false, Some(t)) = (ok, self.model.is_private(id), self.model.tab(id)) {
                    self.history.visit(&t.data.url, &t.data.title, storage::unix_now());
                    self.history_touched.insert(t.data.url.clone());
                    self.history_dirty = true;
                }
                // A navegação http que trocamos por https também termina "cancelada": essa não conta.
                if let Some(url) = if canceled { None } else { self.insecure.remove(&id) } {
                    // A versão https não abriu: quem decide se vale abrir sem proteção é o usuário.
                    if !ok {
                        self.post_ui(json!({ "type": "insecure", "url": url }));
                    }
                }
                self.changed(false);
            }
            Event::Favicon(id, data) => {
                // Enviado à parte (não no estado completo): imagens não trafegam a cada atualização.
                self.post_ui(json!({ "type": "favicon", "id": id, "data": data }));
                let private = self.model.is_private(id);
                if let Some(t) = self.model.tab_mut(id) {
                    if !data.is_empty() && !private {
                        if let Some(host) = site_icons::host_key(&t.data.url) {
                            self.site_icons_dirty |= self.site_icons.set(host, data.clone());
                        }
                    }
                    t.data.favicon = (!data.is_empty()).then_some(data);
                }
                self.session_dirty = true;
            }
            Event::IconsReady => {
                let mut changed = false;
                while let Ok((job, icon)) = self.icon_rx.try_recv() {
                    let Some(icon) = icon else { continue };
                    changed |= if job.large { self.site_icons.set_large(job.host, icon) } else { self.site_icons.set(job.host, icon) };
                }
                if changed {
                    self.site_icons_dirty = true;
                    self.send_settings();
                    self.send_bookmarks();
                    self.send_top_sites();
                }
            }
            Event::Audio(id, playing) => {
                if let Some(t) = self.model.tab_mut(id) {
                    t.audible = playing;
                }
                self.changed(false);
            }
            Event::NewWindow { opener, uri, background, args, deferral } => {
                let now = self.now();
                let id = self.model.open_tab(&uri, Some(opener), false, now);
                if let Some(url) = self.model.tab(opener).map(|t| t.data.url.clone()) {
                    POPUPS.with(|p| p.borrow_mut().insert(id, url));
                }
                self.new_windows.insert(id, (args, deferral));
                if background && !self.settings.prefs.switch_to_new {
                    self.create_view(id);
                } else {
                    self.activate(id);
                }
                self.changed(true);
            }
            Event::ContentMessage(id, json) => self.content_message(id, &json),
            Event::Blocked(id, url) => {
                if let Some(t) = self.model.tab_mut(id) {
                    t.blocked += 1;
                }
                self.blocked_new += 1;
                if let Some(url) = url {
                    self.gone.entry(id).or_default().push(url);
                }
                self.changed(false);
            }
            Event::PopupBlocked(id, url) => self.popup_blocked(id, url),
            Event::NavBlocked { tab, url, popup } => {
                if popup {
                    // Janela que se revelou anúncio: fecha e conta na aba que a abriu.
                    let opener = POPUPS.with(|p| p.borrow_mut().remove(&tab));
                    let from = self.model.tabs.iter().find(|t| Some(&t.data.url) == opener.as_ref()).map(|t| t.data.id);
                    self.close_tab(tab);
                    if let Some(from) = from {
                        self.activate(from);
                        self.popup_blocked(from, url);
                    }
                } else {
                    // A aba continua na página em que estava.
                    let still = self.views.get(&tab).map(|v| views::source(&v.webview)).filter(|u| u.starts_with("http"));
                    if let Some(t) = self.model.tab_mut(tab) {
                        t.loading = false;
                        if let Some(u) = still {
                            t.data.url = u;
                        }
                    }
                    self.post_ui(json!({ "type": "danger", "url": url }));
                    self.changed(false);
                }
            }
            Event::PickElement(id) => self.pick_element(id),
            Event::MediaPermission(id) => {
                if let Some(t) = self.model.tab_mut(id) {
                    t.capturing_media = true;
                }
            }
            Event::DownloadStarting { tab, args, deferral } => self.download_starting(tab, args, deferral),
            Event::DownloadChanged(id) => self.download_changed(id),
            Event::ManyDownloads { tab, args, deferral } => self.ask_many_downloads(tab, args, deferral),
            Event::Login { tab, source, json } => self.login_message(tab, &source, &json),
            Event::AuthDone(ok) => self.auth_done(ok),
            Event::Zoom(id, z) => self.zoom_changed(id, z),
            Event::Upgrade { tab, url, again } => self.upgrade(tab, url, again),
            Event::DataCleared { exit } => self.data_cleared(exit),
            Event::Permissions(items) => {
                let items: Vec<_> = items.into_iter().map(|(origin, kind, allow)| json!({ "origin": origin, "kind": kind, "allow": allow })).collect();
                self.post_ui(json!({ "type": "permissions", "items": items }));
            }
            Event::SiteData(items) => {
                let items: Vec<_> = items.into_iter().map(|(site, count)| json!({ "site": site, "count": count })).collect();
                self.post_ui(json!({ "type": "siteData", "items": items }));
            }
            Event::ProcessFailed(id, kind, epoch) => {
                if epoch != views::ENGINE_EPOCH.load(std::sync::atomic::Ordering::Relaxed) {
                    return;
                }
                let render = COREWEBVIEW2_PROCESS_FAILED_KIND(kind);
                if render == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED {
                    // Morreu o motor inteiro: abas e interface.
                    self.revive_engine();
                } else if render == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED || render == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE {
                    if id == UI_ID {
                        // Só a interface caiu ou parou: as páginas continuam vivas.
                        crate::watchdog::note(&format!("interface caiu ou parou (tipo {kind}): recriando"));
                        self.recreate_ui();
                    } else if let Some(t) = self.model.tab_mut(id) {
                        t.crashed = true;
                        t.loading = false;
                    }
                }
                // Os outros processos (vídeo, rede...) o próprio motor reabre.
                self.changed(false);
            }
            Event::Suspended(id, ok) => {
                if ok && self.minimized.is_some() && self.visible_tabs().contains(&id) {
                    self.asleep.insert(id);
                }
                if let Some(t) = self.model.tab_mut(id) {
                    if ok && t.state == TabState::Background {
                        t.state = TabState::Frozen;
                    }
                }
                self.changed(false);
            }
            Event::FullScreen(id, on) => {
                if on && self.model.active_tab() == Some(id) {
                    self.fullscreen = Some(id);
                    self.set_window_fullscreen(true);
                } else if !on && self.fullscreen == Some(id) {
                    self.exit_fullscreen();
                }
                self.layout();
            }
            Event::Shortcut(sc) => self.shortcut(sc),
            Event::Peek { source, url } => self.open_peek(source, url),
            Event::Extensions(items) => {
                // Só as extensões que o usuário carregou (as internas do motor, como o leitor de PDF, ficam de fora).
                let items: Vec<_> = items
                    .into_iter()
                    .filter(|e| self.settings.extensions.contains_key(&e.id))
                    .map(|e| {
                        let popup = self.extension_page(&e.id, "popup").is_some();
                        let options = self.extension_page(&e.id, "options").is_some();
                        json!({ "id": e.id, "name": e.name, "enabled": e.enabled, "popup": popup, "options": options })
                    })
                    .collect();
                self.post_ui(json!({ "type": "extensions", "items": items }));
            }
            Event::ExtensionAdded { folder, result } => match result {
                Ok(id) => {
                    self.settings.extensions.insert(id, folder);
                    self.save_settings();
                    self.toast(if self.is_pt() { "Extensão carregada." } else { "Extension loaded." });
                    if let Some(p) = self.ui.as_ref().and_then(|u| views::extension_profile(&u.webview)) {
                        views::list_extensions(&p);
                    }
                }
                Err(e) => self.toast(&format!("{}: {e}", if self.is_pt() { "Não foi possível carregar a extensão" } else { "Could not load the extension" })),
            },
            Event::SplitLink { source, url } => {
                let now = self.now();
                let id = self.model.open_tab(&url, Some(source), false, now);
                if self.model.active_tab() != Some(source) {
                    self.activate(source);
                }
                self.split_with(id);
            }
            Event::Escape { page } => {
                if self.peek.is_some() {
                    self.post_ui(json!({ "type": "peek", "url": "" }));
                    self.close_peek();
                } else if page && self.fullscreen.is_none() && self.model.active_tab().and_then(|id| self.model.tab(id)).is_some_and(|t| t.loading) {
                    self.command(Cmd::Stop);
                }
            }
            Event::Snapshot(id, data) => {
                self.finish_leaving(id);
                if !data.is_empty() && self.model.tab(id).is_some() {
                    self.snapshot_order.retain(|t| *t != id);
                    self.snapshot_order.push_back(id);
                    self.snapshots.insert(id, data);
                    if self.preview_for.as_ref().is_some_and(|(p, _)| *p == id) {
                        self.show_preview(); // a foto chegou com a prévia já aberta
                    }
                    while self.snapshot_order.len() > MAX_SNAPSHOTS {
                        if let Some(old) = self.snapshot_order.pop_front() {
                            self.snapshots.remove(&old);
                        }
                    }
                }
            }
            Event::DomReady(id) => {
                self.page_extras(id);
                if self.restoring.is_some_and(|(r, _)| r == id) {
                    self.end_restoring();
                }
            }
            Event::UiFocused => self.ui_focused = true,
            Event::WindowFocused => {
                // Volta para onde o teclado estava antes de a janela perder a frente.
                if self.ui_focused || self.overlay || self.active_view().is_none() {
                    self.focus_ui();
                } else {
                    self.focus_active();
                }
            }
            Event::Focused(id) => {
                self.ui_focused = false;
                // Clique na página com um menu aberto por cima: fecha o menu, como nos outros browsers.
                if self.float_on {
                    self.post_ui(json!({ "type": "pageClick" }));
                }
                if std::mem::take(&mut self.find_pending) {
                    views::press_ctrl('F');
                }
                // Clique no outro painel da tela dividida: ele vira a aba ativa (barra de endereço segue).
                let active = self.model.active_tab();
                if active != Some(id) && self.split.is_some_and(|(a, b)| (a == id || b == id) && (Some(a) == active || Some(b) == active)) {
                    let now = self.now();
                    self.model.activate(id, now);
                    self.update_title();
                    self.changed(false);
                }
            }
            Event::Backdrop(data) => {
                if self.overlay_pending {
                    self.overlay_pending = false;
                    self.post_ui(json!({ "type": "backdrop", "data": data }));
                    self.overlay = true;
                    self.layout();
                    self.focus_ui();
                }
            }
        }
    }

    fn changed(&mut self, session: bool) {
        self.state_dirty = true;
        self.session_dirty |= session;
    }

    /// Chamado depois de processar a fila: envia o estado à interface uma vez só.
    pub fn flush(&mut self) {
        for (id, urls) in std::mem::take(&mut self.gone) {
            if let Some(v) = self.views.get(&id) {
                views::post_json(&v.webview, &json!({ "pluma": "gone", "urls": urls }).to_string());
            }
        }
        if self.downloads_dirty && self.ui_ready {
            if self.downloads_sent.is_some_and(|t| t.elapsed().as_millis() < 250) {
                crate::win::flush_later(self.hwnd);
            } else {
                self.downloads_sent = Some(Instant::now());
                self.downloads_dirty = false;
                self.send_downloads();
                self.update_taskbar();
            }
        }
        // No máximo um envio a cada 60 ms: carregar uma página gera dezenas de mudanças seguidas.
        if self.state_dirty && self.ui_ready {
            if self.state_sent.is_some_and(|t| t.elapsed().as_millis() < 60) {
                crate::win::flush_later(self.hwnd);
                return;
            }
            self.state_sent = Some(Instant::now());
            self.state_dirty = false;
            self.send_state();
        }
    }

    fn tick(&mut self) {
        if self.closing {
            return self.finish_closing(); // a limpeza ao sair demorou demais
        }
        // Só para testar o vigia de travamentos: segura a janela uma vez (PLUMA_TEST_HANG_MS).
        if let Some(ms) = std::env::var("PLUMA_TEST_HANG_MS").ok().and_then(|v| v.parse::<u64>().ok()).filter(|_| self.ticks == 2) {
            crate::watchdog::step("teste de travamento");
            std::thread::sleep(std::time::Duration::from_millis(ms));
        }
        // Foto que não veio: esconde a aba mesmo assim.
        let stuck: Vec<_> = self.leaving.iter().filter(|(_, since)| since.elapsed().as_secs() >= 3).map(|(id, _)| *id).collect();
        for id in stuck {
            self.finish_leaving(id);
        }
        // Página lenta demais: não deixa a foto na frente para sempre.
        if self.restoring.is_some_and(|(_, since)| since.elapsed().as_secs() >= 8) {
            self.end_restoring();
        }
        if self.default_pending.is_some_and(|t| t < Instant::now()) {
            self.default_pending = None;
        } else if self.default_pending.is_some() && default_browser::is_default() {
            self.default_pending = None;
            self.is_default = true;
            self.toast(if self.is_pt() { "Pronto: o Pluma agora é o seu navegador padrão." } else { "Done: Pluma is now your default browser." });
            self.send_settings();
            self.changed(false);
        }
        // Medir a memória percorre todos os processos da máquina: minimizado, uma vez a cada 30 s basta.
        self.ticks = self.ticks.wrapping_add(1);
        if self.minimized.is_none() || self.ticks.is_multiple_of(6) || self.discard_baseline.is_some() {
            self.ask_memory();
        }
        crate::watchdog::step("conferir motor");
        self.check_engine();
        crate::watchdog::step("política das abas");
        self.run_policy();
        crate::watchdog::step("descanso");
        self.rest_when_unused();
        crate::watchdog::step("salvar sessão");
        if self.session_dirty {
            self.save_session();
            self.write_settings();
        }
        crate::watchdog::step("salvar histórico");
        if self.history_dirty {
            self.save_history();
        }
        crate::watchdog::step("ícones");
        // Só a janela principal grava o cache de ícones.
        if self.site_icons_dirty && self.is_extra_window() {
            self.site_icons_dirty = false;
        }
        if self.site_icons_dirty {
            self.site_icons_dirty = false;
            if let Ok(bytes) = serde_json::to_vec(&self.site_icons) {
                self.disk.write("icons.json", bytes);
            }
            self.request_missing_icons();
        }
        if self.minimized.is_none() {
            self.send_memory();
        }
    }

    // =====================================================================
    // Interface
    // =====================================================================

    fn ui_created(&mut self, result: windows::core::Result<ICoreWebView2Controller>) {
        let controller = match result {
            Ok(c) => c,
            Err(e) => {
                crate::watchdog::note(&format!("interface não criada: {e}"));
                return;
            }
        };
        if self.ui.is_some() {
            // Veio de um pedido repetido: já há uma.
            unsafe {
                let _ = controller.Close();
            }
            return;
        }
        match views::setup_ui(&controller, self.debug, self.dark) {
            Ok(webview) => {
                let html = UI_HTML.replace("/*CSS*/", UI_CSS).replace("/*JS*/", &[UI_ICONS_JS, UI_JS, UI_SEARCH_JS, UI_PAGES_JS, UI_LIBRARY_JS, UI_SETTINGS_JS, UI_MENU_JS, "fillTexts();post('ready');"].join("\n"));
                let w = wide(&html);
                unsafe {
                    let _ = webview.NavigateToString(windows::core::PCWSTR(w.as_ptr()));
                }
                self.apply_engine_options(&webview, false);
                self.ui = Some(View { controller, webview });
                self.layout();
            }
            Err(e) => crate::watchdog::note(&format!("falha ao configurar a interface: {e}")),
        }
    }

    fn post_ui(&self, value: serde_json::Value) {
        if let (Some(ui), true) = (&self.ui, self.ui_ready) {
            views::post_json(&ui.webview, &value.to_string());
        }
    }

    fn toast(&self, text: &str) {
        self.post_ui(json!({ "type": "toast", "text": text }));
    }

    fn ui_message(&mut self, raw: &str) {
        let cmd: Cmd = match serde_json::from_str(raw) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("comando inválido da interface: {e}: {raw}");
                return;
            }
        };
        self.command(cmd);
    }

    /// Executa um comando da interface (ou de um atalho de teclado).
    fn command(&mut self, cmd: Cmd) {
        let now = self.now();
        match cmd {
            Cmd::SetPref { key, value } => self.set_pref(&key, value),
            Cmd::OpenInternal { page } => self.open_internal(&page),
            Cmd::NewWindow { private } => self.new_window(private),
            Cmd::Quit => self.close_window(),
            Cmd::QuitAnyway => {
                self.quit_anyway = true;
                self.close_window();
            }
            Cmd::ManyDownloads { id, allow } => self.answer_many_downloads(id, allow),
            Cmd::Print => self.with_active(|w| {
                views::print(w);
            }),
            Cmd::SavePage => self.with_active(|w| {
                views::save_page(w);
            }),
            Cmd::FindInPage => {
                // A tecla vai para quem está na frente: só envia se for esta janela.
                let front = unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() } == self.hwnd;
                if front && self.active_view().is_some() {
                    // Vinda da interface, a tecla só pode sair quando a página já tiver o teclado.
                    self.find_pending = self.ui_focused;
                    self.focus_active();
                    if !self.find_pending {
                        views::press_ctrl('F');
                    }
                }
            }
            Cmd::Translate => {
                // Pedido explícito: o endereço da página vai para o Google Tradutor.
                if let Some(url) = self.active_url().filter(|u| u.starts_with("http")) {
                    let to = if self.is_pt() { "pt" } else { "en" };
                    self.open_url(&format!("https://translate.google.com/translate?sl=auto&tl={to}&u={}", crate::omnibox::encode_query(&url)), true);
                }
            }
            Cmd::Zoom { step } => self.zoom_step(step),
            Cmd::Fullscreen => self.toggle_fullscreen(),
            Cmd::TaskManager => {
                use windows::core::Interface;
                if let Some(wv) = self.ui.as_ref().and_then(|u| u.webview.cast::<ICoreWebView2_6>().ok()) {
                    unsafe {
                        let _ = wv.OpenTaskManagerWindow();
                    }
                }
            }
            Cmd::OpenDataDir => {
                self.shell_open(&self.data_dir.to_string_lossy(), None);
            }
            Cmd::Passwords => self.send_passwords(),
            Cmd::PasswordReveal { id } => self.as_owner(OwnerAct::Reveal(id)),
            Cmd::PasswordCopy { id } => self.as_owner(OwnerAct::Copy(id)),
            Cmd::PasswordSave { id, site, user, password } => self.password_save(id, &site, &user, &password),
            Cmd::PasswordRemove { id } => self.password_remove(id),
            Cmd::PasswordNeverRemove { site } => self.password_never_remove(&site),
            Cmd::PasswordGenerate => self.post_ui(json!({ "type": "passwordGenerated", "password": passwords::generate() })),
            Cmd::PasswordsImport => self.passwords_import(),
            Cmd::PasswordsImportText { text } => self.passwords_import_text(&text),
            Cmd::PasswordsExport => self.as_owner(OwnerAct::Export),
            Cmd::LoginAnswer { action, user } => self.login_answer(&action, &user),
            Cmd::Downloads => {
                self.look_downloads();
                self.send_downloads();
            }
            Cmd::DownloadsCheck => self.look_downloads(),
            Cmd::DownloadAction { id, action } => self.download_action(id, &action),
            Cmd::PickDownloadDir => self.pick_download_dir(),
            Cmd::HistoryPage { q, limit, menu } => self.send_history_page(&q, limit, menu),
            Cmd::HistoryRemove { url } => {
                self.history.remove(&url);
                self.history_touched.remove(&url);
                self.save_history();
            }
            Cmd::HistoryForget { host } => {
                self.history.forget(&host);
                self.history_touched.retain(|u| site_icons::host_key(u).as_deref() != Some(&host));
                self.save_history();
                self.send_history_page("", 200, false);
                self.send_top_sites();
            }
            Cmd::ClearData { what, hours } => self.clear_data(&what, hours),
            Cmd::Permissions => {
                if let Some(ui) = &self.ui {
                    views::list_permissions(&ui.webview);
                }
            }
            Cmd::PermissionSet { origin, kind, allow } => {
                if let Some(ui) = &self.ui {
                    views::set_permission(&ui.webview, &origin, kind, allow);
                }
            }
            Cmd::SiteData { remove } => {
                if let Some(ui) = &self.ui {
                    views::site_data(&ui.webview, remove);
                }
            }
            Cmd::OpenInsecure { url } => self.open_insecure(&url),
            Cmd::RestoreSession { yes } => self.restore_answer(yes),
            Cmd::Ready => {
                self.ui_ready = true;
                self.state_dirty = true;
                // Abriu na Nova aba: já dá para digitar, sem clicar antes.
                if self.active_view().is_none() {
                    self.focus_ui();
                }
                self.send_memory();
                self.send_settings();
                self.send_bookmarks();
                self.send_downloads();
                self.refresh_internal();
                self.offer_restore();
                if std::mem::take(&mut self.engine_notice) {
                    // Caindo sem parar: a página em uso pode ser a culpada; abre uma Nova aba no lugar dela.
                    if self.engine_deaths.len() >= 3 {
                        self.new_empty_tab();
                    } else {
                        self.show_active();
                    }
                    self.toast(if self.is_pt() { "O motor do navegador caiu e foi reaberto. Suas abas continuam aqui." } else { "The browser engine crashed and was restarted. Your tabs are still here." });
                }
                self.request_missing_icons();
                for t in &self.model.tabs {
                    if let Some(data) = &t.data.favicon {
                        self.post_ui(json!({ "type": "favicon", "id": t.data.id, "data": data }));
                    }
                }
            }
            Cmd::Navigate { text, new_tab, engine } => {
                let url = search::resolve(&text, &self.engine_id(), engine.as_deref());
                if is_internal(&url) {
                    let rest = url.trim_start_matches("pluma://");
                    let (page, section) = rest.split_once('#').unwrap_or((rest, ""));
                    match page.trim_end_matches('/') {
                        p @ ("history" | "downloads" | "passwords") => self.open_internal(p),
                        _ => self.open_settings(section),
                    }
                } else if !url.is_empty() {
                    self.open_url(&url, new_tab);
                }
            }
            Cmd::OpenSettings { section } => self.open_settings(&section),
            Cmd::SetEngine { id } => {
                self.settings.search_engine = Some(search::default_by_id(&id).id.to_string());
                self.save_settings();
            }
            Cmd::SetMemoryMode { mode } => {
                self.settings.memory_mode = Some(mode);
                self.apply_memory_mode();
                self.save_settings();
                self.send_memory();
            }
            Cmd::SetBookmarksBar { on } => {
                self.settings.bookmarks_bar = on;
                self.save_settings();
            }
            Cmd::ShieldAllowRemove { site } => {
                self.shield_settings.allowed_sites.remove(&site);
                self.apply_shield_settings();
                self.send_settings();
            }
            Cmd::ShieldList { id, on } => {
                for l in shield::lists::CATALOG.iter().filter(|l| l.id == id || l.group.id() == id) {
                    if l.default_on == on {
                        self.settings.shield_lists.remove(l.id);
                    } else {
                        self.settings.shield_lists.insert(l.id.to_string(), on);
                    }
                }
                self.shield_busy = self.shield_tx.send(ShieldJob::Select(self.settings.shield_ids())).is_ok();
                self.save_settings();
            }
            Cmd::ShieldUpdate => {
                self.shield_busy = self.shield_tx.send(ShieldJob::Update).is_ok();
                self.send_settings();
            }
            Cmd::ShieldUnhide { site } => {
                self.settings.hidden_elements.remove(&site);
                self.apply_hidden();
                self.save_settings();
            }
            Cmd::PickElement => {
                if let Some(id) = self.model.active_tab() {
                    self.pick_element(id);
                }
            }
            Cmd::OpenBlocked { url } => {
                if let Some(h) = shield::host_of(&url) {
                    BYPASS.with(|b| b.borrow_mut().insert(h.to_string()));
                }
                self.open_url(&url, true);
            }
            Cmd::PopupSite { site } => {
                let key = if site.is_empty() { self.active_url().map(|u| shield::site_key(&u)).unwrap_or_default() } else { site };
                if !key.is_empty() {
                    if !self.shield_settings.popup_sites.remove(&key) {
                        self.shield_settings.popup_sites.insert(key);
                    }
                    self.apply_shield_settings();
                    self.send_settings();
                }
            }
            Cmd::DefaultBrowser => {
                if default_browser::register(self.is_pt()) {
                    default_browser::open_windows_settings();
                    self.default_pending = Some(Instant::now() + std::time::Duration::from_secs(600));
                    self.changed(false);
                } else {
                    self.toast(if self.is_pt() { "O Windows não deixou registrar o Pluma como navegador." } else { "Windows did not allow registering Pluma as a browser." });
                }
            }
            Cmd::DefaultBrowserDismiss { when } => {
                self.settings.default_ask_after = if when == "never" { u64::MAX } else { storage::unix_now() + DEFAULT_SNOOZE_SECS };
                self.save_settings();
            }
            Cmd::TopSiteHide { host } => {
                self.settings.hidden_sites.insert(host);
                self.save_settings();
                self.send_top_sites();
            }
            Cmd::BookmarkStar { url, title } => self.star(&url, &title),
            Cmd::BookmarkAdd { url, title, parent } => {
                let url = search::resolve(&url, &self.engine_id(), None);
                if url.starts_with("http") {
                    self.bookmarks.add(&title, &url, parent);
                    self.save_bookmarks();
                    self.request_missing_icons();
                }
            }
            Cmd::BookmarkFolder { title, parent } => {
                if !title.trim().is_empty() {
                    self.bookmarks.add_folder(&title, parent);
                    self.save_bookmarks();
                }
            }
            Cmd::BookmarkAll { title } => self.bookmark_all(&title),
            Cmd::BookmarkRemove { id } => {
                self.bookmarks.remove(id);
                self.save_bookmarks();
            }
            Cmd::BookmarkEdit { id, title, url, parent } => {
                self.bookmarks.edit(id, &title, &url);
                if self.bookmarks.get(id).is_some_and(|b| b.parent != parent) {
                    self.bookmarks.move_to(id, parent, None);
                }
                self.save_bookmarks();
            }
            Cmd::BookmarkMove { id, parent, before } => {
                self.bookmarks.move_to(id, parent, before);
                self.save_bookmarks();
            }
            Cmd::BookmarkSources => {
                let items: Vec<_> = bookmarks::sources().into_iter().map(|(id, name, _)| json!({ "id": id, "name": name })).collect();
                self.post_ui(json!({ "type": "bookmarkSources", "items": items }));
            }
            Cmd::BookmarkImport { source } => self.import_bookmarks(&source),
            Cmd::BookmarkImportHide => {
                self.settings.import_done = true;
                self.save_settings();
            }
            Cmd::ExtList => {
                if let Some(p) = self.ui.as_ref().and_then(|u| views::extension_profile(&u.webview)) {
                    views::list_extensions(&p);
                }
            }
            Cmd::ExtAdd => {
                let title = if self.is_pt() { "Escolha a pasta da extensão (com manifest.json)" } else { "Choose the extension folder (with manifest.json)" };
                if let Some(folder) = views::pick_folder(self.hwnd, title) {
                    if !std::path::Path::new(&folder).join("manifest.json").is_file() {
                        self.toast(if self.is_pt() { "Essa pasta não tem manifest.json: escolha a pasta da extensão descompactada." } else { "That folder has no manifest.json: pick the unpacked extension folder." });
                    } else if let Some(p) = self.ui.as_ref().and_then(|u| views::extension_profile(&u.webview)) {
                        views::add_extension(&p, &folder);
                    }
                }
            }
            Cmd::ExtAddFolder { folder } => {
                if std::path::Path::new(&folder).join("manifest.json").is_file() {
                    if let Some(p) = self.ui.as_ref().and_then(|u| views::extension_profile(&u.webview)) {
                        views::add_extension(&p, &folder);
                    }
                }
            }
            Cmd::ExtToggle { id, on } => {
                if let Some(p) = self.ui.as_ref().and_then(|u| views::extension_profile(&u.webview)) {
                    views::change_extension(&p, id, Some(on));
                }
            }
            Cmd::ExtRemove { id } => {
                self.settings.extensions.remove(&id);
                self.save_settings();
                if let Some(p) = self.ui.as_ref().and_then(|u| views::extension_profile(&u.webview)) {
                    views::change_extension(&p, id, None);
                }
            }
            Cmd::ExtOpen { id, page } => {
                if let Some(path) = self.extension_page(&id, &page) {
                    self.open_url(&format!("chrome-extension://{id}/{path}"), true);
                } else {
                    self.toast(if self.is_pt() { "Esta extensão não tem essa página." } else { "This extension has no such page." });
                }
            }
            Cmd::TabPreview { id, x, w, top, bottom, title, url, status } => {
                self.preview_for = Some((id, PreviewAt { rect: (x, top, x + w, bottom), title, url, status }));
                self.show_preview();
            }
            Cmd::TabPreviewHide => self.hide_preview(),
            Cmd::Activate { id } => self.activate(id),
            Cmd::Close { id } => self.close_tab(id),
            Cmd::CloseOthers { id } => {
                let ws = self.model.tab(id).map(|t| t.data.workspace);
                let others: Vec<_> = self
                    .model
                    .tabs
                    .iter()
                    .filter(|t| Some(t.data.workspace) == ws && t.data.id != id && !t.data.pinned)
                    .map(|t| t.data.id)
                    .collect();
                self.activate(id);
                for o in others {
                    self.close_tab(o);
                }
            }
            Cmd::Duplicate { id } => {
                if let Some(url) = self.model.tab(id).map(|t| t.data.url.clone()) {
                    let new_id = self.model.open_tab(&url, Some(id), false, now);
                    self.activate(new_id);
                }
            }
            Cmd::Back => self.with_active(|w| unsafe {
                let _ = w.GoBack();
            }),
            Cmd::Forward => self.with_active(|w| unsafe {
                let _ = w.GoForward();
            }),
            Cmd::Reload => self.reload_active(),
            Cmd::Stop => self.with_active(|w| unsafe {
                let _ = w.Stop();
            }),
            Cmd::Pin { id, on } => {
                self.model.set_pinned(id, on);
                self.changed(true);
            }
            Cmd::KeepAwake { id, on } => {
                if let Some(t) = self.model.tab_mut(id) {
                    t.data.keep_awake = on;
                }
                self.changed(true);
            }
            Cmd::Mute { id, on } => self.set_muted(id, on),
            Cmd::Float { on, rects } => {
                if on != self.float_on || rects != self.float {
                    self.float_on = on;
                    self.float = rects;
                    self.layout();
                }
            }
            Cmd::Sleep { id } => self.sleep_tab(id, true),
            Cmd::SleepInactive => {
                let ids: Vec<_> = self.model.tabs.iter().map(|t| t.data.id).collect();
                let before = self.views.len();
                for id in ids {
                    self.sleep_tab(id, false);
                }
                let n = before - self.views.len();
                self.toast(&format!("{n} {}", self.tr("aba(s) colocada(s) para dormir.", "tab(s) put to sleep.")));
            }
            Cmd::Overlay { open } => {
                // Antes de cobrir a página com um menu/painel, tira uma "foto" dela para
                // servir de fundo: o menu parece flutuar sobre a página, como nos browsers comuns.
                if open && !self.overlay && !self.overlay_pending {
                    if let Some(v) = self.active_view() {
                        if views::capture_backdrop(&v.webview) {
                            self.overlay_pending = true;
                            return;
                        }
                    }
                }
                self.overlay_pending = false;
                self.overlay = open;
                if !open && self.peek.is_some() {
                    self.close_peek();
                }
                self.layout();
                if !open {
                    self.post_ui(json!({ "type": "backdrop", "data": "" }));
                    self.focus_active();
                }
            }
            Cmd::NewTab => self.new_empty_tab(),
            Cmd::FocusPage => self.focus_active(),
            Cmd::Split { id } => self.split_with(id),
            Cmd::Unsplit => self.unsplit(),
            Cmd::RestoreDone => self.end_restoring(),
            Cmd::PeekClose => self.close_peek(),
            Cmd::Reader => self.toggle_reader(),
            Cmd::PeekOpenTab => {
                if let Some(p) = self.peek.as_ref().map(|p| (p.url.clone(), p.source)) {
                    self.close_peek();
                    let now = self.now();
                    let id = self.model.open_tab(&p.0, Some(p.1), false, now);
                    self.activate(id);
                }
            }
            Cmd::SetLanguage { lang } => {
                self.settings.language = (!lang.is_empty()).then_some(lang);
                self.save_settings();
            }
            Cmd::TopSites => self.send_top_sites(),
            Cmd::Band { extra } => {
                self.band_extra = extra.clamp(0, 200);
                self.layout();
            }
            Cmd::Window { action } => unsafe {
                use windows::Win32::UI::WindowsAndMessaging::{IsZoomed, PostMessageW, ShowWindow, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, WM_CLOSE};
                match action.as_str() {
                    "minimize" => {
                        let _ = ShowWindow(self.hwnd, SW_MINIMIZE);
                    }
                    "maximize" => {
                        let _ = ShowWindow(self.hwnd, if IsZoomed(self.hwnd).as_bool() { SW_RESTORE } else { SW_MAXIMIZE });
                    }
                    "close" => {
                        let _ = PostMessageW(Some(self.hwnd), WM_CLOSE, Default::default(), Default::default());
                    }
                    _ => {}
                }
            },
            Cmd::Move { id, before } => {
                self.model.move_tab(id, before);
                self.changed(true);
            }
            Cmd::MoveToWorkspace { id, workspace } => {
                let was_visible = self.model.active_tab() == Some(id);
                let before = self.profile_of(id);
                self.model.move_to_workspace(id, workspace, now);
                self.refresh_profile(id, before);
                if was_visible {
                    self.send_to_background(id);
                    self.show_active();
                }
                self.changed(true);
            }
            Cmd::WorkspaceSwitch { id } => self.switch_workspace(id),
            Cmd::WorkspaceCreate { name, icon, isolated, private } => {
                let id = self.model.create_workspace_with(&name, &icon, isolated, private || self.mode == WindowMode::Private);
                self.switch_workspace(id);
            }
            Cmd::WorkspaceRename { id, name, icon } => {
                self.model.rename_workspace(id, &name, &icon);
                self.changed(true);
            }
            Cmd::WorkspaceDelete { id } => {
                if self.model.delete_workspace(id) {
                    self.show_active();
                } else {
                    self.toast(self.tr("O último espaço não pode ser removido.", "The last workspace cannot be removed."));
                }
                self.changed(true);
            }
            Cmd::ShieldSite => {
                if let Some(url) = self.active_url() {
                    let allowed = self.shield_settings.allowed_sites.contains(&shield::site_key(&url));
                    let key = shield::site_key(&url);
                    if allowed {
                        self.shield_settings.allowed_sites.remove(&key);
                    } else {
                        self.shield_settings.allowed_sites.insert(key);
                    }
                    self.apply_shield_settings();
                    self.reload_with_rules();
                }
            }
            Cmd::ShieldGlobal => {
                self.shield_settings.enabled = !self.shield_settings.enabled;
                self.apply_shield_settings();
                self.reload_with_rules();
            }
            Cmd::ReopenClosed => self.reopen_closed(),
            Cmd::DevTools => self.with_active(|w| unsafe {
                let _ = w.OpenDevToolsWindow();
            }),
            Cmd::Memory => {
                self.ask_memory();
                self.send_memory();
            }
            Cmd::HistoryQuery { q, seq } => {
                let items: Vec<_> = self
                    .history
                    .search(&q, 8, storage::unix_now())
                    .into_iter()
                    .map(|e| json!({ "url": e.url, "title": e.title, "icon": self.site_icons.get_for_url(&e.url) }))
                    .collect();
                self.post_ui(json!({ "type": "history", "seq": seq, "items": items }));
            }
            Cmd::WelcomeDone => {
                self.first_run = false;
                self.changed(true);
            }
            Cmd::HistoryClear => {
                self.history.clear();
                self.history_touched.clear();
                self.save_history();
                self.disk.remove("history.json.estragado");
                self.toast(self.tr("Histórico apagado.", "History cleared."));
            }
        }
    }

    fn shortcut(&mut self, sc: Shortcut) {
        match sc {
            Shortcut::NewWindow => self.new_window(false),
            Shortcut::PrivateWindow => self.new_window(true),
            Shortcut::Downloads => self.open_internal("downloads"),
            Shortcut::History => self.open_internal("history"),
            Shortcut::Extensions => self.open_settings("extensoes"),
            Shortcut::ClearData => self.open_overlay("clear"),
            Shortcut::Fullscreen => self.toggle_fullscreen(),
            Shortcut::Quit => self.close_window(),
            Shortcut::NewTab => self.new_empty_tab(),
            Shortcut::Palette => self.open_overlay("palette"),
            Shortcut::EditUrl => self.open_overlay("omni"),
            Shortcut::MemoryPanel => self.open_overlay("memory"),
            Shortcut::Reader => self.toggle_reader(),
            Shortcut::Bookmark => {
                if let Some(t) = self.model.active_tab().and_then(|id| self.model.tab(id)) {
                    if t.data.url.starts_with("http") {
                        let (url, title) = (t.data.url.clone(), t.data.title.clone());
                        self.star(&url, &title);
                    }
                }
            }
            Shortcut::BookmarksBar => {
                self.settings.bookmarks_bar = !self.settings.bookmarks_bar;
                self.save_settings();
            }
            Shortcut::CloseTab => {
                if let Some(id) = self.model.active_tab() {
                    self.close_tab(id);
                }
            }
            Shortcut::ReopenClosed => self.reopen_closed(),
            Shortcut::NextTab => {
                if let Some(id) = self.model.cycle(1) {
                    self.activate(id);
                }
            }
            Shortcut::PrevTab => {
                if let Some(id) = self.model.cycle(-1) {
                    self.activate(id);
                }
            }
            Shortcut::NthTab(n) => {
                if let Some(id) = self.model.nth(n) {
                    self.activate(id);
                }
            }
            Shortcut::Bookmarks => self.open_settings("favoritos"),
            // O nome da pasta leva a data, que a interface escreve no idioma do usuário.
            Shortcut::BookmarkAll => self.post_ui(json!({ "type": "bookmarkAll" })),
            Shortcut::MuteTab => {
                if let Some(id) = self.model.active_tab() {
                    let on = !self.model.tab(id).is_some_and(|t| t.data.muted);
                    self.set_muted(id, on);
                }
            }
            Shortcut::MoveTab(d) => {
                if let Some(id) = self.model.active_tab() {
                    self.model.shift_tab(id, d as i64);
                    self.changed(true);
                }
            }
            Shortcut::Home => {
                let home = self.settings.prefs.home_url.trim().to_string();
                if home.is_empty() {
                    self.new_empty_tab();
                } else {
                    self.open_url(&search::resolve(&home, &self.engine_id(), None), false);
                }
            }
            Shortcut::MainMenu => self.open_overlay("menu"),
            Shortcut::Help => self.open_settings("ajuda"),
            Shortcut::TaskManager => self.command(Cmd::TaskManager),
            Shortcut::ViewSource => {
                if let Some(url) = self.active_url().filter(|u| u.starts_with("http")) {
                    self.open_url(&format!("view-source:{url}"), true);
                }
            }
            Shortcut::Back => self.command(Cmd::Back),
            Shortcut::Forward => self.command(Cmd::Forward),
            Shortcut::Reload => self.reload_active(),
            Shortcut::HardReload => self.with_active(views::hard_reload),
            Shortcut::Find => self.command(Cmd::FindInPage),
            Shortcut::Print => self.command(Cmd::Print),
            Shortcut::SavePage => self.command(Cmd::SavePage),
            Shortcut::Zoom(step) => self.zoom_step(step as i32),
            Shortcut::DevTools => self.command(Cmd::DevTools),
            Shortcut::Workspace(n) => {
                if let Some(ws) = self.model.workspaces.get(n - 1).map(|w| w.id) {
                    self.switch_workspace(ws);
                }
            }
        }
    }

    fn open_overlay(&mut self, mode: &str) {
        self.post_ui(json!({ "type": "overlay", "mode": mode }));
        self.focus_ui();
    }

    fn focus_ui(&self) {
        if let Some(ui) = &self.ui {
            unsafe {
                let _ = ui.controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
            }
        }
    }

    /// Nova aba vazia (página "Nova aba" desenhada pela interface, sem motor carregado:
    /// a webview só nasce quando o usuário escolhe um destino).
    fn new_empty_tab(&mut self) {
        let now = self.now();
        let id = self.model.open_tab("", None, false, now);
        self.activate(id);
    }

    fn send_state(&self) {
        let active = self.model.active_tab();
        let tabs: Vec<_> = self
            .model
            .tabs
            .iter()
            .map(|t| {
                let state = match (Some(t.data.id) == active, t.state) {
                    (true, _) => "active",
                    (_, TabState::Frozen) => "frozen",
                    (_, TabState::Discarded) => "discarded",
                    _ => "background",
                };
                json!({
                    "id": t.data.id,
                    "title": t.data.title,
                    "url": t.data.url,
                    "pinned": t.data.pinned,
                    "keepAwake": t.data.keep_awake,
                    "workspace": t.data.workspace,
                    "state": state,
                    "loading": t.loading,
                    "audible": t.audible,
                    "muted": t.data.muted,
                    "unsaved": t.unsaved_input,
                    "blocked": t.blocked,
                    "crashed": t.crashed,
                })
            })
            .collect();
        let order = self.model.tabs_in(self.model.active_workspace);
        let active_tab = active.and_then(|a| self.model.tab(a));
        let url = active_tab.map(|t| t.data.url.clone()).unwrap_or_default();
        let site_allowed = !url.is_empty() && self.shield_settings.allowed_sites.contains(&shield::site_key(&url));
        let state = json!({
            "type": "state",
            "tabs": tabs,
            "order": order,
            "activeTab": active,
            "split": self.split.map(|(a, b)| vec![a, b]),
            "workspaces": self.model.workspaces.iter().map(|w| json!({"id": w.id, "name": w.name, "icon": w.icon, "isolated": w.isolated, "private": w.private})).collect::<Vec<_>>(),
            "activeWorkspace": self.model.active_workspace,
            "bookmarked": active_tab.is_some_and(|t| self.bookmarks.find_url(&t.data.url).is_some()),
            "readerable": active_tab.is_some_and(|t| t.readerable),
            "reader": active_tab.is_some_and(|t| t.reader),
            "canBack": active_tab.is_some_and(|t| t.can_go_back),
            "canForward": active_tab.is_some_and(|t| t.can_go_forward),
            "loading": active_tab.is_some_and(|t| t.loading),
            "url": url,
            "maximized": self.maximized,
            "zoom": self.active_zoom(),
            "window": match self.mode { WindowMode::Main => "main", WindowMode::Extra => "extra", WindowMode::Private => "private" },
            "locale": self.settings.language.clone().unwrap_or_else(locale),
            "language": self.settings.language.clone().unwrap_or_default(),
            "closedCount": self.model.closed.len() + usize::from(self.previous.is_some()),
            "hasPrevious": self.previous.is_some(),
            "firstRun": self.first_run,
            "shield": {
                "enabled": self.shield_settings.enabled,
                "siteAllowed": site_allowed,
                "blocked": active_tab.map_or(0, |t| t.blocked),
                "total": self.settings.blocked_total + self.blocked_new,
                "popups": active.and_then(|a| self.popups.get(&a)).cloned().unwrap_or_default(),
                "popupsAllowed": active_tab.is_some_and(|t| self.shield_settings.popup_sites.contains(&shield::site_key(&t.data.url))),
            },
            "askDefault": !self.is_extra_window() && !self.is_default && !self.first_run && self.default_pending.is_none() && storage::unix_now() >= self.settings.default_ask_after,
        });
        self.post_ui(state);
    }

    fn send_memory(&self) {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        let active = self.model.active_tab();
        for t in &self.model.tabs {
            let k = match (Some(t.data.id) == active, t.state) {
                (true, _) => "active",
                // Nova aba, Configurações etc.: são desenhadas pela interface, não há o que dormir.
                _ if t.data.url.is_empty() || is_internal(&t.data.url) => continue,
                (_, TabState::Frozen) => "frozen",
                (_, TabState::Discarded) => "discarded",
                _ => "background",
            };
            *counts.entry(k).or_default() += 1;
        }
        let sys = tab_policy::SystemMemory { total_bytes: self.mem.sys_total, available_bytes: self.mem.sys_available };
        let pressure = format!("{:?}", self.policy.pressure(&sys));
        self.post_ui(json!({
            "type": "memory",
            "browserMB": self.mem.browser_private / (1024 * 1024),
            "processes": self.mem.processes,
            "systemLoad": sys.load_percent(),
            "totalGB": (self.mem.sys_total as f64 / (1u64 << 30) as f64 * 10.0).round() / 10.0,
            "profile": format!("{:?}", self.policy.profile),
            "pressure": pressure,
            "freezeAfterMin": self.policy.freeze_after_ms / 60_000,
            "discardAfterMin": self.policy.discard_after_ms / 60_000,
            "maxLive": self.policy.max_live_tabs,
            "counts": counts,
            // Medido: queda real da memória do browser depois de cada lote de descartes.
            "freedMB": self.freed_bytes / (1024 * 1024),
        }));
    }

    // =====================================================================
    // Abas
    // =====================================================================

    fn active_view(&self) -> Option<&View> {
        self.model.active_tab().and_then(|id| self.views.get(&id))
    }

    fn with_active(&self, f: impl FnOnce(&ICoreWebView2)) {
        if let Some(v) = self.active_view() {
            f(&v.webview);
        }
    }

    fn active_url(&self) -> Option<String> {
        self.model.active_tab().and_then(|id| self.model.tab(id)).map(|t| t.data.url.clone())
    }

    fn reload_active(&mut self) {
        let Some(id) = self.model.active_tab() else { return };
        if let Some(t) = self.model.tab_mut(id) {
            t.crashed = false;
        }
        match self.views.get(&id) {
            Some(v) => unsafe {
                let _ = v.webview.Reload();
            },
            None => self.show_active(),
        }
    }

    fn open_url(&mut self, url: &str, new_tab: bool) {
        let now = self.now();
        let active = self.model.active_tab();
        match (active, new_tab) {
            (Some(id), false) => {
                if let Some(t) = self.model.tab_mut(id) {
                    t.data.url = url.to_string();
                }
                match self.views.get(&id) {
                    Some(v) => views::navigate(&v.webview, url),
                    None => self.show_active(),
                }
            }
            _ => {
                let id = self.model.open_tab(url, active, false, now);
                self.activate(id);
            }
        }
        self.changed(true);
    }

    fn activate(&mut self, id: TabId) {
        self.hide_preview();
        if self.fullscreen.is_some_and(|f| f != id) {
            self.exit_fullscreen();
        }
        if self.restoring.is_some_and(|(r, _)| r != id) {
            self.end_restoring();
        }
        let now = self.now();
        let in_split = |s: Option<(TabId, TabId)>, t: TabId| s.is_some_and(|(a, b)| a == t || b == t);
        let previous = self.model.activate(id, now);
        if let Some(p) = previous.filter(|p| *p != id) {
            if in_split(self.split, p) && !in_split(self.split, id) {
                // Saindo da tela dividida: os dois painéis vão para segundo plano.
                if let Some((a, b)) = self.split {
                    self.send_to_background(a);
                    self.send_to_background(b);
                }
            } else if !(in_split(self.split, p) && in_split(self.split, id)) {
                self.send_to_background(p);
            }
        }
        // Voltando para a tela dividida: garante o outro painel vivo.
        if let Some((a, b)) = self.split.filter(|_| in_split(self.split, id)) {
            let other = if a == id { b } else { a };
            self.show_partner(other);
        }
        self.show_active();
    }

    /// Desenha a prévia pedida. A aba ativa não leva foto: a página dela já está na tela.
    fn show_preview(&mut self) {
        use windows::Win32::Foundation::POINT;
        use windows::Win32::Graphics::Gdi::ClientToScreen;
        let Some((id, at)) = self.preview_for.clone() else { return };
        if self.model.tab(id).is_none() || self.fullscreen.is_some() {
            return self.hide_preview();
        }
        let image = if self.visible_tabs().contains(&id) { None } else { self.snapshots.get(&id).and_then(|s| tab_preview::image_bytes(s)) };
        let scale = unsafe { GetDpiForWindow(self.hwnd) }.max(96) as f32 / 96.0;
        let mut origin = POINT { x: 0, y: if self.maximized { 0 } else { (TOP_RESIZE_DIP as f32 * scale).round() as i32 } };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut origin);
        }
        let px = |v: f32| (v * scale).round() as i32;
        let anchor = RECT { left: origin.x + px(at.rect.0), top: origin.y + px(at.rect.1), right: origin.x + px(at.rect.2), bottom: origin.y + px(at.rect.3) };
        let content = tab_preview::Content { title: at.title, url: at.url, status: at.status, image };
        // Nos testes automatizados o mouse é simulado: o cursor de verdade está em outro lugar.
        self.preview.show(self.hwnd, content, anchor, scale, self.dark, !self.debug);
    }

    fn hide_preview(&mut self) {
        if self.preview_for.take().is_some() {
            self.preview.hide();
        }
    }

    /// Perfil do motor da aba (definido pelo espaço dela).
    fn profile_of(&self, id: TabId) -> Option<(String, bool)> {
        self.model.tab(id).and_then(|t| self.model.workspace(t.data.workspace)).and_then(|w| w.profile())
    }

    /// Depois de mudar uma aba de espaço: se o perfil mudou, a webview antiga (do outro perfil)
    /// é descartada e a aba recarrega no perfil novo quando for aberta.
    fn refresh_profile(&mut self, id: TabId, before: Option<(String, bool)>) {
        if self.profile_of(id) != before && self.views.contains_key(&id) {
            self.drop_view(id);
            self.snapshots.remove(&id);
        }
    }

    /// Abas visíveis agora (a ativa e, na tela dividida, a do outro painel).
    fn visible_tabs(&self) -> Vec<TabId> {
        let Some(active) = self.model.active_tab() else { return Vec::new() };
        match self.split {
            Some((a, b)) if a == active || b == active => vec![a, b],
            _ => vec![active],
        }
    }

    fn show_partner(&mut self, id: TabId) {
        if let Some(v) = self.views.get(&id) {
            views::set_low_memory(&v.webview, false);
        } else {
            self.create_view(id);
        }
        if let Some(t) = self.model.tab_mut(id) {
            t.state = TabState::Active;
        }
    }

    fn split_with(&mut self, id: TabId) {
        let Some(active) = self.model.active_tab() else { return };
        let ok = |t: Option<&crate::model::Tab>| t.is_some_and(|t| !t.data.url.is_empty() && !is_internal(&t.data.url));
        if id == active || !ok(self.model.tab(id)) || !ok(self.model.tab(active)) {
            return;
        }
        // Os dois no mesmo espaço, lado a lado na faixa de abas.
        let ws = self.model.active_workspace;
        let now = self.now();
        let before = self.profile_of(id);
        self.model.move_to_workspace(id, ws, now);
        self.refresh_profile(id, before);
        self.model.move_tab(id, self.model.tabs_in(ws).into_iter().skip_while(|t| *t != active).nth(1));
        if let Some((a, b)) = self.split {
            for t in [a, b] {
                if t != active && t != id {
                    self.send_to_background(t);
                }
            }
        }
        self.split = Some((active, id));
        self.show_partner(id);
        self.layout();
        self.changed(true);
    }

    fn unsplit(&mut self) {
        if let Some((a, b)) = self.split.take() {
            let active = self.model.active_tab();
            for t in [a, b] {
                if Some(t) != active {
                    self.send_to_background(t);
                }
            }
            self.layout();
            self.changed(false);
        }
    }

    fn end_restoring(&mut self) {
        if self.restoring.take().is_some() {
            self.post_ui(json!({ "type": "restoring", "data": "" }));
            self.layout();
            self.focus_active();
        }
    }

    fn switch_workspace(&mut self, ws: WorkspaceId) {
        let now = self.now();
        let (previous, _next) = self.model.switch_workspace(ws, now);
        if let Some(p) = previous {
            if Some(p) != self.model.active_tab() {
                self.send_to_background(p);
            }
        }
        self.show_active();
        self.changed(true);
    }

    /// Garante que a aba ativa esteja visível (criando a webview se estiver descartada).
    fn show_active(&mut self) {
        // Espaço sem abas: abre uma "Nova aba" (a janela nunca fica sem página).
        if self.model.active_tab().is_none() {
            let now = self.now();
            self.model.open_tab("", None, true, now);
        }
        if let Some(id) = self.model.active_tab() {
            let crashed = self.model.tab(id).is_some_and(|t| t.crashed);
            let empty = self.model.tab(id).is_some_and(|t| t.data.url.is_empty() || is_internal(&t.data.url));
            if empty {
                // "Nova aba": a interface desenha a página e recebe o foco (barra de endereço).
                self.layout();
                self.update_title();
                self.focus_ui();
                self.changed(true);
                return;
            }
            if let Some(v) = self.views.get(&id) {
                views::set_low_memory(&v.webview, false);
                if crashed {
                    unsafe {
                        let _ = v.webview.Reload();
                    }
                }
                if let Some(t) = self.model.tab_mut(id) {
                    t.state = TabState::Active;
                    t.crashed = false;
                }
            } else {
                // Aba que dormiu: mostra a foto de quando ela saiu de vista enquanto recarrega.
                if let Some(snap) = self.snapshots.get(&id).cloned() {
                    self.restoring = Some((id, Instant::now()));
                    self.post_ui(json!({ "type": "restoring", "data": snap }));
                }
                self.create_view(id);
            }
        }
        self.layout();
        self.update_title();
        self.focus_active();
        self.changed(true);
    }

    fn send_to_background(&mut self, id: TabId) {
        if let Some(v) = self.views.get(&id) {
            // Foto antes de esconder (escondida, a página para de ser desenhada).
            let web = self.model.tab(id).is_some_and(|t| t.data.url.starts_with("http") && !t.loading) && !self.model.is_private(id);
            if web && views::capture_snapshot(&v.webview, id) {
                self.leaving.insert(id, Instant::now()); // `layout` a tira da tela sem escondê-la
            } else {
                unsafe {
                    let _ = v.controller.SetIsVisible(false);
                }
                views::set_low_memory(&v.webview, true);
            }
            if let Some(t) = self.model.tab_mut(id) {
                if t.state == TabState::Active {
                    t.state = TabState::Background;
                }
            }
        }
    }

    /// Foto pronta (ou desistência): agora sim esconde a aba, se o usuário não voltou a ela.
    fn finish_leaving(&mut self, id: TabId) {
        if self.leaving.remove(&id).is_none() || self.visible_tabs().contains(&id) {
            return;
        }
        if let Some(v) = self.views.get(&id) {
            unsafe {
                let _ = v.controller.SetIsVisible(false);
            }
            views::set_low_memory(&v.webview, true);
            self.to_trim.insert(id, 0);
        }
    }

    /// Liga ou desliga o som da aba; vale também para a página que ela abrir depois.
    fn set_muted(&mut self, id: TabId, on: bool) {
        let Some(t) = self.model.tab_mut(id) else { return };
        t.data.muted = on;
        if let Some(v) = self.views.get(&id) {
            views::set_muted(&v.webview, on);
        }
        self.changed(true);
    }

    fn create_view(&mut self, id: TabId) {
        if self.views.contains_key(&id) || self.creating.contains(&id) {
            return;
        }
        let profile = self.profile_of(id);
        let ok = views::create_controller_in(&self.env, self.hwnd, profile, move |r| Event::TabCreated(id, r));
        match ok {
            Ok(()) => {
                self.creating.insert(id);
                if let Some(t) = self.model.tab_mut(id) {
                    t.loading = true;
                }
            }
            Err(e) => {
                // Popup pendente: libera a página que chamou window.open.
                if let Some((_, deferral)) = self.new_windows.remove(&id) {
                    unsafe {
                        let _ = deferral.Complete();
                    }
                }
                self.toast(&format!("{} {e}", self.tr("Não foi possível abrir a aba:", "Could not open the tab:")));
            }
        }
    }

    /// Abre a pré-visualização de um link sobre a página (mesmo perfil da aba de origem).
    fn open_peek(&mut self, source: TabId, url: String) {
        self.close_peek();
        let profile = self.profile_of(source);
        match views::create_controller_in(&self.env, self.hwnd, profile, move |r| Event::TabCreated(PEEK_ID, r)) {
            Ok(()) => {
                self.peek = Some(Peek { url: url.clone(), source, view: None });
                // A interface abre a camada (com a foto da página por baixo) e a moldura.
                self.post_ui(json!({ "type": "peek", "url": url }));
                self.focus_ui();
            }
            Err(e) => self.toast(&format!("{} {e}", self.tr("Não foi possível pré-visualizar:", "Could not preview:"))),
        }
    }

    fn is_pt(&self) -> bool {
        self.settings.language.clone().unwrap_or_else(locale).to_ascii_lowercase().starts_with("pt")
    }

    fn engine_id(&self) -> String {
        search::default_by_id(self.settings.search_engine.as_deref().unwrap_or(search::DEFAULT_ENGINE)).id.to_string()
    }

    fn write_settings(&mut self) {
        self.settings.blocked_total += std::mem::take(&mut self.blocked_new);
        self.settings.shield = Some(self.shield_settings.clone());
        if let Ok(bytes) = serde_json::to_vec(&self.settings) {
            self.disk.write("settings.json", bytes);
        }
    }

    fn save_settings(&mut self) {
        self.write_settings();
        self.send_settings();
        self.changed(false);
    }

    fn send_settings(&self) {
        let engines: Vec<_> = search::ENGINES
            .iter()
            .map(|e| {
                let mut v = serde_json::to_value(e).unwrap_or_default();
                let url = e.template.replace("{q}", "");
                v["icon"] = json!(self.site_icons.get_for_url(&url));
                v
            })
            .collect();
        self.post_ui(json!({
            "type": "settings",
            "language": self.settings.language.clone().unwrap_or_default(),
            "engine": self.engine_id(),
            "engines": engines,
            "memoryMode": self.settings.memory_mode.clone().unwrap_or_else(|| "auto".into()),
            "bookmarksBar": self.settings.bookmarks_bar,
            "importDone": self.settings.import_done,
            "shieldEnabled": self.shield_settings.enabled,
            "allowedSites": self.shield_settings.allowed_sites.iter().collect::<Vec<_>>(),
            "popupSites": self.shield_settings.popup_sites.iter().collect::<Vec<_>>(),
            "hiddenElements": self.settings.hidden_elements.iter().map(|(k, v)| json!({ "site": k, "count": v.len() })).collect::<Vec<_>>(),
            "shieldLists": shield::lists::CATALOG.iter().map(|l| json!({
                "id": l.id, "name": l.name, "group": l.group.id(), "on": *self.settings.shield_lists.get(l.id).unwrap_or(&l.default_on),
            })).collect::<Vec<_>>(),
            "shieldUpdated": self.shield_updated,
            "shieldBusy": self.shield_busy,
            "isDefault": self.is_default,
            "prefs": self.settings.prefs,
            "downloadDir": self.download_dir(),
            "loginCount": self.vault.items.len(),
            "version": env!("CARGO_PKG_VERSION"),
            "dataDir": self.data_dir.to_string_lossy(),
            "historyCount": self.history.entries.len(),
        }));
    }

    /// Favoritos em lista plana (a interface monta a árvore) e os ícones, um por site.
    fn send_bookmarks(&self) {
        let mut icons = serde_json::Map::new();
        let items: Vec<_> = self
            .bookmarks
            .items
            .iter()
            .map(|b| {
                // Endereços locais (localhost, IPs) não têm cache por site: valem pelo próprio favorito.
                let host = site_icons::host_key(&b.url).unwrap_or_else(|| format!("#{}", b.id));
                if !b.folder && !icons.contains_key(&host) {
                    if let Some(i) = self.site_icons.get_for_url(&b.url).or(b.favicon.as_ref()) {
                        icons.insert(host.clone(), json!(i));
                    }
                }
                json!({ "id": b.id, "url": b.url, "title": b.title, "parent": b.parent, "folder": b.folder, "host": host })
            })
            .collect();
        self.post_ui(json!({ "type": "bookmarks", "items": items, "icons": icons }));
    }

    /// Sites da Nova aba: mais acessados e recentes, com ícone.
    fn send_top_sites(&self) {
        let items: Vec<_> = self
            .history
            .top(10, storage::unix_now(), &self.settings.hidden_sites)
            .into_iter()
            .map(|s| json!({ "url": s.url, "host": s.host, "title": s.name, "icon": self.site_icons.get_for_url(&s.url), "large": self.site_icons.large.get(&s.host) }))
            .collect();
        self.post_ui(json!({ "type": "topSites", "items": items }));
    }

    /// Pede à thread de fundo os ícones que faltam (buscadores, mais acessados, favoritos).
    fn request_missing_icons(&mut self) {
        let top: Vec<String> = self.history.top(10, storage::unix_now(), &self.settings.hidden_sites).into_iter().map(|s| s.url).collect();
        // Primeiro o que aparece na Nova aba; os buscadores por último.
        let mut urls = top.clone();
        // Os da barra primeiro; o resto aos poucos (uma importação pode trazer centenas).
        let (bar, rest): (Vec<_>, Vec<_>) = self.bookmarks.items.iter().filter(|b| !b.folder && b.favicon.is_none()).partition(|b| b.parent == bookmarks::BAR);
        urls.extend(bar.into_iter().take(60).chain(rest.into_iter().take(140)).map(|b| b.url.clone()));
        urls.extend(search::ENGINES.iter().map(|e| e.template.replace("{q}", "")));
        for url in urls {
            let Some(host) = site_icons::host_key(&url) else { continue };
            if !self.site_icons.icons.contains_key(&host) && self.icon_requested.insert(host.clone()) {
                let _ = self.icon_tx.send(site_icons::Job::small(host));
            }
        }
        // Atalhos da Nova aba: versão grande, nítida no bloco de 64 px.
        for url in top {
            let Some(host) = site_icons::host_key(&url) else { continue };
            if !self.site_icons.large.contains_key(&host) && self.icon_requested.insert(format!("{host}#large")) {
                let _ = self.icon_tx.send(site_icons::Job::large(host, &url));
            }
        }
    }

    fn save_bookmarks(&mut self) {
        if let Ok(bytes) = serde_json::to_vec(&self.bookmarks) {
            self.disk.write("bookmarks.json", bytes);
        }
        self.send_bookmarks();
        self.changed(false);
    }

    /// Estrela / Ctrl+D: favorita a página e abre a janelinha para ajustar nome e pasta.
    fn star(&mut self, url: &str, title: &str) {
        if !url.starts_with("http") {
            return;
        }
        let found = self.bookmarks.find_url(url).map(|b| b.id);
        let id = found.unwrap_or_else(|| self.bookmarks.add(title, url, bookmarks::BAR));
        if found.is_none() {
            if site_icons::host_key(url).is_none() {
                let icon = self.model.tabs.iter().find(|t| t.data.url == url).and_then(|t| t.data.favicon.clone());
                if let Some(b) = self.bookmarks.items.iter_mut().find(|b| b.id == id) {
                    b.favicon = icon;
                }
            }
            self.save_bookmarks();
        }
        self.post_ui(json!({ "type": "bookmarkEdit", "id": id, "isNew": found.is_none() }));
        self.focus_ui();
    }

    fn import_bookmarks(&mut self, source: &str) {
        let pt = self.is_pt();
        let found = if source == "file" {
            views::pick_file(self.hwnd, if pt { "Escolha o arquivo de favoritos (HTML)" } else { "Choose the bookmarks file (HTML)" }, "HTML", "*.html;*.htm;*.json")
                .map(|p| (PathBuf::from(p), if pt { "Importados".to_string() } else { "Imported".to_string() }))
        } else {
            bookmarks::sources().into_iter().find(|(id, _, _)| id == source || id.split(':').next() == Some(source)).map(|(_, name, p)| {
                // "Google Chrome — conta" → pasta "Do Google Chrome"
                let browser = name.split(" — ").next().unwrap_or(&name).to_string();
                (p, if pt { format!("Do {browser}") } else { format!("From {browser}") })
            })
        };
        let Some((path, folder)) = found else { return };
        match bookmarks::read(&path) {
            Some(found) => {
                let n = self.bookmarks.import(&found, &folder);
                self.settings.import_done = true;
                self.settings.bookmarks_bar = true;
                self.save_settings();
                self.save_bookmarks();
                self.request_missing_icons();
                self.toast(&match (n, pt) {
                    (0, true) => "Nada novo para importar: esses favoritos já estão aqui.".into(),
                    (0, false) => "Nothing new to import: those bookmarks are already here.".into(),
                    (n, true) => format!("{n} favorito(s) importado(s)."),
                    (n, false) => format!("{n} bookmark(s) imported."),
                });
            }
            None => self.toast(if pt { "Não consegui ler os favoritos desse navegador." } else { "Could not read that browser's bookmarks." }),
        }
    }

    /// Abre (ou reaproveita) a aba de Configurações, numa seção.
    fn open_settings(&mut self, section: &str) {
        self.open_internal("settings");
        self.post_ui(json!({ "type": "settingsSection", "section": section }));
    }

    /// Ajusta a política de memória ao modo escolhido nas configurações.
    fn apply_memory_mode(&mut self) {
        let total = memory_probe::system_memory().map_or(8 << 30, |s| s.total_bytes);
        let speed = std::env::var("PLUMA_POLICY_SPEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
        let ram = match self.settings.memory_mode.as_deref() {
            Some("max") => 4 * tab_policy::GIB,
            Some("balanced") => 32 * tab_policy::GIB,
            _ => total,
        };
        self.policy = PolicyConfig::for_total_ram(ram).accelerated(speed);
    }

    fn memory_policy_off(&self) -> bool {
        self.settings.memory_mode.as_deref() == Some("off")
    }

    /// Caminho (relativo à extensão) do popup ou da página de opções, lido do manifest.
    fn extension_page(&self, id: &str, page: &str) -> Option<String> {
        let folder = self.settings.extensions.get(id)?;
        let text = std::fs::read_to_string(std::path::Path::new(folder).join("manifest.json")).ok()?;
        let m: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
        let path = match page {
            "popup" => m.pointer("/action/default_popup").or_else(|| m.pointer("/browser_action/default_popup")),
            _ => m.pointer("/options_ui/page").or_else(|| m.pointer("/options_page")),
        }?;
        path.as_str().filter(|p| !p.is_empty() && !p.contains("..")).map(|p| p.trim_start_matches('/').to_string())
    }

    /// Liga/desliga o modo leitura na aba ativa (desligar = recarregar a página original).
    fn toggle_reader(&mut self) {
        let Some(id) = self.model.active_tab() else { return };
        let Some(v) = self.views.get(&id) else { return };
        let Some(t) = self.model.tab(id) else { return };
        if t.reader {
            unsafe {
                let _ = v.webview.Reload();
            }
        } else if t.readerable {
            views::exec(&v.webview, READER_JS);
            if let Some(t) = self.model.tab_mut(id) {
                t.reader = true;
            }
        }
        self.changed(false);
    }

    fn close_peek(&mut self) {
        if let Some(p) = self.peek.take() {
            if let Some(v) = p.view {
                unsafe {
                    let _ = v.controller.Close();
                }
            }
            MAIN_NAV.with(|m| m.borrow_mut().remove(&PEEK_ID));
            self.layout();
        }
    }

    fn peek_created(&mut self, controller: ICoreWebView2Controller) {
        let Some(peek) = self.peek.as_mut().filter(|p| p.view.is_none()) else {
            unsafe {
                let _ = controller.Close();
            }
            return;
        };
        match views::setup_tab(&self.env, &controller, PEEK_ID, &menu_labels(&self.settings)) {
            Ok(webview) => {
                peek.view = Some(View { controller, webview });
                self.layout();
            }
            Err(e) => {
                unsafe {
                    let _ = controller.Close();
                }
                self.peek = None;
                self.toast(&format!("{} {e}", self.tr("Não foi possível pré-visualizar:", "Could not preview:")));
            }
        }
    }

    fn tab_created(&mut self, id: TabId, result: windows::core::Result<ICoreWebView2Controller>) {
        if let Some(w) = result.as_ref().ok().and_then(|c| unsafe { c.CoreWebView2() }.ok()) {
            self.apply_engine_options(&w, true);
        }
        if id == PEEK_ID {
            match result {
                Ok(c) => self.peek_created(c),
                Err(e) => {
                    self.peek = None;
                    self.toast(&format!("{} {e}", self.tr("Não foi possível pré-visualizar:", "Could not preview:")));
                }
            }
            return;
        }
        self.creating.remove(&id);
        let controller = match result {
            Ok(c) => c,
            Err(e) => {
                crate::watchdog::note(&format!("aba não criada: {e}"));
                self.toast(&format!("{} {e}", self.tr("Falha ao criar a aba:", "Could not create the tab:")));
                if let Some((_, deferral)) = self.new_windows.remove(&id) {
                    unsafe {
                        let _ = deferral.Complete();
                    }
                }
                return;
            }
        };
        if self.model.tab(id).is_none() || self.closing {
            // A aba foi fechada enquanto a webview nascia.
            unsafe {
                let _ = controller.Close();
            }
            if let Some((_, deferral)) = self.new_windows.remove(&id) {
                unsafe {
                    let _ = deferral.Complete();
                }
            }
            return;
        }
        let webview = match views::setup_tab(&self.env, &controller, id, &menu_labels(&self.settings)) {
            Ok(w) => w,
            Err(e) => {
                self.toast(&format!("{} {e}", self.tr("Falha ao configurar a aba:", "Could not set up the tab:")));
                unsafe {
                    let _ = controller.Close();
                }
                return;
            }
        };
        let is_active = self.model.active_tab() == Some(id);
        let visible = self.visible_tabs().contains(&id);
        unsafe {
            let _ = controller.SetIsVisible(false);
        }
        if !visible {
            views::set_low_memory(&webview, true);
        }
        if let Some(t) = self.model.tab_mut(id) {
            t.state = if visible { TabState::Active } else { TabState::Background };
        }
        if self.model.tab(id).is_some_and(|t| t.data.muted) {
            views::set_muted(&webview, true);
        }
        self.views.insert(id, View { controller, webview });
        self.layout();
        if is_active {
            self.focus_active();
        }
        self.changed(false);
    }

    /// Primeira navegação da aba (ou entrega ao window.open que a pediu).
    fn tab_ready(&mut self, id: TabId) {
        // Na abertura do navegador, espera o bloqueador sair do cache (~10 ms): sem isso a
        // primeira página carregaria com os anúncios.
        if SHIELD.with(|s| s.borrow().is_none()) {
            self.waiting_shield.push(id);
            return;
        }
        if self.prepared.insert(id) {
            let view = if id == PEEK_ID { self.peek.as_ref().and_then(|p| p.view.as_ref()) } else { self.views.get(&id) };
            let url = if id == PEEK_ID { self.peek.as_ref().map(|p| p.url.clone()) } else { self.model.tab(id).map(|t| t.data.url.clone()) };
            if let (Some(v), Some(url)) = (view, url) {
                views::prepare_first(&v.webview, id, &url);
                return; // volta aqui quando os scripts estiverem registrados
            }
        }
        self.prepared.remove(&id);
        if id == PEEK_ID {
            if let Some((v, url)) = self.peek.as_ref().and_then(|p| p.view.as_ref().map(|v| (v, p.url.clone()))) {
                views::navigate(&v.webview, &url);
            }
            return;
        }
        let Some(v) = self.views.get(&id) else {
            if let Some((_, deferral)) = self.new_windows.remove(&id) {
                unsafe {
                    let _ = deferral.Complete();
                }
            }
            return;
        };
        if let Some((args, deferral)) = self.new_windows.remove(&id) {
            unsafe {
                let _ = args.SetNewWindow(&v.webview);
                let _ = deferral.Complete();
            }
        } else {
            let url = self.model.tab(id).map(|t| t.data.url.clone()).unwrap_or_default();
            views::navigate(&v.webview, if url.is_empty() { "about:blank" } else { &url });
        }
    }

    fn drop_view(&mut self, id: TabId) {
        if let Some(v) = self.views.remove(&id) {
            if self.has_running_download(id) {
                self.park_view(id, v);
            } else {
                unsafe {
                    let _ = v.controller.Close();
                }
            }
        }
        MAIN_NAV.with(|m| m.borrow_mut().remove(&id));
        PAGE_SCRIPTS.with(|m| m.borrow_mut().remove(&id));
        NAV_BLOCKED.with(|m| m.borrow_mut().remove(&id));
        self.leaving.remove(&id);
        POPUPS.with(|p| p.borrow_mut().remove(&id));
        self.popups.remove(&id);
        self.gone.remove(&id);
        self.prepared.remove(&id);
        self.picking = self.picking.filter(|p| *p != id);
        self.insecure.remove(&id);
        self.login_users.remove(&id);
        if let Some(t) = self.model.tab_mut(id) {
            t.state = TabState::Discarded;
            t.loading = false;
            t.audible = false;
            t.downloading = false;
            t.unsaved_input = false;
            t.capturing_media = false;
            t.connected = false;
        }
    }

    /// Descarta (dorme) uma aba e registra a linha de base para medir o que foi liberado.
    fn discard(&mut self, id: TabId) {
        if !self.views.contains_key(&id) {
            return;
        }
        self.discard_baseline.get_or_insert((self.mem.browser_private, self.mem_asked));
        self.drop_view(id);
        self.changed(false);
    }

    fn close_tab(&mut self, id: TabId) {
        self.hide_preview();
        let was_active = self.model.active_tab() == Some(id);
        let now = self.now();
        self.drop_view(id);
        self.model.close_tab(id, now);
        self.snapshots.remove(&id);
        self.snapshot_order.retain(|t| *t != id);
        if self.split.is_some_and(|(a, b)| a == id || b == id) {
            self.unsplit();
        }
        if self.restoring.is_some_and(|(r, _)| r == id) {
            self.end_restoring();
        }
        if self.fullscreen == Some(id) {
            self.exit_fullscreen();
        }
        if was_active {
            self.show_active();
        }
        self.changed(true);
    }

    fn reopen_closed(&mut self) {
        // Da mais recente para a mais antiga: o que foi fechado desde que o Pluma abriu, depois as
        // abas que estavam abertas quando ele foi fechado (juntas, como no Chrome e no Firefox) e
        // só então as fechadas antes disso.
        if self.model.closed_now == 0 && self.previous.is_some() {
            return self.restore_answer(true);
        }
        let now = self.now();
        let previous = self.model.active_tab();
        if self.model.reopen_closed(now).is_some() {
            if let Some(p) = previous {
                self.send_to_background(p);
            }
            self.show_active();
        } else {
            self.toast(self.tr("Nenhuma aba fechada recentemente.", "No recently closed tabs."));
        }
    }

    /// Descarta uma aba manualmente. `explicit` = pedido direto do usuário para esta aba.
    fn sleep_tab(&mut self, id: TabId, explicit: bool) {
        if self.model.active_tab() == Some(id) || !self.views.contains_key(&id) {
            return;
        }
        let Some(t) = self.model.tab(id) else { return };
        let p = self.protections(id);
        if p.blocks_discard() {
            if explicit {
                let why = if t.unsaved_input {
                    self.tr("tem dados digitados não enviados", "it has typed data that was not sent")
                } else if t.audible {
                    self.tr("está tocando áudio", "it is playing audio")
                } else if t.downloading {
                    self.tr("tem um download em andamento", "it has a download in progress")
                } else if t.capturing_media {
                    self.tr("está em chamada, usando câmera ou microfone ou apresentando a tela", "it is in a call, using the camera or microphone, or sharing the screen")
                } else {
                    self.tr("está marcada para ficar acordada", "it is marked to stay awake")
                };
                self.toast(&format!("{} {why}.", self.tr("Esta aba não foi colocada para dormir porque", "This tab was not put to sleep because")));
            }
            return;
        }
        self.discard(id);
    }

    fn protections(&self, id: TabId) -> Protections {
        let Some(t) = self.model.tab(id) else { return Protections::default() };
        Protections {
            audible: t.audible,
            capturing_media: t.capturing_media,
            downloading: t.downloading,
            unsaved_input: t.unsaved_input,
            devtools_open: false,
            pinned: t.data.pinned,
            keep_awake: t.data.keep_awake,
            connected: t.connected,
        }
    }

    // =====================================================================
    // Memória e política
    // =====================================================================

    /// Pede uma medição (uma por vez); a resposta chega em `memory_ready`.
    fn ask_memory(&mut self) {
        if self.mem_asked == self.mem_seen && self.mem_tx.send(self.mem_asked + 1).is_ok() {
            self.mem_asked += 1;
        }
    }

    fn memory_ready(&mut self) {
        while let Ok((n, mem)) = self.mem_rx.try_recv() {
            self.mem = mem;
            self.mem_seen = n;
            // Só vale uma medição pedida depois do descarte.
            if let Some((before, _)) = self.discard_baseline.take_if(|(_, asked)| n > *asked) {
                // Conservador: se outra aba cresceu no meio tempo, conta menos (nunca mais).
                self.freed_bytes += before.saturating_sub(self.mem.browser_private);
            }
        }
    }

    fn run_policy(&mut self) {
        if self.memory_policy_off() {
            return;
        }
        let now = self.now();
        let visible = self.visible_tabs();
        let active_ws = self.model.active_workspace;
        // Minimizada, a aba da tela também conta como parada: pode congelar (dormir, não).
        let minimized = self.minimized;
        let infos: Vec<TabInfo> = self
            .model
            .tabs
            .iter()
            .filter(|t| !self.creating.contains(&t.data.id))
            .map(|t| TabInfo {
                id: tab_policy::TabId(t.data.id),
                state: match visible.contains(&t.data.id) {
                    true if self.asleep.contains(&t.data.id) => TabState::Frozen,
                    true if minimized.is_some() => TabState::Background,
                    true => TabState::Active,
                    false => t.state,
                },
                last_active_ms: minimized.filter(|_| visible.contains(&t.data.id)).unwrap_or(t.last_active_ms),
                protections: self.protections(t.data.id),
                memory_bytes: None,
                in_active_workspace: t.data.workspace == active_ws,
            })
            .collect();
        let sys = tab_policy::SystemMemory { total_bytes: self.mem.sys_total, available_bytes: self.mem.sys_available };
        let evaluation = tab_policy::evaluate(&self.policy, &sys, now, &infos);
        for action in evaluation.actions {
            match action {
                Action::Freeze(tab_policy::TabId(id)) => {
                    if let Some(v) = self.views.get(&id) {
                        views::try_suspend(&v.webview, id);
                    }
                }
                Action::Discard { id: tab_policy::TabId(id), .. } => {
                    if !visible.contains(&id) {
                        self.discard(id);
                    }
                }
            }
        }
    }

    // =====================================================================
    // Shield
    // =====================================================================

    fn shield_ready(&mut self) {
        while let Ok(u) = self.shield_rx.try_recv() {
            if let Some(mut s) = u.shield {
                s.set_settings(self.shield_settings.clone());
                s.set_hidden(self.settings.hidden_elements.clone());
                SHIELD.with(|cell| *cell.borrow_mut() = Some(s));
            }
            self.shield_updated = u.updated;
            self.shield_busy = u.busy;
            self.send_settings();
            self.changed(false);
        }
        if SHIELD.with(|s| s.borrow().is_some()) {
            for id in std::mem::take(&mut self.waiting_shield) {
                self.tab_ready(id);
            }
        }
    }

    /// Recarrega a aba ativa com o bloqueador no estado novo.
    fn reload_with_rules(&mut self) {
        let Some(id) = self.model.active_tab() else { return };
        match (self.views.get(&id), self.active_url()) {
            (Some(v), Some(url)) if url.starts_with("http") => views::reload_with_rules(&v.webview, id, &url),
            _ => self.reload_active(),
        }
    }

    fn apply_hidden(&self) {
        SHIELD.with(|cell| {
            if let Some(s) = cell.borrow_mut().as_mut() {
                s.set_hidden(self.settings.hidden_elements.clone());
            }
        });
        if let (Some(v), Some(url)) = (self.active_view(), self.active_url()) {
            if let Some(id) = self.model.active_tab() {
                views::refresh_rules(&v.webview, id, &url);
            }
        }
    }

    /// Guarda o pop-up barrado (o botão na barra de endereço mostra a lista e deixa abrir).
    fn popup_blocked(&mut self, id: TabId, url: String) {
        if let Some(t) = self.model.tab_mut(id) {
            t.blocked += 1;
        }
        self.settings.blocked_total += 1;
        let list = self.popups.entry(id).or_default();
        list.retain(|u| *u != url);
        list.push(url);
        if list.len() > 8 {
            list.remove(0);
        }
        self.changed(false);
    }

    /// Começa a escolha de um elemento para esconder, na própria página.
    fn pick_element(&mut self, id: TabId) {
        let Some(v) = self.views.get(&id) else { return };
        let labels = if self.is_pt() {
            json!({ "hint": "Clique no que você quer esconder", "confirm": "Esconder este elemento?", "bigger": "Pegar área maior", "hide": "Esconder", "cancel": "Cancelar" })
        } else {
            json!({ "hint": "Click what you want to hide", "confirm": "Hide this element?", "bigger": "Select larger area", "hide": "Hide", "cancel": "Cancel" })
        };
        views::exec(&v.webview, &PICKER_JS.replace("/*LABELS*/{}", &labels.to_string()));
        unsafe {
            let _ = v.controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
        }
        self.picking = Some(id);
    }

    fn apply_shield_settings(&mut self) {
        let settings = self.shield_settings.clone();
        SHIELD.with(|cell| {
            if let Some(s) = cell.borrow_mut().as_mut() {
                s.set_settings(settings);
            }
        });
        self.changed(true);
    }

    fn content_message(&mut self, id: TabId, raw: &str) {
        #[derive(Deserialize)]
        struct Msg {
            pluma: String,
            #[serde(default)]
            v: bool,
            #[serde(default)]
            classes: Vec<String>,
            #[serde(default)]
            ids: Vec<String>,
            #[serde(default)]
            url: String,
            #[serde(default)]
            selector: String,
            #[serde(default)]
            data: String,
        }
        let Ok(msg) = serde_json::from_str::<Msg>(raw) else { return };
        match msg.pluma.as_str() {
            "peek" => {
                #[derive(Deserialize)]
                struct PeekMsg {
                    url: String,
                }
                if let Ok(m) = serde_json::from_str::<PeekMsg>(raw) {
                    if m.url.starts_with("http") {
                        self.open_peek(id, m.url);
                    }
                }
            }
            "open_bg" => {
                if msg.url.starts_with("http") {
                    let now = self.now();
                    let new_id = self.model.open_tab(&msg.url, Some(id), false, now);
                    if self.settings.prefs.switch_to_new {
                        self.activate(new_id);
                    } else {
                        self.create_view(new_id);
                    }
                    self.changed(true);
                }
            }
            "readerable" => {
                if let Some(t) = self.model.tab_mut(id) {
                    t.readerable = msg.v;
                }
                self.changed(false);
            }
            // Câmera, microfone, tela ou chamada em andamento (começou ou acabou).
            "live" => {
                if let Some(t) = self.model.tab_mut(id) {
                    t.capturing_media = msg.v;
                }
            }
            "linked" => {
                if let Some(t) = self.model.tab_mut(id) {
                    t.connected = msg.v;
                }
            }
            "dirty" => {
                if let Some(t) = self.model.tab_mut(id) {
                    t.unsaved_input = msg.v;
                }
                self.changed(false);
            }
            "cosmetic" => {
                let (Some(v), Some(t)) = (self.views.get(&id), self.model.tab(id)) else { return };
                let url = MAIN_NAV.with(|m| m.borrow().get(&id).cloned()).unwrap_or_else(|| t.data.url.clone());
                let selectors = SHIELD.with(|s| {
                    s.borrow().as_ref().map(|sh| sh.generic_selectors(&url, msg.classes.iter().take(4000), msg.ids.iter().take(4000))).unwrap_or_default()
                });
                if !selectors.is_empty() {
                    views::post_json(&v.webview, &json!({ "pluma": "hide", "selectors": selectors }).to_string());
                }
            }
            "popup" => self.popup_blocked(id, msg.url.chars().take(2000).collect()),
            // Só vale para a aba em que o usuário abriu o seletor (a página não pode forjar).
            "hide-element" if self.picking == Some(id) => {
                self.picking = None;
                let Some(site) = self.model.tab(id).and_then(|t| shield::host_of(&t.data.url)).map(shield::site_key) else { return };
                if msg.selector.is_empty() || msg.selector.len() > 600 || msg.selector.contains(['{', '}']) {
                    return;
                }
                let list = self.settings.hidden_elements.entry(site).or_default();
                if list.len() < MAX_HIDDEN_PER_SITE && !list.contains(&msg.selector) {
                    list.push(msg.selector);
                }
                self.apply_hidden();
                self.save_settings();
                self.toast(if self.is_pt() { "Elemento escondido neste site. Para desfazer: Configurações › Bloqueador." } else { "Element hidden on this site. To undo: Settings › Blocker." });
            }
            "icon" => {
                if self.model.is_private(id) || !msg.url.starts_with("https://") || msg.url.len() > 1000 {
                    return;
                }
                let Some(host) = self.model.tab(id).and_then(|t| site_icons::host_key(&t.data.url)) else { return };
                if self.site_icons.large.contains_key(&host) {
                    return;
                }
                if msg.data.starts_with("data:image/") && msg.data.contains(";base64,") {
                    self.site_icons_dirty |= self.site_icons.set_large(host, msg.data);
                } else if self.icon_requested.insert(format!("{host}#page")) {
                    let _ = self.icon_tx.send(site_icons::Job { host, urls: vec![msg.url], large: true });
                }
            }
            _ => {}
        }
    }

    // =====================================================================
    // Janela
    // =====================================================================

    /// Devolve memória ao Windows sem atrapalhar ninguém:
    /// - abas que acabaram de carregar em segundo plano (o motor só libera quando o pedido chega
    ///   **depois** da carga; o que é feito ao criar a aba não adianta);
    /// - a página da tela, se o usuário está há tempo em outro programa e ela não toca nada.
    fn rest_when_unused(&mut self) {
        let visible = self.visible_tabs();
        // O motor só age quando o nível **muda**: volta ao normal num tique e baixa no seguinte.
        for (id, step) in std::mem::take(&mut self.to_trim) {
            if let (false, Some(v)) = (visible.contains(&id) || self.leaving.contains_key(&id), self.views.get(&id)) {
                views::set_low_memory(&v.webview, step > 0);
                if step == 0 {
                    self.to_trim.insert(id, 1);
                }
            }
        }
        if self.minimized.is_some() {
            self.away = None;
            return;
        }
        let front = unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() } == self.hwnd;
        let now = self.now();
        let low = match (front, self.away) {
            (true, Some((_, rested))) => {
                self.away = None;
                if !rested {
                    return;
                }
                false
            }
            (false, None) => {
                self.away = Some((now, false));
                return;
            }
            (false, Some((since, false))) if now.saturating_sub(since) >= self.policy.freeze_after_ms && !self.memory_policy_off() => {
                if visible.iter().any(|id| self.protections(*id).blocks_freeze()) {
                    return;
                }
                self.away = Some((since, true));
                true
            }
            _ => return,
        };
        for v in self.ui.iter().chain(visible.iter().filter_map(|id| self.views.get(id))) {
            views::set_low_memory(&v.webview, low);
        }
        if low {
            self.trim_background();
        }
    }

    /// Com a janela inteira em repouso, o motor enxuga bem mais: repete o pedido nas outras abas.
    fn trim_background(&mut self) {
        let visible = self.visible_tabs();
        let hidden: Vec<_> = self.views.keys().filter(|id| !visible.contains(id)).copied().collect();
        self.to_trim.extend(hidden.into_iter().map(|id| (id, 0)));
    }

    /// Minimizou: nada está à vista, então a página e a interface devolvem memória ao Windows.
    /// Áudio continua tocando. Na volta, tudo retorna ao normal em `layout`.
    fn set_minimized(&mut self, on: bool) {
        self.minimized = on.then(|| self.now());
        self.asleep.clear();
        let shown: Vec<_> = self.visible_tabs();
        let views = self.ui.iter().chain(shown.iter().filter_map(|id| self.views.get(id)));
        for v in views {
            if on {
                unsafe {
                    let _ = v.controller.SetIsVisible(false);
                }
            }
            views::set_low_memory(&v.webview, on);
        }
        if !on {
            let now = self.now();
            for id in shown {
                if let Some(t) = self.model.tab_mut(id) {
                    t.last_active_ms = now;
                }
            }
            self.send_memory();
        } else {
            self.trim_background();
        }
    }

    pub fn layout(&mut self) {
        let iconic = unsafe { windows::Win32::UI::WindowsAndMessaging::IsIconic(self.hwnd) }.as_bool();
        if iconic != self.minimized.is_some() {
            self.set_minimized(iconic);
        }
        if iconic {
            return; // sem área útil: ajustar agora faria a página se redesenhar em tamanho zero
        }
        let mut rc = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut rc);
        }
        let scale = unsafe { GetDpiForWindow(self.hwnd) }.max(96) as f32 / 96.0;
        let maximized = unsafe { windows::Win32::UI::WindowsAndMessaging::IsZoomed(self.hwnd) }.as_bool();
        if maximized != self.maximized {
            self.maximized = maximized;
            self.state_dirty = true;
        }
        let active = self.model.active_tab();
        let fullscreen = self.fullscreen.filter(|f| Some(*f) == active);
        // Fora da tela cheia/maximizada, uma faixa fina no topo fica livre para redimensionar a janela.
        let inset = if maximized || fullscreen.is_some() { 0 } else { (TOP_RESIZE_DIP as f32 * scale).round() as i32 };
        let band = ((BAND_DIP + self.band_extra) as f32 * scale).round() as i32;
        let full = RECT { top: inset, ..rc };
        let has_view = active.is_some_and(|a| self.views.contains_key(&a));
        let new_tab_page = active.and_then(|a| self.model.tab(a)).is_some_and(|t| t.data.url.is_empty() || is_internal(&t.data.url));
        // Aba reabrindo atrás da foto: a interface (com a foto) cobre a página até ela ficar pronta.
        let restoring = self.restoring.is_some_and(|(r, _)| Some(r) == active);
        let split = self.split.filter(|(a, b)| Some(*a) == active || Some(*b) == active);

        let (mut ui_rect, ui_visible, content_rect, content_visible) = if fullscreen.is_some() {
            (full, false, rc, true)
        } else if self.overlay || new_tab_page || (restoring && split.is_none()) {
            // Menu/painel aberto ou página "Nova aba": a interface ocupa a janela inteira.
            (full, true, full, false)
        } else {
            let ui = RECT { bottom: (inset + band).min(full.bottom), ..full };
            let content = RECT { top: (inset + band).min(full.bottom), ..full };
            (ui, true, content, has_view)
        };
        // Tela dividida: dois painéis com um vão de 6 DIP no meio.
        let gap = (6.0 * scale).round() as i32;
        let mid = (content_rect.left + content_rect.right) / 2;
        let left_rect = RECT { right: mid - gap / 2, ..content_rect };
        let right_rect = RECT { left: mid + (gap - gap / 2), ..content_rect };

        // Pré-visualização: painel no centro da área da página, com espaço em cima para a barra dela.
        if let Some(pv) = self.peek.as_ref().and_then(|p| p.view.as_ref()) {
            let area = RECT { top: (inset + band).min(full.bottom), ..full };
            let (w, h) = (area.right - area.left, area.bottom - area.top);
            let r = RECT {
                left: area.left + w / 10,
                right: area.right - w / 10,
                top: area.top + (52.0 * scale).round() as i32,
                bottom: area.bottom - (h / 25).max((12.0 * scale) as i32),
            };
            let visible = self.overlay;
            unsafe {
                let _ = pv.controller.SetBounds(r);
                let _ = pv.controller.SetIsVisible(visible);
            }
            if visible {
                self.raise_child_at(r);
            }
            let dip = |v: i32| (v as f32 / scale).round() as i32;
            let rect = json!({ "x": dip(r.left), "y": dip(r.top - inset), "w": dip(r.right - r.left), "h": dip(r.bottom - r.top) });
            self.post_ui(json!({ "type": "peekRect", "rect": rect }));
        }

        // Menu leve aberto sobre a página: a interface cobre a janela, recortada na faixa de cima
        // e nos menus; o resto continua sendo a página, viva (vídeo tocando, cliques chegando nela).
        let floating = self.float_on && content_visible && fullscreen.is_none() && ui_visible;
        let ui_host = self.ui_host.filter(|h| unsafe { windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(*h)).as_bool() });
        let clip = if floating { ui_host } else { None };
        if let Some(h) = clip {
            unsafe { set_float_region(h, full.right - full.left, band.min(full.bottom - full.top), &self.float, scale) };
            self.ui_clipped = true;
            ui_rect = full;
        }
        unsafe {
            if let Some(ui) = &self.ui {
                let _ = ui.controller.SetBounds(ui_rect);
                let _ = ui.controller.SetIsVisible(ui_visible);
            }
            use windows::Win32::Graphics::Gdi::SetWindowRgn;
            use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, HWND_TOP, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE};
            if let Some(h) = clip {
                let _ = SetWindowPos(h, Some(HWND_TOP), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            } else if self.ui_clipped {
                // Já encolhida de volta para a faixa: tira o recorte.
                self.ui_clipped = false;
                if let Some(h) = ui_host {
                    SetWindowRgn(h, None, true);
                }
            }
        }
        if ui_host.is_none() && ui_visible && !floating {
            // A janela do motor da interface é a filha que ocupa exatamente a área dela.
            self.ui_host = self.child_at(ui_rect);
        }
        unsafe {
            for (id, v) in &self.views {
                let placement = match split {
                    Some((a, _)) if fullscreen.is_none() && *id == a => Some(left_rect),
                    Some((_, b)) if fullscreen.is_none() && *id == b => Some(right_rect),
                    _ if Some(*id) == active => Some(content_rect),
                    _ => None,
                };
                match placement {
                    Some(r) => {
                        let _ = v.controller.SetBounds(r);
                        let _ = v.controller.SetIsVisible(content_visible || (split.is_some() && !self.overlay && !new_tab_page));
                    }
                    // Sendo fotografada: continua desenhando, mas fora da área da janela.
                    None if self.leaving.contains_key(id) => {
                        let shift = rc.right - rc.left + 100;
                        let _ = v.controller.SetBounds(RECT { left: content_rect.left - shift, right: content_rect.right - shift, ..content_rect });
                    }
                    None => {
                        let _ = v.controller.SetIsVisible(false);
                    }
                }
            }
        }
    }

    /// Traz a janela para a frente (link clicado em outro programa).
    fn bring_to_front(&self) {
        use windows::Win32::UI::WindowsAndMessaging::{IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE};
        unsafe {
            if IsIconic(self.hwnd).as_bool() {
                let _ = ShowWindow(self.hwnd, SW_RESTORE);
            }
            let _ = SetForegroundWindow(self.hwnd);
        }
    }

    /// Põe no topo a janela filha (webview) que ocupa exatamente `r` (coordenadas do cliente).
    /// O WebView2 não expõe o HWND do controller; a pré-visualização precisa ficar acima da
    /// interface, que nesse momento cobre a janela inteira.
    /// Janela filha com exatamente esse retângulo (área do cliente).
    fn child_at(&self, r: RECT) -> Option<windows::Win32::Foundation::HWND> {
        use windows::Win32::Foundation::POINT;
        use windows::Win32::Graphics::Gdi::ClientToScreen;
        use windows::Win32::UI::WindowsAndMessaging::{GetWindow, GetWindowRect, GW_CHILD, GW_HWNDNEXT};
        unsafe {
            let mut tl = POINT { x: r.left, y: r.top };
            let mut br = POINT { x: r.right, y: r.bottom };
            let _ = ClientToScreen(self.hwnd, &mut tl);
            let _ = ClientToScreen(self.hwnd, &mut br);
            let mut child = GetWindow(self.hwnd, GW_CHILD).ok();
            while let Some(c) = child {
                let mut wr = RECT::default();
                if GetWindowRect(c, &mut wr).is_ok() && wr.left == tl.x && wr.top == tl.y && wr.right == br.x && wr.bottom == br.y {
                    return Some(c);
                }
                child = GetWindow(c, GW_HWNDNEXT).ok();
            }
            None
        }
    }

    fn raise_child_at(&self, r: RECT) {
        use windows::Win32::Foundation::POINT;
        use windows::Win32::Graphics::Gdi::ClientToScreen;
        use windows::Win32::UI::WindowsAndMessaging::{GetWindow, GetWindowRect, SetWindowPos, GW_CHILD, GW_HWNDNEXT, HWND_TOP, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE};
        unsafe {
            let mut tl = POINT { x: r.left, y: r.top };
            let mut br = POINT { x: r.right, y: r.bottom };
            let _ = ClientToScreen(self.hwnd, &mut tl);
            let _ = ClientToScreen(self.hwnd, &mut br);
            let mut child = GetWindow(self.hwnd, GW_CHILD).ok();
            while let Some(c) = child {
                let mut wr = RECT::default();
                if GetWindowRect(c, &mut wr).is_ok() && wr.left == tl.x && wr.top == tl.y && wr.right == br.x && wr.bottom == br.y {
                    let _ = SetWindowPos(c, Some(HWND_TOP), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                    return;
                }
                child = GetWindow(c, GW_HWNDNEXT).ok();
            }
        }
    }

    /// Tela cheia real (sem moldura, cobrindo o monitor), para vídeos.
    fn set_window_fullscreen(&mut self, on: bool) {
        use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
        use windows::Win32::UI::WindowsAndMessaging::*;
        unsafe {
            if on && self.saved_placement.is_none() {
                let mut wp = WINDOWPLACEMENT { length: std::mem::size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
                let _ = GetWindowPlacement(self.hwnd, &mut wp);
                let style = GetWindowLongPtrW(self.hwnd, GWL_STYLE);
                self.saved_placement = Some((wp, style));
                let monitor = MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST);
                let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
                let _ = GetMonitorInfoW(monitor, &mut mi);
                SetWindowLongPtrW(self.hwnd, GWL_STYLE, style & !(WS_OVERLAPPEDWINDOW.0 as isize));
                let r = mi.rcMonitor;
                let _ = SetWindowPos(self.hwnd, Some(HWND_TOP), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOOWNERZORDER | SWP_FRAMECHANGED);
            } else if !on {
                if let Some((wp, style)) = self.saved_placement.take() {
                    SetWindowLongPtrW(self.hwnd, GWL_STYLE, style);
                    let _ = SetWindowPlacement(self.hwnd, &wp);
                    let _ = SetWindowPos(self.hwnd, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_FRAMECHANGED);
                }
            }
        }
    }

    fn exit_fullscreen(&mut self) {
        self.fullscreen = None;
        self.set_window_fullscreen(false);
        self.layout();
    }

    fn focus_active(&self) {
        if self.overlay {
            return;
        }
        if let Some(v) = self.active_view() {
            unsafe {
                let _ = v.controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
            }
        }
    }

    fn update_title(&self) {
        let title = self
            .model
            .active_tab()
            .and_then(|id| self.model.tab(id))
            .map(|t| if t.data.title.is_empty() { t.data.url.clone() } else { t.data.title.clone() })
            .filter(|t| !t.is_empty())
            .map(|t| format!("{t} — Pluma"))
            .unwrap_or_else(|| "Pluma".to_string());
        let w = wide(&title);
        unsafe {
            let _ = SetWindowTextW(self.hwnd, windows::core::PCWSTR(w.as_ptr()));
        }
    }

    fn save_session(&mut self) {
        if self.is_extra_window() {
            self.session_dirty = false; // a sessão que volta é a da janela principal
            return;
        }
        let mut session = self.model.to_session(Some(self.shield_settings.clone()));
        session.clean = self.closing;
        session.asking = self.restore_asking;
        self.session_dirty = false;
        if let Ok(bytes) = serde_json::to_vec_pretty(&session) {
            self.disk.write("session.json", bytes);
        }
    }

    fn save_history(&mut self) {
        self.history_dirty = false;
        self.history_touched.clear();
        if let Ok(bytes) = serde_json::to_vec(&self.history) {
            self.disk.write("history.json", bytes);
        }
    }

    fn close_window(&mut self) {
        if self.closing {
            return;
        }
        // Como no Firefox e no Chrome: fechar com download em andamento pergunta antes.
        if !self.quit_anyway && self.ui_ready && self.confirm_close_downloads() {
            return;
        }
        self.closing = true;
        crate::watchdog::closing();
        self.write_settings();
        self.save_session();
        if self.history_dirty {
            self.save_history();
        }
        if self.settings.prefs.clear_on_exit && self.mode == WindowMode::Main {
            // Some da tela já; o processo espera o motor apagar (no máximo até o próximo tique).
            unsafe {
                use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
            self.history.clear();
            self.save_history();
            self.forget_previous();
            if self.settings.prefs.on_start != "restore" {
                self.model.tabs.retain(|t| t.data.pinned);
                self.model.closed.clear();
                self.save_session();
            }
            if self.clear_engine(views::ClearKinds { site_data: true, cache: true, forms: true }, 0, true) {
                return;
            }
        }
        self.finish_closing();
    }

    fn finish_closing(&mut self) {
        views::taskbar_progress(self.hwnd, None);
        for (_, v) in self.views.drain().chain(self.parked.drain()) {
            unsafe {
                let _ = v.controller.Close();
            }
        }
        if let Some(ui) = self.ui.take() {
            unsafe {
                let _ = ui.controller.Close();
            }
        }
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
        // A janela já sumiu: espera o disco terminar de gravar antes de o processo acabar.
        if !self.disk.sync(Duration::from_secs(60)) {
            crate::watchdog::note("fechado sem conseguir gravar tudo");
        }
        crate::watchdog::flush();
    }
}

/// Textos do menu de contexto das páginas, no idioma da interface.
fn menu_labels(settings: &Settings) -> views::MenuLabels {
    let pt = settings.language.clone().unwrap_or_else(locale).to_ascii_lowercase().starts_with("pt");
    if pt {
        views::MenuLabels { peek: "Pré-visualizar link".into(), split: "Abrir link em tela dividida".into(), hide_element: "Bloquear elemento…".into() }
    } else {
        views::MenuLabels { peek: "Preview link".into(), split: "Open link in split screen".into(), hide_element: "Block element…".into() }
    }
}

/// Localidade do usuário no Windows (ex.: "pt-BR"). Usa a região/formato, não só o idioma
/// da interface: no Brasil é comum ter o Windows em inglês com região "Português (Brasil)".
pub fn locale() -> String {
    let mut buf = [0u16; 85];
    let n = unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut buf) };
    if n > 1 {
        String::from_utf16_lossy(&buf[..(n as usize - 1)])
    } else {
        "en-US".into()
    }
}

/// Nome do espaço inicial no idioma do usuário.
fn default_workspace_name() -> &'static str {
    if locale().to_ascii_lowercase().starts_with("pt") { "Pessoal" } else { "Personal" }
}

/// Endereço vindo de outro programa: caminho de arquivo vira `file://`.
fn external_url(arg: &str) -> Option<String> {
    let path = std::path::Path::new(arg);
    if arg.contains("://") || !path.is_absolute() || !path.is_file() {
        return None;
    }
    let mut url = String::from("file:///");
    for b in arg.replace('\\', "/").bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b':' | b'-' | b'_' | b'.' | b'~' => url.push(b as char),
            _ => url.push_str(&format!("%{b:02X}")),
        }
    }
    Some(url)
}

/// Recorte da interface com menus abertos: a faixa de cima mais cada menu, com os cantos
/// arredondados como no CSS (raio 0 = canto reto).
unsafe fn set_float_region(h: windows::Win32::Foundation::HWND, width: i32, band: i32, rects: &[[i32; 8]], scale: f32) {
    use windows::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, SetWindowRgn, RGN_OR};
    let px = |v: i32| (v as f32 * scale).round() as i32;
    let rgn = CreateRectRgn(0, 0, width, band);
    for r in rects {
        let (x1, y1, x2, y2) = (px(r[0]), px(r[1]), px(r[0] + r[2]), px(r[1] + r[3]));
        let radii = [r[4], r[5], r[6], r[7]];
        let max = radii.iter().copied().max().unwrap_or(0).max(0);
        let part = if max > 0 { CreateRoundRectRgn(x1, y1, x2 + 1, y2 + 1, px(max * 2), px(max * 2)) } else { CreateRectRgn(x1, y1, x2, y2) };
        let m = px(max);
        // Cantos retos (ex.: topo das sugestões, colado na barra): completa com um quadrado.
        for (i, rad) in radii.iter().enumerate() {
            if max > 0 && *rad * 2 < max {
                let (cx, cy) = match i {
                    0 => (x1, y1),
                    1 => (x2 - m, y1),
                    2 => (x2 - m, y2 - m),
                    _ => (x1, y2 - m),
                };
                let sq = CreateRectRgn(cx, cy, cx + m, cy + m);
                CombineRgn(Some(part), Some(part), Some(sq), RGN_OR);
                let _ = DeleteObject(sq.into());
            }
        }
        CombineRgn(Some(rgn), Some(rgn), Some(part), RGN_OR);
        let _ = DeleteObject(part.into());
    }
    // O Windows passa a ser o dono da região.
    SetWindowRgn(h, Some(rgn), true);
}
