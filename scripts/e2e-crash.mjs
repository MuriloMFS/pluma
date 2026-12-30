// Queda do motor (fora da tela, servidor local, sem internet).
// Uso: node scripts/e2e-crash.mjs <pluma.exe> [pasta] [porta] [--fechar N]
// Mata o motor do Pluma de teste, e depois só a interface: os dois têm que voltar sozinhos.
// --fechar N: em vez disso, abre e fecha N abas de vários jeitos e confere se o motor aguentou.
import { spawn, execFileSync } from 'node:child_process'; import http from 'node:http'; import fs from 'node:fs';
const exe = process.argv[2], data = process.argv[3] || (process.env.TEMP + '/pluma-e2e-crash'), port = process.argv[4] || '9454', web = Number(port) - 1300; const sleep = (ms) => new Promise(r => setTimeout(r, ms));
const closes = process.argv[5] === '--fechar' ? Number(process.argv[6]) : 0;
const srv = http.createServer((q, r) => { r.writeHead(200, { 'content-type': 'text/html' }); r.end(`<title>P${q.url}</title><h1>${q.url}</h1><input><script>window.n=0;(function f(){n++;requestAnimationFrame(f)})()</script>`) }).listen(web);
fs.rmSync(data, { recursive: true, force: true }); fs.mkdirSync(data, { recursive: true });
const app = spawn(exe, [], { windowsHide: true, env: { ...process.env, PLUMA_OFFSCREEN: '1', PLUMA_DATA_DIR: data, PLUMA_BROWSER_ARGS: `--remote-debugging-port=${port}` }, stdio: 'ignore' });
const targets = async () => { try { return await (await fetch(`http://127.0.0.1:${port}/json`)).json() } catch { return [] } };
async function conn(pred, ms = 25000) { const end = Date.now() + ms; for (;;) { const t = (await targets()).find(x => x.type === 'page' && pred(x)); if (t) { const ws = new WebSocket(t.webSocketDebuggerUrl); if (await new Promise(r => { ws.addEventListener('open', () => r(true)); ws.addEventListener('error', () => r(false)) })) { let id = 0; const p = new Map(); ws.addEventListener('message', m => { const x = JSON.parse(m.data); if (p.has(x.id)) { p.get(x.id)(x); p.delete(x.id) } }); const send = (method, params = {}, to = 3000) => Promise.race([new Promise(r => { const i = ++id; p.set(i, r); ws.send(JSON.stringify({ id: i, method, params })) }), sleep(to)]); return { send, ev: async e => (await send('Runtime.evaluate', { expression: e, awaitPromise: true, returnByValue: true }))?.result?.result?.value } } } if (Date.now() > end) return null; await sleep(200) } }
let fails = 0; const check = (c, m, x = '') => { console.log(`${c ? '✔' : '✘'} ${m}${c ? '' : '  → ' + x}`); if (!c) fails++ };
const isUi = t => t.title === 'Pluma' && t.url.startsWith('data:');
const ready = async () => { const ui = await conn(isUi, 15000); if (!ui) return null; for (const end = Date.now() + 10000; Date.now() < end;) { if (await ui.ev('typeof S!=="undefined"&&S.workspaces.length>0')) return ui; await sleep(200) } return null };
const engine = () => Number(execFileSync('powershell', ['-NoProfile', '-Command', `(Get-CimInstance Win32_Process -Filter "ParentProcessId=${app.pid} and Name='msedgewebview2.exe'").ProcessId`], { windowsHide: true }).toString().trim().split(/\s+/)[0]);
const log = () => { try { return fs.readFileSync(data + '/lentidao.log', 'utf8') } catch { return '' } };
const url = (p) => `http://127.0.0.1:${web}${p}`;
try {
  let ui = await ready(); await ui.ev("S.firstRun&&document.querySelector('#welcome-ok').click();1");
  await ui.ev(`post('navigate',{text:'${url('/um')}'});1`); await conn(t => t.url === url('/um'));
  await ui.ev(`post('navigate',{text:'${url('/dois')}',new_tab:true});1`); await conn(t => t.url === url('/dois')); await sleep(800);
  if (closes) {
    const pid = engine(); let done = 0; const end = Date.now() + 50000;
    for (let i = 0; i < closes && Date.now() < end; i++) {
      const u = url('/t' + i); await ui.ev(`post('navigate',{text:'${u}',new_tab:true});1`);
      if (i % 4 !== 3) { for (let k = 0; k < 20 && !(await targets()).some(t => t.url === u); k++) await sleep(50); } // i%4==3: fecha ainda nascendo
      const how = i % 3;
      if (how === 0) await ui.ev("tabMenu(tabById(S.activeTab),60,40);1").then(() => sleep(120)); // com o menu aberto
      if (how === 1) await ui.ev("onHostOverlay('memory');1").then(() => sleep(60));
      const r = await ui.ev("post('close',{id:S.activeTab});closeLayer();1"); if (r !== 1) break; done++; await sleep(60);
    }
    await sleep(1500);
    check(engine() === pid && !/caiu/.test(log()), `motor aguentou ${done} fechamentos`, log());
  } else {
    const pid = engine(), t0 = Date.now(); process.kill(pid); await sleep(300);
    ui = await ready(); check(!!ui, 'motor morto: a interface volta sozinha'); console.log(`  voltou em ${((Date.now() - t0) / 1000).toFixed(1)} s`);
    if (ui) {
      const s = JSON.parse(await ui.ev("JSON.stringify({urls:S.tabs.map(t=>t.url),a:tabById(S.activeTab).url})"));
      check(s.urls.includes(url('/um')) && s.urls.includes(url('/dois')) && s.a === url('/dois'), 'as abas continuam lá', JSON.stringify(s));
      const p = await conn(t => t.url === url('/dois'), 8000); await sleep(1200); const n1 = await p?.ev('window.n'); check(n1 > 5, 'a aba em uso recarrega e roda', String(n1) + ' ' + JSON.stringify((await targets()).map(t => t.type + ' ' + t.url.slice(0, 40))));
      await ui.ev("post('activate',{id:S.tabs.find(t=>t.url.endsWith('/um')).id});1"); check(!!(await conn(t => t.url === url('/um'), 8000)), 'a outra aba abre ao clicar');
      await sleep(500); const q = await conn(t => t.url === url('/um')); await q.ev('window.viva=1');
      ui.send('Page.crash', {}, 100); await sleep(2500); console.log('  alvos: ' + JSON.stringify((await targets()).map(t => t.title + ' ' + t.url.slice(0, 30)))); ui = await ready();
      check(ui && await ui.ev("S.tabs.length") === s.urls.length, 'só a interface caiu: ela volta sozinha');
      const q2 = await conn(t => t.url === url('/um'), 5000); check(q2 && await q2.ev('window.viva') === 1, 'e a página nem recarrega');
      if (ui) { await ui.ev("tabMenu(tabById(S.activeTab),60,40);1"); await sleep(500); check(await ui.ev("!document.querySelector('#menu').hidden&&innerHeight>300"), 'os menus funcionam depois disso'); }
      check((log().match(/motor do browser caiu/g) || []).length === 1, 'uma queda, uma recriação (sem repetir)', log());
    }
  }
} catch (e) { check(false, 'erro no teste', e.message) } finally { app.kill(); srv.close(); await sleep(500); console.log(fails ? `${fails} falha(s)` : 'tudo certo'); process.exit(fails ? 1 : 0) }
