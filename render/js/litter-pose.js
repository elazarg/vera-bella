// Straight two-bearer exercise. All distances are metres in the litter's
// local frame. The simulation supplies the horizontal trajectory.
import { clamp, lerp } from './math.js';

export const RAIL = 0.29, HANDLE = 1.10, REST = 0.17;
const smooth = x => { const u = clamp(x, 0, 1); return u * u * (3 - 2 * u); };
const between = (a, b, u) => a.map((x, i) => lerp(x, b[i], u));
const dot = (a, b) => a.reduce((s, x, i) => s + x * b[i], 0);

// Place the elbow or knee on the circle shared by the two segment spheres.
// Select the bend toward the anatomical pole, keeping the extremity planted.
function bend(a, b, upper, lower, pole) {
  const axis = b.map((v, i) => v - a[i]);
  const d = Math.max(1e-8, Math.hypot(...axis));
  const u = axis.map(v => v / d);
  const parallel = dot(pole, u);
  const outward = pole.map((v, i) => v - parallel * u[i]);
  const x = (upper * upper - lower * lower + d * d) / (2 * d);
  const h = Math.sqrt(Math.max(0, upper * upper - x * x)) / Math.max(1e-8, Math.hypot(...outward));
  return a.map((v, i) => v + x * u[i] + h * outward[i]);
}

function supine() {
  const p = {
    pelvis: [0, 0, 0.09], chest: [-0.44, 0, 0.105], head: [-0.68, 0, 0.125],
    hurt: true, onLitter: true,
  };
  for (const [side, s] of [['L', 1], ['R', -1]]) {
    p['sh' + side] = [-0.43, s * 0.18, 0.10];
    p['el' + side] = [-0.145, s * 0.205, 0.067];
    p['h' + side] = [-0.02 + 0.045 * s, s * 0.043, 0.215];
    p['hip' + side] = [0, s * 0.095, 0.09];
    p['knee' + side] = [0.421, s * 0.112, 0.135];
    p['foot' + side] = [0.811, s * 0.114, 0.052];
    p['toe' + side] = [0.84, s * 0.15, 0.194];
  }
  return p;
}

function bearer(c, handZ, lift, hold, stride, gait, bob, lead) {
  const squat = hold * (1 - lift);
  const hips = 0.893 + bob - 0.46 * squat;
  const trunk = 0.12 + 0.69 * squat;
  const back = -0.285 * squat;
  const shoulder = [back + Math.sin(trunk) * 0.47, 0, hips + Math.cos(trunk) * 0.47];
  const p = {
    pelvis: [back, 0, hips], chest: shoulder,
    head: [shoulder[0] + 0.05 + 0.075 * squat, 0, shoulder[2] + 0.225 - 0.045 * squat],
  };
  for (const [side, s] of [['L', 1], ['R', -1]]) {
    // The stance foot retreats by the distance travelled. A smooth swing
    // brings it forward while the opposite foot stays on the ground.
    const u = (c.dist / stride + (s > 0 ? 0.25 : 0.75) + (lead ? 0.5 : 0)) % 1;
    const swing = clamp((u - 0.54) / 0.46, 0, 1);
    const foot = p['foot' + side] = [
      (0.27 - u + smooth(swing)) * stride * gait,
      s * (0.142 + 0.052 * squat), 0.062 + 0.106 * Math.sin(Math.PI * swing) * gait,
    ];
    const hip = p['hip' + side] = [back, s * 0.106, hips];
    p['knee' + side] = bend(hip, foot, 0.46, 0.445, [1, s * 0.16, 0]);
    const sh = p['sh' + side] = [shoulder[0], s * 0.2, shoulder[2]];
    const hand = p['h' + side] = between([0.13, s * 0.255, 0.79], [0, s * RAIL, handZ], hold);
    p['el' + side] = bend(sh, hand, 0.315, 0.325, [-1, s * 0.34, -0.05]);
  }
  return p;
}

// Accept only a paired, centred, already loaded litter. Older replays
// with staggered joins and manual handoffs retain their own animation.
export function alignedLitter(rows, a, b, patient) {
  return rows.length === 2 && rows.every(r => r.litter === true)
    && rows[0].pickup_s === rows[1].pickup_s && rows[0].release_s === rows[1].release_s
    && rows[0].patient === rows[1].patient && rows[0].carrier !== rows[1].carrier
    && Math.abs(Math.hypot(b.x - a.x, b.y - a.y) - 2 * HANDLE) < 0.12
    && Math.hypot(patient.x - (a.x + b.x) / 2, patient.y - (a.y + b.y) / 2) < 0.08;
}

export function litterPoses(rows, bodies, t, scale, floor) {
  const [a, b] = bodies;
  const start = rows[0].pickup_s, end = rows[0].release_s ?? Infinity;
  const lift = Math.min(smooth((t - start) / 1.15), smooth((end - t) / 1.0));
  const hold = Math.min(smooth((t - start + 0.85) / 0.85), smooth((end + 0.85 - t) / 0.85));
  const x = (a.x + b.x) / 2, y = (a.y + b.y) / 2;
  const f = Math.atan2(b.y - a.y, b.x - a.x);
  const stride = 1.04 * scale;
  const gait = Math.min(smooth((t - start - 1.15) / 0.38), smooth((end - 1 - t) / 0.38),
    smooth((a.speed + b.speed) / 0.8));
  const bob = 0.014 * Math.cos((a.dist + b.dist) * 2 * Math.PI / stride) * gait;
  const z = floor(x, y) + scale * (lerp(REST, 0.781, lift) + bob);
  const bearers = bodies.map((c, i) => {
    const offset = (i ? 1 : -1) * HANDLE * scale;
    const px = x + offset * Math.cos(f), py = y + offset * Math.sin(f);
    const handZ = (z - floor(px, py)) / scale;
    return { x: px, y: py, face: f, carrier: bearer(c, handZ, lift, hold, stride, gait, bob, i === 1) };
  });
  const litter = { x, y, z, f, scale, rigid: true };
  return { bearers, litter, patient: { x, y, z, f, patient: supine() } };
}
