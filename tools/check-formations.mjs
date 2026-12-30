// Called by test-library.mjs against the guide built from archived observations.
import assert from 'node:assert/strict';

async function layout({run,screen}) {
  for (const width of [320,390,768,1280]) {
    await screen(width,840);
    await run('window.frame()');
    assert.deepEqual(await run('[document.documentElement.scrollWidth-document.documentElement.clientWidth,window.glRequests]'),
      [0,0], 'read the observations at '+width+' CSS pixels without WebGL');
  }
}

export async function formations(browser) {
  const {run,local,send,until} = browser;
  const start = local('quatre-bras/index.html');
  const incident = '#unit=69th&seed=1&t=500.5&person=384&view=person';
  await send('Page.navigate',{url:start+incident});
  await until("find('#clock')?.textContent==='8:20.5'");
  assert.equal(await run("find('a[rel=home]').href"),local('index.html'));
  assert.deepEqual(await run("[find('#person').value,find('#ticks').hidden,find('#atImpact button').textContent]"),
    ['384',false,'Select #728']);
  assert.deepEqual(await run("Array.from(document.querySelectorAll('#stages b'),b=>b.textContent)"),
    ['Prone','Standing','Standing','Prone']);
  assert.match(await run("find('#decision').textContent"),/506\.95 s/);
  await layout(browser);
  await run("click('#atImpact button')");
  assert.deepEqual(await run("Array.from(document.querySelectorAll('#atImpact button'),b=>b.textContent)"),
    ['Select #384','Select #385']);
  assert.deepEqual(await run("click('#atImpact p:last-child button');[find('#person').value,find('#ticks').hidden]"),
    ['385',true]);
  assert.match(await run("find('#groupMeter').textContent"),/^51 of 53 /);
  assert.match(await run("click('[data-count=both]');find('#groupMeter').textContent"),/^44 of 53 /);
  assert.match(await run("click('[data-count=ridden_down]');find('#groupMeter').textContent"),/^46 of 53 /);
  await run("click('[data-to=\"600\"]');click('#locateGroup')");
  assert.equal(await run("find('#clock').textContent"),'10:00');
  assert.equal(await run("find('#companies button:last-child').ariaPressed"),'true');
  assert.equal(await run("find('#decisions').hidden"),false);

  await run(`click('[data-cluster="714.5"]')`);
  assert.deepEqual(await run("[find('#groupCount').textContent,find('#groupPerson').options.length]"),
    ['57 surrenders at 11:54.5',58]);
  assert.match(await run("find('#groupPlace').textContent"),/southeast corner.*#748/);
  const follow = key => run("find('#groupPerson').value='"+key+
    "';find('#groupPerson').dispatchEvent(new Event('change'));find('#person').value");
  assert.equal(await follow(748),'748');
  assert.equal(await run("click('#groupSteps button');find('#clock').textContent"),'11:42.5');
  assert.equal(await follow(13),'13');
  assert.equal(await run("click('#groupSteps button:nth-child(3)');find('#clock').textContent"),'11:54.5');
  assert.match(await run("find('#linePeak').textContent"),/167 of 593 at 4:39/);
  await run("find('#lineTest').open=true");
  await layout(browser);
  await run(`click('[data-cluster="659"]')`);
  assert.deepEqual(await run("[find('#groupCount').textContent,find('#groupPerson').options.length]"),
    ['29 surrenders at 10:59',30]);
  assert.match(await run("find('#groupPlace').textContent"),/southwest corner.*#836/);

  // A drag emits more inputs than Chromium permits history changes in a burst.
  await run(`for(let i=0;i<300;i++)typeIn('#time',i%90);click('#example')`);
  await until('location.hash==='+JSON.stringify(incident));
  await send('Page.reload',{ignoreCache:true});
  await until("find('#clock')?.textContent==='8:20.5'&&find('#person').value==='384'");
  assert.equal(await run("find('#ticks').hidden"),false);
  console.log('ok   six formations, simultaneous strikes, overlapping groups and bookmark after scrubbing');
}
