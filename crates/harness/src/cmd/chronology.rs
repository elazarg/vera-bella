//! When could each person have participated? Read the original roster, tick
//! boundaries and the ordinary event log. No historical times enter the kernel.
use super::{Command, Group};
use crate::export::{json_str, options_json, replay::Recorder};
use crate::opts::{experiment, own_flag, scenario, sim_opts_with};
use rb_core::{events::Event, UnitId, World, V2};
use std::fmt::Write;

pub const CMD: Command = Command {
    name: "chronology",
    group: Group::Sim,
    run: main,
    help: "  rb chronology --scenario NAME [--seed N] [--limit S]  first presence, movement and events by person (JSON)
            [--replay-out FILE]                     also record this run with the replay flags
            [--travel-from S]                       measure travel on every tick from S until stop
            [--leader-every S]                      compare remembered and actual leader positions every S seconds and at stop\n",
};

// A reviewer's comparison after the tick. The controller never sees the
// actual position here. Compare with the same person the observer thinks
// leads the group, even if someone else has since taken over.
struct LeaderSamples {
    interval: u32,
    next: f64,
    rows: String,
}

impl LeaderSamples {
    fn new(interval: u32) -> Self {
        Self {
            interval,
            next: interval as f64,
            rows: String::new(),
        }
    }

    fn observe(&mut self, sim: &rb_sim::Sim, stop: bool) {
        let w = &sim.w;
        if !stop && w.t + 1e-7 < self.next {
            return;
        }
        while self.next <= w.t + 1e-7 {
            self.next += self.interval as f64;
        }
        let s = &mut self.rows;
        if !s.is_empty() {
            s.push(',');
        }
        write!(s, r#"{{"t":{:.6},"people":["#, w.t).unwrap();
        for (i, p) in w.persons.iter().enumerate() {
            if i != 0 {
                s.push(',');
            }
            if w.arrivals.held(i) || !p.can_act() {
                s.push_str("null");
                continue;
            }
            let Some(id) = sim.billet_view(p.id).unit_leader.filter(|&id| id != p.id) else {
                s.push_str("null");
                continue;
            };
            let actual = (!w.arrivals.held(id.0 as usize)).then(|| w.person(id).pos);
            write!(s, r#"{{"leader":{}"#, id.0).unwrap();
            if let Some(at) = actual {
                write!(s, r#","actual_gap_m":{:.2}"#, p.pos.dist(at)).unwrap();
            }
            if let Some(mark) = p.belief.friend(id) {
                write!(
                    s,
                    r#","mark_s":{:.6},"believed_gap_m":{:.2}"#,
                    mark.at,
                    p.pos.dist(mark.pos)
                )
                .unwrap();
                if let Some(at) = actual {
                    write!(s, r#","error_m":{:.2}"#, mark.pos.dist(at)).unwrap();
                }
            }
            s.push('}');
        }
        s.push_str("]}");
    }
}

// An independent check on distances inferred from quantised, sparse
// replay positions. Keep just the previous point and the running totals.
struct Travel {
    previous: V2,
    start: Option<(f64, V2)>,
    low: V2,
    high: V2,
    metres: f64,
    ticks: usize,
}

impl Travel {
    fn new(origin: V2) -> Self {
        Self {
            previous: origin,
            start: None,
            low: origin,
            high: origin,
            metres: 0.,
            ticks: 0,
        }
    }

    fn observe(&mut self, from: f64, tick_start: f64, pos: V2) {
        if tick_start + 1e-7 >= from {
            if self.start.is_none() {
                self.start = Some((tick_start, self.previous));
                self.low = self.previous;
                self.high = self.previous;
            }
            self.low.x = self.low.x.min(pos.x);
            self.low.y = self.low.y.min(pos.y);
            self.high.x = self.high.x.max(pos.x);
            self.high.y = self.high.y.max(pos.y);
            self.metres += self.previous.dist(pos);
            self.ticks += 1;
        }
        self.previous = pos;
    }

    fn json(&self) -> String {
        let Some((t, start)) = self.start else {
            return "null".into();
        };
        let span = self.high - self.low;
        format!(
            r#"{{"start_s":{t:.6},"ticks":{},"path_m":{:.3},"width_m":{:.3},"height_m":{:.3},"displacement_m":{:.3}}}"#,
            self.ticks,
            self.metres,
            span.x,
            span.y,
            start.dist(self.previous)
        )
    }
}

#[derive(Default, Clone, Debug)]
struct Times {
    entered: Option<f64>,
    ten: Option<f64>,
    fifty: Option<f64>,
    spoke: Option<f64>,
    heard: Option<f64>,
    nerve: Option<f64>,
    wounded: Option<f64>,
}

impl Times {
    fn sample(&mut self, t: f64, held: bool, origin: V2, pos: V2) {
        if held {
            return;
        }
        // Scheduled entry occurs at the start of the tick, with movement
        // observed at the end. The first step may already cover some ground.
        if self.fifty.is_none() {
            let d = pos.dist(origin);
            if d >= 10. {
                self.ten.get_or_insert(t);
            }
            if d >= 50. {
                self.fifty = Some(t);
            }
        }
    }
    fn json(&self) -> String {
        let fields = [
            ("entered", self.entered),
            ("m10", self.ten),
            ("m50", self.fifty),
            ("spoke", self.spoke),
            ("received", self.heard),
            ("nerve", self.nerve),
            ("wounded", self.wounded),
        ];
        fields
            .map(|(name, at)| {
                format!(
                    "\"{name}\":{}",
                    at.map_or_else(|| "null".into(), |t| format!("{t:.6}"))
                )
            })
            .join(",")
    }
}

struct Observer {
    roots: Vec<UnitId>,
    origin: Vec<V2>,
    times: Vec<Times>,
}
impl Observer {
    fn new(w: &World) -> Self {
        let mut roots = Vec::new();
        let mut origin = Vec::new();
        let mut times = Vec::new();
        for p in &w.persons {
            let mut u = p.unit;
            while let Some(parent) = w.unit(u).parent {
                u = parent;
            }
            roots.push(u);
            origin.push(p.pos);
            times.push(Times {
                entered: (!w.arrivals.held(p.id.0 as usize)).then_some(w.t),
                ..Times::default()
            });
        }
        // Do not measure displacement from the off-map holding coordinates.
        for a in &w.arrivals.list {
            for &(id, at) in &a.persons {
                origin[id.0 as usize] = at;
            }
        }
        Self {
            roots,
            origin,
            times,
        }
    }
    fn sample(&mut self, w: &World, tick_start: f64) {
        for (i, (t, p)) in self.times.iter_mut().zip(&w.persons).enumerate() {
            let held = w.arrivals.held(i);
            if !held {
                t.entered.get_or_insert(tick_start);
            }
            t.sample(w.t, held, self.origin[i], p.pos);
        }
    }
    fn events(&mut self, events: &[Event]) {
        for event in events {
            let (id, t, field): (_, _, fn(&mut Times) -> &mut Option<f64>) = match *event {
                Event::MsgSent { t, sender, .. } => (sender, t, |p| &mut p.spoke),
                Event::MsgReceived { t, receiver, .. } => (receiver, t, |p| &mut p.heard),
                Event::NerveChange { t, who, .. } => (who, t, |p| &mut p.nerve),
                Event::Wounded { t, who, .. } => (who, t, |p| &mut p.wounded),
                _ => continue,
            };
            let Some(person) = self.times.get_mut(id.0 as usize) else {
                continue;
            };
            let slot = field(person);
            *slot = Some(slot.map_or(t, |old| old.min(t)));
        }
    }
    fn people(&self, w: &World) -> String {
        let mut s = String::new();
        for (i, (u, t)) in self.roots.iter().zip(&self.times).enumerate() {
            if i > 0 {
                s.push(',')
            }
            write!(
                s,
                r#"{{"id":{i},"root":{},"unit":{},{}}}"#,
                u.0,
                json_str(&w.unit(*u).name),
                t.json()
            )
            .unwrap();
        }
        s
    }
}

fn main(args: &[String]) {
    let (o, b) = sim_opts_with(
        args,
        &[
            ("--replay-out", true),
            ("--travel-from", true),
            ("--leader-every", true),
        ],
    );
    if o.scenario == "all"
        || b.is_some()
        || args
            .iter()
            .any(|a| matches!(a.as_str(), "--runs" | "--runs-per" | "--seed0"))
    {
        crate::devtools::die("chronology takes one scenario and one seed")
    }
    let from = own_flag(&o, "--travel-from").map(|s| {
        s.parse::<f64>()
            .ok()
            .filter(|t| t.is_finite() && *t >= 0.0)
            .unwrap_or_else(|| crate::devtools::die("--travel-from needs nonnegative seconds"))
    });
    let mut leaders = own_flag(&o, "--leader-every").map(|s| {
        let interval =
            s.parse::<u32>().ok().filter(|&n| n > 0).unwrap_or_else(|| {
                crate::devtools::die("--leader-every needs positive whole seconds")
            });
        LeaderSamples::new(interval)
    });
    let sc = &scenario(&o);
    let e = experiment(&o, sc, o.cfg.seed);
    let mut sim = e.sim(&(sc.terrain)(), true);
    // Share the world and terminal tick. The first-event observer still
    // sees every tick, even between the replay's sparse position samples.
    let mut replay = own_flag(&o, "--replay-out").map(|file| {
        let path = std::path::Path::new(file);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .unwrap_or_else(|err| crate::devtools::die(&format!("{file}: {err}")));
        }
        (path, Recorder::new(&o, &e, &sim, sc.name, sc.summary))
    });
    let mut observer = Observer::new(&sim.w);
    let mut travel = from.map(|start| {
        (
            start,
            observer
                .origin
                .iter()
                .copied()
                .map(Travel::new)
                .collect::<Vec<_>>(),
        )
    });
    let outcome = loop {
        let t = sim.w.t;
        let end = e.advance(&mut sim);
        observer.sample(&sim.w, t);
        if let Some(series) = &mut leaders {
            series.observe(&sim, end.is_some());
        }
        if let Some((start, tracks)) = &mut travel {
            for (i, track) in tracks.iter_mut().enumerate() {
                if !sim.w.arrivals.held(i) {
                    track.observe(*start, t, sim.w.persons[i].pos);
                }
            }
        }
        if let Some((_, recorder)) = &mut replay {
            recorder.observe(&sim, end);
        }
        if let Some(end) = end {
            break end;
        }
    };
    if let Some((path, recorder)) = replay {
        std::fs::write(path, recorder.finish(&sim, &format!("{outcome:?}")))
            .unwrap_or_else(|err| crate::devtools::die(&format!("{}: {err}", path.display())));
    }
    observer.events(&sim.w.log.events);
    let pack = rb_sim::pack::current().pack;
    let mut extra = travel.map_or_else(String::new, |(start, tracks)| {
        let rows = tracks
            .iter()
            .map(Travel::json)
            .collect::<Vec<_>>()
            .join(",");
        format!(r#","travel_from_s":{start},"travel":[{rows}]"#)
    });
    if let Some(series) = leaders {
        write!(
            extra,
            r#","leader_every_s":{},"leader_samples":[{}]"#,
            series.interval, series.rows
        )
        .unwrap();
    }
    println!(
        r#"{{"schema":1,"build":{},"pack":{},"hash":{},"options":{},"end_s":{:.6},"end":"{:?}","stop":{},"people":[{}]{extra}}}"#,
        json_str(crate::BUILD_ID),
        json_str(&pack.id),
        json_str(&pack.hash_hex()),
        options_json(&o, &e, false),
        sim.w.t,
        outcome,
        crate::export::stop_json(&sim),
        observer.people(&sim.w)
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_core::PersonId;

    #[test]
    fn measure_only_complete_ticks_from_the_requested_boundary() {
        let mut track = Travel::new(V2::new(-20., 0.));
        track.observe(1.5, 0., V2::new(-10., 10.));
        track.observe(1.5, 1., V2::new(2., 2.));
        assert_eq!(track.json(), "null");
        track.observe(1.5, 2., V2::new(-1., 6.));
        track.observe(1.5, 3., V2::new(2., 2.));
        assert_eq!(
            track.json(),
            r#"{"start_s":2.000000,"ticks":2,"path_m":10.000,"width_m":3.000,"height_m":4.000,"displacement_m":0.000}"#
        );
    }

    #[test]
    fn off_field_time_and_a_return_trip_do_not_move_first_crossings() {
        let mut t = Times::default();
        let at = V2::new(12., 20.);
        t.sample(5., true, at, at + V2::new(50000., 50000.));
        t.sample(6., false, at, at + V2::new(0., 9.));
        assert!(t.ten.is_none() && t.fifty.is_none());
        for (now, y) in [(7., 10.), (8., 0.), (9., 50.), (10., 60.)] {
            t.sample(now, false, at, at + V2::new(0., y));
        }
        assert_eq!((t.ten, t.fifty), (Some(7.), Some(9.)));
    }

    #[test]
    fn do_not_censor_a_contradiction_before_entry() {
        let mut obs = Observer {
            roots: vec![],
            origin: vec![],
            times: vec![Times {
                entered: Some(10.),
                ..Times::default()
            }],
        };
        for t in [12., 6., 9.] {
            obs.events(&[Event::Wounded {
                t,
                who: PersonId(0),
                region: rb_core::body::Region::Head,
                ais: 1,
            }]);
        }
        assert_eq!(obs.times[0].wounded, Some(6.));
        assert!(obs.times[0].json().contains("\"m10\":null"));
    }
}
