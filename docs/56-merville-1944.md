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

## 6. Sub-slice B: the first result (held out)

## 7. Counterfactual pairs

## 8. The claims table (docs/18 §4)

## 9. What remains, in order
