// node tools/test-motion.mjs
import assert from 'node:assert/strict';
import {blendPose, stridePose, proneFit} from '../render/js/motion.js';

const close = (x,y) => assert.ok(Math.abs(x-y)<1e-6, x+' differs from '+y);
const distance = (a,b) => Math.hypot(...a.map((v,i)=>v-b[i]));
for (const run of [false,true]) {
  const stride = run ? 2.2 : 1.52;
  const stance = run ? .36 : .52;
  let previous;
  for (let i=0; i<=1000; i++) {
    const phase = i/1000, pose = {};
    stridePose(pose,phase,stride,run);
    for (const side of ['L','R']) {
      const ankle = pose['foot'+side], knee = pose['knee'+side];
      close(distance(ankle,knee),.44);
      close(distance(knee,pose['hip'+side]),.46);
      assert.ok(ankle[2] >= .0599 && pose['toe'+side][2] > 0);
      if (previous) assert.ok(distance(ankle,previous['foot'+side]) < .01);
    }
    if (phase <= stance) {
      close(pose.footL[0]+phase*stride,stance*stride/2);
      close(pose.footL[2],.06);
    }
    previous = pose;
  }
}
const initial = [9,9,0,1], final = [1,0], out = initial.slice();
for (const middle of [null,[1,1]]) {
  blendPose(out,2,initial,final,middle,0);
  assert.deepEqual(out, initial);
  blendPose(out,2,initial,final,middle,.5);
  assert.deepEqual(out, middle ? [9,9,.75,.75] : [9,9,.5,.5]);
  blendPose(out,2,initial,final,middle,1);
  assert.deepEqual(out,[9,9,1,0]);
}
console.log('ok  planted feet, limb lengths, stride continuity and posture blends');

const wall = {ax:0,ay:0,bx:15,by:0,mat:'Stone',hgt:2,th:.4};
const fit = proneFit([wall]);
close(fit(4,3,-1),-1); // clear
close(fit(16,.5,-Math.PI/2),-Math.PI/2); // beyond the end
close(fit(3,.5,0),0); // already aligned
close(Math.sin(fit(3,.5,-Math.PI/2)),0);
close(Math.sin(fit(14,-.5,Math.PI/2)),0);
close(proneFit([{...wall,mat:'Wire'}])(3,.5,-1),-1);
close(Math.cos(proneFit([{...wall,bx:0,by:15}])(-.5,3,0)),0);
console.log('ok  prone mesh clearance, endpoints, solid walls only');
