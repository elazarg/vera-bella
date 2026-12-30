#!/usr/bin/env node
// node tools/test-relief.mjs
import assert from 'node:assert/strict';
import { decodeRelief, dutyAt, dutyWindowReady } from '../render/js/relief.js';
import { simulation, runURL, dutyPolicy } from '../render/js/simulation.js';

// A new target can precede the worker's waiting flag or arrive during a
// prefetch. Only the clock and the current window settle which book to show.
const live={T:[0,12],ns:2,session:{waiting:false},duration:420};
assert.equal(dutyWindowReady(live,64.9),false);
live.T=[60,120];
live.session={closed:true,pending:120};
assert.equal(dutyWindowReady(live,59.9),false);
assert.equal(dutyWindowReady(live,64.9),true);
assert.equal(dutyWindowReady(live,120),false);
assert.equal(dutyWindowReady({...live,duration:120},120),true);
assert.equal(dutyWindowReady({...live,session:{closed:false}},120),true);
assert.equal(dutyWindowReady({},64.9),true);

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
assert.equal(at(18).posts[1].state.kind,'interrupted');
assert.equal(at(19).stock,8);
assert.equal(at(19).posts[1].state.kind,'returned');
assert.equal(at(19).delivered,24);
assert.deepEqual(at(3).journal,r.events.slice(0,2)); // rewind with the full run available
assert.equal(at(3).officer,0);
assert.equal(people[3].duty,'Carrier');
assert.equal(decodeRelief(undefined,[]),null);
for (const bad of [{policy:'guess'},{keep_scout:'yes'},{load:0},{stock:NaN},{relief_s:11},{roles:[[4,'Who','HQ']]},
    {roles:[raw.roles[0],raw.roles[0]]},{events:[events[2],events[1]]},
    {events:[[3,'lost',2,5,0,1,0,'']]},{events:[[1,'watch',0,-1,2,-1,0,'']]}]) {
  assert.throws(()=>decodeRelief({...raw,...bad}, people),/battalion/);
}

// Changing hands moves custody without a second debit at stores.
const detail=more=>decodeRelief({...raw,stock:40,roles:[
  [0,'Post leader','West post'],[1,'Post leader','East post'],
  [2,'Reserve escort','Reserve squad'],[3,'Carrier','HQ']],
  events:[
    [10,'assigned',1,3,1,1,24,'First load'],
    [10,'escort',0,2,1,1,0,'Escort'],
    [11,'halt',3,-1,1,1,0,'Taking cover'],
    [12,'continue',3,-1,1,1,0,'Clear'],
    ...more,
  ]},people);
const loaded=[16,'loaded',3,0,1,1,24,'Issued'];
const lost=decodeRelief({...raw,events:[...events.slice(0,2),
  [16.6,'request_lost',3,-1,0,1,0,'Runner lost before delivery']]},people);
assert.equal(dutyAt(lost,16.6).posts[0].state.kind,'request_lost');
assert.equal(dutyAt(lost,16.6).queue.length,0);
assert.equal(dutyAt(lost,16.5).posts[0].state.kind,'request');
// Losing the bearer has a different consequence on each leg of the trip.
for (const stage of ['assigned','loaded','delivered','resumed']) {
  const issued=stage!=='assigned', signed=issued && stage!=='loaded';
  const run=detail([
    ...(issued ? [loaded] : []),
    ...(signed ? [[20,'delivered',3,1,1,1,24,'Arrived']] : []),
    ...(stage==='resumed' ? [[21,'resumed',1,-1,1,1,0,'Firing']] : []),
    [22,'interrupted',3,-1,1,1,stage==='loaded'?24:0,'Carrier lost'],
  ]);
  const after=dutyAt(run,22);
  assert.equal(after.posts[1].state.kind,signed?stage:'interrupted');
  assert.equal(after.stock,issued?16:40);
  assert.equal(after.delivered,signed?24:0);
  assert.equal(after.confirmed,0);
  assert.equal(after.carrier.kind,'interrupted');
  assert.equal(dutyAt(run,21).posts[1].state.kind,stage);
}
const exchange=detail([loaded,
  [25,'relay',2,3,1,1,24,'Handed over'],
  [33,'delivered',2,1,1,1,24,'Arrived'],
  [50,'receipt',0,2,1,1,24,'Received'],
  [50,'released',1,2,1,1,0,'Available'],
  [50,'escort_released',0,2,1,1,0,'May rejoin the reserve'],
  [76,'joined',2,0,0,2,0,'With the reserve'],
]);
assert.deepEqual(exchange.names,['West','East']);
const atPost=t=>dutyAt(exchange,t);
assert.ok(atPost(11).halted.has(3));
assert.equal(atPost(11).stock,40);
assert.equal(atPost(12).halted.size,0);
assert.equal(atPost(17).stock,16);
assert.equal(atPost(25).stock,16);
assert.equal(atPost(25).bearer,2);
assert.equal(atPost(33).delivered,24);
assert.equal(atPost(33).confirmed,0);
assert.equal(atPost(50).confirmed,24);
assert.equal(atPost(50).bearer,undefined);
assert.equal(atPost(50).escortState,'released');
assert.equal(atPost(76).escortState,'rejoined');
assert.equal(atPost(24).bearer,3);
assert.equal(atPost(24).escortState,'assigned');
// A request to keep the scout only takes effect if the relief officer
// actually commits at dispatch. No delivery or stock debit is implied.
const kept=decodeRelief({...raw,keep_scout:true,events:[
  [8,'watch',0,-1,-1,-1,0,'On duty'],
  [10,'scout_kept',1,2,1,1,0,'Stays with the reserve'],
  [12,'reserve',1,2,0,2,0,'Sent to West'],
  [18,'joined',2,0,0,2,0,'At West'],
]},people);
assert.equal(dutyAt(kept,9).escortState,undefined);
assert.equal(dutyAt(kept,10).escortState,'reserve');
assert.equal(dutyAt(kept,18).escort,2);
assert.equal(dutyAt(kept,18).reserve.kind,'joined');
assert.equal(dutyAt(kept,18).stock,32);
assert.equal(dutyAt(kept,18).bearer,undefined);
for (const rounds of [0,24]) {
  const run=detail([...(rounds ? [loaded] : []),[20,'takeover',2,3,1,1,rounds,'Carrier down']]);
  assert.equal(dutyAt(run,20).bearer,2);
  assert.equal(dutyAt(run,20).stock,40-rounds);
  assert.equal(dutyAt(run,20).carrier.kind,rounds?'takeover':'assigned');
}
for (const lost of [true,false]) {
  const run=detail([loaded,...(lost ? [[20,'escort_lost',2,-1,1,1,0,'Escort lost']] : []),
    [21,'interrupted',3,2,1,1,24,'No change of custody']]);
  const state=dutyAt(run,21);
  assert.equal(state.escortState,lost?'unavailable':'returning');
  assert.equal(state.posts[1].state.kind,'loaded');
  assert.equal(state.carrier.kind,'loaded');
  assert.equal(state.bearer,3);
  assert.equal(state.stock,16);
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
const engagement=simulation({...base,scenario:'battalion-crossroads'},1,false,false,'left');
assert.equal(dutyPolicy(engagement.options),'left');
assert.equal(new URL(runURL(page,engagement,1,true)).searchParams.get('dispatch'),'left');
const reserve=simulation({...base,scenario:'battalion-crossroads'},14,true,true,'left',true);
assert.equal(dutyPolicy(reserve.options),'left');
assert.deepEqual(reserve.sim.args.slice(-4),['--variant','relief_keep_scout','--variant','relief_left']);
const branch=runURL(page,reserve,14,true);
assert.equal(new URL(branch).searchParams.get('scout'),'reserve');
assert.equal(new URL(branch).searchParams.get('dispatch'),'left');
assert.equal(new URL(runURL(branch,engagement,1,true)).searchParams.has('scout'),false);
assert.equal(simulation(base,1,false,false,'auto',true).sim.args.includes('relief_keep_scout'),false);
const other=simulation({...base,scenario:'brecourt'},1,false,false,'right',true);
assert.equal(new URL(runURL(branch,other,1,true)).searchParams.has('scout'),false);
assert.deepEqual(other.sim.args,base.sim.args);
assert.equal(new URL(runURL(page,other,1,true)).searchParams.has('dispatch'),false);
console.log('ok   duty book, physical stock, receipts, rewind, validation, dispatch options and links');
