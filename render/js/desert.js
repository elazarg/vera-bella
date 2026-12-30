// Render-only fields derived from the scenario grid. Smooth the light falling
// on the terrain, never the mesh, the water depths or the unit positions.
export function desertRelief({ nx, ny, cell, height, water }) {
  const n = nx * ny, tmp = new Float32Array(n);
  // Sliding sums keep this linear in the number of nodes even on a fine grid.
  function blur(src, metres, dst = new Float32Array(n)) {
    const r = Math.max(1, Math.round(metres / cell)), d = 2 * r + 1;
    for (let j = 0; j < ny; ++j) {
      const row = j * nx;
      let s = src[row] * (r + 1);
      for (let i = 1; i <= r; ++i) s += src[row + Math.min(nx - 1, i)];
      for (let i = 0; i < nx; ++i) {
        tmp[row + i] = s / d;
        s += src[row + Math.min(nx - 1, i + r + 1)] - src[row + Math.max(0, i - r)];
      }
    }
    for (let i = 0; i < nx; ++i) {
      let s = tmp[i] * (r + 1);
      for (let j = 1; j <= r; ++j) s += tmp[i + Math.min(ny - 1, j) * nx];
      for (let j = 0; j < ny; ++j) {
        dst[i + j * nx] = s / d;
        s += tmp[i + Math.min(ny - 1, j + r + 1) * nx] - tmp[i + Math.max(0, j - r) * nx];
      }
    }
    return dst;
  }
  // Suppress the 30 m elevation lattice. The difference between the two
  // scales tells a wind-exposed shoulder from a sheltered depression.
  const surface = blur(height, 10);
  blur(surface, 10, surface);
  const average = blur(surface, 55);
  blur(average, 55, average);
  let shore;
  if (water) {
    shore = new Float32Array(n);
    for (let k = 0; k < n; ++k) shore[k] = Math.min(1, water[k] * 3);
    blur(shore, 5, shore);
    blur(shore, 5, shore);
  }

  // Colour the sand a little paler where runoff from neighbouring slopes
  // would converge. This does not create streams, cover or new relief.
  const sediment = convergence(surface, nx, ny, cell);
  // Signed around 128, with dry sediment below and water above.
  const coverage = new Uint8Array(n);
  for (let k = 0; k < n; ++k)
    coverage[k] = shore?.[k] > 0 ? 128 + Math.round(shore[k] * 127) : 128 - sediment[k];
  return { surface, average, coverage };
}

function convergence(height, nx, ny, cell) {
  // Accumulate contributing area from high to low, distributing each
  // cell's share across its lower neighbours in proportion to slope².
  const n = height.length, area = new Float32Array(n).fill(1);
  const sediment = new Uint8Array(n);
  const next = new Int32Array(n), head = new Int32Array(4096).fill(-1);
  let lo = Infinity, hi = -Infinity;
  for (let i = 0; i < n; i++) { lo = Math.min(lo, height[i]); hi = Math.max(hi, height[i]); }
  if (hi === lo) return sediment;
  const scale = (head.length - 1) / (hi - lo);
  for (let i = 0; i < n; ++i) {
    const bin = Math.floor((height[i] - lo) * scale);
    next[i] = head[bin]; head[bin] = i;
  }
  const offsets = [-nx-1, -nx, -nx+1, 1, nx+1, nx, nx-1, -1];
  const weights = new Float32Array(8);
  for (let b = head.length - 1; b >= 0; --b) for (let i = head[b]; i >= 0; i = next[i]) {
    // A continuous tone, with most of the contrast around 0.1 hectares.
    const a = (area[i] - 1) * cell * cell;
    sediment[i] = Math.round(128 * a / (a + 950));
    if (i < nx || i >= n-nx || i%nx === 0 || i%nx === nx-1) continue;
    let sum = 0;
    for (let k = 0; k < 8; ++k) {
      const dh = Math.max(0, height[i] - height[i + offsets[k]]);
      weights[k] = dh * dh * (k%2 ? 1 : .5);
      sum += weights[k];
    }
    if (sum > 0) for (let k = 0; k < 8; ++k) area[i + offsets[k]] += area[i] * weights[k] / sum;
  }
  return sediment;
}

// If a straight channel explains *every* row of the depth grid, carry its
// banks to the horizon. Otherwise keep the local wet/dry mask. Sampled rows
// constrain the left bank to [first-1, first] and the right to [last, last+1].
// No extra geometry or change to depths, slopes, bridge spans or traversability.
export function channelProfile({ nx, ny, cell, water }) {
  const empty=[0,0,0];
  if (!water || ny<10 || nx<3) return empty;
  const first=[], last=[];
  for (let j=0; j<ny; j++) {
    let a=-1, b=-1;
    for (let i=0; i<nx; i++) {
      if (water[j*nx+i]<=.3) continue;
      if (a<0) a=i;
      else if (i!==b+1) return empty;
      b=i;
    }
    if (a<0 && j===ny-1) break; // optional dry padding
    if (a<1 || b===nx-1) return empty;
    first.push(a); last.push(b);
  }

  // For a candidate bearing, intersect those intervals in coordinates
  // parallel to the channel. The larger of the two spreads is convex in
  // slope. Minimise it in a fixed number of linear passes, independent
  // of the dimensions of the map.
  let left, right;
  function spread(slope) {
    let lo=Infinity, hi=-Infinity, low=Infinity, high=-Infinity;
    for (let j=0; j<first.length; j++) {
      const a=first[j]-slope*j, b=last[j]-slope*j;
      lo=Math.min(lo,a); hi=Math.max(hi,a);
      low=Math.min(low,b); high=Math.max(high,b);
    }
    left=(lo+hi-1)*.5;
    right=(low+high+1)*.5;
    return Math.max(hi-lo,high-low);
  }
  const n=first.length-1;
  let lower=(first[n]-first[0]-1)/n, upper=lower+2/n;
  for (let k=0;k<36;k++) {
    const third=(upper-lower)/3;
    if (spread(lower+third)<spread(upper-third)) upper-=third;
    else lower+=third;
  }
  const slope=(lower+upper)/2;
  if (spread(slope)>=1) return empty;
  return [(left+right)*cell*.5,slope,(right-left)*cell*.5];
}

export const DESERT_GLSL = `
uniform bool u_hasSediment;
uniform sampler2D u_sediment;
uniform vec3 u_channel;
// Use overlapping windows into the image. Mirroring and shifting each
// window independently breaks visible tile repeats. Explicit derivatives
// avoid a mip seam where an adjacent pair of windows takes over.
vec3 sedimentPatch(vec2 cell,vec2 p,vec2 dx,vec2 dy) {
  vec2 shift = vec2(hsh(cell+3.7),hsh(cell+9.2))-.5;
  vec2 scale = mix(vec2(-.3),vec2(.3),step(vec2(0.),shift));
  vec2 uv = .5+shift*.46+scale*(p-cell);
  return textureGrad(u_sediment,uv,dx*scale,dy*scale).rgb;
}
vec3 sedimentAt(vec2 p) {
  vec2 i = floor(p), dx=dFdx(p), dy=dFdy(p);
  vec2 w = smoothstep(vec2(.14),vec2(.86),fract(p));
  vec3 a = mix(sedimentPatch(i,p,dx,dy),sedimentPatch(i+vec2(1.,0.),p,dx,dy),w.x);
  vec3 b = mix(sedimentPatch(i+vec2(0.,1.),p,dx,dy),sedimentPatch(i+1.,p,dx,dy),w.x);
  vec2 variance = w*w+(1.-w)*(1.-w);
  return (mix(a,b,w.y)-vec3(.766,.670,.577))*inversesqrt(variance.x*variance.y);
}

// Wind-sorted sand and darker stony pavement. The relief texture supplies
// slopes in world metres, relative height and antialiased shoreline coverage.
// All material coordinates are in metres and independent of the camera.
void desertSurface(vec2 wp, float fw, vec4 mt, inout vec3 alb, inout vec3 landNormal, inout vec3 n) {
  const mat2 turn = mat2(.8,-.6,.6,.8);
  vec2 p = turn * wp;
  vec2 warp = vec2(vn(p/108.),vn(wp/89.+14.))-.5;
  vec2 st = p + 32.*warp;
  float edge = min(min(wp.x,u_size.x-wp.x),min(wp.y,u_size.y-wp.y));
  vec2 lookup = wp;
  float channel = 0., fromBank = 0.;
  bool straight = u_channel.z > 0. && u_haze.a < 0.;
  if (straight) {
    fromBank = (abs(wp.x-u_channel.x-u_channel.y*wp.y)-u_channel.z)
      * inversesqrt(1.+u_channel.y*u_channel.y);
    channel = 1.-smoothstep(58.,115.,fromBank);
    float row = clamp(wp.y,4.*u_cell,u_size.y-4.*u_cell);
    lookup += (row-wp.y)*vec2(u_channel.y,1.);
  }
  vec4 rel = texture(u_rel,(lookup/u_cell+.5)/u_vegN);
  if (v_ao < -2.5) {
    float fade = 1.-smoothstep(0.,80.,-edge);
    rel.rgb = mix(vec3(.5),rel.rgb,max(fade,channel));
    rel.a = mix(.5,max(.5,rel.a),channel);
  }
  vec2 q = 2.*rel.rg-1., slope = 2.*q*abs(q);
  float shoulder = 2.*rel.b-1.;
  // Preserve sharp slopes on the actual banks. Elsewhere undo the extra
  // exaggeration in the mesh normals and use the smoothed illumination.
  float bank = smoothstep(.19,.48,length(slope));
  float contrast = u_haze.a < 0. ? mix(1.42+.24*u_relP.x,2.4,bank) : 2.1+.82*u_relP.x;
  vec3 relief = normalize(vec3(-slope*contrast,1.));
  landNormal = normalize(mix(relief,landNormal,bank*.45*smoothstep(0.,38.,edge)));
  n = landNormal;

  float broad = grain(st/vec2(430.,270.),fw/270.);
  float sand = grain((wp+45.*warp)/vec2(104.,86.)+2.1,fw/86.);
  float streak = grain(st/vec2(33.,17.)+7.7,fw/17.);
  float fleck = grain((wp-26.*warp)/vec2(7.,11.),fw/7.);
  float wash = .33*broad+.18*sand+.15*streak+.17*fleck;
  float scour = .18*shoulder + .19*smoothstep(.03,.11,length(slope)) - wash;
  float gravel = smoothstep(.14,.44,scour);
  float fines = smoothstep(.12,.78,1.-2.*rel.a+.26*fleck+.14*streak);
  vec3 dust = mix(vec3(.65,.46,.285),vec3(.79,.65,.44),smoothstep(-.26,.29,broad+.18*streak-.21*shoulder));
  vec3 base = mix(dust,vec3(.445,.365,.315),.72*gravel);
  base = mix(base,vec3(.84,.73,.57),.37*fines);
  base *= 1.+.17*wash+.057*streak+.106*fleck;
  if (u_hasSediment) {
    vec2 bend = vec2(vn(wp/340.+9.),vn(p/430.))-.5;
    vec3 stain = sedimentAt((wp+124.*bend+18.*warp)/540.);
    vec3 plain = vec3(.637,.50,.34) + stain*vec3(1.85,1.75,1.52);
    plain *= 1.+.12*fines-.16*gravel;
    base = mix(base,plain,.4+.45*smoothstep(.08,.92,fw));
    if (u_haze.a < 0.) {
      // The wide layer spans about 1.4 m per texel. Rotate the smaller
      // layer and use a different warp so erosion detail stays in focus
      // over the space between that scale and the individual stones.
      float pavement = sedimentAt((p-12.*warp)/103.).g;
      base *= clamp(1.+pavement*(.88+.54*gravel-.36*fines),.72,1.27);
    }
  }
  float detail = u_hasSediment ? 1.-smoothstep(.38,2.65,fw) : 1.;
  if (u_scans && detail > 0.) {
    // Retain photographic grain as the footprint grows from centimetres to
    // metres. Each layer filters down to its mean instead of a distance cut.
    vec2 a = (p+warp*26.)/140., b = (wp-warp*18.)/92., c = p/17., d = wp/2.3;
    float rock = diffuseAt(a,9.).g-.413;
    float silt = diffuseAt(b,8.).g-.391;
    float chips = diffuseAt(c,9.).g-.413;
    float sandGrain = diffuseAt(d,3.).g-.638;
    base *= clamp(1.+detail*((.46+.57*gravel)*rock+1.48*silt+
      (1.+.63*gravel)*chips+1.98*sandGrain),.45,1.43);
    vec2 micro = transpose(turn)*normalAt(c,9.)*(.44+.63*gravel)+normalAt(d,3.)*.8;
    n = normalize(n+vec3(micro*detail,0.));
  }
  // Keep the scenario albedo for tracks, earthworks and any vegetation.
  float contact = max(max(mt.r,mt.g),max(mt.b,mt.a));
  vec3 ground = base*mix(vec3(1.),alb/vec3(.79,.70,.51),u_hasSediment ? .18 : .36);
  // Orthographic views bypass the aerial lens and its muted colour response.
  if (u_haze.a >= 0.) ground = mix(vec3(dot(ground,vec3(.23,.61,.16))),ground,.71);
  alb = mix(ground,alb,smoothstep(.03,.68,contact));

  // Straight banks cross the same wet and dry samples as the grid.
  // A damp strip and an irregular ripple fringe meet the sand. Widen the
  // edge by a pixel with distance and keep the map's original coverage.
  float shore = max(0.,2.*rel.a-1.);
  float water = smoothstep(.39,.61,shore);
  float line = 0.;
  if (straight) {
    float width = .11+.53*fw;
    float wash = grain(p*vec2(.85,1.7),fw*1.7);
    float fringe = fromBank*(1.+.64*wash+.34*fleck);
    water = 1.-smoothstep(-width,width,fringe);
    shore = 1.-smoothstep(-6.,6.,fromBank);
    alb *= 1.-.31*(1.-smoothstep(0.,1.8+.67*fw,fringe+.36*fleck));
    line = (1.-smoothstep(.0,width*1.6,abs(fringe+.14)))*(.081+.12*wash)/(1.+fw);
  }
  float gusts = grain(p/vec2(43.,12.),fw/12.)+.54*fleck;
  float ripples = grain(p/vec2(2.,.68),fw/.68);
  vec3 canal = mix(vec3(.25,.38,.36),vec3(.104,.233,.285),smoothstep(.43,.99,shore));
  canal *= 1.+.16*gusts+.29*ripples;
  alb *= 1.-.19*smoothstep(.08,.39,shore);
  alb = mix(alb,canal,water)+line;
  landNormal = normalize(mix(landNormal,vec3(0.,0.,1.),water));
  n = normalize(mix(n,vec3(.14*ripples,.08*ripples,1.),water));
}
`;
