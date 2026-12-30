// Reconstruct one observer's contact picture. This module intentionally has
// no access to scene objects, ground-truth tracks, side lists or the camera.
function channel(input, width, n) {
  const data = new Float64Array(input || 0), index = Array.from({length:n}, () => []);
  for (let i=0; i+width<=data.length; i+=width) index[data[i+1]]?.push(i);
  return {data,index,width};
}

// Large live windows keep friendly and other person marks in independent
// streams. Materialize just the selected observer. No other history or
// ground-truth track is an input. Encoder in export/belief.rs.
const alphabet='ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
function observerRows(stream,width,h) {
  let i=0;
  function read() {
    let u=0, unit=1;
    while (i<stream.length && unit<2**53) {
      const k=alphabet.indexOf(stream[i++]);
      if (k<0) break;
      u+=(k&31)*unit;
      if (k<32 && Number.isSafeInteger(u)) return u;
      unit*=32;
    }
    throw Error('Invalid observer history');
  }
  const signed=u=>u%2 ? -(u+1)/2 : u/2;
  const data=[], rows=[];
  while (i<stream.length) {
    const t=read(), key=read(), k=read()-1;
    rows.push(data.length);
    data.push(t,h,key,k);
    if (k<0) data.push(0,0,0);
    else data.push(signed(read()),signed(read()),t-signed(read()));
    if (width===8) data.push(k<0?0:read());
  }
  return {data,rows};
}

function forObserver(c,h) {
  return c.streams ? observerRows(c.streams[h] || '',c.width,h) : {data:c.data, rows:c.index[h]};
}

export function observations(d, n, events) {
  if (!d.beliefs && !d.fbel && !d.ebel && !d.fbel_vlq && !d.ebel_vlq && !d.vbel && !d.gbel && !d.sbel && !d.bgfire && !d.attn && !d.prior && !d.sightings) return null;
  const down = new Float64Array(n).fill(Infinity);
  // A conscious casualty can still observe. Modern exports store the
  // actual stop time, including observers who surrender without a wound.
  for (const e of events) if ((e.kind === 'died' || e.kind === 'down' && !(d.beliefs >= 3)) && e.a >= 0 && e.a < n)
    down[e.a] = Math.min(down[e.a], e.t);
  const stopped = new Map();
  for (const [h,x,y,t] of d.belstop || []) {
    if (d.beliefs >= 3 && Number.isFinite(t)) down[h] = Math.min(down[h], t);
    if (Number.isFinite(x+y) && down[h]<Infinity) stopped.set(h,[x,y]);
  }
  const sightings = Array.from({length:n}, () => []);
  for (const r of d.sightings || []) sightings[r.h]?.push(r);
  return {
    background:d.bgfire?.length ? channel(d.bgfire,3,n) : null,
    attention:d.attn?.length ? channel(d.attn,8,n) : null,
    down, stopped, sightings, alerts:channel(d.sbel,6,n), priors:d.prior?.length ? channel(d.prior,6,n) : null,
    leadersOnly:d.fbel_of === 'leaders', legacy:!(d.beliefs >= 2),
    channels:[
      d.fbel_vlq ? {streams:d.fbel_vlq,width:7} : channel(d.fbel,7,n),
      d.ebel_vlq ? {streams:d.ebel_vlq,width:8} : channel(d.ebel,8,n),
      channel(d.vbel,8,n), channel(d.gbel,8,n),
    ],
  };
}

// Sparse histories store changes, including explicit clears.
function latestRow(channel,h,t) {
  const rows=channel?.index[h];
  if (!rows?.length) return -1;
  let lo=0, hi=rows.length;
  while(lo<hi) {
    const mid=(lo+hi)>>1;
    if (channel.data[rows[mid]]<=t) lo=mid+1; else hi=mid;
  }
  return lo ? rows[lo-1] : -1;
}

// Ten seconds of inspector visibility. This is a local recollection,
// independent of the direction of any separate contact or warning.
export function backgroundAt(book,h,time) {
  const t=Math.min(time,book.down[h]), i=latestRow(book.background,h,t);
  if (i<0) return;
  const at=book.background.data[i+2];
  if (at>=0 && at<=t && t-at<=10) return at;
}

// A focus can already have passed when the next one-second sample arrives.
// Keep it as a dated note for two seconds. An unplaced sound has its own
// recorded cause, independent of whatever now holds the observer's attention.
// Codes 2 and 3 are the general forms. The more specific labels
// come only from the observer's own percept or understood receipt.
const focusKinds = [
  null,{kind:'visual'},{kind:'sound'},{kind:'message'},{kind:'task'},
  {kind:'sound',cue:'movement'},{kind:'sound',cue:'engine'},
  {kind:'message',cue:'order'},{kind:'message',cue:'contact'},
  {kind:'message',cue:'armour'},{kind:'message',cue:'formation'},
  {kind:'message',cue:'place'},{kind:'sound',cue:'gunfire'},
  {kind:'message',cue:'several'},
];
export function attentionAt(book,h,time) {
  const stop=book.down[h], t=Math.min(time,stop), i=latestRow(book.attention,h,t);
  if (i<0) return;
  const {data}=book.attention, start=data[i+2], end=data[i+3], subject=focusKinds[data[i+4]];
  const sector=data[i+5], at=data[i+6];
  let focus, unplaced;
  if (subject && start>=0 && start<=t && end>start && time<=Math.min(stop,end)+2) {
    const directed=subject.kind==='visual' || subject.kind==='sound';
    const heading=directed && Number.isInteger(sector) && sector>=0 && sector<16 ? sector*Math.PI/8 : null;
    focus={...subject,start,heading,active:time<end && time<stop};
  }
  if (at>=0 && at<=t && time<=at+5) unplaced={at,...focusKinds[data[i+7]]};
  if (focus || unplaced) return {focus,unplaced};
}

// An expectation carries no target identity, position or range. It persists
// until superseded or cleared, independently of the contact history.
export function priorAt(book,h,time) {
  const i=latestRow(book.priors,h,Math.min(time,book.down[h]));
  if (i<0) return;
  const data=book.priors.data, sector=data[i+2];
  if (!Number.isInteger(sector) || sector<0 || sector>=16) return;
  const source=['From orders','Briefing'][data[i+3]];
  const kind=['resistance','infantry','armour'][data[i+4]];
  const strength=['possible','likely'][data[i+5]-1];
  if (source && kind && strength) return {heading:sector*Math.PI/8,source,kind,strength};
}

// Strongest direction of concern and last incoming fire are independent.
// A soldier can infer a threat from a neighbour without seeing a target,
// or hear a nearby impact without knowing the direction it came from.
export function alertAt(book,h,time) {
  const t = Math.min(time,book.down[h]), i=latestRow(book.alerts,h,t);
  if (i<0) return;
  const {data}=book.alerts, sector=data[i+2], at=data[i+4], fire=data[i+5];
  const heading=sector>=0 && sector<16 && at>=0 && at<=t && t-at<=30 ? sector*Math.PI/8 : null;
  const incoming=fire>=0 && fire<=t && t-fire<=30 ? fire : null;
  if (heading===null && incoming===null) return;
  return {heading,at,source:['inferred','mixed evidence','own senses'][data[i+3]],incoming};
}

function decode(d, i, channel, legacy) {
  const k = d[i+3], t = d[i], id = d[i+2];
  const friend = channel === 0, vehicle = channel === 2, group = channel === 3;
  // Older recordings did not save the changing position of a "live" mark.
  // Its recorded location can only be read as a last observation.
  const current = !legacy && !!(k & (friend ? 4 : 1));
  const affiliation = friend || ((vehicle || group) && k & 16) ? 'friendly' : k & 32 ? 'hostile' : 'unknown';
  const sound = !friend && !group && (k & 2 || !vehicle && k & 64);
  const source = friend ? 'friend' : k & 8 ? 'report' : sound ? 'sound' : 'sight';
  const size = k >> 6;
  const grouping = id % 2 ? ['Group','Several','Dozens','Many'][size] : (size===511?'511+':size)+' together';
  const label = group ? grouping : friend ? 'Comrade' :
    vehicle ? k & 128 ? 'Gun' : k & 64 ? 'Armour' : k & 2 ? 'Engine' : affiliation === 'unknown' ? 'Shape' : 'Vehicle' :
    k & 16 ? 'Rider' : k & 2 ? 'Sound' : 'Person';
  return {key:channel+'/'+id, t, x:d[i+4], y:d[i+5], at:d[i+6], err:friend ? 0 : d[i+7],
    label, current, affiliation, source, group, crew:vehicle && !!(k & 512), vehicle:vehicle && affiliation!=='unknown', reportedID:vehicle && !!(k & 256) && !(k & 8),
    down:friend ? (k & 3) === 3 : !!(k & 4), aboard:friend && !!(k & 8)};
}

export function picture(book, h, time) {
  const t = Math.min(time, book.down[h]);
  let c = book.cursor;
  if (!c || c.h !== h || t < c.t) {
    const channels=c?.h===h ? c.channels : book.channels.map(ch=>forObserver(ch,h));
    c = book.cursor = {h,channels,next:channels.map(()=>0),reports:0,marks:new Map()};
  }
  c.t = t;
  for (let j=0;j<book.channels.length;j++) {
    const {data,rows} = c.channels[j];
    while (c.next[j] < rows.length && data[rows[c.next[j]]] <= t) {
      const i = rows[c.next[j]++];
      if (data[i+3] < 0) c.marks.delete(j+'/'+data[i+2]);
      else {
        const m = decode(data,i,j,book.legacy);
        if (m.aboard || j === 0 && data[i+2] === h) c.marks.delete(m.key);
        else c.marks.set(m.key,m);
      }
    }
  }
  const reports = book.sightings[h];
  while (c.reports < reports.length && reports[c.reports].t <= t) {
    const {report:r, received_at} = reports[c.reports++];
    const key = 'w/'+r.witness;
    c.marks.set(key, {key, label:r.count+' reported', x:r.at[0], y:r.at[1], at:r.observed_at,
      t:received_at, source:'report', affiliation:'hostile', err:r.err_m, report:r});
  }
  return c.marks;
}

// Status as known at the observer's last update. When down, even a
// previously current mark stops updating and ages like every other mark.
export function describe(m, time, down = Infinity) {
  const live = m.current && time < down;
  const at = m.current ? Math.min(down,time) : m.at;
  const age = Math.max(0,Math.floor(time-at));
  const source = m.crew ? 'Crew report' : m.source === 'sound' ? 'Heard' : m.source === 'report' ? 'Reported' :
    m.source === 'friend' ? (live ? 'Recent' : 'Last known') : live ? 'In sight' : 'Last seen';
  return {...m, live, at, age, sourceText:source};
}
