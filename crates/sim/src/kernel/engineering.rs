//! Field engineering in the kernel (docs/20-obstacles-engineers.md): men caught in wire, wire
//! cut by hand, Bangalores placed and fired, shells cutting wire by chance, mines set off by
//! feet and tracks and their effects, lanes cleared by probe and detector, and what men learn of
//! mines and lanes by seeing signs, tape and blasts, or being told.
//!
//! Inert unless the world has engineering (`EngState::on`: a wire belt with a kind, a mine, an
//! engineer's tool, or a measured crossing): then movement and every other step are exactly as
//! before (the 1916 raid's plain belts keep their pass speed and nothing else).
use super::Sim;
use rb_core::body::Region;
use rb_core::c2::{Content, Received, Reception, Report};
use rb_core::engineering::*;
use rb_core::events::Event;
use rb_core::person::Posture;
use rb_core::ports::{Hit, Stimulus};
use rb_core::body::Mechanism;
use rb_core::world::{Sound, SoundKind};
use rb_core::{PersonId, Rng, Time, World, V2};
use std::collections::{HashMap, HashSet};

/// Ground a man presumes mined round a mine he saw or heard go off, or found: radius, m (grade D:
/// German fields laid mines 3-10 yd apart in rows 5-10 yd apart (TTT, El Alamein minefields), so
/// one mine means more within some tens of metres).
pub const SUSPECT_M: f64 = 20.0;
/// A mine going off is perceived (heard and felt, its cause plain) within this, m (grade D).
pub const BLAST_NEAR_M: f64 = 40.0;
/// ... and seen for what it is (a man thrown down with no shell coming in) within this, by day
/// with a clear line, m (grade D).
pub const BLAST_SEE_M: f64 = 150.0;
/// Warning signs and the fence of a marked field ("Achtung Minen", a skull, a single strand on
/// pickets) are read within this by day, m (grade D: a 30-40 cm board).
pub const SIGN_SEE_M: f64 = 60.0;
/// Height of a warning sign on its picket, m (grade D).
const SIGN_H_M: f64 = 1.0;
/// Mines laid on the surface (a road necklace) are seen for what they are within this by day, m
/// (grade D: a Teller mine is a 32 cm disc 8 cm high [TME]; on a road, from a tank's hatch or a
/// man standing, a few tens of metres. At La Fière on 6 June the lead tank "stopped at the line
/// of mines" and the second "wandered to the side of the causeway, trying to avoid the mines"
/// (Historynet, "Capturing the La Fière causeway", after Marshall's Night Drop): they were seen
/// in time to stop.)
pub const SURFACE_SEE_M: f64 = 40.0;
/// Height of a surface mine above the road, m (TME: the Teller 35 ~8 cm; grade B).
const SURFACE_H_M: f64 = 0.08;
/// Half width of the ground a driver keeps off round a row of mines he has seen, m (grade D).
const SURFACE_KEEP_M: f64 = 1.5;
/// A mate's Bangalore that failed is taken over by an engineer within this of it, m (grade D).
const MISFIRE_SEE_M: f64 = 30.0;
/// White tape of a lane is seen within this by day, m (grade D).
pub const TAPE_SEE_M: f64 = 50.0;
/// Least light (fraction of daylight) for the day ranges; below it they shrink with the light's
/// square root (rb-senses: sight ranges follow the light; grade T).
const DAY_LIGHT: f64 = 0.5;
/// How close to a belt's edge a man must be to start cutting or to place a Bangalore, m.
pub const AT_WIRE_M: f64 = 2.5;
/// A clearing man looks this far ahead of himself along his lane, m (a probe's reach, the
/// detector's head; grade D).
const CLEAR_AHEAD_M: f64 = 1.2;
/// A mined vehicle: chance one crewman is wounded (docs/13 §8: crew casualties rare, ~0.1-0.3
/// per mine hit; grade C/D).
const CREW_HIT_P: f64 = 0.2;
/// Engineers within this of a lane being cleared, idle and staying, are its party (markers,
/// lifters, relief; FM 5-31 1943 para 43.12: "one noncommissioned officer, eight prodders who
/// also mark mines found, and two lifters"), m (grade D).
const PARTY_M: f64 = 15.0;
/// Engineers of the clearing man's own unit count in its party within this of the lane (they
/// wait at their places in the unit's file or line for the lane, as relief, markers and
/// lifters), m (grade D: a file of ten at 3-4 m is 30-40 m long).
const PARTY_UNIT_M: f64 = 50.0;
/// Ambient light (fraction of daylight) at and below which work goes at its night factor: full
/// moonlight (rb-senses LIGHT_MOON) or darker; full day rate from `DAY_LIGHT`, linear between
/// (grade D for the interpolation).
const NIGHT_LIGHT: f64 = 0.125;
/// Perception of engineering cues every this many ticks (1 s at 0.1 s ticks).
const CUE_TICKS: u64 = 10;
/// A man taking up a lane left unfinished starts from its head when within this of it, m.
const TAKE_UP_AT_M: f64 = 2.0;
/// A lane left unfinished stays open to be taken up this long, s (grade D: after a quarter of an
/// hour with nobody of the party at it, the party is gone or has given it up).
pub const LEFT_OPEN_S: f64 = 900.0;

/// Kernel state of field engineering.
#[derive(Default)]
pub struct EngState {
    /// Anything to do (set once when the run starts).
    pub on: bool,
    /// Positions at the start of the tick (feet and tracks over mines).
    prev: Vec<V2>,
    prev_pl: Vec<V2>,
    /// (person, mine) and (platform, mine) passes already decided, and mines a clearing man has
    /// already looked at.
    rolled: HashSet<u64>,
    vrolled: HashSet<u64>,
    examined: HashSet<u64>,
    /// Bounding mines in the air: (burst time, mine, the man who set it off).
    bursts: Vec<(Time, usize, PersonId)>,
    /// Fields each side is known to believe in (for the log), [field][side].
    known: Vec<[bool; 4]>,
    /// Depth of a belt of a kind cut by shells so far, m, per strip of front one gap wide
    /// (key: belt << 32 | strip index), and strips already opened (`shell_cut`).
    shell_cut_m: HashMap<u64, f64>,
}

impl EngState {
    pub fn new(w: &World) -> EngState {
        let wire = w.terrain.obstacles.iter().any(|o| o.wire.is_some());
        EngState { on: wire || w.eng.active(), known: vec![[false; 4]; w.eng.fields.len()], ..Default::default() }
    }
}

fn key(a: usize, b: usize) -> u64 { (a as u64) << 32 | b as u64 }

/// The engineer part of a man's view of himself (`SelfView::eng`).
pub(super) fn view(w: &World, id: PersonId) -> EngView {
    let e = &w.eng;
    let i = id.0 as usize;
    if e.kit.is_empty() && e.work.is_empty() && e.caught_until.is_empty() { return EngView::default() }
    let bang = e.first(i, |k| matches!(k, ToolKind::Bangalore { .. }));
    EngView {
        cutters: e.count(i, |k| matches!(k, ToolKind::Cutters { .. })) > 0,
        bangalores: e.count(i, |k| matches!(k, ToolKind::Bangalore { .. })),
        bangalore_m: bang.map_or(0.0, |(_, t)| match t.kind { ToolKind::Bangalore { section_m, sections, .. } => section_m.v() * sections as f64, _ => 0.0 }),
        detector: e.count(i, |k| matches!(k, ToolKind::Detector { .. })) > 0,
        probe: e.count(i, |k| matches!(k, ToolKind::Probe { .. })) > 0,
        tape: e.count(i, |k| matches!(k, ToolKind::Tape)) > 0,
        engineer: w.person(id).billet.traits().engineer,
        work: e.work.get(i).copied().flatten().map(|x| x.view()),
        caught: e.caught_until.get(i).is_some_and(|&u| u > w.t),
        charge_fires_at: e.charges.iter().filter(|c| c.by == id && !c.failed).map(|c| c.fires).reduce(f64::min),
        // his own dud, or one beside him whose placer is down (he sees his mate hit; an engineer)
        failed_charge: e.charges.iter().find(|c| c.failed && (c.by == id || (w.person(id).billet.traits().engineer && !w.person(c.by).can_act() && w.person(id).pos.dist(c.at) < MISFIRE_SEE_M))).map(|c| c.at),
        take_up: if e.left.is_empty() { None } else { take_up(w, id) },
    }
}

/// May man `j` take up lane `l` (an able engineer of its side with no work of his own, within
/// the party's reach of the lane as cleared: `PARTY_UNIT_M` of his own unit, else `PARTY_M`)?
fn party_heir(w: &World, l: &LeftLane, j: usize) -> bool {
    let p = &w.persons[j];
    if p.side != l.side || !p.can_act() || p.is_casualty() || !p.billet.traits().engineer || p.id == l.by && !w.person(l.by).can_act() { return false }
    if w.eng.work.get(j).copied().flatten().is_some() { return false }
    let reach = if p.unit == l.unit { PARTY_UNIT_M } else { PARTY_M };
    rb_core::geom::point_segment(p.pos, l.a, l.b).0 <= reach
}

/// The lane man `id` is to take up (docs/20 §15): an open one his party left `take_up_s` ago or
/// more, of which he is the able heir nearest its head (ties: the lower id): (its head, where it
/// was going).
fn take_up(w: &World, id: PersonId) -> Option<(V2, V2)> {
    let i = id.0 as usize;
    let delay = if w.eng.take_up_s > 0.0 { w.eng.take_up_s } else { TAKE_UP_S };
    for l in w.eng.left.iter().filter(|l| !l.taken && w.t - l.t >= delay && w.t - l.t < LEFT_OPEN_S) {
        if !party_heir(w, l, i) { continue }
        let d = w.persons[i].pos.dist(l.b);
        let nearer = (0..w.persons.len()).any(|j| j != i && party_heir(w, l, j) && { let dj = w.persons[j].pos.dist(l.b); dj < d || dj == d && j < i });
        if !nearer { return Some((l.b, l.to)) }
    }
    None
}

impl Sim {
    fn eng_sizes(&mut self) {
        let n = self.w.persons.len();
        let e = &mut self.w.eng;
        if e.work.len() < n { e.work.resize(n, None); }
        if e.caught_until.len() < n { e.caught_until.resize(n, f64::NEG_INFINITY); }
        if e.kit.len() < n { e.kit.resize(n, Kit::default()); }
    }

    /// Before movement: where everyone is.
    pub(super) fn engineering_pre(&mut self) {
        if !self.eng.on { return }
        self.eng.prev.clear();
        self.eng.prev.extend(self.w.persons.iter().map(|p| p.pos));
        self.eng.prev_pl.clear();
        self.eng.prev_pl.extend(self.w.platforms.iter().map(|p| p.pos));
    }

    /// The speed limit of wire and engineer work on man `i` at `pos` heading `dir` at `v` m/s
    /// (`movement`). A plain belt holds him to its pass speed (as before); in a belt with a kind
    /// he may be caught (speed 0 until free); cutting, he goes through at the cutting rate;
    /// clearing a lane, at his tool's rate, stopped while he lifts a find.
    pub(super) fn eng_cap(&self, i: usize, pos: V2, dir: V2, mut v: f64, dt: f64) -> f64 {
        let e = &self.w.eng;
        let t = self.w.t;
        if e.caught_until.get(i).is_some_and(|&u| u > t) { return 0.0 }
        match e.work.get(i).copied().flatten() {
            Some(Work::Cut { belt, .. }) => {
                let o = &self.w.terrain.obstacles[belt as usize];
                if o.covers(pos) || o.covers(pos + dir * (v * dt)) {
                    let rate = e.first(i, |k| matches!(k, ToolKind::Cutters { .. })).map_or(1.0, |(_, t)| match t.kind { ToolKind::Cutters { rate } => rate.v(), _ => 1.0 });
                    let s_per_m = o.wire.map_or(60.0, |w| w.cut_s_per_m) / rate.max(0.05);
                    v = v.min(1.0 / s_per_m);
                }
                return v
            }
            Some(Work::Clear { start, tool, lift_until, .. }) => {
                if lift_until > t { return 0.0 }
                // the lane goes forward at the party's area rate (docs/20 §10): a tool's, or a
                // man's bayonet (no tool: alone)
                let light = self.w.light.ambient;
                let speed = match tool.map(|k| e.tools[k as usize].kind) {
                    Some(ToolKind::Detector { lane_m, work, .. } | ToolKind::Probe { lane_m, work, .. }) => {
                        let men = if work.party_max > 1 { self.lane_party(i, start, pos, work.party_max) } else { 1 };
                        work.lane_mps(lane_m.v(), men, light, NIGHT_LIGHT, DAY_LIGHT)
                    }
                    _ => PROBE.lane_mps(PROBE_LANE_M, 1, light, NIGHT_LIGHT, DAY_LIGHT),
                };
                v = v.min(speed);
            }
            Some(Work::Place { .. } | Work::Reprime { .. }) => return 0.0,
            None => {}
        }
        let tr = &self.w.terrain;
        if !tr.obstacles.is_empty() {
            if let Some(cap) = tr.obstacle_speed(pos).or_else(|| tr.obstacle_speed(pos + dir * (v * dt))) { v = v.min(cap); }
        }
        v
    }

    /// The party at man `i`'s lane (docs/20 §11): himself and the able engineers of his side
    /// within `PARTY_M` of the lane cleared so far (from `start` to `pos`), or within
    /// `PARTY_UNIT_M` of it if of his own unit, who have no engineer work of their own and are
    /// not going anywhere (the markers, lifters and relief of the manuals' lane party, FM 5-31
    /// 1943 para 43.12), at most `max`.
    fn lane_party(&self, i: usize, start: V2, pos: V2, max: u32) -> u32 {
        let me = &self.w.persons[i];
        let mut n = 1u32;
        for (j, p) in self.w.persons.iter().enumerate() {
            if n >= max { break }
            if j == i || p.side != me.side || !p.can_act() || p.is_casualty() || !p.billet.traits().engineer { continue }
            if self.w.eng.work.get(j).copied().flatten().is_some() || p.move_to.is_some_and(|m| m.dist(p.pos) > 1.0) { continue }
            let reach = if p.unit == me.unit { PARTY_UNIT_M } else { PARTY_M };
            if rb_core::geom::point_segment(p.pos, start, pos).0 <= reach { n += 1; }
        }
        n
    }

    /// An engineer act (`Act::Engineer`): checked, then begun.
    pub(super) fn engineer_act(&mut self, who: PersonId, a: EngAct) {
        if !self.eng.on { self.refuse(who, "no engineering here"); return }
        self.eng_sizes();
        let i = who.0 as usize;
        let t = self.w.t;
        let pos = self.w.person(who).pos;
        let near_belt = |w: &World| -> Option<usize> {
            w.terrain.obstacles.iter().enumerate().filter(|(_, o)| o.hinders(pos) || (o.covers_within(pos, AT_WIRE_M) && !o.in_gap(pos)))
                .map(|(k, o)| (k, o.frame(pos).1.abs())).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(k, _)| k)
        };
        match a {
            EngAct::Stop => {
                if let Some(Work::Clear { start, to, tool, detector, .. }) = self.w.eng.work[i] { self.leave_lane(i, start, to, tool, detector); }
                self.w.eng.work[i] = None;
            }
            EngAct::Cut { to } => {
                if self.w.eng.count(i, |k| matches!(k, ToolKind::Cutters { .. })) == 0 { self.refuse(who, "no wire cutters"); return }
                let Some(b) = near_belt(&self.w) else { self.refuse(who, "not at the wire"); return };
                let o = &self.w.terrain.obstacles[b];
                let along = o.frame(pos).0.clamp(0.0, o.len());
                // the far side, straight across the belt from where he is
                let side = if o.frame(to).1 != 0.0 { o.frame(to).1.signum() } else { -o.frame(pos).1.signum() };
                let exit = o.a + o.dir() * along + o.dir().perp() * (side * (0.5 * o.depth_m + 1.0));
                self.w.eng.work[i] = Some(Work::Cut { belt: b as u16, to: exit, along });
                let p = self.w.person_mut(who);
                p.move_to = Some(exit);
                p.pace = rb_core::person::Pace::Walk;
                p.posture = Posture::Kneeling;
                self.w.eng.log.push(EngLog::Work { t, who, what: "cut", start: true, at: pos });
            }
            EngAct::PlaceBangalore { to } => {
                let Some((tool, _)) = self.w.eng.first(i, |k| matches!(k, ToolKind::Bangalore { .. })) else { self.refuse(who, "no Bangalore"); return };
                let Some(b) = near_belt(&self.w) else { self.refuse(who, "not at the wire"); return };
                let ToolKind::Bangalore { place_s, .. } = self.w.eng.tools[tool as usize].kind else { return };
                self.w.eng.work[i] = Some(Work::Place { belt: b as u16, to, tool, until: t + place_s.v() });
                let p = self.w.person_mut(who);
                p.move_to = None;
                p.posture = Posture::Prone;
                self.w.eng.log.push(EngLog::Work { t, who, what: "place", start: true, at: pos });
            }
            EngAct::Reprime => {
                let Some(c) = self.w.eng.charges.iter().find(|c| c.failed && c.at.dist(pos) <= AT_WIRE_M) else { self.refuse(who, "no failed Bangalore here"); return };
                let ToolKind::Bangalore { reprime_s, .. } = self.w.eng.tools[c.tool as usize].kind else { return };
                let at = c.at;
                self.w.eng.work[i] = Some(Work::Reprime { at, until: t + reprime_s.v() });
                let p = self.w.person_mut(who);
                p.move_to = None;
                p.posture = Posture::Prone;
                self.w.eng.log.push(EngLog::Work { t, who, what: "reprime", start: true, at: pos });
            }
            EngAct::Probe { to } | EngAct::Sweep { to } => {
                // (a casualty lies where he is: the work would end at once, docs/20 §4)
                if self.w.person(who).is_casualty() { self.refuse(who, "too badly hurt to clear"); return }
                let detector = matches!(a, EngAct::Sweep { .. });
                let tool = if detector { self.w.eng.first(i, |k| matches!(k, ToolKind::Detector { .. })) } else { self.w.eng.first(i, |k| matches!(k, ToolKind::Probe { .. })) }.map(|(k, _)| k);
                // at the head of a lane his party left unfinished: he goes on with it, from where it
                // began, with the party's tool and method (docs/20 §15)
                let side = self.w.person(who).side;
                let heir = self.w.eng.left.iter().position(|l| !l.taken && l.side == side && l.b.dist(pos) <= TAKE_UP_AT_M && t - l.t < LEFT_OPEN_S);
                // (toward where the lane was going: a man who came to its head on his own way and
                // froze there would probe his way out, back down it)
                let (start, tool, detector, to) = match heir {
                    Some(k) => { let l = &mut self.w.eng.left[k]; l.taken = true; (l.a, l.tool.or(tool), l.detector, l.to) }
                    None => (pos, tool, detector, to),
                };
                if detector && tool.is_none() { self.refuse(who, "no mine detector"); return }
                self.w.eng.work[i] = Some(Work::Clear { start, to, tool, detector, lift_until: f64::NEG_INFINITY });
                let p = self.w.person_mut(who);
                p.move_to = Some(to);
                p.pace = if detector { rb_core::person::Pace::Walk } else { rb_core::person::Pace::Crawl };
                p.posture = if detector { Posture::Standing } else { Posture::Prone };
                self.w.eng.log.push(EngLog::Work { t, who, what: if detector { "sweep" } else { "probe" }, start: true, at: pos });
            }
        }
    }

    /// Reports of mines and lanes reaching a man (`deliver`): what he is told he believes.
    pub(super) fn eng_deliver(&mut self, to: PersonId, r: &Received) {
        if r.msg.sender == to || r.msg.sender_side != self.w.person(to).side { return }
        let t = self.w.t;
        if r.quality == Reception::Garbled {
            // a shout he could not make out, right after a blast he perceived himself: he takes it
            // for "Mines!" (his ears ringing; drill-mine-blunder: every man within earshot shouted
            // after each blast, the first shout drowned by the blast's noise)
            if matches!(r.msg.content, Content::Report(Report::Mines { .. })) {
                for m in self.w.person_mut(to).belief.mines.iter_mut().filter(|m| m.cue == MineCue::Blast && t - m.at < 10.0) { m.cue = MineCue::Told; }
            }
            return
        }
        match r.understood {
            Content::Report(Report::Mines { at, r_m }) => {
                let b = &mut self.w.person_mut(to).belief;
                match b.mines.iter_mut().find(|m| m.a.dist(at) < 5.0 && m.half_w >= r_m * 0.5) {
                    // he knew it himself: now he knows it has been shouted (he need not shout it)
                    Some(m) => { if matches!(m.cue, MineCue::Blast | MineCue::Found) { m.cue = MineCue::Told; } }
                    None => { b.mines.push(MineMark { a: at, b: at, half_w: r_m, at: t, cue: MineCue::Told, at_only: false }); self.wake[to.0 as usize] = true; }
                }
            }
            Content::Report(Report::Lane { a, b, half_w }) => {
                let bl = &mut self.w.person_mut(to).belief;
                if !bl.lanes.iter().any(|l| l.a.dist(a) < 2.0 && l.b.dist(b) < 2.0) { bl.lanes.push(LaneMark { a, b, half_w, at: t }); self.wake[to.0 as usize] = true; }
                // what the teller knows of the wire (its gaps) he now knows (believed maps)
                if let Some(bm) = self.believed.as_mut() { let k = bm.known(r.msg.sender.0 as usize); bm.credit(to.0 as usize, k); }
            }
            _ => {}
        }
    }

    /// One tick of field engineering (after movement and detonations).
    pub(super) fn engineering(&mut self, dt: f64) {
        if !self.eng.on { return }
        self.eng_sizes();
        let t = self.w.t;
        let tick = self.w.tick;
        let mut rng = Rng::stream(self.w.seed, &[rb_core::rng::tag::MOVEMENT, 0xE161, tick]);
        self.wire_step(dt, &mut rng);
        self.work_step(&mut rng);
        if !self.w.eng.mines.is_empty() { self.mines_step(&mut rng); }
        self.charges_step(&mut rng);
        let due: Vec<(Time, usize, PersonId)> = self.eng.bursts.iter().copied().filter(|b| b.0 <= t).collect();
        if !due.is_empty() {
            self.eng.bursts.retain(|b| b.0 > t);
            for (_, m, by) in due {
                let ty = &self.w.eng.mine_types[self.w.eng.mines[m].ty as usize];
                if let Some(mu) = ty.munition { let at = self.w.eng.mines[m].pos; self.eng_burst(at, mu, by, &mut rng); }
            }
        }
        if tick % CUE_TICKS == 0 { self.cues(); }
        self.crossing();
    }

    /// Men in wire: held upright, caught by chance per metre crossed, freed after a while.
    fn wire_step(&mut self, _dt: f64, rng: &mut Rng) {
        let t = self.w.t;
        if self.w.terrain.obstacles.iter().all(|o| o.wire.is_none()) { return }
        for i in 0..self.w.persons.len() {
            let p = &self.w.persons[i];
            if !p.can_act() || self.w.aboard_of(p.id).is_some() { continue }
            let Some(o) = self.w.terrain.obstacles.iter().find(|o| o.wire.is_some() && o.hinders(p.pos)) else { continue };
            let spec = o.wire.unwrap();
            let working = matches!(self.w.eng.work[i], Some(Work::Cut { .. } | Work::Place { .. }));
            // in uncut wire a man stands to pick his way through, hands on the wire (cutters kneel)
            if !working && p.posture != Posture::Standing && !p.is_casualty() { self.w.persons[i].posture = Posture::Standing; }
            if working { continue }
            let moved = self.eng.prev.get(i).map_or(0.0, |q| q.dist(self.w.persons[i].pos));
            if moved <= 1e-6 || self.w.eng.caught_until[i] > t { continue }
            let p_catch = 1.0 - (-spec.catch_per_m * moved).exp();
            if rng.chance(p_catch) {
                let until = t + spec.free_s * -(1.0 - rng.f64()).max(1e-9).ln();
                self.w.eng.caught_until[i] = until;
                let at = self.w.persons[i].pos;
                self.w.eng.log.push(EngLog::Caught { t, who: PersonId(i as u32), at, until });
                self.w.eng.summary.caught += 1;
            }
        }
    }

    /// Work in progress: cutting (the lane opens when he is through), placing a Bangalore (lit
    /// when placed), clearing (finds ahead, the lane when he arrives).
    fn work_step(&mut self, rng: &mut Rng) {
        let t = self.w.t;
        for i in 0..self.w.persons.len() {
            let Some(work) = self.w.eng.work[i] else { continue };
            let who = PersonId(i as u32);
            let p = &self.w.persons[i];
            if !p.can_act() || p.is_casualty() {
                if let Work::Clear { start, to, tool, detector, .. } = work { self.leave_lane(i, start, to, tool, detector); }
                self.w.eng.work[i] = None;
                continue
            }
            match work {
                Work::Cut { belt, to, along } => {
                    if p.move_to != Some(to) && p.pos.dist(to) > 0.6 { self.w.eng.work[i] = None; continue }
                    if p.posture != Posture::Kneeling { self.w.persons[i].posture = Posture::Kneeling; }
                    let o = &self.w.terrain.obstacles[belt as usize];
                    let pos = self.w.persons[i].pos;
                    if !o.covers(pos) && o.frame(pos).1.signum() == o.frame(to).1.signum() {
                        let width = o.wire.map_or(1.0, |w| w.lane_m);
                        self.open_gap(belt as usize, along, width, "cutters");
                        self.w.eng.work[i] = None;
                        self.w.eng.log.push(EngLog::Work { t, who, what: "cut", start: false, at: pos });
                    }
                }
                Work::Place { belt, to, tool, until } => {
                    if p.posture != Posture::Prone { self.w.persons[i].posture = Posture::Prone; }
                    if t < until { continue }
                    let ToolKind::Bangalore { section_m, sections, fuse_s, .. } = self.w.eng.tools[tool as usize].kind else { continue };
                    let o = &self.w.terrain.obstacles[belt as usize];
                    let pos = self.w.persons[i].pos;
                    let (s, _) = o.frame(pos);
                    let s = s.clamp(0.0, o.len());
                    let side = if o.frame(to).1 != 0.0 { o.frame(to).1.signum() } else { -o.frame(pos).1.signum() };
                    let near = o.a + o.dir() * s - o.dir().perp() * (side * 0.5 * o.depth_m);
                    let far = o.a + o.dir() * s + o.dir().perp() * (side * 0.5 * o.depth_m);
                    let length_m = section_m.v() * sections as f64;
                    let fires = t + fuse_s.v();
                    self.w.eng.charges.push(Charge { at: near, to: far, length_m, fires, by: who, tool, belt, failed: false });
                    self.w.eng.use_one(i, tool);
                    self.w.eng.log.push(EngLog::Charge { t, at: near, to: far, who, fires });
                    self.w.eng.work[i] = None;
                }
                Work::Reprime { at, until } => {
                    if p.posture != Posture::Prone { self.w.persons[i].posture = Posture::Prone; }
                    if t < until { continue }
                    let pos = self.w.persons[i].pos;
                    if let Some(k) = self.w.eng.charges.iter().position(|c| c.failed && c.at == at) {
                        let ToolKind::Bangalore { fuse_s, .. } = self.w.eng.tools[self.w.eng.charges[k].tool as usize].kind else { continue };
                        let c = &mut self.w.eng.charges[k];
                        c.failed = false;
                        c.fires = t + fuse_s.v();
                        c.by = who;
                        let (a, b, f) = (c.at, c.to, c.fires);
                        self.w.eng.log.push(EngLog::Charge { t, at: a, to: b, who, fires: f });
                    }
                    self.w.eng.work[i] = None;
                    self.w.eng.log.push(EngLog::Work { t, who, what: "reprime", start: false, at: pos });
                }
                Work::Clear { start, to, tool, detector, lift_until } => {
                    if p.move_to != Some(to) && p.pos.dist(to) > 1.0 { self.leave_lane(i, start, to, tool, detector); self.w.eng.work[i] = None; self.w.eng.log.push(EngLog::Work { t, who, what: "clear", start: false, at: self.w.persons[i].pos }); continue }
                    let want = if detector { Posture::Standing } else { Posture::Prone };
                    if p.posture != want { self.w.persons[i].posture = want; }
                    if lift_until > t { continue }
                    // (a probe or a method by hand: a mine with a cue a hand finds, prongs or a trip
                    // wire, with its own chance, docs/20 §15; a detector: by its metal)
                    let (lane, p_metal, p_other, p_cue, lift_s) = match tool.map(|k| self.w.eng.tools[k as usize].kind) {
                        Some(ToolKind::Detector { lane_m, p_metal, p_other, lift_s, .. }) => (lane_m.v(), p_metal.v(), p_other.v(), None, lift_s.v()),
                        Some(ToolKind::Probe { lane_m, p_find, p_cue, lift_s, .. }) => (lane_m.v(), p_find.v(), p_find.v(), Some(p_cue.v()), lift_s.v()),
                        _ => (PROBE_LANE_M, PROBE_FIND_P, PROBE_FIND_P, None, PROBE_LIFT_S),
                    };
                    // the party's lifters take what the prodder finds and marks (FM 5-31 1943 para
                    // 43.12): the lift is inside the party rate; a man alone lifts it himself
                    // (docs/42 §26.4 rule 3)
                    let party_max = match tool.map(|k| self.w.eng.tools[k as usize].kind) { Some(ToolKind::Detector { work, .. } | ToolKind::Probe { work, .. }) => work.party_max, _ => 1 };
                    let pos = self.w.persons[i].pos;
                    let alone = party_max <= 1 || self.lane_party(i, start, pos, 2) < 2;
                    let dir = (to - start).norm();
                    let ahead = pos + dir * CLEAR_AHEAD_M;
                    for m in 0..self.w.eng.mines.len() {
                        let mi = self.w.eng.mines[m];
                        if mi.state != MineState::Live || mi.pos.dist(pos) > CLEAR_AHEAD_M + lane { continue }
                        let (d, u) = rb_core::geom::point_segment(mi.pos, pos, ahead);
                        if d > 0.5 * lane || u <= 0.0 { continue }
                        if !self.eng.examined.insert(key(i, m)) { continue }
                        let mt = &self.w.eng.mine_types[mi.ty as usize];
                        let p = match p_cue { Some(c) if mt.cue => c, _ => if mt.metal { p_metal } else { p_other } };
                        if rng.chance(p) {
                            self.w.eng.mines[m].state = MineState::Lifted;
                            self.w.eng.log.push(EngLog::MineFound { t, at: mi.pos, who });
                            self.w.eng.summary.mines_found += 1;
                            if alone { if let Some(Work::Clear { lift_until, .. }) = self.w.eng.work[i].as_mut() { *lift_until = t + lift_s; } }
                            let at_only = self.w.eng.fields.get(mi.field as usize).is_some_and(|f| f.at_only);
                            let b = &mut self.w.persons[i].belief;
                            if !b.mines.iter().any(|x| x.covers(mi.pos)) { b.mines.push(MineMark { a: mi.pos, b: mi.pos, half_w: SUSPECT_M, at: t, cue: MineCue::Found, at_only }); }
                            break
                        }
                    }
                    let p = &self.w.persons[i];
                    if p.pos.dist(to) <= 0.8 {
                        let width = lane;
                        // a lane for others only when an engineer cleared it (the breach); an
                        // ordinary man who probed his own way off mined ground knows his path, and
                        // that is all (docs/20 §4)
                        if p.billet.traits().engineer {
                            // taped if he carries tape, or the man whose lane he took up did
                            let marked = self.w.eng.count(i, |k| matches!(k, ToolKind::Tape)) > 0
                                || self.w.eng.left.iter().any(|l| l.taken && l.a == start && self.w.eng.count(l.by.0 as usize, |k| matches!(k, ToolKind::Tape)) > 0);
                            let side = p.side;
                            self.w.eng.lanes.push(Lane { a: start, b: to, width_m: width, side, t, marked, by: who });
                            self.w.eng.log.push(EngLog::Lane { t, a: start, b: to, width_m: width, side, marked });
                            self.w.eng.summary.lanes += 1;
                            self.w.eng.summary.first_lane_s.get_or_insert(t);
                        }
                        self.w.eng.work[i] = None;
                        self.w.persons[i].belief.lanes.push(LaneMark { a: start, b: to, half_w: 0.5 * width, at: t });
                    }
                }
            }
        }
    }

    /// The lane man `i` was clearing from `start` toward `to` is left unfinished (he fell, broke
    /// or went): if he is an engineer (a breach, not a man probing his own way off mined ground),
    /// it is the party's to take up (`LeftLane`, docs/20 §15), and he and the men of his side
    /// within the party's reach know the lane as cleared so far (they watched it made).
    fn leave_lane(&mut self, i: usize, start: V2, to: V2, tool: Option<u16>, detector: bool) {
        let p = &self.w.persons[i];
        if !p.billet.traits().engineer { return }
        let (b, side, unit, who, t) = (p.pos, p.side, p.unit, p.id, self.w.t);
        let lane = match tool.map(|k| self.w.eng.tools[k as usize].kind) {
            Some(ToolKind::Detector { lane_m, .. } | ToolKind::Probe { lane_m, .. }) => lane_m.v(),
            _ => PROBE_LANE_M,
        };
        // (only the part of the lane on his way to `to`: the head is where he lay)
        self.w.eng.left.push(LeftLane { a: start, b, to, tool, detector, by: who, side, unit, t, taken: false });
        let mark = LaneMark { a: start, b, half_w: 0.5 * lane, at: t };
        for j in 0..self.w.persons.len() {
            let q = &self.w.persons[j];
            if q.side != side || !(j == i || q.can_act()) { continue }
            let reach = if q.unit == unit { PARTY_UNIT_M } else { PARTY_M };
            if j != i && rb_core::geom::point_segment(q.pos, start, b).0 > reach { continue }
            let bl = &mut self.w.persons[j].belief;
            if !bl.lanes.iter().any(|l| l.a.dist(start) < 0.5 && l.b.dist(b) < 0.5) { bl.lanes.push(mark); self.wake[j] = true; }
        }
    }

    /// A hull at `at` crushing wire under its tracks (rb-core `Mobility::wire_lane_m`; docs/33 §8):
    /// each belt it is in, outside a gap, gets a gap `lane` m wide there, the same lane object
    /// as a cut or a shell's (men use it as any gap). The Mark I was built for it: "the tank
    /// could ... crush the barbed wire" (Fuller, Tanks in the Great War, 1920; grade C), and at
    /// Cambrai the tanks went through the belts ahead of the infantry (SS 164, 1917).
    pub(super) fn crush_wire(&mut self, at: V2, lane: f64) {
        let belts: Vec<usize> = self.w.terrain.obstacles.iter().enumerate().filter(|(_, o)| o.hinders(at)).map(|(k, _)| k).collect();
        for b in belts {
            let along = self.w.terrain.obstacles[b].frame(at).0;
            self.open_gap(b, along, lane, "tracks");
        }
    }

    /// Open a gap in belt `belt` at `along`, `width` wide (a mutation: the believed maps learn it).
    fn open_gap(&mut self, belt: usize, along: f64, width: f64, how: &'static str) {
        let t = self.w.t;
        let o = &self.w.terrain.obstacles[belt];
        let at = o.a + o.dir() * along;
        self.w.terrain.alter_obstacle(belt, at, |o| o.gaps.push((along, width)));
        self.w.eng.log.push(EngLog::Gap { t, belt: belt as u16, along, width_m: width, how, at });
        let s = &mut self.w.eng.summary;
        match how { "cutters" => s.gaps_cut += 1, "bangalore" => s.gaps_blown += 1, "tracks" => {}, _ => s.gaps_shelled += 1 }
        if how != "shell" && how != "tracks" { s.first_gap_s.get_or_insert(t); }
    }

    /// A round of area fire bursting at `at` (`area_fire`): in a plain belt it cuts a gap `gap`
    /// m wide (as before). In a belt of a kind its cuts add up: the belt is taken as strips of
    /// front `gap` wide, and each round bursting in a strip cuts `[[shell_cut]] area_m2` / `gap`
    /// metres of its depth; when the cuts in a strip reach the belt's depth, a lane `gap` wide
    /// opens there. So a munition's rate is a rate of rounds per metre of front, as the sources
    /// state it ([SS98]: "6 rounds a yard of front" of shrapnel for a belt ~10 yd deep), and a
    /// rate near nil gives no lane however many rounds fall (docs/42 §4.1; docs/20 §14). Before
    /// 2026-12-13 every round opened a whole lane with the chance area / (gap × depth), which
    /// gave lanes from scattered rounds the sources say cut nothing (X2). A munition not listed
    /// cuts with every round.
    pub(super) fn shell_cut(&mut self, at: V2, gap: f64, munition: &str, _rng: &mut Rng) {
        let area = self.w.eng.shell_cut.iter().find(|(m, _)| *m == munition).map(|(_, p)| p.v());
        let kinded = self.w.terrain.obstacles.iter().any(|o| o.wire.is_some() && o.covers(at) && !o.in_gap(at));
        let (true, Some(area)) = (self.eng.on && kinded, area) else { self.w.terrain.cut_obstacles(at, gap); return };
        let belts: Vec<usize> = self.w.terrain.obstacles.iter().enumerate().filter(|(_, o)| o.covers(at) && !o.in_gap(at)).map(|(k, _)| k).collect();
        let gap = gap.max(0.1);
        for b in belts {
            let o = &self.w.terrain.obstacles[b];
            let along = o.frame(at).0;
            if o.wire.is_none() { self.open_gap(b, along, gap, "shell"); continue }
            let depth = o.depth_m.max(0.1);
            let strip = (along / gap).floor();
            let k = (b as u64) << 32 | (strip as i64 as u32) as u64;
            let cut = self.eng.shell_cut_m.entry(k).or_insert(0.0);
            if *cut >= depth { continue }
            *cut += area / gap;
            if *cut >= depth { self.open_gap(b, (strip + 0.5) * gap, gap, "shell"); }
        }
    }

    /// Bangalores whose fuse has burnt: the blast and fragments at the middle of the torpedo, a
    /// gap along it, the mines beside it set off.
    fn charges_step(&mut self, rng: &mut Rng) {
        let t = self.w.t;
        if !self.w.eng.charges.iter().any(|c| c.fires <= t && !c.failed) { return }
        let mut due = vec![];
        for k in 0..self.w.eng.charges.len() {
            let c = self.w.eng.charges[k];
            if c.fires > t || c.failed { continue }
            let ToolKind::Bangalore { misfire_p, .. } = self.w.eng.tools[c.tool as usize].kind else { continue };
            // a dud igniter or a fuse gone out: it lies there unfired (docs/20 §2)
            if misfire_p.v() > 0.0 && rng.chance(misfire_p.v()) {
                let c = &mut self.w.eng.charges[k];
                c.failed = true;
                c.fires = f64::INFINITY;
                self.w.eng.log.push(EngLog::Misfire { t, at: c.at, who: c.by });
            } else { due.push(c); }
        }
        self.w.eng.charges.retain(|c| c.fires > t);
        for c in due {
            let ToolKind::Bangalore { gap_m, mine_clear_m, munition, .. } = self.w.eng.tools[c.tool as usize].kind else { continue };
            let dir = (c.to - c.at).norm();
            let end = c.at + dir * c.length_m;
            let mid = c.at.lerp(end, 0.5);
            self.eng_burst(mid, munition, c.by, rng);
            let o = &self.w.terrain.obstacles[c.belt as usize];
            let along = o.frame(c.at).0.clamp(0.0, o.len());
            // a torpedo shorter than the belt is deep leaves its far part uncut (grade D)
            if c.length_m + 0.5 >= o.depth_m { self.open_gap(c.belt as usize, along, gap_m.v(), "bangalore"); }
            else { self.w.eng.log.push(EngLog::Gap { t, belt: c.belt, along, width_m: 0.0, how: "bangalore short", at: mid }); }
            for m in 0..self.w.eng.mines.len() {
                let mi = self.w.eng.mines[m];
                if mi.state == MineState::Live && rb_core::geom::point_segment(mi.pos, c.at, end).0 <= mine_clear_m.v() {
                    self.w.eng.mines[m].state = MineState::Fired;
                    self.w.eng.log.push(EngLog::MineFired { t, ty: mi.ty, at: mi.pos, who: None, vehicle: None });
                }
            }
        }
    }

    /// A burst of munition `name` at ground point `at` (a mine, a Bangalore): heard, felt, its
    /// fragments resolved on everyone near (rb-effects `detonate_with`), answered for by `by`.
    fn eng_burst(&mut self, at: V2, name: &str, by: PersonId, rng: &mut Rng) {
        let t = self.w.t;
        let mu = crate::pack::current().munition(name).clone();
        self.w.noise.recent.push(Sound { pos: at, db_1m: mu.burst_db.v(), t, source: Some(by), kind: SoundKind::Explosion });
        self.stimuli.push(Stimulus::Blast { at, db_1m: mu.burst_db.v() });
        self.w.log.push(Event::Detonation { t, at });
        if self.w.blank_fire { return }
        let outcomes = self.models.ballistics.shell(&self.w, by, at, &mu.frag, rng);
        for o in outcomes {
            for (victim, miss, supersonic) in o.near { self.stimuli.push(Stimulus::NearMiss { shooter: by, victim, miss_m: miss, supersonic, from: at }); }
            if let Some(hit) = o.hit {
                self.loose_dirty = true;
                let was = self.w.person(hit.victim).is_casualty();
                self.w.log.push(Event::Hit { t, shooter: by, victim: hit.victim, region: hit.region, energy_j: hit.energy_j, range_m: hit.range_m });
                self.stimuli.push(Stimulus::Hit { shooter: by, victim: hit.victim, region: hit.region });
                self.models.body.apply_hit(&mut self.w, &hit, rng);
                if !was && self.w.person(hit.victim).is_casualty() { self.w.eng.summary.mine_casualties += 1; let sd = self.w.person(hit.victim).side.0.min(1) as usize; self.w.eng.summary.mine_casualties_side[sd] += 1; }
            }
        }
        if let Some(s) = self.struck_at.get_mut(by.0 as usize) { *s = t; }
    }

    /// Feet and tracks over live mines.
    fn mines_step(&mut self, rng: &mut Rng) {
        let n = self.w.persons.len().min(self.eng.prev.len());
        for i in 0..n {
            let p = &self.w.persons[i];
            if p.body.dead || self.w.aboard_of(p.id).is_some() { continue }
            let (a, b) = (self.eng.prev[i], p.pos);
            let step = a.dist(b);
            if step < 1e-6 { continue }
            let weight = p.physio.mass_kg + p.kit.carried_kg;
            for m in 0..self.w.eng.mines.len() {
                let mi = self.w.eng.mines[m];
                if mi.state != MineState::Live || mi.pos.dist(b) > step + 2.0 { continue }
                let ty = &self.w.eng.mine_types[mi.ty as usize];
                if ty.class == MineClass::AntiTank || weight < ty.fire_kg.v() { continue }
                let (d, u) = rb_core::geom::point_segment(mi.pos, a, b);
                if d > 0.5 * ty.trigger_w_m.v() || u <= 0.0 || u > 1.0 { continue }
                if !self.eng.rolled.insert(key(i, m)) { continue }
                if rng.chance(ty.fire_p.v()) { self.mine_fires(m, Some(PersonId(i as u32)), None, rng); }
            }
        }
        // vehicles: each mine whose plate a track passes over
        for k in 0..self.w.platforms.len().min(self.eng.prev_pl.len()) {
            let pl = &self.w.platforms[k];
            if pl.destroyed { continue }
            let (a, b) = (self.eng.prev_pl[k], pl.pos);
            if a.dist(b) < 1e-6 { continue }
            let ty = self.w.catalogue.platform(pl.ty);
            let (len, wid) = (ty.hull.length_m, ty.hull.width_m);
            let tracks: Vec<f64> = { let mut v: Vec<f64> = ty.components.iter().filter(|c| c.kind == rb_core::platform::ComponentKind::Track).map(|c| c.at.y).collect(); v.dedup_by(|x, y| (*x - *y).abs() < 0.1); if v.is_empty() { vec![0.5 * wid - 0.3, -(0.5 * wid - 0.3)] } else { v } };
            let fwd = V2::from_angle(pl.heading);
            for m in 0..self.w.eng.mines.len() {
                let mi = self.w.eng.mines[m];
                if mi.state != MineState::Live || mi.pos.dist(b) > len { continue }
                let r = mi.pos - b;
                let (x, y) = (r.dot(fwd), fwd.cross(r));
                if x.abs() > 0.5 * len { continue }
                let mty = &self.w.eng.mine_types[mi.ty as usize];
                let half = 0.5 * mty.trigger_w_m.v();
                let Some(&ty_y) = tracks.iter().find(|&&ty_y| (y - ty_y).abs() <= half) else { continue };
                if !self.eng.vrolled.insert(key(k, m)) { continue }
                if rng.chance(mty.fire_p.v()) { self.mine_fires(m, None, Some((k, ty_y, x)), rng); }
            }
        }
    }

    /// Mine `m` fires under man `who` or under vehicle `veh` (platform, track side y, x).
    fn mine_fires(&mut self, m: usize, who: Option<PersonId>, veh: Option<(usize, f64, f64)>, rng: &mut Rng) {
        let t = self.w.t;
        self.w.eng.mines[m].state = MineState::Fired;
        let mi = self.w.eng.mines[m];
        let ty = self.w.eng.mine_types[mi.ty as usize].clone();
        self.w.eng.log.push(EngLog::MineFired { t, ty: mi.ty, at: mi.pos, who, vehicle: veh.map(|v| v.0 as u32) });
        self.w.eng.summary.mines_fired += 1;
        let by = who.or_else(|| veh.and_then(|(k, _, _)| self.w.platforms[k].crew.iter().flatten().next().copied())).unwrap_or(PersonId(0));
        match ty.effect {
            MineEffect::Blast => {
                if let Some(v) = who {
                    // the foot and lower leg of the man on it (docs/17 wound model, its severity
                    // given: a traumatic amputation)
                    let was = self.w.person(v).is_casualty();
                    let region = if rng.chance(0.5) { Region::LegL } else { Region::LegR };
                    let hit = Hit { shooter: v, victim: v, region, mechanism: Mechanism::Fragment, energy_j: 5000.0, velocity: 500.0, range_m: 0.0 };
                    self.w.log.push(Event::Hit { t, shooter: v, victim: v, region, energy_j: hit.energy_j, range_m: 0.0 });
                    self.stimuli.push(Stimulus::Hit { shooter: v, victim: v, region });
                    self.models.body.apply_wound(&mut self.w, &hit, ty.foot_ais.max(1), rng);
                    if !was && self.w.person(v).is_casualty() { self.w.eng.summary.mine_casualties += 1; let sd = self.w.person(v).side.0.min(1) as usize; self.w.eng.summary.mine_casualties_side[sd] += 1; }
                    self.loose_dirty = true;
                }
                match ty.munition { Some(mu) => self.eng_burst(mi.pos, mu, by, rng), None => { self.w.log.push(Event::Detonation { t, at: mi.pos }); self.stimuli.push(Stimulus::Blast { at: mi.pos, db_1m: 170.0 }); } }
            }
            MineEffect::Bounding => {
                self.eng.bursts.push((t + ty.delay_s.v(), m, by));
            }
            MineEffect::Track => {
                self.w.log.push(Event::Detonation { t, at: mi.pos });
                self.stimuli.push(Stimulus::Blast { at: mi.pos, db_1m: 185.0 });
                if let Some((k, side_y, x)) = veh {
                    // the track over it broken: the nearest track component on that side
                    let ty_p = self.w.catalogue.platform(self.w.platforms[k].ty).clone();
                    let best = ty_p.components.iter().enumerate().filter(|(_, c)| c.kind.mobility())
                        .min_by(|a, b| ((a.1.at.y - side_y).abs() + 0.2 * (a.1.at.x - x).abs()).total_cmp(&((b.1.at.y - side_y).abs() + 0.2 * (b.1.at.x - x).abs())))
                        .map(|(j, _)| j);
                    if let Some(j) = best { self.w.platforms[k].components[j] = rb_core::platform::CompState::Destroyed; }
                    self.w.platforms[k].move_to = None;
                    // (a track blown off: it stops within a few metres, not by braking)
                    self.w.platforms[k].speed = 0.0;
                    self.w.eng.summary.vehicles_mined += 1;
                    if rng.chance(CREW_HIT_P) {
                        let crew: Vec<PersonId> = self.w.platforms[k].crew.iter().flatten().copied().collect();
                        if !crew.is_empty() {
                            let v = crew[(rng.f64() * crew.len() as f64) as usize % crew.len()];
                            let hit = Hit { shooter: v, victim: v, region: if rng.chance(0.5) { Region::LegL } else { Region::LegR }, mechanism: Mechanism::Fragment, energy_j: 300.0, velocity: 300.0, range_m: 0.0 };
                            self.models.body.apply_hit(&mut self.w, &hit, rng);
                        }
                    }
                }
            }
        }
        self.blast_cue(mi.pos);
    }

    /// Men who perceive a mine going off believe the ground round it mined.
    fn blast_cue(&mut self, at: V2) {
        let t = self.w.t;
        let light = self.w.light.ambient;
        let see = BLAST_SEE_M * (light / DAY_LIGHT).min(1.0).sqrt();
        let mark = MineMark { a: at, b: at, half_w: SUSPECT_M, at: t, cue: MineCue::Blast, at_only: false };
        for i in 0..self.w.persons.len() {
            let p = &self.w.persons[i];
            if !p.can_act() { continue }
            let d = p.pos.dist(at);
            if d > BLAST_NEAR_M.max(see) { continue }
            if d > BLAST_NEAR_M {
                let tr = &self.w.terrain;
                let s = tr.sight(p.eye(tr.ground(p.pos)), at.with_z(tr.ground(at) + 0.5));
                if s.blocked || s.transmittance < 0.3 { continue }
            }
            let b = &mut self.w.persons[i].belief;
            if !b.mines.iter().any(|m| m.cue != MineCue::Sign && m.a.dist(at) < 3.0) { b.mines.push(mark); self.wake[i] = true; }
        }
    }

    /// Signs of marked fields and the tape of marked lanes, seen (once a second).
    fn cues(&mut self) {
        let t = self.w.t;
        let light = (self.w.light.ambient / DAY_LIGHT).min(1.0).sqrt();
        let (sign_m, tape_m, mine_m) = (SIGN_SEE_M * light, TAPE_SEE_M * light, SURFACE_SEE_M * light);
        let nf = self.w.eng.fields.len();
        if self.eng.known.len() < nf { self.eng.known.resize(nf, [false; 4]); }
        for i in 0..self.w.persons.len() {
            if !self.w.persons[i].can_act() { continue }
            let pos = self.w.persons[i].pos;
            for f in 0..nf {
                let fd = &self.w.eng.fields[f];
                if !(fd.marked || fd.surface) || self.w.persons[i].side == fd.side { continue }
                let (d, u) = rb_core::geom::point_segment(pos, fd.a, fd.b);
                let edge = (d - 0.5 * fd.depth_m).max(0.0);
                // the signs of a marked field, or the mines themselves lying on the surface
                let cue = if fd.marked && edge <= sign_m { MineCue::Sign } else if fd.surface && edge <= mine_m { MineCue::Seen } else { continue };
                if self.w.persons[i].belief.mines.iter().any(|m| matches!(m.cue, MineCue::Sign | MineCue::Seen) && m.a == fd.a && m.b == fd.b) { continue }
                // the nearest point of its edge in sight
                let c = fd.a.lerp(fd.b, u);
                let q = if d > 0.5 * fd.depth_m { c + (pos - c).norm() * (0.5 * fd.depth_m) } else { pos };
                let tr = &self.w.terrain;
                let p = &self.w.persons[i];
                let h = if cue == MineCue::Sign { SIGN_H_M } else { SURFACE_H_M };
                let s = tr.sight(p.eye(tr.ground(p.pos)), q.with_z(tr.ground(q) + h));
                if edge > 2.0 && (s.blocked || s.transmittance < 0.3) { continue }
                // (a row of mines on the ground is a strip a few metres deep to a driver: he keeps
                // a mine's width and a track's off it; grade D)
                let half_w = if cue == MineCue::Seen { (0.5 * fd.depth_m).max(SURFACE_KEEP_M) } else { 0.5 * fd.depth_m };
                let mark = MineMark { a: fd.a, b: fd.b, half_w, at: t, cue, at_only: fd.at_only };
                self.w.persons[i].belief.mines.push(mark);
                // (a new belief: he decides again now, not at his next scheduled look)
                self.wake[i] = true;
            }
            for l in 0..self.w.eng.lanes.len() {
                let ln = self.w.eng.lanes[l];
                if !ln.marked || ln.side != self.w.persons[i].side { continue }
                let (d, u) = rb_core::geom::point_segment(pos, ln.a, ln.b);
                if d > tape_m { continue }
                if self.w.persons[i].belief.lanes.iter().any(|x| x.a == ln.a && x.b == ln.b) { continue }
                let q = ln.a.lerp(ln.b, u);
                let tr = &self.w.terrain;
                let p = &self.w.persons[i];
                let s = tr.sight(p.eye(tr.ground(p.pos)), q.with_z(tr.ground(q) + 0.3));
                if d > 3.0 && (s.blocked || s.transmittance < 0.3) { continue }
                self.w.persons[i].belief.lanes.push(LaneMark { a: ln.a, b: ln.b, half_w: 0.5 * ln.width_m, at: t });
                self.wake[i] = true;
            }
        }
        // which side believes in which field, for the replay
        for f in 0..nf {
            let fd = self.w.eng.fields[f].clone();
            for s in 0..self.w.sides.len().min(4) {
                if self.eng.known[f][s] { continue }
                let c = fd.a.lerp(fd.b, 0.5);
                let knows = self.w.persons.iter().any(|p| p.side.0 as usize == s && p.can_act() && p.belief.mines.iter().any(|m| m.covers(c) || strip_covers(fd.a, fd.b, 0.5 * fd.depth_m, m.a)));
                if knows {
                    self.eng.known[f][s] = true;
                    self.w.eng.log.push(EngLog::FieldKnown { t, field: f as u16, side: rb_core::Side(s as u8) });
                }
            }
        }
    }

    /// Men of the measured side past the crossing line.
    fn crossing(&mut self) {
        let Some((a, b, side, share)) = self.w.eng.cross_line else { return };
        let (mut n, mut past) = (0u32, 0u32);
        for p in &self.w.persons {
            if p.side != side { continue }
            n += 1;
            if p.can_act() && !p.is_casualty() && (b - a).cross(p.pos - a) > 0.0 { past += 1; }
        }
        let s = &mut self.w.eng.summary;
        s.crossed = s.crossed.max(past);
        if s.half_crossed_s.is_none() && n > 0 && past as f64 >= share * n as f64 { s.half_crossed_s = Some(self.w.t); }
    }
}

/// A man probing with his bayonet (no probe issued): the rate of a probed footpath, m² per
/// man-hour (FM 5-34, 1962, Table 19: 16-22 man-hours per 100 m of a 1 m footpath "by probing",
/// "average conditions of visibility and moderate enemy activity": 4.5-6.3 m²/man-h; grade A for
/// 1962, B for the WWII packs; docs/42 §26), alone (a party of one), and two-thirds of it in the
/// dark (FM 5-35, 1941, Table XCI: "Night work is two-thirds as effective as day work"; FM 5-34,
/// 1962: +50 % labour at night; grade C for clearing, by analogy with digging and clearing
/// brush). Before 2026-12-12 this was 0.03 m/s over 0.9 m (97 m²/h, D): 19 times the manual.
/// The lane's width, m; the chance he finds a mine in it; the time to mark it, s (grade D: FM
/// 5-31, 1943, teaches every soldier to probe at a shallow angle every few inches; TTT on German
/// practice: 3-ft probed lanes).
pub const PROBE: TaskRate = TaskRate {
    m2_per_man_h: rb_core::data::Param::new(5.0, "m2/man-h", rb_core::data::Grade::B, "FM 5-34 (1962) Table 19 p. 70: footpath by probing 16-22 man-h per 100 m (docs/42 §26)"),
    party_max: 1,
    night_factor: rb_core::data::Param::new(0.67, "1", rb_core::data::Grade::C, "FM 5-35 (1941) Table XCI p. 209 (digging); FM 5-34 (1962) pp. 79-80 (+50 % labour at night)"),
};
pub const PROBE_LANE_M: f64 = 0.9;
pub const PROBE_FIND_P: f64 = 0.9;
pub const PROBE_LIFT_S: f64 = 30.0;
