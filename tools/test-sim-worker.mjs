// node tools/test-sim-worker.mjs
// Exercise the real worker message loop without a gallery or a compiled Rust engine.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { pastActivity } from '../render/js/playback.js';
import { runInNewContext } from 'node:vm';

class Clock {
  open() {
    this.time = this.window = 0;
    this.limit = 180;
    this.wasm = { memory: { buffer: new ArrayBuffer(0) } };
    return {};
  }
  advance(seconds) {
    this.time = Math.min(this.limit, this.time + seconds);
    this.ended = this.time === this.limit;
  }
  held() { return 7 << 20; } // close a window on every whole minute
  emit() {
    return JSON.stringify({range:[this.window,this.time],
      frames2:[{}, {s:[this.time,0,0,0,0,0,3, this.time,1,0,0,0,0,1]}],
      pshots:[[this.time,0,0,1]]});
  }
  checkpoint() { return { time: this.time, bytes: new Uint8Array() }; }
  restart() { this.window = this.time; }
}

class WorkerGlobalScope {}
const self = new WorkerGlobalScope();
const replies = [], history = new Map();
let buffered = 0;
const source = readFileSync(new URL('../render/js/sim-worker.js', import.meta.url), 'utf8');
runInNewContext(source + '\nSimEngine = Clock;', {
  Clock, WorkerGlobalScope, self, performance, setTimeout,
  postMessage(message) {
    buffered = message.buffered ?? buffered;
    if (message.activity) history.set(message.activity.to,message.activity);
    if (message.error) throw new Error(message.error);
    if (message.doc && message.target !== undefined) replies.push(message);
  },
});
await self.onmessage({ data: { init: {} } });
assert.equal(buffered, 120, 'paused runs stop simulating two minutes ahead');
for (const time of [0, 59.9, 60, 60.5, 119.9, 120, 180, 60.1]) {
  const target = Math.floor(time);
  await self.onmessage({ data: { time: target } });
  const reply = replies.shift();
  assert.equal(reply.target, target);
  const [start, end] = JSON.parse(reply.doc).range;
  const past = pastActivity(history, start, 2);
  assert.equal(past.start,0);
  assert.deepEqual([...past.personal], [3*start/60,start/60]);
  assert.deepEqual([...past.vehicle], [0,start/60]);
  assert.ok(start <= time && time <= end, `time ${time} outside [${start}, ${end}]`);
  if (time < 180) assert.ok(time < end, 'a boundary needs the next sample');
  assert.equal(!!reply.closed, time < 120);
}
console.log('ok  live seeks at and between cached window boundaries');
