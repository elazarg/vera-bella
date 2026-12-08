# Real Bellum

Real-world combat simulation with an RTS presentation, meant for any time and place in history that can be simulated convincingly. The 1944 rifle platoon is only the first calibration set, chosen because the data is plentiful; other battlefields follow once it looks roughly right. Design: `docs/01-framework.md` (framework), `docs/02-platoon.md` (platoon engagement, M1).

```
cargo build --release
./target/release/rb run --seed 1 --log           # one engagement with timeline
./target/release/rb batch --runs 200             # Monte Carlo on all cores
./target/release/rb ab --runs 200 --b --no-mg    # A/B on common random numbers
./target/release/rb lodcheck --runs 120          # fidelity-switch consistency test (P9)
./target/release/rb probe --seed 3 --out 62@92   # person 62's beliefs vs truth at t=92 s
./target/release/rb replay --seed 2 --out out/replay.json   # viewer: serve render/ over HTTP, open index.html, drop the file in
```

Development loop (`docs/08-dev-loop.md`: commands, expected times, how to prove a change; `rb` is `./target/release/rb`). Agents sharing the checkout run builds, tests and simulations only through `tools/rbq` (§0 there):

```
tools/rbq run [--with FILES] -- run --scenario hedgerow   # THE way to simulate: queued, CPU/memory budget, cached
tools/rbq build [--rev REV | --with FILES]       # rb of a commit / HEAD + your files, each source built once
tools/rbq test [--with FILES]                    # the test suite on a clean copy, through the queue
tools/rbq status                                 # queue, running jobs, load, memory
tools/commit.sh -m MSG FILES...                  # commit your files only (never git add -A), build-checked
tools/test.sh                                    # all test binaries at once (cargo test --release, faster)
tools/refbin.sh [REV] [--with FILES]             # rb of a commit (default HEAD), built once and cached
rb fingerprint --vs $(tools/refbin.sh)           # byte identity against HEAD, one hash per scenario × seed
rb xab --a $(tools/refbin.sh) --b target/release/rb --scenario bocage --runs 48   # two builds, paired z per metric
rb validate-quick                                # validation bands with 95% intervals, cached chunks, early stop
rb memo -- validate --runs 24                    # any deterministic command, stored per binary and arguments
```

Crates: `core` (records, ports, control contract), `effects` (ballistics, wounds), `senses` (perception, belief, nerve), `comms` (voice, whistle, hand signals), `doctrine` (AI controllers), `sim` (kernel, fidelity policy, scenarios, 1944 data), `harness` (CLI).
