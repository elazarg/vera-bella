//! Two hours at a divisional medical battalion. See docs/research/battalion.
//! An unarmed service exercise on a coarse clock with World people and units,
//! physiological work, and ordinary FieldComms. Each staff member has exactly
//! one crew. Each crew owns at most one assignment at any point in time.
mod couriers;
mod desk;
pub mod field;
pub mod relief;
mod links;
mod loan;
pub use loan::{Loan, Request, BORROWER, LENDER, TRANSFER};
mod road;
mod roster;
pub use road::{Journey, Leg, SPEED};
#[cfg(test)]
mod tests;

use crate::{
    pack, physique,
    scenario::{empty_world, Builder},
};
pub use desk::{Link, Reading, Report};
use rb_comms::FieldComms;
use rb_core::{person::Pace, terrain::Terrain, PersonId, Rng, World, V2};
use roster::site;
use std::collections::VecDeque;

pub const CLOSE: u32 = 7200;
pub const RELIEF: u32 = CLOSE / 2;
pub const STEP: u32 = 10;
pub const LOAD: u32 = 16;
pub const INITIAL: [u32; 5] = [24, 24, 24, 48, 640];
const COMPANIES: usize = 4;
const CLEAR: usize = 3;
const HQ: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Normal,
    Messengers,
    NoDispatch,
    HalfFleet,
    Detailed,
    Loan,
    HalfLoan,
}
impl Variant {
    pub const ALL: [Self; 7] = [
        Self::Normal,
        Self::Messengers,
        Self::NoDispatch,
        Self::HalfFleet,
        Self::Detailed,
        Self::Loan,
        Self::HalfLoan,
    ];
    pub fn lends(self) -> bool {
        matches!(self, Self::Loan | Self::HalfLoan)
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Messengers => "messengers",
            Self::NoDispatch => "no-dispatch",
            Self::HalfFleet => "half-fleet",
            Self::Detailed => "detailed",
            Self::Loan => "loan",
            Self::HalfLoan => "half-loan",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Watch,
    Truck,
    Runner,
    Bearer,
    Intake,
    Ambulance,
    Clear,
    /// Attached field parties outside the battalion establishment.
    Aid,
    Shuttle,
}

#[derive(Debug, PartialEq)]
pub struct Crew {
    /// Permanent roster and current dispatch office. The roster never changes.
    pub home: usize,
    office: usize,
    enabled: bool,
    pub role: Role,
    pub members: Vec<PersonId>,
    active: Option<usize>,
}

#[derive(Debug, PartialEq)]
pub struct Duty {
    pub crew: usize,
    /// Office at departure. Only a one-way transfer changes it on arrival.
    pub office: usize,
    pub transfer_to: Option<usize>,
    pub start: u32,
    /// Arrival at destination. Crew is committed until end, including return.
    /// Fixed legs have a schedule. Simulated trips stay open until arrival.
    pub turn: Option<u32>,
    pub end: Option<u32>,
    pub to: V2,
    pub cases: Vec<usize>,
    /// The slip being carried, or the report authorizing the shipment.
    pub paper: Option<usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Case {
    pub company: usize,
    /// Open, assigned, station door, processing, ready, aboard, received,
    /// clearing, complete. The last stamp determines the one current state.
    pub times: Vec<u32>,
}

/// Observer history. 'papers' is a pointer into the desk's actual journal.
#[derive(Debug, PartialEq, Eq)]
pub struct Frame {
    pub at: u32,
    pub stock: [u32; 5],
    pub in_transit: u32,
    pub stages: [usize; 9],
    pub papers: [Option<usize>; 4],
    pub on_duty: usize,
    pub officer: PersonId,
}

pub struct Run {
    pub world: World,
    pub variant: Variant,
    pub loan: Option<Loan>,
    pub crews: Vec<Crew>,
    pub duties: Vec<Duty>,
    pub reports: Vec<Report>,
    pub cases: Vec<Case>,
    pub frames: Vec<Frame>,
    pub journey: Option<Journey>,
}

struct Shift {
    run: Run,
    at: u32,
    stock: [u32; 5],
    received: [u32; 4],
    pickup: [VecDeque<usize>; 3],
    service: [VecDeque<usize>; 4],
    rides: [VecDeque<usize>; 3],
    watch: [usize; 5],
    desk: desk::Desk,
    comms: FieldComms,
    sequences: Vec<u64>,
}

/// Independent training workload, common to every variant. The busiest
/// origin rotates. No information about future arrivals goes to the desk.
fn arrivals(seed: u64) -> VecDeque<(u32, usize)> {
    let mut rng = Rng::stream(seed, &[0x424e_01]);
    let mut q = VecDeque::new();
    for minute in 0..105 {
        let focus = minute / 35;
        for i in 0..3 {
            let n = usize::from(i == focus) * 2 + rng.below(3);
            for _ in 0..n {
                q.push_back((minute as u32 * 60, i));
            }
        }
    }
    q
}

pub fn run(seed: u64, variant: Variant) -> Run {
    run_jobs(seed, variant, arrivals(seed))
}

/// Use ordinary vehicle ticks for the loan only. All other duties keep their service clock.
pub fn run_moving(seed: u64, variant: Variant) -> Run {
    assert!(variant.lends());
    simulate(seed, variant, arrivals(seed), true)
}

fn run_jobs(seed: u64, variant: Variant, jobs: VecDeque<(u32, usize)>) -> Run {
    simulate(seed, variant, jobs, false)
}

fn simulate(seed: u64, variant: Variant, mut jobs: VecDeque<(u32, usize)>, moving: bool) -> Run {
    let mut vehicle: Option<road::Vehicle> = None;
    let mut shift = setup(seed, variant);
    let mut walkers = (variant == Variant::Detailed)
        .then(|| couriers::Couriers::new(&shift.run.world, &shift.run.crews));
    for t in (0..=CLOSE).step_by(STEP as usize) {
        shift.at = t;
        shift.run.world.t = t as f64;
        shift.run.world.tick = (t / STEP) as u64;
        if t > 0 {
            if let Some(walkers) = &mut walkers {
                walkers.advance(&mut shift.run, t);
            }
            let driving = vehicle.as_mut().filter(|v| !v.returned).map(|v| {
                v.advance(&mut shift.run, t);
                v.log.crew
            });
            shift.advance(driving);
            shift.receive();
        }
        if t == 0 || t == RELIEF {
            shift.take_watch();
        }
        while jobs.front().is_some_and(|&(time, _)| time == t) {
            let (_, company) = jobs.pop_front().unwrap();
            shift.pickup[company].push_back(shift.run.cases.len());
            shift.run.cases.push(Case {
                company,
                times: vec![t],
            });
        }
        if t < CLOSE {
            shift.change_offices();
            shift.local_work();
            if moving && vehicle.is_none() {
                if let Some(c) = shift.run.loan.as_ref().and_then(|l| l.crew) {
                    vehicle = Some(road::Vehicle::new(&shift.run, c, t));
                }
            }
            if let Some(v) = vehicle.as_mut().filter(|v| !v.returned) {
                v.dispatch(&mut shift.run, t);
            }
            if t % 60 == 0 {
                shift.report((t / 60) as usize % COMPANIES);
                shift.dispatch();
            }
        }
        if t % 60 == 0 {
            shift.record();
        }
    }
    shift.run.journey = vehicle.map(|v| v.log);
    shift.run
}

fn setup(seed: u64, variant: Variant) -> Shift {
    let mut w = empty_world(seed, Terrain::flat(2000., 2000., 25.), pack::catalogue());
    w.dt = STEP as f64;
    let mut crews = roster::build(&mut Builder::new(&mut w));
    // Availability belongs to a particular vehicle in its original roster.
    if matches!(variant, Variant::HalfFleet | Variant::HalfLoan) {
        for home in 0..CLEAR {
            for crew in crews
                .iter_mut()
                .filter(|c| c.role == Role::Ambulance && c.home == home)
                .skip(5)
            {
                crew.enabled = false;
            }
        }
    }
    Shift {
        sequences: vec![0; w.persons.len()],
        run: Run {
            world: w,
            variant,
            loan: variant.lends().then(Loan::default),
            crews,
            duties: vec![],
            reports: vec![],
            cases: vec![],
            frames: vec![],
            journey: None,
        },
        at: 0,
        stock: INITIAL,
        received: [0; 4],
        pickup: Default::default(),
        service: Default::default(),
        rides: Default::default(),
        watch: [0; 5],
        desk: Default::default(),
        comms: Default::default(),
    }
}

impl Shift {
    fn ready(&self, c: usize) -> bool {
        let crew = &self.run.crews[c];
        crew.enabled
            && crew.active.is_none()
            && crew
                .members
                .iter()
                .all(|&id| self.run.world.person(id).can_act())
    }

    fn free(&self, office: usize, role: Role) -> Option<usize> {
        self.run
            .crews
            .iter()
            .enumerate()
            .position(|(i, c)| c.office == office && c.role == role && self.ready(i))
    }

    fn assign(
        &mut self,
        crew: usize,
        to: V2,
        out: u32,
        back: u32,
        cases: Vec<usize>,
        paper: Option<usize>,
    ) -> &mut Duty {
        assert!(self.ready(crew));
        let detailed =
            self.run.crews[crew].role == Role::Runner && self.run.variant == Variant::Detailed;
        let turn = (!detailed).then_some(self.at + out);
        self.run.crews[crew].active = Some(self.run.duties.len());
        // Attached parties retain their own duty stamps. The service
        // ledger records one transport interval through any relay.
        if !matches!(self.run.crews[crew].role, Role::Aid | Role::Shuttle) {
            for &id in &cases {
                self.run.cases[id].times.push(self.at);
            }
        }
        self.run.duties.push(Duty {
            crew,
            office: self.run.crews[crew].office,
            transfer_to: None,
            start: self.at,
            turn,
            end: turn.map(|t| t + back),
            to,
            cases,
            paper,
        });
        self.run.duties.last_mut().unwrap()
    }

    fn walking_time(&self, c: usize, to: V2) -> u32 {
        let crew = &self.run.crews[c];
        let slowest = crew
            .members
            .iter()
            .map(|&p| physique::speed_factor(self.run.world.person(p), Pace::Walk))
            .fold(1., f64::min);
        let seconds = site(crew.home).dist(to) / (1.35 * slowest);
        (seconds / STEP as f64).ceil() as u32 * STEP
    }

    fn local_work(&mut self) {
        for c in 0..self.run.crews.len() {
            let crew = &self.run.crews[c];
            let office = crew.office;
            if !self.ready(c) {
                continue;
            }
            match crew.role {
                Role::Bearer => {
                    if let Some(id) = self.pickup[office].pop_front() {
                        let to = site(office) + V2::new(0., -140.);
                        let out = self.walking_time(c, to);
                        self.assign(c, to, out, out + 40, vec![id], None);
                    }
                }
                Role::Intake | Role::Clear if self.stock[office] > 0 => {
                    if let Some(id) = self.service[office].pop_front() {
                        self.stock[office] -= 1;
                        let duration = if office == CLEAR { 240 } else { 120 };
                        self.assign(c, site(office), duration, 0, vec![id], None);
                    }
                }
                Role::Ambulance => {
                    let q = &mut self.rides[office];
                    let Some(&first) = q.front() else { continue };
                    // Leave on a full load or two minutes after the first is ready.
                    if q.len() < 4 && self.at - self.run.cases[first].times[4] < 120 {
                        continue;
                    }
                    let cases = q.drain(..q.len().min(4)).collect();
                    let out = [600, 540, 660][office];
                    self.assign(c, site(CLEAR), out, out, cases, None);
                }
                _ => {}
            }
        }
    }

    fn dispatch(&mut self) {
        if self.run.variant == Variant::NoDispatch || self.stock[HQ] < LOAD {
            return;
        }
        let Some((company, paper)) = self.desk.choose() else {
            return;
        };
        let Some(c) = self.free(HQ, Role::Truck) else {
            return;
        };
        let trip = [360, 300, 420, 240][company];
        self.stock[HQ] -= LOAD;
        self.desk.sent[company] += LOAD;
        self.assign(c, site(company), trip, trip, vec![], Some(paper));
    }

    /// Advance one interval. A vehicle frees its passengers or cargo at
    /// the turn. The crew cannot be reused until it has returned home.
    fn advance(&mut self, driving: Option<usize>) {
        for c in 0..self.run.crews.len() {
            let crew = &self.run.crews[c];
            let office = crew.office;
            let duty = crew.active.map(|i| &self.run.duties[i]);
            if driving != Some(c)
                && (crew.role != Role::Runner || self.run.variant != Variant::Detailed)
            {
                let mut pos = site(office);
                if let Some(d) = duty {
                    let (turn, end) = (d.turn.unwrap(), d.end.unwrap());
                    let fraction = if self.at <= turn {
                        (self.at - d.start) as f64 / (turn - d.start) as f64
                    } else {
                        (end - self.at) as f64 / (end - turn) as f64
                    };
                    pos = pos + (d.to - pos) * fraction;
                }
                for &id in &crew.members {
                    let p = self.run.world.person_mut(id);
                    let speed = if matches!(crew.role, Role::Bearer | Role::Runner) {
                        pos.dist(p.pos) / STEP as f64
                    } else {
                        0.
                    };
                    let watts = physique::metabolic_w(p, speed, 0., false);
                    physique::book(&mut p.physio, watts, STEP as f64);
                    p.pos = pos;
                }
            }
            self.settle(c, None);
        }
    }

    /// Same custody and release rules on either clock. A receiving
    /// platoon can take the intact manifest for the second leg.
    fn settle(&mut self, c: usize, relay: Option<&mut VecDeque<Vec<usize>>>) {
        let crew = &self.run.crews[c];
        let Some(i) = crew.active else { return };
        let d = &self.run.duties[i];
        let office = crew.office;
        let handover = if crew.role == Role::Bearer {
            d.end
        } else {
            d.turn
        };
        if handover == Some(self.at) && crew.role != Role::Aid {
            if crew.role == Role::Ambulance && !d.cases.is_empty() {
                if let Some(q) = relay {
                    q.push_back(d.cases.clone());
                    return;
                }
            }
            for &id in &d.cases {
                self.run.cases[id].times.push(self.at);
                match crew.role {
                    Role::Bearer => self.service[office].push_back(id),
                    Role::Intake => self.rides[office].push_back(id),
                    Role::Ambulance | Role::Shuttle => self.service[CLEAR].push_back(id),
                    Role::Clear => {}
                    _ => unreachable!(),
                }
            }
            if let Some(i) = d.paper {
                let paper = &mut self.run.reports[i];
                if crew.role == Role::Truck {
                    let dest = paper.reading.company;
                    self.stock[dest] += LOAD;
                    self.received[dest] += LOAD;
                } else {
                    paper.arrived = Some(self.at);
                    paper.accepted = self.desk.file(i, paper.reading);
                }
            }
        }
        if Some(self.at) == d.end {
            if let Some(target) = d.transfer_to {
                self.run.crews[c].office = target;
            }
            self.run.crews[c].active = None;
        }
    }

    fn record(&mut self) {
        let mut stages = [0; 9];
        for case in &self.run.cases {
            stages[case.times.len() - 1] += 1;
        }
        let in_transit = self.desk.sent.iter().sum::<u32>() - self.received.iter().sum::<u32>();
        let used = stages[3..].iter().sum::<usize>() + stages[7..].iter().sum::<usize>();
        assert_eq!(
            self.stock.iter().sum::<u32>() + in_transit + used as u32,
            INITIAL.iter().sum::<u32>()
        );
        let on_duty = self
            .run
            .crews
            .iter()
            .filter(|c| c.active.is_some())
            .map(|c| c.members.len())
            .sum();
        self.run.frames.push(Frame {
            at: self.at,
            stock: self.stock,
            in_transit,
            stages,
            papers: self.desk.papers(),
            on_duty,
            officer: self.run.crews[self.watch[HQ]].members[0],
        });
    }
}
