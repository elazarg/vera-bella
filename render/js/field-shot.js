// Optional camera direction on a gallery cue. Subjects always come from the
// replay. Each key holds seconds, range in metres, yaw and downward pitch in
// degrees, then east, north and vertical framing offsets in metres.
import { aerialRange, cam, focalLength } from './camera.js';
import { columnFrame, formationKeys, tankOpening } from './opening.js';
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
  // Frame the western approach, landing towers and central span on one
  // diagonal, then settle over the squad as it advances onto the bridge.
  if (M.scenario==='remagen-span' && M.persons[0]?.side===side && Number.isFinite(M.X[0])) {
    const narrow=cam.W<cam.H;
    return {field:{person:0,keys:[
      [0, 172, narrow?-75:-63, narrow?41:29, narrow?26:39, -2, 0],
      [9, 148, narrow?-75:-64, narrow?43:32, narrow?21:33, -2, 0],
      [34, 78, -75, 54, 14, 0, 0],
      [74, 62, -79, 62, 8, 0, 0],
    ]}};
  }
  // Look up the village road to the pine line. Follow a member of Zug 2
  // as the front moves off. Keep him in frame on a portrait screen.
  if (M.scenario==='lanzerath-farms' && M.persons[81]?.side===side && Number.isFinite(M.X[81])) {
    const narrow=cam.W<cam.H;
    return {field:{person:81,keys:[
      [0,  208, 63, narrow?34:27, narrow?-37:-59, narrow?-22:-45, 0],
      [9,  180, 65, narrow?38:32, narrow?-32:-46, narrow?-20:-32, 0],
      [28, 107, 72, 49, -18,-11, 0],
      [55,  87, 80, 60, -4,  0, 0],
      [98, 100, 84, 63, -9,  3, 0],
    ]}};
  }
  const dir = Math.atan2(gy-ay,gx-ax), ux = Math.cos(dir), uy = Math.sin(dir);
  const lead = Math.min(60,.15*Math.hypot(gx-ax,gy-ay));
  const group = [];
  const column = M.scenario==='eagle-troop-73-easting';
  let nearest = Infinity, subject;
  function consider(id,x,y) {
    if (!Number.isFinite(x) || !Number.isFinite(y)) return;
    if (frameGroup || column) group.push([x,y,id.vehicle]);
    const d = Math.hypot(x-ax-ux*lead,y-ay-uy*lead);
    if (d < nearest) { nearest=d; subject={id,x,y}; }
  }
  function findSubject(preferredSide) {
    const eligible = p => preferredSide == null || p.side===preferredSide;
    M.platforms?.forEach((v,i)=>{
      if (!eligible(v) || v.class !== 'tank') return;
      const p = vehiclePos(i,0);
      if (p) consider({vehicle:i},...p);
    });
    if (!subject) M.persons.forEach((p,i)=>{
      if (eligible(p)) consider({person:i},M.X[i],M.Y[i]);
    });
  }
  findSubject(side);
  // As in openingCenter, look at the people already on the field when
  // the entire attacking force is scheduled to enter later.
  if (!subject) findSubject();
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
  if (M.scenario==='lanzerath-real' || M.scenario==='lanzerath') {
    // The two terrains are mirrored. Keep the pine line and road
    // beyond the forward section, then settle over the movement.
    const axis=Math.atan2(gy-y,gx-x);
    const key=(t,d,turn,pitch,lead)=>[t,d,axis*180/Math.PI-90+turn,pitch,
      lead*Math.cos(axis),lead*Math.sin(axis),0];
    const sign=M.scenario==='lanzerath-real' ? 1 : -1;
    const narrow=cam.W<cam.H;
    const pitch=narrow ? 30 : 22, turn=sign*(narrow ? 7 : 23);
    return {field:{...id,keys:[
      key(0,207,turn,pitch,29),key(6,184,.9*turn,pitch,26),
      key(25,99,16*sign,52,12),key(67,78,22*sign,61,6),key(152,107,14*sign,64,9),
    ]}};
  }
  if (frameGroup || column) {
    const view=()=>({width:cam.W,height:cam.H,focal:focalLength(),limit:aerialRange()});
    if (id.vehicle===undefined) {
      return {field:{...id,keys:formationKeys(view(),[x,y],group,[gx,gy])}};
    }
    const {ids,keys}=tankOpening(view(),[x,y],group,[gx,gy]);
    const end=keys.at(-1);
    const frameColumn=ids.length ? (time,x,y)=>{
      const positions=ids.map(i=>vehiclePos(i,time)).filter(Boolean);
      return columnFrame(view(),[x,y],positions,end[2]*Math.PI/180,end[1]).key;
    } : null;
    return {field:{...id,keys,frameColumn}};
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
  let a=keys[i], b=keys[i+1] || a;
  if (cam.shot.frameColumn && b===keys.at(-1)) {
    b=cam.shot.frameColumn(time,x,y);
    if (i===keys.length-1) a=b;
  }
  const t = b[0] > a[0] ? smooth(a[0], b[0], time) : 0;
  const [,range,yaw,trim,dx,dy,lift] = a.map((v,j) => lerp(v,b[j],t));
  cam.lift = clamp(lift,-3,20);
  cam.yaw = cam.yawTarget = yaw*Math.PI/180;
  cam.rot = (cam.yaw-cam.yaw0)*2/Math.PI;
  cam.tilt = clamp(trim*Math.PI/180,.31,Math.PI/2);
  cam.zoom = cam.zoomT = clamp(focalLength()/range,cam.minZoom,cam.maxZoom);
  return [x+dx,y+dy];
}
