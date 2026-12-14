//! Many scenarios' seeds in one pool of worker threads (`rb validate`). Running the scenarios
//! one after another leaves cores idle at the end of each (the last, longest runs of a scenario
//! while the others wait); one pool, heaviest scenarios first, keeps every core busy to the
//! end. A run depends only on its scenario, seed and options (P7), so the results are those of
//! `batch_sc` scenario by scenario.
use rb_sim::scenario::Scenario;
use rb_sim::stats::RunSummary;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Worker threads for the parallel commands (batch, validate, gallery, drill, facing,
/// fingerprint, xab): `$RB_THREADS` if set, else the cores this process may use (which honours
/// a CPU affinity mask, e.g. `taskset` or a job of `tools/rbq`; docs/08-dev-loop.md).
///
/// Calling it declares this process a pool of runs: each run then uses one thread inside, here
/// and in the child processes started after (`rb_sim::kernel::par`, the thread rule: workers x
/// threads per run <= the job's cpus). A single run (`rb run`, `rb scale`) never calls it and
/// uses all of them inside.
pub(crate) fn threads() -> usize {
    rb_sim::kernel::par::declare_pool();
    std::env::var("RB_THREADS").ok().and_then(|v| v.parse().ok()).filter(|&n: &usize| n > 0)
        .unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4))
}

/// Finish each job on its worker before retaining results in scenario and seed
/// order. In validation this bounds the number of live tracks by the pool size.
pub(crate) fn batch_many<T: Send>(
    scs: &[Scenario], opts: &[super::Opts], finish: impl Fn(usize, RunSummary) -> T + Sync,
) -> Vec<Vec<T>> {
    assert_eq!(scs.len(), opts.len());
    let threads = threads();
    let terrains: Vec<_> = scs.iter().map(|sc| (sc.terrain)()).collect();
    // Heaviest first, by the number of men (a cost estimate; any order gives the same results).
    let men: Vec<usize> = scs.iter().zip(&terrains).zip(opts).map(|((sc, t), o)| super::experiment(o, sc, o.seed0).sim(t, false).w.persons.len()).collect();
    let mut order: Vec<usize> = (0..scs.len()).collect();
    order.sort_by_key(|&s| std::cmp::Reverse(men[s]));
    let jobs: Vec<(usize, u64)> = order.iter().flat_map(|&s| (0..opts[s].runs as u64).map(move |i| (s, opts[s].seed0 + i))).collect();
    let next = AtomicUsize::new(0);
    let results: Vec<Mutex<Vec<(u64, T)>>> = scs.iter().map(|_| Mutex::new(vec![])).collect();
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(&(sc, seed)) = jobs.get(i) else { break };
                let (_, r) = super::experiment(&opts[sc], &scs[sc], seed).run(&terrains[sc], false, false);
                let result = finish(sc, r);
                results[sc].lock().unwrap().push((seed, result));
                if (i + 1).is_multiple_of(50) { eprint!("."); }
            });
        }
    });
    eprintln!();
    results.into_iter().map(|m| {
        let mut v = m.into_inner().unwrap();
        v.sort_by_key(|r| r.0);
        v.into_iter().map(|(_, x)| x).collect()
    }).collect()
}
