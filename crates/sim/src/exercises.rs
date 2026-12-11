//! Close-combat test beds: tiny exercises where what should happen can be said in advance
//! (tmp/REVIEW-CODEX.md: "one tiny, uneventful scenario ... you can say in advance what each
//! person should know and when"). Each isolates one part of the fight at 1-15 m that decides a
//! trench assault (Brécourt, docs/03 V2) but is confounded there by thirty other men.
//!
//! Every exercise is a [`Kind::Exercise`] with an enemy: it ends when one side has no able man
//! or at the time limit (`crate::outcome`). `EXPECT` states, for each, what was expected
//! before it was first run; the report (`rb cqb`) and the tests (crates/sim/tests/cqb.rs) set
//! the result next to it.
//!
//! "Alert" below: the man has heard firing close by a few seconds before the start and knows
//! the enemy's direction (belief `under_fire_at`, `threat_bearing`), so he looks every 0.5 s
//! (kernel `Rates`, Alert) and is in the fight (rb-effects COMBAT_UNAIMED). Nobody starts with
//! the enemy as a contact: each must see him first.
//!
//! The exercises themselves are scenario files of the 1944 pack
//! (data/eras/1944/scenarios/cqb-*.toml, section `cqb`); this module measures them.
use crate::scenario::*;
use crate::stats::Outcome;
use crate::Sim;
use rb_core::c2::Task;
use rb_core::events::Event;
use rb_core::person::NerveState;
use rb_core::terrain::Terrain;
use rb_core::{PersonId, V2};

// ------------------------------------------------------------------ registry and expectations

/// The close-combat exercises: the finished scenarios of section `Cqb` (the pack's
/// `cqb-*.toml` scenario files), in registry order.
pub fn registry() -> Vec<Scenario> { crate::scenario::ready().into_iter().filter(|s| s.section == Section::Cqb).collect() }

/// What each exercise was expected to show, written before it was first run (2026-12-08).
/// Ranges are wide on purpose: they encode the direction and rough size the sources give (see
/// docs/03 section 6, close-combat test beds), not a fit.
pub const EXPECT: &[(&str, &str)] = &[
    ("cqb-duel-open", "each sees the other at his first look (<= 0.5 s); first shot within 1.5 s; P(hit) per round 0.3-0.8 for both rifles; decided (one man down) within 10 s median; M1 wins 50-75 % (semi-automatic follow-up)"),
    ("cqb-duel-smg", "symmetric: US wins 35-65 %; first shot within 1.5 s; P(hit) per round 0.15-0.5; decided within 5 s median"),
    ("cqb-duel-trench", "symmetric: US wins 35-65 %; first shot within 1.5 s; decided within 10 s median"),
    ("cqb-traverse", "the waiting man sees first in >= 60 % of runs, but the man coming round, ready, is not helpless: US wins 30-60 %"),
    ("cqb-pair", "an unsupported assault on an alert rifleman without grenades is costly: success 30-70 %, US incapacitated 0.5-1.2 on average"),
    ("cqb-pair-grenade", "grenades first: success >= cqb-pair + 15 points; a grenade bursting in the bay wounds or pins the defender in >= 40 % of throws"),
    ("cqb-pair-supported", "suppressed defender: pinned >= 50 % of the 20 s before entry; success >= cqb-pair + 15 points; US losses <= cqb-pair"),
    ("cqb-team", "the team enters together (>= 3 of 4 in the trench within 15 s of the first); success 40-80 %"),
    ("cqb-team-supported", "success >= 70 % and >= cqb-team; US losses <= cqb-team"),
];

// ------------------------------------------------------------------ measurement

/// Range bins of the per-round hit table, m: 0-5, 5-10, 10-15, 15-30, 30+.
pub const RANGE_EDGES: [f64; 4] = [5.0, 10.0, 15.0, 30.0];
pub fn range_bin(r: f64) -> usize { RANGE_EDGES.iter().position(|&e| r < e).unwrap_or(RANGE_EDGES.len()) }
/// State of a shooter at the trigger pull: steady and unsuppressed, steady but suppressed
/// (suppression >= 0.5 near-miss equivalents), pinned, shaken; and whether he was moving.
pub const STATE_NAMES: [&str; 4] = ["steady", "suppressed", "pinned", "shaken"];

/// One trigger pull at an enemy.
#[derive(Clone, Debug)]
pub struct ShotRec { pub side: usize, pub weapon: String, pub state: usize, pub moving: bool, pub range_m: f64, pub rounds: u32, pub hits: u32 }

/// What one run of an exercise showed.
#[derive(Clone, Debug)]
pub struct ExRun {
    pub seed: u64,
    pub outcome: Outcome,
    pub duration_s: f64,
    /// First detection of an enemy by each side (US, German), s.
    pub first_seen: [Option<f64>; 2],
    /// First shot by each side, s.
    pub first_shot: [Option<f64>; 2],
    /// First man of each side incapacitated or surrendered, s.
    pub first_down: [Option<f64>; 2],
    /// Men of each side incapacitated or surrendered at the end.
    pub down: [usize; 2],
    pub shots: Vec<ShotRec>,
    /// Grenades thrown by each side, enemy men hit by them (once per grenade), and own men hit.
    pub grenades: [u32; 2],
    pub grenade_enemy_hit: [u32; 2],
    pub grenade_own_hit: [u32; 2],
    /// Grenades bursting within 3 m of an enemy who was then pinned, shaken, broken or hit
    /// within 3 s.
    pub grenade_effective: [u32; 2],
    /// Grenades bursting within 3 m of an enemy.
    pub grenade_near: [u32; 2],
    /// Share of the defenders' man-time pinned/shaken/broken in the 20 s before the first
    /// attacker entered an excavation (NaN if none entered).
    pub def_pinned_before_entry: f64,
    /// Time each attacker of the assault unit (not a base of fire) first entered an
    /// excavation, s.
    pub entries: Vec<f64>,
    /// Attackers of the assault unit able at the start.
    pub assaulters: usize,
}

impl ExRun {
    /// Attacker won: every defender down, surrendered or broken.
    pub fn attacker_won(&self) -> bool { matches!(self.outcome, Outcome::DefenderBroken | Outcome::AttackerTookObjective) }
    /// Side that first saw the enemy (0 US, 1 German), None if a tie or nobody.
    pub fn first(v: &[Option<f64>; 2]) -> Option<usize> {
        match (v[0], v[1]) {
            (Some(a), Some(b)) if (a - b).abs() < 1e-9 => None,
            (Some(a), Some(b)) => Some(if a < b { 0 } else { 1 }),
            (Some(_), None) => Some(0),
            (None, Some(_)) => Some(1),
            _ => None,
        }
    }
}

fn state_of(p: &rb_core::person::Person) -> usize {
    match p.nerve.state {
        NerveState::Steady if p.nerve.suppression >= 0.5 => 1,
        NerveState::Steady => 0,
        NerveState::Pinned => 2,
        NerveState::Shaken | NerveState::FallingBack | NerveState::Broken => 3,
    }
}

/// Run one exercise to its end, recording the measures of [`ExRun`].
pub fn run_exercise(sc: &Scenario, cfg: &ScenarioConfig, terrain: &Terrain) -> ExRun {
    let e = crate::experiment::Experiment { sc: sc.clone(), cfg: cfg.clone(), lod: false, umpire: Default::default() };
    let mut sim = e.sim(terrain, false);
    let n = sim.w.persons.len();
    let side = |s: &Sim, i: usize| s.w.persons[i].side.0 as usize;
    // the assault unit: the attacker's unit holding an Assault or Move order (not a base of fire)
    let assault: Vec<usize> = (0..n).filter(|&i| side(&sim, i) == sc.attacker.0 as usize && sim.w.persons[i].belief.orders.iter().any(|o| matches!(o.task, Task::Assault { .. } | Task::Move { .. }))).collect();
    let mut r = ExRun { seed: cfg.seed, outcome: Outcome::TimeLimit, duration_s: 0.0, first_seen: [None; 2], first_shot: [None; 2], first_down: [None; 2], down: [0; 2], shots: vec![], grenades: [0; 2], grenade_enemy_hit: [0; 2], grenade_own_hit: [0; 2], grenade_effective: [0; 2], grenade_near: [0; 2], def_pinned_before_entry: f64::NAN, entries: vec![f64::NAN; assault.len()], assaulters: assault.len() };
    let mut seen = 0usize;
    // per defender, per tick: pinned or worse (for the share before entry)
    let mut def_low: Vec<(f64, f64)> = vec![]; // (t, share of able defenders pinned or worse)
    let mut pending_gren: Vec<(PersonId, V2, f64)> = vec![]; // thrower, aim, detonation time
    // bursts within 3 m of an enemy, watched for 3 s: (thrower's side, burst, time, enemies near)
    let mut watch_gren: Vec<(usize, V2, f64, Vec<usize>)> = vec![];
    // out of the fight before the current tick (a man hit by this tick's fire still counts as a target)
    let mut down_prev = vec![false; n];
    let outcome = loop {
        let end = e.advance(&mut sim);
        let t = sim.w.t;
        // new events since the last tick
        let seen_before = seen;
        let evs = &sim.w.log.events[seen..];
        let mut shots_now: Vec<(PersonId, u32, V2, V2)> = vec![];
        let mut hits_now: Vec<(PersonId, PersonId)> = vec![];
        for e in evs {
            match e {
                Event::Detected { t, observer, target, .. } if sim.w.person(*observer).side != sim.w.person(*target).side => {
                    let s = sim.w.person(*observer).side.0 as usize;
                    r.first_seen[s].get_or_insert(*t);
                }
                Event::Shot { shooter, rounds, from, aim, .. } => shots_now.push((*shooter, *rounds, *from, *aim)),
                Event::Hit { shooter, victim, .. } => hits_now.push((*shooter, *victim)),
                Event::Incapacitated { t, who } | Event::Surrendered { t, who } => {
                    let s = sim.w.person(*who).side.0 as usize;
                    r.first_down[s].get_or_insert(*t);
                }
                Event::Grenade { thrower, at, t } => {
                    r.grenades[sim.w.person(*thrower).side.0 as usize] += 1;
                    // due at the end of the throw and the fuse of his grenade type
                    let fuse = sim.w.person(*thrower).kit.grenade_type.map_or(5.0, |g| { let gt = sim.w.catalogue.throwable(g); gt.throw_s.v() + gt.fuse_s.v() });
                    pending_gren.push((*thrower, *at, t + fuse));
                }
                _ => {}
            }
        }
        seen = sim.w.log.events.len();
        for (shooter, rounds, from, _aim) in &shots_now {
            let p = sim.w.person(*shooter);
            let s = p.side.0 as usize;
            r.first_shot[s].get_or_insert(t - sim.w.dt);
            let hits = hits_now.iter().filter(|(sh, v)| sh == shooter && sim.w.person(*v).side != p.side).count() as u32;
            let wt = sim.w.catalogue.weapon(p.kit.weapon.as_ref().unwrap().ty);
            // binned by the distance to the nearest able enemy (the range of the fight), not to the
            // aim point (area fire at a believed place can be far off)
            let range_m = sim.w.persons.iter().filter(|q| q.side != p.side && !down_prev[q.id.0 as usize]).map(|q| q.pos.dist(*from)).fold(f64::INFINITY, f64::min);
            r.shots.push(ShotRec { side: s, weapon: wt.name.to_string(), state: state_of(p), moving: p.moving(), range_m, rounds: *rounds, hits: hits.min(*rounds) });
        }
        // grenades bursting this tick: each Detonation is matched to the pending throw due then;
        // the thrower's hits at this tick are its fragments (unless he also fired this tick)
        for e in &sim.w.log.events[seen_before..] {
            let Event::Detonation { t: td, at } = e else { continue };
            let Some(k) = pending_gren.iter().position(|g| (g.2 - td).abs() < 0.15) else { continue };
            let (thrower, _aim, _) = pending_gren.remove(k);
            let ts = sim.w.person(thrower).side;
            let s = ts.0 as usize;
            let nearest = sim.w.persons.iter().filter(|q| q.side != ts && !down_prev[q.id.0 as usize]).map(|q| q.pos.dist(*at)).fold(f64::INFINITY, f64::min);
            r.grenade_near[s] += (nearest <= 3.0) as u32;
            if shots_now.iter().any(|x| x.0 == thrower) { continue }
            let mut enemy: Vec<PersonId> = hits_now.iter().filter(|(sh, v)| *sh == thrower && sim.w.person(*v).side != ts).map(|x| x.1).collect();
            enemy.sort(); enemy.dedup();
            r.grenade_enemy_hit[s] += enemy.len() as u32;
            r.grenade_own_hit[s] += hits_now.iter().any(|(sh, v)| *sh == thrower && sim.w.person(*v).side == ts) as u32;
            // effective: an enemy hit, or one within 3 m of the burst pinned or worse within 3 s
            // (the blast reaches his nerve at his next perception step, up to 0.5 s later)
            if !enemy.is_empty() { r.grenade_effective[s] += 1; continue }
            let near: Vec<usize> = sim.w.persons.iter().enumerate().filter(|(_, q)| q.side != ts && !down_prev[q.id.0 as usize] && q.pos.dist(*at) <= 3.0).map(|(i, _)| i).collect();
            if !near.is_empty() { watch_gren.push((s, *at, t, near)); }
        }
        watch_gren.retain(|(s, _, t0, near)| {
            if near.iter().any(|&i| { let q = &sim.w.persons[i]; q.nerve.state != NerveState::Steady || q.is_casualty() }) { r.grenade_effective[*s] += 1; return false }
            t - t0 < 3.0
        });
        // defenders pinned or worse (share of able defenders), and entries
        let defs: Vec<&rb_core::person::Person> = sim.w.persons.iter().filter(|p| p.side != sc.attacker && p.can_act() && !p.is_casualty()).collect();
        if !defs.is_empty() { def_low.push((t, defs.iter().filter(|p| p.nerve.state != NerveState::Steady).count() as f64 / defs.len() as f64)); }
        for (k, &i) in assault.iter().enumerate() {
            let p = &sim.w.persons[i];
            if r.entries[k].is_nan() && p.can_act() && sim.w.terrain.excavation_at(p.pos).is_some() { r.entries[k] = t; }
        }
        for (i, d) in down_prev.iter_mut().enumerate() { let p = &sim.w.persons[i]; *d = !p.can_act() || p.is_casualty(); }
        if let Some(o) = end { break o }
    };
    r.outcome = outcome;
    r.duration_s = sim.w.t;
    for p in &sim.w.persons { if p.is_casualty() { r.down[p.side.0 as usize] += 1; } }
    if let Some(t_in) = r.entries.iter().copied().filter(|x| !x.is_nan()).reduce(f64::min) {
        let win: Vec<f64> = def_low.iter().filter(|(t, _)| *t >= t_in - 20.0 && *t < t_in).map(|x| x.1).collect();
        if !win.is_empty() { r.def_pinned_before_entry = win.iter().sum::<f64>() / win.len() as f64; }
    }
    r
}

/// Summary of many runs of one exercise.
#[derive(Clone, Debug, Default)]
pub struct ExSummary {
    pub runs: usize,
    pub us_wins: usize,
    pub ger_wins: usize,
    pub us_saw_first: usize,
    pub ger_saw_first: usize,
    pub us_fired_first: usize,
    pub ger_fired_first: usize,
    pub first_fired_won: usize,
    pub decided: usize,
    pub first_shot_s: Vec<f64>,
    pub first_seen_s: Vec<f64>,
    /// Time from the first shot to the first man down, s.
    pub shot_to_down_s: Vec<f64>,
    pub us_down: f64,
    pub ger_down: f64,
    /// [side][weapon][state][range bin] -> (rounds, hits); weapons by name.
    pub table: std::collections::BTreeMap<(usize, String, usize, usize), (u64, u64)>,
    /// moving shooters: [side] -> (rounds, hits)
    pub moving: [(u64, u64); 2],
    pub grenades: [u32; 2],
    pub grenade_enemy_hit: [u32; 2],
    pub grenade_own_hit: [u32; 2],
    pub grenade_effective: [u32; 2],
    pub grenade_near: [u32; 2],
    pub def_pinned_before_entry: Vec<f64>,
    /// Runs in which >= 3 of 4 (or all of 2) assaulters entered within 15 s of the first.
    pub entered_together: usize,
    pub entered_any: usize,
    pub entered_counts: Vec<usize>,
}

pub fn median(v: &[f64]) -> f64 {
    if v.is_empty() { return f64::NAN }
    let mut s = v.to_vec(); s.sort_by(|a, b| a.total_cmp(b));
    s[s.len() / 2]
}

pub fn summarise(runs: &[ExRun]) -> ExSummary {
    let mut s = ExSummary { runs: runs.len(), ..Default::default() };
    for r in runs {
        if r.attacker_won() { s.us_wins += 1 } else if r.down[0] > 0 && r.down[1] == 0 { s.ger_wins += 1 }
        match ExRun::first(&r.first_seen) { Some(0) => s.us_saw_first += 1, Some(1) => s.ger_saw_first += 1, _ => {} }
        let ff = ExRun::first(&r.first_shot);
        match ff { Some(0) => s.us_fired_first += 1, Some(1) => s.ger_fired_first += 1, _ => {} }
        let winner = if r.attacker_won() { Some(0) } else if r.down[0] > 0 && r.down[1] == 0 { Some(1) } else { None };
        if winner.is_some() { s.decided += 1; if winner == ff { s.first_fired_won += 1 } }
        if let Some(t) = r.first_shot.iter().flatten().copied().reduce(f64::min) {
            s.first_shot_s.push(t);
            if let Some(d) = r.first_down.iter().flatten().copied().reduce(f64::min) { s.shot_to_down_s.push(d - t); }
        }
        if let Some(t) = r.first_seen.iter().flatten().copied().reduce(f64::min) { s.first_seen_s.push(t); }
        s.us_down += r.down[0] as f64 / runs.len() as f64;
        s.ger_down += r.down[1] as f64 / runs.len() as f64;
        for sh in &r.shots {
            let e = s.table.entry((sh.side, sh.weapon.clone(), sh.state, range_bin(sh.range_m))).or_default();
            e.0 += sh.rounds as u64; e.1 += sh.hits as u64;
            if sh.moving { s.moving[sh.side].0 += sh.rounds as u64; s.moving[sh.side].1 += sh.hits as u64; }
        }
        for k in 0..2 { s.grenades[k] += r.grenades[k]; s.grenade_enemy_hit[k] += r.grenade_enemy_hit[k]; s.grenade_own_hit[k] += r.grenade_own_hit[k]; s.grenade_effective[k] += r.grenade_effective[k]; s.grenade_near[k] += r.grenade_near[k]; }
        if !r.def_pinned_before_entry.is_nan() { s.def_pinned_before_entry.push(r.def_pinned_before_entry); }
        let mut e: Vec<f64> = r.entries.iter().copied().filter(|x| !x.is_nan()).collect();
        e.sort_by(|a, b| a.total_cmp(b));
        s.entered_counts.push(e.len());
        if !e.is_empty() {
            s.entered_any += 1;
            let need = if r.assaulters >= 4 { 3 } else { r.assaulters };
            if e.iter().filter(|&&x| x - e[0] <= 15.0).count() >= need { s.entered_together += 1 }
        }
    }
    s
}

impl ExSummary {
    /// P(hit) per round over every shot of `side` with `weapon` (any state) within `r` m.
    pub fn p_hit(&self, side: usize, weapon: Option<&str>, max_bin: usize) -> (u64, u64) {
        self.table.iter().filter(|((sd, wp, _, b), _)| *sd == side && weapon.is_none_or(|w| w == wp) && *b <= max_bin).fold((0, 0), |a, (_, v)| (a.0 + v.0, a.1 + v.1))
    }

    /// A text report.
    pub fn report(&self, name: &str) -> String {
        use std::fmt::Write;
        let mut o = String::new();
        let pc = |k: usize| 100.0 * k as f64 / self.runs.max(1) as f64;
        let _ = writeln!(o, "== {name} ({} runs)", self.runs);
        if let Some((_, e)) = EXPECT.iter().find(|x| x.0 == name) { let _ = writeln!(o, "  expected: {e}"); }
        let _ = writeln!(o, "  US wins {:.0} %  German wins {:.0} %  undecided {:.0} %   US down {:.2}  German down {:.2}", pc(self.us_wins), pc(self.ger_wins), pc(self.runs - self.us_wins - self.ger_wins), self.us_down, self.ger_down);
        let _ = writeln!(o, "  saw first: US {:.0} % German {:.0} %   fired first: US {:.0} % German {:.0} %   first to fire won {:.0} % of decided", pc(self.us_saw_first), pc(self.ger_saw_first), pc(self.us_fired_first), pc(self.ger_fired_first), 100.0 * self.first_fired_won as f64 / self.decided.max(1) as f64);
        let _ = writeln!(o, "  first sighting median {:.1} s, first shot median {:.1} s, first shot to first man down median {:.1} s", median(&self.first_seen_s), median(&self.first_shot_s), median(&self.shot_to_down_s));
        let _ = writeln!(o, "  P(hit) per round by weapon, state and range (rounds/hits):");
        for ((sd, wp, st, b), (n, h)) in &self.table {
            let lbl = if *b < RANGE_EDGES.len() { format!("<{:.0} m", RANGE_EDGES[*b]) } else { format!(">{:.0} m", RANGE_EDGES[RANGE_EDGES.len() - 1]) };
            let _ = writeln!(o, "    {:<6} {:<14} {:<10} {:<6} {:6} rounds {:5} hits  P {:.3}", if *sd == 0 { "US" } else { "German" }, wp, STATE_NAMES[*st], lbl, n, h, *h as f64 / (*n).max(1) as f64);
        }
        for sd in 0..2 { if self.moving[sd].0 > 0 { let _ = writeln!(o, "    {:<6} on the move: {} rounds {} hits P {:.3}", if sd == 0 { "US" } else { "German" }, self.moving[sd].0, self.moving[sd].1, self.moving[sd].1 as f64 / self.moving[sd].0 as f64); } }
        for sd in 0..2 { if self.grenades[sd] > 0 { let _ = writeln!(o, "  grenades {}: {} thrown, enemy men hit {}, own men hit {}, burst within 3 m of an enemy {}, effective (an enemy hit, or pinned within 3 m) {}", if sd == 0 { "US" } else { "German" }, self.grenades[sd], self.grenade_enemy_hit[sd], self.grenade_own_hit[sd], self.grenade_near[sd], self.grenade_effective[sd]); } }
        if !self.def_pinned_before_entry.is_empty() { let _ = writeln!(o, "  defenders pinned or worse in the 20 s before the first entry: mean {:.0} %", 100.0 * self.def_pinned_before_entry.iter().sum::<f64>() / self.def_pinned_before_entry.len() as f64); }
        if self.entered_counts.iter().any(|&c| c > 0) || self.entered_any > 0 {
            let _ = writeln!(o, "  entered the trench: in {:.0} % of runs; together (>= 3 of 4 / both within 15 s of the first) {:.0} %; men entering per run mean {:.1}", pc(self.entered_any), pc(self.entered_together), self.entered_counts.iter().sum::<usize>() as f64 / self.runs.max(1) as f64);
        }
        o
    }
}

/// Run `runs` seeds (from `seed0`) of the exercise `name` with time limit `limit_s`.
pub fn batch(name: &str, runs: usize, seed0: u64, limit_s: f64) -> ExSummary {
    let sc = crate::scenario::find(name).unwrap_or_else(|| panic!("no exercise {name}"));
    let terrain = (sc.terrain)();
    let rs: Vec<ExRun> = (0..runs as u64).map(|k| run_exercise(&sc, &ScenarioConfig { seed: seed0 + k, time_limit_s: limit_s, ..ScenarioConfig::default() }, &terrain)).collect();
    summarise(&rs)
}

