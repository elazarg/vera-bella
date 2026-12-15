//! Four mornings of civilian post. Publish the decision tree produced by Rust
//! so the offline game and the comparison use exactly the same queue rules.
use super::{Command, Group};
use crate::{devtools::die, export::json_str};
use rb_sim::post::{self, Allocation, Conditions, Shift, CHOICES, CONDITIONS, WAVES};
use std::fmt::Write;

pub const CMD: Command = Command {
    name: "pigeon-post", group: Group::Sim, run: main,
    help: "  rb pigeon-post --html|--json [--seed N]         Paris post, four playable shifts from seed N\n          or --compare                            compare two clerks over 1,024 paired shifts\n",
};

fn main(args: &[String]) {
    let mut args = args[1..].iter();
    let (mut mode, mut seed) = (None, None);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--html" | "--json" | "--compare" if mode.is_none() => mode = Some(a.as_str()),
            "--seed" if seed.is_none() => {
                seed = Some(
                    args.next()
                        .and_then(|s| s.parse::<u64>().ok())
                        .unwrap_or_else(|| die(CMD.help)),
                )
            }
            _ => die(CMD.help),
        }
    }
    match mode {
        Some("--compare") if seed.is_none() => compare(),
        Some("--json") => println!("{}", book(seed.unwrap_or(1))),
        Some("--html") => {
            let data = book(seed.unwrap_or(1)).replace('<', r"\u003c");
            print!(
                "{}",
                include_str!("pigeon_post.html").replace("POST_LEDGER", &data)
            );
        }
        _ => die(CMD.help),
    }
}

fn compare() {
    const N: u64 = 1024;
    println!("# build {}   seeds 1..={N}", crate::BUILD_ID);
    println!("condition  even_mean  earliest_mean  all_three_even  all_three_earliest  no_returns  earliest_wins  ties  earliest_losses  difference  paired_se");
    for condition in CONDITIONS {
        let (mut totals, mut complete, mut outcomes) = ([0; 2], [0; 2], [0; 3]);
        let (mut squares, mut empty) = (0.0, 0);
        for seed in 1..=N {
            let shift = Shift::new(seed, condition);
            let even = shift.play(|_, _| Allocation::Even);
            if even
                .flights
                .iter()
                .all(|f| f.arrival.is_none_or(|t| t > post::END))
            {
                empty += 1;
            }
            let scores = [even.on_time(), shift.play(post::earliest).on_time()];
            for (i, s) in scores.into_iter().enumerate() {
                totals[i] += s;
                if s == 3 {
                    complete[i] += 1;
                }
            }
            let diff = scores[1] as f64 - scores[0] as f64;
            squares += diff * diff;
            outcomes[if diff > 0.0 {
                0
            } else if diff == 0.0 {
                1
            } else {
                2
            }] += 1;
        }
        let n = N as f64;
        let [even, early] = totals.map(|v| v as f64 / n);
        let diff = early - even;
        let se = ((squares / n - diff * diff) / (n - 1.0)).sqrt();
        println!("{condition:?}  {even:.4}  {early:.4}  {}/{N}  {}/{N}  {empty}  {}  {}  {}  {diff:+.4}  {se:.4}",
            complete[0],complete[1],outcomes[0],outcomes[1],outcomes[2]);
    }
}

fn book(seed: u64) -> String {
    let copies = std::array::from_fn::<_, WAVES, _>(|day| CHOICES.map(|c| post::copies(day, c)));
    let mut out = format!(
        r#"{{"schema":1,"build":{},"copies":{copies:?},"deadlines":{:?},"end":{},"shifts":["#,
        json_str(crate::BUILD_ID),
        post::DEADLINES,
        post::END
    );
    for i in 0..4 {
        if i > 0 {
            out.push(',');
        }
        let s = seed.wrapping_add(i);
        write!(out, r#"{{"seed":"{s}","conditions":["#).unwrap();
        for (j, condition) in CONDITIONS.into_iter().enumerate() {
            if j > 0 {
                out.push(',');
            }
            condition_book(&mut out, s, condition);
        }
        out.push_str("]}");
    }
    out.push_str("]}");
    out
}

fn condition_book(out: &mut String, seed: u64, condition: Conditions) {
    let shift = Shift::new(seed, condition);
    let manifests = CHOICES.map(|choice| shift.play(|_, _| choice));
    write!(out, r#"{{"name":"{condition:?}","birds":["#).unwrap();
    // The same birds and loft times apply in every branch. The last four
    // columns identify the film carried under each of the four assignments.
    let minute = |m: Option<u32>| m.map_or("null".into(), |t| t.to_string());
    for (i, f) in manifests[0].flights.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let packages = manifests.each_ref().map(|m| m.flights[i].bundle);
        write!(
            out,
            "[{},{},{},{},{packages:?}]",
            f.bird,
            f.release,
            minute(f.arrival),
            minute(f.logged)
        )
        .unwrap();
    }
    out.push_str(r#"],"plans":["#);
    // Day one is the least significant digit. During play the selected
    // prefix can use any suffix, since later choices cannot change its receipts.
    for plan in 0..CHOICES.len().pow(WAVES as u32) {
        if plan > 0 {
            out.push(',');
        }
        let ledger =
            shift.play(|day, _| CHOICES[plan / CHOICES.len().pow(day as u32) % CHOICES.len()]);
        let notices = std::array::from_fn::<_, WAVES, _>(|i| {
            ledger
                .confirmed(i + 1)
                .into_iter()
                .enumerate()
                .map(|(j, yes)| (yes as u8) << j)
                .sum::<u8>()
        });
        write!(out, "[{notices:?},{}", ledger.on_time()).unwrap();
        for d in ledger.first {
            match d {
                None => out.push_str(",null"),
                Some(d) => write!(
                    out,
                    ",[{},{},{},{},{},{}]",
                    d.bird, d.logged, d.desk_start, d.copied, d.left, d.delivered
                )
                .unwrap(),
            }
        }
        out.push(']');
    }
    out.push_str("]}");
}
