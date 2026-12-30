'use strict';
// Pluma — interface no padrão de mercado: abas no topo (na barra de título), barra de
// ferramentas com endereço, menus e painéis sobre a página.
// Fala com o processo principal por chrome.webview.postMessage / evento "message".

// ---------------------------------------------------------------- textos (pt-BR / en)
const STRINGS = {
  pt: {
    back: 'Voltar (Alt+←)', forward: 'Avançar (Alt+→)', reload: 'Recarregar (F5)', stop: 'Parar', address: 'Barra de endereço',
    omniPlaceholder: 'Pesquise no DuckDuckGo ou digite um endereço', newTab: 'Nova aba', newTabKey: 'Nova aba (Ctrl+T)',
    minimize: 'Minimizar', maximize: 'Maximizar', restore: 'Restaurar', closeWindow: 'Fechar', menu: 'Personalizar e controlar o Pluma',
    memoryManager: 'Gerenciador de memória', paletteHint: '↑↓ navegar · Enter abrir · Esc fechar', sleepInactive: 'Dormir abas inativas agora',
    close: 'Fechar', cancel: 'Cancelar', save: 'Salvar', workspaceName: 'Nome do espaço', deleteWorkspace: 'Remover espaço',
    newWorkspace: 'Novo espaço', editWorkspace: 'Editar espaço', editCurrentWorkspace: 'Editar espaço atual', spaces: 'Espaços',
    search: 'Pesquisa DuckDuckGo', switchToTab: 'Alternar para esta aba', openTabs: 'Abas', commands: 'Comandos', history: 'Histórico',
    palettePlaceholder: 'Buscar abas, histórico e comandos', commandPalette: 'Paleta de comandos',
    mute: 'Silenciar aba', unmute: 'Ativar som da aba', muted: 'silenciada', pvMuted: 'Som desligado', bookmarkTab: 'Adicionar aba aos favoritos',
    pin: 'Fixar', unpin: 'Desafixar', keepAwake: 'Manter acordada', allowSleep: 'Permitir dormir', sleepNow: 'Dormir agora',
    duplicate: 'Duplicar', moveTo: 'Mover para', closeOthers: 'Fechar outras abas', closeTab: 'Fechar', reopen: 'Reabrir aba fechada',
    devtools: 'Ferramentas do desenvolvedor', clearHistory: 'Apagar histórico', language: 'Idioma', systemLanguage: 'Idioma do sistema', splitWith: 'Abrir em tela dividida', unsplit: 'Sair da tela dividida', splitPick: 'Dividir a tela com…', splitNone: 'Abra outra aba para dividir a tela.', splitButton: 'Tela dividida', isolatedTitle: 'Contas separadas', isolatedHint: 'Cookies e logins próprios: entre em outra conta do mesmo site neste espaço.', privateTitle: 'Privado', privateHint: 'Nada é salvo: sem histórico, cookies ou sessão. Fechar o espaço apaga tudo.', privateBadge: 'Privado', isolatedBadge: 'contas separadas', peekOpen: 'Abrir em nova aba', readerOn: 'Modo leitura (F9)', readerOff: 'Sair do modo leitura (F9)',
    shieldTitle: 'Bloqueador de anúncios e rastreadores', shieldOnSite: (h) => `Bloqueio ativo em ${h}`, shieldOffSite: (h) => `Bloqueio desligado em ${h}`,
    shieldTurnOffSite: 'Desligar neste site (se ele quebrou)', shieldTurnOnSite: 'Ligar neste site',
    shieldAllOff: 'Desligar bloqueador em todos os sites', shieldAllOn: 'Ligar bloqueador em todos os sites', shieldOff: 'Bloqueio desligado',
    blocked: (n) => `${n} anúncio(s) e rastreador(es) bloqueado(s) nesta página.`,
    sleeping: 'dormindo', frozen: 'congelada', audio: 'tocando áudio', unsaved: 'dados não enviados', crashed: 'a página travou — clique para recarregar',
    memTip: (m, s) => `Pluma: ${m} MB · ${s} aba(s) dormindo`,
    statBrowser: 'usados pelo Pluma', statProcesses: 'processos', statSaved: 'liberados ao dormir abas (medido)',
    statLive: 'abas na memória', statSleeping: 'abas dormindo', statRam: 'RAM do sistema em uso',
    explain: (m) => `Perfil do dispositivo: ${LEVELS.pt[m.profile] || m.profile} (${m.totalGB} GB). Abas em segundo plano congelam após ${m.freezeAfterMin} min e dormem após ${m.discardAfterMin} min; no máximo ${m.maxLive} abas ficam na memória. Com pouca memória livre (agora: ${LEVELS.pt[m.pressure] || m.pressure}), esses tempos diminuem. Abas com áudio, download, câmera/microfone, dados digitados ou marcadas "manter acordada" nunca dormem.`,
    welcome: 'Boas-vindas ao Pluma', start: 'Começar',
    tips: [
      ['command', 'Barra de endereço e Ctrl+K', 'Digite um endereço ou pesquisa na barra no topo. Ctrl+K abre a paleta para achar abas, histórico e comandos.'],
      ['moon', 'Abas que dormem sozinhas', 'Abas paradas congelam e depois dormem para liberar memória. Áudio, downloads e textos digitados nunca são perdidos.'],
      ['shield-check', 'Anúncios e rastreadores bloqueados', 'Páginas carregam menos coisa. Se um site quebrar, desligue o bloqueio só nele pelo escudo na barra de endereço.'],
      ['layers', 'Espaços', 'Separe trabalho, estudo e lazer pelo botão à esquerda das abas (Ctrl+Shift+1…9).'],
    ],
  },
  en: {
    back: 'Back (Alt+←)', forward: 'Forward (Alt+→)', reload: 'Reload (F5)', stop: 'Stop', address: 'Address bar',
    omniPlaceholder: 'Search DuckDuckGo or type a URL', newTab: 'New tab', newTabKey: 'New tab (Ctrl+T)',
    minimize: 'Minimize', maximize: 'Maximize', restore: 'Restore', closeWindow: 'Close', menu: 'Customize and control Pluma',
    memoryManager: 'Memory manager', paletteHint: '↑↓ navigate · Enter open · Esc close', sleepInactive: 'Sleep inactive tabs now',
    close: 'Close', cancel: 'Cancel', save: 'Save', workspaceName: 'Space name', deleteWorkspace: 'Delete space',
    newWorkspace: 'New space', editWorkspace: 'Edit space', editCurrentWorkspace: 'Edit current space', spaces: 'Spaces',
    search: 'DuckDuckGo Search', switchToTab: 'Switch to this tab', openTabs: 'Tabs', commands: 'Commands', history: 'History',
    palettePlaceholder: 'Find tabs, history and commands', commandPalette: 'Command palette',
    mute: 'Mute tab', unmute: 'Unmute tab', muted: 'muted', pvMuted: 'Sound off', bookmarkTab: 'Bookmark tab',
    pin: 'Pin', unpin: 'Unpin', keepAwake: 'Keep awake', allowSleep: 'Allow sleeping', sleepNow: 'Sleep now',
    duplicate: 'Duplicate', moveTo: 'Move to', closeOthers: 'Close other tabs', closeTab: 'Close', reopen: 'Reopen closed tab',
    devtools: 'Developer tools', clearHistory: 'Clear history', language: 'Language', systemLanguage: 'System language', splitWith: 'Open in split screen', unsplit: 'Exit split screen', splitPick: 'Split screen with…', splitNone: 'Open another tab to split the screen.', splitButton: 'Split screen', isolatedTitle: 'Separate accounts', isolatedHint: 'Own cookies and logins: sign into another account of the same site in this space.', privateTitle: 'Private', privateHint: 'Nothing is saved: no history, cookies or session. Deleting the space erases everything.', privateBadge: 'Private', isolatedBadge: 'separate accounts', peekOpen: 'Open in new tab', readerOn: 'Reader mode (F9)', readerOff: 'Exit reader mode (F9)',
    shieldTitle: 'Ad & tracker blocker', shieldOnSite: (h) => `Blocking on for ${h}`, shieldOffSite: (h) => `Blocking off for ${h}`,
    shieldTurnOffSite: 'Turn off for this site (if it broke)', shieldTurnOnSite: 'Turn on for this site',
    shieldAllOff: 'Turn off blocker everywhere', shieldAllOn: 'Turn on blocker everywhere', shieldOff: 'Blocker off',
    blocked: (n) => `${n} ad(s) and tracker(s) blocked on this page.`,
    sleeping: 'sleeping', frozen: 'frozen', audio: 'playing audio', unsaved: 'unsent data', crashed: 'page crashed — click to reload',
    memTip: (m, s) => `Pluma: ${m} MB · ${s} sleeping tab(s)`,
    statBrowser: 'used by Pluma', statProcesses: 'processes', statSaved: 'freed by sleeping tabs (measured)',
    statLive: 'tabs in memory', statSleeping: 'sleeping tabs', statRam: 'system RAM in use',
    explain: (m) => `Device profile: ${LEVELS.en[m.profile] || m.profile} (${m.totalGB} GB). Background tabs freeze after ${m.freezeAfterMin} min and sleep after ${m.discardAfterMin} min; at most ${m.maxLive} tabs stay in memory. When free memory is low (now: ${LEVELS.en[m.pressure] || m.pressure}), these times shrink. Tabs playing audio, downloading, using camera/mic, with typed data or marked "keep awake" never sleep.`,
    welcome: 'Welcome to Pluma', start: 'Get started',
    tips: [
      ['command', 'Address bar and Ctrl+K', 'Type an address or search in the bar at the top. Ctrl+K opens the palette to find tabs, history and commands.'],
      ['moon', 'Tabs that sleep on their own', 'Idle tabs freeze and then sleep to free memory. Audio, downloads and typed text are never lost.'],
      ['shield-check', 'Ads and trackers blocked', 'Pages load less stuff. If a site breaks, turn blocking off just for it with the shield in the address bar.'],
      ['layers', 'Spaces', 'Keep work, study and fun apart with the button left of the tabs (Ctrl+Shift+1…9).'],
    ],
  },
};
let T = STRINGS.pt;
let lang = '';

// ---------------------------------------------------------------- utilitários
const $ = (s) => document.querySelector(s);
const el = (tag, props = {}, ...children) => {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (k === 'class') e.className = v;
    else if (k === 'text') e.textContent = v;
    else if (k === 'html') e.innerHTML = v;
    else if (k.startsWith('on')) e.addEventListener(k.slice(2), v);
    else if (v !== undefined && v !== null && v !== false) e.setAttribute(k, v === true ? '' : v);
  }
  for (const c of children) if (c) e.append(c);
  return e;
};
const post = (cmd, extra = {}) => chrome.webview.postMessage({ cmd, ...extra });
// Ícones da interface: biblioteca Lucide (ver icons.js). Nomes internos → nomes Lucide.
const ICON_ALIASES = {
  back: 'arrow-left', forward: 'arrow-right', reload: 'rotate-cw', stop: 'x', close: 'x', menu: 'ellipsis-vertical',
  tab: 'app-window', audio: 'volume-2', muted: 'volume-x', warn: 'triangle-alert', split: 'columns-2', book: 'book-open',
};
const icon = (name) => {
  const svg = LUCIDE[ICON_ALIASES[name] || name] || LUCIDE.layers;
  return `<svg class="lucide" viewBox="0 0 24 24" aria-hidden="true">${svg}</svg>`;
};
// Ícones de espaço (antes eram emojis; sessões antigas são convertidas).
/// Perfil do PC e pressão de memória, como vêm do processo principal.
const LEVELS = { pt: { Low: 'econômico', Medium: 'médio', High: 'alto', Ultra: 'máximo', Normal: 'normal', Moderate: 'moderada', Critical: 'crítica' }, en: { Low: 'low', Medium: 'medium', High: 'high', Ultra: 'highest', Normal: 'normal', Moderate: 'moderate', Critical: 'critical' } };
const WS_ICON_NAMES = { pt: ['casa', 'maleta', 'livro', 'formatura', 'código', 'jogo', 'compras', 'música', 'avião', 'lâmpada', 'laboratório', 'coração', 'planta', 'café', 'câmera', 'brilho'], en: ['house', 'briefcase', 'book', 'graduation', 'code', 'game', 'shopping', 'music', 'plane', 'light bulb', 'lab', 'heart', 'plant', 'coffee', 'camera', 'sparkles'] };
const WS_ICONS = ['house', 'briefcase', 'book-open', 'graduation-cap', 'code', 'gamepad-2', 'shopping-cart', 'music', 'plane', 'lightbulb', 'flask-conical', 'heart', 'sprout', 'coffee', 'camera', 'sparkles'];
const wsIcon = (name) => icon(LUCIDE[name] ? name : 'layers');
const fold = (s) => (s || '').normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
const hostOf = (url) => { try { return new URL(url).hostname.replace(/^www\./, ''); } catch (_) { return ''; } };
const displayUrl = (url) => {
  if (!url || url === 'about:blank') return '';
  let s;
  try {
    const u = new URL(url);
    if (!/^https?:$/.test(u.protocol)) return url;
    s = u.hostname.replace(/^www\./, '') + (u.pathname === '/' ? '' : u.pathname) + u.search + u.hash;
  } catch (_) { return url; }
  try { return decodeURI(s); } catch (_) { return s; }
};

function applyLanguage(locale) {
  const l = (locale || navigator.language || 'pt').toLowerCase().startsWith('pt') ? 'pt' : 'en';
  if (l === lang) return;
  lang = l; T = STRINGS[l];
  document.documentElement.lang = l === 'pt' ? 'pt-BR' : 'en';
  fillTexts();
}

/// Textos fixos do HTML. Também roda no fim da carga: os outros arquivos ainda vão acrescentar os seus.
function fillTexts() {
  for (const e of document.querySelectorAll('[data-i18n]')) e.textContent = T[e.dataset.i18n];
  for (const e of document.querySelectorAll('[data-i18n-label]')) { e.setAttribute('aria-label', T[e.dataset.i18nLabel]); e.title = T[e.dataset.i18nLabel]; }
  for (const e of document.querySelectorAll('[data-i18n-aria]')) e.setAttribute('aria-label', T[e.dataset.i18nAria]);
  for (const e of document.querySelectorAll('[data-i18n-placeholder]')) e.placeholder = T[e.dataset.i18nPlaceholder];
  $('#omnibox').placeholder = T.omniPlaceholder;
}

$('#btn-back').innerHTML = icon('back');
$('#btn-forward').innerHTML = icon('forward');
$('#btn-reload').innerHTML = icon('reload');
$('#btn-newtab').innerHTML = icon('plus');
$('#btn-menu').innerHTML = icon('menu');
$('#btn-memory').insertAdjacentHTML('afterbegin', icon('gauge'));
$('#btn-split').innerHTML = icon('split');
$('#btn-reader').innerHTML = icon('book');
$('#btn-reader').addEventListener('click', () => post('reader'));
$('#btn-shield').insertAdjacentHTML('afterbegin', icon('shield'));
$('#btn-star').innerHTML = icon('star');
$('#btn-popup').innerHTML = icon('copy-x');
$('#btn-popup').addEventListener('click', (e) => popupMenu(e.currentTarget));
$('#infobar-close').innerHTML = icon('close');
applyLanguage(navigator.language);

// ---------------------------------------------------------------- estado
let S = { tabs: [], order: [], workspaces: [], activeTab: null, activeWorkspace: null, shield: {}, url: '' };
let MEM = null;
const FAV = new Map();
const tabById = (id) => S.tabs.find((t) => t.id === id);
const activeTab = () => tabById(S.activeTab);
const isNewTabPage = () => { const t = activeTab(); return !!t && !t.url; };
const inSplit = (id) => Array.isArray(S.split) && S.split.includes(id);
let restoring = false;
// Boas-vindas fechadas nesta execução (um estado atrasado do processo principal não as reabre).
let welcomeDone = false;
// Último uso foi teclado? (foco visível só para navegação por teclado)
let lastInputKeyboard = false;
addEventListener('keydown', () => { lastInputKeyboard = true; }, true);
addEventListener('mousedown', () => { lastInputKeyboard = false; }, true);

function changeLanguage(locale) {
  const before = lang;
  applyLanguage(locale);
  if (lang !== before && layer === 'welcome') renderWelcome();
}
chrome.webview.addEventListener('message', (ev) => {
  const m = ev.data;
  if (m.type === 'state') { S = m; changeLanguage(m.locale); render(); }
  else if (m.type === 'memory') { MEM = m; renderMemory(); }
  else if (m.type === 'favicon') { if (m.data) FAV.set(m.id, m.data); else FAV.delete(m.id); renderTabs(); }
  else if (m.type === 'overlay') onHostOverlay(m.mode);
  else if (m.type === 'pageClick') { if (FLOAT_LAYERS.includes(layer)) closeLayer(); }
  else if (m.type === 'backdrop') { const b = $('#backdrop'); if (m.data) b.src = m.data; else b.removeAttribute('src'); }
  else if (m.type === 'restoring') {
    // Foto da aba enquanto ela recarrega depois de dormir.
    restoring = !!m.data;
    const b = $('#backdrop');
    if (m.data) b.src = m.data; else if (!layer) b.removeAttribute('src');
    syncOverlay();
  }
  else if (m.type === 'toast') showInfo(m.text);
  else if (m.type === 'danger') { dangerUrl = m.url; renderPrompt(); }
  else if (m.type === 'insecure') { insecureUrl = m.url; insecureFrom = S.url; renderPrompt(); }
  else if (m.type === 'loginAsk') { loginAsk = m; loginSeq++; renderPrompt(); }
  else if (m.type === 'history' && m.seq === histSeq) { histItems = m.items; if (layer === 'omni') drawSuggest(false); else if (layer === 'palette') composePalette(false); }
  else if (m.type === 'topSites') renderTopSites(m.items);
  else if (m.type === 'settings') { SET = m; changeLanguage(m.language || S.locale); renderEngineButton(omni); renderEngineButton(ntpInput); applyUiPrefs(); touchInternal(); renderBookmarksBar(); }
  else if (m.type === 'bookmarks') { setBookmarks(m); renderBookmarksBar(); touchInternal(); }
  else if (m.type === 'bookmarkAll') post('bookmark_all', { title: T.tabsOf(new Date().toLocaleDateString(localeTag())) });
  else if (m.type === 'bookmarkEdit') openBookmarkEditor(m.id, m.isNew);
  else if (m.type === 'bookmarkSources') showImportMenu(m.items);
  else if (m.type === 'extensions') { EXTS = m.items; touchInternal(); }
  else if (m.type === 'settingsSection') { if (m.section) openSection(m.section); }
  else if (m.type === 'peek') {
    if (m.url) { $('#peek-url').textContent = displayUrl(m.url); openLayer('peek'); }
    else if (layer === 'peek') { layer = null; syncOverlay(); }
  }
  else if (m.type === 'peekUrl') $('#peek-url').textContent = displayUrl(m.url);
  else if (m.type === 'peekRect') {
    const bar = $('#peek-bar'), top = $('#overlay').getBoundingClientRect().top;
    bar.style.left = m.rect.x + 'px'; bar.style.width = m.rect.w + 'px'; bar.style.top = (m.rect.y - top - 40) + 'px';
  }
});

// ---------------------------------------------------------------- abas
const PAGE_ICONS = { history: 'history', downloads: 'download', passwords: 'key-round' };
function favicon(t) {
  const src = FAV.get(t.id);
  if (src) return el('span', { class: 'fav img', 'aria-hidden': 'true' }, el('img', { src, alt: '' }));
  if (!t.url) return el('span', { class: 'fav img', 'aria-hidden': 'true', html: icon('tab') });
  if (t.url.startsWith('pluma://')) return el('span', { class: 'fav img', 'aria-hidden': 'true', html: icon(PAGE_ICONS[t.url.slice(8)] || 'settings') });
  return el('span', { class: 'fav', 'aria-hidden': 'true', text: (hostOf(t.url)[0] || '•').toUpperCase() });
}
const tabTitle = (t) => t.title || displayUrl(t.url) || T.newTab;

function tabEl(t) {
  const sleeping = t.state === 'discarded' || t.state === 'frozen';
  const status = [];
  if (t.state === 'discarded') status.push(T.sleeping);
  if (t.state === 'frozen') status.push(T.frozen);
  if (t.audible) status.push(T.audio);
  if (t.muted) status.push(T.muted);
  if (t.unsaved) status.push(T.unsaved);
  if (t.crashed) status.push(T.crashed);
  const active = t.id === S.activeTab;
  const row = el('div', {
    class: ['tab', active ? 'active' : '', t.pinned ? 'pinned' : '', sleeping && !active ? 'sleeping' : '', t.loading && active ? 'loading' : '', inSplit(t.id) ? 'split' : ''].join(' '),
    role: 'tab', 'aria-selected': String(active), tabindex: active ? '0' : '-1', draggable: 'true', 'data-id': t.id,
    'aria-label': tabTitle(t) + (status.length ? ` (${status.join(', ')})` : ''),
  });
  row.append(favicon(t), el('span', { class: 'title', text: tabTitle(t) }));
  if (t.audible || t.muted) {
    // Como no Chrome e no Firefox: o alto-falante da aba é um botão que liga e desliga o som.
    const label = `${t.muted ? T.unmute : T.mute} (Ctrl+M)`;
    const sound = el('button', { class: 'state sound' + (t.muted ? ' muted' : ''), 'aria-label': label, title: label, tabindex: '-1', html: icon(t.muted ? 'muted' : 'audio') });
    sound.addEventListener('click', (e) => { e.stopPropagation(); post('mute', { id: t.id, on: !t.muted }); });
    sound.addEventListener('mousedown', (e) => e.stopPropagation());
    row.append(sound);
  } else if (t.crashed) row.append(el('span', { class: 'state', html: icon('warn') }));
  const close = el('button', { class: 'close', 'aria-label': T.closeTab, title: `${T.closeTab} (Ctrl+W)`, tabindex: '-1', html: icon('close') });
  close.addEventListener('click', (e) => { e.stopPropagation(); post('close', { id: t.id }); });
  close.addEventListener('mousedown', (e) => e.stopPropagation());
  row.append(close);
  row.addEventListener('mousedown', (e) => { if (e.button === 0) { closeLayer(); post('activate', { id: t.id }); } });
  row.addEventListener('auxclick', (e) => { if (e.button === 1) post('close', { id: t.id }); });
  row.addEventListener('contextmenu', (e) => { e.preventDefault(); tabMenu(t, e.clientX, e.clientY); });
  row.addEventListener('dragstart', (e) => { e.dataTransfer.setData('text/pluma-tab', String(t.id)); e.dataTransfer.effectAllowed = 'move'; });
  row.addEventListener('dragover', (e) => { if (e.dataTransfer.types.includes('text/pluma-tab')) { e.preventDefault(); row.classList.add('drop-before'); } });
  row.addEventListener('dragleave', () => row.classList.remove('drop-before'));
  row.addEventListener('drop', (e) => {
    row.classList.remove('drop-before');
    const id = Number(e.dataTransfer.getData('text/pluma-tab'));
    if (id && id !== t.id) { e.preventDefault(); if (tabById(id).pinned !== t.pinned) post('pin', { id, on: t.pinned }); post('move', { id, before: t.id }); }
  });
  return row;
}

let tabsDrawn = '';
function renderTabs() {
  const list = $('#tabs');
  // Só redesenha se algo visível mudou: o estado chega a cada requisição bloqueada, título, etc.
  const key = JSON.stringify([lang, S.order, S.activeTab, S.split, S.tabs.map((t) => [t.id, t.title, t.url, t.pinned, t.state, t.audible, t.muted, t.unsaved, t.crashed, t.loading && t.id === S.activeTab, (FAV.get(t.id) || '').length])]);
  if (key === tabsDrawn) return;
  tabsDrawn = key;
  const focused = document.activeElement && document.activeElement.closest ? document.activeElement.closest('.tab') : null;
  const focusedId = focused ? focused.dataset.id : null;
  const tabs = S.order.map(tabById).filter(Boolean);
  list.style.setProperty('--tabs-w', tabs.reduce((w, t) => w + (t.pinned ? 44 : 222) + 4, -4) + 'px');
  list.replaceChildren(...tabs.map(tabEl));
  if (focusedId && lastInputKeyboard) { const f = list.querySelector(`.tab[data-id="${focusedId}"]`); if (f) f.focus(); }
  const a = list.querySelector('.tab.active');
  if (a) a.scrollIntoView({ block: 'nearest', inline: 'nearest' });
}
// ---------------------------------------------------------------- prévia da aba (mouse parado)
// O cartão é uma janela nativa desenhada pelo processo principal (ver tab_preview.rs). As abas
// são recriadas a cada atualização, então o que conta é a aba sob o mouse, e não o elemento.
const PREVIEW_DELAY = 350;
let hoverTab = 0, hoverTimer = 0, previewOpen = false, previewClosedAt = 0;
function showPreview(id) {
  const t = tabById(id), row = document.querySelector(`#tabs .tab[data-id="${id}"]`);
  if (!t || !row || layer || hoverTab !== id || P('tab_previews') === false) return;
  const r = row.getBoundingClientRect(), strip = $('#tabs').getBoundingClientRect();
  const left = Math.max(r.left, strip.left), right = Math.min(r.right, strip.right);
  const status = t.crashed ? T.crashed : t.state === 'discarded' || t.state === 'frozen' ? T.pvSleeping : t.muted ? T.pvMuted : t.audible ? T.pvAudio : t.unsaved ? T.pvUnsaved : '';
  previewOpen = true;
  post('tab_preview', { id, x: left, w: right - left, top: r.top, bottom: r.bottom, title: tabTitle(t), url: t.url && !t.url.startsWith('pluma://') ? displayUrl(t.url) : '', status });
}
function hidePreview() {
  clearTimeout(hoverTimer);
  hoverTab = 0;
  if (previewOpen) { previewOpen = false; previewClosedAt = performance.now(); post('tab_preview_hide'); }
}
$('#tabs').addEventListener('mousemove', (e) => {
  const row = e.target.closest('.tab'), id = row ? Number(row.dataset.id) : 0;
  if (id === hoverTab) return;
  if (!id) { hidePreview(); return; }
  clearTimeout(hoverTimer);
  hoverTab = id;
  // Passando de uma aba para outra com a prévia aberta, troca na hora.
  const quick = previewOpen || performance.now() - previewClosedAt < 400;
  hoverTimer = setTimeout(() => showPreview(id), quick ? 0 : PREVIEW_DELAY);
});
$('#tabs').addEventListener('mouseleave', hidePreview);
document.documentElement.addEventListener('mouseleave', hidePreview);
for (const ev of ['mousedown', 'wheel', 'dragstart', 'contextmenu']) {
  // Depois de clicar, a prévia só volta quando o mouse for para outra aba.
  $('#tabs').addEventListener(ev, () => { const id = hoverTab; hidePreview(); hoverTab = id; previewClosedAt = 0; }, { capture: true, passive: true });
}
$('#tabs').addEventListener('wheel', (e) => { $('#tabs').scrollLeft += e.deltaY || e.deltaX; e.preventDefault(); }, { passive: false });
$('#tabs').addEventListener('keydown', (e) => {
  const row = e.target.closest('.tab'); if (!row) return;
  const rows = [...document.querySelectorAll('#tabs .tab')];
  const i = rows.indexOf(row);
  const focus = (j) => { const r = rows[(j + rows.length) % rows.length]; if (r) r.focus(); };
  if (e.key === 'ArrowRight') { e.preventDefault(); focus(i + 1); }
  else if (e.key === 'ArrowLeft') { e.preventDefault(); focus(i - 1); }
  else if (e.key === 'Home') { e.preventDefault(); focus(0); }
  else if (e.key === 'End') { e.preventDefault(); focus(rows.length - 1); }
  else if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); post('activate', { id: Number(row.dataset.id) }); }
  else if (e.key === 'Delete') { e.preventDefault(); post('close', { id: Number(row.dataset.id) }); }
  else if (e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10')) {
    e.preventDefault(); const r = row.getBoundingClientRect(); tabMenu(tabById(Number(row.dataset.id)), r.left + 10, r.bottom);
  }
});

// ---------------------------------------------------------------- render geral
const ntpShownFor = new Set();

function render() {
  renderTabs();
  const ws = S.workspaces.find((w) => w.id === S.activeWorkspace);
  const wsBtn = $('#ws-btn');
  wsBtn.innerHTML = ws ? wsIcon(ws.icon) : icon('layers');
  if (ws && ws.private) { wsBtn.innerHTML = icon('eye-off'); wsBtn.append(document.createTextNode(T.privateBadge)); }
  wsBtn.classList.toggle('private', !!(ws && ws.private));
  wsBtn.classList.toggle('isolated', !!(ws && ws.isolated && !ws.private));
  wsBtn.title = `${T.spaces}: ${ws ? ws.name : ''}${ws && ws.private ? ' (' + T.privateBadge + ')' : ws && ws.isolated ? ' (' + T.isolatedBadge + ')' : ''}`;
  wsBtn.setAttribute('aria-label', wsBtn.title);

  const max = $('#win-max');
  max.innerHTML = S.maximized ? '&#xE923;' : '&#xE922;';
  max.title = S.maximized ? T.restore : T.maximize;
  max.setAttribute('aria-label', max.title);

  const splitBtn = $('#btn-split');
  splitBtn.setAttribute('aria-pressed', String(inSplit(S.activeTab)));
  splitBtn.classList.toggle('on', inSplit(S.activeTab));
  splitBtn.title = inSplit(S.activeTab) ? T.unsplit : T.splitButton;
  splitBtn.setAttribute('aria-label', splitBtn.title);
  $('#btn-back').disabled = !S.canBack;
  $('#btn-forward').disabled = !S.canForward;
  const reload = $('#btn-reload');
  reload.innerHTML = icon(S.loading ? 'stop' : 'reload');
  reload.title = S.loading ? T.stop : T.reload;
  reload.setAttribute('aria-label', reload.title);
  reload.disabled = !S.url;

  const sh = S.shield || {};
  const web = /^https?:/.test(S.url || '');
  const shieldOn = sh.enabled && !sh.siteAllowed;
  const sb = $('#btn-shield');
  sb.hidden = !web;
  sb.classList.toggle('on', shieldOn);
  sb.classList.toggle('off', !shieldOn);
  $('#shield-count').textContent = shieldOn && sh.blocked ? (sh.blocked > 99 ? '99+' : sh.blocked) : '';
  sb.title = !sh.enabled ? T.shieldOff : sh.siteAllowed ? T.shieldOffSite(hostOf(S.url)) : `${T.shieldTitle} — ${T.blocked(sh.blocked || 0)}`;
  sb.setAttribute('aria-label', sb.title);

  // Pop-ups barrados nesta página: botão discreto, como nos outros navegadores.
  const pb = $('#btn-popup');
  const pops = sh.popups || [];
  pb.hidden = !web || (!pops.length && !sh.popupsAllowed);
  pb.title = sh.popupsAllowed ? T.popupsAllowed : T.popupsBlocked(pops.length);
  pb.setAttribute('aria-label', pb.title);
  renderPrompt();
  renderFoot();

  const rb = $('#btn-reader');
  rb.hidden = !(S.readerable || S.reader);
  rb.classList.toggle('on', !!S.reader);
  rb.title = S.reader ? T.readerOff : T.readerOn;
  rb.setAttribute('aria-label', rb.title);
  rb.setAttribute('aria-pressed', String(!!S.reader));
  const internal = (S.url || '').startsWith('pluma://');
  $('#omni-icon').innerHTML = internal ? icon(PAGE_ICONS[S.url.slice(8)] || 'settings') : S.url.startsWith('https:') ? icon('lock') : icon('info');
  $('#omni-wrap').classList.toggle('no-url', !S.url);
  $('#omni-wrap').classList.toggle('serp', !!shownSearch());
  if (document.activeElement !== omni) omni.value = shownAddress();
  const star = $('#btn-star');
  star.hidden = !web;
  star.classList.toggle('on', !!S.bookmarked);
  star.title = S.bookmarked ? T.bookmarkEditThis : T.bookmarkAdd;
  star.setAttribute('aria-label', star.title);
  star.setAttribute('aria-pressed', String(!!S.bookmarked));
  renderEngineButton(omni);
  renderEngineButton(ntpInput);

  // Página "Nova aba": desenhada aqui, sem motor carregado.
  const ntp = isNewTabPage();
  $('#ntp').classList.toggle('show', ntp);
  const priv = S.window === 'private';
  if (document.body.classList.contains('private') !== priv) {
    document.body.classList.toggle('private', priv);
    applyUiPrefs();
  }
  $('#ntp-private').hidden = !priv;
  if (priv && $('#ntp-private').dataset.lang !== lang) {
    $('#ntp-private').dataset.lang = lang;
    $('#ntp-private').replaceChildren(el('span', { html: icon('eye-off') }), el('div', {}, el('b', { text: T.privateTitleNtp }), el('p', { text: T.privateTextNtp })));
  }
  if (ntp && !ntpShownFor.has(S.activeTab)) {
    ntpShownFor.add(S.activeTab);
    post('top_sites');
    if (!layer && !S.firstRun) setTimeout(() => { if (!layer) ntpInput.focus(); }, 0);
  }
  renderSettings();
  renderBookmarksBar();
  // As abas já voltaram por outro caminho (Ctrl+Shift+T): a pergunta perde o sentido.
  if (layer === 'restore' && !S.hasPrevious) { layer = null; syncOverlay(); }
  if (S.firstRun && !welcomeDone && !layer) openLayer('welcome');
  syncOverlay();
  if (layer === 'memory') renderMemory();
  const pct = $('#menu .pct');
  if (pct) pct.textContent = `${S.zoom || 100}%`;
}

// Nova aba: sites mais acessados e recentes, com o ícone e o nome de cada site.
let topSites = [];
function renderTopSites(items) {
  topSites = items;
  $('#ntp-sites').replaceChildren(...items.slice(0, (P('ntp_rows') || 2) * 5).map((s) => {
    const b = el('button', { class: 'site', role: 'listitem', title: `${s.title}\n${displayUrl(s.url)}` },
      el('span', { class: 'tile' }, siteIcon(s.url, s.large || s.icon, 'tile-ico' + (s.large ? ' large' : ''))), el('span', { class: 'name', text: s.title }));
    b.addEventListener('click', (e) => post('navigate', { text: s.url, new_tab: e.ctrlKey }));
    b.addEventListener('auxclick', (e) => { if (e.button === 1) post('navigate', { text: s.url, new_tab: true }); });
    b.addEventListener('contextmenu', (e) => {
      e.preventDefault(); menuOwner = null;
      showMenu([
        { icon: icon('external-link'), label: T.openNewTab, run: () => post('navigate', { text: s.url, new_tab: true }) },
        { icon: icon('x'), label: T.removeShortcut, run: () => post('top_site_hide', { host: s.host }) },
      ], e.clientX, e.clientY, false);
    });
    return b;
  }));
}

// Rodapé da Nova aba: quanto o bloqueador já evitou (só depois de ter algo a mostrar).
function renderFoot() {
  const n = (S.shield && S.shield.total) || 0;
  const foot = $('#ntp-foot');
  foot.hidden = n < 20 || !S.shield.enabled || P('ntp_count') === false;
  if (foot.hidden) return;
  const text = T.totalBlocked(n.toLocaleString(lang === 'pt' ? 'pt-BR' : 'en-US'));
  if (foot.dataset.text === text) return;
  foot.dataset.text = text;
  foot.innerHTML = icon('shield-check');
  foot.append(el('span', { text }));
}

// ---------------------------------------------------------------- perguntas (faixa com botões)
// Uma de cada vez: página perigosa vem antes da pergunta de navegador padrão.
let dangerUrl = '', insecureUrl = '', insecureFrom = '', loginAsk = null, loginSeq = 0;
let promptKey = '';
function renderPrompt() {
  const bar = $('#prompt');
  // Aviso de conexão: some quando o usuário vai para outro lugar.
  if (insecureUrl && S.url !== insecureFrom && hostOf(S.url) !== hostOf(insecureUrl)) insecureUrl = '';
  const ask = S.askDefault && !(layer === 'welcome');
  const key = dangerUrl ? 'danger|' + dangerUrl + lang : insecureUrl ? 'insecure|' + insecureUrl + lang : loginAsk ? 'login|' + loginSeq + lang : ask ? 'default|' + lang : '';
  if (key === promptKey) return;
  promptKey = key;
  bar.hidden = !key;
  if (!key) bar.replaceChildren();
  bar.classList.toggle('danger', !!(dangerUrl || insecureUrl));
  const b = (label, cls, run) => { const x = el('button', { class: cls, text: label }); x.addEventListener('click', run); return x; };
  if (dangerUrl) {
    const url = dangerUrl;
    const done = () => { dangerUrl = ''; renderPrompt(); };
    bar.replaceChildren(el('span', { class: 'p-ico', html: icon('warn') }), el('span', { class: 'p-text' }, el('b', { text: T.dangerTitle }), el('span', { text: T.dangerText(hostOf(url)) })),
      b(T.openAnyway, 'p-btn', () => { done(); post('open_blocked', { url }); }), b(T.understood, 'p-btn main', done));
  } else if (insecureUrl) {
    const url = insecureUrl, done = () => { insecureUrl = ''; renderPrompt(); };
    bar.replaceChildren(el('span', { class: 'p-ico', html: icon('warn') }), el('span', { class: 'p-text' }, el('b', { text: T.insecureTitle }), el('span', { text: T.insecureText(hostOf(url)) })),
      b(T.openAnyway, 'p-btn', () => { done(); post('open_insecure', { url }); }), b(T.understood, 'p-btn main', done));
  } else if (loginAsk) {
    const a = loginAsk, user = el('input', { class: 'p-input', type: 'text', spellcheck: 'false', autocomplete: 'off', placeholder: T.pwUser, 'aria-label': T.pwUser });
    user.value = a.user;
    const answer = (action) => { loginAsk = null; renderPrompt(); post('login_answer', { action, user: user.value.trim() }); };
    user.addEventListener('keydown', (e) => { if (e.key === 'Enter') answer('save'); else if (e.key === 'Escape') answer('later'); });
    bar.replaceChildren(el('span', { class: 'p-ico', html: icon('key-round') }), el('span', { class: 'p-text' }, el('b', { text: (a.update ? T.askUpdate : T.askSave)(hostOf(a.site)) })), user,
      a.update ? el('span') : b(T.neverHere, 'p-link', () => answer('never')), b(T.notNow, 'p-btn', () => answer('later')), b(a.update ? T.updateIt : T.saveIt, 'p-btn main', () => answer('save')));
  } else if (ask) {
    bar.replaceChildren(el('span', { class: 'p-ico', html: LOGO_MARK }), el('span', { class: 'p-text' }, el('b', { text: T.defaultTitle }), el('span', { text: T.defaultText })),
      b(T.neverAsk, 'p-link', () => post('default_browser_dismiss', { when: 'never' })),
      b(T.notNow, 'p-btn', () => post('default_browser_dismiss', { when: 'later' })),
      b(T.makeDefault, 'p-btn main', makeDefault));
  }
  updateBand();
}
function makeDefault() { post('default_browser'); showInfo(T.defaultStep, 20000); }

function renderMemory() {
  if (!MEM) return;
  const sleeping = (MEM.counts.discarded || 0) + (MEM.counts.frozen || 0);
  const b = $('#btn-memory');
  b.title = T.memTip(MEM.browserMB, sleeping);
  b.setAttribute('aria-label', b.title);
  $('#sleep-count').textContent = sleeping ? String(sleeping) : '';
  if (layer !== 'memory') return;
  const live = (MEM.counts.active || 0) + (MEM.counts.background || 0);
  const stat = (v, label) => el('div', { class: 'stat' }, el('b', { text: v }), el('span', { text: label }));
  $('#memory-stats').replaceChildren(
    stat(`${MEM.browserMB} MB`, T.statBrowser), stat(String(MEM.processes), T.statProcesses), stat(`${MEM.freedMB} MB`, T.statSaved),
    stat(String(live), T.statLive), stat(String(sleeping), T.statSleeping), stat(`${MEM.systemLoad}%`, T.statRam));
  $('#memory-explain').textContent = T.explain(MEM);
}

// ---------------------------------------------------------------- camada sobreposta (menus/painéis)
// A interface só cobre a página quando há algo aberto; o processo principal põe uma foto
// da página por baixo (backdrop) para os menus parecerem flutuar sobre ela.
let layer = null; // null | 'omni' | 'menu' | 'palette' | 'memory' | 'workspace' | 'welcome'
// Menu aberto de dentro do painel de downloads: ao fechar, volta para o painel.
let menuInDownloads = false;
// O que fazer quando a pergunta (#ask-panel) é fechada sem resposta.
let askDismiss = null;
let hostOverlay = false;
// Menus leves: em vez de esconder a página atrás de uma foto, a interface é recortada no
// formato do menu e a página continua viva por baixo (o vídeo não para).
const FLOAT_LAYERS = ['omni', 'menu', 'downloads', 'bmmenu', 'bookmark'];
let floatSent = '[false,[]]';
function sendFloat() {
  const rects = [];
  const on = FLOAT_LAYERS.includes(layer);
  if (on) {
    for (const e of [$('#menu'), $('#suggest'), $('#dl-panel'), $('#bm-edit'), ...$('#bm-menus').children]) {
      if (!e || e.hidden) continue;
      const r = e.getBoundingClientRect();
      if (r.width < 1 || r.height < 1) continue;
      const cs = getComputedStyle(e);
      const rad = [cs.borderTopLeftRadius, cs.borderTopRightRadius, cs.borderBottomRightRadius, cs.borderBottomLeftRadius].map((v) => Math.round(parseFloat(v) || 0));
      rects.push([Math.floor(r.left), Math.floor(r.top), Math.ceil(r.width), Math.ceil(r.height), ...rad]);
    }
  }
  const key = JSON.stringify([on, rects]);
  if (key !== floatSent) { floatSent = key; post('float', { on, rects }); }
}
// Menus mudam de tamanho sozinhos (submenus, downloads chegando): confere de tempos em tempos.
setInterval(() => { if (layer || floatSent !== '[false,[]]') sendFloat(); }, 120);

function syncOverlay() {
  const wantFull = !!layer && !FLOAT_LAYERS.includes(layer);
  document.body.classList.toggle('floating', FLOAT_LAYERS.includes(layer));
  // Primeiro avisa (a interface cresce para a janela toda, recortada); os menus se posicionam
  // no tamanho novo e então mandam o formato.
  sendFloat();
  requestAnimationFrame(() => requestAnimationFrame(sendFloat));
  if (wantFull !== hostOverlay) { hostOverlay = wantFull; post('overlay', { open: wantFull }); }
  const ov = $('#overlay');
  ov.style.top = $('#band').getBoundingClientRect().bottom + 'px';
  ov.hidden = !(layer || isNewTabPage() || isInternal() || restoring);
  ov.classList.toggle('restoring', restoring && !layer);
  ov.classList.toggle('dim', ['palette', 'memory', 'workspace', 'welcome', 'peek', 'clear', 'restore', 'ask'].includes(layer));
  ov.classList.toggle('peek', layer === 'peek');
  for (const [id, name] of [['palette', 'palette'], ['memory-panel', 'memory'], ['workspace-form', 'workspace'], ['welcome', 'welcome'], ['clear-panel', 'clear'], ['restore-panel', 'restore'], ['ask-panel', 'ask']]) {
    $('#' + id).classList.toggle('show', layer === name);
  }
  $('#suggest').classList.toggle('show', layer === 'omni' && suggestions.length > 0);
  omni.setAttribute('aria-expanded', String(layer === 'omni'));
  if (layer !== 'menu') { $('#menu').hidden = true; menuView = ''; }
  $('#dl-panel').hidden = !(layer === 'downloads' || (layer === 'menu' && menuInDownloads));
  if (layer !== 'bmmenu') closeFolderMenus(0);
  $('#bm-edit').hidden = layer !== 'bookmark';
}

function openLayer(name) {
  hidePreview();
  if (name !== 'menu') menuInDownloads = false;
  if (name === 'welcome') { renderWelcome(); setTimeout(() => $('#welcome-ok').focus(), 0); }
  layer = name;
  syncOverlay();
}

function closeLayer() {
  if (!layer) return;
  if (layer === 'menu' && menuInDownloads) { menuInDownloads = false; layer = 'downloads'; syncOverlay(); return; }
  const dismiss = layer === 'ask' ? askDismiss : null;
  askDismiss = null;
  if (layer === 'welcome') { S.firstRun = false; welcomeDone = true; post('welcome_done'); }
  // Fechar a pergunta sem escolher = não restaurar (continua no menu Histórico).
  if (layer === 'restore') post('restore_session', { yes: false });
  // Menu do buscador ou sugestões fechados sem escolher nada: o campo volta ao normal.
  if (layer === 'menu' || layer === 'omni') setTimeout(endSearch, 0);
  layer = null;
  suggestions = [];
  syncOverlay();
  if (dismiss) dismiss();
}

function onHostOverlay(mode) {
  if (mode === 'omni') { omni.focus(); omni.select(); }
  else if (mode === 'palette') openPalette();
  else if (mode === 'menu') mainMenu($('#btn-menu'));
  else if (mode === 'clear') openClearData();
  else if (mode === 'memory') { post('memory'); openLayer('memory'); renderMemory(); setTimeout(() => $('#btn-sleep-all').focus(), 0); }
}

$('#overlay').addEventListener('mousedown', (e) => {
  // Clique "na página" (fundo) fecha o que estiver aberto.
  if (restoring && !layer) { post('restore_done'); return; }
  if (['backdrop', 'dim', 'overlay', 'ntp', 'internal'].includes(e.target.id)) {
    if (layer === 'omni' && activeInput) activeInput.blur();
    closeLayer();
  }
});
addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && layer && layer !== 'omni') { e.preventDefault(); closeLayer(); }
});
for (const b of document.querySelectorAll('.close-panel')) b.addEventListener('click', closeLayer);

// ---------------------------------------------------------------- botões
$('#win-min').addEventListener('click', () => post('window', { action: 'minimize' }));
$('#win-max').addEventListener('click', () => post('window', { action: 'maximize' }));
$('#win-close').addEventListener('click', () => post('window', { action: 'close' }));
$('#btn-newtab').addEventListener('click', () => post('new_tab'));
$('#btn-back').addEventListener('click', () => post('back'));
$('#btn-forward').addEventListener('click', () => post('forward'));
$('#btn-reload').addEventListener('click', () => post(S.loading ? 'stop' : 'reload'));
$('#btn-menu').addEventListener('click', (e) => mainMenu(e.currentTarget));
$('#btn-shield').addEventListener('click', (e) => shieldMenu(e.currentTarget));
$('#btn-memory').addEventListener('click', () => onHostOverlay('memory'));
$('#btn-split').addEventListener('click', (e) => splitMenu(e.currentTarget));
$('#btn-star').addEventListener('click', () => { const t = activeTab(); if (layer === 'bookmark') $('#bm-edit').requestSubmit(); else if (t) post('bookmark_star', { url: t.url, title: t.title }); });
$('#ws-btn').addEventListener('click', (e) => workspaceMenu(e.currentTarget));
$('#btn-sleep-all').addEventListener('click', () => post('sleep_inactive'));
$('#welcome-ok').addEventListener('click', () => { closeLayer(); render(); });
$('#peek-open').addEventListener('click', () => { layer = null; post('peek_open_tab'); syncOverlay(); });
$('#peek-close').innerHTML = icon('close');
$('#peek-close').addEventListener('click', () => { closeLayer(); post('peek_close'); });

// ---------------------------------------------------------------- menus
// Com a página à vista, a interface só tem a altura da faixa de cima; ao abrir um menu ela cresce
// um instante depois. A posição é recalculada aí, senão o menu ficaria espremido no topo.
const placed = new Map();
function place(node, fn) { placed.set(node, fn); fn(); }
addEventListener('resize', () => { for (const [n, fn] of placed) { if (!n.isConnected || n.hidden) placed.delete(n); else fn(); } requestAnimationFrame(sendFloat); });

// Itens: '-' (linha), { info } (texto), { node } (elemento pronto), { label, run, key, icon, checked, off }
// ou { label, sub, view } (abre outra tela no lugar, com "voltar", como no menu do Firefox).
let menuStack = [], menuView = '';
function menuItem(it, checks) {
  if (it === '-') return el('hr');
  if (it.info) return el('div', { class: 'info', text: it.info });
  if (it.node) return it.zoom ? zoomRow() : it.node;
  const b = el('button', { role: 'menuitem', disabled: !!it.off, 'aria-haspopup': it.sub ? 'menu' : null }, checks ? el('span', { class: 'check', html: it.checked ? icon('check') : '' }) : null,
    it.badge ? el('span', { class: 'mi' }, engineBadge(it.badge)) : it.icon ? el('span', { class: 'mi', html: it.icon }) : 'favicon' in it ? faviconOf(it.favicon) : null,
    el('span', { class: 'label', text: it.label }), it.key ? el('span', { class: 'key', text: it.key }) : null, it.sub ? el('span', { class: 'go', html: icon('chevron-right') }) : null);
  b.addEventListener('click', (e) => {
    if (!it.sub) { closeLayer(); it.run(e); return; }
    menuStack.push({ items: it.sub, title: it.label, view: it.view });
    if (it.open) it.open();
    refillMenu(true);
  });
  return b;
}
function refillMenu(focus) {
  const m = $('#menu'), top = menuStack[menuStack.length - 1];
  if (!top || layer !== 'menu') return;
  menuView = top.view || '';
  const items = typeof top.items === 'function' ? top.items() : top.items;
  const nodes = items.map((it) => menuItem(it, items.some((x) => x.checked)));
  if (menuStack.length > 1) {
    const back = el('button', { class: 'back', 'aria-label': T.mBack }, el('span', { class: 'mi', html: icon('chevron-left') }), el('span', { class: 'label', text: top.title }));
    back.addEventListener('click', menuBack);
    nodes.unshift(back, el('hr'));
  }
  m.replaceChildren(...nodes);
  const fn = placed.get(m); if (fn) fn();
  if (focus) { const first = m.querySelector('button:not(:disabled):not(.back)'); if (first) first.focus(); }
}
function menuBack() { menuStack.pop(); refillMenu(true); }
function showMenu(items, x, y, anchorRight, cls = '') {
  const m = $('#menu');
  m.className = cls;
  m.scrollTop = 0;
  menuStack = [{ items }];
  openLayer('menu');
  m.hidden = false;
  refillMenu(true);
  place(m, () => {
    const r = m.getBoundingClientRect();
    const left = anchorRight ? x - r.width : x;
    m.style.left = Math.max(4, Math.min(left, innerWidth - r.width - 4)) + 'px';
    m.style.top = Math.max(4, Math.min(y, innerHeight - r.height - 4)) + 'px';
  });
}
document.addEventListener('mousedown', (e) => {
  if (layer === 'menu' && !e.target.closest('#menu') && !e.target.closest('[aria-haspopup]')) closeLayer();
});
$('#menu').addEventListener('keydown', (e) => {
  const items = [...$('#menu').querySelectorAll('button:not(:disabled)')];
  const i = items.indexOf(document.activeElement);
  if (e.key === 'ArrowDown') { e.preventDefault(); items[(i + 1) % items.length].focus(); }
  else if (e.key === 'ArrowUp') { e.preventDefault(); items[(i - 1 + items.length) % items.length].focus(); }
  else if (e.key === 'ArrowRight' && items[i] && items[i].querySelector('.go')) { e.preventDefault(); items[i].click(); }
  else if (e.key === 'ArrowLeft' && menuStack.length > 1) { e.preventDefault(); menuBack(); }
});
let menuOwner = null;
function toggleMenu(anchor, build) {
  if (layer === 'menu' && menuOwner === anchor) { closeLayer(); menuOwner = null; return; }
  menuOwner = anchor;
  build();
}

function splitMenu(anchor) {
  if (inSplit(S.activeTab)) { closeLayer(); post('unsplit'); return; }
  toggleMenu(anchor, () => {
    const r = anchor.getBoundingClientRect();
    const others = S.order.map(tabById).filter((t) => t && t.url && t.id !== S.activeTab);
    const items = [{ info: others.length ? T.splitPick : T.splitNone }];
    for (const t of others.slice(0, 12)) items.push({ label: tabTitle(t), run: () => post('split', { id: t.id }) });
    showMenu(items, r.right, r.bottom + 2, true);
  });
}

function shieldMenu(anchor) {
  toggleMenu(anchor, () => {
    const sh = S.shield || {};
    const r = anchor.getBoundingClientRect();
    const host = hostOf(S.url);
    const items = [{ info: sh.enabled && !sh.siteAllowed ? `${T.shieldOnSite(host)}. ${T.blocked(sh.blocked || 0)}` : sh.enabled ? T.shieldOffSite(host) : T.shieldOff }];
    if (sh.enabled) items.push({ label: sh.siteAllowed ? T.shieldTurnOnSite : T.shieldTurnOffSite, run: () => post('shield_site') });
    if (sh.enabled && !sh.siteAllowed) items.push({ label: T.pickElement, run: () => setTimeout(() => post('pick_element'), 0) });
    items.push('-', { label: sh.enabled ? T.shieldAllOff : T.shieldAllOn, run: () => post('shield_global') },
      { label: T.shieldSettings, run: () => post('open_settings', { section: 'bloqueador' }) });
    showMenu(items, r.right, r.bottom + 6, true);
  });
}

function popupMenu(anchor) {
  toggleMenu(anchor, () => {
    const sh = S.shield || {}, r = anchor.getBoundingClientRect(), host = hostOf(S.url), pops = sh.popups || [];
    const items = [{ info: sh.popupsAllowed ? T.popupsAllowed : T.popupsBlocked(pops.length) }];
    for (const u of pops.slice().reverse()) if (/^https?:/.test(u)) items.push({ icon: icon('external-link'), label: T.openPopup(hostOf(u)), run: () => post('open_blocked', { url: u }) });
    items.push('-', { label: sh.popupsAllowed ? T.popupsBlockSite(host) : T.popupsAllowSite(host), run: () => post('popup_site') });
    showMenu(items, r.right, r.bottom + 6, true);
  });
}

function workspaceMenu(anchor) {
  toggleMenu(anchor, () => {
    const r = anchor.getBoundingClientRect();
    const ws = S.workspaces.find((w) => w.id === S.activeWorkspace);
    showMenu([
      ...S.workspaces.map((w, i) => ({ icon: w.private ? icon('eye-off') : wsIcon(w.icon), label: `${w.name}${w.private ? ' — ' + T.privateBadge : w.isolated ? ' — ' + T.isolatedBadge : ''}`, checked: w.id === S.activeWorkspace, key: i < 9 ? `Ctrl+Shift+${i + 1}` : '', run: () => post('workspace_switch', { id: w.id }) })),
      '-',
      { icon: icon('plus'), label: T.newWorkspace, run: () => openWorkspaceForm(null) },
      ws && { icon: icon('pin'), label: T.editCurrentWorkspace, run: () => openWorkspaceForm(ws) },
    ].filter(Boolean), r.left, r.bottom + 4, false);
  });
}

function tabMenu(t, x, y) {
  if (!t) return;
  menuOwner = null;
  const items = [
    { label: T.newTab, key: 'Ctrl+T', run: () => post('new_tab') },
    '-',
    { label: t.muted ? T.unmute : T.mute, key: 'Ctrl+M', run: () => post('mute', { id: t.id, on: !t.muted }) },
    { label: t.pinned ? T.unpin : T.pin, run: () => post('pin', { id: t.id, on: !t.pinned }) },
    { label: T.duplicate, run: () => post('duplicate', { id: t.id }) },
    { label: T.keepAwake, checked: t.keepAwake, run: () => post('keep_awake', { id: t.id, on: !t.keepAwake }) },
  ];
  if (/^https?:/.test(t.url)) items.push({ label: T.bookmarkTab, run: () => post('bookmark_star', { url: t.url, title: tabTitle(t) }) });
  if (t.id !== S.activeTab && t.state !== 'discarded' && t.url) items.push({ label: T.sleepNow, run: () => post('sleep', { id: t.id }) });
  if (inSplit(t.id)) items.push({ label: T.unsplit, run: () => post('unsplit') });
  else if (t.url && t.id !== S.activeTab && activeTab() && activeTab().url) items.push({ label: T.splitWith, run: () => post('split', { id: t.id }) });
  const others = S.workspaces.filter((w) => w.id !== t.workspace);
  if (others.length) {
    items.push('-');
    for (const w of others) items.push({ icon: wsIcon(w.icon), label: `${T.moveTo} ${w.name}`, run: () => post('move_to_workspace', { id: t.id, workspace: w.id }) });
  }
  items.push('-', { label: T.closeTab, key: 'Ctrl+W', run: () => post('close', { id: t.id }) }, { label: T.closeOthers, run: () => post('close_others', { id: t.id }) });
  if (S.closedCount) items.push({ label: T.reopen, key: 'Ctrl+Shift+T', run: () => post('reopen_closed') });
  showMenu(items, x, y, false);
}

// ---------------------------------------------------------------- paleta (Ctrl+K)
let results = [];
let pSelected = 0;

function openPalette() {
  openLayer('palette');
  const input = $('#palette-input');
  input.placeholder = T.palettePlaceholder;
  input.value = '';
  histItems = [];
  composePalette(true);
  setTimeout(() => input.focus(), 0);
}

function commandList() {
  const t = activeTab();
  const sh = S.shield || {};
  return [
    { label: T.newTab, key: 'Ctrl+T', run: () => post('new_tab') },
    t && { label: T.closeTab, key: 'Ctrl+W', run: () => post('close', { id: t.id }) },
    S.closedCount && { label: T.reopen, key: 'Ctrl+Shift+T', run: () => post('reopen_closed') },
    t && t.url && { label: t.pinned ? T.unpin : T.pin, run: () => post('pin', { id: t.id, on: !t.pinned }) },
    t && t.url && { label: t.keepAwake ? T.allowSleep : T.keepAwake, run: () => post('keep_awake', { id: t.id, on: !t.keepAwake }) },
    t && t.url && { label: T.duplicate, run: () => post('duplicate', { id: t.id }) },
    { label: T.sleepInactive, run: () => post('sleep_inactive') },
    { label: T.memoryManager, key: 'Ctrl+Shift+M', keep: true, run: () => onHostOverlay('memory') },
    { label: T.newWorkspace, keep: true, run: () => openWorkspaceForm(null) },
    ...S.workspaces.filter((w) => w.id !== S.activeWorkspace).map((w) => ({ label: `${T.spaces}: ${w.name}`, run: () => post('workspace_switch', { id: w.id }) })),
    t && /^https?:/.test(t.url) && sh.enabled && { label: sh.siteAllowed ? T.shieldTurnOnSite : T.shieldTurnOffSite, run: () => post('shield_site') },
    { label: sh.enabled ? T.shieldAllOff : T.shieldAllOn, run: () => post('shield_global') },
    { label: T.historyPage, key: 'Ctrl+H', run: internal('history') },
    { label: T.downloads, key: 'Ctrl+J', run: internal('downloads') },
    { label: T.passwords, run: internal('passwords') },
    { label: T.settings, run: settingsAt('inicio') },
    { label: T.mNewWindow, key: 'Ctrl+N', run: () => post('new_window') },
    { label: T.mPrivate, key: 'Ctrl+Shift+P', run: () => post('new_window', { private: true }) },
    { label: T.mClear, key: 'Ctrl+Shift+Del', keep: true, run: () => openClearData() },
    t && t.url && { label: T.devtools, key: 'F12', run: () => post('dev_tools') },
  ].filter(Boolean);
}

function score(text, q) {
  const s = fold(text);
  if (!q) return 1;
  const i = s.indexOf(q);
  if (i === 0) return 100;
  if (i > 0) return 60 - Math.min(i, 50) / 10;
  let j = 0;
  for (const ch of s) if (ch === q[j]) j++;
  return j === q.length ? 20 : 0;
}

function composePalette(reset) {
  const raw = $('#palette-input').value;
  const q = fold(raw.trim());
  results = [];
  if (raw.trim()) results.push({ label: `${T.search}: ${raw.trim()}`, run: () => post('navigate', { text: raw, new_tab: !isNewTabPage() }) });
  results.push(...S.tabs.filter((t) => t.url).map((t) => ({ t, s: Math.max(score(t.title, q), score(t.url, q) * 0.8) }))
    .filter((x) => x.s > 0).sort((a, b) => b.s - a.s).slice(0, q ? 8 : 6)
    .map(({ t }) => ({ group: T.openTabs, label: tabTitle(t), sub: displayUrl(t.url), tab: t, run: () => post('activate', { id: t.id }) })));
  if (histItems.length && q) {
    const open = new Set(S.tabs.map((t) => t.url));
    results.push(...histItems.filter((h) => !open.has(h.url)).slice(0, 5)
      .map((h) => ({ group: T.history, label: h.title || displayUrl(h.url), sub: displayUrl(h.url), run: () => post('navigate', { text: h.url, new_tab: !isNewTabPage() }) })));
  }
  results.push(...commandList().map((c) => ({ c, s: score(c.label, q) })).filter((x) => x.s > 0).sort((a, b) => b.s - a.s)
    .slice(0, q ? 6 : 14).map(({ c }) => ({ group: T.commands, label: c.label, sub: c.key, run: c.run, keep: c.keep, isCommand: true })));
  if (reset || pSelected >= results.length) pSelected = 0;
  const nodes = [];
  let group;
  results.forEach((r, i) => {
    if (r.group && r.group !== group) { group = r.group; nodes.push(el('li', { class: 'group', role: 'presentation', text: group })); }
    const li = el('li', { role: 'option', id: `opt-${i}`, 'aria-selected': String(i === pSelected) });
    if (r.tab) li.append(favicon(r.tab));
    li.append(el('span', { class: 'main', text: r.label }));
    if (r.sub) li.append(r.isCommand ? el('kbd', { class: 'sub', text: r.sub }) : el('span', { class: 'sub', text: r.sub }));
    li.addEventListener('mousemove', () => { if (pSelected !== i) { pSelected = i; markPalette(); } });
    li.addEventListener('click', () => runResult(i));
    nodes.push(li);
  });
  $('#palette-list').replaceChildren(...nodes);
  markPalette();
}
function markPalette() {
  for (const o of document.querySelectorAll('#palette-list [role=option]')) o.setAttribute('aria-selected', String(o.id === `opt-${pSelected}`));
  const cur = document.getElementById(`opt-${pSelected}`);
  $('#palette-input').setAttribute('aria-activedescendant', cur ? cur.id : '');
  if (cur) cur.scrollIntoView({ block: 'nearest' });
}
function runResult(i) {
  const r = results[i];
  if (!r) return;
  if (!r.keep) closeLayer();
  r.run();
}
$('#palette-input').addEventListener('input', () => {
  histItems = []; histSeq++;
  const v = $('#palette-input').value;
  if (v.trim()) post('history_query', { q: v, seq: histSeq });
  composePalette(true);
});
$('#palette-input').addEventListener('keydown', (e) => {
  if (e.key === 'ArrowDown') { e.preventDefault(); pSelected = Math.min(pSelected + 1, results.length - 1); markPalette(); }
  else if (e.key === 'ArrowUp') { e.preventDefault(); pSelected = Math.max(pSelected - 1, 0); markPalette(); }
  else if (e.key === 'Enter') { e.preventDefault(); runResult(pSelected); }
});

// ---------------------------------------------------------------- espaços
let editingWs = null;
let chosenIcon = WS_ICONS[0];
function openWorkspaceForm(ws) {
  editingWs = ws;
  chosenIcon = ws && LUCIDE[ws.icon] ? ws.icon : WS_ICONS[S.workspaces.length % WS_ICONS.length];
  $('#ws-title').textContent = ws ? T.editWorkspace : T.newWorkspace;
  $('#ws-name').value = ws ? ws.name : '';
  $('#ws-delete').hidden = !ws || S.workspaces.length <= 1;
  // Isolamento só na criação (mudar depois exigiria recarregar todas as abas do espaço).
  $('#ws-kind').hidden = !!ws;
  $('#ws-isolated').checked = false;
  $('#ws-private').checked = false;
  $('#ws-icons').replaceChildren(...WS_ICONS.map((ic, i) => {
    const b = el('button', { role: 'radio', 'aria-checked': String(ic === chosenIcon), html: icon(ic), 'aria-label': WS_ICON_NAMES[lang][i], 'data-icon': ic });
    b.addEventListener('click', () => { chosenIcon = ic; for (const x of $('#ws-icons').children) x.setAttribute('aria-checked', String(x.dataset.icon === ic)); });
    return b;
  }));
  openLayer('workspace');
  setTimeout(() => $('#ws-name').focus(), 0);
}
function saveWorkspace() {
  const name = $('#ws-name').value.trim();
  if (editingWs) post('workspace_rename', { id: editingWs.id, name, icon: chosenIcon });
  else post('workspace_create', { name, icon: chosenIcon, isolated: $('#ws-isolated').checked, private: $('#ws-private').checked });
  closeLayer();
}
$('#ws-save').addEventListener('click', saveWorkspace);
$('#ws-private').addEventListener('change', () => { if ($('#ws-private').checked) $('#ws-isolated').checked = true; });
$('#ws-name').addEventListener('keydown', (e) => { if (e.key === 'Enter') saveWorkspace(); });
$('#ws-delete').addEventListener('click', () => { if (editingWs) post('workspace_delete', { id: editingWs.id }); closeLayer(); });

// ---------------------------------------------------------------- boas-vindas
// Escolha de idioma já na tela de boas-vindas.
for (const b of document.querySelectorAll('#welcome-lang button')) {
  b.addEventListener('click', () => post('set_language', { lang: b.dataset.lang }));
}

function renderWelcome() {
  for (const b of document.querySelectorAll('#welcome-lang button')) b.setAttribute('aria-pressed', String((lang === 'pt') === (b.dataset.lang === 'pt-BR')));
  $('#welcome-title').textContent = T.welcome;
  $('#welcome-ok').textContent = T.start;
  $('#welcome-tips').replaceChildren(...T.tips.map(([em, title, text]) =>
    el('li', {}, el('span', { class: 'em', html: icon(em) }), el('div', {}, el('b', { text: title }), el('span', { text })))));
}

// ---------------------------------------------------------------- barra de informações (avisos)
// Avisos aparecem numa faixa abaixo da barra de ferramentas (como as "infobars" do Chrome),
// empurrando a página para baixo em vez de cobri-la.
let infoTimer = 0;
function showInfo(text, ms = 6000) {
  $('#infobar-text').textContent = text;
  const bar = $('#infobar');
  if (bar.hidden) { bar.hidden = false; updateBand(); }
  syncOverlay();
  clearTimeout(infoTimer);
  infoTimer = setTimeout(hideInfo, ms);
}
function hideInfo() {
  const bar = $('#infobar');
  if (bar.hidden) return;
  bar.hidden = true;
  updateBand();
  syncOverlay();
}
$('#infobar-close').addEventListener('click', hideInfo);

