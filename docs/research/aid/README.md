# Dressing station, 1916

[Open the offline replay](replay.html) · [Shift ledger](shift.json) · [Input](../../../data/support/ward-1916.toml) · [Paired checks](comparison.json) · [Evidence and limits](../wwi-sources.md)

![At 4 minutes 40 seconds the shelter is full and two teams are waiting at the closed entrance](preview.png)

Pause at **4:40** and change the conditions in the selector. The clock
stays in place. Under the original conditions two patients wait outside
the shelter, two are held at the entrance, and two have already departed.
Select a ledger entry to move to its time. The illustration is schematic.
The actors follow recorded times and the counters report state at the
selected second. The cutoff totals summarize the full 15 minutes.

## What changes

The exercise schedules one telephone desk, foot messengers, two-person
bearer teams, a receiving clerk, an orderly, occupied bays and timed
ambulance departures. A waiting shelter has a finite number of places.
Mud lengthens the loaded journey. Flooding temporarily blocks entry to
the dugout. Both the ground conditions and the staff change the queues.
The simulation uses whole seconds and advances directly between events.
It runs separately from live engagements.

These 16 arrivals, timings, capacities and interruptions are synthetic.
The [historical sources](../wwi-sources.md) support the choice of roles
and conditions. They do not establish the parameters or require the
serial registration step. The exercise makes no inference about injury,
survival, combat protection or the outcome of a battle.

| One input changed | Departed by 15:00 | Waiting before pickup | Of that, outside | Delayed at entrance |
|---|---:|---:|---:|---:|
| Original exercise | 12 | 2,044 | 423 | 109 |
| Dry ground | 12 | 1,781 | 329 | 183 |
| Phone continuously available | 12 | 2,044 | 423 | 109 |
| Passage remains open | 12 | 1,599 | 213 | 0 |
| No waiting shelter | 12 | 2,044 | 2,044 | 109 |
| Third sheltered bay | 14 | 2,044 | 423 | 109 |

All three time columns sum patient-seconds through the cutoff. The
exit count hides very different waits. On dry ground the bearers reach
the closed entrance earlier and spend longer there. Removing the roof
changes time spent outside without changing any handover. Continuous
phone service changes how reports arrive but leaves these totals unchanged.
These are paired checks of one made-up schedule. No parameters were fitted.

A call started during the outage goes by runner and stays with that
runner, including any initial wait. A call already in progress finishes.
The runner must return before carrying another message. Teams take requests
in notification order and stay with the patient to handover. The clerk
records the patient before a free orderly and bay can accept them.
A ready patient retains the bay until the next departure with a free seat.
Resources can be reused at the exact time of release. A departure at
the cutoff counts. Later planned events remain in the JSON and are
excluded from the displayed ledger and counts.

## Connection to the existing simulation

The [paired-bearer exercise](../support.md) records two synchronized
intervals. The importer checks a shared patient, two distinct carriers,
a successful joint release and an observed frame with all three within
one metre of the aid post. It rounds a fractional release time up to
the next second. The [intake check](transfer.json) counted **one**
handover at 28 s, registration complete at 48 s, ready at 90 s and
departure at 120 s. The old drill is a separate cross-era software
check. Its timing never enters the 1916 scenario.

An optional sorted `handovers` list in the input accepts timestamps for
patients already inside. These rows share the same downstream staff.
The ledger marks them with channel `handover`, team zero and zero-length
upstream phases. This is a one-way replay import. Staff availability at
the station cannot feed back into an earlier recorded carry.

## Reproduction

From the repository root with Python 3.11 or later, use a new output
directory. The report builds the interactive view, checks the handover
and runs the six scenarios and a 10,000-record stress check through the
local queue, one run at a time.

```sh
python3 -B tools/test_aid_report.py
RBQ_REMOTE=none tools/rbq test --cpus 2 --rev c36dcca -- -p rb-sim --lib
check=$(mktemp -d)
tools/aid-report --rev c36dcca --out "$check"
for file in replay.html shift.json comparison.json transfer.json; do
    cmp "docs/research/aid/$file" "$check/$file"
done
```

All 10,000 simultaneous requests were accounted for at the cutoff.
9,980 awaited pickup, two were in transit, six were at the station and
12 had departed. This checks the event scheduler and accounting only.
It says nothing about the cost of simulating 10,000 independent people
in the full engine.
