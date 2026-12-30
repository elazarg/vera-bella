// Static scenery, batched with walls and their shadow casters. Axes in
// metres along the road, left of its centre, and above the deck. Materials
// 15–20 are reserved for these surfaces in the wall shader.
import { h2 } from './math.js';

const road=[113,107,93], steel=[68,70,68], dark=[49,51,49], timber=[137,119,97];
const stone=[111,105,92], float=[87,88,65], tread=[122,114,89];
const tint=(colour,f)=>colour.map(c=>c*f);
const offset=(p,d,k)=>[p[0]+k*d[0],p[1]+k*d[1],p[2]+k*d[2]];
const subtract=(p,q)=>[p[0]-q[0],p[1]-q[1],p[2]-q[2]];
const cross=([x,y,z],[a,b,c])=>[y*c-z*b,z*a-x*c,x*b-y*a];
function unit(d) {
  const l=Math.hypot(...d);
  return d.map(a=>a/l);
}
function spanGeometry(d,ex,quad) {
  const {ax,ay,ux,uy,height}=d;
  function point([s,v,h]) {
    return [ax+ux*s-uy*v,ay+uy*s+ux*v,ex*height(s)+h];
  }
  // A post or girder in any direction. Keep the broad face upright.
  function beam(a,b,width,depth,colour,mat=19) {
    const p=point(a), q=point(b), delta=subtract(q,p), len=Math.hypot(...delta);
    if (len<.0001) return;
    const axis=unit(delta);
    const left=Math.abs(axis[2])>.9999 ? [-uy,ux,0] : unit([-axis[1],axis[0],0]);
    const up=unit(cross(axis,left));
    const ring=c=>[-1,1,1,-1].map((k,i)=>offset(offset(c,left,k*width/2),up,i<2?-depth/2:depth/2));
    const u=ring(p),v=ring(q);
    const normals=[up.map(x=>-x),left,up,left.map(x=>-x)];
    const side=[[0,0,mat],[0,1,mat],[len,1,mat],[len,0,mat]];
    for (let i=0;i<4;i++) {
      const j=(i+1)%4;
      quad([u[i],u[j],v[j],v[i]],normals[i],colour,side);
    }
    const end=[[0,0,mat],[1,0,mat],[1,1,mat],[0,1,mat]];
    quad(u.reverse(),axis.map(x=>-x),colour,end);
    quad(v,axis,colour,end);
  }
  function floor(a,b,half,thick,colour,mat) {
    const top=[[a,-half,0],[b,-half,0],[b,half,0],[a,half,0]].map(point);
    const bottom=top.map(([x,y,z])=>[x,y,z-thick]);
    const n=unit(cross(subtract(top[1],top[0]),subtract(top[3],top[0])));
    quad(top,n,colour,[[a,-half,mat],[b,-half,mat],[b,half,mat],[a,half,mat]]);
    const trim=tint(colour,.58), edges=[[uy,-ux,0],[ux,uy,0],[-uy,ux,0],[-ux,-uy,0]];
    const tex=[[0,0,19],[1,0,19],[1,thick,19],[0,thick,19]];
    for (let i=0;i<4;i++) {
      const j=(i+1)%4;
      quad([bottom[i],bottom[j],top[j],top[i]],edges[i],trim,tex);
    }
    quad(bottom.reverse(),n.map(x=>-x),trim,tex);
  }
  return {floor,beam};
}

export function buildBridges(decks,ex,quad) {
  for (const d of decks) {
    const {length:L,half:h,ramp,apron,railway,floating,masonry}=d;
    const {beam,floor}=spanGeometry(d,ex,quad);
    if (floating) {
      const count=Math.ceil((L-2*ramp)/6.8);
      for (let i=0;i<count;i++) {
        const a=ramp+(L-2*ramp)*i/count, b=ramp+(L-2*ramp)*(i+1)/count;
        const shell=tint(float,.85+.26*h2(i,31));
        floor(a,b,h,.53,tint(tread,.9+.16*h2(i,6)),17);
        for (const sign of [-1,1]) {
          // Flotation chambers outside the running surface, with raised
          // chines and a low wheel guide over each joint.
          const side=sign*(h+.45);
          beam([a+.045,side,-.34],[b-.045,side,-.34],1.0,.48,shell);
          beam([a+.09,side+sign*.57,-.19],[b-.09,side+sign*.57,-.19],.22,.31,shell);
          beam([a+.025,sign*h,.055],[b-.025,sign*h,.055],.17,.15,dark);
          for (const s of [a+.31,b-.31]) beam([s,side-sign*.3,-.04],[s,side+sign*.5,-.04],.14,.15,shell);
        }
      }
      for (const [a,b] of [[0,apron],[apron,ramp],[L-ramp,L-apron],[L-apron,L]]) {
        if (b<=a) continue;
        floor(a,b,h,.31,tread,17);
        for (const sign of [-1,1]) beam([a,sign*h,.06],[b,sign*h,.06],.19,.16,steel);
      }
      continue;
    }

    const count=Math.ceil(L/4);
    const colour=d.timber ? timber : masonry ? [145,126,101] : road;
    for (let i=0;i<count;i++) floor(i*L/count,(i+1)*L/count,h,railway?1.15:.54,colour,d.timber?16:15);
    for (const sign of [-1,1]) {
      const v=sign*(h+.1);
      for (let i=0;i<count;i++) {
        const a=i*L/count, b=(i+1)*L/count;
        beam([a,v,.075],[b,v,.075],.3,.21,masonry?stone:dark);
        if (masonry) {
          beam([a,v,.35],[b,v,.35],.43,.69,tint(stone,.85+.15*h2(i,4)));
          beam([a,v,.72],[b,v,.72],.51,.11,tint(stone,1.14));
        } else {
          for (const z of [.53,.97]) beam([a,v,z],[b,v,z],.065,.073,steel);
          beam([a,v,0],[a,v,1.02],.083,.083,steel);
          if (i===count-1) beam([L,v,0],[L,v,1.02],.083,.083,steel);
        }
      }
    }
    if (railway) railBridge(d,beam,ex);
    else {
      const supports=Math.ceil(L/(masonry ? 9:19));
      for (let i=1;i<supports;i++) {
        const s=L*i/supports;
        beam([s,-h+.23,-.68],[s,h-.23,-.68],1.28,.42,stone);
        for (const v of [-h*.72,h*.72]) beam([s,v,-9],[s,v,-.72],1.06,1.22,stone);
      }
    }
  }
}


// Remagen. The side spans have straight through trusses. A deep arch
// and its hangers rise above the middle span. Keep the footways clear.
// The two pairs of landing towers are separate, recorded buildings.
function railBridge({length:L,half:h},beam,ex) {
  const head=L*85/326, tail=L-head, v=h-1.32;
  const steelwork=(a,b,w,d,c=steel)=>beam(a,b,w,d,c,18);
  for (const s of [head,tail]) {
    beam([s,-h-1.6,-4*ex-1],[s,h+1.6,-4*ex-1],7.2,3.8,stone);
    const bed=-4*ex+.6;
    for (const sign of [-1,1]) {
      for (const side of [-1,1]) {
        beam([s,sign*v,bed],[s+side*3.3,sign*v,-1],.64,.76,steel);
      }
    }
    beam([s,-h-1.8,bed],[s,h+1.8,bed],7.6,.46,stone);
    beam([s,-v,bed],[s,v,-1],.28,.32,steel);
    beam([s,v,bed],[s,-v,-1],.28,.32,steel);
  }
  for (const sign of [-1,1]) {
    // Separate the plank walkways and show the exposed rail heads.
    for (let i=0;i<22;i++) {
      const a=i*L/22, b=(i+1)*L/22;
      beam([a,v*sign,-.38],[b,v*sign,-.38],.66,1.62,dark);
      for (const rail of [1.38,2.81]) beam([a,sign*rail,.009],[b,sign*rail,.009],.082,.045,steel);
    }
  }
  function bay(a,b,panels,arch) {
    const section=i=>{
      const u=i/panels, x=a+u*(b-a), curve=4*u*(1-u);
      return [x,arch?9.2+19*curve:9.2,arch?-1+24.6*curve:0];
    };
    for (let i=0;i<panels;i++) {
      const [x,t,z]=section(i), [y,top,base]=section(i+1);
      for (const side of [v,-v]) {
        steelwork([x,side,t],[y,side,top],.66,.71);
        steelwork([x,side,z],[y,side,base],.62,.63);
        steelwork([x,side,z],[x,side,t],.38,.38);
        if (arch) steelwork([x,side,0],[x,side,z],.29,.28,dark);
        const rise=(i%2===0);
        steelwork([x,side,rise?z:t],[y,side,rise?top:base],.29,.37);
        if (i===panels-1) steelwork([y,side,base],[y,side,top],.38,.38);
      }
      steelwork([x,-v,t],[x,v,t],.45,.48);
      steelwork([x,-v,t],[y,v,top],.14,.17);
      steelwork([x,v,t],[y,-v,top],.14,.17);
      beam([x,-h,-.96],[x,h,-.96],.38,.53,steel);
    }
  }
  bay(0,head,10,false);
  bay(head,tail,20,true);
  bay(tail,L,10,false);
  steelwork([L,-v,9.2],[L,v,9.2],.45,.48);
}


// Keep the simulated openings and the rectangular masonry footprint at
// Remagen. The dark parapet and two courses replace the generic gabled roof.
export function bridgeTower(f,groundZ,quad) {
  const stone=[89,84,78], cap=[109,102,94], dark=[57,55,53];
  const corner=f.ring[0].a, z=groundZ(corner.x,corner.y);
  const h=f.hgt;
  const mid=(f.s0+f.s1)/2, off=f.o+f.depth/2;
  const x=mid*f.ux+off*f.nx, y=mid*f.uy+off*f.ny;
  for (const e of f.ring) {
    const {a,ux,uy,length:L}=e;
    const sign=Math.sign((a.x-x)*uy-(a.y-y)*ux), n=[uy*sign,-ux*sign,0];
    const P=(u,v,d)=>[a.x+ux*u+n[0]*d,a.y+uy*u+n[1]*d,z+v];
    function front(l,r,base,top,depth,colour) {
      quad([P(l,base,depth),P(r,base,depth),P(r,top,depth),P(l,top,depth)],n,colour,
        [[l,base,20],[r,base,20],[r,top,20],[l,top,20]]);
    }
    for (let j=1;j<e.spans.length;j++) {
      const l=e.spans[j-1].hi,r=e.spans[j].lo;
      if (r-l<.05) continue;
      front(l-.055,r+.055,2.35,h,.11,stone);
      front(l-.18,r+.18,2.31,2.53,.2,cap);
    }
    for (const [base,top,out] of [[2.92,3.13,.24],[h-.52,h-.31,.32],[h-.31,h+.53,.26],[h+.53,h+.7,.35]]) {
      front(-out,L+out,base,top,out,top===h+.53?cap:stone);
      for (const [level,up] of [[base,-1],[top,1]]) {
        const uv=[0,level,20];
        quad([P(-out,level,out),P(L+out,level,out),P(L,level,-.25),P(0,level,-.25)],
          [0,0,up],up===1?cap:dark,[uv,uv,uv,uv]);
      }
    }
  }
  // Edge directions depend on the order of the walls. A corner may be
  // the start of two edges, so reconstruct the four *distinct* corners.
  const top=[[f.s0,f.o],[f.s1,f.o],[f.s1,f.o+f.depth],[f.s0,f.o+f.depth]].map(
    ([s,v])=>[f.ux*s+f.nx*v,f.uy*s+f.ny*v,z+h-.25]);
  quad(top,[0,0,1],dark,top.map(([x])=>[x,h,20]));
}

