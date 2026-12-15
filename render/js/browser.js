// Replay browser: the gallery manifest's replays on shelves a newcomer can read (real battles,
// typical actions, small fights, training and tests), era filter, search, and stepping through
// scenarios and through the seeds (runs) of one scenario.
import { courses } from './grounds.js';
import { CAT, ERA_INFO, KIND_SEC } from './catalogue.js';
import { M } from './state.js';
import { manifestBiome } from './state.js';
import { fmtT } from './math.js';
import { $, esc, setKicker } from './ui.js';
import { openReplay } from './loading.js';

// Reads a gallery manifest written by `rb gallery` (render/SCHEMA.md, "Gallery manifest"):
// ?gallery=URL, default gallery/index.json next to this page. Without one the browser stays
// hidden and the viewer works on a single replay (?replay=, Open…, drop) as before.
const GAL = { entries: [], cur: -1, open: false, era: localStorage.getItem('rb.gal.era') || 'all', q: '', shelf: localStorage.getItem('rb.gal.tab') || 'all', order: [], cards: [], peek: -1 };
// Shelves, in order. Worked out here from the manifest's own fields (section, subtitle, era), so
// manifests need no new key: a scenario whose place/date line carries a year is a real battle even
// when its section says `battle` (Singling, Kommerscheidt). `sub` is the sub-heading under a shelf:
// the era for battles, the manifest's group for the rest.
const SHELVES = [
  ['real', 'Historical battles', 'Simulated engagements based on historical events'],
  ['typical', 'Typical actions', 'Platoon and company fights on representative ground, not one particular day'],
  ['small', 'Small fights', 'A few men at 10–80 m: duels, rounding a trench corner, clearing a bay'],
  ['train', 'Training and tests', 'No enemy, or blank fire only: formations, fire and movement, tank ranges, marches, passing orders'],
];
const YEAR = /\b(1[5-9]\d\d|20\d\d)\b/;
const MONTHS = ['jan', 'feb', 'mar', 'apr', 'may', 'jun', 'jul', 'aug', 'sep', 'oct', 'nov', 'dec'];
function shelfOf(e) {
  const s = e.cat.sec;
  if (s === 'history' || (s === 'battle' && YEAR.test(e.cat.place))) return 'real';
  if (s === 'battle') return 'typical';
  if (s === 'cqb') return 'small';
  return 'train';
}
function eraHeading(era) { const x = ERA_INFO[era]; return x ? `${x.label} · ${x.long}` : era; }
function subOf(e, shelf) {
  if (shelf === 'real' || shelf === 'typical') return eraHeading(e.era);
  return e.cat.sub || (e.cat.sec === 'other' ? 'Marches and orders' : '');
}
// Sort key: the date in the place line ("4 July 1806", "16 Dec 1944") if any, else the era's year.
function whenOf(e) {
  const p = e.cat.place || '', y = p.match(YEAR);
  if (!y) return (ERA_INFO[e.era]?.year ?? 9999) * 10000 + 9999;
  const m = p.match(/(\d{1,2})\s+([A-Za-z]{3})[a-z]*\.?\s+(?:1[5-9]\d\d|20\d\d)/), mi = m && m[2] ? MONTHS.indexOf(m[2].toLowerCase()) : -1;
  return +y[1] * 10000 + (mi >= 0 ? (mi + 1) * 100 + +m[1] : 0);
}
const escA = s => esc(String(s)).replace(/"/g, '&quot;');
const prettyOutcome = s => s.replace(/([a-z])([A-Z])/g, '$1 $2').toLowerCase();
function eraOf(e) { return e.pack?.id || 'other'; }
// Where an entry sits in the browser and how it reads: the manifest entry's own presentation
// (title, subtitle, section, group: `rb gallery` writes them from the scenario), else the
// catalogue's (catalogue/scenarios.json, for older manifests), else the manifest's kind and the
// text before ':' in the description.
function catOf(e) {
  const c = CAT[e.scenario], d = e.description || '', i = d.search(/:\s/);
  return {
    sec: e.section || c?.section || KIND_SEC[e.kind] || 'other',
    sub: e.group ?? c?.group ?? '',
    title: e.title || c?.title || (i > 0 && i < 60 ? d.slice(0, i) : (e.scenario || e.file)),
    place: e.subtitle ?? c?.subtitle ?? '',
  };
}
function outcomeOf(e, sec) {
  if (e.live && !e.sim) return ['live simulation', 'n']; // (a simulated entry's outcome is known: it was run when listed)
  const o = e.outcome || '';
  if (e.stop?.deadline_rule) return [prettyOutcome(o) + ' at limit', 'n'];
  if (e.stop?.run_on_cut) return [prettyOutcome(o) + ' · follow-up cut short', 'n'];
  if (sec === 'drill' || sec === 'other') return o === 'AttackerTookObjective' ? ['completed', 'a'] : o === 'TimeLimit' ? ['time limit', 'n'] : [prettyOutcome(o), 'n'];
  return ({ AttackerTookObjective: ['objective taken', 'a'], DefenderBroken: ['defence broke', 'a'], AttackerBroken: ['attack broke', 'd'], DefenderHeld: ['defence held', 'd'], Withdrew: ['withdrew', 'a'], Inactive: ['inactive · unresolved', 'n'], TimeLimit: ['time limit', 'n'] })[o] || [prettyOutcome(o), 'n'];
}
function setupGallery(man, url) {
  if (!man || !Array.isArray(man.entries) || !man.entries.length) return;
  const dir = url.slice(0, url.lastIndexOf('/') + 1); // entry files are relative to the manifest
  const resolve = file => /^[a-z]+:|^\//i.test(file) ? file : dir + file;
  GAL.entries = man.entries.filter(e => e && typeof e.file === 'string').map(e => ({
    ...e, src: resolve(e.file), parts: Array.isArray(e.parts) ? e.parts.map(resolve) : undefined,
    film: e.film && typeof e.film.file === 'string' ? { ...e.film, src: resolve(e.film.file) } : undefined,
  }));
  if (!GAL.entries.length) return;
  for (const e of GAL.entries) if (e.biome && e.scenario) manifestBiome.set(e.scenario, e.biome);
  // a pack the catalogue does not know names its era itself (the entry's `era_info`, from the
  // pack's [look.era]: render/SCHEMA.md "Gallery manifest")
  for (const e of GAL.entries) { const id = e.pack?.id, x = e.era_info; if (id && x && !ERA_INFO[id] && x.label) ERA_INFO[id] = { label: x.label, long: x.long || x.label, year: Number.isFinite(x.year) ? x.year : 9999 }; }
  for (const e of GAL.entries) { e.cat = catOf(e); e.era = eraOf(e); e.shelf = shelfOf(e); e.sub = subOf(e, e.shelf); e.when = whenOf(e); e.hay = [e.scenario, e.cat.title, e.cat.place, e.description, e.variant, ERA_INFO[e.era]?.long, e.era, outcomeOf(e, e.cat.sec)[0], ...(e.sides || []).map(x => x.name)].join(' ').toLowerCase(); }
  document.querySelectorAll('#keys .galk').forEach(r => { r.style.display = 'table-row'; });
  const eras = [...new Set(GAL.entries.map(e => e.era))].sort((a, b) => (ERA_INFO[a]?.year ?? 9999) - (ERA_INFO[b]?.year ?? 9999));
  if (GAL.era !== 'all' && !eras.includes(GAL.era)) GAL.era = 'all';
  $('galEras').innerHTML = [['all', 'All eras', GAL.entries.length], ...eras.map(k => [k, ERA_INFO[k] ? `${ERA_INFO[k].label} · ${ERA_INFO[k].long}` : k, GAL.entries.filter(e => e.era === k).length])]
    .map(([k, l, n]) => `<button data-era="${escA(k)}">${esc(l)}<span class="n">${n}</span></button>`).join('');
  const nSim = GAL.entries.filter(e => e.sim).length, nRec = GAL.entries.length - nSim, recMB = `${((man.total_bytes || 0) / 1048576).toFixed(0)} MB`;
  $('galFoot').textContent = `${GAL.entries.length} replays${nSim ? ` (${nSim} simulated in this page, ${nRec} recorded: ${recMB})` : ''} · ${eras.length} era${eras.length > 1 ? 's' : ''} · build ${man.sim?.commit?.slice(0, 12) || man.build || '?'}${nSim ? '' : ` · ${recMB}`}`;
  renderGallery();
}
function blurbOf(e) { // the description without its title prefix and internal dossier references
  let d = (e.description || '').replace(/\s*\((?:docs\/[^)]*|exercise after[^)]*)\)/g, '');
  // A timestamp such as 0:08 inside a sentence is part of the description.
  const i = d.search(/:\s/); if ((e.title || CAT[e.scenario]) && i > 0 && i < 70) d = d.slice(i + 1).trim();
  return d.charAt(0).toUpperCase() + d.slice(1);
}
function runLabel(e) {
  const sides = e.sides || [], lines = [];
  for (const s of sides) {
    if (s.strength > 0) lines.push(`${s.name} ${s.incapacitated}/${s.strength} people down`);
    if (s.vehicles_fielded > 0) lines.push(`${s.name} ${s.vehicles_knocked_out}/${s.vehicles_fielded} vehicles knocked out`);
  }
  if (e.duration_s !== undefined) lines.push(fmtT(e.duration_s));
  if (e.flags?.length) lines.push(e.flags.join(' '));
  return lines.join('\n');
}
// The runs (seeds) of the scenario and variant of entry i, in seed order.
function runsOf(i) {
  const e = GAL.entries[i]; if (!e) return [];
  return GAL.entries.map((x, j) => [x, j]).filter(([x]) => x.scenario === e.scenario && (x.variant || '') === (e.variant || '')).sort(([a], [b]) => (a.seed ?? 0) - (b.seed ?? 0)).map(([, j]) => j);
}
// The list: one compact row per scenario (and variant), its runs as outcome dots; everything
// else about it (place, description, each run's losses) is in the peek pane beside the list, for
// the row under the pointer or the keyboard. Shelves are tabs, eras chips; both filter. Rows are
// grouped under sticky sub-headings (the era for battles, the scenario's group for the rest).
function cardsShown() {
  const q = GAL.q.trim().toLowerCase().split(/\s+/).filter(Boolean);
  const shown = GAL.entries.map((e, i) => [e, i]).filter(([e]) => (GAL.era === 'all' || e.era === GAL.era) && q.every(w => e.hay.includes(w)));
  const out = [];
  for (const [shelf] of SHELVES) {
    if (GAL.shelf !== 'all' && GAL.shelf !== shelf) continue;
    const dated = shelf === 'real' || shelf === 'typical';
    const inSec = shown.filter(([e]) => e.shelf === shelf).sort(([a], [b]) => dated ? a.when - b.when : 0);
    const cards = new Map();
    for (const [e, i] of inSec) {
      const key = e.scenario + '|' + (e.variant || '');
      if (!cards.has(key)) cards.set(key, { e, shelf, runs: [] });
      cards.get(key).runs.push([e, i]);
    }
    const list = [...cards.values()];
    for (const sb of [...new Set(list.map(c => c.e.sub))]) for (const c of list.filter(c => c.e.sub === sb)) {
      c.runs.sort(([a], [b]) => (a.seed ?? 0) - (b.seed ?? 0)); out.push(c);
    }
  }
  return { shown, cards: out };
}
function renderGallery() {
  describeCurrent();
  if (!GAL.entries.length) return;
  document.querySelectorAll('#galEras button').forEach(b => b.classList.toggle('on', b.dataset.era === GAL.era));
  const { shown, cards } = cardsShown();
  // shelf tabs with their counts under the era and search filters
  const nShelf = k => new Set(shown.filter(([e]) => k === 'all' || e.shelf === k).map(([e]) => e.scenario + '|' + (e.variant || ''))).size;
  $('galTabs').innerHTML = [['all', 'All'], ...SHELVES.map(([k, l]) => [k, l])].map(([k, l]) => `<button data-tab="${k}" class="${GAL.shelf === k ? 'on' : ''}">${esc(l)}<span class="n">${nShelf(k)}</span></button>`).join('');
  GAL.order = []; GAL.cards = [];
  let html = '', shelf = null, sub = null;
  for (const c of cards) {
    const { e, runs } = c, first = runs[0][1];
    if (c.shelf !== shelf && GAL.shelf === 'all') { html += `<div class="shelf">${esc(SHELVES.find(x => x[0] === c.shelf)[1])}</div>`; sub = null; }
    shelf = c.shelf;
    if (e.sub && e.sub !== sub) html += `<div class="sub">${esc(e.sub)}</div>`;
    sub = e.sub;
    GAL.cards.push(first); for (const [, i] of runs) GAL.order.push(i);
    const cur = runs.some(([, i]) => i === GAL.cur), era = ERA_INFO[e.era];
    const dots = runs.map(([r, i]) => { const [oc, cls] = outcomeOf(r, r.cat.sec); return `<span class="dot ${cls}${i === GAL.cur ? ' cur' : ''}" data-i="${i}" title="Seed ${escA(r.seed ?? '?')}: ${escA(oc)}"></span>`; }).join('');
    html += `<div class="row${cur ? ' cur' : ''}${first === GAL.peek ? ' pk' : ''}" data-i="${first}" tabindex="-1">` +
      `<span class="nm">${esc(e.cat.title)}${e.variant ? ` <i>· ${esc(e.variant)}</i>` : ''}</span>` +
      `<span class="pl">${esc(e.cat.place)}</span>` +
      `<span class="era">${stateBadge(e)}${heldBadge(e)}${esc(era ? era.label : e.era)}</span><span class="dots">${dots}</span></div>`;
  }
  $('galList').innerHTML = html || `<div class="empty">No replays match${GAL.q ? ` “${esc(GAL.q)}”` : ''}${GAL.era !== 'all' ? ` in ${esc(ERA_INFO[GAL.era]?.label || GAL.era)}` : ''}.</div>`;
  const nScen = new Set(shown.map(([e]) => e.scenario + '|' + (e.variant || ''))).size;
  $('galTitle').textContent = `Replays · ${nScen} scenario${nScen === 1 ? '' : 's'}${shown.length !== GAL.entries.length ? ' shown' : ''}`;
  const pos = GAL.cards.findIndex(i => runsOf(i).includes(GAL.cur));
  $('galPrev').disabled = $('galNext').disabled = GAL.cards.length < 2;
  const filt = GAL.q || GAL.era !== 'all' || GAL.shelf !== 'all';
  $('galPos').textContent = GAL.cards.length ? (pos >= 0 ? `${pos + 1} of ${GAL.cards.length}${filt ? ' shown' : ''}` : `${GAL.cards.length}${filt ? ' shown' : ''}`) : '';
  if (!GAL.cards.some(i => runsOf(i).includes(GAL.peek))) GAL.peek = GAL.cards.find(i => runsOf(i).includes(GAL.cur)) ?? GAL.cards[0] ?? -1;
  renderPeek();
  if (GAL.open) $('galList').querySelector('.row.cur')?.scrollIntoView({ block: 'nearest' });
}
// A scenario's state, from its own data (the manifest's `status`): work in progress, or ready for
// the viewer. Nothing is called finished. A held-out encounter (bands kept back to test the
// model: the manifest's `held_out`) is marked as a test.
const stateBadge = e => e.status === 'wip' ? '<b class="wip" title="Work in progress: the scenario is still being built">WIP</b> ' : '<b class="rdy" title="Ready for the viewer">ready</b> ';
const heldBadge = e => e.held_out > 0 ? `<b class="test" title="A test: ${e.held_out} of its bands were kept back to test the model, not used to fit it">test</b> ` : '';
// The peek pane: the scenario of entry GAL.peek in full, each run with its result and losses.
function renderPeek() {
  document.querySelectorAll('#galList .row').forEach(r => r.classList.toggle('pk', +r.dataset.i === GAL.peek));
  const e = GAL.entries[GAL.peek], el = $('galPeek');
  if (!e) { el.innerHTML = '<div class="empty">Point at a scenario to see it here.</div>'; return; }
  const era = ERA_INFO[e.era], runs = runsOf(GAL.peek);
  const side = r => (r.sides || []).map(s => `<tr><td>${esc(s.name)}</td><td>${s.strength > 0 ? `${s.incapacitated}/${s.strength}` : '—'}</td><td>${s.vehicles_fielded > 0 ? `${s.vehicles_knocked_out}/${s.vehicles_fielded}` : '—'}</td></tr>`).join('');
  el.innerHTML = `<div class="kick">${esc(SHELVES.find(x => x[0] === e.shelf)?.[1] || '')}${era ? ` · ${esc(era.label)} · ${esc(era.long)}` : ''}${e.status === 'wip' ? ' · <b class="wip">work in progress</b>' : ' · <b class="rdy">ready for the viewer</b>'}${e.held_out > 0 ? ` · <b class="test">held-out test</b>` : ''}</div>` +
    `<h3>${esc(e.cat.title)}${e.variant ? ` <i>· ${esc(e.variant)}</i>` : ''}</h3>` +
    (e.cat.place ? `<div class="pl">${esc(e.cat.place)}</div>` : '') +
    `<p>${esc(blurbOf(e))}</p>` +
    (e.held_out > 0 ? `<p class="look"><b>A test of the model:</b> ${e.held_out} of this encounter's bands were written before it was run and kept back: they were not used to fit any number.</p>` : '') +
    (e.look_for ? `<p class="look"><b>What to look for:</b> ${esc(e.look_for)}</p>` : '') + // the scenario's own line, when the manifest carries it
    `<div class="runs">${runs.map(i => { const r = GAL.entries[i], [oc, cls] = outcomeOf(r, r.cat.sec); return `<button class="run${i === GAL.cur ? ' cur' : ''}" data-i="${i}"><span class="hd"><span class="dot ${cls}"></span><b>Seed ${esc(String(r.seed ?? '?'))}</b> ${esc(oc)}${r.duration_s !== undefined ? ` · ${fmtT(r.duration_s)}` : ''}${i === GAL.cur ? ' · <em>showing</em>' : ''}</span>` +
      ((r.sides || []).length ? `<table><tr><th></th><th>people down</th><th>vehicles out</th></tr>${side(r)}</table>` : '') + `</button>`; }).join('')}</div>` +
    `<div class="hint">Click a run to watch it · ↑↓ move · Enter opens</div>`;
}
function peekAt(i) { if (i !== undefined && i >= 0 && i !== GAL.peek) { GAL.peek = i; renderPeek(); $('galList').querySelector('.row.pk')?.scrollIntoView({ block: 'nearest' }); } }
// Keys while the browser is open: ↑↓ move the peek through the list, Enter opens its first run.
function galKey(k) {
  if (!GAL.open || !GAL.cards.length) return false;
  if (k === 'arrowdown' || k === 'arrowup') { const p = GAL.cards.indexOf(GAL.peek); peekAt(GAL.cards[Math.max(0, Math.min(GAL.cards.length - 1, p + (k === 'arrowdown' ? 1 : -1)))]); return true; }
  if (k === 'enter' && GAL.peek >= 0) { toggleGallery(false); openReplay(GAL.entries[GAL.peek].src, { history: 'push' }); return true; }
  return false;
}
// The title plate: what is being watched (the gallery's title and place line, else the
// catalogue's, else the scenario name) and which run of it, with seed stepping when there are more.
// A paired field day gallery can jump directly to the same seed with one factor changed.
function courseControls(entry) {
  if (!entry?.course || !M.grounds) return '';
  const {course,briefing,paint,seed} = entry;
  const button = (label, c, b, p, title, active) => {
    const index = GAL.entries.findIndex(e => e.course === c && e.briefing === b && e.paint === p && e.seed === seed);
    if (index < 0) return '';
    return `<button type="button" data-entry="${index}" title="${title}" aria-pressed="${active ?? (index === GAL.cur)}">${label}</button>`;
  };
  return courses.map(c => button(c,c,briefing,paint,'Watch ' + c)).join('') +
    '<span class="divider"></span>' +
    button('Practice',course,'Practice',paint,'Resume after each stop') +
    button('Emergency',course,'Emergency',paint,'Wait for green at the board') +
    button('Paint ' + (paint ? 'on' : 'off'),course,briefing,!paint,'Toggle paint scoring',paint);
}
function describeCurrent() {
  if (!M) return;
  const e = GAL.entries[GAL.cur], c = e ? e.cat : CAT[M.scenario];
  // Keep the recorded outcome intact. An exercise can reuse an objective end rule.
  M.section = e?.cat.sec ?? M.meta.section ?? c?.section;
  const name = e?.cat.title || M.meta.title || c?.title || (M.scenario.charAt(0).toUpperCase() + M.scenario.slice(1)).replace(/-/g, ' ');
  $('title').textContent = name;
  $('place').textContent = e?.cat.place ?? M.meta.subtitle ?? c?.subtitle ?? '';
  $('place').style.display = $('place').textContent ? '' : 'none';
  if (e) $('sub').textContent = blurbOf(e);
  setKicker(e?.status ?? M.meta.status);
  const runs = e ? runsOf(GAL.cur) : [], k = runs.indexOf(GAL.cur), seed = M.meta.seed;
  const nav = $('runnav');
  const controls = courseControls(e);
  nav.classList.toggle('grounds', !!controls);
  if (controls) {
    nav.innerHTML = controls;
    nav.title = 'Matched runs · seed ' + e.seed;
  } else if (runs.length > 1) {
    nav.innerHTML = `<button data-run="-1" title="previous run of this scenario (,)">◀</button><span>Run ${k + 1} of ${runs.length} · seed ${esc(String(seed ?? e.seed ?? '?'))}</span><button data-run="1" title="next run of this scenario (.)">▶</button>`;
    nav.title = 'The same scenario run again with another random seed';
  } else { nav.innerHTML = seed !== undefined ? `<span>Seed ${esc(String(seed))}</span>` : ''; nav.title = ''; }
  nav.style.display = nav.innerHTML ? '' : 'none';
}
function toggleGallery(on = !GAL.open) {
  if (!GAL.entries.length) { // no manifest: open the panel anyway and say why
    $('galTitle').textContent = 'Replays';
    $('galList').innerHTML = `<div class="empty">${esc(GAL.err || 'No replay list loaded.')} Use Open… to load a replay file.</div>`;
  }
  GAL.open = on; $('gallery').classList.toggle('open', on); $('gal').classList.toggle('on', on);
  if (on) { renderPeek(); $('galList').querySelector('.row.cur')?.scrollIntoView({ block: 'nearest' }); }
}
// Previous / next scenario in the list as shown (filter, search, open shelves), at its first seed.
function stepScenario(d) {
  const o = GAL.cards.length ? GAL.cards : [...new Set(GAL.entries.map((_, i) => runsOf(i)[0]))], n = o.length; if (!n) return;
  const p = o.findIndex(i => runsOf(i).includes(GAL.cur)), j = p < 0 ? (d > 0 ? 0 : n - 1) : (p + d + n) % n;
  openReplay(GAL.entries[o[j]].src, { history: 'push' });
}
// Previous / next run (seed) of the scenario being watched.
function stepRun(d) {
  const r = runsOf(GAL.cur), n = r.length; if (n < 2) return;
  openReplay(GAL.entries[r[(r.indexOf(GAL.cur) + d + n) % n]].src, { history: 'push' });
}
$('galList').onclick = e => {
  const d = e.target.closest('.dot[data-i]'), r = e.target.closest('.row');
  const i = d ? +d.dataset.i : r ? +r.dataset.i : NaN; if (Number.isNaN(i)) return;
  toggleGallery(false); openReplay(GAL.entries[i].src, { history: 'push' });
};
$('galList').onmouseover = e => { const r = e.target.closest('.row'); if (r) peekAt(+r.dataset.i); };
$('galPeek').onclick = e => { const b = e.target.closest('.run'); if (!b) return; toggleGallery(false); openReplay(GAL.entries[+b.dataset.i].src, { history: 'push' }); };
$('galTabs').onclick = e => { const b = e.target.closest('button'); if (!b) return; GAL.shelf = b.dataset.tab; localStorage.setItem('rb.gal.tab', GAL.shelf); renderGallery(); };
$('galEras').onclick = e => { const b = e.target.closest('button'); if (!b) return; GAL.era = b.dataset.era; localStorage.setItem('rb.gal.era', GAL.era); renderGallery(); };
$('galSearch').oninput = e => { GAL.q = e.target.value; renderGallery(); };
$('galSearch').onkeydown = e => { if (e.key === 'Escape') { if (e.target.value) { e.target.value = ''; GAL.q = ''; renderGallery(); } else toggleGallery(false); e.stopPropagation(); } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp' || e.key === 'Enter') { e.preventDefault(); e.stopPropagation(); galKey(e.key.toLowerCase()); } };
$('gal').onclick = () => toggleGallery(); $('galClose').onclick = () => toggleGallery(false);
$('galPrev').onclick = () => stepScenario(-1); $('galNext').onclick = () => stepScenario(1);
$('runnav').onclick = e => {
  const b = e.target.closest('button'); if (!b) return;
  if (b.dataset.entry !== undefined) {
    const i = +b.dataset.entry;
    if (i !== GAL.cur) openReplay(GAL.entries[i].src, { history: 'push' });
  } else stepRun(+b.dataset.run); };

export { GAL, describeCurrent, galKey, renderGallery, setupGallery, stepRun, stepScenario, toggleGallery };
