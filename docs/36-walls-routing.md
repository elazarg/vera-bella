# 36. Walls, routes on foot, buildings (stream G, agent W1, 2026-12-11)

How a man on foot gets from A to B with walls between, what a wall of each material and height
does to him, and what a building drawn from a map is. Built for the kit that turns any place
into a scenario with its real buildings and walls (tools/osm-crop writes each building outline
as a closed ring of stone walls): whether men can then move through a village as men do.

Code: rb-core `nav` (routes), `terrain` (walls, `Wall::climb_s`, `climb_cap`, building
openings), `wallgrid` (the index), rb-sim kernel `walls` (the body following its route).
Tests: rb-core `nav` and `terrain` unit tests; crates/sim/tests/walls_routing.rs (the drills of
§3); crates/sim/tests/walls_lod.rs (the element tier at a wall). Drill scenario:
`drill-walls-village` (1944 pack, wip).

## 1. What there was (HEAD baf6484)

- **Routing** (rb-core `nav`, docs/09 WP 3.2): a visibility graph. Nodes stand just clear of
  each end of every wall segment (0.3 m past the end, 0.25 m beyond the footprint, both sides);
  an edge's cost is its length plus 3 m for each second of climbing the walls whose **centre
  line** it crosses (infinite for a wall nobody can climb); A* from the man to his destination,
  edges computed when first needed and kept while the map is unchanged.
- **The body** (kernel `walls`): a man steers for the next waypoint; replans every 2 s, when his
  destination moves 1 m, or when the map changes; a waypoint within 0.5 m is passed; a
  destination within 5 m beyond a wall that would cost more than 20 m extra to reach is taken
  to mean "at the wall" (he stops on his own side: a formation slot across a hedge). On a wall's
  footprint (thickness plus 0.3 m either side, square ends) he goes no faster than climbing it
  allows (`Terrain::climb_cap`), and not at all into one he cannot climb.
- **Climbing** (`Wall::climb_s`, grade D, unchanged): up to 0.5 m about a second; stone, brick
  or timber 1 + 4 s/m from 0.5 to 1.5 m, + 10 s/m to 2.2 m, impassable above (a ladder or a
  comrade's back); earth banks 1 + 3 s/m, climbable to 3.5 m; across the top + 0.5 s per metre
  of thickness over 0.5 m; a hedge 10 s per metre of thickness whatever its height. Exposure:
  he is slow and upright on the footprint; nothing else (no posture change on the top).
- **Gates, gaps, breaches**: a gap is the end of a segment (`cut_gaps` splits walls); with
  `walls_damage` HE, AP shot and hulls pushing through lower spans of a wall to holes, breaches
  or rubble (rb-effects `structures`, through `Terrain::lower_span` / `rubble_span`); the map
  version moves and the route graph is rebuilt, so a breach is a passage at once.
- **Buildings from a map**: a closed ring of 6 m stone walls with no door (tools/osm-crop).

`walls_block` was on in 21 data scenarios (every 1944 battle with walls but approach and Omaha,
the Golan, 73 Easting, Hougoumont, ridge-outcrop) and off in the cqb exercises, approach,
drill-atgun-displace, Omaha Dog White (one wall each) and Little Round Top (129 walls: stone
walls and ledges). The ledger row S5 under-counted it.

## 2. The defects of docs/29 §6: reproduced, cause, fix

All three were one cause: **a wall nobody can climb was a line to the router and an area to
the body.** The router tested crossings of the centre line; the body is stopped by the
footprint (the thickness plus 0.3 m). So:

- **(c) a thick wall met end-on** (the rock drawn as a 3 m segment along the advance, 1.6 m
  thick): the straight walk crosses no centre line, the router sends him straight, the body
  stops at the end of the footprint, and every replan says the same. Reproduced: "thick wall
  met end-on", 0 of 6 men arrive at HEAD.
- **(b) corners**: the trace at HEAD (short wall drill, man 0): he reaches 0.49 m of the corner
  node at (89.7, 99.15), passes it (within 0.5 m), turns for the node on the far side of the end,
  (89.7, 100.85), from (90.16, 99.31): that leg cuts the end of the footprint without crossing
  the centre line (it crosses y = 100 at x = 89.95, beyond the end at 90), so it is "clear" to
  the router and blocked to the body. He stands at (90.16, 99.31) from 8 s to the end of the run
  (112 s); so do three others. Closed outlines are made of such corners: "closed outline" 0 of
  6 at HEAD, the OSM village 5 of 8.
- **(a) a moving place beyond a short wall**: the same snag, plus a place that falls inside the
  footprint (the rock under the place of the centre files): the route to a point inside a wall
  he cannot climb ended in the wall. "Line past a rock" 10 of 12, "line past a short wall" 11
  of 12 at HEAD; the stuck men never moved again although the line went on 30 m.

The fix (rb-core `nav`, kernel `walls`; one mechanism, no new number but the replan interval):

1. A leg of a route may not **enter the footprint** of a wall nobody can climb
   (`nav::leg_blocked`: segment-rectangle clipping, `rect_span`). A leg starting in the margin
   beside such a wall is blocked only if it reaches the wall's thickness (he may walk along it
   or away); one starting in the thickness (placed there) is not (he gets off). Walls that can
   be climbed keep the centre-line crossing and its climbing cost.
2. A waypoint is passed only when **the way on from where he stands is clear**; he goes
   straight for the waypoint after next as soon as the way to it is clear (string pulling); and
   he **replans at once** (at most every 0.5 s) when the leg ahead of him is blocked (a comrade's
   body, a hull or his own overshoot put him off his line).
3. A destination **inside** such a footprint is the nearest point outside it (`nav::outside`),
   where he stops; a destination he **cannot reach** at all (inside a closed outline, behind
   walls with no way round on the map) is approached as near as the graph allows
   (`NavGraph::route_near`), where he stops. Both are redone when the destination moves.
4. All of it runs only on a map with at least one wall nobody can climb
   (`Terrain::has_unclimbable`, kept in the wall index); a map whose walls can all be climbed
   (hedgerow, bocage: hedges and banks) steps exactly as before.

What was not changed: the "at the wall" rule (`NEAR_M` 5 m, `SHORT_M` 20 m), the climbing
times, the climbing cost of 3 m per second (`CLIMB_COST_M_PER_S`, grade T), node placement.

## 3. The drills

crates/sim/tests/walls_routing.rs (`men_on_foot_get_round_walls_they_cannot_climb`): flat field
200 x 200 m, one obstacle each; stone walls 3 m high (6 m for houses) and 0.6 m thick unless said;
men driven by a scripted controller at the quick pace (the body and its routes measured, not a
doctrine), each against the same men on the same ground with walls that do not block. Measures:
men arrived (within 1 m of their point); arrival time over the straight-walk time (mean, worst);
the longest a man stood still (under 0.1 m/s) while more than 1 m from his point. The "line"
drills: a rank of 12 men 0.9 m apart whose places move north at 1.2 m/s for 60 m and stop (a
formed body passing a rock or a wall; the time ratio is 1.00 because the place, not the man,
sets the pace). Assertions: every man arrives; nobody stands still more than 5 s.

| Drill | Men | Arrived, HEAD baf6484 | Arrived, now | Time / straight, now (mean, worst) | Longest stand-still s, HEAD → now |
|---|---|---|---|---|---|
| short wall 20 m, open ends | 6 | 2 | 6 | 1.08, 1.13 | 112 → 0 |
| closed outline (house 12 x 8 m) | 6 | 0 | 6 | 1.03, 1.07 | 114 → 0 |
| thick wall met end-on (16 m long, 3 m thick) | 6 | 0 | 6 | 1.00, 1.00 | 115 → 0 |
| L, men inside the corner | 6 | 4 | 6 | 1.61, 1.75 | 146 → 0 |
| U, a dead end (men inside it) | 6 | 5 | 6 | 2.30, 2.36 | 142 → 0 |
| long wall, a 1.2 m gap 50 m off | 6 | 5 | 6 | 2.71, 2.88 | 180 → 0 |
| low wall 1 m (climbed, ~2.6 s) | 6 | 6 | 6 | 1.16, 1.20 | 0 → 0 |
| village block: 4 OSM houses of Le Grand Chemin | 8 | 5 | 8 | 1.02, 1.08 | 194 → 0 |
| line of 12 past a rock (1.6 x 3 m, drawn across) | 12 | 10 | 12 | 1.00, 1.00 | 124 → 2 |
| line of 12 past the rock drawn end-on | 12 | 10 | 12 | 1.00, 1.00 | 124 → 2 |
| line of 12 past a short wall (8 m) | 12 | 11 | 12 | 1.00, 1.00 | 121 → 2 |

The 2 s in the line drills is the man whose place lies on the rock: he waits at its face until
the place has moved off it (cause: his place is in the rock). The U and the gap cost 2.3-2.9
times the straight walk because the way round is 2.3-2.9 times longer (the U: out of its mouth
and round a 30 m wall; the gap: 50 m along the wall and back). The village drill as a scenario
with doctrine (a US squad in wedge through the block): `drill-walls-village` (1944, wip).

## 4. The rule now (a man on foot, any era)

- **Path-finding, not straight lines with local avoidance.** A visibility graph over the
  corners of the walls' footprints, A* by cost (walking plus 3 m per second of climbing); edges
  computed lazily and kept per map version; a route per man, replanned on a moved destination
  (1 m), every 2 s, at once when the leg ahead is blocked, and when the map changes (a breach).
  A visibility graph was kept rather than a grid search on the wall grid: on these maps it has
  4 nodes per wall end and exact geometry (a 1.2 m port is a passage, a 0.6 m wall end is
  honoured), where a grid fine enough for ports (0.25 m) would be millions of cells on a 2 km
  map. Its cost is in §7.
- **Unclimbable walls** (stone, brick, timber over 2.2 m; earth banks over 3.5 m) are areas: no
  leg enters the footprint; the corners are rounded at 0.25-0.3 m clearance; a waypoint is
  passed only when the way on is clear.
- **Climbable walls** are crossed where the route crosses the line, at `Wall::climb_s` (§1, grade
  D, unchanged) slowed by load and fatigue (`physique::agility_factor`), at 3 m of walking per
  second of climbing when choosing between the wall and a gap. Exposure is being slow and
  upright on the footprint; there is no separate "on top of the wall" state (a candidate: a man
  on the footprint of a wall over 1 m stands, whatever his posture order).
- **Gates and gaps** are ends of segments; **breaches** are made by `walls_damage` (shell, shot,
  hull) or by engineers' charges and are passages at once (the map version moves).
- **Places he cannot reach** (in a wall, in a closed ring, behind walls with no way round):
  he goes as near as he can and stops there; the rule is redone when his place moves.
- **"At the wall"**: a destination just beyond a wall (5 m) that would cost over 20 m extra is
  taken as the near side (unchanged; a slot across a hedge).

## 5. Buildings from a map

An OSM outline has no door: with walls that block it is a sealed box. Now the router does not
break on it (a man whose place falls inside stops at the nearest point he can reach, §2), but
nobody gets in. Two rules are possible, and the sources support each in its place:

| Building | What the sources say | Rule |
|---|---|---|
| Stone farm, 1815 (Hougoumont) | Gates (the south gate, the north gate the French forced and the Guards shut), doors from the courtyard into the buildings, loopholes cut in the garden wall in the night, platforms behind it (Siborne ch. IX-X; docs/07 §11.1). Grade C. | Doors and gates from the sources (authored as gaps, as now); loopholes as fire ports (below); the outer wall otherwise sealed. |
| Hürtgen village house, 1944 (Kommerscheidt, Schmidt) | Eifel farmhouses of stone or brick, a door on the street, windows, cellars used as shelters. FM 31-50 (*Attack on a fortified position and combat in towns*, 1944) and the street-fighting notes of 1944 teach entering by a hole blown in a wall or from above rather than by doors and ground-floor windows, which the defender covers. Grade C (doctrine), D (the house plan). | A door per house on the street face, windows at sill height; a breach by charge or shell as the preferred entry (`walls_damage`, rb-effects `structures`). |
| Compound wall (qalat, walled farm) | One gate; high mud-brick walls without openings outward. Grade D (no source read in this session). | Sealed but for the gate; entered by the gate or a breach. |

**Built** (rb-core `terrain::outline_walls`, `Openings`; unit test
`a_building_outline_gets_a_door_on_the_street_and_windows`): the walls of a closed outline with
doors (gaps `door_w_m` wide: the first on the face nearest a point on the street, else the
longest face, then one more per `door_per_m` of outline on the next longest faces, each clear of
the corners) and windows (pieces of the wall lowered to `sill_m`, `window_w_m` wide, one per
`window_every_m` of each face, clear of corners and doors). A window piece passes sight and fire
above the sill and is climbed in ~2.6 s (0.9 m stone sill, `Wall::climb_s`), so the router uses
it as a slow way in, as men do; `Openings::SEALED` keeps the ring. **Not wired**: the scenario
format is R1's. The proposal (request to R1, then K for tools/osm-crop):

```toml
[map.openings]            # for every closed ring of walls of a building material on the map
door_w_m = 1.0            # 0: sealed (entered only by a breach)
door_per_m = 40           # one door more per 40 m of outline
window_w_m = 1.0
window_every_m = 4        # ground floor only
sill_m = 0.9
front = "road"            # doors on the face nearest a road corridor (osm-crop's roads), else the longest face
```

with per-wall `label`s from osm-crop telling which rings are buildings; values per pack era as
data (a 1815 farm: doors only where the sources put them; 1944: the defaults above, grade D,
from the usual plan of a farmhouse). A loophole is a window with a sill at chest height that a
man cannot get through: a window piece `sill_m` 1.3 m, `window_w_m` 0.2 m is under a man's
width (`structures::MAN_HOLE_M` 0.6 m) but the router does not know widths: it needs a
"not passable" flag on the wall piece (rb-core `Wall`, a field: every Wall literal changes, so
not done today) — docs/07 §11 gap 4.

What a building needs beyond walls, and where each would live:

1. **A roof** against observation from above and plunging and mortar fire: a polygon with a
   height over the ring (rb-core `terrain`, a new feature kind read by `Terrain::sight`, rb-effects
   fragments and the indirect-fire burst point). Today a man inside a ring is in the open to a
   mortar round.
2. **Storeys and floors**: a man upstairs fires from a window above the street and sees over
   walls (an eye height per man inside, rb-core `Person` z or a floor index; senses and ballistics
   read it). Today everyone stands on the ground.
3. **Cellars**: shelter from shelling (as an excavation under the ring: `Excavation` with
   overhead cover already exists for foxholes; a cellar is one with full cover and a stair).
4. **Inner walls and rooms**: clearing room by room (rb-doctrine `clearing`) needs inner
   walls and doors; OSM has none; a rule (one partition per so many metres) or authored plans.
5. **Doors that close and are barred** (Hougoumont's north gate): a gap with a state (open,
   shut, barred), a feature mutation like a breach.
6. **Fire in buildings** (thatch, timber floors): a structure state and smoke source.
7. **Collapse and rubble as cover** exist (`rubble_span`); a house brought down by shell fire
   should become a heap one can climb and fight from: it does, per span hit, not as a whole.

## 6. `walls_block` everywhere: the panel

**Where the switch lives.** `[map] walls_block` in a data scenario (rb-data `scenario.rs`
`MapDef::walls_block`, default false) copied to `TerrainRules::walls_block` by rb-sim
`scenario_data::terrain`; Rust-built scenarios get `TerrainRules::default()` (off). The readers:
kernel `walls_block()` (movement, only if the map has walls), `fidelity` (refine at a wall, only
with walls), rb-doctrine `close_order::pass_by_files` and `individual` (the assault lane short of a
wall); none does anything on a map without walls. The scratch build forced it on in
`Terrain::index_walls` (called by `Sim::new` for every scenario): commit 0897c5f, not on main.

**The panel** (`tools/panel run --rev 0897c5f --runs 4`, every ready battle and banded drill;
67.6 CPU-min; against the same base without the flip, 223d1aa, for the scenarios with walls,
`tools/panel run --rev 223d1aa --only ...`; the four Napoleonic jobs without walls or already
on were cancelled to save time, being identical by construction). **No band changed state.**
What moved:

| Scenario | walls_block before | Why it moved | Values (base → walls everywhere) |
|---|---|---|---|
| singling | on | the routing fix (154 walls, the village houses unclimbable): men get round the houses | US mediums lost 5.00 → 4.00 (MISS both, band 0-2), US incap 19.75 → 15.75, Germans gave up 6.25 → 10.00, German incap 35.5 → 43.0 |
| kommerscheidt | on | routing fix (houses) | German tanks lost 1.50 → 1.00 (band 1-5), US incap 29.8 → 28.8 |
| la-fiere | on | routing fix | US incap 8.8 → 7.0, German 28.2 → 34.0, French tanks lost 2.25 → 2.00 |
| omaha-dog-white | **off** | the flip: its one wall (the sea wall) now blocks and is climbed | half the platoon at the bluff 989 → 651 s (band 600-1800), platoon incap 10.75 → 9.25 (MISS both, band 0-6), mines 0 → 0.25 |
| approach | **off** | the flip (2 walls) | attacker incap 0 → 0.2 |
| hedgerow, bocage, counterattack, meeting, lanzerath, brecourt, valley-of-tears | on | identical (walls all climbable, or no man meets an unclimbable one) | — |
| maida, quatre-bras, the cavalry and square drills, raid-1916, the wire and mine drills, relay, march | off, no walls | identical by construction | — |

**hougoumont-1815-wall** (walls_block on; 8 seeds, `validate --only hougoumont-1815-wall --runs
8`, base 2102b58 against the routing fix): all four bands met before and after: French into the
garden 0.00 → 0.00 (0-0.10), sustained melee 0.00 → 0.00 (0-0.20), attacker killed and wounded
share 0.38 → 0.38 (0.05-0.40), loss ratio 9.10 → 8.82 (2-30); attacker incapacitated 121.8 →
126.4, defender 17.8 → 19.0. The château's corners and the junction of the garden wall with it
are areas now (brick 2.3 m and 6 m, unclimbable); the runs diverge, the outcome does not.

**Little Round Top** (129 stone walls and ledges, walls_block off: the largest case the flip
touches; not a panel battle): see the addendum below.

**Not traced** (time): why Omaha's platoon reaches the bluff ~5 minutes sooner with its sea wall
blocking. Candidates: men stopped "at the wall" behind it (NEAR_M) instead of lying in front,
or the assault lane rule (`individual::wall_short_of`) now active. A trace of seed 1 is the next
step before the flip.

**Recommendation.** Make `walls_block` the default (true when absent) for data scenarios and
`TerrainRules::default()`, keeping the key so a scenario can still say false for a reason it
states: the one change is in rb-data `scenario.rs` (`unwrap_or(false)` → `unwrap_or(true)`) and
rb-core `TerrainRules` (a hand-written `Default`): R1's and the core's owners. Before that: the
Omaha trace above, and Little Round Top. `walls_damage`: HE bursts, AP shot and hulls pushing
through lower or bring down wall spans (rb-effects `structures`; on in la-fiere, singling,
kommerscheidt(-real), drill-tank-he). Nothing found depends on it being off; with walls
blocking, a breach is a passage at once (the graph is rebuilt on the map version). It should
become the default with `walls_block`, measured the same way (every scenario with HE and walls:
the 1944 battles, the Golan, 73 Easting).

## 7. Cost

`rb run --profile --quiet`, one core each on the remote pool, the same machine for each pair
(fast profile; queue jobs 3949/4222, 4220/4221):

| Scenario | Before (HEAD 02cdc2d) | After | Movement stage before → after |
|---|---|---|---|
| maida-1806, 249 s (no walls) | 2490 ticks in 303.1 s: 8.2 ticks/s | 298.7 s: 8.3 ticks/s | 1.02 → 0.95 s (0.3 %) |
| hougoumont-1815-wall, 900 s (6 walls, 4 unclimbable) | 9000 ticks in 307.4 s: 29.3 ticks/s | 328.6 s: 27.4 ticks/s | 2.88 → 2.68 s (0.9 → 0.8 %) |

Movement, walls included, is under 1 % of a step in both; the difference in total time at
Hougoumont is perception (243.5 → 259.2 s: the run diverged once men got round the château's
corner, so they see different things), not routing. Maida has no wall, so nothing of this runs.
The per-man route is the cache (one per man, replanned on a moved destination or every 2 s);
the graph's edge costs are shared by everyone on the map. What would cost: a map with
hundreds of unclimbable walls (a village from osm-crop: 443 walls at Brécourt-real) makes the
graph ~1,700 nodes and the A* scan O(n²) per replan; if that shows in a profile, restrict the
search to nodes in a box round start and goal first (the vehicle planner's
`ROUTE_MARGIN_M`) and fall back to the whole graph, and memoise routes per (destination cell,
start cell) for men of one unit going to one place.

## 8. What applies to vehicle routing (kernel `platform_route`, A2's)

The vehicle planner is a least-time A* on an 8 m grid whose legs are tested by
`leg_time`: ground speed sampled every 4 m, and walls by **centre-line crossing**
(`for_walls_crossing` + `seg_intersect`). So it has defect (c) in its own form: a thick wall met
end-on, or a wall end passed within half a hull's width, is invisible to the planner and found
only by the hull (then the reactive `detour_round`). The same test as men's, with the hull's
half width added, would close it: `rb_core::nav::rect_span(w, a, b, 0.5 * w.thickness_m +
0.5 * hull_width_m)` is public for that (a leg is blocked by a wall of `WallPass::Block` if the
span is non-empty; for `Climb`, `Cut`, `Push` the centre-line crossing stays the cost). Also
from this work: pass a waypoint only when the leg on from where the hull is is clear (an 8 m
grid is coarse enough for a hull to cut corners round a house), and replan when the leg ahead
is blocked rather than on a timer.

## 9. Left, and candidate rules (not built)

- **Loopholes and windows that pass fire but not men**: a "not passable" flag on a wall piece
  (rb-core `Wall`), read by `nav` and `climb_cap`, ignored by sight (docs/07 §11 gap 4).
- **Openings from data** (`outline_walls` wired to `[map.openings]`, §5): R1's format, then K's
  tools/osm-crop marking which rings are buildings.
- **On top of a wall**: a man on the footprint of a wall over 1 m stands, and is a target as
  such, whatever his posture order (exposure while climbing; today only his slowness shows).
- **Ladders, a comrade's back**: walls over 2.2 m are impassable to a man alone; an escalade is
  a team act (doctrine, rb-doctrine `engineer` or `clearing`), with time from sources.
- **Climbable thick walls met end-on** (an earth bank 3.5 m thick walked along its end) still
  cost the climb only where the centre line is crossed; the body is slowed in the footprint.
  Small; the same `rect_span` test would charge it.
- **Formed bodies** (close order) still choose their places without routes; the body now gets
  each man round, but the frame does not wheel or pass by an obstacle except by `pass_m`
  (docs/29 C7; docs/07 §11 gap 3).
- **Cost on large villages**: §7.

## 10. Walls block by default; buildings, loopholes, water, banks (K4, 2026-12-11)

**The rule.** A wall on a scenario's map blocks movement unless the file says otherwise
(rb-data `scenario.rs`, `WALLS_BLOCK_DEFAULT`): `walls_block = false` is accepted only with
`walls_block_reason = "..."` (an error without it, and the reason is an error with `true`).
Nothing new decides what crosses a wall: the wall's own data does, as §1-§4 describe.
- **A man on foot**: `Wall::climb_s` by material, height and thickness (grade D, §1): up to
  0.5 m a step; stone, brick and timber to 2.2 m, earth banks to 3.5 m; a hedge pushed through
  at 10 s per metre of thickness whatever its height; above those, round by a gap (`[[map.gap]]`,
  a door, a ford) or a breach. The router weighs a climb at 3 m of walking per second.
- **A vehicle** (unchanged, and never switched by `walls_block`): kernel `platform_route::wall_pass`:
  a wall under its `step_m` it climbs; a material in its `breach` list it cuts (a dozer blade, a
  hedge cutter: the seconds are the platform's data); a wall it can push through by mass
  (`push_wall_m2`) it pushes, leaving a breach (`walls_damage`); else it goes round.
- **What is not built**: a man's width against a gap (the router passes any gap); hull width
  against gaps (§8, the next step for vehicles).
`TerrainRules::default()` stays off: it is the rule of terrains built by hand in tests and of
`rb scale`'s synthetic march, which have no walls; every scenario now comes from a file.

**Buildings** (`[[map.building]]`, docs/11 §2): an outline with `height_m`, `thickness_m`,
`material`, the openings rule of §5 (`[map.openings]` for the map, `openings` per building,
`"sealed"` for a closed store), `doors` where the sources put them, `front`, `loopholes` and a
`roof`. **Loopholes** (rb-core `Loophole`, `Terrain::loopholes`; also `[[map.loophole]]` on any
wall): the wall stays whole to movement; a line of sight or fire crosses it only through the
hole: between `sill_m` and `sill_m + height_m` over the ground and through both faces within
`width_m` (defaults 1.3, 0.3, 0.2 m, grade D), so a 0.2 m hole through a 0.6 m wall gives about
±18°. Fire (`Terrain::crossings`) and `Terrain::sight` read them; the senses' fast sight
(rb-senses `clearance.rs`) needs two lines (below). **Roofs** (rb-core `Roof`, `Terrain::roofs`):
a slab at the eaves over the outline that stops sight from above (`Terrain::roof_block`);
`roof_over(p)` for the fire model; `RoofKind::burns` as data only.

**Water** (`[[map.water]]`): an area (`polygon` or `where`) with `depth_m`; its cells take a going
whose ground factor is `wade_foot(depth)` (rb-core, piecewise linear, grade D: 0.72 at knee depth,
0.5 at 0.9 m, 0.25 at 1.3 m, 0.05 past 1.5 m). `bank_m` draws the bank as earth walls along the
polygon's edges (thickness `BANK_THICKNESS_M` 1 m): climbed as any earth wall by men, against
`step_m` by vehicles, and cover to a man below its top; `fords` cut it `ford_w_m` (5 m) wide.
Not built: current, tide, the bottom (mud), a vehicle's fording depth (platform data has none:
deep water only slows a hull through the ground factor; to A4), swimming as a state.

**Lines for rb-senses (O1)**, `crates/senses/src/clearance.rs`, `Clearance::sight`, so that a
man sees through a loophole and not through a roof as `Terrain::sight` already does:
```rust
        let opaque = t.any_wall_crossing(a2, b2, |_, w| {
            if let Some((s, u)) = seg_intersect(a2, b2, w.a, w.b) {
                let z = a.z + (b.z - a.z) * s;
                let g = t.ground(w.a.lerp(w.b, u));                                         // new
                let top = g + w.height_m;                                                   // was t.ground(..) + w.height_m
                if z < top {
                    if t.loopholes.iter().any(|l| l.passes(w, a2, b2, u, z, g)) { return false }   // new
                    if w.material.opaque() { return true }
        ...
        if opaque || t.roof_block(a, b) { return None }                                    // was `if opaque`
```

**Lines for rb-effects (J1, A4)**, `crates/effects/src/ballistics.rs`, `first_crossing` (a round
fired through a loophole passes the wall, as `Terrain::crossings` already lets it):
```rust
        let z = a.z + (b.z - a.z) * t;
        let g = tr.ground(wl.a.lerp(wl.b, u));                                              // new
        let top = g + wl.height_m;                                                          // was tr.ground(..) + wl.height_m
        if z < top && !tr.loopholes.iter().any(|l| l.passes(wl, a.xy(), b.xy(), u, z, g)) { // was `if z < top`
```
and, for indirect fire and grenades over buildings, a round falling at `p` with
`tr.roof_over(p)` bursts on the roof (at `eaves_m` over the ground) instead of the floor
(`burst_base` is left as it is: a grenade thrown in at a window must not burst on the roof).

**Barricades** (docs/11 §7 b): a wall entry already states material and thickness, and A3's cover
law reads both from the wall a round crosses (rb-effects `cover::medium(material)` with
`path_thickness_m`). Sandbags and earth-filled gabions are `earth`; biscuit boxes, a wagon, a
log barricade are `timber`. Bags of grain (Rorke's Drift's mealie bags, 200 lb sacks of maize)
have no material of their own: `earth` is the nearest (grain is lighter, about 750 against
1,800 kg/m³ for tamped earth, and the law's S for grain has no source here): a request to A3
for a `grain` material, or `earth` with grade D.

**Lines for rb-senses (O1)**, `crates/senses/src/optics.rs`: the scenario's visibility is now in
`World::weather` (`visibility_m`, `obscurant` as the `Obscurant` code, `sgr`; 0 = not given). In
place of `Atmosphere::current()` where the world is at hand:
```rust
    /// This run's atmosphere: the scenario's `[weather]` if it gives a visibility, else the
    /// pack's interim keys.
    pub fn of_weather(w: &rb_core::world::Weather) -> Atmosphere {
        if w.visibility_m <= 0.0 { return Atmosphere::current() }
        let sgr = if w.sgr > 0.0 { w.sgr } else { k::WEATHER_SGR.v() };
        Atmosphere::of_visibility(w.visibility_m, Obscurant::from_code(w.obscurant as f64), sgr)
    }
```
(`from_code` takes the code as the tunable gives it, an f64.) Until then a file's `visibility_m`
is read and carried but not seen.

## 11. Vehicle routes that know the hull's width: the design (K4; not built)

§8 is the next step and stays the design; its owner is the platform code (kernel
`platform_route.rs`, `platform.rs`: A4 tonight). Concretely, in `platform_route::leg_time`
(the 8 m grid A*'s edge test), for each wall the leg meets (`for_walls_crossing` over the leg's
box grown by half the hull width):
1. `WallPass::Block` (a wall it can neither climb, cut nor push): the leg is blocked if
   `rb_core::nav::rect_span(w, a, b, 0.5 * w.thickness_m + 0.5 * ty.hull.width_m)` is non-empty.
   A gap narrower than the hull is then closed by itself: the two wall ends' grown footprints
   overlap across it. No gap list is needed, and a bank's ford or a gate wider than the hull stays
   open.
2. `Climb`, `Cut`, `Push`: the centre-line crossing and its seconds as now (a hull pushing through
   a hedge does not need the gap).
3. Building outlines (`[[map.building]]`) are walls like any other: a door 1 m wide is closed to
   every hull; a breach made by `walls_damage` reopens the graph through the map version.
4. In `platform.rs`, pass a waypoint only when the leg on from the hull's position is clear
   (as men do, §2.2) and replan when the leg ahead is blocked, not on a timer.
Test: a 2.4 m Sherman against a 3 m gate and a 2 m gap in a stone wall 3 m high (it takes the
gate), and the drill-tank-range wall; identity on maps whose walls are all climbable or crushed
(the 1944 tank battles' hedges) by construction, since only `Block` walls change.

## 12. The flip, measured (K5, 2026-12-13)

**What the flip changes.** K4's brief named eleven scenarios "with walls that leave
`walls_block` out" (ledger S13). At HEAD every one of them already said `walls_block = true`
(R1 wrote the line into each file when it moved them from Rust): for them, and for the other
ten files that said it, the flip only removes a line the default now says (21 files). The
files whose walls start blocking are the ones §1 lists as off, plus what came later: the five
CQB beds (cqb-pair, -grenade, -supported, cqb-team, -supported: one earth bank 1.0 m high and
1.5 m thick, 20 m short of the trench), approach, drill-atgun-displace, Omaha Dog White (the
timber sea wall, 1.2 m), Little Round Top and its -real twin (129 and 130 walls: boulders and
ledges as stone walls 0.7-1.3 m), agincourt-centre (1415, the slice's two side walls, earth
3 m), the four drills K4 converted from Rust (drill-attack-us/-ger, drill-squad-us/ger-mixed:
a stone wall and a hedgerow bank) and drill-kit-ground. Sixteen scenarios.

Measured: the candidate (HEAD 089bbdf plus K4's flip, `b03a3c4`) against HEAD's binary
(`e91d170`, the same source but docs), RB_WIP=1.

Identity first (`rb fingerprint`, state mode, seed 1, 300 s, job 6273): of 39 scenarios
measured, the 23 whose files only lose the line (bocage, brecourt and -real, counterattack,
drill-mg-sustained, drill-tank-he, drill-tank-range, hedgerow and -company, kommerscheidt and
-real, la-fiere, lanzerath and -real, meeting, singling and -lite, valley-of-tears and -crisis,
eagle-troop-73-easting, ridge-outcrop, hougoumont-1815 and -wall) and maida-1806 (no walls), 24 in all, are
IDENTICAL; 12 of the 15 others differ (the CQB beds, approach, Omaha, Little Round Top and -real,
drill-squad-us/ger-mixed, drill-kit-ground); drill-attack-us/-ger and drill-atgun-displace are
identical in their first 300 s (their walls are met later, or never). Hougoumont therefore needs
no before-and-after of its own: it is the same run. (agincourt-centre and rorke-first-assaults
are directory packs, not in the binary: agincourt is measured with `--pack` below; Rorke's
Drift says `walls_block = true` in its own file, which the flip leaves as it is.)

| scenario | runs | before | after | cause |
|---|---|---|---|---|
| omaha-dog-white | validate 4 | 5 bands in; success 75 %, att. incap 4.2; half at the bluff foot 950 s | 5 bands in; success 100 %, att. incap 5.5; 932 s; mine casualties 0.25 (band 0-0.5) | the platoon climbs the 1.2 m timber sea wall (1 + 4 × 0.7 = 3.8 s a man) instead of walking through it: seconds, inside the noise of 4 runs |
| cqb-pair | cqb 48 | US wins 85 %, US down 0.44 | 75 %, 0.60 | the pair climbs the bank (earth 1.0 m: 1 + 1.5 + 0.5 = 3.0 s upright on it) under the rifleman's eye; now inside its own expectation for losses (0.5-1.2) and nearer its 30-70 % |
| cqb-pair-grenade | cqb 48 | 83 %, 0.35 | 77 %, 0.46 | same; grenades still spare the pair (0.46 < 0.60: the test `grenades_help_the_pair` holds) |
| cqb-pair-supported | cqb 48 | 71 %, 0.85 | 65 %, 0.83 | same; misses its expectation (pair + 15 points) before and after |
| cqb-team | cqb 48 | 56 %, entered 90 % | 44 %, entered 79 %, undecided 8 -> 19 % at 180 s | the four climb the bank; slower in, "together" 23 -> 35 % |
| cqb-team-supported | cqb 48 | 67 %, US down 1.60 | 75 %, 1.48 | now meets its expectation (>= 70 % and >= cqb-team) |
| drill-attack-us | batch 4 | duration 1096 s, first shot 750 s | 1124 s, 771 s | the platoon climbs the stone wall and the hedgerow bank on its way (seconds per man; the bases of fire fire fewer rounds: 42 -> 24) |
| drill-attack-ger | batch 4 | 866 s, 614 s | 837 s, 626 s | same |
| drill-squad-us-mixed / -ger-mixed | batch 4 | 871 s / 835 s | 875 s / 837 s | the squad climbs the same wall and bank: +2-4 s |
| drill-atgun-displace | batch 4 | identical | | the gun's route meets no wall it must climb |
| approach | batch 4 | first shot 1762 s, range 601 m | 1769 s, 599 m | the position's wall is crossed by nobody before contact: noise |
| agincourt-centre (1415, `--pack`) | validate 4 | 0 of 11 bands in (held-out, wip) | the same output to the digit | the slice's side walls (earth, 3 m, at x = 9 and 35 m) are never reached in these runs. Their comment says "walls nobody climbs", but an earth bank is climbable to 3.5 m (§1: 8.5 s here): to the 1415 builder, 3.6 m or more, or stone over 2.2 m, says what the file means |
| little-round-top-1863-real | validate 4 | 5 of 9 bands in: Maine losses 0.33, rounds 31 a man, charge 0.75 of runs | 2 of 9: Maine losses 0.46 (band 0.18-0.42), rounds 26 (30-65), charge 0.25 (0.50-1.00); Alabamians hit 184 -> 200 | the ledge in front of the Maine line is short stone walls (0.8 m, 2.5 m long, ~1 m gaps) and the slope below is strewn with boulder walls: blocking, the regiment's charge (a formed body) meets them, and this pack passes an obstacle by files only with `close_order.pass_m`, off in 1863 (ledger C7: "turn on in napoleonic and 1863"). Not traced in my time; the twin (next row) charged more, not less, so this is a candidate cause, not a finding |
| little-round-top-1863 | validate 4 | 4 of 9 bands in: Maine losses 0.33, charge 0.75 | 4 of 9, the same four: Maine losses 0.37, charge 1.00; Alabamians hit 185 -> 209, rounds 29 -> 27 a man | the same ground, and the opposite way for the charge: on 4 runs a charge share moves by 0.25 a run |

A seed that looked like a stall (cqb-pair-supported seed 4, DefenderHeld at 1800 s in `batch`)
was read in the log: both men of the pair were hit by 1:12 (one died at 2:15), the MG team
untouched, so the attacker is not broken and the defender holds: the assault failed, nobody was
stuck at the bank.

**Little Round Top keeps `walls_block = false`** (both files, with the reason): the -real twin
lost three bands in 4 runs with the flip, the other twin none (and charged in every run). That is
not a verdict either way: the candidate cause is a rule of formed bodies that is off in the 1863
pack (`close_order.pass_m`, N3's: passing an obstacle by files), the other is the noise of 4
runs. Nothing tuned: the exception is logged in the files and here and goes when 24 runs of each
twin with walls blocking (about 2 × 70 CPU-minutes) have been read, with a trace of the charge.
Every other scenario takes the default.

## 13. Loopholes read, deep water refused, bridges (K6, 2026-12-13)

- **§10's lines landed** (from a private index; rb-senses is O3's, rb-effects U2's tonight):
  `crates/senses/src/clearance.rs` `Clearance::sight` lets a line through a loophole pass its wall
  and stops a line through a roof (`Terrain::roof_block`), and `crates/effects/src/ballistics.rs`
  `first_crossing` lets a round through a loophole pass its wall, as `Terrain::sight` and
  `Terrain::crossings` already did. Identical on every map without loopholes and roofs (the
  `loopholes.is_empty()` guard; `roof_block` is false with no roof). No battle file states a
  loophole yet (Hougoumont's and Rorke's Drift's mention them in comments only); the files with
  `[[map.building]]` (so a roof) are drill-kit-ground, drill-kit-loophole and
  merville-battery-breach (1944-british, E16's: its casemates' roofs now stop the senses' sight
  from above as they stopped `Terrain::sight`).
  Not done: the roof as the burst point of a falling round (`roof_over`), in rb-effects.
- **What the test scene showed** (drill-kit-loophole, 4 seeds, before and after: identical): the
  four riflemen at their loopholes, written `posture = "standing"`, go prone at once under their
  `defend` (eye 0.3 m, under the 1.3 m sill), so nobody looks through a hole; a stated sill of
  0.8 m (kneeling) changed nothing. The wall's part is done; the man's is not: a man at a
  loophole (within a stride of it, inside) should take the posture that puts his eye in it
  (standing for the default 1.3-1.6 m; kneeling for a hole under 1.2 m) and keep it while he
  fires, as a man at a window does. Owner: the doctrine's posture choice (rb-doctrine
  `individual`), with the hole found from rb-core `Terrain::loopholes`. Also fragile: the default
  hole's top (1.6 m) is a standing man's eye exactly, so a standing man sees only lines that
  fall; a hole of 1.25-1.65 m (K3's height 0.4) would leave a margin.
- **Deep water** (`[[map.water]]` deeper than 1.5 m): its edge is `Material::Water`, a line of no
  height: `Wall::climb_s` none (men go round to a ford or a bridge), `wall_pass` Block for every
  hull, transparent and never crossed by a round (no height). One arm each in rb-effects
  `cover::medium` (never read) and `structures::material_k` (not breachable).
- **Bridges** (`[[map.bridge]]`): gaps of the deck's width in the banks and deep edges its centre
  line crosses, its cells a road, and over deep water two edges along the deck's sides. Routing
  needs nothing new: a gap is a gap.
- **Cost on a map whose only walls are water** (Lechaeum's sea): its edges made `walls_block` live
  on a 4.5 km map of 600+ men, and every man's walk went through the route graph (`route_near`,
  walls nobody climbs), and seed 1's 300 s fingerprint differed. The kernel's `wall_waypoint` now
  lets a man walk straight when every wall of the map is a water edge and his straight walk meets
  none (as on a map without walls); on any map with another wall nothing changes. With it
  Lechaeum's 4 runs of `rb batch` print the same numbers as before K6, every metric (the mora
  never comes near the sea in the cut slice); wall time 0.49 simulated s per s against 1.07, on
  a loaded remote pool (not a clean measure).

## 14. The man at an opening (K7, 2026-12-13)

**What there was.** A defender's fighting posture behind a wall was a fixed table in rb-doctrine
util (`fighting_spot`, `prepared_position`): kneeling behind a wall of 0.6-1.2 m, prone behind
anything else. Three faults follow from the geometry: a man posted at a loophole in a 4 m
building wall lay down under it (drill-kit-loophole: eye 0.3 m under a 1.3 m sill: nobody looked
through a hole, K6's finding); a man behind a 1.3 m parapet lay down behind it; a man kneeling
behind a 1.1-1.2 m wall had his eye (1.0 m) under its top. And the senses' sight to a man looked
only at the top of his silhouette ("any lower line is blocked wherever the top line is"), which
is false through a loophole: the wall above the hole stops the top line while a lower one passes.

**The rule** (rb-doctrine `opening.rs`, switch `WALL_POSTURE`, off by default; one rule for every
era, for the men the individual doctrine moves; formed bodies in close order stand in their
ranks as before and are not touched):
- Behind the wall that faces the enemy (within 1.5 m in front of him, or the wall a fighting spot
  is snapped behind), he fights from the lowest posture whose eye is at least `OVER_TOP_M`
  (0.1 m) over the wall's top, the top and his eye each measured from the ground where they
  stand (a platform or banquette is ground: Hougoumont's garden is raised 1 m in its file).
- If no posture clears the top and the wall has a loophole within `HOLE_REACH_M` (1.0 m) of him
  along it, he takes the lowest posture whose eye is within the hole's sill and top, and his place
  `HOLE_STAND_M` (0.4 m) behind the wall's inner face at the hole.
- Else as before (prone: he can neither fire over nor through it).
- Under fire he ducks between shots and comes up to that posture to aim and fire, as he already
  came up kneeling behind a parapet (individual.rs fire layer: `stand_up`; `line_of_fire` tries
  standing when his fighting posture is standing).
- What he exposes is what the posture leaves above the top or in the hole: the senses and the fire
  model read the wall and the hole already (§10, §13); nothing is set by hand.

What is geometry, sourced or D: the postures' eye heights are rb-core's (1.6, 1.0, 0.3 m);
`OVER_TOP_M` 0.1 m is D (the eye and the line of the sights just over the top, the rifle rested
on it); cross-checked against the sourced figure for standing fire over a parapet, "breast
height" 4 ft 3 in to 4 ft 6 in (1.30-1.37 m) over the banquette (Mahan, Field Fortification,
1836; Instruction in Military Engineering, 1870: B), which the rule clears standing (up to
1.5 m), and the 3 ft (0.9 m) cover for kneeling fire of the same manuals, which it clears
kneeling (up to 0.9 m). `HOLE_REACH_M` and `HOLE_STAND_M` are D. Which posture fits which hole is
pure geometry. A hole whose sill and top hold no posture's eye (1.05-1.55 m, between kneeling
and standing) is not used: the model has three postures, no crouch.

**The sight through a loophole** (rb-senses `line_of_sight`): on a map with loopholes a blocked
line to a man's top is tried again at his eye height and at mid-height. Identical on every map
without loopholes (the battles of the identity set below have none). It is not behind the switch:
it is a correction of K6's lines, and it changes the three files that state loopholes
(drill-kit-ground, drill-kit-loophole, la-haye-sainte-1815: measured below).

**How it composes with I8's `I8_DEPLOY`** (5694c1d, off): I8 gives a squad at the end of its move
a place in line (the `Task::Move` arm of the individual's movement); the posture rule acts only
on a `defend` (or support-by-fire) task, through `fighting_spot` and `prepared_position`, which
are what that task calls. A squad that ends a move at a wall and is then told to defend takes
its places from `fighting_spot` (snapped behind the wall, with the wall's posture); a squad that
only ends a move keeps the posture of the move's end (I8's halt), which neither rule changes.
Both on: no conflict in the code; not measured together.

**Measured (K7, 2026-12-13; the rule as landed at 71847c4, confined to a wall between the man and
his mark; base = e0b09f4, off = 9e4c141 or later with the switch off).**

- *Identity, switch off* (fingerprint state, seed 1, 300 s, against e0b09f4): hedgerow, la-fiere,
  hougoumont-1815-wall, maida-1806 (builtin), rorke-first-assaults (staged 1879),
  merville-battery-breach (staged 1944-british): 6 of 6 IDENTICAL (rbq 8335, 8336, 8338, 8340,
  8315, 8316).
- *drill-kit-loophole* (4 seeds, 600 s; expectation written in the file before the run): off
  (rbq 8317): first US shot at 406 s median, at 31 m; no German hit; 0 Germans hit; defender held.
  On (rbq 8730): first shot 11 s median at 167 m; the four stand at their holes from the start;
  German incapacitated median 8 (killed 2), hits at 186 m median; the Germans broke in 2 of 4;
  no American hit (German rounds into the brick). The expectation holds. Base (rbq 8319): as off
  but one German SMG hit at 8.9 m (the sight correction: off differs from base only by it).
- *Hougoumont-wall* (validate, seeds 1 and 2, the full run): off: bands 4 of 4 ok both seeds
  (attacker K+W share 0.36, 0.35; ratio 11.9, 8.3). On (71847c4): identical to off on both seeds (rbq 8739,
  8740). The defenders are formed close order on the raised garden, eye 2.6 m over a
  2.3 m wall: the rule has nothing to change (close_order.rs is not touched).
- *Rorke's Drift* (held out, bands not edited; batch, seeds 1 and 2, cut at 1,200 s): on
  identical to off on both seeds (rbq 8344/8370, 8349/8382; AttackerBroken at 1,076 and 1,026 s,
  Zulu incapacitated 100 and 112, garrison 1 and 0). Formed sections, standing behind 1.2 m bags.
- *Merville breach* (held out; batch, seeds 1-4, cut at 900 s): on identical to off on all four
  (rbq 8353-8362 against 8732-8738). At 21afc32, before the rule was confined to a wall, the
  switch on changed all four (the standing fire given to men standing in a trench): repaired
  in 71847c4.
- *La Haye Sainte* (staged 1815-kgl at E17; validate, seeds 1 and 2): base, seed 1: orchard band
  MISS (0.00), buildings ok, defender incap 159; off, seed 1: MISS, ok, 175 (the sight
  correction through the loopholes); seed 2: base = off, both bands ok. On at 9e4c141: identical
  to off on both seeds (the KGL are formed bodies). On at 71847c4: identical to off on both seeds (rbq 8741, 8742).

**Default**: off in every pack. No measured encounter moves with it on except the drill; the
battles that have walls have formed bodies behind them, which the rule does not reach. It waits
for a battle with loose-order men at a wall or loophole (Ortona, Bénouville's pillbox, a 1944
house fight) to be measured before it is switched on.
