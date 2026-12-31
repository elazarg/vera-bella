// Frame: per-frame instance building and drawing.
import { BIO, LOOK, M, SCENE, Selection, TER, depthRange, playing, showMarkers, speed, tNow } from './state.js';
import { SIDES, TUNE } from './config.js';
import { bsearch, clamp, gauss, h2, lerp, mix3, smooth } from './math.js';
import { NERVE_DOT, footDepth } from './decode.js';
import { PS, cloudAt, lastBefore, personAt, sampleAt } from './query.js';
import { VP, cam, camF, camR, camU, resizeViewport, pixelsPerMetre, project, sunDir, sunOff, updateCamera } from './camera.js';
import { bindTracks, renderTracks } from './ground-tracks.js';
import { SHM, bindShadow, renderShadow, updateShadow } from './shadow.js';
import { AI, GAITS, NA, NCRAWL, NWALK, SPR, gaitPhase } from './sprites.js';
import { MSAA, PR, gl, glc } from './gl.js';
import { drawTerrain, groundZ } from './scene.js';
import { aboardAt, buildVehicles, drawVehicleMesh } from './vehicles.js';
import { engFrame } from './engineering.js';
import { buildHorses, drawHorseMesh, rideAt } from './horses.js';
import { lightFrame, rainFrame } from './weather.js';
import { FIG, beginFigures, drawFigures, pushFigure, uploadFigures } from './figures.js';
import { beliefView } from './beliefs.js';
import { dutyMasks } from './duty-kit.js';
import { careAt, carePoses, stagedLitters, stepBack, teamPoses } from './care.js';
import { flightAt } from './airlift.js';
import { buildAmbulance, drawAmbulance } from './air-ambulance.js';
import { beginLitters, drawLitters, pushLitter, uploadLitters } from './litter.js';

import { bindSurfaces, drawSky, haze } from './environment.js';
import { startExposure, particleDepth, finishExposure } from './lens.js';
import { people, mark as markField, resetMarks } from './field-markers.js';
import { drawGroundcover } from './groundcover.js';
import { proneFit } from './motion.js';
import { fittedHeading, travelState } from './locomotion.js';

const FX_SORT = [];

function weaponRate(p) { // rounds per second within a burst (decoration only)
  if (p.wclass === 'Gpmg') return /42|34/.test(p.weapon) ? 20 : 8;
  if (p.wclass === 'Lmg' || p.wclass === 'Smg') return 9;
  return 0;
}
function muzzleH(posture) { return posture === 2 ? 0.25 : posture === 1 ? 1.0 : 1.42; }

function figureScale() {
  if (TUNE.trueScale) return 1;
  const height = cam.field ? 1 : Math.cos(TUNE.pitch);
  return clamp(TUNE.minFigurePx/(1.8*height*cam.zoom),1,TUNE.maxFigureScale);
}

function buildFrame(studyFigures) {
  resetMarks();
  const helpers = !document.body.classList.contains('noui');
  const S = SCENE, t = tNow, [s0, s1, fr] = sampleAt(M, t);
  const sold = S.dyn.soldiers, dec = S.dyn.decals, add = S.dyn.fxAdd, alp = S.dyn.fxAlpha, lines = S.dyn.lines, scorch = S.dyn.scorch;
  sold.clear(); dec.clear(); add.clear(); alp.clear(); lines.clear(); scorch.clear();
  FX_SORT.length = 0; S.flash[3] = 0;
  lightFrame(t); // dawn or dusk changing over the battle (js/weather.js; meta.light.change)
  const A = S.atlas.items, k = figureScale(), E = LOOK.E, black = E.powder === 'black';
  const mist = S.mist ??= [];
  mist.length = 0;
  const reloads = S.reloads ??= new Map();
  reloads.clear();
  S.wallFit = -1;
  const mark = (x,y,z,r,opacity) => {
    const [sx,sy] = project(x,y,z);
    if (sx+r >= 0 && sx-r <= cam.W && sy+r >= 0 && sy-r <= cam.H)
      mist.push(sx,sy,r,clamp(opacity,0,1));
  };
  const effS = Math.pow(clamp(speed / 4, 1, 16), 0.75); // effects linger longer at high playback speeds so they stay visible
  const pxm = cam.zoom * Math.min(2, window.devicePixelRatio || 1); // device px per metre
  const wind = M.meta.wind || [0, 0];
  const sw = SPR.cw / SPR.ppm, shh = SPR.ch / SPR.ppm, sAnchor = SPR.anchor / SPR.ch;
  const SW = S.soldierCv.width, SHt = S.soldierCv.height;
  const st = { ...PS };
  const levels = S.levels ??= new Float32Array(M.np).fill(-1);
  const elapsed = t - S.poseTime;
  S.poseTime = t;
  M.screen = M.screen || new Float32Array(M.np * 3);
  // men at least TUNE.fig3dPx tall on screen are 3D figures; smaller, sprites (and dots)
  const fig3d = LOOK.fslot && 1.8 * (cam.field ? 1 : Math.cos(TUNE.pitch)) * cam.zoom * k >= TUNE.fig3dPx;
  // budget: only the TUNE.fig3dMax men nearest the middle of the view (by last frame's screen
  // positions) are 3D; the rest stay sprites. Figures cast into the shadow map only when few.
  const cxs = cam.W / 2, cys = cam.H / 2;
  let r3d2 = Infinity;
  if (fig3d && M.np > TUNE.fig3dMax) {
    const S = M.screen, d = FIG.dist = FIG.dist && FIG.dist.length === M.np ? FIG.dist : new Float32Array(M.np);
    for (let j = 0; j < M.np; j++) { const x = S[j * 3], y = S[j * 3 + 1]; d[j] = x > -80 && x < cam.W + 80 && y > -80 && y < cam.H + 120 ? (x - cxs) ** 2 + (y - cys) ** 2 : Infinity; }
    const srt = Float32Array.from(d).sort(); r3d2 = srt[TUNE.fig3dMax - 1];
  }
  const figCast = !(fig3d && r3d2 === Infinity && M.np > TUNE.figShadowMax) && (FIG.n || 0) <= TUNE.figShadowMax;
  beginFigures();
  if (studyFigures) studyFigures();
  beginLitters();
  const hasVeh = M.platforms && M.platforms.length > 0;
  const bv = beliefView(); // "as he believes" (js/beliefs.js): others where the selected man believes them, or not at all
  const kit = fig3d ? dutyMasks(M,t,bv) : null;
  const flight = !bv && M.airlift ? flightAt(M.airlift, t) : null;
  buildAmbulance(flight, M.airlift, t, groundZ, dec, A.shadow, SHM.on);
  const care = !bv && M.care?.length ? careAt(M.care, t) : null;
  const transfer = care ? new Map() : null;
  const passengers = care ? new Map() : null;
  const step = (i, state) => {
    const r = care?.released.get(i);
    if (r && !care.attached.has(r.patient) && (!care.carriers.has(i) || care.carriers.get(i) === r)) stepBack(M, r, state, t, k);
  };
  const floor = (x, y) => groundZ(x, y) - footDepth(x, y, 0, false);
  if (care && TUNE.fig3dPx < 9999 && cam.zoom * k >= 4) {
    const visible = c => {
      const [x, y] = project(c.x, c.y, groundZ(c.x, c.y));
      return x >= -100 && x <= cam.W + 100 && y >= -100 && y <= cam.H + 140;
    };
    const paired = new Set();
    for (const [patient, rows] of stagedLitters(M, t, care)) {
      if (flight?.onboard && M.airlift.patient === patient) continue;
      for (const r of rows) paired.add(r.carrier);
      const bodies = rows.map(r => personAt(M, r.carrier, s0, s1, fr, { ...PS }));
      if (!bodies.some(visible)) continue;
      const team = teamPoses(M, rows, bodies, t, k, floor);
      for (const [i, r] of rows.entries()) transfer.set(r.carrier, team.bearers[i]);
      passengers.set(patient, team.patient);
      if (flight?.load && M.airlift.patient === patient && team.litter) {
        // The practice platform lifts the level litter before translating
        // into the cabin. Both handles have already been released.
        const u = flight.load, slide = smooth(0.32, 1, u);
        const [x,y] = M.airlift.pad;
        for (const part of [team.patient, team.litter]) {
          part.x = lerp(part.x, x, slide);
          part.y = lerp(part.y, y, slide);
          part.z = lerp(part.z, groundZ(x,y) + 0.94, smooth(0, 0.32, u));
        }
      }
      if (team.litter) pushLitter(team.litter);
    }
    for (const [i, r] of care.carriers) {
      if (paired.has(i)) continue;
      const c = personAt(M, i, s0, s1, fr, st);
      step(i, c);
      if (!visible(c)) continue;
      const p = carePoses(M, r, c, t, k, floor);
      transfer.set(i, { carrier: p.carrier, face: p.face });
      passengers.set(r.patient, p);
    }
  }
  for (let i = 0; i < (studyFigures ? 0 : M.np); i++) {
    // The only full body in this view is the observer. Everyone else's
    // marker comes from an observation, even when in plain sight.
    if (bv && (bv.frozen || i !== bv.h)) { M.screen[i * 3] = M.screen[i * 3 + 1] = NaN; continue; }
    const P = M.persons[i]; personAt(M, i, s0, s1, fr, st);
    if ((M.airlift?.patient === i && t >= M.airlift.boarded) || st.x !== st.x) { M.screen[i * 3] = NaN; M.screen[i * 3 + 1] = NaN; continue; } // not on the field yet (waiting to arrive)
    if (care?.released.size) step(i, st);
    const attached = care?.attached.get(i);
    if (attached || passengers?.has(i)) {
      const p = passengers.get(i);
      if (p) {
        const tint = (helpers && i === Selection.id ? 1.25 : helpers && i === Selection.hover ? 1.12 : 1) * 0.9;
        pushFigure(LOOK.fslot[i], p.x, p.y, p.z, p.f, k, tint, 'carried', 0, 0, t, -1, (i * 0.618) % 7, 0, p.patient);
        const [x, y] = project(p.x, p.y, p.z);
        M.screen.set([x, y, 1], i * 3);
      } else {
        M.screen[i * 3] = NaN; M.screen[i * 3 + 1] = NaN;
      }
      continue;
    }
    if (hasVeh && aboardAt(i, t)) { M.screen[i * 3] = NaN; M.screen[i * 3 + 1] = NaN; continue; } // inside a vehicle (drawn with it)
    const carrying = transfer?.get(i);
    if (carrying?.x !== undefined) { st.x = carrying.x; st.y = carrying.y; }
    const z = groundZ(st.x, st.y), sc = project(st.x, st.y, z);
    // Keep projected coordinates for picking and level of detail. Outside a
    // generous margin, skip pose evaluation, decals and instance generation.
    const ppm = pixelsPerMetre(st.x,st.y,z);
    const pad = Math.max(100, ppm*k*3);
    if (!carrying && (sc[0] < -pad || sc[0] > cam.W+pad || sc[1] < -pad || sc[1] > cam.H+pad)) {
      levels[i] = -1;
      M.screen[i*3] = sc[0]; M.screen[i*3+1] = sc[1];
      continue;
    }
    let anim;
    const down = st.status >= 2;
    // firing: the last shot (or burst) of this man before t, and whether a round is leaving now
    const sb = M.shotsBy[i]; let lo = 0, hi = sb.length; while (lo < hi) { const m = (lo + hi) >> 1; if (sb[m] <= t) lo = m + 1; else hi = m; }
    let firing = false, recoil = false;
    if (lo > 0) {
      const age = t - sb[lo - 1], rate = weaponRate(P), n = M.roundsBy[i][lo - 1] - (lo > 1 ? M.roundsBy[i][lo - 2] : 0);
      firing = age < 1.6;
      recoil = rate ? age < n / rate && (age * rate) % 1 < 0.45 : age < 0.12 * effS;
    }
    const throwing = t - lastBefore(M.throwsBy[i], t) < 0.9 || st.busy === 4;
    // What the sim says he is doing (render/SCHEMA.md frames2): a man who moves is drawn in a gait,
    // whatever his status, so no static pose ever slides over the ground.
    const {post, pace, moving, stance} = travelState(st,M.K[s1*M.np+i]);
    const flatNow = post === 2 || (down && !moving);
    // a leg wound (the worst so far) makes him limp on that side; the pelvis counts for both legs
    let limp = '';
    if (moving && !flatNow) { let wa = 0; for (const w of M.woundsBy[i]) { if (w.t > t) break; if ((w.region >= 7 || w.region === 4) && w.ais > wa) { wa = w.ais; limp = w.region === 7 ? 'L' : w.region === 8 ? 'R' : (i & 1 ? 'L' : 'R'); } } }
    let gaitB = null;
    if (st.status === 3) anim = (i % 2) ? 'deadB' : 'deadA';
    else if (down && !moving) anim = 'hurt';
    else if (post === 2) { if (moving) gaitB = 'crawl'; else anim = 'prone'; }
    else if (moving) { const run = st.speed > 2.4 || (pace >= 3 && st.speed >= 2); gaitB = limp ? (run ? 'limprun' : 'limp') + limp : down ? 'stagger' : post === 1 || st.busy === 5 ? 'walk' : run ? 'run' : 'walk'; }
    else if (st.posture === 1 || st.busy === 5) anim = firing ? (recoil ? 'kneelFire' : 'kneelAim') : 'kneel';
    else anim = throwing ? 'throw' : firing ? (recoil ? 'fire' : 'aim') : 'idle';
    // a horseman: seated on his horse (js/horses.js draws it under him), raised by the seat
    const seat = M.hs ? rideAt(i, t, st).raise : 0;
    if (seat > 0) { gaitB = null; anim = firing ? (recoil ? 'fire' : 'aim') : 'idle'; }
    // gait frames step with the distance walked (sprites.js GAITS: stride, sprite cycle, limp)
    const gph = gaitB ? gaitPhase(gaitB, st.dist) : 0;
    if (gaitB) { const sc = GAITS[gaitB][1], n = sc === 'crawl' ? NCRAWL : NWALK; anim = sc + (((Math.floor(gph * n) % n) + n) % n); }
    let facing = st.f, fit = null;
    if (anim === 'prone' && !carrying && TER.walls.length) {
      fit = S.fitProne ??= proneFit(TER.walls);
      facing = fittedHeading(M,i,s0,s1,fr,fit);
      if (i === Selection.id && Math.abs(facing-st.f) > 1e-5) S.wallFit = i;
    }
    const rel = facing - cam.yaw; const fi = ((Math.round(rel / (Math.PI / 4)) % 8) + 8) % 8;
    const sel = helpers && i === Selection.id, hov = helpers && i === Selection.hover;
    // Only a recorded busy state earns a cue. Avoid revealing hidden people
    // or filling the overview with symbols at formation scale.
    if (st.busy === 1 && !down && (!bv || bv.h === i) && (sel || hov || (showMarkers && cam.zoom*k >= 22 && sc[0] >= 0 && sc[0] <= cam.W && sc[1] >= 0 && sc[1] <= cam.H))) {
      reloads.set(i,seat + k*(flatNow ? .5 : post === 1 ? 1.3 : 1.9));
    }
    const hl = sel ? 1.25 : hov ? 1.12 : 1, tr = st.status === 3 ? 0.74 : down ? 0.86 : 1; // the dead and the down a little darker
    const bias = (flatNow ? 0.7 : 0.25) * k;
    const dug = footDepth(st.x, st.y, flatNow ? 2 : post, down && !moving);
    const close = cam.field && TUNE.fig3dPx < 9999 && ppm*k > 45;
    const in3d = carrying || (fig3d && (close || (ppm*1.8*k >= TUNE.fig3dPx && sc[0] > -80 && sc[0] < cam.W + 80 && sc[1] > -80 && sc[1] < cam.H + 120 && (sc[0] - cxs) ** 2 + (sc[1] - cys) ** 2 <= r3d2)));
    const cls = st.status === 3 ? 4 : down && !moving ? 3 : stance;
    const target = Math.min(cls,2)*2;
    if (!in3d && !down && !seat && playing && levels[i] >= 0 && elapsed >= 0 && elapsed <= Math.max(.25,speed*.12)) {
      const delta = 4.5*elapsed/Math.min(2,Math.sqrt(Math.max(1,speed)));
      levels[i] += clamp(target-levels[i],-delta,delta);
      const mid = Math.round(levels[i]);
      if (mid !== target) anim = ['idle','lower','kneel','brace','prone'][mid];
    } else levels[i] = target;
    const idx = (LOOK.pslot[i] * NA + AI[anim]) * 8 + fi;
    const cx = (idx % SPR.cols) * SPR.cw, cy = Math.floor(idx / SPR.cols) * SPR.ch;
    if (carrying) {
      pushFigure(LOOK.fslot[i], st.x, st.y, floor(st.x, st.y), carrying.face, k, hl * tr, 'carry', 0, 0, t, -1, (i * 0.618) % 7, 0, carrying.carrier);
    } else if (in3d) { // a 3D figure (figures.js): feet on the floor of a cut if he is in one; the ground hides the rest
      facing = pushFigure(LOOK.fslot[i], st.x, st.y, z - dug + seat, facing, k, hl * tr, gaitB ? gaitB + '0' : seat > 0 && anim === 'idle' ? 'ride' : anim, gph, cls, t, i, (i * 0.618) % 7, kit?.get(i) || 0, null, st.busy === 1 && !down, seat > 0 ? -1 : s0, st.f, fit);
    } else if (dug > 0) {
      // In a cut: the figure stands on the floor or fire step and only the part above ground
      // shows (head and shoulders standing to fire; a helmet's crown when crouched).
      const figTop = SPR.anchor + (flatNow ? 0.35 : post === 1 ? 1.15 : 1.75) * SPR.ppm;
      const cut = Math.min(SPR.anchor + dug * SPR.ppm, figTop - 4);
      const f = 1 - cut / SPR.ch;
      sold.push(st.x, st.y, z, 0.08 * k, sw * k, shh * k * f, 0, 0, (cx + 0.5) / SW, (cy + 0.5) / SHt, (cx + SPR.cw - 0.5) / SW, (cy + SPR.ch - cut) / SHt, hl * tr, hl * tr, hl * tr * 0.97, 1);
    } else
    sold.push(st.x, st.y, z + seat, bias, sw * k, shh * k, sAnchor, 0, (cx + 0.5) / SW, (cy + 0.5) / SHt, (cx + SPR.cw - 0.5) / SW, (cy + SPR.ch - 0.5) / SHt, hl * tr, hl * tr, hl * tr * 0.97, 1);
    // shadow (on the floor of a cut when he is in one)
    const flat = flatNow;
    const shH = Math.max(0.1, (flat ? 0.25 : post === 1 ? 1.1 : 1.75) - dug);
    const sr = (flat ? 0.55 : 0.32) * k;
    if (!(in3d && SHM.on && figCast)) dec.push(st.x, st.y, z - dug, shH * k, sr, sr * (flat ? 0.75 : 0.9), 0, 0, A.shadow.u0, A.shadow.v0, A.shadow.u1, A.shadow.v1, 1, 1, 1, 0.55);
    // contact shadow under the man (and along a man lying down), so he sits on the ground
    if (!dug) { const cf = Math.cos(facing), sf = Math.sin(facing), la = (flat ? 0.75 : 0.26) * k, lb = (flat ? 0.3 : 0.22) * k, ofs = flat ? -0.25 * k : 0;
      dec.push(st.x + cf * ofs, st.y + sf * ofs, z, 0, cf * la, sf * la, -sf * lb, cf * lb, A.shadow.u0, A.shadow.v0, A.shadow.u1, A.shadow.v1, 1, 1, 1, 0.42); }
    if (st.status === 3 && !dug) { const r = 0.5 + 0.3 * h2(i, 3); scorch.push(st.x + Math.cos(st.f) * 0.3, st.y + Math.sin(st.f) * 0.3, z, 0, r, 0, 0, r * 0.8, A.scorch.u0, A.scorch.v0, A.scorch.u1, A.scorch.v1, 1.9, 0.8, 0.7, 0.3); }
    // side marker ring
    if (cam.field) {
      const h=flat ? .41 : post===1 ? 1.26 : 1.77;
      markField(people,i,P.side,st.x,st.y,z-dug+seat,h*k,(flat ? .86 : .34)*k,sel||hov,down,NERVE_DOT[st.nerve]);
    } else if (helpers && ((showMarkers && !down) || sel || hov)) {
      const c = SIDES[P.side % SIDES.length].marker, r = Math.max((sel ? 1.05 : flat ? 0.95 : 0.6) * k, (TUNE.trueScale ? (sel ? 10 : flat ? 8 : 6.5) : (sel ? 14 : flat ? 12 : 9)) / cam.zoom); // a prone man covers a small ring
      // at true scale, a man under ~7 px tall is shown as a small solid dot (screen-sized, not body-sized)
      const tiny = TUNE.trueScale && 1.8 * Math.cos(TUNE.pitch) * cam.zoom < 7 && !sel;
      if (tiny) { const rd = 5 / cam.zoom, lt = v => (v + (255 - v) * 0.45) / 255; dec.push(st.x, st.y, z, 0, rd, 0, 0, rd, A.dot.u0, A.dot.v0, A.dot.u1, A.dot.v1, lt(c[0]), lt(c[1]), lt(c[2]), hov ? 1 : st.lod ? 0.6 : 1); }
      else dec.push(st.x, st.y, z, 0, r, 0, 0, r, A.ring.u0, A.ring.v0, A.ring.u1, A.ring.v1, c[0] / 255, c[1] / 255, c[2] / 255, (sel || hov ? 1 : st.lod ? 0.65 : 0.86));
    }
    // nerve dot inside the ring (docs/10): gone to ground amber, falling back orange, routed red
    const nd = helpers && !down && (showMarkers || sel || hov) ? NERVE_DOT[st.nerve] : null;
    if (nd && !cam.field) { const rd = Math.max(0.28 * k, (TUNE.trueScale ? 2.2 : 4) / cam.zoom); dec.push(st.x, st.y, z, 0, rd, 0, 0, rd, A.dot.u0, A.dot.v0, A.dot.u1, A.dot.v1, nd[0], nd[1], nd[2], 0.9); }
    M.screen[i * 3] = sc[0]; M.screen[i * 3 + 1] = sc[1]; M.screen[i * 3 + 2] = flatNow ? 1 : 0;
  }
  // Trajectories and impacts are world events, never observation records.
  if (!bv) {
    // ---- shots: muzzle flashes, tracers, impact dust; black powder leaves a cloud per shot
    const win = 2.0 * effS;
    const sh = M.shots, k0 = bsearch(sh, 7, M.nShots, t - win), k1 = bsearch(sh, 7, M.nShots, t);
    const dustC = BIO.dust;
    const MC = M.mzCache || (M.mzCache = new Float32Array(M.nShots * 4).fill(NaN));
    const muzzle = (q, out) => { // muzzle position of shot q, at the scale the figure is drawn
      const o = q * 7, fx = sh[o + 2], fy = sh[o + 3], dx = sh[o + 4] - fx, dy = sh[o + 5] - fy, range = Math.hypot(dx, dy) || 1;
      if (Number.isNaN(MC[q * 4])) { // per shot, once: ground height, muzzle height above it, weapon reach
        const [a0, a1, af] = sampleAt(M, sh[o]), ps = personAt(M, sh[o + 1], a0, a1, af, st);
        const W = LOOK.slots[LOOK.pslot[sh[o + 1]]]?.W;
        MC[q * 4] = groundZ(fx, fy); MC[q * 4 + 1] = Math.max(0.1, muzzleH(ps.posture) - footDepth(ps.x, ps.y, ps.posture, ps.status >= 2));
        MC[q * 4 + 2] = !W ? 1 : W.kind === 1 ? 1.0 : W.kind === 2 ? 0.6 : 0.25 + W.len;
      }
      const reach = MC[q * 4 + 2] * k;
      out[0] = fx + dx / range * reach; out[1] = fy + dy / range * reach; out[2] = MC[q * 4] + MC[q * 4 + 1] * k;
      out[3] = dx / range; out[4] = dy / range; out[5] = range;
      return out;
    };
    const MZ = [0, 0, 0, 0, 0, 0];
    for (let q = k0; q < k1; q++) {
      const o = q * 7, ts = sh[o], who = sh[o + 1], ax = sh[o + 4], ay = sh[o + 5], n = sh[o + 6];
      const P = M.persons[who]; const rate = weaponRate(P);
      const [mx, my, mz, ux, uy, range] = muzzle(q, MZ);
      const az = groundZ(ax, ay) + 0.5;
      const rounds = Math.min(n, 30);
      for (let r = 0; r < rounds; r++) {
        const tr = ts + (rate ? r / rate : r * 0.05), age = t - tr;
        if (age < 0) continue;
        const seed = q * 131 + r;
        const fl = 0.07 * effS * (black ? 1.6 : 1);
        if (age < fl) { // light at the muzzle and a short cone along the bore
          const u = 1 - age / fl, fs = (black ? 2.2 : rate ? 1.5 : 1.1) * Math.max(1, k * 0.6) * (0.8 + 0.4 * h2(seed, 1));
          add.push(mx, my, mz, 0.5, fs, fs, 0.5, 0, A.flash.u0, A.flash.v0, A.flash.u1, A.flash.v1, 1, 0.92, 0.75, u);
          const cl = fs * (black ? 0.9 : 0.75);
          lines.push(mx + ux * cl, my + uy * cl, mz, Math.max(1.5, fs * 0.16 * pxm), mx, my, mz, 0, 1, 0.82, 0.5, 0.9 * u, 0, 0, 0, 0);
        }
        // jittered fall of shot around the aim point
        const jx = gauss(h2(seed, 2), h2(seed, 3)) * (0.5 + range * 0.006), jy = gauss(h2(seed, 4), h2(seed, 5)) * (0.5 + range * 0.006);
        const ix = ax + jx + ux * 2, iy = ay + jy + uy * 2;
        const flight = range / TUNE.bulletV;
        const bright = E.tracer && rate && (r % 4 === 0);
        if (age < flight) {
          const d = age * TUNE.bulletV, len = Math.min(d, bright ? 14 : 8);
          const hx = lerp(mx, ix, d / range), hy = lerp(my, iy, d / range), hz = lerp(mz, az, d / range);
          const txx = lerp(mx, ix, (d - len) / range), tyy = lerp(my, iy, (d - len) / range), tzz = lerp(mz, az, (d - len) / range);
          if (bright) { const c = P.side === 0 ? [1.0, 0.42, 0.22] : [1.0, 0.62, 0.3]; lines.push(txx, tyy, tzz, 2.2, hx, hy, hz, 0, c[0], c[1], c[2], 0.95, 0, 0, 0, 0); }
          else lines.push(txx, tyy, tzz, 1.2, hx, hy, hz, 0, 0.9, 0.88, 0.8, black ? 0.1 : 0.22, 0, 0, 0, 0);
        }
        const ia = age - flight;
        if (ia >= 0 && ia < 1.1 * effS && (rate === 0 || r % 2 === 0)) {
          const u = ia / (1.1 * effS), sz = (0.5 + 1.2 * Math.sqrt(u)) * Math.max(1, k * 0.5), gz = groundZ(ix, iy);
          FX_SORT.push([ix, iy, gz + 0.1 + u * 0.4, sz, 'puff' + (seed % 3), dustC, 0.55 * (1 - u)]);
          if (ia < 0.4) for (let j = 0; j < 2; j++) { // kicked-up clods
            const ang = h2(seed, 20 + j) * 6.283, v = 1.5 + 2 * h2(seed, 30 + j), vz = 2 + 3 * h2(seed, 40 + j);
            const zz = gz + vz * ia - 4.9 * ia * ia; if (zz < gz) continue;
            alp.push(ix + Math.cos(ang) * v * ia, iy + Math.sin(ang) * v * ia, zz, 0.2, 0.12 * Math.max(1, k * 0.5), 0.12 * Math.max(1, k * 0.5), 0.5, 0, A.dot.u0, A.dot.v0, A.dot.u1, A.dot.v1, 0.24, 0.2, 0.15, 0.9);
          }
        }
      }
      if (!black) { // smokeless powder: a faint wisp at the muzzle
        const age = t - ts, u = age / (0.9 * effS);
        if (u < 1) FX_SORT.push([mx + ux * 0.4, my + uy * 0.4, mz + u * 0.3, (0.4 + 0.9 * Math.sqrt(u)) * Math.max(1, k * 0.5), 'puff' + (q % 3), [205, 205, 200], (rate ? 0.22 : 0.15) * (1 - u)]);
      }
    }
    if (black && TUNE.smoke === 1) {
      // One short drifting mark per recent event. Long-lived recorded clouds
      // use the same composited layer, so a dense cluster cannot obscure a line.
      for (let q = bsearch(sh,7,M.nShots,t-20); q < k1; q++) {
        const age = t-sh[q*7], drift = age*.85;
        const x = sh[q*7+2], y = sh[q*7+3];
        mark(x+wind[0]*drift,y+wind[1]*drift,groundZ(x,y)+1+age*.08,
          Math.max(8,(1+Math.sqrt(age))*cam.zoom), .76*(1-age/20));
      }
    }
    if (black && TUNE.smoke === 2) { // black powder: every shot leaves a white cloud that billows forward, grows and drifts downwind
      const bw = 45, b0 = bsearch(sh, 7, M.nShots, t - bw), nW = k1 - b0, keep = Math.min(1, 500 / Math.max(1, nW)), grow = 1 / Math.sqrt(keep);
      for (let q = b0; q < k1; q++) {
        if (h2(q, 11) > keep) continue;
        const age = t - sh[q * 7];
        const [mx, my, mz, ux, uy] = muzzle(q, MZ);
        const fwd = 2.6 * (1 - Math.exp(-age * 2.5)), a = 0.42 * Math.exp(-age / 16) * Math.min(1, age * 14) * Math.min(1, (bw - age) / 6);
        for (let j = 0; j < 3; j++) {
          const r1 = h2(q, 50 + j), r2 = h2(q, 60 + j), sway = Math.sin(age * 0.4 + r1 * 6.283) * 0.3 * Math.sqrt(age);
          const x = mx + ux * fwd * (0.5 + 0.7 * r1) + wind[0] * age * 0.85 + (r2 - 0.5) * age * 0.25 - uy * sway;
          const y = my + uy * fwd * (0.5 + 0.7 * r1) + wind[1] * age * 0.85 + (r1 - 0.5) * age * 0.25 + ux * sway;
          const size = (1.0 + 4.2 * Math.sqrt(Math.min(age, 40) / 8)) * (0.75 + 0.5 * r2) * Math.min(2, grow) * Math.max(1, k * 0.4);
          FX_SORT.push([x, y, mz + Math.min(2.5, age * 0.07) + j * 0.15, size, 'puff' + ((q + j) % 3), [236, 236, 232], a]);
        }
      }
    }
    // ---- hits (dark puff at the man) and near misses (dust kicked up near him)
    for (const h of M.hits) {
      const age = t - h.t; if (age < 0 || age > 0.6 * effS) continue;
      const [a0, a1, af] = sampleAt(M, h.t); const ps = personAt(M, h.victim, a0, a1, af, st);
      FX_SORT.push([ps.x, ps.y, groundZ(ps.x, ps.y) + muzzleH(ps.posture) * 0.7, 0.7 * Math.max(1, k * 0.5), 'puff1', [110, 40, 32], 0.7 * (1 - age / (0.6 * effS))]);
    }
    const nn = M.near, n0 = bsearch(nn, 3, M.nNear, t - 0.9 * effS), n1 = bsearch(nn, 3, M.nNear, t);
    for (let q = n0; q < n1; q++) {
      const tn = nn[q * 3], v = nn[q * 3 + 1], miss = nn[q * 3 + 2]; if (miss > 6) continue;
      const age = t - tn, u = age / (0.9 * effS);
      const [a0, a1, af] = sampleAt(M, tn); const ps = personAt(M, v, a0, a1, af, st);
      const ang = h2(q, 7) * 6.283, x = ps.x + Math.cos(ang) * miss, y = ps.y + Math.sin(ang) * miss;
      FX_SORT.push([x, y, groundZ(x, y) + 0.1 + u * 0.3, (0.4 + 0.9 * Math.sqrt(u)) * Math.max(1, k * 0.5), 'puff' + (q % 3), dustC, 0.5 * (1 - u)]);
    }
    // ---- grenades in flight (with a shadow on the ground under them), smoke grenades emitting
    for (const g of M.grenades) {
      if (t < g.t || t > g.t + 8) continue;
      const det = M.booms.find(b => b.t >= g.t && b.t < g.t + 8 && Math.hypot(b.x - g.x, b.y - g.y) < 8);
      if (det && t >= det.t) continue;
      const [a0, a1, af] = sampleAt(M, g.t); const ps = personAt(M, g.who, a0, a1, af, st);
      const T = 1.1, u = clamp((t - g.t) / T, 0, 1);
      if (g.smoke && u >= 1) { // smoke pouring from the canister until the cloud takes over
        const age = t - g.t - T, gz = groundZ(g.x, g.y);
        if (age < 5) for (let j = 0; j < 4; j++) { const a2 = (age + j * 0.6) % 2.4; FX_SORT.push([g.x + wind[0] * a2 * 0.6, g.y + wind[1] * a2 * 0.6, gz + 0.3 + a2 * 0.7, 0.6 + a2 * 1.2, 'puff' + (j % 3), [230, 230, 226], 0.5 * (1 - a2 / 2.4) * Math.min(1, age * 3)]); }
        continue;
      }
      if (u >= 1 && !det) continue;
      const x = lerp(ps.x, g.x, u), y = lerp(ps.y, g.y, u), gz = groundZ(x, y), z = lerp(groundZ(ps.x, ps.y) + 1.8, groundZ(g.x, g.y) + 0.1, u) + Math.sin(u * Math.PI) * 5;
      const s = 0.28 * Math.max(1, k * 0.7);
      alp.push(x, y, z, 0.2, s, s, 0.5, 0, A.dot.u0, A.dot.v0, A.dot.u1, A.dot.v1, 0.18, 0.2, 0.14, 1);
      const r = s * 0.8; dec.push(x, y, gz, 0, r, 0, 0, r, A.shadow.u0, A.shadow.v0, A.shadow.u1, A.shadow.v1, 1, 1, 1, 0.45);
    }
    // ---- detonations: flash (which also lights the ground), shock ring, smoke column, clods, scorch
    for (const b of M.booms) {
      const age = t - b.t; if (age < 0) continue;
      const z = groundZ(b.x, b.y);
      scorch.push(b.x, b.y, z, 0, 2.4, 0, 0, 2.4, A.scorch.u0, A.scorch.v0, A.scorch.u1, A.scorch.v1, 1, 1, 1, Math.min(1, age * 4) * 0.8);
      if (age > 4 * effS) continue;
      const fl = 0.18 * effS;
      if (age < fl) {
        const u = age / fl, s = 7 * (0.6 + u);
        add.push(b.x, b.y, z + 0.6, 1, s, s, 0.5, 0, A.flash.u0, A.flash.v0, A.flash.u1, A.flash.v1, 1, 0.8, 0.5, 1 - u);
        if (1 - u > S.flash[3]) { S.flash[0] = b.x; S.flash[1] = b.y; S.flash[2] = z + 1.5; S.flash[3] = 1 - u; }
      }
      if (!cam.field && age < 0.4 * effS) { const u = age / (0.4 * effS), r = 1.5 + 11 * Math.sqrt(u); dec.push(b.x, b.y, z, 0, r, 0, 0, r, A.shock.u0, A.shock.v0, A.shock.u1, A.shock.v1, 0.9, 0.85, 0.75, 0.55 * (1 - u)); }
      for (let j = 0; j < 9; j++) { // dust and smoke column
        const u = age / (4 * effS), r1 = h2(j, Math.round(b.t * 10)), r2 = h2(j + 9, Math.round(b.t * 10));
        const ang = r1 * 6.283, rad = (0.5 + 2.5 * r2) * Math.sqrt(u);
        const x = b.x + Math.cos(ang) * rad + wind[0] * age * 0.3, y = b.y + Math.sin(ang) * rad + wind[1] * age * 0.3;
        const zz = z + 0.4 + (1 + 3 * r2) * Math.sqrt(u) + j * 0.2;
        const col = j < 3 ? [70, 60, 50] : mix3(dustC, [90, 84, 76], 0.5);
        FX_SORT.push([x, y, zz, (2 + 4 * Math.sqrt(u)) * (0.7 + 0.5 * r1), 'puff' + (j % 3), col, 0.75 * (1 - u) * Math.min(1, age * 10)]);
      }
      if (age < 1.2) for (let j = 0; j < 12; j++) { // thrown clods
        const r1 = h2(j, 77 + Math.round(b.t * 10)), ang = r1 * 6.283, v = 5 + 7 * h2(j, 5), vz = 4 + 8 * h2(j, 6);
        const x = b.x + Math.cos(ang) * v * age, y = b.y + Math.sin(ang) * v * age, zz = z + vz * age - 4.9 * age * age;
        if (zz < z) continue;
        const s = 0.18 + 0.2 * h2(j, 8);
        alp.push(x, y, zz, 0.3, s, s, 0.5, 0, A.dot.u0, A.dot.v0, A.dot.u1, A.dot.v1, 0.2, 0.17, 0.12, 1);
      }
    }
    // ---- smoke clouds: soft particles following the cloud's centre, spread and height
    const live = [];
    if (TUNE.smoke) for (const c of M.clouds) {
      const s = cloudAt(c,t);
      if (!s) continue;
      if (TUNE.smoke === 2) live.push([c,s]);
      else mark(s.x, s.y, groundZ(s.x,s.y)+s.h*.4, Math.max(9, 1.7*s.sig*cam.zoom),
        (.22 + .72*(1-Math.exp(-s.dep*.5)))*s.fade);
    }
    const budget = Math.min(1, 70 / Math.max(1, live.length)); // cap the particle count when many clouds are up
    for (const [c, s] of live) {
      const z0 = groundZ(s.x, s.y);
      const N = Math.max(5, Math.round(clamp(s.sig * 1.4 + 4, 6, 40) * budget));
      const dens = clamp(1 - Math.exp(-s.dep * 0.5), 0.12, 0.95) * s.fade;
      // 1 white phosphorus, 2 HC screen, 3 black powder (dense, a dirty white), 4 dust (the ground's own colour)
      const col = c.kind === 1 ? [246, 246, 244] : c.kind === 2 ? [205, 206, 200] : c.kind === 3 ? [214, 212, 204] : c.kind === 4 ? mix3(BIO.dust, [200, 190, 170], 0.3) : [228, 228, 224];
      for (let j = 0; j < N; j++) {
        const r1 = h2(c.id % 100000, j), r2 = h2(j, c.id % 7919), r3 = h2(j + 50, c.id % 104729);
        const ph = t * 0.15 + r3 * 6.283;
        const ox = gauss(r1, r2) * s.sig * 0.75 + Math.sin(ph) * s.sig * 0.15, oy = gauss(r2, r3) * s.sig * 0.75 + Math.cos(ph * 0.8) * s.sig * 0.15;
        const zz = z0 + 0.6 + r3 * Math.max(1, s.h) * 0.7;
        const size = Math.max(2, s.sig * (0.9 + 0.7 * r1)) * 1.3;
        FX_SORT.push([s.x + ox, s.y + oy, zz, size, 'puff' + (j % 3), col, dens * 0.5]);
      }
    }
  }
  const VC = { belief:bv, lines, dec, add, alp, fx: FX_SORT, A, effS, k, t, wind, markers: helpers && showMarkers, fig3d };
  buildVehicles(VC);
  if (!bv) { engFrame(VC); buildHorses(VC); }
  rainFrame(VC);
  // Keep the other effects (including rain) separate from atmospheric marks.
  // Compact before depth sorting so invisible particles cost no sort or upload.
  let kept = 0;
  for (const f of FX_SORT) {
    if (TUNE.smoke !== 2 && f[4].startsWith('puff') && (f[7] || Math.abs(f[5][0]-f[5][2]) < 55)) {
      if (TUNE.smoke) mark(f[0],f[1],f[2],f[3]*cam.zoom*.6,f[6]);
      continue;
    }
    const [sx,sy] = project(f[0],f[1],f[2]), pad = f[3]*pixelsPerMetre(f[0],f[1],f[2])*.5;
    // Inside a plume the nearest card would fill the frame, then disappear
    // at the camera plane. Thin that layer as it wraps around the camera.
    if (cam.field && pad>cam.focal*.68) f[6] *= smooth(.23,.74,cam.focal/(2*pad));
    if (f[6] > .001 && sx+pad >= 0 && sx-pad <= cam.W && sy+pad >= 0 && sy-pad <= cam.H) FX_SORT[kept++] = f;
  }
  FX_SORT.length = kept;
  // sort alpha particles back to front and append
  const depthOf = (x, y, z) => VP[2] * x + VP[6] * y + VP[10] * z;
  const nF = FX_SORT.length, dep = new Float32Array(nF), ord = new Uint32Array(nF);
  for (let j = 0; j < nF; j++) { const f = FX_SORT[j]; dep[j] = depthOf(f[0], f[1], f[2]); ord[j] = j; }
  ord.sort((a, b) => dep[b] - dep[a]);
  for (let j = 0; j < nF; j++) {
    const f = FX_SORT[ord[j]], u = A[f[4]];
    // i_s.w is zero for solid debris, -1 for smoke and the plume height
    // above local ground in metres for dust from the tracks.
    alp.push(f[0], f[1], f[2], 0, f[3], f[3], 0.5, f[7] ?? -1, u.u0, u.v0, u.u1, u.v1,
      f[5][0] / 222, f[5][1] / 222, f[5][2] / 222, clamp(f[6], 0, 1));
  }
  return bv;
}

function render(studyFigures) {
  const S = SCENE; if (!S) return;
  const dpr = Math.min(2, window.devicePixelRatio || 1);
  const W = glc.clientWidth, H = glc.clientHeight;
  if (glc.width !== Math.round(W * dpr) || glc.height !== Math.round(H * dpr)) { glc.width = Math.round(W * dpr); glc.height = Math.round(H * dpr); }
  if (cam.W !== W || cam.H !== H) resizeViewport(W,H);
  updateCamera();
  updateShadow();
  const bv = buildFrame(studyFigures);
  uploadFigures();
  uploadLitters();
  // sun shadow map: vehicles and men near the camera
  renderShadow(LM => {
    if (cam.field) {
      const p = PR.cut;
      gl.useProgram(p.p); gl.uniformMatrix4fv(p.u.u_vp,false,LM);
      gl.uniform1f(p.u.u_dz,0); gl.uniform1i(p.u.u_far,0);
      gl.bindVertexArray(S.walls.vao);
      gl.drawArrays(gl.TRIANGLES,0,S.walls.count);
    }
    let q = PR.meshDepth; gl.useProgram(q.p); gl.uniformMatrix4fv(q.u.u_vp, false, LM); drawVehicleMesh(q, true); if (!bv) drawHorseMesh(q, true); drawLitters(q, true); drawAmbulance(q, true);
    if (FIG.n <= TUNE.figShadowMax) { q = PR.figDepth; gl.useProgram(q.p); gl.uniformMatrix4fv(q.u.u_vp, false, LM); drawFigures(q); }
  });
  renderTracks();
  startExposure();
  gl.viewport(0, 0, glc.width, glc.height);
  const bg = BIO.bg; gl.clearColor(bg[0] / 255, bg[1] / 255, bg[2] / 255, 1); gl.clearDepth(1);
  gl.clearStencil(0); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT | gl.STENCIL_BUFFER_BIT);
  gl.enable(gl.DEPTH_TEST); gl.depthFunc(gl.LEQUAL); gl.depthMask(true); gl.disable(gl.BLEND); gl.disable(gl.CULL_FACE);
  drawSky();
  const dz = cam.field ? .000012 : 1 / depthRange;
  const sunCol = BIO.sun, amb = BIO.amb;
  // terrain
  let p = PR.terrain; gl.useProgram(p.p); bindSurfaces(p); bindTracks(p);
  gl.uniformMatrix4fv(p.u.u_vp, false, VP); gl.uniform1f(p.u.u_dz, dz);
  gl.uniform3fv(p.u.u_sun, sunDir); gl.uniform3fv(p.u.u_sunCol, sunCol); gl.uniform3fv(p.u.u_amb, amb);
  gl.uniform2f(p.u.u_size, TER.w, TER.h); gl.uniform2f(p.u.u_vegN, TER.nx, TER.ny); gl.uniform1f(p.u.u_cell, TER.cell);
  // Colour the scans for the region. Cultivation marks belong on temperate
  // farmland, away from woodland, the arid biomes and shell-churned mud.
  const farm = !BIO.rock && !BIO.mud && BIO.grassB[1]>90 && LOOK.E.year>=1750;
  gl.uniform4f(p.u.u_sward, ...(BIO.grassA.map((v,i)=>(v+BIO.grassB[i])/510)), +farm);
  gl.uniform1f(p.u.u_snow, BIO.snow); gl.uniform1f(p.u.u_zEx, TUNE.zEx); gl.uniform3fv(p.u.u_soil, BIO.soil.map(v => v / 255));
  gl.uniform4fv(p.u.u_rock, BIO.rock ? [...BIO.rock.map(v => v / 255), 1] : [0, 0, 0, 0]);
  gl.uniform4fv(p.u.u_flash, S.flash); haze(p); bindShadow(p);
  gl.uniform4f(p.u.u_relP, TUNE.hillshade ? clamp((0.6 - cam.zoom) / 0.4, 0, 1) : 0, 3, TUNE.contours ? 1 : 0, 0); // overview hillshade, contour lines (C)
  gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, S.albedo); gl.uniform1i(p.u.u_alb, 0);
  gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, S.veg); gl.uniform1i(p.u.u_veg, 1);
  gl.uniform4fv(p.u.u_cratM, !bv && S.craters ? S.craters.M : [0, 0, 1, 0]);
  drawTerrain(S.terrain, VP);
  const wallProg = () => {
    const q = PR.wall; gl.useProgram(q.p); bindSurfaces(q);
    gl.uniformMatrix4fv(q.u.u_vp, false, VP); gl.uniform3fv(q.u.u_sun, sunDir); gl.uniform3fv(q.u.u_sunCol, sunCol); gl.uniform3fv(q.u.u_amb, amb);
    gl.uniform1f(q.u.u_snow, BIO.snow); gl.uniform3fv(q.u.u_top, BIO.earthTop.map(v => v / 255)); haze(q); bindShadow(q);
  };
  const view = [-camF[0] * Math.cos(TUNE.pitch), -camF[1] * Math.cos(TUNE.pitch), Math.sin(TUNE.pitch)];
  const litProg = q => { // lit meshes: vehicles and 3D figures
    gl.useProgram(q.p); gl.uniformMatrix4fv(q.u.u_vp, false, VP); gl.uniform3fv(q.u.u_sun, sunDir); gl.uniform3fv(q.u.u_sunCol, sunCol); gl.uniform3fv(q.u.u_amb, amb);
    gl.uniform3fv(q.u.u_view, view); gl.uniform4fv(q.u.u_flash, S.flash); haze(q); bindShadow(q);
  };
  // dug positions: mark the visible mouths in the stencil, push depth back to the far plane
  // there, then draw the walls and floors below ground inside the marked pixels
  if (S.cuts) {
    const C = S.cuts, q = PR.cut; gl.useProgram(q.p);
    gl.uniformMatrix4fv(q.u.u_vp, false, VP); gl.uniform1f(q.u.u_dz, dz);
    gl.enable(gl.STENCIL_TEST); gl.colorMask(false, false, false, false); gl.bindVertexArray(C.mouth.vao);
    gl.depthMask(false); gl.stencilFunc(gl.ALWAYS, 1, 0xff); gl.stencilOp(gl.KEEP, gl.KEEP, gl.REPLACE); gl.uniform1i(q.u.u_far, 0);
    gl.drawArrays(gl.TRIANGLES, 0, C.mouthCount);
    gl.depthMask(true); gl.depthFunc(gl.ALWAYS); gl.stencilFunc(gl.EQUAL, 1, 0xff); gl.stencilOp(gl.KEEP, gl.KEEP, gl.KEEP); gl.uniform1i(q.u.u_far, 1);
    gl.drawArrays(gl.TRIANGLES, 0, C.mouthCount);
    gl.colorMask(true, true, true, true); gl.depthFunc(gl.LEQUAL);
    wallProg(); gl.bindVertexArray(C.inner.vao); gl.drawArrays(gl.TRIANGLES, 0, C.innerCount);
    gl.disable(gl.STENCIL_TEST);
  }
  // walls
  wallProg();
  gl.bindVertexArray(S.walls.vao); gl.drawArrays(gl.TRIANGLES, 0, S.walls.count);
  litProg(PR.mesh); drawAmbulance(PR.mesh); drawVehicleMesh(PR.mesh); if (!bv) drawHorseMesh(PR.mesh, false, BIO.dust.map(q => q / 255)); // vehicles: lit, shadowed meshes (models.js); horses (horses.js)
  drawLitters(PR.mesh);
  litProg(PR.fig); drawFigures(PR.fig); // men close up: 3D figures (figures.js)
  // ground decals: scorch, shadows, markers
  gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, S.atlasTex);
  p = PR.decal; gl.useProgram(p.p);
  gl.uniformMatrix4fv(p.u.u_vp, false, VP); gl.uniform1f(p.u.u_dz, dz); gl.uniform2fv(p.u.u_sunOff, sunOff); gl.uniform1i(p.u.u_tex, 0); gl.uniform1i(p.u.u_mode, 1);
  gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.depthMask(false);
  S.dyn.scorch.upload(); S.dyn.scorch.draw();
  gl.blendFuncSeparate(gl.ZERO, gl.ONE_MINUS_SRC_ALPHA, gl.ZERO, gl.ONE); // shadows darken only
  S.static.sh.draw(); if (!cam.field || !SHM.on) S.wallShadows.draw();
  // soldier shadows and markers share a batch: draw shadows (black tint) darkening, markers normal
  S.dyn.decals.upload();
  gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  S.dyn.decals.draw();
  gl.depthMask(true); gl.disable(gl.BLEND);
  drawGroundcover();
  // sprites (alpha to coverage)
  p = PR.sprite; gl.useProgram(p.p);
  gl.uniformMatrix4fv(p.u.u_vp, false, VP); gl.uniform3fv(p.u.u_R, camR); gl.uniform3fv(p.u.u_U, camU); gl.uniform1f(p.u.u_dz, dz); gl.uniform1i(p.u.u_tex, 0); gl.uniform1i(p.u.u_mode, 0);
  gl.uniform1i(p.u.u_msaa, MSAA ? 1 : 0); haze(p);
  gl.enable(gl.SAMPLE_ALPHA_TO_COVERAGE);
  S.static.sb.draw();
  gl.bindTexture(gl.TEXTURE_2D, S.soldierTex);
  S.dyn.soldiers.upload(); S.dyn.soldiers.draw();
  gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE);
  // Effects. Only smoke/dust has a fade distance. Chips, flashes, decals
  // and opaque sprites keep their usual depth test and coverage.
  const depth = FX_SORT.length && particleDepth();
  gl.bindTexture(gl.TEXTURE_2D, S.atlasTex);
  if (depth) {
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D,depth);
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(p.u.u_sceneZ,1);
    // A shallow line of sight traverses more of the dust at ground level.
    gl.uniform2f(p.u.u_soft,cam.near*cam.far/(cam.far-cam.near),3-2*Math.sin(TUNE.pitch));
  }
  gl.uniform1i(p.u.u_mode, depth ? 2 : 1);
  gl.enable(gl.BLEND); gl.depthMask(false);
  gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); S.dyn.fxAlpha.upload(); S.dyn.fxAlpha.draw();
  if (depth) {
    gl.uniform1i(p.u.u_mode,1);
    gl.uniform2f(p.u.u_soft,0,0);
    gl.uniform1i(p.u.u_sceneZ,0); // the atlas is a valid sampler when depth is unavailable
  }
  gl.blendFunc(gl.ONE, gl.ONE); S.dyn.fxAdd.upload(); S.dyn.fxAdd.draw();
  p = PR.line; gl.useProgram(p.p); gl.uniformMatrix4fv(p.u.u_vp, false, VP); gl.uniform2f(p.u.u_px, glc.width / 2, glc.height / 2);
  if (S.wireLines) { gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); S.wireLines.draw(); }
  S.dyn.lines.upload(); S.dyn.lines.draw();
  gl.depthMask(true); gl.disable(gl.BLEND); gl.bindVertexArray(null);
  finishExposure();
}

export { figureScale, render };
