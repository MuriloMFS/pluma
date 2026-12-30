// ---------------------------------------------------------------- páginas internas: Configurações
// Seções na mesma organização do Firefox, com pesquisa no topo.
Object.assign(STRINGS.pt, {
  sec: {
    inicio: 'Página inicial e início', busca: 'Pesquisa', privacidade: 'Privacidade e segurança', senhas: 'Senhas e preenchimento automático', aparencia: 'Aparência', downloads: 'Downloads', abas: 'Abas e navegação',
    acessibilidade: 'Acessibilidade', idiomas: 'Idiomas', permissoes: 'Permissões e dados', bloqueador: 'Bloqueador de anúncios', favoritos: 'Favoritos', sobre: 'Sobre o Pluma', extensoes: 'Extensões', ajuda: 'Atalhos de teclado',
  },
  setFind: 'Pesquisar nas configurações', setNothing: (q) => `Nada encontrado para "${q}".`, restartNote: 'Vale na próxima vez que você abrir o Pluma.', manage: 'Gerenciar…', change: 'Alterar…', open: 'Abrir',
  stWhen: 'Ao abrir o Pluma', stModes: [['newtab', 'Abrir a tela de pesquisa'], ['restore', 'Continuar de onde parei'], ['home', 'Abrir uma página']], stWhenHint: 'Abas fixadas voltam sempre. Se o Pluma fechar de forma inesperada, ele pergunta se você quer as abas de volta.', stHome: 'Página inicial', stHomeHint: 'Endereço que abre junto com o Pluma.',
  ntpPage: 'Nova aba', ntpSites: 'Atalhos', ntpSitesHint: 'Os sites que você mais visita.', ntpRows: 'Linhas de atalhos', ntpCount: 'Contador de bloqueios', ntpCountHint: 'Mostra quantos anúncios e rastreadores já foram barrados.',
  sgTitle: 'Sugestões na barra de endereço', sgHint: 'Tudo vem deste computador: o que você digita não é enviado a ninguém antes do Enter.', sgBookmarks: 'Favoritos', sgHistory: 'Histórico de navegação', sgTabs: 'Abas abertas',
  trTitle: 'Proteção contra rastreamento', trHint: 'Trabalha junto com o bloqueador de anúncios.', trModes: [['basic', 'Básica'], ['balanced', 'Equilibrada (recomendada)'], ['strict', 'Rigorosa (pode quebrar sites)']],
  blockerRow: 'Bloqueador de anúncios', blockerOn: (n) => `Ligado. ${n} itens barrados até hoje.`, blockerOff: 'Desligado.',
  hsTitle: 'Somente HTTPS', hsHint: 'Abre a versão protegida dos sites e avisa quando ela não existe.', gpcTitle: 'Pedir que os sites não vendam nem compartilhem meus dados', gpcHint: 'Envia o sinal Global Privacy Control em cada visita.',
  ssTitle: 'Proteção contra golpes e programas perigosos', ssHint: 'Verifica endereços e downloads com o Microsoft SmartScreen.', data: 'Dados de navegação', clearNow: 'Limpar dados…', clearHint: 'Histórico, cookies, arquivos temporários e formulários.',
  exitTitle: 'Limpar tudo ao fechar', exitHint: 'Apaga histórico, cookies e arquivos temporários. Você terá de entrar de novo nos sites.', histTitle: 'Histórico',
  pwSave: 'Perguntar se quero salvar senhas', pwFill: 'Preencher usuário e senha automaticamente', pwFillHint: 'Só no site em que a senha foi salva.', pwSuggest: 'Sugerir senhas fortes', pwSuggestHint: 'Em telas de cadastro e de troca de senha.',
  pwSaved: 'Senhas salvas', pwSavedHint: (n) => n === 0 ? 'Nenhuma ainda.' : n === 1 ? '1 senha, cifrada pela sua conta do Windows.' : `${n} senhas, cifradas pela sua conta do Windows.`, pwLock: 'Pedir identificação do Windows para mostrar senhas', pwLockHint: 'PIN, rosto ou digital. Depois de confirmar, vale por 5 minutos.',
  pwNever: 'Sites em que nunca salvar', pwNeverNone: 'Nenhum.', forms: 'Endereços e formulários', formsFill: 'Lembrar o que digito em formulários', formsHint: 'Nome, endereço, telefone e parecidos. Fica só neste computador.',
  thTitle: 'Tema', thHint: 'Vale para o Pluma e para os sites que têm versão escura.', thModes: [['auto', 'Igual ao Windows'], ['light', 'Claro'], ['dark', 'Escuro']], tbTitle: 'Barra de ferramentas', tbSplit: 'Botão de tela dividida', tbMemory: 'Botão de memória',
  zoomTitle: 'Zoom padrão', zoomHint: 'Para mudar num site só, use Ctrl e + ou − com ele aberto.',
  dlWhere: 'Salvar arquivos em', dlAskTitle: 'Perguntar onde salvar cada arquivo', dlList: 'Lista de downloads',
  tabsTitle: 'Abas', tbSwitch: 'Ir para a aba nova ao abrir um link nela', tbPreview: 'Mostrar prévia ao passar o mouse nas abas', memTitle: 'Economia de memória',
  acMotion: 'Reduzir animações', acMotionHint: 'No Pluma muda agora; nos sites, na próxima vez que você abrir o Pluma.', acLinks: 'Sublinhar os links das páginas', acLinksHint: 'Vale para as páginas abertas a partir de agora.',
  lgPages: 'Idioma das páginas', lgPagesHint: 'Os sites recebem o mesmo idioma da interface. Vale na próxima vez que você abrir o Pluma.',
  pmNew: 'Quando um site pedir para usar', pmNewHint: 'Bloqueado = o site nem chega a perguntar.', pmAsk: 'Perguntar', pmBlock: 'Bloquear sempre', pmKinds: { notifications: 'Notificações', geolocation: 'Localização', camera: 'Câmera', microphone: 'Microfone' },
  pmSites: 'Permissões já decididas', pmNone: 'Nenhum site tem permissão especial.', pmAllowed: 'Permitido', pmDenied: 'Bloqueado', pmForget: 'Esquecer', pmNames: { 1: 'Microfone', 2: 'Câmera', 3: 'Localização', 4: 'Notificações', 5: 'Sensores', 6: 'Ler a área de transferência', 7: 'Baixar vários arquivos', 8: 'Editar arquivos', 9: 'Tocar sozinho', 10: 'Fontes do computador', 11: 'Instrumentos MIDI', 12: 'Gerenciar janelas' },
  sdTitle: 'Sites com dados guardados', sdHint: 'Remover faz você sair da conta nesse site.', sdNone: 'Nenhum.', sdCount: (n) => n === 1 ? '1 cookie' : `${n} cookies`, sdMore: (n) => `Mostrar todos (${n})`,
  keys: [['Abas', [['Nova aba', 'Ctrl+T'], ['Fechar aba', 'Ctrl+W'], ['Reabrir abas fechadas (e as de antes de fechar o Pluma)', 'Ctrl+Shift+T'], ['Próxima / anterior', 'Ctrl+Tab / Ctrl+Shift+Tab'], ['Ir para a aba 1 a 8', 'Ctrl+1…8'], ['Ir para a última aba', 'Ctrl+9'], ['Mudar a aba de lugar', 'Ctrl+Shift+PgUp / PgDn'], ['Trocar de espaço', 'Ctrl+Shift+1…9']]],
    ['Janelas', [['Nova janela', 'Ctrl+N'], ['Nova janela privativa', 'Ctrl+Shift+P'], ['Tela cheia', 'F11'], ['Fechar a janela', 'Ctrl+Shift+W'], ['Menu principal', 'Alt+F / F10']]],
    ['Barra de endereço', [['Ir para a barra', 'Ctrl+L / F6 / Alt+D'], ['Abrir em uma nova aba', 'Alt+Enter'], ['Completar com www. e .com', 'Ctrl+Enter'], ['Tirar uma sugestão do histórico', 'Shift+Del']]],
    ['Página', [['Voltar / avançar', 'Alt+← / Alt+→'], ['Página inicial', 'Alt+Home'], ['Recarregar', 'F5 / Ctrl+R'], ['Recarregar do zero', 'Ctrl+F5'], ['Parar de carregar', 'Esc'], ['Procurar na página', 'Ctrl+F'], ['Imprimir', 'Ctrl+P'], ['Salvar página', 'Ctrl+S'], ['Ampliar / reduzir', 'Ctrl++ / Ctrl+−'], ['Voltar ao zoom padrão', 'Ctrl+0'], ['Ver código-fonte', 'Ctrl+U'], ['Modo leitura', 'F9'], ['Pré-visualizar link', 'Shift+clique']]],
    ['Pluma', [['Paleta de comandos', 'Ctrl+K'], ['Favoritar a página', 'Ctrl+D'], ['Salvar todas as abas nos favoritos', 'Ctrl+Shift+D'], ['Gerenciar favoritos', 'Ctrl+Shift+O'], ['Barra de favoritos', 'Ctrl+Shift+B'], ['Histórico', 'Ctrl+H'], ['Downloads', 'Ctrl+J'], ['Extensões', 'Ctrl+Shift+A'], ['Limpar dados', 'Ctrl+Shift+Del'], ['Silenciar ou ativar o som da aba', 'Ctrl+M'], ['Gerenciador de memória', 'Ctrl+Shift+M'], ['Gerenciador de tarefas', 'Shift+Esc'], ['Ferramentas do desenvolvedor', 'F12'], ['Esta lista', 'F1']]]],
});
Object.assign(STRINGS.en, {
  sec: {
    inicio: 'Home and startup', busca: 'Search', privacidade: 'Privacy and security', senhas: 'Passwords and autofill', aparencia: 'Appearance', downloads: 'Downloads', abas: 'Tabs and browsing',
    acessibilidade: 'Accessibility', idiomas: 'Languages', permissoes: 'Permissions and data', bloqueador: 'Ad blocker', favoritos: 'Bookmarks', sobre: 'About Pluma', extensoes: 'Extensions', ajuda: 'Keyboard shortcuts',
  },
  setFind: 'Search settings', setNothing: (q) => `Nothing found for "${q}".`, restartNote: 'Applies the next time you open Pluma.', manage: 'Manage…', change: 'Change…', open: 'Open',
  stWhen: 'When Pluma opens', stModes: [['newtab', 'Open the search page'], ['restore', 'Continue where I left off'], ['home', 'Open a page']], stWhenHint: 'Pinned tabs always come back. If Pluma closes unexpectedly, it asks if you want your tabs back.', stHome: 'Home page', stHomeHint: 'Address that opens together with Pluma.',
  ntpPage: 'New tab', ntpSites: 'Shortcuts', ntpSitesHint: 'The sites you visit most.', ntpRows: 'Rows of shortcuts', ntpCount: 'Blocked counter', ntpCountHint: 'Shows how many ads and trackers were stopped.',
  sgTitle: 'Address bar suggestions', sgHint: 'Everything comes from this computer: what you type is not sent to anyone before you press Enter.', sgBookmarks: 'Bookmarks', sgHistory: 'Browsing history', sgTabs: 'Open tabs',
  trTitle: 'Tracking protection', trHint: 'Works together with the ad blocker.', trModes: [['basic', 'Basic'], ['balanced', 'Balanced (recommended)'], ['strict', 'Strict (may break sites)']],
  blockerRow: 'Ad blocker', blockerOn: (n) => `On. ${n} items stopped so far.`, blockerOff: 'Off.',
  hsTitle: 'HTTPS only', hsHint: 'Opens the protected version of sites and warns when there is none.', gpcTitle: 'Tell sites not to sell or share my data', gpcHint: 'Sends the Global Privacy Control signal on every visit.',
  ssTitle: 'Protection against scams and dangerous software', ssHint: 'Checks addresses and downloads with Microsoft SmartScreen.', data: 'Browsing data', clearNow: 'Clear data…', clearHint: 'History, cookies, temporary files and forms.',
  exitTitle: 'Clear everything on exit', exitHint: 'Deletes history, cookies and temporary files. You will have to sign in to sites again.', histTitle: 'History',
  pwSave: 'Ask to save passwords', pwFill: 'Fill in username and password automatically', pwFillHint: 'Only on the site where the password was saved.', pwSuggest: 'Suggest strong passwords', pwSuggestHint: 'On sign-up and change-password screens.',
  pwSaved: 'Saved passwords', pwSavedHint: (n) => n === 0 ? 'None yet.' : n === 1 ? '1 password, encrypted by your Windows account.' : `${n} passwords, encrypted by your Windows account.`, pwLock: 'Require Windows sign-in to show passwords', pwLockHint: 'PIN, face or fingerprint. Once confirmed, it is valid for 5 minutes.',
  pwNever: 'Sites to never save', pwNeverNone: 'None.', forms: 'Addresses and forms', formsFill: 'Remember what I type in forms', formsHint: 'Name, address, phone and similar. Stays on this computer.',
  thTitle: 'Theme', thHint: 'Applies to Pluma and to sites that have a dark version.', thModes: [['auto', 'Same as Windows'], ['light', 'Light'], ['dark', 'Dark']], tbTitle: 'Toolbar', tbSplit: 'Split screen button', tbMemory: 'Memory button',
  zoomTitle: 'Default zoom', zoomHint: 'To change it on one site only, use Ctrl and + or − with it open.',
  dlWhere: 'Save files to', dlAskTitle: 'Ask where to save each file', dlList: 'Downloads list',
  tabsTitle: 'Tabs', tbSwitch: 'Switch to the new tab when opening a link in it', tbPreview: 'Show a preview when hovering tabs', memTitle: 'Memory saving',
  acMotion: 'Reduce motion', acMotionHint: 'Changes now in Pluma; on sites, the next time you open Pluma.', acLinks: 'Underline links on pages', acLinksHint: 'Applies to pages opened from now on.',
  lgPages: 'Page language', lgPagesHint: 'Sites receive the same language as the interface. Applies the next time you open Pluma.',
  pmNew: 'When a site asks to use', pmNewHint: 'Blocked = the site does not even get to ask.', pmAsk: 'Ask', pmBlock: 'Always block', pmKinds: { notifications: 'Notifications', geolocation: 'Location', camera: 'Camera', microphone: 'Microphone' },
  pmSites: 'Permissions already decided', pmNone: 'No site has special permissions.', pmAllowed: 'Allowed', pmDenied: 'Blocked', pmForget: 'Forget', pmNames: { 1: 'Microphone', 2: 'Camera', 3: 'Location', 4: 'Notifications', 5: 'Sensors', 6: 'Read the clipboard', 7: 'Download several files', 8: 'Edit files', 9: 'Autoplay', 10: 'Computer fonts', 11: 'MIDI instruments', 12: 'Manage windows' },
  sdTitle: 'Sites with stored data', sdHint: 'Removing signs you out of that site.', sdNone: 'None.', sdCount: (n) => n === 1 ? '1 cookie' : `${n} cookies`, sdMore: (n) => `Show all (${n})`,
  keys: [['Tabs', [['New tab', 'Ctrl+T'], ['Close tab', 'Ctrl+W'], ['Reopen closed tabs (and those from before Pluma closed)', 'Ctrl+Shift+T'], ['Next / previous', 'Ctrl+Tab / Ctrl+Shift+Tab'], ['Go to tab 1 to 8', 'Ctrl+1…8'], ['Go to last tab', 'Ctrl+9'], ['Move the tab', 'Ctrl+Shift+PgUp / PgDn'], ['Switch space', 'Ctrl+Shift+1…9']]],
    ['Windows', [['New window', 'Ctrl+N'], ['New private window', 'Ctrl+Shift+P'], ['Full screen', 'F11'], ['Close window', 'Ctrl+Shift+W'], ['Main menu', 'Alt+F / F10']]],
    ['Address bar', [['Go to the bar', 'Ctrl+L / F6 / Alt+D'], ['Open in a new tab', 'Alt+Enter'], ['Complete with www. and .com', 'Ctrl+Enter'], ['Remove a suggestion from history', 'Shift+Del']]],
    ['Page', [['Back / forward', 'Alt+← / Alt+→'], ['Home page', 'Alt+Home'], ['Reload', 'F5 / Ctrl+R'], ['Reload from scratch', 'Ctrl+F5'], ['Stop loading', 'Esc'], ['Find in page', 'Ctrl+F'], ['Print', 'Ctrl+P'], ['Save page', 'Ctrl+S'], ['Zoom in / out', 'Ctrl++ / Ctrl+−'], ['Reset zoom', 'Ctrl+0'], ['View source', 'Ctrl+U'], ['Reader mode', 'F9'], ['Preview link', 'Shift+click']]],
    ['Pluma', [['Command palette', 'Ctrl+K'], ['Bookmark page', 'Ctrl+D'], ['Bookmark all tabs', 'Ctrl+Shift+D'], ['Manage bookmarks', 'Ctrl+Shift+O'], ['Bookmarks bar', 'Ctrl+Shift+B'], ['History', 'Ctrl+H'], ['Downloads', 'Ctrl+J'], ['Extensions', 'Ctrl+Shift+A'], ['Clear data', 'Ctrl+Shift+Del'], ['Mute or unmute tab', 'Ctrl+M'], ['Memory manager', 'Ctrl+Shift+M'], ['Task manager', 'Shift+Esc'], ['Developer tools', 'F12'], ['This list', 'F1']]]],
});

const SEC_ICONS = { inicio: 'house', busca: 'search', privacidade: 'lock', senhas: 'key-round', aparencia: 'palette', downloads: 'download', abas: 'app-window', acessibilidade: 'accessibility', idiomas: 'languages', permissoes: 'sliders-horizontal', bloqueador: 'shield', favoritos: 'star', sobre: 'info', extensoes: 'puzzle', ajuda: 'keyboard' };
const SEC_GROUPS = [['inicio', 'busca', 'privacidade', 'senhas', 'aparencia', 'downloads', 'abas'], ['acessibilidade', 'idiomas', 'permissoes', 'bloqueador', 'favoritos', 'sobre'], ['extensoes', 'ajuda']];
const SEC_OLD = { geral: 'inicio', memoria: 'abas' }; // nomes de versões anteriores

const isInternal = () => { const t = activeTab(); return !!t && (t.url || '').startsWith('pluma://'); };
let settingsSection = 'inicio', setQuery = '', PERMS = null, SITES = null, sitesAll = false;
function openSection(name) { const k = SEC_OLD[name] || name; if (T.sec[k]) { settingsSection = k; setQuery = ''; if (document.activeElement) document.activeElement.blur(); } touchInternal(); $('#internal').scrollTop = 0; }

// O estado chega muitas vezes por segundo: a página só é refeita quando algo dela muda.
let internalRev = 0, internalDrawn = '';
function touchInternal() { internalRev++; renderSettings(); }
function renderSettings() {
  const page = $('#internal');
  page.classList.toggle('show', isInternal());
  if (!isInternal()) { internalDrawn = ''; return; }
  const name = (S.url || '').slice(8).split(/[#/]/)[0];
  const key = [S.activeTab, name, lang, internalRev].join('|');
  if (key === internalDrawn) return;
  const samePage = internalDrawn.split('|')[1] === name;
  internalDrawn = key;
  // Mantém rolagem e o que estava sendo digitado.
  const top = samePage ? page.scrollTop : 0, f = document.activeElement, keep = f && f.id && page.contains(f) && 'selectionStart' in f ? { id: f.id, value: f.value, at: f.selectionStart } : null;
  const view = { passwords: passwordsPage, downloads: downloadsPage, history: historyPageView }[name];
  page.classList.toggle('wide', !!view);
  page.replaceChildren(...(view ? view() : settingsPage()));
  if (keep) { const n = document.getElementById(keep.id); if (n) { n.value = keep.value; n.focus(); try { n.setSelectionRange(keep.at, keep.at); } catch (_) {} } }
  page.scrollTop = top;
}

function settingsPage() {
  const nav = el('nav', { class: 'set-nav' }, el('div', { class: 'set-title', html: `${LOGO_MARK}<span>${T.settings}</span>` }), searchBox('set-q', setQuery, T.setFind, (v) => { setQuery = v; touchInternal(); }));
  SEC_GROUPS.forEach((g, i) => {
    if (i) nav.append(el('hr'));
    for (const k of g) {
      const on = !setQuery.trim() && k === settingsSection;
      const b = el('button', { class: on ? 'on' : '', 'aria-current': on ? 'page' : null }, el('span', { html: icon(SEC_ICONS[k]) }), el('span', { text: T.sec[k] }));
      b.addEventListener('click', () => openSection(k));
      nav.append(b);
    }
  });
  const q = fold(setQuery.trim());
  if (!q) return [nav, el('div', { class: 'set-body' }, el('h1', { text: T.sec[settingsSection] }), ...sectionContent(settingsSection).filter(Boolean))];
  // Pesquisa: as linhas de todas as seções que contêm o texto, com o nome da seção.
  const found = SEC_GROUPS.flat().flatMap((k) => {
    const rows = sectionContent(k).filter((n) => n && n.matches('.set-row, .mode-list, .key-group') && fold(n.textContent).includes(q));
    if (!rows.length && !fold(T.sec[k]).includes(q)) return [];
    const h = el('button', { class: 'sec-link' }, el('span', { text: T.sec[k] }), el('span', { html: icon('chevron-right') }));
    h.addEventListener('click', () => openSection(k));
    return [h, ...rows.slice(0, 8)];
  });
  return [nav, el('div', { class: 'set-body' }, el('h1', { text: T.settings }), ...(found.length ? found : [el('p', { class: 'set-hint', text: T.setNothing(setQuery.trim()) })]))];
}

const row = (title, hint, control) => {
  // Lista ou interruptor sem nome próprio: o leitor de telas usa o título da linha.
  if (control instanceof Element && control.matches('select, input, .switch') && !control.getAttribute('aria-label')) control.setAttribute('aria-label', title);
  return el('div', { class: 'set-row' }, el('div', { class: 'set-label' }, el('b', { text: title }), hint ? el('span', { text: hint }) : null), control);
};
const toggle = (on, onChange, label) => {
  const b = el('button', { class: 'switch', role: 'switch', 'aria-checked': String(!!on), 'aria-label': label || null });
  b.addEventListener('click', () => onChange(!on));
  return b;
};
const select = (options, value, onChange) => {
  const s = el('select', { class: 'set-select' }, ...options.map(([v, label]) => { const o = el('option', { value: v, text: label }); if (v === value) o.selected = true; return o; }));
  s.addEventListener('change', () => onChange(s.value));
  return s;
};
const btn = (label, onClick, cls = '') => { const b = el('button', { class: 'set-btn ' + cls, text: label }); b.addEventListener('click', onClick); return b; };
const prefRow = (key, title, hint) => row(title, hint, toggle(P(key), (v) => setPref(key, v), title));
const prefPick = (key, title, hint, options) => row(title, hint, select(options, String(P(key)), (v) => setPref(key, typeof P(key) === 'number' ? Number(v) : v)));
const listOf = (items, none) => el('div', { class: 'list' }, ...(items.length ? items : [el('p', { class: 'set-hint', text: none })]));
const zoomPick = () => prefPick('zoom', T.zoomTitle, T.zoomHint, [0.5, 0.67, 0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3].map((z) => [String(z), Math.round(z * 100) + '%']));
const h2 = (text) => el('h2', { text }), hint = (text) => el('p', { class: 'set-hint', text });

const SECTIONS = {
  inicio: () => {
    const home = el('input', { id: 'set-home', class: 'set-input', type: 'text', spellcheck: 'false', placeholder: 'https://', 'aria-label': T.stHome });
    home.value = P('home_url') || '';
    home.addEventListener('change', () => setPref('home_url', home.value.trim()));
    return [
      row(T.setDefault, SET.isDefault ? T.setDefaultYes : T.setDefaultNo, SET.isDefault ? el('span', { class: 'set-ok', html: icon('check') }) : btn(T.makeDefault, makeDefault)),
      prefPick('on_start', T.stWhen, T.stWhenHint, T.stModes), P('on_start') === 'home' ? row(T.stHome, T.stHomeHint, home) : null,
      h2(T.ntpPage), prefRow('ntp_sites', T.ntpSites, T.ntpSitesHint), P('ntp_sites') ? prefPick('ntp_rows', T.ntpRows, '', [['1', '1'], ['2', '2']]) : null, prefRow('ntp_count', T.ntpCount, T.ntpCountHint),
    ];
  },
  busca: () => {
    const list = el('div', { class: 'engine-list' }, ...SET.engines.filter((e) => e.kind === 'web').map((e) => {
      const r = el('label', { class: 'engine-row' + (e.id === SET.engine ? ' on' : '') },
        el('input', { type: 'radio', name: 'engine', value: e.id }), engineBadge(e), el('span', { class: 'grow', text: e.name }), el('kbd', { text: e.keyword }));
      const input = r.querySelector('input');
      input.checked = e.id === SET.engine;
      input.addEventListener('change', () => post('set_engine', { id: e.id }));
      return r;
    }));
    const sites = el('div', { class: 'engine-list' }, ...SET.engines.filter((e) => e.kind === 'site').map((e) =>
      el('div', { class: 'engine-row' }, engineBadge(e), el('span', { class: 'grow', text: e.name }), el('kbd', { text: e.keyword }))));
    return [h2(T.setEngine), hint(T.setEngineHint), list, h2(T.sgTitle), hint(T.sgHint), prefRow('suggest_bookmarks', T.sgBookmarks), prefRow('suggest_history', T.sgHistory), prefRow('suggest_tabs', T.sgTabs),
      h2(T.searchInSites), hint(T.siteHint), sites];
  },
  privacidade: () => [
    row(T.blockerRow, SET.shieldEnabled ? T.blockerOn(((S.shield && S.shield.total) || 0).toLocaleString(localeTag())) : T.blockerOff, btn(T.manage, () => openSection('bloqueador'))),
    prefPick('tracking', T.trTitle, T.trHint, T.trModes), prefRow('https_only', T.hsTitle, T.hsHint), prefRow('gpc', T.gpcTitle, T.gpcHint), prefRow('smartscreen', T.ssTitle, T.ssHint),
    h2(T.data), row(T.clTitle, T.clearHint, btn(T.clearNow, openClearData)), row(T.histTitle, T.historyCount(SET.historyCount || 0), btn(T.open, internal('history'))), prefRow('clear_on_exit', T.exitTitle, T.exitHint),
  ],
  senhas: () => {
    if (!PW.type) { PW.type = 'pedido'; post('passwords'); }
    return [
    row(T.pwSaved, T.pwSavedHint(SET.loginCount || 0), btn(T.manage, internal('passwords'))), prefRow('passwords_save', T.pwSave), prefRow('passwords_fill', T.pwFill, T.pwFillHint), prefRow('passwords_suggest', T.pwSuggest, T.pwSuggestHint), prefRow('passwords_lock', T.pwLock, T.pwLockHint),
    h2(T.pwNever), listOf(PW.never.map((s) => el('div', { class: 'list-row' }, el('span', { class: 'grow', text: siteName(s) }), btn(T.remove, () => post('password_never_remove', { site: s }), 'danger'))), T.pwNeverNone),
    h2(T.forms), prefRow('forms_fill', T.formsFill, T.formsHint),
    ];
  },
  aparencia: () => [prefPick('theme', T.thTitle, T.thHint, T.thModes), zoomPick(), h2(T.tbTitle), row(T.setBar, T.setBarHint, toggle(SET.bookmarksBar, (v) => post('set_bookmarks_bar', { on: v }))), prefRow('show_split', T.tbSplit), prefRow('show_memory', T.tbMemory)],
  downloads: () => [row(T.dlWhere, SET.downloadDir || '', btn(T.change, () => post('pick_download_dir'))), prefRow('download_ask', T.dlAskTitle), row(T.dlList, '', btn(T.open, internal('downloads')))],
  abas: () => [
    prefRow('switch_to_new', T.tbSwitch), prefRow('tab_previews', T.tbPreview), h2(T.memTitle),
    el('div', { class: 'mode-list' }, ...Object.entries(T.memModes).map(([v, [title, text]]) => {
      const r = el('label', { class: 'engine-row' + (SET.memoryMode === v ? ' on' : '') }, el('input', { type: 'radio', name: 'mem', value: v }), el('div', { class: 'grow' }, el('b', { text: title }), el('span', { text })));
      const input = r.querySelector('input');
      input.checked = SET.memoryMode === v;
      input.addEventListener('change', () => post('set_memory_mode', { mode: v }));
      return r;
    })),
    btn(T.memoryManager, () => onHostOverlay('memory')),
  ],
  acessibilidade: () => [zoomPick(), prefRow('underline_links', T.acLinks, T.acLinksHint), prefRow('reduce_motion', T.acMotion, T.acMotionHint)],
  idiomas: () => [row(T.setLanguage, T.setLanguageHint, select([['', T.systemLanguage], ['pt-BR', 'Português (Brasil)'], ['en-US', 'English']], SET.language || '', (v) => post('set_language', { lang: v }))), row(T.lgPages, T.lgPagesHint, el('span'))],
  permissoes: () => {
    if (PERMS === null) { PERMS = []; post('permissions'); }
    if (SITES === null) { SITES = []; post('site_data'); }
    const deny = P('deny') || [];
    const sites = sitesAll ? SITES : SITES.slice(0, 12);
    return [
      h2(T.pmNew), hint(T.pmNewHint),
      ...Object.entries(T.pmKinds).map(([k, name]) => row(name, '', select([['ask', T.pmAsk], ['block', T.pmBlock]], deny.includes(k) ? 'block' : 'ask', (v) => setPref('deny', v === 'block' ? [...deny, k] : deny.filter((x) => x !== k))))),
      h2(T.pmSites), listOf(PERMS.map((p) => el('div', { class: 'list-row' }, el('div', { class: 'grow' }, el('b', { text: siteName(p.origin) }), el('span', { text: `${T.pmNames[p.kind] || ''}: ${p.allow ? T.pmAllowed : T.pmDenied}` })), btn(T.pmForget, () => post('permission_set', { origin: p.origin, kind: p.kind }), 'danger'))), T.pmNone),
      h2(T.sdTitle), hint(T.sdHint), listOf(sites.map((s) => el('div', { class: 'list-row' }, el('div', { class: 'grow' }, el('b', { text: s.site }), el('span', { text: T.sdCount(s.count) })), btn(T.remove, () => post('site_data', { remove: s.site }), 'danger'))), T.sdNone),
      sites.length < SITES.length ? btn(T.sdMore(SITES.length), () => { sitesAll = true; touchInternal(); }) : null,
    ];
  },
  favoritos: () => {
    // Árvore inteira, com a hierarquia em recuo.
    const tree = (parent, depth) => bmChildren(parent).flatMap((b) => [
      el('div', { class: 'list-row', style: `margin-left:${depth * 26}px` }, bmIcon(b),
        el('div', { class: 'grow' }, el('b', { text: b.title }), b.folder ? null : el('span', { text: displayUrl(b.url) })),
        btn(T.edit, () => openBookmarkEditor(b.id, false)), btn(T.deleteIt, () => post('bookmark_remove', { id: b.id }), 'danger')),
      ...(b.folder ? tree(b.id, depth + 1) : [])]);
    const root = (id, name) => [h2(name), listOf(tree(id, 0), T.emptyFolder)];
    return [row(T.setBar, T.setBarHint, toggle(SET.bookmarksBar, (v) => post('set_bookmarks_bar', { on: v }))),
      row(T.importBookmarks.replace('…', ''), 'Firefox, Chrome, Edge, Brave, Opera, HTML', btn(T.importBookmarks, (e) => { const r = e.currentTarget.getBoundingClientRect(); askImport(r.right, r.bottom + 4, true); })),
      ...root(BM_BAR, T.bmBar), ...root(BM_OTHER, T.bmOther)];
  },
  bloqueador: () => {
    const lists = SET.shieldLists || [];
    const when = SET.shieldBusy ? T.updating : SET.shieldUpdated ? T.updated(new Date(SET.shieldUpdated * 1000).toLocaleString(localeTag(), { dateStyle: 'short', timeStyle: 'short' })) : T.builtinOnly;
    const update = btn(T.updateNow, () => post('shield_update'));
    update.disabled = !!SET.shieldBusy;
    return [
      row(T.setShield, T.setShieldHint, toggle(SET.shieldEnabled, () => post('shield_global'))),
      h2(T.lists), hint(T.listsHint),
      ...Object.entries(T.groups).map(([g, [name, text]]) => {
        const of = lists.filter((l) => l.group === g);
        return row(name, `${text} (${of.map((l) => l.name.replace(/ – .*/, '')).filter((x, i, all) => all.indexOf(x) === i).join(', ')})`, toggle(of.some((l) => l.on), (v) => post('shield_list', { id: g, on: v })));
      }),
      row(when, '', update),
      h2(T.allowed), listOf(SET.allowedSites.map((x) => el('div', { class: 'list-row' }, el('span', { class: 'grow', text: x }), btn(T.remove, () => post('shield_allow_remove', { site: x }), 'danger'))), T.noAllowed),
      h2(T.popupSites), listOf((SET.popupSites || []).map((x) => el('div', { class: 'list-row' }, el('span', { class: 'grow', text: x }), btn(T.remove, () => post('popup_site', { site: x }), 'danger'))), T.noPopupSites),
      h2(T.hiddenEls), listOf((SET.hiddenElements || []).map((x) => el('div', { class: 'list-row' }, el('div', { class: 'grow' }, el('b', { text: x.site }), el('span', { text: T.hiddenCount(x.count) })), btn(T.showAgain, () => post('shield_unhide', { site: x.site })))), T.noHidden),
    ];
  },
  extensoes: () => {
    if (EXTS === null) { EXTS = []; post('ext_list'); }
    const items = EXTS.map((x) => el('div', { class: 'list-row' },
      el('span', { class: 'ext-ico', html: icon('puzzle') }),
      el('div', { class: 'grow' }, el('b', { text: x.name }), el('span', { text: x.enabled ? T.extOn : T.extOff })),
      x.popup ? btn(T.extPopup, () => post('ext_open', { id: x.id, page: 'popup' })) : null,
      x.options ? btn(T.extOptions, () => post('ext_open', { id: x.id, page: 'options' })) : null,
      toggle(x.enabled, (v) => post('ext_toggle', { id: x.id, on: v })),
      btn(T.remove, () => post('ext_remove', { id: x.id }), 'danger')));
    return [hint(T.extHint), btn(T.extLoad, () => post('ext_add'), 'main'), listOf(items, T.noExtensions)];
  },
  ajuda: () => T.keys.map(([name, keys]) => el('div', { class: 'key-group' }, h2(name), el('div', { class: 'keys' }, ...keys.flatMap(([what, key]) => [el('span', { text: what }), el('kbd', { text: key })])))),
  sobre: () => [
    el('div', { class: 'about' }, el('div', { class: 'about-mark', html: LOGO_MARK }), el('div', {}, el('b', { text: T.about(SET.version || '') }), el('span', { text: T.licenses }))),
    row(T.dataFolder, SET.dataDir || '', btn(T.open, () => post('open_data_dir'))),
  ],
};
const sectionContent = (k) => SECTIONS[k]();

/// Preferências que mudam a própria interface.
function applyUiPrefs() {
  if (!SET.prefs) return;
  $('#btn-split').hidden = !P('show_split');
  $('#btn-memory').hidden = !P('show_memory');
  document.documentElement.classList.toggle('calm', !!P('reduce_motion'));
  $('#ntp-sites').hidden = !P('ntp_sites') || S.window === 'private';
  renderTopSites(topSites);
  renderFoot();
}

chrome.webview.addEventListener('message', (ev) => {
  const m = ev.data;
  if (m.type === 'permissions') { PERMS = m.items; touchInternal(); }
  else if (m.type === 'siteData') { SITES = m.items.sort((a, b) => a.site.localeCompare(b.site)); touchInternal(); }
});
