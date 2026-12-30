// Run with node tools/test-bridges.mjs. All heights passed to deckHeight
// are in metres. Only the mesh builder applies the display exaggeration.
import assert from 'node:assert/strict';
import { bridgeTerrain, deckHeight } from '../render/js/bridge-layout.js';
import { buildBridges, bridgeTower } from '../render/js/bridges.js';
import { farmOutlines } from '../render/js/farm-roofs.js';

const blank={height:new Float32Array(6),water:new Float32Array([0,4,0,0,0,0]),nx:3,cell:5};
const nothing=()=>{ throw Error('invalid span sampled the terrain'); };
const made=(...bridges)=>Object.freeze({...blank,bridges});
const bad=made({ax:0,ay:0,bx:0,by:0,w:1},{ax:1,ay:0,bx:2,by:1,w:0},{ax:NaN,ay:0,bx:9,by:1,w:4});
for (const t of [blank,made(),bad]) assert.equal(bridgeTerrain(t,'remagen-span',nothing),t);

// The ends can run in either order and cross a sloping bank obliquely.
const diagonal={ax:4,ay:22,bx:34,by:62,w:8};
const slope=(x,y)=>.01*x+.03*y;
const rev={ax:34,ay:62,bx:4,by:22,w:8};
const forward=bridgeTerrain(made(diagonal),'coa-1810',slope);
const backward=bridgeTerrain(made(rev),'normal',slope);
assert.equal(forward.height,blank.height);
assert.ok(forward.decks[0].masonry);
const near=(a,b)=>assert.ok(Math.abs(a-b)<1e-6,a+' ≠ '+b);
for (const d of [forward,backward]) {
  for (const s of [0,2,13,25,40,50]) for (const v of [-4,0,4]) {
    const x=4+.6*s-.8*v, y=22+.8*s+.6*v;
    const z=deckHeight(d.decks,x,y);
    near(z,forward.decks[0].height(s));
    assert.ok(z>slope(x,y));
  }
  for (const [x,y] of [[3.9,21.9],[34.01,62],[-1,25],[32,26],[1e4,1e4]])
    assert.equal(deckHeight(d.decks,x,y),undefined);
}

const across=(length,w=12)=>made({ax:0,ay:4,bx:length,by:4,w});
const rail=bridgeTerrain(across(326),'remagen-span',()=>0);
assert.deepEqual([...rail.height],[0,-4,0,0,-4,0]);
assert.deepEqual([...rail.water],[0,4,0,0,4,0]);
assert.deepEqual([...blank.height],[0,0,0,0,0,0]);
assert.deepEqual([...blank.water],[0,4,0,0,0,0]);
assert.ok(deckHeight(rail.decks,163,4)>.2);

function faces(t,material) {
  const ex=1.6, materials=new Set();
  let count=0, length=0;
  buildBridges(t.decks,ex,(pts,n,c,m)=>{
    assert.equal(pts.length,4);
    assert.ok([pts,n,c,m].flat(2).every(Number.isFinite));
    near(Math.hypot(...n),1);
    const type=m[0][2];
    assert.ok(m.every(p=>p[2]===type));
    materials.add(type);
    if (type===material) {
      for (const [x,y,z] of pts) near(z,ex*deckHeight(t.decks,x,y));
      length+=m[1][0]-m[0][0];
    }
    count++;
  });
  near(length,t.decks[0].length);
  assert.ok(count>0 && count<10000);
  return materials;
}
assert.deepEqual(faces(forward,15),new Set([15,19]));
assert.deepEqual(faces(backward,15),new Set([15,19]));
assert.deepEqual(faces(rail,16),new Set([16,18,19]));
assert.deepEqual(faces(bridgeTerrain(across(36),'auja-bridge-1917',()=>0),16),new Set([16,19]));

// Both shorelines need a level apron before the ramp descends.
for (const id of ['el-firdan','el-firdan-no-missiles']) {
  const bank=x=>11-2.2*Math.max(0,Math.min(1,(Math.min(x,208-x)-5)/5));
  const pontoon=bridgeTerrain(across(208,6.5),id,bank);
  const {height,apron,ramp}=pontoon.decks[0];
  near(height(apron),11.05);
  near(height(208-ramp),9.03);
  for (let i=0;i<=2080;i++) {
    const x=i*.1;
    assert.ok(height(x)>bank(x));
    near(height(x),height(208-x));
    if (i) assert.ok(Math.abs(height(x)-height(x-.1))<.021);
  }
  assert.deepEqual(faces(pontoon,17),new Set([17,19]));
}

// Ring edges share endpoints and can arrive in arbitrary directions.
// Check that the cap covers all four corners with a nonzero area.
const walls=[[0,0,12,0],[0,0,0,12],[12,12,0,12],[12,12,12,0]]
  .map(([ax,ay,bx,by])=>({ax,ay,bx,by,hgt:11,mat:'Stone',th:.4}));
assert.equal(farmOutlines(walls).length,0);
const [tower]=farmOutlines(walls,12), quads=[];
bridgeTower(tower,()=>2,(...args)=>quads.push(args));
assert.ok(quads.flat(Infinity).every(Number.isFinite));
const [lid,normal,,uv]=quads.at(-1);
assert.deepEqual(normal,[0,0,1]);
assert.ok(uv.every(p=>p[2]===20));
near(lid.reduce((a,[x,y],i)=>a+x*lid[(i+1)%4][1]-y*lid[(i+1)%4][0],0)/2,144);
console.log('Bridge grades, bank transitions, road edges, railway spans and raised towers passed.');
