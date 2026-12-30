//! One experiment, resolved once: the scenario, its configuration (seed included), the effective
//! fidelity policy and the scheduled interventions (the exercise umpire). Every way of running a
//! seed (a single run, a batch, a probe, a trace, a replay) builds and steps its simulation
//! from this, and every run header is written from it, so that a seed and its recorded options
//! identify one experiment (P7): a surprising batch seed opened as a replay behaves the same.
use crate::drills::Umpire;
use crate::scenario::{Scenario, ScenarioConfig};
use crate::stats::{self, Outcome, RunSummary};
use crate::Sim;
use rb_core::terrain::Terrain;

pub const SHARED_ATTENTION_VARIANT: &str = "shared_attention";
pub const AUDITORY_HABITUATION_VARIANT: &str = "auditory_habituation";
pub const FORMATION_PERCEPTION_VARIANT: &str = "formation_perception";

#[derive(Clone)]
pub struct Experiment {
    pub sc: Scenario,
    pub cfg: ScenarioConfig,
    /// The fidelity policy in effect (P9): what was asked for, except that a training-field
    /// drill is always run man by man (nothing would refine it: there is no enemy).
    pub lod: bool,
    pub umpire: Umpire,
}

impl Experiment {
    /// Resolve the effective experiment from the requested options.
    pub fn resolve(sc: &Scenario, cfg: &ScenarioConfig, lod_requested: bool, umpire: &Umpire) -> Experiment {
        // Live browser runs select their pack directly, bypassing CLI option checks.
        if !cfg.variants.is_empty() {
            crate::battalion::relief::validate_choices(sc.battalion_relief.as_ref(), cfg)
                .unwrap_or_else(|why| panic!("{why}"));
        }
        Experiment { sc: sc.clone(), cfg: cfg.clone(), lod: lod_requested && !crate::drills::is_drill(sc), umpire: umpire.clone() }
    }

    /// The same experiment with another seed.
    pub fn with_seed(&self, seed: u64) -> Experiment { let mut e = self.clone(); e.cfg.seed = seed; e }

    /// Build the world and the simulation, ready for its first step.
    pub fn sim(&self, terrain: &Terrain, verbose: bool) -> Sim {
        let mut w = (self.sc.build)(&self.cfg, terrain);
        w.log.verbose = verbose;
        let ctrls = crate::default_controllers(&w);
        let mut models = crate::default_models();
        let formed = self.cfg.variant(FORMATION_PERCEPTION_VARIANT);
        let habituate = self.cfg.variant(AUDITORY_HABITUATION_VARIANT);
        if formed || habituate {
            models.senses = Box::new(rb_senses::HumanSenses::with_formation_perception(formed).auditory_habituation(habituate));
        }
        let mut sim = Sim::new(w, models, ctrls);
        if self.cfg.variant(SHARED_ATTENTION_VARIANT) {
            sim.enable_shared_attention();
        }
        sim.policy.enabled = self.lod;
        sim.quiet.interventions = self.umpire.active();
        if let Some(transfer) = self.sc.casualty_transfer {
            let party = self.sc.battalion_relief.and_then(|spec| spec.aid).map(|x| x.0);
            crate::drills::care::setup(&mut sim, self.sc.attacker, self.sc.objective, transfer, party);
        }
        if let Some(course) = self.sc.course {
            crate::drills::grounds::setup(&mut sim, course, &self.cfg);
        }
        if let Some(watch) = self.sc.battalion_relief {
            crate::battalion::relief::setup(&mut sim, watch, &self.cfg);
        }
        sim
    }

    /// One tick: the kernel, then the scheduled interventions due in it. Raw stepping, for
    /// probes that inspect a chosen time; a run to its end advances with [`Experiment::advance`].
    pub fn step(&self, sim: &mut Sim) {
        sim.step();
        self.umpire.step(sim);
    }

    /// Is the end checked after the tick just completed? Once a simulated second (every 10th
    /// tick of 0.1 s).
    pub fn end_check_due(sim: &Sim) -> bool { sim.w.tick % ticks_per_s(sim) == 0 }

    /// The one owner of "advance a tick and check the end" (review 938cc52 §3): the kernel, the
    /// interventions due in the tick, then, on a check tick, the end condition on the completed
    /// tick. `Some(outcome)` once the run is over: the tick just completed is the last one, and a
    /// caller that samples (a replay, a live client) samples it as the terminal state. Every way
    /// of running a seed to its end goes through this, so they agree on the last tick.
    pub fn advance(&self, sim: &mut Sim) -> Option<Outcome> {
        self.step(sim);
        if !Self::end_check_due(sim) { return None }
        let t0 = sim.tic();
        let o = crate::end(sim, &self.sc, self.cfg.time_limit_s);
        sim.toc(crate::profile::Stage::Outcome, t0);
        o
    }

    /// Run to the scenario's end; `profile`: per-stage timers (`Sim::prof`).
    pub fn run(&self, terrain: &Terrain, verbose: bool, profile: bool) -> (Sim, RunSummary) {
        let start = std::time::Instant::now();
        let sc = &self.sc;
        let mut sim = self.sim(terrain, verbose);
        if profile { sim.prof = Some(Box::default()); }
        let mut arrival = None;
        // (the track of the run's record, docs/38 §13: read only, sampled at the end-check rate)
        let mut track = stats::record::Tracker::new(&sim.w, self.cfg.time_limit_s);
        track.sample(&sim.w);
        let o = loop {
            let end = self.advance(&mut sim);
            if Self::end_check_due(&sim) { track.sample(&sim.w); }
            // arrival, sampled at the end-check rate (before 2026-12-10 inside the same check)
            if arrival.is_none() && Self::end_check_due(&sim) {
                let (mut n, mut near) = (0, 0);
                for p in sim.w.persons.iter().filter(|p| p.side == sc.attacker && p.can_act()) { n += 1; near += p.pos.dist_le(sc.objective, stats::ARRIVAL_M) as usize; }
                if 2 * near >= n && n > 0 { arrival = Some(sim.w.t); }
            }
            if let Some(o) = end { break o }
        };
        let mut s = stats::summarise(&sim.w, &sim.stats, o, self.cfg.seed, start.elapsed().as_secs_f64());
        s.arrival_t = arrival;
        s.element_man_s = sim.lod.element_man_s;
        s.refined = sim.lod.refined.clone();
        s.rec.track = track.finish(&sim.w);
        if let Some(m) = &sim.end_met {
            s.rec.end_met_s = Some(m.t);
            s.rec.end_rule = m.label.clone();
            s.rec.deadline_rule = m.deadline_rule;
            s.rec.run_on_cut = m.run_on_cut(sim.w.t);
        }
        (sim, s)
    }
}

/// Ticks in a simulated second.
pub fn ticks_per_s(sim: &Sim) -> u64 { (1.0 / sim.w.dt).round().max(1.0) as u64 }
