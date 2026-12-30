#!/usr/bin/env node
// Audit existing recordings, without running the simulation. Use --help for the sampling rules.
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { gunzipSync } from 'node:zlib';
import { seatsAtLoss } from '../render/js/impacts.js';
import { decodeTracks } from '../render/js/tracks.js';

const help = `node tools/measure-spacing.mjs [--json] FILE.json[.gz] ...
Use standalone frames2 recordings, ideally unthinned with the same sample rate.
Each pair counts once per sample. Neighbours are other active people within 1 m.
Exclude absent, down, dead, out of action, captive, mounted, aboard, treating,
carrying and carried people. Wounded but active people count.

Deep means at least 10 cm of overlap between reduced, oriented torso capsules
in plan view. Mixed upright/prone projections can be a step over someone.
This misses limbs, heads, gear, height changes and motion between samples.
Recorded posture and heading omit the viewer's pose blends and wall fitting.
Decimetre rounding and especially thinned tracks can add or hide contacts.
Use episodes to inspect the replay. Close order and combat can be intentional.
A reversal is a change of course over 120 degrees between two successive
steps of at least 20 cm. Near means someone was within 1 m at the turn.
This counts real changes of mind too. Compare the same sampling rate.

Seconds use half the adjacent intervals at each sample, capped at half a
nominal step on each side. Deep episodes end on a clear sample or a gap
above 1.5 steps. Sustained spans at least 2 s from first to last observation.
Stationary means both roots stayed within 20 cm of their starting positions.
A shorter episode with reversed relative positions across the surrounding
samples and at least 40 cm of relative travel is a possible passage.`;

// Local x points forward in sprites.js. The prone pelvis and chest lie near
// -0.20 and +0.20. Upright, use the narrow core between the shoulder joints.
export function torso(x, y, angle, posture) {
  const c = Math.cos(angle), s = Math.sin(angle), prone = posture === 2;
  const forward = prone ? 0 : posture === 1 ? .055 : .03;
  const dx = prone ? .16*c : -.065*s, dy = prone ? .16*s : .065*c;
  return {x, y, prone, r:prone ? .16 : .11,
    ax:x+forward*c-dx, ay:y+forward*s-dy, dx:2*dx, dy:2*dy};
}

function pointDistance(x, y, b) {
  x -= b.ax; y -= b.ay;
  const u = Math.min(1, Math.max(0, (x*b.dx+y*b.dy)/(b.dx*b.dx+b.dy*b.dy)));
  return Math.hypot(x-u*b.dx, y-u*b.dy);
}

export function penetration(a, b) {
  const det = a.dx*b.dy - a.dy*b.dx, x = b.ax-a.ax, y = b.ay-a.ay;
  if (Math.abs(det) > 1e-12) {
    const u = (x*b.dy-y*b.dx)/det, v = (x*a.dy-y*a.dx)/det;
    if (u >= 0 && u <= 1 && v >= 0 && v <= 1) return a.r+b.r;
  }
  return a.r+b.r - Math.min(pointDistance(a.ax,a.ay,b), pointDistance(a.ax+a.dx,a.ay+a.dy,b),
    pointDistance(b.ax,b.ay,a), pointDistance(b.ax+b.dx,b.ay+b.dy,a));
}

// Merge inclusive-start, exclusive-end attachments. One patient can have
// several bearers. Match the viewer's first seat record and loss correction.
function exclusions(d) {
  const events = [], blocked = new Int32Array(d.persons.length);
  function interval(i, t, end) {
    if (!Number.isInteger(i) || i < 0 || i >= blocked.length) return;
    events.push([t,i,1]);
    if (end != null) events.push([end,i,-1]);
  }
  for (const {patient,carrier,pickup_s,release_s} of d.care || []) {
    interval(patient,pickup_s,release_s);
    interval(carrier,pickup_s,release_s);
  }
  for (const [t,phase] of d.airlift?.events || []) if (phase === 'Boarded') interval(d.airlift.patient,t);
  for (const {person,t} of d.prisoners || []) interval(person,t);
  if (!d.prisoners) for (const [t,kind,i] of d.events2 || []) if (kind === 'surrender') interval(i,t);
  const mounted = new Map();
  for (const [t,i,,state,riding] of d.hstat || []) {
    const start = mounted.has(i) ? t : 0, was = mounted.get(i), on = riding && state < 4;
    if (!on && was != null) interval(i,was,t);
    mounted.set(i,on ? was ?? start : null);
  }
  for (const [i] of d.horses || []) {
    if (!mounted.has(i)) interval(i,0);
    else if (mounted.get(i) != null) interval(i,mounted.get(i));
  }
  const seats = (d.platforms || []).map(() => []);
  for (const [t,k,,crew] of d.pstat || []) seats[k].push({t,crew});
  seats.forEach((rows,k) => {
    const v = d.platforms[k];
    if (rows.length) rows[0].t = 0;
    else rows.push({t:0,crew:v.crew.map(c => c[1])});
    seatsAtLoss(rows,v.loss);
    rows.forEach(({crew,t},j) => {
      for (const i of crew) interval(i,t,rows[j+1]?.t);
    });
  });
  events.sort((a,b) => a[0]-b[0]);
  let head = 0;
  return t => {
    while (head < events.length && events[head][0] <= t) {
      const [,i,change] = events[head++];
      blocked[i] += change;
    }
    return blocked;
  };
}

const round = n => Math.round(n*1e5)/1e5;
export function measureSpacing(d) {
  if (!Array.isArray(d.persons) || !d.frames2?.length || d.pages)
    throw Error('Expected a standalone frames2 recording');
  const M = {np:d.persons.length};
  decodeTracks(M,d);
  const {np,ns,T,X,Y,FA,K,hz} = M, step = 1/hz, excluded = exclusions(d);
  if (!Number.isFinite(hz) || hz <= 0) throw Error('Invalid sample rate');
  const live = new Map(), longest = [], episodes = {sustained:0, passage:0, other:0};
  const byPosture = {upright:0, prone:0, mixed:0};
  let coverage = 0, people = 0, neighbours = 0, peak = 0, contact = 0, deep = 0, friendly = 0;
  let stationary = 0, sustained = 0, before = [];
  let travel = 0, reversals = 0, nearReversals = 0;
  function close(e, after) {
    const {i,j,first,last,seconds,still,rx,ry} = e;
    const a = after?.[i], b = after?.[j];
    const span = last-first;
    let kind = 'other';
    if (span >= 2-1e-6) {
      kind = 'sustained';
      sustained += seconds;
      if (still) stationary += seconds;
    } else if (a && b && rx != null && (a.x-b.x)*rx+(a.y-b.y)*ry < 0 &&
               Math.hypot(a.x-b.x-rx,a.y-b.y-ry) >= .4-1e-5) kind = 'passage';
    episodes[kind]++;
    longest.push({pair:[i,j],first,last,span_s:round(span),kind,still,
      peak_m:Math.round(e.peak*1000)/1000,peak_posture:e.posture,same_side:d.persons[i].side === d.persons[j].side});
    longest.sort((a,b) => b.span_s-a.span_s || b.peak_m-a.peak_m);
    if (longest.length > 3) longest.pop();
  }
  for (let s=0; s<ns; s++) {
    const t = T[s], past = s ? t-T[s-1] : 0, future = s+1<ns ? T[s+1]-t : 0;
    const weight = (Math.min(step,past)+Math.min(step,future))/2;
    coverage += weight;
    if (past > 1.5*step) {
      for (const e of live.values()) close(e);
      live.clear();
      before = [];
    }
    const blocked = excluded(t), now = [], grid = new Map();
    for (let j=0; j<np; j++) {
      const q = np*s+j, x = X[q], y = Y[q], k = K[q];
      const status = k>>2 & 3, out = k>>17 & 1, treating = (k>>10 & 7) === 5;
      if (blocked[j] || !Number.isFinite(x) || status >= 2 || out || treating) continue;
      people += weight;
      const b = now[j] = torso(x,y,FA[q],k & 3);
      b.near = 0;
      const prev = before[j];
      if (prev) {
        b.moveX = x-prev.x;
        b.moveY = y-prev.y;
        b.step = Math.hypot(b.moveX,b.moveY);
        travel += b.step;
        if (b.step >= .2-1e-5 && prev.step >= .2-1e-5 &&
            b.moveX*prev.moveX + b.moveY*prev.moveY < -.5*b.step*prev.step) {
          reversals++;
          if (prev.near) nearReversals++;
        }
      }
      // A 1 m grid covers both the density radius and the largest capsule pair (0.64 m).
      const cell = Math.floor(x)*1048576+Math.floor(y);
      for (let u=-1; u<=1; u++) for (let v=-1; v<=1; v++) {
        const bucket = grid.get(cell+u*1048576+v);
        if (!bucket) continue;
        for (const i of bucket) {
          const a = now[i], r2 = (a.x-x)**2+(a.y-y)**2;
          if (r2 > 1+1e-5) continue;
          neighbours += 2*weight;
          peak = Math.max(peak,++a.near,++b.near);
          if (r2 > .65**2) continue;
          const depth = penetration(a,b);
          if (depth > 1e-5) contact += weight;
          if (depth < .10-1e-5) continue;
          const posture = a.prone !== b.prone ? 'mixed' : a.prone ? 'prone' : 'upright';
          byPosture[posture] += weight;
          deep += weight;
          if (d.persons[i].side === d.persons[j].side) friendly += weight;
          const key = i*np+j;
          if (!live.has(key)) {
            const p = before[i], q = before[j];
            live.set(key,{i,j,first:t,a,b,seconds:0,peak:0,still:true,
              rx:p && q && p.x-q.x,ry:p && q && p.y-q.y});
          }
          const e = live.get(key);
          e.last = t;
          e.seconds += weight;
          if (depth > e.peak) { e.peak = depth; e.posture = posture; }
          if (Math.hypot(a.x-e.a.x,a.y-e.a.y) > .20001 || Math.hypot(x-e.b.x,y-e.b.y) > .20001)
            e.still = false;
        }
      }
      if (!grid.has(cell)) grid.set(cell,[]);
      grid.get(cell).push(j);
    }
    for (const [key,e] of live) if (e.last !== t) {
      close(e,now);
      live.delete(key);
    }
    before = now;
  }
  for (const e of live.values()) close(e);
  return {
    scenario:d.meta?.scenario ?? d.scenario, seed:d.meta?.seed, hz, track_err_m:d.meta?.track_err_m || 0,
    samples:ns, span_s:round(T[ns-1]-T[0]), covered_s:round(coverage), active_person_s:round(people),
    distance_m:round(travel), course_reversals:reversals, reversals_near_1m:nearReversals,
    reversals_per_100m:travel ? round(100*reversals/travel) : null,
    mean_neighbours_1m:people ? round(neighbours/people) : null, peak_neighbours_1m:peak,
    contact_pair_s:round(contact), deep_pair_s:round(deep),
    deep_per_100_person_s:people ? round(100*deep/people) : null,
    deep_same_side_s:round(friendly), deep_upright_s:round(byPosture.upright),
    deep_prone_s:round(byPosture.prone), deep_mixed_s:round(byPosture.mixed),
    sustained_pair_s:round(sustained), stationary_sustained_pair_s:round(stationary), episodes, longest
  };
}

if (import.meta.url === pathToFileURL(process.argv[1] || '').href) {
  const args = process.argv.slice(2), files = args.filter(a => a !== '--json');
  if (!files.length || args.includes('--help')) {
    console.log(help);
    if (!args.includes('--help')) process.exitCode = 1;
  } else {
    const results = files.map(file => {
      const raw = readFileSync(file);
      return {file,...measureSpacing(JSON.parse(raw[0] === 31 ? gunzipSync(raw) : raw))};
    });
    if (args.includes('--json')) console.log(JSON.stringify(results,null,2));
    else for (const r of results) {
      const {sustained,passage,other} = r.episodes;
      console.log(`${r.file}  ${r.hz} Hz  ${r.covered_s}/${r.span_s} s sampled  ${r.active_person_s} active person-s` +
        (r.track_err_m ? `  (thinned, ±${r.track_err_m} m per track)` : ''));
      console.log(`  Travel ${r.distance_m} m   course reversals ${r.course_reversals}   near others ${r.reversals_near_1m}`);
      console.log(`  Neighbours within 1 m   mean ${r.mean_neighbours_1m}   peak ${r.peak_neighbours_1m}`);
      console.log(`  Contact ${r.contact_pair_s} pair-s   deep ${r.deep_pair_s}   same side ${r.deep_same_side_s}` +
        `   upright ${r.deep_upright_s}   prone ${r.deep_prone_s}   mixed ${r.deep_mixed_s}`);
      console.log(`  Deep episodes   ${sustained} sustained (${r.sustained_pair_s} pair-s, ${r.stationary_sustained_pair_s} stationary)` +
        `   ${passage} possible passages   ${other} other`);
      for (const e of r.longest) console.log(`    #${e.pair.join(' / #')}   ${e.first}–${e.last} s   ${e.kind}   peak ${e.peak_m} m ${e.peak_posture}`);
    }
  }
}
