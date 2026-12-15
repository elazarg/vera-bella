//! Exercise assumptions live here, outside the transfer engine.
//! Draws are observer inputs. The event fields stop at the observation limit.
use crate::{build, export::json_str};
use rb_sim::embark::{
    watch::{Mode, Run, Watch},
    Shift,
};
use std::fmt::Write;

const WATCH: Watch = Watch {
    teams: 2,
    relief: 10800,
    delay: [15, 90],
};

fn opt(v: Option<impl ToString>) -> String {
    v.map_or_else(|| "null".into(), |n| n.to_string())
}

fn ledger(s: &mut String, r: &Run) {
    let l = &r.ledger;
    let observed = |t| opt((t <= l.end).then_some(t));
    write!(s, r#","end":{},"people":{},"counts":{:?},"shore_person_s":{},"berth_boat_s":{},"queue_boat_s":{}"#,
        l.end, l.people, l.counts, l.shore_person_s, l.berth_boat_s, r.queue_boat_s).unwrap();
    s.push_str(r#","offshore":["#);
    for (i, &[start, delivery, back]) in l.offshore.iter().enumerate() {
        if i > 0 {
            s.push(',')
        }
        write!(s, "[{start},{},{}]", observed(delivery), observed(back)).unwrap();
    }
    s.push_str(r#"],"slips":["#);
    for (i, p) in r.slips.iter().enumerate() {
        if i > 0 {
            s.push(',')
        }
        write!(s,r#"{{"team":{},"serial":{},"sent":{},"poll":{},"arrived":{},"reader":{},"accepted":{}}}"#,
            p.team,p.serial,p.sent,p.poll,opt(p.arrived),opt(p.reader),p.accepted).unwrap();
    }
    s.push_str(r#"],"boats":["#);
    for (i, b) in r.requests.iter().enumerate() {
        if i > 0 {
            s.push(',')
        }
        let a = &b.input;
        write!(
            s,
            r#"{{"boat":{},"number":{},"launch":{},"beach":{},"inputs":[{},{:?},{},{}],"call":"#,
            a.boat,
            b.number,
            a.launch,
            observed(a.beach),
            a.beach - a.launch,
            a.seats,
            a.back,
            a.handoff
        )
        .unwrap();
        if let Some(c) = &b.call {
            let t = &l.trips[c.trip];
            let n = t.boarded.partition_point(|&at| at <= l.end);
            write!(s, r#"{{"at":{},"officer":{},"team":{},"serial":{},"paper":{},"load":{},"boarded":{:?},"alongside":{},"start":{},"handoff":{}}}"#,
                c.at,c.officer,c.team,c.serial,c.paper,c.trip,&t.boarded[..n],observed(t.alongside),observed(t.start),observed(t.handoff)).unwrap();
        } else {
            s.push_str("null");
        }
        s.push('}');
    }
    s.push_str("]}");
}

pub(super) fn compare(shift: &Shift) -> String {
    let mut s = format!(
        r#"{{"schema":"shore-1","build":{},"teams":{},"relief":{},"delay":{:?},"runs":["#,
        json_str(&build()),
        WATCH.teams,
        WATCH.relief,
        WATCH.delay
    );
    for seed in 1..=64 {
        for mode in Mode::ALL {
            if seed != 1 || mode != Mode::Direct {
                s.push(',')
            }
            write!(s, r#"{{"seed":{seed},"mode":"{}""#, mode.name()).unwrap();
            ledger(&mut s, &WATCH.run(shift, seed, mode));
        }
    }
    s.push_str("]}\n");
    s
}
