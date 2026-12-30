#!/usr/bin/env node
// node tools/test-opening.mjs
import assert from 'node:assert/strict';
import { columnFrame, formationKeys, tankOpening } from '../render/js/opening.js';
const tankKeys=(...args)=>tankOpening(...args).keys;

const anchor=[300,160], goal=[742,540];
const close=[[297,162],[304,160],[302,161],anchor];
const wing=[[1100,300],[1000,90],[1000,102]];
const split=[...close,...wing];

for (const [width,height,limit] of [[1366,768,460],[390,844,203],[2200,638,152],[412,732,55]]) {
  const focal=Math.max(width*.52,Math.min(1.24*height,1.12*width));
  const view={width,height,focal,limit};
  for (const maker of [formationKeys,tankKeys]) {
    // Aim at people, not the mean of two groups a valley apart.
    const keys=group=>maker(view,anchor,group,goal);
    assert.deepEqual(keys(split),keys(close));
    assert.deepEqual(keys([]),keys([anchor]));
    // Keep a real subject beneath the controls, including at a map edge.
    for (let i=0;i<16;i++) {
      const angle=i*Math.PI/8, c=Math.cos(angle), s=Math.sin(angle);
      const column=Array.from({length:13},(_,j)=>[anchor[0]+c*j*10,anchor[1]+s*j*10]);
      const frames=maker(view,anchor,column,[anchor[0]-240*s,anchor[1]+240*c]);
      let last=-1;
      for (const frame of frames) {
        assert.ok(frame.length===7 && frame.every(Number.isFinite));
        const [time,range,yaw,pitch,dx,dy]=frame;
        assert.ok(time>last && range>0);
        last=time;
        const theta=yaw*Math.PI/180, tilt=pitch*Math.PI/180;
        const right=dx*Math.cos(theta)+dy*Math.sin(theta);
        const forward=dy*Math.cos(theta)-dx*Math.sin(theta);
        const scale=focal/(Math.min(limit,range)-Math.cos(tilt)*forward);
        assert.ok(Math.abs(right)*scale<.3*width);
        assert.ok(Math.abs(forward)*Math.sin(tilt)*scale<.19*height);
      }
    }
  }
  const column=tankKeys(view,anchor,close,goal);
  assert.ok(column[0][1]<60 && column.at(-1)[1]>column[0][1]);
}
const laptop={width:1366,height:768,focal:952,limit:440};
const pair=tankOpening(laptop,[725,1195],[[725,1195,1],[860,1363,0],[2949,1175,7]],[2500,1000]);
assert.deepEqual(pair.ids,[0]);
const [,distance,yaw]=pair.keys.at(-1);
const moved=columnFrame(laptop,[998,1196],[[1071,1313]],yaw*Math.PI/180,distance);
assert.ok(moved.key[1]>=distance);
assert.notDeepEqual(moved.key.slice(4,6),pair.keys.at(-1).slice(4,6));
assert.ok(moved.key.every(Number.isFinite));
console.log('ok   aerial openings retain the subject across rotations and aspect ratios');
