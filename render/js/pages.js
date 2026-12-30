// Independently seekable, compressed tracks. The shared document contains
// the terrain and event timeline. Only the current page and one ahead stay.
import { decodeTracks } from './tracks.js';
import { checkSamples } from './recording.js';
import { decodeBeliefs } from './beliefs.js';
import { tNow, playing, set } from './state.js';
import { fmtT } from './math.js';

async function readPage(entry, part, signal) {
  const url = new URL(part.file, new URL(entry.src, location.href));
  const r = await fetch(url, {signal});
  if (!r.ok) throw Error('HTTP ' + r.status);
  const stream = r.headers.get('content-encoding') === 'gzip' ? r.body :
    r.body.pipeThrough(new DecompressionStream('gzip'));
  return new Response(stream).json();
}

export async function openPages(entry, signal, status) {
  const {base, chunks} = entry.pages;
  if (!chunks?.length || chunks.some((c,i) => c.from !== (i ? chunks[i-1].to : 0) ||
      !Number.isFinite(c.to) || c.to <= c.from)) throw Error('Invalid page intervals');
  status('Loading terrain and opening positions…');
  async function load(i, signal) {
    const chunk = chunks[i], data = await readPage(entry, chunk, signal);
    if (data.from !== chunk.from || data.to !== chunk.to) throw Error('Wrong replay page');
    return data;
  }
  const [header, first] = await Promise.all([readPage(entry, base, signal), load(0, signal)]);
  signal.throwIfAborted();
  if (header.duration !== chunks.at(-1).to) throw Error('Incomplete page index');
  checkSamples(first.frames2, header.persons.length);
  const pages = {index:0, chunks, status, request:null, load,
    meta:header.meta, sightings:header.sightings, fbel_of:header.fbel_of, beliefs:header.beliefs, belstop:header.belstop};
  return {...header, ...first, pages};
}

export function pageReady(model) {
  const p = model.pages;
  const {from, to} = p.chunks[p.index];
  const inside = tNow >= from && tNow <= to;
  const want = inside ? p.index + 1 : p.chunks.findIndex(c => tNow >= c.from && tNow <= c.to);
  if (p.local) {
    if (!inside) {
      Object.assign(model, p.local(want));
      p.index = want;
      p.arrived?.();
      p.arrived = null;
    }
    return true;
  }
  if (inside && p.waiting) { p.waiting = false; p.status(''); }
  if (inside && (!playing || to - tNow > 15 || want >= p.chunks.length)) return true;
  if (p.request?.index !== want) {
    p.request?.controller.abort();
    const request = p.request = {index:want, controller:new AbortController()};
    p.load(want, request.controller.signal).then(data => {
      if (request === p.request) request.data = data;
    }).catch(error => { request.error = error; });
  }
  if (inside) return true;
  const r = p.request;
  if (!r.error && !r.data) {
    if (!p.waiting) p.status('Loading replay at ' + fmtT(tNow) + '…');
    p.waiting = true;
    return false;
  }
  // A damaged track or observation page must not leave a new clock and
  // positions paired with the previous page's beliefs. Swap as one unit.
  try {
    if (r.error) throw r.error;
    const d = {...r.data, meta:p.meta, sightings:p.sightings, fbel_of:p.fbel_of, beliefs:p.beliefs, belstop:p.belstop};
    const next = {np:model.np, events:model.events};
    decodeTracks(next, d);
    decodeBeliefs(next, d);
    Object.assign(model, next);
  } catch (error) {
    console.warn('Could not open replay page', want, error);
    set({playing:false, tNow: tNow > to ? to : from});
    document.getElementById('play').textContent = '▶ Play';
    p.waiting = false;
    p.status('Could not load this part of the replay. Seek again to retry.');
    p.request = null;
    p.arrived = null;
    return false;
  }
  p.index = want;
  p.request = null;
  p.waiting = false;
  p.status('');
  p.arrived?.();
  p.arrived = null;
  return true;
}
