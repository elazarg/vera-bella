'use strict';
const $ = id => document.getElementById(id);
const sites = ['Harbour','Bridge','Mill'], people = ['Ellis','Noor'];
const pad = n => String(n).padStart(2,'0');
function clock(t, exact=false) {
  if (t == null) return '—';
  const sec = Math.floor(t/10);
  return pad(8+Math.floor(sec/3600))+':'+pad(Math.floor(sec/60)%60)+
    (exact ? ':'+pad(sec%60)+'.'+t%10 : '');
}
const num = job => '#' + pad(job.id+1);
const label = job => num(job) + ' ' + sites[job.site];
const note = (at,line) => '<div class="note"><span class="time">'+clock(at,true)+'</span><span>'+line+'</span></div>';
const worker = new Worker(URL.createObjectURL(new Blob([$('worker').textContent],{type:'text/javascript'})));
let state, selected, paused=false, busy=false, timer, takeover=false, replay=null, error='';
const shapes = [
  '<path d="M32 61l5-28h12l5 28M34 32h18M37 31V21h12v10M33 21l10-7 10 7zM43 11v3M36 44l15-6m-16 16 17-6M39 61v-6h7v6M17 25l15 2m21 0 14-3M19 62q6-5 12 0t12 0 12 0 12 0M25 68q6-5 12 0t12 0 12 0"/>',
  '<path d="M14 39h58M15 45h56M18 34h50M21 35v-5m11 5v-6m11 6v-6m11 6v-6m11 6v-5M18 56q2-10 9-10t9 12m0 0q1-12 9-12t8 11m0 0q2-11 9-11t7 9M22 63q5-5 10 0t10 0 10 0 10 0M31 23l4 2 4-2m5-4 4 2 4-2"/>',
  '<path d="M24 64h38M31 64l5-28 7-8 7 8 5 28M40 63v-9h6v9M43 36l-15-16 5-4 11 18m-1 2 16-15 4 5-18 11m-2-1 15 16-5 4-11-18m1-2L27 51l-4-5 18-11"/><circle cx="43" cy="36" r="3" fill="currentColor"/>'
];
function stamp(site) {
  return '<span class="stamp"><svg viewBox="0 0 86 86" aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.8"><circle cx="43" cy="43" r="39" stroke-dasharray="1 3.1" stroke-width="3"/><circle cx="43" cy="43" r="34"/>'+shapes[site]+'</svg></span>';
}

function orders() {
  const pending=state.jobs.filter(j=>j.courier===null);
  const play=state.human && state.ready && !replay;
  if (!pending.some(j=>j.id===selected)) selected=pending[0]?.id;
  const bag=pending.find(j=>j.id===selected);
  $('count').textContent=pending.length;
  $('jobs').innerHTML=pending.map(j=>{
    const mins=Math.ceil((j.due-state.tick)/600);
    const source=j.bird===null?'Regular':'Bird '+j.bird;
    const due=mins>0 ? mins+' min left' : j.due<state.tick ? 'Overdue' : 'Due now';
    return '<button class="job site'+j.site+'" data-id="'+j.id+'" aria-pressed="'+(selected===j.id)+'" '+(play?'':'disabled')+'>'+
      stamp(j.site)+'<span class="place"><span class="id">'+num(j)+' · '+source+'</span><strong>'+sites[j.site]+'</strong>'+
      '<span class="muted">'+state.distances[j.site].toLocaleString('en-US')+' m · '+j.kg+' kg</span></span>'+
      '<span class="due '+(mins<15?'over':'')+'"><small>Sign by</small><strong>'+clock(j.due)+'</strong><span class="muted">'+due+'</span></span><i class="radio"></i></button>';
  }).join('') || '<p class="empty">The tray is empty. Waiting for more post.</p>';
  $('staff').innerHTML='<div class="selected">'+(play?'Send '+label(bag):'Courier register')+'</div>'+people.map((name,i)=>{
    const out=state.jobs.find(j=>j.courier===i && j.reported===null);
    const status=out?(out.ack===null?'Calling':'On round'):'Available';
    return '<div class="worker"><span class="avatar">'+name[0]+'</span><div class="who"><b>'+name+'</b><span class="status '+(out?'away':'')+'">'+status+'</span>'+
      (out?'<div>'+label(out)+' · '+clock(out.issued)+'</div>':'')+'</div>'+
      (!out && play?'<button data-send="'+i+'">Send '+num(bag)+' →</button>':'')+'</div>';
  }).join('');
  const log=[];
  for(const j of state.jobs) {
    log.push([j.opened,label(j)+(j.bird===null?' entered the tray':' transcribed from bird '+j.bird)]);
    const who=people[j.courier];
    if (j.issued!==null) log.push([j.issued,'Assigned '+label(j)+' to '+who]);
    if (j.ack!==null) log.push([j.ack,who+' acknowledged '+num(j)]);
    if (j.reported!==null) log.push([j.reported,who+' reported '+num(j)+' delivered']);
  }
  $('countBack').textContent=state.jobs.filter(j=>j.reported!==null).length+' reported back';
  const lines=log.sort((a,b)=>b[0]-a[0]).map(l=>note(...l)).join('');
  if (lines!==$('journal').innerHTML) $('journal').innerHTML=lines;
}

function closing() {
  const r=state.review;
  const stats=[[r.onTime+' / '+state.jobs.length,'Signed on time'],[r.late,'Signed late'],[r.unsigned,'Unsigned'],[r.unconfirmed,'Signed, no report']];
  const pending=state.jobs.filter(j=>r.legs[j.id].signed!==null && j.reported===null);
  const message=pending.length ? pending.map(j=>label(j)+' was signed at '+clock(r.legs[j.id].signed,true)+'.').join(' ')+' Still awaiting word at closing.' :
    'All signed bags were confirmed by closing.';
  $('review').innerHTML='<div class="balance">'+stats.map(([v,k])=>'<div><small>'+k+'</small><strong>'+v+'</strong></div>').join('')+
    '<button id="replay" style="background:var(--card)">Replay choices</button></div>'+
    '<div class="section"><h2>Closing ledger</h2><button id="save">Save shift ↓</button></div><p style="margin-bottom:13px">'+message+'</p>'+
    '<p class="muted">Times include seconds and tenths. Scroll across to compare the return with the spoken report.</p>'+
    '<div class="panel scroll"><table><thead><tr>'+['Bag','Courier','Due','Signed','Result','Assigned','Called','Pickup','Reply','At stop','Service','At office','Reported'].map(k=>'<th>'+k+'</th>').join('')+'</tr></thead><tbody>'+
    state.jobs.map(j=>{
      const l=r.legs[j.id],ok=l.signed!==null && l.signed<=j.due;
      return '<tr><td class="site site'+j.site+'">'+label(j)+'</td><td>'+(people[j.courier]||'—')+'</td><td>'+clock(j.due)+'</td><td>'+clock(l.signed,true)+'</td>'+
        '<td class="'+(ok?'ok':'over')+'">'+(ok?'On time':l.signed===null?'Unsigned':'Late')+'</td>'+
        [j.issued,l.called,l.pickup,j.ack,l.reached,l.started,l.returned,j.reported].map(t=>'<td>'+clock(t,true)+'</td>').join('')+'</tr>';
    }).join('')+'</tbody></table></div><div class="section"><h2>Staff at 16:00</h2><small>'+ (r.wait/10).toFixed(1)+' s in receiving queues</small></div>'+
    '<div class="panel">'+r.people.map((p,i)=>{
      const away=i && state.jobs.find(j=>j.courier===i-1 && r.legs[j.id].pickup!==null && r.legs[j.id].returned===null);
      return '<div class="round"><strong>'+(['Clerk',...people][i])+'</strong><span>'+(p.bag!==null?'With '+num(state.jobs[p.bag]):away?'Returning':'At office')+'</span><span>'+(p.m/1000).toFixed(2)+' km</span><span>'+Math.round(p.kJ)+' kJ</span><span>'+ (p.endurance*100).toFixed(1)+'% endurance used</span></div>';
    }).join('')+'</div><div class="section"><h2>Choices</h2><button id="again">Try this day again</button></div><div class="panel">'+
    parseTape(r.tape).map(([at,c])=>note(at,!c?'Wait five minutes':c===200?'Hand desk to AI':c===201?'Take back the desk':'Call '+people[(c-1)%2]+' for '+label(state.jobs[Math.floor((c-1)/2)]))).join('')+'</div>';
  $('again').onclick=()=>openDay(state.seed,state.policy);
  $('replay').onclick=()=>{
    replay={steps:parseTape(r.tape),expected:JSON.stringify(state)};
    openDay(state.seed,state.policy);
  };
  $('save').onclick=()=>{
    const a=document.createElement('a');
    a.href=URL.createObjectURL(new Blob([JSON.stringify(state,null,2)],{type:'application/json'}));
    a.download='field-post-'+state.seed+'.json'; a.click();setTimeout(()=>URL.revokeObjectURL(a.href),5000);
  };
}
function parseTape(tape) {return tape.split(',').map(item=>item.split(':').map(Number));}
function render() {
  $('notice').hidden=!error; $('notice').textContent=error;
  if (!state) return;
  const done=!!state.review, choice=state.human && state.ready && !replay;
  const relief=state.policy==='Oldest'?'Oldest bag first':'Earliest deadline first';
  $('work').hidden=done; $('review').hidden=!done;
  $('eyebrow').textContent='Day '+pad(state.seed)+' · '+(done?'After-action review':'Dispatch clerk');
  $('time').textContent=clock(state.tick,true);
  $('hand').style.width=(100*state.tick/state.close)+'%';
  $('mode').textContent=done?'Closed':replay?'Replay':choice?'Decision':paused?'Paused':state.human?'On duty':'Relief AI';
  $('version').textContent='Vera Bella · '+state.build+' · '+state.pack;
  $('brief').textContent=done?'The receiving registers are now open. Compare signatures with the reports you heard.':'Get each bag signed by its deadline. Couriers report back in person.';
  if (done) {closing();return}
  $('holder').textContent=replay?'Checking your recorded choices':state.human?'You have the desk':'Relief clerk · '+relief;
  $('hint').textContent=replay?'Replaying the same inputs through the simulation.':choice?'Choose a bag, then send an available courier. Time waits for you.':
    paused?'The clock is stopped. Step a second or resume.':state.human?'Running until your next decision.':'Your journal stays at the desk. Take over whenever you like.';
  $('hold').hidden=!choice; $('pace').hidden=choice || !!replay; $('step').hidden=!paused || choice || !!replay;
  $('change').hidden=!!replay;
  $('change').textContent=state.human?'Hand to AI':'Take the desk';
  $('pace').textContent=paused?'Resume':'Pause';
  orders();
}
function ask(message) {
  clearTimeout(timer);
  if (busy) throw Error('One clock request at a time');
  busy=true;worker.postMessage(message);
}
function run() {
  clearTimeout(timer);
  if (busy || !state || state.review || paused || document.querySelector('dialog[open]')) return;
  if (replay) {
    const next=replay.steps[0];
    if (next && next[0]===state.tick) {replay.steps.shift();ask({tick:state.tick,code:next[1]});return;}
    if ((next && next[0]<state.tick) || (state.ready && state.human)) return fail('Replay needs a different decision.');
    ask({run:Math.min(6000,(next?.[0]??state.close)-state.tick)});
  } else if (!state.human || !state.ready) ask({run:3000});
}
function choice(code) {
  if (busy || state.review || replay) return;
  paused=false; ask({tick:state.tick,code});
}
function openDay(seed,policy,wasm) {
  clearTimeout(timer);selected=undefined; paused=false; error='';takeover=false;
  $('review').hidden=$('work').hidden=true; $('notice').hidden=false; $('notice').textContent='Opening the office…';
  ask({seed,oldest:policy==='Oldest',wasm});
}
function fail(message) {
  busy=false;paused=true;replay=null;error=message;render();
}
worker.onerror=e=>fail(e.message || 'Could not start the local worker.');
worker.onmessage=({data})=>{
  busy=false;
  if(data.error)return fail(data.error);
  state=data.state;
  if(replay && state.review){
    error=JSON.stringify(state)===replay.expected?'Replay verified. All recorded outcomes and desk entries match.':'Replay mismatch. Save the ledger for inspection.';
    replay=null;
  }
  if(takeover && !state.review){
    takeover=false;choice(state.human?200:201);return;
  }
  render();
  timer=setTimeout(run,replay?0:35);
};
$('jobs').onclick=e=>{
  const b=e.target.closest('[data-id]');if(!b || b.disabled)return;
  selected=+b.dataset.id;orders();$('jobs').querySelector('[aria-pressed=true]').focus({preventScroll:true});
};
$('staff').onclick=e=>{
  const b=e.target.closest('[data-send]');if(b && !b.disabled)choice(selected*2 + (+b.dataset.send)+1);
};
$('hold').onclick=()=>choice(0);
$('change').onclick=()=>{if (busy)takeover=true;else choice(state.human?200:201);};
$('pace').onclick=()=>{paused=!paused;render();run();};
$('step').onclick=()=>{if (!busy)ask({run:10});};
$('reset').onclick=()=>{
  if(!state || replay)return;
  $('seed').value=state.seed;$('policy').value=state.policy;$('new').showModal();
};
$('open').onsubmit=e=>{
  e.preventDefault();if(busy)return;
  $('new').close();openDay(+$('seed').value,$('policy').value);
};
$('help').onclick=()=>{
  $('guide').querySelectorAll('p')[3].textContent='Wait holds the desk for five minutes. Hand to AI leaves your journal with the relief clerk, who picks the '+(state?.policy==='Oldest'?'oldest bag':'earliest deadline')+'. Take the desk back at any time. Pause to step a second or run to your next choice.';
  $('guide').showModal();
};
document.querySelectorAll('dialog').forEach(d=>{
  d.querySelectorAll('button:not(form button)').forEach(b=>b.onclick=()=>d.close());d.onclose=run;
});
openDay(1,'Deadline',$('module').textContent);
