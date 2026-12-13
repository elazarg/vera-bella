# 56. The Merville Battery, 6 June 1944: paths by hand, a Bangalore breach and the assault, held out

Status: WIP, 2026-12-13 (expansion run, agent E16; docs/27). A data-first encounter and a held-out
test of rules built on other battles, chiefly X2's engineers' rates (docs/20 §10-§14). No Rust changed.
Dossier: docs/43 §14 (B5's sub-agent "breach": sources, ground, forces, sequence, quantities,
disputes, with quotations and grades); this file does not repeat it.

Pack `1944-british` (`data/eras/1944-british/`, on `base = "1944"`; E12/E13's, docs/51), scenarios
`merville-paths` (sub-slice A, 01:00-04:00) and `merville-battery-breach` (sub-slice B, 04:00-05:00),
both `status = "wip"`. Not registered: run with a staged copy (`tools/stage-pack`, docs/08 §0):

```
S=$(tools/stage-pack data/eras/1944-british --rev REV)
RB_WIP=1 tools/rbq run -q --rev REV -- validate --pack $S --only merville-paths --runs 8
RB_WIP=1 tools/rbq run -q --rev REV -- validate --pack $S --only merville-battery-breach --runs 8
python3 tools/gen/1944-merville/gen.py            # both files written again
python3 tools/gen/1944-merville/gen.py --no-garrison   # sub-slice A without the flak post (to scratch)
```

## 1. The claim record (docs/18 §7)

Frozen before the first run of each sub-slice (the commits of the bands say no run was made): the
pack additions, the scenario files as generated, the bands in `validation.toml`. The disputed things
(docs/43 §14.7) and the choices the record leaves open, each represented once before any run:

| Dispute or open choice | Represented as | Why |
|---|---|---|
| Assault time 04:15 ([WD]) or 04:30 (plan, [PA]) | not set: the Bangalores go when the breaching parties reach the wire from t = 0 (04:00, the O group) | the time is held out (bands 5, 8); the plan's glider time is used only for the diversion's second order (1,800 s) |
| The gliders: 50-750 yd away; none landed inside | not represented | no aircraft and no landing in the format; the record agrees none landed in the battery |
| Paths: 2 used, 3 planned, 4 made; cleared or only walked | A: three paths, one per gap Smith chose: the recce party makes one (to the track gap), the half taping party two (to the other two gaps), each with one prodder; B: the three paths as unmined ground 1.2 m wide between known strips | [OO] Appx A: the taping party "to clear lanes 4 ft wide through the minefields to each intended gap" (A, the plan), three gaps planned; the number is a held-out band (A #3), so the plan, not the outcome, sets it |
| How the paths were made: crawling and feeling for wires | the pack's `probe` (a bayonet: 0.9 m lane, 5 m² a man-hour of the party, B; night 0.67, C), the other men of the party its rate | docs/20 §13: the nearest act the files have; "creeping" is not distinct from probing |
| When the half taping party joined the recce party | at the fence at t = 0 with it | not timed; the favourable case for the path time (any later start only lengthens it) |
| t = 0 of sub-slice A (the fence cut, not timed) | 01:00 | the dossier's slice; the drop 00:20, the bombing 00:30, the walk of ~2,400 yd |
| Minefield depth 90-170 yd | 100 yd (91 m) on the south face, 90 yd on the east | [CO] "average depth of 100 yds" (A, the attacking unit's report); [OO] "90 yds on the EAST side" |
| Mine pattern and type | 5.0 S-mine 35 a metre of front, spread through the 91 m (0.055 a m²) | the two patterns of [OO] Appx A (7 rows at ~6 ft, 4 rows at 11 ft) laid one behind the other; their places in the depth unknown; no type named in the record (D) |
| German strength 120-200; weapons | 130 ([PA] C): 6 MG teams outside the wire (3 a flank), 4 inside ([CO] A, places D), the flak post (4), four gun crews of 12 in the casemates, 48 at the quarters (D) | the dossier's single figure; [CO]'s MG count |
| The guns 75/100/150 mm; disabled or not | not represented | no act disables a gun; outside the bands |
| British strength ~150 | 107 on the map (the parties the record names, §3) | the rest have no task the record gives in the slice; per-man shares are of 107 |
| Lengths a gap (held out, band 7) | each breaching party carries two torpedoes of four 5-ft lengths (16 of the 20) | the fewest lengths that cross 15 ft of wire with a margin; Appx B (the drill) is cut short in the transcription; a choice of the builder, D |

## 2. The ground

Authored from the dossier's points (OSM, docs/43 §14.3) and the obstacle dimensions of [OO] Appx A
and [CO]. Frame `[0, 0]` at 49.263903 N, 0.201695 W, 900 x 800 m. No elevation and no land cover were
fetched: the battery stands on flat farmland ~15-20 m above the sea; the SRTM surface would add modern
trees and the museum's buildings as relief, and what mattered in 1944 (the ~400 bomb craters of
19-20 May, "the largest being approx 60 ft in diameter", the 1944 hedges and the battery's huts) is
in no modern data set. What real ground cannot give here: the craters (Parry: "Progress was slow on
account of the cratered condition of the ground"), which the format cannot say either (§4).

- **The inner wire**: Dannert concertina 15 ft (4.57 m) thick and 5 ft high ([CO] A) round an
  axis-aligned enclosure 500 x 160 m centred on the battery's OSM relation (from [OO]'s outer fence
  725 x 515 yd less the minefield's 90 yd east and ~170 yd north and south; the trace D).
- **The casemates**: the four OSM positions; outlines 18 x 14 m facing north-west (D), walls 2 m
  ("approx 2 metres (6 ft 6 ins) thick", [OO] Appx A, A) drawn as stone with a concrete roof, a door
  front and rear ("A steel door may be provided to close the front and a wooden door the rear").
- **The minefield** (§1). The cattle fence is not drawn (cut at t = 0 in A; the format has no fence).
- **The gaps' places**: Smith's three, 70 yd apart on the south face near its east end, the firm base
  to the south-east ([SMI] D; the face D).
- **Light**: `sun` at 49.2695 N, 0.1975 W; full moonlight under 10/10 cloud at 1,000 ft ([BATB] p. 84):
  ~0.02 lux, light level 0.076 (D; between `moon` and `dark_night`); in B rising to 0.11 from 04:20
  (nautical twilight) to 05:00 (D).

## 3. The pack: what it states and what it takes

(filled in from `rb check-pack` below)

## 4. What the files could not say (findings for the owners of the mechanisms)

(below)

## 5. Sub-slice A: the first result (held out)

All runs at 9d36863 with that commit's 1944 staged beside the pack (`tools/stage-pack`); the frozen
file of af9684f. Cost: **about 20 wall-seconds a run of 10,800 s** (573 simulated s a wall s, 9 men);
the 8-seed validate took under 3 minutes.

### 5.1 Eight seeds, the frozen file (job of 2026-12-13 18:14, `validate --only merville-paths --runs 8`)

| Band | Range | Grade | Model (8 seeds) | |
|---|---|---|---|---|
| s from the fence to the first path at the inner wire (`first_lane_s`) | 1,800-10,800 | C | no path in any run by 10,800 s (the metric reads 0) | MISS |
| recce + taping men hit (`side_count`, incapacitated) | 0-1 | A | 0.00 | ok |
| paths made to the inner wire (`lanes_cleared`) | 2-4 | A | 0.00 | MISS |

**1 of 3 met**, and the one met is met because nothing happens: in three hours the three prodders get
23-37 m into the 91 m field (seed 1: the recce party's prodder at y 471 of 538 at 8,265 s), the flak
post 27 m inside the wire never sees them (the nearest is still ~100 m from it), and nobody steps on a
mine (6 found and lifted in seed 1, none missed).

### 5.2 The model's own time (seed 1, run on to 50,000 s, `--no-lod`)

| Path | Party (men counted in the rate) | Model, s | The rate's arithmetic | Record |
|---|---|---|---|---|
| 1 (the track) | recce: 3 | 30,410 (8.4 h) | 0.9 m x 91 m / (3 x 5 m²/man-h x 0.67) = 8.2 h | all paths by ~03:45, at most ~3 h from the fence ([CO], [WD]: C) |
| 3 | taping pair: 2 | 43,642 (12.1 h) | 12.2 h | |
| 2 | taping pair: 2 | 43,712 (12.1 h) | 12.2 h | |

The mechanism does what docs/20 §11 says, to within 3 %: the party rate of the manual (FM 5-34
Table 19, footpath "by probing", 5 m² a man-hour, B) times the night factor (0.67, C). Against the
record it is **3-4 times too slow** for parties of 2-3 men. Even the whole seven on one path
(counterfactual §7) would take ~3.5 h at night: just over the record's upper bound, and only for
one path where the record has two to four. So the held-out test says: **the infantry at Merville did
not make the paths at the manual's footpath-probing rate**. What they did is different in kind, and
the record says what ([CO], A): they crawled "on hands and knees", "trip wires were encountered and
neutralised as they felt their way forward with their hands", and the taping party "marked the
approach routes by digging their heels in the dust". A probed footpath of Table 19 finds and lifts
every mine in a 1 m lane; the Merville paths were felt for trip wires and walked, and how many were
"cleared of mines, as distinct from walked and marked, is unknown" (docs/43 §14.7 #3). That is
docs/20 §13's "creeping (feeling for trip wires by hand) as distinct from probing": a second act with
its own rate (a crawl at a few metres a minute, feeling ahead with the hands for wires and prongs,
finding pressure mines only by chance), not a faster probe. It is X2's area (rb-doctrine `engineer`,
the 1944 pack's tools); no source for its rate was reached (D at best: a man's crawl at night of
docs/42 is a rate of advance, not of search). Nothing was tuned.

### 5.3 What else the trace shows (seed 1, run on)

- **Night sight** (O2): at 12,008 s (04:20) the flak post's sentry, standing at a light of 0.076, sees
  the recce prodder, prone and probing, at ~90 m and fires; in the pooled counterfactual at 6,433 s the
  post sees the party at ~80 m and kills the prodder with a head shot at 80 m. The record has Smith at
  the wire "Not more than thirty yards" from the flak gun for half an hour and five minutes caught in
  the wire, unseen ([SMI] D; [CO] A: "waited for half an hour observing"). A prone, still man at 30-90 m
  under an overcast full moon is seen too far out (the same finding as Bénouville, docs/51 §7, at 60-70 m
  by plain moonlight).
- **The probe dies with its man** (X2): when the prodder falls, his party lies there; nobody takes up
  his bayonet (the tool is his; the party's other men have none) and the lane stops for good. A
  party's lane is the party's task: the next man should take it on (FM 5-31's prodders are eight).
- **Fidelity stops the work** (the fidelity switch, rb-sim LOD; owner of docs/08 fidelity): at 13,190
  s, with the flak post silenced, the three parties are "simulated as Element" and every lane stops
  (work ended at y 474-484; no progress to 50,000 s). With `--no-lod` they go on. A unit doing an
  engineer task must stay at the man level (or the element must carry the task's rate).

## 6. Sub-slice B: the first result (held out)

## 7. Counterfactual pairs

Sub-slice A (seed 1, 9d36863, `--no-lod`, files in the scratch only):

| Variant | First path, s | What it shows |
|---|---|---|
| as frozen: three paths, parties of 3, 2, 2, night | 30,410 (8.4 h) | §5.2 |
| all seven men in one party behind one prodder, night | none by 20,000: the prodder reached y 485 (38 m in) at 5,633 s (24 m an hour, the rate x 7 men) and was seen and shot by the flak post at 80 m at 6,470 s | the pooled rate would have made the path in ~3.5 h; night sight then kills it |
| the same by day (`light = "day"`) | none by 20,000 (not traced) | the rate alone would be ~2.3 h; something stopped it (not read) |
| without the flak post | not run: in the frozen 10,800 s no German sees or fires (0 rounds in 8 seeds) | the garrison does not touch sub-slice A's bands as frozen |

(A first try of the pooled variant left the taping men in their own units: they did not count in the
recce prodder's rate, ~5.5 h by day for 3 men. Engineers of another unit count only within 15 m of
the lane (docs/20 §11, `PARTY_M`); waiting in file behind the recce party they were further. A fault
of that variant file, not of the rule.)

## 8. The claims table (docs/18 §4)

## 9. What remains, in order
