# Review of all 120 scenarios

15 December 2026 · Engine and packs `73b6c5f4bd09` · [Every scenario](inventory.csv) · [310 observation windows](windows.csv) · [Replay and validation details](followup.json) · [Reproduce](#reproduce)

**[Follow-up on the current engine](recheck.md)** · The opening reports fell to 98, both groups now enter inside the map, and the viewer distinguishes deadline results. The [paired ambulance map](../battalion/movement.md) shows how a change of travel clock affects custody. The review below preserves the earlier measurements.

**Start with the reports at Rorke’s Drift.** On two seeds, 1,078 of 1,193 people sent the same kind of supply message at time zero. A smaller drill in the same pack reproduces it. This is a cheaper and more informative place to investigate historical credibility than another comparison of winners.

The strongest evidence for coordinated work comes from the support exercises. The ordinary scenarios can represent large groups, but the evidence for a whole battalion operating together remains incomplete. [Standalone exercises and scale](#standalone-exercises-and-scale) explains the distinction.

To explore the evidence offline, run the following from the repository root and open the resulting `report.html`. This reads the saved observations and takes no simulation steps.

```sh
python3 -B docs/research/review/review.py --out /tmp/vera-review
```

## What ran

| Catalogue section | Ready | In progress | Total |
|---|---:|---:|---:|
| History | 8 | 24 | 32 |
| Battle | 13 | 5 | 18 |
| Drill | 32 | 26 | 58 |
| Close combat | 9 | 0 | 9 |
| Other | 3 | 0 | 3 |
| **All** | **65** | **55** | **120** |

All eight [built-in packs](../../../data/eras/packs.toml) passed the default check. A separate directory scan with `RB_WIP=1` built all 120 rosters in 19 packs. The 11 directory-only packs contain 19 cases, all in progress. The ordinary [scenario registry](../../../crates/sim/src/scenario.rs) used by `run --scenario all` excludes drills, close combat and by default unfinished cases. That leaves 24 here. A family name, alternate seed, viewer recording or unbuilt proposal adds no scenario.

* **Breadth.** I chose a 30-second ceiling and seeds 1 and 2 for every scenario. That covers 51,222 person records across 240 runs, including people awaiting entry. All rosters matched the catalogue. No first message sent or received, 10 m or 50 m crossing, nerve change or wound preceded recorded entry. This tests the [chronology observer](../../../crates/harness/src/cmd/chronology.rs) and those six recorded fields. It cannot rule out an unrecorded interaction.
* **Follow-up.** I also ran seed 1 to the gallery ceiling or an earlier end for every drill, close-combat and other case with at most 200 people. That is 65 cases. The cutoff limits computing cost and has no historical significance. Forty ended early. Additional windows cover two more airlift seeds, a second arrival drill and two 930-second bridge openings. In all 69 same-seed comparisons, identities and first observations strictly before the short end matched. Airlift seed 7 has no short pair.
* **Deeper checks.** Eight separate replays examined the 1879 pair, Thyrea and both map warnings. Two four-seed validation jobs revisited Brécourt and Flers. These follow-ups are exploratory. The [earlier panel](../../panel/heldout-71847c4.json) records 34,253 CPU seconds for its four-seed run. I reused it at its own revision for the broader comparison. This review makes no new independent historical source assessment and changes no scenario, parameters or engine behaviour.

## Findings in priority order

### 1. The opening reports are dominated by one pack

| Case | People | Senders at 0 s | More at 2.5 s | Distinct senders by 30 s |
|---|---:|---:|---:|---:|
| Rorke’s Drift | 1,193 | 1,078 | 20 | 1,098 |
| 1879 open-ground drill | 611 | 588 | 12 | 600 |

Both seeds gave exactly these counts. Across the other 118 cases the highest opening count was 28 at Merville. The two 1879 rows contribute 1,666 of 1,972 and 1,666 of 1,982 time-zero senders respectively. These are totals across simulated rosters. They do not establish a historical rate.

The [replay reasons](followup.json) split the 1,078 immediate reports into 980 empty and 98 low. The later reports come from supervisors. The [shared reporting rule](../../../crates/doctrine/src/regiment.rs#L222-L232) treats an initial zero as grounds for a report. A zero by itself says nothing about whether the person was ever expected to hold that resource. Check this distinction in the small drill first. The useful comparison is between someone with no assigned stock, someone who starts with an assigned shortage and someone whose stock changes during the exercise. Inspect individual reports before drawing conclusions from receipt totals. The runs establish the burst. Its effect on later decisions is unknown.

### 2. Someone can participate while outside the map

The [pack checker](../../../crates/harness/src/cmd/check_pack.rs#L179-L192) counts actual entry coordinates for delayed groups. It excludes their temporary holding positions. Two warnings survive this distinction.

* At [Bénouville](../../../data/eras/1944-british/scenarios/benouville-canal-bridge.toml#L2005), 61 of 139 people were present by 30 s. All 139 entered by 930 s on both seeds. In the seed-1 replay, seven of the 24 members of 17 Pln were strictly beyond the eastern edge at 901 s. People 98 and 104 stayed beyond it in every whole-second sample through 930 s. Both received message 301 at 907.5 s. Their scheduled entry at 900 s was respected. The [earlier timing correction](../chronology/README.md) still leaves a spatial question.
* In the [route drill](../../../data/eras/1944/scenarios/drill-kit-via.toml), people 6–11 of the twelve-person file were below the map at both 1 s and 2 s. The exercise later reported objective completion at 228 s. That result cannot certify that the entire file followed the intended route.

Decide whether the map edge is a strict boundary or a window onto a larger world. In either case make the starting footprint explicit. Include tests for the tail of each group and for what the viewer can display. The replay comparison uses strict inequalities on coordinates rounded to 0.1 m. A displayed point exactly on the edge is inconclusive.

### 3. A deadline can produce a convincing result

Of 240 short runs, 227 ended exactly at 30 seconds. Of those, 173 said `TimeLimit`, 53 said `DefenderHeld` and one said `AttackerTookObjective`. An ending at the limit can coincide with a real event. The label alone cannot settle which happened.

| Seed 1 | At 30 s | Longer run | Why it matters |
|---|---|---|---|
| `drill-kit-arrival` | DefenderHeld | DefenderHeld at 600 s | Ten of 22 people first entered at 90 s. Matching labels describe different participation. |
| `cqb-pair-grenade` | DefenderHeld | DefenderBroken at 40 s | The first label came ten seconds before the longer run ended. |
| `cqb-team-supported` | DefenderHeld | DefenderBroken at 47 s | The same reversal recurs with a larger group. |
| `drill-team-patient-transfer` | TimeLimit | AttackerTookObjective at 35 s | The clinical exercise needs handover times. The generic outcome has no literal opponent here. |

The [default rules](../../../crates/sim/src/lib.rs#L56-L119) and [authored rules](../../../crates/sim/src/scenario_data.rs#L718-L746) can both assign results at a deadline. Of 47 cases with specific bands, 20 have different [gallery](../../../crates/harness/src/cmd/gallery.rs#L55) and [validation](../../../crates/harness/src/validate.rs#L314-L321) ceilings. Agincourt deliberately [budgets 2,400 s](../../../data/eras/1415/validation.toml#L16-L23) against a 3,600 s gallery. La Haye Sainte has a separate 360 s end rule even with a higher validation ceiling. The ordinary run default is 1,800 s. At Bénouville the authored success check only becomes eligible at 8,040 s. Use the scenario's intended clock when interpreting outcomes.

Show the requested ceiling, actual stop, rule and first time the rule was met together. The validation export already records the latter two in `#experiment-json`. A user-shortened preview should say how much of the scenario it covered.

### 4. Similar scores can conceal different behaviour

| Measurement | Saved observation | Current observation |
|---|---|---|
| [Thyrea](../thyrea/README.md), seed 1 | Both withdrawal orders by 70 s. 218 people surrendered, 162 during seconds 95–97. | Orders at 67.5 and 77.5 s. 92 surrendered, 19 in that same two-second interval. Seed 2 gave 68 and 77.5 s, 117 and 22 respectively. |
| Brécourt, seeds 1–4 | Mean 0.25 surrenders against a range of 3–12. All five checks missed. | Mean 2.75. All five still missed. Two runs reached the deadline and two ended earlier. |
| Flers D1, seeds 1–4 | Two of four checks met. Two group counts averaged 9.25 and 17.0. | The same two checks met. The counts averaged 11.75 and 17.5. All four runs reached 1,800 s. |

The Thyrea interval is half open, from 95 s up to 97 s. The earlier [pack hash](../thyrea/results.json) differs from this run. The two new seeds repeat the near-simultaneous withdrawal pattern, while the size of the later surge is unstable across versions. The comparison cannot isolate one cause. At Brécourt the [scope of the historical count](../../../data/eras/1944/validation.toml#L644-L653) exceeds the simulated slice. At Flers one group range is explicitly a proxy. Treat those bounds as questions about coverage and counting before changing individual behaviour.

### 5. Most historical uncertainty survives removing the winner

The [four-seed panel](../../panel/heldout-71847c4.json) at `71847c4` has 126 held-out checks across 30 cases and 25 registered families. These are labels from development history. A related fitted case can share the same family. At the current revision all four ready History entries with held-out checks share a family with recorded fitting. The other four ready History entries have only fitted checks.

| Archived held-out checks | Met | Missed numerically | Undefined |
|---|---:|---:|---:|
| All 126 | 36 | 77 | 13 |
| Excluding 12 whole-scenario outcomes | 32 | 69 | 13 |
| Registered historical families only, excluding outcomes | 25 | 62 | 13 |
| Of those, families without recorded fitting | 23 | 54 | 13 |

The rows are nested. Use the [family register](../../panel/families.toml) for the last two, including representative cases that the viewer puts under Drill. Seven of the 12 held-out `event_time` checks had no contributing run. One more had only one of four. Record whether the prerequisite occurred and whether follow-up was long enough before interpreting a duration. Four different families missed low on recorded surrenders. The [metric](../../../crates/harness/src/validate/battle.rs#L19) counts individuals who surrendered by the end of the simulated slice. A later count of people in custody can cover a different population and time span.

No panel-wide success percentage would describe historical predictive accuracy here. Checks share people, rules and sources. Selection of famous cases, exposed targets, few seeds and the [limited range of settings](../context/README.md) all constrain generalization.

## Review by pack

Counts below are **total / ready / cases with specific checks**. A zero in the last column leaves room for separate experiments and software tests. The [catalogue](inventory.csv) gives the individual cases, including every drill. Unless identified as an archive result, movement and messaging counts refer to this build, seed 1.

| Pack | Counts | What to take from the simulations |
|---|---|---|
| [Classical](../../../data/eras/classical/scenarios) | 3 / 0 / 0 | Both ridge controls ended with the same label at 402 and 415 s. Neither logged a sender. Contrast with the recorded withdrawal decisions at Thyrea before inferring a common group process. |
| [390 BC](../../../data/eras/390bc/scenarios) | 2 / 0 / 2 | Lechaeum hill held 602 people back on a [conditional entry](../../../data/eras/390bc/scenarios/lechaeum-hill.toml#L131-L139). The mora case had everyone present. Its archived duration and distance were both undefined. A missing milestone can remove two measurements together. |
| [1415](../../../data/eras/1415/scenarios) | 4 / 0 / 1 | Agincourt missed ten archived checks and had one undefined. All three controls opened with zero 10 m crossings. Their fixed starts make displacement a poor progress measure. |
| [1811](../../../data/eras/1811/scenarios) | 1 / 0 / 0 | Barrosa had 199 of 401 people cross 10 m by 30 s. A [saved 30-minute run](../three-sectors/README.md) had only nine moving in its last five minutes. Examine which tasks remained open. |
| [Napoleonic](../../../data/eras/napoleonic/scenarios) | 9 / 9 / 8 | Hougoumont and its wall variant differ in roster, starting activity and clock. They are a poor isolated test of geometry. Maida has one root per side. Both Quatre Bras variants have a 600 s gallery and 1,800 s validation ceiling. Three drills appear under Battle. |
| [1815 KGL](../../../data/eras/1815-kgl/scenarios) | 1 / 0 / 1 | At La Haye Sainte, 18 senders and 1,416 people with a receipt coexist with 49 people crossing 10 m. Receipt alone cannot show adoption or coordinated execution. |
| [1863](../../../data/eras/1863/scenarios) | 5 / 0 / 2 | Both Little Round Top maps had 289 crossings. Their fitted checks share one family. [Later health changes](../three-sectors/README.md) matter after movement stops. The two Marsh Creek alternatives each had 292 crossings, so compare the later decisions. |
| [1879](../../../data/eras/1879/scenarios) | 2 / 0 / 2 | The small case repeats the opening-report anomaly. Both bodies in the larger case moved early. The [chronology study](../chronology/README.md) explains why that does not date appearance to a witness. |
| [1904](../../../data/eras/1904/scenarios) | 1 / 0 / 0 | Nanshan's [extended replay](../three-sectors/README.md) caught late state changes. Preserve it as a regression for quiet endings. |
| [1914](../../../data/eras/1914/scenarios) | 1 / 0 / 0 | Göritten's 168 people all recorded a receipt. Both forces use a borrowed organization. Keep this [experimental sector](../three-sectors/README.md) separate from the Gumbinnen participation study. |
| [1916](../../../data/eras/1916/scenarios) | 4 / 2 / 3 | The Flers pair differs by eight people. Both groups of followers were already present. A scheduled instruction is different from an arrival. The raid and drill test separate stopping conventions. |
| [1917 Palestine](../../../data/eras/1917-palestine/scenarios) | 1 / 0 / 1 | Beersheba matched the headline outcome in the archive but met only five of 16 checks. Its largest tree has 121 of 1,185 people. Follow coordination across those separate groups. |
| [1940](../../../data/eras/1940/scenarios) | 2 / 0 / 2 | Haukila's archived elapsed-time measure had no qualifying runs. The shorter surprise exercise did have observations. Preserve the distinction when using the [weather record](../weather/README.md). |
| [1943 Pacific](../../../data/eras/1943-pacific/scenarios) | 3 / 0 / 1 | Day, dusk and night have 22 people each. By their respective ends 18, 18 and 8 had crossed 10 m. Only day has specific bands. Compare at the same elapsed time before attributing differences to light. |
| [1944](../../../data/eras/1944/scenarios) | 73 / 53 / 17 | Most of the project’s controls live here. See the breakdown below. The paired historical variants are useful for testing sensitivity. Their shared development history limits independent evidence. |
| [1944 British](../../../data/eras/1944-british/scenarios) | 3 / 0 / 3 | Check the bridge boundary. Merville's nine-person paths case and 237-person main case have different clocks. The [earlier opening study](../chronology/README.md) separates assembly from starting the recorded task. |
| [1973](../../../data/eras/1973/scenarios) | 3 / 1 / 2 | Both Valley cases now have six fitted checks each. Their rosters have 89 and 88 independent roots, largest four. The [older Sinai review](../sinai/README.md) preserves earlier roles. Neither variant supplies an external theatre. |
| [1982](../../../data/eras/1982/scenarios) | 1 / 0 / 1 | Goose Green had three archived matches, eight misses and an undefined timing check. Follow the process through its long pauses before treating the missing time as a delay. |
| [1991](../../../data/eras/1991/scenarios) | 1 / 0 / 1 | At 73 Easting, 72 of 255 people displaced 10 m with no logged sender in either opening. The roster contains 82 separate roots. All five archived checks missed. Audit who needs to coordinate and which exchanges have records. |

### Inside the 1944 pack

* **Historical pairs.** Brécourt's second map changes the roster and ceiling as well as the ground. Kommerscheidt and Lanzerath each keep their respective headcounts across variants. Their archived held-out checks missed on both maps. At Singling, the smaller case omits 64 people and has no specific checks. La Fière met one of two held-out checks and Omaha met both. Neither gives an independent transfer test.
* **Movement and communication.** The approach, bocage, counterattack, hedgerow and meeting samples have the same headcount of 75 but 20–51 people crossing 10 m by 30 s. The company variant has 147. The march and both relay exercises finished under their gallery ceilings. In the [two-order replay](../../59-project-review.md), distinguish hearing, adopting and confirming. The current observer measures only the first of these for a recipient.
* **Exercises.** The nine close-combat cases are particularly sensitive to the cutoff. In both squad pairs, the mixed roster finished later on seed 1. The two long march controls finished at 6,076 and 6,308 s. Keep movement, equipment, obstacle, vehicle, weather and timing exercises as separate controls. A fixed-duration observation can pass its intended check while ending with a generic timeout. Use the authored expectations and the [validation audit](../../38-bands-audit.md) to identify the actual measurement.
* **Care and training.** The individual and team transfer examples finished at 40 and 35 s on seed 1. Different assignments and end checks preclude a speed claim. The separate [air ambulance](../../63-air-ambulance.md) reached its gallery limit on seed 2 and finished at 60 and 68 s on seeds 1 and 7. It tests an off-map service and local handover. The four training courses below reuse catalogue cases.

## Standalone exercises and scale

These are fresh command checks. They have different populations, time steps and reporting rules. They do not add independent historical battles to the catalogue.

| Exercise | Verified on this build | Interpretation |
|---|---|---|
| [Training grounds](../grounds/README.md) | 16 seeds × four courses × four conditions. All 448 lane finishes recorded. Dispatch had 44 receipts and 20 incomplete handovers. The same five seeds accounted for the incompletes in each condition. | Finishing the relay and delivering the patient answer different questions. Four conditions repeat the same delay draws. |
| [Dressing station](../aid/README.md) | The full parsed default ledger matched the published shift. Twelve departures, four remaining, 423 patient-seconds outside. | Total departures hide queue exposure. The six-way comparison remains archived. |
| [Dunkirk embarkation](../wwii/README.md) | The 256-run export matched the saved SHA-256. | Boarding, handoff and delivery require separate counters. The starting queue and time budget are assumptions. |
| [Pigeon Post](../post/README.md) | The independent verifier accepted 3,072 plans. The 1,024-pair comparison per condition again favoured the deadline clerk on mean deliveries. | Even the better policy loses on some paired shifts. Preserve receipt history separately from actual delivery. |
| [Day Office](../day/README.md) | Eight paired shifts and the walking benchmark matched the saved tables after the build header. | The model's load cost is 3.23 W/kg against the study's 7.62. The ordinary walking pace check leaves this discrepancy unresolved. |
| [Gumbinnen](../gumbinnen/README.md) | Ten variants on each of two clocks, seed 1, 191 groups of 800. Private-only interruptions stayed at 4,067,511 on the original split. With neighbours the total changed from 4,030,217 to 4,046,865. | This is a test of correlated participation. The [multi-seed study](../gumbinnen/README.md) is the evidence about joint timing. Individual paths are absent. |
| [Synthetic march](../../scale-performance.md) | Nine platoons, 369 people, 36 units, 120 s. | The [builder](../../../crates/harness/src/cmd/scale.rs) explicitly has no shared headquarters. |
| [Medical battalion](../battalion/README.md) | All 224 shift ledgers passed the independent reconstruction. Both the original and [loan](../battalion/loans.md) result tables matched byte for byte. | Four companies, relief, temporary responsibility, stores, reports and queues work together for two hours. Demand and travel are still controlled assumptions. |

I also reviewed the saved [register workload replay](../rvh/README.md), [external hospital tests](../replicate/README.md), [behaviour studies](../behaviour/README.md), [selection](../selection/README.md), [duty diary](../duty/README.md) and [context studies](../context/README.md). These inform how to measure a simulation. The Belfast gain dropped from 15.8% per active date to 1.0% per entry. The grouped forecast lost to a constant with the same mean at both London hospitals. That is a concrete reason to report counts by family, people and opportunity separately. I did not rerun these external-data analyses or treat viewer copies as additional trials.

## Where to stop next

**The battalion milestone was open at this review.** The subsequent [field comparison](../field/README.md) meets the organization and field support criteria. Eleven cases have a single root with over 500 people below or at it. Maida reaches 802. A root is a group with no declared parent. Neither a label nor the number of people demonstrates continuing responsibility across companies. The medical exercise demonstrates the strongest set of those interactions in one setting.

The [completed follow-up](recheck.md) used the three comparisons proposed here.

1. **Opening reports.** Explain the 1879 drill burst using a small neutral stock-reporting control. Preserve legitimate first reports. Check both 1879 cases and an unaffected control on the same two seeds.
2. **Participation and clocks.** Make the entry convention explicit in the route and bridge cases. Display the stopping rule and censoring alongside the result. Verify the arrival drill and both short-window reversals.
3. **One cross-company handover.** Reuse the [borrowed crew](../battalion/loans.md) in an ordinary moving scenario. Reconcile custody, travel, relief and report times against the service exercise. Record discrepancies before adding more roles or scenarios.

The follow-up stopped after comparing these traces. A general battalion claim would also require a second independent setting with concurrent services, local observation and continuity through changes of responsibility.

## Reproduce

The [inventory](inventory.csv) is keyed by pack and scenario. Counts, role diversity, radio presence and platform totals describe the built roster. `roots`, `largest_root` and `held_at_30` use seed 1. `family_fit` is blank without scenario bands. Blank archive fields mean there is no held-out observation in that panel. `archive_outcome` counts the whole-scenario checks already included in the other three archive columns. Twelve pack-wide checks are excluded from the 231 scenario checks.

In [windows.csv](windows.csv), the key is case, window and seed. Times are seconds. Counts are distinct people per field and can overlap. `spoke_at_zero` counts people whose first recorded send was at time zero. `prefix_changes` counts people whose recorded identity or first events differed before the shorter end. A blank means no comparison. [followup.json](followup.json) preserves the selected replay measurements, end rules and validation values in file order. The two archived interpretations of time and custody are discussed in the [measurement audit](../../38-bands-audit.md).

To repeat the measurements, use a clean checkout of the corresponding engine and data, including Git history for `71847c4`. The review scripts can run on later documentation commits with unchanged inputs. Use a private target on a shared machine and follow the [build and queue guidance](../../08-dev-loop.md). Commands below assume a local release build and an available CPU. Choose new output directories. The optional raw cache contains individual observations, so use a new cache for each build.

```sh
export RB_BUILD_ID=$(git rev-parse --short=12 73b6c5f)
export RB_THREADS=1 RB_SIM_THREADS=1
cargo build --locked --release -p rb-harness --bin rb
rb=target/release/rb
dir=$(mktemp -d)
src=docs/research/review
"$rb" check-pack
python3 -B "$src/review.py" --rev 73b6c5f --rb "$rb" --out "$dir/catalogue"
cmp "$dir/catalogue/inventory.csv" "$src/inventory.csv"
cmp "$dir/catalogue/windows.csv" "$src/windows.csv"
python3 -B "$src/followup.py" --rb "$rb" --cache "$dir/replays" \
  --inventory "$dir/catalogue/inventory.csv" > "$dir/followup.json"
cmp "$dir/followup.json" "$src/followup.json"
python3 -B tools/panel audit docs/panel/heldout-71847c4.json --rev 71847c4
python3 -B -m unittest discover -s "$src"
```

For the standalone checks with the same shell variables, use the following commands. The Day Office text comparisons omit the first line carrying the build ID. Compare the parsed station ledger to [shift.json](../aid/shift.json) and the embarkation digest to `shore.sha256` in [results.json](../wwii/results.json).

```sh
"$rb" grounds --runs 16 --json > "$dir/grounds.json"
"$rb" aid-station > "$dir/station.json"
"$rb" embark | sha256sum
"$rb" pigeon-post --json | python3 -B docs/research/post/verify.py
"$rb" pigeon-post --compare
"$rb" day --compare
"$rb" day --bench
"$rb" formation-day --runs 1 > "$dir/formation.json"
"$rb" formation-day --runs 1 --staggered > "$dir/staggered.json"
"$rb" scale --platoons 9 --minutes 2
"$rb" battalion --compare --loans > "$dir/shifts.json"
python3 -B docs/research/battalion/study.py --input "$dir/shifts.json" --out "$dir/shifts"
cmp "$dir/shifts/results.csv" docs/research/battalion/results.csv
cmp "$dir/shifts/loans.csv" docs/research/battalion/loans.csv
```
