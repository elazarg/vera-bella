#!/usr/bin/env node
import assert from 'node:assert/strict';
import { siteFrom, sites } from '../render/js/atlas.js';
import {
  battle, campaignOf, conflictOf, firstPass, groupRuns, hasBackground, matchesCollection,
  setupKey, setupName, setups,
} from '../render/js/battle-index.js';

const site = {
  date:19440229, name:'Town', region:'Coast', campaign:'Winter', lat:50, lon:-5,
  scope:'An approximate crossing.', source:'https://example.com/crossing#note',
};
assert.equal(siteFrom(site).label,'29 Feb 1944');
for (const change of [{date:19000229},{date:19441301},{date:19440100},{date:19441131},{date:'19440101'},
    {lat:91},{lat:null},{lon:-181},{lon:NaN},{scope:' '},{name:''},{region:7},{campaign:null},
    {source:'javascript:bad()'},{source:'https://a:b@example.com'},{source:'broken'}]) {
  assert.equal(siteFrom({...site,...change}),undefined,JSON.stringify(change));
}
assert.equal(sites.get('lanzerath'),sites.get('lanzerath-real'));
assert.equal(sites.get('lanzerath-farms'),sites.get('lanzerath-real'));
const live = (scenario,seed=1,variant='')=>({pack:{id:'1944'},scenario,sim:{pending:true},seed,variant});
const run = (scenario,seed,variant='')=>({...live(scenario,seed,variant),sim:undefined});
const rows = [
  live('lanzerath',2),live('lanzerath-real'),live('lanzerath-real',2),live('lanzerath'),
  live('jungle-patrol-night'),live('jungle-patrol-day'),live('jungle-patrol-dusk'),
  live('game',2,'Timed'),live('game'),live('game',2),{...live('game'),pack:{id:'other'}},live('lanzerath-farms'),
];
const groups = [...groupRuns(rows).values()];
assert.deepEqual(groups,[[11,1,2,3,0],[5,6,4],[8,9,7],[10]]);
assert.deepEqual(setups(groups[0].map(i=>rows[i])).map(e=>e.scenario),['lanzerath-farms','lanzerath-real','lanzerath']);
assert.deepEqual(setups(groups[1].map(i=>rows[i])).map(setupName),['Day','Last light','Night']);
assert.equal(setupKey(rows[0]),setupKey(rows[3]));
assert.notEqual(setupKey(rows[0]),setupKey(rows[1]));
assert.equal(battle(rows[0]),battle(rows[1]));
assert.equal(campaignOf(rows[0]),'The Ardennes');
assert.equal(campaignOf(live('el-firdan-no-missiles')),'October War');
assert.equal(hasBackground('el-firdan-no-missiles'),true);
assert.equal(hasBackground('lanzerath'),false);
// Keep independent recording variants, including their own chapter menus.
const recordings=[run('lanzerath',2),run('lanzerath-real',1),run('lanzerath',1),
  run('lanzerath',1,'other'),run('el-firdan-no-missiles',1),run('el-firdan',1)];
assert.deepEqual([...groupRuns(recordings).values()],[[2,0],[1],[3],[5,4]]);
const first = {...live('example'),site:siteFrom(site),shelf:'real',era:'1944',status:'wip'};
first.campaign=campaignOf(first);
assert(firstPass(first));
assert(!firstPass({...first,status:'ready'}));
assert(!firstPass({...first,site:sites.get('lanzerath')}));
assert.match(conflictOf(first),/WW2/);
for(const id of ['first','all','campaign:Winter','1944']) assert(matchesCollection(first,id));
for(const id of ['other','campaign:Coast','1914']) assert(!matchesCollection(first,id));
console.log('ok   dated sites, source links, live setup order, recording variants, campaigns and first passes');
