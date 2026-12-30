// Pluma — barra pop-ups que "pegam carona" no clique do usuário (roda em todos os quadros).
// O clique é legítimo, mas a janela não: o alvo era um link para outro lugar, uma camada
// transparente por cima da página ou um ponto qualquer sem nada clicável.
(() => {
  if (typeof window.open !== 'function') return;
  let last = null, opened = 0;
  const site = (h) => { const p = h.split('.'); return p.slice(p.length > 2 && p[p.length - 2].length <= 3 ? -3 : -2).join('.'); };
  addEventListener('pointerdown', (e) => { if (e.isTrusted) note(e); }, true);
  addEventListener('click', (e) => { if (e.isTrusted) note(e); }, true);
  const note = (e) => {
    const p = e.composedPath && e.composedPath()[0];
    last = { el: p && p.nodeType === 1 ? p : e.target, at: performance.now(), type: e.type };
    if (e.type === 'pointerdown') opened = 0;
  };
  const isCover = (n) => {
    // Camada grande, sem texto nem mídia, posicionada por cima do conteúdo.
    const r = n.getBoundingClientRect();
    if (r.width * r.height < innerWidth * innerHeight * 0.4) return false;
    const pos = getComputedStyle(n).position;
    return (pos === 'absolute' || pos === 'fixed') && !n.textContent.trim() && !n.querySelector('video,img,canvas,svg,iframe');
  };
  const rides = (url) => {
    if (!last || performance.now() - last.at > 1500 || !(last.el instanceof Element)) return false;
    let u;
    try { u = new URL(url || 'about:blank', document.baseURI); } catch (_) { return false; }
    if (u.protocol !== 'about:' && site(u.hostname) === site(location.hostname)) return false;
    if (opened > 0) return true; // um clique, uma janela
    const a = last.el.closest('a[href]');
    if (a && /^https?:/.test(a.href)) {
      const ah = new URL(a.href).hostname;
      // Link para um lugar, janela para outro.
      return u.protocol !== 'about:' && site(ah) !== site(u.hostname) && !a.href.includes(u.hostname);
    }
    if (last.el.closest('button,input,select,textarea,label,summary,[role=button],[role=link],[role=menuitem],[onclick]')) return false;
    if (isCover(last.el)) return true;
    return getComputedStyle(last.el).cursor !== 'pointer';
  };
  window.open = new Proxy(window.open, {
    apply(t, self, args) {
      let ride = false;
      try { ride = rides(args[0]); } catch (_) {}
      if (ride) {
        try { if (window === top) chrome.webview.postMessage({ pluma: 'popup', url: String(new URL(args[0] || 'about:blank', document.baseURI)) }); } catch (_) {}
        return null;
      }
      opened++;
      return Reflect.apply(t, self, args);
    },
  });
})();
