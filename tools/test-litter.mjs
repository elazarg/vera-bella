#!/usr/bin/env -S node --experimental-vm-modules
// Run with Node's VM modules to exercise the real pose and mesh code without WebGL.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createContext, SourceTextModule, SyntheticModule } from 'node:vm';

const context = createContext({});
let vertices, drawn = 0;
const gl = {
  createVertexArray: () => ({}), createBuffer: () => ({}),
  bindBuffer() {}, bindVertexArray() {}, enableVertexAttribArray() {}, vertexAttribPointer() {},
  bufferData: (_, data) => { vertices = Array.from(data); },
  uniformMatrix4fv() {}, uniform1f() {}, uniform4f() {},
  drawArrays: (_, __, count) => { drawn = count; },
};
const mocks = { './config.js': { TUNE: { pitch: 0.7 } }, './gl.js': { gl } };
const modules = new Map();
function resolve(path) {
  if (modules.has(path)) return modules.get(path);
  const mock = mocks[path];
  const m = mock
    ? new SyntheticModule(Object.keys(mock), function () {
      for (const [key, value] of Object.entries(mock)) this.setExport(key, value);
    }, { context })
    : new SourceTextModule(readFileSync(new URL('../render/js/' + path.slice(2), import.meta.url), 'utf8'),
      { context, identifier: path });
  modules.set(path, m);
  return m;
}

const care = resolve('./care.js'), props = resolve('./litter.js');
await care.link(resolve); await care.evaluate();
await props.link(resolve); await props.evaluate();
const { careAt, carePoses, decodeCare, teamPoses } = care.namespace;
const { PS, personAt, sampleAt } = modules.get('./query.js').namespace;

// Three display tracks, with both bearers moving north in parallel.
const T = [0, 3, 3.5, 5, 8, 9];
const M = {
  T, ns: T.length, np: 3,
  X: T.flatMap(() => [-0.7, 0.7, 0]),
  Y: [0, 0, 1, 0, 0, 1, 0.3, 0.1, 0.2, 2.3, 2.1, 2.2, 4, 4, 4, 4, 4, 4],
  FA: T.flatMap(() => [Math.PI / 2, Math.PI / 2, Math.PI / 2]),
  K: T.flatMap(() => [0, 0, 8]), A: new Int32Array(T.length * 3),
  D: [0, 0, 0, 0, 0, 0, 0.3, 0.1, 0.2, 2.3, 2.1, 2.2, 4, 4, 4, 4, 4, 4],
};
const rows = decodeCare({ care: [
  { carrier: 0, patient: 2, pickup_s: 3, release_s: 8 },
  { carrier: 1, patient: 2, pickup_s: 3.5, release_s: 8 },
] }, M);
const flagged = rows.map(r => ({ ...r, litter: true }));
const state = (i, t) => personAt(M, i, ...sampleAt(M, t), { ...PS });
const floor = () => 0;
const team = (intervals, t) => {
  const pair = careAt(intervals, t).teams.get(2);
  return teamPoses(M, pair, pair.map(r => state(r.carrier, t)), t, 1, floor);
};
assert.equal(careAt(rows, 2).attached.size, 0);
assert.equal(careAt(rows, 3.25).carriers.size, 1);
assert.equal(careAt(rows, 5).carriers.size, 2);
assert.equal(careAt(rows, 5).attached.size, 1);
assert.equal(careAt(rows, 8).attached.size, 0);
assert.equal(careAt(rows, 8).released.size, 2);
assert.equal(careAt(flagged.map(r => ({ ...r, pickup_s: 3.5 })), 3.5).carriers.size, 2);
const handoff = careAt([rows[0], { ...rows[1], release_s: 9 }], 8);
assert.equal(handoff.teams.size, 0);
assert.equal(handoff.attached.get(2).carrier, 1);
assert.deepEqual(team(rows, 3.5).patient.z, carePoses(M, rows[0], state(0, 3.5), 3.5, 1, floor).z);
assert.equal(team(rows, 5).litter, null);
assert.equal(team([flagged[0], rows[1]], 5).litter, null);
assert.equal(team([flagged[0], { ...rows[1], litter: 'true' }], 5).litter, null);
const during = team(flagged, 5), lower = team(flagged, 7.99);
const [a, b] = during.bearers;
assert(Math.abs(during.patient.x - (a.x + b.x) / 2) < 1e-8);
assert(Math.abs(during.patient.y - (a.y + b.y) / 2) < 1e-8);
assert(during.patient.z > 0.75 && lower.patient.z < 0.12);
assert(during.patient.z > during.litter.z);
for (const p of [...during.bearers, ...lower.bearers]) {
  for (const side of ['L', 'R']) {
    const hand = p.carrier['h' + side], shoulder = p.carrier['sh' + side];
    assert(hand.every(Number.isFinite));
    assert(Math.hypot(...hand.map((v, i) => v - shoulder[i])) <= 0.641);
  }
}

const { beginLitters, pushLitter, uploadLitters, drawLitters } = props.namespace;
beginLitters();
pushLitter(during.litter);
uploadLitters();
drawLitters({ u: {} });
assert.equal(vertices.length, drawn * 13);
assert(vertices.every(Number.isFinite) && drawn > 100);
drawn = 0;
beginLitters();
drawLitters({ u: {} });
assert.equal(drawn, 0);
console.log('Team carry: half-open intervals, one patient, two bearers, flag-gated finite mesh, and setdown verified.');
