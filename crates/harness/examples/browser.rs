//! Single worker, one experiment per Wasm instance. The host takes checkpoints
//! only between calls. All mutable run state lives in the instance's memory.
use rb_harness::export::replay::{person_record, scene_header, ViewerEffects};
use rb_sim::{experiment::Experiment, Sim};
use std::cell::RefCell;
use std::fmt::Write;

struct Run {
    experiment: Experiment,
    sim: Sim,
    done: bool,
}

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
    static RUN: RefCell<Option<Run>> = const { RefCell::new(None) };
}

#[no_mangle]
pub extern "C" fn reserve_input(size: usize) -> *mut u8 {
    INPUT.with_borrow_mut(|b| { b.resize(size, 0); b.as_mut_ptr() })
}

#[no_mangle]
pub extern "C" fn output_len() -> usize { OUTPUT.with_borrow(String::len) }

fn output(s: String) -> *const u8 {
    OUTPUT.with_borrow_mut(|b| { *b = s; b.as_ptr() })
}

fn files(it: &mut impl Iterator<Item = &'static str>) -> rb_data::PackFiles {
    let n: usize = it.next().unwrap().parse().unwrap();
    Vec::from_iter((0..n).map(|_| (it.next().unwrap(), it.next().unwrap()))).leak()
}

#[no_mangle]
pub extern "C" fn start(seed: u32, limit: u32) -> *const u8 {
    rb_sim::kernel::par::with_threads(1, || {
        assert!(RUN.with_borrow(Option::is_none));
        // Pack files have instance lifetime, just like the CLI's embedded packs.
        let bytes = INPUT.take().leak();
        let mut fields = std::str::from_utf8(bytes).unwrap().split('\0');
        let name = fields.next().unwrap();
        let base = fields.next().unwrap();
        rb_data::embed(Box::leak(Box::new([(base, files(&mut fields))])));
        let pack = Box::leak(Box::new(rb_data::Pack::from_files(files(&mut fields)).unwrap()));
        rb_sim::pack::select(pack).unwrap();
        let (scenarios, errors) = rb_sim::scenario_data::load(pack);
        assert!(errors.is_empty());
        let mut sc = scenarios.into_iter().find(|s| s.name == name).unwrap();
        rb_sim::scenario::assign_physique(&mut sc);
        let mut opt = rb_harness::opts::parse(&[]).0;
        opt.scenario = name.into();
        opt.cfg.seed = seed.into();
        opt.cfg.time_limit_s = limit.into();
        opt.no_legacy = true;
        opt.hz = 1;
        let experiment = rb_harness::opts::experiment(&opt, &sc, seed.into());
        let sim = experiment.sim(&(sc.terrain)(), true);
        let mut header = scene_header(&opt, &experiment, &sim);
        header.push('}');
        RUN.replace(Some(Run { experiment, sim, done: false }));
        output(header)
    })
}

#[no_mangle]
pub extern "C" fn tick_count() -> u32 {
    RUN.with_borrow(|r| r.as_ref().unwrap().sim.w.tick as u32)
}

#[no_mangle]
pub extern "C" fn sample(step: bool) -> *const u8 {
    rb_sim::kernel::par::with_threads(1, || RUN.with_borrow_mut(|slot| {
        let r = slot.as_mut().unwrap();
        assert!(!r.done);
        let mut outcome = None;
        let from = r.sim.w.log.events.len();
        if step {
            for _ in 0..rb_sim::experiment::ticks_per_s(&r.sim) {
                outcome = r.experiment.advance(&mut r.sim);
                if outcome.is_some() { break }
            }
        }
        let w = &r.sim.w;
        let mut s = format!("{{\"t\":{},\"p\":[", w.t);
        for (i,p) in w.persons.iter().enumerate() {
            let [x,y,f,k,a] = person_record(w, p);
            if i > 0 { s.push(','); }
            write!(s, "{i},{x},{y},{f},{k},{a}").unwrap();
        }
        s.push(']');
        ViewerEffects::append_sample(&w.log.events[from..], &mut s);
        s.push_str(",\"k\":[");
        for (i,c) in w.smoke.iter().enumerate() {
            if i > 0 { s.push(','); }
            let id = (c.born * 10.).round() as i64 * 1000 + c.source.map(|x| x.0 as i64).unwrap_or(999);
            write!(s, "{id},{:.1},{:.1},{:.1},{:.1},{:.1},{}", c.pos.x, c.pos.y, c.sigma_m, c.height_m, c.centre_depth, c.kind as u8).unwrap();
        }
        s.push_str("],\"L\":[");
        for i in 0..w.units.len() {
            if i > 0 { s.push(','); }
            let who = r.sim.acting_leader(rb_core::UnitId(i as u32)).map_or(-1, |m| m.0 as i64);
            write!(s, "{i},{who}").unwrap();
        }
        s.push(']');
        if let Some(o) = outcome {
            r.done = true;
            write!(s, ",\"end\":\"{o:?}\"").unwrap();
        }
        s.push('}');
        if step { r.sim.discard_displayed_events(); }
        output(s)
    }))
}
