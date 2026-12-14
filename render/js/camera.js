// Camera: orthographic 2.5D camera, projection and picking against the ground.
import { BIO, M, TER, depthRange, tNow } from './state.js';
import { sunAt } from './sun.js';
import { TUNE } from './config.js';
import { clamp, lerp } from './math.js';
import { groundZ } from './scene.js';

const cam = { tx: 0, ty: 0, tz: 0, zoom: 2, minZoom: 0.25, maxZoom: 60, rot: 0, yaw: 0, yawTarget: 0, yaw0: 0, W: 1, H: 1, follow: -1, followVeh: -1 };
const VP = new Float32Array(16);
let camR = [1, 0, 0], camF = [0, 1, 0], camU = [0, 0, 1], sunDir = [0, 0, 1], sunOff = [0, 0];
// The replay's sun (`meta.sun`, render/SCHEMA.md), when the scenario has one.
function replaySun() { const s = M?.meta?.sun; return s && Array.isArray(s.dir) && s.dir.length === 3 ? s : null; }
// Direction of the sun as [azimuth (map angle from +x, counter-clockwise), elevation], radians.
// A replay with a sun: as it stands at t (or at the start for older replays), on the map, its elevation kept within
// 5-85 degrees (a sun below the horizon still lights the shading; the light level dims it).
// Otherwise the opening view is lit from the left at the biome's elevation.
// With `meta.sun.jd0` (the place and the time) it moves with the clock (js/sun.js).
function sunAngles() {
  const s0 = replaySun();
  if (!s0) return [cam.yaw0 + Math.atan2(0.5, -0.86), BIO.sunEl * Math.PI / 180];
  const s = sunAt(s0, tNow) || s0;
  const el = (Number.isFinite(s.el_deg) ? s.el_deg : Math.asin(clamp(s.dir[2], -1, 1)) * 180 / Math.PI);
  return [Math.atan2(s.dir[1], s.dir[0]), clamp(el, 5, 85) * Math.PI / 180];
}
// A follow point lies on the terrain, while the camera plane is at the
// mean map elevation. Project the height difference along the current yaw.
function centerGround(x, y, ease = 1) {
  // Rewinding past a followed person's arrival must preserve the last valid view.
  if (!Number.isFinite(x) || !Number.isFinite(y)) return;
  const f = (groundZ(x, y) - cam.tz) / Math.tan(TUNE.pitch);
  cam.tx = lerp(cam.tx, x - Math.sin(cam.yaw) * f, ease);
  cam.ty = lerp(cam.ty, y + Math.cos(cam.yaw) * f, ease);
}

function updateCamera() {
  const a = cam.yaw, sp = Math.sin(TUNE.pitch), cp = Math.cos(TUNE.pitch);
  camR = [Math.cos(a), Math.sin(a), 0]; camF = [-Math.sin(a), Math.cos(a), 0];
  camU = [camF[0] * sp, camF[1] * sp, cp];
  const kx = 2 * cam.zoom / cam.W, ky = 2 * cam.zoom / cam.H, D = depthRange;
  const tR = cam.tx * camR[0] + cam.ty * camR[1], tF = cam.tx * camF[0] + cam.ty * camF[1];
  VP.set([camR[0] * kx, camF[0] * sp * ky, camF[0] * cp / D, 0,
          camR[1] * kx, camF[1] * sp * ky, camF[1] * cp / D, 0,
          0, cp * ky, -sp / D, 0,
          -tR * kx, (-tF * sp - cam.tz * cp) * ky, (-tF * cp + cam.tz * sp) / D, 1]);
  // Light the opening view from the left (or from the replay's sun), then keep that direction
  // fixed on the map.
  const [az, el] = sunAngles(), ce = Math.cos(el);
  const hx = Math.cos(az), hy = Math.sin(az);
  sunDir = [hx * ce, hy * ce, Math.sin(el)];
  const cot = Math.min(2.2, ce / Math.sin(el));
  sunOff = [-hx * cot, -hy * cot];
}
function project(x, y, z) { // world → CSS px
  const cx = VP[0] * x + VP[4] * y + VP[8] * z + VP[12], cy = VP[1] * x + VP[5] * y + VP[9] * z + VP[13];
  return [(cx * 0.5 + 0.5) * cam.W, (0.5 - cy * 0.5) * cam.H];
}
function unproject(px, py) { // CSS px → ground point (iterated against terrain height)
  const sx = (px - cam.W / 2) / cam.zoom, sy = -(py - cam.H / 2) / cam.zoom, sp = Math.sin(TUNE.pitch), cp = Math.cos(TUNE.pitch);
  let z = cam.tz, x = 0, y = 0;
  for (let it = 0; it < 4; it++) {
    const f = (sy - (z - cam.tz) * cp) / sp;
    x = cam.tx + camR[0] * sx + camF[0] * f; y = cam.ty + camR[1] * sx + camF[1] * f;
    z = groundZ(clamp(x, 0, TER.w), clamp(y, 0, TER.h));
  }
  return [x, y];
}

export { VP, cam, camF, camR, camU, centerGround, project, replaySun, sunAngles, sunDir, sunOff, unproject, updateCamera };
