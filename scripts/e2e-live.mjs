// Aba em sessão ao vivo não pode congelar nem dormir quando se troca de aba (fora da tela, sem internet).
// Uso: node scripts/e2e-live.mjs <pluma.exe> [pasta] [porta]     60x mais rápido: congela em 3 s ou menos.
import { spawn } from 'node:child_process'; import http from 'node:http'; import fs from 'node:fs'; import crypto from 'node:crypto';
const exe = process.argv[2], data = process.argv[3] || (process.env.TEMP + '/pluma-e2e-live'), port = Number(process.argv[4] || 9478), web = port + 40; const sleep = (ms) => new Promise(r => setTimeout(r, ms));
let bad = 0; const check = (c, m, x = '') => { console.log(`${c ? '✔' : '✘'} ${m}${c ? '' : '  → ' + x}`); if (!c) bad++ };
const JS = {
  conexao: `const w=new WebSocket('ws://127.0.0.1:${web}/s');w.onclose=()=>window.caiu=1;w.onopen=()=>{window.ok=1;setInterval(()=>w.send('oi'),500)}`,
  chamada: `const a=new RTCPeerConnection(),b=new RTCPeerConnection();window.pcs=[a,b];a.onicecandidate=e=>b.addIceCandidate(e.candidate);b.onicecandidate=e=>a.addIceCandidate(e.candidate);const d=a.createDataChannel('x');d.onopen=()=>{window.ok=1};(async()=>{await a.setLocalDescription(await a.createOffer());await b.setRemoteDescription(a.localDescription);await b.setLocalDescription(await b.createAnswer());await a.setRemoteDescription(b.localDescription)})()`,
  microfone: `window.ir=()=>navigator.mediaDevices.getUserMedia({audio:true}).then(s=>{window.s=s;window.ok=1},e=>window.erro=e.name)`,
  tela: `window.ir=()=>navigator.mediaDevices.getDisplayMedia({video:true}).then(s=>{window.s=s;window.ok=1},e=>window.erro=e.name)`,
  parada: `window.ok=1`,
};
let sinais = 0, abertas = 0;
const srv = http.createServer((q, r) => { const n = q.url.slice(1).split('?')[0]; if (q.url.startsWith('/bate')) { bate[n.slice(5)] = Date.now(); r.writeHead(204); return r.end() } r.writeHead(200, { 'content-type': 'text/html' }); r.end(JS[n] ? `<title>${n}</title><script>setInterval(()=>fetch('/bate-${n}'),1000);${JS[n]}</script>${n}` : 'x') });
const bate = {};
srv.on('upgrade', (q, s) => { s.write('HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ' + crypto.createHash('sha1').update(q.headers['sec-websocket-key'] + '258EAFA5-E914-47DA-95CA-C5AB0DC85B11').digest('base64') + '\r\n\r\n'); abertas++;
  // Como um servidor de verdade: 5 s sem sinal e a sessão cai.
  let last = Date.now(); const t = setInterval(() => { if (Date.now() - last > 5000) s.destroy() }, 500); s.on('data', () => { last = Date.now(); sinais++ }); s.on('close', () => { abertas--; clearInterval(t) }); s.on('error', () => {}) });
await new Promise(r => srv.listen(web, '127.0.0.1', r)); fs.rmSync(data, { recursive: true, force: true }); fs.mkdirSync(data, { recursive: true });
const app = spawn(exe, [], { windowsHide: true, stdio: 'ignore', env: { ...process.env, PLUMA_OFFSCREEN: '1', PLUMA_DATA_DIR: data, PLUMA_POLICY_SPEED: '60', PLUMA_BROWSER_ARGS: `--remote-debugging-port=${port} --mute-audio --use-fake-ui-for-media-stream --use-fake-device-for-media-stream` } });
const conn = async (pred, ms = 15000) => { const end = Date.now() + ms; for (;;) { let l = []; try { l = await (await fetch(`http://127.0.0.1:${port}/json`)).json() } catch {} const t = l.find(x => x.type === 'page' && pred(x)); if (t) { const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise(r => ws.onopen = r); let id = 0; const p = new Map(); ws.onmessage = m => { const x = JSON.parse(m.data); p.get(x.id)?.(x); p.delete(x.id) };
  return { ws, ev: (e) => Promise.race([new Promise(r => { const i = ++id; p.set(i, x => r(x.result?.result?.value)); ws.send(JSON.stringify({ id: i, method: 'Runtime.evaluate', params: { expression: e, awaitPromise: true, returnByValue: true, userGesture: true } })) }), sleep(4000)]) } } if (Date.now() > end) throw Error('página não abriu'); await sleep(150) } };
try {
  const ui = await conn(t => t.url.startsWith('data:text/html')); for (let i = 0; i < 80 && !(await ui.ev("typeof S!=='undefined'&&S.workspaces.length>0")); i++) await sleep(150);
  await ui.ev("S.firstRun&&document.querySelector('#welcome-ok').click();1"); await sleep(300); const ids = {};
  for (const n of Object.keys(JS)) { await ui.ev(`post('new_tab');1`); await sleep(450); await ui.ev(`post('navigate',{text:'http://127.0.0.1:${web}/${n}'});1`);
    const p = await conn(t => t.url.endsWith('/' + n)); for (let i = 0; i < 20 && !(await p.ev("document.readyState==='complete'")); i++) await sleep(100);
    // A permissão já dada antes não gera pedido novo: é o caso difícil.
    await p.ev('window.ir&&ir();1'); let ok; for (let i = 0; i < 25 && !(ok = await p.ev('window.ok||window.erro')); i++) await sleep(150);
    if (ok !== 1) check(false, `preparo de ${n}`, ok); ids[n] = await ui.ev('S.activeTab'); p.ws.close() }
  await ui.ev("post('new_tab');1"); await sleep(15000); const st = {}; for (const n in ids) st[n] = await ui.ev(`tabById(${ids[n]}).state`);
  const viva = (n) => Date.now() - (bate[n] || 0) < 2500;
  check(abertas === 1, 'conexão direta continua aberta depois da troca de aba', `${st.conexao}, sessões abertas: ${abertas}, sinais: ${sinais}`);
  for (const [n, m] of [['conexao', 'aba com conexão direta'], ['chamada', 'aba em chamada'], ['microfone', 'aba usando o microfone'], ['tela', 'aba apresentando a tela']]) check(st[n] === 'background' && viva(n), `${m} continua viva`, `${st[n]}, respondendo: ${viva(n)}`);
  check(['frozen', 'discarded'].includes(st.parada), 'aba parada ainda economiza memória', st.parada);
  if (!bad) { // acabou a apresentação: volta a economizar
    const p = await conn(t => t.url.endsWith('/tela')); await p.ev('s.getTracks().forEach(t=>t.stop());1'); p.ws.close(); await sleep(14000); const e = await ui.ev(`tabById(${ids.tela}).state`); check(['frozen', 'discarded'].includes(e), 'terminada a apresentação, a aba volta a economizar', e) }
} catch (e) { check(false, 'teste interrompido', e.stack) }
app.kill(); srv.close(); console.log(bad ? bad + ' falha(s)' : 'Ao vivo: tudo certo'); setTimeout(() => process.exit(bad ? 1 : 0), 300);
