//! `rb probe --seed N --out ID@T`: a person's beliefs next to the truth at time T.
use super::{Command, Group};
use crate::opts::{experiment, scenarios, sim_opts, usage};

pub const CMD: Command = Command { name: "probe", group: Group::Sim, run: main, help:
"  rb probe  [--seed N] --out ID@T                   a person's beliefs next to the truth at time T
" };

fn main(args: &[String]) {
    let (a, _) = sim_opts(args);
    // rb probe --seed N --out "<person>@<t>": a person's beliefs next to the truth at time t.
    let spec = a.out.clone().unwrap_or_else(|| usage());
    let (who, at) = spec.split_once('@').unwrap_or_else(|| usage());
    let (who, at): (u32, f64) = (who.parse().unwrap(), at.parse().unwrap());
    let sc = &scenarios(&a)[0];
    let e = experiment(&a, sc, a.cfg.seed);
    let mut sim = e.sim(&(sc.terrain)(), true);
    while sim.w.t < at { e.step(&mut sim); }
    let w = &sim.w; let p = w.person(rb_core::PersonId(who));
    println!("t={:.1} {} ({}) at ({:.0},{:.0}) {:?} nerve {:?} supp {:.2} stress {:.2}", w.t, p.name, w.unit(p.unit).name, p.pos.x, p.pos.y, p.posture, p.nerve.state, p.nerve.suppression, p.nerve.stress);
    let (ph, ld) = (&p.physio, &p.kit.load);
    println!("physique: {:?} {:.0} kg, VO2max {:.1} ml/kg/min, W' {:.0} kJ (CP {:.0} W) | load {:.1} kg (equipment {:.1}, role {:.1}, crew ammo {:.1}; {:.1} of his own rounds carried by mates) | fatigue {:.2}, endurance used {:.2}, energy {:.0} kJ",
        p.billet, ph.mass_kg, ph.vo2max, ph.w_prime_kj, rb_sim::physique::cp_w(ph), p.kit.carried_kg, ld.equipment_kg, ld.role_kg, ld.crew_ammo_kg, ld.mates_ammo_kg, ph.fatigue, ph.endurance, ph.energy_kj);
    println!("orders: {:?}", p.belief.orders.iter().map(|o| &o.task).collect::<Vec<_>>());
    println!("threat bearing {:?}, under fire at {:?}", p.belief.threat_bearing, p.belief.under_fire_at);
    for f in &p.belief.friends {
        println!("  friend {:>3} believed ({:.0},{:.0}) {:?} age {:.0} s | truth at ({:.0},{:.0})", f.who.0, f.pos.x, f.pos.y, f.status, w.t - f.at, w.person(f.who).pos.x, w.person(f.who).pos.y);
    }
    for mark in &p.belief.formations {
        println!("  formation {:?} near ({:.0},{:.0}) ±{:.0} m, extent {:.0} m, motion {:?}, side {:?}, age {:.1} s, reported by {:?}",
            mark.size, mark.pos.x, mark.pos.y, mark.err_m, mark.extent_m, mark.motion, mark.side, w.t - mark.observed_at, mark.reported_by);
    }
    for c in &p.belief.contacts {
        if c.key.0 as usize >= w.persons.len() { println!("  contact synth believed ({:.0},{:.0}) ±{:.0} side {:?} visible {} heard_only {}", c.pos.x, c.pos.y, c.err_m, c.side, c.visible, c.heard_only); continue }
        let truth = w.person(rb_core::PersonId(c.key.0));
        println!("  contact {:>3} believed ({:.0},{:.0}) ±{:.0} side {:?} visible {} heard_only {} down {} | truth: {} side {} at ({:.0},{:.0}) err {:.0} m",
            c.key.0, c.pos.x, c.pos.y, c.err_m, c.side, c.visible, c.heard_only, c.down, truth.name, truth.side.0, truth.pos.x, truth.pos.y, truth.pos.dist(c.pos));
    }
}
