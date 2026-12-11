// Replay browser: the gallery manifest's replays on shelves a newcomer can read (real battles,
// typical actions, small fights, training and tests), era filter, search, and stepping through
// scenarios and through the seeds (runs) of one scenario.
import { CAT, ERA_INFO, KIND_SEC } from './catalogue.js';
import { M } from './state.js';
import { manifestBiome } from './state.js';
import { fmtT } from './math.js';
import { $, esc, setKicker } from './ui.js';
import { openReplay } from './loading.js';

// Reads a gallery manifest written by `rb gallery` (render/SCHEMA.md, "Gallery manifest"):
// ?gallery=URL, default gallery/index.json next to this page. Without one the browser stays
// hidden and the viewer works on a single replay (?replay=, Open…, drop) as before.
const GAL = { entries: [], cur: -1, open: false, era: localStorage.getItem('rb.gal.era') || 'all', q: '', shut: new Set(JSON.parse(localStorage.getItem('rb.gal.shelf') || '["train"]')), order: [] };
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
  const c = CAT[e.scenario], d = e.description || '', i = d.indexOf(':');
  return {
    sec: e.section || c?.section || KIND_SEC[e.kind] || 'other',
    sub: e.group ?? c?.group ?? '',
    title: e.title || c?.title || (i > 0 && i < 60 ? d.slice(0, i) : (e.scenario || e.file)),
    place: e.subtitle ?? c?.subtitle ?? '',
  };
}
function outcomeOf(e, sec) {
  const o = e.outcome || '';
  if (sec === 'drill' || sec === 'other') return o === 'AttackerTookObjective' ? ['completed', 'a'] : o === 'TimeLimit' ? ['time limit', 'n'] : [prettyOutcome(o), 'n'];
  return ({ AttackerTookObjective: ['objective taken', 'a'], DefenderBroken: ['defence broke', 'a'], AttackerBroken: ['attack broke', 'd'], DefenderHeld: ['defence held', 'd'], Withdrew: ['withdrew', 'a'], TimeLimit: ['time limit', 'n'] })[o] || [prettyOutcome(o), 'n'];
}
function setupGallery(man, url) {
  if (!man || !Array.isArray(man.entries) || !man.entries.length) return;
  const dir = url.slice(0, url.lastIndexOf('/') + 1); // entry files are relative to the manifest
  GAL.entries = man.entries.filter(e => e && typeof e.file === 'string').map(e => ({ ...e, src: /^[a-z]+:|^\//i.test(e.file) ? e.file : dir + e.file }));
  if (!GAL.entries.length) return;
  for (const e of GAL.entries) if (e.biome && e.scenario) manifestBiome.set(e.scenario, e.biome);
  for (const e of GAL.entries) { e.cat = catOf(e); e.era = eraOf(e); e.shelf = shelfOf(e); e.sub = subOf(e, e.shelf); e.when = whenOf(e); e.hay = [e.scenario, e.cat.title, e.cat.place, e.description, e.variant, ERA_INFO[e.era]?.long, e.era, outcomeOf(e, e.cat.sec)[0], ...(e.sides || []).map(x => x.name)].join(' ').toLowerCase(); }
  document.querySelectorAll('#keys .galk').forEach(r => { r.style.display = 'table-row'; });
  const eras = [...new Set(GAL.entries.map(e => e.era))].sort((a, b) => (ERA_INFO[a]?.year ?? 9999) - (ERA_INFO[b]?.year ?? 9999));
  if (GAL.era !== 'all' && !eras.includes(GAL.era)) GAL.era = 'all';
  $('galEras').innerHTML = [['all', 'All eras', GAL.entries.length], ...eras.map(k => [k, ERA_INFO[k] ? `${ERA_INFO[k].label} · ${ERA_INFO[k].long}` : k, GAL.entries.filter(e => e.era === k).length])]
    .map(([k, l, n]) => `<button data-era="${escA(k)}">${esc(l)}<span class="n">${n}</span></button>`).join('');
  $('galFoot').textContent = `${GAL.entries.length} replays · ${eras.length} era${eras.length > 1 ? 's' : ''} · build ${man.build || '?'} · ${((man.total_bytes || 0) / 1048576).toFixed(0)} MB`;
  renderGallery();
}
function blurbOf(e) { // the description without its title prefix and internal dossier references
  let d = (e.description || '').replace(/\s*\((?:docs\/[^)]*|exercise after[^)]*)\)/g, '');
  const i = d.indexOf(':'); if ((e.title || CAT[e.scenario]) && i > 0 && i < 70) d = d.slice(i + 1).trim();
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
function renderGallery() {
  describeCurrent();
  if (!GAL.entries.length) return;
  document.querySelectorAll('#galEras button').forEach(b => b.classList.toggle('on', b.dataset.era === GAL.era));
  const q = GAL.q.trim().toLowerCase().split(/\s+/).filter(Boolean);
  const shown = GAL.entries.map((e, i) => [e, i]).filter(([e]) => (GAL.era === 'all' || e.era === GAL.era) && q.every(w => e.hay.includes(w)));
  GAL.order = []; GAL.cards = [];
  let html = '';
  for (const [shelf, label, blurb] of SHELVES) {
    const inSec = shown.filter(([e]) => e.shelf === shelf);
    if (!inSec.length) continue;
    // one card per scenario (and variant), runs (seeds) as chips. Battles in date order (the era's
    // year for those without a date), the rest in manifest order within their sub-heading.
    const cards = new Map();
    const dated = shelf === 'real' || shelf === 'typical';
    for (const [e, i] of inSec.sort(([a], [b]) => dated ? a.when - b.when : 0)) {
      const key = e.scenario + '|' + (e.variant || '');
      if (!cards.has(key)) cards.set(key, { e, runs: [] });
      cards.get(key).runs.push([e, i]);
    }
    const nCards = cards.size, shut = GAL.shut.has(shelf) && !q.length && !inSec.some(([, i]) => i === GAL.cur); // the replay shown keeps its shelf open
    html += `<div class="sec${shut ? ' shut' : ''}" data-sec="${shelf}"><span class="lb">${esc(label)}</span><span class="n">${nCards} scenario${nCards > 1 ? 's' : ''} · ${inSec.length} replay${inSec.length > 1 ? 's' : ''}</span><span class="tw">${shut ? '▸ show' : '▾'}</span></div>` +
      `<div class="blurb${shut ? ' shut' : ''}" data-sec="${shelf}">${esc(blurb)}</div><div class="secbody">`;
    let sub = null;
    const list = [...cards.values()];
    const subs = [...new Set(list.map(c => c.e.sub))];
    for (const sb of subs) for (const c of list.filter(c => c.e.sub === sb)) {
      const { e, runs } = c;
      if (sb && sb !== sub) { html += `<div class="sub">${esc(sb)}</div>`; } sub = sb;
      runs.sort(([a], [b]) => (a.seed ?? 0) - (b.seed ?? 0));
      if (!shut) GAL.cards.push(runs[0][1]);
      const cur = runs.some(([, i]) => i === GAL.cur), era = ERA_INFO[e.era];
      html += `<div class="card${cur ? ' cur' : ''}"><div class="l1"><span class="nm">${esc(e.cat.title)}${e.variant ? ` <span style="font-weight:400;color:var(--dim);font-size:11.5px">· ${esc(e.variant)}</span>` : ''}</span><span class="era">${e.status === 'wip' ? 'Work in progress · ' : ''}${esc(era ? era.label : e.era)}</span></div>` +
        (e.cat.place ? `<div class="pl">${esc(e.cat.place)}</div>` : '') +
        `<div class="ds" title="${escA(e.description || '')}">${esc(blurbOf(e))}</div><div class="runs">` +
        runs.map(([r, i]) => { if (!shut) GAL.order.push(i); const [oc, cls] = outcomeOf(r, r.cat.sec); return `<span class="run${i === GAL.cur ? ' cur' : ''}" data-i="${i}" title="${escA(runLabel(r))}"><span class="dot ${cls}"></span><b>Seed ${esc(String(r.seed ?? '?'))}</b> ${esc(oc)}${r.duration_s !== undefined ? ` · ${fmtT(r.duration_s)}` : ''}</span>`; }).join('') +
        `</div></div>`;
    }
    html += `</div>`;
  }
  $('galList').innerHTML = html || `<div class="empty">No replays match${GAL.q ? ` “${esc(GAL.q)}”` : ''}${GAL.era !== 'all' ? ` in ${esc(ERA_INFO[GAL.era]?.label || GAL.era)}` : ''}.</div>`;
  const nScen = new Set(shown.map(([e]) => e.scenario + '|' + (e.variant || ''))).size;
  $('galTitle').textContent = `Replays · ${nScen} scenario${nScen === 1 ? '' : 's'}${shown.length !== GAL.entries.length ? ' shown' : ''}`;
  const pos = GAL.cards.findIndex(i => runsOf(i).includes(GAL.cur));
  $('galPrev').disabled = $('galNext').disabled = GAL.cards.length < 2;
  // the stepper walks the cards of the list as shown (search, era and the hidden training shelf apply)
  const shut = SHELVES.filter(([k]) => GAL.shut.has(k)).map(([, l]) => l.toLowerCase()), filt = GAL.q || GAL.era !== 'all';
  const scope = `in open shelves${filt ? ', filtered' : ''}${shut.length ? ` (${shut.join(', ')} closed)` : ''}`;
  $('galPos').textContent = GAL.cards.length ? (pos >= 0 ? `${pos + 1} of ${GAL.cards.length} ${scope}` : `${GAL.cards.length} ${scope}`) : '';
  if (GAL.open) $('galList').querySelector('.run.cur')?.scrollIntoView({ block: 'nearest' });
}
// The title plate: what is being watched (the gallery's title and place line, else the
// catalogue's, else the scenario name) and which run of it, with seed stepping when there are more.
function describeCurrent() {
  if (!M) return;
  const e = GAL.entries[GAL.cur], c = e ? e.cat : CAT[M.scenario];
  const name = e?.cat.title || M.meta.title || c?.title || (M.scenario.charAt(0).toUpperCase() + M.scenario.slice(1)).replace(/-/g, ' ');
  $('title').textContent = name;
  $('place').textContent = e?.cat.place ?? M.meta.subtitle ?? c?.subtitle ?? '';
  $('place').style.display = $('place').textContent ? '' : 'none';
  if (e) $('sub').textContent = blurbOf(e);
  setKicker(e?.status ?? M.meta.status);
  const runs = e ? runsOf(GAL.cur) : [], k = runs.indexOf(GAL.cur), seed = M.meta.seed;
  const nav = $('runnav');
  if (runs.length > 1) {
    nav.innerHTML = `<button data-run="-1" title="previous run of this scenario (,)">◀</button><span>Run ${k + 1} of ${runs.length} · seed ${esc(String(seed ?? e.seed ?? '?'))}</span><button data-run="1" title="next run of this scenario (.)">▶</button>`;
    nav.title = 'The same scenario run again with another random seed';
  } else { nav.innerHTML = seed !== undefined ? `<span>Seed ${esc(String(seed))}${e ? ' · the only run in the gallery' : ''}</span>` : ''; nav.title = ''; }
  nav.style.display = nav.innerHTML ? '' : 'none';
}
function toggleGallery(on = !GAL.open) {
  if (!GAL.entries.length) { // no manifest: open the panel anyway and say why
    $('galTitle').textContent = 'Replays';
    $('galList').innerHTML = `<div class="empty">${esc(GAL.err || 'No replay list loaded.')} Use Open… to load a replay file.</div>`;
  }
  GAL.open = on; $('gallery').classList.toggle('open', on); $('gal').classList.toggle('on', on);
  if (on) $('galList').querySelector('.run.cur')?.scrollIntoView({ block: 'nearest' });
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
  const h = e.target.closest('.sec, .blurb');
  if (h) { const k = h.dataset.sec; GAL.shut.has(k) ? GAL.shut.delete(k) : GAL.shut.add(k); localStorage.setItem('rb.gal.shelf', JSON.stringify([...GAL.shut])); renderGallery(); return; }
  const r = e.target.closest('.run') || e.target.closest('.card')?.querySelector('.run');
  if (!r) return; toggleGallery(false); openReplay(GAL.entries[+r.dataset.i].src, { history: 'push' });
};
$('galEras').onclick = e => { const b = e.target.closest('button'); if (!b) return; GAL.era = b.dataset.era; localStorage.setItem('rb.gal.era', GAL.era); renderGallery(); };
$('galSearch').oninput = e => { GAL.q = e.target.value; renderGallery(); };
$('galSearch').onkeydown = e => { if (e.key === 'Escape') { if (e.target.value) { e.target.value = ''; GAL.q = ''; renderGallery(); } else toggleGallery(false); e.stopPropagation(); } else if (e.key === 'Enter') { const i = GAL.order[0]; if (i !== undefined) { toggleGallery(false); openReplay(GAL.entries[i].src, { history: 'push' }); } } };
$('gal').onclick = () => toggleGallery(); $('galClose').onclick = () => toggleGallery(false);
$('galPrev').onclick = () => stepScenario(-1); $('galNext').onclick = () => stepScenario(1);
$('runnav').onclick = e => { const b = e.target.closest('button'); if (b) stepRun(+b.dataset.run); };

export { GAL, describeCurrent, renderGallery, setupGallery, stepRun, stepScenario, toggleGallery };
