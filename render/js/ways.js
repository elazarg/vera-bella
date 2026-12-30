// Static roads and tracks. The simulator samples them at nodes 2–8 m
// apart. Fit the dominant direction through each small set of marks.
// This keeps a diagonal lane from breaking into a chain of dirt squares.
// Near junctions, favour the sampled footprint over any guessed axis.
import { clamp, lerp, smooth, vnoise } from './math.js';

export function wayLayout({nx,ny,way,cell}) {
  if (!way || nx<2 || ny<2) return null;
  const count=nx*ny, radius=clamp(Math.round(18/cell),6,8);
  const offset=new Float32Array(count), width=new Float32Array(count);
  const confidence=new Float32Array(count), weight=new Float32Array(count);
  const sideX=new Float32Array(count), sideY=new Float32Array(count);
  // A compact isotropic window. Work only around marked nodes. Even the
  // longest roads are a small fraction of the terrain.
  for (let k=0;k<count;k++) {
    if (!way[k]) continue;
    const i=k%nx, j=(k/nx)|0;
    let sum=0,x=0,y=0,xx=0,xy=0,yy=0,points=0;
    for (let b=Math.max(-j,-radius);b<=Math.min(ny-1-j,radius);b++) {
      for (let a=Math.max(-i,-radius);a<=Math.min(nx-1-i,radius);a++) {
        if (way[k+a+b*nx]!==way[k]) continue;
        const w=1-(a*a+b*b)/(radius*radius);
        if (w<=0) continue;
        sum+=w; points++;
        x+=w*a; y+=w*b; xx+=w*a*a; xy+=w*a*b; yy+=w*b*b;
      }
    }
    x/=sum; y/=sum;
    xx=xx/sum-x*x; yy=yy/sum-y*y; xy=xy/sum-x*y;
    const gap=Math.hypot(xx-yy,2*xy);
    const theta=.5*Math.atan2(2*xy,xx-yy);
    let dx=-Math.sin(theta), dy=Math.cos(theta);
    // A line has two equivalent normals. Carry the sign across neighbouring
    // sections so linear interpolation preserves a zero at the centre.
    if (dx*sideX[k]+dy*sideY[k]<0) { dx=-dx; dy=-dy; }
    const minor=Math.max(0,(xx+yy-gap)*.5);
    const spread=cell*Math.sqrt(3*minor);
    const quality=points<3 ? 0 : smooth(.47,.84,gap/(xx+yy+.001))*
      (1-smooth(Math.max(3.9,.83*cell),Math.max(5.9,1.18*cell),spread));
    const road=way[k]===2;
    const half=clamp(spread+.16,road?2.54:1.58,road?5.1:3.18);
    const centre=clamp(x*dx+y*dy,-half/cell,half/cell);
    // Share the fit with the two nearest rows either side. The linear
    // texture filter then recovers distances between the sampled nodes.
    for (let b=Math.max(-j,-2);b<=Math.min(ny-1-j,2);b++) {
      for (let a=Math.max(-i,-2);a<=Math.min(nx-1-i,2);a++) {
        const p=k+a+b*nx;
        const w=1-(a*a+b*b)/6;
        if (w<=0 || (way[p] && way[p]!==way[k])) continue;
        weight[p]+=w;
        const q=w*quality;
        if (!q) continue;
        const same=dx*sideX[p]+dy*sideY[p]>=0 ? q : -q;
        offset[p]+=same*cell*(a*dx+b*dy-centre);
        width[p]+=q*(road?half:-half);
        sideX[p]+=same*dx;
        sideY[p]+=same*dy;
        confidence[p]+=q;
      }
    }
  }
  for (let k=0;k<count;k++) {
    const q=confidence[k];
    if (q>0) {
      offset[k]=clamp(offset[k]/q,-8,8);
      width[k]/=q;
      confidence[k]=smooth(.37,.88,Math.hypot(sideX[k],sideY[k])/weight[k]);
    } else offset[k]=8;
  }

  // Return a wear fraction. On a cart track the centre can still grow
  // grass. On a surfaced road there is a worn bed right across its width.
  function coverage(x,y,d,_wood,pixel=.5) {
    const gx=clamp(x/cell,0,nx-1.001), gy=clamp(y/cell,0,ny-1.001);
    const i=gx|0, j=gy|0, k=i+j*nx, a=way[k], b=way[k+1], c=way[k+nx], e=way[k+nx+1];
    if (!(a|b|c|e)) return 0;
    const u=gx-i, v=gy-j;
    const bilinear=grid=>lerp(lerp(grid[k],grid[k+1],u),lerp(grid[k+nx],grid[k+nx+1],u),v);
    const marked=lerp(lerp(Math.min(a,1),Math.min(b,1),u),lerp(Math.min(c,1),Math.min(e,1),u),v);
    const road=lerp(lerp(+(a===2),+(b===2),u),lerp(+(c===2),+(e===2),u),v);
    const q=bilinear(confidence), h=bilinear(width);
    const noise=(vnoise(x*.41,y*.41)-.5)*.52+(vnoise(x*1.4,y*1.4)-.5)*.24;
    const footprint=smooth(.14,.75,marked-.4*noise)*(.41+.52*smooth(.12,.56,road));
    if (q===0) return footprint;
    const shoulder=1-smooth(-.78,.67,Math.abs(d)-Math.abs(h)+noise);
    // A coarse albedo texel may straddle both wheel marks. Average them
    // into one tone there, leaving the shader to resolve their spacing.
    const strip=1-smooth(.23,.65,Math.abs(Math.abs(d+noise*.4)-.86));
    const rut=lerp(strip,.45,smooth(.48,1.07,pixel));
    const r=shoulder*(h>0 ? .91+.06*rut : .33+.52*rut);
    // Wider bands in the desert can be strips of firm going. Lightly
    // scuff the outer part of the sampled strip around the wheel tracks.
    const worn=Math.max(r*smooth(.015,.23,marked),footprint*.32);
    return lerp(footprint,worn,q);
  }
  return {offset,confidence,coverage};
}
