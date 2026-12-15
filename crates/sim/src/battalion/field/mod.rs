//! Battalion field exercise. Services use the original shift's staff,
//! radio, receipt book, dispatch policy, loan agreement and stock accounting.
mod layout;
mod motion;
#[cfg(test)]
mod tests;
use super::{arrivals, setup, Role, Run, Shift, Variant, BORROWER, CLEAR, CLOSE, HQ, RELIEF, STEP};
pub use layout::Place;
use layout::{station, FORWARD, LOAN_X, PARK, REAR, RELAY, TRANSFER_Y};
pub use motion::Leg;
use motion::Motion;
use rb_core::V2;
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Exercise {
    Reserve,
    Loan,
    Direct,
    Relay,
    NoDispatch,
}

impl Exercise {
    pub const ALL: [Self; 5] = [
        Self::Reserve,
        Self::Loan,
        Self::Direct,
        Self::Relay,
        Self::NoDispatch,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Reserve => "reserve",
            Self::Loan => "loan",
            Self::Direct => "direct",
            Self::Relay => "relay",
            Self::NoDispatch => "no-dispatch",
        }
    }
    fn single(self) -> bool {
        matches!(self, Self::Reserve | Self::Loan)
    }
    fn relay(self) -> bool {
        matches!(self, Self::Relay | Self::NoDispatch)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Detail {
    Entity,
    Timetable,
}

pub struct Record {
    pub run: Run,
    pub exercise: Exercise,
    pub detail: Detail,
    pub places: Vec<Place>,
    pub legs: Vec<Leg>,
    pub watches: Vec<[usize; 5]>,
}

struct Field {
    shift: Shift,
    exercise: Exercise,
    motion: Motion,
    unassigned: [VecDeque<usize>; 3],
    // The party responsible for each case until a bearer team reaches it.
    party: Vec<Option<usize>>,
    relay: VecDeque<Vec<usize>>,
    crossing: VecDeque<V2>,
}

impl Field {
    fn open(&mut self, office: usize) {
        let shift = &mut self.shift;
        self.unassigned[office].push_back(shift.run.cases.len());
        self.party.push(None);
        shift.run.cases.push(super::Case {
            company: office,
            times: vec![shift.at],
        });
    }

    fn local(&mut self) {
        let s = &mut self.shift;
        for office in 0..CLEAR {
            while !self.unassigned[office].is_empty() {
                let Some(c) = s.free(office, Role::Aid) else {
                    break;
                };
                let id = self.unassigned[office].pop_front().unwrap();
                self.party[id] = Some(c);
                let x = self.motion.places[c].start.x;
                s.assign(c, V2::new(x, FORWARD), 0, 0, vec![id], None);
            }
        }
        while !self.relay.is_empty() {
            let Some(c) = s.free(CLEAR, Role::Shuttle) else {
                break;
            };
            let load = self.relay.pop_front().unwrap();
            s.assign(
                c,
                V2::new(self.motion.places[c].start.x, REAR),
                0,
                0,
                load,
                None,
            );
        }
        s.local_work();
    }

    fn base(&self, c: usize) -> V2 {
        let crew = &self.shift.run.crews[c];
        if crew.home != crew.office {
            V2::new(LOAN_X, PARK)
        } else {
            self.motion.places[c].start
        }
    }

    /// Replace a new travelling duty's provisional times before the next
    /// exchange. Both clocks visit the same physical bays, even on a loan.
    fn depart(&mut self, first: usize) {
        for i in first..self.shift.run.duties.len() {
            let r = &self.shift.run;
            let d = &r.duties[i];
            let c = d.crew;
            let from = self.base(c);
            let to = match r.crews[c].role {
                Role::Bearer => {
                    let party = self.party[d.cases[0]].unwrap();
                    V2::new(self.motion.places[party].start.x, FORWARD + 3.)
                }
                Role::Aid | Role::Shuttle => d.to,
                Role::Ambulance => {
                    if let Some(dest) = d.transfer_to {
                        assert!(self.crossing.is_empty());
                        let x = if dest == BORROWER {
                            LOAN_X
                        } else {
                            self.motion.places[c].start.x
                        };
                        self.crossing
                            .extend([V2::new(x, TRANSFER_Y), V2::new(x, PARK)]);
                        V2::new(from.x, TRANSFER_Y)
                    } else {
                        V2::new(from.x, if self.exercise.relay() { RELAY } else { REAR })
                    }
                }
                Role::Truck => {
                    let dest = r.reports[d.paper.unwrap()].reading.company;
                    if dest == CLEAR {
                        V2::new(from.x, REAR)
                    } else {
                        V2::new(station(dest).x, from.y)
                    }
                }
                Role::Runner => station(HQ),
                _ => continue,
            };
            let d = &mut self.shift.run.duties[i];
            d.turn = None;
            d.end = None;
            d.to = to;
            self.motion.send(&self.shift.run, c, self.shift.at, to);
        }
    }

    fn stopped(&mut self, c: usize) {
        let t = self.shift.at;
        let r = &self.shift.run;
        let crew = &r.crews[c];
        let k = crew.active.unwrap();
        let d = &r.duties[k];
        if d.turn.is_some() {
            self.shift.run.duties[k].end = Some(t);
            return;
        }
        if d.transfer_to.is_some() {
            if let Some(next) = self.crossing.pop_front() {
                self.motion.send(r, c, t, next);
            } else {
                self.shift.run.duties[k].turn = Some(t);
                self.shift.run.duties[k].end = Some(t);
            }
            return;
        }
        if crew.role == Role::Aid {
            // Present the case locally. The party stays until the other
            // crew arrives. Nothing is sent directly to headquarters.
            self.shift.pickup[crew.home].push_back(d.cases[0]);
            return;
        }
        if crew.role == Role::Bearer {
            let id = d.cases[0];
            let aid = self.party[id].take().unwrap();
            let duty = r.crews[aid].active.unwrap();
            assert_eq!(r.duties[duty].cases, [id]);
            // Both parties must still be at the shared pickup. No
            // outstanding assignment can follow a departed field party.
            let party = &r.crews[aid];
            assert!(crew.members.iter().all(|&i| party.members.iter().any(|&j| r
                .world
                .person(i)
                .pos
                .dist(r.world.person(j).pos)
                <= 6.)));
            self.shift.run.duties[duty].turn = Some(t);
            self.motion.send(&self.shift.run, aid, t, self.base(aid));
        }
        self.shift.run.duties[k].turn = Some(t);
        self.motion.send(&self.shift.run, c, t, self.base(c));
    }

    // Check actual custody against the duty book at each recorded minute.
    fn verify(&self) {
        let r = &self.shift.run;
        let w = &r.world;
        for &c in &self.shift.watch {
            let team = &r.crews[c];
            let officer = team.members[0];
            assert_eq!(w.unit_leader(w.person(officer).unit), Some(officer));
            assert!(w.person(team.members[1]).kit.radio.is_some());
        }
        assert_eq!(
            w.persons.iter().filter(|p| p.kit.radio.is_some()).count(),
            self.shift.watch.len()
        );
        for (crew, place) in r.crews.iter().zip(&self.motion.places) {
            if let Some(id) = place.vehicle {
                for (k, &p) in crew.members.iter().enumerate() {
                    let a = w.aboard[p.0 as usize].unwrap();
                    assert_eq!((a.platform, a.slot as usize), (id, k));
                    assert_eq!(w.platforms[id.0 as usize].crew[k], Some(p));
                }
            }
        }
    }

    fn advance(&mut self) {
        let stopped = self.motion.advance(&mut self.shift.run, self.shift.at);
        for c in stopped {
            self.stopped(c)
        }
        for c in 0..self.shift.run.crews.len() {
            self.shift
                .settle(c, self.exercise.relay().then_some(&mut self.relay));
        }
        self.shift.receive();
    }
}

pub fn run(seed: u64, exercise: Exercise, detail: Detail) -> Record {
    simulate(seed, exercise, detail, CLOSE)
}

fn simulate(seed: u64, exercise: Exercise, detail: Detail, until: u32) -> Record {
    let variant = if exercise == Exercise::Loan {
        Variant::HalfLoan
    } else {
        Variant::HalfFleet
    };
    let mut shift = setup(seed, variant);
    // Retain the half-fleet roster and change only the dispatch permission.
    if exercise == Exercise::NoDispatch {
        shift.run.variant = Variant::NoDispatch
    }
    let places = layout::install(&mut shift.run, exercise.relay());
    let motion = Motion::new(&mut shift.run, places, detail);
    let mut f = Field {
        shift,
        exercise,
        motion,
        unassigned: Default::default(),
        party: vec![],
        relay: VecDeque::new(),
        crossing: VecDeque::new(),
    };
    let mut jobs = arrivals(seed);
    let mut watches = vec![];
    for t in (0..=until).step_by(STEP as usize) {
        f.shift.at = t;
        if t > 0 {
            f.advance()
        }
        if t == 0 || t == RELIEF {
            f.shift.take_watch();
            watches.push(f.shift.watch);
        }
        while jobs.front().is_some_and(|(time, _)| *time == t) {
            let (_, office) = jobs.pop_front().unwrap();
            if !exercise.single() || office == BORROWER {
                f.open(office)
            }
        }
        if t < CLOSE {
            let first = f.shift.run.duties.len();
            f.shift.change_offices();
            f.local();
            if t % 60 == 0 {
                f.shift.report((t / 60) as usize % super::COMPANIES);
                f.shift.dispatch();
            }
            f.depart(first);
        }
        if t % 60 == 0 {
            f.verify();
            f.shift.record()
        }
    }
    Record {
        run: f.shift.run,
        exercise,
        detail,
        places: f.motion.places,
        legs: f.motion.legs,
        watches,
    }
}
