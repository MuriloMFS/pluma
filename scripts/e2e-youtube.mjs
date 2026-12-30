// Bloqueador no YouTube, como uma pessoa usa: pesquisa, clica num vídeo, volta, clica no próximo
// (fora da tela, sem som, sem conta; usa a internet e só vídeos da última semana).
// Uso: node scripts/e2e-youtube.mjs <pluma.exe> <pasta> <porta> <pesquisa> [vídeos] [segundos por vídeo]
// SHIELD=<pasta shield pronta> evita baixar as listas de novo. NOSHIELD=1 desliga o bloqueador. TL=1 mostra a linha do tempo.
// ABAS=1 abre os vídeos em abas atrás (botão do meio) e depois visita uma a uma.
// CADEIA=1 segue pelos vídeos relacionados em vez de voltar. SALTOS=1 pula para o meio do vídeo três vezes (anúncios do meio).
import { spawn } from 'node:child_process'; import fs from 'node:fs';
const [exe, data, port, query = 'notícias', count = '4', secs = '12'] = process.argv.slice(2); const sleep = (ms) => new Promise(r => setTimeout(r, ms));
fs.rmSync(data, { recursive: true, force: true }); fs.mkdirSync(data, { recursive: true });
if (process.env.SHIELD) fs.cpSync(process.env.SHIELD, data + '/shield', { recursive: true, preserveTimestamps: true });
const app = spawn(exe, [], { windowsHide: true, env: { ...process.env, PLUMA_OFFSCREEN: '1', PLUMA_DATA_DIR: data, PLUMA_BROWSER_ARGS: `--remote-debugging-port=${port} --mute-audio` }, stdio: 'ignore' });
const targets = async () => { try { return await (await fetch(`http://127.0.0.1:${port}/json`)).json() } catch { return [] } };
export async function conn(pred, ms = 20000) { const end = Date.now() + ms; for (;;) { const t = (await targets()).find(x => x.type === 'page' && pred(x)); if (t) { const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise(r => ws.addEventListener('open', r)); let id = 0; const p = new Map(), evs = []; ws.addEventListener('message', m => { const x = JSON.parse(m.data); if (p.has(x.id)) { p.get(x.id)(x); p.delete(x.id) } else if (x.method) evs.push(x) }); const send = (method, params = {}) => Promise.race([new Promise(r => { const i = ++id; p.set(i, r); ws.send(JSON.stringify({ id: i, method, params })) }), sleep(6000)]); return { evs, send, ev: async e => (await send('Runtime.evaluate', { expression: e, awaitPromise: true, returnByValue: true }))?.result?.result?.value, close: () => ws.close() } } if (Date.now() > end) return null; await sleep(200) } }
const PROBE = `(()=>{const m=document.querySelector('#movie_player'),v=m&&m.querySelector('video');if(!m)return{none:1,url:location.href};
 const pr=m.getPlayerResponse?.()||{},st=m.getStatsForNerds?.()||{};
 const txt=(s)=>[...document.querySelectorAll(s)].filter(e=>e.offsetParent!==null).map(e=>e.innerText.trim()).filter(Boolean).join(' | ').slice(0,140);
 return{id:pr.videoDetails?.videoId,t:v?.currentTime??-1,paused:v?.paused,st:m.getPlayerState?.(),ad:m.classList.contains('ad-showing')||m.classList.contains('ad-interrupting'),
  ads:['adPlacements','adSlots','playerAds'].filter(k=>pr[k]?.length).join('+'),play:pr.playabilityStatus?.status,reason:(pr.playabilityStatus?.reason||'').slice(0,90),
  enf:!!document.querySelector('ytd-enforcement-message-view-model'),aux:Object.keys(pr.auxiliaryUi?.messageRenderers||{}).join('+')+(JSON.stringify(pr).includes('nforcementMessage')?'!ENF':''),ua:(window.ytcfg?.data_?.INNERTUBE_CONTEXT?.client?.userAgent||'').match(/; (channel|oaeb|eafg|yaf4)/)?.[1]||'-',
  h:st.buffer_health_seconds,res:st.resolution,dbg:(st.debug_info||'').slice(0,40),toast:txt('#toast,tp-yt-paper-toast,snackbar-container,yt-snackbar-container'),
  promo:txt('ytd-ad-slot-renderer,ytd-in-feed-ad-layout-renderer,ytd-companion-slot-renderer,.ytp-ad-overlay-container,.ytp-suggested-action'),err:txt('.ytp-error,#error-screen')}})()`;
let bad = 0;
try {
  const ui = await conn(t => t.title === 'Pluma' && t.url.startsWith('data:'));
  for (let i = 0; i < 80 && !(await ui.ev('S.workspaces.length>0')); i++) await sleep(200);
  await ui.ev("S.firstRun&&document.querySelector('#welcome-ok').click();1");
  for (let i = 0; i < 120; i++) { if (await ui.ev("SET.shieldUpdated>0&&!SET.shieldBusy")) break; await sleep(300) }
  if (process.env.NOSHIELD) { await ui.ev("S.shield.enabled&&post('shield_global');1"); await sleep(800); }
  // Esta semana, os mais vistos primeiro (os que mais têm anúncio).
  await ui.ev(`post('navigate',{text:'https://www.youtube.com/results?search_query='+encodeURIComponent(${JSON.stringify(query)})+'&sp=CAMSAggD'});1`);
  const p = await conn(t => t.url.includes('youtube.com/results'));
  let page = p;
  const click = async (x, y, button = 'left') => { for (const type of ['mouseMoved', 'mousePressed', 'mouseReleased']) await p.send('Input.dispatchMouseEvent', { type, x, y, button: type === 'mouseMoved' ? 'none' : button, buttons: type === 'mousePressed' ? (button === 'middle' ? 4 : 1) : 0, clickCount: 1 }) };
  const LIST = `[...new Set([...document.querySelectorAll('ytd-video-renderer a#video-title, yt-lockup-view-model a[href^="/watch"]')].filter(a=>a.offsetParent&&!/AO VIVO|LIVE/i.test(a.closest('ytd-video-renderer,yt-lockup-view-model')?.innerText||'')).map(a=>new URL(a.href).searchParams.get('v')))].filter(Boolean)`;
  let ids = []; for (let i = 0; i < 40 && ids.length < 3; i++) { await sleep(400); ids = await p.ev(LIST) || [] }
  console.log(`"${query}": ${ids.length} vídeos da semana; bloqueador ${await ui.ev('S.shield.enabled') ? 'ligado' : 'DESLIGADO'}`);
  const tabs = !!process.env.ABAS, chain = !!process.env.CADEIA, queue = ids.slice(0, chain ? 1 : Number(count)), done = new Set();
  // Relacionados desta semana ("há 5 horas", "há 3 dias").
  const RELATED = `[...document.querySelectorAll('yt-lockup-view-model, ytd-compact-video-renderer')].filter(e=>e.getClientRects().length&&/(há|ha)\\s+\\d+\\s+(segundo|minuto|hora|dia)|\\d+\\s*(s|m|min|h|d|second|minute|hour|day)s?\\s+ago/i.test(e.innerText)&&!/AO VIVO|LIVE/i.test(e.innerText)).map(e=>e.querySelector('a[href^="/watch"]')).filter(Boolean).map(a=>new URL(a.href).searchParams.get('v')).filter(Boolean)`;
  const AT = (v) => `(()=>{const a=[...document.querySelectorAll('a#video-title,a[href^="/watch"]')].find(a=>a.href.includes('${v}')&&a.getClientRects().length);if(!a)return null;a.scrollIntoView({block:'center'});const r=a.getBoundingClientRect();return[r.left+Math.min(40,r.width/2),r.top+r.height/2]})()`;
  if (tabs) for (const v of queue) { const at = await p.ev(AT(v)); await sleep(150); if (at) await click(at[0], at[1], 'middle'); await sleep(700) }
  for (let v; (v = queue.shift()); ) {
    done.add(v);
    if (tabs) {
      const id = await ui.ev(`S.tabs.find(t=>t.url.includes('${v}'))?.id`); if (!id) { console.log(v, 'aba não achada'); bad++; continue }
      await ui.ev(`post('activate',{id:${id}});1`); page = await conn(t => t.url.includes(v), 6000); if (!page) { console.log(v, 'página não achada'); bad++; continue }
    }
    if (!tabs) {
      const at = await p.ev(AT(v));
      if (!at) { console.log(v, 'link não achado'); continue }
      await sleep(150); await click(at[0], at[1]);
    }
    const t0 = Date.now(); let first = null, ad = 0, n = 0, last = null, toasts = new Set(), reloads = 0, stuck = 0, prevT = -1, line = [];
    while (Date.now() - t0 < Number(secs) * 1000) {
      await sleep(400); const r = await page.ev(PROBE); if (!r || r.none || (r.id && r.id !== v)) continue;
      const s = ((Date.now() - t0) / 1000).toFixed(1); n++; if (r.ad) ad++; if (r.toast) toasts.add(r.toast);
      if (first === null && r.t > 0.2 && !r.ad) first = s; else if (first !== null && !r.ad && !r.paused && Math.abs(r.t - prevT) < 0.02) stuck++;
      if (last && r.t < last.t - 1) reloads++;
      prevT = r.t; last = r; line.push(`${s}s t=${r.t.toFixed(1)} st=${r.st}${r.ad ? ' AD' : ''} ua=${r.ua} ${r.res} ${r.h} ads=${r.ads || '-'} ${r.dbg}`);
    }
    let jumps = '';
    if (process.env.SALTOS && first !== null) for (const part of [0.3, 0.6, 0.85]) {
      const dur = await page.ev(`(()=>{const m=document.querySelector('#movie_player'),d=m.getDuration();if(d<480)return 0;m.seekTo(d*${part},true);m.playVideo();return d})()`); if (!dur) { jumps = ' | vídeo curto, sem saltos'; break }
      let went = null, adHere = 0; const j0 = Date.now(); while (Date.now() - j0 < 4500) { await sleep(300); const r = await page.ev(PROBE); if (!r) continue; n++; if (r.ad) { ad++; adHere++ } else if (went === null && r.st === 1 && r.t > dur * part + 0.3) went = ((Date.now() - j0) / 1000).toFixed(1) }
      jumps += `${jumps ? ',' : ' | saltos:'} ${Math.round(part * 100)}%${adHere ? ' ANÚNCIO' : ''} ${went ?? 'PAROU'}s`; if (went === null) bad++;
    }
    const ok = first !== null && Number(first) < 7 && !ad && !last?.enf && !last?.err; if (!ok) bad++;
    console.log(`${ok ? '✔' : '✘'} ${v} começou ${first ?? 'NUNCA'} s | anúncio ${ad}/${n} | parou ${stuck}x | recomeçou ${reloads}x | ua ${last?.ua} | na resposta: ${last?.ads || 'nenhum'} | ${last?.play} ${last?.reason} | aviso ${last?.enf}${last?.aux ? ' (na resposta: ' + last.aux + ')' : ''}${jumps}${last?.promo ? ' | PROMO: ' + last.promo : ''}${last?.err ? ' | ERRO: ' + last.err : ''}${toasts.size ? ' | toast: ' + [...toasts].join(' / ') : ''}`);
    if (process.env.TL || !ok) for (const l of line.filter((_, i) => i % 3 === 0)) console.log('     ' + l);
    if (tabs) { page.close(); continue }
    if (chain) {
      if (done.size >= Number(count)) break;
      let next = null; for (let i = 0; i < 15 && !next; i++) { next = (await p.ev(RELATED) || []).find((x) => !done.has(x)); if (!next) { await p.ev('scrollBy(0,500);1'); await sleep(400) } }
      if (next) queue.push(next); else console.log('sem relacionado desta semana; na lista:', await p.ev(`JSON.stringify([...document.querySelectorAll('yt-lockup-view-model')].filter(e=>e.getClientRects().length).slice(0,6).map(e=>e.innerText.replace(/\\s+/g,' ').slice(-60)))`)); continue;
    }
    await p.ev('history.back();1'); for (let i = 0; i < 20 && !(await p.ev("location.pathname==='/results'&&!!document.querySelector('ytd-video-renderer')")); i++) await sleep(200); await sleep(500);
  }
} catch (e) { console.log('erro', e.stack) } finally { app.kill(); await sleep(600); console.log(bad ? `${bad} com problema` : 'tudo certo'); process.exit(bad ? 1 : 0) }
