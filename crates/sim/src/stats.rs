//! Per-run counters and end-of-run summary, the inputs to engagement-level validation.
use rb_core::data::WeaponClass;
use rb_core::events::Event;
use rb_core::{Side, Time, World, V2};

pub mod record;

pub fn class_ix(c: WeaponClass) -> usize { match c { WeaponClass::Rifle => 0, WeaponClass::Carbine => 1, WeaponClass::Smg => 2, WeaponClass::Lmg => 3, WeaponClass::Gpmg => 4, WeaponClass::Pistol => 5, WeaponClass::Grenade => 6,
    // Vehicle guns and infantry anti-tank weapons (docs/14) are counted with the explosive arms.
    WeaponClass::AntiTank | WeaponClass::Cannon => 6 } }
/// Report labels of the classes. The last takes grenades, infantry anti-tank weapons and the
/// rounds of vehicle and towed guns that strike men (`class_ix`); the vehicle guns' own shots
/// and strikes on vehicles are counted apart (`VehicleSummary::gun_rounds`, `gun_hit_ranges`).
pub const CLASS_NAMES: [&str; 7] = ["rifle", "carbine", "smg", "lmg", "gpmg", "pistol", "explosive/gun"];

/// Width of a range bin: 50 yd, the bands of ORO-T-160 Table 1 (docs/03 section 4 row 5).
pub const RANGE_BIN_M: f64 = 45.72;
/// Bins 0..9 cover 0-450 yd; the last bin takes everything beyond.
pub const RANGE_BINS: usize = 10;
pub fn range_bin(r: f64) -> usize { ((r / RANGE_BIN_M).max(0.0) as usize).min(RANGE_BINS - 1) }

/// The end rule a run first met (`crate::end`): when, which (its label, or the outcome's name for
/// the built-in rules), its result, and how long the run goes on after it (`run_on_s`, docs/11
/// §4: a pursuit, a withdrawal or a consolidation measured past the moment the rule held).
#[derive(Clone, Debug, PartialEq)]
pub struct EndMet {
    pub t: f64,
    pub label: String,
    pub outcome: Outcome,
    pub run_on_s: f64,
    pub limit_s: f64,
    pub gallery_s: f64,
    /// The winning rule required the deadline. A scheduled event can also
    /// occur on the last tick without depending on the deadline.
    pub deadline_rule: bool,
}

impl EndMet {
    pub fn run_on_cut(&self, stopped: f64) -> bool {
        stopped >= self.limit_s && stopped < self.t + self.run_on_s
    }
}

#[derive(Clone, Debug, Default)]
pub struct Stats {
    /// Rounds of area fire (shells, rb-core `AreaFire`) landed, and men struck by them (not
    /// already casualties, once per round), by the side that fired them. Kept apart from the
    /// small-arms and grenade counts.
    pub area_rounds: [u64; 2],
    pub area_hits: [u64; 2],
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
    /// The record of a fight between formed bodies (empty without black-powder weapons).
    pub line: crate::linefight::LineLog,
    /// The weapon class of each `Event::Shot`, in order (`record::class_code`), for the run's
    /// record (`record::record`). Last field: `rb fingerprint-one` cuts it from its digest.
    pub shot_class: Vec<u8>,
    /// The sight set on the weapon of each `Event::Shot`, in order, m; NaN where none was kept
    /// (the shot sighted from a fresh judgment of the range: `I9_SIGHT` off). `rb fingerprint-one`
    /// cuts it from its digest, as `shot_class`.
    pub shot_sight: Vec<f32>,
}
impl Stats {
    pub fn new(_n: usize) -> Stats { Stats::default() }
    pub fn on_shot(&mut self, side: Side, c: WeaponClass, rounds: u32, pos: V2, aim: V2, sight_m: Option<f64>, w: &World, t: Time) {
        self.rounds[side.0 as usize][class_ix(c)] += rounds as u64;
        self.shot_class.push(record::class_code(c));
        self.shot_sight.push(sight_m.map_or(f32::NAN, |m| m as f32));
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
pub enum Outcome { AttackerTookObjective, DefenderHeld, AttackerBroken, DefenderBroken, TimeLimit,
    /// A raid ended with the raiders back out of the enemy position (`scenario::Kind::Raid`).
    Withdrew,
    /// No material progress after contact. No winner is inferred.
    Inactive }

impl Outcome {
    /// Both taking the objective and breaking the defence count as attacker success.
    pub fn attacker_won(self) -> bool {
        matches!(self, Self::AttackerTookObjective | Self::DefenderBroken)
    }
}

#[test]
fn attacker_success_by_outcome() {
    use Outcome::*;
    for (outcome, won) in [(AttackerTookObjective, true), (DefenderBroken, true),
        (DefenderHeld, false), (AttackerBroken, false), (TimeLimit, false),
        (Withdrew, false), (Inactive, false)] {
        assert_eq!(outcome.attacker_won(), won, "{outcome:?}");
    }
}

/// End-of-run summary for one side.
#[derive(Clone, Debug, Default)]
pub struct SideSummary {
    pub strength: usize,
    pub killed: usize,
    pub wounded: usize,
    /// Unable to fight at the end (dead, unconscious, immobile, or a prisoner).
    pub incapacitated: usize,
    pub broken: usize,
    pub rounds: u64,
    pub hits: u64,
    /// Prisoners (`Event::Surrendered`), including casualties taken by the enemy.
    pub surrendered: usize,
    /// Men out of the fight as prisoners (gave up or were taken) and alive and unwounded at the
    /// end: the taken who are in neither `killed` nor `wounded`, so that killed + wounded +
    /// taken_unhurt counts each man once (a wounded prisoner is in `wounded` and `surrendered`).
    pub taken_unhurt: usize,
    /// Nerve over the run (docs/10), from the `NerveChange` events.
    pub nerve: NerveSummary,
}

/// Nerve of one side over a run, indexed by `NerveState::code` (0 steady, 1 pinned, 2 shaken,
/// 3 routed, 4 falling back).
#[derive(Clone, Debug, Default)]
pub struct NerveSummary {
    /// Men ever in the state.
    pub ever: [usize; 5],
    /// Man-seconds in the state (while able to act or not: the state a man was left in).
    pub man_s: [f64; 5],
    /// Men who came out of falling back, or out of a rout, to a lower state at least once.
    pub rallied_fallback: usize,
    pub rallied_rout: usize,
    /// Times men entered the state (a man may fall back several times).
    pub entries: [usize; 5],
    /// Man-seconds in the state while the man lived and could act: each interval closes at his
    /// death or incapacitation (`Event::Died`, `Event::Incapacitated`), so the measure does not
    /// grow with how long the rest of the run goes on (the report's "min/man"). Last field:
    /// `rb fingerprint-one` cuts it from its digest, so digests compare with older binaries.
    pub lived_s: [f64; 5],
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
    /// Men with at least one fragment wound (grenades), and of those killed (dead at end).
    pub frag_hit: u32,
    pub frag_hit_killed: u32,
    /// Men whose every wound is a bullet wound, and of those killed; the same for fragment
    /// wounds only (the casualty agent of Beebe & DeBakey 1952 Tables 67-68, docs/03 §4 row 13a;
    /// men with wounds of both kinds are in neither).
    pub bullet_only_hit: u32,
    pub bullet_only_killed: u32,
    pub frag_only_hit: u32,
    pub frag_only_killed: u32,
    /// Region of each wound on men who survived (index = Region::ALL order).
    pub survivor_wound_regions: [u32; 9],
    /// First time half the attacker's able men were within `ARRIVAL_M` of the objective (the
    /// end of an approach march; fidelity consistency of march times), s.
    pub arrival_t: Option<Time>,
    /// Man-seconds carried by Elements, and refinements by trigger (`fidelity::LodState`).
    pub element_man_s: f64,
    pub refined: std::collections::BTreeMap<&'static str, u64>,
    /// Vehicles of each side (docs/14). Last field: `rb fingerprint-one` cuts it from its
    /// digest, so digests compare with older binaries (all zero without vehicles).
    pub vehicles: VehicleSummary,
    /// Field engineering (docs/20 §7): gaps, lanes, men caught in wire, mines fired and their
    /// casualties, the measured crossing. Cut from the digest like `vehicles` (all empty without).
    pub eng: rb_core::engineering::EngSummary,
    /// The run's record for the general measures (docs/38 §13): marks from the event log and
    /// the track (`Experiment::run` fills it). Last field: cut from the digest like `vehicles`.
    pub rec: record::Record,
}

/// Vehicles of each side (index = side): how many were fielded, knocked out and destroyed
/// (burnt out or blown up), the last round through their armour before the loss (a
/// gun's armour-piercing shot, an infantry anti-tank weapon, anything else), the range of that
/// round, and their crewmen incapacitated. Range targets are not counted.
#[derive(Clone, Debug, Default)]
pub struct VehicleSummary {
    pub fielded: [u32; 2],
    pub knocked_out: [u32; 2],
    pub destroyed: [u32; 2],
    /// Knocked out by: [gun AP, infantry AT, other (HE, fire, no crew left)].
    pub ko_by: [[u32; 3]; 2],
    /// Sum of the ranges of the rounds that knocked them out (gun and infantry AT), m.
    pub ko_range_sum: [f64; 2],
    pub crew: [u32; 2],
    pub crew_incapacitated: [u32; 2],
    /// Of the vehicles knocked out, [side][0 not burnt, 1 burnt]: how many, and their crewmen
    /// killed or wounded (any wound); and their crewmen killed (docs/13 §4.2: Dupuy's 1.28 a
    /// burnt and 0.78 an unburnt US tank lost; docs/65 §65.18.2).
    pub ko_burnt: [[u32; 2]; 2],
    pub ko_crew_hurt: [[u32; 2]; 2],
    pub ko_crew_killed: [u32; 2],
    /// Strikes on the side's vehicles, range targets included, and of them the perforations
    /// (`rb lodcheck` compares them coarse against fine).
    pub strikes: [u32; 2],
    pub perforations: [u32; 2],
    /// Rounds fired by the side's vehicle and towed guns (`Event::PlatformShot` of a gun round),
    /// and machine-gun bursts from vehicle mounts.
    pub gun_rounds: [u32; 2],
    pub mount_mg_bursts: [u32; 2],
    /// The first shot of a vehicle or towed gun (either side): when, and its range to the aim
    /// point, m (the infantry's first shot is `Stats::first_shot_t`).
    pub first_gun_shot_t: Option<f64>,
    pub gun_opening_range_m: Option<f64>,
    /// Ranges of the side's gun and anti-tank rounds that struck an enemy vehicle, m, and of
    /// those that went through its armour.
    pub gun_hit_ranges: [Vec<f64>; 2],
    pub gun_perforation_ranges: [Vec<f64>; 2],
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
        if p.out_of_action && !p.body.dead && !p.body.is_wounded() { s.taken_unhurt += 1 }
        if p.nerve.state.routed() { s.broken += 1 }
    }
    for i in 0..2 { sides[i].rounds = stats.rounds[i].iter().sum(); sides[i].hits = stats.hits[i].iter().sum(); }
    for e in &w.log.events { if let Event::Surrendered { who, .. } = e { sides[w.person(*who).side.0 as usize].surrendered += 1; } }
    // Nerve: walk each man's state changes (the log is in time order).
    {
        let n = w.persons.len();
        let mut cur = vec![(0usize, 0.0f64); n];
        let mut seen = vec![[false; 5]; n];
        let mut rallied = vec![(false, false); n];
        // (out of the fight from this event on: no more lived time)
        let mut down = vec![false; n];
        // (everyone starts steady: `Nerve::default`)
        for x in seen.iter_mut() { x[0] = true; }
        for e in &w.log.events {
            if let Event::Died { t, who } | Event::Incapacitated { t, who } = e {
                let i = who.0 as usize;
                if !down[i] {
                    down[i] = true;
                    sides[w.persons[i].side.0 as usize].nerve.lived_s[cur[i].0] += t - cur[i].1;
                }
            }
            if let Event::NerveChange { t, who, from, to } = e {
                let i = who.0 as usize;
                let side = &mut sides[w.persons[i].side.0 as usize].nerve;
                side.man_s[cur[i].0] += t - cur[i].1;
                if !down[i] { side.lived_s[cur[i].0] += t - cur[i].1; }
                let (f, k) = (from.code() as usize, to.code() as usize);
                cur[i] = (k, *t);
                seen[i][k] = true;
                side.entries[k] += 1;
                let low = matches!(k, 0..=2);
                if f == 4 && low { rallied[i].0 = true; }
                if f == 3 && (low || k == 4) { rallied[i].1 = true; }
            }
        }
        for (i, p) in w.persons.iter().enumerate() {
            let side = &mut sides[p.side.0 as usize].nerve;
            side.man_s[cur[i].0] += w.t - cur[i].1;
            if !down[i] { side.lived_s[cur[i].0] += w.t - cur[i].1; }
            for k in 0..5 { if seen[i][k] { side.ever[k] += 1; } }
            side.rallied_fallback += rallied[i].0 as usize;
            side.rallied_rout += rallied[i].1 as usize;
        }
    }
    let (mut men_hit, mut men_hit_killed, mut regions) = (0, 0, [0u32; 9]);
    let (mut frag_hit, mut frag_hit_killed) = (0, 0);
    let (mut bullet_only_hit, mut bullet_only_killed, mut frag_only_hit, mut frag_only_killed) = (0, 0, 0, 0);
    for p in &w.persons {
        if p.body.wounds.is_empty() { continue }
        men_hit += 1;
        if p.body.wounds.iter().any(|wd| wd.mechanism == rb_core::body::Mechanism::Fragment) {
            frag_hit += 1;
            if p.body.dead { frag_hit_killed += 1; }
        }
        use rb_core::body::Mechanism;
        if p.body.wounds.iter().all(|wd| wd.mechanism == Mechanism::Bullet) { bullet_only_hit += 1; bullet_only_killed += p.body.dead as u32; }
        if p.body.wounds.iter().all(|wd| wd.mechanism == Mechanism::Fragment) { frag_only_hit += 1; frag_only_killed += p.body.dead as u32; }
        if p.body.dead { men_hit_killed += 1; continue }
        for wd in &p.body.wounds { if let Some(i) = rb_core::body::Region::ALL.iter().position(|r| *r == wd.region) { regions[i] += 1; } }
    }
    let mut vehicles = VehicleSummary::default();
    // Vehicle and towed guns: their shots and strikes, from the log (no sim state read).
    let is_round = |n: &str| w.catalogue.rounds.iter().any(|r| r.name == n);
    for e in &w.log.events {
        match e {
            Event::PlatformShot { t, by, round, from, aim, .. } => {
                let k = w.person(*by).side.0 as usize;
                if is_round(round) {
                    vehicles.gun_rounds[k] += 1;
                    if vehicles.first_gun_shot_t.is_none() { vehicles.first_gun_shot_t = Some(*t); vehicles.gun_opening_range_m = Some(from.dist(*aim)); }
                } else { vehicles.mount_mg_bursts[k] += 1; }
            }
            Event::PlatformHit { platform, by, round, perforated, range_m, .. } => {
                let k = w.person(*by).side.0 as usize;
                let pl = w.platform(*platform);
                if pl.side.0 as usize == k || pl.target || !is_round(round) { continue }
                vehicles.gun_hit_ranges[k].push(*range_m);
                if *perforated { vehicles.gun_perforation_ranges[k].push(*range_m); }
            }
            _ => {}
        }
    }
    for pl in &w.platforms {
        let k = pl.side.0 as usize;
        vehicles.strikes[k] += pl.impacts.count;
        vehicles.perforations[k] += pl.impacts.perforations;
        if pl.target { continue }
        vehicles.fielded[k] += 1;
        if let Some(u) = pl.unit {
            for &m in &w.unit(u).members { vehicles.crew[k] += 1; if w.person(m).is_casualty() { vehicles.crew_incapacitated[k] += 1; } }
        }
        if !pl.knocked_out { continue }
        vehicles.knocked_out[k] += 1;
        let b = pl.burning.is_some() as usize;
        vehicles.ko_burnt[k][b] += 1;
        if let Some(u) = pl.unit {
            for &m in &w.unit(u).members {
                let body = &w.person(m).body;
                if body.dead || body.is_wounded() { vehicles.ko_crew_hurt[k][b] += 1; }
                if body.dead { vehicles.ko_crew_killed[k] += 1; }
            }
        }
        if pl.destroyed { vehicles.destroyed[k] += 1; }
        // A later hit on a wreck cannot explain an earlier knockout. A
        // synthetic state can set the flag without a recorded transition.
        let last = pl.loss.as_ref().map_or(pl.impacts.last_perforation, |r| r.last_perforation);
        let cause = last.and_then(|h| w.catalogue.rounds.iter().find(|r| r.name == h.round)).map_or(2, |r| match r.kind {
            rb_core::platform::RoundKind::Heat if r.weapon.is_some() => 1,
            rb_core::platform::RoundKind::Ap | rb_core::platform::RoundKind::Apcr | rb_core::platform::RoundKind::Heat => 0,
            _ => 2,
        });
        vehicles.ko_by[k][cause] += 1;
        if cause < 2 { vehicles.ko_range_sum[k] += last.map_or(0.0, |h| h.range_m); }
    }
    RunSummary { seed, outcome, duration_s: w.t, sides, stats: stats.clone(), cpu_s, ticks: w.tick, men_hit, men_hit_killed, frag_hit, frag_hit_killed, bullet_only_hit, bullet_only_killed, frag_only_hit, frag_only_killed, survivor_wound_regions: regions, arrival_t: None, element_man_s: 0.0, refined: Default::default(), vehicles, eng: w.eng.summary.clone(), rec: record::record(w, stats) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_core::person::NerveState;
    use rb_core::PersonId;

    /// A man shaken at 258.5 s who dies at 394 s lived 135.5 s of it, however long the run goes
    /// on (the Bocage seed 2 case of the b2c6ed5 review); the state he was left in still counts
    /// in `man_s`, and "ever" is unchanged.
    #[test]
    fn nerve_time_lived_ends_at_death_not_at_the_end_of_the_run() {
        let sc = crate::scenario::find("cqb-duel-open").unwrap();
        let ground = (sc.terrain)();
        let mut w = (sc.build)(&crate::scenario::ScenarioConfig::default(), &ground);
        let (who, other) = (PersonId(0), PersonId(1));
        w.log.events = vec![
            Event::NerveChange { t: 258.5, who, from: NerveState::Steady, to: NerveState::Shaken },
            Event::NerveChange { t: 300.0, who: other, from: NerveState::Steady, to: NerveState::Pinned },
            Event::Incapacitated { t: 390.0, who: other },
            Event::Died { t: 394.0, who },
            Event::Died { t: 400.0, who: other },
        ];
        let side = |p: PersonId| w.persons[p.0 as usize].side.0 as usize;
        let (s0, s1) = (side(who), side(other));
        let at = |end: f64| { let mut w = w.clone(); w.t = end; summarise(&w, &Stats::default(), Outcome::TimeLimit, 1, 0.0) };
        let (a, b) = (at(719.0), at(2000.0));
        assert_eq!(a.sides[s0].nerve.lived_s[2], 135.5);
        assert_eq!(b.sides[s0].nerve.lived_s[2], 135.5);
        assert_eq!(a.sides[s1].nerve.lived_s[1], 90.0);
        assert_eq!(b.sides[s1].nerve.lived_s[1], 90.0);
        assert_eq!(a.sides[s0].nerve.man_s[2], 460.5);
        assert_eq!(a.sides[s0].nerve.ever, b.sides[s0].nerve.ever);
        assert_eq!(a.sides[s0].nerve.ever[2], 1);
    }
}
