// A watch is a time-indexed record. Use only the prefix at the viewer's
// clock even when the worker has already simulated the next minute.
export const policies = ['auto','left','right','wait'];
export const isDuty = scene => scene === 'drill-battalion-relief' || scene === 'drill-battalion-watch';
const natural = x => Number.isSafeInteger(x) && x>=0;
const seconds = x => Number.isFinite(x) && x>=0;

export function decodeRelief(raw, persons) {
  if (raw == null) return null;
  const person=id=>natural(id) && id<persons.length;
  const bad=()=>{throw Error('Invalid battalion duty record');};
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
  return {...raw,roles,events};
}

export function dutyAt(watch,time) {
  const queue=new Map(), posts=[{},{}], journal=[];
  let officer,carrier,reserve,aid,stock=watch.stock,delivered=0,confirmed=0;
  for (const e of watch.events) {
    if (e.t>time) break;
    journal.push(e);
    const {kind,id,post,request,rounds}=e;
    // Events observed at the posts are part of the full playback.
    // A post request only joins the command queue on acceptance.
    const p=posts[post];
    if (p && ['request','accepted','empty','assigned','loaded','delivered','resumed','refused'].includes(kind)) p.state=e;
    if (kind.startsWith('aid_')) aid=e;
    switch (kind) {
      case 'watch': case 'handover': officer=id; break;
      case 'accepted': queue.set(request,e); break;
      case 'refused': queue.delete(request); break;
      case 'assigned': queue.delete(request); carrier=e; break;
      case 'loaded': stock-=rounds; carrier=e; break;
      case 'delivered': delivered+=rounds; carrier=e; break;
      case 'receipt': confirmed+=rounds; carrier=e; break;
      case 'returned': stock+=rounds; carrier=e; break;
      case 'interrupted': carrier=e; break;
      case 'released': carrier=null; break;
      case 'reserve': case 'joined': reserve=e; break;
    }
  }
  return {officer,carrier,queue:[...queue.values()],posts,reserve,aid,stock,delivered,confirmed,journal};
}
