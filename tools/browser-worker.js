// Bundled after browser-engine.mjs as one module worker. Snapshots never
// enter the viewer model. Only a short, replaceable observation window does.
let engine, wanted = null, busy = false, historyFrames = [], origin = 0;
const checkpoints = new Map();
const sleep = () => new Promise(resolve => setTimeout(resolve, 0));
async function unpack(text) {
  const data = typeof text !== 'string' ? text :
    Uint8Array.fromBase64 ? Uint8Array.fromBase64(text) : Uint8Array.from(atob(text), c => c.charCodeAt(0));
  const stream = new Blob([data]).stream().pipeThrough(new DecompressionStream('gzip'));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}
function remember(f) {
  historyFrames.push(f);
  if (historyFrames.length > 46) historyFrames.shift();
  if (f.end || (f.t !== 600 && f.t !== 1200) || checkpoints.has(f.t)) return;
  const snap = engine.checkpoint();
  checkpoints.set(f.t, snap);
  // Larger scenes can have substantial scratch space. Compress after the
  // copy, allowing playback (and restores from the raw copy) to continue.
  if (typeof CompressionStream !== 'undefined') {
    const stream = new Blob([snap.bytes]).stream().pipeThrough(new CompressionStream('gzip'));
    new Response(stream).arrayBuffer().then(data => {
      checkpoints.set(f.t, {time:f.t, tick:snap.tick, data});
    }).catch(() => {}); // The in-memory checkpoint remains available.
  }
}
function windowData() {
  // Convert absolute observations into the same signed deltas as a replay.
  let prev, clouds = new Set();
  const events2 = [];
  const frames2 = historyFrames.map(f => {
    const p = f.p.slice();
    if (prev) for (let k = 0; k < p.length; k += 6) {
      p[k+1] -= prev[k+1]; p[k+2] -= prev[k+2];
      const state = (p[k+4] >> 2) & 3;
      if (state >= 2 && state !== ((prev[k+4] >> 2) & 3)) {
        const name = engine.header.persons[p[k]].name;
        events2.push([f.t, state === 3 ? 'died' : 'down', p[k], -1, name + (state === 3 ? ' died' : ' is down')]);
      }
    }
    prev = f.p;
    const next = new Set();
    for (let k = 0; k < f.k.length; k += 7) next.add(f.k[k]);
    const kx = [...clouds].filter(x => !next.has(x));
    clouds = next;
    return {...f, p, kx};
  });
  const last = frames2.at(-1);
  return {frames2, events2, duration:last.end ? last.t : engine.limit, outcome:last.end || '', origin,
          saved:[...checkpoints.keys()].sort((a,b) => a-b)};
}
async function seek(target) {
  const available = t => t >= historyFrames[0].t && t <= engine.time;
  if (!available(target)) {
    const from = Math.max(0, ...[...checkpoints.keys()].filter(t => t <= target));
    if (target < engine.time || from > engine.time) {
      if (!from) engine.reset();
      else {
        const snap = checkpoints.get(from);
        engine.restore(snap.bytes ? snap : {...snap, bytes:await unpack(snap.data)});
      }
      origin = from;
      historyFrames = [engine.sample(false)];
    }
  }
  let lastUpdate = performance.now();
  // Yield periodically so dragging elsewhere can interrupt a long seek.
  const end = Math.min(engine.limit, Math.ceil(target) + 12);
  while (engine.time < end && !historyFrames.at(-1).end) {
    remember(engine.sample(true));
    if (performance.now() - lastUpdate > 100) {
      postMessage({progress:engine.time, target, origin});
      await sleep();
      if (wanted !== null) return;
      lastUpdate = performance.now();
    }
  }
  postMessage({target, data:windowData()});
}
self.onmessage = async ({data}) => {
  try {
    if (data.init) {
      const {binary, pack, snapshots, hash, seed, limit} = data.init;
      const module = await WebAssembly.compile(await unpack(binary));
      engine = new Engine(module, await unpack(pack), seed, limit);
      if (engine.header.meta.pack_hash !== hash) throw Error('Scenario input hash mismatch');
      for (const snap of snapshots) checkpoints.set(snap.time, snap);
      remember(engine.sample(false));
      remember(engine.sample(true));
      postMessage({header:engine.header, data:windowData()});
      return;
    }
    wanted = data.time;
    if (busy) return;
    busy = true;
    while (wanted !== null) {
      const target = wanted;
      wanted = null;
      await seek(target);
    }
    busy = false;
  } catch (ex) {
    postMessage({error:ex.message || String(ex)});
  }
};
