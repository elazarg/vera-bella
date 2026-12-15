//! One unarmed transport in a practice exercise. The base is represented by
//! time, not a second terrain. The track contains only local movement.
use rb_core::{PersonId, Rng, V2};
use rb_data::scenario::AirliftDef;

const LOCAL_S: f64 = 12.0;
const CLOSE_S: f64 = 2.0;
const OPEN_S: f64 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Requested,
    Delayed,
    Cancelled,
    Dispatched,
    Approach,
    Landed,
    Loading,
    Boarded,
    Departing,
    Outbound,
    Delivered,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub t: f64,
    pub y: f64,
    pub altitude: f64,
    pub pitch: f64,
}

#[derive(Debug, Clone)]
pub struct Flight {
    pub patient: PersonId,
    pub pad: V2,
    pub events: Vec<(f64, Phase)>,
    pub track: Vec<Pose>,
    pub available_again_s: Option<f64>,
    def: AirliftDef,
    exit_y: f64,
    dispatch_draw: f64,
    loading_ready_s: Option<f64>,
}

impl Flight {
    pub(crate) fn new(def: AirliftDef, seed: u64, patient: PersonId, post: V2, depth: f64) -> Self {
        Self {
            patient,
            def,
            pad: post - V2::new(3.6, 0.0),
            exit_y: depth + 8.0,
            dispatch_draw: Rng::stream(seed, &[0x4149524C494654, patient.0 as u64]).f64(),
            events: Vec::new(),
            track: Vec::new(),
            available_again_s: None,
            loading_ready_s: None,
        }
    }

    pub fn phase(&self) -> Option<Phase> {
        self.events.last().map(|e| e.1)
    }

    pub fn load_s(&self) -> f64 {
        self.def.load_s
    }

    pub fn aboard(&self) -> bool {
        matches!(
            self.phase(),
            Some(Phase::Boarded | Phase::Departing | Phase::Outbound)
        )
    }

    /// Record only transitions that actually happened. A run can end mid-leg.
    /// Return true exactly once, on the tick custody passes to the aircraft.
    pub(crate) fn step(&mut self, t: f64, ready: bool) -> bool {
        use Phase::*;
        let due = |time: f64| t + 1e-9 >= time;
        let mut board = false;
        let before = self.events.len();
        // A request and its dispatch decision share a tick. The remaining
        // transitions have positive durations or require a ground handoff.
        loop {
            let since = self.events.last().map_or(0.0, |e| e.0);
            let next = match self.phase() {
                None if due(self.def.request_s) => Requested,
                Some(Requested) if self.dispatch_draw < self.def.cancel_probability => Cancelled,
                Some(Requested)
                    if self.dispatch_draw
                        < self.def.cancel_probability + self.def.delay_probability =>
                {
                    Delayed
                }
                Some(Requested) => Dispatched,
                Some(Delayed) if due(since + self.def.delay_s) => Dispatched,
                Some(Dispatched) if due(since + self.def.travel_s) => Approach,
                Some(Approach) if due(since + LOCAL_S) => Landed,
                Some(Landed) if ready => {
                    // Open the door and wait for the team to clear the handles.
                    let start = *self.loading_ready_s.get_or_insert(t + OPEN_S);
                    if !due(start) {
                        break;
                    }
                    Loading
                }
                Some(Landed) => {
                    self.loading_ready_s = None;
                    break;
                }
                Some(Loading) if !ready => {
                    self.loading_ready_s = None;
                    Landed
                }
                Some(Loading) if due(since + self.def.load_s) => {
                    board = true;
                    Boarded
                }
                Some(Boarded) if due(since + CLOSE_S) => Departing,
                Some(Departing) if due(since + LOCAL_S) => Outbound,
                Some(Outbound) if due(since + self.def.travel_s) => {
                    self.available_again_s = Some(t + self.def.turnaround_s);
                    Delivered
                }
                _ => break,
            };
            self.events.push((t, next));
        }
        // Save a key at each transition and at most every half second while
        // moving. A replay can interpolate without knowing the flight law.
        let changed = self.events.len() != before;
        let sample_due = self.track.last().is_none_or(|p| due(p.t + 0.5));
        if changed || (sample_due && matches!(self.phase(), Some(Approach | Departing))) {
            if let Some(pose) = self.pose(t) {
                self.track.push(pose);
            }
        }
        board
    }

    /// Authored smooth approach and climb over a level field, facing north.
    /// The horizontal velocity and vertical velocity vanish at touchdown.
    pub fn pose(&self, t: f64) -> Option<Pose> {
        use Phase::*;
        let &(since, phase) = self.events.last()?;
        let u = ((t - since) / LOCAL_S).clamp(0.0, 1.0);
        let (v, edge, tilt) = match phase {
            Approach => (1.0 - u, -8.0, 0.07),
            Landed | Loading | Boarded => (0.0, self.pad.y, 0.0),
            Departing => (u, self.exit_y, -0.09),
            Outbound if t == since => (1.0, self.exit_y, 0.0),
            _ => return None,
        };
        let y = self.pad.y + (edge - self.pad.y) * v.powi(3);
        let altitude = 12.0 * v * v * (3.0 - 2.0 * v);
        Some(Pose {
            t,
            y,
            altitude,
            pitch: tilt * (v * std::f64::consts::PI).sin(),
        })
    }
}
