import { fittedStride } from './stride.js';
// Sprites: procedural soldier / tree / effect sprites painted into atlases.
import { TUNE } from './config.js';
import { clamp, fbm, gauss, h2, lerp, mix3, rgb, smooth } from './math.js';
import { crawlPose, hinge, proneFeet, stridePose } from './motion.js';
import { gl } from './gl.js';

// Soldier figures are posed 3D stick-and-capsule models projected at the camera pitch for
// 8 facings, then painted with outline and soft light. Trees are depth-sorted leaf clusters
// lit as spheres. Everything is drawn once at load into atlas canvases.
// Cell size is set per replay by buildSoldierAtlas to fit the longest weapon carried.
const SPR = { ppm: 28, cw: 64, ch: 90, anchor: 28, cols: 32 };
const PPM_MIN = 24, PPM_MAX = 44;
// Gait cycles: NWALK frames per stride for walk and run, NCRAWL for crawl (frame.js steps them by distance).
const NWALK = 6, NCRAWL = 4;
const cyc = (n, k) => Array.from({ length: k }, (_, i) => n + i);
const ANIMS = ['idle', 'aim', 'fire', ...cyc('walk', NWALK), ...cyc('run', NWALK), 'kneel', 'kneelAim', 'kneelFire', 'lower', 'brace', 'prone', ...cyc('crawl', NCRAWL), 'throw', 'hurt', 'deadA', 'deadB'];
const AI = Object.fromEntries(ANIMS.map((a, i) => [a, i]));
// Gaits (frame.js steps them by the distance walked): base -> [stride m, sprite cycle, limp].
// The limps and the stagger exist as 3D poses only; as sprites they use the walk or run frames.
// limp > 0 makes the cycle uneven (a short, quick step onto the hurt leg, a long one off it).
const GAITS = { walk: [1.52, 'walk', 0], run: [2.2, 'run', 0], crawl: [0.9, 'crawl', 0],
  limpL: [1.0, 'walk', 0.55], limpR: [1.0, 'walk', 0.55], limprunL: [1.5, 'run', 0.45], limprunR: [1.5, 'run', 0.45], stagger: [0.75, 'walk', 0.3] };
// Phase (cycles, any real) of a gait after d metres, the limp's unevenness applied.
function gaitPhase(base, d) { const G = GAITS[base], p = d / G[0]; return G[2] ? p + G[2] / (2 * Math.PI) * Math.sin(2 * Math.PI * p) : p; }
const NA = ANIMS.length;
// Weapon drawn: 0 long arm (rifle, carbine, musket), 1 machine gun, 2 short arm (SMG, pistol), 3 none.
const wkind = c => c === 'Gpmg' || c === 'Lmg' ? 1 : c === 'Smg' || c === 'Pistol' ? 2 : c === 'None' ? 3 : 0;
const nrm3 = v => { const l = Math.hypot(v[0], v[1], v[2]) || 1; return [v[0] / l, v[1] / l, v[2] / l]; };
const along = (a, d, s) => [a[0] + d[0] * s, a[1] + d[1] * s, a[2] + d[2] * s];
const lerp3 = (a, b, t) => [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)];

// W: { kind (wkind), len (long-arm length, m), bay (bayonet length, m), carry ('port' | 'shoulder'),
//   arm (a pack's look, js/look.js: 'long' spear or pole, 'shield' short arm and shield, 'bow';
//   absent: by kind) }. A bow's "gun" is its stave: upright in the bow hand when he shoots.
// phase (0-1, optional): the point in the gait cycle for walk, run and crawl (else the frame digit).
function pose(anim, W, phase, classic=false) {
  // Joints in body frame: x forward, y left, z up (metres). Returns a part list.
  const P = {}; let lean = 0;
  const mg = W.kind === 1, short = W.kind === 2, none = W.kind === 3, L = mg ? 1.0 : short ? 0.7 : W.len;
  const upper = (chestZ, fwd) => {
    P.pelvis = [fwd * 0.2, 0, chestZ - 0.48]; P.chest = [fwd, 0, chestZ];
    P.shL = [fwd, 0.2, chestZ - 0.02]; P.shR = [fwd, -0.2, chestZ - 0.02];
    P.head = [fwd + 0.03, 0, chestZ + 0.21];
  };
  const carried = (b, d, h1, h2) => { d = nrm3(d); P.gun = [b, along(b, d, L)]; P.hR = along(b, d, h1); P.hL = along(b, d, h2); };
  const port = () => { // weapon carried: MG at the hip, SMG low, rifle at the port, musket at the shoulder
    const c = P.chest;
    if (none) { P.hR = [c[0] + 0.04, -0.26, c[2] - 0.62]; P.hL = [c[0] + 0.04, 0.26, c[2] - 0.62]; }
    else if (mg) carried([c[0] - 0.15, -0.14, c[2] - 0.42], [1, 0.16, 0.1], 0.27, 0.6);
    else if (short) carried([c[0] + 0.06, -0.14, c[2] - 0.42], [0.85, 0.25, 0.35], 0.12, 0.42);
    else if (W.carry === 'shoulder') { carried([c[0] + 0.1, 0.21, c[2] - 0.62], [-0.12, 0.02, 1], 0.05, 0.05); P.hR = [c[0] + 0.04, -0.25, c[2] - 0.62]; }
    else carried([c[0] + 0.12, -0.18, c[2] - 0.58], [0.24, 0.38, 0.74], 0.16, 0.52);
  };
  const aimGun = (z) => {
    const c = P.chest;
    if (W.arm === 'bow') { // the bow arm straight out, the string drawn to the face
      P.hL = [c[0] + 0.6, 0.04, z]; P.hR = [c[0] + 0.06, -0.08, z + 0.04];
      P.gun = [[c[0] + 0.62, 0.04, z - L * 0.42], [c[0] + 0.62, 0.04, z + L * 0.58]];
      P.head = [c[0] + 0.06, -0.02, P.head[2] - 0.02];
      return;
    }
    P.hR = [c[0] + 0.14, -0.14, z - 0.05]; P.hL = [c[0] + Math.min(0.62, 0.16 + L * 0.34), -0.04, z - 0.07];
    P.gun = [[c[0] - 0.02, -0.15, z - 0.02], [c[0] - 0.02 + L, -0.06, z]];
    P.head = [c[0] + 0.08, -0.04, P.head[2] - 0.03];
  };
  const recoil = () => { if (W.arm === 'bow') { P.hR[0] += 0.3; return; } for (const q of [P.gun[0], P.gun[1], P.hR, P.hL]) q[0] -= 0.05; P.gun[1][2] += 0.07; P.hL[2] += 0.03; P.head[0] -= 0.03; P.shR = [P.shR[0] - 0.04, P.shR[1], P.shR[2]]; };
  if (anim === 'idle' || anim === 'aim' || anim === 'fire' || anim === 'throw') {
    // Feet staggered and weight slightly over the lead leg, knees unlocked.
    upper(1.413, anim === 'idle' ? .025 : .085);
    for (const side of ['L','R']) {
      const sign = side === 'L' ? 1 : -1;
      const hip = P['hip'+side] = [0,.1*sign+.018,.925];
      const foot = P['foot'+side] = [.13*sign,.153*sign,.06];
      P['knee'+side] = hinge(hip,foot,.46,.44,[1,.18*sign,0]);
    }
    P.pelvis[1] = .018; P.shL[0] += .025; P.shR[0] -= .025;
    if (anim === 'aim' || anim === 'fire') { aimGun(1.4); if (anim === 'fire') recoil(); } else port();
    if (anim === 'throw') { carried([0.25, 0.26, 0.72], [0.3, 0, 1], 0.4, 0.5); P.hR = [-0.18, -0.26, 1.95]; P.elR = [-0.22, -0.26, 1.62]; P.nade = P.hR; }
  } else if (anim.startsWith('walk') || anim.startsWith('run')) {
    const run = anim.startsWith('run'), step = phase ?? +anim.slice(-1)/NWALK;
    const {height,shift,twist,roll=0,leanDelta=0} = (classic ? stridePose : fittedStride)(P, step, GAITS[run?'run':'walk'][0], run);
    const ph = 2*Math.PI*step;
    lean = classic ? (run ? .19 : .065) : (run ? .23 : .095)+leanDelta;
    upper(height + (run ? .45 : .49), lean);
    P.pelvis[1] = shift;
    for (const p of [P.head,P.chest,P.shL,P.shR]) p[1] += shift*.55;
    P.shL[0] += twist; P.shR[0] -= twist;
    P.shL[2] += roll; P.shR[2] -= roll;
    port();
    if (none) { const sw = Math.sin(ph) * (run ? 0.3 : 0.18); P.hL[0] -= sw; P.hR[0] += sw; }
    else { const sw = Math.sin(ph) * (run ? 0.035 : 0.015); for (const q of [P.gun[0], P.gun[1], P.hR, P.hL]) q[2] += sw; } // the arm swings the piece a little
  } else if (anim.startsWith('limp') || anim.startsWith('stagger')) {
    // A wounded man on his feet. limp: the hurt leg (L or R) stays stiff and takes a short stride,
    // the hips drop and lurch over it as it takes his weight, that hand on the thigh (field
    // dressing), the piece carried low in the other hand. stagger: a casualty shuffling, bent
    // over, a hand pressed to the wound in his body.
    const run = anim.startsWith('limprun'), stag = anim.startsWith('stagger'), bad = stag ? '' : anim.replace(/^limp(run)?/, '')[0];
    const ph = (phase ?? +anim.slice(-1) / NWALK) * Math.PI * 2 + 0.4, sb = bad === 'L' ? 1 : -1;
    const amp = stag ? 0.2 : run ? 0.5 : 0.32;
    for (const [side, sgn] of [['L', 1], ['R', -1]]) {
      const hurt = side === bad, o = side === 'L' ? 0 : Math.PI, A = amp * (hurt ? 0.6 : 1);
      const a = Math.sin(ph + o) * A, back = Math.max(0, -Math.cos(ph + o));
      const hipZ = (run ? 0.86 : stag ? 0.84 : 0.89);
      const hip = [0, 0.1 * sgn, hipZ], knee = [Math.sin(a) * 0.46, 0.11 * sgn, hipZ - Math.cos(a) * 0.46];
      const kb = a - (hurt ? 0.08 : (run ? 0.8 : 0.5) * (0.3 + back));
      P['hip' + side] = hip; P['knee' + side] = knee; P['foot' + side] = [knee[0] + Math.sin(kb) * 0.44, 0.12 * sgn, Math.max(0.05, knee[2] - Math.cos(kb) * 0.44)];
    }
    // weight on the hurt leg: hips drop, body lurches over it
    const load = bad ? Math.max(0, Math.cos(ph + (bad === 'L' ? 0 : Math.PI))) : Math.abs(Math.cos(ph)) * 0.5;
    const dip = (bad ? 0.06 : 0.03) * load, sway = bad ? sb * 0.07 * load : 0;
    lean = stag ? 0.3 : run ? 0.22 : 0.12;
    for (const q of [P.hipL, P.hipR, P.kneeL, P.kneeR]) { q[2] -= dip; q[1] += sway * (q === P.kneeL || q === P.kneeR ? 0.5 : 1); }
    upper((stag ? 1.22 : run ? 1.33 : 1.38) - dip, lean); for (const q of [P.chest, P.shL, P.shR, P.head, P.pelvis]) q[1] += sway * 1.3;
    const sg = stag ? -1 : -sb, c = P.chest; // sg: the side carrying the piece (+1 left)
    const good = [c[0] + 0.02, sg * 0.25, c[2] - 0.6];
    if (!none) { const d = nrm3([0.95, 0.04 * sg, -0.3]); P.gun = [along(good, d, -0.32), along(good, d, L - 0.32)]; }
    if (stag) { P.hL = [c[0] + 0.12, 0.04, c[2] - 0.3]; P.elL = [c[0] + 0.02, 0.24, c[2] - 0.32]; P.hR = good; P.dressing = [c[0] + 0.12, 0.0, c[2] - 0.28]; }
    else { const hand = [c[0] * 0.3 + 0.07, sb * 0.18, 0.75 - dip], hk = bad === 'L' ? 'hL' : 'hR'; P[hk] = hand; P[bad === 'L' ? 'hR' : 'hL'] = good; P.dressing = [0.07, sb * 0.13, 0.68 - dip]; }
    if (none) { P.hR = P.hR || good; }
    P.limp = true;
  } else if (anim === 'lower' || anim === 'brace') {
    // The overview sprites have two intermediate silhouettes. Feet are
    // planted during the descent, then the body tips forward over one knee.
    const low = anim === 'brace';
    P.hipL = [0,.11,low ? .34 : .735]; P.hipR = [0,-.09,low ? .34 : .735];
    P.footL = low ? [-.57,.21,.105] : [.34,.16,.055];
    P.footR = low ? [-.76,-.16,.095] : [-.36,-.16,.095];
    if (low) { P.toeL = [-.66,.28,.06]; P.toeR = [-.82,-.26,.06]; }
    P.kneeL = low ? [-.18,.44,.08] : hinge(P.hipL,P.footL,.46,.44,[1,.12,0]);
    P.kneeR = low ? [-.34,-.24,.08] : hinge(P.hipR,P.footR,.46,.44,[1,-.12,0]);
    upper(low ? .635 : 1.195,low ? .36 : .17);
    P.pelvis = [0,.01,P.hipL[2]];
    port();
    if (low) { P.hR = [.51,-.22,.06]; P.elR = [.32,-.26,.34]; }
  } else if (anim.startsWith('kneel')) {
    P.hipL = [0, .11, .515]; P.kneeL = [.45, .16, .49]; P.footL = [.43, .16, .06];
    P.hipR = [0, -.09, .515]; P.kneeR = [-.07, -.15, .071]; P.footR = [-.50, -.16, .16];
    P.toeL = [.56,.18,.054]; P.toeR = [-.54,-.238,.07];
    upper(1.005, .095); if (anim === 'kneel') port(); else { aimGun(1.05); if (anim === 'kneelFire') recoil(); }
  } else if (anim === 'prone' || anim.startsWith('crawl')) {
    P.hipL = [-0.22, 0.1, 0.13]; P.hipR = [-0.22, -0.1, 0.13];
    P.pelvis = [-0.2, 0, 0.14]; P.chest = [0.2, 0, 0.2]; P.shL = [0.22, 0.2, 0.2]; P.shR = [0.22, -0.2, 0.2]; P.head = [0.42, 0, 0.3];
    P.elL = [0.45, 0.26, 0.05]; P.elR = [0.38, -0.25, 0.05];
    P.hR = [0.36, -0.12, 0.2]; P.hL = [Math.min(0.68, 0.3 + L * 0.35), 0.02, 0.16];
    P.gun = [[0.2, -0.13, 0.22], [mg ? 1.35 : 0.2 + L, -0.04, mg ? 0.2 : 0.26]];
    if (mg) P.bipod = [[1.15, -0.04, 0.2], [1.17, -0.06, 0.02]];
    // The overview atlas and both levels of 3D kit share the same footfalls.
    if (anim==='prone') proneFeet(P);
    else crawlPose(P,phase ?? +anim.slice(-1)/NCRAWL,GAITS.crawl[0]);
    P.kneeL = hinge(P.hipL,P.footL,.46,.44,[0,1,-.14]);
    P.kneeR = hinge(P.hipR,P.footR,.46,.44,[0,-1,-.14]);
  } else if (anim === 'hurt') { // a casualty sitting propped on one arm, the other hand at the wound
    P.hipL = [0, 0.1, 0.16]; P.hipR = [0, -0.1, 0.16]; P.kneeL = [0.42, 0.14, 0.36]; P.footL = [0.78, 0.16, 0.06];
    P.kneeR = [0.46, -0.12, 0.14]; P.footR = [0.9, -0.15, 0.06];
    P.pelvis = [0, 0, 0.16]; P.chest = [-0.2, 0.02, 0.6]; P.shL = [-0.2, 0.22, 0.58]; P.shR = [-0.2, -0.18, 0.58]; P.head = [-0.22, 0.04, 0.82];
    P.elL = [-0.36, 0.3, 0.3]; P.hL = [-0.42, 0.32, 0.05]; P.elR = [-0.04, -0.24, 0.42]; P.hR = [0.06, -0.06, 0.4];
    P.gun = [[0.15, -0.5, 0.04], [0.15 + L * 0.95, -0.62, 0.04]]; P.hurt = true; P.dressing = [0.02, -0.08, 0.46];
  } else { // dead
    const B = anim === 'deadB';
    P.footL = [-0.95, B ? 0.05 : 0.3, 0.06]; P.footR = [-0.9, B ? -0.2 : -0.28, 0.06];
    P.kneeL = [B ? -0.3 : -0.5, B ? 0.3 : 0.18, 0.1]; P.kneeR = [-0.5, B ? 0.05 : -0.16, 0.1];
    P.hipL = [-0.08, 0.1, 0.12]; P.hipR = [-0.08, -0.1, 0.12];
    P.pelvis = [-0.06, 0, 0.12]; P.chest = [0.36, 0, 0.13]; P.shL = [0.38, 0.2, 0.12]; P.shR = [0.38, -0.2, 0.12]; P.head = [0.6, B ? 0.06 : 0, 0.12];
    P.hL = B ? [0.55, 0.36, 0.06] : [0.4, 0.72, 0.05]; P.hR = B ? [0.2, -0.38, 0.06] : [0.15, -0.66, 0.05];
    P.elL = B ? [0.5, 0.28, 0.07] : [0.42, 0.45, 0.06]; P.elR = B ? [0.22, -0.3, 0.07] : [0.28, -0.42, 0.06];
    P.gun = B ? [[-0.2, -0.65, 0.04], [-0.2 + L * 0.95, -0.85, 0.04]] : [[-0.4, 0.75, 0.04], [-0.4 + L * 0.9, 0.95, 0.04]];
    P.dead = true;
  }
  if (none) { delete P.gun; delete P.bipod; }
  if (!P.pelvis) P.pelvis = [lean * 0.2, 0, (P.hipL[2] + P.hipR[2]) / 2 + 0.03];
  for (const side of ['L','R']) if (!P['el'+side]) {
    P['el'+side] = hinge(P['sh'+side],P['h'+side],.316,.332,[-.36,side==='L' ? .52 : -.52,-1]);
  }
  return P;
}

// Light in sprite (screen) space, from the upper left, as the terrain's sun reads at the default view.
const LDIR = [-0.55, -0.83];
// A tapered capsule from A (radius ra) to B (radius rb), in screen pixels: two circles and their
// outer tangents. Leaves the path open for fill / stroke.
function capsule(g, A, B, ra, rb) {
  const dx = B[0] - A[0], dy = B[1] - A[1], l = Math.hypot(dx, dy);
  g.beginPath();
  if (l <= Math.abs(ra - rb) + 0.05) { const C = ra >= rb ? A : B; g.arc(C[0], C[1], Math.max(ra, rb), 0, 7); return; }
  const an = Math.atan2(dy, dx), th = Math.acos(clamp((ra - rb) / l, -1, 1));
  g.arc(A[0], A[1], ra, an + th, an + 2 * Math.PI - th); g.arc(B[0], B[1], rb, an - th, an + th); g.closePath();
}
// Fill style for a part: a band of light across it (lit edge toward LDIR, core, shadowed edge),
// a little darker near the ground (contact occlusion).
function shadeFill(g, p, gloss) {
  const [A, B] = [p.A, p.B], r = Math.max(p.ra, p.rb), dx = B[0] - A[0], dy = B[1] - A[1], l = Math.hypot(dx, dy);
  let nx = LDIR[0], ny = LDIR[1];
  if (l > 0.5) { nx = -dy / l; ny = dx / l; if (nx * LDIR[0] + ny * LDIR[1] < 0) { nx = -nx; ny = -ny; } nx = nx * 0.8 + LDIR[0] * 0.2; ny = ny * 0.8 + LDIR[1] * 0.2; }
  const mx = (A[0] + B[0]) / 2, my = (A[1] + B[1]) / 2, ao = p.ao, c = p.col;
  const gr = g.createLinearGradient(mx + nx * r, my + ny * r, mx - nx * r, my - ny * r);
  gr.addColorStop(0, rgb(c, (gloss ? 1.7 : 1.32) * ao)); gr.addColorStop(gloss ? 0.25 : 0.32, rgb(c, 1.04 * ao));
  gr.addColorStop(0.72, rgb(c, 0.8 * ao)); gr.addColorStop(1, rgb(c, 0.6 * ao));
  return gr;
}
// S: side uniform (sideStyles), W: weapon (see pose).
function drawFigure(g, ox, oy, S, W, anim, facingIdx) {
  const P = pose(anim, W), ppm = SPR.ppm;
  const al = facingIdx * Math.PI / 4, ca = Math.cos(al), sa = Math.sin(al);
  const sp = Math.sin(TUNE.pitch), cp = Math.cos(TUNE.pitch);
  const pr = (p) => { const r = p[0] * ca - p[1] * sa, f = p[0] * sa + p[1] * ca; return [ox + SPR.cw / 2 + r * ppm, oy + SPR.ch - SPR.anchor - (f * sp + p[2] * cp) * ppm, f * cp - p[2] * sp]; };
  // Body breadth shows face-on (|sa| = 1), its depth in profile; flat bodies show their breadth.
  const flatBody = P.dead || P.chest[2] < 0.4, breadth = flatBody ? 1 : Math.abs(sa);
  const across = (front, side) => side + (front - side) * breadth;
  const parts = [];
  // seg(a, b, width at a, width at b (m), colour, kind)
  const seg = (a, b, wa, wb, col, kind, bias = 0) => {
    const A = pr(a), B = pr(b), zm = (a[2] + b[2]) / 2;
    parts.push({ A, B, ra: wa * ppm / 2, rb: wb * ppm / 2, col, d: (A[2] + B[2]) / 2 + bias, kind, ao: 0.84 + 0.16 * clamp(zm / 0.9, 0, 1) });
  };
  const skin = S.skin || [192, 150, 118], lower = S.lower || S.trousers, pack = S.pack || S.kit, steel = [58, 58, 60], wood = S.stock || [104, 70, 42];
  // legs: thigh, shin (puttees, gaiters, leggings), boot to the toe
  for (const s of ['L', 'R']) {
    const hip = P['hip' + s], knee = P['knee' + s], foot = P['foot' + s];
    seg(hip, knee, 0.17, 0.125, S.trousers); seg(knee, foot, 0.12, 0.095, lower);
    const toe = P['toe'+s] || (P.dead ? [foot[0] - 0.02, foot[1], foot[2] + 0.1] : [foot[0] + 0.12, foot[1], Math.max(0.03, foot[2] - 0.02)]);
    seg([foot[0] - 0.03, foot[1], foot[2]], toe, 0.1, 0.085, S.boots, 'boot');
  }
  // hips, torso tapered from the chest to the waist, square shoulders, neck
  const hipW = across(0.3, 0.22), chestW = across(0.4, 0.27);
  seg(P.hipL, P.hipR, 0.18, 0.18, S.trousers, 'hips');
  const waist = lerp3(P.pelvis, P.chest, 0.08);
  seg(waist, P.chest, hipW, chestW, S.jacket, 'torso', -0.002);
  seg(P.shL, P.shR, 0.13, 0.13, S.jacket, 'shoulders', -0.003);
  const neckTop = lerp3(P.chest, P.head, 0.62);
  seg(lerp3(P.chest, P.head, 0.25), neckTop, 0.1, 0.09, skin, 'neck');
  seg(lerp3(P.chest, P.head, 0.12), lerp3(P.chest, P.head, 0.3), across(0.16, 0.13), 0.11, rgbK(S.jacket, 0.85), 'collar', -0.004);
  // pack (and blanket roll) on the back, haversack and canteen at the hip
  const hop = !!S.shield; // a shield (the classical era's hoplite; a pack's look, js/look.js): no pack
  const plate = S.armour === 'plate';
  if (!P.dead && !P.hurt && !hop && !S.noPack && !plate) {
    if (P.chest[2] > 0.5) {
      seg([P.chest[0] - 0.15, 0, P.chest[2] - 0.02], [P.chest[0] - 0.15, 0, P.chest[2] - 0.27], across(0.3, 0.16), across(0.28, 0.15), pack, 'pack');
      if (S.roll) seg([P.chest[0] - 0.17, 0.17, P.chest[2] + 0.04], [P.chest[0] - 0.17, -0.17, P.chest[2] + 0.04], 0.1, 0.1, S.roll, 'pack');
      seg([P.pelvis[0] - 0.08, -0.17, P.pelvis[2] + 0.06], [P.pelvis[0] - 0.08, -0.17, P.pelvis[2] - 0.06], 0.1, 0.09, rgbK(S.kit, 0.8), 'kit');
    } else seg([P.chest[0] - 0.05, 0, P.chest[2] + 0.12], [P.pelvis[0] + 0.1, 0, P.pelvis[2] + 0.12], 0.26, 0.22, pack, 'pack');
  }
  // arms: upper arm, forearm, cuff (facings), hand
  for (const s of ['L', 'R']) {
    const sh = P['sh' + s], el = P['el' + s], h = P['h' + s];
    seg(sh, el, 0.115, 0.095, S.jacket); seg(el, h, 0.095, 0.08, S.jacket);
    if (S.cuff) seg(lerp3(el, h, 0.7), h, 0.1, 0.095, S.cuff);
    seg(h, h, 0.085, 0.085, skin, 'hand');
  }
  // the weapon: wooden stock and fore-end with the barrel over them (long arms); MG with butt,
  // receiver, barrel jacket and magazine; SMG with its magazine; bayonet on a long arm
  if (P.gun) {
    const [b, m] = P.gun, at = k => lerp3(b, m, k), d = nrm3([m[0] - b[0], m[1] - b[1], m[2] - b[2]]);
    const dn = nrm3([d[0] * d[2], d[1] * d[2], d[2] * d[2] - 1]); // down, square to the barrel
    const mag = (k, len, w, col) => { const q = at(k); seg(q, along(q, dn, len), w, w * 0.9, col, 'gun', -0.001); };
    if (W.kind === 1) {
      seg(b, at(0.22), 0.075, 0.05, wood, 'gun'); seg(at(0.2), at(0.5), 0.085, 0.08, steel, 'gun'); seg(at(0.48), m, 0.05, 0.04, rgbK(steel, 0.9), 'gun');
      mag(0.36, 0.13, 0.06, rgbK(steel, 0.85));
    } else if (W.kind === 2) {
      seg(b, at(0.32), 0.06, 0.045, wood, 'gun'); seg(at(0.3), m, 0.055, 0.04, steel, 'gun'); mag(0.55, 0.17, 0.035, rgbK(steel, 0.8));
    } else if (W.arm === 'bow') { // the stave, bent away from him at the grip, and the string
      const mid = along(at(0.42), [Math.abs(d[2]) > 0.7 ? 1 : 0, 0, 0], 0.1);
      seg(b, mid, 0.025, 0.04, [120, 86, 52], 'gun'); seg(mid, m, 0.04, 0.022, [120, 86, 52], 'gun');
      seg(b, m, 0.008, 0.008, [214, 206, 180], 'steel', 0.002);
    } else if (hop || W.arm === 'long' || W.arm === 'shield') { // spear or pole: ash shaft, butt, iron head
      seg(b, at(0.06), 0.03, 0.04, [150, 112, 56], 'steel'); seg(at(0.05), at(0.9), 0.04, 0.035, [150, 118, 76], 'gun'); seg(at(0.89), m, 0.06, 0.012, [150, 152, 156], 'steel');
    } else {
      seg(b, at(0.3), 0.08, 0.045, wood, 'gun'); seg(at(0.28), at(0.9), 0.045, 0.036, wood, 'gun'); seg(at(0.3), m, 0.024, 0.022, steel, 'steel', -0.002);
    }
    if (W.kind === 0 && W.bay > 0) seg(m, along(m, d, W.bay), 0.025, 0.012, [178, 182, 188], 'steel');
  }
  if (hop) { // the shield before the left of the body (edge-on in profile); flat on the ground when he is:
    // round (the aspis, ~0.9 m across), or oval / kite, taller than wide (S.shieldShape)
    const oval = S.shieldShape === 'oval' || S.shieldShape === 'kite', R = oval ? 0.62 : 0.45, Rw = oval ? 0.3 : R, rim = oval ? rgbK(S.shield, 0.7) : [176, 128, 60];
    if (flatBody) { const c = [P.pelvis[0], 0.45, 0.06]; seg(c, c, 2 * Rw, 2 * Rw, rim, 'shield'); seg(c, c, 1.7 * Rw, 1.7 * Rw, S.shield, 'shield', -0.001); }
    else {
      const c = [P.chest[0] + 0.3, 0.14, Math.max(R, P.chest[2] - 0.22)], w = across(2 * Rw, 0.12), half = Math.max(0, R - w / 2);
      seg([c[0], c[1], c[2] + half], [c[0], c[1], c[2] - half], w, w, rim, 'shield', -0.004);
      seg([c[0], c[1], c[2] + half * 0.86], [c[0], c[1], c[2] - half * 0.86], w * 0.86, w * 0.86, S.shield, 'shield', -0.005);
    }
  }
  if (P.bipod) seg(P.bipod[0], P.bipod[1], 0.03, 0.03, [40, 40, 38], 'gun');
  if (P.nade) seg(P.nade, P.nade, 0.09, 0.09, [60, 66, 50], 'gun');
  if (P.dressing) seg(P.dressing, P.dressing, 0.1, 0.1, [226, 220, 204], 'dressing', -0.01);
  const H = pr(P.head);
  parts.push({ A: H, B: H, ra: 0.105 * ppm, rb: 0.105 * ppm, col: skin, d: H[2], kind: 'head', P3: P.head, ao: 1 });
  parts.sort((a, b) => b.d - a.d);
  // silhouette: every part a pixel larger in near-black, behind everything
  const DARK = 'rgba(18,16,11,0.92)';
  g.fillStyle = DARK;
  for (const p of parts) { capsule(g, p.A, p.B, p.ra + 1, p.rb + 1); g.fill(); if (p.kind === 'head') hat(g, p, S, pr, true); }
  // parts back to front: shaded fill, then a faint rim where one part lies over another
  g.lineJoin = 'round';
  for (const p of parts) {
    const metal = p.kind === 'gun' || p.kind === 'steel' || (plate && p.kind !== 'head' && p.kind !== 'neck' && p.kind !== 'hand');
    capsule(g, p.A, p.B, p.ra, p.rb);
    g.fillStyle = Math.max(p.ra, p.rb) > 1 ? shadeFill(g, p, metal || p.kind === 'boot') : rgb(p.col); g.fill();
    if (!metal && p.ra > 1.6) { g.strokeStyle = 'rgba(20,16,10,0.38)'; g.lineWidth = 0.8; g.stroke(); }
    if (p.kind === 'torso') torsoKit(g, p, S, P);
    if (p.kind === 'head') hat(g, p, S, pr, false);
  }
}
const rgbK = (c, k) => [c[0] * k, c[1] * k, c[2] * k];
// Belt, or crossbelts (Napoleonic), drawn over the torso part.
function torsoKit(g, p, S, P) {
  if (P.dead) return;
  const w = (p.ra + p.rb), dx = p.B[0] - p.A[0], dy = p.B[1] - p.A[1], l = Math.hypot(dx, dy) || 1, nx = -dy / l, ny = dx / l;
  const pt = (t, s) => { const r = lerp(p.ra, p.rb, t) * 0.92 * s; return [lerp(p.A[0], p.B[0], t) + nx * r, lerp(p.A[1], p.B[1], t) + ny * r]; };
  g.save(); capsule(g, p.A, p.B, p.ra, p.rb); g.clip();
  if (S.cross) { // shoulder to opposite hip, both ways
    g.strokeStyle = rgb(S.cross, 0.95); g.lineWidth = Math.max(1, w * 0.13);
    let a = pt(0.95, 1), b = pt(0.05, -1); g.beginPath(); g.moveTo(a[0], a[1]); g.lineTo(b[0], b[1]);
    a = pt(0.95, -1); b = pt(0.05, 1); g.moveTo(a[0], a[1]); g.lineTo(b[0], b[1]); g.stroke();
    g.fillStyle = 'rgba(214,190,120,0.9)'; const c = pt(0.5, 0); g.beginPath(); g.arc(c[0], c[1], Math.max(0.8, w * 0.06), 0, 7); g.fill(); // belt plate
  } else { // waist belt with pouches
    g.strokeStyle = rgb(S.kit, 0.85); g.lineWidth = Math.max(1.2, w * 0.13);
    const a = pt(0.1, 1.2), b = pt(0.1, -1.2); g.beginPath(); g.moveTo(a[0], a[1]); g.lineTo(b[0], b[1]); g.stroke();
    g.fillStyle = rgb(S.kit, 0.72);
    for (const s of [-0.55, 0.55]) { const c = pt(0.15, s); g.fillRect(c[0] - w * 0.07, c[1] - w * 0.06, w * 0.14, w * 0.13); }
  }
  g.restore();
}
// Headgear by shape (S.helm): helmets as a brim and a lit dome; a shako as a lit cylinder with
// peak, plate and plume. Pieces at the front are drawn after the crown when they face the viewer.
function hat(g, p, S, pr, outline) {
  const c = p.P3, ppm = SPR.ppm, sp = Math.sin(TUNE.pitch), type = S.helm || 'm1', H = S.helmet;
  if (type === 'bare') return;
  const at = (dx, dz) => pr([c[0] + dx, c[1], c[2] + dz]);
  const DARK = 'rgba(18,16,11,0.92)', e = outline ? 1 : 0;
  const ell = (q, rx, ry, col, part) => { // part: 0 full, 1 upper half, 2 lower half
    g.fillStyle = outline ? DARK : col; g.beginPath();
    if (part === 1) g.ellipse(q[0], q[1], rx + e, ry + e, 0, Math.PI, 0); else if (part === 2) g.ellipse(q[0], q[1], rx + e, ry + e, 0, 0, Math.PI); else g.ellipse(q[0], q[1], rx + e, ry + e, 0, 0, 7);
    g.fill();
  };
  const dome = (q, rx, hy) => {
    if (outline) return ell(q, rx, hy, null, 1);
    const grd = g.createRadialGradient(q[0] - rx * 0.35, q[1] - hy * 0.8, 0.5, q[0], q[1], rx * 1.1);
    grd.addColorStop(0, rgb(H, 1.45)); grd.addColorStop(1, rgb(H, 0.85));
    g.fillStyle = grd; g.beginPath(); g.ellipse(q[0], q[1], rx, hy, 0, Math.PI, 0); g.fill();
  };
  const line = (pts, w, col) => { g.strokeStyle = outline ? DARK : col; g.lineWidth = w + 2 * e; g.beginPath(); pts.forEach((q, i) => i ? g.lineTo(q[0], q[1]) : g.moveTo(q[0], q[1])); g.stroke(); };
  const front = at(0.1, 0)[2] < at(0, 0)[2];
  g.save();
  if (type === 'shako') {
    const b = at(0, 0.03), t = at(-0.01, 0.25), rb = 0.11 * ppm, rt = 0.126 * ppm;
    const peak = () => ell(at(0.1, 0.03), 0.075 * ppm, 0.05 * ppm * sp + 0.6, rgb(H, 0.7), 0);
    if (!front) peak();
    g.fillStyle = outline ? DARK : rgb(H, 0.95);
    g.beginPath(); g.moveTo(b[0] - rb - e, b[1]); g.lineTo(t[0] - rt - e, t[1]); g.lineTo(t[0] + rt + e, t[1]); g.lineTo(b[0] + rb + e, b[1]); g.closePath(); g.fill();
    ell(b, rb, rb * sp, rgb(H, 0.9), 2);
    if (!outline) { g.fillStyle = rgb(H, 1.5, 0.45); g.fillRect(lerp(b[0], t[0], 0.5) - rb * 0.6, t[1], Math.max(1, rb * 0.3), b[1] - t[1]); }
    ell(t, rt, rt * sp, rgb(H, 1.3), 0);
    if (front) { peak(); if (!outline) { const pl = at(0.11, 0.13); g.fillStyle = 'rgba(206,170,84,0.95)'; g.beginPath(); g.arc(pl[0], pl[1], Math.max(1, 0.03 * ppm), 0, 7); g.fill(); } }
    if (S.plume) line([at(0.07, 0.24), at(0.07, 0.33)], 0.045 * ppm, rgb(S.plume));
  } else if (type === 'kepi') { // a low cap, its flat crown tipped forward, a leather visor
    const b = at(0, 0.04), t = at(0.04, 0.16), rb = 0.105 * ppm, rt = 0.08 * ppm;
    const peak = () => ell(at(0.1, 0.035), 0.07 * ppm, 0.045 * ppm * sp + 0.5, 'rgba(26,22,18,0.95)', 0);
    if (!front) peak();
    g.fillStyle = outline ? DARK : rgb(H, 0.95);
    g.beginPath(); g.moveTo(b[0] - rb - e, b[1]); g.lineTo(t[0] - rt - e, t[1]); g.lineTo(t[0] + rt + e, t[1]); g.lineTo(b[0] + rb + e, b[1]); g.closePath(); g.fill();
    ell(b, rb, rb * sp, rgb(H, 0.85), 2);
    ell(t, rt, rt * sp, rgb(H, 1.2), 0);
    if (front) peak();
  } else if (type === 'corinthian') { // bronze helmet to the chin, a crest front to back
    const q = at(0, 0.0), rx = 0.12 * ppm;
    if (outline) ell(q, rx, 0.16 * ppm, null, 0);
    else { const grd = g.createRadialGradient(q[0] - rx * 0.35, q[1] - rx * 0.6, 0.5, q[0], q[1], rx * 1.3); grd.addColorStop(0, rgb(H, 1.5)); grd.addColorStop(1, rgb(H, 0.8)); g.fillStyle = grd; g.beginPath(); g.ellipse(q[0], q[1], rx, 0.16 * ppm, 0, 0, 7); g.fill(); }
    if (S.plume) line([at(-0.13, 0.12), at(0, 0.24), at(0.12, 0.14)], Math.max(1.2, 0.05 * ppm), rgb(S.plume));
  } else if (type === 'hood' || type === 'fur') { // a cloth hood over the head, or a fur cap
    const q = at(type === 'hood' ? -0.01 : 0.06, type === 'hood' ? 0.02 : 0.08), rx = (type === 'hood' ? 0.13 : 0.12) * ppm, ry = (type === 'hood' ? 0.14 : 0.09) * ppm;
    if (outline) ell(q, rx, ry, null, 0);
    else { const grd = g.createRadialGradient(q[0] - rx * 0.3, q[1] - ry * 0.5, 0.5, q[0], q[1], rx * 1.2); grd.addColorStop(0, rgb(H, 1.25)); grd.addColorStop(1, rgb(H, 0.82)); g.fillStyle = grd; g.beginPath(); g.ellipse(q[0], q[1], rx, ry, 0, 0, 7); g.fill(); }
  } else if (type === 'cap') {
    const b = at(0, 0.05), t = at(0, 0.11);
    if (!front) ell(at(0.1, 0.04), 0.06 * ppm, 0.04 * ppm * sp + 0.5, rgb(H, 0.7), 0);
    dome(b, 0.11 * ppm, b[1] - t[1] + 0.6);
    if (front) ell(at(0.1, 0.04), 0.06 * ppm, 0.04 * ppm * sp + 0.5, rgb(H, 0.7), 0);
  } else { // helmets
    const spec = { m1: [0.02, 0.15, 0.15, 0.1, 0], m35: [0, 0.132, 0.132, 0.1, 1], stahl: [0, 0.14, 0.14, 0.11, 2], brodie: [0.03, 0.2, 0.11, 0.1, 0], adrian: [0.02, 0.16, 0.12, 0.11, 0],
      bascinet: [-0.02, 0.12, 0.12, 0.2, 0], kettle: [0.03, 0.22, 0.11, 0.11, 0], pith: [0.02, 0.17, 0.13, 0.16, 0] }[type] || [0.02, 0.15, 0.15, 0.1, 0];
    const [bz, brimR, domeR, topZ, flare] = spec;
    const brim = at(0, bz), top = at(0, topZ), rx = brimR * ppm;
    ell(brim, rx, rx * sp, rgb(H, 0.8), 0);
    if (flare) ell([brim[0], brim[1] + 1], rx * (flare > 1 ? 1.08 : 1.02), rx * sp * 1.1 + flare, rgb(H, 0.8), 2);
    dome(brim, domeR * ppm * (type === 'm1' ? 0.8 : 1), (brim[1] - top[1]) + (flare ? 1.2 : 0.6));
    if (type === 'adrian') line([at(0.09, 0.09), at(0, 0.135), at(-0.09, 0.09)], Math.max(1, 0.025 * ppm), rgb(H, 1.3));
    if (type === 'pickel') line([at(0, 0.1), at(0, 0.2)], Math.max(1, 0.025 * ppm), 'rgba(200,190,150,1)');
    if (type === 'bascinet') line([at(-0.02, 0.17), at(-0.03, 0.24)], Math.max(1, 0.03 * ppm), rgb(H, 1.1)); // the pointed skull
  }
  g.restore();
}

// One cell per (slot, animation, facing); a slot is a side's uniform with one weapon kind.
function buildSoldierAtlas(look) {
  const sp = Math.sin(TUNE.pitch), cp = Math.cos(TUNE.pitch);
  let reach = 1.35, tall = 0;
  for (const sl of look.slots) if (sl.W.kind === 0) {
    reach = Math.max(reach, 0.25 + sl.W.len + sl.W.bay);
    if (sl.W.carry === 'shoulder') tall = Math.max(tall, (0.85 + sl.W.len + sl.W.bay) * cp);
  }
  const maxT = Math.min(4096, gl.getParameter(gl.MAX_TEXTURE_SIZE) || 4096);
  // Resolution: the most pixels per metre (PPM_MAX down to PPM_MIN) at which every slot fits one
  // texture, so few uniforms × weapons get sharper figures close up.
  const fit = ppm => {
    const cw = Math.ceil(2 * (reach + 0.12) * ppm / 4) * 4, anchor = Math.ceil((reach * sp + 0.25) * ppm);
    const ch = anchor + Math.ceil((Math.max(1.75 * cp + 0.35, 1.45 * cp + reach * sp, tall) + 0.12) * ppm);
    const cols = Math.floor(maxT / cw);
    return { ppm, cw, ch, anchor, cols, cap: Math.floor(cols * Math.floor(maxT / ch) / (NA * 8)) };
  };
  let F = fit(PPM_MIN);
  for (let ppm = PPM_MAX; ppm > PPM_MIN; ppm -= 2) { const f = fit(ppm); if (f.cap >= look.slots.length) { F = f; break; } }
  Object.assign(SPR, { ppm: F.ppm, cw: F.cw, ch: F.ch, anchor: F.anchor, cols: F.cols });
  const maxSlots = F.cap;
  if (look.slots.length > maxSlots) { // too many uniforms × weapons for one texture: extra slots fall back to their side's first
    for (let i = 0; i < look.pslot.length; i++) if (look.pslot[i] >= maxSlots) { const s = look.slots[look.pslot[i]].side; look.pslot[i] = Math.max(0, look.slots.findIndex(q => q.side === s)); if (look.pslot[i] >= maxSlots) look.pslot[i] = 0; }
    look.slots.length = maxSlots;
  }
  const n = look.slots.length * NA * 8, rows = Math.ceil(n / SPR.cols);
  const cv = document.createElement('canvas'); cv.width = SPR.cols * SPR.cw; cv.height = rows * SPR.ch;
  const g = cv.getContext('2d');
  const t0 = performance.now();
  look.slots.forEach((sl, s) => { for (let a = 0; a < NA; a++) for (let f = 0; f < 8; f++) {
    const idx = (s * NA + a) * 8 + f;
    drawFigure(g, (idx % SPR.cols) * SPR.cw, Math.floor(idx / SPR.cols) * SPR.ch, sl.S, sl.W, ANIMS[a], f);
  } });
  console.log(`figure atlas: ${look.slots.length} slots × ${NA} poses × 8 facings at ${SPR.ppm} px/m, ${cv.width}×${cv.height} px, ${(performance.now() - t0).toFixed(0)} ms`);
  return cv;
}

// Scenery atlas: shelf packer.
function makeAtlas(W, H) {
  const cv = document.createElement('canvas'); cv.width = W; cv.height = H;
  const g = cv.getContext('2d'); let x = 2, y = 2, rowH = 0; const items = {};
  return {
    cv, g, items,
    add(name, w, h, draw, meta = {}) {
      w = Math.ceil(w); h = Math.ceil(h);
      if (x + w + 2 > W) { x = 2; y += rowH + 8; rowH = 0; }
      if (y + h > H) throw new Error('atlas full');
      g.save(); g.translate(x, y); draw(g, w, h); g.restore();
      // 8 px gutters and half-texel insets keep neighbours from bleeding in at lower mip levels
      items[name] = { u0: (x + 0.5) / W, v0: (y + 0.5) / H, u1: (x + w - 0.5) / W, v1: (y + h - 0.5) / H, w, h, ...meta };
      x += w + 8; rowH = Math.max(rowH, h);
      return items[name];
    },
  };
}
// Draws a lit cluster of foliage blobs. pts: [{x,y,z,r,nx,ny,nz,col}] in sprite metres (x right, y away, z up).
function paintBlobs(g, pts, ppm, ox, oy) {
  const sp = Math.sin(TUNE.pitch), cp = Math.cos(TUNE.pitch);
  const L = [-0.62, 0.32, 0.72]; const ll = Math.hypot(...L); L[0] /= ll; L[1] /= ll; L[2] /= ll;
  for (const p of pts) p.d = p.y * cp - p.z * sp;
  pts.sort((a, b) => b.d - a.d);
  for (const p of pts) {
    const sx = ox + p.x * ppm, sy = oy - (p.y * sp + p.z * cp) * ppm;
    const lam = Math.max(0, p.nx * L[0] + p.ny * L[1] + p.nz * L[2]);
    const k = (0.42 + 0.78 * lam) * p.k;
    const r = p.r * ppm;
    g.fillStyle = rgb(p.col, k * 0.72); g.beginPath(); g.arc(sx + r * 0.15, sy + r * 0.15, r, 0, 7); g.fill();
    g.fillStyle = rgb(p.col, k); g.beginPath(); g.arc(sx, sy, r * 0.82, 0, 7); g.fill();
    if (p.snow && p.nz > 0.15) { g.fillStyle = `rgba(240,244,250,${clamp((p.nz - 0.15) * 1.6, 0, 0.95)})`; g.beginPath(); g.ellipse(sx - r * 0.1, sy - r * 0.3, r * 0.75, r * 0.45, 0, 0, 7); g.fill(); }
  }
}
function treeSprite(atlas, name, kind, H, seed, B) {
  const ppm = 9, sp = Math.sin(TUNE.pitch), cp = Math.cos(TUNE.pitch);
  const rnd = (i) => h2(seed, i);
  let crownR, pts = [], trunkTop;
  if (kind === 'pine') {
    crownR = H * 0.2; trunkTop = H * 0.25;
    const tiers = Math.round(H / 1.1);
    for (let t = 0; t < tiers; t++) {
      const z = trunkTop + (H - trunkTop) * t / tiers, rr = crownR * (1 - t / tiers) * (0.85 + 0.3 * rnd(t)) + 0.3;
      const nb = Math.max(4, Math.round(rr * 7));
      for (let b = 0; b < nb; b++) {
        const a = b / nb * 6.283 + rnd(t * 31 + b) * 0.8, rad = rr * (0.55 + 0.45 * rnd(t * 17 + b * 3));
        const nx = Math.cos(a), ny = Math.sin(a);
        pts.push({ x: nx * rad, y: ny * rad, z: z - rad * 0.25, r: 0.32 + rr * 0.12, nx: nx * 0.7, ny: ny * 0.7, nz: 0.55, col: mix3(B.pine, [20, 30, 24], rnd(b + 99 * t) * 0.35), k: 0.8 + 0.3 * (t / tiers), snow: B.snow });
      }
    }
    pts.push({ x: 0, y: 0, z: H, r: 0.3, nx: 0, ny: 0, nz: 1, col: B.pine, k: 1, snow: B.snow });
  } else { // broadleaf tree, bush or hedge clump: ellipsoid of leaf clusters
    const wide = kind === 'hedge' ? 1.25 : kind === 'bush' ? 1.15 : 1;
    crownR = kind === 'tree' ? H * (0.3 + 0.08 * rnd(1)) : H * 0.5 * wide;
    trunkTop = kind === 'tree' ? H - crownR * 1.7 : 0.2;
    const cz = kind === 'tree' ? H - crownR : H * 0.48;
    const nb = Math.round(clamp(crownR * crownR * 9, 30, 260));
    const lobes = []; for (let l = 0; l < 5; l++) lobes.push([gauss(rnd(300 + l), rnd(400 + l)) * crownR * 0.35, gauss(rnd(500 + l), rnd(600 + l)) * crownR * 0.35, (rnd(700 + l) - 0.3) * crownR * 0.5, crownR * (0.55 + 0.25 * rnd(800 + l))]);
    for (let b = 0; b < nb; b++) {
      const lo = lobes[b % 5];
      let u = rnd(b * 3 + 1) * 2 - 1, th = rnd(b * 3 + 2) * 6.283, rr = Math.cbrt(0.35 + 0.65 * rnd(b * 3 + 3));
      const s = Math.sqrt(1 - u * u), nx = s * Math.cos(th), ny = s * Math.sin(th), nz = u;
      const x = lo[0] + nx * lo[3] * rr * wide, y = lo[1] + ny * lo[3] * rr * wide, z = cz + lo[2] + nz * lo[3] * rr * (kind === 'tree' ? 0.95 : 0.9);
      if (z < 0.15) continue;
      const cl = Math.hypot(x, y, z - cz) || 1;
      pts.push({ x, y, z, r: crownR * (0.13 + 0.07 * rnd(b + 77)) + 0.1, nx: x / cl, ny: y / cl, nz: (z - cz) / cl, col: mix3(kind === 'hedge' ? B.hedge : B.leaf, B.leaf2, rnd(b + 55)), k: 0.75 + 0.35 * rr, snow: B.snow });
    }
  }
  const halfW = crownR * 1.2 + 0.6;
  const topZ = H + 0.6, botF = crownR * 1.2;
  const w = halfW * 2 * ppm, h = (topZ * cp + botF * sp * 2) * ppm;
  const anchorPx = botF * sp * ppm + 2;
  return atlas.add(name, w, h, (g, W, Hh) => {
    const ox = W / 2, oy = Hh - anchorPx;
    if (kind === 'tree' || kind === 'pine') { // trunk
      g.strokeStyle = rgb(B.trunk, 0.55); g.lineCap = 'round'; g.lineWidth = Math.max(2, H * 0.035 * ppm) + 1.5;
      g.beginPath(); g.moveTo(ox, oy); g.lineTo(ox, oy - trunkTop * cp * ppm - 4); g.stroke();
      g.strokeStyle = rgb(B.trunk); g.lineWidth = Math.max(1.5, H * 0.035 * ppm);
      g.beginPath(); g.moveTo(ox, oy); g.lineTo(ox, oy - trunkTop * cp * ppm - 4); g.stroke();
    }
    paintBlobs(g, pts, ppm, ox, oy);
  }, { wm: w / ppm, hm: h / ppm, anchor: anchorPx / h, crown: crownR, H });
}
// putImageData ignores the canvas transform, so pixel-built sprites are placed at the atlas slot by hand.
const putAt = (g, img) => { const m = g.getTransform(); g.putImageData(img, m.e, m.f); };
function fxSprites(atlas, B) {
  const radial = (stops) => (g, w, h) => { const gr = g.createRadialGradient(w / 2, h / 2, 0, w / 2, h / 2, w / 2); for (const [o, c] of stops) gr.addColorStop(o, c); g.fillStyle = gr; g.fillRect(0, 0, w, h); };
  atlas.add('shadow', 64, 64, radial([[0, 'rgba(0,0,0,0.85)'], [0.55, 'rgba(0,0,0,0.6)'], [1, 'rgba(0,0,0,0)']]));
  atlas.add('soft', 64, 64, radial([[0, 'rgba(255,255,255,1)'], [0.4, 'rgba(255,255,255,0.55)'], [1, 'rgba(255,255,255,0)']]));
  // map dot: a filled side-coloured disc with a dark rim, for men too small to see at true scale
  atlas.add('dot', 32, 32, (g, w) => { g.fillStyle = 'rgba(0,0,0,0.85)'; g.beginPath(); g.arc(w / 2, w / 2, w / 2 - 1, 0, 7); g.fill(); g.fillStyle = '#fff'; g.beginPath(); g.arc(w / 2, w / 2, w / 2 - 5.5, 0, 7); g.fill(); });
  atlas.add('ring', 64, 64, (g, w) => { g.strokeStyle = 'rgba(0,0,0,0.9)'; g.lineWidth = 15; g.beginPath(); g.arc(w / 2, w / 2, w / 2 - 8, 0, 7); g.stroke(); g.strokeStyle = '#fff'; g.lineWidth = 8; g.stroke(); });
  atlas.add('flash', 64, 64, (g, w) => {
    const c = w / 2; const gr = g.createRadialGradient(c, c, 0, c, c, c); gr.addColorStop(0, 'rgba(255,255,235,1)'); gr.addColorStop(0.25, 'rgba(255,214,120,0.9)'); gr.addColorStop(1, 'rgba(255,120,30,0)');
    // An irregular hot core and soft bloom read as a short exposure at
    // aerial scale. Keep the source local to the recorded muzzle/impact.
    g.fillStyle = gr;
    g.globalAlpha = .43;
    g.fillRect(0,0,w,w);
    g.globalAlpha = 1;
    g.beginPath();
    for (let k=0;k<48;k++) {
      const angle=k*Math.PI/24, r=c*(.24+.34*h2(k,3));
      g.lineTo(c+Math.cos(angle)*r,c+Math.sin(angle)*r);
    }
    g.fill();
  });
  for (let v = 0; v < 3; v++) atlas.add('puff' + v, 96, 96, (g, w) => { // smoke/dust puff: noisy soft blob, lit from upper left
    const img = g.createImageData(w, w), c = w / 2;
    for (let j = 0; j < w; j++) for (let i = 0; i < w; i++) {
      const dx = (i - c) / c, dy = (j - c) / c, r = Math.hypot(dx, dy);
      const n = fbm(i * 0.07 + v * 13, j * 0.07 - v * 7, 4);
      const a = clamp((1 - r * r * 1.1) * (0.55 + n * 0.9) - 0.15, 0, 1);
      const lit = clamp(0.78 + (-dx - dy) * 0.22 + (n - 0.5) * 0.4, 0.45, 1.15);
      const o = (j * w + i) * 4; img.data[o] = img.data[o + 1] = img.data[o + 2] = clamp(lit * 222, 0, 255); img.data[o + 3] = a * 255;
    }
    putAt(g, img);
  });
  atlas.add('scorch', 64, 64, (g, w) => {
    const img = g.createImageData(w, w), c = w / 2;
    for (let j = 0; j < w; j++) for (let i = 0; i < w; i++) { const dx = (i - c) / c, dy = (j - c) / c, r = Math.hypot(dx, dy), n = fbm(i * 0.12, j * 0.12, 3); const a = clamp((1 - r) * 1.6 * (0.5 + n) - 0.2, 0, 0.95); const o = (j * w + i) * 4; img.data[o] = 30; img.data[o + 1] = 24; img.data[o + 2] = 18; img.data[o + 3] = a * 255; }
    putAt(g, img);
  });
  atlas.add('dot', 16, 16, radial([[0, 'rgba(255,255,255,1)'], [0.6, 'rgba(255,255,255,0.9)'], [1, 'rgba(255,255,255,0)']]));
  // cast shadow of a wall: u along the wall, v from its foot (bottom row) to the tip of the shadow (top)
  atlas.add('wshadow', 64, 32, (g, w, h) => {
    const img = g.createImageData(w, h);
    for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) {
      const u = (i + 0.5) / w, v = 1 - (j + 0.5) / h;
      const a = smooth(0, 0.12, u) * smooth(1, 0.88, u) * (0.95 - 0.35 * v) * smooth(1, 0.72, v);
      img.data[(j * w + i) * 4 + 3] = clamp(a, 0, 1) * 255;
    }
    putAt(g, img);
  });
  atlas.add('shock', 64, 64, radial([[0, 'rgba(255,255,255,0)'], [0.62, 'rgba(255,255,255,0)'], [0.86, 'rgba(255,255,255,0.9)'], [1, 'rgba(255,255,255,0)']]));
}

export { AI, GAITS, NA, NCRAWL, NWALK, SPR, gaitPhase, buildSoldierAtlas, fxSprites, makeAtlas, pose, treeSprite, wkind };
