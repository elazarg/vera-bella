// =====================================================================================
// Real Bellum battle view. A pure consumer of the replay JSON written by `rb replay`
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
//   main.js       this file: the animation loop and start-up
// The selection (state.js `Selection`) is the hook for a future command layer.
// =====================================================================================
import { M, SCENE, playing, set, speed, tNow } from './state.js';
import { SHM } from './shadow.js';
import './quality.js'; // the Quality plate: fidelity settings from localStorage (before the first frame)
import { lerp } from './math.js';
import { PS, personAt, sampleAt } from './query.js';
import { cam, unproject, updateCamera } from './camera.js';
import { render } from './frame.js';
import { $, drawMinimap, drawOverlay, drawTimeline, updateHUD } from './ui.js';
import { clampCam } from './input.js';
import { openReplay } from './loading.js';
import { GAL, setupGallery, toggleGallery } from './browser.js';
import { vehiclePos } from './vehicles.js';
import { gl } from './gl.js';

let lastFrame = performance.now();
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

const filmDialog = document.getElementById('filmDialog');
function frame(now) {
  const dt = Math.min(0.1, (now - lastFrame) / 1000); lastFrame = now;
  if (filmDialog.open) { requestAnimationFrame(frame); return; }
  if (M) {
    if (playing) { set({ tNow: tNow + dt * speed }); if (tNow >= M.duration) { set({ tNow: M.duration, playing: false }); $('play').textContent = '▶ Play'; } }
    const dy = cam.yawTarget - cam.yaw; cam.yaw += Math.abs(dy) < 1e-3 ? dy : dy * Math.min(1, dt * 9);
    if (cam.zoomT && cam.zoomT !== cam.zoom) { // ease the zoom in log space, re-anchoring under the cursor
      const lz = Math.log(cam.zoomT / cam.zoom);
      cam.zoom = Math.abs(lz) < 0.002 ? cam.zoomT : cam.zoom * Math.exp(lz * Math.min(1, dt * 14));
      if (cam.anchor && cam.follow < 0 && !(cam.followVeh >= 0)) { updateCamera(); const [hx, hy] = unproject(cam.anchor[0], cam.anchor[1]); cam.tx += cam.anchor[2] - hx; cam.ty += cam.anchor[3] - hy; clampCam(); }
    }
    if (cam.follow >= 0) { const [s0, s1, fr] = sampleAt(M, tNow), st = personAt(M, cam.follow, s0, s1, fr, { ...PS }); cam.tx = lerp(cam.tx, st.x, Math.min(1, dt * 4)); cam.ty = lerp(cam.ty, st.y, Math.min(1, dt * 4)); }
    if (cam.followVeh >= 0) { const p = vehiclePos(cam.followVeh, tNow); if (p) { cam.tx = lerp(cam.tx, p[0], Math.min(1, dt * 4)); cam.ty = lerp(cam.ty, p[1], Math.min(1, dt * 4)); } }
    if (PERF && !perfDone && --perfWait < 0) { perfDone = true; perfRun(); }
    render(); drawOverlay(); drawTimeline(); drawMinimap(); updateHUD();
  }
  requestAnimationFrame(frame);
}

// Start: the replay named by ?replay=; else, with a manifest, its first entry (browser open);
// else replay.json as before.
{
  const q = new URLSearchParams(location.search), galURL = q.get('gallery') || 'gallery/index.json', src = q.get('replay');
  fetch(galURL).then(r => { if (!r.ok) throw new Error(`HTTP ${r.status}`); return r.json(); }).then(m => {
    setupGallery(m, galURL);
    return GAL.entries.find(e => e.file === m.featured);
  }).catch(err => { GAL.err = `No replay list found at ${galURL} (${err.message}).`; }).then(featured => {
    if (src) return openReplay(src, { initial: true }).then(async shown => {
      if (!shown && !M && featured && await openReplay(featured.src, { initial: true, history: 'replace' })) {
        const note = 'That recording is unavailable. Showing ' + featured.title + '.';
        if (filmDialog.open) $('filmCaption').textContent = note;
        else { $('status').textContent = note; $('status').style.display = 'block'; }
        return true;
      }
      return shown;
    });
    const named = GAL.entries.find(e => e.scenario === q.get('scene'));
    if (named) return openReplay(named.src, { initial: true });
    if (featured) return openReplay(featured.src, { initial: true, history: 'replace' });
    if (GAL.entries.length) { toggleGallery(true); return openReplay(GAL.entries[GAL.order[0] ?? 0].src, { initial: true, history: 'replace' }); }
    return openReplay('replay.json', { initial: true });
  });
}
requestAnimationFrame(frame);
