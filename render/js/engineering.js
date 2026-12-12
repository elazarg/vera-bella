// Obstacles, mines and engineers (replay `obstacles`, `engineering`; docs/20-obstacles-engineers.md
// §8, render/SCHEMA.md).
//
// Wire: each belt as pickets and strands laid out by its kind (`engineering.wire[].kind`):
//   double_apron  a centre row of long pickets with an apron of diagonal wires to anchor pickets
//                 on each side, strands along the aprons;
//   concertina    coils (one, or a pyramid of three in a deep belt) on a few pickets;
//   low_wire      a low grid of short pickets with strands criss-crossed between them;
//   any other     (german_belt, somme_belt, a belt without a kind) rows of pickets across the depth,
//                 strands along each row and diagonals between rows: an entanglement.
// Gaps open at their time (`engineering.gaps`; the start-of-run gaps in `obstacles[k].gaps`): what
// lies in a gap is gone, the strands cut at its edges hang down from the last picket, and a
// Bangalore's gap is strewn with torn wire on scorched ground. The wire is rebuilt only when
// another gap opens.
// Mines (from a field's `shown_from`): a marked field's edges carry a single strand on short
// stakes with warning boards every ~12 m; every field shown has a faint outline on the ground (an
// aid: who believes in it is in the inspector, not drawn). Mines fired: a fountain of soil
// (Schu-mine), a burst a metre up (S-mine), a big one with a crater (Tellermine); mines lifted lie
// by a marker stake; lanes cleared: white tape along both edges with stakes when marked, a faint
// line otherwise; a Bangalore lies across the belt from its placing until it fires (a line of
// flashes and dust along it); a man held in wire has strands round him while held.
import { BIO, M, TER } from './state.js';
import { clamp, h2, lerp } from './math.js';
import { cam } from './camera.js';
import { Batch, lineQuad } from './gl.js';
import { groundZ } from './scene.js';
import { colour } from './look.js';

// ---------------------------------------------------------------------------------------------
// Decode (called from decode.js with the raw replay): belts, gaps over time, and the rest as is.
function decodeEngineering(d, M) {
  const E = d.engineering || null, xy = p => Array.isArray(p) ? p : [p.x, p.y];
  const belts = (d.obstacles || (d.terrain && d.terrain.obstacles) || []).map((o, k) => {
    const arr = Array.isArray(o), a = arr ? [o[0], o[1]] : xy(o.a), b = arr ? [o[2], o[3]] : xy(o.b);
    return { k, a, b, depth: (arr ? o[4] : o.depth_m) || 3, height: 1.0, kind: '', gaps0: ((arr ? o[5] : o.gaps) || []).map(g => [g[0], g[1]]) };
  });
  for (const w of E?.wire || []) { const B = belts[w.belt]; if (B) { B.kind = String(w.kind || ''); B.height = w.height_m || B.height; if (w.depth_m) B.depth = w.depth_m; } }
  // the pack's look of its obstacle belts (meta.look.obstacle: wire or stakes), over the kind's
  const ob = d.meta?.look?.obstacle;
  if (ob?.shape === 'stakes') for (const B of belts) { B.kind = 'stakes'; B.col = colour(ob.colour) || null; }
  const gaps = [];
  for (const B of belts) for (const [c, w] of B.gaps0) gaps.push({ t: -1, belt: B.k, along: c, w, how: 'start' });
  for (const g of E?.gaps || []) { const [t, belt, along, w, how, x, y] = g; if (w > 0 && belts[belt]) gaps.push({ t, belt, along, w, how: String(how || ''), x, y }); }
  gaps.sort((p, q) => p.t - q.t);
  const eng = {
    belts, gaps,
    caught: (E?.caught || []).map(([t, until, who, x, y]) => ({ t, until, who, x, y })),
    fields: (E?.minefields || []).map(f => ({ ...f, a: xy(f.a), b: xy(f.b), from: f.shown_from ?? 0 })),
    fired: (E?.mines_fired || []).map(([t, x, y, type, who, veh]) => ({ t, x, y, type: String(type || ''), who, veh })).sort((p, q) => p.t - q.t),
    found: (E?.mines_found || []).map(([t, x, y, who]) => ({ t, x, y, who })),
    lanes: (E?.lanes || []).map(([t, ax, ay, bx, by, w, side, marked]) => ({ t, ax, ay, bx, by, w, side, marked: !!marked })),
    charges: (E?.charges || []).map(([t, fires, ax, ay, bx, by, who]) => ({ t, fires, ax, ay, bx, by, who })),
    work: (E?.work || []).map(([t, who, what, start, x, y]) => ({ t, who, what, start: !!start, x, y })),
  };
  // a mine's or a charge's burst is drawn here; drop the plain detonation the replay also logs there
  if (M.booms && (eng.fired.length || eng.charges.length)) {
    const near = b => eng.fired.some(f => Math.abs(f.t - b.t) < 1.2 && Math.hypot(f.x - b.x, f.y - b.y) < 3);
    M.booms = M.booms.filter(b => !near(b));
  }
  M.eng = eng;
  return eng;
}

// ---------------------------------------------------------------------------------------------
// Wire: primitives in the belt's frame (s along a→b, o across, z up), clipped by the open gaps.
const POST = [0.22, 0.18, 0.13], STRAND = [0.34, 0.32, 0.3], RUST = [0.4, 0.27, 0.18];
function belt(B, P) { // P.post(s, o, h), P.line(s0, o0, z0, s1, o1, z1, sag), P.stake(s, o, lean, h)
  const L = Math.hypot(B.b[0] - B.a[0], B.b[1] - B.a[1]), D = B.depth, Hh = clamp(B.height || 1, 0.3, 2), kind = B.kind;
  const jit = (k, r) => (h2(k + r * 97, B.k * 131 + 7) - 0.5);
  if (kind === 'stakes') { // a pack's look (meta.look.obstacle): stakes driven slanting, staggered rows across the depth, ~0.7 m apart
    const rows = clamp(Math.round(D / 0.7), 1, 8), n = Math.max(1, Math.round(L / 0.7));
    for (let r = 0; r < rows; r++) for (let i = 0; i <= n; i++) {
      const s = L * (i + (r % 2) * 0.5) / n + jit(i, r) * 0.15; if (s > L) continue;
      P.stake(s, (rows > 1 ? -D / 2 + D * r / (rows - 1) : 0) + jit(r, i) * 0.12, 0.55, Hh * (1.0 + 0.2 * jit(i + 3, r)));
    }
    return;
  }
  if (/apron/.test(kind)) {
    const sp = 3, n = Math.max(1, Math.round(L / sp));
    for (let i = 0; i <= n; i++) {
      const s = L * i / n; P.post(s, 0, Hh);
      for (const sd of [1, -1]) { const o = sd * D / 2, sa = s + jit(i, sd) * 0.3; P.post(sa, o, 0.25); P.line(s, 0, Hh, sa, o, 0.2, 0); }
      if (i < n) { const s1 = L * (i + 1) / n; P.line(s, 0, Hh, s1, 0, Hh, 0.06); P.line(s, 0, Hh * 0.5, s1, 0, Hh * 0.5, 0.05); P.line(s, 0, Hh, s1, 0, Hh * 0.2, 0.04); P.line(s, 0, Hh * 0.2, s1, 0, Hh, 0.04);
        for (const sd of [1, -1]) for (const f of [0.33, 0.66]) P.line(s, sd * D / 2 * f, Hh * (1 - f) + 0.2 * f, s1, sd * D / 2 * f, Hh * (1 - f) + 0.2 * f, 0.05); }
    }
    return;
  }
  if (/concertina/.test(kind)) {
    const r = Math.min(0.5, Hh / 2.6 + 0.05), rows = D >= 2 ? [[-r * 1.05, r], [r * 1.05, r], [0, r * 2.75]] : [[0, r]];
    const pitch = 0.22;
    for (const [o, zc] of rows) {
      const nl = Math.max(4, Math.round(L / pitch)), steps = 6;
      let prev = null;
      for (let i = 0; i <= nl * steps; i++) {
        const u = i / steps, s = u * pitch * (L / (nl * pitch)), a = u * 2 * Math.PI;
        const pt = [s + Math.sin(a) * 0.05, o + Math.cos(a) * r * (0.92 + 0.08 * Math.sin(u * 0.7)), zc + Math.sin(a) * r * 0.95];
        if (prev) P.line(prev[0], prev[1], prev[2], pt[0], pt[1], pt[2], 0);
        prev = pt;
      }
    }
    const n = Math.max(1, Math.round(L / 5)); for (let i = 0; i <= n; i++) P.post(L * i / n, 0, rows.length > 1 ? r * 3.6 : r * 2.1);
    return;
  }
  if (/low/.test(kind)) {
    const sp = 2.2, n = Math.max(1, Math.round(L / sp)), m = Math.max(1, Math.round(D / 2));
    const pt = (i, j) => [L * i / n + jit(i, j) * 0.6, -D / 2 + D * j / m + jit(j, i) * 0.4];
    for (let i = 0; i <= n; i++) for (let j = 0; j <= m; j++) {
      const [s, o] = pt(i, j), h = Hh * (0.85 + 0.3 * h2(i, j + 5)); P.post(s, o, h);
      if (i < n) { const [s1, o1] = pt(i + 1, j); P.line(s, o, h, s1, o1, h, 0.04); }
      if (j < m) { const [s1, o1] = pt(i, j + 1); P.line(s, o, h, s1, o1, h, 0.04); }
      if (i < n && j < m) { const [s1, o1] = pt(i + 1, j + 1); P.line(s, o, h, s1, o1, h * 0.6, 0.04); }
    }
    return;
  }
  // entanglement: rows of pickets across the depth, strands along and between them
  const rows = D > 1.5 ? clamp(Math.round(D / 1.4), 2, 12) : 1, n = Math.max(1, Math.round(L / 3));
  const pts = [];
  for (let r = 0; r < rows; r++) {
    const o0 = rows > 1 ? -D / 2 + D * r / (rows - 1) : 0, row = [];
    for (let i = 0; i <= n; i++) { const s = L * i / n + jit(i, r) * 0.8, o = o0 + jit(r, i) * 0.4, h = Hh * (0.85 + 0.3 * h2(i, r + 5)); row.push([s, o, h]); P.post(s, o, h); }
    pts.push(row);
  }
  for (const row of pts) for (let i = 0; i + 1 < row.length; i++) {
    const a = row[i], b = row[i + 1];
    for (const f of [0.3, 0.62, 0.95]) P.line(a[0], a[1], a[2] * f, b[0], b[1], b[2] * f, 0.08);
    P.line(a[0], a[1], a[2] * 0.95, b[0], b[1], b[2] * 0.15, 0.05); P.line(a[0], a[1], a[2] * 0.15, b[0], b[1], b[2] * 0.95, 0.05);
  }
  for (let r = 0; r + 1 < pts.length; r++) for (let i = 0; i < pts[r].length; i++) {
    const a = pts[r][i], b = pts[r + 1][i], c = pts[r + 1][Math.min(i + 1, pts[r].length - 1)];
    P.line(a[0], a[1], a[2] * 0.9, b[0], b[1], b[2] * 0.2, 0.06); P.line(a[0], a[1], a[2] * 0.2, b[0], b[1], b[2] * 0.9, 0.06); P.line(a[0], a[1], a[2] * 0.7, c[0], c[1], c[2] * 0.5, 0.06);
  }
}

// Build the wire of every belt as it stands with the gaps open by t (gap list prefix).
function buildWireAt(eng, nOpen) {
  const Lb = new Batch(256, false, lineQuad);
  const open = eng.gaps.slice(0, nOpen);
  for (const B of eng.belts) {
    const ax = B.a[0], ay = B.a[1], L = Math.hypot(B.b[0] - ax, B.b[1] - ay); if (L < 0.1) continue;
    const ux = (B.b[0] - ax) / L, uy = (B.b[1] - ay) / L, nx = -uy, ny = ux;
    const G = open.filter(g => g.belt === B.k).map(g => [g.along - g.w / 2, g.along + g.w / 2, g.how]);
    const W = (s, o) => { const x = ax + ux * s + nx * o, y = ay + uy * s + ny * o; return [x, y, groundZ(x, y)]; };
    const inGap = s => G.find(g => s > g[0] && s < g[1]);
    const seg = (p, q, w, col, a = 0.85) => Lb.push(p[0], p[1], p[2], w, q[0], q[1], q[2], 1, col[0], col[1], col[2], a, 0, 0, 0, 0);
    const P = {
      post(s, o, h) { if (inGap(s)) return; const g = W(s, o); seg([g[0], g[1], g[2] - 0.05], [g[0], g[1], g[2] + h], 1.3, POST, 0.95); },
      stake(s, o, lean, h) { if (inGap(s)) return; const g = W(s, o), q = W(s, o + lean); seg([g[0], g[1], g[2] - 0.05], [q[0], q[1], g[2] + h], 1.6, B.col ? B.col.map(c => c / 255) : POST, 0.95); },
      line(s0, o0, z0, s1, o1, z1, sag) {
        // clip [s0, s1] by the gaps; a cut end hangs from where it was cut toward the ground
        let parts = [[0, 1]];
        for (const g of G) {
          const out = [];
          for (const [t0, t1] of parts) {
            const sA = lerp(s0, s1, t0), sB = lerp(s0, s1, t1), lo = Math.min(sA, sB), hi = Math.max(sA, sB);
            if (hi <= g[0] || lo >= g[1]) { out.push([t0, t1]); continue; }
            const ds = s1 - s0, tg0 = Math.abs(ds) < 1e-6 ? -1 : (g[0] - s0) / ds, tg1 = Math.abs(ds) < 1e-6 ? 2 : (g[1] - s0) / ds;
            const ta = Math.min(tg0, tg1), tb = Math.max(tg0, tg1);
            if (Math.abs(ds) < 1e-6) continue; // a cross strand inside the gap: gone
            if (ta > t0) out.push([t0, Math.min(t1, ta)]);
            if (tb < t1) out.push([Math.max(t0, tb), t1]);
          }
          parts = out;
        }
        const at = t => { const s = lerp(s0, s1, t), o = lerp(o0, o1, t), z = lerp(z0, z1, t) - sag * 4 * t * (1 - t); const g = W(s, o); return [g[0], g[1], g[2] + Math.max(0.02, z)]; };
        for (const [t0, t1] of parts) {
          if (t1 - t0 < 1e-3) continue;
          const m = (t0 + t1) / 2; seg(at(t0), at(m), 0.8, STRAND); seg(at(m), at(t1), 0.8, STRAND);
          for (const [te, dir] of [[t0, -1], [t1, 1]]) if (te > 1e-3 && te < 1 - 1e-3) { // the cut end hangs
            const p = at(te), sEnd = lerp(s0, s1, te), away = (G.find(g => Math.abs(g[0] - sEnd) < 0.01) ? -1 : 1) * 0.35;
            const q = W(sEnd + away, lerp(o0, o1, te) + (h2(Math.round(sEnd * 10), Math.round(p[2] * 10)) - 0.5) * 0.4); q[2] += 0.05;
            seg(p, [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2, (p[2] + q[2]) / 2 - 0.1], 0.8, RUST); seg([(p[0] + q[0]) / 2, (p[1] + q[1]) / 2, (p[2] + q[2]) / 2 - 0.1], q, 0.8, RUST);
          }
        }
      },
    };
    belt(B, P);
    // a blown gap: torn wire and picket stumps strewn across it
    for (const g of G) if (/bangalore|shell/.test(g[2])) for (let j = 0; j < 14; j++) {
      const s = lerp(g[0], g[1], h2(j, B.k * 7 + Math.round(g[0]))), o = (h2(j + 40, Math.round(g[1] * 3)) - 0.5) * B.depth * 1.2, a = h2(j, 99) * 6.283, l = 0.4 + 0.8 * h2(j, 98);
      const p = W(s, o), q = W(s + Math.cos(a) * l, o + Math.sin(a) * l);
      seg([p[0], p[1], p[2] + 0.06], [q[0], q[1], q[2] + 0.1 + 0.15 * h2(j, 97)], 0.8, RUST, 0.8);
    }
  }
  Lb.upload();
  return Lb;
}
// The wire as a drawable (scene.js S.wireLines): rebuilt when the gaps open by tNow change.
function engWire(tNowRef) {
  const eng = M.eng; if (!eng || !eng.belts.length) return null;
  let n = -1, B = null;
  return {
    draw() {
      const t = tNowRef(); let k = 0; while (k < eng.gaps.length && eng.gaps[k].t <= t) k++;
      if (k !== n || !B) { if (B) B.dispose(); B = buildWireAt(eng, k); n = k; }
      B.draw();
    },
    dispose() { if (B) B.dispose(); B = null; },
  };
}

// ---------------------------------------------------------------------------------------------
// Per frame (frame.js, after the vehicles): mines, lanes, charges, men caught. C as buildVehicles.
const TAPE = [0.92, 0.92, 0.88], BOARD = [0.86, 0.82, 0.62], RED = [0.72, 0.12, 0.08], SOIL = [70, 58, 44];
function engFrame(C) {
  const eng = M.eng; if (!eng) return;
  const { lines, dec, add, alp, fx, A, effS, t, wind } = C;
  const pxm = cam.zoom * Math.min(2, window.devicePixelRatio || 1), mw = (m, min = 0.8) => Math.max(min, m * pxm * 0.5);
  const seg = (p, q, w, col, a = 0.9) => lines.push(p[0], p[1], p[2], w, q[0], q[1], q[2], 1, col[0], col[1], col[2], a, 0, 0, 0, 0);
  const G = (x, y, dz = 0) => [x, y, groundZ(x, y) + dz];
  // minefields shown by now: the outline (aid), and on a marked field a strand on stakes with boards
  for (const f of eng.fields) {
    if (t < f.from) continue;
    const L = Math.hypot(f.b[0] - f.a[0], f.b[1] - f.a[1]); if (L < 0.5) continue;
    const ux = (f.b[0] - f.a[0]) / L, uy = (f.b[1] - f.a[1]) / L, nx = -uy, ny = ux, hd = (f.depth_m || 10) / 2;
    const C4 = [[0, -hd], [L, -hd], [L, hd], [0, hd]].map(([s, o]) => [f.a[0] + ux * s + nx * o, f.a[1] + uy * s + ny * o]);
    for (let i = 0; i < 4; i++) { // dashed outline on the ground
      const p = C4[i], q = C4[(i + 1) % 4], l = Math.hypot(q[0] - p[0], q[1] - p[1]), nd = Math.max(1, Math.round(l / 4));
      for (let j = 0; j < nd; j++) { const a0 = j / nd, a1 = (j + 0.55) / nd; seg(G(lerp(p[0], q[0], a0), lerp(p[1], q[1], a0), 0.05), G(lerp(p[0], q[0], a1), lerp(p[1], q[1], a1), 0.05), 1.1, RED, 0.45); }
    }
    if (!f.marked) continue;
    for (let i = 0; i < 4; i++) {
      const p = C4[i], q = C4[(i + 1) % 4], l = Math.hypot(q[0] - p[0], q[1] - p[1]), nd = Math.max(1, Math.round(l / 6));
      for (let j = 0; j < nd; j++) {
        const a = G(lerp(p[0], q[0], j / nd), lerp(p[1], q[1], j / nd)), b = G(lerp(p[0], q[0], (j + 1) / nd), lerp(p[1], q[1], (j + 1) / nd));
        seg([a[0], a[1], a[2]], [a[0], a[1], a[2] + 0.75], mw(0.05, 1), POST);           // stake
        seg([a[0], a[1], a[2] + 0.6], [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2 + 0.52], 0.7, STRAND, 0.8); // the strand, sagging
        seg([(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2 + 0.52], [b[0], b[1], b[2] + 0.6], 0.7, STRAND, 0.8);
        if (j % 2 === 0) { // a warning board on the stake, facing out
          const ex = (q[0] - p[0]) / l * 0.18, ey = (q[1] - p[1]) / l * 0.18;
          seg([a[0] - ex, a[1] - ey, a[2] + 0.7], [a[0] + ex, a[1] + ey, a[2] + 0.7], mw(0.24, 1.6), RED, 0.95);
          seg([a[0] - ex * 0.8, a[1] - ey * 0.8, a[2] + 0.7], [a[0] + ex * 0.8, a[1] + ey * 0.8, a[2] + 0.7], mw(0.17, 1), BOARD, 0.95);
        }
      }
    }
  }
  // lanes cleared: white tape on stakes along both edges (marked), a faint line otherwise
  for (const l of eng.lanes) {
    if (t < l.t) continue;
    const L = Math.hypot(l.bx - l.ax, l.by - l.ay); if (L < 0.3) continue;
    const ux = (l.bx - l.ax) / L, uy = (l.by - l.ay) / L, nx = -uy, ny = ux, hw = (l.w || 1) / 2;
    for (const sd of [1, -1]) {
      const n = Math.max(1, Math.round(L / 4));
      for (let j = 0; j < n; j++) {
        const s0 = L * j / n, s1 = L * (j + 1) / n, o = sd * hw;
        const a = G(l.ax + ux * s0 + nx * o, l.ay + uy * s0 + ny * o, l.marked ? 0.08 : 0.04), b = G(l.ax + ux * s1 + nx * o, l.ay + uy * s1 + ny * o, l.marked ? 0.08 : 0.04);
        seg(a, b, l.marked ? mw(0.05, 1.2) : 0.8, TAPE, l.marked ? 0.95 : 0.35);
        if (l.marked) seg(a, [a[0], a[1], a[2] + 0.35], mw(0.03, 0.9), POST);
      }
    }
  }
  // mines lifted: a stake with a white rag, the mine lying beside it
  for (const m of eng.found) {
    if (t < m.t) continue;
    const g = G(m.x, m.y); seg(g, [g[0], g[1], g[2] + 0.45], mw(0.03, 0.9), POST); seg([g[0], g[1], g[2] + 0.4], [g[0] + 0.12, g[1], g[2] + 0.34], mw(0.06, 1), TAPE);
    alp.push(m.x + 0.35, m.y + 0.1, g[2] + 0.05, 0.3, 0.32, 0.32, 0.5, 0, A.dot.u0, A.dot.v0, A.dot.u1, A.dot.v1, 0.25, 0.25, 0.22, 1);
  }
  // Bangalore: lying across the belt from placing to firing; then a line of bursts along it
  for (const c of eng.charges) {
    if (t < c.t) continue;
    const L = Math.hypot(c.bx - c.ax, c.by - c.ay) || 1, n = Math.max(2, Math.round(L / 1.5));
    if (t < c.fires) { seg(G(c.ax, c.ay, 0.1), G(c.bx, c.by, 0.1), mw(0.06, 1.4), [0.26, 0.28, 0.18], 1); continue; }
    const age = t - c.fires; if (age > 5 * effS) { for (let j = 0; j <= n; j++) { const x = lerp(c.ax, c.bx, j / n), y = lerp(c.ay, c.by, j / n); dec.push(x, y, groundZ(x, y), 0, 1.4, 0, 0, 1.4, A.scorch.u0, A.scorch.v0, A.scorch.u1, A.scorch.v1, 1, 1, 1, 0.7); } continue; }
    for (let j = 0; j <= n; j++) {
      const x = lerp(c.ax, c.bx, j / n), y = lerp(c.ay, c.by, j / n), z = groundZ(x, y), r1 = h2(j, Math.round(c.fires * 10));
      dec.push(x, y, z, 0, 1.4, 0, 0, 1.4, A.scorch.u0, A.scorch.v0, A.scorch.u1, A.scorch.v1, 1, 1, 1, 0.7);
      if (age < 0.15 * effS) add.push(x, y, z + 0.4, 1, 3.5, 3.5, 0.5, 0, A.flash.u0, A.flash.v0, A.flash.u1, A.flash.v1, 1, 0.8, 0.5, 1 - age / (0.15 * effS));
      const u = age / (5 * effS);
      fx.push([x + wind[0] * age * 0.3, y + wind[1] * age * 0.3, z + 0.5 + 2.5 * Math.sqrt(u) * (0.6 + 0.6 * r1), (1.8 + 3 * Math.sqrt(u)), 'puff' + (j % 3), j % 2 ? SOIL : [120, 112, 100], 0.7 * (1 - u)]);
    }
  }
  // mines going off: by type
  for (const f of eng.fired) {
    const age = t - f.t; if (age < 0) break;
    const z = groundZ(f.x, f.y), S = /s-?mine|bounding/i.test(f.type), T = /teller|at\b|tank/i.test(f.type) || f.veh >= 0, big = T ? 1.8 : 1;
    dec.push(f.x, f.y, z, 0, (T ? 2.4 : 0.8), 0, 0, (T ? 2.4 : 0.8), A.scorch.u0, A.scorch.v0, A.scorch.u1, A.scorch.v1, 1, 1, 1, Math.min(1, age * 4) * 0.85); // the hole
    if (age > 5 * effS) continue;
    const zb = z + (S ? 1.0 : 0.15), fl = 0.15 * effS;
    if (age < fl) add.push(f.x, f.y, zb, 1, (S ? 4.5 : 3) * big, (S ? 4.5 : 3) * big, 0.5, 0, A.flash.u0, A.flash.v0, A.flash.u1, A.flash.v1, 1, 0.8, 0.5, 1 - age / fl);
    if (S && age < 0.4) { const ss = 0.25; alp.push(f.x, f.y, z + Math.min(1, age * 6), 0.3, ss, ss, 0.5, 0, A.dot.u0, A.dot.v0, A.dot.u1, A.dot.v1, 0.2, 0.2, 0.18, 1); } // the canister jumping
    const u = age / (5 * effS), N = T ? 14 : 8;
    for (let j = 0; j < N; j++) { // a fountain of soil (a ground burst), or a grey puff a metre up (S-mine)
      const r1 = h2(j, Math.round(f.t * 10)), r2 = h2(j + 9, Math.round(f.t * 10)), a = r1 * 6.283, rad = (0.3 + 1.6 * r2) * Math.sqrt(u) * big;
      const up = S ? 1.0 + 0.6 * r2 * Math.sqrt(u) : (0.3 + (2.5 + 3 * r2) * Math.sqrt(u) * (j < N / 2 ? 1.3 : 0.6)) * big;
      fx.push([f.x + Math.cos(a) * rad + wind[0] * age * 0.3, f.y + Math.sin(a) * rad + wind[1] * age * 0.3, z + up, (S ? 1.4 : 1.1 + 2.2 * Math.sqrt(u)) * big, 'puff' + (j % 3), S ? [150, 146, 138] : j % 3 ? SOIL : [110, 100, 86], 0.8 * (1 - u) * Math.min(1, age * 12)]);
    }
    if (!S && age < 1.4) for (let j = 0; j < 10; j++) { // clods
      const r1 = h2(j, 31 + Math.round(f.t * 10)), a = r1 * 6.283, v = (2 + 4 * h2(j, 5)) * big, vz = (5 + 6 * h2(j, 6)) * big;
      const x = f.x + Math.cos(a) * v * age, y = f.y + Math.sin(a) * v * age, zz = z + vz * age - 4.9 * age * age; if (zz < z) continue;
      alp.push(x, y, zz, 0.3, 0.16, 0.16, 0.5, 0, A.dot.u0, A.dot.v0, A.dot.u1, A.dot.v1, 0.2, 0.16, 0.11, 1);
    }
  }
  // a man held in wire: strands round him while held
  for (const c of eng.caught) {
    if (t < c.t || t > c.until) continue;
    for (let j = 0; j < 6; j++) {
      const a = h2(j, Math.round(c.t)) * 6.283, b = a + 1.2 + h2(j, 5), r = 0.35 + 0.2 * h2(j, 6), z0 = 0.2 + 0.9 * h2(j, 7), z1 = 0.2 + 0.9 * h2(j, 8);
      seg(G(c.x + Math.cos(a) * r, c.y + Math.sin(a) * r, z0), G(c.x + Math.cos(b) * r, c.y + Math.sin(b) * r, z1), 0.9, STRAND, 0.9);
    }
  }
}
// Inspector rows for person i at t: held in wire, engineer work in hand.
function engPersonRows(i, t) {
  const eng = M.eng; if (!eng || !(eng.caught.length || eng.work.length)) return [];
  // a fixed pair of rows in a replay with engineering (the panel keeps its shape)
  const c = eng.caught.find(q => q.who === i && t >= q.t && t <= q.until);
  let w = null; for (const q of eng.work) { if (q.who !== i || q.t > t) continue; w = q.start ? q : null; }
  return [['Wire', c ? `caught, ${Math.max(0, c.until - t).toFixed(0)} s to get free` : '—', c ? 'warn' : ''], ['Work', w ? `${w.what} since ${(t - w.t).toFixed(0)} s` : '—']];
}

export { decodeEngineering, engFrame, engPersonRows, engWire };
