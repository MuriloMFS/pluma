// ---------------------------------------------------------------- menu principal
// Mesma ordem e agrupamento do menu do Firefox; itens com seta abrem uma segunda tela no lugar.
Object.assign(STRINGS.pt, {
  mBack: 'Voltar', mDefault: 'Tornar o Pluma o navegador padrão', mNewWindow: 'Nova janela', mPrivate: 'Nova janela privativa',
  tabsOf: (d) => `Abas de ${d}`, mBookmarkAll: 'Salvar todas as abas nos favoritos',
  mRecent: 'Páginas recentes', mPrevious: 'Restaurar sessão anterior',
  rsTitle: 'Restaurar as abas?', rsText: 'O Pluma foi fechado de forma inesperada. Estas abas estavam abertas:', rsMore: (n) => n === 1 ? 'e mais 1 aba' : `e mais ${n} abas`, rsNo: 'Não restaurar', rsYes: (n) => n === 1 ? 'Restaurar 1 aba' : `Restaurar ${n} abas`, mManageHistory: 'Gerenciar histórico', mClear: 'Limpar dados de navegação…', mNoHistory: 'Nada no histórico ainda.',
  mExtensions: 'Extensões', mPrint: 'Imprimir…', mSave: 'Salvar página como…', mTranslate: 'Traduzir página (Google)', mFind: 'Procurar na página…', mZoom: 'Zoom', mZoomIn: 'Ampliar', mZoomOut: 'Reduzir', mZoomReset: 'Voltar ao zoom padrão', mFullscreen: 'Tela cheia (F11)',
  mTools: 'Mais ferramentas', mHelp: 'Ajuda', mQuit: 'Sair', mBar: 'Personalizar barra de ferramentas…', mTasks: 'Gerenciador de tarefas', mReader: 'Modo leitura', mShortcuts: 'Atalhos de teclado', mAbout: 'Sobre o Pluma', mData: 'Abrir pasta de dados', mAllBookmarks: 'Todos os favoritos',
  privateTitleNtp: 'Janela privativa', privateTextNtp: 'O Pluma não guarda o histórico, os cookies nem o que você pesquisar aqui. Favoritos e arquivos baixados ficam. Seu provedor de internet e os sites ainda podem ver sua visita.',
});
Object.assign(STRINGS.en, {
  mBack: 'Back', mDefault: 'Make Pluma the default browser', mNewWindow: 'New window', mPrivate: 'New private window',
  tabsOf: (d) => `Tabs from ${d}`, mBookmarkAll: 'Bookmark all tabs',
  mRecent: 'Recent pages', mPrevious: 'Restore previous session',
  rsTitle: 'Restore your tabs?', rsText: 'Pluma closed unexpectedly. These tabs were open:', rsMore: (n) => n === 1 ? 'and 1 more tab' : `and ${n} more tabs`, rsNo: "Don't restore", rsYes: (n) => n === 1 ? 'Restore 1 tab' : `Restore ${n} tabs`, mManageHistory: 'Manage history', mClear: 'Clear browsing data…', mNoHistory: 'Nothing in history yet.',
  mExtensions: 'Extensions', mPrint: 'Print…', mSave: 'Save page as…', mTranslate: 'Translate page (Google)', mFind: 'Find in page…', mZoom: 'Zoom', mZoomIn: 'Zoom in', mZoomOut: 'Zoom out', mZoomReset: 'Reset to default zoom', mFullscreen: 'Full screen (F11)',
  mTools: 'More tools', mHelp: 'Help', mQuit: 'Exit', mBar: 'Customize toolbar…', mTasks: 'Task manager', mReader: 'Reader mode', mShortcuts: 'Keyboard shortcuts', mAbout: 'About Pluma', mData: 'Open data folder', mAllBookmarks: 'All bookmarks',
  privateTitleNtp: 'Private window', privateTextNtp: 'Pluma does not keep the history, cookies or searches you make here. Bookmarks and downloaded files stay. Your internet provider and the sites can still see your visit.',
});

const later = (fn) => () => setTimeout(fn, 0); // abre outro painel depois de o menu fechar
const internal = (page) => () => post('open_internal', { page });
const settingsAt = (section) => () => post('open_settings', { section });

function historyMenu() {
  return [
    { label: T.reopen, key: 'Ctrl+Shift+T', off: !S.closedCount, run: () => post('reopen_closed') },
    { label: T.mPrevious, off: !S.hasPrevious, run: () => post('restore_session', { yes: true }) },
    { label: T.mClear, key: 'Ctrl+Shift+Del', run: later(openClearData) }, '-',
    { info: T.mRecent },
    ...(HSMENU.length ? HSMENU.map((h) => ({ favicon: h.icon || '', label: h.title || displayUrl(h.url), run: (e) => post('navigate', { text: h.url, new_tab: !!(e && e.ctrlKey) }) })) : [{ info: T.mNoHistory }]), '-',
    { label: T.mManageHistory, key: 'Ctrl+H', run: internal('history') },
  ];
}
function bookmarksMenuItems(r) {
  const items = bmChildren(BM_BAR).concat(bmChildren(BM_OTHER)).filter((b) => !b.folder).slice(0, 12);
  return [
    S.url && /^https?:/.test(S.url) ? { label: S.bookmarked ? T.bookmarkEditThis.replace(/ \(.*/, '') : T.bookmarkAdd.replace(/ \(.*/, ''), key: 'Ctrl+D', run: later(() => $('#btn-star').click()) } : null,
    S.tabs.some((t) => /^https?:/.test(t.url)) ? { label: T.mBookmarkAll, key: 'Ctrl+Shift+D', run: () => post('bookmark_all', { title: T.tabsOf(new Date().toLocaleDateString(localeTag())) }) } : null,
    { label: T.showBookmarksBar, key: 'Ctrl+Shift+B', checked: !!SET.bookmarksBar, run: () => post('set_bookmarks_bar', { on: !SET.bookmarksBar }) },
    { label: T.importBookmarks, run: later(() => askImport(r.right, r.bottom + 2, true)) },
    ...(items.length ? ['-', ...items.map((b) => ({ favicon: b.icon || '', label: b.title, run: (e) => openBookmark(b, !!(e && e.ctrlKey)) }))] : []), '-',
    { label: T.manageBookmarks, key: 'Ctrl+Shift+O', run: settingsAt('favoritos') },
  ].filter(Boolean);
}
function spacesMenu() {
  const ws = S.workspaces.find((w) => w.id === S.activeWorkspace);
  return [
    ...S.workspaces.map((w, i) => ({ icon: w.private ? icon('eye-off') : wsIcon(w.icon), label: w.name, checked: w.id === S.activeWorkspace, key: i < 9 ? `Ctrl+Shift+${i + 1}` : '', run: () => post('workspace_switch', { id: w.id }) })), '-',
    { label: T.newWorkspace, run: later(() => openWorkspaceForm(null)) }, ws ? { label: T.editCurrentWorkspace, run: later(() => openWorkspaceForm(ws)) } : null,
  ].filter(Boolean);
}
function toolsMenu() {
  const web = /^https?:/.test(S.url || ''), sh = S.shield || {};
  return [
    { label: T.mBar, run: settingsAt('aparencia') }, '-',
    { label: T.commandPalette, key: 'Ctrl+K', run: later(openPalette) },
    { label: T.mReader, key: 'F9', off: !(S.readerable || S.reader), checked: !!S.reader, run: () => post('reader') },
    { label: T.splitButton, off: !web, run: later(() => splitMenu($('#btn-split').hidden ? $('#btn-menu') : $('#btn-split'))) },
    { label: T.pickElement, off: !web || !sh.enabled || sh.siteAllowed, run: later(() => post('pick_element')) }, '-',
    { label: T.memoryManager, key: 'Ctrl+Shift+M', run: later(() => onHostOverlay('memory')) },
    { label: T.sleepInactive, run: () => post('sleep_inactive') },
    { label: T.mTasks, key: 'Shift+Esc', run: () => post('task_manager') }, '-',
    { label: T.devtools, key: 'F12', off: !web, run: () => post('dev_tools') },
  ];
}
function zoomRow() {
  const web = !!S.url && !S.url.startsWith('pluma://');
  const b = (name, label, run, cls) => { const x = iconBtn(name, label, run, cls); x.disabled = !web; return x; };
  const pct = el('button', { class: 'pct', title: T.mZoomReset, text: `${S.zoom || 100}%`, disabled: !web, onclick: () => post('zoom', { step: 0 }) });
  return el('div', { class: 'zoom-row' }, el('span', { class: 'label', text: T.mZoom }), b('minus', T.mZoomOut, () => post('zoom', { step: -1 })), pct, b('plus', T.mZoomIn, () => post('zoom', { step: 1 })),
    b('maximize', T.mFullscreen, () => { closeLayer(); post('fullscreen'); }, 'full'));
}

function mainMenu(anchor) {
  toggleMenu(anchor, () => {
    const r = anchor.getBoundingClientRect(), web = /^https?:/.test(S.url || '');
    const makeDef = el('button', { class: 'menu-card', role: 'menuitem' }, el('span', { html: LOGO_MARK }), el('span', { class: 'label', text: T.mDefault }));
    makeDef.addEventListener('click', () => { closeLayer(); makeDefault(); });
    showMenu([
      SET.isDefault || S.window !== 'main' ? null : { node: makeDef },
      { label: T.newTab, key: 'Ctrl+T', run: () => post('new_tab') },
      { label: T.mNewWindow, key: 'Ctrl+N', run: () => post('new_window') },
      { label: T.mPrivate, key: 'Ctrl+Shift+P', run: () => post('new_window', { private: true }) }, '-',
      { label: T.historyPage, view: 'history', sub: historyMenu, open: () => post('history_page', { limit: 10, menu: true }) },
      { label: T.bookmarksMenu, view: 'bookmarks', sub: () => bookmarksMenuItems(r) },
      { label: T.spaces, view: 'spaces', sub: spacesMenu },
      { label: T.downloads, key: 'Ctrl+J', run: internal('downloads') },
      { label: T.passwords, run: internal('passwords') },
      { label: T.mExtensions, key: 'Ctrl+Shift+A', run: settingsAt('extensoes') }, '-',
      { label: T.mPrint, key: 'Ctrl+P', off: !web, run: () => post('print') },
      { label: T.mSave, key: 'Ctrl+S', off: !web, run: () => post('save_page') },
      { label: T.mTranslate, off: !web, run: () => post('translate') },
      { label: T.mFind, key: 'Ctrl+F', off: !web, run: () => post('find_in_page') },
      { node: zoomRow(), zoom: true }, '-',
      { label: T.settings, run: settingsAt('inicio') },
      { label: T.mTools, view: 'tools', sub: toolsMenu },
      { label: T.mHelp, view: 'help', sub: () => [{ label: T.mShortcuts, key: 'F1', run: settingsAt('ajuda') }, { label: T.mData, run: () => post('open_data_dir') }, { label: T.mAbout, run: settingsAt('sobre') }] }, '-',
      { label: T.mQuit, key: 'Ctrl+Shift+Q', run: () => post('quit') },
    ].filter(Boolean), r.right, r.bottom + 2, true, 'app');
  });
}

// ---------------------------------------------------------------- "Restaurar as abas?"
// Só depois de um fechamento inesperado (ver `offer_restore` em features.rs).
function askRestore(m) {
  const more = m.count - m.items.length;
  const yes = el('button', { class: 'primary', text: T.rsYes(m.count), onclick: () => { layer = null; syncOverlay(); post('restore_session', { yes: true }); } });
  $('#restore-panel').replaceChildren(el('h2', { id: 'restore-title', text: T.rsTitle }), el('p', { class: 'set-hint', text: T.rsText }),
    el('div', { class: 'rs-list' }, ...m.items.map((t) => el('div', { class: 'rs' }, faviconOf(t.icon), el('b', { text: t.title || displayUrl(t.url) }), el('span', { text: hostOf(t.url) }))), more > 0 ? el('div', { class: 'rs more', text: T.rsMore(more) }) : null),
    el('div', { class: 'actions' }, el('span', { class: 'spacer' }), el('button', { text: T.rsNo, onclick: closeLayer }), yes));
  openLayer('restore');
  setTimeout(() => yes.focus(), 0);
}
chrome.webview.addEventListener('message', (ev) => { if (ev.data.type === 'restoreOffer') askRestore(ev.data); });
