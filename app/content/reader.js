// Pluma — modo leitura. Executado sob demanda (botão de livro na barra de endereço).
// Acha o bloco principal de texto, copia só elementos seguros (sem scripts, estilos,
// iframes ou atributos de evento) e troca a página por uma versão limpa e legível.
// Sair do modo leitura = recarregar a página original.
(() => {
  if (document.documentElement.dataset.plumaReader) return 'already';
  const textLen = (el) => (el.innerText || '').trim().length;

  // 1) Candidato: <article>/<main> com mais texto; senão, o pai com mais texto em <p>.
  let root = null, best = 0;
  for (const el of document.querySelectorAll('article, main, [role=main], [itemprop=articleBody]')) {
    const n = textLen(el);
    if (n > best) { best = n; root = el; }
  }
  if (!root || best < 500) {
    const score = new Map();
    for (const p of document.querySelectorAll('p')) {
      const n = textLen(p);
      if (n < 40) continue;
      for (const [el, w] of [[p.parentElement, 1], [p.parentElement && p.parentElement.parentElement, 0.5]]) {
        if (el) score.set(el, (score.get(el) || 0) + n * w);
      }
    }
    for (const [el, s] of score) if (s > best) { best = s; root = el; }
  }
  if (!root) return 'none';

  // 2) Cópia segura.
  const KEEP = new Set(['P', 'H1', 'H2', 'H3', 'H4', 'H5', 'H6', 'UL', 'OL', 'LI', 'BLOCKQUOTE', 'PRE', 'CODE', 'EM', 'STRONG', 'B', 'I',
    'A', 'IMG', 'FIGURE', 'FIGCAPTION', 'TABLE', 'THEAD', 'TBODY', 'TR', 'TD', 'TH', 'BR', 'HR', 'SUB', 'SUP', 'SPAN', 'DIV', 'SECTION', 'DL', 'DT', 'DD']);
  const DROP = new Set(['SCRIPT', 'STYLE', 'NOSCRIPT', 'IFRAME', 'FORM', 'BUTTON', 'INPUT', 'SELECT', 'TEXTAREA', 'NAV', 'ASIDE', 'FOOTER', 'HEADER', 'SVG', 'CANVAS', 'VIDEO', 'AUDIO', 'OBJECT', 'EMBED']);
  const junk = /(^|[\s_-])(nav|menu|share|social|comment|related|promo|advert|ad-|banner|cookie|newsletter|sidebar|footer|breadcrumb|toolbar|navbox|mw-editsection|reference)s?([\s_-]|$)/i;
  function copy(node, depth) {
    if (node.nodeType === Node.TEXT_NODE) return document.createTextNode(node.textContent);
    if (node.nodeType !== Node.ELEMENT_NODE || depth > 40) return null;
    const tag = node.tagName;
    if (DROP.has(tag)) return null;
    const cls = (node.className && node.className.baseVal === undefined ? node.className : '') + ' ' + (node.id || '');
    if (junk.test(cls) && textLen(node) < 2000) return null;
    const style = getComputedStyle(node);
    if (style.display === 'none' || style.visibility === 'hidden') return null;
    let out;
    if (!KEEP.has(tag)) {
      out = document.createDocumentFragment();
    } else {
      out = document.createElement(tag === 'SPAN' || tag === 'SECTION' ? (tag === 'SPAN' ? 'span' : 'div') : tag.toLowerCase());
      if (tag === 'A') {
        const href = node.href;
        if (/^https?:/.test(href)) { out.setAttribute('href', href); out.setAttribute('rel', 'noreferrer'); }
      } else if (tag === 'IMG') {
        const src = node.currentSrc || node.src;
        if (!/^https?:|^data:image\//.test(src) || (node.naturalWidth && node.naturalWidth < 80)) return null;
        out.setAttribute('src', src);
        if (node.alt) out.setAttribute('alt', node.alt);
        return out;
      } else if (tag === 'TD' || tag === 'TH') {
        for (const a of ['colspan', 'rowspan']) if (node.getAttribute(a)) out.setAttribute(a, node.getAttribute(a));
      }
    }
    for (const c of node.childNodes) { const k = copy(c, depth + 1); if (k) out.append(k); }
    return out;
  }
  const content = copy(root, 0);

  // 3) Página limpa.
  const title = (document.querySelector('h1') && document.querySelector('h1').innerText.trim()) || document.title;
  const site = location.hostname.replace(/^www\./, '');
  const words = (root.innerText || '').trim().split(/\s+/).length;
  const minutes = Math.max(1, Math.round(words / 220));
  const lang = document.documentElement.lang || '';
  const pt = /^pt/i.test(navigator.language) || /^pt/i.test(lang);
  const dark = matchMedia('(prefers-color-scheme: dark)').matches;

  const html = document.createElement('html');
  html.dataset.plumaReader = '1';
  if (lang) html.lang = lang;
  const head = document.createElement('head');
  const meta = document.createElement('meta'); meta.setAttribute('charset', 'utf-8');
  const t = document.createElement('title'); t.textContent = title;
  const st = document.createElement('style');
  st.textContent = `
    :root { --bg: ${dark ? '#1f1f22' : '#fbf8f2'}; --fg: ${dark ? '#e6e3dd' : '#222'}; --muted: ${dark ? '#9a978f' : '#6b675f'}; --link: ${dark ? '#8ab4f8' : '#1a5fb4'}; --size: 20px; }
    html { background: var(--bg); color: var(--fg); }
    body { margin: 0 auto; max-width: 700px; padding: 56px 24px 120px; font: var(--size)/1.65 Georgia, "Cambria", "Times New Roman", serif; }
    .bar { position: fixed; top: 12px; right: 16px; display: flex; gap: 6px; font: 14px "Segoe UI", system-ui, sans-serif; }
    .bar button { border: 0; border-radius: 16px; padding: 6px 12px; background: ${dark ? '#333238' : '#ece7dc'}; color: var(--fg); cursor: pointer; }
    .meta { color: var(--muted); font: 15px "Segoe UI", system-ui, sans-serif; margin-bottom: 8px; }
    h1.title { font-size: 2em; line-height: 1.2; margin: 0 0 24px; }
    a { color: var(--link); }
    img { max-width: 100%; height: auto; border-radius: 6px; }
    figure { margin: 24px 0; } figcaption { color: var(--muted); font-size: .8em; }
    pre, code { font-family: Consolas, monospace; font-size: .85em; } pre { overflow: auto; padding: 12px; background: ${dark ? '#2a2a2e' : '#f0ece3'}; border-radius: 6px; }
    blockquote { margin: 1em 0; padding-left: 1em; border-left: 3px solid var(--muted); color: var(--muted); }
    table { border-collapse: collapse; font-size: .8em; } td, th { border: 1px solid var(--muted); padding: 4px 8px; }
  `;
  head.append(meta, t, st);
  const body = document.createElement('body');
  const bar = document.createElement('div'); bar.className = 'bar';
  for (const [label, delta] of [['A−', -2], ['A+', 2]]) {
    const b = document.createElement('button'); b.textContent = label; b.title = pt ? 'Tamanho do texto' : 'Text size';
    b.onclick = () => { const r = document.documentElement; const s = parseInt(getComputedStyle(r).getPropertyValue('--size')) + delta; r.style.setProperty('--size', Math.min(30, Math.max(14, s)) + 'px'); };
    bar.append(b);
  }
  const exit = document.createElement('button'); exit.textContent = pt ? 'Sair da leitura' : 'Exit reader'; exit.onclick = () => location.reload();
  bar.append(exit);
  const m = document.createElement('div'); m.className = 'meta'; m.textContent = `${site} · ${minutes} min ${pt ? 'de leitura' : 'read'}`;
  const h = document.createElement('h1'); h.className = 'title'; h.textContent = title;
  // Evita repetir o título se o conteúdo já começa com ele.
  const firstH1 = content.querySelector && content.querySelector('h1');
  if (firstH1 && firstH1.textContent.trim() === title) firstH1.remove();
  body.append(bar, m, h, content);
  html.append(head, body);
  document.replaceChild(html, document.documentElement);
  scrollTo(0, 0);
  return 'ok';
})();
