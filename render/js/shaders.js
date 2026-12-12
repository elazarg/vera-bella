// Shaders: GLSL sources of the WebGL2 programs (gl.js compiles them).
const NOISE_GLSL = `
float hsh(vec2 p){ p = fract(p*vec2(127.31,311.73)); p += dot(p, p+34.23); return fract(p.x*p.y); }
float vn(vec2 p){ vec2 i=floor(p), f=fract(p); vec2 u=f*f*(3.-2.*f);
  return mix(mix(hsh(i),hsh(i+vec2(1,0)),u.x), mix(hsh(i+vec2(0,1)),hsh(i+vec2(1,1)),u.x), u.y); }
float grain(vec2 p, float footprint){
  return (vn(p) - 0.5) * (1.0 - smoothstep(0.26, 0.72, footprint));
}
`;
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

// Viewer aids (js/aids.js): canopy and roof cut-away circles around the cursor and the selection,
// in device pixels [x, y, radius, on]; interleaved-gradient noise for dithered fades (no sorting).
const AIDS_GLSL = `
uniform vec4 u_cut[2];
float ign(vec2 p){ return fract(52.9829189*fract(dot(p, vec2(0.06711056, 0.00583715)))); }
float cutKeep(){ float k = 1.0;
  for (int i = 0; i < 2; i++) { vec4 c = u_cut[i]; if (c.w > 0.0) { float d = length(gl_FragCoord.xy - c.xy); k = min(k, mix(1.0, smoothstep(c.z*0.72, c.z, d), c.w)); } }
  return k; }`;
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
uniform vec4 u_flash; uniform vec4 u_rock;
// relief for reading the ground from afar (scene.js buildReliefTexture, frame.js): slope texture (rg: dz/dx, dz/dy,
// square-root coded, mipmapped); u_relP x hillshade strength, y slope exaggeration, z contour lines on
uniform sampler2D u_rel; uniform vec4 u_relP;
${AIDS_GLSL}
// scene.js: material map [worn track, field, forest floor, mud], crater map (time, offset, radius),
// replay time, season (0 summer, 1 autumn, 2 winter, 3 snow)
uniform sampler2D u_mat; uniform highp sampler2D u_crat; uniform vec4 u_cratM; uniform float u_t; uniform float u_season;
${NOISE_GLSL}
${HAZE_GLSL}
${SHADOW_GLSL}
${BUMP_GLSL}
void main(){
  vec2 wp = v_w.xy; float fw = length(fwidth(wp));
  vec3 landNormal = normalize(v_n), n = landNormal;
  vec2 turned = mat2(0.8, -0.6, 0.6, 0.8) * wp;
  // Fade each grain scale before it becomes smaller than a pixel.
  float clods = grain(wp * 2.0, fw * 2.0);
  float grit = grain(turned * 6.3 + 7.7, fw * 6.3);
  float pebbles = grain(wp * 12.7 + 2.1, fw * 12.7);
  float roughness = 0.022 * clods + 0.010 * grit + 0.003 * pebbles;
  if (v_ao > -0.5) n = bump(n, v_w, roughness * mix(1.0, 0.4, u_snow), 1.0);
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
  float det = clods * 0.20 + grit * 0.14 + grain(turned * 0.33 + 13.1, fw * 0.33) * 0.15;
  if (u_snow > 0.5) det *= 0.35;
  alb *= 1.0 + det;
  // broad patches of greener and yellower grass (sward varies over tens of metres)
  if (u_snow < 0.5) { float tint = vn(wp*0.021 + 5.3) - 0.5; alb *= vec3(1.0 + 0.10*tint, 1.0 + 0.04*tint, 1.0 - 0.12*tint); }
  // ---- ground materials close up (they fade to the albedo with distance)
  vec4 mt = texture(u_mat, uv); float wear = mt.r, field = mt.g, wood = mt.b, mud = mt.a;
  float det1 = 1.0 - smoothstep(0.06, 0.35, fw), det2 = 1.0 - smoothstep(0.03, 0.12, fw);
  // Angular stones in dry scree, shaded into the albedo as they resolve.
  if (u_rock.a > 0.5 && det1 > 0.0) {
    vec2 grid = turned * 1.7, cell = floor(grid);
    vec2 center = 0.24 + 0.52 * vec2(hsh(cell + 3.2), hsh(cell + 9.7));
    vec2 d = fract(grid) - center;
    float shape = max(dot(abs(d), vec2(0.75, 1.0)), abs(d.x - 0.32*d.y));
    float seed = hsh(cell + 19.1), edge = 0.045 + fw * 0.3;
    float radius = 0.075 + seed * 0.15;
    float stone = 1.0 - smoothstep(radius - edge, radius, shape);
    float scree = smoothstep(0.36, 0.73, vn(wp * 0.16));
    float scatter = smoothstep(0.12, 0.28, scree * hsh(cell + 8.9));
    vec2 sun = mat2(0.8, -0.6, 0.6, 0.8) * normalize(u_sun.xy);
    float light = clamp(0.92 + dot(d, sun) * 1.6, 0.58, 1.24);
    alb = mix(alb, u_rock.rgb * light, stone * scatter * det1 * (1.0 - wear * 0.8));
  }
  bool snow = u_season > 2.5, winter = u_season > 1.5;
  if (field > 0.05 && u_season > 0.5) { // autumn and winter fields: ploughed, furrows 0.35 m apart, frost or snow in them
    float fq = dot(wp, vec2(0.2, 0.98)) + vn(wp*0.05)*1.5, f = fract(fq/0.35), ridge = sin(f*6.2832);
    vec3 nf = bump(n, v_w, ridge*0.05*det1, 1.0); n = normalize(mix(n, nf, field));
    vec3 soil = u_soil*(0.82 + 0.25*vn(wp*4.0))*(0.9 + 0.12*ridge);
    if (snow) soil = mix(soil, vec3(0.9, 0.92, 0.96), smoothstep(-0.2, 0.6, -ridge)*0.85 + 0.1);
    else if (winter) soil = mix(soil, vec3(0.62, 0.6, 0.56), smoothstep(0.3, 1.0, -ridge)*0.25);
    alb = mix(alb, soil, field*0.85);
  }
  if (wear > 0.03) { // trodden ground: tracks and assembly areas, ruts and puddles in the mud
    float w = smoothstep(0.03, 0.6, wear);
    float rut = 0.5 + grain(wp * 1.25, fw * 1.25) * 0.65 + grit * 0.35;
    vec3 trod = snow ? vec3(0.62, 0.62, 0.62) + 0.06*rut : u_soil*(0.78 + 0.35*rut);
    alb = mix(alb, trod, w*(snow ? 0.35 : 0.5));
    n = normalize(mix(n, bump(n, v_w, rut*0.04*det1, 1.0), w));
  }
  if (wood > 0.1 && !snow) { // forest floor: leaf litter and moss
    float lit = vn(wp*3.3)*0.6 + vn(wp*11.0)*0.4;
    alb = mix(alb, mix(vec3(0.38, 0.31, 0.19), vec3(0.3, 0.36, 0.17), vn(wp*0.4)) * (0.75 + 0.5*lit), wood*0.55*det1);
  }
  // close up: grass blades (short streaks, dark between, pale tips) and crop stalks in rows
  float near2 = 1.0 - smoothstep(0.02, 0.07, fw);
  if (near2 > 0.0 && !snow) {
    float tuftPatch = smoothstep(0.35, 0.74, vn(wp * 0.69));
    float grassy = (1.0 - wear)*(1.0 - wood*0.7)*(1.0 - field) * mix(1.0, 0.2, u_rock.a);
    alb *= 1.0 + pebbles * tuftPatch * grassy * near2 * 0.65;
    if (u_season < 0.5 && field > 0.05) { // standing crop: stalks in drill rows, ears catching the light
      float rq = fract((dot(wp, vec2(0.2, 0.98)) + vn(wp*0.05)*1.5)/0.17), st = vn(wp*vec2(30.0, 30.0)), ear = step(0.8, hsh(floor(wp*11.0)));
      alb *= mix(1.0, (0.55 + 0.6*smoothstep(0.15, 0.5, rq)*smoothstep(0.95, 0.6, rq))*(0.85 + 0.3*st) + ear*0.25, near2*field*0.8);
    }
  }
  float wet = 0.0;
  if (mud > 0.05 || (winter && !snow)) { // standing water in hollows of churned or wet ground
    float pd = smoothstep(0.62, 0.7, vn(wp*0.35 + 2.0)*0.7 + vn(wp*1.3)*0.3) * max(mud, winter ? wear*0.8 : 0.0);
    wet = pd; alb = mix(alb, alb*0.55, pd);
  }
  // shell and grenade craters from the replay, from the moment of detonation
  if (u_cratM.w > 0.5) {
    ivec2 sz = textureSize(u_crat, 0); ivec2 ci = ivec2(floor((wp - u_cratM.xy)/u_cratM.z));
    if (ci.x >= 0 && ci.y >= 0 && ci.x < sz.x && ci.y < sz.y) {
      vec4 cr = texelFetch(u_crat, ci, 0);
      if (cr.w > 0.0 && cr.x <= u_t) {
        vec2 tc = u_cratM.xy + (vec2(ci) + 0.5)*u_cratM.z, d = wp - (tc + cr.yz); float R = cr.w, q = length(d)/R;
        if (q < 2.3) {
          float age = clamp((u_t - cr.x)/0.4, 0.0, 1.0), ragged = q + (vn(d*3.0/R + cr.yz) - 0.5)*0.25;
          float bowl = 1.0 - smoothstep(0.85, 1.0, ragged), rim = exp(-pow((ragged - 1.05)/0.2, 2.0));
          vec2 dir = d/max(length(d), 1e-3);
          float dh = (ragged < 1.0 ? -1.2*ragged : 0.0) + rim*(1.05 - ragged)*6.0; // the bowl falls toward the centre, the rim rises
          n = normalize(n + vec3(dir*dh*0.35, 0.0)*age);
          vec3 earth = u_soil*(0.55 + 0.35*vn(wp*6.0));
          float ej = smoothstep(0.5, 0.72, vn(wp*2.5/R + cr.yz*3.0))*(1.0 - smoothstep(1.2, 2.3, ragged));
          alb = mix(alb, earth, age*clamp(max(bowl*0.95, rim*0.85) + ej*0.75, 0.0, 1.0));
          alb *= 1.0 - 0.35*age*bowl*(1.0 - ragged);
        }
      }
    }
  }
  // steep banks show bare soil
  float slope = 1.0 - landNormal.z;
  if (u_snow < 0.5) alb = mix(alb, u_soil*1.12, smoothstep(0.5, 0.85, slope)*0.45);
  float ndl = max(dot(normalize(mix(landNormal, n, 0.78)),u_sun),0.);
  float ao = clamp(v_ao,0.,1.);
  vec3 amb = u_amb*(0.55+0.45*ao)*(0.74+0.26*landNormal.z); // sky fill follows the landform
  amb += vec3(0.05,0.04,0.02)*max(dot(landNormal,-vec3(u_sun.xy,0.)),0.);
  if (u_snow > 0.5) amb *= vec3(0.92,0.97,1.08);
  float shd = shadowAt(v_w, n);
  shd = max(shd, (1.0 - cutKeep())*0.75); // inside a canopy cut-away (viewer aid) the ground is lit enough to read
  if (u_season > 1.5 && u_season < 2.5) { // winter without snow: hoar frost lingers where the sun does not reach
    float fr = (1.0 - shd*smoothstep(0.1, 0.5, ndl))*(0.55 + 0.45*vn(wp*0.9))*(1.0 - wear)*(1.0 - wet);
    alb = mix(alb, vec3(0.74, 0.76, 0.78), fr*0.4*(1.0 - field*0.5));
  }
  vec3 c = alb*(amb*(0.85 + 0.15*shd) + u_sunCol*ndl*(0.7+0.3*ao)*shd);
  if (u_season > 2.5) { // snow: glints in the sun, a cold blue in shade
    float glint = step(0.985, hsh(floor(wp*14.0)))*det2*shd*ndl; c += vec3(0.6)*glint;
    c = mix(c, c*vec3(0.88, 0.94, 1.08), (1.0 - shd)*0.6);
  }
  if (wet > 0.0) { vec3 R = reflect(-u_sun, n); c += vec3(0.25, 0.27, 0.3)*wet*pow(max(R.z, 0.0), 6.0)*0.5 + wet*0.04; }
  // light of a detonation
  float fd = length(v_w - u_flash.xyz);
  c += alb*vec3(1.0,0.72,0.42)*u_flash.w*pow(max(0.0, 1.0 - fd/16.0), 2.0)*2.2;
  if (u_relP.x > 0.0) { // hillshade from the sun over the smoothed slopes (overview zoom)
    vec2 q = texture(u_rel, (wp/u_cell + 0.5)/u_vegN).rg*2.0 - 1.0, g = sign(q)*q*q*2.0;
    vec3 nh = normalize(vec3(-g*u_relP.y, 1.0));
    float hs = max(dot(nh, u_sun), 0.0)/max(u_sun.z, 0.25);
    c *= mix(1.0, clamp(0.2 + 0.8*hs, 0.3, 1.5), u_relP.x);
  }
  if (u_relP.z > 0.5) { // contour lines: every 10 m, heavier every 50 m; the fine ones fade out where they crowd
    float h = v_w.z/u_zEx, fh = max(fwidth(h), 1e-4);
    float d10 = abs(fract(h/10.0 + 0.5) - 0.5)*10.0/fh, d50 = abs(fract(h/50.0 + 0.5) - 0.5)*50.0/fh;
    float minor = (1.0 - smoothstep(0.35, 1.0, d10))*smoothstep(3.0, 6.0, 10.0/fh);
    float major = (1.0 - smoothstep(0.8, 1.6, d50))*smoothstep(2.0, 4.0, 50.0/fh);
    c = mix(c, vec3(0.30, 0.17, 0.07), max(minor*0.45, major*0.85));
  }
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
uniform vec3 u_sun; uniform vec3 u_sunCol; uniform vec3 u_amb; uniform float u_snow; uniform vec3 u_top; uniform int u_roofMode;
${NOISE_GLSL}
${HAZE_GLSL}
${SHADOW_GLSL}
${AIDS_GLSL}
${BUMP_GLSL}
// Windows and doors on a house wall: storeys of 2.9 m, bays of 3.3 m; upper: no ground floor
// (the replay's own openings are there). Returns the dressed colour, and in w how much is glass.
vec4 windows(vec3 c, float u, float v, bool upper, float seed){
  float fl = floor(v/2.9); if (v < 0.0 || fl > 1.5 || (upper && fl < 0.5)) return vec4(c, 0.0);
  float vy = v - fl*2.9, bi = floor(u/3.3), bx = u - bi*3.3, r = hsh(vec2(bi + seed, fl + 3.0));
  bool door = fl < 0.5 && r < 0.28; if (!door && r > 0.88) return vec4(c, 0.0);
  vec2 lo = door ? vec2(1.1, 0.0) : vec2(1.2, 0.95), hi = door ? vec2(2.2, 2.2) : vec2(2.1, 2.3);
  vec3 sh = hsh(vec2(seed, 9.0)) < 0.33 ? vec3(0.22,0.32,0.22) : hsh(vec2(seed, 9.0)) < 0.66 ? vec3(0.36,0.24,0.16) : vec3(0.42,0.46,0.48);
  float shut = step(0.1, vy - lo.y)*step(vy, hi.y)*(step(lo.x - 0.48, bx)*step(bx, lo.x) + step(hi.x, bx)*step(bx, hi.x + 0.48));
  if (!door && shut > 0.5 && fl > 0.5) return vec4(sh*(0.75 + 0.25*step(0.5, fract(vy*6.0))), 0.0);
  if (bx > lo.x - 0.12 && bx < hi.x + 0.12 && vy > lo.y - 0.12 && vy < lo.y && !door) return vec4(c*1.15 + 0.05, 0.0); // sill
  if (bx > lo.x - 0.1 && bx < hi.x + 0.1 && vy > hi.y && vy < hi.y + 0.18) return vec4(c*0.85, 0.0);                   // lintel
  if (bx < lo.x || bx > hi.x || vy < lo.y || vy > hi.y) return vec4(c, 0.0);
  float f = 0.07, fx = min(bx - lo.x, hi.x - bx), fy = min(vy - lo.y, hi.y - vy);
  if (door) { float pl = fract((bx - lo.x)/0.18); return vec4(vec3(0.3,0.2,0.13)*(0.7 + 0.3*smoothstep(0.0,0.15,pl)) * (fx < f || fy < f ? 0.7 : 1.0), 0.0); }
  if (fx < f || fy < f || abs(bx - (lo.x + hi.x)/2.0) < 0.03 || abs(vy - (lo.y + hi.y)*0.5 - 0.15) < 0.03) return vec4(vec3(0.72,0.7,0.64), 0.0); // frame, mullion, transom
  return vec4(mix(vec3(0.05,0.06,0.07), vec3(0.3,0.34,0.38), smoothstep(lo.y, hi.y, vy)*0.7), 1.0);
}
// mat: 0 stone/brick, 1 earth bank, 2 sandbags, 3 planks (timber, duckboards), 4 cut earth;
// buildings and dressings (js/buildings.js, scene.js): 8 rendered house wall with windows, 9 roof
// tiles, 10 stone house front (upper windows), 11 brick house front (upper windows), 12 coping,
// 13 brick wall, 14 brick house wall with windows.
// v is height above the foot for walls, and minus the depth below ground inside a dug position.
void main(){
  vec3 n = normalize(v_n); vec3 c = v_c; float u = v_m.x, v = v_m.y, mat = v_m.z;
  if (mat > 7.5) {
    float m = floor(mat + 0.5), glass = 0.0, seed = floor(u/9.0);
    if (m == 9.0) { // roof tiles, opened by the canopy aids like the trees
      if (u_roofMode == 2) discard;
      float keep = u_roofMode == 1 ? cutKeep() : u_roofMode == 3 ? 0.3 : 1.0;
      if (keep < 0.999 && keep <= ign(gl_FragCoord.xy)) discard;
      float row = floor(v/0.3), cu = u/0.24 + row*0.5, fu = fract(cu), fv = fract(v/0.3);
      c *= (0.72 + 0.28*sin(fu*3.14159))*(0.7 + 0.3*smoothstep(0.0, 0.22, fv))*(0.86 + 0.28*hsh(vec2(floor(cu), row)));
      c = mix(c, c*vec3(0.72,0.78,0.6), smoothstep(0.55, 0.85, vn(v_w.xy*0.6 + v*0.3))*0.55);
      c *= 0.82 + 0.18*smoothstep(0.0, 0.8, v);
      if (u_snow > 0.5) c = mix(c, vec3(0.92,0.94,0.97), 0.85*smoothstep(0.35, 0.6, vn(v_w.xy*0.8) + 0.3));
    } else if (m == 12.0) { // coping stones
      float j = fract(u/0.6); c *= (0.95 + 0.12*hsh(vec2(floor(u/0.6), 1.0)))*(0.72 + 0.28*smoothstep(0.0, 0.03, j)*smoothstep(1.0, 0.97, j));
      if (u_snow > 0.5 && n.z > 0.5) c = mix(c, vec3(0.93,0.95,0.98), 0.85);
    } else {
      if (m == 11.0 || m == 13.0 || m == 14.0) { // brick, Flemish bond: stretchers and headers alternating, courses offset
        float row = floor(v/0.075), off = mod(row, 2.0)*0.17, cu = (u + off)/0.34, k = floor(cu), fu = fract(cu)*2.0, half_ = floor(fu);
        float fx = fract(fu), fy = fract(v/0.075), id = k*2.0 + half_;
        float mort = smoothstep(0.0, 0.07, fx)*smoothstep(1.0, 0.93, fx)*smoothstep(0.0, 0.12, fy)*smoothstep(1.0, 0.88, fy);
        vec3 b = c*(0.82 + 0.3*hsh(vec2(id, row)))*(half_ > 0.5 ? 0.86 : 1.0);
        c = mix(vec3(0.62,0.58,0.52), b, mort);
      } else if (m == 10.0) { // stone house front: rubble courses
        float row = floor(v/0.26 + 0.25*vn(vec2(u*0.4, 1.0))), uu = u/(0.35 + 0.25*hsh(vec2(row, 4.0))) + row*0.5;
        vec2 f = vec2(fract(uu), fract(v/0.26)); float mort = smoothstep(0.0, 0.07, f.x)*smoothstep(1.0, 0.93, f.x)*smoothstep(0.0, 0.1, f.y)*smoothstep(1.0, 0.9, f.y);
        c *= (0.8 + 0.32*hsh(vec2(floor(uu), row)))*(0.66 + 0.34*mort);
      } else { // rendered (lime plaster) wall, weathered, damp at the foot
        c *= 0.9 + 0.12*vn(v_w.xy*1.3 + v*0.7) - 0.06*vn(vec2(u*3.0, v*0.4));
        c = mix(c, c*0.7, (1.0 - smoothstep(0.0, 0.7, v))*0.6);
        float patch_ = smoothstep(0.62, 0.7, vn(vec2(u, v)*0.9 + 7.0)); c = mix(c, vec3(0.5,0.42,0.34), patch_*0.6); // render fallen off
      }
      if (m == 8.0 || m == 14.0 || m == 10.0 || m == 11.0) {
        vec4 w = windows(c, u, v, m == 10.0 || m == 11.0, seed); c = w.rgb; glass = w.a;
      }
      if (u_roofMode == 1 && v > 1.6 && m != 13.0) { float keep = cutKeep(); if (keep < 0.999 && keep <= ign(gl_FragCoord.xy)) discard; } // the upper walls open with the roof
    }
    float ndl = max(dot(n, u_sun), 0.0), shd = shadowAt(v_w, n);
    vec3 col = c*(u_amb*(0.7 + 0.3*n.z) + u_sunCol*ndl*shd);
    if (glass > 0.5) col += vec3(0.5,0.55,0.6)*pow(max(dot(reflect(-u_sun, n), vec3(0.0, 0.0, 1.0)), 0.0), 8.0)*0.15;
    o = vec4(haze(col), 1.); return;
  }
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
  } else if (mat < 1.5) { // loose soil and uneven grass across the banks
    vec2 q = v_w.xy + v_w.z * vec2(-0.39, 0.61);
    float fw = length(fwidth(v_w)), mottling = vn(q * 1.7);
    vec3 bank = v_w * 5.2;
    float clods = dot(n*n, vec3(grain(bank.yz, fw * 5.2), grain(bank.xz + 4.1, fw * 5.2), grain(bank.xy + 9.3, fw * 5.2)));
    float dust = grain(q * 12.0 + 3.4, fw * 12.0);
    float turf = smoothstep(0.44, 0.96, n.z + (mottling - 0.5) * 0.45) * smoothstep(0.03, 0.42, v);
    vec3 soil = c * (0.82 + 0.34*mottling + 0.26*clods + 0.15*dust);
    c = mix(soil, u_top * (0.83 + 0.24*mottling + 0.17*clods), turf);
    n = bump(n, v_w, clods * 0.012 + dust * 0.003, 1.0);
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
${AIDS_GLSL}
void main(){
  vec4 c = texture(u_tex, v_uv);
  if (u_mode == 0) { // alpha-to-coverage, crisp edges at every mip level
    float a = c.a; if (a < 0.02) discard;
    vec3 col = haze(c.rgb/max(a,1e-3)*v_t.rgb);
    float s = clamp((a-0.45)/max(fwidth(a),1e-4)+0.5, 0., 1.);
    if (u_msaa == 0 && s < 0.5) discard; // no multisampling: plain alpha test
    o = vec4(col, s*v_t.a);
  } else { o = vec4(c.rgb*v_t.rgb, c.a)*v_t.a*mix(0.1, 1.0, cutKeep()); } // effects: smoke thinned in the aids' circles (js/aids.js; off unless set)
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
uniform sampler2D u_surfaceMap; uniform vec2 u_surface; // photographic finish, close-up finish
uniform vec4 u_turretContact; // hull-local centre x, ellipse radii, roof height
uniform vec2 u_turretBasis;
${NOISE_GLSL}
${HAZE_GLSL}
${SHADOW_GLSL}
${BUMP_GLSL}
// Packed luminance, roughness and relief from a steel material. Project in the
// part's frame so the same texture follows the hull and the rotating turret.
vec3 armourSample(vec3 p, vec3 n) {
  vec3 w = pow(abs(n), vec3(6.0));
  w /= w.x + w.y + w.z;
  return texture(u_surfaceMap, p.yz).rgb*w.x
       + texture(u_surfaceMap, p.xz).rgb*w.y
       + texture(u_surfaceMap, p.xy).rgb*w.z;
}
float armourSpec(vec3 n, vec3 h, float nl, float rough, float f0) {
  float nv = max(dot(n, u_view), 0.001), nh = max(dot(n, h), 0.0);
  float a2 = pow(rough, 4.0);
  float d = nh*nh*(a2 - 1.0) + 1.0;
  float v = nl*sqrt(nv*nv*(1.0 - a2) + a2) + nv*sqrt(nl*nl*(1.0 - a2) + a2);
  float f = f0 + (1.0 - f0)*pow(1.0 - clamp(dot(u_view, h), 0.0, 1.0), 5.0);
  return nl*f*a2 / (6.2832*d*d*max(v, 0.001));
}
float turretOcclusion(vec3 p) {
  if (u_turretContact.y <= 0.0) return 1.0;
  vec2 q = p.xy - vec2(u_turretContact.x, 0.0);
  vec2 xy = vec2(dot(q, u_turretBasis), dot(q, vec2(-u_turretBasis.y, u_turretBasis.x)));
  float r = length(xy / u_turretContact.yz);
  float onRoof = 1.0 - smoothstep(0.012, 0.14, abs(p.z - u_turretContact.w));
  return 1.0 - 0.52 * onRoof * (1.0 - smoothstep(1.02, 1.5, r));
}
void main(){
  vec3 N = normalize(v_n), geometryNormal = N; float mat = v_m.x; vec3 L = v_l; vec3 ln = normalize(v_ln);
  vec2 tp = abs(ln.z) > 0.6 ? L.xy : (abs(ln.x) > abs(ln.y) ? L.yz : L.xz); // planar noise coordinate
  tp += u_veh.w*13.7;
  float fine = u_surface.y;
  vec3 alb = v_c; float spec = 0.06, shin = 12.0, dirt = 1.0, hb = 0.0, hk = 0.0, wear = 0.0;
  if (mat < 0.5) { // painted armour
    alb = u_paint; float kind = u_veh.x;
    if (kind > 0.5 && kind < 1.5) { // dark yellow with olive green and red-brown, soft-sprayed
      float a = vn(tp*0.9 + 3.7) + 0.25*vn(tp*3.1), b = vn(tp*0.8 + 41.2) + 0.25*vn(tp*2.7 + 9.0);
      alb = mix(alb, vec3(0.25,0.29,0.17), smoothstep(0.78,0.86,a)*0.9);
      alb = mix(alb, vec3(0.36,0.22,0.14), smoothstep(0.8,0.88,b)*0.85);
    } else if (kind > 1.5 && kind < 2.5) { // winter whitewash over the base, worn and streaked
      float w = vn(tp*1.7) + 0.3*vn(vec2(tp.x*6.0, tp.y*0.8));
      alb = mix(alb, vec3(0.84,0.85,0.82), smoothstep(0.35,0.5,w)*0.9);
    } else if (kind > 2.5) { // Solomon's scheme (1916): large hand-painted patches of brown, green and
      // pale stone over the base, each edged with a dark line
      float a = vn(tp*0.55 + 7.1) + 0.2*vn(tp*2.3), b = vn(tp*0.5 + 23.4) + 0.2*vn(tp*2.1 + 4.0);
      alb = mix(alb, vec3(0.38,0.27,0.17), step(0.62, a));
      alb = mix(alb, vec3(0.3,0.34,0.21), step(0.62, b)*(1.0 - step(0.62, a)));
      alb = mix(alb, vec3(0.66,0.62,0.52), step(b, 0.33)*(1.0 - step(0.62, a)));
      float edge = min(min(abs(a - 0.62), abs(b - 0.62)), abs(b - 0.33));
      alb = mix(alb, vec3(0.08,0.07,0.06), (1.0 - smoothstep(0.0, 0.022, edge))*0.85);
    }
    float m1 = vn(tp*7.0), m2 = vn(tp*23.0);
    alb *= 0.9 + 0.12*m1 + 0.06*m2;                                         // uneven paint
    float st = vn(vec2(tp.x*9.0, L.z*1.2)); alb *= 1.0 - 0.08*smoothstep(0.55, 0.9, st)*(1.0 - abs(ln.z)); // rain streaks
    if (v_m.y > 0.5) { hb = vn(tp*16.0)*0.6 + vn(tp*41.0)*0.4; hk = 0.006; spec = 0.12; shin = 10.0; } // cast steel
    else { hb = vn(tp*30.0)*0.3; hk = 0.0015; spec = 0.16; shin = 18.0; }
    float chip = vn(tp*13.0 + 5.0)*0.7 + vn(tp*47.0)*0.3, edge = v_m.z;
    float ch = smoothstep(0.83 - 0.25*edge, 0.86 - 0.25*edge, chip);
    alb = mix(alb, u_veh.x > 0.5 && u_veh.x < 1.5 ? vec3(0.34,0.14,0.09) : vec3(0.16,0.15,0.14), ch*0.85*(1.0 - 0.84*fine));
    spec += 0.25*ch;
    if (fine > 0.0) {
      // Broad patches and gravity-aligned streaks break up the paint. Bevels get
      // a little exposed metal where paint tends to wear through.
      float slope = 1.0 - abs(ln.z);
      vec2 side = vec2(dot(L.xy, normalize(vec2(-ln.y, ln.x) + vec2(0.001))), L.z);
      float runoff = smoothstep(0.43, 0.84, vn(side*vec2(9.0, 3.1) + u_veh.w));
      float stain = smoothstep(0.37, 0.87, vn(tp*2.2 + 5.2) + 0.16*vn(tp*11.0 - 4.0));
      alb *= 1.0 - fine*(0.26*runoff*slope*stain + 0.21*stain);
      wear = edge*smoothstep(0.48, 0.77, vn(tp*21.0 + 2.9))*0.86;
      alb = mix(alb, vec3(0.29, 0.28, 0.26), fine*wear);
      hk *= mix(1.0, 0.34, fine);
    }
  } else if (mat < 1.5) { alb = v_c*(0.85 + 0.25*vn(tp*11.0)); spec = 0.35; shin = 26.0; hb = vn(tp*25.0); hk = 0.0015; }
  else if (mat < 2.5) { alb = v_c*(0.9 + 0.15*vn(tp*9.0)); spec = 0.05; shin = 8.0; }
  else if (mat < 3.5) { // track: links with a gap, the grouser ridge, worn bright on the ground face
    float f = fract((v_m.y - u_phase)/0.155), b = v_m.z;
    float link = smoothstep(0.0, 0.08, f)*(1.0 - smoothstep(0.9, 1.0, f));
    float grouser = smoothstep(0.38, 0.45, f)*(1.0 - smoothstep(0.55, 0.62, f));
    hb = link*0.6 + grouser*0.8 - 0.3*smoothstep(0.75, 0.95, abs(b)); hk = 0.012;
    alb = v_c*(0.55 + 0.45*link)*(0.9 + 0.2*vn(tp*7.0));
    float worn = grouser*(1.0 - smoothstep(-0.6, 0.2, ln.z));
    alb = mix(alb, vec3(0.42,0.4,0.37), worn*0.5); spec = 0.2 + 0.4*worn; shin = 30.0;
    if (fine > 0.0) {
      float tread = grouser * (1.0 - smoothstep(0.72, 0.91, abs(b)));
      float pin = (1.0 - smoothstep(0.07, 0.21, abs(f - 0.18))) * smoothstep(0.64, 0.92, abs(ln.y));
      float face = smoothstep(0.05, 0.17, f)*(1.0 - smoothstep(0.85, 0.96, f));
      wear = clamp(tread*0.62 + pin*0.7, 0.0, 1.0);
      vec3 track = mix(v_c*(0.44 + 0.46*face), vec3(0.43, 0.415, 0.38), wear);
      alb = mix(alb, track, fine);
      hb = mix(hb, face*0.26 + tread*0.54 + pin*0.40, fine);
      hk += fine*0.006;
    }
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
  float photo = 0.0, rough = 0.7, f0 = 0.045;
  if (u_surface.x > 0.0 && mat < 3.5) {
    photo = u_surface.x*(mat > 1.5 && mat < 2.5 ? 0.25 : 1.0)*(1.0 - 0.7*u_veh.y);
    vec3 surface = armourSample(L*1.1 + vec3(u_veh.w*0.23), ln);
    if (mat < 0.5) alb *= v_c; // distinguish fitted panels and bevels from the main body
    alb *= mix(1.0, 0.58 + 0.72*surface.r, photo);
    rough = clamp(0.22 + surface.g + (v_m.y > 0.5 && mat < 0.5 ? 0.08 : 0.0), 0.42, 0.91);
    f0 += mat > 0.5 ? 0.035 : 0.03*smoothstep(0.5, 1.0, v_m.z);
    N = bump(N, v_w, surface.b, photo*(v_m.y > 0.5 && mat < 0.5 ? 0.018 : 0.009));
  }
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
  float shd = shadowAt(v_w, photo > 0.0 || fine > 0.0 ? geometryNormal : N);
  float ndl = max(dot(N, u_sun), 0.0);
  vec3 H = normalize(u_sun + u_view); float sp = pow(max(dot(N, H), 0.0), shin)*spec*(shin + 8.0)/24.0;
  if (photo > 0.0) {
    float coating = max(mud, dust);
    sp = mix(sp, armourSpec(N, H, ndl, mix(rough, 0.9, coating), f0), photo);
  }
  float sky = 0.62 + 0.38*N.z, ao = mix(0.74, 1.0, smoothstep(0.0, 0.9, v_h));
  vec3 bounce = u_dustCol*0.45*max(-N.z, 0.0) + u_dustCol*0.12*(1.0 - abs(N.z));
  vec3 col = alb*(u_amb*sky*ao + bounce + u_sunCol*ndl*shd) + u_sunCol*sp*shd;
  if (fine > 0.0) {
    // Combine daylight and broad reflections before converting back to display colour.
    // Contact occlusion darkens indirect light at the turret ring and under the hull.
    float coating = max(mud, dust);
    bool glass = mat > 4.5 && mat < 5.5;
    float closeRough = glass ? 0.29 : mix(rough, 0.42, wear);
    if (mat > 5.5 || (mat > 1.5 && mat < 2.5)) closeRough = 0.88;
    float closeF0 = glass ? 0.045 : mix(0.027, 0.16, wear)*(1.0 - 0.7*u_veh.y);
    float specular = armourSpec(N, H, ndl, mix(closeRough, 0.9, coating), closeF0);
    float contact = turretOcclusion(L)*mix(0.57, 1.0, smoothstep(0.12, 0.97, v_h));
    float skyLight = 0.34 + 0.66*smoothstep(-0.4, 0.95, N.z);
    vec3 indirect = (u_amb*skyLight + bounce*0.42)*contact;
    float fresnel = closeF0 + (1.0 - closeF0)*pow(1.0 - max(dot(N, u_view), 0.0), 5.0);
    float horizon = smoothstep(-0.7, 0.45, reflect(-u_view, N).z);
    vec3 environment = mix(u_dustCol*0.09, u_amb*0.61, horizon);
    vec3 direct = u_sunCol*ndl*shd*mix(0.82, 1.0, contact);
    vec3 linear = pow(max(alb, 0.0), vec3(2.2))*(indirect + direct)
      + u_sunCol*specular*shd + environment*fresnel*contact*mix(0.15, 0.55, 1.0 - closeRough);
    col = mix(col, pow(max(linear, 0.0), vec3(1.0 / 2.2)), fine);
  }
  float fd = length(v_w - u_flash.xyz); col += alb*vec3(1.0,0.72,0.42)*u_flash.w*pow(max(0.0, 1.0 - fd/16.0), 2.0)*2.2;
  col *= u_wear.w;
  o = vec4(haze(col), 1.0);
}`,
// Depth only (the shadow map).

// ---- Vegetation (js/vegetation.js): instanced trees, bushes and hedges. Vertex: position,
// normal, colour, [material (0 bark, 1 leaf card, 2 foliage shell), ao, sway, card cell], uv.
// Instance: [x, y, z, scale], [cos, sin, tint, seed], [sx, sy, sz, -].
treeVS: `#version 300 es
layout(location=0) in vec3 a_p; layout(location=1) in vec3 a_n; layout(location=2) in vec3 a_c; layout(location=3) in vec4 a_m; layout(location=4) in vec2 a_uv;
layout(location=5) in vec4 i_a; layout(location=6) in vec4 i_b; layout(location=7) in vec4 i_c;
uniform mat4 u_vp; uniform vec2 u_wind;
out vec3 v_w; out vec3 v_n; out vec3 v_c; out vec4 v_m; out vec2 v_uv; out float v_hz;
void main(){
  vec3 p = a_p*i_c.xyz*i_a.w;
  float ph = u_wind.y*1.3 + i_b.w*6.283 + a_p.z*0.25;
  p.xy += a_m.z*u_wind.x*vec2(sin(ph), cos(ph*0.83 + 1.1))*0.06*i_a.w;
  float c = i_b.x, s = i_b.y;
  vec3 w = i_a.xyz + vec3(c*p.x - s*p.y, s*p.x + c*p.y, p.z);
  vec3 n = normalize(a_n/i_c.xyz);
  v_w = w; v_n = vec3(c*n.x - s*n.y, s*n.x + c*n.y, n.z);
  float h = fract(i_b.w*7.31) - 0.5;
  v_c = a_c*i_b.z*vec3(1.0 + 0.12*h, 1.0, 1.0 - 0.12*h); v_m = a_m; v_uv = a_uv; v_hz = p.z;
  gl_Position = u_vp*vec4(w, 1.0);
}`,
// u_mode: 0 full, 1 cut-away circles, 2 trunks and branches only, 3 translucent canopy.
treeFS: `#version 300 es
precision highp float;
in vec3 v_w; in vec3 v_n; in vec3 v_c; in vec4 v_m; in vec2 v_uv; in float v_hz; out vec4 o;
uniform sampler2D u_leaf; uniform vec3 u_sun; uniform vec3 u_sunCol; uniform vec3 u_amb; uniform vec3 u_view;
uniform float u_snow; uniform int u_mode; uniform int u_msaa; uniform vec4 u_flash;
${NOISE_GLSL}
${HAZE_GLSL}
${SHADOW_GLSL}
${AIDS_GLSL}
void main(){
  float mat = v_m.x; vec3 alb = v_c; float a = 1.0;
  bool leaf = mat > 0.5;
  if (mat > 0.5 && mat < 1.5) {
    float cell = v_m.w; vec2 cc = vec2(mod(cell, 2.0), floor(cell*0.5));
    vec4 t = texture(u_leaf, (cc + clamp(v_uv, 0.004, 0.996))*0.5);
    a = t.a; alb *= t.rgb/max(t.a, 1e-3);
  }
  float keep = 1.0;
  if (u_mode == 1 && !(mat < 0.5 && v_hz < 2.6)) keep = cutKeep();
  else if (u_mode == 2 && leaf) discard;
  else if (u_mode == 3 && leaf) keep = 0.3*cutKeep();
  if (keep < 0.999 && keep <= ign(gl_FragCoord.xy)) discard;
  float s = clamp((a - 0.5)/max(fwidth(a), 1e-4) + 0.5, 0.0, 1.0);
  if (s <= 0.0 || (u_msaa == 0 && s < 0.5)) discard;
  vec3 N = normalize(v_n);
  if (!leaf && dot(N, u_view) < -0.2) N = -N;
  if (mat > 1.5) alb *= 0.78 + 0.4*vn(v_w.xy*3.1 + v_w.z*2.3);
  if (mat < 0.5) alb *= 0.8 + 0.3*vn(vec2((v_w.x + v_w.y)*9.0, v_w.z*1.7)); // bark furrows
  if (u_snow > 0.5) { // snow lying on branches and on the upper boughs
    float up = smoothstep(0.25, 0.75, N.z)*smoothstep(0.3, 0.55, vn(v_w.xy*2.7 + v_w.z*1.9));
    alb = mix(alb, vec3(0.9, 0.92, 0.96), up*(leaf ? 0.75 : 0.9));
  }
  float ao = v_m.y;
  float d = dot(N, u_sun);
  float ndl = leaf ? clamp((d + 0.4)/1.4, 0.0, 1.0) : clamp((d + 0.2)/1.2, 0.0, 1.0); // foliage wraps the light; bark a little
  float shd = shadowAt(v_w, N);
  // bark: more sky and bounce light (light off the leaves and the ground round a trunk), so a trunk
  // in the canopy's shadow reads as wood, not as a black stroke
  float ambK = leaf ? 1.0 : 1.6;
  vec3 col = alb*(u_amb*(0.62 + 0.38*N.z)*ao*ambK + u_sunCol*ndl*shd*(0.45 + 0.55*ao));
  if (leaf) col += alb*u_sunCol*0.18*max(-d, 0.0)*shd;                      // light through the leaves
  float fd = length(v_w - u_flash.xyz); col += alb*vec3(1.0,0.72,0.42)*u_flash.w*pow(max(0.0, 1.0 - fd/16.0), 2.0)*2.2;
  o = vec4(haze(col), u_msaa == 0 ? 1.0 : s);
}`,
treeDepthFS: `#version 300 es
precision mediump float;
in vec4 v_m; in vec2 v_uv; uniform sampler2D u_leaf; out vec4 o;
void main(){
  if (v_m.x > 0.5 && v_m.x < 1.5) { vec2 cc = vec2(mod(v_m.w, 2.0), floor(v_m.w*0.5)); if (texture(u_leaf, (cc + clamp(v_uv, 0.004, 0.996))*0.5).a < 0.5) discard; }
  o = vec4(1.0);
}`,
// Impostors: far trees as billboards of their own 3D mesh, captured at load (same pitch, the sun
// fixed to the camera, so they match the 3D tree they stand in for).
impVS: `#version 300 es
layout(location=0) in vec2 a_c; layout(location=1) in vec4 i_p; layout(location=2) in vec4 i_s; layout(location=3) in vec4 i_uv; layout(location=4) in vec4 i_t;
uniform mat4 u_vp; uniform vec3 u_R; uniform vec3 u_U;
out vec2 v_uv; out vec4 v_t;
void main(){
  vec3 p = i_p.xyz + u_R*((a_c.x - i_p.w)*i_s.x) + u_U*((a_c.y - i_s.z)*i_s.y);
  gl_Position = u_vp*vec4(p, 1.0);
  v_uv = vec2(mix(i_uv.x, i_uv.z, a_c.x), mix(i_uv.y, i_uv.w, a_c.y)); v_t = i_t;
}`,
impFS: `#version 300 es
precision highp float;
uniform sampler2D u_imp; uniform int u_mode; uniform int u_msaa; in vec2 v_uv; in vec4 v_t; out vec4 o;
${HAZE_GLSL}
${AIDS_GLSL}
void main(){
  vec4 c = texture(u_imp, v_uv); float a = c.a; if (a < 0.02) discard;
  float keep = u_mode == 1 ? cutKeep() : u_mode == 3 ? 0.3*cutKeep() : 1.0;
  if (keep < 0.999 && keep <= ign(gl_FragCoord.xy)) discard;
  float s = clamp((a - 0.45)/max(fwidth(a), 1e-4) + 0.5, 0.0, 1.0);
  if (s <= 0.0 || (u_msaa == 0 && s < 0.5)) discard;
  o = vec4(haze(c.rgb/a*v_t.rgb), u_msaa == 0 ? 1.0 : s);
}`,
// ---- See-through aids (js/aids.js): side-coloured silhouettes of men and vehicles hidden behind
// trees, walls and roofs (and inside smoke). silFS goes with figVS or meshVS; ghostVS/FS draw a
// man-shaped marker for men drawn as sprites or dots.
silFS: `#version 300 es
precision highp float;
in vec3 v_w; in vec3 v_n; out vec4 o;
uniform vec4 u_sil; uniform vec3 u_view; uniform int u_pass; uniform vec4 u_smoke[16]; uniform int u_nSmoke;
float smokeAt(vec2 p){ float s = 0.0; for (int i = 0; i < 16; i++) { if (i >= u_nSmoke) break; vec4 c = u_smoke[i]; vec2 d = p - c.xy; s += c.w*exp(-dot(d, d)/(2.0*c.z*c.z)); } return s; }
void main(){
  vec3 N = normalize(v_n); float rim = 1.0 - abs(dot(N, u_view));
  float a = u_sil.a;
  if (u_pass == 1) { a *= smoothstep(0.8, 2.5, smokeAt(v_w.xy)); if (a < 0.02) discard; }
  o = vec4(u_sil.rgb*(0.7 + 0.6*rim*rim)*a, a);
}`,
ghostVS: `#version 300 es
layout(location=0) in vec2 a_c; layout(location=1) in vec4 i_p; layout(location=2) in vec4 i_s; layout(location=3) in vec4 i_uv; layout(location=4) in vec4 i_t;
uniform mat4 u_vp; uniform vec3 u_R; uniform vec3 u_U; uniform vec3 u_toCam;
out vec2 v_q; out vec4 v_t; out float v_flat;
void main(){
  vec3 p = i_p.xyz + u_toCam*1.2 + u_R*((a_c.x - 0.5)*i_s.x) + u_U*(a_c.y*i_s.y);
  gl_Position = u_vp*vec4(p, 1.0); v_q = vec2(a_c.x - 0.5, a_c.y); v_t = i_t; v_flat = i_s.z;
}`,
ghostFS: `#version 300 es
precision highp float; in vec2 v_q; in vec4 v_t; in float v_flat; out vec4 o;
void main(){ // a head and a body, or a figure lying down
  vec2 q = v_q; float d;
  if (v_flat > 0.5) { d = length(vec2(q.x*1.0, (q.y - 0.5)*3.2)) - 0.44; }
  else { float head = length(vec2(q.x, q.y - 0.86)*vec2(1.0, 1.25)) - 0.13; vec2 b = vec2(abs(q.x)*1.7, q.y - 0.45); float body = length(vec2(b.x, max(abs(b.y) - 0.27, 0.0))) - 0.3; d = min(head, body); }
  float w = fwidth(d); float fill = 1.0 - smoothstep(-w, w, d); if (fill < 0.01) discard;
  float edge = smoothstep(-0.09, -0.02, d);
  vec3 c = mix(v_t.rgb*0.75, vec3(1.0) - (vec3(1.0) - v_t.rgb)*0.35, edge);
  float a = v_t.a*fill*(0.55 + 0.45*edge); o = vec4(c*a, a);
}`,
depthFS: `#version 300 es
precision mediump float; out vec4 o; void main(){ o = vec4(1.0); }`,
};

export { SH };
