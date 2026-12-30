#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';
import { personAt, sampleAt } from '../render/js/query.js';
import { checkRecording } from '../render/js/recording.js';
import { indexImpacts, impactsAt, latestImpacts, lossAt, lossRule, platformStateAt, seatsAtLoss, conditionChanges } from '../render/js/impacts.js';

const d = JSON.parse(gunzipSync(readFileSync(new URL('../render/examples/recordings/montcornet-s1.json.gz',import.meta.url))));
const events = d.events2.map(([t,kind,a,b,text])=>({t,kind,a,b,text}));
const id = d.platforms.findIndex(v=>v.name==='1re Cie 7');
// Exercise the legacy fallback even when the library is refreshed by
// a binary that also exports typed later_hits and knockout records.
const {later_hits,loss:recordedLoss,...v} = d.platforms[id];
assert.equal(v.hits.length,200);
const observed = indexImpacts([v],events)[0];
assert.deepEqual(impactsAt(observed,d.duration),{count:237,perforated:0,late:37,uncertain:false});
assert.equal(impactsAt(observed,observed.later[0][0]).count>200,true);
assert.equal(impactsAt(observed,observed.later[0][0]-.01).late,0);
assert.equal(impactsAt(observed,0).count,0);
const changed = structuredClone(v);
changed.hits[0][1]++;
for (const rows of [[v,v],[changed]]) {
  const log = indexImpacts(rows,events)[0];
  assert.deepEqual(impactsAt(log,d.duration),{count:200,perforated:0,late:0,uncertain:true});
  assert.equal(impactsAt(log,0).uncertain,false);
}
const later = [[2300,0,'a',false,20],...Array(15).fill([2301,1,'b',true,25])];
const full = {...v,later_hits:later};
const [history,second] = indexImpacts([full,v],events);
assert.equal(second.uncertain,true);
assert.deepEqual(impactsAt(history,2300),{count:201,perforated:0,late:1,uncertain:false});
assert.deepEqual(impactsAt(history,2301),{count:216,perforated:15,late:16,uncertain:false});
assert.equal(latestImpacts(history,16).earlier,2300);
assert.equal(latestImpacts(history,16).rows.length,15);
assert.deepEqual(latestImpacts(history,0).rows,[]);
const doc = {persons:d.persons,platforms:[full],meta:d.meta};
checkRecording(doc);
for (const row of [[0,1,'b',true,25],[2500,-1,'b',true,25],[2500,0,'b',null,25],[2500,0,'b',true,-1]]) {
  assert.throws(()=>checkRecording({...doc,platforms:[{...v,later_hits:[row]}]}),/later impact/);
}
const loss = {t:485.5,rule:'no_able_crew',perforations:0,crew:[[158,'unconscious'],null]};
const lost = {...v,loss};
checkRecording({...doc,duration:2400,platforms:[lost]});
assert.equal(lossAt(lost,485.4),null);
assert.equal(lossAt(v,485.5),null);
assert.equal(lossRule(lossAt(lost,485.5)),'No able crew aboard');
assert.equal(platformStateAt(lost,485.4,0),0);
assert.equal(platformStateAt(lost,485.5,0),1);
assert.equal(platformStateAt(lost,486,2),2);
assert.equal(platformStateAt(lost,500,3),3);
for (const [rule,state] of [['burning',2],['destroyed',3],['gun_disabled',1],['target_perforated',1]]) {
  assert.equal(platformStateAt({loss:{...loss,rule}},485.5,0),state);
}
for (const bad of [{t:-1},{t:Infinity},{t:2501},{crew:[null]},{crew:[[1,2],null]},
                   {crew:[[-1,'dead'],null]},{rule:[]},{perforations:2.5}]) {
  assert.throws(()=>checkRecording({...doc,duration:2400,platforms:[{...v,loss:{...loss,...bad}}]}),/knockout/);
}
const before = {t:480,crew:[158,159]}, after = {t:486,crew:[158,-1]}, laterExit = {t:490,crew:[-1,-1]};
const rows = [before,after,laterExit];
seatsAtLoss(rows,loss);
assert.deepEqual(rows,[before,{...after,t:485.5},after,laterExit]);
const between = [before,laterExit];
seatsAtLoss(between,loss);
assert.deepEqual(between,[before,{...after,t:485.5},{...before,t:486},laterExit]);
const known = [before,after];
seatsAtLoss(known,{...loss,t:487.5});
assert.deepEqual(known,[before,after]);
const samples = [0,0,0];
const model = {np:1, ns:3, T:[1262,1263,1264],X:samples,Y:samples,FA:samples,K:[4,8,4],A:samples,D:samples};
const status = t => personAt(model,0,...sampleAt(model,t),{}).status;
assert.equal(status(1262.1),1);
model.conditionChanges = conditionChanges([{loss:{t:1262.1,crew:[null,[0,'cannot_walk']]}}]);
assert.equal(status(1262.09),1);
assert.equal(status(1262.1),2);
assert.equal(status(1263),2);
assert.equal(status(1264),1);
assert.equal(status(1262.08),1);
assert.equal(conditionChanges([{loss:{t:10,crew:[null,[0,'able']]}}]),undefined);
console.log('test-impacts: complete totals, simultaneous hits, partial records and exact knockout times passed');
