// node tools/test-benchmark-live.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { busiest, distribution, measure, workload } from './benchmark-live.mjs';
const source=readFileSync(new URL('../render/js/sim-worker.js',import.meta.url),'utf8');
const {windowDue,windowActivity}=new Function(source+'\nreturn {windowDue,windowActivity};')();
assert.deepEqual(busiest([1,3,4,1,2],2),{start_s:1,span_s:2,ms_per_s:3.5});
assert.deepEqual(busiest([7,5]),{start_s:0,span_s:2,ms_per_s:6});
assert.equal(windowDue(0,40<<20),false);
assert.equal(windowDue(12,40<<20),false);
assert.equal(windowDue(15,40<<20),true);
assert.equal(windowDue(15,8<<20),false);
assert.equal(windowDue(60,8<<20),true);
assert.equal(windowDue(60,1<<20),false);
assert.deepEqual(distribution([5,3,9,1,2]),{n:5,total:20,p50:3,p95:9,max:9});
assert.deepEqual(workload('maida-1806:30'),{scenario:'maida-1806',seconds:30});
for (const s of ['a','a:0','a:-1','a:2.1','b:1:2']) assert.throws(()=>workload(s));
let docs=[],cuts=[];
const sim={
  time:0, wasm:{memory:{buffer:{byteLength:2**20}}},
  held(){return 30<<20;},
  advance(n){assert.equal(n,1);this.time+=n;this.ended=this.time===30;},
  emit(){
    docs.push(this.time);
    return JSON.stringify({persons:[{}],events2:[],meta:{hz:1},frames2:[
      {t:0,p:[0,0,0,0,0,0]},{t:this.time,p:[]}]});
  },
  restart(){cuts.push(this.time);},
};
const summary=measure(sim,40,12,windowDue,windowActivity);
assert.deepEqual(docs,[12,15,24,30]);
assert.deepEqual(cuts,[15]);
assert.equal(summary.advance_ms.n,30);
assert.equal(summary.wasm_mib,1);
assert.equal(summary.read_ms.n,4);
assert.ok(summary.worker_x>=summary.serial_x && summary.serial_x>0);
console.log('ok  workload timing, early termination and window budgets');
