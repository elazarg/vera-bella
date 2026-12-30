// Exercise the actual embedded worker. Optionally replay its tape with a native
// rb built at the same revision. No web server or browser packages needed.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {execFileSync} from 'node:child_process';
import {runInNewContext} from 'node:vm';

const [file,rb] = process.argv.slice(2);
if (!file) throw Error('node tools/test-day-office.mjs DAY.html [rb]');
const html = readFileSync(file,'utf8');
function script(id) {
  return html.split('id="'+id+'">')[1].split('</script>')[0];
}
let reply;
const progress=[];
const self={postMessage:data=>{
  if (data.progress!==undefined) progress.push(data.progress);
  else reply=structuredClone(data);
}};
runInNewContext(script('worker'),{self,atob,Blob,Response,TextDecoder,DecompressionStream,WebAssembly});
async function step(data) {
  reply=null;
  await self.onmessage({data});
  if(reply.error) throw Error(reply.error);
  if(reply.ledger) return reply;
  if(!reply.state.review){
    for(const j of reply.state.jobs) {
      assert.deepEqual(Object.keys(j),['id','site','kg','opened','due','bird','courier','issued','ack','reported']);
      assert(j.opened<=reply.state.tick);
      for (const t of [j.issued,j.ack,j.reported]) assert(t===null||t<=reply.state.tick);
    }
  }
  return reply.state;
}
const initial=await step({wasm:script('module'),seed:1,oldest:false});
assert(initial.human && initial.ready && !initial.review);
assert.equal(initial.jobs.length,3);
assert.deepEqual(await step({run:100}),initial);
await assert.rejects(step({tick:1,code:1}),/expired/);
await assert.rejects(step({tick:0,code:99}),/open ticket/);
await step({tick:0,code:3});
const calling=await step({run:1});
assert.equal(calling.jobs[1].ack,null);
assert.equal(calling.free[0],false);
await step({tick:1,code:200});
await assert.rejects(step({tick:1,code:1}),/Take the desk/);
const away=await step({run:9000});
assert.equal(away.jobs[1].reported,null);
assert(away.jobs[1].ack!==null && !away.review);
await step({tick:away.tick,code:201});
const returned=await step({run:initial.close});
assert(returned.ready && !returned.review);
assert(returned.jobs[1].reported!==null);
await step({tick:returned.tick,code:0});
const later=await step({run:initial.close});
assert.equal(later.tick-returned.tick,3000);
await step({tick:later.tick,code:200});
const final=await step({run:initial.close});
const r=final.review;
assert.equal(final.tick,final.close);
assert(r.legs[1].signed<away.tick && away.tick<r.legs[1].returned);
assert(r.legs[1].called<r.legs[1].pickup);
assert(final.jobs.some(j=>j.bird!==null));
let good=0,late=0,missing=0,pending=0,wait=0;
const atSite=[[],[],[]];
for (const j of final.jobs) {
  const l=r.legs[j.id];
  let prev=0;
  for (const t of [j.opened,j.issued,l.called,l.pickup,l.reached,l.started,l.signed,l.returned,j.reported]){
    assert(t===null || prev!==null && prev<=t && t<=final.close);
    prev=t;
  }
  if (l.reached!==null) wait+=(l.started??final.close)-l.reached;
  if (l.started!==null) atSite[j.site].push(l);
  if(l.signed===null)missing++;
  else {
    if(l.signed<=j.due)good++;else late++;
    if(j.reported===null)pending++;
  }
}
for(const group of atSite) {
  group.sort((a,b)=>a.reached-b.reached);
  for(let i=1;i<group.length;i++)assert((group[i-1].signed??Infinity)<=group[i].started);
}
assert.deepEqual([good,late,missing,pending,wait],[r.onTime,r.late,r.unsigned,r.unconfirmed,r.wait]);
await step({seed:1,oldest:false});
let current=0;
for(const pair of r.tape.split(',')){
  const [tick,code]=pair.split(':').map(Number);
  assert.equal((await step({run:tick-current})).tick,tick);
  await step({tick,code});
  current=tick;
}
assert.deepEqual(await step({run:initial.close}),final);
if(rb) {
  const native=JSON.parse(execFileSync(rb,['day','--seed','1','--tape',r.tape]));
  assert.deepEqual(native,final);
}
const open=saved=>step({wasm:script('module'),ledger:JSON.stringify(saved)});
const choices=tape=>({...final,review:{...r,tape}});
await assert.rejects(step({ledger:'{}'}),/separate worker/);
await assert.rejects(step({wasm:script('module'),ledger:'{broken'}),/JSON file/);
await assert.rejects(open(initial),/missing/);
await assert.rejects(open({...final,seed:-1}),/missing/);
await assert.rejects(open({...final,policy:'Never'}),/missing/);
await assert.rejects(open({...final,tick:5}),/completed/);
await assert.rejects(open(choices('1:200')),/skip a decision/);
await assert.rejects(open(choices('0:3,1:200,0:201')),/Invalid time/);
await assert.rejects(open(choices('0:200,288000:201')),/Invalid time/);
await assert.rejects(open(choices('0:202')),/Invalid time/);
await assert.rejects(open(choices('0:1.2')),/incomplete/);
await assert.rejects(open(choices('0:199')),/open ticket/);
await assert.rejects(open({...final,review:{...r,onTime:r.onTime+1}}),/different ledger/);
progress.length=0;
const saved=await open(Object.fromEntries(Object.entries(final).reverse()));
assert.equal(saved.version,true);
assert.deepEqual(saved.ledger,final);
assert(progress.length>1 && progress.every((v,i)=>v>(progress[i-1]??0)));
assert.equal(progress.at(-1),initial.close);
console.log('Day Office · restricted journal, handback, custody, saved choices, ledger validation and deterministic replay passed');
