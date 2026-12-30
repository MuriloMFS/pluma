// Pluma — senhas: acha campos de login, preenche, oferece as contas salvas e avisa o browser
// quando um login é enviado (ele pergunta se deve salvar). Só no documento principal.
(() => {
  if (window.top !== window || !window.chrome || !chrome.webview || !/^https?:$/.test(location.protocol)) return;
  const post = (m) => { try { chrome.webview.postMessage(m); } catch (_) {} };
  const visible = (n) => { const r = n.getBoundingClientRect(); return r.width > 20 && r.height > 8 && getComputedStyle(n).visibility !== 'hidden'; };
  const auto = (n) => (n.getAttribute('autocomplete') || '').toLowerCase();
  // Continua sendo senha depois que o "mostrar senha" da página troca o tipo do campo.
  const once = new WeakSet();
  const isPass = (n) => n && n.localName === 'input' && (n.type === 'password' ? once.add(n) : once.has(n)) && !n.disabled && auto(n) !== 'one-time-code';
  const isText = (n) => n && n.localName === 'input' && /^(text|email|tel|)$/.test(n.type) && !n.disabled;
  const isUser = (n) => isText(n) && (/\busername\b|\bemail\b/.test(auto(n)) || n.type === 'email' || /user|login|e-?mail|usu[aá]rio|cpf|conta/i.test(`${n.name} ${n.id}`));

  let list = [], suggest = false, known = false, asked = 0;
  const own = new WeakSet(); // campos que este script preencheu

  const scopeOf = (n) => n.form || n.closest('form,[role=form],dialog,[role=dialog]') || document;
  const passes = (n) => [...scopeOf(n).querySelectorAll('input')].filter((x) => isPass(x) && visible(x));
  // Usuário: o campo de texto logo antes da senha; serve também um escondido marcado "username" (login em duas telas).
  const userOf = (pass) => {
    const all = [...scopeOf(pass).querySelectorAll('input')], before = all.slice(0, all.indexOf(pass)).reverse();
    return before.find((x) => isUser(x) && visible(x)) || before.find((x) => isText(x) && visible(x) && !/search|busca|captcha|otp|code/i.test(`${x.name} ${x.id}`))
      || all.find((x) => /\busername\b/.test(auto(x)) && x.value) || null;
  };
  // Cadastro ou troca de senha: não preencher com a senha antiga; sugerir uma nova.
  const isNew = (pass) => auto(pass) === 'new-password' || (auto(pass) !== 'current-password' && passes(pass).length > 1);

  const set = (n, v) => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(n, v);
    own.add(n);
    n.dispatchEvent(new Event('input', { bubbles: true }));
    n.dispatchEvent(new Event('change', { bubbles: true }));
  };
  const firstPass = () => [...document.querySelectorAll('input[type=password]')].find((n) => isPass(n) && visible(n));
  const scan = () => {
    const p = firstPass(), u = p ? null : [...document.querySelectorAll('input')].find((n) => /\busername\b/.test(auto(n)) && visible(n));
    if (!p && !u) return;
    if (known && performance.now() - asked < 3000) return;
    known = true; asked = performance.now();
    post({ pluma: 'login-form', fresh: !!p && isNew(p) });
  };

  // ---------- lista embaixo do campo ----------
  let box = null, boxFor = null;
  const hide = () => { if (box) { box.remove(); box = null; boxFor = null; } };
  const show = (field, items) => {
    hide();
    if (!items.length) return;
    box = document.createElement('div');
    const root = box.attachShadow({ mode: 'closed' }), r = field.getBoundingClientRect(), dark = matchMedia('(prefers-color-scheme: dark)').matches;
    box.style.cssText = `all:initial;position:fixed;z-index:2147483647;left:${r.left}px;top:${r.bottom + 4}px;width:${Math.max(240, Math.min(r.width, 380))}px`;
    const style = document.createElement('style');
    style.textContent = `div{background:${dark ? '#292a2d' : '#fff'};color:${dark ? '#e8eaed' : '#202124'};border-radius:8px;box-shadow:0 4px 18px rgba(0,0,0,.35);padding:5px;font:13px "Segoe UI",system-ui,sans-serif}
      button{all:unset;box-sizing:border-box;display:block;width:100%;padding:8px 10px;border-radius:6px;cursor:default;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
      button:hover,button.on{background:${dark ? '#3c4043' : '#eef1f0'}} small{display:block;font-size:11.5px;opacity:.7}`;
    const wrap = document.createElement('div');
    for (const it of items) {
      const b = document.createElement('button'), s = document.createElement('small');
      b.textContent = it.label; s.textContent = it.sub; b.append(s);
      b.addEventListener('mousedown', (e) => { e.preventDefault(); if (e.isTrusted) { hide(); it.run(); } });
      wrap.append(b);
    }
    root.append(style, wrap);
    boxFor = field;
    (document.querySelector('dialog[open]') || document.documentElement).append(box);
  };
  const pt = (navigator.language || '').toLowerCase().startsWith('pt');
  const offer = (n) => {
    const pass = isPass(n) ? n : firstPass();
    if (isPass(n) && isNew(n) && suggest) {
      if (!n.value) show(n, [{ label: pt ? 'Usar senha forte' : 'Use a strong password', sub: pt ? 'O Pluma cria e guarda para você' : 'Pluma creates and saves it for you', run: () => { genFor = n; post({ pluma: 'login-generate' }); } }]);
      return;
    }
    const login = isPass(n) || (pass && userOf(pass) === n) || /\busername\b/.test(auto(n));
    if (!login || (n.value && !own.has(n))) return;
    show(n, list.map((l) => ({ label: l.user || (pt ? '(sem usuário)' : '(no username)'), sub: (pt ? 'Senha salva de ' : 'Saved password for ') + location.hostname, run: () => { pickFor = n; post({ pluma: 'login-pick', id: l.id }); } })));
  };
  let genFor = null, pickFor = null;
  addEventListener('focusin', (e) => { const n = e.target; hide(); if (isPass(n) || isText(n)) { scan(); offer(n); } }, true);
  addEventListener('mousedown', (e) => {
    const n = e.target;
    if (n === box) return;
    if (n !== boxFor) hide();
    // Clique num campo que já tinha o foco: abre a lista de novo.
    if (!box && n === document.activeElement && (isPass(n) || isText(n))) offer(n);
  }, true);
  addEventListener('focusout', () => setTimeout(() => { if (box && document.activeElement !== boxFor) hide(); }, 120), true);
  addEventListener('input', (e) => { if (e.isTrusted) { own.delete(e.target); hide(); } }, true);
  for (const ev of ['scroll', 'resize']) addEventListener(ev, hide, { capture: true, passive: true });

  // ---------- respostas do browser ----------
  const fill = (m, anchor) => {
    const p = (anchor && isPass(anchor) && anchor) || firstPass(), u = p ? userOf(p) : anchor;
    if (u && visible(u) && m.user && (anchor || !u.value)) set(u, m.user);
    if (p && (anchor || !p.value)) set(p, m.pass);
  };
  chrome.webview.addEventListener('message', (e) => {
    const m = e.data;
    if (!m || typeof m !== 'object') return;
    if (m.pluma === 'logins') {
      list = m.list; suggest = m.suggest;
      const p = firstPass();
      if (m.fill && p && !isNew(p) && !p.value) { const u = userOf(p); if (!u || !u.value || u.value === m.fill.user) fill(m.fill); }
      const a = document.activeElement;
      if (a && (isPass(a) || isText(a)) && !box && list.length > 1) offer(a);
    } else if (m.pluma === 'login-fill') { fill(m, pickFor || document.activeElement); pickFor = null; }
    else if (m.pluma === 'login-generated' && genFor) {
      for (const p of passes(genFor)) if (isNew(p) && auto(p) !== 'current-password') set(p, m.pass);
      genFor = null;
    }
  });

  // ---------- login enviado ----------
  let last = '';
  const submitted = (from) => {
    const root = from && from.localName === 'form' ? from : from ? scopeOf(from) : document;
    const ps = [...root.querySelectorAll('input')].filter((n) => isPass(n) && n.value);
    if (!ps.length) {
      const u = [...root.querySelectorAll('input')].find((n) => isUser(n) && visible(n) && n.value);
      if (u) post({ pluma: 'login-user', user: u.value.slice(0, 900) });
      return;
    }
    // Troca de senha: atual, nova, repetição → vale a nova.
    const marked = ps.find((n) => auto(n) === 'new-password');
    const p = marked || (ps.length >= 3 ? ps[1] : ps.length === 2 && ps[0].value !== ps[1].value ? ps[1] : ps[0]);
    const u = userOf(ps[0]), key = `${u ? u.value : ''}\n${p.value}`;
    if (key === last || p.value.length > 900) return;
    last = key;
    post({ pluma: 'login-submit', user: u ? u.value.slice(0, 900) : '', pass: p.value });
  };
  addEventListener('submit', (e) => submitted(e.target), true);
  addEventListener('keydown', (e) => { if (e.isTrusted && e.key === 'Enter' && (isPass(e.target) || isUser(e.target))) submitted(e.target); if (e.key === 'Escape') hide(); }, true);
  addEventListener('click', (e) => {
    // Páginas que entram sem <form>: o botão perto da senha.
    const b = e.isTrusted && e.target.closest && e.target.closest('button,input[type=submit],[role=button]');
    if (!b) return;
    const p = firstPass();
    if (p ? p.value && (b.type === 'submit' || scopeOf(p) === scopeOf(b)) && !/mostrar|exibir|show|ver senha|olho|eye|toggle/i.test(`${b.getAttribute('aria-label') || ''} ${b.className} ${b.textContent.slice(0, 40)}`) : b.type === 'submit' || b.form) submitted(p || b);
  }, true);

  // ---------- procura: no começo e quando a página muda ----------
  let timer = 0;
  const later = () => { if (!timer) timer = setTimeout(() => { timer = 0; if (!known || firstPass()) scan(); }, 400); };
  const start = () => {
    scan();
    new MutationObserver((ms) => { if (ms.some((m) => [...m.addedNodes].some((n) => n.nodeType === 1 && (n.localName === 'input' || (n.firstElementChild && n.querySelector('input')))))) { asked = 0; later(); } }).observe(document.documentElement, { childList: true, subtree: true });
  };
  if (document.readyState === 'loading') addEventListener('DOMContentLoaded', start, { once: true }); else start();
})();
