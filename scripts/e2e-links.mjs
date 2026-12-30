// Testes de abrir link em aba nova (fora da tela, servidor local, sem internet).
// Uso: node scripts/e2e-links.mjs <caminho do pluma.exe>
// Clique do meio e Ctrl+clique em link: a aba nova abre atrás; clique normal com target=_blank abre na frente.
import { spawn } from 'node:child_process'; import http from 'node:http'; import fs from 'node:fs';
const exe = process.argv[2] || 'target/release/pluma.exe', data = process.argv[3] || (process.env.TEMP + '/pluma-e2e-links'), port = process.argv[4] || '9452'; const web = 8131; const sleep = (ms) => new Promise(r => setTimeout(r, ms));
http.createServer((q, r) => { r.writeHead(200, { 'content-type': 'text/html' }); r.end(q.url === '/' ? `<title>Inicio</title><a id=a href="/um">um</a><br><br><a id=b href="/dois">dois</a><br><br><a id=c href="/tres" target=_blank>tres</a><br><br><a id=d href="/quatro" onauxclick="event.preventDefault()">quatro</a>` : `<title>${q.url.slice(1)}</title>ok`) }).listen(web);
fs.rmSync(data, { recursive: true, force: true }); fs.mkdirSync(data, { recursive: true });
const app = spawn(exe, [], { windowsHide: true, env: { ...process.env, PLUMA_OFFSCREEN: '1', PLUMA_DATA_DIR: data, PLUMA_BROWSER_ARGS: `--remote-debugging-port=${port}` }, stdio: 'ignore' });
const targets = async () => { try { return await (await fetch(`http://127.0.0.1:${port}/json`)).json() } catch { return [] } };
async function conn(pred, ms = 25000) { const end = Date.now() + ms; for (;;) { const t = (await targets()).find(x => x.type === 'page' && pred(x)); if (t) { const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise(r => ws.addEventListener('open', r)); let id = 0; const p = new Map(); ws.addEventListener('message', m => { const x = JSON.parse(m.data); if (p.has(x.id)) { p.get(x.id)(x); p.delete(x.id) } }); const send = (method, params = {}) => Promise.race([new Promise(r => { const i = ++id; p.set(i, r); ws.send(JSON.stringify({ id: i, method, params })) }), sleep(8000)]); return { send, ev: async e => (await send('Runtime.evaluate', { expression: e, awaitPromise: true, returnByValue: true }))?.result?.result?.value, close: () => ws.close() } } if (Date.now() > end) return null; await sleep(200) } }
let fails = 0; const check = (c, m, x = '') => { console.log(`${c ? '✔' : '✘'} ${m}${c ? '' : '  → ' + x}`); if (!c) fails++ };
try {
  const ui = await conn(t => t.title === 'Pluma' && t.url.startsWith('data:'));
  for (let i = 0; i < 80 && !(await ui.ev('S.workspaces.length>0')); i++) await sleep(200);
  await ui.ev("S.firstRun&&document.querySelector('#welcome-ok').click();1");
  await ui.ev(`post('navigate',{text:'http://127.0.0.1:${web}/'});1`);
  const p = await conn(t => t.url === `http://127.0.0.1:${web}/`); await sleep(800);
  const state = () => ui.ev("JSON.stringify({n:S.tabs.length,active:(S.tabs.find(t=>t.id===S.activeTab)||{}).url||'',urls:S.tabs.map(t=>t.url)})").then(JSON.parse);
  const click = async (sel, button, modifiers = 0) => { const c = await p.ev(`(()=>{const r=document.querySelector('${sel}').getBoundingClientRect();return [r.left+5,r.top+5]})()`); for (const type of ['mouseMoved', 'mousePressed', 'mouseReleased']) await p.send('Input.dispatchMouseEvent', { type, x: c[0], y: c[1], button: type === 'mouseMoved' ? 'none' : button, buttons: type === 'mousePressed' ? (button === 'middle' ? 4 : 1) : 0, clickCount: 1, modifiers }); };
  const wait = async (n) => { for (let i = 0; i < 40; i++) { const s = await state(); if (s.n >= n) return s; await sleep(150) } return state(); };
  const n0 = (await state()).n;
  await click('#a', 'middle'); let s = await wait(n0 + 1); await sleep(400); s = await state();
  check(s.n === n0 + 1 && s.urls.some(u => u.endsWith('/um')), 'botão do meio abre o link numa aba nova', JSON.stringify(s));
  check(s.active.endsWith(`:${web}/`), 'e continua na aba de origem', s.active);
  await click('#b', 'left', 2); s = await wait(n0 + 2); await sleep(400); s = await state();
  check(s.n === n0 + 2 && s.urls.some(u => u.endsWith('/dois')) && s.active.endsWith(`:${web}/`), 'Ctrl+clique abre atrás também', JSON.stringify(s));
  await click('#d', 'middle'); await sleep(1200); s = await state();
  check(s.n === n0 + 2, 'site que trata o botão do meio sozinho: o Pluma não abre nada', JSON.stringify(s));
  await click('#c', 'left'); s = await wait(n0 + 3); await sleep(600); s = await state();
  check(s.active.endsWith('/tres'), 'clique normal em link com target=_blank continua abrindo na frente', s.active);
} finally { app.kill(); await sleep(600); console.log(fails ? `${fails} falha(s)` : 'tudo certo'); process.exit(fails ? 1 : 0) }
