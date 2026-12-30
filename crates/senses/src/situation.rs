//! Inference: the situation estimate (docs/04 §3). Folds this step's percepts into
//! `Belief.situation` by log-odds evidence with decay, and computes severity.
//!
//! Runs after the belief update (friend marks, contacts, threat bearing are current), from the
//! percepts and what the belief step noticed (`Noticed`). Reads nothing but the man's own
//! percepts, belief and organisational knowledge (his unit's succession list): P3.
use crate::params as k;
use rb_core::belief::{Belief, Evidence, FriendMark, FriendStatus, LeaderState, SituationEstimate, ThreatSector, THREAT_SECTORS};
use rb_core::c2::Task;
use rb_core::data::WeaponClass;
use rb_core::geom::angle_diff;
use rb_core::person::{Person, Posture};
use rb_core::ports::{Activity, Detail, Display, Gait, Percept, PersonCues, RelDir, Sighted};
use rb_core::{PersonId, Time, V2};

/// What the belief step noticed that the estimate needs (transitions, sound classification).
#[derive(Default, Debug)]
pub(crate) struct Noticed {
    /// Friends whose mark turned Down this step: (who, position).
    pub friends_newly_down: Vec<(PersonId, V2)>,
    /// Seen contacts that went down this step.
    pub enemies_newly_down: u32,
    /// Hostile reports heard: (bearing, range estimate, bearing 1-sd error).
    pub hostile_heard: Vec<(f64, f64, f64)>,
    pub friendly_mg_heard: bool,
    /// Scratch, by person index: position of his mark in the current man's `Belief.friends`
    /// (u32::MAX: none), valid during that man's belief and situation updates; and of his entry
    /// in `seen_postures` during the situation update. Kept all-MAX between men.
    pub fidx: Vec<u32>,
    pub spidx: Vec<u32>,
    /// Scratch, by person index: position in the current man's `Belief.contacts` of the first
    /// contact keyed on that person (u32::MAX: none), valid during his belief update only; and
    /// the positions of his contacts with synthetic keys, ascending. Kept all-MAX between men.
    pub cidx: Vec<u32>,
    pub synth: Vec<u32>,
}

/// Position of `who`'s mark in `friends` through the scratch index (as `iter().position`).
#[inline]
pub(crate) fn friend_ix(fidx: &[u32], friends: &[rb_core::belief::FriendMark], who: PersonId) -> Option<usize> {
    match fidx.get(who.0 as usize) {
        Some(&i) => (i != u32::MAX).then_some(i as usize),
        None => friends.iter().position(|f| f.who == who),
    }
}

/// Fill (`on`) or clear the scratch index for `friends` (the first mark of a person wins, as `find`).
pub(crate) fn index_friends(fidx: &mut [u32], friends: &[rb_core::belief::FriendMark], on: bool) {
    for (i, f) in friends.iter().enumerate().rev() {
        if let Some(x) = fidx.get_mut(f.who.0 as usize) { *x = if on { i as u32 } else { u32::MAX }; }
    }
}

impl Noticed {
    pub fn clear(&mut self) {
        self.friends_newly_down.clear();
        self.enemies_newly_down = 0;
        self.hostile_heard.clear();
        self.friendly_mg_heard = false;
    }
}

/// Per-step constants (decay factors, saturation factors e^-w), computed once per integrate call.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Consts {
    dt: f64,
    u: f64,
    k_threat: f64,
    k_assault: f64, k_flank: f64, k_down: f64, k_pinned: f64, k_fallback: f64, k_engaging: f64, k_phase: f64, k_momentum: f64,
    keep_heard: f64, keep_near_miss: f64, keep_seen: f64, keep_seen_firing: f64, keep_prone: f64, keep_friend_fire: f64, keep_tracer: f64, keep_strikes: f64,
}
impl Consts {
    #[inline]
    pub fn dt(&self) -> f64 { self.dt }
    pub fn new(dt: f64) -> Consts {
        let cu = dt / k::CUE_UNIT_S.v();
        let d = |tau: f64| (-dt / tau).exp();
        let e = |w: f64| (-w).exp();
        Consts {
            dt, u: cu, k_threat: d(k::TAU_THREAT_S.v()),
            k_assault: d(k::TAU_ASSAULT_S.v()), k_flank: d(k::TAU_FLANK_S.v()), k_down: d(k::TAU_DOWN_S.v()), k_pinned: d(k::TAU_PINNED_S.v()),
            k_fallback: d(k::TAU_FALLBACK_S.v()), k_engaging: d(k::TAU_ENGAGING_S.v()), k_phase: d(k::TAU_PHASE_S.v()), k_momentum: d(k::TAU_MOMENTUM_S.v()),
            keep_heard: e(k::W_THREAT_HEARD.v()), keep_near_miss: e(k::W_THREAT_NEAR_MISS.v()), keep_seen: e(k::W_THREAT_SEEN.v() * cu),
            keep_seen_firing: e(k::W_THREAT_SEEN_FIRING.v() * cu), keep_prone: e(k::W_FRIEND_PRONE.v()), keep_friend_fire: e(k::W_FRIEND_FIRE.v() * cu),
            keep_tracer: e(k::W_TRACER.v()), keep_strikes: e(0.25 * k::W_TRACER.v()),
        }
    }
}

fn relax(e: &mut Evidence, prior: f64, kf: f64) { e.v = prior + (e.v - prior) * kf; e.conf *= kf; }

/// Observer's interpretation weight of flight cues (docs/04 §3.2 ambiguity rule, §6.4): green
/// (no training, no cohesion) FLIGHT_W_GREEN, veteran FLIGHT_W_VETERAN.
pub(crate) fn flight_weight(training: f64, cohesion: f64) -> f64 {
    let e = 0.5 * training.clamp(0.0, 1.0) + 0.5 * cohesion.clamp(0.0, 1.0);
    k::FLIGHT_W_GREEN.v() + (k::FLIGHT_W_VETERAN.v() - k::FLIGHT_W_GREEN.v()) * e
}

fn init(s: &mut SituationEstimate) {
    let p = k::EV_PRIOR.v();
    s.threat = vec![ThreatSector::default(); THREAT_SECTORS];
    for e in [&mut s.enemy_assaulting, &mut s.flank_or_rear_threat, &mut s.friends_down, &mut s.friends_pinned, &mut s.friends_falling_back, &mut s.friends_engaging, &mut s.phase.advance_started] {
        *e = Evidence::prior(p);
    }
    s.momentum_ev = Evidence::prior(0.0);
}

/// Saturating threat update of the sector containing `bearing`.
/// `keep` = e^-w for weight w.
fn threat_add(s: &mut SituationEstimate, bearing: f64, keep: f64, range_m: Option<f64>, direct: bool, t: Time) {
    if keep >= 1.0 { return }
    let sec = &mut s.threat[sector_fast(bearing)];
    let before = sec.intensity;
    sec.intensity = 1.0 - (1.0 - sec.intensity) * keep;
    let gained = sec.intensity - before;
    if sec.intensity > 0.0 {
        let own = if direct { gained } else { 0.0 };
        sec.direct = ((sec.direct * before + own) / sec.intensity).clamp(0.0, 1.0);
    }
    if let Some(r) = range_m {
        sec.range_m = Some(match sec.range_m { Some(x) if t - sec.at <= k::TAU_THREAT_S.v() && x < r => x, _ => r });
    }
    sec.at = t;
}

/// `SituationEstimate::sector` without a libm call (truncation of a shifted positive value).
#[inline]
fn sector_fast(bearing: f64) -> usize {
    let n = THREAT_SECTORS as f64;
    let x = bearing / std::f64::consts::TAU * n + 0.5 + 64.0 * n;
    if !(0.0..1e9).contains(&x) { return SituationEstimate::sector(bearing) }
    (x as usize) % THREAT_SECTORS
}

/// A seen friend counts as pinned: cowering, or flat, still and not firing while fire comes in.
fn looks_pinned(c: &PersonCues, under_fire: bool) -> bool {
    c.display == Display::Cowering
        || (under_fire && c.posture == Some(Posture::Prone) && c.motion.is_some_and(|m| m.gait == Gait::Still) && c.firing.is_none())
}

struct Rear { who: PersonId, pos: V2, c: PersonCues }

/// A volley often strikes the same part of a formation. Resume at the
/// previous matching mark and wrap once. This is an existence test over
/// one observer's unchanged beliefs, so the order of marks is immaterial.
/// The caller still applies every piece of evidence in percept order.
fn strikes_near_friends(friends: &[FriendMark]) -> impl FnMut(V2) -> bool + '_ {
    let mut start = 0;
    move |toward| {
        let near = |m: &FriendMark| m.status != FriendStatus::Down && m.pos.dist_lt(toward, 5.0);
        let (before, rest) = friends.split_at(start);
        let found = rest.iter().position(near).map(|i| start + i)
            .or_else(|| before.iter().position(near));
        let Some(i) = found else { return false };
        start = i;
        true
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn update(p: &mut Person, ps: &[Percept], nt: &mut Noticed, members: &[PersonId], unit_leaders: &[bool], cohesion: f64, isolated: bool, t: Time, kc: &Consts) {
    let dt = kc.dt;
    let me = p.pos;
    let my_id = p.id;
    let my_side = p.side;
    let tr = (p.skills.training_months / 12.0).clamp(0.0, 1.0);
    let wounded = p.body.is_wounded();
    let expected_watch = p.watch.map(|x| x.0);
    let facing = p.facing;
    let Belief { friends, contacts, orders, situation: s, under_fire_at, threat_bearing, .. } = &mut p.belief;
    if s.threat.is_empty() { init(s); }
    let fidx = &nt.fidx;
    let find = |who: PersonId| crate::situation::friend_ix(fidx, friends, who).map(|i| &friends[i]);
    let spidx = &mut nt.spidx;
    for (i, e) in s.seen_postures.iter().enumerate().rev() { if let Some(x) = spidx.get_mut(e.0 .0 as usize) { *x = i as u32; } }
    let prior = k::EV_PRIOR.v();
    // Decay.
    let kth = kc.k_threat;
    for sec in s.threat.iter_mut() {
        sec.intensity *= kth;
        if sec.intensity < 1e-3 { *sec = ThreatSector { at: sec.at, ..ThreatSector::default() }; }
    }
    relax(&mut s.enemy_assaulting, prior, kc.k_assault);
    relax(&mut s.flank_or_rear_threat, prior, kc.k_flank);
    relax(&mut s.friends_down, prior, kc.k_down);
    relax(&mut s.friends_pinned, prior, kc.k_pinned);
    relax(&mut s.friends_falling_back, prior, kc.k_fallback);
    relax(&mut s.friends_engaging, prior, kc.k_engaging);
    relax(&mut s.phase.advance_started, prior, kc.k_phase);
    relax(&mut s.momentum_ev, 0.0, kc.k_momentum);

    let u = kc.u;
    let under_fire = under_fire_at.is_some_and(|x| t - x < 10.0);
    // Expected sector of enemy fire: the watched sector, else the main threat so far, else front.
    // Expected sector of enemy fire: the established main threat, else the watched sector. With
    // neither there is no expectation for fire to be "off". Only fire placed well enough counts
    // (a heard report beyond FLANK_RAD + 2 sd of its bearing error; a crack alone never does).
    // The main threat as it stands after decay, evaluated once.
    let mt = s.main_threat().map(|(b, x)| (b, x.intensity));
    let expected = mt.filter(|x| x.1 > 0.3).map(|x| x.0).or(expected_watch);
    let flank_w = k::W_FLANK.v();
    let flank_rad = k::FLANK_RAD.v();
    let mut flank = 0.0;
    let mut check_flank = |b: f64, w: f64, err: f64| if let Some(e) = expected {
        if err <= k::FLANK_MAX_ERR_RAD.v() && angle_diff(b, e).abs() > flank_rad + 2.0 * err { flank += flank_w * w; }
    };
    // Does he believe in a threat at all (a located one, or fire on him in the last minute)?
    let threat_known = mt.is_some_and(|x| x.1 > 0.1) || under_fire_at.is_some_and(|x| t - x < 60.0);

    // Bearing of incoming fire this step (for a friend seen struck).
    let mut crack: Option<f64> = None;
    for &(b, r, err) in &nt.hostile_heard {
        threat_add(s, b, kc.keep_heard, Some(r), true, t);
        check_flank(b, 0.5, err);
        crack = Some(b);
    }
    if nt.friendly_mg_heard { s.own_mg_fired_at = Some(t); }
    let mut rear: Vec<Rear> = Vec::new();
    let mut leader_seen: Option<PersonCues> = None;
    let mut visible = 0u16;
    let mut near_friend = strikes_near_friends(friends);
    let leader_id = s.leader_id;
    for x in ps {
        match *x {
            Percept::NearMiss { from_bearing: Some(b), .. } => {
                threat_add(s, b, kc.keep_near_miss, None, true, t);
                crack = Some(b);
            }
            Percept::Saw { pos, side, firing, down, cues, .. } => {
                if side == Some(my_side) || down { continue }
                let d = pos - me;
                let (b, r) = (d.angle(), d.len());
                threat_add(s, b, if firing { kc.keep_seen * kc.keep_seen_firing } else { kc.keep_seen }, Some(r), true, t);
                if firing { check_flank(b, u, 0.0); }
                if let Some(m) = cues.motion {
                    if m.gait == Gait::Rush && m.dir == RelDir::Toward { s.enemy_assaulting.add(k::W_ASSAULT.v() * u, t); }
                    // An enemy close and coming on (not one lying in the position being attacked).
                    else if r < k::ASSAULT_CLOSE_M.v() && m.dir == RelDir::Toward { s.enemy_assaulting.add(0.5 * k::W_ASSAULT.v() * u, t); }
                    if m.dir == RelDir::Rearward && m.gait != Gait::Crawl || cues.display == Display::Fleeing {
                        s.enemy_assaulting.add(-k::W_ENEMY_BACK.v() * u, t);
                        s.momentum_ev.add(k::W_ENEMY_BACK.v() * u, t);
                    }
                }
            }
            Percept::SawFormation(mark) if mark.side.is_some_and(|side| side != my_side) => {
                let d = mark.pos - me;
                threat_add(s, d.angle(), kc.keep_seen, Some(d.len()), true, t);
            }
            Percept::SawFriend { who, pos, down, cues } => {
                if who == my_id || down { continue }
                if cues.level >= Detail::L1 { visible += 1; }
                if let Some(pst) = cues.posture {
                    // Goes prone (seen up last step), facing b: he has seen something there.
                    let mut went_prone = None;
                    let ix = match spidx.get(who.0 as usize) { Some(&i) => (i != u32::MAX).then_some(i as usize), None => s.seen_postures.iter().position(|x| x.0 == who) };
                    match ix.map(|i| &mut s.seen_postures[i]) {
                        Some(e) => {
                            if pst == Posture::Prone && e.1 != Posture::Prone && t - e.2 <= 1.5 * dt { went_prone = cues.facing; }
                            e.1 = pst; e.2 = t;
                        }
                        None => {
                            if let Some(x) = spidx.get_mut(who.0 as usize) { *x = s.seen_postures.len() as u32; }
                            s.seen_postures.push((who, pst, t))
                        }
                    }
                    if let Some(f) = went_prone { threat_add(s, f, kc.keep_prone, None, false, t); }
                }
                if let Some(fc) = cues.firing {
                    s.friends_engaging.add(k::W_ENGAGING.v() * u, t);
                    if let Some(fb) = fc.bearing {
                        let tgt = pos + V2::from_angle(fb) * k::FRIEND_TARGET_RANGE_M.v();
                        threat_add(s, (tgt - me).angle(), kc.keep_friend_fire, None, false, t);
                    }
                    if matches!(fc.class, Some(WeaponClass::Lmg | WeaponClass::Gpmg)) { s.own_mg_fired_at = Some(t); }
                }
                if let Some(m) = cues.motion {
                    if m.gait == Gait::Rush && m.dir == RelDir::Toward {
                        s.phase.advance_started.add(k::W_ADVANCE.v() * u, t);
                        s.momentum_ev.add(k::W_MOMENTUM_ADVANCE.v() * u, t);
                    }
                    if m.dir == RelDir::Rearward && m.gait != Gait::Still { rear.push(Rear { who, pos, c: cues }); }
                }
                if looks_pinned(&cues, under_fire) { s.friends_pinned.add(k::W_PINNED.v() * u, t); }
                else if cues.firing.is_some() || cues.motion.is_some_and(|m| m.gait != Gait::Still) { s.friends_pinned.add(-k::W_ACTIVE.v() * u, t); }
                if Some(who) == leader_id { leader_seen = Some(cues); }
            }
            Percept::SawFire { from: Some(f), toward, .. } => {
                // A line from where friends are is our fire: the enemy is where it goes.
                // Its start is placed with an error growing with range (FIRE_BEARING_SD_TRACER).
                let tol = 15.0 + 2.0 * k::FIRE_BEARING_SD_TRACER.v() * f.dist(me);
                let ours = friends.iter().any(|m| t - m.at < 30.0 && m.pos.dist_lt(f, tol));
                if ours { threat_add(s, (toward - me).angle(), kc.keep_tracer, None, false, t); }
                else {
                    let d = f - me;
                    threat_add(s, d.angle(), kc.keep_tracer, Some(d.len()), true, t);
                    check_flank(d.angle(), 1.0, k::FIRE_BEARING_SD_TRACER.v());
                }
            }
            Percept::SawFire { from: None, toward, .. } => {
                // Strikes around a friend: fire is coming in on us; the main threat is reinforced.
                if near_friend(toward) {
                    if let Some((b, _)) = s.main_threat() { threat_add(s, b, kc.keep_strikes, None, false, t); }
                }
            }
            Percept::SawThrow { by: Sighted::Contact(_), .. } => s.enemy_assaulting.add(k::W_ASSAULT.v(), t),
            Percept::SawThrow { by: Sighted::Friend(_), .. } => { s.phase.advance_started.add(k::W_ADVANCE.v(), t); s.friend_throw_at = Some(t); }
            // A grenade bursting close is the enemy's, unless a friend was just seen throwing.
            Percept::Blast { dist_m, .. } if dist_m < k::ASSAULT_BLAST_M.v() && !s.friend_throw_at.is_some_and(|x| t - x < 8.0) => s.enemy_assaulting.add(k::W_ASSAULT.v(), t),
            _ => {}
        }
    }
    if flank > 0.0 { s.flank_or_rear_threat.add(flank, t); }
    for e in s.seen_postures.iter() { if let Some(x) = spidx.get_mut(e.0 .0 as usize) { *x = u32::MAX; } }
    s.seen_postures.retain(|e| e.2 == t);
    s.friends_visible = visible;
    let crack = crack.or(if under_fire_at.is_some_and(|x| t - x <= k::STRUCK_WINDOW_S.v()) { *threat_bearing } else { None });

    // Friends seen going down (struck: just after incoming fire, toward its bearing).
    for &(who, pos) in &nt.friends_newly_down {
        let prox = (k::FRIEND_DOWN_R_M.v() / pos.dist(me).max(1.0)).min(1.0).powi(2);
        s.friends_down.add(k::W_FRIEND_DOWN.v() * prox, t);
        if let Some(b) = crack { threat_add(s, b, (-k::W_FRIEND_STRUCK.v() * prox).exp(), None, false, t); }
        if Some(who) == leader_id { s.leader = LeaderState::Down { since: t }; }
    }
    if nt.enemies_newly_down > 0 { s.momentum_ev.add(k::W_ENEMY_DOWN.v() * nt.enemies_newly_down as f64, t); }

    // Ambiguity rule for friends moving rearward (docs/04 §3.2).
    // Men going back are read as flight only by a man who believes in a threat: on a quiet
    // approach a man walking back is a runner or a formation change.
    if !rear.is_empty() && threat_known {
        let n = rear.len();
        let ordered = orders.iter().any(|o| matches!(o.task, Task::Withdraw { .. } | Task::Rally { .. }));
        let leader_among = rear.iter().any(|r| Some(r.who) == leader_id) || leader_id == Some(my_id);
        // A unit leader going back with them (any unit's designated leader: who the NCOs are is
        // organisational knowledge) reads as a led, orderly move.
        let led = rear.iter().any(|r| r.c.display != Display::Fleeing && unit_leaders.get(r.who.0 as usize).copied().unwrap_or(false));
        // Flight cues on a man: running, no weapon, or seen fleeing.
        let flight_cue = |c: &PersonCues| c.motion.is_some_and(|m| m.gait == Gait::Rush) || c.unarmed || c.display == Display::Fleeing;
        let n_flight = rear.iter().filter(|r| flight_cue(&r.c)).count();
        let leader_pos = leader_id.and_then(find).map(|f| f.pos);
        let threat_dir = s.main_threat().map(|x| x.0).or(*threat_bearing).unwrap_or(facing);
        let fwd = V2::from_angle(threat_dir);
        let m_int = flight_weight(tr, cohesion);
        let mut w = 0.0;
        let mut upright_flight = 0;
        for r in &rear {
            let c = &r.c;
            let rush = c.motion.is_some_and(|m| m.gait == Gait::Rush);
            let mut kk = 1.0;
            // Running back with their NCO is a bound, not a flight cue.
            if rush && !led { kk *= k::AMB_RUSH_K.v(); }
            if c.unarmed { kk *= k::AMB_UNARMED_K.v(); }
            if c.display == Display::Fleeing { kk *= k::AMB_FLEEING_K.v(); }
            if n > 1 {
                // Several going back amplify each other's flight cues; men walking back with
                // their weapons, without such cues, are read one by one.
                if flight_cue(c) && !(led && !c.unarmed && c.display != Display::Fleeing) {
                    kk *= 1.0 + k::AMB_GROUP_K.v() * (n_flight - 1) as f64;
                    if !leader_among && !led { kk *= k::AMB_NO_LEADER_K.v(); }
                }
            } else {
                if !c.unarmed && c.motion.is_some_and(|m| m.gait == Gait::Walk) { kk *= k::AMB_BENIGN_ALONE_WALK.v(); }
                if leader_pos.is_some_and(|lp| (lp - r.pos).dot(fwd) < -5.0) { kk *= k::AMB_BENIGN_TO_LEADER.v(); }
            }
            if matches!(c.activity, Activity::CarryingCasualty | Activity::Treating) { kk *= k::AMB_BENIGN_CARRY.v(); }
            if ordered { kk *= k::AMB_ORDERED.v(); } else if led { kk *= k::AMB_LED.v(); }
            w += k::W_REARWARD.v() * kk;
            if c.posture != Some(Posture::Prone) && (rush || c.unarmed || c.display == Display::Fleeing) { upright_flight += 1; }
        }
        if n >= 2 && upright_flight >= 2 && !ordered && !leader_among && !led { w += k::W_ROUT.v(); }
        s.friends_falling_back.add(w * m_int * u, t);
    }

    // Own MG silent in a firefight.
    if let Some(tf) = s.own_mg_fired_at {
        let quiet = t - tf;
        if under_fire && quiet > k::MG_SILENT_S.v() && quiet < 300.0 { s.momentum_ev.add(-k::W_MG_SILENT.v() * u, t); }
    }

    // Leader: the first of my unit's succession list not believed down (one seen down is
    // still "the leader, down" for LEADER_DOWN_HOLD_S).
    let mut chosen: Option<PersonId> = None;
    let mut down_since: Option<Time> = None;
    for &m in members {
        if m == my_id { chosen = Some(m); break }
        let mark = find(m);
        if mark.is_some_and(|f| f.status == FriendStatus::Down) {
            if Some(m) == s.leader_id {
                let since = match s.leader { LeaderState::Down { since } => since, _ => t };
                if t - since < k::LEADER_DOWN_HOLD_S.v() { chosen = Some(m); down_since = Some(since); break }
            }
            continue;
        }
        chosen = Some(m);
        break;
    }
    if chosen != s.leader_id { s.leader = LeaderState::Unknown; s.leader_id = chosen; }
    s.leader = match chosen {
        None => LeaderState::Unknown,
        Some(m) if m == my_id => LeaderState::Myself,
        Some(_) if down_since.is_some() => LeaderState::Down { since: down_since.unwrap() },
        Some(m) => match leader_seen.filter(|_| Some(m) == leader_id) {
            Some(c) => if looks_pinned(&c, under_fire) { LeaderState::Pinned } else { LeaderState::Active },
            None => match find(m).map(|f| f.at) {
                None => LeaderState::Unknown,
                Some(last) => {
                    let lim = if under_fire { k::LEADER_CONTACT_FIRE_S.v() } else { k::LEADER_CONTACT_S.v() };
                    if t - last > lim { LeaderState::NotSeen { since: last } }
                    else if matches!(s.leader, LeaderState::Pinned) { LeaderState::Pinned } else { LeaderState::Active }
                }
            },
        },
    };

    // Perceived losses in my unit.
    let (mut known, mut down) = (0u32, 0u32);
    for &m in members {
        if m == my_id { continue }
        if let Some(f) = find(m) { known += 1; if f.status == FriendStatus::Down { down += 1; } }
    }
    s.unit_down_frac = if known > 0 { down as f64 / known as f64 } else { 0.0 };
    let _ = contacts;

    // Severity (docs/04 §3.2).
    let sat = k::EV_SAT.v();
    let threat = s.threat.iter().fold(0.0f64, |a, x| a.max(x.intensity));
    let leader = match s.leader { LeaderState::Down { .. } => 1.0, LeaderState::Pinned | LeaderState::NotSeen { .. } => 0.3, _ => 0.0 };
    // The threat intensity is what he hears and feels himself: in the nerve model it already acts
    // through suppression (near misses) and so is left out of the appraisal part.
    let appraisal = k::SEV_W_DOWN.v() * s.friends_down.above(prior, sat)
        + k::SEV_W_LOSSES.v() * s.unit_down_frac
        + k::SEV_W_PINNED.v() * s.friends_pinned.above(prior, sat)
        + k::SEV_W_FALLBACK.v() * s.friends_falling_back.above(prior, sat)
        + k::SEV_W_LEADER.v() * leader
        + k::SEV_W_ASSAULT.v() * s.enemy_assaulting.above(prior, sat)
        + k::SEV_W_FLANK.v() * s.flank_or_rear_threat.above(prior, sat);
    s.severity_appraisal = appraisal.clamp(0.0, 1.0);
    s.severity = (appraisal + k::SEV_W_THREAT.v() * threat + if isolated { k::SEV_W_ISOLATED.v() } else { 0.0 } + if wounded { k::SEV_W_WOUND.v() } else { 0.0 }).clamp(0.0, 1.0);
    s.momentum = (s.momentum_ev.v * 0.5).tanh();
    s.updated_at = t;
}

#[test]
fn successive_strikes_match_a_full_scan_of_this_observers_marks() {
    let mut friends = Vec::new();
    let mut positions = vec![V2::ZERO, V2::new(3.0, 4.0), V2::new(3.0, 3.999999999)];
    for i in 0..128 {
        let pos = V2::new(i as f64 * 12.0, 0.0);
        let status = if i % 4 == 1 { FriendStatus::Down } else { FriendStatus::Pinned };
        friends.push(FriendMark { who: PersonId(i), pos, at: 0.0, status, aboard: false });
        positions.extend([pos, pos, pos + V2::new(5.0, 0.0)]);
    }
    // Wrap to earlier marks, miss everyone, and start again with a shorter list.
    for marks in [&friends[..], &friends[..4], &friends[..1], &friends[..0]] {
        let mut nearby = strikes_near_friends(marks);
        for &p in positions.iter().chain(positions.iter().rev()).chain(&positions) {
            let expected = marks.iter().any(|m| m.status != FriendStatus::Down && m.pos.dist(p) < 5.0);
            assert_eq!(nearby(p), expected, "{p:?} with {} marks", marks.len());
        }
    }
}
