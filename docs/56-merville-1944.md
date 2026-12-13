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

`rb check-pack` (RB_WIP=1, staged on 9d36863): before Merville the pack **stated 15 entries with
122 numbers**; with it **17 entries with 164 numbers**; it **takes 147 entries with 3,345 numbers**
from 1944 (the same as before: doctrine 1+3, tool 1+5, unit 1+1, round 1+22, weapon 5+17, throwable
1+4, wire 0+3, mine 0+3, munition 0+10, shell_cut 0+2, role 0+22, load 0+3, load.role 0+6, physique
0+3, params 0+1, platform 0+12, field defaults 0+30). **Merville adds 2 entries and 42 numbers**:

- **Vickers Mk I** (weapons.toml): the battalion's "One MG" ([CO] A). Figures from memory of the
  commonly quoted values, D (450-500 rounds/min, the 250-round belt, ~15 kg with water); the .303 Mk
  VII cartridge stated a fifth time in the British packs (docs/51 §3 asks for cartridges as entries).
- **The British Bangalore** (engineering.toml, the pack's first): 5-ft lengths (B) and the 12-ft gap
  (B), both Ellis I p. 155 fn; four lengths a torpedo (D, §1); placing, fuse, misfire and re-priming as
  the 1944 M1A1's (D, restated: a tool is not built on another tool); its burst the M1A1's munition.

What 9 Para needed that the pack lacked, and what it took instead:

| Needed (the record) | Source | In the pack? | Stated as |
|---|---|---|---|
| a parachute battalion's parties as they were that night, not the establishment | [CO] A: "Each Coy was about 30 strong ... One MG ... No sappers"; [PAR]: "about twelve men" a party | no (the pack's table is the airlanding platoon of 22) | the scenario's own forces, man by man (§1); no unit table: no establishment of the night exists to state |
| the Sten, rifle and Bren | [CO], [PAR] | yes (E12) | taken |
| the Vickers | [CO] "One MG" | no | stated (D) |
| the Bangalore in 5-ft lengths | [ELL] B | no (the base's US M1A1, 2 sections of 1.52 m: too short for 15 ft of wire, "bangalore short") | stated |
| the No. 36 grenade; the Gammon bomb No. 82 | [PAR] | the No. 36M yes; the Gammon no | grenades only (the Gammon, a plastic-explosive bag charge, has no model: docs/20 §11 "charges by the formula") |
| men doing engineers' work | [CO] | the `Engineer` role and the base's `probe` | role `Engineer` on the path and Bangalore men (docs/20 §13) |
| German 716 ID garrison: MG 42 (type not stated), Kar 98k, MP 40 | [CO], [BDE] | yes (1944) | taken; quality `green` (D) |

## 4. What the files could not say (findings for the owners of the mechanisms)

What is new at Merville, each with what the files say today and what they cannot:

- **Paths made by creeping, not probing** (X2, engineering): §5.2. The files say a probed footpath at
  the manual's rate; they cannot say a crawl that feels for trip wires and finds pressure mines only by
  chance, nor a lane that is walked and heel-marked rather than cleared. The Merville record is the
  first held-out number for it; no rate source was reached.
- **Trip-wire mines** (X2): a mine type with `trigger_w_m` the wire's length is data (the 1944 pack's
  own comment: "a tripwire raises it to its length"), but no act finds a wire by hand, and the record
  gives no count of wired mines: not stated; all mines are pressure S-mines.
- **A lane in the start state** (X2 / K5): sub-slice B begins with the paths made. There is no key for
  a lane known at t = 0; the paths are ground left unmined between known strips (§1). It works only
  while men keep to their belief; a man who strays steps into a strip he believes mined only if
  something drives him there.
- **A party's tool passed on** (X2): §5.3, the lane dies with its prodder.
- **Engineer work under the fidelity switch** (fidelity, docs/08; R-stream): §5.3.
- **Casemates with steel doors** (K5): `[[map.building]]` (in HEAD since 3716a44) gives the four
  casemates as closed outlines with 2 m walls, a concrete roof and two doors. The format has no
  concrete wall material (`stone` is the nearest), and a door is an opening, always open: no closed,
  barred or blown steel door, no embrasure as distinct from a door.
- **The guns as objects to disable** (no owner yet; armour/guns): no act disables a gun (a Gammon bomb
  or a charge in the breech), and the battery's guns are not on the map. The dossier keeps the guns'
  later firing out of the bands.
- **The diversion at the gate** (K5 / I6): the north gate is a 4 m gap in the north wire, open; a gate
  that must be forced is not sayable. Its order at the plan's time (1,800 s) is a timetable, not the
  record's "at the same time" as the gaps (no order waits on another unit's event).
- **The glider that did not land** (O2 / K5): no aircraft, no overflight as a stimulus that alerts the
  garrison, no glider that lands at a time and place: not represented. The garrison is at its posts
  and alert from t = 0, which is what the record has at 04:00 ([CO]: the MGs opened as the battalion
  formed up), unlike Bénouville.
- **Craters** (K5): ~400, up to 60 ft across, slowing the going and giving cover: no crater field.
- **The cattle fence** (K5): no fence material (docs/11 §6); not drawn (cut at t = 0 in A).
- **Flares, the bugle, German shelling on fixed lines**: scripted flares and fire exist but no source
  gives times or places inside the slice; not used.
- **Measures** (T): no gap event and no gap count; bands 5-8 and 14 stay comments (validation.toml
  says what each needs); this document reads them from the replay.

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

At 9d36863 (staged). Two columns: **A** the frozen file of af9684f (the first 8 seeds ran on it: the
fix below did not reach the staged copy, `tools/stage-pack --out` refusing an existing directory;
b1049fd's message names 3e4ae83 for them wrongly), **B** the fixed file of 3e4ae83 (8 seeds, jobs 7250-
7258; the staged copy's bénouville file taken from 9d36863, the checkout's needing O3's `readiness`
key, which 9d36863 cannot read). Cost: **about
6 CPU-minutes a run of 3,600 s here** (9.7 simulated s a wall s for 237 men; 60 s cost 6 s); on the
remote pool the 8-seed validate took 176 s of wall on 5 cpus.

### 6.1 One seed, traced (seed 1, the frozen file, 3,600 s)

- **The breach goes at once.** The breaching parties, briefed on the paths and starting at their
  mouths, go up them under fire and place their torpedoes at 46-49 s; the gaps open at 101-104 s
  (both places). The record: 15-30 min after the O group. Nothing in the files holds a breaching
  party for the orders to be passed and the companies formed up (the O group itself at 04:00, then
  the move from the lay-up), nor for the plan's signal (the Bangalores to be blown when the gliders
  landed, [OO] Appx B; the CO "decided to advance immediately" when they did not).
- **The flank MGs are not dealt with first.** At the first gap all six gunners outside the wire are
  able and none routed: the diversion has hit MG right 1 from 25 s and the right-hand teams give
  themselves up at 145-230 s, after the gaps; the Vickers and the snipers do not stop the left-hand
  teams (the record: "silence the MGs on the left flank - it did").
- **The assault goes by fire and movement**, half bounding while half covers ("fire and movement: my
  half rushes / covering the other half": 38 % of the assault parties' time in the first 30 min), 200-
  300 m inside the wire to the casemates, against the 48 men in the trenches by the quarters, the four
  inner MGs and the gun crews firing from the casemates' doors. By 1,200 s about 15 of 48 are down;
  by 3,600 s ~40; 0-2 British are able inside the wire at the end. The gun crews are hardly touched
  (Gun crew 3 and 4: 12 of 12 able). The record: "As soon as the gaps were blown the Assault Party
  went in for the guns", a rush in the dark, the casemates reached, "some thirty to forty Bosches came
  out of the casemates and surrendered" ([PAR]).
- **Germans in their own minefield.** A man of MG left 2, falling back, walks into the south strip at
  211 s and is killed by an S-mine; most "mine casualties" of B are German (below).
- **One fault of the file**, fixed before the 8 seeds (3e4ae83): the recce and taping men at the
  paths' heads were placed 1.5 m beside the paths, inside strips they believed mined, and froze and
  probed from t = 0. Now on the paths' axes.

### 6.2 Eight seeds (A: job 7098 and replays 7129-7136; B: job 7250 and replays 7251-7258; the
replays read by `~/.cache/rb-agents/E16/parse_b.py`)

| # | Band | Range | Grade | A: frozen file (8 seeds) | B: fixed file (8 seeds) | |
|---|---|---|---|---|---|---|
| 4 | battery overrun by 05:00 (`attacker_wins`) | 0.6-1.0 | A | 0.00 | 0.00 | MISS |
| 5 | s from the O group to both gaps (replay) | 600-2,400 | A | 101-104 in the 6 runs with two gap places; the first gap 99.5-102.5 in all 8 | 101.5-104 in 5 runs; first 99.5-102.5 | MISS |
| 6 | gaps opened, mean a run (replay: distinct gap places) | 1.5-2.0 | A | 1.62 (2,1,1,1,2,2,2,2) | 1.62 (2,2,1,1,2,2,2,1) | ok |
| 7 | Bangalore sections fired a gap (replay) | 3-10 | A/B | 4-8 (6 median) | 4-8 (6) | ok, **by construction** (four lengths a torpedo, §1) |
| 8 | s from the first gap to success (replay) | 600-2,400 | A | no success | no success | MISS |
| 9 | British incapacitated (`side_count`) | 30-75 | A | 61.4 | 60.0 | ok |
| 10 | the same, share (`side_count`, share) | 0.2-0.5 | A | 0.57 of the 107 on the map (0.41 of 150) | 0.56 (0.40 of 150) | MISS |
| 11 | British hit by mines (`mine_casualties`) | 1-10 | C | 3.25 by the metric, **but 0.25 British** (replay: mines fired by side; the rest Germans falling back through their own field) | 3.50, **0.38 British** | MISS (a false pass of the metric) |
| 12 | Germans surrendering (`prisoners_taken`) | 15-45 | A/B | 7.1 (2-16) | 8.3 | MISS |
| 13 | German killed, wounded or captured, share (`side_count` kwc) | 0.5-1.0 | D | 0.29 | 0.34 | MISS |
| 14 | flank MGs (of 6) quiet before the gaps (replay: no able, unbroken gunner or assistant) | 3-6 | A | 0 in every run | 0.25 (1, 1 in two runs) | MISS |

The fix of the file moves nothing beyond the noise.

**3 of 11 met** (one by construction). Each miss, its cause from the traces, and the general
mechanism it points at:

- *Gaps in 100 s, not 15-30 min; the flank MGs not dealt with first* (#5, #14): the breach runs ahead
  of everything the record put before it. **Time for orders and a plan's hold** (I6, command: an O
  group's orders take minutes to give and pass on, and a party told "blow when the gliders land / on
  my signal" waits for the signal; K5, the format: an order that waits on another unit's event, "when
  the left flank MGs are silent", not only on a time). With them the flank MGs would have time to be
  dealt with; whether the Vickers and seven men can silence three MG teams each at night is U2's
  (suppression) and O2's (night sight) question, and is then testable.
- *No overrun, no success time, few prisoners, garrison losses 0.29* (#4, #8, #12, #13): the assault
  parties cross 200-300 m inside the wire by fire and movement against a garrison that fights from
  every post and never gives in as a body; they are shot down before the casemates. **The assault on
  a position at night** (I6: "a rush in the dark" against a garrison of "low category" troops; a
  briefed assault group going straight for its objective rather than bounding), **group surrender**
  (I6/N: men in a closed work, the attackers at the door, give themselves up together: Parry's 30-40
  "came out of the casemates and surrendered"), and the same **alert garrison** finding as Bénouville,
  here milder: the record has this garrison awake and firing from 04:00.
- *British loss share 0.57* (#10): the count (61.4) is in band; the share is of the 107 fielded, not
  the 150 (0.41 of 150): the band and the scenario's strength differ by construction (§1).
- *Mines* (#11): no British man strays off a path into a strip (0.25 a run); the Germans do (2.9 a run).
  The paths hold the British only because a man keeps to his belief; what made men stray at Merville
  (the dark, the craters, the rush, fire) does not push a man across a mark he believes in. **A man
  who believes ground mined may still cross it when driven** (X2 / I6: a rush or a rout across a
  believed mark), and **a side's own minefield as its own men know it** (X2: the field is the Germans'
  (`side = "german"`: "his men know it"), yet the MG teams falling back go through it: a man falling
  back or routed seems not to route round a mark he knows; seed 1: MG left 2's ammunition man at
  211 s).
  The metric needs a `side` (T).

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

Sub-slice B (8 seeds each, 9d36863, remote pool; files and bands in the scratch only):

| Variant | Overrun | British incap. | Prisoners | German kwc share | British by mines (metric, both sides) |
|---|---|---|---|---|---|
| as run (paths 1.2 m, breach at once): the fixed file, B of §6.2 (frozen file: 61.4, 7.1, 0.29, 3.25) | 0.00 | 60.0 | 8.3 | 0.34 | 3.50 |
| paths 3 m wide (not sourced: a test of the representation) | 0.00 | 58.5 | 13.5 | 0.49 | 2.25 |
| the breaching and assault parties held to the plan's time (1,800 s, the gliders' landing, [OO] Appx B) | 0.00 | 58.1 | 5.4 | 0.21 | 1.12 |
| the 48 men of the quarters (the largest authored choice, D) in the casemates instead of in trenches | 0.00 | 45.0 (share 0.42: in band) | 10.6 | 0.47 | 4.00 |

- **Wider paths** roughly double the prisoners and the garrison's losses: with 1.2 m between two
  believed marks, men in file drift a few centimetres into a strip, believe themselves on mined
  ground, freeze and probe out (5 % of the assault parties' time in seed 1): the representation of
  §1 costs the assault some of its weight. A lane in the start state (§4) would be read with the
  lanes' own tolerance (0.25 m outside still counts as in it, docs/20 §4) and avoid this.
- **Holding to the plan's time** does not help: 30 minutes lying at the lay-up and the path mouths
  under the flank MGs cost as many men as the assault, and the Vickers, snipers and diversion do not
  silence the six MG teams in that time either. So the speed of the breach is not what loses the
  assault: the fight inside the wire is (§6.2).
- **The garrison in its shelters** (the 48 of the quarters put in the casemates with the gun crews):
  British losses fall to 45 (the share band met), German losses rise to 0.47, prisoners to 10.6, but
  the battery is still never overrun. The authored split moves the loss bands by about a quarter; it
  does not decide the outcome, which the assault and surrender rules do (§6.2).

## 8. The claims table (docs/18 §4)

What sets the scene (the claims that test it are the bands, held out, in validation.toml). Status:
attested (A), inferred (I), authored (Au).

| Claim | Source | Status | Competing reading | Sets in the simulation |
|---|---|---|---|---|
| Minefield ~100 yd deep, inner wire Dannert 15 ft x 5 ft | [CO] (A); [OO] Appx A; [ELL] p. 154 | A | 90-170 yd; "approx 10 ft wide" ([OO]) | the field 91 m, the belts 4.57 m |
| Mine density from two air-photo patterns | [OO] Appx A (A as intelligence) | I | patterns seen NE and in a bombed field E, not on the approach | 5.0 a metre of front |
| No detector, no tape, no sappers | [CO] | A | none | the `probe` only; no tape |
| Recce 3 + half the taping party | [OO] para 17; [CO] | A | taping party 4 or 5 | 3 + 4 men |
| Three gaps planned, lanes to each | [OO] Appx A; [SMI] (D) | A / D | 2 used, 4 made ([PA] C) | three paths |
| Garrison ~130, 6 + 4 MGs, flak | [PA] C; [CO] A; [SMI] D | A / C / D | 120-200 | 130, 10 MG teams, flak post |
| British ~150, parties as listed | [CO]; [PAR] | A | — | 107 on the map |
| 20 Bangalore lengths, 5 ft, 12 ft gap | [CO]; [ELL] fn | A / B | — | two torpedoes of four lengths a party |
| 10/10 cloud at 1,000 ft, full moon | [BATB] p. 84; docs/43 §14.3 | B | the cloud's thickness | light 0.076 |
| Casemates: 2 m concrete, steel door front, wooden rear | [OO] Appx A | A (intelligence) | — | stone buildings, two doors |
| The paths' places and the gates' | [SMI] D; [OO] 23(c) | Au | — | the south face's east end; the north gate |

## 9. What remains, in order

1. The creeping path (§5.2, X2): a second engineer act for a path felt and walked, with a source for
   its rate; then sub-slice A again.
2. The rules handed on (§4, §6.2): orders' time and a hold on another unit's event (I6, K5), the
   assault in the dark and group surrender (I6), a man driven across a believed mark and a side kept
   off its own field (X2), night sight of still prone men (O2), engineer work under the fidelity
   switch (LOD owner). Measure both sub-slices again when each is on. O3's `readiness` (docs/37
   §10, 522561b, off in every pack) landed after these runs: Merville's garrison is at its posts in
   the record from 04:00 (B), and the flak post of A is a post: neither file would state another
   state, so readiness should not move these results (to check when it is on).
3. Measures (T): a gap event and a gap count; `mine_casualties` by side; the five commented bands.
4. A lane in the start state (K5/X2), to replace the gaps between strips.
5. The garrison's split (48 at the quarters, D) is the largest authored choice in B; a German record
   of 1./AR 1716 would fix it.
6. Both scenarios stay `status = "wip"`: the paths are not made in the slice and the battery is never
   overrun. For the viewer: the pack draws from `look.toml` (E13's British and German looks; stone
   walls now pale grey for the casemates); a replay of B, seed 1 (fixed file), was written and the
   viewer built its scene (237 persons, in 60-61 s) twice, but the headless screenshot timed out
   both times under the machine's load (as E13's did): not looked at. Each scenario's `look_for`
   says what to watch.
