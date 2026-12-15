//! The detailed comparison owns movement and energy for the eight couriers.
//! A leg starts at a shift boundary. Delivery is signed at the first boundary
//! after physical arrival. Return requires another journey by the same person.
use super::{site, Crew, Role, Run, HQ, STEP};
use crate::{default_models, scenario::empty_world, Sim};
use rb_core::{
    control::{Act, Controller, Observation},
    org::{Echelon, Formation, Unit},
    person::Pace,
    PersonId, UnitId, World, V2,
};

struct Walk(Option<V2>);
impl Controller for Walk {
    fn kind(&self) -> &'static str {
        "Courier"
    }
    fn step(&mut self, o: &Observation) -> Vec<Act> {
        if let Some(to) = self.0 {
            if o.me.moving_to.is_none() && o.me.pos.dist(to) > 1. {
                return vec![Act::Move {
                    to,
                    pace: Pace::Walk,
                }];
            }
        }
        vec![]
    }
}

pub(super) struct Couriers {
    sim: Sim,
    // local PersonId is the index into these links
    links: Vec<(PersonId, usize, V2)>,
}

impl Couriers {
    pub fn new(w: &World, crews: &[Crew]) -> Self {
        let mut local = empty_world(w.seed, w.terrain.clone(), w.catalogue.clone());
        let mut links = Vec::new();
        for (crew, c) in crews
            .iter()
            .enumerate()
            .filter(|(_, c)| c.role == Role::Runner)
        {
            let source = c.members[0];
            let mut person = w.person(source).clone();
            let i = links.len() as u32;
            // Parallel counters, so the couriers do not all try to occupy
            // the same spot. Translate both ends by the same amount.
            let offset = V2::new((i as f64 - 3.5) * 3., 0.);
            person.id = PersonId(i);
            person.pos = person.pos + offset;
            let parent = w.unit(person.unit);
            person.unit = UnitId(i);
            local.units.push(Unit {
                id: person.unit,
                name: person.name.clone(),
                echelon: Echelon::Team,
                parent: None,
                children: vec![],
                members: vec![person.id],
                formation: Formation::File,
                ..parent.clone()
            });
            local.persons.push(person);
            links.push((source, crew, offset));
        }
        let controllers = links
            .iter()
            .map(|_| Box::new(Walk(None)) as Box<dyn Controller>)
            .collect();
        let mut sim = Sim::new(local, default_models(), controllers);
        sim.policy.enabled = false;
        sim.rates.enabled = false;
        Self { sim, links }
    }

    pub fn advance(&mut self, r: &mut Run, t: u32) {
        for (i, &(_, c, offset)) in self.links.iter().enumerate() {
            let Some(k) = r.crews[c].active else { continue };
            let d = &r.duties[k];
            if d.start == t - STEP {
                self.sim
                    .seat(PersonId(i as u32), Box::new(Walk(Some(site(HQ) + offset))));
            }
        }
        while self.sim.w.t + 1e-6 < t as f64 {
            self.sim.step();
        }
        for (i, &(source, c, offset)) in self.links.iter().enumerate() {
            let actor = self.sim.w.person(PersonId(i as u32));
            let p = r.world.person_mut(source);
            p.pos = actor.pos - offset;
            p.physio = actor.physio.clone();
            let Some(k) = r.crews[c].active else { continue };
            let d = &mut r.duties[k];
            let home = site(r.crews[c].home);
            if actor.move_to.is_some() {
                continue;
            }
            if d.turn.is_none() && p.pos.dist(d.to) <= 1. {
                d.turn = Some(t);
                self.sim.seat(actor.id, Box::new(Walk(Some(home + offset))));
            } else if d.turn.is_some() && p.pos.dist(home) <= 1. {
                d.end = Some(t);
            }
        }
    }
}
