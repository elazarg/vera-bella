#!/usr/bin/env node
// Exercise the actual local file and its two independent worker instances.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { setTimeout as delay } from 'node:timers/promises';
import { pathToFileURL } from 'node:url';
import { headless } from './headless.mjs';

const file=process.argv[2];
if (!file) throw Error('node tools/test-office-ui.mjs DAY.html');
const record=readFileSync(new URL('../docs/research/day/played.json',import.meta.url),'utf8');
const {send,finish}=await headless({width:1366,height:824,timeout:360000});
async function run(expression) {
  const {result,exceptionDetails:e}=await send('Runtime.evaluate',
    {expression,returnByValue:true,awaitPromise:true,userGesture:true});
  if(e) throw Error(e.exception?.description||e.text);
  return result.value;
}
async function until(expr) {
  const end=Date.now()+100000;
  while (!await run(expr)) {
    if (Date.now()>end) throw Error('Waiting for '+expr+' · '+await run("[$('notice').textContent,$('checkStatus').textContent]"));
    await delay(100);
  }
}
async function pick(contents) {
  await run(`{
    const dt=new DataTransfer();
    dt.items.add(new File([${contents}], 'shift.json', {type:'application/json'}));
    $('ledgerFile').files=dt.files;
    $('ledgerFile').dispatchEvent(new Event('change'));
    $('loadLedger').requestSubmit();
  }`);
}
async function narrow(width) {
  await send('Emulation.setDeviceMetricsOverride',{width,height:720,deviceScaleFactor:1,mobile:false});
  assert(await run('document.documentElement.scrollWidth<=innerWidth'),'overflow at '+width);
  if (await run("$('archive').open")) assert(await run("$('archive').scrollWidth<=$('archive').clientWidth"),'archive overflow at '+width);
}
try {
  await send('Network.enable');
  await send('Network.emulateNetworkConditions',{offline:true,latency:0,downloadThroughput:0,uploadThroughput:0});
  await send('Page.navigate',{url:pathToFileURL(file).href});
  await until("document.querySelector('#mode')?.textContent==='Decision'");
  await narrow(320);
  await run("$('archiveOpen').click()");
  await pick(JSON.stringify('<img src=x onerror=alert(1)>'));
  await until("$('checkStatus').className==='over'");
  assert.match(await run("$('checkStatus').textContent"),/JSON file/);
  assert.equal(await run("$('checked').childElementCount"),0);
  await pick(JSON.stringify(record));
  await until("$('checkProgress').value>0");
  await run("$('archive').querySelector('.x').click()");
  await until("checking===undefined");
  assert.deepEqual(await run("[state.tick,state.human,!!state.review,$('review').textContent]"),[0,true,false,'']);
  await run("$('change').click()");
  await until("!$('review').hidden && !!document.getElementById('save')");
  assert.equal(await run("document.querySelector('#review .trace select').value"),'9');
  assert.match(await run("document.querySelector('#review .news').textContent"),/3 min 43.1 s late.*12:05:37.6/);
  await run("document.querySelector('.trace select').value=17; document.querySelector('.trace select').dispatchEvent(new Event('change'))");
  assert.match(await run("document.querySelector('.news').textContent"),/15:58:54.3.*No report/);
  await run("document.querySelector('details').open=true");
  await narrow(320);
  assert.equal(await run("document.querySelectorAll('#review tbody tr').length"),18);
  // Read the actual downloaded Blob without touching the user's Downloads folder.
  await run(`HTMLAnchorElement.prototype.click=function(){window.savedUrl=this.href;window.filename=this.download};
    $('save').click(); window.saved=awaitBlob();
    function awaitBlob(){return fetch(savedUrl).then(r=>r.text())}`);
  assert.equal(await run("filename"),'field-post-1.json');
  assert.equal(await run("saved.then(text=>JSON.stringify(JSON.parse(text))===JSON.stringify(state))"),true);
  await run("$('archiveOpen').click()");
  await pick(JSON.stringify(await run('window.saved')));
  await until("!$('checkShift').disabled");
  assert.match(await run("$('checkStatus').textContent"),/ledger and version match/);
  assert.match(await run("$('checked').textContent"),/Every signature record matches/);
  await narrow(320);
  await pick(JSON.stringify(record));
  await until("!$('checkShift').disabled");
  assert.match(await run("$('checkStatus').textContent"),/build or pack differs/);
  assert.equal(await run("document.querySelectorAll('.comparison tbody tr').length"),1);
  assert.match(await run("document.querySelector('.comparison tbody tr').textContent"),/#01 Harbour.*5 min 0.0 s earlier/);
  assert.equal(await run("document.querySelectorAll('#again').length"),1);
  await narrow(390);
  await narrow(320);
  await narrow(1366);
  await run("$('archive').querySelector('.return').click()");
  await until("!$('checked').childElementCount");
  await run("$('again').click()");
  await until("state.tick===0 && state.human && state.ready");
  assert.equal(await run("$('archive').open"),false);
  console.log('Day Office · offline, narrow screens, cancellation, saved file, older ledger and same-day comparison passed');
  finish(0);
} catch (error) {console.error(error);finish(1);}
