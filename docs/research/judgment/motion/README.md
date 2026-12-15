# Why people kept walking back and forth

15 December 2026 · [Original observations](../decisions/README.md) · [First judgments](reviews.json) · [Second judgments](retest/reviews.json) · [Final measurements](check/1944/)

**The three original loops cleared.** Two movement rules could repeatedly
undo each other. A separate geometry bug could also reverse the next step
even when the destination stayed the same. We changed the controller and
the steering code. The distance measurement and scenario files stayed
unchanged.

| Scenario, seed, person | Minutes observed | Distance before | Distance at `6c9db3a` | Earlier movement in the new run |
|---|---:|---:|---:|---|
| Kommerscheidt, 5, 170 | 30–60 | 3,091 m | 0 m | 50 m from the start by 235 s |
| Alternate terrain, 4, 146 | 10–60 | 5,673 m | 0 m | 50 m from the start by 140 s |
| La Fière, 7, 65 | 5–30 | 520 m | 0 m | 16 m from the first sample at 300 s |

All three remain well. We still need to understand whether they have good
reason to stay there. In particular, the first two finish 521 m and 932 m
from the scenario marker. The marker alone says little about an individual's
job.

**Keep new gameplay on hold.** Two rounds of agent review helped find
further defects. The second round still raised concerns in each case.
The final run is an engineering check. It has no new agent verdict.
Seven of the 22 held-out cases have received a review so far.

## How the same few steps added up

The [previous review](../decisions/README.md) established that the movement
was present in the world positions at every tick. We reproduced the same
three runs with temporary logging at the point where the controller chooses
the next action. Each chronology matched the corresponding saved chronology
in every field except the build label.

**Conflicting destinations.** In the [decision excerpts](requests.csv),
Kommerscheidt seed 5 person 170 tries to reach a station about 283 m away at
2,025 seconds. After less than two metres, the person has fallen sufficiently
far behind the group to trigger a catch-up move about 74 m in the opposite
direction. Half a second later the original choice wins again. The order
stays the same. On the alternate map, seed 4 person 146 switches directly
between the two movement priorities 4,608 times from minute 10 to minute 60.

[The controller](../../../../crates/doctrine/src/individual.rs) now checks
the proposed destination against the constraint that made catching up
necessary. A closer local choice must also respect a compatible station.
The boundary moves when the leader moves. The test exercises a crossing,
a renewed need to catch up and a later opportunity to use the local point.

**Interrupted returns.** At La Fière, seed 7 person 65 steps away from a
fixed place at 1,596 seconds. At 1,599.5 the interruption ends with the
person still about two metres short. The routine immediately asks them to
walk back. Keeping only completed alternatives left this case unresolved
in the first trial. On the alternate map, person 25 shows a related problem
when the interruption keeps recurring after gaps of half a second.

The winning movement now carries its purpose through priority resolution.
An interruption delays a routine return to a fixed post for three seconds.
While the existing recent-event condition holds, the person can also pause
within three metres of the requested local point. Afterward, an alternative
only counts if occupied within the existing 1.5 m arrival tolerance and
within 8 m of the assignment. Overlapping local choices can keep the occupied
point. A new order clears the memory. These are modeling choices. They
do not establish historical timing. Normal travel still has its own rules.

**A fixed destination with changing steps.** Looking beyond the original
examples exposed a separate problem during a trial on the alternate terrain.
Person 207 accumulated 4,246 m in a box less than half a metre across. At
600 seconds the destination was constant. The proposed step flipped direction
in [obstacle avoidance](../../../../crates/sim/src/kernel/hulls.rs). Just
beyond the join between a straight edge and a rounded end, both tangents can
touch the same end. Switching to the smaller turn there sent the walker
straight back to the side.

The approach and the slide now use one clockwise or counterclockwise choice
around the centre. In an isolated sweep, 2,208 of 27,844 walks still had
distance to go after 400 steps with the old rule. All reached their goals
with the change. The regression checks clearance along each step. It covers
one stationary obstacle, including circular and elongated shapes. It cannot
establish that every arrangement of several obstacles is traversable.

The CSV gives short excerpts from `803eb1c` and `33344c6`, with coordinates
relative to the first position in each excerpt. A negative priority denotes
a stop. The previous destination defaults to the current position when none
was set. The immediate and recent columns show the controller's existing
3 and 30 second conditions. The temporary probes were removed.

## What the first fixes missed

On an intermediate build (`84a0325`), La Fière seed 7 person 82 still
recorded 479 m in a 10 by 8 m box while repeatedly returning to a station
relative to a neighbour. On the alternate Kommerscheidt map, seed 4
person 117 recorded 614 m in a 13 by 14 m box during an approach.
The next change (`git show 33344c6`)
separates pausing on an approach from reporting arrival. It also lets a
short correction toward a neighbour wait. A person still follows when
the group moves on.

[Two independent reviews per case](reviews.json) of that build raised
concerns in all three cases. The reviewers found evidence for credible
differences in communication and the timing of longer journeys as well.
Their new examples led to another set of [decision excerpts](requests.csv).

* In Kommerscheidt seed 10, person 140's explanation stays the same at
  2,200, 2,200.5 and 2,201 seconds. The requested positions switch from
  the destination to a station behind the person and back. The first
  sideways step around a wall makes that station look accessible again.
  Keeping the destination during the detour fixes the reversal. A stop,
  changed destination or arrival in the destination area releases it.
* In La Fière seed 7, person 15 wants to help a neighbour. At 341.5
  seconds their separation is 4.98 m. Half a second later the route has
  taken the walker to 5.11 m away. The five-metre rule for starting the
  trip cancels it. Returning to the post puts the neighbour in range
  again. The exception now requires a continuing trip to the same person
  at the same place. Stopping, switching people or a change of order
  cancels it.
* On the alternate terrain, seed 10 person 1's station is about 25 m
  away at 851 seconds. Short gaps in a recurring diversion kept sending
  the person back toward a distant place. The brief pause now applies
  to distant stations too. Once it expires, only a nearby correction
  can wait longer. The longer pause never counts as permanent occupation
  of a station relative to someone else.

These are changes to how people choose or keep a destination. The
[controller tests](../../../../crates/doctrine/src/tests.rs) use synthetic
places and orders. No rule reads a scenario name, seed, participant
number, historical outcome or cumulative distance.

## What the reviewers caught on the second pass

Two LLM agents independently read each pair at `3eae244`. They used the
same model. These are summaries of their [individual judgments](retest/reviews.json).
The observations concern what people did and what they could have known.
The historical winner played no part in the decisions.

| Case | Judgments | What mattered |
|---|---|---|
| [Kommerscheidt](retest/1944/kommerscheidt.json.gz) | Both had concerns | In seed 10, people 140, 172 and 174 now travel 95–148 m in the last half hour. In seed 5, person 125 walks 1,406 m in 22 by 81 m for less than a metre of net travel. Person 140 repeats a short trip late in the run. |
| [Alternate terrain](retest/1944/kommerscheidt-real.json.gz) | One positive, one with concerns | The timing of messages, pauses and onward movement made sense to one reviewer. The other questioned why the same six people in both runs adopt orders within 35 seconds and stay still for the last 50 minutes while a peer moves on. |
| [La Fière](retest/1944/la-fiere.json.gz) | Both had concerns | Person 15 in seed 7 now travels 33 m, down from 1,003 m. Some wider changes in direction line up with recovery after falling back. People 62 and 77 in seed 10 still cover narrow strips repeatedly. |

**A short loop hidden in a long journey.** The last ten minutes of the
seed 5 replay at Kommerscheidt show person 140 covering 480 m in a space
2.8 by 8.5 m. The person keeps returning to the last place they saw a
neighbour. The controller treated this remembered place like a route,
which bypassed the pause already used when the neighbour was still visible.

The last change (`git show 6c9db3a`)
lets the remembered place wait too. In a controlled test a person pauses
after a diversion, goes back once the pause expires, then follows the
ordered route after a minute out of touch even with a fresh interruption.
**The historical rerun cannot verify this particular example.** Person 140
is wounded at 1,872 s and dead by 2,400 s in that run. Counting the zero
metres at the end as a success would be misleading.

## Did the problem move to someone else?

For each run, find everyone whose entire measured path fits in a 25 by
25 m box aligned with the map. The first four columns of numbers show
the longest such path in metres. The last column counts everyone whose
path spanned at least 100 m along either map axis. These are ways to find
tracks worth reading. Neither cutoff has historical significance.
The people in each group can change between runs.

| Case and seed | Before | First review `33344c6` | Second review `3eae244` | Final check `6c9db3a` | People spanning 100 m, before → final |
|---|---:|---:|---:|---:|---:|
| Kommerscheidt 5 | 3,091 | 274 | 79 | 38 | 25 → 18 |
| Kommerscheidt 10 | 3,375 | 3,537 | 84 | 84 | 33 → 23 |
| Alternate 4 | 5,673 | 223 | 325 | 325 | 45 → 45 |
| Alternate 10 | 5,463 | 319 | 398 | 351 | 49 → 46 |
| La Fière 7 | 520 | 1,003 | 69 | 48 | 76 → 90 |
| La Fière 10 | 925 | 224 | 289 | 328 | 84 → 72 |

Looking only at the original three people would have missed the increases
in the first review. Looking only inside the box would still miss person
159 in Kommerscheidt seed 10, who travels 578 m in a 1.6 by 48 m strip and
ends 0.83 m away. In La Fière seed 10, person 62 covers 328 m in a strip
just 13.3 m long. On the alternate map the six stationary people
(168–170 and 178–180) are still well and stationary during the measured
interval in both seeds.

Changing one person's path changes other people's later observations.
After the last change only Kommerscheidt seed 10 and alternate seed 4
have identical chronologies apart from the build label. The other four
diverge. For example, the two stationary people questioned at La Fière in
seed 10 (127 and 128) now cover 217 and 163 m. These comparisons alone
cannot tell us why.

### Why did those six people stop?

The [final trace excerpts](check/assignments.csv) pair each group with a
peer from the same unit. In both runs, 168–170 adopt the same message at
the same time as 171, who travels 802 and 596 m after minute ten.
People 178–180 adopt the same message as 181. In both runs the last
recorded reason for each of the six is the same support assignment.
The replay stores it at reason index 30 in seed 4 and 31 in seed 10.
In seed 10 all six have their final recorded reason by 94.5 seconds.

This gives a reason to stop. It leaves open why that reason lasts so long.
The [exporter](../../../../crates/harness/src/export/trace.rs) omits some
brief changes. The next useful check is what information those six people
still have about the group when it moves away. Reducing total travel
further would make a poor objective.

The [follow-up investigation](../contact/README.md) compares what each
person knew with the leader's actual movement.

## Evidence and reproduction

The comparison uses world positions at every tick from the original start
times. The [earlier observations](../decisions/direct/) use `80e92ba`.
The [three extra runs](before/) use `803eb1c`, which differs only in
documentation. We chose seed 10 before changing the controllers. It was
separate from the initial diagnosis. We examined all six runs when checking
the fixes and refining the handling of interrupted approaches. This is a
regression study of already examined cases. A future independent check will
need different runs.

Each archived packet combines the two runs for one scenario. Each run
includes direct measurements and replay summaries from the same execution.
The packet hashes and [baseline hashes](before/hashes.json) refer to the
decompressed JSON. The comparison checks those hashes, the build labels,
scenario settings, pack identity, roster and measurement windows. An equal
number of ticks includes time spent incapacitated. The CSV export includes
the first wound time where recorded.

| Code | Packets | Record |
|---|---|---|
| `33344c6` | [First review](1944/) | [Judgments and hashes](reviews.json) |
| `3eae244` | [Second review](retest/1944/) | [Judgments and hashes](retest/reviews.json) |
| `6c9db3a` | [Final check](check/1944/) | [Hashes only](check/manifest.json) |

To check the evidence and export all 1,236 matched observations, run
these commands from the root with Python 3.10 or later.

```sh
dir=docs/research/judgment/motion
tools/battle-review --rev 33344c6 status "$dir"
tools/battle-review --rev 3eae244 status "$dir/retest"
python3 -B "$dir/study.py" --csv /tmp/vera-motion.csv
```

To produce new packets from a clean release binary at any of those revisions,
use the [review procedure](../README.md#how-to-read-or-repeat-the-review)
with these windows. Each execution records the whole episode. Only the
direct distance measurement starts later.

```sh
rev=$(git rev-parse HEAD)
out=$(mktemp -d)
rb=target/release/rb
for spec in 'kommerscheidt 5 1800 3600' 'kommerscheidt-real 4 600 3600' 'la-fiere 7 300 1800'
do
    set -- $spec
    for seed in "$2" 10
    do
        "$rb" chronology --scenario "$1" --seed "$seed" --limit "$4" --travel-from "$3" \
            --no-legacy --hz 1 --thin 10 --replay-out "$out/replay-$1.$seed.json" \
            > "$out/$1.$seed.json"
    done
    tools/battle-review --rev "$rev" packet "1944/$1" --input "$out" --replays "$out" \
        --seeds "$2" 10 --out "$out/review"
done
```

To inspect the six assignments at `6c9db3a`, check each replay against
`replay_sha256` in the corresponding packet. In `trace`, select rows whose
third field is the person in question. Take the first `adopt` row and the
last `reason` row. The fifth field of the latter indexes the replay's own
`reasons` array. Compare it with the final two columns of the excerpt,
which count recorded refusals and give the measured path from 600 s.
