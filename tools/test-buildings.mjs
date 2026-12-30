// Run with node tools/test-buildings.mjs. The replay exports walls and low
// sills, with decimetre rounding and no building or roof identifiers.
import assert from 'node:assert/strict';
import { farmChimney, farmOpenings, frameOpenings, roofInteriors } from '../render/js/farm-openings.js';
import { farmPaths } from '../render/js/farm-paths.js';
import { farmOutlines, finishFarm, treeExclusion } from '../render/js/farm-roofs.js';

function outlines(x, y, angle, length = 21, depth = 8.6, mat = 'Stone') {
  const walls = [], c = Math.cos(angle), s = Math.sin(angle);
  const round = v => Math.round(v * 10) / 10;
  const p = (u, v) => [round(x + u*c - v*s), round(y + u*s + v*c)];
  const l = length / 2, d = depth / 2;
  const corners = [[-l,-d],[l,-d],[l,d],[-l,d]];
  for (const [i, [u, v]] of corners.entries()) {
    const [a, b] = corners[(i + 1) % 4], len = Math.hypot(a-u, b-v);
    const at = t => p(u + t*(a-u)/len, v + t*(b-v)/len);
    function segment([ax, ay], [bx, by], hgt) {
      walls.push(Object.freeze({ax, ay, bx, by, hgt, mat, th:.43}));
    }
    const left = at(len/2 - .5), right = at(len/2 + .5);
    segment(at(0), left, 4.8);
    if (i) segment(left, right, .9); // three windows, one open door
    segment(at(len), right, 4.8); // unordered and reversed piers
  }
  return Object.freeze(walls.reverse());
}

const stone = outlines(609, 1450, .72);
const brick = outlines(632, 1442, -.41, 12, 6, 'Brick');
for (const walls of [stone.slice(1), [...stone, stone[0]], outlines(0, 0, 0, 28, 20),
    outlines(0, 0, 0, 44), outlines(0, 0, 0, 12, 8, 'Earth')]) {
  assert.equal(farmOutlines(walls).length, 0, 'reject open, ambiguous or unsuitable outlines');
}
const farms = farmOutlines([...stone, ...brick]);
assert.equal(farms.length, 2);
const f = farms.find(b => b.mat === 'Stone');
assert.ok(Math.abs(f.s1 - f.s0 - 21) < .12 && Math.abs(f.depth - 8.6) < .12);
assert.equal(f.ring.length, 4);
assert.equal(new Set(f.ring.flatMap(e => e.spans.map(s => s.w))).size, 8);
assert.equal(treeExclusion([]), null);
const inside = treeExclusion(farms);
assert.ok(inside(609, 1450) && inside(632, 1442));
assert.ok(!inside(618, 1441), 'an empty corner of the axis-aligned bounds stays clear');
assert.ok(!inside(609+5*f.nx, 1450+5*f.ny) && inside(609+5*f.nx, 1450+5*f.ny, 1));

// On a hillside, both gables must meet the same horizontal ridge. The
// original walls supply all four lower faces, with no fake rear frontage.
const height = (x, y) => 47 + (x-609)*.08 - (y-1450)*.14;
const faces = [];
const {zE, zR, pitch} = finishFarm(f, height, (...q) => faces.push(q), [132,127,114]);
assert.ok(zR > zE && f.ring.every(({a}) => zE > height(a.x, a.y) + f.hgt));
assert.equal(faces.filter(([,n]) => n[2] < 0).length, 4);
assert.ok(faces.flat(Infinity).every(Number.isFinite));
let peaks = 0;
for (const [points, , , uv] of faces) {
  const mat = uv[0][2];
  if (mat === 3) continue; // timber lintel
  assert.equal(mat, 10);
  for (const [x,y,z] of points) assert.ok(z > height(x,y)+2, 'clear lower openings');
  for (const [x,y,z] of points.slice(2)) {
    const across = x*f.nx + y*f.ny - f.o - f.depth/2;
    assert.ok(Math.abs(z - (zR - Math.abs(across)*Math.tan(pitch))) < 1e-8);
    if (z === zR) peaks++;
  }
}
assert.equal(peaks, 4, 'two slopes meet at each end of the ridge');
console.log('Building outlines, sloping ground, openings and tree clearance passed.');

// Old traffic wears the ground between one open door and a packed
// lane, bending around the hedge. Closed windows start no more paths.
const cottage=outlines(40,42,0,12,8);
const yard=[...cottage,{mat:'Hedge',ax:33,ay:27,bx:47,by:27}];
const ground=()=>({W:80,H:64,ppm:1,data:new Uint8Array(80*64*4)});
const pixel=(x,y)=>4*(x+(64-y)*80);
const paint=()=>{
  const surface=ground();
  assert.equal(farmPaths(farmOutlines(yard),yard,surface,64),0);
  for (let x=0;x<80;x++) surface.data.set([238,0,0,201],pixel(x,14));
  assert.equal(farmPaths(farmOutlines(yard),yard,surface,64),1);
  return surface.data;
};
const result=paint();
assert.deepEqual(paint(),result);
assert.ok(result[pixel(40,36)]>100);
assert.equal(result[pixel(40,27)],0);
assert.equal(result[pixel(40,49)],0);
assert.ok(Array.from({length:80},(_,i)=>result[pixel(i,27)]).some(w=>w>90));
console.log('Farm paths reach a nearby lane, respect the hedge and skip window sills.');

// Interior coverage uses the rotated footprint. Do not darken the whole
// bounding box or add extra floor geometry over uneven ground.
const [home]=farmOutlines(cottage);
const surface=ground(), pixels=new Uint8ClampedArray(surface.data.length).fill(255);
roofInteriors([home],surface,pixels,64);
assert.equal(pixels[pixel(40,42)+3],0);
assert.equal(surface.data[pixel(40,42)],255);
assert.equal(pixels[pixel(46,37)+3],255);
assert.equal(surface.data[pixel(46,37)],0);
assert.equal(pixels[pixel(38,55)+3],255);
// A partial roof right on a terrain edge stays within the image.
const edge=ground(), rgba=pixels.slice().fill(255);
roofInteriors(farmOutlines(outlines(0,12,.23,12,8)),edge,rgba,64);
assert.equal(rgba[pixel(1,12)+3],0);
assert.equal(rgba[pixel(79,12)+3],255);

const openings=farmOpenings([home],cottage);
assert.equal(openings.length,4);
assert.equal(openings.filter(o=>o.sill).length,3);
function checked(pts,n,c,m) {
  assert.equal(pts.length,4);
  assert.ok([pts,n,c,m].flat(2).every(Number.isFinite));
  assert.ok(Math.abs(Math.hypot(...n)-1)<1e-6);
  assert.ok(m.every(p=>p[2]===m[0][2]));
}
for (const item of openings) {
  const {x,y,ux,uy,nx,ny,half,sill}=item;
  let panels=0;
  frameOpenings([item],()=>2,(pts,n,c,m)=>{
    checked(pts,n,c,m);
    const along=pts.map(([a,b])=>(a-x)*ux+(b-y)*uy);
    for (const [a,b] of pts) assert.ok((a-x)*nx+(b-y)*ny>=0);
    if (Math.min(...along)<half-.01 && Math.max(...along)>-half+.01) {
      assert.ok(sill && pts.every(p=>p[2]<=2+sill.hgt),'never cross an opening above a sill');
    }
    panels++;
  });
  assert.ok(panels>=4);
}
let peak=0;
farmChimney(home,9,77,(...face)=>{
  checked(...face);
  for (const p of face[0]) peak=Math.max(peak,p[2]);
});
assert.ok(peak>9.9 && peak<10.4);
farmChimney({...home,hgt:3.5},9,77,()=>assert.fail('no domestic chimney over a low shed'));
console.log('Farmhouse interiors, window sills, door clearance and chimneys passed.');
