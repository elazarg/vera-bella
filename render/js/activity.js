// A playback aid only. Never change a recording's clock, result, or seek range.
// Work only with the interval we can actually see, including in a live window.
const LEAD = 15, TAIL = 45, GAP = 60;
const marks = new Set(['rout', 'surrender', 'knocked_out', 'hit', 'casualty', 'report']);
export function actionSpans(m) {
  const times = [];
  for (let i = 0; i < m.shots.length; i += 7) times.push(m.shots[i]);
  for (const [t] of m.pshotsRaw) times.push(t);
  for (const {t} of m.hits) times.push(t);
  for (const {t,kind} of m.events) if (kind === 'down' || kind === 'hit') times.push(t);
  for (const {t,kind} of m.moments) if (marks.has(kind)) times.push(t);
  const spans = [];
  for (const t of times.sort((a,b) => a-b)) {
    const start = Math.max(0, Math.floor(t) - LEAD);
    const end = Math.min(m.duration, Math.ceil(t) + TAIL);
    const last = spans.at(-1);
    if (last && start - last.end < GAP) last.end = end;
    else spans.push({start, end});
  }
  return spans;
}

// If a live run is still being computed, leave a lead-in at the edge of
// known data. Never infer that the fight is over from a single quiet window.
export function actionStep(m, time, next) {
  const limit = m.session ? m.T[m.ns-1] : m.duration;
  const spans = m.watch.spans;
  const span = spans.find(s => s.end >= time);
  if (span && time < span.start && (time === 0 || span.start - time >= GAP))
    return {time:span.start};
  if (span && next < span.end) return {time:next};
  const following = span && spans[spans.indexOf(span)+1];
  if (following) return {time:following.start};
  if (limit < m.duration) {
    const safe = limit - LEAD;
    return {time:safe - time >= GAP ? safe : next};
  }
  if (span && m.duration - span.end >= GAP) return {time:span.end, pause:true};
  return {time:next};
}
