// Menus por cima da página viva e silenciar aba (fora da tela, servidor local, sem som).
// Uso: node scripts/e2e-float.mjs <caminho do pluma.exe>
// Com um menu aberto, a página continua desenhando (o vídeo não para), o menu aparece por cima
// e o resto da página continua à vista. Também: silenciar/ativar o som pela aba e pelo menu.
import { spawn, execFileSync } from 'node:child_process'; import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path';
const exe = process.argv[2] || 'target/release/pluma.exe', data = process.argv[3] || (process.env.TEMP + '/pluma-e2e-float'), port = process.argv[4] || '9453'; const web = 8132; const sleep = (ms) => new Promise(r => setTimeout(r, ms));
const page = `<title>Vermelha</title><style>html,body{margin:0;height:100%;background:#ff0000}</style><script>window.n=0;(function f(){n++;requestAnimationFrame(f)})()</script>`;
const srv = http.createServer((q, r) => { r.writeHead(200, { 'content-type': 'text/html' }); r.end(page) }).listen(web);
fs.rmSync(data, { recursive: true, force: true }); fs.mkdirSync(data, { recursive: true });
const app = spawn(exe, [], { windowsHide: true, env: { ...process.env, PLUMA_OFFSCREEN: '1', PLUMA_DATA_DIR: data, PLUMA_BROWSER_ARGS: `--remote-debugging-port=${port}` }, stdio: 'ignore' });
const targets = async () => { try { return await (await fetch(`http://127.0.0.1:${port}/json`)).json() } catch { return [] } };
async function conn(pred, ms = 25000) { const end = Date.now() + ms; for (;;) { const t = (await targets()).find(x => x.type === 'page' && pred(x)); if (t) { const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise(r => ws.addEventListener('open', r)); let id = 0; const p = new Map(); ws.addEventListener('message', m => { const x = JSON.parse(m.data); if (p.has(x.id)) { p.get(x.id)(x); p.delete(x.id) } }); const send = (method, params = {}) => Promise.race([new Promise(r => { const i = ++id; p.set(i, r); ws.send(JSON.stringify({ id: i, method, params })) }), sleep(8000)]); return { send, ev: async e => (await send('Runtime.evaluate', { expression: e, awaitPromise: true, returnByValue: true }))?.result?.result?.value, close: () => ws.close() } } if (Date.now() > end) return null; await sleep(200) } }
let fails = 0; const check = (c, m, x = '') => { console.log(`${c ? '✔' : '✘'} ${m}${c ? '' : '  → ' + x}`); if (!c) fails++ };
const pixels = (pts) => execFileSync('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', path.join(path.dirname(new URL(import.meta.url).pathname.slice(1)), 'pixels.ps1'), String(app.pid), pts.map(p => p.map(Math.round).join(',')).join(';')], { windowsHide: true }).toString().trim().split(';');
const red = (c) => c === 'ff0000';
try {
  const ui = await conn(t => t.title === 'Pluma' && t.url.startsWith('data:'));
  for (let i = 0; i < 80 && !(await ui.ev('S.workspaces.length>0')); i++) await sleep(200);
  await ui.ev("S.firstRun&&document.querySelector('#welcome-ok').click();1");
  await ui.ev(`post('navigate',{text:'http://127.0.0.1:${web}/'});1`);
  const p = await conn(t => t.url === `http://127.0.0.1:${web}/`); await sleep(1500);
  const dpr = await ui.ev('devicePixelRatio');
  // Menu da aba aberto: a página precisa continuar desenhando.
  await ui.ev("tabMenu(tabById(S.activeTab), 60, 40);1"); await sleep(700);
  const n1 = await p.ev('n'); await sleep(1000); const n2 = await p.ev('n');
  check(n2 - n1 > 20, 'com o menu da aba aberto, a página continua rodando', `${n2 - n1} quadros em 1 s`);
  check(await p.ev('document.visibilityState') === 'visible', 'a página continua visível para o site');
  const m = await ui.ev("(()=>{const r=document.querySelector('#menu').getBoundingClientRect();return [r.left,r.top,r.right,r.bottom,innerWidth,innerHeight]})()");
  const px = pixels([[(m[0] + 30) * dpr, (m[1] + m[3]) / 2 * dpr], [(m[2] + 80) * dpr, (m[1] + m[3]) / 2 * dpr], [(m[4] - 40) * dpr, (m[5] - 40) * dpr]]);
  check(!red(px[0]), 'o menu aparece por cima da página', px[0]);
  check(red(px[1]) && red(px[2]), 'ao lado do menu, a página continua à vista', px.join(' '));
  // Menu principal (⋮) também.
  await ui.ev("closeLayer();1"); await sleep(300);
  await ui.ev("document.querySelector('#btn-menu').click();1"); await sleep(700);
  const k1 = await p.ev('n'); await sleep(800); const k2 = await p.ev('n');
  check(k2 - k1 > 15, 'com o menu principal aberto, a página continua rodando', `${k2 - k1} quadros`);
  const mm = await ui.ev("(()=>{const e=document.querySelector('#menu');if(e.hidden)return null;const r=e.getBoundingClientRect();return [r.left,r.top,r.right,r.bottom]})()");
  check(mm && !red(pixels([[(mm[0] + mm[2]) / 2 * dpr, (mm[1] + mm[3]) / 2 * dpr]])[0]), 'o menu principal aparece por cima', JSON.stringify(mm));
  await ui.ev("closeLayer();1"); await sleep(500);
  const after = pixels([[200 * dpr, (m[5] - 40) * dpr]]);
  check(red(after[0]), 'menu fechado: a página volta inteira', after[0]);
  // Digitando na barra de endereço (sugestões abertas): a página também não para.
  await ui.ev("(()=>{const o=document.querySelector('#omnibox');o.focus();o.value='vermel';o.dispatchEvent(new Event('input',{bubbles:true}));return 1})()"); await sleep(900);
  const o1 = await p.ev('n'); await sleep(800); const o2 = await p.ev('n');
  check(await ui.ev('layer') === 'omni' && o2 - o1 > 15, 'digitando na barra de endereço, a página continua rodando', `${await ui.ev('layer')} ${o2 - o1} quadros`);
  await ui.ev("closeLayer();document.querySelector('#omnibox').blur();1"); await sleep(400);
  // Painéis grandes (Ctrl+K) continuam cobrindo a página como antes.
  await ui.ev("onHostOverlay('memory');1"); await sleep(1200);
  check(await ui.ev('layer') === 'memory' && await ui.ev('hostOverlay') === true, 'painel grande continua abrindo por cima de tudo');
  await ui.ev("closeLayer();1"); await sleep(400);
  // Silenciar aba.
  const id = await ui.ev('S.activeTab');
  await ui.ev(`post('mute',{id:${id},on:true});1`); await sleep(500);
  check(await ui.ev(`tabById(${id}).muted===true && !!document.querySelector('.tab[data-id="${id}"] .sound.muted')`), 'silenciar: a aba mostra o alto-falante cortado');
  await ui.ev(`tabMenu(tabById(${id}),60,40);1`); await sleep(300);
  const labels = await ui.ev("[...document.querySelectorAll('#menu button')].map(b=>b.textContent).join(' / ')"); check(/Ativar som da aba|Unmute tab/.test(labels), 'o menu da aba oferece ativar o som', labels);
  await ui.ev("closeLayer();1");
  await ui.ev(`document.querySelector('.tab[data-id="${id}"] .sound').click();1`); await sleep(500);
  check(await ui.ev(`tabById(${id}).muted===false && !document.querySelector('.tab[data-id="${id}"] .sound')`), 'clicar no alto-falante religa o som');
} finally { app.kill(); srv.close(); await sleep(600); console.log(fails ? `${fails} falha(s)` : 'tudo certo'); process.exit(fails ? 1 : 0) }
