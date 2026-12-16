# 12. Extending coverage: a soft method

**Current evaluation method.** Independent LLM reviewers use their best judgment about behavior across multiple seeds. They cite concrete episodes, explain contrary evidence and record uncertainty. Metrics and source ranges are hints. No match count, historical winner or aggregate grade decides acceptance. New gameplay waits for positive held-out reviews. See the [procedure and first round](research/judgment/README.md).

The simulator should grow quickly to more eras, technologies, vehicles, support arms, terrain and
arenas. This note says how we decide that a new piece is good enough, and in what order to add
things. It is deliberately soft: there is no single correct measure, and we do not try to
re-enact history.

## 1. The standard: reasonably possible

A result is acceptable when an informed reader, watching the replay and reading the summary, would
say "that could have happened". It does not have to match what did happen. A historical action is
one draw from a wide distribution; our seeds are other draws from it. We look for:

- **Behaviour patterns.** Men take cover, bound, return fire, fall back and come again, surrender
  when cornered, in the ways the period's sources describe. A pattern that sources call rare
  (individual flight in WWII, troops standing in the open under aimed fire) should be rare.
- **Rates and magnitudes.** Casualties per side, ammunition used, rounds per hit, the share of men
  wounded vs killed, how many are out of the fight and for how long: within the range the sources
  allow, which is often a factor of two or more.
- **Timings.** How long an assault takes to cross a field, how long a firefight lasts before one
  side gives way, how fast a message travels.
- **Sensitivity.** Better troops, more men, better cover, surprise, or a lost leader move the
  result in the direction and roughly the size the sources suggest.
- **Nothing absurd.** No walking through walls, no men packed like electrons, no unit wiped out
  to the last man without breaking, no perfect foresight.

The validation bands in each pack (`rb validate`) are the quantitative part of this; the replay is
the qualitative part. Both count; neither alone decides.

## 2. Fit, then test on the next battle

Calibration follows one loop:

1. **Fit.** Tune parameters *and the approach* until the current battles look reasonably possible.
   If a parameter has to be pushed to an implausible value to fit, the approach is wrong: change
   the model, not the number.
2. **Record what was fitted on what.** Each tuned parameter carries its grade (A measurement,
   B trials, C combat records, D informed estimate, T tuned) and its source. A T parameter names
   the scenarios it was tuned on (in the parameter's source text or the scenario's doc).
3. **Test out of sample.** Add the next battle, era or arena *without retuning first*. Look at it
   with the standard of §1. Where it holds, the approach generalises. Where it fails, decide
   whether the new case needs a new mechanism (most likely if it is a new arm or era) or the
   earlier fit was over-fitted (most likely if the same mechanism now looks wrong).
4. **Refit across all battles,** never the new one alone. A change that helps the new battle and
   hurts an old one is suspect.

A battle used to tune a parameter is weak evidence for it. Maida's nerve parameters were fitted
to Maida's own bands, so Maida passing them says little; the next Napoleonic action is the test.

## 3. Grades of evidence, briefly

- Prefer trials and records (A–C) for component rungs: weapon accuracy, wound lethality, march
  rates, signal ranges. These rarely need refitting.
- Accept informed estimates (D) and tuning (T) for behaviour: nerve, initiative, doctrine
  thresholds. These are where refitting happens.
- Popular history is useful for patterns (how units fought, what was normal and what was
  remarkable), not for numbers. Memoirs give timings and behaviour; official histories give
  strengths and outcomes; post-war analyses (operational research, casualty studies) give rates.
- Treat famous anecdotes and S.L.A. Marshall-style claims with care (docs/03 §4).

## 4. What a new piece of coverage needs

Every addition (a battle, an era, a weapon family, a vehicle, a support arm, a terrain type) goes
through the same short checklist.

1. **Sources.** A short entry in the era's doc: two or three sources with grades, what they say
   about behaviour, rates and timings, and what they disagree on.
2. **Data first.** Whatever can be data goes in the era pack (organisation, weapons, wounds,
   params, scenarios; docs/06, docs/11). Code only for genuinely new mechanisms, behind a flag or
   inert when absent so other eras stay bit-identical (`rb fingerprint`).
3. **A training-field drill.** Before a battle, a small no-live-fire drill or a component test
   shows the mechanism working alone (a mortar section ranging in, a gun crew serving, a cavalry
   squadron charging an empty field). It separates chaos from missing technique.
4. **A first battle,** small and well documented, viewed in the gallery and measured.
5. **Bands,** a few, wide, from the sources: outcome, casualties per side, duration, one or two
   behaviour rates. Wide bands are fine; they are a tripwire, not a target.
6. **The held-out check** of §2 when the next battle of the kind arrives.

## 5. Order of growth

Grow along the dependency chain so each step reuses the last (docs/09 phases 2–3):

1. **Generality first** (cheap, unblocks everything): scenarios as data (2.7), per-pack params
   (2.3), N sides (2.1), roles and weapons from packs (2.2, 2.4). New battles in existing eras
   then cost an afternoon.
2. **The world:** terrain mutation and walls that block (3.1, 3.2), work acts (3.8), structures
   (3.9). Needed by engineers, sieges and fortifications.
3. **Support arms as messages:** fire missions (3.6) give mortars and artillery without new
   physics; channels and nets (3.5) give drums, bugles, flags, wire and radio.
4. **Platforms:** carts and trucks (3.4), then platforms as targets and armour (3.7), then mounts
   (3.10). Tanks, cavalry and logistics all ride on this.
5. **Scale and time** (phase 4): larger battles, multi-day physiology, supply.

Each step should come with one battle that needs it, chosen from an era where the sources are
good: for example a mortar-supported 1944 company attack for fire missions, a 1916 trench raid
with box barrage for channels, a Napoleonic cavalry charge for mounts, a medieval wall assault
for structures.

The current plan (which battles, eras and aspects come next, the live seat, the division
milestone) is docs/18.

## 6. Speed

- Everything CPU-heavy goes through the queue (`tools/rbq`, docs/08); results are cached by
  binary and command.
- Work on disjoint files in parallel; scenario and pack edits are data and rebuild in seconds.
- Keep bit identity where behaviour is not meant to change; when it is meant to change, say which
  bands moved and why in the commit message.

## 7. Watch: a description language for systems

Code written for a specific weapon, vehicle or system will not scale to every era. At some point
weapon systems, vehicles, structures and support arms will need a description language in the data
files: not only numbers, but how parts are arranged, what operates what, and which rule applies
(for example "a shaped charge: penetration independent of range", "a gun laid by the gunner from
this seat, loaded from that rack"). We are not designing it yet; we are watching what accumulates
so that, when we design it, it covers what was actually needed.

Whatever form it takes, it follows P8/P9 (docs/01 §13a): a description is **recursive** — a
system is made of parts, each itself a system (army → unit → tank → turret → gun → breech; tank →
crew seat → person → body) — and **approximable at every level**: any node may carry a coarse
model of itself (a parametric atom: speed, armour per face, rate of fire, a crew as capacities)
that stands in for its parts as a stub or an optimisation, with declared invariants conserved when
it is refined into them and a consistency test of coarse against fine. A new system can start as a
coarse atom and gain parts later without its parent noticing.

Numbers in code are audited separately: [§7a](#7a-numbers-in-code-physics-equipment-doctrine)
says which constants are physics or model settings (they stay in code), which are properties of
equipment and which are an army's doctrine (they belong in the pack), and which have moved.

How to watch: whenever a mechanism is written in code because the data cannot say it, add a line
here (what, where, why the data could not express it). Today's count, for reference (December
2026): 24 matches on `WeaponClass::` in non-test code across 5 crates, and 4 references to named
vehicles or weapons in code.

| Date | What was coded | Where | Why data could not say it |
|---|---|---|---|
| 2026-12-09 | Armour defeat: penetration over line-of-sight thickness `t·q/cos^n`, a steeper `n` above 45°, AP/APCR losing penetration with range from a yard table, HEAT (shaped charge) independent of range | `crates/effects/src/armour.rs` (`defeat`), by `RoundKind` | The pack gives plates, rounds and their tables, but not which law a round kind follows; the kind picks a coded law |
| 2026-12-09 | Behind-armour effects: spall cone to the seats, components hit as spheres, wet/dry ammunition fires and catastrophic explosions, crew burns, burning rate; burns and explosions put down to the firer of the last perforating round | `crates/effects/src/armour.rs` (`aftermath`), `crates/sim/src/kernel/platform.rs` (`catastrophe`, fires) | Component probabilities are data (`p_kill`); what follows a perforation (spall, fire, explosion) and how it spreads is one coded sequence for every vehicle |
| 2026-12-09 | Gun laying and range finding: range error 0.11 of range per new target, bracketing keeps 0.5 per round, lay settles 3 -> 0.5 mrad over the laying time | `crates/sim/src/kernel/platform.rs` (`fire_mount`, `RANGE_ERR_SD`, `BRACKET_KEEP`, `LAY_SETTLED_MRAD`) | Fire control (stadiametric sight, rangefinder, ballistic computer) has no description in the pack; one law and its constants stand for 1944 practice |
| 2026-12-09 | HE fired from a vehicle has an impact fuze (bursts on the first wall or vehicle, at the face struck) | `platform.rs` (`MountShot::impact_fuze` from `RoundKind::He`, `he_burst`), `crates/effects/src/ballistics.rs` | Rounds have no fuze field; the kind implies it |
| 2026-12-09 | A mount with `head_out` fires only while its operator's head is out (cupola .50, StuG roof MG) | `platform.rs` (`fire_mount`), `vehicle_view` (`usable`) | The flag is data; that it means "operator exposed, hatch open" is code |
| 2026-12-09 | A turretless vehicle slews its hull to lay a hull gun beyond its arc; pivots in place | `platform.rs` (`fire_mount`, `platform_move`, `Platform::slew_to`) | Whether a gun is laid by the turret or by the hull is inferred from the type having no turret, not described |
| 2026-12-09 | Buttoned crewmen see only through their seat's ports (azimuth, half-width, magnification) and search at 0.3 of the open rate | `crates/core/src/platform.rs` (`view_ports`, `port_mag`, `BUTTONED_SEARCH`), `crates/senses/src/lib.rs` (`look`), `kernel/platform_senses.rs` | Ports are data per seat; how a port limits search and identification is coded |
| 2026-12-09 | Crews judge foes: whether our gun beats its front/side and its gun our front (from the rounds' tables and the plates), recognising types within 1.5 km | `platform.rs` (`assess_foes`, `face_los_mm`, `round_pen_mm`), `platform_senses.rs` (`RECOGNISE_M`) | Uses data throughout; the judgement (which faces, which ranges) is coded |
| 2026-12-09 | Tank crew doctrine: target choice (armour first, weighted by its gun on us), back out 40 m from a frontal threat and hold 60 s, armour we cannot beat not engaged beyond 500 m, an ambush (hold fire) springs within 400 m, MG/HE/AP ranges, hatch rules; infantry AT stalk and fire ranges | `crates/doctrine/src/tank.rs` | Behaviour per vehicle class is code; the constants could be doctrine data (`doctrine/*.toml`) once a second army needs other values |
| 2026-12-09 | Driving: reverse at `reverse_mps`, breach only forward, detour round a wall it cannot cross by the nearer end | `platform.rs` (`platform_move`, `detour_round`) | Mobility numbers are data; which walls a hull breaches and how it routes are coded |
| 2026-12-09 | Crew billets Commander, Gunner, Loader, Driver, BowGunner (core `Billet` variants) given by seat role; seats filled commander, driver, gunner, loader, the rest | `crates/core/src/org.rs`, `crates/sim/src/scenario_data.rs` (`place_platform`) | Billets are an enum with traits from `org/roles.toml`; a new kind of crew needs a new variant |
| 2026-12-09 | Infantry against tanks: out of its path (a man in a hole stays down), into cover or lie low when its gun bears, withdraw with nothing to fight it, blinding fire at its ports, behind our own tank for cover; distances and priorities as constants | `crates/doctrine/src/coop.rs` (`Coop::react`, `cover_fire`) | Reactions are rules over geometry; the distances could be doctrine data per army and era, the rules a small vocabulary (path, gun-bearing, cover, escort) — docs/15 §1 |
| 2026-12-09 | Anti-tank hunting: take up a slung AT weapon, stalk to flank/rear within 300 m attacking, 150 m defending, none under hold fire; fire within min(weapon range, 90 m); placed charges only on a still or unescorted tank | `crates/doctrine/src/tank.rs` (`TankHunt`), kernel `Act::SwitchWeapon` | "Placed" is read from the weapon's battle range (≤ 5 m), not a weapon kind; stalk and fire distances want to be per-army doctrine data — docs/15 §1 |
| 2026-12-09 | Tank terror graded by training (1.6 / 1.0 / 0.6 at 3 / 8 / 12 months), halved in a hole, × 0.7 with an AT weapon | `crates/sim/src/kernel/platform_senses.rs` (`tank_fear_k`) | Belongs with the nerve parameters (docs/10) as a table by training; coded as a piecewise line — docs/15 §1 |
| 2026-12-09 | Tank-infantry cooperation: open/close country from walls and vegetation samples, tank leads 150 m in open, keeps 15 m behind in close, bounds 120 m with 15 s overwatch, waits for infantry; leaders halt men 40 m ahead in open, call tanks on, show targets (phone/hull, tracer, radio, walk over), warn of armour | `crates/doctrine/src/tank.rs` (`Crew`, `close_country`), `coop.rs` (`Coop::leader`) | A doctrine of cooperation between two arms; the distances and the order of means are doctrine data in waiting, the country test a terrain query — docs/15 §2 |
| 2026-12-09 | Channels radio (tank / infantry nets, cross-net chance), telephone on the hull, shouting from the hull, tracer indication: times and chances as comms params; who may use which is checked in the kernel | `crates/comms/src/lib.rs` (`radio`, `at_vehicle`, `indicate`), `crates/sim/src/kernel.rs` (`say`), core `Channel`, `Net` | Params are data already; the set of channels and nets is an enum, where a description of equipment (set, band, net) would let other eras and armies define theirs — docs/15 §3 |
| 2026-12-09 | Vegetation going apart from optics: stems (spacing, diameter), brush, ground, road/track, named kinds with defaults; men's factor from brush, stems and ground; old optical law kept where no going is given | `crates/core/src/terrain.rs` (`Going`, `foot_going`, `Going::from_optics`) | The fields are data; how each slows a man, and the inference for maps without going, are coded |
| 2026-12-09 | A hull in the going: weave among stems by mean free path (spacing² / (width + trunk), ≥ 1.5 hull lengths), fell trunks up to `fell_m` at a crawl, else impassable; road and track speeds | `crates/core/src/platform.rs` (`vehicle_going_mps`, `WEAVE_PER_S`, `FELL_S`) | Trafficability of a vehicle (track width, ground pressure, override force) has no description; one law with the hull's width, length, mass and speeds stands for all |
| 2026-12-09 | Vehicle routes: least-time A* on an 8 m grid with the going, slope and wall passage costs, straightened; walls climbed / cut / pushed / blocking by height, breach table and `push_wall_m2` | `crates/sim/src/kernel/platform_route.rs` (`plan`, `wall_pass`, `leg_time`) | Route choice (what a driver prefers, how far he looks) is behaviour with no data; what a hull does at a wall is inferred from height and material |
| 2026-12-09 | Wall damage: equivalent contact charge per spot (shell coupling 0.5, stand-off (1 − r/R₀)³, AP as a calibre hole), FM 5-25 breaching law P = R³KC, cratered / holed / breached / collapsed with rubble heaps | `crates/effects/src/structures.rs`, `crates/core/src/terrain.rs` (`lower_span`, `rubble_span`) | Materials carry no structural data (K is a table in code by `Material`); walls have no per-span geometry, so a hole is a slot to the top |
| 2026-12-09 | Fuel: litres per km by road / cross-country × √(speed lost to the going), idling per hour while crewed, holed fuel tanks leak their share at 1 L/s, out of fuel immobile | `crates/sim/src/kernel/platform.rs` (`burn_fuel`, `FUEL_LEAK_LPS`) | Rates are data; when the engine runs, how going raises consumption and how a holed tank drains are coded (no per-tank state yet) |
| 2026-12-09 | The company commander: plan roles (main effort, base of fire, assault, reserve, rally point) held as orders in his belief; when an attack has stalled, fallen back, bled or got no word; committing the reserve to a break-in or with the last renewal; break off, rally, renew, hold (docs/16) | `crates/doctrine/src/company.rs` (`Commander`), dispatch in `lib.rs`, plan compiled by `crates/sim/src/scenario_data.rs` (`plan`) | Thresholds and times are doctrine data (`[doctrine.<id>.company]`); the decision sequence itself (what counts as stalled, the order of the choices) has no description in the pack |
| 2026-12-09 | Flare signals: a star 60 m up seen to 2 km if the sight line is clear, 0.9 facing / 0.5 not, halved when suppressed, 3 % misread; codes only, fired by leaders (signal pistol) | `crates/comms/src/lib.rs` (`flare`, `FLARE_*`), `crates/sim/src/kernel.rs` (`say`, `Channel::Flare`) | The pack gives each army's flare codes and meanings (`flare = [[10, "ShiftFire"]]`); how a pyrotechnic is seen, and who carries a pistol, is coded |
| 2026-12-09 | Phase lines: `Trigger::OnLine` met when a man of the unit (himself, his leader or members seen in the last minute, a sub-unit leader in the last 3 min) is within 5 m of or past an unbounded line, the far side taken from where the unit starts; `Task::Signal` fires a code when its trigger is met | `crates/core/src/c2.rs` (`Trigger::past_line`), `crates/doctrine/src/util.rs` (`on_line`), `platoon.rs` (`give_signals`), `scenario_data.rs` (`phase_line`) | The line is data (`on_line`, a plan's `phase_line`); what "reached" means from what he believes is coded |
| 2026-12-09 | Lift and shift: a supporting-fire task carries a held lift order (a shift target, else 100 m beyond) brought in by the ShiftFire flare or `lift_s`; any friend seeing the flare lifts; the company commander lifts on the flare, a phase line, the time or the front closing | `scenario_data.rs` (`plan`), `individual.rs` (flare codes in `assess`), `company.rs` (`lift_due`, `shift_base`) | Targets, lines and times are data; the order of lift causes is coded |
| 2026-12-09 | Fire past friends: a firer at over 40 m holds fire when a friend he believes in (seen in 10 min, else where he was presumed to have gone since, at 1 m/s up to 300 m along his last heading and 0.05 m/s to either side up to 25 m) is in his lane (automatic 2 m + 0.02/m, aimed 1.5 m + 0.012/m) at the aim or up to 30 m (automatic) / 10 m (aimed) beyond it (the beaten zone), or short of it where the line clears the ground by less than 2 m + 0.01/m | `crates/doctrine/src/individual.rs` (`overhead_danger`, `OVERHEAD_*`, `DANGER_*`, `PRESUMED_*`) | Dispersion and beaten zone are weapon data, but the safety rule (which lane, how long a man out of sight is presumed on his way) has no description; one rule for all small arms |
| 2026-12-09 | Runner search: straight to the addressee if seen, else his believed place; not there: ask the nearest groups of other units, then follow his last heading or the way he was sent in widening legs; after 4 min report "not found" to his own leader, and try again a minute later; under fire bound 20 m from cover to cover, crawl when pinned | `crates/doctrine/src/messenger.rs` | Times and distances are constants; the search order is coded |
| 2026-12-09 | Covered approach for a renewal or the reserve: the ends of the believed enemy line and the objective tried as targets, a route surveyed on his believed map, taken if its exposure is under `flank_gain` of the straight line's | `company.rs` (`covered_approach`), `Ground::assault_route` | `flank_gain` is doctrine data; the candidates and the measure are coded |
| 2026-12-09 | A man struck by a round of a burst drops: the rounds that come `FALL_S` (0.7 s) or more after the one that struck him meet him lying; rounds of a burst spaced at 60/cyclic rate, single shots at `min_interval_s` | `crates/effects/src/ballistics.rs` (`Burst`, `Scratch::fallen`, `fire`, `fire_mount`) | A weapon gives its rate; that a man hit falls out of the rest of the burst, and how fast, is one coded rule for every weapon |
| 2026-12-09 | Bleeding follows the pressure: a wound bleeds at its full rate while the loss is compensated (15 %), then at a rate falling linearly to 0.35 of it at the fatal loss (55 %) | `crates/effects/src/body.rs` (`perfusion`, `BLEED_FLOW_AT_DEATH`) | Wound tables are code constants of one body model (docs/17); the physiology is one law for every era |
| 2026-12-09 | A machine gun on a vehicle mount fires with the mount's dispersion (`Mount::dispersion_mrad`: coax 1.0, bow 3.0, pintle/roof 1.5 mrad), not the gun's own bipod value; the tank crew's MG bursts drawn from its army's gpmg `burst` table (5-10) instead of 15/25 rounds | `crates/sim/src/kernel/platform.rs` (`fire_mount`, Mg arm), `crates/doctrine/src/tank.rs` | The mount value was data but read only for guns; the burst was a constant in the crew drill. A system language would let a mount carry its sight (none for a bow gun, laid by tracer) and the lay error that follows from it, rather than folding it into dispersion |
| 2026-12-09 | The assault leader signals "shift fire" as the final assault goes in, not after the entry; a man keeping his spacing in a trench steps along it; a trench is presumed held bay by bay until cleared to the reach of the objective | `crates/doctrine/src/squad.rs` (`call_shift`), `individual.rs` (`keep_spacing`, `clear_frame`) | Doctrine timing and drill, constants in code (Brécourt round of 2026-12-09, recorded in `data/eras/1944/scenarios/brecourt.toml`) |
| 2026-12-09 | Sight through a hedge takes the slant path through it (`Wall::path_m`, as a bullet's path already did) | `crates/core/src/terrain.rs`, `crates/senses/src/clearance.rs` | Geometry of a wall crossing; the material's optical depth per metre stays data |
| 2026-12-09 | Physiology laws: metabolic rate (Pandolf walking, a running cost above 2.2 m/s, lying 1.2 W/kg, crawling ×3), critical power and W' with Skiba recovery, Bink endurance, and the speed, rising and climbing factors of load, fatigue and endurance | `crates/sim/src/physique.rs` (`metabolic_w`, `book`, `speed_factor`, `agility_factor`) | The pack gives each man's mass, VO2max, W' and load; how work turns into fatigue and fatigue into speed is one coded law for every era (docs/19) |
| 2026-12-09 | At a standstill a man bears only his worn equipment (weapons, ammunition boxes and role kit are set down or on their mounts) | `physique::metabolic_w` | Load items have no "worn / set down" attribute; the split is by `Load` field |
| 2026-12-09 | A gunner's fired rounds leave his crew mates' loads first (belts handed up), in proportion to what each carries | `kernel.rs` (`fire`, `draw_crew_ammo`) | The pack gives the shares (`crew_ammo_share`); who feeds whom, and in what order, is code |
| 2026-12-09 | Heavy roles to the stronger men: within each unit, physiques handed out by load rank against a weighted mass/VO2max score with noise | `physique::assign` | The weights, noise and exempt roles are data; the rank-matching rule itself is code |
| 2026-12-10 | Pinned as the man's appraisal (fine model, docs/10 §6): suppression scaled by factors for aimed vs area fire (misses within 1 m), cover within a 15-m rush, an Assault/Move order, comrades moving forward, fatigue and stress; choice stay down / crawl / return fire / bound / go; fine only near contact (PIN_FINE) | `crates/senses/src/appraisal.rs`, `integrate.rs` (`fine_pin`, `update_nerve`), `individual.rs` (pinned crawl) | The factors are pack params; which percepts count as "aimed", what is "cover within a rush" (walls only, from `Terrain::cover_near`) and the order of the choices are code. Vegetation, holes and smoke are not yet cover to it |
| 2026-12-10 | Formed bodies take cover: the officer's word "cover" on losses round the head of his company with a wall or hedge within `cover_m`; loose order (file interval × `loose_k`, rear ranks behind), fire at will from cover at the enemy seen in the last 90 s, "form" after `reform_quiet_s` of quiet; out of the ranks a man's nerve follows the open-order rules (`Act::Ranks`, `Nerve::out_of_ranks`); no charge across a wall a man cannot climb | `crates/doctrine/src/close_order.rs` (`Mode::Loose`, `go_loose`, `loose`, `barred`), kernel `Act::Ranks`, `integrate.rs` (`context`) | Distances, losses and times are drill data (`[doctrine.*.close_order]`); the trigger, the spacing rule and the mark (90 s) are code. Skirmish order proper (a screen sent ahead, extending and closing) is not here (docs/07 §11.8) |
| 2026-12-10 | A dead body stops a bullet or takes its share of a burst's fragments but is no longer hit: no wound, no `Hit` event, nothing counted (bursts and grenades among the fallen logged "X hits Y" for minutes after Y died: Singling seed 1, 89 such hits) | `crates/effects/src/ballistics.rs` (`fire`, `detonate_with`), `crates/sim/src/kernel/platform.rs` (`platform_strike`, `catastrophe`) | A body has no "corpse" material; that a dead man is an obstacle and not a target is one coded rule |
| 2026-12-10 | The platoon leader on the march presumes a squad leader out of sight has marched on toward the destination at 1.33 m/s (4.8 km/h) (from 10 s after last seen, no further than the destination, not under fire) | `crates/doctrine/src/platoon.rs` (`movement_place`, `MARCH_PRESUMED_*`) | Dead reckoning of friends is doctrine with no description; the figures could be doctrine data |
| 2026-12-10 | Towed anti-tank guns served on foot: men at posts counted as servers, loading factor by servers (1.0/1.2/1.6/3.0), emplace/limber times × full/men, trail swung beyond the carriage traverse at a rate × men, manhandling from men's push force (300 N), rolling resistance by going and critical power; dug-in sink and concealment and blast multipliers on the detection rate | `crates/sim/src/kernel/atgun.rs`, `platform_senses.rs`, `crates/core/src/platform.rs` (`GunSpec`, `GunState`) | The numbers are data (`gun = {...}`); that a gun has a trail, posts and a detachment on foot, and how each of them changes the rate, the traverse and the movement, is code: a system language would describe a carriage (wheels, trail, spades, shield) and the drill that serves it (docs/21) |
| 2026-12-10 | A moving vehicle: every mount lays on its tracked present place (rays fly in no time), the lead entering as an error of 30 % of velocity × flight time (range / 0.9 MV) per lay | `crates/sim/src/kernel/platform.rs` (`fire_mount`, `LEAD_ERR`) | Fire control has no description (sight graticule, lead by apparent speed); one law for every gun and MG |
| 2026-12-10 | Gun detachment drill and tanks against a gun: hold fire to a flank or an opening range, swing the trail, spotted after firing and answered → limber and displace 60 m to cover; infantry within 120 m guard the gun; tanks turn the front to a seen gun with HE and MG, back out of its arc when it is lost from sight | `crates/doctrine/src/atgun.rs`, `crates/doctrine/src/tank.rs` (`ATG_*`) | Ranges and times are doctrine data in waiting (per army); the rules are code |
| 2026-12-10 | Tank crews keep the line: on an advance no more than 50 m ahead of the foremost other tank of ours they know of, waiting at most 120 s; a target shown by the infantry, or an area to fire on, is not fired on within 50 m of a friendly vehicle or 30 m of our infantry; an infantry leader shows a tank only an enemy he sees (not the believed threat point) | `crates/doctrine/src/tank.rs` (`LINE_*`, `clear_of_friends`), `crates/doctrine/src/coop.rs` (`leader`) | Formation keeping between vehicles and fire-safety distances are doctrine data in waiting (per army); the vehicles' own formation (`formation = "line"` in an order) is not read by the crew drill |
| 2026-12-10 | Tank crews judge their gun futile from their own rounds: AP rounds fired at one vehicle from one place (40 m) at the face it shows, 3 when the drill says our gun does not beat that face, 6 otherwise, without knocking it out; then they work round to its flank (off its side, a little behind its front, at 150-400 m) for up to 180 s. No smoke: the pack's rounds have no smoke or WP shell | `crates/doctrine/src/tank.rs` (`FUTILE_*`, `FLANK_*`, `Crew::shots_at`, `flanking`) | The counts are doctrine data in waiting; smoke rounds need a `RoundKind` (a smoke/WP shell bursting into a screen) before a crew can blind a tank it cannot beat |
| 2026-12-10 | Gun demolition: a man with a hand-placed charge (any anti-tank weapon of battle range ≤ 5 m) goes to an enemy gun within 120 m once no enemy he has seen in 30 s is within 20 m of it, sets the charge from 2.5 m for 20 s, and the charge acts at once with no fragments (the time fuse that let him take cover is not modelled); ahead of the anti-tank stalk | `crates/doctrine/src/demolition.rs` (`Demolition`, `SEEK_M`, `CLEAR_M`, `SET_S`), dispatch in `lib.rs` | A charge has no "demolition" kind, setting time or fuse delay in the pack: it is read from the weapon's battle range and the target's class; the conditions (crew gone, how close, how long) are constants that want to be doctrine data |
| 2026-12-10 | Emplaced guns as platforms of class `gun` (not armoured: no tank fright, not stalked or fought as a tank), crewless (`target`), whose "plates" (40 mm) stand for the steel of breech and recoil system, knocked out at the first perforation | `crates/core/src/platform.rs` (`PlatformClass::Gun`), `data/eras/1944/platforms.toml` (10.5 cm leFH 18) | A gun is not a vehicle: the pack has no description of an emplaced weapon, its crew serving it from outside, or of what destroys it; the platform box and plates are a stand-in |
| 2026-12-10 | End condition `knocked_out = { side, at_least }`: that many of a side's platforms knocked out (Brécourt: guns destroyed) | `crates/data/src/scenario.rs` (`Cond::KnockedOut`), `crates/sim/src/scenario_data.rs` (`outcome`) | The condition is data; what "knocked out" means for each kind of platform is the kernel's |
| 2026-12-10 | A comrade who gave himself up still blocks his own side's fire (kneeling, upright); before, men out of action were skipped and a German fired through his surrendered comrade every 3 s | `crates/sim/src/kernel.rs` (`fire`, friend in line of fire) | Prisoners have no record beyond `out_of_action`; who blocks whose fire is one coded rule |
| 2026-12-10 | Gait from wounds: a table by region class and AIS of the fastest gait (immobile, crawl, walk, quick, run) and the speed at it; blood loss caps the gait by ATLS class; the kernel turns a move into the fastest pace allowed; a man who cannot walk is a casualty | `crates/effects/src/body.rs` (`GAIT`, `loss_gait`), rb-core `Gait`, `Capacities`, `Person::is_casualty`, `kernel.rs` (`Act::Move`) | Wound tables are code constants of one body model (docs/17 §7); the gait ladder is an enum, so a mount or a vehicle crewman's own limits would need it extended |
| 2026-12-10 | The casualty's choices: a man who cannot walk crawls to cover within 10 m under fire, else lies for the aid man; the walking wounded (not leaders or aid men) dress their wound, take cover while fire is about, then walk back 200 m from the threat, weapon slung | `crates/doctrine/src/individual.rs` (`casualty`, `CASUALTY_CRAWL_M`, `AID_BACK_M`) | Casualty handling (aid posts, litter bearers, evacuation routes) has no description in the pack; the distances want to be doctrine data per army |
| 2026-12-10 | A whistle signal being blown is finished before the thrower's "Grenade!" (a broken-off whistle is heard as the blasts blown); the assault leader whistles "shift fire" at the lip (12 m), not as the final assault sets off; a base of fire presumes a clearing party out of its sight works along the work at 0.25 m/s from where it was last seen, or from the target point since the shift | `individual.rs` (`finish`, `whistle_until`; `party_front`, `CLEAR_PRESUMED_M_S`), `crates/doctrine/src/squad.rs` (`SHIFT_AT_M`) | Signal timing and dead reckoning of friends are doctrine with no description; the figures could be doctrine data |
| 2026-12-10 | A demolition man sets his charge only in a gun the assault holds (he or a comrade seen in the last minute within 25 m), its crew unseen for 120 s; entry grenades go in one volley (a comrade's grenade at the point counts until 10 s after its burst) | `crates/doctrine/src/demolition.rs` (`HELD_M`, `CLEAR_SEEN_S`), `individual.rs` (`entry_grenade`, `ENTRY_VOLLEY_S`) | Drill timings with no description in the pack; constants that want to be doctrine data |
| 2026-12-10 | Hedges stop or turn rounds by the wood in them: stems and trunks a Poisson field (per m² of footprint, diameter) struck at n·(d + calibre) per metre of path, each strike costing the chord of wood against `Timber`'s stopping thickness and turning the round 0.06 rad (1 sd); leaves and twigs alone 20 m to stop a rifle ball (was 4 m for the whole hedge); kinds `trimmed`, `field` (default), `bocage` | `crates/core/src/terrain.rs` (`HedgeWood`, `STEM_DEFLECT`, `Terrain::hedge`), `crates/effects/src/ballistics.rs` (wall crossing), `[map] hedge` (`crates/data/src/scenario.rs`) | Walls carry no per-wall description beyond material and size, so the wood is one description per map; that a hedge's resistance is its wood and how a strike turns a round is coded |
| 2026-12-10 | Horses as a side table of their riders: gaits, a physiology on the man's laws (CP, W', Skiba recovery slowed `recovery_k`), blown below the trot; the rider raised by the seat; a mounted horse a ballistic box resolved by region (head, legs, chest, body) | `crates/core/src/mount.rs`, `crates/sim/src/kernel/cavalry.rs` (`book_horse`, `horse_hit`, `horse_falls`), `crates/effects/src/ballistics.rs` (horse candidate) | The pack gives horse types and blades as numbers; what a mount is (a body under a man, carrying him, a separate target with its own wounds) is coded, as a vehicle's seats once were — the same "system made of parts" a description language would carry (docs/22) |
| 2026-12-10 | A horse refuses a solid front (two or more standing, steady men facing it within 5 m ahead and 1.2 m aside) and rides down anyone else in its path | `crates/sim/src/kernel/cavalry.rs` (`solid_front`, `ride_down`) | A rule over geometry and the men's state; its distances are kernel params, the rule itself would be a vocabulary item ("refuses an obstacle of kind X") in a mobility description |
| 2026-12-10 | The cavalry drill (walk, trot, gallop, charge by range; rally; recharge on the officer's horse's wind; pursuit) and the square against horse (a line unrolled onto a square four deep, laid out from the company's place in the battalion) | `crates/doctrine/src/cavalry.rs`, `crates/doctrine/src/close_order/square.rs` | Ranges and words are doctrine data; the shape of the manoeuvre (which file goes where) is code, as the close-order places are |
| 2026-12-10 | Wire: crossing cap, caught per metre (exponential freeing), cutting a lane kneeling, a Bangalore placed prone then fired across the belt, a shell's chance to cut from the ground of wire one round clears | `crates/sim/src/kernel/engineering.rs` (`eng_cap`, `wire_step`, `work_step`, `charges_step`, `shell_cut`) | Rates and sizes are data (`[wire.<kind>]`, `[[tool]]`, `[[shell_cut]]`); what a tool kind does (cut along, lie across and burst, sweep a lane) is a coded verb per `ToolKind`. A system language would describe a tool as an action on terrain state (docs/20) |
| 2026-12-10 | Mines: encounter by a step's path within half the trigger width (once per man and mine), weight threshold, effects Blast (a leg at a given AIS, docs/17), Bounding (delayed burst), Track (nearest track component destroyed); what a man believes of mines (signs at 60 m, blasts at 40/150 m, a 20 m disc) | `kernel/engineering.rs` (`mines_step`, `mine_fires`, `blast_cue`, `cues`), core `engineering::MineEffect` | Types are data; the three effects are an enum, the cue ranges constants (grade D) |
| 2026-12-10 | Engineer and minefield behaviour: breach the first uncut belt on the way with no known gap within 40 m (Bangalore before cutters, 12 m back), clear a lane through believed mined ground, halt 4 m short of uncut wire for 300 s, route through a lane or round a mark (at most 1.6 x the way) else halt 3 m short, freeze 10 s then probe out | `crates/doctrine/src/engineer.rs`, core `engineering::mine_route` | Doctrine constants in code; the breach sequence (SOSRA) is composed from units' orders, the "reduce" step coded |
| 2026-12-11 | Numbers of equipment and doctrine moved out of code: tank crew, anti-tank, gun-detachment and tank-infantry drill figures to the doctrine (`[doctrine.<id>.tank]`, `anti_tank`, `gun_drill`, `coop`); gun laying and ammunition fires to the platform (`gunnery`, `ammo_fire`); bullet width in a hedge to the weapon (`calibre_mm`) | `crates/doctrine/src/{tank,atgun,coop}.rs` (`doctrine_table!`), rb-core `Gunnery`, `AmmoFire`, `WeaponExtra::calibre_mm` | Moved: the data can say them (§7a); the code keeps the 1944 figures as defaults for packs that give none |
| 2026-12-11 | The hoplite figure: a spear for the long arm, a round shield before the left of the body, a bronze helmet to the chin, chosen by the era id `classical` (as the musket's brass and coat tails are by `napoleonic`) | `render/js/figures.js` (`buildFigure`), `render/catalogue/eras.json` (`shield`, helm `corinthian`) | The replay carries a weapon name and class, not what the man holds or wears (a shield, armour): the look is keyed by era, so a pack with spearmen and archers, or shields on one side only, cannot say so |
| 2026-12-11 | Removed: "a turretless vehicle slews its hull" (2026-12-09 line) is now any hull gun laid beyond its own arc (`arc_az_deg`, the arc's centre left of the bow): the hull turns the arc's centre onto the target, for an assault gun, a sponson or a hull gun beside a turret; a turretless hull told to traverse turns for the manned gun needing least turn. Removed: the crew drill's single main gun (`position(m.gun)`) | `crates/sim/src/kernel/platform.rs` (`fire_mount`, `bearing_gun_az`, `vehicle_view`), `crates/doctrine/src/tank.rs` (`Crew::step`) (agent P2, docs/33 §8) | Still coded: whether a gun is laid by the hull or a turret is read from its `part`; which gun the commander directs (armour: the first manned gun with an AP round, the pack's order; else least turn) and that the other guns fight only what is in their arcs are one rule for every vehicle |
| 2026-12-11 | Seats by name: two men of one job (`name` on a seat; a mount's `operator` and `loader` name a seat or, as before, a role's first seat) | `crates/data/src/platform.rs` (`slot_ix`) (P2) | Data now; the roles themselves are still an enum (commander, gunner, loader, driver, bow_gunner, passenger) with a coded order of command |
| 2026-12-11 | Gap crossing, step, breakdown and wire under the tracks: a cut wider than `trench_m` stops the hull at its lip and routes go round it; `step_m` replaces the 0.8 m for all; a breakdown by `mtbf_km` per metre driven puts out the first drive-train component (transmission, engine, track), the crew staying; a belt driven through gets a gap of `wire_lane_m` | `platform_route.rs` (`wide_cut`, `step_m`, `leg_time`), `platform.rs` (`platform_move`, `break_down`), `engineering.rs` (`crush_wire`) (P2) | The numbers are data; ditching (nosing into a cut or crater and sticking), bellying on a crest, a chance to cross a gap near the limit, and unditching are not modelled (the map has no crater feature and a map trench no width) |
| 2026-12-11 | Tank-infantry cooperation as tank doctrine data: `with_infantry` (0: the tank keeps its own timetable, takes no targets or words from infantry), `coop_range_m`, `urged_s`, `hold_s`, `indicated_s`; every tank-table key may be left out of a pack (the code's 1944 default) | `crates/doctrine/src/tank.rs` (`TankDoctrine`, the `doctrine_table!` `optional` block) (P2) | The infantry side (`coop.rs` `Coop::leader`: halting for tanks, showing them targets) is still the 1944 drill for every army: the change is written for the infantry agent (docs/33 §8.6) |
| 2026-12-16 | Wire-guided missiles flown tick by tick (docs/66): a side list of missiles in flight; gathering onto the line of sight after launch, the operator's tracking error (an Ornstein-Uhlenbeck offset scaled by his suppression, skill and handling), lagged steering with a lead on the target's crossing rate, drift on the remembered rate when he cannot see the target, a lost missile flying on ballistically to the ground; the last 30 m through the gun's strike ray; sub-steps of 0.05 s, track samples every 0.5 s | `crates/core/src/guided.rs`, `crates/sim/src/kernel/guided.rs` (`SUBSTEP_S`, `TERMINAL_M`, `SEE_MIN`, `SAMPLE_S`, `operator_k`, `control_lost`) | The round's `guidance` table gives the operator's error, the gathering and his lags (data); how a man flies a missile along his sight line (MCLOS by thumb-stick, SACLOS by keeping the cross-hair on) is one coded law for both kinds, and what costs him control is a coded list of his states |
| 2026-12-16 | A dug-in launcher of guided missiles gets a scrape of its own size (0.5 m about it, the spoil a ring by volume), not the towed gun's 6 m pit; an operator launches, chooses and flies only by his own sight (the vehicle senses' test) | `crates/sim/src/scenario_data.rs` (gun pit), `crates/sim/src/kernel/guided.rs` (`operator_sees`) | The pit is chosen by whether a mount's round has `guidance`: a gun spec has no field for the pit's size (a candidate for the DSL: an emplacement per weapon) |

### 7a. Numbers in code: physics, equipment, doctrine

Audit of the numeric constants in `crates/` (`const NAME: f64`, and the two `u32` futility counts
of the tank drill), December 2026, at `cf00716`: **390**. Each is one of:

- **(a) physics or model setting**: a law of nature, a fitted constant of a model, a numerical or
  algorithmic setting (grids, memory windows, replan thresholds), a test or tool setting. Stays in
  code with a comment giving its grade and source (§3). **285.** About 70 of them, mostly
  algorithmic (grids, search radii, memory windows, replan thresholds), have a comment that names
  no grade or source yet.
- **(b) a property of equipment**: of a weapon, a round, a vehicle, a gun, a mine. Belongs on the
  pack's weapon / munition / platform record, or is derived from a field there. **23: 9 moved,
  14 not yet.**
- **(c) doctrine or training**: what an army teaches its men and crews. Belongs in the army's
  doctrine file. **82: 49 moved, 33 not yet.**

What moved. The 1944, 1916 and Napoleonic fingerprints are identical before and after: the pack
values and the code defaults are the 1944 figures, bit for bit.

| Constants | Now | Pack key | 1944 | 1973 |
|---|---|---|---|---|
| Tank crew drill: opening ranges (MG 600, HE 1,200, AP 1,400 m), hopeless 500 m, ambush 400 m, hatches, backing off, leading / following the infantry, bounds, keeping the line, clear of friends, futility, flanking, out of a gun's arc (24) | `TankDoctrine` (rb-doctrine `tank`) | `[doctrine.<id>.tank]` | `us.toml` (the German inherits) | Israel: AP 2,500 m (C practice, D figure); Syria: AP 1,500 m (D); the rest 1944 figures, D |
| Infantry against tanks: AT fire 90 m, aim 2 s, stalk 300 / 150 m, close assault 60 m, escort 50 m, grenades 20 m, take up / sling (9) | `AntiTankDoctrine` | `[doctrine.<id>.anti_tank]` | `us.toml` | 1944 figures, D |
| Gun detachment drill: displace 60 m, lull 30 s, move after fire 600 s, cover area 40 m, HE at infantry 800 m, hopeless 300 m, guard 120 / 100 m (8) | `GunDrillDoctrine` (rb-doctrine `atgun`) | `[doctrine.<id>.gun_drill]` | `us.toml` | 1944 figures, D |
| Tank-infantry cooperation: withdraw 150 m, own tank 300 m, blinding fire 200 m, ahead of the tank 40 m, show / warn a tank, go to it 40 m (8) | `CoopDoctrine` (rb-doctrine `coop`) | `[doctrine.<id>.coop]` | `us.toml` | 1944 figures, D |
| Gun laying: range error 0.11 of range, bracketing 0.5, lead error 0.3, lay 3 -> 0.5 mrad, on the move x4 (6) | rb-core `Gunnery` on `PlatformType` | `gunnery = { ... }` per platform | every platform, T | every platform: 1944 figures, D, sight and stabiliser named |
| Ammunition fires: explode 0.3, cook-off 90 s (2) | rb-core `AmmoFire` | `ammo_fire = { ... }` per platform | every platform, D | 1944 figures, D, stowage named |
| Bullet width in a hedge, 8 mm (1) | `WeaponExtra::calibre_mm` (fallback 8 mm) | `calibre_mm` | `[defaults.weapon]` 8 mm, D (1916 the same) | per weapon: 7.62 / 9 mm, A |

Left for the Valley of Tears follow-up (1973 values that are grade D, carried over from 1944): all
of `gunnery` for the Sho't Kal, T-55, T-62 and BMP-1 (range error by sight: stadiametric graticule
or ranging gun; bracketing; laying; the on-the-move factor with the T-55 / T-62 STP-2 and the
Centurion's stabiliser), `ammo_fire` for all four (brass-cased L7 rounds against the T-55's hull
racks), and every doctrine key except the AP opening ranges. The working tree also holds another
agent's uncommitted `fire_control` / `night` platform fields (docs/24), which overlap
`gunnery.range_err_sd` and `moving_mult`: whoever takes them up should merge them into `gunnery`.

Not moved yet (classified, still in code, with the record each belongs to):

- Equipment: vehicle step climb and crossing speed (`CLIMB_MAX_M`, `CLIMB_MPS`) and felling
  (`FELL_CRAWL_MPS`, `FELL_S`) to `mobility`; vision through ports when buttoned
  (`BUTTONED_SEARCH`) to the slots' ports; inner spall chance (`INNER_SPALL_P`) to the plates;
  fragments per kg of filler (`FILLER_FRAGS_PER_KG`) to the round; an enemy gun's arc
  (`ATG_ARC_RAD`) from the gun's carriage traverse; spades out (`SPADES_OUT_S`) to `gun`; the
  stoppage drill (`DRILL_S`) to the weapon; setting a charge (`SET_S`, `AT_GUN_M`) and the
  Bangalore stand-back (`BACK_M`) to the charge; a probe's find chance (`PROBE_FIND_P`) to the
  mine.
- Doctrine: trench clearing (rb-doctrine `clearing`: reach, gaps, throws ahead, bounds; 9), fire
  and movement (`BOUND_S`, `BOUND_M`, assault position and assault fire range, fall-back and
  withdrawal steps, aid post distance), the platoon (presumed march pace, displacing, base
  behind), the smoke interval, the company commander's leader-back distance, the support
  position band (`SUPPORT_MIN_M`, `SUPPORT_MAX_M`), engineers (gap search, wire halt and wait,
  misfire wait, clear place), the demolition search radius, mine probing (`PROBE_MPS`,
  `PROBE_LANE_M`, `PROBE_LIFT_S`), vehicle recognition range (`RECOGNISE_M`, training).

The full table, by file (names as at `cf00716`; a moved name is now a pack key in lower case):

| File | (a) model / physics: stays in code | (b) equipment | (c) doctrine / training |
|---|---|---|---|
| `core/src/belief.rs` | 2: `FORMATION_MEMORY_S`, `CAP` | — | — |
| `core/src/believed.rs` | 3: `LEARN_NEAR_M`, `LEARN_SEE_M`, `LEARN_TRANSMITTANCE` | — | — |
| `core/src/c2.rs` | 1: `PHASE_LINE_M` | — | — |
| `core/src/engineering.rs` | 5: `LANE_KEEP_M`, `HALT_SHORT_M`, `ROUND_END_M`, `LANE_AXIS_M`, `ROUND_MAX_F` | — | — |
| `core/src/lib.rs` | 3: `SHIFT`, `LN2_64_HI`, `LN2_64_LO` | — | — |
| `core/src/mount.rs` | 2: `SEAT_BELOW_WITHERS_M`, `SEATED_EYE_M` | — | — |
| `core/src/nav.rs` | 3: `CLIMB_COST_M_PER_S`, `NODE_OUT_M`, `NODE_ALONG_M` | — | — |
| `core/src/platform.rs` | 3: `WEAVE_PER_S`, `WEAVE_MIN_LENGTHS`, `HEAD_OUT_M` | not yet: `FELL_CRAWL_MPS`, `FELL_S`, `BUTTONED_SEARCH` | — |
| `core/src/terrain.rs` | 5: `FOOT_MARGIN_M`, `STAND_TOP_M`, `FIRE_SHOW_M`, `PARAPET_WIDTH_M`, `EPS` | — | — |
| `core/src/wallgrid.rs` | 2: `CELL_M`, `EPS` | — | — |
| `doctrine/src/atgun.rs` | 5: `SPOTTED_AFTER_FIRE_S`, `GUN_ON_US_RAD`, `DISPLACE_COVER_M`, `STUCK_S`, `COVER_LULL_S` | — | **moved:** `DISPLACE_M`, `LULL_S`, `MOVE_AFTER_FIRE_S`, `COVER_AREA_M`, `HE_INF_M`, `HOPELESS_M`, `GUARD_M`, `GUARD_THREAT_M` |
| `doctrine/src/cavalry.rs` | 1: `EMPTY_FRONT_S` | — | — |
| `doctrine/src/clearing.rs` | 13: `PRESUMED_AHEAD_M`, `ON_TRENCH_M`, `ON_BANK_M`, `CONTACT_AGE_S`, `CONTACT_ERR_M`, `NEAR_FIRST_M`, `SHORT_OF_BURST_M`, `DANGER_LATERAL_M`, `DANGER_SHORT_M`, `DANGER_OVER_M`, `DANGER_RADIAL_M`, `MASK_BODY_Z_M`, `AIMED_AHEAD_M` | — | not yet: `CLEAR_REACH_M`, `PAIR_GAP_M`, `LEADER_GAP_M`, `FILE_GAP_M`, `THROW_AHEAD_M`, `TRAVERSE_THROW_AHEAD_M`, `BARE_BOUND_M`, `PAIR_LEASH_M`, `SHIFT_AHEAD_M` |
| `doctrine/src/close_order.rs` | 2: `LOOSE_MARK_S`, `COVER_LOSS_R_M` | — | — |
| `doctrine/src/close_order/skirmish.rs` | 1: `PAIR_BACK_M` | — | — |
| `doctrine/src/company.rs` | 4: `ENEMY_ERR_M`, `WALK_TO_M`, `BACK_M`, `LEADER_FRESH_S` | — | not yet: `LEADER_BACK_M` |
| `doctrine/src/coop.rs` | 5: `TANK_NEAR_M`, `PATH_AHEAD_M`, `PATH_SIDE_M`, `GUN_ON_RAD`, `COVER_M` | — | **moved:** `WITHDRAW_M`, `OWN_TANK_M`, `BLIND_FIRE_M`, `INF_AHEAD_OPEN_M`, `SHOW_M`, `SHOW_EVERY_S`, `WARN_EVERY_S`, `GO_TO_TANK_M` |
| `doctrine/src/demolition.rs` | 5: `PLACED_M`, `CLEAR_M`, `CLEAR_SEEN_S`, `HELD_M`, `HELD_SEEN_S` | not yet: `AT_GUN_M`, `SET_S` | not yet: `SEEK_M` |
| `doctrine/src/engineer.rs` | 4: `FREEZE_S`, `WARN_S`, `SHOUT_DEFER_S`, `MISFIRE_CLEAR_M` | not yet: `BACK_M` | not yet: `GAP_NEAR_M`, `WIRE_HALT_M`, `WIRE_WAIT_S`, `MISFIRE_WAIT_S`, `CLEAR_PLACE_M` |
| `doctrine/src/ground.rs` | 7: `GRID_M`, `DEFENDER_EYE_M`, `MOVER_M`, `OBJ_TARGET_M`, `MIN_T`, `K`, `TRENCH_MIN_LEN_M` | — | not yet: `SUPPORT_MIN_M`, `SUPPORT_MAX_M` |
| `doctrine/src/individual.rs` | 51: `ENTRY_SAME_POINT_M`, `ENTRY_VOLLEY_S`, `ENTRY_TARGET_R_M`, `ASSAULT_FIRE_OBJ_R_M`, `CLOSE_RETURN_FIRE_S`, `CLOSE_RETURN_FIRE_M`, `MIN_THROW_M`, `CLEAR_RUSH_FIRE_M`, `HEARD_GRENADE_ERR_M`, `CUT_MIN_THROW_M`, `CLOSE_ASSAULT_ENEMY_M`, `TANK_ON_ME_M`, `TANK_ON_ME_S`, `CLOSE_ASSAULT_HEARD_S`, `CLOSE_ASSAULT_ERR_M`, `FALLBACK_AGAIN_S`, `ROUT_CLEAR_M`, `FALLBACK_HOLD_CLEAR_M`, `WITHDRAW_CLEAR_M`, `WITHDRAW_MIN_M`, `FRIEND_LINE_LAT_BASE_M`, `FRIEND_LINE_LAT_PER_M`, `FRIEND_LINE_RADIAL_PER_M`, `CLOSE_RANGE_M`, `INF`, `PLACED_BEARING_TAN`, `MAIN_THREAT_MIN`, `MAIN_THREAT_FRESH_S`, `POSITION_REACH_M`, `COVER_SNAP_M`, `MIN_SPACING_M`, `SUPPORT_TRAVERSE_HALF_M`, `CASUALTY_CRAWL_M`, `CLEAR_PRESUMED_M_S`, `SUPPORT_REACH_EXTRA_M`, `SUPPORT_SELF_DEFENCE_M`, `SUPPORT_TRAVERSE_STEP_M`, `OVERHEAD_CLEAR_M`, `OVERHEAD_CLEAR_PER_M`, `DANGER_OVER_AUTO_M`, `DANGER_OVER_AIMED_M`, `PRESUMED_PACE_M_S`, `PRESUMED_MAX_M`, `PRESUMED_FOR_S`, `PRESUMED_STEP_M`, `PRESUMED_SPREAD_M_S`, `PRESUMED_SPREAD_MAX_M`, `MASK_SHORT_M`, `MASK_NEAR_M`, `WALL_SHORT_OF_H_M`, `WALL_SHORT_OF_M` | — | not yet: `BOUND_S`, `BOUND_M`, `ASSAULT_POSITION_M`, `ASSAULT_FIRE_RANGE_M`, `WITHDRAW_BOUND_M`, `FALLBACK_STEP_M`, `AID_BACK_M` |
| `doctrine/src/individual/incoming.rs` | 3: `SAME_M`, `WARNED_KEEP_S`, `ESCAPE_STEP_M` | — | — |
| `doctrine/src/messenger.rs` | 9: `SEEN_S`, `THERE_M`, `LOOK_AMONG_M`, `VISIT_M`, `SEARCH_LEG_M`, `SEARCH_S`, `AGAIN_S`, `BOUND_M`, `DOWN_S` | — | — |
| `doctrine/src/platoon.rs` | 8: `STAGE_TIMEOUT_S`, `MARCH_PRESUMED_AFTER_S`, `FRIEND_AGE_S`, `MOP_ERR_M`, `COMPLETE_NEAR_M`, `MOP_SAME_M`, `MOP_MAX_S`, `MOP_PAUSE_S` | — | not yet: `MARCH_PRESUMED_MPS`, `DISPLACE_EVERY_S`, `BASE_BEHIND_M` |
| `doctrine/src/squad.rs` | 9: `LAG_WAIT_S`, `DEPLOY_S`, `RALLY_REPEAT_S`, `ASSEMBLE_SLACK_M`, `ASSEMBLE_MAX_S`, `SHIFT_AT_M`, `ADVANCE_REPEAT_S`, `DESIGNATE_CHANGE_RAD`, `UNPLACED_REPORT_ERR_M` | — | not yet: `SMOKE_INTERVAL_S` |
| `doctrine/src/tank.rs` | 13: `MINE_HALT_EXTRA_M`, `COOP_RANGE_M`, `URGED_S`, `HOLD_S`, `INDICATED_S`, `ARMOUR_CALL_S`, `ATG_MEMORY_S`, `ATG_FACE_RAD`, `DEFILE_GROUND`, `DEFILE_SIDE_M`, `DEFILE_AHEAD_M`, `DEFILE_STEP_M`, `PLACED_M` | not yet: `ATG_ARC_RAD` | **moved:** `MG_RANGE_M`, `HE_RANGE_M`, `AP_RANGE_M`, `AP_HOPELESS_M`, `AMBUSH_M`, `HATCH_SHUT_S`, `HATCH_SHUT_M`, `AT_FIRE_M`, `AT_AIM_S`, `BACK_OFF_M`, `BACK_HOLD_S`, `TANK_LEAD_OPEN_M`, `INF_LEAD_CLOSE_M`, `BOUND_M`, `OVERWATCH_S`, `LINE_LEAD_M`, `LINE_WAIT_MAX_S`, `CLEAR_OF_VEHICLE_M`, `CLEAR_OF_INFANTRY_M`, `FUTILE_ROUNDS_PROOF`, `FUTILE_ROUNDS`, `FUTILE_PLACE_M`, `FLANK_MIN_M`, `FLANK_MAX_M`, `FLANK_S`, `ATG_BACK_M`, `AT_STALK_ATTACK_M`, `AT_STALK_DEFEND_M`, `CLOSE_ASSAULT_M`, `CLOSE_ESCORT_M`, `GRENADE_TANK_M`, `TAKE_UP_M`, `SLING_AFTER_S` |
| `doctrine/src/util.rs` | 4: `VOICE_DB`, `SHOUT_DB`, `ORDER_MARGIN_DB`, `COMMAND_MARGIN_DB` | — | — |
| `effects/src/armour.rs` | 6: `RICOCHET_DEG`, `SPALL_HALF_DEG`, `CREW_RADIUS_M`, `SPALL_PER_MM`, `COMP_E_J`, `SPALL_E_J` | not yet: `INNER_SPALL_P`, `FILLER_FRAGS_PER_KG` | — |
| `effects/src/ballistics.rs` | — | **moved:** `BULLET_CALIBRE_M` | — |
| `effects/src/powder.rs` | 1: `ROOT_2PI` | — | — |
| `effects/src/smoke.rs` | 1: `ROOT_2PI` | — | — |
| `effects/src/smoke_tests.rs` | 1: `EYE` | — | — |
| `effects/src/structures.rs` | 5: `TAMPING_C`, `SHELL_COUPLING`, `CONTACT_M`, `MAN_HOLE_M`, `SPOT_MERGE_M` | — | — |
| `harness/src/cmd/facing.rs` | 2: `OUTLIER_DEG`, `MATCH_DEG` | — | — |
| `harness/src/cmd/gallery.rs` | 2: `GALLERY_THIN_S`, `UMPIRE_RATE_S` | — | — |
| `harness/src/export/replay.rs` | 2: `QUIET_S`, `SMOKE_KEY_S` | — | — |
| `senses/src/formations.rs` | 8: `MAX_BODY_RADIUS_M`, `MAX_BODY_GAP_M`, `FRIEND_DETAIL_M`, `OTHER_DETAIL_M`, `POSITION_STEP_M`, `REAR_GLANCE_S`, `REAR_LOCAL_M`, `REAR_ALARM_S` | — | — |
| `senses/src/lib.rs` | 1: `FRIEND_TOUCH_M` | — | — |
| `senses/src/pairs.rs` | 1: `CELL_BIAS` | — | — |
| `senses/src/tests.rs` | 1: `STEP` | — | — |
| `sim/src/drills.rs` | 5: `START_Y`, `MOVE_M`, `KILLED_SHARE`, `UMPIRE_WOUND_J`, `REST_S` | — | — |
| `sim/src/fidelity.rs` | 3: `POLICY_PERIOD_S`, `NEAREST_CELL_M`, `TRACK_SPARE_M` | — | — |
| `sim/src/kernel.rs` | 6: `CROUCH_SPEED_F`, `SWITCH_WEAPON_S`, `BODY_REACH_M`, `SWING_SAME_RAD`, `MESSENGER_CALL_M`, `MESSENGER_SEEN_S` | — | — |
| `sim/src/kernel/atgun.rs` | 10: `POST_REACH_M`, `PUSH_N`, `BREAKAWAY`, `STATIC`, `PUSH_CP_SHARE`, `PUSH_MAX_MPS`, `PUSH_TURN_RAD_S`, `CRR_ROAD`, `CRR_TRACK`, `CRR_FIELD` | not yet: `SPADES_OUT_S` | — |
| `sim/src/kernel/barrel.rs` | — | not yet: `DRILL_S` | — |
| `sim/src/kernel/engineering.rs` | 14: `SUSPECT_M`, `BLAST_NEAR_M`, `BLAST_SEE_M`, `SIGN_SEE_M`, `SIGN_H_M`, `SURFACE_SEE_M`, `SURFACE_H_M`, `SURFACE_KEEP_M`, `MISFIRE_SEE_M`, `TAPE_SEE_M`, `DAY_LIGHT`, `AT_WIRE_M`, `CLEAR_AHEAD_M`, `CREW_HIT_P` | not yet: `PROBE_FIND_P` | not yet: `PROBE_MPS`, `PROBE_LANE_M`, `PROBE_LIFT_S` |
| `sim/src/kernel/hulls.rs` | 5: `HULL_CLEAR_M`, `STEER_M`, `LOOK_M`, `NEAR_M`, `AT_HULL_M` | — | — |
| `sim/src/kernel/platform.rs` | 4: `BURN_RATE_S`, `REFINE_FOOT_M`, `REFINE_HIT_S`, `FUEL_LEAK_LPS` | **moved:** `RANGE_ERR_SD`, `BRACKET_KEEP`, `LEAD_ERR`, `LAY_SETTLED_MRAD`, `LAY_START_MRAD`, `MOVING_MULT`, `BURN_OUT_S`, `AMMO_EXPLODE_P`; not yet: `CLIMB_MPS`, `CLIMB_MAX_M` | — |
| `sim/src/kernel/platform_route.rs` | 5: `ROUTE_CELL_M`, `REPLAN_M`, `ROUTE_MARGIN_M`, `PUSH_WALL_S`, `CREEP_MPS` | — | — |
| `sim/src/kernel/platform_senses.rs` | 9: `DETECT_R0_M`, `DETECT_RATE`, `MOVING_MULT_SEEN`, `FIRING_MULT_SEEN`, `HEAR_MARGIN_DB`, `ABSORB_DB_M`, `FEAR_PER_S`, `FEAR_R_M`, `MOVING_SEARCH` | — | not yet: `RECOGNISE_M` |
| `sim/src/kernel/walls.rs` | 7: `REPLAN_S`, `REPLAN_MOVE_M`, `WAYPOINT_M`, `OFF_WALL_MPS`, `NEAR_M`, `SHORT_M`, `NEAR_STANDOFF_M` | — | — |
| `sim/src/linefight.rs` | 5: `VOLLEY_GAP_S`, `VOLLEY_SHARE`, `VOLLEY_MAX_S`, `FRONT_QUANTILE`, `BREAK_SHARE` | — | — |
| `sim/src/scenario.rs` | 2: `DEFAULT_LIMIT_S`, `RAID_CLEAR_M` | — | — |
| `sim/src/scenarios/1944/drills/march.rs` | 1: `MARCH_KM` | — | — |
| `sim/src/scenarios/1944/march.rs` | 2: `MARCH_FRONT_M`, `MARCH_ROW_M` | — | — |
| `sim/src/stats.rs` | 2: `RANGE_BIN_M`, `ARRIVAL_M` | — | — |
| `sim/tests/cqb.rs` | 1: `LIMIT_S` | — | — |
