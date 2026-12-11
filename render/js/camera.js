// Camera: orthographic 2.5D camera, projection and picking against the ground.
import { BIO, TER, depthRange } from './state.js';
import { TUNE } from './config.js';
import { clamp } from './math.js';
import { groundZ } from './scene.js';

const cam = { tx: 0, ty: 0, tz: 0, zoom: 2, minZoom: 0.25, rot: 0, yaw: 0, yawTarget: 0, yaw0: 0, W: 1, H: 1, follow: -1, followVeh: -1 };
const VP = new Float32Array(16);
let camR = [1, 0, 0], camF = [0, 1, 0], camU = [0, 0, 1], sunDir = [0, 0, 1], sunOff = [0, 0];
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
  // Sun: fixed relative to the camera (from the left, slightly behind), so lighting reads the same in every view.
  const el = BIO.sunEl * Math.PI / 180, ce = Math.cos(el);
  const hx = -0.86 * camR[0] + 0.5 * camF[0], hy = -0.86 * camR[1] + 0.5 * camF[1], hl = Math.hypot(hx, hy);
  sunDir = [hx / hl * ce, hy / hl * ce, Math.sin(el)];
  const cot = Math.min(2.2, ce / Math.sin(el));
  sunOff = [-hx / hl * cot, -hy / hl * cot];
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

export { VP, cam, camF, camR, camU, project, sunDir, sunOff, unproject, updateCamera };
