// Pluma — substitutos inofensivos para scripts de anúncio (`$redirect=` nas listas).
// Implementação própria. A página recebe a API que esperava, mas nada é carregado nem medido:
// evita sites quebrados e telas de "desative o bloqueador".
// Cada bloco: `/// nome apelido ...`.

/// noop.js noopjs blank-js
(function () {})();

/// doubleclick_instream_ad_status.js doubleclick.net/instream/ad_status.js
// O YouTube carrega este arquivo para saber se há bloqueador: ele só marca "anúncios ok".
(function () { window.google_ad_status = 1; })();

/// googletagservices_gpt.js googletagservices.com/gpt.js googletagservices-gpt
(function () {
  const noop = function () {}, self = function () { return this; }, nul = () => null, arr = () => [];
  const chain = (names, extra) => { const o = {}; for (const n of names) o[n] = self; return Object.assign(o, extra); };
  const pubads = chain(['addEventListener', 'removeEventListener', 'set', 'setTargeting', 'clearTargeting', 'setCategoryExclusion', 'clearCategoryExclusions', 'setPrivacySettings', 'setRequestNonPersonalizedAds', 'setPublisherProvidedId', 'setLocation', 'setSafeFrameConfig', 'setCookieOptions', 'setTagForChildDirectedTreatment', 'setTagForUnderAgeOfConsent', 'setVideoContent'],
    { clear: () => true, collapseEmptyDivs: () => true, disableInitialLoad: noop, display: noop, enableAsyncRendering: () => true, enableLazyLoad: noop, enableSingleRequest: () => true, enableSyncRendering: () => true, enableVideoAds: noop, get: nul, getAttributeKeys: arr, getSlots: arr, getTargeting: arr, getTargetingKeys: arr, refresh: noop, updateCorrelator: noop, definePassback: () => slot(), isInitialLoadDisabled: () => false });
  const slot = (path, size, id) => chain(['addService', 'clearCategoryExclusions', 'clearTargeting', 'defineSizeMapping', 'set', 'setCategoryExclusion', 'setClickUrl', 'setCollapseEmptyDiv', 'setForceSafeFrame', 'setSafeFrameConfig', 'setTargeting', 'updateTargetingFromMap', 'setConfig'],
    { get: nul, getAdUnitPath: () => path || '', getSlotElementId: () => id || '', getAttributeKeys: arr, getCategoryExclusions: arr, getDomId: () => id || '', getSizes: arr, getSlotId: () => ({ getId: () => id || '', getDomId: () => id || '' }), getTargeting: arr, getTargetingKeys: arr, getResponseInformation: nul });
  const g = window.googletag = window.googletag || {};
  const cmds = g.cmd || [];
  Object.assign(g, {
    apiReady: true, pubadsReady: true, pubads: () => pubads, companionAds: () => chain(['addEventListener'], { enableSyncLoading: noop, setRefreshUnfilledSlots: noop }), content: () => chain(['addEventListener'], { setContent: noop }),
    defineSlot: slot, defineOutOfPageSlot: (p, id) => slot(p, null, id), destroySlots: () => true, disablePublisherConsole: noop, display: noop, enableServices: noop, getVersion: () => '', openConsole: noop, setAdIframeTitle: noop, setConfig: noop, getConfig: () => ({}),
    sizeMapping: () => ({ addSize: self, build: nul }), enums: { OutOfPageFormat: { TOP_ANCHOR: 2, BOTTOM_ANCHOR: 3, REWARDED: 4, INTERSTITIAL: 5 } },
  });
  const run = (f) => { try { f(); } catch (_) {} return 1; };
  g.cmd = { push: (...f) => { f.forEach(run); return f.length; }, length: 0 };
  while (cmds.length) run(cmds.shift());
})();

/// googlesyndication_adsbygoogle.js googlesyndication.com/adsbygoogle.js googlesyndication-adsbygoogle
(function () {
  const a = window.adsbygoogle = { loaded: true, length: 0, push() { this.length += 1; mark(); } };
  const mark = () => {
    for (const n of document.querySelectorAll('.adsbygoogle:not([data-adsbygoogle-status])')) {
      n.setAttribute('data-adsbygoogle-status', 'done'); n.setAttribute('data-ad-status', 'unfilled');
      const f = document.createElement('iframe'); f.id = 'aswift_0'; f.style.cssText = 'height:0!important;width:0!important;border:0!important'; n.appendChild(f);
    }
  };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', mark, { once: true }); else mark();
  void a;
})();

/// google-analytics_analytics.js google-analytics.com/analytics.js google-analytics
(function () {
  const noop = function () {}, tracker = new Proxy({}, { get: (_, k) => k === 'get' ? noop : noop });
  const name = window.GoogleAnalyticsObject || 'ga', old = window[name];
  const ga = function (...a) {
    if (typeof a[0] === 'function') { try { a[0](tracker); } catch (_) {} return; }
    const last = a[a.length - 1];
    if (last && typeof last === 'object' && typeof last.hitCallback === 'function') setTimeout(last.hitCallback, 1);
  };
  ga.create = () => tracker; ga.getByName = () => tracker; ga.getAll = () => [tracker]; ga.remove = noop; ga.loaded = true;
  window[name] = ga;
  for (const q of (old && old.q) || []) ga(...q);
  const dl = window.dataLayer;
  if (dl && dl.hide && typeof dl.hide.end === 'function') dl.hide.end();
})();

/// google-analytics_ga.js google-analytics.com/ga.js
(function () {
  const t = new Proxy({}, { get: () => () => '' });
  window._gaq = { push: (...a) => { for (const f of a) if (typeof f === 'function') try { f(); } catch (_) {} return 0; } };
  window._gat = { _getTracker: () => t, _createTracker: () => t, _getTrackerByName: () => t, _anonymizeIp() {}, _forceSSL() {} };
})();

/// googletagmanager_gtm.js googletagmanager.com/gtm.js googletagmanager-gtm
(function () {
  const dl = window.dataLayer = window.dataLayer || [];
  const call = (o) => { if (o && typeof o === 'object' && typeof o.eventCallback === 'function') setTimeout(o.eventCallback, 1); };
  const push = dl.push;
  dl.push = function (...a) { a.forEach(call); return Array.prototype.push.apply(dl, a); };
  Array.from(dl).forEach(call);
  if (dl.hide && typeof dl.hide.end === 'function') dl.hide.end();
  void push;
})();

/// amazon_apstag.js amazon-adsystem.com/aax2/apstag.js
(function () {
  const cb = (f, v) => { if (typeof f === 'function') setTimeout(() => f(v || []), 1); };
  const old = window.apstag && window.apstag._Q;
  window.apstag = { fetchBids: (_, f) => cb(f), init: (_, f) => cb(f), setDisplayBids() {}, targetingKeys: () => [], renderImp() {}, dpa() {}, rpa() {}, upa() {} };
  for (const [k, a] of old || []) if (k === 'f') window.apstag.fetchBids(...a);
})();

/// prebid-ads.js
window.canRunAds = true; window.isAdBlockActive = false;

/// fingerprint2.js fingerprintjs2
(function () {
  const id = Math.random().toString(36).slice(2).padEnd(32, '0');
  const F = window.Fingerprint2 = function () {};
  F.get = (o, f) => { const c = f || o; setTimeout(() => c([]), 1); };
  F.prototype = { get(o, f) { const c = typeof o === 'function' ? o : f; setTimeout(() => c(id, []), 1); } };
  F.x64hash128 = () => id;
})();

/// scorecardresearch_beacon.js scorecardresearch.com/beacon.js
window.COMSCORE = { purge() { window._comscore = []; }, beacon() {} };

/// chartbeat.js static.chartbeat.com/chartbeat.js
(function () { const n = function () {}; window.pSUPERFLY = { activity: n, virtualPage: n }; })();

/// outbrain-widget.js widgets.outbrain.com/outbrain.js
(function () { const n = function () {}; window.OBR = new Proxy({ extern: new Proxy({}, { get: () => n }) }, { get: (o, k) => o[k] || n }); })();

/// nobab2.js
(function () { const n = function () {}; for (const k of ['BlockAdBlock', 'blockAdBlock']) window[k] = window[k] || n; })();

/// google-ima.js google-ima3
(function () {
  // Interface do SDK de anúncios em vídeo: informa "sem anúncios" e o player segue para o vídeo.
  if (window.google && window.google.ima && window.google.ima.VERSION) return;
  const ima = {};
  const enumOf = (names) => { const o = {}; for (const n of names) o[n] = n.toLowerCase().replace(/_([a-z])/g, (_, c) => c.toUpperCase()); return o; };
  class Target {
    constructor() { this.l = new Map(); }
    addEventListener(t, f, o, ctx) { for (const k of Array.isArray(t) ? t : [t]) { if (!this.l.has(k)) this.l.set(k, []); this.l.get(k).push([f, ctx]); } }
    removeEventListener(t, f) { for (const k of Array.isArray(t) ? t : [t]) this.l.set(k, (this.l.get(k) || []).filter(([x]) => x !== f)); }
    fire(e) { for (const [f, ctx] of this.l.get(e.type) || []) { try { (f.handleEvent || f).call(ctx || f.handleEvent && f || this, e); } catch (_) {} } }
  }
  const loose = (cls) => new Proxy(cls, { construct: (T, a) => new Proxy(new T(...a), { get: (o, k) => k in o ? (typeof o[k] === 'function' ? o[k].bind(o) : o[k]) : typeof k === 'string' && /^(set|is|get|on|expand|collapse|focus|resize|update|skip|pause|resume|init|stop|destroy|clear|discard|configure)/.test(k) ? () => undefined : undefined }) });
  class AdEvent { constructor(type) { this.type = type; } getAd() { return ad; } getAdData() { return {}; } getUserRequestContext() { return {}; } }
  AdEvent.Type = enumOf(['AD_BREAK_READY', 'AD_BUFFERING', 'AD_CAN_PLAY', 'AD_METADATA', 'AD_PROGRESS', 'ALL_ADS_COMPLETED', 'CLICK', 'COMPLETE', 'CONTENT_PAUSE_REQUESTED', 'CONTENT_RESUME_REQUESTED', 'DURATION_CHANGE', 'EXPANDED_CHANGED', 'FIRST_QUARTILE', 'IMPRESSION', 'INTERACTION', 'LINEAR_CHANGE', 'LINEAR_CHANGED', 'LOADED', 'LOG', 'MIDPOINT', 'PAUSED', 'RESUMED', 'SKIPPABLE_STATE_CHANGED', 'SKIPPED', 'STARTED', 'THIRD_QUARTILE', 'USER_CLOSE', 'VIDEO_CLICKED', 'VIDEO_ICON_CLICKED', 'VIEWABLE_IMPRESSION', 'VOLUME_CHANGED', 'VOLUME_MUTED']);
  const ad = new Proxy({}, { get: (_, k) => () => /^is/.test(String(k)) ? false : /^get.*(Ids|Systems|Ads)$/.test(String(k)) ? [] : k === 'getAdPodInfo' ? { getAdPosition: () => 1, getIsBumper: () => false, getMaxDuration: () => -1, getPodIndex: () => 1, getTimeOffset: () => 0, getTotalAds: () => 1 } : /^get(Duration|Height|Width|MinSuggestedDuration|SkipTimeOffset|VastMedia)/.test(String(k)) ? 0 : '' });
  class AdError extends Error { constructor(m) { super(m || 'No ads'); } getErrorCode() { return 1009; } getInnerError() { return null; } getMessage() { return this.message; } getType() { return 'adLoadError'; } getVastErrorCode() { return 303; } }
  AdError.ErrorCode = new Proxy({}, { get: () => 1009 }); AdError.Type = { AD_LOAD: 'adLoadError', AD_PLAY: 'adPlayError' };
  class AdErrorEvent { constructor(e) { this.type = 'adError'; this.e = e; } getError() { return this.e; } getUserRequestContext() { return {}; } }
  AdErrorEvent.Type = { AD_ERROR: 'adError' };
  class AdsManager extends Target {
    getVolume() { return this.v === undefined ? 1 : this.v; } setVolume(v) { this.v = v; }
    getCuePoints() { return []; } getRemainingTime() { return 0; } getAdSkippableState() { return false; } isCustomClickTrackingUsed() { return false; } isCustomPlaybackUsed() { return false; }
    start() {
      const T = AdEvent.Type;
      for (const t of [T.LOADED, T.STARTED, T.CONTENT_RESUME_REQUESTED, T.AD_BUFFERING, T.FIRST_QUARTILE, T.MIDPOINT, T.THIRD_QUARTILE, T.COMPLETE, T.ALL_ADS_COMPLETED]) this.fire(new AdEvent(t));
    }
  }
  class AdsManagerLoadedEvent { constructor(m) { this.type = 'adsManagerLoaded'; this.m = m; } getAdsManager() { return this.m; } getUserRequestContext() { return {}; } }
  AdsManagerLoadedEvent.Type = { ADS_MANAGER_LOADED: 'adsManagerLoaded' };
  const Manager = loose(AdsManager);
  class AdsLoader extends Target {
    contentComplete() {} destroy() {} getSettings() { return ima.settings; } getVersion() { return ima.VERSION; }
    requestAds() { setTimeout(() => this.fire(new AdsManagerLoadedEvent(new Manager())), 1); }
  }
  class AdDisplayContainer { constructor(el) { if (el && el.appendChild) { const d = document.createElement('div'); d.style.cssText = 'display:none!important'; el.appendChild(d); } } initialize() {} destroy() {} }
  class Settings { getCompanionBackfill() { return ''; } getLocale() { return ''; } getPlayerType() { return ''; } getPlayerVersion() { return ''; } getPpid() { return ''; } getNumRedirects() { return 0; } isCookiesEnabled() { return true; } getVpaidMode() { return 0; } }
  const Plain = loose(class {});
  Object.assign(ima, {
    VERSION: '3.700.0', AdEvent, AdError, AdErrorEvent, AdsManagerLoadedEvent, AdsLoader, AdsManager, AdDisplayContainer, ImaSdkSettings: loose(Settings), AdsRequest: class { setAdWillAutoPlay() {} setAdWillPlayMuted() {} setContinuousPlayback() {} }, AdsRenderingSettings: Plain, CompanionAdSelectionSettings: Plain,
    UiElements: { AD_ATTRIBUTION: 'adAttribution', COUNTDOWN: 'countdown' }, ViewMode: { FULLSCREEN: 'fullscreen', NORMAL: 'normal' }, OmidVerificationVendor: {}, OmidAccessMode: {},
  });
  ima.ImaSdkSettings.VpaidMode = { DISABLED: 0, ENABLED: 1, INSECURE: 2 };
  ima.ImaSdkSettings.CompanionBackfillMode = { ALWAYS: 'always', ON_MASTER_AD: 'on_master_ad' };
  ima.settings = new ima.ImaSdkSettings();
  window.google = window.google || {}; window.google.ima = ima;
})();
