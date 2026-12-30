// Local scans are shared across scenes. The procedural surface remains usable
// during a download, after a failed decode, and on the tactical map.
import { gl, glc, compile } from './gl.js';
import { BIO, M, SCENE } from './state.js';
import { TUNE } from './config.js';
import { cam, camD, camR, camU, sunDir } from './camera.js';
import { clamp } from './math.js';

const layers = ['leafy_grass', 'grass_ground', 'brown_mud', 'sandy_gravel', 'forest_ground_04', 'gravel_road', 'bark_brown_02',
  'aerial_grass_rock', 'dirt_aerial_03', 'aerial_ground_rock', 'snow_field_aerial'];
const size = 768, firstUnit = 11;
let maps, blank, panorama, sky, loading;
let sediment, sedimentLoading;
export function loadImage(name) {
  const img = new Image();
  img.src = globalThis.rbTextures?.[name] || new URL('../textures/'+name, import.meta.url).href;
  return img.decode().then(() => img);
}
function arrayTexture(images) {
  const target = gl.TEXTURE_2D_ARRAY, tex = gl.createTexture();
  gl.bindTexture(target,tex);
  if (images) {
    gl.texStorage3D(target, 1 + Math.floor(Math.log2(size)), gl.RGBA8, size, size, images.length);
    for (const [i,img] of images.entries()) {
      gl.texSubImage3D(target,0,0,0,i,size,size,1,gl.RGBA,gl.UNSIGNED_BYTE,img);
    }
    gl.generateMipmap(target);
    const ext = gl.getExtension('EXT_texture_filter_anisotropic');
    if (ext) gl.texParameterf(target,ext.TEXTURE_MAX_ANISOTROPY_EXT,Math.min(4,gl.getParameter(ext.MAX_TEXTURE_MAX_ANISOTROPY_EXT)));
  } else gl.texStorage3D(target,1,gl.RGBA8,1,1,1);
  gl.texParameteri(target, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
  return tex;
}
export const foliage = {};
function ready() { dispatchEvent(new Event('materialready')); }
// The large desert layer has a different ground resolution from the small
// surface scans. Load it independently so other biomes pay no texture cost.
function loadSediment() {
  sedimentLoading ??= loadImage('desert-sediment.webp').then(img => {
    sediment = gl.createTexture();
    gl.activeTexture(gl.TEXTURE15);
    gl.bindTexture(gl.TEXTURE_2D,sediment);
    gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,gl.RGBA,gl.UNSIGNED_BYTE,img);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.LINEAR_MIPMAP_LINEAR);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.activeTexture(gl.TEXTURE0);
    ready();
  }).catch(reason => console.warn('Using fallback sand', reason));
}
export function loadEnvironment() {
  if (loading) return loading;
  const clouds = loadImage('kloofendal.webp').then(img => {
    panorama = gl.createTexture();
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D,panorama);
    gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,gl.RGBA,gl.UNSIGNED_BYTE,img);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.generateMipmap(gl.TEXTURE_2D);
    ready();
  });
  const surfaces = Promise.all([
    Promise.all([...layers,'meadow','crop'].map(name=>loadImage(name+'.webp'))),
    Promise.all(layers.map(name=>loadImage(name+'-normal.webp'))),
  ]).then(data => {
    if (data.flat().some(i => i.width !== size || i.height !== size)) throw Error('Surface map dimensions');
    gl.activeTexture(gl.TEXTURE0+firstUnit);
    maps = data.map(arrayTexture);
    gl.activeTexture(gl.TEXTURE0);
    ready();
  });
  const plants = ['grass_medium_01','shrub_01'].map(name=>loadImage(name+'.webp').then(img=>{
    if (name === 'shrub_01') { foliage.leaves = img; ready(); return; }
    const texture = gl.createTexture();
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D,texture);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL,true);
    gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,gl.RGBA,gl.UNSIGNED_BYTE,img);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL,false);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.LINEAR_MIPMAP_LINEAR);
    gl.generateMipmap(gl.TEXTURE_2D);
    foliage[name] = texture;
    ready();
  }));
  loading = Promise.allSettled([clouds,surfaces,...plants]).then(results => {
    for (const result of results) if (result.status === 'rejected') console.warn('Using fallback scenery', result.reason);
  });
  return loading;
}
export function bindSurfaces(p) {
  if (cam.field) loadEnvironment();
  if (p.u.u_sediment) {
    if (SCENE.desert) loadSediment();
    const active = !!(SCENE.desert && sediment);
    gl.uniform1i(p.u.u_hasSediment, +active);
    gl.uniform1i(p.u.u_sediment, active ? 15 : 0);
    if (active) {
      gl.activeTexture(gl.TEXTURE15);
      gl.bindTexture(gl.TEXTURE_2D,sediment);
    }
  }
  if (!maps && !blank) blank = arrayTexture(null);
  gl.uniform1i(p.u.u_scans,cam.field && maps ? 1 : 0);
  for (let i = 0; i < 2; i++) {
    gl.activeTexture(gl.TEXTURE0+firstUnit+i);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY,maps ? maps[i] : blank);
    gl.uniform1i(i ? p.u.u_normalMap : p.u.u_diffuse,firstUnit+i);
  }
  gl.activeTexture(gl.TEXTURE0);
}
function air() {
  const day = BIO.rock ? [.84,.79,.69] : BIO.snow ? [.79,.82,.85] : [.73,.78,.81];
  return day.map((v,i) => v * Math.min(1,BIO.amb[i]+.67*BIO.sun[i]));
}
export function haze(p) {
  if (cam.field) {
    // In perspective, gl_FragCoord.w is reciprocal forward distance. Zooming
    // out increases viewing range so a whole battlefield remains legible.
    const density = (BIO.rock ? .0013 : BIO.snow ? .0018 : .00145) / (1+cam.distance/215);
    gl.uniform4f(p.u.u_haze,...air(),TUNE.smoke ? -density : -1e-9);
  } else {
    const span = cam.H / cam.zoom / Math.sin(TUNE.pitch);
    const tint = BIO.snow ? [.8,.84,.9] : [.68,.7,.68];
    gl.uniform4f(p.u.u_haze,...tint,clamp((span-200)/1800,0,.4)*(TUNE.smoke === 2 ? 1 : TUNE.smoke*.24));
  }
  gl.uniform1f(p.u.u_resY,glc.height);
}

const skyVS = `#version 300 es
uniform vec3 u_right, u_up, u_forward;
out vec3 ray;
void main() {
  vec2 p=vec2(gl_VertexID==1 ? 3. : -1., gl_VertexID==2 ? 3. : -1.);
  ray=u_forward+p.x*u_right+p.y*u_up;
  gl_Position=vec4(p,1.,1.);
}`;
const skyFS = `#version 300 es
precision highp float;
uniform vec3 u_sun, u_air, u_ground;
uniform float u_height, u_dry, u_cloud;
uniform bool u_desert, u_snow;
uniform sampler2D u_sky;
in vec3 ray;
out vec4 o;
float hash(float p) { return fract(sin(mod(p,8192.)*52.217)*4375.361); }
float wave(float p) { float x=floor(p); return mix(hash(x),hash(x+1.),smoothstep(0.,1.,fract(p))); }
void main() {
  vec3 d=normalize(ray);
  float az=atan(d.y,d.x);
  float h=asin(clamp(d.z,0.,1.));
  float a=.597+(atan(u_sun.y,u_sun.x)-az)*.15915494;
  // Use the panorama's sky only. The light source follows the replay sun.
  vec2 uv=vec2(a,1.-h*.63662);
  vec3 photo=textureGrad(u_sky,uv,clamp(dFdx(uv),-.01,.01),clamp(dFdy(uv),-.01,.01)).rgb;
  vec3 blue=mix(vec3(.94,.97,1.),vec3(.43,.65,.86),smoothstep(.0,.56,h));
  vec3 c=mix(blue,mix(photo,blue,.22),u_cloud);
  c=mix(c,vec3(dot(c,vec3(.25,.62,.13))),.12+u_dry*.23);
  c*=u_air/vec3(.73,.78,.81);
  if (u_desert) {
    // A low dusty skyline with a blue cast higher in the sky.
    c=mix(u_air*1.04,c*vec3(.81,.94,1.14),smoothstep(-.02,.17,h));
  } else c=mix(u_air*1.13,c,smoothstep(-.045,.18,h));
  float g=max(0.,dot(d,u_sun));
  if (u_snow) { // A broad glow behind cloud rather than a hard disc.
    vec3 grey = vec3(dot(c,vec3(.25,.62,.13)));
    c=mix(u_air,mix(c,grey,.65),.46)+u_air*.13*pow(g,13.);
  } else c+=u_air*vec3(1.,.86,.68)*(.34*pow(g,34.)+.78*pow(g,400.)+2.*smoothstep(.99994,.99999,g));
  // Distant, decorative ridgeline beyond the edge of the recorded terrain.
  float k=az*5.09296, drop=clamp(u_height*.00065,0.,.45);
  float line=u_desert ? .004+.009*wave(k)+.004*wave(3.*k) :
    (.006+.019*wave(k)+.012*wave(4.*k)+.005*wave(k*15.)+.004*wave(k*80.))*(1.+u_dry*1.6);
  float e=d.z+drop;
  vec3 horizon=mix(u_ground,u_air,.75);
  c=mix(c,horizon,1.-smoothstep(line-.002,line+.001,e));
  float treeline=u_desert ? .001 : .012*wave(k*4.+9.)+.006*wave(k*30.)+.004*wave(k*200.);
  float mist=.54*exp(min(0.,e*12.));
  c=mix(c,mix(u_ground,u_air,mist),1.-smoothstep(treeline-.001,treeline+.001,e));
  o=vec4(c,1.);
}`;
export function drawSky() {
  if (!cam.field) return;
  sky ??= compile(skyVS,skyFS);
  const {p,u} = sky;
  gl.useProgram(p);
  gl.uniform3fv(u.u_forward,camD);
  gl.uniform3fv(u.u_right,camR.map(c=>c*cam.W*.5/cam.focal));
  gl.uniform3fv(u.u_up,camU.map(c=>c*cam.H*.5/cam.focal));
  gl.uniform3fv(u.u_sun,sunDir);
  gl.uniform3fv(u.u_air,air());
  gl.uniform3fv(u.u_ground,BIO.grassA.map((c,i)=>c/255*(BIO.amb[i]+BIO.sun[i]*sunDir[2])));
  gl.uniform1f(u.u_dry,BIO.rock ? 1 : 0);
  gl.uniform1i(u.u_desert,+SCENE.desert);
  gl.uniform1i(u.u_snow,+!!BIO.snow);
  gl.uniform1f(u.u_height,cam.distance*Math.sin(TUNE.pitch));
  const rain = M.meta.weather?.rain_mm_h || 0;
  gl.uniform1f(u.u_cloud,panorama ? (1-.65*clamp(rain/8,0,1)) : 0);
  gl.activeTexture(gl.TEXTURE0);
  gl.bindTexture(gl.TEXTURE_2D,panorama);
  gl.uniform1i(u.u_sky,0);
  gl.bindVertexArray(null);
  gl.depthMask(false);
  gl.drawArrays(gl.TRIANGLES,0,3);
  gl.depthMask(true);
}
