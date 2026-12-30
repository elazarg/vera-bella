#!/usr/bin/env node
// node tools/test-relief.mjs
import assert from 'node:assert/strict';
import { decodeRelief, dutyAt } from '../render/js/relief.js';
import { simulation, runURL, dutyPolicy } from '../render/js/simulation.js';

const people=[{},{},{},{}];
const events=[
  [0,'watch',0,-1,-1,-1,0,'On duty'],
  [2,'request',2,3,0,1,24,'A runner leaves'],
  [5,'accepted',0,2,0,1,24,'Received at desk'],
  [6,'handover',1,0,-1,-1,0,'Relief'],
  [9,'aid_request',2,-1,-1,-1,0,'A litter requested'],
  [10,'assigned',1,3,0,1,24,'First load'],
  [11,'loaded',3,2,0,1,24,'Leaves the store'],
  [12,'reserve',1,2,1,2,0,'Reserve to the right'],
  [13,'delivered',3,2,0,1,24,'Reaches the line'],
  [14,'resumed',2,-1,0,1,0,'Firing'],
  [15,'receipt',3,1,0,1,24,'Receipt'],
  [16,'released',3,-1,0,1,0,'Available'],
  [17,'loaded',3,2,1,2,8,'Leaves again'],
  [18,'interrupted',3,-1,1,2,8,'Cannot hand over'],
  [19,'returned',3,1,1,2,8,'Back to stores'],
];
const raw={policy:'left',decision_s:10,relief_s:6,wait_s:25,load:24,stock:32,
  roles:[[0,'Duty officer','HQ'],[1,'Relief officer','HQ'],[2,'Post leader','A'],[3,'Carrier','HQ']],events};
const r=decodeRelief(raw,people);
const at=t=>dutyAt(r,t);
assert.equal(at(4).posts[0].state.kind,'request');
assert.deepEqual(at(4).queue,[]);
assert.deepEqual(at(6).queue.map(e=>e.request),[1]);
assert.equal(at(6).officer,1);
assert.equal(at(8).aid,undefined);
assert.equal(at(10).aid.kind,'aid_request');
assert.equal(at(10).queue.length,0);
assert.equal(at(10).stock,32);
assert.equal(at(11).stock,8);
assert.equal(at(12).reserve.post,1);
assert.equal(at(14).delivered,24);
assert.equal(at(14).confirmed,0);
assert.equal(at(15).confirmed,24);
assert.equal(at(16).carrier,null);
assert.equal(at(18).stock,0);
assert.equal(at(19).stock,8);
assert.equal(at(19).delivered,24);
assert.deepEqual(at(3).journal,r.events.slice(0,2)); // rewind with the full run available
assert.equal(at(3).officer,0);
assert.equal(people[3].duty,'Carrier');
assert.equal(decodeRelief(undefined,[]),null);
for (const bad of [{policy:'guess'},{load:0},{stock:NaN},{relief_s:11},{roles:[[4,'Who','HQ']]},
    {roles:[raw.roles[0],raw.roles[0]]},{events:[events[2],events[1]]},
    {events:[[3,'lost',2,5,0,1,0,'']]},{events:[[1,'watch',0,-1,2,-1,0,'']]}]) {
  assert.throws(()=>decodeRelief({...raw,...bad}, people),/battalion/);
}

const base={scenario:'drill-battalion-watch',sim:{pending:true,args:['--seed','1']}};
const page='http://localhost/?dispatch=wait&camera=aerial';
for (const policy of ['auto','wait','left','right']) {
  const run=simulation(base,246,true,true,policy);
  assert.equal(dutyPolicy(run.options),policy);
  const url=new URL(runURL(page,run,246,true));
  assert.equal(url.searchParams.get('dispatch'),policy==='auto'?null:policy);
  assert.equal(url.searchParams.get('hearing'),'adaptive');
  assert.equal(url.searchParams.get('attention'),'shared');
  assert.equal(url.searchParams.get('camera'),'aerial');
  assert.equal(url.searchParams.get('seed'),'246');
  assert.equal(run.sim.args.includes('relief_'+policy),policy!=='auto');
}
assert.throws(()=>simulation(base,123,false,false,'bogus'),/dispatch/);
assert.deepEqual(base.sim.args,['--seed','1']);
const other=simulation({...base,scenario:'brecourt'},1,false,false,'right');
assert.deepEqual(other.sim.args,base.sim.args);
assert.equal(new URL(runURL(page,other,1,true)).searchParams.has('dispatch'),false);
console.log('ok   duty book, physical stock, receipts, rewind, validation, dispatch options and links');
