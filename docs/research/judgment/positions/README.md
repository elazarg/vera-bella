# From the post to the manor

30 December 2026 · [Reviewers’ questions](../succession/README.md#what-remains-open) · [La Fière](../../../../data/eras/1944/scenarios/la-fiere.toml) · [Measurements](positions.csv)

**A squad leader kept choosing shelter inside a building with no entrance.**
The experimental rule eliminated all 39 of those requests in eight seeds.
It shortened the trips in the original examples, but travel increased in
three of the four additional runs. The switch stays off by default.

## See what changed

Run this from the repository root with Python 3.11 or later. It takes the
data from the [default runs](before.json.gz) and the [experiment](after.json.gz).

```sh
python3 -B docs/research/judgment/positions/study.py --out out/la-fiere
```

Open `out/la-fiere/index.html` in a browser. Start on **seed 12**. Select
**1 min**, then **Next request** to reach **6:11.6**. Click or drag along
either plot. The green line follows person 62. The dashed line follows the
destination the simulator is currently trying to reach. Each diamond marks
a change of destination to a point inside the manor. Compare **seed 15**.

## What the leader did

The post of the 507th group is at (690, 460). Fifteen metres to the south,
four stone walls form a closed rectangle between x 680 and 720, y 430 and
445. They are seven metres high. The replays show no wall damage. Person 62
stayed outside the building in all 16 runs from minute 5 through minute 30.
In each run the leader had one distinct active order in that window and
was still well at the end.

In seed 12 the first rush targets the outside of the wall at y 445.95.
At 317.1 s the destination shifts to **444.05**, inside the house. Half a
second later it shifts back outside. At 371.6 s another rush targets the
inside. By 375.1 s the leader has moved nearly six metres, from y 459.22 to
453.44. At 378.1 s the recorded reason changes to taking a fighting position
and the destination returns to the post. The leader never reaches the wall
during this second trip.

[The individual controller](../../../../crates/doctrine/src/individual.rs)
can seek cover within 15 m when under fire. After a short interruption
it allows time to settle. It also accepts an occupied alternative within
8 m of a fixed post. A rush that ends short of the destination can leave
the leader with a routine correction back toward the post. Of 39 changes
to an interior destination, 31 had the stated reason of rushing to cover
under fire and eight of seeking cover from a tank.

## A test with another four seeds

Both columns use the same binary and the same seed for each row. The
first four seed numbers come from the [earlier study](../succession/README.md).
That study used a different revision. We reran both sides here and added
seeds 13–16 after examining the first four. These are exploratory comparisons.

| Seed | Default travel (m) | With cover check (m) | Requests inside, default | With check |
|---:|---:|---:|---:|---:|
| 7 | 0.0 | 0.0 | 0 | 0 |
| 10 | 299.6 | 213.8 | 12 | 0 |
| 11 | 38.4 | 13.3 | 12 | 0 |
| 12 | 232.0 | 30.3 | 15 | 0 |
| **First four** | **570.0** | **257.4** | **39** | **0** |
| 13 | 0.0 | 117.5 | 0 | 0 |
| 14 | 0.0 | 0.0 | 0 | 0 |
| 15 | 22.9 | 180.7 | 0 | 0 |
| 16 | 0.0 | 5.9 | 0 | 0 |
| **Additional four** | **22.9** | **304.1** | **0** | **0** |
| **All eight** | **592.9** | **561.5** | **39** | **0** |

The total change hides the direction in individual seeds. In seed 15 with
the check, person 62 travelled 180.7 m and ended just **15 cm** from the
five-minute position. The controller set 41 destinations while rushing to
cover under fire and 17 while taking a fighting position. Each reason
accounts for about 80 m of travel. Repeated short trips are still possible
with reachable destinations. Once other people choose different cover,
the threats and opportunities change for everyone.

### What the switch does

`RB_DOCTRINE_ON=AVOID_SEALED_COVER` asks the
[cover search](../../../../crates/core/src/terrain.rs) to skip a candidate
when a closed chain of unclimbable walls separates it from the person.
This applies to selected local movement decisions in the individual,
cooperation and tank routines. The
[geometry test](../../../../crates/core/src/nav.rs) uses shared endpoints
and the parity of crossings. It can prove separation without planning an
entire route. It leaves doubtful cases to the usual rules, including a
start on the wall and searches beyond its 64-endpoint bound. A gap, a
breach or a climbable wall can break a loop. A candidate that passes can
still be inaccessible for other reasons. General assessments of cover and
formation planning retain their previous rules.

The [earlier wall experiment](../../../31-assault.md) and this follow-up
both warrant wider comparison. Here the switch changes decisions for
other units too. A shorter path alone tells us little about how someone
under fire should react. The open question is when a soldier who has found
a defensible position should stay there. This study adds measurements,
without a new independent historical judgment.

## Did driver 165 lose contact with commander 164?

At each of 26 one-minute samples from 300 through 1,800 s in default seed 12,
the driver's last mark dated to 60 s. It placed the leader 198.82 m away.
The actual gap was 1.32 m. **Both occupied the same Hotchkiss**, vehicle 3.
The new `shared_platform` field records that fact alongside the stale mark.
[The crew controller](../../../../crates/doctrine/src/tank.rs) checks whether
to bail out and who can command, using the vehicle's seats. An ordinary
crew member without command issues no driving orders. The stale mark is
real. These observations give no evidence that it guided the driver's
movement while the commander was able.

## Repeat the paired runs

```sh
cargo build --locked --release -p rb-harness --bin rb
(
  set -eu
  unset RB_DOCTRINE_ON RB_DOCTRINE_OFF
  export RB_THREADS=1 RB_SIM_THREADS=1
  for arm in before after
  do
    dir="out/la-fiere/$arm"
    mkdir -p "$dir"
    if [ "$arm" = after ]; then export RB_DOCTRINE_ON=AVOID_SEALED_COVER; fi
    for seed in 7 10 11 12 13 14 15 16
    do
      target/release/rb chronology --scenario la-fiere --seed "$seed" --limit 1800 \
        --travel-from 300 --leader-every 60 --motion-of 62 --no-legacy --hz 1 --thin 10 \
        --replay-out "$dir/replay-la-fiere.$seed.json" > "$dir/la-fiere.$seed.json"
    done
  done
  python3 -B docs/research/judgment/positions/study.py \
    --runs out/la-fiere/before out/la-fiere/after --out out/la-fiere
  diff -u docs/research/judgment/positions/positions.csv out/la-fiere/positions.csv
)
```

`--motion-of` takes an initial roster ID. It records the initial state,
each change and the stop. The time is the world clock at the end of a
tick. A decision made at 371.5 s can first appear at 371.6 s. The latest
reason persists between decisions. The study counts a request when the
destination changes to a point strictly inside the walls. It attributes
each step to the state at its end. Distance under a given goal is
descriptive. It cannot establish why each step was taken.

The later observer also reports `posture`, `activity`, `busy_until_s`,
`in_square` and `out_of_action` for people present on the map. The action
clock can outlast a posture change. A trace from this version can include
extra samples at the same position. The saved traces here predate those
fields. Compare the travel and request counts when repeating the experiment
with the new observer.

The [script](study.py) checks run identity, stop conditions, geometry and
the leader and movement observations when collecting new recordings. It
checks the paths reconstructed from positions against `--travel-from` totals
over 15,000 ticks in every run. Each excerpt includes hashes of the full
chronology and replay. All eight default chronologies and replays also
matched those from the build just before the switch was added, byte for byte.

Pack `662bfacad9da2992`, build label `97d6a808879d-dirty`, Linux, Rust 1.100.1.
The binary SHA-256 was
`b44227a9809b5adcf00cac1dfcafa8c427f4a81bc465ac3c41772de9766cca02`.
The [tracked inputs](../../montcornet/README.md#repeat-the-measurement) had digest
`44eab20056445f0a7ba7a248f150793d9f01e7264f1257ee2fd8208e902aa357`.
