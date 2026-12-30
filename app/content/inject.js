// Pluma — script injetado em cada documento principal.
// 1) Avisa o browser quando há dados digitados e não enviados (a aba não pode ser descartada).
// 2) Informa classes/ids presentes na página para o bloqueio cosmético genérico.
// 3) Recolhe o espaço do que foi bloqueado e informa o ícone grande do site.
// Mantido mínimo de propósito: roda em toda página.
(() => {
  if (window.top !== window || !window.chrome || !chrome.webview) return;
  const post = (m) => { try { chrome.webview.postMessage(m); } catch (_) {} };

  // ---------- Shift+clique em link: pré-visualizar ----------
  addEventListener('click', (e) => {
    if (!e.shiftKey || e.ctrlKey || e.altKey || e.metaKey || e.button !== 0 || !e.isTrusted) return;
    const a = e.target.closest && e.target.closest('a[href]');
    if (!a || !/^https?:/.test(a.href)) return;
    e.preventDefault();
    e.stopPropagation();
    post({ pluma: 'peek', url: a.href });
  }, true);

  // ---------- botão do meio ou Ctrl+clique em link: nova aba em segundo plano ----------
  // O evento de nova janela chega ao Pluma depois que o botão já foi solto; daqui sabemos na hora.
  // Fase de bolha na window: se o próprio site tratou o clique (preventDefault), não mexemos.
  const linkOf = (e) => {
    for (const n of e.composedPath()) if (n.tagName === 'A' && typeof n.href === 'string' && n.href) return n;
    return null;
  };
  const background = (e) => {
    if (!e.isTrusted || e.defaultPrevented || e.altKey || e.shiftKey) return;
    if (!(e.button === 1 || (e.button === 0 && (e.ctrlKey || e.metaKey)))) return;
    const a = linkOf(e);
    if (!a || !/^https?:/.test(a.href) || a.hasAttribute('download')) return;
    e.preventDefault();
    post({ pluma: 'open_bg', url: a.href });
  };
  addEventListener('auxclick', background);
  addEventListener('click', background);

  // ---------- dados não salvos ----------
  let dirty = false;
  const isField = (t) => t && (t.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName)) &&
    !/^(button|submit|reset|checkbox|radio|range|color|search)$/i.test(t.type || '');
  const mark = (e) => {
    if (!dirty && e.isTrusted && isField(e.target)) { dirty = true; post({ pluma: 'dirty', v: true }); }
  };
  addEventListener('input', mark, true);
  addEventListener('submit', () => { if (dirty) { dirty = false; post({ pluma: 'dirty', v: false }); } }, true);

  // ---------- sessão ao vivo ----------
  // Chamada, câmera, microfone, tela apresentada ('live') ou conexão direta ('linked'): a aba não
  // pode congelar. Parar uma captura ou fechar uma chamada não gera evento: confere a cada 5 s,
  // só enquanto houver algo vivo.
  const tracks = new Set(), calls = new Set(), socks = new Set();
  const told = { live: false, linked: false };
  let watch = 0, turn = 0;
  const tell = (k, v, again) => { if (told[k] !== v || (again && v)) { told[k] = v; post({ pluma: k, v }); } };
  const review = (again) => {
    for (const t of tracks) if (t.readyState !== 'live') tracks.delete(t);
    for (const c of calls) if (/^(new|closed|failed)$/.test(c.connectionState)) calls.delete(c);
    for (const s of socks) if (s.readyState > 1) socks.delete(s);
    tell('live', tracks.size + calls.size > 0, again);
    tell('linked', socks.size > 0, again);
    const any = told.live || told.linked;
    // Repete de vez em quando: uma navegação cancelada zera o que o Pluma sabia da página.
    if (any && !watch) watch = setInterval(() => review(++turn % 4 === 0), 5000);
    else if (!any && watch) { clearInterval(watch); watch = 0; }
  };
  const spy = (o, k, made) => {
    try {
      const real = o[k];
      if (typeof real !== 'function') return;
      const p = new Proxy(real, {
        construct(t, a, n) { const x = Reflect.construct(t, a, n === p ? t : n); try { made(x); } catch (_) {} return x; },
        apply(t, self, a) { const x = Reflect.apply(t, self, a); try { made(x); } catch (_) {} return x; },
      });
      o[k] = p;
      if (real.prototype && real.prototype.constructor === real) real.prototype.constructor = p;
    } catch (_) {}
  };
  spy(window, 'WebSocket', (s) => {
    s.addEventListener('open', () => { socks.add(s); review(); });
    s.addEventListener('close', () => review());
  });
  spy(window, 'RTCPeerConnection', (c) => c.addEventListener('connectionstatechange', () => { calls.add(c); review(); }));
  if (window.webkitRTCPeerConnection) window.webkitRTCPeerConnection = window.RTCPeerConnection;
  if (window.MediaDevices) for (const k of ['getUserMedia', 'getDisplayMedia']) {
    spy(MediaDevices.prototype, k, (p) => p.then((s) => { s.getTracks().forEach((t) => tracks.add(t)); review(); }, () => post({ pluma: 'live', v: told.live })));
  }

  // ---------- bloqueio cosmético genérico ----------
  // Informa classes/ids novos; recebe de volta só os seletores que casam ({pluma:'hide'}) e os
  // endereços bloqueados ({pluma:'gone'}), para recolher o espaço de imagens e quadros vazios.
  const seenC = new Set(), seenI = new Set();
  let pendC = [], pendI = [], timer = 0, sheet = null;
  const MAX_ITEMS = 4000;
  const collect = (el) => {
    if (el.nodeType !== 1) return;
    const id = el.id;
    if (typeof id === 'string' && id && !seenI.has(id)) { seenI.add(id); pendI.push(id); }
    const cl = el.classList;
    if (cl) for (let i = 0; i < cl.length; i++) {
      const c = cl[i];
      if (!seenC.has(c)) { seenC.add(c); pendC.push(c); }
    }
  };
  const flush = () => {
    timer = 0;
    while (pendC.length || pendI.length) post({ pluma: 'cosmetic', classes: pendC.splice(0, MAX_ITEMS), ids: pendI.splice(0, MAX_ITEMS) });
    // Páginas que trocam a lista de folhas inteira derrubariam a nossa.
    if (sheet && !document.adoptedStyleSheets.includes(sheet)) document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
  };
  const schedule = () => { if (!timer) timer = setTimeout(flush, document.readyState === 'loading' ? 40 : 300); };
  const observer = new MutationObserver((muts) => {
    for (const m of muts) {
      if (m.type === 'attributes') collect(m.target);
      else for (const n of m.addedNodes) {
        if (n.nodeType !== 1) continue;
        collect(n);
        if (n.firstElementChild) n.querySelectorAll('[id],[class]').forEach(collect);
      }
    }
    if (pendC.length || pendI.length) schedule();
  });
  observer.observe(document, { childList: true, subtree: true, attributes: true, attributeFilter: ['class', 'id'] });

  const gone = new Set();
  const collapse = (n) => { if (gone.has(n.src) || gone.has(n.currentSrc)) n.style.setProperty('display', 'none', 'important'); };
  addEventListener('error', (e) => { if (e.target && e.target.localName === 'img') setTimeout(() => collapse(e.target), 50); }, true);
  chrome.webview.addEventListener('message', (e) => {
    const m = e.data;
    if (!m || typeof m !== 'object') return;
    if (m.pluma === 'hide') {
      if (!sheet) { sheet = new CSSStyleSheet(); document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet]; }
      for (const s of m.selectors) { try { sheet.insertRule(s + '{display:none!important}', sheet.cssRules.length); } catch (_) {} }
    } else if (m.pluma === 'gone') {
      for (const u of m.urls) gone.add(u);
      document.querySelectorAll('img[src],iframe[src]').forEach(collapse);
    }
  });

  // ---------- ícone grande do site (para os atalhos da Nova aba) ----------
  const bigIcon = () => {
    let best = null;
    for (const l of document.querySelectorAll('link[rel~="icon"][href],link[rel^="apple-touch-icon"][href]')) {
      const svg = /\.svg(\?|$)/.test(l.href) || l.type === 'image/svg+xml';
      const n = Math.max(0, ...(l.getAttribute('sizes') || '').split(/\s+/).map((x) => parseInt(x, 10) || 0)) || (/^apple/.test(l.rel) ? 180 : svg ? 128 : 0);
      if (n < 64 || !/^https:/.test(l.href)) continue;
      // O menor que ainda fica nítido: economiza disco e memória.
      if (!best || (n >= 96 && n < best.n) || best.n < 96) best = { n, url: l.href };
    }
    if (!best) return;
    // A própria página lê o ícone (já costuma estar no cache dela); se não puder, o Pluma baixa.
    const byUrl = () => post({ pluma: 'icon', url: best.url });
    fetch(best.url).then((r) => r.ok ? r.blob() : Promise.reject()).then((b) => new Promise((ok, no) => {
      if (!/^image\//.test(b.type) || b.size > 150000) return no();
      const fr = new FileReader(); fr.onload = () => ok(fr.result); fr.onerror = no; fr.readAsDataURL(b);
    })).then((data) => post({ pluma: 'icon', url: best.url, data })).catch(byUrl);
  };
  if (document.readyState === 'complete') setTimeout(bigIcon, 500);
  else addEventListener('load', () => setTimeout(bigIcon, 500), { once: true });

  // ---------- modo leitura: a página parece um artigo? ----------
  const checkReadable = () => {
    if (!/^https?:/.test(location.href)) return;
    let long = 0, total = 0;
    for (const p of document.querySelectorAll('p')) {
      const n = (p.textContent || '').trim().length;
      if (n >= 120) { long++; total += n; }
    }
    if (long >= 3 && total >= 1500) post({ pluma: 'readerable', v: true });
  };
  if (document.readyState === 'complete') setTimeout(checkReadable, 300);
  else addEventListener('load', () => setTimeout(checkReadable, 300), { once: true });
})();
