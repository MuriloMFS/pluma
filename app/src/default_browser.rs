//! Pluma como navegador padrão do Windows.
//!
//! O Windows não deixa um programa se tornar padrão sozinho: ele se **registra** como
//! navegador e a pessoa confirma na tela "Aplicativos padrão". Tudo fica em
//! `HKEY_CURRENT_USER` (só este usuário, sem administrador).

use std::path::Path;

use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_INPROC_SERVER};
use windows::Win32::System::Registry::{RegDeleteTreeW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ};
use windows::Win32::UI::Shell::{
    ApplicationAssociationRegistration, IApplicationAssociationRegistration, SHChangeNotify, ShellExecuteW, AL_EFFECTIVE, AT_URLPROTOCOL, SHCNE_ASSOCCHANGED,
    SHCNF_IDLIST,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::events::wide;

const PROG_ID: &str = "PlumaHTML";
const CLIENT: &str = r"Software\Clients\StartMenuInternet\Pluma";

/// (chave, nome do valor, dado) a gravar em HKCU. `exe` é o caminho deste executável.
fn entries(exe: &str, pt: bool) -> Vec<(String, &'static str, String)> {
    let icon = format!("{exe},0");
    let open = format!("\"{exe}\" \"%1\"");
    let about = if pt { "Navegador leve, com bloqueador de anúncios." } else { "Lightweight browser with a built-in ad blocker." };
    let cap = format!(r"{CLIENT}\Capabilities");
    let class = format!(r"Software\Classes\{PROG_ID}");
    let mut v = vec![
        (CLIENT.to_string(), "", "Pluma".to_string()),
        (format!(r"{CLIENT}\DefaultIcon"), "", icon.clone()),
        (format!(r"{CLIENT}\shell\open\command"), "", format!("\"{exe}\"")),
        (cap.clone(), "ApplicationName", "Pluma".into()),
        (cap.clone(), "ApplicationIcon", icon.clone()),
        (cap.clone(), "ApplicationDescription", about.into()),
        (format!(r"{cap}\StartMenu"), "StartMenuInternet", "Pluma".into()),
        (class.clone(), "", if pt { "Documento HTML do Pluma".into() } else { "Pluma HTML Document".into() }),
        (class.clone(), "URL Protocol", String::new()),
        (format!(r"{class}\DefaultIcon"), "", icon),
        (format!(r"{class}\shell\open\command"), "", open),
        (format!(r"{class}\Application"), "ApplicationName", "Pluma".into()),
        (r"Software\RegisteredApplications".into(), "Pluma", cap.clone()),
    ];
    for scheme in ["http", "https"] {
        v.push((format!(r"{cap}\URLAssociations"), scheme, PROG_ID.into()));
    }
    for ext in [".htm", ".html", ".xhtml", ".shtml"] {
        v.push((format!(r"{cap}\FileAssociations"), ext, PROG_ID.into()));
    }
    v
}

fn set(key: &str, name: &str, data: &str) -> bool {
    let (k, n, d) = (wide(key), wide(name), wide(data));
    let r = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, PCWSTR(k.as_ptr()), PCWSTR(n.as_ptr()), REG_SZ.0, Some(d.as_ptr() as *const _), (d.len() * 2) as u32) };
    r == ERROR_SUCCESS
}

fn get(key: &str, name: &str) -> Option<String> {
    let (k, n) = (wide(key), wide(name));
    let mut buf = [0u16; 1024];
    let mut size = std::mem::size_of_val(&buf) as u32;
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, PCWSTR(k.as_ptr()), PCWSTR(n.as_ptr()), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as *mut _), Some(&mut size)) };
    (r == ERROR_SUCCESS).then(|| String::from_utf16_lossy(&buf[..(size as usize / 2).saturating_sub(1)]))
}

/// Executável gravado no registro, se o Pluma já foi registrado.
fn registered_exe(prefix: &str) -> Option<String> {
    let cmd = get(&format!(r"{prefix}{CLIENT}\shell\open\command"), "")?;
    Some(cmd.trim_matches('"').to_string())
}

/// Grava o registro do navegador. `prefix` só é usado nos testes (chave à parte).
fn register_at(prefix: &str, exe: &str, pt: bool) -> bool {
    entries(exe, pt).iter().all(|(k, n, d)| set(&format!("{prefix}{k}"), n, d))
}

fn current_exe() -> Option<String> {
    std::env::current_exe().ok().map(|p| p.to_string_lossy().trim_start_matches(r"\\?\").to_string())
}

/// Registra este executável como navegador.
pub fn register(pt: bool) -> bool {
    let ok = current_exe().is_some_and(|exe| register_at("", &exe, pt));
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
    ok
}

/// Se o executável registrado foi movido ou apagado, aponta o registro para este.
pub fn repair(pt: bool) {
    if registered_exe("").is_some_and(|e| !Path::new(&e).is_file()) {
        register(pt);
    }
}

/// Abre a tela "Aplicativos padrão" do Windows, já na página do Pluma.
pub fn open_windows_settings() {
    unsafe {
        ShellExecuteW(None, w!("open"), w!("ms-settings:defaultapps?registeredAppUser=Pluma"), None, None, SW_SHOWNORMAL);
    }
}

/// O Pluma é quem abre links http/https?
pub fn is_default() -> bool {
    unsafe {
        let Ok(reg) = CoCreateInstance::<_, IApplicationAssociationRegistration>(&ApplicationAssociationRegistration, None, CLSCTX_INPROC_SERVER) else { return false };
        [w!("http"), w!("https")].into_iter().all(|scheme| {
            let Ok(p) = reg.QueryCurrentDefault(scheme, AT_URLPROTOCOL, AL_EFFECTIVE) else { return false };
            let id = read(p);
            id == PROG_ID
        })
    }
}

unsafe fn read(p: PWSTR) -> String {
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0 as *const _));
    s
}

#[allow(dead_code)]
fn unregister_at(prefix: &str) {
    let k = wide(prefix.trim_end_matches('\\'));
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(k.as_ptr()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_links_and_html_files() {
        let e = entries(r"C:\Meus Programas\Pluma.exe", true);
        let find = |k: &str, n: &str| e.iter().find(|(a, b, _)| a.ends_with(k) && *b == n).map(|(_, _, d)| d.as_str());
        assert_eq!(find(r"PlumaHTML\shell\open\command", ""), Some(r#""C:\Meus Programas\Pluma.exe" "%1""#));
        assert_eq!(find("URLAssociations", "https"), Some("PlumaHTML"));
        assert_eq!(find("FileAssociations", ".html"), Some("PlumaHTML"));
        assert_eq!(find("RegisteredApplications", "Pluma"), Some(r"Software\Clients\StartMenuInternet\Pluma\Capabilities"));
    }

    #[test]
    fn writes_and_reads_back_in_a_separate_key() {
        let prefix = format!("Software\\PlumaTeste{}\\", std::process::id());
        assert!(register_at(&prefix, r"C:\x y\Pluma.exe", true));
        assert_eq!(registered_exe(&prefix).as_deref(), Some(r"C:\x y\Pluma.exe"));
        unregister_at(&prefix);
        assert_eq!(registered_exe(&prefix), None);
    }
}
