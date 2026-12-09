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
  - the hull turns toward the destination at the type's turn rate and slows to pivot;
  - speed is the cross-country speed × vegetation (woods slow it hard) × slope (zero beyond the
    type's maximum slope), capped by acceleration and by braking distance;
  - **walls:** walls ≤ 0.8 m are climbed at 1 m/s. A material in the type's breach table
    (hedges: 10 s) holds the vehicle for the breach time, then a gap of hull width + 1 m is cut
    (`Terrain::cut_gaps`, which bumps `sight_version`). Any other wall stops it, so tanks stop
    at banks and stone;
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
- **Assessment.** Hit chances are probably too high on stationary targets after bracketing
  (docs/13 §2.4: first-round 20–50% at 1,000 m). The next fit should use more seeds and a
  hit-rate table by range and round number.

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
   detours take the nearer wall end only.
5. **Mounts.** No elevation limits or gun depression; an MG burst at 40 m puts most rounds into
   one man.
6. **Effects of a hit.** No damaged state for parts, no track repair, no partial crew injuries
   from shock. No infantry AT grenades; no Panzerfaust back-blast.
7. **Infantry against tanks.** No riders (Singling's infantry start dismounted); no close
   assault with grenades; `TankHunt` does not choose cover.
8. **Range error per crew quality.** One law for all crews; the drill fits a trained crew.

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
6. **Mobility is one model** (terrain speed, walls, detours). There is no coarse route model
   with an arrival-time invariant.
7. **Laws and constants are in code** (laying, fuzing, doctrine ranges; see docs/12 §7), not
   node parameters in the data.

The one consistency check so far is §7.3: perception coarse against fine, on Singling.
