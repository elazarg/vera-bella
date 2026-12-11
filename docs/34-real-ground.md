# 34. The existing battles on real ground (2026-12-11, stream G, agent G2)

A held-out test of the rules (docs/27 §1): each battle that meets its bands on authored ground
is put, with the same men, weapons, doctrine, quality, orders and timings, onto the real
elevation and the period land cover. If the bands still hold, the rules did not need the
invented ground; if they fail, either the description was wrong (a position, a wood, a wall:
correct it from a source and record the second result) or a rule was compensating for the old
ground (that is the finding). Nothing was tuned. The kit is docs/11 §0 (`tools/dem-crop`,
`tools/osm-crop`, `tools/site`).

Files (all new, `status = "wip"`, run with `RB_WIP=1`):

| battle | scenario | terrain | reference |
|---|---|---|---|
| Little Round Top | `data/eras/1863/scenarios/little-round-top-1863-real.toml` | `data/eras/1863/terrain/little-round-top.toml` | `little-round-top-1863` |
| Kommerscheidt | `data/eras/1944/scenarios/kommerscheidt-real.toml` | `data/eras/1944/terrain/kommerscheidt.toml` | `kommerscheidt` |
| Lanzerath ridge | `data/eras/1944/scenarios/lanzerath-real.toml` | `data/eras/1944/terrain/lanzerath.toml` | `lanzerath` |
| Brécourt | none (§4: the ground is not what is wrong) | | `brecourt` |

## 1. Method

1. **The frame.** Two located things fix one rigid map from the old scenario's coordinates to
   the ground. Where possible the elevation is *cut in the old frame* (`dem-crop --rotation-deg`
   and a centre chosen so that the old point lands on the located point), so every position,
   wall, order, named compass facing and formula of the old file keeps its coordinates and the
   `tools/site carry` step is the identity. Then the only differences between the two files are
   the ground and the land cover, which is what the test needs.
2. **The ground.** `dem-crop --fetch`, 1 arc-second. US: the AWS bucket holds USGS NED, bare
   earth. Elsewhere: SRTM, the radar surface (tree tops, roofs, hedgerow canopy in it).
3. **What the 30 m data cannot show** (ledges, boulders, hedgerow banks, houses) is kept from the
   old file as authored walls, said to be authored.
4. **Land cover.** `osm-crop` as a draft, each entry kept, changed or dropped against a named
   source; the list is below.
5. **Bands.** The old scenario's bands, copied to the new name (the sources do not change with
   the description of the ground). Same run limit.
6. **First result** with `validate --only NAME-real --runs 8` against the reference at the same
   commit, then the places where the fight differs from `rb run --log`.

## 2. Little Round Top, 2 July 1863

### 2.1 Frame and ground

- **Point 1:** the old line's angle, [246, 300] (where the colours stood and the left wing was
  refused) = the 20th Maine monument, OSM node at 39.7894518 N, 77.2361406 W (grade C: the
  monument marks the colour's place, Desjardin 1995).
- **Direction:** the old front, map south, = true bearing 196 deg: perpendicular to the line
  from the monument to the 83rd Pennsylvania's left (the line ran west-north-west from the
  monument along the spur's south face; Pfanz 1987's map, memory, D). So map +y is true bearing
  16 deg; `dem-crop --lat 39.788898 --lon -77.236177 --width-m 520 --depth-m 480 --spacing-m 10
  --rotation-deg 16`. Compass facings are map directions; no `sun` key (the original has none).
- **Check of the frame against other located points:** Big Round Top's summit (the window's
  highest point in a 1.2 km crop, 101.6 m over the minimum) lies south-west, off the map past
  its south-west corner, where the old map has the ground rising toward it; Little Round Top's
  summit (the 44th New York's castle, 39.79130 N, 77.23700 W) falls at about map [124, 476],
  the north-west corner, as the old header says ("north-west, off the map").
- **What the real ground is** (`tools/site profile`, heights over the map's minimum, 158.3 m):
  the line stands at 20-23 m on the spur's south face; 60 m in front lies a swale at 18.8 m;
  beyond it the ground rises again onto Big Round Top's lower slope, 23-25 m at 140-160 m out.
  The 47th Alabama's and the 15th's left wing's starting places ([222, 150], [254, 140]) are at
  23-24 m, level with or above the line. The 15th's right wing ([384, 236], sent at the refused
  left) starts at 7 m in the low ground east of the spur and climbs 16 m in 150 m (up to 19 %)
  to the left wing. On the old formula every Alabamian climbed ~15-18 m at 10 %.
- **Sight (ground only):** the right wing's centre sees 100 % of the ground 20-250 m out in
  +-30 deg; the left wing's angle sees 100 % to the east-south-east. Nothing in the real relief
  hides the approach; the wood (extinction 0.02 /m, unchanged) is what limits sight, as before.

### 2.2 Authored on top, and land cover

- Kept as authored (grade D, unchanged coordinates): the ledge 2 m in front of each wing (walls
  0.8 m) and the 140 boulders (walls 0.7-1.3 m). The 30 m data cannot show them.
- `osm-crop` (K1's Overpass extract, same window) gave: one wood over the whole map, a heath on
  Little Round Top's west face, six roads, seven stone walls, two streams and a fence (comments).
  - wood: **kept as the original's** open oak wood (18 m, extinction 0.02, `x >= 0`): the OSM
    wood covers the whole map but the heath, the same as 1863 (the Warren survey of 1868-73 and
    Pfanz show the south and east slopes wooded; memory, D).
  - heath on the west face: **kept as the 1862 clearing** (stumps and slash, brush 1 m, 0.04;
    Pfanz; Warren and Bachelder maps, memory, D). It is in the map's north-west corner, behind
    the 83rd Pennsylvania's place; no one fights there.
  - roads (South Confederate, Sykes, Warren, Wright Avenues, Vincent's Spur path): **dropped**,
    park roads of the 1880s-1890s.
  - stone walls OSM 762887732-34 and 921896295 on the spur: **dropped**: the breastworks the
    20th Maine and the brigade built in the night after the fight (Desjardin 1995), not there
    during it. OSM 781030565 (west, in the saddle): **dropped**, not attested for 1863.
  - stone wall OSM 781030564 east of the spur: **kept**: the wall Company B and men of the 2nd
    US Sharpshooters lay behind (Chamberlain's report; Desjardin; memory, D). Company B is left
    out of the forces as in the original, so the wall is ground only.
- Corrections to positions: **none.** Every carried position falls where the sources put the
  unit: the line on the spur's south face; the 15th's left and the 47th coming off Big Round
  Top's lower slope across the swale; the 15th's right in the low ground to the east, going for
  the refused left.

### 2.3 Claim record (frozen before the first run)

| claim | source | status | sets |
|---|---|---|---|
| The 20th Maine held | Chamberlain; Oates; Pfanz | attested | band `defender_breaks` 0-0.25 |
| 20th Maine K+W ~32 % | Desjardin; Chamberlain | attested (D) | band 0.18-0.42 |
| Alabamians K+W+C 0.25-0.35 | Oates's return; Desjardin | attested (D) | band 0.20-0.50 |
| prisoners ~0.15 | Oates's 'missing'; Chamberlain | attested (D) | band 0.05-0.30 |
| 20th Maine fired most of 60 rounds | Chamberlain | attested (D) | band 30-65 a man |
| the charge, on the colonel's decision | Chamberlain | attested | band `defender_charge_share` 0.5-1 |
| the line on the spur's south face, a swale in front | USGS NED; monument | measured (C) | the ground |
| the 15th's right climbed to the refused left | Oates; Pfanz | attested (D); 16 m in the data | the ground |

Expected differences, written before the run: the assaults of the 47th and the 15th's left come
down into the swale and up 4-5 m instead of up 15-18 m, so they close faster and less tired, and
the defenders' plunging advantage is small: the Maine K+W share should rise and the Alabamians'
fall somewhat; the 15th's right wing has the long climb the old map gave everybody, so the
refused left should hold better than the right. The charge's decision depends on cartridges and
the enemy in front, not the ground: its share should be about the same. Whether `defender_breaks`
moves is the real question: if the old slope was holding the line, it will.

## 3. Kommerscheidt, 4 November 1944

### 3.1 Frame and ground

- **Source:** MacDonald & Mathews, *Three Battles* (CMH 1952), "Action at Schmidt" (read for
  this pass at ibiblio, III-3): "situated on the lower portion of the Kommerscheidt-Schmidt
  ridge, with dense wooded draws on three sides" and "a further wooded draw curved in front of
  them to the southeast"; defences "south of the houses along the town's main east-west street";
  the houses "along the southern road toward Schmidt" unoccupied; the battalion CP "in an
  orchard just north of the town"; Fleig "in a slight draw in the open just northwest of
  Kommerscheidt near the western woods line"; the Germans "from the wooded draw on the
  southeast", with direct fire from Schmidt; the Panther duel at 200-300 yd.
- **Frame:** translation only. The old village centre [1000, 1400] on the old street (y 1400)
  = the middle of the village's east-west street, which the modern Kommerscheidter Strasse still
  follows (50.66865 N, 6.39954 E; OSM, grade C for the street, D for its 1944 extent); the old
  street is east-west and so is the real one, so no rotation. `dem-crop --lat 50.666854 --lon
  6.399536 --width-m 2000 --depth-m 2400 --spacing-m 20` (map [0, 0] = 50.65607 N, 6.38539 E).
  The old road to Schmidt (not in the old file) and the Germans' start (x 1220-1500, y 420-600)
  fall on the open plateau north-west of Schmidt, ~1 km south-south-east of the street.
- **What the real ground is** (heights over the window's minimum, 259.7 m): the street at
  147-179 m (falling west to east: 179 at x 875, 147 at x 1250); the Germans' start at 200-210 m,
  ~30 m above it; the slope between is broken by a dip ~150 m south of the hedge (163 m at
  [1078, 1114]) and a rise, and the wooded draw east of the village (x 1375-1500, down to
  ~100 m) curves south-east in front of it as MacDonald says. The Kall gorge is the low ground
  in the west (x ~125: 6-30 m, ~150 m below the street). The old formula had the slope rising
  ~10 m a kilometre toward Schmidt plus 0.01 x, a 6 m draw to the south-south-west, no gorge.
- **Sight (ground only, prone eye 0.4 m, toward bearing 160, 100-1,100 m):** the west flank
  [760, 1285] sees 44 %; the centre [1000, 1285] 46 % (76 % to 500 m, then 46-66 %, 10 % past
  900 m); the east flank [1300, 1285] 1 % (it looks into the draw). The Shermans at [790, 1446]
  2 % (behind the village's own rise); [985, 1446] 80 %; [1190, 1446] 72 % (eye 2.5 m).
- The SRTM surface: tree tops in the woods (the gorge and the draws are shallower here than on
  the ground, and rb adds the wood's 15 m on top), modern roofs at the 30 m scale.

### 3.2 Authored on top, and land cover

- Kept as authored (grade D, unchanged coordinates): the twelve house walls on the street, the
  hedge south of the houses with its five gaps, the CP orchard, `relief = "open_field"`.
- `osm-crop --only wood,scrub,heath,orchard --simplify 10 --min-area 2000` (K1's Overpass
  extract): 7 woods, 3 scrub. **All kept** as drafted (grade D): their pattern is MacDonald's
  (the Kall forest west and north-west, the wood north of the village, the wooded draw east of
  it curving south-east, open fields toward Schmidt). Not checked against the wartime 1:25,000
  sheet or air photographs, which were not to hand; a small modern wood ([965-1037, 782-857],
  OSM relation 10018838) on the Germans' way is suspect.
- **Dropped from the original:** "wood west of the village" (x < 560, y 1300-1800; the OSM wood
  there reaches x ~450) and "brush in the south-east draw" (an authored draw running
  south-south-west from the village's south-east corner, where the real ground has none).
- Modern buildings and roads: not written (Schmidt and Kommerscheidt have grown; the original
  left both out). Corrections to positions: **none** made; noted: the old street of twelve houses
  is 560 m long, the real one ~400 m (its two easternmost house walls stand past the modern
  street's end), and the east flank platoon at x ~1300-1380 sits on the lip of the draw.

### 3.3 Claim record (frozen before the first run)

| claim | source | status | sets |
|---|---|---|---|
| the village held that day | MacDonald 1952 | attested (C) | band `attacker_fails` 0.5-1 |
| >= 5 German tanks knocked out (some by air and artillery, left out) | MacDonald 1952 | attested (C) | band 1-6 of 5 |
| no US tank lost that afternoon | MacDonald 1952 | attested (C) | band 0-3 |
| the Germans came from the plateau ~30 m above the village | SRTM | measured (C-D) | the ground |
| the east flank looks into a wooded draw | SRTM; MacDonald | measured | the ground |

Expected differences: the German tanks come down a ~3 % slope with a dip and a rise in it, so the
US tanks and bazookas see them later and closer on the east and the far west, sooner in the
centre; the western Sherman (Fleig's place) sees almost nothing until they are close. The
grenadiers' crossing is broken by the dip (dead ground ~150 m out), so they arrive with fewer
losses. Expected: German tanks lost fewer (closer, flank shots rarer), the village under more
pressure; whether it still holds in half the runs is the question.

## 4. Brécourt, 6 June 1944: no real-ground version (the ground is not what is wrong)

Looked at, not built. `dem-crop --fetch --lat 49.3905 --lon -1.2255` (1.2 km, SRTM N49W002) and
`osm-crop --source osm-api` on the same window (scratch only).

- **Located:** the manor (OSM way "Manoir de Brécourt", 49.3876 N, 1.2263 W), the hamlet of Le
  Grand-Chemin 650 m north of it, the D14, and the point Wikipedia gives for the action
  (49.39006 N, 1.22611 W), between the two. The 2022 excavation (Utah Beach museum's account)
  found the 105 mm guns, the trench (MG 42 cases in it), a fire pit of cases, and that the
  Americans "first attacked from the north, before advancing southward": the trench was rolled up
  from its northern end toward the manor. No georeferenced plan of the battery was found
  (the DRAC Normandie *Bilan scientifique* for 2022 or the operation report would have it).
- **The ground:** over a 440 x 420 m box round the point the SRTM surface spans 8-14 m (sd
  1.2 m), and most of that is the hedgerows' trees in the radar surface (the fields are flat:
  bare earth would show less). The original's ground is `0.003 * y + 0.5 * sin(x / 80) *
  cos(y / 120)`: 1.3 m over the map and +-0.5 m. **The elevation cannot be the reason Brécourt
  meets none of its bands**: a real-ground version would differ from the original only by tree
  canopy written into the ground (harmful: 2-4 m humps along every hedgerow).
- **What is wrong in the description, from the sources:** the layout, not the heights. (1) The
  attack ran from the north along the trench toward the manor (excavation), where the original
  attacks an east-west trench from its western end with a base of fire 215 m to the south,
  a distance the original says was "chosen so that the base of fire falls within the
  doctrine's 200-600 m support band" (no source gives it). (2) The bocage round the point (90
  hedges in OSM's 1.2 km window) makes fields ~80-250 m across; the original has one 420 m
  gun hedgerow and a 220 m deep field. (3) The MG fire from the manor that ended the action is
  left out. Correcting these needs the battery plan georeferenced (the 2022 report; Winters's
  sketch in *Beyond Band of Brothers* against the 1947 IGN photographs): **request**.
- I1 is diagnosing `brecourt` on the original ground (docs/31): its finding (the attack is lost
  at the entry, at 1-8 m, against men below cover the attackers do not see) is not about the
  ground's relief, which supports leaving the elevation alone.

## 5. Lanzerath ridge, 16 December 1944

### 5.1 Frame and ground

- **Sources** (read for this pass): Della-Giustina, "The Heroic Stand of an Intelligence
  Platoon", MIPB 1996 (irp.fas.org): "in the woodline northwest of the small village", "good
  observation to the highway, which ran north through Lanzerath", "a snow-covered, gently rising
  field that was over a hundred yards long and bisected by a fence", the Germans "dove into
  roadside ditches"; Wikipedia, "Battle of Lanzerath Ridge" (after Della-Giustina, Cole 1965,
  Wijers): "about 300 yards along a shallow ridge line", "about 30 feet in enfilade position
  above the road", "just inside the edge of a forest", "200 yards northwest of the village"
  (23 houses and a church), the Germans "charging straight up the hill".
- **Frame:** the platoon's centre [260, 426] = the memorial "De slag om Lanzerath" (OSM node,
  50.36034 N, 6.33124 E; grade C-D), the old front (map south, toward the road) = true bearing
  100 deg, at right angles to the N626 there. **Mirrored:** in the original the village is on the
  left of the defenders as they face the road (x > 420 is east and they face south); on the
  ground it is on their right (they face east-south-east, the village is south-south-east).
  `tools/site carry ... --mirror --facings-to-degrees`; `rally`, `phase_line` and `shift` are not
  rewritten by the tool and were carried by the same map by hand (a kit gap, §7).
- **Check of the frame:** the carried line stands 9-10 m above the road ~130 m in front (the
  sources: 30 ft above the road, a field over a hundred yards); the carried village block falls
  on the village. Map [0, 0] = 50.35692 N, 6.32804 E, 760 x 720 m, rotation 0.
- **What the real ground is** (SRTM, heights over 596.2 m): the line at 44 m; the road at
  34-36 m, 120-150 m out; beyond the road the field keeps falling, over a shoulder at ~300 m
  (33 m), to the carried assembly area at 27 m, 340 m out and 17 m below the line, which the
  line does not see (the shoulder hides it: the old authored fold's dead ground exists on the
  real ground, made by the fall of the field instead of a fold). The original had the road 240 m
  out and 9 m below the line, the fold 5 m high at 316 m.
- **The two German fire positions** carried from the old fold crest ([547, 415] for Zug 3,
  [505, 199] for Zug 4) do not see the wood edge on the real ground (`site profile`, eye 1 m:
  Zug 3's line passes under a rise 70 m in front of it; Zug 4 is 20 m below the line behind a
  convex slope). The original put them where they saw it ("the fold crest: sees the wood edge
  ~310 m off").

### 5.2 Authored on top, and land cover

- Carried exactly: the pines (`old y > 420`: the wood edge 6 m in front of the foxholes, "just
  inside the edge of a forest"), the village block (no building model), the foxholes.
- The road ditch: on the real road (OSM N626, 11 segments, 4 m on its ridge side), not the
  original's straight line 240 m out.
- OSM land cover (osm-crop, OSM API): no forest on the hillside today (the 1944 pine wood is
  gone; the SRTM surface is the bare hill there), fields, the village; nothing taken from it.
  The fence that bisected the field (Della-Giustina) has no model (docs/11 §6).

### 5.3 Claim record (frozen before the first run)

| claim | source | status | sets |
|---|---|---|---|
| three frontal attacks failed | docs/03 V1 | attested (C) | band `attacker_fails` 0.8-1 |
| German losses far above US | Wijers (docs/03 V1) | attested (C) | band 4-100 |
| the line 9-10 m above the road, ~130 m of field | Wikipedia; Della-Giustina; SRTM | measured (C) | the ground |
| the assembly area out of the line's sight | SRTM | measured | the ground |

Expected: the attackers cross a shorter, steeper field (130 m at ~7 % instead of 240 m at
~4 %) after a fall and a shoulder; the base of fire, carried to places that do not see the wood
edge, will fire little or not at all until its men move; so the assault goes in with less
covering fire and the bands (fail, losses ratio) should hold or the ratio rise. If the base of
fire does not move to a place that sees its target, that is a doctrine finding (the support
position's search on real ground), not a description error.

## 6. First results

(recorded below as they come; nothing tuned)

### 6.1 Little Round Top (first result, 8 runs each, binary of `0ef7234`; the real ground from a
copy of the pack with the new files, `--pack`; the same binary and pack data otherwise)

| band | source band | original (authored slope) | real ground |
|---|---|---|---|
| the 20th Maine breaks | 0-0.25 | 0.62 MISS | 0.62 MISS |
| 20th Maine K+W share | 0.18-0.42 | 0.41 ok | 0.41 ok |
| Alabamians K+W+C share | 0.20-0.50 | 0.51 MISS | 0.51 MISS |
| Alabamians prisoners | 0.05-0.30 | 0.00 MISS | 0.00 MISS |
| 20th Maine rounds a man | 30-65 | 15.46 MISS | 15.57 MISS |
| the 20th Maine charges | 0.5-1 | 0.38 MISS | 0.38 MISS |
| (attacker success; incapacitated A / D) | | 62.5 %; 78.2 / 86.6 | 62.5 %; 77.5 / 101.1 |

First: **the original itself misses five of its six bands at this revision** (it is wip; docs/25
recorded it nearer its bands before the close-combat and nerve changes of the last days). The
real ground changes no band's state and hardly any value. Seed 1 (`rb run`, both): first shot at
1.0 s at 148.6 m in both (the wood, extinction 0.02 /m, lets the sides see each other from the
start; the relief hides nothing on either ground); the fight is decided at close range (hit
range median 23 m original, 29 m real; p90 80 m); the 20th Maine is shaken (96 % / 89 % of its
men), falls back (81 % / 82 %) and gives itself up (57 / 51 men), broken at 1,027 s / 912 s.
The ground the scenario was built on was not what held or lost the line, so the rules were not
leaning on the slope for their result; what fails here fails on both grounds (the nerve of the
defender at 20-30 m, the charge, the prisoners: M1's and the nerve stream's ground, ledger rows
N1, N3, N4/N5, N14, N15).

**One number was compensating for the authored ground:** ledger C1, the Confederate
`close_order.ordinary_m_s` 0.6 m/s ("as the men could make it up the rocky slope of ~1 in 10 in
the model", fitted on this scenario, r6). On the real ground the 47th Alabama and the 15th's left
wing come *down* 5 m into the swale and up 4-5 m to the line; only the 15th's right wing climbs
~16 m (to 19 %). A pace fitted to a 10 % climb everybody made is a slope rule written as a
drill number. The men's own walking speed already falls with the grade (kernel.rs, the
Tobler-style `slope_f` on every man's pace: x0.70 at +10 %), but a formed body's frame advances
at `ordinary_m_s` whatever the ground under it (rb-doctrine `close_order`, `Frame::speed`), so the
fitted 0.6 holds the 47th to a climbing pace on the flat and downhill. The general rule: the
frame's pace is the drill pace times the same slope factor at the frame's front (or the body
waits for its slowest file), with the drill pace back at Hardee's common time (C1b already uses
1.07 m/s for the same army on the road).
Ledger C1 updated (state: compensating for authored ground).

**Verdict (Little Round Top):** the real-ground version should **replace** the authored one once
the original's own misses are dealt with: it describes the same fight on the ground the sources
describe (the line on the spur's south face, the swale, the 15th's right climbing from the east),
and the bands do not move with the ground, so nothing is lost. Before it replaces it, C1 should
go (a slope rule instead), and its result read again. No band needs a source check because of
the ground; all six are grade D from memory (docs/25 §1) and need one anyway.

### 6.2 Kommerscheidt (first result, 8 runs each, both at `4c2aaaf`, 60 min)

| band | source band | original | real ground |
|---|---|---|---|
| the village holds | 0.5-1 | 1.00 ok | 1.00 ok |
| German tanks lost (of 5) | 1-6 | 1.38 ok | 1.12 ok |
| US tanks lost (of 3) | 0-3 (history: 0) | 2.62 ok | 1.12 ok |
| (incapacitated German / US; hits under 183 m; rounds a hit) | | 33.8 / 66.8; 0.55; 47 | 23.0 / 27.6; 0.71; 15 |

(At `d710c02`, before A2's tank rules of `9e7a77e`, the original gave 1.00, 2.25, 2.38, 42.0 /
62.8; the real-ground run of that revision was cancelled in the queue.)

Every band in the same state; the fight is a different one. Seed 1 (`rb run --log`, both):
- **The opening.** On the authored slope the Germans start in full view of the village: the
  first round at 0:20 (a Pz IV's HE at 762 m), 481 gun and MG events in the first five minutes,
  and all three Shermans knocked out by 5:55 (German gun hit range median 541 m, p90 884 m). On
  the real ground the German start on the plateau is dead ground from the village (the lip and
  the dip 150 m south of the hedge: `site profile` from the centre's prone line, seen 0-430 m,
  not 480-580 m, seen 620-820 m, not at the start), the first fire is at 2:19 (an MG 34 at 514 m)
  and one Sherman is lost (Barton, 5:01); Fleig's place north-west of the village sees 2 % of the
  slope (behind the village's own rise) and is never engaged.
- **The infantry fight** comes later and closer: hits in the first five minutes 78 against 202;
  the main fight at 25-35 min (hits 63 and 51 a 5 minutes) when the grenadiers reach the hedge;
  71 % of hits under 183 m against 55 %. US incapacitated 27.6 against 66.8.
- **Why:** sight lines. The authored slope (a plane rising 1 % toward Schmidt) let every German
  gun see every US tank from the start at 500-900 m; the real ground, which MacDonald calls "the
  lower portion of the Kommerscheidt-Schmidt ridge", hides the approach until 300-500 m. No
  rule was compensating for the authored ground that the bands can show: the US tank losses
  move toward the source (none lost) and stay in the band, and the German tank losses stay low
  in both (the band counts claims that include the P-47s and the artillery, which are left
  out). The finding for the rules is the other way round: the original's open slope made the
  long-range tank duel the whole battle; the real ground makes it an infantry and bazooka fight
  at the hedge, as the account describes (the Panther duel at 200-300 yd, the bazooka at the
  southern houses).

**Verdict (Kommerscheidt):** **replace** the authored ground with the real one (after a check
of the woods against a 1944 map, the one thing taken from a modern source unreviewed). Bands to
check at source when it does: "US tanks lost" (0-3 allows all three lost where the account says
none were: whether the source supports so wide a band is the question, not the model's numbers), and "German tanks lost" (1-6
counts the air and artillery claims the scenario leaves out).

### 6.3 Lanzerath ridge (first and second result, 8 runs each, 30 min)

| band | source band | original (`4c2aaaf`) | real, first (`4c2aaaf`) | real, second (`3640311` + fire positions) |
|---|---|---|---|---|
| frontal assaults fail | 0.8-1 | 1.00 ok | 1.00 ok | 1.00 ok |
| attacker / defender losses | 4-100 | 10.70 ok | 10.69 ok | 11.00 ok |
| (incapacitated German / US; hits under 183 m; rounds a hit) | | 36.1 / 3.4; 0.74; 119 | 17.4 / 1.6; 0.24; 174 | 20.6 / 1.9; 0.27; 201 |

(`4c2aaaf` -> `3640311` changed no 1944 rule or data: the 1991 pack, the jungle patrols, the
registry.) Both bands in the same state; the fight is fought at three times the range. Seed 1
(`rb run --log`): the first shot at 30.5 s / 64 s, the opening range 307 m / 297 m (the
authored fold and the real shoulder both show the attackers first at ~300 m). Then, original:
hits at 100-200 m by minute 5 and 2-60 m by minutes 10-15 (the assault reaches the wood edge);
real: hits at 260-380 m for the first 20 minutes, the first phase-line flare at 25:48, the
closest hits at 80-140 m in the last five minutes. Hit range median 102 m against 308 m.

- **Why (first result):** two things the carry moved. (1) The German base of fire: the carried
  positions of Zug 3 and Zug 4 do not see the wood edge on the real ground (0 and 2 of 5
  points of the foxhole line, eye 1 m). That is a description error: the original sited them
  by the rule "the fold crest: sees the wood edge". **Corrected** to the nearest places that see
  4 of 5 points (20 m off each: [527, 405] and [504.8, 179.2]; comments in the file): the second
  result moved little (German incapacitated 17.4 -> 20.6, hits under 183 m 0.24 -> 0.27; seed 1:
  the first flare at 6:48 instead of 25:48, more hits at 130-280 m, one at 13 m). (2) The
  ground between first sight and the first cover: on the real ground the attackers come over
  the shoulder ~300 m out onto 170 m of flat, open field in full view before the road ditch
  (130 m out); on the original they came over the fold at 316 m with the ditch 76 m ahead at
  240 m, and went from the ditch. They go to ground at the shoulder and stay there.
- **What that says about the rules:** historically the paratroopers crossed that field and fell
  in it, at the fence and on the slope above the road ("charging straight up the hill",
  "bunched together in the open"; Della-Giustina). The model's assault does not cross 170 m of
  open ground under fire without cover to bound to: the original's ditch at the right distance
  was doing that work. **Finding: a missing rule, not a number** (ledger I12 and docs/31, I1's
  open-order assault): what an attacking squad does when the next cover lies beyond a bound
  under effective fire: rush it, go round, or halt and fire for the commander to renew; today
  it stays pinned. The bands (fail 0.8-1, ratio 4-100) cannot see this: both grounds pass.
  A sign that could: the range at which the attackers fall (the accounts: within ~100 yd).

**Verdict (Lanzerath):** keep **beside** the original as wip. The real ground is right (the
line 9-10 m above the road 130 m out, as the sources say), but replacing needs: the 1944 wood
edge (the platoon sat "just inside" it; the line's place along it is carried, not located), the
fence across the field (no model), and the German assembly (the sources: the village and the
road ditches; carried: the field east of the road, in dead ground 340 m out, plausible but not
sourced). And it should wait for the open-ground assault rule above, or it will meet its bands
for a reason (the fight at 300 m) the sources contradict.

## 7. What the kit and the format lacked (minutes by hand)

| step | Little Round Top | Kommerscheidt | Lanzerath | what would remove it |
|---|---|---|---|---|
| locating two points | 10 min (OSM monument node in K1's extract; Overpass now refuses this machine) | 15 min (reading MacDonald, finding the street in OSM) | 20 min (memorial node; the "30 feet above the road" check) | a `tools/site locate NAME` over a saved OSM extract (named nodes and ways with their map x, y) |
| the frame | 10 min (a rotated crop so the old coordinates hold: a small script for the centre) | 5 min (translation) | 15 min (mirror: carry, then hand work) | `dem-crop --frame OLD_X,OLD_Y=LAT,LON --bearing B` (the centre computed); carry: also `rally`, `phase_line`, `shift`, `pos` inside plan tasks |
| land cover | 10 min (review of 15 entries) | 10 min (10 entries, merged) | 5 min (nothing usable) | a period-map review sheet: each entry with a keep/drop/change column the scenario header can quote |
| authored features | 0 (kept) | 0 (kept) | 10 min (the road ditch along the real road, by script) | walls along an OSM way (`osm-crop --only road --as-wall earth,0.45`) |
| fire positions | - | - | 10 min (a sight scan for the two base-of-fire places) | `site sees-line X,Y --to A,B` (does a place see a line of positions) |
| committing | 20 min in all: packs.rs held other agents' lines, so the registry lines went in from a private index (the coordinator's method), each candidate built through the queue; a band in validation.toml for a scenario not yet embedded fails `check-pack` of the built-in pack | | | the registry generated from the directory (no list to share) |

The format: no water, no fence (Lanzerath's wire fence across the field, Little Round Top's
fences), no building but walls; vegetation cannot follow the ground under it (SRTM puts the
tree tops in the ground: in the Kall gorge and the wooded draws rb adds a 15 m wood on top of
a surface that already holds it; a `height` correction would need every wood's polygon written
twice); a formed body's pace ignores the grade (C1).

## 8. Summary for the coordinator

| battle | bands, original -> real | where the fight differs | verdict |
|---|---|---|---|
| Little Round Top | 1/6 -> 1/6 (identical states) | nowhere that matters: decided at 20-30 m in the wood on both | replace, after C1 (the Confederate pace fitted to the authored climb) gives way to a slope rule |
| Kommerscheidt | 3/3 -> 3/3 | the opening: dead ground hides the German start; US tanks lost 2.62 -> 1.12, US incapacitated 66.8 -> 27.6; an infantry fight at the hedge, not a tank duel at 500-900 m | replace, after the woods are checked against a 1944 map; source-check the two tank bands |
| Lanzerath | 2/2 -> 2/2 (and 2/2 with the fire positions corrected) | the attackers stall at 300 m on 170 m of open field without cover (hits median 308 m against 102 m) | beside, wip; a missing rule (crossing open ground under fire, I12 / docs/31) |
| Brécourt | 0/4 (not run) | the relief is flat within the hedgerow canopy; the layout is what the sources contradict | request the battery plan georeferenced |

## 9. The Valley of Tears at the crisis (`valley-of-tears-crisis`, agent G3, 2026-12-11)

`data/eras/1973/scenarios/valley-of-tears-crisis.toml` (status wip), beside `valley-of-tears` (in
the viewer; not changed), on the same real ground (`terrain/valley-of-tears.toml`) with the same
30 ramp berms, the same 88 tanks (types, labels, crews), the same Syrian objectives on the ramp
line. Only the moment differs: docs/38 §6 found the slice opens with the Syrians at the ditch
(median Israeli kill range 1.3 km), where the sources' moment has them at 50-1,000 yd of the
ramps as the Israelis come back up. The scenario header gives every choice with its source.

### 9.1 The layout

| piece | the file | from | grade |
|---|---|---|---|
| t = 0 | ~10:15 (UTC+2), 30 min | between Ratess's death (09:50-10:00) and Ben-Hanan (~10:30) (timing note: MOD, Sahar, KAH) | D (minute) |
| 77th's 15 Centurions | each 365 m straight behind its ramp, facing the valley, order: hold the ramp | "a ploughed field 300 yards farther back" (KAH p. 96); 300-500 yd (RAB, HER); 360 m (en.wiki): the middle | C (distance) |
| 60 Syrian tanks (32 T-55, 28 T-62) | each in front of its own objective on bearing 067, 46-914 m out, evenly in range (first echelon nearer), 60 m apart across where they share an objective; all assault at once | RAB: "the furthest were a thousand yards distant, the closest only fifty", "moving doggedly forward"; 160 in the sector, four times the brigade: 15 ramp tanks x 4 = 60 | C (ranges), D (the spread) |
| Ben-Hanan's 13 | the present file's start and line; moves at 660 s | "another quarter of an hour" (KAH p. 108), less a ~4 min drive | C/D |
| barrage, observers | left out | lifted about 09:00 (Sahar via HEW7); RAB and HER have shelling through the morning (conflict) | C |
| end | time (30 min), the ridge lost (as the present file), or 3 in 4 Syrian crewmen out | ledger S7: no count a band measures | - |

`site report` (ground only, eye 2.5 m, target 2 m): at 365 m back several 77th tanks are in view of
the Syrians from the start (77th 10-12 and 15 see and are seen by 21-29 of the 60; 77th 3, 4, 6
none): on this ground the shoulder rises westward behind the ramps, so "back" is not everywhere
out of sight (docs/24 §7, §8). No source says where each tank stood; kept as the sources' distance.

### 9.2 Claim record (frozen before the first run)

| claim | source | status | sets |
|---|---|---|---|
| the Israeli line held | Herzog pp. 112-113; Bar-Joseph; Rabinovich | attested (C) | band `defender_holds` 0.75-1 |
| Israeli tanks lost 5-15 | Herzog (not reached), as `valley-of-tears` | D | band |
| Syrian tanks lost 20-45 of 60 | Herzog p. 113 (not reached), as `valley-of-tears` | D | band (no end rule counts them) |
| exchange 2-6 | as `valley-of-tears` | D | band |
| median Israeli kill range 300-915 m | Rabinovich: 50-1,000 yd when the Israelis opened fire | C | band (audited, docs/38 §6) |
| kills at 40-50 yd: p10 under 300 m | Rabinovich | C (fact), D (share) | band `defender_kill_range_p10` 0-300 (new) |
| the Israelis come back up onto the ramps and fight from them | KAH, RAB | attested (C) | read from the log: how many reach their ramp, when |

What would count against the rules: tanks that stop short of their ramps and fight in the open
(the doctrine's `position_first_m` rule halts a tank to lay when armour is inside 600 m); a hold
that comes from the Syrians stopping rather than from the fire; kills that stay at 1 km and more
with the Syrians at 50-900 m (the gunnery or the acquisition at short range). Expected before
the run: kill ranges far shorter than the present slice's (median 300-600 m); more Israeli
losses in the first two minutes than the present slice (tanks seen while driving up at 100-500 m
by 60 guns), the exchange lower; Ben-Hanan's flank later than in the present file (660 s).

The bands, frozen with this record (to go into `data/eras/1973/validation.toml` with the
`packs.rs` line; until then the runs use a copy of the pack with `--pack`):

```toml

# valley-of-tears-crisis (docs/34 §9, agent G3): the moment of the crisis on the ramps, 30 min
# from ~10:15. The audited bands of `valley-of-tears` (docs/38 §6) under the new name, then the
# close engagements of the sources (docs/38 §8). Frozen before the first run. The end rule shares
# no count with a band (ledger S7): time, the ridge lost, or the attacker's crews broken.
[[run_limit]]
scenario = "valley-of-tears-crisis"
limit_s = 1800
source = "docs/34 §9: the crisis ~10:15 to the ramps retaken 10:30-11:00 (Kahalani, Rabinovich; tmp/VALLEY-TIMING-GEOGRAPHY.md); 30 min covers it and Ben-Hanan's strike"

[[band]]
scenario = "valley-of-tears-crisis"
metric = "defender_holds"
label = "Valley crisis: Israeli defence holds"
lo = 0.75
hi = 1.0
source = "as valley-of-tears: Herzog (1975) pp. 112-113; Bar-Joseph; held (Rabinovich)"
grade = "C"

[[band]]
scenario = "valley-of-tears-crisis"
metric = "defender_vehicles_lost"
label = "Valley crisis: Israeli tanks knocked out"
lo = 5
hi = 15
source = "as valley-of-tears (docs/38 §6: Herzog not reached; the mapping onto the slice an estimate, D)"
grade = "D"

[[band]]
scenario = "valley-of-tears-crisis"
metric = "attacker_vehicles_lost"
label = "Valley crisis: Syrian tanks knocked out (of 60)"
lo = 20
hi = 45
source = "as valley-of-tears (Herzog p. 113: ~30 by Ben-Hanan's force; D); no end rule counts them here (ledger S7)"
grade = "D"

[[band]]
scenario = "valley-of-tears-crisis"
metric = "vehicle_exchange_ratio"
label = "Valley crisis: Syrian tanks lost per Israeli tank lost"
lo = 2.0
hi = 6.0
source = "as valley-of-tears (Herzog pp. 111-113; Rabinovich; D)"
grade = "D"

[[band]]
scenario = "valley-of-tears-crisis"
metric = "defender_kill_range_p50"
label = "Valley crisis: median Israeli gun perforation range (m)"
lo = 300
hi = 915.0
source = "as valley-of-tears (docs/38 §6): Rabinovich, the Syrian tanks 50-1,000 yards off (46-914 m) when the Israelis opened fire"
grade = "C"

[[band]]
scenario = "valley-of-tears-crisis"
metric = "defender_kill_range_p10"
label = "Valley crisis: 10th percentile of Israeli perforation ranges (m)"
lo = 0
hi = 300
source = "Rabinovich (2004): the closest Syrian tanks fifty yards off; Ben-Hanan's T-55 at fifty yards, a tank set ablaze at forty: kills inside 300 m (a tenth of them at least; the share is D)"
grade = "D"
```

First result: §9.3 (below), written after the runs.

### 9.3 First result (rev 8fd89b0; written after the runs)

Run with `RB_WIP=1` on a copy of `data/eras/1973` at 8fd89b0 with the bands of §9.2 appended
(`--pack`): two logged runs (seeds 1, 2; rbq 4276, 4277) and `validate --runs 2` on seeds 1-8
(queued). `valley-of-tears` beside it (below the table).

| band | `valley-of-tears-crisis` | `valley-of-tears` | band | status (crisis) |
|---|---|---|---|---|
| defender_holds | 0.00 (both runs: ridge lost at 64 s, 90 s) | 0.75 | 0.75-1 | miss |
| defender_vehicles_lost | 14.5 (14, 15 of 15) | 11.75 | 5-15 | ok (at the top: the whole 77th) |
| attacker_vehicles_lost (of 60) | 12.0 (9, 15) | 28.5 | 20-45 | miss |
| vehicle_exchange_ratio | 0.8 (0.6, 1.0) | 2.43 | 2-6 | miss |
| defender_kill_range_p50 | 380, 480 m | 1,428 m | 300-915; 100-915 after B2 | ok (both) |
| defender_kill_range_p10 (new) | 305, 323 m | not reported | 0-300 | miss (just) |

Seeds 1-2 from the logged runs; `valley-of-tears` from the panel baseline
`docs/panel/baseline-223d1aa-no-napoleonic.json` (seeds 1-4; correction: 223d1aa is later than 8fd89b0,
with rule changes between them; the 8-seed comparison on one rev is below). **Seeds 1-8 on one rev** (`validate --runs 8`, d1ae028, the bands as committed, B2's applied; rbq
4957, 4958). d1ae028 is later than 8fd89b0, with A3's terminal ballistics and I2's rule against
shooting through a friendly vehicle between them.

| band | `valley-of-tears-crisis` | `valley-of-tears` | band |
|---|---|---|---|
| Israeli defence holds | 0.00 miss | 0.75 ok | 0.75-1 |
| Israeli tanks knocked out | 14.6 ok (of 15) | 12.6 ok | 5-15 |
| Syrian tanks knocked out | 11.1 miss | 29.1 ok | 20-45 |
| exchange | 0.76 miss | 2.31 ok | 2-6 |
| median Israeli perforation range | 522 m ok | 1,450 m miss | 100-915 (crisis); 300-915 (present) |
| p10 Israeli perforation range | 323 m miss | - | 0-300 |
| bands in range | 2 of 6 | 4 of 5 | |

Every one of the 8 runs ends with the ridge lost (attacker success 100 %).

**What happens.** Every run ends in 1-1.5 min, with the ridge lost: the end rule "Syrians within
400 m of the ridge and no Israeli tank within 900 m of it" fires when the last of the 77th's 15
Centurions is knocked out (seed 1 at 64 s, seed 2 at 90 s). The first shot is at 5 s (77th 11 at 343 m). In those
90 s the Syrians knock out 14-15 Centurions at 300-1,200 m (median perforation range 650-750 m)
for 9-15 of their own (Israeli perforations at 300-1,140 m, median 380-480 m). Ben-Hanan's 13 never
move (their order is at 660 s).

- *Do the 77th reach their ramps?* No. Of 30 tank-runs, 18 moved under 50 m from their start
  (365 m behind the ramp); the farthest got to 13 m of its ramp (77th 15, seed 1, the one tank the
  Syrians could not see at the start, `site report`). The doctrine halts a tank that has armour
  inside `position_first_m` (600 m, Israel) to lay and fire where it stands, so with the Syrian
  first echelon at 46-500 m from the ridge every Centurion stops in the open of the "ploughed field"
  and fights from there, in view of 20-30 Syrian guns. This is the first item of §9.2's "what would
  count against the rules", found in every run.
- *The Syrians.* They start on the forward slope below the ridge crest (each 46-914 m in front of
  its objective on the ramp line); all 60 assault at once. Nothing stops them: no Syrian crew is
  shaken in 90 s (the nerve summary: shaken 0 %, pinned 15-22 %).
- *Against the account.* The sources' crisis has the 77th move up, take the ramps again and fight
  from hull-down at 50-1,000 yd, with Syrian tanks among and past the ramps, for some 30 min until
  Ben-Hanan's strike; the line holds with 7-15 tanks left. Here the brigade is gone in 90 s and the
  Syrians lose fewer than the Israelis.

**What is missing in the rules (general mechanisms, not this battle).**
1. *Going up to a fire position under fire.* A tank ordered to a defend position that it can reach
   in under a minute should go there (to hull-down) rather than halt and lay in the open; the
   present rule (`position_first_m`: lay when armour is near) is right for a tank already in its
   position or caught on the move far from one, and wrong for the ramp drill that the 1973
   sources describe (Kahalani: back 300 yd to reload and refuel, then forward onto the ramps). A
   rule for this: compare the time to the position with the threat's time to engage, or
   doctrine-level "reoccupy the position" for a defender that has fallen back behind it.
2. *Gunnery between the two sides.* The Syrian crews (assaulting, quality 0.6/0.6, 4 months)
   need 3.0-3.3 rounds per vehicle hit at a median 650-750 m; the Israeli crews, halted and
   laying, 4.3-5.2 at a median 380-480 m (both sides proficiency 0.6, hold 0.8 mrad, as in
   `valley-of-tears`; the Israelis 12 months' training against 4). The 1973 accounts put the difference in gunnery the other way, and wide
   (Israeli crews hitting at 1-2 km from the ramps; Syrian fire largely ineffective). Whether the
   catalogue's crew quality reaches hit probability strongly enough, and how an assaulting crew's
   fire is degraded, are the general quantities to check (docs/38 §6 saw kill ranges too long in
   the present slice).
3. *What the 77th's "back" was for.* The sources put the brigade behind the ramps to reload and
   refuel between fights; the scenario has no state for "out of the line, resupplying" that is
   left on a trigger, so it was written as a defend order from the start (format, §9.4).

The claim record's expectations failed in the direction §9.2 named. Nothing in the layout was
changed after the runs: the Syrian spread (D) is the main layout question, and a layout with the
Syrians further back (as the present slice) is `valley-of-tears`.

**Band audit B2 (docs/38 §11), applied with the bands' commit:** median perforation range 300-915 ->
100-915 m; new source strings for the two tank-loss bands (ranges unchanged). No status changes
(the median here is 380-480 m in the logged runs, 522 m over 8 seeds).

## 10. docs/38 §9 applied to the real-ground scenarios (agent G3, 2026-12-11)

docs/38 §9 says, from the period sources, what each of G2's real-ground scenarios should change
from today's cover. Each change is an edit of description, made before any run of it and
recorded here with 8 seeds before and after. Nothing was tuned against a band.

**`kommerscheidt-real`: OSM relation 10018838 dropped.** This is the small wood on the Germans'
way at [965-1037, 782-857]. MacDonald names no wood there; the plateau toward Schmidt was open
fields (docs/38 §9, Three Battles pp. 253, 305). The edit has two parts, and nothing else
changed:
- The wood's `[[map.vegetation]]` entry is replaced by a comment giving the reason.
- The terrain loses the wood's tree tops. `tools/dem-crop --canopy` was re-run with that one
  relation as the canopy extract (fetched once from the OSM API, then deleted). SRTM's surface
  is lowered by 5.3 m at the 6 samples under the wood ((980-1020, 800-840)); every other sample is
  identical. The terrain header records the correction.

`validate --runs 8` (seeds 1-8, `RB_WIP=1`) on one rev, 780dcbf: before (rbq 4977), after (4976, the two
files as committed here):

| measure | before | after | band |
|---|---|---|---|
| the village holds | 1.00 ok | 1.00 ok | 0.5-1 |
| German tanks lost (of 5) | 1.75 ok | 1.75 ok | 1-5 |
| US tanks lost (of 3) | 0.62 ok | 0.38 ok | 0-1 |
| German / US incapacitated | 32.1 / 28.9 | 32.4 / 28.4 | - |
| hits on men under 183 m, rounds per hit | 0.72 (841 hits), 13 | 0.70 (892 hits), 12 | - |

No band changes status. The wood was small (about 70 x 75 m) and off the main axis, and its
removal moves nothing beyond seed noise. The held-out kill-range band for this scenario is T1's
and was not yet in HEAD, so it was not measured.

**`little-round-top-1863-real`: no change.**
- §9 asks for an open west face, and the file already has it: "west face, cleared 1862", brush
  1 m, extinction 0.04.
- §9 asks for the spur and saddle "stragglingly wooded ... open without undergrowth", sight lines
  of tens of metres. The file's one wood is already "open oak wood with little undergrowth" at
  extinction 0.02, which is the same thing.
- §9's Big Round Top "heavy growth" lies behind the 15th Alabama's start, where no fire crosses.

No edit, so no runs.

**`vedette-marsh-creek-1863`: not done.** §9 asks to remove the subdivisions and the tree lines
along US 30, and to lay the pike corridor out as fields with fences and farmsteads, placing
woodlots from the 1858 owners' pattern. That needs a woodland source for 1863 (§9: the 1858
Hopkins map probably shows no woods; the 1872 atlas was not reached), or an aerial view old
enough to tell period from modern tree lines.
- Without one, I could not decide which of the 8 OSM woods and tree lines in the file are modern.
- Removing all of them would be a guess, as would keeping them.

Left for whoever reaches the 1872 county atlas or the Bachelder isometric view.
