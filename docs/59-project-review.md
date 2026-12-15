# 59. Vera Bella project review and work plan

14 December 2026 · Reviewed at `b1f8c9f` · [Framework](01-framework.md) · [Evidence protocol](52-generalization.md) · [Guided replay](../render/examples/index.json)

**The most useful question Vera Bella can answer today is “What could this person have known when they made that choice?”** The same recording can answer it for the person speaking, a listener and an observer. That makes a small, inspectable exercise a useful product in its own right, a test of the simulation and a starting point for a future player role.

Wars remain the subject for the foreseeable future. The mechanisms worth keeping general are people, memory, communication, responsibility, scarce resources, time and physical space. A historical event can have a name in the catalogue and rules for ending a reconstruction without anyone inside it knowing either. A person's belief that they are in a war currently takes zero bits because the model supplies no alternative interpretation. When alternatives matter, the interpretation belongs to that person's beliefs. The [framework](01-framework.md#scope-and-a-persons-interpretation) describes the decision that would justify adding it.

## One event, three accounts

From the repository root, run `python3 -m http.server -d render 8000` and open [Who heard the order?](http://localhost:8000/?gallery=examples/index.json). The three opening views keep the same camera and time. Each opens one person's order trace. The observer can still inspect the whole scene.

| Time | What is in the recording | What the people can infer |
|---|---|---|
| 0 s | The leader starts the first instruction. | The leader knows what was said. There is no reply yet. |
| 7.5 s | Both listeners hear it. Only the addressee adopts it. | The bystander can hear an order without being responsible for it. |
| 8 s | The leader starts a second instruction. | The observer can verify the first adoption. The leader has heard no confirmation. |
| 10 s | The first reply reaches the leader. | The leader can now distinguish a confirmed instruction from an unanswered one. |
| 15.5 s and 18 s | The second listener adopts the second instruction and the reply reaches the leader. | The two clocks differ again. |

The [scenario](../data/eras/1944/scenarios/relay2.toml) is authored. The [recording](../render/examples/relay2.json) uses seed 1. Rebuilding on `797f81e` reproduced the archived `b1f8c9f` recording apart from the build identifier. The [chapter choices](../render/examples/index.json) are editorial. The exercise tests the communication contract. It contributes no historical observation.

## One transfer, two ending times

Open [When is the transfer complete?](http://localhost:8000/?gallery=examples/index.json&scene=drill-team-patient-transfer). The camera follows the practice patient. Compare the **Set down** chapter with the end of playback. The [recording](../render/examples/transfer.json) uses seed 2.

| Time | What to look for | Where the time comes from |
|---|---|---|
| [3 s](http://localhost:8000/?gallery=examples/index.json&scene=drill-team-patient-transfer&t=3) | The bearers can request pickup. The patient is still resting. | The [exercise author](../data/eras/1944/scenarios/drill-team-patient-transfer.toml) set the earliest request time. |
| [3.5 s](http://localhost:8000/?gallery=examples/index.json&scene=drill-team-patient-transfer&t=3.5) | Two pickup records share one patient. | The recorded `care` intervals begin together. The [viewer](../render/js/care.js) also draws the hands reaching before pickup. |
| [12 s](http://localhost:8000/?gallery=examples/index.json&scene=drill-team-patient-transfer&t=12) | The pair walks with a shared load. | The [exercise controller](../crates/sim/src/drills/care.rs) assigns both people their destinations. The time selected for inspection is editorial. |
| [28 s](http://localhost:8000/?gallery=examples/index.json&scene=drill-team-patient-transfer&t=28) | Both bearers release. The task is physically complete. | Both recorded intervals end on this tick. |
| [29 s](http://localhost:8000/?gallery=examples/index.json&scene=drill-team-patient-transfer&t=29) | The exercise can now declare arrival. | The next [whole-second check](../crates/sim/src/experiment.rs) after the release verifies [delivery and rest](../crates/sim/src/scenario_data.rs). |
| [33 s](http://localhost:8000/?gallery=examples/index.json&scene=drill-team-patient-transfer&t=33) | The recording ends. | The author allowed four more seconds after the end rule was met. |

The five seconds between setdown and the end are one second to the next check plus four seconds of continued observation. Counting all five as work would overstate transfer time. The [exercise notes](research/support.md) distinguish the source for equipment mass, the assumed course and the animation choices. The exercise leaves reception by a waiting team and any subsequent queue outside the simulation.

### Replaying both exercises

The two files share the native `fast` build `797f81ea545b` and 1944 pack `5cf1857f3844d286`. From the repository root, make a self-contained copy with the following command. Open it in a WebGL 2 browser and use **G** to switch exercises.

```sh
python3 -B tools/viewer-offline --manifest render/examples/index.json relay2.json transfer.json --out /tmp/exercises.html
```

To check the recordings with the pinned `rb` binary, regenerate them outside the gallery. The separate manifest preserves the chapter choices. The [fixture tests](../tools/test_viewer_stage.py) check the recorded times against those choices.

```sh
mkdir -p out/examples
RB_WIP=1 rb replay --scenario relay2 --seed 1 --hz 1 --no-legacy --thin 6 --out out/examples/relay2.json
RB_WIP=1 rb replay --scenario drill-team-patient-transfer --seed 2 --limit 90 --hz 1 --no-legacy --thin 6 --out out/examples/transfer.json
cmp render/examples/relay2.json out/examples/relay2.json
cmp render/examples/transfer.json out/examples/transfer.json
```

## What runs today

At the reviewed revision there were 115 scenario files in 19 pack directories. The [eight built-in packs](../data/eras/packs.toml) contained 65 ready and 31 work-in-progress scenarios. The other 11 directories contributed another 19 unfinished scenarios. These counts include variants, controlled exercises and alternate maps. Readiness is an authoring decision. Several files can represent one historical event.

| Stage | How it works | What to protect |
|---|---|---|
| Set up | [Pack loader](../crates/data/src/scenario.rs) and [world builder](../crates/sim/src/scenario_data.rs) resolve people, organizations, physical conditions, briefings, schedules and end rules. | Record what was supplied by an author. Keep ending criteria outside a participant's knowledge. |
| Observe | The [kernel](../crates/sim/src/kernel.rs) advances in 0.1-second steps. Deliveries, perception and belief updates have their own timing. | A changed hidden fact should leave decisions unchanged until evidence arrives. |
| Decide | [Controllers](../crates/doctrine/src/lib.rs) implement rules and state machines. Everyone due to decide reads a personal view of the same pre-action state. | Collect requests before settling conflicts. Check that even a menu or refusal reveals only what the person could reasonably learn. |
| Advance | The kernel resolves requests, updates physical state and records events. The [fidelity policy](../crates/sim/src/fidelity.rs) can move quiet groups together and restore detail when needed. | Compare each approximation with individual behavior and account for everyone across transitions. |
| Inspect and repeat | The [experiment loop](../crates/sim/src/experiment.rs) serves the CLI and [browser](../render/LIVE.md). The [harness](../crates/harness/src/main.rs) exports recordings and repeats seeded runs. | Retain the build, pack hash, options, seed, observation window and target platform for comparisons. |

The eight Rust crates have no external Cargo dependencies at the reviewed revision. This simplifies installation and browser builds. It also leaves the project responsible for maintaining agreement between custom parsers, exporters, JavaScript and Python. Small shared fixtures are valuable here.

The simulation, experiment harness and observer viewer now have one playable live role. In [The Day Office](research/day/README.md), you can run the field post or leave your journal with a relief clerk. The [growth plan](18-growth-plan.md#3-live-seat-acceptance-checks) records which checks this covers. Other billets and continuity between engagements remain open.

## Reading the evidence

The [saved panel](panel/heldout-71847c4.json) comes from `71847c4`, four seeds each for 30 scenarios. Every row below uses the scenario file at that revision, including its default ready status when omitted. The historical rows combine the `history` and `battle` sections. Each check compares a statistic to an authored range.

| Held-out checks | Scenarios | Checks | Met | Numerical miss | No value | Checks in a family with a recorded fit |
|---|---:|---:|---:|---:|---:|---:|
| Ready historical cases | 7 | 9 | 3 | 6 | 0 | 9 |
| Ready drills | 6 | 11 | 6 | 5 | 0 | 5 |
| Unfinished historical cases | 15 | 103 | 26 | 64 | 13 | 2 |
| Unfinished drills | 2 | 3 | 1 | 2 | 0 | 0 |
| **Total** | **30** | **126** | **36** | **77** | **13** | **16** |

**106 of 126 checks concern unfinished work.** The original review overlooked two `attacker_fails` checks. Counting those gives 12 whole-scenario outcome checks in 11 cases. One ready case and three unfinished checks met their ranges. All nine ready historical checks share a family with recorded fitting. Four scenarios alone contribute 55 checks. A single overall pass rate would give those cases substantial weight and obscure the lack of independent evidence on ready cases.

### A famous result can be unusual

The historical result tells us one way an episode ended. Selection for fame can favor surprises. Neither that fact nor the selection process tells us the most probable result under a reconstruction. A simulator that usually produces a different winner might be credible. The useful question is which parts of the record it can explain given the information available at the start.

The [audit](../tools/panel_audit.py) now separates whole-scenario outcomes from the other checks. Among the other 114 held-out checks, 32 met the authored range, 69 missed and 13 were undefined. They too need review for exposure and measurement. No historical ranges, labels or scores were changed.

Of the 12 named outcomes, eight occurred in zero of four runs and four occurred in all four. The two Agincourt checks use the same four runs. One asks whether the attacker failed, the other whether the defender held. A failed attack need not imply a successful defense under the model's end rules. Keep both definitions visible and count the case once when discussing coverage.

Under independent draws at fixed settings, the two-sided 95% [exact binomial interval](https://www.stat.ethz.ch/R-manual/R-devel/library/stats/html/binom.test.html) is 0–60.2% for 0/4 and 39.8–100% for 4/4. All twelve include one half. These intervals describe **simulation sampling uncertainty** for each named event. Historical uncertainty also involves who was present, who knew what, which episodes were recorded, and how the model represents people. Running more seeds addresses only the sampling issue. The audit omits intervals when it cannot recover an integer count from a full-precision share.

For a new case, specify the event window and at least one measurable intermediate observation before scoring. Preserve the alternatives that could reasonably have happened. Use a majority threshold only when there is separate evidence for a frequency. When an outcome is rare in runs, check whether plausible starting conditions can produce it and whether the reported reasons and chronology make sense. Resist tuning a scenario until its famous result becomes typical.

The [Paris post exercise](research/post/README.md) puts this distinction in a player's hands. A clerk chooses how to distribute copies using only previous receipts. The player can change one morning and see the same birds bring different mail. In the first flock one such change can rescue a late delivery. In the same flock under Winter no plan can meet even one deadline. Historical calendar counts allow a separate check of arrival estimates. They cannot establish which fictional shift was more likely.

At `b1f8c9f`, the register omitted seven held-out cases covering 24 checks, plus three fitted cases covering nine checks. The [updated register](panel/families.toml) retains the previous names alongside the actual pack and scenario names for Merville, Lechaeum and La Haye Sainte. It adds the missing drills and conservatively groups three related CDEC exercises. This changes family accounting while leaving every saved measurement, range and role intact. The panel now has 25 held-out families. Sixteen held-out checks have a family link to fitting, including drills. Absence of such a link cannot establish independence.

The [audit](../tools/panel_audit.py) reads the scenario definitions, bands and fit annotations at the measured revision. By default it applies the working register and records its SHA-256. Pin the register separately for a published comparison. The first command below reproduces the gaps found in the review. The others check the reconciled inventory. These commands need Git history and Python 3.11 or newer. They submit no simulations.

```sh
python3 -B tools/panel audit docs/panel/heldout-71847c4.json --registry-rev b1f8c9f
python3 -B tools/panel audit docs/panel/heldout-71847c4.json --strict-families
python3 -B tools/panel audit --rev HEAD --strict-families
```

Use `--out NEW.json` for per-check records and the group summaries. An undefined statistic, an unrun case and a numerical miss have different meanings. For a delay, give the proportion of runs where the event occurred and the time among contributing runs. Retain the runs where it never happened.

Keep three results separate in release notes. Engineering tests check software contracts. Familiar cases measure regression. A prospective study needs a sampling frame, a frozen question, independent outcomes and a simple baseline before it can say what detail adds. Use the [existing freeze and score protocol](52-generalization.md) for that work.

## Changes made after the review

| Finding | Change and verification | Remaining assumption |
|---|---|---|
| A controller could read original words and true origin after a misunderstanding. | [Receipt](../crates/core/src/c2.rs) carries understood content and an explicit header. Decisions that need a location consult perception or memory. A [paired test](../crates/sim/tests/observations.rs) changes the original code and location while the receipt stays fixed. | The header still assumes recognizable identity, affiliation, destination, channel and timing. Internal belief integration still has access to the original and can assign precise locations. Audit those assumptions separately. |
| A shared parent gave everyone exact starting positions, including artificial coordinates for people waiting off the map. | [Initial position briefing](11-scenario-authoring.md#2-template) offers organization, unit and no shared positions. Waiting people are excluded both ways. The [pilot](60-briefings.md) found a case where movement changed despite identical speech. Exact allocation saved 40.2% of briefing storage on the largest roster tested. | Existing scenarios default to organization. Within a large shared briefing the number of records still grows quadratically. |
| A remote edit could block later observations or reach a listener through an unrelated message. A late arrival could infer a temporary partition from the counters. | [Personal maps](61-personal-maps.md) now replay observations independently and advance counters when the reader's own map changes. A path report gives the listener a separate claim. Readers share the large terrain arrays. | Personal maps remain optional. Everyone starts with the same exact layout. Observations of a moving feature at different places need more study. |
| Two speakers can repeat the same observation. The listener needs to know whom each speaker credits. | [Two voices, how many witnesses?](62-witnesses.md) records an attributed place report and compares an echo, an independent account and a second look. The reply changes when only the named witness changes. | A name is a claim. Two names may share a source. The exercise uses a scripted reply rule and exact locations. |
| Global message numbering affected unrelated reception draws. | Started transmissions have a sender-local sequence. The listener and sender now identify the random stream along with that sequence and seed. A refusal spends neither ID. [Relay](../crates/sim/tests/relay.rs) and [communication tests](../crates/comms/src/tests.rs) check numbering and sampled reception. | This changes seeded streams across versions. Altering the same sender's history can still affect later draws. Real interactions can change the course of events. |
| The viewer required generated files to demonstrate a short exchange. | A [tracked example](../render/examples/index.json), paused trace chapters, fractional event times and [offline export](../tools/viewer-offline) make the exchange reproducible. Empty groups are omitted and an exercise can display “Completed”. | This is an observer tool. Selecting a person still allows access to information outside that person's view. |
| Aliases and unfinished scenarios were easy to miss in a score. | The audit exposes readiness, section, outcomes, fit overlap and missing registrations. [Tests](../tools/test_panel_audit.py) check the saved panel, an older register and the committed inventory. | Registration tracks exposure. It cannot prove the sources were sampled independently. |

The simulation still contains assumptions specific to the current domain, including two sides in several reports, command roles and outcome names. Keep these visible in scenario definitions, doctrine and reporting. For shared code, ask whether the same rule works for an unanswered request, a delayed arrival or a handover in an exercise. A new universal mode or taxonomy would add complexity before a case requires it.

## Coordinated next steps

**15 December 2026 · One operational day.** We stopped at an eight-hour shift with one
player role, the same two couriers throughout, incoming pigeon post, limited receiving
capacity and a closing audit. The [results](research/day/README.md) include two independent
movement references, eight paired days and a gap in the predicted cost of carrying weight.
Before adding roles, let a new player try to explain a decision using only their journal.
Before changing the energy equation, check the size of the gap against another load series.

The following order keeps the current historical focus. Each item has a concrete way to decide whether to continue.

| Priority and area | Next deliverable | Decision check |
|---|---|---|
| 1 · Perception and data | Give the [listener](62-witnesses.md) a choice of whom to ask. Compare a request to repeat with a request to look again, keeping the time available fixed. | Can the listener obtain new evidence before a decision is due? Count avoidable delays and wrong decisions, including unanswered requests. |
| 2 · Viewer and authoring | Add a disputed reconstruction beside the relay and practice transfer. Distinguish evidence from each witness, the author's decisions and what the simulation produces. | A newcomer can explain one choice, name the evidence available then and identify an uncertain premise. The gallery can be rebuilt without losing chapter choices. |
| 3 · Research | Freeze one question on a consecutive record series. Agree on missing cases, a simple baseline and an independent outcome key before running it. | A second reader can reproduce the score and identify any advantage of the detailed model. If it adds none, publish that result. |
| 4 · Organization and scale | Add one layer of responsibility. Compare a quiet march, an active encounter and a support queue, with stable identities and a report moving up the hierarchy. | Account for every person, handover and wait. Report peak memory, simulated seconds per second, seeds per CPU-hour, viewer startup and seek time. Compare a fixed history and a complete run. |
| 5 · Player role | The [postal desk](research/post/README.md) led to a [live shift](research/day/README.md) on the relay roster. The next check is a first-time playtest. | Can a player tell which deliveries they know about, which are uncertain and what they would change? |
| 6 · Expansion | Add a case or era when competing explanations predict different observations. | State in advance which observation would distinguish them. Preserve the old cases as regression controls. |

A good first handover case already exists. In the [synthetic station exercise](research/aid/README.md), keeping a passage open reduced waiting outside from 423 to 213 patient-seconds. Departures stayed at 12. A final count hides that effect. Connect one completed transfer to the station and return a message about availability, keeping the two clocks and all unfinished work visible.

The [scale work](scale-performance.md) demonstrates a 3,321-person march. The [1,696-person reconstruction](research/structure/README.md) has six organizational roots and two declared levels. The next useful test is whether another level changes what people know and when they know it. Preserve the current crate boundaries. Split the large [individual controller](../crates/doctrine/src/individual.rs) by decision responsibility with trace tests before changing priorities. Move the [process-wide pack](../crates/sim/src/pack.rs) into an explicit experiment context when a client needs concurrent packs.

For maintenance, attach each experimental switch to a question, a comparison and a condition for removal or adoption. Keep the [calibration ledger](28-calibration-ledger.md) separate from prospective evidence. Before opening contributions more widely, document the standalone check sequence, asset credits and intended licenses for code and packs.

## Verification and limits

A clean source archive of `b1f8c9f` and the edited build produced identical parsed replay records apart from `meta.build` for `relay`, `relay2` and `drill-team-patient-transfer`, seeds 1 through 4. Repeating all twelve on the edited build matched again. These comparisons used native `fast` builds, the normal scenario horizons, `--hz 1 --no-legacy --thin 6` and `RB_WIP=1`. The archived example uses those options. The earlier review used a separate recording from `b53ba3e`.

The briefing and viewer follow-up on 15 December passed 431 Rust tests with five ignored. Two tests that shared one process-wide setting initially interfered when run together. They now serialize that setting within the test binary. All eight built-in packs loaded. The Python tooling and four research suites passed 77 tests in total. The browser checks cover chapter selection, playback, transport and the offline copy. Later checks cover [personal maps](61-personal-maps.md#reproduction) and [attributed reports](62-witnesses.md#scope-and-checks). For shared-machine builds follow the [development loop](08-dev-loop.md). The small source checks are in [the relay tests](../crates/sim/tests/relay.rs), [viewer packaging tests](../tools/test_viewer_stage.py) and [browser test](../tools/test-loading.mjs).

These checks establish behavior on the sampled runs. The old historical panel was audited from saved data. It was not rerun on the edited engine, and the historical sources have not been independently adjudicated. The default map still supplies current terrain unless believed maps are enabled. None of the 115 scenario files at the reviewed revision enabled that option. Treat an observer overlay and a future restricted player view as separate interfaces.
