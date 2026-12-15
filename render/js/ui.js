// UI: HUD, timeline, minimap, inspect panel, overlay labels, picking.
import { drawCourse, laneAt, runnerRows } from './grounds.js';
import { flightAt, flightStatus } from './airlift.js';
import { BIO, LOOK, M, SCENE, Selection, TER, playing, showMarkers, speed, tNow } from './state.js';
import { drawVehicleOverlay, drawVehiclesMinimap, vehicleInfo, vehicleInspect, vehicleTally } from './vehicles.js';
import { SIDES, TUNE } from './config.js';
import { bsearch, clamp, fmtT, fmtTick, rgb } from './math.js';
import { BUSY, NERVE, PACE, POSTURE, REGIONS, STATUS, replyKindSent } from './decode.js';
import { PS, personAt, sampleAt } from './query.js';
import { cam, project, unproject } from './camera.js';
import { groundH, groundZ } from './scene.js';
import { figureScale } from './frame.js';
import { horseRows, uformAt } from './horses.js';
import { engPersonRows } from './engineering.js';
import { courierRows, drawCouriers, drawRiderGlyphs, prettyRunner } from './messages.js';
import { beliefView, beliefRows, drawBeliefOverlay } from './beliefs.js';
import { drawMomentMarks, renderMoments } from './moments.js';

const $ = id => document.getElementById(id);
const ov = $('ov'), og = ov.getContext('2d');
const mm = $('mm'), mg = mm.getContext('2d'); let mmBase = null, mmScale = 1;
const tl = $('tl'), tg = tl.getContext('2d');
const TIMELINE_INSET = 8;
const TIME_STEPS = [1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600];
let tallyCache = '', lastTickerKey = '', inspectKey = '', inspectTab = 'state';
// Forget the HUD caches and the minimap base (a new replay is loading).
function resetHUD() { tallyCache = ''; lastTickerKey = ''; inspectKey = ''; inspectTab = 'state'; mmBase = null; }
function setInspectTab(tab) { inspectTab = tab; }

// Kicker: era and season. The season comes from a date in the place or summary line when there
// is one (6 December 1944: winter), else from the ground's palette; no place name (the place line has it).
const MONTH_SEASON = { january: 'winter', february: 'winter', march: 'early spring', april: 'spring', may: 'late spring', june: 'early summer', july: 'summer', august: 'late summer', september: 'early autumn', october: 'autumn', november: 'late autumn', december: 'winter' };
function setKicker(status = M?.meta.status) {
  if (!LOOK.E) return;
  const txt = `${$('place')?.textContent || ''} ${$('sub')?.textContent || ''} ${M?.summary || ''}`.toLowerCase();
  const m = txt.match(/\b(january|february|march|april|may|june|july|august|september|october|november|december)\b(?=[^.]*\b1[5-9]\d\d\b)/);
  const season = m ? MONTH_SEASON[m[1]] : BIO.season;
  const era = M.airlift ? 'Rescue exercise' : [LOOK.E.label, season].filter(Boolean).join(' · ');
  if (M.grounds) {
    const g = M.grounds, briefing = g.lanes[0].stations[0].briefing;
    $('kick').textContent = 'Field day · ' + briefing + (g.paint ? ' · Paint' : ' · Timed') + ' · Exercise replay';
    return;
  }
  $('kick').innerHTML = `${M?.session ? 'Live · WebAssembly · ' : '<span class="replay-kicker">After-action replay · </span>'}${esc(era)}${status === 'wip' ? ' · <b class="wip">Work in progress</b>' : ' · Ready for the viewer'}`;
}
function setupUI() {
  $('title').textContent = M.scenario.charAt(0).toUpperCase() + M.scenario.slice(1); // browser.js describeCurrent names it properly
  $('sub').textContent = M.summary + (M.version < 2 ? ' (schema v1 replay: reduced detail)' : ''); $('sub').title = M.summary;
  setKicker();
  // minimap base: albedo with hill shading, fitted into ~220 px
  const t = TER, maxS = 220; mmScale = Math.min(maxS / t.w, maxS / t.h);
  mm.width = Math.round(t.w * mmScale); mm.height = Math.round(t.h * mmScale);
  mmBase = document.createElement('canvas'); mmBase.width = mm.width; mmBase.height = mm.height;
  const g = mmBase.getContext('2d'); g.drawImage(SCENE.albedoCv, 0, 0, mm.width, mm.height);
  const img = g.getImageData(0, 0, mm.width, mm.height);
  for (let y = 0; y < mm.height; y++) for (let x = 0; x < mm.width; x++) {
    const wx = x / mmScale, wy = t.h - y / mmScale, d = Math.max(4, 0.6 / mmScale); // a large map: slopes over a minimap pixel
    const s = clamp(1 + (groundH(wx - d, wy) - groundH(wx + d, wy) + groundH(wx, wy + d) - groundH(wx, wy - d)) * (d > 4 ? 1.6 / d : 0.25), 0.6, 1.35);
    const o = (y * mm.width + x) * 4; img.data[o] *= s; img.data[o + 1] *= s; img.data[o + 2] *= s;
  }
  g.putImageData(img, 0, 0);
  g.lineCap = 'round';
  if (t.exc) for (const e of t.exc) {
    g.strokeStyle = 'rgba(40,30,20,.95)'; g.lineWidth = Math.max(1.2, e.w * mmScale);
    g.beginPath(); const T = e.trace; g.moveTo(T[0][0] * mmScale, (t.h - T[0][1]) * mmScale);
    if (T.length === 1) g.lineTo(T[0][0] * mmScale + 0.5, (t.h - T[0][1]) * mmScale); for (let k = 1; k < T.length; k++) g.lineTo(T[k][0] * mmScale, (t.h - T[k][1]) * mmScale); g.stroke();
  }
  for (const w of t.walls) { g.strokeStyle = w.mat === 'Hedge' ? 'rgba(30,50,24,.9)' : w.mat === 'Earth' ? 'rgba(80,64,44,.8)' : 'rgba(225,218,200,.9)'; g.lineWidth = w.mat === 'Hedge' ? 1.6 : 1; g.beginPath(); g.moveTo(w.ax * mmScale, (t.h - w.ay) * mmScale); g.lineTo(w.bx * mmScale, (t.h - w.by) * mmScale); g.stroke(); }
  // timeline ticks
  M.tlMarks = [];
  for (const e of M.events) if (e.kind === 'died' || e.kind === 'down') M.tlMarks.push({ t: e.t, side: M.persons[e.a]?.side ?? 0, died: e.kind === 'died' });
  tl.setAttribute('aria-valuemax', String(M.duration));
  tl.setAttribute('aria-label', M.session ? 'Simulation time' : 'Replay time');
  tl.title = M.session ? 'Drag to seek. Green marks show buffered time and saved checkpoints.' : '';
  $('outcome').textContent = '';
  $('stopInfo').textContent = '';
}

// An outcome may be assigned by the observation deadline itself. Keep
// this evidence hidden during playback and tolerate older recordings.
function endingText(s) {
  if (!s) return '';
  const why = s.deadline_rule ? 'Deadline result' : s.run_on_cut ? 'Follow-up cut short' : 'Rule met';
  const rule = s.rule.replaceAll('_', ' ').replace(/([a-z])([A-Z])/g, '$1 $2');
  const lines = [why];
  if (s.rule !== M.outcome) lines.push(rule);
  if (s.met_s !== s.end_s) lines.push('Met at ' + s.met_s + ' s');
  lines.push('End ' + s.end_s + ' s', 'Limit ' + s.limit_s + ' s');
  if (s.gallery_s !== s.limit_s) lines.push('Gallery ' + s.gallery_s + ' s');
  return lines.join('\n');
}

function drawTimeline() {
  const dpr = Math.min(2, devicePixelRatio || 1), W = tl.clientWidth, H = tl.clientHeight;
  if (W <= 2 * TIMELINE_INSET || H < 25) return;
  const pixelWidth = Math.round(W * dpr), pixelHeight = Math.round(H * dpr);
  if (tl.width !== pixelWidth || tl.height !== pixelHeight) { tl.width = pixelWidth; tl.height = pixelHeight; }
  tg.setTransform(dpr, 0, 0, dpr, 0, 0); tg.clearRect(0, 0, W, H);
  const D = Math.max(M.duration, 0.01), pad = TIMELINE_INSET, span = W - 2 * pad;
  const X = t => pad + span * clamp(t / D, 0, 1), rail = H - 12;
  const clock = Math.floor(clamp(tNow, 0, M.duration)), time = String(clock);
  if (tl.getAttribute('aria-valuenow') !== time) {
    tl.setAttribute('aria-valuenow', time);
    tl.setAttribute('aria-valuetext', fmtT(clock));
  }
  // fire intensity histogram
  const bins = Math.max(10, Math.floor(span / 3));
  if (!M.hist || M.hist.length !== bins) {
    M.hist = new Float32Array(bins);
    const binAt = t => Math.min(bins - 1, Math.floor(t / D * bins));
    for (let q = 0; q < M.nShots; q++) M.hist[binAt(M.shots[q * 7])] += M.shots[q * 7 + 6];
    for (const [t] of M.pshotsRaw) M.hist[binAt(t)]++;
  }
  const hist = M.hist; let hm = 1; for (const v of hist) hm = Math.max(hm, v);
  tg.fillStyle = 'rgba(201,168,90,0.35)';
  for (let b = 0; b < bins; b++) { const h = Math.sqrt(hist[b] / hm) * (rail - 12); tg.fillRect(pad + b * span / bins, rail - h, Math.max(1, span / bins - 0.5), h); }
  tg.fillStyle = '#4d4434'; tg.fillRect(pad, rail, span, 3);
  tg.fillStyle = '#c9a85a'; tg.fillRect(pad, rail, X(tNow) - pad, 3);
  for (const m of M.tlMarks) {
    tg.fillStyle = rgb(SIDES[m.side].marker, 1, m.died ? 1 : 0.7);
    tg.fillRect(X(m.t) - 0.5, rail + (m.side ? 6 : 4), 1.5, m.died ? 5 : 3);
  }
  drawMomentMarks(tg, X, rail); // what happened (js/moments.js)
  // Choose ticks by available label width and always show the end time.
  tg.font = '10px "Courier New", monospace';
  tg.fillStyle = '#a69d86';
  const end = fmtT(M.duration), labelWidth = tg.measureText(end).width + 15;
  const minStep = D / Math.max(1, Math.floor(span / labelWidth));
  const step = TIME_STEPS.find(s => s >= minStep) ?? Math.ceil(minStep / 3600) * 3600;
  tg.textAlign = 'left';
  for (let s = 0; s < D && X(D) - X(s) >= labelWidth; s += step) {
    tg.fillText(fmtT(s), X(s), 9);
    tg.fillRect(X(s), rail - 3, 1, 3);
  }
  tg.textAlign = 'right'; tg.fillText(end, X(D), 9);
  if (M.session) {
    // The thin green rail is the buffered interval. Diamonds are resumable
    // simulation checkpoints, independent of the current display window.
    // (paler: simulated already, beyond the window shown)
    const ahead = Math.min(M.duration, M.session.buffered || 0);
    if (ahead > M.T[M.ns-1]) { tg.fillStyle = 'rgba(138,210,191,0.45)'; tg.fillRect(X(M.T[M.ns-1]), rail, X(ahead) - X(M.T[M.ns-1]), 3); }
    tg.fillStyle = '#8ad2bf';
    tg.fillRect(X(M.T[0]), rail, Math.max(2, X(M.T[M.ns-1]) - X(M.T[0])), 3);
    for (const t of M.saved) {
      const x = X(t);
      tg.beginPath(); tg.moveTo(x, rail-5); tg.lineTo(x+5, rail);
      tg.lineTo(x, rail+5); tg.lineTo(x-5, rail); tg.fill();
    }
  }
  const head = X(tNow);
  tg.fillStyle = '#ece3cc'; tg.beginPath(); tg.moveTo(head - 4, rail - 9); tg.lineTo(head + 4, rail - 9); tg.lineTo(head, rail - 3); tg.fill();
  tg.fillRect(head - 0.5, rail - 4, 1, 15);
}

function drawMinimap() {
  if (!mmBase) return;
  mg.drawImage(mmBase, 0, 0);
  const t = TER, [s0, s1, fr] = sampleAt(M, tNow), st = { ...PS }, X = x => x * mmScale, Y = y => (t.h - y) * mmScale;
  // fire of the last 3 s: faint lines from shooter to aim point
  const sh = M.shots, q0 = bsearch(sh, 7, M.nShots, tNow - 3), q1 = bsearch(sh, 7, M.nShots, tNow);
  mg.lineWidth = 1;
  for (let q = Math.max(q0, q1 - 300); q < q1; q++) { const o = q * 7, c = SIDES[M.persons[sh[o + 1]].side % SIDES.length].marker; mg.strokeStyle = rgb(c, 1, 0.35 * (1 - (tNow - sh[o]) / 3)); mg.beginPath(); mg.moveTo(X(sh[o + 2]), Y(sh[o + 3])); mg.lineTo(X(sh[o + 4]), Y(sh[o + 5])); mg.stroke(); }
  for (let i = 0; i < M.np; i++) {
    personAt(M, i, s0, s1, fr, st); const c = SIDES[M.persons[i].side % SIDES.length].marker;
    if (M.airlift?.patient === i && tNow >= M.airlift.boarded) continue;
    const x = X(st.x), y = Y(st.y);
    if (st.status >= 2) { mg.strokeStyle = 'rgba(24,20,16,.8)'; mg.beginPath(); mg.moveTo(x - 1.5, y - 1.5); mg.lineTo(x + 1.5, y + 1.5); mg.moveTo(x + 1.5, y - 1.5); mg.lineTo(x - 1.5, y + 1.5); mg.stroke(); continue; }
    mg.fillStyle = 'rgba(0,0,0,.55)'; mg.fillRect(x - 2, y - 2, 4, 4);
    mg.fillStyle = rgb(c); mg.fillRect(x - 1.5, y - 1.5, 3, 3);
  }
  drawVehiclesMinimap(mg, X, Y, tNow, mmScale);
  const aircraft = flightAt(M.airlift, tNow)?.pose;
  if (aircraft && aircraft.y >= 0 && aircraft.y <= t.h) {
    const x = X(aircraft.x), y = Y(aircraft.y);
    mg.strokeStyle = '#43270d'; mg.fillStyle = '#ffb138'; mg.lineWidth = 1.5;
    mg.beginPath(); mg.moveTo(x,y-7); mg.lineTo(x+5,y+5); mg.lineTo(x,y+3);
    mg.lineTo(x-5,y+5); mg.closePath(); mg.fill(); mg.stroke();
  }
  if (M.meta.objective && !M.grounds) { // objective: a brass diamond
    const [ox, oy] = M.meta.objective, x = X(ox), y = Y(oy);
    mg.strokeStyle = 'rgba(0,0,0,.6)'; mg.lineWidth = 3; mg.beginPath(); mg.moveTo(x, y - 5); mg.lineTo(x + 5, y); mg.lineTo(x, y + 5); mg.lineTo(x - 5, y); mg.closePath(); mg.stroke();
    mg.strokeStyle = '#d8b765'; mg.lineWidth = 1.5; mg.stroke(); mg.lineWidth = 1;
  }
  // camera footprint
  const cs = [[0, 0], [cam.W, 0], [cam.W, cam.H], [0, cam.H]].map(([x, y]) => unproject(x, y));
  mg.strokeStyle = 'rgba(236,227,204,.85)'; mg.fillStyle = 'rgba(236,227,204,.07)'; mg.lineWidth = 1; mg.beginPath();
  cs.forEach(([x, y], i) => { const px = x * mmScale, py = (t.h - y) * mmScale; i ? mg.lineTo(px, py) : mg.moveTo(px, py); }); mg.closePath(); mg.fill(); mg.stroke();
}

// The hour of day at the place (meta.sun: jd0 is UT at t = 0): the scenario's zone time when the
// replay gives its offset (meta.sun.utc_offset_h, not yet exported: rb-core `Sun` keeps no
// offset), else local mean time from the longitude (UT + lon/15 h). '' without a dated sun.
function hourOfDay(t) {
  const s = M.meta.sun; if (!s || !(s.jd0 > 0) || !Number.isFinite(s.lon)) return '';
  const zoned = Number.isFinite(s.utc_offset_h), off = zoned ? s.utc_offset_h : s.lon / 15;
  const m = Math.floor(((((s.jd0 + 0.5 + t / 86400) % 1) * 24 + off) % 24 + 24) % 24 * 60);
  const hm = `${String(Math.floor(m / 60)).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}`;
  return zoned ? `${hm} UT${off >= 0 ? '+' : '−'}${Math.abs(off)}` : `${hm} local mean`;
}
function courseTally() {
  const g = M.grounds;
  return g.lanes.map((_,i) => {
    const s = laneAt(g,i,tNow);
    const state = s.penalty ? 'Hold ' + s.penalty.toFixed(1) + ' s' : s.done ? s.work.toFixed(1) + ' kJ' : tNow >= M.duration ? 'Incomplete' : s.label;
    const score = g.paint ? s.tags.length + (s.tags.length === 1 ? ' tag' : ' tags') : s.amber + ' amber';
    return `<div class="force"><div class="side" style="color:${s.color}"><i style="background:${s.color}"></i>${s.name}</div><div class="n metrics"><b>${s.elapsed.toFixed(1)} s</b><span>${state}</span><span>${score}</span></div></div>`;
  }).join('');
}
function updateHUD() {
  $('clock').textContent = playing ? fmtT(tNow) : fmtTick(tNow);
  const tod = hourOfDay(tNow), te = $('tod'); if (te) { te.textContent = tod; te.title = tod ? 'Time of day at the place (from the replay\'s sun: longitude, date and UT)' : ''; }
  const completed = (M.airlift || M.section === 'drill' || M.section === 'other') && M.outcome === 'AttackerTookObjective';
  $('stopInfo').textContent = tNow >= M.duration ? endingText(M.stop) : '';
  $('outcome').textContent = tNow >= M.duration ? (completed ? 'Completed' : M.outcome.replace(/([a-z])([A-Z])/g, '$1 $2')) : (playing ? `▶ ${speed}×` : '❚❚ paused');
  const [s0, s1, fr] = sampleAt(M, tNow), st = { ...PS };
  const c = [[0, 0, 0, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, 0, 0]];
  for (let i = 0; i < M.np; i++) { personAt(M, i, s0, s1, fr, st); const r = c[M.persons[i].side]; r[0]++; if (st.status === 3) r[3]++; else if (st.status === 2) r[2]++; else { r[1]++; if (st.status === 1) r[4]++; if (st.nerve >= 1) r[5]++; if (st.nerve === 4) r[6]++; if (st.nerve === 3) r[7]++; } }
  const vehicles = vehicleTally(tNow);
  const service = M.airlift ? flightStatus(M.airlift, M.care, tNow).map((label,i) =>
    `<div class="force"><div class="side" style="color:var(--brass)">${i ? 'Patient' : 'Flight'}</div><div class="n"><b>${esc(label)}</b></div></div>`).join('') : '';
  const html = M.grounds ? courseTally() + service : service || c.map(([total, active, down, dead, wounded, pinned, fallingBack, routed], s) => {
    const color = rgb(SIDES[s].marker), side = esc(M.meta.sides?.[s] || SIDES[s].name);
    const [fielded, lost] = vehicles[s];
    if (!total && !fielded) return '';
    const armour = fielded ? `<div class="vehicle-count"><b>${lost}</b>/${fielded} vehicles knocked out</div>` : '';
    return `<div class="force"><div class="side" style="color:${color}"><i style="background:${color}"></i>${side}</div><div class="n">${armour}<div class="metrics"><span><b>${active}</b>/${total} in action</span><span>${wounded} wnd</span><span><b>${down}</b> down</span><span><b>${dead}</b> dead</span></div><div class="metrics"><span>${pinned} pinned+</span><span>${fallingBack} falling back</span><span>${routed} routed</span></div></div></div>`;
  }).join('');
  if (html !== tallyCache) { $('tally').innerHTML = html; tallyCache = html; }
  // ticker: last events before now
  const ticker = M.serviceTicker || M.events;
  let j = ticker.length; { let lo = 0, hi = ticker.length; while (lo < hi) { const m = (lo + hi) >> 1; if (ticker[m].t <= tNow) lo = m + 1; else hi = m; } j = lo; }
  // nerve changes to the same state are one line ("... is Pinned (+3 more pinned)"), so a volley that pins a squad does not push everything else out
  const recent = [], nerveLine = new Map(); for (let q = j - 1; q >= 0 && recent.length < 5; q--) { const e = ticker[q]; if (tNow - e.t > 40) break; if (e.kind === 'lod' || e.kind === 'nerve' && e.text.includes('Steady')) continue;
    if (e.kind === 'nerve') { const st = (/ is ([A-Za-z ]+)$/.exec(e.text) || [])[1]; if (st) { const g = nerveLine.get(st); if (g) { g.n++; continue; } const r = { ...e, n: 1, st }; nerveLine.set(st, r); recent.push(r); continue; } }
    recent.push(e); }
  for (const r of nerveLine.values()) if (r.n > 1) r.text = `${r.text} (+${r.n - 1} more ${r.st.toLowerCase()})`;
  const key = recent.map(e => e.t + e.text).join('|');
  if (key !== lastTickerKey) {
    lastTickerKey = key;
    $('ticker').innerHTML = recent.reverse().map(e => `<div class="${e.kind === 'hit' || e.kind === 'died' || e.kind === 'down' ? 'hit' : e.kind === 'report' ? 'report' : ''}"><span class="t">${fmtTick(e.t)}</span>${esc(prettyEvent(e.text))}</div>`).join('');
  }
  updateInspect(s0, s1, fr);
  renderMoments(tNow);
}
const esc = s => s.replace(/[&<>]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' }[c]));
const prettyEvent = s => prettyRunner(s).replace(/\(Voice \{ shout: (true|false) \}\)/g, (m, a) => a === 'true' ? '(shouts)' : '(says)').replace(/\(Runner\)/g, '(runner)').replace(/Person\((\d+)\)/g, (m, i) => M.persons[+i] ? M.persons[+i].name : m).replace(/Unit\((\d+)\)/g, (m, i) => M.units[+i] ? M.units[+i].name : m);

// Inspector layout: a fixed head (kicker, name, tabs) over a body that scrolls inside the panel.
// Rows are one line each (label column fixed, value ellipsised with the full text as a tooltip), so
// the panel keeps its shape as values change; sections fold (<details>), their state kept.
const SEC_OPEN = new Map(); // section id -> open (as the user left it)
const SEC_DEFAULT = { vparts: false, vhits: false };
const escA = s => esc(String(s)).replace(/"/g, '&quot;');
// row: [label, text, cls?, html?]; html (already escaped) replaces the text, the text stays the tooltip
const rowHTML = ([k, v, cls = '', html = null]) => `<div class="row"><span class="k" title="${escA(k)}">${esc(String(k))}</span><span class="v ${cls}" title="${escA(v)}">${html ?? esc(String(v))}</span></div>`;
function secHTML({ id, title, note = '', rows = [], html = '' }) {
  const open = SEC_OPEN.has(id) ? SEC_OPEN.get(id) : SEC_DEFAULT[id] ?? true;
  return `<details class="isec" data-sec="${id}"${open ? ' open' : ''}><summary><span class="st">${esc(title)}</span><span class="sn" title="${escA(note)}">${esc(note)}</span></summary>${rows.map(rowHTML).join('')}${html}</details>`;
}
// Fill the panel; keeps the body's scroll position across rebuilds.
function fillInspect(el, subj, head, body, onClose) {
  const old = el.querySelector('.ibody'), top = old && el._subj === subj ? old.scrollTop : 0; el._subj = subj;
  el.innerHTML = `<div class="ihd"><button class="x" id="ix" aria-label="Close inspector" title="Close inspector (Esc)">✕</button>${head}</div><div class="ibody">${body}</div>`;
  el.querySelector('.ibody').scrollTop = top;
  for (const d of el.querySelectorAll('details.isec')) d.addEventListener('toggle', () => SEC_OPEN.set(d.dataset.sec, d.open));
  $('ix').onclick = onClose;
  wireLinks(el);
  placeInspect(el);
}
// Fit the panel between the tally plate and the minimap (or the bar), whatever their sizes.
function placeInspect(el) {
  const ta = $('tally').getBoundingClientRect(), mmEl = $('minimap'), bar = $('bar').getBoundingClientRect();
  const lim = mmEl && mmEl.offsetParent ? mmEl.getBoundingClientRect().top : bar.top;
  const top = Math.round(ta.bottom + 8), mh = Math.max(0, Math.round(lim - 8 - top));
  if (el._top !== top || el._mh !== mh) {
    el.style.setProperty('--inspect-top', top + 'px');
    el.style.setProperty('--inspect-room', mh + 'px');
    el._top = top; el._mh = mh;
  }
}
const WCLASS = { Rifle: 'Rifle', Carbine: 'Carbine', Smg: 'Submachine gun', Lmg: 'Light machine gun', Gpmg: 'Machine gun', Pistol: 'Pistol', Grenade: 'Grenades', None: 'None' };
const spaced = s => s.replace(/([a-z])([A-Z])/g, '$1 $2');
// A unit's state as its leader reports it (replay `uform`: a body's halt, recoil, rally, square;
// a squadron's gait), in words; '' none.
const UNIT_STATE = { square_forming: 'forming square', square: 'in square', halted: 'halted', halt: 'halted', recoil: 'falling back', recoiling: 'falling back', rally: 'rallying', rallying: 'rallying', checked: 'checked', retire: 'retiring', retiring: 'retiring' };
const unitState = (u, t) => { const s = uformAt(u, t); return s ? UNIT_STATE[s] || s.replace(/_/g, ' ') : ''; };

function updateInspect(s0, s1, fr) {
  const el = $('inspect'), i = Selection.id;
  if (i < 0 && Selection.veh >= 0 && M.platforms?.[Selection.veh]) { inspectVehicle(el, Selection.veh); return; }
  if (i < 0) { el.classList.remove('open'); return; }
  const P = M.persons[i], st = personAt(M, i, s0, s1, fr, { ...PS });
  const unit = (M.units[P.unit]?.name || '') + (unitState(P.unit, tNow) ? ` · ${unitState(P.unit, tNow)}` : '');
  let leads = false;
  if (M.leaders.length) { let cur = -1; for (const l of M.leaders) { if (l.t > tNow) break; if (l.unit === P.unit) cur = l.who; } leads = cur === i; }
  const wounds = M.woundsBy[i].filter(w => w.t <= tNow);
  let fired = 0; { const ts = M.shotsBy[i]; let lo = 0, hi = ts.length; while (lo < hi) { const m = (lo + hi) >> 1; if (ts[m] <= tNow) lo = m + 1; else hi = m; } if (lo > 0) fired = M.roundsBy[i][lo - 1]; }
  // a fixed set of rows: nothing appears or goes as the battle runs
  const rows = [
    ...(M.grounds ? runnerRows(M.grounds,i,tNow) : []),
    ['Side', M.meta.sides?.[P.side] || SIDES[P.side].name], ['Unit', unit || '—'],
    ['Role', (spaced(P.billet) || '—') + (leads ? ' · leads' : ''), leads ? 'lead' : ''], ['Weapon', WCLASS[P.wclass] || P.wclass || '—'], ['Model', P.weapon || '—'],
    ['Condition', STATUS[st.status] + (st.ooa ? ' · out of action' : ''), st.status >= 2 ? 'bad' : st.status === 1 ? 'warn' : ''],
    ['Nerve', NERVE[st.nerve] || '?', st.nerve >= 3 ? 'bad' : st.nerve >= 1 ? 'warn' : ''], ['Suppression', st.sup.toFixed(2)],
    ['Posture', POSTURE[st.posture]], ['Movement', st.status >= 3 ? '—' : PACE[st.pace] + (st.speed > 0.2 ? ` (${st.speed.toFixed(1)} m/s)` : '')],
    ['Busy', BUSY[st.busy] || '—'], ['Ammo carried', M.version >= 2 ? String(st.ammo) : 'n/a'], ['Grenades', M.version >= 2 ? String(st.gren) : 'n/a'],
    ['Rounds fired', String(fired)], ['Position', M.airlift?.patient === i && tNow >= M.airlift.boarded ? flightStatus(M.airlift, M.care, tNow)[1] : `${st.x.toFixed(0)}, ${st.y.toFixed(0)} m`], ['Fidelity', st.lod ? 'element (coarse)' : 'individual'],
    ...horseRows(i, tNow), ...engPersonRows(i, tNow), ...courierRows(i, tNow), ...beliefRows(i, tNow), // his horse (js/horses.js); held in wire, engineer work (js/engineering.js)
  ];
  const hist = M.eventsBy[i].filter(e => e.kind !== 'lod' && e.t <= tNow).slice(-12);
  const trace = traceHTML(i);
  const tab = trace.html ? inspectTab : 'state';
  // A crewman: his vehicle (docs/14).
  const vk = (M.platforms || []).findIndex(v => v.crew.some(c => c[1] === i));
  const V = vk >= 0 ? vehicleInfo(vk, tNow) : null;
  const key = i + '|' + tab + '|' + (V ? V.state + V.hits : '') + '|' + (tab === 'state' ? rows.map(r => r[1]).join('|') + wounds.length + '|' + (hist.at(-1)?.t ?? '') : trace.key);
  if (key === inspectKey && el.classList.contains('open')) { placeInspect(el); return; }
  inspectKey = key;
  const tabs = trace.html ? `<div class="tabs"><span id="itS" class="${tab === 'state' ? 'on' : ''}">State</span><span id="itT" class="${tab === 'trace' ? 'on' : ''}">Order trace</span></div>` : '';
  const head = `<div class="kicker" title="${escA(`#${i} · ${unit}`)}">Inspect · #${i} · ${esc(unit)}</div><h2 title="${escA(P.name)}">${esc(P.name)}</h2>` + tabs;
  const worst = wounds.reduce((m, w) => Math.max(m, w.ais), 0);
  const body = tab === 'trace' ? `<div class="order-trace">${trace.html}</div>` :
    secHTML({ id: 'pstate', title: 'State', rows }) +
    (V ? secHTML({ id: 'pveh', title: 'Vehicle', note: V.state, rows: [['Vehicle', V.name, '', `<a class="vlink" data-v="${V.k}">${esc(V.name)}</a>`], ['Type', V.type], ['Model', V.model], ['State', V.state, V.cls], ['Hits', String(V.hits)]] }) : '') +
    secHTML({ id: 'pwounds', title: 'Wounds', note: wounds.length ? `${wounds.length}, worst AIS ${worst}` : 'none',
      rows: wounds.map(w => [fmtT(w.t), `${REGIONS[w.region] || '?'} · AIS ${w.ais}`, w.ais >= 3 ? 'bad' : 'warn']) }) +
    secHTML({ id: 'pevents', title: 'Events', note: hist.length ? `last ${hist.length}` : 'none', rows: [],
      html: `<div class="hist">${hist.map(e => { const tx = prettyEvent(e.text); return `<div class="past" title="${escA(tx)}"><span class="t">${fmtTick(e.t)}</span>${esc(tx)}</div>`; }).join('')}</div>` });
  el.classList.add('open');
  fillInspect(el, 'p' + i + tab, head, body, () => { Selection.id = -1; cam.follow = -1; });
  if (tabs) { $('itS').onclick = () => { inspectTab = 'state'; inspectKey = ''; }; $('itT').onclick = () => { inspectTab = 'trace'; inspectKey = ''; }; }
}
// Links inside the panel: a crewman's name selects him, "inspect vehicle" selects his vehicle.
function wireLinks(el) {
  for (const a of el.querySelectorAll('a.plink')) a.onclick = () => { Selection.id = +a.dataset.p; Selection.veh = -1; inspectKey = ''; };
  for (const a of el.querySelectorAll('a.vlink')) a.onclick = () => { Selection.veh = +a.dataset.v; Selection.id = -1; inspectKey = ''; };
}
// The vehicle panel (js/vehicles.js vehicleInspect): type and model, state, crew by seat, parts, ammunition, hits.
function inspectVehicle(el, k) {
  const V = vehicleInspect(k, tNow), key = 'v' + V.key;
  if (key === inspectKey && el.classList.contains('open')) { placeInspect(el); return; }
  inspectKey = key;
  el.classList.add('open');
  fillInspect(el, 'v' + k, `<div class="kicker">${esc(V.kicker)}</div><h2 title="${escA(V.title)}">${esc(V.title)}</h2>`,
    secHTML({ id: 'vstate', title: 'State', rows: V.rows }) + V.sections.map(secHTML).join(''),
    () => { Selection.veh = -1; cam.followVeh = -1; });
}

// The order trace of person i up to now (v3 replays): active order and the rest held; timestamped rows (orders
// sent and to whom, messages received and how understood, adoptions, reason changes,
// refusals); and for his own orders what HE knows (acknowledgements heard) kept apart from
// what the observer knows (receipt and adoption by the addressee).
const QUAL = ['clear', 'partial', 'garbled'];
const HEARD = { ack: 'acknowledged', unable: 'reported unable', sayagain: 'asked to repeat' };
function whoName(k) { const P = M.persons[k]; return P ? `${P.name}` : `#${k}`; }
function toName(to) { const m = /^([PU])(\d+)$/.exec(to || ''); if (!m) return to || '?'; return m[1] === 'P' ? whoName(+m[2]) : (M.units[+m[2]]?.name || to); }
function msgWhat(m) { return m ? m.text.replace(/^.*?: /, '') : '?'; }
function traceHTML(i) {
  if (!M.traceBy) return { key: '', html: '' };
  const rows = M.traceBy[i]; let n = 0; while (n < rows.length && rows[n].t <= tNow) n++;
  const key = n + '';
  const past = rows.slice(0, n);
  // active order: the controller's pick ('active' rows); the other orders held are the rest of his briefing
  const held = new Map(); let act = null, order = null;
  for (const r of past) { if (r.kind === 'adopt') { held.set(r.x, r); order = r; } else if (r.kind === 'active') act = r; }
  if (M.hasActive) order = act && act.x >= 0 ? (held.get(act.x) || { text: `order ${act.x}`, msg: 0, t: act.t }) : null;
  const orderSince = order && act && M.hasActive ? act.t : order?.t;
  const rest = [...held.values()].filter(r => r !== order);
  const line = r => {
    const m = M.msgs.get(r.msg);
    switch (r.kind) {
      case 'send': return `▸ ${m.ch} → ${toName(m.to)}: ${msgWhat(m)} [${m.id}]`;
      case 'recv': return `◂ ${m ? whoName(m.from) + (r.x === 0 ? ': ' : ' sent: ') + msgWhat(m) : 'msg ' + r.msg} — ${QUAL[r.x] || '?'}${r.heard && m && r.heard !== replyKindSent(m.text) ? `, heard as ${HEARD[r.heard] || r.heard}` : ''}${r.text === 'o' ? ', overheard' : ''} [${r.msg}]`;
      case 'adopt': return r.msg < 0 ? `✓ order held from the start: ${r.text}` : `✓ adopted order: ${r.text} [${r.msg}]`;
      case 'reason': return `· ${M.reasons[r.x] ?? r.text}`;
      case 'active': return r.x < 0 ? '► no order in force' : `► acting on: ${held.get(r.x)?.text ?? 'order ' + r.x}`;
      case 'refused': return `✕ refused ${r.text}`;
      case 'lost': return `✕ missed [${r.msg}]: ${r.text}`;
      case 'interrupt': return `✕ broke off [${r.msg}] after ${Math.round(r.x * 100)}%`;
      default: return r.kind;
    }
  };
  // his orders: sender's knowledge vs observer's truth
  const mine = past.filter(r => r.kind === 'send' && M.msgs.get(r.msg)?.order !== null).slice(-4);
  const ords = mine.map(r => {
    const m = M.msgs.get(r.msg), acks = (M.acksOf.get(m.id) || []).filter(a => a.t <= tNow);
    const know = acks.length ? acks.map(a => `${HEARD[a.kind]} by ${whoName(a.from)} ${fmtTick(a.t)}`).join('; ') : (tNow < m.t + m.dur ? 'still speaking' : 'no acknowledgement heard');
    const tgt = /^P(\d+)$/.exec(m.to); const addr = tgt ? +tgt[1] : -1;
    const truth = [];
    if (M.traceBy) for (const k of (addr >= 0 ? [addr] : M.persons.map((_, q) => q))) for (const x of M.traceBy[k]) {
      if (x.t > tNow || x.msg !== m.id) continue;
      if (x.kind === 'recv' && x.text === 'a') truth.push(`${whoName(k)} got it ${QUAL[x.x]} ${fmtTick(x.t)}`);
      if (x.kind === 'adopt') truth.push(`${whoName(k)} adopted it ${fmtTick(x.t)}`);
      if (x.kind === 'lost') truth.push(`lost: ${x.text}`);
    }
    const l1 = `[${m.id}] ${msgWhat(m)} → ${toName(m.to)} at ${fmtTick(m.t)}`, l3 = truth.length ? truth.slice(0, 3).join('; ') : (tNow < m.t + m.dur ? 'in transmission' : 'not received');
    return `<div class="ord"><div title="${escA(l1)}">${esc(l1)}</div><div class="know" title="${escA(know)}">SENDER: ${esc(know)}</div><div class="truth" title="${escA(l3)}">OBSERVER: ${esc(l3)}</div></div>`;
  }).join('');
  const when = order ? (M.hasActive ? 'since ' + fmtTick(orderSince) : order.msg < 0 ? 'from start' : fmtTick(order.t)) : '';
  const html = rowHTML([M.hasActive ? 'Active order' : 'Last adopted', order ? `${order.text} (${when})` : '—', '', order ? `${esc(order.text)} <i>${when}</i>` : '—']) +
    (rest.length ? `<div class="sec">Also holds</div>${rest.map(r => rowHTML([r.msg < 0 ? 'from start' : fmtTick(r.t), r.text])).join('')}` : '') +
    (ords ? `<div class="sec">Orders sent · sender and observer</div>${ords}` : '') +
    `<div class="tr">${past.slice(-14).map(r => `<div class="k-${r.kind}" title="${escA(line(r))}"><span class="t">${fmtTick(r.t)}</span>${esc(line(r))}</div>`).join('')}</div>`;
  return { key: key + '|' + (mine.length ? Math.floor(tNow * 2) : ''), html };
}

function drawOverlay() {
  const dpr = Math.min(2, devicePixelRatio || 1), W = ov.clientWidth, H = ov.clientHeight;
  if (ov.width !== Math.round(W * dpr) || ov.height !== Math.round(H * dpr)) { ov.width = Math.round(W * dpr); ov.height = Math.round(H * dpr); }
  og.setTransform(dpr, 0, 0, dpr, 0, 0); og.clearRect(0, 0, W, H);
  if (M.grounds && !beliefView()) {
    drawCourse(og,M,tNow,(x,y) => project(x,y,groundZ(x,y)),cam.zoom,1.8*Math.cos(TUNE.pitch)*cam.zoom*figureScale());
  }
  // labels for selected / hovered
  for (const i of [Selection.id, Selection.hover]) {
    if (i < 0 || !M.screen) continue;
    const x = M.screen[i * 3], y = M.screen[i * 3 + 1] - 1.9 * Math.cos(TUNE.pitch) * cam.zoom * figureScale() - 8;
    const P = M.persons[i], us = unitState(P.unit, tNow), txt = `${P.name} · ${M.units[P.unit]?.name || ''}${us ? ` (${us})` : ''}`;
    og.font = '11px "Courier New", monospace'; const w = og.measureText(txt).width + 10;
    og.fillStyle = 'rgba(24,22,17,.82)'; og.fillRect(x - w / 2, y - 14, w, 16);
    og.strokeStyle = rgb(SIDES[P.side].marker, 1, 0.8); og.strokeRect(x - w / 2 + 0.5, y - 13.5, w - 1, 15);
    og.fillStyle = '#ece3cc'; og.textAlign = 'center'; og.fillText(txt, x, y - 3); og.textAlign = 'left';
  }
  // objective: a brass diamond on a short staff where the scenario puts it
  if (M.meta.objective && !M.airlift && !M.grounds) {
    const [ox, oy] = M.meta.objective, [x, y0] = project(ox, oy, groundZ(ox, oy)), y = y0 - 18;
    if (x > -20 && x < W + 20 && y0 > -20 && y0 < H + 20) {
      og.strokeStyle = 'rgba(20,16,10,.7)'; og.lineWidth = 3; og.beginPath(); og.moveTo(x, y0); og.lineTo(x, y + 6); og.stroke();
      og.strokeStyle = '#d8b765'; og.lineWidth = 1; og.stroke();
      og.beginPath(); og.moveTo(x, y - 6); og.lineTo(x + 6, y); og.lineTo(x, y + 6); og.lineTo(x - 6, y); og.closePath();
      og.fillStyle = 'rgba(216,183,101,.85)'; og.strokeStyle = 'rgba(20,16,10,.8)'; og.lineWidth = 1.5; og.fill(); og.stroke();
      og.font = '10px "Courier New", monospace'; og.fillStyle = 'rgba(236,227,204,.9)'; og.textAlign = 'center'; og.fillText('OBJ', x, y - 10); og.textAlign = 'left';
    }
  }
  drawRiderGlyphs(og, showMarkers); drawCouriers(og, showMarkers); // riders at overview zoom; carried messages (js/messages.js)
  drawVehicleOverlay(og);
  drawBeliefOverlay(og); // "as he believes" (B; js/beliefs.js)
  // scale bar (a round length 50-150 px long when zoomed out)
  const m = cam.zoom >= 8 ? 10 : cam.zoom >= 2 ? 50 : cam.zoom >= 0.5 ? 100 : [200, 500, 1000, 2000, 5000, 10000].find(v => v * cam.zoom >= 50) || 10000, px = m * cam.zoom;
  og.shadowColor = 'rgba(0,0,0,.8)'; og.shadowBlur = 3; // readable over snow and smoke
  og.fillStyle = 'rgba(236,227,204,.9)'; og.fillRect(W - 250 - px, H - 106, px, 2); og.fillRect(W - 250 - px, H - 110, 1, 6); og.fillRect(W - 250, H - 110, 1, 6);
  og.font = '10px "Courier New", monospace'; og.fillText(m >= 1000 ? `${m / 1000} km` : `${m} m`, W - 250 - px, H - 113);
  // compass: north arrow (true north: the map's +y is turned from it by the sun's azimuth less its map bearing, when the replay has a sun)
  const sun = M.meta?.sun, g = sun && Number.isFinite(sun.az_deg) && Number.isFinite(sun.bearing_deg) ? (sun.az_deg - sun.bearing_deg) * Math.PI / 180 : 0;
  const dxN = -Math.sin(g), dyN = Math.cos(g);
  const nx = dxN * Math.cos(cam.yaw) + dyN * Math.sin(cam.yaw), ny = (-dxN * Math.sin(cam.yaw) + dyN * Math.cos(cam.yaw)) * Math.sin(TUNE.pitch);
  const cx = W - 254 - px - 30, cy = H - 108, L = 12, nl = Math.hypot(nx, ny);
  og.strokeStyle = 'rgba(236,227,204,.85)'; og.beginPath(); og.moveTo(cx - nx / nl * L, cy + ny / nl * L); og.lineTo(cx + nx / nl * L, cy - ny / nl * L); og.stroke();
  og.fillText('N', cx + nx / nl * (L + 6) - 3, cy - ny / nl * (L + 6) + 3);
  og.shadowBlur = 0; og.shadowColor = 'rgba(0,0,0,0)';
}

function pick(px, py) { // nearest figure to a screen point → person index or -1
  if (!M?.screen) return -1;
  const k = figureScale(), hgt = 1.6 * Math.cos(TUNE.pitch) * cam.zoom * k; let best = -1, bd = 1e9;
  for (let i = 0; i < M.np; i++) {
    const x = M.screen[i * 3], y = M.screen[i * 3 + 1], down = M.screen[i * 3 + 2];
    const cy = down ? y : y - hgt * 0.5, rx = Math.max(7, hgt * (down ? 0.6 : 0.35)), ry = Math.max(9, down ? hgt * 0.4 : hgt * 0.6);
    const d = Math.hypot((px - x) / rx, (py - cy) / ry);
    if (d < 1 && d < bd + (down ? 0.3 : 0)) { bd = d; best = i; }
  }
  return best;
}

export { $, TIMELINE_INSET, drawMinimap, drawOverlay, drawTimeline, esc, mm, pick, resetHUD, setInspectTab, setKicker, setupUI, tl, updateHUD };
