#!/usr/bin/env node
import assert from 'node:assert/strict';
import { viewLink, liveViewLink, viewParams } from '../render/js/view-link.js';
const source = 'examples/été #1.json.gz';
const view = {
  time:41.5, speed:2, markers:true, belief:false, moments:false, tab:'path', trail:60,
  selection:{id:8,veh:-1}, camera:{tx:18.123,ty:2,rot:-2,zoom:9,follow:-1,followVeh:-1},
};
const url = new URL(viewLink('https://example.org/show/?gallery=a%20b/list.json&play=1&unused=1#here',source,view));
assert.equal(viewParams({...view,camera:{...view.camera,field:false}}).get('camera'),'map');
assert.equal(url.pathname,'/show/');
assert.equal(url.hash,'');
assert.deepEqual(Object.fromEntries(url.searchParams),{
  replay:source, gallery:'a b/list.json', t:'41.5', play:'0', speed:'2',
  x:'18.123', y:'2', rot:'-2', zoom:'9', markers:'1', sel:'8', follow:'-1', tab:'path', trail:'60',
});
// The viewer stores radians. A copied link uses degrees and opts in to
// tracking only while the recorded camera directions are still active.
const camera = {...view.camera,field:true,tilt:63.5*Math.PI/180,shot:{person:8},follow:8};
const aerial = new URL(viewLink(url,source,{...view,camera}));
assert.equal(aerial.searchParams.get('camera'),'aerial');
assert.equal(aerial.searchParams.get('shot'),'1');
assert.equal(aerial.searchParams.get('follow'),'8');
assert.ok(Math.abs(Number(aerial.searchParams.get('tilt'))-63.5)<1e-8);
const manual = new URL(viewLink(aerial,source,{...view,camera:{...camera,shot:null}}));
assert.equal(manual.searchParams.get('camera'),'aerial');
assert.equal(manual.searchParams.has('shot'),false);
assert.equal(manual.searchParams.get('tilt'),aerial.searchParams.get('tilt'));
const glide={dx:0,dy:-1,lift:.2,yaw:0,tilt:1,nearYaw:.8,tiltAt:1};
const part = viewParams({...view,camera:{...camera,close:{base:18,glide}}});
assert.equal(part.get('arc'),'0,-1,0.2,0,1,0.8,1');
assert.equal(part.get('scale'),'0.5');
assert.equal(part.get('camera'),'close');
const map = new URL(viewLink(aerial,source,view));
assert.deepEqual(Object.fromEntries(map.searchParams),Object.fromEntries(url.searchParams));
const fallback = new URL(viewLink('https://example.org/',source,{...view,gallery:'examples/starter.json'}));
assert.equal(fallback.searchParams.get('gallery'),'examples/starter.json');
assert.equal(viewLink('file:///tmp/offline.html',source,view),null);
assert.equal(viewLink(url,null,view),null);
assert.equal(viewLink(url,'blob:https://example.org/private',view),null);
const veh = new URL(viewLink(url,'one.json',{...view,tab:'state',selection:{id:-1,veh:0},camera:{...view.camera,followVeh:0}}));
assert.equal(veh.searchParams.get('veh'),'0');
assert.equal(veh.searchParams.get('followVeh'),'0');
assert.equal(veh.searchParams.has('trail'),false);
console.log('test-view-link: camera, selection, source and offline exclusions passed');

const experiment={scenario:'hedgerow',seed:0,sim:{pending:true},variant:'rain',extended:true,
  options:{variants:['auditory_habituation','shared_attention']}};
const live=new URL(liveViewLink(url,experiment,viewParams({...view,belief:true})));
assert.equal(live.hash,'');
assert.deepEqual(Object.fromEntries(live.searchParams),{
  gallery:'a b/list.json', scene:'hedgerow', seed:'0', hearing:'adaptive', attention:'shared', variant:'rain', extended:'1',
  t:'41.5', play:'0', speed:'2', x:'18.123', y:'2', rot:'-2', zoom:'9', markers:'1',
  sel:'8', follow:'-1', tab:'path', trail:'60', belief:'1',
});
assert.equal(liveViewLink('file:///watch.html',experiment,viewParams(view)),null);
assert.equal(liveViewLink(live,{...experiment,sim:null},viewParams(view)),null);
const plain=new URL(liveViewLink(live,{...experiment,seed:9,options:{},extended:false,variant:null},viewParams(view)));
assert.ok(!['replay','hearing','attention','extended','variant','belief'].some(k=>plain.searchParams.has(k)));
assert.equal(plain.searchParams.get('seed'),'9');
console.log('test-view-link: live simulation inputs, paused view and file exclusions passed');
