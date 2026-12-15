# A battalion on one field clock

**The battalion milestone is met for organization and field support.** A medical battalion works with outside field parties and an attached transport platoon in the ordinary simulator. The same people and equipment stay accountable through a change of command, an intercompany loan and a transfer between formations. The [original criteria](../battalion/protocol.md) and [field plan](protocol.md) set the scope.

The strongest result concerns the handover. In two runs the incoming officer sees almost identical queues. In one run the officer sends a truck. In the other the officer waits. The difference comes from work the outgoing watch already ordered.

This is a two-hour unarmed exercise with synthetic demand. Its evidence covers the organization and concurrent services below. General combat, historical rates of loss and patient outcomes remain outside the demonstration.

The [ledger audit](audit.py) now reconstructs the lender’s commitment and the
later confirmation available to the desk. It rejects a premature promise or a
duplicated request, while accepting a retry before confirmation arrives. Rechecking
the saved ledgers reproduced the compact and wide result tables and both origin
tables byte for byte.

## Minute 60

Open the offline replay on **Direct service**, **Individual**, **Relief**. Use the same minute in **Transfer station**. Both runs use seed 1. All times below are elapsed.

| What the incoming desk can reconstruct | Direct | Transfer |
|---|---:|---:|
| Clearing report 59 signed at 59 min, filed ten seconds later | 0 units | 0 units |
| Cases waiting on that slip | 14 | 15 |
| Reserve plus reported queue | 46 | 47 |
| Sent to clearing, still unconfirmed by the report | 32 | 48 |
| Shortfall seen by the new officer | 14 | 0 |
| New dispatch at relief | Crew 2, 16 units | None |
| Actual clearing queue at relief, visible to the observer | 14 | 15 |

The outgoing officer is person 0. Person 6 inherits the book at 3,600 s. The direct run sends crew 2 on report 59. That truck reaches clearing at 4,160 s. The transfer run already has three loads travelling there. Its crews arrive at 3,670, 3,720 and 3,900 s. Neither office gets credit for the stock on the road. Both observers see 48 units in transit after the decision.

Switch to **Timetable**. The decision reverses. The direct desk now has 48 units outstanding, while transfer has 32. A cheaper clock can change who signs an order even with the same roster, policy and workload.

## What finished and what waited

All 526 jobs in the three-origin seed 1 exercise reconcile at 7,200 seconds. Each job stays with its original company for reporting. The transfer queue and onward passengers are part of transport in the underlying nine-stage ledger.

| Individual movement, compact field | Direct | Transfer | Transfer with HQ dispatch withheld |
|---|---:|---:|---:|
| Waiting at collecting station | 55 | 70 | 454 |
| Ready for first ride | 78 | 0 | 0 |
| In first vehicle | 27 | 0 | 0 |
| Waiting at transfer | 0 | 80 | 0 |
| In onward vehicle | 0 | 12 | 0 |
| Waiting at main clearing | 78 | 60 | 24 |
| Finished for A | 104 | 130 | 23 |
| Finished for B | 97 | 109 | 13 |
| Finished for C | 87 | 65 | 12 |
| **Finished overall** | **288** | **304** | **48** |

**C finishes 22 fewer jobs while the total rises by 16.** Company A finishes 26 more, B another 12. A shorter ride to the transfer station frees collecting crews, but the queue moves downstream. At relief 170 people are on duty in the transfer run. In 84 minute snapshots, field parties, bearers, intake staff, collecting and onward vehicles, supply trucks, clearing staff and the watch all have active work together.

With HQ dispatch withheld, all three companies still receive field parties, process 24 jobs each and move those 72 jobs onward. Clearing consumes its own 48 units. The field continues to work while all 640 units remain at HQ. The small wait for rides in this condition reflects how few jobs ever become ready.

## Two historical checks

The [324th Medical Battalion history, 31 December 1944](https://achh.army.mil/history/book-wwii-99thinfanrtydivision-324thmedbnhistdec44/) describes one collecting company working with ambulances supplied by another. A third was in reserve. The exercise asks whether a loan reduces waiting at the active office. The record also describes four-day rotations. We have one borrowed crew and a two-hour watch exercise, with no four-day cycle.

On compact seed 1, A reports at 960 s. HQ receives the slip at 970 s and C receives the request at 980 s. Crew 87 reaches A at 1,060 s. It takes three loads for A. At relief the last load has just reached clearing. Crew 87 is still away. It reaches A again at 4,110 s and C at 4,190 s. Driver 328 and attendant 329 keep their seats. A completes 136 jobs against 124 with the crew held at home.

The [8th Medical Battalion report for December 1944](https://achh.army.mil/history/book-wwii-huertgenforest-8thmedbnaardec44/) places an advanced clearing section and Army ambulance platoon at Jagerhaus on 15 December. Its summary credits the arrangement with releasing collecting-company vehicles for other work. Use that account to check the direction of the change in round trips and free crew time. The temporary section later closed as the main station moved. The exercise keeps sites fixed and represents sorting as a queue of intact loads.

These are separate historical accounts read before the comparison. The interaction checks are qualitative. The two exercises use one table-based roster, with no attempt to reconstruct the actual 8th and 324th personnel lists. The records supply neither the exercise times nor a score for the finishes.

## Paired results

[Compact field](results.csv) · [By company](origins.csv) · [First layout](wide.csv) · [First layout by company](wide-origins.csv)

The plan specified three paired workloads for each comparison on two clocks. Both layouts also have seed 1 with dispatch withheld. That gives 52 ledgers plus a byte-identical repeat of the detailed transfer run in each layout. The repeats do not count as additional observations.

**A loan reduced waiting in all 12 comparisons.** In the compact individual runs an average shift accumulated 72.83 case-hours of waiting for a first ride without a loan and 56.28 with one. In these runs no demand competes at the lender. The [earlier 32-seed comparison](../battalion/loans.md) shows how that matters.

**Transfer freed crews in all 12 comparisons.** On the compact field a completed collecting round trip averaged about 1,018 seconds direct and 339 seconds with transfer. Free collecting crew-hours rose from 3.06 to 17.66 per shift. The first queue fell from 139.27 to 5.78 case-hours, while the new queue at transfer accumulated 135.72. Across all layouts and clocks the transfer exercise reduced total time from opening to main clearing in just one of the twelve pairs. The other eleven were slower on this measure.

| Layout and clock | Held back | Loan | Direct | Transfer | Transfer minus direct |
|---|---:|---:|---:|---:|---:|
| Compact, individual | 124 / 124 / 124 | 136 / 136 / 136 | 288 / 288 / 288 | 304 / 272 / 272 | +16 / −16 / −16 |
| Compact, timetable | 128 / 128 / 128 | 140 / 140 / 140 | 288 / 288 / 288 | 288 / 288 / 272 | 0 / 0 / −16 |
| First, individual | 124 / 124 / 124 | 136 / 132 / 136 | 272 / 272 / 272 | 256 / 272 / 272 | −16 / 0 / 0 |
| First, timetable | 128 / 128 / 128 | 140 / 136 / 140 | 276 / 276 / 288 | 260 / 272 / 272 | −16 / −4 / −16 |

Each cell gives completed jobs for seeds 1, 2 and 3 in order. Compare held back with loan on A alone, direct with transfer on A, B and C together. Each no-dispatch control finishes 48. The result on seed 1 reverses across layouts, and the timetable misses the gain in the compact layout. The three workloads give little evidence about how often a gain occurs.

* `ride_wait_s` sums seconds from ready to departure. `relay_wait_s` starts at first drop and ends at onward departure. `to_rear_s` runs from opening to arrival at main clearing. Each clock stops at cutoff for unfinished jobs. The table's timing comparisons average each shift equally.
* `free_s` counts uncommitted time of enabled collecting crews assigned to active origins. The company files include standby offices. `mean_round_s` uses only returned passenger trips. `first_leg`, `at_relay` and `onward` divide the `transport` column.
* `across_relief` counts completed deliveries at or after relief based on earlier reports. `decided_after` counts the subset dispatched by the new officer. `concurrent_minutes` counts minute samples with the services above active together, including onward transport when applicable. `open_legs` records journeys still in progress, including empty returns.
* `radius_m` measures the farthest bay from its station centre. The maximum fell from 410.51 to 86.46 m. `bay_gap_max_m` measures the gap between successive vehicles at transfer. That maximum fell from 400 to 125.02 m. These distances still matter when interpreting the missing handling time.

## What runs in the engine

* [Roster and places](../../../crates/sim/src/battalion/field/layout.rs) put 42 HQ staff, three collecting companies of 102 and a clearing company of 112 in one battalion with eleven platoons. The [source discrepancy](../battalion/protocol.md) of 460 versus 461 remains explicit. Three outside platoons have six pairs each. Another platoon provides ten two-person onward crews. The 56 attached people are separate from the 460.
* Of the 45 vehicles, 30 belong to collecting companies, ten to the attached platoon and five to stores. Five ambulances per collecting company are available. The rest stay parked. Vehicles have crew seats. Jobs travel as manifests of up to four. A stores truck carries 16 units. Intake and clearing consume one unit each when starting work, and take 120 and 240 seconds respectively.
* [Movement](../../../crates/sim/src/battalion/field/motion.rs) advances one persistent `Sim` on flat terrain in 14,400 half-second ticks. Everyone shares the same world. An exchange every ten seconds books physical stops. Each field pair must wait until a bearer crew reaches it before it can return. Vehicles remain committed until they return. [Duties](../../../crates/sim/src/battalion/field/mod.rs) connect movement to the existing shift's receipts, supply book and loan terms. A 480-second estimate helps decide whether to ask for the loan. Actual stops control reassignment.
* The timetable retains the same workloads, sites, crews, receipts and service policy. It uses straight-line bookings at 1.35 m/s on foot and 2 m/s by vehicle, with 720 ten-second steps. It omits individual physiology, turning, acceleration and traffic. Both versions issue scripted movement orders. Staff do not choose sites or redesign the organization.
* Each office sends once every four minutes in rotation. A slip signs the local queue, stock and cumulative receipts. Only a clear receipt updates the HQ book. At relief the outgoing sets pass to new operators in four companies and at HQ. The detailed and timetable runs check actual office leadership, radio custody and seating at each minute.
* [Independent reconstruction](audit.py) walks the exported intervals, arrival samples, manifests and slips. It recomputes each dispatch from the desk's own book, checks the stock and unfinished work at each minute, and reconciles both sides of the relief. [Negative tests](test_field.py) change arrival times, positions, manifests, signatures, receipts, seats and a pending load.

## Limits of the comparison

An arrangement can change availability just by changing the lengths of its routes. In the first layout a single station could span hundreds of metres. The [layout check](protocol.md#layout-check-added-after-inspecting-the-first-runs) retains that whole comparison. Changing the field affects several distances and radio origins together. There is no way here to separate those effects. Two compact pilots also exposed parked vehicles obstructing direct service. The final run keeps all 45 vehicles and [checks lane clearance](../../../crates/sim/src/battalion/field/tests.rs).

Internal movement between bays still takes zero time. Cases have no independent bodies. The service clock omits internal staff movement, a separate sorting workforce and the time to move supplies from a receiving bay. The exercise stops at main clearing. No inference about survival, historical throughput or the outcome of a battle follows from it.

## Reproduce

From the repository root, run the compact comparison and open `/tmp/field/report.html` locally in a current browser. For one quick ledger use the timetable command alone.

```sh
cargo build --release --locked -p rb-harness --bin rb
target/release/rb battalion --field direct --seed 1 --timetable > /tmp/direct.json
python3 -B docs/research/field/study.py --rb target/release/rb --out /tmp/field
FIELD_RUNS=/tmp/field/runs python3 -B -m unittest discover -s docs/research/field
cmp /tmp/field/results.csv docs/research/field/results.csv
cmp /tmp/field/origins.csv docs/research/field/origins.csv
```

The script saves every input ledger under `runs/`. Use `--input /tmp/field/runs` instead of `--rb` to audit and rebuild without simulating. The replay embeds all ten seed 1 ledgers. To reproduce the first layout, run the current study script with a binary from `3795e06` and `--layout wide`. The compact engine is `6f2fc80`. The binaries were built from the changes before their commits. Their recorded build labels are `a83be0ee817d-dirty` and `5fc8d1c846e4-dirty` respectively, both with pack 1944 `662bfacad9da2992`.

On this shared machine the compact comparison used about 49–58 seconds of user CPU per detailed shift and at most 108 MiB resident memory. The timetable used under 0.1 seconds of user CPU. These are local resource observations from release builds, with several processes sharing the host. The prior [224 service shifts](../battalion/README.md) and [single-vehicle comparison](../battalion/movement.md) again produced the saved tables and movement record byte for byte.
