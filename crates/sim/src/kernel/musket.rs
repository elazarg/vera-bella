//! Kernel mechanisms for close-order, muzzle-loading warfare (docs/07 §8, docs/06 §2.2), kept
//! out of the main kernel file: marching at a regulated cadence (`Act::March`), the melee thrust
//! (`Act::Strike`), fouling of black-powder weapons, and the state they keep per person. Every
//! path here is reached only through acts and weapon data that 1944 never uses, so 1944 runs are
//! unchanged (a fouling factor of exactly 1.0 for weapons without `fouling_per_round`).
use super::Sim;
use rb_core::belief::ContactKey;
use rb_core::body::{Mechanism, Region};
use rb_core::control::Act;
use rb_core::data::WeaponType;
use rb_core::events::Event;
use rb_core::person::{Busy, NerveState, Pace, Posture};
use rb_core::ports::{Hit, Stimulus};
use rb_core::rng::tag;
use rb_core::{PersonId, Time, V2};

/// Per-person state of these mechanisms, sized lazily (empty in 1944 runs).
#[derive(Clone, Debug, Default)]
pub struct CloseState {
    /// The cadence a man marches at, m/s, and the point he marches to (the cadence holds while
    /// that is his move target: a `Move` elsewhere or a `Stop` ends it).
    cadence: Vec<Option<(V2, f64)>>,
    /// Rounds fired since the piece was last cleaned.
    pub fired: Vec<u32>,
    /// Time of his last thrust.
    last_strike: Vec<Time>,
    /// Whether the line-fight record is kept (`Stats::line`): the catalogue has a black-powder
    /// weapon. Decided at the first probe.
    track: Option<bool>,
}

impl CloseState {
    fn fit(&mut self, n: usize) {
        if self.cadence.len() < n { self.cadence.resize(n, None); self.fired.resize(n, 0); self.last_strike.resize(n, -1e9); }
    }
}

/// Where a thrust lands, by region (grade D: a thrust at the body of a standing man goes to the
/// trunk most often, the arms that parry next, then the legs and head; no period return gives
/// shares, docs/07 §3.1). Cumulative weights over `Region::ALL` order: head, neck, thorax,
/// abdomen, pelvis, left arm, right arm, left leg, right leg.
const THRUST_REGION_CUM: [f64; 9] = [0.06, 0.10, 0.36, 0.58, 0.68, 0.77, 0.86, 0.93, 1.0];

impl Sim {
    /// The cadence cap on a man's speed this tick, m/s, if he marches in step to `dest`.
    pub(super) fn cadence_cap(&self, i: usize, dest: V2) -> Option<f64> {
        self.close.cadence.get(i).copied().flatten().filter(|c| c.0 == dest).map(|c| c.1)
    }

    /// Loading takes longer for every round fired since the piece was cleaned
    /// (`WeaponExtra::fouling_per_round`); exactly 1.0 for a weapon without fouling.
    pub(super) fn fouling_factor(&self, who: PersonId, wt: &WeaponType) -> f64 {
        match wt.extra.fouling_per_round {
            Some(f) => 1.0 + f.v() * self.close.fired.get(who.0 as usize).copied().unwrap_or(0) as f64,
            None => 1.0,
        }
    }

    /// Book a discharge of `who`'s black-powder weapon: fouling, and the smoke at his muzzle.
    pub(super) fn after_discharge(&mut self, who: PersonId, wt: &WeaponType, from: V2, aim: V2) {
        if wt.extra.fouling_per_round.is_some() {
            self.close.fit(self.w.persons.len());
            self.close.fired[who.0 as usize] += 1;
        }
        if let Some(s) = wt.extra.smoke_kg {
            let side = self.w.person(who).side.0.min(1) as usize;
            self.stats.line.shots[side].push((self.w.t, aim.dist(from)));
            let at = from + (aim - from).norm() * wt.extra.muzzle_ahead_m.map_or(0.7, |m| m.v());
            self.models.obscurants.discharge(&mut self.w, who, at, s.v());
        }
    }

    /// A misfire of a lock that fails without firing (`WeaponExtra::misfire`): drawn before the
    /// shot from its own stream; on a misfire the piece keeps its charge and has a stoppage
    /// (re-prime: `Act::ClearStoppage`). False for weapons whose stoppages follow the shot.
    pub(super) fn misfired(&mut self, who: PersonId, wt: &WeaponType) -> bool {
        if !wt.extra.misfire { return false }
        let mut r = self.rng(&[tag::BALLISTICS, 0x4D15, who.0 as u64, self.w.tick]);
        if !r.chance(self.misfire_p(wt.stoppage_per_round.v())) { return false }
        let side = self.w.person(who).side.0 as usize;
        self.stats.line.misfires[side.min(1)] += 1;
        let t = self.w.t;
        let pm = self.w.person_mut(who);
        if let Some(ws) = pm.kit.weapon.as_mut() { ws.stoppage = true; }
        pm.last_shot_t = t;
        true
    }

    /// Once a second, in runs with black-powder weapons: sample the two bodies for the line-fight
    /// record (`linefight::Sample`). Reads truth: a measure, not a percept.
    pub(super) fn line_probe(&mut self) {
        if self.w.tick % 10 != 0 { return }
        let track = *self.close.track.get_or_insert_with(|| self.w.catalogue.weapons.iter().any(|w| w.extra.smoke_kg.is_some()));
        if !track { return }
        let mut s = crate::linefight::Sample { t: self.w.t, ..Default::default() };
        let mut c = [V2::ZERO; 2];
        for p in &self.w.persons {
            let k = p.side.0.min(1) as usize;
            if p.nerve.state == NerveState::Broken || p.out_of_action { s.broken[k] += 1; continue }
            if !p.can_act() || p.is_casualty() { continue }
            s.able[k] += 1;
            c[k] = c[k] + p.pos;
        }
        if s.able[0] == 0 || s.able[1] == 0 { s.gap_m = f64::NAN; self.stats.line.samples.push(s); return }
        for k in 0..2 { c[k] = c[k] * (1.0 / s.able[k] as f64); }
        let u = (c[1] - c[0]).norm();
        let mut xs: [Vec<f64>; 2] = [vec![], vec![]];
        for p in &self.w.persons {
            if p.nerve.state == NerveState::Broken || p.out_of_action || !p.can_act() || p.is_casualty() { continue }
            xs[p.side.0.min(1) as usize].push((p.pos - c[0]).dot(u));
        }
        for x in xs.iter_mut() { x.sort_by(f64::total_cmp); }
        // The front of a body: the position its most forward tenth of able men have reached
        // (a few men run ahead or lag without moving the front).
        let q = |x: &Vec<f64>, f: f64| x[((x.len() - 1) as f64 * f).round() as usize];
        s.gap_m = (q(&xs[1], crate::linefight::FRONT_QUANTILE) - q(&xs[0], 1.0 - crate::linefight::FRONT_QUANTILE)).max(0.0);
        self.stats.line.samples.push(s);
    }

    /// `Act::March`: a move at the walk, capped at the cadence. A man in the ranks does not go to
    /// ground when pinned: he falters, stepping short at half the cadence (a pinned man's `Move`
    /// would be a crawl).
    pub(super) fn march(&mut self, who: PersonId, to: V2, speed: f64) {
        let pinned = self.w.person(who).nerve.state == NerveState::Pinned;
        if pinned {
            let p = self.w.person(who);
            if !p.body.capacities.can_walk() { return self.refuse(who, "cannot walk") }
            let to = self.w.terrain.clamp(to);
            if p.posture != Posture::Standing { self.change_posture(who, Posture::Standing); }
            let pm = self.w.person_mut(who);
            pm.move_to = Some(to); pm.pace = Pace::Walk;
        } else {
            self.apply_inner(who, Act::Move { to, pace: Pace::Walk });
        }
        let speed = if pinned { 0.5 * speed } else { speed };
        let p = self.w.person(who);
        let (dest, ok) = (p.move_to, p.move_to.is_some());
        self.close.fit(self.w.persons.len());
        self.close.cadence[who.0 as usize] = if ok { dest.map(|d| (d, speed.max(0.0))) } else { None };
    }

    /// Friends standing in the line of a thrust from `from` to `to` (within `THRUST_LINE_M` of it,
    /// between the two).
    fn friends_in_line(&self, who: PersonId, side: rb_core::Side, from: V2, to: V2) -> u32 {
        let d = to - from;
        let l = d.len();
        if l < 1e-9 { return 0 }
        let u = d * (1.0 / l);
        self.w.persons.iter().filter(|f| f.id != who && f.side == side && f.can_act() && !f.is_casualty() && f.posture != Posture::Prone)
            .filter(|f| { let r = f.pos - from; let a = r.dot(u); a > 0.1 && a < l - 0.1 && r.cross(u).abs() < super::THRUST_LINE_M })
            .count() as u32
    }

    /// `Act::Strike`: a bayonet thrust at a seen contact within reach. Arbitration checks the
    /// weapon, nerve, reach (truth, as `Treat` checks reach) and the time since his last
    /// thrust; the effects draw is the striker's skill against the target's guard.
    pub(super) fn strike(&mut self, who: PersonId, at: ContactKey) {
        let t = self.w.t;
        let p = self.w.person(who);
        if !matches!(p.busy, Busy::Free) { return self.refuse(who, "busy") }
        let Some(ws) = p.kit.weapon.as_ref() else { return self.refuse(who, "no weapon") };
        let wt = self.w.catalogue.weapon(ws.ty).clone();
        // From the saddle his blade (a sabre or lance, docs/22); on foot his bayonet.
        let blade = if self.w.riders.is_empty() { None } else { self.w.mounted(who).and_then(|r| r.blade).map(|b| b.strike) };
        let Some(b) = blade.or(wt.extra.bayonet) else { return self.refuse(who, "no bayonet") };
        if p.nerve.state == NerveState::Broken { return self.refuse(who, "routed") }
        if p.body.capacities.weapon_handling() < 0.2 { return self.refuse(who, "cannot handle weapon") }
        let k = at.0 as usize;
        if k >= self.w.persons.len() || p.belief.contact(at).is_none() { return self.refuse(who, "unknown contact") }
        let q = &self.w.persons[k];
        if q.side == p.side || q.body.dead || q.out_of_action { return self.refuse(who, "nothing to strike") }
        let range = q.pos.dist(p.pos);
        if range > b.reach_m.v() { return self.refuse(who, "out of reach") }
        if rb_senses::params::MELEE_REACH.v() >= 0.5 {
            let (from, to, side) = (p.pos, q.pos, p.side);
            if self.friends_in_line(who, side, from, to) > super::THRUST_PAST { return self.refuse(who, "friends in the way") }
        }
        self.close.fit(self.w.persons.len());
        if t < self.close.last_strike[who.0 as usize] + b.interval_s.v() { return self.refuse(who, "recovering from a thrust") }
        // His guard: a man standing to face the thrust, steady, with a weapon to parry, has the
        // full guard; turned away, fleeing, down or unarmed he has none (grade D factors).
        let to_striker = (p.pos - q.pos).angle();
        let facing = rb_core::geom::angle_diff(q.facing, to_striker).abs() < std::f64::consts::FRAC_PI_2;
        let guarded = facing && q.can_act() && !q.is_casualty() && q.nerve.state != NerveState::Broken && q.kit.weapon.is_some();
        // In the press he cannot lift his arms (`CROWD_PRESS`, kernel `bodyspace::press_room`).
        let room = self.press_room(who.0 as usize);
        let striker = p.body.capacities.weapon_handling() * if matches!(p.nerve.state, NerveState::Shaken | NerveState::FallingBack) { 0.6 } else { 1.0 } * room;
        let pw = (b.p_wound.v() * striker * if guarded { 1.0 } else { 2.5 }).clamp(0.0, 0.95);
        let (side, vside, victim) = (p.side, q.side, q.id);
        self.close.last_strike[who.0 as usize] = t;
        self.stats.line.strikes[side.0.min(1) as usize] += 1;
        let face = (q.pos - p.pos).angle();
        self.w.person_mut(who).facing = face;
        self.w.person_mut(who).last_shot_t = t;
        let mut rng = self.rng(&[tag::BALLISTICS, 0x5B, who.0 as u64, self.w.tick]);
        // What he wears takes the thrust (a shield, a corslet, a helmet: docs/29 §9.4); a blow
        // stopped by it is felt as a very near miss.
        let landed = rng.chance(pw);
        let wounds = if landed {
            let u = rng.f64();
            let region = Region::ALL[THRUST_REGION_CUM.iter().position(|&c| u < c).unwrap_or(8)];
            let from = self.w.person(who).pos;
            rb_effects::body::through_cover(self.w.person(victim), region, Mechanism::Blade, b.energy_j.v(), from, &mut rng).map(|e| (region, e))
        } else { None };
        if landed && wounds.is_none() { self.stats.line.strikes_stopped[side.0.min(1) as usize] += 1; }
        if let Some((region, energy_j)) = wounds {
            let hit = Hit { shooter: who, victim, region, mechanism: Mechanism::Blade, energy_j, velocity: 0.0, range_m: range };
            self.loose_dirty = true;
            self.stats.line.strike_wounds[side.0.min(1) as usize] += 1;
            self.w.log.push(Event::Hit { t, shooter: who, victim, region, energy_j: hit.energy_j, range_m: range });
            let already_down = self.w.person(victim).is_casualty() || !self.w.person(victim).can_act();
            if already_down { self.stats.hits_on_casualties += 1 } else { self.stats.on_hit(side, vside, wt.class, range); }
            self.stimuli.push(Stimulus::Hit { shooter: who, victim, region });
            self.models.body.apply_hit(&mut self.w, &hit, &mut rng);
            if !self.w.riders.is_empty() { self.colour_taken(who, victim); }
        } else {
            // A thrust that misses or is parried is felt as a very near miss.
            self.stimuli.push(Stimulus::NearMiss { shooter: who, victim, miss_m: 0.3, supersonic: false, from: self.w.person(who).pos });
        }
    }
}
