// Tank ruts and, on snow, infantry tracks darken the underlying terrain
// material. Render a local, top-down mask so the tracks follow hills,
// meet the waterline and receive the same shadows as the surrounding ground.
import { M, SCENE, tNow } from './state.js';
import { gl, compile } from './gl.js';
import { cam } from './camera.js';
import { BV } from './beliefs.js';
import { GAITS } from './sprites.js';
import { rideAt } from './horses.js';
import { aboardAt } from './vehicles.js';
import { footfalls } from './footfalls.js';

const SIZE = 1024, UNIT = 14;
const vs = `#version 300 es
layout(location=0) in vec4 a_start; // x, y, time, hull bearing
layout(location=1) in vec4 a_end;
layout(location=2) in vec2 a_track; // offset from centre, half width including soft edges
uniform vec3 u_area;
uniform float u_time;
uniform vec2 u_coverage; // world metres per texel, distance fade
out vec3 v;
void main() {
  // Collapse future segments and clip the active one at the vehicle's
  // current pose. The tracks end at its axle even during a turn or seek.
  vec4 p=gl_VertexID>1 ? a_end : a_start;
  if (u_time<=a_start.z) p=a_start;
  else if (u_time<a_end.z && gl_VertexID>1) {
    float f=(u_time-a_start.z)/(a_end.z-a_start.z);
    float turn=mod(a_end.w-a_start.w+3.14159265,6.28318531)-3.14159265;
    p=vec4(mix(a_start.xy,a_end.xy,f),u_time,a_start.w+f*turn);
  }
  // Both segments at a sample use the very same cross-section. The
  // hull bearing is more accurate than differencing rounded positions.
  float side=2.*float(gl_InstanceID&1)-1.;
  float edge=2.*float(gl_VertexID&1)-1.;
  // Cover at least one texel on either side of the centreline. Reduce
  // opacity by the same ratio so a distant thin track stays continuous.
  float width=max(a_track.y,u_coverage.x);
  vec2 xy=p.xy+vec2(-sin(p.w),cos(p.w))*(side*a_track.x+edge*width);
  gl_Position=vec4((xy-u_area.xy)*u_area.z,0.,1.);
  v=vec3(edge,p.z,u_coverage.y*a_track.y/width);
}`;
const fs = `#version 300 es
precision highp float;
uniform float u_time;
in vec3 v;
out vec4 o;
void main() {
  float age=u_time-v.y;
  if(age<0. || age>180.) discard;
  float rut=(1.-smoothstep(0.,1.,abs(v.x)))*v.z;
  o=vec4(rut*(1.-smoothstep(65.,180.,age)),0.,0.,1.);
}`;

const bootVS = `#version 300 es
layout(location=0) in vec4 a_contact; // x, y, time, bearing
layout(location=1) in float a_shape;
uniform vec3 u_area;
uniform float u_time;
uniform vec2 u_coverage;
out vec4 v;
void main() {
  float age=u_time-a_contact.z;
  if (age<0. || age>180.) { gl_Position=vec4(2.,2.,0.,1.); return; }
  bool crawl=abs(a_shape)>1.5;
  vec2 size=crawl ? vec2(.42,.35) : vec2(.215,.112);
  // A distant print shrinks below a texel. Keep its centre visible at
  // lower contrast so a file of men leaves a broken, soft line.
  vec2 extent=max(size,vec2(1.32*u_coverage.x));
  vec2 corner=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.;
  float a=a_contact.w+(crawl ? 0. : a_shape*.105);
  vec2 along=vec2(cos(a),sin(a));
  vec2 xy=a_contact.xy+mat2(along,vec2(-along.y,along.x))*(corner*extent);
  gl_Position=vec4((xy-u_area.xy)*u_area.z,0.,1.);
  v=vec4(corner,a_shape,sqrt(size.y/extent.y)*u_coverage.y*(1.-smoothstep(65.,180.,age)));
}`;
const bootFS = `#version 300 es
precision highp float;
in vec4 v;
out vec4 o;
float oval(vec2 p,vec2 radius) {
  return 1.-smoothstep(.38,1.,length(p/radius));
}
void main() {
  vec2 q=vec2(v.x,v.y*sign(v.z));
  float impression;
  if(abs(v.z)>1.5) {
    float drag=oval(q,vec2(1.,.79));
    float arm=oval(q-vec2(.2,.64),vec2(.55,.34));
    impression=max(.61*drag,.84*arm);
  } else {
    // The outside edge of the sole connects the heel and ball. Powder
    // under the arch is displaced less than at the point of contact.
    float toe=oval(q-vec2(.29,-.03),vec2(.69,.86));
    float heel=oval(q+vec2(.51,.01),vec2(.43,.77));
    float arch=oval(q-vec2(-.09,.15),vec2(.74,.58));
    impression=max(max(toe,heel),.72*arch);
  }
  o=vec4(impression*v.w,0.,0.,1.);
}`;

let tank, boot, mask, fbo, area;
function init() {
  mask=gl.createTexture();
  gl.activeTexture(gl.TEXTURE0+UNIT);
  gl.bindTexture(gl.TEXTURE_2D,mask);
  gl.texStorage2D(gl.TEXTURE_2D,1,gl.R8,SIZE,SIZE);
  gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_S,gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_T,gl.CLAMP_TO_EDGE);
  gl.activeTexture(gl.TEXTURE0);
  fbo=gl.createFramebuffer();
  gl.bindFramebuffer(gl.FRAMEBUFFER,fbo);
  gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,mask,0);
  gl.bindFramebuffer(gl.FRAMEBUFFER,null);
}

function instances(vertex,fragment,sizes,divisor) {
  const vao=gl.createVertexArray(), buffer=gl.createBuffer();
  gl.bindVertexArray(vao);
  gl.bindBuffer(gl.ARRAY_BUFFER,buffer);
  const stride=sizes.reduce((a,b)=>a+b,0)*4;
  let offset=0;
  for (let i=0;i<sizes.length;i++) {
    gl.enableVertexAttribArray(i);
    gl.vertexAttribPointer(i,sizes[i],gl.FLOAT,false,stride,offset);
    gl.vertexAttribDivisor(i,divisor);
    offset+=sizes[i]*4;
  }
  gl.bindVertexArray(null);
  return {...compile(vertex,fragment),vao,buffer};
}

function runningGear(v,i) {
  const width=v?.hull?.width_m;
  if (v?.class!=='tank' || !Number.isFinite(width) || width<=0) return [];
  // Older replays have no shape hint. buildVehicles has already resolved
  // the hull type and dimensions for the mesh, including the Mark I's
  // sponsons, which extend well outside its tracks.
  const spec=M.vx?.spec?.[i];
  const rhombus=spec?.kind==='rhomboid' || v.shape==='rhomboid';
  const shoe=rhombus ? .52 : spec?.tw ?? width*.16;
  const offset=rhombus ? Math.min(width/2-.45,1.6)-shoe/2 : (width-shoe)/2;
  if (!(offset>0 && shoe>0 && Number.isFinite(shoe))) return [];
  return [[1+i*5,offset,Math.min(offset*.85,shoe*1.1)]];
}

// Cache one time window. Split sharp turns into arcs using the replay's
// shortest angular interpolation, including pivots without forward motion.
function updateBatch(start) {
  const data=[], rows=M.ptrack;
  const ids=M.platforms.flatMap(runningGear);
  for (let i=1; i<rows.length; i++) {
    const a=rows[i-1], b=rows[i];
    if (!Number.isFinite(a?.[0]) || !Number.isFinite(b?.[0])) continue;
    if (b[0]<start-180) continue;
    if (a[0]>start+45) break;
    if (!(b[0]>a[0]) || b[0]-a[0]>10) continue;
    for (const [offset,centre,width] of ids) {
      let x=a[offset], y=a[offset+1], t=a[0], angle=a[offset+2];
      const u=b[offset], v=b[offset+1], next=b[offset+2];
      if (![x,y,u,v,angle,next].every(Number.isFinite)) continue;
      const d2=(x-u)**2+(y-v)**2;
      if (d2>=1600 || (d2<=.003 && angle===next)) continue;
      let turn=(next-angle)%(2*Math.PI);
      if (turn>Math.PI) turn-=2*Math.PI;
      if (turn<-Math.PI) turn+=2*Math.PI;
      const n=Math.max(1,Math.ceil(Math.abs(turn)/.3));
      for (let j=1; j<n; j++) {
        const f=j/n, nx=a[offset]+(u-a[offset])*f, ny=a[offset+1]+(v-a[offset+1])*f;
        const nt=a[0]+(b[0]-a[0])*f, heading=a[offset+2]+turn*f;
        data.push(x,y,t,angle,nx,ny,nt,heading,centre,width);
        x=nx; y=ny; t=nt; angle=heading;
      }
      data.push(x,y,t,angle,u,v,b[0],next,centre,width);
    }
  }
  SCENE.ruts={ rows, length:rows.length, platforms:M.platforms, start, count:data.length/10 };
  if (!data.length) return;
  // Each segment draws two separate strips, one for each track.
  if (!tank) tank=instances(vs,fs,[4,4,2],2);
  gl.bindBuffer(gl.ARRAY_BUFFER,tank.buffer);
  gl.bufferData(gl.ARRAY_BUFFER,new Float32Array(data),gl.DYNAMIC_DRAW);
}

function bootBatch(start) {
  let batch=SCENE.boots;
  if (batch?.start!==start || batch.times!==M.T) {
    const passengers=M.platforms?.length || M.hs || M.airlift || M.care?.length;
    const data=footfalls(M,start-180,start+45,GAITS,passengers ? offGround : null);
    let first=Infinity, last=-Infinity;
    for (let i=2; i<data.length; i+=5) {
      first=Math.min(first,data[i]); last=Math.max(last,data[i]);
    }
    batch=SCENE.boots={start,times:M.T,count:data.length/5,first,last};
    if (!data.length) return 0;
    if (!boot) boot=instances(bootVS,bootFS,[4,1],1);
    gl.bindBuffer(gl.ARRAY_BUFFER,boot.buffer);
    gl.bufferData(gl.ARRAY_BUFFER,data,gl.DYNAMIC_DRAW);
  }
  return tNow<batch.first || tNow>=batch.last+180 ? 0 : batch.count;
}

function offGround(i,t) {
  return aboardAt(i,t) || M.hs && rideAt(i,t).raise ||
    M.airlift?.patient===i && t>=M.airlift.boarded ||
    M.care?.some(r=>r.patient===i && t>=r.pickup_s && t<(r.release_s ?? Infinity));
}

function draw(pass,count,radius) {
  gl.useProgram(pass.p);
  gl.uniform3fv(pass.u.u_area,area); gl.uniform1f(pass.u.u_time,tNow);
  gl.uniform2f(pass.u.u_coverage,2*radius/SIZE,Math.min(1,(950-cam.distance)/325));
  gl.bindVertexArray(pass.vao);
  gl.drawArraysInstanced(gl.TRIANGLE_STRIP,0,4,count);
}

function maskRadius(d) {
  if (SCENE.season===3) {
    // Resolve the heel at close range. Quantised changes avoid swimming
    // as the view eases in and out. Leave room for oblique aerial views.
    let r=6;
    while (r<1.14*d && r<768) r*=1.36;
    return Math.min(768,r);
  }
  return d<52 ? 68 : d<120 ? 148 : d<196 ? 216 : d<390 ? 340 : d<600 ? 496 : 768;
}

export function renderTracks() {
  area=null;
  if (!cam.field || cam.distance>=950 || !SCENE || !M || !Number.isFinite(tNow) || BV.on) return;
  const start=45*Math.floor(tNow/45);
  const prints=SCENE.season===3 ? bootBatch(start) : 0;
  let count=0;
  if (M.platforms?.length && M.ptrack?.length) {
    const old=SCENE.ruts;
    if (old?.start!==start || old.rows!==M.ptrack || old.length!==M.ptrack.length ||
        old.platforms!==M.platforms) updateBatch(start);
    count=SCENE.ruts.count;
  }
  if (!count && !prints) return;
  if (!mask) init();
  // Snap to the texel grid to keep fine tracks still during the pan.
  const radius=maskRadius(cam.distance);
  const snap=x=>Math.round(x*SIZE/(2*radius))*2*radius/SIZE;
  area=[snap(cam.tx),snap(cam.ty),1/radius];
  gl.bindFramebuffer(gl.FRAMEBUFFER,fbo);
  gl.viewport(0,0,SIZE,SIZE);
  gl.disable(gl.DEPTH_TEST);
  gl.enable(gl.BLEND); gl.blendEquation(gl.MAX);
  gl.clearColor(0,0,0,0); gl.clear(gl.COLOR_BUFFER_BIT);
  if (count) draw(tank,count*2,radius);
  if (prints) draw(boot,prints,radius);
  gl.bindVertexArray(null);
  gl.blendEquation(gl.FUNC_ADD); gl.disable(gl.BLEND);
  gl.bindFramebuffer(gl.FRAMEBUFFER,null);
}

export function bindTracks(program) {
  gl.uniform3fv(program.u.u_trackArea,area || [0,0,0]);
  // The terrain pass always binds a complete 2D albedo texture on unit 0.
  gl.uniform1i(program.u.u_tracks,area ? UNIT : 0);
  if (!area) return;
  gl.activeTexture(gl.TEXTURE0+UNIT);
  gl.bindTexture(gl.TEXTURE_2D,mask);
  gl.activeTexture(gl.TEXTURE0);
}
