//! Three people discuss a movable partition. Only this exercise assigns a
//! response to agreement. All three controllers see ordinary observations.
use super::{Command, Group};
use crate::devtools::die;
use crate::export::json_str;
use rb_core::belief::places::{PlaceClaim, PlaceReports, PlaceState, Source};
use rb_core::c2::{Addressee, Channel, Content, Reply, Report};
use rb_core::control::{Act, Controller, Observation};
use rb_core::events::Event;
use rb_core::terrain::{Material, Terrain, Wall};
use rb_core::{PersonId, V2};
use rb_sim::scenario::{self, ScenarioConfig};
use rb_sim::Sim;
use std::sync::{Arc, Mutex};

pub const CMD: Command = Command {
    name: "witnesses", group: Group::Sim, run: main,
    help: "  rb witnesses [--seed N] [--json | --html]       compare a retelling, two witnesses and a changed site\n",
};

const SITE: V2 = V2 { x: 200.0, y: 104.0 };
const FIRST: PersonId = PersonId(0);
const SECOND: PersonId = PersonId(1);
const LISTENER: PersonId = PersonId(2);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Case { Retelling, Independent, Recheck }

fn blocked(map: &Terrain) -> bool {
    map.walls.iter().any(|w| rb_core::geom::point_segment(SITE, w.a, w.b).0 <= w.thickness_m * 0.5)
}

fn describe(obs: &Observation) -> PlaceClaim {
    PlaceClaim {
        at: SITE,
        state: if blocked(obs.map) { PlaceState::Blocked } else { PlaceState::Clear },
        source: Some(Source { witness: obs.me.id, observed_at: obs.t }),
    }
}

fn say(to: Addressee, report: Report) -> Vec<Act> {
    vec![Act::Say { channel: Channel::Voice { shout: true }, to, content: Content::Report(report) }]
}

struct Speaker {
    case: Case,
    initial: Option<PlaceClaim>,
    spoke: bool,
}

impl Controller for Speaker {
    fn kind(&self) -> &'static str { "witness" }
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        if self.spoke { return vec![] }
        let initial = *self.initial.get_or_insert_with(|| describe(obs));
        let claim = if obs.me.id == FIRST {
            initial
        } else {
            let Some(account) = obs.belief.places.at(SITE).find(|a| a.speaker == FIRST) else { return vec![] };
            match self.case {
                Case::Retelling => account.claim,
                Case::Independent => initial,
                Case::Recheck => describe(obs),
            }
        };
        self.spoke = true;
        say(Addressee::All, Report::Place(claim))
    }
}

#[derive(Default, Debug)]
struct Record {
    reports: PlaceReports,
    saw_partition: bool,
    removed_at: Option<f64>,
    reply: Option<(f64, Reply)>,
    delivered_at: Option<f64>,
}

struct Listener(Arc<Mutex<Record>>);
impl Controller for Listener {
    fn kind(&self) -> &'static str { "listener" }
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        let mut record = self.0.lock().unwrap();
        record.saw_partition |= blocked(obs.map);
        if !obs.inbox.is_empty() { record.reports = obs.belief.places.clone(); }
        let Some(r) = obs.inbox.iter().find(|r| r.msg.sender == SECOND &&
            matches!(r.understood, Content::Report(Report::Place(_)))) else { return vec![] };
        let w = obs.belief.places.witnesses(SITE);
        let agree = w.disputed == 0 && ((w.clear >= 2 && w.blocked == 0) || (w.blocked >= 2 && w.clear == 0));
        let report = if agree { Report::Ack(r.msg.id) } else { Report::SayAgain(r.msg.id) };
        record.reply = Content::Report(report.clone()).reply().map(|reply| (obs.t, reply));
        say(Addressee::Person(SECOND), report)
    }
}

fn run(case: Case, seed: u64) -> Record {
    let sc = scenario::find("relay2").expect("built-in relay");
    let mut w = (sc.build)(&ScenarioConfig { seed, ..Default::default() }, &(sc.terrain)());
    w.log.verbose = true;
    w.terrain.rules.believed_maps = true;
    w.person_mut(FIRST).pos = V2::new(200.0, 100.0);
    w.person_mut(SECOND).pos = V2::new(201.0, 100.0);
    w.person_mut(LISTENER).pos = V2::new(216.0, 100.0);
    let wall = |a, b| Wall { a, b, height_m: 2.0, thickness_m: 0.1, material: Material::Timber };
    // The screen is part of the common layout. The partition appears during the exercise.
    w.terrain.walls.push(wall(V2::new(206.0, 96.0), V2::new(206.0, 108.0)));
    let record = Arc::new(Mutex::new(Record::default()));
    let speaker = || Box::new(Speaker { case, initial: None, spoke: false }) as Box<dyn Controller>;
    let controllers = vec![speaker(), speaker(), Box::new(Listener(record.clone()))];
    let mut sim = Sim::new(w, rb_sim::default_models(), controllers);
    sim.policy.enabled = false;
    sim.rates.enabled = false;
    let i = sim.w.terrain.add_wall(wall(V2::new(198.0, 104.0), V2::new(202.0, 104.0)));
    while sim.w.t < 2.0 - 1e-9 { sim.step(); }
    if case == Case::Recheck {
        record.lock().unwrap().removed_at = Some(sim.w.t);
        sim.w.terrain.remove_wall(i);
    }
    while sim.w.t < 11.0 - 1e-9 { sim.step(); }
    let mut result = std::mem::take(&mut *record.lock().unwrap());
    result.delivered_at = sim.w.log.events.iter().find_map(|e| match e {
        Event::MsgReceived { receiver: SECOND, addressed: true, reply: Some(reply), t, .. }
            if Some(*reply) == result.reply.map(|(_, r)| r) => Some(*t),
        _ => None,
    });
    result
}

fn json(seed: u64, runs: &[(Case, Record)]) -> String {
    let seconds = |t: Option<f64>| t.map_or("null".into(), |s| format!("{s:.1}"));
    let cases = runs.iter().map(|(case, result)| {
        let accounts = result.reports.at(SITE).map(|a| {
            let source = a.claim.source.map_or("null".into(), |s|
                format!(r#"{{"witness":{},"observed":{:.1}}}"#, s.witness.0, s.observed_at));
            format!(r#"{{"speaker":{},"sent":{:.1},"received":{:.1},"quality":"{:?}","state":"{:?}","source":{source}}}"#,
                a.speaker.0, a.sent_at, a.received_at, a.quality, a.claim.state)
        }).collect::<Vec<_>>().join(",");
        let w = result.reports.witnesses(SITE);
        let reply = result.reply.map_or("null".into(), |(t, r)|
            format!(r#"{{"kind":"{}","at":{t:.1},"delivered":{}}}"#, r.name(), seconds(result.delivered_at)));
        format!(r#"{{"case":"{case:?}","removed":{},"saw_partition":{},"accounts":[{accounts}],"clear":{},"blocked":{},"disputed":{},"reply":{reply}}}"#,
            seconds(result.removed_at), result.saw_partition, w.clear, w.blocked, w.disputed)
    }).collect::<Vec<_>>().join(",");
    // A seed may use all 64 bits, including values beyond the exact integer range of JavaScript.
    format!(r#"{{"schema":1,"build":{},"seed":"{seed}","runs":[{cases}]}}"#, json_str(&crate::build()))
}

fn main(args: &[String]) {
    let (mut seed, mut output) = (None, None);
    let mut args = args[1..].iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--seed" if seed.is_none() => {
                seed = Some(args.next().and_then(|n| n.parse::<u64>().ok()).unwrap_or_else(|| die("expected a numeric seed")));
            }
            "--json" | "--html" if output.is_none() => output = Some(arg.as_str()),
            _ => die(CMD.help),
        }
    }
    let seed = seed.unwrap_or(1);
    let runs = [Case::Retelling, Case::Independent, Case::Recheck].map(|case| (case, run(case, seed)));
    if let Some(mode) = output {
        let data = json(seed, &runs);
        if mode == "--html" {
            let template = include_str!("witnesses.html");
            print!("{}", template.replace("WITNESS_RECORDS", &data.replace('<', r"\u003c")));
        } else { println!("{data}"); }
        return
    }
    println!("# build {} seed {seed}", crate::build());
    for (case, result) in runs {
        println!("{case:?}   listener saw partition = {}", result.saw_partition);
        for a in result.reports.at(SITE) {
            let origin = a.claim.source.map_or_else(|| "source unknown".into(),
                |s| format!("witness {} at {:.1} s", s.witness.0, s.observed_at));
            println!("  {:.1} s  speaker {} sent at {:.1} s   {:?}   {origin}",
                a.received_at, a.speaker.0, a.sent_at, a.claim.state);
        }
        let w = result.reports.witnesses(SITE);
        let reply = result.reply.map_or_else(|| "no reply".into(), |(t, r)| format!("{} at {t:.1} s", r.name()));
        let delivery = result.delivered_at.map_or_else(|| "unconfirmed".into(), |t| format!("heard at {t:.1} s"));
        println!("  named witnesses   blocked={} clear={} disputed={}   {reply}   {delivery}", w.blocked, w.clear, w.disputed);
    }
}
