#!/usr/bin/env node
// Camera round trips and close follow against a real recording. Keep a small
// drawing buffer so this also runs under the software WebGL test browser.
import assert from 'node:assert/strict';
import { headless } from './headless.mjs';
import { serveViewer } from './viewer-server.mjs';

const server = await serveViewer();
const {send,built,finish} = await headless({width:1100,height:680,deviceScaleFactor:.45});
async function run(expression) {
  const {result,exceptionDetails} = await send('Runtime.evaluate',{
    expression, returnByValue:true, awaitPromise:true, userGesture:true,
  });
  if (exceptionDetails) throw Error(exceptionDetails.exception?.description || exceptionDetails.text);
  return result.value;
}

try {
  await send('Page.navigate',{url:server.url+'/?gallery=examples/starter.json&scene=brecourt&seed=1&play=0'});
  await built;
  await run(`(async()=>{
    window.state=await import('./js/state.js');
    window.cam=(await import('./js/camera.js')).cam;
    window.gl=(await import('./js/gl.js')).gl;
    window.button=document.getElementById('closeFollow');
    window.frame=()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r(true))));
    window.key=key=>document.getElementById('gl').dispatchEvent(new KeyboardEvent('keydown',{key,bubbles:true}));
    window.pose=()=>[cam.field,cam.follow,cam.followVeh,cam.yaw,cam.tilt,cam.zoom,cam.tx,cam.ty,cam.lift,
      cam.shot?.person,cam.close?.key,button.getAttribute('aria-pressed'),gl.getError()];
    Object.defineProperty(navigator,'clipboard',{value:{writeText:async link=>{ window.link=link; }}});
    await frame();
  })()`);
  const aerial = await run('pose()');
  assert.equal(aerial[9],10);
  await run("key('p'); frame()");
  const close = await run('pose()');
  assert.deepEqual(close.slice(10),['p10','true',0]);
  assert.ok(close[4] < .31 && close[5] > aerial[5]*3);
  await run("key('j'); frame()");
  assert.deepEqual(await run("[cam.field,!!cam.close,cam.follow]"),[false,false,10]);
  await run("key('j'); frame()");
  assert.deepEqual(await run('pose()'),close);
  await run("key('Escape'); frame()");
  assert.deepEqual(await run('pose()'),aerial);

  // The selected observer takes precedence over the authored subject.
  await run('state.Selection.id=8; button.click(); frame()');
  assert.deepEqual(await run('[cam.follow,cam.followVeh,state.Selection.id]'),[8,-1,8]);
  await run("document.getElementById('copyView').click(); frame()");
  const link = new URL(await run('link'));
  assert.deepEqual(['camera','sel','follow','play'].map(k=>link.searchParams.get(k)),['close','8','8','0']);
  await run(`(async()=>{
    const old=state.M;
    history.replaceState(null,'',link);
    dispatchEvent(new PopStateEvent('popstate'));
    while(!state.M || state.M===old) await frame();
    await frame();
  })()`);
  assert.deepEqual(await run('[cam.close?.key,cam.follow,state.Selection.id,state.playing,gl.getError()]'),['p8',8,8,false,0]);
  await run("key('p'); frame()");
  assert.deepEqual(await run('[cam.field,!!cam.close,cam.follow]'),[true,false,8]);
  await run('state.Selection.id=-1; state.Selection.veh=0; button.click(); frame()');
  assert.deepEqual(await run('[cam.close?.key,cam.follow,cam.followVeh,gl.getError()]'),['v0',-1,0,0]);
  console.log('test-close-follow: soldier, vehicle, map return, original aerial shot and paused link passed');

  // A single large wheel event must still travel through several angles.
  // Only the last part of the zoom should lower the field camera. Observe
  // the actual animation frames, even with the simulation clock paused.
  await run(`(async()=>{
    key('Escape');
    state.Selection.veh=-1;
    // #10 is in the open. #8 has a parapet that can raise the eye.
    state.Selection.id=10;
    cam.follow=10; cam.followVeh=-1;
    window.range=metres=>{cam.zoom=cam.zoomT=cam.focal/metres};
    window.wheel=async deltaY=>{
      document.getElementById('gl').dispatchEvent(new WheelEvent('wheel',
        {clientX:cam.W/2,clientY:cam.H/2,deltaY,bubbles:true,cancelable:true}));
      const path=[];
      do {
        await new Promise(r=>requestAnimationFrame(r));
        path.push([cam.distance,cam.tilt,cam.close?.key]);
        if(path.length>240)throw Error('Zoom did not settle');
      } while(cam.zoom!==cam.zoomT);
      await frame();
      return path;
    };
    range(48);
    await frame();
  })()`);
  const high=await run('cam.tilt');
  const mid=await run('wheel(-420)');
  assert.ok(mid.every(([,p,k])=>p===high && !k));
  const arc=await run('wheel(-1500)');
  const throughTurn=path=>path.filter(([,p])=>p>.16 && p<high-.03);
  assert.ok(throughTurn(arc).length>=6,JSON.stringify(arc));
  assert.ok(arc.at(-1)[1]<.31 && arc.at(-1)[2]==='p10', JSON.stringify(arc.at(-1)));
  assert.deepEqual(await run('[state.Selection.id,state.playing,button.getAttribute("aria-pressed"),gl.getError()]'),[10,false,'true',0]);
  const up=await run('wheel(4400)');
  assert.ok(throughTurn(up).length>=6,JSON.stringify(up));
  assert.deepEqual(await run('[cam.close,cam.tilt,cam.zoom===cam.minZoom,cam.distance<=460.001]'),[null,high,true,true]);
  const floor=await run('cam.minZoom');
  await run("key('j'); frame()");
  assert.ok(await run('!cam.field && cam.minZoom<'+floor));
  await run('wheel(-4600)');
  assert.ok(await run('!cam.close && !cam.field && gl.getError()===0'));
  console.log('test-close-follow: continuous descent and ascent, aerial range limit and independent map passed');
  finish(0);
} catch (error) {
  console.error(error);
  finish(1);
} finally {
  server.close();
}
