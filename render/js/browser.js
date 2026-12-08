// Replay browser: the gallery manifest's replays by section, era filter, search, prev/next.
import { CAT, ERA_INFO, KIND_SEC, SECTIONS } from './catalogue.js';
import { manifestBiome } from './state.js';
import { fmtT } from './math.js';
import { $, esc } from './ui.js';
import { openReplay } from './loading.js';

// Reads a gallery manifest written by `rb gallery` (render/SCHEMA.md, "Gallery manifest"):
// ?gallery=URL, default gallery/index.json next to this page. Without one the browser stays
// hidden and the viewer works on a single replay (?replay=, Open…, drop) as before.
const GAL = { entries: [], cur: -1, open: false, era: localStorage.getItem('rb.gal.era') || 'all', q: '', shut: new Set(JSON.parse(localStorage.getItem('rb.gal.shut') || '[]')), order: [] };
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
  for (const e of GAL.entries) { e.cat = catOf(e); e.era = eraOf(e); e.hay = [e.scenario, e.cat.title, e.cat.place, e.description, e.variant, ERA_INFO[e.era]?.long, e.era, outcomeOf(e, e.cat.sec)[0], ...(e.sides || []).map(x => x.name)].join(' ').toLowerCase(); }
  $('helpGal').style.display = '';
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
  const down = (e.sides || []).filter(s => s.strength > 0).map(s => `${s.name} ${s.incapacitated}/${s.strength}`).join(' · ');
  return `${down} down${e.duration_s !== undefined ? ` · ${fmtT(e.duration_s)}` : ''}${e.flags?.length ? '\n' + e.flags.join(' ') : ''}`;
}
function renderGallery() {
  if (!GAL.entries.length) return;
  document.querySelectorAll('#galEras button').forEach(b => b.classList.toggle('on', b.dataset.era === GAL.era));
  const q = GAL.q.trim().toLowerCase().split(/\s+/).filter(Boolean);
  const shown = GAL.entries.map((e, i) => [e, i]).filter(([e]) => (GAL.era === 'all' || e.era === GAL.era) && q.every(w => e.hay.includes(w)));
  GAL.order = [];
  let html = '';
  for (const [sec, label, blurb] of SECTIONS) {
    const inSec = shown.filter(([e]) => e.cat.sec === sec);
    if (!inSec.length) continue;
    // one card per scenario (and variant); runs (seeds) as chips; keep first-seen order, eras chronological
    const cards = new Map();
    for (const [e, i] of inSec.sort(([a], [b]) => (ERA_INFO[a.era]?.year ?? 9999) - (ERA_INFO[b.era]?.year ?? 9999))) {
      const key = e.scenario + '|' + (e.variant || '');
      if (!cards.has(key)) cards.set(key, { e, runs: [] });
      cards.get(key).runs.push([e, i]);
    }
    const scen = new Set(inSec.map(([e]) => e.scenario)).size, shut = GAL.shut.has(sec) && !q.length;
    html += `<div class="sec${shut ? ' shut' : ''}" data-sec="${sec}" title="${escA(blurb)}">${esc(label)}<span class="n">${scen} scenario${scen > 1 ? 's' : ''} · ${inSec.length} replay${inSec.length > 1 ? 's' : ''}</span><span class="tw">${shut ? '▸' : '▾'}</span></div><div class="secbody">`;
    let sub = null;
    const list = [...cards.values()];
    const subs = [...new Set(list.map(c => c.e.cat.sub))];
    for (const sb of subs) for (const c of list.filter(c => c.e.cat.sub === sb)) {
      const { e, runs } = c;
      if (sb && sb !== sub) { html += `<div class="sub">${esc(sb)}</div>`; } sub = sb;
      const cur = runs.some(([, i]) => i === GAL.cur), era = ERA_INFO[e.era];
      html += `<div class="card${cur ? ' cur' : ''}"><div class="l1"><span class="nm">${esc(e.cat.title)}${e.variant ? ` <span style="font-weight:400;color:var(--dim);font-size:11.5px">· ${esc(e.variant)}</span>` : ''}</span><span class="era">${esc(era ? era.label : e.era)}</span></div>` +
        (e.cat.place ? `<div class="pl">${esc(e.cat.place)}</div>` : '') +
        `<div class="ds" title="${escA(e.description || '')}">${esc(blurbOf(e))}</div><div class="runs">` +
        runs.map(([r, i]) => { GAL.order.push(i); const [oc, cls] = outcomeOf(r, sec); return `<span class="run${i === GAL.cur ? ' cur' : ''}" data-i="${i}" title="${escA(runLabel(r))}"><span class="dot ${cls}"></span><b>Seed ${esc(String(r.seed ?? '?'))}</b> ${esc(oc)}${r.duration_s !== undefined ? ` · ${fmtT(r.duration_s)}` : ''}</span>`; }).join('') +
        `</div></div>`;
    }
    html += `</div>`;
  }
  $('galList').innerHTML = html || `<div class="empty">No replays match${GAL.q ? ` “${esc(GAL.q)}”` : ''}${GAL.era !== 'all' ? ` in ${esc(ERA_INFO[GAL.era]?.label || GAL.era)}` : ''}.</div>`;
  const pos = GAL.order.indexOf(GAL.cur);
  $('galTitle').textContent = `Replays · ${pos >= 0 ? `${pos + 1} of ${GAL.order.length}` : GAL.order.length === GAL.entries.length ? GAL.entries.length : `${GAL.order.length} of ${GAL.entries.length}`}`;
  if (GAL.open) $('galList').querySelector('.run.cur')?.scrollIntoView({ block: 'nearest' });
}
function toggleGallery(on = !GAL.open) {
  if (!GAL.entries.length) { // no manifest: open the panel anyway and say why
    $('galTitle').textContent = 'Replays';
    $('galList').innerHTML = `<div class="empty">${esc(GAL.err || 'No replay list loaded.')} Use Open… to load a replay file.</div>`;
  }
  GAL.open = on; $('gallery').classList.toggle('open', on); $('gal').classList.toggle('on', on);
  if (on) $('galList').querySelector('.run.cur')?.scrollIntoView({ block: 'nearest' });
}
function stepReplay(d) { // [ and ] walk the list as shown (current filter and order)
  const o = GAL.order.length ? GAL.order : GAL.entries.map((_, i) => i), n = o.length; if (!n) return;
  const p = o.indexOf(GAL.cur), j = p < 0 ? (d > 0 ? 0 : n - 1) : (p + d + n) % n;
  openReplay(GAL.entries[o[j]].src, { history: 'push' });
}
$('galList').onclick = e => {
  const h = e.target.closest('.sec');
  if (h) { const k = h.dataset.sec; GAL.shut.has(k) ? GAL.shut.delete(k) : GAL.shut.add(k); localStorage.setItem('rb.gal.shut', JSON.stringify([...GAL.shut])); renderGallery(); return; }
  const r = e.target.closest('.run') || e.target.closest('.card')?.querySelector('.run');
  if (!r) return; toggleGallery(false); openReplay(GAL.entries[+r.dataset.i].src, { history: 'push' });
};
$('galEras').onclick = e => { const b = e.target.closest('button'); if (!b) return; GAL.era = b.dataset.era; localStorage.setItem('rb.gal.era', GAL.era); renderGallery(); };
$('galSearch').oninput = e => { GAL.q = e.target.value; renderGallery(); };
$('galSearch').onkeydown = e => { if (e.key === 'Escape') { if (e.target.value) { e.target.value = ''; GAL.q = ''; renderGallery(); } else toggleGallery(false); e.stopPropagation(); } else if (e.key === 'Enter') { const i = GAL.order[0]; if (i !== undefined) { toggleGallery(false); openReplay(GAL.entries[i].src, { history: 'push' }); } } };
$('gal').onclick = () => toggleGallery(); $('galClose').onclick = () => toggleGallery(false);
$('galPrev').onclick = () => stepReplay(-1); $('galNext').onclick = () => stepReplay(1);

export { GAL, renderGallery, setupGallery, stepReplay, toggleGallery };
