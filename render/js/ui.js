// UI: HUD, timeline, minimap, inspect panel, overlay labels, picking.
import { alternatePath, currentPath, pathPanel, resetComparison, seekSelection, setPathSeconds, updatePath, wirePath } from './path-panel.js';
import { experimentControls, compareExperiment } from './browser.js';
import { hasHabituation, hasSharedAttention } from './simulation.js';
import { hourOfDay } from './sun.js';
import { drawTrail } from './trail.js';
import { drawCourse, laneAt, runnerRows } from './grounds.js';
import { flightAt, flightStatus } from './airlift.js';
import { updateDuty, markDuty } from './command-post.js';
import { BIO, LOOK, M, SCENE, Selection, TER, playing, showMarkers, speed, tNow } from './state.js';
import { vehicleState, drawVehicleOverlay, drawVehiclesMinimap, vehicleInfo, vehicleInspect, vehicleTally } from './vehicles.js';
import { SIDES, TUNE } from './config.js';
import { bsearch, clamp, fmtT, fmtTick, rgb } from './math.js';
import { BUSY, NERVE, PACE, POSTURE, REGIONS, STATUS, replyKindSent } from './decode.js';
import { PS, personAt, sampleAt, forceTally } from './query.js';
import { cam, depth, project, unproject } from './camera.js';
import { groundH, groundZ } from './scene.js';
import { behindPanel, drawMarks, people as fieldPeople, pickMark } from './field-markers.js';
import { drawMist } from './atmosphere.js';
import { figureScale } from './frame.js';
import { latestHorseContacts } from './recording.js';
import { spaced, unitReportAt } from './roster.js';
import { horseRows } from './horses.js';
import { engPersonRows } from './engineering.js';
import { courierRows, drawCouriers, drawRiderGlyphs, prettyRunner, reportText } from './messages.js';
import { BV, beliefView, beliefRows, drawBeliefMinimap, drawBeliefOverlay, fitPicture, markText } from './beliefs.js';
import { drawMomentMarks, renderMoments } from './moments.js';

const $ = id => document.getElementById(id);
const ov = $('ov'), og = ov.getContext('2d');
const mm = $('mm'), mg = mm.getContext('2d'); let mmBase = null, mmScale = 1;
const tl = $('tl'), tg = tl.getContext('2d');
import { inset, scaleFor } from './timeline.js';
const TIME_STEPS = [.1, .2, .5, 1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600];
let tallyCache = '', lastTickerKey = '', inspectKey = '', inspectTab = 'state';
// Forget the HUD caches and the minimap base (a new replay is loading).
function resetHUD() { tallyCache = ''; lastTickerKey = ''; inspectKey = ''; inspectTab = 'state'; setPathSeconds(300); mmBase = null; }
function setInspectTab(tab) { inspectTab = tab; inspectKey = ''; }

// A historical site's campaign takes precedence over the equipment pack,
// which can be years away from the action. Unlocated exercises still use
// the pack and the season from the text or ground palette.
const MONTH_SEASON = { january: 'winter', february: 'winter', march: 'early spring', april: 'spring', may: 'late spring', june: 'early summer', july: 'summer', august: 'late summer', september: 'early autumn', october: 'autumn', november: 'late autumn', december: 'winter' };
function setKicker(status = M?.meta.status, firstPass = false, campaign = '') {
  if (!LOOK.E) return;
  const txt = `${$('place')?.textContent || ''} ${$('sub')?.textContent || ''} ${M?.summary || ''}`.toLowerCase();
  const m = txt.match(/\b(january|february|march|april|may|june|july|august|september|october|november|december)\b(?=[^.]*\b1[5-9]\d\d\b)/);
  const season = m ? MONTH_SEASON[m[1]] : BIO.season;
  const era = M.airlift ? 'Rescue exercise' : campaign || [LOOK.E.label, season].filter(Boolean).join(' · ');
  const experiments = (hasHabituation(M.meta.options) ? 'Adaptive hearing · ' : '')+
    (hasSharedAttention(M.meta.options) ? 'Shared attention · ' : '');
  if (M.grounds) {
    const g = M.grounds, briefing = g.lanes[0].stations[0].briefing;
    $('kick').textContent = experiments + 'Field day · ' + briefing + (g.paint ? ' · Paint' : ' · Timed') + (M.session ? ' · Live · Seed '+M.meta.seed : ' · Exercise replay');
    return;
  }
  $('kick').innerHTML = `${experiments}${M?.session ? 'Live · Seed '+esc(String(M.meta.seed))+' · ' : '<span class="replay-kicker">After-action replay · </span>'}${esc(era)}${status === 'wip' ? ' · <b class="wip">'+(firstPass ? 'First pass' : 'Work in progress')+'</b>' : ''}`;
}
function setupUI() {
  $('title').textContent = M.scenario.charAt(0).toUpperCase() + M.scenario.slice(1); // browser.js describeCurrent names it properly
  $('sub').textContent = M.summary + (M.version < 2 ? ' (schema v1 replay: reduced detail)' : ''); $('sub').title = M.summary;
  setKicker();
  // minimap base: albedo with hill shading, fitted into ~220 px
  const t = TER, maxS = 220; mmScale = Math.min(maxS / t.w, maxS / t.h);
  mm.width = Math.round(t.w * mmScale); mm.height = Math.round(t.h * mmScale);
  mmBase = document.createElement('canvas'); mmBase.width = mm.width; mmBase.height = mm.height;
  const g = mmBase.getContext('2d', {willReadFrequently:true}); g.drawImage(SCENE.albedoCv, 0, 0, mm.width, mm.height);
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
  tl.title = 'Drag to seek · Wheel or pinch to zoom · Shift-drag or use the lower strip to pan · 0 resets';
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
  if (!M || W <= 2 * inset || H < 25) return;
  const pixelWidth = Math.round(W * dpr), pixelHeight = Math.round(H * dpr);
  if (tl.width !== pixelWidth || tl.height !== pixelHeight) { tl.width = pixelWidth; tl.height = pixelHeight; }
  tg.setTransform(dpr, 0, 0, dpr, 0, 0); tg.clearRect(0, 0, W, H);
  const scale = scaleFor(M);
  scale.track(tNow,playing);
  const {duration, width, left} = scale, end = scale.at(1);
  const span = W - 2*inset, rail = H - 19;
  const X = t => inset + span*scale.fraction(t);
  const fullX = t => inset + span*clamp(t/duration,0,1);
  const clock = clamp(tNow,0,duration);
  const time = String(Math.round(clock*10)/10);
  if (tl.getAttribute('aria-valuenow') !== time) {
    tl.setAttribute('aria-valuenow', time);
    tl.setAttribute('aria-valuetext', fmtTick(clock));
  }
  if (tl.maxTime !== duration) {
    tl.maxTime = duration;
    tl.setAttribute('aria-valuemax',String(duration));
  }
  $('timeIn').disabled = width <= 2;
  $('timeOut').disabled = $('timeFit').disabled = width >= duration;
  const label = width >= duration ? 'Full' : (duration/width).toFixed(width > duration/10 ? 1 : 0)+'×';
  if ($('timeFit').textContent !== label) $('timeFit').textContent = label;

  // Clip rather than clamping marks. Otherwise all the events outside the
  // visible interval pile up at its two ends.
  tg.save(); tg.beginPath(); tg.rect(inset,0,span,H-10); tg.clip();
  if (!BV.on) {
    if (M.watch?.action) {
      tg.fillStyle = '#ead09525';
      for (const s of M.watch.spans) tg.fillRect(X(s.start), 0, X(s.end)-X(s.start), rail);
    }
    const bins = Math.max(10, Math.floor(span / 3));
    if (!M.hist || M.hist.length !== bins || M.histLeft !== left || M.histWidth !== width) {
      M.hist = new Float32Array(bins);
      M.histLeft = left; M.histWidth = width;
      const add = (t,n) => {
        if (t>=left && t<=end) M.hist[Math.min(bins-1, Math.floor((t-left)/width*bins))] += n;
      };
      for (const block of M.past?.windows || []) {
        if (block.to < left || block.from > end) continue;
        const data = block.rows;
        for (let i=0; i<data.length; i+=3) add(data[i],Math.abs(data[i+2]));
      }
      const lo = bsearch(M.shots,7,M.nShots,left-.0001), hi = bsearch(M.shots,7,M.nShots,end);
      for (let q=lo; q<hi; q++) add(M.shots[q*7],M.shots[q*7+6]);
      for (const [t] of M.pshotsRaw) add(t,1);
    }
    const hist = M.hist; let hm = 1; for (const v of hist) hm = Math.max(hm,v);
    tg.fillStyle = '#d9b26599';
    for (let b=0; b<bins; b++) {
      const h = Math.sqrt(hist[b]/hm)*(rail-11);
      tg.fillRect(inset+b*span/bins, rail-h, Math.max(1,span/bins-.5),h);
    }
  }
  tg.fillStyle = '#655e4b'; tg.fillRect(inset,rail,span,3);
  tg.fillStyle = '#e1bb6e'; tg.fillRect(inset,rail,Math.max(0,X(clock)-inset),3);
  if (!BV.on) for (const m of M.tlMarks) {
    if (m.t < left || m.t > end) continue;
    tg.fillStyle = rgb(SIDES[m.side].marker,1,m.died ? 1 : .7);
    tg.fillRect(X(m.t)-.5,rail+4+(m.side ? 2 : 0),1.5,m.died ? 4 : 2);
  }
  if (!BV.on) drawMomentMarks(tg,X,rail);
  if (M.session) {
    const hi = M.T[M.ns-1], ahead = Math.min(duration,M.session.buffered || 0);
    if (ahead > hi) { tg.fillStyle = '#8ad2bf73'; tg.fillRect(X(hi),rail,X(ahead)-X(hi),3); }
    tg.fillStyle = '#8ad2bf';
    tg.fillRect(X(M.T[0]),rail,X(hi)-X(M.T[0]),3);
    for (const t of M.saved) {
      const x = X(t);
      tg.beginPath(); tg.moveTo(x,rail-4); tg.lineTo(x+4,rail);
      tg.lineTo(x,rail+4); tg.lineTo(x-4,rail); tg.fill();
    }
  }
  tg.restore();
  tg.font = '11px "Courier New", monospace';
  tg.fillStyle = '#efe4c9';
  const labelWidth = Math.max(tg.measureText(fmtTick(left)).width,tg.measureText(fmtTick(end)).width)+18;
  const minStep = width / Math.max(1, Math.floor(span / labelWidth));
  const step = TIME_STEPS.find(s=>s>=minStep) ?? Math.ceil(minStep/3600)*3600;
  tg.textAlign = 'left'; tg.fillText(fmtTick(left),inset,10);
  tg.textAlign = 'right'; tg.fillText(fmtTick(end),W-inset,10);
  tg.textAlign = 'center';
  for (let k=Math.ceil(left/step); k*step<end; k++) {
    const x = X(k*step);
    tg.fillRect(x,rail-3,1,3);
    if (x-inset > labelWidth*1.35 && W-inset-x > labelWidth*1.35) tg.fillText(fmtTick(k*step),x,10);
  }
  if (clock >= left && clock <= end) {
    const head = X(clock);
    tg.fillStyle = '#fffbdf'; tg.beginPath(); tg.moveTo(head-4,rail-9); tg.lineTo(head+4,rail-9); tg.lineTo(head,rail-3); tg.fill();
    tg.fillRect(head-.8,rail-5,1.6,14);
  }
  // Overview stays in full-run coordinates, even when the cursor is offscreen.
  tg.fillStyle = '#564f41'; tg.fillRect(inset,H-7,span,6);
  tg.fillStyle = width < duration ? '#d0b16d' : '#908465';
  tg.fillRect(fullX(left),H-7, Math.max(2,fullX(end)-fullX(left)),6);
  tg.fillStyle = '#fff8df'; tg.fillRect(fullX(clock)-1,H-9,2,9);
}

function drawMinimap() {
  if (!mmBase) return;
  mg.drawImage(mmBase, 0, 0);
  const t = TER, [s0, s1, fr] = sampleAt(M, tNow), st = { ...PS }, X = x => x * mmScale, Y = y => (t.h - y) * mmScale;
  const view = beliefView();
  if (view) drawBeliefMinimap(mg,view,X,Y);
  else {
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
    if (inspectTab === 'path') {
      const map = (x,y) => [X(x), Y(y)];
      drawTrail(mg, alternatePath(), map, true, true);
      drawTrail(mg, currentPath(), map, true);
    }
  }
  // camera footprint
  if (cam.field && cam.distance<120) {
    const [x,y]=cam.eye, fov=Math.atan(cam.W/(2*cam.focal)), a=cam.yaw+Math.PI/2;
    const extent=clamp(cam.distance*2*mmScale,27,78);
    mg.beginPath(); mg.moveTo(X(x),Y(y));
    mg.arc(X(x),Y(y),extent,-a-fov,-a+fov); mg.closePath();
    mg.fillStyle='#fffae044'; mg.fill();
    mg.strokeStyle='#fffced'; mg.lineWidth=1.35; mg.stroke();
    mg.beginPath(); mg.arc(X(x),Y(y),3.5,0,Math.PI*2); mg.fillStyle='#fff9db'; mg.fill();
    mg.strokeStyle='#15201d'; mg.stroke();
    return;
  }
  const cs = [[0, 0], [cam.W, 0], [cam.W, cam.H], [0, cam.H]].map(([x, y]) => unproject(x, y));
  mg.strokeStyle = 'rgba(236,227,204,.85)'; mg.fillStyle = 'rgba(236,227,204,.07)'; mg.lineWidth = 1; mg.beginPath();
  cs.forEach(([x, y], i) => { const px = x * mmScale, py = (t.h - y) * mmScale; i ? mg.lineTo(px, py) : mg.moveTo(px, py); }); mg.closePath(); mg.fill(); mg.stroke();
}

function courseTally() {
  const g = M.grounds;
  return g.lanes.map((_,i) => {
    const s = laneAt(g,i,tNow);
    const state = s.penalty ? 'Hold ' + s.penalty.toFixed(1) + ' s' : s.done ? s.work.toFixed(1) + ' kJ' : tNow >= M.duration ? 'Incomplete' : s.label;
    const score = g.paint ? s.tags.length + (s.tags.length === 1 ? ' tag' : ' tags') : s.amber + ' amber';
    return `<div class="force"><div class="side" style="color:${s.color}"><i style="background:${s.color}"></i>${esc(s.name)}</div><div class="n metrics"><b>${s.elapsed.toFixed(1)} s</b><span>${esc(state)}</span><span>${score}</span></div></div>`;
  }).join('');
}
// The force counts double as roster filters. Only rebuild the controls
// when the counts change, preserving keyboard focus during playback.
function updateTally() {
  let key, html;
  const bv = beliefView();
  if (bv) {
    const counts = bv.known;
    key = html = '<div class="kicker">Belief · contact marks</div><div class="contactCounts">'+
      ['friendly','unknown','hostile'].map(a => '<span class="'+a+'"><b>'+counts[a]+'</b> '+a+'</span>').join('')+'</div>';
  } else if (M.grounds || M.airlift) {
    const service = M.airlift ? flightStatus(M.airlift, M.care, tNow).map((label,i) =>
      `<div class="force"><div class="side" style="color:var(--brass)">${i ? 'Patient' : 'Flight'}</div><div class="n"><b>${esc(label)}</b></div></div>`).join('') : '';
    key = html = (M.grounds ? courseTally() : '') + service;
  } else {
    const counts = forceTally(M,tNow), vehicles = vehicleTally(tNow);
    key = counts.map(c=>Object.values(c).join(',')).join('/')+'|'+vehicles.join('/');
    if (key === tallyCache) return;
    html = counts.map((row,s)=>forceHTML(row,s,vehicles[s] || [0,0])).join('');
  }
  if (key === tallyCache) return;
  const panel = $('tally'), active = panel.contains(document.activeElement) && document.activeElement.id;
  panel.innerHTML = html;
  tallyCache = key;
  if (active) ($(active) || $('peopleBtn')).focus({preventScroll:true});
}
function forceHTML(row, number, [fielded,lost]) {
  const {total,active,down,dead,captive,unseen,wounded,pinned,fallingBack,routed} = row;
  if (!total && !fielded) return '';
  const style = SIDES[number % SIDES.length];
  const color = rgb(style.marker), side = M.sideNames?.[number] || style.name;
  const metric = (key, n, text, title) => {
    if (!n) return '<span>'+text+'</span>';
    const label = escA(side+' · '+n+' · '+title);
    return `<button id="force-${number}-${key}" data-side="${number}" data-state="${key}"
      aria-haspopup="dialog" aria-label="${label}" title="${escA(title)}">${text}</button>`;
  };
  const armour = fielded ? '<div class="vehicle-count">'+
    metric('lost',lost,`<b>${lost}</b>/${fielded} vehicles knocked out`,'Vehicles knocked out')+'</div>' : '';
  const primary = [
    metric('active',active,`<b>${active}</b>/${total} in action`,'In action'),
    metric('down',down,`<b>${down}</b> down`,'Down'),
    metric('dead',dead,`<b>${dead}</b> dead`,'Dead'),
    captive ? metric('captive',captive,`<b>${captive}</b> prisoner${captive===1?'':'s'}`,'Living prisoners at this time') : '',
    unseen ? metric('unseen',unseen,`<b>${unseen}</b> off map`,'No position recorded at this time') : '',
  ];
  const detail = [
    wounded && metric('wounded',wounded,`<b>${wounded}</b> wounded`,'Wounded and still in action'),
    pinned && metric('pinned',pinned,`<b>${pinned}</b> pinned+`,'Pinned or worse'),
    fallingBack && metric('fallingBack',fallingBack,`<b>${fallingBack}</b> falling back`,'Falling back'),
    routed && metric('routed',routed,`<b>${routed}</b> routed`,'Routed'),
  ].filter(Boolean).join('');
  return `<div class="force">
    <div class="side" style="color:${color}"><i style="background:${color}"></i>${esc(side)}</div>
    <div class="n">${armour}<div class="metrics">${primary.join('')}</div>
      ${detail ? '<div class="metrics" role="group" aria-label="Among those in action">'+detail+'</div>' : ''}
    </div></div>`;
}
function updateHUD() {
  $('clock').textContent = playing ? fmtT(tNow) : fmtTick(tNow);
  const tod = hourOfDay(M.meta.sun,tNow), te = $('tod'); if (te) { te.textContent = tod; te.title = tod ? 'Time of day at the place (from the replay\'s sun: longitude, date and UT)' : ''; }
  const completed = (M.airlift || M.section === 'drill' || M.section === 'other') && M.outcome === 'AttackerTookObjective';
  const limit = tNow >= M.duration && M.duration >= M.watch?.limit;
  $('longer').hidden = !(limit && M.watch.canExtend);
  const note = limit ? (M.session ? 'Simulation limit reached' : 'Recording ends at the time limit') :
    M.watch?.pausedAt === tNow && !playing ? 'End of action · Play continues' :
    M.watch?.extended ? 'Extended rerun · 2× limit' : '';
  $('stopInfo').textContent = (tNow >= M.duration && endingText(M.stop)) || note;
  $('outcome').textContent = tNow >= M.duration ? (completed ? 'Completed' : M.outcome.replace(/([a-z])([A-Z])/g, '$1 $2')) : (playing ? `▶ ${speed}×` : '❚❚ paused');
  updateTally();
  updateDuty();
  if (BV.on) {
    $('ticker').replaceChildren();
    lastTickerKey = '';
    $('stopInfo').textContent = '';
    $('outcome').textContent = playing ? '▶ '+speed+'×' : 'Ⅱ Paused';
    updateInspect();
    return;
  }
  // ticker: last events before now
  const ticker = M.serviceTicker || M.events;
  let j = ticker.length; { let lo = 0, hi = ticker.length; while (lo < hi) { const m = (lo + hi) >> 1; if (ticker[m].t <= tNow) lo = m + 1; else hi = m; } j = lo; }
  // nerve changes to the same state are one line ("... is Pinned (+3 more pinned)"), so a volley that pins a squad does not push everything else out
  const recent = [], nerveLine = new Map(); for (let q = j - 1; q >= 0 && recent.length < 5; q--) { const e = ticker[q]; if (tNow - e.t > 40) break; if (e.kind === 'lod' || e.kind === 'vehicle' && /: (?:coarsened|refined)$/.test(e.text) || e.kind === 'nerve' && e.text.includes('Steady')) continue;
    if (e.kind === 'nerve') { const st = (/ is ([A-Za-z ]+)$/.exec(e.text) || [])[1]; if (st) { const g = nerveLine.get(st); if (g) { g.n++; continue; } const r = { ...e, n: 1, st }; nerveLine.set(st, r); recent.push(r); continue; } }
    recent.push(e); }
  for (const r of nerveLine.values()) if (r.n > 1) r.text = `${r.text} (+${r.n - 1} more ${r.st.toLowerCase()})`;
  const key = recent.map(e => e.t + e.text).join('|');
  if (key !== lastTickerKey) {
    lastTickerKey = key;
    $('ticker').innerHTML = recent.reverse().map(e => `<div class="${e.kind === 'hit' || e.kind === 'died' || e.kind === 'down' ? 'hit' : e.kind === 'report' ? 'report' : ''}"><span class="t">${fmtTick(e.t)}</span>${esc(prettyEvent(e.text))}</div>`).join('');
  }
  updateInspect();
  renderMoments(tNow);
}
const esc = s => s.replace(/[&<>]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' }[c]));
// Earlier exports repeat the channel as a Rust debug string and in the
// message summary. Put the decision first so narrow tickers still show it.
function prettyEvent(raw) {
  const line=prettyRunner(raw)
    .replace(/\((?:Voice|Radio) \{ [^}]* \}\): (Voice(?: shout)?|Radio [^→]+) → ([^:]+): (.*)$/,(_,channel,to,content)=>{
      const action=content.replace(/^Order (.+)$/,(_,x)=>x+' order').replace(/^Report (.+)$/,(_,x)=>x+' report');
      const via=channel==='Voice shout'?'shouted':channel==='Voice'?'spoken':channel.replace(/^Radio (.+)$/,'$1 radio');
      return '· '+action+' · '+via+' → '+to;
    })
    .replace(/\(Voice \{ shout: (true|false) \}\)/g,(_,flag)=>flag==='true'?'(shouts)':'(says)')
    .replace(/\(Radio \{ net: ([^}]+) \}\)/g,'($1 radio)')
    .replace(/\(Runner\)/g,'(runner)')
    .replace(/Person\((\d+)\)/g,(m,i)=>M.persons[+i]?.name || m)
    .replace(/Unit\((\d+)\)/g,(m,i)=>M.units[+i]?.name || m);
  return spaced(line);
}

// Inspector layout: a fixed head (kicker, name, tabs) over a body that scrolls inside the panel.
// Rows are one line each (label column fixed, value ellipsised with the full text as a tooltip), so
// the panel keeps its shape as values change; sections fold (<details>), their state kept.
const SEC_OPEN = new Map(); // section id -> open (as the user left it)
const SEC_DEFAULT = { vparts: false, vhits: false, pearlier: false };
const escA = s => esc(String(s)).replace(/"/g, '&quot;');
// row: [label, text, cls?, html?]; html (already escaped) replaces the text, the text stays the tooltip
const rowHTML = ([k, v, cls = '', html = null]) => `<div class="row"><span class="k" title="${escA(k)}">${esc(String(k))}</span><span class="v ${cls}" title="${escA(v)}">${html ?? esc(String(v))}</span></div>`;
function secHTML({ id, title, note = '', rows = [], html = '' }) {
  const open = SEC_OPEN.has(id) ? SEC_OPEN.get(id) : SEC_DEFAULT[id] ?? true;
  return `<details class="isec" data-sec="${id}"${open ? ' open' : ''}><summary><span class="st">${esc(title)}</span><span class="sn" title="${escA(note)}">${esc(note)}</span></summary>${rows.map(rowHTML).join('')}${html}</details>`;
}
// Fill the panel; keeps the body's scroll position across rebuilds.
function fillInspect(el, subj, head, body, onClose) {
  const focused = el.contains(document.activeElement) && document.activeElement.id;
  const old = el.querySelector('.ibody'), top = old && el._subj === subj ? old.scrollTop : 0; el._subj = subj;
  el.innerHTML = `<div class="ihd"><button class="x" id="ix" aria-label="Close inspector" title="Close inspector (Esc)">✕</button>${head}</div><div class="ibody">${body}</div>`;
  el.querySelector('.ibody').scrollTop = top;
  for (const d of el.querySelectorAll('details.isec')) d.addEventListener('toggle', () => SEC_OPEN.set(d.dataset.sec, d.open));
  $('ix').onclick = onClose;
  wireLinks(el);
  placeInspect(el);
  if (focused) $(focused)?.focus({preventScroll:true});
}
// Fit the panel between the tally plate and the minimap (or the bar), whatever their sizes.
function placeInspect(el) {
  const ta = $('tally').getBoundingClientRect(), mmEl = $('minimap'), bar = $('bar').getBoundingClientRect();
  const map = mmEl?.offsetParent && mmEl.getBoundingClientRect();
  const lim = map && map.right > el.getBoundingClientRect().left ? map.top : bar.top;
  const top = Math.round(ta.bottom + 8), mh = Math.max(0, Math.round(lim - 8 - top));
  if (el._top !== top || el._mh !== mh) {
    el.style.setProperty('--inspect-top', top + 'px');
    el.style.setProperty('--inspect-room', mh + 'px');
    el._top = top; el._mh = mh;
  }
}
const WCLASS = { Rifle: 'Rifle', Carbine: 'Carbine', Smg: 'Submachine gun', Lmg: 'Light machine gun', Gpmg: 'Machine gun', Pistol: 'Pistol', Grenade: 'Grenades', None: 'None' };
// A unit's state as its leader reports it (replay `uform`: a body's halt, recoil, rally, square;
// a squadron's gait), in words; '' none.
const UNIT_STATE = { square_forming: 'forming square', square: 'in square', halted: 'halted', halt: 'halted', recoil: 'falling back', recoiling: 'falling back', rally: 'rallying', rallying: 'rallying', checked: 'checked', retire: 'retiring', retiring: 'retiring' };


function inspectorTabs(tab, trace, vehicle=false) {
  const button = (id, value, label) => `<button id="${id}" data-tab="${value}" class="${tab === value ? 'on' : ''}" aria-pressed="${tab === value}">${label}</button>`;
  const follow = vehicle ? cam.followVeh === Selection.veh : cam.follow === Selection.id;
  return `<div class="tabs" role="group" aria-label="Inspector">
      ${button('itS','state','State')}${trace ? button('itT','trace','Order trace') : ''}${button('itP','path','Path')}
      <button id="${vehicle ? 'followVehicle' : 'followPerson'}" aria-pressed="${follow}">Follow</button>
    </div>`;
}
function personHead(i, unit, name, tab, trace) {
  return `<div class="kicker" title="${escA(`#${i} · ${unit}`)}">Inspect · #${i} · ${esc(unit)}</div>
    <h2 title="${escA(name)}">${esc(M.persons[i].duty || spaced(name))}</h2>${inspectorTabs(tab,trace)}`;
}
function inspectorActions(el, id, vehicle=false) {
  for (const b of el.querySelectorAll('.tabs [data-tab]')) b.onclick = () => setInspectTab(b.dataset.tab);
  const follow = vehicle ? 'followVeh' : 'follow';
  $(vehicle ? 'followVehicle' : 'followPerson').onclick = () => {
    cam[vehicle ? 'follow' : 'followVeh'] = -1;
    cam[follow] = cam[follow] === id ? -1 : id;
  };
}

// The contact is resolved between position samples. Label the observation
// separately from the current state, especially after a rewind.
function contactTime(hit) {
  const t = fmtTick(hit.t);
  return '<button class="impactTime" data-time="'+hit.t+'" aria-label="Inspect contact at '+t+'">'+t+'</button>';
}
function contactHTML(i, latest) {
  if (!latest) return '';
  const {start,count} = latest;
  const list = M.horseContacts.get(i);
  const hits = list.slice(start,count);
  const first = hits[0];
  const kind = hits.length > 1 ? ' · '+hits.length+' contacts' : first.falling ? ' · falling horse' : ' · ride-down';
  const rows = [['At', fmtTick(first.t)+kind, '', contactTime(first)+kind]];
  for (const hit of hits) {
    const label = hit.person === i ? 'Horse of' : 'Struck';
    const other = hit.person === i ? hit.rider : hit.person;
    const linked = '#'+other+' · '+whoName(other);
    const square = hit.broken ? ' · broken' : hit.in_square ? ' · in square' : '';
    const speed = hit.speed_m_s.toFixed(1)+' m/s';
    rows.push(
      [label, linked, '', '<a class="plink" href="#person-'+other+'" data-p="'+other+'">'+esc(linked)+'</a>'],
      ['Impact speed', (hits.length>1 && hit.falling ? 'Fall · ' : '')+speed],
      ['On foot', hit.posture+square],
      ['Reloading', hit.reloading ? 'Yes' : 'No'],
      ['Facing', Math.round(180*hit.facing_offset_rad/Math.PI)+'° away from horse'],
    );
  }
  const title = hits.length>1 ? 'Last horse contacts' : 'Last horse contact';
  let html = secHTML({id:'pcontact',title,note:count+' so far',rows});
  if (start > 0) {
    const past = list.slice(0,start).reverse();
    const actions = past.map(h=>{
      const who = i === h.person ? h.rider : h.person;
      const role = i === h.person ? 'Horse of ' : 'Struck ';
      return '<div>'+contactTime(h)+role+'<a class="plink" href="#person-'+who+'" data-p="'+who+'">#'+
        who+'</a> · '+(h.falling?'fall · ':'')+h.speed_m_s.toFixed(1)+' m/s</div>';
    });
    html += secHTML({id:'pearlier',title:'Earlier contacts',note:String(past.length),
      html:'<div class="contactHistory">'+actions.join('')+'</div>'});
  }
  return html;
}

function compassSector(heading) {
  const degrees=90-heading*180/Math.PI-(M.meta.sun?.north_deg||0);
  return (Math.round(degrees/22.5)%16+16)%16;
}

function compassName(heading) {
  const dirs=['north','north-northeast','northeast','east-northeast','east','east-southeast','southeast','south-southeast',
    'south','south-southwest','southwest','west-southwest','west','west-northwest','northwest','north-northwest'];
  return dirs[compassSector(heading)];
}

function priorText(prior) {
  if (!prior) return '';
  const {source,kind,strength,heading}=prior;
  const what=strength==='likely' ? kind[0].toUpperCase()+kind.slice(1)+' likely' : 'Possible '+kind;
  const text=source+' · '+what+' to the '+compassName(heading);
  return '<p class="prior" title="The broad dashed arc shows an expectation only. It gives no range.">'+esc(text)+'</p>';
}

function attendedMessage(cue) {
  return {order:'an order',contact:'a contact report',armour:'an armour warning',
    formation:'a formation report',place:'a report about a place',several:'several messages'}[cue] || 'a message';
}
function attentionText(attention) {
  if (!attention) return '';
  const {focus,unplaced}=attention, lines=[];
  if (focus) {
    const {kind,start,heading,active,cue}=focus;
    const sound={movement:'Movement',engine:'Engine noise',gunfire:'Gunfire'}[cue] || 'A sound';
    const dir=heading===null ? '' : ' '+compassName(heading);
    const text={
      visual:(active ? 'Watching' : 'Watched')+(dir || ' a sector'),
      sound:sound+(active ? ' draws attention' : ' drew attention')+dir,
      message:(active ? 'Taking in ' : 'Took in ')+attendedMessage(cue)+(active ? ' · less time to scan' : ''),
      task:active ? 'Changing tasks · less time to scan' : 'A task change slowed scanning',
    }[kind];
    lines.push(esc(text)+(active ? '' : ' · '+fmtTick(start)));
  }
  if (unplaced) {
    const cause={visual:'watching a sector',message:'taking in '+attendedMessage(unplaced.cue),task:'changing tasks'}[unplaced.kind];
    // The current focus might have changed since the listening pass.
    const same=focus && focus.kind===unplaced.kind && focus.cue===unplaced.cue && focus.start<=unplaced.at;
    const what=same ? 'Distant gunfire · no bearing' : 'Couldn’t place distant fire'+(cause ? ' while '+cause : '');
    lines.push('<span class="unplacedFire">'+what+' · '+fmtTick(unplaced.at)+'</span>');
  }
  return '<p class="attention">'+lines.join('<br>')+'</p>';
}

function alertText(alert) {
  if (!alert) return '';
  const lines=[];
  if (alert.incoming!==null) lines.push('Incoming fire noticed at '+fmtT(alert.incoming));
  if (alert.heading!==null) {
    const dirs=['N','NNE','NE','ENE','E','ESE','SE','SSE','S','SSW','SW','WSW','W','WNW','NW','NNW'];
    const direction=dirs[compassSector(alert.heading)];
    lines.push('Suspected threat to '+direction+' · '+alert.source);
  }
  return '<p class="alert">'+lines.map(esc).join('<br>')+'</p>';
}

// The contact list is also the keyboard and touch alternative to picking
// small markers on the canvas. Names and unit IDs are never recovered from
// a contact key. A crew member button explicitly changes the observer.
function inspectObserver(el,v) {
  const vehicle = v.veh >= 0, k = v.vehicle, platform = M.platforms?.[k];
  const h = v.h, id = vehicle ? v.veh : v.id;
  const path = inspectTab === 'path', follow = (vehicle ? cam.followVeh : cam.follow) === id;
  const direction=alertText(v.alert) || priorText(v.prior);
  const attention=attentionText(v.attention);
  const key = ['belief',h,k,id,vehicle,follow,path,BV.fit,v.frozen ? -1 : Math.floor(tNow),v.order,v.orderTitle,v.orderAt,v.task,BV.focus,v.notice,v.background,attention,direction].join('|');
  if (key === inspectKey && el.classList.contains('open')) { placeInspect(el); return; }
  inspectKey = key;
  el.classList.add('open');
  const title = v.person ? spaced(v.person.name) : 'No observer';
  const header = platform?.name || M.units[v.person?.unit]?.name || 'Observer';
  let head = '<div class="kicker">Belief · '+esc(header)+'</div><h2>'+esc(title)+'</h2>';
  let seats='';
  if (platform && !platform.gun) {
    const crew=vehicleState(k,tNow).crew;
    seats=crew.map((p,j) => {
      if (p < 0 || !M.persons[p]) return '';
      const role=platform.crew[j]?.[0] || M.persons[p].billet;
      return '<button id="seat'+j+'" data-seat="'+p+'" aria-pressed="'+(p===h)+'" title="'+
        escA(M.persons[p].name)+'">'+esc(role)+'</button>';
    }).join('');
  }
  head += '<div class="tabs" role="group" aria-label="Observer">'+seats+
    '<button id="fitMarks" title="Frame the observer and known positions">Fit</button>'+experimentControls()+
    '<button id="'+(vehicle?'followVehicle':'followPerson')+'" aria-pressed="'+follow+'"'+(v.frozen || !v.person ? ' hidden' : '')+'>Follow</button></div>';
  const intro=(v.notice?'<p class="note">'+esc(v.notice)+'</p>':'')+
    (v.order?'<p class="order">'+v.orderTitle+' · '+esc(v.order)+' <small>'+fmtTick(v.orderAt)+'</small></p>':'')+
    (v.task?'<p class="intent">'+(v.frozen?'Last action':'Action')+' · '+esc(v.task)+'</p>':'')+
    attention+direction+
    (Number.isFinite(v.background)?'<p class="note backgroundFire">Familiar gunfire · '+fmtTick(v.background)+'<br>Heard in the background. No new bearing.</p>':'');
  const rank = m=>m.affiliation==='friendly' ? 2 : m.affiliation==='hostile' ? 0 : 1;
  const sorted = v.list.slice().sort((a,b)=>rank(a)-rank(b) || Number(b.live)-Number(a.live) || a.age-b.age);
  const rows = sorted.map(m=>{
    const dist = v.pos ? Math.round(Math.hypot(m.x-v.pos[0],m.y-v.pos[1])) : null;
    const estimate = dist == null ? '' : dist+' m'+(m.err>=1?' ±'+Math.round(m.err):'');
    const tip = m.affiliation+' · '+markText(m)+(estimate?' · estimated '+estimate:'');
    const active = BV.focus === m.key;
    const detail = active && m.report ? '<span class="reportDetail">'+esc(reportText(m.report))+
      (Number.isFinite(m.t)?' · received '+fmtTick(m.t):'')+'</span>' : '';
    return '<button class="observation '+m.affiliation+'" data-mark="'+escA(m.key)+'" id="obs-'+escA(m.key)+
      '" title="'+escA(tip)+'" aria-pressed="'+active+'"><span class="obsIcon" aria-label="'+m.affiliation+'">'+
      (m.vehicle?(m.live?'■':'□'):m.live?'●':'○')+'</span><span>'+esc(markText(m))+'</span><small>'+estimate+'</small>'+detail+'</button>';
  });
  const legend = '<p class="obsKey"><span class="friendly">Friendly</span> · <span class="unknown">Unknown</span> · <span class="hostile">Hostile</span><br>Open marks show earlier or indirect observations. Dotted rings show position error.</p>';
  const empty = v.frozen ? 'No contact marks in the last picture' :
    direction ? 'No known contact positions' : 'No contact marks yet';
  const body = '<div class="observations">'+intro+(rows.length?legend+rows.join(''):
    !v.person || !v.book ? '' : '<p class="note">'+empty+'</p>')+'</div>'+(path?pathPanel:'');
  fillInspect(el,'observer'+h,head,body,()=>{
    $('bv').click();
    Selection.id = Selection.veh = cam.follow = cam.followVeh = -1;
  });
  inspectorActions(el,id,vehicle);
  function focus() {
    if (cam.close) $('closeFollow').click();
    const box=el.getBoundingClientRect(), side = box.left > cam.W*.45;
    fitPicture(v,side ? box.left : cam.W,Math.min($('bar').getBoundingClientRect().top,side?cam.H:box.top));
  }
  $('fitMarks').onclick = () => { BV.focus=null; focus(); };
  for (const btn of el.querySelectorAll('[data-hearing],[data-attention]')) btn.onclick=()=>compareExperiment(btn);
  if (BV.fit) focus();
  for (const btn of el.querySelectorAll('[data-seat]')) btn.onclick = () => {
    // Command seat follows a relief commander. A personal selection
    // keeps following the individual on dismount.
    const p = Number(btn.dataset.seat), cmd = platform.crew[Number(btn.id.slice(4))]?.[0] === 'commander';
    Selection.id = cmd ? -1 : p;
    Selection.veh = cmd ? k : -1;
    if (follow || cam.close) { cam.follow = Selection.id; cam.followVeh = Selection.veh; }
    BV.focus = null;
  };
  for (const btn of el.querySelectorAll('[data-mark]')) btn.onclick = () => {
    BV.focus = BV.focus === btn.dataset.mark ? null : btn.dataset.mark;
    if (BV.focus && !cam.close) focus();
  };
  if (path) { wirePath(); updatePath(); }
}

function updateInspect() {
  const el = $('inspect'), i = Selection.id;
  if ((i < 0 && Selection.veh < 0) || inspectTab !== 'path') resetComparison();
  if (BV.on) return inspectObserver(el,beliefView());
  if (i < 0 && Selection.veh >= 0 && M.platforms?.[Selection.veh]) { inspectVehicle(el, Selection.veh); return; }
  if (i < 0) { el.classList.remove('open'); return; }
  const P = M.persons[i], st = personAt(M, i, ...sampleAt(M,tNow), { ...PS });
  const unit = M.units[P.unit]?.name || '';
  const close = () => { Selection.id = -1; cam.follow = -1; };
  const onMap = Number.isFinite(st.x) && Number.isFinite(st.y);
  if (inspectTab === 'path' || !onMap) {
    const key = i+'|'+inspectTab+'|'+unit+'|'+onMap+'|'+cam.follow;
    if (inspectKey !== key || !el.classList.contains('open')) {
      inspectKey = key;
      const path = inspectTab === 'path';
      el.classList.add('open');
      const head = personHead(i,unit,P.name,path ? 'path' : 'state',!!M.traceBy && onMap);
      fillInspect(el,'p'+i+inspectTab,head,path ? pathPanel : '<p>No position recorded at this time.</p>',close);
      inspectorActions(el,i);
      if (path) wirePath();
    } else placeInspect(el);
    if (inspectTab === 'path') updatePath();
    return;
  }
  let leads = false;
  if (M.leaders.length) { let cur = -1; for (const l of M.leaders) { if (l.t > tNow) break; if (l.unit === P.unit) cur = l.who; } leads = cur === i; }
  const wounds = M.woundsBy[i].filter(w => w.t <= tNow);
  const times = M.shotsBy[i], n = bsearch(times,1,times.length,tNow);
  const fired = (M.past?.personal[i] || 0) + (n ? M.roundsBy[i][n-1] : 0);
  const mounted = M.vehicleShotsBy.get(i) || [];
  const vehicleShots = (M.past?.vehicle[i] || 0) + bsearch(mounted,1,mounted.length,tNow);
  const since = M.past?.start ?? M.origin ?? 0;
  const total = n => since ? n+' since '+fmtT(since) : String(n);
  const contact = latestHorseContacts(M.horseContacts,i,tNow);
  const report = unitReportAt(M.uform, P.unit, tNow);
  const unitState = report && (UNIT_STATE[report.state] || report.state.replaceAll('_', ' '));
  const prisoner = M.prisoners?.get(i);
  const captive = prisoner && prisoner.t <= tNow;
  const by = prisoner?.captor;
  const method = by === undefined ? 'Recorded' : by === null ? 'Surrender' : 'Capture';
  const taken = captive ? method+' · '+fmtTick(prisoner.t) : '—';
  const link = captive && by != null ? esc(taken)+` by <a class="plink" href="#person-${by}" data-p="${by}">#${by}</a>` : null;
  // Include this row for everyone in a battle with prisoners, even before the event.
  const rows = [
    ...(M.grounds ? runnerRows(M.grounds,i,tNow) : []),
    ['Side', M.sideNames?.[P.side] || SIDES[P.side].name], ['Unit', unit || '—'],
    ...(report ? [['Unit report', unitState + ' · ' + fmtTick(report.t)]] : []),
    ['Role', (P.duty || spaced(P.billet) || '—') + (leads ? ' · leads' : ''), leads ? 'lead' : ''], ['Weapon', WCLASS[P.wclass] || P.wclass || '—'], ['Model', P.weapon || '—'],
    ['Condition', captive && st.status!==3 ? 'Prisoner' : STATUS[st.status] + (st.ooa && st.status!==3 ? ' · out of action' : ''), st.status >= 2 ? 'bad' : st.status === 1 ? 'warn' : ''],
    ...(M.prisoners?.size ? [['Prisoner event', taken, '', link]] : []),
    ['Nerve', NERVE[st.nerve] || '?', st.nerve >= 3 ? 'bad' : st.nerve >= 1 ? 'warn' : ''], ['Suppression', st.sup.toFixed(2)],
    ['Posture', POSTURE[st.posture] + (i === SCENE.wallFit ? ' · drawn along wall' : '')], ['Movement', st.status >= 3 ? '—' : PACE[st.pace] + (st.speed > 0.2 ? ` (${st.speed.toFixed(1)} m/s)` : '')],
    ['Busy', BUSY[st.busy] || '—', st.busy === 1 ? 'lead' : ''], ['Ammo carried', M.version >= 2 ? String(st.ammo) : 'n/a'], ['Grenades', M.version >= 2 ? String(st.gren) : 'n/a'],
    ['Rounds fired', total(fired) + (vehicleShots ? ' personal' : '')],
    ...(M.platforms.length ? [['Vehicle shots', total(vehicleShots)]] : []),
    ['Position', M.airlift?.patient === i && tNow >= M.airlift.boarded ? flightStatus(M.airlift, M.care, tNow)[1] : `${st.x.toFixed(0)}, ${st.y.toFixed(0)} m`], ['Fidelity', st.lod ? 'element (coarse)' : 'individual'],
    ...horseRows(i, tNow), ...engPersonRows(i, tNow), ...courierRows(i, tNow), ...beliefRows(i, tNow), // his horse (js/horses.js); held in wire, engineer work (js/engineering.js)
  ];
  const hist = M.eventsBy[i].filter(e => e.kind !== 'lod' && e.t <= tNow).slice(-12);
  const trace = traceHTML(i);
  const tab = trace.html ? inspectTab : 'state';
  // A crewman: his vehicle (docs/14).
  const vk = (M.platforms || []).findIndex(v => v.crew.some(c => c[1] === i));
  const V = vk >= 0 ? vehicleInfo(vk, tNow) : null;
  const key = i + '|' + tab + '|' + (contact?.count ?? 0) + '|' + cam.follow + '|' + (V ? V.state + V.hits : '') + '|' + (tab === 'state' ? rows.map(r => r[1]).join('|') + wounds.length + '|' + (hist.at(-1)?.t ?? '') : trace.key);
  if (key === inspectKey && el.classList.contains('open')) { placeInspect(el); return; }
  inspectKey = key;
  const head = personHead(i, unit, P.name, tab, !!trace.html);
  const worst = wounds.reduce((m, w) => Math.max(m, w.ais), 0);
  const body = tab === 'trace' ? `<div class="order-trace">${trace.html}</div>` :
    contactHTML(i,contact) + secHTML({ id: 'pstate', title: 'State', rows }) +
    (V ? secHTML({ id: 'pveh', title: 'Vehicle', note: V.state, rows: [['Vehicle', V.name, '', `<a class="vlink" data-v="${V.k}">${esc(V.name)}</a>`], ['Type', V.type], ['Model', V.model], ['State', V.state, V.cls], ['Hits', String(V.hits)]] }) : '') +
    secHTML({ id: 'pwounds', title: 'Wounds', note: wounds.length ? `${wounds.length}, worst AIS ${worst}` : 'none',
      rows: wounds.map(w => [fmtT(w.t), `${REGIONS[w.region] || '?'} · AIS ${w.ais}`, w.ais >= 3 ? 'bad' : 'warn']) }) +
    secHTML({ id: 'pevents', title: 'Events', note: hist.length ? `last ${hist.length}` : 'none', rows: [],
      html: `<div class="hist">${hist.map(e => { const tx = prettyEvent(e.text); return `<div class="past" title="${escA(tx)}"><span class="t">${fmtTick(e.t)}</span>${esc(tx)}</div>`; }).join('')}</div>` });
  el.classList.add('open');
  fillInspect(el, 'p' + i + tab, head, body, close);
  inspectorActions(el,i);
}
// Links inside the panel: a crewman's name selects him, "inspect vehicle" selects his vehicle.
function wireLinks(el) {
  for (const b of el.querySelectorAll('.impactTime')) b.onclick = () => seekSelection(Number(b.dataset.time));
  for (const a of el.querySelectorAll('a.plink')) a.onclick = event => {
    event.preventDefault();
    const person = +a.dataset.p;
    if (cam.follow >= 0 && cam.follow === Selection.id) cam.follow = person;
    Selection.id = person; Selection.veh = -1; inspectKey = '';
  };
  for (const a of el.querySelectorAll('a.vlink')) a.onclick = () => { Selection.veh = +a.dataset.v; Selection.id = -1; inspectKey = ''; };
}
// The vehicle panel (js/vehicles.js vehicleInspect): type and model, state, crew by seat, parts, ammunition, hits.
function inspectVehicle(el, k) {
  const path = inspectTab === 'path';
  const v = M.platforms[k], detail = path ? null : vehicleInspect(k,tNow);
  const key = (path ? 'path-v'+k : 'v'+detail.key) + '|' + cam.followVeh;
  if (key !== inspectKey || !el.classList.contains('open')) {
    inspectKey = key;
    el.classList.add('open');
    const kicker = path ? `Vehicle · #${k} · ${v.type}` : detail.kicker;
    const head = `<div class="kicker">${esc(kicker)}</div><h2 title="${escA(v.name)}">${esc(v.name)}</h2>` +
      inspectorTabs(path ? 'path' : 'state',false,true);
    const body = path ? pathPanel :
      (detail.knockout ? secHTML(detail.knockout) : '') + secHTML({ id:'vstate', title:'State', rows:detail.rows }) + detail.sections.map(secHTML).join('');
    fillInspect(el, 'v'+k+inspectTab, head, body, () => { Selection.veh = -1; cam.followVeh = -1; });
    inspectorActions(el,k,true);
    if (path) wirePath();
  } else placeInspect(el);
  if (path) updatePath();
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
      case 'adopt': return r.msg < 0 ? (r.t > 0 ? `✓ new order · ${r.text}` : `✓ order held from the start · ${r.text}`) : `✓ adopted order: ${r.text} [${r.msg}]`;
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
  const when = order ? (M.hasActive ? 'since ' + fmtTick(orderSince) : order.msg < 0 && order.t===0 ? 'from start' : fmtTick(order.t)) : '';
  const html = rowHTML([M.hasActive ? 'Active order' : 'Last adopted', order ? `${order.text} (${when})` : '—', '', order ? `${esc(order.text)} <i>${when}</i>` : '—']) +
    (rest.length ? `<div class="sec">Also holds</div>${rest.map(r => rowHTML([r.msg < 0 && r.t===0 ? 'from start' : fmtTick(r.t), r.text])).join('')}` : '') +
    (ords ? `<div class="sec">Orders sent · sender and observer</div>${ords}` : '') +
    `<div class="tr">${past.slice(-14).map(r => `<div class="k-${r.kind}" title="${escA(line(r))}"><span class="t">${fmtTick(r.t)}</span>${esc(line(r))}</div>`).join('')}</div>`;
  return { key: key + '|' + (mine.length ? Math.floor(tNow * 2) : ''), html };
}

function drawBusyArc(x,y,time) {
  og.save(); og.translate(x,y); og.rotate(time*4);
  og.fillStyle = 'rgba(27,24,16,.85)';
  og.beginPath(); og.arc(0,0,7,0,Math.PI*2); og.fill();
  og.strokeStyle = og.fillStyle = '#ffda84'; og.lineWidth = 1.6;
  og.beginPath(); og.arc(0,0,4.4,.95,Math.PI*2); og.stroke();
  og.beginPath(); og.moveTo(2,-1); og.lineTo(6.5,-1); og.lineTo(4,2.4); og.fill();
  og.restore();
}

function drawOverlay() {
  const dpr = Math.min(2, devicePixelRatio || 1), W = ov.clientWidth, H = ov.clientHeight;
  if (!W || !H) return; // the overlay is hidden for a clean capture
  if (ov.width !== Math.round(W * dpr) || ov.height !== Math.round(H * dpr)) { ov.width = Math.round(W * dpr); ov.height = Math.round(H * dpr); }
  og.setTransform(dpr, 0, 0, dpr, 0, 0); og.clearRect(0, 0, W, H);
  if (cam.field) drawMarks(og);
  if (!BV.on && TUNE.smoke === 1) drawMist(og, SCENE.mist, W, H);
  const bv = beliefView();
  if (bv) {
    drawVehicleOverlay(og,bv);
    drawBeliefOverlay(og,bv);
    return;
  }
  if (M.grounds) {
    drawCourse(og,M,tNow,(x,y) => project(x,y,groundZ(x,y)),cam.zoom,1.8*Math.cos(TUNE.pitch)*cam.zoom*figureScale());
  }
  if (inspectTab === 'path') {
    const map = (x,y) => {
      const z = groundZ(x,y);
      return cam.field && depth(x,y,z) <= cam.near ? null : project(x,y,z);
    };
    drawTrail(og, alternatePath(), map, false, true);
    drawTrail(og, currentPath(), map);
  }
  // The loop is an activity symbol, not an estimate of time remaining.
  // Replay time drives both this arc and the close-up body motion.
  const vertical = Math.cos(TUNE.pitch)*cam.zoom;
  // Dense formations keep their body motion and the focused label only.
  if (SCENE.reloads.size <= 10) for (const [i,h] of SCENE.reloads) {
    const main = i === Selection.id || i === Selection.hover;
    if (main) continue; // draw beside the label instead
    const mark=fieldPeople.get(i);
    if (mark?.drawn) drawBusyArc(mark.px-14,mark.my,tNow);
    else if (!cam.field) drawBusyArc(M.screen[3*i],M.screen[3*i+1]-h*vertical-8,tNow);
  }
  // Labels must stay on the visible side of a right-hand inspector.
  const panel = $('inspect').getBoundingClientRect();
  for (const i of [Selection.id, Selection.hover]) {
    if (i < 0 || !M.screen) continue;
    const mark = fieldPeople.get(i);
    const px = mark?.px ?? M.screen[i * 3], py = mark?.my ?? M.screen[i * 3 + 1];
    if (!Number.isFinite(px) || px < 0 || px > W || py < 0 || py > H) continue;
    const busy = SCENE.reloads.has(i);
    const y = mark ? Math.max(17,py-18) : Math.max(17,py - (SCENE.reloads.get(i) ?? 1.9*figureScale())*vertical - 8);
    const P = M.persons[i];
    const name = spaced(P.name);
    const txt = busy ? name+' · Reloading' : W < 800 ? name : `${name} · ${M.units[P.unit]?.name || ''}`;
    og.font = '11px "Courier New", monospace'; const pad = busy ? 16 : 0, w = Math.min(W-8,og.measureText(txt).width + 10 + pad);
    const right = panel.left > W*.45 && px < panel.left && y >= panel.top && y-14 <= panel.bottom ? panel.left : W;
    const x = clamp(px,w/2+4,right-w/2-4);
    og.fillStyle = 'rgba(24,22,17,.82)'; og.fillRect(x - w / 2, y - 14, w, 16);
    og.strokeStyle = rgb(SIDES[P.side].marker, 1, 0.8); og.strokeRect(x - w / 2 + 0.5, y - 13.5, w - 1, 15);
    og.fillStyle = '#ece3cc'; og.textAlign = 'center'; og.fillText(txt, x+pad/2, y - 3, w-pad-8); og.textAlign = 'left';
    if (busy) drawBusyArc(x-w/2+10,y-6,tNow);
  }
  // objective: a brass diamond on a short staff where the scenario puts it
  if ((!cam.field || showMarkers) && M.meta.objective && !M.relief && !M.airlift && !M.grounds) {
    const [ox, oy] = M.meta.objective, [x, y0] = project(ox, oy, groundZ(ox, oy)), y = y0 - 18;
    if (x > -20 && x < W + 20 && y0 > -20 && y0 < H + 20 && (!cam.field || !behindPanel(x,y,17))) {
      og.strokeStyle = 'rgba(20,16,10,.7)'; og.lineWidth = 3; og.beginPath(); og.moveTo(x, y0); og.lineTo(x, y + 6); og.stroke();
      og.strokeStyle = '#d8b765'; og.lineWidth = 1; og.stroke();
      og.beginPath(); og.moveTo(x, y - 6); og.lineTo(x + 6, y); og.lineTo(x, y + 6); og.lineTo(x - 6, y); og.closePath();
      og.fillStyle = 'rgba(216,183,101,.85)'; og.strokeStyle = 'rgba(20,16,10,.8)'; og.lineWidth = 1.5; og.fill(); og.stroke();
      og.font = '10px "Courier New", monospace'; og.fillStyle = 'rgba(236,227,204,.9)'; og.textAlign = 'center'; og.fillText('OBJ', x, y - 10); og.textAlign = 'left';
    }
  }
  if (showMarkers && M.relief) markDuty(og);
  drawRiderGlyphs(og, showMarkers); drawCouriers(og, showMarkers); // riders at overview zoom; carried messages (js/messages.js)
  drawVehicleOverlay(og);
  // Place the ruler above the transport and beside the inset map. Limit
  // its length at close zoom so the compass stays on screen.
  if (W < 780 || H < 560) return;
  const m = [.5,1,2,5,10,20,50,100,200,500,1000,2000,5000,10000].find(v=>v*cam.zoom>=60) || 10000;
  const px = m*cam.zoom, right = W-(cam.field?214:265), bottom = H-(cam.field?116:136);
  og.shadowColor = 'rgba(0,0,0,.9)'; og.shadowBlur = 3;
  og.fillStyle = '#fff4da'; og.fillRect(right-px,bottom,px,2);
  og.fillRect(right-px,bottom-4,1,6); og.fillRect(right,bottom-4,1,6);
  const length = m>=1000 ? `${m/1000} km` : `${m} m`;
  og.font = '11px "Courier New", monospace';
  og.textAlign = 'right';
  og.fillText(length + (cam.field ? ' at focus' : '') + (figureScale()>1.01 ? ' · figures ×'+figureScale().toFixed(1) : ''),right,bottom-6);
  og.textAlign = 'left';
  // compass: north arrow (true north: the map's +y is turned from it by the sun's azimuth less its map bearing, when the replay has a sun)
  const sun = M.meta?.sun, g = sun && Number.isFinite(sun.az_deg) && Number.isFinite(sun.bearing_deg) ? (sun.az_deg - sun.bearing_deg) * Math.PI / 180 : 0;
  const dxN = -Math.sin(g), dyN = Math.cos(g);
  const nx = dxN * Math.cos(cam.yaw) + dyN * Math.sin(cam.yaw), ny = (-dxN * Math.sin(cam.yaw) + dyN * Math.cos(cam.yaw)) * Math.sin(TUNE.pitch);
  const cx = right - Math.max(px,figureScale()>1.01 ? 130 : 0) - 30, cy = bottom-5, L = 12, nl = Math.hypot(nx, ny);
  og.strokeStyle = 'rgba(236,227,204,.85)'; og.beginPath(); og.moveTo(cx - nx / nl * L, cy + ny / nl * L); og.lineTo(cx + nx / nl * L, cy - ny / nl * L); og.stroke();
  og.fillText('N', cx + nx / nl * (L + 6) - 3, cy - ny / nl * (L + 6) + 3);
  og.shadowBlur = 0; og.shadowColor = 'rgba(0,0,0,0)';
}

function pick(px, py) { // nearest figure to a screen point → person index or -1
  if (cam.field) return pickMark(fieldPeople,px,py);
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

export { $, inspectTab, drawMinimap, drawOverlay, drawTimeline, esc, mm, pick, resetHUD, setInspectTab, setKicker, setupUI, tl, updateHUD };
