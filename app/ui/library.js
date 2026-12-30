// ---------------------------------------------------------------- senhas, downloads e histórico
// Páginas internas pluma://passwords, pluma://downloads e pluma://history, o botão de downloads
// da barra e a janela "Limpar dados".
Object.assign(STRINGS.pt, {
  passwords: 'Senhas', downloads: 'Downloads', historyPage: 'Histórico',
  pwSearch: 'Pesquisar senhas', pwNew: 'Adicionar senha', pwImport: 'Importar de um arquivo…', pwExport: 'Exportar senhas…', pwSettings: 'Configurações de senhas', pwMore: 'Mais opções',
  pwNone: 'Nenhuma senha salva', pwNoneHint: 'Ao entrar num site, o Pluma pergunta se você quer guardar a senha. Para trazer as de outro navegador, exporte-as lá para um arquivo CSV e importe aqui.',
  pwNoMatch: 'Nada encontrado.', pwPick: 'Escolha uma senha na lista.',
  pwSite: 'Site', pwUser: 'Usuário', pwPass: 'Senha', pwNoUser: '(sem usuário)', pwShow: 'Mostrar', pwHide: 'Ocultar', copy: 'Copiar', copied: 'Copiado',
  pwChanged: (d) => `Alterada em ${d}`, pwUsed: (d) => `Usada em ${d}`, pwDelete: (s) => `Excluir a senha de ${s}?`, pwDeleteYes: 'Excluir', pwGenerate: 'Gerar senha forte', pwOpen: 'Abrir site',
  pwWeak: 'Senha fraca: curta ou fácil de adivinhar. Troque-a no site.', pwReused: 'Senha repetida em outro site. Se um vazar, o outro fica exposto.',
  pwKeep: 'Deixe em branco para manter a atual', pwNoHello: 'Este computador não tem PIN, rosto nem digital configurados no Windows. Quem usar sua conta consegue ver as senhas.',
  pwCount: (n) => n === 1 ? '1 senha' : `${n} senhas`,
  askSave: (h) => `Salvar a senha de ${h}?`, askUpdate: (h) => `Atualizar a senha de ${h}?`, saveIt: 'Salvar', updateIt: 'Atualizar', neverHere: 'Nunca neste site',
  insecureTitle: 'Conexão não segura', insecureText: (h) => `${h} não abre com proteção (https). O que você digitar lá pode ser visto por outros.`,
  dlNone: 'Nenhum download ainda.', dlSearch: 'Pesquisar downloads', dlFolder: 'Abrir pasta de downloads', dlClear: 'Limpar lista', dlAll: 'Mostrar todos os downloads', dlShow: 'Mostrar na pasta', dlOpen: 'Abrir', dlPause: 'Pausar', dlResume: 'Continuar', dlCancel: 'Cancelar', dlRetry: 'Baixar de novo', dlRemove: 'Tirar da lista',
  dlGoPage: 'Ir para a página do download', dlCopy: 'Copiar link do download', dlDelete: 'Excluir arquivo',
  dlCloseTitle: 'Fechar o Pluma?', dlCloseText: (n) => n === 1 ? 'Um download ainda não terminou. Se fechar agora, ele será cancelado.' : `${n} downloads ainda não terminaram. Se fechar agora, eles serão cancelados.`,
  dlCloseYes: (n) => n === 1 ? 'Fechar e cancelar o download' : 'Fechar e cancelar os downloads', dlCloseNo: 'Continuar baixando',
  dlManyTitle: 'Baixar vários arquivos?', dlManyText: (h) => `${h} quer baixar vários arquivos seguidos.`, dlManyYes: 'Permitir', dlManyNo: 'Bloquear',
  dlState: { paused: 'Pausado', failed: 'Interrompido', canceled: 'Cancelado', blocked: 'Bloqueado por ser perigoso', missing: 'Arquivo movido ou apagado' },
  dlLeft: (t) => `${t} restantes`, dlProgram: 'Este arquivo é um programa. Só abra se confia em quem o enviou.', dlOpenAnyway: 'Abrir assim mesmo',
  hsSearch: 'Pesquisar no histórico', hsClear: 'Limpar dados…', hsNone: 'O histórico está vazio.', hsToday: 'Hoje', hsYesterday: 'Ontem', hsMore: 'Mostrar mais', hsRemove: 'Remover do histórico', hsForget: (h) => `Esquecer ${h}`,
  clTitle: 'Limpar dados de navegação', clWhen: 'Período', clNow: 'Limpar agora',
  clRanges: [[1, 'Última hora'], [4, 'Últimas 4 horas'], [24, 'Últimas 24 horas'], [168, 'Últimos 7 dias'], [0, 'Tudo']],
  clKinds: { history: ['Histórico de navegação', 'Páginas visitadas e atalhos da Nova aba.'], downloads: ['Lista de downloads', 'Os arquivos baixados continuam no computador.'], site: ['Cookies e dados de sites', 'Você sai da maioria dos sites.'], cache: ['Arquivos temporários', 'Os sites podem abrir mais devagar na primeira vez.'], forms: ['Dados de formulários', 'Textos que você digitou em formulários.'] },
  clKept: 'Senhas e favoritos não são apagados.',
});
Object.assign(STRINGS.en, {
  passwords: 'Passwords', downloads: 'Downloads', historyPage: 'History',
  pwSearch: 'Search passwords', pwNew: 'Add password', pwImport: 'Import from a file…', pwExport: 'Export passwords…', pwSettings: 'Password settings', pwMore: 'More options',
  pwNone: 'No saved passwords', pwNoneHint: 'When you sign in to a site, Pluma asks if you want to keep the password. To bring them from another browser, export them there to a CSV file and import it here.',
  pwNoMatch: 'Nothing found.', pwPick: 'Pick a password from the list.',
  pwSite: 'Site', pwUser: 'Username', pwPass: 'Password', pwNoUser: '(no username)', pwShow: 'Show', pwHide: 'Hide', copy: 'Copy', copied: 'Copied',
  pwChanged: (d) => `Changed on ${d}`, pwUsed: (d) => `Used on ${d}`, pwDelete: (s) => `Delete the password for ${s}?`, pwDeleteYes: 'Delete', pwGenerate: 'Generate strong password', pwOpen: 'Open site',
  pwWeak: 'Weak password: short or easy to guess. Change it on the site.', pwReused: 'This password is also used on another site. If one leaks, the other is exposed.',
  pwKeep: 'Leave empty to keep the current one', pwNoHello: 'This computer has no PIN, face or fingerprint set up in Windows. Anyone using your account can see the passwords.',
  pwCount: (n) => n === 1 ? '1 password' : `${n} passwords`,
  askSave: (h) => `Save the password for ${h}?`, askUpdate: (h) => `Update the password for ${h}?`, saveIt: 'Save', updateIt: 'Update', neverHere: 'Never on this site',
  insecureTitle: 'Connection not secure', insecureText: (h) => `${h} does not open with protection (https). What you type there can be seen by others.`,
  dlNone: 'No downloads yet.', dlSearch: 'Search downloads', dlFolder: 'Open downloads folder', dlClear: 'Clear list', dlAll: 'Show all downloads', dlShow: 'Show in folder', dlOpen: 'Open', dlPause: 'Pause', dlResume: 'Resume', dlCancel: 'Cancel', dlRetry: 'Download again', dlRemove: 'Remove from list',
  dlGoPage: 'Go to download page', dlCopy: 'Copy download link', dlDelete: 'Delete file',
  dlCloseTitle: 'Close Pluma?', dlCloseText: (n) => n === 1 ? 'A download has not finished. If you close now, it will be canceled.' : `${n} downloads have not finished. If you close now, they will be canceled.`,
  dlCloseYes: (n) => n === 1 ? 'Close and cancel the download' : 'Close and cancel the downloads', dlCloseNo: 'Keep downloading',
  dlManyTitle: 'Download multiple files?', dlManyText: (h) => `${h} wants to download several files in a row.`, dlManyYes: 'Allow', dlManyNo: 'Block',
  dlState: { paused: 'Paused', failed: 'Interrupted', canceled: 'Canceled', blocked: 'Blocked as dangerous', missing: 'File moved or deleted' },
  dlLeft: (t) => `${t} left`, dlProgram: 'This file is a program. Only open it if you trust who sent it.', dlOpenAnyway: 'Open anyway',
  hsSearch: 'Search history', hsClear: 'Clear data…', hsNone: 'History is empty.', hsToday: 'Today', hsYesterday: 'Yesterday', hsMore: 'Show more', hsRemove: 'Remove from history', hsForget: (h) => `Forget ${h}`,
  clTitle: 'Clear browsing data', clWhen: 'Time range', clNow: 'Clear now',
  clRanges: [[1, 'Last hour'], [4, 'Last 4 hours'], [24, 'Last 24 hours'], [168, 'Last 7 days'], [0, 'Everything']],
  clKinds: { history: ['Browsing history', 'Visited pages and New tab shortcuts.'], downloads: ['Downloads list', 'Downloaded files stay on the computer.'], site: ['Cookies and site data', 'Signs you out of most sites.'], cache: ['Temporary files', 'Sites may open slower the first time.'], forms: ['Form data', 'Text you typed in forms.'] },
  clKept: 'Passwords and bookmarks are not deleted.',
});

// Preferência atual (ver `Prefs` em features.rs).
const P = (k) => SET.prefs && SET.prefs[k];
const setPref = (key, value) => post('set_pref', { key, value });
const localeTag = () => lang === 'pt' ? 'pt-BR' : 'en-US';
const dateText = (unix) => new Date(unix * 1000).toLocaleDateString(localeTag(), { day: 'numeric', month: 'long', year: 'numeric' });
function copyText(text) {
  const t = el('textarea', { style: 'position:fixed;opacity:0' });
  t.value = text; document.body.append(t); t.select(); document.execCommand('copy'); t.remove();
}
const iconBtn = (name, label, run, cls = '') => {
  const b = el('button', { class: 'ib ' + cls, title: label, 'aria-label': label, html: icon(name) });
  b.addEventListener('click', (e) => { e.stopPropagation(); run(e); });
  return b;
};
const searchBox = (id, value, placeholder, onInput) => {
  const i = el('input', { id, type: 'text', spellcheck: 'false', autocomplete: 'off', placeholder, 'aria-label': placeholder });
  i.value = value;
  i.addEventListener('input', () => onInput(i.value));
  return el('div', { class: 'lib-search' }, el('span', { html: icon('search') }), i);
};
const libPage = (title, tools, ...body) => [el('div', { class: 'lib' }, el('div', { class: 'lib-head' }, el('h1', { text: title }), el('span', { class: 'spacer' }), ...tools), ...body)];
const faviconOf = (src, name = 'globe') => el('span', { class: 'bm-fav', 'aria-hidden': 'true', ...(src ? {} : { html: icon(name) }) }, src ? el('img', { src, alt: '' }) : null);

// ---------------------------------------------------------------- senhas
let PW = { items: [], never: [], hello: true };
let pwQuery = '', pwSel = 0, pwEdit = false, pwDeleting = false;
const pwShown = new Map();
const siteName = (origin) => origin.replace(/^https?:\/\//, '').replace(/^www\./, '');
function passwordsPage() {
  const q = fold(pwQuery.trim());
  const items = PW.items.filter((l) => !q || fold(l.origin).includes(q) || fold(l.user).includes(q)).sort((a, b) => siteName(a.origin).localeCompare(siteName(b.origin)) || a.user.localeCompare(b.user));
  if (pwSel > 0 && !PW.items.some((l) => l.id === pwSel)) { pwSel = 0; pwEdit = false; }
  if (!pwSel && items.length) pwSel = items[0].id;
  const more = iconBtn('ellipsis-vertical', T.pwMore, () => {
    const r = more.getBoundingClientRect(); menuOwner = null;
    showMenu([{ icon: icon('import'), label: T.pwImport, run: () => post('passwords_import') }, PW.items.length ? { icon: icon('upload'), label: T.pwExport, run: () => post('passwords_export') } : null, '-',
      { icon: icon('settings'), label: T.pwSettings, run: () => post('open_settings', { section: 'senhas' }) }].filter(Boolean), r.right, r.bottom + 4, true);
  });
  const add = btn(T.pwNew, () => { pwSel = -1; pwEdit = true; touchInternal(); }, 'main');
  const tools = [PW.items.length ? searchBox('pw-q', pwQuery, T.pwSearch, (v) => { pwQuery = v; touchInternal(); }) : null, add, more].filter(Boolean);
  if (!PW.items.length && pwSel !== -1) {
    return libPage(T.passwords, tools, el('div', { class: 'lib-empty' }, el('span', { html: icon('key-round') }), el('b', { text: T.pwNone }), el('p', { text: T.pwNoneHint }), btn(T.pwImport, () => post('passwords_import'))));
  }
  const list = el('div', { class: 'pw-list', role: 'listbox' }, el('div', { class: 'pw-count', text: T.pwCount(items.length) }), ...items.map((l) => {
    const b = el('button', { role: 'option', 'aria-selected': String(l.id === pwSel) }, faviconOf(l.icon), el('span', { class: 'two' }, el('b', { text: siteName(l.origin) }), el('span', { text: l.user || T.pwNoUser })),
      l.weak || l.reused ? el('span', { class: 'warn', html: icon('triangle-alert'), title: l.weak ? T.pwWeak : T.pwReused }) : null);
    b.addEventListener('click', () => { pwSel = l.id; pwEdit = pwDeleting = false; pwShown.clear(); touchInternal(); });
    return b;
  }), items.length ? null : el('p', { class: 'set-hint', text: T.pwNoMatch }));
  return libPage(T.passwords, tools, PW.hello || !P('passwords_lock') ? null : el('p', { class: 'note', text: T.pwNoHello }), el('div', { class: 'pw' }, list, passwordDetail()));
}
function passwordDetail() {
  const isNew = pwSel === -1, l = isNew ? { id: 0, origin: '', user: '' } : PW.items.find((x) => x.id === pwSel);
  if (!l) return el('div', { class: 'pw-detail' }, el('p', { class: 'set-hint', text: T.pwPick }));
  const field = (label, ...c) => el('div', { class: 'pw-field' }, el('span', { class: 'k', text: label }), el('div', { class: 'v' }, ...c));
  if (pwEdit) {
    const input = (id, value, placeholder = '') => { const i = el('input', { id, type: 'text', spellcheck: 'false', autocomplete: 'off', placeholder }); i.value = value; return i; };
    const label = (i, t) => { i.setAttribute('aria-label', t); return i; };
    const site = label(input('pw-site', l.origin, 'https://'), T.pwSite), user = label(input('pw-user', l.user), T.pwUser), pass = label(input('pw-pass', pwShown.get(l.id) || '', isNew ? '' : T.pwKeep), T.pwPass);
    const form = el('form', { class: 'pw-detail' }, el('h2', { text: isNew ? T.pwNew : siteName(l.origin) }),
      field(T.pwSite, isNew ? site : el('span', { text: l.origin })), field(T.pwUser, user), field(T.pwPass, pass, iconBtn('rotate-cw', T.pwGenerate, () => post('password_generate'))),
      el('div', { class: 'pw-actions' }, el('button', { type: 'submit', class: 'set-btn main', text: T.save }), btn(T.cancel, () => { pwEdit = false; if (isNew) pwSel = 0; touchInternal(); })));
    form.addEventListener('submit', (e) => {
      e.preventDefault();
      if (isNew && (!site.value.trim() || !pass.value)) { (site.value.trim() ? pass : site).focus(); return; }
      post('password_save', { id: l.id, site: site.value.trim(), user: user.value.trim(), password: pass.value });
      pwEdit = false; pwShown.clear(); if (isNew) pwSel = 0;
    });
    for (const b of form.querySelectorAll('button:not([type])')) b.type = 'button';
    setTimeout(() => { if (document.activeElement === document.body) (isNew ? site : user).focus(); }, 0);
    return form;
  }
  const shown = pwShown.get(l.id);
  const copyUser = iconBtn('copy', T.copy, () => { copyText(l.user); flash(copyUser); });
  return el('div', { class: 'pw-detail' },
    el('div', { class: 'pw-top' }, faviconOf(l.icon), el('h2', { text: siteName(l.origin) }), el('span', { class: 'spacer' }), btn(T.edit.replace('…', ''), () => { pwEdit = true; touchInternal(); }), btn(T.deleteIt, () => { pwDeleting = true; touchInternal(); }, 'danger')),
    pwDeleting ? el('div', { class: 'note ask' }, el('span', { class: 'grow', text: T.pwDelete(siteName(l.origin)) }), btn(T.cancel, () => { pwDeleting = false; touchInternal(); }), btn(T.pwDeleteYes, () => { pwDeleting = false; post('password_remove', { id: l.id }); }, 'danger')) : null,
    l.weak ? el('p', { class: 'note', text: T.pwWeak }) : null, l.reused ? el('p', { class: 'note', text: T.pwReused }) : null,
    field(T.pwSite, el('button', { class: 'link', text: l.origin, title: T.pwOpen, onclick: () => post('navigate', { text: l.origin, new_tab: true }) })),
    field(T.pwUser, el('span', { class: 'sel', text: l.user || T.pwNoUser }), l.user ? copyUser : null),
    field(T.pwPass, el('span', { class: 'sel secret', text: shown || '••••••••••' }), iconBtn(shown ? 'eye-off' : 'eye', shown ? T.pwHide : T.pwShow, () => { if (shown) { pwShown.clear(); touchInternal(); } else post('password_reveal', { id: l.id }); }),
      iconBtn('copy', T.copy, () => post('password_copy', { id: l.id }), 'pw-copy')),
    el('p', { class: 'set-hint', text: `${T.pwChanged(dateText(l.changed))} · ${T.pwUsed(dateText(l.used))}` }));
}
function flash(b) { const old = b.innerHTML; b.innerHTML = icon('check'); b.title = T.copied; setTimeout(() => { b.innerHTML = old; b.title = T.copy; }, 1400); }

// ---------------------------------------------------------------- downloads
// Como no Firefox e no Chrome: o painel abre sozinho quando um download começa, um ponto
// avisa quando algo termina com o painel fechado, e o clique direito traz as outras ações.
let DL = [], dlQuery = '', dlFresh = new Set(), dlFirst = true, dlAsk = 0, dlAttention = false, dlAutoClose = 0;
const dlRunning = (d) => d.state === 'active' || d.state === 'paused';
const bytes = (n) => { const u = ['B', 'KB', 'MB', 'GB', 'TB']; let i = 0; while (n >= 1000 && i < 4) { n /= 1024; i++; } return `${n.toLocaleString(localeTag(), { maximumFractionDigits: i > 1 && n < 100 ? 1 : 0 })} ${u[i]}`; };
const spell = (s) => s < 60 ? `${Math.max(1, Math.round(s))} s` : s < 3600 ? `${Math.round(s / 60)} min` : `${Math.floor(s / 3600)} h ${Math.round(s % 3600 / 60)} min`;
const fileIcon = (name) => /\.(png|jpe?g|gif|webp|svg|bmp|avif|heic)$/i.test(name) ? 'file-image' : /\.(mp4|mkv|webm|mov|avi)$/i.test(name) ? 'file-video' : /\.(mp3|wav|flac|ogg|m4a)$/i.test(name) ? 'file-music' : /\.(zip|rar|7z|gz|tar|iso)$/i.test(name) ? 'file-archive' : /\.(pdf|docx?|txt|odt|xlsx?|pptx?|csv)$/i.test(name) ? 'file-text' : /\.(exe|msi)$/i.test(name) ? 'app-window' : 'file';
const hhmm = (t) => new Date(t * 1000).toLocaleTimeString(localeTag(), { hour: '2-digit', minute: '2-digit' });
function dlStatus(d, page) {
  if (d.state === 'active') {
    const size = d.total > 0 ? `${bytes(d.received)} / ${bytes(d.total)}` : bytes(d.received);
    return [size, d.speed > 0 ? `${bytes(d.speed)}/s` : '', d.speed > 0 && d.total > 0 ? T.dlLeft(spell((d.total - d.received) / d.speed)) : ''].filter(Boolean).join(' · ');
  }
  if (d.state === 'paused') return `${T.dlState.paused} · ${bytes(d.received)}${d.total > 0 ? ' / ' + bytes(d.total) : ''}`;
  // Na página a data já está no título do grupo: a hora completa a informação.
  const when = page ? hhmm(d.ended || d.started) : '';
  if (d.state === 'done') return d.missing ? [T.dlState.missing, when].filter(Boolean).join(' · ') : [bytes(d.received || d.total || 0), hostOf(d.url), when].filter(Boolean).join(' · ');
  return [T.dlState[d.state], hostOf(d.url), when].filter(Boolean).join(' · ');
}
const dlAct = (d, action) => post('download_action', { id: d.id, action });
function openDownload(d) {
  if (d.state !== 'done' || d.missing) return;
  // Programas pedem uma confirmação; o resto abre direto.
  if (d.program && dlAsk !== d.id) { dlAsk = d.id; drawDownloads(); return; }
  dlAsk = 0; drawDownloads(); dlAct(d, 'open');
}
function dlMenu(d, x, y) {
  const done = d.state === 'done' && !d.missing, live = dlRunning(d) && d.live, it = (i, label, run) => ({ icon: icon(i), label, run });
  const items = [
    done ? it('external-link', T.dlOpen, () => openDownload(d)) : null,
    done ? it('folder', T.dlShow, () => dlAct(d, 'show')) : null,
    d.state === 'active' && d.live ? it('pause', T.dlPause, () => dlAct(d, 'pause')) : null,
    (d.state === 'paused' || d.state === 'failed') && d.live ? it('play', T.dlResume, () => dlAct(d, 'resume')) : null,
    live ? it('x', T.dlCancel, () => dlAct(d, 'cancel')) : null,
    !dlRunning(d) && (d.state !== 'done' || d.missing) && d.state !== 'blocked' ? it('rotate-cw', T.dlRetry, () => dlAct(d, 'retry')) : null,
    '-',
    /^https?:/.test(d.page || d.url) ? it('square-arrow-out-up-right', T.dlGoPage, () => dlAct(d, 'page')) : null,
    /^https?:/.test(d.url) ? it('copy', T.dlCopy, () => dlAct(d, 'copy')) : null,
    '-',
    done ? it('trash-2', T.dlDelete, () => dlAct(d, 'delete')) : null,
    !dlRunning(d) ? it('x', T.dlRemove, () => dlAct(d, 'remove')) : null,
  ].filter(Boolean).filter((x, i, a) => x !== '-' || (i > 0 && a[i - 1] !== '-' && i < a.length - 1));
  const inPanel = layer === 'downloads';
  menuOwner = null; showMenu(items, x, y, false); menuInDownloads = inPanel; syncOverlay();
}
function downloadRow(d, page) {
  const done = d.state === 'done' && !d.missing;
  const main = el('button', { class: 'dl-main', title: d.path, disabled: !done }, el('span', { class: 'dl-ico', html: icon(fileIcon(d.name)) }),
    el('span', { class: 'two' }, el('b', { text: d.name }), el('span', { class: d.state === 'blocked' || d.state === 'failed' ? 'bad' : '', text: dlStatus(d, page) }),
      dlRunning(d) ? el('span', { class: 'bar' + (d.total > 0 ? '' : ' free') }, el('i', { style: `width:${d.total > 0 ? Math.min(100, d.received / d.total * 100) : 30}%` })) : null));
  main.addEventListener('click', () => openDownload(d));
  const acts = [];
  if (d.state === 'active' && d.live) acts.push(iconBtn('pause', T.dlPause, () => dlAct(d, 'pause')));
  if ((d.state === 'paused' || d.state === 'failed') && d.live) acts.push(iconBtn('play', T.dlResume, () => dlAct(d, 'resume')));
  if (dlRunning(d) && d.live) acts.push(iconBtn('x', T.dlCancel, () => dlAct(d, 'cancel')));
  if (d.state === 'done' && !d.missing) acts.push(iconBtn('folder', T.dlShow, () => dlAct(d, 'show')));
  if (!dlRunning(d) && (d.state !== 'done' || d.missing) && d.state !== 'blocked') acts.push(iconBtn('rotate-cw', T.dlRetry, () => dlAct(d, 'retry')));
  if (!dlRunning(d)) acts.push(iconBtn('trash-2', T.dlRemove, () => dlAct(d, 'remove')));
  const row = el('div', { class: 'dl' }, main, ...acts, dlAsk === d.id ? el('div', { class: 'note ask' }, el('span', { class: 'grow', text: T.dlProgram }), btn(T.cancel, () => { dlAsk = 0; drawDownloads(); }), btn(T.dlOpenAnyway, () => openDownload(d))) : null);
  row.addEventListener('contextmenu', (e) => { e.preventDefault(); e.stopPropagation(); dlMenu(d, e.clientX, e.clientY); });
  return row;
}
const dlSorted = () => DL.slice().sort((a, b) => b.started - a.started || b.id - a.id);
function downloadsPage() {
  const q = fold(dlQuery.trim()), items = dlSorted().filter((d) => !q || fold(d.name).includes(q) || fold(d.url).includes(q));
  // Agrupados por dia, como o histórico (e como no Chrome).
  const day = (t) => { const d = new Date(t * 1000); d.setHours(0, 0, 0, 0); return d.getTime(); };
  const today = day(Date.now() / 1000), names = { [today]: T.hsToday, [today - 864e5]: T.hsYesterday }, nodes = [];
  let last;
  for (const d of items) {
    const k = day(d.started);
    if (k !== last) { last = k; nodes.push(el('h2', { text: names[k] || new Date(k).toLocaleDateString(localeTag(), { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }) })); }
    nodes.push(downloadRow(d, true));
  }
  return libPage(T.downloads, [DL.length ? searchBox('dl-q', dlQuery, T.dlSearch, (v) => { dlQuery = v; touchInternal(); }) : null, btn(T.dlFolder, () => dlAct({ id: 0 }, 'folder')), DL.some((d) => !dlRunning(d)) ? btn(T.dlClear, () => dlAct({ id: 0 }, 'clear')) : null].filter(Boolean),
    items.length ? el('div', { class: 'dl-list' }, ...nodes) : el('div', { class: 'lib-empty' }, el('span', { html: icon('download') }), el('b', { text: q ? T.pwNoMatch : T.dlNone })));
}
function drawDownloads() {
  const b = $('#btn-downloads'), run = DL.filter(dlRunning);
  // Como no Firefox: o botão aparece quando algo é baixado nesta execução.
  b.hidden = !dlFresh.size;
  b.title = T.downloads + ' (Ctrl+J)'; b.setAttribute('aria-label', b.title);
  const known = run.filter((d) => d.total > 0), part = known.length ? known.reduce((s, d) => s + d.received, 0) / known.reduce((s, d) => s + d.total, 0) : 0;
  b.classList.toggle('busy', run.length > 0);
  b.classList.toggle('done', dlAttention && !run.length);
  b.style.setProperty('--p', Math.round(part * 360) + 'deg');
  if (layer === 'downloads' || (layer === 'menu' && menuInDownloads)) drawDownloadPanel();
  if (S.url === 'pluma://downloads') touchInternal();
}
function drawDownloadPanel() {
  const items = dlSorted().slice(0, 6), all = btn(T.dlAll, () => { closeLayer(); post('open_internal', { page: 'downloads' }); }, 'wide');
  $('#dl-panel').replaceChildren(...(items.length ? items.map((d) => downloadRow(d, false)) : [el('p', { class: 'set-hint', text: T.dlNone })]), all);
}
function openDownloadPanel(auto) {
  clearTimeout(dlAutoClose);
  dlAttention = false; $('#btn-downloads').hidden = false; $('#btn-downloads').classList.remove('done');
  $('#dl-panel').setAttribute('aria-label', T.downloads);
  openLayer('downloads'); drawDownloadPanel(); post('downloads_check');
  place($('#dl-panel'), () => { const r = $('#btn-downloads').getBoundingClientRect(), p = $('#dl-panel'); p.style.top = r.bottom + 6 + 'px'; p.style.left = Math.max(8, Math.min(r.right - p.offsetWidth, innerWidth - p.offsetWidth - 8)) + 'px'; });
  // Aberto sozinho: some depois de alguns segundos se ninguém mexer nele (como no Chrome).
  if (auto) dlAutoClose = setTimeout(() => { const p = $('#dl-panel'); if (layer === 'downloads' && !p.matches(':hover') && !p.contains(document.activeElement)) closeLayer(); }, 5000);
}
// Lista na tela: de tempos em tempos, confere se algum arquivo foi movido ou apagado.
setInterval(() => { if (!document.hidden && DL.length && (layer === 'downloads' || S.url === 'pluma://downloads')) post('downloads_check'); }, 3000);
$('#btn-downloads').insertAdjacentHTML('afterbegin', icon('download'));
$('#btn-downloads').addEventListener('click', () => { if (layer === 'downloads') { closeLayer(); return; } openDownloadPanel(false); });
$('#dl-panel').addEventListener('mouseenter', () => clearTimeout(dlAutoClose));
document.addEventListener('mousedown', (e) => { if (layer === 'downloads' && !e.target.closest('#dl-panel') && !e.target.closest('#btn-downloads')) closeLayer(); });

// ---------------------------------------------------------------- perguntas
// Uma pergunta de cada vez; fechar sem escolher chama `dismiss` (Esc, clique fora).
function askBox(title, text, no, yes, onNo, onYes, dismiss = onNo) {
  if (layer) closeLayer();
  const answer = (f) => () => { askDismiss = null; closeLayer(); f(); };
  const n = el('button', { text: no, onclick: answer(onNo) }), y = el('button', { class: 'primary', text: yes, onclick: answer(onYes) });
  $('#ask-panel').replaceChildren(el('h2', { id: 'ask-title', text: title }), el('p', { class: 'set-hint', text }), el('div', { class: 'actions' }, el('span', { class: 'spacer' }), n, y));
  openLayer('ask'); askDismiss = dismiss;
  setTimeout(() => n.focus(), 0);
}

// ---------------------------------------------------------------- histórico
let HS = { items: [], more: false }, hsQuery = '', hsLimit = 200, HSMENU = [];
let hsTimer = 0;
const askHistory = () => post('history_page', { q: hsQuery, limit: hsLimit });
function historyPageView() {
  const day = (t) => { const d = new Date(t * 1000); d.setHours(0, 0, 0, 0); return d.getTime(); };
  const today = day(Date.now() / 1000), names = { [today]: T.hsToday, [today - 864e5]: T.hsYesterday };
  const nodes = [];
  let last;
  for (const h of HS.items) {
    const d = day(h.at);
    if (d !== last) { last = d; nodes.push(el('h2', { text: names[d] || new Date(d).toLocaleDateString(localeTag(), { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }) })); }
    const open = el('button', { class: 'hs-main', title: h.url }, el('time', { text: new Date(h.at * 1000).toLocaleTimeString(localeTag(), { hour: '2-digit', minute: '2-digit' }) }), faviconOf(h.icon), el('b', { text: h.title || displayUrl(h.url) }), el('span', { text: hostOf(h.url) }));
    open.addEventListener('click', (e) => post('navigate', { text: h.url, new_tab: e.ctrlKey }));
    open.addEventListener('auxclick', (e) => { if (e.button === 1) post('navigate', { text: h.url, new_tab: true }); });
    const drop = () => { HS.items = HS.items.filter((x) => x.url !== h.url); post('history_remove', { url: h.url }); touchInternal(); };
    const row = el('div', { class: 'hs' }, open, iconBtn('x', T.hsRemove, drop));
    row.addEventListener('contextmenu', (e) => {
      e.preventDefault(); menuOwner = null;
      showMenu([{ icon: icon('external-link'), label: T.openNewTab, run: () => post('navigate', { text: h.url, new_tab: true }) }, '-', { icon: icon('x'), label: T.hsRemove, run: drop },
        h.host ? { icon: icon('trash-2'), label: T.hsForget(h.host), run: () => post('history_forget', { host: h.host }) } : null].filter(Boolean), e.clientX, e.clientY, false);
    });
    nodes.push(row);
  }
  if (HS.more) nodes.push(btn(T.hsMore, () => { hsLimit += 300; askHistory(); }));
  return libPage(T.historyPage, [searchBox('hs-q', hsQuery, T.hsSearch, (v) => { hsQuery = v; hsLimit = 200; clearTimeout(hsTimer); hsTimer = setTimeout(askHistory, 120); }), btn(T.hsClear, openClearData)],
    ...(nodes.length ? nodes : [el('div', { class: 'lib-empty' }, el('span', { html: icon('history') }), el('b', { text: hsQuery ? T.pwNoMatch : T.hsNone }))]));
}

// ---------------------------------------------------------------- limpar dados
const clChosen = new Set(['history', 'downloads', 'site', 'cache']);
function openClearData() {
  const panel = $('#clear-panel');
  const range = select(T.clRanges.map(([h, n]) => [String(h), n]), '1', () => {});
  panel.setAttribute('aria-label', T.clTitle);
  panel.replaceChildren(el('h2', { text: T.clTitle }), el('label', { class: 'cl-when' }, el('span', { text: T.clWhen }), range),
    ...Object.entries(T.clKinds).map(([k, [name, hint]]) => {
      const c = el('input', { type: 'checkbox' });
      c.checked = clChosen.has(k);
      c.addEventListener('change', () => { if (c.checked) clChosen.add(k); else clChosen.delete(k); });
      return el('label', { class: 'cl-row' }, c, el('span', {}, el('b', { text: name }), el('small', { text: hint })));
    }),
    el('p', { class: 'set-hint', text: T.clKept }),
    el('div', { class: 'actions' }, el('span', { class: 'spacer' }), el('button', { text: T.cancel, onclick: closeLayer }), el('button', { class: 'primary', text: T.clNow, onclick: () => { post('clear_data', { what: [...clChosen], hours: Number(range.value) }); closeLayer(); if (S.url === 'pluma://history') askHistory(); } })));
  openLayer('clear');
  setTimeout(() => range.focus(), 0);
}

// ---------------------------------------------------------------- mensagens
chrome.webview.addEventListener('message', (ev) => {
  const m = ev.data;
  if (m.type === 'passwords') { PW = m; touchInternal(); }
  else if (m.type === 'password') { pwShown.clear(); pwShown.set(m.id, m.password); touchInternal(); }
  else if (m.type === 'passwordCopied') { const b = $('.pw-copy'); if (b && m.ok) flash(b); }
  else if (m.type === 'passwordGenerated') { const i = $('#pw-pass'); if (i) { i.value = m.password; i.focus(); i.select(); } }
  else if (m.type === 'downloads') {
    if (!dlFirst) for (const d of m.items) if (dlRunning(d) || (!DL.some((x) => x.id === d.id) && d.live)) dlFresh.add(d.id);
    if (dlFirst) for (const d of m.items) if (dlRunning(d)) dlFresh.add(d.id);
    // Terminou algo com o painel fechado: o botão ganha um ponto até o painel ser aberto.
    const panelOpen = layer === 'downloads' || (layer === 'menu' && menuInDownloads);
    if (!panelOpen && m.items.some((d) => d.state === 'done' && DL.some((x) => x.id === d.id && dlRunning(x)))) dlAttention = true;
    dlFirst = false; DL = m.items; drawDownloads();
  }
  else if (m.type === 'downloadStarted') {
    dlFresh.add(0); const b = $('#btn-downloads'); b.hidden = false; b.classList.remove('hop'); void b.offsetWidth; b.classList.add('hop');
    if (!layer || layer === 'downloads') openDownloadPanel(true);
  }
  else if (m.type === 'askCloseDownloads') askBox(T.dlCloseTitle, T.dlCloseText(m.count), T.dlCloseNo, T.dlCloseYes(m.count), () => {}, () => post('quit_anyway'));
  else if (m.type === 'askManyDownloads') askBox(T.dlManyTitle, T.dlManyText(m.host), T.dlManyNo, T.dlManyYes, () => post('many_downloads', { id: m.id, allow: false }), () => post('many_downloads', { id: m.id, allow: true }), () => post('many_downloads', { id: m.id, allow: null }));
  else if (m.type === 'historyList') {
    if (m.menu) { HSMENU = m.items; if (menuView === 'history') refillMenu(); }
    else { HS = m; touchInternal(); }
  }
});
