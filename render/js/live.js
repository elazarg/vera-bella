// Optional WebAssembly source for the regular viewer. A recorded run never
// creates a worker. A live run keeps just a short moving display window.
import { M, set, playing, speed, tNow } from './state.js';
import { pastActivity } from './playback.js';
import { actionSpans } from './activity.js';
import { decode } from './decode.js';
import { motionShots } from './tracks.js';
import { fmtT } from './math.js';
import { BIOMES, SCENARIO_BIOME } from './catalogue.js';
import { GAITS } from './sprites.js';
import { snowHistory } from './footfalls.js';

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
    const snow = !!BIOMES[entry.biome || SCENARIO_BIOME[entry.scenario]]?.snow;
    init = {module, pack:bytes, id:entry.pack.id, hash:entry.pack.hash, args:entry.sim.args, duration:entry.duration_s, snapshots, snow};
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
            if (block.snow) {
              const marks=snowHistory(block.snow,GAITS);
              const used=(session.snowBytes || 0)-(old?.snow?.byteLength || 0);
              block.snow = used+marks.byteLength <= (12<<20) ? marks : null;
              session.snowBytes = used+(block.snow?.byteLength || 0);
            }
            session.history.set(block.to,block);
            session.past = null;
          }
          return;
        }
        if (data.buffered != null) session.buffered = data.buffered;
        if (data.header) {
          session.header = {...data.header, summary:entry.description};
          // A dense run can start with only the opening pose. Request
          // its first motion sample while the UI is building terrain.
          if (data.doc && data.buffered === 0 && !data.ended) {
            session.pending = 0;
            worker.postMessage({time:0, through:0});
          }
          return resolve({...session.header, ...windowOf(data), session});
        }
        if (M?.session !== session) {
          // A very fast reply can precede the installation of this scene.
          // Let the normal playback request retry it once the scene exists.
          if (data.doc && data.target === session.pending) session.pending = null;
          return;
        }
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
          motionShots(next, session.history.get(window.origin));
        }
        Object.assign(next,{tlMarks, origin:window.origin, saved:window.saved});
        session.pending = null;
        // Decode at most one adjacent window. Keep its inspector, activity
        // spans and timeline out of the visible model until the shared pose.
        if (session.closed && data.target === M.T[M.ns-1] &&
            tNow >= M.T[0] && tNow < next.T[0]) {
          session.next = {model:next, closed:data.closed};
        } else install(session, next, data.closed);
      } catch (err) { fail(err); }
    };
    worker.postMessage({init});
  });
}

function install(session, next, closed) {
  if (M.watch) next.watch = Object.assign(M.watch,{spans:actionSpans(next)});
  set({M:Object.assign(next,{session, section:M.section, sceneKey:M.sceneKey || M, screen:M.screen})});
  session.closed = closed;
  session.next = null;
  if (session.waiting) { session.status(''); session.waiting = false; }
  if (tNow > M.duration) set({tNow:M.duration, playing:false});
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
  // Closed windows share an end pose with the next window. Events
  // resolved on that tick belong to the following interval, so a seek
  // exactly to the seam must use that interval as well.
  const out = tNow < model.T[0] || tNow > hi || (!!s.closed && tNow === hi && hi < model.duration);
  if (out && s.next) {
    const {model:next, closed} = s.next;
    s.next = null;
    if (tNow >= next.T[0] && tNow <= next.T[next.ns-1]) {
      // A separate end notice can arrive during the prefetch.
      next.duration = Math.min(model.duration, next.duration);
      install(s,next,closed);
      return liveReady(next);
    }
  }
  const t = Math.floor(tNow);
  // Start fetching across a seam only when the simulation is already
  // ahead. Ordinary prefetch still extends the current, open window.
  const prefetch = playing && !out && !s.next && hi < model.duration &&
    (s.closed ? s.buffered > hi && hi - tNow < Math.min(6,1.5*speed) : hi - tNow < 6);
  if ((out && (s.pending === null || t < s.pending || t > s.pending + 10)) ||
      (prefetch && s.pending === null)) {
    s.pending = prefetch && s.closed ? hi : t;
    // On prefetch, ask for at least one new sample. A slow simulation
    // can send a short window well before its 12 s look-ahead is ready.
    s.worker.postMessage({time:s.pending, through:out || s.closed ? -1 : hi});
  }
  if (s.waiting !== out) {
    s.waiting = out;
    s.status(out ? 'Simulating to ' + fmtT(tNow) + '…' : '');
  }
  return !out;
}
