// Replay-only handoff and pose composition. World positions come from the person tracks.
import { clamp, lerp } from './math.js';
import { PS, personAt, sampleAt } from './query.js';
import { alignedLitter, litterPoses } from './litter-pose.js';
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

// Draw each patient once. Keep the primary interval for single carries and track a pair
// separately when two distinct bearers are attached at once.
function careAt(rows, t) {
  const attached = new Map(), teams = new Map(), released = new Map(), nearby = [];
  for (const r of rows) {
    if (r.pickup_s - REACH_S > t) break;
    const end = r.release_s ?? Infinity;
    if (t >= end && (released.get(r.carrier)?.release_s ?? -1) < end) released.set(r.carrier, r);
    if (t >= end + REACH_S) continue;
    if (t >= r.pickup_s && t < end) {
      const first = attached.get(r.patient);
      if (!first) attached.set(r.patient, r);
      else if (first.carrier !== r.carrier && !teams.has(r.patient)) teams.set(r.patient, [first, r]);
    } else nearby.push(r);
  }
  const carriers = new Map([...attached.values()].map(r => [r.carrier, r]));
  for (const [, second] of teams.values()) carriers.set(second.carrier, second);
  for (const r of nearby) if (!attached.has(r.patient) && !carriers.has(r.carrier)) carriers.set(r.carrier, r);
  return { attached, teams, carriers, released };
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

// During a stationary exercise the patient stays on the bed even when
// the handles are free. Keep actual attachment times separate from display.
function stagedLitters(M, t, care) {
  const groups = new Map();
  for (const r of M.care) {
    if (!groups.has(r.patient)) groups.set(r.patient, []);
    groups.get(r.patient).push(r);
  }
  const display = new Map(care.teams);
  for (const [id, rows] of groups) {
    if (rows.length !== 2 || !rows.every(r => r.litter === true) || care.attached.has(id)) continue;
    if (rows.some(r => care.carriers.has(r.carrier) && care.carriers.get(r.carrier) !== r)) continue;
    const time = rows[0].pickup_s;
    const aligned = at => alignedLitter(rows, bodyAt(M, rows[0].carrier, at),
      bodyAt(M, rows[1].carrier, at), bodyAt(M, id, at));
    if (aligned(time) && aligned(t)) display.set(id, rows);
  }
  return display;
}

function teamPoses(M, rows, bodies, t, scale, floor) {
  if (alignedLitter(rows, ...bodies, bodyAt(M, rows[0].patient, t))) {
    return litterPoses(rows, bodies, t, scale, floor);
  }
  const [first, second] = rows;
  const [a, b] = bodies;
  const start = second.pickup_s;
  const end = Math.min(...rows.map(r => r.release_s ?? Infinity));
  const together = Number.isFinite(end) && first.release_s === second.release_s;
  const span = end - start;
  const join = ease((t - start) / Math.min(0.7, span * 0.5));
  const leave = ease((end - t) / Math.min(LOWER_S, span * 0.5));
  const teamWeight = together ? join : Math.min(join, leave);
  const soloIndex = !together && leave < join && first.release_s === end ? 1 : 0;
  const solo = carePoses(M, rows[soloIndex], bodies[soloIndex], t, scale, floor);
  const litter = rows.every(r => r.litter === true);
  const landing = together && t >= end - Math.min(LOWER_S, span * 0.5);
  const raised = landing ? leave : 1;
  const rest = landing ? bodyAt(M, first.patient, end) : null;
  const x = (a.x + b.x) * 0.5, y = (a.y + b.y) * 0.5;
  const startA = bodyAt(M, first.carrier, first.pickup_s);
  const startB = bodyAt(M, second.carrier, first.pickup_s);
  const startAxis = Math.hypot(startB.x - startA.x, startB.y - startA.y) > 0.05
    ? Math.atan2(startB.y - startA.y, startB.x - startA.x) : startA.f - Math.PI / 2;
  const separation = Math.hypot(b.x - a.x, b.y - a.y);
  const facing = separation > 0.05 ? angleBetween(startAxis, Math.atan2(b.y - a.y, b.x - a.x), ease(separation / 0.65)) : startAxis;
  const phase = (a.dist + b.dist) / 2.2;
  const bob = 0.023 * Math.cos(phase * Math.PI * 4) * ease((a.speed + b.speed) / 1.2);
  const body = passengerPose(phase * Math.PI * 2);
  if (litter) {
    // Rest the legs and arms inside the canvas instead of hanging them beneath it.
    for (const j of ['elL', 'elR', 'hL', 'hR', 'kneeL', 'kneeR', 'footL', 'footR']) body[j][2] = Math.max(0.015, body[j][2]);
  }
  const teamBody = rest && !litter ? blend(pose('hurt', NO_WEAPON), body, raised) : body;
  const floorZ = floor(x, y);
  const patient = {
    patient: blend(solo.patient, teamBody, teamWeight),
    x: lerp(solo.x, rest ? lerp(rest.x, x, raised) : x, teamWeight),
    y: lerp(solo.y, rest ? lerp(rest.y, y, raised) : y, teamWeight),
    z: lerp(solo.z, rest ? lerp(floor(rest.x, rest.y), floorZ + (0.83 + bob) * scale, raised) : floorZ + (0.83 + bob) * scale, teamWeight),
    f: angleBetween(solo.f, rest && !litter ? angleBetween(rest.f, facing, raised) : facing, teamWeight),
  };
  patient.patient.hurt = true;
  const [cf, sf] = [Math.cos(facing), Math.sin(facing)];
  const [pc, ps] = [Math.cos(patient.f), Math.sin(patient.f)];
  const width = (litter ? 0.29 : 0.16) * scale;
  const spread = (litter ? 1.10 : 0.92) * scale;
  const supportZ = litter ? Math.max(floor(patient.x, patient.y) + 0.04 * scale, patient.z - 0.05 * scale) : patient.z - 0.08 * scale;
  if (litter) patient.z = Math.max(patient.z, supportZ + 0.05 * scale);
  const bearers = bodies.map((c, i) => {
    const endSign = i ? 1 : -1;
    const share = teamWeight * raised;
    const px = lerp(c.x, x + endSign * spread * cf, share);
    const py = lerp(c.y, y + endSign * spread * sf, share);
    const inward = facing + (i ? Math.PI : 0);
    const face = angleBetween(i === soloIndex ? solo.face : c.f, angleBetween(c.f, inward, 0.78), teamWeight);
    const ca = Math.cos(face), sa = Math.sin(face);
    const ground = floor(px, py);
    const work = blend(carrierPose(c, c.dist / 1.1), pose('kneel', NO_WEAPON), 1 - raised);
    const carrier = blend(i === soloIndex ? solo.carrier : pose('idle', NO_WEAPON), work, teamWeight);
    const grip = endSign * (litter ? 0.91 : 0.46 * raised) * scale;
    const hands = [-width, width].map(w => {
      const dx = patient.x + pc * grip - ps * w - px, dy = patient.y + ps * grip + pc * w - py;
      return [(ca * dx + sa * dy) / scale, (-sa * dx + ca * dy) / scale, (supportZ - ground) / scale];
    }).sort((u, v) => v[1] - u[1]);
    for (const [j, side] of ['L', 'R'].entries()) handOn(carrier, side, pointBetween(carrier['h' + side], hands[j], teamWeight));
    return { carrier, face, x: px, y: py };
  });
  const canvas = litter && teamWeight > 0 ? {
    x: patient.x, y: patient.y, z: supportZ,
    f: patient.f, scale,
  } : null;
  return { patient, bearers, litter: canvas };
}

export { careAt, carePoses, decodeCare, stagedLitters, stepBack, teamPoses };
