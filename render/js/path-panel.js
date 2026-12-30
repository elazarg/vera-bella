// The inspector, terrain and inset share one calculation of the selected
// path of a person or vehicle. Only decoded samples up to the cursor contribute.
import { M, Selection, set, tNow } from './state.js';
import { alternatives, comparisonModel, correspondingPath } from './comparison.js';
import { GAL } from './browser.js';
import { readRecording } from './transport.js';
import { BV } from './beliefs.js';
import { cam, camF, camR, project } from './camera.js';
import { TUNE } from './config.js';
import { clamp, fmtTick } from './math.js';
import { groundZ } from './scene.js';
import { metres, movement, trailWindows, vehicleTrack } from './trail.js';

export let pathSeconds = 300;
let cached, lastFit, pendingFit = false;
export function setPathSeconds(seconds) {
  pathSeconds = trailWindows.includes(seconds) ? seconds : 300;
  cached = null;
  pendingFit = false;
}
// A chapter opens the inspector after the current frame. Its dimensions
// and the projection are both available when the panel is first drawn.
export function fitOnOpen() { pendingFit = true; }
// Person and vehicle numbers are separate zero-based namespaces.
function matchesSelection(s) {
  return s && s.id === Selection.id && s.veh === Selection.veh;
}
export function currentPath() {
  const {id,veh} = Selection;
  if (BV.on || (id < 0 && veh < 0) || (id >= 0 && M.airlift?.patient === id && tNow >= M.airlift.boarded)) return null;
  const source = id < 0 ? M.ptrack : M.T;
  if (!matchesSelection(cached) || cached.source !== source || cached.length !== source.length) {
    cached = {source, length:source.length, id, veh, vehicle:id < 0 ? vehicleTrack(M,veh) : null};
  }
  // On a live window, newly received events can extend the same array.
  if (cached.events !== M.events || cached.eventCount !== M.events.length) {
    cached.events = M.events;
    cached.eventCount = M.events.length;
    cached.lossAt = id < 0 ? M.platforms[veh]?.loss?.t : M.events.find(e=>e.kind==='died' && e.a===id)?.t;
  }
  if (cached.time !== tNow) {
    cached.time = tNow;
    cached.track = id >= 0 ? movement(M,id,tNow,pathSeconds) :
      cached.vehicle && movement(cached.vehicle,0,tNow,pathSeconds);
  }
  return cached.track;
}

// Only an explicit selection (or a shared view with one) fetches another
// recording. A completed request cannot attach to a different selection or scene.
let pair, requested;
export function resetComparison(seed, fit=false) {
  pair?.controller.abort();
  requested = Number.isSafeInteger(seed) ? {seed,fit} : undefined;
  pair = null;
}
export function comparisonSeed() {
  return pair?.other && matchesSelection(pair) && !BV.on ? pair.other.seed : undefined;
}
export function alternatePath() {
  if (comparisonSeed() === undefined) return null;
  const main = currentPath();
  if (pair.main !== main) {
    pair.main = main;
    pair.path = correspondingPath(main,pair.other,pathSeconds);
  }
  return pair.path;
}

async function compare(entry, fit) {
  resetComparison();
  if (!entry) return;
  const task = pair = {id:Selection.id,veh:Selection.veh,entry,controller:new AbortController(),note:'Loading seed '+entry.seed+'…'};
  const refresh = () => dispatchEvent(new Event('comparisonready'));
  refresh();
  try {
    const data = await readRecording(entry.src,entry,task.controller.signal, note=>{
      if (pair === task) { task.note = note; refresh(); }
    });
    if (pair !== task || !matchesSelection(task)) return;
    task.other = comparisonModel(M,task.id >= 0 ? task.id : task.veh,entry,data,task.id < 0);
    task.note = '';
    if (fit && alternatePath()) fitOnOpen();
  } catch (error) {
    if (pair !== task) return;
    task.note = 'Could not compare seed ' + entry.seed + '. ' + error.message;
  }
  refresh();
}
function wireComparison() {
  if (pair && !matchesSelection(pair)) resetComparison();
  const choices = alternatives(M,GAL.entries[GAL.cur],GAL.entries);
  $('primarySeed').textContent = choices.length ? 'Seed '+M.meta.seed : '';
  const select = $('compareSeed');
  $('compareRow').hidden = !choices.length;
  select.replaceChildren(new Option('This run only',''),
    ...choices.map(e=>new Option('Seed '+e.seed,e.seed)));
  select.onchange = () => compare(choices.find(e=>String(e.seed) === select.value),true);
  if (pair) select.value = String(pair.entry.seed);
  else if (requested !== undefined) {
    const {seed,fit} = requested;
    requested = undefined;
    const entry = choices.find(e=>e.seed === seed);
    if (entry) { select.value = String(entry.seed); compare(entry,fit); }
  }
}

export const pathPanel = `
  <div class="pathPanel">
    <div class="pathRanges" role="group" aria-label="Time before cursor">
      ${trailWindows.map(s=>`<button data-seconds="${s}">${s/60} min</button>`).join('')}
      <button id="fitPath">Fit path</button>
    </div>
    <p id="pathNote"></p>
    <div id="pathData">
      <label id="compareRow" hidden><span>Compare paths</span><select id="compareSeed" aria-label="Compare with another seed"></select></label>
      <p id="compareNote" role="status"></p>
      <div class="pathStats">
        <span>Path length<strong id="travel"></strong></span>
        <span id="primarySeed"></span>
        <span>Displacement<strong id="displacement"></strong></span>
      </div>
      <div id="otherStats" hidden>
        <strong id="otherTravel"></strong><span id="otherSeed"></span><strong id="otherDisplacement"></strong>
      </div>
      <div id="pathEvents"></div>
      <canvas id="pathChart" width="600" height="112" role="img" aria-label="Path length and distance from the starting point over time"></canvas>
      <div class="pathTimes"><span></span><span></span></div>
      <div class="row"><span class="k">Area covered</span><span id="pathArea" class="v"></span></div>
      <div class="row"><span class="k">Longest stay</span><span id="pathStay" class="v"></span></div>
      <div class="pathActions"><button id="pathStart">Go to start</button><button id="pathStop">Go to stay</button></div>
      <p id="pathExplanation">Sampled positions. A stay means the position did not change between samples. Short trips can be missed.</p>
    </div>
  </div>`;

const $ = id => document.getElementById(id);
function chart(track,other) {
  const canvas = $('pathChart'), g = canvas.getContext('2d');
  const w = canvas.width, h = canvas.height, first = track.points[0];
  g.clearRect(0,0,w,h);
  const xs = (w-8)/Math.max(.001,track.end-track.start), ys = (h-14)/Math.max(.1,track.distance,other?.distance ?? 0);
  g.beginPath();
  for (let q=1; q<4; q++) { g.moveTo(w*q/4,0); g.lineTo(w*q/4,h); }
  g.strokeStyle = '#314548'; g.lineWidth = 2; g.stroke();
  function line(color, value, path=track) {
    g.strokeStyle = color; g.lineWidth = 4; g.lineJoin = 'round'; g.beginPath();
    for (const p of path.points) g.lineTo(4+(p.t-track.start)*xs,h-7-value(p)*ys);
    g.stroke();
  }
  line('#7bf3e5',p=>p.distance);
  g.setLineDash([10,6]);
  if (other) line('#ff9d7b',p=>p.distance,other);
  else line('#ffda8e',p=>Math.hypot(p.x-first.x,p.y-first.y));
  canvas.setAttribute('aria-label', other ? 'Path length over time for seeds '+M.meta.seed+' and '+pair.other.seed :
    'Path length and distance from the starting point over time');
  g.setLineDash([]);
}

// Fit in the available space between the HUD and controls, accounting for
// terrain height and camera yaw. A fixed camera keeps the whole path visible.
function fitPath() {
  const track = currentPath();
  if (!track) return;
  // Fit needs a constant projection scale over the whole track.
  if (cam.field) $('lens').click();
  let x0=Infinity, x1=-Infinity, y0=Infinity, y1=-Infinity;
  for (const path of [track,alternatePath()]) for (const p of path?.points || []) {
    const [x,y] = project(p.x,p.y,groundZ(p.x,p.y));
    x0 = Math.min(x0,x); x1 = Math.max(x1,x);
    y0 = Math.min(y0,y); y1 = Math.max(y1,y);
  }
  const box = $('inspect').getBoundingClientRect();
  const right = box.left > .45*cam.W ? box.left : cam.W;
  const inset = $('minimap').getBoundingClientRect();
  const left = inset.right < right ? inset.right : 0;
  const bottom = Math.min($('bar').getBoundingClientRect().top, right === cam.W ? box.top : cam.H);
  const top = Math.min($('hud').getBoundingClientRect().bottom,bottom*.65);
  const width = Math.max(60,right-left-48), height = Math.max(60,bottom-top-48);
  const zoom = clamp(Math.min(32, cam.zoom*width/Math.max(x1-x0,1), cam.zoom*height/Math.max(y1-y0,1)),cam.minZoom,cam.maxZoom);
  const dx = (x0+x1-cam.W)/(2*cam.zoom) + (cam.W-right-left)/(2*zoom);
  const dy = ((cam.H-y0-y1)/(2*cam.zoom) - (cam.H-bottom-top)/(2*zoom))/Math.sin(TUNE.pitch);
  cam.follow = cam.followVeh = -1; cam.anchor = null;
  cam.tx += camR[0]*dx + camF[0]*dy;
  cam.ty += camR[1]*dx + camF[1]*dy;
  cam.zoom = cam.zoomT = zoom;
  lastFit = {id:Selection.id, veh:Selection.veh, time:tNow, tx:cam.tx, ty:cam.ty, zoom, rot:cam.rot};
}
// Refit when a phone rotates, while respecting a subsequent manual pan/zoom.
addEventListener('resize', () => {
  if (matchesSelection(lastFit) && lastFit.time === tNow && lastFit.tx === cam.tx &&
      lastFit.ty === cam.ty && lastFit.zoom === cam.zoomT && lastFit.rot === cam.rot &&
      cam.follow === -1 && cam.followVeh === -1 && $('inspect').classList.contains('open') && $('pathData')) fitOnOpen();
});
export function seekSelection(time) {
  if (time == null) return;
  M.watch?.setAction(false);
  set({tNow:time, playing:false});
  $('play').textContent = '▶ Play';
  cam.follow = Selection.id; cam.followVeh = Selection.id < 0 ? Selection.veh : -1;
}

export function wirePath() {
  wireComparison();
  if (Selection.id < 0) {
    $('pathExplanation').textContent = 'Vehicle positions are sampled. A stay includes time spent stationary after a knockout.';
  }
  for (const b of document.querySelectorAll('.pathRanges [data-seconds]')) {
    b.onclick = () => setPathSeconds(Number(b.dataset.seconds));
  }
  $('fitPath').onclick = fitPath;
  $('pathStart').onclick = () => seekSelection(currentPath()?.start);
  $('pathStop').onclick = () => seekSelection(currentPath()?.stillAt);
}

// A long flat stretch does not imply that a person was waiting or a tank
// was still in action. Show the two records separately, only once observed.
function eventLinks(track,other) {
  const el = $('pathEvents');
  const marks = [];
  function add(seed,at) {
    if (!Number.isFinite(at) || at < 0 || at > tNow) return;
    const prefix = other ? 'Seed '+seed+' · ' : '';
    const action = Selection.id >= 0 ? 'Died at ' : 'Knocked out at ';
    marks.push({at,label:prefix+action+fmtTick(at)});
  }
  if (track) add(M.meta.seed,cached.lossAt);
  if (other) add(pair.other.seed,pair.other.lossAt);
  // Do not rebuild focused buttons on every animation frame.
  const key = marks.map(m=>m.label).join();
  if (key === el.dataset.marks) return;
  el.dataset.marks = key;
  el.replaceChildren(...marks.map(({at,label})=>{
    const jump = document.createElement('button');
    jump.type='button';
    jump.textContent=label;
    jump.title='Pause at this time';
    jump.onclick=()=>{
      seekSelection(at);
      if (other) fitOnOpen();
    };
    return jump;
  }));
}

export function updatePath() {
  const track = currentPath();
  const data = $('pathData');
  if (pendingFit) { pendingFit = false; fitPath(); }
  const other = alternatePath();
  const note = pair?.note || (pair?.other && !other ? 'Seed '+pair.other.seed+' does not cover this whole interval.' : '');
  if (data._track === track && data._seconds === pathSeconds && data._belief === BV.on &&
      data._other === other && data._note === note) return;
  data._other = other;
  data._note = note;
  eventLinks(track,other);
  $('compareNote').textContent = note;
  $('otherStats').hidden = !other;
  $('fitPath').textContent = other ? 'Fit both' : 'Fit path';
  if (other) {
    $('otherTravel').textContent = metres(other.distance);
    $('otherDisplacement').textContent = metres(other.displacement);
    $('otherSeed').textContent = 'Seed '+pair.other.seed;
  }
  data._track = track; data._seconds = pathSeconds; data._belief = BV.on;
  for (const b of document.querySelectorAll('.pathRanges [data-seconds]')) {
    b.setAttribute('aria-pressed', Number(b.dataset.seconds) === pathSeconds);
  }
  data.hidden = !track;
  $('fitPath').disabled = !track;
  $('pathNote').textContent = BV.on ? 'Switch off Belief to inspect recorded positions.' :
    !track ? 'No ground position recorded at this time.' :
    M.pages || M.session ? 'Available samples in the loaded interval' : '';
  if (!track) return;
  $('travel').textContent = metres(track.distance);
  $('displacement').textContent = metres(track.displacement);
  const [x0,y0,x1,y1] = track.bounds;
  $('pathArea').textContent = metres(x1-x0) + ' × ' + metres(y1-y0);
  $('pathStay').textContent = track.longest ? fmtTick(track.longest) + ' from ' + fmtTick(track.stillAt) : 'None';
  $('pathStop').disabled = track.stillAt === null;
  $('pathStart').disabled = track.start >= track.end;
  chart(track,other);
  $('pathChart').nextElementSibling.firstElementChild.textContent = fmtTick(track.start);
  $('pathChart').nextElementSibling.lastElementChild.textContent = fmtTick(track.end);
}
