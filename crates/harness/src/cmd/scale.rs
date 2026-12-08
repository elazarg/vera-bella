//! `rb scale`: P9 scale test, a battalion or regiment marching out of contact.
use super::{Command, Group};
use crate::{build, mem, opts::sim_opts};

pub const CMD: Command = Command { name: "scale", group: Group::Sim, run: main, help:
"  rb scale  [--platoons N] [--minutes M] [--no-lod] synthetic march out of contact: N US rifle platoons
                                                    (9 = battalion, 27 = regiment), real-time factor
" };

fn main(args: &[String]) {
    let (a, _) = sim_opts(args);
    // P9 scale test: a battalion or regiment marching out of contact (no enemy). Every
    // platoon walks straight ahead in wedges; the map is long enough to keep marching.
    println!("# build {}", build());
    let sim_s = a.minutes * 60.0;
    use rb_sim::scenarios::era1944::march::{march_extent, march_terrain_sized, march_world};
    let (wm, dm) = march_extent(a.platoons, sim_s * 1.6 + 600.0);
    let terrain = march_terrain_sized(wm, dm, 8.0);
    let w = march_world(&a.cfg, &terrain, a.platoons);
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
    sim.policy.enabled = !a.no_lod;
    if a.profile { sim.prof = Some(Box::default()); }
    let (men, units) = (sim.w.persons.len(), sim.w.units.len());
    let start = std::time::Instant::now();
    let mut lap = (start, 0.0);
    while sim.w.t < sim_s - 1e-9 {
        sim.step();
        if sim.w.tick % 3000 == 0 && !a.quiet {
            let now = std::time::Instant::now();
            let coarse = sim.w.units.iter().filter(|u| u.fidelity == rb_core::org::Fidelity::Element).count();
            println!("  t {:5.0} s  elements {coarse:3}/{units}  last 5 min {:7.0}x real time", sim.w.t, (sim.w.t - lap.1) / (now - lap.0).as_secs_f64().max(1e-9));
            lap = (now, sim.w.t);
        }
    }
    let wall = start.elapsed().as_secs_f64();
    println!("== scale: {} platoons, {men} men in {units} units, map {:.1} × {:.1} km, lod {}", a.platoons, wm / 1000.0, dm / 1000.0, !a.no_lod);
    println!("  simulated {:.0} s in {wall:.2} s wall: {:.0}x real time on one core ({:.2} µs per man-second)", sim.w.t, sim.w.t / wall, 1e6 * wall / (sim.w.t * men as f64));
    println!("  memory: {}", mem::peak_rss());
    println!("  element share {:.1} % of man-seconds; coarsenings {}; refinements: {}", 100.0 * sim.lod.element_man_s / (sim.w.t * men as f64), sim.lod.coarsened,
        sim.lod.refined.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "));
    if let Some(p) = &sim.prof { print!("{}", p.report(sim.w.t, men)); }
}
