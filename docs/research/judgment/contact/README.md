# What did the people who stayed behind know?

15 December 2026 · [Previous review](../motion/README.md) · [Before](before/1944/kommerscheidt-real.json.gz) · [First review](reviews.json) · [Retest](retest/reviews.json)

**The six people who stayed near their starting points now move on.**
They had lost contact before the old controller thought it necessary
to catch up. A new observer exposed the gap between their own information
and what the reviewer could see. A first attempt to reconnect often came
too late. After a second change the six regained contact in both matched
runs and two fresh ones. Later separations still occur.

**Keep new gameplay on hold.** Two new LLM reviewers read the
[final eight runs](retest/1944/) independently. They had the episode notes
and observations, with no earlier opinions. Both had concerns on both
Kommerscheidt maps. They split on La Fière. The [individual judgments](retest/reviews.json)
include contrary examples. Each pair used the same model. The study
revisits three cases already reviewed, so coverage remains seven of 22.
It tests behavior within the supplied scenarios. It does not independently
validate their historical reconstruction.

## The same six people in two runs

On the alternate Kommerscheidt terrain, people 168–170 and 178–180 had
accepted their instructions by 34.5 seconds. In seeds 4 and 10 all six
remained well and covered zero metres from minute ten through minute sixty.
Two questions matter here. Did they know the rest of their group had gone
on? If they lost contact, what evidence did they have for moving?

We ran the original controller with an extra observer at `3a5e091`. The
chronologies matched [the earlier records](../motion/check/1944/) in every
existing field except the build label. In the following table each range
covers three people. All distances refer to **the leader each person
believed they followed** at that instant.

| Seed | People | Leader | Final position update | Believed gap at 60 min | Actual gap at 60 min |
|---|---|---|---|---|---|
| 4 | 168–170 | 166 | 103–105.5 s | 66–70 m | 951–955 m |
| 4 | 178–180 | 176 | 106–108 s | 69–71 m | 1,074–1,078 m |
| 10 | 168–170 | 166 | 103.5–105 s | 62–68 m | 956–959 m |
| 10 | 178–180 | 176 | 106–107 s | 70–71 m | 596–600 m |

In seed 4 person 168 had a position from 105.5 s. At 120 s it put the
leader 70 m away, already 37 m short of the actual gap. At 600 s that
gap was 384 m. Person 171 had adopted the same message at the same time
and at 600 s had a position just three seconds old. Information could
diverge even within the same group.

The [controller](../../../../crates/doctrine/src/individual.rs) normally
decides whether to catch up by comparing its own remaining distance with
the leader's remembered remaining distance. Here it required 100 m of
separation along the journey. All six lost contact before seeing that much
progress. They could wait forever for evidence that would never reach them.
A peer's knowledge stays private.

## One limited attempt to regain contact

The change (`git show 6310112`) applies
during an active group advance. A follower who would otherwise wait must
have evidence that the same leader made progress toward the shared
destination during this trip. With contact lost for over a minute, that
follower can close part of the gap to the last place they remember.
The controller uses the existing 10 m threshold for having moved off,
25 m catch-up gap and arrival tolerance. Local alternatives must still meet
the new boundary. A fresh update immediately takes precedence.

An old position alone cannot establish movement. There is no predicted
future position and no access to the leader's true location. The rule
retains the possibility of separation. The timing and distances are
modeling assumptions. They have no independent historical validation here.

The [regression tests](../../../../crates/doctrine/src/tests.rs) include
an old position without observed progress, a future instruction, a new
leader, a new order, a leader last believed unable to go on, and renewed
contact during a trip. The test for resuming movement failed on the old
controller. The repaired controller stops at the expected place even when
the test runs the clock forward to an hour.

## What the first change missed

Two independent LLM reviewers read [ten runs](1944/) at `6310112`.
The two Kommerscheidt maps each had two new seeds, 11 and 12, alongside
two previously studied seeds. La Fière had two previous seeds. The agents
read each scenario's notes and the packets without earlier opinions.
Both had [concerns in all three cases](reviews.json).

* **Alternate terrain.** In seed 4 the second group regained contact.
  People 178–180 covered 718, 848 and 922 m after minute ten. The first
  group stopped again after closing part of the gap. In seeds 10, 11
  and 12 all six tried to close up but got no new leader positions.
  In seed 11 person 168 still thought the gap was 26 m at the hour. It
  was 919 m.
* **Original terrain.** Both reviewers noticed person 126. The last half
  hour contained 1,864 m of travel in a space 17 by 72 m in seed 5 and
  550 m in 3.4 by 15 m in seed 10. In seeds 11 and 12 that same person
  travelled only 33 and 3 m. The handover after person 118 was wounded
  in seed 12 made sense to one reviewer.
* **La Fière.** Both reviewers could follow a pair who paused before
  going on together. In seed 10 person 62 still walked 342 m inside
  a strip roughly 5 cm wide and 13.4 m long.

### Why repeated messages did not reunite one group

In alternate seed 10 the observer noticed that person 176 sent exactly
five messages in each five-minute interval. The first review packets show
counts. Looking up the [individual messages](repeats.csv) in that run's
replay showed the same command repeated 55 times after minute five.
All 55 were logged as lost for each of 178–180. Some other people did
receive copies. The excerpt joins each sender's message ID in `msgs`
to each recipient's `recv` or `lost` entry in `trace`. The replay's
hash is in the packet. The [sender](../../../../crates/doctrine/src/squad.rs) retries on a timer
while waiting. A repeat alone tells us little about who heard it.

### Two corrections at `e6fff70`

**When to start looking.** The first attempt used the minute already
allowed for a leader to be considered lost. For a group in motion,
the existing rule for losing touch with a neighbour uses six seconds.
The longer wait left time for a moving group to get well beyond its last
reported position. In two ten-minute trials on seeds 4 and 10 using the
shorter wait, all six got new information. We kept the same evidence
requirements and the same stopping point. A brief missed update still
leads to no change.

**Which distance to compare.** People 125 and 126 in original seed 10
had a fixed assignment. Neither used the new recovery rule. Their
other movement decisions still depended on a comparison that could
change with their direction of attention. In a [controlled example](../../../../crates/doctrine/src/tests.rs)
the follower, leader and destination all stayed fixed. Shifting attention
alone prompted an 85 m walk. The [controller](../../../../crates/doctrine/src/individual.rs)
now measures both people's progress against the same assigned place
when the order is active. This test failed before the change. In a
whole simulation many other decisions also change, so a difference in
one person's later movement cannot establish a single cause.

## The full-hour retest

We chose fresh seeds 13 and 14 for the alternate terrain before inspecting
these results. The six people who previously stayed close to their start
all passed 50 m from it within the first two and a half minutes in each
of the [four runs](retest/1944/kommerscheidt-real.json.gz). They all got
new information after losing contact early. Here are the ranges for those
six people. The last two columns start at minute ten.

| Seed | First 50 m | Age of position at minute ten | Path over last 50 min | Net movement over last 50 min |
|---|---:|---:|---:|---:|
| 4 | 139–145 s | 3–4.5 s | 612–1,230 m | 603–792 m |
| 10 | 142–145 s | 0.5–54 s | 495–1,065 m | 312–669 m |
| 13 | 141–145 s | 1–7.5 s | 728–1,006 m | 626–714 m |
| 14 | 138–147 s | 0.5–242 s | 0–446 m | 0–325 m |

**Seed 14 shows the limit.** At minute ten people 168–170 are already
632–850 m from their first sampled positions. They remain well and cover
no further distance. Their leader, 166, also stops. In the last recorded
reason at 612 s the leader is waiting for the group to catch up. At the
hour 169 and 170 have accurate leader positions, while 168's last update
was at 358 s. They believe the gap is 26 m. It is 231 m.

Look at the same separation from the other end. The leader's [own record](waiting.csv)
for 171, 172 and 174 still dates from 158–178 s. The
[group waiting rule](../../../../crates/doctrine/src/squad.rs) uses the
middle gap among the people it considers, with no limit on the age of those
memories. It could keep a group waiting even when several people have
moved on. The [compressed records](../../../../render/SCHEMA.md#beliefs-v3-additive)
are rounded and can omit brief changes. They cannot prove exactly which
positions mattered at every decision. This is the next question worth
testing in isolation.

## What the final reviewers still question

* **Alternate terrain.** The reviewers identified a different pair of
  groups. In all four runs people 124–126 and 158–160 remain well and
  stationary after minute ten. The original controller already showed this
  for all six in seed 4 and five of the six in seed 10. We checked their
  [actual assignments](retest/assignments.csv) after review. They had
  adopted instructions for fixed places at 18 and 18.5 s. They finish
  roughly 101–414 m short of those places. A rule for rejoining a moving
  group does not establish whether to resume a fixed assignment.
* **Original terrain.** The long confined trips by 125 and 126 in the
  first review are gone. Both stay put in the second half of seeds 5
  and 10. Injury histories changed. In seed 10, 126 is wounded at
  1,810.5 s, for example. A controlled test gives stronger evidence
  for the correction. Other confined trips remain. Person 18 in seed
  5 covers 863 m in 15 by 16 m. In seed 10, 134–136 each cover more
  than 120 m in small areas during minutes 45–50.
* **La Fière.** One reviewer found the gradual handovers plausible.
  In seed 7 person 74 is wounded at 237.5 s. At 240 s person 85 already
  lists 75 as leader, while 77 still lists 74. By 300 s both list 75.
  The other reviewer questioned why person 126 in seed 10 stays still with
  several followers after adopting a clear order at 1,248 s. Person 62 in
  that run still covers 260 m inside a 13.5 m strip in 25 minutes.

The full La Fière replay helps narrow the question about 126. In seed 10,
messages 173 and 216 change that person's assigned place at 548 and
1,248 s. Both appear immediately in the active order log. At the end
126 is still 7.5 m from the original place and 193 m from the latest
one. Their leader, 125, has only the original assignment. The last
recorded reason for 126 is keeping a place in formation. Their estimate
of the gap to 125 is accurate to the recorded precision (7.59 m). A
change to how people recover from stale information would miss this case.
The [follow-up on the handover](../succession/README.md) traces both
messages back to person 120 and an earlier report from 125.

We also rechecked [the three original examples of pacing](../decisions/README.md).
In the same windows, Kommerscheidt person 170 in seed 5 covers 463 m
with 204 m net movement. On alternate terrain person 146 in seed 4
covers 946 m with 688 m net. La Fière person 65 in seed 7 stays put.
All three remain well. A long path can represent real progress or a lot
of repetition. The examples and the two sets of judgments are more
informative than a target for distance travelled.

## How to repeat the comparison

The [chronology observer](../../../../crates/harness/src/cmd/chronology.rs)
accepts `--leader-every S` for positive whole seconds. It samples after
the first tick reaching each boundary and at the actual stop, including an
early stop. Without this option the original output stays unchanged.
This observer runs outside decision making. Even a compact replay can now
be paired with these measurements for ordinary group members.

`leader_samples[].people` uses person IDs as indices. A null row means the
observer was absent, unable to act, their own leader, or lacked a leader ID.
A row with just a leader ID and an actual gap means the person had no
position for that leader. Unknown fields are absent.

| Field | Interpretation |
|---|---|
| `leader` | The ID in the person's view of the group. The person they believe is in charge can change over time. |
| `mark_s` | The time attached to the remembered position. This can come from a report. The age of the information is the sample time minus this value. |
| `believed_gap_m` | Distance from the observer to that remembered position. |
| `actual_gap_m` | Distance to the same individual's actual position, if present. |
| `error_m` | Distance between the remembered and actual positions. Both are required. |
| `shared_platform` | Optional in later builds. Platform ID when both people occupy seats in the same vehicle at the sample. A position remembered from earlier may be irrelevant to the current crew drill. |

The [study script](study.py) verifies the alternate map against the
[baseline digest](before/manifest.json), the previous measurements, and
the [first](reviews.json) and [second](retest/reviews.json) review
records. It prints the six people and the two peers in each run, plus
the shorter journeys on the other maps. Run it from the repository root.

```sh
dir=docs/research/judgment/contact
tools/battle-review --rev 6310112 status "$dir"
tools/battle-review --rev e6fff70 status "$dir/retest"
python3 -B "$dir/study.py"
```

Use clean release binaries at the revisions below and a separate output
directory for each. Every run pairs the chronology and replay in one
execution. A dash means we did not run that case at that revision.

| Build | Alternate terrain | Original terrain | La Fière |
|---|---|---|---|
| [Observer only](before/1944/) `3a5e091` | 4, 10 | — | — |
| [First change](1944/) `6310112` | 4, 10, 11, 12 | 5, 10, 11, 12 | 7, 10 |
| [Retest](retest/1944/) `e6fff70` | 4, 10, 13, 14 | 5, 10 | 7, 10 |

For example, the following reproduces the alternate terrain retest.

```sh
out=$(mktemp -d)
for seed in 4 10 13 14
do
    target/release/rb chronology --scenario kommerscheidt-real --seed "$seed" \
        --limit 3600 --travel-from 600 --leader-every 60 --no-legacy --hz 1 --thin 10 \
        --replay-out "$out/replay-kommerscheidt-real.$seed.json" \
        > "$out/kommerscheidt-real.$seed.json"
done
tools/battle-review --rev e6fff70 packet 1944/kommerscheidt-real \
    --input "$out" --replays "$out" --seeds 4 10 13 14 --out "$out/review"
```

For `kommerscheidt` run 3,600 s with travel measured from 1,800 s.
For `la-fiere` run 1,800 s with travel measured from 300 s. All use the same
60-second observation interval. These periodic samples can miss brief
changes. The travel measurements use every simulation tick.

For the [assignment excerpt](retest/assignments.csv) read the first
`adopt` entry for each person from each retest replay on the alternate
terrain. Compare its fixed place with the cumulative position at the
last recorded frame through 600 s and at the end. The order text rounds
the place to whole metres. For the [waiting excerpt](waiting.csv), use
the same terrain, seed 14, and the rows of `fbel` with holder 166 and
subject 167–175. The excerpt keeps time, identities, state and update
time. A live row (state bit 4) can stay live without another row.
