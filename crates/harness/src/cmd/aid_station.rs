//! Run a support shift outside the battle tick loop. Output is an event ledger.
use super::{Command, Group};
use crate::{devtools::die, export::json_str};
use rb_sim::aid_station::Station;
use std::fmt::Write;

pub const CMD: Command = Command {
    name: "aid-station",
    group: Group::Sim,
    run: main,
    help: "  rb aid-station [FILE.toml] [--out NEW.json]       unarmed dressing-station exercise, event ledger\n",
};

fn main(args: &[String]) {
    let mut args = args[1..].iter();
    let (mut input, mut output) = (None, None);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--out" if output.is_none() => {
                output = Some(args.next().unwrap_or_else(|| die("missing output path")))
            }
            name if !name.starts_with('-') && input.is_none() => input = Some(name),
            _ => die(CMD.help),
        }
    }
    let text = match input {
        None => include_str!("../../../../data/support/ward-1916.toml").to_string(),
        Some(path) => std::fs::read_to_string(path).unwrap_or_else(|e| die(&e.to_string())),
    };
    let shift = Station::parse(&text).unwrap_or_else(|e| die(&e.to_string()));
    let json = ledger(&shift);
    if let Some(path) = output {
        use std::io::Write;
        std::fs::File::create_new(path)
            .and_then(|mut f| f.write_all(json.as_bytes()))
            .unwrap_or_else(|e| die(&e.to_string()));
    } else {
        print!("{json}")
    }
}

fn ledger(s: &Station) -> String {
    let cases = s.simulate();
    let m = s.summary(&cases);
    let mut out=format!(concat!(
        "{{\"schema\":1,\"title\":{},\"duration\":{},\"config\":{{",
        "\"teams\":{},\"runners\":{},\"clerks\":{},\"orderlies\":{},\"bays\":{},",
        "\"ambulance_interval\":{},\"ambulance_seats\":{},\"phone_down\":{:?},\"passage_closed\":{:?},",
        "\"mud\":{},\"shelter_places\":{},\"phone_seconds\":{},\"runner_seconds\":{},",
        "\"outbound_seconds\":{},\"loaded_seconds\":{},\"mud_delay_seconds\":{},",
        "\"register_seconds\":{},\"service_seconds\":{}}},",
        "\"summary\":{{\"departed\":{},\"waiting_pickup\":{},\"in_transit\":{},\"at_station\":{},",
        "\"sheltered_seconds\":{},\"outside_seconds\":{},\"entrance_delay_seconds\":{}}},\"cases\":["
    ),json_str(&s.title),s.duration,s.teams,s.runners,s.clerks,s.orderlies,s.bays,s.ambulance_interval,
      s.ambulance_seats,s.phone_down,s.passage_closed,s.mud,s.shelter_places,s.phone_seconds,
      s.runner_seconds,s.outbound_seconds,s.loaded_seconds,s.mud_delay_seconds,s.register_seconds,
      s.service_seconds,m.departed,m.waiting_pickup,m.in_transit,m.at_station,m.sheltered_seconds,
      m.outside_seconds,m.entrance_delay_seconds);
    for c in cases {
        if c.id > 1 {
            out.push(',');
        }
        writeln!(
            out,
            concat!(
                "{{\"id\":{},\"arrive\":{},\"report\":{},\"notified\":{},\"channel\":\"{}\",",
                "\"messenger\":{},\"assign\":{},\"team\":{},\"pickup\":{},\"door\":{},\"post\":{},",
                "\"register\":{},\"clerk\":{},\"registered\":{},\"admit\":{},\"bay\":{},",
                "\"orderly\":{},\"ready\":{},\"depart\":{}}}"
            ),
            c.id,
            c.arrive,
            c.report,
            c.notified,
            if c.team == 0 {
                "handover"
            } else if c.messenger == 0 {
                "phone"
            } else {
                "runner"
            },
            c.messenger,
            c.assign,
            c.team,
            c.pickup,
            c.door,
            c.post,
            c.register,
            c.clerk,
            c.registered,
            c.admit,
            c.bay,
            c.orderly,
            c.ready,
            c.depart
        )
        .unwrap();
    }
    out.push_str("]}\n");
    out
}
