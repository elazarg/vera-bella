#!/usr/bin/env node
import assert from 'node:assert/strict';
import { conditionChanges } from "../render/js/impacts.js";
import { personCategories, forceTally } from "../render/js/query.js";
import { checkRecording, prisonerEvents } from '../render/js/recording.js';

const persons = [{side:1,name:'Trooper'},{side:0,name:'Ensign'},{side:0,name:'Private'}];
const events2 = [[0,'note',-1,-1,'opening'],[5,'surrender',1,0,'Ensign gives himself up'],
                 [5,'surrender',2,-1,'Private gives himself up']];
const prisoners = [{t:5,person:1,captor:0},{t:5.002,person:2,captor:null}];
const d = { persons, duration:8, events2, prisoners };
function decoded(d) {
  checkRecording(d);
  const model = {persons, events:d.events2.map(([t,kind,a,b,text])=>({t,kind,a,b,text}))};
  const rows = prisonerEvents(model,d);
  return { rows, events:model.events };
}
const {rows, events} = decoded(d);
assert.equal(rows.size,2);
assert.deepEqual(rows.get(1), {t:5,captor:0,text:'Ensign taken prisoner by Trooper'});
assert.deepEqual(rows.get(2), {t:5.002,captor:null,text:'Private surrenders'});
assert.equal(events[0].text, 'opening');
assert.equal(events[2].t,5.002);
const old = decoded({ persons, events2:events2.map(e=>e.map((v,i)=>i===3?-1:v)) });
assert.equal(old.rows.get(1).captor, undefined);
assert.equal(old.events[1].text,'Ensign becomes a prisoner');
assert.equal(old.events[2].text,'Private becomes a prisoner');
assert.equal(d.events2[1][4], 'Ensign gives himself up');
for (const bad of [[], prisoners.slice().reverse(), [prisoners[0]], null,
  ...[{t:NaN},{t:5.01},{person:2},{captor:1},{captor:-1},{captor:5},{captor:undefined}]
    .map(x=>[{...prisoners[0],...x},prisoners[1]])]) {
  assert.throws(()=>decoded({...d,prisoners:bad}),/prisoner/);
}
console.log('test-prisoners: surrender, capture, missing provenance, simultaneous and malformed records passed');

// Rewind between samples. An event should not have to wait for the next
// posture key. A later death leaves the prisoner history, not a second
// person in the count. Off-map members have no recorded position yet.
const blank = new Array(9).fill(0);
const model = {
  np:3, ns:3, T:[0,5,10], X:[1,2,NaN, 1,2,NaN, 1,2,12], Y:blank, FA:blank, A:blank, D:blank,
  K:[0,4,0, 0,8+(1<<17),0, 0,12+(1<<17),0],
  sideNames:['A','B','C'], persons:[{side:2},{side:1},{side:1}],
  prisoners:new Map([[1,{t:2,captor:0}]]),
  conditionChanges:conditionChanges([],[
    {kind:'surrender',a:1,t:2},{kind:'died',a:1,t:6},{kind:'hit',a:0,t:1}]),
};
const counts=t=>{
  const sides=forceTally(model,t);
  for(const r of sides)assert.equal(r.total,r.active+r.down+r.captive+r.dead+r.unseen);
  assert.equal(sides[2].active,1);
  const {active,wounded,captive,dead,unseen}=sides[1];
  return [active,wounded,captive,dead,unseen];
};
assert.deepEqual(counts(1.9), [1,1,0,0,1]);
assert.deepEqual(counts(2),   [0,0,1,0,1]);
assert.deepEqual(counts(5.9), [0,0,1,0,1]);
assert.deepEqual(counts(6),   [0,0,0,1,1]);
assert.deepEqual(counts(10),  [1,0,0,1,0]);
assert.deepEqual(counts(1.9), [1,1,0,0,1]);
model.conditionChanges=conditionChanges([],[{kind:'down',a:0,t:1}]);
assert.equal(forceTally(model,1)[2].down,1);
assert.equal(forceTally(model,5)[2].down,0);
console.log('test-prisoners: delayed arrivals, recoveries, later deaths and rewinding passed');

// The side count and its roster filter share this partition. Wounds
// and nerve can overlap while the person is still in action.
function categories(id, t, patch) {
  const keys=[];
  personCategories(model, id, t, {x:2,y:3,status:1,nerve:4,...patch},k=>keys.push(k));
  return keys;
}
assert.deepEqual(categories(1,1),['active','wounded','pinned','fallingBack']);
assert.deepEqual(categories(1,2),['captive']);
assert.deepEqual(categories(1,2,{status:3}),['dead']);
assert.deepEqual(categories(2,2,{ooa:1}),['down']);
assert.deepEqual(categories(2,2,{nerve:2,status:0}),['active','pinned']);
assert.deepEqual(categories(2,2,{nerve:3,status:0}),['active','pinned','routed']);
assert.deepEqual(categories(2,2,{x:NaN}),['unseen']);
