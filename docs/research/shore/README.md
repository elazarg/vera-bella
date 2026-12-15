# The shore watch

15 December 2026 · [Comparison plan](protocol.md) committed as `52d52d6` · [Simulation](../../../crates/sim/src/embark/watch.rs) at `f9fc002c71ac` · [Paired results](results.json) · [All shifts](shifts.csv) · [Build the replay](#reproduce)

**The incoming officer could continue every shift from the written register.** On 26 of the 64 shifts at least one report was still travelling at relief. Even then, the officer needed only the local queue, the assignment book, received clearances and subsequent deliveries. Every boat and passenger followed the same history as in the uninterrupted control. Signatures changed.

The more interesting result came from throwing away the clearances and asking again. Only two calls changed, and neither moved a passenger's boarding time. Delaying routine reports throughout the shift had a larger effect.

## What comes from the record

The [RNLI account published in 1940](https://lifeboatmagazinearchive.rnli.org/volume/war-years/1940/the-life-boats-of-ramsgate-and-margate-at-dunkirk) describes the Ramsgate lifeboat at Malo-les-Bains overnight on 30–31 May. Officers directed people out to the boats. One passenger at a time boarded each wherry. Four wherries worked together for part of the night, eight passengers filled one, and the lifeboat took people to a ship. The [RNLI retrospective](https://rnli.org/about-us/our-history/timeline/1940-dunkirk-little-ships) also discusses the later change in conditions. These accounts belong to one source family.

This exercise stays in the four-boat phase. It keeps the [previous exercise's inputs](../../../data/support/malo-1940.toml), including 1,000 people initially waiting, six hours, one receiving berth and the repeated use of the reported calm-water maximum of 160 passengers. The timing distributions are assumptions. The accounts give no basis for inferring the particular two-team roster, three-hour change of watch, written register or transmission delays tested here. The known first-night estimate was excluded from scoring.

## Two moments to inspect

**Last crossing · seed 1.** At 05:53:51 the lifeboat departed on its fifth trip with instant reports. Its 160 passengers reached the ship at 05:59:30. With ordinary delays it left at 05:55:53. At six hours the same number of passengers had reached the lifeboat across the five loads. The last 160 were still aboard in the delayed run. Their later delivery is unobserved. Two other seeds, 27 and 60, show the same difference in closing custody.

**First changed call · seed 42.** Team 2 finished a load at 02:53:16. Its release reached the first officer at 02:53:51. At 03:00:10 boat 1 reached shore. A relief officer with the register called the team immediately. Without that clearance the new officer waited until the roll-call response at 03:00:47. In the register run this second message arrived after the next job had started. Its assignment number prevented a duplicate release. In both runs the first passenger was ready only at 03:03:07 and boarded at 03:03:19. Seed 63 had an 18-second gap and the same explanation.

The replay shows a moving 12-minute window around the solid time marker. The display combines retrospective trip histories with a separate column for the officer’s received information. The actual duty column can show a free team while the officer still has only the last assignment on record. The lifeboat row marks trips offshore. The controls cover all 64 seeds and three paired comparisons.

## Results

The [original](../wwii/README.md) row uses the existing individual-readiness, in-order condition. Each subsequent row changes one feature. Times in the first column include the waits of people still ashore at the cutoff. Boat-minutes are summed over four boats. All entries are means over the same 64 seeds.

| Condition | Minutes ashore per person | Boat-min waiting for team | Boat-min waiting at berth | Ashore | Small boats | Lifeboat | Delivered |
|---|---:|---:|---:|---:|---:|---:|---:|
| Original, no shared shore team limit | 213.69 | — | 153.58 | 191.64 | 15.98 | 129.88 | 662.5 |
| Two teams, instant reports | 214.14 | 46.55 | 151.63 | 193.23 | 17.27 | 132.00 | 657.5 |
| Two teams, delayed reports | 215.04 | 71.82 | 150.23 | 198.25 | 16.63 | 135.13 | 650.0 |
| Relief with register | 215.04 | 71.82 | 150.23 | 198.25 | 16.63 | 135.13 | 650.0 |
| Relief with recheck | 215.04 | 71.84 | 150.23 | 198.25 | 16.63 | 135.13 | 650.0 |

* Adding two shared shore teams increased time ashore in 54 pairs and reduced it in ten. Offshore delivery totals fell in two pairs.
* Delaying each release by 15–90 s increased time ashore in 63 pairs. The mean change was **53.56 seconds per initial passenger**. On seed 40 total time ashore instead fell by 87,652 person-seconds. Boats 2 and 3 swapped the third and fourth handoffs at the berth. The first four offshore departures were earlier in the delayed run. Holding timing draws fixed by boat and trip still allows reordering at shared resources.
* A full register matched the uninterrupted control on all 64 seeds. Rechecking added **55 boat-seconds in total** across the 64 comparisons with the register. All individual boarding and handoff records matched. This result depends on readiness running from beach arrival. Only two seeds put an arriving boat in the brief gap before a fresh clearance. The experiment gives little evidence about a longer interruption.

## What the simulation establishes

The medical battalion and the shore exercise now share a [rule for filing dated reports](../../../crates/sim/src/reports.rs). The shore team also numbers its assignments. A report can authorize work only for the current assignment number. The officer has no access to the roster's physical busy flags, future boarding times or the receiving vessel's schedule. A change of watch leaves active duties and messages in transit intact. The berth and offshore trips use the [same code](../../../crates/sim/src/embark.rs) as the original experiment.

The [independent audit](audit.py) reconstructs team occupancy and physical custody separately from the queue and dated reports. It checks signatures, duplicates, unfinished waits, simultaneous use, every boarding time, vessel capacity and the earliest legal return of each boat. Each load has eight consecutive passenger numbers assigned in call order. The comparison pairs random inputs by boat and trip. A change in boat ordering can therefore put the same queue position in a different boat. All times are elapsed seconds. The CSV reports four mutually exclusive locations at close.

**The shore work alone leaves battalion coverage open.** The later [medical battalion exercise](../field/README.md) tests continuity in the shared field simulation. This second setting demonstrates concurrent shore work, messages, boat crews and onward transport under a local handover. Its officers and teams are service roles in a separate event simulation. They lack the continuing hierarchy, individual staff movement and shared field environment of a historical battalion. The paired comparison tests the consequences of the chosen rules. It cannot establish that the historical evacuation followed them.

## Reproduce

Run from the repository root and open the generated `report.html` in a browser with gzip decompression support. The report works offline. The script verifies the original 256-run output against the [archived digest](../wwii/results.json) before comparing the 256 new runs.

```sh
cargo build --release --locked -p rb-harness --bin rb
src=docs/research/shore
dir=$(mktemp -d)
python3 -B "$src/report.py" --rb target/release/rb --out "$dir"
cmp "$src/results.json" "$dir/results.json"
cmp "$src/shifts.csv" "$dir/shifts.csv"
python3 -B -m unittest discover -s "$src"
echo "$dir/report.html"
```

To retain raw records, use `rb embark --out original.json` and `rb embark --watch --out watch.json` in a fresh directory. Pass that directory to `report.py --input` instead of `--rb`. The JSON separates the sampled inputs from observed events. Missing event times are null. The boarding list contains only completed boardings. The ledger uses zero-based identifiers and the replay numbers boats, teams and loads from one.
