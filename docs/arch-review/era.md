# Era and data generality review: real-bellum @ fd5c32c (read-only)

Scope: README, docs/01, docs/06 (steps 0–6 done, 7–12 open), docs/07 §10, and the code in core, data, sim (pack, scenario, maida, raid1916, kernel, stats, linefight), doctrine, harness (validate, gallery, main), render/viewer.
Key: **Eff** is S (≤1 day), M (2–5 days) or L (≥1 week). **BI** = can be done keeping 1944 results bit-identical.

## 0. Verdict in five lines

- Values are in good shape: Params with grades, three packs, loader with hashing. Docs/06 is an honest and accurate inventory; most of its "still naming 1944 things" list is still true.
- The structural blockers are closed Rust vocabularies that the packs can only *relabel*, not *extend*: `Billet` (16), `WeaponClass` (7), `Echelon` (4), `Formation` (5), `Channel` (4), `SmokeKind`, `Command`, `Act`. The Napoleonic pack shows the cost. A battalion commander is `PlatoonLeader` at `Echelon::Company`, a company is `Echelon::Platoon`, a drummer is a `Messenger`, and a musket is class `rifle`.
- "Side" is used as nation, army, alliance and hostility all at once. Hostility is `side != mine` everywhere. Stats are `[_; 2]` arrays. A third side panics in the kernel's counters.
- The era pack is process-global (two `OnceLock`s). This is why scenarios of different packs need child processes, and it makes coalitions across packs impossible.
- Scenarios are Rust functions (forces, rosters, terrain, orders). Packs carry only the parts the 1944 builders happened to factor out.

## 1. Findings

### 1.1 Sides, nations, two-sidedness

| # | Where | What | Blocks | Fix | Eff | BI |
|---|---|---|---|---|---|---|
| S1 | sim/src/scenario.rs:16-17, sim/src/lib.rs:20,43 | `US = Side(0)`, `GER = Side(1)`; `def = if att == US { GER } else { US }` | 3+ sides, coalition, civilians | `Scenario.sides: Vec<SideDef{name, army(s), relation}>`; the defender is "sides hostile to the attacker" | S | yes |
| S2 | scenario.rs:34-57 | `ScenarioConfig{us_quality, ger_quality, us_no_bar, ger_no_mg}`; `variant()` panics on unknown flags; `quality(side)` returns ger_quality for every side ≠ 0 | every pack: Maida uses `cfg.quality(BRITISH)` = `us_quality` (maida.rs:126) | `quality: Vec<Quality>` by side; `variants: BTreeSet<String>`, checked against flags the pack's org tables declare. Keep `--us-green`, `--no-bar` as aliases | S | yes |
| S3 | harness main.rs:59,89-94,145-153,494-503; gallery.rs:106-110 | CLI flags and the run-header JSON fields are `us_*` / `ger_*` / `no_bar` / `no_mg` | 3+ sides; meaningless in other eras | `--quality SIDE=green`, `--variant NAME`; header `"quality":[..]`. Keep the old JSON keys for 1944 if replay diffing needs them | S | yes (header text changes, sim doesn't) |
| S4 | scenario.rs:108 `empty_world` | Side names hard-coded "US"/"German"; only maida.rs:123 and raid1916.rs:132 overwrite them | correct labels in every non-1944 replay | `empty_world` takes names from the scenario's side defs | S | yes |
| S5 | core/belief.rs:210-211; kernel.rs:124,128; senses integrate.rs:246,283,309; situation.rs:207; musket.rs:157; senses lib.rs:1076 | Hostile ≡ `c.side != Some(my_side)`, and an unidentified contact (`side: None`) counts as hostile | coalition (an ally is shot as an enemy); civilians and non-combatants (shot on sight); surrender or parley | `Relations` matrix in World (`Hostile/Allied/Neutral`, symmetric, from the scenario); `fn hostile(a, b)`; identification percept gains `Identity::{Side(s), Uniform(army), Unknown}`. Doctrine gets a rules-of-engagement Param for Unknown | M | yes (2-side matrix = today) |
| S6 | sim/stats.rs:20-37,94,126,134; kernel.rs:766,968,1262; exercises.rs:307-321; linefight.rs:16-31,91-92 | `[u64; 2]`, `[SideSummary; 2]` indexed by `side.0 as usize` | a 3rd side **panics** (index out of bounds) | `Vec` sized from `w.sides.len()` | S | yes |
| S7 | kernel/musket.rs:96-112; linefight.rs:99 | Line probe folds side≥1 into 1 (`side.0.min(1)`), and `def = Side(1 - att.0)`. The probe runs only if some weapon has `smoke_kg`, i.e. it is keyed on black powder | 3+ sides; a pike-and-shot or melee line fight gets no record | Per-side samples; enable it from the scenario's outcome spec, not from a weapon property | S | yes |
| S8 | sim/lib.rs:41-80 `outcome`; 93-117 `hedgerow_outcome` (a duplicate) | Fixed thresholds: 4 men within 60 m, none within 120/150 m, 25 m, broken at 1/4 strength; two sides | sieges (hold a breach, wall), ancient battles (rout, not the objective), modern (time-on-objective, casualty limits), multi-side | Outcome spec as data: a list of named predicates from a Rust registry (`side_broken{frac}`, `holds{side, radius, count}`, `withdrew{radius}`) with parameters per scenario. Delete `hedgerow_outcome` | M | yes |
| S9 | data/eras/*/pack.toml `sides = [...]`; sim/pack.rs:22-33,98-115 | The pack fixes side index → one army. `side_of(army)`; doctrine, signals and grenades come by side | British + Portuguese on one side; the same pack with the sides swapped; two armies of one nation; civilians | Army per **unit** (org tables already name `army`); the scenario binds armies to sides. `default_controllers` takes the doctrine from `unit.army`, not `p.side` | M | yes |

### 1.2 Closed vocabularies in core

| # | Where | What | Blocks | Fix | Eff | BI |
|---|---|---|---|---|---|---|
| V1 | core/org.rs:6-11, 47-55; doctrine lib.rs:279-298 `kind()` | `Billet` is a closed enum of 16; `ROLE_TRAITS: OnceLock<[BilletTraits;16]>`. A pack relabels roles but cannot add one. napoleonic/org/roles.toml maps captain→PlatoonLeader and drummer→Messenger; 1916 reuses AutoRifleman for the Lewis gunner (raid1916.rs:146) | every era: centurion, archer, pikeman, standard-bearer, drone operator, RTO, civilian | `RoleId(u16)` indexing `World.roles: Vec<RoleDef{id, name, traits}>` loaded from the pack. `BilletView` carries `traits` (P3-safe). Keep `Billet` as a 1944 alias table during migration | M-L | yes (ids in the same order) |
| V2 | doctrine/close_order.rs:135,143,160,232-234,462,482,500,533; maida.rs:43-49 | The close-order controllers match role *names* (`Billet::Rifleman`, `is_closer = SquadLeader|PlatoonSergeant|PlatoonLeader|Guide`), ignoring the traits that exist (`file_closer`, `leader_echelon`) | any pack whose roles differ from the Maida mapping; a regression of docs/06 step 3 | Add traits `in_ranks: bool` and `musician`. Use `file_closer` / `leader_echelon` for the rest | S | yes |
| V3 | core/org.rs:112; doctrine lib.rs:255; maida.rs:72-80 | `Echelon {Team, Squad, Platoon, Company}`. The layer is picked by `Platoon|Company`, and a Napoleonic battalion is booked as `Company` | battalion and above, legion/cohort/century, modern section/fireteam, any echelon not on this list | `Echelon(u8)` depth plus a name from the pack. Controller layer by `depth >= doctrine.plan_depth` | M | yes |
| V4 | core/org.rs:115; scenario.rs:110-118 `formation_offset` | Five formations with fixed geometry (wedge 0.7). Close order bypasses it with its own `places()` | phalanx, shield wall, square, column of divisions, wedge (cuneus), modern bounding overwatch | `FormationDef` in the pack (generator id + params: ranks, file_m, rank_m, angle). Generators stay in Rust | M | yes |
| V5 | core/data.rs:34; catalogue.rs:9-11; DoctrineParams `[_;7]` arrays (doctrine lib.rs:51-58); stats.rs:6-7; validate.rs:40 (`hits[s][..6]`); senses lib.rs:300-310,392-395,617-629; doctrine individual.rs:599,1821,2075,2184-2193; drills.rs:565; kernel.rs:975,1198 | `WeaponClass` is the key for doctrine tables, signatures, recognition, the bipod and automatic flags, stats and validation. Muskets are booked as "rifle". `Grenade` is a pseudo-class for fragments | bows, crossbows, slings, javelins, pikes, swords, cannon, RPG/ATGM, drones; per-weapon signatures (black powder ≠ smokeless) | Weapons carry pack-defined **tags** (`support`, `sidearm`, `automatic`, `crew`, `missile`, `melee`) and per-type `Signature` and `Use` fields (docs/06 step 8). DoctrineParams keyed by tag or weapon name with a default. Stats keyed by `WeaponTypeId` plus `Mechanism` | L | yes (7 tags = 7 classes) |
| V6 | core/data.rs:38-79; data/catalogue.rs:54-80 | Every `[[weapon]]` **must** give `bullet_kg, muzzle_v, bc_g1, capacity, cyclic_rpm, battle_zero_m, tracer_ratio, rounds_per_stoppage, cartridge_kg`. Melee exists only as `WeaponExtra::bayonet` on a firearm | sword, spear, pike, shield, bow (draw weight, arrow mass, loose interval), artillery piece | `WeaponType { name, mass, tags, modes: Vec<Mode> }`, `Mode::{Projectile(ProjSpec+Drag), Thrown(ThrowSpec), Strike(Strike), Area(Munition)}` (docs/06 §3.2, unbuilt). The loader reads a `[weapon.mode.*]` per family | L | yes |
| V7 | core/person.rs:63-74 | `Kit{weapon: Option<WeaponState>, grenades, smoke_grenades, grenade_type, smoke_type, first_aid_dressings}` | sword + shield + pila; bow + quiver + dagger; rifle + NVG + radio + plates; spare magazines vs loose rounds; drones | `Kit{items: Vec<ItemLot{ty: ItemId, n, state}>, in_hand: [Option<slot>;2], worn: Vec<ItemId>}`; armour as worn items with region coverage | L | yes (lots built in today's order) |
| V8 | core/control.rs:111-140 | `Act::{Fire, ThrowGrenade, ThrowSmoke, Strike{at: ContactKey}, ClearStoppage}` | loose an arrow, throw a javelin, push of pike, shield up, launch a drone, use the radio, fire a flare (1916 already lacks one) | `Act::Use{item, mode, at: Target}`; keep `Fire`/`ThrowGrenade` as sugar that lowers to `Use` | M | yes |
| V9 | core/world.rs:57-67; data/catalogue.rs:84-90; ports.rs:241 | `SmokeKind {Hc, Wp, Nb39, BlackPowder}`: a nation-named variant (Nb39) used as a physics key | burning buildings, dust, modern multispectral smoke (blocks thermal), fire pots | `SmokeTypeId` into a pack `[[obscurant]]` table (build-up, burn time, height, depth per kg, spectral bands) | S-M | yes |
| V10 | core/c2.rs:59-71,139-146,179-185; comms lib.rs:185-207,345,368,400-404,446,492-499 | `Channel {Voice, Whistle, HandSignal, Runner}`; `SignalPlan{whistle}` only. Napoleonic drums are not a channel: drummers are "Messenger" (roles.toml note) | drums, bugles, horns, flags and standards (ancient to Napoleonic); field telephone (1916); radio nets with range, jamming and encryption, data links (modern) | `Channel::{Voice, Instrument(InstrId), Visual(VisId), Wire(NetId), Radio(NetId), Runner}`, defined in pack `channels.toml`; `SignalPlan` per instrument (docs/06 step 9). Radio needs a `Net` entity in World (members, freq, state) | M (instr.) + M (radio) | yes |
| V11 | core/c2.rs:59-71 `Command` | Word-of-command vocabulary is Rust; close order already escapes via `Content::Code(u8)` + `Words` struct | any drill vocabulary ("shields up", "prepare to receive cavalry") | `CommandId` from the pack mapped to a drill-action registry; `Code(u8)` stays for instruments | M | yes |
| V12 | core/events.rs:10-18 | `Shot` has no weapon type; `Hit` has no mechanism or weapon; `Grenade`/`Smoke` events are item-specific; there is no `Strike` event (musket.rs:182 logs a `Hit`) | validation by casualty agent (Towton blade vs blunt, modern frag vs GSW); replay drawing of non-firearms | `Event::Used{who, item, mode, ...}`; `Hit{mechanism, item}`. Replay v4 | S | log format changes; sim yes |
| V13 | core/ports.rs:16,28,35,37,72,164-165; senses integrate.rs:446-450 | `Percept`, `Stimulus`, `FireCue` carry `WeaponClass` and `supersonic: bool` as the threat stimulus | arrows, sling stones, roundshot, a cavalry charge closing, drones overhead (sound of rotors) | `ThreatCue::{Crack, Pass, Strike, Closing{mass, speed}, Overhead}` (docs/06 step 7); `class` → `Option<WeaponTypeId>` plus recognition level | M | yes |
| V14 | core/ports.rs:211-222 | `BallisticsModel::grenade/land/burst/shell`: grenade-named port | thrown javelins and stones, mortar/indirect fire with time of flight, drone-dropped munitions | `throw(item, at)`, `area_burst(munition, at)`; port methods by Mode | M | yes |

### 1.3 Era facts hidden as physics constants

`rb_effects::params` and `rb_senses::params` are `const Param`. Docs/06 §3.1 promises "a pack may override any Param by name". That is **not built**: `{ param = "X" }` only reads a constant, it cannot set one.

| # | Where | What | Blocks | Fix | Eff | BI |
|---|---|---|---|---|---|---|
| P1 | effects/params.rs:79 `COMBAT_UNAIMED` (T, fitted to 1944 ORO bands); 53-58 suppression and stress Params (T) | Tuned to 1944 and applied unchanged to Maida and the raid | calibrating any other era without retuning 1944 | `ModelParams` struct instance per run (defaults = today's consts), pack `[params]` overrides recorded in the hash; models take `&ModelParams` (or `Models::with(params)`) | M-L (≈400 Params) | yes |
| P2 | effects/params.rs:20-22 | `MAX_RANGE` 1500 m, `SPENT_SPEED` 90 m/s ("rifle bullet"), `NEAR_MISS_RADIUS` 10 m | arrows (50-60 m/s: "spent" at release), plunging fire, modern 2 km+ MG/sniper | Fields of the projectile mode | S | yes |
| P3 | effects/params.rs:83-85; data.rs `battle_zero_m` | Battle-sight logic | bows, muskets (no sights), modern optics (holo, LPVO, thermal) | `Sight` component on the weapon mode: `None / Battle{zero} / Optic{mag, reticle}` | S-M | yes |
| P4 | effects/params.rs:137; core/terrain.rs:8,15-23 | `Material` closed enum, stop thickness scaled from one 3.5 kJ ball | arrows vs mail or shields, roundshot vs earthworks, AP vs concrete, a castle wall in a siege | Materials table in the pack; a penetration law per projectile family (energy/area or Thor-like) | M | yes |
| P5 | effects/params.rs:142-163 | `GRENADE_*`, `FRAG_*` are one Mk II grenade (1916 Mills uses them too, docs/06) | every throwable after 1944, and the 1916 one | Move into `ThrowableType`/`FragSpec` (already exists for munitions) | S | yes |
| P6 | effects/body.rs:118-121; params.rs:167-168,188 | Blade, Blunt (and future Point, Burn) fall through to the fragment AIS table; `TREAT_LIMB` "no tourniquet in 1944"; bayonet uses an energy_j and a `p_wound` shortcut | medieval/ancient wounding (Towton, Visby), modern TCCC (tourniquets, plates) | `medical.toml`: AIS tables by mechanism, treatment ceilings by era (docs/06 step 10) | M | yes |
| P7 | core/person.rs:14-16; terrain.rs:54-59; scenario.rs:88-91 | Stature 1.75/1.6 m, body mass 70±7, kit 15 kg, `smoke_grenades: if leader {1}`, `first_aid_dressings: 1` | anthropometry per population; load per era (legionary ~30 kg, modern 40+ kg) | `anthropometry.toml`, issue tables per army | S-M | yes |
| P8 | senses/params.rs:8 (1200 m visual limit), Light model world.rs (ambient + flares) | No sensor devices | NVG, thermal, binoculars or telescopes, drone camera feeds (modern), the Napoleonic telescope | `Sensor` items (gain on light, spectral band, FOV) applied in perception; `Percept` gains a modality | M-L | yes |
| P9 | sim/stats.rs:9-13 `RANGE_BIN_M` = 50 yd (ORO-T-160) | Bin width tied to one source | other eras' range tables | Bins from validation.toml | S | yes |

### 1.4 Doctrine

| # | Where | What | Fix | Eff | BI |
|---|---|---|---|---|---|
| D1 | doctrine lib.rs:216-219 | `controller_for`: the **whole army** is close order or 1944 open order, via `doc.close_order.is_some()`. Napoleonic light infantry (95th skirmishers) or 1916 linear waves cannot mix inside one army | Controller family chosen per unit (`unit.drill = "close_order" \| "open_order"`, a registry of controller constructors); the doctrine supplies params for each family | M | yes |
| D2 | doctrine lib.rs:222 | `explaining_controller_for` ignores `close_order` and always builds `Soldier`, so the explain path disagrees with the run path for Napoleonic packs | Route through the same registry | S | yes |
| D3 | doctrine lib.rs:255 | Layer chosen by `Echelon::Platoon\|Company` | Depth from V3 | S (after V3) | yes |
| D4 | doctrine individual.rs:23-27,107,1620-1697,1698-1891 | Rushes, 3.5 m spacing, go-to-ground reflex, each man his own fire controller: hard paths (docs/06 D11, D16, D26, D27). Close order solved this by a **parallel controller**, not by policies | Step 11 policies (`CoverPolicy`, `FireControl`, `AdvanceScheme`) inside one controller, so a pack can combine them (e.g. a 1916 wave = in-step advance + individual fire + seek cover) | L | yes |
| D5 | DoctrineParams fields (lib.rs:51-100) | `scout_team` ("US Able"), `gunner_slot` by Billet, grenade throw ranges, `incoming_*` grenade reaction; a melee or missile army must fill grenade fields | Split into optional sub-tables per capability (`[doctrine.x.grenade]`, `[doctrine.x.mg]`, `[doctrine.x.close_order]`), each `Option` | S-M | yes |
| D6 | drills.rs:126,132,143,154,165 | `if side == US { "us_platoon" } else { "german_platoon" }`; formation by side | Drill takes `(army, org table, formations)` from args | S | yes |

### 1.5 Scenarios built in Rust

| # | Where | What | Fix | Eff | BI |
|---|---|---|---|---|---|
| C1 | scenario.rs:232-245 (`Scenario` with `fn` pointers; the doc comment says "all as data (P5)") and registry 247-273 | 12 scenarios plus ~17 exercises and drills, each a Rust builder: terrain arithmetic, rosters, posture fixes, hedge gaps, orders | Scenario files `data/scenarios/<name>.toml`: pack(s), sides and relations, terrain = named generator + params + feature lists (walls, excavations, obstacles), forces (org table or inline roster, position, facing, posture), orders and timetable, fires, light, outcome spec, time limit. Builders in Rust remain only as terrain generators and as escape hatches (`build = "rust:brecourt"`) | L total, S-M per scenario | yes if forces are built in today's order (the RNG draws in `Builder::person` are sequential) |
| C2 | vignettes.rs:203-240; scenario.rs:433-442; raid1916.rs:146-155; exercises.rs:122-235 | Inline rosters `(Billet, "M1 rifle", 150)`, with `us_no_bar` applied to M1919s in Brécourt (vignettes.rs:209: the flag means "no MG" here) | Rosters as `[unit.*]` tables (the format exists) | S each | yes |
| C3 | raid1916.rs:116,134 | `side == US` used for "British"; `(brit, ger) = (US, GER)` | Disappears with S1 | S | yes |
| C4 | scenario.rs `Kind {Attack, Meeting, Exercise, Raid}`; "a new pack still has to bring a new Kind in Rust" (docs/06 §3.9) | Siege, ambush, convoy, patrol, evacuation | Outcome predicates (S8) replace `Kind` | M | yes |

### 1.6 Validation, replay, viewer

| # | Where | What | Fix | Eff | BI |
|---|---|---|---|---|---|
| R1 | harness validate.rs:11-24 | Metric names are fixed lists; `attacker_*`/`defender_*` assume two sides; `sa_hits` slices `hits[s][..6]` by class order | Metrics take side selectors (`side = "attacker" \| "<army>"`); class-free hit counting by mechanism | S-M | yes |
| R2 | render/SCHEMA.md:46; render/index.html:401 `guessClass`, 543 `wkind`, 1548 `k = p.side*4 + kind`, 1606-1607 | `wclass` enumerated as the 1944 seven; the weapon look is keyed on class plus regex on names (`/42\|34/`) | Replay `persons[i].weapon` carries tags and a `look` from the pack (`[weapon.look] kind = "long" \| "bow" \| "pike" \| "lmg"`, length) | S-M | n/a |
| R3 | render/index.html:201-206, 1973 (`m.side ? 33 : 31`), 2015 (`[0, 1].map`); viewer/index.html:41-145 | HUD shows 2 sides; SIDES fallback "US"/"German"; the legacy viewer is 1944-only | Iterate `meta.sides`; colours and uniforms from the pack (`[army.x] colour`, uniform keys) carried in replay meta; retire or label viewer/index.html as legacy | S | n/a |
| R4 | render/index.html:198, 2351-2363 | Scenario→biome and scenario titles hard-coded in the client | Put `title`, `group`, `biome` in replay meta from the scenario file | S | n/a |

## 2. Design questions

**One pack per process: wrong past the short term.** The restriction exists for two reasons. First, `Billet::traits()` reads a static (`ROLE_TRAITS`, org.rs:47). Second, `pack::current()` is a `OnceLock` that builders and `default_controllers` reach without an argument. Costs:
- the harness forks children and merges gallery output;
- tests per pack need separate processes;
- no scenario can field armies from two packs (a 1944 US unit with a British unit from a separate pack; a "base" pack with era overlays, docs/06 §3.1 inheritance);
- "what-if" cross-era fights are impossible;
- an embedder (game server) can run only one era per process.

Fix (M, bit-identical):
1. Make `Era` a value (`Arc<Era>`).
2. Have `Scenario` build with `&Era`.
3. Put the role table into `World` (`w.roles`), and the traits into `BilletView` for controllers.
4. Have `default_controllers(w, &era)` read the doctrine from `unit.army`.
5. Namespace ids when merging packs (`pack:item`).

The child-process machinery can then be deleted. Keep "pack hash in the run header" as a list of hashes.

**Scenarios should be data files**, with Rust kept for terrain generators and special-case builders. Today a new era costs a Rust module (maida.rs, raid1916.rs) plus a `Kind`. Docs/06 §3.9 admits it. A scenario file also makes the canonical run tuple `(build, pack hashes, scenario hash, seed, acts)` real; today the scenario is part of `build`. To stay bit-identical, the loader must create units and persons in the same order and keep jitter draws per member (`build_unit` already does). Migrate one scenario at a time and diff the logs.

**TOML-subset parser: not a liability now.**
- It is 381 lines with 8 tests.
- Numbers are parsed exactly (`str::parse`), which the bit-identity guarantee depends on.
- It rejects duplicate keys, and every loader whitelists keys (`read::only`).
- Missing: multi-line strings (long sources are inconvenient) and dates.

The real liability is the ~900 lines of hand-typed loaders in rb-data/rb-doctrine, which grow linearly with the schema; V6, V7 and V10 will roughly triple them. Two mitigations: a small declarative field table per struct (name, kind, required, default from `[defaults.*]`), and a dev-only differential test of the parser against the `toml` crate over `data/**` (a dev-dependency keeps the shipped build dependency-free). Do not switch to serde for the runtime.

**Other risks noticed**
- Napoleonic drummers are `Messenger` (messenger = true). The 1944 controllers and the kernel's runner claim (`billet_view`, `say`) treat them as runners if an open-order army ever has them.
- `Unit.close_order` (org.rs:148) is a per-unit flag that senses reads, while the controller choice is per army (D1). These two can disagree.
- `hedgerow_outcome`/`run_hedgerow` (sim/lib.rs:93-131) duplicate `outcome` with `OBJECTIVE`/`US`/`GER` and should be deleted.

## 3. Top 10, in order

1. **N sides and relations** (S1, S5, S6, S7, S9; R3). `Relations` matrix with Hostile, Allied and Neutral; `Vec` counters; army per unit, bound to sides by the scenario; per-side `Quality` and string variants (S2, S3, S4). Unblocks coalitions, civilians, and three-cornered fights, and removes the panic on side ≥2. M, bit-identical.
2. **`RoleId` from the pack, role table in World** (V1, V2, V3, D3). Drop the 16-variant `Billet` and depth-number echelons; fix close-order name matching. Unblocks every non-1944 organisation. M-L, BI.
3. **Era as a value, not a process global** (§2). Remove `ROLE_TRAITS`/`ERA` statics; multi-pack scenarios; delete child-process fan-out. M, BI. Do it together with #2, since both touch the same code.
4. **Generic weapon and item model** (V5, V6, V7, V8, V14). `WeaponType{modes}` with Projectile, Thrown, Strike and Area modes; pack-defined tags replace `WeaponClass` lookups (keep 7 tags = 7 classes for 1944); `Kit` as item lots; `Act::Use`. Unblocks medieval, ancient, artillery, drones. L, BI.
5. **Per-pack model parameter overrides** (P1, P2, P3, P5). A `ModelParams` instance with pack `[params]` overrides, hashed. Without it every era is calibrated against constants fitted to 1944. M-L, BI.
6. **Wounding and armour as data** (P6, P7, V7-worn). AIS tables by mechanism (Blade, Blunt, Point, Burn), armour coverage by region, treatment per era. Unblocks melee validation (Towton/Visby) and modern body armour. M, BI.
7. **Scenarios as data files plus an outcome-predicate registry** (C1, C2, C3, C4, S8, R4). Migrate the 1944 registry first, one scenario at a time, diffing logs. L overall, incremental, BI.
8. **Threat cues and per-weapon signatures** (V13; docs/06 steps 7-8; S2/S3 of the docs inventory). Suppression from arrows, roundshot, charging bodies and drones. M, BI.
9. **Channels as instruments and nets** (V10, V11). Drums, bugles and flags first, which Maida already needs; then wire and radio nets with a `Net` entity for 1916 and modern. M+M, BI.
10. **Doctrine policies per unit, not per army** (D1, D2, D4, D5). A controller-family registry chosen per unit; step 11 policies inside the open-order controller; optional per-capability doctrine sub-tables. Unblocks skirmishers next to line infantry, 1916 waves, and pike-and-shot. M-L, BI.

Each item can land behind defaults equal to today's 1944 values and be checked with the existing `rb batch --scenario all --runs 8` / `rb run --log` diff procedure. Only #1 (header fields), #4 and V12 (event and replay format) change any output text, and none of them change simulation results.
