// The simulation, run in the page's own worker (render/LIVE.md, "Any scenario"). A classic
// script with no imports: the viewer starts it as a worker, the tools load its text in Node
// (tools/gallery-live) and use `SimEngine` alone.
//
// The engine is the harness built for wasm32 (crates/harness/examples/browser.rs): it runs any
// scenario of the pack it is given and hands back the replay document of the run so far, in the
// recorded format (render/SCHEMA.md), written by the recorder `rb replay` uses. A copy of the
// instance's memory, taken between calls, is a point the run can be resumed from; stored as the
// difference from the copy taken at the start, most of it is zeros.
'use strict';

class SimEngine {
  // module: the compiled engine. pack: the bytes of a pack file (tools/gallery-live: the pack
  // and the packs it stands on). id: the pack's. args: as `rb replay` takes them.
  constructor(module, pack, id, args) {
    Object.assign(this, { module, pack, id, args, decoder: new TextDecoder() });
    this.instantiate();
  }
  instantiate() {
    const { module, pack, id, args } = this;
    const w = this.wasm = new WebAssembly.Instance(module, {}).exports;
    const head = new TextEncoder().encode([id, args.length, ...args].join('\0') + '\0');
    const size = head.length + pack.length, at = w.reserve_input(size) >>> 0; // (an address past 2 GiB comes back negative)
    const input = new Uint8Array(w.memory.buffer, at, size);
    input.set(head); input.set(pack, head.length);
    this.opened = false; this.broken = false;
  }
  text(at) { const size = this.wasm.output_len() >>> 0; return this.decoder.decode(new Uint8Array(this.wasm.memory.buffer, at >>> 0, size)); }
  // A panic traps: the message it left is the error, and the instance is finished.
  call(name, ...a) {
    try { return this.wasm[name](...a); } catch (err) {
      let said = ''; try { said = this.text(this.wasm.failure()); } catch { /* no message */ }
      this.broken = true;
      throw new Error(said || err.message);
    }
  }
  // The gallery's runs of the pack (tools/gallery-live). The instance is then spent.
  shelf() { return JSON.parse(this.text(this.call('shelf'))); }
  // Begin the run: the scene as it stands at 0 is its first sample.
  open(baseLimit = Infinity) {
    this.info = JSON.parse(this.text(this.call('open')));
    this.limit = this.info.limit_s;
    this.opened = true; this.ended = false;
    this.sync();
    // Opening the scenario can grow memory by hundreds of MiB. Check the
    // final size before allocating a copy, even for the initial checkpoint.
    this.base = this.wasm.memory.buffer.byteLength <= baseLimit ? this.memory() : null;
    return this.info;
  }
  sync() { this.time = this.wasm.clock(); this.window = this.wasm.window(); }
  memory() { return new Uint8Array(this.wasm.memory.buffer).slice(); }
  advance(seconds) { this.ended = this.call('advance', seconds) === 1; this.sync(); return this.ended; }
  held() { return this.wasm.held() >>> 0; }
  // The replay document of the window so far, as text.
  emit() { return this.text(this.call('emit')); }
  // Begin a new window here: the tracks of the next document start at this time.
  restart() { this.call('restart'); this.sync(); }
  result() { return JSON.parse(this.text(this.call('result'))); }
  checkpoint() { return { time: this.time, tick: this.wasm.ticks(), bytes: this.memory() }; }
  // A fresh instance also resets the stack pointer and lets the allocator see the exact memory
  // size it had when the copy was made.
  instanceFrom(bytes) {
    const w = new WebAssembly.Instance(this.module, {}).exports;
    const pages = (bytes.byteLength - w.memory.buffer.byteLength) / 65536;
    if (!Number.isInteger(pages) || pages < 0) throw new Error('Incompatible memory size');
    if (pages) w.memory.grow(pages);
    new Uint8Array(w.memory.buffer).set(bytes);
    return w;
  }
  restore({ tick, bytes }) { this.resume(this.instanceFrom(bytes), tick); }
  resume(w, tick) {
    if (w.ticks() !== tick) throw new Error('Checkpoint tick mismatch');
    this.wasm = w; this.broken = false;
    this.ended = w.advance(0) === 1;
    this.sync();
  }
  // Apply the published XOR delta directly to the original memory. If
  // the base did not fit, reopening recreates it in the destination.
  // Do not advance (even by zero) before applying the delta.
  async restoreDelta({tick}, stream) {
    if (this.base) this.wasm = this.instanceFrom(this.base);
    else this.reset();
    const memory = this.wasm.memory, initial = memory.buffer.byteLength;
    let bytes = new Uint8Array(memory.buffer), at = 0;
    const reader = stream.getReader();
    for (;;) {
      const {value, done} = await reader.read();
      if (done) break;
      const end = at + value.length;
      if (end > bytes.length) {
        memory.grow(Math.ceil((end - bytes.length) / 65536));
        bytes = new Uint8Array(memory.buffer);
      }
      // Beyond the initial memory the delta already is the final data.
      const n = Math.max(0, Math.min(initial - at, value.length));
      for (let i=0; i<n; i++) bytes[at+i] ^= value[i];
      if (n < value.length) bytes.set(value.subarray(n), at+n);
      at = end;
    }
    if (at !== bytes.length) throw new Error('Incompatible memory size');
    this.resume(this.wasm, tick);
  }
  reset() {
    if (this.base) return this.restore({ tick: 0, bytes: this.base });
    // The compiled module, pack and original arguments (including the seed)
    // are enough to reproduce tick zero when no checkpoint fits.
    this.instantiate();
    this.open(0);
  }
  // A copy as its difference from the start, and back (memory only grows).
  difference() { return SimEngine.xor(this.memory(), this.base); }
  static xor(bytes, base) { for (let i = 0; i < base.length; i++) bytes[i] ^= base[i]; return bytes; }
}

// Dense formations can accumulate hundreds of MiB before the first
// minute. Check large windows every 15 seconds, keeping the normal
// one-minute cadence for smaller runs. Never cut at the opening sample.
function windowDue(time,held) {
  const t = Math.round(time);
  return t>0 && ((t%60===0 && held>(6<<20)) || (t%15===0 && held>(24<<20)));
}

function windowActivity(doc,from,to,snow=false) {
  // The next recorder starts with empty shot tracks. Preserve just the
  // time, participant and count for the inspector and the full timeline.
  // Vehicle events are a separate series, flagged with -1.
  const data = JSON.parse(doc), rows = [], blasts = [], throws = [];
  for (const f of data.frames2 || []) {
    const s = f.s;
    if (s) for (let k=0; k<s.length; k+=7) rows.push(s[k],s[k+1],s[k+6]);
    // Ground marks outlast the display window. Only keep positions and
    // times, including grenade throws so the crater size stays consistent.
    if (f.b) for (let k=0; k<f.b.length; k+=3) {
      const [t,x,y] = f.b.slice(k,k+3);
      if (!data.engineering?.mines_fired?.some(([at,mx,my]) => Math.abs(t-at)<1.2 && Math.hypot(x-mx,y-my)<3))
        blasts.push({t,x,y});
    }
    if (f.g) for (let k=0; k<f.g.length; k+=5) {
      if (f.g[k+4]!==1) throws.push({t:f.g[k],x:f.g[k+2],y:f.g[k+3]});
    }
  }
  for (const [time,,,id] of data.pshots || []) rows.push(time,id,-1);
  const activity = {from,to,rows:Float64Array.from(rows),blasts,throws};
  // Only a snow replay needs past footfalls. Bound the transient decode
  // and omit windows where the positions may include passengers.
  const np=data.persons?.length;
  if (snow && np && data.frames2?.length && np*data.frames2.length<=131072 &&
      !data.platforms?.length && !data.horses?.length && !data.care?.length && !data.airlift) {
    activity.snow={np,distances:data.distances,meta:{track_err_m:data.meta?.track_err_m},
      frames2:data.frames2.map(({t,p})=>({t,p}))};
  }
  return activity;
}

// ---- The worker ----
// The page asks for a time (`{time}`); the answer is the document of a window that holds it.
// Between requests the run works a short way ahead, so a later time is usually there already. A
// window is closed and a new one begun when it reaches the display budget; closed
// windows are kept (up to KEPT bytes of text) and served as they are.
if (typeof WorkerGlobalScope !== 'undefined' && self instanceof WorkerGlobalScope) {
  const AHEAD = 12, KEPT = 256 << 20, COPIES = 192 << 20, SLICE_MS = 40, REPLY_MS = 330;
  let buffer = 120, batch = 1, lastStepMs = 0, snow = false;
  let requested = 0, engine, shown = 0, wanted = null, busy = false, copied = 0;
  let closed = [];              // windows no longer recorded: {from, to, doc}
  const points = new Map();     // time -> {time, tick, bytes} | {time, tick, url}: where the run can resume
  const sleep = () => new Promise(resolve => setTimeout(resolve, 0));
  const saved = () => [...points.keys()].sort((a, b) => a - b);
  const duration = () => engine.ended ? engine.time : Math.max(shown, engine.time);
  const about = extra => ({ origin: engine.window, saved: saved(), buffered: engine.time, ended: engine.ended, ...extra });

  function close() {
    if (engine.time <= engine.window) return;
    const from = engine.window;
    const doc = engine.emit();
    const window = {from, to:engine.time, doc};
    if (doc.length <= KEPT) {
      closed = closed.filter(w => w.from !== from);
      closed.push(window);
      let total = 0;
      for (let k = closed.length - 1; k >= 0; k--) { total += closed[k].doc.length; if (total > KEPT) { closed.splice(0, k + 1); break; } }
    }
    // Avoid running so far ahead of a paused observer that the worker
    // starts evicting windows the viewer has yet to see.
    if (doc.length > (24 << 20)) buffer = Math.min(buffer,30);
    const activity = windowActivity(doc,from,engine.time,snow);
    postMessage({activity}, [activity.rows.buffer]);
    return window;
  }
  function keep(published) { // a point to resume from, while there is room
    if ((!published && points.has(engine.time)) || engine.ended) return;
    const size = engine.wasm.memory.buffer.byteLength;
    if (copied + size > COPIES) return;
    points.set(engine.time, {...published, ...engine.checkpoint()}); copied += size;
  }
  // Adapt the batch to the last measured advance. This only changes
  // when the host yields. The kernel still processes every tick.
  function step(seconds) {
    const second = Math.round(engine.time);
    const count = Math.max(1, Math.min(seconds, batch, 15 - second % 15));
    const start = performance.now();
    engine.advance(count);
    const used = Math.max(.1,performance.now()-start);
    lastStepMs = used / count;
    batch = Math.max(1,Math.min(5,Math.floor(SLICE_MS / lastStepMs)));
    if (!engine.ended && windowDue(engine.time,engine.held())) {
      const window = close();
      engine.restart(); keep();
      return window;
    }
  }
  // Put the engine where it can reach `t` soonest: where it is, a point at or before `t`, or 0.
  async function place(t) {
    if (t >= engine.window && t <= engine.time) return;
    const from = Math.max(0, ...[...points.keys()].filter(p => p <= t));
    if (t > engine.time && engine.time >= from) return;
    close();
    if (engine.time > engine.window && engine.time < t) keep();
    if (!from) { engine.reset(); return; }
    const p = points.get(from);
    if (p.bytes) return engine.restore(p);
    postMessage({ progress: from, target: t, fetching: true });
    const r = await fetch(p.url); if (!r.ok) throw new Error(p.url + ': HTTP ' + r.status);
    await engine.restoreDelta(p, r.body.pipeThrough(new DecompressionStream('gzip')));
    if (engine.time !== from) throw new Error('Checkpoint time mismatch');
    keep(p); // Otherwise the entry keeps only its URL for a later seek.
  }
  // Consecutive windows share a sample. A request for the whole second at
  // the seam must also be able to interpolate the fraction that follows it.
  function serveClosed(t, old = closed.find(w => t >= w.from && t < w.to)) {
    if (!old) return false;
    postMessage({ target: t, doc: old.doc, ...about({ origin: old.from, duration: duration(), closed: true }) });
    return true;
  }
  async function serve({time:t, through = -1}) {
    const inWindow = t >= engine.window && t <= engine.time;
    if (!inWindow && serveClosed(t)) return;
    await place(t);
    // The next interpolation sample is mandatory. Further look-ahead
    // is a preference. A dense scene should not have to simulate the
    // next twelve seconds to answer a request for the first frame.
    const goal = Math.min(engine.limit, Math.ceil(t)+AHEAD);
    const minimum = Math.min(goal, Math.max(Math.floor(t)+1, Math.floor(through)+1));
    const begun = performance.now();
    let slice = begun;
    // A fast rewind can finish its window within one scheduling
    // slice. That avoids emitting a large partial document just before
    // the same window closes. Never wait on a full minute of work.
    const extra = engine.time < goal ? Math.min(engine.limit, t + buffer) : goal;
    while (!engine.ended) {
      const elapsed = performance.now() - begun;
      const remaining = (elapsed < SLICE_MS ? extra : goal) - engine.time;
      // A usable sample may already be waiting, especially during scene
      // setup. Avoid starting another costly second just to extend it.
      if (engine.time >= minimum && (remaining <= 0 || elapsed + lastStepMs >= REPLY_MS)) break;
      const cut = step(Math.max(1, Math.min(5, Math.ceil(remaining))));
      // The requested window is ready. Deliver it even if it cannot be
      // cached, before any more run-ahead could evict it.
      if (cut && cut.from <= t && t < cut.to) return serveClosed(t, cut);
      if (performance.now() - slice > 100) {
        postMessage({ progress: engine.time, target: t });
        await sleep();
        if (wanted !== null) return;
        slice = performance.now();
      }
    }
    postMessage({ target: t, doc: engine.emit(), ...about({ duration: duration() }) });
  }
  // Bound speculative work even if the viewer stays paused.
  async function runOn() {
    let told = performance.now();
    while (wanted === null && engine.time < requested + buffer && !engine.ended && !engine.broken) {
      const slice = performance.now();
      while (performance.now() - slice < SLICE_MS && engine.time < requested + buffer && !engine.ended) step(1);
      if (performance.now() - told > 1000 || engine.ended || engine.time >= requested + buffer) { postMessage(about({ duration: duration() })); told = performance.now(); }
      await sleep();
    }
  }
  self.onmessage = async ({ data }) => {
    try {
      if (data.init) {
        const { module, pack, id, hash, args, snapshots = [] } = data.init;
        snow = !!data.init.snow;
        shown = data.init.duration || 0;
        engine = new SimEngine(module, pack, id, args);
        // Budget all retained images together, including the initial one.
        const info = engine.open(COPIES);
        copied = engine.base?.byteLength || 0;
        if (hash && info.pack_hash !== hash) throw new Error('The pack published is not the one this run was listed with');
        if (!shown) shown = engine.limit;
        for (const s of snapshots) points.set(s.time, s);
        const t0 = performance.now();
        // At high density even the first second can take seconds of
        // wall time. Display the actual opening positions immediately.
        if (info.persons >= 768) buffer = 30;
        else {
          const budget = info.persons < 256 ? 1500 : 400;
          while (engine.time < AHEAD && !engine.ended && performance.now() - t0 < budget) step(1);
        }
        postMessage({ header: {}, info, doc: engine.emit(), ...about({ duration: duration() }) });
      } else {
        requested = data.time;
        wanted = data;
        if (busy) return;
      }
      busy = true;
      for (;;) {
        while (wanted !== null) { const t = wanted; wanted = null; await serve(t); }
        await runOn();
        if (wanted === null) break;
      }
      busy = false;
    } catch (ex) {
      postMessage({ error: ex.message || String(ex) });
    }
  };
}
