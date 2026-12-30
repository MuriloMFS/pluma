//! Pluma — protótipo de browser leve (Windows, WebView2).
//!
//! Este protótipo valida a UX e o núcleo (tab-policy,
//! memory-probe, shield) antes do fork do Chromium.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod bookmarks;
#[cfg(windows)]
mod disk;
mod downloads;
mod history;
mod merge;
mod model;
mod omnibox;
mod passwords;
mod search;
mod site_icons;
mod shortcuts;
mod storage;

#[cfg(windows)]
mod auth;
#[cfg(windows)]
mod browser;
#[cfg(windows)]
mod default_browser;
#[cfg(windows)]
mod tab_preview;
#[cfg(windows)]
mod events;
#[cfg(windows)]
mod views;
#[cfg(windows)]
mod watchdog;

/// Papel desta janela (cada janela é um processo; o motor é compartilhado).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowMode {
    /// A que guarda a sessão e recebe os links de outros programas.
    Main,
    /// "Nova janela".
    Extra,
    /// "Nova janela privativa": nada é gravado.
    Private,
}

#[cfg(not(windows))]
fn main() {
    eprintln!("O protótipo do Pluma roda apenas no Windows (WebView2).");
}

#[cfg(windows)]
fn main() {
    if let Err(e) = win::run() {
        let msg = format!(
            "O Pluma não conseguiu iniciar.\n\n{e}\n\nVerifique se o WebView2 Runtime está instalado \
             (https://go.microsoft.com/fwlink/p/?LinkId=2124703)."
        );
        win::error_box(&msg);
    }
}

#[cfg(windows)]
pub mod win {
    use std::cell::RefCell;

    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
    use windows::Win32::Graphics::Gdi::{CreateSolidBrush, UpdateWindow, HBRUSH};
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
    use windows::Win32::System::DataExchange::COPYDATASTRUCT;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
    use windows::Win32::UI::WindowsAndMessaging::*;

    use crate::browser::Browser;
    use crate::events::{self, Event};
    use crate::{storage, WindowMode};

    /// Motor de bloqueio pronto (ver `storage::shield_worker`).
    pub const WM_SHIELD_READY: u32 = WM_APP + 1;
    /// Ícones baixados em segundo plano prontos (ver `site_icons`).
    pub const WM_ICONS_READY: u32 = WM_APP + 2;
    /// Resposta do Windows à confirmação de identidade (ver `auth`).
    pub const WM_AUTH_DONE: u32 = WM_APP + 3;
    /// Novidades da thread do disco (ver `disk`).
    pub const WM_DISK: u32 = WM_APP + 4;
    /// Medição de memória pronta.
    pub const WM_MEMORY: u32 = WM_APP + 5;
    /// Assinatura das mensagens entre execuções do Pluma ("PLUM").
    const COPY_URLS: usize = 0x504C_554D;
    const TIMER_TICK: usize = 1;
    const TICK_MS: u32 = 5_000;
    const TIMER_FLUSH: usize = 2;

    /// Pede um novo `flush` daqui a pouco.
    pub fn flush_later(hwnd: HWND) {
        unsafe {
            SetTimer(Some(hwnd), TIMER_FLUSH, 60, None);
        }
    }

    thread_local! {
        static APP: RefCell<Option<Browser>> = const { RefCell::new(None) };
    }

    pub fn error_box(text: &str) {
        let t = events::wide(text);
        unsafe {
            MessageBoxW(None, PCWSTR(t.as_ptr()), w!("Pluma"), MB_ICONERROR | MB_OK);
        }
    }

    /// Processa a fila de eventos, se o browser não estiver ocupado (evita reentrância).
    fn pump() {
        APP.with(|app| {
            let Ok(mut guard) = app.try_borrow_mut() else { return };
            let Some(browser) = guard.as_mut() else { return };
            while let Some(e) = events::pop() {
                let _w = crate::watchdog::enter(e.label());
                browser.handle(e);
            }
            let _w = crate::watchdog::enter("flush");
            browser.flush();
        });
    }

    /// Moldura clara ou escura (borda e botões do sistema).
    pub fn set_dark_frame(hwnd: HWND, dark: bool) {
        let on = dark as i32;
        unsafe {
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &on as *const i32 as *const _, 4);
        }
    }

    pub fn system_uses_dark_theme() -> bool {
        let mut value: u32 = 1;
        let mut size = std::mem::size_of::<u32>() as u32;
        let ok = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
                w!("AppsUseLightTheme"),
                RRF_RT_REG_DWORD,
                None,
                Some(&mut value as *mut u32 as *mut _),
                Some(&mut size),
            )
        };
        ok.is_ok() && value == 0
    }

    fn is_custom_frame(hwnd: HWND) -> bool {
        // Em tela cheia de vídeo a janela fica sem moldura (WS_CAPTION removido): não mexer.
        (unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32 & WS_CAPTION.0) != 0
    }

    extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        crate::watchdog::LAST_MSG.store(msg, std::sync::atomic::Ordering::Relaxed);
        match msg {
            // Abas na barra de título (padrão Chrome/Edge/Firefox): a área do cliente sobe até o
            // topo da janela; as bordas laterais/inferior de redimensionar continuam do sistema.
            WM_NCCALCSIZE if wparam.0 != 0 && is_custom_frame(hwnd) => unsafe {
                let params = &mut *(lparam.0 as *mut NCCALCSIZE_PARAMS);
                let original_top = params.rgrc[0].top;
                let r = DefWindowProcW(hwnd, msg, wparam, lparam);
                if r.0 != 0 {
                    return r;
                }
                params.rgrc[0].top = original_top;
                if IsZoomed(hwnd).as_bool() {
                    // Maximizada, a janela passa da tela pela espessura da borda.
                    let dpi = windows::Win32::UI::HiDpi::GetDpiForWindow(hwnd);
                    params.rgrc[0].top += windows::Win32::UI::HiDpi::GetSystemMetricsForDpi(SM_CYFRAME, dpi)
                        + windows::Win32::UI::HiDpi::GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
                }
                LRESULT(0)
            },
            // Faixa fina no topo (fora da interface) redimensiona pela borda de cima.
            WM_NCHITTEST if is_custom_frame(hwnd) => unsafe {
                let hit = DefWindowProcW(hwnd, msg, wparam, lparam);
                if hit.0 as u32 != HTCLIENT || IsZoomed(hwnd).as_bool() {
                    return hit;
                }
                let y = (lparam.0 >> 16) as i16 as i32;
                let x = (lparam.0 & 0xffff) as i16 as i32;
                let mut wr = RECT::default();
                let _ = GetWindowRect(hwnd, &mut wr);
                let dpi = windows::Win32::UI::HiDpi::GetDpiForWindow(hwnd) as i32;
                let border = (crate::browser::TOP_RESIZE_DIP * dpi + 95) / 96;
                if y < wr.top + border {
                    let corner = border * 4;
                    return LRESULT(if x < wr.left + corner {
                        HTTOPLEFT
                    } else if x >= wr.right - corner {
                        HTTOPRIGHT
                    } else {
                        HTTOP
                    } as isize);
                }
                hit
            },
            WM_SIZE | WM_DPICHANGED => {
                if msg == WM_DPICHANGED {
                    // Aplica o retângulo sugerido pelo sistema para o novo monitor.
                    let r = unsafe { &*(lparam.0 as *const RECT) };
                    unsafe {
                        let _ = SetWindowPos(hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
                    }
                }
                events::push(Event::Resize);
                pump();
                LRESULT(0)
            }
            // O Windows entrega o teclado à moldura; quem o usa é a interface ou a página.
            WM_SETFOCUS => {
                events::push(Event::WindowFocused);
                pump();
                LRESULT(0)
            }
            WM_ACTIVATE | WM_MOVE => {
                if msg == WM_MOVE || wparam.0 as u32 & 0xffff == WA_INACTIVE {
                    events::push(Event::HidePreview);
                    pump();
                } else {
                    events::push(Event::Activated);
                    pump();
                }
                unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
            }
            // Só acorda o laço: `flush` envia o estado que ficou para depois.
            WM_TIMER if wparam.0 == TIMER_FLUSH => {
                unsafe {
                    let _ = KillTimer(Some(hwnd), TIMER_FLUSH);
                }
                pump();
                LRESULT(0)
            }
            WM_TIMER if wparam.0 == crate::browser::TIMER_ENGINE => {
                unsafe {
                    let _ = KillTimer(Some(hwnd), crate::browser::TIMER_ENGINE);
                }
                events::push(Event::EngineTimer);
                pump();
                LRESULT(0)
            }
            WM_TIMER => {
                events::push(Event::Tick);
                pump();
                LRESULT(0)
            }
            WM_SHIELD_READY => {
                events::push(Event::ShieldReady);
                pump();
                LRESULT(0)
            }
            WM_DISK => {
                events::push(Event::Disk);
                pump();
                LRESULT(0)
            }
            WM_MEMORY => {
                events::push(Event::Memory);
                pump();
                LRESULT(0)
            }
            WM_ICONS_READY => {
                events::push(Event::IconsReady);
                pump();
                LRESULT(0)
            }
            WM_AUTH_DONE => {
                events::push(Event::AuthDone(wparam.0 == 1));
                pump();
                LRESULT(0)
            }
            WM_COPYDATA => {
                let d = unsafe { &*(lparam.0 as *const COPYDATASTRUCT) };
                if d.dwData != COPY_URLS || d.lpData.is_null() || d.cbData > 64 * 1024 {
                    return LRESULT(0);
                }
                let text = unsafe { std::slice::from_raw_parts(d.lpData as *const u16, d.cbData as usize / 2) };
                let text = String::from_utf16_lossy(text);
                let urls = text.trim_end_matches('\0').lines().filter(|l| !l.is_empty()).map(str::to_string).collect();
                events::push(Event::OpenExternal(urls));
                // Não processa aqui dentro: quem mandou está esperando a resposta.
                unsafe {
                    let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
                }
                LRESULT(1)
            }
            WM_GETMINMAXINFO => {
                let info = unsafe { &mut *(lparam.0 as *mut MINMAXINFO) };
                info.ptMinTrackSize.x = 480;
                info.ptMinTrackSize.y = 360;
                LRESULT(0)
            }
            WM_CLOSE => {
                events::push(Event::Close);
                pump();
                LRESULT(0)
            }
            WM_DESTROY => {
                unsafe { PostQuitMessage(0) };
                LRESULT(0)
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
    }

    /// Identifica a pasta de dados: cada pasta tem uma única janela do Pluma.
    fn instance_tag(dir: &std::path::Path) -> usize {
        let full = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf()).to_string_lossy().to_lowercase();
        // FNV-1a; nunca zero (zero = propriedade ausente).
        (full.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) as usize) | 1
    }

    /// Há outra janela do Pluma com a mesma pasta de dados? Entrega os endereços a ela.
    fn hand_over(tag: usize, urls: &[String]) -> bool {
        unsafe {
            let mut after = None;
            while let Ok(h) = FindWindowExW(None, after, w!("PlumaWindow"), None) {
                if GetPropW(h, w!("PlumaInstance")).0 as usize == tag {
                    let mut pid = 0;
                    GetWindowThreadProcessId(h, Some(&mut pid));
                    let _ = AllowSetForegroundWindow(pid);
                    let text = events::wide(&urls.join("\n"));
                    let data = COPYDATASTRUCT { dwData: COPY_URLS, cbData: (text.len() * 2) as u32, lpData: text.as_ptr() as *mut _ };
                    SendMessageW(h, WM_COPYDATA, None, Some(LPARAM(&data as *const _ as isize)));
                    return true;
                }
                after = Some(h);
            }
        }
        false
    }

    pub fn run() -> windows::core::Result<()> {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }

        let data_dir = storage::data_dir();
        std::fs::create_dir_all(&data_dir).ok();
        crate::watchdog::start(&data_dir);

        // Link aberto por outro programa com o Pluma já aberto: entrega para a janela existente
        // (dois processos na mesma pasta de dados brigariam pela sessão).
        let open_urls: Vec<String> = std::env::args().skip(1).filter(|a| !a.starts_with('-')).collect();
        let flag = |name: &str| std::env::args().skip(1).find_map(|a| a.strip_prefix(name).map(str::to_string));
        let mode = if flag("--private-window").is_some() {
            WindowMode::Private
        } else if flag("--new-window").is_some() {
            WindowMode::Extra
        } else {
            WindowMode::Main
        };
        let tag = instance_tag(&data_dir);
        // A janela principal anterior já sumiu, mas pode estar terminando de gravar: espera por ela,
        // senão as abas e mudanças de agora há pouco não apareceriam.
        let main_lock = crate::disk::Lock::named(&data_dir, "principal");
        let mut _held = None;
        if mode == WindowMode::Main {
            let limit = std::time::Instant::now() + std::time::Duration::from_secs(30);
            loop {
                if hand_over(tag, &open_urls) {
                    return Ok(());
                }
                let held = main_lock.hold_for(std::time::Duration::from_millis(150));
                if held.ok() || std::time::Instant::now() > limit {
                    _held = Some(held);
                    break;
                }
            }
        }

        // Perfil do dispositivo decide quão agressiva é a economia de memória.
        let total_ram = memory_probe::system_memory().map_or(8 << 30, |s| s.total_bytes);
        // PLUMA_POLICY_SPEED=60 → tempos 60x menores (QA: ciclo completo em segundos).
        let speed = std::env::var("PLUMA_POLICY_SPEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
        let policy = tab_policy::PolicyConfig::for_total_ram(total_ram).accelerated(speed);
        // Limita processos de renderização em máquinas fracas (abas do mesmo site
        // compartilham processo; isolamento entre sites continua).
        let renderer_limit = match policy.profile {
            tab_policy::DeviceProfile::Low => Some(4),
            tab_policy::DeviceProfile::Medium => Some(6),
            tab_policy::DeviceProfile::High => Some(10),
            tab_policy::DeviceProfile::Ultra => None,
        };
        let mut browser_args = renderer_limit.map(|n| format!("--renderer-process-limit={n}")).unwrap_or_default();
        // Escondida há 5 min, a página teria os relógios limitados a um disparo por minuto, e sessões
        // com sinal periódico cairiam. As abas paradas o Pluma já congela; sobram só as protegidas.
        browser_args = format!("{browser_args} --disable-features=IntensiveWakeUpThrottling").trim().to_string();
        // Diagnóstico/testes automatizados (ex.: --remote-debugging-port=9222).
        if let Ok(extra) = std::env::var("PLUMA_BROWSER_ARGS") {
            browser_args = format!("{browser_args} {extra}").trim().to_string();
        }

        let prefs: serde_json::Value = storage::load_json(&data_dir, "settings.json").unwrap_or_default();
        if prefs.pointer("/prefs/reduce_motion") == Some(&true.into()) {
            browser_args = format!("{browser_args} --force-prefers-reduced-motion").trim().to_string();
        }
        // Idioma do motor (menus e idioma pedido aos sites): o mesmo da interface.
        let mut language = prefs.get("language").and_then(|l| l.as_str()).map(str::to_string).unwrap_or_else(crate::browser::locale);
        // Janela aberta por outra do Pluma: para dividir o motor, as opções têm de ser idênticas.
        if let Some(l) = flag("--engine-lang=") {
            language = l;
        }
        if let Some(a) = flag("--engine-args=") {
            browser_args = a;
        }

        let dark = match prefs.pointer("/prefs/theme").and_then(|t| t.as_str()) {
            Some("dark") => true,
            Some("light") => false,
            _ => system_uses_dark_theme(),
        };
        let instance = unsafe { GetModuleHandleW(None)? };
        // Fundo da janela = cor da faixa de abas (sem flash ao abrir/redimensionar).
        let (r, g, b) = crate::views::frame_color(dark);
        let background = unsafe { CreateSolidBrush(COLORREF(r as u32 | (g as u32) << 8 | (b as u32) << 16)) };
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            lpszClassName: w!("PlumaWindow"),
            hCursor: unsafe { LoadCursorW(None, IDC_ARROW)? },
            hbrBackground: HBRUSH(background.0),
            // Ícone do executável (recurso 1, ver pluma.rc); cai no genérico se faltar.
            hIcon: unsafe { LoadIconW(Some(instance.into()), PCWSTR(1 as _)).or_else(|_| LoadIconW(None, IDI_APPLICATION))? },
            ..Default::default()
        };
        unsafe { RegisterClassW(&class) };

        // PLUMA_OFFSCREEN (testes automáticos): janela fora da tela, sem botão na barra de tarefas
        // e sem pegar o foco, para não atrapalhar quem está usando o computador.
        let offscreen = std::env::var_os("PLUMA_OFFSCREEN").is_some();
        let hwnd = unsafe {
            use windows::Win32::UI::WindowsAndMessaging::{WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW};
            CreateWindowExW(
                if offscreen { WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE } else { WINDOW_EX_STYLE::default() },
                w!("PlumaWindow"),
                w!("Pluma"),
                WS_OVERLAPPEDWINDOW,
                if offscreen { -32000 } else { CW_USEDEFAULT },
                if offscreen { -32000 } else { CW_USEDEFAULT },
                1280,
                800,
                None,
                None,
                Some(instance.into()),
                None,
            )?
        };
        // Só a janela principal responde por links de outros programas.
        if mode == WindowMode::Main {
            unsafe {
                let _ = SetPropW(hwnd, w!("PlumaInstance"), Some(windows::Win32::Foundation::HANDLE(tag as *mut _)));
            }
        }
        if dark {
            set_dark_frame(hwnd, true);
        }
        // Recalcula a moldura já com a barra de título própria (WM_NCCALCSIZE).
        unsafe {
            let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);
        }

        let env = crate::views::create_environment(&data_dir.join("webview2"), &browser_args, &language)?;

        APP.with(|app| {
            *app.borrow_mut() = Some(Browser::new(hwnd, env, data_dir, policy, dark, mode, (language, browser_args)));
        });

        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNOACTIVATE;
            let _ = ShowWindow(hwnd, if offscreen { SW_SHOWNOACTIVATE } else { SW_SHOW });
            let _ = UpdateWindow(hwnd);
            SetTimer(Some(hwnd), TIMER_TICK, TICK_MS, None);
        }
        crate::watchdog::set_window(hwnd);
        APP.with(|app| {
            if let Some(b) = app.borrow_mut().as_mut() {
                b.start(open_urls);
            }
        });
        pump();

        let mut msg = MSG::default();
        loop {
            let r = unsafe { GetMessageW(&mut msg, None, 0, 0) };
            match r.0 {
                -1 => return Err(windows::core::Error::from_thread()),
                0 => break,
                _ => unsafe {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                },
            }
            pump();
        }
        APP.with(|app| app.borrow_mut().take());
        Ok(())
    }
}
