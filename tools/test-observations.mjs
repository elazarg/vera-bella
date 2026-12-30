#!/usr/bin/env node
// Exercise observer history without providing any ground-truth tracks.
import assert from 'node:assert/strict';
import { observations, picture, describe, alertAt, priorAt, backgroundAt, attentionAt } from '../render/js/observations.js';
import { splitRecording } from './viewer-pages.mjs';

const d = {
  beliefs:2, belstop:[[0,80,15]],
  fbel:[0,0,1,4,20,30,0, 0,1,0,12,55,55,0, 3,0,1,0,21,31,2],
  ebel:[0,1,99,2,10,50,0,70, 5,0,12,1,16,9,5,8, 6,0,12,0,16,9,5,10, 10,0,12,-1,0,0,0,0],
  vbel:[1,1,7,97,200,10,1,8, 4,0,7,360,190,30,1,26, 5,0,7,353,192,25,5,6, 6,0,7,97,200,20,6,6,
        10,0,7,96,210,20,9,6, 20,0,7,98,211,26,20,80, 60,0,7,-1,0,0,0,0, 65,0,9,872,300,20,62,30],
  bgfire:[4,0,3.5, 30,1,29.8, 59,1,58.5, 70,0,69],
  attn:[29,0,28.9,30.5,1,0,-1,0, 29,1,28.2,28.8,2,4,-1,0,
        30,1,29.7,30.3,3,-1,-1,0, 31,0,30.9,31.9,4,-1,30.2,1,
        32,0,-1,-1,0,-1,30.2,1, 59,1,58.7,60.2,2,8,58.6,3],
  sbel:[4,0,4,0,3,-1, 12,1,-1,0,-1,10, 16,0,12,1,14,15, 31,0,3,2,28,-1, 57,0,-1,0,-1,-1],
  prior:[0,0,0,1,2,2, 2,1,8,0,0,1, 9,0,4,1,1,1, 13,0,-1,0,0,0, 59,0,15,1,0,2, 80,1,-1,0,0,0],
  gbel:[7,0,1,128,5,15,5,15, 14,0,1,-1,0,0,0,0],
  sightings:[{t:12,h:0,received_at:12,report:{witness:2,count:5,at:[120,62],observed_at:4,err_m:40}}],
};
const b=observations(d,2,[]);
assert.equal(observations({},2,[]),null);
assert.equal(picture(observations({beliefs:2},1,[]),0,0).size,0);
assert.equal(alertAt(b,0,3),undefined);
assert.deepEqual(alertAt(b,0,8),{heading:Math.PI/2,at:3,source:'inferred',incoming:null});
assert.equal(alertAt(b,1,15).heading,null);
assert.equal(alertAt(b,1,15).incoming,10);
assert.equal(alertAt(b,0,18).source,'mixed evidence');
assert.equal(alertAt(b,0,58),undefined);
// A briefing can precede the first mark. It has a direction but never
// supplies an actor, location, distance or live contact to the picture.
const brief=observations({prior:d.prior},2,[]);
assert.deepEqual(priorAt(brief,0,0),{heading:0,source:'Briefing',kind:'armour',strength:'likely'});
assert.equal(picture(brief,0,0).size,0);
assert.equal(alertAt(brief,0,0),undefined);
assert.equal(priorAt(brief,1,1.99),undefined);
assert.deepEqual(priorAt(brief,1,79),{heading:Math.PI,source:'From orders',kind:'resistance',strength:'possible'});
assert.equal(priorAt(brief,1,80),undefined);
assert.equal(priorAt(brief,0,59).heading,15*Math.PI/8);
assert.equal(priorAt(brief,0,13),undefined);
assert.deepEqual(priorAt(brief,0,9),{heading:Math.PI/2,source:'Briefing',kind:'infantry',strength:'possible'});
assert.deepEqual(priorAt(brief,0,8.99),priorAt(brief,0,0));
assert.equal(priorAt(observations({prior:[0,0,16,1,1,2]},1,[]),0,0),undefined);
assert.deepEqual(picture(b,0,0),picture(observations({...d,prior:undefined},2,[]),0,0));
// A warning and an expectation are independent. The viewer can prefer
// the warning without erasing the briefing or revealing a target.
const warning=observations({beliefs:3,prior:[0,0,8,1,0,1],sbel:[8,0,4,2,8,-1, 39,0,-1,0,-1,-1]},1,[]);
assert.equal(alertAt(warning,0,8).heading,Math.PI/2);
assert.equal(priorAt(warning,0,8).heading,Math.PI);
assert.equal(picture(warning,0,8).size,0);
assert.equal(alertAt(warning,0,39),undefined);
assert.deepEqual(priorAt(warning,0,39),priorAt(warning,0,0));
const at=(t,key='2/7',h=0,book=b)=>picture(book,h,t).get(key);
assert.equal(at(1),undefined,'a gunner seeing a tank does not grant the commander sight');
assert.equal(at(1,'2/7',1).live,undefined);
assert.equal(describe(at(1,'2/7',1),1).live,true);
assert.equal(at(1,'0/0',1),undefined,'no duplicate bodies inside a vehicle');
assert.equal(at(1,'1/99',1).affiliation,'unknown');
assert.equal(at(3,'0/1').x,21);
assert.equal(at(4).source,'report');
assert.deepEqual([at(4).x,at(4).y,at(4).err,at(4).at],[190,30,26,1]);
assert.equal(at(5).reportedID,true);
assert.equal(at(5,'1/12').affiliation,'unknown');
assert.equal(at(6).reportedID,false);
assert.equal(at(6,'1/12').current,false);
assert.equal(at(9,'3/1').label,'Dozens');
assert.equal(at(10,'1/12'),undefined);
assert.equal(at(11,'w/2'),undefined);
assert.equal(at(12,'w/2').at,4);
assert.equal(at(20).source,'sound');
assert.equal(at(61),undefined);
assert.equal(at(65,'2/9').crew,true);
assert.equal(at(2),undefined,'rewinding drops future knowledge');
assert.equal(at(10).at,9);

const down=observations(d,2,[{kind:'down',a:0,t:7}]);
assert.deepEqual(alertAt(down,0,40),alertAt(b,0,7));
assert.deepEqual(priorAt(down,0,40),priorAt(b,0,7));
assert.deepEqual(down.stopped.get(0),[80,15]);
assert.equal(b.stopped.size,0,'a stored location without a corresponding event is ignored');
const frozen=describe(at(40,'2/7',0,down),40,down.down[0]);
assert.deepEqual([frozen.live,frozen.age,frozen.x],[false,33,200]);
// A wound can prevent walking while observation continues. Freeze only
// when the observer really stops. Surrender needs no casualty event.
const hurt=observations({...d,beliefs:3,belstop:[[0,17,12,12.5],[1,8,14,13]]},2,[{kind:'down',a:0,t:7}]);
assert.equal(at(11,'2/7',0,hurt).x,210);
assert.equal(at(30,'2/7',0,hurt).x,210);
assert.equal(at(30,'w/2',0,hurt).at,4);
assert.deepEqual([...hurt.down],[12.5,13]);
assert.deepEqual(hurt.stopped.get(1),[8,14]);
assert.deepEqual(priorAt(hurt,0,100),priorAt(b,0,12.5));
const older=observations({fbel_of:'leaders',fbel:d.fbel,ebel:d.ebel},2,[]);
assert.equal(older.legacy,true);
assert.equal(priorAt(older,0,10),undefined);
assert.equal(describe(at(5,'1/12',0,older),5).live,false);
assert.equal(at(6,'2/7',0,older),undefined);

const recording={...d,meta:{},persons:[{},{}],duration:120,
  frames2:Array.from({length:121},(_,t)=>({t,p:[]}))};
const {header,pages}=splitRecording(recording);
assert.equal(header.vbel,undefined);
assert.equal(header.gbel,undefined);
assert.equal(header.prior,undefined);
assert.equal(header.bgfire,undefined);
assert.equal(header.attn,undefined);
const busy=observations({attn:d.attn},2,[]);
const specific=observations({attn:[40.1,0,40,41.25,8,-1,-1,0, 41.1,0,40,41.25,8,-1,41,8,
  42.1,0,42,42.75,5,3,41,8]},1,[]);
assert.equal(attentionAt(specific,0,40.5).focus.cue,'contact');
assert.equal(attentionAt(specific,0,40.5).unplaced,undefined);
assert.deepEqual(attentionAt(specific,0,42.2).unplaced,{at:41,kind:'message',cue:'contact'});
assert.equal(attentionAt(specific,0,42.2).focus.cue,'movement');
assert.equal(attentionAt(older,0,29),undefined);
assert.equal(attentionAt(busy,0,28.95),undefined,'no focus before the exported sample');
assert.deepEqual(attentionAt(busy,0,29).focus,{kind:'visual',start:28.9,heading:0,active:true});
assert.deepEqual(attentionAt(busy,1,29).focus,{kind:'sound',start:28.2,heading:Math.PI/2,active:false});
assert.equal(attentionAt(busy,1,30).focus.kind,'message');
assert.equal(attentionAt(busy,0,30.5).focus.active,false);
assert.equal(attentionAt(busy,0,30.5).unplaced,undefined);
assert.deepEqual(attentionAt(busy,0,31),{focus:{kind:'task',start:30.9,heading:null,active:true},unplaced:{at:30.2,kind:'visual'}});
assert.equal(attentionAt(busy,0,32).focus,undefined);
assert.equal(attentionAt(busy,0,35.2).unplaced.at,30.2);
assert.equal(attentionAt(busy,0,35.3),undefined);
assert.equal(attentionAt(busy,1,62.3).focus,undefined);
assert.equal(attentionAt(busy,1,62.3).unplaced.kind,'message');
assert.equal(attentionAt(busy,0,29).unplaced,undefined,'rewind forgets unplaced gunfire');
assert.equal(picture(busy,1,60).size,0);
assert.equal(alertAt(busy,1,60),undefined);
const ended=observations({attn:d.attn},2,[{kind:'died',a:0,t:30}]);
assert.equal(attentionAt(ended,0,31).focus.active,false);
assert.equal(attentionAt(ended,0,31).unplaced,undefined);
assert.equal(attentionAt(ended,0,33),undefined);
assert.equal(backgroundAt(b,0,3.8),undefined);
assert.equal(backgroundAt(b,0,4),3.5);
assert.equal(backgroundAt(b,1,4),undefined);
assert.equal(backgroundAt(b,0,15),undefined);
assert.equal(backgroundAt(b,1,60),58.5);
assert.equal(backgroundAt(older,0,12),undefined);
const stopped=observations({beliefs:3,bgfire:[4,0,3.5, 18,0,17],belstop:[[0,4,7,8]]},1,[]);
assert.equal(backgroundAt(stopped,0,21),3.5);
assert.equal(picture(stopped,0,5).size,0);
assert.equal(alertAt(stopped,0,5),undefined);
assert.ok(splitRecording({...recording,prior:undefined}).pages.every(p=>p.prior===undefined));
// A fresh page contains the last active estimate per holder at its
// original timestamp. A cleared holder contributes no earlier rows.
assert.deepEqual(pages[1].prior,[2,1,8,0,0,1, 59,0,15,1,0,2]);
assert.deepEqual(pages.at(-1).prior,[59,0,15,1,0,2]);
for (const page of pages) {
  const paged=observations({...header,...page},2,[]);
  for (let t=page.from;t<=page.to;t++) for (let h=0;h<2;h++) {
    assert.equal(backgroundAt(paged,h,t),backgroundAt(b,h,t));
    assert.deepEqual(attentionAt(paged,h,t),attentionAt(b,h,t));
    assert.deepEqual(alertAt(paged,h,t),alertAt(b,h,t));
    assert.deepEqual(priorAt(paged,h,t),priorAt(b,h,t));
    assert.deepEqual(picture(paged,h,t),picture(b,h,t),'independent page at '+t);
  }
}
console.log('ok   observer isolation, expectations, reports, first sight, memory, lost contacts, rewind and paged history');

// Live person streams carry exactly the same changes as ordinary arrays.
// This fixture shares negative coordinates, half rounding and a high key
// with the Rust encoder test. Seeking back must reset the selected cursor.
{
  const original=observations({beliefs:3,
    fbel:[1,0,2,4,4,5,1, 5,0,2,-1,0,0,0],
    ebel:[37,1,4294967295,33,-4,7,32,33, 42,1,4294967295,-1,0,0,0,0]},3,[]);
  const packed=observations({beliefs:3,
    fbel_vlq:['BCFIKAFCA','',''],ebel_vlq:['','lB//////DiBHOKhBqB//////DA','']},3,[]);
  for (const h of [0,1,2,1,0]) for (const t of [0,1,4,5,36,37,41,42,37,2]) {
    assert.deepEqual(picture(packed,h,t),picture(original,h,t));
  }
  const bad=observations({beliefs:3,ebel_vlq:['','//']},2,[]);
  assert.equal(picture(bad,0,0).size,0);
  assert.throws(()=>picture(bad,1,5),/Invalid observer history/);
}
console.log('ok   individual live observation streams, window cut, rewind and observer switch');
