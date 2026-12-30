#!/usr/bin/env node
import assert from 'node:assert/strict';
import { roster, vehicleRoster, filterRoster, displaySides, unitReportAt, inSquareOutline } from '../render/js/roster.js';

const rows = roster({
  meta:{sides:['French','British']}, units:[{name:'1ère compagnie'},{name:'Horse'}],
  persons:[
    {name:'SquadLeader 0',side:0,unit:0,weapon:'MAC 31'},
    {name:'Volunteer',side:1,unit:1,weapon:'Carbine'},
    {name:'Captain 1',side:0,unit:0},
  ],
});
rows[0].states = ['active','wounded','pinned'];
rows[1].states = ['captive'];
rows[2].states = ['active'];
const ids = (q,s='',state)=>filterRoster(rows,q,s,state).map(p=>p.id);
assert.deepEqual(ids('','','active'),[0,2]);
assert.deepEqual(ids('','0','wounded'),[0]);
assert.deepEqual(ids('','0','pinned'),[0]);
assert.deepEqual(ids('carbine','1','captive'),[1]);
assert.deepEqual(ids('carbine','0','captive'),[]);
assert.deepEqual(ids('#1','','active'),[]);
assert.deepEqual(ids('1ere','0','down'),[]);
assert.deepEqual(ids('1'),[1]);
assert.deepEqual(ids('#1 carbine'),[1]);
assert.deepEqual(ids('1ere french'),[0,2]);
assert.deepEqual(ids('squad leader 31'),[0]);
assert.deepEqual(ids('SquadLeader'),[0]);
assert.deepEqual(ids('','0'),[0,2]);
assert.deepEqual(ids('   '),[0,1,2]);
assert.deepEqual(ids('Carbine','0'),[]);
assert.deepEqual(ids('#9'),[]);
const tracked = vehicleRoster({meta:{sides:['France','Germany']},platforms:[
  {name:'Pak 36',side:1,type:'3.7 cm',class:'towed_gun'},
  {name:'2e Cie 2',side:0,type:'Renault R35',class:'tank'},
]});
tracked[0].states = ['remaining'];
tracked[1].states = ['lost'];
assert.deepEqual(filterRoster(tracked,'','','lost'),[tracked[1]]);
assert.deepEqual(filterRoster(tracked,'#1','','remaining'),[]);
assert.deepEqual(filterRoster(tracked,'renault #1','0'),[tracked[1]]);
assert.deepEqual(filterRoster(tracked,'towed gun',''),[tracked[0]]);
assert.deepEqual(filterRoster(tracked,'#0','0'),[]);
assert.deepEqual(vehicleRoster({}),[]);
const meta = {pack:'napoleonic',scenario:'quatre-bras-1815',sides:['British army','Armée de Naples']};
const units = [{name:'5e Lanciers',parent:-1,army:'french',side:1}];
const sideNames = displaySides(meta,units);
assert.deepEqual(sideNames,['British army','French · 5e Lanciers']);
assert.equal(meta.sides[1],'Armée de Naples');
assert.equal(displaySides({...meta,scenario:'maida-1806'},units),meta.sides);
assert.equal(displaySides({...meta,pack:'other'},units),meta.sides);
assert.deepEqual(displaySides(meta,units.concat(units)),meta.sides);
assert.deepEqual(displaySides(meta,[]),meta.sides);
assert.deepEqual(displaySides({...meta,sides:['British','France']},units),['British','France']);
assert.equal(displaySides({...meta,scenario:'quatre-bras-1815-69th'},
  [{...units[0],name:'8e Cuirassiers'}])[1],'French · 8e Cuirassiers');
const french = roster({meta,units,sideNames,persons:[{unit:0,side:1,name:'Trooper 0'}]});
assert.equal(filterRoster(french,'French Lanciers','1').length,1);
assert.equal(filterRoster(french,'Naples','1').length,0);
const forms = new Map([[2, [
  {t:10, state:'square_forming'}, {t:12, state:'square'}, {t:31, state:''},
]]]);
assert.equal(unitReportAt(forms, 2, 9.9), null);
assert.deepEqual(unitReportAt(forms, 2, 15), {t:12, state:'square'});
assert.equal(unitReportAt(forms, 2, 31), null);
assert.equal(unitReportAt(forms, 2, 10).state, 'square_forming');
assert.equal(unitReportAt(forms, 3, 15), null);
const able = {x:10, y:9, status:1, nerve:0, ooa:0};
assert.ok(inSquareOutline(able, {t:15}, 14.9));
assert.ok(!inSquareOutline(able, {t:15}, 15));
for (const state of [{nerve:3},{ooa:1},{status:2},{x:NaN}]) {
  assert.ok(!inSquareOutline({...able,...state}, undefined, 14.9));
}
console.log('test-roster: sides, states, names, units, weapons and exact IDs passed');
