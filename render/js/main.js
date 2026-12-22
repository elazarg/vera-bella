// Browse without creating a GL context, downloading a run or starting a worker.
import { firdan } from './firdan.js';
import { M } from './state.js';
import { GAL, galKey, setupGallery, toggleGallery } from './browser.js';

const $ = id => document.getElementById(id);
const q = new URLSearchParams(location.search);
const gallery = q.get('gallery') || 'gallery/index.json';
let loaded = false;
let study, returningTo, visitId = 0;
async function openStudy(initial) {
  const id = ++visitId;
  const url = new URL(location.href);
  const params = initial ? url.searchParams : new URLSearchParams();
  try {
    study = await import('./study.js');
  } catch (error) {
    if (id === visitId) {
      $('loading').style.display = 'none';
      $('status').textContent = 'Could not open the historical study. '+error.message;
      $('status').style.display = 'block';
      toggleGallery(true);
    }
    return false;
  }
  if (id !== visitId) return false;
  if (!M) {
    document.body.classList.add('library');
    $('loading').style.display = 'none';
    $('galClose').textContent = 'Watch featured';
  }
  if (!GAL.open) toggleGallery(true);
  const galleryURL = location.pathname + (params.has('gallery') ? '?gallery='+encodeURIComponent(params.get('gallery')) : '');
  if (!initial && location.protocol !== 'file:') {
    returningTo = location.href;
    const g = url.searchParams.get('gallery');
    url.search = '';
    if (g) url.searchParams.set('gallery',g);
    url.searchParams.set('scene',firdan.scenario);
    history.pushState(null,'',url);
  }
  study.showStudy(params, () => {
    if (returningTo) return history.back();
    study.dismissStudy();
    if (location.protocol !== 'file:') history.replaceState(null,'',galleryURL);
    $('galList').querySelector('.row.pk button')?.focus();
  });
  return true;
}
async function openReplay(src, options) {
  if (src === firdan.file) return openStudy(options?.initial);
  ++visitId;
  returningTo = null;
  study?.dismissStudy();
  document.body.classList.remove('library');
  if (GAL.open) toggleGallery(false);
  if (!M) {
    $('loading').style.display = 'flex';
    $('lmsg').textContent = 'Preparing viewer…';
  }
  try {
    const player = await import('./player.js');
    loaded = true;
    return await player.openReplay(src, options);
  } catch (error) {
    $('lmsg').textContent = 'Viewer unavailable. ' + error.message;
    console.error(error);
    return false;
  }
}
GAL.openReplay = openReplay;

async function visit() {
  const params = new URLSearchParams(location.search);
  if (!params.has('replay') && params.get('scene') === firdan.scenario) return openStudy(true);
  ++visitId;
  study?.dismissStudy();
  const resume = returningTo === location.href;
  returningTo = null;
  if (resume) return; // preserve the gallery and any suspended replay
  const named = GAL.entries.find(e => e.scenario === params.get('scene'));
  const direct = params.get('replay') || named?.src;
  if (!direct && GAL.historical && [...params.keys()].every(k=>k==='gallery')) {
    document.body.classList.add('library');
    $('loading').style.display = 'none';
    $('galClose').textContent = M ? 'Return to replay' : 'Watch featured';
    $('galClose').title = $('galClose').textContent;
    toggleGallery(true);
    return;
  }
  const src = direct || GAL.featured?.src || GAL.entries[GAL.order[0] ?? 0]?.src || 'replay.json';
  const shown = await openReplay(src, {initial:true});
  if (params.get('replay') && !shown && !M && GAL.featured && src !== GAL.featured.src &&
      await openReplay(GAL.featured.src, {initial:true, history:'replace'})) {
    const note = 'That recording is unavailable. Showing ' + GAL.featured.title + '.';
    $('status').textContent = note;
    $('status').style.display = 'block';
  }
  if (!direct && !GAL.featured && GAL.entries.length) toggleGallery(true);
}
function fileOpen(e) {
  const file = e.target.files[0];
  if (file) openReplay(file, {history:'replace'});
  e.target.value = '';
}
$('file').onchange = $('file2').onchange = fileOpen;
addEventListener('dragover', e=>e.preventDefault());
addEventListener('drop', e=>{
  e.preventDefault();
  const file = e.dataTransfer.files[0];
  if (file) openReplay(file, {history:'replace'});
});
addEventListener('keydown', e=>{
  if (loaded || e.ctrlKey || e.altKey || e.metaKey || e.target.closest('input,select,button')) return;
  const k = e.key.toLowerCase();
  if (k === 'g' && !GAL.open) toggleGallery(true);
  else if (k === '/' && GAL.open) { e.preventDefault(); $('galSearch').focus(); }
  else if (galKey(k)) e.preventDefault();
});
addEventListener('popstate', visit);
try {
  const response = await fetch(gallery);
  if (!response.ok) throw Error('HTTP ' + response.status);
  const manifest = await response.json();
  // This authored map is part of the viewer. Keep exports of unrelated
  // packs and custom exercise galleries confined to their own selections.
  if (manifest.entries?.some(e=>e?.pack?.id === '1973') &&
      !manifest.entries.some(e=>e?.scenario===firdan.scenario)) manifest.entries.push(firdan);
  setupGallery(manifest, gallery);
} catch (error) {
  GAL.err = 'No replay list found at ' + gallery + ' (' + error.message + ').';
}
visit();
