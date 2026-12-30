// node tools/test-simulation.mjs
import assert from 'node:assert/strict';
import { freshSeed, readSeed, runURL, simulation } from '../render/js/simulation.js';

for (const value of [undefined, null, '']) assert.equal(readSeed(value), undefined);
for (const value of ['0','005','123456','9007199254740991']) assert.equal(readSeed(value),Number(value));
for (const value of ['-1','1.2','2e3',' 4','abc','9007199254740992']) assert.equal(readSeed(value),null);

const random = Math.random;
try {
  Math.random = () => 0;
  assert.equal(freshSeed(),100000);
  assert.equal(freshSeed(100000),100001);
  Math.random = () => 1 - Number.EPSILON;
  assert.equal(freshSeed(999999),100000);
} finally {
  Math.random = random;
}

const entry = {
  scenario:'trial',variant:'winter',seed:1,options:{seed:1,time_limit_s:180},
  sim:{pending:true,args:['--seed','1','--limit','180'],snapshots:[{time:15}]},
};
const original = structuredClone(entry);
const first = simulation(entry,0), second = simulation(entry,42);
assert.deepEqual(first.sim.args,['--seed','0','--limit','180']);
assert.deepEqual(first.options,{seed:0,time_limit_s:180});
assert.deepEqual(first.sim.snapshots,[]);
assert.equal(second.sim.args[1],'42');
assert.deepEqual(entry,original);
assert.throws(()=>simulation(entry,-1),/seed/);
assert.throws(()=>simulation({...entry,sim:{pending:true,args:['--seed']}},1),/seed/);
const replay = {seed:4};
assert.equal(simulation(replay,0),replay);

const page = 'http://localhost/index.html?gallery=my%20gallery&library=all&replay=a&t=4&variant=old&extended=1';
const query = url=>Object.fromEntries(new URL(url).searchParams);
assert.equal(query(runURL(page,{...entry,extended:true},1)).extended,'1');
assert.deepEqual(query(runURL(page,entry,0)),{gallery:'my gallery',scene:'trial',variant:'winter',seed:'0'});
assert.deepEqual(query(runURL(page,{scenario:'other'},42,true)),{gallery:'my gallery',scene:'other',seed:'42',t:'4'});
console.log('ok  seed boundaries, independent simulation arguments and reusable run links');

const adaptive = simulation(entry,42,true);
assert.deepEqual(adaptive.sim.args,[...second.sim.args,'--variant','auditory_habituation']);
assert.deepEqual(adaptive.options.variants,['auditory_habituation']);
assert.deepEqual(adaptive.sim.snapshots,[]);
assert.deepEqual(simulation(adaptive,42,true),adaptive);
const sameRun=runURL(page,adaptive,42);
assert.equal(query(sameRun).hearing,'adaptive');
assert.equal(query(runURL(sameRun,second,42,true)).hearing,undefined);
assert.deepEqual(entry,original);
assert.equal(simulation(replay,7,true),replay);
console.log('ok  opt-in hearing survives a run link, independent of the catalogue');

const shared=simulation(entry,42,false,true);
const both=simulation(entry,42,true,true);
assert.deepEqual(shared.sim.args,[...second.sim.args,'--variant','shared_attention']);
assert.deepEqual(both.sim.args,[...adaptive.sim.args,'--variant','shared_attention']);
assert.deepEqual(both.options.variants,['auditory_habituation','shared_attention']);
assert.deepEqual(simulation(both,42,true,true),both);
const combined=runURL(page,both,42,true);
assert.equal(query(combined).attention,'shared');
assert.equal(query(combined).hearing,'adaptive');
assert.equal(query(runURL(combined,adaptive,42,true)).attention,undefined);
assert.deepEqual(query(runURL(combined,shared,42,true)),{
  gallery:'my gallery',scene:'trial',variant:'winter',seed:'42',t:'4',attention:'shared',
});
assert.deepEqual(entry,original);
console.log('ok  shared attention and habituation can be enabled independently');
