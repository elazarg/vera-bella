import { M, Selection, set, tNow } from './state.js';
import { cam, centerGround } from './camera.js';
import { clamp, fmtTick, rgb } from './math.js';
import { personAt, personCategories, sampleAt } from './query.js';
import { SIDES } from './config.js';
import { vehiclePos, vehicleCategory } from './vehicles.js';
import { roster, vehicleRoster, filterRoster, personStates, vehicleStates } from './roster.js';
import { toggleMoments } from './moments.js';
import { setInspectTab } from './ui.js';

const $ = id => document.getElementById(id);
const pageSize = 60;
const state = $('personState');
const dialog = $('people'), search = $('personSearch'), side = $('personSide'), list = $('personList');
let rows, shown, page, frame, vehicles;
export function showPeople({sideId,category,showVehicles=Selection.veh >= 0 && Selection.id < 0}={}) {
  frame = sampleAt(M, tNow);
  const available = !!M.platforms?.length;
  $('rosterKinds').hidden = !available;
  selectRoster(available && showVehicles, sideId, category);
  // Opening a count on a phone should show the results immediately.
  // Focusing a text input there can put the keyboard over the entire list.
  const focusSearch = !category || !matchMedia('(pointer:coarse), (max-width:600px)').matches;
  search.autofocus = focusSearch;
  dialog.showModal();
  (focusSearch ? search : $('personClose')).focus();
}
function selectRoster(showVehicles, sideId, category) {
  vehicles = showVehicles;
  rows = vehicles ? vehicleRoster(M) : roster(M);
  // The modal pauses the replay clock. Compute these once, including
  // people outside the first page, then search the snapshot locally.
  const labels = vehicles ? vehicleStates : personStates;
  for (const row of rows) {
    row.states = [];
    if (vehicles) row.states.push(vehicleCategory(row.id,tNow));
    else personCategories(M,row.id,tNow,position(row.id),key=>row.states.push(key));
    const last = row.states.at(-1);
    row.condition = last === 'captive' ? 'Prisoner' : last === 'target' ? 'Practice target' : labels[last];
    if (row.states.includes('wounded') && row.states.length > 2) row.condition += ' · Wounded';
  }
  const sides = new Map(rows.map(p=>[p.sideId,p.side]));
  side.replaceChildren(new Option('All sides',''), ...[...sides].map(([id,name])=>new Option(name,id)));
  side.hidden = sides.size < 2;
  if (sideId !== undefined && sides.has(+sideId)) side.value = sideId;
  const available = new Set(rows.flatMap(p=>p.states));
  state.replaceChildren(new Option('All states',''), ...Object.entries(labels)
    .filter(([key])=>available.has(key)).map(([key,text])=>new Option(text,key)));
  if (available.has(category)) state.value = category;
  $('listPeople').setAttribute('aria-pressed',!vehicles);
  $('listVehicles').setAttribute('aria-pressed',vehicles);
  search.value = '';
  search.placeholder = vehicles ? 'Name, #ID or model' : 'Name, #ID, weapon or unit';
  search.setAttribute('aria-label',vehicles ? 'Search vehicles' : 'Search people');
  filter();
}
function position(id) {
  if (!vehicles) return personAt(M,id,...frame);
  const xy = vehiclePos(id,tNow);
  return {x:xy?.[0], y:xy?.[1]};
}
$('listPeople').onclick = () => { selectRoster(false); search.focus(); };
$('listVehicles').onclick = () => { selectRoster(true); search.focus(); };
function filter() {
  page = 0;
  shown = filterRoster(rows,search.value,side.value,state.value);
  render();
}
function span(cls,text) {
  const el = document.createElement('span');
  el.className = cls; el.textContent = text;
  return el;
}
function render() {
  const start = page * pageSize, end = Math.min(start+pageSize,shown.length);
  $('personCount').textContent = (shown.length ? (start+1)+'–'+end+' of '+shown.length : 'No matches') + ' · ' + fmtTick(tNow);
  $('personPrev').disabled = start === 0;
  $('personNext').disabled = end >= shown.length;
  $('personPages').hidden = shown.length <= pageSize;
  const items = document.createDocumentFragment();
  if (!shown.length) {
    const empty = span('noPeople','No matches at this time.');
    if (search.value || state.value || (!side.hidden && side.value)) {
      const reset = document.createElement('button');
      reset.textContent = 'Clear filters';
      reset.onclick = () => {
        search.value = side.value = state.value = '';
        filter();
        search.focus();
      };
      empty.append(' ',reset);
    }
    items.append(empty);
  }
  for (const p of shown.slice(start,end)) {
    const item = document.createElement('div'), main = document.createElement('button'), path = document.createElement('button');
    item.className = 'personRow'; item.dataset[vehicles ? 'vehicle' : 'person'] = p.id;
    item.classList.toggle('selected',(vehicles ? Selection.veh : Selection.id) === p.id);
    const st = position(p.id);
    const active = Number.isFinite(st.x) && Number.isFinite(st.y);
    const info = span('personText','');
    const details = [p.condition,p.side,p.unit,p.weapon].filter(Boolean);
    info.append(span('personName',p.name),span('personNote',details.join(' · ')));
    main.title = [p.name,...details].join(' · ');
    main.className = 'choosePerson';
    main.style.setProperty('--side-color',rgb(SIDES[p.sideId%SIDES.length].marker));
    main.append(span('personId','#'+p.id),info);
    path.textContent = 'Path';
    path.setAttribute('aria-label','Inspect path of '+p.name+' #'+p.id);
    path.disabled = !active;
    main.onclick = () => choose(p.id,'state');
    path.onclick = () => choose(p.id,'path');
    item.append(main,path);
    items.append(item);
  }
  list.replaceChildren(items);
  list.scrollTop = 0;
}
function choose(id,tab) {
  const st = position(id);
  set({playing:false});
  $('play').textContent = '▶ Play';
  Selection.hover = Selection.vhover = -1;
  Selection.id = cam.follow = vehicles ? -1 : id;
  Selection.veh = cam.followVeh = vehicles ? id : -1;
  cam.anchor = null;
  if (Number.isFinite(st.x) && Number.isFinite(st.y)) {
    centerGround(st.x,st.y);
    cam.zoom = cam.zoomT = clamp(Math.max(cam.zoom,12),cam.minZoom,cam.maxZoom);
  }
  setInspectTab(tab);
  toggleMoments(false);
  dialog.close();
  $('gl').focus({preventScroll:true});
}
$('personClose').onclick = () => dialog.close();
dialog.onclose = () => { rows = shown = frame = null; list.replaceChildren(); };
$('personPrev').onclick = () => { page--; render(); };
$('personNext').onclick = () => { page++; render(); };
side.onchange = state.onchange = search.oninput = filter;
dialog.addEventListener('keydown', e => {
  if (e.target === search && e.key === 'Enter') {
    e.preventDefault(); list.querySelector('.choosePerson')?.click(); return;
  }
  if (e.target instanceof HTMLSelectElement || !['ArrowUp','ArrowDown'].includes(e.key)) return;
  e.preventDefault();
  const item = e.target.closest('.personRow');
  if (e.key === 'ArrowDown') (item ? item.nextElementSibling : list.firstElementChild)?.querySelector('.choosePerson')?.focus();
  else if (item?.previousElementSibling) item.previousElementSibling.querySelector('.choosePerson').focus();
  else search.focus();
});
