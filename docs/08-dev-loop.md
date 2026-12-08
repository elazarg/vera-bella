# 08 — The development loop: commands, costs, and how to prove a change

Status: December 2026. For the agents (and people) who edit, build, test and compare. The tools
are in `tools/` and in `rb` (`crates/harness/src/devtools.rs`, `pool.rs`); every one of them
works outside the simulation and changes no result.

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

Cache in `~/.cache/rb-ref` (`RB_REF_CACHE`): `bin/<sha>/rb` (3 MB each, newest 16 kept,
`RB_REF_KEEP`), one source copy, one shared target directory (under 100 MB). Remove it with
`rm -rf ~/.cache/rb-ref`. Never build a reference with `git worktree`.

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

## 4. Tests

- `tools/test.sh [cargo flags] [-- test flags]` builds as `cargo test --release` and runs every
  test binary at the same time, then prints one line per binary and the output of failures.
  Use it in the loop; `cargo test --release` gives the same verdict.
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
binary's bytes and its arguments (and the files of a `--pack DIR`): the same build never
simulates the same run twice. The same for any deterministic command:

```
rb memo -- validate --runs 24                    # first time: the run; then: the stored output
rb memo --bin $(tools/refbin.sh) -- validate --runs 24
```

`rb validate-quick` runs `rb validate` in cached chunks of seeds (default 6) and reports each band
as the mean of its chunk values with a 95% t-interval (batch means). It stops once every band is
decided (interval inside the band: ok; outside: MISS) after at least 3 chunks, or at
`--max-runs` (48). The intervals tell which bands a change really moves; the chunks of the
reference build are stored. A band that is the minimum or maximum over range bins is biased in
small chunks: confirm the final result with a full `rb validate`.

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

1. Edit.
2. `cargo build --profile fast` (seconds) while iterating on tests and short runs;
   `cargo build --release` (15–20 s quiet) before anything long or timed.
3. `RB_PROFILE=fast tools/test.sh` or one crate (`tools/test.sh -p rb-senses`).
4. Meant to change no result (refactor, speed-up)? `rb fingerprint --vs $(tools/refbin.sh)`:
   IDENTICAL, or the runs to look at. Your change alone while others edit:
   `tools/refbin.sh HEAD --with <your files>` as the binary under test.
5. Meant to change behaviour? `rb xab --a $(tools/refbin.sh) --b target/release/rb --scenario S
   --runs 48` for the scenarios it touches, then `rb validate-quick` (and the reference's with
   `--bin $(tools/refbin.sh)`, stored after the first time).
6. Renderer or scenario work? Look at it headless:
   `node tools/shot.mjs OUT.png 'index.html?replay=gallery/X.json&t=SECONDS'` (Playwright
   chrome-headless-shell from `~/.cache/ms-playwright`, sandbox on, SwiftShader WebGL;
   `--port N` for parallel runs, `--root DIR` to serve another copy of the viewer), with the
   replay written by `rb gallery --out DIR` or `rb replay --out FILE`.
7. Before committing: `cargo test --release` and, for calibration changes, a full
   `rb validate --runs 48`.

Disk: `target/release` 40 MB, `target/fast` 110 MB, `~/.cache/rb-ref` under 0.1 GB,
`~/.cache/rb-runs` a few MB.
