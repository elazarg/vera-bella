#!/usr/bin/env node
// node tools/test-simulator.mjs path/to/simulator.html
// Exercise the packaged worker and UI together using only the supplied HTML.
import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { headless } from './headless.mjs';
import { serveViewer } from './viewer-server.mjs';

if (process.argv.length !== 3) {
  console.error('Usage: node tools/test-simulator.mjs path/to/simulator.html');
  process.exit(2);
}
const html = readFileSync(process.argv[2]);
// A scenario can have several variants. Compare the displayed catalogue
// against the actual pack inputs, independently of the bundled manifest.
const eras = fileURLToPath(new URL('../data/eras/',import.meta.url));
const scenarios = readdirSync(eras).flatMap(pack => {
  const dir = join(eras,pack,'scenarios');
  if (!existsSync(dir)) return [];
  return readdirSync(dir).filter(name=>name.endsWith('.toml'))
    .map(name=>pack+'/'+name.slice(0,-5));
}).sort();

const {send,ready,finish} = await headless({width:1200,height:750,deviceScaleFactor:.5,
  timeout:300000,verbose:!!process.env.RB_VERBOSE});
const server = await serveViewer({fixture(path,req,res) {
  if (path === '/simulator.html') {
    res.writeHead(200,{'Content-Type':'text/html; charset=utf-8'});
    res.end(html);
  } else { res.writeHead(404); res.end(); }
  return true;
}});
async function run(expression) {
  const {result,exceptionDetails:e} = await send('Runtime.evaluate',
    {expression,returnByValue:true,awaitPromise:true,userGesture:true});
  if (e) throw Error(e.exception?.description || e.text);
  return result.value;
}
async function until(expression) {
  const end = Date.now()+60000;
  while (!await run(expression)) {
    const error = await run('viewer.M?.session?.error?.message');
    if (error) throw Error(error);
    if (Date.now()>end) throw Error('Timed out waiting for '+expression+' '+await run('find("#status").textContent'));
    await delay(100);
  }
}
// The model can change when a fresh batch of samples arrives. Only a new
// worker session proves that a run was actually launched again.
async function checkRun(action, expectedSeed) {
  if (action) {
    await run('window.prior=viewer.M.session; '+action);
    await until('viewer.M?.session && viewer.M.session !== prior && !gallery.open');
  }
  const result = await run(`(() => {
    const {M} = viewer, restart = find('#runnav [data-repeat]');
    // Compare the same early sample even if one worker has run further.
    const start=5*M.np, end=start+M.np;
    return {seed:M.meta.seed, options:M.meta.options.seed, scene:M.meta.scenario,
      live:M.session?.worker instanceof Worker, error:M.session?.error?.message,
      title:find('#kick').offsetWidth && find('#kick').innerText,
      restart:restart?.textContent, fresh:find('#newRun').offsetWidth>0,
      query:Object.fromEntries(new URLSearchParams(location.search)),
      positions:[...M.X.subarray(start,end),...M.Y.subarray(start,end)]};
  })()`);
  const {seed,query} = result;
  assert.equal(result.live,true);
  assert.equal(result.error,undefined);
  assert.equal(result.scene,'brecourt');
  assert.ok(Number.isSafeInteger(seed) && seed>=0);
  if (expectedSeed !== undefined) assert.equal(seed,expectedSeed);
  assert.equal(result.options,seed);
  assert.match(result.title,new RegExp('live.*seed '+seed+'\\b','i'));
  assert.equal(result.restart,'Restart seed '+seed);
  assert.equal(result.fresh,true);
  assert.equal(query.scene,result.scene);
  assert.equal(query.seed,String(seed));
  assert.equal(query.replay,undefined);
  assert.ok(result.positions.length>0);
  return result;
}

try {
  await send('Page.navigate',{url:server.url+'/simulator.html?scene=brecourt&seed=42&t=0&play=0'});
  await ready;
  await run(`(async()=>{
    window.viewer=await import('rb/state.js');
    window.gallery=(await import('rb/browser.js')).GAL;
    window.camera=await import('rb/camera.js');
    window.observations=await import('rb/observations.js');
    window.expectedAt=(h,t=viewer.tNow)=>observations.priorAt(viewer.M.bel,h,t);
    window.cam=camera.cam;
    const {gl}=await import('rb/gl.js');
    window.find=selector=>document.querySelector(selector);
    window.click=selector=>find(selector).click();
    window.key=key=>find('#gl').dispatchEvent(new KeyboardEvent('keydown',{key,bubbles:true}));
    window.lensState=()=>[cam.field,find('#lens').textContent,viewer.tNow,gl.getError()];
    window.startSeed=value=>{
      const input=find('#customSeed');
      input.value=value;
      input.dispatchEvent(new Event('input'));
      click('#galPeek .run');
    };
  })()`);
  const first = await checkRun(null,42);
  assert.equal(await run('viewer.playing'),false);
  // Brécourt has no enemy_estimate table. Immediate tasks can suggest a
  // direction of resistance, without specifying the opposing force.
  assert.ok(await run(`viewer.M.persons.some((_,h)=>{
    const e=expectedAt(h);
    return e?.source==='From orders' && e.kind==='resistance' && e.strength==='possible';
  })`));
  assert.deepEqual(await run('lensState()'),[true,'Map',0,0]);
  assert.ok(await run('cam.tilt>=Math.PI/4 && cam.tilt<=Math.PI/2'));
  assert.deepEqual(await run("key('j'); lensState()"),[false,'Aerial',0,0]);
  assert.deepEqual(await run("key('j'); lensState()"),[true,'Map',0,0]);
  // Play past the last sample delivered at startup. A frozen preview or
  // an advancing clock without new simulation data must fail this check.
  await run(`window.end=viewer.M.T.at(-1); click('[data-speed="16"]'); click('#play')`);
  await until('viewer.tNow>end && viewer.M.T.at(-1)>=viewer.tNow && !viewer.M.session.waiting');
  assert.deepEqual(await run('[viewer.playing,lensState().at(-1)]'),[true,0]);
  await run("click('#play'); key('g')");
  console.log('ok   live Brécourt, seed 42, aerial and map cameras, playback beyond the first worker response');

  assert.equal(await run("find('#gallery.open')?.getAttribute('aria-label')"),'Scenario catalogue');
  assert.ok(await run('gallery.entries.every(e=>!e.study && e.live && e.sim?.pending && !e.bytes && !e.outcome)'),
    'only live simulations belong in the catalogue');
  assert.doesNotMatch(await run("find('#galList').innerText"),/\bstud(?:y|ies)\b/i);
  // A setup must be reachable from its displayed row, including separate
  // scenario files and multiple seed templates behind the same label.
  const ids = await run(`(() => {
    const all=[];
    for (const row of document.querySelectorAll('#galList .row')) {
      const open=row.querySelector('.many');
      if (open) {
        open.click();
        for (const o of find('#previewVariant').options) all.push(gallery.entries[o.value]);
      } else all.push(gallery.entries[row.dataset.i]);
    }
    return all.map(e=>e.pack.id+'/'+e.scenario).sort();
  })()`);
  const rows = await run("document.querySelectorAll('#galList .row').length");
  assert.deepEqual([...new Set(ids)],scenarios);
  assert.equal(rows,await run('gallery.cards.length'));
  assert.equal(rows,scenarios.length-17); // thirteen pairs, two triples
  assert.equal(await run("find('#galTitle').textContent"),rows+' entries · '+scenarios.length+' scenarios');
  assert.ok(await run("find('#galPos').textContent.endsWith(' of "+rows+"')"));
  assert.deepEqual(await run("gallery.order.slice().sort((x,y)=>x-y)"),await run("gallery.entries.map((e,i)=>i)"));
  assert.ok(await run("find('#galExplore img').naturalWidth>0"));
  assert.equal(await run("gallery.entries[find('#galExplore .features button').dataset.i].scenario"),'lanzerath-farms');
  assert.deepEqual(await run(`click('#galExplore [data-show="first"]');
    [gallery.shelf,find('#galEras').value,!!find('#galMap .pin')]`),['real','first',true]);
  assert.ok(await run("gallery.cards.length>=148 && gallery.cards.every(i=>gallery.entries[i].site?.scope)"));
  assert.match(await run("find('#galPeek .siteNote a').href"),/^https:\/\//);
  await run(`window.setFilter=(target,value)=>{
    const el=find(target); el.value=value;
    el.dispatchEvent(new Event(el.tagName==='SELECT'?'change':'input'));
  };
  setFilter('#galEras','campaign:American Civil War'); setFilter('#galSearch','gettysburg angle')`);
  assert.deepEqual(await run('gallery.cards.map(i=>gallery.entries[i].scenario)'),['gettysburg-angle']);
  assert.match(await run("find('#galPeek .kick').textContent"),/First pass/);
  assert.match(await run("find('#galPeek .siteNote').textContent"),/Pickett/);
  await run("click('#galReset'); setFilter('#galSearch','World War I')");
  assert.ok(await run("gallery.cards.length>20 && gallery.cards.every(i=>gallery.entries[i].site.year<1919)"));
  await run("click('#galReset'); setFilter('#galSearch','lanzerath')");
  assert.deepEqual(await run("[...find('#previewVariant').options].map(o=>gallery.entries[o.value].scenario)"),
    ['lanzerath-farms','lanzerath-real','lanzerath']);
  await run("click('#galReset'); click('#galTabs [data-tab=command]')");
  assert.ok(await run("gallery.cards.some(i=>gallery.entries[i].scenario==='drill-battalion-watch')"));
  assert.ok(await run("gallery.cards.some(i=>gallery.entries[i].scenario==='battalion-crossroads')"));
  await run("click('#galTabs [data-tab=all]'); find('#galList .cur .many').click()");
  assert.deepEqual(await run("[...find('#previewVariant').options].map(o=>gallery.entries[o.value].scenario)"),
    ['brecourt','brecourt-real']);
  for (const seed of ['-1','2.5','oops','9007199254740992']) {
    assert.ok(await run(`startSeed('${seed}'); gallery.open && find('#customSeed').validity.customError && viewer.M.meta.seed===42`));
  }
  console.log('ok   '+ids.length+' setups in '+rows+' listings, campaign search and custom seed validation');

  // Zero is valid. It must not be replaced by a random seed.
  const chosen = await checkRun("startSeed('0')",0);
  assert.notDeepEqual(chosen.positions,first.positions);
  const fresh = await checkRun("click('#newRun')");
  assert.notEqual(fresh.seed,chosen.seed);
  assert.notDeepEqual(fresh.positions,chosen.positions);
  assert.deepEqual((await checkRun('history.back()',0)).positions,chosen.positions);
  assert.deepEqual((await checkRun('history.forward()',fresh.seed)).positions,fresh.positions);
  // The alternate listening model is a run input. Compare on the
  // same seed and return to the standard model before continuing.
  const adaptive = await checkRun("click('#runnav [data-hearing]')",fresh.seed);
  assert.equal(adaptive.query.hearing,'adaptive');
  assert.ok(await run("viewer.M.meta.options.variants.includes('auditory_habituation')"));
  assert.match(adaptive.title,/adaptive hearing/i);
  const standard = await checkRun("click('#runnav [data-hearing]')",fresh.seed);
  assert.equal(standard.query.hearing,undefined);
  assert.deepEqual(standard.positions,fresh.positions);
  assert.ok(await run("!viewer.M.meta.options.variants.includes('auditory_habituation')"));
  console.log('ok   same-seed hearing comparison and return to the original inputs');
  const limit = await run('viewer.M.watch.limit');
  // Exercise the longer rerun without waiting 30 simulated minutes to
  // reveal its button. The seed, initial positions and deadline must agree.
  const longer = await checkRun("click('#longer')",fresh.seed);
  assert.equal(longer.query.extended,'1');
  assert.equal(await run('viewer.M.watch.limit'),2*limit);
  assert.deepEqual((await checkRun('history.back()',fresh.seed)).positions,fresh.positions);
  assert.equal(await run('viewer.M.watch.limit'),limit);
  assert.deepEqual((await checkRun('history.forward()',fresh.seed)).positions,longer.positions);
  assert.equal(await run('viewer.M.watch.limit'),2*limit);
  await run(`history.pushState(null,'','?scene=brecourt&seed=-1'); dispatchEvent(new PopStateEvent('popstate'))`);
  assert.match(await run("find('#gallery.open #galNotice')?.innerText"),/seed/i);
  assert.equal(await run("viewer.M.meta.seed"),fresh.seed);
  console.log('ok   custom and random seeds, repeatable runs and time limits on Back and Forward, invalid link rejected');
  // The El Firdan card offers both force variants and their background. Opening
  // it must preserve both catalogue filters and a running simulation.
  await run(`find('#galSearch').value='el fierdan';
    find('#galSearch').dispatchEvent(new Event('input'))`);
  assert.deepEqual(await run('gallery.cards.map(i=>gallery.entries[i].scenario)'),['el-firdan']);
  await run(`find('#galSearch').value='firdan';
    find('#galSearch').dispatchEvent(new Event('input'))`);
  assert.deepEqual(await run('gallery.cards.map(i=>gallery.entries[i].scenario).sort()'),
    ['el-firdan']);
  assert.deepEqual(await run("[...find('#previewVariant').options].map(o=>gallery.entries[o.value].scenario)"),
    ['el-firdan','el-firdan-no-missiles']);
  await run("click('#galPeek .readBackground')");
  await until("find('#study')?.open");
  await run("click('#exitStudy')");
  assert.ok(await run("gallery.open && gallery.cards.length===1 && find('#galSearch').value==='firdan'"));
  await run(`find('#previewVariant').selectedIndex=1; find('#previewVariant').dispatchEvent(new Event('change')); startSeed('1')`);
  await until("viewer.M.scenario==='el-firdan-no-missiles' && viewer.M.meta.seed===1 && !gallery.open");
  // Both variants brief the two sides identically. Adding or removing the
  // missile teams must leave the crews' initial expectations alone.
  const briefing = [
    {heading:Math.PI,source:'Briefing',kind:'resistance',strength:'possible'},
    {heading:0,source:'Briefing',kind:'armour',strength:'likely'},
  ];
  const sides = '[0,1].map(side=>expectedAt(viewer.M.persons.findIndex(p=>p.side===side),0))';
  assert.deepEqual(await run(sides),briefing);
  await run("click('#runnav [data-defence]')");
  await until("viewer.M.scenario==='el-firdan' && viewer.M.meta.seed===1 && !gallery.open && !find('#background').hidden");
  assert.deepEqual(await run(sides),briefing);
  await run(`if(!viewer.playing) click('#play'); window.firdan=viewer.M.session; click('#background')`);
  await until("find('#study')?.open");
  const view = '[viewer.tNow,viewer.M.meta.seed,cam.tx,cam.ty,cam.zoom,cam.tilt,cam.yaw,location.href]';
  const held = await run(view);
  await delay(350);
  assert.deepEqual(await run(view),held);
  await run("click('#exitStudy')");
  await until('viewer.tNow>'+held[0]);
  assert.ok(await run("viewer.M.session===firdan && !find('#study').open && !gallery.open && !lensState().at(-1)"));
  assert.equal(await run('location.href'),held.at(-1));
  console.log('ok   El Firdan historical background preserves catalogue filters and the active simulation');
  // Exercise the complete path from the engine to the rendered observer.
  // The first tank's commander expects resistance without a single mark,
  // even though there are other platforms and people right in the frame.
  await run(`(async()=>{
    if(viewer.playing) click('#play');
    window.bv=await import('rb/beliefs.js');
    window.fieldMarks=await import('rb/field-markers.js');
    window.picture=()=>bv.beliefView();
    window.jump=t=>viewer.set({tNow:t});
    const k=viewer.M.platforms.findIndex(v=>v.side===0 && v.class==='tank');
    window.tank=k;
    [viewer.Selection.id,viewer.Selection.veh]=[-1,k];
    jump(0); key('b');
  })()`);
  await until("find('#inspect .observations') && picture()?.h===viewer.M.platforms[tank].crew[0][1] && !viewer.M.session.waiting");
  const opening = "find('#inspect .prior')?.innerText";
  assert.equal(await run(opening),'Briefing · Possible resistance to the west');
  assert.deepEqual(await run('picture().known'),{friendly:0,hostile:0,unknown:0});
  assert.ok(await run("!picture().list.length && !picture().alert && !find('#inspect [data-mark]') && !find('#inspect .alert')"));
  await run("click('#fitMarks'); key('r'); key('k')");
  await until("fieldMarks.vehicles.has(tank)");
  assert.ok(await run(`fieldMarks.vehicles.size===1 && !fieldMarks.people.size &&
    viewer.M.screen.every((v,i)=>i%3===2 || !Number.isFinite(v)) &&
    !find('#people').open && !find('#moments').classList.contains('open')`));
  await run("jump(30)");
  await until("viewer.M.T.at(-1)>=30 && !viewer.M.session.waiting && find('#inspect [data-mark]') && picture().t===30");
  assert.deepEqual(await run('expectedAt(picture().h)'),briefing[0]);
  assert.ok(await run("!picture().prior && !find('#inspect .prior')"),'contact evidence takes precedence');
  assert.ok(await run("picture().list.some(m=>m.affiliation==='unknown')"));
  assert.ok(await run("picture().list.every(m=>m.label!=='Gun' && m.at<=30)"));
  // Find a real warning without depending on a particular soldier's ID.
  const warned = await run(`viewer.M.persons.findIndex((_,h)=>
    expectedAt(h) && Number.isFinite(observations.alertAt(viewer.M.bel,h,viewer.tNow)?.heading))`);
  assert.ok(warned>=0,'an observer has both a briefing and a recent warning');
  await run(`[viewer.Selection.id,viewer.Selection.veh]=[${warned},-1]`);
  await until(`picture()?.h===${warned} && find('#inspect .alert')?.innerText.includes('Suspected threat')`);
  assert.ok(await run("!picture().prior && !find('#inspect .prior')"),'a recent warning replaces the guess');
  await run('[viewer.Selection.id,viewer.Selection.veh]=[-1,tank]');
  await until("find('#seat0')?.getAttribute('aria-pressed')==='true' && find('#inspect [data-mark]')");
  console.log('ok   estimates from orders, both El Firdan briefings, no target marks, contact and warning precedence');
  await run("window.chosen=find('#inspect [data-mark]').dataset.mark; click('#inspect [data-mark]')");
  await until("find('#inspect [data-mark][aria-pressed=true]')");
  assert.ok(await run("chosen===bv.BV.focus && picture().list.some(m=>m.key===chosen)"));
  // Frame only the observer and their estimates in the remaining space
  // above a phone's inspector, including on a manual transition to Belief.
  await send('Emulation.setDeviceMetricsOverride',{width:390,height:844,mobile:false,deviceScaleFactor:1});
  await until('cam.W===390 && cam.H===844');
  await run("key('b')");
  await until("!picture() && !find('#inspect .observations')");
  await run("key('b')");
  await until("find('#inspect .observations') && !bv.BV.fit && picture()?.t===30");
  const phone=await run(`({top:find('#inspect').getBoundingClientRect().top,width:cam.W,zoom:cam.zoom,yaw:cam.yaw,
    positions:[picture().pos,...picture().list.map(m=>[m.x,m.y])].map(p=>camera.project(...p,1))})`);
  assert.ok(phone.positions.every(([x,y])=>x>0 && x<phone.width && y>0 && y<phone.top),
    'all contacts above the phone inspector '+JSON.stringify(phone));
  await send('Emulation.setDeviceMetricsOverride',{width:1200,height:750,mobile:false,deviceScaleFactor:.5});
  await until('cam.W===1200 && cam.H===750');
  await run("click('#inspect [data-mark]')");
  await until("bv.BV.focus===chosen");
  await run("click('#seat1')");
  await until("find('#seat1')?.getAttribute('aria-pressed')==='true'");
  assert.ok(await run("picture().h===viewer.M.platforms[tank].crew[1][1] && bv.BV.focus===null"));
  await run("key('p')");
  await until("cam.close && cam.follow===picture().h && fieldMarks.vehicles.has(tank)");
  await run("key('p'); key('j'); click('#seat0')");
  await until("!cam.close && !cam.field && find('#seat0')?.getAttribute('aria-pressed')==='true'");
  await run("click('#inspect [data-mark]'); jump(61)");
  await until("viewer.M.T.at(-1)>=61 && !viewer.M.session.waiting && find('#seat0')?.getAttribute('aria-pressed')==='true'");
  assert.ok(await run("!cam.field && picture().t===61 && picture().list.length && picture().order && !lensState().at(-1)"));
  assert.ok(await run("bv.BV.focus===chosen && picture().list.some(m=>m.key===chosen)"));
  await run("jump(0)");
  await until("viewer.M.T[0]===0 && !viewer.M.session.waiting && !find('#inspect [data-mark]')");
  assert.ok(await run("picture().t===0 && !picture().list.length && !lensState().at(-1)"));
  assert.equal(await run(opening),'Briefing · Possible resistance to the west');
  console.log('ok   commander and gunner beliefs, hidden units, contact focus, phone, map, third person, live window and rewind');

  // A cached following window may be decoded before the observer gets
  // there. Fetch it, pause, rewind inside the first window and cut at the
  // exact seam. The visible timeline and observer stay in the first
  // interval until that instant.
  await run(`(async () => {
    const {liveReady} = await import('rb/live.js');
    window.currentWindow = viewer.M;
    window.currentSpans = currentWindow.watch.spans;
    window.seam = currentWindow.T.at(-1);
    viewer.set({playing:true, tNow:seam-.5});
    liveReady(currentWindow);
    viewer.set({playing:false,tNow:0});
  })()`);
  await until("!!viewer.M.session.next");
  assert.ok(await run("viewer.M===currentWindow && viewer.M.watch.spans===currentSpans && !picture().list.length && !viewer.M.session.waiting"));
  await run('jump(seam)');
  await until("viewer.M.T[0]===seam && picture()?.t===seam && !viewer.M.session.waiting");
  assert.ok(await run("!viewer.M.session.next && !lensState().at(-1)"));
  console.log('ok   adjacent live window switches at its own time, preserving the old picture on rewind');

  // A familiar stream has no target. This seed also contains a
  // separate localised sound. Verify the experiment from a shared URL
  // and rewind to before the listener made this observation.
  await run(`history.pushState(null,'','?scene=hedgerow&seed=2&sel=39&belief=1&camera=aerial&t=197&play=0&hearing=adaptive');
    dispatchEvent(new PopStateEvent('popstate'))`);
  await until("viewer.M.scenario==='hedgerow' && viewer.tNow===197 && picture()?.h===39 && find('.backgroundFire')");
  assert.match(await run('find(".backgroundFire").textContent'),/no new bearing/i);
  assert.ok(await run('picture().background<=197 && picture().list.some(m=>m.source==="sound" && m.err>0)'));
  // A seed link and a change of hearing model should reopen the same
  // moment, including the selected listener and the aerial framing.
  await run(`Object.defineProperty(navigator,'clipboard',{value:{writeText:async s=>{window.copied=s;}}});
    // The URL holds degrees while the camera holds radians.
    window.framing=()=>[cam.field,cam.tx,cam.ty,cam.zoom,cam.rot,cam.tilt.toFixed(12)];
    window.savedFraming=framing();
    click('#copyView')`);
  await until('!!window.copied');
  const params=new URL(await run('copied')).searchParams;
  assert.deepEqual(['scene','seed','t','sel','belief','play','hearing','replay'].map(k=>params.get(k)),
    ['hedgerow','2','197','39','1','0','adaptive',null]);
  assert.equal(await run("find('#copyView').hidden"),false);
  assert.ok(await run("find('#inspect [data-hearing]')?.offsetWidth>0"));
  await run(`window.previous=viewer.M.session; click('#inspect [data-hearing]')`);
  await until("viewer.M.session!==previous && viewer.M.T.at(-1)>=197 && picture()?.h===39 && !viewer.M.session.waiting");
  assert.ok(await run("viewer.tNow===197 && !viewer.playing && !find('.backgroundFire') && !new URLSearchParams(location.search).has('hearing')"));
  assert.deepEqual(await run('framing()'),await run('savedFraming'));
  await run(`history.pushState(null,'',copied); dispatchEvent(new PopStateEvent('popstate'))`);
  await until("viewer.tNow===197 && picture()?.h===39 && find('.backgroundFire')");
  assert.deepEqual(await run('framing()'),await run('savedFraming'));
  console.log('ok   copied live seed link and hearing comparison reopen the same observer, time and camera');
  await run('jump(190)');
  await until("picture()?.t===190 && !viewer.M.session.waiting && !find('.backgroundFire')");
  assert.equal(await run('Number.isFinite(picture().background)'),false);
  console.log('ok   local background fire, separate directional sound and rewind');

  // Change one experiment while keeping the other and the camera.
  // An independent sound can draw attention while familiar fire continues.
  await run("jump(199)");
  await until("picture()?.t===199 && picture()?.h===39 && !viewer.M.session.waiting");
  await run("window.beforeFocus=framing(); window.previous=viewer.M.session; click('#inspect [data-attention]')");
  const reader = 'viewer.M.session!==previous && picture()?.h===39 && picture()?.t===199 && !viewer.M.session.waiting && !viewer.playing';
  await until(reader+" && find('#inspect .attention') && find('.backgroundFire')");
  assert.deepEqual(await run('framing()'),await run('beforeFocus'));
  assert.deepEqual(await run("[picture().background,picture().attention.focus.kind,picture().attention.focus.cue,picture().attention.focus.active]"),
    [193.5,'sound','gunfire',true]);
  assert.deepEqual(await run("['hearing','attention'].map(k=>find('#inspect [data-'+k+']').getAttribute('aria-pressed'))"),['true','true']);
  await run("window.copied=''; click('#copyView')");
  await until("!!copied");
  const both=new URL(await run('copied')).searchParams;
  assert.deepEqual(['scene','seed','sel','t','play','hearing','attention'].map(k=>both.get(k)),
    ['hedgerow','2','39','199','0','adaptive','shared']);
  await run('window.previous=viewer.M.session; history.back()');
  await until(reader+" && find('.backgroundFire') && !find('#inspect .attention')");
  assert.deepEqual(await run('framing()'),await run('beforeFocus'));
  assert.ok(await run("!picture().attention && !viewer.M.meta.options.variants.includes('shared_attention')"));
  await run('window.previous=viewer.M.session; history.forward()');
  await until(reader+" && find('.backgroundFire') && picture()?.attention?.focus?.active");
  await run("window.previous=viewer.M.session; click('#inspect [data-hearing]')");
  await until(reader+" && !find('.backgroundFire') && picture()?.attention?.focus?.active");
  assert.ok(await run("viewer.M.meta.options.variants.includes('shared_attention') && !new URLSearchParams(location.search).has('hearing')"));
  console.log('ok   independent attention and habituation, observer, camera, copied link and history');

  // The gunner's search to the south changes what he sees, while the
  // figures' sides remain unknown. Compare the actual marks in Belief.
  // jump() changes the clock before the next frame requests a rewind.
  // Wait for the sample window covering the new time as well.
  const gunner = "viewer.M.T[0]<=144 && viewer.M.T.at(-1)>=144 && (!viewer.M.session.closed || viewer.M.T.at(-1)>144)"+
    " && picture()?.h===47 && picture()?.t===144 && !viewer.M.session.waiting && !viewer.playing";
  const unknown = "picture().list.filter(m=>m.affiliation==='unknown').length";
  await run("viewer.Selection.id=47; jump(144)");
  await until(gunner);
  assert.equal(await run(unknown),4);
  await run("window.previous=viewer.M.session; click('#inspect [data-attention]')");
  await until("viewer.M.session!==previous && "+gunner);
  assert.equal(await run(unknown),2);
  console.log('ok   the same gunner spots two extra unidentified figures with shared attention');

  // The unplaced report is dated to the listening pass. It must neither
  // appear for an unrelated observer nor predate that observation.
  await run(`history.pushState(null,'','?scene=lanzerath&seed=7&sel=0&belief=1&camera=aerial&t=40.2&play=0&attention=shared');
    dispatchEvent(new PopStateEvent('popstate'))`);
  await until("viewer.M.scenario==='lanzerath' && picture()?.h===0 && picture()?.t===40.2 && find('.unplacedFire')");
  assert.deepEqual(await run('[picture().attention.focus.kind,picture().attention.unplaced,picture().alert?.incoming]'),
    ['message',{at:40,kind:'message',cue:'contact'},35]);
  assert.match(await run("find('#inspect .attention').textContent"),/contact report/i);
  assert.ok(await run("!viewer.playing && find('#inspect .alert') && !find('.backgroundFire')"));
  await run("viewer.Selection.id=1");
  await until("picture()?.h===1 && !find('.unplacedFire')");
  // As in the guide, display a completed listening step two tenths later.
  await run("viewer.Selection.id=0; jump(39.7)");
  await until("picture()?.h===0 && picture()?.t===39.7 && picture().attention?.focus?.active && !find('.unplacedFire')");
  assert.equal(await run("picture().attention.focus.start"),39.5);
  await run("jump(36.7)");
  await until("picture()?.t===36.7 && picture().attention?.focus?.kind==='sound' && !find('.unplacedFire')");
  await run("jump(47)");
  await until("picture()?.t===47 && !!find('.unplacedFire')");
  assert.equal(await run("picture().attention.unplaced.at"),42.5);
  await run("jump(48)");
  await until("picture()?.t===48 && !find('.unplacedFire')");
  console.log('ok   unplaced gunfire during a message, independent alarm, observer changes, rewind and expiry');

  // Play a command decision twice. Only received reports can be acted
  // upon. A receipt and the physical handover have different clocks.
  await run(`history.pushState(null,'','?scene=drill-battalion-relief&seed=1&play=0');
    dispatchEvent(new PopStateEvent('popstate'))`);
  await until("viewer.M.relief && !find('#duty').hidden && find('#duty [data-decide]')");
  await run("click('#duty [data-decide]')");
  await until("find('#duty [data-policy=right]:enabled') && viewer.tNow===49.9");
  assert.equal(await run("viewer.M.relief.roles.size"),11);
  assert.equal(await run("!!find('#duty [data-scout]')"),false);
  await run("click('#duty [data-policy=right]')");
  await until("viewer.M.relief?.policy==='right' && viewer.playing");
  await run("click('#play'); jump(86)");
  await until("viewer.M.T.at(-1)>=86 && !viewer.M.session.waiting && find('#duty').innerText.includes('24 · 0 confirmed')");
  assert.ok(await run("location.search.includes('dispatch=right') && viewer.M.meta.seed===1"));
  assert.equal(await run("viewer.M.relief.events.find(e=>e.kind==='delivered').post"),1);
  await run("click('#duty [data-watchtab=log]'); jump(2)");
  await until("viewer.M.T[0]<=2 && !viewer.M.session.waiting && find('#clock').textContent==='0:02' && find('#duty [data-time]')");
  assert.ok(await run("[...document.querySelectorAll('#duty [data-time]')].every(b=>+b.dataset.time<=2)"));
  await run("click('#duty [data-watchtab=roles]'); click('#duty [data-person=\"4\"]')");
  await until("cam.follow===4 && find('#inspect h2')?.innerText==='Carrier'");
  await run("key('b')");
  await until("picture()?.h===4 && find('#duty').hidden");
  await run("history.back()");
  await until("viewer.M.relief?.policy==='auto' && viewer.tNow===49.9 && find('#duty [data-policy=left]:enabled')");
  assert.ok(await run("!viewer.playing && !location.search.includes('dispatch=')"));
  console.log('ok   order, carrier, receipt, log rewind, observer privacy and return to decision');

  // The escort takes the actual load in a live engagement. Check the
  // status, attribution and count on both sides of a window boundary.
  await run(`history.pushState(null,'','?scene=battalion-crossroads&seed=1&t=64.9&play=0');
    dispatchEvent(new PopStateEvent('popstate'))`);
  await until("viewer.M.scenario==='battalion-crossroads' && !viewer.playing && find('#duty [data-policy=right]:enabled')");
  assert.deepEqual(await run("[viewer.M.np,find('#duty [data-policy=left]').innerText,find('#duty [data-policy=right]').innerText]"),
    [177,'West first','East first']);
  const followStatus=(id,word)=>`find('#duty .watchFollow[data-person="${id}"]')?.innerText.includes('${word}')`;
  const watchTime=async (time,check)=>{
    await run('jump('+time+')');
    await until("viewer.M.T[0]<=viewer.tNow && viewer.M.T.at(-1)>=viewer.tNow && !viewer.M.session.waiting && ("+check+")");
  };
  await watchTime(69,followStatus(4,'Taking cover'));
  assert.ok(await run("find('#duty').innerText.includes('40 rounds')"));
  await watchTime(80,followStatus(4,'24 to East'));
  await watchTime(104,followStatus(101,'24 to East'));
  assert.ok(await run("find('#duty').innerText.includes('16 rounds') && !find('#duty .watchFollow[data-person=\"4\"]')"));
  await run("click('#duty .watchFollow')");
  await until("cam.follow===101 && find('#inspect h2')?.innerText==='Reserve escort'");
  await watchTime(136,"find('#duty').innerText.includes('24 · 0 confirmed')");
  await watchTime(182,"find('#duty').innerText.includes('24 · 24 confirmed')");
  await watchTime(81,followStatus(4,'24 to East'));
  assert.ok(await run("find('#duty').innerText.includes('0 · 0 confirmed') && find('#duty').innerText.includes('16 rounds')"));
  console.log('ok   Crossroads, taking cover, following the escort, delivery, receipt and rewind');

  // Keep the same post priority, change only the scout's assignment.
  await run("key('j')");
  await until("!cam.field");
  await run("click('#duty [data-decide]')");
  await until("viewer.tNow===64.9 && find('#duty [data-scout=reserve]:enabled')");
  await run("click('#duty [data-scout=reserve]')");
  assert.equal(await run("find('#duty [data-scout=reserve]').getAttribute('aria-pressed')"),'true');
  await run("click('#duty [data-policy=auto]')");
  await until("viewer.M.relief?.keep_scout===true && viewer.playing");
  await run("click('#play')");
  await watchTime(99,followStatus(4,'24 to East'));
  assert.ok(await run("!cam.field && location.search.includes('camera=map')"));
  assert.ok(await run("location.search.includes('scout=reserve') && find('#duty').innerText.includes('Kept with squad')"));
  await run("history.back()");
  await until("viewer.M.relief?.keep_scout===false && viewer.tNow===64.9 && find('#duty [data-scout=escort]:enabled')");
  assert.equal(await run("find('#duty [data-scout=escort]').getAttribute('aria-pressed')"),'true');
  assert.ok(await run("!viewer.playing && !cam.field && !location.search.includes('scout=')"));
  console.log('ok   scout kept in reserve, original carrier retains the load, Back restores escort');

  // Run a short scenario to completion. Its first twelve seconds have
  // no craters. Those must be added when later samples arrive.
  await run(`history.pushState(null,'','?scene=cqb-pair-grenade&seed=1&play=0');
    dispatchEvent(new PopStateEvent('popstate'))`);
  await until("viewer.M.scenario==='cqb-pair-grenade' && !viewer.playing");
  assert.equal(await run('viewer.SCENE.craters'),null);
  assert.ok(await run("find('#duty').hidden"));
  assert.ok(await run("!picture() && !document.body.classList.contains('belief') && !find('#peopleBtn').disabled"));
  assert.equal(await run("find('#background').hidden"),true);
  await run(`click('[data-speed="64"]'); click('#play')`);
  // The worker can announce an early ending before the last document
  // arrives. Wait for that document and a draw before inspecting the GPU scene.
  await until('!viewer.playing && viewer.tNow===viewer.M.duration && viewer.M.T.at(-1)>=viewer.tNow && !viewer.M.session.waiting');
  await run('new Promise(resolve=>requestAnimationFrame(()=>resolve(true)))');
  assert.ok(await run(`viewer.M.outcome && viewer.M.booms.length>0 &&
    viewer.SCENE.craters?.n===viewer.M.booms.length && !lensState().at(-1)`));
  await run(`click('[data-speed="1"]'); click('#play')`);
  await until('viewer.playing && viewer.tNow>0 && viewer.tNow<viewer.M.duration');
  console.log('ok   full live run, later craters, outcome and restart');
  // Attackers in this drill arrive at 90 s. Open on the waiting squad.
  await run(`history.pushState(null,'','?scene=drill-kit-arrival&seed=1&play=0');
    dispatchEvent(new PopStateEvent('popstate'))`);
  await until("viewer.M.scenario==='drill-kit-arrival' && !viewer.playing");
  assert.ok(await run(`cam.field && cam.shot && cam.follow>=0 &&
    viewer.M.persons[cam.follow].side!==viewer.M.meta.attacker &&
    Number.isFinite(viewer.M.X[cam.follow]) && viewer.tNow===0`));
  console.log('ok   waiting squad in view before the attacking force arrives');

  // The approach and bridge use the same replay. Preserve the engine's
  // floodplain while dropping the visible river under the 3D deck.
  await run(`history.pushState(null,'','?scene=remagen-span&seed=1&play=0');
    dispatchEvent(new PopStateEvent('popstate'))`);
  await until("viewer.M.scenario==='remagen-span' && !viewer.playing && cam.shot && viewer.TER.decks?.length===1");
  const crossing=await run(`(async()=>{
    const {groundZ}=await import('rb/scene.js'), {TER,M,SCENE}=viewer;
    const node=(x,y)=>y/TER.cell*TER.nx+x/TER.cell;
    const {W,ppm,data}=SCENE.surface;
    const wear=(x,y)=>data[4*(Math.floor((TER.h-y)*ppm)*W+Math.floor(x*ppm))];
    const k=node(290,176);
    return [cam.field,cam.follow,TER.decks[0].railway,M.ter.height[k],TER.height[k],
      groundZ(290,176)>0,groundZ(290,152)<0,TER.way[node(58,176)],
      wear(58,176)>210,wear(58,152),lensState().at(-1)];
  })()`);
  assert.deepEqual(crossing,[true,0,true,0,-4,true,true,2,true,0,0]);
  console.log('ok   Remagen approach, railway grade, visible river and unchanged simulation heights');

  // A smooth wheel descent should keep the opening subject through a
  // partial third-person transition, with a reversible zoom limit.
  await run(`history.pushState(null,'','?scene=lanzerath-farms&seed=1&play=0');
    dispatchEvent(new PopStateEvent('popstate'))`);
  await until("viewer.M.scenario==='lanzerath-farms' && cam.follow===81 && !viewer.playing && cam.shot && viewer.SCENE.underRoof?.(412,161,0)");
  await run(`window.wheelInFrame=d=>find('#gl').dispatchEvent(new WheelEvent('wheel',
    {clientX:cam.W/2,clientY:cam.H/2,deltaY:d,bubbles:true,cancelable:true}));
    wheelInFrame(-1273)`);
  await until("cam.zoom===cam.zoomT && !!cam.shot?.lead");
  assert.ok(await run("cam.follow===81 && !cam.close && cam.distance<26 && cam.distance>19"));
  await run("wheelInFrame(-322)");
  await until("cam.zoom===cam.zoomT && !!cam.close?.glide");
  assert.ok(await run("cam.follow===81 && cam.distance<14 && cam.distance>9 && cam.tilt>.15 && cam.tilt<.45"));
  await run("wheelInFrame(-505)");
  await until("cam.zoom===cam.zoomT && cam.distance<5.5");
  assert.ok(await run("cam.follow===81 && cam.tilt<.15 && !!cam.close?.glide"));
  await run("wheelInFrame(2800)");
  await until("cam.zoom===cam.minZoom && cam.zoom===cam.zoomT && !cam.close");
  assert.ok(await run("cam.distance>208 && cam.distance<=460.01 && !lensState().at(-1)"));
  console.log('ok   Lanzerath farms, aerial descent, over the shoulder and back to the zoom limit');
  // This action borrows its equipment from 1811. The date belongs to
  // the battle, even when it is outside the pack's naming year.
  await run(`history.pushState(null,'','?scene=rolica-1808&seed=1&play=0');
    dispatchEvent(new PopStateEvent('popstate'))`);
  await until("viewer.M.scenario==='rolica-1808' && !viewer.playing && find('#place').textContent.includes('1808')");
  const campaignTitle=await run("find('#kick').textContent");
  assert.match(campaignTitle,/Peninsular War.*First pass/);
  assert.doesNotMatch(campaignTitle,/1811/);
  console.log('ok   a first pass uses the campaign name and date of the action');
  // The lens used to descend through the second rank of lancers.
  // Clear their hats while keeping the first rider in front.
  await run(`history.pushState(null,'','?scene=drill-cavalry-line&seed=1&play=0');
    dispatchEvent(new PopStateEvent('popstate'))`);
  await until("viewer.M.scenario==='drill-cavalry-line' && cam.shot && viewer.M.hs?.byRider.has(cam.follow)");
  await run("window.rider=cam.follow; wheelInFrame(-3900)");
  await until("cam.zoom===cam.zoomT && !!cam.close?.glide");
  assert.ok(await run(`(async()=>{
    const {groundZ}=await import('rb/scene.js'), mark=fieldMarks.people.get(rider);
    return cam.follow===rider && cam.eye[2]-groundZ(...cam.eye)>2.7 && cam.tilt<.65 &&
      mark?.my>find('#hud').getBoundingClientRect().bottom &&
      mark.py<find('#bar').getBoundingClientRect().top && !lensState().at(-1);
  })()`));
  console.log('ok   maximum zoom clears the rear rank and keeps the lancer on screen');
  // A portrait display can see the horizon. Zooming out must not
  // displace the opening tank to fit the distant corners onto the map.
  await send('Emulation.setDeviceMetricsOverride',{width:390,height:844,deviceScaleFactor:1,mobile:true});
  await run(`history.pushState(null,'','?scene=huppy-1940&seed=1&play=0');
    dispatchEvent(new PopStateEvent('popstate'))`);
  await until("viewer.M.scenario==='huppy-1940' && cam.W===390 && cam.followVeh>=0 && !viewer.playing && fieldMarks.vehicles.has(cam.followVeh)");
  await run(`window.initialTank=cam.followVeh;
    find('#gl').dispatchEvent(new WheelEvent('wheel',
      {clientX:195,clientY:422,deltaY:2600,bubbles:true,cancelable:true}))`);
  await until("cam.zoom===cam.minZoom && cam.zoom===cam.zoomT && !cam.close");
  assert.ok(await run(`(()=>{
    const mark=fieldMarks.vehicles.get(initialTank);
    return mark?.drawn && Math.abs(mark.px-195)<60 && Math.abs(mark.py-422)<100 &&
      cam.distance<210 && !lensState().at(-1);
  })()`));
  assert.ok(await run(`[...fieldMarks.vehicles.values()].every(m=>!m.drawn ||
    document.elementFromPoint(m.px,m.my)===find('#gl'))`));
  console.log('ok   portrait zoom-out keeps the opening tank in view with marks clear of the HUD');

  // With a wide and short viewport the rear corner projects well below
  // the centre of the turret. It must still be above the transport bar.
  await send('Emulation.setDeviceMetricsOverride',{width:2200,height:638,deviceScaleFactor:.5,mobile:false});
  await run(`history.pushState(null,'','?scene=medina-ridge-1991&seed=1&play=0');
    dispatchEvent(new PopStateEvent('popstate'))`);
  await until("viewer.M.scenario==='medina-ridge-1991' && cam.W===2200 && cam.followVeh>=0 && !viewer.playing");
  await run(`find('#gl').dispatchEvent(new WheelEvent('wheel',
    {clientX:1100,clientY:319,deltaY:-1500,bubbles:true,cancelable:true}))`);
  await until("cam.close?.key && cam.zoom===cam.zoomT");
  assert.ok(await run(`(async()=>{
    const {vehiclePose}=await import('rb/vehicles.js'), {groundZ}=await import('rb/scene.js');
    const k=cam.followVeh, [x,y,a]=vehiclePose(k,viewer.tNow), hull=viewer.M.platforms[k].hull;
    const bottom=find('#bar').getBoundingClientRect().top;
    for (const u of [-.5,.5]) for (const v of [-.5,.5]) {
      const X=x+u*hull.length_m*Math.cos(a)-v*hull.width_m*Math.sin(a);
      const Y=y+u*hull.length_m*Math.sin(a)+v*hull.width_m*Math.cos(a);
      if (camera.project(X,Y,groundZ(X,Y))[1]>=bottom) return false;
    }
    return !lensState().at(-1);
  })()`));
  console.log('ok   wide close view keeps the tracks above the timeline');
  finish(0);
} catch (error) {
  console.error(error);
  finish(1);
} finally {
  server.close();
}
