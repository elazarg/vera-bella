// node tools/test-duty-kit.mjs
import assert from 'node:assert/strict';
import { decodeRelief } from '../render/js/relief.js';
import { cargo, dutyBag, dutyMasks, wallet } from '../render/js/duty-kit.js';

const roles = ['Duty officer','Carrier','Reserve escort','Post leader','Post runner','Aid runner'];
const issued = [4,'loaded',1,0,24];
const model = (...events) => ({
  scenario:'battalion-crossroads',
  relief:decodeRelief({
    policy:'auto', decision_s:1, relief_s:1, wait_s:0, load:24, stock:40,
    roles:roles.map((role,i)=>[i,role,'A']),
    events:[[1,'assigned',0,1,24],[1,'escort',0,2,0],...events]
      .map(([t,k,id,other,n])=>[t,k,id,other,0,1,n,''])
  },roles.map(()=>({})))
});
const trip = model(issued,[5,'halt',1,-1,0],[6,'continue',1,-1,0],
  [7,'relay',2,1,24],[8,'delivered',2,3,24],[11,'receipt',0,2,24],[11,'released',0,2,0]);
function check(m,t,bearer) {
  const expected = new Map([[4,wallet],[5,wallet]]);
  if (bearer !== undefined) expected.set(bearer,cargo);
  assert.deepEqual(dutyMasks(m,t,false),expected);
}
check(trip,3.99);
check(trip,4,1);
check(trip,5,1);
check(trip,6.99,1);
check(trip,7,2);
check(trip,8);
check(trip,11);
check(trip,6,1); // rewind through the exchange
check(trip,0);
check(model([2,'takeover',2,1,0]),2);
check(model(issued,[5,'takeover',2,1,24]),5,2);
check(model(issued,[5,'interrupted',1,2,24]),5,1); // exchange timed out
check(model(issued,[5,'interrupted',1,-1,24]),5,1); // rounds still on bearer
check(model(issued,[5,'interrupted',1,-1,24],[6,'returned',1,0,24]),6);
check(model([2,'interrupted',0,1,0]),2);
check(model(issued,[5,'delivered',1,3,24],[6,'interrupted',1,-1,0]),6);
for (const scenario of ['drill-battalion-watch','drill-battalion-relief']) {
  check({...model(issued),scenario},4,1);
}
assert.equal(dutyMasks({get relief(){throw Error('read duty book in Belief');}},5,true),null);
assert.equal(dutyMasks({...trip,scenario:'brecourt'},5,false),null);
assert.equal(dutyMasks({},5,false),null);
const live = {...trip,session:{closed:true},T:[4,7],ns:2,duration:12};
check(live,6,1);
assert.equal(dutyMasks(live,3,false),null);
assert.equal(dutyMasks(live,7,false),null);

// Neither piece changes the body's standard weapon, pack or dressing bits.
assert.equal((wallet|cargo)&127,0);
assert.equal(wallet&cargo,0);
for (const load of [false,true]) {
  let n=0;
  dutyBag({grid(rings,a,b,mat,group) {
    assert.equal(1<<group,load ? cargo : wallet);
    assert.deepEqual([a,b],[0,1]); // the same pelvis-to-chest frame as the webbing
    for (const {t,s,u,w,ax,col} of rings.flat()) {
      assert.ok([t,s,u,w,ax,...col].every(Number.isFinite));
      n++;
    }
  }},{pelvis:0,chest:1},load);
  assert.ok(n>0 && n<200);
}
console.log('Duty kit follows issue, custody, return and handover across seeks.');
