# Vera Bella after Montcornet

30 December 2026 · Parent revision `97d6a808879d` · [Previous assessment](64-project-review.md) · [Offline guide](research/guide/README.md) · [Independent judgments](research/judgment/README.md)

**Keep new gameplay on hold.** The clearest problem in these runs is
at Quatre Bras. In one run of the 42nd Highlanders, 86 men surrendered
at two map corners. The battalion never met the simulation’s definition
of breaking. Two other studies show how the state of a crew can explain
a tank loss, and how a movement change that looked convincing on four
seeds fared poorly on the next four.

## What needs review first

### 1. A tank can be lost while its hull remains intact

Across [28 Montcornet runs](research/montcornet/README.md), all 53 French
tank losses occurred in the second company. The first reason recorded
was no able crew aboard for 48 tanks, fire for four and destruction for
one. The 75 perforating rounds struck 51 tanks. Two other tanks were
lost without a perforation.

**Inspect seed 3 at 21:02.1.** The commander is dead. The driver is still
in his seat but can no longer walk. The tank is already counted as lost.
The driver gets out 16.4 seconds later. The new knockout record preserves
the two seats at the decision, even when the viewer has moved on.

The mean French loss was 1.25 tanks in seeds 1–4 and 2.00 in seeds 5–28.
The reference starts at three. The historical account spans more than
the simulated 40 minutes. Before changing the model, try to locate each
reported loss by company, place and time. Distinguish a temporary abandonment
from an irrecoverable loss. The [source dossier](67-montcornet-1940.md)
describes what remains uncertain.

### 2. An unreachable shelter explains some repeated trips

In [eight paired runs at La Fière](research/judgment/positions/README.md),
person 62 chose a destination inside a closed building 39 times. A local
test for enclosing walls eliminated those choices. Travel after minute five
fell from 570 to 257 metres over the original four seeds. In the next four
it **rose from 23 to 304 metres**. The same order was active throughout
each measurement window.

**Inspect seed 15 with the check enabled.** The squad leader travelled
181 metres and ended 15 centimetres from the starting position. The next
question is when a leader under fire should remain in a new position and
when to return to the assigned post. The experimental switch
`AVOID_SEALED_COVER` remains off. The maps and historical reference values
are unchanged.

A second concern in [the earlier review](research/judgment/succession/README.md)
was a driver who placed his commander nearly 199 metres away. The mark really
was stale. Every one-minute observation from minute five through minute
thirty in default seed 12 placed them in the same tank. The command decision
uses the vehicle's seats.

### 3. The edges of the map affect the fate of fugitives

**Inspect the [42nd Highlanders](research/judgment/quatre-bras/README.md),
seed 1, at 10:59 and 11:54.5.** Twenty-nine men gave themselves up
together in the southwest corner of the map. Fifty-seven did so in the
southeast. Twelve seconds before each event every member of the group
was already within one metre of both adjoining edges. Of those 86 men,
71 had no recorded wound.

This is an extreme run. The tracks put 104 of the 140 personal
surrenders within a metre of a map edge. Among the other five recordings
of the two encounters, the same count is two of 349. In the extreme run,
the highest one-second count of British participants routed or taken
prisoner was 167 of 593. The [break test](../crates/sim/src/linefight.rs)
requires half the strength. A result below that threshold leaves the
question of individual behaviour open.

**Then inspect the 69th Foot, seed 1, at 8:20.5.** The soldier numbered
384 starts the tick prone, asks to stand, and gets knocked down by the
same horse as a tenth of a second earlier. He is still reloading. The
clock for that job has not changed. His posture at the start of the next
tick is prone again. Both the repeated impacts and the rule allowing an
immediate return to the ranks warrant review. In the three 69th runs,
1,132 ride-downs involved 367 people counted separately in each run.
In 494 instances the same person had been ridden down in the previous
second, including 284 by the same horse.

### 4. It was hard to tell what the measurements covered

The [panel](../tools/panel) can now take `rb validate --stats` output and
show the contribution of each seed. It keeps the run groups separate, labels
shortened windows and distinguishes absent observations from observed zeroes.
For the second Montcornet group, a range exists in 17 of 24 runs. The pooled
median uses all 69 perforating rounds in those runs. Seven missing ranges
never enter the calculation as zero.

The old replay format stopped listing hit geometry after 200 impacts per
vehicle. This left 3,401 of 12,379 French R35 strikes outside the detailed
lists. The [new records](../render/SCHEMA.md) preserve a smaller entry for
each additional hit and a separate snapshot at the first knockout. An impact
after loss still contributes to the range measurement. The viewer keeps it
out of the earlier knockout account.

## What the catalogue supports

| Scope in this checkout | Count |
|---|---:|
| Scenarios on disk | 124 in 21 packs |
| Ready / work in progress | 66 / 58 |
| Ready scenarios in the history or battle sections | 21 |
| Scenario measurements | 248 in 50 scenarios |
| Measurements marked held out / fitted | 136 / 112 |
| Historical cases with a held-out measurement | 24 |
| Of those, ready / work in progress | 7 / 17 |

The [review record](research/judgment/README.md) covers seven historical
cases, including work in progress. Those seven differ from the seven ready
cases. Five ready cases and two in progress have opinions on record.
Across the nine rounds with written opinions, 28 packets have 56 opinions.
None of those opinions refers to the parent revision of this assessment.
Repeated reviews of the same case do not add cases to the total.

The development history calls some measurements held out even when
another member of the same family was used for fitting. The label alone
does not establish independence. The [two new packets](research/judgment/quatre-bras/reviews.json) cover
the other two ready cases. Both await opinions. Fifteen historical cases
marked as work in progress still lack a packet. The new studies contribute
observations. The count of independent judgments has not increased.

To inspect the inventory, run `tools/battle-review list`,
`tools/battle-review coverage` and
`python3 -B tools/panel audit --rev HEAD --strict-families`. The audit reads the
scenario bands from the named revision and reports which family register
it used. The [older catalogue study](research/review/README.md) preserves
its own 120-scenario inventory and results.

## How to inspect the evidence

```sh
python3 -B docs/research/guide/build.py --out out/guide
```

Open `out/guide/index.html`. The opening diagram uses the same two sets of
Brécourt position keys as the WebGL viewer. Move to 1:56 and inspect both
paths. The second rifleman died then. Reading the distance alone could
suggest he chose to wait. The measurements are limited by the sampling rate.
Use [the tick observer](research/judgment/positions/README.md#repeat-the-paired-runs)
when sub-second movements matter.

A fresh checkout includes the 33-recording library. The gallery combines
multiple seeds under a scenario and separates training variants. Five complete
Montcornet recordings link back to the measurements. The [guide instructions](research/guide/README.md)
cover adding the other 23, four Quatre Bras recordings, the review
register and the Day Office. The diagrams and tables
can be read without WebGL.

## What changed in the engine

* [Foot routes](../crates/core/src/nav.rs) allocate edge costs only for
  expanded corners. The search starts near the direct route and expands its
  bounds when a detour could help. A bounded reverse search can establish
  that a destination lies in an isolated pocket. Inconclusive cases continue
  through the normal search. [Vehicle routes](../crates/sim/src/kernel/platform_route.rs)
  skip stale queue entries and legs that cannot improve the cost.
* [Imported land cover](../crates/sim/src/scenario_data.rs) skips vegetation
  formulas outside conservative bounds. The formulas still run in authored
  order wherever they can affect a cell.
* [Perception](../crates/senses/src/rows.rs) stores active visual tracks
  and friend cues separately from the larger table of potential pairs.
  [Large local replays](../render/js/tracks.js) expand person positions in
  windows, keeping the keys on either side needed for interpolation.
  The original JSON and the scene still consume memory.

### What was verified

The [state comparisons](research/runtime/states.csv) cover all 124
scenarios for **one simulated second** at seed 1, plus 22 longer
comparisons. These include four full 40-minute Montcornet runs.
The parent and revised builds agreed on the state fingerprint, outcome,
rounded duration and event count in every completed comparison. The
longer catalogue sweep was stopped. These checks do not validate every
internal field or establish historical accuracy. Four detailed Quatre
Bras inspections completed alongside the six original runs. There is
no completed comparison for the proposed change to the surrender rule.

### What it cost to run

I timed the parent and an earlier revised release build on one logical CPU of a
Core Ultra 7 155U, alternating their order across three pairs. The
[measurements and commands](research/runtime/README.md) include startup.
Each row shows the median wall time and peak resident memory. The first
case stresses routing in a town. The second has 1,608 people in close
contact.

| Seed 1 opening | Parent time | Revised time | Parent memory | Revised memory |
|---|---:|---:|---:|---:|
| Montcornet, 120 simulated seconds | 55.85 s | 3.27 s | 756 MiB | 70 MiB |
| La Haye Sainte, 60 simulated seconds | 40.14 s | 40.37 s | 908 MiB | 766 MiB |

Montcornet ran about 17 times faster in this short test. Within the
simulation, movement fell from 50.03 to 1.41 seconds. Perception took
about 0.16 seconds in both builds. At La Haye Sainte it took about
28 seconds. Memory use fell in both cases. The La Haye Sainte timings
overlap, so I would make no speed claim for it. Earlier runs with other
simulations active varied widely. None of these figures is a projection
for a whole battle or a multi-worker batch.
