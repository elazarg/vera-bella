// node tools/viewer-pages.mjs [render/gallery/index.json]
// Add optional, independently seekable track pages to a local gallery. Keep
// the original files as the canonical export and fallback for older readers.
import { readFileSync, writeFileSync, renameSync, existsSync } from 'node:fs';
import { dirname, join, basename } from 'node:path';
import { createHash } from 'node:crypto';
import { gzipSync } from 'node:zlib';
import { pathToFileURL } from 'node:url';

export function splitRecording(doc) {
  const { frames2, fbel, ebel, vbel, gbel, sbel, prior, bgfire, attn, ...header } = doc;
  // The global timeline keeps the event log, effects, and camera-independent
  // tracks intact. Player positions and observations dominate large files.
  header.timeline = frames2.map(({p, ...events}) => events);
  if (header.events2) delete header.events;
  if (header.terrain2) {
    const {height, veg, ...terrain} = header.terrain;
    header.terrain = terrain;
  }
  const paths = doc.persons.map(() => []);
  for (const [index, {p}] of frames2.entries()) {
    for (let k = 0; k < p.length; k += 6) {
      const id = p[k], path = paths[id], last = path.at(-1);
      const x = (last?.x || 0) + p[k+1], y = (last?.y || 0) + p[k+2];
      const distance = last ? last.distance + Math.hypot(p[k+1], p[k+2])/10 : 0;
      path.push({index, k, x, y, distance});
    }
  }
  const pages = [];
  // Include the key on either side of each segment, even for a participant
  // stationary for many minutes. Preserve distance for gait and speed.
  const cursors = paths.map(() => 0);
  const observations = (rows, stride, single=null) => {
    let k = 0;
    const last = new Map();
    return (from, to) => {
      if (!rows) return;
      const result = [];
      const append = i => { for (let j=0; j<stride; j++) result.push(rows[i+j]); };
      while (k < rows.length && rows[k] < from) {
        const key = single ? rows[k+1] : rows[k+1] + '/' + rows[k+2];
        if (single ? single(k) : rows[k+3]<0) last.delete(key); else last.set(key, k);
        k += stride;
      }
      for (const i of [...last.values()].sort((a,b) => a-b)) append(i);
      for (let i=k; i < rows.length && rows[i] <= to; i+=stride) append(i);
      return result;
    };
  };
  // Alerts can still have a fire time with no direction.
  const alerts = observations(sbel,6,k=>sbel[k+2]<0 && sbel[k+5]<0);
  const background = observations(bgfire,3,()=>false);
  const attention = observations(attn,8,()=>false);
  const priors = observations(prior,6,k=>prior[k+2]<0);
  const friends = observations(fbel, 7), enemies = observations(ebel, 8), vehicles = observations(vbel, 8), groups = observations(gbel, 8);
  const seconds = Math.min(180, Math.max(30, Math.ceil(doc.duration/4)));
  for (let a = 0; a < frames2.length - 1;) {
    let b = a + 1;
    while (b < frames2.length - 1 && frames2[b].t < frames2[a].t + seconds) b++;
    const from = a ? frames2[a].t : 0, to = b === frames2.length-1 ? doc.duration : frames2[b].t;
    const samples = new Map(), distances = [];
    // The turn and stance planners read the few keys either side
    // of a cut. The public time interval and observer records stay put.
    let begin = a, end = b;
    while (begin > 0 && frames2[begin].t > from-6) begin--;
    while (end+1 < frames2.length && frames2[end].t < to+4) end++;
    for (let j = begin; j <= end; j++) samples.set(j, []);
    paths.forEach((path, id) => {
      let start = cursors[id];
      while (start+1 < path.length && path[start+1].index <= begin) start++;
      cursors[id] = start;
      for (let j = start; j < path.length; j++) {
        const {index, k, x, y, distance} = path[j];
        if (index > end && !doc.meta.track_err_m) break;
        if (!samples.has(index)) samples.set(index, []);
        const p = frames2[index].p;
        if (j === start) distances[id] = distance;
        samples.get(index).push(id, j === start ? x : p[k+1], j === start ? y : p[k+2], p[k+3], p[k+4], p[k+5]);
        if (index > end) break;
      }
    });
    const rows = [...samples].sort(([i],[j]) => i-j).map(([i,p]) => ({t:frames2[i].t,p}));
    pages.push({from, to, frames2:rows, distances, fbel:friends(from,to), ebel:enemies(from,to), vbel:vehicles(from,to), gbel:groups(from,to), sbel:alerts(from,to), prior:priors(from,to), bgfire:background(from,to), attn:attention(from,to)});
    a = b;
  }
  return {header, pages};
}

function prepare(path) {
  const before = readFileSync(path), manifest = JSON.parse(before);
  for (const entry of manifest.entries) {
    if (entry.live || entry.parts || entry.bytes < 1000000) continue;
    if (basename(entry.file) !== entry.file) throw Error('Expected a local gallery filename');
    const raw = readFileSync(join(dirname(path),entry.file));
    if (raw.length !== entry.bytes) throw Error('Size changed for ' + entry.file);
    const doc = JSON.parse(raw);
    if (!doc.frames2 || doc.frames2.length < 2 || doc.duration !== entry.duration_s) continue;
    const {header, pages} = splitRecording(doc);
    const save = obj => {
      const bytes = gzipSync(JSON.stringify(obj),{level:5});
      const file = 'page-' + createHash('sha256').update(bytes).digest('hex').slice(0,24) + '.json';
      const dst = join(dirname(path), file);
      if (!existsSync(dst)) writeFileSync(dst, bytes, {flag:'wx'});
      return {file, bytes:bytes.length};
    };
    const base = save(header);
    const chunks = pages.map(page => ({from: page.from, to: page.to, ...save(page)}));
    entry.pages = {base, chunks};
    console.log(entry.scenario, chunks.length, 'pages, initial bytes', base.bytes + chunks[0].bytes, '/', entry.bytes);
  }
  if (!before.equals(readFileSync(path))) throw Error('Gallery changed during preparation');
  const temp = path + '.' + process.pid + '.tmp';
  const {entries, ...head} = manifest;
  const index = JSON.stringify(head).slice(0,-1) + ',"entries":[\n' +
    entries.map(e=>JSON.stringify(e)).join(',\n') + '\n]}\n';
  writeFileSync(temp, index, {flag:'wx'});
  renameSync(temp, path);
}
if (import.meta.url === pathToFileURL(process.argv[1]).href) prepare(process.argv[2] || 'render/gallery/index.json');
