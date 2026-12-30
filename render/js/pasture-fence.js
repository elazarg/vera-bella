// Lanzerath pasture. The replay sets the endpoints and any initial gaps.
// Post spacing, height and wire tension are visual estimates.
import { h2, h3, lerp, smooth } from './math.js';

const plain = [[0,0,7],[0,0,7],[0,0,7],[0,0,7]];

// A few dry stems in the lee of the post. They protrude through the
// crust only in patches, leaving the rest of the snow undisturbed.
function stalks(quad, x, y, z, seed) {
  for (let i=0; i<14; i++) {
    const angle = h3(seed,i,21)*6.28, a = Math.cos(angle), b = Math.sin(angle);
    const r = .09+.12*h3(seed,i,22), h = .055+.15*h3(seed,i,23);
    const px = x+r*a, py = y+r*b, w = .005+.005*h3(seed,i,24);
    const tip = [px+a*h*.64,py+b*h*.64,z+h];
    quad([[px-b*w,py+a*w,z-.05],[px+b*w,py-a*w,z-.05],tip,tip],
      [a*.67,b*.67,.74], [155,133,97], plain);
  }
}

// Wind-scoured snow and a little dead grass around the foot of the post.
// Use the same wear and snow-well channels as the rest of the field.
function footing(x, y, r, {data, W, H, ppm}, mapHeight) {
  const cx = x*ppm, cy = (mapHeight-y)*ppm, reach = r*ppm;
  for (let j = Math.max(0, Math.floor(cy-reach)); j < Math.min(H, cy+reach); j++) {
    for (let i = Math.max(0, Math.floor(cx-reach)); i < Math.min(W, cx+reach); i++) {
      const d = Math.hypot(i+.5-cx, j+.5-cy);
      const f = (1-smooth(0, reach, d))*(.61+.39*h2(i,j)), k = 4*(j*W+i);
      data[k] = Math.max(data[k], 137*f);
      data[k+1] = Math.max(data[k+1], 71*f);
    }
  }
}

// Timber goes in the lit wall mesh, so people can step in front of the
// posts and the low winter sun casts their shadows down the slope.
function post(quad, x, y, z, h, leanX, leanY, radius, seed) {
  const foot = [], top = [], centre = [x+leanX, y+leanY, z+h];
  const turn = h2(seed, 9), cut = .25*(h2(seed, 12)-.5);
  const light = .82+.34*h2(seed, 14);
  const wood = [122,106,89].map(v => v*light);
  for (let j=0; j<8; j++) {
    const a = turn+j*Math.PI/4, r = radius*(.9+.18*h2(seed, j+24));
    const dx = r*Math.cos(a), dy = r*Math.sin(a);
    foot.push([x+dx,y+dy,z-.18]);
    top.push([centre[0]+.85*dx,centre[1]+.85*dy,centre[2]+cut*dx+.013*h2(seed,j+32)]);
  }
  for (let j=0; j<8; j++) {
    const k = (j+1)%8, dx = foot[k][0]-foot[j][0], dy = foot[k][1]-foot[j][1];
    const length = Math.hypot(dx,dy), u = .16*(seed%19)+.012+j*.017;
    const n = [dy/length,-dx/length,.01];
    quad([foot[j],foot[k],top[k],top[j]], n, wood, [[u,-.18,3],[u+.017,-.18,3],[u+.017,h,3],[u,h,3]]);
    if (h2(seed,j+42)<.32) {
      const start = top[j].map((v,a) => lerp(v,top[k][a],.4)+.001*n[a]);
      const end = start.map((v,a) => v+(foot[j][a]-top[j][a])*.19);
      quad([start,[start[0]+.11*dx,start[1]+.11*dy,start[2]],end,end], n, [54,42,29], plain);
    }
    if (j%2 === 0) quad([centre,top[j],top[k],top[(j+2)%8]], [-cut,0,1], wood,
      [[u,h,3],[u,h,3],[u,h,3],[u,h,3]]);
  }
}

// An actual strand at close range plus a faint anti-aliased trace for
// views where a few millimetres fall below a pixel. Sag is relative to
// the straight chord between posts, independent of the ground below.
function strand(quad, lines, a, b, nx, ny, sag) {
  const up = p => [p[0],p[1],p[2]+.004];
  let p = a;
  for (let s=1; s<=4; s++) {
    const u = s/4;
    const q = [lerp(a[0],b[0],u),lerp(a[1],b[1],u),lerp(a[2],b[2],u)-4*sag*u*(1-u)];
    quad([p,q,up(q),up(p)], [nx,ny,0], [128,114,98], plain);
    lines.push(p[0],p[1],p[2],.96,q[0],q[1],q[2],1,.28,.25,.22,.27,0,0,0,0);
    p = q;
  }
}

export function pastureFence(w, quad, lines, groundZ, surface, mapHeight) {
  const dx = w.bx-w.ax, dy = w.by-w.ay, length = Math.hypot(dx,dy);
  const nx = -dy/length, ny = dx/length, count = Math.max(1, Math.round(length/3.65));
  const key = Math.round(7*w.ax+11*w.ay);
  let previous;
  for (let i=0; i<=count; i++) {
    const end = i===0 || i===count;
    const rand = j => h3(key,i,j);
    const t = i/count+(end ? 0 : (rand(1)-.5)*.65/length);
    const offset = (rand(2)-.5)*.12;
    const x = w.ax+t*dx+nx*offset, y = w.ay+t*dy+ny*offset, z = groundZ(x,y);
    const lx = (rand(3)-.5)*.14, ly = (rand(4)-.5)*.14;
    const r = (end ? .09 : .059)+.021*rand(5), h = 1.22+.13*rand(6);
    post(quad,x,y,z,h,lx,ly,r,key+i);
    footing(x,y,.76+.47*rand(7),surface,mapHeight);
    if (rand(8)>.21) stalks(quad,x,y,z,key+i);

    // The staple and the wire share an anchor on the leaning post.
    const knots = [];
    for (let j=0; j<3; j++) {
      const height = .39+j*.38+.051*(rand(10+j)-.5), f = height/h;
      const b = [x+lx*f+nx*r*.9, y+ly*f+ny*r*.9, z+height];
      const at = (out,up) => [b[0]+out*nx,b[1]+out*ny,b[2]+up];
      quad([at(-.025,-.018),at(.009,-.014),at(.009,.014),at(-.025,.018)],
        [ny,-nx,0], [63,53,43], plain);
      knots.push(b);
      if (previous) strand(quad, lines, previous[j], b, nx, ny, .035+.052*rand(15+j));
    }
    previous = knots;
  }
}
