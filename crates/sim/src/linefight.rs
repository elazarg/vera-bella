//! Measures of a fight between formed bodies (docs/07 §7 N1 bands): volleys, the range of the
//! first volley, the gap between the bodies when one breaks, melee, prisoners. Recorded during the
//! run in `Stats::line` (`LineLog`, empty in runs without black-powder weapons) and computed here
//! from it after the run, so the metrics stay out of the kernel and the controllers.
use crate::stats::RunSummary;
use rb_core::{Side, Time};

/// A sample of the two bodies, once a second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    pub t: Time,
    /// Gap between the fronts, m: along the line joining the centres of the two sides' able men
    /// (not broken), from the front of one to the front of the other (`FRONT_QUANTILE`).
    pub gap_m: f64,
    /// Men of each side broken (nerve) and able (can act, not a casualty, not broken).
    pub broken: [u32; 2],
    pub able: [u32; 2],
}

/// The record of a fight between formed bodies, kept by the kernel (rb-sim `kernel::musket`).
#[derive(Clone, Debug, Default)]
pub struct LineLog {
    /// Discharges of black-powder weapons by side: time and range from the firer to his aim
    /// point, m.
    pub shots: [Vec<(Time, f64)>; 2],
    pub samples: Vec<Sample>,
    /// Bayonet thrusts made, and men wounded by them, by side.
    pub strikes: [u64; 2],
    pub strike_wounds: [u64; 2],
    /// Thrusts that landed and were stopped by what the man struck wears (docs/29 §9.4), by
    /// the striker's side.
    pub strikes_stopped: [u64; 2],
    /// Misfires by side.
    pub misfires: [u64; 2],
    /// Cavalry (docs/22), by the side that did it: men knocked over by horses, balls that struck
    /// a horse, horses killed outright by fire.
    pub ridden_down: [u64; 2],
    pub horse_hits: [u64; 2],
    pub horses_killed: [u64; 2],
    /// Men taking (+1) or leaving (-1) their place in a square, by the side of the man: time.
    pub square: [Vec<(Time, i8)>; 2],
    /// Colours taken by horsemen (an ensign of a battalion's colour party cut or ridden down,
    /// rb-sim kernel `cavalry::colour_taken`): time, the side that took it, the staff unit.
    pub colours: Vec<(Time, u8, u32)>,
}

/// A volley: shots of one side bunched in time. Shots no more than `VOLLEY_GAP_S` apart belong
/// to one bunch; a bunch is a volley if it holds at least `VOLLEY_SHARE` of the side's strength
/// and lasts no longer than `VOLLEY_MAX_S` (file firing at will is not a volley). Scenario
/// conventions (grade D): companies of a battalion firing on their own officers' words within a
/// few seconds count as one volley of the battalion.
pub const VOLLEY_GAP_S: f64 = 2.0;
pub const VOLLEY_SHARE: f64 = 0.10;
pub const VOLLEY_MAX_S: f64 = 8.0;
/// The front of a body is where its most forward `FRONT_QUANTILE` of able men stand (scenario
/// convention, grade D).
pub const FRONT_QUANTILE: f64 = 0.1;
/// A side has broken when this share of its strength is broken or has given itself up.
pub const BREAK_SHARE: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VolleyMark { pub t: Time, pub shots: usize, /** median range to the aim point, m */ pub range_m: f64 }

impl LineLog {
    /// The volleys of `side` (strength `strength`).
    pub fn volleys(&self, side: Side, strength: usize) -> Vec<VolleyMark> {
        let s = &self.shots[side.0 as usize];
        let mut out = vec![];
        let mut i = 0;
        while i < s.len() {
            let mut j = i + 1;
            while j < s.len() && s[j].0 - s[j - 1].0 <= VOLLEY_GAP_S { j += 1; }
            let n = j - i;
            if n as f64 >= VOLLEY_SHARE * strength as f64 && s[j - 1].0 - s[i].0 <= VOLLEY_MAX_S {
                let mut r: Vec<f64> = s[i..j].iter().map(|x| x.1).collect();
                r.sort_by(f64::total_cmp);
                out.push(VolleyMark { t: s[i].0, shots: n, range_m: r[r.len() / 2] });
            }
            i = j;
        }
        out
    }

    /// When `side` broke (`BREAK_SHARE` of `strength` broken or taken) and the gap then, m.
    pub fn break_at(&self, side: Side, strength: usize, taken: impl Fn(Time) -> usize) -> Option<(Time, f64)> {
        let k = side.0 as usize;
        self.samples.iter().find(|x| (x.broken[k] as usize + taken(x.t)) as f64 >= BREAK_SHARE * strength as f64).map(|x| (x.t, x.gap_m))
    }
}

/// The N1 measures of one run, with `att` the attacking side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineMeasures {
    /// Volleys of the defender before the attacker broke (all of them if he did not).
    pub volleys: usize,
    pub first_volley_m: Option<f64>,
    /// Gap when the attacker broke, m (None: he did not break).
    pub break_m: Option<f64>,
    /// A sustained melee: more than `MELEE_STRIKES` thrusts were made.
    pub melee: bool,
    /// Men wounded by the bayonet (both sides).
    pub bayonet_wounds: u64,
    /// Killed and wounded (incapacitated or with a wound) share of each side, and prisoners.
    pub kw: [f64; 2],
    pub prisoners: [f64; 2],
}

/// Thrusts by both sides that make a melee of a fight at the fringe (grade D convention).
pub const MELEE_STRIKES: u64 = 20;

pub fn measures(r: &RunSummary, att: Side) -> LineMeasures {
    let def = Side(1 - att.0);
    let l = &r.stats.line;
    let (sa, sd) = (r.sides[att.0 as usize].strength, r.sides[def.0 as usize].strength);
    let brk = l.break_at(att, sa, |_| 0);
    let vs: Vec<VolleyMark> = l.volleys(def, sd).into_iter().filter(|v| brk.is_none_or(|b| v.t <= b.0)).collect();
    let kw = |s: usize| { let x = &r.sides[s]; (x.killed + x.wounded) as f64 / x.strength.max(1) as f64 };
    let pr = |s: usize| r.sides[s].surrendered as f64 / r.sides[s].strength.max(1) as f64;
    LineMeasures {
        volleys: vs.len(),
        first_volley_m: vs.first().map(|v| v.range_m),
        break_m: brk.map(|b| b.1),
        melee: l.strikes.iter().sum::<u64>() > MELEE_STRIKES,
        bayonet_wounds: l.strike_wounds.iter().sum(),
        kw: [kw(0), kw(1)],
        prisoners: [pr(0), pr(1)],
    }
}
