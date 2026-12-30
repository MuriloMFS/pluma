// Pluma — parte do bloqueador que roda dentro da página, montada por documento.
// Recebe `cfg` ({hide, procedural}) já filtrado para este site; roda antes dos scripts da página.
(cfg) => {
  // Folha de estilo construída: não depende da CSP da página nem aparece no DOM.
  const addCss = (selectors, style = 'display:none!important') => {
    if (!selectors.length) return;
    const sheet = new CSSStyleSheet();
    const put = (list) => {
      try { sheet.insertRule(`${list.join(',')}{${style}}`, sheet.cssRules.length); }
      catch (_) { if (list.length > 1) { const m = list.length >> 1; put(list.slice(0, m)); put(list.slice(m)); } }
    };
    // Um seletor inválido invalida o bloco inteiro: divide até isolar o culpado.
    for (let i = 0; i < selectors.length; i += 64) put(selectors.slice(i, i + 64));
    const keep = () => { if (!document.adoptedStyleSheets.includes(sheet)) document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet]; };
    keep();
    addEventListener('DOMContentLoaded', keep, { once: true });
    addEventListener('load', keep, { once: true });
  };
  addCss(cfg.hide);

  // ---------- filtros procedurais (:has-text, :upward, :matches-css...) ----------
  if (!cfg.procedural.length) return;
  const re = (t) => { const m = /^\/(.+)\/([a-z]*)$/.exec(t); try { return m ? new RegExp(m[1], m[2].replace('g', '')) : new RegExp(t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')); } catch (_) { return /^\b$/; } };
  const cssTest = (arg, pseudo) => {
    const i = arg.indexOf(':'), prop = arg.slice(0, i).trim(), want = arg.slice(i + 1).trim();
    const t = /^\/.+\/[a-z]*$/.test(want) ? re(want) : null;
    return (n) => { const v = getComputedStyle(n, pseudo).getPropertyValue(prop); return t ? t.test(v) : v === want; };
  };
  const step = {
    'css-selector': (a) => (nodes, first) => {
      if (first) return [...document.querySelectorAll(a)];
      const out = new Set();
      for (const n of nodes) {
        if (/^\s*[>+~]|^\s/.test(a)) {
          // `:scope` só alcança descendentes; irmãos são procurados a partir do pai.
          const t = a.trim();
          if (/^[+~]/.test(t)) { const p = n.parentElement; if (p) { const i = [...p.children].indexOf(n) + 1; p.querySelectorAll(`:scope > :nth-child(${i}) ${t}`).forEach((x) => out.add(x)); } }
          else n.querySelectorAll(`:scope ${t}`).forEach((x) => out.add(x));
        } else if (n.matches(a)) out.add(n);
      }
      return [...out];
    },
    'has-text': (a) => { const t = re(a); return (ns) => ns.filter((n) => t.test(n.textContent)); },
    'min-text-length': (a) => (ns) => ns.filter((n) => n.textContent.length >= Number(a)),
    'matches-css': (a) => { const t = cssTest(a); return (ns) => ns.filter(t); },
    'matches-css-before': (a) => { const t = cssTest(a, '::before'); return (ns) => ns.filter(t); },
    'matches-css-after': (a) => { const t = cssTest(a, '::after'); return (ns) => ns.filter(t); },
    'matches-attr': (a) => {
      const m = /^\s*(\/.+?\/[a-z]*|"[^"]*"|[^=]+?)\s*(?:=\s*(.+))?$/.exec(a) || [], uq = (s) => (s || '').replace(/^"(.*)"$/, '$1');
      const exact = (s) => { const r = re(uq(s)); return /^\//.test(uq(s)) ? (v) => r.test(v) : (v) => v === uq(s); };
      const name = exact(m[1]), val = m[2] ? exact(m[2]) : () => true;
      return (ns) => ns.filter((n) => [...n.attributes].some((x) => name(x.name) && val(x.value)));
    },
    'matches-path': (a) => { const t = re(a); return (ns, first) => t.test(location.pathname + location.search) ? (first ? [document.documentElement] : ns) : []; },
    upward: (a) => (ns) => [...new Set(ns.map((n) => {
      if (/^\d+$/.test(a)) { let p = n; for (let i = Number(a); i > 0 && p; i--) p = p.parentElement; return p; }
      return n.parentElement && n.parentElement.closest(a);
    }).filter(Boolean))],
    xpath: (a) => (ns, first) => {
      const out = [];
      for (const n of first ? [document] : ns) { const r = document.evaluate(a, n, null, XPathResult.UNORDERED_NODE_SNAPSHOT_TYPE, null); for (let i = 0; i < r.snapshotLength; i++) if (r.snapshotItem(i).nodeType === 1) out.push(r.snapshotItem(i)); }
      return out;
    },
  };
  const filters = [];
  const styles = [];
  for (const raw of cfg.procedural) {
    let f;
    try { f = JSON.parse(raw); } catch (_) { continue; }
    const act = f.action || { type: 'hide' };
    if (f.selector.length === 1 && f.selector[0].type === 'css-selector' && (act.type === 'style' || act.type === 'hide')) { styles.push([f.selector[0].arg, act.arg || 'display:none!important']); continue; }
    try { filters.push([f.selector.map((s) => step[s.type](s.arg)), act]); } catch (_) {}
  }
  for (const [s, style] of styles) addCss([s], style);
  if (!filters.length) return;
  const apply = (n, act) => {
    if (act.type === 'remove') n.remove();
    else if (act.type === 'remove-attr') n.removeAttribute(act.arg);
    else if (act.type === 'remove-class') n.classList.remove(act.arg);
    else if (act.type === 'style') { for (const d of act.arg.split(';')) { const i = d.indexOf(':'); if (i > 0) n.style.setProperty(d.slice(0, i).trim(), d.slice(i + 1).replace('!important', '').trim(), 'important'); } }
    else if (n !== document.documentElement && n !== document.body) n.style.setProperty('display', 'none', 'important');
  };
  const run = () => {
    for (const [steps, act] of filters) {
      let ns = [];
      try { steps.forEach((s, i) => { if (i === 0 || ns.length) ns = s(ns, i === 0); }); } catch (_) { continue; }
      for (const n of ns) apply(n, act);
    }
  };
  let t = 0, cost = 0;
  const later = () => {
    if (t) return;
    // Quanto mais caro foi da última vez, mais espera: nunca passa de ~5% do tempo da página.
    t = setTimeout(() => { t = 0; const a = performance.now(); run(); cost = performance.now() - a; }, Math.max(120, cost * 20));
  };
  const start = () => { run(); new MutationObserver(later).observe(document.documentElement, { childList: true, subtree: true, characterData: true }); };
  if (document.readyState === 'loading') addEventListener('DOMContentLoaded', start, { once: true }); else start();
}
