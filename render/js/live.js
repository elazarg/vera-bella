// Optional WebAssembly source for the regular viewer. A recorded run never
// creates a worker. A live run keeps just a short moving display window.
import { M, set, playing, tNow } from './state.js';
import { pastActivity } from './playback.js';
import { actionSpans } from './activity.js';
import { decode } from './decode.js';
import { fmtT } from './math.js';

// The published viewer holds the engine and each pack as files beside it (`sim/`, written by
// tools/gallery-live; gzip, like the recordings), fetched once and only when a simulated entry
// is opened. An entry with `sim` (its arguments, and the points it can be resumed from) is run
// by js/sim-worker.js, which answers with whole replay documents (render/LIVE.md, "Any scenario").
const fetched = new Map();
const once = (key, make) => {
  if (!fetched.has(key)) fetched.set(key, make().catch(err => { fetched.delete(key); throw err; }));
  return fetched.get(key);
};
async function file(name) {
  const url = new URL(`../sim/${name}`, import.meta.url);
  const r = await fetch(url);
  if (!r.ok) throw new Error(`${url}: HTTP ${r.status}`);
  const blob = await r.blob(), head = new Uint8Array(await blob.slice(0, 2).arrayBuffer());
  const body = head[0] === 0x1f && head[1] === 0x8b ? blob.stream().pipeThrough(new DecompressionStream('gzip')) : blob.stream();
  return new Uint8Array(await new Response(body).arrayBuffer());
}
const engine = () => once('engine', async () => {
  const bytes = await file('engine.json');
  try { return await WebAssembly.compile(bytes); } catch (err) {
    throw new Error('This page may not run WebAssembly here, so this entry cannot be simulated (' + err.message + ')');
  }
});
const pack = id => once('pack ' + id, () => file(`${id}.pack.json`));

export async function openLive(entry, signal, status) {
  const bundle = globalThis.rbLive;
  let worker, init;
  if (entry.sim) {
    status('Loading the simulation…');
    const [module, bytes] = await Promise.all([engine(), pack(entry.pack.id)]);
    signal.throwIfAborted();
    worker = new Worker(new URL('./sim-worker.js', import.meta.url));
    const snapshots = (entry.sim.snapshots || []).map(s => ({time:s.time, tick:s.tick, url:new URL(s.file, new URL(entry.src, location.href)).href}));
    init = {module, pack:bytes, id:entry.pack.id, hash:entry.pack.hash, args:entry.sim.args, duration:entry.duration_s, snapshots};
    status('Starting ' + (entry.title || entry.scenario) + '…');
  } else {
    const url = URL.createObjectURL(new Blob([bundle.source], {type:'text/javascript'}));
    worker = new Worker(url);
    URL.revokeObjectURL(url);
    init = {binary:bundle.binary, ...bundle.packs[entry.pack.id], seed:entry.seed, limit:entry.duration_s};
  }
  const session = {worker, history:new Map(), pending:null, error:null, status, waiting:false, buffered:0};
  // A whole document arrives as text (js/sim-worker.js); the streamed kind as a window object.
  const windowOf = data => data.doc ? {...JSON.parse(data.doc), duration:data.duration, origin:data.origin, saved:data.saved} : data.data;
  return new Promise((resolve, reject) => {
    const fail = error => {
      worker.terminate();
      session.error = error;
      reject(error);
    };
    signal.addEventListener('abort', () => fail(new Error('Cancelled')), {once:true});
    worker.onerror = e => fail(new Error(e.message || 'Simulation worker failed'));
    worker.onmessage = ({data}) => {
      try {
        if (data.error) return fail(new Error(data.error));
        if (data.activity) {
          const block = data.activity;
          const old = session.history.get(block.to);
          if (!old || block.from < old.from) {
            session.history.set(block.to,block);
            session.past = null;
          }
          return;
        }
        if (data.buffered != null) session.buffered = data.buffered;
        if (data.header) {
          session.header = {...data.header, summary:entry.description};
          return resolve({...session.header, ...windowOf(data), session});
        }
        if (M?.session !== session) return;
        // The run's end, once known, is the model's (a note between answers carries no window).
        if (data.ended && data.duration < M.duration) { M.duration = data.duration; if (tNow > M.duration) set({tNow:M.duration, playing:false}); }
        if (data.target === undefined || data.target !== session.pending) return;
        if (data.progress != null) {
          if (session.waiting) status(data.fetching ? 'Fetching the saved point at ' + fmtT(data.progress) + '…' :
            data.progress < data.target ?
            'Simulating ' + fmtT(data.progress) + ' / ' + fmtT(data.target) :
            'Preparing playback at ' + fmtT(data.target) + '…');
          return;
        }
        const window = windowOf(data);
        const next = decode({...session.header, ...window}, M.ter);
        // A new model for the new window: what the modules keep per model (vehicle states, gun
        // rows, beliefs, muzzle and activity caches) is rebuilt from it. The scene, camera,
        // selection and static terrain stay; `sceneKey` tells js/vehicles.js its meshes still fit.
        // (timeline marks as js/ui.js `setupUI`: a whole document's events also name vehicles and walls)
        const tlMarks = next.events.filter(e => e.kind === 'died' || e.kind === 'down').map(e => ({t:e.t, side:next.persons[e.a]?.side ?? 0, died:e.kind === 'died'}));
        if (window.origin > 0) {
          if (session.past?.origin !== window.origin) {
            session.past = {origin:window.origin, ...pastActivity(session.history,window.origin,next.np)};
          }
          next.past = session.past;
        }
        if (M.watch) next.watch = Object.assign(M.watch, {spans:actionSpans(next)});
        set({M: Object.assign(next, {session, tlMarks, section:M.section, origin:window.origin, saved:window.saved, sceneKey:M.sceneKey || M, screen:M.screen})});
        session.closed = data.closed;
        session.pending = null;
        if (session.waiting) { status(''); session.waiting = false; }
        if (tNow > M.duration) set({tNow:M.duration, playing:false});
      } catch (err) { fail(err); }
    };
    worker.postMessage({init});
  });
}

// Pause the viewer clock while seeking. Never interpolate before the window
// or display a final position as though it were a missing sample.
export function liveReady(model) {
  const s = model.session;
  if (s.error) {
    if (!s.reported) {
      s.status('Simulation stopped. ' + s.error.message);
      s.reported = true;
      set({playing:false});
    }
    return false;
  }
  const hi = model.T[model.ns-1];
  const out = tNow < model.T[0] || tNow > hi;
  const t = Math.floor(tNow);
  const prefetch = playing && !s.closed && hi < model.duration && hi - tNow < 6;
  if ((out && (s.pending === null || t < s.pending || t > s.pending + 10)) ||
      (prefetch && s.pending === null)) {
    s.pending = t;
    s.worker.postMessage({time:t});
  }
  if (s.waiting !== out) {
    s.waiting = out;
    s.status(out ? 'Simulating to ' + fmtT(tNow) + '…' : '');
  }
  return !out;
}
