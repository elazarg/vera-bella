# 08 — The development loop: commands, costs, and how to prove a change

Status: December 2026. For the agents (and people) who edit, build, test and compare. With
several agents at work, run builds, tests and simulations through the queue (§0). The tools
are in `tools/` and in `rb` (`crates/harness/src/cmd/{fingerprint,xab,memo,validate_quick,check_pack}.rs`, `devtools.rs`, `pool.rs`); every one of them
works outside the simulation and changes no result.

## 0. The queue: `tools/rbq` is THE way to build, test and simulate

Several agents can share a checkout on one machine. Builds and runs started at
will rebuild the shared `target/` concurrently (broken builds, "extern location does not
exist"), push the load to 20–35 (every timing meaningless) and can run the memory out. The
queue runs everything CPU-heavy within a budget, builds each source once, and serves repeated
runs from the result cache.

> **Rules for agents**
> - Never run `cargo build`, `cargo test`, `tools/test.sh` or `rb` simulations directly in the
>   shared tree while other agents are active. Use `tools/rbq run|build|test`.
> - Your uncommitted change is `--with FILE...` (HEAD plus your files, copied when you submit),
>   never the working tree, which holds other agents' half-done edits.
> - Commit with `tools/commit.sh -m MSG FILE...` (your files only; it checks the build). Never
>   `git add -A`, `git add .` or `git commit -a`.
> - Timings only from `--exclusive` jobs (they run alone).
> - Non-CPU work (docs, data files, the viewer, reading code and outputs) needs no queue.
> - An ad-hoc incremental build outside the queue, if you must: your own target directory,
>   `CARGO_TARGET_DIR=target/agent-NAME cargo build --profile fast` (~150 MB each; never the
>   shared `target/`).

```
tools/rbq run -- run --scenario cqb-duel-open --quiet           # HEAD's rb; prints the output, exits with its status
tools/rbq run --with crates/sim/src/kernel.rs -- batch --scenario hedgerow --runs 4   # HEAD + your file
tools/rbq run --rev 0b70f1e -- validate --runs 24                # any commit
tools/rbq run --bin ~/my/rb --exclusive -- run --scenario lanzerath   # a ready binary, alone (timing; never cached)
id=$(tools/rbq submit --name sweep -- batch --scenario bocage --runs 24); tools/rbq wait $id [--tail]
tools/rbq build --with FILES...                                  # path of HEAD + FILES' rb (no run)
tools/rbq test --with FILES... [-- -p rb-senses -- determin]     # tools/test.sh on a clean copy
tools/rbq status | log ID | cancel ID...
```

Options: one source (`--rev REV` | `--with FILE...` | `--bin PATH`; default `--rev HEAD`, the
last commit); `--cpus C` (default 1, 4 for the pool commands batch / validate / gallery / drill /
facing / lodcheck / fingerprint / xab / validate-quick, the whole budget for tests), `--mem-mb M`,
`--priority P` (response ratio × 2^P), `--name N`, `--no-cache`, `--exclusive`. `rbq run run --scenario
X` works without `--`. `rbq wait` prints the paths of the job's stdout and stderr and its exit
status; `rbq run` prints the output itself (`-q`: no queue chatter).

How it works:
- **One scheduler**, started by the first `rbq` command that needs it (a `flock` on
  `~/.cache/rbq/daemon.lock`: two can never run), gone after 300 idle seconds (`RBQ_IDLE_S`).
  Jobs are directories under `~/.cache/rbq/jobs/<id>/` (`job.json`, `stdout`, `stderr`), written
  by atomic renames; each runs under a small wrapper in its own session, so killing or
  restarting the scheduler loses nothing: the next one adopts the running jobs.
- **Batched builds.** Queued jobs are grouped by source. Each distinct source is built once, by
  `tools/refbin.sh` (clean copy of the commit plus the snapshot of the `--with` files, its own
  target directory under `~/.cache/rb-ref`, one build at a time), after a debounce of 3 s from
  the newest job of that source (at most 15 s from the oldest) to gather the jobs that come
  together; then all its jobs run. A build takes the free cores, at least 1 and at most 4
  (`CARGO_BUILD_JOBS`, `RBQ_BUILD_CPUS`); a test takes the free cores, at least 2, so neither waits
  behind a long validate. A source already built (`~/.cache/rb-ref/bin`) needs no build.
  Builds use the incremental `fast` profile (`RB_REF_PROFILE`, default `fast`; Cargo.toml): with
  many agents sending variants of one source through one target directory most of each build
  is the previous one (measured under load 2026-12-11: an rb-core edit 13 s, an rb-doctrine edit
  5 s, against about 3 minutes with `release`, when 60 jobs were waiting on builds). Results
  are bit for bit those of `release` (six scenarios of five packs at c7f1270); the binary runs
  about 15-30 % slower. `RB_REF_PROFILE=release` for anything timed. If the fast build fails,
  refbin builds once more with `release` (a real compile error fails again in seconds).
- **CPU budget**: By default the queue leaves one core free, with at least one for jobs. Set `RBQ_CPUS` to override this. Each job is pinned
  to its own cores (CPU affinity) and gets `RB_THREADS` = its cpus: `rb`'s worker pools
  (`pool::threads()`) use exactly that many threads, and older binaries do too because
  `available_parallelism` honours the affinity mask. A job runs on a quiet core set even when the
  rest of the machine is busy.
- **Memory budget**: 7000 MB (`RBQ_MEM_MB`) of estimates, and the job must also fit in
  `MemAvailable` minus 1000 MB. The estimate is `--mem-mb`, else 1.25 × the peak learned from an
  earlier job with the same arguments (or the same command and scenario, scaled by cpus), else
  600 + 400 × cpus MB. The peak is measured over the job's whole process tree (`/proc`, every
  0.25 s) and from `rb`'s own `peak RSS` line; learned values are in `~/.cache/rbq/mem.json`.
  A job alone on the machine is always admitted.
- **Order**: highest response ratio next (HRRN): the queued job with the largest
  (waited + expected) / expected × 2^priority goes first (`--priority` clamped to ±4, so it
  speeds a job up without letting a stream of urgent jobs starve the rest). The expected run time is learned per
  command, like memory: a moving average of past wall times in `mem.json`, scaled by cores for a
  rough match. Defaults are a test 600 s, a build 240 s, anything else 300 s; `rbq status` shows
  the expected time and the ratio. Short jobs (one drill, a cropped validate) therefore overtake
  long ones, as in shortest-job-first. A long job's ratio grows as it waits, so it cannot
  starve: once it has waited k times its length it outranks every fresh job. Running jobs are
  never pre-empted, since a killed simulation loses its work. Smaller jobs may start ahead of the
  head job when it does not fit (backfill) until it has waited 60 s (`RBQ_BACKFILL_S`). An
  `--exclusive` job stops backfill at once, waits for the running jobs to end, and runs alone.
- **Optional SSH workers**. Fresh checkouts run locally. Set `RBQ_REMOTES`
  to a comma-separated list of `host:cpus:mem_mb` entries, or save the list
  for this checkout with `git config --local rbq.remotes 'worker.example:2:4096'`.
  Replace the example with your SSH alias and resource limits. The environment
  takes precedence. `RBQ_REMOTE=none` disables all workers. The daemon reads
  these settings when it starts. Keep SSH aliases and queue logs private.
  Published panels use numbered worker labels scoped to each report.
  - **What runs there:** deterministic rb jobs (`CACHEABLE` minus `ab`, and `fingerprint`) that
    are not `--exclusive` and name no path but the ones the queue sends along: `--pack DIR`,
    `--vs BIN` and `--bin BIN` (2026-12-11; before that these and every `fingerprint` ran on the
    four cores here only, and identity checks waited up to 107 minutes while the pool had four
    times the cores). A binary goes once by hash, like the job's own. A pack directory goes as
    it is when the job starts there, with the packs it stands on when they are directories
    beside it (the rule rb-data itself follows, docs/06 §3.10), into a directory of the job's
    own (`~/work/rbq/pack/<token>`) that is removed afterwards; over 64 MB it is not sent and
    the job runs here. `fingerprint` keeps its cache of runs on whichever machine runs it.
    Other paths (`--out` but for replays, files given by position) keep a job here. Builds and
    tests stay here.
  - **When:** a job goes remote only when it does not fit here, or when backfill is reserved
    for a waiting job.
  - **The binary:** rb embeds its packs, so the binary is the only input. It is shipped once
    per hash to `~/work/rbq/bin/<fnv>/rb`.
  - **How it runs:** `rbq _remote` runs it over ssh with the job's `RB_*` variables and
    `RB_THREADS`. A watchdog on the ssh stdin kills the remote rb when the local side ends, so a
    cancelled job stops there too.
  - **Reachability**. The daemon probes each worker at most once per minute.
    A lost job is requeued. After two losses it runs locally when enabled.
    A heartbeat every 20 seconds lets a disconnected worker stop the job
    after 90 seconds of silence.
  - **A pack directory and the packs it stands on:** `rb --pack DIR` looks for bases and cross-pack
    references (`like` and `cartridge`) in the directories beside DIR first (docs/06 §3.10), here and on a worker. Beside a pack in
    the checkout lie the built-in packs as the working tree has them, other people's uncommitted
    edits included, whatever `--rev` says. For a measured run of a pack that is a directory:
    `--pack "$(tools/stage-pack data/eras/NAME [--rev REV])"`: a copy of NAME as it lies in the
    checkout, and beside it every pack it stands on or names, as committed at REV (default
    HEAD). `tools/panel heldout` stages in the same way by itself.
  - **Results:** they go to the same result cache as local runs. Remote output was checked
    identical to a local run of the same job, except the speed line (again on 2026-12-11 for a
    `--pack` run of the 1991 pack, and a `fingerprint --vs` of two binaries: IDENTICAL).
  - **Learning:** a remote job teaches the queue its run time but not its memory. The measured
    peak is the ssh client's, unless rb prints its own.
  - `RBQ_REMOTE_DIR` selects the worker's storage directory. The local
    `rbq status` display includes worker names and CPU allocations.
- **Result cache.** Deterministic commands (run, batch, validate, cqb, drill, lodcheck, ab,
  trace, facing, fingerprint-one; not with `--out`) are looked up in `~/.cache/rb-runs` under the
  same key as `rb memo` (versioned "rb-cache-key v3" with the binary's bytes, the kind, the
  effective `RB_WIP` setting, the raw `RB_DOCTRINE_OFF` and `RB_DOCTRINE_ON` lists and the arguments, one implementation each in `tools/rbq` and
  `harness/devtools.rs` checked against `tools/cache-key-fixture.tsv`; a run with `--pack DIR`
  is never cached, since the directory can change while it runs) and stored there after success.
  Identical jobs return at once, without a slot. The queue also passes `--no-cache` to
  `fingerprint`, `xab`, `memo` and `validate-quick` for uncached or exclusive jobs and for
  doctrine overrides, since older binaries omit these overrides from their internal keys.
- **Tests** (`rbq test`): `tools/refbin.sh --test` syncs the clean copy and runs `tools/test.sh`
  on it under the reference lock (the tests read data files from the copy), with the whole budget.

Measured (quiet machine, December 2026): two sources × several jobs, one build each (HEAD 20 s
on 4 cores, HEAD + 5 harness files 9 s); seven 1-cpu hedgerow runs ran 5 at a time; a stored
result returns in 0.4 s; `rbq test` of HEAD + files, 20 s (build 12 s, tests 8 s); peaks learned:
`rb run` hedgerow 13 MB, `batch --runs 4` 23 MB, a refbin build 650 MB, the test suite 1.1 GB.

Not covered: commands outside `rb` (tools/shot.mjs, node) run as usual; a `--with` deletion
cannot be expressed (the file is taken from HEAD); `rbq` cannot stop agents that ignore it.
Pack data: a TOML-only edit under `data/` recompiles only rb-harness (the packs are
`include_str!`ed by the `rb` binary from a table `crates/harness/build.rs` writes from the
directory tree, so the build script watches `data/eras` and reruns on a TOML edit, as it does
on an edit under `docs/` or `crates/`; nothing below rb-harness embeds them): about 1.5 s fast,
13.5 s release (docs/09 WP 0.5 had made it 0.2 s with a hand-kept list in `packs.rs`; since
2026-12-11 a new scenario or pack file needs no list, docs/06 §3.9). No rebuild at all: `rb check-pack data/eras/<id>` (load and
scenario definitions, no simulation, milliseconds; no argument: every built-in pack) and
`rb run --pack data/eras/<id> ...`. Set `RB_WIP=1` with `check-pack` to build
work-in-progress scenarios too. Tests read the built-in packs from `data/eras/` directly.

## 1. What an iteration costs

Measured in December 2026 (tree at `0b70f1e`). "Quiet" is a
machine with no other job; with several agents at work the load is often 15–30 and every wall
time below is 3–6× longer (CPU time is the steadier figure).

| step | quiet | notes |
|---|---:|---|
| `cargo build --release`, clean | 15 s | 48 s CPU; no external crates, the critical path is core → senses/data → doctrine → sim → harness |
| `cargo build --release`, after an edit in `core` | 19 s (43–79 s loaded) | every crate rebuilds |
| … in `doctrine` / `sim` / `harness` | 18 / 14 / 7 s | the harness binary alone takes 7 s |
| `cargo build --profile fast`, after an edit anywhere | 1–6 s loaded (0.4–3 s CPU) | incremental (§8); binary ~15 % slower |
| `cargo test --release --no-run` (after the release build) | 16 s | the test harness builds every crate again |
| `cargo test --release` (run only) | 27 s quiet, 67 s at load 22 | binaries run one after another; 3 tests were 20 s of it |
| `tools/test.sh` (run only) | 13 s at load 22 | all test binaries at once, slow tests split over threads (§4) |
| `rb validate --runs 24` | 250–310 s wall, 700 s CPU (load 8–20) | the same with `pool.rs` at load 20; `--runs 4`: 296 → 142 s |
| `rb fingerprint` (29 scenarios × 3 seeds, 300 s) | 30 s; 0.5 s when stored | §3 |
| `tools/refbin.sh REV` | 1 min first time, then 0 s | §2 |
| target directory | 40 MB release, 110 MB fast | `target/` is 0.6 GB with the debug and doc builds |

Where `rb validate --runs 24` goes: Lanzerath is about a third of all CPU (158 men, 30 s a run),
meeting a sixth, counterattack and bocage a tenth each; the order-trace drills cost nothing.

## 2. Reference binaries: `tools/refbin.sh`

```
tools/refbin.sh                 # rb of HEAD, from a clean copy of the commit
tools/refbin.sh 0b70f1e         # any commit
tools/refbin.sh HEAD --with crates/senses/src/pairs.rs crates/sim/src/kernel.rs
```

Prints the path of an `rb` built from the commit, without anybody's uncommitted changes. The
first call builds it (about a minute; only the crates that differ from the previous reference
build are rebuilt), later calls print the stored path at once. `--with FILES` builds HEAD plus
those working-tree files: your change alone, while other agents edit the same tree. Builds are
serialised by a lock, so several agents may ask at once.

Cache in `~/.cache/rb-ref` (`RB_REF_CACHE`): `bin/<key>/rb` (about 7 MB each, newest 32 kept,
`RB_REF_KEEP`), one source copy, one shared target directory. Remove it with
`rm -rf ~/.cache/rb-ref`. Never build a reference with `git worktree`.

The key is not the commit asked for but the newest commit up to it that changed something the
build reads (`crates/`, `data/`, `Cargo.toml`, `Cargo.lock`), plus a hash of the `--with` files
(`tools/refbin.sh REV --key` prints it; `tools/rbq` shows it as `(build …)`). So a commit of
docs, tools or the viewer costs nobody a build: the binary, the variants built on it and their
cached results all stay valid until somebody commits code or pack data. The binary's build id
(in replays and the gallery) is that commit.

## 3. Byte identity: `rb fingerprint`

```
rb fingerprint                                   # this binary: one hash per scenario × seed
rb fingerprint --vs $(tools/refbin.sh)           # this binary against HEAD: IDENTICAL or the runs that differ
rb fingerprint --bin A --vs B --runs 5 --limit 0 # any two binaries, seeds 1–5, full scenarios
rb fingerprint --scenario bocage,lanzerath --no-lod
```

Every scenario the binaries know (battles, exercises, drills), seeds 1–3, 300 s each, all cores;
unknown flags go to every run. Exit status 1 when a run differs.

Two modes, chosen automatically:
- **state** (both binaries have `rb fingerprint-one`): the final persons, units, event log and
  summary, formatted with `{:?}` and hashed. Floats print their shortest exact form, so equal
  hashes mean equal bits of everything a person carries. A commit that adds a field to `Person`
  or an `Event` changes every state hash; compare such commits in text mode.
- **text** (any `rb`, also old references): the output of `rb run --log` without the lines that
  depend on the machine (`# build`, cpu, speed, memory). Catches any change that reaches the
  timeline, which is nearly every change after a few hundred seconds of chaos.

`--mode text|state` forces one. Results are stored (§6), so the reference side is free after the
first call.

### Comparing initial position briefings

`rb briefings --scenario march --seed 1` counts initial position records and the bytes
reserved in their vectors for the three possible scopes. Add `--compare --limit 3000`
to run all three in memory and print the first differing controller requests, reasons
or active orders. An empty request list still counts as a decision. Use the
[briefing study](60-briefings.md) for the paired runs, a case where movement changes
despite identical speech, and the limits of the memory measurement.

## 4. Tests

For a standalone checkout with Git history, run `tools/check` at the repository root.
It builds the locked workspace, runs the native and documentation tests, constructs
every pack under `data/eras` with WIP enabled, and checks the Python, shell and
JavaScript tools. The panel audit reads the bands at HEAD and the family register
on disk. A separate check compares the statistics from `rb validate --stats`
against every scenario measurement in the working tree, including cavalry.
It uses two seeds with a one-second cutoff to exercise missing data and the
pooled arithmetic. The short runs carry no historical weight. The replay audit
checks the shipped recordings. The tests leave the local gallery alone. Use Python 3.11+, Node 20.19+ or 22.12+, and rustup with the pinned
toolchain. On a shared build tree, keep native builds on the queue.

| Command | What it covers |
| --- | --- |
| `tools/check --quick` | Scripts, archived research, provenance, codecs and playback calculations, without a Rust build |
| `tools/check --quick --browser` | Also exercises the viewer over loopback and as a local file in Chrome or Chromium. Set `CHROME_BIN` to select the executable. |
| `tools/check --wasm` | Default checks plus browser checkpoints and a Day Office comparison with the native command |
| `tools/check --benchmarks` | Default checks plus the five perception benchmarks, one at a time |
| `tools/check --all` | Default checks plus the browser, WebAssembly, perception benchmarks and verification of every registered review packet |

Install the additional target once with `rustup target add wasm32-unknown-unknown`
for the WebAssembly checks. The browser tests use a fresh temporary profile. The
historical regression tests use named revisions, so a shallow checkout may need
more Git history. Run `tools/battle-review coverage` on its own to check the
registers under `docs/research/judgment`. Each round uses the inventory at the
recorded simulation revision. Use `--rev <commit>` before `coverage` to
change the inventory used for the final count. The register files themselves
come from the working tree. With `--all`, the browser opens every round from
the [offline register](research/judgment/README.md#read-the-register-offline),
checks the displayed counts against the original packets and tests a reading
copy with no previous opinions.

- `tools/test.sh [cargo flags] [-- test flags]` builds as `cargo test --release` and runs every
  test binary at the same time, then prints one line per binary and the output of failures.
  Pass `-- --no-capture` or `-- --show-output` to see output from successful tests too.
  For just the large crowd benchmark use
  `tools/test.sh --locked -p rb-senses --lib -- --ignored --nocapture bench_crowd`.
  Times are observations on the current host. There is no speed threshold.
  `cargo test --release` gives the same verdict. A build that fails prints
  the compiler's errors as rustc renders them (each once, the first 40 lines per crate; cargo's
  own last lines when there is no compiler error, e.g. a build script or manifest), then
  `test.sh: BUILD FAILED (cargo exit N): no test was run`, exit status 2; failed tests end with
  `test.sh: TESTS FAILED`, exit status 1. `tools/rbq test` prints the same.
- The slow tests run their independent parts on threads, with the same sums in the same order:
  `every_scenario_runs_and_is_deterministic` (one thread per run, which also checks that runs in
  parallel threads do not interact), the grenade and wound Monte Carlo tests in rb-effects
  (`par_count`), and `column_turns_stay_coarse_and_agree_with_fine`.
- One crate: `tools/test.sh -p rb-senses`; one test: `tools/test.sh -p rb-sim --test scenarios -- determin`.

## 5. Comparing two builds: `rb xab`

```
rb xab --a $(tools/refbin.sh) --b target/release/rb --scenario bocage --runs 48
rb xab --a REF --b NEW --scenario all --runs 24 --limit 900
```

The same seeds and flags with both binaries (`rb run --quiet` each), every metric of the run
report compared seed by seed: means, paired difference, its 95% interval and z = mean / standard
error, largest |z| first, and the number of seeds identical in every metric. Common random
numbers make the paired interval several times narrower than two independent batches (docs/01
P7). With some 30 metrics a few |z| > 2 come by chance; a real effect shows as |z| > 3 or as the
same sign in several scenarios. `rb ab` stays the tool for two variants of one build.

## 6. The result cache: `rb memo`, and validation in chunks

Every child run of `fingerprint`, `xab` and `validate-quick` is stored under the hash of the
binary's bytes and its arguments (runs with `--pack DIR` are not cached): the same build never
simulates the same run twice. The same for any deterministic command:

```
rb memo -- validate --runs 24                    # first time: the run; then: the stored output
rb memo --bin $(tools/refbin.sh) -- validate --runs 24
```

`rb validate-quick` runs `rb validate --stats` in cached chunks of seeds (default 6): each band's
line is followed by a full-precision `#stat` line with the sums over the runs its value comes
from (counts and their denominators, per-bin hits and rounds; `validate::Stat`). The chunks' sums
are pooled, so a band's value is exactly the full `rb validate` value over the same seeds (ratios
pooled, not averaged; no rounding), with a 95% t-interval from the spread of the full-precision
chunk values (batch means). Use `--max-runs` to budget the work. Every whole chunk
that fits runs, up to 48 seeds by default. Historical ranges provide context for
[agent review](research/judgment/README.md). Window lines preserve each chunk's stop reasons.
The interval of a band that is
the minimum or maximum over range bins comes from small, biased chunks: confirm a close result
with a full `rb validate`.

Cache: `~/.cache/rb-runs` (`RB_RUN_CACHE`), the results of the 32 most recently used binaries;
`--no-cache` bypasses it; remove it with `rm -rf ~/.cache/rb-runs`. A dirty build is a new binary
and gets new entries, so the cache never serves a result of other code.

## 7. `rb validate` and the scheduling of runs

`rb validate` now runs the seeds of all scenarios in one pool, heaviest scenarios first
(`pool.rs`). Previously each scenario ran on its own. With 24 runs in a pool of six threads, the longest runs
of each scenario kept one or two cores busy while the rest waited, ten times over. Same results
(a run depends only on its scenario, seed and options; checked on `--runs 4` and `--runs 24`).
The gain is the idle cores: with few runs per scenario (`--runs 4`: 296 s → 142 s) or a quiet
machine; with 24 runs at load 20 other jobs already fill them (307 s against 313 s).

### Following a result back to the runs

With `--stats` the existing `#stat` lines remain the source for pooled values. Two extra
JSON lines carry version 1 records. `tools/panel` preserves them on collection and also
accepts older reports without them.

* Each scenario summary is followed by `#experiment-json`. Its `options` are the effective
  batch options, including the pack's run limit or the explicit override and the resolved
  fidelity policy. `seeds` records the ticks, elapsed simulation time, outcome, end rule
  and the first time that rule held. Compare those last two times to see any run-on.
  The pack ID, pack hash and build ID identify the inputs as far as the binary knows them.
  A dirty or unknown build still needs the source snapshot for reproduction.
* `#evidence-json` follows the `#stat` of event bands and scenario summary bands
  with runs. The zero-based `band` identifies the entry in the pack. Each seed
  names its scenario because a pack-wide event metric can repeat a seed across
  several scenarios. Ordinary pack-wide summaries and empty listings omit
  evidence. A summary whose individual contributions do not reproduce its full
  statistic also omits the breakdown. The original calculation remains authoritative.
* Add the raw `numerator` and `denominator` columns separately. A seed with a zero
  denominator can still contribute to the numerator. Divide the totals for `mean`
  and `ratio`. For `ratio-max1`, floor the pooled denominator at one. For
  `one-minus-ratio`, subtract the pooled ratio from one. For `means-ratio`, divide
  each sum by the total `runs` before flooring the denominator mean at 0.1.
  Quantile rows give observation counts and individual quantiles. Recompute
  the pooled quantile from the samples in `#stat`.
* `observed` includes a measured zero. A missing time can be `event_absent`,
  `missing_reference` or `used_end` when the band substitutes the end of the run.
  A conditional share can be `ineligible`. Counts distinguish `missing_window` from
  `zero_denominator`. Other undefined measurements report `no_observation`.
  The audit checks additive totals, individual values, pooled results and
  quantile counts. It also summarizes these statuses. Older panels retain their original precision and have no seed breakdown.

Build a single-file report from one or more complete `validate --stats` outputs.

```sh
python3 -B tools/panel evidence docs/research/montcornet/seeds-*.txt --out out/montcornet.html
```

Open the HTML directly to switch between scenarios, groups, measures and seeds.
Each experiment stays separate, even when the seed numbers repeat. The report
shows scenario measures only. It checks pooled contributions and quantile samples
before writing the file, marks missing observations, and warns about a different
requested time limit. Use the raw log for pack-wide bands, exact samples or a
build without experiment metadata. The [Montcornet follow-up](research/montcornet/README.md)
includes commands to reproduce the example.

Workers measure events before releasing the track and marks of each run. The pool keeps
summaries, per-band statistics and requested evidence in scenario and seed order. Peak
track storage scales with active workers. Summary storage and exact quantile samples
still grow with run count. Summing event values by seed can change the last bits of a
floating-point mean compared with the previous flat sum.

## 8. Build profiles and float identity

Simulation results do not depend on the build profile:
- Rust does not let LLVM reassociate or contract floating-point operations (no fast-math, no
  implicit FMA), so opt-level, codegen units, inlining, incremental compilation, LTO and debug
  info do not change a single result bit;
- `rb fingerprint` confirms it (§3) on all 29 scenarios × 3 seeds of `0b70f1e`: the `fast`
  profile gives identical state fingerprints; `opt-level = 1`, `opt-level = 2` and
  `incremental = true` builds identical text fingerprints.

What can change results is the code (an operation order, a different libm call) and the
`legacy-numerics` feature (docs/05 §4). `target-cpu=native` is not used: it would make binaries
machine-specific.

The `fast` profile (`cargo build --profile fast`, binary `target/fast/rb`) is incremental release.
Measured at load 15–25: an edit in core rebuilds in 3–6 s instead of 43–79 s (doctrine 1.6 s
against 43 s, harness 0.6 s against 16 s); the binary runs about 15 % slower (Lanzerath 300 s:
2.9 s against 2.5 s CPU; 16 codegen units do not recover it). Use it for build-test loops
(`cargo build --profile fast`, `RB_PROFILE=fast tools/test.sh`); use `--release` for validation
and anything timed. Both profiles share no artifacts, so the first `fast` build is a full one. The linker is already `rust-lld` (the default for
x86-64 Linux since Rust 1.90).

## 9. The recommended loop

With other agents active, everything CPU-heavy goes through the queue (§0):

1. Edit.
2. `tools/rbq build --with <your files>` (or `CARGO_TARGET_DIR=target/agent-NAME cargo build
   --profile fast` for a seconds-long private incremental loop; never the shared `target/`).
3. `tools/rbq test --with <your files>` (one crate: `-- -p rb-senses`).
4. Meant to change no result (refactor, speed-up)?
   `tools/rbq run --with <your files> -- fingerprint --vs $(tools/rbq build)`: IDENTICAL, or the
   runs to look at.
5. Meant to change behaviour? `tools/rbq run --with <files> -- xab --a $(tools/rbq build) --b
   $(tools/rbq build --with <files>) --scenario S --runs 48` for the scenarios it touches, then
   `tools/rbq run --with <files> -- validate-quick` (and the reference's, stored after the first
   time).
6. Renderer or scenario work? Look at it headless:
   `node tools/shot.mjs OUT.png 'index.html?replay=gallery/X.json&t=SECONDS'` (Playwright
   chrome-headless-shell from `~/.cache/ms-playwright`, sandbox on, SwiftShader WebGL;
   `--port N` for parallel runs, `--root DIR` to serve another copy of the viewer), with the
   replay written by `tools/rbq run --with <files> -- gallery --out DIR` or `replay --out FILE`.
7. Commit: `tools/commit.sh -m MSG <your files>`. It writes one candidate commit (HEAD plus
   your files as they are, deletions included) from a private index, builds that commit, runs
   `rb check-pack` on that commit's own copy of each touched pack, and lands exactly that commit
   only if HEAD has not moved (`git update-ref HEAD NEW OLD`). If HEAD or one of your files moved
   meanwhile, it says which and rechecks, up to 5 times. Others' staged or unstaged changes are
   neither committed nor a reason to refuse (fixture: `tools/test-commit.sh`). If HEAD moves
   during the check only in files outside the build's inputs (anything but `crates/`, `data/`,
   `Cargo.*`) and your files are as checked, the check holds and nothing is built again.
   Commits that need a build take a lock and go one at a time, in the order of arrival, their
   build ahead of the queue's experiments: before this (2026-12-11) four agents committing at
   once each built their candidate again whenever another's landed, and waited a quarter of an
   hour. A commit of docs or tools takes no lock and no build. Calibration changes: a full
   `tools/rbq run --with <files> -- validate --runs 48` first.

Alone on the machine, the commands of §1–8 can be run directly as written.

Disk: `target/release` 40 MB, `target/fast` 110 MB, `~/.cache/rb-ref` under 0.1 GB,
`~/.cache/rb-runs` a few MB.

## 10. Publishing the viewer

The published Vera Bella viewer is a snapshot of `render/` and the gallery. It does not follow the working tree. After a gallery
refresh, or a change under `render/` that should be seen, republish it:

1. `tools/viewer-stage` writes the gallery payloads and manifest to `~/.cache/rb-viewer-stage`
   and lists the viewer source assets in the publication batches. It
   gzip-compresses replays over 10 MB when it saves space and splits payloads still over the
   30 MiB file cap into parts. The gallery keeps the original replay URLs and the viewer reads
   their payloads through the manifest. The tool writes `batches.json` (each list under the
   host's 64 MB per call) and `served.json` (every path the artifact should hold).
2. Publish each batch in order with the artifacts tool (`publish_files`, patch mode). Replays go
   first; the last batch holds the viewer and `gallery/index.json`.
3. Remove the artifact's paths that are not in `served.json`, such as old gallery generations
   (`publish_files` with `remove` and no files).

Most entries of the published gallery are not recordings: the page simulates them with the
engine built for WebAssembly (render/LIVE.md, "Any scenario"). After a change of the simulation
or of a pack, rebuild the engine from the last commit and list the runs again, before step 1:

```bash
dir="$PWD/out/live"
RBQ_REMOTE=none tools/rbq test --cpus 5 -- --live-wasm "$dir" --features zeroing
tools/gallery-live.mjs measure --wasm "$dir/rb.wasm" --work "$dir"   # every pack as committed; about 100 runs
tools/gallery-live.mjs publish --wasm "$dir/rb.wasm" --work "$dir"   # render/sim/, saved points, the index
```

`measure` runs every gallery run of every pack to its end in the engine (five at a time, about
25 minutes here; a run slower than 3 times real time is stopped after 45 s). `publish` replaces
the recordings of the runs that are fast enough by simulated entries and leaves the slow ones
(the large close-order battles, Valley of Tears) as they are: those still need `tools/gallery`.
`tools/viewer-stage` then stages `render/sim/` and the saved points with the rest. For the
artifact, stage with `--json-names` (a compressed replay is named `.json` too: the host serves
the types it knows) and, while the films cannot be checked on this machine, `--no-films`.

The gallery holds the built-in packs' scenarios; a pack still only on disk (not in rb's
registry) is added with `RB_WIP=1 tools/gallery -- --pack data/eras/<id>` (as often as there are
such packs): its scenarios are planned and run from the directory (`--pack DIR` in place of
`--era ID`), work-in-progress ones included with `RB_WIP=1`. The browser labels every scenario
from its own state, "ready for the viewer" or "work in progress", never finished, and marks an
encounter with held-out bands as a test of the model (manifest `held_out`). Looks of a new pack
come from its `look.toml` (render/SCHEMA.md "Looks").

A directory pack resolves its base from the adjacent era directories first. For a gallery of a
particular revision, export the whole `data/eras` tree from that revision and pass paths inside
that export to `--pack`. Combining a pinned binary with a directory in a dirty checkout can
produce missing-default errors even when both packs pass on the pinned revision.

## 11. The cross-battle panel: `tools/panel`

The before-and-after instrument for a general rule (docs/27 §5): every pack's ready battles and
banded drills (validate's own registry, listed by `validate --era E --runs 0`, no simulation),
one queue job each (`validate --era E --only NAME --runs N --seed0 S`; identical jobs come from
the result cache), a summary of observation windows and stops, and a JSON file
with values and reference ranges. `--stats` retains each seed's stop rule and times.
A shortened deadline leaves the remaining observation period unavailable. Historical
judgment belongs to [LLM reviewers](research/judgment/README.md).

```
tools/panel --dry-run                               # the jobs and a CPU estimate from past queue jobs
tools/panel --rev $(git rev-parse --short HEAD) --out docs/panel/X.json    # HEAD, 4 runs, seeds 1-4
tools/panel --with crates/doctrine/src/tank.rs --only-pack 1944,1973 --out ~/.cache/rb-agents/me/new.json
tools/panel diff docs/panel/baseline-c7f1270.json new.json   # changed measurements and windows
tools/panel report old.json new.json                # measurements at their own revisions
tools/battle-review list                            # historical cases with held-out measurements
tools/battle-review coverage                        # verify rounds at their own revisions
tools/battle-review coverage --html out/reviews.html  # compare the original packets offline
tools/battle-review --rev 59e6966 status docs/research/judgment
tools/panel show X.json --all                       # every band of a saved panel
tools/panel collect X.json.pending                  # wait again for a panel that was interrupted
```

Job size: a scenario whose job would take over `--max-job-min` (10) minutes of wall gets fewer
runs; one whose single run is over it is skipped and listed (Hougoumont 1815, ~27 CPU-min a run;
`--force` runs it); if the panel is over `--budget-cpu-min` (60), scenarios of `--long-s` (120)
CPU-seconds a run or more are cut to 2 runs, the costliest first (the Napoleonic battles and
drills). The plan prints every change. `--whole-packs` runs one job per pack instead, which also
gives the pack-wide bands (wounds, hit ranges, rounds per hit). Seeds are paired across panels
with the same `--runs` and `--seed0`. Check the per-case limits and actual seed lists
before interpreting a difference. `rescore` was retired. Older saved flags remain
readable for reproducing archived research. The separate preregistered forecast study
measures prediction error and has no role in gameplay decisions.
