// A watch is a time-indexed record. Use only the prefix at the viewer's
// clock even when the worker has already simulated the next minute.
export const policies = ['auto','left','right','wait'];
export const isDuty = scene => ['drill-battalion-relief','drill-battalion-watch','battalion-crossroads'].includes(scene);
const natural = x => Number.isSafeInteger(x) && x>=0;
const seconds = x => Number.isFinite(x) && x>=0;

// A click can move the clock before liveReady has requested the new window.
// Its closed right endpoint shares a pose but the next window owns that tick.
export function dutyWindowReady(model,time) {
  if (!model.session) return true;
  const end=model.T[model.ns-1];
  return time>=model.T[0] && time<=end &&
    !(model.session.closed && time===end && end<model.duration);
}

export function decodeRelief(raw, persons) {
  if (raw == null) return null;
  const person=id=>natural(id) && id<persons.length;
  const bad=()=>{throw Error('Invalid battalion duty record');};
  if (raw.keep_scout!==undefined && typeof raw.keep_scout!=='boolean') bad();
  if (!policies.includes(raw.policy) || ![raw.load,raw.stock].every(natural) || !raw.load ||
      ![raw.decision_s,raw.relief_s,raw.wait_s].every(seconds) || raw.relief_s>raw.decision_s ||
      !Array.isArray(raw.roles) || !Array.isArray(raw.events)) bad();
  const roles=new Map();
  for (const row of raw.roles) {
    if (!Array.isArray(row) || row.length!==3) bad();
    const [id,role,unit]=row;
    if (!person(id) || roles.has(id) || !role || typeof role!=='string' || typeof unit!=='string') bad();
    roles.set(id,{id,role,unit});
  }
  let last=0;
  const events=raw.events.map(row=>{
    if (!Array.isArray(row) || row.length!==8) bad();
    const [t,kind,id,other,post,request,rounds,text]=row;
    if (!seconds(t) || t<last || !person(id) || (other!==-1 && !person(other)) ||
        ![-1,0,1].includes(post) || !(request===-1 || natural(request)) ||
        !natural(rounds) || typeof kind!=='string' || typeof text!=='string') bad();
    last=t;
    return {t,kind,id,other,post,request,rounds,text};
  });
  for (const [id,{role}] of roles) persons[id].duty=role;
  // The roster places the two post leaders in slot order. Display the
  // authored unit names before any requests arrive, also in saved runs.
  const posts=[...roles.values()].filter(r=>r.role==='Post leader');
  const names=['Left','Right'].map((fallback,i)=>posts[i]?.unit.trim().replace(/ post$/i,'') || fallback);
  return {...raw,roles,events,names};
}

export function dutyAt(watch,time) {
  const queue=new Map(), posts=[{},{}], journal=[];
  const halted=new Set();
  let officer,carrier,bearer,escort,escortState,reserve,aid,stock=watch.stock,delivered=0,confirmed=0;
  for (const e of watch.events) {
    if (e.t>time) break;
    journal.push(e);
    const {kind,id,post,request,rounds}=e;
    // Events observed at the posts are part of the full playback.
    // A post request only joins the command queue on acceptance.
    const p=posts[post];
    if (p && ['request','request_lost','accepted','empty','assigned','loaded',
      'delivered','resumed','refused','returned'].includes(kind)) p.state=e;
    if (kind.startsWith('aid_')) aid=e;
    switch (kind) {
      case 'watch': case 'handover': officer=id; break;
      case 'accepted': queue.set(request,e); break;
      case 'refused': queue.delete(request); break;
      case 'assigned':
        queue.delete(request); carrier=e; bearer=e.other;
        halted.clear();
        break;
      case 'scout_kept': escort=e.other; escortState='reserve'; break;
      case 'escort': escort=e.other; escortState='assigned'; break;
      case 'escort_lost': escort=id; escortState='unavailable'; halted.delete(id); break;
      case 'escort_released': escort=e.other; escortState='released'; halted.delete(escort); break;
      case 'halt': halted.add(id); break;
      case 'continue': halted.delete(id); break;
      case 'loaded': stock-=rounds; carrier=e; bearer=id; break;
      // Custody changes at the exchange. Only the original issue at
      // stores debits stock. A pre-issue takeover carries zero rounds.
      case 'relay': case 'takeover':
        bearer=id;
        escortState='carrying';
        if (rounds) carrier=e;
        break;
      case 'delivered': delivered+=rounds; carrier=e; break;
      case 'receipt': confirmed+=rounds; carrier=e; break;
      case 'returned': stock+=rounds; carrier=e; break;
      case 'interrupted':
        if (e.other===escort && id===bearer && rounds) {
          // An exchange can time out after the escort has been lost.
          if (escortState==='assigned') escortState='returning';
        } else {
          // Losing the signed receipt leaves the post's delivery intact.
          if (p && carrier?.kind!=='delivered') p.state=e;
          carrier=e;
          halted.delete(bearer);
        }
        break;
      case 'released': carrier=null; bearer=undefined; halted.clear(); break;
      case 'reserve': case 'joined':
        if (kind==='joined' && id===escort && escortState==='released') escortState='rejoined';
        reserve=e;
        break;
    }
  }
  return {officer,carrier,bearer,escort,escortState,halted,queue:[...queue.values()],posts,reserve,aid,stock,delivered,confirmed,journal};
}
