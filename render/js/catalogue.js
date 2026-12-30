// Presentation data, loaded from render/catalogue/*.json (no code changes for a new era, uniform,
// biome or scenario). Fetched once at start-up, relative to this file, so the page works from
// any static host.
//
// catalogue/eras.json
//   eras: era id -> look. The era comes from the replay (meta.era, else the era pack id meta.pack,
//     else a guess from the weapon names; config.js detectEra) and sets the default biome, how
//     firing looks (powder 'smokeless' with tracer, or 'black'), long-arm length longLen (m),
//     bayonet length (m), how arms are carried on the march (carry 'port' | 'shoulder'), how dug
//     positions are revetted (revet 'earth' | 'sandbag'), duck (men crouch in trenches). `year`
//     orders eras for pack ids that are just a year. `biomeAliases` can map an older replay's
//     biome name to the era's current palette. `browser`: the replay browser's era filter
//     (label, long name, year for ordering), keyed by the manifest's pack id.
//   uniforms: by era and side name, first match wins. `side` is a case-insensitive regular
//     expression on the side's name; colours sRGB 0-255. Keys: jacket, trousers, lower (shins:
//     puttees, gaiters, leggings, boots), boots, helmet (headgear colour), helm (shape: m1 m35
//     stahl brodie adrian shako cap), kit (belt, pouches), pack, cross (crossbelts), cuff
//     (facings), plume, roll (blanket roll on the pack), skin. Missing keys fall back to SIDES
//     (config.js).
// catalogue/biomes.json
//   biome id -> ground, foliage and light palette (sRGB 0-255; sun/amb linear multipliers, sunEl
//   degrees). The biome is the replay's meta.biome, else the scenario's, else the era's, else summer.
//   Optional `rock` mixes exposed stone into the ground texture.
// catalogue/colours.json
//   The named cloth and paint colours a pack's look may use (render/SCHEMA.md meta.look; the same
//   list as crates/harness/src/export/look.rs COLOURS): name -> sRGB 0-255.
// catalogue/scenarios.json
//   Fallback presentation for gallery manifests that predate the per-entry presentation fields
//   (title, subtitle, section, group, biome); the manifest's own fields win (browser.js).
//   sections: the scenario sections (id, label, blurb); the replay browser no longer shows them as
//   such but sorts them onto its own shelves (browser.js SHELVES). kinds: the manifest's
//   older `kind` label -> section. scenarios: name -> { section, group (sub-heading, '' none),
//   title, subtitle (place/date line), biome? }.
const load = name => fetch(new URL(`../catalogue/${name}.json`, import.meta.url)).then(r => {
  if (!r.ok) throw new Error(`catalogue/${name}.json: HTTP ${r.status}`);
  return r.json();
});
let eras, biomes, scen, colours, land;
try {
  [eras, biomes, scen, colours, land] = await Promise.all([load('eras'), load('biomes'), load('scenarios'), load('colours'), load('land').catch(() => ({rings:[]}))]);
} catch (err) {
  document.getElementById('lmsg').textContent = `Could not load the viewer catalogue (${err.message}).`;
  throw err;
}

const BIOMES = biomes;
const COLOURS = Object.fromEntries(Object.entries(colours).filter(([k]) => k !== '_'));
const ERAS = Object.fromEntries(Object.entries(eras.eras).map(([k, { browser, ...look }]) => [k, look]));
const UNIFORMS = eras.uniforms.map(({ era, side, ...look }) => [era, new RegExp(side, 'i'), look]);
// Replay browser: era filter labels by pack id.
const ERA_INFO = { ...eras.browser,
  ...Object.fromEntries(Object.entries(eras.eras).filter(([, e]) => e.browser).map(([k, e]) => [k, e.browser])),
};
const SECTIONS = scen.sections.map(s => [s.id, s.label, s.blurb]);
const KIND_SEC = scen.kinds;
const CAT = scen.scenarios;
// Scenario name -> biome. Unknown scenarios use their era's biome (ERAS), else 'summer'.
const SCENARIO_BIOME = Object.fromEntries(Object.entries(CAT).filter(([, c]) => c.biome).map(([k, c]) => [k, c.biome]));

export { land, BIOMES, CAT, COLOURS, ERAS, ERA_INFO, KIND_SEC, SCENARIO_BIOME, SECTIONS, UNIFORMS };
