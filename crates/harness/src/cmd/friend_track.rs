//! `rb friend-track [--seed N] [--every S] [--side K] [--fresh S]`: what each man of a side
//! believes of where his comrades are (rb-core `FriendMark`), next to the truth, over time; how
//! the side holds together; who first knew of the enemy and by which sense (docs/32: the jungle
//! patrol, docs/26 "who actually knows where the rest of the patrol is?"). Reads the simulation
//! only; changes no result.
use super::{Command, Group};
use crate::opts::{experiment, own_flag, scenarios, sim_opts_with};
use rb_core::belief::ContactSource;

pub const CMD: Command = Command { name: "friend-track", group: Group::Sim, run: main, help:
"  rb friend-track [--seed N] [--every S] [--side K] per man of side K (default 0) at clock times:
                  [--fresh S]                       comrades believed fresh (mark under S s old,
                                                    default 30), mean and worst error of where
                                                    he believes them; the side's groups (men
                                                    within 20 m chained), its length; the first
                                                    knowledge of the enemy per man and by which
                                                    sense; fratricide hits
" };

const OWN: &[crate::opts::OwnFlag] = &[("--every", true), ("--side", true), ("--fresh", true)];
const LINK_M: f64 = 20.0;

fn clock(t: f64) -> String { format!("{:>2}:{:04.1}", (t / 60.0).floor() as u32, t % 60.0) }

fn main(args: &[String]) {
    let (a, _) = sim_opts_with(args, OWN);
    let num = |k: &str, d: f64| own_flag(&a, k).map_or(d, |s| s.parse().unwrap_or_else(|_| crate::opts::usage()));
    let every = num("--every", 30.0);
    let side = num("--side", 0.0) as u8;
    let fresh = num("--fresh", 30.0);
    let sc = &scenarios(&a)[0];
    let e = experiment(&a, sc, a.cfg.seed);
    let mut sim = e.sim(&(sc.terrain)(), true);
    println!("# friend-track {} seed {} side {side} every {every} s fresh < {fresh} s (errors m; times m:ss)", sc.name, a.cfg.seed);
    println!("# per line: t, man, up/down, comrades known fresh / of the side, mean err (all marks), mean err (fresh), worst err, oldest mark age");
    let ids: Vec<usize> = sim.w.persons.iter().enumerate().filter(|(_, p)| p.side.0 == side).map(|(i, _)| i).collect();
    // first knowledge of the enemy: per man, (time, how)
    let mut first: Vec<Option<(f64, String)>> = vec![None; sim.w.persons.len()];
    let mut next = 0.0;
    let mut summary: Vec<String> = vec![];
    loop {
        let end = e.advance(&mut sim);
        let w = &sim.w;
        for &i in &ids {
            if first[i].is_some() { continue }
            let p = &w.persons[i];
            // an enemy man seen or tracked, or a heard contact not known to be ours (a shot heard
            // with no man to put it on is a synthetic key beyond the persons)
            let enemy = |c: &rb_core::belief::Contact| if (c.key.0 as usize) < w.persons.len() { w.persons[c.key.0 as usize].side != p.side } else { c.side != Some(p.side) };
            if let Some(c) = p.belief.contacts.iter().find(|c| enemy(c)) {
                let how = match c.source { ContactSource::Seen => "seen".to_string(), ContactSource::Heard => "heard (shots)".to_string(), ContactSource::Reported(by) => format!("reported by #{}", by.0) };
                // range to the nearest enemy man, the truth
                let d = w.persons.iter().filter(|q| q.side != p.side).map(|q| q.pos.dist(p.pos)).fold(f64::MAX, f64::min);
                first[i] = Some((w.t, format!("{how}{}, nearest enemy {d:.0} m", if c.heard_only { ", heard only" } else { "" })));
            }
        }
        if w.t + 1e-9 >= next || end.is_some() {
            next += every;
            let up: Vec<usize> = ids.iter().copied().filter(|&i| w.persons[i].can_act()).collect();
            // groups: men up chained within LINK_M
            let mut grp: Vec<usize> = (0..up.len()).collect();
            fn root(g: &mut [usize], mut x: usize) -> usize { while g[x] != x { g[x] = g[g[x]]; x = g[x]; } x }
            for a1 in 0..up.len() { for b1 in a1 + 1..up.len() {
                if w.persons[up[a1]].pos.dist_le(w.persons[up[b1]].pos, LINK_M) { let (ra, rb) = (root(&mut grp, a1), root(&mut grp, b1)); grp[ra] = rb; }
            } }
            let mut sizes = std::collections::BTreeMap::new();
            for k in 0..up.len() { *sizes.entry(root(&mut grp, k)).or_insert(0) += 1; }
            let mut sz: Vec<i32> = sizes.values().copied().collect(); sz.sort_unstable_by(|x, y| y.cmp(x));
            let ys: Vec<f64> = up.iter().map(|&i| w.persons[i].pos.y).collect();
            let len = ys.iter().cloned().fold(f64::MIN, f64::max) - ys.iter().cloned().fold(f64::MAX, f64::min);
            let (mut sf, mut se, mut sfe, mut nf, mut nm) = (0.0, 0.0, 0.0, 0usize, 0usize);
            for &i in &ids {
                let p = &w.persons[i];
                let marks: Vec<_> = p.belief.friends.iter().filter(|f| w.persons[f.who.0 as usize].side == p.side && f.who != p.id).collect();
                let errs: Vec<(f64, f64)> = marks.iter().map(|f| (f.pos.dist(w.persons[f.who.0 as usize].pos), w.t - f.at)).collect();
                let fr: Vec<f64> = errs.iter().filter(|e| e.1 < fresh).map(|e| e.0).collect();
                let mean = |v: &[f64]| if v.is_empty() { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 };
                let all: Vec<f64> = errs.iter().map(|e| e.0).collect();
                let worst = all.iter().cloned().fold(0.0, f64::max);
                let oldest = errs.iter().map(|e| e.1).fold(0.0, f64::max);
                println!("{} #{:<2} {:<16} {} fresh {:>2}/{:<2} err {:>5.1} fresh-err {:>5.1} worst {:>5.1} oldest {:>4.0} s at ({:.0},{:.0})",
                    clock(w.t), p.id.0, format!("{:?}", p.billet), if p.can_act() { "up  " } else { "DOWN" }, fr.len(), ids.len() - 1, mean(&all), mean(&fr), worst, oldest, p.pos.x, p.pos.y);
                if p.can_act() { sf += fr.len() as f64; se += mean(&all); if !fr.is_empty() { sfe += mean(&fr); nf += 1; } nm += 1; }
            }
            let line = format!("{} SIDE {side}: {} up, groups {:?} (chain {LINK_M} m), length {len:.0} m; per man: fresh {:.1} of {}, mean err {:.1} m, fresh-err {:.1} m",
                clock(w.t), up.len(), sz, sf / nm.max(1) as f64, ids.len() - 1, se / nm.max(1) as f64, sfe / nf.max(1) as f64);
            println!("{line}");
            summary.push(line);
        }
        if end.is_some() { break }
    }
    let w = &sim.w;
    println!("# first knowledge of the enemy (side {side})");
    let mut order: Vec<(f64, usize, String)> = ids.iter().filter_map(|&i| first[i].clone().map(|(t, h)| (t, i, h))).collect();
    order.sort_by(|x, y| x.0.total_cmp(&y.0));
    for (t, i, h) in &order { println!("{} #{} {:?}: {h}", clock(*t), i, w.persons[*i].billet); }
    let leader = ids.iter().copied().find(|&i| w.persons[i].billet.traits().leader_echelon.is_some() && w.persons[i].billet.traits().hq && !w.persons[i].billet.traits().assistant_leader);
    if let (Some(l), Some((t0, _, _))) = (leader, order.first()) {
        match &first[l] { Some((t, h)) => println!("# leader #{l} knew {:.1} s after the first man ({h})", t - t0), None => println!("# leader #{l} never knew") }
    }
    println!("# never knew: {:?}", ids.iter().filter(|&&i| first[i].is_none()).collect::<Vec<_>>());
    println!("# summary");
    for s in summary { println!("{s}"); }
}
