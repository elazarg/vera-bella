// Live openings have positions at time zero, no future track. Frame the
// subject in screen space, reserving the top and bottom of the viewport
// for the HUD. Keys share the format of the replay camera in field-shot.
import { clamp } from './math.js';

const degrees=180/Math.PI;
function centroid(points) {
  let x=0, y=0;
  for (const [px,py] of points) { x+=px; y+=py; }
  return [x/points.length,y/points.length];
}

// A nearby screen edge can otherwise hide a whole company, particularly
// on a phone. Keep the subject in the central area even when looking into
// the map from an entry boundary.
function offset(view, point, aim, yaw, range) {
  const {width,height,focal,limit}=view, d=Math.min(range,limit);
  const c=Math.cos(yaw), s=Math.sin(yaw);
  const [x,y]=point, [a,b]=aim;
  const across=clamp((a-x)*c+(b-y)*s,-.24*width*d/focal,.24*width*d/focal);
  const forward=clamp((b-y)*c-(a-x)*s,-.14*height*d/focal,.14*height*d/focal);
  return [c*across-s*forward,s*across+c*forward];
}

export function formationKeys(view, subject, group, goal) {
  const {width,height,focal,limit}=view, [gx,gy]=goal, [x,y]=subject;
  const dir=Math.atan2(gy-y,gx-x);
  const yaw=dir-102/degrees, c=Math.cos(yaw), s=Math.sin(yaw);
  function frame(points) {
    const [cx,cy]=centroid(points);
    const radii=points.map(([px,py])=>{
      const dx=px-cx, dy=py-cy;
      return Math.max(Math.abs(c*dx+s*dy)/(.36*width),Math.abs(c*dy-s*dx)/(.225*height));
    }).sort((a,b)=>a-b);
    return [cx,cy,radii[Math.floor(.94*radii.length)]*focal+11];
  }
  let [cx,cy,extent]=frame(group.length ? group : [subject]);
  const cap=Math.min(155,limit);
  if (extent>cap) {
    // At a crossing or a flank attack, the mean of several detachments
    // can be an empty field. Follow the group of the actual anchor.
    const local=group.filter(([px,py])=>Math.hypot(x-px,y-py)<.48*cap);
    if (local.length) [cx,cy,extent]=frame(local);
  }
  const range=Math.min(cap,Math.max(54,extent));
  const lead=Math.min(.075*range,.23*Math.hypot(gx-x,gy-y));
  const aim=[cx+lead*Math.cos(dir),cy+lead*Math.sin(dir)];
  return [[0,range,yaw*degrees,64,...offset(view,subject,aim,yaw,range),0]];
}

// Select neighbours once, then update their fit from current poses. Tanks
// separate as they turn. Swapping to the nearest one each frame would whip
// the camera between columns.
export function columnFrame(view, subject, group, yaw, initial=0) {
  const [x,y]=subject, {width,height,focal,limit}=view;
  const c=Math.cos(yaw), s=Math.sin(yaw), cap=Math.min(limit,344);
  let left=0, right=0, front=0, back=0, end=initial;
  const ids=[];
  for (const [px,py,id] of group) {
    const dx=px-x, dy=py-y;
    const across=dx*c+dy*s, along=dy*c-dx*s;
    const l=Math.min(left,across), r=Math.max(right,across);
    const b=Math.min(back,along), a=Math.max(front,along);
    // The near end of the formation projects larger than the far end.
    // Reserve the upper and lower bands for the HUD.
    const span=Math.max((r-l)/(.59*width),(a-b)*Math.sin(64/degrees)/(.45*height));
    const range=focal*span+(a-b)*Math.cos(64/degrees)*.5+16;
    if (!initial && range>cap) continue;
    left=l; right=r; front=a; back=b;
    end=Math.max(end,range);
    ids.push(id);
    if (ids.length===2) break;
  }
  const d=Math.min(cap,Math.max(89,end));
  const ax=x+(c*(left+right)-s*(back+front))*.5;
  const ay=y+(s*(left+right)+c*(back+front))*.5;
  return {ids,key:[30,d,yaw*degrees,64,...offset(view,subject,[ax,ay],yaw,d),0]};
}

export function tankOpening(view, subject, group, goal) {
  const [x,y]=subject, [gx,gy]=goal;
  const dir=Math.atan2(gy-y,gx-x);
  const distance=([px,py])=>Math.hypot(px-x,py-y);
  const neighbours=group.filter(p=>distance(p)>0).sort((a,b)=>distance(a)-distance(b));
  const {ids,key}=columnFrame(view,subject,neighbours,dir-105/degrees);
  // Start on the deck and tracks of one tank, then rise over the column.
  const near=(time,d,turn,tilt)=>{
    const yaw=dir-(90+turn)/degrees;
    const aim=[x+.075*d*Math.cos(dir),y+.075*d*Math.sin(dir)];
    return [time,d,yaw*degrees,tilt,...offset(view,subject,aim,yaw,d),0];
  };
  return {ids,keys:[near(0,51,34,55),near(7,56,31,57),key]};
}
