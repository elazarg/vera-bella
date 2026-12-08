//! Deterministic parallelism inside one run (docs/09 WP 1.4), with `std::thread::scope` only.
//!
//! Work is cut into fixed chunks (of persons, in index order) whose size does not depend on
//! the thread count; each chunk reads only state shared immutably by all and writes only its
//! own persons' outputs, and what chunks return is merged in chunk order. So results are the
//! same bit for bit whatever the number of threads (`rb fingerprint` checks it).
//!
//! **Thread rule** (one run must not oversubscribe the cores a job was given):
//! - `RB_SIM_THREADS=N` sets the threads of every run of the process (and its children).
//! - A process that runs a pool of runs (batch, validate, gallery, fingerprint ...: the harness
//!   calls `declare_pool` when it sizes its pool from `RB_THREADS`) gives each run one thread,
//!   and sets `RB_SIM_THREADS=1` for the child processes it starts: pool workers x inner
//!   threads <= the job's cpus.
//! - A run on any thread but the process's main thread (a pool worker, a test) uses one.
//! - Otherwise (a single run: `rb run`, `rb scale`), `RB_THREADS` if set, else the cores the
//!   process may use (`available_parallelism`, which honours an affinity mask such as a
//!   `tools/rbq` job's): the same convention as the harness `pool::threads()`.
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static POOL: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// Override for this thread (`with_threads`; 0: none).
    static FORCE: Cell<usize> = const { Cell::new(0) };
}

fn env_threads(var: &str) -> Option<usize> { std::env::var(var).ok().and_then(|v| v.trim().parse().ok()).filter(|&n: &usize| n > 0) }

/// This process runs a pool of runs: each run, here and in the child processes it starts,
/// uses one thread. Call before starting the pool's threads (it sets an environment variable).
pub fn declare_pool() {
    if POOL.swap(true, Ordering::Relaxed) { return }
    if std::env::var_os("RB_SIM_THREADS").is_none() { std::env::set_var("RB_SIM_THREADS", "1"); }
}

/// Threads a run on the calling thread uses (see the module doc for the rule).
pub fn threads() -> usize {
    let f = FORCE.with(|c| c.get());
    if f > 0 { return f }
    if let Some(n) = env_threads("RB_SIM_THREADS") { return n }
    if POOL.load(Ordering::Relaxed) || std::thread::current().name() != Some("main") { return 1 }
    env_threads("RB_THREADS").unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1))
}

/// Men (due persons, say) per thread below which another thread costs more than it saves:
/// a phase is spread over at most `items / PER_THREAD` threads (thread start-up is some tens
/// of microseconds; a man's step a few to a hundred). Results do not depend on it.
pub const PER_THREAD: usize = 64;

/// Threads for a phase over `items` units of work (`threads()`, at most one per PER_THREAD).
/// `items` may be counted only up to `threads() * PER_THREAD`.
pub fn threads_for(items: usize) -> usize {
    let f = FORCE.with(|c| c.get());
    if f > 0 { return f }
    threads().min(items / PER_THREAD).max(1)
}

/// Run `f` with `threads()` and `threads_for` forced to `n` on this thread (tests, benchmarks).
pub fn with_threads<R>(n: usize, f: impl FnOnce() -> R) -> R {
    let old = FORCE.with(|c| c.replace(n));
    let r = f();
    FORCE.with(|c| c.set(old));
    r
}

/// Apply `f` to every item of `items` on `scratch.len()` threads (each thread owns one scratch;
/// the calling thread works too), and return the results in item order. With one scratch, or
/// at most one item, everything runs on the calling thread, in order.
pub fn map<I, S, R, F>(scratch: &mut [S], items: I, f: F) -> Vec<R>
where
    I: Iterator + Send,
    I::Item: Send,
    S: Send,
    R: Send,
    F: Fn(&mut S, I::Item) -> R + Sync,
{
    let items = items;
    if scratch.len() <= 1 || matches!(items.size_hint().1, Some(0 | 1)) {
        let s = &mut scratch[0];
        return items.map(|x| f(s, x)).collect();
    }
    let queue = Mutex::new(items.enumerate());
    let work = |s: &mut S| {
        let mut done = Vec::new();
        loop {
            let next = queue.lock().unwrap().next();
            let Some((i, x)) = next else { break };
            done.push((i, f(s, x)));
        }
        done
    };
    let (first, rest) = scratch.split_first_mut().unwrap();
    let mut all: Vec<(usize, R)> = std::thread::scope(|sc| {
        let hs: Vec<_> = rest.iter_mut().map(|s| sc.spawn(|| work(s))).collect();
        let mut all = work(first);
        for h in hs { all.extend(h.join().unwrap()); }
        all
    });
    all.sort_unstable_by_key(|x| x.0);
    all.into_iter().map(|x| x.1).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn map_keeps_order() {
        for n in 1..5 {
            let mut sc = vec![0u64; n];
            let mut v: Vec<u64> = (0..1000).collect();
            let r = super::map(&mut sc, v.chunks_mut(7), |s, c| { *s += 1; for x in c.iter_mut() { *x *= 2; } c[0] });
            assert_eq!(r, (0..1000u64).step_by(7).map(|x| 2 * x).collect::<Vec<_>>());
            assert!(v.iter().enumerate().all(|(i, &x)| x == 2 * i as u64));
            assert_eq!(sc.iter().sum::<u64>(), r.len() as u64);
        }
    }
}
