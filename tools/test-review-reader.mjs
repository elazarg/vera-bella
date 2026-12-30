#!/usr/bin/env node
// Exercise every registered packet offline, including older layouts that
// have only eight interval fields. Compare the UI with the archived GZip.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {setTimeout as delay} from 'node:timers/promises';
import {pathToFileURL} from 'node:url';
import {gunzipSync} from 'node:zlib';
import {headless} from './headless.mjs';

const [register,brief]=process.argv.slice(2);
if(!register||!brief)throw Error('Usage: node tools/test-review-reader.mjs REGISTER.html BRIEF.html');
const {send,finish}=await headless({width:1280,height:820,timeout:150000});
const run=async expression=>{
  const {result,exceptionDetails:e}=await send('Runtime.evaluate',{
    expression,awaitPromise:true,returnByValue:true,userGesture:true});
  if(e)throw Error(e.exception?.description||e.text);
  return result.value;
};
async function loaded(state='ready'){
  for(let tries=0;tries<300;tries++){
    const value=await run('document.body?.dataset.loaded').catch(err=>{
      if(!/context (was destroyed|with specified id)/i.test(err.message))throw err;
    });
    if(value===state)return;
    if(value==='error')throw Error(await run("document.getElementById('problem').textContent"));
    await delay(50);
  }
  throw Error('Reader did not reach '+state);
}
async function visit(file){
  await send('Page.navigate',{url:pathToFileURL(file).href});
  await loaded();
}
function extract(file){
  const text=readFileSync(file,'utf8');
  const start=text.indexOf('const archive=')+'const archive='.length;
  return JSON.parse(text.slice(start,text.indexOf(';\n',start)));
}
const inputs=extract(register);
const packet=extract(brief);
assert.equal(packet.brief,true);
assert.equal(packet.cases.length,1);
assert.equal(packet.cases[0].records.length,1);
assert.ok(!('reviews' in packet.cases[0].records[0]));
assert.ok(!('counts' in packet));
const input=s=>JSON.stringify(s);
const change=(id,value)=>run('change('+input(id)+','+input(value)+')');
const click=id=>run('q('+input(id)+').click()');
const pageWidth=async width=>{
  await send('Emulation.setDeviceMetricsOverride',{width,height:740,mobile:false,deviceScaleFactor:1});
  await run('new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r(true))))');
  assert.ok(await run('document.documentElement.scrollWidth<=innerWidth'),'reader fits '+width);
};
try{
  await send('Network.enable');
  await send('Network.setBlockedURLs',{urls:['http://*','https://*']});
  await send('Page.addScriptToEvaluateOnNewDocument',{source:`
    window.q=id=>document.getElementById(id);
    window.change=(id,value)=>{const el=q(id);el.value=value;
      el.dispatchEvent(new Event(['cursor','search'].includes(id)?'input':'change'));};
    window.selectCase=key=>[...q('caseList').querySelectorAll('button')].find(b=>b.dataset.case===key).click();
    window.counts=()=>[...q('key').querySelectorAll('b')].map(b=>b.textContent);
    window.badGraph=()=>/NaN|undefined/.test(q('curve').outerHTML);
  `});
  await visit(register);
  for(const [key,num] of [['listed',inputs.counts.listed],['pending',inputs.counts.packets_only],
    ['reviewed',inputs.counts.reviewed],['missing',inputs.counts.missing]]){
    await change('statusFilter',key);
    assert.equal(await run("q('caseList').querySelectorAll('button[data-case]').length"),num);
  }
  await change('search','nothing-here-in-this-register');
  await click('clear');
  await click('readyOnly');
  assert.equal(await run("q('caseList').children.length"),inputs.cases.filter(r=>r.readiness==='ready').length);
  await click('readyOnly');
  for(const w of [1320,961,850,801,780,540,390,320]){
    await pageWidth(w);
    if(w<=780){
      await click('openCases');
      assert.ok(await run("q('catalogue').offsetWidth>0 && !q('content').offsetWidth"));
      await pageWidth(w);
      await click('closeCases');
    }
  }
  await pageWidth(1170);
  let rounds=0,runs=0,people=0,legacy=false,leader=false;
  for(const row of inputs.cases){
    await change('statusFilter',row.listed?'listed':'archived');
    await run('selectCase('+input(row.case)+')');
    if(!row.records.length){
      await loaded('empty');
      assert.deepEqual(await run("[q('observations').hidden,q('packet').hidden,q('opinions').hidden]"),[true,true,true]);
      continue;
    }
    for(const rec of row.records){
      const label=rec.register.replace(/\/?reviews\.json$/,'')||'Original';
      if(row.records.length>1)await change('round',label);
      await loaded();
      const data=JSON.parse(gunzipSync(Buffer.from(rec.gzip,'base64')));
      const keys=await run("[q('metadata').textContent.includes("+input(rec.sha256)+"),q('reasons').children.length,q('opinions').open,q('seeds').tBodies[0].rows.length]");
      assert.deepEqual(keys,[true,Math.max(rec.reviews.length,1),false,data.runs.length]);
      assert.equal(await run("q('notesText').textContent===archive.cases.find(c=>c.case==="+input(row.case)+").records.find(x=>x.register==="+input(rec.register)+").source.text"),true);
      await change('root','all');
      for(const [metric,t] of [['entered',0],['m50',data.reference_limit_s],['wounded',30]]){
        await change('event',metric);await change('cursor',t);
        assert.equal(await run('badGraph()'),false);
        const actual=await run('counts()');
        const expected=data.runs.map(r=>r.people.filter(p=>p[metric]!=null&&p[metric]<=t).length+'/'+r.people.length);
        assert.deepEqual(actual,expected,row.case+' '+label+' '+metric);
      }
      const id=data.runs[0].people.length-1;
      await change('id',id);
      assert.equal(await run("q('id').valueAsNumber"),id);
      for(const [i,r] of data.runs.entries()){
        await run("q('key').children["+i+"].click()");
        const rows=await run("[q('seeds').tBodies[0].rows["+i+"].getAttribute('aria-current'),q('samples').tBodies[0]?.rows.length||0,q('showLeader').hidden]");
        assert.deepEqual(rows,['true',r.samples?.length||0,!r.leader_samples?.length]);
        if(r.leader_samples?.length){
          await click('showLeader');
          assert.equal(await run("q('leaders').tBodies[0].rows.length"),r.leader_samples.length);
          await click('showSamples');
          leader=true;
        }
        if(data.sample_columns.length===8){
          assert.ok(await run("q('columns').textContent.includes('did not record')"));
          legacy=true;
        }
        runs++;people+=r.people.length;
      }
      await run("q('opinions').open=true");
      rounds++;
    }
  }
  assert.equal(rounds,inputs.counts.packets);
  assert.ok(legacy&&leader);
  console.log('ok   '+rounds+' packets, '+runs+' runs, '+people+' roster entries, current and earlier formats');
  await change('statusFilter','listed');
  await run("selectCase('1944/lanzerath')");
  await loaded();
  await change('event','m50');await change('match','last');
  // Last five minutes of the original Lanzerath packet, 2./FJR 9.
  if(await run("q('round').querySelector('option[value=Original]')!==null")){
    await change('round','Original');await loaded();
    await change('root','4');await change('match','last');
    const late=await run("[...q('key').children].map(b=>{b.click();return q('people').options.length-1;})");
    assert.deepEqual(late,[0,27,25]);
  }
  await run("selectCase('1944/la-fiere')");await loaded();
  await change('round','succession');await loaded();
  await change('id',62);await click('showLeader');
  // Stress a scrubber drag. Chromium can ignore frequent history writes
  // without throwing, leaving a bookmark many seeks behind the chart.
  await run("for(let i=0;i<300;i++) change('cursor',i); void 0");
  for(let tries=0;tries<30;tries++){
    if(await run("new URLSearchParams(location.hash.slice(1)).get('t')==='299'"))break;
    await delay(50);
  }
  const current=await run("[location.href,q('activeTitle').textContent,q('leaders').tBodies[0].textContent]");
  assert.equal(new URLSearchParams(new URL(current[0]).hash.slice(1)).get('t'),'299');
  await run("document.body.dataset.loaded='leaving'");
  await send('Page.reload');await loaded();
  assert.deepEqual(await run("[location.href,q('activeTitle').textContent,q('leaders').tBodies[0].textContent]"),current);
  console.log('ok   late first crossings of 50 m, selected round, person and leader marks after reopening');
  await run("document.body.dataset.loaded='leaving'");
  await visit(brief);
  assert.deepEqual(await run("[q('catalogue').hidden,q('opinions').hidden,q('task').open,q('packet').download]"),
    [true,true,true,packet.cases[0].case.split('/')[1]+'.json.gz']);
  for(const w of [1100,800,375,320])await pageWidth(w);
  console.log('ok   single reading copy, no prior opinions, controls and layout down to 320 px');
  finish(0);
}catch(error){console.error(error);finish(1);}
