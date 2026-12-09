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
  - Fire is held while the order says `fire_at_will = false`, unless fire comes in.
  - The hatch is shut under fire or with enemy infantry within 150 m, and opened after 90 s
    quiet.
  - Every crewman gets out when the vehicle burns or is knocked out, or when his nerve breaks
    under fire. On foot after bailing out, he gets clear (60 m away from the threat) and lies
    down.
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
  - The Sherman's .50 AA gun and the Pz IV's Schürzen are left out.
  - StuG III, Panther, Tiger and the 76 mm Sherman are in the draft but not yet translated.
- **`weapons.toml`.** The infantry AT launchers (M9, Panzerfaust 60, Panzerschreck), class
  `anti_tank`, are appended at the end so earlier weapon ids keep their values.
- **Pack loading.** `drafts/` is not read as part of the pack (rb-data `from_dir`).
- **Scenario `[[platform]]`.**
  - Keys: `label`, `type`, `side`, `at`, `facing`, `name`, `quality`, `crew` (fewer than the
    seats), `hatch_open`, `crew_weapon`, `target` (a crewless range target), and
    `order` / `[[orders]]` / `[[platform.timetable]]` as for a force.
  - The crew are a unit of their own: commander first (as SquadLeader), the others as
    Riflemen, seated in order commander, driver, gunner, loader, rest. Every crewman holds the
    orders.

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

## 7. First engagement: `singling-lite` (status wip)

- **Setup.** A reduced Singling (docs/13 §6.1): 5 Shermans and a US rifle platoon attack the
  walled south edge of a village. It is held by a German platoon with a Panzerschreck team, two
  Pz IV H in the village and one on the ridge ~1 km north. The Pz IVs stand in for Panthers and
  SP guns. There is no artillery, no houses with interiors and no smoke.
- **Results** (4 seeds, after tuning):
  - US tanks knocked out: 0–1 of 5. The band scaled from 2–8 of 14 is ≈ 0.7–2.9, so the low
    end is in it.
  - German vehicles knocked out: 3 of 3 in every run. The band is 1–4, but the reduced version
    has no Panthers, so the frontal immunity that shaped the real fight is missing.
  - The US took the objective in every run. Historically the village was half taken.
  - Germans killed: 28–38 of ~45. That is far too many: tank MGs and HE dominate the walled
    gardens.
- **Fit not reached.** The causes are known:
  - no Panthers;
  - no German artillery or mortars;
  - buttoned crew see infantry without port masks: the person-to-person senses do not apply
    ports yet, which overstates their vision;
  - HE accuracy against men behind walls is untested;
  - Kommerscheidt (held out) has not been built.

### What was tuned, and on what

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

Bug fixed on the drill: `segment_hit` took the exit face for the entry face, so frontal hits
were recorded as rear hits at a grazing 89°.

## 8. Identity

With no vehicles everything is inert. `rb fingerprint --vs` the build of 36a5909 (HEAD when this
work started being committed; b2c6ed5 was the original start, and the commits in between touch
tools and reports only) gives IDENTICAL 93 of 93 runs. The roster adds `drill-tank-range`.
`singling-lite` is wip.

## 9. Gaps and next steps

1. **Port masks for infantry.** Buttoned crew should see men only through ports: a hook in
   rb-senses (the observer's arc).
2. **More vehicle types.** Panther, StuG III G and M4A3(76)W from the draft, and the .50 AA
   mount (needs an M2 HB in the catalogue).
3. **Movement.** No reversing or hull-down seeking; no route planning around walls (a vehicle
   stops at a wall it cannot breach); collisions are capsules; walls lower than 0.8 m are
   climbed with no further cost.
4. **Mounts.** No elevation limits or gun depression; the coaxial MG shares the turret's
   bearing, but its laying is independent of the gun's.
5. **Effects of a hit.** There is no damaged state for parts (only destroyed), no track
   repair, and no partial crew injuries from shock. Infantry anti-tank grenades and AT rifle
   grenades are not in the catalogue; Panzerfaust back-blast is not modelled.
6. **Infantry against tanks.**
   - Riders on tanks: seats with `Passenger` exist, but there are no scenario keys or drill.
   - Infantry close assault on tanks (grenades on the deck) is not modelled.
   - `TankHunt` does not choose cover on its approach.
7. **Fitting.** Hit rates by range and round number against docs/13 §2.4; loss causes;
   Singling with Panthers and artillery; then Kommerscheidt held out.
8. **Viewer.** Vehicles are outlines; sprites or models in the 2.5D style are still to come.
   Clicking a hull does not select the vehicle (select a crewman).
