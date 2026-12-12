// Optional spectator footage of the source run. Its clock is tied to the replay timeline.
import { fmtT, clamp } from './math.js';
import { set } from './state.js';
import { toggleGallery } from './browser.js';

const dialog = document.getElementById('filmDialog'), player = document.getElementById('filmPlayer');
const button = document.getElementById('watchFilm');
let current, duration = 0, seekTo = 0, resume = false;
let source = '', localUrl = '', download;

// Some static hosts stream WebM without byte ranges. Native seeking on that response
// stays at zero even after metadata loads. A complete local blob is seekable.
async function loadSeekableCopy() {
  if (download) return;
  const controller = download = new AbortController();
  document.getElementById('filmClock').textContent = 'Loading full recording…';
  try {
    const response = await fetch(source, { signal: controller.signal });
    if (!response.ok) throw new Error('Recording unavailable');
    const blob = await response.blob();
    if (controller.signal.aborted) return;
    localUrl = URL.createObjectURL(blob);
    player.src = localUrl;
  } catch (err) {
    if (!controller.signal.aborted) document.getElementById('filmClock').textContent = 'Could not load the recording. The schematic replay is available.';
  } finally {
    if (download === controller) download = null;
  }
}

function releaseSource() {
  download?.abort(); download = null;
  if (localUrl) URL.revokeObjectURL(localUrl);
  localUrl = ''; source = '';
  player.removeAttribute('src');
  player.load();
}
function playFrom(t, play = true) {
  seekTo = t / current.film.speed;
  resume = play;
  if (player.readyState < 1) return;
  if (!localUrl && !/^(data|blob):/.test(source) &&
      (!player.seekable.length || player.seekable.end(player.seekable.length - 1) < player.duration - 0.25)) {
    loadSeekableCopy();
    return;
  }
  player.currentTime = Math.min(seekTo, player.duration);
  if (resume) player.play().catch(() => {});
}
function show() {
  if (!current?.film) return;
  set({ playing: false });
  document.getElementById('play').textContent = '▶ Play';
  document.getElementById('filmTitle').textContent = current.title;
  document.getElementById('filmCaption').textContent = current.film.caption || '';
  document.getElementById('filmCue').textContent = current.film.label || 'Jump to contact';
  if (!dialog.open) dialog.showModal();
  if (source !== current.film.src) {
    releaseSource();
    source = current.film.src;
    player.src = source;
  }
  player.defaultPlaybackRate = current.film.playback_rate || 1;
  player.playbackRate = player.defaultPlaybackRate;
  playFrom(current.opening?.time_s || 0, !matchMedia('(prefers-reduced-motion: reduce)').matches);
}
function clock() {
  if (!current?.film || download) return;
  const speed = current.film.speed;
  document.getElementById('filmClock').textContent = 'Replay ' + fmtT(clamp(player.currentTime * speed, 0, duration)) +
    ' / ' + fmtT(duration) + ' · ' + Number((speed * player.playbackRate).toFixed(2)) + '× simulation speed';
}
player.onloadedmetadata = () => { if (dialog.open && current?.film) { playFrom(seekTo * current.film.speed, resume); clock(); } };
player.ontimeupdate = clock;
player.onerror = () => {
  if (!current?.film || !dialog.open) return;
  document.getElementById('filmClock').textContent = 'Recording unavailable. Open the 3D replay to continue.';
};
function dismiss(syncClock) {
  player.pause();
  if (syncClock && current?.film && player.readyState >= 1) set({ tNow: clamp(player.currentTime * current.film.speed, 0, duration) });
  dialog.close();
}
dialog.addEventListener('cancel', event => { event.preventDefault(); dismiss(true); });
dialog.addEventListener('keydown', event => event.stopPropagation());
document.getElementById('filmClose').onclick = () => dismiss(true);
document.getElementById('filmLibrary').onclick = () => { dismiss(true); toggleGallery(true); };
document.getElementById('filmCue').onclick = () => playFrom(current.film.cue_s ?? current.opening?.time_s ?? 0);
document.getElementById('filmStart').onclick = () => playFrom(0);
button.onclick = show;
function selectFilm(entry, end, initial) {
  if (dialog.open) dismiss(false);
  if (source && source !== entry?.film?.src) releaseSource();
  current = entry;
  duration = end;
  const hasFilm = !!entry?.film?.src && entry.film.speed > 0;
  button.hidden = !hasFilm;
  if (!hasFilm) return;
  const params = new URLSearchParams(location.search);
  const scripted = initial && ['t','x','y','zoom','moment','sel','follow','veh','play','ui','view'].some(k => params.has(k));
  if (!scripted || (initial && params.get('view') === 'film')) show();
}

export { selectFilm };
