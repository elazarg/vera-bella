// Figures: men as low-poly 3D figures close up (instanced; the sprites and dots stay as the far
// levels of detail, frame.js chooses by size on screen).
//
// A figure is one mesh per uniform × weapon ("slot"), every vertex tied to a body segment between
// two joints (figVS): [t along the segment, s metres beyond it, u, w metres across it]. Each frame
// the joints of every man drawn in 3D go into a float texture (26 texels a man: 23 joints, his
// place and facing, scale, tint, seed and which optional parts show), and each slot is one
// instanced draw. Joints come from sprites.js pose() (the same poses as the sprites): walk, run
// and crawl at a continuous phase of the gait, with timed blends between actions and levels.
import { cam, pixelsPerMetre } from './camera.js';
import { TUNE } from './config.js';
import { fatigues, fieldHelmet, head, webbing } from './field-kit.js';
import { cargo, dutyBag, wallet } from './duty-kit.js';
import { blendPose, hinge } from './motion.js';
import { J, braceArms, courseAngle, groundKnee, groundPose, pivotPose, postureChange, posturePath, steerStride, turnPlan } from './locomotion.js';
import { M, TER, playing, speed } from './state.js';
import { GAITS, gaitPhase, pose } from './sprites.js';
import { gl } from './gl.js';
import { clamp, h2, smooth } from './math.js';

// Joints (indices into the texture row)
const NJ = 23, TEX_W = 26;
// Optional parts (bit = group): 1 weapon, 2 bipod, 3 grenade in hand, 4 field
// dressing, 5 pack, 6 bayonet. Groups 7 and 8 belong to duty-kit.js.
const G_WPN = 1, G_BIPOD = 2, G_NADE = 3, G_DRESS = 4, G_PACK = 5, G_BAY = 6;
const FSTRIDE = 14; // a_loc 4, a_n 3, a_c 3, a_m 4

// ---------------------------------------------------------------------------------------------
// Mesh of one slot. Parts are built in the segment frame (axial, u = e1 lateral, w = e2) at a
// nominal segment length, normals averaged over each part's grid.
class FigBuilder {
  constructor(close) { this.v = []; this.close = close; }
  // Rings along segment (ja -> jb): [t, s, ru, rw, cu, cw, col?, tilt?]; n sides; Lnom: nominal length.
  // tilt lowers the ring at the back (+w) and raises it at the front (helmet skirts).
  tube(ja, jb, Lnom, rings, n, col, mat, grp = 0, { phase = 0, fold = 0 } = {}) {
    if (this.close && grp !== G_WPN && n>=6) n = Math.max(n, mat === 8 ? 16 : 14);
    const R = rings.map(([t, s, ru, rw, cu = 0, cw = 0, c = null, tilt = 0],j) => Array.from({ length: n }, (_, i) => {
      const a = (i / n + phase) * 2 * Math.PI, ca = Math.cos(a), sa = Math.sin(a);
      const r = 1+fold*(Math.sin(5*a+j*.53+ja)+.48*Math.cos(a*3-j*.76));
      const offset = s-tilt*sa+fold*.115*Math.cos(2*a+.74*j);
      return { t, s:offset, u:cu+ru*ca*r, w:cw+rw*sa*r, ax:t*Lnom+offset, col:c||col };
    }));
    this.grid(R, ja, jb, mat, grp);
  }
  grid(R, ja, jb, mat, grp) {
    const nr = R.length, nc = R[0].length, N = R.map(r => r.map(() => [0, 0, 0]));
    const P = q => [q.ax, q.u, q.w];
    const cr = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    const sb = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    const quads = [];
    for (let r = 0; r + 1 < nr; r++) for (let i = 0; i < (nc === 2 ? 1 : nc); i++) {
      // A strap is an open ribbon. Closing it again reversed its triangles
      // and cancelled the accumulated normals, leaving a black strip.
      const j = (i + 1) % nc, a = P(R[r][i]), b = P(R[r][j]), c = P(R[r + 1][j]), d = P(R[r + 1][i]);
      const nn = cr(sb(c, a), sb(d, b)); quads.push([r, i, j]);
      for (const [rr, ii] of [[r, i], [r, j], [r + 1, j], [r + 1, i]]) { const q = N[rr][ii]; q[0] += nn[0]; q[1] += nn[1]; q[2] += nn[2]; }
    }
    // orientation: normals away from the axis (flip all if most point inward)
    let sgn = 0; for (let r = 0; r < nr; r++) for (let i = 0; i < nc; i++) { const q = R[r][i], nn = N[r][i]; sgn += nn[1] * q.u + nn[2] * q.w; }
    const f = sgn < 0 ? -1 : 1;
    const V = (q, nn) => { const l = Math.hypot(...nn) || 1; this.v.push(q.t, q.s, q.u, q.w, f * nn[0] / l, f * nn[1] / l, f * nn[2] / l, q.col[0], q.col[1], q.col[2], mat, ja, jb, grp); };
    const same = (p, q) => p.ax === q.ax && p.u === q.u && p.w === q.w;
    for (const [r, i, j] of quads) { // skip the zero-area halves where a ring closes to a point
      const a = R[r][i], b = R[r][j], c = R[r + 1][j], d = R[r + 1][i];
      if (!same(a, b) && !same(b, c)) { V(a, N[r][i]); V(b, N[r][j]); V(c, N[r + 1][j]); }
      if (!same(c, d) && !same(d, a)) { V(a, N[r][i]); V(c, N[r + 1][j]); V(d, N[r + 1][i]); }
    }
  }
  // A box in a segment frame: axial a0..a1 (as [t, s] pairs), u0..u1, w0..w1; flat faces.
  box(ja, jb, Lnom, [t0, s0], [t1, s1], u0, u1, w0, w1, col, mat, grp = 0) {
    const C = (ia, iu, iw) => ({ t: ia ? t1 : t0, s: ia ? s1 : s0, u: iu ? u1 : u0, w: iw ? w1 : w0 });
    const F = [[[0, 0, 0], [0, 1, 0], [0, 1, 1], [0, 0, 1], [-1, 0, 0]], [[1, 0, 0], [1, 0, 1], [1, 1, 1], [1, 1, 0], [1, 0, 0]],
      [[0, 0, 0], [0, 0, 1], [1, 0, 1], [1, 0, 0], [0, -1, 0]], [[0, 1, 0], [1, 1, 0], [1, 1, 1], [0, 1, 1], [0, 1, 0]],
      [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, -1]], [[0, 0, 1], [0, 1, 1], [1, 1, 1], [1, 0, 1], [0, 0, 1]]];
    for (const [a, b, c, d, n] of F) for (const k of [a, b, c, a, c, d]) { const q = C(...k); this.v.push(q.t, q.s, q.u, q.w, n[0], n[1], n[2], col[0], col[1], col[2], mat, ja, jb, grp); }
  }
  data() { return new Float32Array(this.v); }
}
const c255 = c => c.map(v => Math.pow(v / 255, 1.0)); // sRGB 0-255 to the shader's 0-1
const shade = (c, k) => c.map(v => v * k);

// Torso profile (pelvis -> chest): [t, s, ru, rw, cw]
const TORSO = [[0, -0.12, 0.0, 0.0, 0.0], [0, -0.1, 0.12, 0.08, 0.01], [0, -0.05, 0.16, 0.105, 0.015], [0, 0.04, 0.165, 0.11, 0.01], [0.45, 0, 0.15, 0.1, 0], [0.8, 0, 0.175, 0.112, 0], [1, 0, 0.185, 0.108, 0.005], [1, 0.05, 0.165, 0.095, 0.01], [1, 0.09, 0.08, 0.06, 0.005]];
const torsoAt = t => { for (let i = 3; i + 1 < TORSO.length; i++) { const a = TORSO[i], b = TORSO[i + 1]; if (t <= b[0] || i + 2 === TORSO.length) { const f = clamp((t - a[0]) / Math.max(1e-6, b[0] - a[0]), 0, 1); return [a[2] + (b[2] - a[2]) * f, a[3] + (b[3] - a[3]) * f]; } } return [0.16, 0.1]; };

// S: side style (config.js sideStyles: jacket, trousers, lower, boots, helmet, helm, kit, pack, cross,
// cuff, plume, roll, skin, shield), W: weapon {kind, len, bay, carry}, era: 'classical' | 'napoleonic' |
// '1916' | '1944'. Classical (hoplites): a spear for the long arm, a round shield on the left side
// before the body (S.shield, its face colour; bronze rim), a bronze helmet (helm 'corinthian'), bare
// thighs (trousers in skin colour) and greaves (lower); no pack or crossbelts.
function buildFigure(S, W, era, crew = false, close = false) {
  const B = new FigBuilder(close);
  const jac = c255(S.jacket), tro = c255(S.trousers), low = c255(S.lower || S.trousers), boot = c255(S.boots), skin = c255(S.skin || [196, 152, 120]);
  const kit = c255(S.kit), pack = c255(S.pack || S.kit), helm = c255(S.helmet), steel = [0.13, 0.13, 0.14], wood = c255(S.stock || [112, 74, 44]);
  const hop = era === 'classical', napo = era === 'napoleonic', ger = S.helm === 'm35' || S.helm === 'stahl', us = S.helm === 'm1' && !napo;
  // a pack's look (js/look.js): plate armour is steel from head to foot (material 1), a shield of
  // its own shape, a spear, pole or bow (W.arm)
  const cm = S.armour === 'plate' ? 1 : 7, spear = W.kind === 0 && (hop || W.arm === 'long' || W.arm === 'shield');
  const uniform = close && !crew && !hop && !napo && cm === 7 && !S.shield;
  const pk = crew || hop || S.noPack || S.armour === 'plate' || S.shield ? -1 : G_PACK;
  if (uniform) {
    fatigues(B,J,{jac,tro,boot,low,ger,us,cm});
    webbing(B,J,{jac,kit,pack,ger,us,pk});
  } else {
  // torso: trousers at the seat, jacket above; collar
  B.tube(J.pelvis, J.chest, 0.5, TORSO.map(([t, s, ru, rw, cw], i) => [t, s, ru, rw, 0, cw, i < 3 ? tro : jac]), 9, jac, cm);
  if (napo) B.tube(J.pelvis, J.chest, 0.5, [[0, -0.2, 0.13, 0.03, 0, 0.09], [0, -0.04, 0.15, 0.04, 0, 0.1], [0.3, 0, 0.15, 0.04, 0, 0.1]], 6, shade(jac, 0.9), 7); // coat tails
  // belt (or crossbelts) and kit
  const belt = (t0, t1, grow, col) => { const [r0, w0] = torsoAt(t0), [r1, w1] = torsoAt(t1); B.tube(J.pelvis, J.chest, 0.5, [[t0, 0, r0 + grow, w0 + grow], [t1, 0, r1 + grow, w1 + grow]], 10, col, 9); };
  const strap = (pts, wd, col, grp = 0) => { // a strap over the torso surface: pts [t, s, angle] (angle 0 = left, -pi/2 front, +pi/2 back)
    const R = [[], []];
    for (const [t, s, a] of pts) { const [ru, rw] = torsoAt(t), g = 0.012; for (const [k, off] of [[0, -wd / 2], [1, wd / 2]]) { const aa = a + off / Math.max(0.08, (ru + rw) / 2); R[k].push({ t, s, u: (ru + g) * Math.cos(aa), w: (rw + g) * Math.sin(aa), ax: t * 0.5 + s, col }); } }
    B.grid(R[0].map((_, i) => [R[0][i], R[1][i]]), J.pelvis, J.chest, 9, grp);
  };
  if (napo && S.cross) { // crossbelts, shoulder to the opposite hip, front and back
    const cr = c255(S.cross);
    for (const sd of [1, -1]) { strap([[1.0, 0.06, sd * 0.5], [0.75, 0, -Math.PI / 2 + sd * 0.55], [0.4, 0, -Math.PI / 2 - sd * 0.15], [0.1, 0, -sd * 0.6 - Math.PI / 2 - sd * 0.6]], 0.055, cr); strap([[1.0, 0.06, sd * 0.5], [0.7, 0, Math.PI / 2 - sd * 0.5], [0.3, 0, Math.PI / 2 + sd * 0.25]], 0.055, cr); }
    B.box(J.pelvis, J.chest, 0.5, [0.55, -0.03], [0.55, 0.03], -0.03, 0.03, -0.135, -0.125, [0.8, 0.68, 0.36], 9); // belt plate
  } else {
    belt(0.06, 0.16, us ? 0.022 : 0.012, us ? kit : shade(kit, 0.8));
    if (ger) for (const sd of [1, -1]) B.box(J.pelvis, J.chest, 0.5, [0.08, 0], [0.24, 0], sd * 0.04, sd * 0.13, -0.125, -0.085, shade(kit, 0.9), 9); // ammo pouches
    if (!napo && !hop) for (const sd of [1, -1]) { strap([[0.12, 0, -Math.PI / 2 + sd * 0.55], [0.75, 0, -Math.PI / 2 + sd * 0.75], [1.0, 0.07, sd * 1.2], [0.85, 0.02, Math.PI / 2 - sd * 0.5], [0.3, 0, Math.PI / 2 - sd * 0.3]], 0.04, shade(kit, 0.85)); }
  }
  // pack, rolls, canteen, gas-mask can
  if (pk > 0) {
    if (napo) {
      B.box(J.pelvis, J.chest, 0.5, [0.42, 0], [0.98, 0], -0.17, 0.17, 0.1, 0.24, pack, 6, G_PACK);
      if (S.roll) B.tube(J.pelvis, J.chest, 0.5, [[1, 0.03, 0.05, 0.05, -0.19, 0.2], [1, 0.03, 0.065, 0.065, -0.16, 0.2], [1, 0.03, 0.065, 0.065, 0.16, 0.2], [1, 0.03, 0.05, 0.05, 0.19, 0.2]].map(r => r), 6, c255(S.roll), 6, G_PACK);
      B.box(J.pelvis, J.chest, 0.5, [0.05, 0], [0.3, 0], -0.12, 0.08, 0.1, 0.17, [0.06, 0.055, 0.05], 9, G_PACK); // cartridge box
    } else {
      B.box(J.pelvis, J.chest, 0.5, [0.5, 0], [0.92, 0], -0.12, 0.12, 0.09, 0.19, pack, 6, G_PACK);
      if (ger) { B.tube(J.pelvis, J.chest, 0.5, [[0.05, 0, 0, 0, -0.08, 0.15], [0.07, 0, 0.055, 0.055, -0.08, 0.15], [0.5, 0, 0.055, 0.055, -0.08, 0.15], [0.52, 0, 0, 0, -0.08, 0.15]], 8, [0.3, 0.33, 0.28], 9, G_PACK); B.box(J.pelvis, J.chest, 0.5, [0.0, 0], [0.25, 0], 0.06, 0.17, 0.06, 0.16, shade(pack, 0.85), 6, G_PACK); }
      else { B.box(J.pelvis, J.chest, 0.5, [0.15, 0], [0.48, 0], -0.06, 0.06, 0.1, 0.15, [0.25, 0.22, 0.15], 1, G_PACK); B.tube(J.pelvis, J.chest, 0.5, [[0.02, 0, 0, 0, -0.13, 0.08], [0.04, 0, 0.045, 0.035, -0.13, 0.08], [0.3, 0, 0.045, 0.035, -0.13, 0.08], [0.32, 0, 0, 0, -0.13, 0.08]], 6, [0.35, 0.36, 0.25], 6, G_PACK); }
    }
  }
  }
  if (close) head(B,J,skin,us||ger);
  else {
  // head, neck and headgear (segment head -> crown, 0.12 m; e2 points to the back of the head)
  B.tube(J.head, J.crown, 0.12, [[0, -0.2, 0.05, 0.05, 0, 0.01], [0, -0.07, 0.05, 0.05, 0, 0.01]], 6, skin, 8);
  B.tube(J.head, J.crown, 0.12, [[0, -0.115, 0, 0, 0, -0.005], [0, -0.1, 0.055, 0.06, 0, -0.005], [0, -0.04, 0.08, 0.095, 0, 0.0], [0, 0.04, 0.08, 0.095, 0, 0.008], [0, 0.11, 0, 0, 0, 0.01]], 7, skin, 8);
  B.box(J.head, J.crown, 0.12, [0, -0.04], [0, 0.0], -0.012, 0.012, -0.112, -0.09, shade(skin, 0.95), 8); // nose
  }
  const H = S.helm;
  if (uniform && (us || H === 'm35')) fieldHelmet(B,J,helm,us);
  else if (H === 'bare' && !crew) { /* bare head */ }
  else if (!crew && (H === 'hood' || H === 'fur')) { // a cloth hood over head and neck, or a fur cap
    if (H === 'hood') B.tube(J.head, J.crown, 0.12, [[0, -0.16, 0.0, 0.0, 0, 0.02], [0, -0.15, 0.08, 0.085, 0, 0.02], [0, -0.04, 0.11, 0.115, 0, 0.012], [0, 0.06, 0.105, 0.11, 0, 0.01], [0, 0.13, 0.06, 0.065], [0, 0.15, 0, 0]], 10, helm, 7);
    else B.tube(J.head, J.crown, 0.12, [[0, 0.0, 0.0, 0.0], [0, 0.0, 0.11, 0.12], [0, 0.13, 0.115, 0.125], [0, 0.15, 0.09, 0.1], [0, 0.16, 0, 0]], 10, helm, 7);
  } else if (!crew && H === 'bascinet') { // a pointed steel skull down over the ears and nape
    B.tube(J.head, J.crown, 0.12, [[0, -0.13, 0.0, 0.0, 0, 0.03], [0, -0.12, 0.1, 0.11, 0, 0.03], [0, 0.0, 0.11, 0.12, 0, 0.01], [0, 0.09, 0.09, 0.1, 0, -0.005], [0, 0.17, 0.035, 0.04, 0, -0.02], [0, 0.22, 0, 0, 0, -0.03]], 10, helm, 1);
  } else if (!crew && (H === 'kettle' || H === 'pith')) { // a wide-brimmed iron hat; the foreign-service helmet (brim front and back)
    const k = H === 'kettle';
    B.tube(J.head, J.crown, 0.12, [[0, 0.0, k ? 0.22 : 0.16, k ? 0.21 : 0.19, 0, k ? 0 : 0.01], [0, 0.015, k ? 0.2 : 0.15, k ? 0.19 : 0.18], [0, 0.03, 0.12, 0.13], [0, k ? 0.1 : 0.12, 0.105, 0.115], [0, k ? 0.14 : 0.18, 0.05, 0.055], [0, k ? 0.15 : 0.19, 0, 0]], 10, helm, k ? 1 : 7);
  } else if (crew) {
    if (H === 'm1' || us) B.tube(J.head, J.crown, 0.12, [[0, -0.07, 0.09, 0.105, 0, 0.0], [0, -0.0, 0.1, 0.115], [0, 0.07, 0.085, 0.1], [0, 0.11, 0.05, 0.06], [0, 0.13, 0, 0]], 8, helm, 9); // tanker's helmet
    else B.tube(J.head, J.crown, 0.12, [[0, 0.03, 0.095, 0.11, 0, 0.0], [0, 0.07, 0.1, 0.115], [0, 0.11, 0.08, 0.1, 0, 0.0, null, 0.02], [0, 0.12, 0, 0]], 8, helm, 7); // side cap
  } else if (H === 'corinthian') { // bronze helmet to the chin, cheek pieces, a crest front to back
    B.tube(J.head, J.crown, 0.12, [[0, -0.2, 0, 0], [0, -0.19, 0.09, 0.1], [0, -0.08, 0.098, 0.108], [0, 0.03, 0.1, 0.11], [0, 0.1, 0.085, 0.095], [0, 0.15, 0, 0]], 10, helm, 9);
    if (S.plume) B.box(J.head, J.crown, 0.12, [0, 0.13], [0, 0.26], -0.015, 0.015, -0.1, 0.16, c255(S.plume), 7);
  } else if (H === 'shako') {
    B.tube(J.head, J.crown, 0.12, [[0, 0.02, 0.0, 0.0], [0, 0.02, 0.1, 0.11], [0, 0.27, 0.12, 0.13], [0, 0.27, 0, 0]], 10, helm, 9);
    B.box(J.head, J.crown, 0.12, [0, 0.02], [0, 0.04], -0.09, 0.09, -0.19, -0.05, shade(helm, 0.8), 9); // peak
    B.box(J.head, J.crown, 0.12, [0, 0.11], [0, 0.2], -0.045, 0.045, -0.128, -0.118, [0.78, 0.66, 0.34], 9); // plate
    if (S.plume) B.tube(J.head, J.crown, 0.12, [[0, 0.24, 0, 0, 0, -0.07], [0, 0.26, 0.025, 0.025, 0, -0.07], [0, 0.38, 0.03, 0.03, 0, -0.07], [0, 0.42, 0, 0, 0, -0.07]], 6, c255(S.plume), 7);
    B.tube(J.head, J.crown, 0.12, [[0, 0.255, 0.123, 0.133], [0, 0.275, 0.123, 0.133]], 10, shade(helm, 1.25), 9); // top band
  } else if (H === 'cap') {
    B.tube(J.head, J.crown, 0.12, [[0, 0.0, 0.095, 0.11], [0, 0.07, 0.1, 0.115], [0, 0.12, 0.07, 0.08], [0, 0.13, 0, 0]], 8, helm, 7);
    B.box(J.head, J.crown, 0.12, [0, 0.0], [0, 0.015], -0.07, 0.07, -0.17, -0.08, shade(helm, 0.8), 7);
  } else if (H === 'kepi') { // 1860s forage cap: low crown tipped forward, flat top, leather visor
    B.tube(J.head, J.crown, 0.12, [[0, 0.01, 0, 0], [0, 0.01, 0.098, 0.108], [0, 0.09, 0.092, 0.1, 0, -0.012], [0, 0.17, 0.078, 0.085, 0, -0.035], [0, 0.17, 0, 0, 0, -0.035]], 9, helm, 7);
    B.box(J.head, J.crown, 0.12, [0, 0.005], [0, 0.02], -0.075, 0.075, -0.17, -0.08, [0.1, 0.09, 0.08], 1); // visor
  } else if (H === 'brodie') {
    B.tube(J.head, J.crown, 0.12, [[0, 0.03, 0.2, 0.19], [0, 0.045, 0.185, 0.175], [0, 0.055, 0.115, 0.125], [0, 0.11, 0.095, 0.1], [0, 0.135, 0, 0]], 10, helm, 9);
  } else if (H === 'm35' || H === 'stahl' || H === 'adrian' || H === 'pickel') {
    const fl = H === 'stahl' ? 1.25 : 1;
    B.tube(J.head, J.crown, 0.12, [[0, -0.035, 0.15 * fl, 0.165 * fl, 0, 0.015, null, 0.05], [0, -0.02, 0.135, 0.15, 0, 0.012, null, 0.045], [0, 0.04, 0.128, 0.14, 0, 0.005, null, 0.01], [0, 0.1, 0.105, 0.115], [0, 0.135, 0.05, 0.055], [0, 0.145, 0, 0]], 12, helm, 9);
    if (H === 'adrian') B.box(J.head, J.crown, 0.12, [0, 0.12], [0, 0.17], -0.01, 0.01, -0.07, 0.07, shade(helm, 1.1), 9);
  } else { // M1 (and default): dome over a flat brim, liner shadow inside
    B.tube(J.head, J.crown, 0.12, [[0, -0.005, 0.15, 0.162, 0, 0.0], [0, 0.012, 0.148, 0.16], [0, 0.022, 0.136, 0.148], [0, 0.08, 0.125, 0.137], [0, 0.13, 0.08, 0.09], [0, 0.152, 0, 0]], 10, helm, 9);
  }
  // arms: upper arm, forearm with cuff, hand
  const cuff = S.cuff ? c255(S.cuff) : shade(jac, 0.92);
  for (const [sh, el, h] of [[J.shL, J.elL, J.hL], [J.shR, J.elR, J.hR]]) {
    if (!uniform) {
    B.tube(sh, el, 0.29, [[0, -0.075, 0, 0], [0, -0.04, 0.056, 0.056], [0, 0.0, 0.062, 0.062], [1, 0, 0.047, 0.047], [1, 0.04, 0, 0]], 6, jac, cm);
    B.tube(el, h, 0.27, [[0, -0.03, 0, 0], [0, -0.01, 0.044, 0.044], [0.8, 0, 0.037, 0.035], [0.82, 0, 0.042, 0.04, 0, 0, cuff], [0.95, 0, 0.042, 0.04, 0, 0, cuff], [0.96, 0, 0.0, 0.0, 0, 0, cuff]], 6, jac, cm);
    }
    B.tube(el, h, 0.27, [[1, -0.045, 0, 0], [1, -0.03, 0.034, 0.022], [1, 0.03, 0.04, 0.025], [1, 0.075, 0, 0]], 5, skin, 8);
  }
  // legs: thigh, shin (gaiters, puttees, leggings or jackboots below), boot to the toe
  const lowT = ger ? 0.2 : napo ? 0.45 : 0.5;
  if (!uniform) for (const [hp, kn, ft, to] of [[J.hipL, J.kneeL, J.footL, J.toeL], [J.hipR, J.kneeR, J.footR, J.toeR]]) {
    B.tube(hp, kn, 0.46, [[0, -0.08, 0, 0], [0, -0.045, 0.072, 0.072], [0, 0, 0.088, 0.092], [0.5, 0, 0.075, 0.078], [1, 0, 0.06, 0.062], [1, 0.045, 0, 0]], 7, tro, cm);
    B.tube(kn, ft, 0.44, [[0, -0.04, 0, 0], [0, -0.005, 0.06, 0.062], [lowT - 0.02, 0, 0.056, 0.058], [lowT, 0, 0.058, 0.06, 0, 0, low], [1, 0, 0.046, 0.048, 0, 0, low], [1, 0.03, 0, 0, 0, 0, low]], 6, tro, cm);
    B.tube(ft, to, 0.13, [[0, -0.06, 0, 0, 0, 0.012], [0, -0.045, 0.044, 0.044, 0, 0.012], [0.5, 0, 0.047, 0.042, 0, 0.004], [1, 0, 0.04, 0.03, 0, -0.005], [1, 0.03, 0, 0, 0, -0.008]], 6, boot, 9);
  }
  // weapon along gun0 -> gun1 (e2 is up for a level weapon)
  const L = W.kind === 1 ? 1.0 : W.kind === 2 ? 0.7 : W.len;
  const g0 = J.gun0, g1 = J.gun1;
  if (W.kind === 0 && W.arm === 'bow') { // the stave (W.len), upright in the bow hand when he shoots (sprites.js pose)
    B.tube(g0, g1, L, [[0, 0, 0, 0], [0, 0.01, 0.012, 0.012, -0.04, 0], [0.42, 0, 0.02, 0.016, 0, 0], [1, -0.01, 0.012, 0.012, -0.04, 0], [1, 0, 0, 0]], 5, wood, 6, G_WPN);
  } else if (spear) { // spear or pole: ash shaft, butt-spike, iron head (W.len overall)
    B.tube(g0, g1, L, [[0, -0.05, 0, 0], [0, -0.04, 0.012, 0.012], [0.12, 0, 0.014, 0.014], [0.12, 0.0, 0.0, 0.0]], 5, [0.6, 0.45, 0.22], 1, G_WPN);
    B.tube(g0, g1, L, [[0.12, 0, 0.014, 0.014], [0.86, 0, 0.014, 0.014], [0.86, 0.0, 0.0, 0.0]], 5, wood, 6, G_WPN);
    B.tube(g0, g1, L, [[0.86, 0, 0.016, 0.016], [0.9, 0, 0.03, 0.008], [1, 0, 0.0, 0.0]], 4, [0.55, 0.55, 0.58], 1, G_WPN);
  } else if (W.kind === 0) { // rifle or musket: butt, wrist, fore-end in wood, the barrel over, lock or receiver
    B.tube(g0, g1, L, [[0, 0, 0, 0, 0, -0.045], [0, 0.005, 0.02, 0.06, 0, -0.045], [0.04, 0, 0.022, 0.058, 0, -0.04], [0.24, 0, 0.018, 0.025, 0, -0.015], [0.3, 0, 0.02, 0.03, 0, -0.01], [napo ? 0.9 : 0.78, 0, 0.018, 0.022, 0, -0.008], [napo ? 0.92 : 0.8, 0, 0, 0, 0, -0.008]], 6, wood, 6, G_WPN);
    B.tube(g0, g1, L, [[0.28, 0, 0, 0, 0, 0.008], [0.28, 0.003, 0.013, 0.013, 0, 0.008], [1, 0, 0.0095, 0.0095, 0, 0.008], [1, 0.002, 0, 0, 0, 0.008]], 6, napo ? [0.42, 0.42, 0.44] : steel, 1, G_WPN);
    B.box(g0, g1, L, [0.26, 0], [0.38, 0], -0.016, 0.016, -0.01, 0.024, napo ? [0.42, 0.42, 0.44] : steel, 1, G_WPN);
    if (napo) B.box(g0, g1, L, [0.0, 0], [0.0, 0.008], -0.02, 0.02, -0.105, 0.015, [0.62, 0.5, 0.25], 1, G_WPN); // brass butt plate
    if (W.bay > 0) B.tube(g0, g1, L, [[1, -0.06, 0, 0, 0.0, -0.01], [1, -0.05, 0.007, 0.012, 0.0, -0.01], [1, W.bay * 0.95, 0.004, 0.008, 0.0, -0.012], [1, W.bay, 0, 0, 0, -0.012]], 4, [0.62, 0.63, 0.66], 1, G_BAY);
  } else if (W.kind === 1) { // machine gun: butt, receiver, barrel jacket, magazine or belt box
    B.tube(g0, g1, L, [[0, 0, 0, 0, 0, -0.02], [0, 0.005, 0.022, 0.05, 0, -0.02], [0.2, 0, 0.02, 0.03, 0, -0.005]], 6, ger ? [0.08, 0.08, 0.08] : wood, 6, G_WPN);
    B.box(g0, g1, L, [0.2, 0], [0.52, 0], -0.03, 0.03, -0.035, 0.04, steel, 1, G_WPN);
    B.tube(g0, g1, L, [[0.5, 0, 0, 0, 0, 0.01], [0.5, 0.003, 0.024, 0.024, 0, 0.01], [0.92, 0, 0.022, 0.022, 0, 0.01], [0.92, 0.0, 0.01, 0.01, 0, 0.01], [1, 0, 0.01, 0.01, 0, 0.01], [1, 0.005, 0, 0, 0, 0.01]], 6, steel, 1, G_WPN);
    if (ger) B.box(g0, g1, L, [0.3, 0], [0.4, 0], 0.03, 0.09, -0.1, -0.01, [0.2, 0.2, 0.19], 1, G_WPN);
    else B.box(g0, g1, L, [0.32, 0], [0.42, 0], -0.02, 0.02, -0.16, -0.03, steel, 1, G_WPN);
    // bipod legs (aux0 -> aux1)
    for (const sd of [1, -1]) B.tube(J.aux0, J.aux1, 0.2, [[0, 0, 0.007, 0.007, 0, 0], [1, 0, 0.007, 0.007, sd * 0.08, 0]], 4, steel, 1, G_BIPOD);
  } else if (W.kind === 2) { // SMG: butt, receiver, barrel, magazine below
    const tommy = !ger;
    B.tube(g0, g1, L, [[0, 0, 0, 0, 0, -0.03], [0, 0.004, 0.02, 0.05, 0, -0.03], [0.3, 0, 0.018, 0.025, 0, -0.01], [0.32, 0, 0, 0, 0, -0.01]], 6, tommy ? wood : steel, tommy ? 6 : 1, G_WPN);
    B.box(g0, g1, L, [0.3, 0], [0.62, 0], -0.022, 0.022, -0.03, 0.03, steel, 1, G_WPN);
    B.tube(g0, g1, L, [[0.6, 0, 0.016, 0.016, 0, 0.005], [1, 0, 0.012, 0.012, 0, 0.005], [1, 0.003, 0, 0, 0, 0.005]], 6, steel, 1, G_WPN);
    B.box(g0, g1, L, [0.48, 0], [0.56, 0], -0.012, 0.012, ger ? -0.25 : -0.17, -0.03, steel, 1, G_WPN);
    if (tommy) B.box(g0, g1, L, [0.68, 0], [0.8, 0], -0.015, 0.015, -0.08, -0.015, wood, 6, G_WPN);
  }
  if (S.shield && !crew) { // the aspis: ~0.9 m across, carried before the left of the body; or an oval / kite shield, taller than wide
    const oval = S.shieldShape === 'oval' || S.shieldShape === 'kite', face = c255(S.shield), rim = oval ? shade(face, 0.7) : [0.6, 0.45, 0.22], R = oval ? 0.62 : 0.45, Rw = oval ? 0.3 : R, rings = [];
    for (let k = 0; k <= 8; k++) { const s = -R + 2 * R * k / 8, r = Rw * Math.sqrt(Math.max(0, 1 - (s / R) * (s / R))); rings.push([0.55, s, r, 0.025, 0.12, -0.3, k === 0 || k === 8 ? rim : face]); }
    B.tube(J.pelvis, J.chest, 0.5, rings, 12, face, 7);
  }
  // grenade in the throwing hand (aux0), field dressing on the wound (aux0)
  if (ger) { B.tube(J.aux0, J.aux1, 0.3, [[0, -0.02, 0, 0], [0, -0.015, 0.014, 0.014], [0, 0.22, 0.014, 0.014], [0, 0.22, 0.035, 0.035], [0, 0.29, 0.035, 0.035], [0, 0.3, 0, 0]], 6, [0.32, 0.34, 0.28], 9, G_NADE); }
  else B.tube(J.aux0, J.aux1, 0.1, [[0, -0.045, 0, 0], [0, -0.035, 0.028, 0.028], [0, 0.03, 0.032, 0.032], [0, 0.05, 0, 0]], 6, napo ? [0.1, 0.1, 0.1] : [0.28, 0.3, 0.2], 9, G_NADE);
  B.tube(J.aux0, J.aux1, 0.1, [[0, -0.05, 0.0, 0.0], [0, -0.04, 0.07, 0.06], [0, 0.04, 0.07, 0.06], [0, 0.05, 0, 0]], 6, [0.85, 0.83, 0.78], 7, G_DRESS);
  return B.data();
}

// ---------------------------------------------------------------------------------------------
// Joints of a pose, as a flat array of NJ*3 (cached per weapon and pose; denser sampling for fitted gaits).
function phaseCount(base,classic=false) {
  if (base==='walk' || base==='run') return classic ? 16 : 32;
  return base==='crawl' ? 24 : GAITS[base] ? 16 : 0;
}
const JC = new Map();
function jointsOf(W, anim, ph, classic=false) {
  const key = `${W.kind}|${W.len}|${W.carry}|${W.arm}|${anim}|${ph}|${+classic}`;
  let A = JC.get(key); if (A) return A;
  const base = anim.replace(/\d+$/, ''), cyc = phaseCount(base,classic);
  const P = anim === 'crew' ? crewPose() : anim === 'ride' ? ridePose(W) : pose(cyc ? base + '0' : anim, W, cyc ? ph / cyc : undefined, classic);
  if (base === 'lower') {
    P.footL = [.43,.16,.055];
    P.footR = [-.13,-.153,.06];
    P.kneeL = hinge(P.hipL,P.footL,.46,.44,[1,.18,0]);
    P.kneeR = hinge(P.hipR,P.footR,.46,.44,[1,-.18,0]);
  }
  if (base === 'brace' && P.gun && !W.arm) {
    // The left hand keeps the long arm clear while the right takes weight.
    const length = Math.hypot(...P.gun[0].map((x,j)=>x-P.gun[1][j]));
    P.gun = [[.22,.09,.43],[.22+.99*length,.04,.43-.13*length]];
    P.hL = [.58,.075,.38];
    P.elL = hinge(P.shL,P.hL,.316,.332,[-.36,.52,-1]);
  }
  A = packPose(P, base);
  JC.set(key, A);
  return A;
}

function packPose(P, base) {
  const A = new Float32Array(NJ * 3);
  const put = (j, p) => { A[j * 3] = p[0]; A[j * 3 + 1] = p[1]; A[j * 3 + 2] = p[2]; };
  for (const k of ['pelvis', 'chest', 'head', 'shL', 'shR', 'elL', 'elR', 'hL', 'hR', 'hipL', 'hipR', 'kneeL', 'kneeR', 'footL', 'footR']) put(J[k], P[k]);
  put(J.neck, [P.chest[0] + (P.head[0] - P.chest[0]) * 0.45, P.chest[1] + (P.head[1] - P.chest[1]) * 0.45, P.chest[2] + (P.head[2] - P.chest[2]) * 0.45]);
  const flat = base === 'prone' || base === 'crawl';
  let cd = flat ? [0.3, 0, 1] : [P.head[0] - P.chest[0], P.head[1] - P.chest[1], P.head[2] - P.chest[2]];
  if (!flat && !P.dead && !P.hurt) cd = [cd[0] * 0.5, cd[1] * 0.5, cd[2]]; // upright: the head sits level
  const cl = Math.hypot(...cd) || 1; put(J.crown, [P.head[0] + cd[0] / cl * 0.12, P.head[1] + cd[1] / cl * 0.12, P.head[2] + cd[2] / cl * 0.12]);
  for (const s of ['L', 'R']) {
    const f = P['foot' + s];
    if (P['toe' + s]) put(J['toe' + s], P['toe' + s]);
    else if (P.dead) put(J['toe' + s], [f[0] - 0.02, f[1], f[2] + 0.13]);
    else put(J['toe' + s], [f[0] + 0.13, f[1], Math.max(0.02, f[2] - 0.02)]);
  }
  if (flat) {
    groundKnee(A,0,1,.079);
    groundKnee(A,1,-1,.079);
  }
  if (P.gun) { put(J.gun0, P.gun[0]); put(J.gun1, P.gun[1]); } else { put(J.gun0, P.hR); put(J.gun1, [P.hR[0] + 0.01, P.hR[1], P.hR[2]]); }
  if (P.bipod) { put(J.aux0, P.bipod[0]); put(J.aux1, P.bipod[1]); }
  else if (P.nade) { put(J.aux0, P.nade); put(J.aux1, [P.nade[0] + 0.02, P.nade[1], P.nade[2] + 0.1]); }
  else if (P.dressing) { put(J.aux0, P.dressing); put(J.aux1, [P.dressing[0], P.dressing[1] - 0.1, P.dressing[2]]); }
  else { put(J.aux0, P.hR); put(J.aux1, [P.hR[0], P.hR[1], P.hR[2] + 0.1]); }
  if (flat) braceArms(A);
  A.mask = (P.gun ? 1 << G_WPN : 0) | (P.bipod ? 1 << G_BIPOD : 0) | (P.nade ? 1 << G_NADE : 0) | (P.dressing ? 1 << G_DRESS : 0) | (1 << G_PACK) | (P.gun && !P.dead && !P.hurt ? 1 << G_BAY : 0);
  return A;
}
// A man seated astride a horse (js/horses.js): knees out round the barrel, feet in the stirrups,
// the reins in his left hand, his arm carried as on foot. The figure is raised by the seat.
function ridePose(W) {
  const P = pose('idle', W);
  for (const [s, g] of [['L', 1], ['R', -1]]) { P['hip' + s] = [0, 0.11 * g, 0.93]; P['knee' + s] = [0.3, 0.3 * g, 0.66]; P['foot' + s] = [0.12, 0.3 * g, 0.24]; }
  P.hL = [0.36, 0.08, 1.02]; P.elL = [0.16, 0.24, 1.08];
  return P;
}
// A man standing in a hatch, forearms on the rim.
function crewPose() {
  const P = pose('idle', { kind: 3, len: 1, bay: 0, carry: 'port' });
  P.hL = [0.32, 0.22, 1.18]; P.hR = [0.3, -0.24, 1.2]; P.elL = [0.08, 0.32, 1.15]; P.elR = [0.08, -0.34, 1.16];
  return P;
}

// ---------------------------------------------------------------------------------------------
// Per replay: the slot meshes; per frame: the men drawn in 3D.
const FIG = { slots: [], meshes: [], tex: null, texRows: 0, data: new Float32Array(0), list: [], counts: [], disp: null, cls: null, t0: null, snap: null, drawn: null, frame: 0 };
const levels = ['idle','lower','kneel','brace','prone'];
const travelling = base => base==='walk' || base==='run' || base==='crawl';
function changeLevel(out,W,change,cls) {
  const {from,gait,distance,u} = change, step = from<cls ? 1 : -1;
  const n = phaseCount(gait);
  const phase = gait ? Math.round(gaitPhase(gait,distance)*n)%n : 0;
  const keys = [jointsOf(W,gait || levels[from*2],phase)];
  if (from===cls) return blendPose(out,0,keys[0],out,null,u);
  for (let i=from*2+step; i!==cls*2; i+=step) keys.push(jointsOf(W,levels[i],0));
  keys.push(out);
  posturePath(out,keys,u);
  // The lead boot lands before the rear knee comes down. Preserve the
  // interpolated bend direction while solving the two shortening limbs.
  const level = 2*(from+(cls-from)*u);
  if (level<2) {
    const swing = level<1 ? 0 : 1;
    const lift = .069*Math.sin(level*Math.PI)**2;
    out[3*(J.footL+swing)+2] += lift;
    out[3*(J.toeL+swing)+2] += lift*.8;
  }
  for (let side=0;side<2;side++) {
    const h=3*(J.hipL+side), f=3*(J.footL+side), k=3*(J.kneeL+side);
    const pole = [out[k]-out[h],out[k+1]-out[h+1],out[k+2]-out[h+2]];
    const knee = hinge(out.subarray(h,h+3),out.subarray(f,f+3),.46,.44,pole);
    const weight = Math.min(1,Math.sin(u*Math.PI)*2);
    for (let j=0;j<3;j++) out[k+j] += (knee[j]-out[k+j])*weight;
    out[k+2] = Math.max(.065,out[k+2]);
  }
}
// slots: [{ S, W, crew }]; era: the era key.
function figureMesh(sl, close) {
  return bindMesh(buildFigure(sl.S,sl.W,FIG.era,sl.crew,close));
}
function bindMesh(d) {
  const vao = gl.createVertexArray(), buf = gl.createBuffer();
  gl.bindVertexArray(vao);
  gl.bindBuffer(gl.ARRAY_BUFFER,buf);
  gl.bufferData(gl.ARRAY_BUFFER,d,gl.STATIC_DRAW);
  const sz = [4,3,3,4], off = [0,4,7,10];
  for (let k=0; k<4; k++) {
    gl.enableVertexAttribArray(k);
    gl.vertexAttribPointer(k,sz[k],gl.FLOAT,false,FSTRIDE*4,off[k]*4);
  }
  gl.bindVertexArray(null);
  return {vao,buf,count:d.length/FSTRIDE};
}
function setupFigures(slots, era, np) {
  for (const m of FIG.meshes) if (m) { gl.deleteVertexArray(m.vao); gl.deleteBuffer(m.buf); }
  FIG.slots = slots; FIG.meshes = []; FIG.era = era; let tris = 0;
  for (const sl of slots) {
    const mesh = figureMesh(sl, false);
    FIG.meshes.push(mesh);
    tris = Math.max(tris, mesh.count / 3);
  }
  FIG.disp = new Float32Array(np * NJ * 3); FIG.cls = new Int8Array(np).fill(-1); FIG.t0 = new Float32Array(np); FIG.snap = new Float32Array(np * NJ * 3); FIG.drawn = new Int32Array(np).fill(-9);
  FIG.last = new Float64Array(np).fill(-Infinity);
  FIG.action = new Array(np);
  FIG.middle = new Array(np);
  FIG.duration = new Float32Array(np);
  FIG.posed = [];
  FIG.kit = [];
  FIG.list = Array.from({length:slots.length*2},()=>[]);
  console.log(`3D figures: ${slots.length} slots, up to ${Math.round(tris)} triangles a man`);
}
function beginFigures() { FIG.frame++; FIG.closeCount=0; FIG.poseCount=0; for (const L of FIG.list) L.length = 0; }
function framePose(src) {
  const pose = FIG.posed[FIG.poseCount++] ??= new Float32Array(NJ*3);
  pose.set(src);
  return pose;
}
// One man: slot, place, facing, scale, tint, anim (sprite names: idle aim fire walkN runN kneel
// kneelAim kneelFire prone crawlN throw hurt deadA deadB, or crew), gait phase 0-1, posture class
// (for blending), replay time; id: the person (-1: no blending), seed for the cloth noise.
// `posed` supplies joints directly when two figures share an animation, as in casualty carry.
function pushFigure(slot, x, y, z, f, k, tint, anim, phase, cls, t, id, seed, extraMask = 0, posed = null, busy = false, sample = -1, truth = f, fit = null) {
  const classic = anim.startsWith('classic-');
  if (classic) anim=anim.slice(8);
  const W = FIG.slots[slot].W, base = anim.replace(/\d+$/, '');
  const cyc = phaseCount(base,classic);
  let Jt, mask;
  if (posed) { Jt = packPose(posed, anim); mask = Jt.mask; }
  else if (cyc) { // between the two nearest cached phases
    const q = ((phase % 1) + 1) % 1 * cyc, i0 = Math.floor(q) % cyc, i1 = (i0 + 1) % cyc, fr = q - Math.floor(q);
    const A = jointsOf(W, base, i0, classic), B = jointsOf(W, base, i1, classic); Jt = TMP; for (let j = 0; j < NJ * 3; j++) Jt[j] = A[j] + (B[j] - A[j]) * fr; mask = A.mask;
  } else { const A = jointsOf(W, anim, 0); Jt = A; mask = A.mask; }
  if (FIG.slots[slot].crew || posed?.onLitter) mask &= ~(1 << G_PACK);
  mask |= extraMask;
  if (!(FIG.slots[slot].W.bay > 0)) mask &= ~(1 << G_BAY);
  if (W.kind === 3) mask &= ~((1 << G_WPN) | (1 << G_BIPOD) | (1 << G_BAY));
  // Short movements within a posture also need a transition. Treat brief
  // variations of one action as one clip so they never restart the blend.
  const ppm = cam.field ? pixelsPerMetre(x,y,z)*k : 0;
  let out = Jt, head = 0;
  if (id >= 0) {
    const o = id*NJ*3, D = FIG.disp, prev = FIG.cls[id];
    // Abstract busy motion: dip the head and shoulders with a small
    // asymmetric shift. Work on scratch joints, never on cached poses.
    if (busy) {
      if (Jt !== TMP) TMP.set(Jt);
      Jt = TMP;
      const wave = Math.sin(4*t+seed), dip = (.5+.5*wave)*(cls === 2 ? .035 : .075);
      for (const joint of [J.head,J.crown,J.neck,J.chest,J.shL,J.shR]) {
        const h = joint === J.head || joint === J.crown ? 1 : joint === J.neck ? .72 : .48;
        Jt[3*joint] += h*dip;
        Jt[3*joint+1] += h*.025*Math.cos(4*t+seed);
        Jt[3*joint+2] -= h*dip;
      }
    }
    const action = busy ? 'busy-'+base : base === 'fire' ? 'aim' : base === 'kneelFire' ? 'kneelAim' : base;
    const dt = t - FIG.last[id];
    const continuous = FIG.drawn[id] === FIG.frame-1 && dt >= 0 && dt <= Math.max(.25, speed*.12);
    const recorded = sample >= 0 && prev < 3 && cls < 3;
    const locomotion = travelling(base) || travelling(FIG.action[id]);
    if (!continuous || (recorded && (prev !== cls || locomotion || base==='fire' || base==='kneelFire'))) FIG.t0[id] = -Infinity;
    else if (prev !== cls || FIG.action[id] !== action) {
      FIG.snap.set(D.subarray(o,o+NJ*3),o);
      const long = prev === 0 && cls === 2 || prev === 2 && cls === 0;
      FIG.middle[id] = long ? jointsOf(W,'kneel',0) : null;
      FIG.duration[id] = (long ? .92 : prev !== cls ? .52 : .19) * Math.min(2,Math.sqrt(Math.max(1,speed)));
      FIG.t0[id] = playing ? t-dt*.5 : -Infinity;
    }
    const u = (t-FIG.t0[id])/FIG.duration[id];
    if (u >= 0 && u < 1) blendPose(D,o,FIG.snap,Jt,FIG.middle[id],u);
    else D.set(Jt,o);
    FIG.cls[id] = cls; FIG.action[id] = action; FIG.last[id] = t;
    FIG.drawn[id] = FIG.frame; out = D.subarray(o,o+NJ*3);
    // Keep the unturned animation for action blends. Never write back into
    // a cached clip or feed a previous frame's offsets into a new pivot.
    if (sample >= 0 && cls < 3) {
      const gait = !cyc ? null : travelling(base) ? base : undefined;
      const track = M.motion && t-M.T[0]<6 ? M.motion : M;
      const s = sample + (track.offset || 0);
      const plan = gait!==undefined && turnPlan(track,id,s,t,cls,truth,fit);
      const change = postureChange(track,id,s,t,cls,gait);
      const course = base==='walk' || base==='run' ? courseAngle(track,id,s,t,plan?.face ?? truth) : 0;
      if (plan || change || Math.abs(course)>.02) out = framePose(out);
      if (change?.from===cls) changeLevel(out,W,change,cls);
      if (plan) {
        f = plan.face;
        head = plan.head;
        if (!cyc || base==='crawl') {
          if (base==='crawl') {
            // Finish a pivot before resuming full crawling strokes.
            const turn = Math.abs(Math.sin((truth-f)*.5));
            blendPose(out,0,out,jointsOf(W,'prone',0),null,Math.min(1,turn*1.7));
          }
          pivotPose(out,cls,plan,cls===2 || action==='aim' || action==='kneelAim');
        }
      }
      if (Math.abs(course)>.02) {
        steerStride(out,course);
        head = clamp(head+.38*Math.sin(course),-.86,.86);
      }
      if (change && change.from!==cls) changeLevel(out,W,change,cls);
    }
    // Only nearby, dismounted figures. Never feed slope into a subsequent
    // animation blend, even after a seek or a change of facing.
    if (sample>=0 && ppm>12 && out[J.pelvis*3+2]<.76) {
      if (out.buffer===D.buffer) out=framePose(out);
      const weight=smooth(12,26,ppm)*(1-smooth(.55,.76,out[J.pelvis*3+2]));
      groundPose(out,TER,TUNE.zEx,x,y,z,f,k,weight);
    }
  }
  // Pay for clothing seams, straps, pouches and faces only when they can
  // be seen. Batch all close instances of the same uniform as one draw.
  if (ppm > 48 && FIG.closeCount < 48) {
    const id = slot + FIG.slots.length;
    FIG.meshes[id] ??= figureMesh(FIG.slots[slot],true);
    FIG.closeCount++;
    slot = id;
  }
  FIG.list[slot].push([out === TMP ? TMP.slice() : out, x, y, z, f, k, tint, seed, mask, head]);
  return f;
}
const TMP = new Float32Array(NJ * 3);
// Upload this frame's men; then drawFigures(p) per pass.
function uploadFigures() {
  FIG.kit.length = 0;
  let n = 0; for (const L of FIG.list) n += L.length;
  FIG.n = n; if (!n) return;
  const rows = Math.ceil(n / 8), need = rows * 8 * TEX_W * 4;
  if (FIG.data.length < need) FIG.data = new Float32Array(need * 2);
  const D = FIG.data; let r = 0; FIG.counts = [];
  FIG.list.forEach((L, s) => {
    FIG.counts.push([s, r, L.length]);
    for (const [Jt, x, y, z, f, k, tint, seed, mask, head] of L) {
      const o = (Math.floor(r / 8) * 8 * TEX_W + (r % 8) * TEX_W) * 4;
      for (let j = 0; j < NJ; j++) { D[o + j * 4] = Jt[j * 3]; D[o + j * 4 + 1] = Jt[j * 3 + 1]; D[o + j * 4 + 2] = Jt[j * 3 + 2]; D[o + j * 4 + 3] = 0; }
      D[o + J.head*4 + 3] = -Math.sin(head);
      D[o + J.crown*4 + 3] = Math.cos(head);
      D[o + J.pelvis*4 + 3] = clamp((Jt[J.shL*3+2]-Jt[J.shR*3+2])/.4,-.25,.25);
      D[o + 92] = x; D[o + 93] = y; D[o + 94] = z; D[o + 95] = f; D[o + 96] = k; D[o + 97] = tint; D[o + 98] = seed; D[o + 99] = mask;
      // Reuse this person's joint row in both colour and depth passes.
      // No extra vertices in shared uniforms, pose rows or shadow budget.
      if (mask & (cargo | wallet)) {
        const load = !!(mask & cargo), slot = 2*FIG.slots.length + (load ? 0 : 1);
        if (!FIG.meshes[slot]) {
          const b = new FigBuilder(true);
          dutyBag(b,J,load);
          FIG.meshes[slot] = bindMesh(b.data());
        }
        FIG.kit.push([slot,r]);
      }
      r++;
    }
  });
  if (!FIG.tex || FIG.texRows < rows) {
    if (FIG.tex) gl.deleteTexture(FIG.tex);
    FIG.texRows = Math.max(rows, 16, FIG.texRows * 2);
    FIG.tex = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, FIG.tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, 8 * TEX_W, FIG.texRows);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  }
  gl.activeTexture(gl.TEXTURE3); gl.bindTexture(gl.TEXTURE_2D, FIG.tex);
  gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, 8 * TEX_W, rows, gl.RGBA, gl.FLOAT, D, 0);
  gl.activeTexture(gl.TEXTURE0);
}
function drawFigures(p) {
  if (!FIG.n) return;
  gl.activeTexture(gl.TEXTURE3); gl.bindTexture(gl.TEXTURE_2D, FIG.tex); gl.uniform1i(p.u.u_J, 3); gl.activeTexture(gl.TEXTURE0);
  if (p.u.u_veh) { gl.uniform4f(p.u.u_veh, 0, 0, 0, 0); gl.uniform4f(p.u.u_wear, 0.3, 0.35, 0, 1); }
  if (p.u.u_mudCol) {
    gl.uniform3f(p.u.u_mudCol,.19,.145,.10);
    gl.uniform3f(p.u.u_dustCol,.47,.412,.33);
  }
  for (const [s, base, cnt] of FIG.counts) {
    if (!cnt) continue;
    if (p.u.u_tailored) gl.uniform1i(p.u.u_tailored, s >= FIG.slots.length);
    gl.uniform1i(p.u.u_base, base); gl.bindVertexArray(FIG.meshes[s].vao);
    gl.drawArraysInstanced(gl.TRIANGLES, 0, FIG.meshes[s].count, cnt);
  }
  if (FIG.kit.length && p.u.u_tailored) gl.uniform1i(p.u.u_tailored, true);
  for (const [s,row] of FIG.kit) {
    gl.uniform1i(p.u.u_base,row); gl.bindVertexArray(FIG.meshes[s].vao);
    gl.drawArraysInstanced(gl.TRIANGLES,0,FIG.meshes[s].count,1);
  }
  gl.bindVertexArray(null);
}

export { FIG, beginFigures, drawFigures, pushFigure, setupFigures, uploadFigures };
