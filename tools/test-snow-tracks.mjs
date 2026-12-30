// node tools/test-snow-tracks.mjs
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {footfalls, snowHistory} from '../render/js/footfalls.js';
import {decodeTracks} from '../render/js/tracks.js';
import {pastActivity} from '../render/js/playback.js';

const gaits={walk:[1.52],run:[2.2],crawl:[.9]};
const walk=2<<6, run=3<<6, crawl=2|(1<<6);
function doc(keys, distance=0) {
  return {persons:[{}],distances:[distance],frames2:keys.map(([t,x,y,k])=>
    ({t,p:x===null ? [] : [0,x,y,0,k,0]}))};
}
function model(data) {
  const m={np:1};
  decodeTracks(m,data);
  return m;
}
const close=(a,b)=>assert.ok(Math.abs(a-b)<1e-5,a+' differs from '+b);
const marks=(m,now=Infinity,from=-Infinity,aboard)=>footfalls(m,from,now,gaits,aboard);
const keys=[[0,10,20,walk],[1,15,0,walk],[2,15,0,run],[3,0,30,crawl],[4,0,3,crawl],[5,0,6,0]];
const full=model(doc(keys));
const trail=marks(full);
assert.equal(trail.length,9*5);
close(trail[0],1+.52*.76);
close(trail[1],2+.11);
close(trail[5]-trail[0],.76);
close(trail[6],2-.11);
assert.deepEqual([trail[4],trail[9]],[1,-1]);
close(trail[28],Math.PI/2);
close(trail[26]-trail[21],1.1);
assert.deepEqual([trail[39],trail[44]].map(Math.abs),[2,2]);
close(trail[41]-trail[36],.45);
assert.equal(marks(full,.25).length,0);
assert.deepEqual(marks(full,.5),trail.slice(0,5));
assert.deepEqual(marks(full,5,3),trail.slice(35));
assert.deepEqual(marks(full,5,0,(_,t)=>t<=3),trail.slice(35));
assert.deepEqual(marks(full),trail);

// No footprints bridging a late arrival, an inactive body, a held sample,
// a gap in the recording or an implausible jump.
for (const [t,x,k] of [[1,0,walk],[1,118,run],[12,12,walk],[1,15,8],[1,15,12],[1,15,1<<17]]) {
  assert.equal(marks(model(doc([[0,null],[1,35,0,k],[1+t,x,0,k]]))).length,0);
}

// The closed window and the next live window share one sample. Crossing
// it in either direction must reproduce the same footsteps exactly once.
const source=readFileSync(new URL('../render/js/sim-worker.js',import.meta.url),'utf8');
const windowActivity=new Function(source+'\nreturn windowActivity;')();
const left=doc(keys.slice(0,3));
const pack=(d,snow)=>windowActivity(JSON.stringify(d),0,2,snow);
assert.equal(pack(left,false).snow,undefined);
assert.equal(pack({...left,platforms:[{}]},true).snow,undefined);
assert.equal(pack({...left,persons:Array(50000)},true).snow,undefined);
const block=pack(left,true);
block.snow=snowHistory(block.snow,gaits);
assert.deepEqual(block.snow,marks(full,2));
const right=doc([[2,40,20,run],...keys.slice(3)],3);
const split=model({...right,motion_history:left.frames2});
assert.deepEqual(marks(split),trail); // checkpoint lead-in
const history=new Map([[2,block],[9,{from:2,to:9,snow:trail}]]);
split.past=pastActivity(history,2,1);
assert.deepEqual(marks(split),trail);
assert.deepEqual(marks(split,3.1,.45),marks(full,3.1,.45));
assert.deepEqual(marks(split,1.5),marks(full,1.5));
assert.deepEqual(marks(split),trail);
console.log('snow tracks: stride, crawl, timing, gaps, live windows and rewind passed');
