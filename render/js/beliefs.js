// The observer's own position and current seat are the sole links back to
// the physical world. Draw everyone else from observation records.
import { M, Selection, tNow } from './state.js';
import { clamp, fmtT } from './math.js';
import { PS, personAt, sampleAt } from './query.js';
import { cam, centerGround, fitContacts, depth, project, pixelsPerMetre, updateCamera } from './camera.js';
import { groundZ } from './scene.js';
import { aboardAt, vehicleState, vehiclePos, vehicleTask } from './vehicles.js';
import { alertAt, priorAt, backgroundAt, attentionAt, observations, picture, describe } from './observations.js';

export const BV = {on:false, focus:null, fit:false};
export function decodeBeliefs(model, d) {
  cache = null;
  model.bel = observations(d,model.np,model.events);
}
export const hasBeliefs = () => !!M?.bel;

// Selecting a vehicle uses its current commander. Selecting a crew member
// uses their own eyes and ears, including after leaving their vehicle.
function holder(i,k,t) {
  if (i >= 0 && M.persons[i]) return {h:i,vehicle:aboardAt(i,t)?.[2] ?? -1};
  const v = M.platforms?.[k];
  if (!v) return {h:-1,vehicle:-1};
  const slot = v.crew.findIndex(([role])=>role === 'commander');
  const h = vehicleTask(k,t)?.observer ?? v.gun?.detachment?.[0] ?? vehicleState(k,t).crew[slot] ?? -1;
  return {h,vehicle:k};
}

function marks(h,vehicle,t) {
  const b = M.bel;
  if (!b || !M.persons[h]) return [];
  const result = [];
  for (const m of picture(b,h,t).values()) {
    if (vehicle >= 0 && m.key === '2/'+vehicle) continue;
    result.push(describe(m,t,b.down[h]));
  }
  return result;
}

let cache, focusOwner;
export function beliefView() {
  // Missing observations give an empty picture. An active Belief view
  // must never silently turn into an unrestricted view.
  if (!BV.on) return null;
  const {id,veh} = Selection, book = M.bel;
  if (cache && cache.model === M && cache.book === book && cache.id === id &&
      cache.veh === veh && cache.t === tNow) return cache;
  const {h,vehicle:seat} = holder(id,veh,tNow), person = M.persons[h];
  const down = book?.down[h] ?? Infinity, frozen = down <= tNow;
  const time = Math.min(down,tNow);
  const vehicle = !person || frozen ? -1 : seat;
  const list = marks(h,vehicle,time);
  const alert = book && alertAt(book,h,time);
  const background = book && backgroundAt(book,h,time);
  const attention = book && person && attentionAt(book,h,tNow);
  const known = {friendly:0, hostile:0, unknown:0};
  for (const m of list) known[m.affiliation]++;
  // Once there is evidence, leave the field and inspector to that evidence.
  // Friendly positions alone say nothing about the expected opposition.
  const prior = book && person && !alert && !known.hostile && !known.unknown ?
    priorAt(book,h,time) : null;
  let pos = frozen ? book.stopped.get(h) : vehicle >= 0 ? vehiclePos(vehicle,time) : null;
  // An older recording might lack a stop position. Stay within the
  // samples for that moment and never substitute a later location.
  if (!pos && person && time>=M.T[0] && time<=M.T.at(-1)) {
    const st = personAt(M,h,...sampleAt(M,time),{...PS});
    if (Number.isFinite(st.x+st.y)) pos = [st.x,st.y];
  }
  // Use only orders adopted by this observer, and decisions already made.
  // Unsent scenario instructions and another seat's orders stay hidden.
  let latest,active,reason;
  const trace=M.traceBy?.[h] || [];
  for (const r of trace) {
    if (r.t > time) break;
    if (r.kind === 'adopt') latest=r;
    else if (r.kind === 'active') active=r;
    else if (r.kind === 'reason') reason=M.reasons[r.x];
  }
  // A briefing may include later phases. Only call an order active if
  // the controller has picked it and the observer has already received it.
  let current;
  if (active && active.x >= 0) {
    current=trace.findLast(r=>r.kind==='adopt' && r.t<=time && r.x===active.x);
  }
  const issued=current || latest;
  const order=issued?.text, orderAt=current ? active.t : issued?.t;
  const orderTitle=current ? 'Order in force' : 'Last order';
  const commanding = person && vehicle >= 0 && holder(-1,vehicle,tNow).h === h ?
    vehicleTask(vehicle,Math.min(tNow,down))?.why : null;
  const task = commanding || reason;
  const notice = !person ? 'No commander in this seat' :
    !book ? 'Observer data unavailable' :
    frozen ? 'Last picture at '+fmtT(down)+' · observation ended' :
    book.legacy ? 'Older recording · last saved marks only' :
    book.leadersOnly && !person.leader ? 'Friendly positions omitted from this recording' : '';
  if (focusOwner !== h || !list.some(m=>m.key===BV.focus)) BV.focus = null;
  focusOwner = h;
  cache = {model:M,book,t:tNow,id,veh,h,vehicle,person,list,known,pos,alert,background,attention,prior,order,orderTitle,orderAt,task,frozen,notice};
  return cache;
}

export function beliefRows(h,t) {
  if (!M.bel) return [];
  const list = marks(h,holder(h,-1,t).vehicle,t);
  let friendly=0, hostile=0, unknown=0, seen=0, heard=0, reports=0, old=0;
  for (const m of list) {
    if (m.affiliation === 'friendly') { friendly++; continue; }
    if (m.affiliation === 'hostile') hostile++; else unknown++;
    if (m.live) seen++;
    else if (m.source === 'sound') heard++;
    else if (m.source === 'report') reports++;
    else old++;
  }
  return [
    ['Friendly marks', M.bel.leadersOnly && !M.persons[h].leader ? 'Omitted in this recording' : String(friendly)],
    ['Other contacts',hostile+' hostile · '+unknown+' unknown'],
    ['Evidence',seen+' in sight · '+heard+' heard · '+reports+' reported · '+old+' last seen'],
  ];
}

// Fit only observation coordinates in the unobscured part of the window.
// Never look at an actor track to move a contact or predict where it went.
export function fitPicture(v, right, bottom) {
  BV.fit = false;
  const points = v.list.filter(m=>!BV.focus || m.key===BV.focus).map(m=>[m.x,m.y]);
  if (v.pos) points.push(v.pos);
  if (!points.length) return;
  const top = Math.min(120,bottom*.22);
  cam.follow = cam.followVeh = -1;
  cam.shot = cam.anchor = null;
  cam.lift = 0;
  if (cam.field) cam.tilt = Math.max(cam.tilt,1.26);
  const c=Math.cos(cam.yaw),s=Math.sin(cam.yaw);
  let x0=Infinity,y0=Infinity,x1=-Infinity,y1=-Infinity;
  for (const [x,y] of points) {
    const u=x*c+y*s,w=y*c-x*s;
    x0=Math.min(x0,u); x1=Math.max(x1,u); y0=Math.min(y0,w); y1=Math.max(y1,w);
  }
  const factor = cam.field ? .72 : .82;
  const fit=factor*Math.min(right/Math.max(1,x1-x0),(bottom-top)/Math.max(1,y1-y0));
  const cap=points.length < 2 ? cam.zoom : v.vehicle >= 0 ? 4 : 14;
  if (cam.field) fitContacts(Math.min(cap,fit));
  cam.zoomT = cam.zoom = clamp(Math.min(cap,fit),cam.minZoom,cam.maxZoom);
  updateCamera();
  centerGround(((x0+x1)*c-(y0+y1)*s)/2,((x0+x1)*s+(y0+y1)*c)/2,1,right/2,(bottom+top)/2);
}

// Use the same shape and colour key on the main canvas and the inset.
// An open outline is a past observation or a report. The dark backing
// keeps markers visible on pale sand, foliage and the tactical map.
const color = {friendly:'#9bdfcb',hostile:'#ffa580',unknown:'#ffe3a0'};
function symbol(g,m,x,y,r) {
  g.beginPath();
  if (m.vehicle) g.rect(x-r*1.12,y-r*.82,r*2.24,r*1.64);
  else if (m.affiliation === 'unknown' || m.report) {
    g.moveTo(x,y-r*1.26); g.lineTo(x+r*1.26,y); g.lineTo(x,y+r*1.26); g.lineTo(x-r*1.26,y); g.closePath();
  } else g.arc(x,y,r,0,Math.PI*2);
  g.lineWidth = r > 3 ? 4 : 2; g.strokeStyle = 'rgba(18,22,20,.86)'; g.stroke();
  g.fillStyle = m.live ? color[m.affiliation] : 'rgba(18,22,20,.75)'; g.fill();
  g.lineWidth = r > 3 ? 1.65 : 1; g.strokeStyle = color[m.affiliation]; g.stroke();
  if (m.down) {
    g.beginPath(); g.moveTo(x-r,y-r); g.lineTo(x+r,y+r); g.moveTo(x-r,y+r); g.lineTo(x+r,y-r);
    g.strokeStyle = m.live ? '#1d211e' : color[m.affiliation]; g.stroke();
  }
}

export function drawBeliefMinimap(g,v,X,Y) {
  g.save();
  for (const m of v.list) symbol(g,m,X(m.x),Y(m.y),1.7);
  if (v.pos) {
    const x=X(v.pos[0]),y=Y(v.pos[1]);
    g.fillStyle='#171d1c'; g.strokeStyle='#fff'; g.lineWidth=1.5;
    g.beginPath(); g.arc(x,y,3.7,0,7); g.fill(); g.stroke();
  }
  g.restore();
}

const projected = [];
export function focusMark(x,y) {
  if (!BV.on) return;
  let best=16;
  BV.focus=null;
  for (const p of projected) {
    const d = Math.hypot(p.x-x,p.y-y);
    if (d<best) { best=d; BV.focus=p.m.key; }
  }
}

export function markText(m) {
  const label = m.label + (m.down ? ' down' : '');
  const age = m.live ? '' : m.age < 1 ? ' just now' : ' '+(m.age < 60 ? m.age+'s' : fmtT(m.age))+' ago';
  return label+' · '+m.sourceText.toLowerCase()+age+(m.reportedID?' · identified by report':'');
}

// Project uncertainty into the ground plane. A ring crossing the
// camera's near plane needs to break at the horizon.
function errorRing(g,m,z,selected) {
  const radius = m.err * pixelsPerMetre(m.x,m.y,z);
  if (radius < 8 || (!selected && radius > cam.W*.36)) return;
  g.save(); g.strokeStyle=color[m.affiliation]; g.lineWidth=selected?1.6:1;
  g.globalAlpha *= selected ? .9 : .48;
  g.setLineDash(m.source==='report'?[5,4]:[2,4]);
  g.beginPath();
  let pen=false;
  for (let j=0;j<=48;j++) {
    const a=j*Math.PI/24, x=m.x+m.err*Math.cos(a), y=m.y+m.err*Math.sin(a);
    if (cam.field && depth(x,y,z) <= cam.near) { pen=false; continue; }
    const xy = project(x,y,z);
    if (pen) g.lineTo(...xy); else g.moveTo(...xy);
    pen=true;
  }
  g.stroke(); g.restore();
}

// An arc gives direction only. It always stays beside the observer,
// even when zoomed out. Project the two rays into the current camera.
function directionArc(g,pos,heading,expected=false) {
  const [x,y]=pos,z=groundZ(x,y)+.45;
  if (cam.close || (cam.field && depth(x,y,z)<=cam.near+1)) return;
  const [px,py]=project(x,y,z);
  const ray=a=>{
    const [u,v]=project(x+Math.cos(a),y+Math.sin(a),z);
    return Math.atan2(v-py,u-px);
  };
  // The wide, broken arc is a briefing or an assumption from orders.
  // Keep it in screen pixels so zoom never suggests a distance.
  const half=expected ? Math.PI/4 : Math.PI/16;
  const start=ray(heading+half), end=ray(heading-half);
  g.save(); g.lineCap='round';
  g.beginPath(); g.arc(px,py,expected ? 44 : 28,start,end);
  if (expected) {
    // Keep the observer's label legible where it crosses the arc.
    g.globalCompositeOperation='destination-over';
    g.setLineDash([5,7]);
    g.strokeStyle='#bddcff'; g.lineWidth=2; g.stroke();
    g.strokeStyle='#142435c9'; g.lineWidth=4.5; g.stroke();
  } else {
    g.strokeStyle='#261d16ce'; g.lineWidth=6; g.stroke();
    g.strokeStyle='#ffbe7a'; g.lineWidth=3.1; g.stroke();
  }
  g.restore();
}

export function drawBeliefOverlay(g,v) {
  projected.length=0;
  if (!v) return;
  g.save(); g.lineJoin='round';
  if (Number.isFinite(v.alert?.heading) && v.pos) directionArc(g,v.pos,v.alert.heading);
  else if (v.prior && v.pos) directionArc(g,v.pos,v.prior.heading,true);
  if (v.frozen && v.pos) {
    const [x,y]=v.pos, z=groundZ(x,y)+.5;
    if (!cam.field || depth(x,y,z)>cam.near) {
      const [px,py]=project(x,y,z);
      g.fillStyle='#1d2727'; g.strokeStyle='#fff'; g.lineWidth=1.8;
      g.beginPath(); g.arc(px,py,7,0,Math.PI*2); g.fill(); g.stroke();
      g.beginPath(); g.moveTo(px-3,py-3); g.lineTo(px+3,py+3);
      g.moveTo(px-3,py+3); g.lineTo(px+3,py-3); g.stroke();
    }
  }
  for (const m of v.list) {
    const z = groundZ(m.x,m.y)+.5;
    if (cam.field && depth(m.x,m.y,z) <= cam.near) continue;
    const [x,y] = project(m.x,m.y,z);
    if (!(x>=-10 && y>=-10 && x<=cam.W+10 && y<=cam.H+10)) continue;
    projected.push({x,y,m});
    if (v.list.length <= 25 || m.key===BV.focus) errorRing(g,m,z,m.key===BV.focus);
  }
  let focus;
  for (const p of projected) {
    const {x,y,m}=p;
    if (m.key === BV.focus) { focus=p; continue; }
    g.globalAlpha = m.live ? 1 : .45+.5*Math.exp(-m.age/70);
    symbol(g,m,x,y,m.affiliation==='friendly'?3:4.3);
  }
  if (focus) {
    const {m,x,y}=focus;
    g.globalAlpha=1; symbol(g,m,x,y,6);
    g.font='12px system-ui'; g.textAlign='center';
    const text=markText(m), w=Math.min(cam.W-16,g.measureText(text).width+18);
    const px=clamp(x,w/2+6,cam.W-w/2-6), py=y<42 ? y+18 : y-38;
    g.fillStyle='rgba(16,22,20,.9)'; g.fillRect(px-w/2,py,w,23);
    g.fillStyle=color[m.affiliation]; g.fillText(text,px,py+16,w-12);
  }
  g.restore();
}
