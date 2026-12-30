// node tools/test-sim-memory.mjs
// Exercise SimEngine and the worker loop without a generated gallery. The
// fake engine grows from one Wasm page to two while opening the scenario.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { runInNewContext } from 'node:vm';
import { gzipSync } from 'node:zlib';

const page = 65536;
const source = readFileSync(new URL('../render/js/sim-worker.js', import.meta.url), 'utf8')
  .replace('KEPT = 256 << 20', 'KEPT = 40'); // retain just the last two windows
const input = { module: {}, pack: new TextEncoder().encode('pack'), id: 'demo', args: ['--seed', '7'] };
const delta = new Uint8Array(3*page);
new Uint32Array(delta.buffer,page,3).set([180,180,123 ^ 456]);
delta[delta.length-1]=7;
class WorkerGlobalScope {}

async function start(snapshots, pages=1) {
  const opens = [], replies = [], fetched = [], self = new WorkerGlobalScope();
  class Instance {
    constructor(module) {
      assert.equal(module, input.module);
      const memory = new WebAssembly.Memory({ initial: 1 });
      // Keep the clock in linear memory so checkpoint restores are real.
      const state = () => new Uint32Array(memory.buffer, page, 3);
      let length = 0;
      const output = data => {
        const bytes = new TextEncoder().encode(JSON.stringify(data));
        new Uint8Array(memory.buffer).set(bytes);
        length = bytes.length;
        return 0;
      };
      this.exports = {
        memory, reserve_input: n => { length = n; return 0; }, output_len: () => length,
        open() {
          opens.push(new TextDecoder().decode(new Uint8Array(memory.buffer, 0, length)));
          memory.grow(1);
          state().set([0,0,123]);
          return output({ limit_s: 360 });
        },
        advance(n) {
          const s = state();
          if (memory.buffer.byteLength === 3*page) {
            assert.equal(s[2],456,'delta combined with the original base');
            assert.equal(new Uint8Array(memory.buffer).at(-1),7,'last byte past the base');
          }
          s[0] = Math.min(s[0] + n, 360);
          return Number(s[0] === 360);
        },
        window: () => state()[1], clock: () => state()[0], ticks: () => state()[0],
        held: () => 7 << 20, restart() { state()[1] = state()[0]; },
        emit: () => output({ range: [state()[1], state()[0]] }),
      };
    }
  }
  const code = source.replace('COPIES = 192 << 20', 'COPIES = '+pages*page);
  const SimEngine = runInNewContext(code + '\nSimEngine;', {
    self, WorkerGlobalScope, WebAssembly: { Instance }, TextEncoder, TextDecoder, setTimeout, DecompressionStream,
    fetch:async url=>{
      fetched.push(url);
      return new Response(gzipSync(delta));
    },
    performance: { now: () => 0 }, // let the same windows fill on slow test hosts
    postMessage(message) {
      assert.equal(message.error, undefined);
      if (message.doc) replies.push(message);
    },
  });
  const memory = SimEngine.prototype.memory;
  let copies = 0;
  SimEngine.prototype.memory = function () { copies++; return memory.call(this); };
  await self.onmessage({ data: { init: { ...input, snapshots } } });
  return { self, SimEngine, opens, replies, fetched, copies: () => copies };
}

const live = await start([]);
assert.equal(live.copies(), 0, 'check the post-open memory size before copying');
await live.self.onmessage({ data: { time: 241 } });
await live.self.onmessage({ data: { time: 3 } }); // the first window was evicted
assert.deepEqual(live.opens, Array(2).fill(['demo', '2', '--seed', '7', 'pack'].join('\0')));
assert.equal(live.copies(), 0, 'rewind must stay within the same budget');
assert.equal(live.replies.at(-1).target, 3);
assert.deepEqual(JSON.parse(live.replies.at(-1).doc).range, [0, 60]);

// The two-page base and the local 60/120 s points count against the
// same budget as the three-page published image. With eight pages the
// worker can keep a two-page local point at 123 s, but must fetch again.
for (const [pages,initial,final,downloads] of [[1,0,0,2],[3,1,1,2],[7,3,3,2],[8,3,4,2],[9,3,4,1]]) {
  const published = await start([{ time: 180, tick: 180, url: 'point.gz' }],pages);
  assert.equal(published.copies(),initial,'initial image and local points');
  for (const time of [183,3,183]) {
    await published.self.onmessage({data:{time}});
    const reply = published.replies.at(-1);
    assert.equal(reply.target,time);
    assert.deepEqual(JSON.parse(reply.doc).range,time===3 ? [0,60] : [180,240]);
  }
  assert.equal(published.copies(),final,'retain a published image only if it fits');
  assert.deepEqual(published.fetched,Array(downloads).fill('point.gz'));
}
const exact = new live.SimEngine(input.module, input.pack, input.id, input.args);
exact.open(2*page);
assert.equal(exact.base.byteLength,2*page,'a base that fits still enables fast rewinds');
// A chunk can straddle the end of the base. Growing the memory detaches
// existing typed-array views, so check both parts after that transition.
const chunks = (end=delta.length) => new ReadableStream({
  start(c) {
    c.enqueue(delta.subarray(0,page+5));
    c.enqueue(delta.subarray(page+5,end));
    c.close();
  },
});
await exact.restoreDelta({tick:180},chunks());
assert.equal(exact.time,180);
assert.equal(new Uint32Array(exact.base.buffer,page,3)[2],123,'base remains immutable');
await assert.rejects(exact.restoreDelta({tick:180},chunks(delta.length-1)),/Incompatible memory size/);
await assert.rejects(exact.restoreDelta({tick:181},chunks()),/Checkpoint tick mismatch/);
const tool = new live.SimEngine(input.module, input.pack, input.id, input.args);
tool.open();
assert.equal(tool.base.byteLength,2*page,'gallery tools keep their unbounded baseline');
tool.wasm.held=()=>-1;
assert.equal(tool.held(),0xffffffff,'Wasm byte counts are unsigned');
console.log('ok  live memory budget, deterministic rewind, published points and gallery tools');
