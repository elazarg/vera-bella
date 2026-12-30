#!/usr/bin/env node
// node tools/test-winter-road.mjs
import assert from 'node:assert/strict';
import {winterRoad} from '../render/js/winter-road.js';

const edge={ax:0,ay:12,bx:40,by:12,mat:'Earth',hgt:.45,th:1};
const short={...edge,bx:2};
const hedge={...edge,mat:'Hedge'};
const terrain={nx:41,ny:41,cell:1,walls:[edge,short,hedge]};
const copy=structuredClone(terrain);
assert.equal(winterRoad('other',terrain),null);
assert.equal(winterRoad('lanzerath',{...terrain,walls:[short,hedge]}),null);
const track=winterRoad('lanzerath',terrain);
assert.deepEqual(track.ditch,[edge]);
assert.deepEqual(terrain,copy); // no change to wall or collision data
const east=winterRoad('lanzerath-real',{...terrain,walls:[{...edge,ax:12,bx:12,ay:0,by:40}]});
for (let i=1;i<40;i++) {
  const d=track.offset[8*41+i];
  assert.ok(Math.abs(d-.35)<1e-6);
  assert.equal(east.offset[41*i+16],d);
  assert.equal(track.coverage(i,8,d,0),1);
  assert.equal(track.coverage(i,20,track.offset[20*41+i],0),0);
}
assert.equal(east.coverage(16,0,0,0),0);
assert.equal(east.coverage(16,40,0,0),0);
assert.equal(east.coverage(16,20,0,0),1);
assert.ok(east.coverage(16,20,0,1)<.5);
console.log('ok   winter road aligns with both ditch courses, fades at the survey ends and preserves the walls');

// The village version continues the main road below the ditch, with
// branches at the locations of the scenario's road and track strips.
const fromVillage={...edge,ax:499.1,ay:96.3,bx:444.1,by:156.3};
const fields={nx:191,ny:181,cell:4,walls:[fromVillage]};
const farms=winterRoad('lanzerath-farms',fields);
assert.deepEqual(farms.ditch,[fromVillage]);
for (const [x,y] of [[591,0],[422,81],[440,47],[600,63],[403,50]]) {
  assert.ok(farms.coverage(x,y,0,0)>.79);
  assert.ok(Math.abs(farms.offset[Math.round(y/4)*fields.nx+Math.round(x/4)])<=3.5);
}
for (const [x,y] of [[421,70],[444,60],[375,33],[635,72],[578,76]]) {
  // Even on a change of sign between two distance samples.
  assert.equal(farms.coverage(x,y,0,0),0);
}
console.log('Village lanes stay inside the authored strips.');
