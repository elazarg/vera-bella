// Scene: terrain mesh, albedo (with worn ground), walls and their shadows, dug positions,
// wire, scenery. Built once per replay (buildScene), freed by disposeScene.
import { BIO, LOOK, M, SCENE, TER, manifestBiome, set, tNow } from './state.js';
import { BIOMES, ERAS, SCENARIO_BIOME } from './catalogue.js';
import { TUNE, detectEra, sideStyles } from './config.js';
import { eraLook, personLooks, platformLook, setWallLooks, wallLook } from './look.js';
import { clamp, fbm, h2, h3, lerp, mix3, smooth, vnoise } from './math.js';
import { cam } from './camera.js';
import { openingCenter } from './query.js';
import { buildSoldierAtlas, fxSprites, makeAtlas, treeSprite, wkind } from './sprites.js';
import { Batch, PR, gl, lineQuad, texFromCanvas } from './gl.js';
import { cross, nrm, sub } from './mesh.js';
import { setupFigures } from './figures.js';
import { SHM } from './shadow.js';
import { aidsPreFrame, drawXray } from './aids.js';
import { buildHouses } from './buildings.js';
import { engWire } from './engineering.js';
import { nightLight } from './weather.js';
import { VEG, buildVegetation, woodFloor, disposeVegetation, drawVegShadow, drawVegetation, vegBlobShadows, vegPreFrame } from './vegetation.js';

function groundH(x, y) { // raw metres
  const t = TER, fx = clamp(x / t.cell, 0, t.nx - 1.001), fy = clamp(y / t.cell, 0, t.ny - 1.001);
  const i = Math.floor(fx), j = Math.floor(fy), u = fx - i, v = fy - j, k = j * t.nx + i, H = t.height;
  return lerp(lerp(H[k], H[k + 1], u), lerp(H[k + t.nx], H[k + t.nx + 1], u), v);
}
const groundZ = (x, y) => groundH(x, y) * TUNE.zEx;
function vegAt(x, y) { const t = TER, i = clamp(Math.round(x / t.cell), 0, t.nx - 1), j = clamp(Math.round(y / t.cell), 0, t.ny - 1); return [t.vegH[j * t.nx + i], t.vegK[j * t.nx + i]]; }

// Terrain mesh: every node of the height grid (and a skirt round the edge), in one vertex buffer.
// Indices: the skirt, then the grid by chunks of CHUNK x CHUNK cells, at level 0 (every node) and,
// on large grids, coarser levels that keep every 2^L-th node. The camera is orthographic, so one
// level serves the whole view (no cracks between chunks): drawTerrain picks the finest level
// whose cells are at least LOD_CELL_PX pixels across, and skips chunks outside the view.
const CHUNK = 64, LOD_MIN_NODES = new URLSearchParams(location.search).get('lod') === '0' ? Infinity : 200000, LOD_CELL_PX = 5; // ?lod=0: every node, always (for comparisons)
function buildTerrainMesh() {
  const t = TER, nx = t.nx, ny = t.ny, H = t.height, ex = TUNE.zEx;
  let hmin = Infinity; for (const h of H) hmin = Math.min(hmin, h);
  const base = hmin * ex - 4;
  const nv = nx * ny, skirtV = 2 * (2 * nx + 2 * ny);
  const V = new Float32Array((nv + skirtV) * 7);
  const hh = (i, j) => H[clamp(j, 0, ny - 1) * nx + clamp(i, 0, nx - 1)];
  const reliefStep = Math.max(1, Math.round(8 / t.cell));
  const surround = (i, j, d) => (hh(i - d, j) + hh(i + d, j) + hh(i, j - d) + hh(i, j + d)) * 0.25;
  const se = ex * TUNE.shadeEx;
  for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) {
    const k = j * nx + i, o = k * 7;
    const dx = (hh(i + 1, j) - hh(i - 1, j)) * se / (2 * t.cell), dy = (hh(i, j + 1) - hh(i, j - 1)) * se / (2 * t.cell);
    const l = Math.hypot(dx, dy, 1);
    const hollow = lerp(surround(i, j, reliefStep), surround(i, j, reliefStep * 2), 0.35) - H[k];
    V[o] = i * t.cell; V[o + 1] = j * t.cell; V[o + 2] = H[k] * ex; V[o + 3] = -dx / l; V[o + 4] = -dy / l; V[o + 5] = 1 / l; V[o + 6] = clamp(0.82 - hollow * 0.34, 0.44, 1);
  }
  const levels = nv > LOD_MIN_NODES ? 4 : 1, ncx = Math.ceil((nx - 1) / CHUNK), ncy = Math.ceil((ny - 1) / CHUNK);
  let cap = 6 * (2 * nx + 2 * ny); for (let L = 0; L < levels; L++) cap += 6 * (Math.ceil((nx - 1) / (1 << L)) + 1) * (Math.ceil((ny - 1) / (1 << L)) + 1);
  const I = new Uint32Array(cap); let ni = 0;
  // skirt
  let v = nv;
  const edge = (pts, nrm) => {
    const s = v;
    for (const [i, j] of pts) { const x = i * t.cell, y = j * t.cell, z = H[j * nx + i] * ex; V.set([x, y, z, nrm[0], nrm[1], 0, -1], v++ * 7); V.set([x, y, base, nrm[0], nrm[1], 0, -1], v++ * 7); }
    for (let q = 0; q < pts.length - 1; q++) { const a = s + q * 2; I[ni++] = a; I[ni++] = a + 1; I[ni++] = a + 2; I[ni++] = a + 1; I[ni++] = a + 3; I[ni++] = a + 2; }
  };
  edge([...Array(nx).keys()].map(i => [i, 0]), [0, -1]);
  edge([...Array(nx).keys()].map(i => [i, ny - 1]), [0, 1]);
  edge([...Array(ny).keys()].map(j => [0, j]), [-1, 0]);
  edge([...Array(ny).keys()].map(j => [nx - 1, j]), [1, 0]);
  const skirt = ni, chunks = [];
  for (let cy = 0; cy < ncy; cy++) for (let cx = 0; cx < ncx; cx++) {
    const i0 = cx * CHUNK, i1 = Math.min(nx - 1, i0 + CHUNK), j0 = cy * CHUNK, j1 = Math.min(ny - 1, j0 + CHUNK);
    let zmin = Infinity, zmax = -Infinity;
    for (let j = j0; j <= j1; j++) for (let i = i0; i <= i1; i++) { const z = H[j * nx + i]; if (z < zmin) zmin = z; if (z > zmax) zmax = z; }
    chunks.push({ x0: i0 * t.cell, x1: i1 * t.cell, y0: j0 * t.cell, y1: j1 * t.cell, z0: zmin * ex, z1: zmax * ex, i0, i1, j0, j1, at: [] });
  }
  for (let L = 0; L < levels; L++) {
    const st = 1 << L;
    for (const c of chunks) {
      const cols = [], rows = [];
      for (let i = c.i0; i < c.i1; i += st) cols.push(i); cols.push(c.i1);
      for (let j = c.j0; j < c.j1; j += st) rows.push(j); rows.push(c.j1);
      const first = ni;
      for (let b = 0; b + 1 < rows.length; b++) for (let a = 0; a + 1 < cols.length; a++) {
        const k = rows[b] * nx + cols[a], kr = rows[b] * nx + cols[a + 1], ku = rows[b + 1] * nx + cols[a], kru = rows[b + 1] * nx + cols[a + 1];
        I[ni++] = k; I[ni++] = kr; I[ni++] = ku; I[ni++] = kr; I[ni++] = kru; I[ni++] = ku;
      }
      c.at.push([first, ni - first]);
    }
  }
  const vao = gl.createVertexArray(); gl.bindVertexArray(vao);
  const vb = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, vb); gl.bufferData(gl.ARRAY_BUFFER, V, gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 28, 0);
  gl.enableVertexAttribArray(1); gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 28, 12);
  gl.enableVertexAttribArray(2); gl.vertexAttribPointer(2, 1, gl.FLOAT, false, 28, 24);
  const ib = gl.createBuffer(); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, I.subarray(0, ni), gl.STATIC_DRAW);
  gl.bindVertexArray(null);
  return { vao, bufs: [vb, ib], count: ni, base, skirt, chunks, levels, drawn: 0, level: 0 };
}
// Draw the terrain (VAO bound by the caller or here): the skirt, then the chunks in view at the
// level for this zoom. On a small grid (one level) every chunk is drawn, as one call.
function drawTerrain(T, VP) {
  gl.bindVertexArray(T.vao);
  if (T.levels === 1) { gl.drawElements(gl.TRIANGLES, T.count, gl.UNSIGNED_INT, 0); T.drawn = T.count / 3; return; }
  gl.drawElements(gl.TRIANGLES, T.skirt, gl.UNSIGNED_INT, 0);
  const L = clamp(Math.ceil(Math.log2(LOD_CELL_PX / Math.max(1e-6, TER.cell * cam.zoom))), 0, T.levels - 1); // cells at least LOD_CELL_PX px across
  let drawn = T.skirt, runA = -1, runN = 0;
  const flush = () => { if (runN) gl.drawElements(gl.TRIANGLES, runN, gl.UNSIGNED_INT, runA * 4); drawn += runN; runN = 0; runA = -1; };
  for (const c of T.chunks) {
    // the chunk's box in clip space (8 corners): skip it when it is wholly off one side of the view
    let ox0 = 0, ox1 = 0, oy0 = 0, oy1 = 0;
    for (let q = 0; q < 8; q++) {
      const x = q & 1 ? c.x1 : c.x0, y = q & 2 ? c.y1 : c.y0, z = q & 4 ? c.z1 + 30 : c.z0 - 2;
      const px = VP[0] * x + VP[4] * y + VP[8] * z + VP[12], py = VP[1] * x + VP[5] * y + VP[9] * z + VP[13];
      ox0 += px < -1.02; ox1 += px > 1.02; oy0 += py < -1.02; oy1 += py > 1.02;
    }
    if (ox0 === 8 || ox1 === 8 || oy0 === 8 || oy1 === 8) { flush(); continue; }
    const [a, n] = c.at[L];
    if (runN && runA + runN === a) runN += n; else { flush(); runA = a; runN = n; }
  }
  flush();
  T.drawn = drawn / 3; T.level = L;
}

// Static ground features derived from the walls: foxholes (small rings of earth around a man)
// and trenches (two parallel earth parapets close together). Decoration, not data.
function groundFeatures() {
  if (TER.exc) return { foxholes: [], trenches: [], exc: TER.exc };
  // Fallback for replays without `excavations`: infer holes and trenches from wall layouts.
  const earth = TER.walls.filter(w => w.mat === 'Earth');
  const short = earth.filter(w => Math.hypot(w.bx - w.ax, w.by - w.ay) < 2.6);
  const holes = [];
  for (const w of short) {
    const cx = (w.ax + w.bx) / 2, cy = (w.ay + w.by) / 2;
    let h = holes.find(h => Math.hypot(h.sx / h.n - cx, h.sy / h.n - cy) < 2.2);
    if (!h) { h = { sx: 0, sy: 0, n: 0 }; holes.push(h); }
    h.sx += cx; h.sy += cy; h.n++;
  }
  const foxholes = holes.filter(h => h.n >= 2).map(h => ({ x: h.sx / h.n, y: h.sy / h.n }));
  const trenches = [];
  const long = earth.filter(w => Math.hypot(w.bx - w.ax, w.by - w.ay) >= 6);
  for (let a = 0; a < long.length; a++) for (let b = a + 1; b < long.length; b++) {
    const A = long[a], B = long[b];
    const dA = [A.bx - A.ax, A.by - A.ay], lA = Math.hypot(...dA), uA = [dA[0] / lA, dA[1] / lA];
    const dB = [B.bx - B.ax, B.by - B.ay], lB = Math.hypot(...dB);
    if (Math.abs((dB[0] * uA[0] + dB[1] * uA[1]) / lB) < 0.98) continue;
    const off = Math.abs((B.ax - A.ax) * -uA[1] + (B.ay - A.ay) * uA[0]);
    if (off < 1 || off > 3.6) continue;
    trenches.push({ A, B });
  }
  return { foxholes, trenches, exc: [] };
}

// Low spoil parapets round each excavation, as earth walls for the wall mesh: both sides of
// every trace segment, or a ring round a pit.
function parapetWalls(exc) {
  const out = [];
  for (const e of exc) {
    if (!(e.ph > 0)) continue;
    const off = e.w / 2 + e.pw / 2, mk = (ax, ay, bx, by) => out.push({ ax, ay, bx, by, mat: 'Earth', hgt: e.ph, th: e.pw, parapet: true });
    const T = e.trace;
    if (T.length === 1) {
      const n = Math.max(8, Math.round(off * 6));
      for (let k = 0; k < n; k++) { const a0 = k / n * 6.2832, a1 = (k + 1) / n * 6.2832; mk(T[0][0] + Math.cos(a0) * off, T[0][1] + Math.sin(a0) * off, T[0][0] + Math.cos(a1) * off, T[0][1] + Math.sin(a1) * off); }
      continue;
    }
    for (let k = 0; k + 1 < T.length; k++) {
      const [ax, ay] = T[k], [bx, by] = T[k + 1], L = Math.hypot(bx - ax, by - ay); if (L < 0.05) continue;
      const nx = -(by - ay) / L * off, ny = (bx - ax) / L * off;
      mk(ax + nx, ay + ny, bx + nx, by + ny); mk(ax - nx, ay - ny, bx - nx, by - ny);
    }
  }
  return out;
}

// The inside of each open dug position: walls and floor below ground (wall-shader vertices) and
// its mouth at ground level (for the stencil, see render). Revetment, fire step and duckboards
// follow the era (ERAS); the fire step is on the side facing the attackers' start. Holes with
// overhead cover stay closed (their logs are on the ground texture).
function buildCuts(exc) {
  const V = [], Mo = [], E = LOOK.E;
  const soil = mix3(BIO.soil, [150, 128, 98], 0.15), bags = E.revet === 'sandbag';
  const wallCol = bags ? [150, 132, 98] : soil, wallMat = bags ? 2 : 4, plank = [112, 88, 60];
  const quad = (p, n, c, m) => { for (const k of [0, 1, 2, 0, 2, 3]) V.push(p[k][0], p[k][1], p[k][2], n[0], n[1], n[2], c[0] / 255, c[1] / 255, c[2] / 255, m[k][0], m[k][1], m[k][2]); };
  const at = (p, z) => [p[0], p[1], z];
  const off = (p, n, s) => [p[0] + n[0] * s, p[1] + n[1] * s];
  const top = (p) => groundZ(p[0], p[1]) + 0.12;
  const [ax, ay] = openingCenter(M);
  for (const e of exc) {
    if (e.cover > 0 || !(e.depth > 0.05) || !(e.w > 0.1)) continue;
    const T = e.trace, hw = e.w / 2, D = e.depth;
    if (T.length === 1) { // round pit
      const c = T[0], n = clamp(Math.round(hw * 14), 10, 24), fz = groundZ(c[0], c[1]) - D, gc = groundZ(c[0], c[1]) + 0.05;
      for (let k = 0; k < n; k++) {
        const a0 = k / n * 6.2832, a1 = (k + 1) / n * 6.2832, am = (a0 + a1) / 2;
        const p0 = [c[0] + Math.cos(a0) * hw, c[1] + Math.sin(a0) * hw], p1 = [c[0] + Math.cos(a1) * hw, c[1] + Math.sin(a1) * hw];
        const u0 = a0 * hw, u1 = a1 * hw;
        quad([at(p0, top(p0)), at(p1, top(p1)), at(p1, fz), at(p0, fz)], [-Math.cos(am), -Math.sin(am), 0], wallCol, [[u0, 0.12, wallMat], [u1, 0.12, wallMat], [u1, -D, wallMat], [u0, -D, wallMat]]);
        quad([at(c, fz), at(p0, fz), at(p1, fz), at(c, fz)], [0, 0, 1], soil, [[0, -D, 4], [u0, -D, 4], [u1, -D, 4], [0, -D, 4]]);
        Mo.push(c[0], c[1], gc, p0[0], p0[1], groundZ(p0[0], p0[1]) + 0.05, p1[0], p1[1], groundZ(p1[0], p1[1]) + 0.05);
      }
      continue;
    }
    // trench or slot: mitred offsets of the trace
    const N = T.length, nr = [];
    const segN = (k) => { const dx = T[k + 1][0] - T[k][0], dy = T[k + 1][1] - T[k][1], l = Math.hypot(dx, dy) || 1; return [-dy / l, dx / l]; };
    for (let k = 0; k < N; k++) {
      let sx = 0, sy = 0;
      if (k > 0) { const s = segN(k - 1); sx += s[0]; sy += s[1]; }
      if (k < N - 1) { const s = segN(k); sx += s[0]; sy += s[1]; }
      const l = Math.hypot(sx, sy) || 1, m = [sx / l, sy / l];
      const s = segN(Math.min(k, N - 2)), d = m[0] * s[0] + m[1] * s[1];
      nr.push([m[0] / Math.max(0.4, d), m[1] / Math.max(0.4, d)]);
    }
    const mi = N >> 1, side = (ax - T[mi][0]) * nr[mi][0] + (ay - T[mi][1]) * nr[mi][1] >= 0 ? 1 : -1;
    const step = e.step && e.stand > 0.05 && e.stand < D - 0.1, ws = step ? Math.min(0.45, hw * 0.55) : 0;
    const duck = E.duck && D > 1.2;
    let u = 0;
    for (let k = 0; k + 1 < N; k++) {
      const A = T[k], B = T[k + 1], L = Math.hypot(B[0] - A[0], B[1] - A[1]); if (L < 0.01) continue;
      const sn = segN(k), fA = groundZ(A[0], A[1]) - D, fB = groundZ(B[0], B[1]) - D;
      const sA = groundZ(A[0], A[1]) - e.stand, sB = groundZ(B[0], B[1]) - e.stand;
      const uv = (v0, v1, m) => [[u, v0, m], [u + L, v0, m], [u + L, v1, m], [u, v1, m]];
      for (const sd of [1, -1]) {
        const pA = off(A, nr[k], hw * sd), pB = off(B, nr[k + 1], hw * sd), inward = [-sn[0] * sd, -sn[1] * sd, 0];
        if (step && sd === side) { // wall down to the fire step, the step, then the riser to the floor
          const qA = off(A, nr[k], (hw - ws) * sd), qB = off(B, nr[k + 1], (hw - ws) * sd);
          quad([at(pA, top(pA)), at(pB, top(pB)), at(pB, sB), at(pA, sA)], inward, wallCol, uv(0.12, -e.stand, wallMat));
          quad([at(pA, sA), at(pB, sB), at(qB, sB), at(qA, sA)], [0, 0, 1], duck ? plank : soil, uv(-e.stand, -e.stand, duck ? 3 : 4));
          quad([at(qA, sA), at(qB, sB), at(qB, fB), at(qA, fA)], inward, duck ? plank : wallCol, uv(-e.stand, -D, duck ? 3 : wallMat));
        } else quad([at(pA, top(pA)), at(pB, top(pB)), at(pB, fB), at(pA, fA)], inward, wallCol, uv(0.12, -D, wallMat));
      }
      const iL = step && side === 1 ? hw - ws : hw, iR = step && side === -1 ? hw - ws : hw;
      quad([at(off(A, nr[k], iL), fA), at(off(B, nr[k + 1], iL), fB), at(off(B, nr[k + 1], -iR), fB), at(off(A, nr[k], -iR), fA)], [0, 0, 1], mix3(soil, [40, 34, 28], 0.3), uv(-D, -D, 4));
      if (duck) { const c = (iL - iR) / 2, dw = Math.min(0.32, (iL + iR) * 0.3); quad([at(off(A, nr[k], c + dw), fA + 0.04), at(off(B, nr[k + 1], c + dw), fB + 0.04), at(off(B, nr[k + 1], c - dw), fB + 0.04), at(off(A, nr[k], c - dw), fA + 0.04)], [0, 0, 1], plank, uv(-D, -D, 3)); }
      const m4 = [off(A, nr[k], hw), off(B, nr[k + 1], hw), off(B, nr[k + 1], -hw), off(A, nr[k], -hw)].map(p => [p[0], p[1], groundZ(p[0], p[1]) + 0.05]);
      Mo.push(...m4[0], ...m4[1], ...m4[2], ...m4[0], ...m4[2], ...m4[3]);
      u += L;
    }
    for (const [k, k2] of [[0, 1], [N - 1, N - 2]]) { // end walls
      const P = T[k], dx = T[k2][0] - P[0], dy = T[k2][1] - P[1], l = Math.hypot(dx, dy) || 1, a = off(P, nr[k], hw), b = off(P, nr[k], -hw), f = groundZ(P[0], P[1]) - D;
      quad([at(a, top(a)), at(b, top(b)), at(b, f), at(a, f)], [dx / l, dy / l, 0], wallCol, [[0, 0.12, wallMat], [e.w, 0.12, wallMat], [e.w, -D, wallMat], [0, -D, wallMat]]);
    }
  }
  if (!Mo.length) return null;
  const mk = (data, stride, attrs) => {
    const vao = gl.createVertexArray(); gl.bindVertexArray(vao);
    const vb = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, vb); gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
    for (let k = 0; k < attrs; k++) { gl.enableVertexAttribArray(k); gl.vertexAttribPointer(k, 3, gl.FLOAT, false, stride, k * 12); }
    gl.bindVertexArray(null); return { vao, buf: vb };
  };
  const inner = mk(new Float32Array(V), 48, 4), mouth = mk(new Float32Array(Mo), 12, 1);
  return { inner, mouth, innerCount: V.length / 12, mouthCount: Mo.length / 3 };
}

// Barbed wire (walls whose material names wire): pickets and strands as thin solid lines, in one
// or two rows across the belt's thickness, cross-braced between rows.
function buildWire(walls) {
  const L = new Batch(64, false, lineQuad);
  const post = [0.22, 0.18, 0.13], strand = [0.34, 0.32, 0.3];
  for (const w of walls) {
    const dx = w.bx - w.ax, dy = w.by - w.ay, len = Math.hypot(dx, dy); if (len < 0.1) continue;
    const nx = -dy / len, ny = dx / len, rows = w.th > 1.5 ? 2 : 1, n = Math.max(1, Math.round(len / 3)), H = clamp(w.hgt || 1, 0.4, 1.6);
    const pts = [];
    for (let r = 0; r < rows; r++) {
      const o = rows > 1 ? (r - 0.5) * w.th * 0.6 : 0, row = [];
      for (let k = 0; k <= n; k++) {
        const t = k / n, j = (h2(k + r * 97, Math.round(w.ax * 7 + w.ay)) - 0.5) * 0.5;
        const x = w.ax + dx * t + nx * (o + j * 0.4), y = w.ay + dy * t + ny * (o + j * 0.4), z = groundZ(x, y), h = H * (0.85 + 0.3 * h2(k, r + 5));
        row.push([x, y, z, h]);
        L.push(x, y, z - 0.05, 1.3, x, y, z + h, 1, post[0], post[1], post[2], 0.95, 0, 0, 0, 0);
      }
      pts.push(row);
    }
    const S = (a, b, ha, hb, sag) => { // a strand, sagging in the middle
      const m = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + ha + b[2] + hb) / 2 - sag];
      L.push(a[0], a[1], a[2] + ha, 0.8, m[0], m[1], m[2], 1, strand[0], strand[1], strand[2], 0.8, 0, 0, 0, 0);
      L.push(m[0], m[1], m[2], 0.8, b[0], b[1], b[2] + hb, 1, strand[0], strand[1], strand[2], 0.8, 0, 0, 0, 0);
    };
    for (const row of pts) for (let k = 0; k + 1 < row.length; k++) {
      const a = row[k], b = row[k + 1];
      for (const f of [0.3, 0.62, 0.95]) S(a, b, a[3] * f, b[3] * f, 0.08);
      S(a, b, a[3] * 0.95, b[3] * 0.15, 0.05); S(a, b, a[3] * 0.15, b[3] * 0.95, 0.05);
    }
    if (rows > 1) for (let k = 0; k < pts[0].length; k++) { const a = pts[0][k], b = pts[1][k]; S(a, b, a[3] * 0.9, b[3] * 0.2, 0.06); S(a, b, a[3] * 0.2, b[3] * 0.9, 0.06); }
  }
  L.upload();
  return L;
}

// Ground worn by feet: metres walked per cell over the whole replay (decoration derived from the
// tracks), blurred a little. Paths and assembly areas show as trodden grass, snow or mud.
function wearRaster() {
  const t = TER, cs = Math.max(1, Math.max(t.w, t.h) / 1024), gw = Math.ceil(t.w / cs), gh = Math.ceil(t.h / cs);
  let A = new Float32Array(gw * gh); const np = M.np, ns = M.ns, stride = Math.max(1, Math.ceil(np * ns / 3e6));
  for (let i = 0; i < np; i++) {
    let px = M.X[i], py = M.Y[i];
    for (let s = stride; s < ns; s += stride) {
      const o = s * np + i, x = M.X[o], y = M.Y[o], d = Math.hypot(x - px, y - py);
      if (d < 0.05) continue;
      if (d < 40) {
        const n = Math.ceil(d / (cs * 0.7)), w = d / n / cs;
        for (let k = 1; k <= n; k++) { const gx = Math.floor((px + (x - px) * k / n) / cs), gy = Math.floor((py + (y - py) * k / n) / cs); if (gx >= 0 && gy >= 0 && gx < gw && gy < gh) A[gy * gw + gx] += w; }
      }
      px = x; py = y;
    }
  }
  for (let pass = 0; pass < 2; pass++) { // separable 3-tap box blur
    const T = new Float32Array(gw * gh);
    for (let y = 0; y < gh; y++) for (let x = 0; x < gw; x++) { const k = y * gw + x; T[k] = (A[k] * 2 + (x > 0 ? A[k - 1] : A[k]) + (x < gw - 1 ? A[k + 1] : A[k])) / 4; }
    for (let y = 0; y < gh; y++) for (let x = 0; x < gw; x++) { const k = y * gw + x; A[k] = (T[k] * 2 + (y > 0 ? T[k - gw] : T[k]) + (y < gh - 1 ? T[k + gw] : T[k])) / 4; }
  }
  return (x, y) => { const gx = clamp(Math.floor(x / cs), 0, gw - 1), gy = clamp(Math.floor(y / cs), 0, gh - 1); return 1 - Math.exp(-A[gy * gw + gx] / 6); };
}

// under 3D trees the ground is the forest floor (leaf litter and moss), not the canopy's colour
const FLOOR = [122, 108, 72];
function buildAlbedo(feat) {
  const t = TER, ppm = Math.min(2, 2048 / Math.max(t.w, t.h)), wear = wearRaster();
  const W = Math.ceil(t.w * ppm), H = Math.ceil(t.h * ppm);
  const cv = document.createElement('canvas'); cv.width = W; cv.height = H;
  const g = cv.getContext('2d'), img = g.createImageData(W, H), D = img.data, B = BIO;
  const MT = new Uint8Array(W * H * 4); // material map (terrain shader): worn track, field (crop or plough), forest floor, mud
  const vegBil = (x, y, arr) => { const fx = clamp(x / t.cell, 0, t.nx - 1.001), fy = clamp(y / t.cell, 0, t.ny - 1.001), i = Math.floor(fx), j = Math.floor(fy), u = fx - i, v = fy - j, k = j * t.nx + i; return lerp(lerp(arr[k], arr[k + 1], u), lerp(arr[k + t.nx], arr[k + t.nx + 1], u), v); };
  for (let py = 0; py < H; py++) {
    const y = t.h - (py + 0.5) / ppm;
    for (let px = 0; px < W; px++) {
      const x = (px + 0.5) / ppm;
      const n1 = fbm(x * 0.006, y * 0.006, 3), n2 = vnoise(x * 0.045 + 5.3, y * 0.045 - 2.1), n3 = vnoise(x * 0.21, y * 0.21);
      const edgeN = (n2 - 0.5) * 1.2 + (n3 - 0.5) * 0.6;
      const vh = vegBil(x, y, t.vegH);
      // Continuous colour variation through open ground, with irregular patches of exposed soil.
      const sward = n1 * 0.68 + n2 * 0.25 + n3 * 0.07;
      let c = mix3(B.grassA, B.grassB, smooth(0.22, 0.78, sward));
      const bare = smooth(0.53, 0.84, n1 * 0.32 + n2 * 0.60 + n3 * 0.08);
      c = mix3(c, mix3(B.dry, B.soil, n3 * 0.45), bare * 0.65);
      if (B.rock) {
        const scree = smooth(0.50, 0.83, n2 * 0.45 + n3 * 0.55);
        const crest = smooth(3, 24, groundH(x, y));
        c = mix3(c, B.rock, scree * (0.30 + crest * 0.50));
      }
      if (B.snow) { // wind-scoured patches show dead grass, snow deeper in hollows
        const scour = smooth(0.7, 0.86, n1 * 0.6 + n2 * 0.4);
        c = mix3(c, [150, 146, 118], scour * 0.55);
      }
      const crop = smooth(0.3, 0.55, vh + edgeN * 0.25) * (1 - smooth(2.5, 3.2, vh));
      if (crop > 0) {
        const parcel = h2(Math.floor((x + 40 * n1) / 140), Math.floor((y + 40 * n1) / 120));
        const cropTone = mix3(B.crop, B.crop2, parcel).map(channel => channel * (0.89 + n3 * 0.22));
        c = mix3(c, cropTone, crop * 0.9);
      }
      const forest = VEG.on ? woodFloor(x, y, smooth(2.5, 4.0, vh + edgeN * 1.5)) : smooth(2.5, 4.0, vh + edgeN * 1.5);
      if (forest > 0) { const fc = mix3(VEG.on && !B.snow ? FLOOR : B.forest, B.snow ? [140, 135, 120] : VEG.on ? [84, 74, 50] : [40, 36, 24], n3 * 0.5 * (B.snow ? 0.5 : 1)); c = mix3(c, fc, forest); }
      if (B.mud) { // churned ground: bare mud patches, wetter in their middle
        const m = fbm(x * 0.022 + 3.1, y * 0.022 - 7.7, 4) + (n3 - 0.5) * 0.25;
        c = mix3(c, mix3(B.soil, [70, 60, 46], n2), smooth(0.55, 0.7, m) * 0.8 * (1 - forest));
        c = mix3(c, [56, 50, 40], smooth(0.68, 0.76, m) * 0.6 * (1 - forest));
      }
      const wr = wear(x, y) * (1 - forest * 0.6);
      if (wr > 0.01) c = mix3(c, B.snow ? [178, 180, 186] : mix3(B.dry, B.soil, B.mud ? 0.8 : 0.45 + 0.3 * crop), wr * (B.snow ? 0.6 : 0.5));
      // standing water (schema `water`): a wet margin, then the surface, darker with depth
      const wd = t.water ? vegBil(x, y, t.water) : 0, wet = smooth(0.05, 0.35, wd), dry = 1 - wet;
      if (wd > 0.01) {
        c = mix3(c, [90, 80, 62], smooth(0.01, 0.1, wd) * 0.6);
        c = mix3(c, mix3([92, 118, 108], [34, 66, 84], smooth(0.3, 6, wd)).map(ch => ch * (0.94 + 0.12 * n2)), wet);
      }
      const detail = wet > 0.5 ? 1 : 0.95 + 0.10 * n3, o = (py * W + px) * 4;
      D[o] = c[0] * detail; D[o + 1] = c[1] * detail; D[o + 2] = c[2] * detail; D[o + 3] = 255;
      MT[o] = clamp(wr * 300, 0, 255) * dry; MT[o + 1] = crop * 255 * dry; MT[o + 2] = forest * 255 * dry; MT[o + 3] = B.mud ? clamp((fbm(x * 0.022 + 3.1, y * 0.022 - 7.7, 4) - 0.5) * 900, 0, 255) * (1 - forest) * dry : 0;
    }
  }
  g.putImageData(img, 0, 0);
  const P = (x, y) => [x * ppm, (t.h - y) * ppm];
  g.lineCap = 'round';
  // wall contact: trampled soil / shade along every wall
  for (const w of t.walls) {
    if (w.mat === 'Water') continue; // the edge of deep water: a line no man crosses, nothing to see
    const [ax, ay] = P(w.ax, w.ay), [bx, by] = P(w.bx, w.by);
    const isHedge = w.mat === 'Hedge';
    g.strokeStyle = B.snow ? (isHedge ? 'rgba(120,120,110,0.25)' : 'rgba(110,100,90,0.18)') : (isHedge ? 'rgba(46,40,24,0.35)' : 'rgba(60,52,36,0.28)');
    g.lineWidth = (w.th + (isHedge ? 2.2 : 0.9)) * ppm;
    g.beginPath(); g.moveTo(ax, ay); g.lineTo(bx, by); g.stroke();
  }
  // trenches: dark cut with spoil
  for (const { A, B: Bw } of feat.trenches) {
    const mid = (w, k) => P(lerp(A[k ? 'bx' : 'ax'], Bw[k ? 'bx' : 'ax'], 0.5), lerp(A[k ? 'by' : 'ay'], Bw[k ? 'by' : 'ay'], 0.5));
    const [ax, ay] = mid(0, 0), [bx, by] = mid(0, 1);
    g.strokeStyle = B.snow ? 'rgba(96,80,64,0.9)' : 'rgba(84,66,44,0.8)'; g.lineWidth = 4.2 * ppm; g.beginPath(); g.moveTo(ax, ay); g.lineTo(bx, by); g.stroke();
    g.strokeStyle = 'rgba(28,22,16,0.92)'; g.lineWidth = 1.6 * ppm; g.beginPath(); g.moveTo(ax, ay); g.lineTo(bx, by); g.stroke();
  }
  // excavations (data): spoil band, the dark cut, log cover over covered holes
  for (const e of feat.exc) {
    const path = () => { g.beginPath(); const T = e.trace; const [x0, y0] = P(T[0][0], T[0][1]); g.moveTo(x0, y0); if (T.length === 1) g.lineTo(x0 + 0.01, y0); for (let k = 1; k < T.length; k++) { const [x, y] = P(T[k][0], T[k][1]); g.lineTo(x, y); } };
    g.lineJoin = 'round';
    g.strokeStyle = B.snow ? 'rgba(98,82,66,0.85)' : 'rgba(92,74,50,0.85)'; g.lineWidth = (e.w + 2 * e.pw) * ppm; path(); g.stroke();
    g.strokeStyle = 'rgba(30,23,16,0.97)'; g.lineWidth = e.w * ppm; path(); g.stroke();
    if (e.step) { g.strokeStyle = 'rgba(58,45,32,0.9)'; g.lineWidth = e.w * 0.3 * ppm; path(); g.stroke(); }
    if (e.cover > 0) { // logs laid across the hole
      const [cx, cy] = P(e.trace[0][0], e.trace[0][1]), r = e.w / 2 * ppm;
      g.strokeStyle = 'rgba(96,72,44,0.95)'; g.lineWidth = Math.max(1, 0.18 * ppm);
      for (let k = -2; k <= 2; k++) { g.beginPath(); g.moveTo(cx - r, cy + k * r * 0.38); g.lineTo(cx + r, cy + k * r * 0.38); g.stroke(); }
    }
  }
  // foxholes: spoil halo and dark pit (inferred, old replays)
  for (const f of feat.foxholes) {
    const [x, y] = P(f.x, f.y);
    let gr = g.createRadialGradient(x, y, 0, x, y, 2.6 * ppm);
    gr.addColorStop(0, B.snow ? 'rgba(98,82,66,0.95)' : 'rgba(92,74,50,0.9)'); gr.addColorStop(1, 'rgba(92,74,50,0)');
    g.fillStyle = gr; g.beginPath(); g.arc(x, y, 2.6 * ppm, 0, 7); g.fill();
    gr = g.createRadialGradient(x, y, 0, x, y, 0.75 * ppm); gr.addColorStop(0, 'rgba(14,11,8,1)'); gr.addColorStop(0.8, 'rgba(26,20,14,0.95)'); gr.addColorStop(1, 'rgba(26,20,14,0)');
    g.fillStyle = gr; g.beginPath(); g.arc(x, y, 0.75 * ppm, 0, 7); g.fill();
  }
  // bridge decks (schema `bridges`): the deck, its kerbs and the joints across it
  for (const b of t.bridges || []) {
    const [ax, ay] = P(b.ax, b.ay), [bx, by] = P(b.bx, b.by), L = Math.hypot(bx - ax, by - ay); if (L < 1) continue;
    const ux = (bx - ax) / L, uy = (by - ay) / L, hw = b.w / 2 * ppm;
    g.lineCap = 'butt';
    g.strokeStyle = 'rgba(20,24,26,0.45)'; g.lineWidth = (b.w + 1.6) * ppm; g.beginPath(); g.moveTo(ax, ay); g.lineTo(bx, by); g.stroke();
    g.strokeStyle = B.snow ? 'rgb(150,148,140)' : 'rgb(104,100,88)'; g.lineWidth = b.w * ppm; g.beginPath(); g.moveTo(ax, ay); g.lineTo(bx, by); g.stroke();
    g.strokeStyle = 'rgba(52,50,44,0.9)'; g.lineWidth = Math.max(1, 0.35 * ppm);
    for (const s of [-1, 1]) { g.beginPath(); g.moveTo(ax - uy * hw * s * 0.92, ay + ux * hw * s * 0.92); g.lineTo(bx - uy * hw * s * 0.92, by + ux * hw * s * 0.92); g.stroke(); }
    g.lineWidth = Math.max(1, 0.12 * ppm);
    for (let q = 6 * ppm; q < L; q += 6 * ppm) { const cx = ax + ux * q, cy = ay + uy * q; g.beginPath(); g.moveTo(cx - uy * hw, cy + ux * hw); g.lineTo(cx + uy * hw, cy - ux * hw); g.stroke(); }
    g.lineCap = 'round';
  }
  cv.mat = { data: MT, W, H };
  return cv;
}

// Textures the terrain shader reads besides the albedo: the material map (unit 9) and the crater
// map (unit 6): for each cell of a grid over the detonations, the first crater that reaches it,
// [time, centre - cell centre (x, y), radius] (32-bit float, nearest). A crater is 0.55 m round for
// a hand grenade (a throw near it just before), else 1.5 m (shell or mortar; the calibre is not
// in the replay), and shows from its detonation on.
const MAT_UNIT = 9, CRAT_UNIT = 6;
function rawTex(unit, w, h, ifmt, fmt, type, data, filter) {
  const tex = gl.createTexture(); gl.activeTexture(gl.TEXTURE0 + unit); gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
  gl.texImage2D(gl.TEXTURE_2D, 0, ifmt, w, h, 0, fmt, type, data);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  gl.activeTexture(gl.TEXTURE0);
  return tex;
}
function buildCraters() {
  const B = M.booms || []; if (!B.length) return null;
  let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
  for (const b of B) { x0 = Math.min(x0, b.x); y0 = Math.min(y0, b.y); x1 = Math.max(x1, b.x); y1 = Math.max(y1, b.y); }
  x0 -= 5; y0 -= 5; x1 += 5; y1 += 5;
  const cell = Math.max(0.5, Math.max(x1 - x0, y1 - y0) / 1024), w = Math.ceil((x1 - x0) / cell), h = Math.ceil((y1 - y0) / cell);
  const D = new Float32Array(w * h * 4), G = (M.grenades || []).filter(g => !g.smoke);
  const order = B.slice().sort((a, b) => a.t - b.t);
  for (const b of order) {
    const gren = G.some(g => g.t <= b.t && b.t - g.t < 8 && Math.hypot(g.x - b.x, g.y - b.y) < 8);
    const R = gren ? 0.55 : 1.5 * (0.8 + 0.4 * h2(Math.round(b.x * 10), Math.round(b.y * 10))), reach = R * 2.3;
    const i0 = Math.max(0, Math.floor((b.x - reach - x0) / cell)), i1 = Math.min(w - 1, Math.floor((b.x + reach - x0) / cell));
    const j0 = Math.max(0, Math.floor((b.y - reach - y0) / cell)), j1 = Math.min(h - 1, Math.floor((b.y + reach - y0) / cell));
    for (let j = j0; j <= j1; j++) for (let i = i0; i <= i1; i++) {
      const o = (j * w + i) * 4; if (D[o + 3] > 0) continue;
      const cx = x0 + (i + 0.5) * cell, cy = y0 + (j + 0.5) * cell;
      if (Math.hypot(cx - b.x, cy - b.y) > reach + cell) continue;
      D[o] = b.t; D[o + 1] = b.x - cx; D[o + 2] = b.y - cy; D[o + 3] = R;
    }
  }
  return { tex: rawTex(CRAT_UNIT, w, h, gl.RGBA32F, gl.RGBA, gl.FLOAT, D, gl.NEAREST), M: [x0, y0, cell, 1], n: B.length };
}
function seasonCode() { const s = String(BIO.season || '').toLowerCase(); return BIO.snow ? 3 : /winter/.test(s) ? 2 : /autumn/.test(s) ? 1 : 0; }
// Once a frame (shadow.js pre hook): the terrain program's time, textures and season.
function terrainPreFrame() {
  const S = SCENE; if (!S || !S.matTex) return;
  const p = PR.terrain; gl.useProgram(p.p);
  gl.activeTexture(gl.TEXTURE0 + MAT_UNIT); gl.bindTexture(gl.TEXTURE_2D, S.matTex);
  gl.activeTexture(gl.TEXTURE0 + CRAT_UNIT); gl.bindTexture(gl.TEXTURE_2D, S.craters ? S.craters.tex : S.matTex);
  gl.activeTexture(gl.TEXTURE0);
  gl.activeTexture(gl.TEXTURE0 + REL_UNIT); gl.bindTexture(gl.TEXTURE_2D, S.rel); gl.activeTexture(gl.TEXTURE0);
  gl.uniform1i(p.u.u_rel, REL_UNIT);
  gl.uniform1i(p.u.u_mat, MAT_UNIT); gl.uniform1i(p.u.u_crat, S.craters ? CRAT_UNIT : MAT_UNIT);
  gl.uniform4fv(p.u.u_cratM, S.craters ? S.craters.M : [0, 0, 1, 0]); gl.uniform1f(p.u.u_t, tNow); gl.uniform1f(p.u.u_season, S.season);
  { const L = p.u.u_cut || p.u['u_cut[0]']; if (L) gl.uniform4fv(L, VEG.mode === 1 ? VEG.cuts : NO_CUT); }
}
const NO_CUT = new Float32Array(8);

// Slopes for the overview hillshade (terrain shader u_rel): per node, dz/dx and dz/dy over two cells
// each way (raw metres, no exaggeration), coded g -> 0.5 + 0.5 sign(g) sqrt(|g|/2) in r and g, mipmapped.
const REL_UNIT = 10;
function buildReliefTexture() {
  const t = TER, nx = t.nx, ny = t.ny, H = t.height, A = new Uint8Array(nx * ny * 4), d = 2;
  const hh = (i, j) => H[clamp(j, 0, ny - 1) * nx + clamp(i, 0, nx - 1)];
  const code = g => clamp(Math.round((0.5 + 0.5 * Math.sign(g) * Math.sqrt(Math.min(2, Math.abs(g)) / 2)) * 255), 0, 255);
  for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) {
    const k = (j * nx + i) * 4;
    A[k] = code((hh(i + d, j) - hh(i - d, j)) / (2 * d * t.cell)); A[k + 1] = code((hh(i, j + d) - hh(i, j - d)) / (2 * d * t.cell)); A[k + 3] = 255;
  }
  const tex = gl.createTexture(); gl.activeTexture(gl.TEXTURE0 + REL_UNIT); gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, nx, ny, 0, gl.RGBA, gl.UNSIGNED_BYTE, A);
  gl.generateMipmap(gl.TEXTURE_2D);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  gl.activeTexture(gl.TEXTURE0);
  return tex;
}

function buildVegTexture() {
  const t = TER, n = t.nx * t.ny, A = new Uint8Array(n * 4);
  for (let k = 0; k < n; k++) { A[k * 4] = clamp(t.vegH[k] / 25 * 255, 0, 255); A[k * 4 + 1] = clamp(t.vegK[k] * 1000, 0, 255); A[k * 4 + 3] = 255; }
  const tex = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, t.nx, t.ny, 0, gl.RGBA, gl.UNSIGNED_BYTE, A);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  return tex;
}

// A freestanding mound has a rounded shoulder and tapers into the surrounding ground.
function buildEarthBank(w, length, quad, shadow) {
  const ux = (w.bx - w.ax) / length, uy = (w.by - w.ay) / length;
  const width = Math.max(0.08, w.th / 2), taper = Math.min(length / 4, width * 1.8);
  const steps = Math.min(320, Math.ceil(length / clamp(width * 0.45, 0.5, 1.5)));
  const across = 8;
  const rows = Array.from({ length: steps + 1 }, (_, i) => {
    const u = length * i / steps, x = w.ax + ux * u, y = w.ay + uy * u;
    const end = smooth(0, taper, Math.min(u, length - u));
    const variation = vnoise(x * 0.36 + 11, y * 0.36);
    const crown = w.hgt * end * (0.965 + variation * 0.07);
    const halfWidth = width * lerp(0.74, 0.96 + variation * 0.14, end);
    const points = Array.from({ length: across + 1 }, (_, j) => {
      const side = 2 * j / across - 1, off = side * halfWidth;
      const px = x - uy * off, py = y + ux * off;
      const shoulder = Math.cos(side * Math.PI / 2) ** 1.4;
      const height = crown * shoulder * (0.97 + 0.06 * vnoise(px * 1.2, py * 1.2 + 14));
      return { pos: [px, py, groundZ(px, py) + height - 0.035], uv: [u, height, 1] };
    });
    return { x, y, z: groundZ(x, y), crown, points };
  });
  const normals = rows.map((row, i) => row.points.map(({ pos }, j) => {
    const a = rows[Math.max(0, i - 1)].points[j].pos, b = rows[Math.min(steps, i + 1)].points[j].pos;
    const c = row.points[Math.max(0, j - 1)].pos, d = row.points[Math.min(across, j + 1)].pos;
    return nrm(cross(sub(b, a), sub(d, c)));
  }));
  for (let i = 0; i < steps; i++) {
    const a = rows[i], b = rows[i + 1], na = normals[i], nb = normals[i + 1];
    const height = (a.crown + b.crown) / 2;
    shadow(a.x, a.y, a.z, b.x, b.y, b.z, height, 0.32 * height / w.hgt);
    for (let j = 0; j < across; j++) {
      const p = [a.points[j], b.points[j], b.points[j + 1], a.points[j + 1]];
      quad(p.map(v => v.pos), [na[j], nb[j], nb[j + 1], na[j + 1]], BIO.soil, p.map(v => v.uv));
    }
  }
}

function buildWalls(scen) {
  const V = [], B = BIO;
  const quad = (p, n, c, m) => { // p: 4 corners (ccw), n: face or vertex normals, m: 4 [u,v,mat]
    const smoothFace = Array.isArray(n[0]);
    for (const k of [0, 1, 2, 0, 2, 3]) {
      const normal = smoothFace ? n[k] : n;
      V.push(p[k][0], p[k][1], p[k][2], normal[0], normal[1], normal[2], c[0] / 255, c[1] / 255, c[2] / 255, m[k][0], m[k][1], m[k][2]);
    }
  };
  const wsh = scen.wallShadows, shUV = scen.atlas.items.wshadow;
  const walls = TER.walls.concat(parapetWalls(scen.feat.exc));
  const trenchWalls = new Set(scen.feat.trenches.flatMap(({ A, B }) => [A, B]));
  const ends = new Map(), key = (x, y) => `${Math.round(x * 10)},${Math.round(y * 10)}`;
  for (const w of walls) for (const end of [key(w.ax, w.ay), key(w.bx, w.by)]) {
    ends.set(end, (ends.get(end) || 0) + 1);
  }
  for (const w of walls) {
    const dx = w.bx - w.ax, dy = w.by - w.ay, L = Math.hypot(dx, dy); if (L < 0.05) continue;
    if (/wire/i.test(w.mat)) { scen.wire.push(w); continue; }
    if (w.mat === 'Water') continue; // the edge of deep water: drawn by the water itself
    const ux = dx / L, uy = dy / L, nx = -uy, ny = ux;
    // the pack's look for the material (meta.look.wall, js/look.js) before the material itself
    const wl = w.parapet ? null : wallLook(w.mat), ws = wl?.shape;
    const hedge = ws ? ws === 'hedge' : w.mat === 'Hedge', bags = ws ? ws === 'sacks' : !!w.parapet && LOOK.E.revet === 'sandbag', earth = ws ? ws === 'bank' : w.mat === 'Earth' && !bags;
    const kindMat = ws === 'boxes' || ws === 'timber' ? 'Timber' : ws === 'stone' ? 'Stone' : ws === 'brick' ? 'Brick' : w.mat;
    const shadow = (x0, y0, g0, x1, y1, g1, height, opacity) => {
      wsh.push((x0 + x1) / 2, (y0 + y1) / 2, (g0 + g1) / 2, -height, (x1 - x0) / 2 + ux * 0.3, (y1 - y0) / 2 + uy * 0.3, 0, 0, shUV.u0, shUV.v0, shUV.u1, shUV.v1, 1, 1, 1, opacity);
    };
    if (earth && !w.parapet && !trenchWalls.has(w) && w.hgt > 0 && L >= 4 && ends.get(key(w.ax, w.ay)) === 1 && ends.get(key(w.bx, w.by)) === 1) {
      buildEarthBank(w, L, quad, shadow);
      continue;
    }
    const tall = w.hgt >= 3 && (kindMat === 'Stone' || kindMat === 'Brick');
    const mat = bags ? 2 : earth || hedge ? 1 : kindMat === 'Timber' ? 3 : tall ? (kindMat === 'Brick' ? 11 : 10) : kindMat === 'Brick' ? 13 : 0;
    const coping = (mat === 0 || mat === 13) && w.hgt >= 0.6;
    let col = wl?.col || (bags ? [150, 132, 98] : earth ? B.soil : hedge ? (w.th >= 1.4 ? mix3(B.soil, mix3(B.hedge, [30, 34, 22], 0.4), 0.45) : mix3(B.hedge, [30, 34, 22], 0.4)) : kindMat === 'Brick' ? [150, 84, 62] : kindMat === 'Timber' ? [110, 86, 60] : B.stone);
    // a hedge stands on its bank: a bocage bank (thick hedges: Normandy's banks are 1-2 m, with 3-5 m
    // of growth on top, vegetation.js) of 1-1.6 m, else a low one
    if (hedge) w.bank = w.th >= 1.4 ? clamp(w.hgt * 0.5, 1.0, 1.6) : clamp(w.hgt * 0.15, 0.2, 0.4);
    const hgt = hedge ? w.bank : w.hgt;
    const halfB = (hedge ? (w.th >= 1.4 ? Math.max(w.th * 0.5, w.bank * 0.75) : w.th * 0.4) : w.th / 2), halfT = earth ? halfB * 0.45 : hedge ? halfB * 0.7 : bags ? halfB * 0.75 : halfB * 0.92;
    const steps = Math.max(1, Math.ceil(L / 3));
    for (let s = 0; s < steps; s++) {
      const t0 = s / steps, t1 = (s + 1) / steps;
      const x0 = w.ax + dx * t0, y0 = w.ay + dy * t0, x1 = w.ax + dx * t1, y1 = w.ay + dy * t1;
      const g0 = groundZ(x0, y0), g1 = groundZ(x1, y1), z0 = g0 + hgt, z1 = g1 + hgt;
      // cast shadow on the ground (its direction follows the sun, set per frame in the decal shader)
      shadow(x0, y0, g0, x1, y1, g1, w.hgt, hedge ? 0.32 : earth || bags ? 0.34 : 0.5);
      const u0 = L * t0, u1 = L * t1;
      // left / right sloped faces
      for (const sg of [1, -1]) {
        const bx0 = x0 + nx * halfB * sg, by0 = y0 + ny * halfB * sg, bx1 = x1 + nx * halfB * sg, by1 = y1 + ny * halfB * sg;
        const tx0 = x0 + nx * halfT * sg, ty0 = y0 + ny * halfT * sg, tx1 = x1 + nx * halfT * sg, ty1 = y1 + ny * halfT * sg;
        const slope = (halfB - halfT) / hgt; const nl = Math.hypot(1, slope);
        const n = [nx * sg / nl, ny * sg / nl, slope / nl];
        const pts = [[bx0, by0, g0 - 0.3], [bx1, by1, g1 - 0.3], [tx1, ty1, z1], [tx0, ty0, z0]];
        quad(sg > 0 ? pts : [pts[1], pts[0], pts[3], pts[2]], n, col, [[u0, 0, mat], [u1, 0, mat], [u1, hgt, mat], [u0, hgt, mat]].map((m, i) => sg > 0 ? m : [[u1, 0, mat], [u0, 0, mat], [u0, hgt, mat], [u1, hgt, mat]][i]));
      }
      // top (rounded for earth: raise centre line)
      const crest = earth ? 0.12 : 0;
      const tl0 = [x0 + nx * halfT, y0 + ny * halfT, z0], tl1 = [x1 + nx * halfT, y1 + ny * halfT, z1];
      const tr0 = [x0 - nx * halfT, y0 - ny * halfT, z0], tr1 = [x1 - nx * halfT, y1 - ny * halfT, z1];
      const c0 = [x0, y0, z0 + crest], c1 = [x1, y1, z1 + crest];
      const tn = earth ? 0.6 : 0;
      quad([tl0, c0, c1, tl1], [nx * tn, ny * tn, 1], col, [[u0, hgt, mat], [u0, hgt, mat], [u1, hgt, mat], [u1, hgt, mat]]);
      quad([c0, tr0, tr1, c1], [-nx * tn, -ny * tn, 1], col, [[u0, hgt, mat], [u0, hgt, mat], [u1, hgt, mat], [u1, hgt, mat]]);
      // coping: a dressed stone cap, a little wider than the wall, pitched to shed rain
      if (coping) {
        const cw = halfT + 0.06, zc0 = z0 - 0.1, zc1 = z1 - 0.1, ch = 0.16, cc = B.snow ? [200, 200, 196] : mix3(B.stone, [196, 190, 176], 0.35);
        for (const sg of [1, -1]) {
          const P0 = [x0 + nx * cw * sg, y0 + ny * cw * sg], P1 = [x1 + nx * cw * sg, y1 + ny * cw * sg];
          quad([[P0[0], P0[1], zc0], [P1[0], P1[1], zc1], [P1[0], P1[1], zc1 + ch], [P0[0], P0[1], zc0 + ch]], [nx * sg, ny * sg, 0], cc, [[u0, 0, 12], [u1, 0, 12], [u1, ch, 12], [u0, ch, 12]]);
          quad([[P0[0], P0[1], zc0 + ch], [P1[0], P1[1], zc1 + ch], [x1, y1, zc1 + ch + 0.06], [x0, y0, zc0 + ch + 0.06]], [nx * sg * 0.35, ny * sg * 0.35, 1], cc, [[u0, ch, 12], [u1, ch, 12], [u1, ch, 12], [u0, ch, 12]]);
          quad([[P0[0], P0[1], zc0], [P1[0], P1[1], zc1], [x1 + nx * halfT * sg, y1 + ny * halfT * sg, zc1], [x0 + nx * halfT * sg, y0 + ny * halfT * sg, zc0]], [0, 0, -1], cc.map(v => v * 0.6), [[u0, 0, 12], [u1, 0, 12], [u1, 0, 12], [u0, 0, 12]]);
        }
      }
      // end caps
      if (s === 0) quad([[x0 - nx * halfB, y0 - ny * halfB, g0 - 0.3], [x0 + nx * halfB, y0 + ny * halfB, g0 - 0.3], [x0 + nx * halfT, y0 + ny * halfT, z0], [x0 - nx * halfT, y0 - ny * halfT, z0]], [-ux, -uy, 0], col, [[0, 0, mat], [0, 0, mat], [0, hgt, mat], [0, hgt, mat]]);
      if (s === steps - 1) quad([[x1 + nx * halfB, y1 + ny * halfB, g1 - 0.3], [x1 - nx * halfB, y1 - ny * halfB, g1 - 0.3], [x1 - nx * halfT, y1 - ny * halfT, z1], [x1 + nx * halfT, y1 + ny * halfT, z1]], [ux, uy, 0], col, [[L, 0, mat], [L, 0, mat], [L, hgt, mat], [L, hgt, mat]]);
    }
    // hedges: 3D hedge sections (vegetation.js), or sprite clumps and a few hedgerow trees
    if (hedge && VEG.on) scen.hedges.push(w);
    else if (hedge) {
      const n = Math.max(1, Math.round(L / 1.15));
      for (let k = 0; k < n; k++) {
        const tt = (k + 0.5) / n, r1 = h3(Math.round(w.ax * 10), Math.round(w.ay * 10), k);
        const x = w.ax + dx * tt + nx * (r1 - 0.5) * w.th * 0.35, y = w.ay + dy * tt + ny * (h2(k, 91) - 0.5) * w.th * 0.35;
        const v = scen.hedgeSprites[Math.floor(r1 * scen.hedgeSprites.length)];
        const sc = w.hgt / v.H * (0.85 + 0.3 * h2(k, 17));
        scen.statics.push({ x, y, spr: v, sc, bias: 0.0 });
        if (!B.snow && h2(k, Math.round(w.ax + w.by)) < 0.035) scen.statics.push({ x, y, spr: scen.treeSprites[Math.floor(h2(k, 5) * scen.treeSprites.length)], sc: 0.8 + 0.5 * h2(k, 6), bias: 0 });
      }
    }
  }
  scen.houses = buildHouses(TER.walls, quad, groundZ);
  const data = new Float32Array(V);
  const vao = gl.createVertexArray(); gl.bindVertexArray(vao);
  const vb = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, vb); gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
  for (let k = 0; k < 4; k++) { gl.enableVertexAttribArray(k); gl.vertexAttribPointer(k, 3, gl.FLOAT, false, 48, k * 12); }
  gl.bindVertexArray(null);
  return { vao, bufs: [vb], count: data.length / 12 };
}

function buildScenery(scen) {
  const t = TER, B = BIO;
  // vegetation stands: a jittered tree per cell, density from the extinction coefficient
  for (let j = 0; j < t.ny; j++) for (let i = 0; i < t.nx; i++) {
    const k = j * t.nx + i, vh = t.vegH[k], vk = t.vegK[k];
    if (vh < 2.5) continue;
    const r = h2(i * 7 + 1, j * 13 + 5);
    const dens = clamp(vk / 0.12, 0.35, 1) * (vh >= 8 ? 0.62 : 0.8);
    if (r > dens) continue;
    const x = (i + h2(i, j * 3) - 0.5) * t.cell, y = (j + h2(i * 5, j) - 0.5) * t.cell;
    if (x < 0.5 || y < 0.5 || x > t.w - 0.5 || y > t.h - 0.5) continue;
    let spr, sc;
    const pick = (arr) => arr[Math.floor(h2(i, j * 7 + 3) * arr.length)];
    if (vh < 5) { spr = pick(scen.bushSprites); sc = vh / spr.H * (0.8 + 0.5 * h2(i, j + 9)); }
    else if (B.snow || (vh >= 12 && h2(i + 3, j) < 0.25)) { spr = pick(scen.pineSprites); sc = vh / spr.H * (0.8 + 0.35 * h2(i, j + 2)); }
    else { spr = pick(scen.treeSprites); sc = vh / spr.H * (0.75 + 0.4 * h2(i, j + 2)); }
    scen.statics.push({ x, y, spr, sc, bias: 0 });
  }
}

function buildStaticBatches(scen) {
  const sb = new Batch(scen.statics.length + 16, false), sh = new Batch(scen.statics.length + 16, false);
  const shadowUV = scen.atlas.items.shadow;
  for (const s of scen.statics) {
    const z = groundZ(s.x, s.y), sp = s.spr, w = sp.wm * s.sc, h = sp.hm * s.sc;
    sb.push(s.x, s.y, z, s.bias, w, h, sp.anchor, 0, sp.u0, sp.v0, sp.u1, sp.v1, 1, 1, 1, 1);
    const cr = sp.crown * s.sc * 1.05, Hh = sp.H * s.sc;
    sh.push(s.x, s.y, z, Hh * 0.9, cr * 0.8, cr, 0, 0, shadowUV.u0, shadowUV.v0, shadowUV.u1, shadowUV.v1, 1, 1, 1, sp.kind === 'pine' ? 0.4 : 0.5);
  }
  sb.upload(); sh.upload();
  return { sb, sh };
}

// Era, side uniforms and the figure slot of each person (one slot per side × weapon kind × pack
// look drawn). The pack's look in the replay (meta.look, js/look.js) comes first, the catalogue
// after it; what neither describes is drawn neutral.
function buildLook() {
  const era = detectEra(M.meta, M.persons), E = eraLook(M.meta, era);
  const nS = Math.max(M.meta.sides?.length || 0, 1 + M.persons.reduce((m, p) => Math.max(m, p.side), 0));
  const styles = sideStyles(era, M.meta.sides || [], nS, !!M.meta.look);
  const PL = personLooks(M, styles, styles.matched);
  platformLook(M); setWallLooks(M.meta);
  const slots = [], key = new Map(), pslot = new Int16Array(M.np);
  // 1863: a carbine (cavalry) is shorter than the rifle-musket and takes no bayonet: its own slot
  const carbine = p => era === '1863' && wkind(p.wclass) === 0 && /carbine/i.test(`${p.weapon} ${p.wclass}`);
  const weap = (kind, carb) => carb ? { kind, len: 0.99, bay: 0, carry: E.carry } : { kind, len: E.longLen, bay: kind === 0 ? E.bayonet : 0, carry: E.carry };
  const pS = i => PL.S(i), pW = (i, kind, carb) => PL.W(i, E, weap(kind, carb));
  M.persons.forEach((p, i) => {
    const kind = wkind(p.wclass), carb = carbine(p), k = `${p.side}|${kind}|${carb ? 1 : 0}|${PL.key(i)}`;
    if (!key.has(k)) { key.set(k, slots.length); slots.push({ side: p.side, S: pS(i), W: pW(i, kind, carb) }); }
    pslot[i] = key.get(k);
  });
  // 3D figure slots (figures.js): side uniform, or tank crew dress for men of a vehicle crew, × weapon
  const crew = new Set(); for (const v of M.platforms || []) for (const c of v.crew || []) if (c[1] >= 0) crew.add(c[1]);
  const fslots = [], fkey = new Map(), fslot = new Int16Array(M.np), crewSlot = [];
  const slotFor = (side, kind, isCrew, carb = false, i = -1) => {
    const k = `${isCrew ? 'c' : 's'}${side}|${kind}${carb ? 'c' : ''}|${i >= 0 && !isCrew ? PL.key(i) : ''}`;
    if (!fkey.has(k)) {
      const S = i >= 0 && !isCrew ? pS(i) : styles[side];
      fkey.set(k, fslots.length); fslots.push({ side, crew: isCrew, S: isCrew ? { ...S, ...CREW_DRESS[side === 1 ? 1 : 0] } : S, W: i >= 0 && !isCrew ? pW(i, kind, carb) : weap(kind, carb) });
    }
    return fkey.get(k);
  };
  M.persons.forEach((p, i) => { fslot[i] = slotFor(p.side, wkind(p.wclass), crew.has(i), carbine(p), i); });
  for (const v of M.platforms || []) if (crewSlot[v.side] === undefined) crewSlot[v.side] = slotFor(v.side, 3, true);
  setupFigures(fslots, era, M.np);
  return { era, E, styles, slots, pslot, fslot, crewSlot };
}
// Tank crews' dress: US tanker's jacket and helmet; German black Panzer wrap and side cap.
const CREW_DRESS = [
  { jacket: [118, 104, 74], trousers: [96, 88, 62], lower: [96, 88, 62], boots: [74, 54, 38], helmet: [96, 76, 52], helm: 'm1', kit: [120, 108, 80] },
  { jacket: [36, 36, 39], trousers: [36, 36, 39], lower: [36, 36, 39], boots: [28, 26, 24], helmet: [34, 34, 37], helm: 'cap', kit: [40, 36, 30] },
];

// Build-time breakdown of the last buildScene (ms by phase), logged with "scene built" (loading.js).
const BUILD_MS = {};
function buildScene() {
  for (const k in BUILD_MS) delete BUILD_MS[k];
  let tLap = performance.now();
  const lap = k => { const n = performance.now(); BUILD_MS[k] = (BUILD_MS[k] || 0) + n - tLap; tLap = n; };
  set({ TER: M.ter }); set({ LOOK: buildLook() });
  const palette = name => BIOMES[LOOK.E.biomeAliases?.[name] ?? name];
  set({ BIO: palette(M.meta.biome) || palette(manifestBiome.get(M.scenario)) || palette(SCENARIO_BIOME[M.scenario]) || palette(LOOK.E.biome) || BIOMES.summer });
  const amb = M.meta.light?.ambient ?? M.light?.ambient; // fraction of daylight, if the file says (absent: day)
  if (amb !== undefined && amb < 0.5) { // dusk or night: dim blue moonlight, so flashes and fires carry the scene
    const n = nightLight(amb, BIO); // as lit or as the eye adapts (js/weather.js)
    set({ BIO: { ...BIO, label: BIO.label + (amb < 0.2 ? ' · night' : ' · dusk'), bg: n.bg, sun: n.sun, amb: n.amb } });
  }
  const atlas = makeAtlas(2048, 2048);
  fxSprites(atlas, BIO);
  const scen = { atlas, statics: [], treeSprites: [], pineSprites: [], bushSprites: [], hedgeSprites: [], hedges: [], wallShadows: new Batch(256, false), wire: [] };
  if (!VEG.on) { // ?veg=0: the older flat sprites
  for (let v = 0; v < 6; v++) { const s = treeSprite(atlas, 'tree' + v, 'tree', 10 + v * 1.6, 100 + v, BIO); s.kind = 'tree'; scen.treeSprites.push(s); }
  for (let v = 0; v < 6; v++) { const s = treeSprite(atlas, 'pine' + v, 'pine', 11 + v * 1.4, 200 + v, BIO); s.kind = 'pine'; scen.pineSprites.push(s); }
  for (let v = 0; v < 4; v++) { const s = treeSprite(atlas, 'bush' + v, 'bush', 2.4 + v * 0.5, 300 + v, BIO); s.kind = 'bush'; scen.bushSprites.push(s); }
  for (let v = 0; v < 6; v++) { const s = treeSprite(atlas, 'hedge' + v, 'hedge', 2.6, 400 + v, BIO); s.kind = 'hedge'; scen.hedgeSprites.push(s); }
  }
  scen.feat = groundFeatures(); lap('look');
  scen.terrain = buildTerrainMesh(); lap('mesh');
  scen.albedoCv = buildAlbedo(scen.feat);
  scen.albedo = texFromCanvas(scen.albedoCv); lap('albedo');
  { const mt = scen.albedoCv.mat; scen.matTex = rawTex(MAT_UNIT, mt.W, mt.H, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, mt.data, gl.LINEAR); scen.albedoCv.mat = null; }
  scen.craters = buildCraters(); scen.season = seasonCode();
  scen.veg = buildVegTexture(); scen.rel = buildReliefTexture();
  lap('textures'); scen.walls = buildWalls(scen);
  scen.wallShadows.upload();
  scen.wireLines = engWire(() => tNow) || (scen.wire.length ? buildWire(scen.wire) : null); // belts by kind, gaps opening in time (js/engineering.js)
  scen.cuts = buildCuts(scen.feat.exc);
  lap('walls');
  if (!VEG.on) buildScenery(scen); else buildVegetation(groundZ, scen.hedges);
  lap('vegetation');
  scen.static = buildStaticBatches(scen);
  scen.atlasTex = texFromCanvas(atlas.cv);
  if (VEG.on) hookVegetation(scen);
  if (!SHM.pre.includes(terrainPreFrame)) SHM.pre.push(terrainPreFrame);
  if (!SHM.pre.includes(aidsPreFrame)) SHM.pre.unshift(aidsPreFrame); // before the vegetation's culling (it reads the cut-away circles)
  scen.soldierCv = buildSoldierAtlas(LOOK);
  scen.soldierTex = texFromCanvas(scen.soldierCv); lap('figures');
  scen.flash = new Float32Array(4);
  scen.dyn = { soldiers: new Batch(512), decals: new Batch(1024), fxAdd: new Batch(512), fxAlpha: new Batch(2048), lines: new Batch(1024, true, lineQuad), scorch: new Batch(256) };
  { const L = scen.dyn.lines, d = L.draw.bind(L); L.draw = () => { d(); drawXray(); }; } // the X-ray silhouettes (aids.js) go after the last draw of the frame
  let hs = 0; for (const h of TER.height) hs += h; cam.tz = hs / TER.height.length * TUNE.zEx;
  set({ depthRange: Math.hypot(TER.w, TER.h) + 400 });
  return scen;
}

// The vegetation draws where frame.js draws the scenery sprites (SCENE.static.sb, with the sprite
// program bound and alpha to coverage on) and its blob shadows with theirs (SCENE.static.sh, only
// when the sun shadow map is off: with it on, the plants cast into it). The per-frame culling and
// the shadow casters run from shadow.js's hooks.
function hookVegetation(scen) {
  if (!SHM.pre.includes(vegPreFrame)) SHM.pre.push(vegPreFrame);
  if (!SHM.cast.includes(drawVegShadow)) SHM.cast.push(drawVegShadow);
  const sb0 = scen.static.sb, sh0 = scen.static.sh, blobs = vegBlobShadows(scen.atlas.items.shadow);
  scen.static.sb = { n: 1, draw() { sb0.draw(); drawVegetation(); gl.useProgram(PR.sprite.p); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, scen.atlasTex); }, dispose() { sb0.dispose(); } };
  scen.static.sh = { n: 1, draw() { sh0.draw(); if (!SHM.on) blobs.draw(); }, dispose() { sh0.dispose(); blobs.dispose(); } };
}

// Free every GL object of a scene (before another replay is loaded).
function disposeScene(S) {
  if (!S) return;
  disposeVegetation();
  for (const t of [S.albedo, S.veg, S.rel, S.atlasTex, S.soldierTex, S.matTex, S.craters && S.craters.tex]) if (t) gl.deleteTexture(t);
  for (const o of [S.terrain, S.walls]) { gl.deleteVertexArray(o.vao); for (const b of o.bufs) gl.deleteBuffer(b); }
  if (S.cuts) for (const o of [S.cuts.inner, S.cuts.mouth]) { gl.deleteVertexArray(o.vao); gl.deleteBuffer(o.buf); }
  for (const b of [S.static.sb, S.static.sh, S.wallShadows, S.wireLines, ...Object.values(S.dyn)]) if (b) b.dispose();
}

export { BUILD_MS, buildScene, disposeScene, drawTerrain, groundH, groundZ };
