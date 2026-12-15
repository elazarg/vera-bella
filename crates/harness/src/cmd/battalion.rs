//! Observer ledgers for the paired medical battalion exercise.
//! Cargo manifests, rosters and undelivered slips never feed the desk.
use super::{Command, Group};
use crate::{build, devtools::die, export::json_str};
use battalion::field::{self, Detail, Exercise};
use rb_sim::battalion::{self, Link, Run, Variant, CLOSE, INITIAL, LOAD, RELIEF, STEP};
use std::fmt::{Display, Write};

pub const CMD: Command = Command {
    name: "battalion",
    group: Group::Sim,
    run: main,
    help: "  rb battalion [--seed N] [--variant NAME]          two-hour medical battalion, JSON ledger
                                                    normal, messengers, no-dispatch, half-fleet, detailed,
                                                    loan (full fleet), half-loan (half fleet)
  rb battalion --variant loan|half-loan --moving    drive the borrowed ambulance on ordinary vehicle ticks
  rb battalion --field CASE [--seed N] [--timetable]  field detachments, HQ, stores and transport together
                                                    reserve, loan, direct, relay, no-dispatch
  rb battalion --compare [--loans]                  original five shifts × seeds 1–32, optionally with
                                                    both loan conditions, one JSON ledger per line
",
};

fn main(args: &[String]) {
    let mut args = args[1..].iter();
    let mut loans = false;
    let mut moving = false;
    let (mut field, mut timetable) = (None, false);
    let (mut seed, mut variant, mut compare) = (None, None, false);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--seed" if seed.is_none() => {
                seed = Some(
                    args.next()
                        .and_then(|s| s.parse::<u64>().ok())
                        .unwrap_or_else(|| die(CMD.help)),
                )
            }
            "--variant" if variant.is_none() => {
                let name = args.next().unwrap_or_else(|| die(CMD.help));
                variant = Some(
                    Variant::ALL
                        .into_iter()
                        .find(|v| v.name() == name)
                        .unwrap_or_else(|| die(CMD.help)),
                );
            }
            "--field" if field.is_none() => {
                let name = args.next().unwrap_or_else(|| die(CMD.help));
                field = Some(
                    Exercise::ALL
                        .into_iter()
                        .find(|x| x.name() == name)
                        .unwrap_or_else(|| die(CMD.help)),
                );
            }
            "--timetable" if !timetable => timetable = true,
            "--moving" if !moving => moving = true,
            "--compare" if !compare => compare = true,
            "--loans" if !loans => loans = true,
            _ => die(CMD.help),
        }
    }
    if let Some(exercise) = field {
        if compare || moving || loans || variant.is_some() {
            die(CMD.help)
        }
        let detail = if timetable {
            Detail::Timetable
        } else {
            Detail::Entity
        };
        let trace = field::run(seed.unwrap_or(1), exercise, detail);
        println!("{}", ledger(&trace.run, false, Some(&trace)));
        return;
    }
    if timetable || (loans && !compare) || (moving && !variant.is_some_and(Variant::lends)) {
        die(CMD.help)
    }
    if compare {
        if seed.is_some() || variant.is_some() {
            die(CMD.help)
        }
        for i in 1..=32 {
            for v in Variant::ALL.into_iter().filter(|v| loans || !v.lends()) {
                println!("{}", ledger(&battalion::run(i, v), false, None));
            }
        }
    } else {
        let (seed, variant) = (seed.unwrap_or(1), variant.unwrap_or(Variant::Normal));
        let r = if moving {
            battalion::run_moving(seed, variant)
        } else {
            battalion::run(seed, variant)
        };
        println!("{}", ledger(&r, moving, None));
    }
}

fn opt(n: Option<impl Display>) -> String {
    n.map_or_else(|| "null".into(), |k| k.to_string())
}

fn array<T>(items: &[T], mut row: impl FnMut(&T) -> String) -> String {
    let mut s = String::from("[");
    for (i, x) in items.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&row(x));
    }
    s.push(']');
    s
}

fn ledger(r: &Run, moving: bool, field: Option<&field::Record>) -> String {
    let mut s = String::new();
    write!(s,r#"{{"build":{},"seed":{},"variant":"{}","step":{STEP},"close":{CLOSE},"relief":{RELIEF},"load":{LOAD},"initial":{INITIAL:?}"#,json_str(&build()),r.world.seed,r.variant.name()).unwrap();
    let units = array(&r.world.units, |u| {
        format!(
            r#"{{"name":{},"parent":{},"level":"{:?}"}}"#,
            json_str(&u.name),
            opt(u.parent.map(|p| p.0)),
            u.echelon
        )
    });
    let people = array(&r.world.persons, |p| {
        format!(
            r#"{{"name":{},"unit":{},"kj":{:.2}}}"#,
            json_str(&p.name),
            p.unit.0,
            p.physio.energy_kj
        )
    });
    let crews = array(&r.crews, |c| {
        format!(
            r#"{{"role":"{:?}","home":{},"members":{:?}}}"#,
            c.role,
            c.home,
            c.members.iter().map(|p| p.0).collect::<Vec<_>>()
        )
    });
    write!(s, r#","units":{units},"people":{people},"crews":{crews}"#).unwrap();
    // Keep the original five ledger formats unchanged.
    if let Some(loan) = &r.loan {
        use battalion::{BORROWER, LENDER, TRANSFER};
        let requests = array(&loan.requests, |q| {
            format!(
                r#"{{"paper":{},"sent":{},"arrived":{}}}"#,
                q.paper,
                q.sent,
                opt(q.arrived)
            )
        });
        write!(s,r#","loan":{{"from":{LENDER},"to":{BORROWER},"travel":{TRANSFER},"requests":{requests},"accepted":{},"crew":{}}}"#,opt(loan.accepted),opt(loan.crew)).unwrap();
    }
    if let Some(j) = &r.journey {
        let legs = array(&j.legs, |l| {
            format!(
                r#"{{"duty":{},"start":{},"to":{},"stopped":{}}}"#,
                l.duty,
                l.start,
                l.to,
                opt(l.stopped.map(|v| format!("{v:.1}")))
            )
        });
        let positions = array(&j.positions, |(t, p)| {
            format!("[{t},{:.2},{:.2}]", p.x, p.y)
        });
        let sites = array(&j.sites, |p| format!("[{},{}]", p.x, p.y));
        write!(s,r#","journey":{{"crew":{},"speed_mps":{},"sites":{sites},"legs":{legs},"positions":{positions}}}"#, j.crew, battalion::SPEED).unwrap();
    } else if moving {
        s.push_str(r#","journey":null"#);
    }
    if let Some(f) = field {
        let places = array(&f.places, |place| {
            let p = place.start;
            let occupants = place
                .vehicle
                .map(|id| {
                    r.world.platforms[id.0 as usize]
                        .crew
                        .iter()
                        .map(|v| v.unwrap().0)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            format!(
                r#"{{"start":[{},{}],"vehicle":{},"seats":{:?}}}"#,
                p.x,
                p.y,
                opt(place.vehicle.map(|v| v.0)),
                occupants
            )
        });
        let legs = array(&f.legs, |l| {
            let points = array(&l.points, |p| format!("[{:.2},{:.2}]", p.x, p.y));
            format!(
                r#"{{"duty":{},"start":{},"to":[{},{}],"stop":{},"points":{points}}}"#,
                l.duty,
                l.start,
                l.to.x,
                l.to.y,
                opt(l.stopped)
            )
        });
        write!(s,r#","field":{{"case":"{}","detail":"{:?}","tick_s":{},"ticks":{},"watches":{:?},"places":{places},"legs":{legs}}}"#,f.exercise.name(),f.detail,r.world.dt,r.world.tick,f.watches).unwrap();
    }
    let reports = array(&r.reports, |p| {
        let a = p.reading;
        let extra = if r.loan.is_some() || field.is_some() {
            format!(
                r#","awaitingRide":{},"promised":{}"#,
                a.awaiting_ride, a.promised
            )
        } else {
            String::new()
        };
        let (channel, runner) = match p.link {
            Link::Radio => ("radio", None),
            Link::Runner(c) => ("runner", Some(c)),
            Link::NoCourier => ("unavailable", None),
        };
        format!(
            r#"{{"company":{},"author":{},"at":{},"stock":{},"waiting":{},"received":{},"channel":"{channel}","runner":{},"arrived":{},"accepted":{}{extra}}}"#,
            a.company,
            p.author.0,
            a.at,
            a.stock,
            a.waiting,
            a.received,
            opt(runner),
            opt(p.arrived),
            p.accepted
        )
    });
    let duties = array(&r.duties, |d| {
        let extra = if r.loan.is_some() || field.is_some() {
            format!(
                r#","office":{},"transferTo":{}"#,
                d.office,
                opt(d.transfer_to)
            )
        } else {
            String::new()
        };
        format!(
            r#"{{"crew":{},"start":{},"turn":{},"end":{},"cases":{:?},"paper":{}{extra}}}"#,
            d.crew,
            d.start,
            opt(d.turn),
            opt(d.end),
            d.cases,
            opt(d.paper)
        )
    });
    let cases = array(&r.cases, |c| {
        format!(r#"{{"company":{},"times":{:?}}}"#, c.company, c.times)
    });
    let frames = array(&r.frames, |f| {
        format!(
            r#"{{"at":{},"stock":{:?},"road":{},"stages":{:?},"papers":{},"onDuty":{},"officer":{}}}"#,
            f.at,
            f.stock,
            f.in_transit,
            f.stages,
            array(&f.papers, |&id| opt(id)),
            f.on_duty,
            f.officer.0
        )
    });
    write!(
        s,
        r#","reports":{reports},"duties":{duties},"cases":{cases},"frames":{frames}}}"#
    )
    .unwrap();
    s
}
