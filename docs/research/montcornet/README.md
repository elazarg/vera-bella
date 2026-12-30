# How many R35s make it through Montcornet?

30 December 2026 · [Source dossier and the two earlier runs](../../67-montcornet-1940.md) · [Scenario](../../../data/eras/1940-france/scenarios/montcornet.toml) · [Reference ranges](../../../data/eras/1940-france/validation.toml)

**The French tanks reach both bridges in most runs. The model loses fewer
tanks than the historical estimate suggests.** The four-seed repeat lost
five tanks in total. Another 24 seeds lost 48. All 28 runs reached the
specified 40-minute deadline. This is a work in progress.

## See the evidence

Run this in the repository root with Python 3.11 or newer. Open
`out/montcornet.html` directly in a browser. No server or Rust build is needed.

```sh
python3 -B tools/panel evidence docs/research/montcornet/seeds-*.txt --out out/montcornet.html
```

Choose **R35 knocked out or left (of 30)**. The dashed line is the result
for the selected group. Select seed 16 or use the arrow keys. Switch to
the range measurement. Seven runs in the 24-seed group have no perforating
round and therefore no range. A cross marks an absent measurement. A hollow circle marks an
observed zero. The seed table, source note and experiment settings are in the file.

## Two groups, one fixed window

The first group repeats the four seed numbers of §67.13 with the corrections
described in §67.14. The follow-up uses the next 24 seeds in order. The ranges,
force lists, source grades and time limit are unchanged. The letters below are
the grades assigned in the pack before this review.

| Quantity | Reference | [Seeds 1–4](seeds-1-4.txt) | [Seeds 5–28](seeds-5-28.txt) |
|---|---:|---:|---:|
| C1 · An able R35 within 100 m of the Serre bridge (A) | 30–100% | 4/4 | 22/24 |
| C2 · An able R35 within 100 m of the Lislet bridge (A) | 50–100% | 4/4 | 24/24 |
| C3 · Mean R35s knocked out or left, of 30 (B) | 3–12 | **1.25** | **2.00** |
| C4 · Mean French crew hit, taken or broken, of 60 (D) | 2–16 | 2.50 | 2.04 |
| C5 · Median range of perforating rounds (D) | 0–300 m | 121.0 m | 151.4 m |

A bridge observation says nothing about crossing or holding it. Seeds 5 and 19
missed the Serre bridge. The C3 counts in the first group were 1, 0, 2 and 2.
The follow-up gives a better idea of the spread.

| Tanks knocked out or left | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Runs among seeds 5–28 | 7 | 4 | 6 | 2 | 1 | 3 | 0 | 1 |

The C3 reference applies to a mean. An individual run with seven losses
does not settle the question. C4 sits close to its lower reference, with
49 crew counted across the 24 runs. For C5 the simulator pools **rounds**.
Six rounds in three runs and 69 rounds in 17 runs contribute to the two
figures. With an even number of samples it takes the upper middle value.
Seed 16 alone contributes 11 rounds to the larger group.

## What ended each tank’s journey?

All **53 R35 losses** were in 2e Cie on the Lislet approach. The
[summary](summary.csv) counts one tank once per run. The [event table](events.csv)
gives a separate row for each perforating round and each first knockout.
The simulation recorded 12,379 hits on French R35s, including machine-gun fire.
The 200 detailed strikes per vehicle leave 3,401 further hits to account for.
The compact records preserve their times, shooters, ammunition, results and ranges.
The study checks their order against the event log.

| What the simulator recorded | Seeds 1–4 | Seeds 5–28 | All 28 |
|---|---:|---:|---:|
| Perforating rounds | 6 | 69 | 75 |
| Different R35s perforated within each run | 4 | 47 | 51 |
| Knockouts without a perforation | 1 | 1 | 2 |
| Knockouts with no able crew aboard | 4 | 44 | 48 |
| Knockouts from fire aboard | 0 | 4 | 4 |
| Vehicles destroyed at knockout | 1 | 0 | 1 |

Every perforated R35 was eventually recorded as lost. Eighteen were perforated
more than once. Among the 51 tanks, the median interval from the first
perforation to the knockout was 8.5 seconds. Four were knocked out at the time
of that hit. The longest interval was 18.1 seconds. The rule at the point of
loss tells us how the simulator classified it. A time difference alone cannot
tell us which round caused a crew member to leave.

### Watch the crew

The [starter library](../../../render/examples/starter.json) contains the
complete 40 minutes for seeds **1, 2, 3, 16 and 20**. Choose Montcornet, a seed
and a starting moment. With the [local viewer](../../../README.md#watch-your-first-replay)
running, these links open the corresponding vehicle.

| Seed | Starting moment | What to inspect |
|---:|---|---|
| 1 | [5:15.9 · Last exit](http://127.0.0.1:8000/?gallery=examples/starter.json&scene=montcornet&seed=1&t=315.9&veh=19&followVeh=19&zoom=15&play=0) | 2e Cie 2 was perforated at 5:03.5. Both seats are empty at knockout. |
| 3 | [21:02.1 · Driver loses mobility](http://127.0.0.1:8000/?gallery=examples/starter.json&scene=montcornet&seed=3&t=1262.1&veh=18&followVeh=18&zoom=15&play=0) | 2e Cie 1 has no perforation. The commander is dead. The wounded driver can no longer walk and is still aboard. He gets out at 21:18.5. |
| 20 | [8:05.5 · Driver leaves](http://127.0.0.1:8000/?gallery=examples/starter.json&scene=montcornet&seed=20&t=485.5&veh=19&followVeh=19&zoom=15&play=0) | The driver leaves an unconscious commander in 2e Cie 2. This is the other loss with no perforation. |
| 16 | [8:00 · Compare 2e Cie 9 with seed 2](http://127.0.0.1:8000/?gallery=examples/starter.json&scene=montcornet&seed=16&t=480&veh=26&tab=path&trail=300&compare=2&play=0) | At the same time in the two runs, the vehicle travelled 436 and 781 metres over the preceding five minutes. These seeds were chosen for the contrast in losses, seven and zero. |

**Knockout** retains the crew and the first ruling at that instant. **Crew**
follows the cursor, so a later exit can change one panel while the other stays
the same. The difference also matters for impacts. In seed 12, 2e Cie 1 took
a perforating hit at 4:48.5, was knocked out at 5:01.5 and took another at
5:14.0. The later hit counts toward C5. It cannot explain the earlier knockout.

In seed 1 the first one-second position samples within 100 m of the bridges
show 2e Cie 9 near Lislet at 7:14 and 1re Cie 5 near the Serre at 17:39.
The validation checks use the simulator's condition records. Positions on
screen have coarser sampling.

### Historical limit

The 24e BCC account covers seven destroyed or missing tanks over a longer
action. [The dossier](../../67-montcornet-1940.md) describes why both the
timing and the German deployments are uncertain. This slice omits several
threats present in accounts of the day. The next source check is to place
the recorded losses by company, location and time. It would also help to
distinguish a tank abandoned temporarily from one destroyed beyond recovery.
No armour values, gun data or reference ranges were changed. This analysis
adds no independent historical judgment.

## Repeat the measurement

In a standalone checkout, run the following from the root. The two raw logs
above are the standard output of `validate --stats`. A new build can differ
in its identifier. Use the full precision `#stat` lines and their seed
contributions when comparing. The pre-existing panel covers other cases too.

```sh
cargo build --locked --release -p rb-harness --bin rb
mkdir -p out/recheck
for group in 1-4 5-28
do
  first=${group%-*}
  last=${group#*-}
  RB_WIP=1 RB_THREADS=3 target/release/rb validate --pack data/eras/1940-france \
    --only montcornet --seed0 "$first" --runs "$((last - first + 1))" --stats \
    > "out/recheck/seeds-$group.txt"
done
python3 -B tools/panel evidence out/recheck/seeds-*.txt --out out/recheck/montcornet.html
```

For the linked report, run the following after validation. Each recording
runs the full scenario again. The cache holds about 215 MiB. Run the same
command again to resume after a completed seed. A different binary causes
a new recording. The script refuses to replace files with invalid checksums.

```sh
python3 -B docs/research/montcornet/study.py --rb target/release/rb \
  --logs out/recheck --recordings out/recheck/recordings --jobs 2 --out out/montcornet
```

Open `out/montcornet/index.html` with `replays.html` beside it. Choose a run
and a moment. **Inspect seed** pauses on that event. **Play lead-in** starts
four seconds earlier. Both work without a server. To rebuild just the report
and the two CSVs from a verified cache, omit `--rb`. The script checks recording
and trial identity, reconstructs C3 from knockout events and checks C5 counts
and the per-seed median to the replay's metre precision. The validation logs
supply the original unrounded ranges and the three other measurements.

The pack hash is `75d88b52e41a5b3c`. Both logs report build
`97d6a808879d-dirty`. That label identifies the parent revision only.
The measurement binary's SHA-256 was
`a7f00641ac9a72726efb499eb2dc4b315ed7e37d5a6644417a7a159acbfb91f3`.
The digest below of its tracked source and data inputs was
`4d9a89dfd7bb5767e470bf29725a3ddd56afb96222a20d8047f6f152e77c64e5`
on Linux with Rust 1.100.1. The recordings add the compact hit and crew
snapshots. Their binary has SHA-256
`ea6dbcd5c8c822991676a42a0b377e5875d39bcb8870f52c3e67e8e3d0bb4a54`
and source digest
`f9eda955448a2882bdecddd7d65f23a0a5a569b30f1fc733235cc6ca535a43f3`.
All 28 recording objects matched the earlier series after removing the
two new fields `later_hits` and `loss` from each vehicle.

```sh
git ls-files -z crates data Cargo.toml Cargo.lock rust-toolchain.toml .cargo |
  LC_ALL=C sort -z | xargs -0 sha256sum | sha256sum
```

For seeds 1–4 the clean parent and the optimized engine also returned the
same [state fingerprints](../../08-dev-loop.md) in separate 2,400-second
runs. These compare the fields covered by the command. They cannot
establish historical credibility.

| Seed | State | Events |
|---:|---|---:|
| 1 | `18d9a16603340b429b8c0ffe34bf6c23` | 48,505 |
| 2 | `84cd719491896f910f98858962e76ec4` | 72,253 |
| 3 | `dfef192cc7d458315ee2d88babf1ad8f` | 43,093 |
| 4 | `6cdeb42843767b982aadf16669ebf704` | 49,850 |

```sh
RB_WIP=1 RB_THREADS=1 target/release/rb fingerprint-one --pack data/eras/1940-france \
  --scenario montcornet --seed 1 --limit 2400
```
