// Optical finish for the field camera. Resolve the colour and the *same*
// depth/stencil used for trenches and silhouettes. The HTML and 2D overlays
// are composited after this pass so markers and text stay pixel-sharp.
import { gl, glc, MSAA, compile } from './gl.js';
import { cam, camD, camR, camU } from './camera.js';
import { BIO, M, tNow } from './state.js';
import { NOISE_GLSL } from './shaders.js';
import { TUNE } from './config.js';

const vs = `#version 300 es
out vec2 uv;
void main(){
  uv = vec2(gl_VertexID==1?2.:0., gl_VertexID==2?2.:0.);
  gl_Position = vec4(uv*2.-1.,0.,1.);
}`;
const fs = `#version 300 es
precision highp float;
uniform sampler2D u_color;
uniform highp sampler2D u_depth;
uniform vec2 u_size, u_clip;
uniform float u_focal, u_time, u_cover;
uniform vec2 u_origin;
uniform mat3x2 u_axes;
${NOISE_GLSL}
in vec2 uv;
out vec4 o;

float noise(vec2 p) {
  return fract(52.9829189*fract(dot(p,vec2(.06711056,.00583715))));
}
float depth(vec2 v) {
  float d=texture(u_depth,v).r;
  return u_clip.x*u_clip.y/(u_clip.y-d*(u_clip.y-u_clip.x));
}
vec3 ray(vec2 v){return vec3((v-.5)*u_size/u_focal,-1.);}
float luma(vec3 c){return dot(c,vec3(.226,.678,.096));}

// View-space occlusion on the scale of a boot, a pack and a wheel well.
// Sample a spiral around each pixel and reject surfaces outside the range.
float contact(float z, vec3 p, vec3 n, float seed) {
  if (z>120. || u_focal/z<4.) return 1.;
  float r=clamp(.58*u_focal/z,3.,74.);
  vec2 v=vec2(cos(seed*6.283),sin(seed*6.283));
  float sum=0.;
  for(int j=0;j<12;j++) {
    v=mat2(-.73737,.67549,-.67549,-.73737)*v;
    float t=(float(j)+.5)/12.;
    vec2 q=uv+round(v*(1.5+r*t*t))/u_size;
    vec3 d=ray(q)*depth(q)-p;
    float len=length(d);
    float angle=max(0.,(dot(n,d)-.003)/max(.002,len)-.07);
    sum+=angle*(1.-smoothstep(.13,.87,len));
  }
  return 1.-min(.33,sum*.092);
}

void main(){
  float z=depth(uv);
  vec3 p=ray(uv)*z;
  vec3 c=texture(u_color,uv).rgb;
  vec3 n=cross(dFdx(p),dFdy(p));
  n*=inversesqrt(max(1e-16,dot(n,n)));
  float seed=noise(gl_FragCoord.xy);
  float ao=contact(z,p,n,seed);

  // At survey altitude the whole ground plane is in focus. Recover the
  // contrast of small details lost in the resolve. Keep bright glints soft.
  vec2 dx = vec2(1.37/u_size.x,0.), dy=vec2(0.,1.37/u_size.y);
  vec3 local = .25*(texture(u_color,uv+dx).rgb+texture(u_color,uv-dx).rgb+
                    texture(u_color,uv+dy).rgb+texture(u_color,uv-dy).rgb);
  c += .29*clamp(c-local,-.056,.069);
  c *= ao;
  vec3 light=vec3(0.);
  for(int i=0;i<6;i++) {
    float a=2.39996*float(i)+seed*.62;
    vec2 axis=vec2(cos(a),sin(a))/u_size;
    vec3 glow=texture(u_color,uv+axis*(2.+float(i)*2.)).rgb;
    light+=max(glow-.69,0.);
  }
  c+=light*.043;

  // Project passing cloud shade into world coordinates. The reconstructed
  // ray and resolved depth keep it attached to the terrain during a pan.
  if (z<u_clip.y*.99 && u_cover>0.) {
    vec2 q=(u_origin + u_axes*p)*.014;
    float mass=vn(q)*.58 + vn(q*2.4+.61)*.29 + vn(q*5.2+3.71)*.13;
    float shade = smoothstep(.36,.7,mass)*u_cover;
    c*=mix(vec3(1.026,1.024,1.02),vec3(.785,.836,.91),shade);
  }
  float l=luma(c);
  c=mix(vec3(l),c,.72)*vec3(.974,1.,1.006);
  vec3 a=pow(max(c,0.),vec3(2.12));
  vec3 film=(a*(2.14*a+.29))/(a*(2.07*a+.83)+.137);
  c=pow(max(film,0.),vec3(.504));
  c+=vec3(.012,.018,.025)*(1.-smoothstep(.08,.52,l));
  vec2 edge=uv-.5;
  c*=1.-.185*dot(edge,edge);
  vec3 grainSeed=fract(vec3(gl_FragCoord.xyx)*.1031+mod(floor(u_time*24.),601.)*.081);
  grainSeed+=dot(grainSeed,grainSeed.yzx+33.33);
  float grain=fract((grainSeed.x+grainSeed.y)*grainSeed.z);
  c+=(grain-.5)*(.016+.013*(1.-l));
  o=vec4(c,1.);
}`;

let program, target, unsupported=false;
function release() {
  if(!target) return;
  for(const f of target.fbo) gl.deleteFramebuffer(f);
  for(const r of target.rb) gl.deleteRenderbuffer(r);
  for(const tex of target.textures) gl.deleteTexture(tex);
  target=null;
}
function allocate(w,h) {
  release();
  const multisample=MSAA && gl.getParameter(gl.MAX_SAMPLES)>=4;
  const fbo=[],rb=[],textures=[];
  target={w,h,fbo,rb,textures};
  for(let pass=0;pass<=(multisample ? 1 : 0);pass++){
    const f=gl.createFramebuffer();
    fbo.push(f);
    gl.bindFramebuffer(gl.FRAMEBUFFER,f);
    for(const [format,point] of [[gl.RGBA8,gl.COLOR_ATTACHMENT0],[gl.DEPTH24_STENCIL8,gl.DEPTH_STENCIL_ATTACHMENT]]) {
      if(pass===1) {
        const r=gl.createRenderbuffer();
        rb.push(r);
        gl.bindRenderbuffer(gl.RENDERBUFFER,r);
        gl.renderbufferStorageMultisample(gl.RENDERBUFFER,4,format,w,h);
        gl.framebufferRenderbuffer(gl.FRAMEBUFFER,point,gl.RENDERBUFFER,r);
      } else {
        const tex=gl.createTexture();
        textures.push(tex);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D,tex);
        gl.texStorage2D(gl.TEXTURE_2D,1,format,w,h);
        const filter=format===gl.RGBA8 ? gl.LINEAR : gl.NEAREST;
        gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,filter);
        gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,filter);
        gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_S,gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_T,gl.CLAMP_TO_EDGE);
        gl.framebufferTexture2D(gl.FRAMEBUFFER,point,gl.TEXTURE_2D,tex,0);
        gl.bindTexture(gl.TEXTURE_2D,null);
      }
    }
    if(gl.checkFramebufferStatus(gl.FRAMEBUFFER)!==gl.FRAMEBUFFER_COMPLETE){
      gl.bindFramebuffer(gl.FRAMEBUFFER,null);
      release();
      unsupported=true;
      return;
    }
  }
}
export function startExposure() {
  if(!cam.field || !TUNE.optics || unsupported) { release(); return; }
  const {width:w,height:h}=glc;
  program ??= compile(vs,fs);
  if(target?.w!==w || target?.h!==h) allocate(w,h);
  if(target) {
    target.depthReady=false;
    gl.bindFramebuffer(gl.FRAMEBUFFER,target.fbo.at(-1));
  }
}
// The opaque pass has finished writing depth. Resolve it now, leaving the
// multisampled buffer bound for blending and the normal depth test. A direct
// or single-sample pass has no separate depth texture safe to sample.
export function particleDepth() {
  if(target?.fbo.length!==2) return null;
  const {w,h,fbo,textures}=target;
  gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER,fbo[0]);
  gl.blitFramebuffer(0,0,w,h,0,0,w,h,gl.DEPTH_BUFFER_BIT|gl.STENCIL_BUFFER_BIT,gl.NEAREST);
  gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER,fbo[1]);
  target.depthReady=true;
  return textures[1];
}
export function finishExposure() {
  if(!target) return;
  const {w,h,fbo,textures}=target;
  if(fbo.length>1){
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER,fbo[0]);
    const depth=target.depthReady ? 0 : gl.DEPTH_BUFFER_BIT|gl.STENCIL_BUFFER_BIT;
    gl.blitFramebuffer(0,0,w,h,0,0,w,h,gl.COLOR_BUFFER_BIT|depth,gl.NEAREST);
  }
  gl.bindFramebuffer(gl.FRAMEBUFFER,null);
  gl.disable(gl.DEPTH_TEST);
  gl.disable(gl.BLEND);
  gl.useProgram(program.p);
  const u=program.u;
  gl.uniform2f(u.u_size,w,h);
  gl.uniform2f(u.u_clip,cam.near,cam.far);
  gl.uniform1f(u.u_focal,cam.focal*h/cam.H);
  const [vx,vy] = M.meta.wind || [0,0];
  gl.uniform2f(u.u_origin,cam.eye[0]-vx*tNow*.42,cam.eye[1]-vy*tNow*.42);
  gl.uniformMatrix3x2fv(u.u_axes,false,
    [camR[0],camR[1],camU[0],camU[1],-camD[0],-camD[1]]);
  gl.uniform1f(u.u_cover,BIO.rock ? .28 : BIO.snow ? .51 : 1);
  gl.uniform1f(u.u_time,tNow);
  for(const [i,sampler] of [u.u_color,u.u_depth].entries()){
    gl.activeTexture(gl.TEXTURE0+i);
    gl.bindTexture(gl.TEXTURE_2D,textures[i]);
    gl.uniform1i(sampler,i);
  }
  gl.drawArrays(gl.TRIANGLES,0,3);
  gl.activeTexture(gl.TEXTURE0);
  gl.enable(gl.DEPTH_TEST);
}
