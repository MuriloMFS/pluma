// Testes ponta a ponta do protótipo via CDP.
//
// O Pluma precisa estar aberto, sem abas, com:
//   PLUMA_BROWSER_ARGS=--remote-debugging-port=9222  PLUMA_POLICY_SPEED=60
// Uso: node scripts/e2e.mjs
const port = process.env.PLUMA_CDP_PORT || '9222';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let failures = 0;
const check = (cond, msg) => { console.log(`${cond ? '✔' : '✘'} ${msg}`); if (!cond) failures++; };

async function connect(pred, timeoutMs = 15000) {
  const end = Date.now() + timeoutMs;
  for (;;) {
    const targets = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
    const t = targets.find((x) => x.type === 'page' && pred(x));
    if (t) {
      const ws = new WebSocket(t.webSocketDebuggerUrl);
      await new Promise((r, j) => { ws.addEventListener('open', r); ws.addEventListener('error', j); });
      let id = 0;
      const pending = new Map();
      ws.addEventListener('message', (m) => {
        const msg = JSON.parse(m.data);
        if (msg.id && pending.has(msg.id)) { pending.get(msg.id)(msg); pending.delete(msg.id); }
      });
      const send = (method, params = {}) => new Promise((r) => { const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
      const evaluate = async (expression) => {
        const r = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true, userGesture: true });
        if (r.result?.exceptionDetails) throw new Error(JSON.stringify(r.result.exceptionDetails));
        return r.result?.result?.value;
      };
      return { send, evaluate, close: () => ws.close() };
    }
    if (Date.now() > end) throw new Error('alvo não encontrado');
    await sleep(300);
  }
}

async function waitFor(fn, what, timeoutMs = 20000) {
  const end = Date.now() + timeoutMs;
  for (;;) {
    const v = await fn();
    if (v) return v;
    if (Date.now() > end) { check(false, `tempo esgotado esperando: ${what}`); return null; }
    await sleep(250);
  }
}

const ui = await connect((t) => t.title === 'Pluma' && t.url.startsWith('data:text/html'));
const state = () => ui.evaluate('JSON.parse(JSON.stringify(S))');
const tabByUrl = async (frag) => (await state()).tabs.find((t) => t.url.includes(frag));
let lastToast = '';
// Primeiro uso: fecha as boas-vindas.
await waitFor(() => ui.evaluate('typeof S !== "undefined" && S.workspaces.length > 0'), 'interface pronta');
await ui.evaluate("S.firstRun && document.querySelector('#welcome-ok').click(); 1");
const toastText = () => ui.evaluate("document.querySelector('#infobar-text').textContent");

// ---- 1. Abre uma página com formulário e uma página comum -----------------
const FORM = 'https://example.com/?form';
await ui.evaluate(`post('navigate',{text:'${FORM}',new_tab:true}); 1`);
const formTab = await waitFor(() => tabByUrl('?form'), 'aba do formulário');
const page = await connect((t) => t.url.includes('?form'));
await waitFor(() => page.evaluate('location.href.includes("?form") && document.readyState === "complete"'), 'formulário carregado');
await page.evaluate(`(() => { const i = document.createElement('input'); i.id = 'campo'; document.body.prepend(i); i.focus(); return 1; })()`);
// Texto "digitado" de verdade (evento confiável, isTrusted = true).
await page.evaluate(`document.getElementById('campo').focus(); 1`);
await page.send('Input.insertText', { text: 'rascunho importante' });
await waitFor(async () => (await tabByUrl('?form'))?.unsaved, 'aba marcada com dados não enviados');
check((await tabByUrl('?form')).unsaved, 'digitar num campo marca a aba como "dados não enviados"');

await ui.evaluate(`post('navigate',{text:'https://example.org/',new_tab:true}); 1`);
await waitFor(async () => (await state()).activeTab !== formTab.id, 'nova aba ativa');
await sleep(1500);

// ---- 2. "Dormir agora" recusa a aba com rascunho ----------------------------
await ui.evaluate(`post('sleep',{id:${formTab.id}}); 1`);
lastToast = (await waitFor(async () => (await toastText()) || null, 'aviso de aba protegida', 5000)) || '';
check(/não foi colocada para dormir|dados digitados|typed data/.test(lastToast), `aviso ao tentar dormir aba com rascunho: "${lastToast}"`);
check((await tabByUrl('?form')).state !== 'discarded', 'aba com rascunho continua viva após "dormir agora"');

// ---- 3. Política automática (tempos 60x mais rápidos) ----------------------
await ui.evaluate(`post('navigate',{text:'https://example.net/',new_tab:true}); 1`);
await waitFor(async () => (await tabByUrl('example.net'))?.state === 'active', 'example.net ativa');
const org = await tabByUrl('example.org');
const sawFrozenOrDiscarded = await waitFor(async () => {
  const t = await tabByUrl('example.org');
  return t && (t.state === 'frozen' || t.state === 'discarded') ? t.state : null;
}, 'example.org congelar/dormir sozinha', 90000);
check(!!sawFrozenOrDiscarded, `aba inativa sem proteção mudou de estado sozinha (${sawFrozenOrDiscarded})`);
const discarded = await waitFor(async () => (await tabByUrl('example.org'))?.state === 'discarded', 'example.org dormir', 120000);
check(!!discarded, 'aba inativa sem proteção acabou dormindo (descartada)');
const form = await tabByUrl('?form');
check(form.state !== 'discarded', `aba com rascunho nunca dorme (estado: ${form.state})`);

// ---- 4. Voltar para uma aba dormindo recarrega ------------------------------
await ui.evaluate(`post('activate',{id:${org.id}}); 1`);
const back = await waitFor(async () => { const t = await tabByUrl('example.org'); return t.state === 'active' && !t.loading; }, 'aba acordar e carregar');
check(!!back, 'aba dormindo volta ao ser ativada');

// ---- 5. Travamento da página (renderer) e recuperação -----------------------
const orgPage = await connect((t) => t.url.includes('example.org'));
orgPage.send('Page.crash'); // não responde: o processo morre
const crashed = await waitFor(async () => (await tabByUrl('example.org'))?.crashed, 'aba marcada como travada');
check(!!crashed, 'travamento do renderer é detectado e exibido');
await ui.evaluate(`post('reload'); 1`);
const recovered = await waitFor(async () => { const t = await tabByUrl('example.org'); return !t.crashed && !t.loading; }, 'aba recarregar após travar');
check(!!recovered, 'recarregar recupera a aba travada');

// ---- 6. Tela dividida ----------------------------------------------------------
const net = await tabByUrl('example.net');
await ui.evaluate(`post('activate',{id:${org.id}}); 1`);
await waitFor(async () => (await state()).activeTab === org.id, 'example.org ativa');
await ui.evaluate(`post('split',{id:${net.id}}); 1`);
const split = await waitFor(async () => { const s = await state(); return Array.isArray(s.split) && s.split.includes(net.id) && s.split.includes(org.id) ? s : null; }, 'tela dividida');
check(!!split, 'tela dividida junta as duas abas');
const bothActive = await waitFor(async () => (await tabByUrl('example.net'))?.state !== 'discarded' && (await tabByUrl('example.org'))?.state === 'active', 'os dois painéis vivos');
check(!!bothActive, 'os dois painéis ficam vivos (a política não dorme o painel visível)');
await ui.evaluate(`post('unsplit'); 1`);
check(await waitFor(async () => (await state()).split == null, 'sair da tela dividida'), 'sair da tela dividida');

// ---- 7. Pré-visualização de link ----------------------------------------------
const orgPage2 = await connect((t) => t.url.includes('example.org'));
await orgPage2.evaluate(`chrome.webview.postMessage({pluma:'peek', url:'https://example.com/?peek'}); 1`);
check(await waitFor(() => ui.evaluate("layer === 'peek'"), 'pré-visualização aberta'), 'Shift+clique/menu abre a pré-visualização');
const peekPage = await waitFor(async () => {
  const targets = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
  return targets.find((t) => t.url.includes('?peek'));
}, 'página da pré-visualização carregada');
check(!!peekPage, 'a página pré-visualizada carrega');
await ui.evaluate(`document.querySelector('#peek-close').click(); 1`);
check(await waitFor(async () => {
  const targets = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
  return !targets.some((t) => t.url.includes('?peek'));
}, 'pré-visualização liberada'), 'fechar a pré-visualização libera a webview');

// ---- 8. Espaço privado não vai para o disco ------------------------------------
await ui.evaluate(`post('workspace_create',{name:'Privado',icon:'eye-off',private:true}); 1`);
await waitFor(async () => (await state()).workspaces.some((w) => w.private), 'espaço privado criado');
await ui.evaluate(`post('navigate',{text:'https://example.com/?secreto',new_tab:false}); 1`);
await waitFor(async () => (await tabByUrl('?secreto'))?.state === 'active', 'aba privada aberta');
check((await state()).workspaces.find((w) => w.private).isolated, 'espaço privado é isolado');

// ---- 9. Favoritos, buscadores, Configurações e extensões ------------------------
await ui.evaluate(`post('workspace_switch',{id:S.workspaces[0].id}); 1`);
await ui.evaluate(`post('activate',{id:${org.id}}); 1`);
await waitFor(async () => (await state()).activeTab === org.id, 'example.org ativa de novo');
await ui.evaluate(`post('bookmark_star',{url:'https://example.org/',title:'Example'}); 1`);
check(await waitFor(async () => (await state()).bookmarked, 'página favoritada'), 'estrela/Ctrl+D favorita a página');
check(await waitFor(() => ui.evaluate("BOOKMARKS.some(b => b.url === 'https://example.org/')"), 'favorito na lista'), 'favorito aparece na lista (barra e Configurações)');
await ui.evaluate(`post('navigate',{text:'@w Brasília',new_tab:true}); 1`);
check(await waitFor(async () => (await state()).tabs.some((t) => t.url.includes('wikipedia.org')), 'busca pelo atalho @w'), 'atalho @w pesquisa na Wikipédia');
await ui.evaluate(`post('navigate',{text:'rust',new_tab:true,engine:'bing'}); 1`);
check(await waitFor(async () => (await state()).tabs.some((t) => t.url.includes('bing.com/search')), 'busca com buscador escolhido'), 'buscador escolhido só para esta pesquisa (Bing)');
await ui.evaluate(`post('open_settings',{section:'extensoes'}); 1`);
check(await waitFor(async () => (await state()).url === 'pluma://settings' && await ui.evaluate("document.querySelector('#internal').classList.contains('show')"), 'Configurações abertas'), 'Configurações abrem como aba interna');
const extDir = new URL('./test-extension/', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1').replace(/\//g, '\\');
await ui.evaluate(`post('ext_add_folder',{folder:${JSON.stringify(decodeURIComponent(extDir))}}); 1`);
check(await waitFor(() => ui.evaluate("EXTS && EXTS.some(e => e.name === 'Teste do Pluma' && e.enabled)"), 'extensão carregada', 15000), 'extensão descompactada é carregada e listada');
await ui.evaluate(`post('navigate',{text:'https://example.net/?ext',new_tab:true}); 1`);
const extPage = await connect((t) => t.url.includes('?ext'));
check(await waitFor(() => extPage.evaluate("!!document.documentElement && document.documentElement.dataset.plumaExt === 'ok'"), 'content script'), 'content script da extensão roda nas páginas');

// ---- 10. Memória --------------------------------------------------------------
await ui.evaluate(`post('memory'); 1`);
await sleep(500);
const mem = await ui.evaluate('MEM');
check(mem && mem.browserMB > 0 && mem.processes > 0, `memória medida: ${mem?.browserMB} MB em ${mem?.processes} processos, liberados ${mem?.freedMB} MB`);

console.log(failures ? `\n${failures} falha(s)` : '\nTodos os testes passaram');
process.exit(failures ? 1 : 0);
