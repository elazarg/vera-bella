// The simulator keeps geometry for the first 200 hits on each platform.
// Recent exports include later_hits, recorded per slot. Older files can still
// contain a full event log. Only use it for a unique name when every detailed
// record matches the log in order. Keep ambiguous records explicitly partial.
const detailLimit = 200;

function legacyHits(platforms, events) {
  const slots = new Map();
  for (const v of platforms) {
    if (slots.has(v.name)) slots.set(v.name,null);
    else slots.set(v.name,v.hits?.length===detailLimit && !v.later_hits ? [] : null);
  }
  if (![...slots.values()].some(Boolean)) return slots;
  for (const e of events) {
    if (e.kind !== 'vehicle' || typeof e.text !== 'string') continue;
    const at = e.text.indexOf(' hit by ');
    if (at < 0) continue;
    const name = e.text.slice(0,at), rows = slots.get(name);
    if (!rows) continue;
    const match = / at (\d+) m: \d+ mm vs \d+ mm(, perforated)?$/.exec(e.text);
    if (!match || !Number.isFinite(e.t) || (rows.length && rows.at(-1)[0] > e.t)) {
      slots.set(name,null);
    } else rows.push([e.t,e.a,null,!!match[2],Number(match[1])]);
  }
  return slots;
}

export function indexImpacts(platforms, events=[]) {
  const legacy = legacyHits(platforms,events);
  return platforms.map(v=>{
    const detail = v.hits || [], full = v.later_hits;
    let later = full || [], uncertain = !full && detail.length === detailLimit;
    if (uncertain) {
      const rows = legacy.get(v.name);
      if (rows?.length >= detail.length && detail.every((h,i) =>
        Math.abs(h[0]-rows[i][0]) < .051 && h[1] === rows[i][1] &&
        h[9] === rows[i][3] && h[10] === rows[i][4])) {
        later = rows.slice(detail.length);
        uncertain = false;
      }
    }
    const n = detail.length+later.length;
    const times = new Float64Array(n), perforations = new Uint32Array(n);
    let count = 0;
    for (let i=0; i<n; i++) {
      const first = i < detail.length;
      const row = first ? detail[i] : later[i-detail.length];
      times[i] = row[0];
      if (row[first ? 9 : 3]) count++;
      perforations[i] = count;
    }
    return {detail,later,times,perforations,uncertain};
  });
}

// Count every impact through the cursor, even several on one tick. Do not
// reveal the final number or a missing detail row before it is reached.
export function impactsAt(log, t) {
  let lo = 0, hi = log.times.length;
  while (lo < hi) {
    const mid = (lo+hi)>>>1;
    if (log.times[mid] <= t) lo = mid+1;
    else hi = mid;
  }
  const late = Math.max(0,lo-log.detail.length);
  return {count:lo, late, perforated:log.perforations[lo-1] || 0,
    uncertain:log.uncertain && lo===log.detail.length};
}

// Keep every row on the same tick together so that "Earlier hits" always
// seeks backwards, even for a burst with more than one page of impacts.
export function latestImpacts(log, late, size=12) {
  let start = Math.max(0,late-size);
  while (start && log.later[start-1][0] === log.later[start][0]) start--;
  return {rows:log.later.slice(start,late).reverse(), earlier:log.later[start-1]?.[0]};
}

// A loss is an instantaneous ruling. The next position sample may be up to
// a second later. Keep subsequent state changes (e.g. a fire) on the track.
const rulings = new Map([
  ['target_perforated','Range target perforated'],
  ['destroyed','Vehicle destroyed'],
  ['burning','Fire aboard'],
  ['gun_disabled','Gun disabled'],
  ['immobile_and_disarmed','Cannot move or fire'],
  ['no_able_crew','No able crew aboard'],
]);
export function lossAt(v,t) {
  const loss = v.loss;
  return loss && loss.t <= t ? loss : null;
}
export function lossRule(loss) {
  return rulings.get(loss.rule) || 'Unknown rule';
}
export function lossState(loss) {
  return loss.rule==='destroyed' ? 3 : loss.rule==='burning' ? 2 : 1;
}
export function platformStateAt(v,t,sampled) {
  const loss = lossAt(v,t);
  return loss ? Math.max(sampled,lossState(loss)) : sampled;
}

// The exported seat list is sampled each second and only changes are
// stored. Bridge the instant of loss to the next sample without assuming
// a dismount or an injury persists after that sample.
export function seatsAtLoss(records,loss) {
  if (!loss || !records.length) return;
  let i = 0;
  while (i < records.length && records[i].t <= loss.t) i++;
  if (!i) return;
  const prev = records[i-1], next = records[i], resume = Math.floor(loss.t)+1;
  const crew = loss.crew.map(seat=>seat ? seat[0] : -1);
  if (crew.every((who,slot)=>who===prev.crew[slot])) return;
  const row = {...prev,t:loss.t,crew};
  if (next && next.t <= resume) records.splice(i,0,row);
  else records.splice(i,0,row,{...prev,t:resume});
}

// The observer can learn that a crew member is down between person
// samples from the exact loss record. Do not infer health from an empty
// seat, a dismount or the general state of the vehicle.
export function conditionChanges(platforms,events=[]) {
  let byPerson;
  for (const {loss} of platforms) {
    if (!loss) continue;
    for (const seat of loss.crew) {
      if (!seat) continue;
      const [who, condition] = seat;
      if (!['dead','unconscious','cannot_walk','out_of_action'].includes(condition)) continue;
      byPerson ??= [];
      (byPerson[who] ??= []).push({t:loss.t, status:condition==='dead' ? 3 : 2, out:condition==='out_of_action'});
    }
  }
  // The log can also settle a change between pose samples. Preserve
  // the distinction between a prisoner and a casualty who can recover.
  for (const {t,kind,a} of events) {
    if (!['surrender','down','died'].includes(kind) || !Number.isInteger(a) || a < 0) continue;
    byPerson ??= [];
    (byPerson[a] ??= []).push({t,status:kind==='died' ? 3 : 2,out:kind==='surrender'});
  }
  return byPerson;
}
