#!/usr/bin/env node
// Exercise a fresh checkout and its single-file edition in a real browser,
// including a browser with no access to site storage or the network.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { formations } from './check-formations.mjs';
import { headless } from './headless.mjs';
import { render, serveViewer } from './viewer-server.mjs';

const scratch = mkdtempSync(join(tmpdir(), 'rb-offline-'));
const cleanScratch = () => rmSync(scratch, {force:true, recursive:true});
process.once('exit', cleanScratch);
const offline = join(scratch, 'library.html');
let startSlow, abortSlow;
const connected = new Promise(resolve=>{ startSlow = resolve; });
const closed = new Promise(resolve=>{ abortSlow = resolve; });
const server = await serveViewer({ fixture(path, req, res) {
  if (path === '/gallery/index.json' || path === '/replay.json') {
    res.writeHead(404); res.end(); return true;
  }
  if (path === '/slow.json') {
    res.writeHead(200); res.write('{"meta":');
    res.once('close', abortSlow);
    startSlow();
    return true;
  }
}});
// The desktop checks exercise CSS layout, picking, camera and playback.
// Keep those viewports at full CSS size while limiting software raster work.
const scale = width => width >= 800 ? .5 : 1;
const {send, ready, built, loadDocument, finish} = await headless({width:1280, height:800,
  deviceScaleFactor:scale(1280), timeout:420000, verbose:!!process.env.RB_VERBOSE});
async function run(expression) {
  const {result, exceptionDetails:e} = await send('Runtime.evaluate', {
    expression, returnByValue:true, awaitPromise:true, userGesture:true,
  });
  if (e) throw Error(e.exception?.description || e.text);
  return result.value;
}
async function until(expression) {
  const end = Date.now() + 60000;
  while (!await run(expression)) {
    if (Date.now() > end) throw Error('Timed out waiting for ' + expression);
    await delay(100);
  }
}
const screen = (width,height) => send('Emulation.setDeviceMetricsOverride',
  {width, height, deviceScaleFactor:scale(width), mobile:false});

try {
  execFileSync('python3', ['-B',fileURLToPath(new URL('viewer-offline',import.meta.url)),
    '--manifest',join(render,'examples/starter.json'),'--all','--out',offline]);
  await send('Page.addScriptToEvaluateOnNewDocument', {source:`
    Object.defineProperty(window, 'localStorage', {get() { throw Error('Storage blocked'); }});
    Object.defineProperty(navigator, 'clipboard', {value:{writeText:async link=>{ window.link=link; }}});
    window.glRequests = 0;
    const original = HTMLCanvasElement.prototype.getContext;
    HTMLCanvasElement.prototype.getContext = function(name, ...args) {
      if (name.includes('webgl')) ++window.glRequests;
      return original.call(this, name, ...args);
    };
    window.find = selector => document.querySelector(selector);
    window.click = selector => find(selector).click();
    window.typeIn = (selector, text) => {
      const el = find(selector);
      el.value = text; el.dispatchEvent(new Event('input'));
    };
    window.frame = () => new Promise(r => requestAnimationFrame(()=>requestAnimationFrame(()=>r(true))));
  `});
  await send('Emulation.setEmulatedMedia', {features:[{name:'prefers-reduced-motion',value:'reduce'}]});
  await send('Page.navigate', {url:server.url+'/'});
  await ready;
  assert.deepEqual(await run(`[glRequests,find('#galNotice').hidden,
    document.querySelectorAll('#galList .row').length,document.querySelectorAll('#galPeek .run').length]`),
    [0,true,5,2]);
  // The atlas contains just the five recorded historical scenarios.
  assert.equal(await run("typeIn('#galSearch','el firdan'); document.querySelectorAll('#galList .row').length"),0);
  assert.equal(await run(`typeIn('#galSearch','brecourt'); find('#galTitle').textContent`),'1 scenario');
  assert.equal(await run(`typeIn('#galSearch','nothing-matches'); !!find('#galList .empty')`),true);
  await run("click('#galReset')");
  await screen(375,667);
  await run("frame()");
  assert.deepEqual(await run(`[find('#galCategory').value,find('#galCategory').offsetWidth>0,find('#galTabs').offsetWidth]`), ['real',true,0]);
  await run("find('#galCategory').value='train'; find('#galCategory').dispatchEvent(new Event('change'))");
  assert.equal(await run("find('#galTabs .on').dataset.tab"),'train');
  await run("find('#galCategory').value='real'; find('#galCategory').dispatchEvent(new Event('change'))");
  assert.equal(await run(`click('#galList .row[data-i="0"] .info'); find('#galPeek').offsetWidth > 0`),true);
  await run("click('#galPeek .back')");
  await screen(1280,800);
  await run("frame()");
  console.log('ok   browse, filter and open details with storage blocked and no WebGL');
  await run(`click('#galPeek .run[data-i="0"]')`);
  await built;
  await run(`(async () => {
    window.viewer = await import('./js/state.js');
    window.cam = (await import('./js/camera.js')).cam;
    const {gl} = await import('./js/gl.js');
    const {people} = await import('./js/field-markers.js');
    window.gallery = (await import('./js/browser.js')).GAL;
    window.readView = () => [viewer.M.meta.seed,viewer.Selection.id,viewer.tNow,viewer.playing,
      cam.follow,cam.tx,cam.ty,cam.zoom,find('#travel')?.textContent];
    window.key = key => find('#gl').dispatchEvent(new KeyboardEvent('keydown',{key,bubbles:true}));
    window.hasMarkers = () => [...people.values()].some(m=>m.drawn && !m.focused);
    window.readShot = () => ({
      aerial:cam.field, switchTo:find('#lens').textContent, person:cam.shot?.person,
      follow:cam.follow, followVeh:cam.followVeh, time:viewer.tNow, playing:viewer.playing,
      range:Math.round(cam.distance), tilt:Math.round(cam.tilt*180/Math.PI),
      yaw:Math.round(cam.yaw*180/Math.PI), error:gl.getError(),
    });
    await (await import('./js/environment.js')).loadEnvironment();
    await frame();
  })()`);
  assert.deepEqual(await run('readView().slice(0,4)'),[1,-1,90,false]);
  assert.equal(await run("find('#copyView').hidden"),false);
  const opening = {aerial:true, switchTo:'Map', person:10, follow:10, followVeh:-1,
    time:90, playing:false, range:45, tilt:60, yaw:-18, error:0};
  assert.deepEqual(await run('readShot()'),opening);
  // Use a later key so a lens reset to the default pitch cannot pass.
  await run('viewer.set({tNow:119}); frame()');
  const tracking = {...opening,time:119,tilt:65,yaw:-14};
  assert.deepEqual(await run('readShot()'),tracking);
  await run("key('j'); frame()");
  assert.deepEqual(await run(`[cam.field,find('#lens').textContent,cam.shot,viewer.tNow,readShot().error]`),
    [false,'Aerial',null,119,0]);
  await run("click('#lens'); frame()");
  assert.deepEqual(await run('readShot()'),tracking);
  assert.equal(await run('hasMarkers()'),true);
  const aidState = () => run(`[viewer.showMarkers,find('#mk').getAttribute('aria-pressed'),
    find('#ov').offsetWidth>0,find('#bar').offsetWidth>0]`);
  await run("key('m'); key('u')");
  assert.deepEqual(await aidState(),[false,'false',false,false]);
  await run("key('u'); frame()");
  assert.deepEqual(await aidState(),[false,'false',true,true]);
  assert.equal(await run('hasMarkers()'),false);
  await run("key('m'); click('#copyView'); frame()");
  assert.deepEqual(await aidState(),[true,'true',true,true]);
  assert.equal(await run('hasMarkers()'),true);
  const aerial = new URL(await run('window.link'));
  assert.deepEqual(['camera','shot','t','play'].map(k=>aerial.searchParams.get(k)),['aerial','1','119','0']);
  assert.ok(Math.abs(Number(aerial.searchParams.get('tilt'))-65)<1e-8);
  await run(`window.old=viewer.M; click('#lens'); history.replaceState(null,'',link);
    dispatchEvent(new PopStateEvent('popstate'))`);
  await until("viewer.M && viewer.M !== old && viewer.tNow===119");
  await run("frame()");
  assert.deepEqual(await run('readShot()'),tracking);
  await run("click('#lens'); frame()");
  console.log('ok   authored aerial opening, lens restoration, marker and UI keys, and a paused aerial link');
  // At Brécourt, #17 surrenders and the wounded #16 is later taken by
  // #10. On death, #16 leaves the living tally but keeps his history.
  const readPrisoner = (id,time) => run(`viewer.Selection.id=${id}; viewer.set({tNow:${time}}); frame().then(()=>[
    find('#inspect [title="Condition"] + .v').textContent,
    find('#inspect [title="Prisoner event"] + .v').textContent,
    find('#tally [title="Living prisoners at this time"]')?.textContent
  ])`);
  assert.deepEqual(await readPrisoner(17,104),['Prisoner','Surrender · 1:44','1 prisoner']);
  assert.deepEqual(await readPrisoner(16,145),['Prisoner','Capture · 2:25 by #10','2 prisoners']);
  const readRoster = () => run(`[find('#personSide').value,find('#personState').value,
    [...document.querySelectorAll('.personRow')].map(r=>r.dataset.person || r.dataset.vehicle)]`);
  await run("click('#force-1-captive'); frame()");
  assert.deepEqual(await readRoster(),['1','captive',['16','17']]);
  await run("typeIn('#personSearch','#17')");
  assert.deepEqual(await readRoster(),['1','captive',['17']]);
  await run(`find('#personState').value='active';
    find('#personState').dispatchEvent(new Event('change'))`);
  assert.deepEqual(await readRoster(),['1','active',[]]);
  await run("click('.noPeople button'); frame()");
  assert.deepEqual(await run("[find('#personSearch').value,find('#personSide').value,find('#personState').value,find('#personPages').hidden]"),
    ['','','',false]);
  await run("click('#personClose'); frame()");
  await run("find('#force-1-captive').focus()");
  assert.deepEqual(await readPrisoner(16,195),['dead','Capture · 2:25 by #10','4 prisoners']);
  assert.equal(await run("document.activeElement.id"),'force-1-captive');
  await run("click('#force-1-captive'); frame()");
  assert.deepEqual(await readRoster(),['1','captive',['17','18','20','21']]);
  await run("click('#personClose'); frame()");
  await readPrisoner(16,144.9);
  assert.equal(await run("!!find('#inspect a.plink')"),false);
  assert.equal(await run(`find('#tally [title="Living prisoners at this time"]').textContent`),'1 prisoner');
  await readPrisoner(16,145);
  await run(`click('#inspect a.plink[data-p="10"]'); frame()`);
  assert.equal(await run("find('#inspect h2').textContent"),'Rifleman 10');
  console.log('ok   surrender, capture, later death, rewind and a link to the captor');
  await run("click('#watchChapters button:last-child')");
  await until("find('#travel')?.textContent === '161 m' && cam.follow === -1");
  assert.deepEqual(await run(`[viewer.tNow,viewer.playing,viewer.Selection.id,find('#displacement').textContent,find('#pathStay').textContent]`),
    [240,false,8,'97 m','0:49 from 3:11']);
  await run("find('#compareSeed').value='2'; find('#compareSeed').dispatchEvent(new Event('change'))");
  await until("find('#otherTravel')?.textContent === '115 m'");
  assert.deepEqual(await run("[find('#otherDisplacement').textContent,find('#fitPath').textContent]"),['72.8 m','Fit both']);
  assert.equal(await run("find('#pathEvents button').textContent"),'Seed 2 · Died at 1:56');
  await run("click('#peopleBtn')");
  assert.equal(await run("find('#people').open && document.activeElement === find('#personSearch')"),true);
  assert.equal(await run(`click('#personNext'); document.querySelectorAll('.personRow').length`),6);
  assert.equal(await run(`typeIn('#personSearch','assault team #8'); find('.personRow').dataset.person`),'8');
  await run("click('.personRow button[aria-label]')");
  await until("!find('#people').open && cam.follow === 8");
  await run(`click('.pathRanges [data-seconds="60"]'); frame()`);
  await run("click('#fitPath'); frame()");
  const expected = await run('readView()');
  assert.equal(expected[4],-1);
  assert.notEqual(expected.at(-1),'161 m');
  await run("click('#copyView')");
  const link = new URL(await run('window.link'));
  assert.equal(link.searchParams.get('gallery'),'examples/starter.json');
  assert.equal(link.searchParams.get('camera'),'map');
  for (const key of ['shot','tilt']) assert.equal(link.searchParams.has(key),false);
  assert.deepEqual(['t','play','tab','trail','sel','compare'].map(k=>link.searchParams.get(k)),['240','0','path','60','8','2']);
  await run(`window.old = viewer.M; click('#pathStart'); history.replaceState(null,'',link);
             dispatchEvent(new PopStateEvent('popstate'))`);
  await until("viewer.M !== old && find('#travel')?.textContent && viewer.tNow === 240");
  await until("find('#otherStats') && !find('#otherStats').hidden");
  assert.equal(await run('cam.field'),false);
  assert.deepEqual(await run('readView()'),expected);
  await run("click('#pathEvents button'); frame()");
  assert.deepEqual(await run("[viewer.tNow,viewer.playing]"),[116,false]);
  await run("click('#pathStart'); frame()");
  assert.equal(await run("find('#pathEvents').childElementCount"),0);
  console.log('ok   sampled distances, recorded death, search by unit and ID, and a paused view link round trip');
  await run(`click('#runnav [data-run="1"]')`);
  await until("viewer.M.meta.seed === 2 && gallery.cur === 1");
  await run("click('#watchChapters button:last-child'); frame()");
  const other = await run('readView()');
  assert.deepEqual(other.slice(0,4),[2,8,240,false]);
  assert.notEqual(other.at(-1),'161 m');
  await run("click('#bv'); frame()");
  assert.equal(await run("find('#pathData').hidden"),true);
  await run("click('#peopleBtn'); frame()");
  assert.equal(await run("find('#tally button[data-state]')"),null);
  assert.ok(await run("find('#inspect .observations') && !find('#ticker').innerText"));
  assert.equal(await run("find('#people').open"),false);
  await run("click('#bv'); frame()");
  assert.equal(await run("find('#pathData').hidden"),false);
  console.log('ok   second seed, matching time and identity, belief mode hides the path');

  await screen(390,844);
  await send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:2});
  await run("click('#fitPath'); frame()");
  const before = await run(`(async () => {
    window.camera = await import('./js/camera.js');
    window.landmark = camera.unproject(195,210);
    return {zoom:cam.zoom,id:viewer.Selection.id,ground:landmark};
  })()`);
  const touch = (type, xs) => send('Input.dispatchTouchEvent', {type,
    touchPoints:xs.map((x,id)=>({id,x,y:210}))});
  await touch('touchStart',[145,245]);
  await touch('touchMove',[120,270]);
  await run('frame()');
  const after = await run('[cam.zoom, ...camera.unproject(195,210)]');
  assert.ok(Math.abs(after[0]/before.zoom-1.5)<0.01, 'pinch scales the map');
  assert.ok(Math.hypot(after[1]-before.ground[0],after[2]-before.ground[1])<0.1, 'pinch keeps the same ground point');
  await touch('touchEnd',[]);
  await run('frame()');
  assert.deepEqual(await run('[viewer.Selection.id,viewer.drag]'), [before.id,null]);
  await touch('touchStart',[170]);
  await touch('touchMove',[215]);
  await touch('touchCancel',[]);
  await run('frame()');
  assert.deepEqual(await run('[viewer.Selection.id,viewer.drag]'), [before.id,null]);
  await run("click('#followPerson'); frame()");
  const visible = `(async () => {
    const pos = (await import('./js/path-panel.js')).currentPath().points.at(-1);
    const z = (await import('./js/scene.js')).groundZ(pos.x,pos.y);
    const [x,y] = camera.project(pos.x,pos.y,z), rect = sel=>find(sel).getBoundingClientRect();
    const box = rect('#inspect');
    return cam.follow === viewer.Selection.id && y > rect('#hud').bottom+20 &&
      y < rect('#bar').top-20 && (x < box.left-20 || y < box.top-20);
  })()`;
  assert.ok(await run(visible), 'followed person is visible above the inspector in portrait');
  await screen(844,390);
  await run('frame().then(frame)');
  assert.ok(await run(visible), 'followed person is visible beside the inspector in landscape');
  await send('Emulation.setTouchEmulationEnabled',{enabled:false});
  console.log('ok   touch zoom holds the map still under the midpoint and preserves the selection');

  // Exercise fractional/touch breakpoints with the full public button set.
  for (const [w,h] of [[320,640],[375,667],[390,844],[481,722],[540,720],[541,720],[760,900],[844,390],[980,740],[981,740],[1024,768]]) {
    await screen(w,h);
    const valid = await run(`(() => {
      const rect = el=>el.getBoundingClientRect(), b = rect(find('#bar'));
      const controls = [...document.querySelectorAll('#bar :is(button,.file,select)')].filter(e=>e.offsetWidth).map(rect);
      const inside = controls.every(c=>c.left>=b.left && c.right<=b.right && c.top>=b.top && c.bottom<=b.bottom);
      return inside && controls.every((a,i)=>controls.slice(i+1).every(c=>a.right<=c.left || a.left>=c.right || a.bottom<=c.top || a.top>=c.bottom));
    })()`);
    assert.ok(valid, 'non-overlapping playback controls at '+w+'×'+h);
  }
  console.log('ok   all playback controls fit from phone through tablet widths');
  // A vehicle chapter can open a matched second run. Switching to the
  // roster or changing the vehicle must never reuse the previous path.
  await screen(1280,800);
  await run(`history.replaceState(null,'','/?gallery=examples/starter.json&scene=montcornet&seed=16&play=0');
    dispatchEvent(new PopStateEvent('popstate'))`);
  await until("viewer.M.meta.seed===16 && viewer.M.meta.scenario==='montcornet' && find('#watchChapters button:last-child')?.textContent.includes('Compare')");
  await run("click('#watchChapters button:last-child'); frame()");
  await until("find('#otherTravel')?.textContent==='781 m' && cam.followVeh===-1");
  assert.deepEqual(await run(`[viewer.Selection.id,viewer.Selection.veh,viewer.tNow,viewer.playing,
    find('#tod').textContent,find('#travel').textContent,find('#compareSeed').value]`),
    [-1,26,480,false,'12:08 UT+1','436 m','2']);
  await run("click('#copyView')");
  assert.equal(await run("find('#pathEvents button').textContent"),'Seed 16 · Knocked out at 6:13');
  const tankLink = new URL(await run('window.link'));
  assert.equal(tankLink.searchParams.get('veh'),'26');
  assert.equal(tankLink.searchParams.get('compare'),'2');
  await run("click('#peopleBtn'); typeIn('#personSearch','R35 #19'); frame()");
  assert.deepEqual(await run("[find('#listVehicles').getAttribute('aria-pressed'),find('.personRow').dataset.vehicle]"),['true','19']);
  await run("click('.choosePerson'); frame()");
  await until("viewer.Selection.veh===19 && !!find('#followVehicle') && !find('#pathData')");
  await run("click('#itP'); frame()");
  assert.deepEqual(await run("[find('#otherStats').hidden,find('#compareSeed').value]"),[true,'']);
  await run("click('#itS'); frame()");
  await until("!!find('.vhit.perforated .impactTime')");
  await run("click('.vhit.perforated .impactTime'); frame()");
  assert.equal(await run("viewer.tNow"),415.5);
  console.log('ok   vehicle comparison cues, local clock, roster switching, link and impact seek');
  // Open a different run and an exact knockout from the library. This loss
  // comes between two crew samples. Seeking to either side must be reversible.
  await run("click('#gal'); typeIn('#galSearch','montcornet'); frame()");
  await until("find('#previewSeed')?.options.length===5");
  await run(`window.choice=(id,label)=>{
    const box=find(id);
    box.value=[...box.options].find(x=>x.text.startsWith(label)).value;
    box.dispatchEvent(new Event('change'));
  }; choice('#previewSeed','Seed 3'); choice('#previewChapter','Knockout')`);
  assert.equal(await run("find('.watchFor').textContent.includes('21:02.1')"),true);
  await run("click('#galPeek .run')");
  await until("viewer.M.meta.seed===3 && viewer.Selection.veh===18 && !!find('[data-sec=vloss]')");
  assert.deepEqual(await run(`[viewer.tNow,viewer.playing,cam.followVeh,
    find('[data-sec=vloss] .sn').textContent,
    find('[data-sec=vloss]').textContent.includes('cannot walk'),
    find('[data-sec=vcrew] .sn').textContent, new URLSearchParams(location.search).get('chapter')]`),
    [1262.1,false,18,'No able crew aboard',true,'2 of 2 seats occupied','0']);
  const readCrew = t => run(`viewer.set({tNow:${t}}); frame().then(()=>[
    !!find('[data-sec=vloss]'),find('[data-sec=vcrew] .sn').textContent,
    find('[data-sec=vcrew]').textContent.includes('down')])`);
  assert.deepEqual(await readCrew(1262),[false,'2 of 2 seats occupied',false]);
  await run("click('#force-0-lost'); frame()");
  assert.deepEqual(await readRoster(),['0','lost',['19']]);
  await run("click('#personClose'); frame()");
  assert.deepEqual(await readCrew(1262.1),[true,'2 of 2 seats occupied',true]);
  await run("click('#force-0-lost'); frame()");
  assert.deepEqual(await readRoster(),['0','lost',['18','19']]);
  assert.equal(await run("find('.personRow').classList.contains('selected')"),true);
  await run("click('#personClose'); frame()");
  assert.deepEqual(await readCrew(1280),[true,'1 of 2 seats occupied',true]);
  await run("click('[data-sec=vloss] .impactTime'); frame()");
  assert.equal(await run("viewer.tNow"),1262.1);
  console.log('ok   seed and chapter picker, exact crew state, later exit and rewind');

  await run(`window.active=viewer.M; window.slow=gallery.openReplay('slow.json',{history:'push'}); void 0`);
  await connected;
  await run("history.replaceState(null,'','/'); dispatchEvent(new PopStateEvent('popstate'))");
  assert.equal(await run('slow'),false);
  await closed;
  assert.equal(await run("viewer.M === active && gallery.open && location.search === ''"),true);
  console.log('ok   navigating back to the library invalidates an unfinished load');

  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls:['http://*','https://*']});
  await loadDocument(pathToFileURL(offline).href);
  await until("location.protocol === 'file:' && !!document.querySelector('body.library #gallery.open')");
  assert.equal(await run('glRequests'),0);
  await run(`find('#previewChapter').value='1'; click('#galPeek .run[data-i="0"]')`);
  await until("find('#title')?.textContent === 'Brécourt Manor' && find('#watchChapters button')");
  await until("find('#travel')?.textContent === '161 m'");
  await run("find('#compareSeed').value='2'; find('#compareSeed').dispatchEvent(new Event('change'))");
  await until("find('#otherTravel')?.textContent === '115 m'");
  assert.equal(await run("find('#copyView').hidden"),true);
  console.log('ok   offline HTML opens and plays a compressed recording with HTTP blocked');
  // Keep HTTP disabled. The report only needs the two archived run groups.
  const notebook = join(scratch, 'evidence.html');
  const fromTools = path => fileURLToPath(new URL(path,import.meta.url));
  execFileSync('python3',['-B',fromTools('panel'),'evidence',
    ...['1-4','5-28'].map(range=>fromTools('../docs/research/montcornet/seeds-'+range+'.txt')),
    '--out',notebook]);
  await loadDocument(pathToFileURL(notebook).href);
  await until("location.pathname.endsWith('evidence.html') && document.getElementById('value')?.textContent==='2'");
  assert.deepEqual(await run(`[find('#n').textContent,document.querySelectorAll('#table tr').length,
    document.querySelectorAll('.mark .zero').length]`), ['24 / 24',24,7]);
  await run("click('.mark:nth-child(12)')");
  assert.equal(await run("find('#selected').textContent.includes('Seed 16Value 7')"),true);
  await run("find('.mark[aria-pressed=true]').dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowRight'}))");
  assert.equal(await run("find('#selected strong').textContent"),'Seed 17');
  await run("click('.band:last-child')");
  assert.deepEqual(await run("[find('#n').textContent,document.querySelectorAll('.mark .empty').length]"),['17 / 24',7]);
  for (const width of [320,390,841,1280]) {
    await screen(width,800);
    await run('frame()');
    assert.ok(await run('document.documentElement.scrollWidth <= innerWidth'), 'notebook layout at '+width);
  }
  await run("find('#batch').selectedIndex=0; find('#batch').dispatchEvent(new Event('change'))");
  assert.deepEqual(await run("[find('#n').textContent,find('#value').textContent]"),['3 / 4','121.014']);
  // Exercise the shortened-window and empty-sample states without requiring a
  // native CLI in the standalone browser suite.
  await run(`{
    const group = selectedCase(), e = group.experiment;
    e.options.time_limit_s=1;
    for (const row of e.seeds) { row.observation='short_deadline'; row.duration_s=1; }
    const b=selectedBand();
    b.value=null; b.observations=0;
    for (const row of b.evidence.seeds) { row.value=null; row.observations=0; row.status='no_observation'; }
    chooseBatch(true);
  }`);
  assert.deepEqual(await run(`[find('#warning').hidden,find('#warning').textContent.includes('40 min'),
    find('#window').textContent.includes('All reached the time limit'),find('#pooled').hidden,
    find('#legend').textContent,find('#n').textContent]`),
    [false,true,true,true,'No pooled observation    ·    × missing','0 / 4']);
  console.log('ok   offline report, missing observations, shortened runs, seed selection and separate pooled quantiles');
  // The guide must work from disk, including its companion recordings
  // and the paired chart. Never attach a video to an unrecorded trial.
  const guide = join(scratch,'guide');
  execFileSync('python3',['-B',fromTools('../docs/research/guide/build.py'),'--out',guide]);
  const local = page => pathToFileURL(join(guide,page)).href;
  await loadDocument(local('index.html'));
  await until("find('#second')?.textContent==='115 m'");
  assert.deepEqual(await run("[find('#first').textContent,find('#note').textContent,glRequests]"),
    ['161 m','In seed 2, the rifleman died at 1:56.',0]);
  for (const width of [320,390,768,840,1280]) {
    await screen(width,830);
    await run('frame()');
    assert.ok(await run('document.documentElement.scrollWidth <= innerWidth'), 'guide layout at '+width);
  }
  await run("typeIn('#scrub','115')");
  assert.equal(await run("find('#note').textContent.includes('died')"),false);
  const deepLink = new URL(await run("find('#compare').href"));
  assert.equal(deepLink.searchParams.get('t'),'115');
  assert.equal(deepLink.searchParams.get('compare'),'2');
  deepLink.search='';
  assert.equal(deepLink.href,local('replays.html'));
  await run("typeIn('#scrub','116')");
  assert.equal(await run("find('#note').textContent.includes('died')"),true);
  await loadDocument(local('montcornet/index.html'));
  await until("find('#included button')?.textContent==='Seed 16'");
  assert.equal(await run("find('a[rel=home]').href"),local('index.html'));
  assert.equal(await run("find('#recording').hidden"),true);
  await run("click('#included button')");
  assert.equal(await run("find('#impact').options.length"),18);
  assert.equal(await run("find('#watch').href"),local('replays.html')+
    '?scene=montcornet&seed=16&t=341.5&veh=27&followVeh=27&speed=1&play=0&zoom=15');
  assert.equal(await run("new URL(find('#leadIn').href).searchParams.get('t')"),'337.5');
  await run("click('.mark:nth-child(13)')");
  assert.equal(await run("find('#recording').hidden"),true);
  await loadDocument(local('la-fiere/index.html'));
  await until("document.querySelectorAll('#plots canvas').length===2");
  assert.deepEqual(await run("click('#zoom'); click('#next'); [find('#cursor').value,...Array.from(document.querySelectorAll('.inside'),e=>e.textContent)]"),
    ['371.6','15','0']);
  assert.equal(await run("find('#plots .coords').textContent.includes('Inside the manor')"),true);
  await run("click('#seeds button:nth-child(7)')");
  assert.deepEqual(await run("Array.from(document.querySelectorAll('.metres'),e=>e.textContent)"),['22.9 m','180.7 m']);
  await run("click('a[rel=home]')");
  await until("find('#second')?.textContent==='115 m'");
  assert.equal(await run("location.href"),local('index.html'));
  await formations({run,local,loadDocument,until,screen});
  await loadDocument(local('replays.html'));
  await until("find('#gallery.open a[rel=home]')");
  assert.equal(await run("find('a[rel=home]').href"),local('index.html'));
  console.log('ok   offline guide, synchronized paths and measured links to the available recordings');
  finish(0);
} catch (error) {
  console.error(error);
  finish(1);
} finally {
  server.close();
  cleanScratch();
}
