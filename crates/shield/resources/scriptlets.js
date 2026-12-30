// Pluma — neutralizadores ("scriptlets") usados pelas regras `##+js(...)` das listas.
//
// Implementação própria, escrita a partir da documentação pública da sintaxe de filtros.
// Cada bloco começa com `/// nome.js apelido.js ...`; `!` antes do nome = só para listas
// confiáveis (regras `trusted-*`, que podem escrever valores arbitrários na página).
// Todos rodam no mundo da página, antes dos scripts dela, dentro de uma função anônima
// montada pelo motor: nada daqui vaza para `window`.

/// lib.fn
function plumaLib(always) {
  // Modo suave do YouTube (um vídeo só, ver `plumaYoutube`): as regras pesadas não rodam.
  if (!always && plumaGentle()) throw new Error('suave');
  if (plumaLib.o) return plumaLib.o;
  const L = plumaLib.o = {};
  const W = window;
  L.parse = JSON.parse.bind(JSON);
  L.str = JSON.stringify.bind(JSON);
  L.setTimeout = W.setTimeout.bind(W);
  L.fnToString = Function.prototype.call.bind(Function.prototype.toString);
  const reEsc = /[.*+?^${}()|[\]\\]/g;
  /// Texto da regra → RegExp. '' casa com tudo; `/.../flags` é regex; o resto é trecho literal.
  L.re = (p, flags = '') => {
    if (p === undefined || p === '' || p === '*') return /^/;
    const m = /^\/(.+)\/([gimsuy]*)$/.exec(p);
    try { if (m) return new RegExp(m[1], (m[2] || flags).replace('g', '')); } catch (_) { return /^\b$/; }
    return new RegExp(p.replace(reEsc, '\\$&'), flags);
  };
  /// Igual a `re`, aceitando `!` no começo para inverter.
  L.matcher = (p) => {
    let not = false;
    if (p && p[0] === '!') { not = true; p = p.slice(1); }
    const re = L.re(p);
    return (s) => re.test(String(s)) !== not;
  };
  L.token = Math.random().toString(36).slice(2) + Date.now().toString(36);
  /// Erro que interrompe o script de anúncio sem poluir o console nem acionar window.onerror.
  L.abort = () => {
    if (!L.hushed) {
      L.hushed = true;
      const prev = W.onerror;
      W.onerror = function (msg, ...rest) {
        if (typeof msg === 'string' && msg.includes(L.token)) return true;
        return prev instanceof Function ? prev.call(this, msg, ...rest) : undefined;
      };
      W.addEventListener('error', (e) => { if (e.message && e.message.includes(L.token)) { e.preventDefault(); e.stopImmediatePropagation(); } }, true);
    }
    throw new ReferenceError(L.token);
  };
  /// Troca uma função por um Proxy (continua parecendo nativa no toString).
  L.patch = (path, apply, construct) => {
    const parts = path.split('.');
    const key = parts.pop();
    let o = W;
    for (const k of parts) { o = o && o[k]; }
    if (!o || typeof o[key] !== 'function') return false;
    const h = {};
    if (apply) h.apply = apply;
    if (construct) h.construct = construct;
    o[key] = new Proxy(o[key], h);
    return true;
  };
  /// Vigia `a.b.c` mesmo que `a` ou `b` ainda não existam; chama fn(dono, chave) ao chegar no dono.
  /// Várias regras podem vigiar o mesmo objeto: cada propriedade tem um vigia só, com uma lista.
  const traps = new WeakMap();
  const isObj = (v) => (typeof v === 'object' && v !== null) || typeof v === 'function';
  L.trap = (root, chain, fn) => {
    const i = chain.indexOf('.');
    if (i === -1) { fn(root, chain); return; }
    const key = chain.slice(0, i), rest = chain.slice(i + 1);
    let mine = traps.get(root);
    if (!mine) traps.set(root, mine = new Map());
    const known = mine.get(key);
    let v;
    try { v = root[key]; } catch (_) { return; }
    if (isObj(v)) L.trap(v, rest, fn);
    if (known) { known.push([rest, fn]); return; }
    const d = Object.getOwnPropertyDescriptor(root, key);
    // Objetos nativos (document, navigator...) não são trocados pela página: basta o acesso acima.
    if (d ? !d.configurable || d.get : isObj(v)) return;
    const list = [[rest, fn]];
    mine.set(key, list);
    let cur = v;
    try {
      Object.defineProperty(root, key, {
        configurable: true, enumerable: true,
        get: () => cur,
        set: (n) => { if (n !== cur) { cur = n; if (isObj(n)) for (const [r, f] of list) { try { L.trap(n, r, f); } catch (_) {} } } },
      });
    } catch (_) { mine.delete(key); }
  };
  /// Caminhos de poda: `a.b.[].c`, `[-]` (remove o item), `*` e `{}` (qualquer chave).
  L.prune = (obj, paths) => {
    let hit = false;
    const walk = (o, parts, i) => {
      if (o === null || typeof o !== 'object') return false;
      const k = parts[i], last = i === parts.length - 1;
      if (k === '[-]' || k === '{-}') {
        for (const key of Array.isArray(o) ? [...o.keys()].reverse() : Object.keys(o)) {
          if (has(o[key], parts, i + 1)) { if (Array.isArray(o)) o.splice(key, 1); else delete o[key]; hit = true; }
        }
        return hit;
      }
      if (k === '[]' || k === '{}' || k === '*') {
        for (const key of Object.keys(o)) { if (last) { delete o[key]; hit = true; } else walk(o[key], parts, i + 1); }
        return hit;
      }
      if (!Object.prototype.hasOwnProperty.call(o, k)) return false;
      if (last) { delete o[k]; hit = true; return true; }
      return walk(o[k], parts, i + 1);
    };
    const has = (o, parts, i) => {
      if (i >= parts.length) return o !== undefined;
      if (o === null || typeof o !== 'object') return false;
      const k = parts[i];
      if (k === '[]' || k === '{}' || k === '*' || k === '[-]' || k === '{-}') return Object.keys(o).some((x) => has(o[x], parts, i + 1));
      return Object.prototype.hasOwnProperty.call(o, k) && has(o[k], parts, i + 1);
    };
    L.has = (o, path) => has(o, path.split('.'), 0);
    for (const p of paths) { if (!/[$\[(]\?|\.\.|^\$/.test(p)) walk(obj, p.split('.'), 0); }
    return hit;
  };
  L.has = (o, path) => { L.prune({}, []); return L.has(o, path); };
  L.words = (s) => (s || '').split(/\s+/).filter(Boolean);
  /// Condições "url:x method:POST" (sem chave = url) para fetch/XHR.
  L.reqMatcher = (props) => {
    const conds = L.words(props).map((w) => {
      const m = /^(url|method|body|mode|credentials|cache|redirect|referrer):(.+)$/.exec(w);
      return m ? [m[1], L.matcher(m[2])] : ['url', L.matcher(w)];
    });
    return (d) => conds.every(([k, t]) => d[k] !== undefined && t(d[k]));
  };
  L.fetchDetails = (args) => {
    const [r, init] = args;
    const d = { method: 'GET' };
    if (typeof Request === 'function' && r instanceof Request) { d.url = r.url; d.method = r.method; d.mode = r.mode; d.credentials = r.credentials; }
    else d.url = String(r);
    if (init && typeof init === 'object') for (const k of ['method', 'mode', 'credentials', 'cache', 'redirect', 'referrer', 'body']) if (typeof init[k] === 'string') d[k] = init[k];
    return d;
  };
  /// Opções finais em pares ("propsToMatch, url:x, stackToMatch, y").
  L.opts = (list) => { const o = {}; for (let i = 0; i + 1 < list.length; i += 2) if (list[i]) o[list[i]] = list[i + 1]; return o; };
  /// Resposta com outro corpo, mantendo url/tipo (páginas conferem esses campos).
  L.reply = (body, from) => {
    const r = new Response(body, { status: from.status || 200, statusText: from.statusText, headers: from.headers });
    for (const k of ['ok', 'redirected', 'type', 'url']) { try { const v = from[k]; Object.defineProperty(r, k, { value: v }); } catch (_) {} }
    return r;
  };
  /// Edita o texto das respostas de fetch que casam com `match`.
  L.editFetch = (match, edit) => {
    L.patch('fetch', (t, self, args) => {
      const p = Reflect.apply(t, self, args);
      let ok = false;
      try { ok = match(L.fetchDetails(args)); } catch (_) {}
      if (!ok) return p;
      return p.then((res) => res.clone().text().then((text) => { const out = edit(text); return out === text ? res : L.reply(out, res); }).catch(() => res));
    });
  };
  /// Edita o corpo das respostas de XMLHttpRequest que casam com `match`.
  L.editXhr = (match, edit) => {
    const X = W.XMLHttpRequest;
    if (!X) return;
    const proto = X.prototype, info = new WeakMap(), cache = new WeakMap();
    const open = proto.open;
    proto.open = new Proxy(open, { apply(t, self, a) { try { if (match({ method: String(a[0]), url: String(a[1]) })) info.set(self, true); else info.delete(self); cache.delete(self); } catch (_) {} return Reflect.apply(t, self, a); } });
    for (const prop of ['response', 'responseText']) {
      const d = Object.getOwnPropertyDescriptor(proto, prop);
      if (!d || !d.get) continue;
      Object.defineProperty(proto, prop, { ...d, get() {
        const v = d.get.call(this);
        if (!info.has(this) || this.readyState !== 4) return v;
        const c = cache.get(this) || {};
        if (prop in c) return c[prop];
        let out = v;
        try {
          if (typeof v === 'string') out = edit(v);
          else if (v && typeof v === 'object' && this.responseType === 'json') { const s = L.str(v), n = edit(s); if (n !== s) out = L.parse(n); }
          else if (v instanceof ArrayBuffer) { const s = new TextDecoder().decode(v), n = edit(s); if (n !== s) out = new TextEncoder().encode(n).buffer; }
        } catch (_) {}
        c[prop] = out; cache.set(this, c);
        return out;
      } });
    }
  };
  L.value = (v) => {
    const fixed = {
      undefined: undefined, false: false, true: true, null: null, "''": '', emptyStr: '', '': '', '[]': [], emptyArr: [], '{}': {}, emptyObj: {},
      noopFunc: function () {}, trueFunc: function () { return true; }, falseFunc: function () { return false; }, throwFunc: function () { throw ''; },
      noopCallbackFunc: function () { return function () {}; }, noopPromiseResolve: function () { return Promise.resolve(new Response()); },
      noopPromiseReject: function () { return Promise.reject(); }, yes: 'yes', no: 'no', on: 'on', off: 'off', 'accept': 'accept', reject: 'reject',
    };
    if (Object.prototype.hasOwnProperty.call(fixed, v)) return { ok: true, v: fixed[v] };
    if (/^-?\d+(\.\d+)?$/.test(v) && Math.abs(Number(v)) <= 0x7fff) return { ok: true, v: Number(v) };
    return { ok: false };
  };
  L.trusted = (v) => {
    const s = L.value(v);
    if (s.ok) return s.v;
    try { if (/^json:/.test(v)) return L.parse(v.slice(5)); const o = L.parse(v); if (o && typeof o === 'object' && 'value' in o) return o.value; } catch (_) {}
    return v;
  };
  L.stack = () => { try { throw new Error(); } catch (e) { return String(e.stack).split('\n').slice(2).join('\n'); } };
  /// Roda agora, no DOM pronto e a cada mudança (agrupado), por no máximo `ms`.
  L.watch = (fn, ms = 0) => {
    let t = 0;
    const run = () => { t = 0; try { fn(); } catch (_) {} };
    const go = () => {
      run();
      const mo = new MutationObserver(() => { if (!t) t = L.setTimeout(run, 60); });
      mo.observe(document, { childList: true, subtree: true });
      if (ms) L.setTimeout(() => mo.disconnect(), ms);
    };
    if (document.documentElement) go(); else L.setTimeout(go, 0);
  };
  return L;
}

/// video-id.fn
function plumaVideoId() {
  // Vídeo do endereço atual do YouTube ('' = não é página de vídeo).
  return new URLSearchParams(location.search).get('v') || (/^\/(?:embed|shorts|live)\/([\w-]{6,})/.exec(location.pathname) || [])[1] || '';
}

/// gentle.fn
function plumaGentle(turnOn) {
  // Modo suave: último recurso para UM vídeo que não sai do lugar com as regras ligadas (ver
  // `plumaYoutube`). Vale só no endereço dele. Devolve o id do vídeo, ou '' (regras normais).
  const KEY = 'pluma-yt-suave';
  if (!turnOn && 'on' in plumaGentle) return plumaGentle.on;
  let on = '';
  try {
    const id = /(^|\.)youtube(-nocookie)?\.com$/.test(location.hostname) ? plumaVideoId() : '';
    if (id && turnOn) sessionStorage.setItem(KEY, id + ' ' + Date.now());
    const [v, at] = (id && sessionStorage.getItem(KEY) || '').split(' ');
    if (id && v === id && Date.now() - at < 10 * 60 * 1000) on = id;
  } catch (_) {}
  return plumaGentle.on = on;
}

/// json-path.fn
function jsonPath(text) {
  // Caminho de edição de JSON das listas: `.a..b.*[?.c=="x"]` + operação opcional
  // (`=valor`, `+={...}`, `=repl({...})`); sem operação, remove o que encontrar.
  let src = text.replace(/^v2:/, '').trim(), i = 0;
  const literal = () => {
    const q = src[i];
    if (q === '"' || q === "'") { let j = i + 1, out = ''; while (j < src.length && src[j] !== q) { if (src[j] === '\\') j++; out += src[j++]; } i = j + 1; return out; }
    const m = /^[^\]\s]+/.exec(src.slice(i));
    if (!m) throw new Error('valor');
    i += m[0].length;
    return JSON.parse(m[0]);
  };
  const regex = () => {
    let j = i + 1, cls = false;
    while (j < src.length && (src[j] !== '/' || cls)) { if (src[j] === '\\') j++; else if (src[j] === '[') cls = true; else if (src[j] === ']') cls = false; j++; }
    const body = src.slice(i + 1, j), fl = /^[a-z]*/.exec(src.slice(j + 1))[0];
    i = j + 1 + fl.length;
    return new RegExp(body, fl.replace('g', ''));
  };
  const steps = () => {
    const out = [];
    if (src[i] === '$' && src[i + 1] !== '=') i++;
    for (;;) {
      if (src[i] === '.') {
        const deep = src[i + 1] === '.';
        i += deep ? 2 : 1;
        if (src[i] === '[') { if (deep) out.push({ t: 'deep' }); continue; }
        if (src[i] === '*') { i++; out.push({ t: 'all', deep }); continue; }
        if (src[i] === '/') { out.push({ t: 'match', re: regex(), deep }); continue; }
        const m = /^(?:[^.[\]=+!^$*<>\s]|\$(?!=))+/.exec(src.slice(i));
        if (!m) throw new Error('nome');
        i += m[0].length;
        out.push({ t: 'key', k: m[0], deep });
      } else if (src[i] === '[') {
        i++;
        if (src[i] === '?') { i++; out.push({ t: 'if', f: filter() }); } else if (src[i] === '*') { i++; out.push({ t: 'all' }); } else { out.push({ t: 'key', k: String(literal()) }); }
        if (src[i] !== ']') throw new Error('colchete');
        i++;
      } else return out;
    }
  };
  const filter = () => {
    const not = src[i] === '!';
    if (not) i++;
    const path = steps(), m = /^(==|!=|\^=|\$=|\*=|<=|>=|<|>|=)/.exec(src.slice(i));
    let test = null;
    if (m) {
      i += m[0].length;
      const op = m[0], v = src[i] === '/' ? regex() : literal();
      test = v instanceof RegExp ? (x) => typeof x === 'string' && v.test(x) !== (op === '!=')
        : { '==': (x) => x === v, '=': (x) => x === v, '!=': (x) => x !== v, '^=': (x) => typeof x === 'string' && x.startsWith(v), '$=': (x) => typeof x === 'string' && x.endsWith(v),
          '*=': (x) => typeof x === 'string' && x.includes(v), '<': (x) => x < v, '>': (x) => x > v, '<=': (x) => x <= v, '>=': (x) => x >= v }[op];
    }
    return (v) => find(path, v).some((n) => !test || test(n.o[n.k])) !== not;
  };
  const isObj = (v) => v !== null && typeof v === 'object';
  const under = (v, out) => { if (isObj(v)) { out.push(v); for (const k of Object.keys(v)) under(v[k], out); } return out; };
  const find = (list, root) => {
    let nodes = [{ o: { r: root }, k: 'r' }];
    for (const st of list) {
      const next = [];
      for (const n of nodes) {
        const v = n.o[n.k];
        if (st.t === 'if') { if (isObj(v) && st.f(v)) next.push(n); continue; }
        if (st.t === 'deep') { const walk = (o, k) => { const x = o[k]; if (isObj(x)) { next.push({ o, k }); for (const c of Object.keys(x)) walk(x, c); } }; walk(n.o, n.k); continue; }
        for (const o of st.deep ? under(v, []) : isObj(v) ? [v] : []) {
          if (st.t === 'key') { if (Object.prototype.hasOwnProperty.call(o, st.k)) next.push({ o, k: st.k }); }
          else for (const k of Object.keys(o)) if (st.t === 'all' || st.re.test(k)) next.push({ o, k });
        }
      }
      nodes = next;
      if (!nodes.length) break;
    }
    return nodes;
  };
  const path = steps();
  const tail = src.slice(i).trim();
  let edit = null;
  if (tail) {
    const m = /^(\+?=)\s*([\s\S]+)$/.exec(tail);
    if (!m) throw new Error('operação');
    const r = /^repl\(([\s\S]+)\)$/.exec(m[2]);
    if (r) {
      const o = JSON.parse(r[1].replace(/\\(?!["\\/])/g, '\\\\')), rx = /^\/([\s\S]+)\/([a-z]*)$/.exec(o.regex || '');
      const re = rx ? new RegExp(rx[1], rx[2]) : o.regex !== undefined ? new RegExp(o.regex) : null;
      edit = (n) => { const v = n.o[n.k]; if (typeof v !== 'string') return false; const out = v.replace(re || o.pattern, o.replacement || ''); if (out === v) return false; n.o[n.k] = out; return true; };
    } else {
      const val = m[2];
      JSON.parse(val);
      edit = m[1] === '+=' ? (n) => { const v = n.o[n.k]; if (!isObj(v)) return false; Object.assign(v, JSON.parse(val)); return true; }
        : (n) => { n.o[n.k] = JSON.parse(val); return true; };
    }
  }
  return {
    edits: !!edit,
    /// Aplica em `root` (altera o próprio objeto). Devolve se mudou algo.
    run(root) {
      if (!isObj(root)) return false;
      const nodes = find(path, root);
      if (edit) return nodes.map(edit).some(Boolean);
      for (const n of nodes.reverse()) { if (Array.isArray(n.o)) n.o.splice(Number(n.k), 1); else delete n.o[n.k]; }
      return nodes.length > 0;
    },
  };
}

/// json-edit-core.fn
function jsonEditCore(path, trusted) {
  const p = jsonPath(path || '');
  // Listas comuns só removem; escrever valores exige confiança.
  if (p.edits && !trusted) throw new Error('sem permissão');
  return p;
}

/// json-edit-parse.fn
function jsonEditParse(trusted, path, rest) {
  const L = plumaLib(), p = jsonEditCore(path, trusted), o = L.opts(rest), m = o.matches ? L.matcher(o.matches) : null;
  L.patch('JSON.parse', (t, self, a) => { const v = Reflect.apply(t, self, a); try { if (!m || m(a[0])) p.run(v); } catch (_) {} return v; });
  if (!m) L.patch('Response.prototype.json', (t, self, a) => Reflect.apply(t, self, a).then((v) => { try { p.run(v); } catch (_) {} return v; }));
}

/// json-edit-text.fn
function jsonEditText(trusted, path, lines) {
  const L = plumaLib(), p = jsonEditCore(path, trusted);
  const one = (s) => { try { const v = L.parse(s); if (p.run(v)) return L.str(v); } catch (_) {} return s; };
  return lines ? (text) => text.split('\n').map((l) => l.trim() ? one(l) : l).join('\n') : one;
}

/// json-edit.js
function jsonEdit(path, ...rest) { jsonEditParse(false, path, rest); }

/// !trusted-json-edit.js
function trustedJsonEdit(path, ...rest) { jsonEditParse(true, path, rest); }

/// json-edit-fetch-response.js
function jsonEditFetchResponse(path, ...rest) { const L = plumaLib(); L.editFetch(L.reqMatcher(L.opts(rest).propsToMatch), jsonEditText(false, path)); }

/// !trusted-json-edit-fetch-response.js
function trustedJsonEditFetchResponse(path, ...rest) { const L = plumaLib(); L.editFetch(L.reqMatcher(L.opts(rest).propsToMatch), jsonEditText(true, path)); }

/// json-edit-xhr-response.js
function jsonEditXhrResponse(path, ...rest) { const L = plumaLib(); L.editXhr(L.reqMatcher(L.opts(rest).propsToMatch), jsonEditText(false, path)); }

/// !trusted-json-edit-xhr-response.js
function trustedJsonEditXhrResponse(path, ...rest) { const L = plumaLib(); L.editXhr(L.reqMatcher(L.opts(rest).propsToMatch), jsonEditText(true, path)); }

/// jsonl-edit-xhr-response.js
function jsonlEditXhrResponse(path, ...rest) { const L = plumaLib(); L.editXhr(L.reqMatcher(L.opts(rest).propsToMatch), jsonEditText(false, path, true)); }

/// jsonl-edit-fetch-response.js
function jsonlEditFetchResponse(path, ...rest) { const L = plumaLib(); L.editFetch(L.reqMatcher(L.opts(rest).propsToMatch), jsonEditText(false, path, true)); }

/// json-edit-fetch-request-core.fn
function jsonEditFetchRequestCore(trusted, path, rest) {
  const L = plumaLib(), edit = jsonEditText(trusted, path);
  const match = L.reqMatcher(rest[0] === 'propsToMatch' ? rest[1] : rest[0]);
  L.patch('fetch', (t, self, a) => {
    let ok = false;
    try { ok = match(L.fetchDetails(a)); } catch (_) {}
    if (!ok) return Reflect.apply(t, self, a);
    if (a[1] && typeof a[1].body === 'string') { a[1] = { ...a[1], body: edit(a[1].body) }; return Reflect.apply(t, self, a); }
    if (a[0] instanceof Request && a[0].body) return a[0].clone().text().then((b) => { const n = edit(b); return Reflect.apply(t, self, n === b ? a : [new Request(a[0], { body: n }), a[1]]); });
    return Reflect.apply(t, self, a);
  });
}

/// json-edit-fetch-request.js
function jsonEditFetchRequest(path, ...rest) { jsonEditFetchRequestCore(false, path, rest); }

/// !trusted-json-edit-fetch-request.js
function trustedJsonEditFetchRequest(path, ...rest) { jsonEditFetchRequestCore(true, path, rest); }

/// edit-inbound-core.fn
function editInboundCore(trusted, chain, pos, path) {
  const L = plumaLib(), p = jsonEditCore(path, trusted), idx = parseInt(pos, 10) || 0;
  // Edita uma cópia, como o uBlock Origin: o objeto do site (ex.: o contexto do cliente do
  // YouTube, reaproveitado em todas as requisições) não pode ficar marcado para sempre.
  if (chain) L.patch(chain, (t, self, a) => {
    try {
      const i = idx < 0 ? a.length + idx : idx, v = a[i];
      if (v !== null && typeof v === 'object') { const c = L.parse(L.str(v)); if (p.run(c)) { a = Array.from(a); a[i] = c; } }
    } catch (_) {}
    return Reflect.apply(t, self, a);
  });
}

/// edit-inbound-object.js
function editInboundObject(chain, pos, path) { editInboundCore(false, chain, pos, path); }

/// !trusted-edit-inbound-object.js
function trustedEditInboundObject(chain, pos, path) { editInboundCore(true, chain, pos, path); }

/// edit-outbound-object.js
function editOutboundObject(chain, path) {
  const L = plumaLib(), p = jsonEditCore(path, false);
  if (chain) L.patch(chain, (t, self, a) => { const v = Reflect.apply(t, self, a); try { p.run(v); } catch (_) {} return v; });
}

/// edit-object-on-setter.js
function editObjectOnSetter(chain, path) {
  const L = plumaLib(), p = jsonEditCore(path, false);
  if (chain) L.trap(window, chain, (o, k) => {
    let v = o[k];
    const fix = (x) => { try { p.run(x); } catch (_) {} return x; };
    fix(v);
    try { Object.defineProperty(o, k, { configurable: true, enumerable: true, get: () => v, set: (n) => { v = fix(n); } }); } catch (_) {}
  });
}

/// !trusted-replace-outbound-text.js
function trustedReplaceOutboundText(chain, pattern, replacement, ...rest) {
  const L = plumaLib(), o = L.opts(rest), cond = o.condition ? L.re(o.condition) : null;
  if (!chain || !pattern) return;
  const swap = replaceText(pattern, replacement), b64 = o.encoding === 'base64';
  L.patch(chain, (t, self, a) => {
    const v = Reflect.apply(t, self, a);
    try { if (typeof v === 'string') { const s = b64 ? atob(v) : v; if (!cond || cond.test(s)) { const n = swap(s); return n === s ? v : b64 ? btoa(n) : n; } } } catch (_) {}
    return v;
  });
}

/// set-constant.js set.js
function setConstant(chain, value) {
  const r = plumaLib().value(value);
  if (r.ok && chain) setConstantCore(chain, r.v);
}

/// set-constant-core.fn
function setConstantCore(chain, value) {
  const L = plumaLib();
  L.trap(window, chain, (o, k) => {
    const d = Object.getOwnPropertyDescriptor(o, k);
    if (d && !d.configurable) { try { o[k] = value; } catch (_) {} return; }
    try { Object.defineProperty(o, k, { configurable: false, enumerable: true, get: () => value, set() {} }); } catch (_) {}
  });
}

/// !trusted-set-constant.js trusted-set.js
function trustedSetConstant(chain, value) {
  if (chain) setConstantCore(chain, plumaLib().trusted(value));
}

/// abort-on-property-read.js aopr.js
function abortOnPropertyRead(chain) {
  const L = plumaLib();
  if (!chain) return;
  L.trap(window, chain, (o, k) => {
    const d = Object.getOwnPropertyDescriptor(o, k);
    if (d && !d.configurable) return;
    try { Object.defineProperty(o, k, { configurable: false, get: L.abort, set() {} }); } catch (_) {}
  });
}

/// abort-on-property-write.js aopw.js
function abortOnPropertyWrite(chain) {
  const L = plumaLib();
  if (!chain) return;
  L.trap(window, chain, (o, k) => {
    try { delete o[k]; Object.defineProperty(o, k, { configurable: false, get: () => undefined, set: L.abort }); } catch (_) {}
  });
}

/// abort-current-script.js acs.js acis.js abort-current-inline-script.js
function abortCurrentScript(chain, needle, context) {
  const L = plumaLib();
  if (!chain) return;
  const re = L.re(needle, 's'), ctx = context ? L.re(context) : null, me = document.currentScript;
  const check = () => {
    const s = document.currentScript;
    if (!(s instanceof HTMLScriptElement) || s === me) return;
    if (ctx && !ctx.test(s.src)) return;
    if (!ctx && s.src && !/^data:/.test(s.src)) { if (needle) return; }
    let text = s.textContent || '';
    if (!text && /^data:/.test(s.src)) { try { text = decodeURIComponent(s.src); } catch (_) {} }
    if (ctx && s.src) text = text || s.src;
    if (re.test(text)) L.abort();
  };
  L.trap(window, chain, (o, k) => {
    const d = Object.getOwnPropertyDescriptor(o, k);
    if (d && !d.configurable) return;
    let v = o[k];
    const own = d && d.get;
    try {
      Object.defineProperty(o, k, {
        configurable: true, enumerable: d ? d.enumerable : true,
        get() { check(); return own ? own.call(this) : v; },
        set(n) { check(); if (d && d.set) d.set.call(this, n); else v = n; },
      });
    } catch (_) {}
  });
}

/// abort-on-stack-trace.js aost.js
function abortOnStackTrace(chain, needle) {
  const L = plumaLib();
  if (!chain) return;
  const re = L.re(needle);
  L.trap(window, chain, (o, k) => {
    const d = Object.getOwnPropertyDescriptor(o, k);
    if (d && !d.configurable) return;
    let v = o[k];
    const check = () => { if (re.test(L.stack())) L.abort(); };
    try { Object.defineProperty(o, k, { configurable: true, get() { check(); return v; }, set(n) { check(); v = n; } }); } catch (_) {}
  });
}

/// no-window-open-if.js nowoif.js prevent-window-open.js window.open-defuser.js
function noWindowOpenIf(pattern, delay, how) {
  const L = plumaLib();
  let not = false, p = pattern || '';
  if (p[0] === '!') { not = true; p = p.slice(1); }
  const re = L.re(p), secs = parseInt(delay, 10);
  L.patch('open', (t, self, args) => {
    if (re.test(args.join(' ')) === not) return Reflect.apply(t, self, args);
    if (!(secs > 0)) return null;
    // Alguns sites conferem se a janela abriu: entrega um quadro invisível por alguns segundos.
    const f = document.createElement(/obj/.test(how || '') ? 'object' : 'iframe');
    f.style.setProperty('position', 'absolute', 'important');
    f.style.setProperty('width', '1px', 'important'); f.style.setProperty('height', '1px', 'important');
    f.style.setProperty('visibility', 'hidden', 'important'); f.style.setProperty('top', '-9999px', 'important');
    document.body ? document.body.appendChild(f) : document.documentElement.appendChild(f);
    L.setTimeout(() => f.remove(), secs * 1000);
    const w = f.contentWindow;
    if (!w) return null;
    try { Object.defineProperty(w, 'closed', { value: false }); } catch (_) {}
    return w;
  });
}

/// prevent-timer.fn
function preventTimer(name, needle, delay) {
  const L = plumaLib();
  if (!needle && !delay) return;
  let notN = false, n = needle || '';
  if (n[0] === '!') { notN = true; n = n.slice(1); }
  let notD = false, d = delay || '';
  if (d[0] === '!') { notD = true; d = d.slice(1); }
  const re = L.re(n), range = /^(\d*)-(\d*)$/.exec(d), ms = d === '' ? null : parseInt(d, 10);
  L.patch(name, (t, self, args) => {
    let src = '';
    try { src = args[0] instanceof Function ? L.fnToString(args[0]) : String(args[0]); } catch (_) {}
    const wait = args[1] === undefined ? 0 : Number(args[1]);
    const okN = n === '' ? true : re.test(src) !== notN;
    const okD = d === '' ? true : (range && (range[1] || range[2]) ? wait >= Number(range[1] || 0) && wait <= Number(range[2] || Infinity) : wait === ms) !== notD;
    if (okN && okD) args[0] = function () {};
    return Reflect.apply(t, self, args);
  });
}

/// no-setTimeout-if.js nostif.js prevent-setTimeout.js setTimeout-defuser.js
function noSetTimeoutIf(needle, delay) { preventTimer('setTimeout', needle, delay); }

/// no-setInterval-if.js nosiif.js prevent-setInterval.js setInterval-defuser.js
function noSetIntervalIf(needle, delay) { preventTimer('setInterval', needle, delay); }

/// no-requestAnimationFrame-if.js norafif.js prevent-requestAnimationFrame.js
function noRafIf(needle) { if (needle) preventTimer('requestAnimationFrame', needle); }

/// adjust-timer.fn
function adjustTimer(name, needle, delay, boost) {
  const L = plumaLib();
  const re = L.re(needle), any = delay === '*', ms = parseInt(delay, 10) || 1000;
  let b = parseFloat(boost); b = isFinite(b) && b > 0 ? Math.min(Math.max(b, 0.001), 50) : 0.05;
  L.patch(name, (t, self, args) => {
    let src = '';
    try { src = args[0] instanceof Function ? L.fnToString(args[0]) : String(args[0]); } catch (_) {}
    if ((any || Number(args[1]) === ms) && re.test(src)) args[1] = Number(args[1]) * b;
    return Reflect.apply(t, self, args);
  });
}

/// adjust-setInterval.js nano-setInterval-booster.js nano-sib.js
function adjustSetInterval(needle, delay, boost) { adjustTimer('setInterval', needle, delay, boost); }

/// adjust-setTimeout.js nano-setTimeout-booster.js nano-stb.js
function adjustSetTimeout(needle, delay, boost) { adjustTimer('setTimeout', needle, delay, boost); }

/// addEventListener-defuser.js aeld.js prevent-addEventListener.js
function preventAddEventListener(type, pattern, ...rest) {
  const L = plumaLib();
  const reT = L.re(type), reP = L.re(pattern), o = L.opts(rest);
  if (!type && !pattern) return;
  const handler = (t, self, args) => {
    let src = '';
    try { const h = args[1]; src = h instanceof Function ? L.fnToString(h) : h && h.handleEvent ? L.fnToString(h.handleEvent) : String(h); } catch (_) {}
    let hit = reT.test(String(args[0])) && reP.test(src);
    if (hit && o.elements) {
      if (o.elements === 'window') hit = self === window; else if (o.elements === 'document') hit = self === document;
      else { try { hit = self instanceof Element && self.matches(o.elements); } catch (_) { hit = false; } }
    }
    return hit ? undefined : Reflect.apply(t, self, args);
  };
  L.patch('EventTarget.prototype.addEventListener', handler);
  for (const x of ['document', 'window']) {
    const obj = window[x];
    if (obj && Object.prototype.hasOwnProperty.call(obj, 'addEventListener')) L.patch(x + '.addEventListener', handler);
  }
}

/// prevent-fetch-core.fn
function preventFetchCore(props, body, type) {
  const L = plumaLib();
  const match = L.reqMatcher(props);
  if (!props) return;
  const text = body === undefined || body === '' || body === 'emptyStr' ? '' : body === 'emptyObj' ? '{}' : body === 'emptyArr' ? '[]' : body === 'true' || body === 'false' ? body
    : /^length:/.test(body) ? 'x'.repeat(Math.min(parseInt(body.slice(7), 10) || 0, 100000)) : body;
  let extra = {};
  if (type && type[0] === '{') { try { extra = L.parse(type); } catch (_) {} } else if (type) extra = { type };
  L.patch('fetch', (t, self, args) => {
    let d;
    try { d = L.fetchDetails(args); } catch (_) { return Reflect.apply(t, self, args); }
    if (!match(d)) return Reflect.apply(t, self, args);
    const r = new Response(text, { status: 200, statusText: 'OK' });
    try { Object.defineProperty(r, 'url', { value: new URL(d.url, location.href).href }); } catch (_) {}
    for (const k of Object.keys(extra)) { try { const v = extra[k]; Object.defineProperty(r, k, { value: v }); } catch (_) {} }
    return Promise.resolve(r);
  });
}

/// no-fetch-if.js prevent-fetch.js
function noFetchIf(props, body, type) {
  const safe = /^(|emptyObj|emptyArr|emptyStr|true|false|length:\d+)$/;
  preventFetchCore(props, safe.test(body || '') ? body : '', type);
}

/// !trusted-prevent-fetch.js
function trustedPreventFetch(props, body, type) { preventFetchCore(props, body, type); }

/// prevent-xhr-core.fn
function preventXhrCore(props, body) {
  const L = plumaLib();
  if (!props || !window.XMLHttpRequest) return;
  const match = L.reqMatcher(props);
  const text = body === 'emptyObj' ? '{}' : body === 'emptyArr' ? '[]' : /^length:/.test(body || '') ? 'x'.repeat(Math.min(parseInt(body.slice(7), 10) || 0, 100000)) : body === 'emptyStr' ? '' : body || '';
  const proto = XMLHttpRequest.prototype, hit = new WeakMap();
  proto.open = new Proxy(proto.open, { apply(t, self, a) { try { const d = { method: String(a[0]), url: String(a[1]) }; if (match(d)) hit.set(self, d); else hit.delete(self); } catch (_) {} return Reflect.apply(t, self, a); } });
  proto.send = new Proxy(proto.send, { apply(t, self, a) {
    const d = hit.get(self);
    if (!d) return Reflect.apply(t, self, a);
    let resp = text;
    try {
      if (self.responseType === 'json') resp = text ? L.parse(text) : {};
      else if (self.responseType === 'arraybuffer') resp = new TextEncoder().encode(text).buffer;
      else if (self.responseType === 'blob') resp = new Blob([text]);
      else if (self.responseType === 'document') resp = new DOMParser().parseFromString(text, 'text/html');
    } catch (_) {}
    const def = (k, v) => { try { Object.defineProperty(self, k, { configurable: true, value: v }); } catch (_) {} };
    def('readyState', 4); def('status', 200); def('statusText', 'OK'); def('response', resp);
    if (self.responseType === '' || self.responseType === 'text') def('responseText', text);
    try { def('responseURL', new URL(d.url, location.href).href); } catch (_) {}
    L.setTimeout(() => { for (const e of ['readystatechange', 'load', 'loadend']) self.dispatchEvent(e === 'readystatechange' ? new Event(e) : new ProgressEvent(e)); }, 1);
    return undefined;
  } });
}

/// no-xhr-if.js prevent-xhr.js
function noXhrIf(props, body) {
  const safe = /^(|emptyObj|emptyArr|emptyStr|true|false|length:\d+)$/;
  preventXhrCore(props, safe.test(body || '') ? body : '');
}

/// !trusted-prevent-xhr.js
function trustedPreventXhr(props, body) { preventXhrCore(props, body); }

/// noeval-if.js prevent-eval-if.js
function noEvalIf(needle) {
  const L = plumaLib(), re = L.re(needle);
  L.patch('eval', (t, self, args) => re.test(String(args[0])) ? undefined : Reflect.apply(t, self, args));
}

/// noeval.js silent-noeval.js noeval-silent.js
function noEval() { plumaLib().patch('eval', () => undefined); }

/// json-prune.js
function jsonPrune(paths, needles, stackNeedle) {
  const L = plumaLib();
  const prune = L.words(paths), need = L.words(needles), st = stackNeedle ? L.matcher(stackNeedle) : null;
  if (!prune.length) return;
  const edit = (o) => {
    try { if (o && typeof o === 'object' && need.every((n) => L.has(o, n)) && (!st || st(L.stack()))) L.prune(o, prune); } catch (_) {}
    return o;
  };
  L.patch('JSON.parse', (t, self, args) => edit(Reflect.apply(t, self, args)));
  L.patch('Response.prototype.json', (t, self, args) => Reflect.apply(t, self, args).then(edit));
}

/// json-prune-text.fn
function jsonPruneText(paths, needles) {
  const L = plumaLib(), prune = L.words(paths), need = L.words(needles);
  return (text) => {
    try { const o = L.parse(text); if (o && typeof o === 'object' && need.every((n) => L.has(o, n)) && L.prune(o, prune)) return L.str(o); } catch (_) {}
    return text;
  };
}

/// json-prune-fetch-response.js
function jsonPruneFetchResponse(paths, needles, ...rest) {
  const L = plumaLib();
  L.editFetch(L.reqMatcher(L.opts(rest).propsToMatch), jsonPruneText(paths, needles));
}

/// json-prune-xhr-response.js
function jsonPruneXhrResponse(paths, needles, ...rest) {
  const L = plumaLib();
  L.editXhr(L.reqMatcher(L.opts(rest).propsToMatch), jsonPruneText(paths, needles));
}

/// replace-text.fn
function replaceText(pattern, replacement) {
  const L = plumaLib();
  if (pattern === '*') return () => replacement;
  const m = /^\/(.+)\/([gimsuy]*)$/.exec(pattern);
  let re;
  // Como no uBlock Origin: regex sem flags vale com `gms` (as respostas do YouTube têm várias linhas).
  try { re = m ? new RegExp(m[1], m[2] || 'gms') : new RegExp(pattern.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), 'g'); } catch (_) { return (t) => t; }
  const rep = m ? replacement || '' : (replacement || '').replace(/\$/g, '$$$$');
  return (t) => t.replace(re, rep);
}

/// !trusted-replace-fetch-response.js trusted-rpfr.js
function trustedReplaceFetchResponse(pattern, replacement, props) {
  const L = plumaLib();
  if (pattern) L.editFetch(L.reqMatcher(props), replaceText(pattern, replacement));
}

/// !trusted-replace-xhr-response.js
function trustedReplaceXhrResponse(pattern, replacement, props) {
  const L = plumaLib();
  if (pattern) L.editXhr(L.reqMatcher(props), replaceText(pattern, replacement));
}

/// xml-prune.js
function xmlPrune(selector, check, urlPattern) {
  const L = plumaLib(), url = L.re(urlPattern);
  if (!selector) return;
  const xp = /^xpath\((.+)\)$/.exec(selector);
  const edit = (text) => {
    if (!/^\s*</.test(text)) return text;
    try {
      const doc = new DOMParser().parseFromString(text, 'text/xml');
      if (doc.querySelector('parsererror') || (check && !doc.querySelector(check))) return text;
      const del = [];
      if (xp) { const r = doc.evaluate(xp[1], doc, null, XPathResult.UNORDERED_NODE_SNAPSHOT_TYPE, null); for (let i = 0; i < r.snapshotLength; i++) del.push(r.snapshotItem(i)); }
      else del.push(...doc.querySelectorAll(selector));
      if (!del.length) return text;
      for (const n of del) { if (n.nodeType === 2) n.ownerElement.removeAttribute(n.nodeName); else n.remove(); }
      return new XMLSerializer().serializeToString(doc);
    } catch (_) { return text; }
  };
  const match = (d) => url.test(d.url);
  L.editFetch(match, edit); L.editXhr(match, edit);
}

/// m3u-prune.js
function m3uPrune(pattern, urlPattern) {
  const L = plumaLib(), url = L.re(urlPattern), re = L.re(pattern);
  if (!pattern) return;
  const edit = (text) => {
    if (!/^\s*#EXTM3U/.test(text)) return text;
    const lines = text.split(/\r?\n/), out = [];
    for (let i = 0; i < lines.length; i++) {
      if (!re.test(lines[i])) { out.push(lines[i]); continue; }
      if (lines[i].startsWith('#')) { while (i + 1 < lines.length && lines[i + 1].startsWith('#') && !/^#EXTINF/.test(lines[i + 1])) i++; if (/^#EXTINF/.test(lines[i + 1] || '')) i += 2; else if (!/^#/.test(lines[i + 1] || '#')) i++; }
      else while (out.length && /^#(EXTINF|EXT-X-DISCONTINUITY)/.test(out[out.length - 1])) out.pop();
    }
    return out.join('\n');
  };
  const match = (d) => url.test(d.url);
  L.editFetch(match, edit); L.editXhr(match, edit);
}

/// set-node-text.fn
function setNodeText(n, text) {
  // Sites com Trusted Types (YouTube) recusam texto comum num <script>, até o vazio: a gravação
  // dá erro e o script roda inteiro. Vale para trocar e para apagar.
  let v = text;
  try { if (window.trustedTypes && n.nodeName === 'SCRIPT') v = plumaPolicy().createScript(text); } catch (_) {}
  try { n.textContent = v; } catch (_) {}
}

/// node-text.fn
function nodeText(nodeName, act) {
  const L = plumaLib(), name = L.re(nodeName, 'i'), exact = !/^\//.test(nodeName || '');
  const is = (n) => exact ? n.nodeName.toLowerCase() === String(nodeName).toLowerCase() : name.test(n.nodeName);
  const visit = (n) => {
    if (is(n)) act(n);
    if (n.childNodes && n.nodeType === 1 && n.nodeName !== 'SCRIPT') for (const c of n.childNodes) visit(c);
  };
  // O observador entrega o script antes de ele executar: dá tempo de esvaziá-lo.
  const mo = new MutationObserver((ms) => { for (const m of ms) for (const n of m.addedNodes) visit(n); });
  mo.observe(document, { childList: true, subtree: true });
  if (document.documentElement) visit(document.documentElement);
  const stop = () => L.setTimeout(() => mo.disconnect(), 3000);
  if (document.readyState === 'complete') stop(); else addEventListener('load', stop, { once: true });
}

/// remove-node-text.js rmnt.js
function removeNodeText(nodeName, includes, ...rest) {
  const L = plumaLib(), re = L.re(includes, 's'), o = L.opts(rest), ex = o.excludes ? L.re(o.excludes, 's') : null;
  if (!nodeName) return;
  nodeText(nodeName, (n) => { const t = n.textContent; if (t && re.test(t) && !(ex && ex.test(t))) setNodeText(n, ''); });
}

/// !trusted-replace-node-text.js trusted-rpnt.js replace-node-text.js rpnt.js
function replaceNodeText(nodeName, pattern, replacement, ...rest) {
  const L = plumaLib(), o = L.opts(rest), inc = o.includes || o.condition, reI = inc ? L.re(inc, 's') : null, ex = o.excludes ? L.re(o.excludes, 's') : null;
  if (!nodeName || !pattern) return;
  const rep = replaceText(pattern, replacement);
  let left = parseInt(o.sedCount, 10) || Infinity;
  nodeText(nodeName, (n) => {
    const t = n.textContent;
    if (!t || left <= 0 || (reI && !reI.test(t)) || (ex && ex.test(t))) return;
    let out = rep(t);
    if (out === t) return;
    left--;
    setNodeText(n, out);
  });
}

/// policy.fn
function plumaPolicy() {
  if (!plumaPolicy.p) plumaPolicy.p = window.trustedTypes.createPolicy('pluma-' + plumaLib().token, { createScript: (s) => s, createHTML: (s) => s });
  return plumaPolicy.p;
}

/// remove-attr.js ra.js
function removeAttr(names, selector, how) {
  const L = plumaLib(), list = (names || '').split(/\s*\|\s*/).filter(Boolean);
  if (!list.length) return;
  const sel = selector || list.map((a) => `[${CSS.escape(a)}]`).join(',');
  L.watch(() => { for (const n of document.querySelectorAll(sel)) for (const a of list) if (n.hasAttribute(a)) n.removeAttribute(a); }, /stay/.test(how || '') ? 0 : 20000);
}

/// remove-class.js rc.js
function removeClass(names, selector, how) {
  const L = plumaLib(), list = (names || '').split(/\s*\|\s*/).filter(Boolean);
  if (!list.length) return;
  const sel = selector || list.map((a) => '.' + CSS.escape(a)).join(',');
  L.watch(() => { for (const n of document.querySelectorAll(sel)) n.classList.remove(...list); }, /stay/.test(how || '') ? 0 : 20000);
}

/// set-attr-core.fn
function setAttrCore(selector, attr, value) {
  if (!selector || !attr) return;
  plumaLib().watch(() => {
    for (const n of document.querySelectorAll(selector)) {
      const v = /^\[.+\]$/.test(value || '') ? n.getAttribute(value.slice(1, -1)) || '' : value || '';
      if (n.getAttribute(attr) !== v) n.setAttribute(attr, v);
    }
  }, 30000);
}

/// set-attr.js
function setAttr(selector, attr, value) { if (/^(|true|false|\d{1,5}|\[.+\])$/.test(value || '')) setAttrCore(selector, attr, value); }

/// !trusted-set-attr.js
function trustedSetAttr(selector, attr, value) { setAttrCore(selector, attr, value); }

/// storage.fn
function setStorage(which, key, value, trusted) {
  const L = plumaLib();
  if (!key) return;
  try {
    const st = window[which];
    if (value === '$remove$') { const re = /^\/.+\/$/.test(key) ? L.re(key) : null; for (const k of Object.keys(st)) if (re ? re.test(k) : k === key) st.removeItem(k); return; }
    let v = value === undefined || value === 'emptyStr' || value === "''" ? '' : value === 'emptyArr' ? '[]' : value === 'emptyObj' ? '{}' : value;
    if (trusted) v = v.replace(/\$now\$/g, Date.now()).replace(/\$currentDate\$/g, Date()).replace(/\$currentISODate\$/g, new Date().toISOString());
    else if (!/^(|\[\]|\{\}|undefined|true|false|null|yes|no|on|off|accept|accepted|reject|rejected|allow|deny|done|-?\d{1,5})$/i.test(v)) return;
    st.setItem(key, v);
  } catch (_) {}
}

/// set-local-storage-item.js
function setLocalStorageItem(k, v) { setStorage('localStorage', k, v, false); }

/// set-session-storage-item.js
function setSessionStorageItem(k, v) { setStorage('sessionStorage', k, v, false); }

/// !trusted-set-local-storage-item.js
function trustedSetLocalStorageItem(k, v) { setStorage('localStorage', k, v, true); }

/// !trusted-set-session-storage-item.js
function trustedSetSessionStorageItem(k, v) { setStorage('sessionStorage', k, v, true); }

/// cookie.fn
function writeCookie(name, value, path, days, domain, reload) {
  if (!name) return;
  const has = () => document.cookie.split(/;\s*/).some((c) => c === `${name}=${value}`);
  if (has()) return;
  let c = `${name}=${value}; path=${path === 'none' ? location.pathname : path || '/'}`;
  if (days) c += `; expires=${new Date(Date.now() + days * 864e5).toUTCString()}`;
  if (domain) c += `; domain=${domain}`;
  if (location.protocol === 'https:') c += '; Secure';
  try { document.cookie = c; if (reload && has()) location.reload(); } catch (_) {}
}

/// set-cookie.js
function setCookie(name, value, path, ...rest) {
  if (!/^(|true|false|t|f|yes|y|no|n|ok|on|off|accept|accepted|notaccepted|reject|rejected|allow|allowed|deny|denied|disallow|disallowed|enable|enabled|disable|disabled|necessary|required|essential|approved|checked|unchecked|hide|hidden|show|dismiss|dismissed|close|closed|open|done|\d{1,5})$/i.test(value || '')) return;
  writeCookie(name, value, path, 0, plumaLib().opts(rest).domain, plumaLib().opts(rest).reload);
}

/// !trusted-set-cookie.js
function trustedSetCookie(name, value, expires, path, ...rest) {
  const L = plumaLib(), o = L.opts(rest);
  const v = (value || '').replace(/\$now\$/g, Date.now()).replace(/\$currentDate\$/g, encodeURIComponent(Date())).replace(/\$currentISODate\$/g, new Date().toISOString());
  writeCookie(name, v, path, expires === '1day' ? 1 : expires === '1year' ? 365 : (parseInt(expires, 10) || 0) / 86400, o.domain, o.reload);
}

/// remove-cookie.js cookie-remover.js
function removeCookie(needle) {
  const re = plumaLib().re(needle);
  const run = () => {
    for (const c of document.cookie.split(';')) {
      const name = c.split('=')[0].trim();
      if (!name || !re.test(name)) continue;
      const host = location.hostname;
      for (const d of ['', `; domain=${host}`, `; domain=.${host}`, `; domain=.${host.replace(/^www\./, '')}`, `; domain=.${host.split('.').slice(-2).join('.')}`])
        document.cookie = `${name}=; expires=Thu, 01 Jan 1970 00:00:00 GMT; path=/${d}`;
    }
  };
  run(); addEventListener('beforeunload', run);
}

/// href-sanitizer.js
function hrefSanitizer(selector, source) {
  if (!selector) return;
  const src = source || 'text';
  const clean = (a) => {
    let v = '';
    if (src === 'text') v = a.textContent.trim().replace(/^[^\x21-\x7e]+/, '').replace(/…$/, '');
    else if (/^\[.+\]$/.test(src)) v = a.getAttribute(src.slice(1, -1)) || '';
    else if (src[0] === '?') {
      try { v = new URL(a.href).searchParams.get(src.slice(1).split(/\s+/)[0]) || ''; if (/-base64/.test(src)) v = atob(v); } catch (_) { v = ''; }
    }
    if (!/^https?:\/\//.test(v)) return;
    try { const u = new URL(v); if (u.href !== a.href) a.href = u.href; } catch (_) {}
  };
  plumaLib().watch(() => { for (const a of document.querySelectorAll(selector)) if (a.localName === 'a') clean(a); });
}

/// nowebrtc.js
function noWebRtc() {
  const N = function () {};
  N.prototype = { close() {}, createDataChannel() {}, createOffer() { return new Promise(() => {}); }, setRemoteDescription() { return Promise.resolve(); }, addEventListener() {}, toString() { return '[object RTCPeerConnection]'; } };
  for (const k of ['RTCPeerConnection', 'webkitRTCPeerConnection']) if (k in window) { try { window[k] = N; } catch (_) {} }
}

/// refresh-defuser.js prevent-refresh.js
function refreshDefuser(delay) {
  const go = () => { const m = document.querySelector('meta[http-equiv="refresh" i][content]'); if (!m) return; const s = parseInt(delay || m.content, 10) || 0; m.remove(); setTimeout(() => window.stop(), Math.max(s * 1000 - 500, 0)); };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', go, { once: true }); else go();
}

/// window.name-defuser.js
function windowNameDefuser() { if (window === window.top) window.name = ''; }

/// disable-newtab-links.js
function disableNewtabLinks() {
  document.addEventListener('click', (e) => { const a = e.target.closest && e.target.closest('a[target="_blank"]'); if (a) e.preventDefault(); }, true);
}

/// prevent-innerHTML.js
function preventInnerHTML(selector, pattern) {
  const L = plumaLib(), m = L.matcher(pattern), d = Object.getOwnPropertyDescriptor(Element.prototype, 'innerHTML');
  if (!d || !d.set) return;
  Object.defineProperty(Element.prototype, 'innerHTML', { ...d, set(v) {
    let hit = m(v);
    if (hit && selector) { try { hit = this.matches(selector); } catch (_) { hit = false; } }
    if (!hit) d.set.call(this, v);
  } });
}

/// spoof-css.js
function spoofCss(selector, ...pairs) {
  const L = plumaLib(), map = {};
  if (!selector) return;
  for (let i = 0; i + 1 < pairs.length; i += 2) map[pairs[i]] = pairs[i + 1];
  const camel = (s) => s.replace(/-([a-z])/g, (_, c) => c.toUpperCase());
  const is = (n) => { try { return n.matches(selector); } catch (_) { return false; } };
  L.patch('getComputedStyle', (t, self, args) => {
    const st = Reflect.apply(t, self, args);
    if (!args[0] || !is(args[0])) return st;
    return new Proxy(st, { get(o, k) {
      if (k === 'getPropertyValue') return (p) => p in map ? map[p] : o.getPropertyValue(p);
      for (const p of Object.keys(map)) if (k === p || k === camel(p)) return map[p];
      const v = o[k]; return typeof v === 'function' ? v.bind(o) : v;
    } });
  });
  const px = (v) => parseFloat(v) || 0;
  if (map.height || map.width) L.patch('Element.prototype.getBoundingClientRect', (t, self, args) => {
    const r = Reflect.apply(t, self, args);
    if (!is(self)) return r;
    return new DOMRect(r.x, r.y, map.width ? px(map.width) : r.width, map.height ? px(map.height) : r.height);
  });
}

/// !trusted-click-element.js
function trustedClickElement(selectors, match, delay) {
  const L = plumaLib(), list = (selectors || '').split(/\s*,\s*(?![^\[]*\])/).filter(Boolean);
  if (match) {
    const ok = match.split(/\s*,\s*/).every((c) => { const not = c[0] === '!', s = not ? c.slice(1) : c, i = s.indexOf(':'), re = L.re(s.slice(i + 1)); const src = s.startsWith('cookie') ? document.cookie : Object.keys(localStorage).join(';'); return re.test(src) !== not; });
    if (!ok) return;
  }
  let i = 0;
  const end = Date.now() + 10000;
  const step = () => {
    if (i >= list.length || Date.now() > end) return;
    let n = null;
    try { n = document.querySelector(list[i]); } catch (_) { i++; }
    if (n) { n.click(); i++; }
    L.setTimeout(step, 150);
  };
  L.setTimeout(step, parseInt(delay, 10) || 1);
}

/// !trusted-replace-argument.js
function trustedReplaceArgument(chain, pos, raw, ...rest) {
  const L = plumaLib(), o = L.opts(rest), cond = o.condition ? L.re(o.condition) : null, idx = parseInt(pos, 10);
  if (!chain || isNaN(idx)) return;
  const rp = /^repl:\/(.+)\/(.*)\/([gims]*)$/.exec(raw || '');
  const edit = (v) => {
    if (cond && !cond.test(typeof v === 'function' ? L.fnToString(v) : String(v))) return v;
    if (rp) return String(v).replace(new RegExp(rp[1], rp[3]), rp[2]);
    return L.trusted(raw);
  };
  const at = (a) => idx < 0 ? a.length + idx : idx;
  L.patch(chain, (t, self, a) => { if (at(a) in a) a[at(a)] = edit(a[at(a)]); return Reflect.apply(t, self, a); },
    (t, a, nt) => { if (at(a) in a) a[at(a)] = edit(a[at(a)]); return Reflect.construct(t, a, nt); });
}

/// !trusted-override-element-method.js
function trustedOverrideElementMethod(path, selector, how) {
  const L = plumaLib();
  L.patch(path, (t, self, a) => {
    let hit = false;
    try { hit = !selector || self.matches(selector); } catch (_) {}
    if (!hit) return Reflect.apply(t, self, a);
    if (how === 'throw') throw new ReferenceError();
    return how ? L.trusted(how) : undefined;
  });
}

/// !trusted-suppress-native-method.js
function trustedSuppressNativeMethod(path, signature, how, stackNeedle) {
  const L = plumaLib(), st = stackNeedle ? L.re(stackNeedle) : null;
  const conds = (signature || '').split(/\s*\|\s*/).map((c) => {
    if (c === '') return () => true;
    const q = /^"(.*)"$/.exec(c);
    if (q) { const re = L.re(q[1]); return (v) => typeof v === 'string' && re.test(v); }
    if (/^\/.+\/$/.test(c)) { const re = L.re(c); return (v) => re.test(v instanceof Event ? v.type : String(v)); }
    return (v) => (v instanceof Event ? v.type : String(v)) === c;
  });
  // "click|mousedown|..." para dispatchEvent = alternativas do mesmo argumento.
  const alt = /dispatchEvent$/.test(path);
  L.patch(path, (t, self, a) => {
    let hit = false;
    try { hit = alt ? conds.some((c) => c(a[0])) : conds.every((c, i) => c(a[i])); } catch (_) {}
    if (!hit || (st && !st.test(L.stack()))) return Reflect.apply(t, self, a);
    if (how === 'prevent') return undefined;
    return L.abort();
  });
}

/// !trusted-prevent-dom-bypass.js
function trustedPreventDomBypass(path, target) {
  // Impede que a página pegue funções "limpas" de dentro de um iframe recém-criado.
  const L = plumaLib();
  L.patch(path, (t, self, a) => {
    const r = Reflect.apply(t, self, a);
    for (const n of a) {
      try {
        const w = n instanceof HTMLIFrameElement ? n.contentWindow : null;
        if (!w || w.location.href !== 'about:blank') continue;
        if (target) { const k = target.split('.'); let o = w, s = window; while (k.length > 1) { const p = k.shift(); o = o[p]; s = s[p]; } o[k[0]] = s[k[0]]; }
        else Object.defineProperty(n, 'contentWindow', { value: window });
      } catch (_) {}
    }
    return r;
  });
}

/// nobab.js bab-defuser.js prevent-bab.js
function noBab() {
  const L = plumaLib(), sig = [/blockadblock/i, /babasbm/i, /getItem\('babn'\)/, /\.adblock\b.*\bonDetected/i];
  const bad = (s) => sig.some((r) => r.test(s));
  L.patch('setTimeout', (t, self, a) => typeof a[0] === 'string' && /\.bab_elementid.$/.test(a[0]) ? 0 : Reflect.apply(t, self, a));
  L.patch('eval', (t, self, a) => bad(String(a[0])) ? undefined : Reflect.apply(t, self, a));
}

/// nofab.js fuckadblock.js-3.2.0 prevent-fab-3.2.0.js
function noFab() {
  const F = function () {};
  for (const k of ['check', 'clearEvent', 'emitEvent', 'setOption', 'options', 'on', 'onDetected']) F.prototype[k] = function () { return this; };
  F.prototype.onNotDetected = function (fn) { if (typeof fn === 'function') setTimeout(fn, 1); return this; };
  F.prototype.on = function (detected, fn) { if (!detected && typeof fn === 'function') setTimeout(fn, 1); return this; };
  const one = new F();
  for (const [k, v] of [['FuckAdBlock', F], ['BlockAdBlock', F], ['SniffAdBlock', F], ['fuckAdBlock', one], ['blockAdBlock', one], ['sniffAdBlock', one]])
    { try { Object.defineProperty(window, k, { get: () => v, set() {} }); } catch (_) { window[k] = v; } }
}

/// popads-dummy.js popads.net.js prevent-popads-net.js
function popadsDummy() {
  const L = plumaLib();
  for (const k of ['PopAds', 'popns']) { try { delete window[k]; Object.defineProperty(window, k, { get: L.abort, set: L.abort }); } catch (_) {} }
}

/// pluma-youtube-keep.js
function plumaYoutubeKeep() {
  // O YouTube manda o vídeo liberado e a própria página o troca por erro, em dois casos:
  // 1. veio junto a ordem de tapar o player (`bkaEnforcementMessageViewModel`);
  // 2. a resposta não bate com a lista do que deveria estar nela (código 282054944).
  // Por isso a ordem fica onde está (tirá-la causa o caso 2) e só a troca é recusada.
  // Erro que já vem do servidor não passa por aqui: continua aparecendo.
  const L = plumaLib(true);
  const swapped = (v) => {
    const e = v && v.errorScreen;
    if (!e) return false;
    if (e.enforcementMessageViewModel) return true;
    try { return L.str(e.playerErrorMessageRenderer.subreason).includes('282054944'); } catch (_) { return false; }
  };
  const lock = (o, k, refuse) => {
    const d = Object.getOwnPropertyDescriptor(o, k);
    if (!d || !d.configurable || d.get) return;
    let v = d.value;
    Object.defineProperty(o, k, { configurable: true, enumerable: true, get: () => v, set: (n) => { if (!refuse(n)) v = n; } });
  };
  const keep = (o) => {
    try {
      if (!o || typeof o !== 'object' || !o.playabilityStatus) return;
      quiet(o);
      if (o.playabilityStatus.status !== 'OK') return;
      lock(o, 'playabilityStatus', swapped);
      lock(o, 'videoDetails', (n) => n === undefined);
    } catch (_) {}
  };
  // A mesma ordem pode vir como aviso em janela ("depois de 3 vídeos"), que pausa o vídeo. A página
  // só abre a janela se a mensagem não for "dentro do player", e olha antes este outro campo.
  const PLAYER = 'ENFORCEMENT_MESSAGE_VIEW_MODEL_DISPLAY_TYPE_PLAYER';
  const quiet = (o) => {
    try {
      const m = o.auxiliaryUi.messageRenderers, w = m.bkaEnforcementMessageViewModel;
      if (w && w.displayType !== PLAYER && !m.enforcementMessageViewModel) {
        Object.defineProperty(m, 'enforcementMessageViewModel', { configurable: true, enumerable: false, value: { displayType: PLAYER } });
      }
    } catch (_) {}
  };
  const each = (o) => { if (o && typeof o === 'object') { keep(o); keep(o.playerResponse); } };
  const edit = (o) => { if (Array.isArray(o)) { if (o.length < 50) o.forEach(each); } else each(o); return o; };
  L.patch('JSON.parse', (t, self, args) => edit(Reflect.apply(t, self, args)));
  L.patch('Response.prototype.json', (t, self, args) => Reflect.apply(t, self, args).then(edit));
  L.trap(window, 'ytInitialPlayerResponse.playabilityStatus', keep);
}

/// pluma-youtube.js
function plumaYoutube() {
  // Rede de segurança, em dois sentidos:
  // 1. se um anúncio de vídeo começar mesmo assim, silencia e pula na hora;
  // 2. se UM vídeo ficar muito tempo sem sair do lugar, as regras pararam de combinar com o
  //    YouTube: recarrega esse vídeo em modo suave (só o item 1). Vídeo tocando vale mais que
  //    regra. Ao sair dele, a página recarrega com as regras de volta.
  // Cuidado: o player recomeçar é normal. As regras do uBlock recarregam o vídeo 2 ou 3 vezes a
  // cada troca de vídeo; por isso só conta o que acontece dentro de um mesmo vídeo.
  const L = plumaLib(true), gentle = plumaGentle();
  const TICK = 400, NUDGE = 2500, GIVE_UP = 25000, RESTARTS = 12;
  const mutes = new WeakMap(), seen = new WeakSet();
  let cur = null, moved = 0, last = -1, held = 0, waited = 0, restarts = 0, nudged = false, covered = null;
  const uncover = () => { if (covered) { covered.style.removeProperty('display'); covered = null; } };
  const giveUp = () => { if (!gentle && plumaGentle(true)) location.reload(); };
  const skipAd = (p) => {
    const v = p.querySelector('video');
    if (!v) return;
    if (!p.classList.contains('ad-showing')) {
      if (mutes.has(v)) { v.muted = mutes.get(v); mutes.delete(v); }
      return;
    }
    if (!mutes.has(v)) mutes.set(v, v.muted);
    v.muted = true;
    const b = p.querySelector('.ytp-skip-ad-button, .ytp-ad-skip-button, .ytp-ad-skip-button-modern');
    if (b) b.click();
    // Só pula para o fim; acelerar o vídeo aparece nas estatísticas que o YouTube coleta.
    if (isFinite(v.duration) && v.duration > 0 && v.currentTime < v.duration - 0.2) v.currentTime = v.duration - 0.1;
  };
  // Eventos ouvidos no documento: o YouTube troca o elemento do player durante a carga.
  // (As prévias que tocam ao passar o mouse têm outro player e não contam.)
  document.addEventListener('emptied', (e) => {
    if (e.target && e.target.closest && e.target.closest('#movie_player')) restarts++;
  }, true);
  const mo = new MutationObserver((ms) => { for (const m of ms) skipAd(m.target); });
  setInterval(() => {
    // O principal e as prévias: qualquer um deles pode mostrar anúncio.
    for (const p of document.querySelectorAll('.html5-video-player')) {
      if (!seen.has(p)) { seen.add(p); mo.observe(p, { attributes: true, attributeFilter: ['class'] }); }
      skipAd(p);
    }
    const id = plumaVideoId();
    if (gentle && id !== gentle) { location.reload(); return; }
    if (id !== cur) { uncover(); cur = id; moved = held = waited = restarts = 0; last = -1; nudged = false; }
    const p = document.getElementById('movie_player'), v = p && p.querySelector('video');
    if (!id || !v || !p.getPlayerState || document.visibilityState !== 'visible' || p.classList.contains('ad-showing')) { held = 0; return; }
    // Quanto o vídeo andou de verdade (pular de posição não conta).
    const t = v.currentTime;
    if (last >= 0 && t > last && t - last < 3) moved += t - last;
    last = t;
    // Recusado e depois aceito com outra identidade: o vídeo anda, mas o YouTube deixa a tela de
    // erro por cima dele. Só sai com o vídeo andando de verdade.
    const page = document.querySelector('ytd-watch-flexy[player-unavailable]');
    if (page) uncover(); // erro novo: a mensagem volta a aparecer
    if (page && moved > 0.5 && p.getPlayerState() === 1 && ((p.getPlayerResponse && p.getPlayerResponse() || {}).playabilityStatus || {}).status === 'OK') {
      try { if ('playerUnavailable' in page) page.playerUnavailable = false; } catch (_) {}
      page.removeAttribute('player-unavailable');
      covered = page.querySelector('#error-screen');
      if (covered) covered.style.setProperty('display', 'none', 'important');
    }
    if (moved > 1) return;
    // Estado 3 = carregando, e nada do vídeo chegou: é o YouTube segurando por causa do bloqueio.
    const st = (p.getStatsForNerds && p.getStatsForNerds()) || {};
    if (p.getPlayerState() !== 3 || st.resolution !== '0x0') { held = 0; } else { held += TICK; waited += TICK; }
    // As regras do uBlock só reagem quando o próprio YouTube avisa ("Está passando por
    // interrupções?"). Se o aviso não vier logo, damos o mesmo sinal, uma vez por vídeo.
    if (held > NUDGE && !nudged && st.buffer_health_seconds === '0.00 s') {
      nudged = true;
      try { new Map().has('onSnackbarMessage'); } catch (_) {}
      const n = document.createElement('i');
      document.documentElement.appendChild(n);
      n.remove();
    }
    if (waited > GIVE_UP || (restarts >= RESTARTS && waited > GIVE_UP / 2)) giveUp();
  }, TICK);
}
