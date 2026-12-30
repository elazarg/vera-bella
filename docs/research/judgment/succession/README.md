# Who heard the change of command at La Fière?

15 December 2026 · [Original question](../contact/README.md) · [Messages](messages.csv) · [Four runs](1944/la-fiere.json.gz) · [Independent reviews](reviews.json)

**The disagreement made sense at first.** In seed 10, person 125 reported
being wounded at 50.5 seconds. Person 120's record showed 125 wounded by
54 s and the previous leader, 124, down by 67 s. At 120 s, person 126
named 125 as leader while 127 and 128 named 126. Both builds reproduce
this split.

At 148 s, 125 announced taking command. Person 120 received message 114
clearly at 150.5 s. The old model remembered the announcement and started
its search for the leader at 125. It then *skipped the speaker* because
of the older wound. The next two changes of assignment went directly to
126, who stayed with 125. Nobody had told 125 to move.

## What changes a listener's mind

The change (`git show 670ca0f5f812ceecff1bc248055443efe3913865`)
lets an understood claim of leadership outweigh an earlier wound report
for that unit. The listener still remembers the injury. A garbled claim
carries no weight. The time of each statement matters because messages
can arrive out of order. Seeing someone's position again tells the listener
nothing new about when they were wounded.

This is a modeling assumption. The simulator treats the claim as credible
until contrary evidence arrives. A later wound report can displace the
speaker again. Seeing the speaker down takes precedence. Each listener
uses their own evidence. We left the rules for who actually leads, how
people move and how messages travel unchanged.

## Same seed, different conversations

In the rerun, 120 sends a repeat of the original assignment to **125** at
155.5 s. The recipient already holds it and does not adopt it twice. At
180 s, 126–128 all name 125. The first message to 126 at 66.5 s, before
the announcement, still happens in both runs.

| Event in seed 10 | [Before](../contact/retest/1944/la-fiere.json.gz) | [After](1944/la-fiere.json.gz) |
|---|---|---|
| Original assignment becomes active | 125 and 126 at 18.5 s | Same |
| First change becomes active | 126 at 548 s | 125 at 752 s, then 126 at 762 s |
| Second change becomes active | 126 at 1,248 s | 125 at 1,209.5 s, then 126 at 1,217 s |
| Net movement of 126 from 300 to 1,800 s | 3.7 m | 212.4 m |
| Final gap to 126's last assigned place | About 193 m | About 11 m |

Both later assignments reach 126 through 125's messages to the group.
Person 132 hears the first one garbled and does not adopt it. Person 129
misses the first and hears the second garbled. Even 120's beliefs keep
changing. A separate report from 125 at 210.5 s changes 120's status
record to OK under the existing rules. The earlier decision at 155.5 s
is the clearest evidence for the fix.

The runs diverge after the announcement. Later assignments differ in time
and place, so the final distances describe each run against its own last
assignment. No distance or ending determines the verdict.

Seed 7 illustrates the other direction. At 76 s, 21 and 22 already record
30 as down. A message that 30 began at 75 s arrives at 77.5 s. Previously
both listeners switched to wounded at 78 s and back to down at 79 s.
The later observation now stands. Elsewhere in this run, 85 lists 75 as
leader at 240 s while 77 still lists 74. By 300 s both list 75.

## What remains open

[The follow-up](../positions/README.md) traces the destinations of person
62 on eight seeds and checks whether 164 and 165 shared the same vehicle.
The original observations below use the revision above.

Two independent sessions using the same model read the four runs and
[scenario notes](../../../../data/eras/1944/scenarios/la-fiere.toml)
without earlier opinions or our message excerpt. **Both had concerns.**
They found plausible changes of leadership and differences in who retained
contact. Both questioned person 62 repeatedly walking a very narrow strip.
From 300 s through 1,800 s this person stays still in seeds 7 and 11,
but travels 268 m and 310 m in seeds 10 and 12 within less than 14 m by
4 cm. Neither run shows a new addressed message or active order in that
interval.

The full replay gives a clue. In seed 12 the stated reason changes to
seeking cover at 320.5 s and taking a position at 327 s. The recorded
path goes about six metres out and back by 334 s. Similar pairs recur.
This explains an individual trip. The precision and repetition remain
open questions. One reviewer also found that 165's remembered distance
to 164 stays near 199 m for 25 minutes in seed 12 despite an actual gap
of 1.3 m. The samples alone cannot show whether 165 used that information.

New gameplay stays on hold. This revisits an existing case. Seven of 22
held-out cases have received a review. The review concerns behavior in
the supplied scenario and does not establish historical accuracy.

## Checking the evidence

The two original chronologies and replays matched their archived SHA-256
digests byte for byte. Reproduce with a clean release binary for each
revision. Use seeds 7 and 10 for `e6fff70`, adding 11 and 12 for `670ca0f`.
The following commands show the latter.

```sh
out=$(mktemp -d)
for seed in 7 10 11 12
do
    target/release/rb chronology --scenario la-fiere --seed "$seed" \
        --limit 1800 --travel-from 300 --leader-every 60 --no-legacy --hz 1 --thin 10 \
        --replay-out "$out/replay-la-fiere.$seed.json" > "$out/la-fiere.$seed.json"
done
tools/battle-review --rev 670ca0f packet 1944/la-fiere --input "$out" \
    --replays "$out" --seeds 7 10 11 12 --out "$out/review"
tools/battle-review --rev 670ca0f status docs/research/judgment/succession
```

### Watch the four recordings

After regenerating the four replays above, use the [camera cues](viewer.json)
with the current checkout's exporter. The output is a single file with
the full WebGL viewer. Open it on your own computer.

```sh
cp docs/research/judgment/succession/viewer.json "$out/index.json"
python3 tools/viewer-offline --manifest "$out/index.json" --all --out "$out/la-fiere.html"
```

The opening pauses on seed 10. **Handover** follows 125 just before the
announcement. **New orders** follows 126 as the first change reaches
the group. **Follow 126** jumps to the second change. The arrows beside
the seed number switch runs. **Play from start** returns to the opening
of the simulation.

[The excerpt](messages.csv) joins seed 10 replay `msgs` to addressed
`recv` and `adopt` events by message and recipient, then to `active` by
assignment and recipient. It includes 120's assignments to 124–126,
selected recipients of 124 and 125's group messages, and 125's leadership
and arrival reports to 120. A blank denotes no corresponding event.
The replay omits overheard reports. Use `fbel` to check 120's remembered
status of 125. End distances use the final cumulative position in `frames2`
and the place rounded to metres in the latest adoption text. Travel uses
every tick. See the [replay schema](../../../../render/SCHEMA.md).
