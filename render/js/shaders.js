// Shaders: GLSL sources of the WebGL2 programs (gl.js compiles them).
const NOISE_GLSL = `
float hsh(vec2 p){ p = fract(p*vec2(127.31,311.73)); p += dot(p, p+34.23); return fract(p.x*p.y); }
float vn(vec2 p){ vec2 i=floor(p), f=fract(p); vec2 u=f*f*(3.-2.*f);
  return mix(mix(hsh(i),hsh(i+vec2(1,0)),u.x), mix(hsh(i+vec2(0,1)),hsh(i+vec2(1,1)),u.x), u.y); }`;
// Aerial perspective: the upper part of the screen is farther away, so it fades toward the sky.
const HAZE_GLSL = `
uniform vec4 u_haze; uniform float u_resY;
vec3 haze(vec3 c){ return mix(c, u_haze.rgb, u_haze.a*smoothstep(0.3, 1.05, gl_FragCoord.y/u_resY)); }`;
const SH = {
terrainVS: `#version 300 es
layout(location=0) in vec3 a_p; layout(location=1) in vec3 a_n; layout(location=2) in float a_ao;
uniform mat4 u_vp; uniform float u_dz; out vec3 v_w; out vec3 v_n; out float v_ao;
void main(){ gl_Position = u_vp*vec4(a_p,1.); gl_Position.z += 1.4*u_dz; v_w=a_p; v_n=a_n; v_ao=a_ao; }`,
terrainFS: `#version 300 es
precision highp float;
in vec3 v_w; in vec3 v_n; in float v_ao; out vec4 o;
uniform sampler2D u_alb; uniform sampler2D u_veg; uniform vec2 u_size; uniform vec2 u_vegN; uniform float u_cell;
uniform vec3 u_sun; uniform vec3 u_sunCol; uniform vec3 u_amb; uniform float u_snow; uniform float u_zEx; uniform vec3 u_soil;
uniform vec4 u_flash;
${NOISE_GLSL}
${HAZE_GLSL}
void main(){
  vec2 wp = v_w.xy; float fw = length(fwidth(wp));
  vec3 n = normalize(v_n);
  if (v_ao < -0.5) { // diorama skirt: soil cross-section
    float z = v_w.z; float band = vn(vec2((wp.x+wp.y)*0.3, z*2.2));
    vec3 c = u_soil*(0.62+0.4*band);
    float l = 0.55+0.45*max(dot(n,u_sun),0.);
    o = vec4(haze(c*l), 1.); return;
  }
  vec2 uv = vec2(wp.x/u_size.x, 1.0 - wp.y/u_size.y);
  vec3 alb = texture(u_alb, uv).rgb;
  vec4 veg = texture(u_veg, (wp/u_cell + 0.5)/u_vegN);
  float vh = veg.r*25.0;
  float crop = smoothstep(0.35,0.6,vh)*(1.0-smoothstep(2.0,3.0,vh));
  float rows = 0.5+0.5*sin(dot(wp, vec2(0.2,0.98))*8.37 + vn(wp*0.05)*2.0);
  alb *= mix(1.0, 0.86+0.24*rows, crop*(1.0-smoothstep(0.08,0.3,fw)));
  float d1 = vn(wp*1.9), d2 = vn(wp*0.31+13.1), d3 = vn(wp*7.0+3.3);
  float det = (d1-0.5)*0.22*(1.-smoothstep(0.25,0.9,fw)) + (d2-0.5)*0.16 + (d3-0.5)*0.18*(1.-smoothstep(0.05,0.2,fw));
  // grass tufts: short anisotropic streaks, only where they resolve (fade out with distance)
  float tuft = vn(vec2(wp.x*3.1 + wp.y*0.9, wp.y*11.0 - wp.x*2.3));
  det += (tuft-0.5)*0.09*(1.0-smoothstep(0.03,0.12,fw))*(1.0-crop)*(1.0-smoothstep(1.5,3.0,vh));
  if (u_snow > 0.5) det *= 0.35;
  alb *= 1.0 + det;
  // steep banks show bare soil
  float slope = 1.0 - n.z;
  if (u_snow < 0.5) alb = mix(alb, u_soil*1.12, smoothstep(0.5, 0.85, slope)*0.45);
  float ndl = max(dot(n,u_sun),0.);
  float ao = clamp(v_ao,0.,1.);
  vec3 amb = u_amb*(0.55+0.45*ao)*(0.82+0.18*n.z);           // hemisphere: less sky on slopes
  amb += vec3(0.05,0.04,0.02)*max(dot(n,-vec3(u_sun.xy,0.)),0.); // warm bounce on the shaded side
  if (u_snow > 0.5) amb *= vec3(0.92,0.97,1.08);
  vec3 c = alb*(amb + u_sunCol*ndl*(0.7+0.3*ao));
  // light of a detonation
  float fd = length(v_w - u_flash.xyz);
  c += alb*vec3(1.0,0.72,0.42)*u_flash.w*pow(max(0.0, 1.0 - fd/16.0), 2.0)*2.2;
  // gentle edge darkening near the map border
  float e = min(min(wp.x, u_size.x-wp.x), min(wp.y, u_size.y-wp.y));
  c *= 0.82 + 0.18*smoothstep(0., 12., e);
  o = vec4(haze(c), 1.);
}`,
wallVS: `#version 300 es
layout(location=0) in vec3 a_p; layout(location=1) in vec3 a_n; layout(location=2) in vec3 a_c; layout(location=3) in vec3 a_m;
uniform mat4 u_vp; out vec3 v_n; out vec3 v_c; out vec3 v_m; out vec3 v_w;
void main(){ gl_Position = u_vp*vec4(a_p,1.); v_n=a_n; v_c=a_c; v_m=a_m; v_w=a_p; }`,
wallFS: `#version 300 es
precision highp float;
in vec3 v_n; in vec3 v_c; in vec3 v_m; in vec3 v_w; out vec4 o;
uniform vec3 u_sun; uniform vec3 u_sunCol; uniform vec3 u_amb; uniform float u_snow; uniform vec3 u_top;
${NOISE_GLSL}
${HAZE_GLSL}
// mat: 0 stone/brick, 1 earth bank, 2 sandbags, 3 planks (timber, duckboards), 4 cut earth.
// v is height above the foot for walls, and minus the depth below ground inside a dug position.
void main(){
  vec3 n = normalize(v_n); vec3 c = v_c; float u = v_m.x, v = v_m.y, mat = v_m.z;
  if (mat > 4.5) { // vehicles (js/vehicles.js): 5 + 0.1*camouflage painted steel, 6 tracks, 7 plain; u, v: the part's own coordinates
    vec2 q = vec2(u, v);
    if (mat < 5.95) {
      float kind = floor((mat - 5.0)*10.0 + 0.5);
      if (kind > 0.5 && kind < 1.5) { // three-tone: green and brown over dark yellow, soft-edged
        float a = vn(q*0.8 + 3.7), b = vn(q*0.8 + 41.2);
        c = mix(c, vec3(0.30,0.34,0.20), smoothstep(0.56,0.64,a)*0.8);
        c = mix(c, vec3(0.40,0.28,0.18), smoothstep(0.6,0.68,b)*0.75);
      } else if (kind > 1.5 && kind < 2.5) { // burnt out: soot, bare rusting steel
        float r = vn(q*2.3) + 0.4*vn(q*7.0);
        c = mix(vec3(0.07,0.065,0.06), vec3(0.34,0.19,0.1), smoothstep(0.75,1.15,r));
      } else if (kind > 2.5) { // winter whitewash, worn through
        c = mix(c, vec3(0.86,0.87,0.84), smoothstep(0.3,0.42,vn(q*1.6))*0.85);
      }
      c *= 0.9 + 0.12*vn(q*9.0) + 0.06*vn(q*27.0); // weathering
    } else if (mat < 6.5) { // track links
      float f = fract(u/0.16); c *= 0.62 + 0.45*smoothstep(0.0,0.25,f)*smoothstep(1.0,0.7,f);
    }
    float ndl = max(dot(n,u_sun),0.);
    vec3 col = c*(u_amb*(0.78+0.22*n.z) + u_sunCol*ndl);
    o = vec4(haze(col), 1.); return;
  }
  if (mat < 0.5) { // stone/brick: coursed blocks with mortar
    float row = floor(v/0.24); float uu = u/0.42 + row*0.5 + hsh(vec2(row,3.))*0.3;
    vec2 cell = vec2(floor(uu), row); vec2 f = vec2(fract(uu), fract(v/0.24));
    float mortar = smoothstep(0.0,0.06,f.x)*smoothstep(1.0,0.94,f.x)*smoothstep(0.0,0.1,f.y)*smoothstep(1.0,0.9,f.y);
    c *= (0.8+0.35*hsh(cell))*(0.62+0.38*mortar);
    if (n.z > 0.6) c *= 0.95;
  } else if (mat < 1.5) { // earth bank: grassy top, soil sides
    float g = smoothstep(0.35, 0.8, n.z) ;
    c = mix(c*(0.8+0.4*vn(v_w.xy*2.3+v_w.z)), u_top*(0.85+0.3*vn(v_w.xy*1.7)), g);
  } else if (mat < 2.5) { // sandbags: staggered courses of filled bags, seams in shadow
    float row = floor(v/0.2); float uu = u/0.48 + row*0.5;
    vec2 f = vec2(fract(uu), fract(v/0.2)); vec2 b = 2.0*f - 1.0;
    float bulge = (1.0 - b.x*b.x*b.x*b.x)*(1.0 - b.y*b.y);
    c *= (0.62 + 0.45*bulge)*(0.88 + 0.22*hsh(vec2(floor(uu), row)))*(0.92 + 0.16*vn(v_w.xy*9.0 + v_w.z*7.0));
    if (n.z > 0.6) c *= 1.05;
  } else if (mat < 3.5) { // planks: boards along u with dark gaps and grain
    float pu = u/0.16; float f = fract(pu);
    c *= (0.7 + 0.3*smoothstep(0.0, 0.1, f)*smoothstep(1.0, 0.9, f))*(0.86 + 0.24*hsh(vec2(floor(pu), 7.0)))*(0.9 + 0.2*vn(vec2(pu*3.0, v*28.0 + u*0.5)));
  } else { // freshly cut earth: strata and spade marks
    c *= (0.78 + 0.3*vn(vec2(u*1.1, v*5.0)))*(0.9 + 0.2*vn(v_w.xy*6.0 + v*9.0));
  }
  if (u_snow > 0.5 && v > -0.05) c = mix(c, vec3(0.93,0.95,0.98), smoothstep(0.4,0.75,n.z));
  float ndl = max(dot(n,u_sun),0.);
  float ao = 0.65 + 0.35*clamp(v*1.4, 0., 1.);
  if (v < -0.01) ao = mix(0.95, 0.42, clamp(-v/1.8, 0., 1.)) * (n.z > 0.5 ? 0.8 : 1.0); // deeper in a cut is darker
  o = vec4(haze(c*(u_amb*ao + u_sunCol*ndl)), 1.);
}`,
spriteVS: `#version 300 es
layout(location=0) in vec2 a_c; layout(location=1) in vec4 i_p; layout(location=2) in vec4 i_s; layout(location=3) in vec4 i_uv; layout(location=4) in vec4 i_t;
uniform mat4 u_vp; uniform vec3 u_R; uniform vec3 u_U; uniform float u_dz;
out vec2 v_uv; out vec4 v_t;
void main(){
  vec3 p = i_p.xyz + u_R*((a_c.x-0.5)*i_s.x) + u_U*((a_c.y-i_s.z)*i_s.y);
  gl_Position = u_vp*vec4(p,1.); gl_Position.z -= i_p.w*u_dz;
  v_uv = vec2(mix(i_uv.x,i_uv.z,a_c.x), mix(i_uv.w,i_uv.y,a_c.y)); v_t = i_t;
}`,
spriteFS: `#version 300 es
precision highp float;
uniform sampler2D u_tex; uniform int u_mode; uniform int u_msaa; in vec2 v_uv; in vec4 v_t; out vec4 o;
${HAZE_GLSL}
void main(){
  vec4 c = texture(u_tex, v_uv);
  if (u_mode == 0) { // alpha-to-coverage, crisp edges at every mip level
    float a = c.a; if (a < 0.02) discard;
    vec3 col = haze(c.rgb/max(a,1e-3)*v_t.rgb);
    float s = clamp((a-0.45)/max(fwidth(a),1e-4)+0.5, 0., 1.);
    if (u_msaa == 0 && s < 0.5) discard; // no multisampling: plain alpha test
    o = vec4(col, s*v_t.a);
  } else { o = vec4(c.rgb*v_t.rgb, c.a)*v_t.a; }
}`,
decalVS: `#version 300 es
layout(location=0) in vec2 a_c; layout(location=1) in vec4 i_p; layout(location=2) in vec4 i_a; layout(location=3) in vec4 i_uv; layout(location=4) in vec4 i_t;
uniform mat4 u_vp; uniform float u_dz; uniform vec2 u_sunOff; out vec2 v_uv; out vec4 v_t;
void main(){
  vec2 c = i_p.xy, A = i_a.xy, B = i_a.zw;
  if (i_p.w > 0.0) { float L = length(u_sunOff); vec2 d = u_sunOff/max(L,1e-4); c += u_sunOff*i_p.w*0.45; A = d*(i_a.x + L*i_p.w*0.45); B = vec2(-d.y,d.x)*i_a.y; }
  else if (i_p.w < 0.0) { B = u_sunOff*(-i_p.w)*0.5; c += B; } // wall shadow: A spans the wall, B its cast length -i_p.w
  vec2 xy = c + A*(a_c.x*2.-1.) + B*(a_c.y*2.-1.);
  gl_Position = u_vp*vec4(xy, i_p.z+0.04, 1.); gl_Position.z -= 0.2*u_dz;
  v_uv = vec2(mix(i_uv.x,i_uv.z,a_c.x), mix(i_uv.w,i_uv.y,a_c.y)); v_t = i_t;
}`,
lineVS: `#version 300 es
layout(location=0) in vec2 a_c; layout(location=1) in vec4 i_a; layout(location=2) in vec4 i_b; layout(location=3) in vec4 i_col;
uniform mat4 u_vp; uniform vec2 u_px; out float v_a; out float v_y; out vec4 v_col;
void main(){
  vec4 pa = u_vp*vec4(i_a.xyz,1.), pb = u_vp*vec4(i_b.xyz,1.);
  vec2 d = (pb.xy-pa.xy)*u_px; float l = length(d); d = l > 1e-4 ? d/l : vec2(1,0);
  vec2 n = vec2(-d.y,d.x);
  vec4 p = mix(pa,pb,a_c.x); p.xy += n*a_c.y*i_a.w/u_px; gl_Position = p;
  v_a = i_b.w > 0.5 ? 1.0 : a_c.x; v_y = a_c.y; v_col = i_col; // i_b.w = 1: solid (wire), else fading toward a (tracer)
}`,
lineFS: `#version 300 es
precision highp float; in float v_a; in float v_y; in vec4 v_col; out vec4 o;
void main(){ float a = v_col.a*v_a*v_a*(1.-v_y*v_y); o = vec4(v_col.rgb*a, a); }`,
// Dug positions: the mouth of each cut marks the stencil, then resets depth there so the walls
// and floor below ground can be drawn with ordinary depth testing.
cutVS: `#version 300 es
layout(location=0) in vec3 a_p; uniform mat4 u_vp; uniform float u_dz; uniform int u_far;
void main(){ gl_Position = u_vp*vec4(a_p,1.); if (u_far == 1) gl_Position.z = 0.99999*gl_Position.w; else gl_Position.z -= 0.3*u_dz; }`,
cutFS: `#version 300 es
precision mediump float; out vec4 o; void main(){ o = vec4(0.); }`,
};

export { SH };
