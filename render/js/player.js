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
//   camera.js     orthographic 2.5D camera, picking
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
import { SHM } from './shadow.js';
import './quality.js'; // the Quality plate: fidelity settings from localStorage (before the first frame)
import { PS, personAt, sampleAt } from './query.js';
import { cam, centerGround, unproject, updateCamera } from './camera.js';
import { render } from './frame.js';
import { $, drawMinimap, drawOverlay, drawTimeline, updateHUD } from './ui.js';
import { clampCam } from './input.js';
import { liveReady } from './live.js';
import { openReplay } from './loading.js';
import { PlaybackClock } from './playback.js';
import { actionStep } from './activity.js';
import { pageReady } from './pages.js';
import { setKicker } from './ui.js';
export { openReplay };
import { GAL } from './browser.js';
import { vehiclePos } from './vehicles.js';
import { gl } from './gl.js';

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
  'keydown','change','wheel','visibilitychange','materialready','pageshow']) {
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
  const state = [M, M.T, M.duration, playing, tNow, speed, showMarkers, Selection.id, Selection.veh,
    Selection.hover, Selection.vhover, cam.zoom, cam.yaw, cam.tx, cam.ty, devicePixelRatio];
  if (state.some((v,i)=>v !== previous[i])) { previous = state; invalidate(); }
  if (dirty) dirty--;
  else if (!playing && !(PERF && !perfDone)) return false;
  return true;
}
const filmDialog = document.getElementById('filmDialog');
function frame(now) {
  const dt = Math.min(0.1, (now - lastFrame) / 1000); lastFrame = now;
  if (document.hidden || filmDialog.open || GAL.open) { waitForFrame(); return; }
  if (M) {
    if (M.session && !liveReady(M)) { waitForFrame(); return; }
    if (M.pages && !pageReady(M)) { waitForFrame(); return; }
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
      if (M.session && tNow > M.T[M.ns - 1]) { waitForFrame(); return; }
    }
    if (M.pages && !pageReady(M)) { waitForFrame(); return; }
    const dy = cam.yawTarget - cam.yaw; cam.yaw += Math.abs(dy) < 1e-3 ? dy : dy * Math.min(1, dt * 9);
    if (cam.zoomT && cam.zoomT !== cam.zoom) { // ease the zoom in log space, re-anchoring under the cursor
      const lz = Math.log(cam.zoomT / cam.zoom);
      cam.zoom = Math.abs(lz) < 0.002 ? cam.zoomT : cam.zoom * Math.exp(lz * Math.min(1, dt * 14));
      if (cam.anchor && cam.follow < 0 && !(cam.followVeh >= 0)) { updateCamera(); const [hx, hy] = unproject(cam.anchor[0], cam.anchor[1]); cam.tx += cam.anchor[2] - hx; cam.ty += cam.anchor[3] - hy; clampCam(); }
    }
    // A paused seek (including an arriving page) should frame the chosen
    // subject immediately, without a long sequence of near-identical redraws.
    const followEase = playing ? Math.min(1, dt * 4) : 1;
    if (cam.follow >= 0) { const [s0, s1, fr] = sampleAt(M, tNow), st = personAt(M, cam.follow, s0, s1, fr, { ...PS }); centerGround(st.x, st.y, followEase); }
    if (cam.followVeh >= 0) { const p = vehiclePos(cam.followVeh, tNow); if (p) { centerGround(p[0], p[1], followEase); } }
    if (PERF && !perfDone && --perfWait < 0) { perfDone = true; perfRun(); }
    if (needsFrame()) {
      render(); drawOverlay(); drawTimeline(); drawMinimap(); updateHUD();
    } else if (buffered !== M.session?.buffered) drawTimeline();
    buffered = M.session?.buffered;
  }
  requestAnimationFrame(frame);
}

GAL.setKicker = setKicker;
requestAnimationFrame(frame);
