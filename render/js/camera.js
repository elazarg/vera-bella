// The aerial camera and the orthographic map share a point of interest, yaw and
// scale (CSS pixels per metre at the focal plane). World Z is up.
import { BIO, M, TER, depthRange, tNow } from './state.js';
import { sunAt } from './sun.js';
import { TUNE } from './config.js';
import { clamp, lerp, smooth } from './math.js';
import { groundZ } from './scene.js';

const mapPitch = 40 * Math.PI / 180;
const aerialPitch = 60 * Math.PI / 180;
const cam = { tx: 0, ty: 0, tz: 0, zoom: 2, minZoom: 0.25, maxZoom: 60, rot: 0, yaw: 0, yawTarget: 0, yaw0: 0, W: 1, H: 1, follow: -1, followVeh: -1,
  field: false, close: null, tilt: 0, lift: 0, eye:[0,0,0], focal:1, distance:1, near:0.12, far:2000 };
const VP = new Float32Array(16);
let camR = [1, 0, 0], camF = [0, 1, 0], camU = [0, 0, 1], sunDir = [0, 0, 1], sunOff = [0, 0];
let camD = [0, 1, 0];
function focalLength() {
  // 44° vertical field of view on a landscape display. Keep both flanks
  // visible on a phone, and avoid a fisheye on an ultrawide monitor.
  return Math.max(cam.W * .52, Math.min(cam.H * 1.24, cam.W * 1.12));
}
// A requested Belief fit may need to include reports kilometres apart.
// Keep zoom-out bounded by that picture until the observer view closes.
let contacts = Infinity;
export function fitContacts(zoom=Infinity) {
  contacts=zoom;
  resizeViewport(cam.W,cam.H);
}
export function aerialRange() {
  if (!TER) return 460;
  if (M?.relief) return clamp(1.2*Math.max(TER.w,TER.h),36,460);
  // A metre smaller than two CSS pixels loses most of the detail of a
  // vehicle on phones well before the absolute (metres) ceiling.
  const focal=focalLength();
  const footprint=.56*Math.min(TER.w,TER.h)*focal/Math.max(cam.W,cam.H);
  return Math.max(36,Math.min(footprint,focal/2.15,460));
}
function zoomLimits() {
  const {W,H,field} = cam, f = focalLength();
  if (!TER || !(W>0 && H>0)) return;
  // The map is the overview. Limit aerial range in metres, including on
  // small maps and portrait screens, so a wheel gesture can't shrink the
  // entire terrain down to a small, low-contrast patch in the distance.
  // A command exercise needs the routes between both posts and HQ in view.
  const range = aerialRange();
  const overview=Math.min(.25,.8*Math.min(W,H)/Math.hypot(TER.w,TER.h));
  cam.minZoom = field ? Math.min(f/range,Math.max(contacts,overview)) : overview;
  cam.maxZoom = field ? Math.max(180,f/2.5) : M?.care?.length ? 140 : 60;
}
export function resizeViewport(w,h) {
  cam.W = w; cam.H = h;
  zoomLimits();
  if (cam.field && !cam.close) {
    cam.zoom = clamp(cam.zoom,cam.minZoom,cam.maxZoom);
    cam.zoomT = clamp(cam.zoomT || cam.zoom,cam.minZoom,cam.maxZoom);
  }
}

// Limit a high aerial pan by the projected field of interest. A tall
// screen can see almost up to the horizon. Trying to fit that far corner
// onto the map would swing the camera hundreds of metres off its subject.
// Bound the usual 44° vertical field, letting the extra view extend over
// the surrounding terrain. Never displace a tracked unit.
export function boundAerial() {
  if (!cam.field || cam.close || cam.shot || Number.isFinite(contacts) || cam.follow>=0 || cam.followVeh>=0) return;
  const f=focalLength(), d=f/cam.zoom;
  const weight=smooth(45,138,d)*smooth(.54,.92,cam.tilt);
  if (!weight) return;
  const sp=Math.sin(cam.tilt), cp=Math.cos(cam.tilt);
  const c=Math.cos(cam.yaw), s=Math.sin(cam.yaw);
  let x0=0,x1=0,y0=0,y1=0;
  const top=Math.min(cam.H/(2*f),1/2.48);
  for (const v of [-top,top]) {
    if (sp-v*cp<.12) return; // The horizon is in view.
    const scale=d/(sp-v*cp);
    for (const u of [-cam.W/(2*f),cam.W/(2*f)]) {
      const x=scale*(c*u*sp-s*v), y=scale*(s*u*sp+c*v);
      x0=Math.min(x0,x); x1=Math.max(x1,x);
      y0=Math.min(y0,y); y1=Math.max(y1,y);
    }
  }
  const fit=(at,lo,hi,size)=>{
    const left=2-lo, right=size-2-hi;
    return lerp(at,left<=right ? clamp(at,left,right) : (left+right)*.5,weight);
  };
  cam.tx=fit(cam.tx,x0,x1,TER.w);
  cam.ty=fit(cam.ty,y0,y1,TER.h);
}
function setProjection(field) {
  cam.field = field;
  cam.shot = null;
  cam.tilt = field ? aerialPitch : 0;
  cam.lift = 0;
  cam.approach = null;
  zoomLimits();
  cam.zoom = cam.zoomT = clamp(cam.zoom, cam.minZoom, cam.maxZoom);
  cam.anchor = null;
  TUNE.pitch = field ? aerialPitch : mapPitch;
}
function perspective() {
  const f = cam.focal = focalLength(), d = cam.distance = f / cam.zoom;
  // Zoom changes the footprint, independently of the look-down angle.
  // The same aerial framing works from a platoon to a whole valley.
  let pitch = clamp(cam.tilt, cam.close ? .01 : .31, Math.PI/2);
  const z = groundZ(cam.tx, cam.ty) + .94 + cam.lift;
  const E = cam.eye;
  for (let i = 0; i < 3; i++) {
    E[0] = cam.tx - camF[0] * Math.cos(pitch) * d;
    E[1] = cam.ty - camF[1] * Math.cos(pitch) * d;
    E[2] = z + Math.sin(pitch) * d;
    const minZ = groundZ(E[0],E[1]) + .58;
    if (E[2] >= minZ || i === 2) break;
    pitch = Math.asin(clamp((minZ - z) / d, 0, .99));
  }
  TUNE.pitch = pitch;
  const sp = Math.sin(pitch), cp = Math.cos(pitch);
  camU = [camF[0]*sp, camF[1]*sp, cp];
  camD = [camF[0]*cp, camF[1]*cp, -sp];
  const near = cam.near = Math.max(.105, d * .0015);
  const far = cam.far = Math.max(2400, 4*d);
  const kd = (far + near) / (far - near);
  for (let i = 0; i < 3; i++) {
    VP[4*i] = camR[i]*2*f/cam.W;
    VP[4*i+1] = camU[i]*2*f/cam.H;
    VP[4*i+2] = camD[i]*kd;
    VP[4*i+3] = camD[i];
  }
  for (let r = 0; r < 4; r++) VP[12+r] = -E[0]*VP[r] - E[1]*VP[r+4] - E[2]*VP[r+8];
  VP[14] -= 2*far*near/(far-near);
}
// The replay's sun (`meta.sun`, render/SCHEMA.md), when the scenario has one.
function replaySun() { const s = M?.meta?.sun; return s && Array.isArray(s.dir) && s.dir.length === 3 ? s : null; }
// Direction of the sun as [azimuth (map angle from +x, counter-clockwise), elevation], radians.
// A replay with a sun: as it stands at t (or at the start for older replays), on the map, its elevation kept within
// 5-85 degrees (a sun below the horizon still lights the shading; the light level dims it).
// Otherwise the opening view is lit from the left at the biome's elevation.
// With `meta.sun.jd0` (the place and the time) it moves with the clock (js/sun.js).
function sunAngles() {
  const s0 = replaySun();
  if (!s0 && M?.scenario==='brecourt' && cam.field) return [-1.03,.57];
  if (!s0) return [cam.yaw0 + Math.atan2(0.5, -0.86), BIO.sunEl * Math.PI / 180];
  const s = sunAt(s0, tNow) || s0;
  const el = (Number.isFinite(s.el_deg) ? s.el_deg : Math.asin(clamp(s.dir[2], -1, 1)) * 180 / Math.PI);
  return [Math.atan2(s.dir[1], s.dir[0]), clamp(el, 5, 85) * Math.PI / 180];
}
// A follow point lies on the terrain, while the camera plane is at the
// mean map elevation. Project the height difference along the current yaw.
function centerGround(x, y, ease = 1, px = cam.W/2, py = cam.H/2) {
  // Rewinding past a followed person's arrival must preserve the last valid view.
  if (!Number.isFinite(x) || !Number.isFinite(y)) return;
  const r = (cam.W/2 - px) / cam.zoom;
  const f = (cam.field ? 0 : (groundZ(x, y) - cam.tz) / Math.tan(mapPitch)) +
    (py - cam.H/2) / (cam.zoom * Math.max(.32, Math.sin(TUNE.pitch)));
  const c = Math.cos(cam.yaw), s = Math.sin(cam.yaw);
  cam.tx = lerp(cam.tx, x + c*r - s*f, ease);
  cam.ty = lerp(cam.ty, y + s*r + c*f, ease);
}

function updateCamera() {
  const a = cam.yaw;
  camR = [Math.cos(a), Math.sin(a), 0]; camF = [-Math.sin(a), Math.cos(a), 0];
  if (cam.field) perspective();
  else orthographic();
  const [az, el] = sunAngles(), ce = Math.cos(el);
  const hx = Math.cos(az), hy = Math.sin(az);
  sunDir = [hx * ce, hy * ce, Math.sin(el)];
  const cot = Math.min(2.2, ce / Math.sin(el));
  sunOff = [-hx * cot, -hy * cot];
}
function orthographic() {
  TUNE.pitch = mapPitch;
  const sp = Math.sin(mapPitch), cp = Math.cos(mapPitch);
  camU = [camF[0] * sp, camF[1] * sp, cp];
  camD = [camF[0]*cp, camF[1]*cp, -sp];
  const kx = 2 * cam.zoom / cam.W, ky = 2 * cam.zoom / cam.H, D = depthRange;
  const tR = cam.tx * camR[0] + cam.ty * camR[1], tF = cam.tx * camF[0] + cam.ty * camF[1];
  VP.set([camR[0] * kx, camF[0] * sp * ky, camF[0] * cp / D, 0,
          camR[1] * kx, camF[1] * sp * ky, camF[1] * cp / D, 0,
          0, cp * ky, -sp / D, 0,
          -tR * kx, (-tF * sp - cam.tz * cp) * ky, (-tF * cp + cam.tz * sp) / D, 1]);
}
function depth(x,y,z) {
  return VP[3]*x + VP[7]*y + VP[11]*z + VP[15];
}
function pixelsPerMetre(x,y,z) {
  return cam.field ? cam.focal / Math.max(.25,depth(x,y,z)) : cam.zoom;
}
function project(x, y, z) { // world → CSS px
  const cx = VP[0] * x + VP[4] * y + VP[8] * z + VP[12], cy = VP[1] * x + VP[5] * y + VP[9] * z + VP[13];
  const w = depth(x,y,z);
  if (w <= cam.near && cam.field) return [-1e6,-1e6];
  return [(cx * 0.5 / w + 0.5) * cam.W, (0.5 - cy * 0.5 / w) * cam.H];
}
function unproject(px, py) { // CSS px → ground point (iterated against terrain height)
  if (cam.field) {
    const [x,y,z] = cam.eye, u = (px-cam.W/2)/cam.focal, v = (cam.H/2-py)/cam.focal;
    const dx = camD[0]+u*camR[0]+v*camU[0], dy = camD[1]+u*camR[1]+v*camU[1], dz = camD[2]+v*camU[2];
    // March to the nearest crossing, then bisect. A ray above the horizon
    // gets a finite endpoint for the minimap footprint.
    const above = t => z + t*dz > groundZ(x + t*dx, y + t*dy);
    const end = Math.min(cam.far, Math.max(500, 3*cam.distance));
    let lo = 0, hi = cam.near;
    while (hi < end && above(hi)) { lo = hi; hi = Math.min(end, hi*1.18 + .25); }
    for (let j = 0; j < 14; j++) {
      const m = (lo+hi)*.5;
      if (above(m)) lo = m; else hi = m;
    }
    return [x+hi*dx, y+hi*dy];
  }
  const sx = (px - cam.W / 2) / cam.zoom, sy = -(py - cam.H / 2) / cam.zoom, sp = Math.sin(TUNE.pitch), cp = Math.cos(TUNE.pitch);
  let z = cam.tz, x = 0, y = 0;
  for (let it = 0; it < 4; it++) {
    const f = (sy - (z - cam.tz) * cp) / sp;
    x = cam.tx + camR[0] * sx + camF[0] * f; y = cam.ty + camR[1] * sx + camF[1] * f;
    z = groundZ(clamp(x, 0, TER.w), clamp(y, 0, TER.h));
  }
  return [x, y];
}

export { VP, cam, camD, camF, camR, camU, centerGround, depth, focalLength, pixelsPerMetre, project, replaySun, setProjection, sunAngles, sunDir, sunOff, unproject, updateCamera };
