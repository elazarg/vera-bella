// Mesh: a small builder for lit meshes (vehicles, and anything else drawn through PR.mesh).
//
// Vertex: position, normal, colour, material [id, a, b, spin] (13 floats; see shaders.js meshFS
// for the material ids). Shapes are built under a 3x4 transform (push / pop), flat shaded (plates)
// or smooth (cast and turned parts). Every helper takes points in the current frame.
import { gl } from './gl.js';

const STRIDE = 13;
const I3 = () => [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0];
const mul34 = (A, B) => { const R = new Array(12); for (let r = 0; r < 3; r++) for (let c = 0; c < 4; c++) R[r * 4 + c] = A[r * 4] * B[c] + A[r * 4 + 1] * B[4 + c] + A[r * 4 + 2] * B[8 + c] + (c === 3 ? A[r * 4 + 3] : 0); return R; };
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const add = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const scl = (a, k) => [a[0] * k, a[1] * k, a[2] * k];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const len = a => Math.hypot(a[0], a[1], a[2]);
const nrm = a => { const l = len(a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
const lerp3 = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
// Transforms (3x4, row-major): translation, rotations about x, y, z, uniform or per-axis scale.
const T = (x, y, z) => [1, 0, 0, x, 0, 1, 0, y, 0, 0, 1, z];
const Rz = a => { const c = Math.cos(a), s = Math.sin(a); return [c, -s, 0, 0, s, c, 0, 0, 0, 0, 1, 0]; };
const Ry = a => { const c = Math.cos(a), s = Math.sin(a); return [c, 0, s, 0, 0, 1, 0, 0, -s, 0, c, 0]; };
const Rx = a => { const c = Math.cos(a), s = Math.sin(a); return [1, 0, 0, 0, 0, c, -s, 0, 0, s, c, 0]; };
const S3 = (x, y = x, z = x) => [x, 0, 0, 0, 0, y, 0, 0, 0, 0, z, 0];

class MeshBuilder {
  constructor(cap = 8192) { this.d = new Float32Array(cap * STRIDE); this.n = 0; this.M = I3(); this.st = []; this.m = [0, 0, 0, 0]; }
  reset() { this.n = 0; this.M = I3(); this.st.length = 0; this.m = [0, 0, 0, 0]; return this; }
  push(A) { this.st.push(this.M); this.M = mul34(this.M, A); return this; }
  pop() { this.M = this.st.pop(); return this; }
  set(A) { this.M = A.slice(); return this; }
  // material for what follows: id, a, b (spin is set by wheel helpers)
  mat(id, a = 0, b = 0) { this.m = [id, a, b, 0]; return this; }
  get count() { return this.n / STRIDE; }
  vert(p, n, c, m = this.m) {
    if (this.n + STRIDE > this.d.length) { const d = new Float32Array(this.d.length * 2); d.set(this.d); this.d = d; }
    const A = this.M, D = this.d, q = this.n; this.n += STRIDE;
    D[q] = A[0] * p[0] + A[1] * p[1] + A[2] * p[2] + A[3]; D[q + 1] = A[4] * p[0] + A[5] * p[1] + A[6] * p[2] + A[7]; D[q + 2] = A[8] * p[0] + A[9] * p[1] + A[10] * p[2] + A[11];
    let x = A[0] * n[0] + A[1] * n[1] + A[2] * n[2], y = A[4] * n[0] + A[5] * n[1] + A[6] * n[2], z = A[8] * n[0] + A[9] * n[1] + A[10] * n[2]; const l = Math.hypot(x, y, z) || 1;
    D[q + 3] = x / l; D[q + 4] = y / l; D[q + 5] = z / l; D[q + 6] = c[0]; D[q + 7] = c[1]; D[q + 8] = c[2];
    D[q + 9] = m[0]; D[q + 10] = m[1]; D[q + 11] = m[2]; D[q + 12] = m[3];
  }
  // Flat triangle (counter-clockwise seen from outside); narrow faces (bevels) get edge wear.
  tri(a, b, c, col, m) {
    const n = cross(sub(b, a), sub(c, a)); if (len(n) < 1e-10) return this;
    m = m || this.m; this.vert(a, n, col, m); this.vert(b, n, col, m); this.vert(c, n, col, m);
    return this;
  }
  quad(a, b, c, d, col) {
    let m = this.m;
    if (m[0] === 0 && m[3] === 0) { const w = Math.min(len(sub(b, a)) + len(sub(c, d)), len(sub(d, a)) + len(sub(c, b))) / 2; if (w < 0.07) m = [m[0], m[1], 1, 0]; }
    const n = cross(sub(c, a), sub(d, b)); if (len(n) < 1e-10) return this;
    for (const p of [a, b, c, a, c, d]) this.vert(p, n, col, m);
    return this;
  }
  // convex polygon (fan), counter-clockwise from outside
  poly(P, col) { for (let i = 1; i + 1 < P.length; i++) this.tri(P[0], P[i], P[i + 1], col); }
  // Flat loft between rings (each closed, same count, counter-clockwise from above). caps: bottom, top.
  loft(R, col, { top = true, bottom = false, topCol = col } = {}) {
    for (let r = 0; r + 1 < R.length; r++) { const A = R[r], B = R[r + 1], n = A.length; for (let i = 0; i < n; i++) { const j = (i + 1) % n; this.quad(A[i], A[j], B[j], B[i], col); } }
    if (top) this.cap(R[R.length - 1], topCol, 1);
    if (bottom) this.cap(R[0], col, -1);
    return this;
  }
  cap(P, col, dir) { // fan from the centroid; dir 1: faces the ring's "up", -1 reversed
    const c = P.reduce((s, p) => add(s, p), [0, 0, 0]).map(v => v / P.length);
    for (let i = 0; i < P.length; i++) { const j = (i + 1) % P.length; if (len(sub(P[i], P[j])) < 1e-7) continue; if (dir > 0) this.tri(c, P[i], P[j], col); else this.tri(c, P[j], P[i], col); }
    return this;
  }
  // Smooth grid: rows of points (each row a ring if closed). Normals averaged over the grid.
  smooth(R, col, { closed = true, top = false, bottom = false, topCol = col, flatCaps = true } = {}) {
    const nr = R.length, nc = R[0].length, N = R.map(r => r.map(() => [0, 0, 0]));
    const cols = closed ? nc : nc - 1;
    for (let r = 0; r + 1 < nr; r++) for (let i = 0; i < cols; i++) {
      const j = (i + 1) % nc, a = R[r][i], b = R[r][j], c = R[r + 1][j], d = R[r + 1][i];
      const n = cross(sub(c, a), sub(d, b));
      for (const [rr, ii] of [[r, i], [r, j], [r + 1, j], [r + 1, i]]) { const q = N[rr][ii]; q[0] += n[0]; q[1] += n[1]; q[2] += n[2]; }
    }
    for (let r = 0; r + 1 < nr; r++) for (let i = 0; i < cols; i++) {
      const j = (i + 1) % nc, a = R[r][i], b = R[r][j], c = R[r + 1][j], d = R[r + 1][i];
      if (len(cross(sub(c, a), sub(d, b))) < 1e-12) continue;
      const na = N[r][i], nb = N[r][j], nc2 = N[r + 1][j], nd = N[r + 1][i];
      this.vert(a, na, col); this.vert(b, nb, col); this.vert(c, nc2, col); this.vert(a, na, col); this.vert(c, nc2, col); this.vert(d, nd, col);
    }
    if (top && flatCaps) this.cap(R[nr - 1], topCol, 1);
    if (bottom && flatCaps) this.cap(R[0], col, -1);
    return this;
  }
  // Box with bevelled edges (b metres), flat shaded; bevel faces wear.
  box(x0, x1, y0, y1, z0, z1, col, b = 0.02, { top = true, bottom = false, topCol = col } = {}) {
    b = Math.min(b, (x1 - x0) / 3, (y1 - y0) / 3, (z1 - z0) / 3);
    const oct = (z, i) => [[x1 - i, y0 + b], [x1 - i, y1 - b], [x1 - b, y1 - i], [x0 + b, y1 - i], [x0 + i, y1 - b], [x0 + i, y0 + b], [x0 + b, y0 + i], [x1 - b, y0 + i]].map(p => [p[0], p[1], z]);
    if (b <= 0.001) { this.loft([oct(z0, 0), oct(z1, 0)], col, { top, bottom, topCol }); return this; }
    this.loft([oct(z0, b), oct(z0 + b, 0), oct(z1 - b, 0), oct(z1, b)], col, { top, bottom, topCol });
    return this;
  }
  // Tube from p0 to p1 (radius r0 to r1, n sides), smooth sides, flat caps.
  tube(p0, p1, r0, r1, n, col, { cap0 = true, cap1 = true, rings = null } = {}) {
    const d = sub(p1, p0), L = len(d); if (L < 1e-6) return this; const u = scl(d, 1 / L);
    const a = Math.abs(u[2]) < 0.9 ? [0, 0, 1] : [1, 0, 0], e1 = nrm(cross(u, a)), e2 = cross(u, e1);
    const ring = (t, r) => Array.from({ length: n }, (_, i) => { const th = i / n * 2 * Math.PI, c = Math.cos(th) * r, s = Math.sin(th) * r; const p = lerp3(p0, p1, t); return [p[0] + e1[0] * c + e2[0] * s, p[1] + e1[1] * c + e2[1] * s, p[2] + e1[2] * c + e2[2] * s]; });
    const R = rings ? rings.map(([t, r]) => ring(t, r)) : [ring(0, r0), ring(1, r1)];
    this.smooth(R, col);
    if (cap1) this.cap(R[R.length - 1], col, 1);
    if (cap0) this.cap(R[0], col, -1);
    return this;
  }
  // Solid of revolution about the local y axis at (cx, cz): profile [[r, y], ...] from one face to
  // the other. Wheels pass spin = 1/radius so the shader turns them with the distance run.
  lathe(cx, cz, prof, n, col, { spin = 0, smooth = true, phase = 0 } = {}) {
    const m0 = this.m; if (spin) this.m = [m0[0], cx, cz, spin];
    let R = prof.map(([r, y]) => Array.from({ length: n }, (_, i) => { const a = (i / n + phase) * 2 * Math.PI; return [cx + Math.cos(a) * r, y, cz + Math.sin(a) * r]; }));
    // orientation: the faces must point away from the middle of the solid (else reverse the rings)
    const ym = prof.reduce((s, q) => s + q[1], 0) / prof.length, C = [cx, ym, cz]; let s = 0;
    for (let r = 0; r + 1 < R.length; r++) { const a = R[r][0], b = R[r][1], c = R[r + 1][1], d = R[r + 1][0]; s += dot(cross(sub(c, a), sub(d, b)), sub(lerp3(a, c, 0.5), C)); }
    if (s < 0) R = R.map(rg => rg.slice().reverse());
    if (smooth) this.smooth(R, col); else this.loft(R, col, { top: false });
    this.m = m0;
    return this;
  }
  // Disc in the x-z plane at y, facing +y (side 1) or -y (side -1); optionally a spinning wheel face.
  disc(cx, y, cz, r, n, side, col, spin = 0) {
    const m = spin ? [this.m[0], cx, cz, spin] : this.m, P = Array.from({ length: n }, (_, i) => { const a = i / n * 2 * Math.PI; return [cx + Math.cos(a) * r, y, cz + Math.sin(a) * r]; });
    const c = [cx, y, cz];
    for (let i = 0; i < n; i++) { const j = (i + 1) % n; if (side > 0) this.tri(c, P[j], P[i], col, m); else this.tri(c, P[i], P[j], col, m); }
    return this;
  }
  // Prism: a convex polygon in the x-z plane ([x, z] counter-clockwise as plotted with x right and
  // z up, i.e. seen from -y) from y0 to y1 (y0 < y1). smooth: round the edges along the outline.
  prismY(P, y0, y1, col, smooth = false) {
    const n = P.length;
    if (smooth) this.smooth([P.map(p => [p[0], y1, p[1]]), P.map(p => [p[0], y0, p[1]])], col);
    else for (let i = 0; i < n; i++) { const j = (i + 1) % n, a = P[i], b = P[j]; this.quad([b[0], y0, b[1]], [a[0], y0, a[1]], [a[0], y1, a[1]], [b[0], y1, b[1]], col); }
    for (let i = 1; i + 1 < n; i++) { this.tri([P[0][0], y1, P[0][1]], [P[i + 1][0], y1, P[i + 1][1]], [P[i][0], y1, P[i][1]], col); this.tri([P[0][0], y0, P[0][1]], [P[i][0], y0, P[i][1]], [P[i + 1][0], y0, P[i + 1][1]], col); }
    return this;
  }
  // Ellipsoid centred at c (radii rx, ry, rz), smooth; z0f/z1f clip it to a band (-1..1 of rz).
  ellipsoid(c, rx, ry, rz, nu, nv, col, z0f = -1, z1f = 1) {
    const R = []; const a0 = Math.asin(Math.max(-1, z0f)), a1 = Math.asin(Math.min(1, z1f));
    for (let j = 0; j <= nv; j++) { const a = a0 + (a1 - a0) * j / nv, ca = Math.cos(a), sa = Math.sin(a); R.push(Array.from({ length: nu }, (_, i) => { const b = i / nu * 2 * Math.PI; return [c[0] + Math.cos(b) * rx * ca, c[1] + Math.sin(b) * ry * ca, c[2] + sa * rz]; })); }
    this.smooth(R, col, { top: z1f < 0.999, bottom: z0f > -0.999 });
    return this;
  }
  // A marking: a quad on a surface with atlas coordinates (mat 4). P: 4 corners (bottom-left,
  // bottom-right, top-right, top-left seen from outside); uv: [u0, v0, u1, v1] (v0 top of the image).
  decal(P, uv) {
    const [u0, v0, u1, v1] = uv, n = cross(sub(P[2], P[0]), sub(P[3], P[1])), w = [1, 1, 1];
    const V = [[P[0], u0, v1], [P[1], u1, v1], [P[2], u1, v0], [P[3], u0, v0]];
    for (const k of [0, 1, 2, 0, 2, 3]) this.vert(V[k][0], n, w, [4, V[k][1], V[k][2], 0]);
    return this;
  }
  data() { return this.d.subarray(0, this.n); }
}

// GPU buffer + VAO for mesh vertices (locations 0-3).
function meshVAO(data, dyn = false) {
  const vao = gl.createVertexArray(), buf = gl.createBuffer(); gl.bindVertexArray(vao); gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  gl.bufferData(gl.ARRAY_BUFFER, data, dyn ? gl.STREAM_DRAW : gl.STATIC_DRAW);
  const sz = [3, 3, 3, 4], off = [0, 3, 6, 9];
  for (let k = 0; k < 4; k++) { gl.enableVertexAttribArray(k); gl.vertexAttribPointer(k, sz[k], gl.FLOAT, false, STRIDE * 4, off[k] * 4); }
  gl.bindVertexArray(null);
  return { vao, buf, count: data.length / STRIDE };
}
function freeVAO(o) { if (!o) return; gl.deleteVertexArray(o.vao); gl.deleteBuffer(o.buf); }

export { MeshBuilder, Rx, Ry, Rz, S3, STRIDE, T, add, cross, dot, freeVAO, len, lerp3, meshVAO, mul34, nrm, scl, sub };
