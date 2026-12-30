//! Single worker, one experiment per Wasm instance. The host takes checkpoints
//! only between calls. All mutable run state lives in the instance's memory.
//!
//! Two sets of entry points share the instance. `start` and `sample` stream one observation a
//! second of a dismounted scene and drop the event log as they go (render/LIVE.md). `open`,
//! `advance`, `emit` and `restart` run any scenario of any pack with the recorder `rb replay`
//! uses (`Recorder`), keeping the whole log: the host asks for the replay document so far, in
//! the recorded format, as often as it likes (render/LIVE.md, "Any scenario").
use rb_harness::export::replay::{person_record, scene_header, Recorder, ViewerEffects};
use rb_sim::{experiment::Experiment, stats::Outcome, Sim};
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

// The exports keep their plain names only in the WebAssembly build: in a native build (cargo
// test compiles this example too) a plain `open` or `clock` would stand in for the C library's.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn reserve_input(size: usize) -> *mut u8 {
    INPUT.with_borrow_mut(|b| { b.resize(size, 0); b.as_mut_ptr() })
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn output_len() -> usize { OUTPUT.with_borrow(String::len) }

fn output(s: String) -> *const u8 {
    OUTPUT.with_borrow_mut(|b| { *b = s; b.as_ptr() })
}

fn files(it: &mut impl Iterator<Item = &'static str>) -> rb_data::PackFiles {
    let n: usize = it.next().unwrap().parse().unwrap();
    Vec::from_iter((0..n).map(|_| (it.next().unwrap(), it.next().unwrap()))).leak()
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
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

#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn tick_count() -> u32 {
    RUN.with_borrow(|r| r.as_ref().unwrap().sim.w.tick as u32)
}

#[cfg_attr(target_arch = "wasm32", no_mangle)]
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

// ---- Any scenario, in the recorded format (render/LIVE.md, "Any scenario") ----

/// Freed memory is zeroed, so that a copy of the instance's memory holds the live state and
/// zeros, and the difference from the copy taken at the start compresses to little more than
/// what the run has changed.
#[cfg(feature = "zeroing")]
struct Zeroing;
#[cfg(feature = "zeroing")]
unsafe impl std::alloc::GlobalAlloc for Zeroing {
    unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 { std::alloc::System.alloc(l) }
    unsafe fn alloc_zeroed(&self, l: std::alloc::Layout) -> *mut u8 { std::alloc::System.alloc_zeroed(l) }
    unsafe fn dealloc(&self, p: *mut u8, l: std::alloc::Layout) {
        std::ptr::write_bytes(p, 0, l.size());
        std::alloc::System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: std::alloc::Layout, size: usize) -> *mut u8 {
        // (a block the system allocator moves would be left behind as it was)
        let q = std::alloc::System.alloc(std::alloc::Layout::from_size_align_unchecked(size, l.align()));
        if !q.is_null() {
            std::ptr::copy_nonoverlapping(p, q, l.size().min(size));
            self.dealloc(p, l);
        }
        q
    }
}
#[cfg(feature = "zeroing")]
#[global_allocator]
static ALLOCATOR: Zeroing = Zeroing;

// Each Wasm memory.grow can retire a host ArrayBuffer. On dense runs
// growing 64 KiB at a time this can cost more than the perception pass.
// When the system allocator actually grows, offer it a little spare
// capacity. No roster estimate, additional heap, or change to live data.
// Checkpoint publishing with zeroing keeps its own allocator above.
#[cfg(all(target_arch = "wasm32", not(feature = "zeroing")))]
mod growth {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::arch::wasm32::memory_size;

    struct Buffered;
    #[global_allocator]
    static ALLOCATOR: Buffered = Buffered;

    #[inline]
    fn with_room(allocate: impl FnOnce() -> *mut u8) -> *mut u8 {
        let before = memory_size::<0>();
        let ptr = allocate();
        let pages = memory_size::<0>();
        if pages > before && pages >= 64 && pages < 49152 && !ptr.is_null() {
            // Between 512 KiB and 64 MiB. Failure is harmless. System
            // bypasses this wrapper, so the hint cannot recurse.
            if let Ok(layout) = Layout::from_size_align((pages / 8).min(1024) << 16, 8) {
                // SAFETY: a nonzero layout, released unchanged on success.
                unsafe {
                    let spare = System.alloc(layout);
                    std::hint::black_box(spare);
                    if !spare.is_null() { System.dealloc(spare, layout); }
                }
            }
        }
        ptr
    }

    // SAFETY: all pointers, sizes and layouts pass through to the same
    // system allocator unchanged. The spare allocation never escapes.
    unsafe impl GlobalAlloc for Buffered {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 { with_room(|| unsafe { System.alloc(l) }) }
        unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 { with_room(|| unsafe { System.alloc_zeroed(l) }) }
        unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
            with_room(|| unsafe { System.realloc(p, l, n) })
        }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) { unsafe { System.dealloc(p, l) } }
    }
}

struct Live {
    experiment: Experiment,
    sim: Sim,
    recorder: Recorder,
    seed: u64,
    /// Where the recorder's window begins, s.
    window: f64,
    outcome: Option<Outcome>,
}

thread_local! {
    static LIVE: RefCell<Option<Live>> = const { RefCell::new(None) };
    static FAILURE: RefCell<String> = const { RefCell::new(String::new()) };
}

/// A panic's message, for the host to read after the trap (`failure`).
fn report_panics() {
    std::panic::set_hook(Box::new(|info| FAILURE.with_borrow_mut(|f| *f = info.to_string())));
}

/// What the last panic said ("" if none): the instance is unusable after one.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn failure() -> *const u8 { output(FAILURE.with_borrow(String::clone)) }

/// Read the input: the pack's id, the arguments (their number, then each), the packs (their
/// number; each its id and files, a base before the pack that names it). Every pack given is
/// installed as the built-in pack of its id; a pack that is not a built-in one is read from its
/// files. Returns the selected pack and the arguments.
fn load() -> (&'static rb_data::Pack, Vec<String>) {
    report_panics();
    let bytes = INPUT.take().leak();
    let mut fields = std::str::from_utf8(bytes).unwrap().split('\0');
    let id = fields.next().unwrap();
    let n: usize = fields.next().unwrap().parse().unwrap();
    let args: Vec<String> = (0..n).map(|_| fields.next().unwrap().to_string()).collect();
    let n: usize = fields.next().unwrap().parse().unwrap();
    let packs: &'static [(&'static str, rb_data::PackFiles)] = Vec::from_iter((0..n).map(|_| (fields.next().unwrap(), files(&mut fields)))).leak();
    rb_data::embed(packs);
    let pack: &'static rb_data::Pack = match rb_data::builtin(id) {
        Some(p) => p,
        None => {
            let files = packs.iter().find(|p| p.0 == id).unwrap_or_else(|| panic!("pack {id}: its files were not given")).1;
            Box::leak(Box::new(rb_data::Pack::from_files(files).unwrap_or_else(|e| panic!("pack {id}: {e}"))))
        }
    };
    rb_sim::pack::select(pack).unwrap_or_else(|e| panic!("pack {id}: {e}"));
    (pack, args)
}

/// The gallery's runs of the pack given (`rb_harness::cmd::gallery::shelf_json`).
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn shelf() -> *const u8 {
    let (pack, _) = load();
    let (scenarios, errors) = rb_sim::scenario::of_pack(pack);
    assert!(errors.is_empty(), "pack {}: {}", pack.id, errors.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("; "));
    output(rb_harness::cmd::gallery::shelf_json(&scenarios))
}

/// Begin the run the arguments name (as `rb replay` takes them), with its first sample taken
/// at the start. Returns what the host needs to know of it.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn open() -> *const u8 {
    rb_sim::kernel::par::with_threads(1, || {
        assert!(LIVE.with_borrow(Option::is_none));
        let (pack, args) = load();
        let mut opt = rb_harness::opts::parse(&args).0;
        opt.no_legacy = true;
        opt.thin = 0.0;
        let sc = rb_sim::scenario::of_pack(pack).0.into_iter().find(|s| s.name == opt.scenario).unwrap_or_else(|| panic!("no scenario {} in pack {}", opt.scenario, pack.id));
        let seed = opt.cfg.seed;
        let experiment = rb_harness::opts::experiment(&opt, &sc, seed);
        let sim = experiment.sim(&(sc.terrain)(), true);
        let mut recorder = Recorder::new(&opt, &experiment, &sim, sc.name, sc.summary);
        // At about 768 people even a single mutual sighting between
        // half of them produces more than a 6 MiB window of raw rows.
        if sim.w.persons.len() >= 768 { recorder.index_observers(); }
        recorder.start(&sim);
        let info = format!("{{\"scenario\":\"{}\",\"pack\":\"{}\",\"pack_hash\":\"{}\",\"build\":\"{}\",\"persons\":{},\"vehicles\":{},\"limit_s\":{},\"hz\":{}}}",
            sc.name, pack.id, pack.hash_hex(), rb_harness::BUILD_ID, sim.w.persons.len(), sim.w.platforms.len(), opt.cfg.time_limit_s, opt.hz);
        LIVE.replace(Some(Live { experiment, sim, recorder, seed, window: 0.0, outcome: None }));
        output(info)
    })
}

/// Simulate up to `seconds` more. 1 once the run has ended, else 0.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn advance(seconds: u32) -> u32 {
    rb_sim::kernel::par::with_threads(1, || LIVE.with_borrow_mut(|slot| {
        let r = slot.as_mut().unwrap();
        if r.outcome.is_some() { return 1 }
        for _ in 0..seconds as u64 * rb_sim::experiment::ticks_per_s(&r.sim) {
            let end = r.experiment.advance(&mut r.sim);
            if let Some(outcome) = r.recorder.observe(&r.sim, end) {
                r.outcome = Some(outcome);
                return 1
            }
        }
        0
    }))
}

/// The simulation's time, s.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn clock() -> f64 { LIVE.with_borrow(|r| r.as_ref().unwrap().sim.w.t) }

/// The simulation's tick (a restored copy is checked against it).
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn ticks() -> u32 { LIVE.with_borrow(|r| r.as_ref().unwrap().sim.w.tick as u32) }

/// Where the recorder's window begins, s.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn window() -> f64 { LIVE.with_borrow(|r| r.as_ref().unwrap().window) }

/// Roughly the bytes the recorder holds for its window.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn held() -> usize { LIVE.with_borrow(|r| r.as_ref().unwrap().recorder.held()) }

/// The replay document of the window so far (render/SCHEMA.md), the recording left as it is.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn emit() -> *const u8 {
    // The host reads the output before its next call. Free the old
    // document before assembling its replacement on the same heap.
    drop(OUTPUT.take());
    LIVE.with_borrow(|r| {
        let r = r.as_ref().unwrap();
        output(r.recorder.emit(&r.sim, &r.outcome.map_or(String::new(), |o| format!("{o:?}"))))
    })
}

/// Begin a new window at the current time.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn restart() {
    drop(OUTPUT.take());
    LIVE.with_borrow_mut(|slot| {
        let r = slot.as_mut().unwrap();
        r.recorder.restart_in_place(&r.experiment, &r.sim);
        r.window = r.sim.w.t;
    })
}

/// The run's outcome, duration and sides, as its gallery entry gives them, once it has ended.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub extern "C" fn result() -> *const u8 {
    LIVE.with_borrow(|r| {
        let r = r.as_ref().unwrap();
        output(rb_harness::cmd::gallery::result_json(&r.sim, r.outcome.expect("the run has ended"), r.seed))
    })
}
