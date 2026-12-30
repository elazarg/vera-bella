// Scraped tank emplacements. Use the recorded thickness at half height,
// with loose soil spreading out below the shoulders. Keep the crest and
// the ends on the authored wall.
import { clamp, smooth, vnoise } from './math.js';

// Half-section [fraction of half thickness, fraction of loose spill, height].
const profile = [[0,0,1],[.34,0,.928],[.69,0,.747],[1,0,.5],
  [1,.29,.225],[1,.62,.072],[1,1,0]];

// groundZ interpolates four heights. The rendered surface is two flat
// triangles split across the other diagonal. Account for that difference
// at the foot, especially where El Firdan steps up from the canal.
function footCorrection(x,y,{cell,nx,ny,height},ex) {
  const fx = clamp(x/cell,0,nx-1.001), fy = clamp(y/cell,0,ny-1.001);
  const i = Math.floor(fx), j = Math.floor(fy), k = i+nx*j;
  const u = fx-i, v = fy-j;
  const twist = height[k]-height[k+1]-height[k+nx]+height[k+nx+1];
  return ex*twist*Math.min(u*v,(1-u)*(1-v));
}

export function bermRows(w, length, groundZ, joinedA, joinedB, terrain, ex) {
  const ux = (w.bx-w.ax)/length, uy = (w.by-w.ay)/length;
  const width = Math.max(.08,w.th*.5), spill = Math.min(1.17,.54*w.hgt);
  const steps = Math.min(320, Math.ceil(length/clamp(width*.48,.57,.96)));
  const taper = Math.min(length/4,width*1.8);
  const seed = 7*vnoise(w.ax*.47,w.ay*.47);
  return Array.from({length:steps+1}, (_,i) => {
    // Near a shared endpoint, let the two shoulders overlap. Keep the
    // rounded run-out at a free end inside the length of the wall.
    let u = length*i/steps;
    if (joinedA && i===1) u = .14;
    if (joinedB && i===steps-1) u = length-.14;
    const end = smooth(0,joinedA ? .14 : taper,u)*smooth(0,joinedB ? .14 : taper,length-u);
    const x = w.ax+ux*u, y = w.ay+uy*u, z = groundZ(x,y);
    const swell = vnoise(x*.61+13,y*.61)-.5;
    const rough = vnoise(x*1.85,y*1.85)-.5;
    const crown = w.hgt*end*(1+.065*swell+.042*rough);
    const lean = width*(.21*swell+.065*rough);
    const points = [];
    const left = vnoise(x*1.41-4,y*1.41)-.5, right = vnoise(x*1.41+4,y*1.41)-.5;
    for (let j=1-profile.length; j<profile.length; j++) {
      const [core,loose,h] = profile[Math.abs(j)], side = Math.sign(j);
      const wash = side<0 ? left : right;
      const skirt = spill*loose*(1+.41*wash+.26*rough);
      const off = (lean+side*(core*width*(1+.11*wash)+skirt))*(.33+.67*Math.sqrt(end));
      const px = x-uy*off, py = y+ux*off;
      const clods = vnoise(px*3.5,py*3.5)-.5;
      const height = crown*h*(1+(1-h)*(.68*clods+.26*wash));
      const toe = 1-smooth(0,.58,h*end);
      const base = groundZ(px,py)-toe*footCorrection(px,py,terrain,ex);
      points.push({pos:[px,py,base+height-.09*toe*toe],uv:[u+seed,height,1.4375]});
    }
    return {x,y,z,crown,points,berm:true};
  });
}
