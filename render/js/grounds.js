// Field day scorecards. Use only the prefix of the record at the playhead.
// A paint mark belongs to one runner, even after the card has changed hands.
const marks = new Set(['Start','Board','Resume','Clear','Colour','Tag','Exchange','Interrupted','Pass','Finish']);
const point = p => Array.isArray(p) && p.length === 2 && p.every(Number.isFinite);
const index = (id,n) => Number.isInteger(id) && id >= 0 && id < n;
export const courses = ['Shuttle','Pack','Relay','Dispatch'];

export function decodeGrounds(g, count) {
  if (!g || !courses.includes(g.course) || typeof g.paint !== 'boolean' ||
      !Number.isFinite(g.start_s) || g.start_s < 0 || !Number.isFinite(g.penalty_s) || g.penalty_s <= 0 ||
      !Number.isInteger(g.period_ds) || !Number.isInteger(g.amber_ds) || g.amber_ds <= 0 || g.period_ds <= g.amber_ds ||
      !Array.isArray(g.lanes) || g.lanes.length !== (g.course === 'Dispatch' ? 1 : 2)) return null;
  for (const l of g.lanes) {
    if (!Array.isArray(l?.stations) || !l.stations.length || !Array.isArray(l.records) ||
        !Number.isFinite(l.work_kj) || !l.stations.every(s => index(s?.runner,count) &&
        point(s.start) && point(s.board) && point(s.line) && ['Practice','Emergency'].includes(s.briefing) &&
        index(s.offset_ds,g.period_ds))) return null;
    if (!l.records.every((r,i) => Array.isArray(r) && Number.isFinite(r[0]) && r[0] >= g.start_s &&
        (!i || r[0] >= l.records[i-1][0]) && index(r[1],l.stations.length) && marks.has(r[2]) &&
        (g.paint || r[2] !== 'Tag'))) return null;
    const last = l.records.at(-1);
    if (l.finish_s !== (last?.[2] === 'Finish' ? last[0] : null)) return null;
  }
  return g;
}

export function laneAt(g,i,t) {
  const lane = g.lanes[i], tags = [];
  let leg = 0, mark = '', since = 0, amber = 0;
  for (const [at,k,m] of lane.records) {
    if (at > t) break;
    leg = k; mark = m; since = at;
    if (m === 'Colour') amber++;
    if (m === 'Tag') tags.push({ at, station: lane.stations[k] });
  }
  const station = lane.stations[leg], done = mark === 'Finish';
  const signal = (Math.floor(t * 10 + 1e-8) + station.offset_ds) % g.period_ds < g.amber_ds;
  const elapsed = Math.max(0, (done ? since : t) - g.start_s);
  const penalty = mark === 'Tag' ? Math.max(0, g.penalty_s - (t - since)) : 0;
  const label = done ? 'Finish' : !mark ? 'Ready' : penalty ? 'Paint +' + g.penalty_s + ' s' :
    mark === 'Exchange' ? 'Exchange' : mark === 'Interrupted' ? 'No partner' : mark === 'Board' && signal && station.briefing === 'Emergency' ?
      'Waiting' : 'Leg ' + (leg + 1) + '/' + lane.stations.length;
  return {station, leg, done, signal, penalty, tags, elapsed, label, amber,
    work: done ? lane.work_kj : null, color: i ? '#64ceff' : '#ff9075',
    name: g.lanes.length === 1 ? 'Dispatch' : i ? 'Blue' : 'Coral'};
}

// Inspector rows are per person. Time spent at a board includes the time
// until the controller's next decision in both conditions.
export function runnerRows(g,id,t) {
  const i = g.lanes.findIndex(l => l.stations.some(a => a.runner === id));
  if (i < 0) return [];
  const lane = g.lanes[i], station = lane.stations.find(a => a.runner === id);
  const s = laneAt(g,i,t);
  let stopped = null, waiting = 0, crossings = 0, coloured = 0;
  for (const [at,k,m] of lane.records) {
    if (at > t) break;
    if (lane.stations[k].runner !== id) continue;
    if (m === 'Board') stopped = at;
    if (m === 'Resume' && stopped !== null) { waiting += at-stopped; stopped = null; }
    if (m === 'Colour' || m === 'Clear') crossings++;
    if (m === 'Colour') coloured++;
  }
  if (stopped !== null) waiting += t-stopped;
  return [['Briefing',station.briefing], ['At the board',waiting.toFixed(1) + ' s'],
    ['Amber crossings',coloured + ' / ' + crossings], ['Paint tags',g.paint ? String(s.tags.filter(tag => tag.station.runner === id).length) : 'Off']];
}

export function courseEvents(g) {
  const events = [];
  g.lanes.forEach((lane,i) => {
    const {name} = laneAt(g,i,0);
    for (const [t,k,m] of lane.records) {
      const a = lane.stations[k];
      const text = { Tag:'Paint tag +' + g.penalty_s + ' s', Colour:g.paint ? '' : 'Amber crossing',
        Interrupted:'Exchange interrupted', Pass:'Card passed', Finish:'Finished in ' + (t-g.start_s).toFixed(1) + ' s',
        Clear:'Clear crossing', Start:!k ? 'Started' : '' }[m];
      if (text) events.push({t, kind:'course', text:name + ' · ' + text, who:a.runner, veh:-1});
    }
  });
  return events.sort((a,b) => a.t-b.t);
}

// Chalk, signal boards and paint are observer annotations on the projected field.
export function drawCourse(ctx,model,t,project,zoom,bodyHeight) {
  ctx.save();
  const ink = '#182626', chalk = '#fff3d9', paint = '#ff4fa2';
  function line(points,color,width) {
    ctx.beginPath();
    for (const [x,y] of points) ctx.lineTo(x,y);
    ctx.lineWidth = width; ctx.strokeStyle = color; ctx.stroke();
  }
  function dot(x,y,r,color) {
    ctx.beginPath(); ctx.arc(x,y,r,0,2*Math.PI); ctx.fillStyle = color; ctx.fill();
  }
  function badge(x,y,text,color) {
    ctx.font = 'bold 11px "Courier New",monospace'; ctx.textAlign = 'center';
    const w = Math.ceil(ctx.measureText(text).width)+16;
    ctx.beginPath(); ctx.roundRect(x-w/2,y-10,w,20,5);
    ctx.fillStyle = '#102022ee'; ctx.fill(); ctx.lineWidth = 1.3; ctx.strokeStyle = color; ctx.stroke();
    ctx.fillStyle = color; ctx.fillText(text,x,y+4);
  }
  function splat(x,y,r) {
    for (let k=0; k<13; k++) {
      const a = 2.4*k, d = r*(k%3 === 0 ? 1.55 : 0.8);
      dot(x+Math.cos(a)*d,y+Math.sin(a)*d*0.72,r*(k%3 === 0 ? 0.18 : 0.44),paint);
    }
    dot(x,y,r,paint); dot(x-r*.3,y-r*.4,r*.21,'#ffb0db');
  }
  const g = model.grounds;
  g.lanes.forEach((lane,i) => {
    const s = laneAt(g,i,t), a = s.station, side = g.lanes.length === 1 || i ? 1 : -1;
    const xs = lane.stations.map(v=>v.start[0]);
    const x = (Math.min(...xs) + Math.max(...xs))/2, rows = [...new Set([lane.stations[0].start[1], ...lane.stations.map(v=>v.line[1])])];
    const p = (dx,y) => project(x+dx,y);
    const across = (y,w) => [p(-w,y),p(w,y)];
    const from = rows[0], end = rows.at(-1);
    for (const dx of [-1.5,1.5]) {
      const edge = [p(dx,from),p(dx,end)];
      line(edge,'#141b1a88',4); line(edge,s.color,2);
      for (let y=from+2;y<end;y+=2) line([p(dx,y),p(dx*.82,y)],'#fff3d9bb',1.5);
    }
    for (const y of rows) {
      line(across(y,1.55),ink,6); line(across(y,1.55),chalk,4);
      for (let k=-1.5;k<1.4;k+=.6) line([p(k,y),p(k+.3,y)],ink,4);
    }
    if (!s.done) {
      const dy = Math.sign(a.line[1]-a.start[1]);
      for (let j=0;j<2;j++) {
        const y = a.start[1]+dy*(5+j*.75);
        line([p(-.57,y),p(0,y+.52*dy),p(.57,y)],s.color,2.5);
      }
      const color = s.signal ? '#ffc552' : '#8af5af';
      const y = a.board[1], [lx,ly] = p(-side*1.55,y);
      line(across(y,1.5),ink,4); line(across(y,1.5),color,2);
      line([[lx,ly],[lx,ly-17]],ink,4);
      dot(lx,ly-17,9,ink); dot(lx,ly-17,6,color); dot(lx-2,ly-19,1.8,chalk);
    }
    for (const tag of s.tags) {
      const [tx,ty] = project(...tag.station.line);
      const n = tag.station.runner*3, age = t-tag.at;
      const r = Math.min(21,zoom*.54)*(1+.6*Math.exp(-age*3));
      splat(tx+side*r*1.4,ty+5,r);
      if (Number.isFinite(model.screen[n])) splat(model.screen[n],model.screen[n+1]-bodyHeight*.54,Math.max(3,bodyHeight*.16));
    }
    const id = a.runner*3, px = model.screen[id], py = model.screen[id+1];
    if (Number.isFinite(px)) {
      // The gold card moves with the active runner and changes hands on Pass.
      if (!s.done && lane.stations[1]?.runner !== lane.stations[0].runner) {
        const top = py-bodyHeight-10;
        ctx.fillStyle = ink; ctx.fillRect(px-7,top-5,14,10);
        ctx.fillStyle = '#ffda70'; ctx.fillRect(px-6,top-4,12,8);
        line([[px-4,top-2],[px,top+1],[px+4,top-2]],ink,1.2);
      }
      const y = py-bodyHeight*.58, d = side*(Math.max(22,zoom*1.55)+50);
      line([[px+side*8,y],[px+d,y]],ink,3);
      line([[px+side*8,y],[px+d,y]],s.color,1.3);
      badge(px+d,y,s.label.toUpperCase(),s.penalty ? '#ff88c3' : s.color);
    }
  });
  ctx.restore();
}
