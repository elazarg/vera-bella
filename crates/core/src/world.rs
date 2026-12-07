//! Ground truth. Only the kernel and subsystem models touch this (P3).
use crate::data::Catalogue;
use crate::events::EventLog;
use crate::org::Unit;
use crate::person::Person;
use crate::terrain::Terrain;
use crate::{PersonId, Side, Time, UnitId, V2};

/// A transient sound, for the noise field and hearing.
#[derive(Clone, Debug)]
pub struct Sound {
    pub pos: V2,
    /// Level at 1 m, dB SPL.
    pub db_1m: f64,
    pub t: Time,
    pub source: Option<PersonId>,
    pub kind: SoundKind,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundKind { Shot, Explosion, Voice, Whistle, Crack }

#[derive(Clone, Debug)]
pub struct NoiseField {
    /// Ambient level, dB SPL (quiet countryside ~35-45).
    pub ambient_db: f64,
    /// Recent transient sounds (kept for `memory_s`).
    pub recent: Vec<Sound>,
    pub memory_s: f64,
}
impl NoiseField {
    /// Equivalent masking noise level at p, dB, averaged over the last second.
    /// Impulses are converted to a 1 s equivalent level with a crude duration factor (-20 dB per shot).
    pub fn level_at(&self, p: V2, t: Time) -> f64 {
        let mut e = 10f64.powf(self.ambient_db / 10.0);
        for s in &self.recent {
            let age = t - s.t;
            if !(0.0..=1.0).contains(&age) || s.kind == SoundKind::Voice || s.kind == SoundKind::Whistle { continue }
            let r = s.pos.dist(p).max(1.0);
            let l = s.db_1m - 20.0 * r.log10() - 20.0;
            e += 10f64.powf(l / 10.0);
        }
        10.0 * e.log10()
    }
    pub fn prune(&mut self, t: Time) { let m = self.memory_s; self.recent.retain(|s| t - s.t <= m); }
}

#[derive(Clone, Debug)]
pub struct SideInfo { pub name: String }

#[derive(Clone, Debug)]
pub struct World {
    pub t: Time,
    pub tick: u64,
    /// Tick length, s.
    pub dt: f64,
    pub seed: u64,
    pub terrain: Terrain,
    pub catalogue: Catalogue,
    pub sides: Vec<SideInfo>,
    pub persons: Vec<Person>,
    pub units: Vec<Unit>,
    pub noise: NoiseField,
    pub log: EventLog,
    pub next_msg: u64,
}
impl World {
    pub fn person(&self, id: PersonId) -> &Person { &self.persons[id.0 as usize] }
    pub fn person_mut(&mut self, id: PersonId) -> &mut Person { &mut self.persons[id.0 as usize] }
    pub fn unit(&self, id: UnitId) -> &Unit { &self.units[id.0 as usize] }
    pub fn unit_mut(&mut self, id: UnitId) -> &mut Unit { &mut self.units[id.0 as usize] }
    pub fn ground_at(&self, p: V2) -> f64 { self.terrain.ground(p) }
    /// Acting leader: first member in succession order who can act and is not broken.
    pub fn unit_leader(&self, u: UnitId) -> Option<PersonId> {
        self.unit(u).members.iter().copied().find(|&m| { let p = self.person(m); p.can_act() && !p.is_casualty() })
    }
    pub fn rng(&self, tags: &[u64]) -> crate::Rng { crate::Rng::stream(self.seed, tags) }
    pub fn side_of(&self, id: PersonId) -> Side { self.person(id).side }
}
