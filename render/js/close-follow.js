// Third-person framing is a detour from the current aerial or map view.
// The replay owns all motion. Only the camera's aim and heading are filtered.
import { M, Selection, TER, playing, tNow } from './state.js';
import { BV } from './beliefs.js';
import { cam, focalLength, project, updateCamera } from './camera.js';
import { footDepth } from './decode.js';
import { clamp, lerp } from './math.js';
import { personAt, sampleAt } from './query.js';
import { groundZ } from './scene.js';
import { aboardAt, vehiclePose } from './vehicles.js';

export function cameraView() {
  const {tx,ty,yaw,yawTarget,rot,zoom,zoomT,field,tilt,lift,shot,follow,followVeh,close} = cam;
  return {tx,ty,yaw,yawTarget,rot,zoom,zoomT,field,tilt,lift,shot,follow,followVeh,close};
}

// A seated observer stays selected. Follow the hull, even as its turret scans.
function subject(i,k) {
  if (i >= 0) k = aboardAt(i,tNow)?.[2] ?? -1;
  if (k >= 0) {
    const p = vehiclePose(k,tNow);
    if (!p || !Number.isFinite(p[0]+p[1])) return;
    const {hull,turret} = M.platforms[k];
    const height = hull.clearance_m + hull.height_m + (turret?.height_m || 0);
    return {key:'v'+k, x:p[0], y:p[1], height:height*.57, heading:p[2], length:hull.length_m, moving:true};
  }
  if (i < 0) return;
  const st = personAt(M,i,...sampleAt(M,tNow),{});
  if (!Number.isFinite(st.x+st.y)) return;
  const dug = footDepth(st.x,st.y,st.posture,st.status >= 2);
  const h = st.status >= 2 || st.posture === 2 ? .31 : st.posture === 1 ? .69 : .95;
  return {key:'p'+i, x:st.x, y:st.y, height:h-dug, heading:st.f, dug, moving:st.speed > .3};
}
export function closeSubject() {
  if (Selection.veh >= 0) return [-1,Selection.veh];
  if (Selection.id >= 0) return [Selection.id,-1];
  if (BV.on) return;
  if (cam.followVeh >= 0 || cam.follow >= 0) return [cam.follow,cam.followVeh];
  // Panning releases the authored camera. Choose someone actually in frame.
  updateCamera();
  let nearest, distance = Infinity;
  function consider(i,k,x,y) {
    if (!(x >= 0 && x <= cam.W && y >= 0 && y <= cam.H)) return;
    const d = Math.hypot(x-cam.W/2,y-cam.H/2);
    if (d < distance) { nearest = [i,k]; distance = d; }
  }
  if (M.screen) {
    for (let i=0;i<M.np;i++) consider(i,-1,M.screen[i*3],M.screen[i*3+1]);
  } else {
    // A hand-written ?camera=close link can precede the first rendered frame.
    const sample = sampleAt(M,tNow), st = {};
    for (let i=0;i<M.np;i++) {
      personAt(M,i,...sample,st);
      if (Number.isFinite(st.x+st.y) && !aboardAt(i,tNow)) {
        consider(i,-1,...project(st.x,st.y,groundZ(st.x,st.y)+.94));
      }
    }
  }
  M.platforms?.forEach((v,k)=>{
    const p = vehiclePose(k,tNow);
    if (p) consider(-1,k,...project(p[0],p[1],groundZ(p[0],p[1])+1));
  });
  return nearest;
}

export function closeZoom(zoom) {
  const c = cam.close;
  return clamp(zoom,c.base*.25,Math.min(c.base*1.55,c.limit));
}

// Use the portion of the frame above the controls and beside the inspector.
// Recompute on resize and when a newly selected observer's panel opens.
function frameRect() {
  const box = id => document.getElementById(id).getBoundingClientRect();
  const panel = box('inspect'), side = panel.left > cam.W*.45;
  const w = side ? panel.left : cam.W;
  const bottom = (!side && panel.top) || box('bar').top || cam.H;
  const top = Math.min(box('hud').bottom,.48*bottom);
  return {w,top,h:Math.max(80,bottom-top)};
}

const angle = a => Math.atan2(Math.sin(a),Math.cos(a));
function trailingYaw(s) {
  const yaw = s.heading - Math.PI/2 + (s.length ? .48 : .25);
  // Favour a view into the playing area for units on an entry boundary.
  const margin = s.length ? 34 : 14;
  const dx = clamp(s.x,margin,TER.w-margin)-s.x;
  const dy = clamp(s.y,margin,TER.h-margin)-s.y;
  const weight = Math.min(1,Math.hypot(dx,dy)/margin);
  return yaw + weight*angle(Math.atan2(dy,dx)-Math.PI/2-yaw);
}

// Raise the eye when the sight line crosses a ridge, a parapet or a hedge.
// Test the horizontal trace against nearby recorded wall segments only.
function clearance(x,y,z,dx,dy) {
  let rise = 0;
  for (const f of [.25,.5,.75,1]) {
    const floor = groundZ(x+dx*f,y+dy*f) + (f===1 ? .82 : .15);
    rise = Math.max(rise,(floor-z)/f);
  }
  const left=Math.min(x,x+dx), right=Math.max(x,x+dx);
  const bottom=Math.min(y,y+dy), top=Math.max(y,y+dy);
  for (const w of TER.walls) {
    if (w.mat === 'Wire' || right < Math.min(w.ax,w.bx) || left > Math.max(w.ax,w.bx) ||
        top < Math.min(w.ay,w.by) || bottom > Math.max(w.ay,w.by)) continue;
    const a=w.bx-w.ax, b=w.by-w.ay, u=w.ax-x, v=w.ay-y, den=dx*b-dy*a;
    const f=(u*b-v*a)/den, t=(u*dy-v*dx)/den;
    if (f>0 && f<=1 && t>=0 && t<=1) {
      const top=groundZ(x+dx*f,y+dy*f)+w.hgt+.25;
      rise = Math.max(rise,(top-z)/Math.max(.08,f));
    }
  }
  return rise;
}

export function updateClose(dt) {
  const c = cam.close;
  if (cam.follow < 0 && cam.followVeh < 0) return false;
  if (BV.on) {
    if (Selection.id < 0 && Selection.veh < 0) {
      cam.follow = cam.followVeh = -1;
      return false;
    }
    cam.follow = Selection.veh < 0 ? Selection.id : -1;
    cam.followVeh = Selection.veh;
  }
  const s = subject(cam.follow,cam.followVeh);
  if (!s) return !!c.key; // A seek before arrival holds the last good pose.
  const cut = c.key !== s.key, seek = !playing && c.time !== tNow;
  const {w,h,top} = frameRect(), f = focalLength();
  const L = s.length, yaw = trailingYaw(s);
  if (cut || seek) {
    if (!c.manual) cam.yaw = cam.yawTarget = c.startYaw ?? yaw;
    c.startYaw = undefined;
    c.key = s.key;
    c.x=s.x; c.y=s.y; c.z=s.height;
  } else if (!c.manual && playing && s.moving) {
    // Ignore a stationary soldier looking around. Take the short way round
    // at +/- pi and bound angular speed even at accelerated playback.
    const turn = angle(yaw-cam.yaw);
    cam.yaw = cam.yawTarget = cam.yaw + clamp(turn*(1-Math.exp(-dt*2)), -dt*.9,dt*.9);
  }
  cam.rot = (cam.yaw-cam.yaw0)*2/Math.PI;
  c.time = tNow;
  const damping = playing ? 1-Math.exp(-dt*14) : 1;
  const lag = L ? .7 : .18;
  c.x = clamp(lerp(c.x,s.x,damping),s.x-lag,s.x+lag);
  c.y = clamp(lerp(c.y,s.y,damping),s.y-lag,s.y+lag);
  c.z = lerp(c.z,s.height,damping);
  const range = L ? Math.max(6,L*1.82, f/h*(2*s.height+3.6), f/w*L*1.45)
                  : Math.max(3.7,f/h*3.15,f/w*2.5);
  if (cut || c.base !== f/range) {
    const ratio = c.base ? cam.zoomT/c.base : c.scale || 1;
    c.base = f/range;
    c.limit = f/(L ? Math.max(3.8,L*1.05) : 2.6);
    cam.zoom = cam.zoomT = closeZoom(c.base*ratio);
  }

  // Offset the target in the camera's right/up plane. A ground offset would
  // send the subject behind the eye at a shallow pitch on a tall display.
  const d=f/cam.zoom, r=(cam.W*.5-w*(L ? .48 : .43))/cam.zoom;
  const u=(top+h*(L ? .495 : .56)-cam.H*.5)/cam.zoom;
  const a=Math.cos(cam.yaw), b=Math.sin(cam.yaw), z=groundZ(c.x,c.y)+c.z;
  const pitch = c.pitch ?? (L ? .18 : .12);
  const reach = d*Math.cos(pitch)-u*Math.sin(pitch);
  const rise = clearance(c.x,c.y,z,a*r+b*reach,b*r-a*reach);
  const floor = Math.atan2(rise,d) - Math.atan2(u,d);
  const target = clamp(Math.max(pitch,floor,s.dug ? .68 : 0),.01,1.3);
  // A replay can change posture and trench depth in a single sample. Ease
  // the vertical arc independently, leaving the hard eye floor to camera.js.
  const delta = (target-cam.tilt)*(1-Math.exp(-dt*8));
  cam.tilt = cut || !playing || c.manual ? target : cam.tilt+clamp(delta,-dt*.65,dt*1.25);
  const up = u*Math.sin(cam.tilt);
  cam.tx = c.x + a*r - b*up;
  cam.ty = c.y + b*r + a*up;
  cam.lift = z + u*Math.cos(cam.tilt)-groundZ(cam.tx,cam.ty)-.94;
  c.lastZoom = cam.zoom;
  return true;
}
