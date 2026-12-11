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
