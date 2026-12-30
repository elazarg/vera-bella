// node tools/test-ways.mjs
import assert from 'node:assert/strict';
import { wayLayout } from '../render/js/ways.js';

function field(cell,mark) {
  const nx=65, ny=65, way=Uint8Array.from({length:nx*ny},(_,k)=>
    mark((k%nx-32)*cell,((k/nx|0)-32)*cell));
  const original=way.slice();
  const {offset,confidence,coverage}=wayLayout({nx,ny,cell,way});
  assert.deepEqual(way,original);
  assert.ok(offset.every(v=>Number.isFinite(v) && Math.abs(v)<=8));
  assert.ok(confidence.every(v=>v>=0 && v<=1));
  return (x,y,pixel=.5)=>{
    const X=x/cell+32, Y=y/cell+32, i=X|0, j=Y|0, k=i+j*nx, u=X-i, v=Y-j;
    const bilinear=a=>(1-v)*((1-u)*a[k]+u*a[k+1])+v*((1-u)*a[k+nx]+u*a[k+nx+1]);
    const d=bilinear(offset);
    const worn=coverage(x+32*cell,y+32*cell,d,0,pixel);
    assert.ok(worn>=0 && worn<=1);
    return {d,worn,q:bilinear(confidence)};
  };
}

assert.equal(wayLayout({nx:30,ny:40,cell:4}),null,'legacy recording');
assert.equal(wayLayout({nx:1,ny:1,way:new Uint8Array([2]),cell:4}),null);

// Follow the line between sample nodes, including the near-vertical
// case and a slope that advances by a single row only every 7 columns.
for (const cell of [2,4,5,6,8]) for (const rise of [-1,-.23,0,.14,.54,1,2.7,14]) {
  const l=Math.hypot(1,rise), w=Math.max(2.6,cell*.56);
  const sample=field(cell,(x,y)=>Math.abs(y-rise*x)/l<w ? 2 : 0);
  for (let t=-18*cell;t<=18*cell;t+=.375) {
    const x=t/l, y=rise*x, {d,worn}=sample(x,y);
    assert.ok(Math.abs(d)<1.35,`centre offset ${d} at ${cell} m, slope ${rise}`);
    assert.ok(worn>.74,`gap in ${cell} m road with slope ${rise}`);
    assert.equal(sample(x-2.5*cell*rise/l,y+2.5*cell/l).worn,0);
  }
}

// Breaks and branch points are different. A junction still has a surface
// but its ambiguous axis should not draw a pair of wheels across the fork.
const junction=field(2,(x,y)=>Math.min(Math.abs(x),Math.abs(y))<3 ? 2 : 0);
assert.ok(junction(0,0).q<.05 && junction(0,0).worn>.83);
assert.ok(junction(31,0).q>.9);
const gap=field(4,(x,y)=>Math.abs(x)>=8 && y===0 ? 2 : 0);
assert.equal(gap(0,0).worn,0);
assert.ok(gap(-19,0).worn>.8 && gap(19,0).worn>.8);
const apron=field(2,(x,y)=>Math.max(Math.abs(x),Math.abs(y))<=24 ? 2 : 0);
assert.equal(apron(0,0).q,0);
const dot=field(4,(x,y)=>!x && !y ? 1 : 0);
assert.equal(dot(0,0).q,0);
assert.equal(dot(0,7).worn,0);

// A cart track leaves a greener centre strip. A road has a continuous bed.
const track=field(4,(x,y)=>!x ? 1 : 0);
const road=field(4,(x,y)=>!x ? 2 : 0);
for (let y=-40;y<=40;y++) {
  assert.ok(track(.85,y).worn>track(0,y).worn+.24);
  assert.ok(track(-.85,y).worn>track(0,y).worn+.24);
  assert.ok(road(0,y).worn>track(0,y).worn+.4);
  // At two metres per texel the fine marks belong in the shader. Baking
  // them into the albedo at this scale produced a periodic dark band.
  assert.ok(Math.abs(track(.6,y,2).worn-track(0,y,2).worn)<.01);
}
console.log('Road and track centres, widths, crossings, isolated patches and gaps passed.');
