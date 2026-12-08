//! rb-sim: the kernel, the fidelity policy, scenarios and the 1944 data pack.
pub mod drills;
pub mod era1944;
pub mod exercises;
pub mod fidelity;
pub mod kernel;
pub mod profile;
pub mod scenario;
pub mod stats;
pub mod vignettes;

pub use kernel::{Models, Sim};

use rb_core::control::Controller;
use rb_core::World;
use scenario::{ScenarioConfig, GER, OBJECTIVE, US};
use stats::{Outcome, RunSummary};
use std::sync::Arc;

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

/// AI controllers for every person, by side doctrine and billet.
pub fn default_controllers(w: &World) -> Vec<Box<dyn Controller>> {
    let (us, ger) = (Arc::new(era1944::doctrine::us()), Arc::new(era1944::doctrine::german()));
    w.persons.iter().map(|p| {
        let d = if p.side == US { &us } else { &ger };
        rb_doctrine::controller_for(p.billet, d.clone())
    }).collect()
}

/// End conditions of a scenario (see scenario::Kind).
pub fn outcome(sim: &Sim, sc: &scenario::Scenario, limit: f64) -> Option<Outcome> {
    let w = &sim.w;
    let att = sc.attacker; let def = if att == US { GER } else { US };
    let total = |s| w.persons.iter().filter(|p| p.side == s).count();
    if sim.side_able(att) * 4 < total(att) { return Some(Outcome::AttackerBroken) }
    if sim.side_able(def) * 4 < total(def) { return Some(Outcome::DefenderBroken) }
    let near = |s, r: f64| w.persons.iter().filter(|p| p.side == s && p.can_act() && !p.is_casualty() && p.pos.dist(sc.objective) < r).count();
    match sc.kind {
        scenario::Kind::Attack => {
            if near(att, 60.0) >= 4 && near(def, 120.0) == 0 { return Some(Outcome::AttackerTookObjective) }
            if w.t >= limit { return Some(if near(def, 150.0) > 0 { Outcome::DefenderHeld } else { Outcome::TimeLimit }) }
        }
        scenario::Kind::Meeting => if w.t >= limit { return Some(Outcome::TimeLimit) },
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

/// `run`, optionally with per-stage timers (`Sim::prof`, reported by `rb run --profile`).
pub fn run_with(sc: &scenario::Scenario, cfg: &ScenarioConfig, terrain: &rb_core::terrain::Terrain, verbose: bool, lod: bool, profile: bool) -> (Sim, RunSummary) {
    let start = std::time::Instant::now();
    let mut w = (sc.build)(cfg, terrain);
    w.log.verbose = verbose;
    let ctrls = default_controllers(&w);
    let mut sim = Sim::new(w, default_models(), ctrls);
    sim.policy.enabled = lod;
    if profile { sim.prof = Some(Box::default()); }
    let mut arrival = None;
    let o = loop {
        sim.step();
        if sim.w.tick % 10 == 0 {
            if arrival.is_none() {
                let (mut n, mut near) = (0, 0);
                for p in sim.w.persons.iter().filter(|p| p.side == sc.attacker && p.can_act()) { n += 1; near += p.pos.dist_le(sc.objective, stats::ARRIVAL_M) as usize; }
                if 2 * near >= n && n > 0 { arrival = Some(sim.w.t); }
            }
            let t0 = sim.tic();
            let o = outcome(&sim, sc, cfg.time_limit_s);
            sim.toc(profile::Stage::Outcome, t0);
            if let Some(o) = o { break o }
        }
    };
    let mut s = stats::summarise(&sim.w, &sim.stats, o, cfg.seed, start.elapsed().as_secs_f64());
    s.arrival_t = arrival;
    s.element_man_s = sim.lod.element_man_s;
    s.refined = sim.lod.refined.clone();
    (sim, s)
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
