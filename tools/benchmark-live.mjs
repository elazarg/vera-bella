#!/usr/bin/env node
// Repeatable workload for the actual Wasm simulation and viewer data path.
// Keep wall time out of the simulation. Always advance in 1 s calls and
// request the same display windows however fast this machine happens to be.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { parseArgs } from 'node:util';
import { pathToFileURL } from 'node:url';
import { gunzipSync } from 'node:zlib';
import { performance } from 'node:perf_hooks';
import { decodeTracks } from '../render/js/tracks.js';
import { observations, picture } from '../render/js/observations.js';

const help = `node tools/benchmark-live.mjs [options] CATALOGUE SCENARIO:SECONDS ...
Build CATALOGUE with tools/gallery-live.mjs catalogue. Uses the first matching
live template, with --seed 1 unless overridden. Stops at scenario end.
  --repeats N   run the panel N times (default 1)
  --every N     request a document every N simulated seconds (default 12)
  --variant V   add an experiment flag, e.g. formation_perception (repeatable)
  --json        write all trials as JSON
Measures one-second advances, window closes, viewer track decode and the\nfirst person's belief view in Node.
Excludes file I/O, worker messaging, rewind copies, rendering and UI.
The browser overlaps work, varies requests with playback and may stall on
large frames. These rates are budgets, not measured display frame rates.`;

const MiB=2**20, now=()=>performance.now();
const sum=xs=>xs.reduce((a,b)=>a+b,0);
export function distribution(xs) {
  if (!xs.length) throw Error('No timings');
  const sorted=xs.slice().sort((a,b)=>a-b);
  const at=q=>sorted[Math.ceil(q*xs.length)-1];
  return {n:xs.length, total:sum(xs), p50:at(.5), p95:at(.95), max:sorted.at(-1)};
}
export function workload(text) {
  const match=/^([\w-]+):([1-9]\d*)$/.exec(text);
  if (!match || !Number.isSafeInteger(+match[2])) throw Error('Expected SCENARIO:SECONDS, got '+text);
  return {scenario:match[1],seconds:+match[2]};
}

// Slowest continuous stretch, including document publication. A long
// buffer can conceal a deficit here even if the average looks good.
export function busiest(costs, width=10) {
  if (!costs.length || width<1) throw Error('No interval');
  const span=Math.min(costs.length,width);
  let total=0, peak=-1, start_s=0;
  for (let i=0;i<costs.length;i++) {
    total+=costs[i]-(costs[i-span]||0);
    if (i+1>=span && total>peak) {peak=total; start_s=i+1-span;}
  }
  return {start_s,span_s:span,ms_per_s:peak/span};
}

export function measure(sim, seconds, every, windowDue, windowActivity) {
  const advances=[], emits=[], reads=[], glimpses=[], restarts=[], costs=[];
  let peak=0;
  for (let second=1;second<=seconds && !sim.ended;second++) {
    const before=sim.time, t0=now();
    sim.advance(1);
    const cut=!sim.ended && windowDue(sim.time,sim.held());
    advances.push(now()-t0);
    costs.push(advances.at(-1));
    if (!(sim.time>before)) throw Error('Simulation clock did not advance');
    if (!(cut || second%every===0 || second===seconds || sim.ended)) continue;
    const t1=now(), doc=sim.emit();
    emits.push(now()-t1);
    peak=Math.max(peak,Buffer.byteLength(doc));
    const t2=now(), data=JSON.parse(doc), model={np:data.persons.length};
    decodeTracks(model,data);
    const book=observations(data,model.np,data.events2.map(([t,kind,a])=>({t,kind,a})));
    const glance=now();
    if (book && model.np) picture(book,0,sim.time);
    const finished=now();
    glimpses.push(finished-glance);
    reads.push(finished-t2);
    costs[costs.length-1]+=emits.at(-1)+reads.at(-1);
    if (cut) {
      const t3=now();
      windowActivity(doc,sim.window,sim.time);
      sim.restart();
      restarts.push(now()-t3);
      costs[costs.length-1]+=restarts.at(-1);
    }
  }
  const worker=sum(advances)+sum(emits)+sum(restarts);
  return {sim_s:sim.time, advance_ms:distribution(advances), emit_ms:distribution(emits),
    read_ms:distribution(reads), picture_ms:distribution(glimpses), busiest:busiest(costs),
    cuts:restarts.length, close_ms:sum(restarts),
    worker_x:sim.time*1000/worker, serial_x:sim.time*1000/(worker+sum(reads)),
    wasm_mib:sim.wasm.memory.buffer.byteLength/MiB, largest_doc_mib:peak/MiB};
}

function main() {
  const {values,positionals:[root,...requests]}=parseArgs({allowPositionals:true,options:{
    seed:{type:'string',default:'1'}, repeats:{type:'string',default:'1'},
    variant:{type:'string',multiple:true,default:[]},
    every:{type:'string',default:'12'}, json:{type:'boolean'}, help:{type:'boolean'},
  }});
  if (values.help) return console.log(help);
  if (!root || !requests.length) throw Error(help);
  for (const key of ['seed','repeats','every']) {
    if (!/^\d+$/.test(values[key]) || !Number.isSafeInteger(+values[key]) ||
        +values[key]<(key==='seed'?0:1)) throw Error('Invalid --'+key);
  }
  const source=readFileSync(new URL('../render/js/sim-worker.js',import.meta.url),'utf8');
  const {SimEngine,windowDue,windowActivity}=new Function(source+'\nreturn {SimEngine,windowDue,windowActivity};')();
  const bytes=name=>gunzipSync(readFileSync(join(root,'sim',name+'.json')));
  const {entries}=JSON.parse(readFileSync(join(root,'gallery/index.json')));
  const panel=requests.map(workload).map(({scenario,seconds})=>{
    const entry=entries.find(e=>e.sim && e.scenario===scenario);
    if (!entry) throw Error('No live template for '+scenario);
    const args=entry.sim.args.slice(), i=args.indexOf('--seed');
    if (i<0) throw Error('Missing seed for '+scenario);
    args[i+1]=values.seed;
    for (const flag of values.variant) args.push('--variant',flag);
    return {scenario,seconds,args,pack:entry.pack};
  });
  const wasm=bytes('engine'), start=now(), module=new WebAssembly.Module(wasm);
  const result={node:process.version, compile_ms:now()-start, every_s:+values.every, trials:[]};
  if (!values.json) console.log('scenario  sim_s  people  open_ms  worker_x  serial_x  step_p95_ms  read_max_ms  wasm_MiB');
  for (let run=1;run<=+values.repeats;run++) for (const {scenario,seconds,args,pack} of panel) {
    const input=bytes(pack.id+'.pack'), t0=now(), sim=new SimEngine(module,input,pack.id,args);
    const info=sim.open(0), open_ms=now()-t0;
    if (info.pack_hash!==pack.hash || info.scenario!==scenario) throw Error('Mismatched pack or scenario');
    const row={run,args,info,open_ms,...measure(sim,seconds,+values.every,windowDue,windowActivity)};
    result.trials.push(row);
    if (!values.json) console.log(scenario,row.sim_s,info.persons,...[open_ms,row.worker_x,row.serial_x,
      row.advance_ms.p95,row.read_ms.max,row.wasm_mib].map(x=>x.toFixed(2)));
  }
  if (values.json) console.log(JSON.stringify(result,null,2));
}

if (process.argv[1] && import.meta.url===pathToFileURL(process.argv[1]).href) {
  try { main(); } catch (err) { console.error(err.message); process.exitCode=1; }
}
