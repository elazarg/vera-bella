//! Per-run counters and end-of-run summary, the inputs to engagement-level validation.
use rb_core::data::WeaponClass;
use rb_core::events::Event;
use rb_core::{Side, Time, World, V2};

pub fn class_ix(c: WeaponClass) -> usize { match c { WeaponClass::Rifle => 0, WeaponClass::Carbine => 1, WeaponClass::Smg => 2, WeaponClass::Lmg => 3, WeaponClass::Gpmg => 4, WeaponClass::Pistol => 5, WeaponClass::Grenade => 6 } }
pub const CLASS_NAMES: [&str; 7] = ["rifle", "carbine", "smg", "lmg", "gpmg", "pistol", "grenade"];

/// Width of a range bin: 50 yd, the bands of ORO-T-160 Table 1 (docs/03 section 4 row 5).
pub const RANGE_BIN_M: f64 = 45.72;
/// Bins 0..9 cover 0-450 yd; the last bin takes everything beyond.
pub const RANGE_BINS: usize = 10;
pub fn range_bin(r: f64) -> usize { ((r / RANGE_BIN_M).max(0.0) as usize).min(RANGE_BINS - 1) }

#[derive(Clone, Debug, Default)]
pub struct Stats {
    /// Rounds fired by side and weapon class.
    pub rounds: [[u64; 7]; 2],
    /// Hits on the enemy by side and weapon class.
    pub hits: [[u64; 7]; 2],
    pub fratricide_hits: [u64; 2],
    pub fratricide_by_class: [u64; 7],
    /// Rounds and fragments that struck men already down (not counted as hits).
    pub hits_on_casualties: u64,
    pub grenades: [u64; 2],
    pub smoke: [u64; 2],
    pub near_misses: [u64; 2],
    pub first_shot_t: Option<Time>,
    /// Distance from the first shooter to the nearest enemy at the first shot, m.
    pub opening_range_m: Option<f64>,
    pub hit_ranges: Vec<f64>,
    /// Rounds fired (by range from the shooter to his aim point) and enemy hits (by range to the
    /// man hit), in 50 yd bins (`RANGE_BIN_M`), for the per-range comparison with ORO-T-160.
    /// Indexed [weapon class][bin] (`class_ix`).
    pub range_rounds: [[u64; RANGE_BINS]; 7],
    pub range_hits: [[u64; RANGE_BINS]; 7],
    pub msgs_sent: u64,
    pub msgs_received: u64,
    pub msgs_lost: u64,
    pub refused: u64,
    pub refused_by: std::collections::BTreeMap<&'static str, u64>,
    pub fidelity_switches: u64,
}
impl Stats {
    pub fn new(_n: usize) -> Stats { Stats::default() }
    pub fn on_shot(&mut self, side: Side, c: WeaponClass, rounds: u32, pos: V2, aim: V2, w: &World, t: Time) {
        self.rounds[side.0 as usize][class_ix(c)] += rounds as u64;
        self.range_rounds[class_ix(c)][range_bin(aim.dist(pos))] += rounds as u64;
        if self.first_shot_t.is_none() {
            self.first_shot_t = Some(t);
            self.opening_range_m = w.persons.iter().filter(|p| p.side != side && p.can_act()).map(|p| p.pos.dist(pos)).fold(None, |a: Option<f64>, d| Some(a.map_or(d, |x| x.min(d))));
        }
    }
    pub fn on_hit(&mut self, side: Side, victim_side: Side, c: WeaponClass, range: f64) {
        if side == victim_side { self.fratricide_hits[side.0 as usize] += 1; self.fratricide_by_class[class_ix(c)] += 1; return }
        self.hits[side.0 as usize][class_ix(c)] += 1;
        self.hit_ranges.push(range);
        self.range_hits[class_ix(c)][range_bin(range)] += 1;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { AttackerTookObjective, DefenderHeld, AttackerBroken, DefenderBroken, TimeLimit }

/// End-of-run summary for one side.
#[derive(Clone, Debug, Default)]
pub struct SideSummary {
    pub strength: usize,
    pub killed: usize,
    pub wounded: usize,
    /// Unable to fight at the end (dead, unconscious, immobile).
    pub incapacitated: usize,
    pub broken: usize,
    pub rounds: u64,
    pub hits: u64,
}

#[derive(Clone, Debug)]
pub struct RunSummary {
    pub seed: u64,
    pub outcome: Outcome,
    pub duration_s: f64,
    pub sides: [SideSummary; 2],
    pub stats: Stats,
    /// Wall-clock seconds the run took.
    pub cpu_s: f64,
    pub ticks: u64,
    /// Men hit at least once (any side), and of those killed (dead at end).
    pub men_hit: u32,
    pub men_hit_killed: u32,
    /// Men who survived a wound, by the region of their principal (most severe) wound (index =
    /// Region::ALL order). One region per man, as in Reister 1973 Table 45, which counts the
    /// wounded by location and puts a man of several mortal wounds under "body generally"
    /// (10.3 % of KIA, 0.1 % of nonfatal cases). Before 2026-12-08 every wound of a survivor was
    /// counted, so a man with six grenade fragments weighed six times a man with one bullet.
    pub survivor_wound_regions: [u32; 9],
    /// First time half the attacker's able men were within `ARRIVAL_M` of the objective (the
    /// end of an approach march; fidelity consistency of march times), s.
    pub arrival_t: Option<Time>,
    /// Man-seconds carried by Elements, and refinements by trigger (`fidelity::LodState`).
    pub element_man_s: f64,
    pub refined: std::collections::BTreeMap<&'static str, u64>,
}

/// Distance from the objective that counts as arrival for `RunSummary::arrival_t`, m.
pub const ARRIVAL_M: f64 = 1500.0;

pub fn summarise(w: &World, stats: &Stats, outcome: Outcome, seed: u64, cpu_s: f64) -> RunSummary {
    let mut sides: [SideSummary; 2] = Default::default();
    for p in &w.persons {
        let s = &mut sides[p.side.0 as usize];
        s.strength += 1;
        if p.body.dead { s.killed += 1 } else if p.body.is_wounded() { s.wounded += 1 }
        if p.is_casualty() { s.incapacitated += 1 }
        if p.nerve.state == rb_core::person::NerveState::Broken { s.broken += 1 }
    }
    for i in 0..2 { sides[i].rounds = stats.rounds[i].iter().sum(); sides[i].hits = stats.hits[i].iter().sum(); }
    let _ = w.log.events.iter().filter(|e| matches!(e, Event::Died { .. })).count();
    let (mut men_hit, mut men_hit_killed, mut regions) = (0, 0, [0u32; 9]);
    for p in &w.persons {
        if p.body.wounds.is_empty() { continue }
        men_hit += 1;
        if p.body.dead { men_hit_killed += 1; continue }
        // the most severe wound, the first of equal severity
        let principal = p.body.wounds.iter().reduce(|a, b| if b.ais > a.ais { b } else { a });
        if let Some(i) = principal.and_then(|wd| rb_core::body::Region::ALL.iter().position(|r| *r == wd.region)) { regions[i] += 1; }
    }
    RunSummary { seed, outcome, duration_s: w.t, sides, stats: stats.clone(), cpu_s, ticks: w.tick, men_hit, men_hit_killed, survivor_wound_regions: regions, arrival_t: None, element_man_s: 0.0, refined: Default::default() }
}
