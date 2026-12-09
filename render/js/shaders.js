// Shaders: GLSL sources of the WebGL2 programs (gl.js compiles them).
const NOISE_GLSL = `
float hsh(vec2 p){ p = fract(p*vec2(127.31,311.73)); p += dot(p, p+34.23); return fract(p.x*p.y); }
float vn(vec2 p){ vec2 i=floor(p), f=fract(p); vec2 u=f*f*(3.-2.*f);
  return mix(mix(hsh(i),hsh(i+vec2(1,0)),u.x), mix(hsh(i+vec2(0,1)),hsh(i+vec2(1,1)),u.x), u.y); }`;
// Aerial perspective: the upper part of the screen is farther away, so it fades toward the sky.
const HAZE_GLSL = `
uniform vec4 u_haze; uniform float u_resY;
vec3 haze(vec3 c){ return mix(c, u_haze.rgb, u_haze.a*smoothstep(0.3, 1.05, gl_FragCoord.y/u_resY)); }`;
// Sun shadow map (js/shadow.js): depth from the sun over the area in view, when zoomed in.
// u_shP: x on (0/1), y texel size (uv), z normal offset (m), w unused.
const SHADOW_GLSL = `
uniform highp sampler2DShadow u_shTex; uniform mat4 u_shM; uniform vec4 u_shP;
float shadowAt(vec3 w, vec3 n){
  if (u_shP.x < 0.5) return 1.0;
  vec4 q = u_shM*vec4(w + n*u_shP.z, 1.0); vec3 s = q.xyz*0.5 + 0.5;
  vec2 e = min(s.xy, 1.0 - s.xy); float edge = smoothstep(0.0, 0.05, min(e.x, e.y));
  if (edge <= 0.0 || s.z >= 1.0) return 1.0;
  float t = u_shP.y, d = s.z - 0.00006, r = 0.0;
  r += texture(u_shTex, vec3(s.xy + vec2(-0.6,-0.2)*t, d)); r += texture(u_shTex, vec3(s.xy + vec2(0.2,-0.6)*t, d));
  r += texture(u_shTex, vec3(s.xy + vec2(0.6,0.2)*t, d));   r += texture(u_shTex, vec3(s.xy + vec2(-0.2,0.6)*t, d));
  return mix(1.0, r*0.25, edge);
}`;
// Bump from a height field h (any units) along the surface: perturb n by the screen-space
// derivatives of h and of the position (no tangents needed).
const BUMP_GLSL = `
vec3 bump(vec3 n, vec3 p, float h, float k){
  vec3 dpx = dFdx(p), dpy = dFdy(p); float dhx = dFdx(h), dhy = dFdy(h);
  vec3 r1 = cross(dpy, n), r2 = cross(n, dpx); float det = dot(dpx, r1);
  if (abs(det) < 1e-9) return n;
  vec3 g = (dhx*r1 + dhy*r2)/det;
  return normalize(n - k*g);
}`;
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
${SHADOW_GLSL}
${BUMP_GLSL}
void main(){
  vec2 wp = v_w.xy; float fw = length(fwidth(wp));
  vec3 n = normalize(v_n);
  // close up, the ground is not flat: clods, ruts and tussocks as a bump (fades out with distance)
  float near = 1.0 - smoothstep(0.04, 0.25, fw);
  { float hb = vn(wp*2.3)*0.5 + vn(wp*6.1 + 7.7)*0.3 + vn(wp*15.0 + 2.1)*0.2; vec3 nb = bump(n, v_w, hb*0.06*near, 1.0); if (v_ao > -0.5) n = nb; }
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
  // broad patches of greener and yellower grass (sward varies over tens of metres)
  if (u_snow < 0.5) { float tint = vn(wp*0.021 + 5.3) - 0.5; alb *= vec3(1.0 + 0.10*tint, 1.0 + 0.04*tint, 1.0 - 0.12*tint); }
  // steep banks show bare soil
  float slope = 1.0 - n.z;
  if (u_snow < 0.5) alb = mix(alb, u_soil*1.12, smoothstep(0.5, 0.85, slope)*0.45);
  float ndl = max(dot(n,u_sun),0.);
  float ao = clamp(v_ao,0.,1.);
  vec3 amb = u_amb*(0.55+0.45*ao)*(0.82+0.18*n.z);           // hemisphere: less sky on slopes
  amb += vec3(0.05,0.04,0.02)*max(dot(n,-vec3(u_sun.xy,0.)),0.); // warm bounce on the shaded side
  if (u_snow > 0.5) amb *= vec3(0.92,0.97,1.08);
  float shd = shadowAt(v_w, n);
  vec3 c = alb*(amb*(0.85 + 0.15*shd) + u_sunCol*ndl*(0.7+0.3*ao)*shd);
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
${SHADOW_GLSL}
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
  o = vec4(haze(c*(u_amb*ao + u_sunCol*ndl*shadowAt(v_w, n))), 1.);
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
// ---- Lit meshes: vehicles (meshVS, static parts in their own frame under u_model) and men
// (figVS, instanced, posed from a joint texture). Both feed meshFS. Varyings: world position and
// normal, colour, material [id, a, b, spin], position in the part's own frame (noise), height of
// the point above the ground (dust and mud).
meshVS: `#version 300 es
layout(location=0) in vec3 a_p; layout(location=1) in vec3 a_n; layout(location=2) in vec3 a_c; layout(location=3) in vec4 a_m;
uniform mat4 u_vp; uniform mat4 u_model; uniform float u_phase; uniform float u_zoff;
out vec3 v_w; out vec3 v_n; out vec3 v_c; out vec4 v_m; out vec3 v_l; out vec3 v_ln; out float v_h;
void main(){
  vec3 p = a_p, n = a_n;
  if (a_m.w != 0.0) { // a wheel: turn it about its axle (local y) by the distance run / radius
    float an = -u_phase*a_m.w, cs = cos(an), sn = sin(an); vec2 q = p.xz - a_m.yz;
    p.xz = a_m.yz + vec2(cs*q.x - sn*q.y, sn*q.x + cs*q.y); n.xz = vec2(cs*n.x - sn*n.z, sn*n.x + cs*n.z);
  }
  vec4 w = u_model*vec4(p, 1.0);
  v_w = w.xyz; v_n = mat3(u_model)*n; v_c = a_c; v_m = a_m.w != 0.0 ? vec4(a_m.x, 0.0, 0.0, a_m.w) : a_m; v_l = p; v_ln = n; v_h = a_p.z + u_zoff;
  gl_Position = u_vp*w;
}`,
figVS: `#version 300 es
layout(location=0) in vec4 a_loc; layout(location=1) in vec3 a_n; layout(location=2) in vec3 a_c; layout(location=3) in vec4 a_m;
uniform mat4 u_vp; uniform highp sampler2D u_J; uniform int u_base;
out vec3 v_w; out vec3 v_n; out vec3 v_c; out vec4 v_m; out vec3 v_l; out vec3 v_ln; out float v_h;
// Per man, 26 texels of the joint texture (8 men a row): joints 0-22 in his body frame
// (x forward, y left, z up, metres), 23 = [x, y, z, facing], 24 = [scale, tint, seed, part mask].
vec4 J(int k, int row){ return texelFetch(u_J, ivec2(k + (row % 8)*26, row/8), 0); }
void main(){
  int row = u_base + gl_InstanceID;
  vec4 ip = J(23, row), is = J(24, row);
  int grp = int(a_m.w + 0.5), mask = int(is.w + 0.5);
  vec3 A = J(int(a_m.y + 0.5), row).xyz, B = J(int(a_m.z + 0.5), row).xyz;
  vec3 d = B - A; float L = length(d); vec3 dh = L > 1e-5 ? d/L : vec3(0.0, 0.0, 1.0);
  vec3 ref = abs(dh.y) > 0.92 ? vec3(0.0, 0.0, 1.0) : vec3(0.0, 1.0, 0.0);
  vec3 e1 = normalize(ref - dh*dot(ref, dh)), e2 = cross(dh, e1);
  vec3 p = A + d*a_loc.x + dh*a_loc.y + e1*a_loc.z + e2*a_loc.w;
  vec3 n = dh*a_n.x + e1*a_n.y + e2*a_n.z;
  float c = cos(ip.w), s = sin(ip.w), k = is.x;
  vec3 wp = ip.xyz + k*vec3(c*p.x - s*p.y, s*p.x + c*p.y, p.z);
  if (grp > 0 && ((mask >> grp) & 1) == 0) wp = vec3(0.0, 0.0, -1e5); // part not shown in this pose
  v_w = wp; v_n = vec3(c*n.x - s*n.y, s*n.x + c*n.y, n.z); v_c = a_c*is.y; v_m = vec4(a_m.x, 0.0, 0.0, 0.0);
  v_l = p*2.5 + vec3(is.z); v_ln = n; v_h = p.z + 0.5;
  gl_Position = u_vp*vec4(wp, 1.0);
}`,
// Materials: 0 paint (u_paint, scheme u_veh.x), 1 bare or dark steel, 2 rubber, 3 track (links
// scroll with u_phase; a = distance round the run, b = across the track), 4 marking (texture u_mark
// at a, b), 5 glass, 6 canvas and wood, 7 cloth, 8 skin, 9 painted helmet or kit (no scheme).
// a > 0.5 on paint: cast steel (mottled); b on paint: edge wear (chips).
meshFS: `#version 300 es
precision highp float;
in vec3 v_w; in vec3 v_n; in vec3 v_c; in vec4 v_m; in vec3 v_l; in vec3 v_ln; in float v_h; out vec4 o;
uniform vec3 u_sun; uniform vec3 u_sunCol; uniform vec3 u_amb; uniform vec3 u_view;
uniform vec3 u_paint; uniform vec4 u_veh; uniform vec4 u_wear; uniform vec3 u_dustCol; uniform vec3 u_mudCol;
uniform float u_phase; uniform sampler2D u_mark; uniform vec4 u_flash;
${NOISE_GLSL}
${HAZE_GLSL}
${SHADOW_GLSL}
${BUMP_GLSL}
void main(){
  vec3 N = normalize(v_n); float mat = v_m.x; vec3 L = v_l; vec3 ln = normalize(v_ln);
  vec2 tp = abs(ln.z) > 0.6 ? L.xy : (abs(ln.x) > abs(ln.y) ? L.yz : L.xz); // planar noise coordinate
  tp += u_veh.w*13.7;
  vec3 alb = v_c; float spec = 0.06, shin = 12.0, dirt = 1.0, hb = 0.0, hk = 0.0;
  if (mat < 0.5) { // painted armour
    alb = u_paint; float kind = u_veh.x;
    if (kind > 0.5 && kind < 1.5) { // dark yellow with olive green and red-brown, soft-sprayed
      float a = vn(tp*0.9 + 3.7) + 0.25*vn(tp*3.1), b = vn(tp*0.8 + 41.2) + 0.25*vn(tp*2.7 + 9.0);
      alb = mix(alb, vec3(0.25,0.29,0.17), smoothstep(0.78,0.86,a)*0.9);
      alb = mix(alb, vec3(0.36,0.22,0.14), smoothstep(0.8,0.88,b)*0.85);
    } else if (kind > 1.5) { // winter whitewash over the base, worn and streaked
      float w = vn(tp*1.7) + 0.3*vn(vec2(tp.x*6.0, tp.y*0.8));
      alb = mix(alb, vec3(0.84,0.85,0.82), smoothstep(0.35,0.5,w)*0.9);
    }
    float m1 = vn(tp*7.0), m2 = vn(tp*23.0);
    alb *= 0.9 + 0.12*m1 + 0.06*m2;                                         // uneven paint
    float st = vn(vec2(tp.x*9.0, L.z*1.2)); alb *= 1.0 - 0.08*smoothstep(0.55, 0.9, st)*(1.0 - abs(ln.z)); // rain streaks
    if (v_m.y > 0.5) { hb = vn(tp*16.0)*0.6 + vn(tp*41.0)*0.4; hk = 0.006; spec = 0.12; shin = 10.0; } // cast steel
    else { hb = vn(tp*30.0)*0.3; hk = 0.0015; spec = 0.16; shin = 18.0; }
    float chip = vn(tp*13.0 + 5.0)*0.7 + vn(tp*47.0)*0.3, edge = v_m.z;
    float ch = smoothstep(0.83 - 0.25*edge, 0.86 - 0.25*edge, chip);
    alb = mix(alb, u_veh.x > 0.5 && u_veh.x < 1.5 ? vec3(0.34,0.14,0.09) : vec3(0.16,0.15,0.14), ch*0.85);
    spec += 0.25*ch;
  } else if (mat < 1.5) { alb = v_c*(0.85 + 0.25*vn(tp*11.0)); spec = 0.35; shin = 26.0; hb = vn(tp*25.0); hk = 0.0015; }
  else if (mat < 2.5) { alb = v_c*(0.9 + 0.15*vn(tp*9.0)); spec = 0.05; shin = 8.0; }
  else if (mat < 3.5) { // track: links with a gap, the grouser ridge, worn bright on the ground face
    float f = fract((v_m.y - u_phase)/0.155), b = v_m.z;
    float link = smoothstep(0.0, 0.08, f)*smoothstep(1.0, 0.9, f), grouser = smoothstep(0.38, 0.45, f)*smoothstep(0.62, 0.55, f);
    hb = link*0.6 + grouser*0.8 - 0.3*smoothstep(0.75, 0.95, abs(b)); hk = 0.012;
    alb = v_c*(0.55 + 0.45*link)*(0.9 + 0.2*vn(tp*7.0));
    float worn = grouser*smoothstep(0.2, -0.6, ln.z);
    alb = mix(alb, vec3(0.42,0.4,0.37), worn*0.5); spec = 0.2 + 0.4*worn; shin = 30.0;
    dirt = 1.6;
  } else if (mat < 4.5) { // painted marking
    vec4 t = texture(u_mark, v_m.yz); if (t.a < 0.5) discard;
    alb = t.rgb*(0.82 + 0.2*vn(tp*9.0)); spec = 0.1;
    alb = mix(alb, u_paint*0.8, smoothstep(0.8, 0.88, vn(tp*17.0))*0.8);
  } else if (mat < 5.5) { alb = vec3(0.08,0.1,0.12); spec = 0.9; shin = 90.0; dirt = 0.3; }
  else if (mat < 6.5) { alb = v_c*(0.85 + 0.3*vn(tp*9.0) - 0.08*vn(tp*40.0)); spec = 0.03; }
  else if (mat < 7.5) { alb = v_c*(0.92 + 0.14*vn(tp*5.0)); spec = 0.04; shin = 6.0; dirt = 0.5; }
  else if (mat < 8.5) { alb = v_c; spec = 0.12; shin = 14.0; dirt = 0.0; }
  else { alb = v_c*(0.95 + 0.1*vn(tp*6.0)); spec = 0.14; shin = 16.0; dirt = 0.3; }
  // dust low down and on flat tops, mud splashed on the running gear and the lower hull
  float low = 1.0 - smoothstep(0.15, 1.25, v_h);
  float splash = vn(tp*3.3 + 1.7)*0.6 + vn(tp*11.0)*0.4;
  float mud = clamp(u_wear.y*dirt*(low*1.25*smoothstep(0.25, 0.7, splash + low*0.3)), 0.0, 0.9);
  float dust = clamp(u_wear.x*dirt*(0.25*low + 0.35*smoothstep(0.6, 0.95, N.z)*smoothstep(0.3, 0.7, vn(tp*2.0)) + 0.1), 0.0, 0.7);
  alb = mix(alb, u_dustCol, dust); alb = mix(alb, u_mudCol, mud); spec *= 1.0 - 0.8*max(mud, dust);
  if (u_wear.z > 0.5) alb = mix(alb, vec3(0.9,0.92,0.95), smoothstep(0.75, 0.95, N.z)*0.8*smoothstep(0.4, 0.6, vn(tp*1.3)));
  // burnt out: soot and rust; knocked out: dulled
  if (u_veh.y > 0.0) {
    float r = vn(tp*2.3) + 0.4*vn(tp*7.0);
    vec3 burnt = mix(vec3(0.06,0.055,0.05), vec3(0.32,0.17,0.09), smoothstep(0.85, 1.2, r));
    alb = mix(alb, burnt, u_veh.y*(mat < 4.5 || mat > 5.5 ? 0.95 : 0.5)); spec *= 1.0 - 0.7*u_veh.y;
  }
  alb *= 1.0 - 0.3*u_veh.z;
  N = bump(N, v_w, hb, hk*(1.0 - smoothstep(0.25, 0.8, fwidth(hb)))); // fades out where the bumps are below a pixel
  if (dot(N, u_view) < -0.25) N = -N; // a face wound the wrong way still lights from the front
  // light: sun (shadowed) with a mild highlight, sky above and the ground's bounce below, local AO
  float shd = shadowAt(v_w, N);
  float ndl = max(dot(N, u_sun), 0.0);
  vec3 H = normalize(u_sun + u_view); float sp = pow(max(dot(N, H), 0.0), shin)*spec*(shin + 8.0)/24.0;
  float sky = 0.62 + 0.38*N.z, ao = mix(0.74, 1.0, smoothstep(0.0, 0.9, v_h));
  vec3 bounce = u_dustCol*0.45*max(-N.z, 0.0) + u_dustCol*0.12*(1.0 - abs(N.z));
  vec3 col = alb*(u_amb*sky*ao + bounce + u_sunCol*ndl*shd) + u_sunCol*sp*shd;
  float fd = length(v_w - u_flash.xyz); col += alb*vec3(1.0,0.72,0.42)*u_flash.w*pow(max(0.0, 1.0 - fd/16.0), 2.0)*2.2;
  col *= u_wear.w;
  o = vec4(haze(col), 1.0);
}`,
// Depth only (the shadow map).
depthFS: `#version 300 es
precision mediump float; out vec4 o; void main(){ o = vec4(1.0); }`,
};

export { SH };
