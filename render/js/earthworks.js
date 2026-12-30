// The cut, the loose spoil at its lip and the trampled margin are drawn at
// different resolutions. All three start at the same recorded trace.
import { clamp, h3, lerp, smooth, vnoise } from './math.js';
import { cross, nrm, sub } from './mesh.js';

// Offset the whole polyline together. Separate offsets per segment leave
// daylight at the turns, especially obvious from the air.
export function traceOffsets(trace) {
  const normals = [];
  for (let i = 1; i < trace.length; i++) {
    const dx = trace[i][0] - trace[i-1][0], dy = trace[i][1] - trace[i-1][1];
    const l = Math.hypot(dx,dy) || 1;
    normals.push([-dy/l, dx/l]);
  }
  const offsets = trace.map((_,i) => {
    const a = normals[i-1] || normals[i], b = normals[i] || a;
    const nx = a[0]+b[0], ny = a[1]+b[1];
    const d = Math.max(nx*b[0]+ny*b[1], .4*Math.hypot(nx,ny), 1e-6);
    return [nx/d, ny/d];
  });
  return { normals, offsets };
}

// Pits can intersect a trench. Use the same footprint to mask vegetation
// near the banks and to keep the spoil from bridging another opening.
// Bin short lengths of trace so a diagonal crossing a large map stays local.
const TILE = 8, MARGIN = 1.8;
export function spoilZones(exc, walls) {
  const tiles = new Map();
  const key = (i,j) => i+65536*j;
  const banks = walls.filter(w => w.mat === 'Earth').map(w => ({
    trace:[[w.ax,w.ay],[w.bx,w.by]], w:w.th, marginOnly:true
  }));
  for (const e of exc.concat(banks)) {
    const T = e.trace, reach = e.w*.5 + (e.ph > 0 ? e.pw : 0) + MARGIN;
    for (let i=0; i<Math.max(1,T.length-1); i++) {
      const [x,y] = T[i], [x1,y1] = T[i+1] || T[i];
      const dx = x1-x, dy = y1-y, l2 = dx*dx+dy*dy;
      const edge = {e,x,y,dx,dy,l2};
      const n = Math.max(1,Math.ceil(Math.sqrt(l2)/TILE));
      for (let j=0; j<n; j++) {
        const a = x+dx*j/n, b = y+dy*j/n;
        const minX = Math.floor((Math.min(a,a+dx/n)-reach)/TILE);
        const minY = Math.floor((Math.min(b,b+dy/n)-reach)/TILE);
        const maxX = Math.floor((Math.max(a,a+dx/n)+reach)/TILE);
        const maxY = Math.floor((Math.max(b,b+dy/n)+reach)/TILE);
        for (let tx=minX; tx<=maxX; tx++) for (let ty=minY; ty<=maxY; ty++) {
          const k = key(tx,ty);
          if (!tiles.has(k)) tiles.set(k,{tx,ty,edges:new Set()});
          tiles.get(k).edges.add(edge);
        }
      }
    }
  }
  // The ground mask includes the shoulders of the banks. For geometry
  // queries only open cuts count, and a cut never clips itself.
  function clearance(px,py,own=null,depth=false) {
    const tile = tiles.get(key(Math.floor(px/TILE),Math.floor(py/TILE)));
    let best = Infinity, floor = 0;
    if (tile) for (const {e,x,y,dx,dy,l2} of tile.edges) {
      if (e === own || (own && (e.cover > 0 || e.marginOnly))) continue;
      const t = l2 ? ((px-x)*dx+(py-y)*dy)/l2 : 0;
      if (depth && (t < 0 || t > 1)) continue; // square trench ends
      const u = clamp(t,0,1);
      const radius = e.w*.5 + (!own && e.ph > 0 ? e.pw : 0);
      const d = Math.hypot(px-x-u*dx,py-y-u*dy)-radius;
      best = Math.min(best,d);
      if (depth && d < 0) floor = Math.max(floor,e.depth);
    }
    return depth ? floor : best;
  }
  // A short pit may straddle a much longer trench. Split only at changes
  // in adjacent floor depth, leaving other faces as single quads.
  function wallRuns(e,a,b) {
    const length = Math.hypot(b[0]-a[0],b[1]-a[1]);
    const n = Math.ceil(length/.08), runs = [];
    let start = 0, depth = 0;
    for (let i=0; i<n; i++) {
      const t = (i+.5)/n;
      const d = clearance(lerp(a[0],b[0],t),lerp(a[1],b[1],t),e,true);
      if (d === depth) continue;
      if (i) runs.push([start,i/n,depth]);
      start = i/n;
      depth = d;
    }
    runs.push([start,1,depth]);
    return runs;
  }
  return {tiles,clearance,wallRuns};
}

// Stamp into the ground material used by both the terrain and the grass.
export function spoilMask({tiles,clearance}, data, W, H, ppm, mapHeight) {
  for (const {tx,ty} of tiles.values()) {
    const x0 = Math.max(0,Math.floor(tx*TILE*ppm));
    const y0 = Math.max(0,Math.floor((mapHeight-(ty+1)*TILE)*ppm));
    const x1 = Math.min(W,Math.ceil((tx+1)*TILE*ppm));
    const y1 = Math.min(H,Math.ceil((mapHeight-ty*TILE)*ppm));
    for (let py=y0; py<y1; py++) for (let px=x0; px<x1; px++) {
      const x = (px+.5)/ppm, y = mapHeight-(py+.5)/ppm;
      const d = clearance(x,y);
      if (d >= MARGIN) continue;
      const debris = .62*vnoise(x*.63,y*.63)+.38*vnoise(x*2.1,y*2.1);
      const k = (1-smooth(-.5,.1+1.7*debris,d))*(.45+.55*debris);
      const off = 4*(py*W+px);
      data[off] = Math.max(data[off],235*k);
      data[off+3] = Math.max(data[off+3],145*k);
    }
  }
}

// A steep inner shoulder and a longer, lower spill of earth out onto the
// grass. The first point lies exactly at the mouth of the cut. The amount
// of loose soil varies across the width and along the sides of the trench.
const profile = [[0,0], [.12,.69], [.32,1], [.56,.76], [.81,.38], [1.06,.14], [1.35,0]];
function section(e, groundZ, clearance, x, y, nx, ny, end) {
  const swell = vnoise(x*.69+7,y*.69), pile = vnoise(x*3.2,y*3.2);
  const crest = end * e.ph * (.66+.44*swell+.24*pile);
  const width = e.pw * (.7+.41*swell+.17*vnoise(x*2.27+3,y*2.27));
  return profile.map(([u,h],j) => {
    const jitter = vnoise(x*3.3+j,y*3.3);
    const k = u*width*(j === 1 ? .31+1.35*jitter : .87+.26*jitter);
    const px = x+k*nx, py = y+k*ny;
    const rough = vnoise(px*5.2,py*5.2)-.5;
    const d = clearance(px,py,e);
    // Match the cut at the lip and bury the far edge in the ground.
    const z = h ? crest*h*(1+.76*rough)*smooth(0,.36,d)-.012 : j ? -.075 : .015;
    // For material 1.25, u is distance across the spoil in profile units.
    return { blocked:d<0, p:[px,py,groundZ(px,py)+z], m:[u,Math.max(0,z),1.25] };
  });
}

// Half-buried clods break up the smooth silhouette. Each is four faces,
// anchored to an existing sample on the bank and seeded in world space.
export function clod(p0, uv0, soil, quad) {
  const [x,y,z] = p0, ix = Math.round(x*19), iy = Math.round(y*19);
  if (h3(ix,iy,1) > .42) return;
  const r = .035+.11*h3(ix,iy,3);
  const angle = h3(ix,iy,4)*Math.PI, h = r*(.37+.47*h3(ix,iy,5));
  const color = soil.map(c=>c*(.51+1.17*h3(ix,iy,6)));
  const p = [[x,y,z+h]], n = [[0,0,1]];
  for (let i=0; i<4; i++) {
    const a = angle+i*Math.PI*.5, u = Math.cos(a), w = Math.sin(a);
    const d = r*(.74+.58*h3(ix,iy,i+7));
    p.push([x+u*d,y+w*d,z-r*.62]);
    n.push([u,w,.24]);
  }
  const uv = [uv0,uv0,uv0,uv0];
  quad([p[0],p[1],p[2],p[3]], [n[0],n[1],n[2],n[3]], color, uv);
  quad([p[0],p[3],p[4],p[1]], [n[0],n[3],n[4],n[1]], color, uv);
}

function ribbon(rows, loop, soil, quad) {
  const N = rows.length;
  const normals = rows.map((r,i) => {
    const a = rows[i-1] || (loop ? rows[N-1] : r);
    const b = rows[i+1] || (loop ? rows[0] : r);
    return r.map((p,j) => {
      const along = sub(b[j].p,a[j].p), across = sub((r[j+1]||p).p,(r[j-1]||p).p);
      const n = nrm(cross(along,across));
      return n[2] < 0 ? n.map(x => -x) : n;
    });
  });
  for (let i=loop ? 0 : 1; i<N; i++) {
    const k = i ? i-1 : N-1;
    const [x,y] = rows[i][2].p;
    const point = rows[i][2+Math.floor(h3(x*19,y*19,2)*4)];
    if (!point.blocked && point.m[1] > .025) clod(point.p,point.m,soil,quad);
    for (let j=1; j<profile.length; j++) {
      const v = [rows[k][j-1], rows[i][j-1], rows[i][j], rows[k][j]];
      if (v.some(a=>a.blocked)) continue;
      quad(v.map(a=>a.p), [normals[k][j-1], normals[i][j-1], normals[i][j], normals[k][j]], soil, v.map(a=>a.m));
    }
  }
}

export function buildSpoil(exc, {clearance}, groundZ, soil, quad) {
  // Bound the subdivision cost when a recording contains kilometres of cuts.
  let length = 0;
  for (const e of exc) {
    if (!(e.ph > 0)) continue;
    const T = e.trace;
    if (T.length === 1) length += Math.PI*(e.w+e.pw);
    for (let i=1; i<T.length; i++) length += 2*Math.hypot(T[i][0]-T[i-1][0],T[i][1]-T[i-1][1]);
  }
  const spacing = Math.max(.235,length/6000);
  for (const e of exc) {
    if (!(e.ph > 0 && e.pw > 0)) continue;
    const T = e.trace, hw = e.w*.5;
    if (T.length === 1) {
      const n = clamp(Math.ceil(Math.PI*(e.w+e.pw)/spacing), 12, 96);
      const rows = [];
      for (let i=0; i<n; i++) {
        const angle = i*2*Math.PI/n, nx = Math.cos(angle), ny = Math.sin(angle);
        rows.push(section(e,groundZ,clearance,T[0][0]+hw*nx,T[0][1]+hw*ny,nx,ny,1));
      }
      ribbon(rows,true,soil,quad);
      continue;
    }
    const {offsets} = traceOffsets(T);
    for (const side of [-1,1]) {
      const rows = [];
      for (let i=1; i<T.length; i++) {
        const a = T[i-1], b = T[i], dist = Math.hypot(b[0]-a[0],b[1]-a[1]);
        if (dist < .01) continue;
        const steps = Math.max(2,Math.ceil(dist/spacing));
        for (let k=rows.length ? 1 : 0; k<=steps; k++) {
          const f = k/steps;
          const nx = side*lerp(offsets[i-1][0],offsets[i][0],f);
          const ny = side*lerp(offsets[i-1][1],offsets[i][1],f);
          const x = lerp(a[0],b[0],f)+nx*hw, y = lerp(a[1],b[1],f)+ny*hw;
          const fade = Math.min(i===1 ? f : 1, i===T.length-1 ? 1-f : 1);
          const end = smooth(0,Math.min(.72,dist*.4),fade*dist);
          rows.push(section(e,groundZ,clearance,x,y,nx,ny,end));
        }
      }
      ribbon(rows,false,soil,quad);
    }
  }
}
