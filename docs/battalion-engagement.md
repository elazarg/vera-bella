# Battalion Crossroads

[Play the watch change](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=1&t=47&play=0)
after starting `tools/watch`. This **fictional** engagement uses the 1944
pack and ordinary combat resolution. The map, units, duty arrangements and
timings are game inputs.

Two American company detachments cover a road junction. Each has a rifle
platoon and a forward post whose leader has one clip left. Two German
platoons attack from the north. A small flanking party enters from the east
at 72 seconds with orders to cover the road. It gets no information about
supply movements. The outcome depends on who holds the junction.

## Take the watch

The officers change over at 48 seconds. At **1:05** decide whether to
loan the scout to the quartermaster, then choose which accepted request
gets the first 24 rounds. The reserve squad covers the other post if its
request has also reached the book. A successful first delivery leaves
16 rounds in stores. Use **People** to follow the **Reserve escort**, then
use **Log** to compare the time the post receives the ammunition with
the time headquarters learns of the delivery.

These are simulated seconds from seed 1 with the scout available for loan.

| Choice | First delivery | First receipt | Second delivery | Second receipt |
|---|---|---:|---|---:|
| [Oldest first](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=1&t=64.9&play=0) or right | East 127.5 | 169.0 | West 272.2 | 317.7 |
| [Left](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=1&dispatch=left&t=64.9&play=0) | West 124.5 | 167.4 | East 225.5 | 338.3 |
| [Wait 25 seconds](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=1&dispatch=wait&t=64.9&play=0) | East 143.5 | 184.8 | West 247.0 | 346.5 |

Both requests arrived before the watch changed. On oldest first, fire
stopped the detail at stores. They left at 76 seconds and changed bearers
at 98.4. The scout returned with the receipt, then caught up with the
reserve at 223.4 seconds. Waiting delayed the first delivery but put the
second trip through the firefight at a different time. In this run the
west post received its ammunition sooner. All three runs ended with the
defenders holding. Other seeds can change the losses and timing.

## Keep the scout with the squad

Try [the same decision with the full reserve](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=1&scout=reserve&sel=101&t=64.9&play=0).
With oldest first, the scout reaches the west post at **118.0 seconds**
instead of 223.4. He has to hear and understand the reserve order like
the other riflemen. The carrier goes directly to the east post, still
stopping under fire. He delivers at 126.0 seconds and brings the receipt
back at 169.7. If he falls, there is no escort to recover the load.

The choice also works with [a 25-second wait](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=1&dispatch=wait&scout=reserve&t=89&play=0).
In this run the scout reaches the west post at 142.7 seconds. The west
post gets its ammunition at 276.6 seconds, 29.6 seconds later than it
did with the scout on loan.

In [seed 14](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=14&t=110&play=0),
the exchange closes at 115.2 seconds. The carrier keeps the load and
delivers it alone. In [seed 2 after waiting](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=2&dispatch=wait&sel=101&t=213&play=0),
watch the released scout go prone under fire on the way to the west post.
He resumes the move when steady and reaches the reserve at 253.5 seconds.

## Who has the load?

- The **officer** chooses among requests received and checked by signals.
  Unless the officer keeps the scout, the **quartermaster** can borrow
  that rifleman at stores for the first issue. The quartermaster cannot
  choose a different post, send the rest of the reserve or authorize
  additional stock.
- The **carrier** and **escort** need four clear seconds to collect the
  issue. Each stops independently under fire, waiting until steady and
  at least three seconds clear of nearby strikes. A halt interrupts
  packing or a handover. A casualty during packing can leave the escort
  to collect the issue alone.
- At the orchard gate, a three-second handover within 2.5 m puts the
  actual spare rounds and their weight on the escort. The unloaded
  carrier returns to stores. If the carrier falls on the way, a nearby
  escort can spend five seconds recovering the issue. The carrier's
  personal clip stays with the weapon.
- Both know when to abandon the exchange. The allowance is the leg
  distance at 1.7 m/s plus 14 seconds. If they miss each other, the
  carrier has the full run and the escort returns to stores. There is
  no search for a distant casualty.
- The forward bearer brings back either the signed receipt or the
  unused load. A lost receipt leaves the issue open. Only a returning
  escort in reach of the quartermaster can be released to the reserve.
  The scout resumes ordinary rifle duties and acts on any reserve order
  actually received. The original carrier handles any second trip alone.
  Losing that carrier rules out a second issue.

The journal combines observations from several places. A reader can see
a loss before anyone at headquarters knows about it. The [watch
rules](battalion-roles.md) still govern the officer's information.

## Authoring and records

The [scenario](../data/eras/1944/scenarios/battalion-crossroads.toml)
adds `side`, `escort` and `exchange` to `[battalion_relief]` for a live
`battle` with an `attack` outcome. Bind the defending side. Choose a
single Scout, Rifleman or Grenadier from the reserve with the carrier's
weapon, within 2.5 m of stores and outside the lead slot. Pick a reachable
exchange point away from stores. This arrangement is optional. The two
blank-fire exercises retain their existing rules.

For native runs, add `--variant relief_keep_scout` to any one priority,
or use it alone for oldest first. This option requires a configured escort.
In the browser the matching link parameter is `scout=reserve`. The
recording's `relief.keep_scout` boolean stores the requested choice.
If the incoming officer misses the decision, the original watch retains
its authority. A `scout_kept` entry records the officer and scout when
the watch actually assigns the first load, including any delay.

The eight [journal fields](battalion-roles.md#reproduce-and-inspect) stay
the same. `escort` and `escort_released` name the quartermaster and scout.
`halt` and `continue` identify the individual. `relay` and `takeover`
name the new and previous bearers, in that order. A takeover before
loading carries zero rounds. Only `loaded` and `returned` change stores.
`escort_lost` records a failed loan or loss of the scout.
An `interrupted` entry naming the carrier and escort with a positive
load means they missed the exchange. No ammunition changed hands.
On loss of a bearer, this field counts only undelivered cargo. Losing
a signed receipt records zero rounds even if the bearer has spare clips.
