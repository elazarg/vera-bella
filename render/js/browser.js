import { readSeed, runURL, hasHabituation, hasSharedAttention } from './simulation.js';
import { runGroup } from './comparison.js';
import { preferences } from './preferences.js';
import { courses } from './grounds.js';
import { CAT, ERA_INFO, KIND_SEC, land } from './catalogue.js';
import { M, manifestBiome } from './state.js';
import { fmtT, fmtTick } from './math.js';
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
  'drill-open-ground-1879','drill-atgm-range','drill-atgun-column','drill-surprise-night',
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
    title: hasBackground(e.scenario) ? 'El Firdan' :
      e.title || c?.title || (i > 0 && i < 60 ? d.slice(0, i) : (e.scenario || e.file)),
    place: e.subtitle ?? c?.subtitle ?? '',
  };
}
function hasBackground(id) {
  return id === 'el-firdan' || id === 'el-firdan-no-missiles';
}
// El Firdan uses two separate pack files for a single battle. Keep the
// original run IDs in links, the simulation and recording comparisons.
const battle = e => e.scenario === 'el-firdan-no-missiles' ? 'el-firdan' : e.scenario;
const defence = e => e.scenario === 'el-firdan-no-missiles' ? 'Without missile teams' : 'With missile teams';
const cardKey = e => runGroup({ ...e, scenario: battle(e) });
const runOrder = ([a], [b]) => Number(a.scenario !== battle(a)) - Number(b.scenario !== battle(b)) ||
  (a.seed ?? 0) - (b.seed ?? 0);
const hasVariants = entries => entries.some(e => e.scenario !== entries[0].scenario);
function outcomeOf(e, sec) {
  if (e.live && (!e.sim || e.sim.pending)) return ['live simulation', 'n'];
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
  GAL.manifest = url;
  GAL.err = '';
  $('gallery').classList.remove('showDetails');
  GAL.entries = man.entries.filter(e => e && !e.study && typeof e.file === 'string').map(e => ({
    ...e, src: resolve(e.file), parts: Array.isArray(e.parts) ? e.parts.map(resolve) : undefined,
    film: e.film && typeof e.film.file === 'string' ? { ...e.film, src: resolve(e.film.file) } : undefined,
  }));
  if (!GAL.entries.length) return;
  GAL.featured = GAL.entries.find(e => e.file === man.featured);
  GAL.simulator = GAL.entries.some(e=>e.sim?.pending);
  if (GAL.simulator) {
    const label = 'Browse scenarios';
    $('gallery').setAttribute('aria-label','Scenario catalogue');
    $('gallery').querySelector('.brand span').textContent = 'Scenario catalogue';
    $('gal').setAttribute('aria-label',label);
    $('gal').title = label+' (G)';
    $('gal').querySelector('.control-text').textContent = ' Scenarios';
    $('galSearch').placeholder = 'Search scenarios';
    $('galSearch').setAttribute('aria-label','Search scenarios');
    const help = $('keys').querySelector('.galk');
    help.querySelector('th').textContent = 'Scenarios';
    help.querySelector('td').innerHTML = '<kbd>G</kbd> catalogue · <kbd>[ ]</kbd> previous / next scenario · New run changes the seed · Details lets you restart the same seed';
  }
  // Separate the main gallery, guided examples and individual offline exports.
  GAL.filterKey = 'rb.gal.' + (location.protocol === 'file:' ? location.pathname : new URL(url, location.href).href);
  GAL.era = preferences.getItem(GAL.filterKey + '.era') || 'all';
  GAL.shelf = preferences.getItem(GAL.filterKey + '.tab') || 'all';
  GAL.q = $('galSearch').value = '';
  GAL.peek = -1; GAL.year = null; GAL.area = null;
  $('atlas').classList.remove('continuous');
  $('galScale').setAttribute('aria-pressed','false');
  $('galScale').textContent = 'Scale';
  for (const e of GAL.entries) if (e.biome && e.scenario) manifestBiome.set(e.scenario, e.biome);
  // a pack the catalogue does not know names its era itself (the entry's `era_info`, from the
  // pack's [look.era]: render/SCHEMA.md "Gallery manifest")
  for (const e of GAL.entries) { const id = e.pack?.id, x = e.era_info; if (id && x && !ERA_INFO[id] && x.label) ERA_INFO[id] = { label: x.label, long: x.long || x.label, year: Number.isFinite(x.year) ? x.year : 9999 }; }
  for (const e of GAL.entries) { e.site = sites.get(e.scenario); e.cat = catOf(e); e.era = eraOf(e); e.shelf = shelfOf(e); e.sub = subOf(e, e.shelf); e.when = whenOf(e); e.hay = fold([e.site?.name, e.site?.region, e.site?.label, e.scenario, e.cat.title, e.cat.place, e.description, e.variant, ERA_INFO[e.era]?.long, e.era, outcomeOf(e, e.cat.sec)[0], ...(e.sides || []).map(x => x.name)].join(' ')); }
  // A search for either setup should still offer both in the same card.
  for (const e of GAL.entries.filter(e => hasBackground(e.scenario))) {
    e.hay += ' el fierdan el ferdan ' + fold(defence(e));
  }
  document.querySelectorAll('#keys .galk').forEach(r => { r.style.display = 'table-row'; });
  const eras = [...new Set(GAL.entries.map(e => e.era))].sort((a, b) => (ERA_INFO[a]?.year ?? 9999) - (ERA_INFO[b]?.year ?? 9999));
  GAL.historical = GAL.entries.some(e => e.site);
  $('gallery').classList.toggle('historical', GAL.historical);
  if (!preferences.getItem(GAL.filterKey + '.tab') && GAL.historical && !GAL.simulator) GAL.shelf = 'real';
  if (GAL.era !== 'all' && !eras.includes(GAL.era)) GAL.era = 'all';
  if (GAL.shelf !== 'all' && !GAL.entries.some(e => e.shelf === GAL.shelf && (GAL.era === 'all' || e.era === GAL.era))) GAL.shelf = 'all';
  const eraOption = (id, label) => new Option(label, id);
  $('galEras').replaceChildren(eraOption('all', 'All eras'),
    ...eras.map(k => eraOption(k, eraHeading(k))));
  if (new URLSearchParams(location.search).get('library') === 'all') GAL.era = GAL.shelf = 'all';
  $('galFoot').innerHTML = '<span><kbd>↑</kbd> <kbd>↓</kbd> Browse <kbd>Enter</kbd> Open <kbd>/</kbd> Search</span><span>Drop a replay here · JSON or gzip</span>';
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
  const group = cardKey(e);
  return GAL.entries.map((x, j) => [x, j]).filter(([x]) => cardKey(x) === group).sort(runOrder).map(([, j]) => j);
}
// One row per scenario and variant. The map and date filters act only on
// History. Keep all seeds available on the row and in the player.
function cardsShown() {
  const q = fold(GAL.q.trim()).split(/\s+/).filter(Boolean);
  const inEra = GAL.entries.map((e, i) => [e, i]).filter(([e]) => GAL.era === 'all' || e.era === GAL.era);
  const matches = new Set(inEra.filter(([e]) => q.every(w => e.hay.includes(w))).map(([e]) => cardKey(e)));
  const shown = inEra.filter(([e]) => matches.has(cardKey(e)));
  const out = [];
  for (const [shelf] of SHELVES) {
    if (GAL.shelf !== 'all' && GAL.shelf !== shelf) continue;
    const dated = shelf === 'real' || shelf === 'typical';
    const inSec = shown.filter(([e]) => e.shelf === shelf &&
      (!GAL.year || e.site?.year === GAL.year) && (!GAL.area || GAL.area.includes(e.site))).sort(([a], [b]) => dated ? a.when - b.when : 0);
    const cards = new Map();
    for (const [e, i] of inSec) {
      const key = cardKey(e);
      if (!cards.has(key)) cards.set(key, { e, shelf, runs: [] });
      cards.get(key).runs.push([e, i]);
    }
    const list = [...cards.values()];
    for (const sb of [...new Set(list.map(c => c.e.sub))]) for (const c of list.filter(c => c.e.sub === sb)) {
      c.runs.sort(runOrder); c.e = c.runs[0][0]; out.push(c);
    }
  }
  return { shown, cards: out };
}
function renderGallery() {
  describeCurrent();
  if (!GAL.entries.length) return;
  $('gallery').classList.remove('showDetails');
  $('galWorld').hidden = !GAL.area;
  $('galEras').value = GAL.era;
  const { shown, cards } = cardsShown();
  const history = GAL.shelf === 'real' && GAL.historical;
  $('gallery').classList.toggle('atlas', history);
  $('galReset').hidden = !(GAL.year || GAL.area || GAL.q || GAL.era !== 'all');
  // shelf tabs with their counts under the era and search filters
  const scenarioKey = e => e.era+'/'+battle(e);
  const nShelf = k => new Set(shown.filter(([e]) => k === 'all' || e.shelf === k).map(([e]) => scenarioKey(e))).size;
  const categories = [];
  for (const [k, l] of [['all', 'All'], ...SHELVES]) {
    let button = $('galTabs').querySelector('[data-tab="'+k+'"]');
    if (!button) {
      button = document.createElement('button');
      button.dataset.tab = k;
      button.append(l, document.createElement('span'));
      button.lastChild.className = 'n';
      $('galTabs').append(button);
    }
    button.lastChild.textContent = nShelf(k);
    button.hidden = k !== 'all' && !GAL.entries.some(e => e.shelf === k);
    button.classList.toggle('on', GAL.shelf === k);
    button.setAttribute('aria-pressed', GAL.shelf === k);
    if (!button.hidden) categories.push(new Option(l+' · '+button.lastChild.textContent,k));
  }
  $('galCategory').replaceChildren(...categories);
  $('galCategory').value = GAL.shelf;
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
    const variants = hasVariants(runs.map(([r]) => r));
    const seeds = variants ? '<button class="many" aria-controls="galPeek" aria-label="Choose missile teams for El Firdan">2 variants</button>'
      : e.sim?.pending ? '' : runs.length > 6
      ? `<button class="many" aria-controls="galPeek" aria-label="Choose a seed for ${escA(e.cat.title)}">${runs.length} seeds</button>`
      : runs.length > 1 ? runs.map(([r,i]) => `<button class="seed${i===GAL.cur?' cur':''}" data-i="${i}" aria-label="Watch ${escA(e.cat.title)}, seed ${escA(r.seed)}, ${fmtT(r.duration_s)}" title="Seed ${escA(r.seed)} · ${fmtT(r.duration_s)}">#${esc(r.seed)}</button>`).join('') : '';
    const mark = e.status === 'wip' ? 'WIP' : '';
    const duration = e.sim?.pending ? 'Live' : e.duration_s ? fmtT(e.duration_s) : '';
    html += `<div class="row${cur?' cur':''}" data-i="${first}">
      <button class="watch" data-i="${first}" title="${e.sim?.pending ? 'Start' : 'Watch'} ${escA(e.cat.title)}">
        <span class="triangle" aria-hidden="true">▶</span>
        <span class="rowText"><span class="nm">${esc(e.cat.title)}${e.variant ? ' · ' + esc(e.variant) : ''}</span>
        <span class="pl">${esc(place)}${mark ? ` <b class="tag">${mark}</b>` : ''}</span></span>
      </button>
      <div class="rowTools">${seeds ? `<span class="seeds">${seeds}</span>` : `<span class="duration">${duration}</span>`}</div>
      <button class="info" aria-label="Details for ${escA(e.cat.title)}" aria-controls="galPeek">i</button>
    </div>`;
  }
  $('galList').innerHTML = html || `<div class="empty"><strong>No scenarios match${GAL.q ? ` “${esc(GAL.q)}”` : ''}.</strong>
    <p>Try another search or browse all categories.</p><button class="showAll">Show all scenarios</button></div>`;
  const scenarios = [...new Set(cards.map(c=>scenarioKey(c.e)))];
  const nScen = scenarios.length;
  $('galTitle').textContent = `${nScen} scenario${nScen === 1 ? '' : 's'}`;
  const pos = GAL.cards.findIndex(i => runsOf(i).includes(GAL.cur));
  $('galPrev').disabled = $('galNext').disabled = GAL.cards.length < 2;
  const filt = GAL.q || GAL.era !== 'all' || GAL.shelf !== 'all';
  // Variants have separate rows but belong to one scenario in the counts.
  const active = cards[pos]?.e;
  const ordinal = active ? (scenarios.indexOf(scenarioKey(active))+1)+' of ' : '';
  $('galPos').textContent = nScen ? ordinal+nScen+(filt ? ' shown' : '')+(active?.variant ? ' · variant' : '') : '';
  if (!GAL.open || !GAL.cards.includes(GAL.peek)) {
    const featured = GAL.entries.indexOf(GAL.featured);
    GAL.peek = GAL.cards[pos] ?? GAL.cards.find(i => runsOf(i).includes(featured)) ?? GAL.cards[0] ?? -1;
  }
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
  $('atlas').classList.toggle('singleYear', years.length < 2);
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
  for (const pin of $('galMap').querySelectorAll('.pin')) {
    pin.classList.toggle('active', pin.sites.includes(site));
    pin.setAttribute('aria-pressed', !!GAL.area && pin.sites.every(s => GAL.area.includes(s)));
  }
}
// The inspector can open an authored moment directly from the library,
// before the renderer has loaded. Use manifest indices, not parsed labels.
function runPicker(el, runs) {
  const controls = el.querySelector('.runs');
  const entries = runs.map(i=>GAL.entries[i]);
  const variants = hasVariants(entries);
  if (entries[0].sim?.pending) {
    controls.innerHTML = `<label class="liveSeed">Seed
      <input id="customSeed" type="text" inputmode="numeric" placeholder="Random" autocomplete="off" maxlength="16" spellcheck="false"></label>
      <button class="run" data-i="${runs[0]}"><span aria-hidden="true">▶</span> Start simulation</button>`;
    if (variants) {
      const select = document.createElement('select');
      select.id = 'previewVariant';
      select.setAttribute('aria-label', 'Defending force');
      for (const i of runs) select.add(new Option(defence(GAL.entries[i]),i));
      const query = fold(GAL.q.trim());
      const match = runs.find(i => query && GAL.entries[i].hay.includes(query));
      if (runs.includes(GAL.cur)) select.value = GAL.cur;
      else if (match != null) select.value = match;
      select.onchange = () => {
        const e = GAL.entries[+select.value];
        controls.querySelector('.run').dataset.i = select.value;
        el.querySelector('.watchFor').textContent = e.look_for || blurbOf(e);
      };
      controls.prepend(select);
      select.onchange();
    }
    el.querySelector('#adaptiveHearing').checked = hasHabituation(M?.meta?.options);
    el.querySelector('#sharedAttention').checked = hasSharedAttention(M?.meta?.options);
    const input = controls.querySelector('#customSeed');
    input.oninput = () => input.setCustomValidity('');
    input.onkeydown = event => {
      if (event.key==='Enter') { event.preventDefault(); openPicked(controls.querySelector('.run')); }
      if (event.key==='Escape') { event.preventDefault(); $('galSearch').focus(); }
    };
    return;
  }
  const guided = e => Array.isArray(e.opening?.chapters) && e.opening.chapters.length;
  // Each recording can have its own tracking shot for the same chapters.
  const menu = e => JSON.stringify(e.opening, (key,v) => key === 'field' ? undefined : v);
  // Keep both one-click buttons for a simple pair with matching chapters.
  const choose = variants || runs.length > 2 || runs.length === 2 && entries.some(guided) &&
    menu(entries[0]) !== menu(entries[1]);
  const seed = document.createElement('select');
  seed.setAttribute('aria-label','Choose a recording');
  seed.id = 'previewSeed';
  if (choose) {
    for (const i of runs) seed.add(new Option((variants ? defence(GAL.entries[i])+' · ' : '')+'Seed '+GAL.entries[i].seed,i));
    if (runs.includes(GAL.cur)) seed.value = GAL.cur;
  }
  const chapter = document.createElement('select');
  chapter.setAttribute('aria-label','Starting moment');
  chapter.id = 'previewChapter';
  function update() {
    const selected = choose ? [+seed.value] : runs;
    const first = GAL.entries[selected[0]];
    if (choose) el.querySelector('.watchFor').textContent = first.look_for || blurbOf(first);
    chapter.replaceChildren();
    if (guided(first)) {
      const opening = first.opening;
      chapter.add(new Option((opening.label || 'Opening')+' · '+fmtTick(opening.time_s),''));
      chapter.add(new Option('Beginning · 0:00',-1));
      opening.chapters.forEach((cue,i)=>{
        if (cue && Number.isFinite(cue.time_s) && cue.time_s >= 0 && cue.time_s < first.duration_s) {
          chapter.add(new Option((cue.label || 'Moment')+' · '+fmtTick(cue.time_s),i));
        }
      });
    }
    const buttons = selected.map(i=>{
      const r = GAL.entries[i];
      const label = choose ? 'Open' : runs.length > 1 ? 'Play seed '+esc(r.seed) : 'Play replay';
      const b = document.createElement('button');
      b.className = 'run';
      b.dataset.i = i;
      b.innerHTML = `<span aria-hidden="true">▶</span> ${label}${r.duration_s ? ' <small>'+fmtT(r.duration_s)+'</small>' : ''}`;
      return b;
    });
    if (choose && seed.parentNode !== controls) controls.append(seed);
    // Retain the native seed control and its keyboard focus on a change.
    for (const b of controls.querySelectorAll('.run')) b.remove();
    if (chapter.options.length) controls.append(chapter);
    else chapter.remove();
    controls.append(...buttons);
  }
  seed.onchange = update;
  update();
}
function openPicked(button) {
  const input = $('customSeed');
  const seed = readSeed(input?.value.trim());
  if (seed === null) {
    input.setCustomValidity('Use a whole number from 0 through 9007199254740991 or leave blank for a random seed.');
    input.reportValidity();
    return;
  }
  const choice = $('previewChapter')?.value;
  const chapter = choice ? Number(choice) : undefined;
  openReplay(GAL.entries[+button.dataset.i].src, {history:'push', chapter, seed,
    habituation:!!$('adaptiveHearing')?.checked, attention:!!$('sharedAttention')?.checked});
}
function renderPeek() {
  document.querySelectorAll('#galList .row').forEach(r=>r.classList.toggle('pk', +r.dataset.i === GAL.peek));
  highlight();
  const e = GAL.entries[GAL.peek], el = $('galPeek');
  if (!e) { el.replaceChildren(); return; }
  const runs = runsOf(GAL.peek);
  const meta = [e.live ? 'Live simulation' : 'Recorded simulation',
    e.held_out > 0 ? 'Held-out case' : '', e.status === 'wip' ? 'Work in progress' : ''].filter(Boolean);
  const details = e.look_for || blurbOf(e);
  const capped = e.stop?.at_limit && e.stop.limit_s < e.stop.gallery_s;
  const length = capped ? `<span class="excerpt">Opening ${fmtT(e.stop.limit_s)} of a ${fmtT(e.stop.gallery_s)} scenario</span>` : '';
  el.innerHTML = `<button class="back" aria-label="Back to scenarios">← Scenarios</button>
    <div class="kick">${esc(meta.join(' · '))}</div>
    <h2>${esc(e.cat.title)}${e.variant ? ' · ' + esc(e.variant) : ''}</h2>
    <div class="pl">${esc(e.site ? e.site.label+' · '+e.site.region : e.cat.place)} ${length}</div>
    <p class="watchFor" aria-live="polite">${esc(details)}</p>
    <div class="runs"></div>
    ${e.sim?.pending ? `<label class="hearingTrial" title="Repeated distant gunfire can draw less attention. It still masks other sounds.">
      <input id="adaptiveHearing" type="checkbox"> Experiment with habituation to distant gunfire</label>
    <label class="hearingTrial" title="Watching a sector, receiving a message or changing tasks can make distant gunfire harder to place.">
      <input id="sharedAttention" type="checkbox"> Share attention across senses and tasks</label>` : ''}
    ${e.sim?.pending ? `<p class="simNote">Runs locally for up to ${fmtT(e.duration_s)} of simulated time. Use the same seed to repeat a run.</p>` : ''}
    ${hasBackground(e.scenario) ? '<button class="readBackground">Historical background · Map &amp; sources</button>' : ''}
    ${e.sim?.pending ? '' : `<details><summary>Run details and results</summary>
      ${e.look_for ? '<p>'+esc(blurbOf(e))+'</p>' : ''}
      ${runs.map(i=>{
        const r=GAL.entries[i], id=r.pack?.id, limit=r.stop?.limit_s;
        const source = [r.build && 'Build ' + r.build, id && 'Pack ' + id, r.pack?.hash].filter(Boolean).join(' · ');
        return `<p><strong>Seed ${esc(r.seed ?? '–')}</strong> · ${esc(outcomeOf(r,r.cat.sec)[0])}${limit ? ' · limit '+fmtT(limit) : ''}<br>
          ${(r.sides||[]).map(s=>esc(s.name)+' · '+esc(s.strength || 0)+' people').join('<br>')}
          <br><code>${esc(source)}</code></p>`;
      }).join('')}</details>`}`;
  runPicker(el,runs);
  el.scrollTop = 0;
  el.querySelector('details')?.addEventListener('toggle', event => {
    if (event.target.open) event.target.scrollIntoView({block:'nearest'});
  });
}
function closeDetails() {
  $('gallery').classList.remove('showDetails');
  $('galList').querySelector('.row.pk .info')?.focus({preventScroll:true});
}
function peekAt(i) { if (i !== undefined && i >= 0 && i !== GAL.peek) { GAL.peek = i; renderPeek(); } }
// Keys while the browser is open: ↑↓ move the peek through the list, Enter opens its first run.
function galKey(k) {
  if (!GAL.open || !GAL.cards.length) return false;
  if (k === 'escape' && $('gallery').classList.contains('showDetails')) { closeDetails(); return true; }
  if (k === 'arrowdown' || k === 'arrowup') { const p = GAL.cards.indexOf(GAL.peek); peekAt(GAL.cards[Math.max(0, Math.min(GAL.cards.length - 1, p + (k === 'arrowdown' ? 1 : -1)))]); $('galList').querySelector('.row.pk')?.scrollIntoView({ block: 'nearest' }); return true; }
  if (k === 'enter' && GAL.peek >= 0) { openPicked($('galPeek').querySelector('.run')); return true; }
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
  if (e && hasBackground(e.scenario)) {
    const variant=document.createElement('span');
    variant.className='variant';
    variant.textContent=' · '+defence(e);
    $('title').append(variant);
  }
  if (!GAL.open) document.title = name + ' · Vera Bella';
  $('place').textContent = e?.cat.place ?? M.meta.subtitle ?? c?.subtitle ?? '';
  $('place').style.display = $('place').textContent ? '' : 'none';
  if (e) $('sub').textContent = blurbOf(e);
  GAL.setKicker?.(e?.status ?? M.meta.status);
  const runs = e ? runsOf(GAL.cur) : [], k = runs.indexOf(GAL.cur), seed = M.meta.seed;
  const nav = $('runnav');
  const controls = courseControls(e);
  nav.classList.toggle('grounds', !!controls);
  $('background').hidden = !hasBackground(M.scenario);
  $('newRun').hidden = !e?.sim?.pending || !M.session;
  if (e?.sim?.pending) {
    nav.innerHTML = '<button data-repeat="true">Restart seed '+esc(seed)+'</button>';
    nav.title = 'Start from the same inputs and seed';
    nav.innerHTML += experimentControls();
    const other = runs.find(i => e.scenario !== GAL.entries[i].scenario);
    if (other != null) nav.innerHTML += '<button data-defence="'+other+'" title="Run with the same seed">'+defence(GAL.entries[other])+'</button>';
  } else if (controls) {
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
    $('galList').innerHTML = '<div class="empty">Use Open file or drop a recording here.</div>';
  }
  if (!on && document.body.classList.contains('library')) {
    if (!M) return;
    const current = GAL.entries[GAL.cur];
    if (current && location.protocol !== 'file:') {
      const url = new URL(location.href);
      if (current.sim?.pending) history.pushState(null,'',runURL(url,{...current,options:M.meta.options,extended:M.watch?.extended},M.meta.seed));
      else { url.searchParams.set('replay', current.src); history.pushState(null,'',url); }
    }
    document.body.classList.remove('library');
  }
  if (!on) {
    $('galClose').hidden = false;
    $('galClose').textContent = '✕';
    $('galClose').title = 'Close (G or Esc)';
  }
  $('galClose').setAttribute('aria-label', on && document.body.classList.contains('library') ? $('galClose').textContent : 'Close gallery');
  $('gallery').classList.remove('showDetails');
  document.title = on ? (GAL.simulator ? 'Vera Bella · Scenarios' : 'Vera Bella · Replay library') : $('title').textContent + ' · Vera Bella';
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
  const r = runsOf(GAL.cur), n = r.length; if (n < 2 || GAL.entries[GAL.cur]?.sim?.pending) return;
  openReplay(GAL.entries[r[(r.indexOf(GAL.cur) + d + n) % n]].src, { history: 'push' });
}
$('galList').onclick = e => {
  if (e.target.closest('.showAll')) {
    $('galTabs').querySelector('[data-tab=all]').click();
    $('galReset').click();
    return;
  }
  const d = e.target.closest('button[data-i]'), r = e.target.closest('.row');
  if (e.target.closest('.many')) {
    peekAt(+r.dataset.i);
    if (!$('galPeek').offsetWidth) $('gallery').classList.add('showDetails');
    ($('previewVariant') || $('previewSeed'))?.focus();
    return;
  }
  if (e.target.closest('.info')) {
    peekAt(+r.dataset.i);
    $('gallery').classList.add('showDetails');
    $('galPeek').querySelector('.back').focus();
    return;
  }
  const i = d ? +d.dataset.i : r ? +r.dataset.i : NaN; if (Number.isNaN(i)) return;
  openReplay(GAL.entries[i].src, { history: 'push' });
};
$('galList').onfocusin = e => { const r = e.target.closest('.row'); if (r) peekAt(+r.dataset.i); };
let hover;
$('galList').onpointerover = e => {
  if (e.pointerType === 'touch' || document.activeElement === $('customSeed')) return;
  clearTimeout(hover);
  const r = e.target.closest('.row');
  if (r) hover = setTimeout(() => { if (r.isConnected && r.matches(':hover')) peekAt(+r.dataset.i); }, 90);
};
$('galPeek').onclick = e => {
  if (e.target.closest('.back')) return closeDetails();
  if (e.target.closest('.readBackground')) return GAL.showBackground();
  const b = e.target.closest('.run');
  if (b) openPicked(b);
};
function chooseCategory(shelf) {
  GAL.area = GAL.year = null;
  GAL.shelf = shelf;
  preferences.setItem(GAL.filterKey + '.tab', shelf);
  renderGallery();
}
$('galCategory').onchange = e => chooseCategory(e.target.value);
$('galTabs').onclick = e => {
  const b = e.target.closest('button');
  if (b) chooseCategory(b.dataset.tab);
};
$('galEras').onchange = e => { GAL.area = GAL.year = null; GAL.era = e.target.value; preferences.setItem(GAL.filterKey + '.era', GAL.era); renderGallery(); };
$('galEras').onkeydown = e => { if (e.key === 'Escape') toggleGallery(false); };
$('galReset').onclick = () => {
  ruler.fit();
  GAL.year = GAL.area = null;
  GAL.q = $('galSearch').value = '';
  GAL.era = 'all';
  preferences.removeItem(GAL.filterKey + '.era');
  renderGallery();
};
$('galScale').onclick = () => {
  const continuous = $('atlas').classList.toggle('continuous');
  $('galScale').setAttribute('aria-pressed', continuous);
  $('galScale').textContent = continuous ? 'List' : 'Scale';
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
$('background').onclick = () => GAL.showBackground();
$('newRun').onclick = () => {
  const entry = GAL.entries[GAL.cur];
  if (entry?.sim?.pending) openReplay(entry.src,{history:'push',extend:M?.watch?.extended});
};
// Belief hides the general briefing. Offer these comparisons in the
// observer's own controls as well, without showing scenario information.
export function experimentControls() {
  if (!M?.session || !GAL.entries[GAL.cur]?.sim?.pending) return '';
  function button(name,variant,enabled,label) {
    const title='Rerun this seed '+(enabled ? 'without ' : 'with ')+label.toLowerCase()+' and pause here';
    return '<button data-'+name+'="'+(enabled ? 'default' : variant)+'" aria-pressed="'+enabled+'" title="'+title+'">'+label+'</button>';
  }
  return button('hearing','adaptive',hasHabituation(M.meta.options),'Habituation')+
    button('attention','shared',hasSharedAttention(M.meta.options),'Shared attention');
}
export function compareExperiment(button) {
  const entry = GAL.entries[GAL.cur];
  if (M?.session && entry?.sim?.pending) openReplay(entry.src, {
    history:'push', seed:M.meta.seed, extend:M.watch?.extended, keepView:true,
    habituation:button.dataset.hearing ? button.dataset.hearing==='adaptive' : undefined,
    attention:button.dataset.attention ? button.dataset.attention==='shared' : undefined
  });
}
$('runnav').onclick = e => {
  const b = e.target.closest('button'); if (!b) return;
  if (b.dataset.repeat) {
    openReplay(GAL.entries[GAL.cur].src, {history:'push',seed:M.meta.seed,extend:M.watch?.extended});
  } else if (b.dataset.hearing || b.dataset.attention) {
    compareExperiment(b);
  } else if (b.dataset.defence !== undefined) {
    openReplay(GAL.entries[+b.dataset.defence].src, {history:'push', seed:M.meta.seed, extend:M.watch?.extended});
  } else if (b.dataset.entry !== undefined) {
    const i = +b.dataset.entry;
    if (i !== GAL.cur) openReplay(GAL.entries[i].src, { history: 'push' });
  } else stepRun(+b.dataset.run); };

export { GAL, describeCurrent, galKey, renderGallery, setupGallery, stepRun, stepScenario, toggleGallery };
