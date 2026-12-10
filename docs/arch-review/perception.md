# What a person sees and what a run pays for

Review of `226cf85`, December 2026. The reference case is the first 300 simulated seconds of
Hougoumont, seed 1, with 1,690 people. The formation model is an opt-in experiment.
The pilot was cheaper on each fixed scene history but produced a much more expensive history
when it drove the simulation. It still enumerated over a billion individual candidates on
the default history. Its quantity labels could also survive screens that hid most members.
The independent change to parallel event observation reduced default elapsed time by 24%.

## Running two observers on the same history

Two exclusive four-core runs each carried two instances of `HumanSenses`. Both read the same
world, stimuli and schedule at each of the 600 perception steps. Each kept its own tracks,
percepts and caches across steps. Only the designated model fed belief integration and
the controllers. The models alternated which went first. The second run switched which
model drove the world. This measures the cost of interpreting a given history, including
how each model builds its caches. It also measures how much more work a different history
creates. The shadow observer sees the driving world's beliefs. Its outputs do not constitute
an independent playthrough.

| History driving the simulation | Perception reading that history | Vision of people and groups | Transient visual events | Hearing | Total inside senses |
| --- | --- | ---: | ---: | ---: | ---: |
| Default | Default | 40.70 s | 29.50 s | 1.55 s | 71.99 s |
| Default | Formation pilot | 41.14 s | 25.78 s | 1.53 s | 68.70 s |
| Formation pilot | Default | 60.42 s | 67.54 s | 1.42 s | 129.65 s |
| Formation pilot | Formation pilot | 55.73 s | 63.04 s | 1.44 s | 120.47 s |

Times are elapsed seconds within each model, summed across perception steps. The total also
includes preparation and thrown objects. Timers and two resident sets of caches affect
absolute times. These are one measurement per cell. Queue jobs 2717 and 2718 contain the
step-level counters in stderr and the driving run's summary in stdout.

On *either* history the pilot cost less overall. Switching to the pilot-generated history
added roughly 52 s to the pilot and 58 s to the default model. It had only 0.7% more actual
looks and **fewer** incoming stimuli (217,472 versus 227,154). Their distribution, the scene
geometry and the people who could see the events mattered. In the default model on its own
history the busiest 60 of 600 steps accounted for 97.6% of transient visual-event time. A
single average in microseconds per person masks those bursts.

On the default history there were 925 thousand actual looks, 605 million entries visited in
enemy lists and 507 million entries returned in nearby-friend lists. The pilot still visited
all 605 million enemy entries and gathered all 507 million friend entries. It skipped 79.6
million enemy entries inside the loop and filtered 60.5 million friend entries after gathering
them. It visited 11.1 million observer–patch pairs, tested visibility for 3.66 million and
emitted 2.08 million group impressions. Computed sight lines fell from 34.4 to 31.5 million.
The group model saved work inside the loops. Skipping whole lists before generating them
would remove the cost that remained in both runs. [Candidate lists](../../crates/senses/src/pairs.rs) ·
[Observer loop](../../crates/senses/src/lib.rs) · [Patch construction](../../crates/senses/src/formations.rs)

The earlier uninstrumented four-core run spent 75.2 of 103.8 elapsed seconds in all of
perception. At the same workload, eliminating that entire stage would still leave 28.6 s,
a maximum whole-run speedup of about 3.6×. A tenfold full-run improvement would have to
reduce work in several stages. Peak memory on the two natural trajectories was 1,302 MB
in the default run and 1,152 MB in the pilot.

The transient event pass distributes a single event to many observers. One check uses the
presence of a previously successful sight-cache entry as evidence, regardless of the entry's
geometry key or age. Changing which pairs populate the
cache can therefore change what someone sees, even on the same world history. Give evidence
an explicit lifetime and keep memoization an implementation detail before sharing visibility
across observers. Adjacent people can see opposite things through a gap. Shared candidate
lists and conservative bounds can still help both. [Event observation](../../crates/senses/src/lib.rs)

## The group a person can actually see

A repeatable open-ground fixture placed 14 standing people in a line, 1.5 m apart. A stationary
observer 220 m to one side received one `Dozens` mark. Translating the people **and** the
observer 13.5 m along the line produced zero group marks. The two world-grid cells then
contained seven people each, below the threshold of eight. In a third run, two short screens
halfway across the line of sight left openings to only four of the 14 centres, including all
three sample positions. The observer again received `Dozens`. These tests exercised the
Rust sensing path. Zero group marks still permits the individual detection model to run.

The grid origin, roster identity, group membership and exact side all come from the world.
Good acceleration structures can use that information internally. The observer needs evidence
for the resulting claim. Two touching groups from different units are currently split by their
roster IDs. Three clear samples deliver immediate recognition without the individual search
model's attention or dwell. Between the detail and group limits a body can be coarse, then
beyond the group limit the code attempts individual detection again. These rules can change
both the observer's certainty and the amount of work abruptly. [Group observation](../../crates/senses/src/formations.rs)

**A workable model of number has several sources of knowledge.** A person might pick out
three distinct people, briefly see a crowd moving left, remember yesterday's roll call, or
receive a report. A count can be precise when someone has actually counted. A quick glimpse of
a crowd warrants a rough magnitude and direction for the part in view. Lab research supports
rapid small-set recognition, approximate numerosity and ensemble impressions such as common
motion. It supplies no field distance or universal vocabulary for this game. Projected spacing,
occlusion, attention and observation time are better inputs to a first experiment than true
unit strength. The breadth of the estimated magnitude is a modeling choice. [Anobile,
Cicchini & Burr](https://pmc.ncbi.nlm.nih.gov/articles/PMC5040510/) · [Whitney & Yamanashi
Leib](https://www.annualreviews.org/content/journals/10.1146/annurev-psych-010416-044232)

| Part of the simulation | Current evidence reaching the person | First change to evaluate |
| --- | --- | --- |
| Scenario start | Every person gets an exact position for everyone under the same root unit. For this roster the six roots have 602, 602, 189, 99, 99 and 99 members. That creates 788,242 directed friend marks before anyone looks. | Give the starting briefing an explicit scope. Distinguish people met during assembly, a known roster, and a unit's last reported location. [Initialization](../../crates/sim/src/kernel.rs) |
| Seeing a group | A patch copies size from its membership and friendliness from its unit. Each nonfriendly mark feeds the direct threat sector. | Estimate apparent extent, density and common motion from the visible part. Keep allegiance unknown when cues are insufficient. [Formation marks](../../crates/core/src/belief.rs) · [Situation update](../../crates/senses/src/situation.rs) |
| Remembering | A group mark lasts until the next belief update. Individual contacts have age and position uncertainty. Resolving a group can leave old individual memories alongside its fresh group mark. | Maintain a short-lived local group track. Test loss of sight, reacquisition, merging and splitting so a person who emerges from a group does not become a second piece of independent evidence about its strength. [Integration](../../crates/senses/src/integrate.rs) |
| Decisions and reports | Close-order controllers read individual contacts and friends. The group cue contributes a direction to the situation estimate. Its size and motion have no direct decision consumer. The contact report carries an integer count. | Expose the same uncertain estimate to a controller, a report recipient and eventually the human seat. Track observation time and source through forwarding. [Controller](../../crates/doctrine/src/close_order.rs) · [Message types](../../crates/core/src/c2.rs) |
| Simulation fidelity | At Element fidelity a leader can receive exact up/down totals for a nearby friendly element after one centre sight check or a proximity hearing check. The separate formation pilot produces a coarse size category. | Test the same scene from the same seat under both fidelity levels. A change in computational detail should preserve the kinds of facts available to the observer. [Element cues](../../crates/senses/src/lib.rs) |

A first implementation could represent a glimpse as a visible region, rough extent and
motion, with separately supported judgments of magnitude and affiliation. A few clearly
separated people can retain individual tracks. For a larger separable set, estimation error
can grow with apparent quantity. In a dense or screened group “a crowd moving left” can be
the whole observation. Match a later glimpse to the earlier one by overlap and motion.
Repeated looks through the same opening and repeated reports of the same sighting should
carry correlated uncertainty. This allows a person to relay “several people still visible
near the gate” while the simulation continues to account for every body. The first acceptance
case can be a crowd walking through a doorway, with people on both sides describing it.

## What the battle outcomes establish

In the original 300 s comparison, the summary's combined “incapacitated” count rose from 81
to 176. The pilot run included 71 surrenders and four deaths on the side the report labels British.
The default run included zero of each. Surrender sets `out_of_action`, which qualifies for this metric.
This is a change in collective behavior with physical casualties as well. At 90 s the three
paired Hougoumont seeds had zero British incapacitations in both configurations. At Maida,
neither side had fired by the end of those three 90 s comparisons. Agreement at that horizon
says little about later group behavior. [Summary definition](../../crates/sim/src/stats.rs) ·
[Person state](../../crates/core/src/person.rs)

Three interventions isolated parts of the pilot, again at 300 s on seed 1. “Friendly only”
and “other side only” apply from each observer's perspective on both sides.

| People grouped | Direct group cue to threat estimate | Out of action, defending / attacking | Prisoners, defending / attacking | Actions refused |
| --- | --- | ---: | ---: | ---: |
| None | — | 1 / 80 | 0 / 0 | 128 |
| Friendly only | On | 1 / 80 | 0 / 0 | 120 |
| Other side only | On | 24 / 109 | 14 / 13 | 12,958 |
| Both | On | 82 / 94 | 71 / 0 | 10,435 |
| Both | Off | 82 / 94 | 71 / 0 | 10,435 |

Disabling the direct group-to-threat update reproduced all 29 lines of the full pilot's
deterministic summary. Grouping the other side alone was sufficient for a large divergence.
Grouping friends changed its consequences substantially when the other side was grouped too.
Those interventions implicate the replacement of individual evidence, including its effects
on tracking and later sensory cues. They do not identify the first individual decision that
caused a surrender, or establish which run is more plausible. Queue jobs 2732, 2738 and 2739
contain the intervention results.

The project already has different instruments for different questions. Use fingerprints for
an exact change, observer fixtures for what can be known, and paired scenario runs through a
relevant event for the consequences. A watch on a named observer should show what changed
first and which belief reached a decision. The replay shows the world from above and omits
most personal beliefs. `rb probe` now prints the selected person's formation marks. At 1 s,
Hougoumont observer 0 had **15** separate group impressions (ten `Many`, five `Several`),
zero individual contacts and 98 friend marks. All 15 groups were marked unrecognized as
friendly. These are pieces of the visible scene produced by the grid. Treating them as
15 distinct formations would introduce another counting error. Reproduce with
`rb probe --scenario hougoumont-1815 --variant formation_perception --out 0@1`. [Probe](../../crates/harness/src/cmd/probe.rs) ·
[Replay scope](../../render/SCHEMA.md)

Valley of Tears supplies an independent warning about validation. The authored disengagement
rule uses an accumulated loss count, and one of the success bands measures accumulated losses.
Passing both is partly a consequence of how the run stops. Fresh seeds test variation under
those assumptions. Historical generalization needs a held-out scene or an independently
observable feature that the stopping rule does not control. The formation pilot also only
groups close-order people on foot. Vehicle sensing follows a separate kernel path.
[Scenario evidence and trials](../24-golan-1973.md) · [Validation standard](../12-coverage.md)

On the current Valley slice, seed 1 reached its terminal condition at 300 s in 19.05 s wall
and 19.20 process CPU seconds with two cores allocated (`--quiet --profile`, exclusive job
2733). Of 18.88 measured kernel seconds, vehicle sensing used 9.22 s, movement 8.23 s,
human perception 0.25 s and human belief integration 0.14 s. The movement row includes
platform updates as well as travel. This measures a different roster and duration from the
old 600 s case. Even eliminating human perception would save about a quarter of a second
on this path. [Kernel stage boundaries](../../crates/sim/src/kernel.rs)

## What carries over to the rest of the project

The shared experiment constructor, seed, world clock and controller observation interface are
worth preserving. They let a run, replay and probe refer to the same events and make the
controlled test above possible. The design risk lies at the interfaces. A typed field called
a belief can still hold a true roster count. A successful kernel fingerprint can faithfully
repeat that mistake. This matters to the planned human seat, which is supposed to inherit the
same evidence as its AI controller. [Experiment construction](../../crates/sim/src/experiment.rs) ·
[Framework](../01-framework.md) · [Seat acceptance checks](../18-growth-plan.md#3-live-seat-acceptance-checks)

Era data and scenario identity also have different scopes. The Hougoumont scenario specifies
Bauduin's battalions and the Nassau companies. The CLI labels their totals with the era pack's
“Armée de Naples” and “British army” names. The report loop takes two pack sides, and the
summary stores two side records. A historical result should identify the forces actually
authored for that scene. Likewise, collect counts over the simulated time window and state
what the word “loss” includes before comparing with a historical source.
[Scenario](../../data/eras/napoleonic/scenarios/hougoumont-1815.toml) ·
[Pack organization](../../data/eras/napoleonic/org/french.toml) · [Report](../../crates/harness/src/report.rs)

For scale, the Entity/Element policy can coarsen a steady unit on a quiet march. It refines
near possible interaction. Neither of the original Hougoumont runs switched fidelity in this
window. More quiet units on a larger map and more people in one crowded area are different
scaling tests. The latter also fills per-observer pair rows, which retain individual entries
once written. Reporting peak memory, cache occupancy over time and event bursts can distinguish
a CPU bottleneck from the memory limit on concurrent runs. [Fidelity policy](../../crates/sim/src/fidelity.rs)
· [Pair storage](../../crates/senses/src/rows.rs)

A quiet run still accumulates simulation events. Replay also keeps verbose decisions, builds
track and event arrays into strings, assembles the full JSON, and the browser parses the
whole payload. Sample rate and quiet-period thinning affect that output. Streaming tracks
would address peak export memory and time to first display. A shorter replay file alone
cannot save the kernel work already done for its simulated interval. [Event log](../../crates/core/src/events.rs)
· [Exporter](../../crates/harness/src/export/replay.rs) · [Viewer loading](../../render/js/loading.js)

The queue can use other machines for independent simulations. There is an accounting cost
and a scheduling cost. Job 2732 took 105.72 seconds elapsed on a remote worker and recorded
0.20 CPU seconds for the **local SSH wrapper**. Use local runs for CPU comparisons or
collect process statistics on the worker. Also, queue-wide exclusivity can leave all five
local CPU slots free while an exclusive local benchmark waits for an already running remote
job. Host-scoped exclusivity is worth measuring for an active pool, with transfer and build
activity on the benchmark host recorded. [Queue admission and measurement](../../tools/rbq)

## Where to spend the next unit of work

1. **Separate latency, throughput and memory.** For a single replay record elapsed time,
   simulated duration, output settings and bytes. For a batch record simulations per elapsed
   hour and total process CPU seconds. For both, record peak RSS, build and core allocation.
   One earlier exclusive baseline took 297.2 s on one core and 105.3 s on four, using 302.6
   total CPU seconds on four. That is a latency gain. Available batch capacity is a different
   budget. [Parallel execution](../05-performance.md#14-sparse-pair-storage-and-threads-inside-a-run-december-2026-docs09-wp-13-14)
2. **Make the spatial index find bodies first.** Query candidate bodies once for a region,
   let each observer establish what part is visible, and enumerate individuals only where
   separable or locally relevant. Keep cached bounds versioned against movement, posture,
   terrain edits and obscurants. Count observer–body visits, individual candidates generated,
   mixed-visibility fallbacks, marks emitted and pair-state memory. Preserve an observer's own
   evidence at doorways and other boundaries.
3. **Test group knowledge before extrapolating a speedup.** Translate and rotate the whole
   scene, place two observers on opposite sides of a screen, hide parts of a crowd, and move
   people through a group boundary. Check contrast, duration of a glimpse, confidence over
   repeated looks and what survives a missed look. Include the observer's report and at least
   one decision that consumes the estimate. Compare estimates with the visible subset.
4. **Benchmark by phase and density.** A quiet march, a crowded opening, a screened crowd,
   a busy event burst and a vehicle scenario exercise different work. A fixed seed and time
   window measure a specific path. Compare both models on identical snapshots for cost,
   then run them independently for end-to-end outcomes. Keep the output mode fixed when
   attributing changes to the kernel.

## Results of the event-pass change

The transient visual-event pass now assigns each observer's output to one worker, using the
existing deterministic chunking. Observers process the same events in the same order and
use the same counter-based random draws. The CPU allocation, scenario, seed, duration,
output mode and profiler settings were identical within each timing pair.

| Hougoumont default, seed 1, 300 simulated s, four cores | Before | After |
| --- | ---: | ---: |
| Run wall time | 101.04 s | 76.93 s |
| Process CPU time | 291.34 s | 284.03 s |
| Perceive elapsed | 73.24 s | 49.28 s |
| Integrate elapsed | 19.82 s | 19.75 s |
| Peak RSS | 1,294 MB | 1,304 MB |

The wall-time reduction was 23.9%, with a 2.5% reduction in process CPU time. The larger
benefit is to single-run latency on four cores. These were exclusive jobs 2730 and 2729,
one observation each, with identical reported simulation metrics.

The five 90 s state fingerprints matched for Hougoumont, Maida, Kommerscheidt, Lanzerath
and Omaha Dog White (seed 1, job 2731). All 49 active senses tests passed, including a
per-observer trace comparison at 1, 2, 3 and 5 threads (job 2734). Five tests were marked
ignored. A profile regression test covers the vehicle timer and changing roster sizes.

On the reference build the same first 60 s took 15.57 s wall and 44.15 CPU seconds as a quiet
run. Replay took 15.61 s wall and 44.03 CPU seconds, producing 2,967,612 bytes at 2 Hz with
120 track frames and no legacy frames. Peak RSS was 1,230 and 1,248 MB respectively (jobs
2725 and 2726). Export overhead was too small to resolve in this pair. Longer runs, legacy
output and browser parsing have different costs. The older full-replay duration cannot be
extrapolated from this opening.

On one core the same 60 s opening went from 43.47 to 41.96 s wall and from 42.21 to
40.68 CPU seconds (jobs 2736 and 2737). This is a single pair and a shorter window.
It provides little evidence for a large gain in one-core throughput.
