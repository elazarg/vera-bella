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
    pub staggered: bool,
    interrupt: f64,
    recover: f64,
    local: f64,
    report: f64,
    confirmed: f64,
    delivery: f64,
}

const GROUP: usize = 10;
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Channel {
    Private,
    Neighbours,
    Reports,
    Memory,
    Confirmed,
}
impl Channel {
    pub const ALL: [Self; 5] = [
        Self::Private,
        Self::Neighbours,
        Self::Reports,
        Self::Memory,
        Self::Confirmed,
    ];
}

#[derive(Debug, PartialEq, Default)]
pub struct Run {
    pub frames: Vec<Vec<usize>>,
    /// First group's previous participant mask, reported state, current
    /// recipients, older reported state, older report users, and new mask.
    pub slots: [u8; GROUP],
    pub sample: Vec<[i32; 6]>,
    pub person_steps: u64,
    pub interruptions: u64,
    pub receipts: u64,
    pub confirmations: u64,
    pub excess: f64,
    pub eligible_pairs: u64,
    pub joint_starts: u64,
    pub expected_starts: f64,
    pub minute_pairs: u64,
    pub minute_starts: u64,
    pub minute_expected: f64,
    pub retained: u64,
}

#[derive(Default, Copy, Clone)]
struct Message {
    state: u8,
    recipients: u16,
}

impl Message {
    // A receiver must have heard the message and know the preceding
    // neighbour also heard that same message. Never consult current state.
    fn acknowledged(self) -> u16 {
        self.recipients & ((self.recipients << 1) | (self.recipients >> (GROUP - 1)))
    }
    fn value(self) -> i32 {
        if self.recipients == 0 {
            -1
        } else {
            self.state as i32
        }
    }
}

struct Schedule {
    slot: [u8; GROUP],
    order: [u8; GROUP],
}

impl Schedule {
    fn new(rng: &mut Rng, staggered: bool) -> Self {
        let slot: [u8; GROUP] =
            std::array::from_fn(|_| if staggered { rng.below(STEP) as u8 } else { 0 });
        let mut order = std::array::from_fn(|i| i as u8);
        order.sort_unstable_by_key(|&i| slot[i as usize]);
        Self { slot, order }
    }

    fn local(&self, i: usize, before: &[u8], after: &[u8]) -> f64 {
        // A tie must not leak a decision made earlier in array order.
        let seen = |j: usize| {
            if self.slot[j] < self.slot[i] {
                after[j]
            } else {
                before[j]
            }
        };
        (seen((i + GROUP - 1) % GROUP) + seen((i + 1) % GROUP)) as f64 / 2.
    }
}

struct Battalion {
    schedules: Vec<Schedule>,
    side: usize,
    sector: usize,
    stream: u64,
    state: Vec<u8>,
    next: Vec<u8>,
    mail: Vec<[Message; 2]>,
    interrupted: usize,
}

fn mask(row: &[u8]) -> i32 {
    row.iter().enumerate().map(|(j, v)| (*v as i32) << j).sum()
}

// Probability conditional only on private state and locally available cues.
// A missing report contributes no information, regardless of its content.
fn probability(d: &Day, prior: f64, local: Option<f64>, heard: Option<u8>, ack: Option<u8>) -> f64 {
    let mut p = prior;
    if let Some(x) = local {
        p += d.local * (x - prior)
    }
    if let Some(x) = heard {
        p += d.report * (x as f64 - prior)
    }
    if let Some(x) = ack {
        p += d.confirmed * (x as f64 - prior)
    }
    p
}

impl Battalion {
    fn step(
        &mut self,
        d: &Day,
        ch: Channel,
        seed: u64,
        t: usize,
        load: f64,
        out: &mut Run,
        trace: bool,
    ) -> f64 {
        let mut rng = Rng::stream(seed, &[self.stream, t as u64]);
        // Independent retention stream keeps all other draws paired.
        let mut memory = Rng::stream(seed, &[self.stream, t as u64, 1]);
        let size = self.state.len();
        let available = size - self.interrupted;
        // Each stratum holds people at risk, starts and eligible local pairs.
        let mut minutes = [[0usize; 3]; STEP];
        let mut starts = 0;
        let mut eligible = 0;
        let company = size / d.companies;
        let mut count = 0;
        let mut pairs = 0;
        for (g, (row, next)) in self
            .state
            .chunks_exact(GROUP)
            .zip(self.next.chunks_exact_mut(GROUP))
            .enumerate()
        {
            let start = g * GROUP;
            let speaker = if start % company == 0 {
                start + company - GROUP
            } else {
                start - GROUP
            };
            let mut sent = Message {
                state: self.state[speaker + (t / STEP) % GROUP],
                recipients: 0,
            };
            let [inbox, old] = self.mail[g];
            let retained = if ch == Channel::Memory {
                let mut keep = 0;
                for i in 0..GROUP {
                    if memory.f64() < d.delivery {
                        keep |= 1 << i;
                    }
                }
                old.recipients & keep
            } else if ch == Channel::Confirmed {
                old.acknowledged()
            } else {
                0
            };
            let mut interrupted = 0;
            let mut at_risk = 0usize;
            let mut new = 0usize;
            let schedule = &self.schedules[g];
            let mut local_counts = [[0usize; 2]; STEP];
            let mut draws = [0.; GROUP];
            for (i, u) in draws.iter_mut().enumerate() {
                // Independent private decision and delivery draws. All conditions
                // consume exactly the same stream even when a channel is disabled.
                *u = rng.f64();
                let delivery = rng.f64();
                if ch >= Channel::Reports && delivery < d.delivery {
                    sent.recipients |= 1 << i;
                }
            }
            for &id in &schedule.order {
                let i = id as usize;
                let u = draws[i];
                let prior = if row[i] != 0 { 1. - d.recover } else { load };
                let local = (ch >= Channel::Neighbours).then(|| schedule.local(i, row, next));
                let p = probability(
                    d,
                    prior,
                    local,
                    (inbox.recipients & (1 << i) != 0).then_some(inbox.state),
                    (retained & (1 << i) != 0).then_some(old.state),
                );
                next[i] = (u < p) as u8;
                interrupted += next[i] as usize;
                let eligible_i = (1 - row[i]) as usize;
                let start_i = eligible_i * next[i] as usize;
                at_risk += eligible_i;
                new += start_i;
                let bucket = &mut local_counts[schedule.slot[i] as usize];
                bucket[0] += eligible_i;
                bucket[1] += start_i;
            }
            for (m, [a, s]) in minutes.iter_mut().zip(local_counts) {
                m[0] += a;
                m[1] += s;
                m[2] += a * a.saturating_sub(1);
                out.minute_starts += (s * s.saturating_sub(1)) as u64;
            }
            if trace && g == 0 {
                out.slots = schedule.slot;
                out.sample.push([
                    mask(row),
                    inbox.value(),
                    inbox.recipients as i32,
                    old.value(),
                    retained as i32,
                    mask(next),
                ]);
            }
            out.receipts += inbox.recipients.count_ones() as u64;
            out.retained += retained.count_ones() as u64;
            if ch == Channel::Confirmed {
                out.confirmations += retained.count_ones() as u64;
            }
            eligible += at_risk * at_risk.saturating_sub(1);
            starts += new;
            out.joint_starts += (new * new.saturating_sub(1)) as u64;
            self.mail[g] = [sent, inbox];
            count += interrupted;
            pairs += interrupted * (GROUP - interrupted);
        }
        std::mem::swap(&mut self.state, &mut self.next);
        // Compare the observed ordered pairs of new interruptions with
        // random pairing among those who could have started one.
        out.eligible_pairs += eligible as u64;
        if available > 1 {
            out.expected_starts += eligible as f64 * (starts * starts.saturating_sub(1)) as f64
                / (available * (available - 1)) as f64;
        }
        for [a, s, pairs] in minutes {
            out.minute_pairs += pairs as u64;
            if a > 1 {
                out.minute_expected +=
                    pairs as f64 * (s * s.saturating_sub(1)) as f64 / (a * (a - 1)) as f64;
            }
        }
        self.interrupted = count;
        out.interruptions += count as u64;
        out.person_steps += size as u64;
        // Within-group agreement minus the random-pair baseline, same battalion.
        2. * ((count * (size - count)) as f64 / (size * (size - 1)) as f64
            - pairs as f64 / (size * (GROUP - 1)) as f64)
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
                "local_pct",
                "report_pct",
                "confirmed_pct",
                "delivery_pct",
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
            staggered: false,
            companies: int("company_count", 1, 100)?,
            interrupt: int("pause_base_pct", 0, 100)? as f64 / 100.,
            recover: int("recover_pct", 0, 100)? as f64 / 100.,
            local: int("local_pct", 0, 100)? as f64 / 100.,
            report: int("report_pct", 0, 100)? as f64 / 100.,
            confirmed: int("confirmed_pct", 0, 100)? as f64 / 100.,
            delivery: int("delivery_pct", 0, 100)? as f64 / 100.,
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
        if s.local + s.report + s.confirmed > 1. {
            return Err(Error("cue weights above one".into()));
        }
        Ok(s)
    }

    pub fn run(&self, seed: u64, size: usize, ch: Channel, alternative: bool) -> Result<Run> {
        let mut split = self.split;
        if alternative {
            split[0] = self.alternative
        }
        self.simulate(seed, size, ch, split, [0, 1])
    }
    fn simulate(
        &self,
        seed: u64,
        size: usize,
        ch: Channel,
        split: [[usize; 3]; 2],
        tags: [u64; 2],
    ) -> Result<Run> {
        if size < 2 * GROUP * self.companies || size > 2000 || size % (self.companies * GROUP) != 0
        {
            return Err(Error("require 2+ complete groups of ten per company and at most 2000 persons per battalion".into()));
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
                let stream = (tags[side] << 32) | i as u64;
                let mut clock = Rng::stream(seed, &[stream, u64::MAX]);
                units.push(Battalion {
                    schedules: (0..size / GROUP)
                        .map(|_| Schedule::new(&mut clock, self.staggered))
                        .collect(),
                    side,
                    sector,
                    stream,
                    state: vec![0; size],
                    next: vec![0; size],
                    mail: vec![[Message::default(); 2]; size / GROUP],
                    interrupted: 0,
                });
            }
        }
        let mut out = Run::default();
        out.frames.push(vec![0; units.len()]);
        let mut steps = 0;
        for t in (self.start..self.end).step_by(STEP) {
            let mut active = [[0usize; 2]; 3];
            for b in &units {
                if b.sector < 3 && t >= self.open[b.sector] {
                    active[b.sector][b.side] += size - b.interrupted
                }
            }
            let mut frame = Vec::with_capacity(units.len());
            for (j, b) in units.iter_mut().enumerate() {
                if b.sector < 3 && t >= self.open[b.sector] {
                    let pair = active[b.sector];
                    let load = self.interrupt * pair[1 - b.side] as f64
                        / (pair[0] + pair[1]).max(1) as f64;
                    out.excess += b.step(self, ch, seed, t, load, &mut out, j == 0);
                    steps += 1;
                } else if j == 0 {
                    out.sample.push([0, -1, 0, -1, 0, 0]);
                }
                frame.push(b.interrupted);
            }
            out.frames.push(frame);
        }
        out.excess /= steps.max(1) as f64;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Channel::*;
    const DATA: &str = include_str!("../../../data/formation/gumbinnen-1914.toml");
    #[test]
    fn swapping_sides_preserves_each_person_stream() {
        let d = Day::parse(DATA).unwrap();
        let a = d.run(2, 80, Confirmed, false).unwrap();
        let mut rev = d.clone();
        rev.totals.reverse();
        rev.split.reverse();
        let b = rev.simulate(2, 80, Confirmed, rev.split, [1, 0]).unwrap();
        for (x, y) in a.frames.iter().zip(&b.frames) {
            let mut z = y.clone();
            z.rotate_left(rev.totals[0]);
            assert_eq!(x, &z);
        }
    }
    #[test]
    fn only_strictly_earlier_changes_are_visible() {
        let mut clock = Schedule::new(&mut Rng::stream(4, &[]), false);
        let a = [0; GROUP];
        let b = [1; GROUP];
        clock.slot[0] = 2;
        clock.slot[1] = 2;
        assert_eq!(clock.local(0, &a, &b), 0.5);
        clock.slot[9] = 3;
        assert_eq!(clock.local(0, &a, &b), 0.);
        clock.slot[1] = 0;
        clock.slot[9] = 1;
        assert_eq!(clock.local(0, &a, &b), 1.);
    }
    #[test]
    fn staggering_without_peer_observation_changes_only_timestamps() {
        let mut d = Day::parse(DATA).unwrap();
        d.local = 0.;
        let a = d.run(2, 80, Confirmed, false).unwrap();
        d.staggered = true;
        let mut b = d.run(2, 80, Confirmed, false).unwrap();
        assert_ne!(b.slots, a.slots);
        assert_eq!(a.minute_pairs, a.eligible_pairs);
        assert_eq!(a.minute_starts, a.joint_starts);
        assert_eq!(a.minute_expected, a.expected_starts);
        assert!(b.minute_starts > 0 && b.minute_starts < b.joint_starts);
        assert!(b.minute_pairs < b.eligible_pairs);
        b.minute_pairs = a.minute_pairs;
        b.minute_starts = a.minute_starts;
        b.minute_expected = a.minute_expected;
        b.slots = a.slots;
        assert_eq!(a, b);
    }
    #[test]
    fn channels_do_not_impose_a_pause() {
        let mut d = Day::parse(DATA).unwrap();
        d.local = 0.;
        d.report = 0.;
        d.confirmed = 0.;
        let a = d.run(5, 120, Private, false).unwrap();
        let b = d.run(5, 120, Confirmed, false).unwrap();
        assert!(b.confirmations > 0);
        assert_eq!(a.frames, b.frames);
        assert_eq!(a.excess, b.excess);
    }
    #[test]
    fn missing_messages_are_unknown() {
        let mut d = Day::parse(DATA).unwrap();
        d.delivery = 0.;
        let a = d.run(4, 80, Neighbours, false).unwrap();
        assert_eq!(a, d.run(4, 80, Confirmed, false).unwrap());
        assert_eq!(probability(&d, 0.32, None, None, None), 0.32);
        assert_ne!(probability(&d, 0.32, None, Some(0), None), 0.32);
    }
    #[test]
    fn delays_and_reciprocal_receipts() {
        let d = Day::parse(DATA).unwrap();
        let r = d.run(4, 80, Confirmed, false).unwrap();
        let i = (d.open[0] - d.start) / STEP;
        assert_eq!(r.sample[i][2], 0);
        assert_eq!(r.sample[i + 1][4], 0);
        for pair in r.sample.windows(2) {
            let a = pair[0];
            let b = pair[1];
            assert_eq!(a[5], b[0]);
            assert_eq!(a[1], b[3]);
            assert_eq!(b[4], a[2] & ((a[2] << 1) | (a[2] >> 9)));
        }
        assert_eq!(
            Message {
                state: 1,
                recipients: 1
            }
            .acknowledged(),
            0
        );
        assert_eq!(
            Message {
                state: 1,
                recipients: 513
            }
            .acknowledged(),
            1
        );
    }
    #[test]
    fn universal_delivery_makes_memory_and_ack_equivalent() {
        let mut d = Day::parse(DATA).unwrap();
        d.delivery = 1.;
        let mut a = d.run(4, 80, Confirmed, false).unwrap();
        assert!(a.confirmations > 0);
        assert!(a.joint_starts > 0 && a.joint_starts < a.eligible_pairs);
        a.confirmations = 0;
        assert_eq!(a, d.run(4, 80, Memory, false).unwrap());
    }
    #[test]
    fn all_start_together_means_no_excess_over_the_baseline() {
        let mut d = Day::parse(DATA).unwrap();
        d.interrupt = 2.;
        d.totals = [1, 1];
        d.split = [[1, 0, 0]; 2];
        d.end = d.open[0] + STEP;
        let a = d.run(1, 80, Private, false).unwrap();
        assert_eq!(a.eligible_pairs, 2 * 80 * 9);
        assert_eq!(a.joint_starts, a.eligible_pairs);
        assert_eq!(a.expected_starts, a.eligible_pairs as f64);
    }
    #[test]
    fn conservation_and_no_exposure() {
        let mut d = Day::parse(DATA).unwrap();
        let a = d.run(1, 80, Confirmed, true).unwrap();
        assert_eq!(a, d.run(1, 80, Confirmed, true).unwrap());
        assert_eq!(a.frames.len(), 157);
        for f in a.frames {
            assert_eq!(f.len(), 191);
            assert!(f.iter().all(|x| *x <= 80));
            assert_eq!(f[83..105], [0; 22]);
        }
        d.alternative = [0; 3];
        assert_eq!(d.run(2, 80, Confirmed, true).unwrap().interruptions, 0);
        assert!(d.run(2, 81, Private, true).is_err());
        assert!(Day::parse(&DATA.replace("105", "104")).is_err());
    }
}
