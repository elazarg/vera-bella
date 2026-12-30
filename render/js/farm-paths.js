// Older foot traffic on snowy ground. Walk from recorded doors down a
// distance field to a packed lane, around houses and garden hedges. These
// marks belong to the ground, independent of today's units.
import { h2, smooth, vnoise } from './math.js';

function entrances(farms,walls) {
  // A window has a waist-high wall between the piers. A door has none.
  const sills=walls.filter(w=>w.hgt<1.5 && (w.mat==='Stone' || w.mat==='Brick'));
  const doors=[];
  for (const f of farms) for (const {a,ux,uy,spans} of f.ring) {
    for (let i=1;i<spans.length;i++) {
      const l=spans[i-1].hi, r=spans[i].lo;
      if (r-l<.65) continue;
      const x=a.x+ux*(l+r)/2, y=a.y+uy*(l+r)/2;
      if (sills.some(w=>Math.hypot(x-(w.ax+w.bx)/2,y-(w.ay+w.by)/2)<.36)) continue;
      const mid=(f.s0+f.s1)/2, d=f.o+f.depth/2;
      const sign=Math.sign((x-mid*f.ux-d*f.nx)*uy-(y-mid*f.uy-d*f.ny)*ux);
      doors.push([x,y,sign*uy,-sign*ux]);
    }
  }
  return doors;
}

// Limit the metre grid to the hamlet and leave room for a bend in the road.
export function farmPaths(farms,walls,{data,W,H,ppm},height) {
  const doors=entrances(farms,walls);
  if (!doors.length) return 0;
  const X=doors.map(p=>p[0]), Y=doors.map(p=>p[1]);
  const x0=Math.floor(Math.min(...X))-46, y0=Math.floor(Math.min(...Y))-46;
  const w=Math.ceil(Math.max(...X))-x0+47, h=Math.ceil(Math.max(...Y))-y0+47;
  if (w*h>250000) return 0;
  const index=(x,y)=>Math.round(y-y0)*w+Math.round(x-x0);
  const distance=new Uint16Array(w*h), blocked=65535, unseen=65534;
  distance.fill(blocked);
  for (let j=1;j<h-1;j++) for (let i=1;i<w-1;i++) {
    const u=Math.floor((i+x0)*ppm),v=Math.floor((height-j-y0)*ppm);
    if (u<0 || u>=W || v<0 || v>=H) continue;
    const k=(v*W+u)*4;
    distance[j*w+i]=data[k]>151 && data[k+3]>144 ? 0 : unseen;
  }
  for (const {ux,uy,nx,ny,s0,s1,o,depth} of farms) {
    for (let s=s0-.5;s<=s1+.5;s+=.5) for (let d=o-.5;d<=o+depth+.5;d+=.5) {
      distance[index(s*ux+d*nx,s*uy+d*ny)]=blocked;
    }
  }
  for (const p of walls) if (p.mat==='Hedge') {
    const dx=p.bx-p.ax,dy=p.by-p.ay,steps=Math.ceil(Math.hypot(dx,dy)*3);
    for (let i=0;i<steps;i++) {
      const x=p.ax+dx*i/steps,y=p.ay+dy*i/steps;
      if (x>x0 && x<x0+w-1 && y>y0 && y<y0+h-1) distance[index(x,y)]=blocked;
    }
  }
  // Two-way chamfer transform. A second sweep reaches around corners.
  function sweep(dir) {
    for (let k=dir>0 ? w+1 : w*(h-1)-2; k>=w+1 && k<w*(h-1)-1; k+=dir) {
      if (distance[k]===blocked) continue;
      distance[k]=Math.min(distance[k],distance[k-dir]+10,distance[k-w*dir]+10,
        distance[k-(w+1)*dir]+14,distance[k-(w-1)*dir]+14);
    }
  }
  for (let i=0;i<2;i++) { sweep(1); sweep(-1); }
  function stamp(x,y,r,amount) {
    const u=x*ppm,v=(height-y)*ppm,b=r*ppm;
    for (let j=Math.max(0,Math.floor(v-b));j<Math.min(H,v+b);j++) {
      for (let i=Math.max(0,Math.floor(u-b));i<Math.min(W,u+b);i++) {
        const d=Math.hypot(i+.5-u,j+.5-v)/b;
        if (d>1) continue;
        const k=(j*W+i)*4;
        const worn=amount*(1-smooth(.14,1,d))*(.42+.48*vnoise(i*.13,j*.13)+.31*h2(i,j));
        data[k]=Math.max(data[k],Math.min(255,255*worn));
        data[k+1]=Math.max(data[k+1],88*worn);
      }
    }
  }
  const steps=[-1,-w,1,w,-w-1,-w+1,w+1,w-1];
  let count=0;
  for (const [x,y,dx,dy] of doors) {
    let k=index(x+dx*2,y+dy*2);
    if (distance[k]>480) continue;
    const path=[[x,y]];
    while (distance[k]>0) {
      path.push([x0+k%w,y0+Math.floor(k/w)]);
      let next=k;
      for (const q of steps) if (distance[k+q]<distance[next]) next=k+q;
      if (k===next) break;
      k=next;
    }
    if (distance[k]!==0) continue;
    path.push([x0+k%w,y0+Math.floor(k/w)]);
    const width=.88+.68*h2(x,y);
    stamp(x+dx*2.5,y+dy*2.5,3.8+2.5*h2(y,x),.68);
    for (let i=0;i<path.length-1;i++) {
      const a=path[Math.max(i-1,0)],b=path[i],c=path[i+1];
      stamp((a[0]+2*b[0]+c[0])/4,(a[1]+2*b[1]+c[1])/4,width+.5,.94);
      stamp((b[0]+c[0])/2,(b[1]+c[1])/2,width,.95);
    }
    count++;
  }
  return count;
}
