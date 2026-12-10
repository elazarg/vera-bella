# 14 — Vehicles (platforms): design and first calibration

Status: first cut (December 2026). This covers what is built, how it is meant to be refined, what
was tuned and on what, and what is missing. The agreed design is docs/arch-review/arms.md §2.1–2.2.
The evidence and the data layout are in docs/13-armour.md, and the values come from
`data/eras/1944/drafts/platforms.toml`.

## 1. Model (rb-core `platform`)

- **World.** The world holds `World::platforms` (an arena; `PlatformId` is its index) and
  `World::aboard`, a side table with one `Option<Aboard{platform, slot}>` per person. The crew
  link is not a field of `Person`, so worlds without vehicles keep the same state digest. Both
  are empty when a scenario has no vehicles, and every new code path checks that first.
- **Type.** A `PlatformType` (pack `platforms.toml`, loader rb-data `platform`) has:
  - a hull box and an optional turret box, with the turret centred on the ring at `ring_x_m` on
    the hull roof;
  - plates per (part, face), split by height `z` where the draft gives several plates on one
    face (for example the Sherman's glacis and nose). Each plate has a thickness `Param`, a
    slope from the vertical and a quality;
  - components as spheres, each with `p_kill`, `p_fire` and an `external` flag (tracks,
    periscopes);
  - seats (`SlotType`): seat and eye in the part's frame, hatch, head-out eye height, vision
    ports `[az, half width, magnification]`, and the time to get out;
  - mounts: a gun with its rounds, load time and laying time, or an MG with its belt. Each mount
    names its operator and loader seats and its arc;
  - mobility: road and cross-country speed, reverse, turn and traverse rates, maximum slope,
    acceleration, mass, sound levels, and breach times per wall material.
- **Frames.** The hull frame is x forward, y left, z up from the ground under the hull centre,
  as in the draft. The turret frame turns with `turret_az` from the ring.
- **Rounds.** A `RoundType` has kind (AP, APCR, HEAT, HE, bullet), mass, muzzle velocity, G1 BC,
  a penetration table by range at `pen_ref_deg`, obliquity exponents (`n` up to 45°, `n_high`
  above) and a ricochet angle. It also has a filler, fragments, and an optional `weapon`: the
  catalogue weapon that fires it (infantry AT launchers).
- **Crew.** The crew are ordinary Persons with bodies, nerve and beliefs, seated by `aboard`.
  - `World::body_base` gives a crewman's base from his seat's eye.
  - `exposed_span` is empty when he is buttoned up. With his head out it is the top 0.45 m.
    Ballistics, blast and senses therefore treat crew correctly without special cases.
  - Personal fire and grenade throwing need the head out. Walking, changing posture and
    treating are refused aboard.

### Coarse and fine (P9)

A vehicle is **fine** when any of these holds:

- an able enemy on foot is within 300 m;
- it was hit in the last 60 s, or someone is boarding or dismounting;
- a crewman holds a seat;
- the fidelity policy is off.

Otherwise it is **coarse**. Then only the man who commands it (the commander, else the first
able man in the order gunner, loader, driver, bow gunner) perceives and decides, and his search
counts as one eye per able crewman (`Schedule::eyes`). The other crewmen are inactive in
`Sim::schedule`, as Element members are. Any hit of 20 mm or more, any perforation, boarding or
dismounting refines it at once and wakes the crew. Crew units are skipped by `fidelity::apply`,
because the vehicle's own policy governs them.

## 2. Kernel (rb-sim `kernel/platform.rs`, `kernel/platform_senses.rs`)

- **Acts.**
  - `Board{platform, slot}` takes the seat's exit time; the man is busy meanwhile.
  - `Dismount` takes the exit time, longer when his mobility is hurt. He is put beside the hull
    on his seat's side.
  - `Hatch(open)`, and `Drive{to, speed}`, which needs an able driver and a hull that can move.
  - `Traverse(bearing)`, and `FireMount{mount, at, round, rounds}`, which is laid and fired by
    the mount's operator seat whoever orders it.
- **Movement** runs after the men's, each tick:
  - sent somewhere new, it plans a least-time route round costly going and walls it cannot
    cross (§11), and follows its waypoints;
  - the hull turns toward the next point at the type's turn rate and slows to pivot;
  - speed is the speed of the going at the hull's front (§11: road, track, open, weaving among
    stems, pushing them over, or none) × slope (zero beyond the type's maximum slope), capped by
    acceleration and by braking distance;
  - **walls:** walls ≤ 0.8 m are climbed at 1 m/s. A material in the type's breach table
    (hedges: 10 s) holds the vehicle for the breach time, then a gap of hull width + 1 m is cut
    (`Terrain::cut_gaps`, which bumps `sight_version`). A free-standing masonry wall small
    enough (`push_wall_m2`: thickness × height of brick; stone counts 0.45/0.35 more) is pushed
    down into rubble (§12). Any other wall stops it, so tanks
    stop at banks and house fronts;
  - it burns fuel; out of fuel it cannot move (§13);
  - **other vehicles:** hull capsules may not overlap;
  - **men in the path:** an able man on foot steps aside. The vehicle halts for a friendly man
    who cannot. An enemy who cannot is run over (`RunOver` event, a crushing wound), unless he
    lies in a hole;
  - the turret turns at its traverse rate. The crew are carried: position from the seat, facing
    the first port's bearing.
- **Mount fire.**
  - Laying on a new target draws a range-estimation error with sd 20% of range (draft
    `fire_control.range_error_sd_frac`, grade D). Every round fired at the same target keeps 60%
    of the error (bracketing, grade T).
  - The laying error settles from 3 to 0.8 mrad over the gun's laying time, ×4 on the move
    (draft, grade D). It is worse for a hurt or suppressed gunner.
  - Gun dispersion comes from the data (0.25–0.30 mrad). Loading takes the gun's `load_s` ×
    the loader's handling; with no loader it takes 2.5×.
  - The round's flight is the existing point-mass ballistics (`BallisticsModel::fire_mount`),
    sighted at the estimated range.
  - Shots and sounds go out as for small arms (`Stimulus::Shot`, class `Cannon`).
  - HE rounds and infantry AT warheads burst where they end: their fragments go through the
    existing shell code, and their blast can disable external parts of vehicles nearby
    (`armour::blast_outside`).
- **Strike** (rb-effects `armour`):
  - `segment_hit` finds the first part and face that a round's path meets (ballistics `fly`
    tests vehicle boxes per segment, and a vehicle hit takes precedence over a man behind it).
  - The hit records the point in the part's frame, face, plate, obliquity, line-of-sight
    thickness, penetration, whether it perforated, range and the nearest part, even where the
    effects are coarse. It is kept in `Platform::hits` and logged as `Event::PlatformHit`.
  - **Defeat:** `t_los = t × quality / cos(θ)^n`, with `n` from the round (1.0 to 45°, 1.4
    above). Penetration is read from the round's table by range; HEAT does not fall with range.
    AP ricochets beyond 65°. A bullet without a table is stopped by any armour.
  - **A non-perforating hit** may disable an external part at the point (a track, a periscope).
    7% of large hits throw inner spall (docs/13 §4). The crew are shocked (near-miss stimuli).
  - **A perforation:**
    - the shot or jet runs on along its line and strikes the crew and parts it passes;
    - a 35° cone of spall follows (0.1 fragments per mm of calibre × (0.3 + margin));
    - a filler bursts 1 m in (300 fragments per kg);
    - each fragment strikes the first crewman (0.28 m sphere) or part on its line. A part is
      disabled with chance `p_kill × min(1, E/1.5 kJ)`, and ammunition or fuel then catches
      fire with `p_fire`.
  - **Mobility kill:** any engine, transmission or track out. **Firepower kill:** main gun or
    turret ring out.
  - **Fire:** the men inside are burned (0.03/s). An ammunition fire explodes at once with
    chance 0.3, else after 90 s. An explosion destroys the vehicle and kills or badly burns the
    men inside.
  - **Knocked out:** destroyed, burning, or both mobility and firepower gone, or nobody able
    aboard. A range target (`target = true`) is called knocked out at its first perforation.
- **Senses of vehicles** (kept apart from rb-senses):
  - **Sight:** a sight line to the turret top or mid-hull. The rate is
    `1/s × transmittance / (1 + (r/r0)²)`, with `r0` = 700 m × port magnification × √light,
    ×3 moving, ×6 firing (grade T). A vehicle once seen stays seen while the line is clear.
  - **Hearing:** the engine and tracks (`moving_db` / `idle_db` at 1 m, −20 log r, 0.004 dB/m)
    are heard 6 dB over ambient. Hearing gives a bearing (±10°) and a range (±40%).
  - A buttoned crewman sees vehicles only within his ports' arcs; with his head out, all round.
    Crewmen do not hear vehicles over their own engine.
  - What is perceived goes into `Belief::vehicles`, keyed `0xF000_0000 + id`, never into the
    infantry contacts. Existing doctrine therefore never shoots rifles at tanks by accident.
  - **Tank fright:** a man on foot who sees an enemy armoured vehicle within 300 m gains stress
    0.004/s × closeness (grade T).

## 3. Doctrine (rb-doctrine `tank.rs`)

- **`Crew`.** It runs in place of the infantry layers while a man is aboard.
  - The man who commands drives to his order's place.
  - He fights enemy armour first: the closest (×0.5 if its gun points at him), within 1,400 m,
    halting and firing AP.
  - Otherwise he fights infantry: MGs within 600 m (the bow MG within its arc), and HE at a
    group, an unseen man or out to 1,200 m. He fires HE and the coaxial MG on a
    support-by-fire or suppress target.
  - Armour whose shown face his gun does not beat (from the foe judgement: rounds' tables
    against the plates) is not engaged beyond 500 m (`AP_HOPELESS_M`).
  - A frontal threat (its gun on him, its front proof against his gun, his front not proof
    against its): he reverses 40 m out of its sight, shuts the hatch and holds 60 s.
  - Fire is held while the order says `fire_at_will = false` (an ambush), unless fire comes in
    or enemy armour comes within 400 m (`AMBUSH_M`).
  - The hatch is shut under fire or with enemy infantry within 150 m, and opened after 90 s
    quiet.
  - Every crewman gets out when the vehicle burns or is knocked out, once a round has gone
    through its armour, or when his nerve breaks under fire. On foot he first gets down behind
    the hull (4 m from it, away from the threat), then, after 45 s without fire, crawls 100 m
    clear.
- **`TankHunt`.** A man with an `anti_tank` weapon, not pinned or worse, works toward an enemy
  armoured vehicle he knows of within 400 m. He goes to a point at firing range off its flank,
  on his own side of it, crawling inside 200 m. Within 90 m of a visible vehicle he kneels, aims
  for 2 s and fires.
- **Doctrine tables.** `DoctrineParams` weapon tables have no rows for `AntiTank` or `Cannon`:
  their open and max ranges are 0, so infantry drills never use them on men.

## 4. Data and scenario format

- **`data/eras/1944/platforms.toml`.** M4A3(75)W and Pz.Kpfw. IV Ausf. H from the draft, with
  their rounds (M61 APC, M48 HE, Pzgr. 39, Sprgr. 34) and the infantry AT rounds (M6A3 rocket,
  Panzerfaust 60 head, RPzB.Gr. 4322).
  - Every entry has a grade and a source; the header lists the translations from the draft.
  - The German MG 34 is stood in by the catalogue's MG 42.
  - Added since: M4A3(76)W, Panther A and G, StuG III G and their rounds (76 mm M62, M93
    HVAP, M42A1 HE; Pzgr. 39/42, Sprgr. 42), the .50 M2 HB on the Shermans' cupolas
    (`head_out`: fired only with the operator's head out). The Pz IV's Schürzen and the
    Tiger are left out.
- **`weapons.toml`.** The infantry AT launchers (M9, Panzerfaust 60, Panzerschreck), class
  `anti_tank`, are appended at the end so earlier weapon ids keep their values.
- **Pack loading.** `drafts/` is not read as part of the pack (rb-data `from_dir`).
- **Scenario `[[platform]]`.**
  - Keys: `label`, `type`, `side`, `at`, `facing`, `name`, `quality`, `crew` (fewer than the
    seats), `hatch_open`, `crew_weapon`, `target` (a crewless range target), and
    `order` / `[[orders]]` / `[[platform.timetable]]` as for a force.
  - The crew are a unit of their own, with billets by seat (Commander, Gunner, Loader, Driver,
    BowGunner: `org/roles.toml`; a pack without vehicles may leave them out), seated in order
    commander, driver, gunner, loader, rest. Every crewman holds the orders.
  - Burns, the ammunition exploding and run-overs are put down to the firer of the last round
    through the armour (or the driver), so the hit list and kill causes read right.
- **Area fire.** `[[munition]]` entries appended to `weapons.toml`: 105 mm HE M1, 10.5 cm FH 18
  HE, 8 cm Wgr. 34 (masses graded, fragment data estimates), fired by a scenario's `[[fire]]`.
  Smoke rounds (December 2026, docs/23 §2): 81 mm WP M57, 75 mm WP M64, 8 cm Wgr. 34 Nb and
  7.5 cm Nbgr. carry `smoke = { kind = "wp" | "hc" | "nb39", grenades = PARAM }`: where one
  lands its small burster's fragments fly as for HE, and the kernel calls
  `ObscurantModel::shell`, which puts round(grenades) grenade clouds of that kind (rb-effects
  `smoke`) scattered round the burst (SHELL_SMOKE_SPREAD_M, 6 m, D); WP burns men within
  WP_BURN_RADIUS × sqrt(grenades). No 60 mm smoke round: the US 60 mm had none in 1944 (M302
  WP came after the war). The replay shows them as any smoke cloud (`Event::Smoke` at the
  burst, the clouds in the smoke samples): no new field.
- **Run summary.** `RunSummary::vehicles`: fielded, knocked out, destroyed, cause (gun AP,
  infantry AT, other), range of the killing round, crew and crew hit, strikes and perforations,
  per side. It is cut from `rb fingerprint-one`'s digest. Report lines and validate metrics
  (`attacker_vehicles_lost`, `defender_vehicles_lost`, `vehicles_lost_to_infantry_share`,
  `crew_hit_per_vehicle_lost`) read it.

## 5. Replay and viewer

- **Replay.** It gains `platforms` (static record, components and hits at the end) and `ptrack`
  (1 s poses), with vehicle events in `events2`; see render/SCHEMA.md.
- **Viewer.** `render/js/vehicles.js` draws vehicles at true scale: hull and turret boxes in the
  side colour (dark when knocked out, red when burning), the gun, and a mark per hit at its
  point (green stopped, red perforated). Selecting a crewman shows his vehicle's crew, parts
  out and hits in the inspector. Vehicles are outlines, not sprites or models yet.
- **`rb run --log`.** It prints vehicle shots, strikes, states, bail-outs and run-overs, and a
  final line per vehicle.

## 6. Training field: `drill-tank-range`

- **Setup.** Two M4A3(75)W drive 600 m with fire held: open field, a gentle rise, past a wood,
  through a 2 m hedge. From 150 s they hold a firing line and engage three crewless Pz IV H
  targets at 300 m (frontal), 650 m (side-on) and 1,000 m (frontal).
- **Seed 1.**
  - The hedge was breached at 88 s and 98 s; the section reached the line at ≈ 150 s.
  - Results by target:

    | Target | Range, aspect | Rounds | Result |
    |---|---|---|---|
    | 1 | 300 m, frontal | 3 | 2 stopped (83–84 mm line of sight against 82 mm penetration: the 80 mm driver plate is marginal for the M61 at 300 m), the third perforated |
    | 3 | 1,000 m, frontal | 3 | hull front stopped (82 mm against 69), turret side stopped, turret front (50 mm) perforated |
    | 2 | 650 m, side | 1 | side (30 mm) perforated with the first round |

  - In all: 10 rounds for 7 hits and 3 kills in 20 s of shooting.
- **Before tuning,** the 1 %-of-range scatter of the believed position made the aim point jump
  ±10 m at 1,000 m (8 rounds per hit). Seen vehicles are now believed where they are; the range
  error is the gunner's.
- **Targets off the line of advance** (added with §11-13): the three targets above are all
  ahead, so turrets never traversed far. Three more stand 40° left at ~400 m (frontal), 70°
  right at ~500 m (side-on) and abeam right at ~750 m (frontal to the line). Seed 1: after the
  300 m target, Sherman 1 traverses 40° left and kills the half-left target with its first round
  (side, 400 m), Sherman 2 swings 90° right to the abeam target (turret front, 740 m) and then
  to the side-on one (490 m); the 1,000 m target falls to the eighth round and the 650 m one
  last. All six in 3 min 30 s of shooting.
- **Assessment.** Hit chances are probably too high on stationary targets after bracketing
  (docs/13 §2.4: first-round 20–50% at 1,000 m). The next fit should use more seeds and a
  hit-rate table by range and round number.

**Dust (docs/23, December 2026).** On dusty ground (`[weather] ground = "dusty"`) a vehicle
leaves a dust puff at its tail every 8 m driven (`DUST_PER_M` 12 m² of extinction per metre,
grade D), which drifts with the wind, grows and settles with a 60 s time constant (rb-effects
`DUST_*`, smoke kind `Dust`, replay `k` kind 4). Training field: `drill-tank-dust`, the range
drill with the wind blowing the section's dust up the range.

### 6.1 Gunnery range: `drill-tank-gunnery`

Eight lanes 1.5 km apart, one tank against one frontal crewless target per lane: Sherman 75 at
400 / 800 / 1,200 m, Pz IV H at 800 / 1,200 m, Panther A at 800 / 1,200 m, Sherman 76 at 800 m.
Fitted on the Sherman 75 against docs/13 §2.4 (M61 first round 35-50 % at 1,000 m), 30-50 seeds:

| Change | Result |
|---|---|
| range error 0.20 -> 0.11 of range (drawn per new target) | M61 first round ≈ 0.40 at 1 km (0.10 gave 0.48, 0.12 gave 0.33); 400 m ≈ 0.97 |
| bracketing keeps 0.6 -> 0.5 of the error per round | second-round gain ≈ 2× (0.4 gave 2.5×, 0.6 1.5×) |
| lay settles 3 -> 0.5 mrad over the laying time, first round waits for it | (was a fixed 0.8 mrad) |

Out of sample: KwK 40 ≈ 0.5 and KwK 42 ≈ 0.6-0.65 first round at 1 km (higher velocity,
flatter trajectory), inside the docs/13 ranges.

### 6.2 HE against men in cover: `drill-tank-he`

Three Shermans fire HE (and MG) on a German platoon at 300 m for 240 s, one lane each: behind a
1.2 m stone wall, prone in the open, in a trench. Before: HE passed through walls (its energy is
above a wall's stopping threshold) and burst behind them. Now a vehicle's HE has an impact fuze
and bursts on the near face of the first wall or vehicle it strikes, at the height struck.
10 seeds: men down per HE round 0.02 behind the wall, 0.22 in the open (MG included), 0.08 in
the trench.

With walls that take damage (§12) lane 1's wall (stone, 0.4 m × 1.2 m) is holed by the fifth
round on one spot (0:29), breached for a man at 0:54 and comes down over 3 m at 3:39 (seed 1;
the 42nd HE round in the lane, most of them on that spot).

## 7. Singling (`singling`, ready) and Kommerscheidt (`kommerscheidt`, held out, ready)

### 7.1 Singling, half scale (docs/13 §6.1)

- **Setup.** 7 M4A3(75)W start 1.15 km south of the village; 28 armoured infantry (riders not
  modelled) start dismounted at the hedge south of the town. Three German platoons (102 men):
  two at the windows of the south house fronts (6 m stone walls with 1 m sills, one man per
  window), one in the street; a Panzerschreck team. Panther A in the street's west end facing
  down it, Panther G on the ridge 1.1 km north, StuG III G behind the east garden walls; the
  village tanks hold fire (an ambush). Area fire: US 105 mm preparation on the gardens (54
  rounds, 0-180 s), two German 81 mm mortars on the approach, a 5-minute 10.5 cm concentration on
  the south edge. At 1,000 s three Shermans push through the lanes into the street (the
  afternoon, compressed). Default time limit 30 min.
- **Before → after** (6-10 seeds each):

  | Version | US tanks lost (of 7) | German AFVs lost (of 3) | US incap. | German incap. | Notes |
  |---|---|---|---|---|---|
  | first build: US tanks start 850 m off in view, village tanks fire at will | 7 (all within 4 min) | 0 | — | — | the west-end Panther kills every Sherman at 850-950 m; frontal M61 hits on the StuG and Panther all fail |
  | village tanks hidden and holding fire, US start 1.15 km | 1-2 | 1-2 | 4-21 | 79-97 | 105 mm preparation and tank MGs annihilate Germans kneeling in the gardens |
  | Germans at windows with sills | 1-3 | 1 | 6-24 | 41-65 | the US stay at the south edge; ridge Panther never fires |
  | three tanks push into the street; crews bail out on perforation, behind the hull first | 2-6 | 0-1 | 16-33 | 39-76 | street tanks lost to the west-end Panther at 110-360 m |
  | final (prep off the StuG, push at 1,000 s, 30 min; 10 seeds) | 1-6, mean 3.2 | 0-2, mean 1.1 | 9-30, mean 21 | 32-97, mean 58 | |

- **Final against the bands** (validation.toml, halved from §6.1):

  | Band | Range | Final | |
  |---|---|---|---|
  | village not cleared | 0-0.3 wins | 0 of 10 (all time limit) | in |
  | US mediums lost | 1-4 | 3.2 | in |
  | German AFVs lost | 0.5-2 | 1.1 | in |
  | share lost to infantry AT | ≤ 0.25 | 0.14 (6 of 43: Panzerschreck on Shermans at ~60 m) | in |
  | US incapacitated | 5-20 | 21 | just out (high) |
  | crewmen hit per vehicle lost | 0.4-2 | 2.0 | at the edge (high) |
  | Germans surrendered | 5-40 | 4.8 | just out (low) |

- **Signs.** Kill causes are gun AP from the village tanks at 100-150 m (west-end Panther on
  the tanks at the garden lanes, StuG on the eastern tanks), 110-360 m in the street, and the
  StuG on the right-hand tank at 700-870 m during the approach when the preparation lands
  near it; Shermans kill the StuG with side or lower-front shots at 85-150 m; frontal 75 mm hits
  on Panthers fail; the Panther is never killed (historically two). The US hold the south edge
  and the gardens and never clear the street: the outcome is right. Crews lost after bailing
  out are mostly shot by German infantry from the windows at 40-80 m: the excess over ~1 per
  tank. The ridge Panther rarely engages: the street tanks are masked by the north house fronts.

### 7.2 Kommerscheidt, held out (docs/13 §6.2)

- **Setup.** Three M4A3(75)W, two bazooka teams and three US platoons (120 men) hold the
  village; five tanks (three Pz IV H, two Panther A) and two German platoons come from the SE,
  1.1 km off. Tanks at full scale, infantry at half.
- **As first built, with Singling's parameters (6 seeds): fails.** The Shermans stood at a
  wood's edge in view; the German tanks saw and killed all three at 1.06-1.17 km within the
  first minute (Pz IV 75 mm through the Sherman's front at 1.1 km, which is right for the gun);
  the Germans took the village in every run at 16-19 min; US 111-120 incapacitated, Germans 1-8.
- **Diagnosis.** Two departures from the source, not from the model. The US infantry were
  prone in the open while the source has them dug in, and German HE and MGs at 300-1,000 m
  killed them. Fleig's tanks were in a draw that the text sketch gives no terrain for, and they
  engaged the German tanks only as these came close.
- **Corrected scenario, no parameter changed** (10 seeds, 30 min):
  - every US infantryman is written out with a foxhole;
  - the tanks stand masked behind the houses (a stand-in for the draw) with fire held.

  The village holds in 10 of 10 runs (9 time limit, 1 attacker broken). German tanks lost
  0-2 (mean 1.7; band 1-6). US tanks lost 1-2 (mean 1.8; band 0-3; none historically). The
  signs match the source: Sherman flank shots on the Pz IVs at 300-450 m, a Panther killed by
  a side shot at 30 m, a bazooka kill at 27 m in one run, and frontal hits on Panthers failing.
  US infantry casualties are heavy (44-76 of 128; the source says "numerous").
- **Validated over 60 min** (validation.toml `[[run_limit]]`, December 2026; was the
  default 30): since the physique (docs/19) the grenadiers need ~30 min to cross the open
  slope, so 30-min runs ended as the fight for the village began. The gallery replay runs 60
  min too. A validation run costs ~128 CPU-s instead of ~64. Numbers: docs/23 §2.
- **Refit across both: none.** Kommerscheidt passes its bands with Singling's parameters once
  the scenario follows the source. The remaining misses (Singling's US and crew casualties,
  surrenders) are not touched by a refit on one battle.

### 7.3 Consistency, coarse against fine (P9)

`rb lodcheck` gained vehicle metrics: strikes, perforations and vehicles knocked out per side.
On `singling` (8 paired seeds, 20 min) it reports:
- first shot, strikes on German vehicles, perforations and knock-outs on both sides:
  identical;
- US strikes: −7 ± 9, consistent;
- US incapacitated: +0.75 ± 0.72, flagged DIFFERENT at the margin (infantry, not vehicles).

`drill-tank-range` is an exercise, which runs all-fine either way, so it does not test the
switch.

### 7.4 What was tuned, and on what

| Parameter | From → to | On |
|---|---|---|
| spall fragments | 0.25 × calibre × (0.6 + margin) → 0.1 × calibre × (0.3 + margin) | singling-lite: 5–10 wounds per perforation → ≈ 1–2; target ≈ 1 crew casualty per tank lost (docs/13 §4.2) |
| filler fragments | 1,500 → 300 per kg | same |
| part kill per fragment | p_kill → p_kill × min(1, E/1.5 kJ) | drill: one perforation disabled 8 of 14 parts |
| internal showers | struck external parts (tracks) → interior parts only | drill |
| burn rate inside | 0.25/s, 600 J → 0.03/s, 200 J | singling-lite: crews burned before the 5–15 s bail-out (draft) |
| settled lay error | 0.3 → 0.8 mrad | drill: nearly every shot hit after the first |
| bracketing | 0.45 → 0.6 of the range error kept per round | same |
| tank AP opening range | 1,200 → 1,000 → 1,400 m | singling-lite: the ridge tank never fired (historically 1,100–1,300 m) |
| believed position of a seen vehicle | ±1 % of range per look → as seen | drill: aim jumped ±10 m at 1 km |
| range error | 0.20 → 0.11 of range | drill-tank-gunnery: M61 first round at 1 km (docs/13 §2.4) |
| bracketing | 0.6 → 0.5 | same |
| settled lay | 0.8 mrad fixed → 3 → 0.5 mrad over the laying time | same |
| HE fuze (vehicle HE) | through walls → impact, near face | drill-tank-he |
| armour not beaten | engaged to 1,400 m → not beyond 500 m | singling: Shermans gave themselves away firing at the StuG's front at 860 m |
| hold-fire order | until fired on → also when enemy armour within 400 m | singling: an ambush must spring |
| bail-out | on knock-out or fire → also on any perforation; first down behind the hull, crawl clear after 45 s quiet (was: rush 60 m) | singling: 3-4 crewmen lost per tank, crews kept fighting through 4 perforations, then were shot rushing across open ground |

Bug fixed on the drill: `segment_hit` took the exit face for the entry face, so frontal hits
were recorded as rear hits at a grazing 89°.

## 8. Identity

With no vehicles everything is inert. `rb fingerprint --vs` the build of 36a5909 (HEAD when this
work started being committed; b2c6ed5 was the original start, and the commits in between touch
tools and reports only) gives IDENTICAL 93 of 93 runs. The roster adds `drill-tank-range`,
`drill-tank-gunnery`, `drill-tank-he`, `singling` and `kommerscheidt`; `singling-lite` stays
wip. `RunSummary::vehicles` is cut from the digest; the crew billets are new `Billet` variants
after the old ones, so the old indices hold.

## 9. Gaps and next steps

1. **Bailed-out crews** are shot from windows at 40-80 m (Singling ≈ 2 crewmen per tank lost
   against ≈ 1): they take cover from the tank that hit them, not from infantry.
2. **Singling** stops at 30 min of a day-long fight: few surrenders, no clearing of houses
   (no interiors), the ridge tanks rarely engage; the Panthers are never killed (historically
   two, by Fitzgerald at < 150 yd and ≈ 800 yd).
3. **Terrain for defilade.** Kommerscheidt's draw is stood in by houses: there is no hull-down
   seeking, and a vehicle's visibility uses its turret top and hull centre only.
4. **Movement.** Collisions are capsules; walls lower than 0.8 m are climbed at no cost;
   the route planner works on an 8 m grid and plans once per destination (a wall breached or
   brought down later is used only at the next plan); infantry routes ignore the going; no
   mud, snow or wet ground by weather (the `ground` factor is per scenario); turret power
   traverse does not depend on the engine or fuel.
5. **Structures.** Walls only (§12): a hole is a slot to the top, houses have no roofs, floors
   or interiors, and blast inside a building does nothing to it; masonry strength is by
   `Material` (no concrete or reinforced concrete); bridges, bunkers and pillboxes are not
   structures yet.
6. **Mounts.** No elevation limits or gun depression; an MG burst at 40 m puts most rounds into
   one man.
7. **Effects of a hit.** No damaged state for parts, no track repair, no partial crew injuries
   from shock. No infantry AT grenades; no Panzerfaust back-blast.
8. **Infantry against tanks.** No riders (Singling's infantry start dismounted); no close
   assault with grenades; `TankHunt` does not choose cover.
9. **Range error per crew quality.** One law for all crews; the drill fits a trained crew.

## 10. Where the vehicle code departs from the system-of-systems rule (P8/P9)

The rule (docs/01 §13a, docs/12 §7): each node has a coarse model standing in for its parts,
refinable into them, conserving declared invariants. The vehicle code has one switch for the
whole vehicle, and its parts are hard-wired:

1. **Fidelity is per vehicle, not per part.** `Platform::coarse` only changes who perceives and
   decides (the commander for the crew). Mounts, armour, mobility and crew have no coarse model
   of their own.
2. **Crew are always seated persons.** There is no crew-as-capacities stand-in (commanding,
   spotting, laying, loading and driving rates) for a vehicle far from any infantry.
3. **Armour is always plates and components.** There is no coarse protection table by aspect
   (los_mm by face) with an invariant check against the plates.
4. **Gunnery is always round by round.** There is no coarse hit-probability law (from the same
   range error, bracketing and dispersion) for distant duels, and so no check that the two
   agree.
5. **Behind-armour effects are one fine sequence** (spall, components, fire). There is no
   P(kill | perforation) stand-in.
6. **Mobility is one model** (going, slope, walls, routes). There is no coarse route model
   with an arrival-time invariant. Fuel is the coarse law only (per vehicle, not per tank).
7. **Laws and constants are in code** (laying, fuzing, doctrine ranges; see docs/12 §7), not
   node parameters in the data.

The one consistency check so far is §7.3: perception coarse against fine, on Singling.

## 11. Going and routes (rb-core `terrain::Going`, `platform::vehicle_going_mps`; rb-sim `kernel/platform_route.rs`)

**The fault.** Vehicles read the vegetation's *optical* extinction as if it were density
(`1/(1 + 3k)` with k per metre: an orchard, k = 0.05, cost 13 %), so tanks crossed orchards and
woods almost as fast as fields. What hides a tank and what stops it are different properties.

**Going.** A cell's vegetation now has a second description, its going, apart from its optics:

| Field | Meaning |
|---|---|
| `stem_spacing_m`, `stem_diam_m` | mean spacing of stems (trunks) and their diameter at breast height |
| `brush` | low growth that hinders walking and, less, driving (brush, bramble, standing crops), 0-1 |
| `ground` | speed factor of the ground itself (soft forest floor, wet meadow), 0-1 |
| `way` | `road` or `track` through the cell |

Scenario files give `kind` (defaults below) and may override any field. An entry may give
going without optics (a track through a wood keeps the wood's optics), optics without going
(the law of before), or both. `rb check-pack` refuses an unknown kind and values out of range.

| Kind | Stems: spacing, diameter | Brush | Ground | Men | Sherman | Panther |
|---|---|---|---|---|---|---|
| open | none | 0 | 1 | 1.00 | 5.6 m/s | 6.7 m/s |
| crops | none | 0.1 | 1 | 0.83 | 5.3 | 6.4 |
| orchard | 9 m, 0.25 m | 0.05 | 1 | 0.87 | 2.2 (weaves) | 1.8 |
| hedgerow | 1.2 m, 0.15 m | 0.8 | 1 | 0.33 | 0.2 (fells) | 0.29 |
| plantation | 1.5 m, 0.08 m | 0.4 | 0.95 | 0.45 | 1.6 (fells) | 2.1 |
| forest | 4.5 m, 0.35 m | 0.25 | 0.9 | 0.56 | 0 (cannot) | 0 |
| brush | 2 m, 0.05 m | 0.4 | 1 | 0.49 | 3.7 (fells) | 4.6 |
| track / road | none | 0 | 0.95 / 1 | 0.95 / 1 | 5.3 / 11.7 | 6.4 / 12.8 |

Grades: D throughout (typical forestry figures: a mature stand 400-600 stems/ha of 30-40 cm, an
orchard planted 8-10 m apart, a young plantation 1.5 m apart; "a medium tank can knock down
trees up to about 8 in."; walking in a wood with undergrowth at half pace).

**The law for a hull** (`vehicle_going_mps`, shared: the route planner uses it, and doctrine may):
- road: road speed × ground; track: cross-country speed × ground;
- among stems: the mean free path for its width is λ = spacing² / (hull width + trunk). With
  λ ≥ 1.5 hull lengths it weaves at 0.08 λ per second (grade T/D: an orchard at 8 km/h for a
  Sherman); else, if the trunks are no thicker than it can push over (`fell_m`, default 0.2 m at
  30 t as √mass), it fells its way: with f = d / fell_m, speed 1 / (f³ / 1.5 m/s + (1 − f³) /
  cross-country speed + trees per metre × 4 s × f³) (a crawl among the largest it can fell,
  nearly full speed through saplings: a stem's strength goes as d³; first written with f and
  f², which held a Panther to 2 m/s in 5 cm scrub and turned Kommerscheidt's German tanks out
  of the draw they historically came down, see §14); else it cannot pass;
- then × ground / (1 + 0.5 brush).

A hull already in ground it cannot cross (it started there) creeps out at 0.3 m/s; speed is
read at its front, so it stops at a forest edge rather than nosing in.

**Men** read the same description: speed × ground / (1 + 2 brush + 0.5 / spacing). A cell
with no going given keeps the old law from the optics (`1/(1 + 4k)` above 0.3 m), so every map
written before is unchanged for men. For vehicles such a cell is taken as forest (tall, k ≥ 0.1),
orchard (tall, thinner), brush or crops (low), or open (`Going::from_optics`), never again as a
fraction of the optics.

**Routes.** Sent somewhere new (more than 10 m from the last destination planned for), a
vehicle plans a least-time route (A*, 8 m grid, searched within 300 m or half the distance
beyond the box of start and goal): legs cost their driving time from the going and slope
sampled every 4 m, plus 2 s for a wall climbed and the breach or push time for one cut or
pushed through; a wall it cannot cross, or going it cannot enter, closes the leg. The path is
straightened wherever a straight leg costs no more than 5 % over the path, and dropped
altogether when the straight line is as good (open ground: no planning). If the goal cannot be
reached it goes to the reachable point nearest it. The reactive detour round a wall stays as the
fallback. Infantry routes do not yet use going (they route round walls only).

## 12. Structures: walls take damage (rb-effects `structures`; docs/09 WP 3.9, first slice)

**The fault.** HE burst on a wall's face and the wall stood as before.

**Model.** With `[map] walls_damage = true` (rb-core `TerrainRules::walls_damage`; off by
default, so maps written before are unchanged), a wall is struck at *spots*. Each spot (on one
wall line, within 1 m plus half its opening) accumulates an equivalent contact charge, kg TNT:

- an HE burst: the nearest piece of each wall line within its reach takes
  `P × (1 − r/R₀)³`, where P is the filler × 0.5 (`SHELL_COUPLING`, grade T/D: a shell's case
  and an instantaneous fuze waste much of it on a wall), R₀ its breaching radius in that
  material and r the stand-off from the face (a burst within 0.3 m of the face counts as on
  it; above the wall's top or below its foot counts vertically). Tank HE (impact fuze),
  infantry AT warheads and area fire (`[[munition]] filler_kg`) all go through it;
- a shot that goes through (AP, APCR): the charge that would hole the wall about its calibre
  at the far face (a loophole);
- a vehicle pushing through a wall it can (§2): the span comes down at once.

From the charge, the US Army breaching formula P = R³ K C (FM 5-25, 1945, see docs/13 §9) gives
the depth R the damage reaches. Below the thickness t the spot is only cratered. Through it,
the hole's width at the far face, 2√(R² − t²), sets the state:

| State | When | What changes |
|---|---|---|
| cratered | R < t | nothing but the record |
| holed | opening < 0.6 m | the span over the hole is lowered to its sill (sight and fire through) |
| breached | opening ≥ 0.6 m (a man) | as holed; men climb through over the sill |
| collapsed | opening ≥ max(1.2 m, 0.4 × height) | a span of twice the opening (≥ 3 m) becomes a heap of rubble: ¼ of the height + 0.2 m (≤ 1.2 m), 0.3 × height thicker; rubble is not brought down again |

The geometry goes through the mutation API (`Terrain::lower_span`, `Terrain::rubble_span`), so
`version` and `sight_version` move and sight, cover and the vehicles' routes see it. Hedges are
not damaged by this law (they are cut through, as before). Each change is logged
(`Event::WallDamaged`: `rb run --log` WALL lines, replay `events2` kind `wall`).

**What a wall takes** (good masonry, contact bursts on one spot; 75 mm HE M48 0.67 kg TNT,
105 mm HE M1 2.18 kg):

| Wall | First hole | Man-sized breach | Collapse |
|---|---|---|---|
| garden wall, stone 0.4 m × 1.2 m | 5 × 75 mm (2 × 105 mm) | 10 × 75 mm (3 × 105 mm) | 29 × 75 mm (9 × 105 mm) |
| house front, stone 0.6 m × 6 m | 17 × 75 mm (5 × 105 mm) | 23 × 75 mm (7 × 105 mm) | needs a 2.4 m opening: 180 × 75 mm (56 × 105 mm) |
| brick, 0.25 m × 2.5 m | 1 × 75 mm | 4 × 75 mm (2 × 105 mm) | 17 × 75 mm (5 × 105 mm) |

A hole leaves less to hit: a round through it bursts beyond, so a breach is widened by rounds on
its edges, as gunners did. A shot of 75 mm through a 0.25 m brick wall leaves a 7.5 cm hole.

**Limits.** A hole is a slot from its sill to the wall's top (walls have no upper edge per
span); a spot keeps the height of its first strike; holes narrower than a man still let him
"climb" through (the walking code does not check the opening's width); roofs, floors and
interiors are not modelled.

**Drill.** `drill-tank-he` now has `walls_damage`: lane 1's 1.2 m garden wall.

## 13. Fuel and ammunition

**Fuel** (`mobility.fuel = { capacity_l, road_l_km, cross_l_km, idle_l_h }`, optional: a type
without it is not tracked). The coarse law (`Sim::burn_fuel`): while the engine runs (an able
man aboard, not knocked out), a vehicle burns litres per km driven (road rate on a road cell,
else the cross-country rate × √(cross-country speed / the speed the going allows), up to 3×) or
per hour idling, and counts engine seconds (`Platform::engine_s`). A fuel component destroyed
leaks its share of what is aboard (capacity split evenly over the fuel components) at 1 L/s.
Out of fuel it cannot move ("out of fuel" in the log). A fine model would draw per tank (the
fuel components are there); nothing needs it yet.

| Type | Capacity | Road | Cross-country | Idling |
|---|---|---|---|---|
| M4A3(75)W, M4A3(76)W | 636 L (A) | 4.0 L/km (B: ~100 mi) | 6.5 L/km (D) | 10 L/h (D) |
| Pz IV H | 470 L (A) | 2.2 L/km (B: 210 km) | 3.6 L/km (B: 130 km) | 7 L/h (D) |
| Panther A, G | 730 L (A) | 3.65 L/km (B: 200 km) | 7.3 L/km (B: 100 km) | 15 L/h (D) |
| StuG III G | 310 L (A) | 2.0 L/km (B: 155 km) | 3.3 L/km (B: 95 km) | 7 L/h (D) |

At these rates a 30-minute battle costs a tank 10-30 L: fuel does not bind in Singling or
Kommerscheidt; it will in a day's march or a counter-attack after one.

**Ammunition** counts were already exact: a round is taken from stowage when loaded and when a
different type is loaded the one in the breech goes back; an MG's belt loses each round fired.

**Replay.** `pstat` records gain a last field, fuel aboard in whole litres (−1: not tracked)
(render/SCHEMA.md).

## 14. Refit after going, routes, walls and fuel

Measured with `rb xab` (10 paired seeds, the build of 59e3315 against this work), then `rb batch`.

**First pass (f, f² felling law).** Singling barely moved (US mediums lost 2.8 → 4.0, z 2.3).
Kommerscheidt broke: German tanks lost 1.4 → 0.0, US tanks 2.1 → 3.0, German incapacitated
34 → 16. Cause, seen in the tracks of seed 1: the route planner took Panther 1 east round the
brush in the south-east draw (x ≈ 1,470 m, in the open) instead of across it as before; from
there it met the Shermans frontally at 700 m, beyond bazooka range and out of their flank. In
the source the German tanks came *out of* that draw. The law, not the scenario, was at fault:
5 cm scrub held a Panther to 2.1 m/s. With the felling terms as f³ (a stem's strength goes as
d³; §11) brush costs a Panther 4.6 m/s and a Sherman 3.7, the hedgerow and plantation little
change, the orchard and forest none.

**After (f³), 10 seeds, before → after, bands from validation.toml:**

| Scenario | Metric | Before | After | Band |
|---|---|---|---|---|
| Singling | US mediums lost (of 7) | 2.8 | 3.8 | 1-4 |
| Singling | German AFVs lost (of 3) | 1.2 | 1.4 | 0.5-2 |
| Singling | US incapacitated | 21.1 | 18.4 | 5-20 |
| Singling | village cleared | 0/10 | 0/10 | — |
| Kommerscheidt | village holds | 10/10 | 10/10 | ≥ 0.5 |
| Kommerscheidt | German tanks lost (of 5) | 1.4 | 1.4 | 1-6 |
| Kommerscheidt | US tanks lost (of 3) | 2.1 | 2.4 | 0-3 |
| Kommerscheidt | US incapacitated | 48.9 | 60.4 | — |

All inside their bands, so no parameter was refitted. Singling's US tank losses (+1.0, z 1.4)
and German tank crew hit (3.8 → 5.7, z 3.0) rise: Shermans no longer drive through the 1.2 m
concrete garden walls (push-through now scales with masonry, §12) and stay longer at the walls
in the Panthers' view; US tank losses sit near the top of the band. Kommerscheidt's US infantry
losses rise by a quarter (z 8), cause not traced (the German tanks now take the route of
least time rather than the straight line; seen, not measured). US tank losses there were
already above the source (none lost) before this work.

