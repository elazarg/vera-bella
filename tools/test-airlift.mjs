// Run with node tools/test-airlift.mjs. No browser or Rust build required.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { decodeAirlift, flightAt, flightStatus, serviceTicker } from '../render/js/airlift.js';

const read = name => readFileSync(new URL('../render/examples/airlift/' + name, import.meta.url));
const gallery = JSON.parse(read('index.json'));
assert.equal(gallery.total_bytes, gallery.entries.reduce((n,e) => n + e.bytes, 0));
assert.deepEqual(gallery.entries.map(e => e.seed), [1,2,7]);
for (const e of gallery.entries) {
  const raw = read(e.file), d = JSON.parse(raw);
  assert.equal(raw.length, e.bytes);
  assert.equal(e.seed, d.meta.seed);
  assert.equal(e.build, d.meta.build);
  assert.equal(e.pack.hash, d.meta.pack_hash);
  assert.equal(e.duration_s, d.duration);
  for (const cue of [e.opening, ...e.opening.chapters]) assert(cue.time_s < d.duration);
  const a = decodeAirlift(d.airlift, d.persons.length);
  assert(a);
  assert.equal(a.patient, d.care[0].patient);
  assert.equal(d.care[0].release_s, d.care[1].release_s);
  assert.equal(flightAt(a, 0).phase, '');
  assert.equal(flightAt(a, 0).pose, null);
  const ticker = serviceTicker(a, d.care);
  assert(ticker.every((v,i) => !i || v.t >= ticker[i-1].t));
  assert.equal(ticker.filter(v => v.kind === 'care').length, 2);
  const at = Object.fromEntries(a.events.map(([t,name]) => [name,t]));
  if (e.seed === 2) {
    assert.equal(at.Cancelled, 4);
    assert.equal(d.outcome, 'TimeLimit');
    assert.equal(a.track.length, 0);
    assert.equal(flightAt(a,d.duration).onboard, false);
    assert.equal(flightStatus(a,d.care,d.duration)[1], 'At the pad');
    continue;
  }
  assert.equal(e.seed === 7, at.Landed > d.care[0].release_s);
  assert.equal(at.Boarded, at.Loading + a.load_s);
  const initial = flightAt(a, at.Loading + 3);
  assert.equal(initial.load, 0.5);
  assert.equal(initial.door, 1);
  assert.equal(initial.pose.altitude, 0);
  assert.equal(flightAt(a, at.Approach - 0.1).pose, null);
  assert(flightAt(a, at.Landed - 2.25).pose.altitude > 0);
  assert.equal(flightAt(a, at.Boarded - 0.1).onboard, false);
  assert.equal(flightAt(a, at.Boarded).onboard, true);
  assert(flightAt(a, at.Departing + 3).pose.altitude > 0);
  assert.equal(flightAt(a, at.Outbound).pose, null);
  assert.equal(flightStatus(a,d.care,at.Delivered)[1], 'Received at hospital');
  assert.deepEqual(flightAt(a, at.Loading + 3), initial);
  assert.equal(decodeAirlift({...a, track:[a.track[1],a.track[0]]}, d.persons.length), null);
}
assert.equal(flightAt(null, 4), null);
assert.equal(decodeAirlift(undefined, 3), null);
console.log('Air ambulance replay checks passed for all three recordings.');
