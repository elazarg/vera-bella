//! Cheap wall-clock timers per kernel pipeline stage (`rb run --profile`). Off by default:
//! when `Sim::prof` is `None` the kernel takes no timestamps. Timing never feeds back into
//! the simulation (P7).
use std::time::Instant;

/// Kernel stages in step order (crates/sim/src/kernel.rs `Sim::step`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Fidelity, Comms, Runners, Perceive, Integrate,
    /// Nested inside the integration phase. The report gives this work its own row.
    PlatformSenses,
    /// Building SelfView and BilletView for each deciding person.
    Views,
    /// Controller (doctrine) steps.
    Controllers,
    /// Arbitration of acts, excluding the ballistics of shots.
    Apply,
    /// Ballistics of shots and grenades (inside Apply and Detonations).
    Ballistics,
    Busy, Movement, Detonations, Smoke, Treatment, Physiology, Succession, Element,
    /// End-condition checks in the run loop.
    Outcome,
}
pub const STAGES: [Stage; 19] = [Stage::Fidelity, Stage::Comms, Stage::Runners, Stage::Perceive, Stage::Integrate, Stage::PlatformSenses, Stage::Views, Stage::Controllers, Stage::Apply,
    Stage::Ballistics, Stage::Busy, Stage::Movement, Stage::Detonations, Stage::Smoke, Stage::Treatment, Stage::Physiology, Stage::Succession, Stage::Element, Stage::Outcome];

#[derive(Clone, Debug, Default)]
pub struct Profile {
    pub secs: [f64; STAGES.len()],
    pub calls: [u64; STAGES.len()],
    pub ticks: u64,
    /// Person-ticks (sum over ticks of the number of persons), for per-man costs.
    pub person_ticks: u64,
    /// Controller steps taken, by echelon index of the deciding person's unit (0 team/squad … ).
    pub decisions: u64,
    /// Person perception steps taken (per-person rates: a man due at a perception step).
    pub perceived: u64,
    /// Shot reports audible to listeners, and how many remained background.
    pub heard: u64,
    pub background: u64,
    pub unplaced: u64,
    /// New commitments, in visual, sound, message, task order.
    pub focus: [u64; 4],
    /// Person perception steps by engagement state (contact, alert, quiet) and by wake.
    pub by_state: [u64; 4],
}

impl Profile {
    #[inline]
    pub fn add(&mut self, s: Stage, since: Instant) { let i = s as usize; self.secs[i] += since.elapsed().as_secs_f64(); self.calls[i] += 1; }

    pub fn total(&self) -> f64 {
        self.secs.iter().sum::<f64>() - self.secs[Stage::Ballistics as usize] - self.secs[Stage::PlatformSenses as usize]
    }

    /// Table: seconds, share of the step, and microseconds per man-second of simulated time.
    pub fn report(&self, sim_s: f64, persons: usize) -> String {
        let tot = self.total().max(1e-12);
        let man_s = sim_s * self.person_ticks as f64 / self.ticks.max(1) as f64;
        let mut s = format!("== stage profile: {} ticks, {:.0} s simulated, {} persons, {} perceptions ({:.2} s mean interval), {} decisions; kernel {:.3} s ({:.0}x real time)\n",
            self.ticks, sim_s, persons, self.perceived, man_s / (self.perceived.max(1) as f64), self.decisions, tot, sim_s / tot);
        if self.heard != 0 {
            s += &format!("  audible shot reports {}  background {} ({:.1}%)  individual {}\n",
                self.heard, self.background, 100.0*self.background as f64/self.heard as f64, self.heard-self.background-self.unplaced);
        }
        if self.focus != [0; 4] || self.unplaced > 0 {
            let [visual, sound, message, task] = self.focus;
            s += &format!("  shared attention    visual {visual}  sound {sound}  message {message}  task {task}  unplaced {0}\n", self.unplaced);
        }
        let bs = self.by_state; let tot_s = bs.iter().sum::<u64>().max(1) as f64;
        s += &format!("  man-steps by state (share of person perception slots): contact {:.0}%, alert {:.0}%, quiet {:.0}%, inactive {:.0}%\n",
            100.0 * bs[0] as f64 / tot_s, 100.0 * bs[1] as f64 / tot_s, 100.0 * bs[2] as f64 / tot_s, 100.0 * bs[3] as f64 / tot_s);
        s += "  stage            wall s   share   wall us/man-s     calls\n";
        for st in STAGES {
            let i = st as usize;
            if self.calls[i] == 0 { continue }
            let note = if st == Stage::Ballistics { " (inside apply/detonations)" } else { "" };
            let secs = if st == Stage::Integrate { self.secs[i] - self.secs[Stage::PlatformSenses as usize] } else { self.secs[i] };
            s += &format!("  {:<14} {:8.3}  {:5.1}%  {:14.2}  {:8}{}\n", format!("{st:?}"), secs, 100.0 * secs / tot, 1e6 * secs / man_s.max(1e-9), self.calls[i], note);
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vehicle_time_and_person_time_have_distinct_denominators() {
        let mut p = Profile { ticks: 2, person_ticks: 30, ..Profile::default() };
        for (stage, seconds) in [(Stage::Integrate, 3.0), (Stage::PlatformSenses, 2.0)] {
            p.secs[stage as usize] = seconds;
            p.calls[stage as usize] = 1;
        }
        assert_eq!(p.total(), 3.0);
        // Ten people on tick one and twenty on tick two, one second per tick.
        let report = p.report(2.0, 20);
        let row = |name: &str| {
            report.lines().find(|s| s.trim_start().starts_with(name)).unwrap().split_whitespace().collect::<Vec<_>>()
        };
        assert_eq!(row("Integrate"), ["Integrate", "1.000", "33.3%", "33333.33", "1"]);
        assert_eq!(row("PlatformSenses"), ["PlatformSenses", "2.000", "66.7%", "66666.67", "1"]);
    }
}
