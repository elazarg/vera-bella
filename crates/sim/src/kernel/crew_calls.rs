//! Short warnings inside a vehicle. Each seat still has to find targets
//! through its own ports. Only the acting commander receives the call.
use super::platform::{crew_rep, seated};
use super::Sim;
use rb_core::belief::{ContactKey, ContactSource, VehicleContact, VehicleReport};
use rb_core::person::{Busy, NerveState};
use rb_core::platform::{Platform, PlatformClass, SlotRole};
use rb_core::ports::Schedule;
use rb_core::rng::tag;
use rb_core::{PersonId, Rng, Time, World, V2};
use rb_senses::params::{AGE_ERR_RATE, REPORT_ERR_M};

/// One short call at a time, e.g. "tank, two o'clock, eight hundred".
/// Five words at the ordinary voice rate and 30 s before repeating a
/// warning of the same vehicle are modelling assumptions (grade D).
const REPEAT_S: f64 = 30.0;
fn duration_s() -> f64 { 5.0 / rb_comms::params::VOICE_WORDS_PER_S.v() }

#[derive(Clone, Default, Debug)]
pub(super) struct Channel {
    pending: Option<(PersonId, VehicleReport)>,
    recent: Vec<(PersonId, ContactKey, Time)>,
}

fn crew(w: &World, pl: &Platform, sched: &Schedule, id: PersonId) -> bool {
    let Some(a) = w.aboard_of(id) else { return false };
    let p = w.person(id);
    a.platform == pl.id && seated(w, pl, a.slot as usize) == Some(id)
        && w.catalogue.platform(pl.ty).slots[a.slot as usize].role != SlotRole::Passenger
        && sched.active(id.0 as usize) && p.side == pl.side && p.nerve.state != NerveState::Broken
}

fn can_call(c: &VehicleContact, pl: &Platform, t: Time) -> bool {
    c.visible && c.last_seen == t && c.visually_identified && c.source == ContactSource::Seen
        && !c.heard_only && !c.knocked_out && c.side.is_some_and(|s| s != pl.side)
        && c.class.is_some_and(|k| k.armoured() || k == PlatformClass::Gun)
}

fn warning(seed: u64, sender: PersonId, c: &VehicleContact) -> VehicleReport {
    // A persistent description error for this speaker and contact. Repeating
    // the call or changing the perception rate cannot average it away.
    let mut rng = Rng::stream(seed, &[tag::PLATFORM, 0xCA11, sender.0 as u64, c.key.0 as u64]);
    let err_m = c.err_m.hypot(REPORT_ERR_M.v());
    let sd = err_m / std::f64::consts::SQRT_2;
    VehicleReport {
        key: c.key, sender, side: c.side.expect("identified enemy"),
        class: if c.class == Some(PlatformClass::Gun) { PlatformClass::Gun } else { PlatformClass::Tank },
        pos: c.pos + V2::new(rng.gauss(0.0, sd), rng.gauss(0.0, sd)),
        err_m, observed_at: c.last_seen,
    }
}

impl Sim {
    pub(super) fn crew_calls(&mut self, sched: &Schedule) {
        let t = self.w.t;
        self.plat.calls.resize_with(self.w.platforms.len(), Channel::default);
        for (pl, channel) in self.w.platforms.iter().zip(&mut self.plat.calls) {
            let ready = !pl.destroyed && !pl.knocked_out && pl.burning.is_none() && !pl.coarse;
            let Some(to) = ready.then(|| crew_rep(&self.w, pl)).flatten().filter(|&id| crew(&self.w, pl, sched, id)) else {
                channel.pending = None;
                continue
            };
            if let Some((recipient, mut r)) = channel.pending.take() {
                // Interrupt the call if either party leaves their post. The
                // target can meanwhile vanish, move or turn without changing it.
                if recipient == to && crew(&self.w, pl, sched, r.sender) {
                    let age = t - r.observed_at;
                    if age + 1e-9 < duration_s() {
                        channel.pending = Some((recipient, r));
                        continue
                    }
                    r.err_m += AGE_ERR_RATE.v() * age;
                    let i = to.0 as usize;
                    self.w.persons[i].belief.note_vehicle_report(r);
                    channel.recent.push((to, r.key, r.observed_at));
                    if !sched.due(i) { self.wake[i] = true; }
                }
            }
            // The nearest fresh warning first. Crew share the recent calls,
            // with no access to what the commander or any other tank knows.
            channel.recent.retain(|&(recipient, _, at)| recipient == to && t - at < REPEAT_S);
            let mut best: Option<(PersonId, &VehicleContact, f64)> = None;
            for &id in pl.crew.iter().flatten() {
                let i = id.0 as usize;
                if id == to || !sched.due(i) || !crew(&self.w, pl, sched, id) { continue }
                let p = self.w.person(id);
                if matches!(p.busy, Busy::Speaking { .. }) || self.speaking[i].is_some_and(|s| s.1 > t) { continue }
                for c in &p.belief.vehicles {
                    if !can_call(c, pl, t) || channel.recent.iter().any(|&(_, k, _)| k == c.key) { continue }
                    let range = c.pos.dist(p.pos);
                    if best.is_none_or(|(_, _, d)| range < d) { best = Some((id, c, range)); }
                }
            }
            if let Some((sender, c, _)) = best {
                channel.pending = Some((to, warning(self.w.seed, sender, c)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_core::platform::{platform_key, PlatformId};
    use rb_core::Side;

    fn fixture() -> (Sim, PersonId, PersonId, VehicleContact) {
        let sc = crate::scenario::find("singling").unwrap();
        let w = (sc.build)(&Default::default(), &(sc.terrain)());
        let pl = &w.platforms[0];
        let ty = w.catalogue.platform(pl.ty);
        let commander = pl.crew_in(ty, SlotRole::Commander).unwrap();
        let gunner = pl.crew_in(ty, SlotRole::Gunner).unwrap();
        // Deliberately absent from the world. The speaker's sight is all
        // that is available to the relay, including when the call arrives.
        let c = VehicleContact {
            key: platform_key(PlatformId(500)), side: Some(Side(1 - pl.side.0)),
            class: Some(PlatformClass::TankDestroyer), type_name: Some("test type"),
            visible: true, visually_identified: true, source: ContactSource::Seen,
            pos: pl.pos + V2::new(800.0, 0.0), err_m: 4.5, last_seen: w.t,
            last_heard: w.t, last_fired: w.t, moving: true, heading: 1.5,
            turret_bearing: Some(1.7), knocked_out: false, heard_only: false,
        };
        let controllers = crate::default_controllers(&w);
        (Sim::new(w, crate::default_models(), controllers), commander, gunner, c)
    }

    #[test]
    fn a_delayed_local_warning_carries_only_what_was_said() {
        let (mut sim, to, from, c) = fixture();
        let mut sched = Schedule::all(sim.w.persons.len(), 0.5);
        sched.state[to.0 as usize] = Schedule::LISTENING;
        sim.w.person_mut(from).belief.vehicles.push(c.clone());
        sim.crew_calls(&sched);
        let r = warning(sim.w.seed, from, &c);
        assert_eq!(sim.plat.calls[0].pending, Some((to, r)));
        assert_ne!(r.pos, c.pos);
        // Neither seeing a different position nor losing the sight rewrites the call.
        sim.w.t = c.last_seen + duration_s() - 0.5;
        sim.w.person_mut(from).belief.vehicles[0].pos = V2::ZERO;
        sim.crew_calls(&sched);
        assert!(sim.w.person(to).belief.vehicle(c.key).is_none());
        sim.w.person_mut(from).belief.vehicles.clear();
        sim.w.t += 0.5;
        // The normal platform perception pass must finish the call even
        // when nobody in the vehicle is due to take a fresh look.
        sched.state.fill(Schedule::LISTENING);
        sim.platform_senses(&sched);
        assert!(sim.wake[to.0 as usize]);
        let recipients: Vec<_> = sim.w.persons.iter().filter(|p| p.belief.vehicle(c.key).is_some()).map(|p| p.id).collect();
        assert_eq!(recipients, [to]);
        let v = sim.w.person(to).belief.vehicle(c.key).unwrap();
        assert_eq!((v.source, v.pos, v.last_seen), (ContactSource::Reported(from), r.pos, c.last_seen));
        assert_eq!((v.side, v.class), (c.side, Some(PlatformClass::Tank)));
        assert!(v.err_m > r.err_m && r.err_m > c.err_m);
        assert!(!v.visible && !v.visually_identified && !v.moving && !v.heard_only);
        assert!(!v.own_firing_mark());
        assert_eq!((v.type_name, v.turret_bearing, v.heading), (None, None, 0.0));
        assert!(v.last_heard < 0.0 && v.last_fired < 0.0);
        // A fresh sight on each tick is still one warning.
        let again = VehicleContact { last_seen: sim.w.t, ..c };
        assert_eq!(warning(sim.w.seed, from, &again).pos, r.pos);
        sched.state[from.0 as usize] = Schedule::DUE;
        sim.w.person_mut(from).belief.vehicles.push(again);
        sim.crew_calls(&sched);
        assert!(sim.plat.calls[0].pending.is_none());
    }

    #[test]
    fn only_a_current_personal_identification_can_start_a_call() {
        let (mut sim, to, from, c) = fixture();
        let sched = Schedule::all(sim.w.persons.len(), 0.5);
        for skipped in [
            VehicleContact { visually_identified: false, ..c },
            VehicleContact { visible: false, ..c },
            VehicleContact { last_seen: c.last_seen - 1.0, ..c },
            VehicleContact { source: ContactSource::Reported(to), ..c },
            VehicleContact { source: ContactSource::Heard, ..c },
            VehicleContact { side: None, ..c },
            VehicleContact { side: Some(sim.w.person(to).side), ..c },
            VehicleContact { class: Some(PlatformClass::Truck), ..c },
            VehicleContact { knocked_out: true, ..c },
        ] {
            sim.w.person_mut(from).belief.vehicles = vec![skipped];
            sim.crew_calls(&sched);
            assert!(sim.plat.calls[0].pending.is_none());
        }
        let near = VehicleContact {
            key: platform_key(PlatformId(501)), class: Some(PlatformClass::Gun),
            pos: sim.w.platforms[0].pos + V2::new(100.0, 0.0), ..c
        };
        sim.w.person_mut(from).belief.vehicles = vec![c, near.clone()];
        sim.crew_calls(&sched);
        let (_, r) = sim.plat.calls[0].pending.unwrap();
        assert_eq!((r.key, r.class), (near.key, PlatformClass::Gun));
    }

    #[test]
    fn an_inactive_crew_or_an_interrupted_call_cannot_warn() {
        let (mut sim, to, from, c) = fixture();
        let sched = Schedule::all(sim.w.persons.len(), 0.5);
        sim.w.person_mut(from).belief.vehicles.push(c.clone());
        sim.w.platforms[0].coarse = true;
        sim.crew_calls(&sched);
        assert!(sim.plat.calls[0].pending.is_none());
        sim.w.platforms[0].coarse = false;
        sim.crew_calls(&sched);
        assert!(sim.plat.calls[0].pending.is_some());
        sim.w.aboard[from.0 as usize] = None;
        sim.w.t += duration_s();
        sim.crew_calls(&sched);
        assert!(sim.w.person(to).belief.vehicle(c.key).is_none());
        assert!(sim.plat.calls[0].pending.is_none());
    }

    #[test]
    fn a_successor_needs_a_fresh_call() {
        let (mut sim, commander, gunner, c) = fixture();
        let pl = &sim.w.platforms[0];
        let loader = pl.crew_in(sim.w.catalogue.platform(pl.ty), SlotRole::Loader).unwrap();
        let sched = Schedule::all(sim.w.persons.len(), 0.5);
        sim.w.person_mut(loader).belief.vehicles.push(c.clone());
        sim.crew_calls(&sched);
        assert_eq!(sim.plat.calls[0].pending.unwrap().0, commander);
        sim.w.person_mut(commander).body.dead = true;
        sim.w.t += duration_s();
        sim.w.person_mut(loader).belief.vehicles[0].last_seen = sim.w.t;
        sim.crew_calls(&sched);
        assert!(sim.w.person(gunner).belief.vehicle(c.key).is_none());
        assert_eq!(sim.plat.calls[0].pending.unwrap().0, gunner);
        sim.w.t += duration_s();
        sim.crew_calls(&sched);
        assert_eq!(sim.w.person(gunner).belief.vehicle(c.key).unwrap().source, ContactSource::Reported(loader));
        assert!(sim.w.person(commander).belief.vehicle(c.key).is_none());
    }

    #[test]
    fn a_warning_can_classify_only_a_consistent_shape_and_preserves_own_sight() {
        let (mut sim, to, from, c) = fixture();
        let r = warning(sim.w.seed, from, &c);
        let b = &mut sim.w.person_mut(to).belief;
        let shape = VehicleContact {
            visually_identified: false, side: None, class: None, type_name: None,
            pos: r.pos + V2::new(1.0, 0.0), last_seen: c.last_seen + 1.0,
            turret_bearing: None, ..c
        };
        b.vehicles.push(shape.clone());
        b.note_vehicle_report(VehicleReport { pos: r.pos + V2::new(300.0, 0.0), ..r });
        assert_eq!(b.vehicles, [shape.clone()]);
        b.note_vehicle_report(r);
        assert_eq!(b.vehicles, [VehicleContact { side: Some(r.side), class: Some(r.class), ..shape }]);
        b.vehicles[0] = c.clone();
        b.note_vehicle_report(r);
        assert_eq!(b.vehicles, [c]);
    }
}
