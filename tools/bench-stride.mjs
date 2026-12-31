// Run against a local tools/watch server. Exercise the actual pose cache and
// the comparison controls, then time only CPU pose sampling and batching.
import assert from 'node:assert/strict';
import {headless} from './headless.mjs';

const {send,built,finish}=await headless({width:1120,height:740,deviceScaleFactor:.5});
try {
  const url=new URL('?scene=drill-march-us&seed=1&play=0&camera=aerial&stride=1',
    process.argv[2] || 'http://127.0.0.1:8765/');
  await send('Page.navigate',{url:url.href});
  await built;
  const {result,exceptionDetails}=await send('Runtime.evaluate',{
    awaitPromise:true,returnByValue:true,expression:`(async()=>{
      const {FIG,beginFigures,pushFigure}=await import('rb/figures.js');
      const {cam}=await import('rb/camera.js');
      const tick=()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve())));
      await tick();
      const q=s=>document.querySelector('#strideLab '+s);
      q('input').value=550;
      q('input').dispatchEvent(new Event('input'));
      q('#joints').click();
      await tick();
      const pair=FIG.n, phase=q('output').textContent;
      q('[data-gait=walk]').click();
      q('[data-angle=top]').click();
      q('#squad').click();
      await tick();
      const squad=FIG.n, tilt=cam.tilt;
      const slot=FIG.slots.findIndex(s=>s.W.kind===0);
      const rows=[];
      for(const n of [10,100,1000]) for(const prefix of ['classic-','']){
        const times=[];
        for(let k=0;k<36;k++){
          const start=performance.now();
          for(let l=0;l<1000/n;l++){
            beginFigures();
            for(let j=0;j<n;j++)
              pushFigure(slot,cam.tx,cam.ty,0,0,1,1,prefix+(j&1?'walk0':'run0'),.123+j*.3819+.017*k,0,0,-1,1);
          }
          if(k>=6) times.push((performance.now()-start)*n/1000);
        }
        times.sort((a,b)=>a-b);
        rows.push({n,gait:prefix?'original':'fitted',median_ms:times[15].toFixed(3),p95_ms:times[28].toFixed(3)});
      }
      return {pair,phase,squad,tilt,rows};
    })()`});
  if(exceptionDetails) throw Error(exceptionDetails.exception?.description || exceptionDetails.text);
  const {pair,phase,squad,tilt,rows}=result.value;
  assert.deepEqual([pair,phase,squad,tilt],[2,'55%',10,1.45]);
  console.table(rows);
  finish(0);
} catch(error) {
  console.error(error);
  finish(1);
}
