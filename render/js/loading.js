// Loading: open a replay (URL, file, drop, back/forward), build its scene, apply URL parameters.
// One replay at a time. Loading another (browser, prev/next, file, drop, back/forward) frees the
// previous scene's GL objects and resets selection, follow, playback, timeline and HUD caches.
// While a replay is shown the next one loads behind it (progress in #status); a failed load
// leaves the current one in place. The first load uses the full-screen loading plate.
// Each open takes a new load token and aborts the download of the one before (URL or file
// alike); a superseded load stops at its next step: no progress, no parse, no scene, no history.
import { openLive } from './live.js';
import { selectFilm } from './film.js';
import { BV } from './beliefs.js';
import { M, SCENE, Selection, TER, loadToken, set, tNow } from './state.js';
import { clamp, fmtTick, lerp } from './math.js';
import { decode } from './decode.js';
import { PS, openingCenter, personAt, sampleAt } from './query.js';
import { cam, centerGround } from './camera.js';
import { gl, glc } from './gl.js';
import { BUILD_MS, buildScene, disposeScene, groundZ } from './scene.js';
import { TUNE } from './config.js';
import { $, resetHUD, setInspectTab, setupUI } from './ui.js';
import { setMarkers, setSpeed, togglePlay } from './input.js';
import { GAL, renderGallery } from './browser.js';
import { vehiclePos } from './vehicles.js';
import { jumpTo, toggleMoments } from './moments.js';

function status(msg) {
  if (!M) { $('lmsg').textContent = msg; return; }
  const el = $('status'); el.textContent = msg; el.style.display = msg ? 'block' : 'none';
}
function resetView() {
  set({ playing: false }); $('play').textContent = '▶ Play'; set({ tNow: 0 });
  Selection.id = -1; Selection.hover = -1; Selection.veh = -1; Selection.vhover = -1; cam.follow = -1; cam.followVeh = -1; cam.rot = 0; set({ drag: null });
  resetHUD();
  $('ticker').innerHTML = ''; $('inspect').classList.remove('open'); $('inspect').innerHTML = '';
}
async function loadJSON(obj, initial, token, opening) {
  status('Building terrain and figures…');
  await new Promise(r => setTimeout(r, 20));
  if (token !== loadToken) return; // superseded by a later load
  const t0 = performance.now();
  const next = decode(obj); // throws on a malformed file before anything is torn down
  const tDec = performance.now() - t0;
  M?.session?.worker.terminate();
  if (obj.session) Object.assign(next, {session:obj.session, saved:obj.saved, origin:obj.origin});
  disposeScene(SCENE); set({ SCENE: null }); resetView();
  set({ M: next });
  // initial camera: attackers advance up-screen; frame the attackers and the objective (the
  // opening yaw before the scene is built: the tree impostors are lit for it, vegetation.js)
  const [s0] = sampleAt(M, 0), [ax, ay] = openingCenter(M);
  const obj2 = M.meta.objective || [M.ter.w / 2, M.ter.h / 2];
  const dir = Math.atan2(obj2[1] - ay, obj2[0] - ax);
  cam.yaw0 = dir - Math.PI / 2 + Math.PI / 4; cam.yaw = cam.yawTarget = cam.yaw0;
  set({ SCENE: buildScene() });
  { const a = performance.now(); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4)); BUILD_MS.gpu = performance.now() - a; } // wait for the GL process to finish (uploads, compiles, impostors)
  { const a = performance.now(); setupUI(); BUILD_MS.ui = performance.now() - a; }
  cam.tx = lerp(ax, obj2[0], 0.55); cam.ty = lerp(ay, obj2[1], 0.55);
  const span = Math.hypot(obj2[0] - ax, obj2[1] - ay) + 120;
  cam.W = glc.clientWidth; cam.H = glc.clientHeight;
  cam.maxZoom = next.care?.length ? 140 : 60;
  cam.minZoom = Math.min(0.25, 0.8 * Math.min(cam.W, cam.H) / Math.hypot(TER.w, TER.h));
  cam.zoom = Math.min(12, Math.min(cam.W, cam.H * 1.3) / span);
  if (cam.zoom < 0.6) {
    // Fit the whole map when the usual opening view would crop a large engagement; on a map much
    // larger than the forces (several kilometres of real ground), fit everyone at the start instead.
    const c = Math.abs(Math.cos(cam.yaw)), s = Math.abs(Math.sin(cam.yaw));
    const fit = (x0, y0, x1, y1) => {
      const ww = x1 - x0, hh = y1 - y0, w = c * ww + s * hh, h = (s * ww + c * hh) * Math.sin(TUNE.pitch);
      const mx = (x0 + x1) / 2, my = (y0 + y1) / 2, f = (groundZ(mx, my) - cam.tz) / Math.tan(TUNE.pitch); // keep the ground there mid-screen
      cam.tx = mx - Math.sin(cam.yaw) * f; cam.ty = my + Math.cos(cam.yaw) * f;
      cam.zoom = 0.85 * Math.min(cam.W / w, cam.H / h);
    };
    fit(0, 0, TER.w, TER.h);
    const B = cam.zoom < 0.2 && forcesBox(s0); // the whole map is under 0.2 px a metre: several kilometres
    if (B && (B[2] - B[0]) * (B[3] - B[1]) < 0.5 * TER.w * TER.h) fit(...B);
  }
  // Frame the whole course for standalone files and the "Beginning" button.
  if (M.grounds) {
    const stations = M.grounds.lanes.flatMap(l => l.stations);
    const ys = stations.flatMap(a => [a.start[1],a.line[1]]), lo = Math.min(...ys), hi = Math.max(...ys);
    const x = M.airlift ? (M.airlift.pad[0]+stations[0].start[0])/2 :
      (stations[0].start[0]+stations.at(-1).start[0])/2;
    cam.yaw = cam.yawTarget = cam.yaw0 = 0;
    centerGround(x,(lo+hi)/2);
    cam.zoom = Math.min(30, cam.W/30, cam.H*.65/(hi-lo+6));
  }
  set({ tNow: 0 });
  configureOpening(opening, initial);
  if (initial) applyParams();
  cam.zoomT = cam.zoom; cam.anchor = null;
  $('loading').style.display = 'none'; status('');
  console.log(`scene built in ${(performance.now() - t0).toFixed(0)} ms: ${M.np} persons, ${M.ns} samples, ${SCENE.statics.length} scenery sprites, ${M.nShots} shots`);
  console.log(`scene build: decode ${tDec.toFixed(0)} ms, ` + Object.entries(BUILD_MS).map(([k, v]) => `${k} ${v.toFixed(0)}`).join(', ') + ` ms; terrain ${TER.nx}x${TER.ny} nodes`);
}
function configureOpening(opening, initial) {
  const watch = $('watchCue'), beginning = $('watchBeginning');
  const chapters = $('watchChapters');
  chapters.replaceChildren();
  const valid = cue => cue && Number.isFinite(cue.time_s) && cue.time_s >= 0 && cue.time_s < M.duration;
  const hasCue = valid(opening);
  $('watchControls').hidden = !hasCue;
  if (!hasCue) return;
  const start = { x: cam.tx, y: cam.ty, zoom: cam.zoom };
  const startAt = (time, play, cue) => {
    set({ tNow: time, playing: false });
    $('play').textContent = '▶ Play';
    cam.follow = -1; cam.followVeh = -1; cam.anchor = null;
    // A trace selects the person independently of the camera. Several cues can
    // compare people at a single instant without moving the frame.
    if (Number.isInteger(cue.trace) && cue.trace >= 0 && cue.trace < M.np) {
      Selection.id = cue.trace; Selection.veh = -1;
      setInspectTab('trace');
    }
    if (Number.isFinite(cue.rot)) {
      cam.rot = cue.rot;
      cam.yaw = cam.yawTarget = cam.yaw0 + cam.rot * Math.PI / 2;
    }
    if (typeof cue.markers === 'boolean') setMarkers(cue.markers);
    if (Number.isInteger(cue.follow) && cue.follow >= 0 && cue.follow < M.np) {
      cam.follow = cue.follow;
      const [s0, s1, fr] = sampleAt(M, time);
      const person = personAt(M, cam.follow, s0, s1, fr, { ...PS });
      centerGround(person.x, person.y);
    } else if (time === 0) {
      cam.tx = start.x; cam.ty = start.y;
    } else if (Number.isFinite(cue.x) && Number.isFinite(cue.y)) {
      centerGround(cue.x, cue.y);
    }
    const zoom = time === 0 && cam.follow < 0 ? start.zoom : cue.zoom;
    if (Number.isFinite(zoom)) cam.zoom = cam.zoomT = clamp(M.grounds ? Math.min(zoom,cam.W/26,cam.H/24) : zoom, cam.minZoom, cam.maxZoom);
    if (Number.isFinite(cue.speed) && cue.speed > 0) setSpeed(cue.speed);
    if (play && cue.paused !== true) togglePlay();
  };
  watch.textContent = (opening.label || 'Watch moment') + ' · ' + fmtTick(opening.time_s);
  watch.onclick = () => startAt(opening.time_s, true, opening);
  for (const cue of Array.isArray(opening.chapters) ? opening.chapters.filter(valid) : []) {
    const button = document.createElement('button');
    button.textContent = (cue.label || 'Jump') + ' · ' + fmtTick(cue.time_s);
    button.onclick = () => startAt(cue.time_s, true, cue);
    chapters.append(button);
  }
  beginning.onclick = () => startAt(0, true, { ...opening, paused: false });
  const params = new URLSearchParams(initial ? location.search : '');
  const explicitPlayback = ['t', 'moment', 'play'].some(key => params.has(key));
  const time = params.has('t') && Number.isFinite(+params.get('t')) ? clamp(+params.get('t'), 0, M.duration) : opening.time_s;
  startAt(time, !explicitPlayback && !matchMedia('(prefers-reduced-motion: reduce)').matches, opening);
}

// Box round everyone at sample s0 (men, and vehicles at the start; the outer 2% of each axis left
// out, so a lone observer far off does not widen it) and the objective, with a margin, within the
// map: [x0, y0, x1, y1], or null.
function forcesBox(s0) {
  const xs = [], ys = [];
  const add = (x, y) => { if (Number.isFinite(x) && Number.isFinite(y)) { xs.push(x); ys.push(y); } };
  for (let i = 0; i < M.np; i++) add(M.X[s0 * M.np + i], M.Y[s0 * M.np + i]);
  for (let k = 0; k < (M.platforms?.length || 0); k++) { const p = vehiclePos(k, 0); if (p) add(p[0], p[1]); }
  if (!xs.length) return null;
  xs.sort((a, b) => a - b); ys.sort((a, b) => a - b);
  const q = (A, f) => A[Math.min(A.length - 1, Math.max(0, Math.round(f * (A.length - 1))))];
  let x0 = q(xs, 0.02), x1 = q(xs, 0.98), y0 = q(ys, 0.02), y1 = q(ys, 0.98);
  const ob = M.meta.objective; if (ob) { x0 = Math.min(x0, ob[0]); x1 = Math.max(x1, ob[0]); y0 = Math.min(y0, ob[1]); y1 = Math.max(y1, ob[1]); }
  const m = Math.max(150, 0.08 * Math.max(x1 - x0, y1 - y0));
  return [Math.max(0, x0 - m), Math.max(0, y0 - m), Math.min(TER.w, x1 + m), Math.min(TER.h, y1 + m)];
}
function applyParams() { // URL parameters for scripted views: moments (1: the list open), moment (k: go to the k-th), t, zoom, rot, sel, follow, veh (select a vehicle and centre on it), x, y, play, speed, markers, tab (state|trace), ui (0: hide the plates)
  const q = new URLSearchParams(location.search);
  if (q.has('t')) set({ tNow: +q.get('t') });
  if (q.has('rot')) { const r = +q.get('rot'); cam.rot = r; cam.yaw = cam.yawTarget = cam.yaw0 + r * Math.PI / 2; }
  if (q.has('x') || q.has('y')) { cam.follow = -1; cam.followVeh = -1; }
  if (q.has('x')) cam.tx = +q.get('x'); if (q.has('y')) cam.ty = +q.get('y');
  if (q.has('zoom')) cam.zoom = cam.zoomT = +q.get('zoom');
  if (q.has('sel')) Selection.id = +q.get('sel');
  if (q.has('belief')) { BV.on = q.get('belief') === '1'; document.getElementById('bv')?.classList.toggle('on', BV.on); } // as he believes (js/beliefs.js)
  if (q.has('tab')) setInspectTab(q.get('tab') === 'trace' ? 'trace' : 'state');
  if (q.has('follow')) { cam.follow = +q.get('follow'); Selection.id = cam.follow; const [s0, s1, fr] = sampleAt(M, tNow), st = personAt(M, cam.follow, s0, s1, fr, { ...PS }); centerGround(st.x, st.y); }
  if (q.has('veh')) { const k = +q.get('veh'), p = vehiclePos(k, tNow); if (p) { Selection.veh = k; if (!q.has('x')) { const f = (groundZ(p[0], p[1]) - cam.tz) / Math.tan(TUNE.pitch); cam.tx = p[0] - Math.sin(cam.yaw) * f; cam.ty = p[1] + Math.cos(cam.yaw) * f; } } }
  if (q.has('moments')) toggleMoments(q.get('moments') !== '0'); // the list of what happened (js/moments.js)
  if (q.has('moment') && M.moments?.[+q.get('moment')]) jumpTo(M.moments[+q.get('moment')]);
  if (q.has('speed')) setSpeed(+q.get('speed'));
  if (q.has('markers')) setMarkers(q.get('markers') !== '0');
  if (q.get('play') === '1') togglePlay();
  document.body.classList.toggle('noui', q.get('ui') === '0');
}
// The download in flight (an AbortController), aborted by the next open.
let inflight = null;
class Superseded extends Error {}
const current = token => { if (token !== loadToken) throw new Superseded('superseded'); };
// A gallery entry may list `parts` (render/SCHEMA.md, "Gallery manifest"): one compressed file or
// several fragments next to the manifest, for hosts that cap file size. Join before decompressing.
async function fetchReplay(url, label, token, signal) {
  const e = GAL.entries.find(x => sameURL(x.src, url));
  if (e?.live && (e.sim || globalThis.rbLive)) return openLive(e, signal, status);
  const urls = e?.parts?.length ? e.parts : [url];
  const parts = []; let got = 0;
  for (const u of urls) {
    const r = await fetch(u, { signal }); current(token); if (!r.ok) throw new Error(`${u}: HTTP ${r.status}`);
    // The response body has already been decoded when HTTP supplies a Content-Encoding header.
    const total = urls.length > 1 ? e.transfer_bytes || e.bytes || 0 : r.headers.get('content-encoding') ? 0 : +r.headers.get('content-length') || 0;
    const rd = r.body.getReader();
    for (;;) {
      const { done, value } = await rd.read();
      if (token !== loadToken) { rd.cancel().catch(() => {}); throw new Superseded('superseded'); }
      if (done) break; parts.push(value); got += value.length; status(`Loading ${label}… ${(got / 1048576).toFixed(1)}${total ? ' / ' + (total / 1048576).toFixed(1) : ''} MB`);
    }
  }
  const text = await textOf(new Blob(parts)); current(token);
  return JSON.parse(text);
}
// A replay's text: gzip-compressed files (.json.gz, magic 1f 8b) are inflated here; a server that
// sent them with Content-Encoding: gzip has already done it.
async function textOf(blob) {
  const head = new Uint8Array(await blob.slice(0, 2).arrayBuffer());
  if (head[0] !== 0x1f || head[1] !== 0x8b) return blob.text();
  return new Response(blob.stream().pipeThrough(new DecompressionStream('gzip'))).text();
}
// src: a URL (string) or a File. Resolves true once shown, false if it failed or was superseded.
async function openReplay(src, { initial = false, history: hist = null } = {}) {
  const token = loadToken + 1; set({ loadToken: token }); const isFile = typeof src !== 'string', label = isFile ? src.name : src.split('/').pop();
  if (inflight) inflight.abort(); const ctl = isFile ? null : new AbortController(); inflight = ctl;
  if (!M) $('loading').style.display = 'flex';
  try {
    status((isFile ? 'Reading ' : 'Loading ') + label + '…');
    const obj = isFile ? await textOf(src).then(t => { current(token); return JSON.parse(t); }) : await fetchReplay(src, label, token, ctl.signal);
    if (token !== loadToken) return false;
    const entry = isFile ? undefined : GAL.entries.find(e => sameURL(e.src, src));
    await loadJSON(obj, initial, token, entry?.opening);
    if (token === loadToken) selectFilm(entry, M.duration, initial);
    if (token !== loadToken) return false;
  } catch (err) {
    if (token !== loadToken || err instanceof Superseded) return false;
    if (M) setTimeout(() => { if (token === loadToken) status(''); }, 6000);
    status(M ? `Could not load ${label}: ${err.message}` : `No replay loaded (${err.message}). Open a file generated by: rb replay --scenario NAME --out replay.json` + (GAL.entries.length ? ', or press G to browse the replays' : '')); console.error(err);
    return false;
  } finally {
    if (inflight === ctl) inflight = null;
  }
  GAL.cur = isFile ? -1 : GAL.entries.findIndex(e => sameURL(e.src, src));
  if (hist) { // keep ?replay= in step (the gallery= parameter is kept, view parameters are dropped)
    const q = new URLSearchParams(location.search), g = q.get('gallery');
    const url = isFile ? location.pathname + (g ? '?gallery=' + encodeURIComponent(g) : '') : location.pathname + '?replay=' + src.split('/').map(encodeURIComponent).join('/') + (g ? '&gallery=' + encodeURIComponent(g) : '');
    history[hist === 'push' ? 'pushState' : 'replaceState'](null, '', url);
  }
  renderGallery();
  return true;
}
const sameURL = (a, b) => new URL(a, location.href).href === new URL(b, location.href).href;
const fileOpen = e => { const f = e.target.files[0]; if (f) openReplay(f, { history: 'replace' }); e.target.value = ''; };
$('file').onchange = fileOpen; $('file2').onchange = fileOpen;
addEventListener('dragover', e => e.preventDefault());
addEventListener('drop', e => { e.preventDefault(); const f = e.dataTransfer.files[0]; if (f) openReplay(f, { history: 'replace' }); });
addEventListener('popstate', () => openReplay(new URLSearchParams(location.search).get('replay') || GAL.entries[0]?.src || 'replay.json'));

export { openReplay };
