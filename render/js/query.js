// Query: Model state at time t (interpolation, event windows).
import { bsearch, clamp, lerp } from './math.js';

// Unpacked state of one person at time t. Discrete fields use the last
// sample plus later incapacitations, deaths, prisoner and crew records.
const PS = { x: 0, y: 0, f: 0, posture: 0, status: 0, nerve: 0, pace: 0, lod: 0, busy: 0, sup: 0, ooa: 0, gren: 0, ammo: 0, dist: 0, speed: 0 };
function sampleAt(M, t) { // → [s0, s1, frac]
  const s1 = bsearch(M.T, 1, M.ns, t);
  if (s1 <= 0) return [0, 0, 0];
  if (s1 >= M.ns) return [M.ns - 1, M.ns - 1, 0];
  const s0 = s1 - 1; return [s0, s1, (t - M.T[s0]) / (M.T[s1] - M.T[s0])];
}
function personAt(M, i, s0, s1, fr, out = PS) {
  const a = s0 * M.np + i, b = s1 * M.np + i;
  out.x = lerp(M.X[a], M.X[b], fr); out.y = lerp(M.Y[a], M.Y[b], fr);
  let df = M.FA[b] - M.FA[a]; df = Math.atan2(Math.sin(df), Math.cos(df)); out.f = M.FA[a] + df * fr;
  const k = M.K[a];
  out.posture = k & 3; out.status = (k >> 2) & 3; out.nerve = ((k >> 4) & 3) | ((k >> 22) & 1) << 2; out.pace = (k >> 6) & 7; out.lod = (k >> 9) & 1;
  out.busy = (k >> 10) & 7; out.sup = ((k >> 13) & 15) / 4; out.ooa = (k >> 17) & 1; out.gren = (k >> 18) & 15; out.ammo = M.A[a];
  const changes = M.conditionChanges?.[i];
  if (changes) {
    const start = M.T[s0], cursor = lerp(start,M.T[s1],fr);
    for (const c of changes) if (c.t >= start && c.t <= cursor) {
      out.status = Math.max(out.status,c.status);
      if (c.out) out.ooa = 1;
    }
  }
  out.dist = lerp(M.D[a], M.D[b], fr);
  out.speed = s1 > s0 ? (M.D[b] - M.D[a]) / (M.T[s1] - M.T[s0]) : 0;
  return out;
}
// The force counts and the roster must describe exactly the same people
// at the same cursor. The first category partitions the entire side.
// Wounds and nerve states are overlapping subsets of those in action.
export function personCategories(model, i, t, st, add) {
  if (!Number.isFinite(st.x) || !Number.isFinite(st.y)) return add('unseen');
  if (st.status === 3) return add('dead');
  if (model.prisoners?.get(i)?.t <= t) return add('captive');
  if (st.status === 2 || st.ooa) return add('down');
  add('active');
  if (st.status === 1) add('wounded');
  if (st.nerve >= 1) add('pinned');
  if (st.nerve === 4) add('fallingBack');
  if (st.nerve === 3) add('routed');
}

export function forceTally(model, t) {
  const sides = Array.from({length:Math.max(2,model.sideNames?.length || 0)}, () => ({
    total:0, active:0, down:0, dead:0, captive:0, unseen:0,
    wounded:0, pinned:0, fallingBack:0, routed:0,
  }));
  const count = sides.map(side => key => side[key]++);
  const [s0,s1,fr] = sampleAt(model,t), st = {...PS};
  for (let i=0; i<model.np; i++) {
    const side = model.persons[i].side;
    personAt(model,i,s0,s1,fr,st);
    sides[side].total++;
    personCategories(model,i,t,st,count[side]);
  }
  return sides;
}
function lastBefore(arr, t) { let lo = 0, hi = arr.length; while (lo < hi) { const m = (lo + hi) >> 1; if (arr[m] <= t) lo = m + 1; else hi = m; } return lo > 0 ? arr[lo - 1] : -1e9; }
function cloudAt(c, t) {
  if (t < c.keys[0].t || t > c.end) return null;
  const ks = c.keys;
  let j = 0, end = ks.length;
  while (j+1 < end) {
    const mid = (j+end) >>> 1;
    if (ks[mid].t <= t) j = mid; else end = mid;
  }
  const a = ks[j], b = ks[Math.min(j + 1, ks.length - 1)];
  const fr = b.t > a.t ? clamp((t - a.t) / (b.t - a.t), 0, 1) : 0;
  const fade = clamp((c.end - t) / 2, 0, 1) * clamp((t - ks[0].t) / 0.8 + 0.2, 0, 1);
  return { x: lerp(a.x, b.x, fr), y: lerp(a.y, b.y, fr), sig: lerp(a.sig, b.sig, fr), h: lerp(a.h, b.h, fr), dep: lerp(a.dep, b.dep, fr), fade };
}

export { PS, cloudAt, groundMoving, lastBefore, personAt, sampleAt };

// Slow crawls can advance less than one position quantum between samples.
// Trust the exported pace. The gait phase itself advances with distance.
function groundMoving(st) {
  return st.status < 3 && ((st.posture === 2 && st.pace === 1)
    || st.speed > (st.status >= 2 ? 0.25 : 0.35));
}

// An absent participant's coordinates are NaN until the first sample on the field.
// Prefer the attackers, then everyone visible, then the objective or map centre.
export function openingCenter(M) {
  const [s] = sampleAt(M, 0), attacker = M.meta.attacker ?? 0;
  let ax = 0, ay = 0, na = 0, x = 0, y = 0, n = 0;
  for (let i = 0; i < M.np; i++) {
    const k = s * M.np + i, px = M.X[k], py = M.Y[k];
    if (!Number.isFinite(px) || !Number.isFinite(py)) continue;
    if (M.persons[i].side === attacker) { ax += px; ay += py; na++; }
    x += px; y += py; n++;
  }
  if (na) return [ax / na, ay / na];
  if (n) return [x / n, y / n];
  return M.meta.objective || [M.ter.w / 2, M.ter.h / 2];
}
