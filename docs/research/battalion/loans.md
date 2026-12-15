# The borrowed ambulance

The first version of [Two hours on duty](README.md) kept every ambulance with
its original company for the whole shift. A contemporary account gives a reason
to revisit that choice. The 31 December entry in the
[324th Medical Battalion's history](https://achh.army.mil/history/book-wwii-99thinfanrtydivision-324thmedbnhistdec44/)
describes one collecting company receiving ambulances from another. It also
mentions a reserve and rotation. This test adds the loan. It keeps the same
460 staff and fleet and leaves rotation for a separate question.

**The loan consistently shortened the transport queue at A, the borrower.**
With half the fleet available, C paid for almost all that improvement in
extra waiting. In the full-fleet runs, C had more room to absorb the loan.
Neither condition produced more completions on average.

## Replay the event

[Build the offline replay](README.md#reproduce). It opens on **Half + loan**
at the change of watch on seed 1. Choose **Replay without loan** to switch
to the original half-fleet run at the same minute. The milestone buttons
move to the first minute sample at or after the printed event time.

| Elapsed time | Evidence in the ledger |
|---|---|
| 16 min | A has four cases ready for a ride after local departures. Officer 42 signs report 16. |
| 16 min 10 s | HQ receives it and radios C. |
| 16 min 20 s | C receives the request. Driver 334 and attendant 335 leave C empty in ambulance crew 90. |
| 18 min 10 s | C's next report reaches HQ. This is the first time the desk knows C has agreed. |
| 24 min 20 s | The crew reaches A and takes four cases. Select **Load 1** to follow case 38. |
| 44 min 20 s | The crew finishes the round trip and takes another four. |
| 60 min | The relief takes the desk. Crew 90 is still on the return leg of its second trip. |
| 64 min 20 s | Back at A, the crew can now leave for C. |
| 72 min 20 s | The same two people and ambulance are back at C and take four cases there. |

At closing, A goes from 88 completions to 97, C from 75 to 66 and B stays at
93. Both shifts finish **256**. Eight rides for A changed the timing and order
of other trips through the shared clearing station. Changing the crew attached
to one queue can change which cases from all three queues finish.

## What the comparison measured

The [protocol](loan-protocol.md) fixed the two conditions and outcomes before
measurement. Reuse the original workload for each seed, including every case's
opening time and origin. Compare each new variant against its own fleet size.
The [64 matched pairs](loans.csv) include all 32 seeds per fleet.

| Mean per two-hour shift | Full | Full + loan | Half | Half + loan |
|---|---:|---:|---:|---:|
| A waiting, total minutes | 410.4 | 293.7 | 5,378.8 | 4,716.9 |
| B waiting, total minutes | 122.0 | 125.3 | 3,169.9 | 3,171.7 |
| C waiting, total minutes | 89.9 | 85.1 | 1,586.7 | 2,218.6 |
| All waiting, total minutes | 622.3 | 504.1 | 10,135.4 | 10,107.1 |
| A finished | 145.34 | 145.44 | 96.13 | 104.19 |
| B finished | 118.53 | 117.09 | 93.69 | 93.41 |
| C finished | 74.63 | 74.97 | 75.69 | 67.91 |
| All finished | 338.50 | 337.50 | 265.50 | 265.50 |

Waiting is elapsed time from readiness until boarding, capped at closing and
summed over cases. Ten people waiting six minutes each count as 60 minutes.
Cases still upstream have no transport wait yet. The CSV includes the number
reaching readiness in each arm because shared supplies can change that number.
The outcome is an administrative handover. The exercise says nothing about
the health of individual patients.

* **Half fleet.** A saved about 662 total minutes and C waited about 632
  extra, on average. A's wait fell and C's rose on every seed. Overall waiting
  fell in 15 pairs and rose in 17. Completions rose in three, fell in three
  and tied in 26. Every crew carried two loads for A and all 32 returns
  were delayed by work already in progress at relief.
* **Full fleet.** Overall waiting fell in 31 pairs and rose in one. Completions
  rose in three, fell in five and tied in 24. Crews made 46 loaded trips for
  A across the 32 runs. In 29 runs the crew was still busy at relief.
* **Requests and retries.** All 64 shifts produced one loan each. There were
  92 requests and 72 clear receipts. Eight shifts had a duplicate clear
  receipt. None released a second vehicle. A separate quiet test with three
  isolated cases checked that enabling loans alone creates no movements.

### Why every change in completions was 16

This was a follow-up observation. In all 128 shifts in the comparison, clearing
used every kit delivered to it and had no case still in service at closing.
It started with 48 kits. Each delivery added 16. A changed stream of arrivals
could change the counts reported to HQ and the destinations of its trucks.
Every difference in completions therefore corresponds to one more or one fewer
shipment reaching clearing. This exact step size comes from the exercise rules.

The replay includes the first loss and first gain in the half-fleet series.
We selected those after measurement to explain the mechanism. With **Half +
loan**, press **Close** and switch seeds.

| Seed | Clearing loads without → with | Finished without → with |
|---|---:|---:|
| 1, original example | 13 → 13 | 256 → 256 |
| 7, first loss | 14 → 13 | 272 → 256 |
| 19, first gain | 13 → 14 | 256 → 272 |

On seed 19 the first request never reaches C. The next arrives at 20 min
20 s. At 24 min 10 s HQ repeats the request because the confirmation has
yet to arrive. C receives it ten seconds later and keeps the same commitment.
HQ learns of the commitment at 26 min 10 s.

## Evidence and limits

The [loan model](../../../crates/sim/src/battalion/loan.rs) uses one standing
agreement. HQ can request a vehicle from C on a fresh report of at least
four waiting at A. C selects the first free eligible crew. Each change of
office takes eight minutes. A load started before minute 60 must finish its
round trip. A crew's permanent unit and availability stay fixed. Its dispatch
office changes only after a one-way journey. The crew ID identifies the
ambulance throughout. The simulation has no separate vehicle condition,
maintenance or driver substitution in this exercise.

The company pairing, threshold, radio procedure, travel times and recall are
assumptions. The historical record supports sharing. It supplies no measured
effect of this policy. The connections between offices varied by location.
In the separate [4 November account by Morrison](https://achh.army.mil/history/book-wwii-schmidt-morrison/),
Red aid station at Kommerscheidt had no collecting-company connection that day.
Four visiting medical staff escorted seven people on foot. The account places
ambulance transport at Blue. The afternoon Kommerscheidt scenarios remain
unchanged.

The [independent audit](study.py) checks the original radio receptions against
each paired run, replays the authority for every request, finds the first free
eligible ambulance, checks every crossing and passenger manifest and reconciles
the clearing supplies. The original 160 ledgers matched the preceding build
after removing the build field. The extended set contains 224 shifts.
