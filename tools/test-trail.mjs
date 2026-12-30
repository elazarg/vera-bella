#!/usr/bin/env node
// Movement evidence is limited to the displayed part of one track.
import assert from 'node:assert/strict';
import { movement, metres } from '../render/js/trail.js';

const T = [10,11,13,17,20,24,32];
const path = {
  np:2, ns:T.length, T:Float64Array.from(T),
  X:Float32Array.from([0,NaN, 3,NaN, 3,100, 0,110, 0,NaN, 0,125, 0,127]),
  Y:Float32Array.from([0,NaN, 0,NaN, 4,1,   4,1,   0,NaN, 0,2,   0,2]),
};
const roundTrip = movement(path,0,32,60);
assert.equal(roundTrip.start,10);
assert.equal(roundTrip.end,32);
assert.equal(roundTrip.distance,14);
assert.equal(roundTrip.displacement,0);
assert.deepEqual(roundTrip.bounds,[0,0,3,4]);
assert.deepEqual([roundTrip.stillAt,roundTrip.longest],[20,12]);
assert.equal(movement(path,0,9,60),null);
assert.equal(movement(path,-1,13,60),null);
assert.equal(movement(path,0,NaN,60),null);
assert.equal(movement(path,1,12,60),null); // interpolating before arrival
assert.equal(movement(path,1,13,60).points.length,1);
assert.equal(movement(path,1,13,60).distance,0);
assert.equal(movement(path,1,20,60),null);
assert.equal(movement(path,1,23,60),null);
const gap = movement(path,1,28,60);
assert.equal(gap.start,24);
assert.equal(gap.distance,1);
const clipped = movement(path,0,15,3);
assert.deepEqual(clipped.points, [
  {t:12,x:3,y:2,distance:0},
  {t:13,x:3,y:4,distance:2},
  {t:15,x:1.5,y:4,distance:3.5},
]);
assert.equal(clipped.displacement,2.5);
assert.equal(clipped.stillAt,null);
assert.equal(movement(path,1,16,2).distance,5);
assert.equal(movement(path,1,16,2).points.length,2);
assert.equal(movement(path,0,40,5).end,32);
assert.equal(movement(path,0,40,5).longest,5);
assert.equal(metres(.01),'<0.1 m');
assert.equal(metres(12.313),'12.3 m');
assert.equal(metres(121.01),'121 m');
console.log('test-trail: movement windows, gaps, stays and returns passed');
