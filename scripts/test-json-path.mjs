// Testa o editor de JSON dos neutralizadores com as formas usadas nas listas.
// Uso: node scripts/test-json-path.mjs
import fs from 'node:fs';
const src = fs.readFileSync(new URL('../crates/shield/resources/scriptlets.js', import.meta.url), 'utf8');
const body = src.split('/// json-path.fn')[1].split('\n/// ')[0];
const jsonPath = new Function(body + '; return jsonPath;')();
let bad = 0;
const t = (path, input, want) => {
  const o = structuredClone(input);
  let got;
  try { jsonPath(path).run(o); got = JSON.stringify(o); } catch (e) { got = 'ERRO ' + e.message; }
  const ok = got === JSON.stringify(want);
  if (!ok) bad++;
  console.log(ok ? '✔' : '✘', path.slice(0, 110), ok ? '' : '→ ' + got);
};
const req = (ua, extra = {}) => ({ attestationRequest: {}, context: { client: { clientName: 'WEB', userAgent: ua } }, playbackContext: { contentPlaybackContext: { referer: 'https://www.youtube.com/' } }, ...extra });
const chan = req('Mozilla/5.0 (X; channel) Y'), oaeb = req('Mozilla/5.0 (X; oaeb)'), plain = req('Mozilla/5.0 (X)');
t('[?.attestationRequest][?.context.client.userAgent*="channel"].context.client[?.clientName=="WEB"]+={"clientScreen":"CHANNEL"}', chan, { ...chan, context: { client: { ...chan.context.client, clientScreen: 'CHANNEL' } } });
t('[?.attestationRequest][?.context.client.userAgent*="channel"].context.client[?.clientName=="WEB"]+={"clientScreen":"CHANNEL"}', plain, plain);
t('[?.attestationRequest][?.context.client.userAgent*="oaeb"]+={"params":"oAEBogYBLg"}', oaeb, { ...oaeb, params: 'oAEBogYBLg' });
const ref = '[?.attestationRequest][?.context.client.userAgent=/channel|oaeb|eafg|yaf4/].playbackContext.contentPlaybackContext.referer=repl({"regex":"(?:#reloadxhr)?$","replacement":"#reloadxhr"})';
const withRef = { ...oaeb, playbackContext: { contentPlaybackContext: { referer: 'https://www.youtube.com/#reloadxhr' } } };
t(ref, oaeb, withRef); t(ref, withRef, withRef); t(ref, plain, plain);
const com = { createCommentParams: 1, context: { client: { userAgent: 'A (B; channel) C' } } };
t('[?.createCommentParams].context.client.userAgent=repl({"regex":"/; (channel|oaeb|eafg|yaf4)\\b/","replacement":""})', com, { createCommentParams: 1, context: { client: { userAgent: 'A (B) C' } } });
t('..node[?.*.__typename=="SponsoredData"]', { a: [{ node: { x: { __typename: 'SponsoredData' } } }, { node: { x: 1 } }] }, { a: [{}, { node: { x: 1 } }] });
t('..itemSectionRenderer.contents.*[?.adSlotRenderer]', { q: { itemSectionRenderer: { contents: [{ adSlotRenderer: 1 }, { v: 1 }, { adSlotRenderer: 2 }] } } }, { q: { itemSectionRenderer: { contents: [{ v: 1 }] } } });
t('.data.isAdsEnabled=false', { data: { isAdsEnabled: true, b: 1 } }, { data: { isAdsEnabled: false, b: 1 } });
t('v2:$.param_stores.*./^interstitial_/.value.shouldShow=false', { param_stores: { z: { interstitial_a: { value: { shouldShow: true } }, o: 1 } } }, { param_stores: { z: { interstitial_a: { value: { shouldShow: false } }, o: 1 } } });
t('$+={"ads_suppressed":true}', { a: 1 }, { a: 1, ads_suppressed: true });
t('v2:$./^adv_/', { adv_a: 1, b: 2 }, { b: 2 });
t('..props[?.id=="ad-shield"].dangerouslySetInnerHTML', { props: { id: 'ad-shield', dangerouslySetInnerHTML: 1 } }, { props: { id: 'ad-shield' } });
t('.layers.*[?.metadata.name=="POI_Ads"]', { layers: [{ metadata: { name: 'POI_Ads' } }, { metadata: { name: 'x' } }] }, { layers: [{ metadata: { name: 'x' } }] });
t('..data.*[?.story_pin_data.has_affiliate_products==true]', { data: [{ story_pin_data: { has_affiliate_products: true } }, { id: 1 }] }, { data: [{ id: 1 }] });
t('[?.context.bidRequestId].*', { context: { bidRequestId: 1 }, b: 2 }, {});
t('[?!.params^="YAH"].b=1', { b: 0 }, { b: 1 });
t('[?!.params^="YAH"].b=1', { params: 'YAHx', b: 0 }, { params: 'YAHx', b: 0 });
console.log(bad ? bad + ' falha(s)' : 'Editor de JSON: tudo certo'); process.exit(bad ? 1 : 0);
