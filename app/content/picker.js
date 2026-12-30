// Pluma — "Bloquear elemento": o usuário aponta, confere a prévia e confirma.
(() => {
  if (window.__plumaPicker) return;
  window.__plumaPicker = true;
  const L = /*LABELS*/{};
  const host = document.createElement('div');
  host.style.cssText = 'all:initial!important;position:fixed!important;inset:0!important;z-index:2147483647!important;pointer-events:none!important;display:block!important';
  const root = host.attachShadow({ mode: 'closed' });
  root.innerHTML = `<style>
    .box{position:fixed;border:2px solid #5fa383;background:rgba(95,163,131,.22);border-radius:4px;pointer-events:none}
    .bar{position:fixed;left:50%;bottom:24px;transform:translateX(-50%);display:flex;gap:8px;align-items:center;background:#26272b;color:#eceae4;font:14px "Segoe UI",sans-serif;
      padding:10px 12px 10px 18px;border-radius:14px;box-shadow:0 8px 30px rgba(0,0,0,.45);pointer-events:auto;border:1px solid #3b3d42}
    button{all:unset;padding:7px 14px;border-radius:9px;background:#3a3c41;cursor:pointer;font:600 13px "Segoe UI",sans-serif;color:#eceae4}
    button:hover{background:#484a50} .ok{background:#2f6b53} .ok:hover{background:#387c61} button:focus-visible{outline:2px solid #eceae4}
    span{margin-right:8px} [hidden]{display:none}</style>
    <div class="box" hidden></div><div class="bar"><span></span><button class="up" hidden></button><button class="ok" hidden></button><button class="no"></button></div>`;
  const $ = (s) => root.querySelector(s), box = $('.box'), text = $('span'), up = $('.up'), ok = $('.ok'), no = $('.no');
  text.textContent = L.hint; up.textContent = L.bigger; ok.textContent = L.hide; no.textContent = L.cancel;
  let cur = null, fixed = false;
  const draw = () => { if (!cur) return; const r = cur.getBoundingClientRect(); box.hidden = false; Object.assign(box.style, { left: r.left + 'px', top: r.top + 'px', width: r.width + 'px', height: r.height + 'px' }); };
  const under = (e) => { const n = document.elementFromPoint(e.clientX, e.clientY); return n && n !== host && n !== document.body && n !== document.documentElement ? n : null; };
  const inBar = (e) => e.composedPath().includes(host);
  // Classes geradas (letras e números embaralhados) mudam a cada visita: não servem de seletor.
  const stable = (c) => /^[a-zA-Z][\w-]{2,40}$/.test(c) && !/\d{3,}|^(css|sc|jsx|_)-?/.test(c) && !/^[a-zA-Z]{1,3}[A-Z0-9][a-zA-Z0-9]{2,6}$/.test(c);
  const one = (n) => {
    if (n.id && stable(n.id)) return '#' + CSS.escape(n.id);
    const cls = [...n.classList].filter(stable).slice(0, 3).map((c) => '.' + CSS.escape(c)).join('');
    return n.localName + cls;
  };
  const selector = (n) => {
    let s = one(n), p = n;
    const unique = () => { try { return document.querySelectorAll(s).length === 1; } catch (_) { return false; } };
    for (let i = 0; i < 6 && !unique(); i++) {
      // Elemento sem nome estável: marca a posição entre os irmãos.
      if (p.parentElement && !/[#.]/.test(one(p)) && p.parentElement.children.length > 1) { const k = [...p.parentElement.children].indexOf(p) + 1; s = s.replace(one(p), `${one(p)}:nth-child(${k})`); if (unique()) break; }
      p = p.parentElement;
      if (!p || p === document.body) break;
      s = `${one(p)} > ${s}`;
    }
    return s;
  };
  const move = (e) => { if (fixed || inBar(e)) return; cur = under(e); draw(); };
  const stop = (e) => { if (!inBar(e)) { e.preventDefault(); e.stopImmediatePropagation(); } };
  const pick = (e) => { if (inBar(e)) return; stop(e); const n = under(e); if (!n) return; cur = n; fixed = true; draw(); text.textContent = L.confirm; up.hidden = ok.hidden = false; ok.focus(); };
  const key = (e) => { if (e.key === 'Escape') { stop(e); end(); } };
  const opts = { capture: true, passive: false };
  const evs = [['mousemove', move], ['click', pick], ['mousedown', stop], ['mouseup', stop], ['pointerdown', stop], ['pointerup', stop], ['keydown', key], ['scroll', draw]];
  const end = () => { for (const [t, f] of evs) removeEventListener(t, f, opts); host.remove(); window.__plumaPicker = false; };
  for (const [t, f] of evs) addEventListener(t, f, opts);
  up.onclick = () => { const p = cur && cur.parentElement; if (p && p !== document.body && p !== document.documentElement) { cur = p; draw(); } };
  no.onclick = end;
  ok.onclick = () => { const s = selector(cur); cur.style.setProperty('display', 'none', 'important'); chrome.webview.postMessage({ pluma: 'hide-element', selector: s }); end(); };
  document.documentElement.appendChild(host);
})();
