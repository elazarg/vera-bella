// Observer-only transport log. Flight geometry and decisions are replay data.
// Use absolute time throughout, including after a backwards seek.
import { clamp, lerp, smooth } from './math.js';

export const phaseNames = new Map([
  ['Requested', 'Flight requested'], ['Delayed', 'Dispatch delayed'], ['Cancelled', 'Flight cancelled'],
  ['Dispatched', 'En route to the field'], ['Approach', 'On approach'], ['Landed', 'On the pad'],
  ['Loading', 'Loading the litter'], ['Boarded', 'Cabin secured'], ['Departing', 'Lifting away'],
  ['Outbound', 'En route to the hospital'], ['Delivered', 'Hospital handover complete'],
]);

export function decodeAirlift(a, count) {
  if (!a || !Number.isInteger(a.patient) || a.patient < 0 || a.patient >= count ||
      !Array.isArray(a.pad) || a.pad.length !== 2 || !a.pad.every(Number.isFinite) ||
      !Number.isFinite(a.load_s) || a.load_s <= 0 ||
      !Array.isArray(a.events) || !Array.isArray(a.track)) return null;
  if (!a.events.every((e,i) => Array.isArray(e) && Number.isFinite(e[0]) && e[0] >= 0 &&
      (!i || a.events[i-1][0] <= e[0]) && phaseNames.has(e[1]))) return null;
  if (!a.track.every((p,i) => Array.isArray(p) && p.length === 4 && p.every(Number.isFinite) &&
      p[2] >= 0 && (!i || a.track[i-1][0] < p[0]))) return null;
  return { ...a, boarded: a.events.find(e => e[1] === 'Boarded')?.[0] ?? Infinity };
}

export function flightAt(a, t) {
  if (!a) return null;
  let phase = '', since = 0, landed = Infinity;
  for (const [time, name] of a.events) {
    if (time > t) break;
    phase = name; since = time;
    if (name === 'Landed') landed = time;
  }
  const onboard = t >= a.boarded;
  const load = phase === 'Loading' ? clamp((t - since) / a.load_s, 0, 1) : 0;
  const door = smooth(0, 1.3, t - landed) * (1 - smooth(0, 1.5, t - a.boarded));
  const state = { phase, since, onboard, load, door, pose: null };
  if (!['Approach','Landed','Loading','Boarded','Departing'].includes(phase) || !a.track.length) return state;
  const i = a.track.findIndex(p => p[0] > t);
  const l = a.track[i < 0 ? a.track.length - 1 : Math.max(0, i - 1)], r = a.track[i] || l;
  const u = l === r ? 0 : clamp((t - l[0]) / (r[0] - l[0]), 0, 1);
  const at = j => lerp(l[j], r[j], u);
  state.pose = { x:a.pad[0], y:at(1), altitude:at(2), pitch:at(3) };
  return state;
}

export function flightStatus(a, care, t) {
  const f = flightAt(a, t);
  const r = care.find(c => c.patient === a.patient);
  const down = r && r.release_s !== null && t >= r.release_s;
  const patient = f.phase === 'Delivered' ? 'Received at hospital' : f.onboard ? 'Aboard' :
    f.phase === 'Loading' ? 'Moving into cabin' : down ? 'At the pad' :
    r && t >= r.pickup_s ? 'With the bearers' : 'Awaiting pickup';
  return [phaseNames.get(f.phase) || 'Awaiting request', patient];
}

// Condense the two simultaneous handle events into one line in the exercise
// ticker. The original per-person carry records remain in the inspect log.
export function serviceTicker(a, care) {
  const list = a.events.filter(([,name]) => name !== 'Requested').map(([t,name]) =>
    ({ t, kind: 'report', text: phaseNames.get(name) }));
  const r = care.find(row => row.patient === a.patient);
  if (r) {
    list.push({ t:r.pickup_s, kind:'care', text:'The bearers lift the litter' });
    if (r.release_s !== null) list.push({ t:r.release_s, kind:'care', text:'The team sets the litter down' });
  }
  return list.sort((x,y) => x.t-y.t);
}
