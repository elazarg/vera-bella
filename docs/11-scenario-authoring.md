# 11 — Scenario authoring: adding a battle in under an hour

Status: December 2026 (docs/09 WP 2.7, decision D5). Who it is for: anyone adding an
engagement, a drill or a historical action to an era pack. A scenario is now a TOML file in
its pack, `data/eras/<pack>/scenarios/<name>.toml`. You don't write Rust and you don't edit a
list. The Rust scenarios (`crates/sim/src/scenarios/<era>/*.rs`) are still there for anything
that needs code, and both kinds appear in the same lists (`scenario::all`).

Converted so far, each producing exactly the same runs as the Rust version it replaced
(`rb fingerprint --vs`, seeds 1-3, IDENTICAL):

| file | kind | shows |
|---|---|---|
| `data/eras/1944/scenarios/hedgerow.toml` | battle (attack) | height formula, vegetation, walls, two platoons, posture, the attack's end rules written out |
| `data/eras/1944/scenarios/drill-squad-us.toml` | training-field drill | a lone squad in file, a timetable of formation changes, the drill's end rules |
| `data/eras/napoleonic/scenarios/maida-1806.toml` | historical action | formed bodies in close order (line and column), wind, the built-in attack rules |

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

Making it built-in takes one line in `crates/harness/src/packs.rs`, under the pack's list:
`("scenarios/my-fight.toml", include_str!("../../../data/eras/1944/scenarios/my-fight.toml")),`.
The test `embedded_tables_match_the_tree` fails until you add it. After that, editing the TOML
rebuilds only the `rb` binary's small crate (about 0.2 s, docs/08 §0). `tools/commit.sh`
runs `rb check-pack` on every pack you touched.

## 2. Template

Each file holds one scenario and its keys sit at the top level. Every table is checked for
unknown keys. Lengths are in metres, times in seconds, points are `[x, y]` with +y as north,
and every point must lie on the map.

```toml
# One line on what it is; sources; what was left out and why.
# name = "my-fight"          # default: the file name
order = 75                   # place in every list (any free number)
status = "wip"               # "wip": only by name until it is finished; default "ready"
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
relief = "open_field"        # micro-relief: "open_field" (rb-core RELIEF_OPEN_FIELD) or metres; default none
height = "0.004 * y + 0.8 * sin(x / 90) * cos(y / 130)"     # ground height formula, m; default level

[[map.vegetation]]           # later entries win where they overlap
label = "wood"
where = "y > 1450 || hypot(x - 140, y - 700) < 45"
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

[[map.wire]]                 # a wire belt: slows movement, not sight or fire
from = [10, 650]
to = [350, 650]
depth_m = 8
pass_speed_mps = 0.05
gaps = [[120, 4]]            # (distance along the belt from `from`, width)

[[force]]                    # built in file order, all from one setup random stream
label = "US rifle platoon"
unit = "us_platoon"          # an organisation table [unit.<id>] of the pack; the side is its army's
# layout = "squad_file"      # its first squad alone, in file at 10 m (drills); default "platoon"
# frontage_m = 300           # needed by tables whose squads share a frontage (German platoon)
at = [300, 120]              # the platoon's centre (or the head of the file)
facing = "north"             # north | south | east | west, or degrees counter-clockwise from east
# quality = "veteran"        # trained | green | veteran: replaces the run's --quality for this force
# posture = "kneeling"       # after building: every man's posture
# squad_formation = "wedge"  # after building: its squads' formation
# y_max = 451                # after building: x_min, x_max, y_min, y_max keep men on their side of a wall
order = { task = "assault", obj = [300, 1100] }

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

A formed body (close order, `[formed.<id>]` of the pack) takes the place of `unit`:

```toml
[[force]]
formed = "leger_battalion"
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
`fire_at_will` (default true).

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
| `withdrawal_due = true` | the latest order time of the attacker's units has come |
| `at_rest = { side, after_s = 0 }` | after that time, no timetable order is still to come and no able man of the side is moving or speaking |

`side` is `"attacker"`, `"defender"`, an army id or an index. Examples: "objective held at
45 min" is `{ result = "defender_held", after_s = 2700, near = { side = "defender",
within_m = 100 } }`. "Attacker below 60 %" is `able_below = { side = "attacker", share = 0.6 }`.
hedgerow.toml writes the attack rules out in full, and drill-squad-us.toml does the same for
the drill rules.

## 5. Checklist (under an hour)

1. **Ground (15 min).** Size, cell 4 m, relief. Build the height from two or three shapes (§3),
   then vegetation, then walls. Put sources or a grade-D note in comments.
2. **Forces (10 min).** Use units from the pack's organisation tables (`rb check-pack` lists
   them: `[unit.*]`, `[formed.*]`). The table's army sets the side. Set where each force
   stands and which way it faces, plus posture or limits if men must stay behind cover.
3. **Orders (10 min).** Give one order each, or a timetable for a scripted exercise.
4. **End (5 min).** Pick a `kind`, the attacker and the objective. Add `[[outcome.end]]` only
   if the built-in rules don't fit.
5. **Check (1 min).** `rb check-pack data/eras/<pack>` must report `ok   scenario files` and
   `ok   scenarios: N built`.
6. **Look (10 min).** `rb run --pack … --scenario NAME --log` for a few seeds. Make a replay
   and watch it: does the fight start where it should, and does it end for the right reason?
7. **Ship.** Add the `packs.rs` line, set `status = "ready"` when it is finished, and add
   validation bands to the pack's `validation.toml` if it is a historical action. Commit it
   with `tools/commit.sh`.

The errors `rb check-pack` reports name the file and the entry, for example:

```
FAIL scenario file: scenarios/my-fight.toml: force[2].unit: no organisation table us_platon
FAIL scenario file: scenarios/my-fight.toml: force[1].at: [300, 1700] is outside the map (0..600 × 0..1600 m)
FAIL scenario file: scenarios/my-fight.toml: map.vegetation[2].where: unknown name "hypt" (variables x, y, pi; functions …) (at character 1)
FAIL scenario file: scenarios/my-fight.toml: force[1].order: formation is not a field of task assault (its fields: obj, to_x, to_y)
FAIL scenario file: scenarios/my-fight.toml: scenario: unknown key sumary
```

## 6. What the format cannot express yet (use a Rust scenario)

- **Scripted events during the run.** The 1916 raid's barrage timetable and box barrage
  (`AreaFire`), lifts, and orders triggered by code words or signals (`Trigger::OnCode`) are
  out of reach. Only times are available (`timetable`).
- **Ground generated by code.** Ground that follows a trench trace generator, the march
  terrain's road network, or cells set from integer arithmetic (bocage crop fields) can't be
  written. Roads, rivers, water and buildings have no terrain model to describe yet. Walls
  already block movement under a rule flag that the terrain work owns, and there is no
  building feature. The format will gain them once rb-core has them.
- **Per-man placement.** Bocage cuts a firing port at each man's place after building, and
  Lanzerath, Brécourt and the CQB exercises place men and weapons one by one. A file can only
  place whole tables (platoon, lone squad, formed body).
- **Units below or above the tables.** There is no single team, company or battalion of
  platoons with its own headquarters, no attached weapons such as an MG section or mortars,
  and no vehicles or guns: the organisation tables have none yet.
- **A phase plan.** Phase lines, rally points and triggers other than time (an objective
  taken, a casualty share) can't be written, and neither can a second order issued on an
  event. Each force has one order or a fixed timetable.
- **Results beyond the six above.** For example, there is no "draw" or "attacker repulsed".
  rb-sim `stats::Outcome` would need them.
- **Quality and kit variants by scenario.** `quality` replaces the run's `--quality` for a
  force. There is no "default unless the run says otherwise", and there is no per-force kit
  change (spare ammunition, grenades).
- **Fields the Rust scenarios set by hand.** World light (night, dusk), `World::fires`, and
  smoke at the start can't be set.

Differences from the Rust builders: the `squad_file` layout honours `--no-whistles` and the
variant flags, where `drills::lone_squad` ignores both. Runs without those flags are
identical. A data scenario always takes its side names from the pack (`pack.toml` `sides`);
for 1944 these are the same names the Rust builders use.
