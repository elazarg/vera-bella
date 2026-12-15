# A battalion in one field simulation

Plan before measuring the new exercise. Start at `7d718e9` and retain the [original battalion criteria](../battalion/protocol.md). The claim under test is working battalion organization and field support. Keep the scope to unarmed units and simulated service cases.

## Historical challenges

* The [324th Medical Battalion, 31 December 1944](https://achh.army.mil/history/book-wwii-99thinfanrtydivision-324thmedbnhistdec44/) describes one collecting company reinforced by another's ambulances, with a third company in reserve. Test one active origin and one loan with the original two-way authorization. Look for the same crew taking work in another company and coming home. Compare against keeping the crew home. Expect lower time waiting for transport at the active company.
* The [8th Medical Battalion, December 1944](https://achh.army.mil/history/book-wwii-huertgenforest-8thmedbnaardec44/) describes the advanced clearing section at Jagerhaus on 15 December. The general summary says transfer to Army ambulances freed collecting-company ambulances for forward work. Use this separate formation to challenge the model. Compare direct service from three origins with transfer to an attached platoon. Expect shorter occupied round trips and more availability for the collecting crews. Count waiting after transfer as well. A gain on one leg need not translate to earlier arrival at clearing.

Both reports have been read. These are independent historical accounts of organization and qualitative checks of interactions, with no blind historical time series. Exclude the historical casualty totals from tuning and scoring. Use the same table-based staff, assumptions about bays and speeds, synthetic arrivals and two-hour horizon in each matched pair. Keep the earlier assumption of five available ambulances per collecting company, plus a loan when requested. No modern map, diagnosis or historical reconstruction of the day's losses.

## What would count

1. One persistent ordinary `Sim` must contain the 460 battalion staff, four companies, eleven platoons, outside field detachments and the vehicles at the same time. Movement must change the service record in both directions. A field team waits for actual collection before reuse. An ambulance and supply truck must reach the destination before credit. Include staff and moving loads across the change of watch at 3,600 seconds.
2. Preserve local queues, signed reports, receipt-dependent decisions, company and HQ succession, equipment custody and the outstanding dispatch book. Trace an actual delivery after relief based on a report from the outgoing watch. Compare with HQ dispatch removed. Show what work continues and where it stops.
3. Reconcile every assignment, intermediate stop, manifest, stock movement, crew return and unfinished case. Count simultaneous field work, transport, resupply and clearing. Report each source separately. Do not certify a run just because a total looks plausible.
4. Use seeds 1–3 for each pair in the ordinary engine and a matched crew timetable with the same sites and workload. Repeat a detailed seed exactly. On seed 1 also withhold HQ dispatch in the three-origin transfer exercise. Use the existing 32-seed service comparisons for broader context. Compare timing and outcomes, including any contrary results, with no fitting after inspection.
5. Publish seed 1, machine-readable results and a replay distinguishing observation from desk knowledge. Recheck the existing 224 shifts. State the costs, any missing service and the boundary of the milestone.
