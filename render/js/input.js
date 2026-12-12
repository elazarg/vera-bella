// Input: mouse, wheel, keys and the control bar.
import { M, Selection, TER, drag, playing, set, showMarkers, tNow } from './state.js';
import { TUNE } from './config.js';
import { clamp } from './math.js';
import { cam, camF, camR, unproject } from './camera.js';
import { glc } from './gl.js';
import { $, TIMELINE_INSET, mm, pick, tl } from './ui.js';
import { GAL, galKey, stepRun, stepScenario, toggleGallery } from './browser.js';
import { pickVehicle } from './vehicles.js';
import { BV, hasBeliefs } from './beliefs.js';
import { toggleAsLit } from './weather.js';
import { toggleMoments } from './moments.js';

glc.addEventListener('pointerdown', e => {
  if (!M || !e.isPrimary || e.button !== 0) return;
  glc.setPointerCapture(e.pointerId);
  set({ drag: { pointer: e.pointerId, x: e.clientX, y: e.clientY, tx: cam.tx, ty: cam.ty, moved: false } });
});
glc.addEventListener('pointerup', e => {
  if (drag?.pointer !== e.pointerId) return;
  if (!drag.moved && document.elementFromPoint(e.clientX, e.clientY) === glc) { // a man, else a vehicle under the cursor
    const i = pick(e.clientX, e.clientY), v = i < 0 ? pickVehicle(e.clientX, e.clientY) : -1;
    Selection.id = i; Selection.veh = v; if (i < 0 && v < 0) { cam.follow = -1; cam.followVeh = -1; }
  }
  set({ drag: null });
});
glc.addEventListener('lostpointercapture', e => { if (drag?.pointer === e.pointerId) set({ drag: null }); });
glc.addEventListener('pointermove', e => {
  if (drag?.pointer === e.pointerId) {
    const dx = e.clientX - drag.x, dy = e.clientY - drag.y; if (Math.abs(dx) + Math.abs(dy) > 3) drag.moved = true;
    if (drag.moved) { cam.follow = -1; cam.followVeh = -1; const f = dy / cam.zoom / Math.sin(TUNE.pitch), r = -dx / cam.zoom; cam.tx = drag.tx + camR[0] * r + camF[0] * f; cam.ty = drag.ty + camR[1] * r + camF[1] * f; clampCam(); }
  } else if (M && e.pointerType !== 'touch') { Selection.hover = pick(e.clientX, e.clientY); Selection.vhover = Selection.hover < 0 ? pickVehicle(e.clientX, e.clientY) : -1; }
});
glc.addEventListener('pointerleave', () => { Selection.hover = -1; Selection.vhover = -1; });
glc.addEventListener('wheel', e => {
  e.preventDefault(); if (!M) return;
  // eased zoom (see frame) that keeps the ground point under the cursor fixed
  const [gx, gy] = unproject(e.clientX, e.clientY);
  cam.zoomT = clamp((cam.zoomT || cam.zoom) * Math.pow(1.0018, -e.deltaY), cam.minZoom, cam.maxZoom); cam.anchor = [e.clientX, e.clientY, gx, gy];
}, { passive: false });
function clampCam() { cam.tx = clamp(cam.tx, -50, TER.w + 50); cam.ty = clamp(cam.ty, -50, TER.h + 50); }
function rotate(d) { cam.rot = (cam.rot + d + 4) % 4; cam.yawTarget += d * Math.PI / 2; }
function zoomBy(factor) {
  if (!M) return;
  cam.zoomT = clamp((cam.zoomT || cam.zoom) * factor, cam.minZoom, cam.maxZoom);
  cam.anchor = null;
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
  cam.follow = -1; cam.followVeh = -1;
  cam.tx = clamp((e.clientX - rect.left) / rect.width, 0, 1) * TER.w;
  cam.ty = (1 - clamp((e.clientY - rect.top) / rect.height, 0, 1)) * TER.h;
});
dragOn(tl, (e, rect) => {
  const span = rect.width - 2 * TIMELINE_INSET;
  if (span > 0) set({ tNow: clamp((e.clientX - rect.left - TIMELINE_INSET) / span, 0, 1) * M.duration });
});
tl.addEventListener('keydown', e => {
  if (!M) return;
  let time;
  if (e.key === 'Home') time = 0;
  else if (e.key === 'End') time = M.duration;
  else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') time = tNow - 10;
  else if (e.key === 'ArrowRight' || e.key === 'ArrowUp') time = tNow + 10;
  else return;
  e.preventDefault(); e.stopPropagation();
  set({ tNow: clamp(time, 0, M.duration) });
});
$('play').onclick = () => togglePlay();
function togglePlay() { if (!M) return; if (!playing && tNow >= M.duration - 0.1) set({ tNow: 0 }); set({ playing: !playing }); $('play').textContent = playing ? '❚❚ Pause' : '▶ Play'; }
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
function setMarkers(on) {
  set({ showMarkers: on });
  $('mk').classList.toggle('on', on);
  $('mk').setAttribute('aria-pressed', String(on));
}
$('mk').onclick = () => setMarkers(!showMarkers);
// "As he believes" (B): the selected man's picture instead of the truth (js/beliefs.js).
function toggleBelief() {
  if (!hasBeliefs()) { flash('This replay has no beliefs (fbel / ebel / sightings: written by rb replay since V3)'); return; }
  BV.on = !BV.on; $('bv').classList.toggle('on', BV.on); $('bv').setAttribute('aria-pressed', String(BV.on));
  flash(BV.on ? (Selection.id >= 0 ? 'As he believes: comrades and enemy where he thinks they are, faded by the age of the mark' : 'As he believes: select a man') : 'The truth');
}
$('bv').onclick = () => toggleBelief();
addEventListener('keydown', e => {
  if (e.ctrlKey || e.metaKey || e.altKey) return;
  if (e.target.closest?.('input, select, textarea, [contenteditable]')) return;
  const k = e.key.toLowerCase(), pan = 120 / cam.zoom;
  if (k === '?' || k === 'h') { toggleKeys(); return; }
  if (k === 'escape' && $('keys').classList.contains('open')) { toggleKeys(false); return; }
  if (GAL.entries.length) { // replay browser keys work with or without a replay loaded
    if (k === 'g') { toggleGallery(); return; }
    if (GAL.open && galKey(k)) { e.preventDefault(); return; }
    if (k === '[' || k === ']' || k === 'pageup' || k === 'pagedown') { e.preventDefault(); stepScenario(k === ']' || k === 'pagedown' ? 1 : -1); return; }
    if (k === ',' || k === '.') { stepRun(k === '.' ? 1 : -1); return; }
    if (k === 'escape' && GAL.open) { toggleGallery(false); return; }
    if (k === '/' && GAL.open) { e.preventDefault(); $('galSearch').focus(); return; }
  }
  if (!M) return;
  if (e.key === 'Tab' && e.target === glc && Selection.veh >= 0 && M.platforms?.length) { // cycle while inspecting a vehicle
    e.preventDefault(); const n = M.platforms.length, cur = Selection.veh;
    Selection.veh = cur < 0 ? (e.shiftKey ? n - 1 : 0) : (cur + (e.shiftKey ? n - 1 : 1)) % n; Selection.id = -1;
    if (cam.follow >= 0 || cam.followVeh >= 0) { cam.follow = -1; cam.followVeh = Selection.veh; }
    return;
  }
  if (k === ' ' && !e.target.closest?.('button')) { e.preventDefault(); togglePlay(); }
  else if (k === 'q') rotate(-1); else if (k === 'e') rotate(1);
  else if (k === 'arrowleft') set({ tNow: Math.max(0, tNow - 10) }); else if (k === 'arrowright') set({ tNow: Math.min(M.duration, tNow + 10) });
  else if (k === 'w' || k === 'arrowup') { cam.tx += camF[0] * pan; cam.ty += camF[1] * pan; } else if (k === 's' || k === 'arrowdown') { cam.tx -= camF[0] * pan; cam.ty -= camF[1] * pan; }
  else if (k === 'a') { cam.tx -= camR[0] * pan; cam.ty -= camR[1] * pan; } else if (k === 'd') { cam.tx += camR[0] * pan; cam.ty += camR[1] * pan; }
  else if (k === '+' || k === '=') zoomBy(1.25); else if (k === '-') zoomBy(1 / 1.25);
  else if (k === 't') { TUNE.trueScale = !TUNE.trueScale; localStorage.setItem('rb.scale', TUNE.trueScale ? 'true' : 'big'); const el = $('status'); el.textContent = TUNE.trueScale ? 'True scale: men drawn at their real size' : 'Readable scale: men enlarged, so spacing looks tighter than it is'; el.style.display = 'block'; clearTimeout(el._t); el._t = setTimeout(() => { el.style.display = 'none'; }, 2500); }
  else if (k === 'c') { TUNE.contours = !TUNE.contours; localStorage.setItem('rb.contours', TUNE.contours ? '1' : '0'); flash(TUNE.contours ? 'Contour lines every 10 m (heavier every 50 m)' : 'Contour lines off'); }
  else if (k === 'k') toggleMoments();
  else if (k === 'b') toggleBelief(); else if (k === 'l') flash(toggleAsLit());
  else if (k === 'm') $('mk').click(); else if (k === 'f' && Selection.id >= 0) { cam.follow = Selection.id; cam.followVeh = -1; } else if (k === 'f' && Selection.veh >= 0) { cam.followVeh = Selection.veh; cam.follow = -1; }
  else if (k === 'escape') { Selection.id = -1; Selection.veh = -1; cam.follow = -1; cam.followVeh = -1; }
  else if ('1234'.includes(k)) setSpeed([1, 4, 16, 64][+k - 1]);
});

export { clampCam, setMarkers, setSpeed, togglePlay };
