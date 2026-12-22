// node tools/test-playback.mjs
import assert from 'node:assert/strict';
import { TimeScale, scaleFor } from '../render/js/timeline.js';
import { PlaybackClock, pastActivity } from '../render/js/playback.js';

const clock = new PlaybackClock();
let t = 12;
for (const ms of [0, 17, 230, 991, 2050, 3000]) {
  t = clock.tick(ms, true, t, 1);
  assert.ok(Math.abs(t - 12 - ms/1000) < 1e-10);
}
clock.reset();
assert.equal(clock.tick(40000, true, 12, 1),12);
assert.equal(clock.tick(40400, true, 12, 1),12.4);
assert.equal(clock.tick(41000, true, 100, 1),100); // seek
assert.equal(clock.tick(41500, false, 100, 1),100);
assert.equal(clock.tick(44500, true, 100, 2),100);
assert.equal(clock.tick(45500, true, 100, 2),102);

const scale = new TimeScale(600);
scale.zoom(4,.2);
assert.equal(scale.at(.2),120);
scale.zoom(2,.2,.5);
assert.equal(scale.at(.5),120);
scale.zoom(100,.5);
assert.equal(scale.width,2);
scale.move(1000);
assert.equal(scale.at(1),600);
scale.move(-10);
assert.equal(scale.left,0);
scale.track(3,true);
assert.ok(scale.left<3 && scale.at(1)>3);
scale.follow = false;
const left = scale.left;
scale.track(100,true);
assert.equal(scale.left,left);
scale.track(101,false);
assert.equal(scale.at(.5),101);
scale.resize(30);
assert.equal(scale.at(1),30);
scale.fit();
assert.equal(scale.width,30);
scale.resize(3);
assert.equal(scale.width,3);
const first = {duration:40};
scaleFor(first).zoom(4,.5);
assert.equal(scaleFor({duration:40,sceneKey:first}).width,10);

const history = new Map([
  [60,{from:0,rows:[9,0,2,50,1,1]}],
  [120,{from:60,rows:[66,0,4,85,1,-1]}],
  [240,{from:180,rows:[192,0,8]}],
]);
const full = pastActivity(history,120,2);
assert.deepEqual([...full.personal],[6,1]);
assert.deepEqual([...full.vehicle],[0,1]);
assert.deepEqual([...pastActivity(history,60,2).personal],[2,1]);
const partial = pastActivity(history,240,2);
assert.equal(partial.start,180);
assert.deepEqual([...partial.personal],[8,0]);
console.log('ok  slow frames, playback gaps, anchored timeline zoom, pan, rewind and partial history');
