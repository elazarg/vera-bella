# What did the infantry see at Quatre Bras?

30 December 2026 · [Observation plan](protocol.md) · [The cavalry drill](../../../22-cavalry.md#6-quatre-bras-16-june-1815-small-scale) · [Review procedure](../README.md)

These two cases are ready for independent review. To review them without
the interpretation below, open a packet and the corresponding scenario notes
at `97d6a808879d`. Each contains the same three seed numbers. Either side
can lose. No reviewer has graded these packets.

| Packet | Scenario notes |
|---|---|
| [42nd Highlanders](napoleonic/quatre-bras-1815.json.gz) | [Two squadrons of lancers approach the line](../../../../data/eras/napoleonic/scenarios/quatre-bras-1815.toml) |
| [69th Foot](napoleonic/quatre-bras-1815-69th.json.gz) | [The order to stand in line while cuirassiers approach the flank](../../../../data/eras/napoleonic/scenarios/quatre-bras-1815-69th.toml) |

To verify the packet identities, enter
`tools/battle-review --rev 97d6a808879d status docs/research/judgment/quatre-bras`.
The [register](reviews.json) contains digests and empty opinion lists. A
verified packet still needs review.

## Scope of the results

All six original runs reached 30 minutes. The British prisoner counts
were 145, 1 and 71 for the 42nd, and 123, 182 and 5 for the 69th.
In the first 42nd run, 29 men surrendered together at 10:59 and 57 at
11:54.5. Follow either group on the map. All 86 were already within a
metre of both adjoining map edges 12 seconds before surrender.

Four of the six detailed horse inspections completed. They cover the
69th in all three runs and the 42nd in seed 1. Empty rider and posture
fields on the other two runs mean unavailable observations. The
separate experiment changing the surrender rule was stopped before
a complete pair was available. No effect is claimed for it.

## Read the record

Build the comparison from the saved observations with Python 3.11 or later.
The result opens from disk and needs no WebGL.

```sh
python3 -B docs/research/judgment/quatre-bras/study.py --out out/quatre-bras
```

Open `out/quatre-bras/index.html`. Choose **First detection**. A line joins
the recorded positions of the observer and the person seen. The map begins
at one second. A detection at time zero therefore uses the next second's
positions. Choose **Mounted contact identified** to find the first British
mark that identifies a mounted French opponent. The observer may be a
different person. Select **Infantry** to inspect the British line.
**G** and **L** in the company strip are the Grenadier and Light companies.

Choose **Person** to follow one soldier at a time. The close view uses a
one-metre grid. When an impact is recorded, the labelled points give the
two positions used in the collision test. They can differ from the tracks
drawn through the surrounding samples. Select either label or use the
numbered link below the map to inspect the other participant. A horse is
identified by its assigned rider. A falling horse can be apart from him.

The [summary](summary.csv) has cumulative observations through each
cutoff. The gallery uses 600 seconds. Validation uses 1,800 here. A blank
time means no such event was observed by that cutoff. Zero is a valid time.
A count of zero concerns only the events recorded by that moment.

## How can a prone soldier be ridden down?

In the 69th, seed 1, select **8:20.5** among the times for **#384** in
No. 7 Company. The horse assigned to **#728** struck this man three times
in 0.6 seconds. The [three records](posture.csv) show what happened
inside a tenth of a second.

| Clock | Start of tick | Requested | At impact | Next tick | Speed |
|---|---|---|---|---|---:|
| 8:20.4 | Standing | — | Standing | Prone | 3.77 m/s |
| 8:20.5 | Prone | Standing | Standing | Prone | 3.22 m/s |
| 8:21.0 | Prone | Standing | Standing | Prone | 3.06 m/s |

The [square drill](../../../../crates/doctrine/src/close_order/square.rs)
asks a man in place to stand. The [kernel](../../../../crates/sim/src/kernel.rs)
can change his posture during a reload. Decisions come before movement,
so the [horse collision test](../../../../crates/sim/src/kernel/cavalry.rs)
met a standing man each time. The end time of the reload stayed at
506.95 seconds. At the middle strike, the horse's centre was 141° from
the direction the soldier faced. Being in place by itself did not stop
the horse. Choose **Select #728** to see a second man, #385, struck
in the same tick.

Over the full run, eight horses accounted for the thirteen ride-downs
of #384. All thirteen caught him reloading. In five of those ticks he
began and ended prone, with an accepted request to stand in between.
A recording that sampled only the start and end of each tick would miss
this. The choice of man followed inspection of seed 1. It deliberately
picks an extreme case.

The next review should ask whether a man could recover to a standing
position while the same horse was still passing over him, and whether
he could continue loading. For this study the rules are unchanged.

## Reading the fields

* A detection is the start of a track in the [perception system](../../../../crates/senses/src/lib.rs).
  The [replay](../../../../render/SCHEMA.md) records contact flags separately.
  We look for a British holder with a French person as the contact, the
  live, mounted and side-known bits all set, with neither the sound-only
  nor the reported bit set. A live mark can be retained for several seconds.
  Observations are in whole seconds. A gap can conceal an earlier recognition.
* The [formation state](../../../../crates/doctrine/src/close_order/square.rs)
  belongs to the unit leader. He estimates how long his farthest file will
  take and allows time to dress ranks. When he reports square, some people
  can still be moving. The study keeps changes of state and positions
  separate. A company that later returns to line still contributes to the
  number of companies that ever reported square.
* [Code 11](../../../../data/eras/napoleonic/cavalry.toml) is the British
  word for line. The opening table includes British shouts of that code in
  the first three seconds. A receipt counts for the envelope addressed to
  the person or unit. Overheard messages are excluded. A clear receipt alone
  cannot establish how someone acted on a command.
* The [horse collision routine](../../../../crates/sim/src/kernel/cavalry.rs)
  records being ridden down and being struck by a falling horse separately.
  Both feed the counter in `ridden_down_share`. Its numerator can include
  repeated strikes. Here the map counter for people ridden down counts each
  British person at most once and excludes falling horses. The CSV gives
  both event counts. The `in his place in square` description means the
  individual flag was on and the soldier was not broken. The controller
  sets the flag when he reaches within 0.4 m of his assigned place.
  Protection from a passing horse also depends on his facing.
* The [prisoner count](../../../../render/SCHEMA.md#prisoners) is cumulative.
  The original replay uses identical wording for a personal surrender and
  the capture of a casualty. In the detailed log, the [capture rule](../../../../crates/sim/src/kernel/capture.rs)
  writes a note naming the captor immediately after the prisoner event.
  The collector checks the build, options, stop, count, event order, names
  and times on **both** sides before classifying British prisoners.
  The prior mount state is the latest `hstat` value at or before the event,
  recorded at replay resolution. A mounted captor may have been passing.
  The simulation records a transfer out of action, with no escort or
  later recapture modelled here.
* [Incidents](incidents.csv) lists every British ride-down, strike by a falling
  horse, colour taken and prisoner event. For prisoners it also gives the
  first wound time in the chronology and the death time from the replay,
  when observed. The people in those two columns can overlap. In the summary,
  the count of prisoners with either event includes each person once and
  only events observed by the stated cutoff. The British denominator counts
  the full roster, including command staff.
* The two maps have different orientations, dimensions and rye boundaries.
  A square denotes a British participant and a circle a French one. A cross
  denotes someone down, dead or out. It does not identify a cause. The
  numbers beside a selected person use the map origin in the southwest.
  The diagram locates people along the recorded segments and rounds to
  0.1 metres. The source recording itself allows 0.3 metres of track error
  and can miss excursions between samples. The study checks the displayed
  health and displacement against the packet at every five-minute sample.
* The pack's label for the French side comes from Maida. These cases use
  the 5e Lanciers and 8e Cuirassiers in the scenario roster. The viewer
  displays those names while preserving the recorded label in metadata.

## Reproduce the observations

### Repeat the full study

Build both binaries using the [release instructions](../../runtime/README.md#timed-runs).
Set `parent` to the original binary and `revised` to the one with both
observers. Use a dedicated working directory. The following command
runs the simulations, builds a complete report with four linked recordings
and compares all four CSV files with the published tables. Allow several
hours. Add `--plan` to inspect the 16 invocations of `rb` without running them.

```sh
python3 -B docs/research/judgment/quatre-bras/repeat.py \
  --parent "$parent" --revised "$revised" --work out/quatre-repeat
```

To resume, use the same command. [The runner](repeat.py) starts one process
at a time with a single worker. It checks the binary, pack files, options
and output digests before reusing any completed job. It checks the parent
chronologies and recordings against the two published packets before use.
The original build must identify itself as `97d6a808879d`.

The 16 calls cover six original chronologies with replays, six text
logs and four instrumented repeats. The first 69th repeat traces the
requests of person 384 using `--motion-of`. The other three repeat the
second and third 69th runs and the first 42nd run.

To build again from those files, without running the simulations, use

```sh
work=out/quatre-repeat
python3 -B docs/research/judgment/quatre-bras/study.py \
  --replays "$work/parent" --inspection "$work/default" \
  --recordings "$work/default" --out "$work/report"
```

### What the builder checks

Both packets keep a SHA-256 digest of every full chronology and replay.
[The collector](collect.py) verifies the replay bytes against the packet.
[The builder](study.py) binds the six excerpts to the SHA-256 digests of
the uncompressed packet JSON. The pack hash is `d7235dd1579dadeb`.

[The comparison](contacts.py) checks that the additional observations
agree with both versions of each replay. It compares the shared fields
of the chronologies, then the movements, injuries, messages, event order
and other existing replay fields. For prisoner events, the new wording
and named captor must match the extra records and the original text log.
The supplementary [inspection archive](inspection.json.gz) keeps the
contacts and one observer trace with its own build identity and digests.
The [first archive](observations.json.gz) remains tied to the parent.

The `--recordings` option adds a link to the selected person at the
displayed time in the WebGL viewer. It verifies the bytes of all four
observer recordings before embedding them. If rebuilding with a different
build ID, use the matching fresh `--inspection` and `--replays` as above.
Inspect **Last horse contact** for the posture recorded during the tick.
**State** shows the sampled posture. Expand **Earlier contacts** and
choose a time to move back.
