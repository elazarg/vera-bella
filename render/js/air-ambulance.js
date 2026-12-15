// Original civil rescue helicopter. Local axes are forward, port, up.
// Build the rigid parts once. The two render passes share the same poses.
import { gl } from './gl.js';
import { MeshBuilder, Rz, Ry, T, S3, mul34, meshVAO } from './mesh.js';
import { smooth } from './math.js';

const white = [0.96, 0.94, 0.82], orange = [0.96, 0.245, 0.046], amber = [1, 0.67, 0.085];
const steel = [0.29, 0.33, 0.35], coal = [0.085, 0.11, 0.138], glass = [0.092, 0.235, 0.298];
const rubber = [0.04, 0.052, 0.063], blue = [0.06, 0.31, 0.43];
const solid = { bottom: true };
const pair = [-1, 1];
const pipe = (m, a, b, r, color) => m.tube(a, b, r, r, 10, color);
const join = (...m) => m.reduce(mul34);
const cached = new Map(), parts = [];
function part(build, transform) {
  let vao = cached.get(build);
  if (!vao) {
    const m = new MeshBuilder();
    build(m.mat(7));
    vao = meshVAO(m.data());
    cached.set(build, vao);
  }
  const a = transform;
  parts.push([vao, new Float32Array([a[0],a[4],a[8],0, a[1],a[5],a[9],0, a[2],a[6],a[10],0, a[3],a[7],a[11],1])]);
}

function field(m) {
  // Matte practice pad, perimeter paint and four inset marker lights.
  m.tube([0,0,-0.045], [0,0,0.013], 6.55, 6.5, 80, [0.27,0.31,0.31]);
  const pt = (r,i) => [r*Math.cos(i*Math.PI/48), r*Math.sin(i*Math.PI/48), 0.024];
  for (let i=0;i<96;i++) {
    m.quad(pt(5.95,i),pt(6.09,i),pt(6.09,i+1),pt(5.95,i+1),white);
    if(i%8<4) m.quad(pt(6.23,i),pt(6.42,i),pt(6.42,i+1),pt(6.23,i+1),amber);
  }
  for (const side of pair) {
    const y = side*1.25;
    m.box(-2.25,2.25,y-0.23,y+0.23,0.022,0.029,white,0);
    for (const x of [-4.38,4.38]) {
      m.tube([x,side*4.38,0.015],[x,side*4.38,0.072],0.12,0.105,10,steel);
      m.tube([x,side*4.38,0.072],[x,side*4.38,0.125],0.08,0.068,10,amber);
    }
  }
  m.box(-0.24,0.24,-1.03,1.03,0.022,0.029,white,0);
}

// Compound curves on the nose, with divided glazing and a solid chin.
function canopy(m) {
  const sections = [[1.19,1.09,1.47,1.04],[1.83,1.06,1.44,0.99],[2.38,0.94,1.35,0.86],
    [2.85,0.76,1.22,0.63],[3.12,0.48,1.13,0.37],[3.22,0.06,1.12,0.07]];
  const ring = ([x,w,z,h]) => Array.from({length:24},(_,j) => {
    const a = j*Math.PI/12, curve = v => Math.sign(v)*Math.abs(v)**0.72;
    return [x,w*curve(Math.cos(a)),z+h*curve(Math.sin(a))];
  });
  const rings = sections.map(ring);
  for(let i=1;i<rings.length;i++) {
    const a=rings[i-1], b=rings[i];
    for(let j=0;j<24;j++) {
      const n=(j+1)%24, window = (j>=22 || j<14) && i<=4;
      const painted = j>=15 && j<=20 ? orange : white;
      m.quad(a[j],a[n],b[n],b[j],window ? glass : painted);
    }
    for(const j of [6,14,22]) pipe(m,a[j],b[j],0.036,coal);
  }
  for(const i of [0,1,4]) {
    const r=rings[i];
    for(let j=-2;j<14;j++) pipe(m,r[(j+24)%24],r[(j+25)%24],0.036, i===0?white:coal);
  }
  m.cap(rings.at(-1),white,1);
  m.box(2.93,3.24,-0.23,0.23,0.91,1.09,coal,0.05,solid);
  for(const s of pair) pipe(m,[3.22,s*0.11,1],[3.26,s*0.11,1],0.063,white);
}

function cabin(m) {
  // Hull around a recessed patient bay. The two panels on the starboard
  // side slide apart. Keep the centre hollow so the litter fits inside.
  m.box(-1.82,1.58,-1.01,1.01,0.38,0.77,orange,0.15,solid);
  m.box(-1.54,1.34,-1.07,1.07,2.03,2.5,white,0.17,solid);
  m.box(-1.5,1.3,0.95,1.09,0.68,2.25,orange,0.045,solid);
  m.box(-1.47,1.31,0.89,0.94,0.76,2.08,coal,0.02,solid);
  m.box(-1.66,-1.29,-1.05,1.03,0.63,2.3,white,0.07,solid);
  m.box(1.26,1.35,-1.035,1,0.68,2.23,coal,0.03,solid);
  m.box(-1.29,1.26,-1.04,0.92,0.7,0.78,steel,0.02,solid);
  for(const x of [-0.71,0.65]) m.box(x-0.48,x+0.48,1.08,1.105,1.19,1.94,glass,0.02,solid);
  m.box(-1.41,1.27,1.083,1.105,0.93,1.1,white,0.005,solid);
  m.box(-1.56,1.31,-1.12,-1.03,2.04,2.14,coal,0.025,solid);
  canopy(m);
  // Aft fairing, engine cowls and exhausts.
  m.tube([-2.94,0,1.68],[-1.46,0,1.45],0.4,1.04,20,orange);
  for (const s of pair) {
    const y=s*0.46;
    m.box(-1.79,0.92,y-0.4,y+0.4,2.28,2.89,orange,0.18,solid);
    m.tube([-2.05,y,2.61],[-1.5,y,2.61],0.219,0.238,16,steel);
    pipe(m,[-2.058,y,2.61],[-2.045,y,2.61],0.167,rubber);
    m.box(0.79,0.943,y-0.24,y+0.24,2.5,2.76,coal,0.046,solid);
    for(let j=0;j<5;j++) {
      const x=-1.3+j*0.115;
      pipe(m,[x,s*0.856,2.54],[x+0.075,s*0.856,2.74],0.022,coal);
    }
    // Skids, braces, step and navigation lamps.
    const a=s*1.14;
    pipe(m,[-1.88,a,0.068],[1.82,a,0.068],0.064,coal);
    pipe(m,[1.82,a,0.068],[2.12,a,0.25],0.064,coal);
    for (const x of [-1.17,1.04]) pipe(m,[x,a,0.11],[x,s*0.69,0.58],0.061,steel);
    pipe(m,[1.07,s*1.06,2.16],[1.07,s*1.15,2.16],0.055,s<0?[0.12,0.82,0.32]:[1,0.06,0.02]);
  }
  // Tapered boom, fin, horizontal tail and identification bands.
  m.tube([-7.41,0,2.13],[-2.33,0,1.67],0.146,0.468,14,white);
  for(const x of [-5.98,-5.48,-4.98]) {
    const z=x=>2.13-(x+7.41)*0.09, r=x=>0.154+(x+7.41)*0.063;
    m.tube([x,0,z(x)],[x+0.23,0,z(x+0.23)],r(x),r(x+0.23),14,orange);
  }
  m.prismY([[-7.72,1.24],[-7.37,1.24],[-6.58,2.16],[-7.24,3.55],[-7.75,3.55],[-7.39,2.07]],-0.088,0.088,orange);
  m.box(-7.75,-7.22,-0.098,0.098,3.42,3.57,amber,0.025,solid);
  m.box(-6.19,-5.67,-1.57,1.57,2.04,2.13,orange,0.03,solid);
  pipe(m,[-7.32,-0.32,2.21],[-7.32,0.18,2.21],0.11,steel);
  pipe(m,[0,0,2.55],[0,0,3.35],0.108,steel);
  pipe(m,[0,0,3.03],[0,0,3.12],0.32,coal);
}

function panel(m) {
  m.box(0,1.3,-1.14,-1.06,0.73,2.06,orange,0.037,solid);
  m.box(0.11,1.17,-1.16,-1.14,1.31,1.94,coal,0.015,solid);
  m.box(0.15,1.13,-1.17,-1.15,1.35,1.9,glass,0.01,solid);
  m.box(0,1.3,-1.15,-1.14,0.89,1.14,white,0.001,solid);
  m.box(0.08,0.28,-1.19,-1.14,1.2,1.25,coal,0.01,solid);
}

function mainRotor(m) {
  for(let k=0;k<4;k++) {
    m.push(Rz(k*Math.PI/2));
    pipe(m,[0,0,0],[0.72,0,0.025],0.056,steel);
    m.box(0.64,5.59,-0.105,0.105,0,0.041,coal,0.01,solid);
    m.box(5.59,5.92,-0.105,0.105,0,0.041,amber,0.01,solid);
    m.pop();
  }
  pipe(m,[0,0,-0.04],[0,0,0.14],0.191,white);
}

function tailRotor(m) {
  for(let k=0;k<3;k++) {
    m.push(Ry(k*2*Math.PI/3));
    m.box(0,0.82,-0.023,0.023,-0.06,0.06,coal,0.01,solid);
    m.box(0.64,0.75,-0.027,0.027,-0.062,0.062,white,0.005,solid);
    m.pop();
  }
  pipe(m,[0,-0.08,0],[0,0.06,0],0.09,amber);
}

// Powered litter tray. Its rails come out at cabin height, lower to the
// handles, then retract with the bed. End positions match the pose in frame.js.
function tray(m) {
  m.box(-1,1,-0.33,0.33,-0.043,0,steel,0.012,solid);
  for (const side of pair) pipe(m,[-1,side*0.32,0],[1,side*0.32,0],0.019,amber);
}
function rail(m) { m.box(-0.042,0.042,-1,0,-0.035,0.035,steel,0.009,solid); }
function lift(m) { m.box(-0.035,0.035,-0.04,0.04,-1,0,blue,0.012,solid); }

export function buildAmbulance(f, data, t, floor, dec, shadow, mapped) {
  parts.length = 0;
  if (!f) return;
  const [x,y] = data.pad;
  part(field, join(T(x,y,floor(x,y)),Rz(Math.PI/2)));
  if (!f.pose) return;
  const p=f.pose, ground=floor(p.x,p.y);
  const body=join(T(p.x,p.y,ground+0.021+p.altitude), Rz(Math.PI/2), Ry(-p.pitch));
  part(cabin, body);
  part(mainRotor, join(body,T(0,0,3.32),Rz(t*29.2)));
  part(tailRotor, join(body,T(-7.32,-0.32,2.21),Ry(-t*83.7)));
  for(const s of pair) part(panel,join(body,T(s*1.28*f.door,0,0),S3(s,1,1)));
  if (f.phase === 'Loading') {
    const slide = smooth(0.32,1,f.load);
    const h = 0.775 * smooth(0,0.32,f.load), extension = 3.6 * (1-slide);
    part(tray, join(body,T(0,-extension,h)));
    for (const side of pair) {
      const end = join(body,T(0.73*side,0,0.715));
      if (extension > 0.001) part(rail,join(end,S3(1,extension,1)));
      if (h < 0.675) part(lift,join(end,T(0,-extension,0),S3(1,1,0.715-h)));
    }
  }
  if (!mapped) dec.push(p.x,p.y,ground+0.034,1.5+p.altitude,0,3.15,-1.65,0,
    shadow.u0,shadow.v0,shadow.u1,shadow.v1,1,1,1,0.7/(1+p.altitude*0.25));
}

export function drawAmbulance(p, depth=false) {
  if (!parts.length) return;
  gl.uniform1f(p.u.u_zoff,0);
  gl.uniform1f(p.u.u_phase,0);
  if (!depth) {
    gl.uniform4f(p.u.u_veh,0,0,0,0);
    gl.uniform4f(p.u.u_wear,0,0,0,1);
  }
  for(const [v,model] of parts) {
    gl.uniformMatrix4fv(p.u.u_model,false,model);
    gl.bindVertexArray(v.vao);
    gl.drawArrays(gl.TRIANGLES,0,v.count);
  }
  gl.bindVertexArray(null);
}
