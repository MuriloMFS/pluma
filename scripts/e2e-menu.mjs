// Testes do menu, Configurações, senhas, downloads, histórico e janelas.
// Abre o próprio Pluma numa pasta de dados descartável e um site de mentira em localhost.
// Uso: node scripts/e2e-menu.mjs <caminho do pluma.exe> [pasta para as fotos da tela]
import { spawn } from 'node:child_process'; import fs from 'node:fs'; import http from 'node:http'; import os from 'node:os'; import path from 'node:path';
const [exe, shots] = process.argv.slice(2), data = fs.mkdtempSync(path.join(os.tmpdir(), 'pluma-menu-')), dl = path.join(data, 'baixados'), port = '9466';
fs.mkdirSync(dl); const sleep = (ms) => new Promise((r) => setTimeout(r, ms)); let bad = 0;
const ok = (c, m, x = '') => { if (!c) bad++; console.log(c ? '✔' : '✘', m, c ? '' : x); };
const login = '<title>Entrar</title><form action="/painel"><input name="email" type="email"><input name="senha" type="password"><button>Entrar</button></form>';
const headers = [];
const server = http.createServer((q, s) => {
  headers.push(q.headers);
  if (q.url === '/arquivo.zip') { s.writeHead(200, { 'content-type': 'application/zip', 'content-disposition': 'attachment; filename="arquivo.zip"', 'content-length': 300000 }); s.end(Buffer.alloc(300000, 1)); return; }
  s.writeHead(200, { 'content-type': 'text/html; charset=utf-8' });
  s.end(q.url === '/login' ? login : q.url === '/cadastro' ? '<title>Cadastro</title><form action="/painel"><input name="email" type="email"><input id="p1" type="password" autocomplete="new-password"><input id="p2" type="password" autocomplete="new-password"><button>Criar</button></form>' : '<title>Painel</title><h1>Olá</h1><a href="/login">sair</a>');
}).listen(0, '127.0.0.1'); await new Promise((r) => server.on('listening', r)); const site = `http://localhost:${server.address().port}`;
fs.writeFileSync(data + '/settings.json', JSON.stringify({ language: 'pt-BR', default_ask_after: 99999999999, import_done: true, prefs: { passwords_lock: false, download_dir: dl } }));
const app = spawn(exe, [site + '/login'], { env: { ...process.env, PLUMA_OFFSCREEN: "1", PLUMA_DATA_DIR: data, PLUMA_BROWSER_ARGS: `--remote-debugging-port=${port}` }, stdio: ['ignore', 'inherit', 'inherit'] });

async function attach(find, tries = 80) {
  let t; for (let i = 0; i < tries && !t; i++) { await sleep(150); try { t = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).filter((x) => x.type === 'page').find(find); } catch { /* ainda abrindo */ } }
  if (!t) return null;
  const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise((r) => ws.addEventListener('open', r)); let id = 0; const p = new Map();
  ws.addEventListener('message', (m) => { const x = JSON.parse(m.data); if (p.has(x.id)) { p.get(x.id)(x); p.delete(x.id); } });
  const send = (method, params = {}) => new Promise((r) => { const i = ++id; p.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
  const ev = async (e) => { const r = await send('Runtime.evaluate', { expression: e, awaitPromise: true, returnByValue: true, userGesture: true }); if (r.result?.exceptionDetails) console.log('ERRO JS', e.slice(0, 80), r.result.exceptionDetails.exception?.description?.slice(0, 300)); return r.result?.result?.value; };
  const until = async (e, ms = 6000) => { const z = Date.now() + ms; while (Date.now() < z) { if (await ev(e)) return true; await sleep(100); } return false; };
  const type = async (sel, text) => { await ev(`document.querySelector(${JSON.stringify(sel)}).focus();1`); await send('Input.insertText', { text }); };
  const shot = async (name) => { if (shots) { const r = await send('Page.captureScreenshot', { format: 'png' }); fs.writeFileSync(path.join(shots, name + '.png'), Buffer.from(r.result.data, 'base64')); } };
  return { ...t, send, ev, until, type, shot, close: () => ws.close() };
}
const ui = await attach((t) => t.title === 'Pluma');
await ui.until('S.workspaces.length>0&&!!SET.prefs'); await ui.ev("S.firstRun&&document.querySelector('#welcome-ok').click();1"); await ui.until("S.url.includes('/login')&&!S.loading");
const page = (p) => attach((t) => t.url.includes(p));

// ---------- senhas
let w = await page('/login'); await sleep(400);
await w.type('[name=email]', 'ana@exemplo.com'); await w.type('[name=senha]', 'Primeira-Senha-9'); await w.ev("document.querySelector('button').click();1");
ok(await ui.until("loginAsk&&!document.querySelector('#prompt').hidden&&document.querySelector('.p-input').value==='ana@exemplo.com'"), 'pergunta se quer salvar a senha'); await sleep(300); await ui.shot('1-salvar');
await ui.ev("[...document.querySelectorAll('#prompt .main')][0].click();1"); await ui.until("PW.items.length===1");
ok(await ui.ev("PW.items.length===1&&!JSON.stringify(PW).includes('Primeira')"), 'salva, sem mandar a senha para a interface');
ok(fs.existsSync(data + '/passwords.dat') && !fs.readFileSync(data + '/passwords.dat').includes('Primeira'), 'arquivo cifrado'); w.close();
await ui.ev(`post('navigate',{text:'${site}/login'});1`); await sleep(700); w = await page('/login');
ok(await w.until("document.querySelector('[name=senha]').value==='Primeira-Senha-9'&&document.querySelector('[name=email]').value==='ana@exemplo.com'"), 'preenche sozinho ao voltar');
await w.ev("document.querySelector('[name=senha]').value='';1"); await w.type('[name=senha]', 'Outra-Senha-88'); await w.ev("document.querySelector('button').click();1");
ok(await ui.until('loginAsk&&loginAsk.update'), 'senha diferente: pergunta se quer atualizar'); await ui.ev("[...document.querySelectorAll('#prompt .p-btn')][0].click();1"); w.close();
await ui.ev(`post('navigate',{text:'${site}/cadastro'});1`); await sleep(700); w = await page('/cadastro');
ok(await w.ev("new Promise(r=>setTimeout(()=>r(document.querySelector('#p1').value===''),500))"), 'cadastro não recebe a senha antiga'); w.close();

await ui.ev("post('open_internal',{page:'passwords'});1"); await ui.until("S.url==='pluma://passwords'&&!!document.querySelector('.pw-detail')");
await ui.ev("document.querySelector('.pw-field .ib [class]')&&post('password_reveal',{id:PW.items[0].id});1"); ok(await ui.until("document.querySelector('.secret').textContent==='Primeira-Senha-9'"), 'mostra a senha só quando pedido');
await ui.ev("post('passwords_import_text',{text:'url,username,password\\nhttps://www.github.com/login,bia,Primeira-Senha-9\\nhttps://banco.com.br,ana,123456\\n'});1"); ok(await ui.until('PW.items.length===3'), 'importa CSV'); await ui.ev('hideInfo();pwSel=PW.items.find(l=>l.weak).id;touchInternal();1'); await sleep(700); await ui.shot('2-senhas');

// ---------- downloads
await ui.ev(`post('navigate',{text:'${site}/arquivo.zip',new_tab:true});1`); ok(await ui.until("DL.some(d=>d.state==='done')", 8000), 'baixa o arquivo', await ui.ev('JSON.stringify(DL)'));
ok(fs.existsSync(dl + '/arquivo.zip') && fs.statSync(dl + '/arquivo.zip').size === 300000, 'na pasta escolhida'); ok(await ui.until("!S.tabs.some(t=>t.url.includes('arquivo.zip'))&&!document.querySelector('#btn-downloads').hidden"), 'fecha a aba vazia e mostra o botão');
await ui.ev("post('open_internal',{page:'downloads'});1"); ok(await ui.until("!!document.querySelector('.dl-list .dl')"), 'página de downloads');

// ---------- histórico, menu, zoom
await ui.ev(`post('navigate',{text:'${site}/painel',new_tab:true});1`); await ui.until("S.url.includes('/painel')&&!S.loading"); await sleep(400);
await ui.ev("document.querySelector('#btn-menu').click();1"); await ui.until('hostOverlay'); await sleep(700); await ui.shot('3-menu');
ok(await ui.ev("['Nova janela privativa','Histórico','Senhas','Downloads','Imprimir…','Procurar na página…','Mais ferramentas','Sair'].every(x=>document.querySelector('#menu').textContent.includes(x))"), 'menu completo');
await ui.ev("[...document.querySelectorAll('#menu .zoom-row button')][2].click();1"); ok(await ui.until("S.zoom===110&&document.querySelector('#menu .pct').textContent==='110%'"), 'zoom pelo menu, sem fechar', await ui.ev('S.zoom'));
await ui.ev("[...document.querySelectorAll('#menu button')].find(b=>b.textContent.startsWith('Histórico')).click();1"); ok(await ui.until("menuView==='history'&&document.querySelector('#menu').textContent.includes('Painel')"), 'submenu do histórico'); await ui.shot('4-menu-historico');
await ui.ev("document.querySelector('#menu .back').click();1"); ok(await ui.ev("document.querySelector('#menu').textContent.includes('Mais ferramentas')"), 'voltar no menu'); await ui.ev('closeLayer();1'); await sleep(300);
await ui.ev("post('open_internal',{page:'history'});1"); ok(await ui.until("document.querySelectorAll('.hs').length>=3"), 'página de histórico'); await sleep(400); await ui.shot('5-historico');
await ui.ev("openClearData();1"); await sleep(400); await ui.shot('6-limpar'); await ui.ev('closeLayer();1');

// ---------- configurações
await ui.ev("post('open_settings',{section:'geral'});1"); ok(await ui.until("S.url==='pluma://settings'&&document.querySelector('.set-nav .on').textContent.trim()===T.sec.inicio"), 'Configurações abre na primeira seção'); await sleep(400); await ui.shot('7-config');
ok(await ui.ev("SEC_GROUPS.flat().every(k=>{openSection(k);return document.querySelectorAll('.set-body > *').length>1})"), 'todas as seções abrem'); await ui.ev("openSection('senhas');1"); await sleep(300); await ui.shot('8-config-senhas'); await ui.ev("openSection('privacidade');1"); await sleep(200); await ui.shot('9-config-privacidade');
await ui.ev("openSection('permissoes');1"); await sleep(600); await ui.shot('10-config-permissoes');
await ui.type('#set-q', 'zoom'); ok(await ui.until("document.activeElement.id==='set-q'&&[...document.querySelectorAll('.sec-link')].some(x=>x.textContent===T.sec.aparencia)"), 'pesquisa nas configurações'); await ui.ev("openSection('aparencia');1");
await ui.ev("setPref('theme','light');setPref('gpc',true);1"); ok(await ui.until("matchMedia('(prefers-color-scheme: light)').matches"), 'tema claro'); await sleep(300); await ui.shot('11-claro'); await ui.ev("setPref('theme','auto');1");
headers.length = 0; await ui.ev(`post('navigate',{text:'${site}/painel?gpc',new_tab:true});1`); await ui.until("S.url.includes('gpc')&&!S.loading"); ok(headers.some((h) => h['sec-gpc'] === '1'), 'envia o sinal de privacidade'); ok(headers.every((h) => /^pt/.test(h['accept-language'] || 'pt')), 'idioma enviado aos sites');

// ---------- janelas
await ui.ev("post('new_window',{private:true});1"); const priv = await attach((t) => t.title === 'Pluma' && t.id !== ui.id);
ok(priv && await priv.until("S.window==='private'&&document.body.classList.contains('private')"), 'janela privativa abre'); await sleep(900); await priv.shot('12-privativa');
await priv.ev(`post('navigate',{text:'${site}/painel?segredo'});1`); await priv.until("S.url.includes('segredo')&&!S.loading"); await priv.ev("post('set_bookmarks_bar',{on:true});1"); ok(await ui.until('SET.bookmarksBar===true', 9000), 'mudança numa janela chega à outra');
await priv.ev("post('quit');1"); await sleep(900);
await ui.ev("post('quit');1"); await new Promise((r) => { app.on('exit', r); setTimeout(r, 6000); }); ok(app.exitCode === 0, 'Sair fecha o Pluma');
const hist = fs.readFileSync(data + '/history.json', 'utf8'); ok(hist.includes('/painel') && !hist.includes('segredo'), 'histórico gravado, sem o da janela privativa'); ok(!fs.readFileSync(data + '/session.json', 'utf8').includes('segredo'), 'sessão sem a janela privativa');
console.log(bad ? `${bad} falha(s)` : 'Menu, configurações e senhas: tudo certo'); server.close(); app.kill(); process.exit(bad ? 1 : 0);
