#!/usr/bin/env node
// Regression test of render/js/loading.js (static review 938cc52, finding 8): a slow replay
// download A superseded by a fast one B. A is served in slow chunks, B at once; A is opened,
// then B while A is still downloading. Expected: B shown (openReplay true), A's open false,
// A's request aborted (the server sees the connection closed before A's last chunk), one history
// update (to B), no progress line of A after B was opened, and a clear status at the end.
//
//   node tools/test-loading.mjs [--port 8780] [A.json B.json]   (default: the two smallest
//   replays of render/gallery/index.json; paths relative to render/)
//
// Also checks pack looks, replay-specific moment labels, and raw and gzip transport variants.
// Headless chrome as in tools/shot.mjs (Chrome or Chromium, SwiftShader).
import { headless } from './headless.mjs';
import { existsSync, readFileSync } from 'node:fs';
import { serveViewer, render as root } from './viewer-server.mjs';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';

const args = process.argv.slice(2);
const opt = (k, d) => { const i = args.indexOf(k); if (i < 0) return d; const v = args[i + 1]; args.splice(i, 2); return v; };
const port = +opt('--port', 0);
let [fileA, fileB] = args;
if (!fileA) {
  const manifest = join(root, 'gallery', 'index.json');
  const entries = existsSync(manifest) ? JSON.parse(readFileSync(manifest, 'utf8')).entries : [];
  const recordings = entries.filter(x => x.file?.endsWith('.json') && existsSync(join(root, 'gallery', x.file)))
    .sort((x, y) => x.bytes - y.bytes).map(x => 'gallery/' + x.file);
  // The slow and fast endpoints are independent even with just one checked-in fixture.
  fileB = recordings[0] || '../docs/research/team-transfer.json';
  fileA = recordings[1] || fileB;
}
const raw = readFileSync(join(root, fileB)), gzip = gzipSync(raw);
const transports = new Map([
  ['single.json.gz', [gzip]], ['encoded.json', [gzip, 'gzip']],
  ['raw.part1', [raw.subarray(0, 1)]], ['raw.part2', [raw.subarray(1)]],
  ['gzip.part1', [gzip.subarray(0, 1)]], ['gzip.part2', [gzip.subarray(1)]],
]);
const stat = { aAborted: false, aFinished: false, aChunks: 0 };
const sleep = ms => new Promise(r => setTimeout(r, ms));
const server = await serveViewer({port, fixture: async (p, req, res) => {
  if (p === '/fast/B.json') {
    res.writeHead(200, {'content-type':'application/json', 'content-length':raw.length});
    res.end(raw);
    return true;
  }
  const payload = p.startsWith('/transport/') && transports.get(p.slice('/transport/'.length));
  if (payload) {
    const [bytes, encoding] = payload;
    res.setHeader('content-type', 'application/octet-stream');
    res.setHeader('content-length', bytes.length);
    if (encoding) res.setHeader('content-encoding', encoding);
    res.end(bytes); return true;
  }
  if (p === '/slow/A.json') { // headers at once, then 20 chunks 250 ms apart
    const body = await readFile(join(root, fileA)), n = 20, step = Math.ceil(body.length / n);
    res.writeHead(200, { 'content-type': 'application/json', 'content-length': body.length });
    req.on('close', () => { if (!stat.aFinished) stat.aAborted = true; });
    res.on('close', () => { if (!stat.aFinished) stat.aAborted = true; });
    for (let i = 0; i < n; i++) {
      if (stat.aAborted) return true;
      res.write(body.subarray(i * step, (i + 1) * step)); stat.aChunks++;
      await sleep(250);
    }
    stat.aFinished = true; res.end(); return true;
  }
  return false;
}});

const {send, built:builtP, finish} = await headless();
const done = code => { server.close(); finish(code); };
await send('Page.navigate', { url: `${server.url}/index.html?replay=fast/B.json&veg=0&shadows=0&sel=9999999&follow=0.5&speed=2` });
await builtP; // a replay is shown: later loads run behind it, progress in #status

const script = `(async () => {
  const L = await import('./js/loading.js');
  const { decodeMoments, renderMoments, toggleMoments } = await import('./js/moments.js');
  const state = await import('./js/state.js');
  const { M: shown, set } = state;
  const deepLink = state.Selection.id === -1 && state.speed === 2 &&
    document.querySelector('#speed-presets .on')?.dataset.speed === '2' &&
    document.getElementById('speed-menu').value === '2';
  const fixture = name => ({ meta: { sides: [name] }, units: [{ name: 'Section' }], persons: [{ name, unit: 0 }], events: [] });
  const first = fixture('First'), second = fixture('Second');
  const d = { moments: [[10, 'shot', 0, 0, -1, null, null, 1]] };
  decodeMoments(first, d); decodeMoments(second, d);
  const momentsList = document.querySelector('#moments .list');
  toggleMoments(true);
  set({ M: first }); renderMoments(0);
  const firstText = momentsList.textContent;
  set({ M: second }); renderMoments(0);
  const secondText = momentsList.textContent;
  set({ M: shown }); toggleMoments(false);
  const moments = firstText.includes('First: first shot (Section First)') && secondText.includes('Second: first shot (Section Second)');
  const { eraLook, personLooks, platformLook } = await import('./js/look.js');
  const appearance = {
    meta: { look: { army: { custom: { jacket: [10, 20, 30], pack: 'none' } }, weapon: { bow: { arm: 'bow', length_m: 1.9, pack: [40, 50, 60] } }, platform: { cart: { shape: 'wheeled', paint: [70, 80, 90] } } } },
    units: [{ army: 'custom' }], persons: [{ unit: 0, side: 0, weapon: 'bow' }], platforms: [{ type: 'cart' }],
  };
  const person = personLooks(appearance, [{ helm: 'm1', marker: [1, 2, 3] }], [false]);
  const style = person.S(0), weapon = person.W(0, { longLen: 1.1 }, { kind: 0 });
  platformLook(appearance);
  const france = eraLook({pack:'1940-france',era:'1940-france',look:{bases:['1944']}},'1940-france');
  const looks = france.label === '1940' && france.year === 1940 &&
    !france.neutral && france.powder === 'smokeless' && String(style.jacket) === '10,20,30' && style.helm === 'bare' && !style.noPack &&
    weapon.arm === 'bow' && weapon.len === 1.9 && appearance.platforms[0].shape === 'wheeled' && String(appearance.platforms[0].paint) === '70,80,90';
  const hist = []; for (const k of ['pushState', 'replaceState']) { const f = history[k].bind(history); history[k] = (s, t, u) => { hist.push(u); return f(s, t, u); }; }
  const el = document.getElementById('status'), seen = [];
  new MutationObserver(() => seen.push(el.textContent)).observe(el, { childList: true, characterData: true, subtree: true });
  const pa = L.openReplay('slow/A.json', { history: 'push' });
  await new Promise(r => setTimeout(r, 700)); // A has sent a few chunks
  const mark = seen.length;
  const rb = await L.openReplay('fast/B.json', { history: 'push' });
  const ra = await pa;
  await new Promise(r => setTimeout(r, 5000)); // past the end of A's 5-s schedule, had it not been aborted
  const { cam, centerGround } = await import('./js/camera.js');
  const before = [cam.tx, cam.ty];
  centerGround(NaN, NaN, 0.5);
  const rewind = cam.tx === before[0] && cam.ty === before[1];
  const result = { deepLink, looks, moments, rewind, ra, rb, hist: hist.slice(), before: seen.slice(0, mark), after: seen.slice(mark), status: el.textContent, shown: el.style.display, url: location.search };
  // Build each scene and verify its decoded state. Defer drawing frames between these opens to
  // leave the software GPU free for scene builds, then restore drawing to check playback.
  const raf = window.requestAnimationFrame;
  const deferred = new Set();
  window.requestAnimationFrame = frame => { deferred.add(frame); return 0; };
  const { setupGallery } = await import('./js/browser.js');
  setupGallery({ entries: [
    { file: 'nested/logical.json', parts: ['single.json.gz'] },
    { file: 'split-raw.json', parts: ['raw.part1', 'raw.part2'], bytes: ${raw.length} },
    { file: 'split-gzip.json', parts: ['gzip.part1', 'gzip.part2'], bytes: ${raw.length}, transfer_bytes: ${gzip.length} },
  ] }, 'transport/index.json');
  const signature = m => [m.scenario, m.np, m.ns, m.T.at(-1)].join('|');
  const expected = signature(state.M);
  const verify = async src => await L.openReplay(src) && signature(state.M) === expected;
  result.transports = {};
  for (const f of ['nested/logical.json', 'single.json.gz', 'encoded.json', 'split-raw.json', 'split-gzip.json']) {
    result.transports[f] = await verify('transport/' + f);
  }
  const blob = await (await fetch('transport/single.json.gz')).blob();
  result.transports.file = await verify(new File([blob], 'replay.json.gz'));
  window.requestAnimationFrame = raf;
  for (const callback of deferred) window.requestAnimationFrame(callback);
  document.getElementById('play').click();
  // The playback clock establishes a baseline on the first frame. Slow
  // software renderers can spend more than half a second on that frame.
  const firstPlay = performance.now() + 15000;
  while (!state.tNow && performance.now() < firstPlay) await new Promise(requestAnimationFrame);
  result.played = state.tNow > 0;
  const example = 'examples/index.json';
  const guide = await (await fetch(example)).json();
  document.querySelector('#galTabs [data-tab="real"]').click();
  setupGallery(guide, example);
  result.filters = document.querySelectorAll('#galList .row').length === guide.entries.length;
  if (!await L.openReplay('examples/' + guide.featured)) throw Error('relay fixture failed to open');
  const frame = () => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  const check = async (person, t, phrase) => {
    await frame();
    return state.Selection.id === person && state.tNow === t && !state.playing &&
      document.querySelector('#itT')?.classList.contains('on') &&
      document.querySelector('#inspect').innerText.includes(phrase);
  };
  result.guide = [await check(0, 8, 'no acknowledgement heard')];
  result.relayRoster = document.querySelectorAll('#tally .force').length === 1;
  result.relayDescription = document.getElementById('sub').textContent === guide.entries[0].description;
  const buttons = document.querySelectorAll('#watchChapters button');
  buttons[0].click(); result.guide.push(await check(1, 8, '0:07.5') && await check(1, 8, 'adopted order'));
  buttons[1].click(); result.guide.push(await check(2, 8, 'overheard'));
  buttons[2].click(); result.guide.push(await check(0, 18, 'acknowledged'));
  document.getElementById('watchCue').click();
  result.guide.push(await check(0, 8, 'no acknowledgement heard'));
  document.getElementById('watchBeginning').click();
  result.began = state.playing && state.tNow === 0;
  set({ tNow: state.M.duration, playing: false });
  await frame();
  result.completed = document.getElementById('outcome').textContent === 'Completed';
  const transfer = guide.entries.find(e => e.scenario === 'drill-team-patient-transfer');
  history.replaceState(null, '', '?gallery=' + example + '&scene=' + transfer.scenario);
  history.pushState(null, '', '?gallery=' + example + '&replay=examples/' + guide.featured);
  const restored = new Promise(resolve => window.addEventListener('popstate', resolve, {once:true}));
  history.back();
  await restored;
  const deadline = performance.now() + 30000;
  while (state.M.scenario !== transfer.scenario && performance.now() < deadline) await new Promise(r => setTimeout(r, 50));
  if (state.M.scenario !== transfer.scenario) throw Error('Back did not restore the transfer scene');
  toggleMoments(true);
  renderMoments(state.tNow);
  result.transferMoments = [...momentsList.querySelectorAll('.mo')].map(el => el.textContent).join('|') ===
    '0:03.5Patient lifted|0:28Patient set down' && document.getElementById('momBtn').getAttribute('aria-pressed') === 'true';
  toggleMoments(false);
  const { careAt } = await import('./js/care.js');
  const carrying = async (t, expected, released = 0) => {
    await frame();
    const actual = careAt(state.M.care, state.tNow);
    // The pose list also includes people reaching for or letting go of the handles.
    // Only the team attached to patient 2 is carrying the load.
    return state.tNow === t && !state.playing && cam.follow === 2 && state.Selection.id === -1 &&
      (actual.teams.get(2)?.length ?? 0) === expected && actual.attached.size === (expected ? 1 : 0) &&
      actual.released.size === released;
  };
  const steps = document.querySelectorAll('#watchChapters button');
  result.transfer = [await carrying(3, 0)];
  steps[0].click();
  result.transfer.push(await carrying(3.5, 2));
  result.tick = steps[0].textContent.includes('0:03.5') && document.getElementById('clock').textContent === '0:03.5';
  const {scaleFor} = await import('./js/timeline.js');
  const zoomed = scaleFor(state.M);
  document.getElementById('timeIn').click();
  result.timeline = zoomed.width === state.M.duration/2 && state.tNow === 3.5;
  const timeline = document.getElementById('tl');
  timeline.dispatchEvent(new KeyboardEvent('keydown',{key:'0',bubbles:true}));
  result.timeline &&= zoomed.width === state.M.duration && state.tNow === 3.5;
  steps[1].click(); result.transfer.push(await carrying(12, 2));
  steps[2].click(); result.transfer.push(await carrying(28, 0, 2));
  result.transfer.push(document.getElementById('outcome').textContent !== 'Completed');
  set({ tNow: state.M.duration - 0.1 });
  await frame();
  result.lastTick = document.getElementById('outcome').textContent !== 'Completed';
  document.getElementById('play').click();
  result.lastTick &&= state.playing && state.tNow > 0;
  set({ tNow: state.M.duration, playing: false });
  await frame();
  result.transfer.push(document.getElementById('outcome').textContent === 'Completed');
  document.getElementById('play').click();
  result.lastTick &&= state.playing && state.tNow === 0;
  // The atlas works with a small fixture even without a locally published gallery.
  const atlasEntries = ['brecourt','brecourt-real','maida-1806','drill-vedette','drill-supp-trial-105'];
  setupGallery({entries:atlasEntries.map(scenario => ({scenario,file:scenario+'.json'}))},'atlas/index.json');
  document.getElementById('gal').click();
  const rows = () => document.querySelectorAll('#galList .row').length;
  result.atlas = rows() === 3;
  const bar = document.getElementById('galMap');
  const positions = () => [...bar.querySelectorAll('.pin')].map(pin=>pin.title+pin.style.left).sort().join('|');
  const fit = positions();
  document.getElementById('atlasPlus').click();
  await frame();
  result.zoom = positions() !== fit;
  document.getElementById('atlasFit').click();
  await frame();
  result.zoom &&= positions() === fit && rows() === 3;
  const yearAxis = document.getElementById('yearAxis');
  const compact = !yearAxis.clientWidth;
  if (compact) {
    document.querySelector('#galScale').click();
    await frame(); // the year ruler is drawn when its ResizeObserver sees the expanded width
  }
  const whole = yearAxis.textContent;
  document.getElementById('yearIn').click();
  result.yearZoom = whole !== yearAxis.textContent && rows() === 3;
  document.getElementById('yearFit').click();
  result.yearZoom &&= whole === yearAxis.textContent;
  if (compact) {
    document.getElementById('galScale').click();
    result.yearZoom &&= document.getElementById('galYears').clientWidth > 0;
  }
  document.querySelector('#galYears [data-year="1944"]').click();
  result.atlas &&= rows() === 2;
  document.querySelector('#galMap .pin').click();
  result.atlas &&= rows() === 2;
  document.getElementById('galReset').click();
  document.querySelector('#galTabs [data-tab=train]').click();
  result.atlas &&= rows() === 1 && document.querySelector('#galList .watch').dataset.i === '3';
  document.querySelector('#galTabs [data-tab=test]').click();
  result.atlas &&= rows() === 1 && document.querySelector('#galList .watch').dataset.i === '4';
  document.getElementById('galClose').click();
  // Map studies are independent of WebGL. Loading one must not discard
  // the replay underneath it or leave a simulated seed in the inspector.
  set({playing:false});
  const previous = state.M;
  const {chapters,seconds} = await import('./js/firdan.js');
  const {GAL} = await import('./js/browser.js');
  setupGallery({entries:[
    {scenario:'el-firdan',file:'bridgehead.json',pack:{id:'1973-sinai'}},
    {scenario:'el-firdan-no-missiles',file:'no-missiles.json',pack:{id:'1973-sinai'}},
    {scenario:'el-firdan-1973',file:'study:el-firdan-1973',study:true}
  ]},'study/index.json');
  document.getElementById('gal').click();
  const locationBefore = location.href, timeBefore = state.tNow;
  result.study = GAL.entries.length===2 && rows()===1 &&
    document.querySelectorAll('#previewSeed option').length===2 && !!document.querySelector('#galPeek .readBackground');
  document.querySelector('#galPeek .readBackground').click();
  for (let i=0; i<120 && !document.querySelector('#study[open]'); i++) {
    await new Promise(r => setTimeout(r,25));
  }
  const study = document.querySelector('#study');
  result.study &&= study.open && state.M===previous && locationBefore === location.href;
  for (const [i,c] of chapters.entries()) {
    study.querySelectorAll('[data-step]')[i].click();
    result.study &&= study.querySelector('#studyHeading').textContent===c.heading &&
      +study.querySelector('#studyTime').value === i*seconds;
  }
  study.querySelector('[data-view=doctrine]').click();
  result.study &&= !study.querySelector('#doctrine').hidden;
  study.querySelector('[data-view=sources]').click();
  result.study &&= study.querySelectorAll('#sources a').length===3;
  study.querySelector('#exitStudy').click();
  result.study &&= !study.open && state.M===previous && GAL.open && location.href===locationBefore && timeBefore===state.tNow;
  document.getElementById('galClose').click();
  // Decode failures must not clear a scene the user can still inspect.
  const keep = state.M, keepScene = state.SCENE, keepURL = location.href;
  const broken = new File([JSON.stringify({persons:[],terrain:{w:1,h:1}})],'broken.json');
  const rejected = !await L.openReplay(broken,{history:'push'});
  result.damaged = rejected && keep === state.M && keepScene === state.SCENE && keepURL === location.href &&
    document.getElementById('status').textContent.includes('Invalid replay');
  const {pageReady} = await import('./js/pages.js');
  const page = {frames2:[{t:1,p:[0,10,20,0,0,0]},{t:2,p:[]}]};
  let note = '';
  const pages = {index:0, chunks:[{from:0,to:1},{from:1,to:2}], status:s=>note=s, load:async()=>page,
    request:{index:1,data:{frames2:[{t:1,p:[4,10,20,0,0,0]}]}}};
  const T = new Float64Array([0,1]), model = {pages,T,np:1,events:[],bel:null};
  set({tNow:2,playing:true});
  result.pageError = !pageReady(model) && model.T===T && pages.index===0 && !pages.request &&
    !state.playing && state.tNow===1 && note.includes('retry');
  set({tNow:2});
  pageReady(model);
  await Promise.resolve();
  result.pageRetry = pageReady(model) && pages.index===1 && model.T!==T && model.X[0]===1 && note==='';
  const {decodeRecordingTracks} = await import('./js/tracks.js');
  const local = {np:1}, frames2 = Array.from({length:11},(_,t)=>({t,p:[]}));
  frames2[0].p = [0,40,50,0,0,0];
  frames2[10].p = [0,100,0,0,0,0];
  decodeRecordingTracks(local,{frames2,meta:{track_err_m:.1}},5);
  let centered = 0;
  local.pages.arrived = () => { centered++; };
  set({tNow:8});
  result.localSeek = pageReady(local) && local.T[0]===6 && local.X[2]===12 && centered===1;
  set({tNow:0});
  result.localSeek &&= pageReady(local) && local.T[0]===0 && local.X[1]===5 && centered===1;
  // Reproduce a full era menu even in a clean checkout with just the examples.
  set({ playing: false });
  setupGallery({ entries: Array.from({length:18}, (_, i) => ({
    file: i + '.json', scenario: 'example-' + i, pack: {id:'Example historical era ' + i}
  })) }, 'layout/index.json');
  document.getElementById('gal').click();
  return JSON.stringify(result);
})()`;
const r = await send('Runtime.evaluate', { expression: script, awaitPromise: true, returnByValue: true });
if (!r.result || r.result.type !== 'string') { console.error('evaluate failed:', JSON.stringify(r).slice(0, 500)); process.exit(1); }
const res = JSON.parse(r.result.value);
const layouts = [];
for (const [width, height] of [[375,667], [390,844], [844,390]]) {
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor:1, mobile:false });
  const layout = await send('Runtime.evaluate', { returnByValue:true, expression: `(() => {
    const list = document.getElementById('galList').getBoundingClientRect();
    const controls = document.querySelectorAll('#galPrev, #galNext, #galClose, #bar button, #speed-menu, #bar .file');
    return list.height >= 90 && list.bottom <= document.getElementById('gallery').getBoundingClientRect().bottom &&
      [...controls].filter(el => el.offsetWidth).every(el => {
        const r = el.getBoundingClientRect();
        return el.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2));
      });
  })()` });
  layouts.push([`gallery rows and controls are reachable at ${width}×${height}`, layout.result?.value === true]);
}
const checks = [
  ...layouts,
  ['El Firdan chapters and references preserve the underlying replay', res.study],
  ['atlas zoom and fit keep scenario selection intact', res.zoom],
  ['historic scale zooms and resets independently of date selection', res.yearZoom],
  ['historical year and map filters keep variants, training and developer tests are separate', res.atlas],
  ['stale selection and invalid follow IDs are ignored and both speed controls show 2×', res.deepLink],
  ['gallery filters do not leak into the exercises', res.filters],
  ['Back restores the named exercise with one precise moment per shared transfer event', res.transferMoments],
  ['following a participant before arrival preserves the camera', res.rewind],
  ['pack looks separate the 1940 title from its inherited 1944 uniforms', res.looks],
  ['damaged local recording leaves replay, scene and navigation intact', res.damaged],
  ['damaged page pauses at the boundary without changing loaded samples', res.pageError],
  ['local recording seeks forward and backward across a long interpolated movement', res.localSeek],
  ['seeking again loads the repaired interval and clears the warning', res.pageRetry],
  ['moment labels and list use the new replay even when the count is unchanged', res.moments],
  ['B shown (openReplay(B) true)', res.rb === true],
  ['A superseded (openReplay(A) false)', res.ra === false],
  ['one history update, to B', res.hist.length === 1 && /fast\/B\.json/.test(res.hist[0]) && /fast\/B\.json/.test(res.url)],
  ['A showed progress before B was opened', res.before.some(s => /Loading A\.json/.test(s))],
  ['no progress of A after B was opened', !res.after.some(s => /A\.json/.test(s))],
  ['clear status at the end', res.status === '' && res.shown === 'none'],
  ['A\'s download aborted', stat.aAborted && !stat.aFinished],
  ...Object.entries(res.transports || {}).map(([name, ok]) => ['replay opened through ' + name, ok]),
  ['compressed local replay plays', res.played],
  ['relay views pause at each person and time', res.guide.every(Boolean)],
  ['the relay shows only its participating group', res.relayRoster],
  ['a timestamp leaves the opening description intact', res.relayDescription],
  ['beginning starts playback from zero', res.began],
  ['relay ends with the exercise label', res.completed],
  ['transfer follows one patient from pickup to release and distinguishes the later ending', res.transfer.every(Boolean)],
  ['chapter and paused clock both display the half-second pickup', res.tick],
  ['timeline zoom and reset preserve selection time', res.timeline],
  ['completion and restart wait for the last tick', res.lastTick],
];
let ok = true;
for (const [what, pass] of checks) { console.log(`${pass ? 'ok  ' : 'FAIL'} ${what}`); ok &&= pass; }
if (!ok) console.log(JSON.stringify({ ...res, server: stat }, null, 1));
console.log(ok ? 'test-loading: all checks passed' : 'test-loading: FAILED');
done(ok ? 0 : 1);
