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
      engineering:{mines_fired:[[this.time,8,10]]},
      frames2:[{b:[this.time,2,4,this.time,8,10],g:[this.time-2,1,2,4,0,this.time-1,1,9,9,1]}, {s:[this.time,0,0,0,0,0,3, this.time,1,0,0,0,0,1]}],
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
  const times = Array.from({length:start/60},(_,i)=>(i+1)*60);
  assert.deepEqual(past.blasts.map(b=>[b.t,b.x,b.y]),times.map(t=>[t,2,4]));
  assert.deepEqual(past.throws.map(g=>[g.t,g.x,g.y]),times.map(t=>[t-2,2,4]));
  assert.deepEqual([...past.personal], [3*start/60,start/60]);
  assert.deepEqual([...past.vehicle], [0,start/60]);
  assert.ok(start <= time && time <= end, `time ${time} outside [${start}, ${end}]`);
  if (time < 180) assert.ok(time < end, 'a boundary needs the next sample');
  assert.equal(!!reply.closed, time < 120);
}
console.log('ok  live seeks at and between cached window boundaries');

// Dense observer histories close at quarter-minute boundaries. Exercise
// both sides of each seam, including an out-of-order rewind.
class Dense extends Clock {
  held() { return 30 << 20; }
}
const dense = new WorkerGlobalScope();
runInNewContext(source + '\nSimEngine = Dense;', {
  Dense, WorkerGlobalScope, self: dense, performance, setTimeout,
  postMessage(message) {
    if (message.error) throw new Error(message.error);
    if (message.doc && message.target !== undefined) replies.push(message);
  },
});
await dense.onmessage({data:{init:{}}});
for (const time of [14.9,15,29.9,30,60,94,179.5,180,45,14.5]) {
  await dense.onmessage({data:{time:Math.floor(time)}});
  const reply = replies.shift();
  const [start,end]=JSON.parse(reply.doc).range;
  assert.equal(start, Math.min(165, Math.floor(time/15)*15));
  assert.equal(end, start+15);
  assert.equal(reply.origin,start);
}
console.log('ok  dense windows on quarter minutes preserve interpolation on seeks');

// When a single document does not fit, a seek that closes its target
// window must send that document directly. Also try a cache that fits
// just one window but would evict it during fast speculative work.
class Limited extends Dense {
  reset() { this.open(); this.ended = false; }
  restore({time}) { this.window = this.time = time; this.ended = false; }
}
const oneWindow = Object.assign(new Limited(), {window:150,time:165}).emit().length;
for (const cap of [1, oneWindow]) {
  const worker = new WorkerGlobalScope();
  runInNewContext(source.replace('KEPT = 256 << 20', 'KEPT = '+cap) + '\nSimEngine = Limited;', {
    Limited, WorkerGlobalScope, self:worker, performance:{now:()=>0}, setTimeout,
    postMessage(message) {
      if (message.error) throw new Error(message.error);
      if (message.doc && message.target !== undefined) replies.push(message);
    },
  });
  await worker.onmessage({data:{init:{}}});
  for (const time of [9,14,15,30,61,155,16,14]) {
    await worker.onmessage({data:{time}});
    const reply = replies.shift(), start = Math.floor(time/15)*15;
    assert.equal(reply.target,time);
    assert.equal(reply.origin,start);
    assert.deepEqual(JSON.parse(reply.doc).range,[start,start+15]);
    assert.ok(reply.closed);
    assert.equal(replies.length,0);
  }
}
console.log('ok  active seeks survive eviction and oversized documents');

// Simulate a device taking almost one wall second per simulated second.
// Start with the real initial frame, then prefetch beyond the last sample.
// There must be a new sample without waiting for the full look-ahead.
let wall = 0;
class Slow extends Clock {
  open() { super.open(); return {persons:1200}; }
  advance(n) { super.advance(n); wall += n * 950; }
}
for (const through of [0,1]) {
  wall = 0;
  const slow = new WorkerGlobalScope(), snapshots = [];
  runInNewContext(source + '\nSimEngine = Slow;', {
    Slow, WorkerGlobalScope, self:slow, performance:{now:()=>wall},
    setTimeout(callback) {
      if (wall === 950) slow.onmessage({data:{time:0,through}});
      callback();
    },
    postMessage(message) {
      if (message.error) throw new Error(message.error);
      if (message.doc) snapshots.push(JSON.parse(message.doc).range);
      buffered=message.buffered ?? buffered;
    },
  });
  await slow.onmessage({data:{init:{}}});
  assert.deepEqual(snapshots,[[0,0],[0,through+1]],'return a usable pose before another slow advance');
  assert.equal(buffered,30);
}
console.log('ok  slow scenes return the opening view and extend a prefetch by one sample');
