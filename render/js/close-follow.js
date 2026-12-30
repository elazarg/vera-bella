// Third-person framing is a detour from the current aerial or map view.
// The replay owns all motion. Only the camera's aim and heading are filtered.
import { M, Selection, TER, playing, tNow } from './state.js';
import { BV } from './beliefs.js';
import { cam, focalLength, project, updateCamera } from './camera.js';
import { rideAt } from './horses.js';
import { footDepth } from './decode.js';
import { clamp, lerp, smooth } from './math.js';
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
    return {key:'v'+k, x:p[0], y:p[1], height:height*.57, heading:p[2], length:hull.length_m, width:hull.width_m, moving:true};
  }
  if (i < 0) return;
  const st = personAt(M,i,...sampleAt(M,tNow),{});
  if (!Number.isFinite(st.x+st.y)) return;
  // Hold aim at saddle height. Following the rider's bob each stride
  // would transmit the horse's gait into the camera.
  const {horse} = rideAt(i,tNow,st);
  if (horse) return {key:'p'+i,x:st.x,y:st.y,height:horse.W+.06,heading:st.f,mounted:true,moving:st.speed>.3};
  const dug = footDepth(st.x,st.y,st.posture,st.status >= 2);
  const h = st.status >= 2 || st.posture === 2 ? .31 : st.posture === 1 ? .69 : .95;
  return {key:'p'+i, x:st.x, y:st.y, height:h-dug, heading:st.f, dug, moving:st.speed > .3};
}
export function closeSubject(px=cam.W/2,py=cam.H/2) {
  if (Selection.veh >= 0) return [-1,Selection.veh];
  if (Selection.id >= 0) return [Selection.id,-1];
  if (BV.on) return;
  if (cam.followVeh >= 0 || cam.follow >= 0) return [cam.follow,cam.followVeh];
  // Panning releases the authored camera. Choose someone actually in frame.
  updateCamera();
  let nearest, distance = Infinity;
  function consider(i,k,x,y) {
    if (!(x >= 0 && x <= cam.W && y >= 0 && y <= cam.H)) return;
    const d = Math.hypot(x-px,y-py);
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
  return clamp(zoom,c.glide ? cam.minZoom : c.base*.25,Math.min(c.base*1.55,c.limit));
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

// An opening shot often looks several metres ahead of a moving subject.
// A centred zoom keeps that person in the frame. A gesture elsewhere
// releases the shot and stays anchored on the chosen patch of ground.
export function zoomOnShot(point) {
  if (!cam.shot || (point && Math.hypot(point[0]-cam.W/2,point[1]-cam.H/2)>.12*Math.min(cam.W,cam.H))) return false;
  if (cam.shot.lead) return true;
  const s=subject(cam.follow,cam.followVeh);
  if (!s) return false;
  cam.shot={...cam.shot,lead:[cam.tx-s.x,cam.ty-s.y,cam.zoom]};
  return true;
}

// The last part of a user zoom is a continuous descent. Use a ratio of
// the subject's framing distance so a tank gets a longer approach, and
// so portrait screens and high-DPI displays get the same camera move.
const edge = .265;
const vehiclePitch=.18, vehicleY=.46;
function framing(s, f, w, h, top) {
  const L=s.length;
  if (s.mounted) return {base:f/Math.max(5.4,f/h*4.1,f/w*3.5),limit:f/Math.max(3.6,f/h*2.9)};
  if (!L) return {base:f/Math.max(3.7,f/h*3.15,f/w*2.5),limit:f/2.6};
  // Project the nearest bottom corner of the hull. A long horizontal
  // field of view can put the tracks under the timeline even when the
  // cab fits. Reserve room down to the ground, including during turns.
  const radius=Math.hypot(L,s.width)*.5;
  const c=Math.cos(vehiclePitch), sn=Math.sin(vehiclePitch);
  const drop=sn*radius+c*s.height, near=c*radius-sn*s.height;
  const pad=Math.min(24,.055*h);
  const lower=top+h-pad-cam.H*.5;
  const floor=(f*drop+lower*near)/((1-vehicleY)*h-pad);
  const limit=Math.max(3.8,L*1.05,floor);
  const range=Math.max(6,L*1.82,f/h*(2*s.height+3.6),f/w*L*1.45,limit*1.08);
  return {base:f/range,limit:f/limit};
}

export function readDescent(text) {
  const values=text?.split(',').map(Number);
  if (!values || values.length!==7 || !values.every(Number.isFinite)) return;
  const [dx,dy,lift,yaw,tilt,nearYaw,tiltAt]=values;
  if (Math.abs(dx)>150 || Math.abs(dy)>150 || Math.abs(lift)>30 ||
      Math.abs(yaw)>1e5 || Math.abs(nearYaw-yaw)>Math.PI ||
      tilt<.31 || tilt>Math.PI/2 || tiltAt<=0 || tiltAt>1) return;
  return {dx,dy,lift,yaw,tilt,nearYaw,tiltAt};
}

export function tryDescent() {
  const point = cam.approach;
  if (!point || cam.close || !cam.field) return false;
  if (cam.zoom===cam.zoomT) cam.approach=null;
  const f=focalLength();
  if (f/cam.zoom>95) return false;
  const pair=closeSubject(...point);
  if (!pair) return false;
  const s=subject(...pair);
  if (!s) return false;
  const {w,h,top}=frameRect(), {base,limit}=framing(s,f,w,h,top);
  if (cam.zoom < base*edge || cam.zoomT <= base*edge) return false;
  updateCamera();
  const [x,y]=project(s.x,s.y,groundZ(s.x,s.y)+s.height);
  const targeted = pair[0]>=0 ? pair[0]===cam.follow || pair[0]===Selection.id
                              : pair[1]===cam.followVeh || pair[1]===Selection.veh;
  // A zoom into empty ground should never jump to a distant unit or
  // disclose one outside the selected observer's picture.
  if (x<0 || y<0 || x>cam.W || y>cam.H) return false;
  if (!targeted && Math.hypot(x-point[0],y-point[1]) > .38*Math.min(cam.W,cam.H)) return false;
  const back=cameraView();
  back.zoom=back.zoomT=base*edge;
  const glide={dx:cam.tx-s.x,dy:cam.ty-s.y,lift:cam.lift,yaw:cam.yaw,tilt:cam.tilt,tiltAt:1,
    // Never swing all the way round a stationary subject on a zoom.
    nearYaw:cam.yaw+clamp(angle(trailingYaw(s)-cam.yaw),-1.18,1.18)};
  cam.close={back,base,limit,glide};
  [cam.follow,cam.followVeh]=pair;
  cam.approach=cam.anchor=cam.shot=null;
  cam.zoomT=closeZoom(cam.zoomT);
  cam.zoom=closeZoom(cam.zoom);
  return true;
}

// At the end of the return arc the pose is already aerial. Keep the
// remaining wheel or pinch distance and release the temporary follow.
export function finishAscent() {
  const c=cam.close;
  if (!c?.glide || cam.zoomT>c.base*edge || cam.zoom>c.base*edge) return false;
  cam.close=null;
  cam.follow=c.back.shot?.lead && c.back.follow!==Selection.id ? -1 : c.back.follow;
  cam.followVeh=c.back.shot?.lead && c.back.followVeh!==Selection.veh ? -1 : c.back.followVeh;
  cam.lift=c.glide.lift;
  return true;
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

// Keep the view over the rank behind the subject. Widen the strip near
// the eye, where even a shoulder beside the sight line can fill the frame.
// Work on the current samples, independent of the previously drawn frame.
function rankPitch(x,y,z,a,b,r,reach) {
  if (BV.on || reach<=0) return 0;
  const [i0,i1,t]=sampleAt(M,tNow), k0=i0*M.np, k1=i1*M.np;
  const st={};
  let pitch=0;
  for (let i=0;i<M.np;i++) {
    if (i===cam.follow) continue;
    const dx=lerp(M.X[k0+i],M.X[k1+i],t)-x;
    const dy=lerp(M.Y[k0+i],M.Y[k1+i],t)-y;
    const along=b*dx-a*dy;
    if (!(along>0 && along<reach+2.4)) continue;
    const at=clamp(along/reach,0,1);
    const side=Math.abs(a*dx+b*dy-r*at);
    if (side>1.65 || aboardAt(i,tNow)) continue;
    personAt(M,i,i0,i1,t,st);
    const {horse}=rideAt(i,tNow,st);
    const width=(horse ? .55 : .32)+.38*at;
    const near=horse ? 1.25 : .35;
    const weight=smooth(width+.65,width,side)*smooth(0,.55,along)*
      smooth(reach+near+1,reach+near,along);
    if (!weight) continue;
    const down=st.status>=2;
    const head=horse ? horse.W+1.05 : (down || st.posture===2 ? .52 : st.posture===1 ? 1.34 : 1.94)
      -footDepth(st.x,st.y,st.posture,down);
    const rise=groundZ(st.x,st.y)+head+.17-z;
    // A shoulder one file away can obscure the waist. Allow that
    // overlap instead of pitching back up to an overhead view.
    if (rise>0) pitch=Math.max(pitch,weight*Math.atan2(rise,Math.max(1.8,along-.3)));
  }
  return pitch;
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
  const {base,limit}=framing(s,f,w,h,top);
  if (cut || c.base !== base || c.limit !== limit) {
    const current=c.base ? cam.zoom/c.base : c.scale || 1;
    const requested=c.base ? cam.zoomT/c.base : current;
    c.base=base;
    c.limit=limit;
    cam.zoom=closeZoom(base*current);
    cam.zoomT=closeZoom(base*requested);
  }
  const g=c.glide;
  const blend=g ? smooth(Math.log(edge),0,Math.log(cam.zoom/c.base)) : 1;
  if (cut || seek) {
    if (!c.manual && !g) cam.yaw = cam.yawTarget = c.startYaw ?? yaw;
    c.startYaw = undefined;
    c.key = s.key;
    c.x=s.x; c.y=s.y; c.z=s.height;
  } else if (!c.manual && playing && s.moving) {
    // Ignore a stationary soldier looking around. Take the short way round
    // at +/- pi and bound angular speed even at accelerated playback.
    const turn = angle(yaw-(g ? g.nearYaw : cam.yaw));
    const delta = clamp(turn*(1-Math.exp(-dt*2)), -dt*.9,dt*.9);
    if (g) g.nearYaw+=delta;
    else cam.yaw = cam.yawTarget = cam.yaw + delta;
  }
  if (g && !c.manual) {
    // Keep the total arc short even after following a vehicle through turns.
    g.yaw=g.nearYaw-clamp(g.nearYaw-g.yaw,-1.45,1.45);
    cam.yaw=cam.yawTarget=lerp(g.yaw,g.nearYaw,blend);
  }
  cam.rot = (cam.yaw-cam.yaw0)*2/Math.PI;
  c.time = tNow;
  const damping = playing ? 1-Math.exp(-dt*14) : 1;
  const lag = L ? .7 : .18;
  c.x = clamp(lerp(c.x,s.x,damping),s.x-lag,s.x+lag);
  c.y = clamp(lerp(c.y,s.y,damping),s.y-lag,s.y+lag);
  c.z = lerp(c.z,s.height,damping);

  // Offset the target in the camera's right/up plane. A ground offset would
  // send the subject behind the eye at a shallow pitch on a tall display.
  const d=f/cam.zoom, r=(cam.W*.5-w*(L ? .48 : .43))/cam.zoom;
  const u=(top+h*(L ? vehicleY : .56)-cam.H*.5)/cam.zoom;
  const a=Math.cos(cam.yaw), b=Math.sin(cam.yaw), z=groundZ(c.x,c.y)+c.z;
  const pitch = c.pitch ?? (L ? vehiclePitch : .12);
  const reach = d*Math.cos(pitch)-u*Math.sin(pitch);
  const rise = clearance(c.x,c.y,z,a*r+b*reach,b*r-a*reach);
  const peers = L ? 0 : rankPitch(c.x,c.y,z,a,b,r,reach);
  const floor = Math.max(Math.atan2(rise,d),peers) - Math.atan2(u,d);
  const closePitch = clamp(Math.max(pitch,floor,s.dug ? .68 : 0),.01,1.3);
  if (g) g.blend=blend;
  const target = g ? lerp(g.tilt,closePitch,Math.min(1,blend/g.tiltAt)) : closePitch;
  // A replay can change posture and trench depth in a single sample. Ease
  // the vertical arc independently, leaving the hard eye floor to camera.js.
  const delta = (target-cam.tilt)*(1-Math.exp(-dt*8));
  cam.tilt = cut || !playing || c.manual || (g && blend<1) ? target : cam.tilt+clamp(delta,-dt*.65,dt*1.25);
  const up = u*Math.sin(cam.tilt);
  cam.tx = c.x + a*r - b*up;
  cam.ty = c.y + b*r + a*up;
  cam.lift = z + u*Math.cos(cam.tilt)-groundZ(cam.tx,cam.ty)-.94;
  if (g && blend<1) {
    cam.tx=lerp(c.x+g.dx,cam.tx,blend);
    cam.ty=lerp(c.y+g.dy,cam.ty,blend);
    cam.lift=lerp(g.lift,cam.lift,blend);
  }
  c.lastZoom = cam.zoom;
  return true;
}
