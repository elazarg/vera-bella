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

The officers are due to change over at 48 seconds. At **1:05** decide
whether to loan the scout to the quartermaster, then choose which accepted
request gets the first 24 rounds. The reserve squad covers the other post if its
request has also reached the book. A successful first delivery leaves
16 rounds in stores. Use **People** to follow the **Reserve escort**, then
use **Log** to compare the time the post receives the ammunition with
the time headquarters learns of the delivery.

These are simulated seconds from seed 1 with the scout available for loan.

| Choice | First delivery | First receipt | Second delivery | Second receipt |
|---|---|---:|---|---:|
| [Oldest first](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=1&t=64.9&play=0) or right | East 134.6 | 180.9 | West 233.3 | 277.9 |
| [Left](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=1&dispatch=left&t=64.9&play=0) | West 127.0 | 169.9 | East 228.2 | 298.9 |
| [Wait 25 seconds](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=1&dispatch=wait&t=64.9&play=0) | East 148.1 | 189.4 | West 241.8 | 286.2 |

Both requests arrived before the watch changed. On oldest first, fire
interrupted packing three times. The detail left at 78.5 seconds and
changed bearers at 100.9. The scout returned with the receipt, then caught
up with the reserve at 230.8 seconds. Sending the first load west brought
the second delivery forward by 5.1 seconds. The carrier took cover
repeatedly on his return, so headquarters waited 70.7 seconds for the
second receipt. The defenders held in all three runs.

## Keep the scout with the squad

Try [the same decision with the full reserve](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=1&scout=reserve&sel=101&t=64.9&play=0).
With oldest first, the scout reaches the west post at **118.0 seconds**
instead of 230.8. He has to hear and understand the reserve order like
the other riflemen. The carrier goes directly to the east post, still
stopping under fire. He delivers at 133.2 seconds and brings the receipt
back at 181.7. If he falls, there is no escort to recover the load.

The choice also works with [a 25-second wait](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=1&dispatch=wait&scout=reserve&t=89&play=0).
In this run the scout reaches the west post at 142.7 seconds. The west
post gets its ammunition at 251.0 seconds, 9.2 seconds later than it
did with the scout on loan.

## When things go wrong

In [seed 13](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=13&sel=8&t=23&play=0),
the west runner dies at 25 seconds. The log marks the request lost one
tick later. Only the east request reaches the book. West is unavailable
as a first destination and the reserve has no second request to cover.

In [seed 2](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=2&dispatch=wait&scout=reserve&sel=1&t=46&play=0),
the incoming officer goes down at 47.5 seconds, half a second before the
handover. Both requests are in the book. At 65 seconds the original duty
officer retains command and assigns the oldest request with an escort,
even though this link asks to wait and keep the scout. The log records
the missed relief, and the load leaves at 69 seconds.

In [seed 14](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=14&sel=101&t=90&play=0),
the watch changes on time. Repeated fire keeps the party at stores until
108 seconds. The escort takes the load at 130.5 and delivers it at 159.8.

## Who has the load?

In a close view, look for the tan satchel on the bearer. It appears when
stores issue the load and changes wearer at the recorded exchange. The
smaller leather wallets identify messengers. These are visual cues for
spectators. Belief hides them. The transfer is instantaneous on screen.
Follow [the carrier](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=1&sel=4&follow=4&camera=close&t=96&play=0)
or [the scout](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=1&sel=101&follow=101&camera=close&t=104&play=0)
to see both sides of the handover.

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
