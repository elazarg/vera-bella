// node tools/test-viewer-pages.mjs [--starter | render/gallery/index.json]
// Check the published tracks against the source, including interpolation at cuts.
import { readFileSync as read } from 'node:fs';
import { dirname, join } from 'node:path';
import { gunzipSync } from 'node:zlib';
import assert from 'node:assert/strict';
import { decodeTracks as tracks } from '../render/js/tracks.js';
import { splitRecording } from './viewer-pages.mjs';
import { fileURLToPath } from 'node:url';
const starter = process.argv[2] === '--starter';
const path = starter ? fileURLToPath(new URL('../render/examples/starter.json',import.meta.url)) :
  process.argv[2] || 'render/gallery/index.json';
const bytes = file => read(join(dirname(path),file));
const unpack = part => JSON.parse(gunzipSync(bytes(part.file)));
let checked = 0;
for (const entry of JSON.parse(read(path)).entries) {
  if (starter ? entry.bytes < 1000000 : !entry.pages) continue;
  const raw = bytes(entry.file);
  const doc = JSON.parse(raw[0] === 31 ? gunzipSync(raw) : raw);
  const source = starter ? splitRecording(doc) : null;
  const header = source ? source.header : unpack(entry.pages.base);
  assert.equal(header.terrain.w, doc.terrain.w);
  assert.equal(header.timeline.length, doc.frames2.length);
  const np = doc.persons.length, ref = {np};
  tracks(ref, doc);
  let last = 0;
  for (const chunk of source ? source.pages : entry.pages.chunks) {
    assert.equal(chunk.from, last);
    const data = source ? chunk : unpack(chunk), part = {np};
    tracks(part, {...data, meta:header.meta});
    const i = ref.T.findIndex(t=>t>=chunk.from);
    const j = part.T.indexOf(ref.T[i]);
    const len = ref.T.indexOf(chunk.to) - i + 1;
    assert.ok(j >= 0 && len > 0);
    for (const k of ['X','Y','FA','A','K','D']) {
      const a = Buffer.from(ref[k].buffer, i*np*4, len*np*4);
      const b = Buffer.from(part[k].buffer, j*np*4, len*np*4);
      assert.ok(a.equals(b), entry.file + ' ' + chunk.from + ' ' + k);
    }
    last = chunk.to;
    checked++;
  }
  assert.equal(last,doc.duration);
  console.log('ok',entry.file);
}
if (starter) assert.ok(checked > 0);
console.log(checked,'track pages checked');
