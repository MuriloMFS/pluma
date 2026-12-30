// Testes dos atalhos, com teclas de verdade: a janela de teste vem para a frente por alguns segundos.
// Este é o único teste que precisa da janela na frente (teclas de verdade): só rode com o computador livre.
// Uso: node scripts/e2e-keys.mjs <caminho do pluma.exe> [pasta para as fotos da tela]
import { spawn } from 'node:child_process'; import fs from 'node:fs'; import http from 'node:http'; import os from 'node:os'; import path from 'node:path'; import readline from 'node:readline';
const [exe, shots] = process.argv.slice(2), data = fs.mkdtempSync(path.join(os.tmpdir(), 'pluma-teclas-')), port = '9468', sleep = (ms) => new Promise((r) => setTimeout(r, ms)); let bad = 0;
const ok = (c, m, x = '') => { if (!c) bad++; console.log(c ? '✔' : '✘', m, c ? '' : x); };
const seen = {};
const server = http.createServer((q, s) => { seen[q.url] = (seen[q.url] || 0) + 1; if (q.url === '/lento.png') { setTimeout(() => s.end(), 20000); return; } s.writeHead(200, { 'content-type': 'text/html' }); s.end(`<title>Pagina ${q.url.slice(1)}</title>oi${q.url === '/lenta' ? '<img src="/lento.png">' : ''}`); }).listen(0, '127.0.0.1');
await new Promise((r) => server.on('listening', r)); const site = `http://localhost:${server.address().port}/`;
fs.writeFileSync(data + '/settings.json', JSON.stringify({ language: 'pt-BR', default_ask_after: 99999999999, import_done: true }));
const VK = { ctrl: 17, shift: 16, alt: 18, tab: 9, esc: 27, enter: 13, pgup: 33, pgdn: 34, home: 36, left: 37, right: 39, del: 46, plus: 187, minus: 189, f1: 112, f5: 116, f10: 121 };
async function open(...urls) {
  const app = spawn(exe, urls, { env: { ...process.env, PLUMA_DATA_DIR: data, PLUMA_BROWSER_ARGS: `--remote-debugging-port=${port}` }, stdio: ['ignore', 'inherit', 'inherit'] }), gone = new Promise((r) => app.on('exit', r));
  const list = async () => (await (await fetch(`http://127.0.0.1:${port}/json`)).json());
  let t; for (let i = 0; i < 80 && !t; i++) { await sleep(150); try { t = (await list()).find((x) => x.title === 'Pluma'); } catch { /* abrindo */ } }
  const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise((r) => ws.addEventListener('open', r)); let id = 0; const p = new Map();
  ws.addEventListener('message', (m) => { const x = JSON.parse(m.data); if (p.has(x.id)) { p.get(x.id)(x); p.delete(x.id); } });
  const send = (method, params = {}) => new Promise((r) => { const i = ++id; p.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
  const ev = async (e) => (await send('Runtime.evaluate', { expression: e, returnByValue: true })).result?.result?.value;
  const until = async (e, ms = 6000) => { const z = Date.now() + ms; while (Date.now() < z) { if (await ev(e)) return true; await sleep(100); } return false; };
  const ps = spawn('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', new URL('keys.ps1', import.meta.url).pathname.slice(1), '-ProcessId', app.pid], { stdio: ['pipe', 'pipe', 'inherit'] }), lines = readline.createInterface({ input: ps.stdout })[Symbol.asyncIterator]();
  const press = async (combo) => { ps.stdin.write(combo.split('+').map((k) => VK[k] || k.toUpperCase().charCodeAt(0)).join(',') + '\n'); const r = (await lines.next()).value; if (r !== 'ok') { console.log('A janela de teste perdeu a frente; teste interrompido.'); app.kill(); process.exit(2); } await sleep(250); };
  const shot = async (n) => { if (shots) fs.writeFileSync(path.join(shots, n + '.png'), Buffer.from((await send('Page.captureScreenshot')).result.data, 'base64')); };
  await until('S.workspaces.length>0&&!!SET.prefs'); await ev("S.firstRun&&document.querySelector('#welcome-ok').click();1"); await sleep(400);
  const inPage = async (end, expression) => {
    const w = new WebSocket((await list()).find((x) => x.url.endsWith(end)).webSocketDebuggerUrl); await new Promise((r) => w.addEventListener('open', r));
    const r = await new Promise((r) => { w.addEventListener('message', (m) => r(JSON.parse(m.data).result?.result?.value)); w.send(JSON.stringify({ id: 1, method: 'Runtime.evaluate', params: { expression } })); }); w.close(); return r;
  };
  const end = async () => { await ev("post('quit');1"); await gone; ps.kill(); await sleep(1000); };
  return { ev, until, press, shot, end, list, inPage };
}
const order = "S.order.map(i=>tabById(i).url.split('/').pop()).join(' ')", page = "post('focus_page');1", bar = async () => { await b.press('ctrl+l'); await b.until('document.activeElement===omni'); };
// Uma aba "de ontem" fechada à mão; depois o Pluma é fechado com três abas.
let b = await open(site + 'ontem', site + 'a', site + 'b', site + 'c'); await b.until("S.tabs.length===4&&S.tabs.every(t=>t.title.startsWith('Pagina'))");
await b.ev("post('close',{id:S.tabs.find(t=>t.url.endsWith('ontem')).id});1"); await b.until('S.tabs.length===3'); await b.end();

b = await open(); await b.press('ctrl+shift+t');
ok(await b.until(`${order}==='a b c'&&!S.loading`), 'Ctrl+Shift+T traz primeiro as abas que estavam abertas ao fechar', await b.ev(order));
await b.press('ctrl+shift+t'); ok(await b.until(`${order}.includes('ontem')`), 'de novo: a fechada antes delas', await b.ev(order)); await b.press('ctrl+w'); await b.until('S.tabs.length===3');
await b.press('ctrl+2'); await b.until("S.url.endsWith('/b')"); await b.press('ctrl+w'); await b.until(`${order}==='a c'`); await b.press('ctrl+shift+t');
ok(await b.until(`${order}==='a b c'&&S.url.endsWith('/b')`), 'aba fechada agora volta ao mesmo lugar', await b.ev(order));
await b.press('ctrl+shift+pgdn'); ok(await b.until(`${order}==='a c b'`), 'Ctrl+Shift+PgDn muda a aba de lugar', await b.ev(order)); await b.press('ctrl+shift+pgup'); await b.until(`${order}==='a b c'`);
await b.press('ctrl+9'); ok(await b.until("S.url.endsWith('/c')&&!S.loading"), 'Ctrl+9 vai para a última');

// Com o foco na barra, as teclas da página continuam valendo.
await bar(); let n = seen['/c']; await b.press('f5'); await sleep(500); ok(seen['/c'] === n + 1, 'F5 com o foco na barra'); await b.press('ctrl+f5'); await sleep(500); ok(seen['/c'] === n + 2, 'Ctrl+F5');
await bar(); await b.press('ctrl+plus'); ok(await b.until('S.zoom===110'), 'Ctrl e +', await b.ev('S.zoom')); await b.press('ctrl+0'); ok(await b.until('S.zoom===100'), 'Ctrl+0');
await b.ev(`post('navigate',{text:'${site}d'});1`); await b.until("S.url.endsWith('/d')&&!S.loading&&S.canBack"); await bar(); await b.press('alt+left'); ok(await b.until("S.url.endsWith('/c')"), 'Alt+← volta'); await b.press('alt+right'); ok(await b.until("S.url.endsWith('/d')"), 'Alt+→ avança');
await b.ev(`post('navigate',{text:'${site}lenta'});1`); await b.until("S.url.endsWith('/lenta')&&S.loading"); await sleep(400); await b.ev(page); await sleep(200); await b.press('esc'); ok(await b.until('!S.loading', 3000), 'Esc para de carregar');

await b.press('ctrl+1'); await b.until("S.url.endsWith('/a')&&!S.loading"); await bar(); await b.press('ctrl+f'); await sleep(900);
// O "procurar" é uma janela do motor: com ela na frente, nem a página nem a barra têm o teclado.
ok(!(await b.ev('document.hasFocus()')) && !(await b.inPage('/a', 'document.hasFocus()')), 'Ctrl+F com o foco na barra abre o "procurar"'); await b.press('esc');
await b.press('alt+f'); ok(await b.until("layer==='menu'&&document.querySelector('#menu').textContent.includes(T.mTools)"), 'Alt+F abre o menu'); await b.press('esc'); ok(await b.until('!layer'), 'Esc fecha o menu');
await b.press('f1'); ok(await b.until("S.url==='pluma://settings'&&settingsSection==='ajuda'"), 'F1 abre a lista de atalhos'); await sleep(500); await b.shot('teclas-lista'); await b.press('ctrl+shift+o'); ok(await b.until("settingsSection==='favoritos'"), 'Ctrl+Shift+O abre os favoritos');
await b.press('ctrl+shift+d'); ok(await b.until("BOOKMARKS.filter(x=>!x.folder).length===3&&BOOKMARKS.some(x=>x.folder&&x.title.startsWith('Abas de'))"), 'Ctrl+Shift+D salva todas as abas', await b.ev('JSON.stringify(BOOKMARKS)'));
await b.press('ctrl+1'); await b.until("S.url.endsWith('/a')"); await b.press('ctrl+u'); ok(await b.until("activeTab().title.startsWith('view-source:')"), 'Ctrl+U mostra o código-fonte', await b.ev('activeTab().title')); await b.press('ctrl+w');
await b.press('alt+home'); ok(await b.until('isNewTabPage()'), 'Alt+Home abre a página inicial');
await bar(); await b.ev("omni.value='exemplo-que-nao-existe';1"); await b.press('ctrl+enter'); ok(await b.until("S.url.includes('www.exemplo-que-nao-existe.com')"), 'Ctrl+Enter completa o endereço', await b.ev('S.url'));
await b.press('ctrl+shift+w'); await sleep(1500); ok(!(await b.list().catch(() => null)), 'Ctrl+Shift+W fecha a janela');
console.log(bad ? `${bad} falha(s)` : 'Atalhos: tudo certo'); server.close(); process.exit(bad ? 1 : 0);
