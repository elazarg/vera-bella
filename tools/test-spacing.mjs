#!/usr/bin/env node
import assert from 'node:assert/strict';
import { measureSpacing, penetration, torso } from './measure-spacing.mjs';

const body = (x=0,y=0,post=0,f=0) => torso(x,y,f,post);
function near(a,b) { assert.ok(Math.abs(a-b) < 1e-6,a+' != '+b); }

// Upright shoulders are wider across than along the heading. Going prone
// reverses the long axis. Test touching end caps, crossings and symmetry.
near(penetration(body(),body(0,.35)),0);
near(penetration(body(),body(.22)),0);
near(penetration(body(0,0,1),body(.22,0,1)),0);
near(penetration(body(0,0,2),body(.64,0,2)),0);
near(penetration(body(0,0,2),body(0,.32,2)),0);
near(penetration(body(0,0,2),body(.1,.1,2,Math.PI/2)),.32);
near(penetration(body(0,0,2),body(0,0,2,Math.PI)),.32);
const a = body(.23,-.1,2,.73), b = body(-.17,-.15,1,2.5);
near(penetration(a,b),penetration(b,a));
near(penetration(a,b),penetration(body(.1,.23,2,.73+Math.PI/2),body(.15,-.17,1,2.5+Math.PI/2)));

const key = (id,dx=0,dy=0,state=0,f=0) => [id,dx,dy,f,state,20];
function recording(np, times, changes) {
  return {persons:Array.from({length:np},() => ({side:0})),meta:{hz:2},
    frames2:times.map((t,i) => ({t,p:changes[i]?.flat() || []}))};
}
const times = [0,.5,1,1.5,2];
const rank = recording(3,times,[[key(0,-1),key(1,1),key(2,-1,2)]]);
rank.persons[2].side = 1;
let r = measureSpacing(rank);
assert.equal(r.contact_pair_s,6);
assert.equal(r.deep_pair_s,2); // only #0 and #2, side by side across the line of travel
assert.equal(r.deep_same_side_s,0);
assert.equal(r.active_person_s,6);
assert.equal(r.distance_m,0);
assert.equal(r.reversals_per_100m,null);
const turn=recording(2,times,[[key(0),key(1,6)],[key(0,2)],[key(0,-2)],[key(0,0,3)],[key(0,0,-1)]]);
const back=measureSpacing(turn);
assert.equal(back.distance_m,.8);
assert.equal(back.course_reversals,1);
assert.equal(back.reversals_near_1m,1);
assert.equal(measureSpacing(recording(1,[0,.5,2],[[key(0)],[key(0,4)],[key(0,-4)]])).course_reversals,0);
assert.equal(r.mean_neighbours_1m,2);
assert.equal(r.peak_neighbours_1m,2);
assert.equal(r.episodes.sustained,1);
assert.equal(r.stationary_sustained_pair_s,2);
assert.deepEqual(r.longest[0].pair,[0,2]);
assert.equal(r.longest[0].span_s,2);

// Negative coordinates and shared grid edges, including the 1 m density boundary.
const cross = recording(2,times,[[key(0),key(1,-10)], [key(1,5)], [key(1,5)], [key(1,5)], [key(1,5)]]);
r = measureSpacing(cross);
assert.deepEqual(r.episodes,{sustained:0, passage:1, other:0});
assert.equal(r.deep_pair_s,.5);
assert.equal(r.mean_neighbours_1m,1);
cross.frames2[3].p = key(1,-5);
assert.equal(measureSpacing(cross).episodes.passage,0); // doubled back

// Missing samples break runs. Weight short end intervals by their actual length.
const sparse = recording(2,[1,1.5,6,6.2],[[key(0),key(1,4,0,2)],[key(0,0,0,2)]]);
r = measureSpacing(sparse);
assert.equal(r.span_s,5.2);
assert.equal(r.covered_s,1.2);
assert.equal(r.deep_prone_s,.95);
assert.equal(r.deep_mixed_s,0);
assert.deepEqual(r.episodes,{sustained:0, passage:0, other:2});
const thin = recording(2,[0,.5,1],[[key(0),key(1,-5)],[],[key(1,10)]]);
thin.meta.track_err_m = .3;
assert.equal(measureSpacing(thin).deep_pair_s,.5); // decoded midpoint of two sparse keys

// Inactive, unseen, treatment and travel states all share the same physical root.
const hidden = recording(14,times,[[key(0,0,0,4),key(1,0,0,8),key(2,0,0,12),
  key(3,0,0,1<<17),key(4,0,0,5<<10), ...Array.from({length:8},(_,i)=>key(i+5))]]);
hidden.platforms = [{crew:[['driver',5]]},{crew:[]}];
hidden.pstat = [[1,1,0,[6]]];
hidden.horses = [[7],[8]];
hidden.hstat = [[.5,8,0,0,1]];
hidden.care = [{carrier:9,patient:10,pickup_s:0,release_s:null}];
hidden.prisoners = [{t:0,person:11}];
hidden.airlift = {patient:12,events:[[0,'Boarded']]};
r = measureSpacing(hidden);
assert.equal(r.active_person_s,2); // wounded but active #0
assert.equal(r.deep_pair_s,0);
assert.equal(r.peak_neighbours_1m,0);

// Two overlapping carry records, an unseated passenger and a late arrival.
const transitions = recording(4,times,[[key(0),key(1),key(2)],[],[],[],[key(3)]]);
transitions.care = [{carrier:0,patient:1,pickup_s:0,release_s:1},
  {carrier:2,patient:1,pickup_s:.5,release_s:1.5}];
transitions.platforms = [{crew:[]}];
transitions.pstat = [[.5,0,0,[2]], [1,0,0,[-1]]];
transitions.horses = [[0]];
transitions.hstat = [[0,0,1,0,1],[1,0,1,4,1]];
r = measureSpacing(transitions);
assert.equal(r.active_person_s,3); // active counts at samples [0,0,1,3,4]
assert.equal(r.deep_pair_s,3);
assert.equal(r.episodes.other,6);
assert.deepEqual(measureSpacing(transitions),r);
assert.throws(() => measureSpacing({}),/standalone/);
assert.throws(() => measureSpacing(recording(1,[1,1],[])),/sample time/);
assert.throws(() => measureSpacing({...rank,meta:{hz:-2}}),/sample rate/);
console.log('Spacing audit passed · torso projections, density, sample intervals, movement and exclusions');
