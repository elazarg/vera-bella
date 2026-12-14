#!/usr/bin/env node
import assert from 'node:assert/strict';
import { groundMoving, openingCenter, personAt } from '../render/js/query.js';

function moving(status, posture, pace, speed) {
  const k = posture | status << 2 | pace << 6;
  const model = { np: 1, K: [k, k], T: [0, 1], X: [0, speed], Y: [0, 0],
    FA: [0, 0], A: [0, 0], D: [0, speed] };
  return groundMoving(personAt(model, 0, 0, 1, 0.5));
}
assert.equal(moving(2, 2, 1, 0.12), true);
assert.equal(moving(2, 2, 1, 0), true);
assert.equal(moving(2, 2, 0, 0), false);
assert.equal(moving(3, 2, 1, 1), false);
assert.equal(moving(0, 0, 2, 1.5), true);
assert.equal(moving(0, 0, 0, 0.02), false);

const delayed = { meta: { attacker: 1, objective: [9, 12] }, np: 3, ns: 2, T: [1, 2],
  persons: [{ side: 0 }, { side: 1 }, { side: 1 }],
  X: [4, 6, NaN, 4, 6, 8], Y: [2, 3, NaN, 2, 3, 5] };
assert.deepEqual(openingCenter(delayed), [6, 3]);
delayed.X[1] = delayed.Y[1] = NaN;
assert.deepEqual(openingCenter(delayed), [4, 2]);
delayed.X[0] = delayed.Y[0] = NaN;
assert.deepEqual(openingCenter(delayed), delayed.meta.objective);
