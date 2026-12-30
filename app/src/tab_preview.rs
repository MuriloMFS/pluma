//! Cartão de prévia da aba (título, endereço e miniatura) ao passar o mouse.
//!
//! É uma janelinha nativa, e não HTML: a interface só ocupa a faixa de cima da janela, e
//! cobrir a página com ela pararia o vídeo a cada passada de mouse. Também sai de graça em
//! memória (nenhum motor a mais); cantos e sombra são do próprio Windows.

use std::cell::RefCell;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::GdiPlus::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Medidas em DIP.
const WIDTH: i32 = 288;
const IMAGE_H: i32 = 162;
const PAD: i32 = 12;
/// Distância entre a aba e o cartão.
const GAP: i32 = 4;

const TIMER_WATCH: usize = 1;

pub struct Content {
    pub title: String,
    pub url: String,
    /// "Dormindo", "Tocando áudio"... (vazio = nada).
    pub status: String,
    /// Foto da página (bytes JPEG).
    pub image: Option<Vec<u8>>,
}

struct Card {
    title: Vec<u16>,
    url: Vec<u16>,
    status: Vec<u16>,
    image: *mut GpImage,
    scale: f32,
    dark: bool,
    /// Área da aba na tela: com o cursor fora dela, o cartão some.
    anchor: RECT,
    /// Altura do título (1 ou 2 linhas), já em pixels.
    title_h: i32,
}

impl Drop for Card {
    fn drop(&mut self) {
        if !self.image.is_null() {
            unsafe {
                GdipDisposeImage(self.image);
            }
        }
    }
}

thread_local! {
    static CARD: RefCell<Option<Card>> = const { RefCell::new(None) };
}

#[derive(Default)]
pub struct TabPreview {
    hwnd: Option<HWND>,
}

/// (largura, altura) em pixels de um cartão com esse título.
fn size(scale: f32, title_h: i32, has_url: bool, has_status: bool, has_image: bool) -> (i32, i32) {
    let px = |v: i32| (v as f32 * scale).round() as i32;
    let lines = has_url as i32 + has_status as i32;
    (px(WIDTH), px(PAD) * 2 + title_h + lines * px(18) + if lines > 0 { px(3) } else { 0 } + if has_image { px(IMAGE_H) } else { 0 })
}

/// Trecho da foto que preenche a miniatura sem deformar: largura toda, a partir do topo.
fn crop(w: i32, h: i32, dst_w: i32, dst_h: i32) -> (i32, i32, i32, i32) {
    let want_h = (w as i64 * dst_h as i64 / dst_w.max(1) as i64) as i32;
    if want_h <= h {
        (0, 0, w, want_h.max(1))
    } else {
        let want_w = (h as i64 * dst_w as i64 / dst_h.max(1) as i64) as i32;
        ((w - want_w) / 2, 0, want_w.max(1), h)
    }
}

unsafe fn font(scale: f32, dip: i32, weight: i32) -> HFONT {
    CreateFontW(
        -((dip as f32 * scale).round() as i32),
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        DEFAULT_CHARSET,
        OUT_DEFAULT_PRECIS,
        CLIP_DEFAULT_PRECIS,
        CLEARTYPE_QUALITY,
        0,
        w!("Segoe UI"),
    )
}

const TITLE_FORMAT: DRAW_TEXT_FORMAT = DRAW_TEXT_FORMAT(DT_WORDBREAK.0 | DT_END_ELLIPSIS.0 | DT_NOPREFIX.0 | DT_EDITCONTROL.0);

/// Altura do título quebrado em até 2 linhas.
unsafe fn measure_title(text: &mut [u16], scale: f32) -> i32 {
    let dc = GetDC(None);
    let f = font(scale, 13, 600);
    let old = SelectObject(dc, f.into());
    let width = ((WIDTH - 2 * PAD) as f32 * scale).round() as i32;
    let mut one = RECT { right: width, ..Default::default() };
    let line = DrawTextW(dc, &mut [b'A' as u16, b'g' as u16], &mut one, DT_CALCRECT | DT_SINGLELINE);
    let mut all = RECT { right: width, ..Default::default() };
    let h = DrawTextW(dc, text, &mut all, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX | DT_EDITCONTROL);
    SelectObject(dc, old);
    let _ = DeleteObject(f.into());
    ReleaseDC(None, dc);
    h.clamp(line, line * 2)
}

fn start_gdiplus() {
    use std::sync::Once;
    static ONCE: Once = Once::new();
    ONCE.call_once(|| unsafe {
        let input = GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() };
        let mut token = 0usize;
        GdiplusStartup(&mut token, &input, std::ptr::null_mut());
    });
}

/// JPEG → imagem GDI+ (nula se não abrir).
unsafe fn decode(bytes: &[u8]) -> *mut GpImage {
    start_gdiplus();
    let mut bmp: *mut GpBitmap = std::ptr::null_mut();
    if let Some(stream) = SHCreateMemStream(Some(bytes)) {
        if GdipCreateBitmapFromStream(&stream, &mut bmp) != Ok {
            return std::ptr::null_mut();
        }
    }
    bmp as *mut GpImage
}

impl TabPreview {
    fn window(&mut self, owner: HWND) -> Option<HWND> {
        if self.hwnd.is_none() {
            unsafe {
                let instance = GetModuleHandleW(None).ok()?;
                let class = WNDCLASSW {
                    style: CS_DROPSHADOW,
                    lpfnWndProc: Some(window_proc),
                    hInstance: instance.into(),
                    lpszClassName: w!("PlumaPreview"),
                    hCursor: LoadCursorW(None, IDC_ARROW).ok()?,
                    ..Default::default()
                };
                RegisterClassW(&class);
                let hwnd = CreateWindowExW(
                    WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                    w!("PlumaPreview"),
                    PCWSTR::null(),
                    WS_POPUP,
                    0,
                    0,
                    1,
                    1,
                    Some(owner),
                    None,
                    Some(instance.into()),
                    None,
                )
                .ok()?;
                let round = DWMWCP_ROUND;
                let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const _ as *const _, 4);
                self.hwnd = Some(hwnd);
            }
        }
        self.hwnd
    }

    /// Mostra o cartão embaixo da aba `anchor` (em pixels de tela). `watch` some com ele
    /// sozinho quando o cursor sai da aba, mesmo que a interface não perceba.
    pub fn show(&mut self, owner: HWND, content: Content, anchor: RECT, scale: f32, dark: bool, watch: bool) {
        let Some(hwnd) = self.window(owner) else { return };
        unsafe {
            // Sem o zero final: o DrawTextW recebe o tamanho.
            let text = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
            let title = text(&content.title);
            let title_h = measure_title(&mut title.clone(), scale);
            let image = content.image.as_deref().map_or(std::ptr::null_mut(), |b| decode(b));
            let (w, h) = size(scale, title_h, !content.url.is_empty(), !content.status.is_empty(), !image.is_null());
            // Não sai da tela em que a aba está.
            let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(MonitorFromRect(&anchor, MONITOR_DEFAULTTONEAREST), &mut mi);
            let edge = (8.0 * scale) as i32;
            let x = anchor.left.min(mi.rcWork.right - w - edge).max(mi.rcWork.left + edge);
            let y = anchor.bottom + (GAP as f32 * scale).round() as i32;
            CARD.with(|c| *c.borrow_mut() = Some(Card { title, url: text(&content.url), status: text(&content.status), image, scale, dark, anchor, title_h }));
            let _ = SetWindowPos(hwnd, Some(HWND_TOP), x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            let _ = InvalidateRect(Some(hwnd), None, false);
            let _ = UpdateWindow(hwnd);
            if watch {
                SetTimer(Some(hwnd), TIMER_WATCH, 200, None);
            }
        }
    }

    pub fn hide(&mut self) {
        if let Some(h) = self.hwnd {
            conceal(h);
        }
    }
}

fn conceal(hwnd: HWND) {
    unsafe {
        let _ = KillTimer(Some(hwnd), TIMER_WATCH);
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
    // Solta a foto: nada fica na memória com o cartão escondido.
    CARD.with(|c| c.borrow_mut().take());
}

extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            unsafe {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(hwnd, &mut ps);
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                // Desenha fora da tela e copia de uma vez (sem piscar).
                let mem = CreateCompatibleDC(Some(dc));
                let bmp = CreateCompatibleBitmap(dc, rc.right, rc.bottom);
                let old = SelectObject(mem, bmp.into());
                CARD.with(|c| {
                    if let Some(card) = c.borrow_mut().as_mut() {
                        paint(mem, rc, card);
                    }
                });
                let _ = BitBlt(dc, 0, 0, rc.right, rc.bottom, Some(mem), 0, 0, SRCCOPY);
                SelectObject(mem, old);
                let _ = DeleteObject(bmp.into());
                let _ = DeleteDC(mem);
                let _ = EndPaint(hwnd, &ps);
            }
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_TIMER => {
            let mut p = POINT::default();
            let outside = CARD.with(|c| c.borrow().as_ref().is_none_or(|c| unsafe { GetCursorPos(&mut p).is_ok() && !PtInRect(&c.anchor, p).as_bool() }));
            if outside {
                conceal(hwnd);
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

unsafe fn paint(dc: HDC, rc: RECT, card: &mut Card) {
    let rgb = |r: u32, g: u32, b: u32| COLORREF(r | g << 8 | b << 16);
    let (bg, fg, fg2, line) = if card.dark {
        (rgb(0x2b, 0x2c, 0x30), rgb(0xf1, 0xf1, 0xee), rgb(0xa9, 0xad, 0xb3), rgb(0x3d, 0x3f, 0x45))
    } else {
        (rgb(0xff, 0xff, 0xff), rgb(0x20, 0x21, 0x24), rgb(0x5f, 0x63, 0x68), rgb(0xe2, 0xe4, 0xe7))
    };
    let px = |v: i32| (v as f32 * card.scale).round() as i32;
    let brush = CreateSolidBrush(bg);
    FillRect(dc, &rc, brush);
    let _ = DeleteObject(brush.into());
    SetBkMode(dc, TRANSPARENT);

    let (left, right) = (px(PAD), rc.right - px(PAD));
    let mut y = px(PAD);
    let title = font(card.scale, 13, 600);
    let small = font(card.scale, 12, 400);
    let old = SelectObject(dc, title.into());
    SetTextColor(dc, fg);
    let mut r = RECT { left, top: y, right, bottom: y + card.title_h };
    DrawTextW(dc, &mut card.title, &mut r, TITLE_FORMAT);
    y += card.title_h + px(3);
    SelectObject(dc, small.into());
    SetTextColor(dc, fg2);
    for text in [&mut card.url, &mut card.status] {
        if !text.is_empty() {
            let mut r = RECT { left, top: y, right, bottom: y + px(18) };
            DrawTextW(dc, text, &mut r, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX);
            y += px(18);
        }
    }
    SelectObject(dc, old);
    let _ = DeleteObject(title.into());
    let _ = DeleteObject(small.into());

    if !card.image.is_null() {
        let top = rc.bottom - px(IMAGE_H);
        let (dw, dh) = (rc.right, px(IMAGE_H));
        let (mut w, mut h) = (0u32, 0u32);
        GdipGetImageWidth(card.image, &mut w);
        GdipGetImageHeight(card.image, &mut h);
        let mut g: *mut GpGraphics = std::ptr::null_mut();
        if w > 0 && h > 0 && GdipCreateFromHDC(dc, &mut g) == Ok {
            GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
            let (sx, sy, sw, sh) = crop(w as i32, h as i32, dw, dh);
            GdipDrawImageRectRectI(g, card.image, 0, top, dw, dh, sx, sy, sw, sh, UnitPixel, std::ptr::null(), 0, std::ptr::null_mut());
            GdipDeleteGraphics(g);
        }
        let brush = CreateSolidBrush(line);
        FillRect(dc, &RECT { left: 0, top, right: rc.right, bottom: top + 1 }, brush);
        let _ = DeleteObject(brush.into());
    }
}

/// `data:image/jpeg;base64,...` → bytes.
pub fn image_bytes(data_url: &str) -> Option<Vec<u8>> {
    let (head, body) = data_url.split_once(',')?;
    head.ends_with(";base64").then(|| shield::base64_decode(body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumbnail_keeps_proportions_from_the_top() {
        assert_eq!(crop(1920, 1080, 288, 162), (0, 0, 1920, 1080));
        let (x, y, w, h) = crop(800, 1600, 288, 162);
        assert_eq!((x, y, w), (0, 0, 800));
        assert_eq!(h, 450, "janela alta: mostra só o topo");
        let (x, _, w, h) = crop(3000, 900, 288, 162);
        assert!(x > 0 && x * 2 + w <= 3000 && h == 900, "janela larga: centraliza");
    }

    #[test]
    fn card_height_follows_the_content() {
        let (w, with) = size(1.0, 18, true, false, true);
        let (_, without) = size(1.0, 18, true, false, false);
        assert_eq!((w, with - without), (WIDTH, IMAGE_H));
        assert_eq!(size(1.0, 18, false, false, false).1, 18 + 2 * PAD);
        assert_eq!(size(2.0, 36, true, false, true), (WIDTH * 2, with * 2));
    }

    #[test]
    fn image_comes_from_data_url() {
        assert_eq!(image_bytes("data:image/jpeg;base64,Zm9v").as_deref(), Some(&b"foo"[..]));
        assert_eq!(image_bytes("lixo"), None);
    }
}
