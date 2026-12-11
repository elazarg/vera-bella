// Beliefs: what a man believes (replay `fbel`, `ebel`, `sightings`; render/SCHEMA.md "Beliefs") and
// the "as he believes" view (B, or the bar's Belief button) of the selected man:
//   - his comrades and the enemy drawn where HE believes them (a mark he follows live: where the
//     man is; an old mark: where the man was when last seen, heard or reported), faded by the
//     mark's age; a thin line from the believed place to the true one (a small hollow ring);
//   - nobody drawn whom he has no mark of;
//   - contacts known only by sound and not tied to a man: a "?" with the error circle;
//   - the enemy bodies reported to him (a headquarters' sightings): where, how many, which way,
//     when seen and when the report came.
// The inspector (any selected man) counts what he knows: comrades marked and how fresh, the
// enemy in sight and remembered, the reports held. Works on any replay that has the sections.
import { M, Selection, tNow } from './state.js';
import { SIDES, TUNE } from './config.js';
import { clamp, fmtT } from './math.js';
import { PS, personAt, sampleAt } from './query.js';
import { cam, project } from './camera.js';
import { groundZ } from './scene.js';

const BV = { on: false };
const FRESH_S = 30; // a mark "fresh" in the inspector's count (rb friend-track's default)
const compass = deg => ['N', 'NE', 'E', 'SE', 'S', 'SW', 'W', 'NW'][((Math.round(deg / 45) % 8) + 8) % 8];

function decodeBeliefs(M, d) {
  M.bel = null;
  if (!d.fbel && !d.ebel && !d.sightings) return;
  const np = M.np, B = { leadersOnly: d.fbel_of === 'leaders', fb: Float64Array.from(d.fbel || []), eb: Float64Array.from(d.ebel || []), fi: [], ei: [], si: [], tDown: new Float64Array(np).fill(Infinity) };
  for (let h = 0; h < np; h++) { B.fi.push([]); B.ei.push([]); B.si.push([]); }
  for (let k = 0; k < B.fb.length; k += 7) { const h = B.fb[k + 1]; if (h >= 0 && h < np) B.fi[h].push(k); }
  for (let k = 0; k < B.eb.length; k += 8) { const h = B.eb[k + 1]; if (h >= 0 && h < np) B.ei[h].push(k); }
  for (const s of d.sightings || []) if (s.h >= 0 && s.h < np) B.si[s.h].push(s);
  // a man down believes nothing new: his picture is frozen when he falls (the export writes no rows after)
  for (const e of M.events) if ((e.kind === 'down' || e.kind === 'died') && e.a >= 0 && e.a < np) B.tDown[e.a] = Math.min(B.tDown[e.a], e.t);
  M.bel = B;
}
const hasBeliefs = () => !!M?.bel;

// His marks at t: { f: Map(who -> {k, x, y, at}), e: Map(key -> {k, x, y, seen, err}), s: Map(witness -> sighting) }.
let cache = null;
function stateOf(h, t) {
  const B = M.bel;
  if (!cache || cache.M !== M || cache.h !== h || t < cache.t) cache = { M, h, t: -Infinity, fk: 0, ek: 0, sk: 0, f: new Map(), e: new Map(), s: new Map() };
  const C = cache, fi = B.fi[h], ei = B.ei[h], si = B.si[h], fb = B.fb, eb = B.eb;
  for (; C.fk < fi.length && fb[fi[C.fk]] <= t; C.fk++) { const o = fi[C.fk], k = fb[o + 3]; if (k < 0) C.f.delete(fb[o + 2]); else C.f.set(fb[o + 2], { k, x: fb[o + 4], y: fb[o + 5], at: fb[o + 6], t: fb[o] }); }
  for (; C.ek < ei.length && eb[ei[C.ek]] <= t; C.ek++) { const o = ei[C.ek], k = eb[o + 3]; if (k < 0) C.e.delete(eb[o + 2]); else C.e.set(eb[o + 2], { k, x: eb[o + 4], y: eb[o + 5], seen: eb[o + 6], err: eb[o + 7], t: eb[o] }); }
  for (; C.sk < si.length && si[C.sk].t <= t; C.sk++) { const s = si[C.sk]; C.s.set(s.report.witness, s); }
  C.t = t; return C;
}

const st0 = { ...PS };
function trueAt(i, t) { const [s0, s1, fr] = sampleAt(M, t); return personAt(M, i, s0, s1, fr, st0); }
// Opacity for a mark of this age, s: 1 when live, falling to 0.3 over a few minutes.
const fade = age => age <= 0 ? 1 : 0.3 + 0.7 * Math.exp(-age / 90);

// The view this frame, or null: {h, of(i) -> [x, y, alpha, age] | null}. frame.js draws person i
// there (or not at all when null); the holder himself is drawn as he is.
function beliefView() {
  if (!BV.on || !M?.bel || Selection.id < 0) return null;
  const h = Selection.id, t = tNow, tb = Math.min(t, M.bel.tDown[h]), C = stateOf(h, tb), np = M.np;
  // a thinned (gallery) replay keeps only leaders' comrade marks: a private's comrades are drawn
  // as they are (NaN: frame.js keeps the true place)
  const side = M.persons[h].side, comradesTrue = M.bel.leadersOnly && !M.persons[h].leader;
  return {
    h, t: tb, comradesTrue,
    of(i) {
      if (i === h) return null;
      if (comradesTrue && M.persons[i].side === side) return [NaN, NaN, 1, 0];
      const f = C.f.get(i);
      if (f) { if (f.k & 4) { const s = trueAt(i, tb); return [s.x, s.y, 1, 0]; } return [f.x, f.y, fade(t - f.at), t - f.at]; }
      const e = C.e.get(i);
      if (e && i < np) { if (e.k & 1) { const s = trueAt(i, tb); return [s.x, s.y, 1, 0]; } return [e.x, e.y, fade(t - e.seen) * (e.k & 2 ? 0.6 : 1), t - e.seen]; }
      return null;
    },
  };
}

// Inspector rows for person i at t (any replay with the sections; nothing otherwise).
function beliefRows(i, t) {
  if (!M?.bel) return [];
  const tb = Math.min(t, M.bel.tDown[i]), C = stateOf(i, tb), side = M.persons[i].side;
  const mates = M.persons.filter(p => p.side === side && p.id !== i).length;
  let fresh = 0, oldest = 0, n = 0;
  for (const [who, f] of C.f) { if (M.persons[who]?.side !== side) continue; n++; const age = f.k & 4 ? 0 : t - f.at; if (age < FRESH_S) fresh++; oldest = Math.max(oldest, age); }
  let live = 0, old = 0, heard = 0;
  for (const [, e] of C.e) { if (e.k & 1) live++; else if (e.k & 2) heard++; else old++; }
  const rows = [M.bel.leadersOnly && !M.persons[i].leader ? ['Comrades known', 'not recorded (thinned replay: leaders only)', ''] : ['Comrades known', `${fresh} of ${mates} fresh (<${FRESH_S} s), ${n} marked${n ? `; oldest mark ${fmtT(oldest)}` : ''}`, n < mates / 2 ? 'warn' : ''],
    ['Enemy known', `${live} in sight or just seen, ${old} remembered, ${heard} heard only`]];
  if (C.s.size) {
    rows.push(['Reports held', `${C.s.size} witness${C.s.size > 1 ? 'es' : ''}`, 'lead']);
    for (const s of [...C.s.values()].sort((a, b) => b.report.observed_at - a.report.observed_at).slice(0, 4)) rows.push([`  ${fmtT(s.received_at)}`, sightText(s.report) + ` (from ${M.persons[s.sender]?.name || '#' + s.sender})`]);
  }
  return rows;
}
function sightText(r) {
  const n = `${r.count} men${r.mounted ? ` (${r.mounted} mounted)` : ''}`, hd = r.heading_deg != null ? `going ${compass(r.heading_deg)}` : 'way unknown';
  return `${n}, ${hd}, seen ${r.first_seen < r.observed_at ? fmtT(r.first_seen) + '-' : ''}${fmtT(r.observed_at)}${r.complete ? ', count complete' : ''}`;
}

// The overlay: true places and the lines to them, heard-only contacts, reported bodies, a banner.
const scr = (x, y, lift = 0) => project(x, y, groundZ(x, y) + lift);
const SIDE_CSS = (s, a = 1) => { const c = SIDES[s % SIDES.length].marker; return `rgba(${c[0]},${c[1]},${c[2]},${a})`; };
function drawBeliefOverlay(og) {
  const V = beliefView(); if (!V) return;
  const h = V.h, C = stateOf(h, V.t), t = tNow, W = cam.W, H = cam.H, side = M.persons[h].side;
  og.save(); og.lineWidth = 1;
  let nf = 0, ne = 0;
  for (let i = 0; i < M.np; i++) {
    if (i === h) continue;
    const b = V.of(i); if (!b) continue;
    if (M.persons[i].side === side) nf++; else ne++;
    if (b[0] !== b[0]) continue; // drawn as he is
    const s = trueAt(i, t), [bx, by] = scr(b[0], b[1]), [tx, ty] = scr(s.x, s.y);
    if (Math.hypot(tx - bx, ty - by) < 3) continue;
    if ((bx < -40 && tx < -40) || (bx > W + 40 && tx > W + 40) || (by < -40 && ty < -40) || (by > H + 40 && ty > H + 40)) continue;
    og.strokeStyle = SIDE_CSS(M.persons[i].side, 0.55); og.setLineDash([2, 3]); og.beginPath(); og.moveTo(bx, by); og.lineTo(tx, ty); og.stroke(); og.setLineDash([]);
    og.strokeStyle = 'rgba(236,227,204,.7)'; og.beginPath(); og.arc(tx, ty, 3, 0, 7); og.stroke();
  }
  // contacts not tied to a man (a shot heard): '?' and the error circle
  og.font = 'bold 11px "Courier New", monospace'; og.textAlign = 'center';
  for (const [key, e] of C.e) {
    if (key < M.np) continue;
    const [x, y] = scr(e.x, e.y), r = Math.max(4, e.err * cam.zoom), a = fade(t - e.seen);
    if (x < -r || x > W + r || y < -r || y > H + r) continue;
    og.strokeStyle = `rgba(230,120,90,${0.6 * a})`; og.beginPath(); og.arc(x, y, r, 0, 7); og.stroke();
    og.fillStyle = `rgba(240,200,170,${a})`; og.fillText('?', x, y + 4); ne++;
  }
  // enemy bodies reported to him
  og.font = '10px "Courier New", monospace';
  for (const [, s] of C.s) {
    const r = s.report, [x, y] = scr(r.at[0], r.at[1]), [hx, hy] = scr(r.head[0], r.head[1]), rad = Math.max(6, r.err_m * cam.zoom), a = fade(t - r.observed_at);
    og.strokeStyle = `rgba(236,227,204,${0.8 * a})`; og.setLineDash([5, 3]); og.beginPath(); og.arc(x, y, rad, 0, 7); og.stroke(); og.setLineDash([]);
    og.lineWidth = 2; og.beginPath(); og.moveTo(x, y); og.lineTo(hx, hy); og.stroke(); og.lineWidth = 1;
    if (r.heading_deg != null) { // an arrowhead at the head, along the way it goes (map frame from true bearing)
      const sun = M.meta?.sun, north = sun ? (sun.north_deg ?? (sun.bearing_deg - sun.az_deg)) : 0, g = (r.heading_deg + north) * Math.PI / 180, ux = Math.sin(g), uy = Math.cos(g);
      const [ax, ay] = scr(r.head[0] + ux * 40, r.head[1] + uy * 40), dx = ax - hx, dy = ay - hy, L = Math.hypot(dx, dy) || 1, px = dx / L, py = dy / L;
      og.beginPath(); og.moveTo(hx + px * 10, hy + py * 10); og.lineTo(hx - py * 5, hy + px * 5); og.lineTo(hx + py * 5, hy - px * 5); og.closePath(); og.fillStyle = `rgba(236,227,204,${a})`; og.fill();
    }
    const txt = `${sightText(r)}; in ${fmtT(s.received_at)}`, w = og.measureText(txt).width + 8;
    og.fillStyle = 'rgba(24,22,17,.85)'; og.fillRect(x - w / 2, y - rad - 18, w, 14); og.fillStyle = `rgba(236,227,204,${Math.max(0.6, a)})`; og.fillText(txt, x, y - rad - 8);
  }
  // banner
  const P = M.persons[h], down = M.bel.tDown[h] <= t;
  const txt = `AS ${P.name.toUpperCase()} BELIEVES${down ? ` (down since ${fmtT(M.bel.tDown[h])})` : ''} · ${V.comradesTrue ? 'comrades as they are (not recorded for him)' : nf + ' comrades'}, ${ne} enemy marked · B: the truth`;
  og.font = '11px "Courier New", monospace'; const w = og.measureText(txt).width + 16;
  const by = H - 104, bx = Math.max(W / 2, 484 + w / 2); // above the bar, right of the feed (ui.js ticker)
  og.fillStyle = 'rgba(24,22,17,.88)'; og.fillRect(bx - w / 2, by, w, 20); og.strokeStyle = SIDE_CSS(side, 0.9); og.strokeRect(bx - w / 2 + 0.5, by + 0.5, w - 1, 19);
  og.fillStyle = '#ece3cc'; og.fillText(txt, bx, by + 14);
  og.restore();
}

export { BV, beliefRows, beliefView, decodeBeliefs, drawBeliefOverlay, hasBeliefs };
