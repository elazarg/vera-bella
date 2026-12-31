// node tools/test-stride.mjs
import assert from 'node:assert/strict';
import { fittedStride, soleHeight } from '../render/js/stride.js';
import { stridePose } from '../render/js/motion.js';

// Match the viewer's linear interpolation between cached poses.
function sample(solver, running, phase) {
  const n=solver===stridePose?16:32, q=phase*n, i=Math.floor(q), t=q-i;
  const a={}, b={}, stride=running?2.2:1.52;
  solver(a,i%n/n,stride,running);
  solver(b,(i+1)%n/n,stride,running);
  for(const key in a) a[key]=a[key].map((x,j)=>x+(b[key][j]-x)*t);
  return a;
}
const distance=(a,b)=>Math.hypot(...a.map((x,i)=>x-b[i]));
const pitch=(foot,toe)=>Math.atan2(toe[2]-foot[2],toe[0]-foot[0]);
for(const run of [false,true]){
  let sink=0, drift=0, bone=0, jump=0;
  let prev=sample(fittedStride,run,0);
  for(let i=1;i<=1024;i++){
    const phase=i/1024, pose=sample(fittedStride,run,phase);
    for(const side of ['L','R']){
      const u=(phase+(side==='R'?.5:0))%1;
      const hip=pose['hip'+side], knee=pose['knee'+side], foot=pose['foot'+side];
      const angle=pitch(foot,pose['toe'+side]), s=Math.sin(angle), c=Math.cos(angle);
      sink=Math.max(sink,soleHeight(s,c)-foot[2]);
      bone=Math.max(bone,Math.abs(distance(hip,knee)-.46),Math.abs(distance(knee,foot)-.44));
      jump=Math.max(jump,distance(foot,prev['foot'+side]));
      if(u<(run?.31:.58)){
        const x=foot[0]+(s>0?-.06:.17)*(c-1)+.055*s;
        drift=Math.max(drift,Math.abs(x-(run?2.2:1.52)*((run?.18:.26)-u)));
      }
    }
    prev=pose;
  }
  console.log(run?'run':'walk',{sink,drift,bone,jump});
  assert.ok(sink<.01 && drift<.01 && bone<.01 && jump<.012);
}

// Left boot pitch in milliradians, seventh running stride, excluded
// from the fit. Regenerate with tools/fit-stride.py <ExpData> --reference.
const reference=[437, 449, 390, 185, 12, -27, -45, -64, -107, -210, -374, -590, -832, -1046, -1175, -1278, -1425, -1604, -1749, -1799, -1795, -1757, -1651, -1478, -1269, -1033, -784, -535, -292, -73, 115, 275];
function error(solver){
  return reference.reduce((sum,mrad,i)=>{
    const p=sample(solver,true,i/reference.length);
    return sum+Math.abs(pitch(p.footL,p.toeL)-mrad/1000);
  },0)/reference.length*180/Math.PI;
}
const old=error(stridePose), fitted=error(fittedStride);
console.log('Mean absolute boot pitch error in degrees',{old,fitted});
assert.ok(fitted<old/2);
