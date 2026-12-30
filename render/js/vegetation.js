// Vegetation: trees, orchards, bushes and hedges as instanced 3D meshes close up, impostors far.
//
// Each species (broadleaf, conifer, orchard apple, bush, hedge) has a few variants, grown once per
// replay by a small branching generator for the season of the biome: a trunk and branches as
// tapered tubes, foliage as clumps (a dark inner shell and leaf cards around it), bare twig cards in
// winter, whorls of needle sprays on conifers, snow on the upper boughs. Trees are placed from the
// vegetation raster (decoration: the raster has height and density, not species), hedges along the
// Hedge walls, a few hedgerow trees in them.
//
// Levels of detail: every frame the trees in view are culled per 64 m tile; the TUNE.vegMax3D
// nearest the middle of the view (and every tree near a cut-away circle) are drawn as full meshes,
// the rest as impostors: billboards of the same mesh captured at load at the camera's pitch, one per
// quarter turn, lit by the sun as the camera sees it (the sun is fixed to the camera, camera.js),
// so a tree looks the same in either form. Hedges are always meshes (a lighter one when small on
// screen). Trees and hedges cast into the sun shadow map (lighter meshes) when it is on.
//
// The canopy aids (js/aids.js) set VEG.mode: 1 cut-away circles at the cursor and the selection, 2
// trunks and branches only, 3 translucent canopy, 0 full.
import { bindSurfaces, foliage, haze } from './environment.js';
import { BIO, M, SCENE, TER, playing, tNow } from './state.js';
import { TUNE } from './config.js';
import { clamp, fbm, gauss, h2, h3, lerp, mix3, vnoise } from './math.js';
import { VP, cam, camR, camU, camF, depth, pixelsPerMetre, project, replaySun, sunAngles, sunDir } from './camera.js';
import { Batch, MSAA, gl, glc } from './gl.js';
import { SH } from './shaders.js';
import { SHM, bindShadow } from './shadow.js';

const Q = new URLSearchParams(location.search);
TUNE.vegMax3D = +(Q.get('veg3d') ?? 500);  // at most this many trees as full meshes (the rest impostors)
TUNE.vegImpPx = 34;                         // trees shorter than this on screen are always impostors
const LEAF_UNIT = 7, IMP_UNIT = 8;
const VEG = { mode: 1, cuts: new Float32Array(8), on: !(Q.get('veg') === '0'), stats: '', auto: !Q.has('canopy') };
// The canopy aid a replay opens with, until the user picks one (V) or the URL names one: translucent
// (ghost) when most men start under tall trees (a jungle, a forest fight: under a closed
// canopy nobody would be seen at all), else the cut-away circles.
function autoCanopy() {
  if (!VEG.auto || !M || !TER?.vegH || !M.ns) return;
  let under = 0, n = 0;
  for (let i = 0; i < M.np; i++) {
    const x = M.X[i], y = M.Y[i], gi = clamp(Math.round(x / TER.cell), 0, TER.nx - 1), gj = clamp(Math.round(y / TER.cell), 0, TER.ny - 1);
    n++; if (TER.vegH[gj * TER.nx + gi] >= 8) under++;
  }
  VEG.mode = n && under / n >= 0.5 ? 3 : 1;
}

function compile(vs, fs) {
  const mk = (t, s) => { const sh = gl.createShader(t); gl.shaderSource(sh, s); gl.compileShader(sh); if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(sh)); return sh; };
  const p = gl.createProgram(); gl.attachShader(p, mk(gl.VERTEX_SHADER, vs)); gl.attachShader(p, mk(gl.FRAGMENT_SHADER, fs)); gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p));
  const u = {}; const n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS);
  for (let i = 0; i < n; i++) { const a = gl.getActiveUniform(p, i); u[a.name.replace(/\[0\]$/, '')] = gl.getUniformLocation(p, a.name); }
  return { p, u };
}
const VP_ = {}; // programs, compiled on first use
function progs() {
  if (!VP_.tree) { VP_.tree = compile(SH.treeVS, SH.treeFS); VP_.depth = compile(SH.treeVS, SH.treeDepthFS); VP_.imp = compile(SH.impVS, SH.impFS); }
  return VP_;
}

// ---------------------------------------------------------------------------------------------
// Mesh builder: 16 floats a vertex [p3, n3, c3, mat, ao, sway, cell, u, v, 0].
const STR = 16;
const nrm = v => { const l = Math.hypot(v[0], v[1], v[2]) || 1; return [v[0] / l, v[1] / l, v[2] / l]; };
const crs = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
const perp = d => nrm(crs(d, Math.abs(d[2]) < 0.9 ? [0, 0, 1] : [1, 0, 0]));
class TB {
  constructor() { this.bark = []; this.fol = []; }
  V(arr, p, n, c, mat, ao, sway, cell, u, v) { arr.push(p[0], p[1], p[2], n[0], n[1], n[2], c[0], c[1], c[2], mat, ao, sway, cell, u, v, 0); }
  // A tapered tube through points pts with radii rs; n sides. Bark: drawn first (trunks-only mode).
  tube(pts, rs, n, col, swayK, H) {
    const R = [];
    for (let k = 0; k < pts.length; k++) {
      const d = nrm(k === 0 ? add(pts[1], pts[0], -1) : k === pts.length - 1 ? add(pts[k], pts[k - 1], -1) : add(pts[k + 1], pts[k - 1], -1));
      const e1 = perp(d), e2 = crs(d, e1), ring = [];
      for (let i = 0; i <= n; i++) { const a = i / n * 6.2832, cn = [e1[0] * Math.cos(a) + e2[0] * Math.sin(a), e1[1] * Math.cos(a) + e2[1] * Math.sin(a), e1[2] * Math.cos(a) + e2[2] * Math.sin(a)]; ring.push([add(pts[k], cn, rs[k]), cn]); }
      R.push(ring);
    }
    for (let k = 0; k + 1 < R.length; k++) for (let i = 0; i < n; i++) {
      const q = [[k, i], [k, i + 1], [k + 1, i + 1], [k, i], [k + 1, i + 1], [k + 1, i]];
      for (const [kk, ii] of q) { const [p, nn] = R[kk][ii]; const z = p[2]; this.V(this.bark, p, nn, col, 0, clamp(0.55 + 0.45 * z / 2.5, 0.55, 1), swayK * Math.pow(clamp(z / H, 0, 1), 2), 0, 0, 0); }
    }
  }
  // A card (quad) centred at c with in-plane axes a, b (half sizes included); lighting normal ln.
  card(c, a, b, ln, col, ao, sway, cell) {
    const P = [add(add(c, a, -1), b, -1), add(add(c, a, 1), b, -1), add(add(c, a, 1), b, 1), add(add(c, a, -1), b, 1)], U = [[0, 0], [1, 0], [1, 1], [0, 1]];
    // Light a leafy spray as a soft crown. A single face normal lights
    // every leaf together and exposes the plane at oblique angles.
    const curve = (cell === 2 ? 0 : cell === 1 ? .38 : .74) / Math.hypot(...a);
    const N = curve ? P.map(p => nrm(add(ln, add(p, c, -1), curve))) : null;
    for (const k of [0, 1, 2, 0, 2, 3]) this.V(this.fol, P[k], N ? N[k] : ln, col, 1, ao, sway, cell, U[k][0], U[k][1]);
  }
  // Inner foliage shell: an icosahedron, lumpy, normals from the crown centre.
  shell(c, r, col, ao, sway, rnd, cen) {
    const t = (1 + Math.sqrt(5)) / 2, Vt = [[-1, t, 0], [1, t, 0], [-1, -t, 0], [1, -t, 0], [0, -1, t], [0, 1, t], [0, -1, -t], [0, 1, -t], [t, 0, -1], [t, 0, 1], [-t, 0, -1], [-t, 0, 1]].map(nrm);
    const F = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
    const P = Vt.map((v, i) => add(c, v, r * (0.8 + 0.35 * rnd(i + 900))));
    for (const f of F) for (const i of f) { const n = nrm(add(add(P[i], cen, -1), Vt[i], 1.5)); this.V(this.fol, P[i], n, col, 2, ao * 0.9, sway, 0, 0, 0); }
  }
  data() { const b = this.bark.length / STR; return { data: new Float32Array(this.bark.concat(this.fol)), bark: b, count: b + this.fol.length / STR }; }
}

// ---------------------------------------------------------------------------------------------
// Season and palette from the biome.
function season() {
  const B = BIO, s = String(B.season || '').toLowerCase();
  const winter = /winter/.test(s), autumn = /autumn/.test(s), shattered = !!B.mud && !s;
  const conifer = /snow/.test(s) ? 0.72 : autumn ? 0.7 : winter ? 0.25 : shattered ? 0 : 0.06;
  return { winter, autumn, shattered, snow: !!B.snow, conifer, leafy: winter ? 0 : autumn ? 0.8 : shattered ? 0.25 : 1 };
}
const c01 = c => c.map(v => v / 255);
function palette(S) {
  const B = BIO;
  // bark: grey-brown, lighter than the biome's trunk swatch (which reads black once shaded under a
  // canopy: bark in the shade of a wood is lit by the sky and the leaves around it, not by the sun)
  const bark = c01(mix3(B.trunk || [66, 52, 40], [138, 128, 112], 0.5)), barkDark = c01(mix3(B.trunk || [66, 52, 40], [30, 28, 24], 0.35));
  let leaf = c01(B.leaf).map(v => v * 1.2), leaf2 = c01(B.leaf2).map(v => v * 1.2), hedge = c01(B.hedge).map(v => v * 1.15), pine = c01(B.pine).map(v => v * 1.5); // conifers are dark, but at 1.15 they drew black
  if (S.autumn) { leaf = c01([150, 98, 40]); leaf2 = c01([176, 136, 52]); hedge = c01([118, 96, 46]); }
  // leaf cards carry their own lightness (texture); shells are the darker inside of the crown
  return { bark, barkDark, leaf, leaf2, hedge, pine, twig: c01(mix3(B.trunk || [66, 52, 40], [120, 112, 100], 0.3)) };
}

// ---------------------------------------------------------------------------------------------
// Species generators: nominal size; the instance scale fits them to the raster's height.
// lod: 0 full, 1 light (small hedges, trunks-only overview), 2 shadow caster (trunk and a few big
// foliage shells, no cards).
function leafColour(P, S, rnd, k) {
  const base = mix3(P.leaf, P.leaf2, rnd(k)), q = 0.85 + 0.3 * rnd(k + 1);
  if (S.autumn) { const r = rnd(k + 2); return r < 0.3 ? mix3(base, [0.42, 0.38, 0.16], 0.5).map(v => v * q) : r < 0.45 ? [0.46, 0.22, 0.1].map(v => v * q) : base.map(v => v * q); }
  return base.map(v => v * q);
}
// Foliage clump: shell plus leaf cards on its surface (normals blended toward the crown's).
function clump(B, c, r, rnd, seed, col, cen, crownR, cell, lod, sway, cardK = 1, shellK = 0.5) {
  const ao = clamp(0.6 + 0.5 * Math.hypot(c[0] - cen[0], c[1] - cen[1], (c[2] - cen[2]) * 1.2) / crownR, 0.55, 1);
  B.shell(c, r * (lod === 2 ? Math.max(0.8, shellK) : shellK), col.map(v => v * 0.8), ao, sway, k => rnd(seed * 31 + k), cen);
  const n = lod === 2 ? 0 : Math.round((lod ? 3 : clamp(r * r * 3.0, 6, 15)) * cardK);
  for (let k = 0; k < n; k++) {
    const u = rnd(seed * 97 + k * 3) * 2 - 1, th = rnd(seed * 97 + k * 3 + 1) * 6.2832, s = Math.sqrt(1 - u * u);
    const d = [s * Math.cos(th), s * Math.sin(th), u * 0.85 + 0.15];
    const p = add(c, nrm(d), r * (0.5 + 0.45 * rnd(seed * 13 + k)));
    const cn = nrm(add(nrm(add(p, cen, -1)), nrm(d), 1.0));
    const tn = nrm(add(cn, [gauss(rnd(seed + k * 7 + 1), rnd(seed + k * 7 + 2)) * 0.6, gauss(rnd(seed + k * 7 + 3), rnd(seed + k * 7 + 4)) * 0.6, 0.4], 1));
    const a = perp(tn), b = crs(tn, a), sz = r * (.54 + .4 * rnd(seed * 5 + k)), rot = rnd(seed * 11 + k) * 6.2832;
    // Rotate through both basis vectors. Scaling by cos alone collapsed
    // quarter-turned sprays and aligned all the rest.
    const A = add(add([0, 0, 0], a, Math.cos(rot) * sz), b, Math.sin(rot) * sz), Bv = crs(tn, A);
    B.card(p, A, Bv, cn, col.map(v => v * (0.9 + 0.2 * rnd(seed * 3 + k))), clamp(ao + 0.12 * rnd(k), 0, 1), sway, cell);
  }
}
// A branch with bends: returns its points and radii.
function bough(P0, dir, len, r0, r1, rnd, seed, up, nseg = 3) {
  const pts = [P0], rs = [r0]; let d = dir, p = P0;
  for (let s = 1; s <= nseg; s++) {
    d = nrm(add(add(d, [gauss(rnd(seed + s), rnd(seed + s + 50)) * 0.18, gauss(rnd(seed + s + 99), rnd(seed + s + 150)) * 0.18, gauss(rnd(seed + s + 7), rnd(seed + s + 77)) * 0.1]), [0, 0, 1], up));
    p = add(p, d, len / nseg); pts.push(p); rs.push(lerp(r0, r1, s / nseg));
  }
  return { pts, rs, end: p, dir: d };
}
function broadleaf(S, P, seed, lod, kind = 'oak') {
  const rnd = k => h2(seed, k), B = new TB();
  const apple = kind === 'apple', H = apple ? 5.5 : 16, crownR = apple ? 2.9 + 0.5 * rnd(1) : H * (0.27 + 0.06 * rnd(1));
  const bole = apple ? 1.2 + 0.5 * rnd(2) : H * (0.36 + 0.08 * rnd(2));
  const r0 = apple ? 0.14 : 0.26 + 0.06 * rnd(3), sides = lod ? 5 : 8, bare = S.leafy < 0.05, sway = apple ? 0.4 : 1;
  const trunk = bough([0, 0, -0.4], [0, 0, 1], bole + 0.4 + (apple ? 0.3 : H * 0.2), r0 * 1.25, r0 * 0.55, rnd, 10, 0.25, 4);
  B.tube(trunk.pts, trunk.rs.map((r, i) => i === 0 ? r * 1.15 : r), sides, P.bark, sway, H);
  const cen = [0, 0, apple ? bole + crownR * 0.75 : H - crownR * 1.05];
  const ends = [];
  const n1 = apple ? 4 + Math.floor(rnd(4) * 2) : 5 + Math.floor(rnd(4) * 2);
  for (let b = 0; b < n1; b++) {
    const az = b * 2.39996 + rnd(20 + b), el = apple ? 0.45 + 0.35 * rnd(30 + b) : 0.55 + 0.45 * rnd(30 + b);
    const t = apple ? 0.8 + 0.25 * b / n1 : 0.55 + 0.45 * b / n1;
    const k = Math.min(trunk.pts.length - 1, Math.floor(t * (trunk.pts.length - 1))), base = trunk.pts[k];
    const dir = nrm([Math.cos(az) * Math.cos(el), Math.sin(az) * Math.cos(el), Math.sin(el)]);
    const L1 = crownR * (apple ? 1.0 : 0.95) * (0.8 + 0.4 * rnd(40 + b));
    const r1 = trunk.rs[k] * 0.55;
    const br = bough(base, dir, L1, r1, r1 * 0.45, rnd, 100 + b * 10, apple ? 0.08 : 0.16);
    B.tube(br.pts, br.rs, lod ? 4 : 6, P.bark, sway, H);
    const n2 = lod === 2 ? 0 : lod ? 2 : 3;
    for (let c = 0; c < n2; c++) {
      const f = 0.45 + 0.55 * c / Math.max(1, n2 - 1), kk = Math.min(br.pts.length - 1, Math.round(f * (br.pts.length - 1))), bp = br.pts[kk];
      const a2 = az + (rnd(200 + b * 5 + c) - 0.5) * 2.2, e2 = el + (rnd(300 + b * 5 + c) - 0.4) * 0.9;
      const d2 = nrm([Math.cos(a2) * Math.cos(e2), Math.sin(a2) * Math.cos(e2), Math.sin(e2)]);
      const L2 = L1 * (0.5 + 0.25 * rnd(400 + b * 5 + c)), r2 = br.rs[kk] * 0.6;
      const tw = bough(bp, d2, L2, r2, r2 * 0.4, rnd, 500 + b * 20 + c * 3, 0.1, 2);
      B.tube(tw.pts, tw.rs, lod ? 3 : 4, P.bark, sway, H);
      ends.push({ p: tw.end, d: tw.dir, L: L2, r: r2 * 0.4, k: b * 5 + c });
    }
    ends.push({ p: br.end, d: br.dir, L: L1 * 0.5, r: r1 * 0.45, k: 90 + b, big: lod === 2 });
  }
  ends.push({ p: trunk.end, d: [0, 0, 1], L: crownR * 0.5, r: r0 * 0.5, k: 99 });
  if (bare || S.shattered) { // winter: a third order of thin branches ending in twig cards
    for (const e of ends) {
      if (S.shattered && rnd(e.k + 700) < 0.5) continue;
      const n3 = lod ? 1 : 3;
      for (let c = 0; c < n3; c++) {
        const d3 = nrm(add(e.d, [gauss(rnd(e.k * 9 + c), rnd(e.k * 9 + c + 1)) * 0.7, gauss(rnd(e.k * 9 + c + 2), rnd(e.k * 9 + c + 3)) * 0.7, 0.25 + 0.3 * rnd(e.k * 9 + c + 4)]));
        const L3 = e.L * (0.55 + 0.3 * rnd(e.k * 9 + c + 5));
        const tw = bough(e.p, d3, L3, Math.max(0.02, e.r * 0.8), 0.012, rnd, 900 + e.k * 7 + c, 0.12, 2);
        if (!lod) B.tube(tw.pts, tw.rs, 3, P.bark, sway, H);
        const a = perp(tw.dir), sz = (apple ? 0.9 : 1.6) * (0.8 + 0.4 * rnd(e.k + c * 3));
        const m = add(e.p, tw.dir, L3 * 0.6);
        B.card(m, add([0, 0, 0], tw.dir, sz * 0.9), add([0, 0, 0], a, sz * 0.7), nrm(add(nrm(add(m, cen, -1)), [0, 0, 0.5])), P.twig, 0.9, sway, 2);
        if (!lod) B.card(m, add([0, 0, 0], tw.dir, sz * 0.9), add([0, 0, 0], crs(tw.dir, a), sz * 0.7), nrm(add(nrm(add(m, cen, -1)), [0, 0, 0.5])), P.twig, 0.9, sway, 2);
      }
    }
  }
  if (!bare) { // foliage clumps at the branch ends
    let k = 0;
    for (const e of ends) {
      if (S.shattered && rnd(e.k + 700) < 0.75) continue;
      const r = (apple ? 1.25 : crownR * 0.42) * (0.8 + 0.4 * rnd(e.k + 800)) * (e.big ? 1.45 : 1);
      const c = add(e.p, e.d, r * 0.25);
      clump(B, c, r, rnd, seed * 7 + k++, leafColour(P, S, rnd, e.k * 3 + 1000), cen, crownR, apple ? 3 : 0, lod, sway, S.leafy);
    }
  }
  return B.data();
}
function conifer(S, P, seed, lod) {
  const rnd = k => h2(seed + 5000, k), B = new TB(), H = 18;
  const zb = H * (.22 + .14*rnd(1)), radius = H * (.19 + .066*rnd(2));
  const trunk = bough([0, 0, -0.4], [0, 0, 1], H + 0.4, 0.3, 0.04, rnd, 3, 0.6, 5);
  B.tube(trunk.pts, trunk.rs, lod ? 5 : 7, P.bark, 0.6, H);
  const col = P.pine, top = trunk.end;
  // The dense, shaded interior is narrower than the hanging outer sprays.
  const sides = lod ? 5 : 8, rr = radius * (lod === 2 ? .91 : .36);
  const core = col.map(v=>v*.62);
  for (let i=0; i<sides; i++) {
    const a0=i/sides*6.2832, a1=(i+1)/sides*6.2832;
    for (const [a,k] of [[a0,i],[a1,(i+1)%sides],[(a0+a1)/2,-1]]) {
      const x=Math.cos(a), y=Math.sin(a), p=k<0 ? top : [x*rr,y*rr,zb+.8+rnd(k+67)];
      B.V(B.fol,p,nrm([x,y,.37]),core,2,.6,.3,0,0,0);
    }
  }
  if (lod === 2) return B.data();
  // Whorls follow the actual bent trunk. Each bough has two sloping fans
  // of secondary shoots sharing the branch as a spine. The tip thins
  // towards the leader, with longer drooping branches below.
  for (let w=0,z=zb; z<H-.45; z+=(lod ? 1.6 : .84)*(.81+.38*rnd(w+7)),w++) {
    const f=(z-zb)/(H-zb), count=lod ? 4 : 5+Math.floor(rnd(w)*3);
    let k=0;
    while (k+2<trunk.pts.length && trunk.pts[k+1][2]<z) ++k;
    const p=trunk.pts[k], q=trunk.pts[k+1];
    const root=add(p,add(q,p,-1),(z-p[2])/(q[2]-p[2]));
    for (let b=0; b<count; b++) {
      const id=w*7+b;
      const az=w*2.4 + b/count*6.2832 + .62*rnd(id+100);
      const x=Math.cos(az), y=Math.sin(az);
      const dir=nrm([x,y,-.42+.48*f+.27*rnd(id+200)]);
      const L=(radius*Math.pow(1-f,.67)+.24)*(.75+.44*rnd(id+300));
      if (!lod) B.tube([root,add(root,dir,L)],[.05-.03*f,.01],3,P.bark,.55,H);
      const along=add([0,0,0],dir,L*.52);
      const mid=add(root,along);
      for (const s of [-1,1]) {
        const r=rnd(id+400+s*300);
        const half=(.135+.118*r)*L+.045;
        const fan=[-s*y*half,s*x*half,-half*(.38+.51*r)];
        const normal=nrm([.5*x-.47*s*y,.5*y+.47*s*x,.76]);
        const tint=col.map(v=>v*(.68+.21*f+.39*r));
        B.card(add(mid,fan,.91),along,fan,normal,tint,.64+.23*f+.12*r,.55,1);
      }
    }
  }
  B.card(add(top,[0,0,-.28]),[0,0,.62],[.29,0,0],[0,0,1],col,1,.6,1);
  return B.data();
}
function bush(S, P, seed, lod) {
  const rnd = k => h2(seed + 7000, k), B = new TB(), H = 3.5, R = 1.8 + 0.4 * rnd(1), bare = S.leafy < 0.05, cen = [0, 0, H * 0.5];
  const ns = 4 + Math.floor(rnd(2) * 3), ends = [];
  for (let s = 0; s < ns; s++) {
    const az = s * 2.4 + rnd(10 + s), el = 1.0 + 0.4 * rnd(20 + s);
    const br = bough([Math.cos(az) * 0.15, Math.sin(az) * 0.15, -0.2], nrm([Math.cos(az) * Math.cos(el), Math.sin(az) * Math.cos(el), Math.sin(el)]), H * (0.7 + 0.3 * rnd(30 + s)), 0.06, 0.02, rnd, 40 + s * 5, 0.05, 2);
    B.tube(br.pts, br.rs, 3, P.bark, 0.5, H); ends.push(br);
  }
  if (bare) {
    for (let s = 0; s < ends.length; s++) for (let c = 0; c < (lod ? 1 : 3); c++) {
      const e = ends[s], m = e.pts[1 + (c % 2)], d = e.dir, a = perp(d), sz = 0.9 + 0.4 * rnd(s * 5 + c);
      B.card(m, add([0, 0, 0], d, sz), add([0, 0, 0], c % 2 ? a : crs(d, a), sz * 0.8), nrm(add(nrm(add(m, cen, -1)), [0, 0, 0.6])), P.twig, 0.85, 0.5, 2);
    }
  } else {
    const nc = lod === 2 ? 3 : lod ? 4 : 7;
    for (let k = 0; k < nc; k++) {
      const az = k * 2.39996, rr = R * 0.55 * Math.sqrt(rnd(k + 60)), z = 0.7 + (H - 1.4) * rnd(k + 70);
      clump(B, [Math.cos(az) * rr, Math.sin(az) * rr, z], R * (0.5 + 0.2 * rnd(k + 80)), rnd, seed * 3 + k, leafColour(P, S, rnd, k * 5 + 300).map(v => v * 0.92), cen, R, 3, lod, 0.5, S.leafy);
    }
  }
  return B.data();
}
// Hedge section: 3 m along x, 1.2 m across, H high (2 m: a field hedge; 4.2 m: Normandy bocage,
// scaled to the drawn growth), standing on its bank. Bocage growth is coppiced hazel, thorn and
// holly on the bank: tall rods, a dense lower wall and a ragged top with bites out of it.
function hedgeUnit(S, P, seed, lod, H = 2) {
  const rnd = k => h2(seed + 9000, k), B = new TB(), bare = S.leafy < 0.05, tall = H > 3;
  const ns = lod ? (tall ? 3 : 2) : tall ? 8 : 5;
  for (let s = 0; s < ns; s++) {
    const x = -1.4 + 2.8 * (s + rnd(s)) / ns;
    const br = bough([x, (rnd(s + 9) - 0.5) * 0.5, -0.3], nrm([(rnd(s + 20) - 0.5) * 0.6, (rnd(s + 30) - 0.5) * 0.5, 1]), H * (tall ? 0.85 + 0.3 * rnd(s + 40) : 1.05), tall ? 0.07 : 0.05, 0.015, rnd, 50 + s, 0.05, 2);
    B.tube(br.pts, br.rs, 3, P.bark, 0.4, H);
    if (bare) for (let c = 0; c < (lod ? 1 : tall ? 4 : 3); c++) {
      const m = add(br.pts[0], br.dir, (0.6 + 0.6 * c) * H / 2), a = [1, 0, 0], sz = (0.75 + 0.3 * rnd(s * 3 + c)) * (tall ? 1.3 : 1);
      B.card(m, add([0, 0, 0], br.dir, sz), add([0, 0, 0], c % 2 ? a : [0, 1, 0], sz * 0.9), nrm([0, c % 2 ? 1 : -1, 0.6]), P.twig, 0.8, 0.4, 2);
    }
  }
  if (!bare) {
    // a dense wall of foliage: big clumps with big shells (a hedge is not see-through), in tiers;
    // a tall hedge thins upward into separate crowns of rods, its top uneven
    if (!tall) {
      const nc = lod === 2 ? 3 : lod ? 4 : 9;
      for (let k = 0; k < nc; k++) {
        const x = -1.3 + 2.6 * (k + 0.5) / nc + (rnd(k) - 0.5) * 0.25, z = (k % 2 ? 1.35 : 0.7) + 0.35 * rnd(k + 40);
        const col = mix3(P.hedge, P.leaf2, 0.3 * rnd(k + 9)).map(v => v * (0.85 + 0.3 * rnd(k + 19)));
        clump(B, [x, (rnd(k + 50) - 0.5) * 0.3, z], 0.8 + 0.25 * rnd(k + 60), rnd, seed * 5 + k, col, [x, 0, 1.0], 1.2, 3, lod, 0.4, S.leafy * 2, 0.65);
      }
    } else {
      const tiers = 4, per = lod === 2 ? 2 : lod ? 3 : 5;
      let k = 0;
      for (let tr = 0; tr < tiers; tr++) {
        const n = Math.max(2, per - (tr >> 1));
        for (let q = 0; q < n; q++, k++) {
          if (tr === tiers - 1 && rnd(k + 70) < 0.35) continue; // bites out of the top
          const x = -1.3 + 2.6 * (q + 0.5) / n + (rnd(k) - 0.5) * 0.35, z = 0.7 + (H - 1.4) * (tr + 0.3 * rnd(k + 40)) / (tiers - 1);
          const col = mix3(P.hedge, P.leaf2, (0.15 + 0.12 * tr) * rnd(k + 9)).map(v => v * (0.85 + 0.3 * rnd(k + 19)));
          clump(B, [x, (rnd(k + 50) - 0.5) * 0.5, z], 0.95 - 0.12 * tr + 0.25 * rnd(k + 60), rnd, seed * 5 + k, col, [x, 0, z], 1.4, 3, lod, 0.4, S.leafy * 2, 0.65);
        }
      }
    }
  }
  // Overhanging side shoots break up the lip of the bank. Coppice starts
  // down on its face, with smaller clumps of bramble at ground level.
  if (tall && !bare && !lod) for (const sign of [-1,1]) {
    for (let i=0;i<7;i++) {
      const k = i+525+(sign+1)*400, y = (.58+rnd(k)*.64)*sign;
      const x = -1.4+(i+rnd(k+2))*2.8/7;
      const z = -.32-rnd(k+4)*1.03;
      const tip = [x,y,z];
      const col = mix3(P.hedge,P.leaf2,rnd(k+3)*.72);
      B.tube([[x,.13*sign,.3],[x-.09,y*.85,z*.55],tip],[.021,.012,.003],3,P.bark,.18,H);
      clump(B,tip,.41+rnd(k+5)*.50,rnd,seed*7+k,col,[x,0,z-.33],1.3,3,0,.26,1.4,.29);
    }
  }
  return B.data();
}

// ---------------------------------------------------------------------------------------------
// Cards carry hundreds of individual leaves. Store scanned luminance and
// two components of leaf tilt in RGB. Vary tilt by shoot and roll each
// leaf along its midrib. Mipmapping averages normals at long range.
function leafStamps(scan) {
  const leaves = [[20,24,49,95],[159,1,89,134],[264,46,55,82],[71,151,98,133],[259,141,75,127],[2,215,82,99]];
  const tile = 48, variants = 8;
  const cv = document.createElement('canvas');
  cv.width = tile*variants;
  cv.height = tile*leaves.length;
  const g = cv.getContext('2d', {willReadFrequently:true});
  const sx = scan.width / 360, sy = scan.height / 360;
  for (let j=0; j<leaves.length; ++j) {
    const [x,y,w,h] = leaves[j];
    for (let i=0; i<variants; ++i) g.drawImage(scan,x*sx,y*sy,w*sx,h*sy,i*tile,j*tile,tile,tile);
  }
  const pixels = g.getImageData(0,0,cv.width,cv.height), d = pixels.data;
  for (let i=0;i<variants;i++) {
    const a = i*2.39996, x = Math.cos(a), y = Math.sin(a);
    for (let v=0;v<cv.height;v++) for (let u=0;u<tile;u++) {
      const k=4*(v*cv.width+i*tile+u);
      const roll = 48*(u/tile-.5), tilt = 78+42*(v%tile/tile-.5);
      d[k] = .22*d[k]+.68*d[k+1]+.10*d[k+2];
      d[k+1] = 128 + x*tilt - y*roll;
      d[k+2] = 128 + y*tilt + x*roll;
    }
  }
  g.putImageData(pixels,0,0);
  return {cv, tile, variants, count:leaves.length};
}

// 2x2 cells, 256 px for the map, 512 px for a scanned leaf spray.
// 0 broad leaves, 1 needle spray, 2 bare twigs, 3 small leaves.
function leafTexture(scan) {
  const N = scan ? 1024 : 512, C = 256, cv = document.createElement('canvas'); cv.width = cv.height = N;
  const g = cv.getContext('2d');
  if (scan) g.scale(2,2);
  const rnd = (a, b) => h2(a * 131 + 7, b);
  const stamps = scan && leafStamps(scan);
  const spray = (ox,oy,seed,size) => {
    g.save(); g.translate(ox+128,oy+128);
    g.beginPath(); g.rect(-126,-126,252,252); g.clip();
    // A branched silhouette and a denser core preserve gaps between
    // shoots in the mip chain. Each oak leaf now spans roughly 10 cm.
    const branches = 49;
    for (let j=0;j<branches;j++) {
      const angle=j*2.4+.45*rnd(seed,j);
      const reach=(.76+.39*rnd(seed,j+61))*Math.sqrt(j/branches)*94;
      const x=Math.cos(angle)*reach, y=Math.sin(angle)*reach;
      g.strokeStyle='rgba(64,128,128,.94)'; g.lineWidth=1-.64*reach/100;
      g.beginPath(); g.moveTo(0,6); g.lineTo(x,y); g.stroke();
      for (let i=0;i<25;i++) {
        const k=seed*1301+27*j+i, a=rnd(seed,k)*6.283;
        const d=Math.sqrt(rnd(k,3))*21, len=(.55+.65*rnd(k,4))*size;
        const facing = rnd(seed,Math.floor(i/4)+j*7);
        g.save();
        g.translate(x+Math.sin(a)*d,y+Math.cos(a)*d);
        g.rotate(-a+Math.PI+(rnd(k,5)-.5)*2);
        if (stamps) {
          const {cv,tile,count,variants}=stamps;
          const u=Math.floor(variants*facing), v=Math.floor(count*rnd(k,9));
          g.drawImage(cv,u*tile+1,v*tile+1,tile-2,tile-2,-len*.36,-len,len*(.38+.45*rnd(k,6)),len);
        } else {
          // Same channels, cheaper silhouettes on the map or while scans load.
          const tilt=facing*6.283, luma=100+70*rnd(k,8);
          g.fillStyle=`rgb(${luma},${128+76*Math.cos(tilt)},${128+76*Math.sin(tilt)})`;
          g.beginPath(); g.ellipse(0,-len*.5,len*.26,len*.5,0,0,7); g.fill();
        }
        g.restore();
      }
    }
    g.restore();
  };
  spray(0,0,1,scan ? 11.5 : 13);
  spray(C,C,3,scan ? 11 : 12);
  { // Each side shoot carries a fringe of tapered, drooping sprays.
    // The bough follows the card's +u axis, along the upper edge.
    g.save(); g.translate(C+4,9); g.lineCap='round';
    g.beginPath(); g.rect(0,-6,C-8,C-8); g.clip();
    for (let i=0; i<14; i++) {
      const t=i/14, ox=t*229, dx=(42+61*rnd(i,11))*(1-.52*t);
      const dy=(.58+.42*rnd(i,12))*221*(1-.83*t*t);
      const leaf=118+134*rnd(i,13);
      g.strokeStyle='rgb(83,105,98)'; g.lineWidth=4;
      g.beginPath(); g.moveTo(ox,0); g.lineTo(ox+dx,dy); g.stroke();
      for (let j=0; j<18; j++) {
        const f=j/18, x=ox+dx*f, y=dy*f;
        const reach=(8+14*rnd(i,j+32))*(1-.58*f)*(1-.36*t);
        const lv=leaf*(.55+.51*rnd(i,j+60));
        const sx=j%2 ? 1 : -1;
        g.strokeStyle='rgb('+lv+','+lv+','+(lv*.9)+')'; g.lineWidth=1.9;
        g.beginPath();
        for (let k=1; k<10; k++) {
          const px=x+sx*k*reach/10, py=y+reach*k/12;
          g.moveTo(x,y); g.lineTo(px,py);
          g.moveTo(px-2,py+7); g.lineTo(px+3,py-4);
        }
        g.stroke();
      }
    }
    g.restore();
  }
  { // bare twigs: fractal, thinning, slightly zig-zag
    g.save(); g.beginPath(); g.rect(2,C+2,C-4,C-4); g.clip();
    g.translate(C * .02, C * 1.5); g.rotate(Math.PI/2); g.lineCap = 'round';
    const tw = (x, y, a, len, w, d, s) => {
      if (d > 5 || len < 4) return;
      const mx = x + Math.cos(a) * len * 0.5 + (rnd(s, 1) - 0.5) * len * 0.15, my = y + Math.sin(a) * len * 0.5;
      const ex = x + Math.cos(a) * len, ey = y + Math.sin(a) * len;
      const lv = Math.round(70 + 40 * rnd(s, 2));
      g.strokeStyle = `rgb(${lv},${Math.round(lv * 0.92)},${Math.round(lv * 0.84)})`; g.lineWidth = w;
      g.beginPath(); g.moveTo(x, y); g.quadraticCurveTo(mx, my, ex, ey); g.stroke();
      const n = d < 2 ? 3 : 2;
      for (let k = 0; k < n; k++) tw(ex, ey, a + (k - (n - 1) / 2) * (0.5 + 0.3 * rnd(s, k + 5)) + (rnd(s, k + 9) - 0.5) * 0.3, len * (0.62 + 0.15 * rnd(s, k + 13)), Math.max(0.8, w * 0.68), d + 1, s * 3 + k + 1);
    };
    tw(0, 0, -Math.PI / 2, C * 0.3, 4.5, 0, 1); g.restore();
  }
  const tex = gl.createTexture(); gl.activeTexture(gl.TEXTURE0 + LEAF_UNIT); gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, cv);
  gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
  gl.generateMipmap(gl.TEXTURE_2D);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  gl.activeTexture(gl.TEXTURE0);
  return tex;
}

// ---------------------------------------------------------------------------------------------
// GL meshes: one VAO per variant and level, the instance attributes (5-7) pointed per draw.
let instBuf = null;
function meshVAO(d) {
  const vao = gl.createVertexArray(); gl.bindVertexArray(vao);
  const buf = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, buf); gl.bufferData(gl.ARRAY_BUFFER, d.data, gl.STATIC_DRAW);
  const sz = [3, 3, 3, 4, 2], off = [0, 3, 6, 9, 13];
  for (let k = 0; k < 5; k++) { gl.enableVertexAttribArray(k); gl.vertexAttribPointer(k, sz[k], gl.FLOAT, false, STR * 4, off[k] * 4); }
  if (!instBuf) instBuf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, instBuf);
  for (let k = 0; k < 3; k++) { gl.enableVertexAttribArray(5 + k); gl.vertexAttribDivisor(5 + k, 1); gl.vertexAttribPointer(5 + k, 4, gl.FLOAT, false, 48, k * 16); }
  gl.bindVertexArray(null);
  return { vao, buf, count: d.count, bark: d.bark };
}
const IST = 12; // floats an instance
function drawInstanced(m, first, n, barkOnly = false) {
  if (!n) return;
  gl.bindVertexArray(m.vao); gl.bindBuffer(gl.ARRAY_BUFFER, instBuf);
  for (let k = 0; k < 3; k++) gl.vertexAttribPointer(5 + k, 4, gl.FLOAT, false, 48, (first * IST + k * 4) * 4);
  gl.drawArraysInstanced(gl.TRIANGLES, 0, barkOnly ? m.bark : m.count, n);
}

// ---------------------------------------------------------------------------------------------
// In winter split the four cells per tree between low and high views. The
// narrow pines would otherwise stand upright in a near-vertical perspective.
const CELL = 256;
const aerialPitch = 67*Math.PI/180;
function captureImpostors(V) {
  const P = progs(), list = V.variants.filter(v => v.imp);
  { const p = P.tree; gl.useProgram(p.p); treeUniforms(p); } // first: bindShadow may create the shadow map's framebuffer and unbind ours
  const cols = 8, rows = Math.ceil(list.length * 4 / cols), AW = cols * CELL, AH = rows * CELL;
  const tex = gl.createTexture(); gl.activeTexture(gl.TEXTURE0 + IMP_UNIT); gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.texStorage2D(gl.TEXTURE_2D, Math.floor(Math.log2(Math.max(AW, AH))) + 1, gl.RGBA8, AW, AH);
  const fbo = gl.createFramebuffer(), rb = gl.createRenderbuffer();
  gl.bindRenderbuffer(gl.RENDERBUFFER, rb); gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, AW, AH);
  gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
  gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, rb);
  gl.viewport(0, 0, AW, AH); gl.clearColor(0, 0, 0, 0); gl.clearDepth(1); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
  gl.enable(gl.DEPTH_TEST); gl.depthFunc(gl.LEQUAL); gl.depthMask(true); gl.disable(gl.BLEND); gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE); gl.disable(gl.CULL_FACE);
  const p = P.tree; gl.useProgram(p.p);
  // the sun as the camera sees it, for a camera at yaw 0 (camera.js updateCamera)
  if (replaySun()) { // the replay's sun, relative to the opening view (trees turn with cam.yaw0)
    const [az, el] = sunAngles(), ce = Math.cos(el), a = az - cam.yaw0;
    gl.uniform3f(p.u.u_sun, Math.cos(a) * ce, Math.sin(a) * ce, Math.sin(el));
  } else {
    const el = BIO.sunEl * Math.PI / 180, ce = Math.cos(el), hl = Math.hypot(0.86, 0.5);
    gl.uniform3f(p.u.u_sun, -0.86 / hl * ce, 0.5 / hl * ce, Math.sin(el));
  }
  gl.uniform4f(p.u.u_shP, 0, 0, 0, 0); gl.uniform4f(p.u.u_haze, 0, 0, 0, 0); gl.uniform1i(p.u.u_mode, 0); gl.uniform1i(p.u.u_msaa, 0); gl.uniform2f(p.u.u_wind, 0, 0);
  gl.uniform4f(p.u.u_flash, 0, 0, 0, 0);
  let cell = 0;
  for (const v of list) {
    v.cells = [];
    for (let r = 0; r < 4; r++, cell++) {
      const overhead = V.S.winter && r>=2;
      const pitch = overhead ? aerialPitch : V.S.winter ? 40*Math.PI/180 : TUNE.pitch;
      const sp = Math.sin(pitch), cp = Math.cos(pitch);
      gl.uniform3f(p.u.u_view,0,-cp,sp);
      gl.uniform4f(p.u.u_haze,0,0,0,overhead ? -1e-9 : 0);
      const th = r * Math.PI / 2, c = Math.cos(th), s = Math.sin(th);
      // extent of the mesh on screen at this turn
      let x0 = Infinity, x1 = -Infinity, y0 = Infinity, y1 = -Infinity; const D = v.hi.data;
      for (let o = 0; o < D.length; o += STR) { const x = c * D[o] - s * D[o + 1], y = s * D[o] + c * D[o + 1], z = Math.max(D[o + 2], -0.2); const sy = y * sp + z * cp; x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, sy); y1 = Math.max(y1, sy); }
      const m = 0.25, w = x1 - x0 + 2 * m, h = y1 - y0 + 2 * m, S = Math.max(w, h), cx = (x0 + x1) / 2, cy = (y0 + y1) / 2;
      const hw = S / 2, Dd = 60;
      const Mx = new Float32Array([1 / hw, 0, 0, 0, 0, sp / hw, cp / Dd, 0, 0, cp / hw, -sp / Dd, 0, -cx / hw, -cy / hw, 0, 1]);
      const gx = (cell % cols) * CELL, gy = Math.floor(cell / cols) * CELL;
      gl.viewport(gx, gy, CELL, CELL); gl.uniformMatrix4fv(p.u.u_vp, false, Mx);
      const I = instData(1); I.set([0, 0, 0, 1, c, s, 1, 0.5, 1, 1, 1, 0]);
      gl.bindBuffer(gl.ARRAY_BUFFER, instBuf); gl.bufferData(gl.ARRAY_BUFFER, I.subarray(0, IST), gl.STREAM_DRAW);
      drawInstanced(v.hiGL, 0, 1);
      // quad: S metres square; the base (0,0,0) projects at (-cx, -cy) from the centre
      v.cells.push({ u0: gx / AW, v0: gy / AH, u1: (gx + CELL) / AW, v1: (gy + CELL) / AH, wm: S, ox: (0 - (cx - hw)) / S, anchor: (0 - (cy - hw)) / S });
    }
  }
  gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.deleteFramebuffer(fbo); gl.deleteRenderbuffer(rb);
  gl.activeTexture(gl.TEXTURE0 + IMP_UNIT); gl.bindTexture(gl.TEXTURE_2D, tex); gl.generateMipmap(gl.TEXTURE_2D);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  gl.activeTexture(gl.TEXTURE0);
  gl.viewport(0, 0, glc.width, glc.height);
  return tex;
}
let IDATA = new Float32Array(IST * 1024);
function instData(n) { if (IDATA.length < n * IST) IDATA = new Float32Array(n * IST * 2); return IDATA; }

// ---------------------------------------------------------------------------------------------
// Build: variants, instances (struct of arrays), tiles.
// Woods' edges (decoration): which raster nodes are wood (tall or dense vegetation, not orchard),
// each node's distance in metres to the edge from inside (dIn) and from outside (dOut, with the
// nearest wood node), nodes by a wall (the edge does not cross a wall, a hedge or a house), and
// the edge's offset at a point: metres it is drawn outward (+) or inward (-) of the raster's line.
function woodEdges(t) {
  const nx = t.nx, ny = t.ny, N = nx * ny, c = t.cell, BIG = 1e9;
  const wood = new Uint8Array(N);
  for (let k = 0; k < N; k++) { const vh = t.vegH[k], vk = t.vegK[k] * 1000; wood[k] = vh >= 6.5 || (vh >= 4.5 && vk > 60) ? 1 : 0; }
  // chamfer distance transform from the seeds (cells where seed(k)), with the nearest seed
  const chamfer = (seed) => {
    const D = new Float32Array(N).fill(BIG), near = new Int32Array(N).fill(-1);
    for (let k = 0; k < N; k++) if (seed(k)) { D[k] = 0; near[k] = k; }
    const relax = (k, q, w) => { if (D[q] + w < D[k]) { D[k] = D[q] + w; near[k] = near[q]; } };
    for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) { const k = j * nx + i;
      if (i > 0) relax(k, k - 1, c); if (j > 0) { relax(k, k - nx, c); if (i > 0) relax(k, k - nx - 1, c * 1.414); if (i < nx - 1) relax(k, k - nx + 1, c * 1.414); } }
    for (let j = ny - 1; j >= 0; j--) for (let i = nx - 1; i >= 0; i--) { const k = j * nx + i;
      if (i < nx - 1) relax(k, k + 1, c); if (j < ny - 1) { relax(k, k + nx, c); if (i < nx - 1) relax(k, k + nx + 1, c * 1.414); if (i > 0) relax(k, k + nx - 1, c * 1.414); } }
    return { D, near };
  };
  const out = chamfer(k => wood[k]), inn = chamfer(k => !wood[k]);
  const wall = new Uint8Array(N);
  for (const w of t.walls || []) {
    const L = Math.hypot(w.bx - w.ax, w.by - w.ay), n = Math.ceil(L / (c * 0.5)) + 1, rr = Math.ceil((w.th / 2 + 3) / c);
    for (let s = 0; s <= n; s++) {
      const x = w.ax + (w.bx - w.ax) * s / n, y = w.ay + (w.by - w.ay) * s / n, ci = Math.round(x / c), cj = Math.round(y / c);
      for (let dj = -rr; dj <= rr; dj++) for (let di = -rr; di <= rr; di++) { const i = ci + di, j = cj + dj; if (i >= 0 && j >= 0 && i < nx && j < ny && Math.hypot(di, dj) * c <= w.th / 2 + 3 + c * 0.5) wall[j * nx + i] = 1; }
    }
  }
  // about -9 to +13 m: a long wander (34 m) and a short one (9 m)
  const off = (x, y) => 24 * (fbm(x / 34 + 3.1, y / 34 - 7.7, 3) - 0.5) + 5 * (vnoise(x / 9 + 11.3, y / 9 + 2.9) - 0.5) + 2;
  const dIn = inn.D.map(d => d - c * 0.5), dOut = out.D.map(d => d - c * 0.5), sd = new Float32Array(N);
  for (let k = 0; k < N; k++) sd[k] = wood[k] ? dIn[k] : -dOut[k];
  return { t, wood, dIn, dOut, sd, near: out.near, wall, off };
}
let EDGE = null;
const edgesOf = t => (EDGE && EDGE.t === t ? EDGE : (EDGE = woodEdges(t)));
// Forest floor at (x, y) as the ragged edge draws it (scene.js buildAlbedo): f, the floor fraction
// the raster gives, moved out under the trees drawn beyond the raster's line and thinned inside
// where the edge is drawn in.
function woodFloor(x, y, f) {
  const E = edgesOf(TER), t = TER, fx = clamp(x / t.cell, 0, t.nx - 1.001), fy = clamp(y / t.cell, 0, t.ny - 1.001), i = Math.floor(fx), j = Math.floor(fy), u = fx - i, v = fy - j, k = j * t.nx + i;
  const S = E.sd, d = lerp(lerp(S[k], S[k + 1], u), lerp(S[k + t.nx], S[k + t.nx + 1], u), v);
  if (d < -22 || d > 14) return f;
  const g = clamp((d + E.off(x, y) + 2) / 4, 0, 1), q = g * g * (3 - 2 * g);
  if (d < 0) return E.wall[Math.round(fy) * t.nx + Math.round(fx)] ? f : Math.max(f, q * 0.85);
  return f * (0.45 + 0.55 * q);
}

let V = null;
// Less snow below a canopy, most noticeably right at the foot of the
// trunk. Use the actual render positions so the litter and shade still
// register when a tree switches to a distant view or the sun is hidden.
function treeWell({data, W, H, ppm}, x, y, height, evergreen, snow) {
  const r = Math.min(5.5,(snow ? .31 : .69)*height)*ppm;
  const a = x*ppm-.5, b = (TER.h-y)*ppm-.5;
  const x0 = Math.max(0,Math.ceil(a-r)), x1 = Math.min(W-1,Math.floor(a+r));
  const y0 = Math.max(0,Math.ceil(b-r)), y1 = Math.min(H-1,Math.floor(b+r));
  for (let j=y0; j<=y1; j++) for (let i=x0; i<=x1; i++) {
    const t = Math.max(0,1-((i-a)**2+(j-b)**2)/(r*r));
    const k = 4*(j*W+i)+(snow ? 1 : 2);
    data[k] = Math.max(data[k],(evergreen || !snow ? 254 : 158)*t*t*t);
  }
}
function buildVegetation(groundZ, hedges, surface, underRoof) {
  disposeVegetation(); autoCanopy();
  const S = season(), Pl = palette(S);
  const variants = [];
  const mk = (name, fn, n, imp, H) => { const out = []; for (let k = 0; k < n; k++) { const seed = 101 + k * 17 + name.length * 1000; const hi = fn(S, Pl, seed, 0), lo = fn(S, Pl, seed, 1), sh = fn(S, Pl, seed, 2); const v = { name, hi, lo, sh, imp, H, idx: variants.length }; variants.push(v); out.push(v); } return out; };
  const oak = mk('oak', (S, P, s, l) => broadleaf(S, P, s, l), 4, true, 16);
  const pine = mk('pine', conifer, 3, true, 18);
  const apple = mk('apple', (S, P, s, l) => broadleaf(S, P, s, l, 'apple'), 3, true, 5.5);
  const shrub = mk('bush', bush, 3, true, 3.5);
  const hedge = mk('hedge', hedgeUnit, 3, false, 2);
  const bocage = mk('bocage', (S, P, s, l) => hedgeUnit(S, P, s, l, 4.2), 3, false, 4.2);
  for (const v of variants) { v.hiGL = meshVAO(v.hi); v.loGL = meshVAO(v.lo); v.shGL = meshVAO(v.sh); v.tris = v.hi.count / 3; v.shTris = v.sh.count / 3; }
  // instances
  const I = { x: [], y: [], z: [], s: [], rk: [], tint: [], seed: [], sx: [], sy: [], sz: [], ang: [], v: [], dense: [] };
  const push = (x, y, s, v, rk, o = {}) => {
    if (v.imp && underRoof?.(x,y,Math.min(2.5,s*v.H*.16))) return;
    if (surface && v.imp && (S.snow || (S.winter && v.name==='apple'))) treeWell(surface,x,y,s*v.H,v.name==='pine',S.snow);
    I.x.push(x); I.y.push(y); I.z.push(groundZ(x, y) - 0.05); I.s.push(s); I.v.push(v.idx); I.rk.push(rk);
    I.tint.push(o.tint ?? 0.88 + 0.24 * h2(Math.round(x * 13), Math.round(y * 7))); I.seed.push(h2(Math.round(x * 7), Math.round(y * 11)));
    I.sx.push(o.sx ?? 1); I.sy.push(o.sy ?? 1); I.sz.push(o.sz ?? 1); I.ang.push(o.ang ?? NaN); I.dense.push(o.dense ? 1 : 0);
  };
  const t = TER, edge = edgesOf(t);
  for (let j = 0; j < t.ny; j++) for (let i = 0; i < t.nx; i++) {
    const k = j * t.nx + i;
    let vh = t.vegH[k], vk = t.vegK[k] * 1000, densK = 1, sK = 1;
    const r = h2(i * 7 + 1, j * 13 + 5), pick = arr => arr[Math.floor(h2(i, j * 7 + 3) * arr.length)], rk = Math.floor(h2(i * 3, j * 5 + 1) * 4);
    let x = (i + h2(i, j * 3) - 0.5) * t.cell, y = (j + h2(i * 5, j) - 0.5) * t.cell;
    // a wood's edge drawn ragged (decoration): it wanders in and out of the raster's line along a
    // noise field (thinned up to ~9 m in, scattered trees up to ~13 m out), with a fringe of scrub
    const e = edge.off(x, y), dIn = edge.dIn[k], dOut = edge.dOut[k];
    if (edge.wood[k] && dIn < -e) { densK = 0.3; sK = 0.75; } // drawn thinned, not cleared: the sim's wood is there
    else if (!edge.wood[k] && vh < 0.5 && !edge.wall[k] && dOut < 20) {
      const nk = edge.near[k];
      if (nk >= 0 && dOut < e) { vh = t.vegH[nk]; vk = t.vegK[nk] * 1000; densK = 0.25 + 0.4 * (1 - dOut / e); sK = 0.7 + 0.2 * (1 - dOut / e); }
      else if (nk >= 0 && dOut < e + 5 && !S.snow) { if (r < 0.16) { const v = pick(shrub); push(x, y, (2 + 1.2 * h2(i, j + 9)) / v.H, v, rk); } continue; }
    }
    if (vh < 2.5) continue;
    if (vh < 4.5) { // scrub
      if (r > clamp(vk / 80, 0.3, 0.75)) continue;
      const v = pick(shrub); push(x, y, vh / v.H * (0.75 + 0.5 * h2(i, j + 9)), v, rk); continue;
    }
    if (vh < 6.5 && vk <= 60) { // orchard: rows on an 8 m grid
      if (i % 2 || j % 2 || r > 0.93) continue;
      x = i * t.cell + (h2(i, j + 31) - 0.5) * 0.6; y = j * t.cell + (h2(i + 31, j) - 0.5) * 0.6;
      const v = pick(apple); push(x, y, vh / v.H * (0.85 + 0.3 * h2(i, j + 2)), v, rk); continue;
    }
    const thicket = vh < 9 && vk >= 200, dens = (thicket ? 0.95 : clamp(vk / 120, 0.35, 1) * (vh >= 8 ? 0.62 : 0.8)) * densK;
    if (r > dens) continue;
    if (x < 0.5 || y < 0.5 || x > t.w - 0.5 || y > t.h - 0.5) continue;
    const con = thicket ? h2(i + 3, j) < 0.85 * Math.max(S.conifer, 0.5) + 0.15 : h2(i + 3, j) < S.conifer;
    const v = con ? pick(pine) : pick(oak);
    push(x, y, vh / v.H * sK * (con ? 0.8 + 0.35 * h2(i, j + 2) : 0.75 + 0.4 * h2(i, j + 2)), v, rk, { dense: (vh >= 9 || thicket) && densK === 1 });
  }
  // hedges: sections along each Hedge wall, on its bank; hedgerow trees in the thick ones. A thick
  // hedge (1.4 m or more: the replay's Normandy bocage and hedgerows) is drawn as bocage: an earth
  // bank of 1-1.6 m with 3-5 m of coppice growth on it, varying along its length, and a standard
  // tree every 8-10 m (Doubler 1988; the replay's hedge height is the sim's, kept as a floor).
  for (const w of hedges) {
    const dx = w.bx - w.ax, dy = w.by - w.ay, L = Math.hypot(dx, dy); if (L < 0.5) continue;
    const boc = w.th >= 1.4, set = boc ? bocage : hedge, H0 = set[0].H;
    const n = Math.max(1, Math.round(L / 2.6)), ang = Math.atan2(dy, dx), bank = w.bank;
    const ux = dx / L, uy = dy / L;
    for (let k = 0; k < n; k++) {
      const tt = (k + 0.5) / n, x = w.ax + dx * tt, y = w.ay + dy * tt, v = set[Math.floor(h3(Math.round(w.ax), Math.round(w.ay), k) * set.length)];
      const flip = h2(k, Math.round(w.ax + w.ay)) < 0.5 ? Math.PI : 0;
      const grow = boc ? Math.max(w.hgt - bank, 3 + 2 * vnoise(x / 11 + 0.37, y / 11 + 5.1)) : Math.max(0.6, w.hgt - bank);
      const spread = boc ? .72 + .65*vnoise(x/4+21,y/4-12) : .85;
      const lean = boc ? (vnoise(x/6-20,y/6+7)-.5)*.56 : 0;
      push(x-uy*lean, y+ux*lean, 1, v, 0, { sx: L / n / 2.8 * 1.15, sy: w.th * spread / 1.2,
        sz: grow / H0 * (.83 + .34*h2(k, 3)), ang: ang + flip + (h2(k,4)-.5)*.32 });
      I.z[I.z.length - 1] += bank;
    }
    const gap = boc ? 9 : 40;
    for (let d = gap * h2(Math.round(w.ax), 9); d < L; d += gap * (0.75 + 0.5 * h2(Math.round(d), Math.round(w.ay)))) {
      if (boc && h2(Math.round(d), 41) < 0.12) continue; // a felled one
      const x = w.ax + ux * d, y = w.ay + uy * d, oakv = oak[Math.floor(h2(Math.round(d), 77) * oak.length)];
      push(x, y, (boc ? 12 : 10) / oakv.H * (0.7 + 0.55 * h2(Math.round(d), 5)), oakv, Math.floor(h2(Math.round(d), 3) * 4));
      I.z[I.z.length - 1] += boc ? bank * 0.8 : 0;
    }
  }
  const n = I.x.length, A = {};
  for (const key in I) A[key] = Float32Array.from(I[key]);
  // tiles of 64 m for culling
  const TS = 64, tw = Math.ceil(t.w / TS) + 1, th = Math.ceil(t.h / TS) + 1, tiles = Array.from({ length: tw * th }, () => []);
  for (let q = 0; q < n; q++) tiles[clamp(Math.floor(A.y[q] / TS), 0, th - 1) * tw + clamp(Math.floor(A.x[q] / TS), 0, tw - 1)].push(q);
  V = { S, variants, A, n, tiles: tiles.map(a => Uint32Array.from(a)), TS, tw, th, leaf: leafTexture(), sel: new Uint32Array(n), key: new Float32Array(n), cls: new Uint8Array(n), imp: new Batch(256, true), counts: [], shadowCounts: [] };
  V.impTex = captureImpostors(V);
  let tris = 0, sht = 0; for (const v of variants) { tris = Math.max(tris, v.tris); sht = Math.max(sht, v.shTris); }
  console.log(`vegetation: ${n} plants (${variants.length} variants, up to ${Math.round(tris)} triangles, ${Math.round(sht)} as shadow casters), season ${S.winter ? 'winter' : S.autumn ? 'autumn' : S.shattered ? 'shattered' : 'summer'}${S.snow ? ' snow' : ''}`);
  return n;
}

// ---------------------------------------------------------------------------------------------
// Per frame: cull, choose the level of each plant, fill the instance buffer (3D: per variant, in
// two blocks, full meshes then light meshes) and the impostor batch.
// Graceful degradation: the full-mesh budget follows the frame time (time between two calls):
// cut by a tenth (by half when a frame takes over 200 ms) while frames take over 50 ms, grown back
// while under 25 ms. ?veg3d= fixes it.
const ADAPT = { last: 0, ema: 0, k: 1, fixed: Q.has('veg3d') };
function adapt() {
  if (!playing) { ADAPT.last = 0; return; }
  const now = performance.now(), dt = ADAPT.last ? now - ADAPT.last : 0; ADAPT.last = now;
  if (!dt || ADAPT.fixed) return;
  if (document.hidden || dt > 20000) { ADAPT.last = 0; return; } // the tab was away
  ADAPT.ema = ADAPT.ema ? ADAPT.ema * 0.8 + dt * 0.2 : dt;
  if (ADAPT.ema > 50) ADAPT.k = Math.max(0, ADAPT.k * (dt > 200 ? 0.5 : 0.9) - (ADAPT.k < 0.08 ? 0.02 : 0)); // very slow (software GL): impostors only within a few frames
  else if (ADAPT.ema < 25) ADAPT.k = Math.min(1, ADAPT.k * 1.05 + 0.01);
}
function vegPreFrame() {
  if (!V || !VEG.on) return;
  adapt();
  const A = V.A, W = cam.W, H = cam.H, z = cam.zoom, cp = Math.cos(TUNE.pitch), sp = Math.sin(TUNE.pitch);
  const marg = 30 * z;
  // ground rectangle in view (generous), in tiles
  const halfW = W / 2 / z, halfD = H / 2 / z / sp;
  const R = cam.field ? 720 + cam.distance : Math.hypot(halfW, halfD) + 30;
  const t0x = clamp(Math.floor((cam.tx - R) / V.TS), 0, V.tw - 1), t1x = clamp(Math.floor((cam.tx + R) / V.TS), 0, V.tw - 1);
  const t0y = clamp(Math.floor((cam.ty - R) / V.TS), 0, V.th - 1), t1y = clamp(Math.floor((cam.ty + R) / V.TS), 0, V.th - 1);
  const cuts = VEG.cuts, dpr = Math.min(2, window.devicePixelRatio || 1);
  // Sunlight can reach the visible ground from behind the camera. Keep a
  // separate caster list in light space so distant trees do not enter the
  // high-detail shadow pass, or compete for the on-screen mesh budget.
  const casters = V.casters ??= new Uint32Array(V.sel.length);
  const Lm = SHM.M;
  let nCast = 0, nVis = 0, nCand = 0; const sel = V.sel, key = V.key, cls = V.cls;
  const forceAll3D = VEG.mode === 2;
  for (let ty = t0y; ty <= t1y; ty++) for (let tx = t0x; tx <= t1x; tx++) {
    const L = V.tiles[ty * V.tw + tx];
    for (let m = 0; m < L.length; m++) {
      const q = L[m], v = V.variants[A.v[q]], hgt = v.H * A.s[q] * A.sz[q];
      if (v.imp && TUNE.vegDensity < 1 && fract(A.seed[q] * 13.7) > TUNE.vegDensity) continue; // fewer trees (Quality plate); hedges whole
      const [sx, sy] = project(A.x[q], A.y[q], A.z[q]);
      const scale = pixelsPerMetre(A.x[q],A.y[q],A.z[q]), top = sy - hgt*cp*scale;
      const border = cam.field ? (2+hgt*.72)*scale : marg+hgt*.4*z;
      if (cam.field && SHM.on) {
        const x=A.x[q], y=A.y[q], z=A.z[q]+hgt*.5;
        const margin=1+(hgt*.92+1.5)/SHM.ext;
        if (Math.abs(x*Lm[0]+y*Lm[4]+Lm[12]) < margin &&
            Math.abs(x*Lm[1]+y*Lm[5]+z*Lm[9]+Lm[13]) < margin) casters[nCast++] = q;
      }
      if (sx < -border || sx > W+border || top > H+border || sy < -border) continue;
      if (!cam.field && SHM.on) casters[nCast++] = q;
      sel[nVis++] = q;
      const px = hgt * scale;
      let c; // 0 hi mesh, 1 lo mesh, 2 impostor
      if (!v.imp) c = px * 0.5 > 26 ? 0 : 1;
      else if (forceAll3D) c = px > 60 ? 0 : 1;
      else if (px < TUNE.vegImpPx) c = 2;
      else {
        let near = false;
        for (let k = 0; k < 2; k++) { const o = k * 4; if (cuts[o + 3] > 0) { const ccx = cuts[o] / dpr, ccy = H - cuts[o + 1] / dpr, rr = cuts[o + 2] / dpr + hgt * 0.45 * z; const my = (sy + top) / 2; if ((sx - ccx) ** 2 + (my - ccy) ** 2 < rr * rr) near = true; } }
        c = 3; key[nCand++] = near ? -1 : cam.field ? Math.abs(depth(A.x[q],A.y[q],A.z[q])) : (sx - W / 2) ** 2 + ((sy + top) / 2 - H / 2) ** 2; // candidate for a full mesh
        if (near) c = 4;
      }
      cls[q] = c;
    }
  }
  // the TUNE.vegMax3D candidates nearest the middle (and all near a cut) as full meshes
  let lim = Infinity;
  const budget = Math.round(TUNE.vegMax3D * ADAPT.k);
  if (nCand > budget) { const k2 = key.slice(0, nCand).sort(); lim = budget > 0 ? k2[budget - 1] : -Infinity; }
  // pass 2: bucket by variant and level; candidates over the limit become impostors
  const nv = V.variants.length, cnt = new Int32Array(nv * 2), list = [];
  let ci = 0, imp = V.imp; imp.clear();
  for (let m = 0; m < nVis; m++) {
    const q = sel[m]; let c = cls[q];
    if (c >= 3) { const kk = key[ci++]; c = kk <= lim ? 0 : 2; cls[q] = c; }
    if (c < 2) cnt[A.v[q] * 2 + c]++;
  }
  const start = new Int32Array(nv * 2); let tot = 0;
  for (let b = 0; b < nv * 2; b++) { start[b] = tot; tot += cnt[b]; }
  const D = instData(tot + nCast), fill = start.slice(), yaw0 = cam.yaw0;
  for (let m = 0; m < nVis; m++) {
    const q = sel[m], c = cls[q], v = V.variants[A.v[q]];
    const ang = Number.isNaN(A.ang[q]) ? yaw0 + A.rk[q] * Math.PI / 2 : A.ang[q];
    if (c === 2) { // impostor: the cell of this tree's quarter turn relative to the camera
      const r = ((Math.round((ang - cam.yaw) / (Math.PI / 2)) % 4) + 4) % 4;
      const overhead = V.S.winter && cam.field && TUNE.pitch>.94;
      const ce = v.cells[V.S.winter ? (r%2)+(overhead ? 2 : 0) : r];
      // The capture has no self shadows from other boughs. Compensate
      // for their average shade at the transition to the full tree.
      const S = ce.wm * A.s[q], tn = A.tint[q]*(overhead && v.name==='pine' ? .72 : 1), hh = (fract(A.seed[q] * 7.31) - 0.5) * 0.12;
      // Centre the high view at crown height. A quad anchored on the
      // ground would hide its near half under the snow.
      const lift = overhead ? v.H*.57*A.s[q] : 0;
      const anchor = ce.anchor + lift*Math.cos(aerialPitch)/S;
      // A leafless branch covers a small fraction of a distant texel.
      // A lower cutoff preserves the crown instead of just the trunk.
      const cutoff = V.S.winter && v.name!=='pine' ? .24 : .45;
      imp.push(A.x[q], A.y[q], A.z[q]+lift, ce.ox, S, S, anchor, 0, ce.u0, ce.v0, ce.u1, ce.v1, tn * (1 + hh), tn, tn * (1 - hh), cutoff);
      continue;
    }
    const o = fill[A.v[q] * 2 + c]++ * IST;
    D[o] = A.x[q]; D[o + 1] = A.y[q]; D[o + 2] = A.z[q]; D[o + 3] = A.s[q];
    D[o + 4] = Math.cos(ang); D[o + 5] = Math.sin(ang); D[o + 6] = A.tint[q]; D[o + 7] = A.seed[q];
    D[o + 8] = A.sx[q]; D[o + 9] = A.sy[q]; D[o + 10] = A.sz[q]; D[o + 11] = 0;
  }
  // Shadow instances follow the visible meshes.
  let sh = 0; V.shadowFirst = tot; V.shadowCounts = new Int32Array(nv); V.shadowStart = new Int32Array(nv);
  if (SHM.on) {
    const sc = new Int32Array(nv); for (let m = 0; m < nCast; m++) sc[A.v[casters[m]]]++;
    let acc = tot; for (let b = 0; b < nv; b++) { V.shadowStart[b] = acc; acc += sc[b]; }
    const f2 = V.shadowStart.slice();
    for (let m = 0; m < nCast; m++) {
      const q = casters[m], o = f2[A.v[q]]++ * IST, ang = Number.isNaN(A.ang[q]) ? yaw0 + A.rk[q] * Math.PI / 2 : A.ang[q];
      D[o] = A.x[q]; D[o + 1] = A.y[q]; D[o + 2] = A.z[q]; D[o + 3] = A.s[q]; D[o + 4] = Math.cos(ang); D[o + 5] = Math.sin(ang); D[o + 6] = 1; D[o + 7] = A.seed[q]; D[o + 8] = A.sx[q]; D[o + 9] = A.sy[q]; D[o + 10] = A.sz[q]; D[o + 11] = 0;
    }
    V.shadowCounts = sc; sh = nCast;
  }
  gl.bindBuffer(gl.ARRAY_BUFFER, instBuf); gl.bufferData(gl.ARRAY_BUFFER, D.subarray(0, (tot + sh) * IST), gl.STREAM_DRAW);
  imp.upload();
  V.counts = cnt; V.start = start;
  let n3 = 0; for (let b = 0; b < nv; b++) n3 += cnt[b * 2];
  VEG.stats = `${nVis} plants in view: ${n3} full meshes, ${tot - n3} light, ${imp.n} impostors`;
}
const fract = x => x - Math.floor(x);

let grove;
function leafAtlas() {
  if (!cam.field || !foliage.leaves) return V.leaf;
  if (grove === undefined) {
    try { grove = leafTexture(foliage.leaves); }
    catch (e) { // Some browsers restrict canvas pixel reads.
      console.warn('Using procedural leaves', e);
      grove = null;
    }
  }
  return grove || V.leaf;
}
function treeUniforms(p) {
  bindSurfaces(p);
  gl.uniform3fv(p.u.u_sunCol, BIO.sun); gl.uniform3fv(p.u.u_amb, BIO.amb);
  gl.uniform1f(p.u.u_snow, BIO.snow ? 1 : 0);
  gl.activeTexture(gl.TEXTURE0 + LEAF_UNIT); gl.bindTexture(gl.TEXTURE_2D, leafAtlas()); gl.uniform1i(p.u.u_leaf, LEAF_UNIT); gl.activeTexture(gl.TEXTURE0);
  bindShadow(p);
}
const view = () => [-camF[0] * Math.cos(TUNE.pitch), -camF[1] * Math.cos(TUNE.pitch), Math.sin(TUNE.pitch)];
// Main pass: called where the scenery sprites were drawn (frame.js: SCENE.static.sb.draw()), with
// the sprite program bound and alpha to coverage on; restores the sprite program after.
function drawVegetation() {
  if (!V || !VEG.on) return;
  const P = progs(), p = P.tree;
  gl.useProgram(p.p); gl.uniformMatrix4fv(p.u.u_vp, false, VP); treeUniforms(p);
  gl.uniform3fv(p.u.u_sun, sunDir); gl.uniform3fv(p.u.u_view, view());
  gl.uniform1i(p.u.u_mode, VEG.mode); gl.uniform1i(p.u.u_msaa, MSAA ? 1 : 0); gl.uniform4fv(p.u.u_cut, VEG.cuts);
  const wd = M.meta.wind || [2, 0];
  gl.uniform2f(p.u.u_wind, Math.min(1, Math.hypot(wd[0], wd[1]) / 4 + 0.35), tNow);
  gl.uniform4fv(p.u.u_flash, SCENE.flash || [0, 0, 0, 0]);
  haze(p);
  const nv = V.variants.length, trunks = VEG.mode === 2;
  for (let b = 0; b < nv; b++) {
    const v = V.variants[b];
    drawInstanced(v.hiGL, V.start[b * 2], V.counts[b * 2], trunks);
    drawInstanced(v.loGL, V.start[b * 2 + 1], V.counts[b * 2 + 1], trunks);
  }
  gl.bindVertexArray(null);
  if (V.imp.n && !trunks) {
    const q = P.imp; gl.useProgram(q.p);
    gl.uniformMatrix4fv(q.u.u_vp, false, VP); gl.uniform3fv(q.u.u_R, camR); gl.uniform3fv(q.u.u_U, camU);
    gl.activeTexture(gl.TEXTURE0 + IMP_UNIT); gl.bindTexture(gl.TEXTURE_2D, V.impTex); gl.uniform1i(q.u.u_imp, IMP_UNIT); gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(q.u.u_mode, VEG.mode); gl.uniform1i(q.u.u_msaa, MSAA ? 1 : 0); gl.uniform4fv(q.u.u_cut, VEG.cuts); haze(q);
    V.imp.draw();
  }
  gl.bindVertexArray(null);
}
// Soft round shadows under every plant, for when the sun shadow map is off (overview zoom).
function vegBlobShadows(uv) {
  const b = new Batch(Math.max(16, V ? V.n : 16), false);
  if (V) { const A = V.A; for (let q = 0; q < V.n; q++) { const v = V.variants[A.v[q]], s = A.s[q], hgt = v.H * s * A.sz[q], cr = (v.name === 'pine' ? 3.2 : v.name === 'apple' ? 3 : v.name === 'bush' ? 1.9 : v.name === 'hedge' || v.name === 'bocage' ? 1.6 * A.sx[q] : 4.6) * s;
    b.push(A.x[q], A.y[q], A.z[q], hgt * 0.9, cr * 0.8, cr, 0, 0, uv.u0, uv.v0, uv.u1, uv.v1, 1, 1, 1, A.dense[q] ? 0.14 : v.name === 'pine' ? 0.4 : 0.48); } } // in a wood they overlap: lighter
  b.upload(); return b;
}
// Shadow pass (shadow.js renderShadow): light meshes of every plant in view.
function drawVegShadow(LM) {
  if (!V || !VEG.on || !V.shadowCounts) return;
  const p = progs().depth; gl.useProgram(p.p); gl.uniformMatrix4fv(p.u.u_vp, false, LM);
  gl.activeTexture(gl.TEXTURE0 + LEAF_UNIT); gl.bindTexture(gl.TEXTURE_2D, leafAtlas()); gl.uniform1i(p.u.u_leaf, LEAF_UNIT); gl.activeTexture(gl.TEXTURE0);
  const wd=M.meta.wind || [2,0];
  gl.uniform3fv(p.u.u_leafSun, cam.field ? sunDir : [0,0,0]);
  gl.uniform2f(p.u.u_wind, cam.field ? Math.min(1,Math.hypot(...wd)/4+.35) : 0, tNow);
  // Once shadow texels span ten centimetres, individual sprays no
  // longer resolve. Keep the shape of each pine without its fine twigs.
  const coarse = cam.field && V.S.snow && SHM.ext*2*SHM.texel>.10;
  for (const [b,v] of V.variants.entries()) {
    const mesh = !cam.field ? v.shGL : coarse && v.name==='pine' ? v.loGL : v.hiGL;
    drawInstanced(mesh, V.shadowStart[b], V.shadowCounts[b], VEG.mode === 2);
  }
  gl.bindVertexArray(null);
}
function disposeVegetation() {
  if (!V) return;
  for (const v of V.variants) for (const m of [v.hiGL, v.loGL, v.shGL]) { gl.deleteVertexArray(m.vao); gl.deleteBuffer(m.buf); }
  gl.deleteTexture(V.leaf); gl.deleteTexture(V.impTex); V.imp.dispose(); V = null;
}
const vegCount = () => V ? V.n : 0;

export { VEG, buildVegetation, woodFloor, disposeVegetation, drawVegShadow, drawVegetation, vegBlobShadows, vegCount, vegPreFrame };
