// Models: a mesh for each vehicle, built once from the replay's hull and turret boxes and its
// type (pack platforms.toml), in three parts drawn with their own transforms (vehicles.js):
//   hull   (hull frame: x forward from the hull centre, y left, z up from the ground), with the
//          running gear (wheels turn with the distance run; track links scroll, meshVS / meshFS)
//   turret (turret frame: from the ring on the hull roof, turned with the turret)
//   gun    (gun frame: from the mount, x along the bore; recoils)
// Vehicle types with custom models include the R35, H39, D2, B1 bis, Sherman, Pz.Kpfw. IV, Panther, StuG III,
// postwar armour including the BMP and Bradley, and the rhomboid tanks of 1916-18.
import { MeshBuilder, Rx, Ry, Rz, T, add, freeVAO, meshVAO, mul34 } from './mesh.js';
import { h2 } from './math.js';
import { buildGunModel } from './atguns.js';
import { modernHull, modernTurret, skirtPanels, turretStores } from './modern-armour.js';
import { charGear, charHull, apxTurret, lightTankDeck } from './french-armour.js';
const D2R = Math.PI / 180;
// Colours: paint parts carry a grey factor (the paint itself is a uniform: nation and scheme).
const P1 = [1, 1, 1], P9 = [0.9, 0.9, 0.9], P8 = [0.78, 0.78, 0.78], P6 = [0.6, 0.6, 0.6];
const STEEL = [0.27, 0.26, 0.24], DARK = [0.06, 0.06, 0.055], RUB = [0.11, 0.105, 0.1], TRK = [0.33, 0.31, 0.29];
const CANVAS = [0.44, 0.41, 0.3], WOOD = [0.46, 0.34, 0.2], BRASS = [0.5, 0.42, 0.22];
const paint = (mb, cast = 0) => mb.mat(0, cast, 0);

// ---------------------------------------------------------------------------------------------
// Running gear
// The belt round the wheels: circles [{x, z, r}] in travel order (down the front, back along the
// ground, up the rear, forward along the top), the belt outside them. Points on its inner face
// with the outward normal (x-z plane, side view).
function beltPath(C, step = 12) {
  const n = C.length, tan = [];
  for (let i = 0; i < n; i++) {
    const a = C[i], b = C[(i + 1) % n], dx = b.x - a.x, dz = b.z - a.z, L = Math.hypot(dx, dz) || 1, ux = dx / L, uz = dz / L;
    const k = Math.max(-1, Math.min(1, (a.r - b.r) / L)), s = Math.sqrt(1 - k * k);
    tan.push([k * ux - s * uz, k * uz + s * ux]); // normal of the tangent from i to i+1 (left of travel)
  }
  const P = [];
  for (let i = 0; i < n; i++) {
    const c = C[i], nin = tan[(i - 1 + n) % n], nout = tan[i];
    let a0 = Math.atan2(nin[1], nin[0]), a1 = Math.atan2(nout[1], nout[0]);
    let d = a0 - a1; while (d < 0) d += 2 * Math.PI; while (d >= 2 * Math.PI) d -= 2 * Math.PI; // clockwise sweep
    if (d > 1.5 * Math.PI) d -= 2 * Math.PI; // concave (a roller below its neighbours): the short way
    const steps = Math.max(1, Math.ceil(Math.abs(d) / (step * D2R)));
    for (let s = 0; s <= steps; s++) { const a = a0 - d * s / steps; P.push({ p: [c.x + Math.cos(a) * c.r, c.z + Math.sin(a) * c.r], n: [Math.cos(a), Math.sin(a)] }); }
  }
  return P;
}
// Track belt between y0 and y1 (y0 < y1), th thick. Material 3: a = distance round the loop
// (scaled to a whole number of 0.155 m links), b = across the track (-1..1).
function belt(mb, C, y0, y1, th, step) {
  const P = beltPath(C, step), n = P.length, s = [0];
  for (let i = 1; i <= n; i++) { const a = P[i - 1].p, b = P[i % n].p; s.push(s[i - 1] + Math.hypot(b[0] - a[0], b[1] - a[1])); }
  const tot = s[n], k = Math.max(1, Math.round(tot / 0.155)) * 0.155 / tot;
  const V = (q, y, out, nn, ss, b) => mb.vert([q.p[0] + (out ? q.n[0] * th : 0), y, q.p[1] + (out ? q.n[1] * th : 0)], nn, TRK, [3, ss * k, b, 0]);
  for (let i = 0; i < n; i++) {
    const A = P[i], B = P[(i + 1) % n], sa = s[i], sb = s[i + 1];
    const nA = [A.n[0], 0, A.n[1]], nB = [B.n[0], 0, B.n[1]], iA = nA.map(v => -v), iB = nB.map(v => -v), py = [0, 1, 0], my = [0, -1, 0];
    // outer face (grousers), inner face, the two edges
    V(A, y0, 1, nA, sa, -1); V(B, y0, 1, nB, sb, -1); V(B, y1, 1, nB, sb, 1); V(A, y0, 1, nA, sa, -1); V(B, y1, 1, nB, sb, 1); V(A, y1, 1, nA, sa, 1);
    V(A, y1, 0, iA, sa, 1); V(B, y1, 0, iB, sb, 1); V(B, y0, 0, iB, sb, -1); V(A, y1, 0, iA, sa, 1); V(B, y0, 0, iB, sb, -1); V(A, y0, 0, iA, sa, -1);
    V(A, y1, 1, py, sa, 1); V(B, y1, 1, py, sb, 1); V(B, y1, 0, py, sb, 1); V(A, y1, 1, py, sa, 1); V(B, y1, 0, py, sb, 1); V(A, y1, 0, py, sa, 1);
    V(A, y0, 0, my, sa, -1); V(B, y0, 0, my, sb, -1); V(B, y0, 1, my, sb, -1); V(A, y0, 0, my, sa, -1); V(B, y0, 1, my, sb, -1); V(A, y0, 1, my, sa, -1);
  }
}
// A road wheel at (x, z), radius r, from yIn to yOut (the outer face; either side). style:
// 'spoke' (Sherman pressed spokes), 'disc' (dished, Pz III/IV), 'dish' (Panther: large dished disc
// with a bolted rim), 'steel' (no tyre: idler). Turns with the distance run.
function wheel(mb, x, z, r, yIn, yOut, style, n = 14, spin = 1 / r) {
  const sd = Math.sign(yOut - yIn), tyre = style === 'steel' ? 0 : r * 0.16, ri = r - tyre;
  if (tyre) { mb.mat(2); mb.lathe(x, z, [[ri * 0.98, yIn], [r, yIn + sd * 0.012], [r, yOut - sd * 0.012], [ri * 0.98, yOut]], n, RUB, { spin }); }
  paint(mb);
  const rim = style === 'steel' ? [[r, yIn], [r, yOut], [r * 0.86, yOut]] : [[ri, yOut]];
  const dishD = style === 'dish' ? 0.045 : style === 'spoke' ? 0.012 : 0.03;
  // The bolt ring and pressed lip of a disc wheel live in the near
  // fittings. Keep the underlying dish continuous without duplicating them.
  const prof = style === 'disc' ? [...rim, [ri*.54,yOut+sd*.025],
    [r*.242,yOut+sd*.056],[.001,yOut+sd*.061]] : [...rim, [ri * 0.92, yOut + sd * 0.008], [ri * 0.55, yOut + sd * dishD], [r * 0.28, yOut + sd * (dishD + 0.012)], [r * 0.24, yOut + sd * (dishD + 0.05)], [r * 0.12, yOut + sd * (dishD + 0.06)], [0.001, yOut + sd * (dishD + 0.062)]];
  mb.lathe(x, z, prof, n, P9, { spin });
  mb.lathe(x, z, [[ri, yIn], [0.001, yIn]], n, P6, { spin }); // the inner face
  const m0 = mb.m; mb.m = [0, x, z, spin];
  if (style === 'spoke') for (let i = 0; i < 6; i++) { // pressed spokes: ribs from hub to rim
    mb.push(mul34(T(x, yOut + sd * 0.008, z), Ry(i * Math.PI / 3)));
    mb.box(r * 0.26, ri * 0.92, -0.012, 0.012, -0.028, 0.028, P8, 0); mb.pop();
  } else if (style === 'dish') for (let i = 0; i < 12; i++) { // rim bolts
    const a = i / 12 * 2 * Math.PI; mb.push(T(x + Math.cos(a) * ri * 0.88, yOut + sd * 0.012, z + Math.sin(a) * ri * 0.88)); mb.box(-0.012, 0.012, -0.012, 0.012, -0.012, 0.012, P8, 0); mb.pop();
  } else if (style === 'steel') for (let i = 0; i < 6; i++) { // idler spokes
    mb.push(mul34(T(x, yOut - sd * 0.02, z), Ry(i * Math.PI / 3))); mb.box(r * 0.2, r * 0.86, -0.02, 0.02, -0.03, 0.03, P8, 0); mb.pop();
  }
  mb.m = m0;
}
// Drive sprocket: hub, two toothed rings, turned with the track.
function sprocket(mb, x, z, r, yIn, yOut, teeth) {
  const sd = Math.sign(yOut - yIn), spin = 1 / r, w = Math.abs(yOut - yIn);
  paint(mb);
  for (const yf of [0.25, 0.75]) {
    const yc = yIn + sd * w * yf;
    mb.lathe(x, z, [[r * 0.86, yc - sd * 0.025], [r * 0.9, yc], [r * 0.86, yc + sd * 0.025], [r * 0.35, yc + sd * 0.03], [0.001, yc + sd * 0.03]], 16, P9, { spin });
    const m0 = mb.m; mb.m = [0, x, z, spin];
    for (let i = 0; i < teeth; i++) { mb.push(mul34(T(x, yc, z), Ry(i / teeth * 2 * Math.PI))); mb.box(r * 0.84, r * 1.06, -0.022, 0.022, -0.035, 0.035, P8, 0, {bottom:true}); mb.pop(); }
    mb.m = m0;
  }
  mb.lathe(x,z,[[r*.32,yIn],[r*.32,yOut],[r*.293,yOut+sd*.041],
    [r*.19,yOut+sd*.065],[.001,yOut+sd*.066]],12,P8,{spin}); // final drive hub
}
// Running gear of one side: wheels, rollers, sprocket, idler and the belt. G: {th (track
// thickness), tw (track width), y0 (inner edge, positive: left side), wheels: [{x, r, dual, inner}],
// style, rollers: [{x, z, r}], spr: {x, z, r, teeth}, idl: {x, z, r}, topRun (wheels carry the top run)}.
function trackLoop(G) {
  const wz = r => G.th+r;
  const drive = { ...G.spr, r: G.spr.r * 0.92 };
  const circles = [G.rearDrive ? G.idl : drive];
  for (const w of G.wheels) circles.push({ x: w.x, z: wz(w.r), r: w.r });
  circles.push(G.rearDrive ? drive : G.idl);
  if (G.rollers) for (const q of G.rollers.slice().reverse()) circles.push({ x: q.x, z: q.z, r: q.r });
  else for (const w of G.wheels.slice().reverse()) circles.push({ x: w.x, z: wz(w.r), r: w.r }); // the top run rests on the wheels
  return circles;
}
function runningGear(mb, G, sd, simple = false) {
  const yi = sd * G.y0, yo = sd * (G.y0 + G.tw), yc = (yi + yo) / 2, wz = r => G.th + r;
  const circles=trackLoop(G), drive=G.rearDrive ? circles[G.wheels.length+1] : circles[0];
  belt(mb, circles, Math.min(yi, yo), Math.max(yi, yo), G.th, simple ? 30 : 12);
  if (simple) {
    for (const w of [...G.wheels.map(w => ({ ...w, z: wz(w.r) })), drive, G.idl]) {
      const edge = yo - sd * (0.04 + (w.inner ? G.tw * 0.36 : 0));
      paint(mb);
      mb.lathe(w.x, w.z, [[w.r, yi], [w.r, edge], [0, edge]], 8, P6);
    }
    return;
  }
  // wheels: outer face just inside the belt's edge; duals have a twin on the inner half
  const gap = 0.02;
  for (const w of G.wheels) {
    const z = wz(w.r);
    if (G.covered) {
      // On the long French bogie trains only a small arc is visible
      // under the armoured side. Model the steel rim and axle together.
      const r=w.r, edge=yo-sd*.041;
      mb.mat(0).lathe(w.x,z,[[r,yi],[r,edge],[r*.45,edge],
        [r*.38,edge+sd*.031],[0,edge+sd*.031]],10,P6,{spin:1/r});
    } else if (w.dual) {
      wheel(mb, w.x, z, w.r, yc + sd * gap, yo - sd * 0.02, G.style);
      // The narrow gap and second tyre are visible end-on, but the
      // inboard wheel needs no individual hub bevels or relief holes.
      const r=w.r, y=yi+sd*.02;
      mb.mat(2).lathe(w.x,z,[[r,yc-sd*gap],[r,y],[.83*r,y]],10,RUB,{spin:1/r});
      paint(mb);
      mb.lathe(w.x,z,[[.83*r,y],[.001,y]],10,P6,{spin:1/r});
    }
    else { const off = w.inner ? -G.tw * 0.36 : 0; wheel(mb, w.x, z, w.r, yi + sd * (0.03 + Math.max(0, -off) * 0), yo - sd * 0.03 + sd * off, G.style); }
  }
  if (G.rollers && !G.skirts) for (const q of G.rollers) {
    const d=sd*G.tw*.24;
    mb.mat(2).lathe(q.x,q.z,[[.001,yc-d],[q.r,yc-d],[q.r,yc+d],[.001,yc+d]],10,RUB,{spin:1/q.r});
  }
  sprocket(mb, G.spr.x, G.spr.z, G.spr.r, yi, yo, G.spr.teeth);
  wheel(mb, G.idl.x, G.idl.z, G.idl.r, yi + sd * 0.03, yo - sd * 0.03, G.idlStyle || 'steel');
}

// Closest detail only. Raise a grouser and pin at every actual link on
// the same closed belt as the scroll material. Each vertex carries the
// displacement to the next link so meshVS can advance the entire chain
// using only replay distance, with no mesh updates or additional draws.
export function trackShoes(mesh,G,contour=beltPath(trackLoop(G))) {
  const P=[...contour,contour[0]], s=[0];
  for (let i=1;i<P.length;i++) {
    const a=P[i-1].p, b=P[i].p;
    s.push(s[i-1]+Math.hypot(b[0]-a[0],b[1]-a[1]));
  }
  const len=s.at(-1), n=Math.round(len/.155);
  let k=1;
  const steps=Array.from({length:n},(_,j)=>{
    const d=(j+.5)*len/n;
    while (s[k]<d) k++;
    const a=P[k-1], b=P[k], t=(d-s[k-1])/(s[k]-s[k-1]);
    const mix=(x,y)=>x+(y-x)*t;
    const nx=mix(a.n[0],b.n[0]), nz=mix(a.n[1],b.n[1]);
    const x=mix(a.p[0],b.p[0]), z=mix(a.p[1],b.p[1]);
    return {nx,nz,point:(u,v)=>[x+u*nz+(G.th+v)*nx,z-u*nx+(G.th+v)*nz]};
  });
  const w=G.tw*.47;
  for (let i=0;i<n;i++) {
    const a=steps[i], b=steps[(i+1)%n];
    const bar=(u,v,y) => {
      const [x,z]=a.point(u,v), next=b.point(u,v);
      return [[x,y,z],[1,next[0]-x,next[1]-z,-1]];
    };
    const quad=(A,B,C,D,normal,col)=>{
      for (const [p,m] of [A,B,C,A,C,D]) mesh.vert(p,normal,col,m);
    };
    for (const side of [-1,1]) {
      const y=side*(G.y0+G.tw*.5), y0=y-w, y1=y+w;
      const A=bar(-.023,.019,y0), B=bar(.023,.019,y0), C=bar(.023,.019,y1), D=bar(-.023,.019,y1);
      quad(A,B,C,D,[a.nx,0,a.nz],TRK);
      quad(bar(-.032,-.006,y0),A,D,bar(-.032,-.006,y1),[-a.nz,0,a.nx],STEEL);
      quad(B,bar(.032,-.006,y0),bar(.032,-.006,y1),C,[a.nz,0,-a.nx],STEEL);
      const edge=side*(G.y0+G.tw+.009);
      quad(bar(-.07,-.036,edge),bar(-.05,-.057,edge),bar(-.029,-.036,edge),bar(-.05,-.015,edge),[0,side,0],DARK);
    }
  }
}

// Body fittings and markings vary per WWII vehicle. The wheel and track meshes
// depend only on the dimensions and configuration of its running gear.
function sharedGear(cache, kind, G, addDetails) {
  const key = JSON.stringify([kind, G]);
  let gear = cache.get(key);
  if (!gear) {
    const build = simple => {
      const mesh = new MeshBuilder(4096);
      for (const side of [-1, 1]) {
        runningGear(mesh, G, side, simple);
        if (!simple) addDetails?.(mesh, side, G);
      }
      return meshVAO(mesh.data());
    };
    gear = { config: G, base: build(true), near: null, buildNear: () => build(false) };
    cache.set(key, gear);
  }
  return gear;
}

// ---------------------------------------------------------------------------------------------
// Shape helpers
// A ring (counter-clockwise from above) of a hull or casemate at height z: front xf, rear xr,
// half width w, corners chamfered by c.
const ring = (z, xf, xr, w, c = 0.03, rear = c) => [[xf, -w + c], [xf, w - c], [xf - c, w], [xr + rear, w], [xr, w - rear], [xr, -w + rear], [xr + rear, -w], [xf - c, -w]].map(p => [p[0], p[1], z]);
// Bevelled block whose front, rear and half width vary with height: F(z) -> [xf, xr, w].
function block(mb, z0, z1, F, col, b = 0.025, { top = true, bottom = true, topCol = col } = {}) {
  const r = (z, i) => { const [xf, xr, w] = F(z); return ring(z, xf - i, xr + i, w - i, 0.03); };
  mb.loft([r(z0, b), r(z0 + b, 0), r(z1 - b, 0), r(z1, b)], col, { top, bottom, topCol });
}
// A smooth cast body (turret, cupola): rings of a rounded outline (superellipse, rounder at the
// front) at heights; rows [z, front radius, rear radius, w] in metres;
// e: exponents [front, rear].
function castBody(mb, rows, col, e = [2.4, 3.2], n = 32, { top = true } = {}) {
  const R = rows.map(([z, xf, xr, w]) => Array.from({ length: n }, (_, i) => {
    const a = i / n * 2 * Math.PI, c = Math.cos(a), s = Math.sin(a), p = c >= 0 ? e[0] : e[1];
    return [Math.sign(c) * Math.pow(Math.abs(c), 2 / p) * (c >= 0 ? xf : xr), Math.sign(s) * Math.pow(Math.abs(s), 2 / p) * w, z];
  }));
  mb.smooth(R, col, { top });
}
// A plate laid on a slope: frame at p, tilted so local z is the plate's normal (pitched by a about y).
const onSlope = (x, y, z, a) => mul34(T(x, y, z), Ry(a));
// Machine gun (barrel along +x from the origin): receiver, barrel or jacket.
function mg(mb, len, jacket = 0.022, col = DARK) { mb.mat(1); mb.box(-0.3, 0.02, -0.04, 0.04, -0.05, 0.05, col, 0.01); mb.tube([0, 0, 0], [len, 0, 0], jacket, jacket * 0.9, 6, col); }
function periscope(mb, x, y, z, a = 0) { mb.push(mul34(T(x, y, z), Rz(a))); paint(mb); mb.box(-0.07, 0.07, -0.09, 0.09, 0, 0.09, P8, 0.012); mb.mat(5); mb.box(0.06, 0.075, -0.07, 0.07, 0.03, 0.075, P1, 0.004); mb.pop(); }
// Discs start in the x-z plane. Turn their face towards the nose.
function frontDisc(mb, x, y, z, radius, col) {
  mb.push(mul34(T(x,y,z),Rz(-Math.PI/2)));
  mb.disc(0,0,0,radius,10,1,col);
  mb.pop();
}
function headlight(mb, x, y, z) { mb.mat(1); mb.tube([x - 0.05, y, z], [x + 0.06, y, z], 0.07, 0.075, 10, DARK); mb.mat(5); frontDisc(mb, x + 0.065, y, z, 0.06, P1); }
// A main gun along +x from the mount: sleeve, tube, muzzle (brake 'double', 'weight', 'thread' or none).
function gunTube(mb, G) {
  mb.mat(0); const L = G.len;
  mb.tube([-0.15, 0, 0], [0.35, 0, 0], G.r * 1.75, G.r * 1.6, 14, P9, { cap0: false });
  mb.tube([0.35, 0, 0], [L, 0, 0], G.r * 1.3, G.r, 14, P9, { cap1: false });
  if (G.collar) {
    const x = L * G.collar;
    mb.tube([x - 0.20, 0, 0], [x + 0.20, 0, 0], G.r * 1.72, G.r * 1.59, 14, P8);
  }
  if (G.jacket) {
    // Stepped thermal sleeve, bands and a reinforced muzzle.
    for (const t of [.102, .292, .732, .913]) {
      const r = G.r * (1.39 - .28 * t), x = L * t;
      mb.tube([x-.018,0,0],[x+.018,0,0],r,r,12,P6);
    }
    mb.tube([L-.21,0,0],[L,0,0],G.r*1.15,G.r*1.23,14,P8,{cap1:false});
    mb.box(L-.163,L-.069,-.028,.028,G.r,G.r+.049,P6,0);
  } else if (G.brake === 'flash') {
    mb.mat(1).tube([L-.136,0,0],[L,0,0],G.r*1.47,G.r*1.7,10,STEEL,{cap1:false});
  } else if (G.brake === 'double') { // two-baffle muzzle brake
    mb.tube([L - 0.02, 0, 0], [L + 0.4, 0, 0], G.r * 1.7, G.r * 1.7, 14, P8, { rings: [[0, G.r * 1.45], [0.05, G.r * 1.8], [0.4, G.r * 1.8], [0.45, G.r * 1.45], [0.55, G.r * 1.45], [0.6, G.r * 1.8], [0.95, G.r * 1.8], [1, G.r * 1.55]] });
  } else if (G.brake === 'weight') mb.tube([L - 0.32, 0, 0], [L, 0, 0], G.r * 1.25, G.r * 1.25, 14, P8, { rings: [[0, G.r], [0.1, G.r * 1.3], [0.9, G.r * 1.3], [1, G.r * 1.2]] });
  else if (G.brake === 'thread') mb.tube([L - 0.12, 0, 0], [L, 0, 0], G.r * 1.15, G.r * 1.15, 14, P8);
  else mb.tube([L - 0.04, 0, 0], [L, 0, 0], G.r * 1.1, G.r * 1.1, 14, P8, { cap1: false });
  mb.mat(1); const tip = L + (G.brake === 'double' ? 0.4 : 0);
  frontDisc(mb, tip+.002,0,0,G.r*.62,DARK);
}
// stowage: tarp roll, boxes, cans (seeded per vehicle)
function stowage(mb, k, x0, x1, y0, y1, z, us) {
  // Keep each load in a lane, clear of its neighbours and the turret.
  const n = Math.max(1,Math.floor((x1-x0)/.39));
  const canvas = us ? [.339,.319,.201] : CANVAS;
  for (let i=0;i<n;i++) {
    const pick=h2(k,100+i), x=x0+(x1-x0)*(i+.5)/n;
    const y=(y0+y1)*.5+(y1-y0)*(h2(k,120+i)-.5)*.568;
    const c=canvas.map(t=>t*(.83+.24*h2(k,130+i)));
    mb.push(T(x,y,z)).push(Rz((h2(k,33+i)-.5)*.086));
    if (pick < .44) {
      mb.mat(6).tube([0,-.445,.134],[0,.445,.134],.14,.138,8,c,
        {rings:[[0,.112],[.074,.147],[.226,.134],[.555,.157],[.776,.13],[.926,.146],[1,.108]]});
      for (const a of [-.244,.244]) mb.tube([0,a-.021,.134],[0,a+.021,.134],.144,.144,8,STEEL);
    } else if (pick < .78) {
      mb.mat(6).box(-.163,.163,-.293,.293,0,.23,WOOD,.012);
      mb.box(-.169,.169,-.297,.297,.224,.262,WOOD,0);
      for (const a of [-.192,.192]) mb.box(-.174,.174,a-.022,a+.022,0,.266,c,0);
    } else {
      for (const a of [-.131,.131]) {
        mb.mat(9).box(-.156,.156,a-.107,a+.107,0,.363,c,.027);
        mb.box(-.079,.081,a-.037,a+.037,.353,.413,c,0);
        mb.mat(1).tube([.119,a,.349],[.119,a,.391],.029,.027,6,STEEL);
      }
      mb.mat(6).box(-.159,.159,-.243,.243,.177,.216,STEEL,0);
    }
    mb.pop().pop();
  }
}

// ---------------------------------------------------------------------------------------------
// The Renault has a forward arm and two bogies. The Hotchkiss has three
// bogies. Their static suspension links share the wheels' cached mesh.
function lightTankBogie(mb, sd, G) {
  const y = sd * (G.y0 + G.tw - .008);
  const hotchkiss = G.wheels.length===6;
  paint(mb);
  for (const i of hotchkiss ? [0,2,4] : [0,1,3]) {
    const pair = G.wheels.slice(i, !hotchkiss && i===0 ? 1 : i+2);
    const x = pair.length===1 ? pair[0].x - .13 : (pair[0].x + pair[1].x)/2;
    const z = G.th + pair[0].r + .215;
    mb.tube([x, sd*(G.y0-.04), z], [x, y, z], .097, .09, 10, P8);
    for (const w of pair) mb.tube([x, y, z], [w.x, y, G.th+w.r], .068, .045, 7, P8);
    mb.disc(x, y+sd*.005, z, .046, 8, sd, P6);
    if (hotchkiss) {
      const yc=y-sd*.048;
      mb.tube([x-.195,yc,z+.057],[x+.195,yc,z+.057],.059,.059,8,P6);
      for (const s of [-1,1]) {
        const a=x+s*.143;
        mb.box(a-.052,a+.052,yc-.068,yc+.068,z-.034,z+.141,P9,.009);
      }
    }
  }
}

// Renault R35 and Hotchkiss H39 share the APX-R turret. The rounded
// contours that locate impact marks also form the mesh.
function lightTank(H, Tu, v, S, gearCache, close) {
  const { L, W, T:roof, tw, f } = S, w = W/2, n = close ? 32 : 12;
  const range = L/2, rim = w-tw, th = .046;
  const hotchkiss=S.kind==='h39';
  const wheels=hotchkiss ? [.268,.166,.051,-.051,-.166,-.268] : [.29,.143,.017,-.13,-.255];
  const gear = sharedGear(gearCache, S.kind, {
    th, tw, y0:rim, style:'disc',
    wheels:wheels.map(x => ({ x:x*L, r:S.wheels.r, dual:true })),
    rollers:[.2,0,-.2].map(x => ({ x:x*L, z:f-.18, r:.092 })),
    spr:{x:range-.34, z:f-.36, r:.309, teeth:14},
    idl:{x:.345-range, z:f-.442, r:.293},
  }, lightTankBogie);
  // Impact contours store the signed rear position. Cast rings use a radius.
  const contour = ([z,front,rear,width]) => [z,front,-rear,width];
  paint(H);
  castBody(H, S.lower.map(contour), P8, [4,5], n);
  paint(H, 1);
  castBody(H, S.upper.map(contour), P1, [3.4,5], n);
  // Track guards, rolled edges, towing eyes and the louvred engine deck.
  for (const sd of [-1,1]) {
    const y = sd*(w-tw*.52);
    paint(H);
    H.box(-.467*L, .472*L, y-tw*.58, y+tw*.58, f-.02, f+.032, P8, .008, {bottom:true});
    if (close) {
      H.tube([-.455*L,sd*w,f+.025],[.45*L,sd*w,f+.025],.018,.018,6,P9);
      for (let i=-4; i<=4; i++)
        H.tube([i*.4,sd*(w-.06),f+.025],[i*.4,sd*(w-.06),f+.047],.019,.018,6,P8);
      H.mat(1);
      H.tube([.4*L,sd*.42,f-.16],[.475*L,sd*.42,f-.115],.047,.041,8,STEEL);
      H.tube([.475*L,sd*.42,f-.115],[.467*L,sd*.42,f-.06],.041,.036,8,STEEL);
    }
  }
  lightTankDeck(H,S,close);
  paint(H,1);
  const driver = v.slots?.find(s => s[0] === 'driver')?.[2] || [1.1,.35];
  const [dx,dy] = driver;
  H.push(T(dx,dy,roof));
  castBody(H,[[-.26,.43,.34,.28],[-.09,.32,.29,.264],[.033,.212,.22,.192]],P9,[3,3],n);
  H.mat(5);
  H.box(.255,.289,-.112,.112,-.054,-.022,DARK,0);
  H.pop();
  if (close) {
    headlight(H,.424*L,-.4,f+.18);
    paint(H);
    H.tube([.418*L,-.4,f+.072],[.424*L,-.4,f+.135],.028,.022,6,P8);
  }

  const turret = v.turret, h = turret.height_m, a = turret.length_m/2, b = turret.width_m/2;
  Tu.mat(1);
  Tu.tube([0,0,-.038],[0,0,.046],b*.88,b*.9,n,DARK);
  paint(Tu,1);
  const dome = S.tur.map(r => [.028+(h-.028)*r[0],a*r[1],-a*r[6],b*r[4]]);
  castBody(Tu,dome,P1,[2.66,2.2],n);
  const gunAt = v.mounts?.find(m => m[3] === 'gun')?.[2] || [a,.05,h*.48];
  const [x,y,z] = gunAt;
  Tu.ellipsoid([x-.154,0,z],.226,.285,.234,n,close?8:4,P8);
  Tu.tube([x-.08,y,z],[x+.09,y,z],.121,.094,12,P9);
  for (const [,part,pos,kind] of v.mounts || []) {
    if (part !== 'Turret' || kind !== 'mg') continue;
    Tu.push(T(...pos)); mg(Tu,.181,.029); Tu.pop();
  }
  // Rear access flap on the curved APX-R shell, clear of the crew lid.
  Tu.push(onSlope(-a*.951,0,h*.47,.204));
  Tu.mat(1).box(-.047,.142,-.238,.238,-.184,.183,STEEL,0);
  Tu.mat(0).box(-.067,-.041,-.217,.217,-.161,.159,P9,.008);
  Tu.tube([-.056,-.234,-.135],[-.056,.234,-.135],.033,.033,8,P6);
  if (close) Tu.tube([-.082,-.092,.123],[-.082,.092,.123],.021,.021,6,P6);
  Tu.pop();
  const hz = {};
  (v.slots || []).forEach(([role,part,pos,hatch],i) => {
    if (!hatch) return;
    if (part === 'Hull') { hz[i] = role === 'driver' ? roof+.033 : roof; return; }
    const [cx,cy] = pos;
    Tu.push(T(cx,cy,h));
    paint(Tu,1);
    castBody(Tu,[[-.048,.338,.338,.338],[.054,.326,.326,.326],[.138,.293,.293,.293]],P9,[2,2],n);
    Tu.pop();
    hz[i] = h+.139;
  });
  if (close) {
    for (const sd of [-1,1]) {
      Tu.push(mul34(T(-.075,sd*b*.924,h*.52),Rz(sd*Math.PI/2)));
      paint(Tu);
      Tu.box(-.076,.049,-.105,.105,-.092,.087,P8,.016);
      Tu.mat(5); Tu.box(.048,.052,-.07,.07,-.023,.023,DARK,0);
      Tu.pop();
    }
    Tu.mat(0);
    for (const s of [-1,1]) {
      const y=s*b*.588;
      Tu.tube([.04,y,h*.934],[.159,y,h*.946],.029,.029,7,P8);
    }
  }
  return {gear, gunAt, gun:S.gun, hz, hullZ:roof};
}

// B1 bis and D2. Only the turret gun moves in the gun frame. The B1's
// other gun and both tanks' fixed machine guns remain in the hull frame.
function apx4Tank(H, Tu, v, S, gearCache, close) {
  const gear = sharedGear(gearCache, S.kind, charGear(S));
  const hz = {}, gunAt = v.mounts?.find(m => m[1] === 'Turret' && m[3] === 'gun')?.[2] || [.8,.05,.35];
  H.mat(0).loft(S.lower.map(r => ring(...r)), P8);
  H.loft(S.upper.map(r => ring(...r)), P1);
  const hullMuzzle = charHull(H, v, S, hz, close);
  apxTurret(Tu, v, S, gunAt, hz, close);
  for (const [,part,pos,kind] of v.mounts || []) {
    if (kind !== 'mg') continue;
    const m = part === 'Hull' ? H : Tu;
    m.push(T(...pos)); mg(m,.175,.026); m.pop();
  }
  return { gear, gunAt, gun:S.gun, hz, hullMuzzle, hullZ:S.T };
}

// Sherman M4A3(75)W and (76)W: welded hull with the 47-degree glacis and a cast nose, VVSS bogies,
// cast turret (75: low and rounded, M34A1 mantlet; 76: the larger T23 turret, M62 mantlet).
function shermanBogieDetails(mb, sd, G) {
  const yc = sd * (G.y0 + G.tw / 2);
  for (const bx of [1.5, 0, -1.5]) {
    paint(mb);
    // A VVSS casting over each paired rocker. Its outboard arms
    // pivot at the two wheel hubs and hold the raised return roller.
    const y=sd*(G.y0+G.tw+.012);
    mb.prismY([[bx-.186,.324],[bx+.186,.324],[bx+.242,.629],
      [bx+.153,.754],[bx-.153,.754],[bx-.242,.606]],Math.min(y,yc),Math.max(y,yc),P8);
    mb.box(bx-.24,bx-.066,yc-.082,yc+.082,.619,.827,P8,.013);
    for (const s of [-1,1]) {
      const x=bx+s*.33;
      mb.tube([bx+s*.075,y,.536],[x,y,.304],.076,.058,7,P9);
      mb.tube([x,y-sd*.068,.304],[x,y+sd*.055,.304],.084,.067,9,P8);
      const a=bx+s*.097;
      mb.box(a-.026,a+.026,y-.021,y+.021,.451,.698,P9,0);
      mb.tube([a,y,.57],[a,y+sd*.055,.57],.046,.04,8,P6);
    }
  }
}

function sherman(H, Tu, v, k, is76, gearCache) {
  const L = v.hull.length_m, W = v.hull.width_m, c = v.hull.clearance_m, Tz = c + v.hull.height_m, hl = L / 2, hw = W / 2;
  const tw = 0.42, ti = hw - tw, th = 0.05, rw = 0.254;
  const G = { th, tw, y0: ti, style: 'spoke', wheels: [], rollers: [], spr: { x: hl - 0.3, z: 0.8, r: 0.31, teeth: 13 }, idl: { x: -hl + 0.3, z: 0.42, r: 0.27 }, idlStyle: 'spoke' };
  for (const bx of [1.5, 0, -1.5]) { G.wheels.push({ x: bx + 0.33, r: rw, dual: true }, { x: bx - 0.33, r: rw, dual: true }); G.rollers.push({ x: bx - 0.16, z: 0.8, r: 0.1 }); }
  const gear = sharedGear(gearCache, 'sherman', G, shermanBogieDetails);
  // lower hull and the cast nose (final drive housing)
  paint(H); H.prismY([[-hl + 0.12, c + 0.02], [hl - 0.75, c + 0.02], [hl - 0.75, 1.04], [-hl + 0.05, 1.04], [-hl + 0.02, 0.62]], -ti, ti, P8);
  H.mat(0, 1); H.prismY([[hl - 0.85, c + 0.03], [hl - 0.45, c + 0.13], [hl - 0.18, c + 0.3], [hl - 0.04, c + 0.52], [hl, c + 0.66], [hl - 0.02, 1.07], [hl - 0.85, 1.07]], -ti - 0.14, ti + 0.14, P9, true);
  // upper hull: sponsons over the tracks, glacis, slightly sloped rear
  const gl = z => hl - 0.08 - (z - 1.04) * Math.tan(47 * D2R), rear = z => -hl + 0.02 + (z - 1.0) * 0.12;
  paint(H); block(H, 1.0, Tz, z => [gl(z), rear(z), hw - 0.005], P1, 0.03, { topCol: P1 });
  // glacis details: bow MG ball, headlights with guards, spare track blocks, lifting eyes
  const bm = (v.mounts || []).find(m => m[1] === 'Hull'), bz = bm ? bm[2][2] : 1.35, by = bm ? bm[2][1] : -0.55;
  H.mat(0, 1); H.ellipsoid([gl(bz) + 0.02, by, bz], 0.13, 0.15, 0.15, 12, 6, P9, -0.6, 1); H.push(T(gl(bz) + 0.08, by, bz)); mg(H, 0.25, 0.022); H.pop();
  for (const s of [1, -1]) { headlight(H, gl(1.12) + 0.02, s * (hw - 0.22), 1.14); H.mat(1); H.tube([gl(1.12) + 0.1, s * (hw - 0.36), 1.05], [gl(1.12) + 0.12, s * (hw - 0.36), 1.26], 0.012, 0.012, 5, DARK); H.tube([gl(1.12) + 0.1, s * (hw - 0.08), 1.05], [gl(1.12) + 0.12, s * (hw - 0.08), 1.26], 0.012, 0.012, 5, DARK); H.tube([gl(1.12) + 0.12, s * (hw - 0.36), 1.26], [gl(1.12) + 0.12, s * (hw - 0.08), 1.26], 0.012, 0.012, 5, DARK); }
  if (h2(k, 7) < 0.75) { // spare track blocks across the glacis (rubber chevron blocks)
    H.push(onSlope(gl(1.5), 0, 1.5, 47 * D2R));
    for (let j = 0; j < 2; j++) for (let i = -2; i <= 2; i++) { if (h2(k * 13 + i, j) < 0.2) continue; H.mat(2); H.box(-0.07 + j * 0.17, 0.07 + j * 0.17, i * 0.42 - 0.19, i * 0.42 + 0.19, 0.0, 0.05, RUB, 0.012); H.mat(1); H.box(-0.02 + j * 0.17, 0.02 + j * 0.17, i * 0.42 - 0.21, i * 0.42 + 0.21, 0.02, 0.06, STEEL, 0.008); }
    H.pop();
  }
  // front fenders over the sprockets, rear exhaust deflector, tow shackles
  paint(H); for (const s of [1, -1]) { const y0 = s > 0 ? ti : -hw, y1 = s > 0 ? hw : -ti; H.box(hl - 0.75, hl - 0.05, y0, y1, 1.02, 1.05, P8, 0.008); }
  H.push(mul34(T(-hl - 0.02, 0, 0.8), Ry(-25 * D2R))).box(-0.03, 0.03, -ti, ti, -0.22, 0.2, P8, 0.01).pop();
  H.mat(1); for (const s of [1, -1]) H.tube([hl - 0.05, s * 0.6, c + 0.55], [hl + 0.08, s * 0.6, c + 0.55], 0.04, 0.04, 8, DARK);
  // engine deck: two grille doors, fuel caps, tools, stowage
  const dz = Tz;
  paint(H); H.box(-hl + 0.25, -1.05, -0.9, -0.03, dz, dz + 0.025, P9, 0.01); H.box(-hl + 0.25, -1.05, 0.03, 0.9, dz, dz + 0.025, P9, 0.01);
  H.mat(1); for (let i = 0; i < 7; i++) H.box(-hl + 0.12 + i * 0.03, -hl + 0.135 + i * 0.03, -0.95, 0.95, dz - 0.01, dz + 0.012, DARK, 0);
  for (const s of [1, -1]) H.tube([-1.2, s * 1.05, dz], [-1.2, s * 1.05, dz + 0.04], 0.07, 0.07, 10, STEEL);
  H.mat(6); H.box(-2.0, -1.0, hw - 0.12, hw - 0.04, dz, dz + 0.04, WOOD, 0.01); H.mat(1); H.box(-1.08, -0.92, hw - 0.14, hw - 0.02, dz, dz + 0.03, STEEL, 0.005);
  stowage(H, k, -hl + 0.6, -1.2, -0.7, 0.7, dz + 0.025, true);
  // markings: the star on both hull sides (and the deck, for aircraft)
  for (const s of [1, -1]) { const x = -0.3, y = s * (hw + 0.004), r = 0.32, z = 1.45; H.decal(s > 0 ? [[x + r, y, z - r], [x - r, y, z - r], [x - r, y, z + r], [x + r, y, z + r]] : [[x - r, y, z - r], [x + r, y, z - r], [x + r, y, z + r], [x - r, y, z + r]], MARK.uv.star); }
  { const x = -1.9, r = 0.5, z = dz + 0.03; H.decal([[x - r, -r, z], [x + r, -r, z], [x + r, r, z], [x - r, r, z]].map(p => [p[0], p[1], p[2] + 0.002]), MARK.uv.starC); }
  // turret
  const Tt = v.turret, Lh = Tt.length_m / 2, Wh = Tt.width_m / 2, Ht = Tt.height_m;
  const gunAt = ((v.mounts || []).find(m => m[3] === 'gun') || [0, 0, [Lh, 0, Ht * 0.42]])[2];
  Tu.mat(0, 1);
  if (!is76) castBody(Tu, [[.016,.791*Lh,.91*Lh,.894*Wh],[.127,.886*Lh,Lh,.993*Wh],
    [.406*Ht,.88*Lh,Lh,Wh],[.719*Ht,.803*Lh,.967*Lh,.946*Wh],[.931*Ht,.701*Lh,.888*Lh,.859*Wh],
    [Ht,.546*Lh,.816*Lh,.758*Wh]],P1,[2.26,3.03]);
  else castBody(Tu, [[-0.06, 0.8 * Lh, Lh * 0.92, Wh * 0.92], [0.1, 0.86 * Lh, Lh * 0.98, Wh * 0.98], [0.45 * Ht, 0.84 * Lh, Lh, Wh], [0.85 * Ht, 0.7 * Lh, 0.95 * Lh, 0.9 * Wh], [Ht, 0.55 * Lh, 0.88 * Lh, 0.78 * Wh]], P1, [3.2, 4.2]);
  Tu.mat(1).tube([0,0,-.037],[0,0,.048],Wh*.796,Wh*.891,16,DARK);
  // Lifting eyes, welds and grab rails follow the curve of the casting.
  for (const side of [-1,1]) {
    const y=side*Wh;
    paint(Tu);
    Tu.tube([-.554*Lh,y*.902,.35],[-.51*Lh,y*1.062,.39],.017,.022,5,P8);
    Tu.tube([.331*Lh,y*.878,.36],[.287*Lh,y*1.062,.39],.017,.022,5,P8);
    Tu.tube([-.525*Lh,y*1.062,.39],[.299*Lh,y*1.062,.39],.022,.022,6,P8);
    Tu.box(-.67*Lh,-.536*Lh,side*.382-.035,side*.382+.035,Ht-.065,Ht+.068,P8,.018);
    Tu.mat(1).tube([-.604*Lh,side*.382-.039,Ht+.022],[-.604*Lh,side*.382+.039,Ht+.022],.026,.026,7,DARK);
  }
  // mantlet (curved face plate) with the gun, coax and telescope openings
  const mx = gunAt[0] - 0.12, mz = gunAt[2], mw = is76 ? 0.55 : 0.5, mh = is76 ? 0.32 : 0.3;
  Tu.mat(0, 1);
  const mR = [mz - mh, mz - mh + 0.03, mz + mh - 0.03, mz + mh].map((z, i) => { const ins = i === 0 || i === 3 ? 0.03 : 0; return Array.from({ length: 14 }, (_, j) => { const u = j / 13 * 2 - 1; return [mx + 0.05 + (is76 ? 0.1 : 0.12) * Math.sqrt(Math.max(0, 1 - u * u * 0.9)) - ins, (u) * (mw - ins), z]; }).concat([[mx - 0.25, mw - ins, z], [mx - 0.25, -mw + ins, z]]); });
  Tu.smooth(mR.map(r => r.slice()), P9, { top: true, bottom: true });
  Tu.mat(1); Tu.disc(mx + 0.2, 0, mz, 0.1, 10, 1, DARK); // placeholder for the bore (the gun covers it)
  Tu.push(T(mx + 0.18, -0.2, mz)); mg(Tu, 0.12, 0.018); Tu.pop();
  Tu.mat(5); Tu.push(T(mx + 0.17, 0.22, mz + 0.08)); Tu.tube([0, 0, 0], [0.03, 0, 0], 0.035, 0.035, 8, P1); Tu.pop();
  // roof: commander's vision cupola (or split hatch ring), loader's hatch ring, periscopes, vent, antenna, .50 cal
  const slots = v.slots || [], hz = {};
  slots.forEach((sl, si) => { if (sl[1] !== 'Turret' || !sl[3]) return; const [sx, sy] = sl[2];
    if (sl[0] === 'commander') { Tu.mat(0, 1); Tu.tube([sx, sy, Ht - 0.03], [sx, sy, Ht + 0.17], 0.33, 0.31, 18, P9, { cap1: false });
      for (let i = 0; i < 6; i++) { const a = i / 6 * 2 * Math.PI + 0.3; Tu.mat(5); Tu.push(mul34(T(sx + Math.cos(a) * 0.3, sy + Math.sin(a) * 0.3, Ht + 0.1), Rz(a))).box(-0.01, 0.02, -0.06, 0.06, -0.025, 0.025, P1, 0.004).pop(); }
      hz[si] = Ht + 0.17; }
    else { paint(Tu); Tu.box(sx - 0.33, sx + 0.33, sy - 0.27, sy + 0.27, Ht - 0.02, Ht + 0.03, P8, 0.015); hz[si] = Ht + 0.03; }
  });
  periscope(Tu, 0.45, -0.5, Ht - 0.01); periscope(Tu, 0.2, 0.55, Ht - 0.01);
  paint(Tu); Tu.ellipsoid([0.0, 0.62 * Wh, Ht - 0.02], 0.13, 0.13, 0.08, 12, 4, P8, 0, 1);
  Tu.mat(1); Tu.tube([-0.82 * Lh, 0.5 * Wh, Ht], [-0.82 * Lh, 0.5 * Wh, Ht + 0.12], 0.05, 0.05, 8, STEEL); Tu.tube([-0.82 * Lh, 0.5 * Wh, Ht + 0.12], [-0.82 * Lh - 0.15, 0.5 * Wh, Ht + 2.0], 0.008, 0.004, 4, DARK, { cap1: false });
  const m50 = (v.mounts || []).find(m => /M2|\.50/.test(m[0]));
  if (m50) { const ax=m50[2][0]+.234, ay=m50[2][1]-.224, az=Math.max(Ht+.339,m50[2][2]); Tu.mat(1); Tu.tube([ax - 0.05, ay, Ht + 0.05], [ax - 0.05, ay, az], 0.025, 0.025, 6, DARK); Tu.push(mul34(T(ax, ay, az + 0.05), Ry(-6 * D2R))); Tu.box(-0.45, 0.05, -0.07, 0.07, -0.08, 0.08, DARK, 0.012); Tu.tube([0.05, 0, 0.0], [1.2, 0, 0.0], 0.028, 0.024, 8, DARK); Tu.tube([1.1, 0, 0], [1.25, 0, 0], 0.03, 0.03, 8, DARK); Tu.mat(9); Tu.box(-0.3, -0.05, 0.08, 0.2, -0.12, 0.05, [0.32, 0.33, 0.21], 0.01); Tu.pop(); }
  // pistol port, lifting rings, bustle stowage
  paint(Tu); Tu.push(T(-0.25, Wh * 0.99, 0.42)).push(Rx(-Math.PI / 2)).tube([0, 0, 0], [0, 0, 0.05], 0.1, 0.09, 10, P8).pop().pop();
  if (h2(k, 9) < 0.6) { Tu.mat(6); Tu.tube([-Lh * 0.98, -0.5, 0.5], [-Lh * 0.98, 0.5, 0.5], 0.14, 0.14, 10, CANVAS); }
  // a star on the turret sides on some
  if (h2(k, 11) < 0.4) for (const s of [1, -1]) { const x = -0.2, y = s * (Wh * 1.0 + 0.003), r = 0.22, z = 0.42; Tu.decal(s > 0 ? [[x + r, y, z - r], [x - r, y, z - r], [x - r, y, z + r], [x + r, y, z + r]] : [[x - r, y, z - r], [x + r, y, z - r], [x + r, y, z + r], [x - r, y, z + r]], MARK.uv.star); }
  return { gear, gunAt, gun: is76 ? { len: 3.05, r: 0.047, brake: 'thread' } : { len: 1.95, r: 0.052, brake: 'weight' }, hz, hullZ: Tz };
}

// ---------------------------------------------------------------------------------------------
// Pz.Kpfw. IV Ausf. H: box hull with the vertical driver's plate, fenders, Schuerzen on the hull
// and round the turret, eight small wheels in leaf-spring pairs, long 7.5 cm with its brake.
function pz4BogieDetails(mb, sd, G) {
  const yc = sd * (G.y0 + G.tw / 2);
  for (const bx of [1.45, 0.48, -0.48, -1.45]) {
    paint(mb);
    mb.box(bx - 0.36, bx + 0.36, yc - 0.05, yc + 0.05, 0.28, 0.4, P8, 0.015);
    mb.box(bx - 0.08, bx + 0.08, yc - 0.06, yc + 0.06, 0.3, 0.6, P8, 0.015);
  }
}

function pz4(H, Tu, v, k, cross, gearCache) {
  const L = v.hull.length_m, W = v.hull.width_m, c = v.hull.clearance_m, Tz = c + v.hull.height_m, hl = L / 2, hw = W / 2;
  const tw = 0.4, tOut = hw - 0.12, ti = tOut - tw, th = 0.05, rw = 0.235;
  const G = { th, tw, y0: ti, style: 'disc', wheels: [], rollers: [], spr: { x: hl - 0.38, z: 0.66, r: 0.33, teeth: 20 }, idl: { x: -hl + 0.3, z: 0.6, r: 0.3 } };
  for (const bx of [1.45, 0.48, -0.48, -1.45]) G.wheels.push({ x: bx + 0.26, r: rw, dual: true }, { x: bx - 0.26, r: rw, dual: true });
  for (const x of [1.75, 0.6, -0.6, -1.7]) G.rollers.push({ x, z: 0.8, r: 0.1 });
  const gear = sharedGear(gearCache, 'pz4', G, pz4BogieDetails);
  paint(H);
  H.prismY([[-hl + 0.15, c], [hl - 0.62, c], [hl - 0.12, 0.86], [hl - 0.12, 0.98], [-hl + 0.05, 0.98], [-hl, 0.62]], -ti, ti, P8);
  // nose: the sloped transmission cover up to the vertical driver's plate
  const xd = hl - 0.62;
  H.prismY([[hl - 0.12, 0.86], [hl - 0.02, 0.98], [xd + 0.02, 1.2], [xd, 1.2], [xd, 0.98]], -ti - 0.1, ti + 0.1, P9);
  block(H, 0.98, Tz, z => [xd, -hl + 0.12, ti + 0.17], P1, 0.025);
  // fenders the full length, front mudguards turned up
  for (const s of [1, -1]) { const y0 = s > 0 ? ti + 0.17 : -tOut - 0.02, y1 = s > 0 ? tOut + 0.02 : -ti - 0.17; H.box(-hl + 0.02, hl - 0.25, y0, y1, 0.98, 1.0, P9, 0.006); H.push(mul34(T(hl - 0.25, 0, 0.99), Ry(-35 * D2R))).box(0, 0.32, y0, y1, -0.01, 0.01, P9, 0.005).pop(); }
  // driver's visor and the bow MG ball on the driver's plate
  H.mat(0, 1); H.box(xd - 0.02, xd + 0.08, 0.3, 0.72, 1.42, 1.58, P9, 0.02); H.mat(5); H.box(xd + 0.075, xd + 0.085, 0.42, 0.6, 1.48, 1.51, P1, 0);
  const bm = (v.mounts || []).find(m => m[1] === 'Hull'), by = bm ? bm[2][1] : -0.5, bz = bm ? bm[2][2] : 1.4;
  H.mat(0, 1); H.ellipsoid([xd + 0.02, by, bz], 0.12, 0.13, 0.13, 12, 6, P9, -0.8, 1); H.push(T(xd + 0.1, by, bz)); mg(H, 0.2, 0.02); H.pop();
  headlight(H, hl - 0.3, 0.75, 1.12); H.mat(1); H.tube([hl - 0.3, 0.75, 0.99], [hl - 0.3, 0.75, 1.05], 0.02, 0.02, 6, DARK);
  // engine deck (lower), hatches, air intakes; the big silencer across the rear
  paint(H); H.box(-hl + 0.1, -0.95, -ti - 0.15, ti + 0.15, Tz - 0.02, Tz + 0.02, P9, 0.01);
  for (const s of [1, -1]) { H.mat(1); for (let i = 0; i < 6; i++) H.box(-1.6 + i * 0.09, -1.56 + i * 0.09, s * 0.6 - 0.25, s * 0.6 + 0.25, Tz + 0.015, Tz + 0.03, DARK, 0); }
  H.mat(1); H.tube([-hl - 0.15, -0.65, 0.85], [-hl - 0.15, 0.55, 0.85], 0.16, 0.16, 12, [0.24, 0.16, 0.1]); H.tube([-hl - 0.15, 0.55, 0.85], [-hl - 0.15, 0.55, 1.15], 0.05, 0.05, 8, [0.2, 0.13, 0.08]);
  // spare wheels and track links on the nose, tools on the fenders
  for (const s of [1, -1]) wheel(H, hl - 0.4, 1.1, rw, s * (ti + 0.2), s * (ti + 0.32), 'disc', 12, 0);
  H.push(onSlope(hl - 0.25, 0, 0.92, 72 * D2R)); for (let i = -3; i <= 3; i++) { H.mat(1); H.box(-0.08, 0.08, i * 0.17 - 0.07, i * 0.17 + 0.07, 0.0, 0.03, TRK, 0.01); } H.pop();
  H.mat(6); H.box(-1.2, -0.2, tOut - 0.15, tOut - 0.08, 1.0, 1.04, WOOD, 0.01);
  stowage(H, k, -hl + 0.5, -1.1, -0.5, 0.5, Tz + 0.02, false);
  // Schuerzen: plates on rails along the hull sides, a few lost
  const yS = hw - 0.01;
  for (const s of [1, -1]) {
    H.mat(1); H.box(-hl + 0.4, hl - 0.7, s * (yS - 0.08) - 0.015, s * (yS - 0.08) + 0.015, 1.06, 1.09, DARK, 0.004);
    for (let i = 0; i < 5; i++) {
      if (h2(k * 7 + i, s > 0 ? 3 : 5) < 0.15) continue;
      const x0 = -hl + 0.42 + i * (L - 1.15) / 5 + 0.015, x1 = x0 + (L - 1.15) / 5 - 0.03, tilt = (h2(k * 7 + i, 9) - 0.5) * 0.06;
      paint(H);
      H.push(mul34(T((x0+x1)/2,s*yS,1.1),Rx(s*tilt)));
      H.box((x0-x1)/2,(x1-x0)/2,-.005,.005,-.72,.06,P1,0,{bottom:true});
      for (const p of [-.321,.321]) {
        const x=p*(x1-x0);
        H.box(x-.033,x+.033,-.022,.022,-.081,.087,P8,0);
        H.box(x-.045,x+.045,Math.min(-s*.213,0),Math.max(-s*.213,0),.032,.083,P6,0);
      }
      H.pop();
    }
    if (cross) { const x = 0.25, y = s * (yS + 0.006), r = 0.24, z = 0.75; H.decal(s > 0 ? [[x + r, y, z - r], [x - r, y, z - r], [x - r, y, z + r], [x + r, y, z + r]] : [[x - r, y, z - r], [x + r, y, z - r], [x + r, y, z + r], [x - r, y, z + r]], MARK.uv.cross); }
  }
  // turret: faceted, sloped sides, cupola at the rear, side doors; skirt round it
  const Tt = v.turret, Lh = Tt.length_m / 2, Wh = Tt.width_m / 2, Ht = Tt.height_m;
  const tr = (z, xf, hf, xm, w, xb, xr, hr) => [[xf, -hf], [xf, hf], [xm, w], [xb, w], [xr, hr], [xr, -hr], [xb, -w], [xm, -w]].map(p => [p[0], p[1], z]);
  paint(Tu); Tu.loft([tr(-0.05, 0.84 * Lh, 0.52, 0.42 * Lh, Wh * 0.92, -0.86 * Lh, -Lh, Wh * 0.62), tr(0.02, 0.86 * Lh, 0.56, 0.42 * Lh, Wh * 0.95, -0.86 * Lh, -Lh, Wh * 0.64), tr(Ht - 0.03, 0.74 * Lh, 0.42, 0.3 * Lh, Wh * 0.74, -0.8 * Lh, -0.94 * Lh, Wh * 0.52), tr(Ht, 0.71 * Lh, 0.39, 0.28 * Lh, Wh * 0.71, -0.78 * Lh, -0.92 * Lh, Wh * 0.5)], P1);
  const gunAt = ((v.mounts || []).find(m => m[3] === 'gun') || [0, 0, [Lh, 0, 0.3]])[2];
  Tu.mat(0, 0); Tu.box(gunAt[0] - 0.22, gunAt[0] + 0.05, -0.32, 0.32, gunAt[2] - 0.2, gunAt[2] + 0.2, P9, 0.025); // mantlet
  Tu.mat(0, 1); Tu.tube([gunAt[0], 0, gunAt[2]], [gunAt[0] + 0.25, 0, gunAt[2]], 0.13, 0.12, 12, P9);
  Tu.push(T(gunAt[0] + 0.06, 0.2, gunAt[2])); mg(Tu, 0.1, 0.02); Tu.pop();
  Tu.mat(5); Tu.box(gunAt[0] + 0.04, gunAt[0] + 0.055, -0.24, -0.16, gunAt[2] + 0.06, gunAt[2] + 0.1, P1, 0);
  for (const s of [1, -1]) { paint(Tu); Tu.push(T(0.05, s * Wh * 0.84, 0.15)).push(Rx(s * -16 * D2R)).box(-0.3, 0.3, -0.012, 0.012, 0, 0.55, P9, 0.012).pop().pop(); }
  const slots = v.slots || [], hz = {};
  slots.forEach((sl, si) => { if (sl[1] !== 'Turret' || !sl[3]) return; const [sx, sy] = sl[2];
    if (sl[0] === 'commander') { Tu.mat(0, 1); Tu.tube([sx, sy, Ht - 0.03], [sx, sy, Ht + 0.22], 0.33, 0.32, 18, P9, { cap1: false }); Tu.mat(5); for (let i = 0; i < 5; i++) { const a = (i / 5 - 0.5) * Math.PI * 1.4; Tu.push(mul34(T(sx + Math.cos(a) * 0.326, sy + Math.sin(a) * 0.326, Ht + 0.12), Rz(a))).box(-0.005, 0.005, -0.06, 0.06, -0.02, 0.02, P1, 0).pop(); } hz[si] = Ht + 0.22; }
    else hz[si] = Ht;
  });
  // turret Schuerzen: round the sides and rear on brackets, with doors
  const ring2 = [[0.55, 1.0], [-0.1, 1.12], [-0.75, 1.12], [-1.18, 0.88], [-1.26, 0.3], [-1.26, -0.3], [-1.18, -0.88], [-0.75, -1.12], [-0.1, -1.12], [0.55, -1.0]].map(([a, b]) => [a * Lh, b * (Wh + 0.12)]);
  paint(Tu);
  for (let i=0; i+1<ring2.length; i++) {
    const [a,b]=[ring2[i],ring2[i+1]], dx=b[0]-a[0], dy=b[1]-a[1], l=Math.hypot(dx,dy);
    Tu.push(mul34(T((a[0]+b[0])/2,(a[1]+b[1])/2,-.066),Rz(Math.atan2(dy,dx))));
    const h=Ht*.836;
    Tu.box(-l*.5,l*.5,-.007,.007,0,h,P1,0,{bottom:true});
    Tu.box(-l*.5,l*.5,-.013,.019,h-.029,h,P8,0);
    Tu.box(-l*.5,-l*.5+.026,-.016,.013,0,h,P8,0);
    if (l>.5) Tu.box(-.085,.085,-.033,.014,h-.153,h-.096,P6,0);
    Tu.pop();
  }
  for (const s of [1, -1]) { Tu.mat(1); Tu.tube([-0.2, s * Wh * 0.85, 0.45], [-0.2, s * (Wh + 0.1), 0.45], 0.012, 0.012, 4, DARK); }
  // the turret number on the skirt
  const num = MARK.uv.num[k]; if (num) for (const s of [1, -1]) { const x = -0.35, y = s * (Wh + 0.125), w = 0.36, z = 0.32, hh = 0.12; Tu.decal(s > 0 ? [[x + w, y, z - hh], [x - w, y, z - hh], [x - w, y, z + hh], [x + w, y, z + hh]] : [[x - w, y, z - hh], [x + w, y, z - hh], [x + w, y, z + hh], [x - w, y, z + hh]], num); }
  return { gear, gunAt, gun: { len: 3.0, r: 0.045, brake: 'double' }, hz, hullZ: Tz };
}

// ---------------------------------------------------------------------------------------------
// Panther Ausf. A / G: sloped glacis and sloped sponson sides over the tracks, interleaved large
// dished wheels, curved cast mantlet (A) with the long 7.5 cm L/70.
function pantherInnerWheels(mb, sd, G) {
  // The extra row of wheels shows between the outer ones.
  G.wheels.forEach(({ x, r }, i) => {
    if (i % 2) return;
    wheel(mb, x + 0.28, G.th + r, r, sd * (G.y0 + 0.06), sd * (G.y0 + G.tw * 0.42), 'dish', 12);
  });
}

function panther(H, Tu, v, k, cross, gearCache) {
  const L = v.hull.length_m, W = v.hull.width_m, c = v.hull.clearance_m, Tz = c + v.hull.height_m, hl = L / 2, hw = W / 2;
  const tw = 0.66, tOut = hw - 0.06, ti = tOut - tw, th = 0.06, rw = 0.43;
  const G = { th, tw, y0: ti, style: 'dish', wheels: [], rollers: null, spr: { x: hl - 0.45, z: 0.85, r: 0.39, teeth: 17 }, idl: { x: -hl + 0.42, z: 0.75, r: 0.32 } };
  const xs = Array.from({ length: 8 }, (_, i) => hl - 1.15 - i * 0.56);
  xs.forEach((x, i) => G.wheels.push({ x, r: rw, dual: false, inner: i % 2 === 1 }));
  const gear = sharedGear(gearCache, 'panther', G, pantherInnerWheels);
  const gz = 0.95, glx = z => hl - (z - gz) * Math.tan(55 * D2R), spz = 1.28;
  paint(H);
  H.prismY([[hl - 0.55, c], [hl, gz], [glx(spz), spz], [-hl + 0.38, spz], [-hl + 0.02, 0.8], [-hl + 0.3, c]], -ti, ti, P8);
  // upper hull: sponsons with sloped sides, glacis, sloped rear
  block(H, spz, Tz, z => { const f = (z - spz) / (Tz - spz); return [glx(z), -hl + 0.38 + f * 0.3, hw - 0.02 - f * (Tz - spz) * Math.tan(40 * D2R)]; }, P1, 0.03);
  // glacis: driver's visor (A: none on late), bow MG ball; tow shackles, spare track
  const bm = (v.mounts || []).find(m => m[1] === 'Hull'), by = bm ? bm[2][1] : -0.65, bz = bm ? bm[2][2] : 1.45;
  H.mat(0, 1); H.push(onSlope(glx(bz), by, bz, 55 * D2R)); H.ellipsoid([0, 0, 0], 0.13, 0.13, 0.1, 12, 5, P9, 0, 1); H.pop(); H.push(T(glx(bz) + 0.06, by, bz + 0.03)); mg(H, 0.22, 0.02); H.pop();
  H.mat(1); for (const s of [1, -1]) H.push(onSlope(hl - 0.15, s * 0.75, gz - 0.1, -35 * D2R)).box(-0.1, 0.1, -0.05, 0.05, 0, 0.12, DARK, 0.01).pop();
  headlight(H, glx(1.6) + 0.04, 0.95, 1.62);
  H.push(onSlope(glx(1.25), 0, 1.25, 55 * D2R)); for (let i = -4; i <= 4; i++) { if (h2(k * 5 + i, 3) < 0.3) continue; H.mat(1); H.box(-0.09, 0.09, i * 0.2 - 0.09, i * 0.2 + 0.09, 0, 0.03, TRK, 0.01); } H.pop();
  // engine deck: two round fan grilles, intake grilles; rear: exhausts and stowage bins
  const dz = Tz;
  for (const s of [1, -1]) { H.mat(1); H.tube([-1.9, s * 0.5, dz], [-1.9, s * 0.5, dz + 0.04], 0.3, 0.3, 16, DARK); for (let i = -2; i <= 2; i++) H.box(-1.9 - 0.27, -1.9 + 0.27, s * 0.5 + i * 0.1 - 0.01, s * 0.5 + i * 0.1 + 0.01, dz + 0.04, dz + 0.055, STEEL, 0); }
  H.mat(1); for (let i = 0; i < 6; i++) H.box(-1.25 + i * 0.07, -1.22 + i * 0.07, -0.45, 0.45, dz, dz + 0.02, DARK, 0);
  for (const s of [1, -1]) { H.mat(1); H.tube([-hl + 0.2, s * 0.35, 1.25], [-hl + 0.18, s * 0.35, 2.05], 0.065, 0.065, 10, [0.26, 0.15, 0.09]); paint(H); H.box(-hl - 0.05, -hl + 0.25, s * 0.85 - 0.28, s * 0.85 + 0.28, 0.95, 1.35, P8, 0.02); }
  H.mat(6); H.box(-0.3, 1.0, hw - 0.5, hw - 0.42, Tz - 0.35, Tz - 0.3, WOOD, 0.01);
  stowage(H, k, -hl + 0.5, -1.4, -0.4, 0.4, dz + 0.02, false);
  // Schuerzen: flat plates below the sponson edge over the top run
  for (const s of [1, -1]) {
    for (let i = 0; i < 5; i++) {
      if (h2(k * 11 + i, s > 0 ? 3 : 5) < 0.2) continue;
      const x0 = -hl + 0.5 + i * (L - 1.3) / 5 + 0.01, x1 = x0 + (L - 1.3) / 5 - 0.02;
      paint(H); H.box(x0, x1, s * (hw - 0.012) - 0.005, s * (hw - 0.012) + 0.005, 0.86, spz + 0.02, P1, 0.004);
    }
    if (cross) { const x = 0.0, y = s * (hw - 0.003), r = 0.21, z = 1.07; H.decal(s > 0 ? [[x + r, y, z - r], [x - r, y, z - r], [x - r, y, z + r], [x + r, y, z + r]] : [[x - r, y, z - r], [x + r, y, z - r], [x + r, y, z + r], [x - r, y, z + r]], MARK.uv.cross); }
  }
  // turret: narrow front, sloped sides and rear, the curved mantlet
  const Tt = v.turret, Lh = Tt.length_m / 2, Wh = Tt.width_m / 2, Ht = Tt.height_m;
  const tr = (z, xf, hf, xm, w, xb, xr, hr) => [[xf, -hf], [xf, hf], [xm, w], [xb, w], [xr, hr], [xr, -hr], [xb, -w], [xm, -w]].map(p => [p[0], p[1], z]);
  paint(Tu); Tu.loft([tr(-0.04, 0.88 * Lh, 0.62, 0.4 * Lh, Wh, -0.82 * Lh, -Lh, Wh * 0.82), tr(0.03, 0.88 * Lh, 0.62, 0.4 * Lh, Wh, -0.82 * Lh, -Lh, Wh * 0.82), tr(Ht - 0.03, 0.78 * Lh, 0.46, 0.3 * Lh, Wh - Ht * 0.45, -0.8 * Lh, -0.92 * Lh, Wh * 0.6), tr(Ht, 0.76 * Lh, 0.44, 0.28 * Lh, Wh - Ht * 0.47, -0.79 * Lh, -0.9 * Lh, Wh * 0.58)], P1);
  const gunAt = ((v.mounts || []).find(m => m[3] === 'gun') || [0, 0, [Lh, 0, 0.35]])[2];
  const mx = 0.88 * Lh - 0.1, mz = gunAt[2], mr = 0.4;
  Tu.mat(0, 1); { // curved mantlet: a horizontal half cylinder across the front
    const rows = [0.92, -0.92].map(y => Array.from({ length: 9 }, (_, j) => { const a = (-70 + 140 * j / 8) * D2R; return [mx + Math.cos(a) * mr * 0.6, y * 0.66, mz + Math.sin(a) * mr]; }));
    Tu.smooth(rows, P9, { closed: false });
    for (const y of [0.66, -0.66]) { const P = Array.from({ length: 9 }, (_, j) => { const a = (-70 + 140 * j / 8) * D2R; return [mx + Math.cos(a) * mr * 0.6, y, mz + Math.sin(a) * mr]; }); P.push([mx - 0.05, y, mz]); Tu.poly(y > 0 ? P.slice().reverse() : P, P9); }
  }
  Tu.mat(0, 1); Tu.tube([mx + 0.18, 0, mz], [mx + 0.48, 0, mz], 0.14, 0.12, 12, P9);
  Tu.push(T(mx + 0.22, 0.25, mz)); mg(Tu, 0.08, 0.02); Tu.pop();
  const slots = v.slots || [], hz = {};
  slots.forEach((sl, si) => { if (sl[1] !== 'Turret' || !sl[3]) return; const [sx, sy] = sl[2];
    if (sl[0] === 'commander') { Tu.mat(0, 1); Tu.tube([sx, sy, Ht - 0.03], [sx, sy, Ht + 0.24], 0.36, 0.31, 18, P9, { cap1: false, rings: [[0, 0.37], [0.5, 0.37], [1, 0.31]] }); Tu.mat(5); for (let i = 0; i < 7; i++) { const a = i / 7 * 2 * Math.PI; Tu.push(mul34(T(sx + Math.cos(a) * 0.35, sy + Math.sin(a) * 0.35, Ht + 0.13), Rz(a))).box(-0.005, 0.006, -0.05, 0.05, -0.02, 0.02, P1, 0).pop(); } hz[si] = Ht + 0.24; }
    else hz[si] = Ht;
  });
  paint(Tu); Tu.push(T(-Lh * 0.95, 0, 0.45)).push(Ry(-Math.PI / 2)).tube([0, 0, 0], [0, 0, 0.05], 0.25, 0.24, 14, P9).pop().pop(); // rear escape hatch
  for (const s of [1, -1]) { paint(Tu); Tu.push(T(-0.4, s * (Wh - 0.2), 0.45)).push(Rx(-s * (Math.PI / 2 - 0.45))).tube([0, 0, 0], [0, 0, 0.04], 0.07, 0.06, 8, P8).pop().pop(); }
  const num = MARK.uv.num[k]; if (num) for (const s of [1, -1]) { const x = -0.35, y = s * (Wh - 0.21), w = 0.33, z = 0.48, hh = 0.11; Tu.push(T(0, y, 0)).push(Rx(-s * 25 * D2R)); Tu.decal(s > 0 ? [[x + w, 0.012, -hh], [x - w, 0.012, -hh], [x - w, 0.012, hh], [x + w, 0.012, hh]].map(p => [p[0], p[1], p[2] + z - 0.03]) : [[x - w, -0.012, -hh], [x + w, -0.012, -hh], [x + w, -0.012, hh], [x - w, -0.012, hh]].map(p => [p[0], p[1], p[2] + z - 0.03]), num); Tu.pop().pop(); }
  return { gear, gunAt: [mx + 0.3, 0, mz], gun: { len: 4.6, r: 0.044, brake: 'double' }, hz, hullZ: Tz };
}

// ---------------------------------------------------------------------------------------------
// StuG III Ausf. G: Pz III running gear, low casemate with the gun in a cast Saukopf mantlet,
// commander's cupola, loader's MG shield, skirts.
function stug(H, v, k, cross, gearCache) {
  const L = v.hull.length_m, W = v.hull.width_m, c = v.hull.clearance_m, Tz = c + v.hull.height_m, hl = L / 2, hw = W / 2;
  const tw = 0.4, tOut = hw - 0.12, ti = tOut - tw, th = 0.05, rw = 0.26;
  const G = { th, tw, y0: ti, style: 'disc', wheels: [], rollers: [], spr: { x: hl - 0.38, z: 0.68, r: 0.33, teeth: 21 }, idl: { x: -hl + 0.3, z: 0.6, r: 0.3 } };
  for (const x of [1.6, 1.0, 0.4, -0.4, -1.0, -1.6]) G.wheels.push({ x, r: rw, dual: true });
  for (const x of [1.3, 0.0, -1.3]) G.rollers.push({ x, z: 0.82, r: 0.1 });
  const gear = sharedGear(gearCache, 'stug', G);
  paint(H);
  H.prismY([[-hl + 0.12, c], [hl - 0.55, c], [hl - 0.06, 0.82], [hl - 0.08, 0.98], [-hl + 0.05, 0.98], [-hl, 0.62]], -ti, ti, P8);
  H.prismY([[hl - 0.06, 0.82], [hl - 0.02, 0.98], [hl - 0.45, 1.12], [hl - 0.5, 1.1], [hl - 0.5, 0.95]], -ti - 0.1, ti + 0.1, P9);
  for (const s of [1, -1]) { const y0 = s > 0 ? ti + 0.15 : -tOut - 0.02, y1 = s > 0 ? tOut + 0.02 : -ti - 0.15; H.box(-hl + 0.02, hl - 0.25, y0, y1, 0.98, 1.0, P9, 0.006); }
  // casemate: front plates laid back, sides in over the fenders, flat roof
  const front = z => hl - 0.5 - (z - 0.98) * 0.45 - Math.max(0, z - 1.55) * 1.2, back = -0.85;
  block(H, 0.98, Tz, z => [front(z), back - (z - 0.98) * 0.06, hw - 0.16 - (z - 0.98) * 0.12], P1, 0.03);
  paint(H); H.box(-hl + 0.1, back, -ti - 0.15, ti + 0.15, 0.98, 1.6, P8, 0.025); // engine deck
  H.mat(1); for (let i = 0; i < 6; i++) H.box(-1.9 + i * 0.09, -1.86 + i * 0.09, -0.55, 0.55, 1.59, 1.615, DARK, 0);
  H.mat(1); H.tube([-hl - 0.12, -0.6, 0.85], [-hl - 0.12, 0.6, 0.85], 0.14, 0.14, 12, [0.24, 0.16, 0.1]);
  const gm = (v.mounts || []).find(m => m[3] === 'gun'), gunAt = gm ? gm[2] : [hl - 1.2, 0.1, Tz - 0.35];
  H.mat(0, 1); H.tube([gunAt[0] - 0.55, gunAt[1], gunAt[2]], [gunAt[0] + 0.5, gunAt[1], gunAt[2]], 0.3, 0.1, 16, P9, { rings: [[0, 0.33], [0.25, 0.36], [0.55, 0.3], [0.85, 0.2], [1, 0.12]] }); // Saukopf
  const slots = v.slots || [], hz = {};
  slots.forEach((sl, si) => { if (sl[1] !== 'Hull' || !sl[3]) return; const [sx, sy] = sl[2];
    if (sl[0] === 'commander') { H.mat(0, 1); H.tube([sx, sy, Tz - 0.02], [sx, sy, Tz + 0.18], 0.31, 0.3, 18, P9, { cap1: false }); H.mat(5); for (let i = 0; i < 7; i++) { const a = i / 7 * 2 * Math.PI; H.push(mul34(T(sx + Math.cos(a) * 0.305, sy + Math.sin(a) * 0.305, Tz + 0.1), Rz(a))).box(-0.005, 0.005, -0.05, 0.05, -0.02, 0.02, P1, 0).pop(); } hz[si] = Tz + 0.18; }
    else if (sl[0] === 'loader') { paint(H); H.push(mul34(T(sx + 0.45, sy, Tz), Rz(0))).box(-0.012, 0.012, -0.32, 0.32, 0, 0.38, P9, 0.008).pop(); const rm = (v.mounts || []).find(m => /roof/i.test(m[0])); if (rm) { H.push(T(sx + 0.47, sy, rm[2][2])); mg(H, 0.35, 0.02); H.pop(); } hz[si] = Tz; }
    else hz[si] = Tz;
  });
  periscope(H, gunAt[0] - 0.35, 0.5, Tz - 0.01);
  stowage(H, k, -hl + 0.45, back - 0.2, -0.5, 0.5, 1.6, false);
  for (const s of [1, -1]) {
    for (let i = 0; i < 5; i++) { if (h2(k * 3 + i, s > 0 ? 3 : 5) < 0.18) continue; const x0 = -hl + 0.45 + i * (L - 1.1) / 5 + 0.015, x1 = x0 + (L - 1.1) / 5 - 0.03; paint(H); H.box(x0, x1, s * (hw - 0.01) - 0.004, s * (hw - 0.01) + 0.004, 0.42, 1.08, P1, 0.004); }
    if (cross) { const x = -0.6, y = s * (hw - 0.004), r = 0.22, z = 0.75; H.decal(s > 0 ? [[x + r, y, z - r], [x - r, y, z - r], [x - r, y, z + r], [x + r, y, z + r]] : [[x - r, y, z - r], [x + r, y, z - r], [x + r, y, z + r], [x - r, y, z + r]], MARK.uv.cross); }
  }
  return { gear, gunAt: [gunAt[0] + 0.45, gunAt[1], gunAt[2]], gun: { len: 2.55, r: 0.045, brake: 'double' }, hz, hullZ: Tz, casemate: true };
}

// Postwar tank silhouettes. The side panels, curved turret and deck details are visual geometry.
// 1991 (V4): the T-72, M1, BMP-1 and Bradley are drawn the same way from their own rings and turret.
export function isPostwarTank(S) { return ['centurion', 't55', 't62', 't72', 'm1', 'bmp', 'bradley'].includes(S.kind) && !!S.tur; }
// Axle stations from the centre in fractions of hull length, front first.
const WHEEL_X = {
  centurion:[.33,.219,.06,-.051,-.207,-.318], t55:[.301,.113,-.024,-.162,-.30],
  t62:[.31,.172,.036,-.125,-.298], t72:[.321,.193,.071,-.049,-.175,-.304],
  m1:[.338,.224,.116,.01,-.095,-.202,-.318],
  bmp:[.312,.188,.065,-.057,-.182,-.308], bradley:[.32,.193,.067,-.055,-.18,-.306],
};

export function postwarGear(S) {
  const {L,W,tw,f,kind}=S, {r}=S.wheels;
  const wheels=WHEEL_X[kind].map(x=>({x:L*x, r, dual:true}));
  const gear={th:.066, tw, y0:W/2-tw-.025, style:'disc', wheels, rearDrive:true, skirts:S.skirts};
  if (kind==='centurion' || kind==='t55' || kind==='t62') {
    // On the T-55 and T-62 the return run rides on the road wheels.
    gear.spr={x:-L/2+r*1.18,z:f*.615,r:r*.93,teeth:14};
    gear.idl={x:L/2-r*1.12,z:f*.576,r:r*.825};
    if (kind==='centurion') gear.rollers=[.271,.093,-.09,-.276].map(x=>({x:x*L,z:f-.269,r:.142}));
  } else {
    // Both infantry fighting vehicles have a front power pack and drive.
    const frontDrive=kind==='bmp' || kind==='bradley', direction=frontDrive ? -1 : 1;
    gear.rearDrive=!frontDrive;
    gear.th=kind==='bmp' ? .045 : .061;
    gear.spr={x:-direction*L*.432,z:f*.592,r:r*.982,teeth:13};
    gear.idl={x:direction*L*.435,z:f*.548,r:r*.91};
    gear.rollers=[.255,.008,-.245].map(x=>({x:x*L,z:f-.243,r:.116}));
  }
  return gear;
}

// A narrow armour box, overhanging mudguards and separate side lockers.
// Keeping these masses in the distant mesh preserves the outline from above.
function trackGuards(H,S,cent,close) {
  const {L,W,f,tw}=S, w=W/2, r=L*.47;
  for (const side of [-1,1]) {
    const y=side*(w-tw*.46), span=tw*.47;
    const board=(a,b,z0,z1) => [[a,z0],[b,z0],[b,z1],[a,z1]];
    const panel=(path,offset,depth,col) => {
      const mid=side*(w-offset);
      H.prismY(path,mid-depth*.5,mid+depth*.5,col);
    };
    paint(H);
    panel([[-r+.14,f-.032],[r-.13,f-.032],[r-.105,f+.048],[-r+.115,f+.048]],tw*.48,tw*1.06,P8);
    // The ends follow the return arc, then turn down over the sprockets.
    panel([[r-.17,f-.026],[r+.13,f-.265],[r+.13,f-.173],[r-.12,f+.05]],tw*.47,tw*1.03,P9);
    panel([[-L*.5-.02,f-.18],[-r+.16,f-.019],[-r+.135,f+.05],[-L*.5-.02,f-.101]],tw*.47,tw*1.03,P8);
    H.mat(2);
    panel([[-L*.5-.116,f-.71],[-L*.5-.071,f-.73],[-L*.5,f-.114],[-L*.5-.048,f-.124]],tw*.47,tw*.98,RUB);
    if (cent) {
      // Four sprung side plates. The gaps show the dark return run.
      for (let j=0;j<4;j++) {
        const a=(-.426+j*.212)*L, b=a+.209*L, z=f-.653+(j%2)*.014;
        const outline=[[a,z+(j===0 ? .18 : 0)],[a+.14,z],[b-.17,z],[b,z+(j===3 ? .24 : 0)],[b,f-.006],[a,f-.006]];
        paint(H);
        panel(outline,-.006,.041,j===2 ? P8 : P9);
        if (close) {
          panel(board(a+.015,b-.015,f-.088,f-.044),-.036,.023,P8);
          panel(board(a+.16,b-.18,z+.028,z+.054),-.033,.018,P6);
        }
      }
    }
    const boxes=cent ? [[-.418,-.166,.46],[-.157,-.028,.415],[-.022,.155,.406],[.162,.324,.34]]
      : [[-.415,-.206,.325],[-.185,.002,.28],[.014,.2,.27],[.22,.36,.21]];
    for (const [a,b,h] of boxes) {
      const z=f+.048, lid=z+h;
      paint(H);
      H.box(a*L,b*L,y-span,y+span,z,lid,P9,close ? .032 : 0);
      if (!close) continue;
      H.mat(1).box(a*L+.01,b*L-.01,y-span,y+span,lid-.019,lid+.012,DARK,0);
      paint(H);
      H.box(a*L-.012,b*L+.012,y-span-.014,y+span+.014,lid+.012,lid+.056,P1,.01);
      for (const x of [a*L+.108,b*L-.108]) {
        const outer=y+side*(span+.016);
        H.box(x-.025,x+.025,outer-.022,outer+.022,lid-.137,lid+.028,P6,0);
        H.box(x-.049,x+.049,outer-.025,outer+.025,lid-.071,lid-.029,P9,.007);
        H.tube([x-.057,y-side*.23,lid+.055],[x+.057,y-side*.23,lid+.055],.016,.016,6,P6);
      }
      if (a>-.20) {
        // Pressed ribs on the locker lids catch raking light from above.
        for (const dy of [-.123,.123]) {
          H.box(a*L+.122,b*L-.122,y+dy-.013,y+dy+.013,lid+.052,lid+.071,P9,.005);
        }
        if (!cent && side>0) {
          const bx=(a+b)*L*.5;
          H.mat(1).tube([bx,y,lid+.052],[bx,y,lid+.077],.071,.068,10,DARK);
          paint(H);
          H.tube([bx,y,lid+.072],[bx,y,lid+.094],.058,.053,9,P8);
        }
      }
    }
    headlight(H,.39*L,y,f+.153);
    if (!close) continue;
    const lamp=.386*L;
    H.mat(1);
    for (const x of [lamp-.082,lamp+.096]) {
      for (const s of [-1,1]) H.tube([x,y+.139*s,f+.03],[x,y+.121*s,f+.26],.016,.016,5,STEEL);
      H.tube([x,y-.13,f+.26],[x,y+.13,f+.26],.016,.016,5,STEEL);
    }
    H.tube([lamp-.09,y,f+.262],[lamp+.106,y,f+.262],.016,.016,5,STEEL);
    // Rocker arms and axle housings close the gap behind the paired tyres.
    const gear=postwarGear(S), yi=side*(gear.y0+.028);
    for (const {x,r} of gear.wheels) {
      const z=gear.th+r;
      H.tube([x-.18,yi,z+.28],[x,yi,z],.074,.085,6,DARK);
      H.tube([x,yi-side*.155,z],[x,y,z],r*.363,r*.32,8,STEEL);
    }
    // Exhaust guard on the aft locker. A smaller side outlet on the T-55.
    if (cent || side>0) {
      const a=(cent ? -.405 : -.40)*L, b=(cent ? -.18 : -.31)*L;
      const z=f+(cent ? .253 : .196), outer=y+side*(span+.02);
      H.mat(1).box(a,b,outer-.026,outer+.026,z-.122,z+.117,DARK,0);
      paint(H);
      for (let i=0;i<5;i++) {
        const h=z-.108+i*.048;
        H.box(a+.025,b-.025,outer-.038,outer+.038,h,h+.024,P8,0);
      }
    }
  }
}

function turretKit(Tu,v,S,cent,close,gunAt) {
  const {length_m:L,width_m:W,height_m:h}=v.turret;
  const [x,y,z]=gunAt;
  // A dark race beneath the casting gives the turning turret a real joint.
  Tu.mat(1).tube([0,0,-.025],[0,0,.093],W*.412,W*.417,close ? 32 : 12,DARK,{cap0:false});
  paint(Tu);
  Tu.tube([0,0,.047],[0,0,.114],W*.425,W*.428,close ? 32 : 12,P6,{cap0:false});
  if (cent) {
    // Deep bustle bin on brackets. A canvas roll strapped to its upper rail.
    const a=-L*.582, b=-L*.39, w=W*.405;
    Tu.box(a,b,-w,w,h*.23,h*.735,P8,close ? .045 : 0,{bottom:true});
    Tu.box(a-.022,b,-w-.016,w+.016,h*.72,h*.792,P9,close ? .016 : 0);
    if (close) {
      Tu.mat(6);
      Tu.tube([a+.184,-w*.82,h*.948],[a+.167,w*.87,h*.962],.153,.141,12,CANVAS,
        {rings:[[0,.113],[.03,.15],[.18,.141],[.34,.156],[.69,.147],[.93,.155],[1,.119]]});
      Tu.mat(1);
      for (const side of [-1,1]) {
        const q=side*w*.57;
        Tu.tube([a+.176,q-.028,h*.956],[a+.176,q+.028,h*.956],.162,.162,10,STEEL);
        Tu.box(a-.04,a+.05,q-.03,q+.03,h*.25,h*.8,STEEL,0);
        Tu.box(a-.067,a-.025,q-.05,q+.05,h*.51,h*.63,STEEL,.009);
        const edge=side*W*.461;
        paint(Tu);
        Tu.box(-L*.435,-L*.106,edge-.153,edge+.153,h*.307,h*.671,P9,.025,{bottom:true});
        Tu.box(-L*.44,-L*.101,edge-.165,edge+.165,h*.668,h*.729,P1,.013);
        Tu.mat(1);
        for (const bx of [-L*.38,-L*.155]) Tu.box(bx-.026,bx+.026,edge+side*.161-.022,edge+side*.161+.022,h*.46,h*.722,STEEL,0);
      }
    }
  }
  // Flexible collar between the angular cheeks and the barrel sleeve.
  const length=cent ? .52 : .34, height=cent ? .326 : .22;
  paint(Tu,1);
  Tu.ellipsoid([x-length*.58,y,z],length*.683,cent ? .54 : .395,height,close ? 20 : 10,close ? 7 : 4,P9);
  if (!close) return;
  Tu.mat(6).tube([x-length*.25,y,z],[x+.2,y,z],height*.79,.113,14,[.342,.313,.247],
    {rings:[[0,height*.79],[.22,height*.82],[.36,height*.637],[.48,height*.68],[.62,height*.53],[.73,height*.57],[.92,.121],[1,.109]]});
  for (const [,part,[mx,my,mz],kind] of v.mounts || []) {
    if (kind!=='mg' || part!=='Turret') continue;
    if (mz<h) {
      Tu.mat(1).tube([mx-.17,my,mz],[mx+.17,my,mz],.054,.036,8,DARK);
    } else {
      // The pintle stands on the forward lip of the commander's cupola.
      const bx=mx+.37, by=my-.165;
      Tu.mat(1).tube([bx,my,h-.04],[bx,by,mz+.24],.032,.026,7,STEEL);
      Tu.push(T(bx,by,mz+.237));
      mg(Tu,.61);
      Tu.box(-.204,.01,.034,.165,-.106,.04,STEEL,.012);
      Tu.tube([.09,0,0],[.403,0,0],.034,.032,7,STEEL);
      Tu.pop();
    }
  }
  // Roof breather, rangefinder heads and guard rails following the casting.
  paint(Tu);
  Tu.ellipsoid([-.218*L,cent ? .097 : -.21,h-.014],.162,.163,.098,14,5,P8,0,1);
  for(const side of [-1,1]) {
    if (cent) periscope(Tu,.133*L,side*.203*W,h-.018);
    else periscope(Tu,.097*L,side*.128*W,h-.016);
    const start=cent ? -.29 : -.349, end=cent ? .28 : .32;
    const rail=u=>[u*L,side*W*(.527-u*u*.75),h*.582];
    paint(Tu);
    for(const u of [start,0,end]) {
      const a=rail(u);
      Tu.tube([a[0],a[1]-side*.24,a[2]],a,.018,.02,6,P8);
    }
    Tu.tube(rail(start),rail(0),.02,.02,6,P9);
    Tu.tube(rail(0),rail(end),.02,.02,6,P9);
  }
  if (!cent) {
    // Distinctive armoured searchlight hood and recessed lens.
    const bx=L*.346, by=.44;
    paint(Tu);
    Tu.box(bx-.17,bx+.05,by-.108,by+.108,h*.4,h+.055,P6,.017);
    Tu.tube([bx-.103,by,h+.093],[bx+.083,by,h+.093],.142,.158,14,P8);
    Tu.mat(5);
    frontDisc(Tu,bx+.086,by,h+.093,.127,DARK);
  }
}

function postwarTank(H, Tu, v, S, close) {
  const { length_m: turretLength, width_m: turretWidth, height_m: turretHeight } = v.turret;
  const centurion = S.kind === 'centurion';
  const cast = centurion || S.kind === 't55' || S.kind === 't62' || S.kind === 't72';
  const gear = postwarGear(S);
  paint(H);
  H.loft(S.lower.map(row => ring(...row)), P6, {bottom:true,top:false})
    .loft(S.upper.map(row => ring(...row)), P9, {bottom:true,topCol:P1});
  const gunAt = (v.mounts || []).find(m => m[3] === 'gun')?.[2] || [turretLength * .48, 0, turretHeight * .46];
  if (cast) {
    trackGuards(H,S,centurion,close);
    if (S.kind==='t72') skirtPanels(H,S,close);
    const halfWidth=S.W/2;
    for (const side of [-1, 1]) {
      const y = side * halfWidth * 0.24, nw = halfWidth * 0.21;
      const start = -S.L * 0.429, end = -S.L * (centurion ? 0.23 : side > 0 ? 0.29 : 0.25);
      paint(H);
      H.box(start - 0.022, end + 0.022, y - nw - 0.023, y + nw + 0.023, S.T - 0.01, S.T + 0.038, P8, 0.012);
      H.mat(1).box(start, end, y - nw, y + nw, S.T + 0.036, S.T + 0.043, DARK);
      const slats = close ? 18 : 6, dx = (end - start) / slats;
      paint(H);
      for (let i = 0; i < slats; i++) {
        const x = start + i * dx;
        H.box(x, x + dx * 0.46, y - nw, y + nw, S.T + 0.041, S.T + 0.058, P8, 0);
      }
    }

    paint(Tu, 1);
    const rows = S.tur.map(([z, front, , , width, , rear]) => [
      z * turretHeight, front * turretLength / 2, -rear * turretLength / 2, width * turretWidth / 2,
    ]);
    // Recess the casting into the race, with more abrupt armoured cheeks
    // on the Centurion and the lower, domed profile of the T-55.
    rows[0][0]=.083;
    rows[0][1]*=.89; rows[0][2]*=.885; rows[0][3]*=.91;
    if (close) rows.splice(3,0,[turretHeight*.94,turretLength*(centurion ? .316 : .296),
      turretLength*(centurion ? .45 : .344),turretWidth*(centurion ? .412 : .349)]);
    castBody(Tu, rows, P1, centurion ? [2.7, 3.8] : [2, 2.2], close ? 40 : 16);
    turretKit(Tu,v,S,centurion,close,gunAt);
    turretStores(Tu,v,S,close);
  } else {
    modernHull(H,S,close);
    modernTurret(Tu,v,S,gunAt,close);
  }
  // Draw the opaque hull and skirts first. The depth buffer can then
  // reject concealed wheels and return runs before material shading.
  for (const side of [-1, 1]) runningGear(H, gear, side, !close);

  const hz = {};
  (v.slots || []).forEach(([role, part, [x, y], hatch], slot) => {
    if (!hatch) return;
    const turret = part === 'Turret', mesh = turret ? Tu : H;
    // Use the face under the station, including the M1's shallow upper glacis.
    const [low,front] = S.upper.at(-2), [high,back] = S.upper.at(-1);
    const roof = px => high - Math.max(0,px-back)*(high-low)/(front-back);
    const z = turret ? turretHeight : roof(x);
    const lift = role === 'commander' ? .13 : .035;
    paint(mesh);
    mesh.tube([x,y,z-.17],[x,y,z+lift],.29,.27,close ? 16 : 10,P9);
    if (close) {
      mesh.tube([x,y,z+lift-.023],[x,y,z+lift+.003],.304,.301,18,P8);
      if (!turret && role==='driver') {
        const px=x+.282;
        for (const dy of [-.107,.107]) periscope(mesh,px,y+dy,roof(px)-.017);
      }
      if (role==='commander') {
        for (let i=0; i<6; i++) {
          mesh.push(mul34(T(x,y,z+lift),Rz(i*Math.PI/3)));
          paint(mesh);
          mesh.box(.213,.319,-.073,.073,-.144,-.028,P8,.014);
          mesh.mat(5).box(.31,.325,-.058,.058,-.099,-.055,P1,.003);
          mesh.pop();
        }
      }
    }
    hz[slot] = z + lift;
  });
  if (cast) {
    // A flexible mast rooted in an insulated base at the rear of the turret.
    const x=-.284*turretLength, y=.184*turretWidth;
    paint(Tu);
    Tu.tube([x,y,turretHeight*.58],[x,y,turretHeight+.08],.069,.043,8,P6);
    Tu.mat(1).tube([x,y,turretHeight+.06],[x-.173,y+.085,turretHeight+1.16],.014,.005,5,DARK);
  }
  return { gunAt, gun: S.gun, hz, hullZ: S.T, casemate: false };
}

// ---------------------------------------------------------------------------------------------
// Rhomboid tank of 1916-18 (British Mark I-V): no turret; the tracks run right round a rhomboid
// side frame from the raised front horn over the roof to the tail; a sponson on each side with a
// 6-pdr (male) or machine guns (female), the driver's cab at the front of the roof, the
// anti-grenade ridge frame, and (Mark I) the steering tail with two wheels. Sized from the replay:
// hull length (without the tail), width over the sponsons, height; the sponson guns from the
// replay's mounts (the first gun mount is the gun mesh that recoils; the others are fixed).
function rhomboid(H, v, close) {
  const L = v.hull.length_m, W = v.hull.width_m, Tz = v.hull.clearance_m + v.hull.height_m, hl = L / 2, hw = W / 2;
  const mounts = v.mounts || [], guns = mounts.filter(m => m[3] === 'gun');
  const mk1 = v.look ? v.look === 'mk1' : /\bm(ar)?k\.? ?i\b/.test((v.type + ' ' + v.name).toLowerCase()); // the Mark I's tail and frame: `look`, else the name
  const tw = 0.52, yo = Math.min(hw - 0.45, 1.6), yi = yo - tw, th = 0.06, r = 0.42;
  // the track loop: front horn, the short run on the ground, the rear, the level top run
  const C = [{ x: hl - r - 0.02, z: Tz * 0.78 - 0.1, r }, { x: hl - L * 0.33, z: 0.3 + th, r: 0.3 },
    { x: -hl + L * 0.27, z: 0.3 + th, r: 0.3 }, { x: -hl + 0.68, z: Tz * 0.62, r: 0.62 }, { x: -hl + 1.4, z: Tz - 0.55 - th, r: 0.55 }, { x: hl - 1.3, z: Tz - 0.55 - th, r: 0.55 }];
  // Extrude the inner track contour in reverse winding for a continuous
  // side plate. The return run rests directly on its guide, even round
  // the curved horns. Its edge is inset to leave the steel shoe visible.
  const step = close ? 9 : 18, path = beltPath(C,step);
  const frame = path.map(q => q.p).reverse();
  for (const sd of [1, -1]) {
    belt(H, C, sd > 0 ? yi : -yo, sd > 0 ? yo : -yi, th, step);
    paint(H);
    H.prismY(frame, sd > 0 ? yi + .02 : -yo + .04, sd > 0 ? yo - .04 : -yi - .02, P9);
    const face = sd*(yo-.04), inset = (q,d) => [q.p[0]-q.n[0]*d,face+sd*.012,q.p[1]-q.n[1]*d];
    H.mat(1);
    for (let i=0; i<path.length; i++) {
      const q = path[i], next = path[(i+1)%path.length];
      H.quad(inset(q,.012),inset(next,.012),inset(next,.071),inset(q,.071),STEEL);
      if (!close) continue;
      const [x,y,z] = inset(q,.114), [x1,,z1] = inset(next,.114);
      const rivets = Math.round(Math.hypot(x1-x,z1-z)/.17);
      for (let j=0; j<rivets; j++) {
        const t = (j+.5)/rivets;
        H.disc(x+(x1-x)*t, y, z+(z1-z)*t, .021, 6, sd, STEEL);
      }
    }
    // Final drive housings, access plates and the lower row of rollers.
    for (const hub of [C[0],C[3]]) {
      paint(H);
      H.tube([hub.x,face,hub.z],[hub.x,face+sd*.047,hub.z],hub.r*.51,hub.r*.46,12,P8);
      H.mat(1); H.disc(hub.x,face+sd*.052,hub.z,hub.r*.22,10,sd,STEEL);
    }
    if (close) {
      for (let i=0; i<12; i++) {
        const x = C[2].x + (C[1].x-C[2].x)*i/11;
        H.disc(x,face+sd*.006,.265,.079,8,sd,STEEL);
      }
      for (const x of [-2.48,-1.76,1.92,2.57]) {
        const foot = Tz*(.2+Math.max(0,Math.abs(x)/hl-.42));
        H.tube([x,face,foot],[x,face,Tz-.15],.021,.021,6,STEEL);
      }
    }
  }
  if (close) trackShoes(H,{th,tw,y0:yi},path);
  paint(H);
  const bodyTop = Tz - 0.42;
  H.prismY([[C[0].x - 0.1, bodyTop - 0.5], [C[1].x + 0.2, 0.55], [C[2].x - 0.2, 0.55], [C[3].x - 0.1, C[3].z], [C[4].x, bodyTop], [C[5].x - 0.2, bodyTop]].reverse(), -yi - 0.03, yi + 0.03, P8);
  // the cab: commander and driver behind their visors
  const cx0 = hl - 1.95, cx1 = hl - 1.15;
  block(H, bodyTop - 0.1, Tz, z => [cx1 - (z - bodyTop) * 0.15, cx0, 0.72], P1, 0.03);
  H.mat(1); for (const y of [-0.38, 0.38]) H.box(cx1 - (Tz - 0.3 - bodyTop) * 0.15 - 0.005, cx1 - (Tz - 0.3 - bodyTop) * 0.15 + 0.01, y - 0.14, y + 0.14, Tz - 0.33, Tz - 0.25, DARK, 0);
  for (const y of [-.38,.38]) {
    H.box(cx1-.036,cx1+.041,y-.184,y+.184,Tz-.244,Tz-.205,STEEL,.007);
    if (close) H.box(cx0+.078,cx1-.18,y-.243,y+.243,Tz-.01,Tz+.024,STEEL,.009);
  }
  for (const [,part,[x,y,z],kind] of mounts) {
    if (part !== 'Hull' || kind !== 'mg' || y !== 0) continue;
    const nose = C[0].x-.19;
    paint(H);
    H.tube([nose-.16,0,z],[nose+.12,0,z],.168,.11,10,P8);
    H.push(T(nose,0,z)); mg(H, x+.15-nose, .028); H.pop();
  }
  // roof: hatch, exhaust, the anti-grenade frame (timber ridge with netting, Mark I at Flers)
  paint(H); H.box(-1.0, -0.3, -0.35, 0.35, bodyTop, bodyTop + 0.08, P8, 0.01);
  H.mat(1); H.tube([-1.5, 0.25, bodyTop], [-1.5, 0.25, bodyTop + 0.35], 0.07, 0.07, 8, DARK);
  H.box(-2.35,-1.75,-.63,.63,bodyTop,bodyTop+.024,DARK,0);
  for (let i=0; i<7; i++) {
    const x = -2.34+i*.083;
    H.box(x,x+.045,-.62,.62,bodyTop+.021,bodyTop+.057,STEEL,0);
  }
  if (mk1) {
    const rz = bodyTop + 0.75, x0 = cx0 - 0.05, x1 = -hl + 1.2;
    H.mat(6);
    H.tube([x0, 0, rz], [x1, 0, rz], 0.04, 0.04, 6, WOOD);
    for (const x of [x0, (x0 + x1) / 2, x1]) for (const sd of [1, -1]) H.tube([x, 0, rz], [x, sd * yi * 0.95, bodyTop + 0.02], 0.03, 0.03, 6, WOOD);
    H.mat(1);
    // Open-wire lattice. The roof, engine vents and the shadow of the
    // support beams remain visible through the mesh from overhead.
    for (const sd of [1,-1]) {
      const pt = (x,t) => [x,sd*yi*.95*t,rz-.013+(bodyTop+.023-rz)*t];
      const grid = close ? 12 : 6;
      for (let i=1; i<=grid; i++) {
        const t = i/grid;
        H.quad(pt(x0,t-.014),pt(x1,t-.014),pt(x1,t),pt(x0,t),STEEL);
      }
      for (let i=1; i<4*grid; i++) {
        const x = x1 + (x0-x1)*i/(4*grid);
        H.quad(pt(x-.009,0),pt(x+.009,0),pt(x+.009,1),pt(x-.009,1),DARK);
      }
    }
  }
  // sponsons, on the outside of the track frames
  const sx0 = -1.35, sx1 = 1.55, sz0 = 0.55, sz1 = Math.min(Tz - 0.6, 1.9);
  for (const sd of [1, -1]) {
    paint(H);
    const a = sd > 0 ? yo - 0.05 : -hw + 0.12, b = sd > 0 ? hw - 0.12 : -yo + 0.05;
    H.prismY([[sx0, sz0], [sx1, sz0], [sx1 + 0.25, (sz0 + sz1) / 2], [sx1, sz1], [sx0, sz1], [sx0 - 0.2, (sz0 + sz1) / 2]], a, b, P1);
    const e = sd * (hw - 0.12), f = sd * hw; // the bevelled outer face
    H.prismY([[sx0 + 0.1, sz0 + 0.15], [sx1 - 0.05, sz0 + 0.15], [sx1 + 0.1, (sz0 + sz1) / 2], [sx1 - 0.05, sz1 - 0.15], [sx0 + 0.1, sz1 - 0.15], [sx0 - 0.05, (sz0 + sz1) / 2]], Math.min(e, f), Math.max(e, f), P9);
    H.mat(1); H.box(sx0 + 0.2, sx0 + 0.75, f-.012, f+.012, sz0 + 0.1, sz1 - 0.2, DARK, 0);
    paint(H);
    H.box(sx0+.227,sx0+.723,f-.029,f+.029,sz0+.126,sz1-.226,P8,.008);
    H.mat(1);
    for (const z of [sz0+.25,sz1-.34]) H.tube([sx0+.222,f+sd*.03,z],[sx0+.403,f+sd*.03,z],.022,.022,6,STEEL);
    H.tube([sx0,sd*(hw-.17),sz1],[sx1,sd*(hw-.17),sz1],.032,.032,6,STEEL);
    for (const m of mounts) { if (Math.sign(m[2][1]) !== sd) continue; const [mx, my, mz] = m[2];
      if (m[3] === 'gun') { H.mat(0, 1); H.tube([mx - 0.25, sd * (hw - 0.1), mz], [mx + 0.25, sd * (hw - 0.1), mz], 0.26, 0.26, 14, P9, { rings: [[0, 0.18], [0.3, 0.27], [0.7, 0.27], [1, 0.2]] }); }
      else { H.mat(1); H.push(T(mx, sd * hw, mz)); mg(H, 0.55, 0.035, DARK); H.pop(); } }
  }
  // the fixed guns (all but the first, which is the gun mesh)
  const gun = { len: 1.75, r: 0.04, brake: '' }, g0 = guns[0];
  for (const m of guns.slice(1)) { H.push(T(m[2][0], m[2][1], m[2][2])); gunTube(H, gun); H.pop(); }
  // the steering tail of the Mark I: a boom and two wheels behind the hull
  if (mk1) {
    const tx = -hl - 1.55, rw = 0.68; paint(H);
    for (const sd of [1, -1]) H.tube([-hl + 0.6, sd * 0.45, 1.25], [tx, sd * 0.45, rw], 0.08, 0.07, 8, P8);
    H.tube([tx, -0.75, rw], [tx, 0.75, rw], 0.06, 0.06, 8, P8);
    // Open spokes rotate about the same axle as the steel tyres.
    for (const sd of [1,-1]) {
      const a = sd*.42, b = sd*.66, mid = (a+b)/2;
      H.mat(1);
      H.lathe(tx,rw,[[rw-.067,a],[rw,a],[rw,b],[rw-.067,b],[rw-.067,a]],24,STEEL,{spin:1/rw});
      H.m = [0,tx,rw,1/rw];
      H.tube([tx,a,rw],[tx,b,rw],.144,.14,10,P8);
      for (let i=0; i<10; i++) {
        const phi = i*Math.PI/5;
        H.tube([tx,mid,rw],[tx+(rw-.038)*Math.cos(phi),mid,rw+(rw-.038)*Math.sin(phi)],.037,.026,6,P8);
      }
    }
  }
  return { gunAt: g0 ? g0[2] : [sx1, hw - 0.1, (sz0 + sz1) / 2], gun, hz: {}, hullZ: Tz, casemate: true, rhomboid: true, halfGauge:(yi+yo)*.5 };
}

// Any other type: bevelled boxes with tracks and wheels inside the replay's boxes.
function generic(H, Tu, v, k) {
  const L = v.hull.length_m, W = v.hull.width_m, c = v.hull.clearance_m, Tz = c + v.hull.height_m, hl = L / 2, hw = W / 2;
  const tw = Math.min(0.5, W * 0.16), ti = hw - tw, th = 0.05, rw = Math.max(0.2, Math.min(0.4, c * 0.6));
  const n = Math.max(4, Math.round((L - 1.4) / (2.2 * rw))), G = { th, tw, y0: ti, style: 'disc', wheels: [], rollers: null, spr: { x: hl - 0.35, z: c + 0.25, r: 0.3, teeth: 14 }, idl: { x: -hl + 0.35, z: c + 0.15, r: 0.28 } };
  for (let i = 0; i < n; i++) G.wheels.push({ x: (L - 1.6) / 2 - i * (L - 1.6) / (n - 1), r: rw, dual: false });
  for (const sd of [1, -1]) runningGear(H, G, sd);
  paint(H); H.box(-hl + 0.1, hl - 0.2, -ti, ti, c, c + 0.6, P8, 0.03);
  block(H, c + 0.55, Tz, z => [hl - 0.05 - (z - c - 0.55) * 0.4, -hl + 0.05, hw - 0.02], P1, 0.03);
  const hz = {}; let gunAt = null;
  if (v.turret) {
    const Tt = v.turret, Lh = Tt.length_m / 2, Wh = Tt.width_m / 2, Ht = Tt.height_m;
    paint(Tu); Tu.loft([ring(-0.04, Lh, -Lh, Wh, 0.1), ring(0.04, Lh, -Lh, Wh, 0.1), ring(Ht - 0.04, Lh * 0.85, -Lh * 0.95, Wh * 0.85, 0.1), ring(Ht, Lh * 0.82, -Lh * 0.92, Wh * 0.82, 0.1)], P1);
    gunAt = ((v.mounts || []).find(m => m[3] === 'gun') || [0, 0, [Lh, 0, Ht * 0.45]])[2];
    (v.slots || []).forEach((sl, si) => { if (sl[1] === 'Turret' && sl[3]) hz[si] = Ht; });
  }
  (v.slots || []).forEach((sl, si) => { if (sl[1] === 'Hull' && sl[3]) hz[si] = Tz; });
  return { gunAt: gunAt || [hl - 0.3, 0, Tz - 0.4], gun: { len: 2.8, r: 0.05, brake: '' }, hz, hullZ: Tz, casemate: !v.turret };
}

// ---------------------------------------------------------------------------------------------
// Markings atlas: the US star (plain, and in a ring for the deck), the Balkenkreuz, and each
// German vehicle's turret number. One canvas per replay.
const MARK = { cv: null, uv: { num: [] } };
function buildMarks(platforms) {
  const cv = document.createElement('canvas'); cv.width = 1024; cv.height = 512; const g = cv.getContext('2d');
  const star = (cx, cy, R, fill) => { g.beginPath(); for (let i = 0; i < 10; i++) { const a = -Math.PI / 2 + i * Math.PI / 5, r = i % 2 ? R * 0.382 : R; g.lineTo(cx + Math.cos(a) * r, cy + Math.sin(a) * r); } g.closePath(); g.fillStyle = fill; g.fill(); };
  star(64, 64, 60, '#e8e6dc'); MARK.uv.star = [0, 0, 128 / 1024, 128 / 512];
  g.strokeStyle = '#e8e6dc'; g.lineWidth = 9; g.beginPath(); g.arc(192, 64, 56, 0, 7); g.stroke(); star(192, 64, 50, '#e8e6dc'); MARK.uv.starC = [128 / 1024, 0, 256 / 1024, 128 / 512];
  // Balkenkreuz: white outline, black centre
  const bk = (cx, cy, R, a, col) => { g.fillStyle = col; g.fillRect(cx - a, cy - R, 2 * a, 2 * R); g.fillRect(cx - R, cy - a, 2 * R, 2 * a); };
  g.fillStyle = '#16140f'; bk(320, 64, 58, 22, '#e6e2d6'); bk(320, 64, 50, 12, '#16140f'); MARK.uv.cross = [256 / 1024, 0, 384 / 1024, 128 / 512];
  MARK.uv.num = [];
  let slot = 0;
  platforms.forEach((v, k) => {
    if (v.side === 0 || slot >= 24) return;
    const col = slot % 6, row = Math.floor(slot / 6), x = col * 170, y = 140 + row * 90; slot++;
    const n = `${4 + Math.floor(h2(k, 1) * 5)}${1 + (k % 4)}${1 + Math.floor(h2(k, 2) * 4)}`;
    g.font = 'bold 76px "Arial Black", Arial, sans-serif'; g.textAlign = 'center'; g.textBaseline = 'middle';
    g.lineWidth = 8; g.strokeStyle = '#e6e2d6'; g.strokeText(n, x + 85, y + 45); g.fillStyle = h2(k, 3) < 0.5 ? '#8e1f16' : '#17150f'; g.fillText(n, x + 85, y + 45);
    MARK.uv.num[k] = [x / 1024, y / 512, (x + 170) / 1024, (y + 90) / 512];
  });
  MARK.cv = cv;
  return cv;
}

// Build the parts of vehicle k (GPU buffers). spec: from vehicles.js specOf (kind, paint).
function buildModel(v, k, S, gearCache, close = false) {
  const H = new MeshBuilder(16384), Tu = new MeshBuilder(8192), Gn = new MeshBuilder(1024);
  const ger = S.paint === 'dg', t = (v.type + ' ' + v.name).toLowerCase();
  let info;
  if (S.kind === 'r35' || S.kind === 'h39') info = lightTank(H, Tu, v, S, gearCache, close);
  else if (S.kind === 'b1bis' || S.kind === 'd2') info = apx4Tank(H, Tu, v, S, gearCache, close);
  else if (S.kind === 'sherman') info = sherman(H, Tu, v, k, /76/.test(t), gearCache);
  else if (S.kind === 'pz4') info = pz4(H, Tu, v, k, ger, gearCache);
  else if (S.kind === 'panther') info = panther(H, Tu, v, k, ger, gearCache);
  else if (S.kind === 'stug') info = stug(H, v, k, ger, gearCache);
  else if (S.kind === 'rhomboid') info = rhomboid(H, v, close);
  else if (S.kind === 'atgun') info = buildGunModel(H, v); // towed gun: upper carriage (js/atguns.js)
  else if (isPostwarTank(S)) info = postwarTank(H, Tu, v, S, close);
  else info = generic(H, Tu, v, k);
  gunTube(Gn, info.gun);
  const o = { ...info, hull: meshVAO(H.data()), turret: Tu.count ? meshVAO(Tu.data()) : null, gunMesh: meshVAO(Gn.data()) };
  o.tris = (o.hull.count + (o.turret ? o.turret.count : 0) + o.gunMesh.count) / 3;
  return o;
}
function freeModel(o) { if (!o) return; freeVAO(o.hull); freeVAO(o.turret); freeVAO(o.gunMesh); }

export { MARK, buildMarks, buildModel, freeModel };
