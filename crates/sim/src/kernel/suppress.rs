//! Suppression by fire that does not hit, in the kernel (docs/50; the law is rb-effects
//! `suppress`). Only with `SUPP_LAW` on: nothing here runs, and nothing is drawn, when it is off.
//!
//! An event is what a man perceives as one: the rounds of one trigger pull of a man's weapon
//! (one cue at the nearest miss of the pull: the trials' "single rounds and five-round bursts",
//! SASE II's "rounds per burst have little or no effect"), or one burst of a shell or grenade.
//! Each event at miss distance d puts each man it reaches down with the law's p for his
//! situation; a man put down is held `HOLD_S` (renewed by each event that puts him down) and the
//! nerve step makes him `Pinned` while it lasts (rb-senses `integrate`).
//!
//! Determinism: one draw per (man, event), from its own counter-based stream
//! `(seed, NERVE, "SUPP", tick, man, source point)`: no other stream moves, so the draws of every
//! other chance event are the same with the law on or off.
//!
//! Not covered (listed in docs/50 §3): rounds of vehicle and platform weapons (rb-sim
//! `platform`), rocket warheads and tank HE bursts (`he_burst`), demolitions and mines
//! (`engineering`), musket volleys of formed bodies (`musket`): they suppress by the near-miss
//! weights as before.
use super::Sim;
use rb_core::data::WeaponType;
use rb_core::rng::tag;
use rb_core::{PersonId, V2};
use rb_effects::suppress::{self as law, Cue, Situation};

/// Sub-tag of the suppression draws in the NERVE system ("SUPP").
const SUPP_TAG: u64 = 0x5355_5050;

impl Sim {
    /// One trigger pull of `shooter`'s weapon `wt` from `from`: one event for every man its
    /// rounds passed within reach of (the nearest miss of the pull) or struck.
    pub(super) fn supp_pass(&mut self, shooter: PersonId, from: V2, wt: &WeaponType, outcomes: &[rb_core::ports::RoundOutcome]) {
        let cue = Cue::of_weapon(wt);
        let mut ev: Vec<(usize, f64)> = Vec::new();
        let mut note = |i: usize, d: f64| match ev.iter_mut().find(|e| e.0 == i) {
            Some(e) => if d < e.1 { e.1 = d },
            None => ev.push((i, d)),
        };
        for o in outcomes {
            for &(v, miss, _) in &o.near { note(v.0 as usize, miss); }
            if let Some(h) = &o.hit { note(h.victim.0 as usize, 0.0); }
        }
        let side = self.w.person(shooter).side;
        for (i, d) in ev {
            // His own side's fire going out past him (a man beside or behind the muzzle) is not
            // incoming fire (rb-senses OUTGOING_SLACK_M, the same rule for the near-miss weights).
            let p = &self.w.persons[i];
            if p.side == side && p.pos.dist(from) <= d + 3.0 { continue }
            self.supp_event(i, d, cue, from);
        }
    }

    /// A burst of `filler_kg` (0: unknown, read as a grenade's) at `at`, answered for by `by`:
    /// one event for every man within its reach.
    pub(super) fn supp_burst(&mut self, by: PersonId, at: V2, filler_kg: f64) {
        let _ = by;
        let cue = Cue::of_filler(filler_kg);
        let reach = cue.reach_m();
        let near: Vec<(usize, f64)> = self.w.persons.iter().enumerate()
            .filter(|(_, p)| p.pos.dist_le(at, reach))
            .map(|(i, p)| (i, p.pos.dist(at))).collect();
        for (i, d) in near { self.supp_event(i, d, cue, at); }
    }

    /// One event at miss distance `d` from man `i`, its source at `src`.
    fn supp_event(&mut self, i: usize, d: f64, cue: Cue, src: V2) {
        let t = self.w.t;
        let p = &self.w.persons[i];
        if !p.can_act() || p.is_casualty() { return }
        // Under armour with his hatch shut he is in no danger the trials' men perceived ("reasoned
        // suppression": taking cover from perceived physical danger, BRYSON p. III-C-10): no event.
        // Head out of his hatch he is the trials' man, head and shoulders above his cover (U2, D).
        if let Some(a) = self.w.aboard_of(p.id) {
            if self.w.platform_type(a.platform).class.armoured() && !self.w.head_out(p, a) { return }
        }
        let parapet = self.w.terrain.excavation_at(p.pos).is_some_and(|e| e.parapet_height_m >= law::PARAPET_MIN_M.v());
        let r = law::ALONE_R_M.v();
        let alone = !self.w.persons.iter().enumerate().any(|(j, q)| j != i && q.side == p.side && q.can_act() && !q.is_casualty() && q.pos.dist_le(p.pos, r));
        let to_src = src - p.pos;
        let behind = to_src.len2() > 1e-6 && to_src.norm().dot(V2::from_angle(p.facing)) < 0.0;
        // At his gun, the event in front of its shield (SUPP_SHIELD, docs/50 §8): the shield is
        // frontal cover between him and the fire, as the trials' parapet.
        let shield = law::shield_on() && super::atgun::gun_of(&self.w, p.id).is_some_and(|g| {
            let pl = self.w.platform(g);
            p.pos.dist(pl.pos) <= law::SHIELD_R_M.v() && (src - pl.pos).len2() > 1e-6 && (src - pl.pos).norm().dot(V2::from_angle(pl.heading)) > 0.0
        });
        let pd = law::p_down(cue, d, Situation { parapet: parapet || shield, alone, behind });
        if pd <= 0.0 { return }
        let key = src.x.to_bits() ^ src.y.to_bits().rotate_left(32);
        let u = self.rng(&[tag::NERVE, SUPP_TAG, self.w.tick, i as u64, key]).f64();
        if u < pd {
            // (the drawn hold, SUPP_HOLD_DRAW: a stream of its own, drawn from only then)
            let mut hr = self.rng(&[tag::NERVE, SUPP_TAG ^ 0x484F_4C44, self.w.tick, i as u64, key]);
            let hold = law::hold_s(cue, &mut hr);
            let n = &mut self.w.persons[i].nerve;
            n.down_until = n.down_until.max(t + hold);
            n.down_bearing = (to_src.len2() > 1e-6).then(|| to_src.angle());
            // One mark per man put down (renewals included) in the run's record (docs/50 §5, for
            // T: the trials' drills read shares of events from it): with the law on only.
            let who = self.w.persons[i].id;
            self.w.log.push(rb_core::events::Event::Note { t, who: Some(who), text: if matches!(cue, Cue::Pass { .. }) { "supp down: pass".into() } else { "supp down: burst".into() } });
        }
    }
}
