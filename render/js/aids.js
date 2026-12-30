// Viewer aids for seeing into woods, villages and smoke. They are aids, not realism, and look it:
//
//   V  cycles the canopy: cut-away circles (default; translucent when most men start under tall
//      trees, vegetation.js autoCanopy) -> trunks and branches only -> translucent -> full.
//      The cut-away opens the canopy (and the roofs) in a circle round the cursor and round the
//      selected man or vehicle; trunks stay. Close up (CLOSE_ZOOM px a metre and nearer) with no
//      cursor over the view (a still, a screenshot, a touch screen), the circle is round the middle of
//      the view instead, so that a close camera is not filled with leaves; the view says so (#aidnote),
//      lest the opening be taken for a clearing. Translucent mode opens in the same circles.
//   X  toggles X-ray (default on): men and vehicles hidden behind trees, walls, roofs or the ground
//      show as silhouettes in their side's colour, men inside smoke too, and smoke thins out in the
//      circles round the cursor and the selection.
//
// URL: ?canopy=cut|trunks|ghost|full, ?xray=0|1, ?cursor=X,Y (CSS px; a fixed cursor for scripted
// screenshots).
import { M, SCENE, Selection, tNow } from './state.js';
import { beliefView } from './beliefs.js';
import { SIDES, TUNE } from './config.js';
import { clamp } from './math.js';
import { PS, cloudAt, personAt, sampleAt } from './query.js';
import { VP, cam, camF, camR, camU, project } from './camera.js';
import { Batch, PR, gl, glc } from './gl.js';
import { SH } from './shaders.js';
import { VEG, vegCount } from './vegetation.js';
import { FIG } from './figures.js';
import { drawVehicleMesh, vehiclePos } from './vehicles.js';
import { groundZ } from './scene.js';

const Q = new URLSearchParams(location.search);
const MODES = ['full', 'cut', 'trunks', 'ghost'];
const MODE_TEXT = ['Canopy: full (V: cut-away)', 'Canopy: cut away round the cursor and the selection (V: trunks only)', 'Canopy: trunks and branches only (V: translucent)', 'Canopy: translucent (V: full)'];
const AIDS = { xray: Q.get('xray') !== '0', mx: -1, my: -1, over: false, fixed: null, smoke: [], centre: false };
const CLOSE_ZOOM = 6;
if (Q.has('canopy')) VEG.mode = Math.max(0, MODES.indexOf(Q.get('canopy')));
if (Q.has('cursor')) { const [x, y] = Q.get('cursor').split(',').map(Number); AIDS.fixed = [x, y]; }

addEventListener('mousemove', e => { AIDS.mx = e.clientX; AIDS.my = e.clientY; AIDS.over = e.target === glc; });
glc.addEventListener('mouseleave', () => { AIDS.over = false; });
// Each camera keeps its own visibility preferences. A field shot starts
// with solid cover. The map retains its automatic cutaway and silhouettes.
let mapAids, fieldAids;
export function cameraAids(field) {
  if (field && !mapAids) {
    mapAids = [VEG.mode, AIDS.xray];
    [VEG.mode, AIDS.xray] = fieldAids ?? [Q.has('canopy') ? VEG.mode : 0, Q.get('xray') === '1'];
  } else if (!field && mapAids) {
    fieldAids = [VEG.mode, AIDS.xray];
    [VEG.mode, AIDS.xray] = mapAids;
    mapAids = null;
  }
}
function say(text) { const el = document.getElementById('status'); if (!el) return; el.textContent = text; el.style.display = 'block'; clearTimeout(el._t); el._t = setTimeout(() => { el.style.display = 'none'; }, 2500); }
addEventListener('keydown', e => {
  if (e.ctrlKey || e.metaKey || e.altKey || e.target.closest?.('input, select, textarea, [contenteditable]') || !M) return;
  const k = e.key.toLowerCase();
  if (k === 'v') { VEG.auto = false; VEG.mode = (VEG.mode + 1) % 4; say(MODE_TEXT[VEG.mode]); }
  else if (k === 'x') { AIDS.xray = !AIDS.xray; say(AIDS.xray ? 'X-ray on: hidden men and vehicles outlined in their side\'s colour; smoke thinned round the cursor and the selection' : 'X-ray off'); }
});

// Once a frame, before anything is drawn (shadow.js pre hook): the cut-away circles (device px,
// GL y up) and the smoke clouds near the view; the smoke-thinning circles for the sprite program.
const ST = { ...PS };
function aidsPreFrame() {
  if (!M) return;
  const dpr = glc.width / Math.max(1, cam.W), Hd = glc.height, C = VEG.cuts;
  const r = clamp(18 * cam.zoom, 90, 360);
  C.fill(0);
  const put = (k, x, y, z) => { const [sx, sy] = project(x, y, z); C.set([sx * dpr, Hd - sy * dpr, r * dpr, 1], k * 4); };
  const belief = beliefView();
  if (belief) {
    if (belief.pos) put(0,belief.pos[0],belief.pos[1],groundZ(...belief.pos)+1);
  } else if (Selection.id >= 0 && Selection.id < M.np) { const [s0, s1, fr] = sampleAt(M, tNow), st = personAt(M, Selection.id, s0, s1, fr, ST); put(0, st.x, st.y, groundZ(st.x, st.y) + 1); }
  else if (Selection.veh >= 0) { const p = vehiclePos(Selection.veh, tNow); if (p) put(0, p[0], p[1], groundZ(p[0], p[1]) + 1.5); }
  const cur = AIDS.fixed || (AIDS.over ? [AIDS.mx, AIDS.my] : null);
  const centre = !cur && cam.zoom >= CLOSE_ZOOM && (VEG.mode === 1 || VEG.mode === 3) && vegCount() > 0;
  if (cur) C.set([cur[0] * dpr, Hd - cur[1] * dpr, r * dpr, 1], 4);
  else if (centre) C.set([cam.W / 2 * dpr, Hd - cam.H / 2 * dpr, Math.min(cam.W, cam.H) * 0.4 * dpr, 1], 4);
  if (!!centre !== AIDS.centre) { AIDS.centre = !!centre; const n = document.getElementById('aidnote'); if (n) n.hidden = !centre; }
  // smoke thinning (sprite program, effects only) when X-ray is on
  const p = PR.sprite; gl.useProgram(p.p);
  { const L = p.u.u_cut || p.u['u_cut[0]']; if (L) gl.uniform4fv(L, AIDS.xray ? C : new Float32Array(8)); }
  // the roofs open with the canopy (wall program)
  const w = PR.wall; gl.useProgram(w.p);
  { const L = w.u.u_cut || w.u['u_cut[0]']; if (L) gl.uniform4fv(L, VEG.mode === 1 ? C : VEG.mode === 0 ? new Float32Array(8) : C.map((v, i) => i % 4 === 3 ? 0 : v)); }
  if (w.u.u_roofMode) gl.uniform1i(w.u.u_roofMode, VEG.mode);
  // live smoke clouds nearest the view, for the silhouettes of men inside them
  AIDS.smoke.length = 0;
  if (TUNE.smoke === 2 && AIDS.xray && M.clouds && !document.body.classList.contains('belief')) {
    for (const c of M.clouds) { const s = cloudAt(c, tNow); if (s) AIDS.smoke.push([s.x, s.y, Math.max(1, s.sig), s.dep * s.fade, (s.x - cam.tx) ** 2 + (s.y - cam.ty) ** 2]); }
    AIDS.smoke.sort((a, b) => a[4] - b[4]); AIDS.smoke.length = Math.min(16, AIDS.smoke.length);
  }
}
function smokeAt(x, y) { let s = 0; for (const c of AIDS.smoke) { const d2 = (x - c[0]) ** 2 + (y - c[1]) ** 2; s += c[3] * Math.exp(-d2 / (2 * c[2] * c[2])); } return s; }

let P = null;
function compile(vs, fs) {
  const mk = (t, s) => { const sh = gl.createShader(t); gl.shaderSource(sh, s); gl.compileShader(sh); if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(sh)); return sh; };
  const p = gl.createProgram(); gl.attachShader(p, mk(gl.VERTEX_SHADER, vs)); gl.attachShader(p, mk(gl.FRAGMENT_SHADER, fs)); gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p));
  const u = {}; const n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS);
  for (let i = 0; i < n; i++) { const a = gl.getActiveUniform(p, i); u[a.name.replace(/\[0\]$/, '')] = gl.getUniformLocation(p, a.name); }
  return { p, u };
}
const ghosts = { occ: null, smoke: null };
const SMOKE_U = new Float32Array(64);

// The figures of every slot, each in its side's colour (figures.js keeps the per-slot instance
// ranges of this frame in FIG.counts).
function drawFigs(p, colour) {
  if (!FIG.n) return;
  gl.activeTexture(gl.TEXTURE3); gl.bindTexture(gl.TEXTURE_2D, FIG.tex); gl.uniform1i(p.u.u_J, 3); gl.activeTexture(gl.TEXTURE0);
  for (const [s, base, cnt] of FIG.counts) {
    if (!cnt) continue;
    if (colour) { const c = SIDES[FIG.slots[s].side % SIDES.length].marker; gl.uniform4f(p.u.u_sil, c[0] / 255, c[1] / 255, c[2] / 255, colour); }
    gl.uniform1i(p.u.u_base, base); gl.bindVertexArray(FIG.meshes[s].vao); gl.drawArraysInstanced(gl.TRIANGLES, 0, FIG.meshes[s].count, cnt);
  }
}
// After everything else (frame.js: the last draw, SCENE.dyn.lines), with premultiplied blending on.
function drawXray() {
  if (!AIDS.xray || !M || !SCENE || document.body.classList.contains('belief') || document.body.classList.contains('noui')) return;
  if (!P) P = { fig: compile(SH.figVS, SH.silFS), veh: compile(SH.meshVS, SH.silFS), ghost: compile(SH.ghostVS, SH.ghostFS) };
  const cp = Math.cos(TUNE.pitch), sp = Math.sin(TUNE.pitch), view = [-camF[0] * cp, -camF[1] * cp, sp];
  const hasVeh = M.platforms && M.platforms.length > 0;
  gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.depthMask(false);
  const setup = q => { gl.useProgram(q.p); gl.uniformMatrix4fv(q.u.u_vp, false, VP); if (q.u.u_view) gl.uniform3fv(q.u.u_view, view); };
  // 1. mark in the stencil (bit 2) where the men and vehicles are seen, so that only the parts hidden
  //    by something else (not by their own front) get a silhouette
  gl.enable(gl.STENCIL_TEST); gl.stencilMask(0x02); gl.stencilFunc(gl.ALWAYS, 0x02, 0x02); gl.stencilOp(gl.KEEP, gl.KEEP, gl.REPLACE);
  gl.colorMask(false, false, false, false); gl.depthFunc(gl.LEQUAL); gl.enable(gl.POLYGON_OFFSET_FILL); gl.polygonOffset(-1, -4);
  setup(P.fig); gl.uniform1i(P.fig.u.u_pass, 0); drawFigs(P.fig, 0);
  if (hasVeh) { setup(P.veh); gl.uniform1i(P.veh.u.u_pass, 0); drawVehicleMesh(P.veh, true); }
  // 2. silhouettes where hidden
  gl.colorMask(true, true, true, true); gl.disable(gl.POLYGON_OFFSET_FILL);
  gl.depthFunc(gl.GREATER); gl.stencilFunc(gl.NOTEQUAL, 0x02, 0x02); gl.stencilOp(gl.KEEP, gl.KEEP, gl.KEEP);
  setup(P.fig); drawFigs(P.fig, 0.62);
  if (hasVeh) { setup(P.veh); gl.uniform4f(P.veh.u.u_sil, 0.95, 0.9, 0.7, 0.5); drawVehicleMesh(P.veh, true); }
  gl.disable(gl.STENCIL_TEST); gl.stencilMask(0xff);
  // 3. men inside smoke: their seen parts, by the smoke's density where they stand
  const ns = AIDS.smoke.length;
  if (ns && FIG.n) {
    SMOKE_U.fill(0); AIDS.smoke.forEach((c, i) => SMOKE_U.set([c[0], c[1], c[2], c[3]], i * 4));
    gl.enable(gl.POLYGON_OFFSET_FILL); gl.polygonOffset(-1, -4); gl.depthFunc(gl.LEQUAL);
    setup(P.fig); gl.uniform1i(P.fig.u.u_pass, 1); gl.uniform4fv(P.fig.u.u_smoke, SMOKE_U); gl.uniform1i(P.fig.u.u_nSmoke, ns);
    drawFigs(P.fig, 0.7);
    gl.uniform1i(P.fig.u.u_pass, 0); gl.disable(gl.POLYGON_OFFSET_FILL);
  }
  // 4. men drawn as sprites or dots: a man-shaped marker where hidden, and inside smoke
  if (!ghosts.occ) { ghosts.occ = new Batch(256); ghosts.smoke = new Batch(64); }
  const G = ghosts.occ, GS = ghosts.smoke; G.clear(); GS.clear();
  const [s0, s1, fr] = sampleAt(M, tNow), st = ST, minH = 13 / cam.zoom, k = TUNE.trueScale ? 1 : clamp(TUNE.minFigurePx / (1.8 * cp * cam.zoom), 1, TUNE.maxFigureScale);
  for (let i = 0; i < M.np; i++) {
    if (FIG.drawn && FIG.drawn[i] === FIG.frame) continue; // a 3D figure: done above
    const sx = M.screen[i*3], sy = M.screen[i*3+1], pad = Math.max(32, 3*k*cam.zoom);
    if (!Number.isFinite(sx) || sx < -pad || sx > cam.W+pad || sy < -pad || sy > cam.H+pad) continue;
    personAt(M, i, s0, s1, fr, st);
    if (st.status === 3 || st.ooa) continue;
    const flat = st.status === 2 || st.posture === 2, hh = Math.max((flat ? 0.5 : st.posture === 1 ? 1.15 : 1.8) * k, minH);
    const w = flat ? Math.max(1.8 * k, minH * 1.3) : hh * 0.62, h = flat ? w * 0.42 : hh;
    const c = SIDES[M.persons[i].side % SIDES.length].marker, a = st.status === 2 ? 0.45 : 0.8, z = groundZ(st.x, st.y);
    G.push(st.x, st.y, z, 0, w, h, flat ? 1 : 0, 0, 0, 0, 0, 0, c[0] / 255, c[1] / 255, c[2] / 255, a);
    if (ns) { const d = smokeAt(st.x, st.y); if (d > 0.8) GS.push(st.x, st.y, z, 0, w, h, flat ? 1 : 0, 0, 0, 0, 0, 0, c[0] / 255, c[1] / 255, c[2] / 255, a * clamp((d - 0.8) / 1.7, 0, 1)); }
  }
  const g = P.ghost; gl.useProgram(g.p); gl.uniformMatrix4fv(g.u.u_vp, false, VP); gl.uniform3fv(g.u.u_R, camR); gl.uniform3fv(g.u.u_U, camU); gl.uniform3fv(g.u.u_toCam, view);
  if (G.n) { G.upload(); gl.depthFunc(gl.GREATER); G.draw(); }
  if (GS.n) { GS.upload(); gl.depthFunc(gl.LEQUAL); GS.draw(); }
  gl.depthFunc(gl.LEQUAL); gl.bindVertexArray(null); gl.useProgram(PR.line.p);
}

export { AIDS, aidsPreFrame, drawXray };
