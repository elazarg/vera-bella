import { h2 } from './math.js';

// outline_walls exports the masonry between doors and windows as separate
// segments. Replay coordinates are rounded to decimetres, so the orientation
// of a short pier can be several degrees off. Fit a line *between corners*
// and measure offsets from that line, independently of the map origin.
function side(a,b,walls) {
  const dx=b.x-a.x, dy=b.y-a.y, length=Math.hypot(dx,dy);
  if (length<5 || length>40) return;
  const ux=dx/length, uy=dy/length, spans=[];
  const along=(x,y)=>(x-a.x)*ux+(y-a.y)*uy;
  const off=(x,y)=>Math.abs((x-a.x)*uy-(y-a.y)*ux);
  for (const w of walls) {
    if (off(w.ax,w.ay)>.15 || off(w.bx,w.by)>.15) continue;
    const x=along(w.ax,w.ay), y=along(w.bx,w.by);
    const lo=Math.min(x,y), hi=Math.max(x,y);
    if (lo>=-.01 && hi<=length+.01 && hi-lo>.05) spans.push({lo,hi,w});
  }
  spans.sort((x,y)=>x.lo-y.lo);
  if (!spans.length || spans[0].lo>.01 || spans.at(-1).hi<length-.01) return;
  for (let i=1;i<spans.length;i++) {
    const gap=spans[i].lo-spans[i-1].hi;
    if (gap<-.01 || gap>2.5) return;
  }
  return {a,b,ux,uy,length,spans};
}

// Require four unambiguous sides of a single masonry building. Courtyards,
// rows of adjoining buildings and open frontages stay with the old inference.
export function farmOutlines(walls,maxHeight=7) {
  const groups=new Map(), houses=[];
  for (const w of walls) {
    if (w.hgt<3 || w.hgt>maxHeight || (w.mat!=='Stone' && w.mat!=='Brick')) continue;
    const key=[w.hgt,w.th,w.mat].join('/');
    if (!groups.has(key)) groups.set(key,[]);
    groups.get(key).push(w);
  }
  for (const group of groups.values()) {
    const nodes=new Map();
    function endpoint(x,y) {
      const key=x+','+y;
      if (!nodes.has(key)) nodes.set(key,{x,y,ends:0,links:new Map()});
      nodes.get(key).ends++;
    }
    for (const w of group) { endpoint(w.ax,w.ay); endpoint(w.bx,w.by); }
    const corners=[...nodes.values()].filter(p=>p.ends===2);
    for (let i=0;i<corners.length;i++) for (let j=0;j<i;j++) {
      const a=corners[j], b=corners[i], edge=side(a,b,group);
      if (edge) { a.links.set(b,edge); b.links.set(a,edge); }
    }
    const used=new Set();
    for (const a of corners) {
      if (a.links.size!==2 || used.has(a)) continue;
      let [b,d]=a.links.keys();
      if (a.links.get(b).length<a.links.get(d).length) [b,d]=[d,b];
      if (b.links.size!==2 || d.links.size!==2) continue;
      const c=[...b.links.keys()].find(p=>p!==a);
      if (c.links.size!==2 || !d.links.has(c)) continue;
      const ring=[a.links.get(b),b.links.get(c),c.links.get(d),d.links.get(a)];
      if (ring[3].length>16 || ring.some((e,i)=>{
        const n=ring[(i+1)%4];
        return Math.abs(e.ux*n.ux+e.uy*n.uy)>.035 || Math.abs(e.length-ring[(i+2)%4].length)>.21;
      })) continue;
      for (const p of [a,b,c,d]) used.add(p);
      const dx=b.x-a.x+c.x-d.x, dy=b.y-a.y+c.y-d.y, l=Math.hypot(dx,dy);
      const ux=dx/l, uy=dy/l, nx=-uy, ny=ux;
      const x=(a.x+b.x+c.x+d.x)/4, y=(a.y+b.y+c.y+d.y)/4;
      const mid=x*ux+y*uy, width=l/2, depth=(ring[1].length+ring[3].length)/2;
      const {hgt,mat,th}=group[0];
      houses.push({ux,uy,nx,ny,o:x*nx+y*ny-depth/2,s0:mid-width/2,s1:mid+width/2,
        side:1,depth,hgt,mat,th,ring});
    }
  }
  return houses;
}

// Cull only decorative vegetation. The terrain rasters and walls also
// supply the observer's picture, and must stay exactly as recorded.
export function treeExclusion(houses) {
  if (!houses.length) return null;
  return (x,y,radius=0)=>houses.some(h=>{
    const s=x*h.ux+y*h.uy, d=x*h.nx+y*h.ny-h.o;
    return s>h.s0-radius && s<h.s1+radius && d>-radius && d<h.depth+radius;
  });
}

// The wall mesh already supplies all four sides, including the window sills.
// Finish just the lintels and masonry between the sloping wall caps and a
// level ridge. Each course sits inside the thickness of the recorded wall.
export function finishFarm(f,groundZ,quad,stone) {
  const seed=Math.round(f.s0*3+f.o*7);
  const rise=Math.min(f.depth*(.33+.08*h2(seed,2)),1.16*f.hgt);
  const slope=2*rise/f.depth, mid=f.o+f.depth/2;
  const cx=(f.s0+f.s1)/2*f.ux+mid*f.nx, cy=(f.s0+f.s1)/2*f.uy+mid*f.ny;
  const brick=f.mat==='Brick', colour=brick ? [150,84,62] : stone, material=brick ? 11 : 10;
  let top=-Infinity;
  // Sample the same subdivisions as the walls in scene.js, including
  // crests partway along a long face without openings.
  const strips=[];
  for (const e of f.ring) {
    const {a,ux,uy}=e;
    const outward=Math.sign((a.x-cx)*uy-(a.y-cy)*ux);
    const normal=[uy*outward,-ux*outward,0];
    // Bring the courses forward over the wall caps. Extend only at the
    // corners so the two faces overlap by a centimetre without daylight.
    const inset=.31*f.th, lap=inset+.01;
    const point=(s,z,o=inset)=>[a.x+s*ux+o*normal[0],a.y+s*uy+o*normal[1],z];
    const height=s=>groundZ(a.x+s*ux,a.y+s*uy);
    let end=0;
    for (const {lo,hi,w} of e.spans) {
      if (lo-end>.05) {
        const lintel=height((lo+end)/2)+2.24, t=f.th*.5+.015;
        strips.push({normal,point,l:end,r:lo,z0:lintel,z1:lintel});
        // A timber header rests on both piers. Leave every opening clear.
        const l=end-.14, r=lo+.14, z=lintel+.16, timber=[103,85,65];
        quad([point(l,lintel,t),point(r,lintel,t),point(r,lintel,-t),point(l,lintel,-t)],
          [0,0,-1],timber,[[0,l,3],[0,r,3],[f.th,r,3],[f.th,l,3]]);
        quad([point(l,lintel,t),point(r,lintel,t),point(r,z,t),point(l,z,t)],
          normal,timber,[[0,l,3],[0,r,3],[.16,r,3],[.16,l,3]]);
        quad([point(l,z,t),point(r,z,t),point(r,z,0),point(l,z,0)],
          [0,0,1],timber,[[0,l,3],[0,r,3],[t,r,3],[t,l,3]]);
      }
      const count=Math.ceil(Math.hypot(w.ax-w.bx,w.ay-w.by)/3);
      for (let i=0;i<count;i++) {
        const l=lo+(hi-lo)*i/count, r=lo+(hi-lo)*(i+1)/count;
        const z0=height(l)+f.hgt, z1=height(r)+f.hgt;
        top=Math.max(top,z0,z1);
        strips.push({normal,point,l:l<.01 ? l-lap : l,r:r>e.length-.01 ? r+lap : r,z0:z0-.06,z1:z1-.06});
      }
      end=hi;
    }
  }
  const zE=top+(.5*f.th+.11)*slope+.04, zR=zE+rise;
  for (const {normal,point,l,r,z0,z1} of strips) {
    const across=([x,y])=>x*f.nx+y*f.ny-mid;
    const a=across(point(l)), b=across(point(r));
    function band(s0,s1,h0,h1,v0,v1) {
      // UV above the window storeys keeps an upper window from being
      // painted across the seam between the masonry and the roof.
      const uv=[[s0,6,material],[s1,6,material],[s1,7,material],[s0,7,material]];
      quad([point(s0,h0),point(s1,h1),point(s1,zR-slope*Math.abs(v1)),
        point(s0,zR-slope*Math.abs(v0))],normal,colour,uv);
    }
    if (a*b<0) { // exact gable peak, even when it falls above an opening
      const t=a/(a-b), s=l+(r-l)*t, h=z0+(z1-z0)*t;
      band(l,s,z0,h,a,0); band(s,r,h,z1,0,b);
    } else band(l,r,z0,z1,a,b);
  }
  return {zE,zR,pitch:Math.atan(slope),seed};
}
