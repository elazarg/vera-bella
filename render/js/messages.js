// Carried messages: a runner or a mounted courier taking a message (an order, a report) from its
// sender to its addressee (replay `msgs` with `ch` = `runner:<carrier>`, and the addressee's `recv`
// or `lost` row; render/SCHEMA.md "Order trace"). Drawn over the map (ui.js drawOverlay):
//   - in flight: a letter marker over the carrier, the way he has come since he set out (a trail
//     in his side's colour), a faint dashed line to where the addressee is, and a label (what he
//     carries, to whom, how long on the road; at overview zoom always, close up when few);
//   - handed over: a ring that pulses at the receiver for 30 s ("knows since"), and the finished
//     journey left as a faint dashed track;
//   - mounted men at overview zoom (under ~7 px a man): a small horse-and-rider glyph instead of
//     a lone dot, so a rider reads as a rider at 3 km.
// The feed gets a line when a carried message is handed over (decode, kind `report`), and the
// inspector lists what a man carries and the reports he has received (rows from here).
// A message's content (a report's count, heading, time seen) is shown when the replay carries it
// (`msgs[k].report`, not exported yet: render/SCHEMA.md "Not exported").
import { M, Selection, tNow } from './state.js';
import { SIDES, TUNE } from './config.js';
import { fmtT } from './math.js';
import { PS, personAt, sampleAt } from './query.js';
import { cam, project } from './camera.js';
import { groundZ } from './scene.js';
import { rideAt } from './horses.js';

const P2 = { ...PS };
let MM = null; // the model being decoded (decodeCouriers runs before it is the shared M)
const model = () => MM || M;
const nameOf = i => model().persons[i]?.name || `#${i}`;
// A man by his unit's name when he leads it under a bare billet name ("PlatoonLeader 0" of "Gamble's headquarters").
const whoOf = i => { const M = model(), P = M.persons[i]; if (!P) return `#${i}`; return P.leader && /^[A-Za-z]+ \d+$/.test(P.name) && M.units[P.unit] ? M.units[P.unit].name : P.name; };
const shortName = i => nameOf(i).replace(/\s*\(.*\)\s*$/, '');
function addrOf(to) { const M = model(), m = /^([PU])(\d+)$/.exec(to || ''); if (!m) return { p: -1, u: -1, name: to || '?' }; return m[1] === 'P' ? { p: +m[2], u: -1, name: whoOf(+m[2]) } : { p: -1, u: +m[2], name: M.units[+m[2]]?.name || to }; }
// Report content as the replay may carry it (msgs[k].report: see the file header).
function reportText(r) {
  if (!r) return '';
  const n = r.count != null ? `${r.count} men${r.mounted ? ` (${r.mounted} mounted)` : ''}` : '', hd = r.heading_deg != null ? `heading ${compass(r.heading_deg)}` : 'heading unknown';
  const seen = r.observed_at != null ? `seen ${r.first_seen != null && r.first_seen < r.observed_at ? fmtT(r.first_seen) + '-' : ''}${fmtT(r.observed_at)}` : '';
  return [n, hd, seen, r.complete ? 'count complete' : ''].filter(Boolean).join(', ');
}
const compass = deg => ['N', 'NE', 'E', 'SE', 'S', 'SW', 'W', 'NW'][((Math.round(deg / 45) % 8) + 8) % 8];
const kindOf = m => m.order !== null && m.order !== undefined ? 'order' : m.re !== null && m.re !== undefined ? 'reply' : 'report';

// After decodeTrace: M.couriers, and a feed line for each handing-over.
function decodeCouriers(M, d) {
  MM = M; try { decodeCouriers1(M, d); } finally { MM = null; }
}
function decodeCouriers1(M, d) {
  M.couriers = [];
  if (!M.traceBy || !d.msgs) return;
  const ends = new Map(); // msg id -> first recv (by an addressee) or lost row
  for (const r of d.trace || []) {
    const [t, kind, who, msg, x] = r;
    if (kind !== 'recv' && kind !== 'lost') continue;
    const e = ends.get(msg);
    if (!e || (kind === 'recv' && (e.kind !== 'recv' || t < e.t))) ends.set(msg, { t, kind, who, q: x, text: r[5] });
  }
  for (const m of d.msgs) {
    const mm = /^runner:(\d+)$/.exec(m.ch || ''); if (!mm) continue;
    const carrier = +mm[1]; if (!(carrier >= 0 && carrier < M.np)) continue;
    const e = ends.get(m.id), to = addrOf(m.to);
    const c = { id: m.id, from: m.from, carrier, to, t0: m.t, t1: e ? e.t : Infinity, got: e && e.kind === 'recv' ? e.who : -1, lost: e && e.kind === 'lost' ? e.text : '', q: e ? e.q : 0, kind: kindOf(m), report: m.report || null };
    M.couriers.push(c);
    if (e) {
      const what = c.kind === 'order' ? 'order' : c.kind === 'reply' ? 'reply' : 'report', content = reportText(c.report);
      const text = c.got >= 0
        ? `${whoOf(c.got)} has ${shortName(c.from)}'s ${what}${content ? ': ' + content : ''} (sent ${fmtT(c.t0)}; ${shortName(c.carrier)}, ${fmtT(c.t1 - c.t0)} on the way)`
        : `${nameOf(c.carrier)}: ${shortName(c.from)}'s ${what} to ${to.name} lost (${c.lost || 'not delivered'})`;
      const ev = { t: c.t1, kind: 'report', a: c.got >= 0 ? c.got : c.carrier, b: c.carrier, text };
      M.events.push(ev); for (const q of new Set([ev.a, ev.b])) if (q >= 0 && q < M.np) M.eventsBy[q].push(ev);
    }
  }
  if (M.couriers.length) M.events.sort((a, b) => a.t - b.t);
}
// Feed text of the send line the export writes ("... (Runner { messenger: PersonId(2) }): runner to Person(PersonId(0))").
function prettyRunner(s) {
  return s.replace(/\(Runner \{ messenger: PersonId\((\d+)\) \}\): runner to Person\(PersonId\((\d+)\)\)/g, (m, a, b) => `sends ${nameOf(+a)} with word to ${whoOf(+b)}`)
    .replace(/\(Runner \{ messenger: PersonId\((\d+)\) \}\)/g, (m, a) => `(by ${nameOf(+a)})`).replace(/PersonId\((\d+)\)/g, (m, i) => nameOf(+i));
}

// Inspector rows for person i at t: what he carries, the last reports he received (and, with a
// report's content in the replay, what it said and when it was seen).
function courierRows(i, t) {
  if (!M.couriers?.length) return [];
  const carrying = M.couriers.filter(c => c.carrier === i && c.t0 <= t && t < c.t1);
  const rows = [['Carrying', carrying.length ? carrying.map(c => `${c.kind} of ${shortName(c.from)} to ${c.to.name}, since ${fmtT(c.t0)}${c.report ? ': ' + reportText(c.report) : ''}`).join('; ') : '—', carrying.length ? 'warn' : '']];
  const got = M.couriers.filter(c => c.got === i && c.t1 <= t);
  if (M.couriers.some(c => c.got === i || c.to.p === i)) {
    rows.push(['Reports in', got.length ? `${got.length}, last at ${fmtT(got.at(-1).t1)} (sent ${fmtT(got.at(-1).t0)})` : 'none yet', got.length ? 'lead' : '']);
    for (const c of got.slice(-3).reverse()) rows.push([`  ${fmtT(c.t1)}`, `${c.kind} of ${shortName(c.from)} by ${shortName(c.carrier)}${c.report ? ': ' + reportText(c.report) : ''}`]);
  }
  return rows;
}

// ---------------------------------------------------------------------------------------------
// Overlay
const SIDE_CSS = s => { const c = SIDES[s % SIDES.length].marker; return `rgb(${c[0]},${c[1]},${c[2]})`; };
const scr = (x, y, lift = 0) => project(x, y, groundZ(x, y) + lift);
function at(i, t) { const [s0, s1, fr] = sampleAt(M, t); return personAt(M, i, s0, s1, fr, P2); }
// The carrier's way from t0 to t1, sampled (screen points).
function trail(i, t0, t1) {
  const n = Math.min(160, Math.max(2, Math.ceil((t1 - t0) / 4))), P = [];
  for (let k = 0; k <= n; k++) { const s = at(i, t0 + (t1 - t0) * k / n); P.push(scr(s.x, s.y)); }
  return P;
}
function poly(og, P) { og.beginPath(); P.forEach((p, k) => k ? og.lineTo(p[0], p[1]) : og.moveTo(p[0], p[1])); }
function letter(og, x, y, col) { // a folded letter above (x, y)
  const w = 11, h = 8, top = y - 22;
  og.strokeStyle = 'rgba(20,16,10,.85)'; og.lineWidth = 3; og.beginPath(); og.moveTo(x, y - 4); og.lineTo(x, top + h); og.stroke();
  og.strokeStyle = col; og.lineWidth = 1; og.stroke();
  og.fillStyle = '#efe6cf'; og.strokeStyle = 'rgba(20,16,10,.9)'; og.lineWidth = 1.2; og.fillRect(x - w / 2, top, w, h); og.strokeRect(x - w / 2 + 0.5, top + 0.5, w - 1, h - 1);
  og.beginPath(); og.moveTo(x - w / 2 + 1, top + 1); og.lineTo(x, top + h * 0.6); og.lineTo(x + w / 2 - 1, top + 1); og.strokeStyle = col; og.stroke();
}
function label(og, x, y, txt, col) {
  og.font = '10px "Courier New", monospace'; const w = og.measureText(txt).width + 8;
  og.fillStyle = 'rgba(24,22,17,.82)'; og.fillRect(x - w / 2, y - 12, w, 14);
  og.strokeStyle = col; og.lineWidth = 1; og.strokeRect(x - w / 2 + 0.5, y - 11.5, w - 1, 13);
  og.fillStyle = '#ece3cc'; og.textAlign = 'center'; og.fillText(txt, x, y - 2); og.textAlign = 'left';
}
function drawCouriers(og, showMarkers) {
  if (!M.couriers?.length || (M.relief && !showMarkers)) return;
  const t = tNow, live = M.couriers.filter(c => c.t0 <= t && t < c.t1), few = live.length <= 6, overview = 1.8 * Math.cos(TUNE.pitch) * cam.zoom < 7;
  const done = M.couriers.length <= 12 ? M.couriers.filter(c => c.t1 <= t && c.got >= 0) : [];
  og.save();
  for (const c of done) { // the finished journeys, faint
    const col = SIDE_CSS(M.persons[c.carrier].side); og.globalAlpha = 0.45; og.setLineDash([4, 4]); og.strokeStyle = col; og.lineWidth = 1.2; poly(og, trail(c.carrier, c.t0, c.t1)); og.stroke(); og.setLineDash([]); og.globalAlpha = 1;
    if (t - c.t1 < 30) { const r = at(c.got, t), [x, y] = scr(r.x, r.y), ph = ((t - c.t1) % 2) / 2; og.strokeStyle = '#efe6cf'; og.lineWidth = 2; og.globalAlpha = 1 - ph; og.beginPath(); og.arc(x, y, 6 + 18 * ph, 0, 7); og.stroke(); og.globalAlpha = 1; }
  }
  for (const c of live) {
    const P = M.persons[c.carrier], col = SIDE_CSS(P.side), sel = Selection.id === c.carrier || Selection.id === c.got || Selection.id === c.from;
    if (!showMarkers && !sel) continue;
    const T = trail(c.carrier, c.t0, t), [x, y] = T[T.length - 1];
    og.strokeStyle = 'rgba(20,16,10,.7)'; og.lineWidth = 4; poly(og, T); og.stroke(); og.strokeStyle = col; og.lineWidth = 2; og.stroke();
    if (c.to.p >= 0) { const r = at(c.to.p, t), [ax, ay] = scr(r.x, r.y); og.setLineDash([3, 5]); og.strokeStyle = 'rgba(239,230,207,.45)'; og.lineWidth = 1; og.beginPath(); og.moveTo(x, y); og.lineTo(ax, ay); og.stroke(); og.setLineDash([]);
      if (!M.relief && (overview || sel)) label(og, ax, ay - 8, c.to.name.replace(/\s*\(.*\)\s*$/, ''), 'rgba(239,230,207,.6)'); }
    letter(og, x, y, col);
    if (!M.relief && few && (overview || sel)) label(og, x, y - 26, `${c.kind} → ${c.to.name.replace(/\s*\(.*\)\s*$/, '')} · ${fmtT(t - c.t0)} out`, col);
  }
  if (!M.relief) for (const c of M.couriers) { // "knows since": the receiver, while the ring pulses and when selected
    if (c.got < 0 || c.t1 > t || (t - c.t1 >= 30 && Selection.id !== c.got)) continue;
    const r = at(c.got, t), [x, y] = scr(r.x, r.y); label(og, x, y - 12, `${whoOf(c.got)}: ${c.kind} in at ${fmtT(c.t1)}`, '#efe6cf');
  }
  og.restore();
}
// Mounted men at overview zoom: a horse-and-rider glyph (a short body along the heading, the rider a
// dot above it), in the side's colour.
function drawRiderGlyphs(og, showMarkers) {
  if (!M.hs || !showMarkers || 1.8 * Math.cos(TUNE.pitch) * cam.zoom >= 7) return;
  const [s0, s1, fr] = sampleAt(M, tNow);
  og.save(); og.lineCap = 'round';
  for (const o of M.hs.list) {
    const i = o.rider, st = personAt(M, i, s0, s1, fr, P2); if (st.status >= 2) continue;
    if (!rideAt(i, tNow, st).horse) continue;
    const [x, y] = scr(st.x, st.y); if (x < -20 || y < -20 || x > cam.W + 20 || y > cam.H + 20) continue;
    const [hx, hy] = scr(st.x + Math.cos(st.f) * 10, st.y + Math.sin(st.f) * 10), d = Math.hypot(hx - x, hy - y) || 1, ux = (hx - x) / d, uy = (hy - y) / d;
    const col = SIDE_CSS(M.persons[i].side);
    og.strokeStyle = 'rgba(20,16,10,.85)'; og.lineWidth = 6; og.beginPath(); og.moveTo(x - ux * 5, y - uy * 5 - 1); og.lineTo(x + ux * 5, y + uy * 5 - 1); og.stroke();
    og.strokeStyle = col; og.lineWidth = 3.5; og.stroke();
    og.beginPath(); og.moveTo(x + ux * 5, y + uy * 5 - 1); og.lineTo(x + ux * 7.5, y + uy * 7.5 - 3.5); og.lineWidth = 2; og.stroke(); // the head
    og.fillStyle = col; og.strokeStyle = 'rgba(20,16,10,.85)'; og.lineWidth = 1.2; og.beginPath(); og.arc(x - ux * 0.5, y - uy * 0.5 - 5.5, 2.4, 0, 7); og.fill(); og.stroke();
  }
  og.restore();
}

export { courierRows, decodeCouriers, drawCouriers, drawRiderGlyphs, prettyRunner, reportText };
