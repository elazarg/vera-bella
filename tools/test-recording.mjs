#!/usr/bin/env node
// The same reader must tolerate old exports, delayed arrivals and a page's
// carry-over keys without allocating a dense scene for malformed input.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';
import { checkRecording, checkSamples, gridSize, raster } from '../render/js/recording.js';
import { decodeTracks, decodeRecordingTracks } from '../render/js/tracks.js';
import { movement } from '../render/js/trail.js';
import { roster } from '../render/js/roster.js';

const examples = new URL('../render/examples/', import.meta.url);
const index = JSON.parse(readFileSync(new URL('starter.json',examples)));
let windows = 0;
// Resolve cuts in reverse order. No window can depend on a previous seek.
function verifyWindows(ref, data, width) {
  if (ref.ns <= width || !ref.np) return;
  const limited = {np:ref.np};
  decodeRecordingTracks(limited,data,width*ref.np);
  const {chunks,local} = limited.pages;
  assert.equal(chunks[0].from,0);
  assert.equal(chunks.at(-1).to,data.duration ?? ref.T.at(-1));
  for (let i=chunks.length-1; i>=0; i--) {
    const {first,last,from} = chunks[i];
    if (i) assert.equal(from,chunks[i-1].to);
    const part = i ? local(i) : limited;
    assert.ok(part.ns <= width);
    assert.deepEqual(part.T,ref.T.slice(first,last+1));
    for (const key of ['X','Y','FA','K','A','D']) {
      const bytes = Buffer.from(ref[key].buffer,first*ref.np*4,part[key].byteLength);
      assert.ok(bytes.equals(Buffer.from(part[key].buffer)),key+' at frame '+first);
    }
    windows++;
  }
}
for (const row of index.entries) {
  const raw = readFileSync(new URL(row.file,examples));
  const d = JSON.parse(raw[0] === 31 ? gunzipSync(raw) : raw);
  checkRecording(d);
  const n = gridSize(d);
  raster(d.terrain2.veg_h_dm,n,.1,'vegetation');
  raster(d.terrain2.veg_k_milli,n,.001,'extinction');
  if (d.water) raster(d.water.depth_dm,n,.1,'water');
  const m = {np:d.persons.length, persons:d.persons, units:d.units, meta:d.meta};
  decodeTracks(m,d);
  verifyWindows(m,d,Math.ceil(m.ns/5)+2);
  assert.equal(roster(m).length,m.np);
  assert.equal(m.X.length,m.np*m.ns);
  assert.ok(m.T.at(-1) <= row.duration_s);
  for (const cue of [row.opening,...row.opening?.chapters||[]].filter(Boolean)) {
    for (const id of [cue.follow,cue.path,cue.trace,cue.sel]) if (id !== undefined) {
      assert.ok(movement(m,id,cue.time_s,300),row.file + ' / ' + cue.label + ' / #' + id);
    }
  }
}

const d1 = {persons:[{name:'Veteran',side:0}], frames:[{t:0,p:[[1,1,0,0,1,0,0]],shots:[]}],
  terrain:{w:2,h:2,sx:2,sy:2,cell:1,height:[0,0,0,0],veg:[0,0,0,0],walls:[]}};
checkRecording(d1);
checkSamples(d1.frames,1,true);
assert.equal(gridSize(d1),4);
assert.deepEqual([...raster([20,1,10,2,0,1],4,.1,'veg')],[2,1,1,0]);
const ways=raster([0,1,2,2,1,1],4,1,'way',2);
assert.deepEqual(ways,new Uint8Array([0,2,2,1]));
for (const value of [3,256,-1,.5,null]) {
  assert.throws(()=>raster([value,1],1,1,'way',2),/Invalid replay/);
}
for (const runs of [[2,3],[2,5],[2,4,0],[2,-1],[2,1.25],[0,2**44],[Infinity,4]]) {
  assert.throws(()=>raster(runs,4,1,'veg'), /Invalid replay/);
}
assert.throws(()=>gridSize({...d1,terrain2:{nx:2**40,ny:16,cell:1,h_cm:[0]}}),/raster/);
assert.throws(()=>gridSize({...d1,terrain:{...d1.terrain,sx:1.5}}),/grid/);
assert.throws(()=>checkRecording({}), /persons/);
assert.throws(()=>checkRecording({...d1,persons:[{name:'absent',side:2}]}), /person #0/);
assert.throws(()=>checkRecording({...d1,duration:'24'}),/duration/);
assert.throws(()=>checkSamples([],1),/no position samples/);
assert.throws(()=>checkSamples([{t:1,p:[]}],2**28),/paged gallery/);
assert.throws(()=>checkSamples([{t:0,p:[],shots:[]}],1,true),/legacy positions/);
const f = {t:0,p:[0,10,15,0,1,20]};
for (const part of [[f,f],[{t:-1,p:[]}],[{t:1,p:[0]}],[{t:1,p:[2,0,0,0,0,0]}],[{t:2,p:[0,0,null,0,1,2]}]]) {
  assert.throws(()=>decodeTracks({np:1},{frames2:part}),/Invalid replay/);
}
const data = {frames2:[f,{t:1,p:[]},{t:4,p:[0,40,0,0,1,10, 1,100,200,16,1,0]}]};
const m = {np:2};
decodeTracks(m,data);
assert.ok(Number.isNaN(m.X[1]));
assert.equal(m.X[2],1); // held before keyed tracks
assert.equal(m.X[5],10);
decodeTracks(m,{...data,meta:{track_err_m:.3}});
assert.equal(m.X[2],2); // time-weighted interpolation
assert.equal(m.A[2],20);
assert.equal(m.D[4],4);
const page = {...m,pages:{index:1,chunks:[{from:0,to:1},{from:1,to:4}]}};
assert.equal(movement(page,0,4,60).distance,3);
assert.equal(movement(page,0,0,60),null);
assert.equal(movement({...m,origin:3},0,4,60).distance,1);
// A key can straddle several cuts. The second person arrives mid-window.
// Before keyed recordings, changes were held indefinitely.
for (const keyed of [false,true]) {
  const frames2 = Array.from({length:25}, (_,t)=>({t:t*.4,p:[]}));
  frames2[0].p = [0,70,-40,31,33,10];
  frames2[2].p = [0,-49,7,20,33,8];
  frames2[12].p = [1,6,8,1,2,3];
  frames2[24].p = [0,80,7,-30,3,6, 1,12,76,3,9,1];
  const delayed = {meta:{track_err_m:keyed ? .1 : 0},frames2};
  const all = {np:2};
  decodeTracks(all,delayed);
  verifyWindows(all,delayed,4);
}
// Over 900 MiB if fully expanded. The initial allocation stays within 96.
const many = Array.from({length:40001},(_,t)=>({t,p:[]}));
many[0].p = [0,0,0,0,0,0];
many.at(-1).p = [0,40000,0,0,0,0];
const sparse = {np:1024};
decodeRecordingTracks(sparse,{frames2:many,meta:{track_err_m:.1}});
assert.ok(sparse.pages.chunks.length >= 10 && sparse.X.length*24 <= 96*1024*1024);
assert.equal(sparse.X[2000*1024],200);
assert.ok(Number.isNaN(sparse.X[2000*1024+1]));
assert.ok(windows>0);
console.log(windows,'local windows checked, including delayed arrivals and non-keyed recordings');
console.log('test-recording: '+index.entries.length+' examples, legacy, keyed, page and invalid data passed');
