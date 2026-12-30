// Pack looks (render/SCHEMA.md "meta.look"; the export's crates/harness/src/export/look.rs): what a
// man, a vehicle, a wall or the ground looks like, said by the pack in general terms and carried in
// the replay. Read before the catalogue (render/catalogue/*.json), which stays the fallback for
// replays and packs without a look. A thing neither says how to draw is drawn as a plain neutral
// figure (grey cloth, bare head, its weapon by class) and keeps its name in the labels: never as
// another era's model.
import { COLOURS, ERAS, ERA_INFO } from './catalogue.js';

// A man nobody describes.
const NEUTRAL = { jacket: [128, 126, 120], trousers: [112, 110, 104], lower: [100, 98, 92], boots: [62, 58, 52], helmet: [120, 118, 112], helm: 'bare', kit: [96, 92, 84], pack: [104, 100, 92], skin: [176, 150, 128] };
// An era nobody describes (its biome the plain summer ground).
const NEUTRAL_ERA = { label: '?', year: 0, biome: 'summer', powder: 'smokeless', tracer: true, longLen: 1.1, bayonet: 0, carry: 'port', revet: 'earth', duck: false, neutral: true };
const COLOUR_KEYS = ['jacket', 'trousers', 'lower', 'boots', 'helmet', 'kit', 'pack', 'cross', 'cuff', 'plume', 'roll', 'skin'];
const HELMS = new Set(['bare', 'cap', 'kepi', 'shako', 'pith', 'm1', 'm35', 'stahl', 'brodie', 'adrian', 'corinthian', 'bascinet', 'kettle', 'hood', 'fur', 'pickel']);

// A look colour: a name of catalogue/colours.json or [r, g, b]; undefined if neither.
function colour(v) {
  if (Array.isArray(v) && v.length === 3 && v.every(Number.isFinite)) return v.map(c => Math.max(0, Math.min(255, c)));
  if (typeof v === 'string' && Object.hasOwn(COLOURS, v)) return COLOURS[v];
  if (v !== undefined) console.warn(`look: unknown colour ${JSON.stringify(v)}`);
  return undefined;
}

// The style keys of one look entry (army or weapon), in the viewer's uniform terms (config.js).
function styleOf(e) {
  if (!e) return {};
  const S = {};
  for (const k of COLOUR_KEYS) {
    if (k === 'pack' && e.pack === 'none') { S.noPack = true; continue; }
    const c = colour(e[k]);
    if (c) { S[k] = c; if (k === 'pack') S.noPack = false; }
  }
  if (e.helm) S.helm = HELMS.has(e.helm) ? e.helm : 'bare';
  if (e.armour) S.armour = e.armour;
  if (e.arm === 'shield') { S.shield = colour(e.shield_colour) || [148, 116, 82]; S.shieldShape = e.shield || 'round'; }
  else if (e.arm) { S.shield = null; }
  return S;
}

// The era's look: the replay's own (meta.look.era) over the catalogue's era, over the era of the
// pack's base (meta.look.bases), over the neutral era.
function eraLook(meta, era) {
  const L = meta.look?.era, cat = ERAS[era] || (meta.look?.bases || []).map(b => ERAS[b]).find(Boolean);
  const E = { ...NEUTRAL_ERA, ...(cat || {}) };
  if (cat) delete E.neutral;
  // The style can come from a later army. The title belongs to the recorded pack.
  const info = ERA_INFO[meta.pack];
  if (info && !ERAS[meta.pack] && (!meta.era || meta.era === meta.pack)) {
    E.label = info.label;
    E.year = info.year;
  }
  if (L) {
    delete E.neutral;
    if (L.label) E.label = L.label;
    if (Number.isFinite(L.year)) E.year = L.year;
    if (L.biome) E.biome = L.biome;
    if (L.powder) { E.powder = L.powder === 'none' ? 'smokeless' : L.powder; E.tracer = L.powder === 'smokeless' && L.year >= 1914; }
    if (Number.isFinite(L.long_m)) E.longLen = L.long_m;
    if (Number.isFinite(L.bayonet_m)) E.bayonet = L.bayonet_m;
    if (L.carry) E.carry = L.carry;
  }
  return E;
}

// Each person's look key and style: his army's look, then his weapon's, over `base` (his side's
// catalogue uniform, or the neutral man when the replay has a look and neither it nor the
// catalogue knows his army). Returns { key(i), S(i), W(i, kind, E) }.
function personLooks(M, styles, catMatched) {
  const LK = M.meta.look || null;
  const armyOf = i => M.units?.[M.persons[i].unit]?.army || '';
  const lk = i => LK?.army?.[armyOf(i)], wk = i => LK?.weapon?.[M.persons[i].weapon];
  return {
    key: i => `${lk(i) ? armyOf(i) : ''}|${wk(i) ? M.persons[i].weapon : ''}`,
    S: i => {
      const p = M.persons[i], a = lk(i);
      const base = !LK || catMatched[p.side] ? styles[p.side] : { ...NEUTRAL, marker: styles[p.side].marker };
      return { ...base, ...styleOf(a), ...styleOf(wk(i)) };
    },
    W: (i, E, W0) => {
      const w = wk(i), a = lk(i);
      const arm = w?.arm || a?.arm;
      const statedLength = w?.length_m ?? a?.length_m;
      if (!arm || arm === 'firearm') return Number.isFinite(statedLength) ? { ...W0, len: statedLength } : W0;
      const len = Number.isFinite(statedLength) ? statedLength : arm === 'bow' ? 1.8 : arm === 'shield' ? 1.2 : E.longLen;
      return { ...W0, kind: arm === 'none' ? 3 : 0, arm, len, bay: 0, carry: arm === 'bow' || arm === 'long' ? 'shoulder' : W0.carry };
    },
  };
}

// Vehicles: the platform's own shape / model keys, else the pack's look for its type.
function platformLook(M) {
  const P = M.meta.look?.platform; if (!P) return;
  for (const v of M.platforms || []) {
    const e = P[v.type]; if (!e) continue;
    if (!v.shape && e.shape) v.shape = e.shape;
    if (!v.look && e.model) v.look = e.model;
    if (e.paint) v.paint = colour(e.paint);
  }
}

// Walls: the pack's look for a wall's material ({shape, colour}), or null.
function wallLook(mat) {
  const e = LOOK_WALLS?.[String(mat).toLowerCase()];
  return e ? { shape: e.shape, col: colour(e.colour) } : null;
}
let LOOK_WALLS = null;
function setWallLooks(meta) { LOOK_WALLS = meta.look?.wall || null; }

export { NEUTRAL, NEUTRAL_ERA, colour, eraLook, personLooks, platformLook, setWallLooks, styleOf, wallLook };
