// Weather and changing light (docs/23 §3: `[weather]`, `[light_change]`).
//
// Read from the replay's meta if the exporter writes them (render/SCHEMA.md `meta.light`; the
// change and the weather are not exported yet, so this waits on them):
//   meta.light.change = {from, to, from_s, to_s}: ambient level, log-linear between (rb-core
//     `LightChange::at`); the scene's sun, sky light and background follow it frame by frame, on
//     the same dusk law as scene.js buildScene (day at 0.5 and above).
//   meta.weather = {rain_mm_h, ground}: rain drawn as falling streaks round the middle of the
//     view, as many as the rate says (a drizzle sparse, 6 mm/h steady), slanted by the wind.
import { BIO, M, set } from './state.js';
import { BIOMES } from './catalogue.js';
import { clamp, h2 } from './math.js';
import { cam, unproject } from './camera.js';
import { groundZ } from './scene.js';

let dayOf = null, dayKey = null;
function ambientAt(ch, t) {
  if (t <= ch.from_s) return ch.from;
  if (t >= ch.to_s || ch.to_s <= ch.from_s) return ch.to;
  const u = (t - ch.from_s) / (ch.to_s - ch.from_s), a = Math.log(Math.max(1e-4, ch.from)), b = Math.log(Math.max(1e-4, ch.to));
  return Math.exp(a + (b - a) * u);
}
// Per frame, before drawing: set BIO's sun, sky and background for the light at t.
function lightFrame(t) {
  const ch = M?.meta?.light?.change; if (!ch) return;
  if (dayKey !== M) { // the daylight biome this scene was built from (scene.js may have dimmed it)
    const base = String(BIO.label || '').replace(/ · (night|dusk)$/, '');
    dayOf = Object.values(BIOMES).find(b => b.label === base) || BIOMES.summer; dayKey = M;
    set({ BIO: { ...BIO } }); // a copy: never change the catalogue's own biome
  }
  const a = ambientAt(ch, t), k = clamp(a * 2, 0.12, 1), d = dayOf;
  if (a >= 0.5) { BIO.sun = d.sun; BIO.amb = d.amb; BIO.bg = d.bg; return; }
  BIO.sun = [0.55 * k + 0.1, 0.6 * k + 0.12, 0.75 * k + 0.2]; BIO.amb = [0.13 + 0.3 * k, 0.15 + 0.3 * k, 0.24 + 0.26 * k]; BIO.bg = d.bg.map(v => v * 0.6);
}

// Rain streaks into C.lines round the middle of the view.
function rainFrame(C) {
  const r = M?.meta?.weather?.rain_mm_h; if (!(r > 0)) return;
  const { lines, t } = C, [cx, cy] = unproject(cam.W / 2, cam.H / 2), wind = M.meta.wind || [0, 0];
  const span = Math.min(400, 1.2 * Math.max(cam.W, cam.H) / cam.zoom), n = Math.round(clamp(140 * Math.sqrt(r), 60, 700));
  const pxm = cam.zoom, len = 1.6, fall = 7, top = Math.max(8, 0.25 * span), w = clamp(0.012 * pxm, 0.5, 1.1), a = clamp(0.18 + 0.05 * r, 0.2, 0.45);
  const vx = wind[0] * 0.6, vy = wind[1] * 0.6, gz = groundZ(cx, cy);
  for (let j = 0; j < n; j++) {
    const u = h2(j, 11), v = h2(j, 29), ph = ((t * fall / top + h2(j, 47)) % 1 + 1) % 1, z = top * (1 - ph), zw = gz + z;
    const x = cx + (u - 0.5) * span + vx * z / fall, y = cy + (v - 0.5) * span + vy * z / fall;
    lines.push(x, y, zw, w, x - vx * len / fall, y - vy * len / fall, zw + len, 1, 0.78, 0.82, 0.88, a, 0, 0, 0, 0);
  }
}

export { lightFrame, rainFrame };
