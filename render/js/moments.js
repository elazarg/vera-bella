// What happened (render/SCHEMA.md "moments"): marks on the timeline and a list beside it that jumps
// to the moment and the place. Built from kinds only, never from a scenario's name:
//   - the run's record (the replay's `moments`, from rb-sim stats::record, docs/38 §13.1): per side
//     the first sight of an enemy, first shot, first hit, first man down; per unit the first man
//     routed and the first prisoner; every vehicle knocked out;
//   - the units' states (`uform`, rb-core Controller::formation_state): a formed body halting to
//     fire, recoiling, rallying, retiring; a section checked; a square formed (a squadron's gaits
//     walk, trot, canter and gallop are left out: pace, not a state);
//   - reports handed over (js/messages.js, the feed's `report` lines).
// Replays without `moments` get the firsts from their event log (events2: hits, men down,
// surrenders, vehicles knocked out).
import { phaseNames } from './airlift.js';
import { M, Selection, set, tNow } from './state.js';
import { PS, personAt, sampleAt } from './query.js';
import { cam } from './camera.js';
import { vehiclePos } from './vehicles.js';
import { fmtTick } from './math.js';

const PACE = new Set(['walk', 'trot', 'canter', 'gallop', '']);
const STATE_TEXT = { halted: 'halts', recoil: 'recoils', recoiling: 'falls back', rally: 'rallies', retire: 'retires', retiring: 'retires', checked: 'is checked', square: 'is in square', square_forming: 'forms square', charge: 'charges' };
const FIRST = { sight: 'first sight of the enemy', shot: 'first shot', hit: 'first hit on the enemy', casualty: 'first man down', rout: 'first man routed', surrender: 'first prisoner', knocked_out: 'vehicle knocked out' };
// colour of a kind's mark (sRGB)
const COL = { course: [255, 144, 117], sight: [214, 214, 200], shot: [226, 196, 120], hit: [232, 150, 96], casualty: [214, 90, 72], rout: [190, 120, 220], surrender: [130, 170, 220], knocked_out: [240, 70, 50], unit: [236, 200, 90], report: [239, 230, 207], care: [123, 205, 169] };
const LEGEND = { course: 'course', sight: 'first sight', shot: 'first shot', hit: 'first hit', casualty: 'first down', rout: 'routed', surrender: 'prisoner', knocked_out: 'knock-out', unit: 'unit state', report: 'report', care: 'patient transfer' };

function decodeMoments(model, d) {
  const sideName = s => (model.sideNames || model.meta.sides)?.[s] || `Side ${s + 1}`;
  const unitName = u => model.units?.[u]?.name || `unit ${u}`;
  const personName = i => { const p = model.persons[i]; return p ? `${unitName(p.unit)} ${p.name}` : ''; };
  const prisoner = who => model.prisoners?.get(who)?.text || personName(who)+' becomes a prisoner';
  const L = [];
  if (Array.isArray(d.moments)) {
    for (const [t, kind, side, who, other, x, y, n] of d.moments) {
      const many = n > 1 ? ` (first of ${n})` : '';
      let text;
      if (kind === 'knocked_out') text = `${model.platforms?.[who]?.name || 'vehicle'} knocked out${other >= 0 ? ` by ${personName(other)}` : ''}`;
      else if (kind === 'rout') text = `${personName(who)} routs${many}`;
      else if (kind === 'surrender') text = prisoner(who) + many;
      else if (side < 0 && who < 0) text = kind;
      else text = `${sideName(side)}: ${FIRST[kind] || kind}${who >= 0 && kind !== 'casualty' ? ` (${personName(who)})` : ''}${kind === 'casualty' && who >= 0 ? `: ${personName(who)}` : ''}`;
      L.push({ t, kind, side, who: kind === 'knocked_out' ? -1 : who, veh: kind === 'knocked_out' ? who : -1, x, y, text });
    }
  } else { // older replays: the firsts from the event log
    const seen = new Set(), first = (k, e, text, who, extra = {}) => { if (seen.has(k)) return; seen.add(k); L.push({ t: e.t, who, veh: -1, x: null, y: null, text, ...extra }); };
    for (const e of model.events) {
      const pa = model.persons[e.a], pb = model.persons[e.b];
      if (e.kind === 'hit' && pa && pb && pa.side !== pb.side) first(`hit${pa.side}`, e, `${sideName(pa.side)}: first hit on the enemy (${personName(e.a)})`, e.a, { kind: 'hit', side: pa.side });
      else if ((e.kind === 'down' || e.kind === 'died') && pa) first(`cas${pa.side}`, e, `${sideName(pa.side)}: first man down: ${personName(e.a)}`, e.a, { kind: 'casualty', side: pa.side });
      else if (e.kind === 'surrender' && pa) first(`sur${pa.unit}`, e, prisoner(e.a), e.a, { kind: 'surrender', side: pa.side });
      else if (e.kind === 'vehicle' && /knocked out/i.test(e.text)) L.push({ t: e.t, kind: 'knocked_out', who: -1, veh: model.platforms.findIndex(v => e.text.startsWith(v.name + ':')), x: null, y: null, text: e.text });
    }
  }
  for (const [unit, list] of model.uform || []) for (const r of list) {
    if (PACE.has(r.state)) continue;
    L.push({ t: r.t, kind: 'unit', unit, side: model.units?.[unit]?.side ?? 0, who: -1, veh: -1, x: null, y: null, text: `${unitName(unit)} ${STATE_TEXT[r.state] || r.state}` });
  }
  for (const e of model.events) if (e.kind === 'report') L.push({ t: e.t, kind: 'report', who: e.a, veh: -1, x: null, y: null, text: e.text });
  if (model.grounds) L.push(...model.serviceTicker.filter(e => e.kind === 'course'));
  if (model.airlift) {
    const [x,y] = model.airlift.pad;
    for (const [t,phase] of model.airlift.events) {
      if (phase !== 'Requested') L.push({ t, x, y, who: -1, veh: -1, kind: 'care', text: phaseNames.get(phase) });
    }
  }
  // Each bearer has a track, but a shared lift or set-down is one event.
  const transfers = new Set();
  for (const { patient, carrier, pickup_s, release_s } of model.care || []) {
    for (const [t, text] of [[pickup_s, 'Patient lifted'], [release_s, 'Patient set down']]) {
      const key = `${patient}|${t}|${text}`;
      if (t === null || transfers.has(key)) continue;
      transfers.add(key);
      L.push({ t, who: carrier, veh: -1, kind: 'care', text });
    }
  }
  L.sort((a, b) => a.t - b.t);
  model.moments = L;
}

// Where a moment happened: its own place, else the man's at its time, else the middle of the
// unit's men still on their feet, else the vehicle's.
function placeOf(m) {
  if (Number.isFinite(m.x) && Number.isFinite(m.y)) return [m.x, m.y];
  const [s0, s1, fr] = sampleAt(M, m.t), st = { ...PS };
  if (m.who >= 0) { personAt(M, m.who, s0, s1, fr, st); return [st.x, st.y]; }
  if (m.unit !== undefined) {
    let sx = 0, sy = 0, n = 0;
    for (const i of M.units[m.unit]?.members || []) { personAt(M, i, s0, s1, fr, st); if (st.status >= 2 || !Number.isFinite(st.x) || !Number.isFinite(st.y)) continue; sx += st.x; sy += st.y; n++; }
    if (n) return [sx / n, sy / n];
  }
  if (m.veh >= 0) return vehiclePos(m.veh, m.t);
  return null;
}

// Go to a moment: the clock a few seconds before it (paused), the view on its place, the man selected.
function jumpTo(m) {
  M.watch?.setAction(false);
  set({ tNow: Math.max(0, m.t - 3), playing: false });
  const target = tNow;
  const center = () => {
    if (target !== tNow) return;
    const p = placeOf(m); if (p && Number.isFinite(p[0]) && Number.isFinite(p[1])) { cam.follow = -1; cam.followVeh = -1; cam.tx = p[0]; cam.ty = p[1]; }
  };
  const page = M.pages?.chunks[M.pages.index];
  if (page && (target < page.from || target > page.to)) M.pages.arrived = center;
  else center();
  if (m.who >= 0) { Selection.id = m.who; Selection.veh = -1; } else if (m.veh >= 0) { Selection.veh = m.veh; Selection.id = -1; }
  const b = document.getElementById('play'); if (b) b.textContent = '▶ Play';
}

// Timeline marks (ui.js drawTimeline): a short tick above the rail in the kind's colour.
function drawMomentMarks(g, X, rail) {
  for (const m of M.moments || []) {
    const c = COL[m.kind] || COL.unit, x = X(m.t);
    g.fillStyle = `rgb(${c[0]},${c[1]},${c[2]})`;
    g.fillRect(x - 0.75, rail - 8, 1.5, 5);
  }
}

// The list beside the timeline: every moment, the one at or before now marked.
const UI = { open: false, list: null, current: -1 };
function renderMoments(tNow) {
  const el = document.getElementById('moments'); if (!el || !UI.open || !M) return;
  const L = M.moments || [];
  let cur = -1; for (let k = 0; k < L.length && L[k].t <= tNow + 0.05; k++) cur = k;
  if (L === UI.list && cur === UI.current) return;
  UI.list = L; UI.current = cur;
  const legend = Object.entries(LEGEND).filter(([k]) => L.some(m => m.kind === k)).map(([k, l]) => `<span><i style="background:rgb(${COL[k].join(',')})"></i>${l}</span>`).join('');
  el.querySelector('.leg').innerHTML = legend;
  el.querySelector('.list').innerHTML = L.length ? L.map((m, k) => `<div class="mo${k === cur ? ' cur' : ''}${m.t > tNow ? ' later' : ''}" data-k="${k}"><i style="background:rgb(${(COL[m.kind] || COL.unit).join(',')})"></i><span class="t">${fmtTick(m.t)}</span>${esc(m.text)}</div>`).join('')
    : '<div class="empty">No moments in this replay.</div>';
  el.querySelector('.mo.cur')?.scrollIntoView({ block: 'nearest' });
}
const esc = s => String(s).replace(/[&<>]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' }[c]));
function toggleMoments(on = !UI.open) {
  UI.open = on; UI.list = null;
  document.getElementById('moments')?.classList.toggle('open', on);
  document.getElementById('momBtn')?.classList.toggle('on', on);
  document.getElementById('momBtn')?.setAttribute('aria-pressed', String(on));
}
{
  const el = document.getElementById('moments');
  if (el) el.querySelector('.list').onclick = e => { const r = e.target.closest('.mo'); if (r && M?.moments) jumpTo(M.moments[+r.dataset.k]); };
  const b = document.getElementById('momBtn'); if (b) b.onclick = () => toggleMoments();
  const x = document.getElementById('momClose'); if (x) x.onclick = () => toggleMoments(false);
}

export { decodeMoments, drawMomentMarks, jumpTo, renderMoments, toggleMoments };
