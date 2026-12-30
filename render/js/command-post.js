// The duty book is a spectator tool. A choice branches the live run at
// the handover using its seed. No commands are posted to a saved replay.
import { M, Selection, set, playing, tNow } from './state.js';
import { cam, focalLength } from './camera.js';
import { BV } from './beliefs.js';
import { GAL } from './browser.js';

import { clamp, fmtT, fmtTick } from './math.js';
import { dutyAt, dutyWindowReady } from './relief.js';
import { behindPanel } from './field-markers.js';

const $=id=>document.getElementById(id);
const panel=$('duty');
let leaveClose, togglePlay, setInspectTab;
export function setupDuty(controls) {
  // Drop the previous session and its controls before the first frame
  // of a new run. A suspended animation loop may draw much later.
  owner=last=null;
  panel.hidden=true;
  panel.replaceChildren();
  ({leaveClose, togglePlay, setInspectTab}=controls);
}
const escape=s=>String(s).replace(/[&<>]/g,m=>({'&':'&amp;','<':'&lt;','>':'&gt;'})[m]);
const priority=['left','right'];
function choice(r,policy) {
  if (policy==='auto') return 'Oldest first';
  if (policy==='wait') return 'Wait '+r.wait_s+'s';
  return escape(r.names[priority.indexOf(policy)])+' first';
}
const postNames={request:'Runner sent',request_lost:'Runner lost',accepted:'In the book',empty:'Out of rounds',
  assigned:'Assigned',loaded:'In transit',delivered:'Delivered',resumed:'Firing again',refused:'Refused',
  interrupted:'Interrupted',returned:'Load returned'};
const compact=matchMedia('(max-width:760px), (max-height:540px)');
let owner, tab, folded, last, busy=false, keepScout=false;

export function frameDuty() {
  // The two forward posts and HQ define the working area. Ground outside
  // the exercise and the opposition's locations play no part in this fit.
  const positions=[...M.relief.roles.keys()].filter(i=>Number.isFinite(M.X[i]+M.Y[i]));
  if (!positions.length) return;
  const x=positions.map(i=>M.X[i]), y=positions.map(i=>M.Y[i]);
  const left=Math.min(...x),right=Math.max(...x),bottom=Math.min(...y),top=Math.max(...y);
  const side=compact.matches ? 0 : 274;
  const width=Math.max(cam.W*.78,cam.W-side-120);
  const height=Math.max(cam.H*.4,cam.H-(compact.matches ? 335 : 260));
  const fit=Math.min(width/(right-left+18),height/(top-bottom+24));
  cam.tilt=1.28;
  cam.yaw=cam.yawTarget=0;
  cam.rot=-cam.yaw0*2/Math.PI;
  cam.zoom=cam.zoomT=clamp(fit,cam.minZoom,cam.maxZoom);
  cam.tx=(left+right)/2-side*.33/cam.zoom;
  cam.ty=(bottom+top)/2;
  if (cam.field) cam.ty-=.03*focalLength()/cam.zoom;
}

function find(id) {
  if (!M.relief?.roles.has(id)) return;
  leaveClose(false);
  cam.anchor=cam.shot=cam.approach=null;
  Selection.id=cam.follow=id;
  Selection.veh=cam.followVeh=-1;
  setInspectTab('state');
  if (compact.matches) folded=true;
}

function seek(t) {
  if (playing) togglePlay();
  M.watch?.setAction(false);
  set({tNow:clamp(t,0,M.duration)});
}

function atDecision(r) {
  return !playing && tNow>=r.decision_s-.15 && tNow<r.decision_s;
}

async function choose(policy) {
  const entry=GAL.entries[GAL.cur];
  if (!M.session || !entry?.sim?.pending || busy) return;
  const scene=M.scenario, seed=M.meta.seed;
  const checkpoint=Math.max(0,M.relief.decision_s-.1);
  seek(checkpoint);
  if (policy!==M.relief.policy || keepScout!==!!M.relief.keep_scout) {
    busy=true;
    last=null;
    updateDuty();
    try {
      if (!await GAL.openReplay(entry.src,{history:'push',keepView:true,seed,
        extend:M.watch?.extended,dispatch:policy,keepScout})) return;
    } finally {
      busy=false;
      last=null;
      updateDuty();
    }
  }
  if (M?.scenario===scene && M.meta.seed===seed && !BV.on && !GAL.open) {
    tab='watch';
    if (compact.matches) folded=true;
    if (!playing) togglePlay();
  }
}

function place(role,id,unit) {
  const n=role==='Post leader' || role==='Post runner';
  return `<button data-person="${id}" class="watchRole" aria-pressed="${Selection.id===id}">
    <span>${escape(role)}</span><small>${n ? escape(unit) : 'No. '+id}</small></button>`;
}

function logLine(r,e) {
  const name=r.roles.get(e.id)?.role || 'No. '+e.id;
  const who=(r.names[e.post] ? r.names[e.post]+' · ' : '')+name;
  return `<button class="watchEvent" data-time="${e.t}"><time>${fmtTick(e.t)}</time>
    <span><small>${escape(who)}</small>${escape(e.text)}</span></button>`;
}

function book(r,s,live,deciding) {
  const officer=r.roles.get(s.officer);
  const status=s.carrier, supply=status?.rounds || 0;
  const transit=supply+' to '+(r.names[status?.post] || 'post');
  const transfer=!status ? 'Available' : s.halted.has(s.bearer) ? 'Taking cover' : ({
    assigned:'Collecting '+supply, loaded:transit, relay:transit, takeover:transit,
    delivered:'Returning with receipt',interrupted:'Interrupted',
    receipt:'Handing in receipt',returned:'Unloading'
  })[status.kind] || 'On duty';
  const escort=({assigned:'On escort duty', unavailable:'Unavailable', released:'Released to reserve',
    rejoined:'With reserve', reserve:'Kept with squad',
    carrying:s.bearer===s.escort ? 'Took over' : 'Returning', returning:'Returning to stores'})[s.escortState];
  const reserve=s.reserve ? (s.reserve.kind==='joined'?'At ':'Sent to ')+r.names[s.reserve.post]+' post' : 'Standing by';
  const row=(key,value,id)=>`<div><dt>${key}</dt><dd>${r.roles.has(id) ?
    `<button class="watchFollow" data-person="${id}" title="Follow ${escape(r.roles.get(id).role).replace(/"/g,'&quot;')}">${escape(value)} ↗</button>` : escape(value)}</dd></div>`;
  let action='';
  if (deciding) {
    const pick=p=>`<button data-policy="${p}" ${priority.includes(p) && !s.queue.some(e=>priority[e.post]===p) ? 'disabled' : ''}>${choice(r,p)}</button>`;
    const scout=r.keep_scout===undefined ? '' : `<fieldset class="watchScout">
      <legend>Reserve scout</legend>
      <div><button data-scout="escort" aria-pressed="${!keepScout}">Escort load</button>
        <button data-scout="reserve" aria-pressed="${keepScout}">Stay with squad</button></div>
    </fieldset>`;
    action=scout+`<div class="dispatch"><h3>Who gets the first load?</h3>
      <p>${s.queue.length} in the book · Up to ${r.load} rounds</p>
      <div>${pick('left')}${pick('right')}${pick('wait')}${pick('auto')}</div></div>`;
  } else if (live) {
    const label=tNow<r.decision_s ? 'Take the watch' : 'Revisit decision';
    action=`<button class="watchDecision" data-decide>${label}<span>${fmtT(r.decision_s)} ↗</span></button>`;
  }
  const request=(p,i)=>`<div><small>${escape(r.names[i])} post</small><strong>${postNames[p.state?.kind] || 'On watch'}</strong></div>`;
  const recent=s.journal.at(-1);
  return `<div class="dutyPosts">${s.posts.map(request).join('')}</div>
    <dl>${row('Watch',officer?.role || 'Awaiting orders')}${row('In stores',s.stock+' rounds')}
    ${row(s.bearer!=null && s.bearer===s.escort ? 'Escort' : 'Carrier',transfer,s.bearer)}
    ${escort && s.bearer!==s.escort ? row(s.escortState==='reserve' ? 'Scout' : 'Escort',s.halted.has(s.escort) ? 'Taking cover' : escort,s.escort) : ''}
    ${row('Reserve',reserve)}
    ${s.aid ? row('Aid party',s.aid.text) : ''}
    ${deciding && !s.delivered ? '' : row('Delivered',s.delivered+' · '+s.confirmed+' confirmed')}</dl>
    ${action}
    ${!deciding && recent ? logLine(r,recent) : ''}`;
}

export function updateDuty() {
  if (!M?.relief || BV.on) {
    panel.hidden=true;
    return;
  }
  panel.hidden=false;
  if (!dutyWindowReady(M,tNow)) {
    if (last!=='waiting') {
      last='waiting';
      panel.classList.remove('deciding');
      panel.classList.add('folded');
      panel.innerHTML='<div class="watchHeader" role="status">Updating duty book…</div>';
    }
    return;
  }
  const r=M.relief, key=M.session || M;
  const live=!!M.session && !!GAL.entries[GAL.cur]?.sim?.pending;
  const deciding=live && atDecision(r);
  if (owner!==key) {
    owner=key;
    tab='watch';
    folded=compact.matches && !deciding;
    keepScout=!!r.keep_scout;
    last=null;
  }
  if (!deciding) keepScout=!!r.keep_scout;
  const watch=dutyAt(r,tNow);
  const token=[watch.journal.length,tab,folded,busy,deciding,live,Selection.id,
    tNow>=r.decision_s,r.policy,keepScout,innerWidth,innerHeight].join('|');
  if (last===token) return;
  last=token;
  panel.classList.toggle('folded',folded);
  panel.classList.toggle('deciding',deciding && tab==='watch');
  const old=panel.querySelector('.watchBody')?.scrollTop || 0;
  const tabs=[['watch','Watch'],['roles','People'],['log','Log']];
  const body=tab==='watch' ? book(r,watch,live,deciding) : tab==='roles' ?
    [...r.roles.values()].map(a=>place(a.role,a.id,a.unit)).join('') :
    watch.journal.reverse().map(e=>logLine(r,e)).join('');
  const title=busy ? 'Applying choice…' : folded && deciding ? 'Choose first load' : 'Battalion duty';
  const active=panel.contains(document.activeElement) ? document.activeElement.dataset : null;
  panel.innerHTML=`<button class="watchHeader" data-expand aria-expanded="${!folded}">
    <span>${title}</span><small>${choice(r,r.policy)}</small><b>${folded ? '+' : '−'}</b></button>
    ${folded ? '' : `<div class="watchTabs">${tabs.map(([name,label])=>
      `<button data-watchtab="${name}" aria-pressed="${tab===name}">${label}</button>`).join('')}</div>
      <div class="watchBody">${body}</div>`}`;
  const contents=panel.querySelector('.watchBody');
  if (contents && tab!=='watch') contents.scrollTop=old;
  if (busy) for (const b of panel.querySelectorAll('button')) b.disabled=true;
  if (active) for (const button of panel.querySelectorAll('button')) {
    if (Object.keys(active).some(k=>button.dataset[k]===active[k])) {
      button.focus({preventScroll:true});
      break;
    }
  }
}

panel.onclick=e=>{
  const b=e.target.closest('button');
  if (!b || !M?.relief || BV.on || busy) return;
  const d=b.dataset;
  // A timeline seek can precede the next draw. Allow a redirect to the
  // decision, but never commit from the previous window's controls.
  if (!('decide' in d) && !dutyWindowReady(M,tNow)) return updateDuty();
  if ((d.scout || d.policy) && !atDecision(M.relief)) return updateDuty();
  if ('expand' in d) folded=!folded;
  if (d.watchtab) tab=d.watchtab;
  if (d.person) find(+d.person);
  if (d.time) seek(+d.time);
  if ('decide' in d) {
    seek(M.relief.decision_s-.1);
    if (compact.matches) {
      leaveClose(false);
      cam.follow=cam.followVeh=Selection.id=Selection.veh=-1;
    }
  }
  if (d.scout) keepScout=d.scout==='reserve';
  if (d.policy) return void choose(d.policy);
  updateDuty();
};

// Screen-space annotations attach only to people the renderer drew.
// Keep labels apart as the carrier passes the signals desk or a post.
export function markDuty(ctx) {
  if (!M.relief || !M.screen || BV.on || cam.close) return;
  const labels=[], watch=dutyAt(M.relief,tNow);
  ctx.save();
  ctx.font='600 11px system-ui';
  ctx.textAlign='left';
  ctx.textBaseline='middle';
  // Draw the person with the load first. At a handoff the two people
  // are within a few pixels and the earlier label would hide the new one.
  const people=[...M.relief.roles.values()];
  const first=people.findIndex(p=>p.id===watch.bearer);
  if (first>0) people.unshift(...people.splice(first,1));
  for (const {id,role,unit} of people) {
    const carrying=id===watch.bearer;
    const text=carrying ? role : role==='Post leader' ? unit :
      role==='Carrier' || role==='Reserve leader' || role==='Medic' ? role :
      id===watch.escort && watch.escortState==='assigned' ? 'Escort' : id===watch.officer ? 'Battalion HQ' : '';
    const x=M.screen[id*3], y=M.screen[id*3+1]-21;
    if (!text || !Number.isFinite(x+y) || y<18 || y>cam.H-42 || x<0 || x>cam.W) continue;
    const w=ctx.measureText(text).width+14;
    if (behindPanel(x,y,10) || behindPanel(x-w/2,y,10) || behindPanel(x+w/2,y,10)) continue;
    if (labels.some(b=>Math.abs(x-b.x)<(w+b.w)/2+5 && Math.abs(y-b.y)<25)) continue;
    labels.push({x,y,w});
    ctx.fillStyle='rgba(10,22,24,.82)';
    ctx.fillRect(x-w/2,y-10,w,19);
    ctx.fillStyle=carrying ? '#ffe3a2' : '#e9f2e4';
    ctx.fillText(text,x-w/2+7,y);
  }
  ctx.restore();
}
