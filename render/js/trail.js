// Retrospective movement from decoded screen tracks. The recording can be
// thinned or paged. Never add distance from an earlier page, join gaps,
// extrapolate before arrival, or read ahead to the end of an unfinished run.
import { bsearch, lerp } from './math.js';

export const trailWindows = [60, 300, 900];

// Vehicle positions have their own clock. Extract one slot and keep its
// actual sample times, including the first observation after time zero.
// Continue through a knockout. A stationary wreck is still on the map.
export function vehicleTrack(model, id) {
  const rows = model.ptrack;
  if (!Number.isInteger(id) || id < 0 || !model.platforms?.[id] || !rows?.length) return null;
  const ns = rows.length, offset = 1+5*id;
  const T = new Float64Array(ns), X = new Float64Array(ns), Y = new Float64Array(ns);
  for (let i=0; i<ns; i++) {
    T[i] = rows[i][0];
    X[i] = rows[i][offset];
    Y[i] = rows[i][offset+1];
  }
  return {np:1, ns, T, X, Y, pages:model.pages, origin:model.origin};
}

// Only the continuous part ending at the cursor. A held or interpolated
// position is part of the displayed path, not an observation at kernel rate.
export function movement(model, id, time, seconds) {
  const {np, ns, X, Y, T} = model;
  if (!ns || !Number.isInteger(id) || id < 0 || id >= np ||
      !Number.isFinite(time) || !(seconds > 0) || time < T[0]) return null;
  const end = Math.min(time, T[ns-1]);
  // Keys carried across a page cut support interpolation at the boundary.
  // They do not represent a continuous recording before the cut.
  const available = model.pages?.chunks[model.pages.index]?.from ?? model.origin ?? 0;
  const begin = Math.max(T[0], available, end - seconds);
  if (begin > end) return null;
  const first = Math.max(0, bsearch(T, 1, ns, begin) - 1);
  const points = [];
  function append(t, x, y) {
    if (!Number.isFinite(x) || !Number.isFinite(y)) { points.length = 0; return; }
    const last = points.at(-1);
    if (last?.t === t) return;
    const step = last ? Math.hypot(x-last.x, y-last.y) : 0;
    points.push({t, x, y, distance:(last?.distance || 0) + step});
  }
  for (let s = first; s < ns; s++) {
    const k = s*np + id, t = T[s];
    if (t >= begin && t <= end) append(t, X[k], Y[k]);
    if (t >= end || s === ns-1) break;
    const next = T[s+1];
    const between = at => {
      const f = (at-t)/(next-t);
      append(at, lerp(X[k], X[k+np], f), lerp(Y[k], Y[k+np], f));
    };
    if (t < begin && next > begin) between(begin);
    if (t < end && next > end) between(end);
  }
  if (!points.length) return null;
  const a = points[0], b = points.at(-1);
  let x0 = a.x, x1 = a.x, y0 = a.y, y1 = a.y;
  let still = a, longest = 0, stillAt = null;
  for (const p of points) {
    x0 = Math.min(x0,p.x); x1 = Math.max(x1,p.x);
    y0 = Math.min(y0,p.y); y1 = Math.max(y1,p.y);
    if (p.distance !== still.distance) still = p;
    if (p.t - still.t > longest) { longest = p.t - still.t; stillAt = still.t; }
  }
  return {
    points, start:a.t, end:b.t, distance:b.distance,
    displacement:Math.hypot(b.x-a.x,b.y-a.y),
    bounds:[x0,y0,x1,y1], longest, stillAt,
  };
}

// Round after measuring, including for travels shorter than a metre.
export function metres(value) {
  if (value > 0 && value < .05) return '<0.1 m';
  return (value < 100 ? +value.toFixed(1) : Math.round(value)) + ' m';
}

// Draw in ground coordinates in both the close view and its inset. Keep the
// line legible over foliage and pale earth. Dots are spaced by replay time.
export function drawTrail(g, track, project, mini=false, alternate=false) {
  if (!track?.points.length) return;
  g.save();
  g.lineCap = 'round'; g.lineJoin = 'round';
  g.beginPath();
  const marks = [];
  let nextMark = -Infinity;
  const interval = track.end-track.start > 300 ? 60 : 10;
  let last;
  for (const p of track.points) {
    const at = project(p.x,p.y);
    if (!at) { last = null; continue; } // behind the field camera
    if (last) g.lineTo(...at);
    else g.moveTo(...at);
    last = at;
    if (!alternate && !mini && p.t >= nextMark) { marks.push(last); nextMark = p.t + interval; }
  }
  if (alternate) g.setLineDash(mini ? [4,3] : [8,7]);
  g.strokeStyle = '#0b272cf2'; g.lineWidth = mini ? 3.5 : 5; g.stroke();
  g.strokeStyle = alternate ? '#ff9d7b' : '#7bf3e5'; g.lineWidth = mini ? 1.7 : 2.6; g.stroke();
  g.setLineDash([]);
  if (!last) { g.restore(); return; }
  if (alternate) {
    const r = mini ? 2.5 : 5;
    g.fillStyle = '#ff9d7b';
    g.fillRect(last[0]-r,last[1]-r,2*r,2*r);
    g.strokeStyle = '#1c2427';
    g.lineWidth = 1.5;
    g.strokeRect(last[0]-r,last[1]-r,2*r,2*r);
    g.restore();
    return;
  }
  for (let i=0; i<marks.length; i++) {
    g.fillStyle = i === 0 ? '#11282b' : '#a0fff1';
    g.strokeStyle = i === 0 ? '#a0fff1' : '#0b272c';
    g.lineWidth = i === 0 ? 2 : 1;
    g.beginPath(); g.arc(...marks[i], i === 0 ? 5 : 2.7, 0, Math.PI*2);
    g.fill(); g.stroke();
  }
  g.beginPath(); g.arc(...last,mini ? 3 : 6,0,Math.PI*2);
  g.strokeStyle = '#102524'; g.lineWidth = 3; g.stroke();
  g.strokeStyle = '#f9f3c2'; g.lineWidth = 1.7; g.stroke();
  g.restore();
}
