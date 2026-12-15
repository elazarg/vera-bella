# A long journey or the same few steps?

15 December 2026 · [Previous study](../recheck/README.md) · [Six individual judgments](reviews.json) · [Replay evidence](1944/) · [Direct measurements](direct/)

**The simulated people sometimes travel kilometres inside a few metres.**
A second measurement taken directly from the simulated world confirmed the
problem in all three examples we checked. The replay understated it.
Two earlier concerns about communication and much wider trips now look less
troubling. Both reviewers for each case still have concerns overall.

The [follow-up investigation](../motion/README.md) traced the causes,
fixed the original examples and checked six matched runs for other cases.

## Three checks independent of replay compression

Each row compares the same person and time window. The replay column sums
the lengths of the five-minute tracks. The next three columns use the
unrounded world position at every tick. The span is the width and height of
the smallest box aligned with the map that contains all of those positions.
The final column gives the straight-line distance from the start of that window.

| Case, seed, person | Minutes | Replay path | Path at every tick | Span | Displacement |
|---|---:|---:|---:|---:|---:|
| [Kommerscheidt](1944/kommerscheidt.json.gz), 5, 170 | 30–60 | 1,200.0 m | 3,091.0 m | 2.202 × 2.890 m | 1.49 m |
| [Alternate terrain](1944/kommerscheidt-real.json.gz), 4, 146 | 10–60 | 2,140.2 m | 5,673.1 m | 0.400 × 2.159 m | 1.04 m |
| [La Fière](1944/la-fiere.json.gz), 7, 65 | 5–30 | 499.3 m | 520.0 m | 0.003 × 6.010 m | 5.16 m |

**A useful counterexample is person 46 at La Fière in the same run.**
This person travels 866.5 m and ends only 2.23 m from the minute-five
position. Yet their track spans almost 432 m. They start falling back at
593 seconds, recover to steady at 1,280 seconds and return. Looking at total
distance and displacement alone would make this trip seem even more suspect
than person 65's.

The short trips recur across seeds. On the authored Kommerscheidt map,
person 160 in seed 1 records 2,304.1 m within 0.2 by 11.2 m from minute 10
onward. In seed 4 person 125 records 2,380.2 m within 6.3 by 24.7 m in that
window. On the alternate map, seed 1 person 136 records 1,986.5 m within
0.6 by 2.2 m. These additional figures come from the replay alone.

We selected the three direct checks **after** the reviewers identified the
problem. This establishes its existence. It cannot tell us the prevalence
across the catalogue, whether separate instances have the same cause or
how much the behavior changes outcomes. A position change can include
transport or being carried. The direct check measures the positions the
simulation assigns, independently of the viewer. It does not measure effort.

## What changed the reviewers' minds

### Kommerscheidt

The [first review](../README.md) disagreed over hundreds of messages without
a change of active order. This round uses a later build. Both reviewers
questioned the repeated local movement. Neither needed to see a historically
preferred outcome. The alternate map had its own review and remains a work
in progress.

| Map and seed | Messages sent after minute 5 | Numbered orders sent | Addressed order receipts after minute 5 | Previously adopted by that recipient | Adoptions linked to those messages |
|---|---:|---:|---:|---:|---:|
| Authored 1 | 492 | 21 | 24 | 8 | 13 |
| Authored 4 | 505 | 8 | 11 | 11 | 0 |
| Authored 5 | 470 | 11 | 26 | 26 | 0 |
| Alternate 1 | 242 | 8 | 22 | 0 | 20 |
| Alternate 4 | 246 | 9 | 10 | 5 | 2 |
| Alternate 5 | 225 | 7 | 13 | 0 | 12 |

One message can have many recipients. A short command, report, code or reply
can matter without creating a new numbered order. In authored seeds 4 and 5,
every later order receipt repeated an ID already adopted by that recipient.
In seed 1 person 144 adopts five orders after 3,000 s. The new evidence
explains why later traffic can coexist with unchanged instructions. The
original seeds on the old revision have not been reclassified.

One reviewer also questioned a persistent pause on the alternate terrain.
Across all three seeds, people 168–170 and 178–180 receive early orders,
remain well and steady and record no travel after minute five. In seed 4
person 171 adopts the same message as three of them yet moves much farther.
We do not know from the receipt alone what each person's role required.

### La Fière

The two reviewers returned to seeds 4 and 6 and examined fresh seeds 7 and 8.
The repeated runs reproduce the earlier first events and five-minute records.
In seed 6, person 24 starts falling back at 364 and 1,197 s and becomes
steady again at 961 and 1,660 s. Both large reversals line up with those
changes. The message at 1,086.5 s repeats an order adopted at 27 s.
In seed 7, person 19 receives a garbled order at 20 s and adopts it on a
clear repeat at 385.5 s. The observers can distinguish these sequences now.

The interpretation reviewer first found the new episode credible. Seeing
the spatial bounds for people 31 and 65 in the fresh runs changed that
judgment to concerns. The sequence reviewer remained concerned about a
different point. In seed 6 people 102–104 and 109 adopt the same message
at 26.5 s. The first three stop by 300 s while 109 continues. In seed 8 the
walking parties remain separated from the other group at the end. Distinct
duties, slow ground and a short observation window could account for some
of the separation. Inferring a common personal destination from a shared
message would go beyond this evidence.

## Scope and stopping point

Three separate agent sessions using the same model supplied two independent
readings per case. Each had the packet and the authors' scenario context.
Reviewers revisiting an earlier question knew their own prior views.
The [review record](reviews.json) summarizes the final opinions, contrary
examples and limitations before the direct checks. The opinions bind to the
replay packets. The direct measurements are a subsequent engineering check.

**New gameplay remains on hold.** Seven of 22 held-out historical cases
have had some agent review, including this first reading of the alternate
Kommerscheidt map. Fifteen await review. Earlier positive judgments on
Brécourt, Omaha Dog White and Lanzerath belong to their respective builds.
Flers and the three cases here have open concerns. The alternate terrain
shares a scenario family with the authored version. Neither the agents nor
this study independently verified the scenario authors' historical claims.

This round changes observation and review tools only. It leaves the movement
issue open. The next useful experiment is to log the selected destination
and reason at each change in direction for a single affected person.
Compare that with an ordinary out-and-back trip such as person 46's before
changing how the simulator resolves conflicting destinations. A blanket
limit on travel would also suppress credible journeys.

## Inspect and repeat

From the repository root, verify the review digests and build the offline
comparison. It contains all 618 person records from the three directly
measured runs. Switch person IDs or use the comparison button.

```sh
dir=docs/research/judgment/decisions
tools/battle-review --rev 9e2300b status "$dir"
python3 -B "$dir/study.py" --out /tmp/vera-bella-decisions.html
```

The [builder](study.py) checks message totals in all ten runs, compares
each direct chronology with its replay counterpart and checks the person
roster and measurement window. The three chronological records match in
every shared field except the build stamp. Simulation inputs, pack hashes,
first events, outcomes and stopping times agree.

* The ten paired runs use release build `9e2300b` with the
  [single-pass command](../README.md#how-to-read-or-repeat-the-review).
  Use `tools/battle-review` from `6a5cae1` or the current tree for these
  fields. Both Kommerscheidt maps use seeds 1, 4 and 5 for 3,600 s.
  La Fière uses 4, 6, 7 and 8 for 1,800 s. All ten reached their deadlines.
* The three checks use `80e92ba` and add `--travel-from` to the chronology.
  The observer starts on the first whole tick beginning at or after the
  requested second or at entry if later. A person with no observed ticks
  has a null record. Each direct file contains the full roster.
* Together the thirteen executions consumed about 14 CPU minutes in user
  mode. The paired export collects both records in one simulation. A CLI
  test compares both files byte for byte with separate exports of a short
  scenario that ends early.

The following command reproduces the authored map check with the direct measurement binary.

```sh
rb=target/release/rb
"$rb" chronology --scenario kommerscheidt --seed 5 --limit 3600 \
  --no-legacy --hz 1 --thin 10 --travel-from 1800 > /tmp/kommerscheidt.5.json
```

For the alternate map use `kommerscheidt-real`, seed 4 and start second 600.
For `la-fiere` use seed 7, limit 1800 and start second 300.
