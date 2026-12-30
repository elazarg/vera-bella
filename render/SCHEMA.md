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
  one sample every S s, and (since 2026-12-11, V4) makes them **keyed tracks** with a stated
  error bound (`meta.track_err_m`); see [frames2](#frames2s). A reader that does not know
  `track_err_m` draws a keyed file's men holding still between keys: test it.
* `rb gallery` writes a curated set of replays and a manifest, see
  [Gallery manifest](#gallery-manifest).

Coordinates are in metres: x east, y north, origin at the south-west corner. Heights are
metres above datum. Times are seconds since the start. Angles are radians, with 0 = east,
counter-clockwise.

## Top level

| key | v | meaning |
|---|---|---|
| `schema_version` | 2 | integer. Absent means v1 |
| `meta` | 2+3 | `{scenario, seed, dt, hz, attacker (side index), objective:[x,y], wind:[vx,vy] m/s (direction it blows toward), sides:[names], lod (fidelity policy on)}`. v3 adds `build` and `options`, see below. Additive, only where they differ from 1944 daylight: `era` (the pack id, e.g. `"1916"`, for a pack other than 1944) and `light: {ambient, flares:[{at:[x,y], from, until, radius_m, level}]}` (rb-core `Light`: light as a fraction of daylight's reach of the eye; 1 is day, the 1916 raid's dark night is 0.04; a flare lights a disc of `radius_m` at `level` from `from` to `until` s). Absent `light` means daylight. `light.change: {from, to, from_s, to_s}` when the light changes over the run (dawn, dusk; docs/23): the ambient level at t is `from` before `from_s`, `to` after `to_s`, log-linear between (rb-core `LightChange::at`); `ambient` is the level at the start. `weather: {rain_mm_h, ground}` (ground `normal`, `dusty`, `wet` or `mud`) when the scenario has weather (docs/23); absent means no rain, normal ground. `sun: {t, az_deg, el_deg, bearing_deg, dir:[x,y,z]}` when the scenario places the sun (docs/11 `sun`): the sun at time `t` (the start of the run): its true azimuth (degrees clockwise from true north) and elevation (degrees above the horizon, with refraction; negative below it), its bearing on the map (degrees clockwise from map +y) and the unit vector toward it in the map frame (z up). Since 2026-12-11 (V3) also the place and the time, so a reader can move it with the clock: `lat`, `lon` (degrees, north and east positive), `jd0` (the Julian day, UT, at t = 0), `utc` (that instant as `YYYY-MM-DDTHH:MMZ`) and `north_deg` (the map bearing of true north, degrees clockwise from map +y; 0: +y is north); the sun at t is NOAA's solar position at `jd0 + t/86400` (rb-core `Sun::at`, ported in render/js/sun.js). The scenario's local clock and UTC offset are not kept (rb-core `Sun` holds only `jd0`). The viewer lights the scene from the sun at the replay's time (elevation kept within 5-85°), from `dir` in files without `jd0`; absent, it lights the opening view from the left at the biome's elevation |
| `meta.track_err_m` | 3 | additive (V4, 2026-12-11), present only in keyed files (`--thin`, the gallery): the person records of `frames2` are keys to interpolate between, each man within this many metres (0.3) of his recorded track at every sample time; see [Keyed tracks](#keyed-tracks-v4) |
| `meta.sup_err`, `meta.near_per_man`, `meta.dust_err` | 3 | additive (V5, 2026-12-12), keyed files only: the other bounds of a keyed file, see [Keyed tracks](#keyed-tracks-v4): a man's suppression is within `sup_err` (0.5, on its 0-3.75 scale) of the key before; of his near misses only the nearest per sample is kept (`"sample"`); a dust cloud is keyed within `dust_err.rel` (0.15) of its spread and `dust_err.depth` (0.25) of its optical depth |
| `meta.look` | 3 | additive (V5): what things look like, from the pack (data/eras/<id>/look.toml): see [Looks](#looks-v5). Absent for a pack with no look and no base |
| `meta.sun.utc_offset_h` | 3 | additive (V5): the scenario's UTC offset, hours (its file's `sun.utc_offset_h`), so the viewer shows the zone time the sources use; absent when the file gives none |
| `terrain` | 1 | `{w, h, cell, nx, ny, sx, sy, height[sx*sy], veg[sx*sy], walls[]}`. The rasters are downsampled ×2, row-major from the south |
| `terrain.walls[k]` | 1+2 | `[ax, ay, bx, by, material, height_m, thickness_m]`. v1 has the first 5 only. `material` is one of `Stone Brick Earth Timber Hedge` |
| `terrain2` | 2 | full-resolution rasters, see below |
| `excavations` | 2 | dug positions (foxholes, trenches, weapon pits), see below. Additive: absent in older v2 files, and empty on maps without fieldworks |
| `obstacles` | 2 | obstacle belts (wire), see below. Additive: present only on maps that have them |
| `water` | 2 | `{depth_dm: [value, run, ...]}`: standing water depth at every node of `terrain2`, dm, run-length coded as `veg_h_dm`; the ground height there is the water's surface. Additive: present only on maps with `[[map.water]]` |
| `bridges` | 2 | `[{a:[x,y], b:[x,y], width_m}]`: bridge decks, centre line and width. Additive: present only on maps with `[[map.bridge]]` |
| `units[k]` | 1+2 | `{name, side}`. v2 adds `echelon`, `parent` (unit index or -1) and `members` (person indices in order of succession). Additive: `formation: "skirmish"` on a unit extended as a skirmish screen (a light company in open order ahead of its battalion, docs/07 §11.8; its men stand apart in pairs, out of the ranks); absent for every other unit. Additive (V5): `army`, the pack's army id the unit fights in (its side's army, or an allied army: rb-core `Unit::army`), the key of `meta.look.army` |
| `moments` | 3 | additive (V5): what happened, from the run's record: see [Moments](#moments-v5) |
| `care` | 3 | additive: casualty carry associations with pickup and release times, see [Casualty carry](#casualty-carry) |
| `grounds` | 3 | Optional [field day](#training-grounds) stations and clock records |
| `missiles` | 3 | additive (docs/66): guided missiles' flights, present only when the run had any; see [platforms and ptrack](#platforms-and-ptrack-v3-additive-docs14-platformsmd) |
| `relief` | 3 | Optional [battalion duty book](#battalion-duty-book) with assigned roles and dated events |
| `airlift` | 3 | Optional [patient transport](#air-ambulance) log and local flight track |
| `persons[i]` | 1+2 | `{name, side, unit, billet}`. v2 adds `weapon` (catalogue name), `wclass` (`Rifle Carbine Smg Lmg Gpmg Pistol Grenade None`) and `leader` (billet is a leader billet) |
| `frames` | 1 | 1 Hz full snapshots (see v1 frames below). Empty with `--no-legacy` |
| `frames2` | 2 | change-only samples at `meta.hz`, plus exact-time effects (see below) |
| `events` | 1 | `[t, text]` log lines |
| `events2` | 2 | `[t, kind, a, b, text]`. `a` and `b` are person indices or -1. For `care` events, they identify the carrier and patient. For `surrender`, they identify the prisoner and any recorded captor. |
| `prisoners` | additive | One entry per `surrender` event, in event order. See [prisoners](#prisoners). |
| `horse_contacts` | additive | One entry per person knocked down by a horse. See [horse contacts](#horse-contacts). |
| `outcome`, `scenario`, `summary` | 1 | strings |
| `duration` | 2 | simulated seconds at the end of the run |
| `stop` | 2+3 | Optional terminal observation. `rule` first matched at `met_s`. Recording ended at `end_s` with requested ceiling `limit_s` and standard gallery ceiling `gallery_s`. `at_limit` means the final check reached the ceiling. `deadline_rule` means the selected rule required that deadline. `run_on_s` gives the planned follow-up and `run_on_cut` indicates a shortened follow-up. A rule can be met at the ceiling independently of it. No terminal observation is shown during playback. |
| `msgs` | 3 | every message sent, see [Order trace](#order-trace-v3) |
| `reasons` | 3 | the distinct controller reason texts, indexed by `trace` rows of kind `reason` |
| `trace` | 3 | per-person order-trace rows, see [Order trace](#order-trace-v3) |
| `beliefs`, `fbel`, `ebel`, `fbel_vlq`, `ebel_vlq`, `vbel`, `gbel`, `sbel`, `bgfire`, `attn`, `prior`, `sightings`, `belstop` | 3 | the observer's estimates of people, vehicles and groups, warnings, expectations, reports and end of observation. See [Beliefs](#beliefs-v3-additive) |

### Prisoners

The historical event kind `surrender` covers two paths into captivity.
A person can act to surrender. An enemy can also
[take an isolated casualty prisoner](../crates/sim/src/kernel/capture.rs).
The aggregate `surrendered` includes both, even when someone later dies.
A wounded prisoner can appear in both counts.

Since 30 December 2026, the replay and `rb chronology` include the same
`prisoners` array whenever anyone becomes a prisoner. Each object contains
`t` in seconds, `person` as a roster index and `captor` as the enemy's
index for a captured casualty or `null` for a personal surrender. Zero
is a valid roster index. The capture rule logs the person and time, then
a note naming the captor. The exporter requires the note to follow the
event immediately with matching person and time.

In `events2`, a recorded captor also occupies the second person slot.
Earlier files put -1 there for either cause. When the array is absent,
the cause of a prisoner event is unknown, even if the old event text
says the person gave himself up. The viewer uses neutral wording then.

The side totals count living prisoners separately from the dead, people
down, people yet to arrive and those in action. The event takes effect
at its recorded time, which can precede the next position sample. A
later death moves the person to the dead count. The inspector retains
the earlier prisoner event and the link to the captor when known.
Rewinding before capture removes both. The viewer counts wounded and
pinned or worse as overlapping subsets of those still in action.
"Falling back" and "Routed" both contribute to "Pinned or worse".
The full-run validation report can also count wounds to people who
subsequently fell or became prisoners.

### Side names in the viewer

`meta.sides` preserves the original pack labels. The two Quatre Bras
scenarios in the Napoleonic pack inherit the Maida label `Armée de Naples`.
When that side has exactly one root unit with army `french` and a recorded
name, the viewer shows `French ·` followed by the regiment's name. The
derived `sideNames` array belongs to the viewer. The comparison uses the
original recording, including its unmodified side names.

### meta.build and meta.options (v3)

* `build` is the build that wrote the file: the git commit (12 hex digits) followed by
  `-dirty` if the working tree had uncommitted changes, or `unknown` when it was built
  outside a git checkout. Two files with the same scenario and seed but a different build
  may differ.
* `options` lists every effective option of the run, defaults included:
  `{scenario, seed, time_limit_s, us_quality, ger_quality, no_bar, no_mg, no_whistles, lod,
  umpire, hz, no_legacy, thin_s}` (`thin_s` added with `--thin`; absent in older files means 0).
  If either doctrine override is set to a nonempty list, `doctrine_off` and `doctrine_on`
  record the raw `RB_DOCTRINE_OFF` and `RB_DOCTRINE_ON` strings in application order.
  Older files did not record these settings.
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
| `way` | Optional road and track grid. Each run contains a code and count, in the same order as `veg_h_dm`. Code 0 means no way, 1 a track and 2 a road. Omitted on maps with no marked ways. |

The `way` grid records the final ground type after overlapping vegetation,
water and bridge layers. A bridge contributes road cells over the water.
Use the separate `bridges` records for the exact width and endpoints of a
deck. Older exports can omit `way` even when the ground contains roads.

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
  person on the field appears in the first sample; a man of a unit waiting to arrive (docs/11
  §2.7, rb-core `arrival`) appears first in the sample of his arrival, and a reader does not
  draw him before it (K7, 2026-12-13; before, he was written 50 km off the map).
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
    | 6–8 | movement | 0 still, 1 crawl, 2 walk, 3 quick, 4 rush (pace above 0.2 m/s, also recorded during slower active crawls since 8e1513b) |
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

#### Keyed tracks (V4)

With `--thin` (the gallery) the file says `meta.track_err_m` (0.3) and three things change:

* **Person records are keys.** A man's position and facing between two of his consecutive
  records are interpolated linearly in time (facing the short way round), and held after his
  last. A sample's record is left out only when, at that sample's time, the line between the
  keys either side passes within `track_err_m` of his recorded (0.1 m) position, gives his
  quantised facing when rounded (so heading is within half a step, 2.8°), and his packed state
  and ammunition equal the key before: every change of posture, status, nerve, pace, busy,
  suppression, grenades or ammunition is a key at the sample where it happens, exactly as
  before. A key equal to the one before is written when it ends a halt (`dx = dy = 0`). Keys are
  chosen greedily, each as late as the bound allows, at most 120 samples apart while a man
  moves. Since both the full track and the keyed one are linear between samples, the bound holds
  at every time, not only at the samples. The first sample still holds every man (absolute).
* **Smoke clouds** (`k`) are keyed the same way (centre and spread within 0.5 m or 5 % of the
  spread, the larger, height within 0.5 m, optical depth within 0.1 of the cloud's state at each
  sample written); a reader always interpolated
  between a cloud's keys, so no reader changes. A cloud born forces a sample.
* **Suppression is held** (V5, `meta.sup_err`): a man's suppression (bits 13-16) does not make a
  key by itself while it stays within 0.5 of the key before's (two quarter steps); every other bit
  of his state is exact as before. A reader holding the key before reads it within the bound.
* **Near misses** (V5, `meta.near_per_man`): of a man's near misses between two samples only the
  nearest is written (at its time and distance); the viewer draws a near miss as a puff at the man
  for ~0.9 s, so at 1 Hz it draws one per man per second as before, fewer puffs within the second.
* **Dust clouds** (kind 4, V5, `meta.dust_err`) are keyed within 15 % of their spread and 0.25 of
  their optical depth (other clouds as below).
* **Effects are smaller:** near misses (`n`) farther than 6 m are left out (the viewer draws a
  puff only within 6 m), numbers in the effect lists lose trailing zeros (`12.5`, not `12.50`:
  the same numbers), and with `--no-legacy` the v1 `events` list and the v1 rasters
  `terrain.height` and `terrain.veg` are empty (as the v1 frames; `terrain2` has them whole).

The viewer (js/decode.js) fills the samples between two keys of a man when the later key
arrives, so the rest of the viewer reads the same dense tracks as before. Measured (seed 1,
gallery settings, HEAD before and after): see the table in [Sizes](#sizes-of-keyed-files).

#### Sizes of keyed files

Measured 2026-12-11 on HEAD 1df0920 gallery exports (seed 1, `--hz 1 --thin 6 --no-legacy`),
keyed offline by the rules above (person keys, cloud keys with the 0.5 m bounds only, near
misses within 6 m, v1 events empty; the export's further cuts, the cloud bound relative to the
spread and the empty v1 rasters, not yet counted). Max error is measured against the full track
at every sample, decoded as js/decode.js does; load and heap from tools/shot.sh, same view.

| replay | before | keyed | person records | max position error | facing | states | load, JS heap before -> after |
|---|---|---|---|---|---|---|---|
| hougoumont-1815 | 35.07 MB | 15.64 MB | 16.2 -> 5.8 MB | 0.300 m | 0.5 step | exact | 23.4 s, 83 MB -> 24.5 s, 14 MB |
| valley-of-tears | 35.34 MB | 19.56 MB | 2.6 -> 1.2 MB | 0.300 m | 0.5 step | exact | 24.2 s, 142 MB -> 22.1 s, 57 MB |
| eagle-troop-73-easting | 19.55 MB | 14.38 MB | | 0.300 m | 0.5 step | exact | |
| lanzerath | 6.99 MB | 6.00 MB | | 0.300 m | 0.5 step | exact | |

Neither raw large file is under 10 MB. Hougoumont's person keys are mostly state
changes (suppression alone changes 183k times; it shows only as an inspector number), its near
misses within 6 m (4.9 MB) and the order trace (3.1 MB); Valley of Tears' dust clouds (5.6 MB
keyed), `pstat` (3.0), `trace` (3.1), `terrain2` (1.9), `ptrack` (1.8).
Viewer staging gzip-compresses large payloads for transfer. The viewer recovers the original JSON
bytes before decoding, with the same replay fields and track precision.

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
| `report` | additive (2026-12-11), only on a report whose content the export could read: what it said when sent, see below |

**`msgs[k].report`**: the content of a report as it was when sent: `kind` and its fields. Read
from the carrier when he is briefed (`runner:` messages: everything below), and, for a scout's
sighting told by voice, from what its receiver took (`sightings`). Other spoken reports carry
none (the comms model keeps a spoken message's content to itself).

| kind | fields |
|---|---|
| `sighting` | a scout's report (rb-core `belief::Sighting`, docs/30): `witness` (who counted), `count` (men he believes he saw), `mounted` (of them on horses), `heading_deg` (the way the body went, a true bearing, degrees clockwise from north; null if he did not see it move), `first_seen`, `observed_at` (s: the span he saw it), `complete` (he saw its end go by), `at:[x,y]` (where it was, its middle), `head:[x,y]` (its head), `err_m` (1-sd error of `at`) |
| `contact` | `count`, `side` (-1 unknown), `observed_at`, `at:[x,y]`, `err_m` |
| `formation` | `size` (`Unclear`, `Several`, `Dozens`, `Many`), `observed_at`, `at`, `err_m`, `extent_m` |
| `armour` | `observed_at`, `at` |
| `position` | `at` |
| `casualties` | `wounded`, `killed` |
| `ammo` | `fraction` |
| `mines` | `at`, `r_m` |
| `lane` | `a`, `b` |
| `command` | `unit` (he has taken command of it) |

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
| `adopt` | person | message it came in, or -1 for an initial order or a scenario cue | order id | the task as he holds it, e.g. `Move to (230, 300)` |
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
  losses on receivers already incapacitated, reasons that held for less than 1 s (except
  a reason change in the same tick as a message sent by that person), and a
  refusal that repeats the person's previous one within 5 s. `rb trace` prints the full log.
* The active order of a person at time t is the order of his latest `active` row at or before
  t; its task text is that of his `adopt` row with the same order id. A person can hold
  several orders at once (a briefing with a timetable, an order waiting for its signal): the
  controller picks the one in force, and an `active` row is written whenever its pick
  changes, triggers included. The other orders he holds (his `adopt` rows) are the rest of
  his briefing. Files written before `active` rows existed have none; a reader then falls
  back to the latest `adopt` row, which is not always the order acted on.

### Beliefs (v3, additive)

The exporter samples each person's `Belief` once a second. The header
`"beliefs":3` also appears when nobody has made an observation yet. An
empty set of marks is meaningful. Older exports may omit whole channels.
With `--thin`, `"fbel_of":"leaders"` means only the leaders' personal
estimates of comrades are present.

Large live windows can replace `fbel` and `ebel` by `fbel_vlq` and `ebel_vlq`.
Each replacement contains one string per holder in person-index order. Empty
strings are valid. Decode only the selected holder's changes, in order. The
alphabet is `ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/`.
Each character contributes five bits of an unsigned integer, least significant
group first. Bit 5 continues that integer. Each change begins with `t, key, k+1`.
Zero in the third field deletes the mark and ends that change. Otherwise read
signed `x, y, t-at` and, for `ebel_vlq` only, unsigned `err`. Signed fields use
zigzag coding (0, −1, 1, −2, 2, …). Round both dates to whole seconds,
ties to even, before subtracting. A key may exceed the signed 32-bit range.
See [writer](../crates/harness/src/export/belief.rs) and
[reader](js/observations.js). The mark semantics below are unchanged.

Each of the following numeric arrays is flat. Read changes in time order through
the requested time. Keep one record per holder for each of `sbel`, `bgfire`,
`attn` and `prior`, and one per (channel, holder, key) for the four mark arrays.
The holder `h` is a person index. A key is local to its channel. Never look
up its true position, affiliation, class or current state in another
track. `k = -1` removes a mark. Other values are bit fields. Times are in
seconds, locations and position errors in metres, rounded to whole units.

| Field | Width | Contents of each row |
|---|---|---|
| `fbel` | 7 | `[t,h,key,k,x,y,at]` for a comrade. Low two bits give 0 well, 1 pinned, 2 wounded or 3 down. Add 4 for a mark at most 2.1 s old and 8 for someone known to be aboard. |
| `ebel` | 8 | `[t,h,key,k,x,y,at,err]` for a person or sound. Bits are 1 in sight, 2 heard only, 4 down, 8 reported, 16 mounted, 32 identified hostile, 64 most recent evidence from sound. |
| `vbel` | 8 | Same fields for a vehicle or gun. Bits are 1 in sight, 2 heard, 4 believed knocked out, 8 reported, 16 friendly, 32 hostile, 64 armour, 128 gun, 256 identity known only by report, 512 report from a crewmate. A visible shape may still have no known side or class. |
| `gbel` | 8 | Same fields for groups. Bits are 1 recent direct impression, 8 reported, 16 friendly and 32 hostile. For even keys (twice the friendly element unit index), `k >> 6` gives strength capped at 511. For odd keys (twice the local formation slot plus one), it gives 0 unclear, 1 several, 2 dozens or 3 many. Error includes the spread of the group. |
| `bgfire` | 3 | `[t,h,at]` for the latest familiar background fire heard by this observer, sampled at `t`. `at` is in seconds to one decimal place. No identity, direction or location. Only generated by the habituation experiment. |
| `attn` | 8 | Optional `[t,h,start,end,kind,sector,at,during]` for the shared attention experiment. Use the kind codes below. Only sight and sound have a sector in the `sbel` convention. Other kinds use −1. Independently, `at` and `during` give the listening time and kind of focus when distant firing was heard without a bearing, or −1 and 0. |
| `sbel` | 6 | `[t,h,sector,direct,at,fire]` replaces the holder's previous warning. A sector from 0 to 15 runs counterclockwise from map east in 22.5° steps. The share of direct evidence is coded 0 below 25%, 1 below 75%, 2 otherwise. The strongest sector qualifies for 30 s at intensity ≥0.2. A missing direction has sector and observation time −1. Independently, `fire` is the time of the last incoming fire within 30 s, or −1. No range or target can be read from this row. |
| `prior` | 6 | Optional `[t,h,sector,source,kind,strength]` replaces an expectation. Sectors follow `sbel`. Sector −1 clears it. Source 0 means inferred from the holder's orders, 1 a briefing. Kind 0 means resistance, 1 infantry, 2 armour. Strength 1 means possible, 2 likely. |

`t` records the change. A `prior` row carries only a direction and a
guess about opposition. It adds nothing to the contact list or counts.
The writer reports “likely” while the [attention weight](../docs/11-scenario-authoring.md#210-expecting-opposition)
is at least 0.5, “possible” down to 0.15, then clears the row. Use the saved
changes directly. Files without `prior` supply no expectation. A warning
can coexist with the expectation and does not clear it.

The `attn` codes describe the observer's evidence. Kind 0 clears the focus,
1 is visual, 2 a sound, 3 a message and 4 a change of task. More specific
sounds use 5 for movement, 6 for an engine and 12 for gunfire. A clear
message uses 7 for an order, 8 for a contact report, 9 for an armour
warning, 10 for a formation report, 11 for a report about a place and
13 for several messages. Never read the original message to fill in a
missing detail. The `during` field uses the same codes.

An `attn` change becomes available at sample time `t`, just after a decision.
The commitment runs over `[start,end)` in simulation seconds. These times can
be fractional. A later row supersedes the previous one even if it cuts a
commitment short. Never show the unplaced report before `at`, attribute it
to a newer focus, or interpret the focus direction as a source of fire.
An earlier interval can be described in the past tense. An observer who
can no longer act has no active focus. Absence of the channel is normal.

Use map coordinates for all directional channels.
For a compass label, use `(90 − 22.5 × sector − north_deg) mod 360` degrees
clockwise from true north, with `meta.sun.north_deg` defaulting to zero.

For contact marks, `(x,y)` is the holder's estimate and `at` the
time of the underlying observation. The writer coalesces repeated samples
until displacement reaches the larger of 2 m and half the error, error
changes by the larger of 2 m and a quarter of its previous value, or a
flag changes. A current mark stays current until the next change. Loss of
sight writes the last observation time immediately. For other marks the
writer refreshes `at` when it changes by at least five seconds.

`sightings` is an array of objects `{t,h,sender,received_at,report}`.
Keep the latest report per witness available to that holder at the
requested time. The `sighting` entry in the message table above describes the report content.
`belstop` rows `[h,x,y,t]` preserve the time and location at which an
observer could no longer act. A conscious casualty can still receive
information. At the stop time, freeze the picture and let its marks age.
Older records with three fields use the first down or death event.

Live windows and replay pages carry forward each surviving mark, warning
and expectation with its original change time. `distances` supplies
the cumulative distance per person in metres at the first sample, so the
viewer can continue the same stride. A live window's optional
`motion_history` contains the preceding six seconds of person keys through
the first shared sample, using the `frames2` encoding with independent
deltas. An earlier key can anchor a long hold. The viewer uses this
context only to continue a turn, foot placement or change of stance.
Vehicle tracks can include up to 180 s before the start of the interval
for dust and track marks.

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
| `later_hits` | Optional. After the first 200 impacts, `[[t, shooter, round, perforated, range_m], …]` on this platform, in event order. |
| `loss` | Optional. The first knockout, including the seats and number of perforations then. |
| `slots` | `[[role, part, [x, y, z] seat, hatch (bool), eye_open_z], …]` by seat (absent in older files): where each man sits, whether he has a hatch, the height of his eye above the ground with his head out |
| `mounts` | `[[name, part, [x, y, z] muzzle, "gun" / "mg"], …]` (absent in older files) |
| `state` | `running`, `knocked_out`, `burning`, `destroyed` at the end |

Append `later_hits` to `hits` for a complete count on recent exports. Every row
counts, even when two hits share a time and a shooter. Times are elapsed
seconds, shooters are person IDs and ranges are rounded to metres. Only
`hits` includes impact locations. An older recording can end the detailed
list at 200 with further strikes still in `events2`. The viewer uses that
log only for a unique platform name and a matching sequence of the first
200 events. Otherwise it marks the count as a lower bound.

`loss` records the simulation rule that first set the knockout flag. A later
fire, dismount or impact cannot change that record. `perforations` counts
rounds through the armour up to that decision, including earlier events on
the same tick. In this example the commander was unconscious and the driver
seat was empty.

```json
{"t":485.50,"rule":"no_able_crew","crew":[[158,"unconscious"],null],"perforations":0}
```

* Possible rules are `target_perforated`, `destroyed`, `burning`, `gun_disabled`,
  `immobile_and_disarmed` and `no_able_crew`. The last two are for vehicles.
  The loss of the gun alone suffices for a crew-served gun. An empty
  detachment can return to an intact gun.
* Each seat is `null` or a pair of person ID and condition. Conditions are
  `able`, `dead`, `unconscious`, `out_of_action`, `cannot_walk` and `unable_to_act`.
  The viewer shows this record only from `loss.t` on. If the decision falls
  between samples, its seat list and observed incapacitations bridge the gap
  to the next corresponding sample. Missing records in older files carry no
  explanation of the loss.

`ptrack[s]` = `[t, x, y, heading, turret_bearing, state, …]`: one sample a second, five numbers per
vehicle in index order; bearings in rad (0 east, counter-clockwise); state 0 running, 1 knocked
out, 2 burning, 3 destroyed. Vehicle events are in `events2` with kind `vehicle` (hits, parts
disabled, fires, knock-outs, men getting out, men run over), not in the v1 `events`.

`pshots` = `[[t, k, mount, shooter, round, from_x, from_y, aim_x, aim_y, target_kind, target_id], …]`:
every shot of a vehicle's mounts (main gun and machine guns), in time order; these are not in the
persons' shots. `target_kind` / `target_id` (added later, absent in older files): what the
commander was engaging when it was fired: `"v"` a vehicle (index in `platforms`), `"p"` a person
(index in `persons`), `"a"` a point (the aim), `""` none (-1).

`ptask` = `[[t, k, why, target_kind, target_id, target_x, target_y, observer], …]` (added later, docs/15):
vehicle k's task as its commander's doctrine gives it (`why`: "drive", "wait for the infantry",
"wait: infantry lead in close country", "overwatch halt", "engage tank", "HE on infantry", "HE on a
target the infantry showed", "back out of a frontal threat", …) and its target (kinds as in
`pshots`; the place is where the target was at `t`), written at the 1 s samples when either
changes, or when responsibility changes. The trailing `observer` is the acting
commander's or gun leader's person index, −1 when absent. For older rows
without this field, the viewer uses the command seat. Outside Belief the
viewer shows tasks in the vehicle inspector and draws a faint aim line from a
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

`missiles` (guided missiles, docs/66 §1; additive, written only when the run had any) =
`[{serial, platform, mount, operator, round, target, launched, from, track, ended, end, how, lost}, …]`
in launch order, then any still flying at the end: `platform` the launcher's index in
`platforms` (for a man-pack team a `gun` platform: the launch rails; the operator is the person
`operator`, who sits up to 15 m away and holds the wire's other end at the control box),
`mount` its mount, `round` the missile's round name, `target` `["v", k]` a vehicle or
`["a", x, y]` a point, `launched` the time it left the rails at `from` = `[x, y, z]` (z m above
datum), `track` = `[[t, x, y, z], …]` its place every 0.5 s from the launch to the end (the
last sample is `end`), `ended` when and `end` where it ended, `how` "hit" (struck a vehicle),
"miss" (passed the target and struck beyond), "ground", "wall" or "in flight", and `lost` =
`[t, why]` when its operator lost control ("control lost: operator pinned", "… fell back",
"… broke", "… down", "… left his post", "… wire run out") or null. Draw the missile along
`track` (interpolated) between `launched` and `ended`, its wire from `from` to it (the wire
pays out behind it and lies on the ground), the flash at `from` and the burst at `end`. The
launch is also in `pshots` (round = the missile, aim = the target's place at launch: not the
missile's path) and its events in `events2` (kind `vehicle`: "launched", "control lost: …",
and how it ended).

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

## Looks (V5)

`meta.look` is the pack's `[look]` tables (data/eras/<id>/look.toml; crates/harness/src/export/look.rs),
its base's first and its own over them key by key, copied as they are, plus `bases`: the packs it
stands on, nearest first. Presentation only: no rule of the simulation reads them. The viewer reads
them before its catalogue (render/catalogue/*.json), which stays the fallback for packs and replays
without them; a man, wall or vehicle that neither describes is drawn as a plain neutral marker
(grey cloth, bare head, the weapon by its class) with its name in the labels, never as another era's
model. A new pack is drawn right by stating, in its own data:

| table | keys | what the viewer does with it |
|---|---|---|
| `look.era` | `label`, `long`, `year`, `biome` (a key of render/catalogue/biomes.json), `powder` (`black`, `smokeless`, `none`), `long_m` (a long arm's length), `bayonet_m`, `carry` (`port`, `shoulder`), `source` | the era's name in the browser (the manifest's `era_info`), the ground's palette (a scenario's own `biome` wins), the smoke of firing, a long arm's length |
| `look.army.<army id>` | colours `jacket`, `trousers`, `lower`, `boots`, `helmet`, `kit`, `pack` (`"none"`: no pack), `cross`, `cuff`, `plume`, `roll`, `skin`; `helm` (headgear shape); `armour`; `source` | the men of every unit whose `units[k].army` is that id |
| `look.weapon."<weapon name>"` | `arm`, `length_m`, `shield`, `shield_colour`, and any key of an army's look; `source` | the men who carry that weapon (`persons[i].weapon`), over their army's look |
| `look.platform."<type name>"` | `shape`, `model`, `paint`, `source` | a vehicle of that type (`platforms[k].type`) whose record has no `shape` / `look` of its own |
| `look.wall.<material>` | `shape`, `colour`, `source` (material `stone`, `brick`, `earth`, `timber`, `hedge`, as `terrain.walls`) | every wall of that material, at its own height and thickness |
| `look.obstacle` | `shape`, `colour`, `source` | every obstacle belt (`obstacles`) |

The fixed lists (the export's tests hold every pack's look to them):

* `arm`: `firearm` (the default for any weapon class but none), `long` (spear, pike, poleaxe, lance:
  `length_m` overall), `bow` (a stave of `length_m`, upright in the bow hand when he shoots), `shield`
  (a short arm of `length_m` and a shield: `shield` = `round`, `oval` or `kite`, `shield_colour`),
  `none`.
* `armour`: `none`, `plate` (steel from head to foot, drawn with a metal sheen; no pack), `mail`,
  `padded`, `bronze` (the last three by their colours).
* `helm`: `bare`, `cap`, `kepi`, `shako`, `pith`, `m1`, `m35`, `stahl`, `brodie`, `adrian`, `corinthian`,
  `bascinet`, `kettle`, `hood`, `fur`.
* vehicle `shape`: `turreted`, `casemate`, `rhomboid`, `half_track`, `wheeled`, `truck`, `towed`;
  `model` one of the detailed models of [Vehicle shapes](#vehicle-shapes-from-data-proposed-the-viewer-reads-it-when-present).
* wall `shape`: `stone`, `brick`, `bank` (an earth bank), `sacks` (sandbags, mealie bags), `boxes`
  (crates, biscuit boxes), `timber`, `hedge`.
* obstacle `shape`: `wire` (by the belt's kind, as before), `stakes` (sharpened stakes driven slanting,
  staggered rows across the belt's depth).
* colours: a name of render/catalogue/colours.json (`scarlet madder dark_blue navy light_blue green
  rifle_green white off_white snow black grey field_grey dark_grey khaki khaki_drill olive olive_drab
  dpm brown russet buff tan sand hide undyed linen steel bronze iron gold skin_light skin_dark wood`)
  or `[r, g, b]` (sRGB 0-255).

Each entry says where its look comes from (`source`), or that it is plausible and unchecked.

## Casualty carry

An optional `care` array records `{carrier, patient, pickup_s, release_s}` for each carry, in pickup order. `carrier` and `patient` index `persons`. A carrier is attached from `pickup_s` inclusive until `release_s` exclusive. A `null` release means the carry is still active at the end of the replay. Multiple carriers can have overlapping intervals for one patient. Both people retain their usual position tracks throughout. Without the array, each person is drawn independently.

An interval may also carry `litter: true`. When two active carriers of the same patient both designate a litter, the viewer draws one shared litter. Missing or false flags retain manual transport. The flag affects presentation only.

A centred litter with two simultaneous grips and releases and a recorded 2.2 m span supports a rigid translation in the viewer. The patient and both bearers share one axis. When exactly this pair is recorded and the three positions remain aligned, the viewer also draws the resting bed on the ground before pickup and after setdown. This extra display time does not extend the recorded attachment intervals. Staggered joins, manual handoffs and older off-centre records use the original poses. See the [practice transfer](../docs/research/support.md).


## Training grounds

The optional observer object `grounds` is identical in a recorded replay and
in a run of `rb grounds --json`. A missing object leaves older replays alone.

* `course` is `Shuttle`, `Pack`, `Relay` or `Dispatch`. `paint` enables tag scoring.
  `start_s` is the start signal on the absolute replay clock. `penalty_s` is a duration.
* Each item in `lanes` has ordered `stations`, one per leg. A station supplies
  a zero-based `runner` index into `persons`, ground points `start`, `board`
  and `line` in metres, the person's `briefing` (`Practice` or `Emergency`)
  and `offset_ds`. The board is amber when the absolute decisecond tick plus
  that offset, modulo `period_ds`, is below `amber_ds`.
* Lane `records` are ordered triples `[absolute_seconds,zero_based_leg,mark]`.
  `Start` grants the leg. `Board` is the stop and `Resume` the decision to move.
  `Clear` or `Colour` scores the crossing, with `Tag` on a scored paint mark.
  `Exchange` starts a handover. `Interrupted` resets it. `Pass` transfers the card.
  `Finish` includes any last hold. Keep the order at equal times.
* Lane `finish_s` is the absolute finish time or null. Subtract `start_s` to
  score. `work_kj` sums the active runners' energy on crossed legs. The viewer
  reveals it at finish and reconstructs tags from the records at the playhead.
  A dispatch finish releases the request. Read `airlift` for the outcome of the flight.

A paired gallery can include `course`, `briefing` and `paint` on each entry.
The viewer matches those fields and `seed` when switching one factor.

## Air ambulance

The optional `airlift` object describes one transport in the
[practice exercise](../docs/63-air-ambulance.md). Times are absolute seconds
from scenario start except for the duration `load_s`. Positions are metres.

* `patient` indexes `persons`. `pad` is the ground centre `[x,y]`.
* `events` holds ordered `[t,phase]` pairs. When timestamps match, the last
  entry at that time controls the view. A run can stop in any phase.
* `track` contains local `[t,y,altitude,pitch]` keys with increasing times.
  The helicopter faces north at the pad's x coordinate. Altitude is relative
  to the level ground and pitch is in radians. Interpolate the keys during
  local flight, including the final key at the outbound boundary. A cancelled
  run has an empty track.
* `available_again_s` is a projected time supplied only after hospital receipt.

The service records `Requested`, then `Cancelled`, `Delayed` or `Dispatched`.
A delayed flight can proceed to dispatch. The normal continuation is
`Approach`, `Landed`, `Loading`, `Boarded`, `Departing`, `Outbound` and
`Delivered`. An interrupted load returns to `Landed`. The ground track ends
at boarding. From that timestamp hide both patient and bed. A decoder that
ignores this extension may keep showing the last ground position. The two
`care` intervals still end at the bearers' release.

## Moments (V5)

`moments` = `[[t, kind, side, who, other, x, y, n], ...]` in time order (crates/harness/src/export/
moments.rs): the moments of the run read from its record (rb-sim `stats::record`, docs/38 §13.1),
chosen by kind, never by scenario. `kind`: per side `sight` (the first enemy man seen), `shot`,
`hit` (the first on an enemy), `casualty` (the first man out of the fight: `side` his); per unit
`rout` (its first man routed) and `surrender` (its first prisoner, by either route); every
`knocked_out` vehicle (`who` its index in `platforms`, `other` the man whose round went through).
`who` and `other` are person indices otherwise, -1 none; `x, y` the mark's own place or null (a man's
place at `t` is in his track); `n` the number of marks of that kind and key in the run (the first of
`n`).

The viewer (js/moments.js) marks them on the timeline with the units' states (`uform`: halted,
recoil, rally, retire, checked, square; a squadron's gaits left out) and the reports handed over,
and lists them beside it (`K`, the bar's Moments button): a line jumps to a few seconds before the
moment, centres the view on its place and selects the man. Replays without `moments` get the firsts
from `events2`.

## Battalion duty book

`relief` records the watch in [two blank-fire exercises](../docs/battalion-roles.md)
and [a fictional engagement](../docs/battalion-engagement.md).
`policy` is `auto`, `left`, `right` or `wait`. `relief_s` and `decision_s` are
instants on the simulation clock. `wait_s` is the optional delay. `load` and
`stock` count the carrying capacity and initial rounds at the store.

- `roles` holds rows of `[person, duty, unit]` with a person index and two
  display strings. A duty can be more specific than the underlying billet.
  The two `Post leader` rows are ordered left to right. Their unit names
  label the posts in the viewer.
- `events` holds `[t, kind, actor, other, post, request, rounds, text]` in
  time order. Actors are person indices. Post 0 is left and 1 is right.
  Request IDs start at 1. Absent other, post or request values use −1.
- Each live window includes the preceding events. Read only through the
  displayed time. A request joins the queue at `accepted`. A load leaves
  stock at `loaded`, reaches the post at `delivered` and is confirmed at
  `receipt`. An undelivered return credits `returned`. Events prefixed
  `aid_` describe the litter party.
- On watches with a reserve scout, the optional boolean `keep_scout`
  records the requested assignment. Only the `scout_kept` event confirms
  that the relief officer kept the scout with the squad. Its first two
  people are the officer and the scout.
- `escort` and `escort_released` name the quartermaster and the borrowed
  rifleman. `escort_lost` names the unavailable rifleman. `halt` and
  `continue` apply per person. `relay` and `takeover` name the new bearer,
  then the old one. They do not debit stock. A takeover before packing
  carries zero rounds. An `interrupted` exchange leaves custody unchanged.
- This log combines witnesses across the field. Belief hides it. A running
  simulation can branch on the dispatch choice. Saved recordings are read-only.

## Gallery manifest

`rb gallery --out DIR` writes the replays (each a normal v3 file, `--no-legacy`, by default
`--hz 1 --thin 6`, the close-combat exercises at `--hz 5`) and `DIR/index.json`, which `render/index.html` reads to offer a browser
(`?gallery=URL`, default `gallery/index.json` next to the page). Paths in it are relative to
the manifest.

A curated gallery can set `featured` to an entry's filename. The historical atlas
selects that entry before loading a replay. Other galleries can open it directly.
An entry's optional `opening` selects an initial viewing cue. Its `time_s` is in replay seconds.
Optional fields are a button `label`, playback `speed`, camera `zoom` in pixels per metre,
`rot` in quarter turns, a boolean `markers`, and either a person index `follow` or a
ground position `x`, `y`. The whole recording remains
seekable. The viewer offers the cue and the beginning as separate playback buttons.
The optional `opening.field` directs the aerial camera. Supply one
zero-based `person` or `vehicle` index and a nonempty `keys` array. Each
key is `[time_s, range_m, yaw_deg, pitch_deg, dx_m, dy_m, lift_m]`.
Times increase strictly. The positive range is measured to the point
of interest. Pitch measures degrees down from horizontal. Offsets are in
the map's x, y and vertical directions relative to the moving subject.
The viewer interpolates framing between keys and holds the first or
last key outside their interval. It always reads positions from the run.
`camera=aerial` and `camera=map` choose the projection. `tilt` sets the
downward angle in degrees and `shot=1` restores a directed view on a link.
`shot=0` disables automatic tracking.

For additional views of the same run, supply an array of cues in `opening.chapters`.
Each supplies a label and timestamp. The library can start on a cue, and
the player shows buttons for up to five valid cues or a menu for longer lists.
`chapter=N` in a link indexes the original `opening.chapters` array from zero.
`chapter=-1` starts at time zero. An explicit `t` or `moment` overrides the
chapter. Missing or invalid cues fall back to the opening. Supply a camera
position or follow index, rotation, zoom, marker setting and speed for a
reproducible view. Missing
settings retain the current view, except that each jump clears any previous follow.
Times outside the recording are ignored. These cues only affect playback.

A person cue may set `sel` to open the state inspector for a zero-based
index in `persons`. Use `follow` to move the camera with a person. The two
indices can differ. A `path` or `trace` cue takes precedence over `sel`.
A vehicle cue may set `veh` to inspect a zero-based index in `platforms`
and `followVeh` to follow a vehicle with the camera. A person selection
or follow takes precedence over its vehicle equivalent.

Set `trail` on a vehicle cue to open the path inspector. The optional
`compare` value on a path chapter is another seed in the same experiment.
Position samples come from `ptrack` for a vehicle or `frames2` for a person.
The common window ends at the current cursor. For example, in Montcornet
seed 16 this button compares the last five minutes with seed 2.

```json
{"label":"Compare 2e Cie 9","time_s":480,"veh":26,"trail":300,"compare":2,"fit_path":true,"paused":true}
```

Set `path` to a zero-based person index to select that person and open the
movement inspector. It takes precedence over `trace`. Optional `trail` values
are 60, 300 (default) and 900 seconds. A chapter with `fit_path: true` frames
the available movement when clicked. For example, this button pauses on
Rifleman 8 in the starter Brécourt recordings.

```json
{"label":"Rifleman’s path","time_s":240,"path":8,"follow":8,"fit_path":true,"paused":true}
```

A view link can set `sel=8&tab=path&trail=300&compare=2&play=0` to compare
with seed 2. A path link without an explicit camera frames the selected path.
The [gallery guide](gallery/README.md#trace-one-person) describes how samples
are measured and which other recordings can be compared.

A cue with `trace` set to a valid zero-based person index opens that person's order trace.
It can be combined with a fixed camera so several chapters show the same instant from
different accounts. Set `paused: true` on each cue that should wait for the reader.
The beginning button still plays from zero. Explicit playback and selection URL parameters
take precedence on initial load. Chapter buttons and the paused clock show tenths
of a second when needed. See the [guided relay and practice transfer](examples/index.json).

An entry may also include `film: {file, speed, cue_s, label}` for a recording of the source
scene. The film path is relative to the manifest. `speed` gives the simulation seconds per
second of footage, and `cue_s` is a time in the simulation. Closing the film returns the
interactive view to the corresponding replay time. Optional `caption` describes the
footage and `playback_rate` sets the native video's initial playback rate.

`{format: "rb-gallery", version: 1, build, pack: {id, hash}, packs: [{id, hash}, ..], hz, thin_s, kinds: [..], total_bytes, entries: [..]}`

`pack` is the pack of the process that wrote the manifest (1944); `packs` lists every pack whose
scenarios are in it (scenarios of other packs are run by child processes, docs/06 §3.9), and each
entry's `pack` says which it was written with.

`kinds` lists the kinds in display order: `battle`, `historical vignette`,
`close-combat exercise`, `training drill`, `other`. `entries` are in that order. `kind` is the
older grouping, kept for viewers that predate `section`.

| entry key | meaning |
|---|---|
| `file` | replay URL relative to the manifest. The file holds the payload when `parts` is absent |
| `parts` | optional: ordered payload files relative to the manifest, fetched instead of `file`. Join the bytes, then inflate them if they begin with the gzip signature `1f 8b`. The list can contain a single `.json.gz` file |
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
| `stop` | Same optional terminal observation as the replay. Null for a pending live run. |
| `sides[k]` | `{name, strength, killed, wounded, incapacitated, broken}` at the end. `wounded` is wounded and alive. `incapacitated` includes the killed. `broken` counts the people routed at the end. If a side fielded vehicles, the entry also includes `vehicles_fielded` and `vehicles_knocked_out`, excluding range targets |
| `bytes` | size of the original JSON file |
| `transfer_bytes` | optional: total size of the gzip payload across `parts`, for download progress |
| `build`, `pack` | build id and era pack (`{id, hash}`) that wrote it, as `meta.build`, `meta.pack`, `meta.pack_hash` |
| `options` | the replay's `meta.options` |
| `held_out` | additive (V5): the number of the scenario's validation bands kept back to test the model (`role = "held_out"`); the browser marks the scenario as a test. Absent: none |
| `site` | Optional historical location, date, campaign, source and scope from the scenario's `[site]` table |
| `look_for` | additive (V5): the optional "what to look for" string from the scenario file's top-level `look_for` key |
| `era_info` | additive (V5): the pack's `[look.era]` (`label`, `long`, `year`, ...), so the browser can name a pack its catalogue does not know |
| `sim.pending` | Optional. The local catalogue sets this to `true` when the browser runs a fresh experiment. `duration_s` is the scenario limit. Results and measured speed are unavailable at launch. |
| `live` | additive: `true` for an entry with no recording, simulated in the page ([LIVE.md](LIVE.md)). `file` is then a name only (`<stem>.live`), `bytes` 0, and `outcome`, `duration_s` and `sides` describe the measured run unless `sim.pending` is set |
| `sim` | additive, with `live`: `{args, persons, vehicles, speed, memory_mb, snapshots}`. `args` are the run's arguments as `rb replay` takes them; `speed` is how many times real time it ran in Node on the machine that listed it and `memory_mb` the engine's memory at the end; `snapshots[k]` = `{time, tick, file, bytes}` are saved points the run can resume from, files beside the manifest (gzip of the engine's memory at `time` as its difference from the memory at the start). The engine and the pack are `sim/engine.json` and `sim/<pack id>.pack.json` beside the page (gzip; the manifest's `sim` names the engine's hash and commit) |

`title`, `subtitle`, `section`, `group` and `biome` were added with the presentation metadata on
`Scenario` (additive; same `version`). The viewer uses them first and falls back to
`render/catalogue/scenarios.json`, then to `kind` and the text before `:` in `description`, for
manifests without them.

The browser derives History, Battalion duty, Training, Typical actions,
Small fights and Developer tests from the manifest, the site's date
and the kind of scenario. Search, collections, the atlas and the year
ruler filter those rows. A pending scenario with a historical site and
`status = "wip"` carries the First pass label. The source and scope come
from [the scenario](../docs/11-scenario-authoring.md).

Live rows collect setups of one battle. A setup is identified by
scenario and variant within the pack. Repeated seed templates use the
same seed input. The list keeps all underlying files and their URLs.
For recordings, a row can expose a seed picker and a chapter picker.
El Firdan also retains a choice of defending force. The manifest never
needs a fictional replay for explanatory text or a map.

Use ↑↓ to browse and Enter to start a run. During a run, `[ ]` step
through the visible rows. In a replay, `, .` step through its recordings.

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
* Beliefs about mines and clear lanes, and the full situation estimate.
  [Beliefs](#beliefs-v3-additive) includes the strongest recent direction
  of concern, the last incoming fire and a separate background expectation.

## Horse contacts

A replay and a chronology from the same run carry the same optional
`horse_contacts` list. Each row is one person knocked over by a horse.
The order follows the existing `horse` event notes about being ridden
down or struck by a falling horse. The notes retain their original
wording and rounded speeds. The table supplies the second identity and
the state just before the kernel puts the person on the ground.

| Field | Interpretation |
|---|---|
| `t` | Start of the tick, seconds. Multiple people can be struck in one tick. |
| `person`, `rider` | Roster indices of the person struck and the horse's assigned rider. Zero is valid. The rider may already have left the saddle during a fall. |
| `falling` | True for a sliding, fallen horse, which can hit either side. False for a ride-down. |
| `speed_m_s` | Speed used for this impact. A horse loses speed after each person it rides down. |
| `posture`, `reloading` | Posture and reload flag at impact. A request to stand can precede the impact within the same tick. |
| `in_square`, `broken` | Individual formation and nerve flags. A person can have both flags set. |
| `person_at`, `horse_at` | Two pairs of map coordinates in metres. The path test uses the horse's centre before its move or slide. |
| `facing_offset_rad` | Absolute angle in radians from the person's facing to that centre, in [0, π]. Zero means facing the horse. |

The table is omitted when there are no knockdowns. Earlier recordings
can lack it even when the text describes a strike. A sampled position or
posture alone cannot establish who was responsible, or whether a second
impact occurred between samples. A contact does not imply a wound.
The viewer follows each participant's events through the selected time.
The **Last horse contact** section links the person on foot to the horse's
assigned rider and vice versa. The time button pauses at the contact.
For simultaneous contacts the section shows each person struck in that
tick. **Earlier contacts** lists previous strikes. Moving the clock back
removes later contacts from both sections.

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
  squadron's `halted`, `walk`, `trot`, `gallop`, `charge`, `rally`; "" none. Since V4
  (2026-12-11) written for every scenario, horses or not, when any unit reports a state (rb-core
  `Controller::formation_state`, the one public accessor of a body's state): the place for a
  body's halt, recoil, rally or a section that is checked (N1, I4), which the inspector shows as a
  **Unit report** with the time of the last change. The report concerns the unit as a whole.
  A member may have left the ranks. The square outline estimates the extent of the unit,
  excluding people who are routed, down, dead, absent, prisoners or otherwise out of action.
  The individual flag at an impact comes from `horse_contacts`.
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
- The sun moves with the clock where `meta.sun` has `jd0` (V3, 2026-12-11): lighting, shadows
  and the hillshade follow it; older replays keep it where it stood at t = 0.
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
- A report's content (`msgs[k].report`, exported since V3): the viewer writes it into the label,
  the feed and the inspector.
- Mounted men at overview zoom (a man under ~7 px) are drawn as a small horse-and-rider glyph in
  the side's colour instead of a dot.
- Rhomboid tanks (`js/models.js` `rhomboid`): a platform without a turret whose type or name
  names a Mark (Mk) I-V; tracks all round, sponsons with the guns at the replay's mounts, the
  Mark I's anti-grenade frame and steering tail; Solomon's four-colour paint (scheme 3).
- Canopy aid at load: when half the men or more start under vegetation 8 m or taller, the canopy
  opens translucent (as `V` would; trunks only hid the men as much at overview zoom), until the user picks a mode or `?canopy=`.

## Viewer notes: beliefs, light, the sun, vehicle shapes (V3, 2026-12-11)

- **Belief** (`B`) shows the selected person’s picture. Selecting a vehicle
  uses its acting commander or gun leader. Choosing a seat switches to that
  person's own observations. Filled marks indicate current impressions.
  Hollow marks are older or indirect. Dotted circles indicate position
  error. A broad dashed blue arc shows an expectation until a warning
  or any unknown or hostile mark takes precedence. A solid orange arc
  shows a suspected threat. Neither arc carries distance. The scene, minimap and
  inspector share the same estimates. The viewer hides other actors,
  actual fire, movement trails, global counts and event lists. The terrain
  is a shared reference. Old recordings show only their saved estimates.
- Light the eye adapts to (js/weather.js `nightLight`): under 0.5 of daylight the scene keeps the
  night or dawn tint and its brightness is raised on a log scale of the ambient level, from 0.66
  of the day's at the night grade (0.04) to the day's at 0.5. `L` (kept in localStorage
  `rb.asLit`) shows it as lit (the earlier dimming). Day is untouched. The export's light is the
  simulation's and is not changed.
- The sun moves with the clock where `meta.sun` has `jd0` (js/sun.js, NOAA as rb-core).

### Vehicle shapes from data (proposed; the viewer reads it when present)

The viewer picks a vehicle model by a pattern on `platforms[k].type` + `name` (`m4|sherman`,
`panther`, `\bt-?55\b`, `Mk I-V`, ...). A new vehicle type needs viewer work, and a name that
happens to match draws the wrong model. Proposed: the platform record carries

| key | meaning |
|---|---|
| `shape` | the family, as an observer would sketch it: `turreted` (hull and a traversing turret), `casemate` (a fixed superstructure, gun in the front plate: StuG, Jagdpanzer, SU), `rhomboid` (tracks all round the hull, guns in sponsons: British Mk I-V), `half_track`, `wheeled` (armoured car, truck), `towed` (a gun on its carriage). The hull, turret, mount and seat geometry already in the record sizes it |
| `look` | optional: a model the viewer draws in detail, one of `sherman75 sherman76 pz4 panther tiger stug centurion t55 t62 t72 m1a1 bradley bmp1 mk1 rhomboid`; unknown ids fall back to `shape` |

The viewer (js/vehicles.js `specOf`) takes `look` when it knows it, else `shape` (`rhomboid`
draws the rhomboid; any other family but `turreted` the plain hull; `turreted` and absent: the
name pattern, then the plain hull with its turret), and the Mark I's steering tail and grenade
frame from `look == "mk1"` (else the name). Older replays are drawn exactly as before.

The change for the data (agent P2's files) and the export:
1. `data/eras/*/platforms.toml`, each `[[platform]]`: `shape = "turreted"` (Sherman, Panzer IV,
   Panther, Tiger, Centurion, T-55, T-62, BMP-1, M1A1, T-72 ...), `"casemate"` (StuG III),
   `"rhomboid"` (Mark I), `"half_track"` (M3), `"towed"` (the guns with `gun = ...`), and where
   a model exists `look = "sherman75"` etc. (`look = "mk1"` for "Mark I (male)").
2. rb-core `PlatformType`: `pub shape: Option<&'static str>, pub look: Option<&'static str>`
   (presentation only: no rule may read them); rb-data `platform.rs` reads both keys as
   optional strings (`shape` checked against the six names).
3. `crates/harness/src/export/replay.rs` `platforms_json`: after `"class":...` write
   `ty.shape.map_or(String::new(), |s| format!(",\"shape\":{}", json_str(s)))` and the same for
   `look`.

## Viewer notes (V4, 2026-12-11)

- Eras 1991 (Gulf War, biome `desert`), 1982 (Falklands, `moor`), 1879 (Anglo-Zulu War, `veld`,
  black powder) and 1415 (Agincourt) in catalogue/eras.json with uniforms by side name; the
  browser lists them by year with these names. Before, 1991 was drawn as 1944 on a green field.
- 1991 vehicles: `look` `m1a1`, `t72`, `bmp1`, `bradley`, or by name (`abrams|m1a1`, `t-72`,
  `bmp`, `bradley`): each from its own hull rings and turret profile (js/vehicles.js, models.js
  `WHEEL_X`, `TURRET_EXP`), US in CARC tan, Iraqi in sand-olive.
- Time of day under the clock: from `meta.sun` (`jd0`, `lon`): the scenario's zone time when
  `meta.sun.utc_offset_h` is present, else local mean time (UT + lon/15 h, labelled "local mean").
  **For zone time the export needs the offset:** the scenario format has it (`sun = { ...,
  utc_offset_h }`, rb-data `SunDef`), but rb-core `Sun` keeps only `jd0`; a field
  `pub utc_offset_h: f64` set in `Sun::new` and written by export/era_meta.rs as
  `meta.sun.utc_offset_h` would let the viewer show the clock the sources use.
- A unit's state (`uform`) beside its name in the man's label and the inspector's Unit row.
- To show a "what to look for" line in the browser's peek pane, set `look_for = "..."` in the
  scenario header. `rb gallery` copies the string into the manifest entry.
- Not drawn yet, waiting on the export: heard-only comrades (rb-core `FriendMark` has no error
  and no heard flag: `err_m: f64` and `heard: bool`, set by rb-senses when the mark comes from
  sound, would let `fbel` carry them as `ebel` does and the belief view draw a "?" circle);
  doors and windows of a building outline (`[map.openings]`, docs/36 §5, not in the format).
