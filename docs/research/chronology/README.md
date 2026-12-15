# Who was there yet?

An entry in a roster, a person's presence in the scene and a recorded start of activity can have three different times. Mixing them produced a particularly clear error in a D-Day reconstruction. One person was wounded **87.5 seconds before the glider carrying him was due to land**.

[Plan fixed before the runs](protocol.md) · [First events by person](evidence.json) · [Group summaries](summary.csv) · [Build the interactive timeline](#reproduce)

We inspected 22 opening windows in four historical families. We corrected one setup rule and one mistaken source attribution. No outcome band, behavioral parameter or winner was used to select the change. The evidence is diagnostic. The builders had seen these sources and earlier runs, including [a wider experiment at Bénouville](../../51-benouville-1944.md).

## Bénouville, 6 June 1944

**What the record establishes.** The [2nd Oxfordshire and Buckinghamshire Light Infantry war diary, Appendix A](https://www.pegasusarchive.org/normandy/war_2ndOxBucks.htm) places 24 Platoon one minute after 25 and 14 Platoon another half minute later. It places 17 Platoon at the river bridge before a transfer to the canal bridge. The transcription puts the first landing at 00:25. The reconstruction uses 00:16, discussed in the [dossier, §10](../../43-encounter-dossiers.md). The relative landing sequence survives that disagreement. Exact seconds are modeling choices. The transfer at +900 s is the file's estimate.

**What happened in the simulator.** A preloaded instruction to wait left later groups physically present, able to hear others, change state and move. The scenario now uses the existing arrival mechanism for two later loads, including both engineering groups, and the river transfer. Their instructions are unchanged. The [generator](../../../tools/gen/1944-benouville/forces.py) and the [generated scenario](../../../data/eras/1944-british/scenarios/benouville-canal-bridge.toml) agree. The only five changed data values are entry times. We also corrected the comments to reflect the roster actually built, 107 British participants and 26 German infantry plus six crew.

| Elapsed time | Original British roster present by this time | Revised entrants to date |
|---|---:|---:|
| Opening through just before 60 s | 107 | 29 |
| 60 s through just before 90 s | 107 | 56 |
| 90 s through just before 900 s | 107 | 83 |
| 900 s through the end at 930 s | 107 | 107 |

These are cumulative entries. Someone subsequently unable to continue is still in the count. The table checks an input we supplied. It gives no independent credit for predicting the landings.

### Follow person 64, seed 2

This is a simulation ID in 14 Platoon. The diary gives no individual with this trajectory.

| First event | Original, seconds | Revised, seconds |
|---|---:|---:|
| Present | 0 | 90 |
| Message received | 0.5 | 90.5 |
| Wounded | 2.5 | Unobserved |
| Spoke | 3 | Unobserved |
| Change of nerve | 3 | Unobserved |
| Moved 10 m from entry | 149.4 | 245.9 |
| Moved 50 m from entry | 328.5 | 414.0 |

A receipt includes overhearing and partial or garbled messages. It does not establish understanding. “Unobserved” means through 930 seconds. This example was selected after inspecting the records. The table below covers every member of the three later groups in seeds 1–4. A person on two seeds contributes two simulated observations.

| Original group | Person observations | Received before entry was due | Spoke | Moved 10 m | Nerve changed | Wounded |
|---|---:|---:|---:|---:|---:|---:|
| Second load | 108 | 108 | 20 | 3 | 0 | 0 |
| Third load | 108 | 108 | 21 | 11 | 2 | 1 |
| Transfer from river | 96 | 96 | 16 | 23 | 5 | 0 |

All event columns use strict cutoffs and overlap. All 216 later glider observations already had receipts before 60 s. Ten of the third load's eleven premature 10 m crossings occurred in that first minute, the remaining one between 60 and 90 s. One member of the river transfer even covered 50 m before the assumed transfer. Across all 312 later observations the revised model had **zero** entries or measured events before the specified bounds. By 930 s, 206 of 216 later glider observations had crossed 10 m, compared with 193 originally. Only 30 s of follow-up are available for the river group.

**A remaining puzzle.** The diary describes immediate action by the first platoon. Looking specifically at its 22 modeled members after the audit, only 1, 1, 2 and 2 people respectively had displaced 10 m by 60 s in the revised runs. None reached 50 m by 90 s in either version. The text gives no matching count, and some people had other responsibilities. This is a reason to inspect the delay to starting work. It gives no basis for forcing a crossing time. The static wreck outlines are still present from the beginning and the pack checker warns that seven initial coordinates extend beyond the map. The comparison left both features fixed.

## Three checks on the interpretation

| Episode | Record and measurement | What we learned |
|---|---|---|
| Merville, 6 June 1944 | The [9th Parachute Battalion diary for 6 June](https://www.pegasusarchive.org/normandy/war_9thBatt.htm) places the orders group at 04:00 and the start of the assault at 04:15. At 04:00 [the scenario](../../56-merville-1944.md) already gives the parties their instructions. | By 180 s, 143 of 192 person observations had crossed 50 m. At least six of twelve had crossed in 15 of 16 party observations. Their median sixth crossing was 64 s. In the sixteenth only five crossed. The diary's collective milestone is outside this window. Assembly, travel and commencing the recorded task need separate observations. |
| Delville Wood, 15 September 1916 | The [14th Division narrative](https://sites.google.com/site/landships/home/narratives/1916/15-september-1916-supporting-14th-division) distinguishes a plan for 05:30 from the account of followers moving behind a column. This secondary reconstruction leaves the exact start uncertain. | In both versions all 41 members of the 6th KOYLI group were present from 05:15. Before the next instruction, 17, 18, 17 and 17 moved 50 m in the D1 scenario, versus 5, 10, 6 and 10 in its companion. The variants share a family. Hiding the group until the next instruction would erase valid possibilities. |
| Rorke's Drift, 22 January 1879 | [Chard's report of 25 January](https://samilitaryhistory.org/misc/rorke.html) describes seeing an initial 500–600 at about 16:30, followed closely by the main body. The 16:45 marker in our dossier is an inference. | In both 30 s windows, half the following group crossed 10 m in 17.1 s, half the first in 17.6 s. The roster roots contain 401 and 601 people. They began in different places. Starting to move earlier does not establish appearing first to an observer. We corrected the attribution and kept the simulation unchanged. |

The 1916 regression test also expected an event in every scenario because the original fixtures both included it. The two additional Flers windows omit it. The [test](../../../crates/sim/tests/era1916.rs) now checks presence in the original fixtures and absence in the two Flers cases. It still checks determinism for every listed scenario.

## How to use these results

1. **Reject impossible histories early.** Check the roster against the account, then the event stream against the roster. A person can be present without moving. An event before that person's entry contradicts the local reconstruction.
2. **Preserve uncertainty about the observable.** The next useful comparison at Bénouville and Merville is to distinguish time spent receiving instructions, getting organized and actually moving. Follow the same people and include those who never start. The two cases suggest opposite timing problems. A universal delay could make one worse.
3. **Keep a changed premise separate from evidence.** The audit tests the known arrival correction and the waiting control on every reproduction. The other movement results are observations. They do not become hard-coded target times. Reassess the explanation against a different record before changing a general behavioral rule.

## Reproduce

The offline report is built from the saved observations. Python 3.12+ is sufficient. No simulation, server or network is needed to explore the saved runs.

```sh
python3 -B docs/research/chronology/study.py --out /tmp/history-clocks
python3 -B tools/test_chronology.py
```

Open `/tmp/history-clocks/report.html`. Choose a group, an event and a seed. Step across the landing with the two adjacent time buttons. The upper graph shows cumulative counts. The lower register covers the entire observation window. An empty time in the CSV or a JSON null is an unobserved event. In the CSV, `early_*` means observed before `reference_s`. For a partial window `covered=False`. A blank reference leaves the early counts undefined. The time by which half have moved uses all original members as its denominator and each person's first displacement from their entry point. They need never be moving simultaneously.

The [read-only command](../../../crates/harness/src/cmd/chronology.rs) uses the standard experiment clock, initial organizational roots and actual log events. It accepts a single scenario and seed. Arrival is at the start of a tick. Displacement is measured at tick end. The study archives just the selected groups. Short windows can receive a terminal scenario label when the requested limit is reached. The audit never scores these labels.

For a new measurement on a standalone machine with Git history, run the following from the repository root. Follow the [development loop](../../08-dev-loop.md) on shared machines.

```sh
cargo build --locked --profile fast -p rb-harness --bin rb
target/fast/rb chronology --pack data/eras/1944-british --scenario benouville-canal-bridge --seed 2 --limit 930 > /tmp/one-clock.json
RB_THREADS=1 RB_SIM_THREADS=1 python3 -B docs/research/chronology/study.py --rb target/fast/rb --out /tmp/new-clocks
```

The measured binary was `7660cb3320ba`. The original data came from that revision and the revised Bénouville pack from `5352500b7051`. The [script](study.py) uses one executable for both versions. Other cases stay on the original data. The archived trials used identical staged copies of these files. The two British pack hashes are `2f4dc0e34fb13ae8` and `7dfb1de4f0ca6815`. A fresh build records its own version. Use `--revision HEAD` to examine subsequent changes to the Bénouville data against the same controls. The narrative in the interactive report refers to the archived measurements. For new studies inspect the regenerated CSV.
