// Testa a rede de segurança do YouTube (`plumaYoutube`) sem internet, com página e relógio de mentira.
// Uso: node scripts/test-youtube-net.mjs
// O defeito que ela já causou: contar os recomeços normais do player como vídeo travado e desligar
// o bloqueador na aba por 10 minutos.
import fs from 'node:fs'; import vm from 'node:vm';
const src = fs.readFileSync(process.argv[2] || new URL('../crates/shield/resources/scriptlets.js', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const block = (n) => src.split(`/// ${n}\n`)[1]?.split('\n/// ')[0] || '';
const code = ['lib.fn', 'video-id.fn', 'gentle.fn', 'pluma-youtube.js'].map(block).join('\n');
let bad = 0; const check = (ok, m, x = '') => { console.log(ok ? '✔' : '✘', m, ok ? '' : '→ ' + x); if (!ok) bad++ };

/// Uma aba: guarda o sessionStorage entre recargas, como a de verdade.
function tab() {
  const store = new Map(); let page, reloads = 0;
  const T = { get reloads() { return reloads }, get signals() { return page.signals }, get player() { return page }, now: Date.parse('2026-12-23T20:00:00Z') };
  T.load = (url) => {
    const u = new URL(url), on = {}, timers = [];
    page = { state: -1, t: 0, res: '0x0', ad: false, muted: false, visible: true, signals: 0, duration: 600, rules: true, clicks: 0 };
    const me = page;
    const video = { get currentTime() { return me.t }, set currentTime(v) { me.t = v }, get duration() { return me.duration }, get muted() { return me.muted }, set muted(v) { me.muted = v } };
    const player = { id: 'movie_player', classList: { contains: (c) => c === 'ad-showing' && me.ad }, querySelector: (s) => s === 'video' ? video : null, getPlayerState: () => me.state, getStatsForNerds: () => ({ resolution: me.res, buffer_health_seconds: me.res === '0x0' ? '0.00 s' : '20.00 s' }) };
    const location = { get href() { return u.href }, get search() { return u.search }, get hostname() { return u.hostname }, get pathname() { return u.pathname }, reload() { reloads++; T.load(u.href) } };
    const NativeMap = Map; class SpyMap extends NativeMap { has(k) { if (k === 'onSnackbarMessage') me.signals++; return super.has(k) } }
    const w = { URLSearchParams, URL, Math, JSON, Number, String, Object, Reflect, Proxy, WeakMap, WeakSet, Set, Array, RegExp, Error, ReferenceError, isFinite, Map: SpyMap, Function, Promise, console, location,
      Date: class extends Date { static now() { return T.now } }, sessionStorage: { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, String(v)) },
      MutationObserver: class { observe() {} disconnect() {} }, setTimeout() { return 0 }, setInterval: (f, ms) => timers.push({ f, ms, next: T.now + ms }), addEventListener() {},
      document: { get visibilityState() { return me.visible ? 'visible' : 'hidden' }, documentElement: { appendChild() {} }, createElement: () => ({ remove() {} }), addEventListener: (n, f) => (on[n] ||= []).push(f), getElementById: (id) => id === 'movie_player' ? player : null, querySelectorAll: () => [player], querySelector: () => player } };
    w.window = w; vm.createContext(w); vm.runInContext(code + ';try{plumaLib();window.rules=true}catch(e){window.rules=false}plumaYoutube();', w);
    me.rules = w.rules; me.go = (next) => { u.href = new URL(next, u.href).href };
    me.emptied = (n = 1, inside = true) => { for (let i = 0; i < n; i++) for (const f of on.emptied || []) f({ target: { closest: (s) => (inside && s === '#movie_player') || s === '.html5-video-player' ? player : null } }) };
    me.run = (secs, playing) => { const end = T.now + secs * 1000; while (T.now < end && page === me) { T.now += 100; if (playing) me.t += 0.1; for (const x of timers) if (T.now >= x.next && page === me) { x.next += x.ms; x.f() } } };
  };
  return T;
}
const yt = (id) => `https://www.youtube.com/watch?v=${id}`;

{ // Uma pessoa passando por vários vídeos: 3 recargas das regras em cada um, poucos segundos cada.
  const t = tab(); t.load('https://www.youtube.com/results?search_query=x');
  for (let i = 0; i < 12; i++) {
    const p = t.player; p.go(`/watch?v=video${String(i).padStart(6, '0')}`); p.t = 0; p.res = '0x0'; p.state = 3;
    p.run(0.5); p.emptied(2); p.run(0.4); p.emptied(2); p.run(0.4); p.emptied(2); p.res = '1280x720'; p.state = 1; p.run(1.4, true);
  }
  check(t.reloads === 0 && t.player.rules, 'trocar de vídeo 12 vezes seguidas não desliga as regras', `${t.reloads} recargas, regras ${t.player.rules}`);
}
{ // Prévias ao passar o mouse: outro player, não contam.
  const t = tab(); t.load(yt('aaaaaa')); const p = t.player; p.state = 3; p.res = '1280x720'; for (let i = 0; i < 40; i++) { p.emptied(1, false); p.run(0.3); }
  check(t.reloads === 0, 'prévias ao passar o mouse não contam', t.reloads);
}
{ // Vídeo que demora mas começa: só o aviso, uma vez.
  const t = tab(); t.load(yt('bbbbbb')); const p = t.player; p.state = 3; p.run(9);
  check(p.signals === 1 && t.reloads === 0, 'parado em 0:00: avisa as regras uma vez', `${p.signals} avisos, ${t.reloads} recargas`);
  p.res = '1280x720'; p.state = 1; p.run(5, true); p.state = 3; p.run(60);
  check(t.reloads === 0, 'travou no meio (internet): não é com o bloqueador', t.reloads);
}
{ // Aba atrás ou vídeo pausado não contam.
  const t = tab(); t.load(yt('cccccc')); const p = t.player; p.state = 3; p.visible = false; p.run(120); p.visible = true; p.state = 2; p.run(120);
  check(t.reloads === 0 && p.signals === 0, 'aba atrás ou pausado não conta', `${t.reloads} ${p.signals}`);
}
{ // Travado de verdade: modo suave só nesse vídeo, e as regras voltam no próximo.
  const t = tab(); t.load(yt('dddddd')); t.player.state = 3; t.player.run(40);
  check(t.reloads === 1 && t.player.rules === false, 'vídeo que nunca sai do lugar: recarrega sem as regras, uma vez', `${t.reloads} ${t.player.rules}`);
  t.player.state = 3; t.player.run(60); check(t.reloads === 1, 'não fica recarregando', t.reloads);
  t.player.go('/watch?v=eeeeee'); t.player.run(1); check(t.reloads === 2 && t.player.rules === true, 'no vídeo seguinte as regras voltam', `${t.reloads} ${t.player.rules}`);
  const u = tab(); u.load(yt('ffffff')); u.player.state = 3; u.player.run(40); u.load(yt('gggggg')); check(u.player.rules === true, 'outro vídeo na mesma aba, aberto pelo endereço: com regras');
}
{ // Anúncio que escapou: silencia, vai para o fim e devolve o som.
  const t = tab(); t.load(yt('hhhhhh')); const p = t.player; p.state = 1; p.res = '1280x720'; p.ad = true; p.duration = 15; p.run(0.5);
  check(p.muted && p.t > 14.5, 'anúncio que escapou: sem som e pulado', `${p.muted} ${p.t}`); p.ad = false; p.t = 0; p.run(0.5); check(!p.muted, 'e o som volta no vídeo');
}
console.log(bad ? `${bad} falha(s)` : 'tudo certo'); process.exit(bad ? 1 : 0);
