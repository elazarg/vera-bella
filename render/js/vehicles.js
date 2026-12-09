// Vehicles (replay `platforms`, `ptrack`, `pshots`, `pstat`, `ptask`; render/SCHEMA.md, docs/14, docs/15).
//
// Each vehicle is a small lit mesh rebuilt every frame at true scale (or enlarged in readable
// mode): hull, tracks and running gear, turret (turned to its recorded bearing) with mantlet
// and gun, hatches (open with the man's head out when the record says so). Silhouettes are by
// type (Sherman 75/76, Pz IV, StuG III, Panther, Tiger; a plain box for anything else) inside
// the hull and turret boxes of the replay. Paint by nation (olive drab; dark yellow with green
// and brown), a dark hulk when knocked out, burnt when it burned. Decoration from the record:
// shadow, dust and track wear when moving, muzzle flash, blast and smoke on firing, tracer,
// sparks where rounds strike, fire and a smoke column when burning. Hit marks at their points,
// coloured by result (perforated red, stopped amber, bounced pale blue), when zoomed in; at
// overview zoom a map symbol with status badges (overlay canvas). The inspector text of a
// vehicle: its commander's task and target (`ptask`) and its last shot, crew by seat, parts,
// ammunition, the hit list; a selected vehicle shows a faint aim line to its target.
import { BIO, LOOK, M, SCENE, Selection } from './state.js';
import { SIDES, TUNE } from './config.js';
import { clamp, fmtT, h2, lerp, rgb } from './math.js';
import { PS, personAt, sampleAt } from './query.js';
import { cam, project } from './camera.js';
import { gl } from './gl.js';
import { groundZ } from './scene.js';

const D2R = Math.PI / 180;
const MOB = /Engine|Transmission|Track/, FIRE = /MainGun|TurretRing/;

// ---------------------------------------------------------------------------------------------
// Replay data: per-vehicle state records, shots, aboard intervals (built once per replay).
function prep() {
  if (M.vx && M.vx.src === M) return M.vx;
  const P = M.platforms || [], n = P.length, X = { src: M, pst: P.map(() => []), shots: P.map(() => []), task: P.map(() => []), dist: [], stateAt: [], spec: [], aboard: new Map(), crew0: [] };
  for (const r of M.pstatRaw || []) { const [t, k, speed, crew, hatch, comps, ammo] = r; if (k < n) X.pst[k].push({ t, speed, crew, hatch, comps, ammo }); }
  for (const s of M.pshotsRaw || []) { const [t, k, mount, by, round, fx, fy, ax, ay, tk, tid] = s; if (k < n) X.shots[k].push({ t, mount, by, round, fx, fy, ax, ay, tk: tk || '', tid: tid ?? -1 }); }
  // the commander's task and target (docs/15; absent in older files)
  for (const r of M.ptaskRaw || []) { const [t, k, why, tk, tid, tx, ty] = r; if (k < n) X.task[k].push({ t, why, tk, tid, tx, ty }); }
  P.forEach((v, k) => {
    // records missing (a replay written before pstat): crew from the static list, hatches shut
    if (!X.pst[k].length) X.pst[k].push({ t: 0, speed: 0, crew: v.crew.map(c => c[1]), hatch: v.crew.map(() => 0), comps: v.components.map(() => 'O').join(''), ammo: [] });
    X.pst[k][0].t = Math.min(0, X.pst[k][0].t);
    X.crew0[k] = v.crew.map((c, s) => { for (const r of X.pst[k]) if (r.crew[s] >= 0) return r.crew[s]; return c[1]; });
    // aboard intervals per person: [t0, t1, k, slot]
    const pst = X.pst[k];
    pst.forEach((r, j) => r.crew.forEach((pid, s) => {
      if (pid < 0) return;
      const t1 = j + 1 < pst.length ? pst[j + 1].t : 1e9, L = X.aboard.get(pid) || [];
      const last = L[L.length - 1];
      if (last && last[2] === k && last[3] === s && Math.abs(last[1] - r.t) < 1e-6) last[1] = t1; else L.push([r.t, t1, k, s]);
      X.aboard.set(pid, L);
    }));
    // cumulative distance along the track samples (track links, dust), first time in each state
    const d = new Float64Array(M.ptrack.length), o = 1 + k * 5, first = [Infinity, Infinity, Infinity, Infinity];
    for (let s = 0; s < M.ptrack.length; s++) {
      const a = M.ptrack[s];
      if (s) { const b = M.ptrack[s - 1]; d[s] = d[s - 1] + Math.hypot(a[o] - b[o], a[o + 1] - b[o + 1]); }
      for (let q = 1; q <= 3; q++) if (a[o + 4] >= q && first[q] === Infinity) first[q] = a[0];
    }
    X.dist[k] = d; X.stateAt[k] = first; X.spec[k] = specOf(v);
  });
  M.vx = X; return X;
}
// The commander's task and target at t (the last record at or before t), or null.
function taskAt(k, t) { const L = prep().task[k]; let lo = 0, hi = L.length; while (lo < hi) { const m = (lo + hi) >> 1; if (L[m].t <= t) lo = m + 1; else hi = m; } return lo ? L[lo - 1] : null; }
// Where a task's target is at t: a vehicle's or a person's place then, or the point.
function targetPos(r, t) {
  if (!r || !r.tk) return null;
  if (r.tk === 'v') { const p = poseAt(r.tid, t); return p ? [p[0], p[1]] : [r.tx, r.ty]; }
  if (r.tk === 'p') { const [s0, s1, fr] = sampleAt(M, t), ps = { ...PS }; personAt(M, r.tid, s0, s1, fr, ps); return Number.isFinite(ps.x) ? [ps.x, ps.y] : [r.tx, r.ty]; }
  return [r.tx, r.ty];
}
const TGT = (r) => !r || !r.tk ? 'none' : r.tk === 'v' ? (M.platforms[r.tid]?.name || `vehicle ${r.tid}`) : r.tk === 'p' ? (M.persons[r.tid]?.name || `person ${r.tid}`) : `area ${Math.round(r.tx)}, ${Math.round(r.ty)}`;
function recAt(k, t) { const L = prep().pst[k]; let lo = 0, hi = L.length; while (lo < hi) { const m = (lo + hi) >> 1; if (L[m].t <= t) lo = m + 1; else hi = m; } return L[Math.max(0, lo - 1)]; }
// The vehicle and seat person i sits in at time t, or null.
export function aboardAt(i, t) {
  if (!M.platforms || !M.platforms.length) return null;
  const L = prep().aboard.get(i); if (!L) return null;
  for (const a of L) if (t >= a[0] && t < a[1]) return a;
  return null;
}

// Pose of vehicle k at time t: [x, y, heading, turret bearing, state] (between the 1 s samples).
function poseAt(k, t) {
  const tr = M.ptrack; if (!tr || !tr.length) return null;
  let lo = 0, hi = tr.length; while (lo < hi) { const m = (lo + hi) >> 1; if (tr[m][0] <= t) lo = m + 1; else hi = m; }
  const i = Math.max(0, lo - 1);
  const a = tr[i], b = tr[Math.min(i + 1, tr.length - 1)];
  const o = 1 + k * 5, f = b[0] > a[0] ? clamp((t - a[0]) / (b[0] - a[0]), 0, 1) : 0;
  const ang = (u, v) => { let d = v - u; while (d > Math.PI) d -= 2 * Math.PI; while (d < -Math.PI) d += 2 * Math.PI; return u + d * f; };
  return [lerp(a[o], b[o], f), lerp(a[o + 1], b[o + 1], f), ang(a[o + 2], b[o + 2]), ang(a[o + 3], b[o + 3]), a[o + 4]];
}
function distAt(k, t) {
  const tr = M.ptrack, d = prep().dist[k]; if (!tr.length) return 0;
  let lo = 0, hi = tr.length; while (lo < hi) { const m = (lo + hi) >> 1; if (tr[m][0] <= t) lo = m + 1; else hi = m; }
  const i = Math.max(0, lo - 1), j = Math.min(i + 1, tr.length - 1), f = tr[j][0] > tr[i][0] ? clamp((t - tr[i][0]) / (tr[j][0] - tr[i][0]), 0, 1) : 0;
  return lerp(d[i], d[j], f);
}
function speedAt(k, t) { return Math.abs(distAt(k, t + 0.5) - distAt(k, t - 0.5)); }
// Status at t: knocked out / burning / destroyed (ptrack), mobility and firepower kills (parts).
function statusAt(k, t) {
  const v = M.platforms[k], p = poseAt(k, t), r = recAt(k, t), st = p ? p[4] : 0;
  let mob = false, fire = false;
  v.components.forEach((c, j) => { if (r.comps[j] === 'X') { if (MOB.test(c[1])) mob = true; if (FIRE.test(c[1])) fire = true; } });
  return { st, mob, fire, burning: st === 2, ko: st >= 1, destroyed: st === 3 };
}

// ---------------------------------------------------------------------------------------------
// Silhouettes by type. Hull rings: [z, xf, xr, hw, chamfer front, chamfer rear] (hull frame,
// z from the ground); turret rings: [z frac of height, xf, hf, xm, hw, xb, xr, hr] as fractions
// of half length / half width (turret frame, z from the hull roof).
const TUR = {
  sherman75: [[0, .83, .56, .5, 1, -.5, -1, .62], [.5, .86, .62, .44, 1, -.55, -1, .64], [1, .58, .42, .26, .76, -.42, -.78, .46]],
  sherman76: [[0, .9, .6, .45, 1, -.55, -1, .74], [.55, .9, .64, .4, 1, -.62, -1, .74], [1, .72, .5, .3, .86, -.55, -.9, .6]],
  pz4: [[0, 1, .72, .35, 1, -.8, -1, .94], [1, .9, .56, .28, .78, -.8, -.95, .76]],
  panther: [[0, .95, .46, .3, 1, -.7, -1, .8], [1, .7, .34, .15, .74, -.65, -.92, .56]],
  tiger: [[0, .97, .9, .6, 1, -.5, -1, .62], [1, .97, .9, .6, 1, -.5, -1, .62]],
  box: [[0, 1, 1, 1, 1, -1, -1, 1], [1, .9, .9, .9, .9, -.9, -.9, .9]],
};
function specOf(v) {
  const t = (v.type + ' ' + v.name).toLowerCase();
  const L = v.hull.length_m, W = v.hull.width_m, c = v.hull.clearance_m, T = c + v.hull.height_m, hw = W / 2;
  const S = { kind: 'box', paint: v.side === 1 ? 'dg' : 'od', tw: Math.min(0.45, W * 0.16), f: c + (T - c) * 0.45, wheels: { n: 5, r: 0.3, style: 'plain' }, skirts: false, tskirts: false, gun: { len: 2.8, r: 0.055, brake: 0 }, mantlet: 'box', hull: null, tur: TUR.box, cupola: 'round' };
  if (/m4|sherman/.test(t)) Object.assign(S, { kind: 'sherman', paint: 'od', tw: 0.42, f: 1.02, wheels: { n: 6, r: 0.26, style: 'vvss' }, tur: /76/.test(t) ? TUR.sherman76 : TUR.sherman75, gun: /76/.test(t) ? { len: 3.45, r: 0.055, brake: 0 } : { len: 2.55, r: 0.06, brake: 0 }, cupola: /76/.test(t) ? 'vision' : 'split' });
  else if (/stug|sturmgesch/.test(t)) Object.assign(S, { kind: 'stug', paint: 'dg', tw: 0.4, f: c + 0.55, wheels: { n: 6, r: 0.27, style: 'plain' }, skirts: true, tur: null, gun: { len: 3.0, r: 0.05, brake: 0.1 }, mantlet: 'saukopf' });
  else if (/panther/.test(t)) Object.assign(S, { kind: 'panther', paint: 'dg', tw: 0.66, f: c + 0.62, wheels: { n: 8, r: 0.42, style: 'interleaved' }, skirts: true, tur: TUR.panther, gun: { len: 4.6, r: 0.055, brake: 0.11 }, mantlet: 'round' });
  else if (/tiger/.test(t)) Object.assign(S, { kind: 'tiger', paint: 'dg', tw: 0.72, f: c + 0.62, wheels: { n: 8, r: 0.4, style: 'interleaved' }, tur: TUR.tiger, gun: { len: 4.1, r: 0.07, brake: 0.13 }, mantlet: 'flat' });
  else if (/pz.*iv|panzer ?iv|pzkpfw ?iv/.test(t)) Object.assign(S, { kind: 'pz4', paint: 'dg', tw: 0.4, f: c + 0.55, wheels: { n: 8, r: 0.235, style: 'pairs' }, skirts: true, tskirts: true, tur: TUR.pz4, gun: { len: 3.0, r: 0.05, brake: 0.1 }, mantlet: 'box' });
  if (!v.turret) S.tur = null;
  const f = S.f, hi = hw - S.tw, R = (z, xf, xr, w, cf = 0, cr = 0) => [z, xf, xr, w, cf, cr];
  const g = (d, h) => Math.tan(d * D2R) * h; // run of a plate laid back d degrees over a rise h
  switch (S.kind) {
    case 'sherman': S.lower = [R(c, L / 2 - 0.55, -L / 2 + 0.35, hi), R((c + f) / 2, L / 2 - 0.15, -L / 2 + 0.1, hi, 0.12), R(f, L / 2 - 0.02, -L / 2 + 0.02, hi)];
      S.upper = [R(f, L / 2 - 0.02, -L / 2 + 0.02, hw - 0.02, 0.1, 0.05), R(T, L / 2 - g(47, T - f), -L / 2 + 0.15, hw - 0.07, 0.06, 0.05)]; break;
    case 'pz4': { const hs = Math.min(hw - 0.12, hi + 0.18);
      S.lower = [R(c, L / 2 - 0.3, -L / 2 + 0.25, hi), R(f, L / 2, -L / 2 + 0.05, hi)];
      S.upper = [R(f, L / 2, -L / 2 + 0.05, hs), R(f + 0.17, L / 2 - 0.55, -L / 2 + 0.07, hs), R(T, L / 2 - 0.6, -L / 2 + 0.1, hs)]; S.fenders = true; break; }
    case 'stug': { const hs = Math.min(hw - 0.12, hi + 0.2);
      S.lower = [R(c, L / 2 - 0.3, -L / 2 + 0.25, hi), R(f, L / 2, -L / 2 + 0.05, hi)];
      S.upper = [R(f, L / 2, -L / 2 + 1.95, hs), R(f + 0.22, L / 2 - 0.45, -L / 2 + 1.97, hs), R(T, L / 2 - 1.15, -L / 2 + 2.05, hs - 0.22)];
      S.deck = [R(f, -L / 2 + 2.0, -L / 2 + 0.05, hs), R(f + 0.42, -L / 2 + 2.0, -L / 2 + 0.12, hs)]; S.fenders = true; break; }
    case 'panther': S.lower = [R(c, L / 2 - 0.75, -L / 2 + 0.45, hi), R(f, L / 2, -L / 2 + 0.12, hi)];
      S.upper = [R(f, L / 2, -L / 2 + 0.12, hw - 0.03), R(T, L / 2 - g(55, T - f), -L / 2 + 0.12 + g(30, T - f), hw - 0.03 - g(40, Math.min(0.55, T - f)))]; break;
    case 'tiger': S.lower = [R(c, L / 2 - 0.45, -L / 2 + 0.35, hi), R(f, L / 2 - 0.05, -L / 2 + 0.1, hi)];
      S.upper = [R(f, L / 2 - 0.05, -L / 2 + 0.1, hw - 0.02), R(f + 0.14, L / 2 - 0.5, -L / 2 + 0.1, hw - 0.02), R(T, L / 2 - 0.52, -L / 2 + 0.12, hw - 0.02)]; break;
    default: S.lower = [R(c, L / 2 - 0.2, -L / 2 + 0.2, hi), R(f, L / 2, -L / 2, hi)]; S.upper = [R(f, L / 2, -L / 2, hw - 0.02), R(T, L / 2 - 0.15, -L / 2 + 0.05, hw - 0.06, 0.05, 0.05)];
  }
  S.T = T; S.L = L; S.W = W;
  return S;
}
const ringPts = (r) => { const [z, xf, xr, w, cf, cr] = r; return [[xf, -w + cf], [xf, w - cf], [xf - cf, w], [xr + cr, w], [xr, w - cr], [xr, -w + cr], [xr + cr, -w], [xf - cf, -w]].map(p => [p[0], p[1], z]); };
const turPts = (r, Lh, Wh, Ht) => { const [z, xf, hf, xm, w, xb, xr, hr] = r; return [[xf, -hf], [xf, hf], [xm, w], [xb, w], [xr, hr], [xr, -hr], [xb, -w], [xm, -w]].map(p => [p[0] * Lh, p[1] * Wh, z * Ht]); };
// Surface of a ring stack at height z: front x, rear x, half width (hit marks sit on the shape).
function surfAt(rings, z) {
  if (z <= rings[0][0]) return rings[0];
  for (let i = 1; i < rings.length; i++) if (z <= rings[i][0]) { const a = rings[i - 1], b = rings[i], f = (z - a[0]) / Math.max(1e-6, b[0] - a[0]); return a.map((v, j) => lerp(v, b[j], f)); }
  return rings[rings.length - 1];
}

// ---------------------------------------------------------------------------------------------
// Mesh: wall-shader vertices (position, normal, colour, [u, v, material]) rebuilt per frame.
const VB = { data: new Float32Array(12 * 6000), n: 0, vao: null, buf: null };
let MX = null; // current local -> world 3x4 matrix
function vpush(p, n, c, u, v, m) {
  if (VB.n + 12 > VB.data.length) { const d = new Float32Array(VB.data.length * 2); d.set(VB.data); VB.data = d; }
  const D = VB.data, q = VB.n; VB.n += 12;
  D[q] = p[0]; D[q + 1] = p[1]; D[q + 2] = p[2]; D[q + 3] = n[0]; D[q + 4] = n[1]; D[q + 5] = n[2];
  D[q + 6] = c[0]; D[q + 7] = c[1]; D[q + 8] = c[2]; D[q + 9] = u; D[q + 10] = v; D[q + 11] = m;
}
const ap = (A, p) => [A[0] * p[0] + A[1] * p[1] + A[2] * p[2] + A[3], A[4] * p[0] + A[5] * p[1] + A[6] * p[2] + A[7], A[8] * p[0] + A[9] * p[1] + A[10] * p[2] + A[11]];
const an = (A, n) => { const x = A[0] * n[0] + A[1] * n[1] + A[2] * n[2], y = A[4] * n[0] + A[5] * n[1] + A[6] * n[2], z = A[8] * n[0] + A[9] * n[1] + A[10] * n[2], l = Math.hypot(x, y, z) || 1; return [x / l, y / l, z / l]; };
const mul = (A, B) => { const R = new Array(12); for (let r = 0; r < 3; r++) { for (let c = 0; c < 4; c++) R[r * 4 + c] = A[r * 4] * B[c] + A[r * 4 + 1] * B[4 + c] + A[r * 4 + 2] * B[8 + c] + (c === 3 ? A[r * 4 + 3] : 0); } return R; };
const rotZ = (a, tx = 0, ty = 0, tz = 0) => { const c = Math.cos(a), s = Math.sin(a); return [c, -s, 0, tx, s, c, 0, ty, 0, 0, 1, tz]; };
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
function tri(a, b, c, col, mat, n) {
  const N = an(MX, n), uv = p => [p[0] + 0.6 * p[2], p[1] + 0.8 * p[2]];
  for (const p of [a, b, c]) { const w = ap(MX, p), q = uv(p); vpush(w, N, col, q[0], q[1], mat); }
}
// quad a b c d (counter-clockwise seen from outside); degenerate quads are dropped
function quad(a, b, c, d, col, mat) {
  let n = cross(sub(c, a), sub(d, b)); const l = Math.hypot(n[0], n[1], n[2]); if (l < 1e-6) return;
  n = [n[0] / l, n[1] / l, n[2] / l];
  tri(a, b, c, col, mat, n); tri(a, c, d, col, mat, n);
}
// A thin plate a b c d (counter-clockwise from its outer side), given a thickness inward.
function quad2(a, b, c, d, col, mat, th = 0.025) {
  let n = cross(sub(c, a), sub(d, b)); const l = Math.hypot(...n) || 1; n = n.map(x => x / l * th);
  const [A, B, C, D] = [a, b, c, d].map(p => [p[0] - n[0], p[1] - n[1], p[2] - n[2]]);
  quad(a, b, c, d, col, mat); quad(D, C, B, A, col, mat);
  quad(b, a, A, B, col, mat); quad(c, b, B, C, col, mat); quad(d, c, C, D, col, mat); quad(a, d, D, A, col, mat);
}
// Side faces between successive rings (same vertex count, counter-clockwise from above) and a top cap.
function loft(rings, col, mat, topCol) {
  for (let r = 0; r + 1 < rings.length; r++) {
    const A = rings[r], B = rings[r + 1], n = A.length;
    for (let i = 0; i < n; i++) { const j = (i + 1) % n; quad(A[i], A[j], B[j], B[i], col, mat); }
  }
  const top = rings[rings.length - 1], n = top.length;
  const cx = top.reduce((s, p) => s + p[0], 0) / n, cy = top.reduce((s, p) => s + p[1], 0) / n, cz = top.reduce((s, p) => s + p[2], 0) / n;
  for (let i = 0; i < n; i++) { const j = (i + 1) % n; const a = top[i], b = top[j]; if (Math.hypot(a[0] - b[0], a[1] - b[1]) < 1e-6) continue; tri([cx, cy, cz], a, b, topCol || col, mat, [0, 0, 1]); }
}
const boxRings = (x0, x1, y0, y1, z0, z1) => [z0, z1].map(z => [[x1, y0, z], [x1, y1, z], [x0, y1, z], [x0, y0, z]]);
function cyl(cx, cy, z0, z1, r0, r1, n, col, mat, topCol) {
  const ring = (z, r) => Array.from({ length: n }, (_, i) => { const a = i / n * 2 * Math.PI; return [cx + Math.cos(a) * r, cy + Math.sin(a) * r, z]; });
  loft([ring(z0, r0), ring(z1, r1)], col, mat, topCol);
}
// A tube from p0 to p1 (radius r0 to r1), with a cap at p1.
function tube(p0, p1, r0, r1, n, col, mat, capCol) {
  const d = sub(p1, p0), L = Math.hypot(...d), u = d.map(x => x / L);
  let a = Math.abs(u[2]) < 0.9 ? [0, 0, 1] : [1, 0, 0];
  const e1 = cross(u, a), l1 = Math.hypot(...e1), E1 = e1.map(x => x / l1), E2 = cross(u, E1);
  const ring = (p, r) => Array.from({ length: n }, (_, i) => { const t = i / n * 2 * Math.PI, c = Math.cos(t) * r, s = Math.sin(t) * r; return [p[0] + E1[0] * c + E2[0] * s, p[1] + E1[1] * c + E2[1] * s, p[2] + E1[2] * c + E2[2] * s]; });
  const A = ring(p0, r0), B = ring(p1, r1);
  for (let i = 0; i < n; i++) { const j = (i + 1) % n; quad(A[i], A[j], B[j], B[i], col, mat); }
  for (let i = 0; i < n; i++) { const j = (i + 1) % n; tri(p1, B[j], B[i], capCol || col, mat, u); }
}
// A disc in the x-z plane at y, facing +y (side > 0) or -y.
function disc(x, y, z, r, n, side, col, mat) {
  const P = Array.from({ length: n }, (_, i) => { const a = i / n * 2 * Math.PI; return [x + Math.cos(a) * r, y, z + Math.sin(a) * r]; });
  const nn = [0, side, 0];
  for (let i = 0; i < n; i++) { const j = (i + 1) % n; if (side > 0) tri([x, y, z], P[j], P[i], col, mat, nn); else tri([x, y, z], P[i], P[j], col, mat, nn); }
}
// A polygon in the x-z plane (convex, counter-clockwise seen from +y) extruded from y0 to y1.
function extrudeY(poly, y0, y1, col, mat) {
  const n = poly.length;
  for (let i = 0; i < n; i++) { const j = (i + 1) % n, a = poly[i], b = poly[j]; quad([b[0], y0, b[1]], [a[0], y0, a[1]], [a[0], y1, a[1]], [b[0], y1, b[1]], col, mat); }
  for (let i = 1; i + 1 < n; i++) { tri([poly[0][0], y1, poly[0][1]], [poly[i][0], y1, poly[i][1]], [poly[i + 1][0], y1, poly[i + 1][1]], col, mat, [0, 1, 0]); tri([poly[0][0], y0, poly[0][1]], [poly[i + 1][0], y0, poly[i + 1][1]], [poly[i][0], y0, poly[i][1]], col, mat, [0, -1, 0]); }
}

const PAINT = { od: [0.36, 0.37, 0.24], dg: [0.62, 0.55, 0.38] };
const STEEL = [0.2, 0.19, 0.17], RUBBER = [0.12, 0.115, 0.11];
// Material codes (wall shader): 5 + 0.1 * camouflage (0 plain, 1 three-tone, 2 burnt, 3 whitewash), 6 tracks, 7 plain.
function paintOf(k, S, st, t) {
  let col = PAINT[S.paint] || PAINT.od, camo = S.paint === 'dg' ? 1 : 0;
  if (BIO.snow && S.paint === 'dg') camo = 3;
  const first = prep().stateAt[k];
  if (st.destroyed || (st.burning && t - first[2] > 25)) return { col: [0.2, 0.18, 0.16], mat: 5.2 };
  if (st.burning) { const u = clamp((t - first[2]) / 25, 0, 1); return { col: col.map(c => c * lerp(0.55, 0.3, u)), mat: 5 + camo * 0.1 }; }
  if (st.ko) return { col: col.map(c => c * 0.6), mat: 5 + camo * 0.1 };
  return { col, mat: 5 + camo * 0.1 };
}

// One vehicle's mesh. Returns where things are for effects: { H (hull matrix), Tm (turret matrix), muzzle(m) }.
function buildMesh(k, v, S, pose, t, st, rec, sc, sel) {
  const [x, y, hd, tb] = pose, g = groundZ(x, y), L = S.L, W = S.W, T = S.T, hw = W / 2;
  // tilt with the ground under the hull (exaggerated relief, as drawn)
  const c = Math.cos(hd), s = Math.sin(hd), ex = L * 0.4, ey = W * 0.4;
  const dzx = clamp((groundZ(x + c * ex, y + s * ex) - groundZ(x - c * ex, y - s * ex)) / (2 * ex), -0.4, 0.4);
  const dzy = clamp((groundZ(x - s * ey, y + c * ey) - groundZ(x + s * ey, y - c * ey)) / (2 * ey), -0.4, 0.4);
  const H = [c * sc, -s * sc, 0, x, s * sc, c * sc, 0, y, dzx * sc, dzy * sc, sc, g];
  MX = H;
  const P = paintOf(k, S, st, t), hl = sel ? 1.18 : 1, col = P.col.map(q => q * hl), mat = P.mat;
  const dark = col.map(q => q * 0.62), lite = col.map(q => Math.min(1, q * 1.1));
  const tcol = st.ko ? STEEL.map(q => q * 0.6) : STEEL, phase = distAt(k, t);
  // tracks and running gear
  const tw = S.tw, f = S.f, wr = S.wheels.r;
  for (const sd of [1, -1]) {
    const y0 = sd > 0 ? hw - tw : -hw, y1 = sd > 0 ? hw : -hw + tw;
    const front = S.kind === 'tiger' || S.kind === 'panther' ? 0.55 : 0.45;
    const poly = [[-L / 2 + 0.35, 0], [L / 2 - 0.55, 0], [L / 2 - 0.08, front], [L / 2 - 0.12, f - 0.06], [-L / 2 + 0.12, f - 0.08], [-L / 2 + 0.05, f - 0.35]];
    const n0 = VB.n; extrudeY(poly, y0, y1, tcol, 6);
    for (let q = n0; q < VB.n; q += 12) VB.data[q + 9] += sd > 0 ? phase : -phase; // links move with the distance run
    const ys = sd > 0 ? hw + 0.004 : -hw - 0.004, nW = S.wheels.n;
    if (!S.skirts || st.destroyed) {
      const span = L - 1.4;
      for (let i = 0; i < nW; i++) {
        const wx = -span / 2 + span * (nW > 1 ? i / (nW - 1) : 0.5), wz = wr + 0.02;
        const off = S.wheels.style === 'interleaved' ? (i % 2) * 0.012 : 0;
        disc(wx, ys + sd * off, wz, wr, 10, sd, RUBBER, 7);
        disc(wx, ys + sd * (off + 0.006), wz, wr * 0.72, 10, sd, dark, mat);
      }
      if (S.wheels.style === 'vvss') for (let i = 0; i < 3; i++) { const bx = -span / 2 + span * (i * 2 + 0.5) / 5; MX = H; boxPlate(bx - 0.25, bx + 0.25, ys, ys + sd * 0.05, wr * 0.9, wr * 2.1, dark, mat); }
      disc(L / 2 - 0.3, ys + sd * 0.005, f - 0.3, 0.3, 10, sd, dark, mat); // sprocket
    }
    if (S.skirts && !st.destroyed) { // Schuerzen: plates hung outside the tracks, a few lost
      const yS = sd * (hw + 0.1), nP = 5, x0 = -L / 2 + 0.55, x1 = L / 2 - 0.95;
      for (let i = 0; i < nP; i++) {
        if (h2(k * 7 + i, sd > 0 ? 3 : 5) < 0.18) continue;
        const a = x0 + (x1 - x0) * i / nP + 0.02, b = x0 + (x1 - x0) * (i + 1) / nP - 0.02;
        const P4 = [[a, yS, f - 0.5], [b, yS, f - 0.5], [b, yS, f + 0.32], [a, yS, f + 0.32]];
        if (sd > 0) quad2(P4[1], P4[0], P4[3], P4[2], col, mat); else quad2(P4[0], P4[1], P4[2], P4[3], col, mat);
      }
    }
  }
  // hull
  const lower = S.lower.map(ringPts), upper = S.upper.map(ringPts);
  loft(lower, dark, mat); loft(upper, col, mat, lite);
  if (S.deck) loft(S.deck.map(ringPts), col, mat, lite);
  if (S.fenders) for (const sd of [1, -1]) { const ya = sd > 0 ? hw - S.tw - 0.02 : -hw, yb = sd > 0 ? hw : -hw + S.tw + 0.02; loft(boxRings(-L / 2 + 0.05, L / 2 - 0.02, Math.min(ya, yb), Math.max(ya, yb), f - 0.03, f + 0.01), col, mat, lite); }
  // engine deck grilles and a hull detail or two
  const deckZ = S.deck ? S.deck[S.deck.length - 1][0] : T, rearX = (S.deck || S.upper)[(S.deck || S.upper).length - 1][2];
  quad([rearX + 0.35, -0.55, deckZ + 0.012], [rearX + 1.35, -0.55, deckZ + 0.012], [rearX + 1.35, 0.55, deckZ + 0.012], [rearX + 0.35, 0.55, deckZ + 0.012], STEEL, 6);
  // hatches on the hull roof; the driver's and bow gunner's heads when out
  const slots = v.slots || [];
  const topRing = S.upper[S.upper.length - 1];
  slots.forEach((sl, si) => {
    if (sl[1] !== 'Hull' || !sl[3]) return;
    const [sx, sy] = sl[2], open = !!rec.hatch[si], who = rec.crew[si];
    hatch(Math.min(sx, topRing[1] - 0.25), sy, T, open, col, mat, who >= 0 && open && sl[4] > T + 0.05 ? sl[4] : 0, v.side, 0.5);
  });
  // turret (or the casemate's gun)
  let Tm = null;
  const mounts = v.mounts || [];
  const gunM = mounts.find(m => m[3] === 'gun');
  const shot = lastShot(k, t, 0), recoil = shot && t - shot.t < 0.35 ? (1 - (t - shot.t) / 0.35) * 0.3 : 0;
  if (v.turret && S.tur) {
    const Tt = v.turret, Lh = Tt.length_m / 2, Wh = Tt.width_m / 2, Ht = Tt.height_m;
    Tm = mul(H, rotZ(tb - hd, Tt.ring_x_m, 0, T)); MX = Tm;
    const rings = S.tur.map(r => turPts(r, Lh, Wh, Ht));
    loft(rings, col, mat, lite);
    if (S.tskirts && !st.destroyed) { // turret skirt: a thin wall round the sides and rear
      const R = [[0.35, 1.0], [-0.2, 1.12], [-0.9, 1.1], [-1.15, 0.75], [-1.15, -0.75], [-0.9, -1.1], [-0.2, -1.12], [0.35, -1.0]].map(([a, b]) => [a * Lh, b * (Wh + 0.18)]);
      for (let i = 0; i + 1 < R.length; i++) quad2([R[i][0], R[i][1], -0.15], [R[i + 1][0], R[i + 1][1], -0.15], [R[i + 1][0], R[i + 1][1], Ht * 0.7], [R[i][0], R[i][1], Ht * 0.7], col, mat);
    }
    const at = gunM ? gunM[2] : [Lh, 0, Ht * 0.45];
    gunAndMantlet(S, [at[0], at[1], at[2]], col, dark, mat, recoil, Lh, Wh, Ht);
    // hatches on the turret roof, with the man's head and shoulders out when open
    slots.forEach((sl, si) => {
      if (sl[1] !== 'Turret' || !sl[3]) return;
      const [sx, sy] = sl[2], open = !!rec.hatch[si], who = rec.crew[si], cmd = sl[0] === 'commander';
      const top = surfAt(S.tur.map(r => [r[0] * Ht, r[1] * Lh, r[6] * Lh, r[4] * Wh]), Ht)[1];
      const hx = Math.max(-Lh * 0.85, Math.min(sx, top - 0.3));
      let base = Ht;
      if (cmd && S.cupola !== 'split') { cyl(hx, sy, Ht - 0.02, Ht + 0.2, 0.33, 0.3, 10, col, mat, lite); base = Ht + 0.2; }
      hatch(hx, sy, base, open, col, mat, who >= 0 && open && sl[4] > T + Ht ? sl[4] - T : 0, v.side, cmd ? 0.6 : 0.5);
    });
  } else if (S.kind === 'stug' || (!v.turret && gunM)) {
    const at = gunM && gunM[1] === 'Hull' ? gunM[2] : [S.upper[S.upper.length - 1][1] + 0.25, 0.1, T - 0.35];
    gunAndMantlet(S, at, col, dark, mat, recoil, 0.5, 0.5, 0.6);
    slots.forEach((sl, si) => { if (sl[1] === 'Hull' && sl[0] === 'commander' && sl[3]) { const open = !!rec.hatch[si], who = rec.crew[si]; cyl(sl[2][0], sl[2][1], T - 0.02, T + 0.14, 0.3, 0.28, 10, col, mat, lite); hatch(sl[2][0], sl[2][1], T + 0.14, open, col, mat, who >= 0 && open ? Math.max(sl[4], T + 0.55) : 0, v.side, 0.55); } });
  }
  MX = H;
  return { H, Tm };
}
function boxPlate(x0, x1, y0, y1, z0, z1, col, mat) { loft(boxRings(x0, x1, Math.min(y0, y1), Math.max(y0, y1), z0, z1), col, mat); }
// The main gun from its mount point (current frame) forward, with mantlet and muzzle brake.
function gunAndMantlet(S, at, col, dark, mat, recoil, Lh, Wh, Ht) {
  const [ax, ay, az] = at, G = S.gun, gx = ax - recoil;
  if (S.mantlet === 'saukopf') tube([ax - 0.55, ay, az], [ax + 0.2, ay, az], 0.34, 0.16, 10, col, mat);
  else if (S.mantlet === 'round') tube([ax - 0.25, ay, az], [ax + 0.12, ay, az], 0.34, 0.3, 10, col, mat);
  else if (S.mantlet === 'flat') loft(boxRings(ax - 0.2, ax + 0.08, ay - Wh * 0.42, ay + Wh * 0.42, az - Ht * 0.35, az + Ht * 0.3), col, mat);
  else loft(boxRings(ax - 0.22, ax + 0.06, ay - Math.min(0.5, Wh * 0.45), ay + Math.min(0.5, Wh * 0.45), az - Ht * 0.3, az + Ht * 0.28), col, mat);
  tube([gx - 0.05, ay, az], [gx + 0.5, ay, az], G.r * 1.9, G.r * 1.6, 8, col, mat);
  tube([gx + 0.5, ay, az], [gx + G.len, ay, az], G.r * 1.45, G.r, 8, col, mat, [0.05, 0.05, 0.05]);
  if (G.brake) tube([gx + G.len - 0.02, ay, az], [gx + G.len + 0.32, ay, az], G.brake, G.brake * 0.9, 8, dark, mat, [0.05, 0.05, 0.05]);
}
// A hatch at (x, y) on a roof at z: shut, a raised lid; open, the lid stands up behind it.
// head: eye height (frame z) of a man out of it (0: nobody).
function hatch(x, y, z, open, col, mat, head, side, size) {
  const r = size / 2, lid = col.map(q => q * 0.85);
  if (!open) { loft(boxRings(x - r, x + r, y - r * 0.9, y + r * 0.9, z - 0.01, z + 0.035), lid, mat); return; }
  quad([x - r, y - r * 0.9, z + 0.005], [x + r, y - r * 0.9, z + 0.005], [x + r, y + r * 0.9, z + 0.005], [x - r, y + r * 0.9, z + 0.005], [0.04, 0.04, 0.035], 7); // the dark opening
  quad2([x - r, y - r * 0.9, z + 0.02], [x - r, y + r * 0.9, z + 0.02], [x - r - 0.12, y + r * 0.9, z + size], [x - r - 0.12, y - r * 0.9, z + size], lid, mat);
  if (head > 0) {
    const S = LOOK && LOOK.styles && LOOK.styles[side] || SIDES[side % SIDES.length], j = S.jacket.map(q => q / 255), hc = S.helmet.map(q => q / 255), sk = (S.skin || [192, 150, 118]).map(q => q / 255);
    const sh = head - 0.2;
    cyl(x, y, z, sh, 0.2, 0.22, 8, j, 7, j.map(q => q * 1.1));
    cyl(x, y, sh, head + 0.03, 0.09, 0.1, 8, sk, 7);
    cyl(x, y, head + 0.03, head + 0.14, 0.15, 0.06, 8, hc, 7);
  }
}

// ---------------------------------------------------------------------------------------------
function lastShot(k, t, mount) {
  const L = prep().shots[k]; let best = null;
  let lo = 0, hi = L.length; while (lo < hi) { const m = (lo + hi) >> 1; if (L[m].t <= t) lo = m + 1; else hi = m; }
  for (let i = lo - 1; i >= 0 && t - L[i].t < 5; i--) if (mount === undefined || L[i].mount === mount) { best = L[i]; break; }
  return best;
}
// Muzzle of mount m in world coordinates (via the frames built for the mesh).
function muzzleOf(v, S, fr, m) {
  const mt = (v.mounts || [])[m];
  if (!mt) return ap(fr.H, [S.L / 2, 0, S.T]);
  const A = mt[1] === 'Turret' && fr.Tm ? fr.Tm : fr.H;
  const len = mt[3] === 'gun' ? S.gun.len + (S.gun.brake ? 0.32 : 0) : 0.15;
  return ap(A, [mt[2][0] + len, mt[2][1], mt[2][2]]);
}
// World point of a hit (on the drawn shape) and its outward normal.
function hitPoint(v, S, fr, h) {
  let [hx, hy, hz] = h[5]; const face = h[4];
  if (h[3] === 'Turret' && fr.Tm && v.turret) {
    const Tt = v.turret, Lh = Tt.length_m / 2, Wh = Tt.width_m / 2, Ht = Tt.height_m;
    const rings = S.tur.map(r => [r[0] * Ht, r[1] * Lh, r[6] * Lh, r[4] * Wh]), q = surfAt(rings, hz);
    let n = [0, 0, 1];
    if (face === 'Front') { hx = q[1]; n = [1, 0, 0]; } else if (face === 'Rear') { hx = q[2]; n = [-1, 0, 0]; } else if (face === 'Side') { hy = Math.sign(hy || 1) * q[3]; n = [0, Math.sign(hy), 0]; } else { hz = Ht; }
    hy = clamp(hy, -q[3], q[3]); hx = clamp(hx, q[2], q[1]);
    return { p: ap(fr.Tm, [hx + n[0] * 0.03, hy + n[1] * 0.03, hz + n[2] * 0.03]), n: an(fr.Tm, n) };
  }
  const rings = S.lower.slice(0, -1).concat(S.upper), q = surfAt(rings, hz);
  let n = [0, 0, 1];
  if (face === 'Front') { hx = q[1]; n = [1, 0, 0]; } else if (face === 'Rear') { hx = q[2]; n = [-1, 0, 0]; }
  else if (face === 'Side') { hy = Math.sign(hy || 1) * (hz < S.f ? S.W / 2 + (S.skirts ? 0.1 : 0) : q[3]); n = [0, Math.sign(hy), 0]; }
  else if (face === 'Top') hz = S.T;
  return { p: ap(fr.H, [hx + n[0] * 0.03, hy + n[1] * 0.03, hz + n[2] * 0.03]), n: an(fr.H, n) };
}
const hitResult = h => h[9] ? 'perforated' : /ricochet|bounce/i.test(h[12] || '') ? 'bounced' : 'stopped';
const HIT_COL = { perforated: [1, 0.22, 0.12], stopped: [1, 0.78, 0.25], bounced: [0.7, 0.85, 1] };

// Scale of the vehicles: true size, or in readable mode at least ~30 px long (no more than the men's factor).
function vehScale(v, menK) { if (TUNE.trueScale) return 1; return clamp(30 / (v.hull.length_m * cam.zoom), 1, Math.max(1, Math.min(menK, 4))); }

const FR = []; // per-vehicle frames of the current frame (overlay, picking)
// Per frame: meshes, and decoration into the frame's batches. C: { lines, dec, add, alp, fx, A, effS, k, t, wind }
export function buildVehicles(C) {
  VB.n = 0; FR.length = 0;
  if (!M.platforms || !M.platforms.length) return;
  prep();
  const { lines, dec, add, alp, fx, A, effS, t, wind } = C, pxm = cam.zoom * Math.min(2, window.devicePixelRatio || 1);
  const dust = BIO.dust;
  M.platforms.forEach((v, k) => {
    const pose = poseAt(k, t); if (!pose) return;
    const S = prep().spec[k], st = statusAt(k, t), rec = recAt(k, t), sc = vehScale(v, C.k), sel = Selection.veh === k, hov = Selection.vhover === k;
    const fr = buildMesh(k, v, S, pose, t, st, rec, sc, sel || hov);
    const [x, y, hd] = pose, g = groundZ(x, y), L = S.L * sc, W = S.W * sc, c = Math.cos(hd), s = Math.sin(hd);
    FR[k] = { pose, S, fr, st, sc, t };
    // shadows: a contact shadow under the hull and the cast shadow along the sun
    decRect(dec, A.shadow, x, y, g, c, s, L * 0.6, W * 0.62, 0.6);
    for (const f of [-0.3, 0, 0.3]) dec.push(x + c * L * f, y + s * L * f, g, (S.T + (v.turret ? v.turret.height_m * 0.6 : 0)) * sc, W * 0.5, W * 0.55, 0, 0, A.shadow.u0, A.shadow.v0, A.shadow.u1, A.shadow.v1, 1, 1, 1, 0.42);
    // side marker: an oval ring round the hull in the side's colour, as round the men
    const mc = SIDES[v.side % SIDES.length].marker;
    if (C.markers || sel || hov) decRect(dec, A.ring, x, y, g, c, s, L * 0.62 + 0.6, W * 0.7 + 0.6, sel ? 0.95 : hov ? 0.8 : 0.45, mc.map(q => q / 255));
    // moving: dust from the tracks, trailing along the path behind
    const spd = speedAt(k, t);
    if (spd > 0.6 && !BIO.snow) for (let j = 0; j < 8; j++) {
      const age = ((t * 0.7 + j / 8) % 1) * 2.6, pp = poseAt(k, t - age); if (!pp) continue;
      const sd = j % 2 ? 1 : -1, cc = Math.cos(pp[2]), ss = Math.sin(pp[2]);
      const px = pp[0] - cc * L * 0.5 - ss * sd * W * 0.38, py = pp[1] - ss * L * 0.5 + cc * sd * W * 0.38;
      fx.push([px + wind[0] * age * 0.4, py + wind[1] * age * 0.4, groundZ(px, py) + 0.4 + age * 0.6, (1.6 + age * 2) * Math.max(1, sc * 0.6), 'puff' + (j % 3), dust.map(q => q * 0.5 + 105), 0.9 * (1 - age / 2.6) * clamp(spd / 3, 0.3, 1)]);
    }
    // firing: flash, blast, smoke; tracer to the aim point; MG bursts
    const shots = prep().shots[k];
    let lo = 0, hi = shots.length; while (lo < hi) { const m = (lo + hi) >> 1; if (shots[m].t <= t - 6 * effS) lo = m + 1; else hi = m; }
    for (let q = lo; q < shots.length && shots[q].t <= t; q++) {
      const sh = shots[q], age = t - sh.t, mt = (v.mounts || [])[sh.mount], gun = !mt || mt[3] === 'gun';
      const mz = muzzleOf(v, S, fr, sh.mount), ux0 = sh.ax - mz[0], uy0 = sh.ay - mz[1], range = Math.hypot(ux0, uy0) || 1, ux = ux0 / range, uy = uy0 / range;
      if (gun) {
        const fl = 0.14 * effS;
        if (age < fl) {
          const u = 1 - age / fl, fs = 4.2 * Math.max(1, sc * 0.6);
          add.push(mz[0] + ux * 1.2, mz[1] + uy * 1.2, mz[2], 1, fs, fs, 0.5, 0, A.flash.u0, A.flash.v0, A.flash.u1, A.flash.v1, 1, 0.9, 0.7, u);
          if (S.gun.brake) for (const sd of [1, -1]) add.push(mz[0] - uy * sd * 0.9, mz[1] + ux * sd * 0.9, mz[2], 1, fs * 0.55, fs * 0.55, 0.5, 0, A.flash.u0, A.flash.v0, A.flash.u1, A.flash.v1, 1, 0.85, 0.6, u * 0.8);
          if (u > SCENE.flash[3] * 0.9) { SCENE.flash[0] = mz[0]; SCENE.flash[1] = mz[1]; SCENE.flash[2] = mz[2]; SCENE.flash[3] = Math.max(SCENE.flash[3], u * 0.6); }
        }
        if (age < 0.5 * effS) { const u = age / (0.5 * effS), r = 2 + 7 * Math.sqrt(u), gz = groundZ(mz[0] + ux * 3, mz[1] + uy * 3); dec.push(mz[0] + ux * 3, mz[1] + uy * 3, gz, 0, r, 0, 0, r, A.shock.u0, A.shock.v0, A.shock.u1, A.shock.v1, 0.85, 0.8, 0.7, 0.45 * (1 - u)); }
        if (age < 3.5 * effS) for (let j = 0; j < 6; j++) { // muzzle smoke and blast dust thrown up in front
          const u = age / (3.5 * effS), r1 = h2(q * 13 + j, 7), fwd = (1.5 + 5 * r1) * Math.sqrt(u) + 1;
          const px = mz[0] + ux * fwd + (r1 - 0.5) * 3 * u + wind[0] * age * 0.6, py = mz[1] + uy * fwd + (h2(j, q) - 0.5) * 3 * u + wind[1] * age * 0.6;
          const gz = groundZ(px, py), low = j < 3;
          fx.push([px, py, (low ? gz + 0.4 : mz[2]) + u * 1.5, (1.4 + 3.2 * Math.sqrt(u)) * Math.max(1, sc * 0.5), 'puff' + (j % 3), low ? dust : [200, 198, 192], (low ? 0.5 : 0.4) * (1 - u) * Math.min(1, age * 12)]);
        }
        const flight = range / 800;
        if (age < flight) { // tracer of the shot (AP tracer burns red)
          const d = age * 800, len = Math.min(d, 22), hx = mz[0] + ux * d, hy = mz[1] + uy * d, tz = lerp(mz[2], groundZ(sh.ax, sh.ay) + 1, d / range);
          lines.push(hx - ux * len, hy - uy * len, tz, 2.6, hx, hy, tz, 0, 1, 0.5, 0.25, 0.95, 0, 0, 0, 0);
        }
      } else { // MG burst: a flash every few frames, a tracer in five
        const dur = 1.4;
        if (age < dur) {
          const r = Math.floor(age * 9);
          if ((age * 9) % 1 < 0.5) { const fs = 0.9 * Math.max(1, sc * 0.6); add.push(mz[0] + ux * 0.3, mz[1] + uy * 0.3, mz[2], 0.5, fs, fs, 0.5, 0, A.flash.u0, A.flash.v0, A.flash.u1, A.flash.v1, 1, 0.9, 0.7, 0.9); }
          for (let rr = Math.max(0, r - 3); rr <= r; rr++) {
            if (rr % 5) continue;
            const ta = age - rr / 9, d = ta * 800; if (d < 0 || d > range) continue;
            const len = Math.min(d, 14), hx = mz[0] + ux * d, hy = mz[1] + uy * d, tz = lerp(mz[2], groundZ(sh.ax, sh.ay) + 0.5, d / range);
            lines.push(hx - ux * len, hy - uy * len, tz, 2, hx, hy, tz, 0, 1, 0.55, 0.3, 0.9, 0, 0, 0, 0);
          }
        }
      }
    }
    // rounds striking it: sparks, a flash and a puff at the point
    for (const h of v.hits || []) {
      const age = t - h[0]; if (age < 0) break; if (age > 1.5 * effS) continue;
      const hp = hitPoint(v, S, fr, h).p, res = hitResult(h), u = age / (1.5 * effS);
      if (age < 0.12 * effS) { const fs = (res === 'perforated' ? 2.6 : 1.8) * Math.max(1, sc * 0.6); add.push(hp[0], hp[1], hp[2], 1, fs, fs, 0.5, 0, A.flash.u0, A.flash.v0, A.flash.u1, A.flash.v1, 1, res === 'bounced' ? 0.95 : 0.8, res === 'bounced' ? 0.9 : 0.5, 1); }
      if (age < 0.5 * effS) for (let j = 0; j < 6; j++) { // sparks
        const a = h2(j, Math.round(h[0] * 10)) * 6.283, sp = 3 + 6 * h2(j + 9, Math.round(h[0] * 10)), ta = age, zz = hp[2] + (2 + 3 * h2(j, 3)) * ta - 4.9 * ta * ta;
        const sx = hp[0] + Math.cos(a) * sp * ta, sy = hp[1] + Math.sin(a) * sp * ta;
        lines.push(sx - Math.cos(a) * 0.3, sy - Math.sin(a) * 0.3, zz, 1.6, sx, sy, zz, 0, 1, 0.85, 0.5, 0.9 * (1 - age / (0.5 * effS)), 0, 0, 0, 0);
      }
      fx.push([hp[0], hp[1], hp[2] + u * 1.2, (0.8 + 2 * Math.sqrt(u)) * Math.max(1, sc * 0.5), 'puff' + (Math.round(h[0]) % 3), res === 'perforated' ? [70, 64, 58] : [150, 146, 140], 0.6 * (1 - u)]);
    }
    // burning: flames on the engine deck and a column of smoke leaning downwind; a wreck smoulders
    const first = prep().stateAt[k];
    if (st.burning || st.destroyed) {
      const since = t - Math.min(first[2], first[3]), dying = st.destroyed ? clamp(1 - (t - first[3]) / 240, 0.25, 1) : 1;
      const fire = st.burning ? 1 : clamp(1 - (t - first[3]) / 60, 0, 1);
      const deck = ap(fr.H, [-S.L * 0.28, 0, S.T + 0.3]);
      if (fire > 0) for (let j = 0; j < 4; j++) {
        const fl = h2(Math.floor(t * 10) + j * 31, k), fs = (1.6 + 1.6 * fl) * fire * Math.max(1, sc * 0.6);
        const ox = (h2(j, 5) - 0.5) * W * 0.5, oy = (h2(j, 6) - 0.5) * L * 0.4;
        add.push(deck[0] + ox * -s + oy * c, deck[1] + ox * c + oy * s, deck[2] + 0.3 + fl * 0.6, 0.5, fs, fs * 1.4, 0.2, 0, A.flash.u0, A.flash.v0, A.flash.u1, A.flash.v1, 1, 0.55 + 0.25 * fl, 0.2, 0.85);
        if (j === 0 && SCENE.flash[3] < 0.25) { SCENE.flash[0] = deck[0]; SCENE.flash[1] = deck[1]; SCENE.flash[2] = deck[2] + 1; SCENE.flash[3] = 0.18 + 0.08 * fl; }
      }
      const N = 26;
      for (let j = 0; j < N; j++) {
        const a = ((t * 0.09 + j / N) % 1), hgt = 0.8 + a * 34 + a * a * 6, ph = a * 6.283 + j * 1.7;
        const spread = 0.6 + a * 4;
        const px = deck[0] + wind[0] * a * 12 + Math.sin(ph) * spread, py = deck[1] + wind[1] * a * 12 + Math.cos(ph) * spread;
        const sh = a < 0.25 ? 26 : 26 + (a - 0.25) * 110, col = [sh + 4, sh + 2, sh];
        fx.push([px, py, deck[2] + hgt, (2.2 + a * 13) * Math.max(1, sc * 0.4), 'puff' + (j % 3), col, 0.95 * Math.min(1, (1 - a) * 1.6) * clamp(since / 2, 0.15, 1) * dying]);
      }
    } else if (st.ko) { // knocked out, not burning: a thin wisp from the hatches
      const p0 = ap(fr.H, [0, 0, S.T + (v.turret ? v.turret.height_m : 0)]);
      for (let j = 0; j < 5; j++) { const a = ((t * 0.2 + j / 5) % 1); fx.push([p0[0] + wind[0] * a * 4, p0[1] + wind[1] * a * 4, p0[2] + a * 7, 0.8 + a * 3, 'puff' + (j % 3), [120, 118, 112], 0.3 * (1 - a)]); }
    }
    // hit marks at their points, when zoomed in far enough to see them
    if (cam.zoom * sc > 3.2) for (const h of v.hits || []) {
      if (h[0] > t) break;
      const hp = hitPoint(v, S, fr, h).p, res = hitResult(h), cl = HIT_COL[res];
      const r = Math.max(0.1 * sc, 3 / cam.zoom), cr = [Math.cos(cam.yaw), Math.sin(cam.yaw)], w = r * pxm;
      const dot = (rr, ww, c3, a) => lines.push(hp[0] - cr[0] * rr, hp[1] - cr[1] * rr, hp[2], ww, hp[0] + cr[0] * rr, hp[1] + cr[1] * rr, hp[2], 1, c3[0], c3[1], c3[2], a, 0, 0, 0, 0);
      dot(r * 1.3, w * 1.3, [0.05, 0.04, 0.03], 0.9); dot(r, w, cl, 1);
      if (res === 'perforated') dot(r * 0.4, w * 0.4, [0.05, 0.03, 0.02], 1);
    }
  });
}
// An oriented decal: centre, hull axis (c, s), half length a, half width b.
function decRect(dec, uv, x, y, z, c, s, a, b, alpha, col = [1, 1, 1]) {
  dec.push(x, y, z, 0, c * a, s * a, -s * b, c * b, uv.u0, uv.v0, uv.u1, uv.v1, col[0], col[1], col[2], alpha);
}

function ensureGL() {
  if (VB.vao) return;
  VB.vao = gl.createVertexArray(); gl.bindVertexArray(VB.vao);
  VB.buf = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, VB.buf);
  for (let k = 0; k < 4; k++) { gl.enableVertexAttribArray(k); gl.vertexAttribPointer(k, 3, gl.FLOAT, false, 48, k * 12); }
  gl.bindVertexArray(null);
}
// Draw the vehicle meshes (the wall program must be in use, its uniforms set).
export function drawVehicleMesh() {
  if (!VB.n) return;
  ensureGL();
  gl.bindVertexArray(VB.vao); gl.bindBuffer(gl.ARRAY_BUFFER, VB.buf);
  gl.bufferData(gl.ARRAY_BUFFER, VB.data.subarray(0, VB.n), gl.STREAM_DRAW);
  gl.drawArrays(gl.TRIANGLES, 0, VB.n / 12);
}

// ---------------------------------------------------------------------------------------------
// Overlay: a map symbol when a vehicle is too small to read (oriented hull, turret and gun in
// the side's colour), status badges (immobilised, gun out, burning, knocked out), the label of
// the selected or hovered vehicle.
export function drawVehicleOverlay(og) {
  if (!M.platforms || !M.platforms.length) return;
  M.platforms.forEach((v, k) => {
    const F = FR[k]; if (!F) return;
    const [x, y, hd, tb] = F.pose, g = groundZ(x, y), [sx, sy] = project(x, y, g + 1);
    if (sx < -40 || sy < -40 || sx > cam.W + 40 || sy > cam.H + 40) return;
    const lenPx = v.hull.length_m * F.sc * cam.zoom, small = lenPx < 18, st = F.st;
    const mc = SIDES[v.side % SIDES.length].marker;
    const scr = (a, d) => { const p = project(x + Math.cos(a) * d, y + Math.sin(a) * d, g + 1); const dx = p[0] - sx, dy = p[1] - sy, l = Math.hypot(dx, dy) || 1; return [dx / l, dy / l]; };
    if (small) {
      const [ax, ay] = scr(hd, 10), [bx, by] = [-ay, ax], hl = 10, hw = 6;
      og.save(); og.translate(sx, sy);
      og.beginPath(); og.moveTo(ax * hl + bx * hw, ay * hl + by * hw); og.lineTo(ax * hl - bx * hw, ay * hl - by * hw); og.lineTo(-ax * hl - bx * hw, -ay * hl - by * hw); og.lineTo(-ax * hl + bx * hw, -ay * hl + by * hw); og.closePath();
      og.fillStyle = st.ko ? 'rgba(70,66,60,.92)' : rgb(mc, 0.95, 0.95); og.strokeStyle = 'rgba(16,14,10,.9)'; og.lineWidth = 2; og.fill(); og.stroke();
      const [gx, gy] = v.turret ? scr(tb, 10) : [ax, ay];
      og.strokeStyle = 'rgba(16,14,10,.95)'; og.lineWidth = 2.2; og.beginPath(); og.moveTo(v.turret ? 0 : ax * hl, v.turret ? 0 : ay * hl); og.lineTo(gx * (hl + 8), gy * (hl + 8)); og.stroke();
      if (v.turret) { og.beginPath(); og.arc(0, 0, 3.6, 0, 7); og.fillStyle = st.ko ? 'rgba(40,38,34,1)' : rgb(mc, 0.55); og.fill(); og.stroke(); }
      if (st.ko) { og.strokeStyle = 'rgba(236,227,204,.9)'; og.lineWidth = 1.6; og.beginPath(); og.moveTo(-6, -6); og.lineTo(6, 6); og.moveTo(6, -6); og.lineTo(-6, 6); og.stroke(); }
      if (Selection.veh === k) { og.strokeStyle = 'rgba(236,227,204,.95)'; og.lineWidth = 1.2; og.beginPath(); og.arc(0, 0, 15, 0, 7); og.stroke(); }
      og.restore();
    }
    // status badges at overview (and over a selected vehicle at any zoom)
    if (small || lenPx < 60 || Selection.veh === k) {
      const badges = [];
      if (st.burning) badges.push('fire'); else if (st.destroyed) badges.push('wreck');
      if (st.mob) badges.push('M'); if (st.fire) badges.push('F');
      let bx = small ? sx + 13 : sx + 8, by = small ? sy - 14 : sy - Math.max(26, lenPx * 0.5 + 18) - 22;
      for (const b of badges) { badge(og, bx, by, b); bx += 13; }
    }
    // a faint aim line to the commander's current target when the vehicle is selected (docs/15)
    if (Selection.veh === k && !st.ko) {
      const tp = targetPos(taskAt(k, F.t), F.t);
      if (tp) {
        const [tx, ty] = project(tp[0], tp[1], groundZ(tp[0], tp[1]) + 1);
        og.save(); og.strokeStyle = rgb(mc, 1, 0.45); og.lineWidth = 1.2; og.setLineDash([5, 4]);
        og.beginPath(); og.moveTo(sx, sy); og.lineTo(tx, ty); og.stroke(); og.setLineDash([]);
        og.beginPath(); og.arc(tx, ty, 5, 0, 7); og.stroke(); og.restore();
      }
    }
    if (Selection.veh === k || Selection.vhover === k) {
      const txt = `${v.name} · ${v.type}`, ty = sy - Math.max(26, lenPx * 0.5 + 18);
      og.font = '11px "Courier New", monospace'; const w = og.measureText(txt).width + 10;
      og.fillStyle = 'rgba(24,22,17,.82)'; og.fillRect(sx - w / 2, ty - 14, w, 16);
      og.strokeStyle = rgb(mc, 1, 0.8); og.strokeRect(sx - w / 2 + 0.5, ty - 13.5, w - 1, 15);
      og.fillStyle = '#ece3cc'; og.textAlign = 'center'; og.fillText(txt, sx, ty - 3); og.textAlign = 'left';
    }
  });
}
function badge(og, x, y, kind) {
  og.save(); og.translate(x, y);
  og.beginPath(); og.arc(0, 0, 6, 0, 7); og.fillStyle = 'rgba(20,18,14,.9)'; og.fill();
  if (kind === 'fire') {
    og.fillStyle = '#ff8a2a'; og.beginPath(); og.moveTo(0, -5); og.quadraticCurveTo(4.5, -0.5, 3, 3); og.quadraticCurveTo(0, 5.5, -3, 3); og.quadraticCurveTo(-4.5, -0.5, 0, -5); og.fill();
    og.fillStyle = '#ffd36a'; og.beginPath(); og.arc(0, 2, 1.6, 0, 7); og.fill();
  } else if (kind === 'wreck') { og.strokeStyle = '#b8b0a0'; og.lineWidth = 1.6; og.beginPath(); og.moveTo(-3, -3); og.lineTo(3, 3); og.moveTo(3, -3); og.lineTo(-3, 3); og.stroke(); }
  else { og.fillStyle = kind === 'M' ? '#e6c25a' : '#e87a5a'; og.font = 'bold 9px "Courier New", monospace'; og.textAlign = 'center'; og.fillText(kind, 0, 3); }
  og.restore();
}
// Minimap: each vehicle as a small oriented block in its side's colour (grey when knocked out).
export function drawVehiclesMinimap(mg, X, Y, t) {
  if (!M.platforms || !M.platforms.length) return;
  M.platforms.forEach((v, k) => {
    const p = poseAt(k, t); if (!p) return;
    const st = p[4], c = Math.cos(p[2]), s = -Math.sin(p[2]), x = X(p[0]), y = Y(p[1]);
    mg.save(); mg.translate(x, y); mg.transform(c, s, -s, c, 0, 0);
    mg.fillStyle = 'rgba(0,0,0,.7)'; mg.fillRect(-4.5, -3, 9, 6);
    mg.fillStyle = st ? 'rgba(120,114,104,1)' : rgb(SIDES[v.side % SIDES.length].marker); mg.fillRect(-3.5, -2, 7, 4);
    mg.restore();
  });
}

// ---------------------------------------------------------------------------------------------
// Picking: the vehicle under a screen point (its hull outline, or its symbol), or -1.
export function pickVehicle(px, py) {
  if (!M.platforms) return -1;
  let best = -1, bd = 1e9;
  M.platforms.forEach((v, k) => {
    const F = FR[k]; if (!F) return;
    const [x, y, hd] = F.pose, g = groundZ(x, y), c = Math.cos(hd), s = Math.sin(hd), L = F.S.L * F.sc / 2, W = F.S.W * F.sc / 2, zm = g + F.S.T * F.sc * 0.6;
    const P = [[L, W], [L, -W], [-L, -W], [-L, W]].map(([a, b]) => project(x + c * a - s * b, y + s * a + c * b, zm));
    let inside = false; for (let i = 0, j = 3; i < 4; j = i++) { const [xi, yi] = P[i], [xj, yj] = P[j]; if ((yi > py) !== (yj > py) && px < (xj - xi) * (py - yi) / (yj - yi) + xi) inside = !inside; }
    const [cx, cy] = project(x, y, zm), d = Math.hypot(px - cx, py - cy);
    if ((inside || d < 13) && d < bd) { bd = d; best = k; }
  });
  return best;
}

// ---------------------------------------------------------------------------------------------
// Inspector of vehicle k at time t: { key, title, kicker, html }.
const esc = s => String(s).replace(/[&<>]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' }[c]));
const ROLE = r => r.replace(/_/g, ' ').replace(/^./, c => c.toUpperCase());
const PART = n => n.replace(/_/g, ' ');
export function vehicleInspect(k, t) {
  const v = M.platforms[k], X = prep(), p = poseAt(k, t), st = statusAt(k, t), rec = recAt(k, t);
  const [s0, s1, fr] = sampleAt(M, t), ps = { ...PS };
  const pname = i => i >= 0 && M.persons[i] ? M.persons[i].name : '—';
  const STATUS = ['', ' · wounded', ' · down', ' · killed'];
  const crew = v.crew.map((c, si) => {
    const pid = rec.crew[si], orig = X.crew0[k][si], sl = (v.slots || [])[si];
    let where, who = pid;
    if (pid >= 0) where = rec.hatch[si] && sl && sl[4] > 0 ? 'head out' : rec.hatch[si] ? 'in, hatch open' : 'in';
    else if (orig >= 0) { who = orig; where = 'bailed out'; } else where = 'empty';
    let cond = '';
    if (who >= 0) { personAt(M, who, s0, s1, fr, ps); cond = STATUS[ps.status]; }
    return [ROLE(c[0]), who, where + cond, ps.status >= 2 && who >= 0 ? 'bad' : where === 'bailed out' ? 'warn' : ''];
  });
  const state = st.destroyed ? 'destroyed' : st.burning ? 'burning' : st.ko ? 'knocked out' : 'running';
  const flags = [st.mob && 'mobility kill', st.fire && 'firepower kill'].filter(Boolean).join(', ');
  const spd = speedAt(k, t);
  const task = taskAt(k, t), lastShot = X.shots[k].filter(s => s.t <= t).pop();
  const rows = [['Type', `${v.type} (${v.class.replace(/_/g, ' ')})`], ['Side', M.meta.sides?.[v.side] || SIDES[v.side % SIDES.length].name], ['State', state + (flags ? ' · ' + flags : '')],
    ...(task ? [['Task', task.why || '—'], ['Target', TGT(task)]] : []),
    ...(lastShot ? [['Last shot', `${fmtT(lastShot.t)} ${lastShot.round} at ${lastShot.tk ? TGT({ tk: lastShot.tk, tid: lastShot.tid, tx: lastShot.ax, ty: lastShot.ay }) : `${Math.round(lastShot.ax)}, ${Math.round(lastShot.ay)}`}`]] : []),
    ['Movement', spd > 0.3 ? `${spd.toFixed(1)} m/s` : 'halted'], ['Position', p ? `${p[0].toFixed(0)}, ${p[1].toFixed(0)} m` : '—']];
  // parts: tracks grouped, the rest one by one
  const parts = []; const trk = { O: 0, D: 0, X: 0 };
  v.components.forEach((c, j) => { const s = rec.comps[j] || 'O'; if (c[1] === 'Track') trk[s]++; else parts.push([PART(c[0]), s]); });
  if (trk.O + trk.D + trk.X) parts.push([`tracks (${trk.O + trk.D + trk.X} runs)`, trk.X ? 'X' : trk.D ? 'D' : 'O', trk.X ? `${trk.X} broken` : trk.D ? `${trk.D} damaged` : '']);
  const SC = { O: ['working', ''], D: ['damaged', 'warn'], X: ['destroyed', 'bad'] };
  const ammo = (v.mounts || []).map((m, j) => {
    const a = rec.ammo[j]; if (!a) return [m[0], '—'];
    if (m[3] === 'gun') return [m[0], (a[0] ? `in breech: ${a[0]}<br>` : '') + a[1].map(([r, n]) => `${esc(r)}: ${n}`).join('<br>')];
    return [m[0], `${a[2]} rds`];
  });
  const hits = (v.hits || []).filter(h => h[0] <= t);
  const vehOf = i => { for (const [kk, w] of M.platforms.entries()) if (X.crew0[kk].includes(i)) return w.name; return null; };
  const hitRows = hits.slice().reverse().map(h => {
    const res = hitResult(h), shooter = vehOf(h[1]), ang = h[13] !== undefined ? `${h[13]}°` : '';
    return `<div class="vhit ${res}"><div><span class="t">${fmtT(h[0])}</span> <b>${res.toUpperCase()}</b> · ${h[3].toLowerCase()} ${h[4].toLowerCase()} · ${h[6]} mm plate${ang ? ' at ' + ang : ''} · ${h[7]} mm vs ${h[8]} mm</div>` +
      `<div class="from">${esc(shooter ? `${shooter} (${pname(h[1])})` : pname(h[1]))} · ${esc(h[2])} · ${h[10]} m</div>` + (h[12] ? `<div class="fx">${esc(h[12])}</div>` : '') + '</div>';
  }).join('');
  const row = (a, b, cls = '') => `<div class="row"><span>${a}</span><span class="${cls}" style="text-align:right">${b}</span></div>`;
  const html = rows.map(r => row(r[0], esc(r[1]))).join('') +
    `<div class="sec">Crew</div>` + crew.map(([role, who, where, cls]) => `<div class="row"><span>${role}</span><span style="text-align:right">${who >= 0 ? `<a class="plink" data-p="${who}">${esc(pname(who))}</a>` : '—'} <i class="${cls}">${esc(where)}</i></span></div>`).join('') +
    `<div class="sec">Parts</div>` + parts.map(([n, s, note]) => row(esc(n), note || SC[s][0], SC[s][1])).join('') +
    (ammo.length ? `<div class="sec">Ammunition</div>` + ammo.map(([n, a]) => row(esc(n), a)).join('') : '') +
    `<div class="sec">Hits (${hits.length})</div>` + (hitRows || '<div class="row"><span>none yet</span></div>');
  const key = k + '|' + rec.t + '|' + (task ? task.t : '') + '|' + (lastShot ? lastShot.t : '') + '|' + hits.length + '|' + state + '|' + (spd > 0.3 ? Math.round(spd * 2) : 0) + '|' + (p ? Math.round(p[0] / 5) + ',' + Math.round(p[1] / 5) : '') + '|' + crew.map(c => c[2]).join();
  return { key, title: v.name, kicker: `Vehicle · #${k} · ${v.class.replace(/_/g, ' ')}`, html };
}
// Short text of a crewman's vehicle for his own inspector.
export function vehicleInfo(k, t) {
  const v = M.platforms[k], st = statusAt(k, t);
  const state = st.destroyed ? 'destroyed' : st.burning ? 'burning' : st.ko ? 'knocked out' : 'running';
  const hits = (v.hits || []).filter(h => h[0] <= t).length;
  return `<b>${esc(v.name)}</b> (${esc(v.type)}) — ${state}${st.mob ? ', immobilised' : ''}${st.fire ? ', gun out' : ''} · ${hits} hit${hits === 1 ? '' : 's'} · <a class="vlink" data-v="${k}">inspect vehicle</a>`;
}
export function vehiclePos(k, t) { const p = poseAt(k, t); return p ? [p[0], p[1]] : null; }
