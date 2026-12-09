// Vehicles (replay `platforms` and `ptrack`, render/SCHEMA.md; docs/14): drawn at true scale as
// hull and turret boxes (outlines in the side's colour; dark when knocked out, red when
// burning), the main gun along the turret, and a mark at every hit taken so far (green: stopped,
// red: perforated). The inspector text of a vehicle: crew by seat, parts out, hits.
import { M } from './state.js';
import { groundZ } from './scene.js';
import { lerp } from './math.js';

const SIDE_COL = [[0.55, 0.75, 1.0], [1.0, 0.55, 0.45], [0.85, 0.85, 0.5], [0.7, 0.9, 0.7]];

// Pose of vehicle k at time t: [x, y, heading, turret bearing, state] (between the 1 s samples).
function poseAt(k, t) {
  const tr = M.ptrack; if (!tr || !tr.length) return null;
  let lo = 0, hi = tr.length; while (lo < hi) { const m = (lo + hi) >> 1; if (tr[m][0] <= t) lo = m + 1; else hi = m; }
  const i = Math.max(0, lo - 1);
  const a = tr[i], b = tr[Math.min(i + 1, tr.length - 1)];
  const o = 1 + k * 5, f = b[0] > a[0] ? Math.max(0, Math.min(1, (t - a[0]) / (b[0] - a[0]))) : 0;
  const ang = (u, v) => { let d = v - u; while (d > Math.PI) d -= 2 * Math.PI; while (d < -Math.PI) d += 2 * Math.PI; return u + d * f; };
  return [lerp(a[o], b[o], f), lerp(a[o + 1], b[o + 1], f), ang(a[o + 2], b[o + 2]), ang(a[o + 3], b[o + 3]), a[o + 4]];
}

// Corners of a box (centre cx, cy along bearing h; half length/width; z from z0 to z1).
function box(lines, cx, cy, h, hl, hw, z0, z1, c, a, w) {
  const ux = Math.cos(h), uy = Math.sin(h), vx = -uy, vy = ux;
  const P = [[hl, hw], [hl, -hw], [-hl, -hw], [-hl, hw]].map(([p, q]) => [cx + ux * p + vx * q, cy + uy * p + vy * q]);
  for (let i = 0; i < 4; i++) {
    const [x0, y0] = P[i], [x1, y1] = P[(i + 1) % 4];
    for (const z of [z0, z1]) lines.push(x0, y0, z, w, x1, y1, z, 0, c[0], c[1], c[2], a, 0, 0, 0, 0);
    lines.push(x0, y0, z0, w, x0, y0, z1, 0, c[0], c[1], c[2], a, 0, 0, 0, 0);
  }
  // a cross on the top, front half brighter (which way it faces)
  lines.push(cx, cy, z1, w, cx + ux * hl, cy + uy * hl, z1, 0, 1, 1, 1, a * 0.8, 0, 0, 0, 0);
}

export function drawVehicles(lines, t) {
  if (!M.platforms || !M.platforms.length) return;
  M.platforms.forEach((v, k) => {
    const p = poseAt(k, t); if (!p) return;
    const [x, y, hd, tb, st] = p, g = groundZ(x, y), H = v.hull;
    const base = SIDE_COL[v.side % SIDE_COL.length];
    const c = st >= 2 ? [1.0, 0.3, 0.1] : st === 1 ? base.map(u => u * 0.45) : base;
    box(lines, x, y, hd, H.length_m / 2, H.width_m / 2, g + H.clearance_m, g + H.clearance_m + H.height_m, c, 0.95, 2);
    const top = g + H.clearance_m + H.height_m;
    if (v.turret) {
      const T = v.turret, rx = x + Math.cos(hd) * T.ring_x_m, ry = y + Math.sin(hd) * T.ring_x_m;
      box(lines, rx, ry, tb, T.length_m / 2, T.width_m / 2, top, top + T.height_m, c, 0.95, 2);
      const gz = top + T.height_m * 0.4, L = T.length_m / 2 + 2.6;
      lines.push(rx + Math.cos(tb) * T.length_m / 2, ry + Math.sin(tb) * T.length_m / 2, gz, 3, rx + Math.cos(tb) * L, ry + Math.sin(tb) * L, gz, 0, c[0], c[1], c[2], 1, 0, 0, 0, 0);
    }
    // hits so far, at their points (part frame: hull from its centre; turret from the ring)
    for (const h of v.hits || []) {
      if (h[0] > t) break;
      const [hx, hy, hz] = h[5];
      let ox = x, oy = y, b = hd, oz = g;
      if (h[3] === 'Turret' && v.turret) { ox = x + Math.cos(hd) * v.turret.ring_x_m; oy = y + Math.sin(hd) * v.turret.ring_x_m; b = tb; oz = top; }
      const wx = ox + Math.cos(b) * hx - Math.sin(b) * hy, wy = oy + Math.sin(b) * hx + Math.cos(b) * hy, wz = oz + hz;
      const col = h[9] ? [1, 0.15, 0.1] : [0.3, 1, 0.4];
      lines.push(wx, wy, wz - 0.15, 5, wx, wy, wz + 0.15, 0, col[0], col[1], col[2], 1, 0, 0, 0, 0);
    }
  });
}

// Inspector text of vehicle k at time t.
export function vehicleInfo(k, t) {
  const v = M.platforms[k], p = poseAt(k, t);
  const state = ['running', 'knocked out', 'burning', 'destroyed'][p ? p[4] : 0];
  const crew = v.crew.map(([role, id]) => `${role}: ${id >= 0 ? M.persons[id].name : '—'}`).join('<br>');
  const hits = (v.hits || []).filter(h => h[0] <= t).map(h => `${h[0].toFixed(0)} s ${h[2]} ${h[3]} ${h[4]} ${h[8]}/${h[7]} mm at ${h[10]} m${h[9] ? ' PERFORATED' : ''}${h[12] ? ' — ' + h[12] : ''}`).join('<br>');
  const out = v.components.filter(c => c[5] !== 'Ok').map(c => c[0]).join(', ');
  return `<b>${v.name}</b> (${v.type}) — ${state}<br>${crew}<br>parts out at the end: ${out || 'none'}<br>${hits || 'no hits yet'}`;
}

// The vehicle nearest a ground point within its hull, or -1.
export function vehicleAt(x, y, t) {
  if (!M.platforms) return -1;
  let best = -1, bd = 1e9;
  M.platforms.forEach((v, k) => { const p = poseAt(k, t); if (!p) return; const d = Math.hypot(p[0] - x, p[1] - y); if (d < v.hull.length_m * 0.6 && d < bd) { bd = d; best = k; } });
  return best;
}
