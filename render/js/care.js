// Replay-only handoff and pose composition. World positions come from the person tracks.
import { clamp, lerp } from './math.js';
import { PS, personAt, sampleAt } from './query.js';
import { pose } from './sprites.js';

const REACH_S = 0.6, LIFT_S = 1.15, LOWER_S = 1.0;
const NO_WEAPON = { kind: 3, len: 1 };
const JOINTS = ['pelvis', 'chest', 'head', 'shL', 'shR', 'elL', 'elR', 'hL', 'hR', 'hipL', 'hipR', 'kneeL', 'kneeR', 'footL', 'footR'];
const pointBetween = (a, b, u) => a.map((v, i) => lerp(v, b[i], u));
function blend(a, b, u) {
  return Object.fromEntries(JOINTS.map(j => [j, pointBetween(a[j], b[j], u)]));
}
function ease(u) {
  u = clamp(u, 0, 1);
  return u * u * (3 - 2 * u);
}
const angleBetween = (a, b, u) => a + Math.atan2(Math.sin(b - a), Math.cos(b - a)) * u;

function decodeCare(d, M) {
  const person = i => Number.isInteger(i) && i >= 0 && i < M.np;
  return (Array.isArray(d.care) ? d.care : []).filter(r =>
    r && person(r.carrier) && person(r.patient) && r.carrier !== r.patient &&
    Number.isFinite(r.pickup_s) && r.pickup_s >= 0 &&
    (r.release_s === null || (Number.isFinite(r.release_s) && r.release_s > r.pickup_s)))
    .sort((a, b) => a.pickup_s - b.pickup_s || a.carrier - b.carrier);
}

// Draw each patient once, on the carrier who first took their weight. An overlapping handoff
// between carriers switches support when that carrier releases the patient.
function careAt(rows, t) {
  const attached = new Map(), released = new Map(), nearby = [];
  for (const r of rows) {
    if (r.pickup_s - REACH_S > t) break;
    const end = r.release_s ?? Infinity;
    if (t >= end && (released.get(r.carrier)?.release_s ?? -1) < end) released.set(r.carrier, r);
    if (t >= end + REACH_S) continue;
    if (t >= r.pickup_s && t < end) {
      if (!attached.has(r.patient)) attached.set(r.patient, r);
    } else nearby.push(r);
  }
  const carriers = new Map([...attached.values()].map(r => [r.carrier, r]));
  for (const r of nearby) if (!attached.has(r.patient) && !carriers.has(r.carrier)) carriers.set(r.carrier, r);
  return { attached, carriers, released };
}

function bodyAt(M, i, t) {
  return personAt(M, i, ...sampleAt(M, t), { ...PS });
}

// The real tracks can end in the same place. A half step back leaves the bearer standing clear
// of the patient's body until the tracks themselves separate.
function stepBack(M, r, c, t, scale) {
  const q = bodyAt(M, r.patient, t);
  const close = 1 - ease(Math.hypot(c.x - q.x, c.y - q.y) / 0.48);
  const step = scale * close * ease((t - r.release_s) / REACH_S);
  const cf = Math.cos(q.f), sf = Math.sin(q.f);
  c.x -= (0.29 * cf + 0.55 * sf) * step;
  c.y += (0.55 * cf - 0.29 * sf) * step;
}

// A supine patient, in their own frame, supported behind the shoulder and thighs. The lower
// legs and forearms lag the carrier's short gait, while the two contact points stay attached.
function passengerPose(phase) {
  const swing = Math.sin(phase), bob = Math.cos(phase * 2);
  return {
    pelvis: [0, 0, 0.04], chest: [-0.41, 0.015, 0.13], head: [-0.64, 0.04, 0.08 + 0.025 * bob],
    shL: [-0.40, 0.19, 0.13], shR: [-0.42, -0.18, 0.10],
    elL: [-0.24, 0.24, 0.02], elR: [-0.31, -0.22, -0.13],
    hL: [-0.12, 0.06, 0.14], hR: [-0.10, -0.18, -0.21 + 0.04 * swing],
    hipL: [0, 0.10, 0.05], hipR: [0, -0.10, 0.04],
    kneeL: [0.39, 0.14, 0.02], kneeR: [0.37, -0.13, -0.04],
    footL: [0.68 + 0.04 * swing, 0.15, -0.25 + 0.025 * bob],
    footR: [0.67 + 0.03 * swing, -0.16, -0.33 - 0.02 * bob],
  };
}

function carrierPose(c, phase) {
  const weight = ease((c.speed - 0.06) / 0.45);
  const p = blend(pose('idle', NO_WEAPON), pose('walk0', NO_WEAPON, phase), weight);
  // A broad, slightly bent stance, torso forward over a short stride.
  const load = 0.024 * Math.cos(phase * Math.PI * 4) * weight;
  for (const j of JOINTS) {
    const q = p[j];
    if (j.startsWith('foot') || j.startsWith('knee') || j.startsWith('hip')) {
      q[0] *= 0.72;
      q[1] *= 1.2;
    }
    if (!j.startsWith('foot')) q[2] -= 0.055 + load;
    if (['head', 'chest', 'shL', 'shR'].includes(j)) q[0] += 0.13;
  }
  return p;
}

function handOn(p, side, point) {
  const shoulder = p['sh' + side];
  const length = Math.hypot(...point.map((v, i) => v - shoulder[i]));
  const hand = p['h' + side] = pointBetween(shoulder, point, Math.min(1, 0.64 / Math.max(length, 0.01)));
  const elbow = p['el' + side] = pointBetween(shoulder, hand, 0.5);
  elbow[0] -= 0.09;
  elbow[1] += side === 'L' ? 0.12 : -0.12;
  elbow[2] -= 0.075;
}

function carePoses(M, r, c, t, scale, floor) {
  const end = r.release_s ?? Infinity;
  const span = end - r.pickup_s;
  const lift = ease((t - r.pickup_s) / Math.min(LIFT_S, span * 0.5));
  const lower = ease((end - t) / Math.min(LOWER_S, span * 0.5));
  const raised = Math.min(lift, lower), after = t >= end;
  const active = t >= r.pickup_s && !after;
  const landing = t >= end - Math.min(LOWER_S, span * 0.5);
  const anchorTime = landing ? end : Math.max(0, r.pickup_s - 0.04);
  const q = bodyAt(M, r.patient, anchorTime);
  const phase = c.dist / 1.1;
  const approach = Math.hypot(q.x - c.x, q.y - c.y) > 0.12 ? Math.atan2(q.y - c.y, q.x - c.x) : c.f;
  const ready = active ? 1 : after ? ease((end + REACH_S - t) / REACH_S) : ease((t - r.pickup_s + REACH_S) / REACH_S);
  const face = angleBetween(c.f, approach, ready * (1 - raised) * (landing ? 0.2 : 1));
  const ca = Math.cos(face), sa = Math.sin(face);
  const ground = floor(c.x, c.y), z = ground + (0.95 + 0.023 * Math.cos(phase * Math.PI * 4) * ease(c.speed / 0.6)) * scale;
  const f = angleBetween(q.f, face - Math.PI / 2, raised);
  const x = lerp(q.x, c.x + ca * 0.45 * scale, raised);
  const y = lerp(q.y, c.y + sa * 0.45 * scale, raised);
  const pz = lerp(floor(q.x, q.y), z, raised);
  const patient = blend(pose('hurt', NO_WEAPON), passengerPose(phase * Math.PI * 2), raised);
  patient.hurt = true;
  for (const s of ['L', 'R']) {
    const foot = patient['foot' + s];
    patient['toe' + s] = [foot[0] + lerp(0.13, 0.065, raised), foot[1], foot[2] - lerp(0.02, 0.12, raised)];
  }

  const crouch = pose('kneel', NO_WEAPON);
  for (const j of ['head', 'chest', 'shL', 'shR']) { crouch[j][0] += 0.24; crouch[j][2] -= 0.18; }
  const carrier = blend(carrierPose(c, phase), crouch, ready * (1 - raised));
  if (after && ready > 0) {
    // Place the outside foot first as he rises away from the patient.
    const u = clamp((t - end) / REACH_S, 0, 1), swing = Math.sin(Math.PI * u);
    carrier.footL[1] += 0.16 * swing;
    carrier.footL[2] += 0.11 * swing;
    carrier.kneeL[1] += 0.10 * swing;
  }
  const pc = Math.cos(f), ps = Math.sin(f);
  const contact = (a, b, depth) => {
    const [u, v, h] = pointBetween(a, b, 0.5);
    const dx = (x - c.x) / scale + pc * u - ps * v, dy = (y - c.y) / scale + ps * u + pc * v;
    return [ca * dx + sa * dy, -sa * dx + ca * dy, (pz - ground) / scale + h - depth];
  };
  handOn(carrier, 'L', pointBetween(carrier.hL, contact(patient.chest, patient.shR, 0.10), ready));
  handOn(carrier, 'R', pointBetween(carrier.hR, contact(patient.hipL, patient.kneeL, 0.11), ready));
  return { carrier, face, patient, x, y, z: pz, f };
}

export { careAt, carePoses, decodeCare, stepBack };
