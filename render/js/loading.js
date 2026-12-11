// Loading: open a replay (URL, file, drop, back/forward), build its scene, apply URL parameters.
// One replay at a time. Loading another (browser, prev/next, file, drop, back/forward) frees the
// previous scene's GL objects and resets selection, follow, playback, timeline and HUD caches.
// While a replay is shown the next one loads behind it (progress in #status); a failed load
// leaves the current one in place. The first load uses the full-screen loading plate.
// Each open takes a new load token and aborts the download of the one before (URL or file
// alike); a superseded load stops at its next step: no progress, no parse, no scene, no history.
import { M, SCENE, Selection, TER, loadToken, set, tNow } from './state.js';
import { lerp } from './math.js';
import { decode } from './decode.js';
import { PS, personAt, sampleAt } from './query.js';
import { cam } from './camera.js';
import { glc } from './gl.js';
import { buildScene, disposeScene, groundZ } from './scene.js';
import { TUNE } from './config.js';
import { $, resetHUD, setInspectTab, setupUI } from './ui.js';
import { setMarkers, setSpeed, togglePlay } from './input.js';
import { GAL, renderGallery } from './browser.js';
import { vehiclePos } from './vehicles.js';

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
async function loadJSON(obj, initial, token = loadToken) {
  status('Building terrain and figures…');
  await new Promise(r => setTimeout(r, 20));
  if (token !== loadToken) return; // superseded by a later load
  const t0 = performance.now();
  const next = decode(obj); // throws on a malformed file before anything is torn down
  disposeScene(SCENE); set({ SCENE: null }); resetView();
  set({ M: next });
  // initial camera: attackers advance up-screen; frame the attackers and the objective (the
  // opening yaw before the scene is built: the tree impostors are lit for it, vegetation.js)
  const [s0] = sampleAt(M, 0); const att = M.meta.attacker ?? 0; let ax = 0, ay = 0, n = 0;
  for (let i = 0; i < M.np; i++) if (M.persons[i].side === att) { ax += M.X[s0 * M.np + i]; ay += M.Y[s0 * M.np + i]; n++; }
  ax /= Math.max(1, n); ay /= Math.max(1, n);
  const obj2 = M.meta.objective || [M.ter.w / 2, M.ter.h / 2];
  const dir = Math.atan2(obj2[1] - ay, obj2[0] - ax);
  cam.yaw0 = dir - Math.PI / 2 + Math.PI / 4; cam.yaw = cam.yawTarget = cam.yaw0;
  set({ SCENE: buildScene() }); setupUI();
  cam.tx = lerp(ax, obj2[0], 0.55); cam.ty = lerp(ay, obj2[1], 0.55);
  const span = Math.hypot(obj2[0] - ax, obj2[1] - ay) + 120;
  cam.W = glc.clientWidth; cam.H = glc.clientHeight;
  cam.minZoom = Math.min(0.25, 0.8 * Math.min(cam.W, cam.H) / Math.hypot(TER.w, TER.h));
  cam.zoom = Math.min(12, Math.min(cam.W, cam.H * 1.3) / span);
  if (cam.zoom < 0.6) {
    // Fit the whole map when the usual opening view would crop a large engagement.
    const c = Math.abs(Math.cos(cam.yaw)), s = Math.abs(Math.sin(cam.yaw));
    const w = c * TER.w + s * TER.h, h = (s * TER.w + c * TER.h) * Math.sin(TUNE.pitch);
    cam.tx = TER.w / 2; cam.ty = TER.h / 2;
    cam.zoom = 0.85 * Math.min(cam.W / w, cam.H / h);
  }
  set({ tNow: 0 });
  if (initial) applyParams();
  cam.zoomT = cam.zoom; cam.anchor = null;
  $('loading').style.display = 'none'; status('');
  console.log(`scene built in ${(performance.now() - t0).toFixed(0)} ms: ${M.np} persons, ${M.ns} samples, ${SCENE.statics.length} scenery sprites, ${M.nShots} shots`);
}
function applyParams() { // URL parameters for scripted views: t, zoom, rot, sel, follow, veh (select a vehicle and centre on it), x, y, play, speed, markers, tab (state|trace), ui (0: hide the plates)
  const q = new URLSearchParams(location.search);
  if (q.has('t')) set({ tNow: +q.get('t') });
  if (q.has('rot')) { const r = +q.get('rot'); cam.rot = r; cam.yaw = cam.yawTarget = cam.yaw0 + r * Math.PI / 2; }
  if (q.has('x')) cam.tx = +q.get('x'); if (q.has('y')) cam.ty = +q.get('y');
  if (q.has('zoom')) cam.zoom = cam.zoomT = +q.get('zoom');
  if (q.has('sel')) Selection.id = +q.get('sel');
  if (q.has('tab')) setInspectTab(q.get('tab') === 'trace' ? 'trace' : 'state');
  if (q.has('follow')) { cam.follow = +q.get('follow'); Selection.id = cam.follow; const [s0, s1, fr] = sampleAt(M, tNow), st = personAt(M, cam.follow, s0, s1, fr, { ...PS }); cam.tx = st.x; cam.ty = st.y; }
  if (q.has('veh')) { const k = +q.get('veh'), p = vehiclePos(k, tNow); if (p) { Selection.veh = k; if (!q.has('x')) { const f = (groundZ(p[0], p[1]) - cam.tz) / Math.tan(TUNE.pitch); cam.tx = p[0] - Math.sin(cam.yaw) * f; cam.ty = p[1] + Math.cos(cam.yaw) * f; } } }
  if (q.has('speed')) setSpeed(+q.get('speed'));
  if (q.has('markers')) setMarkers(q.get('markers') !== '0');
  if (q.get('play') === '1') togglePlay();
  document.body.classList.toggle('noui', q.get('ui') === '0');
}
// The download in flight (an AbortController), aborted by the next open.
let inflight = null;
class Superseded extends Error {}
const current = token => { if (token !== loadToken) throw new Superseded('superseded'); };
// A gallery entry may list `parts` (render/SCHEMA.md, "Gallery manifest"): the replay's bytes in
// several files next to the manifest, for hosts that cap a file's size; they are fetched in order
// and joined.
async function fetchReplay(url, label, token, signal) {
  const e = GAL.entries.find(x => sameURL(x.src, url)), dir = url.slice(0, url.lastIndexOf('/') + 1);
  const urls = Array.isArray(e?.parts) && e.parts.length ? e.parts.map(p => dir + p) : [url];
  const parts = []; let got = 0;
  for (const u of urls) {
    const r = await fetch(u, { signal }); current(token); if (!r.ok) throw new Error(`${u}: HTTP ${r.status}`);
    const total = urls.length > 1 ? e.bytes || 0 : +r.headers.get('content-length') || 0, rd = r.body.getReader();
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
    await loadJSON(obj, initial, token);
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
