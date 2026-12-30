//! Modelo de abas e espaços (workspaces), independente do WebView2.
//!
//! Toda a lógica de organização (abrir, fechar, ativar, mover, reabrir,
//! espaços) vive aqui e é testada sem janela nem motor web.

use serde::{Deserialize, Serialize};
use tab_policy::TabState;

pub type TabId = u64;
pub type WorkspaceId = u64;

const MAX_CLOSED: usize = 25;

/// Dados persistentes de uma aba.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TabData {
    pub id: TabId,
    pub url: String,
    pub title: String,
    #[serde(default)]
    pub favicon: Option<String>,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub keep_awake: bool,
    /// Som da aba desligado (vale até o usuário religar, como no Firefox).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub muted: bool,
    pub workspace: WorkspaceId,
    /// Onde a aba estava ao ser fechada, para voltar ao mesmo lugar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<usize>,
}

/// Aba em tempo de execução: dados persistentes + estado volátil.
#[derive(Debug, Clone, PartialEq)]
pub struct Tab {
    pub data: TabData,
    pub state: TabState,
    pub last_active_ms: u64,
    pub loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub audible: bool,
    pub unsaved_input: bool,
    pub downloading: bool,
    pub capturing_media: bool,
    /// Tem conexão direta aberta (WebSocket).
    pub connected: bool,
    pub crashed: bool,
    /// Requisições bloqueadas pelo shield desde a última navegação.
    pub blocked: u32,
    /// A página parece um artigo (oferece modo leitura).
    pub readerable: bool,
    /// Modo leitura ativo.
    pub reader: bool,
}

impl Tab {
    fn new(data: TabData, now_ms: u64) -> Self {
        Tab {
            data,
            state: TabState::Discarded,
            last_active_ms: now_ms,
            loading: false,
            can_go_back: false,
            can_go_forward: false,
            audible: false,
            unsaved_input: false,
            downloading: false,
            capturing_media: false,
            connected: false,
            crashed: false,
            blocked: 0,
            readerable: false,
            reader: false,
        }
    }

    /// Limpa os sinais que pertencem ao documento anterior (ao navegar).
    pub fn reset_document_signals(&mut self) {
        self.unsaved_input = false;
        self.capturing_media = false;
        self.connected = false;
        self.blocked = 0;
        self.crashed = false;
        self.readerable = false;
        self.reader = false;
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Workspace {
    pub id: WorkspaceId,
    pub name: String,
    pub icon: String,
    /// Aba ativa deste espaço.
    #[serde(default)]
    pub active_tab: Option<TabId>,
    /// Cookies, logins e armazenamento próprios (perfil separado), como os "contêineres" do Firefox.
    #[serde(default)]
    pub isolated: bool,
    /// Privado: nada é gravado (perfil InPrivate, sem histórico, fora da sessão salva).
    #[serde(default)]
    pub private: bool,
}

impl Workspace {
    /// Perfil do motor usado pelas abas deste espaço: (nome, privado). None = perfil padrão.
    pub fn profile(&self) -> Option<(String, bool)> {
        if self.private {
            Some((format!("private-{}", self.id), true))
        } else if self.isolated {
            Some((format!("space-{}", self.id), false))
        } else {
            None
        }
    }
}

/// Formato do arquivo de sessão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SessionFile {
    pub version: u32,
    pub next_id: u64,
    pub workspaces: Vec<Workspace>,
    pub active_workspace: WorkspaceId,
    pub tabs: Vec<TabData>,
    #[serde(default)]
    pub closed: Vec<TabData>,
    #[serde(default)]
    pub sidebar_collapsed: bool,
    #[serde(default)]
    pub shield: Option<shield::ShieldSettings>,
    /// O Pluma foi fechado pelo usuário? Falso enquanto ele está aberto: se continuar falso na
    /// próxima abertura, o fechamento foi inesperado (travou, faltou luz).
    #[serde(default = "yes")]
    pub clean: bool,
    /// A pergunta "Restaurar as abas?" estava na tela, sem resposta.
    #[serde(default)]
    pub asking: bool,
}

fn yes() -> bool {
    true
}

/// Ícones de espaço são nomes da biblioteca Lucide. Sessões antigas usavam emojis: converte.
pub fn normalize_icon(icon: &str) -> String {
    let mapped = match icon {
        "🏠" => "house",
        "💼" => "briefcase",
        "📚" => "book-open",
        "🎮" => "gamepad-2",
        "🛒" => "shopping-cart",
        "🎵" => "music",
        "✈️" | "✈" => "plane",
        "💡" => "lightbulb",
        "🧪" => "flask-conical",
        "❤️" | "❤" => "heart",
        "🌱" => "sprout",
        "✨" => "sparkles",
        "🕶️" | "🕶" => "eye-off",
        other if !other.is_empty() && other.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') => other,
        _ => "layers",
    };
    mapped.to_string()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    pub tabs: Vec<Tab>,
    pub workspaces: Vec<Workspace>,
    pub active_workspace: WorkspaceId,
    pub closed: Vec<TabData>,
    /// Quantas de `closed` (as últimas) foram fechadas desde que o Pluma abriu. As demais são
    /// mais antigas que as abas da sessão anterior.
    pub closed_now: usize,
    pub sidebar_collapsed: bool,
    next_id: u64,
}

impl Default for Model {
    fn default() -> Self {
        Model::new()
    }
}

impl Model {
    pub fn new() -> Self {
        Model {
            tabs: Vec::new(),
            workspaces: vec![Workspace { id: 1, name: "Pessoal".into(), icon: "house".into(), active_tab: None, isolated: false, private: false }],
            active_workspace: 1,
            closed: Vec::new(),
            closed_now: 0,
            sidebar_collapsed: false,
            next_id: 2,
        }
    }

    /// Janela privativa: o único espaço é privado. `key` separa o perfil do motor do de outras
    /// janelas e dos espaços privados da janela principal.
    pub fn make_private(&mut self, key: u64) {
        let id = 1_000_000_000 + key;
        self.workspaces = vec![Workspace { id, name: "Privado".into(), icon: "eye-off".into(), active_tab: None, isolated: true, private: true }];
        self.active_workspace = id;
        self.next_id = self.next_id.max(id + 1);
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    // ---------- consulta ----------

    pub fn tab(&self, id: TabId) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.data.id == id)
    }

    pub fn tab_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|t| t.data.id == id)
    }

    fn index_of(&self, id: TabId) -> Option<usize> {
        self.tabs.iter().position(|t| t.data.id == id)
    }

    pub fn workspace(&self, id: WorkspaceId) -> Option<&Workspace> {
        self.workspaces.iter().find(|w| w.id == id)
    }

    fn workspace_mut(&mut self, id: WorkspaceId) -> Option<&mut Workspace> {
        self.workspaces.iter_mut().find(|w| w.id == id)
    }

    /// Aba visível agora (a ativa do espaço ativo).
    pub fn active_tab(&self) -> Option<TabId> {
        self.workspace(self.active_workspace)
            .and_then(|w| w.active_tab)
            .filter(|id| self.tab(*id).is_some())
    }

    /// Abas de um espaço na ordem de exibição: fixadas primeiro, depois as demais.
    pub fn tabs_in(&self, ws: WorkspaceId) -> Vec<TabId> {
        let pinned = self.tabs.iter().filter(|t| t.data.workspace == ws && t.data.pinned);
        let normal = self.tabs.iter().filter(|t| t.data.workspace == ws && !t.data.pinned);
        pinned.chain(normal).map(|t| t.data.id).collect()
    }

    // ---------- abas ----------

    /// Abre uma aba no espaço ativo, logo depois de `after` (ou no fim).
    /// A aba nasce `Discarded` (sem motor); quem cria a webview muda o estado.
    pub fn open_tab(&mut self, url: &str, after: Option<TabId>, activate: bool, now_ms: u64) -> TabId {
        let id = self.alloc_id();
        let data = TabData {
            id,
            url: url.to_string(),
            title: String::new(),
            favicon: None,
            pinned: false,
            keep_awake: false,
            muted: false,
            workspace: self.active_workspace,
            at: None,
        };
        let pos = after.and_then(|a| self.index_of(a)).map_or(self.tabs.len(), |i| i + 1);
        self.tabs.insert(pos, Tab::new(data, now_ms));
        if activate {
            self.activate(id, now_ms);
        }
        id
    }

    /// Ativa uma aba (trocando de espaço se preciso). Devolve a aba que estava ativa antes.
    pub fn activate(&mut self, id: TabId, now_ms: u64) -> Option<TabId> {
        let previous = self.active_tab();
        let ws = self.tab(id)?.data.workspace;
        if let Some(prev) = previous.and_then(|p| self.tab_mut(p)) {
            prev.last_active_ms = now_ms;
        }
        self.active_workspace = ws;
        self.workspace_mut(ws)?.active_tab = Some(id);
        if let Some(t) = self.tab_mut(id) {
            t.last_active_ms = now_ms;
        }
        previous
    }

    /// Fecha uma aba. Devolve a próxima aba a ativar, se a fechada era a ativa do seu espaço.
    pub fn close_tab(&mut self, id: TabId, now_ms: u64) -> Option<TabId> {
        let idx = self.index_of(id)?;
        let ws = self.tabs[idx].data.workspace;
        let order = self.tabs_in(ws);
        let pos = order.iter().position(|t| *t == id)?;
        let was_active = self.workspace(ws).and_then(|w| w.active_tab) == Some(id);

        let tab = self.tabs.remove(idx);
        if !tab.data.url.is_empty() {
            self.closed.push(TabData { at: Some(idx), ..tab.data });
            self.closed_now = (self.closed_now + 1).min(MAX_CLOSED);
            if self.closed.len() > MAX_CLOSED {
                self.closed.remove(0);
            }
        }

        if !was_active {
            return None;
        }
        // Vizinha da direita; se não houver, a da esquerda.
        let next = order.get(pos + 1).or_else(|| pos.checked_sub(1).and_then(|p| order.get(p))).copied();
        match next {
            Some(n) => {
                if let Some(w) = self.workspace_mut(ws) {
                    w.active_tab = Some(n);
                }
                if let Some(t) = self.tab_mut(n) {
                    t.last_active_ms = now_ms;
                }
            }
            None => {
                if let Some(w) = self.workspace_mut(ws) {
                    w.active_tab = None;
                }
            }
        }
        next
    }

    /// Reabre a última aba fechada (no espaço e no lugar originais, se ainda existirem).
    pub fn reopen_closed(&mut self, now_ms: u64) -> Option<TabId> {
        let mut data = self.closed.pop()?;
        self.closed_now = self.closed_now.saturating_sub(1);
        if self.workspace(data.workspace).is_none() {
            data.workspace = self.active_workspace;
        }
        data.id = self.alloc_id();
        let id = data.id;
        let pos = data.at.take().unwrap_or(usize::MAX).min(self.tabs.len());
        self.tabs.insert(pos, Tab::new(data, now_ms));
        self.activate(id, now_ms);
        Some(id)
    }

    /// Próxima/anterior aba do espaço ativo (circular). `delta` = +1 ou -1.
    pub fn cycle(&self, delta: i64) -> Option<TabId> {
        let order = self.tabs_in(self.active_workspace);
        if order.is_empty() {
            return None;
        }
        let current = self.active_tab().and_then(|a| order.iter().position(|t| *t == a)).unwrap_or(0) as i64;
        let n = order.len() as i64;
        Some(order[((current + delta).rem_euclid(n)) as usize])
    }

    /// N-ésima aba (1-based) do espaço ativo; 9 = última, como nos browsers comuns.
    pub fn nth(&self, n: usize) -> Option<TabId> {
        let order = self.tabs_in(self.active_workspace);
        if n == 9 {
            return order.last().copied();
        }
        order.get(n.checked_sub(1)?).copied()
    }

    pub fn set_pinned(&mut self, id: TabId, pinned: bool) {
        if let Some(t) = self.tab_mut(id) {
            t.data.pinned = pinned;
        }
    }

    /// Move a aba para ficar antes de `before` (ou para o fim do espaço, se `None`).
    pub fn move_tab(&mut self, id: TabId, before: Option<TabId>) {
        if Some(id) == before {
            return;
        }
        let Some(idx) = self.index_of(id) else { return };
        let tab = self.tabs.remove(idx);
        let pos = before.and_then(|b| self.index_of(b)).unwrap_or(self.tabs.len());
        self.tabs.insert(pos, tab);
    }

    /// Troca a aba de lugar com a vizinha (-1 = esquerda, +1 = direita), sem misturar fixadas e comuns.
    pub fn shift_tab(&mut self, id: TabId, delta: i64) {
        let Some(me) = self.tab(id).map(|t| t.data.clone()) else { return };
        let order = self.tabs_in(me.workspace);
        let Some(pos) = order.iter().position(|t| *t == id) else { return };
        let Some(other) = usize::try_from(pos as i64 + delta.signum()).ok().and_then(|p| order.get(p)).copied() else { return };
        if self.tab(other).is_some_and(|t| t.data.pinned != me.pinned) {
            return;
        }
        if delta < 0 {
            self.move_tab(id, Some(other));
        } else {
            self.move_tab(other, Some(id));
        }
    }

    /// Move a aba para outro espaço. Devolve a nova aba ativa do espaço de origem, se mudou.
    pub fn move_to_workspace(&mut self, id: TabId, ws: WorkspaceId, now_ms: u64) -> Option<TabId> {
        self.workspace(ws)?;
        let from = self.tab(id)?.data.workspace;
        if from == ws {
            return None;
        }
        let order = self.tabs_in(from);
        let pos = order.iter().position(|t| *t == id)?;
        let was_active = self.workspace(from).and_then(|w| w.active_tab) == Some(id);
        self.tab_mut(id)?.data.workspace = ws;
        if let Some(w) = self.workspace_mut(ws) {
            if w.active_tab.is_none() {
                w.active_tab = Some(id);
            }
        }
        if !was_active {
            return None;
        }
        let next = order
            .iter()
            .copied()
            .filter(|t| *t != id)
            .nth(pos.min(order.len().saturating_sub(2)));
        if let Some(w) = self.workspace_mut(from) {
            w.active_tab = next;
        }
        if let Some(t) = next.and_then(|n| self.tab_mut(n)) {
            t.last_active_ms = now_ms;
        }
        next
    }

    // ---------- espaços ----------

    #[cfg(test)]
    pub fn create_workspace(&mut self, name: &str, icon: &str) -> WorkspaceId {
        self.create_workspace_with(name, icon, false, false)
    }

    pub fn create_workspace_with(&mut self, name: &str, icon: &str, isolated: bool, private: bool) -> WorkspaceId {
        let id = self.alloc_id();
        let name = if name.trim().is_empty() { format!("Espaço {}", self.workspaces.len() + 1) } else { name.trim().to_string() };
        let icon = if icon.trim().is_empty() { "sparkles".to_string() } else { normalize_icon(icon.trim()) };
        self.workspaces.push(Workspace { id, name, icon, active_tab: None, isolated: isolated || private, private });
        id
    }

    /// A aba pertence a um espaço privado?
    pub fn is_private(&self, tab: TabId) -> bool {
        self.tab(tab).and_then(|t| self.workspace(t.data.workspace)).is_some_and(|w| w.private)
    }

    pub fn rename_workspace(&mut self, id: WorkspaceId, name: &str, icon: &str) {
        if let Some(w) = self.workspace_mut(id) {
            if !name.trim().is_empty() {
                w.name = name.trim().to_string();
            }
            if !icon.trim().is_empty() {
                w.icon = normalize_icon(icon.trim());
            }
        }
    }

    /// Remove um espaço; as abas dele vão para o primeiro espaço restante
    /// (nada é fechado sem o usuário pedir). O último espaço não pode ser removido.
    pub fn delete_workspace(&mut self, id: WorkspaceId) -> bool {
        if self.workspaces.len() <= 1 || self.workspace(id).is_none() {
            return false;
        }
        let private = self.workspace(id).is_some_and(|w| w.private);
        self.workspaces.retain(|w| w.id != id);
        let target = self.workspaces[0].id;
        if private {
            // Espaço privado: fechar é esquecer (nada vai para "reabrir aba fechada").
            self.tabs.retain(|t| t.data.workspace != id);
            let before = self.closed.len();
            self.closed.retain(|t| t.workspace != id);
            // As privadas não vão para o disco: todas são desta vez.
            self.closed_now = self.closed_now.saturating_sub(before - self.closed.len());
        }
        for t in self.tabs.iter_mut().filter(|t| t.data.workspace == id) {
            t.data.workspace = target;
        }
        let first = self.tabs.iter().find(|t| t.data.workspace == target).map(|t| t.data.id);
        if let Some(w) = self.workspace_mut(target) {
            if w.active_tab.is_none() {
                w.active_tab = first;
            }
        }
        if self.active_workspace == id {
            self.active_workspace = target;
        }
        true
    }

    /// Troca de espaço. Devolve (aba ativa anterior, nova aba ativa).
    pub fn switch_workspace(&mut self, ws: WorkspaceId, now_ms: u64) -> (Option<TabId>, Option<TabId>) {
        let previous = self.active_tab();
        if self.workspace(ws).is_none() {
            return (previous, previous);
        }
        if let Some(p) = previous.and_then(|p| self.tab_mut(p)) {
            p.last_active_ms = now_ms;
        }
        self.active_workspace = ws;
        let next = self.active_tab().or_else(|| self.tabs_in(ws).first().copied());
        if let Some(n) = next {
            self.activate(n, now_ms);
        }
        (previous, next)
    }

    // ---------- persistência ----------

    pub fn to_session(&self, shield: Option<shield::ShieldSettings>) -> SessionFile {
        // Espaços privados nunca vão para o disco.
        let private: std::collections::HashSet<WorkspaceId> = self.workspaces.iter().filter(|w| w.private).map(|w| w.id).collect();
        let workspaces: Vec<Workspace> = self.workspaces.iter().filter(|w| !w.private).cloned().collect();
        let active_workspace = if private.contains(&self.active_workspace) {
            workspaces.first().map_or(1, |w| w.id)
        } else {
            self.active_workspace
        };
        SessionFile {
            version: 1,
            next_id: self.next_id,
            workspaces,
            active_workspace,
            tabs: self.tabs.iter().filter(|t| !private.contains(&t.data.workspace)).map(|t| t.data.clone()).collect(),
            closed: self.closed.iter().filter(|t| !private.contains(&t.workspace)).cloned().collect(),
            sidebar_collapsed: self.sidebar_collapsed,
            shield,
            clean: true,
            asking: false,
        }
    }

    /// Traz de volta as abas de uma sessão anterior, dormindo, sem mexer nas que já estão
    /// abertas. Devolve a que deve aparecer: a que estava ativa naquela sessão.
    pub fn restore(&mut self, s: SessionFile, now_ms: u64) -> Option<TabId> {
        let was_active = s.workspaces.iter().find(|w| w.id == s.active_workspace).and_then(|w| w.active_tab);
        let mut show = None;
        for mut data in s.tabs.into_iter().filter(|t| !t.pinned && !t.url.is_empty()) {
            let old = data.id;
            if self.workspace(data.workspace).is_none() {
                data.workspace = self.active_workspace;
            }
            if !data.favicon.as_deref().is_some_and(|f| f.starts_with("data:image/")) {
                data.favicon = None;
            }
            data.id = self.alloc_id();
            if show.is_none() || Some(old) == was_active {
                show = Some(data.id);
            }
            self.tabs.push(Tab::new(data, now_ms));
        }
        show
    }

    /// Restaura uma sessão. Todas as abas voltam descartadas (restauração preguiçosa:
    /// só carregam quando forem abertas), com dados inconsistentes corrigidos.
    pub fn from_session(s: SessionFile, now_ms: u64) -> Self {
        let mut m = Model::new();
        if !s.workspaces.is_empty() {
            m.workspaces = s.workspaces;
        }
        for w in m.workspaces.iter_mut() {
            w.icon = normalize_icon(&w.icon);
        }
        let max_id = s
            .tabs
            .iter()
            .map(|t| t.id)
            .chain(m.workspaces.iter().map(|w| w.id))
            .max()
            .unwrap_or(1);
        m.next_id = s.next_id.max(max_id + 1);
        let first_ws = m.workspaces[0].id;
        let mut seen = std::collections::HashSet::new();
        for mut data in s.tabs {
            if !seen.insert(data.id) {
                continue;
            }
            if m.workspace(data.workspace).is_none() {
                data.workspace = first_ws;
            }
            // Só imagens embutidas: a interface nunca busca favicons na rede.
            if !data.favicon.as_deref().is_some_and(|f| f.starts_with("data:image/")) {
                data.favicon = None;
            }
            m.tabs.push(Tab::new(data, now_ms));
        }
        let ids: Vec<_> = m.tabs.iter().map(|t| (t.data.id, t.data.workspace)).collect();
        for w in m.workspaces.iter_mut() {
            if !w.active_tab.is_some_and(|a| ids.iter().any(|(id, ws)| *id == a && *ws == w.id)) {
                w.active_tab = ids.iter().find(|(_, ws)| *ws == w.id).map(|(id, _)| *id);
            }
        }
        m.active_workspace = if m.workspace(s.active_workspace).is_some() { s.active_workspace } else { first_ws };
        m.closed = s.closed;
        for t in m.closed.iter_mut() {
            t.at = None; // o lugar era entre as abas daquela vez
        }
        m.sidebar_collapsed = s.sidebar_collapsed;
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model_with(n: usize) -> (Model, Vec<TabId>) {
        let mut m = Model::new();
        let ids = (0..n).map(|i| m.open_tab(&format!("https://site{i}.com/"), None, true, i as u64)).collect();
        (m, ids)
    }

    #[test]
    fn restore_brings_back_tabs_without_touching_open_ones() {
        let (mut before, ids) = model_with(3);
        before.set_pinned(ids[0], true);
        before.activate(ids[1], 5);
        before.open_tab("", None, false, 6);
        let file = before.to_session(None);
        // Abriu de novo só com a fixada e uma Nova aba.
        let mut s = file.clone();
        s.tabs.retain(|t| t.pinned);
        let mut now = Model::from_session(s, 0);
        let empty = now.open_tab("", None, true, 1);
        let show = now.restore(file, 2).unwrap();
        assert_eq!(now.tab(show).unwrap().data.url, "https://site1.com/");
        assert_eq!(now.tabs.len(), 4, "fixada + Nova aba + duas restauradas");
        assert!(now.tab(empty).is_some());
        let mut all: Vec<_> = now.tabs.iter().map(|t| t.data.id).collect();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), 4);
    }

    #[test]
    fn open_inserts_after_and_activates() {
        let (mut m, ids) = model_with(3);
        assert_eq!(m.active_tab(), Some(ids[2]));
        let x = m.open_tab("https://x.com/", Some(ids[0]), false, 10);
        assert_eq!(m.tabs_in(1), vec![ids[0], x, ids[1], ids[2]]);
        assert_eq!(m.active_tab(), Some(ids[2]));
        assert_eq!(m.tab(x).unwrap().state, TabState::Discarded);
    }

    #[test]
    fn closing_active_picks_right_then_left_neighbor() {
        let (mut m, ids) = model_with(3);
        m.activate(ids[1], 5);
        assert_eq!(m.close_tab(ids[1], 6), Some(ids[2]));
        assert_eq!(m.active_tab(), Some(ids[2]));
        assert_eq!(m.close_tab(ids[2], 7), Some(ids[0]));
        assert_eq!(m.close_tab(ids[0], 8), None);
        assert_eq!(m.active_tab(), None);
        assert_eq!(m.closed.len(), 3);
    }

    #[test]
    fn closing_background_tab_keeps_active() {
        let (mut m, ids) = model_with(3);
        assert_eq!(m.close_tab(ids[0], 9), None);
        assert_eq!(m.active_tab(), Some(ids[2]));
    }

    #[test]
    fn reopen_restores_last_closed_with_new_id() {
        let (mut m, ids) = model_with(2);
        m.close_tab(ids[0], 3);
        let r = m.reopen_closed(4).unwrap();
        assert_ne!(r, ids[0]);
        assert_eq!(m.tab(r).unwrap().data.url, "https://site0.com/");
        assert_eq!(m.active_tab(), Some(r));
        assert!(m.reopen_closed(5).is_none());
    }

    #[test]
    fn reopened_tab_returns_to_its_place() {
        let (mut m, ids) = model_with(3);
        m.close_tab(ids[1], 1);
        assert_eq!(m.closed_now, 1);
        let back = m.reopen_closed(2).unwrap();
        assert_eq!(m.tabs_in(1), vec![ids[0], back, ids[2]]);
        assert_eq!(m.closed_now, 0);
        // As fechadas em outra sessão não contam como "desta vez".
        m.close_tab(back, 3);
        let mut again = Model::from_session(m.to_session(None), 0);
        assert_eq!((again.closed.len(), again.closed_now), (1, 0));
        again.reopen_closed(1).unwrap();
        assert_eq!(again.closed_now, 0);
    }

    #[test]
    fn shift_tab_swaps_with_neighbor() {
        let (mut m, ids) = model_with(3);
        m.shift_tab(ids[0], 1);
        assert_eq!(m.tabs_in(1), vec![ids[1], ids[0], ids[2]]);
        m.shift_tab(ids[0], 1);
        m.shift_tab(ids[0], 1); // já é a última
        assert_eq!(m.tabs_in(1), vec![ids[1], ids[2], ids[0]]);
        m.shift_tab(ids[0], -1);
        assert_eq!(m.tabs_in(1), vec![ids[1], ids[0], ids[2]]);
        m.set_pinned(ids[1], true);
        m.shift_tab(ids[0], -1); // não entra no meio das fixadas
        assert_eq!(m.tabs_in(1), vec![ids[1], ids[0], ids[2]]);
    }

    #[test]
    fn closed_stack_is_bounded() {
        let (mut m, ids) = model_with(MAX_CLOSED + 5);
        for id in ids {
            m.close_tab(id, 100);
        }
        assert_eq!((m.closed.len(), m.closed_now), (MAX_CLOSED, MAX_CLOSED));
    }

    #[test]
    fn pinned_tabs_come_first_and_cycle_wraps() {
        let (mut m, ids) = model_with(3);
        m.set_pinned(ids[2], true);
        assert_eq!(m.tabs_in(1), vec![ids[2], ids[0], ids[1]]);
        m.activate(ids[1], 10);
        assert_eq!(m.cycle(1), Some(ids[2]));
        assert_eq!(m.cycle(-1), Some(ids[0]));
        assert_eq!(m.nth(1), Some(ids[2]));
        assert_eq!(m.nth(9), Some(ids[1]));
        assert_eq!(m.nth(0), None);
    }

    #[test]
    fn move_tab_reorders() {
        let (mut m, ids) = model_with(3);
        m.move_tab(ids[2], Some(ids[0]));
        assert_eq!(m.tabs_in(1), vec![ids[2], ids[0], ids[1]]);
        m.move_tab(ids[2], None);
        assert_eq!(m.tabs_in(1), vec![ids[0], ids[1], ids[2]]);
    }

    #[test]
    fn workspaces_keep_their_own_active_tab() {
        let (mut m, ids) = model_with(2);
        let work = m.create_workspace("Trabalho", "💼");
        let (prev, next) = m.switch_workspace(work, 20);
        assert_eq!(prev, Some(ids[1]));
        assert_eq!(next, None);
        let w1 = m.open_tab("https://trabalho.com/", None, true, 21);
        assert_eq!(m.tab(w1).unwrap().data.workspace, work);
        let (_, back) = m.switch_workspace(1, 22);
        assert_eq!(back, Some(ids[1]));
        // Ativar uma aba de outro espaço troca de espaço.
        m.activate(w1, 23);
        assert_eq!(m.active_workspace, work);
    }

    #[test]
    fn move_to_workspace_updates_both_sides() {
        let (mut m, ids) = model_with(3);
        let work = m.create_workspace("", "");
        assert_eq!(m.workspace(work).unwrap().name, "Espaço 2");
        let next = m.move_to_workspace(ids[2], work, 30);
        assert_eq!(next, Some(ids[1]));
        assert_eq!(m.active_tab(), Some(ids[1]));
        assert_eq!(m.workspace(work).unwrap().active_tab, Some(ids[2]));
        assert_eq!(m.tabs_in(work), vec![ids[2]]);
    }

    #[test]
    fn deleting_workspace_moves_tabs_instead_of_closing() {
        let (mut m, ids) = model_with(1);
        assert!(!m.delete_workspace(1), "não remove o último espaço");
        let work = m.create_workspace("Trabalho", "💼");
        m.switch_workspace(work, 1);
        let w1 = m.open_tab("https://t.com/", None, true, 2);
        assert!(m.delete_workspace(work));
        assert_eq!(m.active_workspace, 1);
        assert_eq!(m.tabs_in(1), vec![ids[0], w1]);
        assert!(m.closed.is_empty());
    }

    #[test]
    fn private_spaces_are_never_saved_and_forget_on_delete() {
        let (mut m, ids) = model_with(1);
        let p = m.create_workspace_with("Privado", "🕶️", false, true);
        assert!(m.workspace(p).unwrap().isolated, "privado implica isolado");
        assert_eq!(m.workspace(p).unwrap().profile(), Some((format!("private-{p}"), true)));
        m.switch_workspace(p, 1);
        let secret = m.open_tab("https://segredo.com/", None, true, 2);
        assert!(m.is_private(secret) && !m.is_private(ids[0]));
        let s = m.to_session(None);
        assert!(s.workspaces.iter().all(|w| !w.private));
        assert!(s.tabs.iter().all(|t| t.url != "https://segredo.com/"));
        assert_eq!(s.active_workspace, 1);
        m.close_tab(secret, 3);
        assert!(m.to_session(None).closed.is_empty());
        let s2 = m.open_tab("https://segredo2.com/", None, true, 4);
        assert!(m.delete_workspace(p));
        assert!(m.tab(s2).is_none(), "abas privadas são fechadas, não movidas");
        assert!(m.closed.iter().all(|t| t.workspace != p));
        let iso = m.create_workspace_with("Trabalho", "💼", true, false);
        assert_eq!(m.workspace(iso).unwrap().profile(), Some((format!("space-{iso}"), false)));
        assert_eq!(m.workspace(1).unwrap().profile(), None);
    }

    #[test]
    fn workspace_icons_are_lucide_names() {
        assert_eq!(normalize_icon("💼"), "briefcase");
        assert_eq!(normalize_icon("✈️"), "plane");
        assert_eq!(normalize_icon("gamepad-2"), "gamepad-2");
        assert_eq!(normalize_icon("🦄"), "layers");
        assert_eq!(normalize_icon("<svg onload=x>"), "layers", "só nomes simples passam");
        let mut m = Model::new();
        assert_eq!(m.workspaces[0].icon, "house");
        let w = m.create_workspace_with("x", "", false, false);
        assert_eq!(m.workspace(w).unwrap().icon, "sparkles");
        let mut s = m.to_session(None);
        s.workspaces[0].icon = "🏠".into();
        assert_eq!(Model::from_session(s, 0).workspaces[0].icon, "house");
    }

    #[test]
    fn session_roundtrip_and_repair() {
        let (mut m, ids) = model_with(3);
        let work = m.create_workspace("Trabalho", "💼");
        m.move_to_workspace(ids[0], work, 5);
        m.set_pinned(ids[1], true);
        let json = serde_json::to_string(&m.to_session(None)).unwrap();
        let mut s: SessionFile = serde_json::from_str(&json).unwrap();

        let restored = Model::from_session(s.clone(), 99);
        assert_eq!(restored.tabs_in(1), m.tabs_in(1));
        assert_eq!(restored.active_tab(), m.active_tab());
        assert!(restored.tabs.iter().all(|t| t.state == TabState::Discarded));
        assert!(restored.tab(ids[1]).unwrap().data.pinned);

        // Dados corrompidos: espaço inexistente, id duplicado, next_id baixo.
        s.tabs[1].workspace = 999;
        s.tabs.push(s.tabs[0].clone());
        s.next_id = 0;
        s.active_workspace = 12345;
        s.workspaces[0].active_tab = Some(424242);
        s.tabs[0].favicon = Some("https://rastreador.exemplo/f.ico".into());
        s.tabs[2].favicon = Some("data:image/png;base64,AAAA".into());
        let mut r = Model::from_session(s, 0);
        assert_eq!(r.tabs.len(), 3);
        assert_eq!(r.active_workspace, 1);
        assert!(r.active_tab().is_some());
        let new_id = r.open_tab("https://n.com/", None, false, 0);
        assert!(new_id > *ids.iter().max().unwrap() && new_id > work);
        assert!(r.tabs.iter().all(|t| t.data.favicon.as_deref().is_none_or(|f| f.starts_with("data:image/"))));
        assert_eq!(r.tabs.iter().filter(|t| t.data.favicon.is_some()).count(), 1);
    }
}
