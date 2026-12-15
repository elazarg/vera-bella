# Field day

15 December 2026 · [Protocol](protocol.md) · [Course controller and referee](../../../crates/sim/src/drills/grounds.rs) · [Authoring](../../11-scenario-authoring.md#29-training-grounds) · [Replay data](../../../render/SCHEMA.md#training-grounds)

**Do the people obey the exercise rules, and what does that cost?** The rules
give us predictions we can test without stipulating a winner. We can check
whether the second runner leaves early, a penalty is ever waived, or a hospital
receipt appears after a cancellation. The simulation supplies the times.

## Watch a pair

From the repository root, run `python3 -m http.server -d render 8000` and
open [Field day](http://localhost:8000/?gallery=examples/grounds/index.json).
The sixteen recordings all use seed 1. The buttons select another recording.
**Play from start** runs the whole exercise. Click a runner for time spent at
the boards, their own briefing, amber crossings and paint marks.

* Choose **Relay**, **Practice**, **Paint on**. Follow the gold card. A pink
  tag stays with the runner when the card passes. In **Emergency** the runner
  waits for green. Watch the last three metres to see why Blue can still get tagged.
* Compare **Shuttle** with **Pack**. **Finish** shows both lanes' elapsed
  seconds and simulated energy. The pack adds 12 kg per person.
* In **Dispatch** the relay card releases the flight request. The two bearers
  can start independently. **Load** shows where the tasks meet. The card time
  stays on screen while the patient travels to the hospital off site.

## What changes

Every leg has a stop three metres before its line. A deterministic clock per
leg applies to both lanes. It shows amber for four seconds in every nine.
The clock is independent of the briefing, scoring and roster. A runner's
controller gets that assignment, the time and its own observations. The
referee reads positions and records crossings and exchanges.

| Factor | First condition | Second condition |
|---|---|---|
| Briefing | Practice resumes on the next decision after the stop | Emergency waits for a decision with green showing |
| Scoring | Timed records each amber crossing | Paint adds a visible tag and three seconds before the next turn, exchange or finish |

A personal briefing is a simple rule about the meaning of a light. People in
one world can hold different briefings, as the [mixed test](../../../crates/sim/tests/grounds.rs)
demonstrates. The paired runs give all runners the same instruction. Neither
setting represents fear, injury risk, fighting or a change to the entire world.
The paint is an umpire's mark at a station. There are no projectiles or
impacts. A hold consumes simulated time, so it can change later crossings.
All courses use the same movement and energy models as other scenarios.

A relay runner must stop at their mark. Both partners must then remain on
their own marks for one uninterrupted second. Moving away restarts that clock.
The card represents permission for the next participant to start. The gold
envelope is a viewer annotation. The service in Dispatch is the existing
[practice air ambulance](../../63-air-ambulance.md).

## Results for seeds 1–16

The [protocol](protocol.md) was committed before the first measurements.
These are 256 runs with 448 lane finishes. Each row uses the same 16 seeds.
The first three courses have two lanes each. Dispatch has one relay and a
separate receipt outcome. The two lanes share clocks, and the four conditions
repeat the same people. Treat these as paired observations.

Seconds are lane means from the start signal at 2 s through the last hold.
Work is the mean simulated energy in kJ summed from assignment to crossing
on each leg. It includes checkpoint waits and excludes exchange and scoring
holds. The last three columns are counts across lanes. First amber counts
first-leg amber crossings, before any penalty could affect a later leg.

| Course | Briefing | Paint | Finishes | Seconds | kJ | First amber | All amber | Tags |
|---|---|---|---:|---:|---:|---:|---:|---:|
| Shuttle | Practice | Off | 32/32 | 35.47 | 30.76 | 12 | 50 | 0 |
| Shuttle | Practice | On | 32/32 | 41.19 | 30.76 | 12 | 61 | 61 |
| Shuttle | Emergency | Off | 32/32 | 40.57 | 31.33 | 2 | 14 | 0 |
| Shuttle | Emergency | On | 32/32 | 41.69 | 31.29 | 2 | 16 | 16 |
| Pack | Practice | Off | 32/32 | 35.93 | 35.17 | 12 | 54 | 0 |
| Pack | Practice | On | 32/32 | 41.56 | 35.17 | 12 | 60 | 60 |
| Pack | Emergency | Off | 32/32 | 40.90 | 35.74 | 3 | 16 | 0 |
| Pack | Emergency | On | 32/32 | 41.99 | 35.69 | 3 | 17 | 17 |
| Relay | Practice | Off | 32/32 | 24.45 | 18.77 | 22 | 53 | 0 |
| Relay | Practice | On | 32/32 | 29.45 | 18.80 | 22 | 51 | 51 |
| Relay | Emergency | Off | 32/32 | 29.07 | 19.29 | 6 | 16 | 0 |
| Relay | Emergency | On | 32/32 | 30.58 | 19.30 | 6 | 15 | 15 |
| Dispatch | Practice | Off | 16/16 | 15.20 | 12.24 | 11 | 17 | 0 |
| Dispatch | Practice | On | 16/16 | 19.45 | 12.32 | 11 | 19 | 19 |
| Dispatch | Emergency | Off | 16/16 | 18.70 | 12.63 | 3 | 5 | 0 |
| Dispatch | Emergency | On | 16/16 | 19.82 | 12.65 | 3 | 5 | 5 |

**The pack always cost energy.** All 128 matched pairs used more, averaging
about 4.4 kJ extra. Elapsed time increased in 96 pairs, tied in 22 and fell
in 10. Consider Coral in seed 12, practice without paint. The extra load
moved the final board arrival from 35.3 to 35.6 s. Both resumed at 36.0 s.
The loaded crossing came at 37.2 s and the unloaded crossing at 37.3 s.
One simulation tick separates them. The stop, decision schedule and position
tolerance limit how much we can infer about speed from this test.

**Fewer tags could cost time.** With paint on, emergency relay teams collected
15 tags against 51 in practice. The extra waiting still left them 1.125 s
slower on average. Changing paint never changed a first crossing for the same
briefing. After a penalty, the same team can encounter a different light.

**A card finish alone never counted as a hospital receipt.** Each condition
produced 11 receipts and five cancellations, on seeds 2, 5, 9, 10 and 16.
All 20 cancelled runs ended at the 100 s limit. Across 44 completed transfers,
the litter arrived first 44 times and the aircraft first zero times. All
64 cards arrived before litter setdown. The separate [air ambulance exercise](../../63-air-ambulance.md)
covers the other arrival order with an earlier request.

After viewing the first recordings we separated the two handover marks by
0.9 m so partners stood side by side. We repeated all runs. Every lane's
event times, marks and reported energy stayed identical. The geometry, loads,
penalties and instructions are authored exercise inputs. These times establish
a regression baseline for the model. Historical performance would require
independent training records and comparable conditions.

## Reproduce

With a built `rb` binary, run the following from the repository root.

```sh
rb=target/release/rb
"$rb" grounds --seed 1
"$rb" grounds --runs 16 --json > /tmp/field-day.json
"$rb" replay --scenario drill-ground-relay --variant emergency --variant paint --seed 1 --limit 90 --hz 5 --no-legacy --thin 1 --out /tmp/relay.json
tools/grounds-gallery --rb "$rb" --out /tmp/field-day --html /tmp/field-day.html
node tools/test-grounds.mjs /tmp/field-day /tmp/field-day.json
```

The courses remain experimental and are directly addressable by name.
`node tools/test-grounds.mjs` checks the published recordings without a build.
The gallery tool accepts another `--seed`. For example, seed 2 shows the
dispatch cancellation. A single replay also opens in the regular viewer.
