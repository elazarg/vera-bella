// A comparison is a second recorded run of the same experiment. A matching
// scenario name alone says nothing about the pack, variant or observation window.
import { checkRecording, checkSamples } from './recording.js';
import { decodeTracks } from './tracks.js';
import { movement, vehicleTrack } from './trail.js';

export const runGroup = e => JSON.stringify([e.pack?.id, e.scenario, e.variant || '']);

function inputs(options) {
  if (!options) return null;
  const {seed, ...rest} = options;
  return JSON.stringify(rest, (_,v) => v && typeof v === 'object' && !Array.isArray(v)
    ? Object.fromEntries(Object.keys(v).sort().map(k=>[k,v[k]])) : v);
}

function matches(meta, entry) {
  return entry && !entry.live && !entry.sim && !entry.pages && meta.build &&
    meta.build === entry.build && meta.pack === entry.pack?.id && meta.pack_hash &&
    meta.pack_hash === entry.pack.hash && meta.scenario === entry.scenario &&
    meta.options && meta.seed === meta.options.seed && entry.seed === entry.options?.seed &&
    inputs(meta.options) === inputs(entry.options);
}

export function alternatives(model, entry, entries) {
  if (model.session || model.pages || !matches(model.meta,entry) || entry.seed !== model.meta.seed) return [];
  return entries.filter(e=>Number.isSafeInteger(e.seed) && e.seed !== entry.seed &&
    runGroup(e) === runGroup(entry) && matches(model.meta,e)).sort((a,b)=>a.seed-b.seed);
}

// Retain only the selected track. A second full set of dense position,
// perception and event arrays can cost as much memory as the active scene.
export function comparisonModel(model, id, entry, doc, vehicle=false) {
  checkRecording(doc);
  const meta = doc.meta;
  if (!meta || !matches(meta,entry) || !matches(model.meta,entry) || meta.seed !== entry.seed ||
      entry.duration_s !== doc.duration || (!vehicle && !Array.isArray(doc.frames2))) {
    throw Error('The recording does not match this experiment.');
  }
  if (model.ter.w !== doc.terrain?.w || model.ter.h !== doc.terrain?.h ||
      JSON.stringify(model.meta.objective) !== JSON.stringify(meta.objective) ||
      JSON.stringify(model.meta.sides) !== JSON.stringify(meta.sides)) {
    throw Error('The maps have different coordinates.');
  }
  if (vehicle) {
    const a = model.platforms?.[id], b = doc.platforms?.[id];
    if (!a || !b || a.name !== b.name || a.side !== b.side || a.type !== b.type ||
        a.class !== b.class || !!a.target !== !!b.target) {
      throw Error('The vehicle differs between these runs.');
    }
    const track = vehicleTrack(doc,id);
    if (!track) throw Error('No vehicle positions in this run.');
    return {...track, seed:meta.seed, duration:doc.duration, lossAt:b.loss?.t};
  }
  const a = model.persons[id], b = doc.persons[id];
  if (!a || !b || a.name !== b.name || a.side !== b.side || a.unit !== b.unit ||
      model.units[a.unit]?.name !== doc.units?.[b.unit]?.name ||
      a.billet !== (b.billet || '')) {
    throw Error('The person or unit differs between these runs.');
  }
  // Validate the source before filtering. A malformed row can otherwise
  // turn into an apparently stationary track for the requested person.
  checkSamples(doc.frames2,doc.persons.length,false,1);
  const frames2 = doc.frames2.map(({t,p})=>{
    for (let k=0; k<p.length; k+=6) {
      if (p[k] === id) return {t,p:[0,...p.slice(k+1,k+6)]};
    }
    return {t,p:[]};
  });
  const lossAt = doc.events2?.find(e=>e[1]==='died' && e[2]===id)?.[0];
  const result = {np:1,seed:meta.seed,duration:doc.duration,lossAt};
  decodeTracks(result,{frames2,meta});
  return result;
}

// Do not imply movement or a long stop after the other run has ended.
// Different arrivals can also truncate the left edge of the interval.
export function correspondingPath(primary, other, seconds) {
  if (!primary || !other || primary.end > other.duration) return null;
  const path = movement(other,0,primary.end,seconds);
  return path && primary.start === path.start && primary.end === path.end ? path : null;
}
