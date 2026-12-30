// Structural checks shared by the viewer and the recording tools. In
// particular, never trust a raster size, run count or person × time product
// from a file before allocating its expanded form.
function invalid(field) { throw Error('Invalid replay · ' + field); }
const positive = x => Number.isFinite(x) && x > 0;
const index = (i,n) => Number.isInteger(i) && i >= 0 && i < n;
const list = (a,n) => Array.isArray(a) && a.length === n && a.every(Number.isFinite);

// Surrender events in older files use the same wording for both causes.
// A new row has a null captor for a personal decision. An omitted table
// provides no evidence about how the person became a prisoner.
function checkPrisoners(d) {
  if (d.prisoners === undefined) return;
  if (!Array.isArray(d.prisoners) || !Array.isArray(d.events2)) invalid('prisoner list');
  let i = 0;
  const seen = new Set();
  for (const event of d.events2) {
    if (event[1] !== 'surrender') continue;
    const row = d.prisoners[i++];
    if (!row || !Number.isFinite(row.t) || row.t < 0 || row.t > d.duration + 0.051 ||
        !index(row.person,d.persons.length) || seen.has(row.person) ||
        (row.captor !== null && (!index(row.captor,d.persons.length) ||
          d.persons[row.captor].side === d.persons[row.person].side)) ||
        !Number.isFinite(event[0]) || Math.abs(row.t - event[0]) > 0.00501 ||
        row.person !== event[2] || (row.captor ?? -1) !== event[3]) invalid('prisoner record ' + i);
    seen.add(row.person);
  }
  if (i !== d.prisoners.length) invalid('unmatched prisoner record');
}

export function prisonerEvents(model, d) {
  const records = new Map();
  const name = id => {
    const p = model.persons[id];
    if (!p) return '#' + id;
    return [model.units?.[p.unit]?.name,p.name].filter(Boolean).join(' ');
  };
  let i = 0;
  for (const e of model.events) {
    if (e.kind !== 'surrender') continue;
    const row = d.prisoners?.[i++];
    const by = row?.captor;
    const how = by === undefined ? 'becomes a prisoner' :
      by === null ? 'surrenders' : 'taken prisoner by ' + name(by);
    e.text = name(e.a) + ' ' + how;
    // Preserve the sub-sample instant in the inspector and the ticker.
    if (row) e.t = row.t;
    records.set(e.a,{t:e.t,captor:by,text:e.text});
  }
  return records;
}

// Only the new table identifies the horse in a knockdown. Several
// horses can share a rounded position or a timestamp. Never assign
// a rider to a person in an older replay using the closest track.
function checkHorseContacts(d) {
  if (d.horse_contacts === undefined) return;
  if (!Array.isArray(d.horse_contacts) || !Array.isArray(d.horses) || !Array.isArray(d.events2)) {
    invalid('horse contact list');
  }
  const riders = new Set(d.horses.map(h=>h?.[0]));
  let before = 0, i = 0;
  for (const event of d.events2) {
    if (event?.[1] !== 'horse') continue;
    const match = /: (ridden down|struck by a falling horse) at [\d.]+ m\/s \([^)]*\)$/.exec(event[4]);
    if (!match) continue;
    const h = d.horse_contacts[i++];
    if (!h || !Number.isFinite(h.t) || h.t < before || h.t > d.duration + .051 ||
        !Number.isFinite(event[0]) || Math.abs(h.t-event[0]) > .00501 ||
        !index(h.person,d.persons.length) || h.person !== event[2] ||
        !index(h.rider,d.persons.length) || !riders.has(h.rider) || h.rider === h.person ||
        h.falling !== (match[1] !== 'ridden down') ||
        (!h.falling && d.persons[h.rider].side === d.persons[h.person].side) ||
        !['Standing','Kneeling'].includes(h.posture) ||
        ![h.in_square,h.broken,h.reloading].every(v=>typeof v === 'boolean') ||
        !list(h.person_at,2) || !list(h.horse_at,2) ||
        !Number.isFinite(h.speed_m_s) || h.speed_m_s < 0 ||
        !Number.isFinite(h.facing_offset_rad) || h.facing_offset_rad < 0 || h.facing_offset_rad > Math.PI+1e-9) {
      invalid('horse contact ' + i);
    }
    before = h.t;
  }
  if (i !== d.horse_contacts.length) invalid('unmatched horse contact');
}

export function horseContactIndex(d) {
  const records = new Map();
  for (const h of d.horse_contacts || []) {
    for (const who of [h.person,h.rider]) {
      if (!records.has(who)) records.set(who,[]);
      records.get(who).push(h);
    }
  }
  return records;
}

// Support reverse scrubbing, exact event times and several people
// struck by one horse inside a single tick. Exclude future contacts.
export function latestHorseContacts(records, who, t) {
  const list = records?.get(who);
  if (!list?.length || t < list[0].t) return null;
  let lo=0,hi=list.length;
  while (lo<hi) {
    const mid=Math.floor((hi+lo)/2);
    if (list[mid].t<=t) lo=mid+1;
    else hi=mid;
  }
  // All contacts in the latest tick belong in the detail panel. The
  // rider's last victim need not be the person whose link we followed.
  let start=lo-1;
  while (start>0 && list[start-1].t===list[lo-1].t) start--;
  return {start,count:lo};
}

export function checkRecording(d) {
  if (!Array.isArray(d?.persons)) invalid('expected a persons list');
  const sides = d.meta?.sides || ['US','German'];
  if (!Array.isArray(sides) || !sides.every(s=>typeof s === 'string')) invalid('side names');
  for (let i = 0; i < d.persons.length; i++) {
    const p = d.persons[i];
    if (!p || !index(p.side,sides.length) || typeof p.name !== 'string') invalid('person #' + i);
  }
  if (d.duration != null && (!Number.isFinite(d.duration) || d.duration < 0)) invalid('duration');
  checkPrisoners(d);
  checkHorseContacts(d);
  if (d.meta?.hz != null && !positive(d.meta.hz)) invalid('sample rate');
  if (d.meta?.objective != null && !list(d.meta.objective,2)) invalid('objective');
  if (d.meta?.wind != null && !list(d.meta.wind,2)) invalid('wind');
  if (d.units != null && !Array.isArray(d.units)) invalid('unit list');
  const platforms = d.platforms ?? [], tracks = d.ptrack ?? [];
  if (!Array.isArray(platforms) || !Array.isArray(tracks)) invalid('vehicle records');
  for (const [k,v] of platforms.entries()) {
    if (!index(v?.side,sides.length) || typeof v.name !== 'string' || !Array.isArray(v.crew)) {
      invalid('vehicle #' + k);
    }
    if (v.loss != null) {
      const {t,rule,crew,perforations} = v.loss;
      if (!Number.isFinite(t) || t < 0 || t > d.duration || typeof rule !== 'string' ||
          !Number.isSafeInteger(perforations) || perforations < 0 ||
          !Array.isArray(crew) || crew.length !== v.crew.length || crew.some(c=>
            c !== null && (!Array.isArray(c) || c.length !== 2 || !index(c[0],d.persons.length) ||
                          typeof c[1] !== 'string'))) invalid('knockout on vehicle #' + k);
    }
    if (v.hits != null && !Array.isArray(v.hits)) invalid('vehicle impacts #' + k);
    if (v.later_hits != null) {
      if (!Array.isArray(v.later_hits) || !v.hits?.length) invalid('later impacts #' + k);
      let t = v.hits.at(-1)[0];
      for (const h of v.later_hits) {
        if (!Array.isArray(h) || h.length !== 5 || !Number.isFinite(h[0]) || h[0]<t ||
            !index(h[1],d.persons.length) || typeof h[2] !== 'string' || typeof h[3] !== 'boolean' ||
            !Number.isFinite(h[4]) || h[4] < 0) invalid('later impact on vehicle #' + k);
        t = h[0];
      }
    }
  }
  // Each row has one timestamp and five values per platform, in slot order.
  // A short row would silently shift positions into another vehicle's path.
  let before = -1;
  for (let i=0; i<tracks.length; i++) {
    const row = tracks[i];
    if (!list(row,1+5*platforms.length) || row[0] < 0 || row[0] <= before) invalid('vehicle sample '+i);
    before = row[0];
    for (let j=5; j<row.length; j+=5) {
      if (!index(row[j],4)) invalid('vehicle state at sample '+i);
    }
  }
}

export function gridSize(d) {
  const t = d.terrain, full = d.terrain2;
  if (!positive(t?.w) || !positive(t.h)) invalid('map dimensions');
  const nx = full ? full.nx : t.sx, ny = full ? full.ny : t.sy;
  if (!positive((full || t).cell) || !Number.isSafeInteger(nx) || !Number.isSafeInteger(ny) ||
      nx < 1 || ny < 1 || !Number.isSafeInteger(nx*ny)) invalid('terrain grid');
  const n = nx*ny;
  if (full ? !list(full.h_cm,n) : !list(t.height,n) || !list(t.veg,n)) invalid('terrain size does not match its raster');
  if (!Array.isArray(t.walls) || t.walls.some(w=>!Array.isArray(w) || w.length < 5 ||
      !w.slice(0,4).every(Number.isFinite) || typeof w[4] !== 'string')) invalid('terrain walls');
  return n;
}

// Decode exactly one grid. An overlong or truncated run is a damaged
// recording, not a request to keep filling outside the array or assume zero.
export function raster(a, n, scale, name, maxCode=null) {
  if (!Array.isArray(a) || a.length%2) invalid(name);
  const out = maxCode===null ? new Float32Array(n) : new Uint8Array(n);
  let k = 0;
  for (let i=0; i<a.length; i+=2) {
    const value = a[i], count = a[i+1];
    if (!Number.isFinite(value) || !Number.isSafeInteger(count) || count < 1 || count > n-k) invalid(name+' run');
    if (maxCode!==null && (!Number.isInteger(value) || value<0 || value>maxCode)) invalid(name+' code');
    out.fill(value*scale,k,k+count);
    k += count;
  }
  if (k !== n) invalid(name+' is incomplete');
  return out;
}

export function checkSamples(frames, np, legacy=false, windowLength=Infinity) {
  if (!Array.isArray(frames) || !frames.length) invalid('no position samples');
  // Six dense 32-bit arrays. Very small change-only files can describe
  // gigabytes of state. A gallery page uses only the current interval.
  if (!Number.isSafeInteger(np) || np < 0) invalid('person count');
  if (Math.min(frames.length, windowLength)*np > 2**25) {
    throw Error('Position data exceeds 768 MiB. Use a paged gallery or export with --thin.');
  }
  let before = -1;
  for (let i=0; i<frames.length; i++) {
    const f = frames[i];
    if (!Number.isFinite(f?.t) || f.t < 0 || f.t <= before) invalid('sample time at frame '+i);
    before = f.t;
    const p = f.p;
    if (!Array.isArray(p)) invalid('missing positions at frame '+i);
    if (legacy) {
      if (p.length !== np || p.some(q=>!Array.isArray(q) || q.length < 6 || !q.every(Number.isFinite))) {
        invalid('legacy positions at frame '+i);
      }
      if (!Array.isArray(f.shots) || f.shots.some(s=>!list(s,7) || !index(s[1],np))) invalid('shots at frame '+i);
    } else {
      if (p.length%6) invalid('partial position at frame '+i);
      for (let j=0; j<p.length; j+=6) {
        if (!index(p[j],np)) invalid('person number at frame '+i);
        for (let k=j+1; k<j+6; k++) if (!Number.isFinite(p[k])) invalid('position at frame '+i);
      }
    }
  }
}
