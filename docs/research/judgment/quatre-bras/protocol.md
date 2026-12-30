# Quatre Bras observation plan

30 December 2026 · Set before collecting the six full chronologies.
Both cases are marked ready. Neither has a recorded independent judgment.
We have read the [original measurements](../../../22-cavalry.md) and seen
some five-minute regression summaries. This is an exploratory follow-up.

Use the clean parent revision `97d6a808879d22e4cac0ebff8e4d13a906c5a2dd`.
Keep every run in both [the 42nd](../../../../data/eras/napoleonic/scenarios/quatre-bras-1815.toml)
and [the 69th](../../../../data/eras/napoleonic/scenarios/quatre-bras-1815-69th.toml)
for seeds 1, 2 and 3. Use the ordinary rules and the 1,800-second review
limit. Let a run end early if its own rules stop it. Retain its stopping
time and cause. No new orders, terrain, odds or thresholds.

## Questions for the records

1. Which infantry units begin to form square, and which report being in
   square? Compare those times with the first recorded charge and the first
   person ridden down. A state in a leader's controller is evidence about
   that controller. It cannot tell us that every file was in place.
2. In the 69th, how far can we follow the opening word to stay in line?
   Look for the original envelope, repetitions and receipt times. Separate
   hearing a command from adopting an order and from the formation reported
   later. The scenario begins with the order already specified.
3. Which events are visible by the end of the ordinary 600-second gallery
   window? Which are first seen in the following 1,200 seconds? In
   particular, check for defenders surrendering, the subject of the
   [held-out bands](../../../../data/eras/napoleonic/cavalry.toml).
   A soldier who falls, flees or is ridden down has not necessarily surrendered.
4. Preserve the per-person records, including the leaders people remember.
   A reviewer should be able to test a different explanation using the same
   six runs. Include negative cases and distinguish missing observations
   from zero counts.

These are two different encounters. The unit sizes, geometry, cavalry and
instructions differ. Matching seed numbers do not isolate any one factor.
The scenarios themselves omit or simplify elements of the accounts, including
the initial identification of the lancers and the timing of the return to
line. Keep judgments separate from the measurements.

## Additional check after seeing the first 69th run

The first recording contains more incidents than people ridden down. The
wording of its prisoner events also raised a question about the count.
The [capture rule](../../../../crates/sim/src/kernel/capture.rs) records a
prisoner when an enemy reaches an isolated casualty. It adds a note naming
the captor. A person who [acts to surrender](../../../../crates/sim/src/kernel.rs)
generates the same event without the note. The parent replay omits those
notes and says that each person gave himself up.

For each of the same six runs, repeat the experiment with `rb run --log`.
Check the build, settings, stop, order, person and time of every prisoner
event against the original replay. Count captures of casualties separately
from personal surrenders. A prisoner can already be wounded, can die later,
or both. Check these overlaps before comparing the results with a return
that lists killed, wounded and missing. Describe the mount status of a
recorded captor at the last available sample, where present.

Also inspect the British participant with the most recorded ride-downs
in each run. Break ties by lowest roster number. Keep the times, recorded
speed and description of the person's position in the ranks. This selection
deliberately favours unusual examples. It cannot describe a typical person's
experience. These two checks were added after seeing seed 1 of the 69th.
The original six-run selection and windows remain unchanged.

**Completion note** · All six original runs and four instrumented
repeats were verified. The extra repeats for 42nd seeds 2 and 3 and
the paired rule experiment below were not completed. The plan is
preserved to distinguish intended checks from reported observations.

## Identifying repeated contacts

The first 69th run records thirteen ride-downs of roster member 384.
The original notes identify the person struck but omit the horse. A
trace of the person at tick boundaries also leaves open what happened
between two samples that both describe him as prone.

Pair the original six runs with the same runs from an instrumented build.
Require the original chronology and replay to match after accounting
for build labels, the added records and the new description of prisoner
events. Reject any change to movement, orders, reports, casualties, event
times or roster numbers. Keep the original packets separate.

For each British person ridden down, count a repeat when it follows the
previous ride-down of that person within one second, including exactly
one second. Compare the assigned rider ID in those two events. Record
the person's posture, reload flag, place in square, facing relative to the
horse and both positions used by the collision test. Examine requests and
refusals as well as tick boundaries for person 384 in the first 69th run.
The choice of person, example and one-second interval follows inspection
of that run. These are diagnostic counts.

## At the edge of the field

The first 42nd replay showed 29 British surrenders in one tick and
57 in another. At each time all those people were close to a corner of
the map. In both groups the nearest Frenchman appeared to be routed too.
The drill tests what the person sees. The nearest man in the recording
may be invisible, or a second one may have arrived.

Before reading any decision records, repeat the six runs with
`--surrender-views`. Keep all personal requests on both sides.
For the British, check the time and identity against the original events
and the location against the replay. Count the people at most one metre
from an edge and separately those within a metre of **both** adjoining
edges. Keep the location, the most recent request to move and the
current destination, if any. Record visible opponents of known side
who are not down. For each surrender under the close-order rule, identify
every one within the doctrine's four metres who does not appear to be
fleeing. How often do **all** those opponents appear to be cowering?

Repeat with only `IGNORE_COWERING_AT_SURRENDER` switched on, in the same
build. Under this rule someone visibly cowering cannot, on his own, prompt
a personal surrender in close order. The controller still has no knowledge
of another person's actual state of nerve. There is no change to the map,
the movement rule, the taking of casualties or the reference bands.

Retain the full six pairs and record early stops. Check that each pair
agrees up to the first decision affected by the switch. Compare the
counts at 600 seconds and at the end. Check both sides and look for later
surrenders by the same people, movement along the edge, and changes to
other actions and casualties. Use seeds 4, 5 and 6 of the 42nd as a
second set, chosen before examining those runs. The first set was chosen
for diagnosis. These comparisons do not qualify as independent judgments.
