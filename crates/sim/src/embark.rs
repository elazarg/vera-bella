//! Event-based passenger transfer. All times are seconds from the first launch.
//! Full queue at time zero. Each returning boat takes one shared transfer slot.
use rb_core::rng::Rng;
use rb_data::{read, Error, Result};
use std::{cmp::Reverse, collections::BinaryHeap};

#[derive(Clone)]
pub struct Shift {
    boats: u64,
    seats: u64,
    limit: u64,
    people: u64,
    end: u64,
    ready: [u64; 2],
    board: [u64; 2],
    leg: [u64; 2],
    handoff: [u64; 2],
    offshore: [u64; 2],
}
#[derive(Debug, PartialEq)]
pub struct Trip {
    pub boat: u64,
    pub launch: u64,
    pub beach: u64,
    pub boarded: Vec<u64>,
    pub alongside: u64,
    pub start: u64,
    pub handoff: u64,
}
#[derive(Debug, PartialEq)]
pub struct Ledger {
    pub end: u64,
    pub people: u64,
    pub trips: Vec<Trip>,
    /// Departure, offshore delivery, return.
    pub offshore: Vec<[u64; 3]>,
    /// At cutoff: on shore, aboard work boats, on lifeboat, transferred offshore.
    pub counts: [u64; 4],
    pub shore_person_s: u64,
    pub berth_boat_s: u64,
}
fn sample(r: &mut Rng, [a, b]: [u64; 2]) -> u64 {
    a + r.below((1 + b - a) as usize) as u64
}

impl Shift {
    pub fn parse(text: &str) -> Result<Self> {
        let t = rb_data::toml::parse(text).map_err(|e| Error(e.to_string()))?;
        read::only(
            &t,
            &[
                "boats",
                "seats",
                "people",
                "transfer_limit",
                "duration_s",
                "ready_s",
                "board_s",
                "leg_s",
                "handoff_s",
                "offshore_s",
            ],
            "embark",
        )?;
        let positive = |k| {
            let n = read::int(&t, k, "embark")?;
            if !(1..=86400).contains(&n) {
                return Err(Error(format!("invalid {k}")));
            }
            Ok(n as u64)
        };
        let range = |k, min| {
            let row = read::array(&t, k, "embark")?;
            if row.len() == 2 {
                if let (Some(a), Some(b)) = (row[0].u64(), row[1].u64()) {
                    if min <= a && a <= b && b <= 86400 {
                        return Ok([a, b]);
                    }
                }
            }
            Err(Error(format!("invalid range for {k}")))
        };
        let s = Self {
            boats: positive("boats")?,
            seats: positive("seats")?,
            limit: positive("transfer_limit")?,
            people: positive("people")?,
            end: positive("duration_s")?,
            ready: range("ready_s", 0)?,
            board: range("board_s", 1)?,
            leg: range("leg_s", 1)?,
            handoff: range("handoff_s", 1)?,
            offshore: range("offshore_s", 2)?,
        };
        if s.limit % s.seats != 0 || s.people % s.seats != 0 || s.boats > s.people / s.seats {
            return Err(Error(
                "use whole work-boat loads and at least one load per boat".into(),
            ));
        }
        Ok(s)
    }

    fn trip(
        &self,
        seed: u64,
        boat: u64,
        number: u64,
        launch: u64,
        shared: bool,
        wait_all: bool,
    ) -> Trip {
        // The same number of draws in every variant, keyed to the same boat and trip.
        let mut r = Rng::stream(seed, &[0, boat, number]);
        let beach = launch + sample(&mut r, self.leg);
        let mut ready: Vec<_> = (0..self.seats)
            .map(|_| beach + sample(&mut r, self.ready))
            .collect();
        if shared {
            let common = ready[0];
            ready.fill(common)
        }
        let mut now = if wait_all {
            *ready.iter().max().unwrap()
        } else {
            beach
        };
        let boarded = ready
            .into_iter()
            .map(|t| {
                now = now.max(t) + sample(&mut r, self.board);
                now
            })
            .collect();
        let alongside = now + sample(&mut r, self.leg);
        Trip {
            boat,
            launch,
            beach,
            boarded,
            alongside,
            start: 0,
            handoff: sample(&mut r, self.handoff),
        }
    }

    pub fn simulate(&self, seed: u64, shared: bool, wait_all: bool) -> Ledger {
        let mut out = Ledger {
            end: self.end,
            people: self.people,
            trips: vec![],
            offshore: vec![],
            counts: [self.people, 0, 0, 0],
            shore_person_s: self.end * self.people,
            berth_boat_s: 0,
        };
        let mut queue = BinaryHeap::new();
        let mut trips = Vec::new();
        for boat in 0..self.boats {
            let tr = self.trip(seed, boat, 0, 0, shared, wait_all);
            queue.push(Reverse((tr.alongside, boat, 0, trips.len())));
            trips.push(tr);
        }
        // The heap owns arrival order. A busy lifeboat reserves its next slot
        // for the first arrival, with boat index breaking exact ties.
        let mut free = 0;
        let mut loads = 0;
        while let Some(Reverse((at, boat, number, index))) = queue.pop() {
            let trip = &mut trips[index];
            trip.start = free.max(at);
            trip.handoff += trip.start;
            free = trip.handoff;
            loads += 1;
            if free <= self.end {
                out.counts[2] += self.seats;
                if loads * self.seats == self.limit
                    || (out.counts[2] + out.counts[3] == self.people)
                {
                    let mut rng = Rng::stream(seed, &[1, out.offshore.len() as u64]);
                    let duration = sample(&mut rng, self.offshore);
                    let delivered = free + duration / 2;
                    out.offshore.push([free, delivered, free + duration]);
                    if delivered <= self.end {
                        out.counts[3] += out.counts[2];
                        out.counts[2] = 0;
                    }
                    free += duration;
                    loads = 0;
                }
            }
            let next = trip.handoff;
            if (trips.len() as u64) < self.people / self.seats && next < self.end {
                let tr = self.trip(seed, boat, number + 1, next, shared, wait_all);
                queue.push(Reverse((tr.alongside, boat, number + 1, trips.len())));
                trips.push(tr);
            }
        }
        for tr in &trips {
            out.berth_boat_s += tr.start.min(self.end) - tr.alongside.min(self.end);
            for &t in &tr.boarded {
                if t <= self.end {
                    out.counts[0] -= 1;
                    out.shore_person_s -= self.end - t;
                }
            }
        }
        out.counts[1] = self.people - out.counts[0] - out.counts[2] - out.counts[3];
        out.trips = trips;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Shift {
        Shift {
            boats: 2,
            seats: 2,
            limit: 4,
            people: 8,
            end: 50,
            ready: [0, 0],
            board: [1, 1],
            leg: [2, 2],
            handoff: [2, 2],
            offshore: [10, 10],
        }
    }
    #[test]
    fn simultaneous_returns_and_partial_followup() {
        let mut s = fixture();
        let r = s.simulate(1, false, false);
        assert_eq!(r.offshore, vec![[10, 15, 20], [24, 29, 34]]);
        assert_eq!(r.counts, [0, 0, 0, 8]);
        assert_eq!(r.trips[2].start, 20);
        for (t, c) in [
            (3, [6, 2, 0, 0]),
            (8, [4, 2, 2, 0]),
            (14, [0, 4, 4, 0]),
            (15, [0, 4, 0, 4]),
        ] {
            s.end = t;
            assert_eq!(s.simulate(1, false, false).counts, c);
        }
    }
    #[test]
    fn shared_delays_make_the_two_release_rules_equivalent() {
        let s = Shift::parse(include_str!("../../../data/support/malo-1940.toml")).unwrap();
        for seed in 1..=4 {
            assert_eq!(s.simulate(seed, true, false), s.simulate(seed, true, true));
            let r = s.simulate(seed, false, true);
            assert_eq!(r.counts.iter().sum::<u64>(), r.people);
            assert!(r
                .trips
                .iter()
                .all(|t| t.boarded.windows(2).all(|w| w[0] < w[1])));
        }
    }
    #[test]
    fn rejects_inconsistent_loads() {
        let text = include_str!("../../../data/support/malo-1940.toml");
        assert!(Shift::parse(&text.replace("seats = 8", "seats = 7")).is_err());
    }
}
