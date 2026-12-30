// Buildings: houses, barns and farm ranges inferred from the replay's tall walls (decoration: the
// replay has walls, not buildings; SCHEMA.md "Not exported").
//
// In snow country, a small closed masonry rectangle gets one roof on its
// actual walls. For open frontages the older inference below still applies.
// A wall 3 m or more high is a house front. Collinear pieces make one frontage (gaps under 3.2 m
// are its doors and windows: the replay's openings, closed above by a lintel). A frontage faces a
// parallel one within 70 m (Singling's street front and its rear range, Kommerscheidt's two rows);
// the houses stand on the inner side, ~10 m deep (a frontage alone builds toward the other tall
// walls near it, e.g. Hougoumont's three ranges round the yard). Each frontage is cut into houses
// 8-15 m long, each with its own eaves and ridge height, roof colour and render; back walls and
// gable ends carry windows and doors (wall shader materials 8 and 10), roofs are tiles (9), with a
// chimney. Roofs open in the canopy cut-away circles (js/aids.js).
import { BIO, LOOK } from './state.js';
import { farmChimney } from './farm-openings.js';
import { farmOutlines, finishFarm } from './farm-roofs.js';
import { clamp, h2, mix3 } from './math.js';

function frontages(walls) {
  const tall = walls.filter(w => w.hgt >= 3 && !/wire|hedge|earth/i.test(w.mat));
  const L = [];
  for (const w of tall) {
    let a = Math.atan2(w.by - w.ay, w.bx - w.ax); if (a < 0) a += Math.PI; if (a >= Math.PI - 1e-6) a -= Math.PI;
    const ux = Math.cos(a), uy = Math.sin(a), nx = -uy, ny = ux, o = nx * w.ax + ny * w.ay;
    let s0 = ux * w.ax + uy * w.ay, s1 = ux * w.bx + uy * w.by; if (s0 > s1) [s0, s1] = [s1, s0];
    let f = L.find(l => Math.abs(l.a - a) < 0.02 && Math.abs(l.o - o) < 0.6 && s0 < l.s1 + 3.2 && s1 > l.s0 - 3.2);
    if (!f) { f = { a, ux, uy, nx, ny, o, s0, s1, segs: [], hgt: w.hgt, th: w.th, mat: w.mat }; L.push(f); }
    f.segs.push([s0, s1]); f.s0 = Math.min(f.s0, s0); f.s1 = Math.max(f.s1, s1); f.hgt = Math.max(f.hgt, w.hgt); f.th = Math.max(f.th, w.th);
  }
  // merge frontages that came together late, then list each one's openings
  for (let i = 0; i < L.length; i++) for (let j = i + 1; j < L.length; j++) {
    const A = L[i], B = L[j];
    if (Math.abs(A.a - B.a) < 0.02 && Math.abs(A.o - B.o) < 0.6 && B.s0 < A.s1 + 3.2 && B.s1 > A.s0 - 3.2) { A.segs.push(...B.segs); A.s0 = Math.min(A.s0, B.s0); A.s1 = Math.max(A.s1, B.s1); L.splice(j, 1); j = i; }
  }
  for (const f of L) {
    f.segs.sort((p, q) => p[0] - q[0]); f.gaps = [];
    let e = f.segs[0][1];
    for (const [s0, s1] of f.segs) { if (s0 > e + 0.05 && s0 - e < 3.2) f.gaps.push([e, s0]); e = Math.max(e, s1); }
  }
  return L.filter(f => f.s1 - f.s0 > 4);
}

export function houseLayout(walls,railway=false) {
  // The replay omits roof materials. Limit the compact pitched-roof rule
  // to the snowy biome, leaving desert compounds and concrete forts alone.
  const farms = BIO.snow ? farmOutlines(walls) : [];
  const towers=railway ? farmOutlines(walls,12).filter(h=>h.hgt>9) : [];
  const towerWalls=new Set();
  if (towers.length) {
    // Low sills share both endpoints with the adjacent tower piers.
    const ends=new Set();
    for (const f of towers) for (const e of f.ring) for (const {w} of e.spans) {
      towerWalls.add(w);
      ends.add(w.ax+','+w.ay);
      ends.add(w.bx+','+w.by);
    }
    for (const w of walls) {
      if (w.mat==='Stone' && w.hgt<3 && ends.has(w.ax+','+w.ay) && ends.has(w.bx+','+w.by))
        towerWalls.add(w);
    }
  }
  const piers = new Set(towerWalls);
  for (const f of farms) for (const e of f.ring) for (const s of e.spans) piers.add(s.w);
  return {farms,piers,towers,towerWalls};
}

// quad(corners[4], normal, colour 0-255, [[u, v, mat] x4]) as in scene.js buildWalls.
function buildHouses(walls, quad, groundZ, {farms,piers} = houseLayout(walls)) {
  if (piers.size) walls = walls.filter(w => !piers.has(w));
  const F = frontages(walls); if (!F.length && !farms.length) return 0;
  const B = BIO, era = LOOK?.era || '1944', winter = /winter/.test(String(B.season || ''));
  const pitch = (winter && era === '1944' ? 27 : 40) * Math.PI / 180; // Lorraine's low Roman-tile roofs; steeper elsewhere
  const roofCols = winter && era === '1944' ? [[150, 82, 60], [134, 74, 56], [160, 98, 70], [122, 70, 54]] : [[132, 66, 50], [118, 60, 48], [92, 88, 92], [146, 84, 60]];
  const renders = [[196, 184, 160], [204, 190, 158], [176, 164, 146], [188, 170, 140], [210, 204, 190]];
  // pairs and inner sides
  for (const f of F) {
    let best = null;
    for (const g of F) {
      if (g === f || Math.abs(g.a - f.a) > 0.02) continue;
      const d = g.o - f.o, ov = Math.min(f.s1, g.s1) - Math.max(f.s0, g.s0);
      if (Math.abs(d) < 4 || Math.abs(d) > 70 || ov < 0.4 * Math.min(f.s1 - f.s0, g.s1 - g.s0)) continue;
      if (!best || Math.abs(d) < Math.abs(best.d)) best = { g, d };
    }
    if (best) { f.side = Math.sign(best.d); f.depth = Math.abs(best.d) <= 16 ? Math.abs(best.d) - f.th / 2 : clamp(Math.abs(best.d) * 0.33, 7, 11); f.span = Math.abs(best.d) <= 16; f.partner = best.g; }
    else {
      let cx = 0, cy = 0, n = 0; const mx = f.ux * (f.s0 + f.s1) / 2 + f.nx * f.o, my = f.uy * (f.s0 + f.s1) / 2 + f.ny * f.o;
      for (const g of F) { if (g === f) continue; const gx = g.ux * (g.s0 + g.s1) / 2 + g.nx * g.o, gy = g.uy * (g.s0 + g.s1) / 2 + g.ny * g.o; if (Math.hypot(gx - mx, gy - my) < 140) { cx += gx; cy += gy; n++; } }
      f.side = n ? Math.sign(((cx / n - mx) * f.nx + (cy / n - my) * f.ny)) || 1 : 1; f.depth = 8;
    }
  }
  let houses = 0;
  const P = (f, s, d, z) => [f.ux * s + f.nx * (f.o + d * f.side), f.uy * s + f.ny * (f.o + d * f.side), z];
  function pitched(f, s, s1, zE, zR, pitch, rc, seed) {
    const len = s1-s, D = f.depth;
    const inN = [f.nx*f.side,f.ny*f.side,0], outN = [-inN[0],-inN[1],0];
    // roof: two slopes with an overhang, ridge along the frontage
    const ov = 0.45, run = D / 2 + ov, drop = ov * Math.tan(pitch);
    const slopeL = Math.hypot(run, zR - (zE - drop));
    for (const sd of [0, 1]) { // 0: the front slope (over the frontage), 1: the back
      const dE = sd ? D + ov : -ov, e0 = P(f, s - 0.3, dE, zE - drop), e1 = P(f, s1 + 0.3, dE, zE - drop), r0 = P(f, s - 0.3, D / 2, zR), r1 = P(f, s1 + 0.3, D / 2, zR);
      const hz = Math.cos(pitch), hn = Math.sin(pitch), dir = sd ? inN : outN, n = [dir[0] * hn, dir[1] * hn, hz];
      const cc = rc.map(v => v * (0.92 + 0.12 * h2(seed, 9 + sd)));
      const pts = [e0, e1, r1, r0], uv = [[s - 0.3, 0, 9], [s1 + 0.3, 0, 9], [s1 + 0.3, slopeL, 9], [s - 0.3, slopeL, 9]];
      // wind it so the face looks up
      const cr = ((e1[0] - e0[0]) * (r0[1] - e0[1]) - (e1[1] - e0[1]) * (r0[0] - e0[0]));
      quad(cr > 0 ? pts : [pts[1], pts[0], pts[3], pts[2]], n, cc, cr > 0 ? uv : [uv[1], uv[0], uv[3], uv[2]]);
      if (f.ring) { // bargeboards at both gable ends
        for (const [a,b,sign] of [[e0,r0,-1],[e1,r1,1]]) {
          const lower = p => [p[0],p[1],p[2]-.16];
          quad([lower(a),lower(b),b,a],[sign*f.ux,sign*f.uy,0],[75,68,58],
            [[0,0,0],[slopeL,0,0],[slopeL,.16,0],[0,.16,0]]);
        }
      }
      // fascia under the eave edge
      const fz = 0.18, f0 = [e0[0], e0[1], e0[2] - fz], f1 = [e1[0], e1[1], e1[2] - fz];
      quad([f0, f1, e1, e0], [dir[0], dir[1], 0], [70, 60, 50], [[s, 0, 0], [s1, 0, 0], [s1, fz, 0], [s, fz, 0]]);
    }
    // chimney on the ridge
    if (f.ring) farmChimney(f,zR,seed,quad);
    else if (h2(seed, 12) < 0.8) {
      const cs = s + len * (0.2 + 0.6 * h2(seed, 13)), cd = D / 2 + (h2(seed, 14) - 0.5) * 1.2, w2 = 0.35, z0 = zR - 1.2, z1 = zR + 0.9;
      const c = [[-w2, -w2], [w2, -w2], [w2, w2], [-w2, w2]].map(([a, b]) => P(f, cs + a, cd + b, 0));
      const chc = f.mat === 'Brick' || h2(seed, 15) < 0.5 ? [140, 80, 60] : B.stone;
      for (let e = 0; e < 4; e++) { const A = c[e], Bq = c[(e + 1) % 4], nx = Bq[1] - A[1], ny = -(Bq[0] - A[0]), l = Math.hypot(nx, ny) || 1; quad([[A[0], A[1], z0], [Bq[0], Bq[1], z0], [Bq[0], Bq[1], z1], [A[0], A[1], z1]], [nx / l, ny / l, 0], chc, [[e, 0, 13], [e + 0.7, 0, 13], [e + 0.7, 2.1, 13], [e, 2.1, 13]]); }
      quad(c.map(p => [p[0], p[1], z1]), [0, 0, 1], [40, 36, 34], [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0]]);
    }
  }
  for (const f of farms) {
    const {zE,zR,pitch,seed} = finishFarm(f,groundZ,quad,B.stone);
    const colour = h2(seed,3)<.6 ? [83,82,85] : [131,77,56];
    pitched(f,f.s0,f.s1,zE,zR,pitch,colour,seed);
    houses++;
  }
  for (const f of F) {
    if (f.span && f.partner && f.partner.span && f.partner.partner === f && F.indexOf(f.partner) < F.indexOf(f)) continue; // one roof for a narrow pair
    const inN = [f.nx * f.side, f.ny * f.side, 0], outN = [-inN[0], -inN[1], 0], alongN = [f.ux, f.uy, 0];
    // lintels over the frontage's openings: wall from 2.3 m to the top
    for (const [g0, g1] of f.gaps) {
      const z0 = groundZ(...P(f, (g0 + g1) / 2, 0, 0).slice(0, 2)) + 2.3, top = z0 - 2.3 + f.hgt;
      for (const sd of [-1, 1]) {
        const off = f.th / 2 * sd * f.side;
        const a = [f.ux * g0 + f.nx * (f.o + off), f.uy * g0 + f.ny * (f.o + off)], b = [f.ux * g1 + f.nx * (f.o + off), f.uy * g1 + f.ny * (f.o + off)];
        const n = sd > 0 ? inN : outN, m = f.mat === 'Brick' ? 11 : 10;
        quad(sd > 0 ? [[a[0], a[1], z0], [b[0], b[1], z0], [b[0], b[1], top], [a[0], a[1], top]] : [[b[0], b[1], z0], [a[0], a[1], z0], [a[0], a[1], top], [b[0], b[1], top]], n, f.mat === 'Brick' ? [150, 84, 62] : B.stone, [[g0, 2.3, m], [g1, 2.3, m], [g1, f.hgt, m], [g0, f.hgt, m]].map(q => sd > 0 ? q : q));
      }
      const zb = z0 - 0.02, a1 = P(f, g0, -f.th / 2, zb), b1 = P(f, g1, -f.th / 2, zb), b2 = P(f, g1, f.th / 2, zb), a2 = P(f, g0, f.th / 2, zb);
      quad([a1, b1, b2, a2], [0, 0, -1], [90, 84, 76], [[g0, 2.3, 0], [g1, 2.3, 0], [g1, 2.3, 0], [g0, 2.3, 0]]); // lintel soffit
    }
    // houses along the frontage
    let s = f.s0, k = 0;
    while (s < f.s1 - 0.5) {
      const r = h2(Math.round(f.o * 3 + s), k + 7);
      let len = 8 + 7 * r; if (f.s1 - (s + len) < 6) len = f.s1 - s;
      const s1 = s + len, D = f.depth, seed = Math.round(f.o * 7 + s * 3);
      const eave = f.hgt + 0.15 + 0.55 * h2(seed, 1), ridgeH = eave + D / 2 * Math.tan(pitch) * (0.8 + 0.45 * h2(seed, 2));
      const zs = [P(f, s, 0, 0), P(f, s1, 0, 0), P(f, s1, D, 0), P(f, s, D, 0)].map(p => groundZ(p[0], p[1]));
      const zg = Math.min(...zs) - 0.3, zt = Math.max(...zs);
      const rc = roofCols[Math.floor(h2(seed, 3) * roofCols.length)].map(v => v * (0.82 + 0.36 * h2(seed, 7))), wc = f.mat === 'Brick' ? [150, 84, 62] : renders[Math.floor(h2(seed, 4) * renders.length)];
      const wm = f.mat === 'Brick' ? 14 : 8;
      // back wall (windows and doors) and the two ends, up to the eaves
      const bA = P(f, s, D, zg), bB = P(f, s1, D, zg);
      const top = z => z + (zt - zg) + eave - 0.3;
      quad([bB, bA, [bA[0], bA[1], top(zg)], [bB[0], bB[1], top(zg)]], inN, wc, [[s1, -0.3, wm], [s, -0.3, wm], [s, eave, wm], [s1, eave, wm]]);
      for (const [se, sg] of [[s, -1], [s1, 1]]) {
        const a = P(f, se, f.th / 2, zg), b = P(f, se, D, zg), n = [f.ux * sg, f.uy * sg, 0], zz = top(zg);
        const pts = [[a[0], a[1], zg], [b[0], b[1], zg], [b[0], b[1], zz], [a[0], a[1], zz]];
        quad(sg > 0 ? pts : [pts[1], pts[0], pts[3], pts[2]], n, wc, (sg > 0 ? [[0, -0.3], [D, -0.3], [D, eave], [0, eave]] : [[D, -0.3], [0, -0.3], [0, eave], [D, eave]]).map(q => [q[0] + seed % 5, q[1], wm]));
        // gable triangle above the eaves
        const g0 = P(f, se, -0.05, zz), g1 = P(f, se, D + 0.05, zz), gr = P(f, se, D / 2, zg + (zt - zg) + ridgeH - 0.3);
        const tri = sg > 0 ? [g0, g1, gr, gr] : [g1, g0, gr, gr];
        quad(tri, n, wc, [[0, eave, wm], [D, eave, wm], [D / 2, ridgeH, wm], [D / 2, ridgeH, wm]]);
      }
      pitched(f, s, s1, top(zg), zg + (zt - zg) + ridgeH - .3, pitch, rc, seed);
      houses++; s = s1; k++;
    }
  }
  return houses;
}

export { buildHouses, frontages };
