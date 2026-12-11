# Replay schema (render ⇄ harness)

`rb replay` writes one JSON object, and `render/index.html` reads it. The renderer is a
pure consumer: it never calls the simulation, and everything it draws is either a field
below, an interpolation of one, or decoration derived from one (trees placed from the
vegetation raster, for example).

* **Version 1** is the original export. The renderer still reads it (with reduced detail).
* **Version 2** adds fields and leaves every v1 field in place. A v1 reader ignores
  the extra trailing tuple elements and the extra keys.
* **Version 3** adds the order trace (`msgs`, `reasons`, `trace`) and the run's identity
  (`meta.build`, `meta.options`). It is additive: every v2 field is unchanged, so a v2
  reader works on a v3 file (it ignores the new keys).

```
rb replay --scenario NAME --seed N --out file.json [--hz N] [--no-legacy] [--thin S] [--no-lod]
rb gallery --out DIR [--runs-per N] [--seed0 N] [--hz N] [--thin S]
```

* `--hz N` (1–10, default 2) sets the sample rate of the v2 person tracks.
* `--no-legacy` writes `"frames": []`, which drops the 1 Hz v1 frames. These frames are
  the largest part of the file. The renderer needs only v2; only v1-only readers
  need the v1 frames.
* `--thin S` (seconds, default 0 = off) thins the v2 person tracks through quiet stretches to
  one sample every S s; see [frames2](#frames2s). No key changes, so any v2/v3 reader reads a
  thinned file.
* `rb gallery` writes a curated set of replays and a manifest, see
  [Gallery manifest](#gallery-manifest).

Coordinates are in metres: x east, y north, origin at the south-west corner. Heights are
metres above datum. Times are seconds since the start. Angles are radians, with 0 = east,
counter-clockwise.

## Top level

| key | v | meaning |
|---|---|---|
| `schema_version` | 2 | integer. Absent means v1 |
| `meta` | 2+3 | `{scenario, seed, dt, hz, attacker (side index), objective:[x,y], wind:[vx,vy] m/s (direction it blows toward), sides:[names], lod (fidelity policy on)}`. v3 adds `build` and `options`, see below. Additive, only where they differ from 1944 daylight: `era` (the pack id, e.g. `"1916"`, for a pack other than 1944) and `light: {ambient, flares:[{at:[x,y], from, until, radius_m, level}]}` (rb-core `Light`: light as a fraction of daylight's reach of the eye; 1 is day, the 1916 raid's dark night is 0.04; a flare lights a disc of `radius_m` at `level` from `from` to `until` s). Absent `light` means daylight. `light.change: {from, to, from_s, to_s}` when the light changes over the run (dawn, dusk; docs/23): the ambient level at t is `from` before `from_s`, `to` after `to_s`, log-linear between (rb-core `LightChange::at`); `ambient` is the level at the start. `weather: {rain_mm_h, ground}` (ground `normal`, `dusty`, `wet` or `mud`) when the scenario has weather (docs/23); absent means no rain, normal ground. `sun: {t, az_deg, el_deg, bearing_deg, dir:[x,y,z]}` when the scenario places the sun (docs/11 `sun`): the sun at time `t` (the start of the run): its true azimuth (degrees clockwise from true north) and elevation (degrees above the horizon, with refraction; negative below it), its bearing on the map (degrees clockwise from map +y) and the unit vector toward it in the map frame (z up). The viewer lights the scene from `dir` (elevation kept within 5-85°); absent, it lights the opening view from the left at the biome's elevation |
| `terrain` | 1 | `{w, h, cell, nx, ny, sx, sy, height[sx*sy], veg[sx*sy], walls[]}`. The rasters are downsampled ×2, row-major from the south |
| `terrain.walls[k]` | 1+2 | `[ax, ay, bx, by, material, height_m, thickness_m]`. v1 has the first 5 only. `material` is one of `Stone Brick Earth Timber Hedge` |
| `terrain2` | 2 | full-resolution rasters, see below |
| `excavations` | 2 | dug positions (foxholes, trenches, weapon pits), see below. Additive: absent in older v2 files, and empty on maps without fieldworks |
| `obstacles` | 2 | obstacle belts (wire), see below. Additive: present only on maps that have them |
| `units[k]` | 1+2 | `{name, side}`. v2 adds `echelon`, `parent` (unit index or -1) and `members` (person indices in order of succession). Additive: `formation: "skirmish"` on a unit extended as a skirmish screen (a light company in open order ahead of its battalion, docs/07 §11.8; its men stand apart in pairs, out of the ranks); absent for every other unit |
| `persons[i]` | 1+2 | `{name, side, unit, billet}`. v2 adds `weapon` (catalogue name), `wclass` (`Rifle Carbine Smg Lmg Gpmg Pistol Grenade None`) and `leader` (billet is a leader billet) |
| `frames` | 1 | 1 Hz full snapshots (see v1 frames below). Empty with `--no-legacy` |
| `frames2` | 2 | change-only samples at `meta.hz`, plus exact-time effects (see below) |
| `events` | 1 | `[t, text]` log lines |
| `events2` | 2 | `[t, kind, a, b, text]`. `kind` is one of `hit died down nerve say command lod grenade smoke`. `a` is the actor and `b` the victim of a hit; either is a person index or -1 |
| `outcome`, `scenario`, `summary` | 1 | strings |
| `duration` | 2 | simulated seconds at the end of the run |
| `msgs` | 3 | every message sent, see [Order trace](#order-trace-v3) |
| `reasons` | 3 | the distinct controller reason texts, indexed by `trace` rows of kind `reason` |
| `trace` | 3 | per-person order-trace rows, see [Order trace](#order-trace-v3) |

### meta.build and meta.options (v3)

* `build` is the build that wrote the file: the git commit (12 hex digits) followed by
  `-dirty` if the working tree had uncommitted changes, or `unknown` when it was built
  outside a git checkout. Two files with the same scenario and seed but a different build
  may differ.
* `options` lists every effective option of the run, defaults included:
  `{scenario, seed, time_limit_s, us_quality, ger_quality, no_bar, no_mg, no_whistles, lod,
  umpire, hz, no_legacy, thin_s}` (`thin_s` added with `--thin`; absent in older files means 0).
  `lod` (here and in `meta.lod`) is the fidelity policy in effect, not the flag: a
  training-field drill always runs without the Element tier. `umpire` is the scheduled
  interventions of the exercise umpire, `null` for none, else `{rate_s, calls:[{at, role,
  kill}], side}` (`rate_s` and `role` may be null; older files have no `umpire` key and were
  not told apart). A single run, a batch seed and a replay with the same options run the same
  experiment. A quality is `{name, hold_mrad, training_months, proficiency, cohesion}`,
  where `name` is `trained`, `green`, `veteran` or `custom`. `rb batch`, `rb run`, `rb ab` and
  `rb trace` print the same build id and options as `#` header lines.

### terrain2

| key | encoding |
|---|---|
| `cell`, `nx`, `ny` | grid spacing (m) and node counts. Node (i, j) is at (i·cell, j·cell). Index k = j·nx + i |
| `h_cm` | ground height in cm, delta-coded in row-major order: h[k] = Σ_{m≤k} h_cm[m] / 100 |
| `veg_h_dm` | vegetation height in dm, run-length coded as `[value, run, value, run, …]` |
| `veg_k_milli` | optical extinction of the vegetation (1/m × 1000), run-length coded the same way. It is 0 where the vegetation height is 0 |

### excavations[k]

`{kind, trace, width_m, depth_m, stand_depth_m, parapet_height_m, parapet_width_m, fire_step, overhead_cover_m}`

| key | meaning |
|---|---|
| `kind` | `Foxhole`, `Trench`, `MgPit` or `GunPit` |
| `trace` | the centre line, `[[x, y], …]`. One point is a round pit of diameter `width_m`; two or more are a slot or trench of that width (a zig-zag trace has traverses at its corners) |
| `width_m` | width of the cut at ground level. A point is inside the cut when its distance to the trace is at most `width_m / 2` |
| `depth_m` | depth of the floor below ground. A man crouched (kneeling) or lying in the cut has his feet here |
| `stand_depth_m` | depth of the place a man stands to fire: the fire step if `fire_step`, else the floor. A man standing in the cut has his feet here, so he shows only his head and shoulders above the parapet |
| `parapet_height_m`, `parapet_width_m` | the spoil parapet: a low bank of that height above ground, that wide, all round the cut |
| `fire_step` | the cut has a fire step |
| `overhead_cover_m` | thickness of log cover over the hole (0: open) |

### obstacles[k]

`{a:[x,y], b:[x,y], depth_m, gaps:[[centre_m, width_m], ...]}` (rb-core `Obstacle`): a belt of wire
whose centre line runs from `a` to `b`, `depth_m` deep across it. It does not stop sight or fire. A
gap is a lane cut across the whole belt, centred `centre_m` metres along the line from `a`,
`width_m` wide. The gaps are those at the start of the run (shellfire may cut more during it; not
exported).

To draw a person: if he is inside a cut, his feet are `stand_depth_m` (posture standing) or
`depth_m` (kneeling, prone, down) below the ground, and only the part of his figure above
ground level shows. Persons' records do not repeat this; it follows from their position and
posture.

### frames2[s]

Each sample is `{t, p, s?, h?, n?, g?, b?, w?, L?, k?, kx?}`. Missing keys mean "nothing this sample".

Samples are nominally `meta.hz` per second, but a reader must use each sample's `t`, never its
index: the last sample is also written at the end of the run, and with `--thin S`
(`meta.options.thin_s` > 0) a sample is left out when all of these hold:

* no shot, hit, near miss, throw, detonation or wound for the last 10 s, and no leader change
  or smoke key since the previous sample;
* no person's packed state changed except his pace bits, and no ammunition count changed;
* less than S s since the previous sample.

So through quiet stretches (a march, a drill, the approach before contact) the tracks are one
sample every S s, interpolated linearly, while combat keeps the full rate. A man who stops or
starts between two samples is interpolated across the gap, so his speed is approximate there.

* **`p`** is a flat list of 6-tuples, `[i, dx, dy, facing, packed, ammo]`. A person
  appears only when his quantised record has changed since his last appearance. Every
  person appears in the first sample.
  * `dx`, `dy` are decimetres relative to his previous record. In his first record they
    are absolute.
  * `facing` is the facing angle quantised to 64 steps: angle = facing·2π/64.
  * `ammo` is rounds loaded plus spare for his weapon.
  * `packed` holds these bit fields:

    | bits | field | values |
    |---|---|---|
    | 0–1 | posture | 0 standing, 1 kneeling, 2 prone |
    | 2–3 | status | 0 unhurt, 1 wounded, 2 casualty (down: dead, unconscious, immobile or out of action), 3 dead |
    | 4–5 | nerve | 0 steady, 1 pinned, 2 shaken (gone to ground), 3 routed (before docs/10: "broken", permanent; now it can end); with bit 22 set, 4 falling back (bits 4–5 then 0) |
    | 6–8 | movement | 0 still, 1 crawl, 2 walk, 3 quick, 4 rush (pace while `vel` > 0.2 m/s) |
    | 9 | lod | his unit is simulated as a coarse element |
    | 10–12 | busy | 0 free, 1 reloading, 2 clearing a stoppage, 3 speaking, 4 throwing, 5 treating, 6 changing posture |
    | 13–16 | suppression | suppression = value / 4, clamped to 0–3.75 |
    | 17 | out of action | prisoner or fled |
    | 18–21 | grenades | grenades carried, clamped to 15 |
    | 22 | nerve, high bit | nerve = bits 4–5 + 4 × bit 22 (0 in replays written before docs/10) |

  To reconstruct the state at time t, take the latest record at or before t. Interpolate
  position and facing to the next sample.
* **`s`** holds shots fired since the previous sample: `[t, shooter, fx, fy, ax, ay, rounds]`
  flattened. `from` is the muzzle position and `a` is the aim point (not the impact).
  `rounds` is greater than 1 for bursts.
* **`h`** holds hits: `[t, shooter, victim, region, range_m]` flattened. `region` indexes
  `Head Neck Thorax Abdomen Pelvis ArmL ArmR LegL LegR`.
* **`n`** holds near misses: `[t, victim, miss_m]` flattened.
* **`g`** holds throws: `[t, thrower, x, y, kind]` flattened, where kind 0 is a
  fragmentation grenade and kind 1 is smoke. The time is the moment of the throw.
* **`b`** holds detonations: `[t, x, y]` flattened.
* **`w`** holds wounds: `[t, who, region, ais]` flattened.
* **`L`** holds unit-leader changes: `[unit, person]` flattened, where person is the unit's
  acting leader as the simulation has it (rb-sim `acting_leader`: the man his men take as
  leader; a routed leader is passed over, and a successor leads only once he knows the men
  before him are down) or -1. All units appear in the first sample; a change forces a sample,
  so each succession in the event log shows in the next sample. Files written before
  2026-12-08 hold the first able member instead, which can differ from the log.
* **`k`** holds smoke-cloud keys: `[id, x, y, sigma_m, height_m, centre_depth, kind]`
  flattened.
  * A cloud is keyed when it first appears. After that it is keyed when its quantised
    state changes, at most every 2 s. Interpolate between keys.
  * `id` is stable for the life of the cloud (born·10·1000 + source person).
  * `kind` is 0 HC, 1 WP, 2 Nb39, 3 black-powder smoke (a firing line's muzzle smoke) or
    4 dust (raised behind a vehicle driving on dusty ground, `[weather] ground = "dusty"`;
    docs/23). The id of a dust puff uses the vehicle's first crewman as its source.
  * `centre_depth` is the optical depth through the centre. A value of 3 or more is opaque.
* **`kx`** lists the ids of clouds that have gone.

The event lists are exact in time and are not subsampled. Only the person tracks and the
smoke keys are sampled.

### Order trace (v3)

What each person sent, received, adopted and why he acted, so that an apparently idle man can
be explained from what he knew at the time. Times are exact (not sampled).

**`msgs[k]`** = `{id, t, from, ch, to, order, re, dur, text}`: a transmission began.

| key | meaning |
|---|---|
| `id` | message id (unique in the run) |
| `t`, `dur` | start time and length, s. A voice order is 15 words: 6 s spoken, 7.5 s shouted |
| `from` | sender (person index) |
| `ch` | `voice`, `shout`, `whistle`, `hand` or `runner:<messenger index>` |
| `to` | addressee: `P<person>`, `U<unit>` (that unit and its sub-units) or `All` |
| `order` | id of the order the message carries, or null |
| `re` | for an acknowledgement (`Ack`), a request to repeat (`SayAgain`) or `Unable`: the id of the message it answers; else null |
| `text` | summary, e.g. `Voice shout → Person(1): Order Move` |

**`trace[k]`** = `[t, kind, who, msg, x, text]`, in time order except that the start-of-run
rows come first. `who` is a person index; `msg` a message id or -1.

| kind | who | msg | x | text |
|---|---|---|---|---|
| `recv` | receiver | message | understood: 0 clear (all of it), 1 partial (the gist, a detail missing), 2 garbled (understood as something else) | `a` addressed to him, `o` overheard |

A `recv` row of a reply (a message with `re`) has a 7th element: the reply as the receiver
understood it, `ack`, `unable` or `sayagain` (a garbled acknowledgement or `Unable` is heard as
a request to repeat). Files written before 2026-12-08 lack it; readers then take the kind
from the sent `text`.
| `lost` | intended receiver, or -1 for all | message | 0 | why: `masked by noise`, `signal not seen`, `broken off before the gist`, … |
| `interrupt` | sender | message | fraction said before he broke off (0–1) | (empty) |
| `adopt` | person | message it came in, or -1 for an order held from the start | order id | the task as he holds it, e.g. `Move to (230, 300)` |
| `active` | person | -1 | id of the order his controller now acts on, or -1 for none | (empty) |
| `reason` | person | -1 | index into `reasons` | (empty) |
| `refused` | person | -1 | 0 | `act: why`, e.g. `move: immobile` |

* `adopt` is logged where the order enters the person's belief. A man who overhears an order
  meant for someone else has a `recv` row (`o`) and no `adopt` row.
* A sender's knowledge of an order's delivery is what he has heard back: the `recv` rows, for
  him, of messages whose `re` is the order's message id (an acknowledgement or a request to
  repeat), each read as its 7th element says (what he understood, not what was sent). The observer's record is the addressee's `recv` and `adopt` rows. The inspector
  shows the two apart.
* To keep files bounded the export leaves out overheard receptions of anything but orders,
  losses on receivers already incapacitated, reasons that held for less than 1 s, and a
  refusal that repeats the person's previous one within 5 s. `rb trace` prints the full log.
* The active order of a person at time t is the order of his latest `active` row at or before
  t; its task text is that of his `adopt` row with the same order id. A person can hold
  several orders at once (a briefing with a timetable, an order waiting for its signal): the
  controller picks the one in force, and an `active` row is written whenever its pick
  changes, triggers included. The other orders he holds (his `adopt` rows) are the rest of
  his briefing. Files written before `active` rows existed have none; a reader then falls
  back to the latest `adopt` row, which is not always the order acted on.

### platforms and ptrack (v3, additive; docs/14-platforms.md)

Written only when the scenario has vehicles. `platforms[k]` (vehicle index k, the kernel's
`PlatformId`), as at the end of the run:

| field | meaning |
|---|---|
| `name`, `type`, `class` | label, type name (pack platforms.toml), `tank` / `assault_gun` / … |
| `side` | side index |
| `target` | optional, true for an uncrewed range target. These platforms are excluded from vehicle tallies |
| `hull` | `{length_m, width_m, height_m, clearance_m}`: the hull box, bottom `clearance_m` above the ground |
| `turret` | `{length_m, width_m, height_m, ring_x_m}` or null: the turret box, centred on the ring `ring_x_m` forward of the hull centre, on the hull roof |
| `crew` | `[[role, person index or -1], …]` by seat |
| `components` | `[[name, kind, part, [x, y, z], radius_m, state], …]`; state `Ok` / `Damaged` / `Destroyed` at the end |
| `hits` | `[[t, shooter, round, part, face, [x, y, z], plate_mm, los_mm, pen_mm, perforated, range_m, nearest component or -1, effects, obliquity_deg], …]` in time order; the point in the part's frame (hull: x forward, y left, z up from the ground under the hull centre; turret: from the ring on the hull roof, turned with the turret); `obliquity_deg` (angle of the strike to the plate's normal) is absent in older files |
| `slots` | `[[role, part, [x, y, z] seat, hatch (bool), eye_open_z], …]` by seat (absent in older files): where each man sits, whether he has a hatch, the height of his eye above the ground with his head out |
| `mounts` | `[[name, part, [x, y, z] muzzle, "gun" / "mg"], …]` (absent in older files) |
| `state` | `running`, `knocked_out`, `burning`, `destroyed` at the end |

`ptrack[s]` = `[t, x, y, heading, turret_bearing, state, …]`: one sample a second, five numbers per
vehicle in index order; bearings in rad (0 east, counter-clockwise); state 0 running, 1 knocked
out, 2 burning, 3 destroyed. Vehicle events are in `events2` with kind `vehicle` (hits, parts
disabled, fires, knock-outs, men getting out, men run over), not in the v1 `events`.

`pshots` = `[[t, k, mount, shooter, round, from_x, from_y, aim_x, aim_y, target_kind, target_id], …]`:
every shot of a vehicle's mounts (main gun and machine guns), in time order; these are not in the
persons' shots. `target_kind` / `target_id` (added later, absent in older files): what the
commander was engaging when it was fired: `"v"` a vehicle (index in `platforms`), `"p"` a person
(index in `persons`), `"a"` a point (the aim), `""` none (-1).

`ptask` = `[[t, k, why, target_kind, target_id, target_x, target_y], …]` (added later, docs/15):
vehicle k's task as its commander's doctrine gives it (`why`: "drive", "wait for the infantry",
"wait: infantry lead in close country", "overwatch halt", "engage tank", "HE on infantry", "HE on a
target the infantry showed", "back out of a frontal threat", …) and its target (kinds as in
`pshots`; the place is where the target was at `t`), written at the 1 s samples when either
changes. The viewer shows them in the vehicle inspector and draws a faint aim line from a
selected vehicle to its target.

`pstat` = `[[t, k, speed_mps, [person per seat or -1], [hatch open 0/1 per seat], parts, ammo, fuel_l], …]`:
vehicle k's state, written at the 1 s samples when anything in it changed (speed to 0.5 m/s).
`parts` is a string, one letter per entry of `components`: `O` working, `D` damaged, `X`
destroyed. `ammo` per mount: `[round in the breech or "", [[round, stowed], …], belt rounds]`.
A man is aboard (and not drawn as a figure) while a record lists him in a seat.
`fuel_l`: fuel aboard in whole litres, −1 when the type does not track fuel (added later; may
be absent).

`platforms[k].gun` (towed anti-tank guns only, docs/21 §8; absent otherwise) =
`{arc_deg, crew_full, detachment: [person index, …]}`: the carriage's traverse either side of the
trail, and the men of the gun's detachment in post order (No. 1, layer, loader, ammunition
numbers). They serve it on foot and are drawn as figures (never in a `pstat` seat).

`pgun` = `[[t, k, mode, trail_bearing, dug_in, sink_m, [serving person indices], last_fired, pushing, slew_to], …]`
(towed guns, docs/21 §8), written at the 1 s samples when anything changes: `mode` 0 limbered
(trail closed, can be pushed), 1 emplacing, 2 in action, 3 limbering; `trail_bearing` the
direction the trail legs point, rad (opposite the barrel's line, which is `ptrack`'s heading);
`dug_in` 0/1 and `sink_m` how far the gun sits down in its pit; the men at their posts serving
it; `last_fired` the time of its last round (−1 none): draw the muzzle flash and a dust cloud
from the muzzle brake for ~5 s after it (its shots are also in `pshots`); `pushing` 1 while the
men push it by hand (draw them at the trail and wheels); `slew_to` the bearing the trail is being
swung to (null if not).

`pshots`, `pstat`, `ptask`, the shot targets, `slots`, `mounts` and the hit obliquity were added later (still v3, additive);
without them the viewer takes the crew from `crew`, hatches shut, parts working.

The viewer (`js/vehicles.js`, models in `js/models.js`) draws each vehicle as a lit mesh at true
scale (enlarged in readable mode), built once per vehicle from its type and the spec's boxes
(custom silhouettes include the Sherman 75 / 76, Pz IV H, Panther, StuG III G, Centurion,
T-55 and T-62), tracks that scroll and wheels that turn with the distance run, paint by nation and
season, markings, the turret at its bearing, shadows from the sun close up, hatches open with the
man standing in them (a 3D figure close up, `js/figures.js`, which also draws the men), dust when moving, flash, blast and smoke when a mount fires, fire and a
smoke column when burning, a dark hulk when knocked out; hit marks at their points coloured by
result (perforated red, stopped amber, bounced pale blue) when zoomed in. At overview zoom each
vehicle is a map symbol in its side's colour. A cross marks knocked-out vehicles. Zooming in or
inspecting a vehicle reveals status badges for immobilisation, gun damage, fire and wrecks.
Clicking a vehicle (or Tab / Shift+Tab) selects it, and the inspector lists crew by
seat (in, head out, bailed out; wounded, down, killed), parts, ammunition and the hit list.

### v1 frames (unchanged)

`{t, p:[[x, y, status, nerve, posture, suppression, lod] per person], shots:[[t, shooter, fx, fy, ax, ay, rounds]], booms:[[x, y]], smoke:[[x, y, sigma, depth]]}`
`nerve` as in v2 (0–4; 4 falling back).

## Gallery manifest

`rb gallery --out DIR` writes the replays (each a normal v3 file, `--no-legacy`, by default
`--hz 1 --thin 6`, the close-combat exercises at `--hz 5`) and `DIR/index.json`, which `render/index.html` reads to offer a browser
(`?gallery=URL`, default `gallery/index.json` next to the page). Paths in it are relative to
the manifest.

`{format: "rb-gallery", version: 1, build, pack: {id, hash}, packs: [{id, hash}, ..], hz, thin_s, kinds: [..], total_bytes, entries: [..]}`

`pack` is the pack of the process that wrote the manifest (1944); `packs` lists every pack whose
scenarios are in it (scenarios of other packs are run by child processes, docs/06 §3.9), and each
entry's `pack` says which it was written with.

`kinds` lists the kinds in display order: `battle`, `historical vignette`,
`close-combat exercise`, `training drill`, `other`. `entries` are in that order. `kind` is the
older grouping, kept for viewers that predate `section`.

| entry key | meaning |
|---|---|
| `file` | replay file name, relative to the manifest |
| `parts` | optional: the replay's bytes split over these files (relative to the manifest, in order), for hosts that cap a file's size; a reader fetches and joins them instead of `file` |
| `scenario`, `description` | scenario name and its one-line summary from the registry |
| `status` | `"wip"` for a work-in-progress scenario. Such a replay also carries `status`, `title`, `subtitle` and, when specified, `biome` in its `meta` object for standalone viewing |
| `kind` | one of `kinds` |
| `title`, `subtitle` | the scenario's short title and its place/date line (`subtitle` may be empty) |
| `section` | where the browser lists it: `history`, `battle`, `drill`, `cqb` or `other` |
| `group` | sub-heading within the section, `""` for none |
| `biome` | the viewer's biome for the scenario (a key of `render/catalogue/biomes.json`, e.g. `summer`, `late`, `snow`, `flanders`), `null` for the era's default |
| `variant` | a short label for a non-default run (e.g. `umpire casualties 1/120s`), else empty |
| `seed` | seed of the run |
| `flags` | the variant flags that differ from the defaults, as `rb replay` takes them (e.g. `--limit 3600`, `--umpire-casualties 1/120s`) |
| `outcome`, `duration_s` | end of the run, as in the replay |
| `sides[k]` | `{name, strength, killed, wounded, incapacitated, broken}` at the end. `wounded` is wounded and alive. `incapacitated` includes the killed. `broken` counts the people routed at the end. If a side fielded vehicles, the entry also includes `vehicles_fielded` and `vehicles_knocked_out`, excluding range targets |
| `bytes` | size of the replay file |
| `build`, `pack` | build id and era pack (`{id, hash}`) that wrote it, as `meta.build`, `meta.pack`, `meta.pack_hash` |
| `options` | the replay's `meta.options` |

`title`, `subtitle`, `section`, `group` and `biome` were added with the presentation metadata on
`Scenario` (additive; same `version`). The viewer uses them first and falls back to
`render/catalogue/scenarios.json`, then to `kind` and the text before `:` in `description`, for
manifests without them.

The viewer's browser does not show `section` as is. It puts each scenario on one of four shelves
(render/js/browser.js `SHELVES`): *Historical battles* (`history`, and `battle` scenarios whose
`subtitle` carries a year, in date order), *Typical actions* (other `battle`), *Small fights*
(`cqb`) and *Training and tests* (`drill`, `other`). Shelves are tabs and eras are chips, and
both filter the list. Battles are sub-headed by era, the rest by `group`. The seeds of one scenario
and variant are one row, with one outcome dot per seed. The peek pane beside the list shows the
row under the pointer, or the one picked with ↑↓, in full: place, description, and each run's
result and losses. Enter opens it. `[ ]` step scenarios, and `, .` step its seeds.

## Streaming

`frames2` is designed so that it could arrive one sample at a time over a live stream:

* Each sample carries only deltas and events since the previous one.
* Static data comes first in the file (`terrain`, `terrain2`, `meta`, `units`, `persons`)
  and could be sent once as a header.
* A reader that joins mid-stream needs a keyframe. This would be a sample in which every
  person appears with absolute positions, which is what the first sample is today. The
  harness could emit one periodically; it does not yet.

## Not exported (not reachable, or not attempted)

* Exact bullet impact points. The world records the aim point, hits and near misses, but
  not where each round landed. The renderer jitters impacts around the aim point. This is
  decoration.
* Buildings, roads and natural ditches as features. Terrain has heights, vegetation, walls
  and excavations. Replays written before `excavations` existed drew foxholes and trenches as
  earth-wall rings or pairs; the renderer still recognises those by shape when a file has no
  `excavations` key (fallback only).
* Each person's view or beliefs beyond his orders (these are available through `rb probe`).
  Two that a viewer would draw: what a commander has been told of the enemy (`Belief::sightings`,
  docs/30: `rb belief-track` prints it) and where each man believes his comrades are
  (`Belief::friends`, docs/32: `rb friend-track` prints it). See the viewer notes at the end.
  Orders adopted are in the v3 trace.

## Horses (docs/22 §7)

Present only when the world has horses (additive; older readers ignore them).

- `horses`: one entry per horse, `[rider, type, blade, lance, withers_m, length_m, width_m]`:
  `rider` the person index of the man who rides it from the start, `type` the pack's horse id,
  `blade` the pack's blade id ("" none), `lance` 0/1, and its size, m.
- `hstat`: `[t, rider, gait, state, mounted, x, y, heading]`, written whenever a horse's gait,
  state or rider changes. `gait` 0 halt, 1 walk, 2 trot, 3 canter, 4 gallop; `state` 0 fresh,
  1 tired, 2 blown, 3 lame, 4 down, 5 dead; `mounted` 0/1. While mounted the horse is under its
  rider (draw it at his track position and facing, his body raised by the seat); `x, y,
  heading` are where it lies once it is not.
- `uform`: `[t, unit, state]`, written whenever the formation state reported by a unit's
  leader changes: `square_forming`, `square` (a battalion or company forming or in square), a
  squadron's `halted`, `walk`, `trot`, `gallop`, `charge`, `rally`; "" none.
- `events2` kind `horse`: horse events (a horse goes down or is killed, men ridden down or
  struck by a falling horse, a colour taken), with the rider or victim as the first person.

## Viewer notes: large maps and reading the ground (viewer only, no format change)

- Terrain level of detail: a grid over 200,000 nodes is drawn by chunks of 64 x 64 cells at the
  finest of four levels (every node, every 2nd, 4th or 8th) whose cells are at least 5 px across,
  chunks outside the view skipped (`js/scene.js` drawTerrain). `?lod=0` draws every node always.
- Opening view: when the whole map would be under 0.2 px a metre, the camera frames everyone at
  the start (2-98% of positions each way, and the objective) if that box is under half the map.
- Hillshade: below 0.6 px a metre the ground is shaded from the sun (`meta.sun`, else the default
  light) over slopes smoothed to two cells and mipmapped, three times exaggerated; `?hillshade=0`
  turns it off.
- Contour lines: `C` (kept in localStorage `rb.contours`; `?contours=1`) every 10 m, heavier
  every 50 m, from the replay's heights (their datum, not sea level).
- North arrow: true north. With `meta.sun` the map's +y is turned from true north by
  `az_deg - bearing_deg`; without it the map's +y is north. Scale bar up to 10 km.
- The sun stays where `meta.sun` puts it at t = 0. Moving it with the clock would need the
  scenario's `lat`, `lon`, date, time and UTC offset in `meta.sun` (the scenario has them,
  docs/11 `sun`; the replay does not carry them).
- Quality plate (the bar's ⚙ button, `js/quality.js`; `?quality=1` opens it): 3D men from 8 / 14
  (default) / 24 px tall or never, at most 100 / 200 / 400 (default) / 800; tank detail (low,
  balanced, high); sun shadows close up on (default) or off (soft blobs); trees: all (default),
  60% or 30% of the woods' trees (hedges whole). Kept in localStorage (`rb.fig3d`, `rb.fig3dMax`,
  `rb.tankDetail`, `rb.shadows`, `rb.trees`); URL parameters `fig3d`, `fig3dmax`, `tanks`,
  `shadows`, `trees` override for the page.

## Viewer notes: carried messages, rhomboid tanks, jungle (viewer only, no format change)

- Carried messages (`js/messages.js`): every message whose `ch` is `runner:<carrier>` is drawn while
  it is carried, from its `t` to the addressee's first `recv` row (or a `lost` row): a letter over
  the carrier, his way since he set out (his side's colour), a dashed line to the addressee, and a
  label at overview zoom. At the handing-over a ring pulses at the receiver for 30 s and the feed
  gets a line (event kind `report`, made by the viewer: who has whose message, sent when, how long
  on the way); finished journeys stay as faint dashed tracks when a replay has 12 or fewer. The
  inspector shows what a man carries and the reports he has received.
- Not in the replay, and read if it comes: a report's content, `msgs[k].report = {count, mounted,
  heading_deg (true bearing, or null), first_seen, observed_at, complete, at: [x, y], err_m}`
  (rb-core `belief::Sighting`, as carried by `Content::Report(Report::Sighting)`); the viewer
  writes it into the label, the feed and the inspector. What a receiver believes after a report
  (`Belief::sightings`) and what each man believes of his comrades (`Belief::friends`,
  `FriendMark`) are not exported (see "Not exported").
- Mounted men at overview zoom (a man under ~7 px) are drawn as a small horse-and-rider glyph in
  the side's colour instead of a dot.
- Rhomboid tanks (`js/models.js` `rhomboid`): a platform without a turret whose type or name
  names a Mark (Mk) I-V; tracks all round, sponsons with the guns at the replay's mounts, the
  Mark I's anti-grenade frame and steering tail; Solomon's four-colour paint (scheme 3).
- Canopy aid at load: when half the men or more start under vegetation 8 m or taller, the canopy
  opens translucent (as `V` would; trunks only hid the men as much at overview zoom), until the user picks a mode or `?canopy=`.
