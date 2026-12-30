//! Confirma que quem está no computador é o dono dele (Windows Hello: PIN, rosto ou digital)
//! antes de mostrar ou copiar senhas.

use windows::core::{factory, HSTRING};
use windows::Security::Credentials::UI::{UserConsentVerificationResult, UserConsentVerifier, UserConsentVerifierAvailability};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::WinRT::IUserConsentVerifierInterop;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

/// O computador tem PIN, rosto ou digital configurados?
pub fn available() -> bool {
    // Numa thread à parte: a espera não pode travar a janela nem reentrar nela.
    std::thread::spawn(|| UserConsentVerifier::CheckAvailabilityAsync().and_then(|op| op.join()).is_ok_and(|a| a == UserConsentVerifierAvailability::Available))
        .join()
        .unwrap_or(false)
}

/// Mostra a janela do Windows; a resposta chega como `WM_AUTH_DONE` (wParam 1 = confirmado).
pub fn ask(hwnd: HWND, message: &str) {
    let (raw, message) = (hwnd.0 as isize, HSTRING::from(message));
    std::thread::spawn(move || {
        let hwnd = HWND(raw as *mut _);
        let ok = (|| -> windows::core::Result<bool> {
            let interop = factory::<UserConsentVerifier, IUserConsentVerifierInterop>()?;
            let op: windows::core::Result<windows_future::IAsyncOperation<UserConsentVerificationResult>> = unsafe { interop.RequestVerificationForWindowAsync(hwnd, &message) };
            Ok(op?.join()? == UserConsentVerificationResult::Verified)
        })()
        .unwrap_or(false);
        unsafe {
            let _ = PostMessageW(Some(hwnd), crate::win::WM_AUTH_DONE, WPARAM(ok as usize), LPARAM(0));
        }
    });
}

/// Copia um segredo sem deixá-lo no histórico da área de transferência (Win+V) nem na nuvem.
pub fn copy_secret(hwnd: HWND, text: &str) -> bool {
    copy_text(hwnd, text, true)
}

/// Copia um texto; `secret` = fora do histórico da área de transferência (Win+V) e da nuvem.
pub fn copy_text(hwnd: HWND, text: &str, secret: bool) -> bool {
    use windows::core::w;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData};
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    unsafe {
        if OpenClipboard(Some(hwnd)).is_err() {
            return false;
        }
        let put = |format: u32, bytes: &[u8]| -> bool {
            let Ok(h) = GlobalAlloc(GMEM_MOVEABLE, bytes.len()) else { return false };
            let p = GlobalLock(h) as *mut u8;
            if p.is_null() {
                return false;
            }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
            let _ = GlobalUnlock(h);
            SetClipboardData(format, Some(HANDLE(h.0))).is_ok()
        };
        let _ = EmptyClipboard();
        if secret {
            put(RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")), &[0; 4]);
        }
        let utf16: Vec<u8> = crate::events::wide(text).into_iter().flat_map(u16::to_le_bytes).collect();
        let ok = put(13, &utf16); // CF_UNICODETEXT
        let _ = CloseClipboard();
        ok
    }
}
