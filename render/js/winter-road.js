// The Lanzerath setups mark the ridge-side ditch as an earth wall.
// Its vertices run east on the sketch and north on the surveyed ground.
// A road to the right of that trace is therefore south and east respectively.
// Estimate a 4.5 m carriageway with a narrow shoulder beyond the 1 m ditch.
// Its wear predates the action. Only static terrain enters this material.
import { clamp, smooth, vnoise } from './math.js';

const centre = 3.65;
function segment({ax,ay,bx,by}) {
  const length=Math.hypot(bx-ax,by-ay);
  return {ax,ay,length,ux:(bx-ax)/length,uy:(by-ay)/length};
}

// Centre lines of the four tracks in lanzerath-farms.toml. The replay
// exports vegetation height and extinction, which are both zero on tracks.
// Use real distances for the mask so neither an end nor a junction paints
// a phantom lane between adjoining terrain samples.
const laneBounds=(x,y)=>y<120 && x>390 && x<637;
const lanes=[
  {ax:395,ay:66.3,bx:484,by:114.36},
  {ax:400,ay:32,bx:520,by:76.4},
  {ax:530,ay:66,bx:633,by:61.06},
  {ax:410,ay:0,bx:396.42,by:97},
].map(segment);

function farmOffset(x,y,main) {
  if (!laneBounds(x,y)) return main;
  let best=main*main, distance=main;
  for (const p of lanes) {
    const dx=x-p.ax, dy=y-p.ay;
    const right=dx*p.uy-dy*p.ux, along=dx*p.ux+dy*p.uy;
    const d2=right*right+(along-clamp(along,0,p.length))**2;
    if (d2>=best) continue;
    best=d2;
    distance=(right<0 ? -1 : 1)*Math.sqrt(d2);
  }
  return distance;
}

export function winterRoad(scenario, terrain) {
  const village=scenario==='lanzerath-farms';
  if (!village && scenario !== 'lanzerath' && scenario !== 'lanzerath-real') return null;
  const { walls, nx, ny, cell } = terrain;
  const ditch = walls.filter(w => w.mat === 'Earth' && Math.abs(w.hgt-.45) < .01 &&
    Math.abs(w.th-1) < .01 && Math.hypot(w.bx-w.ax,w.by-w.ay) > 10);
  if (!ditch.length) return null;
  const first = ditch[0], last = ditch.at(-1);
  const parts = ditch.map(segment);
  // Extend only the rendering of the carriageway below the first ditch.
  function mainRoad(x,y) {
    const d=(x-first.ax)*parts[0].uy-(y-first.ay)*parts[0].ux-centre;
    const fork=(x-503+(y-96)*.9167)/Math.hypot(1,.9167);
    return fork+(d-fork)*smooth(85,100,y);
  }
  // Sample lateral distance at the existing terrain nodes. Bilinear lookup
  // rounds the joins, including the sub-metre gaps between surveyed segments.
  const offset = new Float32Array(nx*ny);
  for (let j=0; j<ny; j++) for (let i=0; i<nx; i++) {
    let best = Infinity;
    for (const p of parts) {
      const x = i*cell-p.ax, y = j*cell-p.ay;
      const right = x*p.uy-y*p.ux, along = x*p.ux+y*p.uy;
      const d2 = right*right + (along-clamp(along,0,p.length))**2;
      if (d2 >= best) continue;
      best = d2;
      offset[j*nx+i] = right-centre;
    }
    if (village && j*cell<120) {
      const x=i*cell, y=j*cell;
      offset[j*nx+i]=farmOffset(x,y,mainRoad(x,y));
    }
  }
  // Fade under the vegetation block on the elevation-only terrain.
  // Snow and damp soil fringe only the actual foot of the bank.
  function coverage(x,y,d,wood) {
    if ((d<=-5.6 || d>=3.5) && !(village && laneBounds(x,y))) return 0;
    const broken = vnoise(x*.36,y*.36)-.5;
    if (village && y<120) {
      const main=mainRoad(x,y);
      const lane=farmOffset(x,y,main);
      const path=1-smooth(1.15,2.48,Math.abs(lane)+.56*broken);
      const road=1-smooth(1.8,3.24,Math.abs(main)+.48*broken);
      const toe=1-smooth(.45,1.52+.61*broken,Math.abs(main+centre));
      return Math.max(.83*path,road,.5*toe*smooth(96,103,y))*(1-.64*smooth(0,1,wood));
    }
    const road = 1-smooth(1.8,3.24,Math.abs(d)+.48*broken);
    const toe = 1-smooth(.45,1.52+.61*broken,Math.abs(d+centre));
    const ends = scenario === 'lanzerath' ? 1 : smooth(0,14,Math.min(y-first.ay,last.by-y));
    return Math.max(road,.5*toe)*ends*(1-.64*smooth(0,1,wood));
  }
  return {offset, coverage, ditch, village};
}

// Ground coordinates are in metres. The two worn strips wander together,
// buried here and there by later snowfall. No moving tread or unit traces.
export const WINTER_ROAD_GLSL = `
void winterRoad(vec2 p, float fw, float d, float mask, inout vec3 alb, inout vec3 n, inout float wet) {
  float drift = vn(p*.053+11.)-.5;
  float melt = vn(p*.148)-.5;
  float grit = grain(p*3.2,fw*3.2);
  float slush = grain(p*.94,fw*.94);
  vec3 gravel = u_soil*.92;
  vec2 stones = vec2(0.);
  float fleck = grit*.35;
  if (u_scans) {
    gravel = mix(diffuseAt(p*.38,5.)*.82,diffuseAt(p*.26,2.),.32);
    stones = normalAt(p*.38,5.);
    fleck = diffuseAt(p*.083,10.).g-.53;
  }
  float across = d+.92*drift+.21*melt+.053*slush+.044*grit;
  float wheel = abs(abs(across)-.82);
  float pressure = 1.-smoothstep(.06,.48+.2*fw,wheel);
  float old = 1.-smoothstep(.08,.63,abs(abs(d-.53-drift)-.77));
  float streak = grain(vec2(across*3.8,(p.x-p.y)*.5),fw*3.8);
  float thaw = smoothstep(-.23,.21,.46*drift-melt-.22*slush);
  float bare = .37*melt+.19*slush+.18*grit+.67*fleck+.21*streak;
  float rut = (1.-smoothstep(.075,.19+.28*fw,wheel))*(1.-smoothstep(.15,.6,fw))*thaw;
  float bank = smoothstep(1.55,2.57,abs(d)+.45*bare);
  float snow = smoothstep(-.34,.38,.06+bare+.19*bank-(.1+.16*thaw)*pressure-.12*rut-.08*old);
  vec3 packedSnow = vec3(.76,.76,.75)+vec3(.14*slush+.32*fleck+.095*grit+.07*streak);
  vec3 road = mix(gravel*(1.-.1*rut+.13*melt+.096*grit),packedSnow,snow);
  // Scraps of brown grass and refrozen slush where the bank meets the verge.
  float toe = smoothstep(2.25,3.32,-d);
  road = mix(road,mix(gravel,packedSnow,smoothstep(-.11,.26,bare+.12*melt)),toe);
  float strength = clamp(mask+mask*(1.-mask)*1.35*(slush+grit+fleck),0.,1.);
  alb = mix(alb,road,strength);
  float height = .058*bank-.019*pressure-.026*rut+.035*bare+.016*streak;
  vec3 roadN = normalize(v_n+vec3(.66*stones*(1.-snow),0.));
  n = normalize(mix(n,bump(roadN,v_w,height,1.),strength));
  wet = strength*(.11+.27*rut+.19*pressure)*(1.-snow);
}
`;
