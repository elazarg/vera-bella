// Field camera foreground. Scatter is stable in world space, and the same
// terrain masks that colour the map control where plants can grow.
import { BIO, M, SCENE, TER, tNow } from './state.js';
import { TUNE } from './config.js';
import { VP, cam, sunDir } from './camera.js';
import { gl, compile, MSAA } from './gl.js';
import { HAZE_GLSL, SHADOW_GLSL } from './shaders.js';
import { bindShadow } from './shadow.js';
import { haze, foliage } from './environment.js';
import { deckHeight } from './bridge-layout.js';
import { clamp, h3, smooth, vnoise } from './math.js';

const vs = `#version 300 es
layout(location=0) in vec4 root;
layout(location=1) in vec4 plant;
uniform mat4 u_vp;
uniform vec3 u_eye, u_wind;
uniform sampler2D u_ground;
uniform vec2 u_invSize, u_cover;
uniform bool u_snow;
out vec2 uv;
out vec3 world;
out vec3 tone;
out float climb;
flat out float relief;
flat out int blade;
const vec2 corners[6]=vec2[](vec2(0,0),vec2(1,0),vec2(1,1),vec2(1,1),vec2(0,1),vec2(0,0));
const vec2 stalk[9]=vec2[](vec2(-1,0),vec2(1,0),vec2(.68,.62),vec2(.68,.62),vec2(-.68,.62),vec2(-1,0),vec2(-.68,.62),vec2(.68,.62),vec2(0,1));
void main(){
  float seed=plant.x;
  float height=root.w;
  float d=length(root.xyz-u_eye);
  relief=1.-.84*smoothstep(13.,45.,d);
  float phase=dot(root.xy,vec2(.91,.54)) + u_wind.z;
  vec2 wind=u_wind.xy*(.045+.035*sin(phase)+.018*sin(phase*1.9+seed*7.));
  float y, tint;
  vec2 off;
  if(gl_VertexID<12) {
    // Two intersecting sprays from a scanned atlas, with different cuts.
    blade=0;
    float angle=seed*6.283185+float(gl_VertexID/6)*1.5708;
    vec2 c=corners[gl_VertexID%6];
    vec4 rect=fract(seed*14.+float(gl_VertexID/6)*.5)>.5 ?
      vec4(.19,.739,.504,.883) : vec4(.58,.746,.82,.852);
    uv=mix(rect.xw,rect.zy,c);
    y=c.y;
    tint=.74+fract(seed*147.6)*.52;
    // Each patch thins at its own distance, following the same variation
    // in growth as the stems. A shared horizon gives the grass a hard edge.
    // From above, fade the crossed cards before they read as little Xs.
    float reach=plant.w;
    float lookDown=clamp((u_eye.z-root.z)/max(d,.1),0.,1.);
    height*=u_cover.x*(1.-smoothstep(.41*reach,reach,d))*(1.-smoothstep(.41,.78,lookDown));
    off=vec2(cos(angle),sin(angle))*(c.x-.5)*height*(2.19+seed*.97)*(.72+.28*relief);
  } else {
    // Curved, tapered leaves stand above the sprays and catch grazing sun.
    blade=1;
    float id=float((gl_VertexID-12)/9);
    float a=seed*18.+id*2.4;
    vec2 axis=vec2(cos(a),sin(a));
    vec2 c=stalk[(gl_VertexID-12)%9];
    y=c.y;
    float k=fract(seed*16.23+id*.67);
    height*=u_cover.y*(.65+.89*k)*(1.-smoothstep(9.,18.,d));
    off=axis*(.16+.36*y*y)*height+vec2(axis.y,-axis.x)*c.x*min(.008,height*.037);
    tint=.76+.54*fract(k*4.67);
    uv=vec2(0.);
  }
  climb=y;
  world=root.xyz+vec3(off+wind*y*y*height,y*height-.022);
  float straw=clamp(plant.y+float(blade)*fract(seed*10.4)*.32,0.,1.);
  tone=mix(vec3(.285,.345,.146),vec3(.624,.545,.319),straw)*tint*plant.z;
  if (u_snow) tone=mix(vec3(.39,.313,.25),vec3(.63,.57,.45),seed)*tint;
  // Pick up the colour of this particular patch of crop, soil or snow
  // from the same baked map as the terrain. Leave the fine leaves alone.
  if (blade==0) {
    vec2 p=root.xy*u_invSize;
    vec3 ground=textureLod(u_ground,vec2(p.x,1.-p.y),1.).rgb;
    tone=mix(tone,ground,(1.-relief)*(u_snow ? .42 : .75));
  }
  gl_Position=u_vp*vec4(world,1.);
}`;
const fs = `#version 300 es
precision highp float;
uniform sampler2D u_grass;
uniform vec3 u_sun, u_sunCol, u_amb;
uniform bool u_msaa;
in vec2 uv;
in vec3 world;
in vec3 tone;
in float climb;
flat in float relief;
flat in int blade;
out vec4 o;
${HAZE_GLSL}
${SHADOW_GLSL}
void main(){
  float a=1., light=1.;
  if(blade==0) {
    vec4 s=texture(u_grass,uv);
    a=clamp((s.a-.255)*2.5,0.,1.)*(.56+.44*relief);
    if(a<.04 || (!u_msaa && a<.48)) discard;
    light=clamp(dot(s.rgb,vec3(.9,2.1,.5))/max(.1,s.a),.48,1.64);
  }
  float sh=shadowAt(world,vec3(0,0,1));
  // Reduce contrast as individual stems fall below one pixel.
  light=mix(.94,light,relief);
  float ao=mix(.85,mix(.36,1.12,smoothstep(.0,1.,climb)),relief);
  vec3 col=tone*light*ao*(u_amb + u_sunCol*sh*(.40+.39*u_sun.z));
  col+=u_sunCol*sh*pow(climb,5.)*vec3(.105,.094,.056)*relief;
  o=vec4(haze(col),u_msaa ? a : 1.);
}`;

// Place roots directly on the rendered triangles (the diagonal goes from
// bottom-right to top-left), so they stay grounded even on steep banks.
function soil(x,y) {
  const t=TER, fx=x/t.cell, fy=y/t.cell, i=Math.floor(fx), j=Math.floor(fy);
  const u=fx-i, v=fy-j, n=t.nx, k=i+j*n, h=t.height;
  if (i<0 || j<0 || i+1>=n || j+1>=t.ny || t.water?.[k]>.03) return NaN;
  if (t.decks && deckHeight(t.decks,x,y)!=null) return NaN;
  const z=u+v<1 ? (1-u-v)*h[k]+u*h[k+1]+v*h[k+n] :
    (u+v-1)*h[k+n+1]+(1-v)*h[k+1]+(1-u)*h[k+n];
  return z*TUNE.zEx;
}

// Only nearby segments matter. Index them by metre so a long trench does
// not add a scan through every segment to every blade.
function excavationMask(cx,cy,radius) {
  const width=radius*2+1, mask=new Map();
  for(const e of SCENE.feat.exc) {
    const r=e.w/2+(e.pw||0)*.78, t=e.trace;
    for(let j=0;j<Math.max(t.length-1,1);j++) {
      const [a,b]=t[j], [x,y]=t[j+1]||t[j], dx=x-a, dy=y-b;
      const line={a,b,dx,dy,l2:dx*dx+dy*dy||1,r2:r*r};
      const x1=Math.min(cx+radius,Math.max(a,x)+r), y1=Math.min(cy+radius,Math.max(b,y)+r);
      for(let i=Math.max(cx-radius,Math.floor(Math.min(x,a)-r));i<=x1;i++) {
        for(let k=Math.max(cy-radius,Math.floor(Math.min(y,b)-r));k<=y1;k++) {
          const key=i+k*width;
          if (!mask.has(key)) mask.set(key,[]);
          mask.get(key).push(line);
        }
      }
    }
  }
  return (x,y)=>{
    const list=mask.get(Math.floor(x)+Math.floor(y)*width);
    if(!list) return false;
    for(const {a,b,dx,dy,l2,r2} of list){
      const t=clamp(((x-a)*dx+(y-b)*dy)/l2,0,1);
      if((x-a-t*dx)**2+(y-b-t*dy)**2<r2) return true;
    }
    return false;
  };
}
let program, vao, buffer, data, count=0, blades=0;
// The camera snaps to 3 m cells. Allow for the snapped centre and the
// jitter of a root inside its metre so a buffer refresh never clips it.
const pad=4, radius=54+pad;
function scatter(cx,cy,heading) {
  const cut=excavationMask(cx,cy,radius);
  const {W,H,data:mask}=SCENE.surface;
  const fx=-Math.sin(heading), fy=Math.cos(heading);
  const dry=BIO.rock || SCENE.season>0;
  const thin=SCENE.desert ? .025 : BIO.rock ? .2 : BIO.snow ? .19 : BIO.mud ? .5 : 1;
  let outer=0;
  blades=0;
  for(let i=cx-radius;i<cx+radius;i++) for(let j=cy-radius;j<cy+radius;j++) {
    const dx=i-cx, dy=j-cy, d=Math.sqrt(dx*dx+dy*dy);
    if(d>radius || (dx*fx+dy*fy<-.22*d-4)) continue;
    for(let n=0;n<9;n++){
      // Retain a few taller patches beyond the main fringe. Reject
      // distant seeds before looking up terrain and excavation masks.
      const q=h3(i,j,n+92), range=22+22*q*q;
      if (d>range+10+pad) continue;
      const chance=h3(i,j,n+40);
      if (chance>thin*1.66) continue;
      const x=i+(n%3+h3(i,j,n+13))/3, y=j+(Math.floor(n/3)+h3(i,j,n+23))/3;
      const z=soil(x,y);
      if(!Number.isFinite(z) || cut(x,y)) continue;
      const idx=4*(Math.floor(x*W/TER.w)+Math.floor((1-y/TER.h)*H)*W);
      const track=mask[idx]/255, crop=mask[idx+1]/255, shade=mask[idx+2]/255, mud=mask[idx+3]/255;
      if (track>.83 && (mud>.75 || TER.way || BIO.snow)) continue;
      const mass=vnoise(x*.81,y*.81)*.44+vnoise(x*.235,y*.235)*.56;
      const reach=range+10*mass;
      if (d>reach+pad) continue;
      // Occasional dry tufts clustered around the favourable patches only.
      const cover=(1-.72*track)*(1-.85*shade)*(1-.89*mud)*thin*(SCENE.desert || BIO.snow ? mass*mass : 1);
      if(chance>cover*(.74+.92*mass)) continue;
      const seed=h3(i,j,n+61);
      const height=(.09+.33*mass*mass+.082*seed+(seed>.96 ? .18 : 0)+crop*(dry ? 0 : .39))*(1-.49*track);
      // Only the inner plants need the extra 36 vertices for individual
      // blades. Pack those first in the same instance buffer.
      const at=d<=18+pad ? blades++*8 : data.length-8*(++outer);
      data[at]=x; data[at+1]=y; data[at+2]=z; data[at+3]=BIO.snow ? height*.66 : height;
      data[at+4]=seed;
      data[at+5]=SCENE.desert ? 1 : dry ? .8 : h3(i,j,n+71)*.34+.29*crop+.7*(.56-mass);
      data[at+6]=(.79+mass*.27+seed*.21)*(1-shade*.18);
      data[at+7]=reach;
    }
  }
  count=blades+outer;
  data.copyWithin(blades*8,data.length-outer*8);
  gl.bindBuffer(gl.ARRAY_BUFFER,buffer);
  gl.bufferData(gl.ARRAY_BUFFER,data.subarray(0,count*8),gl.DYNAMIC_DRAW);
}
function init() {
  data=new Float32Array(Math.ceil(Math.PI*(radius+1)**2)*9*8);
  program=compile(vs,fs);
  buffer=gl.createBuffer();
  vao=gl.createVertexArray();
  gl.bindVertexArray(vao);
  gl.bindBuffer(gl.ARRAY_BUFFER,buffer);
  for(let i=0;i<2;i++){
    gl.enableVertexAttribArray(i);
    gl.vertexAttribPointer(i,4,gl.FLOAT,false,32,i*16);
    gl.vertexAttribDivisor(i,1);
  }
  gl.bindVertexArray(null);
}
export function drawGroundcover() {
  if(!cam.field || !foliage.grass_medium_01 || TUNE.vegDensity<=0) return;
  const cover=(1-smooth(41,59,cam.distance))*(1-smooth(22,39,cam.distance*Math.sin(TUNE.pitch)));
  if (!cover) return;
  const leaves=1-smooth(28,35,cam.distance);
  if(!program) init();
  const cx=3*Math.round(cam.eye[0]/3), cy=3*Math.round(cam.eye[1]/3);
  const heading=Math.round(cam.yaw*3)/3;
  const key=[cx,cy,heading].join();
  if(SCENE.coverKey!==key) { scatter(cx,cy,heading); SCENE.coverKey=key; }
  if(!count) return;
  const {p,u}=program;
  gl.useProgram(p);
  bindShadow(program); haze(program);
  gl.uniformMatrix4fv(u.u_vp,false,VP);
  gl.uniform3fv(u.u_eye,cam.eye);
  gl.uniform2f(u.u_cover,cover,leaves);
  gl.uniform1i(u.u_snow,!!BIO.snow);
  gl.activeTexture(gl.TEXTURE2);
  gl.bindTexture(gl.TEXTURE_2D,SCENE.albedo);
  gl.uniform1i(u.u_ground,2);
  gl.uniform2f(u.u_invSize,1/TER.w,1/TER.h);
  gl.uniform3fv(u.u_sun,sunDir);
  gl.uniform3fv(u.u_sunCol,BIO.sun);
  gl.uniform3fv(u.u_amb,BIO.amb);
  const wind=M.meta.wind || [0,0];
  gl.uniform3f(u.u_wind,clamp(wind[0],-5,5),clamp(wind[1],-5,5),-tNow*2.43);
  gl.uniform1i(u.u_msaa,MSAA);
  gl.activeTexture(gl.TEXTURE0+13);
  gl.bindTexture(gl.TEXTURE_2D,foliage.grass_medium_01);
  gl.uniform1i(u.u_grass,13);
  gl.bindVertexArray(vao);
  gl.enable(gl.SAMPLE_ALPHA_TO_COVERAGE);
  gl.drawArraysInstanced(gl.TRIANGLES,0,12,count);
  if (blades && leaves) gl.drawArraysInstanced(gl.TRIANGLES,12,36,blades);
  gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE);
  gl.activeTexture(gl.TEXTURE0);
}
