// Testes dos downloads: painel, aba fechada no meio, vários arquivos, menu do clique direito e fechar a janela.
// Abre o próprio Pluma numa pasta de dados descartável e um site de mentira em localhost.
// Uso: node scripts/e2e-downloads.mjs <caminho do pluma.exe> [pasta para as fotos da tela]
import { spawn } from 'node:child_process'; import fs from 'node:fs'; import http from 'node:http'; import os from 'node:os'; import path from 'node:path';
const [exe, shots] = process.argv.slice(2), data = fs.mkdtempSync(path.join(os.tmpdir(), 'pluma-dl-')), dl = path.join(data, 'baixados'), port = '9472';
fs.mkdirSync(dl); const sleep = (ms) => new Promise((r) => setTimeout(r, ms)); let bad = 0;
const ok = (c, m, x = '') => { if (!c) bad++; console.log(c ? '✔' : '✘', m, c ? '' : x); };
// /lento.zip: 4 MB em 10 s. /a.txt e /b.txt: pequenos.
const server = http.createServer((q, s) => {
  if (q.url.startsWith('/lento')) { s.writeHead(200, { 'content-type': 'application/zip', 'content-disposition': `attachment; filename="${q.url.slice(1)}"`, 'content-length': 4000000 }); let n = 0; const t = setInterval(() => { if (n >= 40 || s.destroyed) { clearInterval(t); s.end(); return; } s.write(Buffer.alloc(100000, 1)); n++; }, 250); return; }
  if (q.url.endsWith('.txt')) { s.writeHead(200, { 'content-type': 'application/octet-stream', 'content-disposition': `attachment; filename="${q.url.slice(1)}"` }); s.end(Buffer.alloc(5000, 1)); return; }
  s.writeHead(200, { 'content-type': 'text/html; charset=utf-8' }); s.end('<title>Arquivos</title><a id=l href="/lento.zip">lento</a> <a id=l2 href="/lento2.zip">lento2</a> <a id=a href="/a.txt">a</a> <a id=b href="/b.txt">b</a>');
}).listen(0, '127.0.0.1'); await new Promise((r) => server.on('listening', r)); const site = `http://localhost:${server.address().port}`;
fs.writeFileSync(data + '/settings.json', JSON.stringify({ language: 'pt-BR', default_ask_after: 99999999999, import_done: true, prefs: { download_dir: dl } }));
const app = spawn(exe, [site + '/'], { env: { ...process.env, PLUMA_OFFSCREEN: '1', PLUMA_DATA_DIR: data, PLUMA_BROWSER_ARGS: `--remote-debugging-port=${port}` }, windowsHide: true, stdio: ['ignore', 'inherit', 'inherit'] }), gone = new Promise((r) => app.on('exit', r));
async function attach(find) {
  let t; for (let i = 0; i < 80 && !t; i++) { await sleep(150); try { t = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).filter((x) => x.type === 'page').find(find); } catch { /* abrindo */ } }
  const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise((r) => ws.addEventListener('open', r)); let id = 0; const p = new Map();
  ws.addEventListener('message', (m) => { const x = JSON.parse(m.data); if (p.has(x.id)) { p.get(x.id)(x); p.delete(x.id); } });
  const send = (method, params = {}) => new Promise((r) => { const i = ++id; p.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
  const ev = async (e) => { const r = await send('Runtime.evaluate', { expression: e, awaitPromise: true, returnByValue: true, userGesture: true }); if (r.result?.exceptionDetails) console.log('ERRO JS', r.result.exceptionDetails.exception?.description?.slice(0, 200)); return r.result?.result?.value; };
  const until = async (e, ms = 8000) => { const z = Date.now() + ms; while (Date.now() < z) { if (await ev(e)) return true; await sleep(100); } return false; };
  const shot = async (n) => { if (shots) fs.writeFileSync(path.join(shots, n + '.png'), Buffer.from((await send('Page.captureScreenshot')).result.data, 'base64')); };
  return { ev, until, shot };
}
const ui = await attach((x) => x.title === 'Pluma'); await ui.until('S.workspaces.length>0&&!!SET.prefs'); await ui.ev("S.firstRun&&document.querySelector('#welcome-ok').click();1");
let pg = await attach((x) => x.url.startsWith(site)); await pg.until('!!document.querySelector("#l")');
const rightClick = "[...document.querySelectorAll('#dl-panel .dl')].find(x=>x.textContent.includes('a.txt')).dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,clientX:900,clientY:150}));1";
const dlState = "JSON.stringify(DL.map(d=>d.name+'='+d.state))", st = (n) => `DL.find(d=>d.name==='${n}')?.state`;

// 1. Começou: o painel abre sozinho e some depois de alguns segundos.
await pg.ev('document.querySelector("#l").click()');
ok(await ui.until("layer==='downloads'&&DL.some(d=>d.state==='active')"), 'o painel abre sozinho quando o download começa', await ui.ev('layer'));
await sleep(600); await ui.shot('dl-1-painel');
ok(await ui.until('!layer', 7000), 'e fecha sozinho se ninguém mexer');

// 2. Fechar a aba no meio do download não o mata.
await ui.ev("post('new_tab');1"); await ui.until('S.tabs.length===2');
await ui.ev(`post('close',{id:S.tabs.find(t=>t.url.startsWith('${site}')).id});1`); await ui.until('S.tabs.length===1');
ok(await ui.until(`${st('lento.zip')}==='done'`, 15000), 'fechar a aba não interrompe o download', await ui.ev(dlState));
ok(fs.statSync(path.join(dl, 'lento.zip')).size === 4000000, 'arquivo completo');
ok(await ui.until("document.querySelector('#btn-downloads').classList.contains('done')"), 'terminou com o painel fechado: o botão ganha um ponto');

// 3. Vários arquivos seguidos: o Pluma pergunta.
await ui.ev(`post('navigate',{text:'${site}/'});1`); pg = await attach((x) => x.url.startsWith(site)); await pg.until('!!document.querySelector("#a")');
await pg.ev('document.querySelector("#a").click()'); await ui.until(`${st('a.txt')}==='done'`); await ui.ev('closeLayer();1');
await pg.ev('document.querySelector("#b").click()');
ok(await ui.until("layer==='ask'&&document.querySelector('#ask-panel').textContent.includes('localhost')"), 'segundo arquivo seguido: pergunta "Baixar vários arquivos?"', await ui.ev("document.querySelector('#ask-panel').textContent"));
await ui.shot('dl-2-varios');
await ui.ev("[...document.querySelectorAll('#ask-panel button')].find(b=>b.textContent==='Permitir').click();1");
ok(await ui.until(`${st('b.txt')}==='done'`), 'com "Permitir", o segundo arquivo vem', await ui.ev(dlState));

// 4. Clique direito: copiar o link e ir para a página.
await ui.ev('closeLayer();openDownloadPanel(false);1'); await ui.until("layer==='downloads'");
await ui.ev(rightClick);
ok(await ui.until("layer==='menu'&&!document.querySelector('#dl-panel').hidden&&document.querySelector('#menu').textContent.includes('Copiar link do download')"), 'clique direito abre o menu sobre o painel', await ui.ev("[layer,document.querySelector('#dl-panel').hidden,document.querySelector('#menu').textContent].join(' | ')"));
await sleep(300); await ui.shot('dl-3-menu');
// "Copiar link" não é clicado: escreveria na área de transferência de quem está usando o computador.
await ui.ev("document.querySelector('#menu').dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));1");
ok(await ui.until("layer==='downloads'"), 'Esc no menu volta ao painel');
await ui.ev(rightClick);
await ui.ev("[...document.querySelectorAll('#menu button')].find(b=>b.textContent.includes('Ir para a página')).click();1");
ok(await ui.until(`S.tabs.length===2&&S.url==='${site}/'`), '"Ir para a página do download" abre a página de onde veio', await ui.ev('S.url'));

// 5. A página de downloads agrupa por dia.
await ui.ev("closeLayer();post('open_internal',{page:'downloads'});1");
ok(await ui.until("document.querySelector('.lib h2')?.textContent==='Hoje'&&document.querySelectorAll('.dl-list .dl').length===3"), 'página de downloads agrupada por dia');
await sleep(400); await ui.shot('dl-4-pagina');

// 6. Fechar com download em andamento pergunta; "Continuar baixando" mantém a janela.
await ui.ev(`post('navigate',{text:'${site}/'});1`); pg = await attach((x) => x.url.startsWith(site)); await pg.until('!!document.querySelector("#l2")');
await pg.ev('document.querySelector("#l2").click()'); await ui.until(`${st('lento2.zip')}==='active'`); await ui.ev('closeLayer();1');
await ui.ev("post('quit');1");
ok(await ui.until("layer==='ask'&&document.querySelector('#ask-panel').textContent.includes('Um download ainda não terminou')"), 'fechar com download em andamento pergunta antes');
await sleep(300); await ui.shot('dl-5-fechar');
await ui.ev("[...document.querySelectorAll('#ask-panel button')].find(b=>b.textContent==='Continuar baixando').click();1"); await sleep(500);
ok((await ui.ev('!layer')) && (await ui.ev(st('lento2.zip'))) === 'active', '"Continuar baixando" mantém a janela e o download');
await ui.ev("post('quit');1"); await ui.until("layer==='ask'");
await ui.ev("[...document.querySelectorAll('#ask-panel button')].find(b=>b.textContent.startsWith('Fechar e cancelar')).click();1");
ok(await Promise.race([gone.then(() => true), sleep(6000).then(() => false)]), '"Fechar e cancelar" fecha');
console.log(bad ? `${bad} falha(s)` : 'Downloads: tudo certo'); server.close(); process.exit(bad ? 1 : 0);
