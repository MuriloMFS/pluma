//! Vigia de travamentos: anota em `lentidao.log` (na pasta de dados) o que segurou a janela.
//!
//! A thread da janela marca cada tarefa ([`enter`]) e cada passo dentro dela ([`step`]).
//! * Tarefa que terminou devagar (> 400 ms): uma linha com o nome e o tempo.
//! * Tarefa que não termina (> 2 s): uma thread à parte anota onde ela está parada; é o que
//!   sobra quando o Windows fecha o programa "que parou de responder".
//!
//! Só nomes de tarefas vão para o arquivo: nunca endereços, textos ou dados de páginas.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const SLOW: Duration = Duration::from_millis(400);
const STUCK: Duration = Duration::from_secs(2);
const MAX_LOG: u64 = 256 * 1024;

struct State {
    depth: u32,
    since: Option<Instant>,
    label: String,
    step_at: Option<Instant>,
    step: &'static str,
    reported: u64,
}

static STATE: Mutex<State> = Mutex::new(State { depth: 0, since: None, label: String::new(), step_at: None, step: "", reported: 0 });
static LOG: OnceLock<PathBuf> = OnceLock::new();
/// Última mensagem do Windows recebida pela janela (ajuda quando a trava é fora de uma tarefa).
pub static LAST_MSG: AtomicU32 = AtomicU32::new(0);

fn stamp() -> String {
    use windows::Win32::System::SystemInformation::GetLocalTime;
    let t = unsafe { GetLocalTime() };
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}

/// Anota um acontecimento do motor (queda, recriação). Quem escreve no disco é a thread do vigia.
pub fn note(line: &str) {
    if let Ok(mut p) = PENDING.lock() {
        p.push(format!("{} {line}", stamp()));
    }
}

static PENDING: Mutex<Vec<String>> = Mutex::new(Vec::new());
static CLOSING: AtomicBool = AtomicBool::new(false);

/// Escreve o que `note` deixou na fila.
pub fn flush() {
    let lines = PENDING.lock().map(|mut p| std::mem::take(&mut *p)).unwrap_or_default();
    if !lines.is_empty() {
        append(&lines.join("\n"));
    }
}

/// A janela está fechando: esperar o disco agora não é travamento.
pub fn closing() {
    CLOSING.store(true, Ordering::Relaxed);
}

fn write(line: &str) {
    append(&format!("{} {line}", stamp()));
}

fn append(text: &str) {
    let Some(path) = LOG.get() else { return };
    if std::fs::metadata(path).is_ok_and(|m| m.len() > MAX_LOG) {
        let _ = std::fs::rename(path, path.with_extension("log.old"));
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{text}");
    }
}

/// Liga o vigia. Chamar uma vez, na thread da janela, antes do laço de mensagens.
pub fn start(data_dir: &std::path::Path) {
    if LOG.set(data_dir.join("lentidao.log")).is_err() {
        return;
    }
    UI_THREAD.store(unsafe { windows::Win32::System::Threading::GetCurrentThreadId() }, Ordering::Relaxed);
    write(&format!("Pluma {} aberto", env!("CARGO_PKG_VERSION")));
    std::thread::spawn(watch);
}

/// A janela principal, para o vigia perguntar se ela responde.
pub fn set_window(hwnd: windows::Win32::Foundation::HWND) {
    WINDOW.store(hwnd.0 as isize, Ordering::Relaxed);
}

static UI_THREAD: AtomicU32 = AtomicU32::new(0);
static WINDOW: AtomicIsize = AtomicIsize::new(0);

/// A janela processa mensagens? (o mesmo teste do Windows para "não está respondendo").
fn responds() -> bool {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{SendMessageTimeoutW, SMTO_NORMAL, WM_NULL};
    let h = WINDOW.load(Ordering::Relaxed);
    if h == 0 {
        return true;
    }
    let mut r = 0usize;
    unsafe { SendMessageTimeoutW(HWND(h as _), WM_NULL, WPARAM(0), LPARAM(0), SMTO_NORMAL, 2000, Some(&mut r)) }.0 != 0
}

fn watch() {
    let mut episode: Option<(Instant, u32)> = None; // (início, quantas vezes já anotou)
    loop {
        std::thread::sleep(Duration::from_secs(1));
        flush();
        if CLOSING.load(Ordering::Relaxed) {
            continue;
        }
        let current = || {
            STATE.lock().ok().and_then(|s| {
                let since = s.since?;
                Some((since, format!("{} / passo: {} (há {} ms)", s.label, if s.step.is_empty() { "-" } else { s.step }, s.step_at.map_or(0, |t| t.elapsed().as_millis()))))
            })
        };
        let hung = !responds();
        // Travada: qualquer tarefa em andamento conta. Respondendo: só as que passam de 2 s.
        let task = current().filter(|(since, _)| hung || since.elapsed() >= STUCK);
        if !hung {
            if let Some((since, what)) = &task {
                // Tarefa longa com a janela respondendo (ex.: uma caixa de diálogo aberta).
                if episode.is_none() {
                    write(&format!("tarefa longa ({} s), janela respondendo: {what}", since.elapsed().as_secs()));
                    episode = Some((*since, 1));
                }
            } else if let Some((start, _)) = episode.take() {
                write(&format!("voltou a responder depois de {} s", start.elapsed().as_secs()));
            }
            continue;
        }
        let (start, n) = episode.get_or_insert((task.as_ref().map_or_else(|| Instant::now() - Duration::from_secs(2), |t| t.0), 0));
        let secs = start.elapsed().as_secs();
        // Anota na hora, aos ~10 s e aos ~30 s (a pilha mostra se continua no mesmo lugar).
        let due = match *n { 0 => true, 1 => secs >= 10, 2 => secs >= 30, _ => false };
        if !due {
            continue;
        }
        *n += 1;
        let mut out = format!(
            "TRAVADA há {secs} s / tarefa: {} / última mensagem do Windows: 0x{:04x}",
            task.as_ref().map_or("nenhuma (fora das tarefas do Pluma)", |t| t.1.as_str()),
            LAST_MSG.load(Ordering::Relaxed)
        );
        let tid = UI_THREAD.load(Ordering::Relaxed);
        out.push_str(&format!("\n    esperando: {}", wait_chain(tid)));
        for f in stack(tid) {
            out.push_str("\n    ");
            out.push_str(&f);
        }
        write(&out);
    }
}

/// O que a thread da janela está esperando (outra thread, outro processo, COM...).
fn wait_chain(tid: u32) -> String {
    use windows::Win32::System::Diagnostics::Debug::*;
    unsafe {
        let session = OpenThreadWaitChainSession(OPEN_THREAD_WAIT_CHAIN_SESSION_FLAGS(0), None);
        if session.is_null() {
            return "?".into();
        }
        let mut nodes = [WAITCHAIN_NODE_INFO::default(); WCT_MAX_NODE_COUNT as usize];
        let mut count = WCT_MAX_NODE_COUNT;
        let mut cycle = windows::core::BOOL(0);
        let ok = GetThreadWaitChain(session, None, WAIT_CHAIN_THREAD_OPTIONS(WCT_OUT_OF_PROC_FLAG.0 | WCT_OUT_OF_PROC_COM_FLAG.0), tid, &mut count, nodes.as_mut_ptr(), &mut cycle);
        CloseThreadWaitChainSession(session);
        if ok.is_err() {
            return "?".into();
        }
        let kinds = ["?", "seção crítica", "SendMessage", "mutex", "ALPC", "COM", "espera de thread", "espera de processo", "thread", "ativação COM", "desconhecido", "socket", "SMB"];
        let mut parts = Vec::new();
        for n in &nodes[..(count as usize).min(nodes.len())] {
            let kind = kinds.get(n.ObjectType.0 as usize).copied().unwrap_or("?");
            if n.ObjectType.0 == 8 {
                let t = n.Anonymous.ThreadObject;
                parts.push(format!("thread {} de {} (pid {}, esperando há {} ms)", t.ThreadId, process_name(t.ProcessId), t.ProcessId, t.WaitTime));
            } else {
                let name = String::from_utf16_lossy(&n.Anonymous.LockObject.ObjectName);
                let name = name.trim_end_matches('\0');
                parts.push(if name.is_empty() { kind.to_string() } else { format!("{kind} {name}") });
            }
        }
        let mut s = parts.join(" → ");
        if cycle.as_bool() {
            s.push_str(" (ciclo: travamento mútuo)");
        }
        s
    }
}

fn process_name(pid: u32) -> String {
    use windows::Win32::System::Threading::*;
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return "?".into() };
        let mut buf = [0u16; 260];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, windows::core::PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
        let _ = windows::Win32::Foundation::CloseHandle(h);
        if !ok {
            return "?".into();
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit('\\').next().unwrap_or(&path).to_string()
    }
}

/// Pilha de chamadas da thread da janela: `módulo!função+desvio` (funções exportadas do
/// sistema) ou `módulo+desvio` (o Pluma: mapeado depois com o .pdb da mesma versão).
/// Com a thread suspensa só se leem endereços, sem alocar memória (ela pode estar com o heap).
#[cfg(target_arch = "x86_64")]
fn stack(tid: u32) -> Vec<String> {
    use windows::Win32::System::Diagnostics::Debug::*;
    use windows::Win32::System::Threading::*;
    let mut pcs = [0u64; 48];
    let mut n = 0;
    unsafe {
        let Ok(h) = OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_INFORMATION, false, tid) else { return vec!["(sem acesso à thread)".into()] };
        if SuspendThread(h) != u32::MAX {
            let mut ctx = CONTEXT { ContextFlags: CONTEXT_FULL_AMD64, ..Default::default() };
            if GetThreadContext(h, &mut ctx).is_ok() {
                while n < pcs.len() && ctx.Rip != 0 {
                    pcs[n] = ctx.Rip;
                    n += 1;
                    let mut base = 0u64;
                    let f = RtlLookupFunctionEntry(ctx.Rip, &mut base, None);
                    if f.is_null() {
                        // Função folha: o retorno está no topo da pilha.
                        if ctx.Rsp == 0 {
                            break;
                        }
                        ctx.Rip = *(ctx.Rsp as *const u64);
                        ctx.Rsp += 8;
                    } else {
                        let mut data = std::ptr::null_mut();
                        let mut frame = 0u64;
                        RtlVirtualUnwind(UNW_FLAG_NHANDLER, base, ctx.Rip, f, &mut ctx, &mut data, &mut frame, None);
                    }
                }
            }
            ResumeThread(h);
        }
        let _ = windows::Win32::Foundation::CloseHandle(h);
    }
    pcs[..n].iter().map(|&pc| symbol(pc)).collect()
}

#[cfg(not(target_arch = "x86_64"))]
fn stack(_tid: u32) -> Vec<String> {
    Vec::new()
}

fn symbol(pc: u64) -> String {
    use windows::Win32::System::LibraryLoader::*;
    unsafe {
        let mut m = windows::Win32::Foundation::HMODULE::default();
        let flags = GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
        if GetModuleHandleExW(flags, windows::core::PCWSTR(pc as *const u16), &mut m).is_err() {
            return format!("0x{pc:x}");
        }
        let mut buf = [0u16; 260];
        let len = GetModuleFileNameW(Some(m), &mut buf) as usize;
        let path = String::from_utf16_lossy(&buf[..len]);
        let name = path.rsplit('\\').next().unwrap_or(&path).to_string();
        let base = m.0 as u64;
        let rva = (pc - base) as u32;
        match export_before(base as *const u8, rva) {
            Some((f, at)) => format!("{name}!{f}+0x{:x}", rva - at),
            None => format!("{name}+0x{rva:x}"),
        }
    }
}

/// A função exportada mais próxima antes de `rva` (tabela de exportação do módulo na memória).
unsafe fn export_before(base: *const u8, rva: u32) -> Option<(String, u32)> {
    unsafe {
        let rd = |off: usize| std::ptr::read_unaligned(base.add(off) as *const u32);
        let nt = rd(0x3c) as usize;
        if rd(nt) != 0x4550 || std::ptr::read_unaligned(base.add(nt + 24) as *const u16) != 0x20b {
            return None; // só PE32+
        }
        let (dir, size) = (rd(nt + 24 + 112) as usize, rd(nt + 24 + 116) as usize);
        if dir == 0 || size == 0 {
            return None;
        }
        let (names, funcs, ords, count) = (rd(dir + 32) as usize, rd(dir + 28) as usize, rd(dir + 36) as usize, rd(dir + 24) as usize);
        let mut best: Option<(usize, u32)> = None;
        for i in 0..count {
            let ord = std::ptr::read_unaligned(base.add(ords + i * 2) as *const u16) as usize;
            let at = rd(funcs + ord * 4);
            if at <= rva && best.is_none_or(|(_, b)| at > b) {
                best = Some((i, at));
            }
        }
        let (i, at) = best?;
        let p = base.add(rd(names + i * 4) as usize);
        let name = std::ffi::CStr::from_ptr(p as *const std::ffi::c_char).to_string_lossy().into_owned();
        Some((name, at))
    }
}

/// Marca o começo de uma tarefa da janela; o fim é quando o valor devolvido sai de cena.
pub fn enter(label: impl Into<String>) -> Guard {
    if let Ok(mut s) = STATE.lock() {
        s.depth += 1;
        if s.depth == 1 {
            let now = Instant::now();
            s.since = Some(now);
            s.label = label.into();
            s.step_at = Some(now);
            s.step = "";
            s.reported = 0;
        }
    }
    Guard
}

/// Marca um passo dentro da tarefa atual (anota o passo anterior, se foi lento).
pub fn step(name: &'static str) {
    let slow = {
        let Ok(mut s) = STATE.lock() else { return };
        if s.since.is_none() {
            return;
        }
        let took = s.step_at.map_or(Duration::ZERO, |t| t.elapsed());
        let prev = std::mem::replace(&mut s.step, name);
        s.step_at = Some(Instant::now());
        (took > SLOW && !prev.is_empty()).then(|| format!("lento: {} / passo {prev}: {} ms", s.label, took.as_millis()))
    };
    if let Some(line) = slow {
        write(&line);
    }
}

pub struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        let line = {
            let Ok(mut s) = STATE.lock() else { return };
            s.depth = s.depth.saturating_sub(1);
            if s.depth > 0 {
                return;
            }
            let Some(since) = s.since.take() else { return };
            let took = since.elapsed();
            let step = std::mem::take(&mut s.step);
            (took > SLOW).then(|| {
                let tail = if step.is_empty() { String::new() } else { format!(" / último passo: {step} ({} ms)", s.step_at.map_or(0, |t| t.elapsed().as_millis())) };
                format!("lento: {} levou {} ms{tail}", s.label, took.as_millis())
            })
        };
        if let Some(line) = line {
            write(&line);
        }
    }
}
