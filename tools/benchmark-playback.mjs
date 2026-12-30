#!/usr/bin/env node
// End-to-end clock probe. Run one scene per fresh headless browser.
// RB_DEVICE_GL=1 node tools/benchmark-playback.mjs out/watch/index.html el-firdan 4 360
// To isolate the transition across an already simulated window, supply
// its end time. Example: out/watch/index.html el-firdan 1 60 --boundary
// Omit RB_DEVICE_GL to run with software graphics.
import {accessSync} from 'node:fs';
import {pathToFileURL} from 'node:url';
import {headless} from './headless.mjs';

const [file,scene,rate='1',seconds='30',option,...extra]=process.argv.slice(2);
const boundary=option==='--boundary';
if (!file || !scene || !/^[\w-]+$/.test(scene) || !['1','2','4','16','64'].includes(rate)
    || extra.length || (option && !boundary) || (boundary && +seconds<3)
    || !(Number.isInteger(+seconds) && +seconds>0 && +seconds<=86400)) {
  throw Error('Expected an offline viewer file, scenario, playback speed and simulated seconds [--boundary]');
}
accessSync(file);
const startAt=boundary ? +seconds+1 : 0;
const url=pathToFileURL(file);
url.search=new URLSearchParams({scene,seed:'1',camera:'aerial',t:startAt,play:'0'});
const timeout=60000+Math.ceil(3000*(+seconds)/(boundary ? 1 : +rate));
const deviceGL=process.env.RB_DEVICE_GL==='1';
const {send,built,finish}=await headless({width:1280,height:720,deviceGL,timeout});
async function run(expression) {
  const {result,exceptionDetails}=await send('Runtime.evaluate',{expression,returnByValue:true,awaitPromise:true,userGesture:true});
  if (exceptionDetails) throw Error(exceptionDetails.exception?.description || exceptionDetails.text);
  return result.value;
}
try {
  await send('Page.navigate',{url:url.href});
  await built;
  const result=await run(`(async()=>{
    const v=await import('rb/state.js'), {gl}=await import('rb/gl.js');
    const frame=()=>new Promise(resolve=>requestAnimationFrame(()=>resolve(performance.now())));
    const gpu=gl.getExtension('WEBGL_debug_renderer_info');
    const renderer=gpu && gl.getParameter(gpu.UNMASKED_RENDERER_WEBGL);
    await frame();
    if (!v.M?.session || v.M.meta.scenario!==${JSON.stringify(scene)} || v.playing || v.tNow!==${startAt})
      throw Error('Expected a paused live scenario at the requested start time');
    document.querySelector('[data-speed="${rate}"]').click();
    const target=${+seconds}, session=v.M.session;
    if (${boundary}) {
      const ready=()=>v.M.T[0]<=v.tNow && v.M.T.at(-1)>=v.tNow && !session.waiting && session.pending==null;
      const step=async()=>{if(session.error) throw session.error; return frame();};
      while (!ready() || session.buffered<Math.min(v.M.duration,target+20)) await step();
      if (v.M.T[0]!==target || v.M.duration<=target+1) throw Error('Choose a boundary inside the run');
      const trials=[];
      for (let i=0;i<3;i++) {
        v.set({tNow:target-2, playing:false});
        while (!ready()) await step();
        const first=v.M;
        if (!session.closed || first.T.at(-1)!==target) throw Error('Previous window unavailable');
        await step();
        v.set({playing:true});
        let then=performance.now(), prev=then, t=v.tNow, waiting=0, max=0, gap=0, prepared=false;
        while (t<target+.4) {
          const now=await step();
          if (session.next) prepared=true;
          if (v.tNow<target && v.M!==first) throw Error('Window changed too early');
          if (session.waiting || v.M.T.at(-1)<v.tNow) waiting+=now-then;
          else if (v.tNow>t) {
            if (v.tNow>=target && v.M===first) throw Error('Window changed too late');
            max=Math.max(max,now-prev);
            if (t<target && v.tNow>=target) gap=now-prev;
            prev=now; t=v.tNow;
          }
          then=now;
        }
        v.set({playing:false});
        trials.push({waiting_ms:waiting,gap_ms:gap,longest_ms:max,prepared});
      }
      if (gl.getError()) throw Error('WebGL error');
      return {scene:v.M.meta.scenario,seed:v.M.meta.seed,renderer,speed:v.speed,boundary_s:target,trials};
    }
    document.querySelector('#play').click();
    const start=performance.now();
    let then=start, last=v.tNow, stalls=0, waiting=0, lastActive=start, longest=0, longestAt=0;
    const callbacks=[], advances=[];
    while (last<target) {
      const now=await frame();
      if (session.error) throw session.error;
      if (session!==v.M.session || v.tNow<last) throw Error('Session or clock changed');
      callbacks.push(now-then);
      // The player can advance the clock just past the end of the data
      // window and then wait without drawing. Only count usable poses.
      const hi=v.M.T[v.M.ns-1];
      const pending=session.waiting || v.tNow>hi || (v.tNow===hi && session.closed && hi<v.M.duration);
      if (pending) waiting+=now-then;
      else if (v.tNow>last) {
        const gap=now-lastActive;
        if (gap>longest) { longest=gap; longestAt=last; }
        advances.push(gap);
        lastActive=now;
        last=v.tNow;
      }
      if (now-then>=100) stalls++;
      if (!v.playing && v.tNow<v.M.duration) throw Error('Playback interrupted');
      then=now;
      if (!v.playing && !pending) break;
    }
    const elapsed=(then-start)/1000;
    const quant=(xs,q)=>xs.slice().sort((a,b)=>a-b)[Math.ceil(xs.length*q)-1];
    if (!advances.length || gl.getError()) throw Error('No visible progress or WebGL error');
    return {scene:v.M.meta.scenario,people:v.M.np,seed:v.M.meta.seed,renderer,
      speed:v.speed,initial_ms:start,sim_s:last,wall_s:elapsed,actual_x:last/elapsed,
      waiting_s:waiting/1000,clock_updates_s:advances.length/elapsed,
      advance_p95_ms:quant(advances,.95),advance_max_ms:longest,advance_max_after_s:longestAt,
      raf_p95_ms:quant(callbacks,.95),raf_over_100ms:stalls};
  })()`);
  if (result.speed!==+rate) throw Error('Requested speed was not selected');
  console.log(JSON.stringify(result));
  finish(0);
} catch (error) {
  console.error(error);
  finish(1);
}
