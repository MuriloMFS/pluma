// ---------------------------------------------------------------- campos de pesquisa
// Dois campos compartilham o mesmo comportamento: a barra de endereço (topo) e o campo
// do meio da página "Nova aba". Cada um tem seletor de buscador (como no Firefox),
// sugestões logo abaixo dele, modos de busca (favoritos/abas/histórico) e atalhos "@".
let suggestions = [];
let selected = 0;
let histSeq = 0;
let histItems = [];
let SET = { engine: 'duckduckgo', engines: [], bookmarksBar: false, memoryMode: 'auto', allowedSites: [] };
let BOOKMARKS = [];
const omni = $('#omnibox');
const ntpInput = $('#ntp-input');
let activeInput = null;   // campo com foco
let oneOff = null;        // buscador escolhido só para esta pesquisa
let searchMode = null;    // null | 'bookmarks' | 'tabs' | 'history'
let dirty = false;        // o campo em uso já foi mexido pela pessoa

const engineById = (id) => SET.engines.find((e) => e.id === id) || SET.engines[0] || { id: 'duckduckgo', name: 'DuckDuckGo', color: '#de5833', letter: 'D', keyword: '@ddg' };
// Ícone real do buscador quando já conhecido; a letra colorida só enquanto ele não chega.
const engineBadge = (e) => e.icon
  ? el('span', { class: 'engine-badge img', 'aria-hidden': 'true' }, el('img', { src: e.icon, alt: '' }))
  : el('span', { class: 'engine-badge', style: `--c:${e.color}`, text: e.letter, 'aria-hidden': 'true' });
// Ícone de um site (favicon guardado) ou, sem ele, a inicial do domínio.
const siteIcon = (url, icon, cls = 'site-ico') => icon
  ? el('span', { class: cls + ' img', 'aria-hidden': 'true' }, el('img', { src: icon, alt: '' }))
  : el('span', { class: cls, 'aria-hidden': 'true', text: (hostOf(url)[0] || '•').toUpperCase() });
const wrapOf = (input) => input === ntpInput ? $('#ntp-box') : $('#omni-wrap');
const engineBtnOf = (input) => input === ntpInput ? $('#ntp-engine') : $('#omni-engine');

/// O texto é um endereço (e não uma pesquisa)?
const looksUrl = (s) => /^[a-z]+:\/\//i.test(s) || /^[^\s]+\.[^\s]{2,}$/.test(s) || /^localhost(:\d+)?/.test(s);

/// Página de resultados de um buscador conhecido: { engine, q } ou null.
let serpKey = null, serpVal = null;
function searchOf(url) {
  if (serpKey && serpKey[0] === url && serpKey[1] === SET) return serpVal;
  serpKey = [url, SET]; serpVal = null;
  let u;
  try { u = new URL(url); } catch (_) { return null; }
  if (u.protocol !== 'https:') return null;
  const bare = (h) => h.replace(/^www\./, '');
  for (const e of SET.engines) {
    if (!e.template || !e.template.includes('?')) continue;
    const t = new URL(e.template);
    const samePath = u.pathname === t.pathname || (u.pathname.endsWith('/search') && t.pathname.endsWith('/search'));
    if (bare(u.host) !== bare(t.host) || !samePath) continue;
    const q = (u.searchParams.get([...t.searchParams.keys()].pop()) || '').trim();
    if (q) serpVal = { engine: e, q };
    break;
  }
  return serpVal;
}
/// Pesquisa cujo termo aparece na barra no lugar do endereço. Um termo com cara de endereço
/// ("banco.com.br") não entra: pareceria que a página aberta é aquele site.
function shownSearch() {
  const s = searchOf(S.url);
  return s && s.engine.kind === 'web' && !looksUrl(s.q) ? s : null;
}
const shownAddress = () => { const s = shownSearch(); return s ? s.q : displayUrl(S.url); };
const editAddress = () => { const s = shownSearch(); return s ? s.q : S.url && S.url !== 'about:blank' && !S.url.startsWith('pluma://') ? S.url : ''; };

/// Buscador que vale agora: atalho "@x" digitado > escolha pontual > o da página de
/// resultados aberta > padrão.
function currentEngine(input) {
  const m = /^@(\S+)/.exec((input && input.value || '').trim());
  if (m) { const e = SET.engines.find((x) => x.keyword === '@' + m[1].toLowerCase()); if (e) return e; }
  const s = input === omni && shownSearch();
  return engineById(oneOff || (s ? s.engine.id : SET.engine));
}
/// Buscador a mandar junto com o texto: só a escolha pontual força pesquisa; sem ela, o que
/// parece endereço abre como endereço.
const engineFor = (input, text) => {
  if (oneOff || looksUrl(text)) return oneOff;
  const id = currentEngine(input).id;
  return id === SET.engine ? null : id;
};

function renderEngineButton(input) {
  const b = engineBtnOf(input);
  b.replaceChildren();
  if (searchMode) {
    b.innerHTML = icon({ bookmarks: 'star', tabs: 'app-window', history: 'history' }[searchMode]);
  } else {
    b.append(engineBadge(currentEngine(input)));
  }
  b.insertAdjacentHTML('beforeend', icon('chevron-down'));
  const e = currentEngine(input);
  b.title = searchMode ? T.searchModes[searchMode] : `${T.searchWith}: ${e.name}`;
  b.setAttribute('aria-label', b.title);
}

function setupSearchInput(input) {
  input.addEventListener('focus', () => {
    wrapOf(input).classList.add('focus');
    // A janela voltou a ter foco no meio da digitação: o texto fica como estava.
    if (activeInput === input && dirty) return;
    activeInput = input;
    dirty = false;
    if (input === omni) omni.value = editAddress();
    renderEngineButton(input);
    setTimeout(() => input.select(), 0);
  });
  input.addEventListener('blur', () => {
    wrapOf(input).classList.remove('focus');
    // A escolha pontual dura só enquanto o campo está em uso (como no Firefox).
    setTimeout(endSearch, 120);
  });
  input.addEventListener('input', () => {
    dirty = true;
    histItems = [];
    histSeq++;
    const q = input.value.trim().replace(/^@\S+\s*/, '');
    if (q) post('history_query', { q, seq: histSeq });
    if (layer !== 'omni') openLayer('omni');
    renderEngineButton(input);
    drawSuggest(true);
  });
  input.addEventListener('keydown', (e) => {
    if (e.key === 'ArrowDown' && suggestions.length) { e.preventDefault(); selected = Math.min(selected + 1, suggestions.length - 1); markSuggest(); }
    else if (e.key === 'ArrowUp' && suggestions.length) { e.preventDefault(); selected = Math.max(selected - 1, 0); markSuggest(); }
    else if (e.key === 'Enter') {
      e.preventDefault();
      // Ctrl+Enter completa o endereço: "exemplo" vira www.exemplo.com.
      const whole = e.ctrlKey && /^[a-z0-9-]+$/i.test(input.value.trim()) ? `https://www.${input.value.trim().toLowerCase()}.com` : '';
      const s = layer === 'omni' && !whole ? suggestions[selected] : null;
      const text = whole || input.value;
      const engine = engineFor(input, text.trim());
      dirty = false; // enviado: já não é digitação em andamento
      input.blur();
      if (s) s.run(e.altKey);
      else if (text.trim()) post('navigate', { text, new_tab: e.altKey, engine: whole ? null : engine });
      if (input === ntpInput) input.value = '';
      post('focus_page');
    } else if (e.key === 'Delete' && e.shiftKey && layer === 'omni' && suggestions[selected] && suggestions[selected].ico === 'clock') {
      e.preventDefault();
      const url = suggestions[selected].site.url;
      histItems = histItems.filter((h) => h.url !== url);
      post('history_remove', { url });
      drawSuggest(false);
    } else if (e.key === 'Escape') {
      e.preventDefault();
      if (layer === 'omni') { closeLayer(); if (input === omni) { omni.value = editAddress(); dirty = false; omni.select(); } }
      // Numa pesquisa, Esc mostra o endereço completo (para copiar); outro Esc sai do campo.
      else if (input === omni && shownSearch() && omni.value !== S.url) { omni.value = S.url; omni.select(); }
      else { input.blur(); post('focus_page'); }
    }
  });
  engineBtnOf(input).addEventListener('mousedown', (e) => e.preventDefault()); // mantém o foco no campo
  engineBtnOf(input).addEventListener('click', (e) => engineMenu(input, e.currentTarget));
}
setupSearchInput(omni);
setupSearchInput(ntpInput);

/// O campo deixou de ser usado: volta ao buscador e ao endereço da página.
function endSearch() {
  if (document.activeElement === ntpInput || layer === 'menu') return;
  if (document.activeElement === omni) {
    if (document.hasFocus() || dirty) return;
    omni.blur(); // o foco foi para a página: a barra precisa voltar a acompanhar o endereço
  }
  if (layer === 'omni') closeLayer();
  oneOff = null; searchMode = null; dirty = false;
  omni.value = shownAddress();
  renderEngineButton(omni); renderEngineButton(ntpInput);
  activeInput = null;
}

function engineMenu(input, anchor) {
  toggleMenu(anchor, () => {
    const r = anchor.getBoundingClientRect();
    // Abrir o menu tira o foco do campo: o que foi digitado é guardado aqui.
    const text = input.value.trim();
    const typed = input === omni && (text === shownAddress() || text === S.url) ? '' : text;
    const found = input === omni && !typed ? searchOf(S.url) : null;
    const pick = (fn) => () => {
      input.focus();
      fn();
      // Sem nada digitado, o endereço da página não vira texto de pesquisa: o campo fica livre.
      input.value = typed || (found ? found.q : '');
      dirty = true;
      if (typed) setTimeout(() => input.setSelectionRange(input.value.length, input.value.length), 0);
      renderEngineButton(input);
      if (input.value || searchMode) { openLayer('omni'); drawSuggest(true); }
    };
    const choose = (e) => pick(() => { oneOff = e.id === SET.engine && !shownSearch() ? null : e.id; searchMode = null; });
    const engineItem = (e) => ({
      badge: e, label: e.name, key: e.keyword, checked: !searchMode && currentEngine(input).id === e.id,
      // Numa página de resultados, trocar o buscador refaz ali mesmo a pesquisa.
      run: () => {
        if (!found) { choose(e)(); return; }
        if (e.id !== found.engine.id) post('navigate', { text: found.q, new_tab: false, engine: e.id });
        endSearch();
        post('focus_page');
      },
    });
    showMenu([
      { info: T.searchWith + ':' },
      ...SET.engines.filter((e) => e.kind === 'web').map(engineItem),
      '-',
      { info: T.searchInSites + ':' },
      ...SET.engines.filter((e) => e.kind === 'site').map(engineItem),
      '-',
      { icon: icon('star'), label: T.searchModes.bookmarks, key: '*', checked: searchMode === 'bookmarks', run: pick(() => { searchMode = 'bookmarks'; }) },
      { icon: icon('app-window'), label: T.searchModes.tabs, key: '%', checked: searchMode === 'tabs', run: pick(() => { searchMode = 'tabs'; }) },
      { icon: icon('history'), label: T.searchModes.history, key: '^', checked: searchMode === 'history', run: pick(() => { searchMode = 'history'; }) },
      '-',
      { icon: icon('settings'), label: T.searchSettings, run: () => post('open_settings', { section: 'busca' }) },
    ], r.left, r.bottom + 4, false);
  });
}

function drawSuggest(resetSelection) {
  const input = activeInput || omni;
  let raw = input.value.trim();
  // Prefixos do Firefox: * favoritos, % abas, ^ histórico.
  let mode = searchMode;
  const pm = /^([*%^])\s*/.exec(raw);
  if (pm) { mode = { '*': 'bookmarks', '%': 'tabs', '^': 'history' }[pm[1]]; raw = raw.slice(pm[0].length); }
  const kw = /^@(\S+)\s*/.exec(raw);
  const kwEngine = kw && SET.engines.find((x) => x.keyword === '@' + kw[1].toLowerCase());
  const query = kwEngine ? raw.slice(kw[0].length) : raw;
  const q = fold(query);
  suggestions = [];
  const engine = kwEngine || currentEngine(input);
  if (raw && !mode) {
    suggestions.push(!kwEngine && !oneOff && looksUrl(raw)
      ? { ico: 'globe', main: raw, sub: '', run: (alt) => post('navigate', { text: raw, new_tab: alt }) }
      : { badge: engine, main: query || engine.name, sub: `${T.searchWith} ${engine.name}`, run: (alt) => post('navigate', { text: kwEngine ? raw : query, new_tab: alt, engine: kwEngine ? null : engineFor(input, query) }) });
  }
  if (q || mode) {
    const want = (m) => !mode || mode === m;
    const open = new Set(S.tabs.map((t) => t.url));
    // Nas Configurações dá para tirar cada fonte; pedida de propósito (*, %, ^), sempre vale.
    const use = (m) => want(m) && (mode === m || P('suggest_' + m) !== false);
    if (use('bookmarks')) {
      for (const b of BOOKMARKS.filter((b) => !b.folder).filter((b) => !q || fold(b.title).includes(q) || fold(b.url).includes(q)).slice(0, mode ? 10 : 3)) {
        suggestions.push({ ico: 'star', site: b, main: b.title, sub: displayUrl(b.url), run: (alt) => post('navigate', { text: b.url, new_tab: alt }) });
      }
    }
    if (use('tabs')) {
      for (const t of S.tabs.filter((t) => t.url && !t.url.startsWith('pluma://') && t.id !== S.activeTab && (!q || fold(t.title).includes(q) || fold(t.url).includes(q))).slice(0, mode ? 10 : 3)) {
        suggestions.push({ ico: 'app-window', main: tabTitle(t), sub: T.switchToTab, run: () => post('activate', { id: t.id }) });
      }
    }
    if (use('history')) {
      const marked = new Set(BOOKMARKS.map((b) => b.url));
      for (const h of histItems.filter((h) => !open.has(h.url) && !marked.has(h.url)).slice(0, mode ? 10 : 6)) {
        suggestions.push({ ico: 'clock', site: h, main: h.title || displayUrl(h.url), sub: displayUrl(h.url), run: (alt) => post('navigate', { text: h.url, new_tab: alt }) });
      }
    }
  }
  if (resetSelection || selected >= suggestions.length) selected = 0;
  const list = $('#suggest');
  const r = wrapOf(input).getBoundingClientRect();
  list.style.left = r.left + 'px';
  list.style.width = r.width + 'px';
  list.style.top = (r.bottom - 2) + 'px';
  list.classList.toggle('in-ntp', input === ntpInput);
  list.replaceChildren(...suggestions.map((s, i) => {
    const ico = s.badge ? el('span', { class: 'ico' }, engineBadge(s.badge))
      : s.site && s.site.icon ? el('span', { class: 'ico' }, siteIcon(s.site.url, s.site.icon))
      : el('span', { class: 'ico', html: icon(s.ico) });
    const li = el('li', { role: 'option', id: `sg-${i}`, 'aria-selected': String(i === selected) },
      ico, el('span', { class: 'main', text: s.main }), s.sub ? el('span', { class: 'sub', text: s.sub }) : null);
    li.addEventListener('mousedown', (e) => { e.preventDefault(); const alt = e.altKey; dirty = false; input.blur(); s.run(alt); if (input === ntpInput) input.value = ''; post('focus_page'); });
    li.addEventListener('mousemove', () => { if (selected !== i) { selected = i; markSuggest(); } });
    return li;
  }));
  syncOverlay();
  markSuggest();
}
function markSuggest() {
  for (const li of $('#suggest').children) li.setAttribute('aria-selected', String(li.id === `sg-${selected}`));
  (activeInput || omni).setAttribute('aria-activedescendant', suggestions.length ? `sg-${selected}` : '');
}
