// Config: side markers and fallback uniforms (SIDES), era detection, side uniforms, tunables.
// Era looks, uniforms and biome palettes are data: render/catalogue/*.json (catalogue.js).
import { ERAS, UNIFORMS } from './catalogue.js';

// Side markers (HUD, rings, minimap) by side index, and the fallback uniform when no era style matches.
const SIDES = [
  { name: 'US', marker: [155, 191, 114], jacket: [112, 104, 70], trousers: [92, 86, 60], helmet: [80, 84, 56], kit: [156, 140, 100], boots: [84, 60, 40], helm: 'm1' },
  { name: 'German', marker: [208, 138, 100], jacket: [94, 100, 90], trousers: [82, 86, 80], helmet: [74, 80, 76], kit: [52, 44, 36], boots: [36, 32, 30], helm: 'm35' },
  { name: 'Side 3', marker: [120, 170, 214], jacket: [96, 96, 100], trousers: [80, 80, 84], helmet: [70, 72, 76], kit: [120, 110, 90], boots: [40, 36, 32], helm: 'cap' },
  { name: 'Side 4', marker: [214, 196, 110], jacket: [110, 96, 80], trousers: [90, 80, 68], helmet: [80, 72, 60], kit: [120, 110, 90], boots: [40, 36, 32], helm: 'cap' },
];
// Era of a replay: an explicit era, else the pack id, else the weapons carried.
function detectEra(meta, persons) {
  const tag = String(meta.era || meta.pack || '').toLowerCase();
  if (Object.hasOwn(ERAS, tag)) return tag;
  const yr = +(/(1[0-9]\d\d)/.exec(tag) || [0, 0])[1];
  if (/napol|musket|line|flint/.test(tag) || (yr && yr < 1870)) return 'napoleonic';
  if (/ww1|great.?war|trench|raid/.test(tag) || (yr >= 1900 && yr < 1930)) return '1916';
  if (yr >= 1930) return '1944';
  const w = persons.map(p => p.weapon + ' ' + p.wclass).join(' ').toLowerCase();
  if (/musket|brown bess|charleville|flintlock|fusil|baker/.test(w)) return 'napoleonic';
  if (/lee.?enfield|smle|lewis|mills|gew(ehr)? ?98|mg ?08|lebel|chauchat|vickers/.test(w)) return '1916';
  return '1944';
}
// Uniform of each side for the era (by side name, else by index among the era's styles).
function sideStyles(era, names, n) {
  const eraStyles = UNIFORMS.filter(u => u[0] === era);
  return Array.from({ length: n }, (_, s) => {
    const nm = names[s] || SIDES[s % SIDES.length].name;
    const hit = eraStyles.find(u => u[1].test(nm)) || eraStyles[s % Math.max(1, eraStyles.length)];
    const base = SIDES[s % SIDES.length];
    return { ...base, ...(hit ? hit[2] : {}), marker: base.marker };
  });
}
const TUNE = {
  pitch: 40 * Math.PI / 180, // camera elevation
  zEx: 1.6,                   // vertical exaggeration of ground relief (positions)
  shadeEx: 2.5,               // extra exaggeration for shading normals only
  // Figures are drawn at true size by default, so spacing between men reads honestly (a man 5 m
  // from his neighbour is ~3 body heights away). 'Readable' mode (T, or ?scale=big) scales them up
  // to stay at least minFigurePx tall, up to maxFigureScale x, which makes formations look packed.
  trueScale: (new URLSearchParams(location.search).get('scale') || localStorage.getItem('rb.scale') || 'true') !== 'big',
  minFigurePx: 15,
  maxFigureScale: 5,
  bulletV: 760,               // m/s, for tracer travel (decoration only)
  fig3dPx: +(new URLSearchParams(location.search).get('fig3d') ?? 14), // men at least this many px tall are drawn as 3D figures (0: always, 9999: never)
  fig3dMax: +(new URLSearchParams(location.search).get('fig3dmax') ?? 400), // at most about this many 3D figures: those nearest the middle of the view, the rest sprites
  figShadowMax: 200, // with more 3D figures than this they do not cast into the shadow map (blob shadows instead)
  shadowMaxM: 260,            // sun shadow map on while the ground in view fits a circle this wide (radius, m)
  hillshade: new URLSearchParams(location.search).get('hillshade') !== '0', // relief shaded from the sun at overview zoom (below 0.6 px a metre)
  contours: (new URLSearchParams(location.search).get('contours') ?? localStorage.getItem('rb.contours')) === '1', // contour lines every 10 m (C)
};

export { SIDES, TUNE, detectEra, sideStyles };
