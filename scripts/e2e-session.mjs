// Testes de abertura: tela de pesquisa depois de fechar normalmente, pergunta depois de uma queda.
// Uso: node scripts/e2e-session.mjs <caminho do pluma.exe> [pasta para as fotos da tela]
import { spawn } from 'node:child_process'; import fs from 'node:fs'; import http from 'node:http'; import os from 'node:os'; import path from 'node:path';
const [exe, shots] = process.argv.slice(2), data = fs.mkdtempSync(path.join(os.tmpdir(), 'pluma-sessao-')), port = '9467', sleep = (ms) => new Promise((r) => setTimeout(r, ms)); let bad = 0;
const ok = (c, m, x = '') => { if (!c) bad++; console.log(c ? '✔' : '✘', m, c ? '' : x); };
const server = http.createServer((q, s) => { s.writeHead(200, { 'content-type': 'text/html' }); s.end(`<title>Pagina ${q.url.slice(1)}</title>oi`); }).listen(0, '127.0.0.1'); await new Promise((r) => server.on('listening', r)); const site = `http://localhost:${server.address().port}/`;
// "startup" é o que a 0.4.0 deixou gravado: não pode mais fazer as abas voltarem.
fs.writeFileSync(data + '/settings.json', JSON.stringify({ language: 'pt-BR', default_ask_after: 99999999999, import_done: true, prefs: { startup: 'restore' } }));
async function open(...urls) {
  const app = spawn(exe, urls, { env: { ...process.env, PLUMA_OFFSCREEN: "1", PLUMA_DATA_DIR: data, PLUMA_BROWSER_ARGS: `--remote-debugging-port=${port}` }, stdio: ['ignore', 'inherit', 'inherit'] }), gone = new Promise((r) => app.on('exit', r));
  let t; for (let i = 0; i < 80 && !t; i++) { await sleep(150); try { t = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((x) => x.title === 'Pluma'); } catch { /* abrindo */ } }
  const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise((r) => ws.addEventListener('open', r)); let id = 0; const p = new Map();
  ws.addEventListener('message', (m) => { const x = JSON.parse(m.data); if (p.has(x.id)) { p.get(x.id)(x); p.delete(x.id); } });
  const send = (method, params = {}) => new Promise((r) => { const i = ++id; p.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
  const ev = async (e) => (await send('Runtime.evaluate', { expression: e, returnByValue: true })).result?.result?.value;
  const until = async (e, ms = 6000) => { const z = Date.now() + ms; while (Date.now() < z) { if (await ev(e)) return true; await sleep(100); } return false; };
  const shot = async (n) => { if (shots) fs.writeFileSync(path.join(shots, n + '.png'), Buffer.from((await send('Page.captureScreenshot')).result.data, 'base64')); };
  await until('S.workspaces.length>0&&!!SET.prefs'); await sleep(500);
  const end = async (how) => { if (how === 'queda') app.kill(); else await ev("post('quit');1"); await gone; await sleep(1200); };
  return { ev, until, shot, end };
}
const urls = "JSON.stringify(S.tabs.map(t=>t.url.split('/').pop()))", blank = "S.tabs.length===1&&!S.tabs[0].url&&isNewTabPage()";
let b = await open(site + 'a', site + 'b', site + 'c'); await b.ev("S.firstRun&&document.querySelector('#welcome-ok').click();1"); await b.until("S.tabs.length===3&&S.tabs.every(t=>t.title.startsWith('Pagina'))"); await b.end();
b = await open(); ok(await b.ev(blank) && await b.ev('!layer'), 'fechou normalmente: abre na tela de pesquisa, sem perguntar', await b.ev(urls)); await b.shot('s1');
ok(await b.ev('S.hasPrevious&&historyMenu().some(i=>i.label===T.mPrevious&&!i.off)'), 'Histórico oferece a sessão anterior'); await b.ev("post('restore_session',{yes:true});1"); ok(await b.until("S.tabs.length===3&&S.url.endsWith('/a')"), 'restaurar pelo menu', await b.ev(urls));
await sleep(5500); await b.end('queda');
b = await open(); ok(await b.until("layer==='restore'&&document.querySelectorAll('.rs').length===3") && await b.ev(blank), 'caiu: pergunta, com a tela de pesquisa atrás'); await sleep(400); await b.shot('s2'); await b.end('queda');
b = await open(); ok(await b.until("layer==='restore'&&document.querySelectorAll('.rs').length===3"), 'caiu de novo sem resposta: pergunta outra vez'); await b.ev("document.querySelector('#restore-panel .primary').click();1"); ok(await b.until("S.tabs.length===3&&S.url.endsWith('/a')&&!layer&&!S.loading"), 'restaura as abas', await b.ev(urls));
await sleep(5500); await b.end('queda');
b = await open(); await b.until("layer==='restore'"); await b.ev('closeLayer();1'); await sleep(5500); ok(await b.ev(blank), 'não restaurar: fica na tela de pesquisa'); await b.end('queda');
b = await open(); ok(await b.ev('!layer') && await b.ev(blank), 'depois de recusar, não pergunta de novo'); await b.end();
console.log(bad ? `${bad} falha(s)` : 'Abertura e restauração: tudo certo'); server.close(); process.exit(bad ? 1 : 0);
