//! Wire, mines and engineers in a man's decisions (docs/20 §4-5). Every rule reads his beliefs
//! (P3): the wire on his believed map and its known gaps, the ground he believes mined
//! (`Belief::mines`) and the lanes he believes clear (`Belief::lanes`).
//!
//! - **Engineers** (billet trait `engineer`) with a Bangalore or wire cutters breach the first
//!   uncut belt across the way to their order's objective where no known gap is near: they go to
//!   its edge, place the torpedo and get back from it, or cut through kneeling; with a detector
//!   or a probe they clear a lane through ground they believe mined. Then they shout the lane.
//!   This is the "reduce" of a breach; the suppressing, obscuring and securing are the other
//!   units' orders (support by fire, smoke, a team through first) in the scenario's plan.
//! - **Everyone**: a man caught in wire works himself free; a man whose way crosses uncut wire
//!   of a kind (a belt with `WireSpec`) with no gap he knows of halts short of it for a while
//!   (the gap may come), then picks his way in; his way is turned through a believed lane or
//!   round the end of believed mined ground, else he halts short of it; on ground he believes
//!   mined he freezes, then probes his way out (forward if that is the shorter way out); he
//!   shouts "Mines!" to his unit when he first learns of mines himself.
use crate::util;
use rb_core::c2::{Addressee, Channel, Content, Report, Task};
use rb_core::control::{Act, Observation};
use rb_core::engineering::*;
use rb_core::person::{NerveState, Pace};
use rb_core::{Time, V2};

/// A breach is made if no known gap in the belt is within this of where his way crosses it, m
/// (grade D: a squad does not walk 100 m along the wire under fire for a gap).
pub const GAP_NEAR_M: f64 = 40.0;
/// After lighting a Bangalore he gets this far back from the belt's edge and lies down, m
/// (grade D: FM 5-25 safe distances for a few kg of TNT in the open are larger; men at Omaha lay
/// a few yards off behind the shingle).
pub const BACK_M: f64 = 12.0;
/// A man halts this short of uncut wire he has no gap for, m (out of the worst of a friend's
/// Bangalore; grade D), and waits this long for one before picking his way into it, s (grade T).
pub const WIRE_HALT_M: f64 = 20.0;
pub const WIRE_WAIT_S: f64 = 300.0;
/// On ground he believes mined, he freezes this long before probing his way out, s (grade D:
/// FM 5-31, 1943: stop, then probe or wait for engineers).
pub const FREEZE_S: f64 = 10.0;
/// A believed mine mark this old or newer is shouted to his unit, s (grade D).
const WARN_S: f64 = 30.0;
/// A Bangalore that has not gone off when due: he waits this long for a hang-fire before going
/// back to it, s (grade D: peacetime demolition rules wait 30 min for a safety fuse (FM 5-25);
/// in combat men went back at once: at Omaha Lambert's igniter failed and Schwartz fixed and
/// fired it under fire [Omaha Beachhead, 1945]).
pub const MISFIRE_WAIT_S: f64 = 30.0;
/// A man who sees mates nearer a mine that went off leaves the "Mines!" to them this long each, s
/// (grade D: drill-mine-blunder before this: eight men shouting at once after every blast).
pub const SHOUT_DEFER_S: f64 = 3.0;
/// ... and does not fire it again while friends are within this of it, m (grade D: inside the
/// torpedo's fragment zone in the open; Omaha seed 1 before this rule: a re-fired dud 9 m from
/// the gap the other torpedo had opened hit nine men going through it).
pub const MISFIRE_CLEAR_M: f64 = 20.0;

#[derive(Default)]
pub struct Engineer {
    pub why: &'static str,
    /// Waiting at uncut wire since.
    wire_wait: Option<Time>,
    /// Froze on believed mined ground at.
    froze: Option<Time>,
    /// Mine marks already shouted (their place and radius).
    warned: Vec<(V2, f64)>,
    /// His Bangalore failed to fire: since when he has known.
    misfire_since: Option<Time>,
    /// Failed Bangalores he has given up (a gap is open near them).
    abandoned: Vec<V2>,
    /// The work he was at at his last decision, and where it began (to shout the lane).
    last_work: Option<(WorkView, V2)>,
    /// The way he cleared or cut, to report: (from, to).
    lane: Option<(V2, V2)>,
    /// His Bangalore is lit: the place he is getting back to, and the edge of the wire.
    cover: Option<(V2, V2)>,
}

/// Where his order takes him (None: an order without a place, or none in force).
pub fn goal(obs: &Observation) -> Option<V2> {
    let o = util::current_order(obs, &[&obs.belief.orders], &[])?;
    if !util::trigger_met(&o, obs, &[]) { return None }
    match o.task {
        Task::Move { to, .. } | Task::Withdraw { to } => Some(to),
        Task::Assault { obj } => Some(obj),
        Task::Rally { at } => Some(at),
        Task::SupportByFire { pos, .. } | Task::Defend { pos, .. } => Some(pos),
        _ => None,
    }
}

/// The first belt (of the believed map) across the way `from`-`to` outside a gap: (belt, the
/// point where the way meets its near edge, the distance along the belt of the crossing).
fn first_belt(obs: &Observation, from: V2, to: V2, kinded_only: bool) -> Option<(usize, V2, f64)> {
    let mut best: Option<(f64, usize, V2, f64)> = None;
    for (k, o) in obs.map.obstacles.iter().enumerate() {
        if kinded_only && o.wire.is_none() { continue }
        if !o.blocks_path(from, to) { continue }
        let l = from.dist(to);
        let n = (l.ceil() as usize).max(1);
        if let Some(p) = (0..=n).map(|i| from.lerp(to, i as f64 / n as f64)).find(|&p| o.covers(p)) {
            let d = from.dist(p);
            if best.is_none_or(|b| d < b.0) { best = Some((d, k, p, o.frame(p).0)); }
        }
    }
    best.map(|b| (b.1, b.2, b.3))
}

/// Is there a known gap in belt `k` within `GAP_NEAR_M` of `along`?
fn gap_near(obs: &Observation, k: usize, along: f64) -> bool {
    obs.map.obstacles[k].gaps.iter().any(|&(c, w)| (c - along).abs() <= GAP_NEAR_M + 0.5 * w)
}

/// The first point past the believed mined ground he is on, or the first he meets, along
/// `from`→`dir`, within `max` m (a metre beyond it).
fn way_out(obs: &Observation, from: V2, dir: V2, max: f64) -> Option<V2> {
    let mined = |p: V2| believed_mined(&obs.belief.mines, &obs.belief.lanes, p);
    // (from outside: across the first mined stretch ahead)
    let start = if mined(from) { 0 } else { (1..=max as usize).find(|&d| mined(from + dir * d as f64))? };
    (start + 1..=max as usize).map(|d| from + dir * d as f64).find(|&p| !mined(p)).map(|p| p + dir * 1.0)
}

/// The nearest place to `to` he does not believe mined, searched in rings a metre apart out to
/// `CLEAR_PLACE_M` (in a ring, the point nearest `from`); `to` itself when it is clear or nothing
/// is (Omaha: bound points of fire and movement fell inside a signed field, and the men halted at
/// its edge for good).
fn clear_place(obs: &Observation, to: V2, from: V2) -> V2 {
    let mined = |p: V2| believed_mined(&obs.belief.mines, &obs.belief.lanes, p);
    if !mined(to) { return to }
    for r in 1..=CLEAR_PLACE_M as usize {
        let best = (0..16).map(|k| to + V2::from_angle(k as f64 * std::f64::consts::PI / 8.0) * r as f64)
            .filter(|&p| !mined(p)).min_by(|a, b| a.dist(from).total_cmp(&b.dist(from)));
        if let Some(p) = best { return obs.map.clamp(p) }
    }
    to
}

/// A bound is a way, not a point. When the way to `to` crosses ground he believes mined and
/// neither a lane nor a way round its end serves (`mine_route` halts him), the nearest place to
/// `to` that he can walk to straight without crossing it, in rings a metre apart out to
/// `CLEAR_PLACE_M` (None: none, or none that gets him on). Beside the corner of a field the bound's
/// end lay just past the corner, the straight way to it cut the corner, `mine_route` found no
/// way round (its ways go by the field's end, not by the near corner alone) and halted him where
/// he lay: a man beside the 44 m fold at Omaha stood up and lay down every 8 s for ten minutes
/// without moving (seed 1, docs/31 §6.1). Grade C: men bound from cover to cover by a way they
/// can take (FM 7-10, 1944; FM 21-100, 1941).
fn reachable_place(obs: &Observation, to: V2, from: V2) -> Option<V2> {
    let (mines, lanes) = (&obs.belief.mines, &obs.belief.lanes);
    let ok = |p: V2| !believed_mined(mines, lanes, p) && first_mined(mines, lanes, from, p).is_none();
    for r in 1..=CLEAR_PLACE_M as usize {
        let best = (0..16).map(|k| obs.map.clamp(to + V2::from_angle(k as f64 * std::f64::consts::PI / 8.0) * r as f64))
            .filter(|&p| ok(p)).min_by(|a, b| a.dist(to).total_cmp(&b.dist(to)).then(a.dist(from).total_cmp(&b.dist(from))));
        if let Some(p) = best { return (p.dist(from) >= MIN_STEP_M && p.dist(to) + MIN_STEP_M < from.dist(to)).then_some(p) }
    }
    None
}

/// A move the mines leave shorter than this is not made, m: he stays down where he is rather
/// than stand up for a step (grade D: Omaha seed 1, a man alternated "my half rushes" and
/// "covering" every 4 s for ten minutes, rising each time in view of the crest for a way
/// that ended where he lay).
pub const MIN_STEP_M: f64 = 1.5;

/// How far from a place he believes mined he looks for a clear one, m (grade D).
pub const CLEAR_PLACE_M: f64 = 40.0;

impl Engineer {
    /// The engineer's and the minefield's acts that take a man over (None: the other layers
    /// decide).
    pub fn step(&mut self, obs: &Observation) -> Option<Vec<Act>> {
        let me = obs.me;
        let t = obs.t;
        let e = &me.eng;
        // the end of a piece of work: the lane to shout
        if let Some((w, start)) = self.last_work.take() {
            if e.work.is_none() {
                match w {
                    WorkView::Cutting { to } | WorkView::Probing { to } | WorkView::Sweeping { to } if me.pos.dist(to) < 3.0 && start.dist(me.pos) > 3.0 => self.lane = Some((start, me.pos)),
                    _ => {}
                }
            }
        }
        if let Some(w) = e.work { self.last_work = Some((w, self.last_work.map_or(me.pos, |x| x.1))); }
        if e.caught { self.why = "caught in the wire"; return Some(vec![]) }
        let broken = matches!(me.nerve, NerveState::FallingBack | NerveState::Broken);
        if let Some(w) = e.work {
            if broken { self.last_work = None; return Some(vec![Act::Engineer(EngAct::Stop)]) }
            self.why = match w { WorkView::Cutting { .. } => "cutting the wire", WorkView::Placing { .. } => "placing the Bangalore", WorkView::Probing { .. } => "probing a lane", WorkView::Sweeping { .. } => "sweeping a lane", WorkView::Lifting { .. } => "lifting a mine" };
            return Some(vec![])
        }
        // a Bangalore that failed to fire (his, or a fallen mate's beside him): wait for a
        // hang-fire, then crawl back to it and fit a new igniter (the misfire drill)
        let failed = e.failed_charge.filter(|&at| !broken && me.nerve != NerveState::Pinned && !self.abandoned.iter().any(|a| a.dist(at) < 1.0));
        // a gap known near it already: the breach is made, the dud is left where it lies (the
        // rule of a fresh breach, `gap_near`)
        if let Some(at) = failed {
            let belt = obs.map.obstacles.iter().enumerate().find(|(_, o)| o.covers_within(at, 3.0));
            if belt.is_some_and(|(k, o)| gap_near(obs, k, o.frame(at).0)) { self.abandoned.push(at); self.cover = None; }
        }
        if let Some(at) = failed.filter(|&at| !self.abandoned.iter().any(|a| a.dist(at) < 1.0)) {
            let since = *self.misfire_since.get_or_insert(t);
            if t - since < MISFIRE_WAIT_S {
                self.why = "Bangalore misfire: waiting";
                return Some(if me.moving_to.is_some() { vec![Act::Stop] } else { vec![] })
            }
            if me.pos.dist(at) > 1.5 {
                self.why = "Bangalore misfire: back to it";
                if me.moving_to.is_some_and(|m| m.dist(at) < 1.0) { return Some(vec![]) }
                let pace = if obs.belief.under_fire_at.is_some_and(|u| t - u < 10.0) { Pace::Crawl } else { Pace::Quick };
                return Some(vec![Act::Move { to: at, pace }])
            }
            // not while friends he sees are near it (going through the wire, say): it would go off
            // among them (grade D)
            if obs.belief.friends.iter().any(|f| t - f.at < 10.0 && f.status != rb_core::belief::FriendStatus::Down && f.pos.dist(at) < MISFIRE_CLEAR_M && f.pos.dist(me.pos) > 1.0) {
                self.why = "Bangalore misfire: friends at the charge, waiting";
                return Some(vec![])
            }
            self.why = "Bangalore misfire: re-priming";
            if self.cover.is_none() {
                // a mate's charge: he takes cover as the placer would have
                let back = obs.map.clamp(me.pos + (me.pos - at).norm() * BACK_M);
                self.cover = Some((back, at));
            }
            return Some(vec![Act::Engineer(EngAct::Reprime), Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::All, content: Content::Command(rb_core::c2::Command::GetDown) }])
        }
        self.misfire_since = None;
        // his Bangalore lit: back from it, down
        if let Some(fires) = e.charge_fires_at {
            if let Some((c, _)) = self.cover {
                self.why = "Bangalore lit: taking cover";
                if me.pos.dist(c) > 1.0 && fires - t > 1.0 {
                    if me.moving_to.is_none_or(|m| m.dist(c) > 1.0) { return Some(vec![Act::Move { to: c, pace: Pace::Rush }]) }
                    return Some(vec![])
                }
                let mut a = vec![];
                if me.posture != rb_core::person::Posture::Prone { a.push(Act::Posture(rb_core::person::Posture::Prone)); }
                if me.moving_to.is_some() { a.push(Act::Stop); }
                return Some(a)
            }
        } else if let Some((c, edge)) = self.cover.take() {
            // fired: the gap, from his side of the wire across it
            self.lane = Some((c, c + (edge - c).norm() * (BACK_M + 10.0)));
        }
        if broken || me.nerve == NerveState::Pinned && !e.engineer { return None }
        // a lane of his party left unfinished, its man down or gone, and he the next of the party
        // to it (the kernel says so: `EngView::take_up`): up the lane as cleared to its head, and
        // on with it toward where it was going (FM 5-31, 1943, para 43.12: a prodding party of
        // eight prodders; docs/20 §15)
        if e.engineer {
            if let Some((head, to)) = e.take_up {
                self.why = "taking up the lane";
                let at = head - (to - head).norm() * 0.5;
                if me.pos.dist(at) > 1.0 {
                    // by the lane: its mouth, then along its axis (the way his beliefs leave him)
                    let via = match mine_route(&obs.belief.mines, &obs.belief.lanes, me.pos, at) { MineRoute::Through(p) | MineRoute::Around(p) | MineRoute::Halt(p) => p };
                    if me.moving_to.is_some_and(|m| m.dist(via) < 0.3) { return Some(vec![]) }
                    return Some(vec![Act::Move { to: via, pace: Pace::Crawl }])
                }
                return Some(vec![Act::Engineer(EngAct::Probe { to })])
            }
        }
        let goal = goal(obs);
        // an engineer's breach
        if e.engineer && me.nerve != NerveState::Broken {
            if let Some(g) = goal {
                if e.bangalores > 0 || e.cutters {
                    if let Some((k, edge, along)) = first_belt(obs, me.pos, g, false) {
                        if !gap_near(obs, k, along) {
                            let o = &obs.map.obstacles[k];
                            let in_belt = o.covers(me.pos);
                            let d = me.pos.dist(edge);
                            if d > 2.0 && !in_belt {
                                self.why = "to the wire to breach it";
                                let to = edge + (me.pos - edge).norm() * 1.0;
                                let pace = if obs.belief.under_fire_at.is_some_and(|u| t - u < 10.0) { Pace::Rush } else { Pace::Quick };
                                if me.moving_to.is_some_and(|m| m.dist(to) < 1.0) { return Some(vec![]) }
                                return Some(vec![Act::Move { to, pace }])
                            }
                            if e.bangalores > 0 && !in_belt {
                                self.why = "placing the Bangalore";
                                let back = me.pos + (me.pos - edge).norm() * BACK_M;
                                self.cover = Some((obs.map.clamp(back), edge));
                                // "Fire in the hole": those in earshot get down
                                return Some(vec![Act::Engineer(EngAct::PlaceBangalore { to: g }), Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::All, content: Content::Command(rb_core::c2::Command::GetDown) }])
                            }
                            if e.cutters {
                                self.why = "cutting the wire";
                                return Some(vec![Act::Engineer(EngAct::Cut { to: g })])
                            }
                        }
                    }
                }
                if e.detector || e.probe {
                    if let Some((p, d)) = first_mined(&obs.belief.mines, &obs.belief.lanes, me.pos, g) {
                        let dir = (g - me.pos).norm();
                        if d > 2.0 {
                            self.why = "to the edge of the mines to clear a lane";
                            let to = p - dir * 1.0;
                            if me.moving_to.is_some_and(|m| m.dist(to) < 1.0) { return Some(vec![]) }
                            return Some(vec![Act::Move { to, pace: Pace::Quick }])
                        }
                        let out = way_out(obs, me.pos, dir, me.pos.dist(g).min(400.0)).unwrap_or(g);
                        self.why = "clearing a lane";
                        let act = if e.detector { EngAct::Sweep { to: out } } else { EngAct::Probe { to: out } };
                        return Some(vec![Act::Engineer(act)])
                    }
                }
            }
        }
        // on ground he believes mined: freeze, then probe his way out
        if believed_mined(&obs.belief.mines, &obs.belief.lanes, me.pos) {
            let since = *self.froze.get_or_insert(t);
            if t - since < FREEZE_S {
                self.why = "mines: freezing";
                return Some(if me.moving_to.is_some() { vec![Act::Stop] } else { vec![] })
            }
            let g = goal.or(me.moving_to);
            let fwd = g.map(|g| (g - me.pos).norm()).filter(|d| d.len2() > 0.0).unwrap_or(V2::from_angle(me.facing));
            let ahead = way_out(obs, me.pos, fwd, 300.0);
            let back = way_out(obs, me.pos, fwd * -1.0, 300.0);
            let to = match (ahead, back) {
                (Some(a), Some(b)) => if me.pos.dist(a) <= 1.5 * me.pos.dist(b) { a } else { b },
                (Some(a), None) => a,
                (None, Some(b)) => b,
                (None, None) => return Some(vec![]),
            };
            self.why = "mines: probing his way out";
            return Some(vec![Act::Engineer(if e.detector { EngAct::Sweep { to } } else { EngAct::Probe { to } })])
        }
        self.froze = None;
        None
    }

    /// The other layers' acts, with wire and believed mines taken into account: a move turned
    /// through a lane or round mined ground or halted short of it; a halt at uncut wire; the
    /// shouts ("Mines!", the lane).
    pub fn filter(&mut self, obs: &Observation, acts: &mut Vec<Act>) {
        let me = obs.me;
        let t = obs.t;
        if me.eng.work.is_some() { return }
        // (the move, and whether the mines cut it short: a halt or the nearest reachable place,
        // not a waypoint on a way that goes on, the mouth of a lane or a corner)
        let mut fix = |to: V2| -> (V2, bool) {
            // a place he believes mined is not taken: the nearest clear place by it instead
            let mut to = if believed_mined(&obs.belief.mines, &obs.belief.lanes, me.pos) { to } else { clear_place(obs, to, me.pos) };
            let mut short = false;
            match mine_route(&obs.belief.mines, &obs.belief.lanes, me.pos, to) {
                MineRoute::Through(p) | MineRoute::Around(p) => to = p,
                MineRoute::Halt(p) => { to = reachable_place(obs, to, me.pos).unwrap_or(p); short = true; }
            }
            // uncut wire of a kind with no gap he knows of: halt short, wait, then go in
            // (the individual's move already goes by a gap he knows: `Terrain::obstacle_detour`)
            if let Some((k, edge, _)) = first_belt(obs, me.pos, to, true) {
                let since = *self.wire_wait.get_or_insert(t);
                if t - since < WIRE_WAIT_S && !obs.map.obstacles[k].covers(me.pos) {
                    to = edge + (me.pos - edge).norm() * WIRE_HALT_M;
                    short = true;
                }
            } else { self.wire_wait = None; }
            (to, short)
        };
        let mut moved = false;
        let mut stalled = false;
        for a in acts.iter_mut() {
            if let Act::Move { to, .. } = a {
                // A step the mines cut short to less than a pace is not made; a short step onto
                // a lane's mouth or round a corner is the way on and is made (drill-mine-lane
                // seed 1 after 914f6be: the leader, halted 3 m short of the field, stood 1.2 m
                // from the mouth of the lane the engineer had swept and never took the step:
                // time limit in 2 runs of 4)
                let (f, short) = fix(*to);
                stalled |= short && f.dist(*to) > 1.0 && f.dist(me.pos) < MIN_STEP_M;
                *to = f;
                moved = true;
            }
        }
        if stalled {
            // the way the mines leave him goes nowhere: no move, and he does not get up for it
            acts.retain(|a| !matches!(a, Act::Move { .. } | Act::Posture(rb_core::person::Posture::Standing)));
            if me.moving_to.is_some() { acts.push(Act::Stop); }
        } else if !moved {
            if let Some(m) = me.moving_to {
                let (f, _) = fix(m);
                if f.dist(m) > 1.0 { acts.push(Act::Move { to: f, pace: me.pace }); }
            }
        }
        // shouts
        if me.speaking_until.is_some_and(|s| s > t) { return }
        if let Some((a, b)) = self.lane.take() {
            // (an engineer's breach; a man who probed his own way out keeps it to himself)
            if me.eng.engineer {
                // the width he cleared, as he believes it (a gap in wire: a Bangalore's few metres)
                let half_w = obs.belief.lanes.iter().filter(|l| l.a.dist(a) < 2.0 || l.b.dist(b) < 2.0).map(|l| l.half_w).fold(f64::NAN, f64::min);
                let half_w = if half_w.is_nan() { 1.0 } else { half_w };
                acts.push(Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::All, content: Content::Report(Report::Lane { a, b, half_w }) });
                return
            }
        }
        // "Mines!": once for ground he learnt of himself, not again for ground he has already
        // shouted or has heard shouted (docs/20 §4)
        let fresh = obs.belief.mines.iter().find(|m| !matches!(m.cue, MineCue::Told | MineCue::Sign | MineCue::Seen) && t - m.at <= WARN_S
            && !self.warned.iter().any(|&(w, r)| w.dist(m.a) < r.max(5.0))
            && !obs.belief.mines.iter().any(|o| o.cue == MineCue::Told && o.covers(m.a))
            // the man nearest it shouts first; one who sees k mates nearer it holds his tongue
            // k x SHOUT_DEFER_S, then shouts only if he has not heard it (a shout right after
            // the blast is drowned by it and nobody hears it; grade D)
            && t - m.at >= SHOUT_DEFER_S * obs.belief.friends.iter().filter(|f| t - f.at < 5.0 && f.status != rb_core::belief::FriendStatus::Down && f.pos.dist(m.a) + 1.0 < me.pos.dist(m.a)).count() as f64);
        if let Some(m) = fresh {
            self.warned.push((m.a, m.half_w));
            acts.push(Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::All, content: Content::Report(Report::Mines { at: m.a, r_m: m.half_w }) });
        }
    }

    /// Anything for this layer to look at (cheap test before `step` and `filter`).
    pub fn wanted(obs: &Observation) -> bool {
        let e = &obs.me.eng;
        e.engineer || e.work.is_some() || e.caught || e.charge_fires_at.is_some() || !obs.belief.mines.is_empty() || obs.map.obstacles.iter().any(|o| o.wire.is_some())
    }
}
