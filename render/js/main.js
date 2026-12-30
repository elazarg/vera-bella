// Browse without creating a GL context, downloading a run or starting a worker.
import { readSeed } from './simulation.js';
import { M } from './state.js';
import { GAL, galKey, setupGallery, toggleGallery } from './browser.js';

const $ = id => document.getElementById(id);
const q = new URLSearchParams(location.search);
const gallery = q.get('gallery') || 'gallery/index.json';
const starter = 'examples/starter.json';
let standalone = false, lastRequest, player;
function showLibrary(message = '') {
  ++visitId;
  player?.cancelLoad();
  document.body.classList.add('library');
  $('loading').style.display = 'none';
  $('galNotice').textContent = message;
  $('galNotice').hidden = !message;
  $('galClose').textContent = M ? (M.session ? 'Return to simulation' : 'Return to replay') : GAL.simulator ? 'Start simulation' : 'Watch featured';
  $('galClose').title = $('galClose').textContent;
  $('galClose').hidden = !M;
  toggleGallery(true);
}
function browse() {
  if (location.protocol !== 'file:') {
    const url = new URL(location.href);
    url.search = '';
    if (q.get('gallery')) url.searchParams.set('gallery', q.get('gallery'));
    history.replaceState(null, '', url);
  }
  showLibrary();
}
$('loadBrowse').onclick = browse;
$('loadRetry').onclick = () => {
  if (lastRequest) openReplay(...lastRequest);
  else location.reload();
};
let study, visitId = 0;
async function openStudy(initial = false) {
  const id = ++visitId;
  player?.cancelLoad();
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
  // This is a reading overlay. Leave the chosen scenario, worker,
  // camera, filters and current time exactly where the reader left them.
  if (!M && !GAL.open) showLibrary();
  study.showStudy(params, () => {
    study.dismissStudy();
    if (initial && location.protocol !== 'file:') {
      const back = new URL(location.href);
      back.search = '';
      if (params.has('gallery')) back.searchParams.set('gallery',params.get('gallery'));
      if (document.documentElement.hasAttribute('data-watch')) back.searchParams.set('library','all');
      history.replaceState(null,'',back);
    }
  });
  return true;
}
GAL.showBackground = openStudy;
async function openReplay(src, options) {
  const id = ++visitId;
  lastRequest = [src, options];
  study?.dismissStudy();
  document.body.classList.remove('library');
  if (GAL.open) toggleGallery(false);
  if (!M) {
    $('loadActions').hidden = true;
    $('loading').style.display = 'flex';
    $('lmsg').textContent = 'Preparing viewer…';
  }
  try {
    player ??= await import('./player.js');
    if (id !== visitId) return false;
    const shown = await player.openReplay(src, options);
    if (!shown && id === visitId && !M) $('loadActions').hidden = false;
    return shown;
  } catch (error) {
    if (id !== visitId) return false;
    $('lmsg').textContent = 'Viewer unavailable. ' + error.message;
    $('loadActions').hidden = false;
    console.error(error);
    return false;
  }
}
GAL.openReplay = openReplay;

async function visit() {
  const params = new URLSearchParams(location.search);
  // Older bookmarks used a synthetic scene id for this historical note.
  if (params.get('background') === 'el-firdan' ||
      (!params.has('replay') && params.get('scene') === 'el-firdan-1973')) return openStudy(true);
  ++visitId;
  study?.dismissStudy();
  const scene = params.get('scene'), seed = params.get('seed');
  const named = scene && GAL.entries.find(e => e.scenario === scene &&
    (!params.has('variant') || (e.variant||'')===params.get('variant')) &&
    (e.sim?.pending || !seed || String(e.seed) === seed));
  const direct = params.get('replay') || named?.src;
  if (!direct && scene) {
    showLibrary((GAL.simulator ? 'No scenario found for “' : 'No recording found for “') + scene + '”' + (seed ? ' with seed ' + seed : '') + '.');
    return;
  }
  const view = ['t', 'moment', 'play', 'sel', 'veh', 'follow', 'zoom', 'ui', 'camera'].some(k => params.has(k)) ||
    (!location.search && document.documentElement.hasAttribute('data-watch'));
  if (!direct && !standalone && (GAL.err || (GAL.historical && !view))) {
    showLibrary(GAL.err);
    return;
  }
  const src = direct || (standalone && 'replay.json') || GAL.featured?.src || GAL.entries[GAL.order[0] ?? 0]?.src || 'replay.json';
  const entry = GAL.entries.find(e=>e.src===src);
  let chosen;
  if (entry?.sim?.pending) {
    chosen = readSeed(seed);
    if (chosen === null) return showLibrary('Use a nonnegative integer for the simulation seed.');
    if (chosen === undefined && params.has('replay')) chosen = entry.seed;
  }
  const extend = !!entry?.sim?.pending && params.get('extended') === '1';
  const habituation = params.get('hearing') === 'adaptive';
  const attention = params.get('attention') === 'shared';
  const shown = await openReplay(src, {initial:true,seed:chosen,extend,habituation,attention,
    dispatch:params.get('dispatch') || 'auto',keepScout:params.get('scout')==='reserve'});
  if (shown && !direct && !standalone && !GAL.featured && GAL.entries.length) toggleGallery(true);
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
  if (player || document.querySelector('dialog[open]') || e.ctrlKey || e.altKey || e.metaKey || e.target.closest('a,input,select,textarea') || (e.key === 'Enter' && e.target.closest('button,summary'))) return;
  const k = e.key.toLowerCase();
  if (k === 'g' && !GAL.open) browse();
  else if (k === '/' && GAL.open) { e.preventDefault(); $('galSearch').focus(); }
  else if (galKey(k)) e.preventDefault();
});
addEventListener('popstate', visit);
async function readGallery(url) {
  const response = await fetch(url);
  if (!response.ok) throw Object.assign(Error('HTTP ' + response.status), {status:response.status});
  const manifest = await response.json();
  if (!Array.isArray(manifest?.entries) || !manifest.entries.some(e => typeof e?.file === 'string' && e.file)) throw Error('No recordings listed');
  setupGallery(manifest, url);
}

// A generated gallery takes priority. Keep the old single-file workflow on
// servers with only replay.json. Explicit links never open a substitute run.
try {
  await readGallery(gallery);
} catch (error) {
  if (!q.get('gallery') && (error.status === 404 || error.status === 410)) {
    if (!q.get('scene') && !q.get('replay')) {
      const probe = await fetch('replay.json', {method:'HEAD'}).catch(() => null);
      standalone = probe?.ok && !probe.headers.get('content-type')?.includes('text/html');
    }
    try { await readGallery(starter); }
    catch { GAL.err = 'No replay library found. Open a recording from your computer.'; }
  } else GAL.err = 'Could not open ' + gallery + ' (' + error.message + ').';
}
visit();
