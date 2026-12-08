# Real Bellum

Real-world combat simulation with an RTS presentation, meant for any time and place in history that can be simulated convincingly. The 1944 rifle platoon is only the first calibration set, chosen because the data is plentiful; other battlefields follow once it looks roughly right. Design: `docs/01-framework.md` (framework), `docs/02-platoon.md` (platoon engagement, M1).

```
cargo build --release
./target/release/rb run --seed 1 --log           # one engagement with timeline
./target/release/rb batch --runs 200             # Monte Carlo on all cores
./target/release/rb ab --runs 200 --b --no-mg    # A/B on common random numbers
./target/release/rb lodcheck --runs 120          # fidelity-switch consistency test (P9)
./target/release/rb probe --seed 3 --out 62@92   # person 62's beliefs vs truth at t=92 s
./target/release/rb replay --seed 2 --out out/replay.json   # open viewer/index.html, drop the file in
```

Crates: `core` (records, ports, control contract), `effects` (ballistics, wounds), `senses` (perception, belief, nerve), `comms` (voice, whistle, hand signals), `doctrine` (AI controllers), `sim` (kernel, fidelity policy, scenarios, 1944 data), `harness` (CLI).
