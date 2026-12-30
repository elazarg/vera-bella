// Shaders: GLSL sources of the WebGL2 programs (gl.js compiles them).
import { DESERT_GLSL } from './desert.js';
import { WINTER_ROAD_GLSL } from './winter-road.js';
const NOISE_GLSL = `
float hsh(vec2 p){ p = fract(p*vec2(127.31,311.73)); p += dot(p, p+34.23); return fract(p.x*p.y); }
float vn(vec2 p){ vec2 i=floor(p), f=fract(p); vec2 u=f*f*(3.-2.*f);
  return mix(mix(hsh(i),hsh(i+vec2(1,0)),u.x), mix(hsh(i+vec2(0,1)),hsh(i+vec2(1,1)),u.x), u.y); }
float grain(vec2 p, float footprint){
  return (vn(p) - 0.5) * (1.0 - smoothstep(0.26, 0.72, footprint));
}
`;
// Distance falloff in field shots, screen-height veil on the map.
const SURFACES_GLSL = `
uniform highp sampler2DArray u_diffuse;
uniform highp sampler2DArray u_normalMap;
uniform bool u_scans;
vec3 diffuseAt(vec2 st, float layer) { return texture(u_diffuse, vec3(st.x,-st.y,layer)).rgb; }
vec2 normalAt(vec2 st, float layer) { return texture(u_normalMap, vec3(st.x,-st.y,layer)).rg*2.-1.; }
`;
const HAZE_GLSL = `
uniform vec4 u_haze; uniform float u_resY;
vec3 haze(vec3 c){
  if (u_haze.a < 0.) {
    float d = max(0., 1./gl_FragCoord.w-2.);
    return mix(c, u_haze.rgb, 1.-exp(u_haze.a*d));
  }
  return mix(c, u_haze.rgb, u_haze.a*smoothstep(.3,1.05,gl_FragCoord.y/u_resY));
}`;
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
uniform vec2 u_vegN; uniform float u_cell; uniform bool u_margin;
void main(){
  v_w=a_p; v_n=a_n; v_ao=a_ao;
  // In field footage unfold the map's vertical skirt into a faded backdrop.
  // The upper row still meets the surveyed edge at its precise height.
  if (u_margin && a_ao < -.5) {
    if (a_ao < -1.5) {
      // Continue each profile straight out. A radial fan lets cliffs
      // drift across the river while the depth texture stays parallel.
      vec2 node=round(a_p.xy/u_cell);
      v_w.xy+=11000.*(step(u_vegN-1.,node)-step(node,vec2(0.)));
    }
    v_ao=-3.; v_n=vec3(0.,0.,1.);
  }
  gl_Position = u_vp*vec4(v_w,1.); gl_Position.z += 1.4*u_dz;
}`,
terrainFS: `#version 300 es
precision highp float;
in vec3 v_w; in vec3 v_n; in float v_ao; out vec4 o;
uniform sampler2D u_alb; uniform sampler2D u_veg; uniform vec2 u_size; uniform vec2 u_vegN; uniform float u_cell;
uniform vec3 u_sun; uniform vec3 u_sunCol; uniform vec3 u_amb; uniform float u_snow; uniform float u_zEx; uniform vec3 u_soil;
uniform vec4 u_flash; uniform vec4 u_rock; uniform vec4 u_sward;
// relief for reading the ground from afar (scene.js buildReliefTexture, frame.js): slope texture (rg: dz/dx, dz/dy,
// square-root coded, mipmapped); u_relP x hillshade strength, y slope exaggeration, z contour lines on
uniform sampler2D u_rel; uniform vec4 u_relP; uniform bool u_desert;
${AIDS_GLSL}
// scene.js: material map [worn track, field, forest floor, mud], crater map (time, offset, radius),
// replay time, season (0 summer, 1 autumn, 2 winter, 3 snow)
uniform sampler2D u_tracks; uniform vec3 u_trackArea;
uniform sampler2D u_mat; uniform highp sampler2D u_crat; uniform vec4 u_cratM; uniform float u_t; uniform float u_season;
${NOISE_GLSL}
${HAZE_GLSL}
${SHADOW_GLSL}
${BUMP_GLSL}
${SURFACES_GLSL}
${DESERT_GLSL}
${WINTER_ROAD_GLSL}
// The aerial photographs have real edges. Crossfade each axis independently
// so neither patch wraps in the middle of the other patch's blend.
vec3 aerialAt(vec2 uv, float layer) {
  vec2 f = smoothstep(vec2(.30),vec2(.49),abs(fract(uv)-.5));
  vec3 a = mix(diffuseAt(uv,layer),diffuseAt(uv+vec2(.5,0.),layer),f.x);
  vec3 b = mix(diffuseAt(uv+vec2(0.,.5),layer),diffuseAt(uv+.5,layer),f.x);
  return mix(a,b,f.y);
}
// A thin, drifted covering on dormant grass. At Lanzerath the open
// pasture had 2–4 inches of snow (Wijers, Battle of the Bulge vol. 1,
// ch. 2). Draw it as a material. Nothing here raises the ground.
void snowSurface(vec2 p, float fw, vec4 mt, bool margin, inout vec3 alb, inout vec3 n) {
  // More grass tips on a shoulder, in the shelter of the pines and
  // where the ground was disturbed. Keep variation continuous in metres.
  float crest = texture(u_rel,(p/u_cell+.5)/u_vegN).b*4.-2.;
  float well = mt.g, wood = mix(.48*mt.b,1.,well), wear = mt.r;
  vec2 wind = mat2(.984,.178,-.178,.984)*p;
  float broad = vn(wind*vec2(.019,.014)+2.1)-.5;
  wind.x += broad*7.+1.8*vn(p*.071);
  float bank = vn(wind*vec2(.087,.043)-4.8)-.5;
  float ripple = grain(wind*vec2(.46,.147)+7.3,fw*.46);
  float strands = grain(wind*vec2(2.4,.57),fw*2.4);
  float drift = .25*broad+.24*bank+.19*ripple+.14*strands;
  // The snow scan contains visible clumps. Use its high frequencies for
  // individual tufts. Larger drifts follow the terrain and wind instead.
  vec2 a = wind/12.7;
  vec2 b = mat2(.8,.6,-.6,.8)*p/36.3 + vec2(.11,.10)*bank;
  float tip;
  vec3 straw = vec3(.45,.38,.29);
  if (u_scans) {
    float fleck = diffuseAt(a,10.).g-.53;
    float flake = diffuseAt(b,10.).g-.53;
    vec3 litter = diffuseAt(p*.45,4.);
    vec3 hay = diffuseAt(p*.29,0.);
    // Broad pasture variation and streaks of wind-packed snow remain
    // visible at ranges where the fine blades no longer resolve.
    float sod = diffuseAt(wind*vec2(.013,.008)+vec2(.03,.09)*bank,7.).g-.382;
    drift += .92*sod;
    straw = mix(hay*vec3(.71,.66,.57),litter*.82,wood);
    tip = -.93*fleck-.78*flake-.73*(hay.g-.51);
    vec2 micro = normalAt(a,10.) + .55*normalAt(b,10.);
    n = normalize(n+vec3(micro*.92,0.));
  } else tip = .31*grain(p*4.7,fw*4.7)+.17*grain(p*13.6,fw*13.6);
  float exposure = drift + .077*clamp(crest,-1.,1.) + .21*wood + .38*wear + tip;
  float tufts = smoothstep(.017,.395,exposure);
  float frost = clamp(.91-.43*drift-.29*tip,.73,.98);
  vec3 ice = vec3(frost-.015,frost-.008,frost);
  vec3 surface = mix(ice,straw,.86*tufts);
  // Preserve contact with walls, actual cuts and spoil, including
  // in the fallback shown before scans arrive.
  if (!margin) surface = mix(surface,alb,.09+.31*wear);
  alb = surface*(1.-.08*wood-.24*well);
}
void main(){
  vec2 wp = v_w.xy; float fw = length(fwidth(wp));
  vec3 landNormal = normalize(v_n), n = landNormal;
  bool margin = v_ao < -2.5;
  vec2 turned = mat2(0.8, -0.6, 0.6, 0.8) * wp;
  // Fade each grain scale before it becomes smaller than a pixel.
  float clods = grain(wp * 2.0, fw * 2.0);
  float grit = grain(turned * 6.3 + 7.7, fw * 6.3);
  float pebbles = grain(wp * 12.7 + 2.1, fw * 12.7);
  float roughness = 0.022 * clods + 0.010 * grit + 0.003 * pebbles;
  if (v_ao > -0.5) n = bump(n, v_w, roughness * mix(1.0, 0.4, u_snow), 1.0);
  if (v_ao < -0.5 && !margin) { // diorama skirt: soil cross-section
    float z = v_w.z; float band = vn(vec2((wp.x+wp.y)*0.3, z*2.2));
    vec3 c = u_soil*(0.62+0.4*band);
    float l = 0.55+0.45*max(dot(n,u_sun),0.);
    o = vec4(haze(c*l), 1.); return;
  }
  vec2 uv = vec2(wp.x/u_size.x, 1.0 - wp.y/u_size.y);
  // Continue the surrounding ground beyond the playable edge. Reflect
  // the low-frequency colour so a last texel never stretches to infinity.
  // Keep authored vegetation, roads and all activity inside the survey.
  vec2 terrainUV = margin ? 1.-abs(mod(uv,2.)-1.) : uv;
  vec4 ground = texture(u_alb, terrainUV);
  float inside = margin ? 0. : 1.-ground.a;
  vec3 alb = ground.rgb;
  vec4 veg = texture(u_veg, (wp/u_cell + 0.5)/u_vegN);
  if (margin) veg=vec4(0.,0.,veg.b,0.);
  float vh = veg.r*25.0;
  float crop = u_snow>.5 ? 0. : smoothstep(0.35,0.6,vh)*(1.0-smoothstep(2.0,3.0,vh));
  float rows = 0.5+0.5*sin(dot(wp, vec2(0.2,0.98))*8.37 + vn(wp*0.05)*2.0);
  alb *= mix(1.0, 0.86+0.24*rows, crop*(1.0-smoothstep(0.08,0.3,fw)));
  float det = clods * 0.20 + grit * 0.14 + grain(turned * 0.33 + 13.1, fw * 0.33) * 0.15;
  if (u_snow > 0.5) det *= 0.35;
  alb *= 1.0 + det;
  // broad patches of greener and yellower grass (sward varies over tens of metres)
  if (u_snow < 0.5) { float tint = vn(wp*0.021 + 5.3) - 0.5; alb *= vec3(1.0 + 0.10*tint, 1.0 + 0.04*tint, 1.0 - 0.12*tint); }
  // ---- ground materials close up (they fade to the albedo with distance)
  vec4 mt = texture(u_mat, uv);
  if (margin) mt = vec4(0.);
  float acrossRoad = 16.*veg.a-8.;
  float lane = !margin && abs(acrossRoad)<6. ? min(mt.r,mt.a*1.08) : 0.;
  float winterLane = u_snow>.5 ? lane : 0.;
  if (winterLane>0.) mt.ra = vec2(0.);
  else if (lane>0.) mt.a*=1.-.86*lane;
  float wear = mt.r, field = u_snow>.5 ? 0. : mt.g, wood = mt.b, mud = mt.a;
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
  bool snow = u_season > 2.5, winter = u_season > 1.5 && !u_desert;
  if (field > 0.05 && u_season > 0.5) { // furrows 0.35 m apart, with frost in winter
    float fq = dot(wp, vec2(0.2, 0.98)) + vn(wp*0.05)*1.5, f = fract(fq/0.35), ridge = sin(f*6.2832);
    vec3 nf = bump(n, v_w, ridge*0.05*det1, 1.0); n = normalize(mix(n, nf, field));
    vec3 soil = u_soil*(0.82 + 0.25*vn(wp*4.0))*(0.9 + 0.12*ridge);
    if (winter) soil = mix(soil, vec3(0.62, 0.6, 0.56), smoothstep(0.3, 1.0, -ridge)*0.25);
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
    // On winter pastures short grass and stiff stems break the reflection.
    // A dark, continuous pool reads as standing water on a map.
    wet = winter && !snow && u_scans ? pd*clamp(.61+.64*clods+.52*grit,.16,.94) : pd;
    alb *= 1.-.45*wet;
  }
  if (snow && u_haze.a < 0.) {
    snowSurface(wp,fw,mt,margin,alb,n);
    if (winterLane>0.) winterRoad(wp,fw,acrossRoad,winterLane*(1.-smoothstep(0.,.4,mt.g)),alb,n,wet);
  }
  if (u_desert) {
    // No simulated objects or tracks in the decorative margin.
    if (margin) { mt=vec4(0.); alb=vec3(.79,.70,.51); }
    desertSurface(wp,fw,mt,alb,landNormal,n);
  } else if (u_scans && !snow) {
    // Photographic microrelief follows the same field, wear and wood masks
    // as the map. Offset and turn the second layer to break up repeats.
    vec2 patchUV = wp*.094;
    float cover = vn(patchUV) * .68 + vn(wp*.47) * .32;
    float dry = smoothstep(.21,1.02,cover+.20*field+.24*min(u_season,1.));
    vec2 a = wp*.44;
    vec2 b = turned*.38 + 3.37;
    vec3 grass = diffuseAt(a,0.)*vec3(.63,.73,.55);
    vec3 hay = diffuseAt(b,1.)*vec3(1.04,1.06,.87);
    vec3 base = mix(grass,hay,dry);
    vec2 micro = mix(normalAt(a,0.),mat2(.8,.6,-.6,.8)*normalAt(b,1.),dry);
    float litter = smoothstep(.04,.89,wood);
    base = mix(base,diffuseAt(wp*.315,4.)*.84,litter);
    micro = mix(micro,normalAt(wp*.315,4.),litter);
    if (u_rock.a > .5) {
      base = diffuseAt(a,3.)*vec3(1.02,.96,.84);
      micro = normalAt(a,3.);
    }
    // Wider scans retain broken sward, bare ground and rain wash even
    // when the individual blades have become smaller than a pixel.
    vec2 bigUV = turned/16.2;
    vec2 drift = vec2(vn(wp*.031),vn(wp*.045+7.))-.5;
    vec2 broad = (wp+drift*3.5)/27.;
    vec2 meadow = bigUV+.14*drift;
    vec3 sod = diffuseAt(meadow,7.);
    vec3 silt = diffuseAt(broad,8.);
    float mulch = dot(sod,vec3(.32,.56,.12));
    float sodVar = clamp((mulch-.394)*3.4,-.5,.58);
    float siltVar = clamp((silt.r-.43)*3.1,-.5,.58);
    float tussock = clamp((dot(grass,vec3(.25,.6,.15))-.32)*2.,-.34,.54);
    float growth = .44*vn(wp*.035+5.1)+.32*vn(turned*.13+1.89)+.24*vn(wp*.4+drift);
    float bare = smoothstep(.51,.81,growth+.12*siltVar+.06*sodVar);
    float ft = smoothstep(.012,.11,fw);
    vec2 needles = normalAt(meadow,7.);
    if (u_rock.a > .5) {
      vec3 scree = diffuseAt(broad*1.5,9.);
      base = mix(base,scree*vec3(1.12,1.07,.97),clamp(.68+.31*ft+.3*(growth-.6),.32,.93));
      micro += normalAt(broad*1.5,9.)*.75;
    } else {
      float fresh = smoothstep(.12,1.,cover+.21*field+.17*min(u_season,1.)+.11*siltVar);
      vec3 greens = u_sward.rgb*mix(vec3(.62,.72,.70),vec3(.98,.87,.83),fresh);
      vec3 pasture = mix(greens,silt*vec3(.88,.96,.84),.46*bare);
      pasture *= 1.+sodVar*.63+siltVar*.30+tussock*.54;
      if (winter) {
        float stalks = diffuseAt((turned+drift*1.9)/52.,7.).g-.38;
        pasture *= vec3(1.02,.97,.92)*(1.+1.55*stalks+.41*sodVar);
      }

      if (u_sward.w>0.) {
        // Uneven hay swaths, intermittent flattened grass along their
        // margins, and the finer linear grain left in a cut meadow. Bend
        // the passes together in world space. They should hold still on
        // a pan and disappear before the ground sampling aliases.
        vec2 strip = mat2(.966,-.259,.259,.966)*wp;
        float bend = drift.x*.84+drift.y*.66+2.8*sin(.013*strip.y);
        float along = strip.y;
        float across = strip.x + bend;
        float boundary = across + .53*clods + .19*grit + .43*sodVar;
        float parcel = floor(boundary/89.);
        float border = abs(fract(boundary/89.+.5)-.5)*89.;
        float straw = hsh(vec2(parcel,1.7));
        float run = across + along*(straw-.5)*.17;
        float fleck = vn(vec2(run*2.15,along*.22));
        float row = run + .11*(fleck-.5)+.028*grit;
        float width = 2.61+.71*straw;
        float band = row / width;
        float even = .5+.5*sin(band*3.14159);
        float pressed = 1.-smoothstep(.042,.15,abs(fract(band)-.5));
        float tuft = grain(vec2(row*4.71,along*.54),fw*4.71);
        float strawLight = grain(vec2(row*.8,along*.036),fw*.8);
        float flatten = smoothstep(.28,.78,growth+.28*fleck);
        float harvested = .45 + .43*field + .23*flatten;
        vec2 grassUV = (turned + 1.65*drift)/104.;
        vec3 raw = aerialAt(grassUV,11.);
        float turf = dot(raw,vec3(.24,.61,.15))-.476;
        vec2 cropUV = vec2(across,along)/126.;
        vec3 strawScan = aerialAt(cropUV,12.);
        float cropLight = dot(strawScan,vec3(.24,.61,.15))-.497;
        float ploughed = clamp(.8*field+.35*straw,.04,.95);
        vec3 hay = mix(raw*vec3(.6,.66,.47),strawScan*vec3(.84,.73,.49),ploughed);
        hay *= 1.+sodVar*.34+tussock*.38+mix(turf*2.8,cropLight*1.9,ploughed);
        pasture = mix(pasture,hay,.61);
        pasture *= 1.-.14*(1.-smoothstep(.05,.78,border));
        float fieldEdge = smoothstep(0.,.52,border);
        pasture *= mix(vec3(.87,.93,.98),vec3(1.29,1.05,1.09),mix(.5,straw,fieldEdge));
        pasture *= 1.+harvested*(.17*(even-.5)+.33*tuft+.21*strawLight+
          .18*(fleck-.5)-.13*pressed*flatten)*(1.-smoothstep(.17,.56,fw));
        pasture = mix(pasture,u_soil*vec3(.97,.97,.92),.21*bare*pressed*flatten);
      }
      base = mix(base,pasture,(.52+.31*ft)*(1.-litter));
      micro += needles*(.86+.34*ft)*(1.-litter);
    }
    float path = smoothstep(.03,.68,wear+mud*.85+(tussock*.52+sodVar*.31)*smoothstep(.012,.25,wear+mud));
    float dirt = smoothstep(.16,.68,cover*.5+mud+u_season*.16);
    vec3 soil = mix(diffuseAt(a,5.)*.84,diffuseAt(b*.86,2.)*vec3(1.,.94,.87),dirt);
    soil = mix(soil,silt*(.69+.3*sodVar+.31*mulch),.49);
    base = mix(base,soil,path);
    micro = mix(micro,mix(normalAt(a,5.),normalAt(b*.86,2.),dirt),path);
    vec3 tint = alb / max(.22,dot(alb, vec3(.26,.63,.11)));
    base *= mix(vec3(1.),tint,.32) * (.865+.25*vn(wp*.22+4.));
    float surface = (1.-smoothstep(.22,1.6,fw)) * (1.-.8*wet) * (1.-smoothstep(.02,.6,veg.b));
    alb = mix(alb*vec3(.93,.90,.97),base,surface*(.88-.23*field));
    n = normalize(n + vec3(micro,0.)*surface*.81);
    alb *= 1.+surface*(.18*siltVar+.11*sodVar+.09*grit);
  }
  if (lane>.015 && !snow && u_haze.a<0.) {
    // Paired, interrupted wheel marks on the old road. Their spacing is
    // in metres and does not change with zoom. The live tracks follow.
    float drift=.52*(vn(wp*.076)-.5)+.14*clods+.042*grit;
    float dist=abs(abs(acrossRoad+drift)-.89);
    float mark=1.-smoothstep(.11,.38+min(.36,fw),dist);
    float lip=1.-smoothstep(.02,.17+min(.32,fw),abs(dist-.32));
    float fleck=grain(wp*1.83,fw*1.83)+.78*grain(wp*8.4,fw*8.4);
    float stone=.5*fleck;
    if (u_scans) stone+=diffuseAt(wp/3.1,5.).g-.43;
    float strength=(1.-smoothstep(.2,.93,fw))*(.37+.8*vn(wp*.22));
    float tone=1.+.33*stone+.16*(vn(turned*.4)-.5)+strength*(.081*lip-.208*mark);
    vec3 gravel=mix(alb,u_desert ? vec3(.62,.54,.413) : vec3(.52,.439,.337),.32);
    alb=mix(alb,gravel*tone,lane);
    if (!u_desert) wet*=1.-lane*(1.-.35*mark);
    n=normalize(mix(n,bump(n,v_w,(.023*stone-.026*mark+.013*lip)*strength,1.),lane*.69));
  }
  if (!u_desert && veg.b>.01 && u_haze.a<0.) {
    // A wind-ruffled surface below the decking. Use the depth mask,
    // including beneath the flat bridge mark on older overview rasters.
    float water=smoothstep(.16,.83,veg.b);
    float gust=grain(turned/vec2(25.,7.),fw/7.);
    float wave=grain(turned*vec2(.86,2.3),fw*2.3);
    float chop=grain(wp*vec2(4.,9.),fw*9.);
    vec3 river=mix(vec3(.232,.321,.306),vec3(.102,.226,.262),water);
    river*=1.+.17*gust+.29*wave+.26*chop;
    alb=mix(alb,river,water);
    landNormal=normalize(mix(landNormal,vec3(0.,0.,1.),water));
    n=normalize(mix(n,vec3(.16*wave,.11*wave+.13*chop,1.),water));
    wet*=1.-water;
  }
  if (inside>.01) {
    // No snow under intact eaves. Keep the actual ground height and let
    // daylight reach the edges of the shelter through its openings.
    float litter=.19*clods+.14*grit+.31*(vn(wp*.73)-.5);
    vec3 floorColour=vec3(.245,.207,.166)*(1.+litter);
    float shelter=smoothstep(.05,.91,inside);
    alb=mix(alb,floorColour,shelter);
    wet*=1.-shelter;
  }
  if (u_trackArea.z>0. && !margin) {
    vec2 trail=(wp-u_trackArea.xy)*u_trackArea.z;
    float edge=1.-smoothstep(.84,.99,max(abs(trail.x),abs(trail.y)));
    float track=texture(u_tracks,.5+.5*trail).r*edge*(1.-smoothstep(.04,.22,veg.b));
    track*=clamp(.87+.24*grit+.3*clods+.36*pebbles,.31,1.);
    if (snow) track*=smoothstep(.36,.75,alb.b); // little cover left in a bare tree well
    // A slumped lip around the depression catches light. It disappears
    // as soon as the footprint is too small to resolve the rim.
    float lip=snow ? smoothstep(.01,.16,track)*(1.-smoothstep(.16,.4,track))*
      (1.-smoothstep(.015,.075,fw)) : 0.;
    vec3 under=snow ? vec3(.47,.50,.55) : u_soil*(.67+.36*vn(wp*2.7));
    alb=mix(alb,under,.53*track)*(1.-.28*track);
    alb+=.092*lip;
    n=bump(n,v_w,track-.24*lip,snow ? -.048 : -.032);
  }
  // shell and grenade craters from the replay, from the moment of detonation
  if (u_cratM.w > 0.5 && !margin) {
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
  float ao = margin ? .86 : u_desert ? mix(.86,clamp(v_ao,0.,1.),.24) : clamp(v_ao,0.,1.);
  vec3 amb = u_amb*(0.55+0.45*ao)*(0.74+0.26*landNormal.z); // sky fill follows the landform
  amb += vec3(0.05,0.04,0.02)*max(dot(landNormal,-vec3(u_sun.xy,0.)),0.);
  float shd = margin ? 1. : shadowAt(v_w, n);
  shd = max(shd, (1.0 - cutKeep())*0.75); // inside a canopy cut-away (viewer aid) the ground is lit enough to read
  if (winter && !snow) { // winter without snow: hoar frost lingers where the sun does not reach
    float fr = (1.0 - shd*smoothstep(0.1, 0.5, ndl))*(0.55 + 0.45*vn(wp*0.9))*(1.0 - wear)*(1.0 - wet);
    alb = mix(alb, vec3(0.74, 0.76, 0.78), fr*0.4*(1.0 - field*0.5));
  }
  vec3 c = alb*(amb*(0.85 + 0.15*shd) + u_sunCol*ndl*(0.7+0.3*ao)*shd);
  if (wet > 0.0) { vec3 R = reflect(-u_sun, n); c += vec3(0.25, 0.27, 0.3)*wet*pow(max(R.z, 0.0), 6.0)*0.5 + wet*0.04; }
  // light of a detonation
  float fd = length(v_w - u_flash.xyz);
  c += alb*vec3(1.0,0.72,0.42)*u_flash.w*pow(max(0.0, 1.0 - fd/16.0), 2.0)*2.2;
  if (u_relP.x > 0.0 && !u_desert && !margin) { // desert already uses the smoothed slopes
    vec2 q = texture(u_rel, (wp/u_cell + 0.5)/u_vegN).rg*2.0 - 1.0, g = sign(q)*q*q*2.0;
    vec3 nh = normalize(vec3(-g*u_relP.y, 1.0));
    float hs = max(dot(nh, u_sun), 0.0)/max(u_sun.z, 0.25);
    c *= mix(1.0, clamp(0.2 + 0.8*hs, 0.3, 1.5), u_relP.x);
  }
  if (u_relP.z > 0.5 && !margin) { // contour lines: every 10 m, heavier every 50 m; the fine ones fade out where they crowd
    float h = v_w.z/u_zEx, fh = max(fwidth(h), 1e-4);
    float d10 = abs(fract(h/10.0 + 0.5) - 0.5)*10.0/fh, d50 = abs(fract(h/50.0 + 0.5) - 0.5)*50.0/fh;
    float minor = (1.0 - smoothstep(0.35, 1.0, d10))*smoothstep(3.0, 6.0, 10.0/fh);
    float major = (1.0 - smoothstep(0.8, 1.6, d50))*smoothstep(2.0, 4.0, 50.0/fh);
    c = mix(c, vec3(0.30, 0.17, 0.07), max(minor*0.45, major*0.85));
  }
  // gentle edge darkening near the map border
  float e = min(min(wp.x, u_size.x-wp.x), min(wp.y, u_size.y-wp.y));
  if (snow && u_haze.a < 0.) c = mix(c,u_haze.rgb,.92*smoothstep(0.,185.,-e));
  else if (u_desert && u_haze.a < 0.) c = mix(c,u_haze.rgb,.22*smoothstep(0.,380.,-e));
  else if (u_haze.a < 0.) c = mix(c,u_haze.rgb,.84*smoothstep(0.,230.,-e));
  else c *= 0.82 + 0.18*smoothstep(0., 12., e);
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
${SURFACES_GLSL}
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
  float inset = .6+.4*smoothstep(.04,.25,min(fx,fy));
  float sky = smoothstep(lo.y,hi.y,vy)*(.42+.52*r);
  return vec4(mix(vec3(.06,.066,.07),vec3(.3,.34,.38),sky)*inset,1.);
}
// Moss collects in sheltered patches and runoff follows the roof slope.
// Filter the courses by their screen footprint so they don't crawl on a pan.
vec3 roofSurface(vec3 c, inout vec3 n, vec2 uv, float lengthM) {
  float clay = smoothstep(.05,.17,c.r-c.b);
  float fw = max(fwidth(uv.x), fwidth(uv.y));
  float detail = 1.-smoothstep(.041,.174,fw);
  float patchiness = vn(v_w.xy*.32+v_w.z*.04);
  float run = vn(uv*vec2(1.44,.32)+patchiness);
  float speck = grain(uv*6.47,fw*6.47);
  // Use the existing rock scan as a monochrome weathering mask.
  float grit = u_scans ? clamp((diffuseAt(uv*.19+v_w.xy*.04,9.).r-.5)*2.,-.33,.33) : speck*.35;
  float coarse = .53*patchiness+.29*run+.18*(.5+speck)+.52*grit;
  float damp = 1.-smoothstep(0.,1.8,uv.y);
  float moss = smoothstep(.54,.85,coarse+.12*damp);
  float value = dot(c,vec3(.29,.59,.12));
  vec3 faded = value*mix(vec3(.96,1.,1.02),vec3(1.22,1.05,.88),clay);
  c = mix(c,faded,.45);
  c = mix(c,value*vec3(.63,.63,.49),moss*.76);
  c *= (.94+.21*(run-.5)+.29*(patchiness-.5)+.32*speck+.72*grit)*(1.-.21*damp);
  vec2 cell = uv / mix(vec2(.21,.22),vec2(.25,.29),clay);
  cell.y += .12*(run-.5);
  float row = floor(cell.y);
  cell.x += .5*mod(row,2.)+.17*hsh(vec2(row,5.));
  vec2 f = fract(cell);
  float edge = smoothstep(.01,.15,min(f.x,1.-f.x));
  float lap = smoothstep(.02,.23,f.y);
  float glaze = hsh(floor(cell))-.5;
  float curve = sin(f.x*3.14159);
  c *= mix(.94, (.88+.12*edge)*(.79+.21*lap)*(1.+.21*glaze), detail);
  // The capping tiles sit across both slopes at the ridge.
  float crest = lengthM-uv.y;
  float trim = (1.-smoothstep(.11-fw*.5,.13+fw*.5,crest))*(1.-smoothstep(.16,.35,fw));
  c *= 1.+trim*(.17-.28*detail*(1.-smoothstep(.0,.13,fract(uv.x/.38))));
  c *= 1.-.26*(1.-smoothstep(.01,.07+fw,abs(crest-.16)))*detail;
  float height = detail*(.009*curve*clay+.011*(lap-f.y)+.006*glaze+.01*speck);
  n = bump(n,v_w,height+.031*trim+.024*run+.023*grit,1.);
  return c;
}
// Stone, brick and lime render share rain streaks and damp footings.
// Use world metres for the courses across adjoining pieces of the same wall.
vec3 facade(vec3 c, inout vec3 n, float mat, float v) {
  vec2 p = abs(n.z) > .6 ? v_w.xy : vec2(dot(v_w.xy,vec2(n.y,-n.x)),v_w.z);
  float fw = length(fwidth(v_w));
  float mottling = vn(p*.63+5.7), rain = vn(p*vec2(1.71,.26)+mottling*.62);
  float grit = grain(p*6.,fw*6.);
  float stain = .46*mottling+.54*rain+grit*.23;
  float foot = 1.-smoothstep(.02,.42+1.6*stain,v);
  float relief = grit*.012 + .012*mottling;
  if (mat == 10.) { // stone and rubble courses with irregular joints
    float layer = p.y/.26+.31*vn(vec2(p.x*.44,4.2))+.16*grit;
    float row = floor(layer);
    vec2 cell = vec2(p.x/(.35+.25*hsh(vec2(row,4.)))+.5*row,layer);
    vec2 edge = min(fract(cell),1.-fract(cell));
    float block = smoothstep(.0,.09,min(edge.x,edge.y));
    float detail = 1.-smoothstep(.06,.23,fw);
    c *= mix(.91,(.86+.23*hsh(floor(cell)))*(.78+.22*block),detail);
    relief += .01*block*detail;
  } else if (mat == 8.) { // exposed masonry showing through old plaster
    float wear = smoothstep(.62,.8,stain+.12*foot);
    c = mix(c,vec3(.46,.39,.32),wear*.71);
    relief -= wear*.014;
  } else { // brick, staggered courses
    float row = floor(p.y/.076);
    vec2 cell = vec2(p.x/.18+.5*mod(row,2.),p.y/.076);
    vec2 edge = min(fract(cell),1.-fract(cell));
    float brick = smoothstep(0.,.08,edge.x)*smoothstep(0.,.14,edge.y);
    float detail = 1.-smoothstep(.017,.093,fw);
    vec3 b = c*(.77+.32*hsh(floor(cell)));
    c = mix(c*.93,mix(vec3(.51,.47,.4),b,brick),detail);
    relief += .005*brick*detail;
  }
  if (u_haze.a < 0.) {
    float grit2 = u_scans ? diffuseAt(p*.18,9.).r-.5 : grit*.3;
    c *= (.94+.26*(rain-.5)+.19*grit+1.4*grit2)*(.85+.26*mottling);
    c *= mix(vec3(1.),vec3(.52,.53,.44),foot);
    n = bump(n,v_w,relief+.026*grit2,1.);
  }
  return c;
}
// The roof, fascia and chimney share a single canopy cutaway.
void roofCut() {
  if (u_roofMode == 2) discard;
  float keep = u_roofMode == 1 ? cutKeep() : u_roofMode == 3 ? .3 : 1.;
  if (keep < .999 && keep <= ign(gl_FragCoord.xy)) discard;
}
// mat: 0 stone/brick, 1 earth bank, 1.25 loose spoil, 1.375 snowy roadside, 2 sandbags, 3 planks, 4 cut earth;
// buildings and dressings (js/buildings.js, scene.js): 8 rendered house wall with windows, 9 roof
// tiles, 10 stone house front (upper windows), 11 brick house front (upper windows), 12 coping,
// 13 brick wall, 14 brick house wall with windows. Bridge materials
// 15 paved deck, 16 timber deck, 17 metal deck, 18 truss, 19 fittings, 20 stone towers.
// 21 timber window and door frames, 22 open shutters.
// v is height above the foot for walls, and minus the depth below ground inside a dug position.
void main(){
  vec3 n = normalize(v_n); vec3 c = v_c; float u = v_m.x, v = v_m.y, mat = v_m.z;
  if (abs(mat-.25) < .01 || abs(mat-13.25) < .01) roofCut();
  if (mat>=20.5) {
    float fw=length(fwidth(v_w));
    float detail=1.-smoothstep(.02,.22,fw);
    float plank=floor(u/.155), crack=abs(fract(u/.155)-.5);
    float wear=vn(vec2(v_w.x+v_w.y,v_w.z)*vec2(6.3,1.45));
    c*=.76+.36*wear+.13*hsh(vec2(plank,3.5));
    if (mat>21.5) {
      float iron=1.-smoothstep(.025,.046,min(abs(v-.22),abs(v-1.02)));
      c*=1.-detail*.49*smoothstep(.39,.5,crack);
      c=mix(c,vec3(.132,.13,.12),.92*detail*iron);
      c+=vec3(.14,.14,.15)*detail*(1.-smoothstep(.0,.069,v));
    }
    float ndl=max(dot(n,u_sun),0.);
    vec3 light=u_amb*(.72+.2*n.z)+u_sunCol*ndl*shadowAt(v_w,n);
    o=vec4(haze(c*light),1.); return;
  }
  if (mat>=14.5) {
    mat=floor(mat+.5);
    if (mat==18.) {
      if (u_haze.a>=0.) discard; // leave the crossing clear on the map
      roofCut();
    }
    vec2 q=v_m.xy;
    float fw=length(fwidth(q));
    if (mat==20.) {
      if (v>2.4) roofCut();
      vec2 plane=vec2(v_w.x+v_w.y,v_w.z);
      float soot=vn(vec2(plane.x*1.65,plane.y*.13));
      float courses=floor(plane.y/.31);
      vec2 st=plane/vec2(.64,.31)+vec2(.5*mod(courses,2.),0.);
      vec2 edge=min(fract(st),1.-fract(st));
      float block=1.-smoothstep(.09,.44,length(fwidth(plane)));
      c*=.73+.27*soot+.2*vn(plane*.6);
      c*=mix(1.,(.77+.43*hsh(floor(st)))*(.68+.32*smoothstep(.0,.046,min(edge.x,edge.y))),block);
      if (v>4. && abs(n.z)<.1) {
        float slit=abs(fract(u/3.)-.5);
        float slot=1.-smoothstep(.026,.044,slit);
        c*=1.-.83*slot*(1.-smoothstep(.43,.5,abs(v-7.6)));
      }
    } else if (mat<17.5) {
      float patches=vn(v_w.xy*.51)-.5;
      float dust=.66*grain(q*1.8,fw*1.8)+.8*grain(q*8.2,fw*8.2);
      float wheel=1.-smoothstep(.26,.68,abs(abs(v)-1.15+.2*patches));
      if (mat==16.) {
        float grainAlong=grain(q*vec2(27.,1.3),fw*27.);
        float plank=u/.23, seam=min(fract(plank),1.-fract(plank));
        float mask=1.-smoothstep(.032,.21,fw);
        float shade=.8+.33*hsh(vec2(floor(plank),floor(v/3.5)));
        float groove=.39*exp(-1.5*pow(seam/max(.048,fwidth(plank)),2.))*.048/max(.048,fwidth(plank));
        c*=mix(1.,shade*(1.-groove)+.13*grainAlong,mask);
      } else if (mat==17.) {
        float strip=fract(u/.48);
        float seam=min(strip,1.-strip);
        float tread=.66+.34*smoothstep(.0,.035,seam);
        c*=mix(1.,tread,1.-smoothstep(.05,.48,fw));
        c*=.94+.14*vn(vec2(u/7.,v*6.));
      } else if (u_scans) {
        c*=clamp(1.+.94*(diffuseAt(q*.28,5.).g-.45),.68,1.29);
      }
      c*=1.+.22*patches+.23*dust-.17*wheel;
    } else {
      float wear=vn(v_w.xy+v_w.z*vec2(.9,.51));
      c*=.86+.24*wear;
      if (mat==18.) c=mix(c,vec3(.34,.214,.15),.36*smoothstep(.56,.92,wear));
    }
    float ndl=max(dot(n,u_sun),0.);
    vec3 light=u_amb*(.79+.19*n.z)+u_sunCol*ndl*shadowAt(v_w,n);
    o=vec4(haze(c*light),1.); return;
  }
  if (mat > 7.5) {
    float m = floor(mat + 0.5), glass = 0.0, seed = floor(u/9.0);
    if (m == 9.0) { // roof tiles, opened by the canopy aids like the trees
      roofCut();
      if (u_haze.a < 0.) c = roofSurface(c,n,vec2(u,v),(mat-9.)*100.);
      else c *= .84 + .12*vn(v_w.xy*.6); // plain overview colour
      if (u_snow > 0.5) {
        // Thin the blanket in long runs down the tiles and at the drips.
        // Exposure changes across the ridge, with bare slate at the lip.
        float fw=max(fwidth(u),fwidth(v));
        float drift=vn(v_w.xy*.21+n.xy*2.4);
        float run=vn(vec2(u*.84,v*.28)+drift);
        float dust=grain(v_w.xy*3.8,fw*3.8);
        float lip=1.-smoothstep(.03,.27+.68*run,v);
        float wind=vn(v_w.xy*.042+v_n.xy*.41);
        float ridge=1.-smoothstep(.02,.44,(mat-9.)*100.-v);
        float sun=max(dot(v_n.xy,normalize(u_sun.xy+vec2(.0001))),0.);
        float scoured=vn(vec2(u*2.9,v*.33)+drift+wind*.7);
        float cover=.45*drift+.38*run+.17*scoured+.092*dust-.29*lip+.085*v_n.x;
        cover+=.35*(wind-.5)-.12*sun-.12*ridge;
        float ice=.14+.815*smoothstep(.1,.46,cover);
        vec3 frost=vec3(.92,.935,.967)*(.93+.069*drift+.072*dust+.037*scoured);
        c=mix(c,frost,ice);
      }
    } else if (m == 12.0) { // coping stones
      float j = fract(u/0.6); c *= (0.95 + 0.12*hsh(vec2(floor(u/0.6), 1.0)))*(0.72 + 0.28*smoothstep(0.0, 0.03, j)*smoothstep(1.0, 0.97, j));
      if (u_snow > 0.5 && n.z > 0.5) c = mix(c, vec3(0.93,0.95,0.98), 0.85);
    } else {
      c = facade(c,n,m,v);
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
  if (abs(mat-1.4375) < .01) { // scraped tank berms, js/berms.js
    // Use local metres to avoid precision loss in fine grain on large
    // maps. Three-axis sampling follows the cut faces over the shoulders.
    float fw = length(fwidth(v_w));
    vec2 q = vec2(u,v);
    vec2 micro = vec2(0.);
    float wash = grain(q*vec2(1.72,.93),fw*1.72);
    float gravel = .16*grain(q*7.3,fw*7.3);
    float grit = .11*grain(q*34.,fw*34.);
    float loose = smoothstep(.22,.93,n.z+.26*wash);
    if (u_scans) {
      vec3 w = n*n;
      vec3 p = v_w*.129;
      gravel += dot(w,vec3(diffuseAt(p.yz,9.).g,diffuseAt(p.xz,9.).g,diffuseAt(p.xy,9.).g))-.413;
      p = v_w*.34;
      grit += dot(w,vec3(diffuseAt(p.yz,2.).g,diffuseAt(p.xz,2.).g,diffuseAt(p.xy,2.).g))-.265;
      micro = normalAt(q*.34,2.);
    }
    c = mix(c,u_top,.045+.26*loose);
    c *= clamp(.949+.097*wash+1.52*gravel+1.98*grit,.49,1.37);
    float shade = shadowAt(v_w,n);
    vec3 sky = u_amb*(.81+.19*n.z)*(.89+.11*shade);
    sky += vec3(.06,.05,.03)*max(dot(n,-vec3(u_sun.xy,0.)),0.);
    // Resolve fine texture with the normal map. Screen derivatives of
    // gravel alone leave 2 x 2 squares in direct sun.
    n = bump(n,v_w,.021*wash+.007*gravel,1.);
    vec3 t = vec3(-n.y,n.x,0.);
    n = normalize(n+.64*(micro.x*t+micro.y*cross(n,t)));
    float ndl = max(dot(n,u_sun),0.);
    o = vec4(haze(c*(sky+u_sunCol*ndl*shade)),1.);
    return;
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
    if (mat > 1.125) turf *= smoothstep(.44,1.,u);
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
  } else { // freshly cut earth: irregular strata and spade marks
    vec2 q = v_w.xy + v_w.z * vec2(.37,-.61);
    float fw = length(fwidth(v_w)), marks = grain(q*10.,fw*10.);
    float loam = vn(q*1.9);
    float bands = vn(vec2(q.x-q.y, v*5. + loam*2.));
    c *= .59 + .38*loam + .24*bands + .33*marks;
    n = bump(n, v_w, marks*.012 + bands*.023, 1.);
  }
  if (u_scans && mat > 1.125 && mat < 1.5) {
    // The inner lip is bare, the outer skirt blends with the surrounding sod.
    // World-space coordinates keep the grain continuous over bent shoulders.
    vec2 q = v_w.xy + vec2(.31,-.45)*v_w.z;
    vec2 st = v_w.xy*.88;
    float broken = .58*vn(q*1.44)+.42*vn(q*7.6);
    float turf = smoothstep(.58,1.22,u+1.23*(broken-.46));
    vec3 w = v_n*v_n;
    vec3 earth = w.x*diffuseAt(v_w.yz,2.) + w.y*diffuseAt(v_w.xz,2.) + w.z*diffuseAt(st,2.);
    earth *= vec3(.98,.94,.89) / max(.1,w.x+w.y+w.z);
    vec3 litter = diffuseAt(q*.49,4.) * vec3(.89,.86,.82);
    vec3 dirt = mix(earth,litter,smoothstep(.31,.79,broken));
    vec3 grass = mat>1.32 ? diffuseAt(q*.38,5.)*.84 : diffuseAt(q*.42,0.) * vec3(.51,.65,.48);
    c = mix(c,mix(dirt,grass,turf),.73) * (.72+.56*broken);
    vec2 micro = normalAt(st,2.);
    n = normalize(n + vec3(micro,0.)*.96);
  } else if (u_scans) {
    vec3 surface = normalize(v_n);
    vec3 t = abs(surface.z) > .86 ? vec3(1.,0.,0.) : normalize(cross(vec3(0.,0.,1.),surface));
    vec3 b = cross(surface,t);
    vec2 st = vec2(dot(t,v_w),dot(b,v_w));
    float bank = mat > .5 && mat < 1.5 ? 1. : 0.;
    float soil = mat > 3.5 ? 2. : 4.;
    float layer = bank > .5 ? 4. : (mat < .5 ? 5. : soil);
    st *= mat > 3.5 ? .84 : .61;
    vec3 scan = diffuseAt(st,layer);
    vec2 micro = normalAt(st,layer);
    float turf = bank*smoothstep(.33,.9,surface.z);
    scan = mix(scan, diffuseAt(v_w.xy*.48,0.)*vec3(.62,.75,.52),turf);
    c = mix(c,scan,bank > .5 ? .66 : mat > 3.5 ? .45 : .14);
    n = normalize(n + (micro.x*t + micro.y*b)*.84);
  }
  if (u_snow > 0.5 && v > -0.05) {
    // Wind and disturbed soil break the crust on exposed spoil. Keep the
    // inner face and the lip darker than the snow on the outer shoulder.
    float broken = .64*vn(v_w.xy*1.9)+.36*vn(v_w.xy*6.2);
    float layer = smoothstep(.41,.91,n.z+.35*(broken-.5));
    if (mat>1.32 && mat<1.5) {
      // Snow catches on the crown and drifts up against the bank from below.
      float drift = vn(v_w.xy*.57)+.33*broken;
      float lip = 1.-smoothstep(.04,.27,v);
      layer = smoothstep(.43,1.12,n.z*.62+drift*.57+.42*lip+.37*(broken-.5));
    } else if (mat>1.125 && mat<1.5) layer *= smoothstep(.42,1.22,u+.6*broken)*(.55+.45*broken);
    c = mix(c,vec3(.86,.86,.85)*(.83+.26*broken),layer);
  }
  float ndl = max(dot(n,u_sun),0.);
  float ao = 0.65 + 0.35*clamp(v*1.4, 0., 1.);
  if (mat > 3.5 || v < -0.01) ao = mix(0.95, 0.53, clamp(-v/1.8, 0., 1.)) * (n.z > 0.5 ? 0.88 : 1.0); // deeper in a cut is darker
  o = vec4(haze(c*(u_amb*ao + u_sunCol*ndl*shadowAt(v_w, n))), 1.);
}`,
spriteVS: `#version 300 es
layout(location=0) in vec2 a_c; layout(location=1) in vec4 i_p; layout(location=2) in vec4 i_s; layout(location=3) in vec4 i_uv; layout(location=4) in vec4 i_t;
uniform mat4 u_vp; uniform vec3 u_R; uniform vec3 u_U; uniform float u_dz;
uniform vec2 u_soft;
out vec2 v_uv; out vec4 v_t; flat out float v_fade;
void main(){
  float y = (a_c.y-i_s.z)*i_s.y;
  // Without resolved depth, fit a ground plume's transparent lower edge
  // to its local ground height instead of slicing through its centre.
  if (i_s.w>0. && u_soft.x==0.) y = max(y,-i_s.w/max(.01,u_U.z));
  vec3 p = i_p.xyz + u_R*((a_c.x-0.5)*i_s.x) + u_U*y;
  gl_Position = u_vp*vec4(p,1.); gl_Position.z -= i_p.w*u_dz;
  v_uv = vec2(mix(i_uv.x,i_uv.z,a_c.x), mix(i_uv.w,i_uv.y,a_c.y)); v_t = i_t;
  // For a billboard, the difference in projected depths between z and
  // z+r is constant across the quad. Compute it once per vertex.
  float z = gl_Position.w, r = min(.92,i_s.y*.14)*u_soft.y;
  v_fade = i_s.w!=0. && z>0. ? max(1.e-7,u_soft.x*r/(z*(z+r))) : 0.;
}`,
spriteFS: `#version 300 es
precision highp float;
uniform sampler2D u_tex; uniform int u_mode; uniform int u_msaa; in vec2 v_uv; in vec4 v_t; out vec4 o;
uniform highp sampler2D u_sceneZ;
flat in float v_fade;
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
  } else {
    float a = v_t.a*mix(0.1, 1.0, cutKeep()); // thin smoke in the aids' circles
    if (u_mode == 2 && v_fade>0.) {
      float surface = texelFetch(u_sceneZ,ivec2(gl_FragCoord.xy),0).r;
      a *= smoothstep(0.,v_fade,surface-gl_FragCoord.z);
    }
    o = vec4(c.rgb*v_t.rgb, c.a)*a;
  }
}`,
decalVS: `#version 300 es
layout(location=0) in vec2 a_c; layout(location=1) in vec4 i_p; layout(location=2) in vec4 i_a; layout(location=3) in vec4 i_uv; layout(location=4) in vec4 i_t;
uniform mat4 u_vp; uniform float u_dz; uniform vec2 u_sunOff; out vec2 v_uv; out vec4 v_t;
flat out float v_fade;
void main(){
  v_fade = 0.;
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
  vec2 d = (pb.xy*pa.w-pa.xy*pb.w)*u_px; float l = length(d); d = l > 1e-4 ? d/l : vec2(1,0);
  vec2 n = vec2(-d.y,d.x);
  vec4 p = mix(pa,pb,a_c.x); p.xy += n*a_c.y*i_a.w*p.w/u_px; gl_Position = p;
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
uniform mat4 u_vp; uniform mat4 u_model; uniform float u_phase; uniform float u_trackTurn; uniform float u_zoff;
out vec3 v_w; out vec3 v_n; out vec3 v_c; out vec4 v_m; out vec3 v_l; out vec3 v_ln; out float v_h;
void main(){
  vec3 p = a_p, n = a_n;
  // At positive yaw the left track (local +y) travels the shorter arc.
  float offset = sign(a_p.y)*u_trackTurn;
  float travel = u_phase-offset;
  if (a_m.w < 0.0) {
    p.xz += a_m.yz*fract(travel/.155); // raised shoe, advance to the next link
  } else if (a_m.w > 0.0) { // a wheel: turn it about its axle (local y) by the distance run / radius
    float an = -travel*a_m.w, cs = cos(an), sn = sin(an); vec2 q = p.xz - a_m.yz;
    p.xz = a_m.yz + vec2(cs*q.x - sn*q.y, sn*q.x + cs*q.y); n.xz = vec2(cs*n.x - sn*n.z, sn*n.x + cs*n.z);
  }
  vec4 w = u_model*vec4(p, 1.0);
  v_w = w.xyz; v_n = mat3(u_model)*n; v_c = a_c; v_m = a_m.w != 0.0 ? vec4(a_m.x, 0.0, 0.0, a_m.w) : a_m;
  if (a_m.x == 3.0) v_m.y += offset; // meshFS subtracts the centre travel from belt UVs
  // Surface wear travels with each tyre. Its contact shading and mud band
  // are based on the current height above ground.
  v_l = a_p; v_ln = a_n; v_h = p.z + u_zoff;
  gl_Position = u_vp*w;
}`,
figVS: `#version 300 es
layout(location=0) in vec4 a_loc; layout(location=1) in vec3 a_n; layout(location=2) in vec3 a_c; layout(location=3) in vec4 a_m;
uniform mat4 u_vp; uniform highp sampler2D u_J; uniform int u_base; uniform bool u_tailored;
out vec3 v_w; out vec3 v_n; out vec3 v_c; out vec4 v_m; out vec3 v_l; out vec3 v_ln; out float v_h;
// Per man, 26 texels of the joint texture (8 men a row): joints 0-22 in his body frame
// (x forward, y left, z up, metres), 23 = [x, y, z, facing], 24 = [scale, tint, seed, part mask].
vec4 J(int k, int row){ return texelFetch(u_J, ivec2(k + (row % 8)*26, row/8), 0); }
void main(){
  int row = u_base + gl_InstanceID;
  vec4 ip = J(23, row), is = J(24, row);
  int grp = int(a_m.w + 0.5), mask = int(is.w + 0.5);
  vec4 j0 = J(int(a_m.y + 0.5), row), j1 = J(int(a_m.z + 0.5), row);
  vec3 A = j0.xyz, B = j1.xyz;
  vec3 d = B - A; float L = length(d); vec3 dh = L > 1e-5 ? d/L : vec3(0.0, 0.0, 1.0);
  vec3 ref = abs(dh.y) > 0.92 ? vec3(0.0, 0.0, 1.0) : vec3(0.0, 1.0, 0.0);
  // Head to crown. Their unused w channels store the lateral axis of the
  // face, so the eyes can lead a turn with no additional texture fetch.
  if (a_m.y == 3.0 && a_m.z == 4.0) ref = vec3(j0.w,j1.w,0.0);
  if (a_m.y == 0.0 && a_m.z == 1.0) ref.z += j0.w; // torso rolls with the shoulders
  // The ankle turns with the lower leg. Keep the sole facing away from
  // the knee even when a prone boot rolls onto its side.
  if (a_m.y == 15.0 || a_m.y == 16.0) {
    vec3 axle = cross(J(int(a_m.y)-2,row).xyz-A,dh);
    if (dot(axle,axle)>1e-5) ref=axle;
  }
  vec3 e1 = normalize(ref - dh*dot(ref, dh)), e2 = cross(dh, e1);
  vec3 p = A + d*a_loc.x + dh*a_loc.y + e1*a_loc.z + e2*a_loc.w;
  vec3 n = dh*a_n.x + e1*a_n.y + e2*a_n.z;
  float c = cos(ip.w), s = sin(ip.w), k = is.x;
  vec3 wp = ip.xyz + k*vec3(c*p.x - s*p.y, s*p.x + c*p.y, p.z);
  if (grp > 0 && ((mask >> grp) & 1) == 0) wp = vec3(0.0, 0.0, -1e5); // part not shown in this pose
  v_w = wp; v_n = vec3(c*n.x - s*n.y, s*n.x + c*n.y, n.z); v_c = a_c*is.y; v_m = vec4(a_m.x, 0.0, 0.0, 0.0);
  v_l = p*2.5 + vec3(is.z); v_ln = n; v_h = p.z + .5;
  if (u_tailored) {
    // Garment grain and seams move with the bone, even when the knee bends.
    v_l = vec3(a_loc.x * L + a_loc.y, a_loc.zw);
    v_ln = a_n;
    v_m.yz = vec2(a_m.y,is.z);
    v_h = p.z;
  }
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
uniform bool u_tailored;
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
    } else if (kind > 3.5) { // Broad, irregular bands across the cast hull.
      vec2 q = L.xy*vec2(.77,.93) + L.z*vec2(.41,-.68) + u_veh.w;
      float stripe = sin(dot(q,vec2(3.4,1.6)) + vn(q*2.)*3.9) + .16*vn(q*9.);
      alb = mix(alb,vec3(.40,.315,.218),smoothstep(.24,.37,stripe));
      alb = mix(alb,vec3(.53,.48,.322),1.-smoothstep(-.66,-.48,stripe));
      alb *= .89 + .16*vn(q*1.9);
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
      float streaks = smoothstep(.63,.88,vn(side*vec2(42.,3.7)+u_veh.w));
      alb *= 1.0 - fine*((0.13*runoff+.12*streaks)*slope*stain + 0.135*stain);
      wear = edge*smoothstep(0.54, 0.81, vn(tp*21.0 + 2.9))*0.74;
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
  if (u_tailored) {
    vec2 cloth = tp+v_m.z*vec2(.485,.624);
    float patchTone = vn(cloth*15.)*.65+vn(cloth*46.)*.35;
    float grain = vn(cloth*181.);
    float px = length(fwidth(cloth));
    float resolved = 1.-smoothstep(.005,.022,px);
    if (mat >= 9.5) {
      // Worn painted steel. The M1's net follows the curvature of the shell.
      float stain = smoothstep(.4,.78,patchTone);
      vec2 weave = mat2(.875,.484,-.484,.875)*L.yz;
      weave += (vec2(vn(L.yz*13.),vn(L.xy*16.))-.5)*.005;
      float unit = .026;
      vec2 net = abs(fract(weave/unit)-.5)*unit;
      float thread = 1.-smoothstep(.00035,.00115+px*.48,min(net.x,net.y));
      float line = mat<10.5 ? thread*resolved : 0.;
      alb = v_c*(.86+.29*stain+.27*(grain-.5));
      alb = mix(alb,vec3(.174,.168,.112),line*.88);
      hb = .62*line+.14*grain+.22*stain;
      hk = .0028; spec = .076*(1.-line); shin = 18.;
    } else if (mat>5.5 && (mat<7.5 || mat>8.5)) {
      vec2 folded = vec2(L.x*28.+2.9*patchTone, dot(L.yz,vec2(.67,.77))*8.);
      float crease = vn(folded+v_m.z);
      float valley = smoothstep(.58,.90,crease);
      float stain = smoothstep(.41,.86,1.-patchTone);
      float weave = (grain-.5)*resolved;
      float seam = (1.-smoothstep(.0007,.0018+px*.3,abs(L.z)))*smoothstep(.4,.9,abs(ln.y))*resolved;
      alb = v_c*(1.06-.19*valley-.22*stain+.21*weave-.31*seam);
      hb = crease*.89+.23*patchTone+.08*weave+.08*seam;
      hk = mat>8.5 ? .0012 : mat<6.5 ? .0028 : .0075;
      spec = mat>8.5 ? .049 : .017;
      shin = mat>8.5 ? 25. : 5.;
    } else if(mat>7.5 && mat<8.5) {
      float beard = smoothstep(.055,.091,-L.x)*smoothstep(.01,.057,-L.z);
      alb *= mix(vec3(1.),vec3(.74,.82,.85),beard)*(.76+.36*patchTone);
      spec = .046;
    }
  }
  float photo = 0.0, rough = 0.7, f0 = 0.045;
  if (mat < 0.5) alb *= v_c;
  if (u_surface.x > 0.0 && mat < 3.5) {
    photo = u_surface.x*(mat > 1.5 && mat < 2.5 ? 0.25 : 1.0)*(1.0 - 0.7*u_veh.y);
    vec3 surface = armourSample(L*1.1 + vec3(u_veh.w*0.23), ln);
    alb *= mix(1.0, 0.73 + 0.49*surface.r, photo);
    rough = clamp(0.22 + surface.g + (v_m.y > 0.5 && mat < 0.5 ? 0.08 : 0.0), 0.42, 0.91);
    f0 += mat > 0.5 ? 0.035 : 0.03*smoothstep(0.5, 1.0, v_m.z);
    N = bump(N, v_w, surface.b, photo*(v_m.y > 0.5 && mat < 0.5 ? 0.014 : 0.007));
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
  if (u_tailored) {
    float rim = pow(1.-clamp(abs(dot(u_view,N)),0.,1.),3.);
    vec3 skylight = u_amb*(.51+.30*smoothstep(-.62,1.,N.z));
    vec3 reflected = vec3(.064,.054,.036)*max(.14,1.-N.z);
    vec3 sun = u_sunCol*(ndl*.91+max(dot(geometryNormal,u_sun),0.)*.09)*shd;
    vec3 light = (skylight+reflected)*ao + sun;
    col = alb*pow(max(light,0.),vec3(.71)) + u_sunCol*spec*pow(max(dot(N,H),0.),shin)*shd;
    col += u_amb*rim*(mat>5.5 && mat<7.5 ? .082 : .041);
  }
  if (fine > 0.0) {
    // Combine daylight and broad reflections before converting back to display colour.
    // Contact occlusion darkens indirect light at the turret ring and under the hull.
    float coating = max(mud, dust);
    bool glass = mat > 4.5 && mat < 5.5;
    float closeRough = glass ? 0.29 : mix(rough, 0.42, wear);
    if (mat > 5.5 || (mat > 1.5 && mat < 2.5)) closeRough = 0.88;
    float closeF0 = glass ? 0.045 : mix(0.027, 0.16, wear)*(1.0 - 0.7*u_veh.y);
    float specular = armourSpec(N, H, ndl, mix(closeRough, 0.9, coating), closeF0);
    float contact = turretOcclusion(L)*mix(0.35, 1.0, smoothstep(0.02, 1.16, v_h));
    // The underside and the inboard faces behind track guards receive
    // much less diffuse light than an exposed vertical plate.
    float shelter = (1.-smoothstep(.65,1.37,v_h))*(1.-smoothstep(1.,1.68,abs(L.y)));
    contact *= 1.0-.47*shelter;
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
out vec3 v_w; out vec3 v_n; out vec3 v_c; out vec4 v_m; out vec2 v_uv; out float v_hz; out vec2 v_crown;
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
  v_crown = a_p.xy + vec2(.47,.78)*a_p.z + i_b.w*29.;
  v_m.z = i_b.w; // sway already applied, pass along the plant seed
  gl_Position = u_vp*vec4(w, 1.0);
}`,
// u_mode: 0 full, 1 cut-away circles, 2 trunks and branches only, 3 translucent canopy.
treeFS: `#version 300 es
precision highp float;
in vec3 v_w; in vec3 v_n; in vec3 v_c; in vec4 v_m; in vec2 v_uv; in float v_hz; in vec2 v_crown; out vec4 o;
uniform sampler2D u_leaf; uniform vec3 u_sun; uniform vec3 u_sunCol; uniform vec3 u_amb; uniform vec3 u_view;
uniform float u_snow; uniform int u_mode; uniform int u_msaa; uniform vec4 u_flash;
${NOISE_GLSL}
${HAZE_GLSL}
${SHADOW_GLSL}
${AIDS_GLSL}
${SURFACES_GLSL}
void main(){
  float mat = v_m.x; vec3 alb = v_c; float a = 1.0;
  float incidence = 1.;
  vec2 curl = vec2(0.);
  float spray = 0.;
  bool leaf = mat > 0.5;
  if (mat > 0.5 && mat < 1.5) {
    float cell = round(v_m.w); vec2 cc = vec2(mod(cell, 2.0), floor(cell*0.5));
    vec4 t = texture(u_leaf, (cc + clamp(v_uv, 0.004, 0.996))*0.5);
    a = t.a;
    vec3 color = t.rgb/max(t.a,1e-3);
    if (cell == 1.) {
      spray = color.g;
      color *= 1.27;
    } else if (cell == 0. || cell == 3.) {
      // Long, thin leaf planes seen edge-on turn into solid lines when
      // their mip levels merge. Fade them into the branches behind.
      vec2 dx=dFdx(v_uv), dy=dFdy(v_uv);
      float aspect=abs(dx.x*dy.y-dx.y*dy.x)/max(.0000001,dot(dx,dx)+dot(dy,dy));
      incidence=smoothstep(.17,.405,aspect);
      curl = (color.gb-.5)*2.2;
      color = vec3(1.48,1.52,1.21)*color.r;
    }
    alb *= color;
  }
  float keep = 1.0;
  if (u_mode == 1 && !(mat < 0.5 && v_hz < 2.6)) keep = cutKeep();
  else if (u_mode == 2 && leaf) discard;
  else if (u_mode == 3 && leaf) keep = 0.3*cutKeep();
  if (keep < 0.999 && keep <= ign(gl_FragCoord.xy)) discard;
  float s = incidence*clamp((a - 0.5)/max(fwidth(a), 1e-4) + 0.5, 0.0, 1.0);
  if (s <= 0.0 || (u_msaa == 0 && s < 0.5)) discard;
  vec3 N = normalize(v_n);
  if (!leaf && dot(N, u_view) < -0.2) N = -N;
  if (u_haze.a < 0. && leaf) {
    if (u_scans && mat>1.5) curl = normalAt(v_crown*.097,0.);
    N=normalize(N+vec3(curl,.32*curl.x));
    // Warmer new growth on the upper crown and differing tints by plant.
    float tint = .78*v_m.z + .22*smoothstep(1.,8.,v_hz);
    alb *= mix(vec3(1.015,.97,.94), vec3(1.32,1.05,.84),tint);
    alb *= spray>0. ? .86+.21*spray : .62 + .69*vn(v_crown*2.6) + .23*curl.y;
  }
  if (mat > 1.5) alb *= 0.72 + 0.52*vn(v_crown*3.1);
  if (mat < 0.5) alb *= 0.8 + 0.3*vn(vec2((v_w.x + v_w.y)*9.0, v_w.z*1.7)); // bark furrows
  if (u_scans && !leaf) {
    vec2 st = vec2(abs(N.x)>abs(N.y) ? v_w.y : v_w.x,v_w.z)*.92;
    vec2 micro = normalAt(st,6.);
    alb = mix(alb,diffuseAt(st,6.)*.81,.8);
    N = normalize(N + .75*vec3(-micro.x*N.y,micro.x*N.x,micro.y));
  }
  if (u_snow > 0.5) {
    // A little snow stays on top of the sprays. Leave their shadowed
    // undersides, the interior of the tree and the bare twigs dark.
    float up = smoothstep(.36,.92,N.z);
    vec2 tip = v_uv * vec2(9.,6.)+ v_m.yz*27.;
    float load = spray>0. ? .46*vn(tip)+.54*spray : vn(v_crown*2.25);
    float dusting = spray>0. ? .71-.23*v_uv.y : .17;
    float cover = smoothstep(.4,.72,load+.18*(v_m.z-.5));
    alb = mix(alb,vec3(.85,.85,.84),dusting*up*cover);
    if (spray>0.) alb *= .66+.32*v_m.y+.1*v_m.z;
  }
  float ao = v_m.y;
  float d = dot(N, u_sun);
  float ndl = leaf ? clamp((d + 0.4)/1.4, 0.0, 1.0) : clamp((d + 0.2)/1.2, 0.0, 1.0); // foliage wraps the light; bark a little
  float shd = shadowAt(v_w, N);
  // bark: more sky and bounce light (light off the leaves and the ground round a trunk), so a trunk
  // in the canopy's shadow reads as wood, not as a black stroke
  float ambK = leaf ? 1.0 : 1.6;
  vec3 col = alb*(u_amb*(0.62 + 0.38*N.z)*ao*ambK + u_sunCol*ndl*shd*(0.45 + 0.55*ao));
  if (u_haze.a < 0. && leaf) {
    float light = (.28+.72*ao)*(.78+.22*N.z);
    col = alb*(u_amb*vec3(1.02,1.,.96)*light+u_sunCol*ndl*shd*1.04);
    col += alb*vec3(.95,.89,.47)*shd*max(-d,0.)*.18;
    col = mix(col,vec3(dot(col,vec3(.27,.62,.11))),.15);
  }
  if (leaf) col += alb*u_sunCol*0.18*max(-d, 0.0)*shd;                      // light through the leaves
  float fd = length(v_w - u_flash.xyz); col += alb*vec3(1.0,0.72,0.42)*u_flash.w*pow(max(0.0, 1.0 - fd/16.0), 2.0)*2.2;
  o = vec4(haze(col), u_msaa == 0 ? 1.0 : s);
}`,
treeDepthFS: `#version 300 es
precision highp float;
in vec4 v_m; in vec2 v_uv; in vec3 v_w;
uniform sampler2D u_leaf;
uniform vec3 u_leafSun;
out vec4 o;
${NOISE_GLSL}
void main(){
  if (v_m.x > .5 && u_leafSun.z>0.) {
    // Small gaps through a leafy crown. Use coordinates perpendicular
    // to the light ray so gaps line up across the front and back faces.
    vec2 p = (v_w.xy - v_w.z*u_leafSun.xy/u_leafSun.z) + v_m.z*5.2;
    float hole = .38*vn(1.6*p)+.37*vn(5.8*p+4.2)+.25*vn(11.8*p);
    if (hole>.637) discard;
  }
  if (v_m.x > 0.5 && v_m.x < 1.5) {
    float cell = round(v_m.w); vec2 cc = vec2(mod(cell, 2.0), floor(cell*0.5));
    if (texture(u_leaf, (cc + clamp(v_uv, 0.004, 0.996))*0.5).a < 0.5) discard;
  }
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
  float s = clamp((a - v_t.a)/max(fwidth(a), 1e-4) + 0.5, 0.0, 1.0);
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

export { SH, HAZE_GLSL, SHADOW_GLSL, NOISE_GLSL };
