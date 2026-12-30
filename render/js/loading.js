// Loading: open a replay (URL, file, drop, back/forward), build its scene, apply URL parameters.
// One replay at a time. Loading another (browser, prev/next, file, drop, back/forward) frees the
// previous scene's GL objects and resets selection, follow, playback, timeline and HUD caches.
// While a replay is shown the next one loads behind it (progress in #status); a failed load
// leaves the current one in place. The first load uses the full-screen loading plate.
// Each open takes a new load token and aborts the download of the one before (URL or file
// alike); a superseded load stops at its next step: no progress, no parse, no scene, no history.
import { setPathSeconds, fitOnOpen, resetComparison } from './path-panel.js';
import { frameDuty, setupDuty } from './command-post.js';
import { startShot, shotFocus, liveOpening } from './field-shot.js';
import { freshSeed, runURL, simulation, hasHabituation, hasSharedAttention } from './simulation.js';
import { actionSpans } from './activity.js';
import { readRecording, textOf } from './transport.js';
import { openPages } from './pages.js';
import { openLive } from './live.js';
import { selectFilm } from './film.js';
import { BV } from './beliefs.js';
import { M, SCENE, Selection, TER, loadToken, playing, set, tNow } from './state.js';
import { clamp, fmtTick, lerp } from './math.js';
import { decode } from './decode.js';
import { PS, openingCenter, personAt, sampleAt } from './query.js';
import { cam, centerGround, fitContacts, resizeViewport } from './camera.js';
import { gl, glc } from './gl.js';
import { BUILD_MS, buildScene, disposeScene, groundZ } from './scene.js';
import { TUNE } from './config.js';
import { $, resetHUD, setInspectTab, setupUI } from './ui.js';
import { liveViewLink, viewParams } from './view-link.js';
import { currentView, enterClose, leaveClose, setBelief, lens, setMarkers, setSpeed, togglePlay } from './input.js';
import { GAL, renderGallery } from './browser.js';
import { vehiclePos } from './vehicles.js';
import { jumpTo, toggleMoments } from './moments.js';

function status(msg) {
  if (!M) { $('lmsg').textContent = msg; return; }
  const el = $('status'); el.textContent = msg; el.style.display = msg ? 'block' : 'none';
}
function resetView() {
  lens(false,true);
  set({ playing: false }); $('play').textContent = '▶ Play'; set({ tNow: 0 });
  Selection.id = -1; Selection.hover = -1; Selection.veh = -1; Selection.vhover = -1; cam.follow = -1; cam.followVeh = -1; cam.rot = 0; set({ drag: null });
  resetHUD();
  setPathSeconds();
  resetComparison();
  setBelief(false);
  toggleMoments(false);
  if ($('people').open) $('people').close();
  if ($('linkDialog').open) $('linkDialog').close();
  $('brief').classList.remove('expanded');
  $('briefMore').setAttribute('aria-expanded','false');
  $('briefMore').textContent = 'Details ▾';
  $('ticker').innerHTML = ''; $('inspect').classList.remove('open'); $('inspect').innerHTML = '';
}
async function loadJSON(obj, initial, token, entry, chapter, view) {
  status('Building terrain and figures…');
  await new Promise(r => setTimeout(r, 20));
  if (token !== loadToken) return; // superseded by a later load
  const t0 = performance.now();
  const next = decode(obj); // throws on a malformed file before anything is torn down
  const tDec = performance.now() - t0;
  M?.session?.worker.terminate();
  M?.pages?.request?.controller.abort();
  if (typeof obj.pages?.load === 'function') next.pages = obj.pages;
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
  // A synchronous read blocks the UI until all uploads and shaders finish.
  // Only force that round trip for a requested performance measurement.
  if (new URLSearchParams(location.search).has('perf')) {
    const a = performance.now();
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4));
    BUILD_MS.gpu = performance.now() - a;
  }
  setupDuty({leaveClose, togglePlay, setInspectTab});
  { const a = performance.now(); setupUI(); BUILD_MS.ui = performance.now() - a; }
  cam.tx = lerp(ax, obj2[0], 0.55); cam.ty = lerp(ay, obj2[1], 0.55);
  const span = Math.hypot(obj2[0] - ax, obj2[1] - ay) + 120;
  resizeViewport(glc.clientWidth,glc.clientHeight);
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
  if (entry?.sim?.pending) setSpeed(1);
  configureRange(entry, initial);
  configureOpening(entry?.opening, initial, chapter);
  const params = view || new URLSearchParams(initial ? location.search : '');
  const close = params.get('camera') === 'close';
  const aerial = close || ['aerial','field'].includes(params.get('camera'));
  const scripted = ['x','y','rot','zoom','moment','chapter','sel','veh','follow','followVeh','tab','tilt'].some(k=>params.has(k))
    || (params.has('t') && !aerial && !entry?.sim?.pending);
  const pending = entry?.sim?.pending && !entry.opening;
  const cue = entry?.opening || (pending && !M.relief && !M.grounds && !M.airlift && liveOpening([ax,ay],obj2,vehiclePos,!!entry.site?.scope));
  const authored = !scripted && chapter == null && cue?.field && params.get('shot')!=='0';
  if (aerial || (!params.has('camera') && (authored || M.relief))) {
    lens(true,true);
    if (Number.isFinite(cue?.x) && Number.isFinite(cue.y)) centerGround(cue.x,cue.y);
  }
  if (M.relief && !scripted) frameDuty();
  if (initial || view) applyParams(params);
  const auto = pending && !scripted && !params.has('play') && !params.has('t');
  if ((auto || (initial && !location.search && document.documentElement.hasAttribute('data-watch'))) &&
      !entry?.opening && !matchMedia('(prefers-reduced-motion: reduce)').matches) togglePlay();
  if (!BV.on && cam.field && (authored || params.get('shot')==='1')) enterShot(cue);
  if (close) enterClose(params);
  cam.zoomT = cam.zoom; cam.anchor = null;
  $('loading').style.display = 'none'; status('');
  console.log(`scene built in ${(performance.now() - t0).toFixed(0)} ms: ${M.np} persons, ${M.ns} samples, ${SCENE.statics.length} scenery sprites, ${M.nShots} shots`);
  console.log(`scene build: decode ${tDec.toFixed(0)} ms, ` + Object.entries(BUILD_MS).map(([k, v]) => `${k} ${v.toFixed(0)}`).join(', ') + ` ms; terrain ${TER.nx}x${TER.ny} nodes`);
}
function enterShot(cue) {
  if (!startShot(cue)) return;
  if (cam.followVeh >= 0) {
    const p = vehiclePos(cam.followVeh,tNow);
    if (p) centerGround(...shotFocus(tNow,...p));
  } else {
    const st = personAt(M,cam.follow,...sampleAt(M,tNow),{...PS});
    centerGround(...shotFocus(tNow,st.x,st.y));
  }
}
function configureRange(entry, initial) {
  const available = entry?.shelf === 'real' || entry?.shelf === 'typical';
  $('rangeControls').hidden = !available;
  $('longer').hidden = true;
  if (!available) return;
  const params = new URLSearchParams(initial ? location.search : '');
  const watch = M.watch = {
    spans:actionSpans(M), limit:entry.options?.time_limit_s,
    extended:entry.extended, canExtend:!!entry.sim && !entry.extended,
  };
  watch.setAction = action => {
    watch.action = action;
    watch.pausedAt = null;
    $('action').setAttribute('aria-pressed', action);
    $('full').setAttribute('aria-pressed', !action);
  };
  $('action').onclick = () => {
    watch.setAction(true);
    set({playing:false, tNow:watch.spans[0]?.start || 0});
    togglePlay();
  };
  $('full').onclick = () => {
    watch.setAction(false);
    if (!$('watchControls').hidden && entry.opening) return $('watchBeginning').click();
    set({playing:false, tNow:0});
    togglePlay();
  };
  $('longer').onclick = () => openReplay(entry.src, {extend:true, seed:entry.seed, history:entry.sim?.pending ? 'push' : null});
  // Preserve authored chapters, guided studies, and explicit playback links.
  const automatic = !entry.sim?.pending && !entry.opening && !entry.extended && entry.scenario !== 'merville-paths' &&
    !entry.scenario?.startsWith('vedette-') && !['t','moment','play','follow','sel','veh','ui'].some(k=>params.has(k));
  watch.setAction(automatic);
  if (automatic && !M.session && watch.spans.length) set({tNow:watch.spans[0].start});
}

function configureOpening(opening, initial, chapter) {
  const watch = $('watchCue'), beginning = $('watchBeginning');
  const chapters = $('watchChapters');
  chapters.replaceChildren();
  const valid = cue => cue && Number.isFinite(cue.time_s) && cue.time_s >= 0 && cue.time_s < M.duration;
  const hasCue = valid(opening);
  $('watchControls').hidden = !hasCue;
  if (!hasCue) return;
  const start = { x: cam.tx, y: cam.ty, zoom: cam.zoom };
  const startAt = (time, play, cue, manual = true) => {
    if (manual) {
      if (cam.field) lens(false, true);
      M.watch?.setAction(false);
      if ($('brief').classList.contains('expanded')) $('briefMore').click();
    }
    set({ tNow: time, playing: false });
    $('play').textContent = '▶ Play';
    cam.follow = -1; cam.followVeh = -1; cam.anchor = null;
    // A trace selects the person independently of the camera. Several cues can
    // compare people at a single instant without moving the frame.
    const person = cue.path ?? cue.trace ?? cue.sel;
    Selection.id = Selection.veh = -1;
    setInspectTab('state');
    resetComparison();
    if (Number.isInteger(person) && person >= 0 && person < M.np) {
      Selection.id = person;
      if (cue.path !== undefined) setInspectTab('path');
      else if (cue.trace !== undefined) setInspectTab('trace');
    }
    if (person === undefined && Number.isInteger(cue.veh) && M.platforms[cue.veh]) {
      Selection.veh = cue.veh;
    }
    if ((Selection.id >= 0 && cue.path !== undefined) || (Selection.veh >= 0 && cue.trail !== undefined)) {
      setInspectTab('path');
      setPathSeconds(cue.trail);
      if (manual) {
        resetComparison(cue.compare,cue.fit_path);
        if (cue.fit_path) fitOnOpen();
      }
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
    } else if (Number.isInteger(cue.followVeh) && M.platforms[cue.followVeh]) {
      cam.followVeh = cue.followVeh;
      const p = vehiclePos(cam.followVeh, time);
      if (p) centerGround(p[0],p[1]);
    } else if (time === 0) {
      cam.tx = start.x; cam.ty = start.y;
    } else if (Number.isFinite(cue.x) && Number.isFinite(cue.y)) {
      centerGround(cue.x, cue.y);
    }
    const zoom = time === 0 && cam.follow < 0 && cam.followVeh < 0 ? start.zoom : cue.zoom;
    if (Number.isFinite(zoom)) cam.zoom = cam.zoomT = clamp(M.grounds ? Math.min(zoom,cam.W/26,cam.H/24) : zoom, cam.minZoom, cam.maxZoom);
    if (manual && cue.field && time===cue.time_s) { lens(true,true); enterShot(cue); }
    if (Number.isFinite(cue.speed) && cue.speed > 0) setSpeed(cue.speed);
    if (play && cue.paused !== true) togglePlay();
  };
  watch.textContent = (opening.label || 'Watch moment') + ' · ' + fmtTick(opening.time_s);
  watch.onclick = () => startAt(opening.time_s, true, opening);
  const cues = Array.isArray(opening.chapters) ? opening.chapters.filter(valid) : [];
  const label = cue => (cue.label || 'Jump') + ' · ' + fmtTick(cue.time_s);
  // A long event list should leave the battlefield visible.
  if (cues.length > 5) {
    const select = document.createElement('select');
    select.setAttribute('aria-label','Replay moments');
    select.add(new Option('Other moments ('+cues.length+')',''));
    cues.forEach((cue,i) => select.add(new Option(label(cue),i)));
    select.onchange = () => {
      const cue = cues[select.value];
      select.value = '';
      if (cue) startAt(cue.time_s,true,cue);
    };
    chapters.append(select);
  } else for (const cue of cues) {
    const button = document.createElement('button');
    button.textContent = label(cue);
    button.onclick = () => startAt(cue.time_s, true, cue);
    chapters.append(button);
  }
  beginning.onclick = () => startAt(0, true, { ...opening, paused: false });
  const params = new URLSearchParams(initial ? location.search : '');
  const explicitPlayback = ['t', 'moment', 'play'].some(key => params.has(key));
  const play = !explicitPlayback && !matchMedia('(prefers-reduced-motion: reduce)').matches;
  if (initial && params.get('chapter')?.trim()) chapter = Number(params.get('chapter'));
  if (!params.has('t') && !params.has('moment') && Number.isInteger(chapter)) {
    if (chapter === -1) return startAt(0, play, { ...opening, paused:false });
    const cue = opening.chapters?.[chapter];
    if (valid(cue)) return startAt(cue.time_s, play, cue);
  }
  const time = params.has('t') && Number.isFinite(+params.get('t')) ? clamp(+params.get('t'), 0, M.duration) : opening.time_s;
  startAt(time, play, opening, false);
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
function applyParams(q) { // URL parameters for scripted views: moments (1: the list open), moment (k: go to the k-th), t, zoom, rot, sel, follow, veh (select a vehicle and centre on it), x, y, play, speed, markers, tab (state|trace|path), trail (s), ui (0: hide the plates)
  const number = key => {
    const value = q.get(key)?.trim();
    return value && Number.isFinite(+value) ? +value : undefined;
  };
  const person = i => Number.isInteger(i) && i >= 0 && i < M.np;
  const t = number('t'), rot = number('rot'), x = number('x'), y = number('y'), zoom = number('zoom');
  const sel = number('sel'), follow = number('follow'), veh = number('veh');
  if (t !== undefined) set({ tNow: clamp(t, 0, M.duration) });
  if (q.get('camera') !== 'close') {
    if (cam.field && number('tilt') !== undefined) cam.tilt = clamp(number('tilt') * Math.PI/180,.31,Math.PI/2);
    if (rot !== undefined) { cam.rot = rot; cam.yaw = cam.yawTarget = cam.yaw0 + rot * Math.PI / 2; }
  }
  if (x !== undefined || y !== undefined) { cam.follow = -1; cam.followVeh = -1; }
  if (x !== undefined) cam.tx = x;
  if (y !== undefined) cam.ty = y;
  if (cam.field && q.get('belief')==='1' && zoom>0) fitContacts(zoom);
  if (zoom > 0) cam.zoom = cam.zoomT = clamp(zoom, cam.minZoom, cam.maxZoom);
  if (person(sel) || sel === -1) { Selection.id = sel; Selection.veh = -1; }
  const belief = q.get('belief') === '1';
  if (q.has('tab')) setInspectTab(['trace','path'].includes(q.get('tab')) ? q.get('tab') : 'state');
  if (q.has('trail')) setPathSeconds(number('trail'));
  const vehicle = Number.isInteger(veh) && M.platforms[veh];
  if (q.get('tab') === 'path' && (person(sel) || vehicle) && !belief) {
    // A hand-written link needs a useful view. Preserve an explicitly
    // copied camera, including a deliberately tighter frame.
    const fit = [x,y,zoom,follow,number('followVeh')].every(v=>v === undefined || v === -1);
    resetComparison(number('compare'),fit);
    if (fit) fitOnOpen();
  }
  if (follow === -1) cam.follow = -1;
  if (person(follow)) {
    cam.follow = follow;
    if (sel === undefined) Selection.id = follow;
    const st = personAt(M, follow, ...sampleAt(M, tNow), { ...PS });
    centerGround(st.x, st.y);
  }
  if (vehicle && !person(sel)) {
    const p = vehiclePos(veh, tNow);
    if (p) { Selection.veh = veh; Selection.id = -1; if (x === undefined && y === undefined) centerGround(p[0], p[1]); }
  }
  const followVeh = number('followVeh');
  if (Number.isInteger(followVeh) && M.platforms[followVeh]) {
    cam.follow = -1;
    cam.followVeh = followVeh;
  }
  if (belief) {
    setBelief(true);
    // A copied camera is authoritative. For a short observer link,
    // frame the marks when the inspector's dimensions are available.
    BV.fit = q.get('camera') !== 'close' && !['x','y','zoom','follow','followVeh','rot','tilt'].some(key=>q.has(key));
  }
  if (!belief && q.has('moments')) toggleMoments(q.get('moments') !== '0'); // the list of what happened (js/moments.js)
  if (!belief && q.has('moment') && M.moments?.[+q.get('moment')]) jumpTo(M.moments[+q.get('moment')]);
  const speed = number('speed');
  if (speed > 0) setSpeed(speed);
  if (q.has('markers')) setMarkers(q.get('markers') !== '0');
  if (q.get('play') === '1') togglePlay();
  document.body.classList.toggle('noui', q.get('ui') === '0');
}
// The download in flight (an AbortController), aborted by the next open.
let inflight = null;
// A navigation back to the library or a study may not start another load.
// Invalidate file reads, too, even though only a network request can abort.
export function cancelLoad() {
  set({loadToken: loadToken + 1});
  inflight?.abort();
  inflight = null;
  status('');
}
class Superseded extends Error {}
const current = token => { if (token !== loadToken) throw new Superseded('superseded'); };
// A gallery entry may list `parts` (render/SCHEMA.md, "Gallery manifest"): one compressed file or
// several fragments next to the manifest, for hosts that cap file size. Join before decompressing.
async function fetchReplay(url, token, signal, e) {
  if (e?.live && (e.sim || globalThis.rbLive)) return openLive(e, signal, status);
  if (e?.pages && !e.parts) {
    try { return await openPages(e, signal, status); }
    catch (error) {
      current(token);
      console.warn('Paged copy unavailable, opening the original recording.', error);
    }
  }
  return readRecording(url, e, signal, status);
}
// src: a URL (string) or a File. Resolves true once shown, false if it failed or was superseded.
async function openReplay(src, { initial = false, history: hist = null, extend = false, keepView = false, chapter, seed, dispatch, keepScout,
  habituation = hasHabituation(M?.meta?.options), attention = hasSharedAttention(M?.meta?.options) } = {}) {
  const view = keepView && M ? viewParams(currentView()) : null;
  // Back and Forward should show both sides of a comparison at this instant.
  const previous = view && hist === 'push' && liveViewLink(location.href,GAL.liveSource,view);
  if (view && playing) togglePlay();
  const token = loadToken + 1; set({ loadToken: token }); const isFile = typeof src !== 'string', label = isFile ? src.name : src.split('/').pop();
  if (inflight) inflight.abort(); const ctl = isFile ? null : new AbortController(); inflight = ctl;
  if (!M) $('loading').style.display = 'flex';
  let entry;
  try {
    status((isFile ? 'Reading ' : 'Loading ') + label + '…');
    entry = isFile ? undefined : GAL.entries.find(e => sameURL(e.src, src));
    if (entry?.sim?.pending) entry = simulation(entry, seed ?? freshSeed(M?.meta.seed), habituation, attention,
      dispatch ?? (M?.scenario===entry.scenario ? M.relief?.policy : undefined),
      keepScout ?? (M?.scenario===entry.scenario && M.relief?.keep_scout));
    if (extend) {
      // An independent simulation. Saved points contain the original deadline.
      const args = [...entry.sim.args], i = args.indexOf('--limit');
      const limit = entry.options.time_limit_s * 2;
      if (!Number.isFinite(limit)) throw Error('No time limit available');
      if (i < 0) args.push('--limit', String(limit));
      else args[i+1] = String(limit);
      entry = {...entry, extended:true, duration_s:limit, options:{...entry.options, time_limit_s:limit},
        sim:{...entry.sim, args, snapshots:[]}, film:null, opening:null};
    }
    const obj = isFile ? await textOf(src).then(t => { current(token); return JSON.parse(t); }) : await fetchReplay(src, token, ctl.signal, entry);
    if (token !== loadToken) return false;
    await loadJSON(obj, initial, token, entry, chapter, view);
    if (token === loadToken) selectFilm(entry, M.duration, initial);
    if (token !== loadToken) return false;
  } catch (err) {
    if (token !== loadToken || err instanceof Superseded) return false;
    if (M) setTimeout(() => { if (token === loadToken) status(''); }, 6000);
    if (entry?.sim?.pending) {
      status(`Could not start ${entry.cat?.title || entry.scenario}. ${err.message} Press G to browse scenarios.`);
    } else {
      status(M ? `Could not load ${label}: ${err.message}` : `No replay loaded (${err.message}). Open a file generated by: rb replay --scenario NAME --out replay.json` + (GAL.entries.length ? ', or press G to browse the replays' : ''));
    }
    console.error(err);
    return false;
  } finally {
    if (inflight === ctl) inflight = null;
  }
  GAL.source = isFile || extend || M.session || location.protocol === 'file:' ? null : src;
  GAL.liveSource = entry?.sim?.pending && location.protocol !== 'file:' ? entry : null;
  $('copyView').hidden = !GAL.source && !GAL.liveSource;
  GAL.cur = isFile ? -1 : GAL.entries.findIndex(e => sameURL(e.src, src));
  if (entry?.sim?.pending && (hist || initial) && location.protocol !== 'file:') {
    const address = view ? liveViewLink(location.href,entry,view) : runURL(location.href,entry,entry.seed,initial);
    if (previous) history.replaceState(null, '', previous);
    history[hist === 'push' ? 'pushState' : 'replaceState'](null, '', address);
  } else if (hist && location.protocol !== 'file:') { // keep ?replay= in step (the gallery= parameter is kept, view parameters are dropped)
    const q = new URLSearchParams(location.search), g = q.get('gallery');
    const url = isFile ? location.pathname + (g ? '?gallery=' + encodeURIComponent(g) : '') : location.pathname + '?replay=' + src.split('/').map(encodeURIComponent).join('/') + (g ? '&gallery=' + encodeURIComponent(g) : '');
    const cue = !isFile && Number.isInteger(chapter) ? '&chapter='+chapter : '';
    history[hist === 'push' ? 'pushState' : 'replaceState'](null, '', url+cue);
  }
  renderGallery();
  return true;
}
const sameURL = (a, b) => new URL(a, location.href).href === new URL(b, location.href).href;
export { openReplay };
