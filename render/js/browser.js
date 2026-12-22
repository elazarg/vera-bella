import { courses } from './grounds.js';
import { CAT, ERA_INFO, KIND_SEC, land } from './catalogue.js';
import { M, manifestBiome } from './state.js';
import { fmtT } from './math.js';
import { yearRuler } from './years.js';
import { atlasControls, drawAtlas, sites, yearLabel } from './atlas.js';

const $ = id => document.getElementById(id);
const esc = s => String(s).replace(/[&<>]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' }[c]));
function openReplay(src, options) {
  return GAL.openReplay(src, options);
}

// Reads a gallery manifest written by `rb gallery` (render/SCHEMA.md, "Gallery manifest"):
// ?gallery=URL, default gallery/index.json next to this page. Without one the browser stays
// hidden and the viewer works on a single replay (?replay=, Open…, drop) as before.
const GAL = { entries: [], cur: -1, open: false, era: 'all', q: '', shelf: 'all', order: [], cards: [], peek: -1 };
const SHELVES = [
  ['real', 'History'], ['train', 'Training'], ['typical', 'Typical actions'],
  ['small', 'Small fights'], ['test', 'Developer tests'],
];
// A held-out historical encounter still belongs with its historical peers.
// Isolate diagnostic fixtures, including the static range comparisons.
const tests = new Set([
  'drill-supp-trial-105','drill-supp-volume-105','drill-kit-ground','drill-walls-village',
  'drill-mine-blunder','drill-tank-mines','drill-tank-dust','drill-tank-he','drill-mg-sustained',
  'drill-missile-volley-100','drill-missile-volley-140','drill-missile-volley-200',
  'drill-open-ground-1879','drill-atgun-column','drill-surprise-night',
]);
const YEAR = /\b(1[5-9]\d\d|20\d\d)\b/;
const MONTHS = ['jan', 'feb', 'mar', 'apr', 'may', 'jun', 'jul', 'aug', 'sep', 'oct', 'nov', 'dec'];
function shelfOf(e) {
  const s = e.cat.sec;
  if (e.site) return 'real';
  if (s === 'test' || tests.has(e.scenario)) return 'test';
  if (e.scenario?.startsWith('drill-')) return 'train';
  if (s === 'history' || (s === 'battle' && YEAR.test(e.cat.place))) return 'real';
  if (s === 'battle') return 'typical';
  if (s === 'cqb') return 'small';
  return 'train';
}
function eraHeading(era) { const x = ERA_INFO[era]; return x ? `${x.label} · ${x.long}` : era; }
function subOf(e, shelf) {
  if (shelf === 'real' && e.site) return yearLabel(e.site.year);
  if (shelf === 'typical' || shelf === 'real') return eraHeading(e.era);
  return e.cat.sub || (e.cat.sec === 'other' ? 'Marches and orders' : '');
}
// Sort key: the date in the place line ("4 July 1806", "16 Dec 1944") if any, else the era's year.
function whenOf(e) {
  if (e.site) return e.site.year < 0 ? e.site.year * 10000 : e.site.date;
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
  if (e.study) return ['historical map study', 'n'];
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
  GAL.cur = -1;
  GAL.entries = man.entries.filter(e => e && typeof e.file === 'string').map(e => ({
    ...e, src: resolve(e.file), parts: Array.isArray(e.parts) ? e.parts.map(resolve) : undefined,
    film: e.film && typeof e.film.file === 'string' ? { ...e.film, src: resolve(e.film.file) } : undefined,
  }));
  if (!GAL.entries.length) return;
  GAL.featured = GAL.entries.find(e => e.file === man.featured);
  // Separate the main gallery, guided examples and individual offline exports.
  GAL.filterKey = 'rb.gal.' + (location.protocol === 'file:' ? location.pathname : new URL(url, location.href).href);
  GAL.era = localStorage.getItem(GAL.filterKey + '.era') || 'all';
  GAL.shelf = localStorage.getItem(GAL.filterKey + '.tab') || 'all';
  GAL.q = $('galSearch').value = '';
  GAL.peek = -1; GAL.year = null; GAL.area = null;
  for (const e of GAL.entries) if (e.biome && e.scenario) manifestBiome.set(e.scenario, e.biome);
  // a pack the catalogue does not know names its era itself (the entry's `era_info`, from the
  // pack's [look.era]: render/SCHEMA.md "Gallery manifest")
  for (const e of GAL.entries) { const id = e.pack?.id, x = e.era_info; if (id && x && !ERA_INFO[id] && x.label) ERA_INFO[id] = { label: x.label, long: x.long || x.label, year: Number.isFinite(x.year) ? x.year : 9999 }; }
  for (const e of GAL.entries) { e.site = sites.get(e.scenario); e.cat = catOf(e); e.era = eraOf(e); e.shelf = shelfOf(e); e.sub = subOf(e, e.shelf); e.when = whenOf(e); e.hay = fold([e.site?.name, e.site?.region, e.site?.label, e.scenario, e.cat.title, e.cat.place, e.description, e.variant, ERA_INFO[e.era]?.long, e.era, outcomeOf(e, e.cat.sec)[0], ...(e.sides || []).map(x => x.name)].join(' ')); }
  document.querySelectorAll('#keys .galk').forEach(r => { r.style.display = 'table-row'; });
  const eras = [...new Set(GAL.entries.map(e => e.era))].sort((a, b) => (ERA_INFO[a]?.year ?? 9999) - (ERA_INFO[b]?.year ?? 9999));
  GAL.historical = GAL.entries.some(e => e.site);
  $('gallery').classList.toggle('historical', GAL.historical);
  if (!localStorage.getItem(GAL.filterKey + '.tab') && GAL.historical) GAL.shelf = 'real';
  if (GAL.era !== 'all' && !eras.includes(GAL.era)) GAL.era = 'all';
  if (GAL.shelf !== 'all' && !GAL.entries.some(e => e.shelf === GAL.shelf && (GAL.era === 'all' || e.era === GAL.era))) GAL.shelf = 'all';
  const eraOption = (id, label) => new Option(label, id);
  $('galEras').replaceChildren(eraOption('all', 'All eras'),
    ...eras.map(k => eraOption(k, eraHeading(k))));
  $('galFoot').textContent = 'Select a scenario to watch · # selects a run · ↑ ↓ browse · Enter opens · / searches';
  renderGallery();
}
function blurbOf(e) { // the description without its title prefix and internal dossier references
  let d = (e.description || '').replace(/\s*\((?:docs\/[^)]*|exercise after[^)]*)\)/g, '');
  // A timestamp such as 0:08 inside a sentence is part of the description.
  const i = d.search(/:\s/); if ((e.title || CAT[e.scenario]) && i > 0 && i < 70) d = d.slice(i + 1).trim();
  return d.charAt(0).toUpperCase() + d.slice(1);
}
const fold = s => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
// The runs (seeds) of the scenario and variant of entry i, in seed order.
function runsOf(i) {
  const e = GAL.entries[i]; if (!e) return [];
  return GAL.entries.map((x, j) => [x, j]).filter(([x]) => x.scenario === e.scenario && (x.variant || '') === (e.variant || '')).sort(([a], [b]) => (a.seed ?? 0) - (b.seed ?? 0)).map(([, j]) => j);
}
// One row per scenario and variant. The map and date filters act only on
// History. Keep all seeds available on the row and in the player.
function cardsShown() {
  const q = fold(GAL.q.trim()).split(/\s+/).filter(Boolean);
  const shown = GAL.entries.map((e, i) => [e, i]).filter(([e]) => (GAL.era === 'all' || e.era === GAL.era) && q.every(w => e.hay.includes(w)));
  const out = [];
  for (const [shelf] of SHELVES) {
    if (GAL.shelf !== 'all' && GAL.shelf !== shelf) continue;
    const dated = shelf === 'real' || shelf === 'typical';
    const inSec = shown.filter(([e]) => e.shelf === shelf &&
      (!GAL.year || e.site?.year === GAL.year) && (!GAL.area || GAL.area.includes(e.site))).sort(([a], [b]) => dated ? a.when - b.when : 0);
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
  $('galWorld').hidden = !GAL.area;
  $('galEras').value = GAL.era;
  const { shown, cards } = cardsShown();
  const history = GAL.shelf === 'real' && GAL.historical;
  $('gallery').classList.toggle('atlas', history);
  $('galReset').hidden = !(GAL.year || GAL.area || GAL.q || GAL.era !== 'all');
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

    const place = e.site ? e.site.label + ' · ' + e.site.region : e.cat.place || era?.label || e.era;
    const seeds = runs.length > 1 ? runs.map(([r,i]) => `<button class="seed${i===GAL.cur?' cur':''}" data-i="${i}" title="Watch seed ${escA(r.seed)}">#${esc(r.seed)}</button>`).join('') : '';
    html += `<div class="row${cur?' cur':''}" data-i="${first}"><button class="watch" data-i="${first}" title="Watch ${escA(e.cat.title)}"><span class="triangle">▶</span><span class="rowText">
      <span class="nm">${esc(e.cat.title)}${e.variant ? ' · ' + esc(e.variant) : ''}</span>
      <span class="pl">${esc(place)}${e.study ? ' · Map study' : ''}${e.status === 'wip' ? ' · <b class="wip">WIP</b>' : ''}</span></span></button>
      ${seeds}<span class="duration">${e.duration_s ? fmtT(e.duration_s) : ''}</span></div>`;
  }
  $('galList').innerHTML = html || `<div class="empty">No replays match${GAL.q ? ` “${esc(GAL.q)}”` : ''}${GAL.era !== 'all' ? ` in ${esc(ERA_INFO[GAL.era]?.label || GAL.era)}` : ''}.</div>`;
  const nScen = cards.length;
  $('galTitle').textContent = `${nScen} scenario${nScen === 1 ? '' : 's'}`;
  const pos = GAL.cards.findIndex(i => runsOf(i).includes(GAL.cur));
  $('galPrev').disabled = $('galNext').disabled = GAL.cards.length < 2;
  const filt = GAL.q || GAL.era !== 'all' || GAL.shelf !== 'all';
  $('galPos').textContent = GAL.cards.length ? (pos >= 0 ? `${pos + 1} of ${GAL.cards.length}${filt ? ' shown' : ''}` : `${GAL.cards.length}${filt ? ' shown' : ''}`) : '';
  if (!GAL.open || !GAL.cards.includes(GAL.peek)) GAL.peek = GAL.cards[pos] ?? GAL.cards[0] ?? -1;
  if (history) {
    GAL.mapped = cards.map(c=>c.e);
    renderYears(shown.map(([e])=>e));
    if (GAL.open) redraw();
  }
  renderPeek();
  if (GAL.open) $('galList').querySelector('.row.cur')?.scrollIntoView({ block: 'nearest' });
}
function selectYear(year) {
  GAL.year = year === GAL.year ? null : year;
  GAL.area = null;
  renderGallery();
  $('galList').scrollTop = 0;
}
const ruler = yearRuler($('yearAxis'),selectYear);

function renderYears(entries) {
  const years = [...new Set(entries.filter(e=>e.site).map(e=>e.site.year))].sort((a,b)=>a-b);
  ruler.update(years,GAL.year);
  const bar = $('galYear');
  bar.max = years.length;
  bar.value = Math.max(0, years.indexOf(GAL.year)+1);
  bar.disabled = !years.length;
  const label = GAL.year ? yearLabel(GAL.year) : 'All years';
  $('galWhen').textContent = label;
  bar.setAttribute('aria-valuetext', label);
  bar.oninput = () => { GAL.year = years[bar.value-1] || null; GAL.area = null; renderGallery(); };
  $('galYears').innerHTML = years.map(y => `<button data-year="${y}" aria-pressed="${GAL.year === y}">${yearLabel(y)}</button>`).join('');
}
const atlasView = atlasControls($('galMap'), redraw);
function redraw() {
  if (!GAL.open || !$('gallery').classList.contains('atlas')) return;
  drawAtlas($('galMap'), land.rings, GAL.mapped, atlasView, places => {
    GAL.area = places; GAL.peek = -1; renderGallery(); $('galList').scrollTop = 0;
  });
  highlight();
}
new ResizeObserver(redraw).observe($('galMap'));
function highlight() {
  const site = GAL.entries[GAL.peek]?.site;
  for (const pin of $('galMap').querySelectorAll('.pin')) pin.classList.toggle('active', pin.sites.includes(site));
}
function renderPeek() {
  document.querySelectorAll('#galList .row').forEach(r=>r.classList.toggle('pk', +r.dataset.i === GAL.peek));
  highlight();
  if ($('gallery').classList.contains('atlas')) return;
  const e = GAL.entries[GAL.peek], el = $('galPeek');
  if (!e) { el.textContent = 'No matches. Try another year or clear the filters.'; return; }
  const details = e.look_for || blurbOf(e);
  const runs = runsOf(GAL.peek);
  const meta = [e.study ? 'Historical map study' : e.live ? 'Simulated' : 'Recorded',e.held_out > 0 ? 'Held-out study' : '',e.status === 'wip' ? 'Work in progress' : ''].filter(Boolean);
  el.innerHTML = `<div class="kick">${esc(meta.join(' · '))}</div>
    <h3>${esc(e.cat.title)}</h3><div class="pl">${esc(e.site ? e.site.label+' · '+e.site.region : e.cat.place)}</div>
    <div class="runs">${runs.map(i=> {
      const r = GAL.entries[i];
      return `<button class="run" data-i="${i}">▶ Watch${runs.length>1 ? ' #'+esc(r.seed) : ''}${r.duration_s ? ' · '+fmtT(r.duration_s) : ''}</button>`;
    }).join('')}</div>
    <details><summary>Scenario notes and results</summary><p>${esc(details)}</p>${runs.map(i=>{
      const r=GAL.entries[i];
      if (r.study) return '';
      return `<p>Seed ${esc(r.seed ?? '–')} · ${esc(outcomeOf(r,r.cat.sec)[0])}<br>${(r.sides||[]).map(s=>esc(s.name)+' · '+(s.strength || 0)+' people').join('<br>')}</p>`;
    }).join('')}</details>`;
}
function peekAt(i) { if (i !== undefined && i >= 0 && i !== GAL.peek) { GAL.peek = i; renderPeek(); } }
// Keys while the browser is open: ↑↓ move the peek through the list, Enter opens its first run.
function galKey(k) {
  if (!GAL.open || !GAL.cards.length) return false;
  if (k === 'arrowdown' || k === 'arrowup') { const p = GAL.cards.indexOf(GAL.peek); peekAt(GAL.cards[Math.max(0, Math.min(GAL.cards.length - 1, p + (k === 'arrowdown' ? 1 : -1)))]); $('galList').querySelector('.row.pk')?.scrollIntoView({ block: 'nearest' }); return true; }
  if (k === 'enter' && GAL.peek >= 0) { openReplay(GAL.entries[GAL.peek].src, { history: 'push' }); return true; }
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
  GAL.setKicker?.(e?.status ?? M.meta.status);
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
  if (!on && document.body.classList.contains('library')) {
    if (!M) return;
    const current = GAL.entries[GAL.cur];
    if (current && location.protocol !== 'file:') {
      const url = new URL(location.href);
      url.searchParams.set('replay', current.src);
      history.pushState(null, '', url);
    }
    document.body.classList.remove('library');
  }
  if (!on) {
    $('galClose').textContent = '✕';
    $('galClose').title = 'Close (G or Esc)';
  }
  GAL.open = on; $('gallery').classList.toggle('open', on); $('gal').classList.toggle('on', on);
  if (on) {
    redraw();
    const current = $('galList').querySelector('.row.cur');
    if (current) GAL.peek = +current.dataset.i;
    renderPeek();
    current?.scrollIntoView({ block: 'center' });
  }
}
// Previous / next scenario in the list as shown (filter, search, open shelves), at its first seed.
function stepScenario(d) {
  const o = GAL.cards, n = o.length; if (!n) return;
  const p = o.findIndex(i => runsOf(i).includes(GAL.cur)), j = p < 0 ? (d > 0 ? 0 : n - 1) : (p + d + n) % n;
  openReplay(GAL.entries[o[j]].src, { history: 'push' });
}
// Previous / next run (seed) of the scenario being watched.
function stepRun(d) {
  const r = runsOf(GAL.cur), n = r.length; if (n < 2) return;
  openReplay(GAL.entries[r[(r.indexOf(GAL.cur) + d + n) % n]].src, { history: 'push' });
}
$('galList').onclick = e => {
  const d = e.target.closest('button[data-i]'), r = e.target.closest('.row');
  const i = d ? +d.dataset.i : r ? +r.dataset.i : NaN; if (Number.isNaN(i)) return;
  openReplay(GAL.entries[i].src, { history: 'push' });
};
$('galList').onmouseover = e => { const r = e.target.closest('.row'); if (r) peekAt(+r.dataset.i); };
$('galPeek').onclick = e => { const b = e.target.closest('.run'); if (!b) return; openReplay(GAL.entries[+b.dataset.i].src, { history: 'push' }); };
$('galTabs').onclick = e => { const b = e.target.closest('button'); if (!b) return; GAL.area = GAL.year = null; GAL.shelf = b.dataset.tab; localStorage.setItem(GAL.filterKey + '.tab', GAL.shelf); renderGallery(); };
$('galEras').onchange = e => { GAL.area = GAL.year = null; GAL.era = e.target.value; localStorage.setItem(GAL.filterKey + '.era', GAL.era); renderGallery(); };
$('galEras').onkeydown = e => { if (e.key === 'Escape') toggleGallery(false); };
$('galReset').onclick = () => {
  ruler.fit();
  GAL.year = GAL.area = null;
  GAL.q = $('galSearch').value = '';
  GAL.era = 'all';
  localStorage.removeItem(GAL.filterKey + '.era');
  renderGallery();
};
$('galWhen').onclick = () => { ruler.fit(); selectYear(null); };
$('galYears').onclick = e => {
  const year = Number(e.target.dataset.year);
  if (year) selectYear(year);
};
$('galWorld').onclick = () => { GAL.area = null; renderGallery(); };
$('galSearch').oninput = e => { GAL.q = e.target.value; GAL.area = GAL.year = null; renderGallery(); };
$('galSearch').onkeydown = e => { if (e.key === 'Escape') { if (e.target.value) { e.target.value = ''; GAL.q = ''; renderGallery(); } else toggleGallery(false); e.stopPropagation(); } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp' || e.key === 'Enter') { e.preventDefault(); e.stopPropagation(); galKey(e.key.toLowerCase()); } };
$('galFile').onclick = () => $('file').click();
$('gal').onclick = () => toggleGallery(); $('galClose').onclick = () => M || !GAL.entries.length ? toggleGallery(false) : openReplay(GAL.featured?.src || GAL.entries[0].src, {history:'push'});
$('galPrev').onclick = () => stepScenario(-1); $('galNext').onclick = () => stepScenario(1);
$('runnav').onclick = e => {
  const b = e.target.closest('button'); if (!b) return;
  if (b.dataset.entry !== undefined) {
    const i = +b.dataset.entry;
    if (i !== GAL.cur) openReplay(GAL.entries[i].src, { history: 'push' });
  } else stepRun(+b.dataset.run); };

export { GAL, describeCurrent, galKey, renderGallery, setupGallery, stepRun, stepScenario, toggleGallery };
