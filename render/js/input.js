// Input: mouse, wheel, keys and the control bar.
import { M, Selection, TER, drag, playing, set, showMarkers, tNow } from './state.js';
import { TUNE } from './config.js';
import { clamp } from './math.js';
import { cam, camF, camR, unproject } from './camera.js';
import { glc } from './gl.js';
import { $, mm, mmScale, pick, tl } from './ui.js';
import { GAL, stepRun, stepScenario, toggleGallery } from './browser.js';
import { pickVehicle } from './vehicles.js';

glc.addEventListener('mousedown', e => { set({ drag: { x: e.clientX, y: e.clientY, tx: cam.tx, ty: cam.ty, moved: false } }); });
addEventListener('mouseup', e => {
  if (drag && !drag.moved && e.target === glc) { // a man, else a vehicle under the cursor
    const i = pick(e.clientX, e.clientY), v = i < 0 ? pickVehicle(e.clientX, e.clientY) : -1;
    Selection.id = i; Selection.veh = v; if (i < 0 && v < 0) { cam.follow = -1; cam.followVeh = -1; }
  }
  set({ drag: null });
});
addEventListener('mousemove', e => {
  if (drag) {
    const dx = e.clientX - drag.x, dy = e.clientY - drag.y; if (Math.abs(dx) + Math.abs(dy) > 3) drag.moved = true;
    if (drag.moved) { cam.follow = -1; cam.followVeh = -1; const f = dy / cam.zoom / Math.sin(TUNE.pitch), r = -dx / cam.zoom; cam.tx = drag.tx + camR[0] * r + camF[0] * f; cam.ty = drag.ty + camR[1] * r + camF[1] * f; clampCam(); }
  } else if (e.target === glc && M) { Selection.hover = pick(e.clientX, e.clientY); Selection.vhover = Selection.hover < 0 ? pickVehicle(e.clientX, e.clientY) : -1; }
});
glc.addEventListener('wheel', e => {
  e.preventDefault(); if (!M) return;
  // eased zoom (see frame) that keeps the ground point under the cursor fixed
  const [gx, gy] = unproject(e.clientX, e.clientY);
  cam.zoomT = clamp((cam.zoomT || cam.zoom) * Math.pow(1.0018, -e.deltaY), cam.minZoom, 60); cam.anchor = [e.clientX, e.clientY, gx, gy];
}, { passive: false });
function clampCam() { cam.tx = clamp(cam.tx, -50, TER.w + 50); cam.ty = clamp(cam.ty, -50, TER.h + 50); }
function rotate(d) { cam.rot = (cam.rot + d + 4) % 4; cam.yawTarget += d * Math.PI / 2; }
mm.addEventListener('mousedown', e => { const r = mm.getBoundingClientRect(); const go = ev => { cam.follow = -1; cam.tx = (ev.clientX - r.left) / mmScale; cam.ty = TER.h - (ev.clientY - r.top) / mmScale; clampCam(); }; go(e); const mv = ev => go(ev), up = () => { removeEventListener('mousemove', mv); removeEventListener('mouseup', up); }; addEventListener('mousemove', mv); addEventListener('mouseup', up); });
tl.addEventListener('mousedown', e => { const go = ev => { const r = tl.getBoundingClientRect(); set({ tNow: clamp((ev.clientX - r.left - 6) / (r.width - 12), 0, 1) * M.duration }); }; go(e); const mv = ev => go(ev), up = () => { removeEventListener('mousemove', mv); removeEventListener('mouseup', up); }; addEventListener('mousemove', mv); addEventListener('mouseup', up); });
$('play').onclick = () => togglePlay();
function togglePlay() { if (!M) return; if (!playing && tNow >= M.duration - 0.1) set({ tNow: 0 }); set({ playing: !playing }); $('play').textContent = playing ? '❚❚ Pause' : '▶ Play'; }
document.querySelectorAll('[data-speed]').forEach(b => b.onclick = () => setSpeed(+b.dataset.speed));
function setSpeed(s) { set({ speed: s }); document.querySelectorAll('[data-speed]').forEach(x => x.classList.toggle('on', +x.dataset.speed === s)); }
$('rotl').onclick = () => rotate(-1); $('rotr').onclick = () => rotate(1);
// keyboard and mouse help: a small plate opened from the bar's ? button (or ? / H)
function toggleKeys(on = !$('keys').classList.contains('open')) { $('keys').classList.toggle('open', on); $('keysBtn').classList.toggle('on', on); }
$('keysBtn').onclick = () => toggleKeys(); $('keysClose').onclick = () => toggleKeys(false);
$('mk').onclick = () => { set({ showMarkers: !showMarkers }); $('mk').classList.toggle('on', showMarkers); };
addEventListener('keydown', e => {
  if (e.ctrlKey || e.metaKey || e.altKey) return;
  if (e.target instanceof HTMLInputElement) return;
  const k = e.key.toLowerCase(), pan = 120 / cam.zoom;
  if (k === '?' || k === 'h') { toggleKeys(); return; }
  if (k === 'escape' && $('keys').classList.contains('open')) { toggleKeys(false); return; }
  if (GAL.entries.length) { // replay browser keys work with or without a replay loaded
    if (k === 'g') { toggleGallery(); return; }
    if (k === '[' || k === ']' || k === 'pageup' || k === 'pagedown') { e.preventDefault(); stepScenario(k === ']' || k === 'pagedown' ? 1 : -1); return; }
    if (k === ',' || k === '.') { stepRun(k === '.' ? 1 : -1); return; }
    if (k === 'escape' && GAL.open) { toggleGallery(false); return; }
    if (k === '/' && GAL.open) { e.preventDefault(); $('galSearch').focus(); return; }
  }
  if (!M) return;
  if (e.key === 'Tab' && M.platforms && M.platforms.length) { // cycle through the vehicles
    e.preventDefault(); const n = M.platforms.length, cur = Selection.veh;
    Selection.veh = cur < 0 ? (e.shiftKey ? n - 1 : 0) : (cur + (e.shiftKey ? n - 1 : 1)) % n; Selection.id = -1;
    if (cam.follow >= 0 || cam.followVeh >= 0) { cam.follow = -1; cam.followVeh = Selection.veh; }
    return;
  }
  if (k === ' ') { e.preventDefault(); togglePlay(); }
  else if (k === 'q') rotate(-1); else if (k === 'e') rotate(1);
  else if (k === 'arrowleft') set({ tNow: Math.max(0, tNow - 10) }); else if (k === 'arrowright') set({ tNow: Math.min(M.duration, tNow + 10) });
  else if (k === 'w' || k === 'arrowup') { cam.tx += camF[0] * pan; cam.ty += camF[1] * pan; } else if (k === 's' || k === 'arrowdown') { cam.tx -= camF[0] * pan; cam.ty -= camF[1] * pan; }
  else if (k === 'a') { cam.tx -= camR[0] * pan; cam.ty -= camR[1] * pan; } else if (k === 'd') { cam.tx += camR[0] * pan; cam.ty += camR[1] * pan; }
  else if (k === '+' || k === '=') { cam.zoomT = Math.min(60, (cam.zoomT || cam.zoom) * 1.25); cam.anchor = null; } else if (k === '-') { cam.zoomT = Math.max(cam.minZoom, (cam.zoomT || cam.zoom) / 1.25); cam.anchor = null; }
  else if (k === 't') { TUNE.trueScale = !TUNE.trueScale; localStorage.setItem('rb.scale', TUNE.trueScale ? 'true' : 'big'); const el = $('status'); el.textContent = TUNE.trueScale ? 'True scale: men drawn at their real size' : 'Readable scale: men enlarged, so spacing looks tighter than it is'; el.style.display = 'block'; clearTimeout(el._t); el._t = setTimeout(() => { el.style.display = 'none'; }, 2500); }
  else if (k === 'm') $('mk').click(); else if (k === 'f' && Selection.id >= 0) { cam.follow = Selection.id; cam.followVeh = -1; } else if (k === 'f' && Selection.veh >= 0) { cam.followVeh = Selection.veh; cam.follow = -1; }
  else if (k === 'escape') { Selection.id = -1; Selection.veh = -1; cam.follow = -1; cam.followVeh = -1; }
  else if ('1234'.includes(k)) setSpeed([1, 4, 16, 64][+k - 1]);
});

export { clampCam, setSpeed, togglePlay };
