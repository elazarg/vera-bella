//! All staff and platforms advance together. The shift and kernel take
//! turns owning one World. The unused slot has no people or vehicles.
use super::super::{Crew, Run, SPEED, STEP};
use super::{
    layout::{offset, Place},
    Detail,
};
use crate::{default_models, scenario::empty_world, Sim};
use rb_core::{
    control::{Act, Controller, Observation},
    person::Pace,
    terrain::Terrain,
    World, V2,
};

struct Order(Option<Act>);
impl Controller for Order {
    fn kind(&self) -> &'static str {
        "Field service"
    }
    fn step(&mut self, _: &Observation) -> Vec<Act> {
        self.0.take().into_iter().collect()
    }
}

pub struct Leg {
    pub duty: usize,
    pub start: u32,
    pub to: V2,
    pub stopped: Option<f64>,
    /// Whole-crew centre or vehicle centre at each ten-second exchange.
    pub points: Vec<V2>,
}

pub(super) struct Motion {
    pub places: Vec<Place>,
    pub legs: Vec<Leg>,
    active: Vec<Option<usize>>,
    sim: Option<Sim>,
}

fn position(w: &World, c: &Crew, place: &Place) -> V2 {
    if let Some(id) = place.vehicle {
        return w.platforms[id.0 as usize].pos;
    }
    c.members
        .iter()
        .fold(V2::ZERO, |p, &id| p + w.person(id).pos)
        * (1. / c.members.len() as f64)
}

fn arrived(w: &World, c: &Crew, place: &Place, to: V2) -> bool {
    if let Some(id) = place.vehicle {
        let v = &w.platforms[id.0 as usize];
        return v.move_to.is_none() && v.speed == 0. && v.pos.dist(to) <= 2.;
    }
    c.members.iter().enumerate().all(|(k, &id)| {
        let p = w.person(id);
        p.move_to.is_none() && p.pos.dist(to + offset(k, c.members.len())) <= 1.
    })
}

impl Motion {
    pub fn new(r: &mut Run, places: Vec<Place>, detail: Detail) -> Self {
        let sim = (detail == Detail::Entity).then(|| {
            let spare = empty_world(0, Terrain::flat(10., 10., 5.), Default::default());
            let mut world = std::mem::replace(&mut r.world, spare);
            world.dt = 0.5;
            let controllers = world
                .persons
                .iter()
                .map(|_| Box::new(Order(None)) as Box<dyn Controller>)
                .collect();
            let mut sim = Sim::new(world, default_models(), controllers);
            sim.rates.enabled = false;
            sim.policy.enabled = false;
            sim.periods.perceive = 10;
            sim.periods.physiology = 2;
            std::mem::swap(&mut r.world, &mut sim.w);
            sim
        });
        Self {
            sim,
            active: vec![None; places.len()],
            places,
            legs: Vec::new(),
        }
    }

    pub fn send(&mut self, r: &Run, crew: usize, start: u32, to: V2) {
        let c = &r.crews[crew];
        let place = &self.places[crew];
        assert!(self.active[crew].is_none());
        self.active[crew] = Some(self.legs.len());
        self.legs.push(Leg {
            duty: c.active.unwrap(),
            start,
            to,
            stopped: None,
            points: vec![position(&r.world, c, place)],
        });
        if let Some(sim) = self.sim.as_mut() {
            if place.vehicle.is_some() {
                sim.seat(
                    c.members[0],
                    Box::new(Order(Some(Act::Drive {
                        to: Some(to),
                        speed: SPEED,
                    }))),
                );
            } else {
                for (k, &id) in c.members.iter().enumerate() {
                    sim.seat(
                        id,
                        Box::new(Order(Some(Act::Move {
                            to: to + offset(k, c.members.len()),
                            pace: Pace::Walk,
                        }))),
                    );
                }
            }
        }
    }

    pub fn advance(&mut self, r: &mut Run, t: u32) -> Vec<usize> {
        let w = &mut r.world;
        if let Some(sim) = self.sim.as_mut() {
            std::mem::swap(w, &mut sim.w);
            assert_eq!(sim.w.t, (t - STEP) as f64);
            while sim.w.t < t as f64 {
                sim.step();
                for (c, slot) in self.active.iter().enumerate() {
                    let Some(index) = *slot else { continue };
                    let leg = &mut self.legs[index];
                    if leg.stopped.is_none()
                        && arrived(&sim.w, &r.crews[c], &self.places[c], leg.to)
                    {
                        leg.stopped = Some(sim.w.t);
                    }
                }
            }
            std::mem::swap(w, &mut sim.w);
        } else {
            // Matched crew timetable. Only straight-line distance and a
            // nominal rate determine each booking. No platform ticks run.
            w.t = t as f64;
            w.tick = (t / STEP) as u64;
            for (c, slot) in self.active.iter().enumerate() {
                let Some(index) = *slot else { continue };
                let leg = &mut self.legs[index];
                let place = &self.places[c];
                let from = leg.points[0];
                let speed = if place.vehicle.is_some() { SPEED } else { 1.35 };
                let seconds = from.dist(leg.to) / speed;
                let fraction = ((t - leg.start) as f64 / seconds.max(1e-6)).min(1.);
                let pos = from + (leg.to - from) * fraction;
                let diff = pos - *leg.points.last().unwrap();
                for &id in &r.crews[c].members {
                    let p = w.person_mut(id);
                    p.pos = p.pos + diff;
                }
                if let Some(id) = place.vehicle {
                    w.platforms[id.0 as usize].pos = pos
                }
                if fraction >= 1. {
                    leg.stopped = Some(leg.start as f64 + seconds)
                }
            }
        }
        let mut stopped = vec![];
        for (c, slot) in self.active.iter_mut().enumerate() {
            let Some(index) = *slot else { continue };
            let leg = &mut self.legs[index];
            leg.points.push(position(w, &r.crews[c], &self.places[c]));
            if leg.stopped.is_some() {
                stopped.push(c);
                *slot = None;
            }
        }
        stopped
    }
}
