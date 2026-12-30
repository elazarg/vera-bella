// node tools/test-motion.mjs
import assert from 'node:assert/strict';
import {blendPose, crawlPose, proneFeet, stridePose, proneFit} from '../render/js/motion.js';
import {J, braceArms, courseAngle, fittedHeading, groundKnee, groundPose, pivotPose, postureChange, posturePath,
        steerStride, travelState, turnPlan} from '../render/js/locomotion.js';
import {sampleAt} from '../render/js/query.js';
import {decodeTracks,motionShots} from '../render/js/tracks.js';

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

// Replay snapshots exercise the same world-space support plan as the 3D viewer.
const deg = Math.PI/180;
const wrap = a => Math.atan2(Math.sin(a),Math.cos(a));
function recording(headings,hz=1) {
  const ns = headings.length;
  return {np:1, ns, hz, FA:headings.map(a=>a*deg), shotsBy:[[]],
    T:headings.map((_,i)=>i/hz), X:headings.map(()=>3), Y:headings.map(()=>.5),
    K:new Int32Array(ns), D:new Float32Array(ns)};
}
function plan(M,t,cls) {
  const [i,j,u] = sampleAt(M,t);
  const f = M.FA[i]+wrap(M.FA[j]-M.FA[i])*u;
  return turnPlan(M,0,i,t,cls,f,null);
}
// Compare a seek that lands mid-turn and mid-descent with uninterrupted
// playback. The pre-cut context must never expand the public time range.
for (const keyed of [false,true]) {
  const meta = keyed ? {track_err_m:.1} : {};
  const frame = (t,x,yaw,posture) => ({t,p:[0,x,0,yaw,posture,5]});
  const still = t => ({t,p:[]});
  const history = [frame(0,200,0,0),frame(54,50,0,0),still(55),still(56),still(57),
    frame(58,0,0,0),frame(59,0,2,0),frame(60,0,29,2)];
  const future = [frame(61,0,31,2),still(62),frame(63,0,32,2),still(64)];
  const full = {np:1,shotsBy:[[59.92,63]]}, live = {np:1,shotsBy:[[63]]};
  decodeTracks(full,{frames2:history.concat(future),meta});
  decodeTracks(live,{frames2:[frame(60,250,29,2),...future],meta,distances:[5],motion_history:history});
  motionShots(live,{rows:[54,0,-1,59.92,0,1]});
  assert.equal(live.T[0],60);
  assert.deepEqual(live.shotsBy,[[63]]);
  assert.deepEqual(live.motion.shotsBy,full.shotsBy);
  assert.equal(live.motion.T[live.motion.offset],60);
  for (const t of [60.02,60.4,60.88,61.1,60.02]) {
    const pose = m => {
      const [s] = sampleAt(m,t);
      return [plan(m,t,2),postureChange(m,0,s,t,2),courseAngle(m,0,s,t,0)];
    };
    assert.deepEqual(pose(live.motion),pose(full));
  }
  assert.throws(()=>decodeTracks({np:1},{frames2:future,motion_history:history,meta}),/different time/);
}
const boots = {};
proneFeet(boots);
function pivot(low,p) {
  const D = new Float64Array(23*3);
  for (let k=0;k<2;k++) {
    const sign = k ? -1 : 1;
    D.set(low ? [-.22,.1*sign,.13] : [0,.1*sign+.018,.925],3*(J.hipL+k));
    D.set(low ? (k ? boots.footR : boots.footL) : [.13*sign,.153*sign,.06],3*(J.footL+k));
    D.set(low ? (k ? boots.toeR : boots.toeL) : [.13*sign+.13,.153*sign,.04],3*(J.toeL+k));
    D.set([.22,.2*sign,.2],3*(J.shL+k));
    D.set([k ? .38 : .45,.26*sign,.05],3*(J.elL+k));
    D.set(k ? [.36,-.12,.2] : [.68,.02,.16],3*(J.hL+k));
  }
  D.set([.2,-.13,.22,1.2,-.04,.26],J.gun0*3);
  if (low) braceArms(D);
  pivotPose(D,low ? 2 : 0,p,low);
  assert.ok(D.every(Number.isFinite));
  return Array.from({length:23},(_,i)=>{
    const [x,y,z] = D.subarray(3*i,3*i+3);
    return [x*Math.cos(p.face)-y*Math.sin(p.face),x*Math.sin(p.face)+y*Math.cos(p.face),z];
  });
}
for (const low of [false,true]) for (const sign of [-1,1]) {
  const m = recording([0,112*sign,0,0,0]);
  let last, previous, lift=0, twist=0;
  for (let j=0;j<=2600;j++) {
    const p=plan(m,j/1000,low ? 2 : 0), joints=pivot(low,p);
    if (last) {
      assert.ok(Math.abs(wrap(p.face-last.face))<.008);
      const drift = k => distance(previous[J.footL+k],joints[J.footL+k]);
      assert.ok(Math.min(drift(0),drift(1))<.0001,'one foot remains planted');
      if (low) assert.ok(Math.min(previous[J.elL][2],previous[J.elR][2])<=.051);
    }
    for (let k=0;k<2;k++) {
      assert.ok(Math.abs(distance(joints[J.kneeL+k],joints[J.hipL+k])-.46)<.023);
      assert.ok(Math.abs(distance(joints[J.kneeL+k],joints[J.footL+k])-.44)<.023);
      if (low) assert.ok(distance(joints[J.elL+k],joints[J.hL+k])<.36);
      lift = Math.max(lift,joints[J.toeL+k][2]);
    }
    twist = Math.max(twist,Math.abs(p.hips));
    last=p; previous=joints;
  }
  assert.ok(lift>.07 && twist>.16);
  const snapshot=plan(m,1.18,low ? 2 : 0);
  plan(m,2.36,low ? 2 : 0);
  assert.deepEqual(plan(m,1.18,low ? 2 : 0),snapshot);
}
// A one-key glance still matters at the live simulator's 1 Hz. A look is
// not a change of course. An actual reversal or a firing stance must stay.
for (const cls of [0,2]) {
  const small = recording([0,30,0,0]);
  const glance = plan(small,1,cls);
  assert.ok(Math.abs(glance.face+glance.hips)<7*deg && glance.head>9*deg);
  const moving = recording([0,30,0,0]);
  moving.D.set([0,1,2,2]);
  assert.ok(plan(moving,1,cls).face>25*deg);
  const shot = recording([0,90,0,0]);
  shot.shotsBy[0]=[1];
  const aim = plan(shot,1,cls);
  close(wrap(aim.face+aim.weapon-90*deg),0);
  assert.ok(aim.face>63*deg);
  const sweep = recording([0,90,0,90,0,90,0]);
  const left = plan(sweep,2,cls), right = plan(sweep,3,cls);
  assert.ok(right.face > left.face && right.face-left.face < 33*deg);
  assert.ok(Math.abs(left.hips+left.face-right.hips-right.face)<12*deg);
}
const quick = recording([45,202.5,202.5,45,45,45,45],5);
for (let i=0;i<=120;i++) assert.ok(Math.abs(plan(quick,i/100,2).face-45*deg)<.59);
quick.shotsBy[0].push(.23);
const release = plan(quick,.23,2);
close(wrap(release.face+release.weapon-202.5*deg),0);
const crossing = recording([350,10,10,10]);
assert.ok(Math.abs(wrap(plan(crossing,.5,0).face))<.1);
const nearWall = recording([-89,-91]);
const tangent = u => fittedHeading(nearWall,0,0,1,u,fit);
close(wrap(tangent(1)-tangent(0)),0);
assert.ok(Math.abs(wrap(tangent(.501)-tangent(.499))) < .01);
console.log('ok  bilateral planted pivots, prone bracing, glances, shot lock and wall tangents');

const level = recording([0,0,0,0,0]);
level.K.set([0,2,2,0,0]);
assert.equal(postureChange(level,0,1,1.35,2).from,0);
assert.equal(postureChange(level,0,3,3.35,0).from,2);
const depart = recording([247.5,50.625,50.625]);
depart.K.set([2,2+64,2+64]);
depart.D.set([0,.2,.6]);
close(postureChange(depart,0,1,1,2,'crawl').u,0);
assert.ok(Math.abs(wrap(plan(depart,1.001,2).face-plan(depart,.999,2).face))<.01);
const path = [[0],[1],[1],[2],[3]], sample = [0];
for (let i=0;i<=100;i++) {
  posturePath(sample,path,i/100);
  if (i>=25 && i<=50) close(sample[0],1);
  assert.ok(sample[0]>=0 && sample[0]<=3);
}
assert.equal(travelState({speed:3,posture:2,pace:4,status:0},0).stance,0);
const crawl = () => ({pelvis:[-.2,0,.14],chest:[.2,0,.2],head:[.42,0,.3],
  hipL:[-.22,.1,.13],hipR:[-.22,-.1,.13],shL:[.22,.2,.2],shR:[.22,-.2,.2],
  hL:[.68,.02,.16],hR:[.36,-.12,.2]});
level.X[1]=2;
const retreat = courseAngle(level,0,0,0,0);
close(Math.abs(retreat),Math.PI);
for (let i=0;i<=48;i++) {
  const c=crawl(), phase=i/100;
  crawlPose(c,phase,.9);
  close(c.toeL[0]+.9*phase,-.61);
  close(c.toeL[1],.295);
  close(c.toeL[2],.066);
  close(c.elR[0]+.9*phase,.538);
  const D=new Float64Array(69), P={};
  stridePose(P,phase,1.52,false);
  for (const name in P) D.set(P[name],J[name]*3);
  steerStride(D,retreat);
  close(D[J.footL*3]-phase*1.52,-.26*1.52);
}
console.log('ok  stance keys, opposite crawl contacts and retreat stride');

// A prone figure on a plane keeps the same clearance measured along the
// normal, even after turning. Exercise both grounded and recovering limbs.
const joint = (D,j) => D.slice(3*j,3*j+3);
for (const side of ['L','R']) {
  const a=boots['foot'+side], b=boots['toe'+side];
  assert.ok(a[2]<.08 && b[2]<.06 && b[0]<a[0] && Math.abs(b[1])>Math.abs(a[1])+.1);
  assert.ok(Math.abs(distance(a,b)-.13)<.006);
}
for (const phase of [-1,.08,.34,.57,.8]) {
  const p=crawl(), D=new Float64Array(69);
  if (phase<0) Object.assign(p,boots);
  else crawlPose(p,phase,.9);
  for (const name in p) D.set(p[name],J[name]*3);
  groundKnee(D,0,1,.079); groundKnee(D,1,-1,.079);
  const t={cell:4,nx:2,ny:2,height:[3,3.5,2.25,2.75]}, ex=1.6, scale=1.1;
  const z=2.875*ex, gx=.125*ex, gy=-.1875*ex;
  for (const yaw of [0,.6,-1.4,Math.PI]) {
    const placed=D.slice(), cut=D.slice();
    groundPose(placed,t,ex,2,2,z,yaw,scale,1);
    groundPose(cut,t,ex,2,2,z-.5,yaw,scale,1);
    assert.deepEqual(cut,D,'preserve the floor of a dug position');
    const c=Math.cos(yaw), s=Math.sin(yaw);
    for (const j of Object.values(J)) {
      const [x,y,h]=joint(placed,j);
      close((h-gx*(x*c-y*s)-gy*(x*s+y*c))/Math.hypot(gx,gy,1),D[3*j+2]);
      close(distance(joint(placed,j),joint(placed,J.pelvis)),distance(joint(D,j),joint(D,J.pelvis)));
    }
  }
}
// At the diagonal of a non-planar cell, bilinear height is 10 cm above
// the drawn triangle. Each kneeling support straddles a different facet.
{
  const t={cell:4,nx:2,ny:2,height:[0,0,0,.4]}, D=new Float64Array(69);
  D[J.pelvis*3+2]=.545;
  D.set([.43,.16,.06],J.footL*3);
  D.set([-.07,-.15,.071],J.kneeR*3);
  D.set([-.54,-.238,.07],J.toeR*3);
  const off=D.slice();
  groundPose(off,t,1,2,2,.1,0,1,0);
  assert.deepEqual(off,D);
  groundPose(D,t,1,2,2,.1,0,1,1);
  close(D[J.footL*3+2]+.1,.06+.059);
  close(D[J.kneeR*3+2]+.1,.071);
  close(D[J.toeR*3+2]+.1,.07);
}
console.log('ok  low poses, boot splay, transverse slopes, terrain facets and dug floors');
