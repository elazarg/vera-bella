// node tools/test-viewer-pages.mjs [render/gallery/index.json]
// Check the published tracks against the source, including interpolation at cuts.
import { readFileSync as read } from 'node:fs';
import { dirname, join } from 'node:path';
import { gunzipSync } from 'node:zlib';
import assert from 'node:assert/strict';
const code = read(new URL('../render/js/decode.js', import.meta.url),'utf8');
const tracks = new Function(code.slice(code.indexOf('function decodeTracks'), code.indexOf('function decodeV2')) + '\nreturn decodeTracks;')();
const path = process.argv[2] || 'render/gallery/index.json';
const bytes = file => read(join(dirname(path),file));
const unpack = part => JSON.parse(gunzipSync(bytes(part.file)));
let checked = 0;
for (const entry of JSON.parse(read(path)).entries) {
  if (!entry.pages) continue;
  const doc = JSON.parse(bytes(entry.file));
  const header = unpack(entry.pages.base);
  assert.equal(header.terrain.w, doc.terrain.w);
  assert.equal(header.timeline.length, doc.frames2.length);
  const np = doc.persons.length, ref = {np};
  tracks(ref, doc);
  let last = 0;
  for (const chunk of entry.pages.chunks) {
    assert.equal(chunk.from, last);
    const data = unpack(chunk), part = {np};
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
console.log(checked,'track pages checked');
