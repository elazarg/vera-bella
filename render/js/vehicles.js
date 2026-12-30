// Vehicles (replay `platforms`, `ptrack`, `pshots`, `pstat`, `ptask`; render/SCHEMA.md, docs/14, docs/15).
//
// Each vehicle is a small lit mesh rebuilt every frame at true scale (or enlarged in readable
// mode): hull, tracks and running gear, turret (turned to its recorded bearing) with mantlet
// and gun, hatches (open with the man's head out when the record says so). Silhouettes are by
// type (including the Centurion, T-55 and T-62) inside
// the hull and turret boxes of the replay. Paint by nation (olive drab; dark yellow with green
// and brown), a dark hulk when knocked out, burnt when it burned. Decoration from the record:
// shadow, dust and track wear when moving, muzzle flash, blast and smoke on firing, tracer,
// sparks where rounds strike, fire and a smoke column when burning. Hit marks at their points,
// coloured by result (perforated red, stopped amber, bounced pale blue), when zoomed in; at
// overview zoom a map symbol with status badges (overlay canvas). The inspector text of a
// vehicle: its commander's task and target (`ptask`) and its last shot, crew by seat, parts,
// ammunition, the hit list; a selected vehicle shows a faint aim line to its target.
import { BIO, LOOK, M, SCENE, Selection, TER } from './state.js';
import { indexImpacts, impactsAt, latestImpacts, lossAt, lossRule, lossState, platformStateAt, seatsAtLoss } from './impacts.js';
import { SIDES, TUNE } from './config.js';
import { clamp, fmtT, fmtTick, h2, lerp, rgb } from './math.js';
import { PS, personAt, sampleAt } from './query.js';
import { vehicles, mark as markField, pickMark } from './field-markers.js';
import { cam, depth, project, pixelsPerMetre } from './camera.js';
import { gl, texFromCanvas } from './gl.js';
import { groundZ } from './scene.js';
import { MeshBuilder, cross, freeVAO, meshVAO, nrm } from './mesh.js';
import { buildMarks, buildModel, freeModel, isPostwarTank } from './models.js';
import { ARMOUR_UNIT, armourSurface, tankDetail } from './vehicle-detail.js';
import { tankFittings } from './tank-fittings.js';
import { trackMotion } from './track-motion.js';
import { SHM } from './shadow.js';
import { pushFigure } from './figures.js';
import { drawCarriage, gunAt, gunRows, isGun } from './atguns.js';

const D2R = Math.PI / 180;
const MOB = /Engine|Transmission|Track/, FIRE = /MainGun|TurretRing/;

// ---------------------------------------------------------------------------------------------
// Replay data: per-vehicle state records, shots, aboard intervals (built once per replay).
function prep() {
  if (M.vx && M.vx.src === M) return M.vx;
  const P = M.platforms || [], n = P.length, X = { src: M, pst: P.map(() => []), shots: P.map(() => []), task: P.map(() => []), motion: [], stateAt: [], spec: [], aboard: new Map(), crew0: [] };
  X.impacts = indexImpacts(P,M.events);
  for (const r of M.pstatRaw || []) { const [t, k, speed, crew, hatch, comps, ammo] = r; if (k < n) X.pst[k].push({ t, speed, crew, hatch, comps, ammo }); }
  for (const s of M.pshotsRaw || []) { const [t, k, mount, by, round, fx, fy, ax, ay, tk, tid] = s; if (k < n) X.shots[k].push({ t, mount, by, round, fx, fy, ax, ay, tk: tk || '', tid: tid ?? -1 }); }
  // the commander's task and target (docs/15; absent in older files)
  for (const r of M.ptaskRaw || []) { const [t, k, why, tk, tid, tx, ty, observer] = r; if (k < n) X.task[k].push({ t, why, tk, tid, tx, ty, observer }); }
  // launches of guided missiles by launcher (replay `missiles`, docs/66): their flight is drawn from its track, not as a shell's tracer
  X.msl = P.map(() => []); for (const m of M.missiles || []) if (m.platform < n) X.msl[m.platform].push(m.launched);
  P.forEach((v, k) => {
    // records missing (a replay written before pstat): crew from the static list, hatches shut
    if (!X.pst[k].length) X.pst[k].push({ t: 0, speed: 0, crew: v.crew.map(c => c[1]), hatch: v.crew.map(() => 0), comps: v.components.map(() => 'O').join(''), ammo: [] });
    X.pst[k][0].t = Math.min(0, X.pst[k][0].t);
    seatsAtLoss(X.pst[k],v.loss);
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
    const o = 1 + k * 5, first = [Infinity, Infinity, Infinity, Infinity];
    for (let s = 0; s < M.ptrack.length; s++) {
      const a = M.ptrack[s];
      for (let q = 1; q <= 3; q++) if (a[o + 4] >= q && first[q] === Infinity) first[q] = a[0];
    }
    if (v.loss) {
      for (let q = 1; q <= lossState(v.loss); q++) first[q] = Math.min(first[q],v.loss.t);
    }
    X.motion[k] = trackMotion(M.ptrack, o); X.stateAt[k] = first; X.spec[k] = specOf(v);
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

function trackSampleAt(t) {
  const tr = M.ptrack;
  let lo = 0, hi = tr.length; while (lo < hi) { const m = (lo + hi) >> 1; if (tr[m][0] <= t) lo = m + 1; else hi = m; }
  return Math.max(0, lo - 1);
}

// Static practice targets can be inspected but are excluded from force counts.
export function vehicleCategory(k, t, sample=M.ptrack[trackSampleAt(t)]) {
  const v = M.platforms[k];
  if (v.target) return 'target';
  if (!sample) return 'unseen';
  return platformStateAt(v,t,sample[1 + k * 5 + 4]) >= 1 ? 'lost' : 'remaining';
}

export function vehicleTally(t) {
  const tally = [[0, 0], [0, 0]];
  const sample = M.ptrack[trackSampleAt(t)];
  if (!sample) return tally;
  M.platforms.forEach((v, k) => {
    const status = vehicleCategory(k,t,sample);
    if (status === 'target') return;
    const side = tally[v.side] ??= [0,0];
    side[0]++;
    if (status === 'lost') side[1]++;
  });
  return tally;
}

// Pose of vehicle k at time t: [x, y, heading, turret bearing, state] (between the 1 s samples).
function poseAt(k, t) {
  const tr = M.ptrack; if (!tr.length) return null;
  const i = trackSampleAt(t);
  const a = tr[i], b = tr[Math.min(i + 1, tr.length - 1)];
  const o = 1 + k * 5, f = b[0] > a[0] ? clamp((t - a[0]) / (b[0] - a[0]), 0, 1) : 0;
  const ang = (u, v) => {
    let d = (v - u) % (2 * Math.PI);
    if (d > Math.PI) d -= 2 * Math.PI;
    if (d < -Math.PI) d += 2 * Math.PI;
    return u + d * f;
  };
  return [lerp(a[o], b[o], f), lerp(a[o + 1], b[o + 1], f), ang(a[o + 2], b[o + 2]), ang(a[o + 3], b[o + 3]), platformStateAt(M.platforms[k],t,a[o + 4])];
}
function distAt(k, t, d = prep().motion[k].distance) {
  const tr = M.ptrack; if (!tr.length) return 0;
  const i = trackSampleAt(t), j = Math.min(i + 1, tr.length - 1), f = tr[j][0] > tr[i][0] ? clamp((t - tr[i][0]) / (tr[j][0] - tr[i][0]), 0, 1) : 0;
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
  centurion: [[0, .90, .64, .50, .94, -.63, -1, .74], [.36, .96, .66, .53, 1, -.62, -1, .74], [.85, .66, .52, .36, .85, -.61, -.94, .64], [1, .54, .45, .25, .76, -.55, -.88, .58]],
  t55: [[0, .90, .60, .38, .92, -.40, -.95, .53], [.24, 1, .63, .42, 1, -.43, -1, .6], [.70, .81, .50, .32, .86, -.33, -.83, .50], [1, .42, .30, .20, .59, -.30, -.55, .36]],
  t62: [[0, .91, .63, .47, .96, -.49, -.99, .58], [.25, 1, .66, .48, 1, -.49, -1, .62], [.72, .80, .55, .40, .89, -.43, -.92, .56], [1, .45, .39, .23, .65, -.38, -.73, .45]],
  r35: [[0, .84, .5, .18, .94, -.4, -.93, .54], [.3, 1, .54, .27, 1, -.44, -1, .51],
    [.83, .82, .47, .31, .80, -.44, -.87, .48], [1,.62,.27,.24,.67,-.33,-.72,.35]],
  apx: [[.06,.84,.39,.37,.91,-.42,-.94,.52], [.17,.95,.47,.43,1,-.44,-1,.55],
    [.71,.83,.42,.38,.89,-.43,-.97,.52], [.79,.74,.37,.38,.79,-.42,-.88,.49]],
  box: [[0, 1, 1, 1, 1, -1, -1, 1], [1, .9, .9, .9, .9, -.9, -.9, .9]],
  // Welded turret shells use all eight corners. Leave room for side
  // lockers, the bustle rack and cheek armour inside the replay width.
  m1: [[.11,.87,.20,.43,.835,-.74,-.967,.76], [.22,.914,.203,.45,.858,-.78,-1,.77],
    [.86,.785,.20,.348,.829,-.73,-.985,.744], [1,.70,.18,.32,.77,-.71,-.96,.723]],
  t72: [[0, .92, .66, .46, .97, -.46, -.98, .62], [.3, 1, .68, .46, 1, -.47, -1, .64], [.75, .76, .54, .36, .86, -.40, -.86, .52], [1, .40, .34, .20, .56, -.32, -.58, .38]],
  bmp1: [[.13,1,.9,.6,1,-.6,-1,.9], [.29,1,.86,.51,1,-.54,-1,.85], [1,.63,.4,.3,.69,-.3,-.67,.46]],
  bradley: [[.12,.91,.32,.55,.9,-.72,-.98,.85], [.41,1,.32,.63,.99,-.78,-1,.89],
    [.93,.743,.28,.43,.84,-.65,-.876,.78], [1,.684,.27,.38,.786,-.635,-.83,.762]],
};
// Models drawn in detail, by look id (the replay's `look`, or `lookOfName`): the spec over the box.
const LOOK_SPEC = {
  sherman75: () => ({ kind: 'sherman', paint: 'od', tw: 0.42, f: 1.02, wheels: { n: 6, r: 0.26, style: 'vvss' }, tur: TUR.sherman75, gun: { len: 2.55, r: 0.06, brake: 0 }, cupola: 'split' }),
  sherman76: () => ({ kind: 'sherman', paint: 'od', tw: 0.42, f: 1.02, wheels: { n: 6, r: 0.26, style: 'vvss' }, tur: TUR.sherman76, gun: { len: 3.45, r: 0.055, brake: 0 }, cupola: 'vision' }),
  stug: (t, v, c) => ({ kind: 'stug', paint: 'dg', tw: 0.4, f: c + 0.55, wheels: { n: 6, r: 0.27, style: 'plain' }, skirts: true, tur: null, gun: { len: 3.0, r: 0.05, brake: 0.1 }, mantlet: 'saukopf' }),
  panther: (t, v, c) => ({ kind: 'panther', paint: 'dg', tw: 0.66, f: c + 0.62, wheels: { n: 8, r: 0.42, style: 'interleaved' }, skirts: true, tur: TUR.panther, gun: { len: 4.6, r: 0.055, brake: 0.11 }, mantlet: 'round' }),
  tiger: (t, v, c) => ({ kind: 'tiger', paint: 'dg', tw: 0.72, f: c + 0.62, wheels: { n: 8, r: 0.4, style: 'interleaved' }, tur: TUR.tiger, gun: { len: 4.1, r: 0.07, brake: 0.13 }, mantlet: 'flat' }),
  pz4: (t, v, c) => ({ kind: 'pz4', paint: 'dg', tw: 0.4, f: c + 0.55, wheels: { n: 8, r: 0.235, style: 'pairs' }, skirts: true, tskirts: true, tur: TUR.pz4, gun: { len: 3.0, r: 0.05, brake: 0.1 }, mantlet: 'box' }),
  centurion: (t, v, c, L) => ({ kind: 'centurion', paint: 'stone', tw:v.hull.width_m*.179, f:c+.49*v.hull.height_m, wheels:{ n:6, r:L*.051 }, skirts:true, tur:TUR.centurion, gun:{ len:L*.47, r:.06, collar:.36 } }),
  t55: (t, v, c, L) => ({ kind: 't55', paint: 'olive', tw:v.hull.width_m*.174, f:c+.52*v.hull.height_m, wheels:{ n:5, r:L*.065 }, tur:TUR.t55, gun:{ len:L*.50, r:.055, collar:.85 } }),
  t62: (t, v, c, L) => ({ kind:'t62', paint:'sage', tw:v.hull.width_m*.173, f:c+.51*v.hull.height_m, wheels:{ n:5, r:L*.062 }, tur:TUR.t62, gun:{ len:L*.55, r:.064, collar:.59 } }),
  m1a1: (t, v, c, L) => ({ kind:'m1', paint:'sand', tw:v.hull.width_m*.173, f:c+.505*v.hull.height_m, wheels:{ n:7, r:L*.042 }, skirts:true, tur:TUR.m1, gun:{ len:L*.49, r:.077, collar:.43, jacket:true } }),
  t72: (t, v, c, L) => ({ kind:'t72', paint:v.side===0 ? 'sand' : 'iraq', tw:v.hull.width_m*.16, f:c+.50*v.hull.height_m, wheels:{ n:6, r:L*.054 }, skirts:true, tur:TUR.t72, gun:{ len:L*.61, r:.077, collar:.61, jacket:true } }),
  bmp1: (t, v, c, L) => ({ kind:'bmp', paint:v.side===0 ? 'sand' : 'iraq', tw:v.hull.width_m*.102, f:c+.43*v.hull.height_m, wheels:{ n:6, r:L*.041 }, tur:TUR.bmp1, gun:{ len:L*.247, r:.051 } }),
  bradley: (t, v, c, L) => ({ kind:'bradley', paint:'sand', tw:v.hull.width_m*.163, f:c+.441*v.hull.height_m, wheels:{ n:6, r:L*.047 }, skirts:true, tur:TUR.bradley, gun:{ len:L*.263, r:.026, brake:'flash' } }),
  r35: () => ({ kind:'r35', paint:'french', tw:.27, f:.91, wheels:{ n:5, r:.225 }, tur:TUR.r35, gun:{ len:.52, r:.037, brake:'' } }),
  h39: (t,v) => ({ kind:'h39', paint:/\(f\)/i.test(v.type) ? 'dg' : 'french', tw:.295, f:.923, wheels:{ n:6, r:.202 }, tur:TUR.r35, gun:{ len:.759, r:.036 } }),
  b1bis: () => ({ kind:'b1bis', paint:'french', tw:.50, f:1.91, wheels:{ n:16, r:.127 }, tur:TUR.apx, gun:{ len:.98, r:.043 } }),
  d2: () => ({ kind:'d2', paint:'french', tw:.35, f:1.33, wheels:{ n:14, r:.123 }, tur:TUR.apx, gun:{ len:.98, r:.043 } }),
  rhomboid: () => ({ kind: 'rhomboid', paint: 'solomon', skirts: false, gun: { len: 1.75, r: 0.04, brake: '' } }), // rhomboid tanks of 1916-18 (models.js rhomboid)
};
LOOK_SPEC.mk1 = LOOK_SPEC.mk2 = LOOK_SPEC.mk4 = LOOK_SPEC.mk5 = LOOK_SPEC.rhomboid;
const FRENCH_TANKS = new Set(['r35','h39','b1bis','d2']);
// The fallback: a pattern on the type and name (replays without `look`), in the order they were tried.
function lookOfName(t, v) {
  if (/\br[ -]?35\b/.test(t) && v.turret) return 'r35';
  if (/\bh[ -]?39\b/.test(t) && v.turret) return 'h39';
  if (/\bb[ -]?1\s*bis\b/.test(t) && v.turret) return 'b1bis';
  if (/\bchar\s+d[ -]?2\b/.test(t) && v.turret) return 'd2';
  if (/m4|sherman/.test(t)) return /76/.test(t) ? 'sherman76' : 'sherman75';
  if (/stug|sturmgesch/.test(t)) return 'stug';
  if (/panther/.test(t)) return 'panther';
  if (/tiger/.test(t)) return 'tiger';
  if (/pz.*iv|panzer ?iv|pzkpfw ?iv/.test(t)) return 'pz4';
  if (/\bcenturion\b/.test(t)) return 'centurion';
  if (/\bt[- ]?55\b/.test(t)) return 't55';
  if (/\bt[- ]?62\b/.test(t)) return 't62';
  if (/\bt[- ]?72/.test(t)) return 't72';
  if (/\bbmp[- ]?1?\b/.test(t)) return 'bmp1';
  if (/bradley|\bm[23]a[123]\b/.test(t)) return 'bradley';
  if (/abrams|\bm1a[12]\b/.test(t)) return 'm1a1';
  if (/\bm(ar)?k\.? ?(i|ii|iii|iv|v)\b/.test(t) && !v.turret) return 'rhomboid';
  return null;
}
function specOf(v) {
  const t = (v.type + ' ' + v.name).toLowerCase();
  const L = v.hull.length_m, W = v.hull.width_m, c = v.hull.clearance_m, T = c + v.hull.height_m, hw = W / 2;
  const S = { kind: 'box', paint: v.side === 1 ? 'dg' : 'od', tw: Math.min(0.45, W * 0.16), f: c + (T - c) * 0.45, wheels: { n: 5, r: 0.3, style: 'plain' }, skirts: false, tskirts: false, gun: { len: 2.8, r: 0.055, brake: 0 }, mantlet: 'box', hull: null, tur: TUR.box, cupola: 'round' };
  // The model: the replay's `look` (a model the viewer draws in detail) or `shape` (the family)
  // when the platform carries them (render/SCHEMA.md "platforms", proposed V3), else a pattern on
  // the type name (older replays; a type the patterns do not know is a plain box with its turret).
  const look = LOOK_SPEC[v.look] ? v.look : v.shape === 'rhomboid' && !v.turret ? 'rhomboid' : v.shape && v.shape !== 'turreted' ? null : lookOfName(t, v);
  if (look && (v.turret || !FRENCH_TANKS.has(look))) Object.assign(S, LOOK_SPEC[look](t, v, c, L));
  if (isGun(v)) Object.assign(S, { kind: 'atgun', paint: v.side === 1 ? 'dg' : 'od', tur: null, skirts: false }); // towed gun (js/atguns.js)
  if (!v.turret) S.tur = null;
  const f = S.f, hi = hw - S.tw, R = (z, xf, xr, w, cf = 0, cr = 0) => [z, xf, xr, w, cf, cr];
  const g = (d, h) => Math.tan(d * D2R) * h; // run of a plate laid back d degrees over a rise h
  switch (S.kind) {
    case 'b1bis':
      S.lower = [R(c,.402*L,-.423*L,hi-.04,.08,.06), R(.93,.476*L,-.482*L,hi,.08,.08),
        R(1.37,.465*L,-.482*L,hi,.07,.06), R(f,.329*L,-.456*L,hi,.07,.05)];
      S.upper = [R(f,.329*L,-.456*L,hi,.07,.05), R(T-.224,.292*L,-.45*L,hi,.08,.08),
        R(T-.19,.276*L,-.073*L,hi,.09,.08), R(T,.228*L,-.059*L,hi-.016,.11,.11)];
      break;
    case 'd2':
      S.lower = [R(c,.383*L,-.407*L,hi-.06,.09,.06), R(.87,.485*L,-.47*L,hi,.08,.07),
        R(f,.474*L,-.478*L,hi,.09,.08)];
      S.upper = [R(f,.474*L,-.478*L,hi+.117,.13,.10), R(T-.401,.356*L,-.452*L,hi+.112,.13,.1),
        R(T-.363,.338*L,-.139*L,hi+.098,.16,.125), R(T,.251*L,-.106*L,hi+.041,.18,.18)];
      break;
    case 'h39':
      S.lower = [R(c,.376*L,-.376*L,hi-.044), R(c+.185,.449*L,-.423*L,hi), R(f,.465*L,-.443*L,hi)];
      S.upper = [R(f,.465*L,-.445*L,hw-.06), R(f+.093,.454*L,-.436*L,hw-.069),
        R(T-.096,.332*L,-.397*L,hw-.142), R(T-.031,.284*L,-.367*L,hw-.194), R(T,.259*L,-.194*L,hw-.246)];
      break;
    case 'r35':
      S.lower = [R(c, L*.36, -L*.392, hi-.05), R(c+.26, L*.451, -L*.445, hi), R(f,L*.455,-L*.461,hi)];
      S.upper = [R(f, L*.461,-L*.464,hw-.032), R(f+.08,L*.446,-L*.45,hw-.038),
        R(T-.19,L*.343,-L*.395,hw-.122), R(T-.06,L*.301,-L*.185,hw-.174), R(T,L*.26,-L*.145,hw-.25)];
      break;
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
    case 'centurion':
    case 't62':
    case 't72':
    case 't55': {
      // The bins and thin fenders overhang a considerably narrower armour
      // box. Retain the replay's roof height, turret ring and crew stations.
      const cent = S.kind==='centurion';
      S.lower = [R(c,.398*L,-.415*L,hi-.12,.17,.13),
        R(c+.12,.425*L,-.44*L,hi-.054,.14,.08), R(f,.49*L,-.472*L,hi-.04,.11,.07)];
      S.upper = [R(f,.49*L,-.472*L,hi+.105,.15,.074),
        R(f+.082,.477*L,-.471*L,hi+.114,.13,.07),
        R(T-.114,(cent ? .342 : .361)*L,-.457*L,hi+.092,.12,.08),
        R(T,(cent ? .312 : .321)*L,-.449*L,hi+.056,.09,.06)];
      break;
    }
    case 'm1':
      S.lower = [R(c,.368*L,-.424*L,hi-.17,.12,.1), R(f,.466*L,-.48*L,hi-.07,.13,.07)];
      S.upper = [R(f,.466*L,-.48*L,hw-.133,.16,.07), R(f+.195,.492*L,-.482*L,hw-.11,.16,.07),
        R(T,.198*L,-.48*L,hw-.156,.152,.084)]; break;
    case 'bmp':
      S.lower = [R(c,.345*L,-.455*L,hi-.141,.16,.085), R(f,.494*L,-.473*L,hi-.049,.13,.05)];
      S.upper = [R(f,.494*L,-.473*L,hw-.062,.30,.05), R(T,.237*L,-.473*L,hw-.204,.14,.06)]; break;
    case 'bradley':
      S.lower = [R(c,.36*L,-.478*L,hi-.123,.11,.05), R(f,.49*L,-.478*L,hi-.034,.11,.05)];
      S.upper = [R(f,.49*L,-.478*L,hw-.129,.18,.05), R(T,.236*L,-.478*L,hw-.163,.175,.046)]; break;
    default: S.lower = [R(c, L / 2 - 0.2, -L / 2 + 0.2, hi), R(f, L / 2, -L / 2, hi)]; S.upper = [R(f, L / 2, -L / 2, hw - 0.02), R(T, L / 2 - 0.15, -L / 2 + 0.05, hw - 0.06, 0.05, 0.05)];
  }
  S.T = T; S.L = L; S.W = W;
  S.sharedTank = isPostwarTank(S) || FRENCH_TANKS.has(S.kind);
  return S;
}
// Surface of a ring stack at height z: front x, rear x, half width (hit marks sit on the shape).
function surfAt(rings, z) {
  if (z <= rings[0][0]) return rings[0];
  for (let i = 1; i < rings.length; i++) if (z <= rings[i][0]) { const a = rings[i - 1], b = rings[i], f = (z - a[0]) / Math.max(1e-6, b[0] - a[0]); return a.map((v, j) => lerp(v, b[j], f)); }
  return rings[rings.length - 1];
}

// ---------------------------------------------------------------------------------------------
// Drawing: each vehicle's static parts (models.js) under its matrices, and a small dynamic mesh
// for what changes (hatch lids open or shut), rebuilt per frame in world coordinates.
const DYN = new MeshBuilder(4096); let dynVAO = null;
const mul = (A, B) => { const R = new Array(12); for (let r = 0; r < 3; r++) { for (let c = 0; c < 4; c++) R[r * 4 + c] = A[r * 4] * B[c] + A[r * 4 + 1] * B[4 + c] + A[r * 4 + 2] * B[8 + c] + (c === 3 ? A[r * 4 + 3] : 0); } return R; };
const rotZ = (a, tx = 0, ty = 0, tz = 0) => { const c = Math.cos(a), s = Math.sin(a); return [c, -s, 0, tx, s, c, 0, ty, 0, 0, 1, tz]; };
const ap = (A, p) => [A[0] * p[0] + A[1] * p[1] + A[2] * p[2] + A[3], A[4] * p[0] + A[5] * p[1] + A[6] * p[2] + A[7], A[8] * p[0] + A[9] * p[1] + A[10] * p[2] + A[11]];
const an = (A, n) => { const x = A[0] * n[0] + A[1] * n[1] + A[2] * n[2], y = A[4] * n[0] + A[5] * n[1] + A[6] * n[2], z = A[8] * n[0] + A[9] * n[1] + A[10] * n[2], l = Math.hypot(x, y, z) || 1; return [x / l, y / l, z / l]; };
const col4 = A => new Float32Array([A[0], A[4], A[8], 0, A[1], A[5], A[9], 0, A[2], A[6], A[10], 0, A[3], A[7], A[11], 1]); // 3x4 row-major -> 4x4 column-major

// Paint by nation; scheme 1: three-tone over dark yellow, 2: winter whitewash,
// 3: Solomon's four colours (1916), 4: Renault camouflage.
const PAINT = {
  french: [.32, .35, .23], od: [0.3, 0.31, 0.2], dg: [0.6, 0.52, 0.35], solomon: [0.56, 0.52, 0.42],
  stone: [0.51, 0.47, 0.36], olive: [0.30, 0.34, 0.235], sage: [0.34, 0.37, 0.27],
  sand: [.584, .482, .327], iraq: [.479, .432, .304], // 1991: US CARC tan 686; Iraqi sand-olive
};
function paintOf(k, S, st, t) {
  const first = prep().stateAt[k];
  const paint = Array.isArray(M.platforms[k].paint) ? M.platforms[k].paint : null;
  let scheme = paint ? 0 : S.paint === 'french' ? 4 : S.paint === 'dg' ? 1 : S.paint === 'solomon' ? 3 : 0;
  if (BIO.snow && h2(k, 21) < 0.7) scheme = 2;
  const burn = st.destroyed ? 1 : st.burning ? clamp((t - first[2]) / 25, 0, 1) : 0;
  let col = paint ? paint.map(c => c / 255) : PAINT[S.paint] || PAINT.od;
  if (!paint && isPostwarTank(S)) {
    const fade=h2(k,135)-.5;
    col=col.map((c,j)=>c+fade*[.052,.046,.022][j]);
  }
  return { col, scheme, burn, ko: st.ko && !burn ? 0.35 : 0 };
}
// Dust and mud by the season's ground.
function wearOf() {
  const mud = BIO.mud ? 0.75 : BIO.snow ? 0.45 : /autumn|winter|late/i.test(BIO.label || '') ? 0.5 : 0.3;
  return [BIO.snow ? 0.1 : 0.4, mud, BIO.snow ? 1 : 0];
}

// At viewing distance the terrain is two triangles per cell (scene.js).
// Sample their actual planes, especially at ridges where a bilinear height
// interpolated under the hull centre can leave both tracks in the air.
function contactHeight(x,y) {
  const {cell,nx,ny,height} = TER;
  const u=clamp(x/cell,0,nx-1.0001), v=clamp(y/cell,0,ny-1.0001);
  const i=Math.floor(u), j=Math.floor(v), a=u-i, b=v-j, k=j*nx+i;
  const z = a+b<=1 ? height[k]*(1-a-b)+height[k+1]*a+height[k+nx]*b
    : height[k+nx+1]*(a+b-1)+height[k+1]*(1-b)+height[k+nx]*(1-a);
  return z*TUNE.zEx;
}

// One vehicle's draws for this frame. Returns where things are for effects: { H, Tm, G, draws }.
function buildMesh(k, v, S, pose, t, st, rec, sc, sel, detail, { closeAt, fineAt }) {
  const [x, y, hd, tb] = pose, g = groundZ(x, y), T0 = S.T;
  const lengthPx = S.L * sc * pixelsPerMetre(x,y,g);
  const close = detail && lengthPx >= closeAt, postwar = isPostwarTank(S);
  const md = model(k, close && (S.sharedTank || S.kind === 'rhomboid'));
  // tilt with the ground under the hull (exaggerated relief, as drawn)
  const c = Math.cos(hd), s = Math.sin(hd), ex = S.L * 0.4, ey = S.W * 0.4;
  let dzx, dzy, baseZ=g;
  const tracks = md.gear?.config;
  const gauge = tracks ? tracks.y0+tracks.tw*.5 : md.halfGauge ?? (S.W-S.tw)*.5-.025;
  if ((postwar || tracks) && cam.field && lengthPx>28) {
    // Least-squares plane through the front, centre and rear of each run.
    const a=S.L*.315*sc, b=gauge*sc;
    const h=(u,v)=>contactHeight(x+c*u-s*v,y+s*u+c*v);
    const fl=h(a,b), fr=h(a,-b), cl=h(0,b), cr=h(0,-b), rl=h(-a,b), rr=h(-a,-b);
    dzx=clamp((fl+fr-rl-rr)/(4*a),-.4,.4);
    dzy=clamp((fl+cl+rl-fr-cr-rr)/(6*b),-.4,.4);
    baseZ=(fl+fr+cl+cr+rl+rr)/6-.018*sc;
  } else {
    dzx=clamp((groundZ(x+c*ex,y+s*ex)-groundZ(x-c*ex,y-s*ex))/(2*ex),-.4,.4);
    dzy=clamp((groundZ(x-s*ey,y+c*ey)-groundZ(x+s*ey,y-c*ey))/(2*ey),-.4,.4);
  }
  // Orthonormal axes keep wheels round and hold the turret perpendicular
  // to the deck on a hillside. The horizontal bearing stays as recorded.
  const forward = nrm([c,s,dzx]);
  const up = nrm([-c*dzx+s*dzy, -s*dzx-c*dzy, 1]);
  const left = cross(up,forward);
  const H = [forward[0]*sc, left[0]*sc, up[0]*sc, x,
             forward[1]*sc, left[1]*sc, up[1]*sc, y,
             forward[2]*sc, left[2]*sc, up[2]*sc, baseZ];
  if (md.atgun) return gunMesh(k, v, S, pose, t, st, H, md, sel, detail);
  const shot = lastShot(k, t, 0), recoil = shot && t - shot.t < 0.35 ? (1 - (t - shot.t) / 0.35) * 0.3 : 0;
  let Tm = null;
  if (v.turret && md.turret) Tm = mul(H, rotZ(tb - hd, v.turret.ring_x_m, 0, T0));
  const ga = md.gunAt, onT = Tm && !md.casemate, G = mul(onT ? Tm : H, [1, 0, 0, ga[0] - recoil, 0, 1, 0, ga[1], 0, 0, 1, ga[2]]);
  if (!detail) return { H, Tm, G }; // the flash, dust and smoke still use these frames
  const P = paintOf(k, S, st, t), motion = prep().motion[k];
  const phase = distAt(k, t, motion.forward) / sc;
  // The yaw contribution uses the local model gauge, independent of map scale.
  const trackTurn = distAt(k, t, motion.angle) * gauge;
  const photo = close && (postwar || md.gear || md.rhomboid);
  const fine = photo && lengthPx >= fineAt;
  const U = { paint: P.col, veh: [P.scheme, P.burn, P.ko, (k * 7.31) % 10], hl: sel && !cam.field ? 1.18 : 1, phase, trackTurn,
    surface: photo ? clamp((lengthPx / closeAt - 1) * 2 + 0.15, 0, 1) : 0,
    fine: fine ? clamp((lengthPx - fineAt) / 62 + 0.2, 0, 1) : 0,
    turretContact: fine && Tm ? [v.turret.ring_x_m, v.turret.length_m * 0.43, v.turret.width_m * 0.43, T0] : null,
    turretAngle: tb - hd };
  const hullMatrix = col4(H);
  const draws = [{ o: md.hull, M: hullMatrix, zoff: 0, U }];
  if (fine && !md.rhomboid) {
    const key = JSON.stringify([S.kind, S.L, S.W, S.T]);
    if (!LIVE.fittings.has(key)) LIVE.fittings.set(key, tankFittings(S,tracks));
    draws.push({ o: LIVE.fittings.get(key), M: hullMatrix, zoff: 0, U });
  }
  if (md.gear) {
    const gear = md.gear;
    if (close && !gear.near) {
      gear.near = gear.buildNear();
      LIVE.hasNear = true;
      console.log(`vehicle close running gear: ${S.kind}, ${gear.near.count / 3} triangles`);
    }
    draws.push({ o: close ? gear.near : gear.base, M: hullMatrix, zoff: 0, U });
  }
  if (Tm) draws.push({ o: md.turret, M: col4(Tm), zoff: T0, U });
  draws.push({ o: md.gunMesh, M: col4(G), zoff: (onT ? T0 : 0) + ga[2], U });
  // hatches: lids shut flush, or open and standing up with the man's head and shoulders out
  const slots = v.slots || [];
  const crewCol = (v.side === 1 ? [0.16, 0.16, 0.17] : [0.42, 0.38, 0.27]);
  slots.forEach((sl, si) => {
    if (!sl[3]) return;
    const onTur = sl[1] === 'Turret', A = onTur ? Tm : H; if (!A) return;
    const [sx, sy] = sl[2], open = !!rec.hatch[si], who = rec.crew[si], cmd = sl[0] === 'commander';
    const base = md.hz[si] ?? (onTur ? v.turret.height_m : T0);
    const eye = who >= 0 && open && sl[4] > 0 ? (onTur ? sl[4] - T0 : sl[4]) : 0;
    const fig = eye > 0 && FIGON && LOOK.crewSlot && LOOK.crewSlot[v.side] !== undefined;
    DYN.set(A); hatch(sx, sy, base, open, cmd ? 0.6 : 0.52, P, fig ? 0 : eye, crewCol, v.side, cmd,
      close && (postwar || (cmd && md.gear)));
    if (fig) { // the man standing in the hatch, as a 3D figure (forearms on the rim)
      // The figure stands upright even if the hatch is on a slope.
      const p = ap(A, [sx, sy, base]);
      p[2] += (eye-base-1.64)*sc;
      pushFigure(LOOK.crewSlot[v.side], p[0], p[1], p[2], onTur ? tb : hd, sc, sel ? 1.15 : 1, 'crew', 0, 0, t, -1, (k * 3 + si) % 7);
    }
  });
  return { H, Tm, G, draws, U };
}
// A towed gun's draws: the upper carriage and barrel at the barrel's heading, the lower carriage
// (wheels, trail legs) along the trail into DYN, all lowered into its pit when dug in.
function gunMesh(k, v, S, pose, t, st, H, md, sel, detail) {
  const r = gunAt(k, t); if (r && r.sink) H[11] -= r.sink;
  const shot = lastShot(k, t, 0), recoil = shot && t - shot.t < 0.3 ? (1 - (t - shot.t) / 0.3) * 0.55 : 0;
  const ga = md.gunAt, G = mul(H, [1, 0, 0, ga[0] - recoil, 0, 1, 0, ga[1], 0, 0, 1, ga[2]]);
  if (!detail) return { H, Tm: null, G };
  const P = paintOf(k, S, st, t), col = P.burn ? P.col.map(q => q * 0.25) : P.col.map(q => q * (1 - P.ko * 0.3));
  drawCarriage(DYN, H, k, v, md.atgun, pose, t, col);
  const U = { paint: P.col, veh: [P.scheme, P.burn, P.ko, (k * 7.31) % 10], hl: sel ? 1.18 : 1, phase: 0 };
  return { H, Tm: null, G, draws: [{ o: md.hull, M: col4(H), zoff: 0, U }, { o: md.gunMesh, M: col4(G), zoff: ga[2], U }], U };
}
// A hatch at (x, y) on a roof at z: shut, a lid; open, the lid stands up behind it; head: eye
// height of a man out of it (0: nobody), drawn as head and shoulders in his crew dress.
// The commander's cupola and the detailed cast hatch rims have round lids.
function hatch(x, y, z, open, size, P, head, crewCol, side, cmd, detailed) {
  const r = cmd ? size / 2 : 0.2, hw = 0.17, round = cmd || detailed;
  const lid = P.col.map(q => q * (P.burn ? 0.25 : 0.95));
  DYN.mat(9);
  if (!open) {
    DYN.push(T3(x, y, z));
    if (round) DYN.tube([0, 0, -0.01], [0, 0, 0.035], r, r * 0.94, 14, lid); else DYN.box(-r, r, -hw, hw, -0.01, 0.03, lid, 0.012);
    if (detailed) {
      const steel=lid.map(q=>q*.55);
      DYN.tube([-r,-.09,.039],[-r,.09,.039],.026,.026,7,steel);
      DYN.tube([r*.46,-.072,.081],[r*.46,.072,.081],.013,.013,6,steel);
      for (const y of [-.072,.072]) DYN.tube([r*.46,y,.027],[r*.46,y,.087],.014,.014,6,steel);
    }
    DYN.pop(); return;
  }
  DYN.mat(1); DYN.push(T3(x, y, z + 0.004));
  if (round) DYN.tube([0, 0, -0.02], [0, 0, 0.005], r * 0.98, r * 0.98, 14, [0.03, 0.03, 0.03]); else DYN.box(-r * 0.92, r * 0.92, -hw * 0.9, hw * 0.9, -0.02, 0.006, [0.03, 0.03, 0.03]);
  DYN.pop();
  DYN.mat(9); DYN.push(T3(x - r - 0.02, y, z));
  const a=detailed ? .57 : Math.PI/2, c=Math.cos(a), s=Math.sin(a);
  DYN.push([c,0,s,0, 0,1,0,0, -s,0,c,0]); // lid folds back clear of the crew
  if (round) DYN.tube([-r, 0, 0], [-r, 0, 0.035], r, r * 0.94, 14, lid); else DYN.box(-2 * r, 0, -hw, hw, 0, 0.03, lid, 0.012);
  if (detailed) {
    const dark=lid.map(q=>q*.61);
    DYN.tube([-.016,-.136,0],[-.016,.136,0],.035,.035,8,dark);
    DYN.tube([-r,0,.035],[-r,0,.049],r*.81,r*.8,14,dark);
    const b=-1.4*r;
    DYN.tube([b,-.077,.094],[b,.077,.094],.012,.012,6,lid);
    for (const y of [-.077,.077]) DYN.tube([b,y,.02],[b,y,.101],.014,.014,6,lid);
  }
  DYN.pop(); DYN.pop();
  if (head > 0) { // head and shoulders (the man stands in the hatch)
    DYN.mat(7); DYN.push(T3(x, y, 0));
    DYN.tube([0, 0, z - 0.1], [0, 0, head - 0.18], 0.2, 0.22, 10, crewCol, { rings: [[0, 0.17], [0.7, 0.2], [0.9, 0.21], [1, 0.12]] });
    DYN.mat(8); DYN.ellipsoid([0.02, 0, head - 0.05], 0.095, 0.085, 0.115, 10, 6, [0.72, 0.55, 0.43]);
    DYN.mat(9); DYN.ellipsoid([0.0, 0, head + 0.0], 0.125, 0.115, 0.11, 12, 4, side === 1 ? [0.12, 0.12, 0.13] : [0.36, 0.3, 0.2], 0, 1);
    DYN.pop();
  }
}
const T3 = (x, y, z) => [1, 0, 0, x, 0, 1, 0, y, 0, 0, 1, z];

// Share geometry across matching postwar and French tanks. Individually marked
// meshes on other vehicles remain separate.
// Include every replay dimension or attachment that changes the generated geometry.
function tankGeometryKey(v, S) {
  return JSON.stringify([S.kind, v.hull.length_m, v.hull.width_m, v.hull.height_m, v.hull.clearance_m,
    v.turret.length_m, v.turret.width_m, v.turret.height_m,
    v.mounts?.map(([,part,pos,kind]) => [part,pos,kind]),
    v.slots?.map(([role, part, pos, hatch]) => [role, part, pos, hatch])]);
}
function vehicleCache(src = null) {
  return { src, models: [], entries: [], gear: new Map(), fittings: new Map(), markTex: null, hasNear: false };
}
let LIVE = vehicleCache();
function freeFittings() {
  for (const mesh of LIVE.fittings.values()) freeVAO(mesh);
  LIVE.fittings.clear();
}
function resetModels() {
  for (const { base, near } of LIVE.entries) { freeModel(base); freeModel(near); }
  for (const { base, near } of LIVE.gear.values()) { freeVAO(base); freeVAO(near); }
  freeFittings();
  if (LIVE.markTex) gl.deleteTexture(LIVE.markTex);
  LIVE = vehicleCache(M.sceneKey || M); // (a live run's windows share their scene: js/live.js)
}
function model(k, close = false) {
  if (LIVE.src !== (M.sceneKey || M)) {
    resetModels();
    LIVE.markTex = texFromCanvas(buildMarks(M.platforms || []));
    const shared = new Map(), specs = prep().spec, t0 = performance.now();
    let tris = 0;
    (M.platforms || []).forEach((v, j) => {
      const S = specs[j], key = S.sharedTank ? tankGeometryKey(v, S) : j;
      let entry = shared.get(key);
      if (!entry) {
        entry = { base: buildModel(v, j, S, LIVE.gear), near: null };
        shared.set(key, entry);
        LIVE.entries.push(entry);
        tris += entry.base.tris;
      }
      LIVE.models[j] = entry;
    });
    for (const { base } of LIVE.gear.values()) tris += base.count / 3;
    const sharedGear = LIVE.gear.size ? ` and ${LIVE.gear.size} shared running gear mesh${LIVE.gear.size === 1 ? '' : 'es'}` : '';
    console.log(`vehicle models: ${LIVE.models.length} vehicles, ${LIVE.entries.length} base meshes${sharedGear}, ${tris} triangles, ${(performance.now() - t0).toFixed(0)} ms`);
  }
  const entry = LIVE.models[k];
  if (!close) return entry.base;
  if (!entry.near) {
    entry.near = buildModel(M.platforms[k], k, prep().spec[k], LIVE.gear, true);
    LIVE.hasNear = true;
    console.log(`vehicle close mesh: ${prep().spec[k].kind}, ${entry.near.tris} triangles`);
  }
  return entry.near;
}
// ---------------------------------------------------------------------------------------------
function lastShot(k, t, mount) {
  const L = prep().shots[k]; let best = null;
  let lo = 0, hi = L.length; while (lo < hi) { const m = (lo + hi) >> 1; if (L[m].t <= t) lo = m + 1; else hi = m; }
  for (let i = lo - 1; i >= 0 && t - L[i].t < 5; i--) if (mount === undefined || L[i].mount === mount) { best = L[i]; break; }
  return best;
}
// Muzzle of mount m in world coordinates (via the frames built for the mesh).
function muzzleOf(v, S, fr, m, k) {
  const mt = (v.mounts || [])[m];
  if (!mt) return ap(fr.H, [S.L / 2, 0, S.T]);
  if (mt[3] === 'gun') { const md = model(k), g = md.gun; if (md.rhomboid && Math.abs(md.gunAt[1] - mt[2][1]) > 0.3) return ap(fr.H, [mt[2][0] + g.len, mt[2][1], mt[2][2]]); // a fixed sponson gun
    if (mt[1] === 'Hull' && md.hullMuzzle) return ap(fr.H, md.hullMuzzle);
    return ap(fr.G, [g.len + (g.brake === 'double' ? 0.4 : 0), 0, 0]); }
  const A = mt[1] === 'Turret' && fr.Tm ? fr.Tm : fr.H;
  return ap(A, [mt[2][0] + 0.15, mt[2][1], mt[2][2]]);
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
let FIGON = false;
export function buildVehicles(C) {
  DYN.reset(); FR.length = 0; FIGON = !!C.fig3d;
  if (!M.platforms?.length) {
    if (LIVE.src !== (M.sceneKey || M)) resetModels();
    return;
  }
  prep();
  const fidelity = tankDetail();
  if (LIVE.fittings.size && fidelity.fineAt === Infinity) freeFittings();
  if (LIVE.hasNear && fidelity.closeAt === Infinity) {
    for (const entry of LIVE.entries) { freeModel(entry.near); entry.near = null; }
    for (const gear of LIVE.gear.values()) { freeVAO(gear.near); gear.near = null; }
    LIVE.hasNear = false;
  }
  const { lines, dec, add, alp, fx, A, effS, t, wind } = C, pxm = cam.zoom * Math.min(2, window.devicePixelRatio || 1);
  const dust = BIO.dust, icons = !document.body.classList.contains('noui');
  M.platforms.forEach((v, k) => {
    if (C.belief && C.belief.vehicle !== k) return;
    const pose = poseAt(k, t); if (!pose) return;
    const S = prep().spec[k], st = statusAt(k, t), rec = recAt(k, t), sc = vehScale(v, C.k), sel = icons && Selection.veh === k, hov = icons && Selection.vhover === k;
    const [x, y, hd] = pose, g = groundZ(x, y), L = S.L * sc, W = S.W * sc, c = Math.cos(hd), s = Math.sin(hd);
    const [sx, sy] = project(x, y, g);
    // Leave room for the barrel and nearby cast shadows as vehicles pass the edge of the view.
    const scale = pixelsPerMetre(x,y,g);
    const pad = 24 + (L + W + 10 * sc) * scale;
    const detail = (!icons || L * scale >= 5) && sx > -pad && sx < cam.W + pad && sy > -pad && sy < cam.H + pad;
    const fr = buildMesh(k, v, S, pose, t, st, rec, sc, sel || hov, detail, fidelity);
    FR[k] = { pose, S, fr, st, sc, t };
    // The cast shadow disappears behind the hull when the camera looks
    // along the sun. The sheltered ground under each track stays dark.
    // Short, terrain-sampled patches keep the soft edges on sloping ground.
    decRect(dec, A.shadow, x, y, g, c, s, L * .6, W * .65, SHM.on ? .54 : .6);
    const tracked = v.class === 'tank' || isPostwarTank(S) || S.kind === 'stug';
    if (cam.field && detail && tracked) {
      const mark = S.kind === 'rhomboid';
      const halfRun = L*(mark ? .205 : .32), offset = mark ? Math.min(W*.31,1.34*sc) : (W-S.tw*sc)*.5;
      const width = W*(mark ? .22 : .34);
      const rise = Math.min(.115, .6*(halfRun*Math.abs(fr.H[8])+width*Math.abs(fr.H[9]))/sc);
      for (const side of [-offset,offset]) for (const f of [-halfRun*.75,0,halfRun*.75]) {
        const px = x+c*f-s*side, py = y+s*f+c*side;
        decRect(dec, A.shadow, px, py, groundZ(px,py)+rise, c,s, halfRun*.91,width,.47);
      }
    }
    if (S.kind === 'atgun') { const r = gunAt(k, t); if (r && r.sink > 0.05) decRect(dec, A.shadow, x - c * 0.6 * sc, y - s * 0.6 * sc, g, c, s, 2.6 * sc, 1.9 * sc, 0.75); } // its pit (when the file has no excavation for it)
    if (!SHM.on) for (const f of [-0.3, 0, 0.3]) dec.push(x + c * L * f, y + s * L * f, g, (S.T + (v.turret ? v.turret.height_m * 0.6 : 0)) * sc, W * 0.5, W * 0.55, 0, 0, A.shadow.u0, A.shadow.v0, A.shadow.u1, A.shadow.v1, 1, 1, 1, 0.42);
    // side marker: an oval ring round the hull in the side's colour, as round the men
    const mc = SIDES[v.side % SIDES.length].marker;
    if (cam.field) {
      const h=(S.T+(v.turret?.height_m || .12))*sc;
      markField(vehicles,k,v.side,x,y,g,h,Math.max(W*.45,L*.38),sel||hov,st.ko);
    } else if (C.markers || sel || hov) decRect(dec, A.ring, x, y, g, c, s, L * 0.62 + 0.6, W * 0.7 + 0.6, (C.fig3d ? 0.5 : 1) * (sel ? 0.95 : hov ? 0.8 : 0.45), mc.map(q => q / 255));
    // Reconstruct puffs from fixed emission times. The source stays on the
    // original patch of ground while the wind moves the dust. A stop leaves
    // the last puffs to settle normally, including on a seek or rewind.
    const sand = SCENE.desert && tracked;
    const life = BIO.mud ? 2.4 : sand ? 9.6 : BIO.rock ? 5.1 : 3.95;
    // Keep the fast vehicles' wake continuous over open, dry ground.
    const samples = sand ? 43 : BIO.rock ? 26 : 14, period = life/samples;
    const margin = (L+life*18)*scale;
    if (TUNE.smoke && !BIO.snow && sx > -margin && sx < cam.W+margin && sy > -margin && sy < cam.H+margin && distAt(k,t)-distAt(k,t-life) > .1) {
      const phase = h2(k,19), latest = Math.floor(t/period-phase);
      // The dense skirt at the tracks stays earth-coloured. The fine
      // grains higher in the wake scatter more sunlight.
      const soil = sand ? [265,219,161] : dust.map(q => q*.91+92);
      for (let i=latest; i>latest-samples; i--) {
        const born = (i+phase)*period;
        if (born < 0) break;
        if (TUNE.smoke===1 && i%5) continue; // sparse marks, still alternating tracks
        const spd = speedAt(k,born);
        if (spd < .35) continue;
        const pp = poseAt(k,born); if (!pp) continue;
        const age = t-born, u = age/life, seed = h2(k,i);
        const cc = Math.cos(pp[2]), ss = Math.sin(pp[2]);
        // Neighbouring emissions share a gust. Small differences at birth
        // break up the straight edge without jittering on a pause or seek.
        const gust = Math.sin(born*1.32+phase*6.283), curl = h2(i,k+73)-.5;
        const lateral = (i%2 ? 1 : -1)*(W*.376+u*(seed+.27)) + age*(gust*.17+curl*.36);
        const drift = age*(.12+.34*u+.045*gust);
        const px = pp[0]-cc*L*.44-ss*lateral+wind[0]*drift;
        const py = pp[1]-ss*L*.44+cc*lateral+wind[1]*drift;
        const size = (1.5+.95*seed+age*(1.6+seed)+clamp((spd-3)*.19,0,1.7)) * Math.max(1,sc*.65);
        const opacity = Math.min(1,age*6)*(1-u)**1.48*clamp((spd-.3)*.234,0,.84)*(.81+curl*.38+gust*.12);
        const lift = .35+age*(.49+seed*.31+curl*.18);
        const light = Math.min(1,age*.59)*(.91+curl*.18);
        const tint = sand ? [soil[0]+57*light,soil[1]+64*light,soil[2]+67*light] : soil;
        fx.push([px,py,groundZ(px,py)+lift,size,'puff'+(i%3),tint,
          opacity*(BIO.mud ? .23 : sand ? .74 : BIO.rock ? .58 : .9),lift]);
        // At close range both tracks shed a low, short-lived spray.
        if (sand && TUNE.smoke===2 && age<1.3 && L*scale>50) {
          const qx=px+ss*lateral*2, qy=py-cc*lateral*2, height=.28+age*.26;
          fx.push([qx,qy,groundZ(qx,qy)+height,size*.72,'puff'+((i+1)%3),soil,
            opacity*.46*(1-age/1.3)*clamp((L*scale-50)/60,0,1),height]);
        }
      }
    }
    // The exact aim and impacts would give away another unit's position.
    if (C.belief) return;
    // firing: flash, blast, smoke; tracer to the aim point; MG bursts
    const shots = prep().shots[k];
    let lo = 0, hi = shots.length; while (lo < hi) { const m = (lo + hi) >> 1; if (shots[m].t <= t - 6 * effS) lo = m + 1; else hi = m; }
    for (let q = lo; q < shots.length && shots[q].t <= t; q++) {
      const sh = shots[q], age = t - sh.t, mt = (v.mounts || [])[sh.mount], gun = !mt || mt[3] === 'gun';
      const mz = muzzleOf(v, S, fr, sh.mount, k), ux0 = sh.ax - mz[0], uy0 = sh.ay - mz[1], range = Math.hypot(ux0, uy0) || 1, ux = ux0 / range, uy = uy0 / range;
      if (gun) {
        const fl = 0.14 * effS;
        if (age < fl) {
          const u = 1 - age / fl, fs = 4.2 * Math.max(1, sc * 0.6);
          add.push(mz[0] + ux * 1.2, mz[1] + uy * 1.2, mz[2], 1, fs, fs, 0.5, 0, A.flash.u0, A.flash.v0, A.flash.u1, A.flash.v1, 1, 0.9, 0.7, u);
          if (S.gun.brake) for (const sd of [1, -1]) add.push(mz[0] - uy * sd * 0.9, mz[1] + ux * sd * 0.9, mz[2], 1, fs * 0.55, fs * 0.55, 0.5, 0, A.flash.u0, A.flash.v0, A.flash.u1, A.flash.v1, 1, 0.85, 0.6, u * 0.8);
          if (u > SCENE.flash[3] * 0.9) { SCENE.flash[0] = mz[0]; SCENE.flash[1] = mz[1]; SCENE.flash[2] = mz[2]; SCENE.flash[3] = Math.max(SCENE.flash[3], u * 0.6); }
        }
        if (!cam.field && age < 0.5 * effS) { const u = age / (0.5 * effS), r = 2 + 7 * Math.sqrt(u), gz = groundZ(mz[0] + ux * 3, mz[1] + uy * 3); dec.push(mz[0] + ux * 3, mz[1] + uy * 3, gz, 0, r, 0, 0, r, A.shock.u0, A.shock.v0, A.shock.u1, A.shock.v1, 0.85, 0.8, 0.7, 0.45 * (1 - u)); }
        if (age < 3.5 * effS) for (let j = 0; j < 6; j++) { // muzzle smoke and blast dust thrown up in front
          const u = age / (3.5 * effS), r1 = h2(q * 13 + j, 7), fwd = (1.5 + 5 * r1) * Math.sqrt(u) + 1;
          const px = mz[0] + ux * fwd + (r1 - 0.5) * 3 * u + wind[0] * age * 0.6, py = mz[1] + uy * fwd + (h2(j, q) - 0.5) * 3 * u + wind[1] * age * 0.6;
          const gz = groundZ(px, py), low = j < 3;
          fx.push([px, py, (low ? gz + 0.4 : mz[2]) + u * 1.5, (1.4 + 3.2 * Math.sqrt(u)) * Math.max(1, sc * 0.5), 'puff' + (j % 3), low ? dust : [200, 198, 192], (low ? 0.5 : 0.4) * (1 - u) * Math.min(1, age * 12)]);
        }
        const flight = range / 800, guided = prep().msl[k].some(tm => Math.abs(tm - sh.t) < 0.3);
        if (age < flight && !guided) { // tracer of the shot (AP tracer burns red)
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
    if (icons && (!cam.field || (C.markers && (sel || hov))) && scale*sc > 3.2) for (const h of v.hits || []) {
      if (h[0] > t) break;
      const hp = hitPoint(v, S, fr, h).p, res = hitResult(h), cl = HIT_COL[res];
      const r = cam.field ? 3 / scale : Math.max(0.1 * sc, 3 / cam.zoom), cr = [Math.cos(cam.yaw), Math.sin(cam.yaw)], w = r * pxm * scale / cam.zoom;
      const dot = (rr, ww, c3, a) => lines.push(hp[0] - cr[0] * rr, hp[1] - cr[1] * rr, hp[2], ww, hp[0] + cr[0] * rr, hp[1] + cr[1] * rr, hp[2], 1, c3[0], c3[1], c3[2], a, 0, 0, 0, 0);
      dot(r * 1.3, w * 1.3, [0.05, 0.04, 0.03], 0.9); dot(r, w, cl, 1);
      if (res === 'perforated') dot(r * 0.4, w * 0.4, [0.05, 0.03, 0.02], 1);
    }
  });
  if (!C.belief) buildMissiles(C);
}
// Guided missiles (replay `missiles`, render/SCHEMA.md, docs/66): the missile along its recorded
// track with the flare at its tail and the motor's smoke behind it, the wire it pays out lying
// on the ground from the launcher, and the burst where it ends. The wire stays for 20 s.
function missileAt(m, t) {
  const T = m.track || []; if (!T.length) return m.from;
  if (t <= T[0][0]) return [T[0][1], T[0][2], T[0][3]];
  let lo = 1, hi = T.length - 1; while (lo < hi) { const q = (lo + hi) >> 1; if (T[q][0] < t) lo = q + 1; else hi = q; }
  const a = T[lo - 1], b = T[lo]; if (t >= b[0]) return [b[1], b[2], b[3]];
  const u = (t - a[0]) / ((b[0] - a[0]) || 1);
  return [lerp(a[1], b[1], u), lerp(a[2], b[2], u), lerp(a[3], b[3], u)];
}
function buildMissiles(C) {
  const all = M.missiles || []; if (!all.length) return;
  const { lines, add, fx, A, effS, t, wind } = C, WIRE = [0.78, 0.76, 0.7], up = (x, y, z) => Math.max(z, groundZ(x, y) + 0.3);
  for (const m of all) {
    if (t < m.launched) continue;
    const end = m.ended ?? Infinity, flying = t <= end, after = t - end;
    if (!flying && after > 20) continue;
    const p = missileAt(m, Math.min(t, end)), z = up(p[0], p[1], p[2]);
    const wa = flying ? 0.55 : 0.55 * (1 - after / 20);
    let px = m.from[0], py = m.from[1], pz = groundZ(px, py) + 0.15;
    for (const s of m.track || []) {
      if (s[0] > t) break;
      const qz = groundZ(s[1], s[2]) + 0.15;
      lines.push(px, py, pz, 1, s[1], s[2], qz, 0, WIRE[0], WIRE[1], WIRE[2], wa, 0, 0, 0, 0);
      px = s[1]; py = s[2]; pz = qz;
    }
    if (flying) {
      lines.push(px, py, pz, 1, p[0], p[1], z, 0, WIRE[0], WIRE[1], WIRE[2], wa, 0, 0, 0, 0);
      const q = missileAt(m, Math.max(m.launched, t - 0.12)), fs = Math.max(1.4, 7 / cam.zoom);
      lines.push(q[0], q[1], up(q[0], q[1], q[2]), 3, p[0], p[1], z, 0, 1, 0.62, 0.3, 0.95, 0, 0, 0, 0);
      add.push(p[0], p[1], z, 1, fs, fs, 0.5, 0, A.flash.u0, A.flash.v0, A.flash.u1, A.flash.v1, 1, 0.72, 0.4, 0.95);
      for (let j = 0; j < 9; j++) {
        const age = j * 0.3 + ((t * 3.3) % 0.3), tt = t - age; if (tt < m.launched) break;
        const s = missileAt(m, tt);
        fx.push([s[0] + wind[0] * age * 0.5, s[1] + wind[1] * age * 0.5, up(s[0], s[1], s[2]) + age * 0.25, 0.6 + age * 1.0, 'puff' + (j % 3), [218, 214, 206], 0.32 * (1 - age / 3)]);
      }
    } else if (m.how !== 'in flight' && m.end) {
      const ez = up(m.end[0], m.end[1], m.end[2]);
      if (after < 0.2 * effS) { const u = 1 - after / (0.2 * effS), fs = (m.how === 'hit' ? 7 : 4.5) * Math.max(1, 3 / cam.zoom); add.push(m.end[0], m.end[1], ez, 1, fs, fs, 0.5, 0, A.flash.u0, A.flash.v0, A.flash.u1, A.flash.v1, 1, 0.85, 0.6, u); }
      if (after < 4 * effS) for (let j = 0; j < 5; j++) {
        const u = after / (4 * effS), r1 = h2(m.serial * 17 + j, 3);
        fx.push([m.end[0] + (r1 - 0.5) * 4 * u + wind[0] * after * 0.5, m.end[1] + (h2(j, m.serial) - 0.5) * 4 * u + wind[1] * after * 0.5, ez + u * 3, 1.5 + 4 * Math.sqrt(u), 'puff' + (j % 3), m.how === 'hit' ? [70, 66, 60] : BIO.dust, 0.55 * (1 - u)]);
      }
    }
  }
}
// An oriented decal: centre, hull axis (c, s), half length a, half width b.
function decRect(dec, uv, x, y, z, c, s, a, b, alpha, col = [1, 1, 1]) {
  dec.push(x, y, z, 0, c * a, s * a, -s * b, c * b, uv.u0, uv.v0, uv.u1, uv.v1, col[0], col[1], col[2], alpha);
}

// Draw the vehicles with program p (PR.mesh, or PR.meshDepth for the shadow map), u_vp already set.
export function drawVehicleMesh(p, depth = false) {
  if (!M.platforms || !M.platforms.length || !FR.length) return;
  const wear = wearOf(), dust = BIO.dust.map(q => q / 255), mud = BIO.soil.map(q => q * 0.75 / 255);
  let steel = null;
  if (!depth) {
    gl.uniform3fv(p.u.u_dustCol, dust); gl.uniform3fv(p.u.u_mudCol, mud);
    gl.activeTexture(gl.TEXTURE2); gl.bindTexture(gl.TEXTURE_2D, LIVE.markTex); gl.uniform1i(p.u.u_mark, 2);
    if (FR.some(F => F?.fr.U?.surface)) steel = armourSurface();
    gl.uniform1i(p.u.u_surfaceMap, steel ? ARMOUR_UNIT : 2);
    if (steel) { gl.activeTexture(gl.TEXTURE0 + ARMOUR_UNIT); gl.bindTexture(gl.TEXTURE_2D, steel); }
    gl.activeTexture(gl.TEXTURE0);
  }
  for (const F of FR) {
    if (!F || !F.fr.draws) continue;
    const U = F.fr.U;
    gl.uniform1f(p.u.u_phase, U.phase);
    gl.uniform1f(p.u.u_trackTurn, U.trackTurn || 0);
    if (!depth) {
      gl.uniform3fv(p.u.u_paint, U.paint); gl.uniform4fv(p.u.u_veh, U.veh); gl.uniform4f(p.u.u_wear, wear[0], wear[1], wear[2], U.hl);
      gl.uniform2f(p.u.u_surface, steel ? U.surface || 0 : 0, U.fine || 0);
      if (U.turretContact) {
        gl.uniform4fv(p.u.u_turretContact, U.turretContact);
        gl.uniform2f(p.u.u_turretBasis, Math.cos(U.turretAngle), Math.sin(U.turretAngle));
      } else gl.uniform4f(p.u.u_turretContact, 0, 0, 0, 0);
    }
    for (const d of F.fr.draws) {
      gl.uniformMatrix4fv(p.u.u_model, false, d.M); gl.uniform1f(p.u.u_zoff, d.zoff);
      gl.bindVertexArray(d.o.vao); gl.drawArrays(gl.TRIANGLES, 0, d.o.count);
    }
  }
  gl.uniform1f(p.u.u_trackTurn, 0);
  if (!depth) gl.uniform2f(p.u.u_surface, 0, 0); // dynamic world-space hatches and horses
  // hatches (world coordinates)
  if (DYN.n) {
    if (!dynVAO) dynVAO = meshVAO(DYN.data(), true); else { gl.bindBuffer(gl.ARRAY_BUFFER, dynVAO.buf); gl.bufferData(gl.ARRAY_BUFFER, DYN.data(), gl.STREAM_DRAW); dynVAO.count = DYN.count; }
    gl.uniformMatrix4fv(p.u.u_model, false, ID4); gl.uniform1f(p.u.u_zoff, 2); gl.uniform1f(p.u.u_phase, 0);
    if (!depth) { gl.uniform4fv(p.u.u_veh, [0, 0, 0, 0]); gl.uniform4f(p.u.u_wear, wear[0], 0, wear[2], 1); }
    gl.bindVertexArray(dynVAO.vao); gl.drawArrays(gl.TRIANGLES, 0, dynVAO.count);
  }
  gl.bindVertexArray(null);
}
const ID4 = new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);

// ---------------------------------------------------------------------------------------------
// Overlay: a map symbol when a vehicle is too small to read (oriented hull, turret and gun in
// the side's colour), status badges (immobilised, gun out, burning, knocked out), the label of
// the selected or hovered vehicle.
export function drawVehicleOverlay(og, belief = null) {
  if (!M.platforms || !M.platforms.length) return;
  M.platforms.forEach((v, k) => {
    const F = FR[k]; if (!F) return;
    const [x, y, hd, tb] = F.pose, g = groundZ(x, y), [sx, sy] = project(x, y, g + 1);
    if (sx < -40 || sy < -40 || sx > cam.W + 40 || sy > cam.H + 40) return;
    const lenPx = v.hull.length_m * F.sc * pixelsPerMetre(x,y,g), small = !cam.field && lenPx < 18, st = F.st;
    const selected = Selection.veh === k, hovered = Selection.vhover === k;
    const mc = SIDES[v.side % SIDES.length].marker;
    const scr = (a, d) => { const p = project(x + Math.cos(a) * d, y + Math.sin(a) * d, g + 1); const dx = p[0] - sx, dy = p[1] - sy, l = Math.hypot(dx, dy) || 1; return [dx / l, dy / l]; };
    if (small && F.S.kind === 'atgun') { // a gun: barrel along its line, two trail legs, the wheels' axle
      const [ax, ay] = scr(hd, 10), r = gunAt(k, F.t), tr = r && Number.isFinite(r.trail) ? r.trail : hd + Math.PI, spr = r && r.mode === 0 ? 0.08 : 0.45;
      og.save(); og.translate(sx, sy); og.lineCap = 'round';
      const leg = a => { const [lx, ly] = scr(a, 10); og.moveTo(0, 0); og.lineTo(lx * 11, ly * 11); };
      for (const [w, c] of [[5, 'rgba(16,14,10,.9)'], [2.6, st.ko ? 'rgba(120,114,104,1)' : rgb(mc, 1, 1)]]) {
        og.strokeStyle = c; og.lineWidth = w; og.beginPath(); og.moveTo(0, 0); og.lineTo(ax * 15, ay * 15); leg(tr + spr); leg(tr - spr);
        const [bx, by] = scr(hd + Math.PI / 2, 10); og.moveTo(-bx * 6, -by * 6); og.lineTo(bx * 6, by * 6); og.stroke();
      }
      if (Selection.veh === k) { og.strokeStyle = 'rgba(236,227,204,.95)'; og.lineWidth = 1.2; og.beginPath(); og.arc(0, 0, 15, 0, 7); og.stroke(); }
      og.restore();
    } else if (small) {
      const [ax, ay] = scr(hd, 10), [bx, by] = [-ay, ax], hl = 10, hw = 6;
      const size = lerp(0.62, 1, clamp(lenPx / 14, 0, 1));
      og.save(); og.translate(sx, sy);
      og.scale(size, size);
      og.beginPath(); og.moveTo(ax * hl + bx * hw, ay * hl + by * hw); og.lineTo(ax * hl - bx * hw, ay * hl - by * hw); og.lineTo(-ax * hl - bx * hw, -ay * hl - by * hw); og.lineTo(-ax * hl + bx * hw, -ay * hl + by * hw); og.closePath();
      og.fillStyle = st.ko ? rgb(mc, 0.40, 0.95) : rgb(mc, 0.95, 0.95); og.strokeStyle = 'rgba(16,14,10,.9)'; og.lineWidth = 2; og.fill(); og.stroke();
      const [gx, gy] = v.turret ? scr(tb, 10) : [ax, ay];
      og.strokeStyle = 'rgba(16,14,10,.95)'; og.lineWidth = 2.2; og.beginPath(); og.moveTo(v.turret ? 0 : ax * hl, v.turret ? 0 : ay * hl); og.lineTo(gx * (hl + 8), gy * (hl + 8)); og.stroke();
      if (v.turret) { og.beginPath(); og.arc(0, 0, 3.6, 0, 7); og.fillStyle = st.ko ? 'rgba(40,38,34,1)' : rgb(mc, 0.55); og.fill(); og.stroke(); }
      if (st.ko) { og.strokeStyle = 'rgba(236,227,204,.9)'; og.lineWidth = 1.6; og.beginPath(); og.moveTo(-6, -6); og.lineTo(6, 6); og.moveTo(6, -6); og.lineTo(-6, 6); og.stroke(); }
      if (selected || hovered) { og.strokeStyle = 'rgba(236,227,204,.95)'; og.lineWidth = 1.3 / size; og.beginPath(); og.arc(0, 0, 15, 0, 7); og.stroke(); }
      og.restore();
    }
    // At the widest zoom the wreck cross carries the status until the vehicle is inspected.
    const labelY=cam.field && vehicles.has(k) ? Math.max(20,vehicles.get(k).my-17) : sy-Math.max(26,lenPx*.5+18);
    if (selected || hovered || (!cam.field && lenPx >= 5 && lenPx < 60)) {
      const badges = [];
      if (st.burning) badges.push('fire'); else if (st.destroyed) badges.push('wreck');
      if (st.mob) badges.push('M'); if (st.fire) badges.push('F');
      let bx = small ? sx + 13 : sx + 8, by = small ? sy - 14 : labelY - 22;
      for (const b of badges) { badge(og, bx, by, b); bx += 13; }
    }
    // a faint aim line to the commander's current target when the vehicle is selected (docs/15)
    if (!belief && selected && !st.ko) {
      const tp = targetPos(taskAt(k, F.t), F.t);
      if (tp && (!cam.field || depth(tp[0],tp[1],groundZ(tp[0],tp[1])+1) > cam.near)) {
        const [tx, ty] = project(tp[0], tp[1], groundZ(tp[0], tp[1]) + 1);
        og.save(); og.strokeStyle = rgb(mc, 1, 0.45); og.lineWidth = 1.2; og.setLineDash([5, 4]);
        og.beginPath(); og.moveTo(sx, sy); og.lineTo(tx, ty); og.stroke(); og.setLineDash([]);
        og.beginPath(); og.arc(tx, ty, 5, 0, 7); og.stroke(); og.restore();
      }
    }
    if (selected || hovered) {
      const txt = `${v.name} · ${v.type}`, ty = Math.max(18,labelY);
      og.font = '11px "Courier New", monospace';
      const w = Math.min(cam.W-12,og.measureText(txt).width + 10);
      const x = clamp(sx,w/2+6,cam.W-w/2-6);
      og.fillStyle = 'rgba(24,22,17,.82)'; og.fillRect(x - w / 2, ty - 14, w, 16);
      og.strokeStyle = rgb(mc, 1, 0.8); og.strokeRect(x - w / 2 + 0.5, ty - 13.5, w - 1, 15);
      og.fillStyle = '#ece3cc'; og.textAlign = 'center'; og.fillText(txt, x, ty - 3,w-10); og.textAlign = 'left';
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
export function drawVehiclesMinimap(mg, X, Y, t, mapScale) {
  if (!M.platforms || !M.platforms.length) return;
  const size = clamp(mapScale * 10, 0.45, 1);
  M.platforms.forEach((v, k) => {
    const p = poseAt(k, t); if (!p) return;
    const st = p[4], c = Math.cos(p[2]), s = -Math.sin(p[2]), x = X(p[0]), y = Y(p[1]);
    mg.save(); mg.translate(x, y); mg.transform(c, s, -s, c, 0, 0);
    mg.scale(size, size);
    mg.fillStyle = 'rgba(0,0,0,.7)'; mg.fillRect(-4.5, -3, 9, 6);
    mg.fillStyle = st ? 'rgba(120,114,104,1)' : rgb(SIDES[v.side % SIDES.length].marker); mg.fillRect(-3.5, -2, 7, 4);
    mg.restore();
  });
}

// ---------------------------------------------------------------------------------------------
// Picking: the vehicle under a screen point (its hull outline, or its symbol), or -1.
export function pickVehicle(px, py) {
  if (cam.field) return pickMark(vehicles,px,py);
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
// Inspector of vehicle k at time t, as data the panel lays out (ui.js): { key, title, kicker, rows,
// sections }. A row is [label, text, cls?, html?] (html, when given, replaces the escaped text);
// a section is { id, title, note, rows, html? } (html: free-form blocks after the rows).
const esc = s => String(s).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const ROLE = r => r.replace(/_/g, ' ').replace(/^./, c => c.toUpperCase());
const PART = n => n.replace(/_/g, ' ');
const stateWord = st => st.destroyed ? 'destroyed' : st.burning ? 'burning' : st.ko ? 'knocked out' : 'running';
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
  const state = stateWord(st);
  const loss = lossAt(v,t);
  // This crew record describes the instant of the loss. The live "Crew"
  // section below follows the cursor, including later exits and injuries.
  const knockout = loss && {
    id:'vloss', title:'Knockout', note:lossRule(loss),
    rows:[
      ['At',fmtTick(loss.t),'',
        `<button class="impactTime" data-time="${loss.t}" title="Go to knockout">${fmtTick(loss.t)}</button>`],
      ['Perforations',String(loss.perforations)],
      ...loss.crew.map((seat,i) => {
        const role = ROLE(v.crew[i][0]);
        if (!seat) return [role,'empty'];
        const [who, condition] = seat, label = condition.replaceAll('_',' ');
        return [role, `${pname(who)} · ${label}`, '',
          `<a class="plink" data-p="${who}">#${who}</a> <i class="${condition==='able' ? '' : 'bad'}">${esc(label)}</i>`];
      }),
    ],
  };
  const flags = [st.mob && 'mobility kill', st.fire && 'firepower kill'].filter(Boolean).join(', ');
  const spd = speedAt(k, t);
  const task = taskAt(k, t), lastShot = X.shots[k].filter(s => s.t <= t).pop();
  // a fixed set of rows ('—' when empty), so the panel keeps its shape as the battle runs
  const rows = [['Type', ROLE(v.class)], ['Model', v.type], ['Side', M.sideNames?.[v.side] || SIDES[v.side % SIDES.length].name],
    ['State', state, st.destroyed || st.ko || st.burning ? 'bad' : ''], ['Damage', flags || 'none', flags ? 'warn' : ''],
    ['Task', task ? task.why || '—' : '—'], ['Target', task ? TGT(task) : '—'],
    ['Last shot', lastShot ? `${fmtT(lastShot.t)} ${lastShot.round}` : '—'],
    ['Shot at', lastShot ? (lastShot.tk ? TGT({ tk: lastShot.tk, tid: lastShot.tid, tx: lastShot.ax, ty: lastShot.ay }) : `${Math.round(lastShot.ax)}, ${Math.round(lastShot.ay)}`) : '—'],
    ['Movement', spd > 0.3 ? `${spd.toFixed(1)} m/s` : 'halted'], ['Position', p ? `${p[0].toFixed(0)}, ${p[1].toFixed(0)} m` : '—'], ...gunRows(k, t)];
  // parts: tracks grouped, the rest one by one
  const parts = []; const trk = { O: 0, D: 0, X: 0 };
  v.components.forEach((c, j) => { const s = rec.comps[j] || 'O'; if (c[1] === 'Track') trk[s]++; else parts.push([PART(c[0]), s]); });
  if (trk.O + trk.D + trk.X) parts.push([`tracks (${trk.O + trk.D + trk.X} runs)`, trk.X ? 'X' : trk.D ? 'D' : 'O', trk.X ? `${trk.X} broken` : trk.D ? `${trk.D} damaged` : '']);
  const SC = { O: ['working', ''], D: ['damaged', 'warn'], X: ['destroyed', 'bad'] };
  const nD = parts.filter(q => q[1] === 'D').length, nX = parts.filter(q => q[1] === 'X').length;
  // ammunition: one row per round type (the breech first), so no row wraps
  const ammo = [];
  (v.mounts || []).forEach((m, j) => {
    const a = rec.ammo[j]; if (!a) { ammo.push([m[0], '—']); return; }
    if (m[3] !== 'gun') { ammo.push([m[0], `${a[2]} rds`]); return; }
    const sub = [...(a[0] ? [['in breech', a[0]]] : []), ...a[1].map(([r, n]) => [r, String(n)])];
    if (!sub.length) ammo.push([m[0], 'none']);
    sub.forEach(([r, n], q) => ammo.push([q ? '' : m[0], r === 'in breech' ? `in breech: ${n}` : `${r}: ${n}`]));
  });
  const log = X.impacts[k];
  const {count,late,perforated,uncertain} = impactsAt(log,t);
  const hits = log.detail.slice(0,count);
  const vehOf = i => { for (const [kk, w] of M.platforms.entries()) if (X.crew0[kk].includes(i)) return w.name; return null; };
  const stamp = time => `<button class="impactTime" data-time="${Number(time)}" title="Go to impact">${fmtTick(time)}</button>`;
  const hitNote = count ? `${count}${uncertain ? '+' : ''} · ${perforated}${uncertain ? '+' : ''} perforated` : 'none yet';
  const notice = uncertain ? 'The detailed record is full. The total may be higher.' :
    late ? `${late} later ${late === 1 ? 'hit' : 'hits'} from the event log. Impact locations are available for the first ${hits.length}.` : '';
  const page = latestImpacts(log,late);
  const recent = page.rows.map(([time,who,round,perf,range]) =>
    `<div class="vhit ${perf ? 'perforated' : ''}"><div>${stamp(time)}<b>${perf ? 'PERFORATED' : 'HIT'}</b> · ${range} m</div>` +
    `<div class="from">${esc(pname(who))}${round ? ' · '+esc(round) : ''}</div></div>`).join('');
  const earlier = page.earlier !== undefined ? `<button class="impactTime" data-time="${page.earlier}">Earlier hits</button>` : '';
  const hitHtml = (notice ? `<p class="hitNotice">${notice}</p>` : '') + recent + earlier + hits.reverse().map(h => {
    const res = hitResult(h), shooter = vehOf(h[1]), ang = h[13] !== undefined ? `${h[13]}°` : '';
    const l1 = `${res.toUpperCase()} · ${h[3].toLowerCase()} ${h[4].toLowerCase()} · ${h[6]} mm plate${ang ? ' at ' + ang : ''} · ${h[7]} mm vs ${h[8]} mm`;
    const l2 = `${shooter ? `${shooter} (${pname(h[1])})` : pname(h[1])} · ${h[2]} · ${h[10]} m`;
    return `<div class="vhit ${res}"><div title="${esc(l1)}">${stamp(h[0])}<b>${res.toUpperCase()}</b>${esc(l1.slice(res.length))}</div>` +
      `<div class="from" title="${esc(l2)}">${esc(l2)}</div>` + (h[12] ? `<div class="fx" title="${esc(h[12])}">${esc(h[12])}</div>` : '') + '</div>';
  }).join('');
  const sections = [
    { id: 'vcrew', title: 'Crew', note: `${rec.crew.filter(pid=>pid>=0).length} of ${crew.length} seats occupied`,
      rows: crew.map(([role, who, where, cls]) => [role, `${pname(who)} · ${where}`, '', `${who >= 0 ? `<a class="plink" data-p="${who}">${esc(pname(who))}</a>` : '—'} <i class="${cls}">${esc(where)}</i>`]) },
    { id: 'vparts', title: 'Parts', note: nX || nD ? [nX && `${nX} destroyed`, nD && `${nD} damaged`].filter(Boolean).join(', ') : 'all working',
      rows: parts.map(([n, s, note]) => [n, note || SC[s][0], SC[s][1]]) },
    ...(ammo.length ? [{ id: 'vammo', title: 'Ammunition', note: '', rows: ammo }] : []),
    { id: 'vhits', title: 'Hits', note: hitNote, rows: [], html: hitHtml },
  ];
  const key = k + '|' + (loss ? loss.t : '') + '|' + rec.t + '|' + (task ? task.t : '') + '|' + (lastShot ? lastShot.t : '') + '|' + count + '|' + state + '|' + (spd > 0.3 ? Math.round(spd * 2) : 0) + '|' + (p ? Math.round(p[0] / 5) + ',' + Math.round(p[1] / 5) : '') + '|' + crew.map(c => c[2]).join();
  return { key, title: v.name, kicker: `Vehicle · #${k} · ${ROLE(v.class)}`, rows, sections, knockout };
}
// A crewman's vehicle, for his own inspector: { k, name, type, model, state (text), cls, hits }.
export function vehicleInfo(k, t) {
  const v = M.platforms[k], st = statusAt(k, t);
  const {count,uncertain} = impactsAt(prep().impacts[k],t);
  const hits = uncertain ? count+'+' : count;
  return { k, name: v.name, type: ROLE(v.class), model: v.type, state: stateWord(st) + (st.mob ? ', immobilised' : '') + (st.fire ? ', gun out' : ''), cls: st.destroyed || st.ko || st.burning ? 'bad' : st.mob || st.fire ? 'warn' : '', hits };
}
export function vehiclePos(k, t) { const p = poseAt(k, t); return p ? [p[0], p[1]] : null; }
export { poseAt as vehiclePose, recAt as vehicleState, taskAt as vehicleTask };
