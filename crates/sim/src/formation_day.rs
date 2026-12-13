//! Participation at formation scale. Each person has a persistent binary state.
//! Sectors reduce interactions to two totals at the beginning of each interval.
use rb_core::rng::Rng;
use rb_data::{read, Error, Result};

pub const STEP: usize = 5;

#[derive(Clone)]
pub struct Day {
    pub totals: [usize; 2],
    pub split: [[usize; 3]; 2],
    pub alternative: [usize; 3],
    pub open: [usize; 3],
    pub start: usize,
    pub end: usize,
    pub companies: usize,
    interrupt: f64,
    recover: f64,
    common: f64,
}

#[derive(Debug, PartialEq)]
pub struct Run {
    /// Number interrupted in each battalion at each time. Negative while
    /// the entire battalion pauses. Paused groups always have interruptions.
    pub frames: Vec<Vec<i32>>,
    pub first: [Option<usize>; 2],
    pub peak: [usize; 2],
    pub minutes: [usize; 2],
    pub person_steps: u64,
}

struct Battalion {
    side: usize,
    sector: usize,
    stream: u64,
    people: Vec<u8>,
    interrupted: usize,
    paused: bool,
}

impl Battalion {
    fn step(&mut self, day: &Day, seed: u64, t: usize, common: bool, p: f64) {
        // Key by stable identity and time. A condition change never shifts
        // the underlying stream. All members draw even when the group rests.
        let mut rng = Rng::stream(seed, &[self.stream, t as u64]);
        let width = self.people.len() / day.companies;
        let mut count = 0;
        for company in self.people.chunks_exact_mut(width) {
            let shared = rng.f64() < day.common && common;
            let draw = rng.f64();
            for interrupted in company {
                let u = rng.f64();
                *interrupted = if *interrupted != 0 {
                    (u >= day.recover) as u8
                } else {
                    (!self.paused && (if shared { draw } else { u }) < p) as u8
                };
                count += *interrupted as usize;
            }
        }
        self.interrupted = count;
        self.paused = if self.paused {
            6 * count > self.people.len()
        } else {
            3 * count >= self.people.len()
        };
    }
}

impl Day {
    pub fn parse(text: &str) -> Result<Self> {
        let t = rb_data::toml::parse(text).map_err(|e| Error(e.to_string()))?;
        read::only(
            &t,
            &[
                "german",
                "russian",
                "german_split",
                "russian_split",
                "alternative_german",
                "open",
                "start",
                "end",
                "company_count",
                "pause_base_pct",
                "recover_pct",
                "shared_pct",
            ],
            "day",
        )?;
        let int = |key, lo, hi| {
            let v = read::int(&t, key, "day")?;
            if v < lo || v > hi {
                return Err(Error(format!("invalid {key}")));
            }
            Ok(v as usize)
        };
        let triple = |key| {
            let values = read::array(&t, key, "day")?;
            if values.len() != 3 {
                return Err(Error(format!("expected three entries for {key}")));
            }
            let mut a = [0; 3];
            for (n, v) in a.iter_mut().zip(values) {
                *n = v
                    .u64()
                    .filter(|x| *x <= 1440)
                    .ok_or_else(|| Error(format!("invalid {key}")))? as usize;
            }
            Ok(a)
        };
        let s = Self {
            totals: [int("german", 1, 500)?, int("russian", 1, 500)?],
            split: [triple("german_split")?, triple("russian_split")?],
            alternative: triple("alternative_german")?,
            start: int("start", 0, 1439)?,
            end: int("end", 1, 1440)?,
            open: triple("open")?,
            companies: int("company_count", 1, 100)?,
            interrupt: int("pause_base_pct", 0, 100)? as f64 / 100.,
            recover: int("recover_pct", 0, 100)? as f64 / 100.,
            common: int("shared_pct", 0, 100)? as f64 / 100.,
        };
        if s.start >= s.end
            || (s.end - s.start) % STEP != 0
            || s.open
                .iter()
                .any(|&a| a < s.start || a >= s.end || (a - s.start) % STEP != 0)
        {
            return Err(Error("invalid time grid".into()));
        }
        if (0..2).any(|i| s.split[i].iter().sum::<usize>() != s.totals[i])
            || s.alternative.iter().sum::<usize>() > s.totals[0]
        {
            return Err(Error("sector counts do not match the roster".into()));
        }
        Ok(s)
    }

    pub fn run(&self, seed: u64, size: usize, common: bool, alternative: bool) -> Result<Run> {
        let mut split = self.split;
        if alternative {
            split[0] = self.alternative
        }
        self.simulate(seed, size, common, split, [0, 1])
    }

    fn simulate(
        &self,
        seed: u64,
        size: usize,
        common: bool,
        split: [[usize; 3]; 2],
        tags: [u64; 2],
    ) -> Result<Run> {
        if !(1..=2000).contains(&size) || size % self.companies != 0 {
            return Err(Error(
                "require equal whole companies, up to 2000 persons per battalion".into(),
            ));
        }
        let mut units = vec![];
        for side in 0..2 {
            for i in 0..self.totals[side] {
                let mut end = 0;
                let sector = split[side]
                    .iter()
                    .position(|n| {
                        end += n;
                        i < end
                    })
                    .unwrap_or(3);
                units.push(Battalion {
                    side,
                    sector,
                    stream: (tags[side] << 32) | i as u64,
                    people: vec![0; size],
                    interrupted: 0,
                    paused: false,
                });
            }
        }
        let mut out = Run {
            frames: vec![],
            first: [None; 2],
            peak: [0; 2],
            minutes: [0; 2],
            person_steps: 0,
        };
        for t in (self.start..=self.end).step_by(STEP) {
            let mut active = [[0usize; 2]; 3];
            let mut paused = [0; 2];
            let mut frame = Vec::with_capacity(units.len());
            for b in &units {
                if b.paused {
                    paused[b.side] += 1
                } else if b.sector < 3 && t >= self.open[b.sector] {
                    active[b.sector][b.side] += size - b.interrupted
                }
                frame.push(if b.paused {
                    -(b.interrupted as i32)
                } else {
                    b.interrupted as i32
                });
            }
            out.frames.push(frame);
            for s in 0..2 {
                if paused[s] > 0 {
                    out.first[s].get_or_insert(t);
                }
                out.peak[s] = out.peak[s].max(paused[s]);
                if t < self.end {
                    out.minutes[s] += STEP * paused[s]
                }
            }
            if t == self.end {
                break;
            }
            for b in &mut units {
                if b.sector == 3 || t < self.open[b.sector] {
                    continue;
                }
                let pair = active[b.sector];
                let p =
                    self.interrupt * pair[1 - b.side] as f64 / (pair[0] + pair[1]).max(1) as f64;
                b.step(self, seed, t, common, p);
                out.person_steps += size as u64;
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DATA: &str = include_str!("../../../data/formation/gumbinnen-1914.toml");
    #[test]
    fn swapped_sides_share_the_same_trajectory() {
        let day = Day::parse(DATA).unwrap();
        let a = day.run(15, 40, true, false).unwrap();
        let mut rev = day.clone();
        rev.totals.reverse();
        rev.split.reverse();
        let b = rev.simulate(15, 40, true, rev.split, [1, 0]).unwrap();
        for (x, y) in a.frames.iter().zip(&b.frames) {
            let mut z = y.clone();
            z.rotate_left(rev.totals[0]);
            assert_eq!(x, &z);
        }
        assert_eq!(a.minutes, [b.minutes[1], b.minutes[0]]);
    }
    #[test]
    fn conservation_and_clocks() {
        let d = Day::parse(DATA).unwrap();
        let a = d.run(3, 60, true, true).unwrap();
        assert_eq!(a, d.run(3, 60, true, true).unwrap());
        assert_eq!(a.frames.len(), 157);
        for (k, f) in a.frames.iter().enumerate() {
            assert_eq!(f.len(), 191);
            assert!(f.iter().all(|n| n.abs() <= 60));
            assert!(f[83..105].iter().all(|n| *n == 0));
            if d.start + k * STEP <= d.open[0] {
                assert!(f.iter().all(|n| *n == 0));
            }
        }
    }
    #[test]
    fn reference_draws_match_when_sharing_disabled() {
        let mut d = Day::parse(DATA).unwrap();
        d.common = 0.;
        assert_eq!(
            d.run(8, 40, true, false).unwrap(),
            d.run(8, 40, false, false).unwrap()
        );
    }
    #[test]
    fn no_other_group_no_interruptions() {
        let mut d = Day::parse(DATA).unwrap();
        d.alternative = [0; 3];
        assert!(d
            .run(2, 40, true, true)
            .unwrap()
            .frames
            .iter()
            .flatten()
            .all(|&x| x == 0));
        assert!(d.run(2, 41, true, true).is_err());
        assert!(Day::parse(&DATA.replace("105", "104")).is_err());
    }
}
