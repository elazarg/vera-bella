// Weather and changing light (docs/23 §3: `[weather]`, `[light_change]`).
//
// Read from the replay's meta if the exporter writes them (render/SCHEMA.md `meta.light`; the
// change and the weather are not exported yet, so this waits on them):
//   meta.light.change = {from, to, from_s, to_s}: ambient level, log-linear between (rb-core
//     `LightChange::at`); the scene's sun, sky light and background follow it frame by frame, on
//     the same dusk law as scene.js buildScene (day at 0.5 and above).
//   meta.weather = {rain_mm_h, ground}: rain drawn as falling streaks round the middle of the
//     view, as many as the rate says (a drizzle sparse, 6 mm/h steady), slanted by the wind.
import { preferences } from './preferences.js';
import { BIO, M, set } from './state.js';
import { BIOMES } from './catalogue.js';
import { clamp, h2 } from './math.js';
import { cam, unproject } from './camera.js';
import { groundZ } from './scene.js';

// Light the eye adapts to. The replay's ambient level `a` (a fraction of daylight: dark night
// 0.04, full moon 0.125, day 1; meta.light) is drawn two ways:
//   - as lit (L): the dimming scene.js always used, k = clamp(2a, 0.12, 1): a moonlit field nearly
//     black, which is how the light is, not how a man who has been out in it for an hour sees it;
//   - as the eye adapts (the default): the same tint (blue night, grey dawn) with its brightness
//     raised on a log scale of a, from ADAPT_NIGHT of the day's at the night grade (0.04) to the
//     day's at 0.5 (scotopic vision spans the 0.001-0.2 lux of starlight to moonlight in a few
//     steps of perceived brightness, not a hundredfold; the eye's own adaptation, not a number of
//     the simulation). Day (a >= 0.5, or no meta.light) is never touched: pixel for pixel as before.
// The simulated light is the export's and is not changed.
const ADAPT_NIGHT = 0.66, ADAPT_LOW = 0.04, ADAPT_HIGH = 0.5;
const LIT = { asLit: preferences.getItem('rb.asLit') === '1' };
const lum = c => 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
// Diffuse skylight and snow bounce dominate a hazy winter morning. Keep
// enough directional light for relief, people and their contact shadows.
export function daylight(biome) {
  return biome.snow ? { ...biome, amb: [.66,.69,.75], sun: [.65,.61,.55] } : biome;
}
// Sun, sky and background colours for ambient a < 0.5 over the day biome `day`.
function nightLight(a, day) {
  const k = clamp(a * 2, 0.12, 1);
  const sun = [0.55 * k + 0.1, 0.6 * k + 0.12, 0.75 * k + 0.2], amb = [0.13 + 0.3 * k, 0.15 + 0.3 * k, 0.24 + 0.26 * k], bg = day.bg.map(v => v * 0.6);
  if (LIT.asLit) return { sun, amb, bg };
  const u = clamp(Math.log(Math.max(a, 1e-4) / ADAPT_LOW) / Math.log(ADAPT_HIGH / ADAPT_LOW), 0, 1), f = ADAPT_NIGHT + (1 - ADAPT_NIGHT) * u;
  // the tint kept, a little less saturated as it brightens (a bright saturated blue reads as a filter, not as night)
  const tint = (c, ref) => { const l = lum(c), g = f * lum(ref) / l; return c.map(v => (l + (v - l) * 0.75) * g); };
  return { sun: tint(sun, day.sun), amb: tint(amb, day.amb), bg: day.bg.map(v => v * (0.6 + 0.4 * f)) };
}
function toggleAsLit() {
  LIT.asLit = !LIT.asLit; preferences.setItem('rb.asLit', LIT.asLit ? '1' : '0');
  return LIT.asLit ? 'Light as lit: the simulated level, as a camera would record it' : 'Light as the eye adapts (the tint says night, dawn or dusk)';
}
let dayOf = null, dayKey = null;
function ambientAt(ch, t) {
  if (t <= ch.from_s) return ch.from;
  if (t >= ch.to_s || ch.to_s <= ch.from_s) return ch.to;
  const u = (t - ch.from_s) / (ch.to_s - ch.from_s), a = Math.log(Math.max(1e-4, ch.from)), b = Math.log(Math.max(1e-4, ch.to));
  return Math.exp(a + (b - a) * u);
}
// Per frame, before drawing: set BIO's sun, sky and background for the light at t (a changing light,
// or a fixed one under 0.5, so the L key takes effect at once).
function lightFrame(t) {
  const L = M?.meta?.light, ch = L?.change; if (!ch && !(L?.ambient < 0.5)) return;
  if (dayKey !== M) { // the daylight biome this scene was built from (scene.js may have dimmed it)
    const base = String(BIO.label || '').replace(/ · (night|dusk)$/, '');
    dayOf = daylight(Object.values(BIOMES).find(b => b.label === base) || BIOMES.summer); dayKey = M;
    set({ BIO: { ...BIO } }); // a copy: never change the catalogue's own biome
  }
  const a = ch ? ambientAt(ch, t) : L.ambient, d = dayOf;
  if (a >= 0.5) { BIO.sun = d.sun; BIO.amb = d.amb; BIO.bg = d.bg; return; }
  const n = nightLight(a, d); BIO.sun = n.sun; BIO.amb = n.amb; BIO.bg = n.bg;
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

export { LIT, lightFrame, nightLight, rainFrame, toggleAsLit };
