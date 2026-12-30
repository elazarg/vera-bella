// Optional camera direction on a gallery cue. Subjects always come from the
// replay. Each key holds seconds, range in metres, yaw and downward pitch in
// degrees, then east, north and vertical framing offsets in metres.
import { cam, focalLength } from './camera.js';
import { M } from './state.js';
import { clamp, lerp, smooth } from './math.js';

// A new simulation has no authored cues or future path. Put a real member
// of the approaching force in frame. Its average can lie in empty ground
// between companies, so use the closest actual position to the approach.
export function liveOpening([ax, ay], [gx, gy], vehiclePos, frameGroup=false) {
  const side = M.meta.attacker ?? 0;
  // Brécourt starts with two widely separated groups. Follow a rifleman
  // in the assault group, keeping space ahead as he rounds the hedge.
  // Only the framing is keyed. The soldier moves according to this run.
  if (M.scenario==='brecourt' && M.persons[8]?.side===side && Number.isFinite(M.X[8])) {
    return {field:{person:8,keys:[
      [0, 48, -26, 61, 3, 1, -.5],
      [18, 56, -20, 63, 5, 5, -.6],
      [65, 60, -16, 64, 6, 7, -.7],
      [94, 54, -15, 61, 6, 1, -.72],
      [135, 63, -12, 63, 5, .6, -.6],
      [230, 82, -14, 66, 7, .5, -.5],
    ]}};
  }
  const dir = Math.atan2(gy-ay,gx-ax), ux = Math.cos(dir), uy = Math.sin(dir);
  const lead = Math.min(60,.15*Math.hypot(gx-ax,gy-ay));
  const group = [];
  let nearest = Infinity, subject;
  function consider(id,x,y) {
    if (!Number.isFinite(x) || !Number.isFinite(y)) return;
    if (frameGroup) group.push([x,y]);
    const d = Math.hypot(x-ax-ux*lead,y-ay-uy*lead);
    if (d < nearest) { nearest=d; subject={id,x,y}; }
  }
  M.platforms?.forEach((v,i)=>{
    if (v.side !== side || v.class !== 'tank') return;
    const p = vehiclePos(i,0);
    if (p) consider({vehicle:i},...p);
  });
  if (!subject) M.persons.forEach((p,i)=>{
    if (p.side===side) consider({person:i},M.X[i],M.Y[i]);
  });
  if (!subject) return null;
  const {id,x,y} = subject;
  // On the canal approach a 90 m crop holds one isolated tank. Frame
  // several neighbours and their dust against the land ahead. The tracked
  // tank and its path remain specific to this run and to the force variant.
  if (id.vehicle !== undefined && (M.scenario==='el-firdan' || M.scenario==='el-firdan-no-missiles')) {
    const yaw=dir*180/Math.PI-118;
    return {field:{...id,keys:[
      [0, 340, yaw, 67, 14*ux, 14*uy, 0],
      [43, 256, yaw+9, 59, 7*ux, 7*uy, 0],
      [104, 320, yaw+14, 64, 11*ux, 11*uy, 0]
    ]}};
  }
  if (frameGroup) {
    // Measure frontage in the initial camera plane. Leave room for the
    // controls and exclude distant stragglers from the fit. Keep the
    // nearest actual individual as the anchor for a later descent.
    const armour = id.vehicle !== undefined;
    const yaw = dir - 102*Math.PI/180, c = Math.cos(yaw), s = Math.sin(yaw);
    const radii = group.map(([px,py])=>{
      const dx = px-ax, dy = py-ay;
      return Math.max(Math.abs(c*dx+s*dy)/(.36*cam.W),Math.abs(c*dy-s*dx)/(.225*cam.H));
    }).sort((a,b)=>a-b);
    const extent = radii[Math.floor(.94*radii.length)]*focalLength();
    const range = armour ? clamp(extent+24,104,290) : clamp(extent+11,54,155);
    const aim = (p,a,u,span) => {
      const lead = Math.min(.08*range,.23*Math.hypot(gx-ax,gy-ay));
      const pad = Math.min(.32*range,.5*span);
      return clamp(clamp(a+lead*u,pad,span-pad)-p,-.28*range,.28*range);
    };
    return {field:{...id,keys:[[0,range,yaw*180/Math.PI,64,aim(x,ax,ux,M.ter.w),aim(y,ay,uy,M.ter.h),0]]}};
  }
  const range = id.vehicle !== undefined ? 91 : M.np>350 ? 103 : M.np>40 ? 66 : 49;
  // Leave space ahead of the subject and favour the inside of the map.
  const aim = (s,u,span) => {
    const pad = Math.min(.43*range, span/2);
    return clamp(clamp(s+.10*range*u,pad,span-pad)-s,-.2*range,.2*range);
  };
  return {field:{...id,keys:[[0,range,dir*180/Math.PI-110,64,aim(x,ux,M.ter.w),aim(y,uy,M.ter.h),0]]}};
}

export function startShot(cue) {
  const shot = cue?.field;
  if (!shot || !Array.isArray(shot.keys) || !shot.keys.length) return false;
  const person = Number.isInteger(shot.person) && shot.person >= 0 && shot.person < M.np;
  const vehicle = Number.isInteger(shot.vehicle) && !!M.platforms?.[shot.vehicle];
  if (person === vehicle || !shot.keys.every((k,i) =>
    Array.isArray(k) && k.length === 7 && k.every(Number.isFinite) &&
    k[1] > 0 && (!i || k[0] > shot.keys[i-1][0]))) return false;
  cam.shot = shot;
  cam.follow = person ? shot.person : -1;
  cam.followVeh = vehicle ? shot.vehicle : -1;
  return true;
}

export function shotFocus(time, x, y) {
  if (!cam.shot) return [x,y];
  if (cam.shot.lead) {
    const [dx,dy,scale]=cam.shot.lead;
    const decay=(scale/cam.zoom)**1.4;
    return [x+dx*decay,y+dy*decay];
  }
  const keys = cam.shot.keys;
  let i = 0;
  while (i < keys.length-1 && time >= keys[i+1][0]) i++;
  const a = keys[i], b = keys[Math.min(i+1, keys.length-1)];
  const t = b[0] > a[0] ? smooth(a[0], b[0], time) : 0;
  const [,range,yaw,trim,dx,dy,lift] = a.map((v,j) => lerp(v,b[j],t));
  cam.lift = clamp(lift,-3,20);
  cam.yaw = cam.yawTarget = yaw*Math.PI/180;
  cam.rot = (cam.yaw-cam.yaw0)*2/Math.PI;
  cam.tilt = clamp(trim*Math.PI/180,.31,Math.PI/2);
  cam.zoom = cam.zoomT = clamp(focalLength()/range,cam.minZoom,cam.maxZoom);
  return [x+dx,y+dy];
}
