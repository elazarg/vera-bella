//! Field day. A runner knows the current assignment and the local signal.
//! The referee owns the clock, tags, exchanges and scores. Only a completed
//! handover gives the next controller its assignment.
use crate::scenario::ScenarioConfig;
use crate::Sim;
use rb_core::control::{Act, Controller, Observation};
use rb_core::person::Pace;
use rb_core::{PersonId, Rng, V2};
pub use rb_data::scenario::Course;

pub const WARNING: &str = "emergency";
pub const PAINT: &str = "paint";
pub const START: f64 = 2.0;
pub const PENALTY: f64 = 3.0;
pub const EXCHANGE: f64 = 1.0;
pub const PERIOD: u64 = 90;
pub const AMBER: u64 = 40;
const REACH: f64 = 0.45;
const BOARD_M: f64 = 3.0;

/// An interpretation of the marshal's briefing, local to the participant.
/// This does not change the person's health or the actual scoring rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Briefing {
    Practice,
    Emergency,
}

#[derive(Clone, Copy, Debug)]
pub struct Station {
    pub runner: PersonId,
    pub start: V2,
    pub board: V2,
    pub line: V2,
    pub briefing: Briefing,
    pub offset: u64,
}
impl Station {
    pub fn amber(&self, t: f64) -> bool {
        ((t * 10.0).round() as u64 + self.offset) % PERIOD < AMBER
    }
}

struct Rest;
impl Controller for Rest {
    fn kind(&self) -> &'static str {
        "awaiting the card"
    }
    fn step(&mut self, _: &Observation) -> Vec<Act> {
        vec![]
    }
}

struct Runner {
    assignment: Station,
    at_board: bool,
}
impl Controller for Runner {
    fn kind(&self) -> &'static str {
        "course runner"
    }
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        if obs.me.moving_to.is_some() {
            return vec![];
        }
        let a = self.assignment;
        self.at_board |= obs.me.pos.dist_le(a.board, REACH);
        if self.at_board && a.briefing == Briefing::Emergency && a.amber(obs.t) {
            return vec![];
        }
        let to = if self.at_board { a.line } else { a.board };
        if obs.me.pos.dist_le(to, REACH) {
            return vec![];
        }
        vec![Act::Move {
            to,
            pace: Pace::Quick,
        }]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Start,
    Board,
    Resume,
    Clear,
    Colour,
    Tag,
    Exchange,
    Interrupted,
    Pass,
    Finish,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub t: f64,
    pub leg: usize,
    pub mark: Mark,
}

#[derive(Debug)]
enum Stage {
    Ready,
    ToBoard,
    AtBoard,
    ToLine,
    Scoring(f64),
    Passing(Option<f64>),
    Done,
}

pub struct Lane {
    pub stations: Vec<Station>,
    pub records: Vec<Record>,
    /// Work by the active runner between receiving the card and crossing.
    pub work_kj: f64,
    initial_kj: f64,
    leg: usize,
    stage: Stage,
}

impl Lane {
    pub fn finish(&self) -> Option<f64> {
        self.records
            .last()
            .filter(|r| r.mark == Mark::Finish)
            .map(|r| r.t)
    }
    fn note(&mut self, t: f64, mark: Mark) {
        self.records.push(Record {
            t,
            leg: self.leg,
            mark,
        });
    }

    fn start(&mut self, sim: &mut Sim) {
        let assignment = self.stations[self.leg];
        self.note(sim.w.t, Mark::Start);
        self.initial_kj = sim.w.person(assignment.runner).physio.energy_kj;
        sim.controllers[assignment.runner.0 as usize] = Box::new(Runner {
            assignment,
            at_board: false,
        });
        self.stage = Stage::ToBoard;
    }

    fn advance(&mut self, sim: &mut Sim, paint: bool) {
        let t = sim.w.t;
        let a = self.stations[self.leg];
        let p = sim.w.person(a.runner);
        let present = |id, mark| {
            let person = sim.w.person(id);
            person.can_act()
                && !sim.w.arrivals.held(id.0 as usize)
                && person.move_to.is_none()
                && person.pos.dist_le(mark, REACH)
        };
        match self.stage {
            Stage::Ready if t >= START => self.start(sim),
            Stage::ToBoard if p.move_to.is_none() && p.pos.dist_le(a.board, REACH) => {
                self.note(t, Mark::Board);
                self.stage = Stage::AtBoard;
            }
            Stage::AtBoard if p.move_to.is_some() => {
                // A decision at the beginning of this tick caused the motion.
                self.note(t - sim.w.dt, Mark::Resume);
                self.stage = Stage::ToLine;
            }
            Stage::ToLine if present(a.runner, a.line) => {
                self.work_kj += p.physio.energy_kj - self.initial_kj;
                sim.controllers[a.runner.0 as usize] = Box::new(Rest);
                let coloured = a.amber(t);
                self.note(t, if coloured { Mark::Colour } else { Mark::Clear });
                let penalty = if paint && coloured {
                    self.note(t, Mark::Tag);
                    PENALTY
                } else {
                    0.0
                };
                self.stage = Stage::Scoring(t + penalty);
                // No extra clock tick at an unmarked crossing.
                self.advance(sim, paint);
            }
            Stage::Scoring(until) if t + 1e-9 >= until && present(a.runner, a.line) => {
                if self.leg + 1 == self.stations.len() {
                    self.note(t, Mark::Finish);
                    self.stage = Stage::Done;
                } else if self.stations[self.leg + 1].runner == a.runner {
                    self.leg += 1;
                    self.start(sim);
                } else {
                    self.stage = Stage::Passing(None);
                    self.advance(sim, paint);
                }
            }
            Stage::Passing(start) => {
                let next = self.stations[self.leg + 1];
                if !present(a.runner, a.line) || !present(next.runner, next.start) {
                    if start.is_some() {
                        self.note(t, Mark::Interrupted);
                    }
                    self.stage = Stage::Passing(None);
                } else if let Some(begin) = start {
                    if t + 1e-9 >= begin + EXCHANGE {
                        self.note(t, Mark::Pass);
                        self.leg += 1;
                        self.start(sim);
                    }
                } else {
                    self.note(t, Mark::Exchange);
                    self.stage = Stage::Passing(Some(t));
                }
            }
            _ => {}
        }
    }
}

pub struct Grounds {
    pub course: Course,
    pub paint: bool,
    pub lanes: Vec<Lane>,
}
impl Grounds {
    pub fn finished(&self) -> bool {
        !self.lanes.is_empty() && self.lanes.iter().all(|l| l.finish().is_some())
    }
    pub(crate) fn step(&mut self, sim: &mut Sim) {
        for lane in &mut self.lanes {
            lane.advance(sim, self.paint);
        }
    }
}

pub(crate) fn setup(sim: &mut Sim, course: Course, cfg: &ScenarioConfig) {
    // The data reader verifies exact team sizes, positions and unconditional
    // membership. The first three people in dispatch are the litter team.
    let skip = if course == Course::Dispatch { 3 } else { 0 };
    let people = course.runners();
    let legs = if people == 1 { 4 } else { people };
    let length = course.length_m();
    let ids: Vec<_> = sim.w.persons.iter().skip(skip).map(|p| p.id).collect();
    assert_eq!(ids.len(), people * if skip == 0 { 2 } else { 1 });
    let mut lanes = Vec::new();
    for team in ids.chunks_exact(people) {
        for &id in team {
            super::care::unarm(sim, id);
            if course == Course::Pack {
                sim.w.person_mut(id).kit.carried_kg += 12.0;
            }
            sim.controllers[id.0 as usize] = Box::new(Rest);
        }
        let origin = sim.w.person(team[0]).pos;
        let mut stations = vec![];
        for leg in 0..legs {
            let runner = team[leg % people];
            let mut clock = Rng::stream(cfg.seed, &[0x434f55525345, leg as u64]);
            let (start, delta) = if people == 1 && leg % 2 == 1 {
                (origin + V2::new(0.0, length), -length)
            } else {
                (sim.w.person(runner).pos, length)
            };
            let line = start + V2::new(0.0, delta);
            let board = line - (line - start).norm() * BOARD_M;
            let briefing = if cfg.variant(WARNING) {
                Briefing::Emergency
            } else {
                Briefing::Practice
            };
            stations.push(Station {
                runner,
                start,
                board,
                line,
                briefing,
                offset: clock.below(PERIOD as usize) as u64,
            });
        }
        lanes.push(Lane {
            stations,
            records: vec![],
            work_kj: 0.0,
            initial_kj: 0.0,
            leg: 0,
            stage: Stage::Ready,
        });
    }
    sim.grounds = Some(Box::new(Grounds {
        course,
        paint: cfg.variant(PAINT),
        lanes,
    }));
}
