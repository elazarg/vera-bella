#!/usr/bin/env node
// tools/gallery-live.mjs: the gallery's simulated entries (render/LIVE.md, "Any scenario").
//
//   catalogue --wasm FILE --out DIR
//       Index every scenario in the local packs, including work in progress, without running
//       them ahead of time. Write a new gallery/index.json and sim/ under DIR.
//   measure --wasm FILE --work DIR [--rev REV] [--jobs N] [--packs ID,..] [--only STEM,..] [--wip all] [--merge]
//       List the gallery's runs of every pack of REV (default HEAD; never the working tree)
//       with the engine itself, run each to its end in Node and write DIR/runs.json: outcome,
//       duration, sides, how fast it ran, the memory it took. A run that is slower than
//       --slow times real time after --probe seconds is stopped and marked slow.
//   publish --wasm FILE --work DIR [--out render] [--entries FILE] [--jobs N] [--remake | --no-make] [policy]
//       Decide each run's place (simulated in the page, with saved points where a seek would
//       wait too long; or left to its recording), make and check the saved points, write
//       OUT/sim/engine.json, OUT/sim/<pack>.pack.json and OUT/gallery/<stem>.<t>.snap.json
//       (all gzip, named .json like the recordings), and put the simulated entries into
//       OUT/gallery/index.json in place of the recordings of the same runs.
//   Policy: --min-speed 3 (times real time, on this machine, to be simulated in the page),
//       --seek 60 (seconds the whole run may take here before saved points are added), --points 2
//       (at most, per run), --point-mb 8 (a larger saved point is not published).
//
// One run is `one` (internal): a child process each, so a trap or a memory limit ends only it.
import { readFileSync as read, writeFileSync as write, readdirSync, statSync, mkdirSync, existsSync, rmSync } from 'node:fs';
import { gzipSync, gunzipSync } from 'node:zlib';
import { createHash } from 'node:crypto';
import { execFileSync, spawn } from 'node:child_process';
import { join, relative, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url)), ROOT = resolve(HERE, '..');
const SimEngine = new Function(read(join(ROOT, 'render/js/sim-worker.js'), 'utf8') + '\nreturn SimEngine;')();
const [mode, ...argv] = process.argv.slice(2);
const flag = (name, fallback) => { const k = argv.indexOf('--' + name); return k < 0 ? fallback : argv[k + 1]; };
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const mb = n => +(n / 1048576).toFixed(2);

// A pack file: the pack and the packs it stands on, base first, each its id and files
// (crates/harness/examples/browser.rs, `load`). Files in path order, as `rb` reads a directory.
function walk(dir, out = []) {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) { if (name !== 'drafts') walk(p, out); } else if (name.endsWith('.toml')) out.push(p);
  }
  return out;
}
function packBytes(eras, id) {
  // A pack may borrow individual tables from a third pack as well as
  // inheriting its base. Both must be present in the isolated WASM host.
  const packs = new Map(), visiting = new Set();
  function include(one) {
    if (packs.has(one)) return;
    if (!/^[\w-]+$/.test(one) || visiting.has(one)) throw new Error(`Invalid pack dependency: ${one}`);
    visiting.add(one);
    const root = join(eras, one);
    const files = walk(root).map(p => [relative(root, p).split('\\').join('/'), read(p, 'utf8')]).sort((a, b) => a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0);
    for (const [path, text] of files) {
      const base = path === 'pack.toml' && /^\s*base\s*=\s*["']([\w-]+)["']/m.exec(text);
      if (base) include(base[1]);
      for (const [, pack] of text.matchAll(/^\s*like\s*=\s*["']([\w-]+):/gm)) include(pack);
    }
    visiting.delete(one);
    packs.set(one, files);
  }
  include(id);
  const fields = [String(packs.size)];
  for (const [one, files] of packs) fields.push(one, String(files.length), ...files.flat());
  if (fields.some(f => f.includes('\0'))) throw new Error(`pack ${id}: a file holds a NUL`);
  return Buffer.from(fields.join('\0'));
}
function packIds(eras) {
  const order = JSON.parse(/order\s*=\s*(\[[^\]]*\])/.exec(read(join(eras, 'packs.toml'), 'utf8'))[1]);
  const rest = readdirSync(eras).filter(d => !order.includes(d) && existsSync(join(eras, d, 'pack.toml'))).sort();
  return { builtin: order, all: [...order, ...rest] };
}
const stemOf = file => file.replace(/\.live$/, '').replace(/\.g[^.]*\.json$/, '');

// Read the working tree explicitly for a local viewer. `measure` below
// continues to operate on committed input and records actual run results.
function catalogue() {
  const out = resolve(flag('out')), eras = join(ROOT, 'data/eras');
  const engine = read(resolve(flag('wasm'))), module = new WebAssembly.Module(engine);
  const entries = [], packs = [], files = new Map([['engine.json', engine]]);
  for (const id of packIds(eras).all) {
    const bytes = packBytes(eras, id);
    const shelf = new SimEngine(module, bytes, id, []).shelf();
    if (!shelf.length) continue;
    files.set(id + '.pack.json', bytes);
    packs.push(shelf[0].entry.pack);
    for (const { entry, args, limit_s } of shelf) {
      entries.push({ ...entry, live:true, duration_s:limit_s, sim:{args, snapshots:[], pending:true} });
    }
  }
  const names = new Set(entries.map(e => e.file));
  if (!names.size || names.size !== entries.length) throw new Error('Empty catalogue or duplicate filenames');
  const sim = { engine:'sim/engine.json', engine_sha256:sha(engine), bytes:0, runs:entries.length };
  mkdirSync(join(out, 'gallery'), {recursive:true});
  mkdirSync(join(out, 'sim'), {recursive:true});
  for (const [name, raw] of files) {
    const bytes = gzipSync(raw, {level:6});
    write(join(out, 'sim', name), bytes, {flag:'wx'});
    sim.bytes += bytes.length;
  }
  const featured = entries.find(e=>e.scenario==='brecourt') || entries[0];
  const index = {format:'rb-gallery', version:1, packs, sim, featured:featured.file, total_bytes:0, entries};
  write(join(out,'gallery/index.json'), JSON.stringify(index), {flag:'wx'});
  const scenarios = new Set(entries.map(e=>e.scenario));
  console.error(`${scenarios.size} scenarios in ${packs.length} packs, ${entries.length} live runs`);
}

// ---- one run ----
function one() {
  const module = new WebAssembly.Module(read(flag('wasm')));
  const pack = read(flag('packfile')), id = flag('pack'), args = JSON.parse(flag('args'));
  const snapAt = (flag('snap', '') || '').split(',').filter(Boolean).map(Number).sort((a, b) => a - b);
  const slow = +flag('slow', 3), probe = +flag('probe', 45), cap = +flag('cap', 1500);
  const out = { id, args };
  let engine;
  try {
    const t0 = performance.now();
    engine = new SimEngine(module, pack, id, args);
    Object.assign(out, engine.open(), { open_s: +((performance.now() - t0) / 1000).toFixed(2) });
    const start = performance.now(), wall = () => (performance.now() - start) / 1000;
    const points = [];
    let peak = 0;
    while (!engine.ended) {
      const next = snapAt.find(t => t > engine.time);
      engine.advance(Math.max(1, Math.min(5, next === undefined ? 5 : next - engine.time)));
      peak = Math.max(peak, engine.wasm.memory.buffer.byteLength);
      if (snapAt.includes(engine.time) && !engine.ended) {
        engine.restart();
        const memory = engine.memory();
        points.push({ time: engine.time, tick: engine.wasm.ticks(), sha: sha(memory), data: gzipSync(SimEngine.xor(memory, engine.base), { level: 9 }) });
      }
      const w = wall();
      if (!snapAt.length && ((w > probe && engine.time / w < slow) || w > cap)) {
        Object.assign(out, { slow: true, sim_s: engine.time, wall_s: +w.toFixed(1), speed: +(engine.time / w).toFixed(2), memory_mb: mb(peak) });
        return out;
      }
    }
    const w = wall(), doc = engine.emit(), result = engine.result();
    JSON.parse(doc);
    const tail = d => sha(d.slice(d.indexOf('"events2":')));
    Object.assign(out, result, { wall_s: +w.toFixed(1), speed: +(engine.time / Math.max(w, 1e-3)).toFixed(1), memory_mb: mb(peak), doc_mb: mb(doc.length), doc_tail: tail(doc) });
    // A saved point is published only if the run resumed from its file goes as this one did: to
    // the next point with the same memory, byte for byte, and from the last one to the same end
    // (result and log).
    out.snapshots = [];
    for (const [k, p] of points.entries()) {
      const again = new SimEngine(module, pack, id, args);
      again.open();
      again.restore({ tick: p.tick, bytes: SimEngine.xor(new Uint8Array(gunzipSync(p.data)), again.base) });
      const next = points[k + 1];
      let same;
      if (next) {
        while (again.time < next.time && !again.ended) again.advance(Math.max(1, Math.min(5, next.time - again.time)));
        again.restart();
        same = sha(again.memory()) === next.sha;
      } else {
        while (!again.ended) again.advance(5);
        same = JSON.stringify(again.result()) === JSON.stringify(result) && tail(again.emit()) === out.doc_tail;
      }
      const file = `${flag('stem')}.${p.time}.snap.json`;
      if (same) write(join(flag('snapdir'), file), p.data);
      out.snapshots.push({ time: p.time, tick: p.tick, file, bytes: p.data.length, same });
    }
  } catch (err) {
    Object.assign(out, { failed: String(err.message || err).slice(0, 600), sim_s: engine?.opened ? engine.wasm.clock?.() : 0 });
  }
  return out;
}

function child(extra) {
  return new Promise(done => {
    const p = spawn(process.execPath, ['--max-old-space-size=6000', fileURLToPath(import.meta.url), 'one', ...extra], { stdio: ['ignore', 'pipe', 'pipe'] });
    let text = '', err = '';
    p.stdout.on('data', d => text += d); p.stderr.on('data', d => err += d);
    p.on('close', code => {
      try { done(JSON.parse(text.trim().split('\n').pop())); } catch { done({ failed: `exit ${code}: ${err.trim().split('\n').slice(0, 3).join(' | ').slice(0, 500)}` }); }
    });
  });
}
async function pool(jobs, n, work) {
  let next = 0;
  await Promise.all(Array.from({ length: n }, async () => { while (next < jobs.length) { const k = next++; await work(jobs[k], k); } }));
}

// ---- measure ----
async function measure() {
  const work = resolve(flag('work')), wasm = resolve(flag('wasm')), rev = flag('rev', 'HEAD');
  const data = join(work, 'data');
  rmSync(data, { recursive: true, force: true }); mkdirSync(join(work, 'packs'), { recursive: true }); mkdirSync(data, { recursive: true });
  // The packs as committed: never the working tree, which may hold another session's edits.
  execFileSync('sh', ['-c', `git -C "${ROOT}" archive ${rev} data/eras | tar -x -C "${data}"`]);
  const commit = execFileSync('git', ['-C', ROOT, 'rev-parse', rev], { encoding: 'utf8' }).trim();
  const eras = join(data, 'data/eras'), { builtin, all } = packIds(eras);
  const wanted = flag('packs') ? flag('packs').split(',') : all, only = flag('only') ? flag('only').split(',') : null;
  const listed = new Set(existsSync(join(ROOT, 'render/gallery/index.json')) ? JSON.parse(read(join(ROOT, 'render/gallery/index.json'))).entries.map(e => stemOf(e.file)) : []);
  const module = new WebAssembly.Module(read(wasm));
  const runs = [], packs = {};
  for (const id of wanted) {
    const bytes = packBytes(eras, id), file = join(work, 'packs', id + '.pack');
    write(file, bytes);
    let shelf;
    try { shelf = new SimEngine(module, bytes, id, []).shelf(); } catch (err) { packs[id] = { failed: String(err.message).slice(0, 600) }; console.error(`pack ${id}: ${packs[id].failed}`); continue; }
    packs[id] = { bytes: bytes.length, sha256: sha(bytes), runs: shelf.length, builtin: builtin.includes(id) };
    for (const [k, r] of shelf.entries()) {
      const stem = stemOf(r.entry.file), wip = r.entry.status === 'wip';
      // Work in progress of a built-in pack: only where it is listed already, unless --wip all.
      if (wip && builtin.includes(id) && !listed.has(stem) && flag('wip', 'listed') !== 'all') continue;
      if (only && !only.includes(stem)) continue;
      runs.push({ pack: id, stem, order: k, kind: r.kind, limit_s: r.limit_s, args: r.args, entry: r.entry, packfile: file });
    }
  }
  console.error(`${runs.length} runs of ${Object.keys(packs).length} packs at ${commit.slice(0, 12)}`);
  // --merge: keep what DIR/runs.json holds of the same engine and commit, run only the others.
  const engineSha = sha(read(wasm)), before = argv.includes('--merge') && existsSync(join(work, 'runs.json')) ? JSON.parse(read(join(work, 'runs.json'))) : null;
  if (before && before.engine === engineSha && before.commit === commit) for (const r of runs) r.measured = before.runs.find(b => b.pack === r.pack && b.stem === r.stem)?.measured;
  const t0 = Date.now();
  await pool(runs.filter(r => !r.measured), +flag('jobs', 5), async r => {
    r.measured = await child(['--wasm', wasm, '--packfile', r.packfile, '--pack', r.pack, '--args', JSON.stringify(r.args), '--slow', flag('slow', '3'), '--probe', flag('probe', '45')]);
    const m = r.measured;
    console.error(`${r.pack.padEnd(13)} ${r.stem.padEnd(38)} ${m.failed ? 'FAILED ' + m.failed.slice(0, 120) : m.slow ? `slow: ${m.speed}x at ${m.sim_s} s, ${m.memory_mb} MB` : `${String(m.speed).padStart(6)}x  ${String(m.duration_s).padStart(6)} s in ${String(m.wall_s).padStart(5)} s  ${String(m.memory_mb).padStart(4)} MB  ${m.outcome}`}`);
  });
  for (const r of runs) delete r.packfile;
  write(join(work, 'runs.json'), JSON.stringify({ commit, engine: engineSha, measured_s: Math.round((Date.now() - t0) / 1000), packs, runs }, null, 1));
}

// ---- publish ----
async function publish() {
  const work = resolve(flag('work')), wasm = resolve(flag('wasm')), out = resolve(flag('out', join(ROOT, 'render')));
  const minSpeed = +flag('min-speed', 3), seek = +flag('seek', 60), maxPoints = +flag('points', 2), pointMb = +flag('point-mb', 8);
  const set = JSON.parse(read(join(work, 'runs.json')));
  if (set.engine !== sha(read(wasm))) throw new Error('runs.json was measured with another engine');
  const live = set.runs.filter(r => !r.measured.failed && !r.measured.slow && (r.measured.speed >= minSpeed || r.measured.wall_s <= 5)); // (a run of a few seconds: its speed is noise)
  // Saved points where simulating the whole run would take more than `seek` here: evenly, on whole minutes.
  // Those made before for the same engine, run and times are in DIR/points.json (--remake: again).
  const snapdir = join(work, 'snap'), cachePath = join(work, 'points.json'); mkdirSync(snapdir, { recursive: true });
  const cache = !argv.includes('--remake') && existsSync(cachePath) ? JSON.parse(read(cachePath)) : null, kept = cache?.engine === set.engine ? cache.runs : {};
  const small = p => p.bytes <= pointMb * 1048576;
  const needing = [];
  for (const r of live) {
    const m = r.measured, n = Math.min(maxPoints, Math.ceil(m.duration_s / m.speed / seek) - 1);
    const times = [...new Set(Array.from({ length: Math.max(0, n) }, (_, k) => Math.round(m.duration_s * (k + 1) / (n + 1) / 60) * 60))].filter(t => t > 0 && t < m.duration_s - 30);
    r.points = []; r.times = times; r.made = null;
    const k = kept[r.stem];
    if (k && k.doc_tail === m.doc_tail && k.times.join() === times.join() && k.made.every(p => existsSync(join(snapdir, p.file)))) { r.made = k.made; r.points = k.made.filter(small); }
    else if (times.length && !argv.includes('--no-make')) needing.push([r, times]);
  }
  console.error(`${live.length} simulated runs; saved points to make for ${needing.length}, kept for ${live.filter(r => r.made?.length).length}`);
  await pool(needing, +flag('jobs', 5), async ([r, times]) => {
    const file = join(work, 'packs', r.pack + '.pack');
    const m = await child(['--wasm', wasm, '--packfile', file, '--pack', r.pack, '--args', JSON.stringify(r.args), '--snap', times.join(','), '--snapdir', snapdir, '--stem', r.stem]);
    if (m.failed || m.doc_tail !== r.measured.doc_tail) { console.error(`${r.stem}: the run with saved points ${m.failed || 'ended otherwise'}; none published`); return; }
    r.made = m.snapshots.filter(s => s.same).map(({ time, tick, file, bytes }) => ({ time, tick, file, bytes }));
    r.points = r.made.filter(small);
    console.error(`${r.stem.padEnd(38)} points ${m.snapshots.map(s => `${s.time} s ${mb(s.bytes)} MB${s.same ? '' : ' (differs)'}${s.bytes > pointMb * 1048576 ? ' (too large)' : ''}`).join(', ')}`);
  });
  write(cachePath, JSON.stringify({ engine: set.engine, runs: Object.fromEntries(live.filter(r => r.made).map(r => [r.stem, { doc_tail: r.measured.doc_tail, times: r.times, made: r.made }])) }));
  // The engine and the packs.
  mkdirSync(join(out, 'sim'), { recursive: true }); mkdirSync(join(out, 'gallery'), { recursive: true });
  const engine = gzipSync(read(wasm), { level: 9 });
  write(join(out, 'sim/engine.json'), engine);
  let simBytes = engine.length;
  const used = [...new Set(live.map(r => r.pack))];
  for (const id of used) { const z = gzipSync(read(join(work, 'packs', id + '.pack')), { level: 9 }); write(join(out, `sim/${id}.pack.json`), z); simBytes += z.length; }
  for (const r of live) for (const p of r.points) { write(join(out, 'gallery', p.file), read(join(snapdir, p.file))); simBytes += p.bytes; }
  // The index: a simulated entry takes the place of the recordings of the same run.
  const KEPT = ['opening', 'film', 'look_for', 'era_info', 'site'];
  const path = join(out, 'gallery/index.json');
  const index = existsSync(path) ? JSON.parse(read(path)) : { format: 'rb-gallery', version: 1, packs: [], hz: 1, thin_s: 6, kinds: ['battle', 'historical vignette', 'close-combat exercise', 'training drill', 'other'], entries: [] };
  // --entries FILE: manifest lines of recordings made since (`rb gallery --one`: "ENTRY kind bytes
  // json"; their files are already in OUT/gallery). Each takes the place of its run's entry.
  const added = flag('entries') ? read(resolve(flag('entries')), 'utf8').split('\n').filter(l => l.startsWith('ENTRY ')).map(l => JSON.parse(l.slice(l.indexOf('{')))) : [];
  for (const e of added) if (!existsSync(join(out, 'gallery', e.file))) throw new Error(`${e.file} is not in ${join(out, 'gallery')}`);
  const stems = new Set(live.map(r => r.stem)), old = new Map(index.entries.map(e => [stemOf(e.file), e]));
  for (const e of added) for (const k of KEPT) { const was = old.get(stemOf(e.file)); if (was?.[k] !== undefined && e[k] === undefined) e[k] = was[k]; }
  const entries = [...index.entries.filter(e => !added.some(a => stemOf(a.file) === stemOf(e.file))), ...added].filter(e => !stems.has(stemOf(e.file)));
  const kindOf = e => { const k = index.kinds.indexOf(e.kind); return k < 0 ? index.kinds.length : k; };
  const order = Object.keys(set.packs);
  for (const r of live) {
    const m = r.measured, was = old.get(r.stem) || {};
    const e = { ...r.entry, outcome: m.outcome, duration_s: m.duration_s, sides: m.sides, bytes: 0, live: true,
      sim: { args: r.args, persons: m.persons, vehicles: m.vehicles, speed: m.speed, memory_mb: m.memory_mb, snapshots: r.points } };
    for (const k of KEPT) if (was[k] !== undefined && e[k] === undefined) e[k] = was[k];
    entries.push(e);
  }
  // By kind, then pack, then the pack's own order (a recording not among the runs: after them, as it was).
  const shelfOrder = new Map(set.runs.map(r => [r.stem, r.order])), was = new Map(entries.map((e, k) => [e, k]));
  const packAt = e => { const k = order.indexOf(e.pack?.id); return k < 0 ? order.length : k; };
  const within = e => shelfOrder.get(stemOf(e.file)) ?? 1e6 + was.get(e);
  entries.sort((a, b) => kindOf(a) - kindOf(b) || packAt(a) - packAt(b) || within(a) - within(b));
  for (const id of used) { const hash = live.find(r => r.pack === id).entry.pack.hash; if (!index.packs.some(p => p.id === id && p.hash === hash)) index.packs.push({ id, hash }); }
  index.entries = entries;
  index.total_bytes = entries.reduce((n, e) => n + (e.transfer_bytes || e.bytes || 0), 0);
  index.sim = { engine: 'sim/engine.json', engine_sha256: set.engine, commit: set.commit, bytes: simBytes, runs: live.length };
  if (index.featured && stems.has(stemOf(index.featured))) index.featured = stemOf(index.featured) + '.live';
  const head = { ...index }; delete head.entries;
  write(path, JSON.stringify(head).slice(0, -1) + ',"entries":[\n' + entries.map(e => JSON.stringify(e)).join(',\n') + '\n]}\n');
  const recorded = new Set(entries.map(e => stemOf(e.file)));
  const left = set.runs.filter(r => !stems.has(r.stem));
  console.error(`wrote ${path}: ${entries.length} entries, ${live.length} simulated (${mb(simBytes)} MB of engine, packs and saved points), ${entries.length - live.length} recorded (${mb(index.total_bytes)} MB)`);
  for (const r of left) console.error(`  not simulated: ${r.pack} ${r.stem}: ${r.measured.failed ? 'failed: ' + r.measured.failed.slice(0, 100) : r.measured.slow ? `slow (${r.measured.speed}x)` : `${r.measured.speed}x`}${recorded.has(r.stem) ? '' : '  (no recording listed)'}`);
}

if (mode === 'one') console.log(JSON.stringify(one()));
else if (mode === 'catalogue') catalogue();
else if (mode === 'measure') await measure();
else if (mode === 'publish') await publish();
else { console.error(read(fileURLToPath(import.meta.url), 'utf8').split('\n').slice(1, 18).map(l => l.replace(/^\/\/ ?/, '')).join('\n')); process.exit(2); }
