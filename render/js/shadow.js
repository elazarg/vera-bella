// Shadow: a sun shadow map over the ground in view when zoomed in (vehicles and men cast; the
// ground, walls, vehicles and men receive). Off at overview zoom, where the soft decal shadows
// under each vehicle and man stand in (frame.js, vehicles.js).
import { TUNE } from './config.js';
import { PR, gl } from './gl.js';
import { cam, camF, camR, sunDir, unproject } from './camera.js';
import { groundZ } from './scene.js';

const SIZE = 2048, UNIT = 5;
// hooks: pre (once a frame, after the camera and before anything is built or drawn: vegetation
// culling, viewer aids) and cast (extra shadow casters: vegetation), registered by those modules.
const SHM = { on: false, M: new Float32Array(16), texel: 1 / SIZE, ext: 0, tex: null, fbo: null, pre: [], cast: [] };
function ensure() {
  if (SHM.tex) return;
  SHM.tex = gl.createTexture(); gl.activeTexture(gl.TEXTURE0 + UNIT); gl.bindTexture(gl.TEXTURE_2D, SHM.tex);
  gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, SIZE, SIZE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL);
  SHM.fbo = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, SHM.fbo);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, SHM.tex, 0);
  gl.drawBuffers([gl.NONE]); gl.readBuffer(gl.NONE);
  if (gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE) { console.warn('shadow map unavailable'); SHM.broken = true; }
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
}
// Light matrix for this frame: an orthographic box along the sun over the ground in view.
// Returns whether shadows are on (zoomed in far enough, and not turned off: the Quality plate or
// ?shadows=0, js/quality.js).
function updateShadow() {
  ensure();
  const viewW = cam.W / cam.zoom, viewD = cam.H / cam.zoom / Math.sin(TUNE.pitch);
  const R = cam.field ? Math.max(24, cam.distance * (TUNE.pitch > .84 ? 1.04 : 1.65)) : 0.5 * Math.hypot(viewW, viewD) + 6;
  SHM.on = TUNE.shadows !== false && !SHM.broken && R < TUNE.shadowMaxM;
  if (!SHM.on) { for (const f of SHM.pre) f(); return false; }
  const f = [-sunDir[0], -sunDir[1], -sunDir[2]];
  let r = [f[1], -f[0], 0]; const rl = Math.hypot(r[0], r[1]) || 1; r = [r[0] / rl, r[1] / rl, 0];
  const u = [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]];
  // centre on the ground in view, snapped to whole texels so the shadows do not crawl when panning
  // (the ground at the middle of the screen: on high or low ground it is not the camera target)
  const [cx, cy] = cam.field ? [cam.tx + camF[0]*R*.22, cam.ty + camF[1]*R*.22] : unproject(cam.W / 2, cam.H / 2), cz = groundZ(cx, cy), tex = 2 * R / SIZE;
  let a = cx * r[0] + cy * r[1] + cz * r[2], b = cx * u[0] + cy * u[1] + cz * u[2];
  a = Math.round(a / tex) * tex; b = Math.round(b / tex) * tex;
  const c = cx * f[0] + cy * f[1] + cz * f[2], D = 300;
  const kx = 1 / R, kz = 1 / D;
  // clip = [r·p - a, u·p - b, f·p - c] scaled; column-major
  SHM.M.set([r[0] * kx, u[0] * kx, f[0] * kz, 0, r[1] * kx, u[1] * kx, f[1] * kz, 0, r[2] * kx, u[2] * kx, f[2] * kz, 0, -a * kx, -b * kx, -c * kz, 1]);
  SHM.ext = R; SHM.texel = 1 / SIZE;
  for (const f of SHM.pre) f();
  return true;
}
// Render casters into the map: draw(prog) draws them with a depth-only program already set up
// (u_vp = the light matrix).
function renderShadow(drawCasters) {
  if (!SHM.on) return;
  gl.bindFramebuffer(gl.FRAMEBUFFER, SHM.fbo); gl.viewport(0, 0, SIZE, SIZE);
  gl.activeTexture(gl.TEXTURE0 + UNIT); gl.bindTexture(gl.TEXTURE_2D, null); // not sampled while written
  gl.clearDepth(1); gl.clear(gl.DEPTH_BUFFER_BIT);
  gl.enable(gl.DEPTH_TEST); gl.depthFunc(gl.LEQUAL); gl.depthMask(true); gl.disable(gl.BLEND);
  gl.enable(gl.POLYGON_OFFSET_FILL); gl.polygonOffset(1.6, 3.0);
  drawCasters(SHM.M);
  for (const f of SHM.cast) f(SHM.M);
  gl.disable(gl.POLYGON_OFFSET_FILL);
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  gl.activeTexture(gl.TEXTURE0 + UNIT); gl.bindTexture(gl.TEXTURE_2D, SHM.tex); gl.activeTexture(gl.TEXTURE0);
}
// Shadow uniforms of a receiving program (always bound, so the sampler is valid when off).
function bindShadow(p) {
  ensure();
  gl.activeTexture(gl.TEXTURE0 + UNIT); gl.bindTexture(gl.TEXTURE_2D, SHM.tex); gl.activeTexture(gl.TEXTURE0);
  if (p.u.u_shTex) gl.uniform1i(p.u.u_shTex, UNIT);
  if (p.u.u_shM) gl.uniformMatrix4fv(p.u.u_shM, false, SHM.M);
  if (p.u.u_shP) gl.uniform4f(p.u.u_shP, SHM.on ? 1 : 0, 1.2 / SIZE, Math.max(0.02, SHM.ext / SIZE * 1.5), 0);
}

export { SHM, bindShadow, renderShadow, updateShadow };
