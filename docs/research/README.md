# Generalization, scale and ground support

The [offline field guide](guide/README.md) opens a paired map of Brécourt,
the replay library and three recent studies. The [project review](../68-project-review.md)
covers the findings and the remaining work.

## New evidence

* [What did the infantry see at Quatre Bras?](judgment/quatre-bras/README.md)
  follows ten companies over six runs. Compare the order to form square
  with the first mounted contacts. Inspect repeated strikes and what
  soldiers saw at the moment they surrendered.

* [From the post to the manor](judgment/positions/README.md) compares
  the movements of a squad leader under two cover rules in eight seeds.
  The same time slider shows the intended destination and the actual position.

* [How many R35s make it through Montcornet?](montcornet/README.md)
  follows two groups of seeds to the same 40-minute deadline. Inspect the
  53 knockouts, 75 perforating rounds and missing range observations in
  an offline report linked to each recording.

* [Who heard the change of command at La Fière?](judgment/succession/README.md)
  follows a wounded leader's report through two matched runs and checks
  the revised behavior with two additional seeds.

* [What did the people who stayed behind know?](judgment/contact/README.md)
  compares remembered leader positions with the same people's actual
  positions. Follow two groups through a loss of contact and see how
  the reviewers read 18 runs across two rounds.

* [Why people kept walking back and forth](judgment/motion/README.md)
  traces conflicting destinations and reversals at obstacles. Two rounds
  of agent review and six matched reruns show which problems remain.

* [A long journey or the same few steps?](judgment/decisions/README.md)
  connects messages to prior decisions and compares the replay with positions
  measured every simulation tick. In one run a person covers 5.67 km
  inside a space 0.4 m wide and 2.16 m long.

* [When does a journey start and end?](judgment/recheck/README.md) compares
  45 runs across three builds. Two reviewers changed their judgments on
  Brécourt. Follow one person's movements and messages in the offline viewer.

* [Agent reviews across 18 runs](judgment/README.md) use first events and
  later replay samples to judge six historical cases. A second look at
  La Fière changed both opinions. The agents disagreed at Kommerscheidt.

* [A battalion on one field clock](field/README.md) reaches the organization
  and field support milestone. All 516 people and 45 vehicles share the field.
  The same relief officer can send a different consignment when the movement
  clock changes. Compare the original and compact fields before interpreting
  any difference in completed jobs.

* [The shore watch](shore/README.md) tests the change of responsibility in
  a second setting. On 26 of 64 shifts messages were in transit at relief.
  A transferred register preserved every passenger time.

* [Three follow-ups to the catalogue review](review/recheck.md) cover opening
  reports, map entry and stopping rules. [Driving the borrowed ambulance](battalion/movement.md)
  compares the same crew and eight cases under two travel clocks.

* [Review of all 120 scenarios](review/README.md). Two opening runs per
  scenario, longer follow-ups, a review of all 19 packs and separate checks
  of the standalone exercises. The [original inventory](review/inventory.csv)
  includes work in progress and directory-only packs.

* [Who was there yet?](chronology/README.md) compares four historical openings.
  A Bénouville roster error let people hear messages before landing. The study
  follows the same people through the correction and tests where a delayed
  instruction still requires someone to be present.

* [The Day Office](day/README.md) compares a walking model with two published
  measurements and lets you play a continuous eight-hour postal shift.

* [The pigeon post into Paris, 1870–71](post/README.md).
  Five calendar totals show where a constant yield missed the winter decline.
  Play a fictional dispatch clerk and compare 1,024 paired shifts per condition.
  A day of lost mail has different consequences from the same average loss
  spread across days. [Comparison plan](post/protocol.md).

* [Gumbinnen, 1914](gumbinnen/README.md).
  Across 191 battalions the apparent effect of observing neighbours reverses
  when individual decisions are staggered. The replay shows which decisions
  changed and compares one-minute and five-minute measurements.

* [WWII field studies](wwii/README.md).
  A new Dunkirk embarkation exercise compares four timing rules over 64 paired seeds.
  Two ground scenarios test whether individual probabilities reproduce group counts.

* [Individual and collective behaviour](behaviour/README.md). A register of
  11 processes separates observation from decision and recovery. A paired
  study of 108 participants tests whether joint timing adds predictive
  value after accounting for context. [Frozen protocol](behaviour/protocol.md).

* [Context and transfer](context/README.md) and [interactive sample design](context/report.html).
  Nineteen families span six periods and eight theatres. No pair of periods
  shares two theatres. The movement audit uncovered a missing ground
  adjustment in the cheaper walking model. Separate tests examine the
  transfer of precipitation rates and elapsed simulation time.

* [Golan to Sinai review](sinai/README.md) and [interactive journal coverage](sinai/report.html).
  Both 1973 variants belong to a single fitted historical family. The
  archived four-seed run met two of seven held-out checks. The frozen
  model has no Sinai case, so external transfer remains untested.

* [Dressing station replay](aid/replay.html) and [six paired conditions](aid/README.md).
  Opening the flooded entrance cut waiting outside from 423 to 213
  patient-seconds with the same 12 departures. [Source review](wwi-sources.md).
* [External test at two London hospitals](replicate/README.md).
  The Belfast batch-size rule improved on the original pooled forecast
  but lost to a constant with the same mean forecast at both London sites.
  The stricter comparison was frozen before scoring St Bartholomew’s.

* [Belfast register study](rvh/README.md) and [interactive results](rvh/report.html).
  Forecasts were frozen before revealing 430 later discharge records. A gain
  that looked large per admission day almost vanished per register entry.
  The conditional workload replay spans 335 days.
* [December 1914 ambulance-train diary](duty/README.md). The full calendar
  contains 19 positive observations, five explicit negative periods and seven
  unknown dates. Treat silence as missing data.
* [Roster structure](structure/README.md). The largest historical replay has
  six independent roots and only two declared levels. Five summaries lack
  enough metadata to measure depth.
* [Inventory CPU measurements](panel-cost.md). Two Git processes now replace
  a sequence of calls per pack and per file.

## What can be claimed

The simulator has completed a historical replay with 492 people on one
side and 1,204 on the other over 1,800 simulated seconds. The
[organization model](../../crates/core/src/org.rs) now includes a Battalion
level for formed infantry. The [roster study](structure/README.md)
distinguishes the current hierarchy from archived rosters. The [medical battalion
exercise](battalion/README.md) tests four companies working through a shared
office. Headcount alone cannot demonstrate a functioning higher headquarters.

The [performance report](../scale-performance.md) separates those saved
multi-side runs from three new, single-core marches and measures replay
packaging separately. That performance study ran no new historical engagements.
The [new support exercise](support.md) adds an assistant bearer and a shared
litter, with a [checked replay](team-transfer.json) and [viewer image](team-transfer.png).

## Does the existing sample test transfer?

[Machine-readable roster report](coverage.json) generated at `e9d7cb3`.

```sh
tools/coverage --rev e9d7cb3 --out "$HOME/.cache/rb-agents/coverage-check.json"
python3 -B tools/test_coverage.py
```

The coverage command exports the same committed data used by the binary.
It uses one local queue slot to build each initial roster in turn and never
steps a scenario. A binary build may use additional queue slots within the
host budget. The report includes the SHA-256 of the family register used.
There are 91 built scenarios in 12 packs, including 30 WIP scenarios.
The smaller analysis below uses only registered, non-drill families with
scenario-level validation checks, including representative scenarios and
fitted-only families. It is broader than the held-out subset in
[the earlier audit](../52-generalization.md).

| Largest side at initialization | Families | Without recorded family fit | Families outside the group |
|---|---:|---:|---:|
| 1–50 | 3 | 1 | 16 |
| 51–200 | 9 | 3 | 10 |
| 201–500 | 3 | 1 | 16 |
| 501 or more | 4 | 1 | 15 |

These are descriptive bins I chose to expose sparse coverage. They have
no organizational meaning. A whole family belongs to a test group if any
of its variants does. This prevents a sibling from reentering the remaining
pool. Groups can overlap when variants cross boundaries. The table counts
initial roster slots, including crew, with no adjustment for later arrivals
or the number of people active at once.

The check compares anonymous category keys on primary and secondary carried
equipment. It excludes platform equipment and other inventory. It observes
presence at initialization only. The exposure proxy is any checked scenario
in a family with an explicit fit tag or fitted check, including exercises.
These are opportunities for exposure. They do not establish which parameters
actually changed.

* All six families without a recorded fit share at least one category with
  exposed families. All seven categories in the panel occur in those groups.
* One category appears in all 19 non-drill families. Removing every family
  containing it leaves no comparison group. The other six exclusions retain
  9–16 families. The JSON reports counts rather than category identities.
* All seven span multiple packs and size bins. This alone cannot separate
  the effects of era, scale, shared inputs and documentation.

This is evidence of limited test coverage. It cannot estimate a performance
penalty from overfitting. Hiding already-known rows after tuning cannot
recover the original blind predictions.

## What the archive adds

The [register comparison](selection/README.md) covers 9,972 entries and an
additional 365-day comparison of Virginia starts. About 4.3% of rows link
to principal battles. Requiring a numerical total raises that share to 20.3%.
Retain incomplete rows in the sampling frame and report their missing fields.
Use rich accounts for checking definitions, ordering and within-case consistency.

The [weather study](weather/README.md) adds 182 regional station-days.
On 62 paired dates, daily minimum temperatures differed by 3.35 °C on
average in absolute terms. The entire comparison station's February was
missing. These data can test assumptions about regional weather coverage.
They cannot specify hourly conditions at a scenario site.

## Next evaluation cycle

1. **Archive work.** Replicate the register study at a second institution
   with outcomes withheld by an independent reviewer. Preserve partial
   entries. The Belfast calendar covers recorded admissions. The diary
   covers reported periods. Neither supplies all shifts on duty.
2. **Measurement review.** Predeclare one binary endpoint and a fixed
   observation window per study. For a handover this might be completion by
   shift close. Keep the share completed and the duration among completions
   separate. Check whether missing cases cluster by size or record source.
3. **Coverage review.** Select families by that frame before checking results.
   Cross size groups with source series. Require category overlap for
   comparisons intended to isolate size. Where an entire category can be
   held out, remove every related family from model development as well.
   Report empty comparison groups explicitly.
4. **Execution.** Keep five cores total, with small sequential batches.
   Start with the roster audit. Reserve the same seeds and resource limits
   for every registered case, then use `tools/panel study freeze` before
   opening outcomes. If the frame cannot fit the budget, narrow it by a
   declared calendar rule before running. Use the scored cases as regression
   checks going forward.

The Belfast experiment is a retrospective, within-site temporal holdout.
Its labels are now exposed. The current scenario families and support
exercise remain development material. No blind battle score is claimed. Player controls and
between-encounter persistence remain deferred.
