//! An unarmed support exercise, independent of the combat tick loop.
//! The clock advances at resource releases. All time intervals are half-open.
use rb_data::{read, Error, Result, Table};
use std::{cmp::Reverse, collections::BinaryHeap};

#[derive(Debug, Clone)]
pub struct Station {
    pub title: String,
    pub duration: u64,
    pub arrivals: Vec<u64>,
    /// Completed transfers delivered directly to intake by an external exercise.
    pub handovers: Vec<u64>,
    pub phone_seconds: u64,
    pub phone_down: [u64; 2],
    pub runners: u64,
    pub runner_seconds: u64,
    pub teams: u64,
    pub shelter_places: u64,
    pub outbound_seconds: u64,
    pub loaded_seconds: u64,
    pub mud: bool,
    pub mud_delay_seconds: u64,
    pub passage_closed: [u64; 2],
    pub clerks: u64,
    pub register_seconds: u64,
    pub orderlies: u64,
    pub bays: u64,
    pub service_seconds: u64,
    pub ambulance_interval: u64,
    pub ambulance_seats: u64,
}

#[derive(Debug, Default, PartialEq)]
pub struct Case {
    pub id: usize,
    pub arrive: u64,
    pub report: u64,
    pub notified: u64,
    /// Zero denotes the desk phone. Other staff and bay IDs start at one.
    pub messenger: u64,
    pub assign: u64,
    pub team: u64,
    pub pickup: u64,
    pub door: u64,
    pub post: u64,
    pub register: u64,
    pub clerk: u64,
    pub registered: u64,
    pub admit: u64,
    pub bay: u64,
    pub orderly: u64,
    pub ready: u64,
    pub depart: u64,
}

#[derive(Debug, Default, PartialEq)]
pub struct Summary {
    pub departed: usize,
    pub waiting_pickup: usize,
    pub in_transit: usize,
    pub at_station: usize,
    pub sheltered_seconds: u64,
    pub outside_seconds: u64,
    pub entrance_delay_seconds: u64,
}

type Pool = BinaryHeap<Reverse<(u64, u64)>>;

fn pool(n: u64) -> Pool {
    (1..=n).map(|i| Reverse((0, i))).collect()
}

fn during([start, end]: [u64; 2], time: u64) -> bool {
    (start..end).contains(&time)
}

fn times(t: &Table, name: &str) -> Result<Vec<u64>> {
    read::array(t, name, "station")?
        .iter()
        .map(|v| {
            v.u64()
                .filter(|&x| x <= 86_400)
                .ok_or_else(|| Error(format!("{name}: expected seconds in 0..=86400")))
        })
        .collect()
}

impl Station {
    pub fn parse(text: &str) -> Result<Self> {
        let t = rb_data::toml::parse(text).map_err(|e| Error(e.to_string()))?;
        read::only(
            &t,
            &[
                "title",
                "duration",
                "arrivals",
                "handovers",
                "phone_seconds",
                "phone_down",
                "runners",
                "runner_seconds",
                "teams",
                "shelter_places",
                "outbound_seconds",
                "loaded_seconds",
                "mud",
                "mud_delay_seconds",
                "passage_closed",
                "clerks",
                "register_seconds",
                "orderlies",
                "bays",
                "service_seconds",
                "ambulance_interval",
                "ambulance_seats",
            ],
            "station",
        )?;
        let positive = |name| {
            let n = read::int(&t, name, "station")?;
            if !(1..=86400).contains(&n) {
                return Err(Error(format!("{name}: expected an integer in 1..=86400")));
            }
            Ok(n)
        };
        let window = |name| match times(&t, name)?.as_slice() {
            &[a, b] if a <= b => Ok([a, b]),
            _ => Err(Error(format!(
                "{name}: expected [start, end] with start <= end"
            ))),
        };
        let duration = positive("duration")?;
        let arrivals = times(&t, "arrivals")?;
        let handovers = if t.get("handovers").is_some() {
            times(&t, "handovers")?
        } else {
            Vec::new()
        };
        if arrivals.len() + handovers.len() > 100_000
            || !handovers.is_sorted()
            || handovers.last().is_some_and(|&t| t > duration)
            || !arrivals.is_sorted()
            || arrivals.last().is_some_and(|&t| t > duration)
        {
            return Err(Error(
                "arrivals and handovers: expected sorted times through duration, at most 100000 total".into(),
            ));
        }
        Ok(Self {
            title: read::string(&t, "title", "station")?.to_owned(),
            duration,
            arrivals,
            handovers,
            phone_seconds: positive("phone_seconds")?,
            phone_down: window("phone_down")?,
            runners: positive("runners")?,
            runner_seconds: positive("runner_seconds")?,
            teams: positive("teams")?,
            shelter_places: read::int(&t, "shelter_places", "station")?,
            outbound_seconds: positive("outbound_seconds")?,
            loaded_seconds: positive("loaded_seconds")?,
            mud: read::boolean(&t, "mud", "station")?,
            mud_delay_seconds: positive("mud_delay_seconds")?,
            passage_closed: window("passage_closed")?,
            clerks: positive("clerks")?,
            register_seconds: positive("register_seconds")?,
            orderlies: positive("orderlies")?,
            bays: positive("bays")?,
            service_seconds: positive("service_seconds")?,
            ambulance_interval: positive("ambulance_interval")?,
            ambulance_seats: positive("ambulance_seats")?,
        })
    }

    /// Schedule the full tail, even when an exercise ends mid-transfer.
    /// Only events at or before the observation deadline enter the summary.
    pub fn simulate(&self) -> Vec<Case> {
        let mut phone_free = 0;
        let mut runners = pool(self.runners);
        let mut cases = Vec::with_capacity(self.arrivals.len() + self.handovers.len());
        for (i, &arrive) in self.arrivals.iter().enumerate() {
            let mut c = Case {
                id: i + 1,
                arrive,
                ..Case::default()
            };
            let start = arrive.max(phone_free);
            if during(self.phone_down, start) {
                let Reverse((free, id)) = runners.pop().unwrap();
                c.report = start.max(free);
                c.messenger = id;
                c.notified = c.report + self.runner_seconds;
                runners.push(Reverse((c.notified + self.runner_seconds, id)));
            } else {
                c.report = start;
                phone_free = start + self.phone_seconds;
                c.notified = phone_free;
            }
            cases.push(c);
        }
        // A later call can arrive before an earlier runner. A team is held
        // through handover at the entrance, including any closure delay.
        cases.sort_by_key(|c| (c.notified, c.id));
        let mut teams = pool(self.teams);
        for c in &mut cases {
            let Reverse((free, id)) = teams.pop().unwrap();
            c.team = id;
            c.assign = free.max(c.notified);
            c.pickup = c.assign + self.outbound_seconds;
            c.door =
                c.pickup + self.loaded_seconds + if self.mud { self.mud_delay_seconds } else { 0 };
            c.post = if during(self.passage_closed, c.door) {
                self.passage_closed[1]
            } else {
                c.door
            };
            teams.push(Reverse((c.post, id)));
        }
        // Already inside the post. Zero-width upstream phases consume no
        // dispatch, carrier or shelter capacity. Intake capacity is shared.
        for &t in &self.handovers {
            cases.push(Case {
                id: cases.len() + 1,
                arrive: t,
                report: t,
                notified: t,
                assign: t,
                pickup: t,
                door: t,
                post: t,
                ..Case::default()
            });
        }
        // Constant service durations preserve arrival order from here on.
        // A clerk is released after recording, an orderly on readiness, and
        // a covered bay only when the occupant actually leaves.
        cases.sort_by_key(|c| (c.post, c.door, c.id));
        let (mut clerks, mut orderlies, mut bays) =
            (pool(self.clerks), pool(self.orderlies), pool(self.bays));
        let (mut next, mut used) = (0, 0);
        for c in &mut cases {
            let Reverse((free, id)) = clerks.pop().unwrap();
            c.clerk = id;
            c.register = free.max(c.post);
            c.registered = c.register + self.register_seconds;
            clerks.push(Reverse((c.registered, id)));

            let Reverse((staff, orderly)) = orderlies.pop().unwrap();
            let Reverse((space, bay)) = bays.pop().unwrap();
            c.bay = bay;
            c.orderly = orderly;
            c.admit = space.max(staff).max(c.registered);
            c.ready = c.admit + self.service_seconds;
            orderlies.push(Reverse((c.ready, orderly)));

            let trip = c.ready.div_ceil(self.ambulance_interval) * self.ambulance_interval;
            if trip > next {
                next = trip;
                used = 0;
            }
            if used == self.ambulance_seats {
                next += self.ambulance_interval;
                used = 0;
            }
            c.depart = next;
            used += 1;
            bays.push(Reverse((c.depart, bay)));
        }
        cases.sort_by_key(|c| c.id);
        cases
    }

    /// Integrate person-seconds of waiting. No health effect is inferred.
    pub fn summary(&self, cases: &[Case]) -> Summary {
        let mut result = Summary::default();
        let mut changes = Vec::new();
        let end = self.duration;
        for c in cases {
            if c.depart <= end {
                result.departed += 1;
            } else if c.post <= end {
                result.at_station += 1;
            } else if c.pickup <= end {
                result.in_transit += 1;
            } else {
                result.waiting_pickup += 1;
            }
            result.entrance_delay_seconds += c.post.min(end) - c.door.min(end);
            changes.push((c.arrive, 1_i64));
            changes.push((c.pickup.min(end), -1));
        }
        changes.sort_unstable();
        let (mut prev, mut count) = (0, 0_i64);
        for (time, delta) in changes {
            let waiting = count.max(0) as u64;
            result.sheltered_seconds += (time - prev) * waiting.min(self.shelter_places);
            result.outside_seconds += (time - prev) * waiting.saturating_sub(self.shelter_places);
            prev = time;
            count += delta;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const TEMPLATE: &str = include_str!("../../../data/support/ward-1916.toml");
    fn shift() -> Station {
        Station::parse(TEMPLATE).unwrap()
    }

    #[test]
    fn shift_conserves_time_cases_and_staff() {
        let s = shift();
        let cases = s.simulate();
        let m = s.summary(&cases);
        assert_eq!(cases, s.simulate());
        assert_eq!(
            m.waiting_pickup + m.in_transit + m.at_station + m.departed,
            cases.len()
        );
        assert_eq!(
            m.sheltered_seconds + m.outside_seconds,
            cases
                .iter()
                .map(|c| c.pickup.min(s.duration) - c.arrive)
                .sum()
        );
        for c in &cases {
            assert!([
                c.arrive,
                c.report,
                c.notified,
                c.assign,
                c.pickup,
                c.door,
                c.post,
                c.register,
                c.registered,
                c.admit,
                c.ready,
                c.depart
            ]
            .is_sorted());
            assert!(!during(s.passage_closed, c.post));
            assert_eq!(c.depart % s.ambulance_interval, 0);
            assert!(
                cases.iter().filter(|d| d.depart == c.depart).count() <= s.ambulance_seats as usize
            );
            for d in cases.iter().filter(|d| d.id < c.id) {
                if c.team == d.team {
                    assert!(c.post <= d.assign || d.post <= c.assign);
                }
                if c.bay == d.bay {
                    assert!(c.depart <= d.admit || d.depart <= c.admit);
                }
                if c.clerk == d.clerk {
                    assert!(c.registered <= d.register || d.registered <= c.register);
                }
                if c.orderly == d.orderly {
                    assert!(c.ready <= d.admit || d.ready <= c.admit);
                }
                if c.messenger > 0 && c.messenger == d.messenger {
                    assert!(c.report >= d.notified + s.runner_seconds);
                }
            }
        }
    }

    #[test]
    fn phone_recovery_can_overtake_a_runner() {
        let mut s = shift();
        s.arrivals = vec![349, 350];
        s.teams = 1;
        let c = s.simulate();
        assert_ne!(c[0].messenger, 0);
        assert_eq!(c[1].messenger, 0);
        assert!(c[1].post <= c[0].assign);
    }

    #[test]
    fn entrance_reopens_exactly_at_end() {
        let mut s = shift();
        s.arrivals = vec![0];
        let door = s.simulate()[0].door;
        s.passage_closed = [door, door + 10];
        s.duration = door + 5;
        let m = s.summary(&s.simulate());
        assert_eq!(
            (m.in_transit, m.entrance_delay_seconds, m.departed),
            (1, 5, 0)
        );
        s.passage_closed = [0, door];
        assert_eq!(s.simulate()[0].post, door);
    }

    #[test]
    fn a_bay_stays_occupied_until_departure() {
        let mut s = shift();
        s.arrivals = vec![0, 0, 0, 0];
        s.bays = 1;
        s.ambulance_interval = 500;
        let c = s.simulate();
        assert_eq!(c[0].depart, 500);
        assert_eq!(c[1].admit, 500);
        assert_eq!(s.summary(&c).departed, 1);
        s.bays = 4;
        s.ambulance_seats = 1;
        let c = s.simulate();
        assert_eq!(c[1].depart, 1000);
    }

    #[test]
    fn waiting_shelter_does_not_create_patients_or_change_service_time() {
        let mut s = shift();
        let trace = s.simulate();
        s.shelter_places = 0;
        let a = s.summary(&trace);
        s.shelter_places = 100;
        let b = s.summary(&trace);
        assert_eq!(a.outside_seconds, b.sheltered_seconds);
        assert_eq!((a.sheltered_seconds, b.outside_seconds), (0, 0));
        assert_eq!(s.simulate(), trace);
    }

    #[test]
    fn outside_handovers_share_only_downstream_capacity() {
        let mut s = Station::parse(&format!("{TEMPLATE}\nhandovers = [28, 89]")).unwrap();
        s.arrivals = vec![0];
        let trace = s.simulate();
        assert_eq!(trace.len(), 3);
        assert_eq!(
            (trace[1].team, trace[1].post, trace[1].registered),
            (0, 28, 48)
        );
        assert_eq!((trace[0].post, trace[0].register), (90, 109));
        let m = s.summary(&trace);
        assert_eq!(m.sheltered_seconds + m.outside_seconds, 30);
        for bad in ["[23, 21]", "[901]", "false"] {
            assert!(Station::parse(&format!("{TEMPLATE}\nhandovers = {bad}")).is_err());
        }
    }

    #[test]
    fn invalid_shift_and_no_arrivals() {
        for bad in [
            TEMPLATE.replace("teams = 2", "teams = 0"),
            TEMPLATE.replace("[0, 15", "[17, 15"),
            TEMPLATE.replace("[100, 350]", "[400, 200]"),
            TEMPLATE.replace("mud = true", "bad = true"),
        ] {
            assert!(Station::parse(&bad).is_err());
        }
        let mut s = shift();
        s.arrivals.clear();
        assert_eq!(s.summary(&s.simulate()), Summary::default());
    }
}
