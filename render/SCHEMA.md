# Replay schema (render ⇄ harness)

`rb replay` writes one JSON object, and `render/index.html` reads it. The renderer is a
pure consumer: it never calls the simulation, and everything it draws is either a field
below, an interpolation of one, or decoration derived from one (trees placed from the
vegetation raster, for example).

* **Version 1** is the original export, which `viewer/index.html` reads.
* **Version 2** adds fields and leaves every v1 field in place. A v1 reader ignores
  the extra trailing tuple elements and the extra keys.

```
rb replay --scenario NAME --seed N --out file.json [--hz N] [--no-legacy]
```

* `--hz N` (1–10, default 2) sets the sample rate of the v2 person tracks.
* `--no-legacy` writes `"frames": []`, which drops the 1 Hz v1 frames. These frames are
  the largest part of the file. The renderer needs only v2, but `viewer/index.html`
  needs the v1 frames.

Coordinates are in metres: x east, y north, origin at the south-west corner. Heights are
metres above datum. Times are seconds since the start. Angles are radians, with 0 = east,
counter-clockwise.

## Top level

| key | v | meaning |
|---|---|---|
| `schema_version` | 2 | integer. Absent means v1 |
| `meta` | 2 | `{scenario, seed, dt, hz, attacker (side index), objective:[x,y], wind:[vx,vy] m/s (direction it blows toward), sides:[names], lod (fidelity policy on)}` |
| `terrain` | 1 | `{w, h, cell, nx, ny, sx, sy, height[sx*sy], veg[sx*sy], walls[]}`. The rasters are downsampled ×2, row-major from the south |
| `terrain.walls[k]` | 1+2 | `[ax, ay, bx, by, material, height_m, thickness_m]`. v1 has the first 5 only. `material` is one of `Stone Brick Earth Timber Hedge` |
| `terrain2` | 2 | full-resolution rasters, see below |
| `excavations` | 2 | dug positions (foxholes, trenches, weapon pits), see below. Additive: absent in older v2 files, and empty on maps without fieldworks |
| `units[k]` | 1+2 | `{name, side}`. v2 adds `echelon`, `parent` (unit index or -1) and `members` (person indices in order of succession) |
| `persons[i]` | 1+2 | `{name, side, unit, billet}`. v2 adds `weapon` (catalogue name), `wclass` (`Rifle Carbine Smg Lmg Gpmg Pistol Grenade None`) and `leader` (billet is a leader billet) |
| `frames` | 1 | 1 Hz full snapshots (see v1 frames below). Empty with `--no-legacy` |
| `frames2` | 2 | change-only samples at `meta.hz`, plus exact-time effects (see below) |
| `events` | 1 | `[t, text]` log lines |
| `events2` | 2 | `[t, kind, a, b, text]`. `kind` is one of `hit died down nerve say command lod grenade smoke`. `a` is the actor and `b` the victim of a hit; either is a person index or -1 |
| `outcome`, `scenario`, `summary` | 1 | strings |
| `duration` | 2 | simulated seconds at the end of the run |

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

To draw a person: if he is inside a cut, his feet are `stand_depth_m` (posture standing) or
`depth_m` (kneeling, prone, down) below the ground, and only the part of his figure above
ground level shows. Persons' records do not repeat this; it follows from their position and
posture.

### frames2[s]

Each sample is `{t, p, s?, h?, n?, g?, b?, w?, L?, k?, kx?}`. Missing keys mean "nothing this sample".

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
    | 4–5 | nerve | 0 steady, 1 pinned, 2 shaken, 3 broken |
    | 6–8 | movement | 0 still, 1 crawl, 2 walk, 3 quick, 4 rush (pace while `vel` > 0.2 m/s) |
    | 9 | lod | his unit is simulated as a coarse element |
    | 10–12 | busy | 0 free, 1 reloading, 2 clearing a stoppage, 3 speaking, 4 throwing, 5 treating, 6 changing posture |
    | 13–16 | suppression | suppression = value / 4, clamped to 0–3.75 |
    | 17 | out of action | prisoner or fled |
    | 18–21 | grenades | grenades carried, clamped to 15 |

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
* **`L`** holds unit-leader changes: `[unit, person]` flattened, where person is the first
  able member or -1. All units appear in the first sample.
* **`k`** holds smoke-cloud keys: `[id, x, y, sigma_m, height_m, centre_depth, kind]`
  flattened.
  * A cloud is keyed when it first appears. After that it is keyed when its quantised
    state changes, at most every 2 s. Interpolate between keys.
  * `id` is stable for the life of the cloud (born·10·1000 + source person).
  * `kind` is 0 HC, 1 WP or 2 Nb39.
  * `centre_depth` is the optical depth through the centre. A value of 3 or more is opaque.
* **`kx`** lists the ids of clouds that have gone.

The event lists are exact in time and are not subsampled. Only the person tracks and the
smoke keys are sampled.

### v1 frames (unchanged)

`{t, p:[[x, y, status, nerve, posture, suppression, lod] per person], shots:[[t, shooter, fx, fy, ax, ay, rounds]], booms:[[x, y]], smoke:[[x, y, sigma, depth]]}`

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
* Each person's view or beliefs (these are available through `rb probe`), and the orders
  currently in force.
