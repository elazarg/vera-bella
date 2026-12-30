# 11 — Scenario authoring: adding a battle in under an hour

Status: December 2026 (docs/09 WP 2.7, decision D5). Who it is for: anyone adding an
engagement, a drill or a historical action to an era pack. A scenario is now a TOML file in
its pack, `data/eras/<pack>/scenarios/<name>.toml`. You don't write Rust and you don't edit a
list. The Rust scenarios (`crates/sim/src/scenarios/<era>/*.rs`) are still there for anything
that needs code (§6), and both kinds appear in the same lists (`scenario::all`).

## 0. Adding an encounter (the steps, with the kit)

An encounter is a held-out test of the rules (docs/27 §1): author it from sources, record the
first result before changing anything, and close a gap only with a general mechanism. Tried on
Little Round Top and Kommerscheidt (docs/27 §7, 2026-12-11): real ground, land cover, carried
positions and a first run took 10-15 minutes of tool work each; the sources and the review of the
land cover are the rest of the hour. Every tool is `python3 -I tools/NAME --help`; scratch work
goes in `~/.cache/rb-agents/<you>/`.

0. **A new pack, only if no pack fits.** An army, theatre or year with its own equipment or
   doctrine is a pack standing on the nearest one (docs/06 §3.10): `python3 -I tools/new-pack
   data/eras/<id> --base <pack> [--sides a,b] [--scenario <name>]` writes `pack.toml` with
   `base`, an army record and a doctrine stub per side (`parent = "<base>:<doctrine>"`, no key
   of its own), an empty band file and a first wip scenario from the tables it takes (stubs in
   `drafts/`, which the loader skips). It loads and runs as written: `tools/rbq run -q --
   check-pack data/eras/<id>` (it prints what the pack states and what it takes), then
   `RB_WIP=1 tools/rbq run -q -- run --pack data/eras/<id> --scenario <name>`. Then state, one by
   one with a source each, what differs: a weapon (`[[weapon]]` of the same name replaces the
   base's; `[take] weapon = [...]` fields only those, in that order), a doctrine key, a physique;
   `[drop]` leaves base entries out. Never copy a base entry to change nothing. Registering it as
   a built-in pack is one line: its id at the end of `order` in `data/eras/packs.toml` (the
   `rb` binary then embeds its files by itself); it waits until the pack is worth sharing;
   `--pack DIR` runs need none of it.
1. **Sources (before anything else).** Two or three, graded (docs/12 §3), one kept back to test
   the result (docs/18 §4). Write down place (lat, lon of two or three named points), date, local
   clock, strengths, positions as the sources give them, and the outcome.
2. **Skeleton.** `tools/new-scenario data/eras/<pack> <name> --lat .. --lon .. --date .. --time ..
   --utc-offset .. [--terrain terrain/<name>.toml]` writes the scenario (status wip, header
   sections, `sun`, `[map]`, one force per side from the pack's tables, `[outcome]`), a band stub
   and a write-up stub (claims table and claim record, docs/18 §4 and §7). It passes
   `rb check-pack` as written; fill the TODOs one by one.
3. **Real ground.** The common case in one command: `tools/real-ground data/eras/<pack> <name>
   --lat .. --lon .. --width-m W --depth-m D [--rotation-deg B] --date .. --time .. --utc-offset ..`
   saves the OSM extract of the window, cuts the elevation (with the canopy correction outside the
   US), writes the land cover, runs `new-scenario` (with `north_deg`) and pastes the cover under
   `[map]` between marker comments (Singling, 3 x 2 km: 11 s). By hand: `tools/dem-crop --fetch
   --lat .. --lon .. --width-m W --depth-m D --out data/eras/<pack>/terrain/<name>.toml --png
   relief.png` (SRTM 1", 30 m; downloads the tiles, one to four; ~1 s). To cut an existing
   scenario's map, `--frame X,Y=LAT,LON` places its point [X, Y] on the earth (with
   `--rotation-deg` the true bearing of its +y) and computes the centre; `north_deg` for `sun` is
   printed. Use a rotation only if the action's axis needs one (then compass facings are map
   directions, not true ones). Read the header it writes: in the United States the bucket holds
   bare-earth heights (USGS NED: wooded Big Round Top comes out 5 m under its surveyed summit, not
   15 m over it); elsewhere SRTM is the radar surface, ~8 m over the ground under woods (measured,
   §3.1) and on roofs: `--canopy EXTRACT.osm` lowers it under the mapped woods (§3.1). The file
   is embedded in `rb` by being in the pack's directory (no list to edit).
4. **Land cover.** `tools/osm-crop` with the same window (`--clip W,D` if the map is smaller,
   `--only` to pick kinds, `--merge` for large maps) writes `[[map.vegetation]]` and
   `[[map.wall]]` entries: woods, scrub, orchards, roads, tracks, buildings, hedges, stone walls,
   water. It is modern land cover, grade D: check every entry against a period map; delete
   modern roads and buildings, restore woods and fields of the date. Rivers and streams take
   OSM's `width` or a default per kind (in each label; implausible tags are replaced or marked
   CHECK); a road over water wins, so crossings stay passable; bridges and fords are listed as
   comments. A ditch, bank or hedge along a road: `osm-crop --along ref=N626 --as-wall
   earth,0.45,1.0 --offset 4.5 --side X,Y` (the side facing X,Y). What the format cannot hold is
   listed in §6.
5. **Positions on the ground.** Put each unit where the sources put it: `tools/site locate NAME
   --osm EXTRACT --terrain T.toml` gives a named place's lat, lon and map x, y (the extract, then
   the OSM API, then Nominatim; `locate LAT,LON --terrain T` converts a point). Then look:
   `tools/site T.toml sees X,Y --toward B` (what a position sees), `sees-line X,Y --to A,B ..`
   (does it see a line of positions, and from what eye height: a base of fire, an observation
   post), `covered-route A B --from-enemy X,Y ..` (the least-exposed approach, as a `via` list),
   `profile` (the slope between two places), `crest` (the rearmost spot along a line, or a
   polyline traced along a bent ridge, that still sees the ground ahead: firing positions),
   `dead-ground` (where a tank backs to, the doctrine's own rule), and `tools/site report T.toml
   SCENARIO.toml` (every unit: its height, which enemy start positions it sees and is seen by,
   the objective). An existing abstract layout is
   carried in one rigid map with `tools/site carry OLD NEW --from-frame .. --to-frame ..
   [--mirror]`; read its `check:` lines (compass facings, `to_x`/`to_y`, zig-zags, map size).
   Authored additions (berms, ledges, ramps the 30 m data cannot show) go in `height` on top of
   `height_file`, or as walls, each with its grade.
6. **Bands and the claim record, then the first run.** Fill the band stub from the sources
   (wide, several signs: outcome, losses each side, duration or a behaviour rate; never fitted
   to the model, docs/27 §1.5) and the claims table; freeze them in a commit. Then
   `tools/rbq run --with <files> -- check-pack data/eras/<pack>`, a few seeds of `run` and a
   replay, and `validate --era <pack> --only <name> --runs 4`. Record that first result in the
   claim record and keep it, whatever follows.
7. **After the first result.** A gap is closed by a general mechanism (what any soldier or crew
   would do differently), off by default for other packs and listed in the ledger (docs/28), or
   not at all; a number moved for this battle alone is overfit. The scenario is "ready for the
   viewer" or `status = "wip"`, never finished.

**Hand work left, before and after the kit's second pass (K2, 2026-12-11).** Before: G2's
minutes on three battles (docs/34 §7). After: Singling (4th Armored Division, 6 December 1944;
a battle G2 did not do), a 3 x 2 km window on a scratch copy of the 1944 pack, each step timed;
the frame and the ditch were redone on Lanzerath, where G2 had done them by hand.

| step | before (G2) | after (K2) | by |
|---|---|---|---|
| locating named points | 10-20 min | 1 min: `site locate Singling` (Nominatim, 6 s; it also showed the brief's 7.33 E to be 8 km off: 7.2227 E), then places by name from the saved extract with map x, y (9 s) | `site locate` |
| the frame | 5-15 min (a script for the centre; carry, then hand work) | 0 for a new map; for an old layout one flag: `--frame 228,380=LAT,LON` gives G2's Lanzerath centre to 0.4 m; carry now moves `rally`, `phase_line`, `shift`, `via`, `on_line` and reports any pair it did not | `dem-crop --frame`, `site carry` |
| elevation, land cover, skeleton | 10-15 min of tool work (K1, G2) | 11 s, one command | `real-ground` |
| woods in the elevation | not done (counted twice) | in the same command: 8 m off the radar surface under mapped woods (none mapped at Singling; Lanzerath 2 woods) | `dem-crop --canopy` |
| water | 40 m creek mended by hand (docs/30) | widths and bridges in the fragment; OSM's own 40 m width tag found and replaced | `osm-crop` |
| authored features | 0-10 min (the road ditch, by script) | one command, within 1-2 m of G2's ditch | `osm-crop --along` |
| fire positions | 10 min (a sight scan) | under a minute: `site report` (the table), `sees-line` (eye needed), `crest` along a polyline | `site` |
| land cover review | 5-10 min | unchanged: by hand against a period map (Singling: 2,996 entries, almost all building walls) | (a review sheet: not built) |
| check-pack | | ok in 0.6 s on the scratch pack (the files parse; the 2,996 entries are built by the first run: not timed here) | `tools/rbq` |
| committing | 20 min (packs.rs shared; since D2 no list: the files are the registry) | unchanged (not the kit's) | (the registry from the directory) |

What is still by hand: the sources and bands (the hour's real work), the land cover's review
against the date, the positions themselves, and registering the files.

**The kit's third pass (K3, 2026-12-11): positions on the ground, from a dossier.** The hand-work
G3 timed on Brécourt and the Valley of Tears (docs/39 §8, docs/34 §9), redone with the new commands
on his own saved extract and files:

| G3's step | by hand | now | command |
|---|---|---|---|
| the gun hedge among the OSM hedges | ~10 min | one call: the hedges, treelines and woods round a point, nearest first, with distance, bearing, length, axis, ends and vertices | `tools/place near 378,295 --osm X.osm --terrain T.toml --radius 120 --kind hedge,wood --vertices` (or `--then 0,220`: "220 m north of the manor") |
| guns, trench, ditch, men along OSM ways | ~15 min of scripting | one call each: the four gun bays 52.5 m apart, 8.8 m north of the line from the treeline's corner through the Wikipedia point, to 0.1 m of G3's; the approach ditch along the west side of way 856066314 to 1-2 m; the eight men in its end | `place line --line w856066314:v3 378,295 --from 378,295 --start -80 --spacing 52.5 --count 4 --offset 8.8 --side north --facing 55 --as platform --set 'type = "10.5 cm leFH 18"'`; `place line --way 856066314 --from w856066314:v1 --spacing 160.2 --count 2 --offset 2.5 --side right --as trace` |
| hedges as bocage banks | 2 min | a flag (41 banks + 41 hedges, as G3's file) | `osm-crop --hedge-as-bank` (real-ground passes it) |
| sight per subunit | 2 min | the report has every subunit (at its own `at` or the mean of its men) and the sun | `site report T S [--men]` |
| 75 tank positions | ~10 min of scripting | two calls, to 0.5 m of G3's (he rounded to 1 m) | `place offset --scenario S --select 'platform:side=israel,label=77th*' --back --distance 365`; `place offset --select platform:side=syria --anchor-key 'orders.-1.obj\|order.obj' --bearing 67 --distance 46..914 --abreast 60 --facing toward-anchor` |
| a modern wood out of cover and elevation | 5 min (a fetch, a re-cut) | one flag each, no tile: G3's Kommerscheidt re-cut reproduced to 0.1 m in 0.4 s | `osm-crop --drop r10018838`; `dem-crop --patch T.toml --canopy X.osm --canopy-only r10018838` |
| header, points, bands | 30 min | the dossier's table of points read as written (docs/43's form), the window framed on them, `[points]` with lat, lon, how fixed and error, the OSM features near each, the sun, band stubs with `role = "held_out"` | `real-ground PACK NAME --points docs/43-encounter-dossiers.md --section 1.3 --frame-points a,b,c --date .. --time .. --utc-offset ..` |

`tools/place` (also `site near`, `site place`) takes a POINT as map `X,Y`, `@LAT,LON`, a `[points]`
name (`--scenario`), or a way's `wID:start|end|mid|vN`; writes `[points]` lines, `[[force.man]]`,
`[[force.subunit.man]]`, `[[platform]]`, pits, foxholes, an `at` list, a trench `trace` or walls;
`line` stations along a way (or a polyline, extended past its ends), offset to a side (left,
right, a compass side, the side facing a point) and facing out, across, along, toward a point or
a bearing; `block` a line, column, wedge, vee, echelon or grid about a point; `offset` anchors
moved on a bearing (an existing scenario's entries rewritten with every key kept). `--jitter SD
--seed N` is fixed in the file and stated in its comment. `--help` has the rest.

Tried on Rorke's Drift (docs/43 §1.3; a scratch pack `1879` on 1863 by `tools/new-pack`; ground
only, nothing committed into a pack): the dossier's seven points read as written, the window
framed on the six near the post (the drift, fixed to 300 m and 1.2 km off, left out): 700 x 1000 m,
SRTM 1" S29E030, the OSM extract, cover and skeleton in 6 s. The museum node (n7201124054,
-28.35793, 30.53645) stands on building w216820655 (24 x 19 m; Chard's hospital 24 x 13 yd): the
hospital site, map [306-321, 663]; the store site is the dossier's "about 30 m ESE" (-28.3580,
30.5367, map [330, 655]): OSM names no church and the untagged w216820649 29 m east is only 13 x 7 m
(Chard's store 23 x 12 yd), so no building fixes it better than +-40 m. The 30 m ground shows: the
post on a low spur (26-28 m over the window's floor) falling 16 m in 250 m north to the river side;
along Chard's "south" taken as magnetic (about 153 deg true with the dossier's 25-30 deg W
declination) a bench 280-320 m out, 9 m above the post, before the Shiyane slope steepens (11-17 %,
+40 m in 450 m on 125 deg): the terrace the Zulu riflemen fired from; from it the line of the north
wall is 60 % in view at a standing eye, and the whole post from the dossier's due-south point even
prone. It cannot show the 1.5 m rock step under the north wall, the ledge and caves on the terrace
(a few metres), the dongas' banks or the garden wall (all under a cell: authored as walls or a
`height` formula on top), and the surface carries today's roofs (152 buildings mapped, the village
and the mission among them: SRTM is up to a roof's height high there; no wood is mapped, so no
canopy correction). Minutes: the pack 1 (new-pack 0.5 s), the window and skeleton 2 (a 6 s run),
reading the skeleton's feature lists for the two buildings 3, locate and Nominatim 1, profiles and
sight lines 5; `check-pack` of the scratch pack through the queue: see the K3 report.

Converted so far, each producing exactly the same runs as the Rust version it replaced
(`rb fingerprint --vs`, seeds 1-3, IDENTICAL):

| file | kind | shows |
|---|---|---|
| `data/eras/1944/scenarios/hedgerow.toml` | battle (attack) | height formula, vegetation, walls, two platoons, posture, the attack's end rules written out |
| `data/eras/1944/scenarios/bocage.toml` | battle (attack) | banks (earth + hedge walls), crops from a field formula with `floor` and `%`, a firing port at each man's place, gates cut after the ports |
| `data/eras/1944/scenarios/lanzerath.toml` | historical action | a platoon written out man by man in foxholes, briefed orders held back (`fire_at_will = false`), renamed table platoons of a custom quality, a second wave at 20 min (`at_s`) |
| `data/eras/1944/scenarios/brecourt.toml` | historical action | a zig-zag trench and men put on it (`on_trench`), gun and MG pits, teams and sections with their own quality, an attached MG section with a `--no-bar` variant, named points, an order sequence (move, then assault at 60 s) |
| `data/eras/1944/scenarios/cqb-pair-supported.toml` | close-combat exercise | a headquarters without men over a pair and an MG team, men alert from the start, facing `{ toward = ... }` |
| `data/eras/1944/scenarios/drill-squad-us.toml` | training-field drill | a lone squad in file, a timetable of formation changes, the drill's end rules |
| `data/eras/1916/scenarios/raid-1916.toml` | battle (raid) | night, wire with gaps, a box barrage with its lifts (`[[fire]]`), orders on a whistle code (`on_code`), orders to a table's squads, men added to a table's squad, the garrison placed man by man along the trench |
| `data/eras/napoleonic/scenarios/maida-1806.toml` | historical action | formed bodies in close order (line and column), wind, the built-in attack rules |

A migration check (a Rust scenario replaced by a file, before the Rust one is deleted) names
the converted scenario and runs it to its own end: `rb fingerprint --vs REF --scenario NAME
--limit 0`. The default comparison stops at 300 s, before most timetables (the squad drill's
formation changes at 330 and 450 s, Lanzerath's orders at 1200 s) have run, and is only the
quick check for routine edits. Over all scenarios, `rb fingerprint` reads each binary's list
with the runs' `--pack`/`--era`, prints the scenarios added and missing, and fails when one of
the reference's scenarios is missing (`--allow-missing NAME` for an intended removal). A
scenario file that does not parse is an error for every command, not a scenario left out.

The parser is in `crates/data/src/scenario.rs` (formulas: `crates/data/src/expr.rs`), the
builder in `crates/sim/src/scenario_data.rs`, and the formed-body drill in
`crates/sim/src/scenario_formed.rs`.

## 1. The loop

```
cp data/eras/1944/scenarios/hedgerow.toml data/eras/1944/scenarios/my-fight.toml   # start from the nearest one
$EDITOR data/eras/1944/scenarios/my-fight.toml
rb check-pack data/eras/1944                                   # milliseconds: every check, nothing run
rb run --pack data/eras/1944 --scenario my-fight --seed 1 --log           # read from disk: no rebuild
rb replay --pack data/eras/1944 --scenario my-fight --seed 1 --out out/my-fight.json
```

With other agents on the machine, run these through the queue (`tools/rbq run --with
data/eras/1944/scenarios/my-fight.toml -- check-pack data/eras/1944`, and so on: docs/08 §0).
`--pack DIR` reads the pack, scenario files included, from disk. A scenario file in that
directory takes the place of the built-in one with the same name, and a new file is listed
straight away. To view a replay, serve `render/` over HTTP, open `index.html` and drop the JSON
on it. Headless: `node tools/shot.mjs OUT.png 'index.html?replay=…&t=60'` (docs/08 §2 step 6).

A file in a built-in pack's directory is built in: `crates/harness/build.rs` embeds every
`*.toml` under `data/eras/<id>/` (but `drafts/`) in the `rb` binary, so there is no list to
edit (docs/06 §3.9). Editing the TOML reruns that script and rebuilds the `rb` crate (docs/08
§0). `tools/commit.sh`
runs `rb check-pack` on every pack you touched.

## 2. Template

The optional top-level `initial_positions` sets the scope of the initial position briefing.
The default `"organization"` gives each person the starting positions of everyone else
under the same organizational root. Use `"unit"` to limit the briefing to direct members of
that person's unit, or `"none"` when there was no shared briefing. People waiting for an
arrival cue neither give nor receive these positions. Later arrivals learn through normal
observations. The briefing leaves the roster, roles and starting orders alone. It gives
each person a memory at the starting time, with no automatic updates.
Use [`[[enemy_estimate]]`](#210-expecting-opposition) separately to give people
a broad expectation about the opposition before anyone has made contact.

Use `rb briefings --scenario NAME --seed 1 --compare` to find the first choice affected
by the scope. See [the paired exercises](60-briefings.md) for an example. Terrain is a
separate assumption. With `believed_maps = true` in `[map]`, everyone knows the starting
map, including openings placed during setup. People learn later edits independently.
A report can supply a description of a path while leaving the listener's own observations
unchanged. See the [map tests and assumptions](61-personal-maps.md). By default controllers
read current terrain.

Each file holds one scenario and its keys sit at the top level. Every table is checked for
unknown keys. Lengths are in metres, times in seconds, points are `[x, y]` with +y as north,
and every point must lie on the map.

```toml
# One line on what it is; sources; what was left out and why.
# name = "my-fight"          # default: the file name
order = 75                   # place in every list (any free number)
status = "wip"               # "wip": only by name until it is finished; default "ready"
initial_positions = "unit"   # organization (default) | unit | none
title = "Attack on a farm"
subtitle = "Normandy · June 1944"
section = "battle"           # history | battle | drill | cqb | other
group = ""                   # a sub-group within the section (viewer browser)
biome = "summer"             # the viewer's ground palette; omit for the era's default
summary = "One line for lists and the gallery"
wind = [3, 0]                # m/s; default [3, 0]
blank_fire = false           # training field: weapons fire, no round is resolved

[gallery]                    # rb gallery; all optional
limit_s = 1800
seeds = 1
# hz = 2

[map]
size_m = [600, 1600]         # width (x), depth (y)
cell_m = 4                   # grid spacing (4 is usual)
# believed_maps = true       # learn later edits by observation, keep reports separate
relief = "open_field"        # micro-relief: "open_field" (rb-core RELIEF_OPEN_FIELD) or metres; default none
# walls_block = false        # walls block movement by default: men route to gaps or climb, at the
                             # wall's own Wall::climb_s; false only with a reason (docs/36 §10):
# walls_block_reason = "a test bed: the bank is cover to fire over, not an obstacle"
hedge = "bocage"             # the wood in the hedges, which stops or turns rounds: trimmed | field | bocage (rb-core HedgeWood), or { kind = "field", stems_per_m2 = 12, stem_diam_m = 0.04, trunks_per_m2 = 0.03, trunk_diam_m = 0.3 }; default field
height = "0.004 * y + 0.8 * sin(x / 90) * cos(y / 130)"     # ground height formula, m; default level
# height_file = "terrain/valley-of-tears.toml"  # real elevation from a pack file (§3.1); `height`, if given, is added on top

[[map.vegetation]]           # later entries win where they overlap
label = "wood"
where = "y > 1450 || hypot(x - 140, y - 700) < 45"   # or polygon = [[x, y], ...] (holes = [[[x, y], ...]])
height_m = 15
extinction = 0.12            # 1/m: open 0, crops ~0.04, wood 0.12-0.15

[[map.wall]]
from = [150, 455]
to = [450, 455]
height_m = 1.0
thickness_m = 0.5
material = "stone"           # stone | brick | earth | timber | hedge (a bank: an earth wall and a hedge on the same line)

[[map.gap]]                  # gaps cut after every wall is placed
material = "hedge"
at = [[300, 900]]
width_m = 4

[[map.trench]]               # dug positions: trench (a trace), foxhole (at, overhead_cover_m), mg_pit, gun_pit (at)
trace = [[20, 600], [340, 600]]
# width_m = 1.2              # the cut's profile; defaults the fire trench of FM 5-15 (1.2 m wide, 1.5 m
# depth_m = 1.5              # deep, 0.3 m parapet, a fire step). A ditch a vehicle must cross: its
# parapet_m = 0.3            # width against the vehicle's trench_m (wider: the hull stops at the lip
# fire_step = true           # and its route goes round, docs/33 §8)

[[map.wire]]                 # a wire belt: slows movement, not sight or fire
from = [10, 650]
to = [350, 650]
depth_m = 8
pass_speed_mps = 0.05
gaps = [[120, 4]]            # (distance along the belt from `from`, width)

[[map.building]]             # a closed outline: walls with doors and windows (rb-core outline_walls), docs/36 §10
label = "store (OSM way ...)"
outline = [[310, 655], [334, 655], [334, 668], [310, 668]]   # 3 or more points; the last joins the first
height_m = 4                 # the walls' height (and the roof's eaves)
thickness_m = 0.5
material = "brick"           # stone (default) | brick | earth | timber
# roof = "thatch"            # tile (default) | thatch | timber | slate | iron | concrete | none: stops sight from above; thatch and timber burn (data only)
# front = [322, 640]         # doors on the face nearest this point (default: the longest face)
# doors = [[322, 655]]       # doors where the sources put them (then the rule adds none)
# openings = "sealed"        # or { door_w_m, door_per_m, window_w_m, window_every_m, sill_m } over [map.openings]
# loopholes = [[316, 668]]   # fire ports through full-height walls a man cannot pass
# loophole = { sill_m = 1.3, height_m = 0.3, width_m = 0.2 }   # their shape (defaults)

# [map.openings]             # every building's openings unless it says (defaults: a 1.0 m door per 40 m
# door_w_m = 1.0             # of outline, on the face toward `front`; 1.0 m windows every 4 m with a
# window_every_m = 4         # 0.9 m sill; grade D, docs/36 §5)

# [[map.loophole]]           # loopholes through any wall (a garden wall): at, sill_m, height_m, width_m
# at = [[150, 455], [156, 455]]

[[map.water]]                # men wade at its depth (rb-core wade_foot); docs/11 §2.6
label = "stream"
polygon = [[0, 800], [600, 790], [600, 806], [0, 816]]       # or where = "..." (no bank then)
depth_m = 0.9
# bank_m = 1.5               # the bank: earth walls along the polygon's edges, climbed as walls
# fords = [[300, 795]]       # gaps in the bank (ford_w_m, default 5); deeper than 1.5 m the water refuses
                             # men and vehicles but at a ford or a bridge (K6)

# [[map.bridge]]             # a deck over water: the banks and deep edges it crosses are cut its width,
# from = [300, 780]          # its cells are a road; from/to on dry ground (K6)
# to = [300, 830]
# width_m = 4                # default 4

# [[cue]]                    # a condition on the field (the end rules' after_s, near, clear, able_below,
# name = "enemy on the hill" # knocked_out; near/clear with at): brings units on, gives orders (§2.7)
# near = { side = "german", at = [300, 1100], within_m = 100 }

[[force]]                    # built in file order, all from one setup random stream
label = "US rifle platoon"
unit = "us_platoon"          # an organisation table [unit.<id>] of the pack; the side is its army's
# layout = "squad_file"      # its first squad alone, in file at 10 m (drills); default "platoon"
# frontage_m = 300           # needed by tables whose squads share a frontage (German platoon)
at = [300, 120]              # the platoon's centre (or the head of the file)
facing = "north"             # north | south | east | west, or degrees counter-clockwise from east
# quality = "veteran"        # trained | green | veteran: replaces the run's --quality for this force
# posture = "kneeling"       # after building: every man's posture
# load = "approach"          # fighting (default) | approach: the men carry the approach-march load too (§2.5)
# squad_formation = "wedge"  # after building: its squads' formation
# y_max = 451                # after building: x_min, x_max, y_min, y_max keep men on their side of a wall
order = { task = "assault", obj = [300, 1100] }
# arrive_s = 3540            # not on the field until then (or arrive_on = "<cue>"): enters where `at`
                             # puts it, holding its orders (§2.7); also on [[platform]]

[[force]]
unit = "german_platoon"
at = [300, 1106]
facing = "south"
frontage_m = 360
posture = "kneeling"
order = { task = "defend" }  # pos and facing default to the force's own

[outcome]
kind = "attack"              # attack | meeting | exercise | raid
attacker = "us"              # an army of pack.toml `sides`, or its index
objective = [300, 1100]
# No [[outcome.end]]: the built-in rules of `kind` (§4).
```

### Fitting a platoon on a narrow front

For a `[[force]]` or `[[force.subunit]]` that uses a platoon table with its squads
in line or skirmish formation, set `layout = "frontage"` and a positive
`frontage_m` to give each squad an equal strip. Each man gets a place in that
strip. The builder shortens the table interval only when necessary and limits
random scatter across the line to a third of one place each way. Scatter in
depth, headquarters positions and individually placed soldiers stay as written.
Check that the chosen frontage can physically accommodate the full roster.

At [Lanzerath](lanzerath-farms.md), for example, three ten-man squads share
140 metres, giving each man 4.67 metres. With the default `layout = "platoon"`
only the squad centres would follow that spacing. The six-metre interval
inside each squad would send the end men into the next squad's strip.
The layout applies during deployment. Orders and movement still govern
how the line changes during the run.

### Locating a battle in the catalogue

A pack can name a particular army that fought in one battle. Set
`side_names = ["Union", "Confederate"]` at the top of a different scenario
to give one display name per side, in the order from `pack.toml`. This leaves
the army identifiers, equipment, clothing and behaviour unchanged. State
any such substitutions in the scope.

Use an optional `[site]` in the scenario file for the historical atlas.
The gallery and live simulator read the same data. Give the date of the
local action, even if the wider battle took several days. The pin is a place
to start exploring. It does not set map coordinates, sun or force positions.

```toml
[site]
date = 18630703
name = "Gettysburg"
region = "Pennsylvania"
lat = 39.812
lon = -77.236
campaign = "American Civil War"
source = "https://www.nps.gov/gett/learn/historyculture/index.htm"
scope = "A short section of the final approach to Cemetery Ridge. Artillery is omitted."
```

Dates are integers in YYYYMMDD form. Use signed decimal degrees and an HTTPS
link to an account of the action. Keep the campaign spelling consistent
across related actions. Use `status = "wip"` at the top of a first pass and
state the principal estimates and omissions. A place on the atlas carries
no implication of historical validation.

### Formed bodies and orders

A formed body (close order, `[formed.<id>]` of the pack) takes the place of `unit`:

```toml
[[force]]
formed = "leger_battalion"
# name = "Right wing"        # optional unit name, also used on its companies
# companies = 4              # how many (default all)
per_row = 2                  # companies abreast: 2 = column of divisions; default all (in line)
at = [400, 400]              # front centre
facing = "south"
order = { task = "assault", to_y = 110 }   # each company straight on to the line y = 110 (or to_x); or obj
```

A timetable is a list of orders that are all known from the start, each one in force from its
time (the drills use it). It replaces `order`:

```toml
[[force.timetable]]
at_s = 0
task = "move"
to = [300, 1100]
formation = "file"           # column | file | wedge | line | skirmish
pace = "walk"                # crawl | walk | quick | rush; default walk

[[force.timetable]]
at_s = 240
task = "halt"
```

Tasks and their fields: `move` (to, formation, pace), `halt`, `defend` (pos, facing; default
the force's), `assault` (obj; formed bodies also to_x / to_y), `support_by_fire` (pos,
target), `suppress` (target), `withdraw` (to), `rally` (at). Every order also takes
`fire_at_will` (default true), and any trigger (`at_s`, `on_code`, `on_line` or `on_cue`, §2.7).

### 2.1 Units written out man by man

When no organisation table fits (a single team, a squad of picked men, a gun battery, a
platoon whose men each have a foxhole), write the unit out. A force with `side` and `name`
instead of `unit` is such a unit; its men are `[[force.man]]` and its sub-units
`[[force.subunit]]`, which nest (`[[force.subunit.subunit]]`, `[[force.subunit.man]]`). A
sub-unit may also be a table's platoon (`unit = "us_platoon"`, `at`, `facing`), which gives a
company of platoons; written-out sub-units under a table force are attached weapons (an MG
section, a mortar team).

```toml
[points]                     # named points: any point may be written as its name
entry = [125, 296.6]

[[force]]
label = "E Co. (Winters)"
side = "us"                  # an army of pack.toml `sides`, or its index
name = "E Co. (Winters)"     # the unit's name (shown in logs and the viewer)
echelon = "platoon"          # team | squad | platoon | company | battalion (default platoon, sub-units default squad)
# formation = "wedge"        # the unit's formation; default wedge
# interval_m = 10            # default 10
at = [92, 228]               # the force's place: default for its orders' places
facing = "north"             # also degrees, { rad = -1.77 } or { toward = [x, y] } (from `at`)
quality = { hold_mrad = 0.75, training_months = 20, proficiency = 0.75, cohesion = 0.8 }   # or a preset name
posture = "kneeling"         # every man of the force, sub-units included
# briefed = true             # every man holds the unit's orders from the start, not only its leader

[[force.man]]                # built in file order: the unit, its men, then its sub-units
role = "PlatoonLeader"       # a role of org/roles.toml (PlatoonLeader, SquadLeader, Rifleman, MgGunner, ...)
weapon = "M1 rifle"          # a weapon of the pack's catalogue
spare = 150                  # rounds besides the loaded magazine; default 0
grenades = 4                 # default 0
at = [92, 228]
# facing = ...               # default the unit's
# posture = "prone"          # this man's own (after the force's)
# on_trench = "battery trench"   # y put on that trench's centre line at x (a labelled map.trench)
# foxhole_cover_m = 0.3      # his own foxhole at his place, with that overhead cover
# jitter_m = 1.0             # a random offset drawn from the setup stream (sd per axis)
# jitter_scale = 0.3         # ... times this
# unless = "no_bar"          # left out under that variant flag (`only`: present only under it)
# alert_toward = [80, 80]    # alert from the start: fire heard from there a few seconds ago

[[force.subunit]]
name = "MG section"
formation = "line"
# at, facing, quality: default the parent's
briefed = true
order = { task = "support_by_fire", pos = [175, 78.6], target = [145, 296.2] }

[[force.subunit.man]]
role = "MgGunner"
weapon = "M1919A4"
spare = 750
at = [169, 77.5]
```

A table force can be changed after it is built: `name` and `squad_prefix` rename it and its
squads, `[[force.man]]` with `squad = 3` adds men to its third squad (no `squad`: to its
headquarters), `place = [[x, y], ...]` (with `place_on_trench`) and `place_postures` give its
men, in build order, new places and postures, and `ports = { material = "hedge", y = 100,
width_m = 1.2 }` cuts a firing port through the wall at each man's place (a `[[map.gap]]` with
`after_ports = true` is cut after the ports, as gates were in bocage). `commands = false`: the
unit's leader makes no plan for its sub-units, which keep it as their parent (his whistle
codes reach them) and take their orders from the file.

### 2.2 Orders, phases and triggers

Each unit (force, sub-unit, or a table's squad through `[[force.squad]] squad = N`) has a list
of orders, all known from the start, each with its trigger:

```toml
[[force.subunit.orders]]     # (or a single order = { ... })
task = "move"
to = "assault_position"
formation = "column"
pace = "quick"

[[force.subunit.orders]]
task = "assault"
obj = "entry"
at_s = 60                    # in force from 60 s (default: at once)
# via = [[150, 600], "ford"] # move, assault, withdraw: passed in order first (K6; docs/11 §7)

[[force.squad.orders]]
task = "withdraw"
to = [150, 40]
on_code = "FallBack"         # when the side's whistle code for that command is heard
# id = 3102, issued_s = 2    # order id and time of issue (default 1000 × (k + 1) + unit index, and k)
```

A superior's word to formed bodies: a written-out force (an officer over battalions, with no men
of the ranks) holding `task = "word"` with `word` one of `halt`, `forward`, `form`, `line`,
`square` gives that word of the close-order drill by voice to the units under him, once, when its
trigger is met (rb-core `Task::Word`, rb-doctrine `close_order::superior`). A formed body is put
under him with `under = "<his force's label>"` on the formed force: its staff becomes a sub-unit
of his unit and he is its commanding officer's superior (Quatre Bras: the Prince of Orange's
"form line" to the 69th, docs/22 §6). A commanding officer holds a superior's `line` as an order
to stand in line until he judges horse too close.

`on_code` takes a command of the side's signal plan (`GetDown`, `FollowMe`, `OpenFire`,
`CeaseFire`, `Advance`, `FallBack`, `Rally`, `ShiftFire`, `OnMe`, `Halt`, `Forward`): a code
word or whistle signal heard by the unit. A leader holding a timetabled `withdraw` signals it
(the raid commander). The timetable (`[[force.timetable]]`) remains for drills.

### 2.3 Trenches, world settings and scripted fire

```toml
light = "dark_night"         # day | moon | dark_night (rb-senses LIGHT_*) or a level in [0, 1]
# ambient_db = 40            # ambient noise, dB
sun = { lat = 33.16, lon = 35.79, date = "1973-10-09", time = "13:00", utc_offset_h = 2, north_deg = 0 }
                             # top-level: the sun of the place and day (see below); absent: none

[light_change]               # dawn or dusk (docs/23): from `light` to `to`, log-linearly
to = "day"                   # day | moon | dark_night or a level in [0, 1]
from_s = 0
to_s = 900                   # civil twilight is ~30-40 min at mid-latitudes

[weather]                    # docs/23; absent: no rain, normal ground (nothing changes)
rain_mm_h = 4.0              # rain rate: flintlock misfires (~1 in 3 at 4 mm/h), rain noise added to ambient_db
ground = "wet"               # normal | dusty (vehicles raise dust) | wet (foot x0.9) | mud (foot x0.65)
# visibility_m = 300         # fog, mist, haze, dust: Koschmieder visibility, m; absent: clear air
# obscurant = "fog"          # haze | fog | dense_fog | rain | snow | dust | smoke; default fog under 1 km, else haze (WMO)
# sgr = 3                    # sky-to-ground ratio (V&J 2004 Table 8.1); default the senses' 3

[[map.trench]]
label = "German front trench"
zigzag = { from = [40, 300], to = [320, 300], legs = 28, swing_m = 1.5 }   # or trace = [[x, y], ...]

[[fire]]                     # area fire to a timetable (rb-core AreaFire): a barrage, a box, its lift
by = "Raiding party"         # the force whose leader fires it (label or 1-based index)
munition = "18-pdr HE"       # an area-fire munition of the pack (a smoke round, e.g. "81 mm WP M57", lays smoke where it lands)
from = [110, 300]
to = [255, 300]
start_s = 180
end_s = 240
rounds_per_min = 16
sd_along_m = 5               # 1-sd error of the fall along the line and across it
sd_across_m = 20

[[smoke]]                    # a smoke cloud on the field
kind = "hc"                  # hc | wp | nb39
at = [200, 300]
sigma_m = 15
height_m = 8
centre_depth = 4             # optical depth through the centre (3 or more is opaque)
emit_until_s = 600
# born_s = 0

[[flare]]                    # an illuminating flare
by = "Garrison"
at = [180, 260]
from_s = 300
until_s = 340
radius_m = 120
level = 0.2
```

`sun` places the sun (rb-core `sun::Sun`, the NOAA solar position algorithm): `lat` and `lon` in
degrees (north and east positive), `date` as `"YYYY-MM-DD"`, `time` the local clock time at the
scenario's t = 0 (`"HH:MM"` or `"HH:MM:SS"`), `utc_offset_h` the clock's offset from UT in hours
(the zone in force that day, summer time included; default 0), and `north_deg` the map bearing of
true north, degrees clockwise from map +y (default 0: +y is north, +x east). The sun then moves
with the clock through the run. It gives glare: a man or a crew looking toward a low sun finds a
target within ~10-20° of it much less readily (up to 70 % less with the naked eye, 50 % through
sights and periscopes buttoned up; rb-senses `SUN_GLARE_*`), and a little more readily (up to
+15 %, `SUN_FRONT_LIT`) with the low sun behind him lighting the target; a sun high in the sky or
below the horizon changes nothing. It does not set the light level: `light` and `light_change`
still do (a dawn or dusk attack sets both). The replay carries it (`meta.sun`) and the viewer
lights the scene from it.

Dug positions (`trench`, `foxhole`, `mg_pit`, `gun_pit`) are dug in the order their keys
first appear in the file; a pit can sit on a trench (`on_trench = "label"`, as `at`'s y).

### 2.4 Wire, mines and engineers (docs/20)

```toml
crossing = { from = [0, 190], to = [400, 190], side = "us", share = 0.5 }   # top-level: the side's
                             # men past this line (to its left, looking from `from` to `to`) are
                             # counted; `crossed_s` is when `share` of them first were

[[map.wire]]
kind = "double_apron"        # a kind of the pack's engineering.toml: depth, crossing time, catching,
                             # cutting; depth_m / pass_speed_mps default to the kind's.
                             # Set believed_maps explicitly in [map] to use personal maps.
from = [0, 84]
to = [400, 84]

[[minefield]]                # top-level, laid at setup from its own random stream
label = "slope west of the fold"
from = [40, 280]             # the strip's centre line
to = [178, 280]
depth_m = 60                 # across it
side = "german"              # whose field (his men know it)
marked = true                # warning signs: read by others within 60 m in sight
# known = true               # briefed to the other sides from the start
# surface = true             # laid on top of the ground: the mines are seen within 40 m in sight
# row = true                 # strung evenly along from-to (a necklace), not scattered in the strip
mines = [{ type = "S-mine 35", count = 120 }, { type = "Schu-mine 42", count = 60 }]

[[force.man]]
role = "Engineer"            # the pack's engineer role (billet trait `engineer`)
tools = { "Bangalore torpedo" = 1, "wire cutters" = 1 }   # tools of the pack; their mass is carried
```

The `believed_maps` option in `[map]` is independent of the kinds of features on it.

### 2.5 What the men carry: `load`

A force's `load` says which of the pack's loads (`[load]`, docs/19) every man of it carries:
`"fighting"` (the default: clothing and equipment of the fighting load, his role's kit, weapon,
ammunition, grenades) or `"approach"` (the same with `load.approach_kg` on top: pack, blanket
roll, rations; a unit on the march, not one stripped for the assault). It changes his carried
mass, so his walking and running energy, endurance and the march rate (docs/19); nothing else.

- **Two cases.** `drill-march-us` and `drill-march-ger`: a platoon marching 8 km in column on
  the training field with the approach load, measured against FM 21-18's march rate. A battle
  whose attackers arrive straight off the line of march and fight with their packs on (they
  dropped them at the assault position in most accounts, so most battles leave the default).
- **Invalid input.** `load = "marching"`: `force[1].load: "marching": fighting (stripped for the
  fight, the default) or approach (the approach-march load on top)`.
- **One implementation.** Both values go through the one person builder (rb-sim
  `Builder::person`, its `approach_load`), set for each force before its men are built; a pack
  without `load.approach_kg` gives them nothing extra. Vehicle crews (`[[platform]]`) always
  carry the fighting load.

### 2.6 Ground the sources describe: buildings, water, ditches, fog (K4)

Every key below is optional and new; a file without them is built as before (docs/36 §10 has
the rules, rb-core the code).

- **Walls block** unless the file says `walls_block = false` with `walls_block_reason`. What a
  man or a vehicle can cross is the wall's own data: material, height, thickness (docs/36 §1, §10).
- **Areas as polygons**: `polygon = [[x, y], ...]` (and `holes`) in place of `where` on
  `[[map.vegetation]]` and `[[map.water]]`. A polygon costs its bounding box, not the whole map.
- **Buildings** (`[[map.building]]`): `outline`, `height_m`, `thickness_m`, `material`; the
  openings rule (`[map.openings]`, a building's `openings`, `"sealed"`), `doors` at points of the
  outline, `front`; `loopholes` (fire ports a man cannot pass, shape `loophole = { sill_m,
  height_m, width_m }`, defaults 1.3, 0.3, 0.2 m) and `[[map.loophole]]` for any wall; `roof`.
  Errors: an outline under 3 points; a door or loophole more than 1 m off the outline or on a
  lowered piece (a window); a loophole wider than 0.59 m ("a hole a man can pass is a window or
  a door"). Test scene: `drill-kit-ground` (1944, wip); unit test
  `buildings_water_trench_and_weather` (rb-data).
- **Barricades** are walls: `material = "earth"` for sandbags (and, grade D, bags of grain),
  `"timber"` for boxes, carts, logs; `thickness_m` as built. The cover law reads both (docs/40).
- **Water** (`[[map.water]]`): `depth_m` (men wade: 0.72 of their pace at knee depth, half at
  0.9 m, a quarter at 1.3 m, swimming past 1.5 m; rb-core `WADE_FOOT`), `bank_m` (earth walls along
  the polygon's edges: climbed, and cover to a man below them), `fords` (gaps in the bank,
  `ford_w_m` 5 m). Sight and fire pass over the water.
- **A ditch or a trench's profile**: `[[map.trench]] width_m`, `depth_m`, `parapet_m`,
  `fire_step`. A cut wider than a vehicle's `trench_m` stops the hull at the lip; its route
  goes round (docs/33 §8).
- **Fog, mist, dust**: `[weather] visibility_m` (Koschmieder), `obscurant` (default fog under
  1 km, haze above), `sgr`. Read by rb-senses' atmosphere (docs/37; until O1 wires it the
  pack's interim `WEATHER_VIS_M` still applies: see docs/36 §10). Ambient noise is the
  top-level `ambient_db` (already read; rain adds its own noise).

**Added by K6 (2026-12-13).**
- **Water that refuses a man.** A `[[map.water]]` deeper than `REFUSE_FOOT_M` (1.5 m: past the
  end of `WADE_FOOT` a man in fighting order would have to swim; grade C, FM 21-75 and FM 90-13:
  men ford to chest depth with weapons held up) has its polygon's edges drawn as
  `Material::Water`: a line of no height that sight and fire pass over and that no man
  (`Wall::climb_s` none) and no hull (`platform_route::wall_pass` Block: no platform states a
  fording depth yet) crosses. `fords` cut it as they cut a bank; a ford's own shallow water is a
  second, shallower `[[map.water]]` drawn over it (later entries win). Shallower water is as
  before. Errors: deep water given by `where` ("need a polygon").
- **Bridges** (`[[map.bridge]]`: `from`, `to` the deck's ends on dry ground, `width_m` default 4):
  every bank and deep-water edge the deck's centre line crosses is cut the deck's width, and the
  cells under the deck are a road; over deep water the deck has sides (two water edges along it,
  so a man on it does not step off). Sight and fire pass over it as over the water. Error: a deck
  that crosses no bank and no deep edge. Seen in drill-kit-ground (seed 1): nobody is ever in
  the canal off the deck, but a squad in file takes the default 4 m deck slowly, 4 of 12 across
  by 1500 s (not read further: the men's crowding at a gap, docs/29 §9, is the first suspect).
- **Loopholes are read by the senses and the fire model** (rb-senses `Clearance::sight`, rb-effects
  `first_crossing`; docs/36 §10's lines): a man behind a loophole sees and fires through its arc,
  a man outside sees him only along lines through the hole, and a round that misses the hole meets
  the wall's material. Roofs stop the senses' sight from above as they did `Terrain::sight`.
  Test scenes: `drill-kit-ground` (the canal and its bridge), `drill-kit-loophole`.

**What Bénouville's file should say now (a diff for its builder, E13; the frozen file is not
edited).** The canal: drop the 3.2 m trough from `height` and the 26 `[[map.wall]]` pieces
labelled "canal ... unclimbable wall in the bed"; replace the OSM water's `[[map.vegetation]]`
(`ground = 0.05`) by
```toml
[[map.water]]
label = "Caen canal (OSM, modern width, D)"
polygon = [...]              # the OSM ring tools/osm-crop holds (it writes where = today)
depth_m = 3.0                # the canal's draught (D: the dossier gives none; any value over 1.5 m says the same)

[[map.bridge]]
label = "the canal bridge (OSM way 30319467)"
from = "bridge_e"            # the deck's ends must be on dry ground beyond the water's polygon:
to = "bridge_w"              # extend them along the deck if the OSM ring reaches them (tools/site)
width_m = 6                  # D: a road bridge of two lanes
```
and the same for the river Orne if it is ever in the window. The vehicles and 17 Platoon:
`arrive_s = 3540` (and 3546, 3552) on each `[[platform]]` in place of the held `halt` with
`fire_at_will = false` (their `move` orders keep their times: at 3540 they enter at `at` with
the move in force); 17 Pln `arrive_s = 900` with its `move` to the PIAT position as its first
order (no `halt`); the later glider loads (92 at 60 s, 93 at 90 s) `arrive_s = 60` / `90` in
place of `halt` + `at_s`, if the builder wants the loads not to exist before they land. Shown on
a copy (§2.7): the three H39s are nowhere on the field before 3540 s.

### 2.7 Arrivals and cues (K6)

A unit, a vehicle or a formed body that is not on the ground at the start says so on its
`[[force]]` or `[[platform]]`:

```toml
arrive_s = 3540              # seconds after the start (> 0)
# arrive_on = "mora on the hill"   # or when a [[cue]] is met (not both)
```

It is built where the file puts it (its `at`, its formation, its `place`s), then held off the field
(rb-core `arrival::HOLD_OFFSET_M`, 50 km beyond the map in x and y: past every sense and weapon;
its men neither perceive nor decide). At its time or cue it is put back exactly where it was built,
in one tick, holding its orders: an order without a trigger is in force at once; `at_s` times stay
times from the start. To enter at an edge, put `at` at the edge (`rb check-pack` warns of men placed
off the map, counting a waiting man at the place he enters). Its side's count of men includes it
before it arrives (a unit on its way is part of its side's strength: `able_below` reads it);
`near` and `clear` never see it. A sub-unit that comes later is written as a force of its own.

A **cue** is a condition on the field, checked by the umpire every tick and latched once met:

```toml
[[cue]]
name = "mora on the hill"
near = { side = "spartan", at = "hill", within_m = 150 }   # at least 1 able man (at_least = N)
# clear = { side, within_m, at }; after_s = T; able_below = { side, share }; knocked_out = { side, at_least }
```

All its conditions must hold (they are the end rules' conditions, §4; `near` and `clear` need
their `at`). An order with `on_cue = "<name>"` is given when the cue is met: issued then, so it is
the latest in force (a reserve sent in, a garrison told to fall back), held by the unit's leader
or, briefed, by all its men. A cue is the record's ("the cavalry came up after the second sally",
"Callias advanced when the mora was on the hill"): what the unit does with its order is its
doctrine's. It is not a trigger on what the unit itself sees (that is `on_line`, §2.2, or a
belief rule of the doctrine).

**Conditions read from the event log (K7, 2026-12-13)**, latched once seen, for cues only (not
end rules):

```toml
fired_on = { side = "british", at = "battery", within_m = 60 }   # a shot of the side (a man's or a vehicle's) aimed within the circle
breached = { at = "casemate 1", within_m = 5 }                  # a wall there breached or brought down (WallDamaged, state breached or more)
```

Not built: `signal = { side, code }` (a code is a number of the side's signal plan, and its
sending is not yet an event of its own), and `breached` on wire (a lane cut in a belt is the
engineers' log, not a `WallDamaged`). Errors: no `at`; `within_m` not over 0. Tests:
`arrivals_and_cues` (rb-data), `a_cue_is_met_by_the_first_shot_aimed_into_its_circle` (rb-sim).

- **Errors**: `arrive_s` not over 0; `arrive_s` with `arrive_on`; an unknown cue name in
  `arrive_on` or `on_cue`; a cue with no condition, a second cue of the same name, `near` or
  `clear` without `at`.
- **One implementation**: rb-data `scenario` (`ArriveDef`, `CueDef`, `TriggerDef::Cue`), rb-sim
  `scenario_data` (cues resolved, men held last), rb-core `arrival` (`Arrivals`, `Cue::holds`),
  rb-sim kernel `arrival.rs` (every tick, only when the file has cues) and one line in the
  kernel's schedule (a waiting man is inactive). A file without these keys builds and runs as
  before (identity: docs/36 §13).
- **Test scene**: `drill-kit-arrival` (1944, wip): a German squad enters at 90 s and attacks; the
  US squad's withdrawal is given when the first German is within 100 m (unit tests
  `arrivals_and_cues`, rb-data; `arrival_at_a_time_and_an_order_on_a_cue`, rb-sim).
- **What it does not do**: an arrival spread over time (gliders landing over 90 s are three forces
  with three times); entry by a road or a column filing on from the edge (the whole body appears at
  once in its formation); a signal heard (`on_code`) as the cue of an arrival (a unit off the field
  hears nothing; a cue on a code given by anyone of a side is small: a `signal = "FallBack"` cue
  read from the event log); a unit leaving the field (below, §7).

### 2.8 Practice air ambulance

The [airlift drill](../data/eras/1944/scenarios/drill-airlift.toml) adds an optional
`[casualty_transfer.airlift]` table to a two-bearer litter exercise. Copy that file
to preserve the level field, straight northbound course and handle spacing. The
objective marks the litter handover. The helicopter pad is 3.6 m west of that
point. Leave room for the 6.5 m radius pad and the local track. The parser checks
the timings and assignments. The author is responsible for terrain and clearance.

All seven keys are required. `request_s` is absolute scenario time. `travel_s`
applies to each off-site leg. `load_s` is the uninterrupted loading interval.
`delay_s` postpones dispatch. `turnaround_s` starts at hospital receipt. Times
are finite nonnegative seconds, with positive travel, loading and delay durations.
`cancel_probability` and `delay_probability` are mutually exclusive shares of
requests and must sum to at most one. See the [exercise notes](63-air-ambulance.md)
for the remaining authored timings and the effect on the end rule.

### 2.9 Training grounds

Copy a [shuttle](../data/eras/1944/scenarios/drill-ground-shuttle.toml),
[relay](../data/eras/1944/scenarios/drill-ground-relay.toml) or
[dispatch](../data/eras/1944/scenarios/drill-ground-dispatch.toml) file. These
are unarmed exercises. The existing roster reader requires equipment entries.
Setup clears them before the first tick. Use two written-out teams on the
same side, present from the start. Keep the participant order fixed. Omit
position overrides, jitter, conditional membership and subunits.

Set the top-level `course` before any tables. The objective y coordinate gives
the north end of the lanes. The author supplies level, unobstructed ground.
Leave more than 3 m between parallel lanes.

| Course | First team | Second team |
|---|---|---|
| `shuttle` | One runner 20 m south of the turn | Same |
| `pack` | Same course with 12 kg extra | Same |
| `relay` | Three runners 48, 32 and 16 m south of the finish | Same |
| `dispatch` | The three people and flight from §2.8 | Two runners 32 and 16 m south of the finish |

In both relays the second runner starts 0.9 m east of the first runner's
line so they can stand together. The third returns to the first x coordinate.
Each runs straight north. Each pair must stop on their respective marks within
0.45 m for one continuous second. In dispatch the request is released at the
later of `request_s` and the card finish. Keep the exercise completion and
time limit rules in the examples. The former also requires all cards home
and, in dispatch, hospital receipt.

The controller receives a local briefing. `--variant emergency` gives each
runner the instruction to wait for green. `--variant paint` independently
enables a three-second hold at each amber crossing. These flags have no
course effect outside these exercises. See the [protocol and recorded
runs](research/grounds/README.md).

### 2.10 Expecting opposition

The optional `[[enemy_estimate]]` table gives a side one direction to watch.
For example, both El Firdan variants give the Israeli crews the same warning
even though the weapons facing them differ.

```toml
[[enemy_estimate]]
side = "israel"
bearing_deg = 180           # map west
kind = "resistance"         # resistance | infantry | armour
confidence = "possible"     # possible | likely
audience = "everyone"       # everyone (default) | leadership
```

Use at most one table per side. The same sector goes to everyone present on
that side at setup, including vehicle crews. Use `leadership` to brief only
the starting unit leaders. Later arrivals miss the briefing. Give a fixed
angle in [−360°, 360°], counterclockwise from map +x. The engine rounds to
the nearest 22.5°. The table accepts no target, position, range, count or
trigger. Document the evidence and any assumptions about who was told.

Without a briefing, an immediate order already held by a person can suggest
resistance in the direction of defence, assault, suppression or supporting
fire. A move alone supplies no such hint. Later, a change of active order
can revise the guess. A briefing takes priority while it retains weight.

The [search model](../crates/core/src/belief/expectation.rs) starts with
attention weights of 0.26 for an inference, 0.38 for possible opposition
and 0.62 for likely opposition. These are assumptions about attention.
They give no probability of finding an enemy. Weight falls linearly towards
zero over 1,200 s. Below 0.15 the hint lapses.

At weight `w`, free visual search scales the detection rate by
`1 + 0.4 × w × cos(angle from the expected direction)`. For example,
a fresh “possible” briefing raises the search rate straight ahead in
that sector by 15.2% and reduces it in the opposite direction by 15.2%.
Near-field reflexes, field of view and identification stay unchanged.
An assigned watch, recent warning or visible active enemy takes precedence.
For crews whose doctrine allows observation halts, an explicit briefing
still weighted at least 0.5 can also prompt those halts on an open advance
within about 45° of the stated direction. It cannot interrupt a column,
a route through a defile, an urgent move-up or a continuous assault.
A weaker inference or a “possible” warning only reallocates search effort.

## 3. Formulas

`height` and each vegetation `where` are formulas in `x` and `y`, evaluated at every grid
node. The operators are `+ - * / %` and `a^n` (an integer power, binding tighter than unary
minus, so `-a^2` means `-(a^2)`). Comparisons are `< <= > >= == !=`, logic is `&& || !`, and
`pi` is available. The functions are `sin cos tan exp ln sqrt abs floor ceil` and
`min max hypot atan2`. Some common shapes:

| shape | formula |
|---|---|
| ridge along x at y = 380, 7 m high, ~90 m wide | `7 * exp(-((y - 380) / 90)^2)` |
| steady rise northward | `0.006 * y` |
| rolling ground | `1.5 * sin(x / 120) * cos(y / 210)` |
| band across the map | `620 <= y && y < 820` |
| round copse | `hypot(x - 330, y - 330) < 45` |
| rectangle | `80 <= x && x < 160 && 880 <= y && y < 960` |

A formula is evaluated exactly as written, using Rust's `f64` operations. A formula copied from
a Rust builder with the same grouping therefore gives the same bits, which is how
hedgerow was proved identical. Grouping matters to the last bit: `1.5 * (a * b)` and
`1.5 * a * b` round differently. Vegetation numbers are rounded once, straight to `f32`, the same
way a Rust `f32` literal is.

### 3.1 Real elevation: `height_file`

`[map] height_file = "terrain/<name>.toml"` names an elevation file of the pack (a path
relative to the pack directory, under `terrain/`). Each grid node takes the file's height there,
interpolated bilinearly between the four samples around it; a `height` formula, if the map also
has one, is added on top, so authored berms, ditches or tank ramps can be layered on the real
ground. The file is TOML (text, embedded in `rb` like every pack file and part of the pack's
hash, but not merged into the pack's tables):

```toml
# source, crop and projection notes as comments
origin = [0, 0]      # m, map frame (x east, y north): where sample (0, 0) lies
cell_m = 30          # sample spacing, m
nx = 235             # samples per row, west to east
ny = 235             # rows, south to north
z0 = 0               # m added to every sample (optional)
z_ref_m = 912.0      # provenance only: what was subtracted from the source heights
heights = [          # nx * ny values, row-major from the south-west corner
  12.3, 12.9, ...,   # row 0 (southmost)
  ...
]
```

The samples must cover the whole map (`origin` at or west/south of [0, 0], the far corner at
or beyond `size_m`; outside them the edge value is used for the few nodes past `size_m`).
Sizes, numbers and coverage are checked when the pack loads, with the file and row named.
`tools/dem-crop` cuts such a file from SRTM tiles (`.hgt`/`.hgt.gz`, 1 or 3 arc-seconds; `--fetch`
downloads the ones the window needs) at a centre latitude/longitude, size, rotation and spacing;
`python3 -I tools/dem-crop --help`. `tools/site` reads the same file (sight, crest, dead ground,
profiles; carrying a layout into its frame), and `tools/osm-crop` writes land cover for the
same window (§0).
**Woods counted twice: `dem-crop --canopy`.** Outside the United States the tiles are SRTM, the
C-band radar surface, which stops part of the way into a canopy; the map's woods then add their
own `height_m` on top. Measured against a bare-earth model (the NRW DGM1, dl-de/zero, through its
WCS; `tools/canopy-check` reproduces it): under the mapped woods of a 2 x 2.4 km window at
Kommerscheidt the surface stands +7.8 m (median, rms 9.6) above the ground, at Germeter in the
Hürtgen forest (2 x 2 km, held out) +9.1 m; open ground agrees to 1.3-1.7 m rms. `--canopy
EXTRACT.osm` lowers every sample under a wood of the extract (natural=wood, landuse=forest) by
8 m (fitted at Kommerscheidt; `--canopy-height` for a source's figure: the Mark I's wood,
docs/33, 12-17 m), ramped from half at the edge to the whole 30 m in: after it the error under
woods is +0.4 m (rms 5.3) at Kommerscheidt and +2.0 m (rms 5.2) at Germeter. A wood's own edge
step (`--canopy-method edge`) came out 0.7-6.8 m and interpolation from the open ground (`fill`)
fails in wooded valleys (rms 15-29 m in the Kall gorge). The header names the woods and samples
corrected, grade D; `--canopy-png` draws before, after and the difference. Not corrected:
unmapped woods, hedgerows, buildings, and woods that were not there at the date. The AWS bucket
offers no SRTM for the US to compare (its US tiles are NED). A bare-earth model is better where
one exists: national DTMs (NRW, IGN RGE ALTI: open licences) or FABDEM (global, but CC BY-NC-SA,
non-commercial: not used here; the user's call).

A new file is embedded by being in the pack's directory (`crates/harness/build.rs`).

## 4. End conditions

`kind` names the built-in rules (`crate::outcome`, crates/sim/src/lib.rs):
- **attack**: the attacker or the defender is broken (fewer than 1 in 4 able). The attacker
  takes the objective with 4 or more able men within 60 m and no defender within 120 m. At the
  time limit the defender has held if any of his men is within 150 m, otherwise the result is
  a time limit.
- **meeting**: broken sides, then the time limit.
- **exercise**: with no enemy (a drill), the run ends once the unit is at rest after 30 s,
  with no timetable order still to come and, for a `drill-*`, men within 25 m of the
  objective. With an enemy, it ends when one side has no able man.
- **raid**: the withdrawal time (the latest time in the attacker's timetable) has come and
  no able raider is within 120 m of the objective.

To name your own rules, list `[[outcome.end]]` entries. They are checked in order and the
first one whose conditions all hold ends the run with its `result`. The results are
`attacker_took_objective`, `defender_held`, `attacker_broken`, `defender_broken`,
`time_limit` and `withdrew`. One entry must have only `time_up = true`, so that the run ends at
the time limit.

| condition | holds when |
|---|---|
| `time_up = true` | the run's time limit (`--limit`, default 1800 s) is reached |
| `after_s = T` | t ≥ T |
| `able_below = { side, share }` | fewer than `share` of the side's men are able (not hit, not broken) |
| `near = { side, within_m, at_least = 1, at = objective }` | at least that many able men of the side are within the distance |
| `clear = { side, within_m, at = objective }` | no able man of the side is within the distance |
| `vehicles_near = { side, within_m, at_least = 1 }` | at least that many platforms of the side within the distance of the objective are still in action, excluding range targets |
| `vehicles_clear = { side, within_m }` | no platform of the side within the distance of the objective is still in action, excluding range targets |
| `knocked_out = { side, at_least }` | at least that many platforms of the side have been knocked out |
| `withdrawal_due = true` | the latest order time of the attacker's units has come |
| `at_rest = { side, after_s = 0 }` | after that time, no timetable order is still to come and no able man of the side is moving or speaking |

**Run-on** (`run_on_s`, K4): a rule may say how long the run goes on after it first holds, so
that what follows is measured (a pursuit after a side breaks, a withdrawal, a consolidation):
`run_on_s = 600` on an `[[outcome.end]]` entry, or once under `[outcome]` as the default of
every entry (and of the built-in rules of `kind` when there are no entries). The run then ends
that long after (or at the time limit, whichever comes first) with the result of the rule met
first, whatever holds by then. A rule with `time_up` never runs on (`run_on_s` there is an
error). Default 0: the run ends when the rule holds, as before. The time the rule was first met
and its label are in the run's record (`rb_sim::stats::record::Record::end_met_s`, `end_rule`)
for the measures (docs/38 §13: "losses of a side after its end rule was met").

`side` is `"attacker"`, `"defender"`, an army id or an index. Examples: "objective held at
45 min" is `{ result = "defender_held", after_s = 2700, near = { side = "defender",
within_m = 100 } }`. "Attacker below 60 %" is `able_below = { side = "attacker", share = 0.6 }`.
hedgerow.toml writes the attack rules out in full, and drill-squad-us.toml does the same for
the drill rules.

## 5. Checklist (under an hour)

1. **Ground (15 min).** Size, cell 4 m, relief. Build the height from two or three shapes (§3),
   then vegetation, then walls. Put sources or a grade-D note in comments.
2. **Forces (10 min).** Use units from the pack's organisation tables (`rb check-pack` lists
   them: `[unit.*]`, `[formed.*]`), or write a unit out man by man (§2.1). The table's army sets the side. Set where each force
   stands and which way it faces, plus posture or limits if men must stay behind cover.
3. **Orders (10 min).** Give each unit its order, or a sequence with triggers (§2.2), or a
   timetable for a scripted exercise. Barrages, smoke, flares and the light: §2.3.
4. **End (5 min).** Pick a `kind`, the attacker and the objective. Add `[[outcome.end]]` only
   if the built-in rules don't fit.
5. **Check (1 min).** `rb check-pack data/eras/<pack>` must report `ok   scenario files` and
   `ok   scenarios: N built`.
6. **Look (10 min).** `rb run --pack … --scenario NAME --log` for a few seeds. Make a replay
   and watch it: does the fight start where it should, and does it end for the right reason?
7. **Ship.** Set `status = "ready"` when it is finished (the file is built in already), and add
   validation bands to the pack's `validation.toml` if it is a historical action. Commit it
   with `tools/commit.sh`.

`rb check-pack` reports every problem of a file, one line each (not only the first), naming the
file and the entry, for example:

```
FAIL scenario file: scenarios/my-fight.toml: force[2].unit: no organisation table us_platon
FAIL scenario file: scenarios/my-fight.toml: force[1].at: [300, 1700] is outside the map (0..600 × 0..1600 m)
FAIL scenario file: scenarios/my-fight.toml: map.vegetation[2].where: unknown name "hypt" (variables x, y, pi; functions …) (at character 1)
FAIL scenario file: scenarios/my-fight.toml: force[1].order: formation is not a field of task assault (its fields: obj, to_x, to_y)
FAIL scenario file: scenarios/my-fight.toml: scenario: unknown key sumary
```

## 6. What the format cannot express yet (use a Rust scenario)

- **Triggers other than time and code words.** The sim's orders take effect at once, at a time
  or on a whistle code (rb-core `Trigger`: `Now`, `AtTime`, `OnCode`). An order on a unit
  reaching a phase line, on the enemy seen, on a casualty share or on an objective taken needs
  new triggers in rb-core and the doctrine that checks them; phase lines and rally points as
  such have nothing to act on until then (a rally point is a `rally` order's place).
- **Ground generated by code.** The march terrain's road network and cells set from data
  tables can't be written. Walls blocking movement is a rule of the terrain work, not of the file.
- **Land cover from a map (tools/osm-crop, 2026-12-11).** What the format takes: areas as
  formulas (`where`), so a wood or a field is a point-in-polygon formula (exact, but every
  entry is evaluated at every grid node: 612 OpenStreetMap features on a 3 x 2.6 km map at 4 m
  made `check-pack` take 38 s, 15 s merged into one bounding-box tree per kind); roads and
  tracks as going (`kind = "road"`/`"track"`) on corridor formulas; buildings only as walls round
  the outline (no roof, no floors, no inside, no cellars); hedges and stone walls as walls.
  Missing: water (no model: a river or pond is written as open ground with `ground = 0.05`, as
  la-fiere's Merderet; it does not stop sight or fire, has no depth, no ford, no bridge);
  streams and ditches under a cell wide (left as comments); fences (no see-through barrier
  material: a split-rail or wire fence neither hides nor stops a man here; comments); field
  use by season (crops are authored, the map only says farmland). Wanted: a polygon key for
  areas (`[[map.vegetation]] polygon = [[x, y], ...]`, or a land-cover raster beside
  `height_file`) to make large maps cheap, a water kind, and a fence material.
- **Vehicles and guns.** No organisation table or person has them yet.
- **Results beyond the six above.** There is no "draw" or "attacker repulsed": rb-sim
  `stats::Outcome` would need them (none of the converted scenarios needs one).
- **Quality and kit by scenario.** A force's `quality` replaces the run's `--quality`;
  there is no "default unless the run says otherwise". Kit is per man written out (weapon,
  spare rounds, grenades); a table force's kit can't be changed.
- **Scripted events other than fire, smoke and flares.** A barrage's lift is two `[[fire]]`
  entries; there is no fire plan that lifts on a code word or a phase line, no reinforcement
  arriving at a time (a force's order `at_s` only holds it back), and no dugouts.

Remaining Rust scenarios (2026-12-11, K4): none. The four drills on the mixed training field
(`drill-squad-us-mixed`, `drill-squad-ger-mixed`, `drill-attack-us`, `drill-attack-ger`) are data
files since K4, their ground one `height` formula: the Rust builder added the fold to the open
field's heights in the f32 grid (each node rounded twice), the formula sums in f64 and rounds once,
so 10 % of the nodes differ by one unit in the last place (accepted by the coordinator; `xab` on
the four drills: docs/36 §10). `crates/sim/src/scenarios/` keeps only `march.rs` (the synthetic
march of `rb scale`, any number of platoons: a terrain and a builder, not a registered scenario)
and `sides.rs` (the 1944 side constants the drill umpire reads).

Differences from the Rust builders: the `squad_file` layout and written-out units honour
`--no-whistles` (empty signal plans), where `drills::lone_squad`, Lanzerath's, the raid's
covering party and the CQB exercises' Rust builders ignored it; `squad_file` honours the variant
flags, where `drills::lone_squad` ignored them; a written-out force with `quality` holds it
whatever the run's `--quality`, as the CQB exercises' fixed `Quality::TRAINED` did. Runs without
those flags are identical. A data scenario always takes its side names from the pack (`pack.toml` `sides`);
for 1944 these are the same names the Rust builders use.

## 7. What the map cannot say yet: proposals for the reader (K3, 2026-12-11)

**Built (K4, 2026-12-11)**, each a general construct whose absence leaves every existing file as
it was (docs/36 §10): polygons for areas (`polygon`, `holes` in place of `where`, on vegetation
and water; not yet a raster `cover_file`); water (`[[map.water]]`: area, `depth_m`, `bank_m` as
earth walls along the edges, `fords`; not current, tide, bottom or a vehicle's fording depth);
buildings (`[[map.building]]`: outline, openings rule, `doors`, `front`, `"sealed"`, `loopholes`
and `[[map.loophole]]`, `roof` with whether it burns; not `levels`, rooms, cellars); a trench's
profile (`width_m`, `depth_m`, `parapet_m`, `fire_step`); `[weather] visibility_m`, `obscurant`,
`sgr`; `run_on_s` on end rules (§4). Walls block by default. Still proposals: fences, land cover
by kind and season, roads by surface, `via` on move orders, an elevated observer, named areas
for the measures (T2: "inside the yard", "across the line of the wall").

**A vehicle held to arrive costs a run about 25 times more (K7, 2026-12-13).** E18 found that a
platform with `arrive_s` made a run about 25 times dearer while it waited (Bénouville, the three
H39s). The cause: the vehicle senses (rb-sim `platform_senses`) traced every man's sight line to
the waiting hull, 50 km beyond the map in x and y, at each perception (seed 1, 300 s, `--profile`:
PlatformSenses 43.5 s of 47.9; 6.3 simulated s per wall s against 30.5 with the vehicles not held).
The repair is written but neither built nor tested (builds were stopped at 23:19): candidate ref
`refs/rb-agents/K7/held-platform` (1a86dcb): a held platform marked (rb-core
`Arrivals::platform_held`) and skipped by the vehicle senses until it enters, with the test
`a_held_vehicle_is_out_of_the_senses_until_it_arrives`. Until it lands, a vehicle with
`arrive_s` makes the run that much dearer; its outcome is not affected.

**What Ortona and La Haye Sainte can say now, and what not (K5, 2026-12-13).** Sayable today:
each house or range as a `[[map.building]]` (stone, its height, `doors` where the sources put
them, `openings = "sealed"` for a blocked-up ground floor, `loopholes` with their shape, `roof`
and whether it burns); a yard wall with its gates as `[[map.wall]]` pieces and `[[map.gap]]`; a
loopholed garden wall with `[[map.loophole]]`; a barricaded gate or a rubble barricade in a
street as a wall across the opening (`material = "timber"` for a cart or doors, `"earth"` for
rubble or bags; `walls_damage = true` lets HE and charges breach it, the route graph then opens);
an interior wall as a `[[map.wall]]` inside the outline with a `[[map.gap]]` for its door; the
abatis as a wire belt. Not sayable, each a model change before it is a key (owners in brackets):
- **Floors** (`levels`, `level_m` on a building): a man on an upper floor needs a height of
  his own (rb-core `Person`, the kernel's movement onto a stair), an eye and a muzzle at that
  height (rb-senses `Look`, rb-effects ballistics), and a window per floor (`outline_walls` cuts
  ground-floor openings only). The reader would carry `Terrain::floors` (outline, count, height
  per floor) and stay identical without them; the rest is the senses' and the kernel's.
- **Party walls** (a terrace: Ortona's houses "wall to wall"): two outlines sharing an edge give
  two coincident walls, and a mouse-hole must breach both. The reader could merge coincident
  segments of buildings (one wall of the thicker of the two) when `[map] party_walls = true`;
  not built (no file has two buildings sharing an edge yet; drill-walls-village's terrace is
  drawn as `[[map.wall]]`, so it is two walls).
- **A door that is shut and opened** (La Haye Sainte's barn gate; a house entered by its door
  in Ortona): a gap that is a wall until someone opens or forces it is dynamic terrain (a state
  per opening, an act to open it): kernel and doctrine, after the breach model of
  `walls_damage`.
- **Fire** in a building (the barn set alight and put out): `RoofKind::burns` is data only; no
  fire model.

**Digging in: the keys for X2's design (docs/20 §12; K5, design only, not built).** Who digs is
an order, not a property of a man: `task = "dig_in"` in `[[orders]]`, `order` or a timetable
(fields `pos` (default: where the unit stands), `facing`, `until` = "scrape" | "prone" |
"kneeling" | "standing" (the excavation the dig stops at: the `[dig]` table's volumes; default
"standing"), and the usual triggers `at_s`, `on_code`, `on_line`). It resolves to a new rb-core
`Task::DigIn { pos, facing, until }` that doctrine treats as `Defend` plus the act (I6's file),
so a unit told to hold and dig is one line and an order to move later replaces it as any order
does. A man digs only if he carries a tool (`tools = { "entrenching tool" = 1 }`, or the pack's
default kit); no `dig = true` flag on men or forces (a switch every file must remember). Soil:
`[map] soil = "average"` (`"hard"` | `"average"` | `"light"`: the keys of `[dig]
dig_m3_per_h`; absent: average) and `[[map.soil]]` areas (`polygon` or `where`, `soil`) for
the exceptions (a rocky crest, a sandy beach), rasterised to a per-cell byte in rb-core
`Terrain` beside `going`. Errors: an unknown soil, `until` not one of the four, `dig_in` on a
formed body. Identity: absent keys build every file as before.

**Built by K6 (2026-12-13)**: arrivals at a time or a cue and orders on a cue (§2.7); water
deeper than a man wades refuses men and vehicles but at fords and bridges, `[[map.bridge]]`
(§2.6); loopholes and roofs read by the senses and the fire model (§2.6); `via` on move,
assault and withdraw orders (§2.2; below). Still open, with designs:

- **`via` (built, K6)**: `via = [[x, y], "name", ...]` on a `move`, `assault` or `withdraw` order
  of a force, sub-unit, squad or platform: the reader keeps the points; the builder gives the
  unit a move to the first point on the order's own trigger, a move to each next point when a man
  of the unit is on or past the line across the leg through the point just reached (rb-core
  `Trigger::OnLine`), and the order's own task last, on the line through the last point (rb-sim
  `scenario_data::via_legs`). No change to rb-core `Task` (56 constructors in doctrine) and none
  where `via` is absent. Not with `on_cue` or `on_code` (the legs after the first are in force from the order's issue or `at_s`; a signal's time is not known when the file is read), a timetable or a formed body (errors). What it does
  not do: a leg's line is unbounded, so a route that doubles back on itself needs its points far
  enough apart that the next line is not already behind the unit.
- **Leaving the field** (Lechaeum: "some of them plunged into the sea", the flight to the
  boats; any rout off the map edge). Design, not built: `[[map.exit]]` (`polygon` or an edge,
  `side`, `label`): a man of that side who enters it while falling back, routed or under a
  `withdraw` to a point inside it leaves the field: a new state "gone" (rb-core `Person`, a flag
  beside `out_of_action`, which today means prisoner or fled and is counted with the casualties
  by the stats), not able, not a casualty, not a target, counted in the record as escaped (T: a
  metric "men of a side who left by an exit"). With `arrival`'s holding place it costs one
  kernel line (a gone man is moved to the hold and made inactive, as a man still to arrive) and a
  stats column; the outcome rules count him as not able. The sea as such: a deep `[[map.water]]`
  refuses men (§2.6), so a sea exit is an exit polygon over the shelf where the boats lay
  (Lechaeum's 1.0 m water). Not built tonight: the record's "gone" is a column of the stats
  (crates/sim/src/stats, T's measures) and needs its metric first.
- **From the Merville builder (docs/56 §8-§9), in order of use.**
  (1) *An order that waits on another unit's event* (the breach waits for the paths, the assault
  for the gaps): built as the same construct as an arrival on an event, the `[[cue]]` (§2.7): one
  named cue serves `arrive_on` and `on_cue` alike. Its conditions today: a time, a side's men
  near or clear of a place (`near`/`clear`: "reached", "the field is clear"), a side's strength
  (`able_below`), vehicles knocked out. To add, each a condition read from the event log, so one
  line in `rb_core::arrival::Cue::holds` and one in the reader: `signal = { side, code }` (a
  signal given by anyone of the side: "the gaps are open" as a flare or a whistle), `breached =
  "<wall or wire label>"` (a gap blown or cut in it: rb-effects `structures`, the wire's lane
  log), `fired_on = { side, at, within_m }` (a shot by the side landing within the circle).
  Not built tonight: each needs its event kind named in the log first. **K7 (2026-12-13):
  `fired_on` and `breached` (on walls) built (§2.7); `signal` and a breach of wire not.**
  (2) *A door that is shut*: a building's `door` is a gap, always open. Design: `door = { at,
  shut = true, kind = "steel" | "timber" }` keeps the door's wall unbroken (no gap cut) and
  records the door as a `late_gap` opened by an act (a man at it for `open_s`, timber 3 s; a
  locked or steel door only by a charge: the structures law with the door's material);
  forcing as a task (`[[force.orders]] task = "breach"`, the engineers' agent's). *Concrete as a
  wall material*: sayable now as `material = "stone"`: rb-effects `cover::medium` Stone already
  carries plain concrete's figures (FM 5-15 Table XXIII: S 1.7 concrete against 1.9 masonry,
  docs/40 §2; one S for both, grade B) and `structures::material_k` Stone 0.45 is FM 5-25's
  factor for concrete. What is missing is *reinforced* concrete (FM 5-25 K 0.70, and its S, which
  docs/40 does not give): a `Material::Concrete` with those, when a casemate is fired on by guns.
  (3) *A lane or path known at the start* (the builder used unmined strips): design for the
  engineers' agent (X3): `[[map.lane]]` (`label`, `trace`, `width_m`, `marked = true`) through a
  `[[map.minefield]]`, read as a lane already cleared and taped (the same state the lane party
  leaves, docs/20 §5), known to the side that made it (its belief map) and not to the other.
  For this list only: guns as objects to disable (a gun's breech blown: a platform state
  `disabled`); craters (a hole with a lip: `[[map.foxhole]]` with no fire step is the nearest);
  a low fence (a wall of `timber` at 1.2 m with a `thickness_m` of 0.1 is sayable; a wire fence
  is `[[map.wire]] kind`); an overflight as a stimulus (aircraft heard and seen: no construct).
- **Men placed off the map (K5's check-pack warning; K6 read seed 1's first frame)**. All slips
  of a file's tail, none meant: a body in `squad_file` placed with its head about as far from the
  edge as the file is long, so the jitter of the formation puts its last one or two men up to
  ~15 m beyond it. In a run such a man stands outside for his first seconds (terrain reads clamp to
  the edge) and walks on with his file. Corrected (K6): drill-squad-us, drill-squad-us-mixed,
  drill-dawn-patrol, drill-fm-us (head 100 -> 125 m), drill-wire-cutters, drill-wire-bangalore,
  drill-mine-blunder (110 -> 115 m). Left to their owners: drill-mine-lane (T5's file under edit:
  the same +5 m), la-fiere (2. Zug at [30, 420] facing east, frontage 12: its headquarters 6-8 m
  west of the edge; `at = [40, 420]`, a calibrated battle, to be rerun by its owner), and the
  1982 directory pack's goose-green-darwin-hill (3 Platoon's 3/1 Section: three men at y 1305-1325 on a map
  1300 m deep, up to 25 m beyond the north edge: move the force 30 m south or deepen the map).
- **What Lechaeum's file can say now (for its builder, E14; the file is not edited).**
  (1) The sea: its 2.5 m `[[map.water]]` (y 3730-3800) now refuses men, so a man driven north
  stops at the shelf's edge instead of wading out to his death; the 1.0 m shelf still slows
  him. Nothing in the slice reaches y 3670 in the cut run, so the cut slice should run as before
  (not measured). (2) Callias' hoplites can be fielded at C and kept still until the record's
  moment, at the cost of their men's cpu only from their arrival:
  ```toml
  [[cue]]
  name = "mora on the hill"
  near = { side = "sparta", at = [1870, 3336], within_m = 150, at_least = 50 }

  [[force]]
  label = "Callias' hoplites"
  unit = "<the hoplite body>"
  at = [1932, 667]
  arrive_on = "mora on the hill"     # not on the field before (docs/11 §2.7)
  order = { task = "assault", obj = [1870, 3336] }
  ```
  or, standing from the start, `[[force.orders]] task = "defend"` then
  `task = "assault"`, `on_cue = "mora on the hill"`. (3) The Spartan cavalry "after the second
  sally": `arrive_on` a cue on the time or on the mora's losses (`able_below`), once the classical
  pack has a horse. (4) The boats and "into the sea": leaving the field (below), not built.
- **A trench is no obstacle to a horse** (Beersheba 1917, docs/55 §6): a mounted man rides over
  any `[[map.trench]]` at the gallop; the horses ride down the men standing in it. Design for the
  close-order and mounted rules (docs/22): the mount reads the cut's `width_m` and `depth_m` as a
  hull reads them (`platform_route::wide_cut`): a horse clears a cut up to its stated jump
  (`[horse] jump_m`, a pack key on the mount, general default with its source: a trained
  cavalry horse takes about 2.5-3 m of ditch at the gallop, a steeplechase water jump is 4-4.5 m;
  to be sourced from the cavalry manuals, e.g. the British Cavalry Training 1912 on jumping); a
  wider cut is refused (the horse stops at the lip: the rider dismounts or goes round), and a
  cut within the jump is taken with a chance of a fall that grows with the speed and the cut's
  width over the jump (a source needed). Who owns it: rb-sim kernel `cavalry.rs` (`horses_step`
  has the step's start and end: the test is `wide_cut` on the segment). Not built: no sourced
  jump or fall rate was at hand.
- **From the Beersheba builder, for this list only**: a drill file cannot say a single-rank line
  (the organisation table's formation); a standing order to a defender to retire at a time
  (`withdraw` with `at_s` exists for a unit; the builder wanted it as the defender's standing
  order "hold until T, then retire", which is two orders: `defend`, then `withdraw` `at_s = T`:
  sayable, to tell the builder); guns limbering up and being taken (a towed gun's `limbered`
  is a start state; limbering in action is the guns' doctrine, rb-sim `atgun`).
- **The 1415 builder (agincourt-centre)**: the slice's two side walls (x = 9 and 35, "the
  neighbouring line and columns", "walls nobody climbs") are earth 3.0 m high, which a man
  climbs in 10 s (earth banks to 3.5 m, docs/36 §1): with walls blocking by default (K1) a
  man pressed against them goes over into the neighbours' slice. The line for its builder, to
  say what the comment says: `material = "stone"` (climbable only to 2.2 m), or `height_m = 4.0`
  with earth; no other key changes. It is a behaviour change in a held-out file: its builder
  reruns it (docs/36 §12).

For the agent who builds the scenario reader (`crates/data/src/scenario.rs`,
`crates/sim/src/scenario_data.rs`). Each item: what `tools/osm-crop` can already take from
OpenStreetMap, the TOML proposed (in the format's style: a `[[map.X]]` table per feature, `where`
formulas or point lists, defaults per kind from the pack, every number with its grade), and where
the simulation would read it. The encounters waiting on each are named (docs/43).

**Polygons and lines as data, not formulas (first: the others use them).** Every area today is a
`where` formula evaluated at every node (Singling: 2,996 entries; `check-pack` of 612 features
took 38 s). Proposed: any `[[map.vegetation]]`, and every table below, takes `polygon = [[x, y],
...]` (with `holes = [[[x, y], ...]]`) or `line = [[x, y], ...]` with `width_m` in place of
`where`; the reader rasterises each once onto the grid (scanline fill: cost of its area, not of
the map). osm-crop writes them instead of formulas (it holds the rings). A raster for large maps:
`[map] cover_file = "terrain/NAME-cover.toml"` beside `height_file`, the same header (`origin`,
`cell_m`, `nx`, `ny`) and `classes = [{ id = 1, label = "wheat", kind = "crops", height_m = 1.0,
extinction = 0.04 }, ...]`, `cells = [...]` (class ids, row-major from the south-west).

**Water.** OSM: `waterway=river|stream|canal|ditch|drain` lines (`width` sometimes, `intermittent`,
`tunnel=culvert`), `natural=water` areas (`water=pond|lake|river|reservoir`), `ford`, bridges on the
road ways; coastline ways (`natural=coastline`, not fetched today); depth and current almost never.
Today: open ground with `ground = 0.05`. Proposed:
```toml
[[map.water]]
label = "Waal at Nijmegen (OSM relation ...)"
polygon = [[0, 410], [1200, 380], [1200, 790], [0, 820]]   # or line = [...] with width_m
kind = "river"             # river | stream | pond | sea | marsh: defaults below from the pack
depth_m = 4.0              # mean; a man wades to ~1.2 m (chest), a vehicle to its fording_m
current_mps = 1.5          # drifts boats and swimmers downstream (along `flow`)
flow = [1, 0]              # direction of the current, map frame
bank_m = 1.5               # step from the water up the bank: climbed like a wall of that height
bottom = "mud"             # firm | mud | rock: the wading speed
# tide = { range_m = 4.2, high = "06:20" }   # sea: depth by the clock (Waal: no; Normandy: yes)
```
Read by: rb-core terrain, a per-cell depth and current layer beside `going` (`Going::foot` and
platform `vehicle_going_mps` read depth: wading speed, impassable past the limit; a man in water
neither fires nor goes prone); boats (docs/43, the Waal crossing) as platforms that move only on
water and drift with the current. Sight and fire pass over water unchanged.

**Fences.** OSM: `barrier=fence` with `fence_type=barbed_wire|wire|chain_link|split_rail|wood|
board|pole|electric`, sometimes `height`; `barrier=gate` nodes on them. Today: comments. Proposed:
a fence that men cross like wire is a wire belt of a pack kind (rb-core `WireKind`, docs/20), so
`[[map.wire]] kind = "fence_barbed"` (depth 0.5 m, crossing ~10-20 s, grade D until sourced); a
fence that stops vehicles little and men briefly is a wall of a new see-through material:
```toml
[[map.wall]]
from = [10, 200]
to = [400, 200]
material = "fence"         # new: passes sight (optical depth ~0.1-0.5 per m by kind) and fire
kind = "split_rail"        # split_rail | board | chain_link | wire: climb time, see-through, stops a tank? (no)
height_m = 1.3
```
Read by: rb-core `Material` (a `Fence` variant: `opaque()` false, `climb_s` by kind), the wall grid
and router as walls; gates from OSM nodes as `[[map.gap]]`. Wanted by Gettysburg's rail fences
(Emmitsburg road), the Finnish 1940 column's roadside fences, Goose Green's wire.

**Buildings as volumes with openings.** OSM: the outline, `building=house|barn|church|...`,
`building:levels`, `height`, `roof:shape`, `building:material`, and `entrance=*` nodes on the
outline (doors: often mapped in towns). Today: four stone walls, sealed. W1 built the walls with
doors and windows in rb-core (`terrain::outline_walls`, `Openings`; docs/36 §5, `[map.openings]`
proposed there). Proposed, so a building is one entry (and an OSM village is 150 entries, not 600):
```toml
[map.openings]             # defaults for every building (W1's proposal, docs/36 §5)
door_w_m = 1.0
window_every_m = 4
sill_m = 0.9
front = "road"

[[map.building]]
label = "farmhouse (OSM way 123)"
outline = [[310, 655], [334, 655], [334, 668], [310, 668]]
material = "stone"         # wall material; thickness by material (pack)
height_m = 6.5
levels = 2                 # an eye per floor (upper windows: 3.5 m over the ground floor's)
roof = "thatch"            # none | thatch | tile | slate | concrete: what a plunging round meets, what burns
doors = [[322, 655]]       # from OSM entrance nodes; else the openings rule
# openings = { door_w_m = 0, window_every_m = 0 }   # a closed store (Rorke's Drift's commissariat)
# loopholes = [[320, 668], [326, 668]]              # fire ports a man cannot pass (sill 1.3 m, 0.2 m wide)
```
Read by: rb-sim `scenario_data` building the walls with `outline_walls`; `levels` and `roof` for
W1's list (docs/36 §5: roof in `Terrain::sight` and the indirect-fire burst point, an eye height
per floor in senses and ballistics). Wanted by Rorke's Drift (loopholed hospital, store), Hougoumont,
Kommerscheidt.

**Land cover by kind and season; ground states.** OSM: `landuse=farmland` (`crop=*` rarely),
`meadow`, `orchard`, `vineyard`, `natural=wetland` (`wetland=marsh|reedbed|bog|swamp|wet_meadow`),
`natural=heath|scrub|grassland`. Crops by height, mud and snow come from the date and the
sources, not from OSM. Proposed: `kind = "crops"` takes `crop = "wheat"` and the pack holds a table
of height and extinction by crop and month (`[crops.wheat] height_m = [0.1, .., 1.0 (July), ..]`,
grade C from agricultural calendars), so a field says what grows and the date says how high; a
`[[map.ground]]` area (polygon) with `state = "marsh" | "mud" | "snow" | "ice" | "sand"` and its
going (`foot`, `vehicle`, defaults per state in the pack), and `[weather] snow_m = 0.4` (with
`[[map.ground]] snow_m` for drifts and cleared roads). Read by: rb-core `Going` (its `ground`
and `brush`), body.rs for skis and snowshoes (the Finnish ski attack, docs/43), vehicles'
`vehicle_going_mps`.

**Roads and tracks by surface.** OSM: `highway` class, `surface=asphalt|gravel|dirt|ground|sett|
mud`, `tracktype=grade1..5`, `width`, `smoothness`. Today osm-crop writes `kind = "road"` (paved)
or `"track"`. Proposed: `[[map.road]] line = [...]`, `width_m`, `surface = "dirt"` (a road's
going by surface and `[weather] ground`: a dirt track in `mud` is not a road), and `embanked_m` /
`sunken_m` (a raised causeway, a sunken lane: walls on both sides today by `--along`). Read by:
rb-core `Way` (to carry the surface), `Going::foot`, platform `vehicle_going_mps` and the vehicle
router (a road graph for columns: the Finnish column, the Waal's approach road).

**`via` on move orders.** Today only plan tasks take `via` (`[[force.plan.task]] via`).
`site covered-route` prints a `via` list. Proposed: every order with a destination (`move`,
`assault`, `withdraw`, `support_by_fire`'s `pos`), on forces, sub-units, squads and platforms,
takes `via = [[x, y], "name", ...]`: passed in order before the order's own route. Read by:
rb-core `Task` (a waypoint list), the route planner (nav.rs) as forced points; `site carry`
already moves `via`.

**An elevated observer.** OSM: `man_made=tower` (`tower:type=observation|communication`),
`man_made=water_tower`, `building=church` (+ `height`), `historic=castle`, `natural=tree` nodes
(`height` rare). Proposed: a man's `eye_m = 12` (his eye above the ground while he holds `at`: Lipton
in his tree at Brécourt, an observer in a steeple), and a place men can be sent to:
```toml
[[map.perch]]
label = "church tower (OSM way 456)"
at = [512, 640]
eye_m = 18                 # height of the eye over the ground
climb_s = 60               # to get up or down
cover = "stone"            # what protects a man up there (a tree: none)
seats = 2
```
with `task = "observe", pos = "church tower"`. Read by: rb-core `Person` eye height
(`Posture::eye_height_m` plus the perch), rb-senses sight from that eye, ballistics from that z.
`site sees-line` already prints the eye needed (`--eye 15` for a tower).

Order of value (encounters waiting): polygons (every OSM map), water (the Waal; any river),
buildings (Rorke's Drift, villages), `via` (every approach the kit plans), fences, roads by
surface, observers, crops by season and snow.
