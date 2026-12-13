// Optional WebAssembly source for the regular viewer. A recorded run never
// creates a worker. A live run keeps just a short moving display window.
import { M, set, playing, tNow } from './state.js';
import { decode } from './decode.js';
import { fmtT } from './math.js';

export function openLive(entry, signal, status) {
  const bundle = globalThis.rbLive;
  const url = URL.createObjectURL(new Blob([bundle.source], {type:'text/javascript'}));
  const worker = new Worker(url);
  URL.revokeObjectURL(url);
  const session = {worker, pending:null, error:null, status, waiting:false};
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
        if (data.header) {
          session.header = {...data.header, summary:entry.description};
          return resolve({...session.header, ...data.data, session});
        }
        if (M?.session !== session || data.target !== session.pending) return;
        if (data.progress != null) {
          if (session.waiting) status(data.progress < data.target ?
            'Simulating ' + fmtT(data.progress) + ' / ' + fmtT(data.target) :
            'Preparing playback at ' + fmtT(data.target) + '…');
          return;
        }
        const window = data.data;
        const next = decode({...session.header, ...window}, M.ter);
        // Preserve the scene, camera, selection and static terrain. Invalidate
        // only caches indexed by positions in the previous observation window.
        const tlMarks = next.events.map(e => ({t:e.t, side:next.persons[e.a].side, died:e.kind === 'died'}));
        Object.assign(M, next, {mzCache:null, hist:null, tlMarks, origin:window.origin, saved:window.saved});
        session.pending = null;
        if (session.waiting) { status(''); session.waiting = false; }
        if (tNow > M.duration) set({tNow:M.duration, playing:false});
      } catch (err) { fail(err); }
    };
    const pack = bundle.packs[entry.pack.id];
    worker.postMessage({init:{binary:bundle.binary, ...pack, seed:entry.seed, limit:entry.duration_s}});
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
  const prefetch = playing && hi < model.duration && hi - tNow < 6;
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
