// Decode the recorder's change-only tracks without any DOM, scene or
// catalogue dependency. Also used by the page verifier and review tools.
import { checkSamples } from './recording.js';

export function decodeTracks(M, d) {
  checkSamples(d.frames2, M.np);
  Object.assign(M, expand(d.frames2, M.np, d.meta, d.distances, 0, d.frames2.length-1));
  if (d.motion_history?.length) M.motion = motionHistory(M,d);
}

// A change of support can straddle a display cut. The public timeline
// must still begin at the cut, so keep a small separate track for poses
// only. It includes the next keys used by the glance test as well.
function motionHistory(M,d) {
  const {np} = M, end = M.T[0], frames = d.motion_history;
  checkSamples(frames,np);
  if (frames.at(-1).t !== end) throw Error('Invalid replay · motion history ends at a different time');
  const first = frames.findIndex(f=>f.t>=end-6);
  const prior = expand(frames,np,d.meta,null,first,frames.length-1);
  const offset = prior.ns-1;
  let after=0;
  while (after<M.ns && M.T[after]<=end+10) after++;
  const ns = offset+after;
  const result = {np,ns,offset};
  for (const key of ['T','X','Y','FA','K','D']) {
    const stride = key==='T' ? 1 : np;
    const ArrayType = M[key].constructor;
    const data = new ArrayType(ns*stride);
    data.set(prior[key].subarray(0,offset*stride));
    data.set(M[key].subarray(0,after*stride),offset*stride);
    result[key] = data;
  }
  // The two distance series meet at the same physical sample.
  for (let i=0;i<np;i++) {
    const bias = M.D[i]-prior.D[offset*np+i];
    for (let j=i;j<offset*np;j+=np) result.D[j]+=bias;
  }
  return result;
}

// Recent shots influence the rifle and the shoulders at the cut. Keep
// them out of the new window's event timeline and round counters.
export function motionShots(model, previous) {
  if (!model.motion) return;
  const {T} = model.motion, rows = previous?.rows || [];
  const recent = new Map(), shots = model.shotsBy.slice();
  for (let j=0;j<rows.length;j+=3) {
    const t = rows[j], id = rows[j+1];
    if (rows[j+2]<0 || t<T[0] || !shots[id]) continue;
    if (!recent.has(id)) recent.set(id,[]);
    recent.get(id).push(t);
  }
  for (const [id, times] of recent) shots[id] = times.concat(shots[id]);
  model.motion.shotsBy = shots;
}

// A sparse recording with thousands of people can expand into gigabytes.
// Keep its original deltas, the global timeline and observations. Materialize
// only a window of the six dense arrays (normally 96 MiB of position data).
// Network pages and live windows are already bounded by their own providers.
export function decodeRecordingTracks(model, doc, capacity=2**22) {
  const {frames2:frames, meta} = doc, {np} = model;
  if (frames.length*np <= capacity || doc.pages || doc.session || doc.distances) {
    decodeTracks(model, doc);
    return;
  }
  const width = Math.max(3, Math.floor(capacity/np));
  checkSamples(frames, np, false, width);
  const end = frames.length-1, duration = doc.duration ?? frames[end].t;
  if (duration < frames[end].t) throw Error('Invalid replay · sample after the end');
  const chunks = [];
  // Keep the support change and neighbouring glances on each side
  // when space permits, without growing the dense track budget.
  for (let start=0; start<end;) {
    let first=start, last=Math.min(end,start+width-1);
    const pad=Math.floor((width-3)/4);
    while (first>0 && start-first<pad && frames[first].t>frames[start].t-6) first--;
    last=Math.min(last,first+width-1);
    let cut=last;
    if (last<end) {
      cut--;
      while (last-cut<=pad && frames[last].t<frames[cut].t+4) cut--;
    }
    chunks.push({first,last,from:start ? frames[start].t : 0,
      to:cut === end ? duration : frames[cut].t});
    start=cut;
  }
  if (!chunks.length) { decodeTracks(model, doc); return; }
  const local = index => {
    const {first,last} = chunks[index];
    return expand(frames,np,meta,null,first,last);
  };
  model.pages = {index:0,chunks,local};
  Object.assign(model, local(0));
}

function expand(F, np, meta, distances, first, last) {
  const ns = last-first+1, T = new Float64Array(ns);
  const X = new Float32Array(ns * np), Y = new Float32Array(ns * np), FA = new Float32Array(ns * np), K = new Int32Array(ns * np), A = new Int32Array(ns * np), D = new Float32Array(ns * np);
  const cx = new Int32Array(np), cy = new Int32Array(np), cf = new Int32Array(np), ck = new Int32Array(np), ca = new Int32Array(np), cd = new Float64Array(np);
  // A man not yet on the field (a unit waiting to arrive, docs/11 §2.7) has no record before his
  // arrival: his place is NaN until his first record (frame.js does not draw him).
  const seen = new Uint8Array(np);
  // Keyed tracks (meta.track_err_m, render/SCHEMA.md frames2): a man's records are keys and he
  // moves on the straight line between consecutive keys (held after his last); the samples
  // between two keys are filled in when the later key arrives. State and ammunition are held from
  // the key before (they change only at keys). Older files: each record holds until the next.
  const keyed = meta?.track_err_m > 0, ks = keyed ? new Int32Array(np) : null;
  // Accumulate earlier deltas without expanding earlier frames. A keyed
  // track may span several windows. Its first change after the cut is still
  // needed to interpolate positions in this window, even minutes earlier.
  for (let s = 0; s < (keyed ? F.length : last+1); s++) {
    const f = F[s], p = f.p;
    for (let k = 0; k < p.length; k += 6) {
      const i = p[k];
      if (s > last && (!seen[i] || ks[i] >= last)) continue;
      const nx = cx[i] + p[k+1], ny = cy[i] + p[k+2];
      // The previous key's distance was recorded in a Float32Array. Recreate
      // that rounding even when the key itself lies outside the current window.
      const d0 = Math.fround(cd[i]);
      if (seen[i]) cd[i] += Math.hypot(nx - cx[i], ny - cy[i]) / 10;
      else cd[i] = distances?.[i] || 0;
      if (keyed && seen[i] && s > first && s - ks[i] > 1) {
        const s0 = ks[i], t0 = F[s0].t, dt = f.t - t0, f0 = cf[i] * Math.PI / 32;
        let df = p[k+3] * Math.PI / 32 - f0; df = Math.atan2(Math.sin(df), Math.cos(df));
        for (let q = Math.max(first,s0+1); q < s && q <= last; q++) {
          const u = (F[q].t - t0) / dt, o = (q-first) * np + i;
          X[o] = (cx[i] + (nx - cx[i]) * u) / 10; Y[o] = (cy[i] + (ny - cy[i]) * u) / 10;
          FA[o] = f0 + df * u; D[o] = d0 + (cd[i] - d0) * u;
        }
      }
      if (keyed) ks[i] = s;
      cx[i] = nx; cy[i] = ny; cf[i] = p[k+3]; ck[i] = p[k+4]; ca[i] = p[k+5]; seen[i] = 1;
    }
    if (s < first || s > last) continue;
    T[s-first] = f.t;
    const o = (s-first) * np;
    for (let i = 0; i < np; i++) {
      X[o+i] = seen[i] ? cx[i] / 10 : NaN; Y[o+i] = seen[i] ? cy[i] / 10 : NaN;
      FA[o+i] = cf[i] * Math.PI / 32; K[o+i] = ck[i]; A[o+i] = ca[i]; D[o+i] = cd[i];
    }
  }
  return {hz:meta?.hz || 2, ns, T, X, Y, FA, K, A, D};
}
