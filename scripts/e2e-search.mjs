// Testes da barra de endereço numa pesquisa: mostra o termo e troca de buscador a qualquer hora.
// Abre o próprio Pluma numa pasta de dados descartável; usa a internet (DuckDuckGo e Bing).
// Uso: node scripts/e2e-search.mjs <caminho do pluma.exe> [pasta para as fotos da tela]
import { spawn } from 'node:child_process'; import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path';
const [exe, shots] = process.argv.slice(2), data = fs.mkdtempSync(path.join(os.tmpdir(), 'pluma-busca-')), port = '9467';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms)); let bad = 0;
const ok = (c, m, x = '') => { if (!c) bad++; console.log(c ? '✔' : '✘', m, c ? '' : x); };
fs.writeFileSync(data + '/settings.json', JSON.stringify({ language: 'pt-BR', default_ask_after: 99999999999, import_done: true }));
const app = spawn(exe, [], { env: { ...process.env, PLUMA_OFFSCREEN: "1", PLUMA_DATA_DIR: data, PLUMA_BROWSER_ARGS: `--remote-debugging-port=${port}` }, stdio: ['ignore', 'inherit', 'inherit'] });
let t; for (let i = 0; i < 80 && !t; i++) { await sleep(150); try { t = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((x) => x.type === 'page' && x.title === 'Pluma'); } catch { /* ainda abrindo */ } }
const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise((r) => ws.addEventListener('open', r)); let id = 0; const p = new Map();
ws.addEventListener('message', (m) => { const x = JSON.parse(m.data); if (p.has(x.id)) { p.get(x.id)(x); p.delete(x.id); } });
const send = (method, params = {}) => new Promise((r) => { const i = ++id; p.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (e) => { const r = await send('Runtime.evaluate', { expression: e, awaitPromise: true, returnByValue: true, userGesture: true }); if (r.result?.exceptionDetails) console.log('ERRO JS', e.slice(0, 80), r.result.exceptionDetails.exception?.description?.slice(0, 300)); return r.result?.result?.value; };
const until = async (e, ms = 12000) => { const z = Date.now() + ms; while (Date.now() < z) { if (await ev(e)) return true; await sleep(100); } return false; };
const key = async (k, code) => { for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', { type, key: k, code: k, windowsVirtualKeyCode: code, ...(k === 'Enter' && type === 'keyDown' ? { text: '\r' } : {}) }); };
const shot = async (name) => { if (shots) { const r = await send('Page.captureScreenshot', { format: 'png' }); fs.writeFileSync(path.join(shots, name + '.png'), Buffer.from(r.result.data, 'base64')); } };
const menu = async (label) => { await ev("document.querySelector('#omni-engine').click();1"); await until("layer==='menu'"); await sleep(250); if (label) await ev(`[...document.querySelectorAll('#menu button')].find(b=>b.querySelector('.label').textContent===${JSON.stringify(label)}).click();1`); };
const state = () => ev("JSON.stringify({url:S.url,bar:omni.value,engine:document.querySelector('#omni-engine').title,layer,oneOff})");

await until('S.workspaces.length>0&&!!SET.prefs'); await ev("S.firstRun&&document.querySelector('#welcome-ok').click();1");
await ev("post('navigate',{text:'receita de pão'});1");
ok(await until("S.url.startsWith('https://duckduckgo.com/')&&!S.loading&&omni.value==='receita de pão'"), 'a barra mostra o termo, não o endereço', await state());
ok(await ev("document.querySelector('#omni-engine').offsetWidth>0&&document.querySelector('#omni-engine').title.includes('DuckDuckGo')&&document.querySelector('#omni-icon').offsetWidth===0"), 'com o seletor do buscador ao lado'); await sleep(500); await shot('busca-1-termo');

await menu(); await shot('busca-2-menu'); await ev('closeLayer();1'); await sleep(200);
await menu('Bing');
ok(await until("S.url.startsWith('https://www.bing.com/search')&&!S.loading&&omni.value==='receita de pão'&&document.querySelector('#omni-engine').title.includes('Bing')"), 'trocar o buscador refaz a pesquisa', await state()); await shot('busca-3-bing');

await ev('omni.focus();1'); await sleep(200); await key('Escape', 27);
ok(await ev('omni.value===S.url&&document.activeElement===omni'), 'Esc mostra o endereço completo', await state()); await key('Escape', 27); await sleep(300);
await ev('omni.focus();1'); await sleep(100); await send('Input.insertText', { text: 'bolo de milho' }); await sleep(200); await key('Enter', 13);
ok(await until("S.url.includes('bing.com/search')&&omni.value==='bolo de milho'"), 'nova pesquisa segue no buscador mostrado', await state());

await ev('omni.focus();1'); await sleep(100); await send('Input.insertText', { text: 'example.com' }); await sleep(200); await key('Enter', 13);
ok(await until("S.url==='https://example.com/'&&!S.loading&&omni.value==='example.com'"), 'endereço continua abrindo como endereço', await state());
ok(await ev("document.querySelector('#omni-engine').offsetWidth>0&&document.querySelector('#omni-engine').title.includes('DuckDuckGo')&&document.querySelector('#omni-icon').offsetWidth>0"), 'seletor também em páginas comuns, com o padrão', await state()); await sleep(300); await shot('busca-4-pagina');
await menu('Bing'); ok(await until("document.activeElement===omni&&omni.value===''&&oneOff==='bing'"), 'escolher ali deixa o campo livre para digitar', await state());
await send('Input.insertText', { text: 'gato' }); await sleep(200); await menu('YouTube');
ok(await until("omni.value==='gato'&&oneOff==='youtube'&&layer==='omni'"), 'trocar no meio não apaga o que foi digitado', await state()); await shot('busca-5-digitando');
await ev('closeLayer();omni.blur();1'); ok(await until("omni.value==='example.com'&&!oneOff"), 'sair do campo volta ao normal', await state());

await ev("post('navigate',{text:'banco.com.br',engine:'duckduckgo'});1");
ok(await until("S.url.startsWith('https://duckduckgo.com/')&&omni.value.startsWith('duckduckgo.com')"), 'termo com cara de endereço não se passa pelo site', await state());
await ev("post('quit');1"); await new Promise((r) => { app.on('exit', r); setTimeout(r, 6000); });
console.log(bad ? `${bad} falha(s)` : 'Barra de pesquisa: tudo certo'); app.kill(); process.exit(bad ? 1 : 0);
