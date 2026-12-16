// Towed anti-tank guns (replay `platforms[k]` of class `gun`, `platforms[k].gun`, `pgun`;
// docs/21-anti-tank-guns.md §8, render/SCHEMA.md).
//
// A gun is drawn as two parts. The upper carriage (shield, cradle and recuperators, breech, sight;
// the barrel is the vehicle's gun tube) turns with the barrel's line, which is `ptrack`'s heading.
// The lower carriage (axle, two wheels, the split trail legs with their spades) follows
// `trail_bearing` (the trail points along it, the barrel opposite), so a gun traversed within its
// arc shows the barrel off the trail's line. Modes: limbered, the legs closed together (lifted off
// the ground while the men push it); in action, spread and the spades down; emplacing and
// limbering, opening or closing over the drill's time. A dug-in gun sits `sink_m` down in its pit.
// The detachment are ordinary figures (they are never aboard), drawn by figures.js.
//
// Types by name: Pak 40 (spaced shield with its wavy top, double-baffle muzzle brake), 57 mm M1 /
// 6-pounder (flat shield, plain muzzle), 3-inch M5 (long barrel, big tyres, wide shield);
// anything else of class `gun` as a generic split-trail gun sized from its hull box and muzzle.
import { M } from './state.js';
import { clamp, lerp } from './math.js';
import { Rz, T, mul34 } from './mesh.js';

const P9 = [0.9, 0.9, 0.9], P8 = [0.78, 0.78, 0.78], P6 = [0.62, 0.62, 0.62];
const DARK = [0.06, 0.06, 0.055], RUB = [0.11, 0.105, 0.1], STEEL = [0.27, 0.26, 0.24];

const isGun = v => v && (v.class === 'gun' || !!v.gun);
// Dimensions by type (metres, hull frame: x forward along the barrel, origin at the top carriage's
// pivot on the ground). wheelR, axleY (half track), axleX; shield: half width, foot, top, x, lay
// back (rad), style; trail: leg length, spread (rad, each leg off the line in action); barrel:
// trunnion x, z, length from the trunnion, radius, brake.
const TYPES = {
  // a man-pack missile launcher: the open case as its base, the missile on a short rail (no wheels, trail or shield)
  rail: { rail: true, wheelR: 0.12, axleY: 0.2, axleX: 0, shield: { hw: 0.25, z0: 0.02, z1: 0.42, x: -0.45, lay: 0, style: 'flat' }, trail: { len: 0.01, spread: 0 }, barrel: { x: -0.3, z: 0.36, len: 0.86, r: 0.06, brake: '' } },
  pak40: { wheelR: 0.37, axleY: 0.8, axleX: -0.15, shield: { hw: 0.98, z0: 0.3, z1: 1.2, x: 0.3, lay: 0.35, style: 'pak' }, trail: { len: 3.1, spread: 0.5 }, barrel: { x: -0.55, z: 0.86, len: 3.65, r: 0.052, brake: 'double' } },
  m1_57: { wheelR: 0.4, axleY: 0.78, axleX: -0.1, shield: { hw: 0.9, z0: 0.35, z1: 1.25, x: 0.35, lay: 0.18, style: 'flat' }, trail: { len: 2.9, spread: 0.45 }, barrel: { x: -0.5, z: 0.9, len: 3.0, r: 0.045, brake: '' } },
  m5_3in: { wheelR: 0.48, axleY: 0.86, axleX: -0.2, shield: { hw: 1.05, z0: 0.4, z1: 1.35, x: 0.25, lay: 0.25, style: 'wings' }, trail: { len: 3.6, spread: 0.42 }, barrel: { x: -0.7, z: 1.0, len: 4.2, r: 0.055, brake: 'thread' } },
};
function gunType(v) {
  const t = `${v.type} ${v.name}`.toLowerCase();
  if (/malyutka|sagger|9k11|man-pack/.test(t)) return 'rail'; // a guided missile on its launch rail (docs/66)
  if (/pak ?40|7[.,]5 ?cm/.test(t)) return 'pak40';
  if (/57|6[ -]?(pdr|pounder)/.test(t)) return 'm1_57';
  if (/3[ -]?(in|inch)|m5\b|\bm5/.test(t)) return 'm5_3in';
  return 'generic';
}
function dims(v) {
  const key = gunType(v); if (TYPES[key]) return { key, ...TYPES[key] };
  // generic: from the hull box (shield, cradle and top carriage) and the gun mount's muzzle
  const hw = v.hull.width_m / 2, top = v.hull.clearance_m + v.hull.height_m;
  const mz = ((v.mounts || []).find(m => m[3] === 'gun') || [0, 0, [3, 0, top * 0.75]])[2];
  return { key, wheelR: 0.4, axleY: hw * 0.8, axleX: -0.15, shield: { hw: hw * 0.95, z0: v.hull.clearance_m + 0.05, z1: top, x: v.hull.length_m * 0.3, lay: 0.25, style: 'flat' }, trail: { len: 3.2, spread: 0.45 }, barrel: { x: -0.5, z: top * 0.72, len: Math.max(2, mz[0] + 0.5), r: 0.05, brake: '' } };
}

// Upper carriage into the hull MeshBuilder H (painted, mat 0). Returns models.js's info record.
function buildGunModel(H, v) {
  const D = dims(v), S = D.shield, B = D.barrel;
  if (D.rail) { // the case laid open, its lid standing behind, the rail on a post; the gun tube is the missile
    H.mat(0); H.box(-0.45, 0.15, -0.25, 0.25, 0, 0.1, P8, 0.01); H.box(-0.48, -0.44, -0.25, 0.25, 0.1, 0.42, P9, 0.01);
    H.mat(1); H.tube([-0.1, 0, 0.1], [-0.1, 0, 0.3], 0.02, 0.02, 6, STEEL); H.tube([B.x - 0.05, 0, B.z - 0.08], [B.x + B.len, 0, B.z - 0.08], 0.018, 0.018, 6, STEEL);
    return { gunAt: [B.x, 0, B.z], gun: { len: B.len, r: B.r, brake: B.brake }, hz: {}, hullZ: S.z1, casemate: true, atgun: D };
  }
  H.mat(0);
  // top carriage: a saddle on the pivot, the cradle on its trunnions
  H.box(-0.55, 0.25, -0.32, 0.32, D.wheelR - 0.05, D.wheelR + 0.12, P8, 0.03);
  for (const sd of [1, -1]) H.box(-0.5, 0.0, sd * 0.2 - 0.04, sd * 0.2 + 0.04, D.wheelR + 0.1, B.z + 0.05, P8, 0.015);
  H.box(B.x - 0.05, B.x + 1.25, -0.13, 0.13, B.z - 0.2, B.z - 0.06, P9, 0.02); // cradle under the barrel
  H.mat(1); H.tube([B.x + 0.15, 0, B.z - 0.15], [B.x + 1.3, 0, B.z - 0.15], 0.07, 0.065, 10, STEEL); // recoil cylinder
  if (D.key !== 'm1_57') H.tube([B.x + 0.15, 0, B.z + 0.13], [B.x + 1.05, 0, B.z + 0.13], 0.055, 0.05, 10, STEEL); // recuperator over
  // breech ring and block behind the trunnions
  H.mat(1); H.box(B.x - 0.42, B.x - 0.02, -0.13, 0.13, B.z - 0.13, B.z + 0.13, STEEL, 0.02);
  H.mat(0); H.box(B.x - 0.55, B.x - 0.4, -0.06, 0.06, B.z - 0.18, B.z - 0.05, P8, 0.01); // breech guard
  // sight on the left, elevating and traversing handwheels
  H.mat(1); H.tube([B.x - 0.05, 0.22, B.z + 0.12], [B.x + 0.3, 0.22, B.z + 0.12], 0.03, 0.03, 8, DARK);
  for (const [y, x] of [[0.3, B.x + 0.05], [-0.3, B.x + 0.2]]) { H.push(T(x, y, B.z - 0.2)); H.lathe(0, 0, [[0.11, -0.01], [0.11, 0.01]], 12, STEEL); H.pop(); }
  // shield: laid back, the barrel through its port
  H.mat(0);
  const lay = S.lay, ht = S.z1 - S.z0, back = Math.tan(lay) * ht;
  const plate = (dx, hw, z0, z1, wavy) => {
    const x0 = S.x + dx, x1 = S.x + dx - back * (z1 - z0) / ht, th = 0.012;
    const n = wavy ? 10 : 2, P = [];
    for (let i = 0; i <= n; i++) { const y = -hw + 2 * hw * i / n; let z = z1; if (wavy) z = z1 - (Math.abs(y) > hw * 0.55 ? 0.08 : 0) - 0.025 * (i % 2); P.push([y, z]); }
    for (let i = 0; i < n; i++) { // front face strip by strip (each strip a quad up to the top edge)
      const [ya, za] = P[i], [yb, zb] = P[i + 1], xa = lerp(x0, x1, (za - z0) / (z1 - z0)), xb = lerp(x0, x1, (zb - z0) / (z1 - z0));
      const port = Math.abs((ya + yb) / 2) < 0.14;
      if (port) { // the barrel's port: plate below and above the opening
        const zl = B.z - 0.16, zh = B.z + 0.16, xl = lerp(x0, x1, (zl - z0) / (z1 - z0)), xh = lerp(x0, x1, (zh - z0) / (z1 - z0));
        H.quad([x0, yb, z0], [x0, ya, z0], [xl, ya, zl], [xl, yb, zl], P9); H.quad([x0 - th, ya, z0], [x0 - th, yb, z0], [xl - th, yb, zl], [xl - th, ya, zl], P8);
        H.quad([xh, yb, zh], [xh, ya, zh], [xa, ya, za], [xb, yb, zb], P9); H.quad([xh - th, ya, zh], [xh - th, yb, zh], [xb - th, yb, zb], [xa - th, ya, za], P8);
        continue;
      }
      H.quad([x0, yb, z0], [x0, ya, z0], [xa, ya, za], [xb, yb, zb], P9);
      H.quad([x0 - th, ya, z0], [x0 - th, yb, z0], [xb - th, yb, zb], [xa - th, ya, za], P8);
      H.quad([xa, ya, za], [xa - th, ya, za], [xb - th, yb, zb], [xb, yb, zb], P8); // top edge
    }
    for (const [y, sgn] of [[-hw, -1], [hw, 1]]) { const zt = P[sgn < 0 ? 0 : n][1], xt = lerp(x0, x1, (zt - z0) / (z1 - z0)); H.quad([x0, y, z0], [x0 - th, y, z0], [xt - th, y, zt], [xt, y, zt], P8); }
  };
  if (S.style === 'pak') { plate(0, S.hw, S.z0, S.z1, true); plate(-0.07, S.hw * 0.97, S.z0 + 0.02, S.z1 - 0.03, false); }
  else plate(0, S.hw, S.z0, S.z1, false);
  if (S.style === 'wings') for (const sd of [1, -1]) { // side wings folded back
    H.push(mul34(T(S.x - 0.02, sd * S.hw, S.z0), Rz(sd * 0.55))); H.box(-0.5, 0, sd > 0 ? 0 : -0.012, sd > 0 ? 0.012 : 0, 0, ht * 0.85, P8, 0.004); H.pop();
  }
  // shield struts to the top carriage
  H.mat(1); for (const sd of [1, -1]) H.tube([S.x - 0.08, sd * S.hw * 0.6, S.z0 + 0.25], [-0.2, sd * 0.3, D.wheelR + 0.1], 0.025, 0.025, 6, STEEL);
  const gun = { len: B.len - 0.15, r: B.r, brake: B.brake };
  return { gunAt: [B.x + 0.15, 0, B.z], gun, hz: {}, hullZ: S.z1, casemate: true, atgun: D };
}

// The gun's record at t (`pgun`: the last row at or before t) and when its mode began.
let PG = { src: null, rows: [] };
function rows(k) {
  if (PG.src !== M) {
    PG = { src: M, rows: (M.platforms || []).map(() => []) };
    for (const r of M.pgunRaw || []) { const [t, k2, mode, trail, dug, sink, serving, fired, pushing, slew] = r; const L = PG.rows[k2]; if (L) L.push({ t, mode, trail, dug: !!dug, sink: sink || 0, serving: serving || [], fired: fired ?? -1, pushing: !!pushing, slew: slew ?? null }); }
    for (const L of PG.rows) { let m = -1, t0 = 0; for (const r of L) { if (r.mode !== m) { m = r.mode; t0 = r.t; } r.since = t0; } }
  }
  return PG.rows[k] || [];
}
function gunAt(k, t) {
  const L = rows(k); let lo = 0, hi = L.length; while (lo < hi) { const m = (lo + hi) >> 1; if (L[m].t <= t) lo = m + 1; else hi = m; }
  return lo ? L[lo - 1] : null;
}
const MODE = ['limbered', 'coming into action', 'in action', 'limbering up'];
// Opening of the trail at t: 0 closed, 1 spread. Emplacing and limbering take the type's drill time
// (docs/21 §2: 60 s Pak 40, 45 s 57 mm, 90 s 3-inch) scaled by men at their posts; the record does
// not carry the clock, so the drawing runs over that nominal time from the mode's start.
const DRILL_S = { pak40: 60, m1_57: 45, m5_3in: 90, generic: 60 };
function openAt(k, D, r, t) {
  if (!r) return 1; // no records (older file): in action
  const dur = DRILL_S[D.key] * clamp((M.platforms[k].gun?.crew_full || 6) / Math.max(2, r.serving.length || 6), 1, 3);
  const f = clamp((t - r.since) / dur, 0, 1);
  return r.mode === 2 ? 1 : r.mode === 1 ? f : r.mode === 3 ? 1 - f : 0;
}

// Lower carriage into mb (world frame: H the gun's hull matrix, 3x4 row-major), per frame.
// pose: [x, y, heading, ...]; col: paint colour (0-1); returns the depth it sits in its pit.
function drawCarriage(mb, H, k, v, D, pose, t, col) {
  const r = gunAt(k, t); if (D.rail) return r ? r.sink : 0; // a launch rail has no lower carriage
  const open = openAt(k, D, r, t), hd = pose[2];
  const trail = r && Number.isFinite(r.trail) ? r.trail : hd + Math.PI;
  let rel = trail + Math.PI - hd; rel = Math.atan2(Math.sin(rel), Math.cos(rel));
  mb.set(mul34(H, Rz(rel)));
  const R = D.wheelR, ax = D.axleX, ay = D.axleY, paint = col, dk = col.map(q => q * 0.8);
  mb.mat(9);
  mb.tube([ax, -ay + 0.12, R], [ax, ay - 0.12, R], 0.06, 0.06, 8, dk); // axle
  for (const sd of [1, -1]) { // wheels: tyre and a pressed disc with a hub
    mb.mat(2); mb.lathe(ax, R, [[R * 0.78, sd * (ay - 0.09)], [R, sd * (ay - 0.08)], [R, sd * (ay + 0.08)], [R * 0.78, sd * (ay + 0.09)]], 16, RUB);
    mb.mat(9); mb.lathe(ax, R, [[R * 0.79, sd * (ay + 0.07)], [R * 0.5, sd * (ay + 0.1)], [R * 0.2, sd * (ay + 0.12)], [0.001, sd * (ay + 0.14)]], 14, paint);
    mb.lathe(ax, R, [[R * 0.79, sd * (ay - 0.07)], [0.001, sd * (ay - 0.08)]], 12, dk);
  }
  // trail legs from the axle back; spread when open; lifted at the end while pushed limbered
  const sp = D.trail.spread * open, Ltr = D.trail.len, lift = r && r.pushing && open < 0.05 ? 0.55 : open < 0.05 ? 0.18 : 0;
  for (const sd of [1, -1]) {
    const a = Math.PI + sd * sp, y0 = sd * 0.22 * (0.4 + 0.6 * open);
    const ex = ax + Math.cos(a) * Ltr, ey = y0 + Math.sin(a) * Ltr * (open < 0.05 ? 0 : 1) + (open < 0.05 ? sd * 0.08 : 0), ez = 0.12 + lift;
    mb.mat(9);
    // a box-section leg tapering toward the spade
    const dx = ex - ax, dy = ey - y0, dz = ez - (R - 0.02), L = Math.hypot(dx, dy, dz), ux = dx / L, uy = dy / L, uz = dz / L;
    const nx = -uy, ny = ux, w0 = 0.09, w1 = 0.06, h0 = 0.16, h1 = 0.1;
    const c = (s, w, h, q) => [ax + ux * L * s + nx * w * q[0], y0 + uy * L * s + ny * w * q[0], R - 0.02 + uz * L * s + h * q[1]];
    const Q = [[-1, -1], [1, -1], [1, 1], [-1, 1]];
    for (let i = 0; i < 4; i++) { const j = (i + 1) % 4; mb.quad(c(0, w0, h0, Q[i]), c(0, w0, h0, Q[j]), c(1, w1, h1, Q[j]), c(1, w1, h1, Q[i]), paint); }
    mb.quad(c(1, w1, h1, Q[0]), c(1, w1, h1, Q[1]), c(1, w1, h1, Q[2]), c(1, w1, h1, Q[3]), dk);
    // spade at the end: a plate across the leg, down into the ground in action
    const sx = ex - ux * 0.2, sy = ey - uy * 0.2, down = open > 0.95 ? 0.22 : 0.02, sw = 0.16, lean = 0.08;
    const s0 = [sx + nx * sw, sy + ny * sw, ez - down], s1 = [sx - nx * sw, sy - ny * sw, ez - down], s2 = [sx - nx * sw + ux * lean, sy - ny * sw + uy * lean, ez + 0.08], s3 = [sx + nx * sw + ux * lean, sy + ny * sw + uy * lean, ez + 0.08];
    mb.mat(1); mb.quad(s0, s1, s2, s3, STEEL); mb.quad(s1, s0, s3, s2, STEEL);
    if (open < 0.05 && sd > 0) { // limbered: the lunette (towing eye) where the legs meet
      mb.mat(1); mb.tube([ex - 0.05, 0, ez + 0.02], [ex - 0.25, 0, ez + 0.02], 0.05, 0.04, 8, DARK);
    }
  }
  return r ? r.sink : 0;
}

// Inspector rows for a gun at t.
function gunRows(k, t) {
  const r = gunAt(k, t), g = M.platforms[k].gun; if (!r && !g) return [];
  const out = [];
  if (r) {
    out.push(['Gun', (MODE[r.mode] || `mode ${r.mode}`) + (r.pushing ? ', being pushed' : '') + (r.dug ? ', dug in' : '')]);
    out.push(['Serving', `${r.serving.length}${g ? ` of ${g.crew_full}` : ''}`]);
    if (r.slew !== null && r.slew !== undefined) out.push(['Trail', 'being swung']);
    if (r.fired >= 0) out.push(['Last round', `${(t - r.fired).toFixed(0)} s ago`]);
  }
  if (g) out.push(['Arc', `±${Math.round(g.arc_deg)}° of the trail`]);
  return out;
}
const gunMode = (k, t) => { const r = gunAt(k, t); return r ? r.mode : 2; };

export { MODE, buildGunModel, dims as gunDims, drawCarriage, gunAt, gunMode, gunRows, isGun };
