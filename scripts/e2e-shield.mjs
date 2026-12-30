// Testes do bloqueador no navegador de verdade, contra um servidor local com anúncios de mentira.
//
// Uso: node scripts/e2e-shield.mjs <caminho do pluma.exe>
// Abre um Pluma próprio (pasta de dados temporária); não mexe no do usuário nem usa a internet.
import { spawn } from 'node:child_process';
import http from 'node:http';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const exe = path.resolve(process.argv[2] || 'target/release/pluma.exe');
const port = 9333, web = 8097;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let failures = 0;
const check = (cond, msg, extra = '') => { console.log(`${cond ? '✔' : '✘'} ${msg}${cond ? '' : '  → ' + extra}`); if (!cond) failures++; };

// ---------------------------------------------------------------- regras e páginas de teste
const RULES = `
site.test##+js(set, adsOn, false)
site.test##+js(aopr, AdLib)
site.test##+js(set, resposta.a, undefined)
site.test##+js(set, resposta.b, undefined)
site.test##+js(set, resposta.c.d, false)
site.test##+js(nostif, mostraAnuncio)
site.test##+js(json-prune, ads)
site.test##+js(trusted-set, dono, '{"value":"pluma"}')
site.test##+js(rmnt, script, marcaDeAnuncio)
site.test##.banner
site.test##.post:has-text(/^Patrocinado/)
site.test##.filho:upward(2)
##.anuncio-generico
player.test##+js(set, playerAds, false)
||ads.test^
||ads.test/gpt.js$script,redirect=googletagservices_gpt.js
||janela.test^$popup
||golpe.test^$document
*$script,3p,denyallow=cdn.test,domain=site.test
`;
const PAGE = `<!doctype html><title>Site</title>
<script>window.r1 = typeof adsOn === 'undefined' ? 'ausente' : adsOn; window.r5 = window.dono;</script>
<script>window.r2 = 'abortou'; AdLib.start(); window.r2 = 'rodou';</script>
<script>var resposta = { a: 1, b: 2, c: { d: 1 }, e: 3 }; window.r7 = [resposta.a, resposta.b, resposta.c.d, resposta.e];</script>
<script>window.r6 = 'marcaDeAnuncio rodou';</script>
<script>window.r3 = 0; setTimeout(function mostraAnuncio(){ window.r3 = 1 }, 10); window.r4 = JSON.parse('{"ads":1,"ok":2}');</script>
<div class="banner" style="display:block">BANNER</div>
<div class="post" id="p1">Patrocinado por X</div><div class="post" id="p2">Notícia</div>
<div id="avo"><div><span class="filho">x</span></div></div>
<iframe id="adframe" src="http://ads.test/frame" width="300" height="250"></iframe>
<img id="adimg" src="http://ads.test/b.png" width="300" height="250">
<iframe id="player" src="http://player.test/embed"></iframe>
<script src="http://ads.test/gpt.js"></script>
<script src="http://outro.test/x.js"></script><script src="http://cdn.test/x.js"></script>
<a id="ok" href="http://site.test/outra">Link normal</a>
<button id="login">Entrar</button>
<div id="vazio" style="height:200px">área sem nada clicável</div>
<div id="capa" style="display:none;position:fixed;inset:0;z-index:99"></div>
<div id="lixo" class="coisa-chata">esconda-me</div>
<script>
  window.modo = '';
  document.addEventListener('click', (e) => {
    if (modo === 'carona') window.aberta = window.open('http://qualquer.test/anuncio');
    if (modo === 'regra') window.aberta = window.open('http://janela.test/x');
    if (modo === 'dupla') { window.open('http://amigo.test/1'); window.aberta = window.open('http://amigo2.test/2'); }
  });
  document.getElementById('login').addEventListener('click', () => { if (!modo) window.aberta = window.open('http://amigo.test/login'); });
</script>`;
const hits = [];
const server = http.createServer((q, r) => {
  const host = (q.headers.host || '').split(':')[0];
  hits.push(host + q.url);
  const html = (t, h = {}) => { r.writeHead(200, { 'content-type': 'text/html; charset=utf-8', ...h }); r.end(t); };
  if (host === 'site.test' && q.url.startsWith('/csp')) return html(PAGE, { 'content-security-policy': "style-src 'none'" });
  // Como o YouTube: texto comum num <script> é recusado (Trusted Types), até o vazio.
  if (host === 'site.test' && q.url.startsWith('/tt')) return html('<!doctype html><title>TT</title><script>window.antes=1</script><script>window.r6="marcaDeAnuncio rodou"</script><script>window.depois=1</script>', { 'content-security-policy': "require-trusted-types-for 'script'" });
  if (host === 'site.test') return html(PAGE);
  if (host === 'player.test') return html('<script>window.r = typeof playerAds === "undefined" ? "ausente" : playerAds</script>player');
  if (q.url.endsWith('.js')) { r.writeHead(200, { 'content-type': 'text/javascript' }); return r.end(`window['js_${host}'] = 1`); }
  return html(`<title>${host}</title>${host}`);
});
await new Promise((r) => server.listen(web, '127.0.0.1', r));

// ---------------------------------------------------------------- Pluma de teste
const data = fs.mkdtempSync(path.join(os.tmpdir(), 'pluma-e2e-'));
fs.mkdirSync(path.join(data, 'shield'));
const ids = ['easylist', 'ubo-filters', 'ubo-quick', 'ubo-unbreak', 'peter-lowe', 'easyprivacy', 'ubo-privacy', 'ubo-badware', 'adguard-ptes', 'easylist-portuguese'];
for (const id of ids) fs.writeFileSync(path.join(data, 'shield', id + '.txt'), id === 'ubo-filters' ? RULES : id === 'peter-lowe' ? '127.0.0.1 hosts-ad.test\n' : '! vazia\n');
fs.writeFileSync(path.join(data, 'history.json'), JSON.stringify({ entries: [
  { url: 'http://videos.test/watch?v=1', title: 'Um vídeo qualquer - Videos', last_visit: Math.floor(Date.now() / 1000), visits: 5 },
  { url: 'http://outro.test/x', title: 'x', last_visit: Math.floor(Date.now() / 1000), visits: 1 }] }));
const env = { ...process.env, PLUMA_OFFSCREEN: "1", PLUMA_DATA_DIR: data, PLUMA_BROWSER_ARGS: `--remote-debugging-port=${port} --host-resolver-rules="MAP *.test 127.0.0.1:${web}"` };
const app = spawn(exe, [], { env, stdio: 'ignore' });

const targets = async () => { try { return await (await fetch(`http://127.0.0.1:${port}/json`)).json(); } catch (_) { return []; } };
async function connect(pred, what, ms = 20000) {
  const end = Date.now() + ms;
  for (;;) {
    const t = (await targets()).find((x) => ['page', 'iframe'].includes(x.type) && pred(x));
    if (t) {
      const ws = new WebSocket(t.webSocketDebuggerUrl);
      await new Promise((r, j) => { ws.addEventListener('open', r); ws.addEventListener('error', j); });
      let id = 0; const pending = new Map();
      ws.addEventListener('message', (m) => { const x = JSON.parse(m.data); if (pending.has(x.id)) { pending.get(x.id)(x); pending.delete(x.id); } });
      const send = (method, params = {}) => Promise.race([new Promise((r) => { const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); }), sleep(8000).then(() => { throw new Error(`sem resposta: ${method} ${String(params.expression || '').slice(0, 120)}`); })]);
      const ev = async (expression) => { const r = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }); if (r.result?.exceptionDetails) throw new Error(JSON.stringify(r.result.exceptionDetails.exception?.description || r.result.exceptionDetails)); return r.result?.result?.value; };
      const click = async (sel) => {
        const p = await ev(`(() => { const n = document.querySelector(${JSON.stringify(sel)}); n.scrollIntoView({block:'center'}); const r = n.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
        for (const type of ['mouseMoved', 'mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x: p[0], y: p[1], button: type === 'mouseMoved' ? 'none' : 'left', clickCount: 1 });
      };
      return { send, ev, click, close: () => ws.close() };
    }
    if (Date.now() > end) throw new Error('alvo não encontrado: ' + what);
    await sleep(150);
  }
}
async function until(fn, ms = 12000) { const end = Date.now() + ms; for (;;) { let v; try { v = await fn(); } catch (_) {} if (v) return v; if (Date.now() > end) return null; await sleep(120); } }

try {
  const ui = await connect((t) => t.title === 'Pluma' && t.url.startsWith('data:'), 'interface');
  const go = (url) => ui.ev(`post('navigate',{text:${JSON.stringify(url)}}); 1`);
  await until(() => ui.ev('S.workspaces.length > 0'));
  check(await ui.ev('S.askDefault === false'), 'não pergunta sobre navegador padrão em cima das boas-vindas');
  await ui.ev("document.querySelector('#welcome-ok').click(); 1");
  // Se o Pluma já é o padrão neste Windows, a pergunta não deve aparecer.
  const already = await until(() => ui.ev("SET.isDefault === undefined ? null : [SET.isDefault]"));
  if (already?.[0]) check(await ui.ev("!S.askDefault && document.querySelector('#prompt').hidden"), 'já é o navegador padrão: não pergunta');
  else check(await until(() => ui.ev("S.askDefault && !document.querySelector('#prompt').hidden")), 'pergunta se quer ser o navegador padrão');
  if (process.env.PLUMA_SHOT) await sleep(Number(process.env.PLUMA_SHOT));
  const tiles = await until(async () => { const t = await ui.ev("[...document.querySelectorAll('#ntp-sites .site')].map(b => [b.querySelector('.name').textContent, b.title.split('\\n')[1]])"); return t.length ? t : null; });
  check(tiles?.[0]?.[0] === 'Videos' && tiles[0][1] === 'videos.test', 'atalho mostra o nome do site e leva à página inicial', JSON.stringify(tiles));
  if (!already?.[0]) await ui.ev("[...document.querySelectorAll('#prompt button')].find(b => b.textContent === T.notNow).click(); 1");
  if (!already?.[0]) check(await until(() => ui.ev("document.querySelector('#prompt').hidden")), '"Agora não" fecha a pergunta');
  check(await until(() => ui.ev('SET.shieldUpdated > 0 && !SET.shieldBusy')), 'listas compiladas');

  // ---- neutralizadores: têm de rodar antes do primeiro script da página, sempre
  await go('http://site.test/');
  let page = await connect((t) => t.url === 'http://site.test/', 'página de teste');
  await until(() => page.ev('document.readyState === "complete" && typeof r4 === "object"'));
  const r = await page.ev('({ r1, r2, r4, r5, r6: window.r6 || null, r7: JSON.stringify(r7) })');
  check(r.r1 === false, 'set: valor trocado antes do primeiro script', JSON.stringify(r));
  check(r.r2 === 'abortou', 'aopr: script de anúncio interrompido', r.r2);
  check(!('ads' in r.r4) && r.r4.ok === 2, 'json-prune: anúncio tirado do JSON');
  check(r.r7 === '[null,null,false,3]', 'várias regras no mesmo objeto valem juntas (caso do YouTube)', r.r7);
  check(r.r5 === 'pluma', 'trusted-set aceito em lista confiável', String(r.r5));
  check(r.r6 === null, 'rmnt: script esvaziado antes de rodar', String(r.r6));
  await page.ev("location.href = 'http://site.test/tt'; 1");
  check(await until(() => page.ev('window.depois === 1')) && await page.ev('window.antes === 1 && !window.r6'), 'rmnt: esvazia também com Trusted Types (YouTube)', String(await page.ev('window.r6')));
  await page.ev("location.href = 'http://site.test/'; 1");
  await until(() => page.ev('location.pathname === "/" && document.readyState === "complete" && typeof r4 === "object"'));
  await sleep(200);
  check(await page.ev('r3') === 0, 'nostif: timer de anúncio anulado');
  let ok = 0;
  for (let i = 0; i < 40; i++) {
    // Passa por outro host no meio: o script da página anterior não pode mascarar um atraso.
    await page.ev(`location.href = 'http://amigo.test/?m=${i}'; 1`);
    await until(() => page.ev(`location.search === '?m=${i}' && document.readyState === 'complete'`), 5000);
    await page.ev(`location.href = 'http://site.test/?n=${i}'; 1`);
    const v = await until(() => page.ev(`location.search === '?n=${i}' && document.readyState === 'complete' ? { a: r1 } : null`), 5000);
    if (v?.a === false) ok++;
  }
  check(ok === 40, 'sem corrida: funcionou em 40 de 40 navegações', `${ok}/40`);

  // ---- cosmética
  const shown = (p, sel) => p.ev(`(() => { const n = document.querySelector(${JSON.stringify(sel)}); return !!n && getComputedStyle(n).display !== 'none'; })()`);
  check(!(await shown(page, '.banner')), 'banner específico do site escondido');
  check(!(await shown(page, '#p1')) && await shown(page, '#p2'), ':has-text esconde só o patrocinado');
  check(!(await shown(page, '#avo')), ':upward esconde o bloco de cima');
  await page.ev(`document.body.insertAdjacentHTML('beforeend', '<div class="anuncio-generico" id="g1">anúncio tardio</div>'); 1`);
  check(await until(async () => !(await shown(page, '#g1'))), 'regra genérica alcança anúncio inserido depois');
  await go('http://site.test/csp');
  await until(() => page.ev("location.pathname === '/csp' && document.readyState === 'complete'"));
  check(!(await shown(page, '.banner')), 'funciona em página com CSP que proíbe estilos');

  // ---- rede
  check(!hits.some((h) => h.startsWith('ads.test')), 'nada foi pedido ao servidor de anúncios', hits.filter((h) => h.startsWith('ads.test')).join());
  check(await page.ev('typeof googletag === "object" && typeof googletag.pubads === "function"'), 'script de anúncio trocado por substituto inofensivo');
  check(await page.ev("!window['js_outro.test'] && window['js_cdn.test'] === 1"), 'denyallow: barra terceiros, mantém a CDN');
  check(await until(async () => !(await shown(page, '#adframe')) && !(await shown(page, '#adimg'))), 'espaço do anúncio é recolhido');
  const player = await connect((t) => t.url.startsWith('http://player.test'), 'iframe do player').catch(() => null);
  const inFrame = player ? await player.ev('r') : 'sem alvo';
  check(inFrame === false, 'neutralizador roda dentro do iframe do player', String(inFrame));

  // ---- pop-ups
  const tabs = () => ui.ev('S.tabs.length');
  const before = await tabs();
  const tryPopup = async (modo, sel) => { await page.ev(`modo = '${modo}'; window.aberta = 'nada'; 1`); await page.click(sel); await sleep(900); return tabs(); };
  check(await tryPopup('carona', '#vazio') === before, 'clique no vazio não abre anúncio');
  check(await tryPopup('regra', '#login') === before, 'pop-up de servidor de anúncio é barrado mesmo num botão');
  await page.ev("document.querySelector('#capa').style.display = 'block'; 1");
  check(await tryPopup('carona', '#capa') === before, 'camada invisível por cima da página não abre anúncio');
  await page.ev("document.querySelector('#capa').style.display = 'none'; 1");
  await page.ev("setTimeout(() => window.open('http://sozinho.test/'), 10); 1"); await sleep(700);
  check(await tabs() === before, 'janela aberta sem clique é barrada');
  check(await ui.ev("S.shield.popups.length >= 3 && !document.querySelector('#btn-popup').hidden"), 'botão de pop-ups bloqueados aparece', JSON.stringify(await ui.ev('S.shield.popups')));
  await tryPopup('', '#login');
  check(await until(async () => (await tabs()) === before + 1), 'botão "Entrar" do site continua abrindo a janela dele');
  await ui.ev("post('close', { id: S.activeTab }); 1"); await sleep(500);
  await tryPopup('dupla', '#login');
  check(await tabs() <= before + 1, 'um clique abre no máximo uma janela', String(await tabs()));
  if (await tabs() > before) { await ui.ev("post('close', { id: S.activeTab }); 1"); await sleep(500); }

  // ---- página perigosa
  await go('http://golpe.test/'); await sleep(600);
  check(await ui.ev("document.querySelector('#prompt').classList.contains('danger')") && !hits.some((h) => h.startsWith('golpe.test')), 'site perigoso é barrado antes de abrir', JSON.stringify([await ui.ev("[document.querySelector('#prompt').className, dangerUrl, S.url, S.tabs.map(t=>t.url)]"), hits.filter((h) => h.startsWith('golpe'))]));
  await ui.ev("[...document.querySelectorAll('#prompt button')].find(b => b.textContent === T.openAnyway).click(); 1");
  check(await until(async () => hits.some((h) => h.startsWith('golpe.test'))), '"Abrir mesmo assim" funciona');
  await until(() => ui.ev("S.url.includes('golpe.test')"));
  await ui.ev("post('close', { id: S.activeTab }); 1"); await sleep(400);

  // ---- bloquear elemento
  await go('http://site.test/lixo');
  await until(() => page.ev("location.pathname === '/lixo' && document.readyState === 'complete'"));
  await page.ev("chrome.webview.postMessage({ pluma: 'hide-element', selector: 'body' }); 1"); await sleep(300);
  check(await ui.ev('SET.hiddenElements.length === 0'), 'a página não consegue forjar "bloquear elemento"');
  await ui.ev("post('pick_element'); 1"); await sleep(400);
  await page.click('#lixo'); await sleep(200);
  await page.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r' });
  await page.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13 });
  check(await until(() => ui.ev("SET.hiddenElements.some(h => h.site === 'site.test')")), 'elemento escolhido é guardado');
  await page.ev('location.reload(); 1'); await sleep(800);
  check(!(await shown(page, '#lixo')) && await shown(page, '#vazio'), 'continua escondido depois de recarregar');

  // ---- desligar no site
  await ui.ev("post('shield_site'); 1"); await sleep(1200);
  await until(() => page.ev("document.readyState === 'complete'"));
  check(await page.ev("r1 === 'ausente'") && await shown(page, '.banner'), 'desligar no site desliga tudo nele');

  // ---- segunda execução entrega o link à janela aberta
  const second = spawn(exe, ['http://amigo.test/vindo-de-fora'], { env, stdio: 'ignore' });
  const code = await Promise.race([new Promise((r) => second.on('exit', r)), sleep(8000).then(() => 'não saiu')]);
  check(code === 0 && await until(() => ui.ev("S.tabs.some(t => t.url.includes('vindo-de-fora'))")), 'link de outro programa abre na janela que já existe', String(code));
} catch (e) {
  console.log('✘ erro no teste:', e.message); failures++;
} finally {
  app.kill(); server.close(); await sleep(1500);
  try { fs.rmSync(data, { recursive: true, force: true }); } catch (_) {}
}
console.log(failures ? `\n${failures} falha(s)` : '\nTodos os testes do bloqueador passaram');
process.exit(failures ? 1 : 0);
