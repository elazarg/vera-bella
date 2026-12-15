// Run with node tools/test-grounds.mjs [gallery folder] [rb grounds --json output file].
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { courses, courseEvents, decodeGrounds, laneAt, runnerRows } from '../render/js/grounds.js';

const root = process.argv[2] || fileURLToPath(new URL('../render/examples/grounds', import.meta.url));
const read = name => readFileSync(resolve(root, name));
const gallery = JSON.parse(read('index.json'));
const results = process.argv[3] ? JSON.parse(readFileSync(process.argv[3])).runs : null;
assert.equal(gallery.total_bytes, gallery.entries.reduce((n,e) => n + e.bytes, 0));
assert.equal(gallery.entries.length, 16);
assert.equal(gallery.featured, gallery.entries[0].file);
assert.equal(decodeGrounds(undefined, 1), null);
const keys = new Set(), clocks = new Map();
let nTags = 0;
for (const e of gallery.entries) {
  const raw = read(e.file), d = JSON.parse(raw);
  assert.equal(raw.length,e.bytes);
  assert.equal(d.meta.seed,e.seed);
  assert.equal(d.meta.build,e.build);
  assert.equal(d.meta.pack_hash,e.pack.hash);
  assert.equal(d.duration,e.duration_s);
  assert(d.persons.every(p => !p.weapon));
  for (const cue of [e.opening,...e.opening.chapters]) assert(cue.time_s >= 0 && cue.time_s < d.duration);
  const g = decodeGrounds(d.grounds,d.persons.length);
  assert(g);
  assert.equal(g.course,e.course);
  assert.equal(g.paint,e.paint);
  assert.equal(g.lanes[0].stations[0].briefing,e.briefing);
  assert.equal(decodeGrounds(g,0),null);
  const key = [e.course,e.briefing,e.paint].join('/');
  keys.add(key);
  if (results) {
    const r = results.find(r => r.seed === e.seed && r.scenario === e.scenario &&
      r.grounds.paint === e.paint && r.grounds.lanes[0].stations[0].briefing === e.briefing);
    assert.deepEqual(g,r.grounds);
    assert.deepEqual(d.airlift,r.airlift);
    assert.deepEqual(d.care,r.care);
  }
  const events = courseEvents(g);
  assert(events.every((v,i) => !i || v.t >= events[i-1].t));
  for (const [i,l] of g.lanes.entries()) {
    const at = t => laneAt(g,i,t);
    assert.equal(at(0).elapsed,0);
    assert.equal(at(l.finish_s-.01).work,null);
    assert.equal(at(l.finish_s).work,l.work_kj);
    assert.equal(at(d.duration).elapsed,l.finish_s-g.start_s);
    const timing = l.stations.map(s => s.offset_ds);
    if (!clocks.has(e.course)) clocks.set(e.course,timing);
    assert.deepEqual(timing,clocks.get(e.course));
    let tags = 0;
    for (const [t,k,m] of l.records) {
      if (m === 'Tag') {
        assert(g.paint);
        assert.equal(at(t).penalty,g.penalty_s);
        assert.equal(at(t+g.penalty_s).penalty,0);
        assert.equal(at(t).tags.length,tags+1);
        assert.equal(at(t-.01).tags.length,tags);
        assert(at(t).signal);
        tags++;
      }
      if (m === 'Pass') {
        assert.equal(at(t-.01).station.runner,l.stations[k].runner);
        assert.equal(at(t).station.runner,l.stations[k+1].runner);
        assert(Math.abs(l.stations[k+1].start[0]-l.stations[k].line[0])>.8);
      }
    }
    nTags += tags;
    assert.equal(at(d.duration).tags.length,tags);
    assert.equal(at(0).tags.length,0);
    const rows = runnerRows(g,l.stations[0].runner,0);
    assert.equal(Object.fromEntries(rows)['Amber crossings'],'0 / 0');
  }
  if (d.airlift) {
    assert.equal(g.course,'Dispatch');
    assert.deepEqual(d.airlift.events[0],[g.lanes[0].finish_s,'Requested']);
    assert.equal(d.airlift.events.at(-1)[1] === 'Delivered',d.outcome === 'AttackerTookObjective');
  }
}
for (const course of courses) for (const briefing of ['Practice','Emergency']) for (const paint of [false,true])
  assert(keys.has([course,briefing,paint].join('/')));
assert(nTags > 0);
console.log('Field day · 16 matched replays, ' + nTags + ' tags, exchanges, scores and backward seeks passed');
