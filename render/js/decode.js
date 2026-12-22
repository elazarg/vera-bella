// Decode: replay JSON (v2, with v1 fallback; render/SCHEMA.md) -> Model (dense typed arrays).
import { decodeCouriers } from './messages.js';
import { TER } from './state.js';
import { decodeEngineering } from './engineering.js';
import { decodeHorses } from './horses.js';
import { decodeBeliefs } from './beliefs.js';
import { decodeMoments } from './moments.js';
import { decodeGrounds, courseEvents } from './grounds.js';
import { decodeAirlift, serviceTicker } from './airlift.js';
import { decodeCare } from './care.js';

// Model: everything the view needs, in dense arrays. Built once per replay.
const REGIONS = ['head', 'neck', 'thorax', 'abdomen', 'pelvis', 'left arm', 'right arm', 'left leg', 'right leg'];
const BUSY = ['', 'reloading', 'clearing stoppage', 'speaking', 'throwing', 'treating a casualty', 'changing posture'];
const PACE = ['still', 'crawling', 'walking', 'moving quickly', 'rushing'];
// Nerve codes (render/SCHEMA.md): 3 was "broken" (permanent) before docs/10; it is now a rout, which
// may end. 4 (falling back) arrives as bit 22 of the packed field over bits 4-5.
const NERVE = ['steady', 'pinned', 'gone to ground (shaken)', 'routed', 'falling back'];
// Marker dot per nerve code (rgb 0-1), null for none: shaken amber, routed red, falling back orange.
const NERVE_DOT = [null, null, [0.95, 0.8, 0.25], [0.9, 0.15, 0.1], [1.0, 0.5, 0.1]];
const POSTURE = ['standing', 'kneeling', 'prone'];
const STATUS = ['unhurt', 'lightly wounded', 'down', 'dead'];

function decodeTerrain(d) {
  const T = d.terrain, t2 = d.terrain2;
  const ter = { w: T.w, h: T.h, walls: [] };
  if (t2) {
    ter.cell = t2.cell; ter.nx = t2.nx; ter.ny = t2.ny;
    const n = t2.nx * t2.ny; ter.height = new Float32Array(n);
    let acc = 0; for (let k = 0; k < n; k++) { acc += t2.h_cm[k]; ter.height[k] = acc / 100; }
    const unrle = (a, scale) => { const out = new Float32Array(n); let k = 0; for (let i = 0; i < a.length; i += 2) { const v = a[i] * scale; for (let j = 0; j < a[i + 1]; j++) out[k++] = v; } return out; };
    ter.vegH = unrle(t2.veg_h_dm, 0.1); ter.vegK = unrle(t2.veg_k_milli, 0.001);
    // Standing water (schema v2 `water`, additive): depth at every node, m; null on dry maps.
    ter.water = d.water ? unrle(d.water.depth_dm, 0.1) : null;
  } else { // v1: half-resolution rasters, no vegetation height (guessed from extinction)
    ter.cell = T.cell * 2; ter.nx = T.sx; ter.ny = T.sy;
    ter.height = Float32Array.from(T.height);
    ter.vegK = Float32Array.from(T.veg);
    ter.vegH = ter.vegK.map(k => k >= 0.08 ? 12 : k > 0.01 ? 0.9 : 0);
  }
  for (const w of T.walls) ter.walls.push({ ax: w[0], ay: w[1], bx: w[2], by: w[3], mat: w[4], hgt: w[5] ?? (w[4] === 'Hedge' ? 2.5 : 1.0), th: w[6] ?? (w[4] === 'Hedge' ? 1.5 : 0.5) });
  // Obstacle belts (barbed wire), if the file has them: {a, b, depth_m, gaps: [[centre along a→b, width], …]}
  // with a, b as [x, y] or {x, y}, or [ax, ay, bx, by, depth_m, gaps]. Drawn as wire walls, gaps left open.
  const xy = p => Array.isArray(p) ? p : [p.x, p.y];
  for (const o of d.obstacles || T.obstacles || t2?.obstacles || []) {
    const arr = Array.isArray(o), [ax, ay] = arr ? o : xy(o.a), [bx, by] = arr ? [o[2], o[3]] : xy(o.b);
    const depth = (arr ? o[4] : o.depth_m) || 3, gaps = ((arr ? o[5] : o.gaps) || []).map(g => [g[0] - g[1] / 2, g[0] + g[1] / 2]).sort((p, q) => p[0] - q[0]);
    const L = Math.hypot(bx - ax, by - ay); if (!(L > 0.1)) continue;
    let s0 = 0;
    for (const [g0, g1] of gaps.concat([[L, L]])) {
      const e = Math.min(L, g0); if (e - s0 > 0.5) ter.walls.push({ ax: ax + (bx - ax) * s0 / L, ay: ay + (by - ay) * s0 / L, bx: ax + (bx - ax) * e / L, by: ay + (by - ay) * e / L, mat: 'Wire', hgt: 1.0, th: depth });
      s0 = Math.max(s0, g1);
    }
  }
  // Dug positions (schema v2 `excavations`, additive). null when the file predates them: the
  // renderer then falls back to recognising foxholes and trenches from earth-wall layouts.
  ter.exc = Array.isArray(d.excavations) ? d.excavations.map(e => ({
    kind: e.kind, trace: e.trace, w: e.width_m, depth: e.depth_m, stand: e.stand_depth_m ?? e.depth_m,
    ph: e.parapet_height_m, pw: e.parapet_width_m ?? 0.9, step: !!e.fire_step, cover: e.overhead_cover_m || 0,
  })) : null;
  // Bridge decks (schema v2 `bridges`, additive): centre line and width.
  ter.bridges = (d.bridges || []).map(b => ({ ax: b.a[0], ay: b.a[1], bx: b.b[0], by: b.b[1], w: b.width_m }));
  return ter;
}

// Distance from (x, y) to an excavation's centre line.
function excDist(e, x, y) {
  const T = e.trace;
  if (T.length === 1) return Math.hypot(x - T[0][0], y - T[0][1]);
  let best = Infinity;
  for (let k = 0; k + 1 < T.length; k++) {
    const [ax, ay] = T[k], [bx, by] = T[k + 1], dx = bx - ax, dy = by - ay, l2 = dx * dx + dy * dy;
    const t = l2 < 1e-12 ? 0 : Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / l2));
    best = Math.min(best, Math.hypot(x - ax - dx * t, y - ay - dy * t));
  }
  return best;
}
// Depth below ground of a man's feet at (x, y) in this posture (0 outside a cut): standing on the
// fire step (or floor), otherwise on the floor. Mirrors core `Terrain::floor_depth`.
function footDepth(x, y, posture, down) {
  const ex = TER && TER.exc; if (!ex || !ex.length) return 0;
  let best = null;
  for (const e of ex) if (excDist(e, x, y) <= e.w / 2 && (!best || e.depth > best.depth)) best = e;
  if (!best) return 0;
  return posture === 0 && !down ? best.stand : best.depth;
}

function decode(d, terrain) {
  const M = { version: d.schema_version || 1 };
  M.scenario = d.meta?.scenario || d.scenario || 'unknown';
  M.summary = d.summary || ''; M.outcome = d.outcome || ''; M.stop = d.stop || null;
  M.meta = d.meta || { sides: ['US', 'German'], wind: [3, 0], attacker: 0 }; M.light = d.light;
  M.ter = terrain || decodeTerrain(d);
  M.units = d.units || [];
  M.persons = d.persons.map((p, i) => ({ id: i, name: p.name, side: p.side, unit: p.unit, billet: p.billet || '', weapon: p.weapon || '', wclass: p.wclass || guessClass(p.billet), leader: !!p.leader }));
  M.np = M.persons.length;
  M.care = decodeCare(d, M);
  M.airlift = decodeAirlift(d.airlift, M.np);
  if (M.airlift) M.serviceTicker = serviceTicker(M.airlift, M.care);
  M.grounds = decodeGrounds(d.grounds, M.np);
  if (M.grounds) M.serviceTicker = courseEvents(M.grounds).concat(M.serviceTicker || []).sort((a,b) => a.t-b.t);
  // Vehicles (additive, docs/14): static records and their 1 s pose samples.
  M.platforms = d.platforms || []; M.ptrack = d.ptrack || []; M.pshotsRaw = d.pshots || []; M.pstatRaw = d.pstat || []; M.ptaskRaw = d.ptask || [];
  M.pgunRaw = d.pgun || []; // towed guns' state (docs/21 §8; js/atguns.js)
  M.missiles = d.missiles || []; // guided missiles' flights (docs/66; js/vehicles.js)
  M.events = (d.events2 || (d.events || []).map(e => [e[0], 'note', -1, -1, e[1]])).map(e => ({ t: e[0], kind: e[1], a: e[2], b: e[3], text: e[4] }));
  if (d.frames2 && d.frames2.length) decodeV2(M, d); else decodeV1(M, d);
  M.duration = d.duration || M.T[M.ns - 1];
  decodeHorses(d, M); // horses, their gaits and states, units' formations (docs/22 §7; js/horses.js)
  decodeEngineering(d, M); // wire belts and their gaps over time, mines, lanes, charges (docs/20 §8; js/engineering.js)
  // per-person shot times (for firing poses) and wounds
  M.shotsBy = Array.from({ length: M.np }, () => []);
  M.roundsBy = Array.from({ length: M.np }, () => []);
  for (let k = 0; k < M.nShots; k++) { const i = M.shots[k * 7 + 1], r = M.roundsBy[i]; M.shotsBy[i].push(M.shots[k * 7]); r.push((r.length ? r[r.length - 1] : 0) + M.shots[k * 7 + 6]); }
  M.vehicleShotsBy = new Map();
  for (const [t,,,id] of M.pshotsRaw) {
    if (!M.vehicleShotsBy.has(id)) M.vehicleShotsBy.set(id,[]);
    M.vehicleShotsBy.get(id).push(t);
  }
  M.throwsBy = Array.from({ length: M.np }, () => []);
  for (const g of M.grenades) M.throwsBy[g.who].push(g.t);
  M.woundsBy = Array.from({ length: M.np }, () => []);
  for (const w of M.wounds) M.woundsBy[w.who].push(w);
  M.eventsBy = Array.from({ length: M.np }, () => []);
  for (const e of M.events) { if (e.a >= 0 && e.a < M.np) M.eventsBy[e.a].push(e); if (e.b >= 0 && e.b < M.np && e.b !== e.a) M.eventsBy[e.b].push(e); }
  decodeTrace(M, d);
  decodeCouriers(M, d); // carried messages and their handing-over (js/messages.js)
  decodeBeliefs(M, d); // what each man believes (js/beliefs.js; fbel, ebel, sightings)
  decodeMoments(M, d); // what happened: the run's record, units' states, reports (js/moments.js)
  return M;
}

// v3 order trace (render/SCHEMA.md): messages, and per-person rows [t, kind, who, msg, x, text].
// Messages a person sent become 'send' rows of his trace. Absent in v1/v2 files.
function decodeTrace(M, d) {
  M.msgs = new Map(); M.traceBy = null; M.reasons = d.reasons || [];
  if (!d.trace || !d.msgs) return;
  M.traceBy = Array.from({ length: M.np }, () => []);
  M.acksOf = new Map(); // order message id -> [{t, from, q, kind}] as heard by its sender; kind 'ack' | 'unable' | 'sayagain'
  for (const m of d.msgs) { M.msgs.set(m.id, m); if (m.from >= 0 && m.from < M.np) M.traceBy[m.from].push({ t: m.t, kind: 'send', msg: m.id }); }
  for (const r of d.trace) {
    const [t, kind, who, msg, x, text, heard] = r;
    if (who >= 0 && who < M.np) M.traceBy[who].push({ t, kind, msg, x, text, heard });
    if (kind === 'recv') { const m = M.msgs.get(msg); if (m && m.re !== null && M.msgs.get(m.re)?.from === who) { const a = M.acksOf.get(m.re) || []; a.push({ t, from: m.from, q: x, kind: heard || replyKindSent(m.text) }); M.acksOf.set(m.re, a); } }
  }
  M.hasActive = d.trace.some(r => r[1] === 'active'); // files before 'active' rows: fall back to the last adoption
  const rank = { recv: 0, lost: 1, adopt: 2, active: 2.5, interrupt: 3, reason: 4, send: 5, refused: 6 }; // same instant: cause before effect
  for (const l of M.traceBy) l.sort((a, b) => a.t - b.t || (rank[a.kind] ?? 9) - (rank[b.kind] ?? 9));
}
// Replays before the understood reply kind (7th element of a 'recv' row): the kind as sent.
function replyKindSent(text) { return /SayAgain/.test(text) ? 'sayagain' : /Unable/.test(text) ? 'unable' : 'ack'; }
function guessClass(b) { return b === 'MgGunner' ? 'Gpmg' : b === 'AutoRifleman' ? 'Lmg' : 'Rifle'; }

export function decodeTracks(M, d) {
  const F = d.frames2, ns = F.length, np = M.np;
  M.hz = d.meta?.hz || 2; M.ns = ns; M.T = new Float64Array(ns);
  const X = new Float32Array(ns * np), Y = new Float32Array(ns * np), FA = new Float32Array(ns * np), K = new Int32Array(ns * np), A = new Int32Array(ns * np), D = new Float32Array(ns * np);
  const cx = new Int32Array(np), cy = new Int32Array(np), cf = new Int32Array(np), ck = new Int32Array(np), ca = new Int32Array(np), cd = new Float64Array(np);
  // A man not yet on the field (a unit waiting to arrive, docs/11 §2.7) has no record before his
  // arrival: his place is NaN until his first record (frame.js does not draw him).
  const seen = new Uint8Array(np);
  // Keyed tracks (meta.track_err_m, render/SCHEMA.md frames2): a man's records are keys and he
  // moves on the straight line between consecutive keys (held after his last); the samples
  // between two keys are filled in when the later key arrives. State and ammunition are held from
  // the key before (they change only at keys). Older files: each record holds until the next.
  const keyed = d.meta?.track_err_m > 0, ks = keyed ? new Int32Array(np) : null;
  for (let s = 0; s < ns; s++) {
    const f = F[s]; M.T[s] = f.t;
    const p = f.p;
    for (let k = 0; k < p.length; k += 6) {
      const i = p[k]; const nx = cx[i] + p[k + 1], ny = cy[i] + p[k + 2];
      if (seen[i]) cd[i] += Math.hypot(nx - cx[i], ny - cy[i]) / 10;
      else cd[i] = d.distances?.[i] || 0;
      if (keyed && seen[i] && s - ks[i] > 1) { // back-fill the samples since his previous key
        const s0 = ks[i], t0 = M.T[s0], dt = f.t - t0, f0 = cf[i] * Math.PI / 32;
        let df = p[k + 3] * Math.PI / 32 - f0; df = Math.atan2(Math.sin(df), Math.cos(df));
        const d0 = D[s0 * np + i];
        for (let q = s0 + 1; q < s; q++) {
          const u = (M.T[q] - t0) / dt, o = q * np + i;
          X[o] = (cx[i] + (nx - cx[i]) * u) / 10; Y[o] = (cy[i] + (ny - cy[i]) * u) / 10; FA[o] = f0 + df * u; D[o] = d0 + (cd[i] - d0) * u;
        }
      }
      if (keyed) ks[i] = s;
      cx[i] = nx; cy[i] = ny; cf[i] = p[k + 3]; ck[i] = p[k + 4]; ca[i] = p[k + 5]; seen[i] = 1;
    }
    const o = s * np;
    for (let i = 0; i < np; i++) { X[o + i] = seen[i] ? cx[i] / 10 : NaN; Y[o + i] = seen[i] ? cy[i] / 10 : NaN; FA[o + i] = cf[i] * Math.PI / 32; K[o + i] = ck[i]; A[o + i] = ca[i]; D[o + i] = cd[i]; }
  }
  Object.assign(M, { X, Y, FA, K, A, D });
}

function decodeV2(M, d) {
  decodeTracks(M, d);
  const shots = [], hits = [], near = [], gren = [], booms = [], wounds = [], leaders = [];
  const clouds = new Map();
  for (const f of d.timeline || d.frames2) {
    if (f.s) for (let k = 0; k < f.s.length; k += 7) shots.push(f.s.slice(k, k + 7));
    if (f.h) for (let k = 0; k < f.h.length; k += 5) hits.push({ t: f.h[k], shooter: f.h[k + 1], victim: f.h[k + 2], region: f.h[k + 3], range: f.h[k + 4] });
    if (f.n) for (let k = 0; k < f.n.length; k += 3) near.push(f.n[k], f.n[k + 1], f.n[k + 2]);
    if (f.g) for (let k = 0; k < f.g.length; k += 5) gren.push({ t: f.g[k], who: f.g[k + 1], x: f.g[k + 2], y: f.g[k + 3], smoke: f.g[k + 4] === 1 });
    if (f.b) for (let k = 0; k < f.b.length; k += 3) booms.push({ t: f.b[k], x: f.b[k + 1], y: f.b[k + 2] });
    if (f.w) for (let k = 0; k < f.w.length; k += 4) wounds.push({ t: f.w[k], who: f.w[k + 1], region: f.w[k + 2], ais: f.w[k + 3] });
    if (f.L) for (let k = 0; k < f.L.length; k += 2) leaders.push({ t: f.t, unit: f.L[k], who: f.L[k + 1] });
    if (f.k) for (let k = 0; k < f.k.length; k += 7) {
      const id = f.k[k]; let c = clouds.get(id); if (!c) { c = { id, keys: [], end: Infinity, kind: f.k[k + 6] }; clouds.set(id, c); }
      c.keys.push({ t: f.t, x: f.k[k + 1], y: f.k[k + 2], sig: f.k[k + 3], h: f.k[k + 4], dep: f.k[k + 5] });
    }
    if (f.kx) for (const id of f.kx) { const c = clouds.get(id); if (c) c.end = f.t; }
  }
  shots.sort((a, b) => a[0] - b[0]);
  M.shots = Float64Array.from(shots.flat()); M.nShots = shots.length;
  M.hits = hits; M.near = Float32Array.from(near); M.nNear = near.length / 3;
  M.grenades = gren; M.booms = booms; M.wounds = wounds; M.leaders = leaders;
  M.clouds = [...clouds.values()];
  for (const c of M.clouds) if (!isFinite(c.end)) c.end = c.keys[c.keys.length - 1].t + 2;
}

function decodeV1(M, d) { // 1 Hz frames, no facing: facing from motion, then from shot direction
  const F = d.frames, ns = F.length, np = M.np;
  M.hz = 1; M.ns = ns; M.T = new Float64Array(ns);
  const X = new Float32Array(ns * np), Y = new Float32Array(ns * np), FA = new Float32Array(ns * np), K = new Int32Array(ns * np), A = new Int32Array(ns * np), D = new Float32Array(ns * np);
  const shots = [], booms = [];
  const lastF = new Float32Array(np).fill(Math.PI / 2), cd = new Float64Array(np);
  for (let s = 0; s < ns; s++) {
    const f = F[s]; M.T[s] = f.t; const o = s * np;
    f.p.forEach((q, i) => {
      X[o + i] = q[0]; Y[o + i] = q[1];
      let mv = 0;
      if (s > 0) { const dx = q[0] - X[o - np + i], dy = q[1] - Y[o - np + i], dl = Math.hypot(dx, dy); cd[i] += dl; if (dl > 0.3) { lastF[i] = Math.atan2(dy, dx); mv = dl > 2.5 ? 3 : 2; } }
      FA[o + i] = lastF[i]; D[o + i] = cd[i];
      K[o + i] = q[4] | q[2] << 2 | (q[3] & 3) << 4 | mv << 6 | (q[6] || 0) << 9 | Math.min(15, Math.round(q[5] * 4)) << 13 | (q[3] >> 2) << 22;
    });
    for (const sh of f.shots) { shots.push(sh); const o2 = s * np + sh[1]; FA[o2] = Math.atan2(sh[5] - sh[3], sh[4] - sh[2]); lastF[sh[1]] = FA[o2]; }
    for (const b of f.booms || []) booms.push({ t: f.t - 0.5, x: b[0], y: b[1] });
  }
  Object.assign(M, { X, Y, FA, K, A, D });
  shots.sort((a, b) => a[0] - b[0]);
  M.shots = Float64Array.from(shots.flat()); M.nShots = shots.length;
  M.hits = []; M.near = new Float32Array(0); M.nNear = 0; M.grenades = []; M.booms = booms; M.wounds = []; M.leaders = [];
  M.clouds = [];
}

export { BUSY, NERVE, NERVE_DOT, PACE, POSTURE, REGIONS, STATUS, decode, footDepth, replyKindSent };
