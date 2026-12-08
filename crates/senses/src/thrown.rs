//! Thrown objects (hand grenades; later bombs, fire pots): seen in the air, seen lying, heard
//! landing (P2: a man knows of a grenade only through his own senses or a comrade's shout; P3:
//! the object itself is truth, `World::thrown`).
//!
//! Each channel is decided once per (observer, object) by a fixed draw, compared with the
//! chance the conditions of each look give (P7: the same seed gives the same sightings, and a
//! man looking more often does not get more chances at the same object, only earlier ones).
use crate::params as k;
use crate::{attention_base, sector_factor, HumanSenses};
use rb_core::ports::{Percept, Schedule};
use rb_core::rng::tag;
use rb_core::world::SoundKind;
use rb_core::{Rng, World, V2};

impl HumanSenses {
    /// Percepts of thrown objects for this step: `Percept::Incoming` for each one coming down,
    /// lying or landing within INCOMING_RANGE_M of the observer that he sees or hears.
    pub(crate) fn thrown(&mut self, w: &World, sched: &Schedule, out: &mut [Vec<Percept>]) {
        let t = w.t;
        // Window for the landing sound: since the previous perception step.
        let since = self.last_t.filter(|&x| x < t).unwrap_or(t - 0.5);
        self.last_t = Some(t);
        if w.thrown.is_empty() { return }
        let light = k::LIGHT_DAY.v() * w.light.ambient;
        let range = k::INCOMING_RANGE_M.v();
        for g in &w.thrown {
            if t < g.released_at { continue } // still in the hand: the throw is seen as such (`vision`)
            let airborne = t < g.lands_at;
            let heard_now = g.lands_at > since && g.lands_at <= t;
            if heard_now {
                self.land_maskers.clear();
                self.land_maskers.extend(w.noise.recent.iter().filter(|x| matches!(x.kind, SoundKind::Shot | SoundKind::Explosion | SoundKind::Crack)).map(|x| (x.pos, x.db_1m, x.t)));
            }
            let land_z = w.terrain.burst_base(g.land);
            let cut = w.terrain.excavation_at(g.land);
            let in_cut = cut.is_some();
            // Whatever his error along it, a man sees or hears that it has dropped into a trench
            // or hole (it vanishes below the edge, it clatters on the floor): the place he makes
            // out is in that cut.
            let place = |p: V2| match cut { Some(e) if !e.contains(p) => e.snap(p), _ => p };
            for (o, obs) in w.persons.iter().enumerate() {
                if obs.id == g.thrower || !obs.can_act() || !sched.active(o) { continue }
                let d = obs.pos.dist(g.land);
                if d > range { continue }
                let due = sched.due(o);
                if !due && !heard_now { continue }
                let mut rng = Rng::stream(w.seed, &[tag::PERCEPTION, 0x7E40, g.serial, o as u64]);
                let (u_air, u_ground, u_hear) = (rng.f64(), rng.f64(), rng.f64());
                let bias = V2::new(rng.normal(), rng.normal());
                let eye = obs.eye(w.body_base(obs));
                let att = attention_base(obs) * light;
                if due {
                    if airborne {
                        // Where it is now on a lob from the thrower's hand (~1.5 m up) to the
                        // ground where it lands, apex a quarter of the throw above the chord.
                        let f = ((t - g.released_at) / (g.lands_at - g.released_at).max(1e-6)).clamp(0.0, 1.0);
                        let p = g.from.lerp(g.land, f);
                        let z0 = w.ground_at(g.from) + 1.5;
                        let z = z0 + (land_z - z0) * f + g.from.dist(g.land) * f * (1.0 - f);
                        let at = p.with_z(z);
                        let s = w.terrain.sight(eye, at);
                        if !s.blocked {
                            let r = eye.dist(at);
                            let mut pr = k::INCOMING_SEE_AIR.v() * sector_factor(obs, (p - obs.pos).angle()) * att * s.transmittance * self.smoke_ts(w, eye, at) * (-r / k::INCOMING_SEE_AIR_M.v()).exp();
                            // He has the thrower in view: he sees the arm come over and follows the throw.
                            if self.is_tracking(obs.id, g.thrower) { pr *= k::INCOMING_SAW_THROW_K.v(); }
                            if u_air < pr.min(k::INCOMING_SEE_MAX.v()) {
                                let sd = k::INCOMING_ERR_AIR_BASE_M.v() + k::INCOMING_ERR_AIR_FRAC.v() * d;
                                out[o].push(Percept::Incoming { at: place(g.land + bias * sd), landed: false, heard: false });
                                continue;
                            }
                        }
                    } else {
                        // Lying on the ground (or the floor of the cut it dropped into).
                        let at = g.land.with_z(land_z + 0.05);
                        let s = w.terrain.sight(eye, at);
                        if !s.blocked {
                            let pr = k::INCOMING_SEE_GROUND.v() * sector_factor(obs, (g.land - obs.pos).angle()) * att * s.transmittance * self.smoke_ts(w, eye, at) * (-d / k::INCOMING_SEE_GROUND_M.v()).exp();
                            if u_ground < pr.min(k::INCOMING_SEE_MAX.v()) {
                                let sd = k::INCOMING_ERR_GROUND_BASE_M.v() + k::INCOMING_ERR_GROUND_FRAC.v() * d;
                                out[o].push(Percept::Incoming { at: place(g.land + bias * sd), landed: true, heard: false });
                                continue;
                            }
                        }
                    }
                }
                if heard_now {
                    // The thud on hard ground (a trench floor, duckboards), damped on soft ground
                    // and grass: an impulse, masked by ambient noise and by reports arriving
                    // within ~50 ms of it, not by the 1-s average (as a shot, `shot_snr`).
                    let db = w.catalogue.throwable(g.ty).land_db.v() - if in_cut { 0.0 } else { k::LAND_SOFT_DB.v() };
                    let snr = Self::shot_snr(w, obs, Self::threshold_rise_db(obs), g.land, db, g.lands_at, &self.land_maskers).unwrap_or(f64::NEG_INFINITY);
                    if snr >= k::LAND_SNR_DB.v() && u_hear < k::INCOMING_HEAR_P.v() {
                        let sd = k::INCOMING_ERR_HEARD_BASE_M.v() + k::INCOMING_ERR_HEARD_FRAC.v() * d;
                        out[o].push(Percept::Incoming { at: place(g.land + bias * sd), landed: true, heard: true });
                    }
                }
            }
        }
    }
}
