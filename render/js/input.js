// Input: mouse, touch, wheel, keys and the control bar.
import { liveViewLink, viewLink, viewParams } from './view-link.js';
import { comparisonSeed, pathSeconds } from './path-panel.js';
import { showPeople } from './people.js';
import { preferences } from './preferences.js';
import { M, Selection, TER, drag, playing, set, showMarkers, speed, tNow } from './state.js';
import { TUNE } from './config.js';
import { clamp } from './math.js';
import { boundAerial, fitContacts, cam, camF, camR, centerGround, focalLength, setProjection, unproject, updateCamera } from './camera.js';
import { cameraView, closeSubject, closeZoom, readDescent, updateClose, zoomOnShot } from './close-follow.js';
import { glc } from './gl.js';
import { timelineInput } from './timeline.js';
import { $, drawTimeline, inspectTab, mm, pick, tl } from './ui.js';
import { GAL, galKey, stepRun, stepScenario, toggleGallery } from './browser.js';
import { pickVehicle } from './vehicles.js';
import { BV, beliefView, hasBeliefs, focusMark } from './beliefs.js';
import { toggleAsLit } from './weather.js';
import { toggleMoments } from './moments.js';

import { loadEnvironment } from './environment.js';
import { cameraDetail } from './vehicle-detail.js';
import { cameraQuality } from './quality.js';
import { cameraAids } from './aids.js';

// A quick trip to the map and back keeps the tracking shot. A change of
// subject, a pan, or another replay ends it like a gesture in the field.
let savedShot, savedClose;
function lens(field, reset = false) {
  const change = cam.field !== field;
  if (reset) savedShot = savedClose = cam.close = null;
  else if (change && !field) {
    savedShot = cam.shot;
    savedClose = cam.close && cameraView();
    if (cam.close) leaveClose(false);
  }
  const zoom = cam.zoom;
  const focus = !reset && change ? (cam.field ? [cam.tx, cam.ty] : unproject(cam.W/2,cam.H/2)) : null;
  setProjection(field);
  if (field) loadEnvironment();
  if (focus) {
    centerGround(...focus);
    cam.zoom = cam.zoomT = clamp(zoom, cam.minZoom, cam.maxZoom);
    if (field && savedShot && (savedShot.person ?? -1) === cam.follow &&
        (savedShot.vehicle ?? -1) === cam.followVeh) cam.shot = savedShot;
    if (field && savedClose && savedClose.follow === cam.follow &&
        savedClose.followVeh === cam.followVeh) Object.assign(cam,savedClose);
    updateCamera();
  }
  cameraAids(field);
  cameraQuality(field);
  cameraDetail(field);
  document.body.classList.toggle('field',field);
  $('lens').textContent = field ? 'Map' : 'Aerial';
  $('lens').title = field ? 'Switch to the tactical map (J)' : 'Switch to the aerial camera (J)';
  closeButton();
}
$('lens').onclick = () => { if (M) lens(!cam.field); };
export function closeButton() {
  const el = $('closeFollow');
  el.classList.toggle('on',!!cam.close);
  el.setAttribute('aria-pressed',String(!!cam.close));
  el.querySelector('.control-text').textContent = cam.close ? (cam.close.back.field ? 'Back to aerial' : 'Back to map') : 'Third person';
  el.title = cam.close ? 'Return to previous view (P or Esc)' : 'Third-person view of the selected person or vehicle (P)';
}
function leaveClose(restore = true) {
  if (!cam.close) return;
  const {back,mapShot,lastZoom} = cam.close;
  cam.close = cam.anchor = cam.approach = null;
  if (restore && !back.field) {
    lens(false,true);
    savedShot = mapShot;
  }
  if (restore) {
    Object.assign(cam,back);
    if (BV.on && (cam.follow !== Selection.id || cam.followVeh !== Selection.veh)) {
      cam.shot = null; cam.follow = Selection.id; cam.followVeh = Selection.veh;
    }
  } else {
    cam.tilt = back.field ? back.tilt : Math.PI/3;
    cam.lift = 0;
    // A route fit can release follow and supply its own scale together.
    if (cam.zoom === lastZoom) cam.zoom = cam.zoomT = back.zoom;
  }
  closeButton();
}
function enterClose(params) {
  const pair = closeSubject();
  if (!pair) return flash('Select a person or vehicle to follow up close.');
  const back = cameraView(), mapShot = !cam.field && savedShot;
  if (!cam.field) lens(true,true);
  [cam.follow,cam.followVeh] = pair;
  cam.approach = cam.anchor = cam.shot = null;
  cam.close = {back,mapShot};
  if (params) {
    const number = key => params.has(key) && Number.isFinite(+params.get(key)) ? +params.get(key) : undefined;
    if (number('rot') !== undefined) {
      cam.yawTarget = cam.yaw = cam.close.startYaw = cam.yaw0+number('rot')*Math.PI/2;
      cam.close.manual = params.get('orbit') !== '0';
    }
    if (number('tilt') !== undefined) cam.close.pitch = clamp(number('tilt')*Math.PI/180,.01,1.3);
    cam.close.scale = number('scale');
    cam.close.glide = readDescent(params.get('arc'));
  }
  if (!updateClose(0)) { leaveClose(); return flash('This subject has not arrived yet.'); }
  if (params && !back.shot && !['x','y','zoom'].some(k => params.has(k))) {
    // A direct link has no previous view. Back opens an aerial shot of
    // the same subject, including on kilometre-scale maps.
    back.follow = cam.follow; back.followVeh = cam.followVeh;
    back.tx = cam.close.x; back.ty = cam.close.y;
    back.zoom = back.zoomT = focalLength()/(cam.close.key.startsWith('v') ? 91 : 50);
  }
  closeButton();
}
$('closeFollow').onclick = () => { if (M) cam.close ? leaveClose() : enterClose(); };
glc.addEventListener('contextmenu', e => { if (cam.field) e.preventDefault(); });

// Keep the same ground point under the moving midpoint of two fingers.
// In this orthographic view the elevation term cancels at a fixed yaw.
function span(points) {
  const [a, b] = points.values();
  if (!b) return { x:a.x, y:a.y, distance:1 };
  return { x:(a.x+b.x)/2, y:(a.y+b.y)/2, distance:Math.max(1, Math.hypot(a.x-b.x, a.y-b.y)) };
}
function beginDrag(points, moved, orbit = false) {
  set({ drag:{ points, moved, orbit, yaw:cam.yaw, tilt:cam.tilt, ...span(points), tx:cam.tx, ty:cam.ty, zoom:cam.zoom } });
}
glc.addEventListener('pointerdown', e => {
  const orbit = cam.field && (e.button === 2 || e.shiftKey);
  if (!M || (!orbit && e.button !== 0) || (drag && (e.pointerType !== 'touch' || drag.points.size >= 2))) return;
  const points = drag?.points || new Map();
  glc.setPointerCapture(e.pointerId);
  points.set(e.pointerId, {x:e.clientX, y:e.clientY});
  beginDrag(points, points.size > 1 || orbit, orbit);
});
function finishDrag(e) {
  if (!drag?.points.delete(e.pointerId)) return;
  if (drag.points.size) {
    // The remaining finger can pan, but lifting it must not pick a person.
    beginDrag(drag.points, true);
    return;
  }
  if (e.type === 'pointerup' && !drag.moved && document.elementFromPoint(e.clientX, e.clientY) === glc) {
    if (BV.on) { focusMark(e.clientX,e.clientY); set({drag:null}); return; }
    const i = pick(e.clientX, e.clientY), v = i < 0 ? pickVehicle(e.clientX, e.clientY) : -1;
    Selection.id = i; Selection.veh = v;
    if (cam.close && (i >= 0 || v >= 0)) { cam.follow = i; cam.followVeh = v; }
    if (i < 0 && v < 0) { cam.follow = -1; cam.followVeh = -1; }
  }
  set({ drag:null });
}
for (const event of ['pointerup','pointercancel','lostpointercapture']) glc.addEventListener(event, finishDrag);
glc.addEventListener('pointermove', e => {
  const pt = drag?.points.get(e.pointerId);
  if (pt) {
    pt.x = e.clientX; pt.y = e.clientY;
    const {x, y, distance} = span(drag.points);
    if (Math.abs(x-drag.x) + Math.abs(y-drag.y) > 3) drag.moved = true;
    if (!drag.moved) return;
    if (cam.close) {
      if (drag.points.size > 1) {
        cam.zoomT = cam.zoom = closeZoom(drag.zoom*distance/drag.distance);
      } else {
        cam.close.manual = true;
        cam.yawTarget = cam.yaw = drag.yaw + (x-drag.x)*.005;
        const g=cam.close.glide;
        const tilt=clamp(drag.tilt+(y-drag.y)*.003,.01,1.3);
        if (g) {
          // A drag takes control of the current arc without a pitch jump.
          g.tiltAt=Math.max(.001,g.blend);
        }
        cam.close.pitch=tilt;
      }
      return;
    }
    if (cam.field && drag.points.size>1 && distance>drag.distance && zoomOnShot([x,y])) {
      cam.zoomT=cam.zoom=clamp(drag.zoom*distance/drag.distance,cam.minZoom,cam.maxZoom);
      cam.approach=[x,y];
      return;
    }
    releaseShot();
    if (drag.orbit) {
      cam.yawTarget = cam.yaw = drag.yaw + (x-drag.x)*.005;
      cam.rot = (cam.yaw - cam.yaw0) * 2 / Math.PI;
      cam.tilt = clamp(drag.tilt + (y-drag.y)*.003, .31, Math.PI/2);
      return;
    }
    cam.follow = -1; cam.followVeh = -1; cam.anchor = null;
    cam.zoomT = cam.zoom = clamp(drag.zoom * distance / drag.distance, cam.minZoom, cam.maxZoom);
    if (cam.field && drag.points.size>1 && distance>drag.distance) cam.approach=[x,y];
    const r = (drag.x - cam.W/2)/drag.zoom - (x - cam.W/2)/cam.zoom;
    const f = ((cam.H/2 - drag.y)/drag.zoom - (cam.H/2 - y)/cam.zoom) / Math.max(.32,Math.sin(TUNE.pitch));
    cam.tx = drag.tx + camR[0]*r + camF[0]*f;
    cam.ty = drag.ty + camR[1]*r + camF[1]*f;
    clampCam();
  } else if (!drag && M && e.pointerType !== 'touch') {
    if (BV.on) return;
    Selection.hover = pick(e.clientX, e.clientY);
    Selection.vhover = Selection.hover < 0 ? pickVehicle(e.clientX, e.clientY) : -1;
  }
});
glc.addEventListener('pointerleave', () => { Selection.hover = -1; Selection.vhover = -1; });
glc.addEventListener('wheel', e => {
  e.preventDefault(); if (!M) return;
  const delta=e.deltaY*(e.deltaMode===1 ? 16 : e.deltaMode===2 ? cam.H : 1);
  zoomBy(Math.pow(1.0018,-delta),[e.clientX,e.clientY]);
}, { passive: false });
function clampCam() {
  cam.tx = clamp(cam.tx, -50, TER.w + 50);
  cam.ty = clamp(cam.ty, -50, TER.h + 50);
  boundAerial();
}
function releaseShot() {
  if (cam.shot && cam.follow !== Selection.id) cam.follow = -1;
  if (cam.shot && cam.followVeh !== Selection.veh) cam.followVeh = -1;
  cam.approach = cam.shot = savedShot = savedClose = null;
}
function rotate(d) {
  if (cam.close) cam.close.manual = true;
  releaseShot(); cam.rot = (cam.rot + d + 4) % 4; cam.yawTarget += d * Math.PI / 2;
}
function zoomBy(factor,point) {
  if (!M) return;
  if (!(factor>1 && cam.field && zoomOnShot(point))) releaseShot();
  const zoom = (cam.zoomT || cam.zoom) * factor;
  cam.zoomT = cam.close ? closeZoom(zoom) : clamp(zoom, cam.minZoom, cam.maxZoom);
  cam.anchor = !cam.close && point ? [...point,...unproject(...point)] : null;
  if (!cam.close && cam.field && factor>1) cam.approach=point || [cam.W/2,cam.H/2];
}
function dragOn(element, update) {
  element.addEventListener('pointerdown', e => {
    if (!M || !e.isPrimary || e.button !== 0) return;
    element.setPointerCapture(e.pointerId);
    update(e, element.getBoundingClientRect());
  });
  element.addEventListener('pointermove', e => {
    if (M && element.hasPointerCapture(e.pointerId)) update(e, element.getBoundingClientRect());
  });
}
dragOn(mm, (e, rect) => {
  leaveClose(false);
  cam.follow = -1; cam.followVeh = -1;
  cam.tx = clamp((e.clientX - rect.left) / rect.width, 0, 1) * TER.w;
  cam.ty = (1 - clamp((e.clientY - rect.top) / rect.height, 0, 1)) * TER.h;
});
$('briefMore').onclick = () => {
  const open = $('brief').classList.toggle('expanded');
  $('briefMore').setAttribute('aria-expanded', String(open));
  $('briefMore').textContent = open ? 'Hide ▴' : 'Details ▾';
};

timelineInput(tl, () => ({model:M,time:tNow}), time => {
  M.watch?.setAction(false);
  set({ tNow: clamp(time,0,M.duration) });
  drawTimeline();
}, drawTimeline);
$('play').onclick = () => togglePlay();
function togglePlay() { if (!M) return; if (!playing && tNow >= M.duration) set({ tNow: 0 }); set({ playing: !playing }); $('play').textContent = playing ? '❚❚ Pause' : '▶ Play'; }
const speedMenu = $('speed-menu'), speedButtons = [...document.querySelectorAll('[data-speed]')], customSpeed = new Option();
speedButtons.forEach(b => b.onclick = () => setSpeed(+b.dataset.speed));
speedMenu.onchange = () => setSpeed(+speedMenu.value);
function setSpeed(s) {
  if (!Number.isFinite(s)) return;
  set({ speed: s });
  customSpeed.remove();
  if (!speedButtons.some(b => +b.dataset.speed === s)) {
    customSpeed.value = String(s); customSpeed.text = `${s}×`; speedMenu.add(customSpeed);
  }
  speedMenu.value = String(s);
  for (const b of speedButtons) {
    const selected = +b.dataset.speed === s;
    b.classList.toggle('on', selected);
    b.setAttribute('aria-pressed', String(selected));
  }
}
$('rotl').onclick = () => rotate(-1); $('rotr').onclick = () => rotate(1);
$('zoom-out').onclick = () => zoomBy(1 / 1.25); $('zoom-in').onclick = () => zoomBy(1.25);
// keyboard and mouse help: a small plate opened from the bar's ? button (or ? / H)
function toggleKeys(on = !$('keys').classList.contains('open')) { $('keys').classList.toggle('open', on); $('keysBtn').classList.toggle('on', on); }
$('keysBtn').onclick = () => toggleKeys(); $('keysClose').onclick = () => toggleKeys(false);
// a short note in the status line
function flash(msg) { const el = $('status'); el.textContent = msg; el.style.display = 'block'; clearTimeout(el._t); el._t = setTimeout(() => { el.style.display = 'none'; }, 2500); }
export function currentView() {
  return {
    gallery:GAL.cur >= 0 ? GAL.manifest : undefined,
    time:tNow, camera:cam, selection:Selection, tab:inspectTab, trail:pathSeconds, compare:comparisonSeed(),
    speed, markers:showMarkers, belief:BV.on, moments:$('moments').classList.contains('open'),
  };
}
$('copyView').onclick = async () => {
  const view = currentView();
  const link = GAL.liveSource ? liveViewLink(location.href, GAL.liveSource, viewParams(view))
                              : viewLink(location.href, GAL.source, view);
  if (!link) return;
  try {
    await navigator.clipboard.writeText(link);
    flash('View link copied · opens paused at this time');
  } catch {
    $('linkValue').value = link;
    $('linkDialog').showModal();
    $('linkValue').select();
  }
};
function setMarkers(on) {
  set({ showMarkers: on });
  $('mk').classList.toggle('on', on);
  $('mk').setAttribute('aria-pressed', String(on));
}
$('mk').onclick = () => setMarkers(!showMarkers);
// The view is anchored to a particular person or the selected command seat.
// A bare B starts with the camera subject, then the closest actor in frame.
export function setBelief(on) {
  if (on) {
    const pair = closeSubject();
    if (pair) [Selection.id,Selection.veh] = pair;
    if (cam.follow !== Selection.id || cam.followVeh !== Selection.veh) {
      cam.shot = null;
      cam.follow = cam.close ? Selection.id : -1;
      cam.followVeh = cam.close ? Selection.veh : -1;
    }
    Selection.hover = Selection.vhover = -1;
    M.watch?.setAction(false);
    toggleMoments(false);
    if ($('brief').classList.contains('expanded')) $('briefMore').click();
  }
  if (!on && BV.on) fitContacts();
  BV.on = on;
  BV.focus = null;
  BV.fit = false;
  document.body.classList.toggle('belief',on);
  $('bv').classList.toggle('on',on);
  $('bv').setAttribute('aria-pressed',String(on));
  $('tally').setAttribute('aria-label',on ? 'Observer contacts' : 'Force status');
  $('momBtn').disabled = $('peopleBtn').disabled = on;
}
function toggleBelief() {
  if (!BV.on && !hasBeliefs()) return flash('This recording has no observer data.');
  if (!BV.on && !closeSubject()) return flash('Select a person or vehicle first.');
  setBelief(!BV.on);
  const v = beliefView();
  if (v && v.list.length && !cam.close) BV.fit = true;
  flash(!v ? 'Full battlefield' : v.notice || (v.list.length
    ? 'Belief · Select a mark to inspect it' : 'Belief · No contacts yet'));
}
$('bv').onclick = toggleBelief;
function openRoster(filter) {
  if (!M || GAL.open) return;
  if (BV.on) return flash('Switch off Belief before browsing the full roster.');
  showPeople(filter);
}
$('peopleBtn').onclick = () => openRoster();
$('tally').onclick = event => {
  const button = event.target.closest('button[data-state]');
  if (!button) return;
  const {side,state} = button.dataset;
  openRoster({sideId:side, category:state, showVehicles:state==='lost'});
};
addEventListener('keydown', e => {
  if (e.ctrlKey || e.metaKey || e.altKey || document.querySelector('dialog[open]')) return;
  if (e.target.closest?.('a, input, select, textarea, [contenteditable]')) return;
  const k = e.key.toLowerCase(), pan = 120 / cam.zoom;
  if (k === '?' || k === 'h') { toggleKeys(); return; }
  if (k === 'escape' && $('keys').classList.contains('open')) { toggleKeys(false); return; }
  if (GAL.entries.length) { // replay browser keys work with or without a replay loaded
    if (k === 'g') { toggleGallery(); return; }
    if (GAL.open && k === 'enter' && e.target.closest?.('button,summary')) return;
    if (GAL.open && galKey(k)) { e.preventDefault(); return; }
    if (k === '[' || k === ']' || k === 'pageup' || k === 'pagedown') { e.preventDefault(); stepScenario(k === ']' || k === 'pagedown' ? 1 : -1); return; }
    if (k === ',' || k === '.') { stepRun(k === '.' ? 1 : -1); return; }
    if (k === 'escape' && GAL.open) { toggleGallery(false); return; }
    if (k === '/' && GAL.open) { e.preventDefault(); $('galSearch').focus(); return; }
  }
  if (!M || GAL.open) return;
  if (k === 'p' || (k === 'escape' && cam.close)) {
    if (!e.repeat) $('closeFollow').click();
    return;
  }
  if (k === 'r') { e.preventDefault(); $('peopleBtn').click(); return; }
  if (k === 'arrowleft' || k === 'arrowright') M.watch?.setAction(false);
  if (!BV.on && e.key === 'Tab' && e.target === glc && Selection.veh >= 0 && M.platforms?.length) { // cycle while inspecting a vehicle
    e.preventDefault(); const n = M.platforms.length, cur = Selection.veh;
    Selection.veh = cur < 0 ? (e.shiftKey ? n - 1 : 0) : (cur + (e.shiftKey ? n - 1 : 1)) % n; Selection.id = -1;
    if (cam.follow >= 0 || cam.followVeh >= 0) { cam.follow = -1; cam.followVeh = Selection.veh; }
    return;
  }
  if (['w','a','s','d','arrowup','arrowdown'].includes(k)) {
    leaveClose(false);
    cam.follow=cam.followVeh=-1; cam.shot=null;
  }
  if (k === ' ' && !e.target.closest?.('button')) { e.preventDefault(); togglePlay(); }
  else if (k === 'u') document.body.classList.toggle('noui');
  else if (k === 'j') $('lens').click();
  else if (k === 'q') rotate(-1); else if (k === 'e') rotate(1);
  else if (k === 'arrowleft') set({ tNow: Math.max(0, tNow - 10) }); else if (k === 'arrowright') set({ tNow: Math.min(M.duration, tNow + 10) });
  else if (k === 'w' || k === 'arrowup') { cam.tx += camF[0] * pan; cam.ty += camF[1] * pan; } else if (k === 's' || k === 'arrowdown') { cam.tx -= camF[0] * pan; cam.ty -= camF[1] * pan; }
  else if (k === 'a') { cam.tx -= camR[0] * pan; cam.ty -= camR[1] * pan; } else if (k === 'd') { cam.tx += camR[0] * pan; cam.ty += camR[1] * pan; }
  else if (k === '+' || k === '=') zoomBy(1.25); else if (k === '-') zoomBy(1 / 1.25);
  else if (k === 't') { TUNE.trueScale = !TUNE.trueScale; preferences.setItem('rb.scale', TUNE.trueScale ? 'true' : 'big'); const el = $('status'); el.textContent = TUNE.trueScale ? 'True scale: men drawn at their real size' : 'Readable scale: men enlarged, so spacing looks tighter than it is'; el.style.display = 'block'; clearTimeout(el._t); el._t = setTimeout(() => { el.style.display = 'none'; }, 2500); }
  else if (k === 'c') { TUNE.contours = !TUNE.contours; preferences.setItem('rb.contours', TUNE.contours ? '1' : '0'); flash(TUNE.contours ? 'Contour lines every 10 m (heavier every 50 m)' : 'Contour lines off'); }
  else if (k === 'k' && !BV.on) toggleMoments();
  else if (k === 'b') toggleBelief(); else if (k === 'l') flash(toggleAsLit());
  else if (k === 'm') $('mk').click(); else if (k === 'f' && Selection.id >= 0) { cam.follow = Selection.id; cam.followVeh = -1; } else if (k === 'f' && Selection.veh >= 0) { cam.followVeh = Selection.veh; cam.follow = -1; }
  else if (k === 'escape' && BV.on) setBelief(false);
  else if (k === 'escape') { Selection.id = -1; Selection.veh = -1; cam.follow = -1; cam.followVeh = -1; }
  else if ('1234'.includes(k)) setSpeed([1, 4, 16, 64][+k - 1]);
});

export { clampCam, enterClose, leaveClose, lens, setMarkers, setSpeed, togglePlay };
