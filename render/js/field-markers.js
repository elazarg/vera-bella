// The field shot keeps screen-sized symbols above people and vehicles.
// Picking uses the same projected bounds, including the actual posture.
import { cam, depth, pixelsPerMetre, project } from './camera.js';
import { showMarkers } from './state.js';
import { clamp } from './math.js';

const colors=['#c0e797','#ffab83','#90d4ff','#ffd177'];
export const people = new Map(), vehicles = new Map();
export function resetMarks() { people.clear(); vehicles.clear(); }
export function mark(group,id,side,x,y,z,height,radius,focused,down,nerve) {
  if(!cam.field) return;
  const centerZ=z+height*.5, d=depth(x,y,centerZ);
  if (d<=cam.near) return;
  const [px,py]=project(x,y,centerZ), scale=pixelsPerMetre(x,y,centerZ);
  const top=project(x,y,z+height)[1], bottom=project(x,y,z)[1];
  const rx=Math.max(9,radius*scale), ry=Math.max(10,Math.abs(bottom-top)*.56,rx*.35);
  if(px+rx<0 || px-rx>cam.W || top>cam.H+26 || bottom<0) return;
  // At high pitch a vehicle's roof projects over the middle of its
  // hull. Keep the helper clear of the vehicle as well as the roof.
  const footprint = group === vehicles ? radius*scale*Math.sin(cam.tilt) : 0;
  const my=top-clamp(scale*.09,10,18)-Math.min(56,footprint);
  group.set(id,{id,side,d,px,py,my,rx,ry,focused,down,nerve,vehicle:group===vehicles});
}
// Read the visible panels once per draw. They are positioned independently
// of the WebGL canvas and can change size on a seek or when a panel opens.
const panelIds=['brief','clockbox','tally','ticker','minimap','bar','duty','inspect','moments','keys','quality'];
let panels=[];
function panelBounds() {
  const boxes=[];
  for (const id of panelIds) {
    const node=document.getElementById(id);
    if (!node || node.hidden) continue;
    const box=node.getBoundingClientRect();
    if (box.width && box.height) boxes.push(box);
  }
  return boxes;
}
export function behindPanel(x,y,pad=0) {
  for (const b of panels) {
    if (x>=b.left-pad && x<=b.right+pad && y>=b.top-pad && y<=b.bottom+pad) return true;
  }
  return false;
}
export function pickMark(group,x,y){
  if (behindPanel(x,y) && !document.body.classList.contains('noui')) return -1;
  let nearest=-1,score=Infinity;
  for(const m of group.values()){
    const dx=x-m.px;
    const tag=m.drawn && Math.hypot(dx,y-m.my)<12;
    const distance=tag ? 0 : Math.hypot(dx/m.rx,(y-m.py)/m.ry);
    if(distance>1) continue;
    const weight=distance+.16*Math.log1p(m.d);
    if(weight<score) { nearest=m.id; score=weight; }
  }
  return nearest;
}
export function drawMarks(g) {
  panels=panelBounds();
  const used=new Map(), all=[...people.values(),...vehicles.values()];
  // In close order the ranks can be less than a pixel apart. Test
  // neighbouring cells too, so symbols cannot pile up at a cell edge.
  // Cull symbols only. Every body stays in the picking tables.
  const spacing=all.length>65 ? 40 : 24;
  all.sort((a,b)=>Number(b.focused)-Number(a.focused)||Number(b.vehicle)-Number(a.vehicle)||
    (all.length>65 ? a.id-b.id : a.d-b.d));
  g.save();
  g.lineJoin='round'; g.lineCap='round';
  next: for(const m of all) {
    m.drawn=false;
    if(!m.focused && (!showMarkers || m.down || m.d>Math.max(260,cam.distance*12))) continue;
    const x=Math.round(m.px), y=Math.round(m.my);
    if(x<0 || x>cam.W || y<5 || y>cam.H || behindPanel(x,y,m.focused ? 13 : 8)) continue;
    const cell=Math.floor(x/spacing)+Math.floor(y/spacing)*4096;
    if (!m.focused) for (let dy=-1;dy<=1;dy++) for(let dx=-1;dx<=1;dx++) {
      const bin=used.get(cell+dx+dy*4096);
      if (!bin) continue;
      for (const near of bin) {
        const gap=near.side===m.side && !m.vehicle ? spacing : 20;
        if ((x-near.px)**2+(y-near.my)**2<gap*gap) continue next;
      }
    }
    if (!used.has(cell)) used.set(cell,[]);
    used.get(cell).push(m);
    m.drawn=true;
    const compact=!m.focused && !m.vehicle && all.length>65;
    const radius=m.focused ? 8 : compact ? 3.8 : m.d<40 ? 6 : 4.5;
    const c=colors[m.side%colors.length];
    g.globalAlpha=m.focused ? 1 : clamp(1.04-m.d*.0027,.59,1);
    g.beginPath();
    if(m.vehicle) {
      g.moveTo(x-radius,y-4); g.lineTo(x+radius,y-4);
      g.lineTo(x+radius,y+3); g.lineTo(x-radius,y+3); g.closePath();
    } else if(m.side%2) {
      g.moveTo(x,y-radius); g.lineTo(x+radius,y); g.lineTo(x,y+radius); g.lineTo(x-radius,y); g.closePath();
    } else {
      g.moveTo(x-radius,y-3); g.lineTo(x,y+2); g.lineTo(x+radius,y-3);
    }
    g.strokeStyle='rgba(9,14,12,.88)'; g.lineWidth=compact ? 3.6 : 4.7; g.stroke();
    g.strokeStyle=c; g.lineWidth=compact ? 1.7 : 2.05; g.stroke();
    if(m.focused) {
      g.beginPath(); g.arc(x,y,12,0,Math.PI*2);
      g.lineWidth=3; g.strokeStyle='#141b17bd'; g.stroke();
      g.lineWidth=1.3; g.strokeStyle='#fff8d6'; g.stroke();
    }
    if(m.nerve){
      g.fillStyle='rgb('+m.nerve.map(n=>Math.round(n*255)).join(',')+')';
      g.beginPath(); g.arc(x+9,y-6,3.2,0,Math.PI*2);
      g.strokeStyle='#171813'; g.lineWidth=1.6; g.stroke(); g.fill();
    }
  }
  g.restore();
}
