//! Criação e configuração das webviews (interface e abas) e registro dos eventos.

use std::path::Path;
use std::sync::mpsc;

use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::*;
use windows::core::{w, Interface, BOOL, PCWSTR, PWSTR};
use windows::Win32::Foundation::{E_POINTER, HWND};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_MBUTTON, VK_MENU, VK_SHIFT};

use crate::events::{push, wide, Event, BYPASS, HTTP_OK, MAIN_NAV, NAV_BLOCKED, PAGE_PREFS, PAGE_SCRIPTS, POPUPS, SHIELD, UPGRADED};
use crate::model::TabId;
use crate::shortcuts;

/// Script injetado em toda página: sinaliza dados não salvos e coleta classes/ids
/// para o bloqueio cosmético genérico.
const INJECT_JS: &str = concat!(include_str!("../content/inject.js"), "\n", include_str!("../content/logins.js"));
/// Parte do bloqueador montada por documento (ver `page_script`).
const PAGE_JS: &str = include_str!("../content/page.js");
const POPUP_GUARD_JS: &str = include_str!("../content/popup-guard.js");

fn take(p: PWSTR) -> String {
    take_pwstr(p)
}

/// Cria o ambiente WebView2 (um processo de browser compartilhado por todas as abas).
pub fn create_environment(user_data: &Path, browser_args: &str, language: &str) -> windows::core::Result<ICoreWebView2Environment> {
    let options = CoreWebView2EnvironmentOptions::default();
    unsafe {
        // Menus do motor e idioma pedido aos sites (Accept-Language).
        options.set_language(language.to_string());
        options.set_additional_browser_arguments(browser_args.to_string());
        // Extensões descompactadas (pasta com manifest.json), carregadas pelo usuário.
        options.set_are_browser_extensions_enabled(true);
    }
    let options: ICoreWebView2EnvironmentOptions = options.into();
    let folder = wide(&user_data.to_string_lossy());

    let (tx, rx) = mpsc::channel();
    CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), PCWSTR(folder.as_ptr()), &options, &handler)
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |error, env| {
            error?;
            tx.send(env.ok_or_else(|| windows::core::Error::from(E_POINTER))).ok();
            Ok(())
        }),
    )
    .map_err(|e| match e {
        webview2_com::Error::WindowsError(w) => w,
        other => windows::core::Error::new(E_POINTER, format!("{other}")),
    })?;
    rx.recv().map_err(|_| windows::core::Error::from(E_POINTER))?
}

/// Pede um controller novo; o resultado chega como evento.
/// Um erro aqui significa que o pedido nem foi aceito (nenhum evento virá).
pub fn create_controller(
    env: &ICoreWebView2Environment,
    hwnd: HWND,
    on_done: impl FnOnce(windows::core::Result<ICoreWebView2Controller>) -> Event + 'static,
) -> windows::core::Result<()> {
    create_controller_in(env, hwnd, None, on_done)
}

/// Como `create_controller`, num perfil próprio: `(nome, privado)`. Perfis separam cookies,
/// logins e armazenamento; o privado (InPrivate) não grava nada em disco.
pub fn create_controller_in(
    env: &ICoreWebView2Environment,
    hwnd: HWND,
    profile: Option<(String, bool)>,
    on_done: impl FnOnce(windows::core::Result<ICoreWebView2Controller>) -> Event + 'static,
) -> windows::core::Result<()> {
    let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |error, controller| {
        let result = error.and_then(|_| controller.ok_or_else(|| windows::core::Error::from(E_POINTER)));
        push(on_done(result));
        Ok(())
    }));
    match profile {
        None => unsafe { env.CreateCoreWebView2Controller(hwnd, &handler) },
        Some((name, private)) => unsafe {
            let env10 = env.cast::<ICoreWebView2Environment10>()?;
            let options = env10.CreateCoreWebView2ControllerOptions()?;
            let w = wide(&name);
            options.SetProfileName(PCWSTR(w.as_ptr()))?;
            options.SetIsInPrivateModeEnabled(private)?;
            env10.CreateCoreWebView2ControllerWithOptions(hwnd, &options, &handler)
        },
    }
}

fn accelerator_handler(ui: bool) -> ICoreWebView2AcceleratorKeyPressedEventHandler {
    AcceleratorKeyPressedEventHandler::create(Box::new(move |_controller, args| {
        let Some(args) = args else { return Ok(()) };
        unsafe {
            let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
            args.KeyEventKind(&mut kind)?;
            if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN {
                return Ok(());
            }
            let mut vk = 0u32;
            args.VirtualKey(&mut vk)?;
            let down = |k: i32| GetKeyState(k) < 0;
            let (ctrl, shift, alt) = (down(VK_CONTROL.0 as i32), down(VK_SHIFT.0 as i32), down(VK_MENU.0 as i32));
            if vk == shortcuts::VK_ESCAPE && !shift {
                // Esc segue para a página; o browser usa para fechar a pré-visualização e para
                // interromper o carregamento.
                push(Event::Escape { page: !ui });
                return Ok(());
            }
            let Some(sc) = shortcuts::map(vk, ctrl, shift, alt).or_else(|| shortcuts::map_ui(vk, ctrl, shift, alt).filter(|_| ui)) else {
                return Ok(());
            };
            args.SetHandled(true)?;
            let mut status = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
            args.PhysicalKeyStatus(&mut status)?;
            let repeat = status.WasKeyDown.as_bool();
            if !repeat || sc.repeats() {
                push(Event::Shortcut(sc));
            }
        }
        Ok(())
    }))
}

/// Configura a webview da interface (barra lateral, paleta).
/// Cor da faixa de abas (mesma do fundo da janela, para não piscar).
pub fn frame_color(dark: bool) -> (u8, u8, u8) {
    if dark {
        (0x35, 0x36, 0x3a)
    } else {
        (0xec, 0xed, 0xef)
    }
}

/// Conta as vezes em que o motor foi criado: avisos de um motor que já morreu são ignorados.
pub static ENGINE_EPOCH: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Avisa quando um processo do motor que atende esta webview cai.
fn watch_failures(webview: &ICoreWebView2, tab: TabId) -> windows::core::Result<()> {
    let epoch = ENGINE_EPOCH.load(std::sync::atomic::Ordering::Relaxed);
    let mut token = 0i64;
    unsafe {
        webview.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(move |_wv, args| {
                if let Some(args) = args {
                    let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                    args.ProcessFailedKind(&mut kind)?;
                    push(Event::ProcessFailed(tab, kind.0, epoch));
                }
                Ok(())
            })),
            &mut token,
        )
    }
}

/// O processo principal do motor desta webview ainda existe?
pub fn engine_alive(webview: &ICoreWebView2) -> bool {
    let mut pid = 0u32;
    unsafe { webview.BrowserProcessId(&mut pid) }.is_ok()
}

pub fn setup_ui(controller: &ICoreWebView2Controller, debug: bool, dark: bool) -> windows::core::Result<ICoreWebView2> {
    unsafe {
        let webview = controller.CoreWebView2()?;
        let settings = webview.Settings()?;
        settings.SetAreDefaultContextMenusEnabled(debug)?;
        settings.SetAreDevToolsEnabled(debug)?;
        settings.SetIsZoomControlEnabled(false)?;
        settings.SetIsStatusBarEnabled(false)?;
        if let Ok(s3) = settings.cast::<ICoreWebView2Settings3>() {
            s3.SetAreBrowserAcceleratorKeysEnabled(debug)?;
        }
        // Faixa de abas = barra de título: o CSS "app-region: drag" arrasta/maximiza a janela.
        if let Ok(s9) = settings.cast::<ICoreWebView2Settings9>() {
            s9.SetIsNonClientRegionSupportEnabled(true)?;
        }
        if let Ok(c2) = controller.cast::<ICoreWebView2Controller2>() {
            let (r, g, b) = frame_color(dark);
            c2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: r, G: g, B: b })?;
        }
        watch_failures(&webview, crate::browser::UI_ID)?;
        let mut token = 0i64;
        webview.add_WebMessageReceived(
            &WebMessageReceivedEventHandler::create(Box::new(|_wv, args| {
                if let Some(args) = args {
                    let mut p = PWSTR::null();
                    if args.WebMessageAsJson(&mut p).is_ok() {
                        push(Event::UiMessage(take(p)));
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        controller.add_AcceleratorKeyPressed(&accelerator_handler(true), &mut token)?;
        controller.add_GotFocus(
            &FocusChangedEventHandler::create(Box::new(|_, _| {
                push(Event::UiFocused);
                Ok(())
            })),
            &mut token,
        )?;
        // A interface nunca navega para fora: links externos viram abas.
        webview.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(|_wv, args| {
                if let Some(args) = args {
                    args.SetHandled(true)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        Ok(webview)
    }
}

fn resource_kind(ctx: COREWEBVIEW2_WEB_RESOURCE_CONTEXT, main_document: bool) -> shield::ResourceKind {
    use shield::ResourceKind as K;
    match ctx {
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT if main_document => K::Document,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT => K::Subdocument,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT => K::Script,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET => K::Stylesheet,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE => K::Image,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT => K::Font,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA => K::Media,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST
        | COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH
        | COREWEBVIEW2_WEB_RESOURCE_CONTEXT_EVENT_SOURCE => K::Xhr,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET => K::WebSocket,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING | COREWEBVIEW2_WEB_RESOURCE_CONTEXT_CSP_VIOLATION_REPORT => K::Ping,
        _ => K::Other,
    }
}

/// Textos dos itens que o Pluma adiciona ao menu de contexto das páginas.
pub struct MenuLabels {
    pub peek: String,
    pub split: String,
    pub hide_element: String,
}

/// Adiciona "Pré-visualizar link", "Abrir link em tela dividida" e "Bloquear elemento" ao menu do botão direito.
fn add_link_menu_items(env: &ICoreWebView2Environment, webview: &ICoreWebView2, tab: TabId, labels: &MenuLabels) -> windows::core::Result<()> {
    let (Ok(wv11), Ok(env9)) = (webview.cast::<ICoreWebView2_11>(), env.cast::<ICoreWebView2Environment9>()) else {
        return Ok(());
    };
    let (peek_label, split_label, hide_label) = (labels.peek.clone(), labels.split.clone(), labels.hide_element.clone());
    let mut token = 0i64;
    unsafe {
        wv11.add_ContextMenuRequested(
            &ContextMenuRequestedEventHandler::create(Box::new(move |_wv, args| {
                let Some(args) = args else { return Ok(()) };
                let target = args.ContextMenuTarget()?;
                let mut page = PWSTR::null();
                target.PageUri(&mut page)?;
                if tab != 0 && take(page).starts_with("http") {
                    let w = wide(&hide_label);
                    let item = env9.CreateContextMenuItem(PCWSTR(w.as_ptr()), None, COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_COMMAND)?;
                    let mut t = 0i64;
                    item.add_CustomItemSelected(
                        &CustomItemSelectedEventHandler::create(Box::new(move |_, _| {
                            push(Event::PickElement(tab));
                            Ok(())
                        })),
                        &mut t,
                    )?;
                    let items = args.MenuItems()?;
                    let mut n = 0u32;
                    items.Count(&mut n)?;
                    // Antes do último item ("Inspecionar").
                    items.InsertValueAtIndex(n.saturating_sub(1), &item)?;
                }
                let mut has_link = BOOL::default();
                target.HasLinkUri(&mut has_link)?;
                if !has_link.as_bool() {
                    return Ok(());
                }
                let mut p = PWSTR::null();
                target.LinkUri(&mut p)?;
                let url = take(p);
                if !url.starts_with("http") {
                    return Ok(());
                }
                let items = args.MenuItems()?;
                for (i, (label, split)) in [(&peek_label, false), (&split_label, true)].into_iter().enumerate() {
                    let w = wide(label);
                    let item = env9.CreateContextMenuItem(PCWSTR(w.as_ptr()), None, COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_COMMAND)?;
                    let url = url.clone();
                    let mut t = 0i64;
                    item.add_CustomItemSelected(
                        &CustomItemSelectedEventHandler::create(Box::new(move |_, _| {
                            push(if split { Event::SplitLink { source: tab, url: url.clone() } } else { Event::Peek { source: tab, url: url.clone() } });
                            Ok(())
                        })),
                        &mut t,
                    )?;
                    // Logo depois de "Abrir link em nova janela/aba" (topo do menu de link).
                    items.InsertValueAtIndex(1 + i as u32, &item)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
    }
    Ok(())
}

/// Configura a webview de uma aba e registra todos os eventos.
pub fn setup_tab(
    env: &ICoreWebView2Environment,
    controller: &ICoreWebView2Controller,
    tab: TabId,
    labels: &MenuLabels,
) -> windows::core::Result<ICoreWebView2> {
    unsafe {
        let webview = controller.CoreWebView2()?;
        let settings = webview.Settings()?;
        settings.SetIsStatusBarEnabled(true)?;
        settings.SetAreDevToolsEnabled(true)?;
        // Senhas: quem guarda é o Pluma (ver `passwords`). As que o motor já tinha salvo continuam
        // sendo preenchidas por ele, e entram no cofre no próximo login.
        if let Ok(s4) = settings.cast::<ICoreWebView2Settings4>() {
            s4.SetIsPasswordAutosaveEnabled(false)?;
        }
        if let Ok(c2) = controller.cast::<ICoreWebView2Controller2>() {
            c2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: 255, G: 255, B: 255 })?;
        }
        let mut token = 0i64;

        controller.add_AcceleratorKeyPressed(&accelerator_handler(false), &mut token)?;
        add_link_menu_items(env, &webview, tab, labels)?;
        controller.add_GotFocus(
            &FocusChangedEventHandler::create(Box::new(move |_, _| {
                push(Event::Focused(tab));
                Ok(())
            })),
            &mut token,
        )?;
        if let Ok(wv2) = webview.cast::<ICoreWebView2_2>() {
            wv2.add_DOMContentLoaded(
                &DOMContentLoadedEventHandler::create(Box::new(move |_, _| {
                    push(Event::DomReady(tab));
                    Ok(())
                })),
                &mut token,
            )?;
        }

        webview.add_SourceChanged(
            &SourceChangedEventHandler::create(Box::new(move |wv, _| {
                if let Some(wv) = wv {
                    let mut p = PWSTR::null();
                    wv.Source(&mut p)?;
                    push(Event::Source(tab, take(p)));
                }
                Ok(())
            })),
            &mut token,
        )?;

        webview.add_DocumentTitleChanged(
            &DocumentTitleChangedEventHandler::create(Box::new(move |wv, _| {
                if let Some(wv) = wv {
                    let mut p = PWSTR::null();
                    wv.DocumentTitle(&mut p)?;
                    push(Event::Title(tab, take(p)));
                }
                Ok(())
            })),
            &mut token,
        )?;

        webview.add_HistoryChanged(
            &HistoryChangedEventHandler::create(Box::new(move |wv, _| {
                if let Some(wv) = wv {
                    let (mut back, mut fwd) = (BOOL::default(), BOOL::default());
                    wv.CanGoBack(&mut back)?;
                    wv.CanGoForward(&mut fwd)?;
                    push(Event::History(tab, back.as_bool(), fwd.as_bool()));
                }
                Ok(())
            })),
            &mut token,
        )?;

        webview.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |wv, args| {
                if let (Some(wv), Some(args)) = (wv, args) {
                    let mut p = PWSTR::null();
                    args.Uri(&mut p)?;
                    let mut uri = take(p);
                    if let Some(again) = needs_https(tab, &uri) {
                        args.SetCancel(true)?;
                        NAV_BLOCKED.with(|m| m.borrow_mut().insert(tab, uri.clone()));
                        push(Event::Upgrade { tab, url: uri, again });
                        return Ok(());
                    }
                    if let Some(why) = blocked_navigation(tab, &uri) {
                        args.SetCancel(true)?;
                        NAV_BLOCKED.with(|m| m.borrow_mut().insert(tab, uri.clone()));
                        push(Event::NavBlocked { tab, url: uri, popup: why });
                        return Ok(());
                    }
                    // Requisições não carregam o fragmento (#...): compara sem ele.
                    if let Some(i) = uri.find('#') {
                        uri.truncate(i);
                    }
                    // Os scripts do bloqueador precisam estar registrados antes de o documento nascer.
                    prepare_page(&wv, tab, &uri);
                    // Registrado já (sem passar pela fila): as requisições do documento chegam antes.
                    MAIN_NAV.with(|m| m.borrow_mut().insert(tab, uri));
                }
                push(Event::NavStarting(tab));
                Ok(())
            })),
            &mut token,
        )?;

        webview.add_FrameNavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |wv, args| {
                if let (Some(wv), Some(args)) = (wv, args) {
                    let mut p = PWSTR::null();
                    args.Uri(&mut p)?;
                    prepare_frame(&wv, tab, &take(p));
                }
                Ok(())
            })),
            &mut token,
        )?;

        webview.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |_wv, args| {
                let mut ok = BOOL::default();
                let mut why = COREWEBVIEW2_WEB_ERROR_STATUS::default();
                if let Some(args) = args {
                    args.IsSuccess(&mut ok)?;
                    args.WebErrorStatus(&mut why)?;
                }
                let canceled = why == COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED;
                push(Event::NavCompleted { tab, ok: ok.as_bool(), canceled });
                Ok(())
            })),
            &mut token,
        )?;

        if let Ok(wv15) = webview.cast::<ICoreWebView2_15>() {
            // A imagem vem da própria aba (já baixada por ela): a interface não faz
            // requisições aos sites nem envia cookies para buscar favicons.
            wv15.add_FaviconChanged(
                &FaviconChangedEventHandler::create(Box::new(move |wv, _| {
                    if let Some(wv) = wv.and_then(|w| w.cast::<ICoreWebView2_15>().ok()) {
                        let handler = GetFaviconCompletedHandler::create(Box::new(move |error, stream| {
                            let data = match (error, stream) {
                                (Ok(()), Some(s)) => read_stream(&s, 256 * 1024)
                                    .filter(|b| !b.is_empty())
                                    .map(|b| format!("data:image/png;base64,{}", base64(&b)))
                                    .unwrap_or_default(),
                                _ => String::new(),
                            };
                            push(Event::Favicon(tab, data));
                            Ok(())
                        }));
                        wv.GetFavicon(COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG, &handler)?;
                    }
                    Ok(())
                })),
                &mut token,
            )?;
        }

        if let Ok(wv8) = webview.cast::<ICoreWebView2_8>() {
            wv8.add_IsDocumentPlayingAudioChanged(
                &IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |wv, _| {
                    if let Some(wv) = wv.and_then(|w| w.cast::<ICoreWebView2_8>().ok()) {
                        let mut playing = BOOL::default();
                        wv.IsDocumentPlayingAudio(&mut playing)?;
                        push(Event::Audio(tab, playing.as_bool()));
                    }
                    Ok(())
                })),
                &mut token,
            )?;
        }

        webview.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(move |_wv, args| {
                let Some(args) = args else { return Ok(()) };
                let mut p = PWSTR::null();
                args.Uri(&mut p)?;
                let uri = take(p);
                // Ctrl/Shift+clique ou botão do meio: abre em segundo plano, como nos browsers comuns.
                let background = GetKeyState(VK_CONTROL.0 as i32) < 0 || GetKeyState(VK_MBUTTON.0 as i32) < 0;
                let mut by_user = BOOL::default();
                args.IsUserInitiated(&mut by_user)?;
                if is_ad_popup(tab, &uri, by_user.as_bool()) {
                    args.SetHandled(true)?; // window.open() devolve null: nenhuma janela nasce
                    push(Event::PopupBlocked(tab, uri));
                    return Ok(());
                }
                let deferral = args.GetDeferral()?;
                push(Event::NewWindow { opener: tab, uri, background, args, deferral });
                Ok(())
            })),
            &mut token,
        )?;

        webview.add_WebMessageReceived(
            &WebMessageReceivedEventHandler::create(Box::new(move |_wv, args| {
                if let Some(args) = args {
                    let mut p = PWSTR::null();
                    if args.WebMessageAsJson(&mut p).is_ok() {
                        let json = take(p);
                        if json.starts_with("{\"pluma\":\"login") {
                            if json.len() <= 16 * 1024 {
                                let mut src = PWSTR::null();
                                args.Source(&mut src)?;
                                push(Event::Login { tab, source: take(src), json });
                            }
                            return Ok(());
                        }
                        // Página maliciosa pode mandar lixo enorme: limita.
                        if json.len() <= 256 * 1024 {
                            push(Event::ContentMessage(tab, json));
                        }
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;

        // Bloqueador de rede.
        let env2 = env.clone();
        webview.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |wv, args| {
                let (Some(wv), Some(args)) = (wv, args) else { return Ok(()) };
                let request = args.Request()?;
                let mut p = PWSTR::null();
                request.Uri(&mut p)?;
                let uri = take(p);
                if PAGE_PREFS.with(|p| p.borrow().gpc) {
                    let _ = request.Headers()?.SetHeader(w!("Sec-GPC"), w!("1"));
                }
                let mut ctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default();
                args.ResourceContext(&mut ctx)?;
                let main_doc = ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT
                    && MAIN_NAV.with(|m| m.borrow().get(&tab).is_none_or(|u| *u == uri));
                let kind = resource_kind(ctx, main_doc);
                // O motor pede o documento em paralelo com `NavigationStarting`: cancelar a
                // navegação não impede o pedido de sair. Responde aqui, sem tocar na rede.
                if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT && NAV_BLOCKED.with(|m| m.borrow().get(&tab).is_some_and(|u| *u == uri)) && !bypassed(&uri) {
                    let (reason, head) = (wide("Blocked by Pluma"), wide("Content-Type: text/html"));
                    return args.SetResponse(&env2.CreateWebResourceResponse(None, 403, PCWSTR(reason.as_ptr()), PCWSTR(head.as_ptr()))?);
                }
                if kind == shield::ResourceKind::Document {
                    return Ok(());
                }
                let mut p = PWSTR::null();
                wv.Source(&mut p)?;
                let page = take(p);
                // Quem pediu: o iframe (cabeçalho Referer) ou a própria página.
                let headers = request.Headers()?;
                let frame = header(&headers, w!("Referer"));
                let mut p = PWSTR::null();
                request.Method(&mut p)?;
                let method = take(p);
                let decision = SHIELD.with(|s| s.borrow().as_ref().map_or(shield::Decision::Allow, |sh| sh.check_request(&uri, &page, frame.as_deref(), kind, &method)));
                let (status, mime, body) = match decision {
                    shield::Decision::Allow => return Ok(()),
                    // fetch/XHR barrados falham como falha de rede, igual ao uBlock Origin. Uma
                    // resposta 403 parece "endereço expirou" e há players (YouTube) que insistem
                    // nela para sempre. A porta 1 é proibida no motor: falha na hora, sem rede.
                    shield::Decision::Block if kind == shield::ResourceKind::Xhr => {
                        request.SetUri(w!("http://0.0.0.0:1/blocked-by-pluma"))?;
                        push(Event::Blocked(tab, None));
                        return Ok(());
                    }
                    shield::Decision::Replace(mime, body) => (200, mime, body),
                    // Documento vazio em vez de erro: um 403 mostraria a tela de erro do motor no quadro.
                    shield::Decision::Block if kind == shield::ResourceKind::Subdocument => (200, "text/html".into(), Vec::new()),
                    shield::Decision::Block => (403, "text/plain".into(), Vec::new()),
                };
                let mut head = format!("Content-Type: {mime}\r\nCache-Control: no-store");
                match header(&headers, w!("Origin")) {
                    Some(o) => head.push_str(&format!("\r\nAccess-Control-Allow-Origin: {o}\r\nAccess-Control-Allow-Credentials: true")),
                    None => head.push_str("\r\nAccess-Control-Allow-Origin: *"),
                }
                let stream = if body.is_empty() { None } else { windows::Win32::UI::Shell::SHCreateMemStream(Some(&body)) };
                let (reason, head) = (wide(if status == 200 { "OK" } else { "Blocked by Pluma" }), wide(&head));
                let response = env2.CreateWebResourceResponse(stream.as_ref(), status, PCWSTR(reason.as_ptr()), PCWSTR(head.as_ptr()))?;
                args.SetResponse(&response)?;
                let collapsible = matches!(kind, shield::ResourceKind::Image | shield::ResourceKind::Subdocument);
                push(Event::Blocked(tab, collapsible.then_some(uri)));
                Ok(())
            })),
            &mut token,
        )?;
        let all = wide("*");
        match webview.cast::<ICoreWebView2_22>() {
            // Inclui requisições de iframes e workers.
            Ok(wv22) => wv22.AddWebResourceRequestedFilterWithRequestSourceKinds(
                PCWSTR(all.as_ptr()),
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
                COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
            )?,
            Err(_) => webview.AddWebResourceRequestedFilter(PCWSTR(all.as_ptr()), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?,
        }

        webview.add_PermissionRequested(
            &PermissionRequestedEventHandler::create(Box::new(move |_wv, args| {
                if let Some(args) = args {
                    let mut kind = COREWEBVIEW2_PERMISSION_KIND::default();
                    args.PermissionKind(&mut kind)?;
                    if PAGE_PREFS.with(|p| p.borrow().deny.contains(&kind.0)) {
                        args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;
                        // Vale só agora: se o usuário mudar de ideia, o site volta a poder perguntar.
                        if let Ok(a3) = args.cast::<ICoreWebView2PermissionRequestedEventArgs3>() {
                            a3.SetSavesInProfile(false)?;
                        }
                        return Ok(());
                    }
                    // O motor não mostraria nada: o segundo arquivo simplesmente não viria.
                    if kind == COREWEBVIEW2_PERMISSION_KIND_MULTIPLE_AUTOMATIC_DOWNLOADS {
                        let deferral = args.GetDeferral()?;
                        push(Event::ManyDownloads { tab, args, deferral });
                        return Ok(());
                    }
                    if kind == COREWEBVIEW2_PERMISSION_KIND_CAMERA || kind == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE {
                        push(Event::MediaPermission(tab));
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;

        // Apresentar a tela não passa pelo pedido de permissão acima.
        if let Ok(wv27) = webview.cast::<ICoreWebView2_27>() {
            wv27.add_ScreenCaptureStarting(
                &ScreenCaptureStartingEventHandler::create(Box::new(move |_wv, _args| {
                    push(Event::MediaPermission(tab));
                    Ok(())
                })),
                &mut token,
            )?;
        }

        if let Ok(wv4) = webview.cast::<ICoreWebView2_4>() {
            wv4.add_DownloadStarting(
                &DownloadStartingEventHandler::create(Box::new(move |_wv, args| {
                    let Some(args) = args else { return Ok(()) };
                    // Sem a janelinha do motor: a lista de downloads é a do Pluma.
                    args.SetHandled(true)?;
                    let deferral = args.GetDeferral()?;
                    push(Event::DownloadStarting { tab, args, deferral });
                    Ok(())
                })),
                &mut token,
            )?;
        }

        controller.add_ZoomFactorChanged(
            &ZoomFactorChangedEventHandler::create(Box::new(move |c, _| {
                if let Some(c) = c {
                    let mut z = 1.0;
                    c.ZoomFactor(&mut z)?;
                    push(Event::Zoom(tab, z));
                }
                Ok(())
            })),
            &mut token,
        )?;

        watch_failures(&webview, tab)?;

        webview.add_ContainsFullScreenElementChanged(
            &ContainsFullScreenElementChangedEventHandler::create(Box::new(move |wv, _| {
                if let Some(wv) = wv {
                    let mut fs = BOOL::default();
                    wv.ContainsFullScreenElement(&mut fs)?;
                    push(Event::FullScreen(tab, fs.as_bool()));
                }
                Ok(())
            })),
            &mut token,
        )?;

        // O registro do script é assíncrono: a primeira navegação só pode começar depois dele,
        // senão a primeira página carrega sem o script (sem proteção de dados digitados).
        let script = wide(INJECT_JS);
        webview.AddScriptToExecuteOnDocumentCreated(
            PCWSTR(script.as_ptr()),
            &AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |_, _| {
                push(Event::TabReady(tab));
                Ok(())
            })),
        )?;

        Ok(webview)
    }
}

fn header(headers: &ICoreWebView2HttpRequestHeaders, name: PCWSTR) -> Option<String> {
    let mut p = PWSTR::null();
    unsafe { headers.GetHeader(name, &mut p) }.ok()?;
    Some(take(p)).filter(|v| !v.is_empty())
}

// =====================================================================
// Bloqueador: scripts por documento e pop-ups
// =====================================================================

/// Scripts registrados para o documento atual de uma aba.
#[derive(Default)]
pub struct PageScripts {
    /// Muda a cada navegação: registros que terminam atrasados são desfeitos.
    generation: u64,
    ids: Vec<String>,
    /// Hosts de iframes que já têm script nesta página.
    frames: std::collections::HashSet<String>,
    /// Script registrado para o documento principal.
    current: String,
    /// Primeira navegação da aba: endereço já preparado por `prepare_first`.
    prepared: Option<String>,
}

/// Monta o script do bloqueador para um documento. Ele só age se o host for o esperado:
/// o registro vale para todos os quadros da aba.
fn page_script(rules: &shield::PageRules, document_url: &str, popup_guard: bool) -> Option<String> {
    if rules.is_empty() && !popup_guard {
        return None;
    }
    let host = serde_json::to_string(&shield::host_of(document_url).unwrap_or("").to_ascii_lowercase()).ok()?;
    let cfg = serde_json::json!({ "hide": rules.hide, "procedural": rules.procedural });
    // No documento principal, confere o host (um registro antigo pode demorar a sair).
    let guard = if popup_guard { format!("if(window!==top||location.hostname==={host}){{{POPUP_GUARD_JS}\n}}") } else { String::new() };
    // `self.origin` (e não location): iframes about:blank herdam a origem de quem os criou.
    Some(format!(
        "{guard}\n;(()=>{{let h='';try{{h=new URL(self.origin).hostname}}catch(_){{}}if(h!=={host})return;\n\
         try{{({PAGE_JS}\n)({cfg})}}catch(_){{}}\n{}\n}})();",
        rules.script
    ))
}

fn add_page_script(webview: &ICoreWebView2, tab: TabId, generation: u64, script: &str, done: impl FnOnce() + 'static) {
    let w = wide(script);
    let wv = webview.clone();
    let handler = AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |error, id| {
        if error.is_err() {
            done();
            return Ok(());
        }
        let late = PAGE_SCRIPTS.with(|m| match m.borrow_mut().get_mut(&tab) {
            Some(p) if p.generation == generation => {
                p.ids.push(id.clone());
                false
            }
            _ => true,
        });
        if late {
            let w = wide(&id);
            unsafe {
                let _ = wv.RemoveScriptToExecuteOnDocumentCreated(PCWSTR(w.as_ptr()));
            }
        }
        done();
        Ok(())
    }));
    unsafe {
        let _ = webview.AddScriptToExecuteOnDocumentCreated(PCWSTR(w.as_ptr()), &handler);
    }
}

/// Antes da primeira navegação de uma aba: registra os scripts e só então avisa (`TabReady`).
///
/// Depois que a aba já mostrou algo, registrar em `NavigationStarting` basta: o motor aplica
/// antes de criar o documento. Numa aba recém-criada, não: ali é preciso esperar o registro.
pub fn prepare_first(webview: &ICoreWebView2, tab: TabId, url: &str) {
    let url = url.split('#').next().unwrap_or(url);
    prepare_page_then(webview, tab, url, move || push(Event::TabReady(tab)));
    PAGE_SCRIPTS.with(|m| m.borrow_mut().entry(tab).or_default().prepared = Some(url.to_string()));
}

/// Troca os scripts do bloqueador pelos do documento que vai começar.
fn prepare_page(webview: &ICoreWebView2, tab: TabId, url: &str) {
    let ready = PAGE_SCRIPTS.with(|m| m.borrow_mut().get_mut(&tab).and_then(|p| p.prepared.take()));
    if ready.as_deref() != Some(url) {
        prepare_page_then(webview, tab, url, || {});
    }
}

/// Recarrega a página com as regras de agora (bloqueio ligado/desligado no site).
pub fn reload_with_rules(webview: &ICoreWebView2, tab: TabId, url: &str) {
    let url = url.split('#').next().unwrap_or(url);
    let wv = webview.clone();
    prepare_page_then(webview, tab, url, move || unsafe {
        let _ = wv.Reload();
    });
    PAGE_SCRIPTS.with(|m| m.borrow_mut().entry(tab).or_default().prepared = Some(url.to_string()));
}

/// Atualiza as regras da página aberta, para valerem na próxima carga (sem recarregar).
pub fn refresh_rules(webview: &ICoreWebView2, tab: TabId, url: &str) {
    prepare_page_then(webview, tab, url.split('#').next().unwrap_or(url), || {});
}

/// Registra os scripts de `url` e chama `done` quando o motor confirmar.
fn prepare_page_then(webview: &ICoreWebView2, tab: TabId, url: &str, done: impl FnOnce() + 'static) {
    // Sem regras para injetar, um script vazio: a confirmação dele garante que os antigos já saíram.
    let script = SHIELD
        .with(|s| {
            let s = s.borrow();
            let sh = s.as_ref()?;
            if !url.starts_with("http") || !sh.is_active_for(url) {
                return None;
            }
            page_script(&sh.page(url, url, false), url, !sh.popups_allowed(url))
        })
        .unwrap_or_else(|| "0;".into());
    let (generation, old) = PAGE_SCRIPTS.with(|m| {
        let mut m = m.borrow_mut();
        let p = m.entry(tab).or_default();
        // Navegar dentro do mesmo site: nada mudou, o que está registrado continua valendo.
        if p.current == script && p.frames.len() < MAX_FRAME_HOSTS {
            return (None, Vec::new());
        }
        p.generation += 1;
        p.frames.clear();
        p.current.clone_from(&script);
        (Some(p.generation), std::mem::take(&mut p.ids))
    });
    let Some(generation) = generation else { return done() };
    for id in old {
        let w = wide(&id);
        unsafe {
            let _ = webview.RemoveScriptToExecuteOnDocumentCreated(PCWSTR(w.as_ptr()));
        }
    }
    add_page_script(webview, tab, generation, &script, done);
}

/// Quantos hosts de iframe recebem script próprio por página.
const MAX_FRAME_HOSTS: usize = 40;

/// Regras específicas do site de um iframe (players de vídeo incorporados, por exemplo).
fn prepare_frame(webview: &ICoreWebView2, tab: TabId, url: &str) {
    let Some(host) = shield::host_of(url).map(str::to_ascii_lowercase).filter(|_| url.starts_with("http")) else { return };
    let Some(page) = MAIN_NAV.with(|m| m.borrow().get(&tab).cloned()) else { return };
    if shield::host_of(&page).is_some_and(|h| h.eq_ignore_ascii_case(&host)) {
        return; // mesmo host da página: o script dela já vale aqui
    }
    let generation = PAGE_SCRIPTS.with(|m| {
        let mut m = m.borrow_mut();
        let p = m.get_mut(&tab)?;
        (p.frames.len() < MAX_FRAME_HOSTS && p.frames.insert(host)).then_some(p.generation)
    });
    let Some(generation) = generation else { return };
    let script = SHIELD.with(|s| s.borrow().as_ref().and_then(|sh| page_script(&sh.page(&page, url, true), url, false)));
    if let Some(js) = script {
        add_page_script(webview, tab, generation, &js, || {});
    }
}

/// Endereços da própria máquina ou da rede local: "somente HTTPS" não vale para eles.
fn is_local(host: &str) -> bool {
    let h = host.split(':').next().unwrap_or(host).to_ascii_lowercase();
    !h.contains('.') || [".localhost", ".local", ".test", ".home", ".lan", ".internal"].iter().any(|s| h.ends_with(s))
        || h.parse::<std::net::Ipv4Addr>().is_ok_and(|ip| ip.is_private() || ip.is_loopback() || ip.is_link_local())
}

/// "Somente HTTPS": esta navegação http deve virar https? Some(true) = já foi trocada agora há
/// pouco e o site devolveu para http.
fn needs_https(tab: TabId, url: &str) -> Option<bool> {
    if !url.starts_with("http://") || !PAGE_PREFS.with(|p| p.borrow().https_only) {
        return None;
    }
    let host = shield::host_of(url)?;
    // Liberado pelo usuário: vale para o site e os subdomínios dele.
    let allowed = HTTP_OK.with(|s| s.borrow().iter().any(|h| host == h || host.strip_suffix(h.as_str()).is_some_and(|rest| rest.ends_with('.'))));
    if is_local(host) || allowed {
        return None;
    }
    UPGRADED.with(|m| {
        let before = m.borrow_mut().insert(tab, (url.to_string(), std::time::Instant::now()));
        Some(before.is_some_and(|(u, t)| u == url && t.elapsed().as_secs() < 15))
    })
}

fn bypassed(url: &str) -> bool {
    shield::host_of(url).is_some_and(|h| BYPASS.with(|b| b.borrow().contains(h)))
}

/// A navegação principal deve ser barrada? Some(true) = janela de anúncio que se revelou
/// depois de abrir; Some(false) = página perigosa.
fn blocked_navigation(tab: TabId, url: &str) -> Option<bool> {
    if !url.starts_with("http") || bypassed(url) {
        return None;
    }
    let opener = POPUPS.with(|p| p.borrow().get(&tab).cloned());
    SHIELD.with(|s| {
        let s = s.borrow();
        let sh = s.as_ref()?;
        if opener.is_some_and(|o| !sh.popups_allowed(&o) && sh.blocks_popup(url, &o)) {
            return Some(true);
        }
        sh.blocks_document(url).then_some(false)
    })
}

/// A janela pedida pela página é anúncio?
fn is_ad_popup(tab: TabId, url: &str, by_user: bool) -> bool {
    let Some(opener) = MAIN_NAV.with(|m| m.borrow().get(&tab).cloned()) else { return false };
    if bypassed(url) {
        return false;
    }
    SHIELD.with(|s| {
        s.borrow().as_ref().is_some_and(|sh| sh.is_active_for(&opener) && !sh.popups_allowed(&opener) && (!by_user || sh.blocks_popup(url, &opener)))
    })
}

/// Endereço que a webview mostra de fato.
pub fn source(webview: &ICoreWebView2) -> String {
    let mut p = PWSTR::null();
    unsafe { webview.Source(&mut p) }.map(|_| take(p)).unwrap_or_default()
}

/// Captura a página (JPEG) para servir de fundo a menus e painéis; o resultado chega
/// como `Event::Backdrop` (vazio se falhar). Devolve false se nem foi possível pedir.
pub fn capture_backdrop(webview: &ICoreWebView2) -> bool {
    capture(webview, Event::Backdrop)
}

/// Captura a página para mostrar enquanto ela recarrega depois de dormir.
pub fn capture_snapshot(webview: &ICoreWebView2, tab: TabId) -> bool {
    capture(webview, move |data| Event::Snapshot(tab, data))
}

fn capture(webview: &ICoreWebView2, make: impl FnOnce(String) -> Event + 'static) -> bool {
    use windows::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal;
    use windows::Win32::System::Com::STREAM_SEEK_SET;
    let Ok(stream) = (unsafe { CreateStreamOnHGlobal(Default::default(), true) }) else { return false };
    let s2 = stream.clone();
    let handler = CapturePreviewCompletedHandler::create(Box::new(move |error| {
        let data = error
            .ok()
            .and_then(|_| unsafe { s2.Seek(0, STREAM_SEEK_SET, None) }.ok())
            .and_then(|_| read_stream(&s2, 16 * 1024 * 1024))
            .filter(|b| !b.is_empty())
            .map(|b| format!("data:image/jpeg;base64,{}", base64(&b)))
            .unwrap_or_default();
        push(make(data));
        Ok(())
    }));
    unsafe { webview.CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_JPEG, &stream, &handler) }.is_ok()
}

/// Lê um IStream inteiro (até `limit` bytes).
fn read_stream(stream: &windows::Win32::System::Com::IStream, limit: usize) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        let mut read = 0u32;
        let hr = unsafe { stream.Read(buf.as_mut_ptr() as *mut _, buf.len() as u32, Some(&mut read)) };
        if hr.is_err() {
            return None;
        }
        if read == 0 {
            return Some(out);
        }
        out.extend_from_slice(&buf[..read as usize]);
        if out.len() > limit {
            return None;
        }
    }
}

/// Base64 padrão (RFC 4648), para data URLs.
pub fn base64(data: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        out.push(A[(n >> 18) as usize & 63] as char);
        out.push(A[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { A[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { A[n as usize & 63] as char } else { '=' });
    }
    out
}

// =====================================================================
// Preferências do motor, dados e ferramentas da página
// =====================================================================

/// O que muda no motor conforme as Configurações.
pub struct EngineOptions<'a> {
    pub forms_fill: bool,
    pub smartscreen: bool,
    /// "auto", "light" ou "dark".
    pub theme: &'a str,
    /// "basic", "balanced" ou "strict".
    pub tracking: &'a str,
    pub download_dir: &'a str,
}

pub fn profile(webview: &ICoreWebView2) -> Option<ICoreWebView2Profile> {
    unsafe { webview.cast::<ICoreWebView2_13>().ok()?.Profile() }.ok()
}

pub fn apply_options(webview: &ICoreWebView2, o: &EngineOptions, page: bool) {
    unsafe {
        if let (true, Ok(s)) = (page, webview.Settings()) {
            if let Ok(s4) = s.cast::<ICoreWebView2Settings4>() {
                let _ = s4.SetIsGeneralAutofillEnabled(o.forms_fill);
            }
            if let Ok(s8) = s.cast::<ICoreWebView2Settings8>() {
                let _ = s8.SetIsReputationCheckingRequired(o.smartscreen);
            }
        }
        let Some(p) = profile(webview) else { return };
        let _ = p.SetPreferredColorScheme(match o.theme {
            "light" => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT,
            "dark" => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK,
            _ => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_AUTO,
        });
        if !o.download_dir.is_empty() {
            let w = wide(o.download_dir);
            let _ = p.SetDefaultDownloadFolderPath(PCWSTR(w.as_ptr()));
        }
        if let Ok(p3) = p.cast::<ICoreWebView2Profile3>() {
            let _ = p3.SetPreferredTrackingPreventionLevel(match o.tracking {
                "basic" => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BASIC,
                "strict" => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_STRICT,
                _ => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BALANCED,
            });
        }
    }
}

/// O que apagar em "Limpar dados".
#[derive(Clone, Copy, Default)]
pub struct ClearKinds {
    pub site_data: bool,
    pub cache: bool,
    pub forms: bool,
}

/// Apaga dados do motor; avisa com `Event::DataCleared`. `since` = segundos Unix (0 = tudo).
pub fn clear_data(webview: &ICoreWebView2, kinds: ClearKinds, since: f64, until: f64, exit: bool) -> bool {
    let mut k = 0;
    if kinds.site_data {
        k |= COREWEBVIEW2_BROWSING_DATA_KINDS_ALL_SITE.0;
        if !kinds.cache {
            k &= !(COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE.0);
        }
    }
    if kinds.cache {
        k |= COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE.0;
    }
    if kinds.forms {
        k |= COREWEBVIEW2_BROWSING_DATA_KINDS_GENERAL_AUTOFILL.0;
    }
    if k == 0 {
        return false;
    }
    let Some(p) = profile(webview).and_then(|p| p.cast::<ICoreWebView2Profile2>().ok()) else { return false };
    let done = ClearBrowsingDataCompletedHandler::create(Box::new(move |_| {
        push(Event::DataCleared { exit });
        Ok(())
    }));
    let k = COREWEBVIEW2_BROWSING_DATA_KINDS(k);
    unsafe {
        if since > 0.0 { p.ClearBrowsingDataInTimeRange(k, since, until, &done) } else { p.ClearBrowsingData(k, &done) }.is_ok()
    }
}

/// Permissões que o usuário já deu ou negou a sites; chega como `Event::Permissions`.
pub fn list_permissions(webview: &ICoreWebView2) {
    let Some(p) = profile(webview).and_then(|p| p.cast::<ICoreWebView2Profile4>().ok()) else { return };
    let done = GetNonDefaultPermissionSettingsCompletedHandler::create(Box::new(move |error, list| {
        let mut out = Vec::new();
        if let (Ok(()), Some(list)) = (error, list) {
            unsafe {
                let mut n = 0;
                list.Count(&mut n)?;
                for i in 0..n {
                    let s = list.GetValueAtIndex(i)?;
                    let (mut origin, mut kind, mut state) = (PWSTR::null(), COREWEBVIEW2_PERMISSION_KIND::default(), COREWEBVIEW2_PERMISSION_STATE::default());
                    s.PermissionOrigin(&mut origin)?;
                    s.PermissionKind(&mut kind)?;
                    s.PermissionState(&mut state)?;
                    out.push((take(origin), kind.0, state == COREWEBVIEW2_PERMISSION_STATE_ALLOW));
                }
            }
        }
        push(Event::Permissions(out));
        Ok(())
    }));
    unsafe {
        let _ = p.GetNonDefaultPermissionSettings(&done);
    }
}

/// Muda a permissão de um site (None = volta a perguntar) e reenvia a lista.
pub fn set_permission(webview: &ICoreWebView2, origin: &str, kind: i32, allow: Option<bool>) {
    let Some(p) = profile(webview).and_then(|p| p.cast::<ICoreWebView2Profile4>().ok()) else { return };
    let state = match allow {
        None => COREWEBVIEW2_PERMISSION_STATE_DEFAULT,
        Some(true) => COREWEBVIEW2_PERMISSION_STATE_ALLOW,
        Some(false) => COREWEBVIEW2_PERMISSION_STATE_DENY,
    };
    let (w, wv) = (wide(origin), webview.clone());
    let done = SetPermissionStateCompletedHandler::create(Box::new(move |_| {
        list_permissions(&wv);
        Ok(())
    }));
    unsafe {
        let _ = p.SetPermissionState(COREWEBVIEW2_PERMISSION_KIND(kind), PCWSTR(w.as_ptr()), state, &done);
    }
}

/// Percorre os cookies do perfil. `remove` = domínio cujos cookies devem sair.
/// No fim, a lista de sites que sobraram chega como `Event::SiteData`.
pub fn site_data(webview: &ICoreWebView2, remove: Option<String>) {
    let Ok(m) = webview.cast::<ICoreWebView2_2>().and_then(|w| unsafe { w.CookieManager() }) else { return };
    let m2 = m.clone();
    let done = GetCookiesCompletedHandler::create(Box::new(move |error, list| {
        let mut sites: std::collections::BTreeMap<String, usize> = Default::default();
        if let (Ok(()), Some(list)) = (error, list) {
            unsafe {
                let mut n = 0;
                list.Count(&mut n)?;
                for i in 0..n {
                    let c = list.GetValueAtIndex(i)?;
                    let mut p = PWSTR::null();
                    c.Domain(&mut p)?;
                    let domain = take(p).trim_start_matches('.').trim_start_matches("www.").to_string();
                    if remove.as_ref() == Some(&domain) {
                        m2.DeleteCookie(&c)?;
                    } else {
                        *sites.entry(domain).or_default() += 1;
                    }
                }
            }
        }
        push(Event::SiteData(sites.into_iter().collect()));
        Ok(())
    }));
    unsafe {
        let _ = m.GetCookies(PCWSTR::null(), &done);
    }
}

/// Janela de impressão do motor (com prévia).
pub fn print(webview: &ICoreWebView2) -> bool {
    webview.cast::<ICoreWebView2_16>().is_ok_and(|w| unsafe { w.ShowPrintUI(COREWEBVIEW2_PRINT_DIALOG_KIND_BROWSER) }.is_ok())
}

/// "Salvar página como…".
pub fn save_page(webview: &ICoreWebView2) -> bool {
    let done = ShowSaveAsUICompletedHandler::create(Box::new(|_, _| Ok(())));
    webview.cast::<ICoreWebView2_25>().is_ok_and(|w| unsafe { w.ShowSaveAsUI(&done) }.is_ok())
}

/// Recarrega sem usar o cache (Ctrl+F5).
pub fn hard_reload(webview: &ICoreWebView2) {
    let done = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(())));
    unsafe {
        let _ = webview.CallDevToolsProtocolMethod(w!("Page.reload"), w!("{\"ignoreCache\":true}"), &done);
    }
}

/// Tecla de atalho enviada à página em foco (a barra de "procurar" do motor abre com Ctrl+F).
pub fn press_ctrl(letter: char) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VIRTUAL_KEY};
    let key = |vk: u16, up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(vk), dwFlags: if up { KEYEVENTF_KEYUP } else { Default::default() }, ..Default::default() } },
    };
    let (c, l) = (VK_CONTROL.0, letter as u16);
    // Solta a letra antes: o usuário pode ainda estar com o dedo nela (veio de um atalho).
    unsafe {
        SendInput(&[key(l, true), key(c, false), key(l, false), key(l, true), key(c, true)], std::mem::size_of::<INPUT>() as i32);
    }
}

/// Estado de um download, lido do motor: (recebido, total, estado, motivo da interrupção, dá para retomar).
pub fn download_status(op: &ICoreWebView2DownloadOperation) -> (i64, i64, COREWEBVIEW2_DOWNLOAD_STATE, COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON, bool) {
    let (mut got, mut total, mut state, mut why, mut can) = (0, 0, COREWEBVIEW2_DOWNLOAD_STATE::default(), COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON::default(), BOOL::default());
    unsafe {
        let _ = op.BytesReceived(&mut got);
        let _ = op.TotalBytesToReceive(&mut total);
        let _ = op.State(&mut state);
        let _ = op.InterruptReason(&mut why);
        let _ = op.CanResume(&mut can);
    }
    (got, total, state, why, can.as_bool())
}

/// Progresso na barra de tarefas: `None` = nada; `Some(None)` = sem total conhecido;
/// `Some(Some((feito, total, pausado)))`.
pub fn taskbar_progress(hwnd: HWND, p: Option<Option<(u64, u64, bool)>>) {
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
    use windows::Win32::UI::Shell::{ITaskbarList3, TaskbarList, TBPF_INDETERMINATE, TBPF_NOPROGRESS, TBPF_NORMAL, TBPF_PAUSED};
    thread_local!(static BAR: std::cell::OnceCell<Option<ITaskbarList3>> = const { std::cell::OnceCell::new() });
    BAR.with(|b| {
        let Some(bar) = b.get_or_init(|| unsafe { CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER).ok() }) else { return };
        unsafe {
            match p {
                None => {
                    let _ = bar.SetProgressState(hwnd, TBPF_NOPROGRESS);
                }
                Some(None) => {
                    let _ = bar.SetProgressState(hwnd, TBPF_INDETERMINATE);
                }
                Some(Some((done, total, paused))) => {
                    let _ = bar.SetProgressState(hwnd, if paused { TBPF_PAUSED } else { TBPF_NORMAL });
                    let _ = bar.SetProgressValue(hwnd, done, total.max(1));
                }
            }
        }
    });
}

/// Avisa (`Event::DownloadChanged`) quando o download andar ou mudar de estado.
pub fn watch_download(op: &ICoreWebView2DownloadOperation, id: u64) {
    let mut t = 0;
    unsafe {
        let _ = op.add_StateChanged(&StateChangedEventHandler::create(Box::new(move |_, _| { push(Event::DownloadChanged(id)); Ok(()) })), &mut t);
        let _ = op.add_BytesReceivedChanged(&BytesReceivedChangedEventHandler::create(Box::new(move |_, _| { push(Event::DownloadChanged(id)); Ok(()) })), &mut t);
    }
}

/// Executa JS numa webview, ignorando o resultado.
pub fn exec(webview: &ICoreWebView2, js: &str) {
    let w = wide(js);
    unsafe {
        let _ = webview.ExecuteScript(
            PCWSTR(w.as_ptr()),
            &ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(()))),
        );
    }
}

/// Congela (suspende) a webview; o resultado chega como evento.
pub fn try_suspend(webview: &ICoreWebView2, tab: TabId) -> bool {
    let Ok(wv3) = webview.cast::<ICoreWebView2_3>() else { return false };
    let handler = TrySuspendCompletedHandler::create(Box::new(move |error, ok| {
        push(Event::Suspended(tab, error.is_ok() && ok));
        Ok(())
    }));
    unsafe { wv3.TrySuspend(&handler) }.is_ok()
}

/// Pede ao motor para reduzir a memória de uma aba em segundo plano (ou voltar ao normal).
/// Silencia (ou religa) todo o som da página.
pub fn set_muted(webview: &ICoreWebView2, on: bool) {
    if let Ok(wv8) = webview.cast::<ICoreWebView2_8>() {
        unsafe {
            let _ = wv8.SetIsMuted(on);
        }
    }
}

pub fn set_low_memory(webview: &ICoreWebView2, low: bool) {
    if let Ok(wv19) = webview.cast::<ICoreWebView2_19>() {
        let level = if low { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL };
        unsafe {
            let _ = wv19.SetMemoryUsageTargetLevel(level);
        }
    }
}

pub fn navigate(webview: &ICoreWebView2, url: &str) {
    let w = wide(url);
    unsafe {
        let _ = webview.Navigate(PCWSTR(w.as_ptr()));
    }
}

pub fn post_json(webview: &ICoreWebView2, json: &str) {
    let w = wide(json);
    unsafe {
        let _ = webview.PostWebMessageAsJson(PCWSTR(w.as_ptr()));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_matches_rfc4648_vectors() {
        use super::base64;
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64(&[0xff, 0xfe, 0x00]), "//4A");
    }
}
// =====================================================================
// Extensões (perfil padrão)
// =====================================================================

/// Extensão instalada, como a interface a mostra.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ExtInfo {
    pub id: String,
    pub name: String,
    pub enabled: bool,
}

/// Perfil (com suporte a extensões) da webview.
pub fn extension_profile(webview: &ICoreWebView2) -> Option<ICoreWebView2Profile7> {
    let wv13 = webview.cast::<ICoreWebView2_13>().ok()?;
    let profile = unsafe { wv13.Profile() }.ok()?;
    profile.cast::<ICoreWebView2Profile7>().ok()
}

/// Lista as extensões; o resultado chega como `Event::Extensions`.
pub fn list_extensions(profile: &ICoreWebView2Profile7) {
    with_extensions(profile, |items, _| push(Event::Extensions(items)));
}

/// Busca a lista e chama `f` com (informações, objetos).
fn with_extensions(profile: &ICoreWebView2Profile7, f: impl FnOnce(Vec<ExtInfo>, Vec<ICoreWebView2BrowserExtension>) + 'static) {
    let handler = ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |error, list| {
        let mut infos = Vec::new();
        let mut objs = Vec::new();
        if let (Ok(()), Some(list)) = (error, list) {
            unsafe {
                let mut n = 0u32;
                list.Count(&mut n)?;
                for i in 0..n {
                    let ext = list.GetValueAtIndex(i)?;
                    let (mut id, mut name, mut enabled) = (PWSTR::null(), PWSTR::null(), BOOL::default());
                    ext.Id(&mut id)?;
                    ext.Name(&mut name)?;
                    ext.IsEnabled(&mut enabled)?;
                    infos.push(ExtInfo { id: take(id), name: take(name), enabled: enabled.as_bool() });
                    objs.push(ext);
                }
            }
        }
        f(infos, objs);
        Ok(())
    }));
    unsafe {
        let _ = profile.GetBrowserExtensions(&handler);
    }
}

/// Carrega uma extensão descompactada; o resultado chega como `Event::ExtensionAdded`.
pub fn add_extension(profile: &ICoreWebView2Profile7, folder: &str) {
    let w = wide(folder);
    let folder_owned = folder.to_string();
    let handler = ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |error, ext| {
        let result = match (error, ext) {
            (Ok(()), Some(ext)) => unsafe {
                let mut id = PWSTR::null();
                ext.Id(&mut id).map(|_| take(id)).map_err(|e| e.message().to_string())
            },
            (Err(e), _) => Err(e.message().to_string()),
            _ => Err("sem resposta do motor".into()),
        };
        push(Event::ExtensionAdded { folder: folder_owned, result });
        Ok(())
    }));
    unsafe {
        if let Err(e) = profile.AddBrowserExtension(PCWSTR(w.as_ptr()), &handler) {
            push(Event::ExtensionAdded { folder: folder.to_string(), result: Err(e.message().to_string()) });
        }
    }
}

/// Liga/desliga ou remove uma extensão; depois a lista é reenviada.
pub fn change_extension(profile: &ICoreWebView2Profile7, id: String, enable: Option<bool>) {
    let p2 = profile.clone();
    with_extensions(profile, move |infos, objs| {
        let Some(i) = infos.iter().position(|e| e.id == id) else {
            list_extensions(&p2);
            return;
        };
        let p3 = p2.clone();
        unsafe {
            match enable {
                Some(on) => {
                    let _ = objs[i].Enable(on, &BrowserExtensionEnableCompletedHandler::create(Box::new(move |_| {
                        list_extensions(&p3);
                        Ok(())
                    })));
                }
                None => {
                    let _ = objs[i].Remove(&BrowserExtensionRemoveCompletedHandler::create(Box::new(move |_| {
                        list_extensions(&p3);
                        Ok(())
                    })));
                }
            }
        }
    });
}

/// Diálogo do Windows para escolher uma pasta (a da extensão descompactada).
pub fn pick_folder(owner: HWND, title: &str) -> Option<String> {
    use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_INPROC_SERVER};
    use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, SIGDN_FILESYSPATH};
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let opts = dialog.GetOptions().ok()?;
        dialog.SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM).ok()?;
        let t = wide(title);
        let _ = dialog.SetTitle(PCWSTR(t.as_ptr()));
        dialog.Show(Some(owner)).ok()?;
        let item = dialog.GetResult().ok()?;
        let p = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s
    }
}

/// Diálogo do Windows para escolher um arquivo. `spec`: "*.html;*.htm".
pub fn pick_file(owner: HWND, title: &str, kind: &str, spec: &str) -> Option<String> {
    use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_INPROC_SERVER};
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH};
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let (t, k, s) = (wide(title), wide(kind), wide(spec));
        let _ = dialog.SetTitle(PCWSTR(t.as_ptr()));
        let _ = dialog.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: PCWSTR(k.as_ptr()), pszSpec: PCWSTR(s.as_ptr()) }]);
        dialog.Show(Some(owner)).ok()?;
        let p = dialog.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s
    }
}

/// Diálogo do Windows para escolher onde salvar.
pub fn pick_save(owner: HWND, name: &str, folder: &str) -> Option<String> {
    use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_INPROC_SERVER};
    use windows::Win32::UI::Shell::{FileSaveDialog, IFileSaveDialog, IShellItem, SHCreateItemFromParsingName, SIGDN_FILESYSPATH};
    unsafe {
        let dialog: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let (n, f) = (wide(name), wide(folder));
        let _ = dialog.SetFileName(PCWSTR(n.as_ptr()));
        if let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(f.as_ptr()), None) {
            let _ = dialog.SetFolder(&item);
        }
        dialog.Show(Some(owner)).ok()?;
        let p = dialog.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s
    }
}
