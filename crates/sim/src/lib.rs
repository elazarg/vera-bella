//! rb-sim: the kernel, the fidelity policy, scenarios and the era pack they are built from.
pub mod drills;
pub mod exercises;
pub mod experiment;
pub mod fidelity;
pub mod kernel;
pub mod linefight;
pub mod maida;
pub mod pack;
pub mod profile;
pub mod raid1916;
pub mod scenario;
pub mod stats;
pub mod vignettes;

pub use kernel::{Models, Sim};

use rb_core::control::Controller;
use rb_core::World;
use scenario::{ScenarioConfig, GER, OBJECTIVE, US};
use stats::{Outcome, RunSummary};

/// The M1 reference models for every port.
pub fn default_models() -> Models {
    Models {
        senses: Box::new(rb_senses::HumanSenses::default()),
        ballistics: Box::new(rb_effects::PointMassBallistics::default()),
        body: Box::new(rb_effects::RegionalBody::default()),
        comms: Box::new(rb_comms::FieldComms::default()),
        obscurants: Box::new(rb_effects::FieldSmoke::default()),
    }
}

/// AI controllers for every person, by billet and the doctrine of his side's army (era pack).
pub fn default_controllers(w: &World) -> Vec<Box<dyn Controller>> {
    let era = pack::current();
    w.persons.iter().map(|p| rb_doctrine::controller_for(p.billet, era.doctrine(p.side).clone())).collect()
}

/// End conditions of a scenario (see scenario::Kind).
pub fn outcome(sim: &Sim, sc: &scenario::Scenario, limit: f64) -> Option<Outcome> {
    let w = &sim.w;
    let att = sc.attacker; let def = if att == US { GER } else { US };
    let total = |s| w.persons.iter().filter(|p| p.side == s).count();
    if sim.side_able(att) * 4 < total(att) { return Some(Outcome::AttackerBroken) }
    // (a raid is not over when the garrison breaks: the raiders still have to get back)
    if sc.kind != scenario::Kind::Raid && sim.side_able(def) * 4 < total(def) { return Some(Outcome::DefenderBroken) }
    let near = |s, r: f64| w.persons.iter().filter(|p| p.side == s && p.can_act() && !p.is_casualty() && p.pos.dist(sc.objective) < r).count();
    match sc.kind {
        scenario::Kind::Attack => {
            if near(att, 60.0) >= 4 && near(def, 120.0) == 0 { return Some(Outcome::AttackerTookObjective) }
            if w.t >= limit { return Some(if near(def, 150.0) > 0 { Outcome::DefenderHeld } else { Outcome::TimeLimit }) }
        }
        scenario::Kind::Meeting => if w.t >= limit { return Some(Outcome::TimeLimit) },
        // A raid (rb-sim `raid1916`): over once the withdrawal is due (the latest time in the
        // raiders' timetable, `Trigger::AtTime` of their units' orders) and no able raider is left
        // within RAID_CLEAR_M of the objective, else at the time limit.
        scenario::Kind::Raid => {
            let due = w.units.iter().filter(|u| u.side == att).flat_map(|u| u.orders.iter()).filter_map(|o| match o.trigger { rb_core::c2::Trigger::AtTime(at) => Some(at), _ => None }).fold(0.0, f64::max);
            if w.t >= due && near(att, scenario::RAID_CLEAR_M) == 0 { return Some(Outcome::Withdrew) }
            if w.t >= limit { return Some(Outcome::TimeLimit) }
        }
        // A close-combat exercise (an enemy present, rb-sim `exercises`): over when one side has
        // no able man (the checks above), else at the time limit.
        scenario::Kind::Exercise if total(def) > 0 => if w.t >= limit { return Some(Outcome::DefenderHeld) },
        scenario::Kind::Exercise => {
            // Over once everyone has come to rest and fallen silent (after the first 30 s), or at the time limit.
            // (not while an order of the exercise's timetable is still to come: a drill's halt)
            let scheduled = w.units.iter().any(|u| u.orders.iter().any(|o| matches!(o.trigger, rb_core::c2::Trigger::AtTime(at) if at > w.t)));
            // (a training-field drill not before its men reach the objective: a squad waiting for
            // its stragglers or its casualties is at rest for a while on the way)
            let short = crate::drills::is_drill(sc.name) && near(att, 25.0) == 0;
            let at_rest = w.t >= 30.0 && !scheduled && !short && !w.persons.iter().any(|p| p.side == att && p.can_act() && (p.moving() || p.move_to.is_some() || matches!(p.busy, rb_core::person::Busy::Speaking { .. })));
            if at_rest || w.t >= limit { return Some(if near(att, 25.0) > 0 { Outcome::AttackerTookObjective } else { Outcome::TimeLimit }) }
        }
    }
    None
}

/// Build and run one engagement of any registered scenario.
pub fn run(sc: &scenario::Scenario, cfg: &ScenarioConfig, terrain: &rb_core::terrain::Terrain, verbose: bool, lod: bool) -> (Sim, RunSummary) {
    run_with(sc, cfg, terrain, verbose, lod, false)
}

/// `run`, optionally with per-stage timers (`Sim::prof`, reported by `rb run --profile`). The
/// fidelity policy is `lod` as given, with no scheduled interventions; the harness resolves its
/// runs through [`experiment::Experiment`].
pub fn run_with(sc: &scenario::Scenario, cfg: &ScenarioConfig, terrain: &rb_core::terrain::Terrain, verbose: bool, lod: bool, profile: bool) -> (Sim, RunSummary) {
    experiment::Experiment { sc: sc.clone(), cfg: cfg.clone(), lod, umpire: Default::default() }.run(terrain, verbose, profile)
}

/// Check the hedgerow scenario's end conditions.
pub fn hedgerow_outcome(sim: &Sim, limit: f64) -> Option<Outcome> {
    let w = &sim.w;
    let able = |s| sim.side_able(s);
    let (us0, ger0) = (w.persons.iter().filter(|p| p.side == US).count(), w.persons.iter().filter(|p| p.side == GER).count());
    let (us, ger) = (able(US), able(GER));
    if us * 4 < us0 { return Some(Outcome::AttackerBroken) }
    if ger * 4 < ger0 { return Some(Outcome::DefenderBroken) }
    let near = |s, r: f64| w.persons.iter().filter(|p| p.side == s && p.can_act() && !p.is_casualty() && p.pos.dist(OBJECTIVE) < r).count();
    if near(US, 60.0) >= 4 && near(GER, 120.0) == 0 { return Some(Outcome::AttackerTookObjective) }
    if w.t >= limit { return Some(if near(GER, 150.0) > 0 { Outcome::DefenderHeld } else { Outcome::TimeLimit }) }
    None
}

/// Build and run one hedgerow engagement to completion.
pub fn run_hedgerow(cfg: &ScenarioConfig, terrain: &rb_core::terrain::Terrain, verbose: bool) -> (Sim, RunSummary) {
    let start = std::time::Instant::now();
    let mut w = scenario::hedgerow(cfg, terrain);
    w.log.verbose = verbose;
    let ctrls = default_controllers(&w);
    let mut sim = Sim::new(w, default_models(), ctrls);
    let outcome = loop {
        sim.step();
        if sim.w.tick % 10 == 0 { if let Some(o) = hedgerow_outcome(&sim, cfg.time_limit_s) { break o } }
    };
    let s = stats::summarise(&sim.w, &sim.stats, outcome, cfg.seed, start.elapsed().as_secs_f64());
    (sim, s)
}
