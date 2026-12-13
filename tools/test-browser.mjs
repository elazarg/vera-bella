import { readFileSync as read, writeFileSync as write } from 'node:fs';
import { strict as assert } from 'node:assert';
import { gzipSync, gunzipSync } from 'node:zlib';
import { createHash } from 'node:crypto';
import { Engine } from './browser-engine.mjs';
const [dir, id = '1904', duration = '90'] = process.argv.slice(2);
const module = new WebAssembly.Module(read(dir+'/browser.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), []);
const input = read(dir+'/'+id+'.pack');
const engine = new Engine(module, input, 1, 1800);
console.log(engine.header.meta.scenario,engine.header.meta.pack_hash,engine.header.persons.length);
const a = Number(duration)/3;
assert(Number.isInteger(a) && a > 0 && a <= 600);
const info = {id, seed:1, limit:1800, hash:engine.header.meta.pack_hash, snapshots:[], input:createHash('sha256').update(input).digest('hex'), module:createHash("sha256").update(read(dir+"/browser.wasm")).digest("hex")};
const samples = [];
const run = n => {
  const hash = createHash('sha256');
  for (let i=0; i<n; i++) {
    const time = engine.time;
    const frame = engine.sample(true);
    assert.equal(frame.t,time+1);
    hash.update(JSON.stringify(frame));
    if (samples.length === time) samples.push(createHash('sha256').update(JSON.stringify(frame.p)).digest('hex'));
  }
  return hash.digest('hex');
};
console.log('first',run(a));
const checkpoints = [];
for (let j=0; j<2; j++) {
  const {bytes,...meta}=engine.checkpoint();
  const compressed=gzipSync(bytes,{level:3});
  console.log('snapshot',meta.time,bytes.length,compressed.length);
  const hash=run(a);
  checkpoints.push({compressed, meta, hash});
}
for (const {compressed, meta, hash} of checkpoints.reverse()) {
  engine.restore({...meta, bytes:gunzipSync(compressed)});
  assert.equal(run(a),hash);
  console.log('restored',meta.time,'matched',hash);
}
for (const {compressed, meta, hash} of checkpoints.reverse()) {
  const file = id+'-'+meta.time+'.gz';
  write(dir+'/'+file,compressed);
  info.snapshots.push({...meta,file,hash,bytes:compressed.length, sha256:createHash('sha256').update(compressed).digest('hex')});
}
write(dir+'/'+id+'.json',JSON.stringify(info,null,2));
write(dir+'/'+id+'-samples.json',JSON.stringify(samples));
