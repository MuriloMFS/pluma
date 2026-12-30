// Uso: node cdp.mjs <filtro-de-url-ou-titulo> "<expressão JS>"
// Avalia a expressão no alvo (página) cujo título/URL contém o filtro.
// Porta: PLUMA_CDP_PORT (padrão 9222) — o Pluma precisa ter sido aberto com
// PLUMA_BROWSER_ARGS=--remote-debugging-port=<porta>.
const port = process.env.PLUMA_CDP_PORT || '9222';
const [filter, expr] = process.argv.slice(2);
const targets = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
const t = targets.find((x) => x.type === 'page' && (x.title.includes(filter) || x.url.includes(filter)));
if (!t) { console.log('alvo não encontrado; alvos:', targets.map((x) => `${x.title} | ${x.url.slice(0, 60)}`)); process.exit(1); }
const ws = new WebSocket(t.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener('open', r));
ws.send(JSON.stringify({ id: 1, method: 'Runtime.evaluate', params: { expression: expr, awaitPromise: true, returnByValue: true, userGesture: true } }));
ws.addEventListener('message', (m) => {
  const msg = JSON.parse(m.data);
  if (msg.id === 1) {
    const r = msg.result;
    console.log(JSON.stringify(r.exceptionDetails ? r.exceptionDetails : r.result.value, null, 1));
    ws.close();
  }
});
