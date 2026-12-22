import { firdan, chapters, seconds, background, reading } from './firdan.js';
import { canal } from './canal.js';
import { clamp, fmtT } from './math.js';
import { PlaybackClock } from './playback.js';

const dialog = document.createElement('dialog');
dialog.id = 'study';
dialog.setAttribute('aria-labelledby','battleName');
const $ = id => dialog.querySelector('#'+id);
const duration = firdan.duration_s;
let time, running, frame, index, map, closeStudy;
const clock = new PlaybackClock();
function build() {
  document.body.append(dialog);
  dialog.innerHTML = `
    <header><div><div class="kicker">Historical map study · October War</div>
      <h1 id="battleName">El Firdan <span>6–8 October 1973</span></h1></div>
      <button id="exitStudy" autofocus>‹ Replays</button>
    </header>
    <div class="studyBody">
      <section class="mapPanel" aria-label="Battle map">
        <div class="chart">
          <div tabindex="0" id="canalMap" aria-label="Suez Canal. Scroll or pinch to zoom, drag to pan, 0 to reset."></div>
          <div class="mapTools"><button data-zoom=".65" aria-label="Zoom out">−</button><button data-zoom="1.5" aria-label="Zoom in">+</button><button data-zoom="0">Fit</button></div>
        </div>
        <div class="mapCaption"><i></i> Egyptian bridgehead <span>Schematic · Symbol positions are approximate</span></div>
      </section>
      <section class="studyCopy">
        <nav aria-label="Study sections">
          <button data-view="story">Battle</button><button data-view="doctrine">Training &amp; doctrine</button><button data-view="sources">Sources</button>
        </nav>
        <div id="studyText">
          <div id="story">
            <div id="chapterDate" class="kicker"></div>
            <h2 id="studyHeading"></h2><p id="account"></p>
            <div id="sides"><div><b>Egypt</b> <span id="egyptStatus"></span></div><div><b>Israel</b> <span id="israelStatus"></span></div></div>
            <h3>What people heard</h3><p id="report"></p><small id="attribution"></small>
          </div>
          <div id="doctrine" hidden>${background.map(([title,text])=>`<h3>${title}</h3><p>${text}</p>`).join('')}</div>
          <div id="sources" hidden><h3>Reading the map</h3><p>This reconstruction follows published accounts. The colours indicate broad areas. Each chapter has the same reading time, even when hours pass between events.</p>
          ${reading.map(([title,text,url])=>`<a target="_blank" rel="noopener noreferrer" href="${url}">${title} ↗</a><p>${text}</p>`).join('')}</div>
        </div>
      </section>
    </div>
    <footer>
      <div id="studySteps" role="group" aria-label="Battle chapters">${chapters.map((c,i)=>`<button data-step="${i}"><b>${c.when}</b>${c.short}</button>`).join('')}</div>
      <div class="studyBar">
        <button id="studyPrev" aria-label="Previous chapter">‹</button><button id="studyPlay"></button><button id="studyNext" aria-label="Next chapter">›</button>
        <input id="studyTime" aria-label="Time in map study" type="range" step=".1" min="0" max="${duration}">
        <output id="studyClock"></output>
        <select id="studySpeed" aria-label="Playback rate"><option value="0.5">½×</option><option selected value="1">1×</option><option value="2">2×</option></select>
      </div>
    </footer>`;
  map = canal($('canalMap'));
  new ResizeObserver(centreStep).observe($('studySteps'));
  $('exitStudy').onclick = () => closeStudy();
  dialog.oncancel = e => { e.preventDefault(); closeStudy(); };
  dialog.querySelector('nav').onclick = e => {
    if (!e.target.dataset.view) return;
    pause();
    view(e.target.dataset.view);
  };
  $('studySteps').onclick = e => {
    const step = e.target.closest('[data-step]');
    if (step) jump(+step.dataset.step);
  };
  $('studyPrev').onclick = ()=>jump(index-1);
  $('studyNext').onclick = ()=>jump(index+1);
  $('studyPlay').onclick = ()=>running ? pause() : play();
  $('studyTime').oninput = e => { view('story'); display(+e.target.value); pause(); };
  dialog.onkeydown = e=>{
    e.stopPropagation(); // The WebGL player keeps its own shortcuts.
    if (e.ctrlKey || e.metaKey || e.altKey || e.target.matches('input,select')) return;
    if (e.key === 'ArrowLeft') jump(index-1);
    else if (e.key === 'ArrowRight') jump(index+1);
    else if (e.key === 'Home') jump(0);
    else if (e.key === 'End') jump(chapters.length-1);
    else if (e.key === ' ' && !e.target.matches('button')) $('studyPlay').click();
    else return;
    e.preventDefault();
  };
  document.addEventListener('visibilitychange',()=>clock.reset());
}
function view(name) {
  for (const b of dialog.querySelectorAll('[data-view]')) {
    const on = b.dataset.view === name;
    b.setAttribute('aria-pressed',String(on));
    $(b.dataset.view).hidden = !on;
  }
  $('studyText').scrollTop = 0;
}
function centreStep() {
  const strip = $('studySteps'), button = strip.children[index];
  if (dialog.open && button) strip.scrollLeft = button.offsetLeft - (strip.clientWidth-button.offsetWidth)/2;
}
function display(t) {
  time = clamp(t,0,duration);
  $('studyTime').value = time;
  const label = fmtT(time)+' / '+fmtT(duration);
  if ($('studyClock').textContent !== label) $('studyClock').textContent = label;
  const i = Math.min(chapters.length-1, Math.floor(time/seconds));
  if (index !== i) {
    index = i;
    const c = chapters[i];
    $('chapterDate').textContent = (i<2 ? c.when : '8 Oct · '+c.when)+' · '+c.place;
    $('studyHeading').textContent = c.heading;
    $('account').textContent = c.account;
    $('report').textContent = c.report;
    $('attribution').textContent = 'Gawrych · pp. '+c.pages;
    $('egyptStatus').textContent = c.egypt;
    $('israelStatus').textContent = c.israel;
    $('studyText').scrollTop = 0;
    $('studyPrev').disabled = i===0;
    $('studyNext').disabled = i===chapters.length-1;
    for (const b of $('studySteps').children) {
      b.setAttribute('aria-current',String(+b.dataset.step===i));
    }
    centreStep();
    map.show(c);
  }
}
function pause() {
  cancelAnimationFrame(frame);
  running = false;
  clock.reset();
  $('studyPlay').textContent = time === duration ? '↻ Replay' : '▶ Play';
}
function advance(now) {
  if (!running) return;
  if (!document.hidden) display(clock.tick(now,true,time,+$('studySpeed').value));
  if (time >= duration) pause();
  else frame = requestAnimationFrame(advance);
}
function play() {
  view('story');
  if (time === duration) display(0);
  running = true;
  $('studyPlay').textContent = '❚❚ Pause';
  frame = requestAnimationFrame(advance);
}
function jump(i) {
  view('story');
  display(clamp(i,0,chapters.length-1)*seconds);
  pause();
}
export function dismissStudy() {
  if (dialog.open) { pause(); dialog.close(); }
}
export function showStudy(params,exit) {
  if (!map) build();
  closeStudy = exit;
  if (!dialog.open) dialog.showModal();
  map.fit();
  index = -1;
  display(Number(params.get('t')) || 0);
  pause();
  const pane = params.get('view');
  if (pane === 'doctrine' || pane === 'sources') view(pane);
  else if (params.get('play') === '1' || (!params.has('play') && !params.has('t') && !matchMedia('(prefers-reduced-motion: reduce)').matches)) play();
  else view('story');
}
