# When is a quiet replay finished?

The last movement is a poor stopping point. At Little Round Top, two people died after that point. The same problem resurfaced in a longer Nanshan run. The revised rule waits for five quiet minutes and checks for delayed changes in health. It leaves an unresolved encounter marked `Inactive` and awards neither side a victory.

## Paired runs

We fixed the [protocol](protocol.md), terrain, scenario parameters, clocks and seed before running the three new sectors. Each pair used seed 1, identical inputs, and a 30-minute ceiling. We compared the complete decoded recordings, ignoring only the engine build label. The movement count below is the number of distinct people with at least one nonzero position delta in the last five minutes of the original recording. Positions in the replay are rounded to 0.1 m.

| New sector | People | Moving in last five minutes | Recorded events | Result on both engines |
|---|---:|---:|---:|---|
| Göritten, 1914 | 168 | 81 | 2,747 | 30:00, time limit |
| Western Nanshan, 1904 | 112 | 12 | 1,465 | 30:00, time limit |
| Barrosa hill, 1811 | 401 | 9 | 853 | 30:00, time limit |

All three recordings matched through the deadline. Barrosa is a useful test of the risk of stopping early. Only nine people changed their recorded position in the last five minutes, while the rest of the scene appeared largely still. Even one moving person can keep a run open. Whether that movement is purposeful remains a separate research question.

### Two cases that reached the quiet period

Times below are elapsed simulation time. A health event dated at a whole second appears at the next end check, one second later.

| Case | Last movement | Last event other than speech | Revised end | Original end | Time removed |
|---|---:|---:|---:|---:|---:|
| Little Round Top, 464 people | 1:03:59 | 1:07:04 | 1:12:05 | 1:20:00 | 7:55 |
| Western Nanshan, extended | 0:37:42 | 1:48:49 | 1:53:50 | 2:00:00 | 6:10 |

At [Little Round Top](../gettysburg/), the two later deaths occurred at 1:06:04 and 1:07:04. The earlier recording contained 47 additional spoken reports beyond the revised end. Each repeated the same sender, recipient and text as a previous report. All 2,325 events up to the new end matched. In the viewer, **Last change** jumps to six seconds before the final death.

We added the two-hour Nanshan run after the first three experiments, keeping the same seed and changing only the deadline. It therefore serves as a development case. The first rule stopped at 49:11, losing a death at 57:53, an incapacitation at 58:59 and a second death at 1:48:49. The revised run retained all 1,573 events. Both the original and revised long runs cost about 27 CPU seconds on this machine. Shortening simulated time does not guarantee a computational saving.

For both shortened recordings, the original run had no subsequent recorded displacement, change of facing or state other than speaking, new report content or recorded effects. The comparison checks the exported data. It cannot exclude every change in internal state or prove that a later event is impossible in another scenario.

## What the simulation checks

The rule applies after contact to eligible ground attacks and meetings. End conditions and run-on periods take priority. The engine checks exact displacement, posture, ability to act, casualty and nerve states, active care, orders, environmental effects and simulation events. Speech by itself does not restart the clock. Scenarios with scheduled interventions, timed holds, vehicles or mounted participants are excluded. The five-minute interval is a budget choice, with no claim of historical calibration.

At a possible cutoff, the engine runs the existing physiology model on a copy through the remaining time horizon, using the original clock and random streams. Any predicted change in consciousness, casualty status or death vetoes the cutoff. The live world continues normally. This check makes no prediction about future decisions, communication or outside interventions. The behavior model itself is unchanged.

## How the settings were built

Each sector uses a 1.2 km square elevation crop sampled every 30 m. The terrain files include the NASA/USGS SRTM tile names and reproduction commands. Modern surface elevations include structures and vegetation. The date and site drive solar lighting. Local clock settings, weather, ground cover, exact positions and sector boundaries are modeling assumptions. The camera choices were made after the simulations.

* **Germany and Russia, 17 August 1914.** The [US Army University Press account](https://www.armyupress.army.mil/Portals/7/combat-studies-institute/csi-books/WrathOfAchilles_EssaysOnCommandInBattle.pdf#page=33) places the encounter south of Stallupönen. The sector centers near [Göritten](https://www.rowery.olsztyn.pl/wiki/miejsca/1914/rosja/obwod_kaliningradzki/puschkino). Rolling farmland is an approximation.
* **Japan and Russia, 26 May 1904.** A [contemporary account of Nanshan](https://cgsc.contentdm.oclc.org/digital/api/collection/p4013coll7/id/302/download#page=3) describes a hill of about 350 feet. Before simulation, we compared a [general battle locator](https://battlefieldsoftheworld.com/battles/battle-of-nanshan/) with the [western locality](https://mapcarta.com/W466130113). The latter crop reaches about 106 m and better matches that description. The hill's original surface and extensive defensive works are uncertain. The full works and adjacent formations are absent.
* **Britain and France, 5 March 1811.** The British and French part of [the Battle of Barrosa](https://www.historyofwar.org/articles/battles_barrosa.html) on the hill fits the requested England–France pairing. The [study map](https://rcmcollection.com/archives/journal-of-the-royal-artillery-1951-07.pdf#page=72) and [La Loma del Puerco locality](https://www.dechiclana.com/item/la-loma-del-puerco/) informed the choice. The experiment includes two companies per side using the project's Maida formations. It omits the wider allied battle.

The two twentieth-century cases share a 1916 infantry template across both sides, including organization, equipment and behavior. The labels and colors distinguish the samples. This is the largest historical limitation. These selected encounters test whether a stopping rule changes a recording. They cannot establish the accuracy of national behavior, historical outcomes or generalization to a population of battles.

## Reproduction

The [paired results](results.json) include file hashes, pack hashes and the failed intermediate Nanshan check. [Viewer entries](entries.json) describe the four primary recordings and their camera cues. The initial engine is `af60d66`, the first stopping rule is `b6578a8` and the final revision is `ca4d173`. Builds for the recorded experiments used the corresponding file snapshots before commit, so building from a commit can change the build field and file digest.

From a clean checkout, reproduce the paired runs one at a time with the following commands. The archive pins the inherited data even on a machine with other pending edits.

```bash
export RBQ_REMOTE=none RB_WIP=1
work=$(mktemp -d)
mkdir "$work/eras"
git archive fb120af data/eras/{1916,napoleonic,1914,1904,1811} |
  tar -x -C "$work/eras" --strip-components=2
pair() {
  local name=$1 scenario=$2 limit=$3 rev
  shift 3
  for rev in af60d66 ca4d173; do
    tools/rbq run --cpus 1 --rev "$rev" -- replay "$@" --scenario "$scenario" \
      --seed 1 --limit "$limit" --hz 1 --thin 5 --no-legacy --out "$work/$name-$rev.json" || return 1
  done
  python3 docs/research/three-sectors/compare.py "$work/$name-af60d66.json" "$work/$name-ca4d173.json"
}
pair goeritten goeritten-1914 1800 --pack "$work/eras/1914"
pair nanshan nanshan-1904 1800 --pack "$work/eras/1904"
pair barrosa barrosa-1811 1800 --pack "$work/eras/1811"
pair gettysburg little-round-top-1863-real 4800 --era 1863
pair extended nanshan-1904 7200 --pack "$work/eras/1904"
```
