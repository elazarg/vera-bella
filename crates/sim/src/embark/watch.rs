//! The shore officer assigns waiting boats using only received releases.
//! The event queue, working teams and the receiving vessel live outside the desk.
use super::{sample, Approach, Berth, Ledger, Shift};
use crate::reports::file_newer;
use rb_core::rng::Rng;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Direct,
    Continuous,
    Register,
    Recheck,
}

impl Mode {
    pub const ALL: [Self; 4] = [
        Self::Direct,
        Self::Continuous,
        Self::Register,
        Self::Recheck,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Continuous => "continuous",
            Self::Register => "register",
            Self::Recheck => "recheck",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Watch {
    pub teams: usize,
    pub relief: u64,
    pub delay: [u64; 2],
}

#[derive(Debug, PartialEq)]
pub struct Slip {
    pub team: usize,
    pub serial: u64,
    pub sent: u64,
    pub poll: bool,
    pub arrived: Option<u64>,
    pub reader: Option<u8>,
    pub accepted: bool,
}

#[derive(Debug, PartialEq)]
pub struct Call {
    pub at: u64,
    pub officer: u8,
    pub team: usize,
    pub serial: u64,
    pub paper: usize,
    /// Index of the trip in the ledger, in assignment order.
    pub trip: usize,
}

#[derive(Debug, PartialEq)]
pub struct Request {
    pub number: u64,
    pub input: Approach,
    pub call: Option<Call>,
}

#[derive(Debug, PartialEq)]
pub struct Run {
    pub requests: Vec<Request>,
    pub slips: Vec<Slip>,
    pub ledger: Ledger,
    pub queue_boat_s: u64,
}

#[derive(Default)]
struct Account {
    issued: u64,
    // Signing time and paper ID of the latest unused release.
    ready: Option<(u64, usize)>,
}

struct Desk {
    officer: u8,
    book: Vec<Account>,
    waiting: VecDeque<usize>,
}

impl Desk {
    fn receive(&mut self, now: u64, id: usize, slip: &mut Slip) {
        let row = &mut self.book[slip.team];
        slip.arrived = Some(now);
        slip.reader = Some(self.officer);
        // A late poll can repeat a release already used for the next job.
        slip.accepted = row.issued == slip.serial
            && file_newer(&mut row.ready, (slip.sent, id), |entry| entry.0);
    }

    /// The two records an incoming watch can inherit. The teams and
    /// messages still in transit belong to the exercise, outside this office.
    fn relieve(self, mode: Mode) -> Self {
        if matches!(mode, Mode::Direct | Mode::Continuous) {
            return self;
        }
        let Self {
            mut book, waiting, ..
        } = self;
        if mode == Mode::Recheck {
            for row in &mut book {
                row.ready = None;
            }
        }
        Self {
            officer: 1,
            book,
            waiting,
        }
    }

    fn assign(&mut self, at: u64, trip: usize) -> Option<(usize, Call)> {
        let team = self.book.iter().position(|row| row.ready.is_some())?;
        let request = self.waiting.pop_front()?;
        let row = &mut self.book[team];
        let (_, paper) = row.ready.take().unwrap();
        row.issued += 1;
        Some((
            request,
            Call {
                at,
                officer: self.officer,
                team,
                serial: row.issued,
                paper,
                trip,
            },
        ))
    }
}

// The order here resolves simultaneous events. Finish work, change watch,
// file messages, enqueue new arrivals, then allocate from the whole queue.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Event {
    Release(usize),
    Relief,
    Receipt(usize),
    Launch(u64, u64),
    Beach(u64, usize),
    Alongside(u64, usize),
}
type Events = BinaryHeap<Reverse<(u64, Event)>>;

#[derive(Default)]
struct Team {
    serial: u64,
    busy: bool,
}

impl Run {
    fn send(
        &mut self,
        queue: &mut Events,
        team: usize,
        serial: u64,
        sent: u64,
        poll: bool,
        delay: u64,
    ) {
        let id = self.slips.len();
        self.slips.push(Slip {
            team,
            serial,
            sent,
            poll,
            arrived: None,
            reader: None,
            accepted: false,
        });
        queue.push(Reverse((sent + delay, Event::Receipt(id))));
    }
}

impl Watch {
    pub fn run(&self, shift: &Shift, seed: u64, mode: Mode) -> Run {
        assert!(self.teams > 0 && self.delay[0] <= self.delay[1] && self.delay[1] <= 86400);
        let delay = |team: usize, serial: u64, poll: bool| {
            if mode == Mode::Direct {
                return 0;
            }
            sample(
                &mut Rng::stream(seed, &[2, team as u64, serial, poll as u64]),
                self.delay,
            )
        };
        let mut out = Run {
            requests: vec![],
            slips: vec![],
            ledger: Ledger::new(shift),
            queue_boat_s: 0,
        };
        let mut desk = Desk {
            officer: 0,
            book: Vec::new(),
            waiting: VecDeque::new(),
        };
        let mut teams = Vec::new();
        let mut berth = Berth::default();
        let mut queue = Events::new();
        for team in 0..self.teams {
            teams.push(Team::default());
            desk.book.push(Account::default());
            out.send(&mut queue, team, 0, 0, false, 0);
        }
        for boat in 0..shift.boats {
            queue.push(Reverse((0, Event::Launch(boat, 0))));
        }
        queue.push(Reverse((self.relief, Event::Relief)));
        while let Some(Reverse((at, event))) = queue.pop() {
            // Finish scheduling the ledger for already-called boats, as in
            // Shift::simulate. Never deliver future slips or create new work.
            if at > shift.end && !matches!(event, Event::Alongside(_, _)) {
                continue;
            }
            match event {
                Event::Release(team) => {
                    let row = &mut teams[team];
                    assert!(row.busy);
                    row.busy = false;
                    out.send(
                        &mut queue,
                        team,
                        row.serial,
                        at,
                        false,
                        delay(team, row.serial, false),
                    );
                }
                Event::Relief => {
                    desk = desk.relieve(mode);
                    for (team, row) in teams.iter().enumerate() {
                        if !row.busy {
                            out.send(
                                &mut queue,
                                team,
                                row.serial,
                                at,
                                true,
                                delay(team, row.serial, true),
                            );
                        }
                    }
                }
                Event::Receipt(id) => desk.receive(at, id, &mut out.slips[id]),
                Event::Launch(boat, number) => {
                    if (out.requests.len() as u64) < shift.people / shift.seats {
                        let input = shift.approach(seed, boat, number, at);
                        queue.push(Reverse((
                            input.beach,
                            Event::Beach(boat, out.requests.len()),
                        )));
                        out.requests.push(Request {
                            number,
                            input,
                            call: None,
                        });
                    }
                }
                Event::Beach(_, request) => desk.waiting.push_back(request),
                Event::Alongside(boat, request) => {
                    let job = &out.requests[request];
                    let next = berth.reserve(
                        shift,
                        seed,
                        &mut out.ledger,
                        job.call.as_ref().unwrap().trip,
                    );
                    if next < shift.end {
                        queue.push(Reverse((next, Event::Launch(boat, job.number + 1))));
                    }
                }
            }
            if at > shift.end || queue.peek().is_some_and(|Reverse((next, _))| *next == at) {
                continue;
            }
            while let Some((i, call)) = desk.assign(at, out.ledger.trips.len()) {
                let row = &mut teams[call.team];
                assert!(!row.busy && call.serial == row.serial + 1);
                row.busy = true;
                row.serial = call.serial;
                let request = &mut out.requests[i];
                let trip = request.input.board(at, false, false);
                queue.push(Reverse((
                    *trip.boarded.last().unwrap(),
                    Event::Release(call.team),
                )));
                queue.push(Reverse((trip.alongside, Event::Alongside(trip.boat, i))));
                request.call = Some(call);
                out.ledger.trips.push(trip);
            }
        }
        out.queue_boat_s = out
            .requests
            .iter()
            .map(|r| {
                r.call
                    .as_ref()
                    .map_or(shift.end, |c| c.at)
                    .saturating_sub(r.input.beach)
            })
            .sum();
        out.ledger.finish();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small(end: u64) -> Shift {
        Shift {
            boats: 2,
            seats: 2,
            people: 8,
            limit: 4,
            end,
            ready: [0, 0],
            board: [1, 1],
            leg: [2, 2],
            handoff: [2, 2],
            offshore: [10, 10],
        }
    }

    fn one(relief: u64) -> Watch {
        Watch {
            teams: 1,
            relief,
            delay: [3, 3],
        }
    }

    #[test]
    fn release_in_flight_crosses_the_watch_and_the_duplicate_cannot_free_a_busy_team() {
        // Both boats arrive at 2. Boat 0 finishes boarding at 4, its
        // message arrives at 7. At 5 the team answers the roll call.
        for mode in [Mode::Register, Mode::Recheck] {
            let r = one(5).run(&small(20), 1, mode);
            let first = r.requests[0].call.as_ref().unwrap();
            let next = r.requests[1].call.as_ref().unwrap();
            assert_eq!((first.at, first.officer), (2, 0));
            assert_eq!((next.at, next.officer), (7, 1));
            let receipt = &r.slips[next.paper];
            assert_eq!(
                (receipt.sent, receipt.arrived, receipt.reader),
                (4, Some(7), Some(1))
            );
            let duplicate = r.slips.iter().find(|p| p.poll).unwrap();
            assert_eq!(duplicate.arrived, Some(8));
            assert!(!duplicate.accepted);
            assert_eq!(r.requests[2].call.as_ref().unwrap().at, 12);
        }
    }

    #[test]
    fn release_exactly_at_relief_and_unfinished_wait() {
        let r = one(4).run(&small(6), 1, Mode::Recheck);
        assert_eq!(r.queue_boat_s, 4);
        assert!(r.requests[1].call.is_none());
        assert_eq!(
            r.slips
                .iter()
                .filter(|p| p.sent == 4 && p.arrived.is_none())
                .count(),
            2
        );
        let direct = Watch {
            delay: [0, 0],
            ..one(4)
        }
        .run(&small(5), 1, Mode::Register);
        let c = direct.requests[1].call.as_ref().unwrap();
        assert_eq!((c.at, c.officer), (4, 1));
        assert_eq!(direct.ledger.counts, [5, 3, 0, 0]);
        assert_eq!(direct.ledger.shore_person_s, 37);
    }

    #[test]
    fn recheck_only_loses_previously_received_status() {
        let a = one(1).run(&small(6), 1, Mode::Register);
        let b = one(1).run(&small(6), 1, Mode::Recheck);
        assert_eq!(a.requests[0].call.as_ref().unwrap().at, 2);
        assert_eq!(b.requests[0].call.as_ref().unwrap().at, 4);
        assert_eq!(b.queue_boat_s - a.queue_boat_s, 2);
        let ended = one(3).run(&small(3), 1, Mode::Recheck);
        assert!(!ended.slips.iter().any(|p| p.poll));
        assert_eq!(ended.ledger.counts, [7, 1, 0, 0]);
    }

    #[test]
    fn sufficient_teams_and_instant_reports_recover_the_original_transfer() {
        let full = Shift::parse(include_str!("../../../../data/support/malo-1940.toml")).unwrap();
        for s in [small(4), small(10), small(15), small(47), full] {
            let watch = Watch {
                teams: s.boats as usize,
                relief: s.end / 2,
                delay: [0, 0],
            };
            let mut baseline = s.simulate(1, false, false);
            let r = watch.run(&s, 1, Mode::Register);
            assert_eq!(r.queue_boat_s, 0);
            // Calls are indexed in shore arrival order. The old engine
            // indexed them in launch order, even before a boat arrived.
            baseline.trips.retain(|t| t.beach <= s.end);
            baseline.trips.sort_by_key(|t| (t.beach, t.boat));
            assert_eq!(baseline, r.ledger);
            assert_eq!(r.ledger.counts.iter().sum::<u64>(), s.people);
        }
    }
}
