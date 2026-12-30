//! # tab-policy
//!
//! Motor de políticas de ciclo de vida das abas do Pluma.
//!
//! É código puro (sem E/S, sem relógio, sem dependência do motor web): recebe uma
//! fotografia das abas e da memória do sistema e devolve as ações recomendadas.
//! Isso permite testá-lo isoladamente e reutilizá-lo tanto no protótipo (WebView2)
//! quanto no fork do Chromium (via FFI, ligado ao Performance Manager).
//!
//! Ciclo de vida:
//!
//! ```text
//! Ativa → Segundo plano → Congelada → Descartada
//! ```
//!
//! * **Congelar** mantém o estado da página em memória, mas para a execução de JS.
//!   Voltar é instantâneo.
//! * **Descartar** libera toda a memória da aba; ao voltar, a página é recarregada.
//!   Por isso há proteções rígidas: nunca descartamos uma aba que perderia dados
//!   do usuário ou interromperia algo em andamento.
//!
//! Foco do produto: PCs fracos. Os limiares são agressivos em máquinas com pouca
//! RAM e relaxam sozinhos em máquinas maiores ([`PolicyConfig::for_total_ram`]).

use std::cmp::Ordering;
use std::collections::HashSet;

/// 1 MiB em bytes.
pub const MIB: u64 = 1024 * 1024;
/// 1 GiB em bytes.
pub const GIB: u64 = 1024 * MIB;

const SECOND_MS: u64 = 1_000;
const MINUTE_MS: u64 = 60 * SECOND_MS;

/// Identificador estável de uma aba.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TabId(pub u64);

/// Estado de ciclo de vida de uma aba.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TabState {
    /// Visível para o usuário. Nunca é tocada pela política.
    Active,
    /// Viva, mas oculta. O motor já limita timers de abas ocultas.
    Background,
    /// Execução suspensa; estado preservado em memória.
    Frozen,
    /// Memória liberada; só restam URL, título e (opcionalmente) um snapshot.
    Discarded,
}

impl TabState {
    /// A aba ainda ocupa um processo/memória do motor?
    pub fn is_live(self) -> bool {
        !matches!(self, TabState::Discarded)
    }
}

/// Sinais que protegem uma aba contra congelamento/descarte.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Protections {
    /// Tocando áudio.
    pub audible: bool,
    /// Usando câmera, microfone ou compartilhando tela.
    pub capturing_media: bool,
    /// Download ou upload em andamento.
    pub downloading: bool,
    /// Formulário alterado ou página com `beforeunload` (dados não salvos).
    pub unsaved_input: bool,
    /// DevTools aberto na aba.
    pub devtools_open: bool,
    /// Aba fixada pelo usuário (proteção "suave": só cede sob pressão crítica).
    pub pinned: bool,
    /// O usuário pediu explicitamente para esta aba nunca dormir.
    pub keep_awake: bool,
    /// Conexão direta aberta com o site (WebSocket): congelar faria o servidor derrubar a sessão.
    pub connected: bool,
}

impl Protections {
    /// Proteções que impedem congelar (a página precisa continuar executando).
    pub fn blocks_freeze(&self) -> bool {
        self.audible
            || self.capturing_media
            || self.downloading
            || self.devtools_open
            || self.keep_awake
            || self.connected
    }

    /// Proteções que impedem descartar em **qualquer** situação, inclusive sob
    /// pressão crítica de memória: descartar perderia dados ou interromperia algo.
    pub fn blocks_discard(&self) -> bool {
        self.audible
            || self.capturing_media
            || self.downloading
            || self.unsaved_input
            || self.devtools_open
            || self.keep_awake
    }
}

/// Fotografia de uma aba no instante da avaliação.
#[derive(Debug, Clone, PartialEq)]
pub struct TabInfo {
    pub id: TabId,
    pub state: TabState,
    /// Instante (ms, relógio monotônico) em que a aba foi vista ativa pela última vez.
    pub last_active_ms: u64,
    pub protections: Protections,
    /// Memória privada estimada da aba, se o motor souber informar.
    pub memory_bytes: Option<u64>,
    /// A aba pertence ao espaço (workspace) que o usuário está vendo agora?
    pub in_active_workspace: bool,
}

impl TabInfo {
    /// Cria uma aba em segundo plano, no espaço ativo, sem proteções.
    pub fn background(id: u64, last_active_ms: u64) -> Self {
        TabInfo {
            id: TabId(id),
            state: TabState::Background,
            last_active_ms,
            protections: Protections::default(),
            memory_bytes: None,
            in_active_workspace: true,
        }
    }
}

/// Memória física do sistema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemMemory {
    pub total_bytes: u64,
    pub available_bytes: u64,
}

impl SystemMemory {
    /// Percentual de RAM em uso (0–100).
    pub fn load_percent(&self) -> u8 {
        if self.total_bytes == 0 {
            return 0;
        }
        let used = self.total_bytes.saturating_sub(self.available_bytes);
        ((used as u128 * 100) / self.total_bytes as u128).min(100) as u8
    }
}

/// Nível de pressão de memória do sistema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MemoryPressure {
    Normal,
    Moderate,
    High,
    Critical,
}

/// Perfil do dispositivo, derivado da RAM total.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeviceProfile {
    /// Até 4 GiB.
    Low,
    /// Até 8 GiB.
    Medium,
    /// Até 16 GiB.
    High,
    /// Mais de 16 GiB.
    Ultra,
}

impl DeviceProfile {
    pub fn for_total_ram(total_bytes: u64) -> Self {
        // Pequena folga: o SO costuma reportar um pouco menos que o nominal
        // (ex.: 16 GiB aparecem como 15,9 GiB).
        let gib = total_bytes as f64 / GIB as f64;
        if gib <= 4.5 {
            DeviceProfile::Low
        } else if gib <= 8.5 {
            DeviceProfile::Medium
        } else if gib <= 16.5 {
            DeviceProfile::High
        } else {
            DeviceProfile::Ultra
        }
    }
}

/// Parâmetros da política.
#[derive(Debug, Clone, PartialEq)]
pub struct PolicyConfig {
    pub profile: DeviceProfile,
    /// Tempo em segundo plano até congelar.
    pub freeze_after_ms: u64,
    /// Tempo em segundo plano até descartar.
    pub discard_after_ms: u64,
    /// Máximo de abas vivas (não descartadas), incluindo a ativa.
    pub max_live_tabs: usize,
    /// Percentual de uso de RAM a partir do qual a pressão é moderada/alta/crítica.
    pub moderate_load_pct: u8,
    pub high_load_pct: u8,
    pub critical_load_pct: u8,
    /// Quantas abas descartar por avaliação sob pressão alta/crítica.
    pub pressure_discards_high: usize,
    pub pressure_discards_critical: usize,
    /// Abas fixadas levam N vezes mais tempo para serem descartadas.
    pub pinned_discard_multiplier: u64,
    /// Carência mínima de inatividade antes de um descarte por pressão alta/crítica.
    /// Sem isso, quem alterna entre duas abas num PC já sem memória (por causa de
    /// outros programas) veria a página recarregar a cada troca.
    pub pressure_grace_high_ms: u64,
    pub pressure_grace_critical_ms: u64,
}

impl PolicyConfig {
    /// Configuração adaptativa: agressiva em PCs fracos, relaxada em PCs fortes.
    pub fn for_total_ram(total_bytes: u64) -> Self {
        let profile = DeviceProfile::for_total_ram(total_bytes);
        let (freeze_min, discard_min, max_live) = match profile {
            DeviceProfile::Low => (1, 10, 6),
            DeviceProfile::Medium => (3, 20, 12),
            DeviceProfile::High => (3, 30, 15),
            DeviceProfile::Ultra => (5, 60, 30),
        };
        PolicyConfig {
            profile,
            freeze_after_ms: freeze_min * MINUTE_MS,
            discard_after_ms: discard_min * MINUTE_MS,
            max_live_tabs: max_live,
            moderate_load_pct: 75,
            high_load_pct: 85,
            critical_load_pct: 93,
            pressure_discards_high: 2,
            pressure_discards_critical: 6,
            pinned_discard_multiplier: 4,
            pressure_grace_high_ms: 2 * MINUTE_MS,
            pressure_grace_critical_ms: 30 * SECOND_MS,
        }
    }

    /// Versão com todos os tempos divididos por `factor` (para testes manuais/QA:
    /// ver o ciclo completo em segundos em vez de minutos).
    pub fn accelerated(mut self, factor: u64) -> Self {
        let f = factor.max(1);
        self.freeze_after_ms /= f;
        self.discard_after_ms /= f;
        self.pressure_grace_high_ms /= f;
        self.pressure_grace_critical_ms /= f;
        self
    }

    /// Classifica a pressão de memória atual.
    pub fn pressure(&self, sys: &SystemMemory) -> MemoryPressure {
        let load = sys.load_percent();
        if load >= self.critical_load_pct {
            MemoryPressure::Critical
        } else if load >= self.high_load_pct {
            MemoryPressure::High
        } else if load >= self.moderate_load_pct {
            MemoryPressure::Moderate
        } else {
            MemoryPressure::Normal
        }
    }

    /// Divisor aplicado aos tempos conforme a pressão.
    fn timer_divisor(pressure: MemoryPressure) -> u64 {
        match pressure {
            MemoryPressure::Normal => 1,
            MemoryPressure::Moderate => 2,
            MemoryPressure::High | MemoryPressure::Critical => 4,
        }
    }
}

/// Por que uma aba foi descartada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiscardReason {
    /// Ficou inativa além do limite.
    Inactive,
    /// Havia mais abas vivas que o limite do perfil.
    TooManyLiveTabs,
    /// O sistema está com pouca memória.
    MemoryPressure(MemoryPressure),
}

/// Ação recomendada pela política.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Freeze(TabId),
    Discard { id: TabId, reason: DiscardReason },
}

impl Action {
    pub fn tab(&self) -> TabId {
        match *self {
            Action::Freeze(id) => id,
            Action::Discard { id, .. } => id,
        }
    }
}

/// Resultado de uma avaliação.
#[derive(Debug, Clone, PartialEq)]
pub struct Evaluation {
    pub pressure: MemoryPressure,
    /// Ações em ordem determinística: descartes primeiro, depois congelamentos.
    pub actions: Vec<Action>,
}

/// Pontuação de "quanto vale a pena descartar" (maior = descartar antes).
fn discard_score(tab: &TabInfo, now_ms: u64) -> f64 {
    let inactive = now_ms.saturating_sub(tab.last_active_ms) as f64;
    let mem_factor = 1.0 + tab.memory_bytes.map_or(0.0, |b| b as f64 / (256 * MIB) as f64);
    let workspace_factor = if tab.in_active_workspace { 1.0 } else { 2.0 };
    let pinned_factor = if tab.protections.pinned { 0.25 } else { 1.0 };
    // +1 para que abas recém-desativadas ainda sejam ordenadas pela memória.
    (inactive + 1.0) * mem_factor * workspace_factor * pinned_factor
}

fn by_score_desc(now_ms: u64) -> impl Fn(&&TabInfo, &&TabInfo) -> Ordering {
    move |a, b| {
        discard_score(b, now_ms)
            .partial_cmp(&discard_score(a, now_ms))
            .unwrap_or(Ordering::Equal)
            .then(a.id.cmp(&b.id))
    }
}

/// Avalia as abas e recomenda ações.
///
/// `now_ms` deve vir do mesmo relógio monotônico usado em `last_active_ms`.
pub fn evaluate(cfg: &PolicyConfig, sys: &SystemMemory, now_ms: u64, tabs: &[TabInfo]) -> Evaluation {
    let pressure = cfg.pressure(sys);
    let div = PolicyConfig::timer_divisor(pressure);
    let freeze_after = cfg.freeze_after_ms / div;
    let discard_after = cfg.discard_after_ms / div;

    let mut discards: Vec<Action> = Vec::new();
    let mut discarded: HashSet<TabId> = HashSet::new();
    let mut freezes: Vec<Action> = Vec::new();

    // 1) Regras por tempo de inatividade.
    for tab in tabs {
        if !matches!(tab.state, TabState::Background | TabState::Frozen) {
            continue;
        }
        let inactive = now_ms.saturating_sub(tab.last_active_ms);
        let mut tab_discard_after = discard_after;
        if tab.protections.pinned || tab.protections.connected {
            tab_discard_after = tab_discard_after.saturating_mul(cfg.pinned_discard_multiplier);
        }
        if !tab.in_active_workspace {
            tab_discard_after /= 2;
        }

        if !tab.protections.blocks_discard() && inactive >= tab_discard_after {
            discards.push(Action::Discard { id: tab.id, reason: DiscardReason::Inactive });
            discarded.insert(tab.id);
        } else if tab.state == TabState::Background
            && !tab.protections.blocks_freeze()
            && inactive >= freeze_after
        {
            freezes.push(Action::Freeze(tab.id));
        }
    }

    // Candidatas a descarte forçado (limite de abas ou pressão), da melhor para a pior.
    let candidates = |allow_pinned: bool, discarded: &HashSet<TabId>| -> Vec<&TabInfo> {
        let mut c: Vec<&TabInfo> = tabs
            .iter()
            .filter(|t| matches!(t.state, TabState::Background | TabState::Frozen))
            .filter(|t| !t.protections.blocks_discard())
            .filter(|t| allow_pinned || !t.protections.pinned)
            // Sessão aberta: só cede em pressão crítica e depois do tempo normal inteiro parada.
            .filter(|t| !t.protections.connected || (allow_pinned && now_ms.saturating_sub(t.last_active_ms) >= cfg.discard_after_ms))
            .filter(|t| !discarded.contains(&t.id))
            .collect();
        c.sort_by(by_score_desc(now_ms));
        c
    };

    // 2) Limite de abas vivas.
    let live = tabs.iter().filter(|t| t.state.is_live()).count() - discarded.len();
    if live > cfg.max_live_tabs {
        let excess = live - cfg.max_live_tabs;
        for tab in candidates(false, &discarded).into_iter().take(excess) {
            discards.push(Action::Discard { id: tab.id, reason: DiscardReason::TooManyLiveTabs });
            discarded.insert(tab.id);
        }
    }

    // 3) Pressão de memória (respeitando a carência mínima de inatividade).
    let (budget, allow_pinned, grace) = match pressure {
        MemoryPressure::High => (cfg.pressure_discards_high, false, cfg.pressure_grace_high_ms),
        MemoryPressure::Critical => (cfg.pressure_discards_critical, true, cfg.pressure_grace_critical_ms),
        _ => (0, false, 0),
    };
    if budget > 0 {
        let eligible = candidates(allow_pinned, &discarded)
            .into_iter()
            .filter(|t| now_ms.saturating_sub(t.last_active_ms) >= grace);
        for tab in eligible.take(budget) {
            discards.push(Action::Discard { id: tab.id, reason: DiscardReason::MemoryPressure(pressure) });
            discarded.insert(tab.id);
        }
    }

    // Não congela o que vai ser descartado.
    freezes.retain(|a| !discarded.contains(&a.tab()));

    let mut actions = discards;
    actions.extend(freezes);
    Evaluation { pressure, actions }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GB8: u64 = 8 * GIB;

    fn idle_system(total: u64) -> SystemMemory {
        SystemMemory { total_bytes: total, available_bytes: total / 2 }
    }

    fn sys_at_load(total: u64, load_pct: u64) -> SystemMemory {
        SystemMemory { total_bytes: total, available_bytes: total * (100 - load_pct) / 100 }
    }

    fn active(id: u64, now: u64) -> TabInfo {
        TabInfo { state: TabState::Active, ..TabInfo::background(id, now) }
    }

    #[test]
    fn profiles_follow_total_ram() {
        assert_eq!(DeviceProfile::for_total_ram(4 * GIB), DeviceProfile::Low);
        assert_eq!(DeviceProfile::for_total_ram(8 * GIB), DeviceProfile::Medium);
        // 16 GiB reportados como 15,9 GiB continuam "High".
        assert_eq!(DeviceProfile::for_total_ram(16 * GIB - 100 * MIB), DeviceProfile::High);
        assert_eq!(DeviceProfile::for_total_ram(32 * GIB), DeviceProfile::Ultra);
    }

    #[test]
    fn weaker_machines_get_more_aggressive_limits() {
        let low = PolicyConfig::for_total_ram(4 * GIB);
        let ultra = PolicyConfig::for_total_ram(64 * GIB);
        assert!(low.freeze_after_ms < ultra.freeze_after_ms);
        assert!(low.discard_after_ms < ultra.discard_after_ms);
        assert!(low.max_live_tabs < ultra.max_live_tabs);
    }

    #[test]
    fn load_percent_is_bounded() {
        assert_eq!(SystemMemory { total_bytes: 0, available_bytes: 0 }.load_percent(), 0);
        assert_eq!(SystemMemory { total_bytes: 100, available_bytes: 200 }.load_percent(), 0);
        assert_eq!(SystemMemory { total_bytes: 100, available_bytes: 0 }.load_percent(), 100);
        assert_eq!(sys_at_load(GB8, 90).load_percent(), 90);
    }

    #[test]
    fn background_tab_freezes_after_threshold() {
        let cfg = PolicyConfig::for_total_ram(GB8);
        let now = cfg.freeze_after_ms + 10;
        let tabs = [active(1, now), TabInfo::background(2, 10)];
        let ev = evaluate(&cfg, &idle_system(GB8), now, &tabs);
        assert_eq!(ev.actions, vec![Action::Freeze(TabId(2))]);

        // Um milissegundo antes, nada acontece.
        let ev = evaluate(&cfg, &idle_system(GB8), now - 1, &tabs);
        assert!(ev.actions.is_empty());
    }

    #[test]
    fn active_tab_is_never_touched() {
        let cfg = PolicyConfig::for_total_ram(4 * GIB);
        let tabs = [TabInfo { state: TabState::Active, ..TabInfo::background(1, 0) }];
        let ev = evaluate(&cfg, &sys_at_load(4 * GIB, 99), 10 * 60 * MINUTE_MS, &tabs);
        assert!(ev.actions.is_empty());
    }

    #[test]
    fn audible_tab_is_not_frozen_nor_discarded() {
        let cfg = PolicyConfig::for_total_ram(GB8);
        let mut tab = TabInfo::background(2, 0);
        tab.protections.audible = true;
        let ev = evaluate(&cfg, &sys_at_load(GB8, 99), cfg.discard_after_ms * 10, &[tab]);
        assert!(ev.actions.is_empty());
    }

    #[test]
    fn unsaved_input_can_freeze_but_never_discard() {
        let cfg = PolicyConfig::for_total_ram(GB8);
        let mut tab = TabInfo::background(2, 0);
        tab.protections.unsaved_input = true;
        let now = cfg.discard_after_ms * 10;
        let ev = evaluate(&cfg, &sys_at_load(GB8, 99), now, &[tab]);
        assert_eq!(ev.pressure, MemoryPressure::Critical);
        assert_eq!(ev.actions, vec![Action::Freeze(TabId(2))]);
    }

    #[test]
    fn inactive_tab_is_discarded_without_freeze_action() {
        let cfg = PolicyConfig::for_total_ram(GB8);
        let now = cfg.discard_after_ms;
        let tabs = [TabInfo::background(2, 0), TabInfo { state: TabState::Frozen, ..TabInfo::background(3, 0) }];
        let ev = evaluate(&cfg, &idle_system(GB8), now, &tabs);
        assert_eq!(
            ev.actions,
            vec![
                Action::Discard { id: TabId(2), reason: DiscardReason::Inactive },
                Action::Discard { id: TabId(3), reason: DiscardReason::Inactive },
            ]
        );
    }

    #[test]
    fn frozen_tab_is_not_frozen_again() {
        let cfg = PolicyConfig::for_total_ram(GB8);
        let tab = TabInfo { state: TabState::Frozen, ..TabInfo::background(2, 0) };
        let ev = evaluate(&cfg, &idle_system(GB8), cfg.freeze_after_ms * 2, &[tab]);
        assert!(ev.actions.is_empty());
    }

    #[test]
    fn pinned_tabs_take_longer_to_discard() {
        let cfg = PolicyConfig::for_total_ram(GB8);
        let mut pinned = TabInfo::background(2, 0);
        pinned.protections.pinned = true;
        pinned.state = TabState::Frozen;
        let ev = evaluate(&cfg, &idle_system(GB8), cfg.discard_after_ms, &[pinned.clone()]);
        assert!(ev.actions.is_empty());
        let later = cfg.discard_after_ms * cfg.pinned_discard_multiplier;
        let ev = evaluate(&cfg, &idle_system(GB8), later, &[pinned]);
        assert_eq!(ev.actions.len(), 1);
    }

    #[test]
    fn other_workspace_is_discarded_sooner() {
        let cfg = PolicyConfig::for_total_ram(GB8);
        let mut tab = TabInfo::background(2, 0);
        tab.state = TabState::Frozen;
        tab.in_active_workspace = false;
        let ev = evaluate(&cfg, &idle_system(GB8), cfg.discard_after_ms / 2, &[tab]);
        assert_eq!(ev.actions.len(), 1);
    }

    #[test]
    fn moderate_pressure_halves_timers() {
        let cfg = PolicyConfig::for_total_ram(GB8);
        let now = cfg.freeze_after_ms / 2;
        let tabs = [TabInfo::background(2, 0)];
        assert!(evaluate(&cfg, &idle_system(GB8), now, &tabs).actions.is_empty());
        let ev = evaluate(&cfg, &sys_at_load(GB8, 78), now, &tabs);
        assert_eq!(ev.pressure, MemoryPressure::Moderate);
        assert_eq!(ev.actions, vec![Action::Freeze(TabId(2))]);
    }

    #[test]
    fn live_tab_limit_discards_oldest_first() {
        let cfg = PolicyConfig::for_total_ram(4 * GIB); // max 6 abas vivas
        let now = 30 * SECOND_MS; // ninguém atingiu limites de tempo
        let mut tabs = vec![active(100, now)];
        for i in 0..8u64 {
            // id 0 é a mais antiga.
            tabs.push(TabInfo::background(i, i * SECOND_MS));
        }
        let ev = evaluate(&cfg, &idle_system(4 * GIB), now, &tabs);
        let discarded: Vec<_> = ev
            .actions
            .iter()
            .filter_map(|a| match a {
                Action::Discard { id, reason: DiscardReason::TooManyLiveTabs } => Some(id.0),
                _ => None,
            })
            .collect();
        assert_eq!(discarded, vec![0, 1, 2]); // 9 vivas - 6 = 3
    }

    #[test]
    fn live_tab_limit_skips_pinned_and_protected() {
        let cfg = PolicyConfig::for_total_ram(4 * GIB);
        let now = 30 * SECOND_MS;
        let mut tabs = vec![active(100, now)];
        for i in 0..7u64 {
            tabs.push(TabInfo::background(i, i * SECOND_MS));
        }
        tabs[1].protections.pinned = true; // id 0
        tabs[2].protections.downloading = true; // id 1
        let ev = evaluate(&cfg, &idle_system(4 * GIB), now, &tabs);
        let ids: Vec<_> = ev.actions.iter().map(|a| a.tab().0).collect();
        assert_eq!(ids, vec![2, 3]); // 8 vivas - 6 = 2
    }

    #[test]
    fn high_pressure_prefers_heavy_tabs() {
        let cfg = PolicyConfig::for_total_ram(GB8);
        let now = 3 * MINUTE_MS;
        let mut light = TabInfo::background(1, 0);
        light.memory_bytes = Some(50 * MIB);
        let mut heavy = TabInfo::background(2, 0);
        heavy.memory_bytes = Some(900 * MIB);
        let mut medium = TabInfo::background(3, 0);
        medium.memory_bytes = Some(300 * MIB);
        let ev = evaluate(&cfg, &sys_at_load(GB8, 88), now, &[light, heavy, medium]);
        assert_eq!(ev.pressure, MemoryPressure::High);
        let pressured: Vec<_> = ev
            .actions
            .iter()
            .filter(|a| matches!(a, Action::Discard { reason: DiscardReason::MemoryPressure(_), .. }))
            .map(|a| a.tab().0)
            .collect();
        assert_eq!(pressured, vec![2, 3]);
        // A aba restante só é congelada (pressão alta divide o timer por 4).
        assert!(ev.actions.contains(&Action::Freeze(TabId(1))));
    }

    #[test]
    fn critical_pressure_may_discard_pinned_but_high_does_not() {
        let cfg = PolicyConfig::for_total_ram(GB8);
        let mut pinned = TabInfo::background(1, 0);
        pinned.protections.pinned = true;
        let high = evaluate(&cfg, &sys_at_load(GB8, 88), 40 * SECOND_MS, &[pinned.clone()]);
        assert!(high.actions.iter().all(|a| matches!(a, Action::Freeze(_))));
        let critical = evaluate(&cfg, &sys_at_load(GB8, 96), 40 * SECOND_MS, &[pinned]);
        assert!(matches!(
            critical.actions[0],
            Action::Discard { reason: DiscardReason::MemoryPressure(MemoryPressure::Critical), .. }
        ));
    }

    #[test]
    fn open_connection_is_never_frozen_and_only_released_after_the_full_idle_time() {
        let cfg = PolicyConfig::for_total_ram(GB8);
        let mut tab = TabInfo::background(1, 0);
        tab.protections.connected = true;
        for load in [50, 80, 88, 96] {
            let ev = evaluate(&cfg, &sys_at_load(GB8, load), cfg.discard_after_ms - SECOND_MS, &[tab.clone()]);
            assert!(ev.actions.is_empty(), "{load}%: {:?}", ev.actions);
        }
        let ev = evaluate(&cfg, &sys_at_load(GB8, 96), cfg.discard_after_ms, &[tab]);
        assert!(matches!(ev.actions[0], Action::Discard { .. }));
    }

    #[test]
    fn pressure_respects_grace_period() {
        let cfg = PolicyConfig::for_total_ram(GB8);
        let tabs = [TabInfo::background(1, 0)];
        let recent = evaluate(&cfg, &sys_at_load(GB8, 88), 10 * SECOND_MS, &tabs);
        assert!(recent.actions.iter().all(|a| matches!(a, Action::Freeze(_))), "{:?}", recent.actions);
        let later = evaluate(&cfg, &sys_at_load(GB8, 88), cfg.pressure_grace_high_ms, &tabs);
        assert!(matches!(later.actions[0], Action::Discard { reason: DiscardReason::MemoryPressure(_), .. }));
    }

    #[test]
    fn accelerated_config_scales_all_timers() {
        let cfg = PolicyConfig::for_total_ram(GB8);
        let fast = cfg.clone().accelerated(60);
        assert_eq!(fast.freeze_after_ms, cfg.freeze_after_ms / 60);
        assert_eq!(fast.discard_after_ms, cfg.discard_after_ms / 60);
        assert_eq!(fast.pressure_grace_high_ms, cfg.pressure_grace_high_ms / 60);
        assert_eq!(fast.max_live_tabs, cfg.max_live_tabs);
    }

    #[test]
    fn discarded_tabs_are_ignored() {
        let cfg = PolicyConfig::for_total_ram(4 * GIB);
        let tabs: Vec<_> = (0..20u64)
            .map(|i| TabInfo { state: TabState::Discarded, ..TabInfo::background(i, 0) })
            .collect();
        let ev = evaluate(&cfg, &sys_at_load(4 * GIB, 99), cfg.discard_after_ms * 5, &tabs);
        assert!(ev.actions.is_empty());
    }

    #[test]
    fn evaluation_is_deterministic() {
        let cfg = PolicyConfig::for_total_ram(4 * GIB);
        let tabs: Vec<_> = (0..30u64).map(|i| TabInfo::background(i, 1_000)).collect();
        let a = evaluate(&cfg, &sys_at_load(4 * GIB, 96), 2_000, &tabs);
        let b = evaluate(&cfg, &sys_at_load(4 * GIB, 96), 2_000, &tabs);
        assert_eq!(a, b);
        // Sem ações duplicadas para a mesma aba.
        let unique: HashSet<_> = a.actions.iter().map(|x| x.tab()).collect();
        assert_eq!(unique.len(), a.actions.len());
    }
}
