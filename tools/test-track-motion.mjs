// node tools/test-track-motion.mjs
import assert from 'node:assert/strict';
import { trackMotion } from '../render/js/track-motion.js';

const near = (a, b) => assert.ok(Math.abs(a-b) < 1e-10, `${a} != ${b}`);
const track = [[0,0,0,0], [1,3,0,0], [2,1,0,0], [3,1,0,Math.PI/2],
  [4,1,2,Math.PI/2], [5,1,2,0], [6,1,4,0]];
const {distance,forward,angle} = trackMotion(track, 1);
assert.deepEqual([...distance], [0,3,5,5,7,7,9]);
assert.deepEqual([...forward], [0,3,1,1,3,3,3]);
// A pivot turns opposite belts through equal arcs. Its inverse restores
// both phases, including when viewed out of order after seeking.
const left = i => forward[i] - angle[i]*1.4;
const right = i => forward[i] + angle[i]*1.4;
near(left(5),3);
near(right(5),3);
near(left(3)-left(2),-.7*Math.PI);
near(right(3)-right(2),.7*Math.PI);
near(left(4)-left(3),2);
near(right(4)-right(3),2);

// A second vehicle turns across the heading wrap while moving west.
// A full rotation accumulates rather than reversing at +/- pi.
const turns = [Math.PI-.1, .1-Math.PI, -Math.PI/2, 0, Math.PI/2, Math.PI-.1];
const rows = turns.map((h,i) => [i, 0,0,0,0,0, i ? -1 : 0,0,h,0,0]);
const wrap = trackMotion(rows,6);
near(wrap.forward[1],1);
near(wrap.angle[1],.2);
near(wrap.angle.at(-1),2*Math.PI);
assert.deepEqual(trackMotion(rows,6),wrap);
assert.equal(trackMotion([],1).distance.length,0);
console.log('Track phase checks passed.');
