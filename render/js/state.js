// Shared mutable state of the viewer, in one place.
//
// Other modules read these as live bindings (`import { M, tNow } from './state.js'` always sees the
// current value). An importer cannot assign an imported binding, so writes go through
// `set({ name: value, ... })`, which names what changes. Objects (Selection) are mutated in place.
import { BIOMES } from './catalogue.js';

// The replay being shown: decoded Model, its terrain, biome palette, GL scene, era look.
let M = null, TER = null, BIO = BIOMES.summer, SCENE = null, LOOK = null;
// Playback.
let tNow = 0, playing = false, speed = 4, showMarkers = true;
// Selected and hovered person (-1: none). The hook for a future command layer.
const Selection = { id: -1, hover: -1, veh: -1, vhover: -1 }; // veh, vhover: vehicle index (render/js/vehicles.js)
// Camera depth range (set per scene from the terrain size).
let depthRange = 4000;
// Drag or pinch on the map in progress (input).
let drag = null;
// Serial of the latest replay load; an older load that finishes late is dropped.
let loadToken = 0;
// Scenario name -> biome, from the gallery manifest's entries (filled by browser.js setupGallery).
const manifestBiome = new Map();

const W = {
  M: v => { M = v; }, TER: v => { TER = v; }, BIO: v => { BIO = v; }, SCENE: v => { SCENE = v; }, LOOK: v => { LOOK = v; },
  tNow: v => { tNow = v; }, playing: v => { playing = v; }, speed: v => { speed = v; }, showMarkers: v => { showMarkers = v; },
  depthRange: v => { depthRange = v; }, drag: v => { drag = v; }, loadToken: v => { loadToken = v; },
};
// Assign shared state: set({ tNow: 0, playing: false }). Keys are applied in order.
function set(o) { for (const k in o) { if (!W[k]) throw new Error(`unknown state ${k}`); W[k](o[k]); } }

export { BIO, LOOK, M, SCENE, Selection, TER, depthRange, drag, loadToken, manifestBiome, playing, showMarkers, speed, tNow, set };
