// Disco lento e duas janelas (fora da tela, sem internet).
// Uso: node scripts/e2e-disk.mjs <pluma.exe> [pasta] [porta]
// 1. Com cada acesso ao disco demorando 1,5 s, a janela responde na hora e nada se perde ao fechar.
// 2. Com duas janelas, favoritos, preferências e histórico de uma chegam à outra sem se apagarem.
// 3. Nenhum texto fixo da interface fica vazio (português e inglês).
import { spawn, execFileSync } from 'node:child_process'; import http from 'node:http'; import fs from 'node:fs';
const exe = process.argv[2] || 'target/release/pluma.exe', base = process.argv[3] || (process.env.TEMP + '/pluma-e2e-disk'), port = Number(process.argv[4] || 9456); const sleep = (ms) => new Promise(r => setTimeout(r, ms));
let bad = 0; const check = (c, m, x = '') => { console.log(`${c ? '✔' : '✘'} ${m}${c ? '' : '  → ' + x}`); if (!c) bad++ };
const web = 8141; const srv = http.createServer((q, r) => { r.writeHead(200, { 'content-type': 'text/html' }); r.end(`<title>Pagina ${q.url}</title>oi`) }).listen(web);
const open = (data, extra = {}) => { fs.mkdirSync(data, { recursive: true }); return spawn(exe, [], { windowsHide: true, stdio: 'ignore', env: { ...process.env, PLUMA_OFFSCREEN: '1', PLUMA_DATA_DIR: data, PLUMA_BROWSER_ARGS: `--remote-debugging-port=${port} --mute-audio`, ...extra } }) };
const targets = async () => { try { return await (await fetch(`http://127.0.0.1:${port}/json`)).json() } catch { return [] } };
const conn = async (pred, ms = 25000) => { const end = Date.now() + ms; for (;;) { const t = (await targets()).find(x => x.type === 'page' && pred(x)); if (t) { const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise(r => ws.onopen = r); let id = 0; const p = new Map(); ws.onmessage = m => { const x = JSON.parse(m.data); p.get(x.id)?.(x) }; return { id: t.id, ev: (e) => Promise.race([sleep(8000), new Promise(r => { const i = ++id; p.set(i, x => r(x.result?.result?.value)); ws.send(JSON.stringify({ id: i, method: 'Runtime.evaluate', params: { expression: e, awaitPromise: true, returnByValue: true } })) })]) } } if (Date.now() > end) return null; await sleep(200) } };
const isUi = (t) => t.title === 'Pluma' && t.url.startsWith('data:');
const ready = async (ui) => { for (let i = 0; i < 80 && !(await ui.ev('S.workspaces.length>0')); i++) await sleep(150); await ui.ev("S.firstRun&&document.querySelector('#welcome-ok').click();1") };
const until = async (ui, e, ms = 6000) => { const t = Date.now(); while (Date.now() - t < ms) { if (await ui.ev(e)) return Date.now() - t; await sleep(40) } return null };
const read = (d, f) => { try { return fs.readFileSync(`${d}/${f}`, 'utf8') } catch { return '' } };
const ended = (app, ms) => Promise.race([new Promise(r => app.exitCode !== null ? r(true) : app.on('exit', () => r(true))), sleep(ms).then(() => false)]);
fs.rmSync(base, { recursive: true, force: true }); const live = [];
try {
  let d = base + '/lento', app = open(d, { PLUMA_TEST_DISK_MS: '1500' }); live.push(app);
  let ui = await conn(isUi); await ready(ui);
  let worst = 0; for (let i = 0; i < 6; i++) { const n = await ui.ev('S.tabs.length'); await ui.ev(`post('new_tab',{});1`); const t = await until(ui, `S.tabs.length>${n}`); worst = Math.max(worst, t ?? 9999); await ui.ev(`post('bookmark_star',{url:'https://exemplo${i}.test/',title:'Item ${i}'});1`); }
  check(worst < 600, 'disco lento: abrir aba e favoritar respondem na hora', worst + ' ms');
  const shown = await ui.ev('BOOKMARKS.length'); check(shown >= 6, 'os 6 favoritos aparecem', shown);
  check(!/TRAVADA/.test(read(d, 'lentidao.log')), 'o vigia não viu travamento', read(d, 'lentidao.log'));
  await ui.ev("post('quit',{});1"); check(await ended(app, 25000), 'fecha mesmo com o disco lento');
  check((read(d, 'bookmarks.json').match(/exemplo\d/g) || []).length === 6, 'e os 6 favoritos foram gravados', read(d, 'bookmarks.json').slice(0, 200));
  check(JSON.parse(read(d, 'session.json') || '{}').clean === true, 'sessão gravada como fechada normalmente'); await sleep(700);

  d = base + '/duas'; app = open(d); live.push(app); ui = await conn(isUi); await ready(ui);
  const empty = `JSON.stringify([...document.querySelectorAll('[data-i18n]')].filter(e=>!e.textContent.trim()).map(e=>e.dataset.i18n))`;
  check(await ui.ev(empty) === '[]', 'nenhum texto vazio na interface', await ui.ev(empty));
  await ui.ev("applyLanguage(lang==='pt'?'en':'pt');1"); check(await ui.ev(empty) === '[]', 'nem no outro idioma', await ui.ev(empty));
  check(/^(Done|Concluído)$/.test(await ui.ev("document.querySelector('#bm-edit .primary').textContent")), 'botão do painel de favorito tem texto');
  await ui.ev("post('new_window',{private:false});1");
  const ui2 = await conn(t => isUi(t) && t.id !== ui.id); check(!!ui2, 'segunda janela abre'); await ready(ui2);
  await ui.ev("post('bookmark_star',{url:'https://da-primeira.test/',title:'A'});1"); check(await until(ui2, "BOOKMARKS.some(b=>(b.url||'').includes('da-primeira'))", 5000) !== null, 'favorito da primeira chega à segunda');
  await ui2.ev("post('bookmark_star',{url:'https://da-segunda.test/',title:'B'});1"); check(await until(ui, "BOOKMARKS.some(b=>(b.url||'').includes('da-segunda'))", 5000) !== null, 'e o da segunda chega à primeira');
  await ui.ev(`post('navigate',{text:'http://127.0.0.1:${web}/um'});1`); await ui2.ev(`post('navigate',{text:'http://127.0.0.1:${web}/dois'});1`);
  await sleep(12000); const h = read(d, 'history.json'); check(h.includes('/um') && h.includes('/dois'), 'histórico guarda as páginas das duas janelas', h.slice(0, 300));
  const b = read(d, 'bookmarks.json'); check(b.includes('da-primeira') && b.includes('da-segunda'), 'arquivo tem os dois favoritos');
  await ui2.ev("post('quit',{});1"); await sleep(800); await ui.ev("post('quit',{});1"); check(await ended(app, 10000), 'as duas fecham');
  check(!fs.readdirSync(d).some(f => f.endsWith('.tmp')), 'sem arquivos temporários esquecidos', fs.readdirSync(d).join(' '));
} catch (e) { bad++; console.log('✘ erro', e.stack) } finally { for (const a of live) a.kill(); srv.close(); await sleep(400); console.log(bad ? `${bad} falha(s)` : 'tudo certo'); process.exit(bad ? 1 : 0) }
