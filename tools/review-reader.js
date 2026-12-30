// Inlined by review_reader.py. Only the selected packet is inflated. Each
// archive retains the actual GZip for download, including exact u64 seeds.
(() => {
const $ = id => document.getElementById(id);
const element = (tag,text,cls) => {
  const el=document.createElement(tag);
  if(text!=null) el.textContent=text;
  if(cls) el.className=cls;
  return el;
};
const option = (name,value) => new Option(name,String(value));
const choose = (button,on) => button.setAttribute('aria-pressed',String(on));
const fold = s=>s.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g,'');
const clock = seconds=>{
  if(seconds==null)return '—';
  const ms=Math.round(seconds*1000);
  return Math.floor(ms/60000)+':'+String(Math.floor(ms/1000)%60).padStart(2,'0')+
    (ms%1000?'.'+String(ms%1000).padStart(3,'0').replace(/0+$/,''):'');
};
const metres = metres=>metres==null?'—':Number(metres.toFixed(2))+' m';
const plural = (n,word) => n+' '+word+(n===1?'':'s');
const title = row=>row.current?.title||row.records[0].source.title;
const readiness = row=>!row.listed?'Archived':row.readiness==='ready'?'Ready':'In progress';
const opinions = row=>row.records.reduce((n,r)=>n+(r.reviews?.length||0),0);
const status = row=>!row.listed?'archived':opinions(row)?'reviewed':row.records.length?'pending':'missing';
const rank = row=>['pending','reviewed','missing','archived'].indexOf(status(row));
const cases=[...archive.cases].sort((a,b)=>rank(a)-rank(b)||Number(a.readiness!=='ready')-Number(b.readiness!=='ready'));
const palette=['#00645f','#b94418','#4d55a2','#9a3875','#676b11','#226d97','#744523'];
const observations=[['entered','Entered'],['m10','10 m'],['m50','50 m'],['spoke','Sent'],['received','Received'],['nerve','Nerve'],['wounded','Wounded']];
const metric=()=>$('event').value;
const eventLabel=()=>$('event').selectedOptions[0].textContent;
const seenLimit=r=>Math.min(+$('cursor').value,r.end_s);
const all='all';
let current, record, packet, seed=0, person=0, group=[], lines=[], leaders=false;
let request=0;
const download=(link,blob,name)=>{
  if(link.href)URL.revokeObjectURL(link.href);
  link.removeAttribute('href');
  link.hidden=!blob;
  if(blob) {
    link.href=URL.createObjectURL(blob);
    link.download=name;
  }
};
function table(id,head,rows){
  const t=$(id);
  t.replaceChildren();
  const header=t.createTHead().insertRow();
  for(const label of head){
    const th=element('th',label);th.scope='col';header.append(th);
  }
  const body=t.createTBody();
  for(const values of rows){
    const row=body.insertRow();
    for(const value of values){
      const cell=row.insertCell();
      if(value==null||value==='—'){cell.className='absent';cell.textContent='—';}
      else cell.append(value);
    }
  }
  return body;
}
const button=(text,action,label)=>{
  const b=element('button',text);
  b.onclick=action;
  if(label)b.setAttribute('aria-label',label);
  return b;
};
function menu(open){
  $('desk').classList.toggle('choosing',open);
  $('openCases').setAttribute('aria-expanded',String(open));
  if(open)$('search').focus();else $('openCases').focus({preventScroll:true});
}
function catalogue(){
  if(archive.brief){
    $('desk').classList.add('brief');
    $('edition').textContent='Review packet';
    $('task').open=true;
    return;
  }
  const n=archive.counts;
  $('openCases').hidden=$('catalogue').hidden=false;
  $('openCases').textContent='Browse '+plural(n.listed,'case');
  $('openCases').onclick=()=>menu(true);
  $('closeCases').onclick=()=>menu(false);
  document.addEventListener('keydown',e=>{
    if(e.key==='Escape'&&$('desk').classList.contains('choosing'))menu(false);
  });
  for(const [number,label] of [[n.listed,'cases'],[n.packets,'packets'],[n.opinions,'opinions']]){
    const text=element('span');
    text.append(element('b',number),' '+label);
    $('totals').append(text);
  }
  const archived=cases.length-n.listed;
  $('statusFilter').replaceChildren(option('All listed · '+n.listed,'listed'),option('Awaiting review · '+n.packets_only,'pending'),
    option('With opinions · '+n.reviewed,'reviewed'),option('No packet · '+n.missing,'missing'),
    ...(archived?[option('Archived · '+archived,'archived')]:[]));
  $('statusFilter').onchange=$('readyOnly').onchange=$('search').oninput=renderCases;
  $('scope').textContent='Cases with held-out measurements at '+archive.revision.slice(0,12)+'. '+
    n.reviewed_at_revision+' of '+n.listed+' have opinions at this revision. Earlier rounds remain available.';
  renderCases();
}
function renderCases(){
  const query=fold($('search').value.trim()).split(/\s+/);
  const filter=$('statusFilter').value;
  const items=cases.filter(row=>{
    const text=fold([row.case,title(row),row.current?.subtitle,row.current?.family].join(' '));
    return (filter==='listed'?row.listed:status(row)===filter)&&
      (!$('readyOnly').checked||row.readiness==='ready')&&query.every(word=>text.includes(word));
  });
  $('listed').textContent=plural(items.length,'case');
  const list=$('caseList');
  list.replaceChildren();
  if(!items.length){
    const li=element('li','No cases match these filters.');
    li.id='noCases';
    const reset=button('Clear filters',()=>{
      $('search').value='';$('statusFilter').value='listed';$('readyOnly').checked=false;
      $('search').focus();renderCases();
    });
    reset.id='clear';li.append(element('br'),reset);list.append(li);
  }
  for(const row of items){
    const b=button(null,()=>{
      menu(false);
      open(row);
      $('title').focus({preventScroll:true});
      scrollTo(0,0);
    });
    b.dataset.case=row.case;
    b.className=status(row);
    b.setAttribute('aria-current',String(current===row));
    const label=opinions(row)?plural(row.records.length,'packet')+' · '+plural(opinions(row),'opinion'):
      row.records.length?'Awaiting review':'No registered packet';
    b.append(element('span',row.case.split('/')[0]+' · '+readiness(row),'kicker'),element('b',title(row)),element('small',label));
    const li=element('li');li.append(b);list.append(li);
  }
}
function details(source){
  $('title').textContent=source.title;
  document.title=source.title+' · Vera Bella';
  $('where').textContent=current.case+' · '+readiness(current);
  $('subtitle').textContent=source.subtitle;
  const limit=record?.reference_limit_s??current.reference_limit_s;
  const label=record?'Packet':'Inventory';
  $('basis').textContent=label+' at '+source.revision.slice(0,12)+
    (record?' · '+plural(record.seeds.length,'seed'):'')+(limit!=null?' · '+clock(limit)+' observation limit':'');
  $('notesText').textContent=source.text;
  $('notesFile').textContent=source.file;
  download($('notesSave'),new Blob([source.text],{type:'text/plain;charset=utf-8'}),source.file.split('/').at(-1));
  $('family').textContent='Family · '+source.family+' · '+
    (source.family_fit?'This family has recorded fitting.':'No fitting recorded for this family.');
  $('bands').replaceChildren(...source.hints.map(h=>element('li',
    h.label+' · '+h.lo+' to '+h.hi+' · Grade '+h.grade)));
  $('opinions').hidden=archive.brief||!record;
  $('reasons').replaceChildren();
  if(!archive.brief&&record){
    $('opinionSummary').textContent='Opinions in this round · '+record.reviews.length;
    if(!record.reviews.length)$('reasons').append(element('li','This packet still needs independent review.'));
    for(const review of record.reviews){
      const li=element('li');
      li.append(element('h3',review.reviewer+' · '+review.judgment));
      if(review.first_read)li.append(element('small','First reading · '+review.first_read));
      li.append(element('p',review.reason),element('p','Limits · '+review.limits,'note'));
      $('reasons').append(li);
    }
  }
  $('metadata').replaceChildren();
  const provenance=(name,value)=>{
    const row=element('div',name+' · ');
    row.append(element('code',value));
    $('metadata').append(row);
  };
  provenance('Scenario revision',source.revision);
  provenance('Scenario notes SHA-256',source.sha256);
  if(record){
    if(record.register)provenance('Register',record.register);
    provenance('Packet SHA-256 before compression',record.sha256);
    $('metadata').append(element('p',archive.brief?
      'This copy contains one packet and its scenario notes. Compare the packet digest with the one supplied by the organiser.':
      'The builder verified each packet against the register at its own revision. The opinions refer to those runs only.','note'));
  }
}
$('readNotes').onclick=()=>{
  $('notes').open=true;
  $('notes').querySelector('summary').focus({preventScroll:true});
  $('notes').scrollIntoView({block:'start'});
};
const roundName=r=>r.register?.replace(/\/?reviews\.json$/,'')||'Original';
// Coalesce repeated seeks. Browsers can silently ignore rapid history
// updates, leaving a stale time or person when the reader bookmarks a view.
let bookmarkTimer, nextBookmark=0;
function bookmark(params) {
  clearTimeout(bookmarkTimer);
  const hash='#'+params;
  if(hash===location.hash)return;
  const wait=nextBookmark-performance.now();
  const apply=()=>{
    nextBookmark=performance.now()+250;
    try {history.replaceState(null,'',hash);} catch { /* local sandbox */ }
  };
  if(wait>0)bookmarkTimer=setTimeout(apply,wait);
  else apply();
}
function address(){
  const params=new URLSearchParams({case:current.case});
  if(record?.register)params.set('round',roundName(record));
  if(packet){
    params.set('seed',record.seeds[seed]);params.set('id',person);
    params.set('root',$('root').value);params.set('event',metric());
    params.set('t',$('cursor').value);
    if(leaders)params.set('tab','leaders');
    if($('match').value!=='any')params.set('find',$('match').value);
  }
  bookmark(params);
}
async function open(row,url=new URLSearchParams()){
  clearTimeout(bookmarkTimer);
  const token=++request;
  document.body.dataset.loaded='pending';
  current=row;packet=null;
  const records=row.records;
  // Preserve directory order. A register name or hash is not a chronology.
  record=records.find(r=>roundName(r)===url.get('round'))||
         records.find(r=>r.revision===archive.revision)||records[0];
  for(const el of $('caseList').querySelectorAll('button[data-case]'))
    el.setAttribute('aria-current',String(el.dataset.case===row.case));
  $('roundLabel').hidden=records.length<2;
  $('round').replaceChildren(...records.map(r=>option(roundName(r)+' · '+r.revision.slice(0,12),roundName(r))));
  if(record)$('round').value=roundName(record);
  for(const section of document.querySelectorAll('.evidence details'))section.open=false;
  $('problem').hidden=$('observations').hidden=true;
  $('missing').hidden=!!record;
  $('pending').hidden=!record;
  download($('packet'),null);
  details(record?.source||row.current);
  if(!record){address();document.body.dataset.loaded='empty';return;}
  try{
    const bin=atob(record.gzip), bytes=new Uint8Array(bin.length);
    for(let i=0;i<bin.length;i++)bytes[i]=bin.charCodeAt(i);
    const blob=new Blob([bytes],{type:'application/gzip'});
    download($('packet'),blob,row.case.split('/')[1]+'.json.gz');
    if(!globalThis.DecompressionStream)throw Error('This browser cannot open GZip. Download the packet or use a browser with DecompressionStream.');
    const stream=blob.stream().pipeThrough(new DecompressionStream('gzip'));
    const data=await new Response(stream).json();
    if(token!==request)return;
    packet=data;
    $('question').textContent=packet.prompt;
    const people=packet.runs[0].people;
    seed=Math.max(0,record.seeds.indexOf(url.get('seed')));
    const roots=new Map(people.map(p=>[p.root,p.unit]));
    $('root').replaceChildren(...[...roots].map(([k,name])=>option(name+' · Unit '+k,k)),option('All units',all));
    person=url.has('id')&&people[+url.get('id')]?+url.get('id'):0;
    $('id').max=people.length-1;
    $('root').value=url.get('root')===all?all:people[person].root;
    $('event').value=observations.some(([k])=>k===url.get('event'))?url.get('event'):'m50';
    $('match').value=url.get('find')||'any';
    if(!$('match').value)$('match').value='any';
    $('cursor').max=packet.reference_limit_s;
    const t=url.has('t')?+url.get('t'):packet.reference_limit_s;
    $('cursor').value=Number.isFinite(t)?t:packet.reference_limit_s;
    leaders=url.get('tab')==='leaders';
    $('observations').hidden=false;
    series();
    document.body.dataset.loaded='ready';
  } catch(err){
    if(token!==request)return;
    packet=null;
    $('problem').textContent='Could not display this packet. '+err.message;
    $('problem').hidden=false;
    $('observations').hidden=true;
    document.body.dataset.loaded='error';
  } finally {
    if(token===request)$('pending').hidden=true;
  }
}
$('round').onchange=()=>open(current,new URLSearchParams({round:$('round').value}));

function series(){
  const root=$('root').value;
  group=packet.runs[0].people.filter(p=>root===all||String(p.root)===root).map(p=>p.id);
  if(!group.includes(person))person=group[0];
  lines=packet.runs.map((r,i)=>{
    const times=group.map(id=>r.people[id][metric()]).filter(t=>t!=null).sort((a,b)=>a-b);
    const color=palette[i%palette.length];
    const b=button(null,()=>activate(i));
    const count=element('b');
    b.style.setProperty('--s',color);
    b.append(element('i'),'Seed '+record.seeds[i],count);
    if(r.end_s<packet.reference_limit_s)b.append(' · End '+clock(r.end_s));
    return {times,color,b,count};
  });
  $('key').replaceChildren(...lines.map(l=>l.b));
  activate(seed);
}
const svg=(tag,attrs,text)=>{
  const el=document.createElementNS('http://www.w3.org/2000/svg',tag);
  for(const [k,v] of Object.entries(attrs))el.setAttribute(k,String(v));
  if(text!=null)el.textContent=text;
  $('curve').append(el);
  return el;
};
function draw(){
  if(!packet)return;
  const plot=$('curve'),width=plot.clientWidth,height=plot.clientHeight;
  if(!width||!height)return;
  plot.replaceChildren();
  const limit=packet.reference_limit_s||1,at=+$('cursor').value;
  const peak=Math.max(1,...lines.map(l=>l.times.length));
  const magnitude=10**Math.floor(Math.log10(peak/5));
  const step=Math.max(1, Math.ceil(magnitude*[1,2,2.5,5,10].find(s=>5*s*magnitude>=peak)));
  const ticks=Math.ceil(peak/step),max=ticks*step;
  const left=group.length>=1000?51:42,right=width-27,bottom=height-30;
  const x=t=>left+t/limit*(right-left), y=n=>bottom-(bottom-16)*n/max;
  const cols=width<520?2:4;
  for(let i=0;i<=ticks;i++){
    const value=i*step,py=y(value);
    svg('line',{x1:left,y1:py,x2:right,y2:py,stroke:'#d8dfd6'});
    svg('text',{x:left-9,y:py+4,'text-anchor':'end'},value);
  }
  for(let i=0;i<=cols;i++){
    const t=i*limit/cols,px=x(t);
    svg('text',{x:px,y:height-8,'text-anchor':'middle'},clock(t));
  }
  const counts=[];
  svg('line',{x1:x(at),x2:x(at),y1:9,y2:bottom+2,stroke:'#8d6426','stroke-dasharray':'4 3'});
  const order=lines.map((_,i)=>i).filter(i=>i!==seed).concat(seed);
  for(const i of order){
    const {times,color,b,count}=lines[i];
    choose(b,i===seed);
    // The line stops with the simulation. A person contributes once,
    // at the first observed time. Equal timestamps make a single jump.
    let path='M'+left+','+bottom, seen=0;
    for(let j=0;j<times.length;){
      const t=times[j];
      while(times[j]===t)j++;
      path+='H'+x(t).toFixed(2)+'V'+y(j).toFixed(2);
      if(t<=at)seen=j;
    }
    const end=packet.runs[i].end_s;
    path+='H'+x(end).toFixed(2);
    count.textContent=seen+'/'+group.length;
    counts[i]='Seed '+record.seeds[i]+', '+seen+' by '+clock(Math.min(end,at));
    svg('path',{d:path,fill:'none',stroke:color,'stroke-width':i===seed?2.8:1.7,
      'stroke-dasharray':i===seed?'none':i%2?'7 4':'2 3','stroke-linejoin':'round'});
    svg('circle',{cx:x(Math.min(at,end)),cy:y(seen),r:i===seed?4.5:3.8,stroke:'#fffef8','stroke-width':1.25,fill:color});
  }
  plot.setAttribute('aria-label',eventLabel()+' · '+counts.join('. '));
  $('clock').textContent=clock(at);
  $('cursor').setAttribute('aria-valuetext',clock(at));
  $('caption').textContent='Cumulative count out of '+group.length+' in this group. Lines end when each run stops. Select a seed for the records below.';
}

function activate(index){
  seed=index;
  draw();
  people();
  inspect();
}
function people(){
  const r=packet.runs[seed], through=seenLimit(r), filter=$('match').value;
  const at=i=>r.people[i][metric()];
  const matches=group.filter(id=>{
    const t=at(id);
    if(filter==='any')return true;
    if(filter==='none')return t==null;
    if(t==null)return false;
    if(filter==='by')return t<=through;
    if(filter==='after')return t>through;
    return t<=through && (through<300 || t>through-300);
  });
  const sorted=matches.slice().sort((i,j)=>(at(i)??Infinity)-(at(j)??Infinity)||i-j);
  const picker=$('people');
  picker.replaceChildren(option(matches.length?'Choose a person':'No matches',''),
    ...sorted.map(id=>option('#'+id+' · '+clock(at(id)),id)));
  picker.disabled=!matches.length;
  picker.options[0].disabled=true;
  picker.value=matches.includes(person)?person:'';
  const reference=record.seeds[seed];
  const atTime=['last','by','after'].includes(filter)?' · Cursor '+clock(through):'';
  $('listNote').textContent='Seed '+reference+' · '+eventLabel()+atTime+' · '+matches.length+' of '+group.length+
    ' listed by time.'+(matches.includes(person)?'':' #'+person+' is outside the filter.');
  // Step through roster numbers in the current unit, even if the event
  // filter offers no examples. The list finds people in time order.
  const position=group.indexOf(person);
  $('prev').disabled=position===0;$('next').disabled=position===group.length-1;
}
function identify(id){
  const p=packet.runs[seed].people[id];
  if(!p){
    $('id').value=person;
    $('idMessage').textContent='Choose a roster number from 0 to '+$('id').max+'.';
    return;
  }
  person=id;
  if(!group.includes(id)){$('root').value=p.root;series();return;}
  people();
  inspect();
}
function inspect(){
  const r=packet.runs[seed], p=r.people[person];
  $('identity').textContent=p.unit+' · #'+person;
  $('id').value=person;$('idMessage').textContent='';
  const rows=packet.runs.map((r,i)=>[button('Seed '+record.seeds[i],()=>{
    activate(i);$('seeds').tBodies[0].rows[i].querySelector('button').focus({preventScroll:true});
  }),...observations.map(([k])=>clock(r.people[person][k]))]);
  const body=table('seeds',['Run',...observations.map(o=>o[1])],rows);
  const col=1+observations.findIndex(([k])=>k===metric());
  [...body.rows].forEach((tr,i)=>{
    tr.setAttribute('aria-current',String(i===seed));
    tr.cells[col].classList.add('highlight');
  });
  const ending=r.end.replace(/([a-z])([A-Z])/g,'$1 $2');
  const rule=r.stop.rule.replaceAll('_',' ');
  $('outcomes').textContent='Seed '+record.seeds[seed]+' stopped at '+clock(r.end_s)+' · '+ending+
    (ending.toLowerCase()===rule?'':' · '+rule);
  $('activeTitle').textContent='Seed '+record.seeds[seed]+' · #'+person;
  $('showLeader').hidden=!r.leader_samples?.length;
  $('showSamples').hidden=$('showLeader').hidden;
  leaders=leaders&&!$('showLeader').hidden;
  choose($('showSamples'),!leaders);choose($('showLeader'),leaders);
  $('leadership').hidden=!leaders;
  $('intervals').hidden=leaders;
  if(leaders)leaderTable(r);else intervals(r);
  address();
}
function intervals(r){
  const samples=r.samples||[], measured=r.travel?.[person], stats=$('numbers');
  stats.replaceChildren();stats.hidden=!measured;
  const statistic=(label,value)=>{
    const pair=element('div');pair.append(element('dt',label),element('dd',value));stats.append(pair);
  };
  if(measured){
    statistic('Travel',metres(measured.path_m));
    statistic('Displacement',metres(measured.displacement_m));
    statistic('Area spanned',metres(measured.width_m)+' × '+metres(measured.height_m));
  }
  $('explanation').textContent=(measured?'Measured every simulation tick from '+clock(measured.start_s)+
    ' to '+clock(r.end_s)+'. The area spans the full east–west and north–south range of positions. ':'')+
    (samples.length?'The table uses the recorded replay. Counts and path length cover each interval.':'This packet has no replay samples.');
  $('intervalTable').hidden=$('columns').hidden=!samples.length;
  if(!samples.length)return;
  const fields=[
    ['status','Condition'],['distance_from_first_sample_m','From start'],['distance_from_scenario_marker_m','To marker'],
    ['track_length_m','Path'],['sent','Sent'],['addressed_receipts','Addressed'],['overheard','Overheard'],
    ['orders_adopted','Adopted'],['active_order_changes','Order changes'],['orders_sent','Orders sent'],
    ['clear_receipts','Clear'],['partial_receipts','Partial'],['garbled_receipts','Garbled'],
    ['reason_changes','Reason changes'],['nearest_recorded_marker_m','Nearest marker']
  ].filter(([k])=>packet.sample_columns.includes(k));
  const rows=samples.map(s=>[clock(s.t),...fields.map(([field])=>{
    const value=s.people[person]?.[packet.sample_columns.indexOf(field)];
    return field.endsWith('_m')?metres(value):value;
  })]);
  table('samples',['Through',...fields.map(f=>f[1])],rows);
  const hasPath=packet.sample_columns.includes('track_length_m');
  $('columns').textContent='Condition and distances from the first sample and scenario marker are recorded at the interval end. '+
    (hasPath?'A sampled path can miss movement between recorded positions.':'This round did not record interval path lengths.')+
    ' An absent person has no sample for that interval.';
}
function leaderTable(r){
  const seen=r.leader_samples.filter(s=>s.people[person]);
  $('leaderNote').textContent=seen.length+' of '+r.leader_samples.length+
    ' observations identify a different person as the leader. Mark age is the time since the last recorded position update.';
  const platform=seen.some(s=>s.people[person].shared_platform!=null);
  table('leaders',['Time','Leader','Actual gap','Remembered gap','Mark age','Position error',...(platform?['Shared vehicle']:[])],
    r.leader_samples.map(sample=>{
      const m=sample.people[person];
      return [clock(sample.t),m?'#'+m.leader:null,metres(m?.actual_gap_m),metres(m?.believed_gap_m),
        m?.mark_s!=null?clock(sample.t-m.mark_s):null,metres(m?.error_m),
        ...(platform?[m?.shared_platform!=null?'#'+m.shared_platform:null]:[])];
    }));
}

$('root').onchange=$('event').onchange=series;
$('prev').onclick=()=>identify(group[group.indexOf(person)-1]);
$('next').onclick=()=>identify(group[group.indexOf(person)+1]);
$('id').onchange=()=>identify($('id').valueAsNumber);
$('id').onkeydown=e=>{if(e.key==='Enter')$('id').blur();};
$('cursor').oninput=()=>{
  draw();
  if(!['any','none'].includes($('match').value))people();
  address();
};
$('match').onchange=()=>{people();address();};
$('people').onchange=()=>identify(+$('people').value);
$('showSamples').onclick=()=>{leaders=false;inspect();};
$('showLeader').onclick=()=>{leaders=true;inspect();};
const route=()=>{
  const params=new URLSearchParams(location.hash.slice(1));
  const row=cases.find(r=>r.case===params.get('case'))||cases[0];
  if(row)open(row,params);
  else $('pending').textContent='No held-out cases in this inventory.';
};
catalogue();
window.addEventListener('hashchange',route);
new ResizeObserver(draw).observe($('curve'));
route();
})();
