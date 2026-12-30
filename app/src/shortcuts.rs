//! Atalhos de teclado do browser (os mesmos na interface e no conteúdo).
//!
//! `map` vale em todo lugar. `map_ui` só quando o foco está na interface (abas, barra, Nova aba):
//! são teclas que, dentro da página, o próprio motor já atende.
//! A lista mostrada ao usuário fica em `T.keys` (`ui/settings.js`).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shortcut {
    /// Ctrl+T — nova aba (página "Nova aba" sem motor até haver destino).
    NewTab,
    /// Ctrl+N.
    NewWindow,
    /// Ctrl+Shift+P (Firefox) ou Ctrl+Shift+N (Chrome).
    PrivateWindow,
    /// Ctrl+J.
    Downloads,
    /// Ctrl+H.
    History,
    /// Ctrl+Shift+A.
    Extensions,
    /// Ctrl+Shift+Del — limpar dados de navegação.
    ClearData,
    /// F11.
    Fullscreen,
    /// Ctrl+Shift+Q / Ctrl+Shift+W.
    Quit,
    /// Ctrl+K — paleta de comandos.
    Palette,
    /// Ctrl+L / F6 / Alt+D — foca a barra de endereço.
    EditUrl,
    /// Ctrl+W / Ctrl+F4.
    CloseTab,
    /// Ctrl+Shift+T.
    ReopenClosed,
    /// Ctrl+Tab / Ctrl+PageDown.
    NextTab,
    /// Ctrl+Shift+Tab / Ctrl+PageUp.
    PrevTab,
    /// Ctrl+1..9.
    NthTab(usize),
    /// Ctrl+Shift+1..9.
    Workspace(usize),
    /// Ctrl+Shift+M.
    MemoryPanel,
    /// Ctrl+M — silenciar ou religar o som da aba (mesma tecla do Firefox).
    MuteTab,
    /// F9 — modo leitura (mesma tecla do Edge).
    Reader,
    /// Ctrl+D — favoritar a página.
    Bookmark,
    /// Ctrl+Shift+B — mostrar/ocultar a barra de favoritos.
    BookmarksBar,
    /// Ctrl+Shift+O — página de favoritos.
    Bookmarks,
    /// Ctrl+Shift+D — salvar todas as abas numa pasta de favoritos.
    BookmarkAll,
    /// Ctrl+Shift+PageUp (-1) / PageDown (+1) — trocar a aba de lugar.
    MoveTab(i8),
    /// Alt+Home.
    Home,
    /// Alt+F / F10.
    MainMenu,
    /// F1 — lista de atalhos.
    Help,
    /// Shift+Esc.
    TaskManager,
    /// Ctrl+U — código-fonte da página.
    ViewSource,
    // ---- só com o foco na interface (ver `map_ui`)
    /// Alt+← / Alt+→.
    Back,
    Forward,
    /// F5 / Ctrl+R.
    Reload,
    /// Ctrl+F5 / Ctrl+Shift+R — recarregar sem o cache.
    HardReload,
    Find,
    Print,
    SavePage,
    /// Ctrl e +, − ou 0.
    Zoom(i8),
    /// F12 / Ctrl+Shift+I.
    DevTools,
}

impl Shortcut {
    /// Continua valendo com a tecla segurada?
    pub fn repeats(self) -> bool {
        matches!(self, Shortcut::NextTab | Shortcut::PrevTab | Shortcut::MoveTab(_) | Shortcut::Zoom(1 | -1))
    }
}

pub const VK_TAB: u32 = 0x09;
pub const VK_PRIOR: u32 = 0x21;
pub const VK_NEXT: u32 = 0x22;
pub const VK_F4: u32 = 0x73;
pub const VK_F6: u32 = 0x75;
pub const VK_F9: u32 = 0x78;
pub const VK_F11: u32 = 0x7A;
pub const VK_DELETE: u32 = 0x2E;
pub const VK_ESCAPE: u32 = 0x1B;
pub const VK_HOME: u32 = 0x24;
pub const VK_LEFT: u32 = 0x25;
pub const VK_RIGHT: u32 = 0x27;
pub const VK_F1: u32 = 0x70;
pub const VK_F5: u32 = 0x74;
pub const VK_F10: u32 = 0x79;
pub const VK_F12: u32 = 0x7B;
const VK_NUMPAD0: u32 = 0x60;
const VK_ADD: u32 = 0x6B;
const VK_SUBTRACT: u32 = 0x6D;
const VK_OEM_PLUS: u32 = 0xBB;
const VK_OEM_MINUS: u32 = 0xBD;

/// Mapeia tecla virtual + modificadores para um atalho do browser.
pub fn map(vk: u32, ctrl: bool, shift: bool, alt: bool) -> Option<Shortcut> {
    use Shortcut::*;
    let key = |c: char| vk == c as u32;
    if alt && !ctrl && !shift && key('D') {
        return Some(EditUrl);
    }
    if alt {
        return match vk {
            _ if ctrl || shift => None, // AltGr = Ctrl+Alt: é digitação
            VK_HOME => Some(Home),
            _ if key('F') => Some(MainMenu),
            _ => None,
        };
    }
    if !ctrl {
        return match (vk, shift) {
            (VK_F6, false) => Some(EditUrl),
            (VK_F9, false) => Some(Reader),
            (VK_F11, false) => Some(Fullscreen),
            (VK_F1, false) => Some(Help),
            (VK_F10, false) => Some(MainMenu),
            (VK_ESCAPE, true) => Some(TaskManager),
            _ => None,
        };
    }
    if (0x31..=0x39).contains(&vk) {
        let n = (vk - 0x30) as usize;
        return Some(if shift { Workspace(n) } else { NthTab(n) });
    }
    if !shift && (VK_NUMPAD0 + 1..=VK_NUMPAD0 + 9).contains(&vk) {
        return Some(NthTab((vk - VK_NUMPAD0) as usize));
    }
    Some(match (shift, vk) {
        (false, _) if key('T') => NewTab,
        (false, _) if key('N') => NewWindow,
        (true, _) if key('P') || key('N') => PrivateWindow,
        (false, _) if key('J') => Downloads,
        (false, _) if key('H') => History,
        (true, _) if key('A') => Extensions,
        (true, _) if key('Q') || key('W') => Quit,
        (true, _) if key('O') => Bookmarks,
        (true, _) if key('D') => BookmarkAll,
        (true, VK_PRIOR) => MoveTab(-1),
        (true, VK_NEXT) => MoveTab(1),
        (false, _) if key('U') => ViewSource,
        (true, VK_DELETE) => ClearData,
        (false, _) if key('K') => Palette,
        (false, _) if key('L') => EditUrl,
        (false, _) if key('W') || vk == VK_F4 => CloseTab,
        (true, _) if key('T') => ReopenClosed,
        (true, _) if key('M') => MemoryPanel,
        (false, _) if key('M') => MuteTab,
        (false, _) if key('D') => Bookmark,
        (true, _) if key('B') => BookmarksBar,
        (false, VK_TAB) | (false, VK_NEXT) => NextTab,
        (true, VK_TAB) | (false, VK_PRIOR) => PrevTab,
        _ => return None,
    })
}

/// Teclas que a página atende sozinha, para quando o foco está na interface.
pub fn map_ui(vk: u32, ctrl: bool, shift: bool, alt: bool) -> Option<Shortcut> {
    use Shortcut::*;
    let key = |c: char| vk == c as u32;
    Some(match (ctrl, shift, alt) {
        (false, false, true) if vk == VK_LEFT => Back,
        (false, false, true) if vk == VK_RIGHT => Forward,
        (false, false, false) if vk == VK_F5 => Reload,
        (false, false, false) if vk == VK_F12 => DevTools,
        (true, false, false) if vk == VK_F5 => HardReload,
        (true, false, false) if key('R') => Reload,
        (true, true, false) if key('R') => HardReload,
        (true, true, false) if key('I') => DevTools,
        (true, false, false) if key('F') => Find,
        (true, false, false) if key('P') => Print,
        (true, false, false) if key('S') => SavePage,
        (true, _, false) if vk == VK_OEM_PLUS || vk == VK_ADD => Zoom(1),
        (true, _, false) if vk == VK_OEM_MINUS || vk == VK_SUBTRACT => Zoom(-1),
        (true, false, false) if key('0') || vk == VK_NUMPAD0 => Zoom(0),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use Shortcut::*;

    #[test]
    fn maps_common_shortcuts() {
        assert_eq!(map('T' as u32, true, false, false), Some(NewTab));
        assert_eq!(map('T' as u32, true, true, false), Some(ReopenClosed));
        assert_eq!(map('W' as u32, true, false, false), Some(CloseTab));
        assert_eq!(map(VK_TAB, true, false, false), Some(NextTab));
        assert_eq!(map(VK_TAB, true, true, false), Some(PrevTab));
        assert_eq!(map(VK_PRIOR, true, false, false), Some(PrevTab));
        assert_eq!(map(0x33, true, false, false), Some(NthTab(3)));
        assert_eq!(map(0x32, true, true, false), Some(Workspace(2)));
        assert_eq!(map(VK_F6, false, false, false), Some(EditUrl));
        assert_eq!(map('D' as u32, false, false, true), Some(EditUrl));
        assert_eq!(map('M' as u32, true, true, false), Some(MemoryPanel));
        assert_eq!(map('M' as u32, true, false, false), Some(MuteTab));
        assert_eq!(map(VK_F9, false, false, false), Some(Reader));
        assert_eq!(map('D' as u32, true, false, false), Some(Bookmark));
        assert_eq!(map('B' as u32, true, true, false), Some(BookmarksBar));
        assert_eq!(map('N' as u32, true, false, false), Some(NewWindow));
        assert_eq!(map('P' as u32, true, true, false), Some(PrivateWindow));
        assert_eq!(map(VK_DELETE, true, true, false), Some(ClearData));
        assert_eq!(map(VK_DELETE, true, false, false), None);
        assert_eq!(map(VK_F11, false, false, false), Some(Fullscreen));
        assert_eq!(map('W' as u32, true, true, false), Some(Quit));
        assert_eq!(map(VK_NEXT, true, true, false), Some(MoveTab(1)));
        assert_eq!(map(VK_ESCAPE, false, true, false), Some(TaskManager));
        assert_eq!(map(VK_HOME, false, false, true), Some(Home));
        assert_eq!(map(0x69, true, false, false), Some(NthTab(9)));
    }

    #[test]
    fn page_keys_also_work_with_focus_on_the_interface() {
        assert_eq!(map_ui(VK_F5, false, false, false), Some(Reload));
        assert_eq!(map_ui('F' as u32, true, false, false), Some(Find));
        assert_eq!(map_ui(VK_OEM_PLUS, true, true, false), Some(Zoom(1)));
        assert_eq!(map_ui(VK_LEFT, false, false, true), Some(Back));
        // Edição de texto na barra fica com o campo.
        for c in ['A', 'C', 'V', 'X', 'Z', 'Y'] {
            assert_eq!(map(c as u32, true, false, false).or(map_ui(c as u32, true, false, false)), None, "{c}");
        }
        assert_eq!(map_ui(VK_LEFT, true, false, false), None);
    }

    #[test]
    fn leaves_page_shortcuts_alone() {
        // Ctrl+F (buscar), Ctrl+C, Ctrl+P, F5, letras soltas: ficam com a página/motor.
        assert_eq!(map('F' as u32, true, false, false), None);
        assert_eq!(map('C' as u32, true, false, false), None);
        assert_eq!(map('P' as u32, true, false, false), None);
        assert_eq!(map(0x74, false, false, false), None);
        assert_eq!(map('T' as u32, false, false, false), None);
        assert_eq!(map('T' as u32, true, false, true), None);
        // AltGr (Ctrl+Alt) digita símbolos: nunca é atalho.
        assert_eq!(map('F' as u32, true, false, true), None);
        assert_eq!(map(VK_ESCAPE, false, false, false), None);
    }
}
