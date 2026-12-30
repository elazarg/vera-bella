// Only completed, simulated states reach this renderer. A saved file is
// checked inside a second worker before the two shifts can be compared.
function elapsed(ticks) {
  const mins=Math.floor(ticks/600);
  return (mins ? mins+' min ' : '')+((ticks%600)/10).toFixed(1)+' s';
}
function result(job, signed) {
  return signed===null?'Unsigned':signed<=job.due?'On time':'Late';
}
function traceBag(day,j) {
  const leg=day.review.legs[j.id];
  const end=Math.max(j.reported??day.close,j.due);
  const position=t=>100*(t-j.opened)/(end-j.opened);
  // Calling and pickup both happen after assignment. Keep them with
  // the trip so that the bar accounts for all time since the bag arrived.
  const spans=[
    ['In tray',j.opened,j.issued],
    ['Call & trip',j.issued,leg.reached],
    ['At stop',leg.reached,leg.signed],
    ['Awaiting news',leg.signed,j.reported]
  ].filter(([,start])=>start!==null);
  const {signed}=leg;
  const right=j.reported===null?'Close '+clock(day.close):end===j.reported?'Reported '+clock(end,true):'To '+clock(end);
  const news=signed===null ? 'No signature by closing.' :
    'Signed at '+clock(signed,true)+' · '+(signed===j.due?'exactly on time':elapsed(Math.abs(signed-j.due))+(signed>j.due?' late':' early'))+'. '+
    (j.reported===null?'No report by closing.':'The clerk heard at '+clock(j.reported,true)+'.');
  return '<p class="news">'+news+'</p>'+
    '<div class="scale" style="--due:'+position(j.due)+'%"><span class="deadline">Due '+clock(j.due)+'</span>'+
    spans.map(([,start,stop],i)=>
      '<span class="stage'+i+'" style="width:'+(position(stop??day.close)-position(start))+'%"></span>').join('')+
    '<i></i></div>'+
    '<div class="bounds"><span>In tray '+clock(j.opened)+'</span><span>'+right+'</span></div>'+
    '<div class="intervals">'+spans.map(([name,start,stop],i)=>
      '<div><small><i class="stage'+i+'"></i>'+name+'</small><b>'+elapsed((stop??day.close)-start)+'</b>'+
      (stop===null?' to close':'')+'</div>').join('')+'</div>';
}
function trace(day) {
  const rows=day.jobs;
  const first=rows.find(j=>(day.review.legs[j.id].signed??Infinity)>j.due) ||
    rows.find(j=>j.reported===null) || rows[0];
  return '<div class="panel trace"><label>Trace a bag <select>'+
    rows.map(j=>'<option value="'+j.id+'" '+(j===first?'selected':'')+'>'+
      label(j)+' · '+result(j,day.review.legs[j.id].signed)+'</option>').join('')+
    '</select></label><div class="stages" aria-live="polite">'+traceBag(day,first)+'</div></div>';
}
function compareShifts(desk,saved) {
  if (!desk?.review || desk.seed!==saved.seed || desk.jobs.length!==saved.jobs.length ||
      !desk.jobs.every((j,i)=>['id','opened','site','kg','due','bird'].every(k=>j[k]===saved.jobs[i][k]))) return '';
  const changed=[];
  for (const j of desk.jobs) {
    const a=saved.review.legs[j.id].signed, b=desk.review.legs[j.id].signed;
    if (a===b) continue;
    const diff=a===null?'Now signed':b===null?'Now unsigned':elapsed(Math.abs(b-a))+(b>a?' later':' earlier');
    changed.push('<tr><td class="site site'+j.site+'">'+label(j)+'</td><td>'+clock(a,true)+
      '</td><td>'+clock(b,true)+'</td><td>'+diff+'</td><td>'+result(j,a)+' → '+result(j,b)+'</td></tr>');
  }
  return '<div class="comparison"><h2>Same day, two shifts</h2><p>Signed on time · '+saved.review.onTime+
    ' in the file, '+desk.review.onTime+' on your desk. '+
    (changed.length ? changed.length+' of '+desk.jobs.length+' signature records changed.' : 'Every signature record matches.')+'</p>'+
    (changed.length ? '<div class="panel scroll" tabindex="0" role="region" aria-label="Changed signatures"><table>'+
      '<thead><tr><th>Bag</th><th>Saved</th><th>Your desk</th><th>At your desk</th><th>Result</th></tr></thead><tbody>'+
      changed.join('')+'</tbody></table></div>' : '')+'</div>';
}
function showLedger(root,day,live=false) {
  const r=day.review;
  const stats=[[r.onTime+' / '+day.jobs.length,'Signed on time'],[r.late,'Signed late'],[r.unsigned,'Unsigned'],[r.unconfirmed,'Signed, no report']];
  const pending=day.jobs.filter(j=>r.legs[j.id].signed!==null && j.reported===null);
  const message=pending.length ? pending.map(j=>label(j)+' was signed at '+clock(r.legs[j.id].signed,true)+'.').join(' ')+' Still awaiting word at closing.' :
    'All signed bags were confirmed by closing.';
  root.innerHTML='<div class="balance">'+stats.map(([v,k])=>'<div><small>'+k+'</small><strong>'+v+'</strong></div>').join('')+
    (live?'<button id="replay">Replay choices</button>':'')+'</div>'+
    '<div class="section"><h2>Closing ledger</h2>'+(live?'<button id="save">Save shift ↓</button>':'<small>Saved shift</small>')+'</div><p>'+message+'</p>'+
    trace(day)+
    '<details><summary>Full ledger · calls, signatures and reports</summary>'+
    '<p class="muted">Times include seconds and tenths. Scroll across to compare the return with the spoken report.</p>'+
    '<div class="panel scroll" tabindex="0" role="region" aria-label="Closing ledger"><table><thead><tr>'+
    ['Bag','Courier','Due','Signed','Result','In tray','Assigned','Called','Pickup','Reply','At stop','Service','At office','Reported'].map(k=>'<th>'+k+'</th>').join('')+'</tr></thead><tbody>'+
    day.jobs.map(j=>{
      const l=r.legs[j.id],status=result(j,l.signed);
      return '<tr><td class="site site'+j.site+'">'+label(j)+'</td><td>'+(people[j.courier]||'—')+'</td><td>'+clock(j.due)+'</td><td>'+clock(l.signed,true)+'</td>'+
        '<td class="'+(status==='On time'?'ok':'over')+'">'+status+'</td>'+
        [j.opened,j.issued,l.called,l.pickup,j.ack,l.reached,l.started,l.returned,j.reported].map(t=>'<td>'+clock(t,true)+'</td>').join('')+'</tr>';
    }).join('')+'</tbody></table></div></details><div class="section"><h2>Staff at 16:00</h2><small>'+ (r.wait/10).toFixed(1)+' s in receiving queues</small></div>'+
    '<div class="panel">'+r.people.map((p,i)=>{
      const away=i && day.jobs.find(j=>j.courier===i-1 && r.legs[j.id].pickup!==null && r.legs[j.id].returned===null);
      return '<div class="round"><strong>'+(['Clerk',...people][i])+'</strong><span>'+(p.bag!==null?'With '+num(day.jobs[p.bag]):away?'Returning':'At office')+'</span><span>'+(p.m/1000).toFixed(2)+' km</span><span>'+Math.round(p.kJ)+' kJ</span><span>'+ (p.endurance*100).toFixed(1)+'% endurance used</span></div>';
    }).join('')+'</div><div class="section"><h2>Choices</h2>'+(live?'<button id="again">Try this day again</button>':'')+'</div><div class="panel">'+
    parseTape(r.tape).map(([at,c])=>note(at,!c?'Wait five minutes':c===200?'Hand desk to AI':c===201?'Take back the desk':'Call '+people[(c-1)%2]+' for '+label(day.jobs[Math.floor((c-1)/2)]))).join('')+'</div>';
  root.querySelector('.trace select').onchange=e=>{
    root.querySelector('.stages').innerHTML=traceBag(day,day.jobs[+e.target.value]);
  };
}
