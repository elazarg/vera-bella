# Two hours on duty

**The battalion support exercise passed its [five checks](protocol.md).**
The subsequent [field demonstration](../field/README.md) reaches the organization
and field support milestone with the full staff, outside field parties, supply
trucks and two levels of movement detail. The account below describes the earlier shift.

A single medical battalion can now run a shift with four companies, eleven platoons
and 460 people. Its headquarters can be wrong for minutes at a time. All companies
draw on the same store. A change at one office can delay work at another.

The exercise has its own service clock. It uses the engine's people, units,
physiology and radio deliveries. In one comparison eight couriers move in the
ordinary individual simulation. The rest work at crew level. A general battalion
in a historical field scenario still lacks this continuous link between the
headquarters, subordinate units and support services.

## Follow a temporary loan

The [follow-up](loans.md) adds 64 shifts to the 160 original runs. Open
the replay on **Half + loan**, then select **Close**. A finishes nine more
cases, C finishes nine fewer and the battalion total stays at 256. Switch
to seed 7 or 19 to see the total fall or rise by one supply load. The loan
is conditional on two radio deliveries and a free ambulance. Its driver
and attendant have to travel between offices and finish any existing trip
before changing duties.

[Driving the borrowed ambulance](movement.md) compares the original
timetable with travel on the ordinary vehicle clock for that single loan.
Open the paired map at **Relief**. Both crews are still returning to A,
with 10 seconds remaining on one clock and 260 on the other.

## Look at minute 43

In the [offline replay](#reproduce), select **Ordinary**, seed 1 and minute 43.
In the ordinary run of seed 1, **Collecting A has no kits left. The last count
on the desk is ten.** The report is eleven minutes old. The duty officer knows
a truck left. The office has yet to hear what happened to its load.

| Shift time | What happened at A | What headquarters received or did |
|---|---|---|
| 32 min | Officer 42 recorded 10 kits, 4 waiting and 48 kits received so far | Report 32 arrived ten seconds later |
| 33 min | | Crew 5 left with 16 kits |
| 36 min | No kits left, 4 waiting | Report 36 produced no usable receipt |
| 39 min | Crew 5 delivered 16 kits | No automatic update |
| 40 min | 10 kits left, 8 waiting, 64 received so far | Report 40 also failed to get through clearly |
| 43 min | No kits left, 2 waiting | Report 32 was still the latest count |
| 44 min | No kits left, 5 waiting, 64 received so far | Report 44 arrived at 44 min 10 s |
| 45 and 46 min | | Crews 3 and 5 left with 16 each. The desk sought 21 kits including reserve |
| 51 and 52 min | The two loads arrived | The crews remained committed until minutes 57 and 58 |

Switch to **Couriers** at the same minute. At **Close**, both versions have finished
336 of 526 cases. In the courier version 32 are aboard and 56 are waiting at clearing.
With radio all 88 are already at clearing. With **Detailed couriers** the split is
16 and 72. Identical completions can hide very different work for the next watch.
Use **Find unfinished** to follow a case, or **Save run** for its full JSON ledger.

## What changed across 32 matched workloads?

Means per shift from the [160 individual results](results.csv). All conditions
use exactly the same opening times and origins within a seed. The last row is
the [additional movement comparison](protocol.md#additional-movement-check)
specified after looking at the first seed. The first four conditions were fixed
before measurement.

| Condition | Reports accepted of 120 | Age at HQ, min | Staff hours | Awaiting ride at close | Aboard | Finished |
|---|---:|---:|---:|---:|---:|---:|
| Ordinary | 98.44 | 3.33 | 514.22 | 0.00 | 1.00 | 338.50 |
| Couriers only | 61.00 | 12.13 | 521.82 | 1.78 | 27.00 | 330.75 |
| No dispatch | 98.44 | 3.33 | 270.64 | 0.00 | 0.00 | 48.00 |
| Half fleet | 98.44 | 3.33 | 478.37 | 149.28 | 28.88 | 265.50 |
| Detailed couriers | 62.00 | 11.63 | 521.33 | 1.19 | 23.22 | 332.75 |

* **Information.** Courier-only shifts finished fewer cases in 14 pairs and tied
  in 18. The largest reduction was 32. Ordinary reports took ten seconds when
  received clearly. News aged between calls and through missed calls. Age is
  measured from observation at every company-minute with a report, then averaged
  by run. Out of 484 possible observations, ordinary shifts averaged 13.25 with
  no report yet, against 37 for couriers. These are counted separately.
* **Capacity.** Halving the available fleet reduced completions in every pair
  by 48 to 96 cases. The queue moved. Cases awaiting intake fell from 104.19
  to 39.84 on average while the queue for transport grew by 149.28. Measuring
  just the first queue would reverse the conclusion.
* **A built-in limit.** All dispatch-enabled shifts sent all 40 loads. Each
  completed case consumes two kits. Even perfectly shared stock of 760 kits could
  finish at most 380 of the mean 526.12 arrivals. Without dispatch, clearing's
  48 initial kits cap completions at 48. Every seed hit that ceiling. These
  results test accounting and dependencies. They give no historical throughput
  estimate.
* **A distribution problem.** Ordinary shifts averaged 177, 174 and 176 arrivals
  at A, B and C after rounding, yet finished 145, 119 and 75 from those offices.
  The surge always starts at A and ends at C. The schedule, travel times and
  exhaustion of shared stores all vary with origin. These runs cannot identify
  their separate contributions. Rotate the order before attributing this gap to
  a company's performance.
* **Detail matters.** The eight individual couriers delivered accepted reports
  in 385 seconds on average, against 430 seconds on the coarse clock. They got
  one more report through each shift. Completions rose in six pairs, fell in two
  and tied in 24, spanning differences of −16 to +16. These changes come from
  replacing the walking approximation while keeping the dispatch policy fixed.
  The comparison gives no reason to assume the shortcut preserves individual
  histories.

An ordinary shift assigned work to 448–452 distinct people. The minute-sampled
peak averaged 385.19 people. Staff hours sum the actual duty intervals up to
closing, including watches and empty return trips. Unassigned staff remain on
the roster. The counts in the table describe the synthetic workload only.

## How the shift works

* The [roster](../../../crates/sim/src/battalion/roster.rs) partitions every person
  into one crew. The headquarters and four company watches each have a duty officer,
  an operator and clerks. At minute 60 the relief takes the register and the set.
  A watch operates as a team. Clerks have no individual paperwork queue.
* A fixed stream generates arrivals each minute for 105 minutes. Each company gets
  zero to two, with two extra at one company for each successive 35-minute block.
  Bearers collect a case, an intake crew takes a kit, and a crewed ambulance leaves
  with four cases or after the oldest has waited two minutes. Both clearing platoons
  serve one queue and each new job consumes a second kit. A case is a numbered
  exercise job. There is no patient prognosis or later hospital simulation.
* The [company offices](../../../crates/sim/src/battalion/links.rs) take turns
  reporting once a minute. A clear addressed radio receipt unlocks the original
  reading. Alternatively a free courier carries it and must walk back before
  reuse. A missed slot is recorded. The [desk](../../../crates/sim/src/battalion/desk.rs)
  knows only received counts and its own shipment history. It discounts loads
  sent since each company's last signed receipt. Each minute the largest positive
  deficit against the waiting queue plus reserve gets one available truck.
  Reserves are 16 locally and 32 at clearing. Older observations break equal
  deficits. A newer report supersedes an older one.
* The [service model](../../../crates/sim/src/battalion/mod.rs) advances every
  ten seconds. An ambulance or truck is bound to a crew. Vehicle legs have
  scheduled durations, with no traffic, breakdowns or independent vehicle physics.
  Ordinary walking uses the slowest crew member's speed factor. Physiology books
  level walking or standing, with a fixed extra delay for carrying. Detailed
  [couriers](../../../crates/sim/src/battalion/couriers.rs) use individual walking
  controllers on a flat map at 0.1 seconds. Their positions and physiology
  transfer back every ten seconds. The office signs only after physical arrival.
  They share that map with the other seven couriers. The other staff stay on
  the service clock.
* JSON IDs are array indices. The viewer numbers cases from one. Case stamps
  record opening, assignment, station arrival, processing start, readiness,
  boarding, arrival at clearing, clearing start and completion. The last actual
  stamp determines status. A vehicle's scheduled arrival or return can extend
  past closing. An unfinished individual walk has a null arrival or return.

## Historical credibility

The [Army medical history](https://achh.army.mil/history/book-wwii-medsvcsinmedtrnmnrthrtrs-prologue/)
supports the division of work and distinguishes this battalion from regimental
medical detachments. The [transcribed July 1943 organization tables](https://www.med-dept.com/articles/organization-medical-department-units-personnel-vehicles/)
list a strength of 460 and thirty ambulances. Their component totals give 461.
The exercise uses the aggregate and assigns the residual 42 to headquarters.
The [protocol](protocol.md) records the discrepancy. This is an authorized
structure adapted for training. Actual attendance and assignments would need
unit records.

Two contemporary accounts expose limits of this exercise.

* The [8th Medical Battalion's November 1944 report](https://achh.army.mil/history/book-wwii-huertgenforest-8thmedbnaarnov44/)
  describes exchanging facilities with the 103d and moving clearing platoons
  in stages. Both of ours remain in one place.
* The [324th Medical Battalion's December history](https://achh.army.mil/history/book-wwii-99thinfanrtydivision-324thmedbnhistdec44/)
  records a borrowing of ambulances, a reserve company and company rotation.
  The original five conditions fix vehicles to local companies. The two
  [loan conditions](loans.md) allow one vehicle and its crew to change offices.
  Neither rotation nor a reserve company is modelled.

These are structural checks against historical accounts. No measured workload,
route, communications fit or elapsed time from either unit went into this drill.

## Reproduce

From the repository root, use the release build. The original run used
`650058715444` and the extended run used `e5375533a8ca`. Both used pack
`1944 32658a732ddd87d4`.

```sh
cargo build --locked --release -p rb-harness --bin rb
target/release/rb battalion --seed 1 --variant half-loan > /tmp/shift.json
python3 -B docs/research/battalion/study.py --out /tmp/battalion
cmp /tmp/battalion/results.csv docs/research/battalion/results.csv
cmp /tmp/battalion/loans.csv docs/research/battalion/loans.csv
```

Open `/tmp/battalion/report.html` offline. To retain all observer ledgers,
redirect `rb battalion --compare --loans` to a file and pass it to the script
with `--input FILE`. Omitting `--loans` preserves the original 160-run format.
The script accepts both versions. The [audit](study.py) independently reconstructs the roster,
crew occupancy, case events, stores, reports and desk knowledge. It checks
121 samples per shift including the start and close. The normal and detailed
seed-1 ledgers replayed byte for byte, as did the new half-loan example.
Writing the 224 release ledgers took about 26 seconds and 16.6 MiB peak
resident memory on one logical CPU of a shared host. This is a local cost observation, with no speed claim
for a full-detail battalion.

The ordinary engine also has an explicit [Battalion level](../../../crates/core/src/org.rs).
Maida's formed infantry now reports companies under battalion staff. Its
seed-1 text event fingerprint for the first minute matched the earlier build.
The [succession test](../../../crates/sim/tests/succession.rs) checks who
believes command has passed to them. Existing saved gallery headers retain
their original labels.

## The next gap at the time of this study

The [single-vehicle check](movement.md) and [full field comparison](../field/README.md)
subsequently tested the proposals below.

The loan now preserves identity, responsibility, reports and open trips in
the service exercise. Reproduce it in an ordinary scenario with individual
vehicle movement and check arrival order against the service clock. The broader
milestone requires evidence across more than one formation, including continuity
under changing assignments, local observation and reporting, ordinary vehicles
and several support services working concurrently. A second independent
historical check must challenge those interactions. The existing scale runs and
this one shift leave those questions open.
