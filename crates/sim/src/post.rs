//! One-way pigeon post from prepared film to a household. Whole minutes
//! since midnight on the first day. All service times are exercise inputs.
//! Source, assumptions and paired comparison in docs/research/post.
use rb_core::Rng;

pub const DAY: u32 = 1440;
pub const WAVES: usize = 4;
pub const FLOCK: [usize; WAVES] = [15, 15, 15, 16];
pub const DEADLINES: [u32; 3] = [DAY + 840, 2 * DAY + 840, 3 * DAY + 840];
pub const END: u32 = 3 * DAY + 1080;
const POST: u64 = 0x504f5354;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Conditions {
    Ordinary,
    Squalls,
    Winter,
}
pub const CONDITIONS: [Conditions; 3] = [
    Conditions::Ordinary,
    Conditions::Squalls,
    Conditions::Winter,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Allocation {
    Even,
    Favor(usize),
}
pub const CHOICES: [Allocation; 4] = [
    Allocation::Even,
    Allocation::Favor(0),
    Allocation::Favor(1),
    Allocation::Favor(2),
];

/// The odd bird on the last morning carries the last bundle when spreading evenly.
pub fn copies(day: usize, choice: Allocation) -> [usize; 3] {
    match choice {
        Allocation::Even => [5, 5, FLOCK[day] - 10],
        Allocation::Favor(i) => {
            let mut counts = [3; 3];
            counts[i] = FLOCK[day] - 6;
            counts
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub bird: usize,
    pub release: u32,
    pub arrival: Option<u32>,
    pub bundle: usize,
    pub logged: Option<u32>,
}

/// A duplicate still needs the keeper. Only the first copy goes to transcription.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Delivery {
    pub bird: usize,
    pub logged: u32,
    pub desk_start: u32,
    pub copied: u32,
    pub left: u32,
    pub delivered: u32,
}

pub struct Ledger {
    pub flights: Vec<Flight>,
    pub first: [Option<Delivery>; 3],
}

impl Ledger {
    pub fn on_time(&self) -> usize {
        self.first
            .iter()
            .zip(DEADLINES)
            .filter(|(d, deadline)| d.is_some_and(|d| d.delivered <= *deadline))
            .count()
    }

    /// Tomorrow's bulletin can only mention what the keeper logged by 18:00.
    pub fn confirmed(&self, day: usize) -> [bool; 3] {
        self.first
            .map(|d| day != 0 && d.is_some_and(|v| v.logged <= (day as u32 - 1) * DAY + 1080))
    }
}

#[derive(Clone)]
struct Bird {
    id: usize,
    release: u32,
    arrival: Option<u32>,
    slot: usize,
}

/// Draw the flock before assigning mail. Changing the manifest spends no draws.
pub struct Shift {
    waves: [Vec<Bird>; WAVES],
}

impl Shift {
    pub fn new(seed: u64, conditions: Conditions) -> Self {
        let mut next_id = 0;
        let waves = std::array::from_fn(|day| {
            let mut rng = Rng::stream(seed, &[POST, day as u64]);
            let rate = match conditions {
                Conditions::Ordinary => 0.20,
                Conditions::Squalls => {
                    if rng.chance(0.5) {
                        0.0
                    } else {
                        0.40
                    }
                }
                Conditions::Winter => 0.05,
            };
            // Assign slots by an independent permutation so no packet is always first.
            let mut slots: Vec<_> = (0..FLOCK[day]).collect();
            let mut order = Rng::stream(seed, &[POST, day as u64, 0]);
            for i in (1..slots.len()).rev() {
                slots.swap(i, order.below(i + 1));
            }
            slots
                .into_iter()
                .enumerate()
                .map(|(i, slot)| {
                    next_id += 1;
                    let mut r = Rng::stream(seed, &[POST, day as u64, 1 + i as u64]);
                    let release = day as u32 * DAY + 480 + 2 * i as u32;
                    let arrival = r.chance(rate).then(|| {
                        release + 120 + r.below(181) as u32 + if r.chance(0.25) { DAY } else { 0 }
                    });
                    Bird {
                        id: next_id,
                        release,
                        arrival,
                        slot,
                    }
                })
                .collect()
        });
        Self { waves }
    }

    /// Only the previous evening's acknowledgments reach the dispatch clerk.
    pub fn play(&self, mut policy: impl FnMut(usize, [bool; 3]) -> Allocation) -> Ledger {
        let mut ledger = Ledger {
            flights: Vec::with_capacity(FLOCK.iter().sum()),
            first: [None; 3],
        };
        for (day, wave) in self.waves.iter().enumerate() {
            let [a, b, _] = copies(day, policy(day, ledger.confirmed(day)));
            for bird in wave {
                let bundle = if bird.slot < a {
                    0
                } else if bird.slot < a + b {
                    1
                } else {
                    2
                };
                ledger.flights.push(Flight {
                    bird: bird.id,
                    release: bird.release,
                    arrival: bird.arrival,
                    bundle,
                    logged: None,
                });
            }
            ledger.first = receive(&mut ledger.flights);
        }
        ledger
    }
}

/// FIFO at each handoff. Each queue has one server with a fixed service
/// time, so sorting arrivals once suffices. Preserve work after the cutoff.
fn receive(flights: &mut [Flight]) -> [Option<Delivery>; 3] {
    let mut arrivals: Vec<_> = flights
        .iter_mut()
        .filter_map(|f| Some((f.arrival?, f)))
        .collect();
    arrivals.sort_unstable_by_key(|(arrival, f)| (*arrival, f.bird));
    let (mut keeper, mut desk, mut courier) = (0, 0, 0);
    let mut first = [None; 3];
    for (arrival, flight) in arrivals {
        keeper = keeper.max(arrival) + 6;
        flight.logged = Some(keeper);
        if first[flight.bundle].is_some() {
            continue;
        }
        let desk_start = desk.max(keeper);
        desk = desk_start + 45;
        let left = courier.max(desk);
        courier = left + 60;
        first[flight.bundle] = Some(Delivery {
            bird: flight.bird,
            logged: keeper,
            desk_start,
            copied: desk,
            left,
            delivered: left + 30,
        });
    }
    first
}

pub fn earliest(day: usize, confirmed: [bool; 3]) -> Allocation {
    let now = day as u32 * DAY + 480;
    (0..3)
        .find(|&i| DEADLINES[i] >= now && !confirmed[i])
        .map_or(Allocation::Even, Allocation::Favor)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flight(bird: usize, bundle: usize, arrival: u32) -> Flight {
        Flight {
            bird,
            release: 0,
            arrival: Some(arrival),
            bundle,
            logged: None,
        }
    }

    #[test]
    fn a_duplicate_queues_at_the_loft_without_taking_a_second_courier() {
        let mut flights = [
            flight(2, 0, 100),
            flight(1, 0, 100),
            flight(3, 1, 101),
            flight(4, 2, 102),
        ];
        let [Some(a), Some(b), Some(c)] = receive(&mut flights) else {
            panic!()
        };
        assert_eq!(flights.map(|f| f.logged.unwrap()), [112, 106, 118, 124]);
        assert_eq!((a.bird, a.copied, a.delivered), (1, 151, 181));
        assert_eq!((b.desk_start, b.left, b.delivered), (151, 211, 241));
        assert_eq!((c.desk_start, c.left, c.delivered), (196, 271, 301));
    }

    #[test]
    fn acknowledgement_at_close_includes_the_tube_still_being_read() {
        let mut flights = vec![flight(1, 0, 1074), flight(2, 1, 1075)];
        let ledger = Ledger {
            first: receive(&mut flights),
            flights,
        };
        assert_eq!(ledger.confirmed(0), [false; 3]);
        assert_eq!(ledger.confirmed(1), [true, false, false]);
        assert_eq!(ledger.confirmed(2), [true, true, false]);
        assert_eq!(earliest(1, ledger.confirmed(1)), Allocation::Favor(1));
        assert_eq!(earliest(2, [false; 3]), Allocation::Favor(1));
    }

    #[test]
    fn the_first_return_can_be_a_later_release_and_deadlines_include_the_last_minute() {
        let mut flights = vec![
            flight(1, 0, 2500),
            flight(2, 0, DEADLINES[0] - 81),
            flight(3, 1, DEADLINES[1] - 80),
            flight(4, 2, END + DAY),
        ];
        let ledger = Ledger {
            first: receive(&mut flights),
            flights,
        };
        assert_eq!(ledger.first[0].unwrap().bird, 2);
        assert_eq!(ledger.on_time(), 1);
        assert!(ledger.first[2].unwrap().delivered > END);
    }

    #[test]
    fn a_plan_can_change_the_mail_but_never_the_flock_or_an_earlier_bulletin() {
        for seed in 1..=8 {
            for condition in CONDITIONS {
                let shift = Shift::new(seed, condition);
                let reference = shift.play(|_, _| Allocation::Even);
                for choice in CHOICES {
                    let ledger =
                        shift.play(|day, _| if day < 2 { Allocation::Even } else { choice });
                    assert_eq!(ledger.flights.len(), 61);
                    for (a, b) in ledger.flights.iter().zip(&reference.flights) {
                        assert_eq!(
                            (a.bird, a.release, a.arrival, a.logged),
                            (b.bird, b.release, b.arrival, b.logged)
                        );
                    }
                    assert_eq!(reference.confirmed(2), ledger.confirmed(2));
                    for day in 0..WAVES {
                        let mut actual = [0; 3];
                        for f in &ledger.flights {
                            if f.release / DAY == day as u32 {
                                actual[f.bundle] += 1;
                            }
                        }
                        assert_eq!(
                            actual,
                            copies(day, if day < 2 { Allocation::Even } else { choice })
                        );
                    }
                }
            }
        }
    }
}
