#!/usr/bin/env node
import assert from 'node:assert/strict';
import { checkRecording, horseContactIndex, latestHorseContacts } from '../render/js/recording.js';

const persons=[{side:1,name:'Trooper'},{side:0,name:'Private'},{side:0,name:'Officer'},{side:1,name:'Lancer'}];
const horses=[[0],[3]];
const event=(t,who,fall=false)=>[t,'horse',who,-1,persons[who].name+': '+
  (fall?'struck by a falling horse':'ridden down')+' at 4.3 m/s (in his place in square)'];
const first={t:5.001,person:1,rider:0,falling:false,speed_m_s:4.31,posture:'Standing',
  in_square:true,broken:false,reloading:true,person_at:[1,1],horse_at:[2,1],facing_offset_rad:2};
const second={...first,person:2,posture:'Kneeling'};
const last={...first,t:5.5,person:0,rider:3,falling:true};
const events2=[event(5,1),[5,'horse',0,-1,'Trooper: hit in the body'],event(5,2),event(5.5,0,true)];
const replay={persons,horses,events2,duration:10,horse_contacts:[first,second,last]};
checkRecording(replay);
const all=horseContactIndex(replay);
assert.equal(latestHorseContacts(all,0,5),null);
assert.deepEqual(latestHorseContacts(all,0,5.001),{start:0,count:2});
assert.deepEqual(latestHorseContacts(all,1,8),{start:0,count:1});
assert.deepEqual(latestHorseContacts(all,0,8),{start:2,count:3});
assert.deepEqual(latestHorseContacts(all,3,8),{start:0,count:1});
const {start,count}=latestHorseContacts(all,0,5.1);
assert.deepEqual(all.get(0).slice(start,count).map(h=>h.person),[1,2]);
assert.equal(latestHorseContacts(all,3,4.5),null);
assert.equal(latestHorseContacts(all,34,8),null);
assert.equal(horseContactIndex({persons,horses,events2}).size,0);
checkRecording({persons,horses,events2});
for (const bad of [null, [], [first,second], [second,first,last], [first,second,last,last],
    ...[{person:0},{rider:2},{t:5.03},{speed_m_s:-1},{posture:'Prone'},{reloading:null},{falling:true},
        {facing_offset_rad:3.2},{in_square:'true'},{horse_at:[NaN,0]},{person_at:[0]}]
      .map(delta=>[{...first,...delta},second,last])]) {
  assert.throws(()=>checkRecording({...replay,horse_contacts:bad}),/horse contact/);
}
console.log('test-horse-contacts: matched knockdowns, simultaneous strikes, falling horses, older files and rewind passed');
