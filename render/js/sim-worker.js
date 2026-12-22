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
    const w = this.wasm = new WebAssembly.Instance(module, {}).exports;
    const head = new TextEncoder().encode([id, args.length, ...args].join('\0') + '\0');
    const size = head.length + pack.length, at = w.reserve_input(size) >>> 0; // (an address past 2 GiB comes back negative)
    const input = new Uint8Array(w.memory.buffer, at, size);
    input.set(head); input.set(pack, head.length);
    this.opened = false;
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
  open() {
    this.info = JSON.parse(this.text(this.call('open')));
    this.limit = this.info.limit_s;
    this.opened = true; this.ended = false;
    this.sync();
    this.base = this.memory();
    return this.info;
  }
  sync() { this.time = this.wasm.clock(); this.window = this.wasm.window(); }
  memory() { return new Uint8Array(this.wasm.memory.buffer).slice(); }
  advance(seconds) { this.ended = this.call('advance', seconds) === 1; this.sync(); return this.ended; }
  held() { return this.wasm.held(); }
  // The replay document of the window so far, as text.
  emit() { return this.text(this.call('emit')); }
  // Begin a new window here: the tracks of the next document start at this time.
  restart() { this.call('restart'); this.sync(); }
  result() { return JSON.parse(this.text(this.call('result'))); }
  checkpoint() { return { time: this.time, tick: this.wasm.ticks(), bytes: this.memory() }; }
  // A fresh instance also resets the stack pointer and lets the allocator see the exact memory
  // size it had when the copy was made.
  restore({ tick, bytes }) {
    const w = new WebAssembly.Instance(this.module, {}).exports;
    const pages = (bytes.byteLength - w.memory.buffer.byteLength) / 65536;
    if (!Number.isInteger(pages) || pages < 0) throw new Error('Incompatible memory size');
    if (pages) w.memory.grow(pages);
    new Uint8Array(w.memory.buffer).set(bytes);
    if (w.ticks() !== tick) throw new Error('Checkpoint tick mismatch');
    this.wasm = w; this.broken = false;
    this.ended = w.advance(0) === 1;
    this.sync();
  }
  reset() { this.restore({ tick: 0, bytes: this.base }); }
  // A copy as its difference from the start, and back (memory only grows).
  difference() { return SimEngine.xor(this.memory(), this.base); }
  static xor(bytes, base) { for (let i = 0; i < base.length; i++) bytes[i] ^= base[i]; return bytes; }
}

// ---- The worker ----
// The page asks for a time (`{time}`); the answer is the document of a window that holds it.
// Between requests the run works a short way ahead, so a later time is usually there already. A
// window is closed and a new one begun when the recorder holds more than HELD bytes; closed
// windows are kept (up to KEPT bytes of text) and served as they are.
if (typeof WorkerGlobalScope !== 'undefined' && self instanceof WorkerGlobalScope) {
  const AHEAD = 12, BUFFER = 120, HELD = 6 << 20, KEPT = 256 << 20, COPIES = 192 << 20, SLICE_MS = 40;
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
    closed = closed.filter(w => w.from !== from);
    const doc = engine.emit();
    closed.push({from, to:engine.time, doc});
    // The next recorder starts with empty shot tracks. Preserve just the
    // time, participant and count for the inspector and the full timeline.
    // Vehicle events are a separate series, flagged with -1.
    const data = JSON.parse(doc), rows = [];
    for (const f of data.frames2 || []) {
      const s = f.s;
      if (s) for (let k=0; k<s.length; k+=7) rows.push(s[k],s[k+1],s[k+6]);
    }
    for (const [time,,,id] of data.pshots || []) rows.push(time,id,-1);
    const packed = Float64Array.from(rows);
    postMessage({activity:{from,to:engine.time,rows:packed}}, [packed.buffer]);
    let total = 0;
    for (let k = closed.length - 1; k >= 0; k--) { total += closed[k].doc.length; if (total > KEPT) { closed.splice(0, k + 1); break; } }
  }
  function keep() { // a point to resume from, while there is room
    if (points.has(engine.time) || engine.ended) return;
    const size = engine.wasm.memory.buffer.byteLength;
    if (copied + size > COPIES) return;
    points.set(engine.time, engine.checkpoint()); copied += size;
  }
  // One step of the run; a new window where the recorder holds enough, on a whole minute.
  function step(seconds) {
    const second = Math.round(engine.time);
    engine.advance(Math.max(1, Math.min(seconds, 60 - second % 60)));
    if (!engine.ended && engine.held() > HELD && Math.round(engine.time) % 60 === 0) { close(); engine.restart(); keep(); }
  }
  async function unpack(url) {
    const r = await fetch(url); if (!r.ok) throw new Error(url + ': HTTP ' + r.status);
    const stream = r.body.pipeThrough(new DecompressionStream('gzip'));
    return new Uint8Array(await new Response(stream).arrayBuffer());
  }
  // Put the engine where it can reach `t` soonest: where it is, a point at or before `t`, or 0.
  async function place(t) {
    if (t >= engine.window && t <= engine.time) return;
    const from = Math.max(0, ...[...points.keys()].filter(p => p <= t));
    if (t > engine.time && engine.time >= from) return;
    close();
    if (engine.time > engine.window && engine.time < t) keep();
    if (!from) { engine.reset(); return; }
    let p = points.get(from);
    if (!p.bytes) { // published: the difference from the start, gzip
      postMessage({ progress: from, target: t, fetching: true });
      p = { ...p, bytes: SimEngine.xor(await unpack(p.url), engine.base) };
      points.set(from, p); copied += p.bytes.length;
    }
    engine.restore(p);
  }
  // Consecutive windows share a sample. A request for the whole second at
  // the seam must also be able to interpolate the fraction that follows it.
  function serveClosed(t) {
    const old = closed.find(w => t >= w.from && t < w.to);
    if (!old) return false;
    postMessage({ target: t, doc: old.doc, ...about({ origin: old.from, duration: duration(), closed: true }) });
    return true;
  }
  async function serve(t) {
    const inWindow = t >= engine.window && t <= engine.time;
    if (!inWindow && serveClosed(t)) return;
    await place(t);
    // At least AHEAD seconds past `t`, and as far as a third of a second of work goes: a page
    // playing faster than the run can be simulated is answered a few times a second, not each step.
    const goal = Math.min(engine.limit, Math.ceil(t) + AHEAD), begun = performance.now(), behind = engine.time < goal;
    let slice = begun;
    while ((engine.time < goal || (behind && engine.time < t + BUFFER && performance.now() - begun < 330)) && !engine.ended) {
      step(Math.max(1, Math.min(5, Math.ceil(goal - engine.time))));
      if (performance.now() - slice > 100) {
        postMessage({ progress: engine.time, target: t });
        await sleep();
        if (wanted !== null) return;
        slice = performance.now();
      }
    }
    // Running ahead may itself have closed the requested window.
    if (t < engine.window && serveClosed(t)) return;
    postMessage({ target: t, doc: engine.emit(), ...about({ duration: duration() }) });
  }
  // Bound speculative work even if the viewer stays paused.
  async function runOn() {
    let told = performance.now();
    while (wanted === null && engine.time < requested + BUFFER && !engine.ended && !engine.broken) {
      const slice = performance.now();
      while (performance.now() - slice < SLICE_MS && engine.time < requested + BUFFER && !engine.ended) step(1);
      if (performance.now() - told > 1000 || engine.ended || engine.time >= requested + BUFFER) { postMessage(about({ duration: duration() })); told = performance.now(); }
      await sleep();
    }
  }
  self.onmessage = async ({ data }) => {
    try {
      if (data.init) {
        const { module, pack, id, hash, args, snapshots = [] } = data.init;
        shown = data.init.duration || 0;
        engine = new SimEngine(module, pack, id, args);
        const info = engine.open();
        if (hash && info.pack_hash !== hash) throw new Error('The pack published is not the one this run was listed with');
        if (!shown) shown = engine.limit;
        for (const s of snapshots) points.set(s.time, s);
        const t0 = performance.now();
        while (engine.time < AHEAD && !engine.ended && performance.now() - t0 < 1500) step(1);
        postMessage({ header: {}, info, doc: engine.emit(), ...about({ duration: duration() }) });
      } else {
        requested = wanted = data.time;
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
