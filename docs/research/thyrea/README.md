# Thyrea | First replay

[Open the private replay](https://real-bellum-thyrea.eloquentfolio8.chatgpt.site) · [Frozen choices](protocol.md) · [Run identity and totals](results.json)

The featured simulation was queue job 6090 on one core, seed 1, at revision `90b9926ba68c`. The input pack hash in the replay matches the pack check at freeze. The browser shows the entire one-second series, from 00:01 to the 04:00 cutoff. First contact opens at 00:59. This is both the first sampled pair within two metres and the timestamp of the first recorded hit. Slow replay moves the camera closer and starts at 01:31. These are viewing choices made after the run.

## Why both groups left

**This is a failed transfer example.** The "Orders" control starts at 01:06. The first commander to order a withdrawal was Sparta at 01:08. At that instant, 298 of its 300 were steady, two pinned. Argos gave the same order at 01:10 with 293 steady and one shaken among its 294 still in play. Nobody on either side was then routed. The first surrender was at 01:16.5. At 04:00, 325 of 372 still in play were steady and 47 routed. A surrender removes someone from play even though the recorded nerve field can remain frozen. The viewer therefore counts morale only within the unhurt and wounded groups.

Both commanders logged the same reason, a perceived threat on the side or behind. The [Classical settings](../../../data/eras/classical/doctrine/hoplite.toml) explicitly import the later close-order rule unchanged. In [the shared implementation](../../../crates/doctrine/src/close_order/culminate.rs) the commander's withdrawal decision is final and the assigned destination lies past the starting line. In the short mirrored field I supplied, both destinations are off the map. This accounts for the continuing movement toward opposite edges. The order times are issue times. They do not establish that everyone heard the order or why individual surrenders occurred.

Herodotus 1.82 describes a contest continuing to near annihilation. That is a narrative conflict with this sequence, with no reliable minute-by-minute target. The mirrored starts, assignment of the same task to both groups and shared rule are possible contributors. One case cannot separate those effects. Keep the original case exposed. Assess withdrawal frequency, reversibility and order timing in independent cases before changing the shared rule. Do not force one party to stay or set a historical casualty target.

### Trace check

Queue job 6094 repeated the frozen inputs at `568dbf66ca8f` with a replay-export change. The short-lived reasons coinciding with sent messages now survive export. [The audit](audit.json) reproduces from both local files with

```sh
python3 docs/research/thyrea/audit.py out/thyrea-first.json out/thyrea-diagnostic.json >out/thyrea-audit.json
diff -u docs/research/thyrea/audit.json out/thyrea-audit.json
```

The check compares the entire parsed replays after excluding only the build identifier and reason dictionary and rows. Every other field matched, including both frame streams and all messages. The repeat is a diagnostic of the same realization. It contributes no new evidence about how often this happens.

## What changed in the center

| Snapshot | Argos surrendered | Sparta surrendered | Other down or dead, both sides |
| --- | ---: | ---: | ---: |
| 01:31 | 9 | 3 | 15 |
| 01:35 | 32 | 22 | 12 |
| 01:36 | 103 | 58 | 11 |
| 01:37 | 132 | 84 | 10 |
| 04:00 | 133 | 85 | 10 |

The event log contains 218 distinct people surrendering. Of these, 162 did so during the two seconds starting at 01:35. Both groups contributed to the spike. The final raw statuses include 227 down and one dead. Of the 227, 218 had surrendered. Other down includes people unable to walk or unconscious. Five others were in the separate wounded state. These are snapshot categories, so a person can move between them. The roll-up cannot serve as a fatality count.

Surrender synchronization is a model behavior worth checking on unrelated cases. A future comparison should separate the timing of the first recorded encounter, the time distribution of surrenders and the remaining incapacitations. Record the largest two-second share for each side and whether the peaks coincide. Compare only cases with the same event coverage. Report an unknown when an account lacks the timing. A single narrative contest and one random draw cannot tell us whether this concentration generalizes. No adjustments were made in response.

## Rebuild the viewer from the saved replay

From the repository root, the original JSON and offline HTML are in the local ignored output directory. The HTML needs no server or network. To regenerate it without simulating again, run

```sh
python3 docs/research/thyrea/export.py out/thyrea-first.json out/thyrea-first.html >out/thyrea-results.json
diff -u docs/research/thyrea/results.json out/thyrea-results.json
```

The exporter checks the revision, pack, sides, rosters and sample times. It retains the original decimetre coordinates. The display splits raw status 2 using the surrender events whose step begins before the sample. A surrender timestamp equal to the snapshot belongs to the next interval. Each person is counted once per frame. The two old internal pack labels refer to the drill that supplied the templates. The viewer uses the recorded unit names to verify the mapping to Argos and Sparta.
