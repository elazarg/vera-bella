# When does a journey start and end?

15 December 2026 · [First six cases](../README.md) · [Intermediate judgments](after/reviews.json) · [Final judgments](settled/reviews.json)

**[Later review](../decisions/README.md)** · Changes in composure help explain
the wide reversals at La Fière. Direct measurements confirm a separate problem
with repeated short trips.

**Both reviewers now find the prebriefed Brécourt episode credible.** The
scheduled wait at Flers also makes more sense, although the response of
another group remains puzzling. At La Fière several people still make long
trips out and back for unclear reasons.

| Case | Seeds on every build | Further seeds on the final build | Sequence reviewer | Interpretation reviewer |
|---|---|---|---|---|
| [Brécourt](../../../../data/eras/1944/scenarios/brecourt.toml) | 1, 4, 5, 6 | 7, 8, 9 | Concerns → positive | Concerns → positive |
| [Flers D1](../../../../data/eras/1916/scenarios/flers-d1-1916.toml), unfinished | 1–6 | — | Concerns both times | Concerns both times |
| [La Fière](../../../../data/eras/1944/scenarios/la-fiere.toml) | 1, 4, 5, 6 | — | Concerns both times | Concerns both times |

These are the reviewers' judgments on the intermediate and final builds.
Both saw the same evidence independently in separate sessions of the same
model. Each reconsidered their own earlier opinion. The records summarize
their reasons and limits. The original reviewers and their [opinions](../reviews.json)
remain separate. No historical winner, score or target range determined a judgment.

## Brécourt · Hundreds of metres almost in place

Person 6 in seed 6 ended minutes 20, 25 and 30 close to the starting area.
Between those observations the original replay recorded 344.6 m of travel.
Every retained position in those ten minutes lay within 12.3 m of the minute
20 position. In seed 5 the corresponding figures were 234.9 m and 8.4 m.
The raw replay showed repeated switches between local movement and returning
to a point that the person had already reached.

The controller recorded completion once, then resumed the journey whenever
the person moved outside the arrival radius. The change (`git show 57b447de67b0d362f9f28b1baac5f8741bb98b33`)
keeps completed rally and withdrawal journeys closed. A new instruction can
send the person to the same place again. Local movement remains possible.

| Person 6, minutes 20–30 | Seed 1 | Seed 4 | Seed 5 | Seed 6 |
|---|---:|---:|---:|---:|
| Original and intermediate travel in metres | 78.4 | 23.9 | 234.9 | 344.6 |
| Final travel in metres | 62.5 | 0 | 0 | 11.5 |
| Condition at minute 30 on final build | Wounded | Well | Well | Well |

The first 15 minutes of samples match across all three builds in all four
runs. The reviewers also looked for cases where the late return was genuinely
different. In fresh seed 9, person 7 first got 50 m from the start at 441.5 s,
long after person 6 at 79.9 s. By minute 20 they were 18 and 39 m from their
starts, respectively. Both settled during the last five minutes. Seeds 7 and
8 offer little evidence on that question. By minute 15 everyone in the
travelling group was wounded, down or dead. Treating stillness alone as
success would reward those runs for the wrong reason.

Person 0 still sends nothing. In seed 1, the 15 addressed receipts include
ten broadcasts, four personal messages and one unit message. None carries an
order. The [scenario gives instructions directly to the teams](../../../../data/eras/1944/scenarios/brecourt.toml#L322-L328).
This limits what a positive judgment says about leadership. Some other paths
also merit caution, including person 10's 117.5 m of travel in the last five
minutes of seed 1.

## Flers · A wait should allow local movement

Following a moving neighbour could renew a destination while a person's own
assignment was to stay or to depart later. The first change (`git show 43c1b725a0046371c1c6a3121ad300261835ef75`)
requires a current journey whose start condition has been met for that
optional movement. It leaves other reasons to move available.

| Among 41 people due to depart at 900 s | Seed 1 | 2 | 3 | 4 | 5 | 6 |
|---|---:|---:|---:|---:|---:|---:|
| Reached 50 m from start before departure, original | 17 | 18 | 17 | 17 | 18 | 18 |
| Same observation after the change | 5 | 6 | 6 | 7 | 6 | 5 |
| Largest individual reduction in distance to marker through 900 s, original, metres | 162 | 165 | 90 | 159 | 164 | 141 |
| Same observation after the change, metres | 20 | 21 | 61 | 21 | 20 | 20 |

The last two rows use each person's rounded initial distance minus their
nearest recorded distance through minute 15. A person can move sideways
without getting closer. In seed 1, person 20 starts 194 m from the marker.
The original run puts them 92 m away at minute 5 and 180 m away at minute 10.
With the change both readings are 182 m. In all six revised runs all 41
record no travel in minutes 10–15 and some travel in minutes 15–20.

Both reviewers accepted that sequence. Their concern moved to the people
who left earlier. Eight are already within 8 m of the marker by minute 10.
Two others, 43 and 53, remain within 2 m of that point through minute 20.
The similarity across runs needs explanation. Proximity alone tells us
little about awareness or what anyone was doing.

## La Fière · The messages were broadcasts

In the original seed 1, people 160–165 recorded just 1.7 m of travel **between
them** after minute 5. All 89 addressed receipts during that time were
broadcasts. None carried an order. The record gives no reason to infer
that six people repeatedly ignored new instructions.

The first change alters the wider sequence. The median distance of those
six from the marker at minute 5 changes from 356.5 to 84 m. By minute 30
all six are down or dead in the revised run. The old pause disappears, but
this comparison cannot isolate its cause.

Both reviewers questioned repeated changes of direction elsewhere. In
seed 6, person 24 remains well and is 363, 112, 319 and 76 m from the marker
at minutes 15, 20, 25 and 30, with no recorded change of active order after
minute 5. In seed 4 person 26 goes from 82 m away to 516 m away and back
to 142 m. A changing local task could explain such trips. The next useful
evidence would be the person's current destination and reason for changing
it at each reversal.

## Scope, cost and stopping point

We revisited the three cases where both original reviewers had concerns.
We kept the original pack data, roster, settings and 30-minute window.
The comparison covers 14 matched case and seed pairs on three builds plus
three new Brécourt runs. Each of the 45 runs has a chronology and a separate
matching replay. Those 90 executions used about 20 CPU minutes in user mode.
All runs are included. The new seeds probe the change in the same scenario.
The scenarios have now informed development, so further independent checks
should include cases untouched by these investigations.

* [Original](before/) uses `92efeec`, with the richer evidence fields.
* [Wait](after/) uses `43c1b72`. Brécourt's matched observations agree with the original.
* [Arrival](settled/) uses `57b447d`, including both changes. The Flers and La Fière
  person histories, samples, outcomes and stops match the intermediate build
  exactly. Both reviewers confirmed their earlier judgments on those records.

**Gameplay stays on hold.** Across the two studies, six of the 22 held-out
historical cases have received any review. Omaha Dog White and Lanzerath had
positive reviews on the earlier build only. Kommerscheidt remains disputed.
Sixteen cases have yet to be read. These judgments use the authors' scenario
research and cover only the simulated episodes. They cannot independently
establish historical accuracy or stand in for reviewing a later build.

## Inspect the records

Run these commands from the repository root with the indicated revisions in
Git history. Open the resulting HTML locally. It contains all the sampled
people and works offline. The fresh seeds have only one column.

```sh
dir=docs/research/judgment/recheck
tools/battle-review --rev 43c1b72 status "$dir/after"
tools/battle-review --rev 57b447d status "$dir/settled"
python3 -B "$dir/compare.py" --out /tmp/vera-bella-recheck.html
```

The status commands verify each opinion's evidence digest. The [viewer builder](compare.py)
checks matched settings, rosters, observation times and receipt totals. To
recreate a packet, use the [original commands](../README.md#how-to-read-or-repeat-the-review)
with the build, case and seeds above, and the newer `tools/battle-review`
from `9787d9e`. The replay stores retained positions. The review tool adds
distances along the path between them, splitting segments at sample times.
The nearest recorded distance uses retained positions and both boundaries.
Sparse positions can omit turns. The two small radii at Brécourt come from
decoding the original replay for person 6 and checking each position after
1,200 s against the position at that time.

Receipt counts distinguish personal, unit, broadcast and redirected messages.
Clear, partial and garbled are a separate breakdown of those same receipts.
Order-bearing receipts overlap both breakdowns. Overheard orders are counted
separately. A recorded change in reason can occur without a new instruction.
