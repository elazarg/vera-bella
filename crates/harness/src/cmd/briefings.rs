//! Compare the cost and observable consequences of the three starting briefings.
//! The observer records decisions before arbitration. No controller can read another run.
use super::{Command, Group};
use crate::opts::{experiment, own_flag, scenarios, sim_opts_with};
use rb_core::belief::FriendMark;
use rb_core::control::{Act, AimPoint, Controller, Observation};
use rb_core::world::InitialPositions;
use rb_sim::experiment::Experiment;
use rb_sim::Sim;
use std::sync::{Arc, Mutex};

pub const CMD: Command = Command { name: "briefings", group: Group::Sim, run: main, help:
"  rb briefings --scenario NAME [--seed N]          starting position records and allocated bytes
               [--compare] [--limit S]              also compare decisions until the first difference
" };

fn main(args: &[String]) {
    let (mut opts, _) = sim_opts_with(args, &[("--compare", false)]);
    let compare = own_flag(&opts, "--compare").is_some();
    println!("# build {}", crate::build());
    for sc in scenarios(&opts) {
        opts.scenario = sc.name.into();
        let e = experiment(&opts, &sc, opts.cfg.seed);
        println!("# options-json {}", crate::export::options_json(&opts, &e, false));
        let terrain = (sc.terrain)();
        let authored = e.sim(&terrain, false);
        println!("# scenario {} initial_positions={:?}", sc.name, authored.w.initial_positions);
        let mut authored = Some(authored);
        let mut runs = Vec::new();
        for scope in [InitialPositions::Organization, InitialPositions::Unit, InitialPositions::None] {
            // Change only the scope, before Sim::new seeds memories. Keep normal
            // experiment construction, including exercises and scheduled inputs.
            let sim = authored.take_if(|s| s.w.initial_positions == scope).unwrap_or_else(|| {
                let mut variant = e.clone();
                let build = variant.sc.build.clone();
                variant.sc.build = Arc::new(move |cfg, map| {
                    let mut w = build(cfg, map);
                    w.initial_positions = scope;
                    w
                });
                variant.sim(&terrain, false)
            });
            let people = &sim.w.persons;
            let marks: usize = people.iter().map(|p| p.belief.friends.len()).sum();
            let slots: usize = people.iter().map(|p| p.belief.friends.capacity()).sum();
            println!("{:?} people={} marks={marks} allocated_bytes={}", scope, people.len(), slots * size_of::<FriendMark>());
            if compare { runs.push(Run::new(sim)); }
        }
        if compare { compare_decisions(&e, runs); }
    }
}

#[derive(Debug, PartialEq)]
struct Decision {
    acts: Vec<Act>,
    reason: String,
    order: Option<u64>,
}

// One slot per person. Even an empty request list is distinct from no decision this tick.
type Slot = Arc<Mutex<Option<Decision>>>;
struct Recorder(Box<dyn Controller>, Slot);
impl Controller for Recorder {
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        let acts = self.0.step(obs);
        *self.1.lock().unwrap() = Some(Decision {
            acts: acts.clone(), reason: self.0.reason().to_owned(), order: self.0.active_order(),
        });
        acts
    }
    fn kind(&self) -> &'static str { self.0.kind() }
    fn reason(&self) -> &str { self.0.reason() }
    fn active_order(&self) -> Option<u64> { self.0.active_order() }
    fn vehicle_task(&self) -> Option<(&'static str, Option<AimPoint>)> { self.0.vehicle_task() }
    fn formation_state(&self) -> Option<&'static str> { self.0.formation_state() }
}

struct Run {
    sim: Sim,
    slots: Vec<Slot>,
}
impl Run {
    fn new(mut sim: Sim) -> Self {
        let mut slots = Vec::new();
        sim.controllers = sim.controllers.into_iter().map(|c| {
            let slot = Slot::default();
            slots.push(slot.clone());
            Box::new(Recorder(c, slot)) as Box<dyn Controller>
        }).collect();
        Self { sim, slots }
    }
}

fn compare_decisions(e: &Experiment, mut runs: Vec<Run>) {
    let mut decisions = 0;
    loop {
        let t = runs[0].sim.w.t;
        let ends: Vec<_> = runs.iter_mut().map(|r| e.advance(&mut r.sim)).collect();
        for person in 0..runs[0].slots.len() {
            let [org, unit, none] = [0, 1, 2].map(|i: usize| runs[i].slots[person].lock().unwrap().take());
            decisions += usize::from(org.is_some());
            if org != unit || org != none {
                println!("first difference at {t:.1}s person={person} Organization={org:?} Unit={unit:?} None={none:?}");
                return;
            }
        }
        if ends.iter().any(Option::is_some) {
            let until = runs[0].sim.w.t;
            if ends.iter().all(|end| *end == ends[0]) {
                println!("same decisions={decisions} until={until:.1}s end={:?}", ends[0].unwrap());
            } else {
                println!("different endings at {until:.1}s (Organization, Unit, None) {ends:?}");
            }
            return;
        }
    }
}
