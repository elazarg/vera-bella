// =====================================================================================
// Vera Bella battle view. A pure consumer of the replay JSON written by `rb replay`
// (schema documented in render/SCHEMA.md). No simulation logic lives here: everything
// drawn is either replay data, an interpolation of it, or decoration derived from it.
//
// Native ES modules, no build step (serve render/ over HTTP; all paths are relative):
//   state.js      shared mutable state (replay Model, scene, playback, selection); set({...}) writes
//   catalogue.js  presentation data from catalogue/*.json: eras and uniforms, biomes, scenario fallbacks
//   config.js     side markers, era detection, side uniforms, tunables
//   math.js       hashing, noise, small helpers
//   decode.js     replay JSON (v2, with v1 fallback) -> Model (dense typed arrays)
//   query.js      Model state at time t (interpolation, event windows)
//   camera.js     field and map cameras, picking
//   sprites.js    procedural soldier / tree / effect sprites into atlases
//   shaders.js    GLSL sources;  gl.js  WebGL2 context, programs, buffers
//   scene.js      terrain mesh, albedo (with worn ground), walls and their shadows, dug positions, wire, scenery
//   frame.js      per-frame instance building and drawing
//   ui.js         HUD, timeline, minimap, inspect panel;  input.js  mouse and keys
//   loading.js    open a replay, URL parameters;  browser.js  replay browser (gallery manifest)
//   main.js       entry and browsing; player.js starts the renderer on demand
// The selection (state.js `Selection`) is the hook for a future command layer.
// =====================================================================================
import { M, SCENE, Selection, playing, set, speed, tNow, showMarkers } from './state.js';
import { strideStudy } from './stride-study.js';
import { SHM } from './shadow.js';
import './quality.js'; // the Quality plate: fidelity settings from localStorage (before the first frame)
import { PS, personAt, sampleAt } from './query.js';
import { cam, centerGround, unproject, updateCamera } from './camera.js';
import { render } from './frame.js';
import { BV, beliefView } from './beliefs.js';
import { $, drawMinimap, drawOverlay, drawTimeline, updateHUD } from './ui.js';
import { clampCam, closeButton, leaveClose } from './input.js';
import { finishAscent, tryDescent, updateClose } from './close-follow.js';
import { liveReady } from './live.js';
import { openReplay } from './loading.js';
import { footDepth } from './decode.js';
import { shotFocus } from './field-shot.js';
import { PlaybackClock } from './playback.js';
import { actionStep } from './activity.js';
import { pageReady } from './pages.js';
import { setKicker } from './ui.js';
export { openReplay };
export { cancelLoad } from './loading.js';
import { GAL } from './browser.js';
import { vehiclePos } from './vehicles.js';
import { gl } from './gl.js';

const peopleDialog = document.getElementById('people'), linkDialog = document.getElementById('linkDialog');
let lastFrame = performance.now();
const clock = new PlaybackClock();
document.addEventListener('visibilitychange', () => clock.reset());
function waitForFrame() {
  clock.reset();
  requestAnimationFrame(frame);
}
// ?perf=N: after the replay is shown, time N frames back to back (render, then a 1-pixel read to wait for the GPU) and log
// the mean and worst frame time (ms) to the console. For comparing renderer changes.
const PERF = +(new URLSearchParams(location.search).get('perf') || 0);
let perfWait = 3, perfDone = false; const PX = new Uint8Array(4);
function perfRun() {
  const T = [], C = [];
  for (let i = 0; i < PERF; i++) { const t0 = performance.now(); render(); const t1 = performance.now(); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, PX); T.push(performance.now() - t0); C.push(t1 - t0); }
  const mean = a => a.reduce((s, v) => s + v, 0) / a.length;
  console.log(`perf: ${PERF} frames, ${cam.W}x${cam.H}, zoom ${cam.zoom.toFixed(1)}: frame ${mean(T).toFixed(1)} ms mean, ${Math.max(...T).toFixed(1)} ms worst; CPU (build + submit) ${mean(C).toFixed(1)} ms; terrain level ${SCENE.terrain.level}, ${Math.round(SCENE.terrain.drawn / 1000)}k triangles, shadow map ${SHM.on ? 'on' : 'off'}`);
}

// The canvas keeps its last composited frame. Keep polling the worker and
// camera, but a stationary paused view needs no scene upload or GPU passes.
// A second frame lets the figure budget use the updated screen positions.
let dirty = 2, previous = [], buffered;
const invalidate = () => { dirty = 2; };
for (const type of ['resize','pointermove','pointerout','pointerdown','pointerup','click',
  'keydown','change','wheel','visibilitychange','materialready','comparisonready','pageshow']) {
  addEventListener(type, event => {
    // Timeline gestures redraw their own canvas. A seek changes tNow, which
    // already invalidates the scene. Hovering and zooming need no GPU pass.
    if (event.target.closest?.('#timeRow')) {
      if (type !== 'keydown' || ['ArrowLeft','ArrowRight','ArrowUp','ArrowDown','Home','End','+','=','-','0'].includes(event.key)) return;
    }
    invalidate();
  }, {capture:true, passive:true});
}
function needsFrame() {
  const state = [M, BV.on, BV.focus, BV.fit, M.T, M.duration, playing, tNow, speed, showMarkers, Selection.id, Selection.veh,
    Selection.hover, Selection.vhover, cam.field, cam.close, cam.tilt, cam.lift, cam.zoom, cam.yaw, cam.tx, cam.ty, devicePixelRatio];
  if (state.some((v,i)=>v !== previous[i])) { previous = state; invalidate(); }
  if (dirty) dirty--;
  else if (!playing && !(PERF && !perfDone)) return false;
  return true;
}
// On a phone the inspector sits below the map in portrait and to its
// right in landscape. Follow in the part of the map the reader can see.
const smallView = matchMedia('(max-width:780px), (max-height:560px)');
function followGround(x,y,ease) {
  const inspect = $('inspect');
  if ((!smallView.matches && !cam.field) || !inspect.offsetWidth) return centerGround(x,y,ease);
  const box = inspect.getBoundingClientRect();
  const side = box.left > .45*cam.W;
  const right = side ? box.left : cam.W;
  // At shoulder height an offset along the look direction can push the
  // subject behind the camera. Keep the horizon fixed beside the inspector.
  if (side && cam.field) return centerGround(x,y,ease, right/2,cam.H/2);
  const bottom = side ? $('bar').getBoundingClientRect().top : box.top;
  const top = Math.min($('hud').getBoundingClientRect().bottom, bottom*.65);
  centerGround(x, y, ease, right/2, (top+bottom)/2);
}
function followSubject(dt) {
  const observer = beliefView();
  const detached = !!observer && (observer.frozen || !observer.person);
  if ($('closeFollow').disabled !== detached) $('closeFollow').disabled = detached;
  if (detached) {
    // The observer's last picture cannot follow a recovered vehicle
    // or the later movement of a casualty on a stretcher.
    if (cam.close) leaveClose(false);
    cam.follow = cam.followVeh = -1;
    cam.shot = null;
    if (observer.pos && BV.fit) centerGround(...observer.pos);
    return;
  }
  if (cam.close) {
    if (updateClose(dt)) {
      if (finishAscent()) closeButton();
      return;
    }
    leaveClose(false);
  }
  // A paused seek (including an arriving page) should frame the chosen
  // subject immediately, without a long sequence of near-identical redraws.
  const followEase = playing ? Math.min(1, dt * 4) : 1;
  if (cam.shot && (cam.follow !== (cam.shot.person ?? -1) ||
                   cam.followVeh !== (cam.shot.vehicle ?? -1))) cam.shot = null;
  if (!cam.shot && cam.follow < 0) cam.lift = 0;
  const ease = cam.shot && playing && speed <= 2 ? 1-Math.exp(-dt*2.7) : followEase;
  if (cam.follow >= 0) {
    const st = personAt(M,cam.follow,...sampleAt(M,tNow),{...PS});
    if (cam.field && !cam.shot) {
      const target = -footDepth(st.x,st.y,st.posture,st.status >= 2) - (st.posture === 2 ? .5 : 0);
      cam.lift += (target-cam.lift)*ease;
    }
    followGround(...shotFocus(tNow,st.x,st.y),ease);
  }
  if (cam.followVeh >= 0) {
    const p = vehiclePos(cam.followVeh,tNow);
    if (p) followGround(...shotFocus(tNow,...p),ease);
  }
}

const filmDialog = document.getElementById('filmDialog');
function frame(now) {
  const dt = Math.min(0.1, (now - lastFrame) / 1000); lastFrame = now;
  if (document.hidden || document.getElementById('study')?.open || filmDialog.open || peopleDialog.open || linkDialog.open || GAL.open) { waitForFrame(); return; }
  if (M) {
    if (M.session && !liveReady(M)) { waitForFrame(); return; }
    if (M.pages && !pageReady(M)) { waitForFrame(); return; }
    if (M.scenario==='drill-march-us' && strideStudy(dt,render)) { waitForFrame(); return; }
    const target = clock.tick(now, playing, tNow, speed);
    if (playing) {
      const next = Math.min(M.duration, target);
      const step = M.watch?.action ? actionStep(M, tNow, next) : {time:next};
      if (step.time !== next) clock.reset();
      set({ tNow: step.time });
      if (step.pause) {
        M.watch.setAction(false);
        M.watch.pausedAt = tNow;
      }
      if (step.pause || tNow >= M.duration) { set({ playing: false }); $('play').textContent = '▶ Play'; }
      // A fast frame can cross the window end. Wait for the matching samples
      // before drawing the new clock, inspector and positions together.
      if (M.session && tNow >= M.T[M.ns - 1] && !liveReady(M)) { waitForFrame(); return; }
    }
    if (M.pages && !pageReady(M)) { waitForFrame(); return; }
    const dy = cam.yawTarget - cam.yaw; cam.yaw += Math.abs(dy) < 1e-3 ? dy : dy * Math.min(1, dt * 9);
    if (cam.zoomT && cam.zoomT !== cam.zoom) { // ease the zoom in log space, re-anchoring under the cursor
      const lz = Math.log(cam.zoomT / cam.zoom);
      // Bound motion in log distance. A burst of wheel events should
      // still pass through the intermediate angles on a slow display.
      const turning = cam.close?.glide || (cam.approach && cam.distance<95);
      const step = Math.sign(lz)*Math.min(Math.abs(lz)*(1-Math.exp(-dt*17)),dt*3.6,turning ? .13 : Infinity);
      cam.zoom = Math.abs(lz) < 0.002 ? cam.zoomT : cam.zoom * Math.exp(step);
      if (cam.anchor && cam.follow < 0 && !(cam.followVeh >= 0)) { updateCamera(); const [hx, hy] = unproject(cam.anchor[0], cam.anchor[1]); cam.tx += cam.anchor[2] - hx; cam.ty += cam.anchor[3] - hy; clampCam(); }
      else if (cam.field && !cam.close) clampCam();
    }
    followSubject(dt);
    if (cam.approach && !cam.close && !$('closeFollow').disabled && tryDescent()) {
      updateClose(0);
      closeButton();
    }
    if (PERF && !perfDone && --perfWait < 0) { perfDone = true; perfRun(); }
    if (needsFrame()) {
      // A requested fit needs the inspector's actual size. Lay it out
      // before drawing so the first frame uses the new projection too.
      const fitting = BV.on && BV.fit;
      if (fitting) updateHUD();
      render(); drawOverlay(); drawTimeline(); drawMinimap();
      if (!fitting) updateHUD();
    } else if (buffered !== M.session?.buffered) drawTimeline();
    buffered = M.session?.buffered;
  }
  requestAnimationFrame(frame);
}

GAL.setKicker = setKicker;
requestAnimationFrame(frame);
