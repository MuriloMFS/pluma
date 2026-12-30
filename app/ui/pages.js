// ---------------------------------------------------------------- textos das partes novas
Object.assign(STRINGS.pt, {
  searchWith: 'Pesquisar com', searchSettings: 'Configurações de busca', searchInSites: 'Pesquisar em sites',
  siteHint: 'Não são buscadores da web: pesquisam dentro de um site. Use o atalho na barra de endereço (ex.: @yt lofi) ou escolha no seletor de buscador.',
  searchModes: { bookmarks: 'Favoritos', tabs: 'Abas', history: 'Histórico' },
  settings: 'Configurações', bookmarksMenu: 'Favoritos', showBookmarksBar: 'Mostrar barra de favoritos', manageBookmarks: 'Gerenciar favoritos',
  extensions: 'Extensões', bookmarkAdd: 'Adicionar aos favoritos (Ctrl+D)', bookmarkRemove: 'Remover dos favoritos (Ctrl+D)',
  openNewTab: 'Abrir em nova aba', rename: 'Renomear', remove: 'Remover', newName: 'Novo nome',
  setLanguage: 'Idioma da interface', setLanguageHint: 'Por padrão, o mesmo do Windows.',
  setEngine: 'Buscador padrão', setEngineHint: 'Usado na barra de endereço e na Nova aba. Para usar outro só uma vez, clique no ícone do buscador ou digite o atalho (ex.: @yt gatos).',
  keyword: 'Atalho', setBar: 'Barra de favoritos', setBarHint: 'Fica abaixo da barra de endereço (Ctrl+Shift+B).',
  noBookmarks: 'Nenhum favorito ainda. Use a estrela na barra de endereço ou Ctrl+D.', emptyFolder: '(vazia)',
  bookmarkEditThis: 'Editar este favorito (Ctrl+D)', bmAdded: 'Favorito adicionado', bmEditing: 'Editar favorito', bmEditFolder: 'Editar pasta', bmNew: 'Adicionar favorito', bmNewFolder: 'Nova pasta',
  bmName: 'Nome', bmUrl: 'Endereço', bmFolder: 'Pasta', bmBar: 'Barra de favoritos', bmOther: 'Outros favoritos', bmMore: 'Mostrar mais favoritos', bmNewFolderIn: 'Nova pasta…',
  done: 'Concluído', edit: 'Editar…', deleteIt: 'Excluir', openAll: (n) => `Abrir todos (${n})`, addPage: 'Adicionar favorito…', addFolder: 'Adicionar pasta…',
  importBookmarks: 'Importar favoritos…', importFrom: 'Importar favoritos de', importFile: 'Arquivo HTML…', importHide: 'Tirar este botão da barra', hideBar: 'Ocultar barra de favoritos',
  pvSleeping: 'Dormindo para liberar memória', pvAudio: 'Tocando áudio', pvUnsaved: 'Com texto digitado e não enviado',
  removeShortcut: 'Tirar dos atalhos', totalBlocked: (n) => `${n} anúncios e rastreadores bloqueados`,
  defaultTitle: 'Usar o Pluma como navegador padrão?', defaultText: 'Links de outros programas passam a abrir aqui.', makeDefault: 'Tornar padrão', notNow: 'Agora não', neverAsk: 'Não perguntar mais',
  defaultStep: 'Na janela do Windows que abriu, clique em "Definir padrão" ao lado de Pluma.',
  setDefault: 'Navegador padrão', setDefaultYes: 'O Pluma já é o seu navegador padrão.', setDefaultNo: 'Hoje os links de outros programas abrem em outro navegador.',
  dangerTitle: 'Página bloqueada', dangerText: (h) => `${h} está numa lista de sites de golpe, programas maliciosos ou anúncios.`, openAnyway: 'Abrir mesmo assim', understood: 'Entendi',
  popupsBlocked: (n) => n === 1 ? '1 pop-up bloqueado nesta página' : `${n} pop-ups bloqueados nesta página`, popupsAllowed: 'Pop-ups permitidos neste site',
  openPopup: (h) => `Abrir ${h}`, popupsAllowSite: (h) => `Permitir pop-ups em ${h}`, popupsBlockSite: (h) => `Voltar a bloquear pop-ups em ${h}`,
  pickElement: 'Bloquear um elemento da página…', shieldSettings: 'Configurações do bloqueador',
  lists: 'Listas de filtros', listsHint: 'Baixadas direto das equipes que as mantêm e atualizadas sozinhas a cada 2 dias.',
  groups: { ads: ['Anúncios', 'Banners, vídeos e pop-ups de anúncio.'], privacy: ['Rastreadores', 'Scripts que acompanham você entre sites.'], security: ['Sites perigosos', 'Golpes e programas maliciosos.'], regional: ['Sites em português', 'Anúncios comuns no Brasil e em Portugal.'], annoyances: ['Avisos de cookies', 'Esconde as faixas de consentimento. Pode atrapalhar alguns sites.'] },
  updated: (d) => `Atualizadas em ${d}`, updating: 'Baixando e preparando as listas…', builtinOnly: 'Sem conexão com as listas: usando só as regras embutidas.', updateNow: 'Atualizar agora',
  popupSites: 'Sites com pop-ups permitidos', noPopupSites: 'Nenhum. Pop-ups de anúncio são barrados em todos os sites.',
  hiddenEls: 'Elementos que você escondeu', noHidden: 'Nenhum. Clique com o botão direito numa página e escolha "Bloquear elemento".', hiddenCount: (n) => n === 1 ? '1 elemento' : `${n} elementos`, showAgain: 'Mostrar de novo',
  setShield: 'Bloquear anúncios e rastreadores', setShieldHint: 'Em todos os sites, exceto os liberados abaixo.',
  allowed: 'Sites com bloqueio desligado', noAllowed: 'Nenhum. Para liberar um site, use o escudo na barra de endereço.',
  clearHistory: 'Apagar histórico', historyCount: (n) => `${n} página(s) no histórico (só neste computador).`,
  memMode: 'Economia de memória', memModes: {
    auto: ['Automático (recomendado)', 'Ajusta-se à RAM do computador.'],
    max: ['Máxima', 'Abas dormem cedo. Ideal para PCs com 4 GB ou menos.'],
    balanced: ['Equilibrado', 'Abas ficam acordadas por mais tempo.'],
    off: ['Desligado', 'Abas nunca dormem sozinhas (usa mais memória).'],
  },
  extHint: 'O Pluma carrega extensões descompactadas (a pasta com manifest.json). Extensões da Chrome Web Store podem ser baixadas e extraídas numa pasta. Elas funcionam no espaço principal (não nos espaços isolados ou privados).',
  extLoad: 'Carregar extensão (pasta)…', noExtensions: 'Nenhuma extensão instalada.', extOn: 'Ativada', extOff: 'Desativada',
  extPopup: 'Abrir', extOptions: 'Opções',
  about: (v) => `Pluma ${v} — navegador leve, motor WebView2.`, licenses: 'Licenças de terceiros: Lucide (ISC/MIT), adblock-rust (MPL-2.0). Listas de filtros: EasyList, uBlock Origin, AdGuard e Peter Lowe.', dataFolder: 'Pasta de dados',
});
Object.assign(STRINGS.en, {
  searchWith: 'Search with', searchSettings: 'Search settings', searchInSites: 'Search in sites',
  siteHint: 'These are not web search engines: they search inside one site. Use the keyword in the address bar (e.g. @yt lofi) or pick it in the engine selector.',
  searchModes: { bookmarks: 'Bookmarks', tabs: 'Tabs', history: 'History' },
  settings: 'Settings', bookmarksMenu: 'Bookmarks', showBookmarksBar: 'Show bookmarks bar', manageBookmarks: 'Manage bookmarks',
  extensions: 'Extensions', bookmarkAdd: 'Bookmark this page (Ctrl+D)', bookmarkRemove: 'Remove bookmark (Ctrl+D)',
  openNewTab: 'Open in new tab', rename: 'Rename', remove: 'Remove', newName: 'New name',
  setLanguage: 'Interface language', setLanguageHint: 'By default, the same as Windows.',
  setEngine: 'Default search engine', setEngineHint: 'Used in the address bar and the New tab. To use another one just once, click the engine icon or type its keyword (e.g. @yt cats).',
  keyword: 'Keyword', setBar: 'Bookmarks bar', setBarHint: 'Shown below the address bar (Ctrl+Shift+B).',
  noBookmarks: 'No bookmarks yet. Use the star in the address bar or Ctrl+D.', emptyFolder: '(empty)',
  bookmarkEditThis: 'Edit this bookmark (Ctrl+D)', bmAdded: 'Bookmark added', bmEditing: 'Edit bookmark', bmEditFolder: 'Edit folder', bmNew: 'Add bookmark', bmNewFolder: 'New folder',
  bmName: 'Name', bmUrl: 'URL', bmFolder: 'Folder', bmBar: 'Bookmarks bar', bmOther: 'Other bookmarks', bmMore: 'Show more bookmarks', bmNewFolderIn: 'New folder…',
  done: 'Done', edit: 'Edit…', deleteIt: 'Delete', openAll: (n) => `Open all (${n})`, addPage: 'Add bookmark…', addFolder: 'Add folder…',
  importBookmarks: 'Import bookmarks…', importFrom: 'Import bookmarks from', importFile: 'HTML file…', importHide: 'Remove this button from the bar', hideBar: 'Hide bookmarks bar',
  pvSleeping: 'Sleeping to free memory', pvAudio: 'Playing audio', pvUnsaved: 'Has typed text not sent yet',
  removeShortcut: 'Remove shortcut', totalBlocked: (n) => `${n} ads and trackers blocked`,
  defaultTitle: 'Use Pluma as your default browser?', defaultText: 'Links from other apps will open here.', makeDefault: 'Make default', notNow: 'Not now', neverAsk: "Don't ask again",
  defaultStep: 'In the Windows window that opened, click "Set default" next to Pluma.',
  setDefault: 'Default browser', setDefaultYes: 'Pluma is already your default browser.', setDefaultNo: 'Links from other apps currently open in another browser.',
  dangerTitle: 'Page blocked', dangerText: (h) => `${h} is on a list of scam, malware or ad sites.`, openAnyway: 'Open anyway', understood: 'Got it',
  popupsBlocked: (n) => n === 1 ? '1 pop-up blocked on this page' : `${n} pop-ups blocked on this page`, popupsAllowed: 'Pop-ups allowed on this site',
  openPopup: (h) => `Open ${h}`, popupsAllowSite: (h) => `Allow pop-ups on ${h}`, popupsBlockSite: (h) => `Block pop-ups on ${h} again`,
  pickElement: 'Block an element on the page…', shieldSettings: 'Blocker settings',
  lists: 'Filter lists', listsHint: 'Downloaded straight from the teams that maintain them and updated automatically every 2 days.',
  groups: { ads: ['Ads', 'Banners, video ads and ad pop-ups.'], privacy: ['Trackers', 'Scripts that follow you across sites.'], security: ['Dangerous sites', 'Scams and malware.'], regional: ['Portuguese-language sites', 'Ads common in Brazil and Portugal.'], annoyances: ['Cookie notices', 'Hides consent banners. May break some sites.'] },
  updated: (d) => `Updated on ${d}`, updating: 'Downloading and preparing the lists…', builtinOnly: 'Could not reach the lists: using built-in rules only.', updateNow: 'Update now',
  popupSites: 'Sites allowed to open pop-ups', noPopupSites: 'None. Ad pop-ups are stopped on every site.',
  hiddenEls: 'Elements you have hidden', noHidden: 'None. Right-click a page and choose "Block element".', hiddenCount: (n) => n === 1 ? '1 element' : `${n} elements`, showAgain: 'Show again',
  setShield: 'Block ads and trackers', setShieldHint: 'On every site except the ones allowed below.',
  allowed: 'Sites with blocking off', noAllowed: 'None. To allow a site, use the shield in the address bar.',
  clearHistory: 'Clear history', historyCount: (n) => `${n} page(s) in history (only on this computer).`,
  memMode: 'Memory saving', memModes: {
    auto: ['Automatic (recommended)', 'Adapts to the computer RAM.'],
    max: ['Maximum', 'Tabs sleep early. Best for PCs with 4 GB or less.'],
    balanced: ['Balanced', 'Tabs stay awake longer.'],
    off: ['Off', 'Tabs never sleep on their own (uses more memory).'],
  },
  extHint: 'Pluma loads unpacked extensions (the folder with manifest.json). Chrome Web Store extensions can be downloaded and extracted into a folder. They work in the main space (not in isolated or private spaces).',
  extLoad: 'Load extension (folder)…', noExtensions: 'No extensions installed.', extOn: 'On', extOff: 'Off',
  extPopup: 'Open', extOptions: 'Options',
  about: (v) => `Pluma ${v} — lightweight browser, WebView2 engine.`, licenses: 'Third-party licenses: Lucide (ISC/MIT), adblock-rust (MPL-2.0). Filter lists: EasyList, uBlock Origin, AdGuard and Peter Lowe.', dataFolder: 'Data folder',
});

// ---------------------------------------------------------------- logo
// Logo: moeda verde-floresta com pena marfim (mesmo desenho do ícone do app, assets/pluma-logo.svg).
const LOGO_MARK = '<svg class="logo-mark" viewBox="0 0 64 64" aria-hidden="true"><defs><clipPath id="plumaVane"><path d="M0 12C-5.6 10-9.2 3.6-9.2-4.6C-9.2-13.2-5.2-21.2 0.9-26.6C5.2-21.2 7.2-13.6 6.8-5.6C6.4 3 3.7 9.6 0 12Z"/></clipPath></defs><circle cx="32" cy="32" r="30" fill="#173f31"/><circle cx="32" cy="32" r="26.6" fill="none" stroke="#2f6b53" stroke-width="1.1"/><g transform="translate(31.6 33) rotate(38)"><path d="M0 12C-5.6 10-9.2 3.6-9.2-4.6C-9.2-13.2-5.2-21.2 0.9-26.6C5.2-21.2 7.2-13.6 6.8-5.6C6.4 3 3.7 9.6 0 12Z" fill="#eee8d8"/><g clip-path="url(#plumaVane)" stroke="#173f31" stroke-linecap="round" fill="none"><path d="M0.1 13C0.2 2-0.1-12 0.9-25" stroke-width="1.5"/><path d="M-12-1.5L-0.6-7.6M-12-12.8L-0.4-18M10 0.4L0.7-4.6" stroke-width="1.35"/></g><path d="M0 11.6C0 15.5-0.2 19.6-0.6 22.6" fill="none" stroke="#eee8d8" stroke-width="2.1" stroke-linecap="round"/></g></svg>';
$('#ntp-mark').innerHTML = LOGO_MARK;

// ---------------------------------------------------------------- favoritos
let EXTS = null;

// Árvore: cada item tem `parent` (barra, outros ou uma pasta); a ordem é a da lista.
const BM_BAR = 0, BM_OTHER = 4000000000;
let bmVersion = 0, bmIcons = {}, bmDrawn = '';
function setBookmarks(m) {
  bmIcons = m.icons || {};
  BOOKMARKS = m.items.map((b) => ({ ...b, icon: bmIcons[b.host] }));
  bmVersion++;
}
const bmChildren = (id) => BOOKMARKS.filter((b) => b.parent === id);
const bmById = (id) => BOOKMARKS.find((b) => b.id === id);
const bmIcon = (b) => b.icon && !b.folder
  ? el('span', { class: 'bm-fav', 'aria-hidden': 'true' }, el('img', { src: b.icon, alt: '', draggable: 'false' }))
  : el('span', { class: 'bm-fav', 'aria-hidden': 'true', html: icon(b.folder ? 'folder' : 'globe') });
const openBookmark = (b, newTab) => post('navigate', { text: b.url, new_tab: !!newTab });

function renderBookmarksBar() {
  const bar = $('#bookmarks-bar');
  const show = !!SET.bookmarksBar;
  const was = !bar.hidden;
  const key = [bmVersion, show, lang, SET.importDone].join('|');
  if (key === bmDrawn) return;
  bmDrawn = key;
  bar.hidden = !show;
  if (show) {
    const list = el('div', { id: 'bm-list' });
    if (!SET.importDone) {
      const imp = el('button', { class: 'bm', title: T.importBookmarks }, el('span', { class: 'bm-fav', html: icon('import') }), el('span', { class: 'bm-title', text: T.importBookmarks }));
      imp.addEventListener('click', () => { const r = imp.getBoundingClientRect(); askImport(r.left, r.bottom + 3); });
      imp.addEventListener('contextmenu', (e) => { e.preventDefault(); e.stopPropagation(); menuOwner = null; showMenu([{ icon: icon('x'), label: T.importHide, run: () => post('bookmark_import_hide') }], e.clientX, e.clientY, false); });
      list.append(imp);
    }
    const items = bmChildren(BM_BAR);
    list.append(...items.map(barItem));
    if (!items.length && SET.importDone) list.append(el('span', { class: 'bm-empty', text: T.noBookmarks }));
    const more = el('button', { id: 'bm-more', class: 'bm-more', title: T.bmMore, 'aria-label': T.bmMore, 'aria-haspopup': 'menu', html: icon('chevrons-right') });
    more.addEventListener('click', () => toggleFolderMenu(more, 'more'));
    more.addEventListener('mouseenter', () => { if (layer === 'bmmenu') openFolderMenu(more, 'more', 0); });
    const other = el('button', { class: 'bm', title: T.bmOther, 'aria-haspopup': 'menu' }, el('span', { class: 'bm-fav', html: icon('folder') }), el('span', { class: 'bm-title', text: T.bmOther }));
    folderEvents(other, BM_OTHER);
    if (!bmChildren(BM_OTHER).length) other.hidden = true;
    bar.replaceChildren(list, more, other);
    list.addEventListener('dragover', (e) => { if (dragBm && e.target === list) e.preventDefault(); });
    list.addEventListener('drop', (e) => { if (dragBm && e.target === list) { e.preventDefault(); post('bookmark_move', { id: dragBm, parent: BM_BAR, before: null }); } });
    fitBookmarks();
  }
  if (was !== show) updateBand();
}

// O que não cabe vai para o botão », como nos outros navegadores.
let bmHidden = [];
function fitBookmarks() {
  const list = $('#bm-list'), more = $('#bm-more');
  if (!list || !more) return;
  bmHidden = [];
  more.hidden = true;
  const measure = () => {
    const right = list.getBoundingClientRect().right;
    bmHidden = [];
    for (const n of list.querySelectorAll('.bm[data-id]')) {
      const out = n.getBoundingClientRect().right > right + 0.5 || bmHidden.length > 0;
      n.classList.toggle('away', out);
      if (out) bmHidden.push(Number(n.dataset.id));
    }
  };
  measure();
  if (bmHidden.length) { more.hidden = false; measure(); }
}
addEventListener('resize', fitBookmarks);

// ---------- itens, arrastar e soltar ----------
let dragBm = 0;
function barItem(b) {
  const n = el('button', { class: 'bm', title: b.folder ? b.title : `${b.title}\n${displayUrl(b.url)}`, 'data-id': b.id, draggable: 'true' }, bmIcon(b), el('span', { class: 'bm-title', text: b.title }));
  if (b.folder) folderEvents(n, b.id); else linkEvents(n, b);
  n.addEventListener('contextmenu', (e) => { e.preventDefault(); e.stopPropagation(); bookmarkMenu(b, e.clientX, e.clientY); });
  n.addEventListener('dragstart', (e) => { dragBm = b.id; e.dataTransfer.effectAllowed = 'move'; e.dataTransfer.setData('text/uri-list', b.url || ''); });
  n.addEventListener('dragend', () => { dragBm = 0; });
  // Nas bordas, muda a ordem; no meio de uma pasta, entra nela.
  const zone = (e) => { const r = n.getBoundingClientRect(), x = (e.clientX - r.left) / r.width; return b.folder && x > 0.25 && x < 0.75 ? 'into' : x < 0.5 ? 'before' : 'after'; };
  const clear = () => { n.classList.remove('drop', 'into'); if (n.nextElementSibling) n.nextElementSibling.classList.remove('drop'); };
  n.addEventListener('dragover', (e) => {
    if (!dragBm || dragBm === b.id) return;
    e.preventDefault(); clear();
    const z = zone(e);
    if (z === 'into') n.classList.add('into'); else if (z === 'before') n.classList.add('drop'); else if (n.nextElementSibling) n.nextElementSibling.classList.add('drop');
  });
  n.addEventListener('dragleave', clear);
  n.addEventListener('drop', (e) => {
    if (!dragBm || dragBm === b.id) return;
    e.preventDefault(); e.stopPropagation(); clear();
    const z = zone(e), sib = bmChildren(BM_BAR), next = sib[sib.findIndex((x) => x.id === b.id) + 1];
    post('bookmark_move', z === 'into' ? { id: dragBm, parent: b.id, before: null } : { id: dragBm, parent: BM_BAR, before: z === 'before' ? b.id : next ? next.id : null });
  });
  return n;
}
function linkEvents(n, b) {
  n.addEventListener('click', (e) => { const tab = e.ctrlKey; closeLayer(); openBookmark(b, tab); });
  n.addEventListener('auxclick', (e) => { if (e.button === 1) { closeLayer(); openBookmark(b, true); } });
}
function folderEvents(n, id) {
  n.setAttribute('aria-haspopup', 'menu');
  n.addEventListener('click', () => toggleFolderMenu(n, id));
  // Com um menu aberto, passar o mouse por outra pasta troca de menu.
  n.addEventListener('mouseenter', () => { if (layer === 'bmmenu') openFolderMenu(n, id, 0); });
  n.addEventListener('auxclick', (e) => { if (e.button === 1) openAll(id); });
}
function openAll(id) { for (const b of bmChildren(id).filter((x) => !x.folder).slice(0, 30)) openBookmark(b, true); }

// ---------- menus das pastas, em cascata ----------
const menusRoot = () => $('#bm-menus');
function closeFolderMenus(from) {
  const root = menusRoot();
  while (root.children.length > from) root.lastElementChild.remove();
  if (from === 0) for (const n of document.querySelectorAll('#bookmarks-bar .open')) n.classList.remove('open');
}
function toggleFolderMenu(anchor, id) {
  if (layer === 'bmmenu' && anchor.classList.contains('open')) { closeLayer(); return; }
  openFolderMenu(anchor, id, 0);
}
function openFolderMenu(anchor, id, level) {
  if (layer !== 'bmmenu') openLayer('bmmenu');
  if (level === 0 && anchor.classList.contains('open') && menusRoot().children.length) return;
  closeFolderMenus(level);
  anchor.classList.add('open');
  const items = id === 'more' ? bmHidden.map(bmById).filter(Boolean) : bmChildren(id);
  const m = el('div', { class: 'bm-menu', role: 'menu' });
  let timer = 0;
  for (const b of items) {
    const n = el('button', { role: 'menuitem', title: b.folder ? '' : `${b.title}\n${displayUrl(b.url)}` }, bmIcon(b), el('span', { class: 'bm-title', text: b.title }), b.folder ? el('span', { class: 'go', html: icon('chevron-right') }) : null);
    const sub = () => { for (const x of m.children) x.classList.remove('open'); openFolderMenu(n, b.id, level + 1); };
    if (b.folder) n.addEventListener('click', sub); else linkEvents(n, b);
    n.addEventListener('mouseenter', () => { clearTimeout(timer); timer = setTimeout(() => { if (!n.isConnected) return; if (b.folder) sub(); else { for (const x of m.children) x.classList.remove('open'); closeFolderMenus(level + 1); } }, 160); });
    n.addEventListener('contextmenu', (e) => { e.preventDefault(); bookmarkMenu(b, e.clientX, e.clientY); });
    m.append(n);
  }
  if (!items.length) m.append(el('div', { class: 'none', text: T.emptyFolder }));
  m.addEventListener('keydown', (e) => {
    const all = [...m.querySelectorAll('button')], i = all.indexOf(document.activeElement);
    if (e.key === 'ArrowDown') { e.preventDefault(); all[(i + 1) % all.length].focus(); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); all[(i - 1 + all.length) % all.length].focus(); }
    else if (e.key === 'ArrowRight' && all[i] && all[i].querySelector('.go')) { e.preventDefault(); all[i].click(); }
    else if (e.key === 'ArrowLeft' && level > 0) { e.preventDefault(); closeFolderMenus(level); anchor.focus(); }
  });
  menusRoot().append(m);
  place(m, () => {
    const a = anchor.getBoundingClientRect(), r = m.getBoundingClientRect();
    // 1º nível embaixo do botão; os outros ao lado (para a esquerda se não couber).
    const x = level === 0 ? a.left : a.right + r.width + 4 > innerWidth ? a.left - r.width - 2 : a.right + 2;
    const y = level === 0 ? a.bottom + 3 : a.top - 6;
    m.style.left = Math.max(4, Math.min(x, innerWidth - r.width - 4)) + 'px';
    m.style.top = Math.max(4, Math.min(y, innerHeight - r.height - 4)) + 'px';
  });
  const first = m.querySelector('button'); if (first && lastInputKeyboard) first.focus();
}
document.addEventListener('mousedown', (e) => {
  if (layer === 'bmmenu' && !e.target.closest('.bm-menu') && !e.target.closest('#bookmarks-bar')) closeLayer();
  if (layer === 'bookmark' && !e.target.closest('#bm-edit') && !e.target.closest('#btn-star')) $('#bm-edit').requestSubmit();
});

// ---------- botão direito ----------
function bookmarkMenu(b, x, y) {
  menuOwner = null;
  const inside = b.folder ? bmChildren(b.id).filter((c) => !c.folder).length : 0;
  showMenu([
    b.folder ? (inside ? { icon: icon('external-link'), label: T.openAll(inside), run: () => openAll(b.id) } : null) : { icon: icon('external-link'), label: T.openNewTab, run: () => openBookmark(b, true) },
    { icon: icon('pencil'), label: T.edit, run: () => setTimeout(() => openBookmarkEditor(b.id, false, x, y), 0) },
    { icon: icon('trash-2'), label: T.deleteIt, run: () => post('bookmark_remove', { id: b.id }) },
    '-', ...barActions(x, y, b.folder ? b.id : b.parent),
  ].filter(Boolean), x, y, false);
}
const barActions = (x, y, parent) => [
  { icon: icon('plus'), label: T.addPage, run: () => setTimeout(() => openBookmarkEditor(0, true, x, y, { parent, folder: false }), 0) },
  { icon: icon('folder-plus'), label: T.addFolder, run: () => setTimeout(() => openBookmarkEditor(0, true, x, y, { parent, folder: true }), 0) },
  '-',
  { icon: icon('import'), label: T.importBookmarks, run: () => setTimeout(() => askImport(x, y), 0) },
  { icon: icon('bookmark'), label: T.manageBookmarks, run: () => post('open_settings', { section: 'favoritos' }) },
  { icon: icon('x'), label: T.hideBar, key: 'Ctrl+Shift+B', run: () => post('set_bookmarks_bar', { on: false }) },
];
$('#bookmarks-bar').addEventListener('contextmenu', (e) => { e.preventDefault(); menuOwner = null; showMenu(barActions(e.clientX, e.clientY, BM_BAR), e.clientX, e.clientY, false); });

// ---------- janelinha de edição (estrela, Ctrl+D, "Editar…", "Adicionar…") ----------
let bmEditing = null; // { id, folder, isNew }
function folderOptions(skip) {
  const out = [[BM_BAR, T.bmBar], [BM_OTHER, T.bmOther]];
  const walk = (p, depth) => { for (const f of bmChildren(p).filter((b) => b.folder && b.id !== skip)) { out.push([f.id, ' '.repeat(depth * 4) + f.title]); walk(f.id, depth + 1); } };
  const list = [];
  for (const root of out.splice(0)) { out.push(root); walk(root[0], 1); list.push(...out.splice(0)); }
  return list;
}
function openBookmarkEditor(id, isNew, x, y, draft) {
  const b = id ? bmById(id) : { id: 0, title: '', url: '', ...draft };
  if (!b) return;
  bmEditing = { id, folder: !!b.folder, fromStar: x === undefined && isNew && !!id, parent: b.parent };
  $('#bm-edit-title').textContent = id ? (isNew ? T.bmAdded : b.folder ? T.bmEditFolder : T.bmEditing) : b.folder ? T.bmNewFolder : T.bmNew;
  $('#bm-name').value = b.title;
  $('#bm-url').value = b.url || '';
  // Na estrela o endereço é o da página: só nome e pasta, como nos outros navegadores.
  $('#bm-url-row').hidden = !!b.folder || (x === undefined && !$('#btn-star').hidden);
  const stale = $('#bm-new-folder'); if (stale) stale.remove();
  $('#bm-folder').hidden = false;
  $('#bm-folder').replaceChildren(...folderOptions(b.folder ? id : 0).map(([v, label]) => el('option', { value: String(v), text: label })), el('option', { value: 'new', text: T.bmNewFolderIn }));
  $('#bm-folder').value = String(b.parent);
  $('#bm-remove').textContent = id ? T.deleteIt : T.cancel;
  $('#bm-remove').className = id ? 'danger' : '';
  openLayer('bookmark');
  const box = $('#bm-edit');
  place(box, () => {
    const r = box.getBoundingClientRect(), s = $('#btn-star').getBoundingClientRect();
    const left = x === undefined ? (s.width ? s.right - r.width : innerWidth / 2 - r.width / 2) : x, top = y === undefined ? (s.width ? s.bottom + 8 : 120) : y;
    box.style.left = Math.max(8, Math.min(left, innerWidth - r.width - 8)) + 'px';
    box.style.top = Math.max(8, Math.min(top, innerHeight - r.height - 8)) + 'px';
  });
  setTimeout(() => { $('#bm-name').focus(); $('#bm-name').select(); }, 0);
}
$('#bm-folder').addEventListener('change', (e) => {
  if (e.target.value !== 'new') { bmEditing.parent = Number(e.target.value); return; }
  // "Nova pasta…": o seletor vira um campo de nome, ali mesmo.
  const input = el('input', { type: 'text', id: 'bm-new-folder', placeholder: T.bmNewFolder });
  e.target.hidden = true;
  e.target.after(input);
  input.focus();
});
$('#bm-edit').addEventListener('submit', (e) => {
  e.preventDefault();
  if (!bmEditing) return;
  const { id, folder } = bmEditing, title = $('#bm-name').value.trim(), url = $('#bm-url').value.trim();
  const fresh = $('#bm-new-folder'), name = fresh ? fresh.value.trim() : '';
  const parent = bmEditing.parent;
  const save = (p) => {
    if (id) post('bookmark_edit', { id, title, url: folder ? '' : url, parent: p });
    else if (folder) { if (title) post('bookmark_folder', { title, parent: p }); }
    else if (url) post('bookmark_add', { title, url, parent: p });
  };
  if (name) {
    // A pasta nasce primeiro; o favorito vai para ela quando a lista nova chegar.
    const before = new Set(BOOKMARKS.map((b) => b.id));
    post('bookmark_folder', { title: name, parent });
    let tries = 0;
    const wait = setInterval(() => { const f = BOOKMARKS.find((b) => b.folder && b.title === name && !before.has(b.id)); if (f || ++tries > 40) { clearInterval(wait); save(f ? f.id : parent); } }, 50);
  } else save(parent);
  endBookmarkEditor();
});
$('#bm-remove').addEventListener('click', () => { if (bmEditing && bmEditing.id) post('bookmark_remove', { id: bmEditing.id }); endBookmarkEditor(); });
function endBookmarkEditor() {
  bmEditing = null;
  const n = $('#bm-new-folder'); if (n) n.remove();
  $('#bm-folder').hidden = false;
  closeLayer();
}

// ---------- importar ----------
let importAt = null;
function askImport(x, y, right) { importAt = [x, y, !!right]; post('bookmark_sources'); }
function showImportMenu(items) {
  const [x, y, right] = importAt || [200, 120, false];
  menuOwner = null;
  showMenu([{ info: T.importFrom + ':' }, ...items.map((s) => ({ icon: icon('globe'), label: s.name, run: () => post('bookmark_import', { source: s.id }) })), '-',
    { icon: icon('folder-open'), label: T.importFile, run: () => post('bookmark_import', { source: 'file' }) }], x, y, right);
}

/// Altura extra da faixa superior (barra de favoritos + avisos), para o processo principal.
function updateBand() {
  const extra = Math.round($('#band').getBoundingClientRect().height) - 86;
  post('band', { extra: Math.max(0, extra) });
  syncOverlay();
}

