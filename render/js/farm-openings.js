// The terrain gives us masonry between openings and lower sills. Share
// the same classification between the paths and the carpentry. Preserve
// each slit and door, even when one edge is stored in reverse order.
import { h2, smooth } from './math.js';

export function farmOpenings(farms,walls) {
  const sills=walls.filter(w=>w.hgt<1.5 && (w.mat==='Stone' || w.mat==='Brick'));
  const list=[];
  for (const f of farms) for (const {a,ux,uy,spans} of f.ring) {
    for (let i=1;i<spans.length;i++) {
      const l=spans[i-1].hi, r=spans[i].lo;
      if (r-l<.65) continue;
      const x=a.x+ux*(l+r)/2, y=a.y+uy*(l+r)/2;
      const sill=sills.find(w=>Math.hypot(x-(w.ax+w.bx)/2,y-(w.ay+w.by)/2)<.36);
      const mid=(f.s0+f.s1)/2, d=f.o+f.depth/2;
      const sign=Math.sign((x-mid*f.ux-d*f.nx)*uy-(y-mid*f.uy-d*f.ny)*ux);
      const room=Math.min(l-spans[i-1].lo,spans[i].hi-r);
      list.push({f,x,y,ux,uy,nx:sign*uy,ny:-sign*ux,sill,room,half:(r-l)/2});
    }
  }
  return list;
}

// Use the existing albedo alpha for the roof footprint. It follows the
// ground triangles even on a slope. A separate floor plane would either
// show snow through the uphill side or leave people below its surface.
export function roofInteriors(houses,{data,W,H,ppm},albedo,height) {
  for (const f of houses) {
    const {ux,uy,nx,ny,s0,s1,o,depth}=f;
    const cx=ux*(s0+s1)/2+nx*(o+depth/2), cy=uy*(s0+s1)/2+ny*(o+depth/2);
    const rx=(Math.abs(ux)*(s1-s0)+Math.abs(nx)*depth)*.5;
    const ry=(Math.abs(uy)*(s1-s0)+Math.abs(ny)*depth)*.5;
    const left=Math.max(0,Math.floor((cx-rx)*ppm)-1);
    const right=Math.min(W,Math.ceil((cx+rx)*ppm)+1);
    const top=Math.max(0,Math.floor((height-cy-ry)*ppm)-1);
    const bottom=Math.min(H,Math.ceil((height-cy+ry)*ppm)+1);
    for (let j=top;j<bottom;j++) for (let i=left;i<right;i++) {
      const x=(i+.5)/ppm-cx, y=height-(j+.5)/ppm-cy;
      const d=Math.min((s1-s0)*.5-Math.abs(x*ux+y*uy),depth*.5-Math.abs(x*nx+y*ny));
      const cover=smooth(-.5,.5,d*ppm), k=4*(j*W+i);
      if (!cover) continue;
      albedo[k+3]=Math.min(albedo[k+3],255*(1-cover));
      // No fresh growth underneath a roof.
      if (d>0) { data[k]=255; data[k+1]=data[k+2]=data[k+3]=0; }
    }
  }
}

// Exterior timber only. The vertical stiles rest against the piers and
// the shutters fold out against solid walls on either side of a window.
export function frameOpenings(openings,groundZ,quad) {
  const paints=[[65,77,65],[98,76,61],[78,89,95],[116,102,80]];
  for (const {f,x,y,ux,uy,nx,ny,sill,room,half} of openings) {
    const wall=f.th*.5+.018, normal=[nx,ny,0], seed=Math.round(f.s0*3+f.o*7);
    const z=groundZ(x,y), top=z+2.24;
    const point=(s,d,h)=>[x+s*ux+nx*(wall+d),y+s*uy+ny*(wall+d),h];
    const base=sill ? z+sill.hgt : z-.1;
    const head=[99,81,62], edge=[69,58,45];
    const colour=paints[Math.floor(h2(seed,16)*paints.length)];
    const style=h2(seed,17);
    const upstairs=f.hgt>=4.3;
    const shutters=sill && room>1.23 && style>(upstairs ? .14 : .82);
    // UV starts at the hinge of a shutter. The shader adds recessed
    // board joints and the two iron straps when they resolve.
    function panel(a,b,za,zb,d,e,col,material=21) {
      const w=Math.hypot(b-a,d-e), h=zb-za;
      // Reveal faces look into the opening, shutter ends face away.
      const along=a===b ? Math.sign(a*(d-e)) : Math.sign(b-a)*(d-e)/w;
      const out=Math.abs(b-a)/w;
      const n=[normal[0]*out+along*ux,normal[1]*out+along*uy,0];
      quad([point(a,d,za),point(b,e,za),point(b,e,zb),point(a,d,zb)],n,col,
        [[0,0,material],[w,0,material],[w,h,material],[0,h,material]]);
    }
    for (const dir of [-1,1]) {
      const a=dir*half, b=dir*(half+.097);
      panel(a,b,base,top,.034,.034,head);
      panel(a,a,base,top,-.16,.036,edge);
      if (shutters) {
        const end=b+dir*Math.min(.5,half);
        const kick=.08+.085*h2(Math.round(x*11),Math.round(y*13)+dir);
        panel(b,end,base+.015,top-.06,.045,kick,colour,22);
        panel(end,end,base+.015,top-.06,kick,kick-.039,edge);
      }
    }
    if (!sill) continue;
    const w=half+.145;
    panel(-w,w,base-.1,base,.115,.115,[106,98,85]);
    quad([point(-w,-.19,base),point(w,-.19,base),point(w,.115,base),point(-w,.115,base)],
      [0,0,1],[182,179,168],[[0,0,12],[2*w,0,12],[2*w,.31,12],[0,.31,12]]);
  }
}

// Taller houses have a brick stack with a projecting crown and an open
// flue. Keep the low sheds and barns clear. These pieces join the same
// roof batch and cut away with it.
export function farmChimney(f,ridge,seed,quad) {
  if (f.hgt<4.25) return;
  const fraction=.15+.16*h2(seed,13);
  const s=f.s0+(f.s1-f.s0)*(h2(seed,12)<.5 ? fraction : 1-fraction);
  const d=f.o+f.depth*.5+.78*(h2(seed,14)-.5);
  const z=ridge+.94+.41*h2(seed,9);
  const brick=h2(seed,15)<.48 ? [133,79,58] : [102,85,74];
  const top=[88,77,65], ash=[42,38,35];
  function ring(w,h) {
    return [[-1,-1],[1,-1],[1,1],[-1,1]].map(([a,b])=>{
      const x=s+w*a,y=d+w*.78*b;
      return [x*f.ux+y*f.nx,x*f.uy+y*f.ny,h];
    });
  }
  function upright(a,b,col,inside=false) {
    for (let i=0;i<4;i++) {
      const j=(i+1)%4, dx=a[j][0]-a[i][0], dy=a[j][1]-a[i][1];
      const l=Math.hypot(dx,dy), sign=inside ? -1 : 1, h=b[i][2]-a[i][2];
      quad([a[i],a[j],b[j],b[i]],[sign*dy/l,-sign*dx/l,0],col,
        [[0,0,13],[l,0,13],[l,h,13],[0,h,13]]);
    }
  }
  const rim=ring(.455,z), hole=ring(.208,z), pit=ring(.208,z-.27);
  upright(ring(.36,ridge-.95),ring(.36,z-.12),brick);
  upright(ring(.455,z-.145),rim,top);
  upright(pit,hole,ash,true);
  for (let i=0;i<4;i++) {
    const j=(i+1)%4;
    quad([rim[i],rim[j],hole[j],hole[i]],[0,0,1],[160,154,145],
      [[0,0,0],[.91,0,0],[.66,.25,0],[.25,.25,0]]);
  }
  quad(pit,[0,0,1],[19,18,17],[[0,0,13],[.4,0,13],[.4,.31,13],[0,.31,13]]);
}
