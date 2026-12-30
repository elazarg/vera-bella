// The camera's easing step can be bounded. The playback clock must count
// every foreground millisecond, even when frames take longer than 100 ms.
export class PlaybackClock {
  reset() { this.last = undefined; }
  tick(now, running, time, rate) {
    const elapsed = this.last === undefined || this.expected !== time || this.rate !== rate ?
      0 : Math.max(0, now-this.last)/1000;
    this.last = running ? now : undefined;
    this.rate = rate;
    this.expected = time + (running ? elapsed*rate : 0);
    return this.expected;
  }
}

// Only completed windows precede the current display window. Pick a contiguous
// suffix by its seams. A jump to a saved point may leave unknown earlier time.
export function pastActivity(history, origin, count) {
  const personal = new Float64Array(count), vehicle = new Float64Array(count);
  const windows = [];
  let start = origin;
  while (history.has(start)) {
    const block = history.get(start);
    if (block.from >= start) break;
    windows.push(block);
    start = block.from;
    const data = block.rows;
    for (let k=0;k<data.length;k+=3) {
      const id = data[k+1], n = data[k+2];
      if (id >= 0 && id < count) {
        if (n < 0) vehicle[id]++;
        else personal[id] += n;
      }
    }
  }
  windows.reverse();
  return {start,personal,vehicle,windows,
    blasts:windows.flatMap(w=>w.blasts || []), throws:windows.flatMap(w=>w.throws || [])};
}
