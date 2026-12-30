// Uso do dia a dia (fora da tela, sem internet): zoom por site, endereço de download, arquivo apagado,
// idioma nas boas-vindas e nos avisos, título comprido, nomes para leitores de tela, aba com som.
// Uso: node scripts/e2e-usage.mjs <pluma.exe> [pasta] [porta]
import { spawn } from 'node:child_process'; import http from 'node:http'; import fs from 'node:fs';
const exe = process.argv[2], base = process.argv[3] || (process.env.TEMP + '/pluma-e2e-usage'), port = Number(process.argv[4] || 9458), web = port + 40; const sleep = (ms) => new Promise(r => setTimeout(r, ms));
let bad = 0, errs = 0; const check = (c, m, x = '') => { console.log(`${c ? '✔' : '✘'} ${m}${c ? '' : '  → ' + x}`); if (!c) bad++ };
// Tom grave e baixo de 60 s, para a aba com som (que fica silenciada pelo Pluma).
const wav = (() => { const n = 8000 * 60, b = Buffer.alloc(44 + n); b.write('RIFF', 0); b.writeUInt32LE(36 + n, 4); b.write('WAVEfmt ', 8); b.writeUInt32LE(16, 16); b.writeUInt16LE(1, 20); b.writeUInt16LE(1, 22); b.writeUInt32LE(8000, 24); b.writeUInt32LE(8000, 28); b.writeUInt16LE(1, 32); b.writeUInt16LE(8, 34); b.write('data', 36); b.writeUInt32LE(n, 40); for (let i = 0; i < n; i++) b[44 + i] = 128 + 60 * Math.sin(i / 8000 * 6.283 * 220); return b })();
const srv = http.createServer((q, r) => { if (q.url.startsWith('/arq')) { r.writeHead(200, { 'content-type': 'application/octet-stream', 'content-disposition': 'attachment; filename="arq.bin"' }); return r.end(Buffer.alloc(3000)) } if (q.url === '/som.wav') { r.writeHead(200, { 'content-type': 'audio/wav', 'content-length': wav.length }); return r.end(wav) } r.writeHead(200, { 'content-type': 'text/html' }); r.end(`<title>Pagina ${q.url}</title><audio id=a loop src=/som.wav></audio>oi`) }).listen(web);
const open = (data, extra = {}) => { fs.mkdirSync(data, { recursive: true }); return spawn(exe, [], { windowsHide: true, stdio: 'ignore', env: { ...process.env, PLUMA_OFFSCREEN: '1', PLUMA_DATA_DIR: data, PLUMA_BROWSER_ARGS: `--remote-debugging-port=${port} --autoplay-policy=no-user-gesture-required`, ...extra } }) };
const conn = async (pred, ms = 25000) => { const end = Date.now() + ms; for (;;) { let l = []; try { l = await (await fetch(`http://127.0.0.1:${port}/json`)).json() } catch {} const t = l.find(x => x.type === 'page' && pred(x)); if (t) { const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise(r => ws.onopen = r); let id = 0; const p = new Map(); ws.onmessage = m => { const x = JSON.parse(m.data); p.get(x.id)?.(x) }; return { ev: (e) => new Promise(r => { const i = ++id; p.set(i, x => { if (x.result?.exceptionDetails) errs++ < 5 && console.log('ERRO JS', e.slice(0, 80), x.result.exceptionDetails.exception?.description?.slice(0, 160)); r(x.result?.result?.value) }); ws.send(JSON.stringify({ id: i, method: 'Runtime.evaluate', params: { expression: e, awaitPromise: true, returnByValue: true, userGesture: true } })) }) } } if (Date.now() > end) throw Error('sem interface'); await sleep(150) } };
const start = async (d, extra) => { const app = open(d, extra); live.push(app); const ui = await conn(t => t.title === 'Pluma' && t.url.startsWith('data:')); for (let i = 0; i < 80 && !(await ui.ev('S.workspaces.length>0')); i++) await sleep(150); ui.app = app; ui.post = (c, o = {}) => ui.ev(`post(${JSON.stringify(c)},${JSON.stringify(o)});1`); ui.go = async (p) => { await ui.post('navigate', { text: `http://127.0.0.1:${web}/${p}` }); await until(ui, `S.url.endsWith('/${p}')&&!S.loading`) ; await sleep(400) }; return ui };
const until = async (ui, e, ms = 7000) => { const t = Date.now(); while (Date.now() - t < ms) { if (await ui.ev(e)) return true; await sleep(60) } return false };
const quit = async (ui) => { await ui.post('quit'); const r = await Promise.race([new Promise(r => ui.app.on('exit', () => r(true))), sleep(15000)]); await sleep(900); return r };
fs.rmSync(base, { recursive: true, force: true }); const live = [], d = base + '/a', dl = base + '/baixados'; fs.mkdirSync(dl, { recursive: true });
try {
  let ui = await start(d);
  for (const [l, w] of [['en', 'Get started'], ['pt-BR', null], ['en', 'Get started']]) { await ui.ev(`document.querySelector('#welcome-lang [data-lang^="${l.slice(0, 2)}"]').click();1`); const ok = await until(ui, `document.querySelector('#welcome-ok').textContent===STRINGS.${l.slice(0, 2)}.start&&document.querySelector('#welcome-lang [data-lang^="${l.slice(0, 2)}"]').getAttribute('aria-pressed')==='true'`); check(ok, 'boas-vindas trocam para ' + l) }
  await ui.ev("document.querySelector('#welcome-ok').click();1"); await sleep(500);
  await ui.post('set_pref', { key: 'on_start', value: 'restore' }); await ui.post('set_pref', { key: 'download_dir', value: dl.replaceAll('/', '\\') });
  await ui.post('sleep_inactive'); check(await until(ui, "/put to sleep/.test(document.querySelector('#infobar-text').textContent)"), 'aviso em inglês na interface em inglês', await ui.ev("document.querySelector('#infobar-text').textContent"));

  await ui.go('um'); for (let i = 0; i < 3; i++) await ui.post('zoom', { step: 1 }); check(await until(ui, 'S.zoom===150'), 'zoom vai a 150%', await ui.ev('S.zoom'));
  await ui.go('dois'); await sleep(400); check(await ui.ev('S.zoom') === 150, 'outra página do site mantém o zoom', await ui.ev('S.zoom'));
  await ui.post('new_tab'); await sleep(500); await ui.go('tres'); await sleep(400); check(await ui.ev('S.zoom') === 150, 'e outra aba também', await ui.ev('S.zoom'));

  await ui.go('quatro'); const n = await ui.ev('S.tabs.length'); await ui.post('navigate', { text: `http://127.0.0.1:${web}/arq1` }); check(await until(ui, "DL.some(d=>d.state==='done')"), 'endereço de arquivo baixa'); await sleep(800);
  check(await ui.ev("S.url.endsWith('/quatro')"), 'e a aba continua na página', await ui.ev('S.url'));
  await ui.post('open_internal', { page: 'downloads' }); await until(ui, "document.querySelector('.dl')"); await sleep(600); for (const f of fs.readdirSync(dl)) fs.unlinkSync(dl + '/' + f);
  check(await until(ui, 'DL[0].missing', 9000), 'arquivo apagado aparece como apagado com a lista aberta');

  await ui.post('bookmark_star', { url: 'https://longo.test/', title: 'Palavra comprida '.repeat(12) }); await sleep(500); await ui.ev('closeLayer();1'); await ui.post('open_settings', { section: 'favoritos' }); await sleep(900);
  check(await ui.ev("[...document.querySelectorAll('.list-row button')].every(b=>b.getBoundingClientRect().right<=innerWidth)"), 'título comprido não empurra os botões', await ui.ev("Math.max(...[...document.querySelectorAll('.list-row button')].map(b=>b.getBoundingClientRect().right))"));
  const noName = await ui.ev("(async()=>{const out=[];for(const k of SEC_GROUPS.flat()){openSection(k);await new Promise(r=>setTimeout(r,60));for(const e of document.querySelectorAll('.set-body select,.set-body .switch,.set-body input:not([type=radio]):not([type=checkbox])'))if(!e.getAttribute('aria-label')&&!e.labels?.length)out.push(k+':'+e.className)}return out.join()})()"); check(noName === '', 'controles das configurações têm nome', noName);
  check(await quit(ui), 'fecha');
  ui = await start(d); await sleep(2500); check(await ui.ev("S.tabs.some(t=>t.url.endsWith('/quatro'))"), 'a aba volta na página', await ui.ev('S.tabs.map(t=>t.url).join()')); check(fs.readdirSync(dl).length === 0, 'e nada é baixado de novo', fs.readdirSync(dl)); await ui.go('cinco'); check(await ui.ev('S.zoom') === 150, 'zoom lembrado depois de reabrir', await ui.ev('S.zoom'));
  await quit(ui);

  // Aba com som: 60x mais rápido, congelaria em 3 s e seria liberada em 30 s.
  ui = await start(base + '/som', { PLUMA_POLICY_SPEED: '60' }); await ui.ev("S.firstRun&&document.querySelector('#welcome-ok').click();1"); await sleep(400); await ui.go('som'); const id = await ui.ev('S.activeTab'); await ui.post('mute', { id, on: true }); await sleep(500);
  const page = await conn(t => t.url.endsWith('/som')); await page.ev("document.querySelector('#a').play().then(()=>1)"); check(await until(ui, `tabById(${id}).audible`), 'aba com som é reconhecida', await ui.ev(`JSON.stringify(tabById(${id}))`));
  await ui.post('new_tab'); await sleep(500); await ui.go('muda'); const quiet = await ui.ev('S.activeTab'); await ui.post('new_tab'); await sleep(38000);
  const st = (i) => ui.ev(`tabById(${i}).state`); check(['background'].includes(await st(id)), 'aba com som não dorme', await st(id)); check(await st(quiet) === 'discarded', 'a parada, sim', await st(quiet));
} catch (e) { check(false, 'teste interrompido', e.stack) }
for (const a of live) if (a.exitCode === null) a.kill(); srv.close(); console.log(bad ? bad + ' falha(s)' : 'Uso: tudo certo'); setTimeout(() => process.exit(bad ? 1 : 0), 400);
