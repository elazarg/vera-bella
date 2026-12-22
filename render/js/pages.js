// Independently seekable, compressed tracks. The shared document contains
// the terrain and event timeline. Only the current page and one ahead stay.
import { decodeTracks } from './decode.js';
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
  status('Loading terrain and opening positions…');
  const [header, first] = await Promise.all([base, chunks[0]].map(p => readPage(entry, p, signal)));
  signal.throwIfAborted();
  const pages = {index:0, chunks, status, request:null,
    load:(i, signal) => readPage(entry, chunks[i], signal),
    meta:header.meta, sightings:header.sightings, fbel_of:header.fbel_of};
  return {...header, ...first, pages};
}

export function pageReady(model) {
  const p = model.pages;
  const {from, to} = p.chunks[p.index];
  const inside = tNow >= from && tNow <= to;
  const want = inside ? p.index + 1 : p.chunks.findIndex(c => tNow >= c.from && tNow <= c.to);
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
  if (r.error) {
    set({playing:false, tNow: tNow > to ? to : from});
    document.getElementById('play').textContent = '▶ Play';
    p.waiting = false;
    p.status('Could not load this part of the replay. Seek again to retry.');
    p.request = null;
    return false;
  }
  if (!r.data) {
    if (!p.waiting) p.status('Loading replay at ' + fmtT(tNow) + '…');
    p.waiting = true;
    return false;
  }
  const d = {...r.data, meta:p.meta, sightings:p.sightings, fbel_of:p.fbel_of};
  decodeTracks(model, d);
  decodeBeliefs(model, d);
  p.index = want;
  p.request = null;
  p.waiting = false;
  p.status('');
  p.arrived?.();
  p.arrived = null;
  return true;
}
