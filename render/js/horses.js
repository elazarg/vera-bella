// Horses and riders, formed squares (replay `horses`, `hstat`, `uform`; docs/22-cavalry.md §7,
// render/SCHEMA.md "Horses").
//
// A mounted horse goes where its rider's track goes, at his facing; the rider is drawn seated on
// it (frame.js: the figure raised by the seat and posed astride, js/figures.js 'ride'). Gaits by
// `hstat`: halt, walk (four beats), trot (diagonal pairs), canter (three beats), gallop (four,
// extended), the legs stepping with the distance run (stride by gait) and the body bobbing or
// rocking with them. A horse that is not mounted stands at its record's place and heading; a horse
// down (state 4) lies on its side with its legs moving, a dead one (5) lies still. Coats are drawn
// per horse (bay, dark bay, chestnut, brown, black, grey; seeded), with a saddle and a saddle cloth
// in the side's colour when ridden. A lancer's lance is upright on the march and couched at the
// gallop or in a charge (`uform` of his unit), with its pennon; a sabre sloped on the shoulder, or
// pointed forward at the gallop. Far away a horse is a short stroke of its coat colour.
// Formed squares: a unit whose leader reports `square_forming` or `square` has its outline drawn
// on the ground round its men (solid when formed, dashed while forming), in the side's colour.
import { M, Selection } from './state.js';
import { SIDES, TUNE } from './config.js';
import { clamp, h2, lerp } from './math.js';
import { PS, personAt, sampleAt } from './query.js';
import { cam, project } from './camera.js';
import { gl } from './gl.js';
import { groundZ } from './scene.js';
import { MeshBuilder, meshVAO } from './mesh.js';

const GAIT = ['halt', 'walk', 'trot', 'canter', 'gallop'];
const STATE = ['fresh', 'tired', 'blown', 'lame', 'down', 'dead'];
// stride (m a full cycle), duty (fraction of the cycle a hoof is on the ground), swing (rad), leg
// phase offsets [LF, RF, LH, RH]; grade D, after the usual descriptions of the gaits (walk four
// even beats; trot diagonal pairs; canter on the right lead: LH, then RH with LF, then RF; gallop
// the canter's beats split, with a moment of suspension)
const GAITS = [
  { stride: 1.7, duty: 1, swing: 0, off: [0, 0, 0, 0] },
  { stride: 1.7, duty: 0.65, swing: 0.3, off: [0.25, 0.75, 0, 0.5] },
  { stride: 2.7, duty: 0.45, swing: 0.42, off: [0, 0.5, 0.5, 0] },
  { stride: 3.4, duty: 0.4, swing: 0.55, off: [0.3, 0.55, 0, 0.3] },
  { stride: 6.0, duty: 0.33, swing: 0.75, off: [0.45, 0.58, 0, 0.12] },
];
const COATS = [[0.34, 0.19, 0.1], [0.22, 0.13, 0.08], [0.48, 0.25, 0.12], [0.3, 0.2, 0.13], [0.08, 0.07, 0.07], [0.62, 0.6, 0.57]];
const DARKPTS = [0.06, 0.05, 0.045], HOOF = [0.12, 0.11, 0.1], LEATHER = [0.26, 0.16, 0.09];

// ---------------------------------------------------------------------------------------------
// Decode (decode.js): horses, their records by rider, units' formation states.
function decodeHorses(d, M) {
  M.hs = null;
  if (!Array.isArray(d.horses) || !d.horses.length) { M.uform = decodeUform(d); return; }
  const H = d.horses.map(([rider, type, blade, lance, withers, length, width], h) => ({ h, rider, type: String(type || ''), blade: String(blade || ''), lance: !!lance, W: withers || 1.55, L: length || 2.4, Wd: width || 0.65, rows: [], coat: COATS[Math.floor(h2(h, 17) * COATS.length)] }));
  const byRider = new Map(); H.forEach(o => byRider.set(o.rider, o));
  for (const r of d.hstat || []) { const [t, rider, gait, state, mounted, x, y, heading] = r; const o = byRider.get(rider); if (o) o.rows.push({ t, gait, state, mounted: !!mounted, x, y, heading }); }
  for (const o of H) { o.rows.sort((a, b) => a.t - b.t); if (!o.rows.length) o.rows.push({ t: 0, gait: 0, state: 0, mounted: true, x: NaN, y: NaN, heading: 0 }); }
  M.hs = { list: H, byRider };
  M.uform = decodeUform(d);
}
function decodeUform(d) {
  const U = new Map();
  for (const [t, unit, state] of d.uform || []) { if (!U.has(unit)) U.set(unit, []); U.get(unit).push({ t, state: String(state || '') }); }
  return U;
}
const recAt = (o, t) => { const L = o.rows; let lo = 0, hi = L.length; while (lo < hi) { const m = (lo + hi) >> 1; if (L[m].t <= t) lo = m + 1; else hi = m; } return L[Math.max(0, lo - 1)]; };
function uformAt(unit, t) { const L = M.uform && M.uform.get(unit); if (!L) return ''; let s = ''; for (const r of L) { if (r.t > t) break; s = r.state; } return s; }

// The seat of person i at t: the height his figure is raised by (0 on foot), and his horse's gait.
const SEAT = { raise: 0, gait: 0, bob: 0, horse: null };
function rideAt(i, t, st) {
  SEAT.raise = 0; SEAT.horse = null;
  if (!M.hs) return SEAT;
  const o = M.hs.byRider.get(i); if (!o) return SEAT;
  const r = recAt(o, t); if (!r.mounted || r.state >= 4 || (st && st.status >= 2)) return SEAT;
  const g = GAITS[r.gait] || GAITS[0], ph = st ? st.dist / g.stride : 0;
  const bob = r.gait === 2 ? 0.05 * Math.abs(Math.sin(2 * Math.PI * ph)) : r.gait >= 3 ? 0.06 * Math.sin(2 * Math.PI * ph) : r.gait === 1 ? 0.015 * Math.sin(4 * Math.PI * ph) : 0;
  SEAT.raise = o.W - 1.09 + bob; SEAT.gait = r.gait; SEAT.bob = bob; SEAT.horse = o; // docs/22 §2: +0.46 m on a 1.55 m horse
  return SEAT;
}

// ---------------------------------------------------------------------------------------------
// One horse into mb at frame F (3x4, world): x forward, y left, z up, origin under the saddle.
// ph: gait phase (cycles), lying: 0 standing, else the side it lies on (1 left, -1 right).
function horseMesh(mb, F, o, gait, ph, lying, ridden, cloth, dead) {
  const s = o.W / 1.55, sl = o.L / 2.4, sw = o.Wd / 0.65, coat = o.coat, pts = coat[0] > 0.45 && coat[1] > 0.45 ? coat.map(q => q * 0.8) : DARKPTS;
  const G = GAITS[gait] || GAITS[0];
  let pitch = 0, bob = 0;
  if (!lying) { if (gait === 2) bob = 0.05 * Math.abs(Math.sin(2 * Math.PI * ph)); else if (gait >= 3) { pitch = 0.06 * Math.sin(2 * Math.PI * ph); bob = 0.06 * Math.sin(2 * Math.PI * ph); } }
  const c = Math.cos(pitch), sn = Math.sin(pitch);
  // body frame: scaled, pitched about the girth, bobbed
  const B = [c * sl, 0, sn * s, 0, 0, sw, 0, 0, -sn * sl, 0, c * s, bob];
  const mul = (A, Bm) => { const R = new Array(12); for (let r = 0; r < 3; r++) for (let k = 0; k < 4; k++) R[r * 4 + k] = A[r * 4] * Bm[k] + A[r * 4 + 1] * Bm[4 + k] + A[r * 4 + 2] * Bm[8 + k] + (k === 3 ? A[r * 4 + 3] : 0); return R; };
  mb.set(mul(F, B));
  mb.mat(7);
  mb.ellipsoid([0, 0, 1.12], 0.74, 0.31, 0.33, 12, 6, coat);           // barrel
  mb.ellipsoid([0.52, 0, 1.15], 0.36, 0.28, 0.36, 10, 6, coat);        // chest and shoulders
  mb.ellipsoid([-0.6, 0, 1.2], 0.4, 0.3, 0.34, 10, 6, coat);           // quarters
  const nk = gait >= 4 ? [1.08, 1.58] : gait === 3 ? [1.02, 1.66] : [0.95, 1.75];
  mb.tube([0.62, 0, 1.28], [nk[0], 0, nk[1]], 0.21, 0.12, 8, coat);    // neck
  const hd = [nk[0] + (gait >= 4 ? 0.42 : 0.3), 0, nk[1] - (gait >= 4 ? 0.2 : 0.34)];
  mb.tube([nk[0] - 0.02, 0, nk[1] + 0.02], hd, 0.11, 0.065, 8, coat);  // head
  for (const sd of [1, -1]) mb.tube([nk[0], sd * 0.05, nk[1] + 0.06], [nk[0] - 0.03, sd * 0.07, nk[1] + 0.2], 0.03, 0.005, 4, coat); // ears
  mb.mat(9); mb.box(0.62, nk[0], -0.03, 0.03, 1.4, nk[1] + 0.06, pts, 0.01); // mane
  const sw2 = gait >= 3 ? 0.25 : 0.05;
  mb.tube([-0.95, 0, 1.3], [-1.12 - sw2, 0, gait >= 3 ? 0.95 : 0.65], 0.06, 0.1, 6, pts); // tail
  if (ridden) { // saddle and the saddle cloth (the side's colour)
    mb.mat(9); mb.box(-0.25, 0.22, -0.2, 0.2, 1.4, 1.5, LEATHER, 0.03);
    for (const sd of [1, -1]) { mb.quad([-0.4, sd * 0.33, 0.98], [0.3, sd * 0.33, 0.98], [0.3, sd * 0.3, 1.42], [-0.4, sd * 0.3, 1.42], cloth); mb.quad([0.3, sd * 0.33, 0.98], [-0.4, sd * 0.33, 0.98], [-0.4, sd * 0.3, 1.42], [0.3, sd * 0.3, 1.42], cloth); }
  }
  // legs: top joint, knee (front) / hock (hind), fetlock, hoof
  const legs = [[0.5, 0.15, 1.02, 1, G.off[0]], [0.5, -0.15, 1.02, 1, G.off[1]], [-0.62, 0.16, 1.06, 0, G.off[2]], [-0.62, -0.16, 1.06, 0, G.off[3]]];
  for (const [lx, ly, lz, front, off] of legs) {
    let a = 0, bend = 0, lift = 0;
    if (lying) { a = (front ? 0.35 : -0.3) + (dead ? 0 : 0.25 * Math.sin(ph * 2 * Math.PI + off * 6)); bend = dead ? 0.15 : 0.3; }
    else if (G.swing) {
      const p = ((ph + off) % 1 + 1) % 1;
      if (p < G.duty) a = lerp(G.swing, -G.swing, p / G.duty); // on the ground, the body passing over
      else { const u = (p - G.duty) / (1 - G.duty); a = lerp(-G.swing, G.swing, u); bend = Math.sin(Math.PI * u) * (0.9 + G.swing); lift = Math.sin(Math.PI * u) * 0.12; }
    }
    const top = [lx, ly, lz - bob / s], kz = front ? 0.5 : 0.52, u1 = lz - kz;
    const knee = [lx + Math.sin(a) * u1, ly, lz - Math.cos(a) * u1 + lift];
    const kb = front ? a - bend : a + bend * 0.6, u2 = kz - 0.16; // a foreleg folds back at the knee, a hind leg forward at the hock
    const fet = [knee[0] + Math.sin(kb) * u2, ly, knee[2] - Math.cos(kb) * u2];
    const fb = front ? kb - bend * 0.5 : kb - bend * 0.3;
    const hoof = [fet[0] + Math.sin(fb) * 0.15, ly, Math.max(lying ? -1 : 0.0, fet[2] - Math.cos(fb) * 0.15)];
    mb.mat(7);
    mb.tube(top, knee, front ? 0.1 : 0.13, 0.055, 6, coat);
    mb.tube(knee, fet, 0.045, 0.04, 6, pts);
    mb.tube(fet, hoof, 0.04, 0.055, 6, pts);
    mb.mat(9); mb.tube(hoof, [hoof[0] + 0.02, ly, hoof[2] - 0.04], 0.06, 0.06, 6, HOOF);
  }
}

// ---------------------------------------------------------------------------------------------
// Per frame (frame.js, with the vehicles): meshes of the horses in view close up, strokes far,
// lances and sabres, square outlines.
const HB = new MeshBuilder(65536); let hVAO = null, HN = 0;
const ST = { ...PS };
function buildHorses(C) {
  HB.reset(); HN = 0;
  drawSquares(C);
  if (!M.hs) return;
  const { lines, t } = C, [s0, s1, fr] = sampleAt(M, t), pxm = cam.zoom * Math.min(2, window.devicePixelRatio || 1);
  const seg = (p, q, w, col, a = 1) => lines.push(p[0], p[1], p[2], w, q[0], q[1], q[2], 1, col[0], col[1], col[2], a, 0, 0, 0, 0);
  const near = 2.4 * cam.zoom >= 9; // a horse 9 px long or more is a mesh
  const cxs = cam.W / 2, cys = cam.H / 2, cand = [];
  for (const o of M.hs.list) {
    const r = recAt(o, t);
    let x, y, hd, gait = r.gait, ph = 0, lying = 0, ridden = false, sideCol = [0.4, 0.4, 0.4];
    const P = M.persons[o.rider];
    if (P) sideCol = SIDES[P.side % SIDES.length].marker.map(q => lerp(q / 255, 0.16, 0.55)); // the saddle cloth: the side's colour, dulled
    if (r.mounted && r.state < 4) {
      personAt(M, o.rider, s0, s1, fr, ST); if (!Number.isFinite(ST.x)) continue;
      x = ST.x; y = ST.y; hd = ST.f; ph = ST.dist / (GAITS[gait] || GAITS[0]).stride; ridden = ST.status < 2;
    } else {
      x = Number.isFinite(r.x) ? r.x : NaN; y = r.y; hd = r.heading || 0;
      if (!Number.isFinite(x)) { personAt(M, o.rider, s0, s1, fr, ST); x = ST.x; y = ST.y; hd = ST.f; }
      gait = 0; lying = r.state >= 4 ? (h2(o.h, 3) < 0.5 ? 1 : -1) : 0; ph = t * 0.4;
    }
    const z = groundZ(x, y), [sx, sy] = project(x, y, z + 1);
    if (sx < -60 || sy < -60 || sx > cam.W + 60 || sy > cam.H + 80) continue;
    const c = Math.cos(hd), s = Math.sin(hd);
    if (!near) { // far: a stroke of the coat colour along the heading, a tick for the neck
      const w = Math.max(1.2, 0.5 * pxm * 0.5);
      if (lying) seg([x - c * 1, y - s * 1, z + 0.3], [x + c * 1, y + s * 1, z + 0.3], w, o.coat);
      else { seg([x - c * 1.1, y - s * 1.1, z + 1.15], [x + c * 0.8, y + s * 0.8, z + 1.15], w, o.coat); seg([x + c * 0.7, y + s * 0.7, z + 1.2], [x + c * 1.15, y + s * 1.15, z + 1.7], w * 0.6, o.coat); }
      continue;
    }
    cand.push({ o, x, y, z, c, s, gait, ph, lying, ridden, sideCol, dead: r.state === 5, key: (sx - cxs) ** 2 + (sy - cys) ** 2, r });
  }
  cand.sort((a, b) => a.key - b.key);
  const max = TUNE.horse3dMax || 250;
  cand.forEach((q, n) => {
    const { o, x, y, z, c, s } = q;
    if (n >= max) { seg([x - c * 1.1, y - s * 1.1, z + 1.15], [x + c * 0.8, y + s * 0.8, z + 1.15], Math.max(1.2, 0.5 * pxm * 0.5), o.coat); return; }
    let F;
    if (q.lying) { // on its side: rolled about its long axis, the barrel on the ground
      const a = q.lying * (Math.PI / 2 - 0.12), ca = Math.cos(a), sa = Math.sin(a);
      F = [c, -s * ca, s * sa, x, s, c * ca, -c * sa, y, 0, sa, ca, z + 0.3 * o.Wd / 0.65 - 1.12 * ca * o.W / 1.55]; // the barrel's centre a body's half width up
    } else F = [c, -s, 0, x, s, c, 0, y, 0, 0, 1, z];
    horseMesh(HB, F, o, q.gait, q.ph, q.lying, q.ridden, q.sideCol, q.dead);
    HN++;
    // arms: lance or sabre in the rider's right hand
    if (q.ridden && (o.lance || o.blade)) {
      const P = M.persons[o.rider], charge = q.gait >= 4 || /charge/.test(uformAt(P.unit, C.t));
      const raise = o.W - 1.09, L = (lx, ly, lz) => [x + c * lx - s * ly, y + s * lx + c * ly, z + raise + lz];
      const w = Math.max(1, 0.035 * pxm * 0.5);
      if (o.lance) {
        const a = charge ? [L(-1.3, -0.28, 1.35), L(2.1, -0.22, 1.05)] : [L(0.2, -0.3, 0.55), L(0.05, -0.36, 3.4)];
        seg(a[0], a[1], w, [0.42, 0.32, 0.2]);
        const d = [a[1][0] - a[0][0], a[1][1] - a[0][1], a[1][2] - a[0][2]], l = Math.hypot(...d), u = d.map(v => v / l);
        const pn = [a[1][0] - u[0] * 0.3, a[1][1] - u[1] * 0.3, a[1][2] - u[2] * 0.3];
        seg(pn, [pn[0] - u[0] * 0.25 + (charge ? 0 : -c * 0.2), pn[1] - u[1] * 0.25 + (charge ? 0 : -s * 0.2), pn[2] - u[2] * 0.25 + (charge ? 0.12 : 0)], Math.max(1.2, 0.12 * pxm * 0.5), [0.78, 0.16, 0.12]);
        seg(a[1], [a[1][0] + u[0] * 0.18, a[1][1] + u[1] * 0.18, a[1][2] + u[2] * 0.18], w, [0.75, 0.75, 0.72]);
      } else {
        const a = charge ? [L(0.35, -0.32, 1.12), L(1.25, -0.3, 1.2)] : [L(0.2, -0.3, 1.0), L(0.02, -0.32, 1.85)];
        seg(a[0], a[1], w, [0.78, 0.78, 0.76]);
      }
    }
  });
}
// Draw this frame's horse meshes with program p (PR.mesh or PR.meshDepth), u_vp set.
const ID4 = new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
function drawHorseMesh(p, depth = false, dust = [0.5, 0.45, 0.35]) {
  if (!HN || !HB.count) return;
  if (!hVAO) hVAO = meshVAO(HB.data(), true); else { gl.bindBuffer(gl.ARRAY_BUFFER, hVAO.buf); gl.bufferData(gl.ARRAY_BUFFER, HB.data(), gl.STREAM_DRAW); }
  hVAO.count = HB.count;
  gl.uniformMatrix4fv(p.u.u_model, false, ID4); gl.uniform1f(p.u.u_zoff, 2); gl.uniform1f(p.u.u_phase, 0);
  if (!depth) { gl.uniform4fv(p.u.u_veh, [0, 0, 0, 0]); gl.uniform4f(p.u.u_wear, 0.15, 0.1, 0, 1); gl.uniform3fv(p.u.u_dustCol, dust); gl.uniform3fv(p.u.u_mudCol, dust.map(q => q * 0.6)); gl.uniform3fv(p.u.u_paint, [0.5, 0.5, 0.5]); }
  gl.bindVertexArray(hVAO.vao); gl.drawArrays(gl.TRIANGLES, 0, hVAO.count); gl.bindVertexArray(null);
}

// Formed squares: the outline of the unit's men (the smallest box over 0-90° turns), padded.
function drawSquares(C) {
  if (!M.uform || !M.uform.size) return;
  const { lines, t } = C, [s0, s1, fr] = sampleAt(M, t);
  for (const [unit, L] of M.uform) {
    const state = uformAt(unit, t); if (state !== 'square' && state !== 'square_forming') continue;
    const U = M.units[unit]; if (!U) continue;
    const mem = []; collect(unit, mem);
    const P = []; for (const i of mem) { personAt(M, i, s0, s1, fr, ST); if (ST.status < 2 && Number.isFinite(ST.x)) P.push([ST.x, ST.y]); }
    if (P.length < 8) continue;
    let best = null;
    for (let a = 0; a < Math.PI / 2; a += Math.PI / 36) {
      const c = Math.cos(a), s = Math.sin(a); let u0 = Infinity, u1 = -Infinity, v0 = Infinity, v1 = -Infinity;
      for (const [x, y] of P) { const u = x * c + y * s, v = -x * s + y * c; u0 = Math.min(u0, u); u1 = Math.max(u1, u); v0 = Math.min(v0, v); v1 = Math.max(v1, v); }
      const ar = (u1 - u0) * (v1 - v0); if (!best || ar < best.ar) best = { ar, a, u0, u1, v0, v1 };
    }
    const { a, u0, u1, v0, v1 } = best, c = Math.cos(a), s = Math.sin(a), pad = 1.2;
    const W = (u, v) => { const x = u * c - v * s, y = u * s + v * c; return [x, y, groundZ(x, y) + 0.06]; };
    const K = [[u0 - pad, v0 - pad], [u1 + pad, v0 - pad], [u1 + pad, v1 + pad], [u0 - pad, v1 + pad]];
    const side = M.persons[mem[0]]?.side ?? U.side ?? 0, col = SIDES[side % SIDES.length].marker.map(q => q / 255), formed = state === 'square';
    const sel = Selection.id >= 0 && mem.includes(Selection.id);
    for (let k = 0; k < 4; k++) {
      const [ua, va] = K[k], [ub, vb] = K[(k + 1) % 4], n = formed ? 1 : Math.max(2, Math.round(Math.hypot(ub - ua, vb - va) / 3));
      for (let j = 0; j < n; j++) {
        const f0 = j / n, f1 = formed ? 1 : (j + 0.55) / n;
        lines.push(...W(lerp(ua, ub, f0), lerp(va, vb, f0)), formed ? 1.6 : 1.2, ...W(lerp(ua, ub, f1), lerp(va, vb, f1)), 1, col[0], col[1], col[2], sel ? 0.9 : 0.6, 0, 0, 0, 0);
      }
    }
  }
}
function collect(unit, out) { const U = M.units[unit]; if (!U) return; for (const i of U.members || []) out.push(i); M.units.forEach((V, k) => { if (V.parent === unit) collect(k, out); }); }

// Inspector rows for person i at t: his horse, if he has one.
function horseRows(i, t) {
  if (!M.hs) return [];
  const o = M.hs.byRider.get(i); if (!o) return [];
  const r = recAt(o, t), P = M.persons[i], f = uformAt(P.unit, t);
  const out = [['Horse', `${o.type || 'horse'}, ${r.mounted ? 'ridden' : 'not ridden'}, ${GAIT[r.gait] || r.gait}, ${STATE[r.state] || r.state}`]];
  out.push(['Arms', [o.lance ? 'lance' : '', o.blade.replace(/_/g, ' ')].filter(Boolean).join(', ') || '—'], ['Formation', f ? f.replace('_', ' ') : '—']);
  return out;
}

export { buildHorses, decodeHorses, drawHorseMesh, horseRows, rideAt, uformAt };
