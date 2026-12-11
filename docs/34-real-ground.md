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

## 4. Brécourt, 6 June 1944

(see §4 below, written after the ground was looked at)

## 5. First results

(recorded below as they come; nothing tuned)
