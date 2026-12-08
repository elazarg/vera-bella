//! One experiment, resolved once: the scenario, its configuration (seed included), the effective
//! fidelity policy and the scheduled interventions (the exercise umpire). Every way of running a
//! seed (a single run, a batch, a probe, a trace, a replay) builds and steps its simulation
//! from this, and every run header is written from it, so that a seed and its recorded options
//! identify one experiment (P7): a surprising batch seed opened as a replay behaves the same.
use crate::drills::Umpire;
use crate::scenario::{Scenario, ScenarioConfig};
use crate::stats::{self, RunSummary};
use crate::Sim;
use rb_core::terrain::Terrain;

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
        Experiment { sc: sc.clone(), cfg: cfg.clone(), lod: lod_requested && !crate::drills::is_drill(sc.name), umpire: umpire.clone() }
    }

    /// The same experiment with another seed.
    pub fn with_seed(&self, seed: u64) -> Experiment { let mut e = self.clone(); e.cfg.seed = seed; e }

    /// Build the world and the simulation, ready for its first step.
    pub fn sim(&self, terrain: &Terrain, verbose: bool) -> Sim {
        let mut w = (self.sc.build)(&self.cfg, terrain);
        w.log.verbose = verbose;
        let ctrls = crate::default_controllers(&w);
        let mut sim = Sim::new(w, crate::default_models(), ctrls);
        sim.policy.enabled = self.lod;
        sim
    }

    /// One tick: the kernel, then the scheduled interventions due in it.
    pub fn step(&self, sim: &mut Sim) {
        sim.step();
        self.umpire.step(sim);
    }

    /// Run to the scenario's end; `profile`: per-stage timers (`Sim::prof`).
    pub fn run(&self, terrain: &Terrain, verbose: bool, profile: bool) -> (Sim, RunSummary) {
        let start = std::time::Instant::now();
        let sc = &self.sc;
        let mut sim = self.sim(terrain, verbose);
        if profile { sim.prof = Some(Box::default()); }
        let mut arrival = None;
        let o = loop {
            self.step(&mut sim);
            if sim.w.tick % 10 == 0 {
                if arrival.is_none() {
                    let (mut n, mut near) = (0, 0);
                    for p in sim.w.persons.iter().filter(|p| p.side == sc.attacker && p.can_act()) { n += 1; near += p.pos.dist_le(sc.objective, stats::ARRIVAL_M) as usize; }
                    if 2 * near >= n && n > 0 { arrival = Some(sim.w.t); }
                }
                let t0 = sim.tic();
                let o = crate::outcome(&sim, sc, self.cfg.time_limit_s);
                sim.toc(crate::profile::Stage::Outcome, t0);
                if let Some(o) = o { break o }
            }
        };
        let mut s = stats::summarise(&sim.w, &sim.stats, o, self.cfg.seed, start.elapsed().as_secs_f64());
        s.arrival_t = arrival;
        s.element_man_s = sim.lod.element_man_s;
        s.refined = sim.lod.refined.clone();
        (sim, s)
    }
}
