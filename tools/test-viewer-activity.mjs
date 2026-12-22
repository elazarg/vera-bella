// node tools/test-viewer-activity.mjs
import assert from 'node:assert/strict';
import { actionSpans, actionStep } from '../render/js/activity.js';
const model = {duration:900, shots:[100,0,0,0,0,0,1], pshotsRaw:[[150],[160]], hits:[],
  events:[{t:168,kind:'down'}], moments:[{t:520,kind:'surrender'}]};
model.watch = {spans:actionSpans(model)};
assert.deepEqual(model.watch.spans, [{start:85,end:213},{start:505,end:565}]);
assert.deepEqual(actionStep(model, 0, 1), {time:85});
assert.deepEqual(actionStep(model, 212, 216), {time:505});
assert.deepEqual(actionStep(model, 564, 567), {time:565,pause:true});
assert.deepEqual(actionStep(model, 650, 652), {time:652});
const live = {...model, session:{}, ns:2, T:[0,680]};
assert.deepEqual(actionStep(live, 564, 567), {time:665});
assert.deepEqual(actionStep(live, 665, 667), {time:667});
live.watch = {spans:[]};
live.T[1] = 120;
assert.deepEqual(actionStep(live, 0, 1), {time:105});
assert.deepEqual(actionStep({...model,watch:{spans:[]}}, 0, 1), {time:1});
console.log('ok  action starts, gaps, later activity, quiet tails and live buffer limits');
