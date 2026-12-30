#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';
import { decodeTracks } from '../render/js/tracks.js';
import { movement, vehicleTrack } from '../render/js/trail.js';
import { runGroup, alternatives, comparisonModel, correspondingPath } from '../render/js/comparison.js';

const root = new URL('../render/examples/', import.meta.url);
const {entries} = JSON.parse(readFileSync(new URL('starter.json',root)));
const [a,b] = entries;
const [first,other] = [a,b].map(e=>JSON.parse(gunzipSync(readFileSync(new URL(e.file,root)))));
const model = {np:first.persons.length,meta:first.meta,persons:first.persons,units:first.units,ter:first.terrain};
decodeTracks(model,first);
assert.deepEqual(alternatives(model,a,entries),[b]);
assert.deepEqual(alternatives({...model,session:{}},a,entries),[]);
assert.deepEqual(alternatives({...model,pages:{}},a,entries),[]);
assert.deepEqual(alternatives(model,undefined,entries),[]);
const variant = {...b,variant:'other'};
assert.notEqual(runGroup(a),runGroup(variant));
assert.notEqual(runGroup(a),runGroup({...b,pack:{id:'war'}}));
assert.deepEqual(alternatives(model,a,[variant,{...b,pack:{...b.pack,hash:'changed'}},
  {...b,build:'new'},{...b,live:true},{...b,pages:{}},{...b,options:{...b.options,lod:false}}]),[]);
const ref = {np:other.persons.length};
decodeTracks(ref,other);
for (const id of [0,8,12,56,65]) {
  const track = comparisonModel(model,id,b,other);
  for (const end of [1,2.5,31.9,90,240,555.2,other.duration]) {
    const main = movement(model,id,end,300);
    const expected = movement(ref,id,end,300);
    assert.deepEqual(correspondingPath(main,track,300),expected);
  }
  assert.equal(correspondingPath(movement(model,id,other.duration+1,300),track,300),null);
}
for (const bad of [{meta:{...other.meta,seed:a.seed}},{terrain:{w:2,h:2}},{meta:{...other.meta,pack_hash:'bad'}},
  {persons:other.persons.map((p,i)=>i===8 ? {...p,unit:0} : p)}]) {
  assert.throws(()=>comparisonModel(model,8,b,{...other,...bad}));
}
const alt = comparisonModel(model,8,b,other);
assert.equal(alt.lossAt,116);
assert.throws(()=>comparisonModel(model,8,b,{...other,frames2:[{t:10,p:[-1,0,0,0,0,0]}]}),/person number/);
assert.throws(()=>comparisonModel(model,8,b,{...other,meta:{...other.meta,options:{...other.meta.options,seed:0}}}),/experiment/);
assert.deepEqual(alternatives(model,a,[{...b,options:{...b.options,seed:a.seed}}]),[]);
const before = movement(model,8,240,300);
console.log('test-comparison: verified independent decodes, identity, options and time coverage',
  ...[before,correspondingPath(before,alt,300)].map(p=>[p.distance,p.displacement,p.longest,p.stillAt]));

// The vehicle clock is independent of the position frames, and the
// matching ID must refer to the same vehicle, type, side and experiment.
const tanks = entries.filter(e=>e.scenario==='montcornet');
const distances = new Map([[1,764],[2,781],[3,748],[16,436],[20,231]]);
assert.deepEqual(tanks.map(e=>e.seed),[...distances.keys()]);
const readTankRun = e=>JSON.parse(gunzipSync(readFileSync(new URL(e.file,root))));
const one = readTankRun(tanks[0]);
const start = {...one,ter:one.terrain};
const tank = vehicleTrack(start,26);
assert.equal(movement(tank,0,0,300),null);
const tankPath = movement(tank,0,480,300);
assert.deepEqual([tankPath.start,tankPath.end,Math.round(tankPath.distance)],[180,480,distances.get(1)]);
assert.deepEqual(alternatives(start,tanks[0],entries),tanks.slice(1));
for (const entry of tanks.slice(1)) {
  const replay = readTankRun(entry);
  const other = comparisonModel(start,26,entry,replay,true);
  assert.equal(other.lossAt,entry.seed===16 ? 373 : undefined);
  assert.equal(Math.round(correspondingPath(tankPath,other,300).distance),distances.get(entry.seed));
  assert.deepEqual(correspondingPath(tankPath,other,300),movement(vehicleTrack(replay,26),0,480,300));
}
const two = readTankRun(tanks[1]);
for (const bad of [{name:'Another tank'},{side:1},{type:'Another model'},{class:'gun'},{target:true}]) {
  const platforms=two.platforms.map((v,i)=>i===26 ? {...v,...bad} : v);
  assert.throws(()=>comparisonModel(start,26,tanks[1],{...two,platforms},true),/vehicle differs/);
}
assert.throws(()=>comparisonModel(start,26,tanks[1],{...two,ptrack:[]},true),/No vehicle/);
assert.throws(()=>comparisonModel(start,26,tanks[1],{...two,ptrack:[two.ptrack[0].slice(0,-1)]},true),/vehicle sample/);
assert.throws(()=>comparisonModel(start,26,tanks[1],{...two,ptrack:[two.ptrack[1],two.ptrack[0]]},true),/vehicle sample/);
console.log('test-comparison: vehicle tracks, identity, clocks and damaged records passed');
