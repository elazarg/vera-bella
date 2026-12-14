# 06. Eras: what is tied to 1944, three stress tests, era packs, migration

Migration design, 2026-12-08. Extends docs/01 (P5, §8, §9.4, §14, §19.1), docs/02,
docs/04 §6. The inventory below records the starting point. The built-in packs now
cover [1944](03-sources-and-vignettes.md), [1916](#the-1916-pack-and-the-raid-as-built-2026-12-08),
[Napoleonic](07-napoleonic.md), and [1973](24-golan-1973.md). The ancient and medieval
examples remain design stress tests.

The project is not a WWII simulator. 1944 US and German infantry is the first calibration set because the data is plentiful (docs/01 §19.1). P5 says "era is data". This document checks how far the code honours P5 today, tests the framework against three other battlefields, proposes the data-pack architecture, and plans a migration in small steps that keep every current result byte-identical.

Summary:
- **Inventory (§1).** 109 items across the seven crates, a mixed item counted under its first class:
  - (a) already data: 6;
  - (b) data embedded in code, to move to era files: 54;
  - (c) era-specific mechanisms that need a generic abstraction: 25;
  - (d) generic, fine as is: 24.

  The worst offenders are the closed enums that name 1944 things: `Doctrine::{Us1944, German1944}`, `Billet` (16 US/German roles), `WeaponClass` (seven firearm classes used as lookup keys in doctrine, senses and stats), `Channel` (voice, whistle, hand signal, runner), `Formation`. Next come the organisation tables built in Rust (`scenario::us_platoon`, `german_platoon`), the validation bands written into `rb validate`, and the smoke grenade type chosen by side index in the kernel.
- **Stress tests (§2).**
  - A 1916 trench raid is the nearest neighbour. It needs artillery (an area-fire port), wire, the field telephone, and bombs as a weapon in their own right.
  - A Napoleonic line action breaks the deepest assumptions in the controllers: men fight dispersed, take cover when fired on, and each chooses his own target and moment to fire. Close order, volleys on command, standing under fire, black-powder smoke, cavalry and drums all need generic mechanisms. The smoke model already in effects carries over almost unchanged.
  - An ancient or medieval melee needs a strike mechanism, armour, shields, a fatigue budget for hand-to-hand fighting, and threat cues that are not bullets. Its bands come from osteology (Towton, Visby) and casualty compilations (Krentz), not from range trials.
- **Architecture (§3).**
  - Era packs: TOML files under `data/eras/<pack>/`, every value a `Param` with unit, grade and source, loaded and hashed before the scenario starts. The kernel gets typed structs and still does no I/O (P7).
  - A generic weapon model with projectile, thrown, melee and area modes.
  - Suppression from any audible or visible threat, not only a supersonic crack.
  - Formations and drill parameters as data.
  - Doctrine controllers stay in Rust and read a `DoctrineParams` struct from the pack (as the external review advised).
  - Validation bands per pack.
- **Migration (§4).** Twelve steps. Steps 0–6 are done, each with identical output before and after (`rb batch --scenario all --runs 8`, and `rb run --log` on every scenario, seeds 1–3, 600 s; from step 4 also `rb validate --runs 4`) and all tests passing:
  - step 0: per-weapon stoppage rate and cartridge mass moved from a name `match` and two `0.025` literals into `WeaponType` fields;
  - step 1: hand and smoke grenades are catalogue entries (`ThrowableType`); the kernel no longer picks the smoke by side index;
  - step 2: `DoctrineParams` replaces `enum Doctrine` and every `match self.era`; the 1944 values are in `sim/src/era1944/doctrine.rs`;
  - step 3: billets carry capability tags (`BilletTraits`); doctrine, kernel and effects ask the tags, not the 1944 role names;
  - step 4: the `rb-data` crate (hand-written TOML subset, pack hashing, embedded built-in packs); the weapon and throwable catalogue, both doctrines and the signal plans are in `data/eras/1944/`; the run header and replay meta carry the pack id and hash;
  - step 5: role traits, armies (doctrine and grenade issue per side), and the US and German platoon tables are pack data; scenarios build platoons by table name (`build_unit`);
  - step 6: `rb validate` reads its bands from `data/eras/1944/validation.toml`; the metrics are a registry in the harness.

---

## 1. Inventory

Classes:
- **(a)** already data: a `Param` or catalogue entry the code reads, not a literal in the code;
- **(b)** data embedded in code: a literal, a `match` arm or a Rust table that should move to an era file;
- **(c)** an era-specific mechanism that needs a generic abstraction: a closed enum, a port method or a control flow that assumes firearms-era infantry;
- **(d)** generic, fine as it is.

Line numbers are those of 2026-12-08, after step 0 (before steps 1–3).

### 1.1 core

| # | Where | What | Class | Note |
|---|---|---|---|---|
| C1 | core/src/data.rs:34 | `WeaponClass { Rifle, Carbine, Smg, Lmg, Gpmg, Pistol, Grenade }` | c | A firearm taxonomy used as the key of doctrine, senses and stats lookups (see D3–D6, S2, S3, S8, M14). Has no bow, musket, pike, sword or gun. |
| C2 | core/src/data.rs:37–72 | `WeaponType` fields: bullet mass, muzzle velocity, `bc_g1`, cyclic rate, battle zero, tracer ratio, bipod | a / c | The values are `Param`s (a), but the schema is that of a cartridge firearm (c). G1 drag does not fit round balls or arrows; there are no melee fields. |
| C3 | core/src/data.rs:70–72 | `stoppage_per_round`, `cartridge_kg` | a | Moved here in step 0 (§4). |
| C4 | core/src/body.rs:13 | `Mechanism { Bullet, Fragment, Blunt, Blade }` | d | A good generic set (add `Point`, `Burn`). The effects crate ignores Blunt and Blade (E11). |
| C5 | core/src/body.rs:5 | `Region`, nine regions | d | Fine. Armour needs per-region coverage, which is missing (E-gap). |
| C6 | core/src/body.rs:68 | 5000 ml blood volume default | b | Anthropometry. Per population, it belongs with stature and mass. |
| C7 | core/src/person.rs:11–19 | Posture eye, top and frontal-area values (1.6/1.75 m standing) | b | Generic mechanism. The values are 20th-century stature: a 19th-century conscript averaged ~1.65–1.68 m. Anthropometry goes to the pack. |
| C8 | core/src/person.rs:22 | `Pace { Crawl, Walk, Quick, Rush }` | d | Physical gaits. Drill cadences (ordinary, quick, charge step) are a doctrine overlay (§3.4). |
| C9 | core/src/person.rs:39–51 | `Skills.hold_mrad` is the only weapon skill | c | Aiming a firearm. Archery, throwing and weapon handling in melee need a skill per weapon family. |
| C10 | core/src/person.rs:63–71 | `Kit { weapon: Option<WeaponState>, grenades, smoke_grenades, first_aid_dressings }` | c | One weapon and hard-coded item counters. Docs/01 §5 promises item lots. A legionary carries pila, a gladius and a scutum; a 1916 bomber carries 10 Mills bombs and a rifle. |
| C11 | core/src/person.rs:84–92 | `Busy { Reloading, ClearingStoppage, Throwing, … }` | d | Generic enough. A musket's reload cycle, ~15–20 s, is a `Reloading` with a duration from the weapon's data. |
| C12 | core/src/org.rs:6–11 | `Billet`: 16 variants (AutoRifleman, MgGunner, MgAmmo, Grenadier, …) | c | **Worst offender.** Roles are army- and period-specific. Needed instead: a role id from the pack, with capability tags (leader at an echelon, crew of a weapon, messenger, medic, musician, standard-bearer, file closer). |
| C13 | core/src/org.rs:13–23 | `is_leader`, `crew_served`, `rank` by billet | b | A table per role. |
| C14 | core/src/org.rs:27 | `Echelon { Team, Squad, Platoon, Company }` | c | Needed instead: a depth number with names from the pack (file, rank, contubernium, century, cohort, company, battalion). |
| C15 | core/src/org.rs:30 | `Formation { Column, File, Wedge, Line, Skirmish }` | c | Formations as data (§3.4): close-order line in 2–3 ranks, square, column of divisions, phalanx 8–16 deep, shield wall. |
| C16 | core/src/c2.rs:7–24 | `Task` verbs | d | Generic tactical tasks. Charge, form square and volley are drill steps, not tasks. |
| C17 | core/src/c2.rs:59–94 | `Command` vocabulary (GetDown, OpenFire, `Grenade{at}`, …) | c | The set of short commands is the doctrine's word-of-command list. It should be pack data, mapped to drill actions: "make ready / present / fire", "prepare to receive cavalry", "shields up". |
| C18 | core/src/c2.rs:128–131 | `words()`: 15 words per order (FM 7-10) | b | |
| C19 | core/src/c2.rs:134–142 | `Channel { Voice, Whistle, HandSignal, Runner }` | c | A closed set. Needed instead: instruments (whistle, drum, bugle, horn, trumpet), visual signals (hands, flag, standard, flare), wire, radio, each with parameters (§3.6). |
| C20 | core/src/c2.rs:174–180 | `SignalPlan { whistle }` | c | One instrument only. Drum and bugle code sets and standards are absent. |
| C21 | core/src/control.rs:106–129 | `Act::Fire{rounds}`, `ThrowGrenade`, `ThrowSmoke`, `ClearStoppage` | c | Needed instead: a generic `Use { item, mode, at }` that covers firing, loosing an arrow, throwing a javelin or bomb, and striking in melee. Keep `Fire` as sugar. |
| C22 | core/src/ports.rs:37, :160 | `NearMiss { supersonic }` as the suppression stimulus | c | Bullet-crack physics is the only fire threat a man feels besides blasts and hits. See S4 and §3.3. |
| C23 | core/src/ports.rs:28 | `SawFire` (tracer or strikes) | d | Generic "seen projectile or impact". Arrows and bounding roundshot are seen in flight and fit here. |
| C24 | core/src/ports.rs:71 | `Activity` | d | Add Striking and Loading later. |
| C25 | core/src/ports.rs:204–215 | `BallisticsModel::grenade / land / burst` | c | Grenade-specific port methods. Generalise to a thrown item with an optional area payload. |
| C26 | core/src/terrain.rs:8–24 | `Material::stop_thickness_m` for a 3.5 kJ rifle ball | b / c | The table goes to data (b). Penetration scaled from one reference bullet by energy (c) does not hold for arrows against mail or for roundshot against earthworks. Needed instead: a penetration law per projectile family. |
| C27 | core/src/terrain.rs:62–113 | `ExcavationKind { Foxhole, Trench, MgPit, GunPit }`, dimensions from FM 5-15 | b | The pit and trench geometry is generic (d). Names and dimensions are pack data: a 1916 fire trench is ~2 m deep with a fire step, traverses and duckboards. |
| C28 | core/src/terrain.rs:54–59 | `STAND_TOP_M`, `FIRE_SHOW_M`, `PARAPET_WIDTH_M` | b | Anthropometry and rifle-proof parapet width. |
| C29 | core/src/world.rs:57 | `SmokeKind { Hc, Wp, Nb39 }` | b | Smoke sources as data: black-powder discharge, burning buildings, dust. |
| C30 | core/src/events.rs | Event log records | d | |

### 1.2 effects

| # | Where | What | Class | Note |
|---|---|---|---|---|
| E1 | effects/src/params.rs:12–19 | Gravity, air density, speed of sound, integration step | d | Physics. |
| E2 | effects/src/params.rs:20–22 | `MAX_RANGE` 1500 m, `SPENT_SPEED` 90 m/s ("rifle bullet"), `NEAR_MISS_RADIUS` 10 m | b | Per projectile family. An arrow at 50 m/s is not spent. |
| E3 | effects/src/params.rs:34–58, 81–106 | Aim-hold factors, settling, swing, visuomotor delay | d | Human motor control (B/D). Valid for any aimed missile weapon. |
| E4 | effects/src/params.rs:83–85 | `BATTLE_SIGHT_*` | c | Firearm sights. Bows and muskets have no zero, only a point of aim. |
| E5 | effects/src/params.rs:79 | `COMBAT_UNAIMED` 0.30 (T, fitted to 1944 bands) | b | The mechanism is generic. Rowland's degradation work also spans 18th–19th-century musketry, so the value is to be re-tested per era, not assumed. |
| E6 | effects/src/params.rs:110–114 | Burst random walk and climb | d | Automatic-fire physics. |
| E7 | effects/src/params.rs:118 | `STOP_REF_ENERGY` 3500 J | b | Tied to C26. |
| E8 | effects/src/params.rs:123–138 | Grenade throw, fragment count, fragment velocity, `FRAG_RADIUS` | b | Data of one grenade (Mk II type). Should be a throwable item entry: Mk II, M24, Mills No. 5, a 1916 jam-tin bomb. |
| E9 | effects/src/params.rs:142–148 | `BULLET_E_REF`, `FRAG_E_REF`, clotting | b | |
| E10 | effects/src/params.rs:162–168 | `TREAT_*` ("no routine tourniquet in 1944") | b | Medical practice is era data. |
| E11 | effects/src/body.rs:38–89, :117–121 | `AIS_BULLET`, `AIS_FRAG`, `BLEED`, `INCAP` tables; `_ =>` sends Blade and Blunt to the fragment table | b / c | The tables go to data (b). The mechanism dispatch has no blade or blunt model (c): a sword cut to an arm is not a 150 J fragment. |
| E12 | effects/src/body.rs:254 | `Billet::Medic` treats faster | b | Via a capability tag. |
| E13 | effects/src/ballistics.rs:40–64 | G1 drag function, `Proj::of` from `bc_g1` | c | Bullet drag only. A round ball needs sphere drag (Cd ≈ 0.47 subsonic, ~0.9–1.0 transonic); arrows need their own. Needed: a drag model per projectile. |
| E14 | effects/src/ballistics.rs:561 | `mechanism: Mechanism::Bullet` hard-coded | c | Should come from the projectile type. |
| E15 | effects/src/ballistics.rs:585 | `supersonic = speed > SOUND_SPEED` | d | Physics. The problem is how senses weights it (S4). |
| E16 | effects/src/ballistics.rs:592–658 | `detonate`: radial fragments | d | A generic area-burst model. Parameters per munition (b, E8). |
| E17 | effects/src/ballistics.rs:733 | `battle_zero_m` | c | See E4. |
| E18 | effects/src/smoke.rs | Gaussian puff, Beer–Lambert | d | Fits black-powder smoke directly (§2.2). |

### 1.3 senses

| # | Where | What | Class | Note |
|---|---|---|---|---|
| S1 | senses/src/params.rs (≈190 `Param`s) | Detection, hearing, belief, nerve, situation weights | a / d | Registered with grade and source. Mostly human perception (d). |
| S2 | senses/src/params.rs:56–58; lib.rs:384–388 | `SIGNATURE_RIFLE/MG/PISTOL` chosen by `WeaponClass` | b | Firing signature per weapon type. A musket volley is a large flash and smoke cloud; a bow has almost no signature. |
| S3 | senses/src/params.rs:81–84; lib.rs:295–305 | Recognising an MG by sight at 150–350 m | b | Recognition range per weapon type: a pike is recognisable at 500 m. |
| S4 | senses/src/params.rs:130, :208; integrate.rs:412–417; lib.rs:1050–1063 | `near_miss_weight(miss, supersonic)`, `NM_SUBSONIC` 0.5, `CRACK_BEARING_SD` | c | **Suppression means bullets.** Arrows, sling stones, a subsonic musket ball past mid-range, roundshot bounding through a column and a cavalry charge closing in are threats felt through other cues. Generalisation in §3.3. |
| S5 | senses/src/params.rs:117–122 | `DIN_*` battle din | d | Acoustic, generic. Values per era (black powder is loud, a melee is noisy but quieter). |
| S6 | senses/src/params.rs:152–157 | Recognising a weapon class by sound | d | The mechanism is generic; the set of classes comes from the pack. |
| S7 | senses/src/params.rs:318–326 | `CUE_FIRE_MG_M`, `CUE_TRACER_M`, `CUE_STRIKES_M` | b | Per weapon type. |
| S8 | senses/src/params.rs:434–435; situation.rs:247; integrate.rs:269 | "Our MG silent for 20 s" cue, keyed on the Lmg and Gpmg classes | c | Needed instead: "our key weapon is silent", with the key weapon tagged by the doctrine: the battery in 1809, the archers in 1415. |
| S9 | senses/src/integrate.rs:419–470 | Nerve: inline `1.15 - 0.3·tr`, the resilience formula, 60 s, `0.1·lead`, `0.05·lead` | b | Unregistered constants in a generic mechanism. Register them (grade T). |
| S10 | senses/src/integrate.rs:428–440 | Suppression inputs: near miss, blast, hit; stress from close-assault evidence | c | No input for an enemy closing in formed bodies (cavalry, a bayonet charge, a shield wall advancing), for the comfort of touching shoulders in close order, or for music. §3.3. |
| S11 | senses/src/lib.rs:587, :598 | "bipod" and "automatic" derived from class | b | Weapon flags. |
| S12 | senses/src/params.rs:8, :342 | 1200 m visual limit, `LIGHT_DAY` | d | |

### 1.4 comms

| # | Where | What | Class | Note |
|---|---|---|---|---|
| K1 | comms/src/lib.rs:78–151 | Voice, whistle and hand-signal parameters | a / b | Voice is human (d). Whistle and hand signals are instruments (b): drum, bugle and flag take the same rows. |
| K2 | comms/src/lib.rs:183–207, 345, 368, 400–404, 443–446 | `match` on the four `Channel` variants | c | See C19. |
| K3 | sim/src/era1944.rs:55–60 | `us_signals`, `german_signals` (whistle codes) | b | Signal plans go to the pack. |

### 1.5 doctrine

| # | Where | What | Class | Note |
|---|---|---|---|---|
| D1 | doctrine/src/lib.rs:42–49 | `enum Doctrine { Us1944, German1944 }` | c | **Worst offender.** A closed list of armies. Should be a doctrine id indexing a `DoctrineParams` struct from the pack (§3.5, step 2). |
| D2 | doctrine/src/lib.rs:65–73 | `team_of`: billet to team | b | Organisation table. |
| D3 | doctrine/src/lib.rs:77–88 | `open_range_m(doctrine, class)` | b | |
| D4 | doctrine/src/lib.rs:91–101 | `max_range_m(class)` | b | Weapon data (range of use). |
| D5 | doctrine/src/lib.rs:106–118 | `fire_interval_s(doctrine, class)` | b | |
| D6 | doctrine/src/lib.rs:121–129 | `burst(class)` lengths | b | |
| D7 | doctrine/src/lib.rs:132–138 | Support standoff, squad frontage, base displacement, scouts lead | b | |
| D8 | doctrine/src/squad.rs:430 | Range at which a squad reacts: US 300 m, German 400 m | b | Inline `match self.era`. |
| D9 | doctrine/src/platoon.rs:716–722 | Platoon leader's place: 10 m behind the squads (US) or 10 m ahead of the front (German) | b | Inline `match self.era`. |
| D10 | doctrine/src/individual.rs:1232–1235 | Gunner's slot on the line by doctrine and billet | b | Inline `match`. |
| D11 | doctrine/src/individual.rs:23–27 | `BOUND_S` 4, `BOUND_M` 18, `ASSAULT_POSITION_M` 40 | b / c | Drill parameters (b). Fire and movement by rushes is a mechanism of dispersed firearm infantry (c): close-order troops advance in step. |
| D12 | doctrine/src/individual.rs:34–59 | Entry grenades, throw ranges 17/32 m, least throw distances | b | Duplicates effects `GRENADE_MAX_RANGE` and the kernel limits (M8). |
| D13 | doctrine/src/individual.rs:65–74 | Close assault, withdrawal along a trench | b | Generic fieldwork behaviour with FM 21-100 values. |
| D14 | doctrine/src/individual.rs:81–83 | Margins against firing past a friend | d | |
| D15 | doctrine/src/individual.rs:101–102 | `GRENADE_FUSE_S` 5.0, `GRENADE_DANGER_M` 15 | b | Duplicates kernel 1.5 + 3.5 s (M9) and `FRAG_RADIUS` (E8). Should be read from the man's own grenade type. |
| D16 | doctrine/src/individual.rs:107 | `MIN_SPACING_M` 3.5 | b / c | Open-order spacing (b). Controllers that keep men apart everywhere (c) conflict with close order at ~0.6 m per file. |
| D17 | doctrine/src/individual.rs:112–118 | MG traverse (FM 23-45) | b | |
| D18 | doctrine/src/individual.rs:120–126 | `gunner_billet`: assistant and ammunition bearer to gunner | b | Crew table. |
| D19 | doctrine/src/individual.rs:596, 1819, 2073, 2182–2200 | Behaviour switched on `WeaponClass` (crew detection, aim time by class and range, MG self-defence) | b / c | |
| D20 | doctrine/src/individual.rs:2680–2693 | `signal_latency`, `interval_kept`, `interp3` (docs/04 §6.4) | b | Training tables. |
| D21 | doctrine/src/squad.rs:18–40 | Squad timing constants (smoke, lag wait, deploy, rally, assemble) | b | |
| D22 | doctrine/src/platoon.rs:18, 439–440 | Stage timeout; MG and BAR priorities | b | |
| D23 | doctrine/src/squad.rs:381 | Billet list (scouts, assistants) | b | |
| D24 | doctrine/src/clearing.rs | Trench-clearing drill (FM 21-100) | d | A generic drill family for fieldworks. Constants (b). |
| D25 | doctrine/src/ground.rs | Terrain analysis | d | |
| D26 | doctrine/src/individual.rs:1620–1697 (`reflex`) | Under fire a man goes prone and seeks cover | c | Correct for 1916 and 1944. Wrong for a Napoleonic line, where the ranks stood (or knelt or lay only on order). A doctrine cover policy is needed (§3.5). |
| D27 | doctrine/src/individual.rs:1698–1891 (`weapon`) | Each man picks his own target and moment to fire | c | Wrong for volley fire, where the officer gives the word and the rank fires together. A fire-control mode is needed (§3.5). |
| D28 | doctrine/src/lib.rs:221–241 | `kind()` names per billet | b | Trivial. |

### 1.6 sim and harness

| # | Where | What | Class | Note |
|---|---|---|---|---|
| M1 | sim/src/era1944.rs | Weapon catalogue, signal plans | a | `Param`s, but in Rust. Moves to a pack file in step 4. |
| M2 | sim/src/lib.rs:33 | Doctrine chosen by side: US → `Us1944`, otherwise `German1944` | b | Should be named per side or unit in the scenario. |
| M3 | sim/src/scenario.rs:15–16, 28–30, 95 | `US`, `GER` side constants; side names "US" and "German"; `Quality` presets | b | |
| M4 | sim/src/scenario.rs:111–163 | `us_platoon`, `german_platoon`: TO&E built in Rust | b | **Worst offender** with C12. Organisation tables go to the pack (step 5). |
| M5 | sim/src/scenario.rs:82 | Load: 15 kg equipment, 0.6 kg per grenade | b | |
| M6 | sim/src/scenario.rs:99–109 | `formation_offset` geometry | c | Only five shapes with fixed proportions (wedge at 0.7). Geometry generators stay in Rust; parameters come from the pack (§3.4). |
| M7 | sim/src/kernel.rs:202–208 | Speed by pace, crouch factor, Pandolf | d | Human locomotion. Armour and load enter through Pandolf and the load term (§2.3). |
| M8 | sim/src/kernel.rs:700, :733 | Throw limits 18/33 m (grenade) and 15/30 m (smoke) | b | Duplicates D12 and E8. |
| M9 | sim/src/kernel.rs:724–726 | Throw takes 1.5 s, fuse 3.5 s after it | b | Grenade type data. |
| M10 | sim/src/kernel.rs:735 | `SmokeKind::Nb39` if side index 1, else HC | b | **Side index encodes nationality.** Should be the type of the smoke item carried (step 1). |
| M11 | sim/src/kernel.rs:1136–1137 | Grenade burst 165 dB | b | Munition data. |
| M12 | sim/src/kernel.rs:852 | Arbitration: friend in the line of fire beyond 40 m | d | |
| M13 | sim/src/kernel.rs:867, :876 | Stoppage draw, cartridge mass off the load | a | Step 0. |
| M14 | sim/src/stats.rs:6–11 | `class_ix` over seven classes; 50-yard range bins (ORO-T-160) | c / b | Statistics are keyed by the closed class enum (c). The bins belong to the validation pack (b). |
| M15 | sim/src/vignettes.rs, drills.rs, exercises.rs | 1944 scenarios and test beds | d | Scenarios are specific to one time and place by nature. Their forces will come from the pack. |
| M16 | sim/src/fidelity.rs | Element tier | d | Not touched here. |
| H1 | harness/src/main.rs:302–391 | `rb validate` bands with sources, written in code | b | Go to `validation.toml` per pack, with a registry of metrics in Rust (§3.7). |
| H2 | harness/src/main.rs:316–363 | Thresholds in yards, ORO Ph table | b | |

### 1.7 Tally and reading

| Class | Count | Where it concentrates |
|---|---|---|
| (a) already data | 6 | `WeaponType` values, senses `Param` register, comms voice parameters, era1944 catalogue, step 0 fields |
| (b) embedded data | 54 | doctrine (22), sim, kernel and stats (8), core (8), effects (8), senses (5), harness (2), comms (1) |
| (c) generic abstraction needed | 25 | core enums, kit and ports (12), effects drag, sights and mechanism (4), doctrine control flow (3), senses suppression and key-weapon cue (3), sim formation geometry and stats keys (2), comms channel matches (1) |
| (d) generic | 24 | physics, human motor control and perception, smoke, terrain analysis, kernel locomotion and arbitration |

Mixed rows (for example C2 "a / c", D11 "b / c") are counted once, under their first class.

What this says:
- **Values are mostly in good shape.** The parameter registers in effects and senses already carry unit, grade and source. Moving them to files is mechanical.
- **The problem is structural.** Closed enums in core (`Billet`, `WeaponClass`, `Echelon`, `Formation`, `Channel`, `Command`) are matched all over doctrine, senses and stats. Each such `match` is a place where adding an era means editing code. P5 is violated less by numbers than by these enums.
- **Two behavioural assumptions run through the controllers:**
  - men fight dispersed and seek cover when fired on (D11, D16, D26);
  - each man is his own fire controller (D27).

  Both are true of 1916 and 1944 and false of most of history before 1870. They are mechanisms, so they stay in Rust, but as selectable policies.
- **Duplicates already disagree in spirit.** Grenade fuse, throw range and danger radius appear in three crates (D12, D15, E8, M8, M9). Moving them to one weapon entry fixes a latent bug class as well as P5.

---

## 2. Stress tests

Grades for sources follow docs/01 §14. Sources are listed from general knowledge of the literature and **were not checked against the texts in this audit**. Each will be marked "verified" only once read, as docs/03 does. The grade is the one the source would carry if it says what it is cited for.

### 2.1 A 1916 Western Front trench raid

**The case.** A company-strength night raid on a German front-line trench, the type the BEF and the CEF ran by the hundred in 1916. The Canadian raid on the Petite Douve salient (7th and 5th Battalions CEF, 16–17 Nov 1915) is a well-recorded early model.
- **Preparation:** rehearsal over a taped replica of the trench, wire cut by patrols or by artillery.
- **Approach:** across no man's land (100–300 m) at night.
- **Entry:** bombing parties enter, bombers work along the trench bay by bay with blocking parties on the flanks, and dugouts are bombed.
- **Fire support:** a box barrage (artillery fire on three sides of the raided sector) isolates it.
- **Return:** on a signal (rocket, whistle) within 10–20 min.
- **Weapons:** rifles and bayonets, Mills bombs, revolvers, clubs and knobkerries, Lewis guns covering. Communication in the trench is by voice. The rear is linked by field telephone, which shelling cuts, and by runners.

**What carries over.** Most of the 1944 machinery:
- trenches and traverses (core excavations);
- trench clearing by bays (`doctrine/clearing.rs`);
- grenade bursts (effects `detonate`);
- whistles and runners;
- close assault and surrender decisions;
- darkness, which senses already treats as a lighting factor.

This is the nearest neighbour, and the first test of whether "era is data" holds for a pack that changes only data.

**What is missing or breaks.**

| Layer | Need | Breaks today |
|---|---|---|
| Kernel and ports | Indirect fire: a `FireMission` act by an off-map battery, rounds with time of flight, dispersion ellipse and fuse, resolved through `detonate` with shell fragment data. A box barrage is three standing lines of fire with a lift schedule | No area-fire port. `BallisticsModel` has only direct fire and hand grenades (C25). M4 in docs/01 §18 is the plan. Needed here earlier |
| Kernel | Wire: an obstacle feature that stops or slows movement and must be cut (a timed `Work` act per metre with cutters, grade B/D) or gapped by shellfire | Terrain has walls and excavations, no obstacles that block movement without blocking sight or fire |
| Kernel | Bombs as the main weapon: bombers carry 10+ (Kit counter is fine at first), bomb carriers resupply them, rate of throw limited by priming time | Kit counters work (C10). Fuse and throw time are hard-coded (M9, D15). The Mills No. 5's 7 s and later 4 s fuse need item data |
| Body | Clubs and bayonets: Blunt and Blade wounds | Blunt and Blade map to the fragment table (E11) |
| Senses | Darkness, flares (a light source with a decay time), a sentry's alert state | Light is a global constant (S12). Flares need a local light field. Alertness comes up in docs/03 V3 and V4 already |
| Comms | Field telephone (wire channel: lay, cut by blasts near the line, carry full voice) and rockets or flares as visual codes | Closed `Channel` (C19) |
| Doctrine | Raid drill (approach, enter, bomb along, block, return on signal) and bombing party roles (thrower, carrier, bayonet man, leader) as data over the existing clearing drill | Roles are 1944 `Billet`s (C12). Drill parameters are FM 21-100 constants (D12, D13) |
| Org | 1916 platoon (SS 143, Feb 1917: HQ plus bombing, Lewis gun, rifle-grenade and rifle sections) | TO&E in Rust (M4) |

**Data for calibration.**

| Quantity | Source | Grade |
|---|---|---|
| Mills bomb No. 5: mass ~0.77 kg, fuse 7 s (later 4 s), fragmenting cast-iron body | *Handbook of the No. 5 Grenade* and successors; Saunders, *Weapons of the Trench War 1914–1918* (1999) | A (manual) / C (secondary) |
| 18-pounder: shell mass, muzzle velocity, rate of fire, shrapnel and HE fills; 4.5-in howitzer | *Handbook of the 18-pr QF Gun* (1913 and later); Bidwell & Graham, *Fire-Power* (1982) | A / C |
| Barrage practice (box barrages, lift rates of 50–100 yd per few minutes, density per 100 yd) | SS 135 *Instructions for the Training of Divisions for Offensive Action* (Dec 1916); SS 143 (1917); Griffith, *Battle Tactics of the Western Front* (1994) | B (doctrine) / C |
| Platoon organisation 1917 | SS 143 | B (establishment) |
| Raid frequency, sizes and outcomes | Ashworth, *Trench Warfare 1914–1918: The Live and Let Live System* (1980), raid statistics; battalion war diaries (TNA WO 95, digitised; LAC for CEF units) | C |
| Petite Douve raid narrative, forces, losses | Nicholson, *Canadian Expeditionary Force 1914–1919* (official history, 1962); 7th Bn CEF war diary | C (official history, survivor-based) |
| Wounds by agent (shell, bullet, bomb, bayonet) | Mitchell & Smith, *History of the Great War: Medical Services, Casualties and Medical Statistics* (HMSO, 1931) | C. Bayonet wounds were well under 1% of wounds, a band that constrains melee lethality in this pack |
| Telephone line breaks by shellfire, laying rates | Priestley, *The Signal Service in the European War of 1914 to 1918 (France)* (1921) | C |
| Wire entanglement standards and cutting rates | *Manual of Field Engineering* (1911) and wartime SS pamphlets on wire | B (manual) / D (rates) |

**Validation bands this pack could carry:**
- raid duration;
- prisoners taken per raid;
- raider losses as a share of the force;
- the shares of the wound-agent table.

The vignette rung: the Petite Douve raid, with the historical result inside the distribution.

### 2.2 A Napoleonic line infantry action

**The case.** A battalion in line, two or three ranks, against a French column or line at 50–150 m.
- **Fire:** by volley on the officer's word (by platoon, by half-company, or by rank), then independent "file firing" as smoke thickens.
- **Shock:** a bayonet charge that usually ends before contact, one side giving way; cavalry threatening, infantry forming square.
- **Command:** drums and bugles for codes, officers' voices for orders, colours as the rallying point.
- **Battle:** Maida, 4 July 1806, is the classic well-documented line-against-column action at brigade scale. A battalion-level slice of it fits the entity tier, which already runs battalions (docs/05 §11).

**What carries over.**
- **Projectiles.** The point-mass flight model works for a round ball once it has a sphere drag law (E13). A .75 musket ball leaves at ~450 m/s (supersonic) and falls below the speed of sound within ~50–100 m, so the existing `supersonic` flag is right physically. What changes is the weighting (S4).
- **Smoke.** The Gaussian-puff smoke model (`effects/smoke.rs`) carries over almost unchanged. Black powder turns ~55% of its mass into solid products (potassium carbonate, sulphate, sulphide; grade A chemistry). A ~7–10 g musket charge puts a few grams of hygroscopic aerosol in the air per shot, and a battalion volley is several kilograms in a second, comparable to many smoke grenades at once. Only the mass extinction coefficient needs a value (grade D first). **Smoke obscuring a firefight should emerge from the existing obscurant port with a new smoke source.**
- **Combat degradation** (Rowland's work also covers this period), detection, hearing, voice, stress, rally by leaders, and rout contagion (docs/04 §3.2) are all generic.

**What is missing or breaks.**

| Layer | Need | Breaks today |
|---|---|---|
| Doctrine | **Close order.** Men dress on their neighbours at ~0.56 m per file (22 in, Dundas 1792), ranks ~1 pace apart, and move in step. The formation is the unit of movement; individuals keep their slot | `MIN_SPACING_M` 3.5 (D16) and the follow-and-interval code assume open order. Formation geometry is five shapes (M6, C15) |
| Doctrine | **Standing under fire.** Ranks stand (or kneel or lie only on order). Going to ground on one's own is a nerve failure, not a reflex | `reflex` puts a man prone under fire (D26) |
| Doctrine | **Volley fire control.** The officer's word ("make ready, present, fire") fires the rank together. Independent fire follows by doctrine or when control is lost | Each man chooses his moment (D27). `Command` has no "present" (C17) |
| Kernel | Musket loading cycle (~15–20 s for a trained man; ~3 rounds/min at best, grade B from drill manuals and trials); misfire rate (~15–25% in damp, grade C/D); fouling | Reload exists, with a time from data. Misfire maps onto `stoppage_per_round` (now data, step 0) |
| Kernel | **Cavalry.** A horse and rider as a person with a mount: speed by gait, mass, a lance or sabre strike, a charge that horses refuse against a formed square (horse behaviour as a nerve model, grade D) | No mounts. Docs/01 §5 lists the animal as "a simplified person" |
| Kernel | Artillery roundshot bouncing through ranks (flat fire, ricochet) and canister (an area cone) | No ricochet; no area cone |
| Senses | **Threats that are not bullets.** A charging column or cavalry closing in raises stress before any contact (Ardant du Picq; Muir) | Suppression and stress inputs are near misses, blasts, hits and close-assault evidence (S4, S10). The assault evidence exists, but only within 30 m of a seen enemy. A formed body closing in from 200 m at the double is not an input |
| Senses | Shoulder-to-shoulder comfort and the colours as anchors (rally to the standard) | Leader proximity exists (`LEADER_R_M`). A standard as a rally object does not |
| Comms | Drum and bugle codes (beats and calls), carried by musicians, louder than voice | Only the whistle (C19, C20) |
| Body | Musket ball wounds (low velocity, large mass, deforming lead: different AIS by region from a 3 kJ spitzer), bayonet, sabre | Only the bullet table and the fragment table (E11) |
| Org | Battalion of 8–10 companies, company of ~80–100 in 2–3 ranks, file closers, NCOs, drummers, colour party | Billets and echelons (C12, C14) |

**Data for calibration.**

| Quantity | Source | Grade |
|---|---|---|
| Musket ball mass, calibre, charge; muzzle velocity and dispersion of replica and original muskets | Krenn, Kalaus & Hall, "Material culture and military history: test-firing early modern small arms", *Material Culture Review* 42 (1995) (Graz Landeszeughaus originals); Roberts, Brown, Hammett & Kingston, "A detailed study of the effectiveness and capabilities of 18th century musketry on the battlefield", *Journal of Conflict Archaeology* 4 (2008) | A / B |
| Hit rates against a battalion-sized target cloth by range, and their gap to battle | Scharnhorst, *Über die Wirkung des Feuergewehrs* (1813), trials; summarised and compared with battle data in Hughes, *Firepower: Weapons Effectiveness on the Battlefield, 1630–1850* (1974) | B (trials) / C (battle comparison) |
| Drill: frontage per file, pace length and cadence (ordinary 75/min, quick 108/min), wheeling, square | *Rules and Regulations for the Formations, Field-Exercise, and Movements of His Majesty's Forces* (Dundas, 1792); French *Règlement du 1er août 1791* | B (drill standard, like FM 21-100 in docs/03 row 24) |
| Drum beats and bugle calls (code sets) | British *Bugle Horn Calls* for light infantry (c. 1798–1815); French ordonnance batteries | B (code sets) |
| Black-powder composition and solid-product fraction | Standard propellant chemistry (75/15/10 KNO₃/C/S) | A |
| Morale, charges, how rarely bayonets crossed | Muir, *Tactics and the Experience of Battle in the Age of Napoleon* (1998); Nosworthy, *With Musket, Cannon and Sword* (1996); Ardant du Picq, *Études sur le combat* (1880) | C / D |
| Wound agent and location (musket, artillery, sabre, bayonet) | Crumplin, *Men of Steel: Surgery in the Napoleonic Wars* (2007); Guthrie's and Larrey's case notes | C / D |
| Maida, 1806: forces, phases, losses | Oman, *Studies in the Napoleonic Wars* (1929); Hughes 1974; War Office returns | C |
| Horse gaits and speeds; load | Equine physiology literature (walk ~1.7, trot ~3.5–4, canter ~5.5, gallop 8–12 m/s) | B |

**Validation bands this pack could carry:**
- battle hit rates as a fraction of the trials hit rates (Hughes's comparisons; the musketry analogue of docs/03 row 6);
- volley ranges;
- the share of bayonet wounds (small);
- Maida as a vignette.

### 2.3 An ancient or medieval melee

**The case.** Two infantry bodies meeting hand to hand: a Greek hoplite phalanx, a Roman manipular line, or a late-medieval battle of dismounted men-at-arms and billmen supported by archers.
- **Melee:** fighting at the front ranks is intermittent, with lulls when men are exhausted (Sabin's model of Roman battle).
- **Missiles:** arrows, sling stones and javelins come before and during the melee.
- **Defence:** armour and shields decide what a hit does.
- **Rout:** casualties stay low on both sides until one side breaks. Most killing follows the rout (Krentz: hoplite winners lost ~5% killed, losers ~14%).
- **Command:** horns, trumpets, standards and voices; the plan is fixed before battle (docs/01 §8, "bandwidth shapes command").

**What carries over.**
- **Body.** Regions, AIS, bleeding, consciousness, treatment.
- **Fatigue.** The Pandolf energy model plus load, and fatigue feeding aim and speed.
- **Nerve and inference.** Pinned, shaken, broken; rout contagion through observed friends running rearward (docs/04 §3.2); the leader-down cue.
- **Comms and plans.** Voice, codes and runners; plans briefed before contact; the element tier for formed bodies on the march.
- **Arrows** are projectiles: point-mass flight with an arrow drag law, a mass of 50–80 g at 50–60 m/s from a 100–150 lbf warbow (grade A/B from replica tests).

**What is missing or breaks.**

| Layer | Need | Breaks today |
|---|---|---|
| Kernel and ports | **A strike mechanism.** Within reach (sword ~1 m, spear 2–3 m, pike 4–6 m), a man chooses a strike. Its timing (~1–2 s between strikes, grade D), aim region, energy (sword cut ~60–130 J, spear thrust ~100 J, grade B from instrumented tests), the defender's parry or shield block (skill, shield coverage) and the armour on the region struck give a wound by mechanism. Ranks behind the front reach past with spears or pikes | No melee at all. `Act` has no strike (C21). `WeaponType` has no reach or strike energy (C2) |
| Body | **Armour.** Per-region coverage with material and thickness (mail, plate, padded cloth, a bronze cuirass), a defeat law by projectile or strike type (energy to perforate; blunt trauma behind armour). **Shields** as a held, mobile cover object with an area and a facing | No armour; only terrain cover (C26 is the nearest analogue) |
| Body | Blade, blunt and point wound tables. Towton shows blade and blunt trauma concentrated on the head; Visby shows legs below the shield | Blade and blunt fall through to the fragment table (E11) |
| Physiology | **Fatigue in hand-to-hand fighting**: metabolic cost far above walking. Armour raises the cost of locomotion (Askew et al. 2012: 2.1–2.3× in plate). Recovery in lulls makes the fight intermittent | Fatigue exists with a recovery constant (`FATIGUE_REST_TAU`), but no work cost of fighting |
| Senses | Threats: arrows arriving (heard, seen as a volley in flight, struck shields), the enemy line advancing, the press of a melee, men falling beside one | Suppression means bullets (S4, S10). Arrow volleys and an advancing line produce nothing today |
| Doctrine | Formation fighting: keep the file and rank, close gaps from the rear, rotate the front rank (the Roman lines), push of pike, shield wall. Archers shoot by volley at a mark on command | Open-order controllers with individual fire (D11, D16, D26, D27) |
| Doctrine | Rout and pursuit: a broken man runs, the winners pursue, and most casualties come here | Broken men flee (`NerveState::Broken`). There is no pursuit behaviour and no slaughter of the fleeing (an armoured pursuer against an unarmoured, exhausted, back-turned fugitive) |
| Comms | Horn and trumpet codes, standards as visual rally points | Closed `Channel` (C19) |
| Org | Contubernium, century, cohort; or lance, retinue, battle | `Echelon` (C14) |

**Data for calibration.**

| Quantity | Source | Grade |
|---|---|---|
| Wound distributions in a medieval battle by region and weapon type | Fiorato, Boylston & Knüsel (eds.), *Blood Red Roses: The Archaeology of a Mass Grave from the Battle of Towton AD 1461* (2000; 2nd ed. 2007) | C (osteology: bone lesions only; soft-tissue deaths invisible) |
| Wound locations, Visby 1361 (legs, especially the left tibia) | Thordeman, *Armour from the Battle of Wisby, 1361* (1939) | C |
| Plate and mail resistance: energy to defeat by thickness and metallurgy; arrow and bolt energies | Williams, *The Knight and the Blast Furnace* (2003); Jones, "The metallography and relative effectiveness of arrowheads and armor during the Middle Ages", *Materials Characterization* 29 (1992) | A / B |
| Locomotion cost in armour | Askew, Formenti & Minetti, "Limitations imposed by wearing armour on Medieval soldiers' locomotor performance", *Proc. R. Soc. B* 279 (2012) | B |
| Warbow draw weights, arrow masses and velocities | Mary Rose finds: Hardy & Strickland, *The Great Warbow* (2005); Mary Rose Trust, *Weapons of Warre* (2011) | A (artefacts) / B (replica tests) |
| Casualties of winners and losers | Krentz, "Casualties in hoplite battles", *GRBS* 26 (1985) | C |
| Frontage per man, file depth | Polybius 18.29–30 (phalangite ~3 ft, legionary ~6 ft); Asclepiodotus, *Tactics* | C / D (ancient text, interpretation disputed) |
| March rates | Vegetius 1.9 (20 Roman miles in 5 summer hours at the military step) | C / D |
| Lulls, fatigue, morale in ancient battle | Sabin, "The face of Roman battle", *JRS* 90 (2000); Goldsworthy, *The Roman Army at War* (1996); Ardant du Picq (1880) | D (reasoned reconstruction) |
| Strike energies of swords and spears | Instrumented cutting and thrusting tests in the experimental-archaeology literature (several, of mixed quality) | B / D |

**Validation bands this pack could carry:**
- winner and loser casualty shares (Krentz);
- the share of casualties inflicted after the break (qualitative: most);
- the wound-region distribution for blade and blunt trauma (Towton, Visby; bone only);
- the duration of a melee with lulls.

The vignette rung is weak here: no small action is recorded well enough to rerun. The bands are the targets.

### 2.4 Across the three

| Assumption | 1916 raid | Napoleonic line | Ancient melee |
|---|---|---|---|
| Dispersed men, cover-seeking reflex | holds | **breaks** | **breaks** |
| Each man his own fire controller | holds | **breaks** (volley) | **breaks** (archers by volley; melee by file) |
| Suppression from bullet crack | holds | partly (subsonic past ~100 m) | **breaks** |
| One weapon per man, firearm schema | partly (bombs, clubs) | partly (bayonet, sabre) | **breaks** |
| Wounds = bullet or fragment | partly | partly | **breaks** |
| No armour | holds (helmets) | holds | **breaks** |
| Channels = voice, whistle, hands, runner | partly (telephone, flares) | partly (drum, bugle, colours) | partly (horns, standards) |
| Area fire absent | **breaks** (barrage) | partly (canister, roundshot) | holds |
| Mounts absent | holds | **breaks** (cavalry) | partly |
| Kernel step, RNG, events, belief, P2/P3/P7/P9 | holds | holds | holds |

The kernel contract, belief and inference, comms as physical messages, plans and the fidelity policy pass all three. What fails is the set of closed enums and two controller policies. That is the case for the architecture below.

Recommended order of the second pack (docs/01 §18 lists M3 as "a century or maniple with melee"): **the Napoleonic line first.** It reuses the projectile, smoke, voice and nerve machinery, so a failure points at the structural assumptions (close order, volley, standing under fire, drums, threats that are not bullets), which are the ones that harden fastest in the controllers. Melee is a new mechanism and can be added after, on generic ports already proven. The 1916 raid is the cheapest pack, and useful as a first proof that a pack is pure data, but it tests P5 weakly.

---

## 3. Proposed architecture

### 3.1 Era packs

Layout (docs/01 §16 already reserves `data/eras/<era>/`):

```
data/eras/1944/
  pack.toml          id, title, version, parent pack (optional), sources table
  anthropometry.toml stature, mass, blood volume, posture heights
  weapons.toml       weapon types (§3.2) and munitions
  items.toml         grenades, smoke, dressings, tools; mass, volume
  armour.toml        (empty for 1944 apart from helmets)
  medical.toml       wound tables by mechanism, treatment ceilings
  org/us.toml        roles (billet ids with capability tags), unit tables, issue, succession
  org/german.toml
  doctrine/us.toml   DoctrineParams (§3.5), command vocabulary, signal plans
  doctrine/german.toml
  formations.toml    formation definitions (§3.4)
  channels.toml      instruments and visual signals (§3.6)
  validation.toml    bands (§3.7)
```

Format: TOML, the shape docs/01 §14 already shows. A value is a `Param` record:

```toml
[weapon."MG 42"]
family = "firearm"
roles  = ["crew", "support"]
muzzle_v           = { value = 755.0,  unit = "m/s", grade = "A", source = "H.Dv. 73 (verify)" }
rounds_per_stoppage = { value = 2000.0, unit = "rounds", grade = "D", source = "estimate" }
```

Rules:
- **Load before the scenario, never in the kernel.** A loader crate (`rb-data`) parses the pack into typed structs: `Catalogue`, `OrgTables`, `DoctrineParams`, `FormationDefs`, `ChannelDefs`, `MedicalTables`, `Bands`. The scenario builder consumes them. The kernel still sees only `World` and `Models` (docs/01 §4.1: no I/O).
- **Hash and record.** Each pack file's bytes are hashed. The run header prints the pack id and hash next to `# build`. A canonical run is `(build, pack hashes, scenario, seed, acts)`, as docs/01 §4.1 already says.
- **Built-in packs are embedded** with `include_str!` in the `rb` binary only (`crates/harness/src/packs.rs`, a table generated by `crates/harness/build.rs` from the directory tree, §3.9; installed with `rb_data::embed`); tests and other callers read the same files from the source tree's `data/eras/`, so a TOML edit recompiles no crate below rb-harness (docs/09 WP 0.5). `--pack <dir>` overrides them; `rb check-pack DIR|ID` runs every load and cross-check without simulating.
- **Byte-identical by construction.** Rust's `str::parse::<f64>` is correctly rounded, so a decimal string in TOML gives the same `f64` as the same literal in Rust. Derived values must be derived in the same way: store `rounds_per_stoppage = 1500` and compute `1/x`, as step 0 does.
- **As built (step 4).** `crates/data` (`rb-data`) holds the parser (`toml.rs`), `Pack` (files merged into one root table, FNV-1a 64 hash over paths and bytes), the catalogue, role, army, organisation, signal-plan and band loaders. `DoctrineParams::from_pack` is in rb-doctrine; rb-sim `pack` loads the pack in use once per process (`pack::current()`, the built-in 1944 pack unless `rb --pack DIR` selects another). The 1944 layout today: `pack.toml`, `weapons.toml` (weapons and throwables), `doctrine/us.toml`, `doctrine/german.toml` (`DoctrineParams` and signal plans; German names US as `parent`), `org/roles.toml`, `org/us.toml`, `org/german.toml`, `validation.toml`. The other files listed above come with the steps that need them. A field shared by every entry of a list takes its unit, grade and source (and optionally a value) from a `[defaults.<list>]` table; a value may name a model parameter instead (`danger_radius_m = { param = "FRAG_RADIUS" }`, an rb-effects `Param`), so a figure has one source until it moves.
- **Parser.** The workspace has no external dependencies today. Two options:
  - a hand-written parser for the TOML subset used (tables, dotted keys, inline tables, strings, numbers, arrays; ~300 lines);
  - `toml` + `serde` in `rb-data` only.

  Recommended: the hand-written subset first. It keeps the build dependency-free, gives exact control of number parsing and error messages, and nothing else in the workspace needs serde. Reconsider if the pack grammar grows.
- **`Param` sources.** `Param` is `Copy` with `&'static str` fields. A loaded pack lives for the whole process (the built-in pack in a `OnceLock`, a pack read from disk leaked once), so units and sources borrow from it. Later, a `SourceId(u32)` into the pack's source table keeps `Param` at 24 bytes.
- **Inheritance.** A pack may stand on another (`base = "1944"` in `pack.toml`) and state only its differences, entry by entry; chains are allowed. Resolved at load, before any typed table is read: §3.10.

What stays in Rust as `Param` constants: physics (gravity, air, speed of sound), numerical settings, and human constants that do not vary by era (visuomotor delay, Schmidt's law, ATLS haemorrhage classes). A pack may still override any `Param` by name for calibration experiments, recorded in the hash.

### 3.2 Generic weapon model

```rust
struct WeaponType {
    name: String,
    roles: RoleSet,           // tags doctrine and senses use instead of WeaponClass:
                              // primary, support, crew, sidearm, thrown, melee, missile, area
    mass_kg: Param,
    modes: Vec<Mode>,         // a musket has Fire and Strike (bayonet); a pike has Strike only
    signature: Signature,     // report dB, flash, smoke grams per discharge, recognisable-by-sight range
}
enum Mode {
    Projectile { launcher: Launcher, projectile: ProjectileTypeId, dispersion_mrad: Param, sights: Sights },
    Thrown     { item: ItemTypeId },              // grenade, bomb, javelin, stone
    Melee      { reach_m: Param, strike: StrikeSpec, defence: DefenceSpec },
    Area       { munition: MunitionId },           // off-map or crew-served indirect fire
}
struct Launcher { capacity: u32, cyclic_rpm: Param, min_interval_s: Param, reload_s: Param,
                  rounds_per_stoppage: Param, automatic: bool, bipod: bool }
struct ProjectileType { mass_kg: Param, diameter_m: Param, muzzle_v: Param, drag: Drag,
                        mechanism: Mechanism, penetration: PenLaw, cartridge_kg: Param }
enum Drag { G1 { bc: Param }, G7 { bc: Param }, Sphere, Table(Vec<(f64, f64)>) }   // Mach → Cd
enum Sights { BattleZero { m: Param }, PointOfAim }
struct StrikeSpec { energy_j: Param, interval_s: Param, mechanism: Mechanism, regions_bias: [f64; 9] }
```

- **`WeaponClass` becomes a derived view** for statistics and old code paths during migration: `roles` plus `family`. New code asks "is this a crew weapon?" or "is this the doctrine's key weapon?", not "is this an Lmg or Gpmg?".
- **The kernel's fire act becomes `Act::Use { item, mode, at }`.** `Fire` and `ThrowGrenade` stay as constructors of it, so controllers change slowly.
- **Melee is resolved like fire.** An act requests a strike at a person in reach. Arbitration checks reach, the busy state and facing. The effects model draws hit or block or parry from skill, fatigue, stress, the shield and the aim region, then armour, then the wound. Strikes are events with timestamps, as rounds are.
- **Armour is an item worn**, with region coverage and a `PenLaw` per material. Shields are held items that cover a facing arc and occupy an arm, which `Capacities::weapon_handling` already models.
- **Area fire** is a munition with a burst model (the existing `detonate` with shell fragment data) and a delivery model: off-map battery, dispersion ellipse, time of flight, adjustment by observer reports. The fire mission is a message on a channel (P2), so a cut telephone wire stops the barrage from being shifted.

### 3.3 Suppression from threat cues, not only bullet crack

Replace `NearMiss { supersonic: bool }` with a cue kind:

```rust
enum ThreatCue {
    Crack,                     // supersonic pass: today's supersonic = true
    Pass,                      // audible subsonic pass (musket ball past mid-range, arrow whoosh): today's NM_SUBSONIC
    Strike,                    // round or arrow striking near, or into the shield in front of him
    Blast { dist_m: f64 },
    Hit,
    Volley { toward: V2 },     // a missile volley seen in flight toward him (arrows, roundshot bounding)
    Closing { speed: f64, mass: f64, formed: bool, dist_m: f64 },  // enemy bodies coming at him
}
```

- **The physics decides which cue.** Effects already knows the speed at the closest approach (E15).
- **Senses holds a weight per kind.** For 1944 the weights equal today's: Crack 1.0, Pass and Strike `NM_SUBSONIC`. So the migration is byte-identical.
- **`Closing`** comes from what the man perceives, not from truth (P3). It uses the `Saw` percepts with gait `Rush` and direction `Toward`, already produced (docs/04 §2.1), aggregated by the existing situation estimate into `enemy_assaulting`. What changes is range and weight: a formed body at 200 m closing at a run is an input to stress, scaled by its believed size and by whether the man stands in a formed rank himself (a pack parameter: the comfort of touching shoulders).
- **Positive inputs are cues too:** a standard in sight, drums beating the advance, a leader's voice. They enter as rally inputs beside the existing `leader_near`.

This keeps P1: suppression stays "near-miss equivalents", a calibrated dimensionless intensity, with each cue kind's weight a named grade T parameter per pack.

### 3.4 Formations and drill cadences as data

```toml
[formation.line_3_ranks]
generator = "line"
ranks = 3
file_frontage_m = { value = 0.56, unit = "m", grade = "B", source = "Dundas 1792 (22 in per file)" }
rank_distance_m = { value = 0.76, unit = "m", grade = "B", source = "Dundas 1792 (one pace, 30 in)" }
slots = { officers = "front_flank", sergeants = "rear_closers", drummers = "rear_centre", colours = "centre_front" }
close_order = true          # men keep slot by dressing on neighbours; no individual cover seeking
pace = { ordinary = 75, quick = 108, unit = "steps/min", step_m = 0.76 }   # British pace (Dundas); the French 1791 pace is 0.65 m
```

(Values corrected after docs/07 §8.2 item 1: Dundas gives one pace, 30 in = 0.76 m, between ranks, not 0.9 m; `step_m = 0.76` is the British pace, while the French *Règlement* of 1791 uses 0.65 m, with a rank distance of 0.33 m chest to back.)

- **Generators stay in Rust:** `line`, `column`, `wedge`, `square`, `skirmish`, `file`. Today's `formation_offset` becomes the first four, with interval and proportions from data. The 1944 wedge's 0.7 factor becomes a field.
- **A formation def tells the controllers whether it is close order.** Close order switches the individual layer to slot-keeping and the cover policy to the doctrine's (§3.5).
- **Mechanisms this section and §2.2 missed** are listed in docs/07 §8.2 (with data in docs/07 §1–§6 and next sources in §9): musket balls ricocheting off the ground; one ball passing through several men; no fire through one's own front ranks (a column fires only with its front companies); formation changes that take time and break under fire; pursuit and the taking of prisoners as a main loss; the discharge flash and smoke as a percept that locates the firer and as self-blinding of the firing line; weather acting on locks and powder; fouling as a weapon state.
- **P9 gains from close order.** A formed body moving in step is the element tier's natural case: rigid motion of the record (docs/01 §13a rule 3). The element model can carry it through contact further than it can carry dispersed infantry, with a fitted surrogate for volley exchanges.

### 3.5 Doctrine controllers parameterised by the pack

Per the external review, controllers stay in Rust and read parameters from data. The `Doctrine` enum becomes an id; every `match self.era` becomes a field read:

```rust
pub struct DoctrineParams {
    pub name: String,
    // fire
    pub open_range_m: RoleTable<f64>,        // per weapon role, attack and defence
    pub max_range_m: RoleTable<f64>,
    pub fire_interval_s: RoleTable<(f64, f64)>,   // aimed, area
    pub burst: RoleTable<(u32, u32)>,
    pub fire_control: FireControl,           // Individual | Volley { by: Rank | Platoon | Company, word: CommandId }
    pub key_weapon: RoleSet,                 // "our MG silent" cue generalised (S8)
    // movement and ground
    pub cover_policy: CoverPolicy,           // SeekCover | HoldRanks { kneel_on_order: bool }
    pub advance: AdvanceScheme,              // Rushes { bound_s, bound_m } | InStep { pace } | Crawl
    pub min_spacing_m: f64,
    pub squad_frontage_m: f64,
    pub react_range_m: f64,
    pub support_standoff_m: f64,
    pub base_displace_m: f64,
    pub assault_position_m: f64,
    // leadership
    pub leader_place: LeaderPlace,           // Behind(m) | AheadOfFront(m) | InRank(slot)
    pub scouts_lead: bool,
    pub initiative_depth: u8,                // docs/04 §6.3
    // organisation hooks
    pub team_of: Vec<(RoleId, Team)>,
    pub gunner_slot: GunnerSlot,             // CentrePlus1 | Last | None
    // training modulation (docs/04 §6.4)
    pub signal_latency_s: [(f64, f64); 3],   // green, trained, veteran
    pub interval_kept: [f64; 3],
}
```

- **Behaviour families are generic Rust enums with era-free names** (`FireControl`, `CoverPolicy`, `AdvanceScheme`, `LeaderPlace`). Adding an army is a data file. Adding a way of fighting (volley fire, pike push) is a Rust variant and a test, which is honest: it is a mechanism.
- **Drills** follow docs/04 §6.2. Steps reference Rust `DrillAction`s (Bound, FireVolley, Charge, FormSquare, Wheel, ClearBay, ThrowBombs, ShootAtMark, RotateFront). Roles, parameters and triggers are in the pack.
- **The command vocabulary** (C17) is a pack list: word, words-count, the `DrillAction` it starts, and the instruments and gestures that carry it.

### 3.6 Channels as data

```rust
enum Channel { Voice { shout: bool }, Instrument(InstrumentId), Visual(VisualId), Runner { messenger: PersonId }, Wire(LineId), Radio(NetId) }
```

- **Instrument:** a source level at 1 m, seconds per code element, alphabet (a whistle blast count, drum beats, bugle calls), miscount rates. That is the whistle rows of comms today.
- **Visual:** range, needs line of sight, the receiver's attention, smoke and darkness attenuation. That is the hand-signal rows of comms today; flags, standards and flares join them.
- **Wire:** a laid line feature with break probability per nearby blast. **Radio:** a net with range, masking and half-duplex contention (docs/01 §8 table).
- **Signal plans** map codes to commands per instrument. Today's `SignalPlan { whistle }` becomes one entry.

### 3.7 Validation bands per era

```toml
[[band]]
metric = "killed_per_man_hit"         # a metric id from the Rust registry (harness)
lo = 0.18
hi = 0.40
source = "Reister 1973 T38; ORO-T-160 p. 8"
grade = "C"
scenarios = ["all"]
```

- **Metrics are computed in Rust**, a registry of named functions over run summaries, since metrics are mechanisms. **Bands are data.** `rb validate` today hard-codes both (H1, H2).
- **`rb validate --pack napoleonic`** runs that pack's scenarios and bands.
- **Range bins and units** (yards for ORO-T-160) belong to the band, not to `stats.rs`.

### 3.8 Invariants kept

| Invariant | How the design keeps it |
|---|---|
| P2 no input without a body | Packs add capabilities (instruments, strikes, fire missions); every effect still starts from an act of a person. A barrage starts from an observer's message on a channel |
| P3 truth private | Packs give controllers parameters, never state. Threat cues (`Closing`) come from percepts and the situation estimate |
| P7 deterministic | Packs load before the run, are hashed into the run header, and parse to the same `f64` as the literals they replace. No pack I/O inside the kernel |
| P9 fidelity follows attention | Formation defs give the element tier the rigid bodies it carries best. Conserved invariants per port are unchanged |
| P5 era is data | The closed enums are the violations. Each is replaced by a pack-defined id plus generic Rust mechanisms |

---

### 3.9 Several packs in one build (as built)

One process holds one pack: `pack::current()` is a process-wide `OnceLock`, and role traits are installed process-wide in rb-core (`Billet::traits`). Scenarios of several packs therefore run in one process per pack. The API:

- **A scenario names its pack.** `Scenario::pack` (rb-sim `scenario.rs`) is the id of a built-in pack, for example `pack: "1916"`. Every 1944 scenario says `"1944"`. Exercises and drills built in Rust say it too.
- **Built-in packs** are the directories of `data/eras/` named in `data/eras/packs.toml` `order` (2026-12-11, D2: before, two lists in Rust). `rb_data::BUILTIN` lists their ids in that order (generated by `crates/data/build.rs`, which watches only that file); `rb_data::builtin(id)` loads one. The `rb` binary embeds every `*.toml` of each pack directory but `drafts/` (`crates/harness/build.rs` writes the `include_str!` table; `crates/harness/src/packs.rs` includes it). So adding a scenario, terrain or any pack file is adding the file; adding a pack is its directory and its id at the end of `order` (the order is that of `rb check-pack`, of `validate` and `gallery` across packs and of the scenario lists; a pack's files are read in path order whatever the list). A pack directory not in `order` is not built in (it runs with `--pack DIR`: a pack being started, such as a builder's scratch); an id in `order` without its directory fails the `rb` build, and the rb-data test `builtin_loads` checks each id has its directory, and `embedded_tables_match_the_tree` the embedded files against the tree.
- **Selecting.** `rb_sim::pack::select_for(&scenario)` selects the scenario's pack, before any world is built. It is an error if another pack is already in use. `rb_sim::pack::in_use(&scenario)` tells whether a scenario belongs to the pack in use. The harness calls `select_pack` once at start: `--pack DIR` (a pack from disk; it is used for every scenario), else `--era ID`, else the pack of `--scenario NAME`, else 1944.
- **`--era ID`** selects a built-in pack for the whole process. `--scenario all` (batch, facing), `rb validate` and `rb gallery` then cover only that pack's scenarios and bands.
- **`all` across packs.** Without `--era`, `--pack` or `--child`, `rb batch --scenario all`, `rb facing --scenario all` and `rb validate` first run the scenarios of the pack in use (1944: its output is unchanged), then run themselves once per other built-in pack as a child process (`rb <same args> --era ID --child`), after a line `# era pack ID: scenarios run by \`rb ... --era ID\``. A failing child fails the parent.
- **`rb gallery`** does the same, but merges: each child prints one `ENTRY <kind> <bytes> <json>` line per replay it wrote, and the parent puts them into one `index.json`, ordered by kind as before, with `"packs": [{"id", "hash"}, ...]` (render/SCHEMA.md).
- **`--child`** marks a child run. It is internal: a child never spawns children.
- **Validation bands** are per pack: each pack's `validation.toml` names its own scenarios, and per-scenario metrics come from the harness registry (`crates/harness/src/validate/*.rs`, scope `Scenario`; for raids `prisoners_taken`, `attacker_loss_share`, `attacker_withdrew`).

The [scenario format](11-scenario-authoring.md) now handles terrain, forces, orders, and
named end conditions in data. Some scenarios and drills still have Rust builders.
A new mechanism may need Rust when the existing schema cannot express it.

### 3.10 Packs on a base: a pack states only its differences (design, 2026-12-11)

A new pack today copies what it shares with another: the Pacific pack copied the US weapons,
the US doctrine (~130 lines), the role and load tables (133 lines) and the physique and
fragment defaults from 1944 (docs/32 §5); the 1973 Israeli doctrine is the 1944 US one with
"carried over" sources; the 1991 pack copies from 1973. A copy hides which numbers a pack states
for its own time and place, drifts when the original is corrected, and costs each new encounter
hours. With a base, a pack names the pack it stands on and writes only what differs. The
resolution is done by the loader (rb-data `inherit.rs`), before any typed table is read: every
reader (catalogue, roles, units, doctrine, physique, params, engineering, platforms) sees one
resolved table and does not know there was a base. (Defaults in the code with grade and source,
docs/28 §8 design (a), are the other half: for keys no pack states.)

**The construct.** In `pack.toml`:

```toml
base = "1944"              # one base; it may have a base of its own (a chain); a cycle is refused
[take]                     # optional, per kind: the entries this pack fields, in this order
weapon = ["M1 rifle", "M1 carbine", "M1918A2 BAR", "M1A1 Thompson", "Type 38 rifle", "Type 96 LMG"]
[drop]                     # optional, per kind: base entries this pack does not take
unit = ["us_platoon", "german_platoon"]
```

**What is inherited, kind by kind.** A *kind* is a top-level key of the merged pack files. Each
kind has one of four shapes:

| Shape | Kinds today | An entry is | Override | Removal |
|---|---|---|---|---|
| named list (`[[K]]`) | `weapon`, `throwable`, `munition`, `round`, `platform`, `tool`, `mine`, `shell_cut` (by `munition`) | one `[[K]]` table, by its `name` | a local entry of the same name replaces the base's whole, in its place | `drop.K` or `take.K` |
| keyed table (`[K.<id>]`) | `role`, `unit`, `physique`, `wire`, `formed`, `horse`, `blade`, `mounted`, `protection`, `doctrine`, `load` (its keys, with `load.role` a keyed kind of its own), `params` (each parameter an entry) | one key of `[K]` | the local key replaces the base's whole, in its place | `drop.K` or `take.K` |
| group | `defaults` | each `defaults.<list>` is a keyed kind whose entries are its fields | `defaults.weapon.bullet_kg` replaces that field's default only | `drop."defaults.weapon"` |
| never inherited | `id`, `title`, `version`, `base`, `take`, `drop`, `sides`, `army` (a pack fields its own armies), `band`, `run_limit`, `oro_ph` (validation is per pack), any top-level scalar; and the `scenarios/` and `terrain/` files | | | |

A kind not in the table takes its shape from what it is: an array of tables is a named list,
a table a keyed table (so a kind added later is inherited without a code change).

- Order (it is the type id of a weapon, throwable, round, platform): without `take.K`, the base's
  entries in the base's order, a local entry of the same name in the base entry's place, then
  the new local entries in file order. With `take.K`, exactly the listed names in the listed order
  (a name the pack defines itself is its own entry; any other is the base's), then any local entry
  not listed. `take.K = []` takes none.
- **Doctrines.** A doctrine the pack does not define is the base's, resolved (with the base's own
  `parent` chain: an inherited German doctrine stays the 1944 German, whatever the child says of
  `us`). A local doctrine of the same name replaces it whole. To change a few keys of a base
  doctrine, name it as `parent` with the pack id: `parent = "1944:us"` (any pack of the chain;
  `parent = "us"` still means a doctrine of this pack, local or inherited). The child's keys merge
  over the parent's as within a pack (tables key by key, arrays whole). A doctrine may also say
  `drop = ["company", "tank"]`: keys of its parent it does not take (the code's defaults then
  apply, as for a table a doctrine leaves out).
- **Grade and source travel with the entry**: an inherited entry is the base's, with the base's
  unit, grade and source. Nothing is re-graded.
- **Accounting** (so the ledger can count a pack's own numbers): rb-data records, per entry, the
  pack that states it (`Pack::origins`: `weapon.M1 rifle` from `1944`; a chain reports the pack
  where the entry was written). `rb check-pack` prints, per kind, the entries and numbers stated
  here and taken from the base (`--origins` one line per entry; `--dump` the resolved tables,
  canonically, for diffing a refactor). `rb doctrine-diff --tsv` has a column `from`: the pack
  that states each doctrine key.

**The hash** keys the result cache and is written into replays. A pack without a base keeps its
hash exactly (FNV-1a over its files' paths and bytes). A pack with a base hashes its own files and
then its base's hash, which is computed the same way over the base's non-scenario, non-terrain
files (and its own base's hash): a change to any inherited file anywhere in the chain changes the
hash of every pack standing on it; a change to a base's scenario does not.

**Where the base is found.** For a built-in pack: the built-in pack of that id (embedded in `rb`,
or the source tree in tests). For `--pack DIR`, `check-pack DIR`, `doctrine-diff DIR`: the sibling
directory `DIR/../<base>` if it holds a `pack.toml`, else the built-in pack. The sibling wins
because a pack read from disk is being edited: its base on disk is the one being edited with it
(a scratch copy of 1944 next to a scratch copy of the child), and in the tree `data/eras/<base>`
is the same data the built-in pack is made from. `check-pack` prints where the base came from.

**Errors**, each naming the file and key:
- `pack.toml base: no pack "1945" (not a built-in pack: 1944, 1916, ...; no directory ../1945)`;
- `pack.toml base: cycle 1973 -> 1991 -> 1973`;
- `weapon "M1 rifle": a table in base 1944, an array here` (an override that changes an entry's
  shape: table for value, list for table);
- `take.weapon: "M1 rifel" is defined neither in this pack nor in its base 1944`; the same for
  `drop.K`, an unknown kind in `take`/`drop`, a `parent = "1944:uss"`, a doctrine `drop` naming a
  key its parent lacks, and `drop` of a name the pack also defines;
- `take`/`drop` or a `"pack:id"` parent in a pack without a base.

**Two cases, one implementation** (docs/18 §7). (1) The Pacific pack on 1944: its US weapons,
roles, loads, physique and defaults go; `take.weapon` and `take.throwable` list what it fields
(the order is the type id); `drop.unit` leaves out the 1944 platoon tables (their MP 40 is not in
its catalogue); `doctrine.us` becomes `parent = "1944:us"` with its own name and `drop` of the
five sub-tables it never had. (2) The 1863 pack on napoleonic: everything is inherited by default
and the 1863 files restate what differs; a `[params]` entry overrides one parameter and keeps the
others. Invalid input, through the same code: `take.weapon = ["M1 rifel"]` (named in neither),
`base = "1863"` in napoleonic while 1863 stands on napoleonic (a cycle), a local `[[weapon]]`
replacing a keyed entry (shape). The unit tests in `crates/data/src/inherit.rs` run each.

**As built (2026-12-11, D1).** `crates/data/src/inherit.rs` (`resolve`, `Origin`, `dump`,
`summary`; unit tests for resolution, override in place, `take` order, `drop`, a chain of three,
doctrines on a base doctrine, every error above, and identity without a base) and
`crates/data/src/lib.rs` (`base`, `Pack::from_files_in` with a `FindBase`, `Pack::{base,
base_from, local, origins, doctrine_key_from}`, the sibling-or-built-in lookup of `from_dir`,
`"pack:id"` parents and `drop` in `resolve_doctrine`). `rb check-pack` prints a `base` line for a
pack on a base; `rb check-pack DIR --dump | --origins`; `rb doctrine-diff` marks a key a pack takes
from its base `pack/doctrine<base` and `--tsv` has a `from` column. A kind the pack takes none of
and does not write is left out of the resolved root, as if the base had none. Proof of no change
for the packs without a base: the root is the files' root by construction (test
`no_base_is_identity`), the hash is computed as before, and `rb fingerprint` of two scenarios of
each built-in pack against HEAD is identical (docs/27 §7, D1).

Converted, each an exact refactor (`check-pack --dump` before and after: the same lines but the
`source` text of the entries that were copies, which is now the base's; then `rb fingerprint`
of the pack's scenarios, built-in against `--pack` the converted directory: identical):

| Pack | Base | Lines (TOML but scenarios) | Entries / numbers stated by the pack | Taken from the base |
|---|---|---|---|---|
| 1943-pacific | 1944 | 582 -> 180 | 76 / 244 -> 6 / 32 (Type 38, Type 96, Type 97, the Japanese doctrine, the US doctrine's name) | 71 entries, 212 numbers: 4 weapons, 2 grenades, 22 roles, 9 load entries, 3 physiques, 30 defaults, the US doctrine |
| 1863 | napoleonic | 941 -> 832 | 67 / 328 -> 49 / 249 | 19 entries, 79 numbers: 16 roles, 2 parameters, the 68 open-order lines of the Union doctrine equal to the napoleonic one |
| 1991 | 1973 | 1,084 -> 553 | 91 / 1,175 -> 18 / 750 (M240, M2HB, M16A2, the M1A1, Bradley, T-72M1 and their 7 rounds, the Iraqi doctrine, the US doctrine's name and 7 tank keys) | 73 entries, 425 numbers: 2 weapons, 4 grenades, 22 roles, 9 load entries, 3 physiques, 30 defaults, the BMP-1 and its round, the Israeli doctrine under the US one |

**A new pack on a base in one step:** `python3 -I tools/new-pack data/eras/<id> --base <pack>
[--sides a,b]` (docs/11 §0 step 0) writes `pack.toml` with `base` (and a `[drop] unit` of the
base's organisation tables of armies it does not field), an army record and a doctrine stub per
side (`parent = "<base>:<doctrine>"`, no number of its own), an empty band file and a first wip
scenario by `tools/new-scenario`, which now reads the tables a pack takes from its base. Tried on
a scratch `1940-france --base 1944 --sides french,german`: 0.7 s to write, `rb check-pack` ok in
0.4 s (states 3 entries and 0 numbers, takes 146 entries and 3,322 numbers; the scenario builds
with 36 men).

What the conversions show: the Pacific pack states 32 numbers of its own, all Japanese equipment
or doctrine; everything else was 1944's. The 1863 pack's copies were smaller (the roles and the
"not used" open-order keys); its defaults, physique and drill are its own.

**Recipes for the packs not converted here** (their owners convert them; each conversion is
proven like the two above: `rb check-pack DIR --dump` before and after, `diff`, then
`rb fingerprint` of their scenarios). Counted with a script over the TOML (2026-12-11):

- **1973 on 1944** (A2). Goes: `org/roles.toml` (22 roles, 6 load roles, `[load]` equal to
  1944's: 133 lines), the three `[physique.*]` tables in `pack.toml` (equal); in
  `doctrine/israel.toml` the lines equal to 1944 `us` (90 of 158 key lines exactly, 118 when only
  the source text differs: the "carried over" lines), with `parent = "1944:us"`; in
  `[defaults.weapon]`, `.frag`, `.smoke` the 9 fields equal to 1944's (17 more differ only in
  their source: decide whether the 1973 source is a statement of its own). Stays: every weapon
  (M1919A4 differs from 1944's; the rest are new), rounds, platforms, munitions, throwables,
  Syria. Needs `[take]` (or `[drop]`) for what 1944 has and 1973 does not field: `unit = []`,
  `tool = []`, `mine = []`, `shell_cut = []`, `wire = []`, `doctrine` (drop `us`, `german`),
  and `weapon`, `throwable`, `munition`, `round`, `platform` as the 1973 lists in their order
  (the order is the type id). The Israeli doctrine's sub-tables the 1944 `us` has and Israel does
  not (if any): `drop` in the doctrine.
- **1991 on 1973**: converted (table above), as the recipe said, plus four of the six tank keys
  the US doctrine restated when stream A added them to every pack (`shift_m`, `shift_back_m`,
  `shift_close_m`, `column_interval_m`: 1973's values, "not read" in the 1991 source); it keeps
  `shift_rounds` 0 and `deploy_m` 0, its own. The Iraqi doctrine keeps `parent = "us"` (the 1991
  US doctrine, which now stands on 1973's Israeli one).

**A key added to every pack** (as the six tank keys were, mid-build of 1991: `check-pack`
refused the pack until it restated them). A pack on a base does not restate it: what it does not
state is its base's, so a key added to the base's table reaches every pack standing on it. A pack
with no base, or a key its base lacks too, still needs the key stated: that is the code-side
default of each key (design (a), docs/28 §8), not inheritance. Until then a key a new mechanism
adds goes into the root packs (1944, 1916, napoleonic and whatever stands alone) and the packs on
them follow.

### 3.11 General defaults: a key no pack need state (as built, 2026-12-11, D2)

The other half of §3.10 (design (a) of docs/28 §8, built in the loader instead of in each
reader). A reader of a pack table (`read::param` in the catalogue, the doctrine tables, the
platforms, the physique) requires every key it reads, so a key added to a table had to be
written into every pack that has the table, as the six tank keys were mid-build of 1991, and
the close-order and Napoleonic packs restate the open-order keys as 0 "not used".

**The mechanism.** `crates/data/src/defaults.rs`, `KEYS`: one line per key, the table's path,
the key, and the record a pack would write (value as written, unit, grade, source). The loader
(`Pack::from_files_in`) fills each one, after inheritance and doctrine resolution and before any
reader sees the pack, into every table at that path that does not state the key:

- a pack (or its base) that states the key keeps its own value: nothing changes for it;
- a pack that leaves it out loads with the default; `rb check-pack DIR --origins` lists it with
  `default` as the pack that states it (`defaults.smoke  burst_db  default  taken  1 numbers`),
  and `--dump` shows the default's value, unit, grade and source like any other line;
- a key not in `KEYS` stays required, as before;
- a default fills only a table that exists: it never creates one (a pack with no
  `[defaults.smoke]` fields no smoke grenade);
- paths: `defaults.smoke`; `doctrine.*.tank` (the tank table of every doctrine that has one,
  as resolved through its `parent`); `platform` (each entry of the `[[platform]]` list).

A general default is a claim about every pack that does not say otherwise, so its source says why
it holds in general, and it is a ledger row (docs/28 §8, rows F1-F2). The pack hash is still
the hash of the files: a default that changes changes no pack hash, but every result: prove it as
any change of the code.

**Applied (an exact refactor).** Seven keys of the grenade tables, restated with the same value,
unit and grade in the three packs that field grenades (1916, 1944, 1973; 1943-pacific and 1991
take them from their bases): `[defaults.frag]` `throw_s` 1.5 s and `land_db` 70 dB;
`[defaults.smoke]` `throw_s` 1.5 s, `fuse_s` 0 s, `burst_db` 0 dB, `danger_radius_m` 0 m,
`land_db` 70 dB (all D). 21 lines go. Proof: `rb check-pack --dump` of every built-in pack before
and after, sorted: identical but for the `source` text of those 21 records (now the general
default's, which says which packs stated it) and their place in the table (a default is
appended at the end; the readers read by key); `rb fingerprint` (see docs/27 §7, D2).

**Waiting, as recipes** (the tables are being edited today; each recipe is: add the lines to
`KEYS`, delete the restatements equal in value, unit and grade, prove with the sorted dump and
`rb fingerprint`):

- **Tank doctrine** (`doctrine.*.tank`, A3 and P2 in `tank.rs` and the platforms). P2's
  `optional { }` block of `doctrine_table!` (ledger row V9) gives a key left out the code's
  value, without grade or source: put each such value in `KEYS` instead (with its grade and
  source; the 1944 figures are the macro's defaults), and the block goes. Then the keys of a
  rule that is off unless a pack turns it on, each restated in every doctrine with a tank
  table: `shift_rounds` 0, `deploy_m` 0, `assault_bound_s` 0, `shelled_back_m` 0,
  `face_armour_rad` 0, `shelled_dead_ground` 0, `unseen_advance_mps` 0 (a default of 0 is "the
  rule is off"); and the keys "not read while ... is 0" with one value in every pack:
  `shift_m` 50, `shift_back_m` 100, `shift_close_m` 500 m (docs/24 §9), `column_interval_m` 50 m
  (Syria states 35: it keeps it). 1944 restates 10 such keys per doctrine (us, german), 1973 and
  1991 two to four. Check the grades first: 1944's are T, 1973's D (the copy was regraded); only
  equal grades go.
- **Infantry doctrine top-level keys** (I3): the close-order packs (napoleonic, 1863,
  classical) restate the open-order keys (`fire_interval_s`, `open_range_m`, `max_range_m`,
  `support_standoff_m`, ...) as 0 "not used". A default of 0 for those keys would serve only
  packs without firearms: better, as docs/28 §8 says, a rule in `DoctrineParams` that the
  open-order keys are not required when `close_order` is present (a reader change, I3's file).
- **Close order** (`doctrine.*.close_order`, N1): the "not used" keys of the Napoleonic, 1863
  and classical tables (4, 2 and 4 per doctrine).
- **Platforms** (`platform`, P2): `crates/data/src/platform.rs` already gives some keys a
  default in code without a grade or source (`opt(.., dflt)`); move each into `KEYS` with
  its grade and source, then the reader's `dflt` goes.

### 3.12 `tools/pack-lint`: the same thing stated twice (as built, 2026-12-11, D2)

`python3 -I tools/pack-lint [--eras DIR] [--rb PATH] [--json] [--top N] [--pack ID,...]` reads
every pack resolved, as the loader sees it (`rb check-pack DIR --dump` and `--origins`, `rb
doctrine-diff DIR --tsv` for which pack states each doctrine key), changes nothing, and lists the
findings below. The audit excludes `[look]`, which describes appearance in the viewer.

- **(a) twins**: an entry of the same kind and name stated by two packs neither of which stands
  on the other, with the numbers that differ side by side (keys only one of them has are not a
  difference, but for equipment, where they are: the M1919A4 with and without its barrel). The
  same rifle or tank with two numbers is a calibration fault or an undocumented choice; twins
  stated alike are copies a base or a general default would state once.
- **(b) dead restatements**: an entry a pack on a base states again with the base's values,
  units and grades.
- **(c) carried fits**: a number whose source says it was taken from another pack or fitted on
  a battle ("as the 1944 pack", "carried over", "fitted on", "tuned to").
- **(d) weak numbers**: grade D or "estimate" / "verify" / "suspect" in the source, each pack's
  own, by pack and kind; and the general defaults (§3.11), which no pack states.

Two seconds for the eight packs. The findings are the ledger's: docs/28 §8e.

**Recipes for the stand-alone packs** (§3.10 has 1973 on 1944; counted with pack-lint at
2026-12-11; each conversion is proven as §3.10's, its owner converts it):

- **1916 on 1944** (the 1916 platforms are P2's today). Identical twins: 15 roles, 9
  `[defaults.weapon]` fields, 5 `[defaults.frag]` and 7 `[defaults.smoke]` fields before §3.11
  (now 3 and 2) and one tool: about 30 entries. The German doctrine:
  19 keys differ from 1944's German (open ranges, bursts, fire intervals, whistle signals,
  frontage, leader's place) and 84 keys are 1944's only (`anti_tank`, `company`, `coop`,
  `gun_drill`, `tank`): `parent = "1944:german"`, the 19 keys, `drop = ["anti_tank", "company",
  "coop", "gun_drill", "tank"]` (check against `rb doctrine-diff`). The British doctrine, the
  physique, the loads (light order for a raid: 9 kg, the Lewis and MG 08 loads), the munitions,
  wire, tools and platforms stay. `[take]` every named list in the 1916 order (the type id);
  `[drop] unit` and `doctrine = ["us"]`. Gain: small (about 150 lines of 1,200), most of it the
  role table; the doctrine is the useful part (what 1916 Germans did differently, said as 19
  keys).
- **classical on napoleonic** (N1 is in classical): 15 identical twins (4 weapon-field
  defaults, 5 `[params]`, 6 roles); its physique, loads, protection, formed bodies and the
  hoplite doctrine are its own, and it fields no firearm. Not worth a base: the roles would be
  better as a general role table (a default kind), the 5 parameters are the napoleonic fits
  (`ROUT_ON` "tuned to the Maida bands ... carried unchanged") that (c) lists as carried fits.
- **napoleonic, 1944**: roots; nothing to stand on.

### 3.13 One thing, one value; fits that say what they were fitted on (as built, 2026-12-11, D3)

D2's lint (§3.12) found the same thing stated differently in packs that do not stand on one
another, restatements of a base, fits carried from battle to battle with only a phrase in a
source text to say so, and the weak numbers. This pass settles the first three and lists the
fourth.

**Provenance keys: `fit_on` and `note`.** Any table may carry them beside `source`; no reader of
values sees them (`rb_data::read::only` allows them, `read::PROVENANCE`), so adding one never
changes a run (only the pack hash):

- `fit_on = ["scenario", ...]` beside a number fitted on those scenarios (`["?"]`: the source
  says fitted or tuned without naming on what; `"trial: ..."`: a trial or a range table, not a
  scenario). It travels with its record through inheritance and doctrine `parent`s like the
  source text; the loader refuses any other form (`inherit::check_fits`); `rb check-pack DIR
  --origins` prints a `fit_on` line per fitted number of the resolved pack (`inherit::fits`).
  Write it whenever a number is moved to meet a band (docs/27 §2: the ledger row says the same).
- `note = "..."` on an entry: a line for the reader. `tools/pack-lint` skips a twin whose note
  says it is "not the same" thing as the other pack's entry of that name (a 1916 AmmoBearer
  carries Lewis pans, a 1944 one BAR magazines).

**The lint's rules** (twins, §3.12 (a)): equipment names compare without case, spaces and
punctuation ("M2 HB" = "M2HB"); a `[defaults.<list>]` record without a value is the unit, grade
and source a pack gives the numbers of its own entries, a statement about its own list and not
a number: not a twin (143 of D2's pairs were these); two defaults of one value that differ only
in grade are not a different number; a twin marked "not the same" is counted apart. (b) keeps a
header restated over the base with its own source text (1863's percussion stoppage and smoke
headers: the provenance of 1863's own weapons). (d) adds the table of what each pack states
against what it takes, by class, and the weak numbers ranked by the bands of the packs that read
them; (e) the fitted numbers: per scenario, those of its pack chain fitted on it; per band marked
`role = "held_out"`, those fitted on its scenario or on another ground of the same battle
(`-real`, `-crisis`, `-lite` ...): then the band is not held out.

**What keeps one value one** (the mechanism chosen). Three, all of them already in the loader:
a base (§3.10) for packs that share an army or a period (the 1973 and 1916 role and load
tables are 1944's: the 1973 recipe of §3.10, A2/A4); the general defaults (§3.11) for a key
stated alike wherever its table exists (four more grenade keys here); and the lint, which fails
to stay quiet when an entry of one name drifts between unrelated packs. Not chosen: a `[take]`
of single entries from a pack that is not one's base (`take.from."1944".weapon = ["M1919A4"]`).
The loader does not allow it (`take` names entries of the base chain only), and it would add a
second inheritance path (a second pack hash in the key, the type-id order across two packs) for
what the lint shows is one real case (the M1919A4 of 1944 and 1973, gone when 1973 stands on
1944): the M1919A4 is made one by stating it alike, and the lint watches it.

**Reconciled** (pairs of D2's 194 differing pairs; with the builders' 1415, 1879, 1940 and 1982
packs, 199 at the start of this pass):

| Class | Pairs | Made one | Marked different | Left (a real difference, sourced) | Unreconciled |
|---|---:|---:|---:|---:|---:|
| weapons (with M2 HB / M2HB) | 2 | 1 (M1919A4: barrel heating in 1973, calibre in 1944) | 1 (M2 HB: M33 ball of 1991, 105/100-round belts, mount) | 0 | 0 |
| `[defaults.weapon]` fields | 133 | 0 | 123 provenance headers (a pack's statement about its own list) | 10 (battle zero, muzzle velocity, report, stoppage, calibre defaults of different arms) | 0 |
| grenade defaults | 4 | 2 (smoke standing throw 30 m, FM 23-30; now a general default) | 2 (frag mass headers) | 0 | 0 |
| tools | 1 | 0 | 1 (Bangalore torpedo: 1916 ammonal pipe, 1944 M1A1) | 0 | 1 (its gap_m 3.0 "as the 1944 M1A1", which says 3.5) |
| loads | 19 | 0 | 0 | 19 (equipment_kg: the kit described differs: armour 1415, light order 1863 and 1916 raiders, 1944 fighting load, napoleonic knapsack, hoplite panoply; `selection.exempt` lists crews where a pack has vehicles) | 0 |
| load roles | 8 | 0 | 8 (Lewis pans, MG 08 belts) | 0 | 0 |
| roles | 6 | 0 | 6 (SquadLeader's rank on the close-order scale) | 0 | 0 |
| physique | 23 | 0 | 0 | 23 (populations, sourced) | 0 |
| doctrine | 4 | 0 | 0 | 4 (owners: 1916 against 1944 German, 1916 British against napoleonic, 1944 and 1943-pacific US against 1991) | 0 |

**Dead restatements** (§3.12 (b)): seven of the nine go (1863 `[defaults.weapon]` cyclic_rpm,
min_interval_s, report_db, tracer_ratio and the three bayonet fields; the 1863 bayonet evidence
moved into the napoleonic source); `rounds_per_stoppage` and `smoke_kg` stay as the 1863 weapons'
own provenance.

**The 1916 pack on 1944** (§3.12's recipe): not done. It would remove the 15 role tables (about
45 lines) and a few identical defaults, and add `[take]` lists for every named list the 1916 pack
fields in its order (weapon, throwable, munition, tool, wire, platform, round, mine, shell_cut,
unit, about 15 lines) and `drop` of the 1944 US doctrine; the German doctrine gains nothing: the
1916 German table already stands on the 1916 British one (`parent = "british"`, 10 keys of its
own), and on `1944:german` it would need its 19 differing keys and a `drop` of five tables
instead. Net about 30 lines of 1,200, against tying every 1916 run to every edit of 1944's role
and default tables. The role tables, the only real gain, are better served by a general role
kind (one table every pack takes unless it states its own), which is a loader change worth a
pass of its own.

### 3.14 Fits that stay with their value; what a pack on a base states (as built, 2026-12-13, D4)

D3's pass (§3.13) ended mid-way; this one lands its last reconciliation and goes on.

**The reconciliation of §3.13, landed** (ledger F4, W1, W2): the smoke grenade's standing throw
is a general default (30 m, FM 23-30; the 1916 pack's 25 m estimate goes); the 1944 small arms
state the calibre of their cartridge (7.62 to 12.7 mm) instead of the pack's 8 mm for all; the
1973 M1919A4 heats as the 1944 one. A behaviour change (29ca99c):
`rb fingerprint` (15 scenarios of the eight built-in packs x 3 seeds, 300 s, RB_WIP=1) against
its parent: at D3's parent 57949f5, 9 of 45 runs differ (lanzerath s1, brecourt s1-3, singling
s1, raid-1916 s1-3, flers-d1-1916 s1); rebased on e91d170 (rbq 6304), 9 of 45 again, not quite
the same runs (lanzerath s3, brecourt s1-3, singling s1-2, raid-1916 s1-3; flers-d1-1916
identical: the commit message of 29ca99c says "the same", read this line instead). Unmoved:
hedgerow, cqb-pair-grenade, drill-wire-bangalore, valley-of-tears (the 1973 M1919A4 does not
fire long enough in 300 s to heat), eagle-troop-73-easting, jungle-patrol-night, maida-1806,
drill-musketry-rain, little-round-top-1863, ridge-open. Panel (D3, 4 runs, 1944, 1916, 1973;
b31bd8c against the change at 13a26b6, the commits between them docs and J1's missile code):
bands met 28 -> 30 of 45 (held out 9 -> 9 of 15): Singling US men incapacitated 20.5 -> 17.0
(into [5, 20]), Kommerscheidt German tanks lost back into [1, 5]; no band left its range; the
raid's raiders lost 0.50 -> 0.45 (band [0, 0.25], still out), Brécourt Germans incapacitated
6.75 -> 8.25 (band [15, 40], still out). Four runs a scenario: within noise but for the sign.

**A fit stays with its value** (rb-data `lib.rs` `unfit_restated`). A doctrine on a parent
merges key by key, and so a record the child states again with a value and a source of its own
(`ap_min_p = { value = 0.55, ..., source = "Soviet gunnery ..." }`) kept the parent's `fit_on`:
the Syrian, the 1991 Iraqi and the 1863 `confederate_march` tables reported the parent's fit for a
number that is theirs. Now a child record with a `value` and no `fit_on` drops the parent's; a
record the child does not write keeps it (a fit travels when it is taken: the 1982 and 1991
doctrines on `1973:israel` read the Valley fit). Test: `inherit::fits_travel_with_their_entry`.

**More fits named** (the grade-T numbers whose source says on what): the Israeli `ap_min_p` 0.65
("fitted to the kill-range and exchange bands", docs/24 §5-6, ledger T1) on `valley-of-tears`;
the Confederate `close_order.ordinary_m_s` 0.6 (the pace measured up the model's slope) on
`little-round-top-1863`, which the 1879 Zulu doctrine takes through `parent = "1863:confederate"`;
the napoleonic `close_order.cover_losses` 0.1 ("tried on hougoumont-1815-wall only") on that
scenario; the 1879 trade musket's dispersion (the Brown Bess's) on Scharnhorst's trials. The
other grade-T numbers without `fit_on` are switches (`params.* "switch on"`), off-values of the
1944 tank tables ("not read while ..."), or a horse's `recovery_k` (napoleonic cavalry.toml:
`["?"]`, as 1863's; left for the file's owner).

**`tools/pack-lint` (f)**: for every pack on a base, the numbers it states (keys with a numeric
value; rosters apart), how many its base, its doctrine's parent or a general default already
says with the same value (restated), how many have no source text (own, entry or the pack's
`[defaults.<list>]` header), and how many a pack it does not stand on states alike (a doctrine,
defaults, params, role or load key: one value in two places). The measure of "each new
encounter becomes simpler":

| Pack | Base | Numbers stated | of which restated | of which unsourced | of which alike in an unrelated pack |
|---|---|---:|---:|---:|---:|
| 1415 | classical | 67 | 0 | 2 | 0 |
| 1811 | napoleonic | 0 | 0 | 0 | 0 |
| 1879 | 1863 | 87 | 1 | 4 | 0 |
| 1904 | 1916 | 0 | 0 | 0 | 0 |
| 1914 | 1916 | 0 | 0 | 0 | 0 |
| 1940 | 1944 | 66 | 0 | 5 | 0 |
| 1944-british | 1944 | 70 | 0 | 4 | 0 |
| 1982 | 1973 | 52 | 0 | 3 | 0 |
| *older packs on a base:* | | | | | |
| 1863 | napoleonic | 210 | 5 | 54 | 16 |
| 1943-pacific | 1944 | 31 | 0 | 4 | 0 |
| 1991 | 1973 | 498 | 3 | 3 | 4 |

The packs built this week state only what is theirs: no number of theirs restates the base, and
none is stated alike by a pack they do not stand on. What is left unsourced is one key: a
weapon's `capacity` (rounds in the magazine, belt or tube), stated bare in every new pack (no
pack's `[defaults.weapon]` carries a provenance header for it); and two doctrine keys (1879
`britain.max_range_m.rifle` 1280, 1943-pacific `japanese.fire_interval_s.rifle`) and the
1943-pacific Type 97's `mass_kg`. 1811, 1904 and 1914 state no number: their armies field the
base's kit and doctrine whole (1904 Japan and Russia, 1914 Russia and Germany with the 1916
German doctrine, the Gewehr 98 and the Stielhandgranate 15; docs/research/three-sectors says
this is deliberate). The restated ones: 1879 `britain.close_order.volley_wait_s` 20 s (the 1863
Union value, stated again with a better source, C against D: kept); 1991 `iraq.tank.shelled_back_m`,
`us.tank.call_armour`, `us.tank.deploy_m` (the 1973 parents' values: the armour owner's);
1863 `confederate.close_order.charge_pace_m` (its parent `union`'s) and the four `physique.trained.vo2max`
figures (napoleonic's, but a physique entry is replaced whole: not removable alone). The 16 of
1863 alike elsewhere are the close-order words of command (1-9) and seven `close_order` keys the
1863 `union` table and the classical `hoplite` state alike: candidates for a general default of
the close-order table (N3's).

### 3.15 An entry like another pack's; defaults of the species and the drill; a load per army; what a new pack must state (as built, 2026-12-13, D5)

D4's table (§3.14) measured what each new pack states. Three of this week's builders then had to
restate numbers they did not mean to state: Beersheba (1917-palestine on 1916) about 70 of its 120,
because `take` reaches only a pack's own base chain and 1916 has no horse, no blade and no cavalry
drill; Lechaeum (390bc on classical) 52 of its 124, the classical armour restated whole only to add
the line saying who wears it; and Lechaeum's peltasts carry the hoplite's 12 kg of bronze, because a
load was per pack. This pass gives each of those one general construct.

**`like`: an entry of any pack, with only what differs written** (rb-data `inherit::expand_likes`).
Any entry of a kind (`[horse.X]`, `[protection.X]`, `[formed.X]`, a `[[weapon]]` by its name, a
`[load.role.X]`) or any table inside a doctrine (`[doctrine.X.cavalry]`) may say

```toml
[horse.waler]
like = "napoleonic:light"          # <pack>:<entry>: any pack, whether or not this one stands on it
mass_kg = { value = 450.0, unit = "kg", grade = "D", source = "..." }   # what differs, nothing else

[protection.aspis]
like = "classical:aspis"           # the base's entry, re-scoped: every number the base's
armies = ["sparta", "athens"]

[formed.lhr4_b]
like = "lhr4_a"                    # <entry>: an entry of this pack's own files, else of its base chain
name = "4th LHR B Sqn"
```

- The entry is the named entry of that pack, resolved (through its own base and doctrine parents), at
  the same path: the same kind; for a table inside a doctrine, the same table of the named doctrine
  (`[doctrine.australia.cavalry] like = "napoleonic:french"` is the French doctrine's `cavalry`).
- Each key the entry writes replaces the named entry's key whole (a record with its own value, unit,
  grade, source and fit; an inline table such as `staff_names`). Every other key is taken with its
  unit, grade, source and `fit_on`. A general default filled into the named pack is not taken: this
  pack's own defaults fill the same key.
- Done before inheritance, in the loader: no reader knows there was a `like`. The named pack's hash
  enters this pack's hash (a change there changes this pack's, as a base's does).
- `rb check-pack --origins` counts what the entry writes as this pack's, and the rest on a line
  `<entry> (keys of <pack>:<name>)` from that pack; `rb doctrine-diff` gives a key of a doctrine table
  written `like` its source pack; `tools/pack-lint` (f) counts the keys written, as stated, and the
  rest as taken, and a key written with the named entry's value as restated.
- Errors, each naming the entry: `horse.w.like = "n:heavy": pack n has no horse.heavy`; `like
  "q:...": pack.toml base: no pack "q" ...`; `an entry cannot be like itself (name the pack:
  "<base>:aspis")`; `no horse.v in this pack or its base 1916`; a chain of more than eight likes.
- `tools/stage-pack` follows `like = "<pack>:..."` as it follows `base` (a three-line change of the
  coordinator's tool: a name with spaces, `"1944:M1 rifle"`, is matched too).

Why `like` and not §3.13's `take.from.<pack>.<kind> = [names]`: the three cases are not whole
entries. The Waler is the napoleonic light horse but for five numbers; the 390 aspis is the classical
aspis but for one line; a squadron is the one beside it but for its name and staff. A `take` across
packs would have taken the eighteen numbers of the horse and still left no way to change four of
them. The type-id order §3.13 worried about does not arise: an entry written `like` another is the
pack's own entry, in its own place.

**General defaults of the species and the drill** (rb-data `defaults.rs`, `KeyDefault` with two new
fields: `fit_on`, carried with the default; `raw`, a value written as is: the codes of the words of
command). Where they live, and why there: §3.11 puts in the general layer a key stated alike
wherever its table exists, with a source that says why it holds in general; the oldest pack that
sources it (napoleonic) would tie every pack to that pack's files and hash and would still need a
`like` in each. So the general layer, with the napoleonic sources moved into it:

| Table | Keys (value, grade) | Restatements removed |
|---|---|---|
| `horse.*` (the species; size, gaits, VO2max and W' stay the breed's) | canter 5.0 m/s D; cp_fraction 0.7 D; recovery_k 15 T (fit_on the two napoleonic cavalry drills); cost_a 0.65 W/kg B; cost_b 2.0 J/kg/m C; cost_c 0.12 D; blown_at 0.85 D; recover_at 0.35 D | napoleonic heavy and light, 1863 union_troop: 24 (1917's Waler: 8 more, now by `like`) |
| `doctrine.*.cavalry` (the drill's keys no source distinguishes; frontage, depth and the trot, gallop, charge and through ranges stay the army's) | officer_ahead 3 m, rally 150 m, rally 120 s, recharge_fatigue 0.3, pursue 60 m, melee 60 s, pistol 8 m, guide cone 0.52 rad, guide gap 10 m, incline 0.46 rad, charge incline 0.25 rad, all D; `words` (walk 21 ... rally 26) | napoleonic French, 1863 Union: 24 |
| `doctrine.*.close_order` (the keys stated alike in every table: D4's list less the keys that differ between armies) | `words` (make_ready 1 ... form 9); word_s 0.8 s D; reform_quiet_s 60 s D; charge_pace_m 0 m D (0: no charge step, a rule off) | napoleonic British (words, reform, charge pace) and French, 1863 Union, classical hoplite (words, word_s, reform): 13 |

Kept because they differ (both sources stand): the napoleonic British `word_s` is B (Dundas 1798) and
stays stated; the 1863 troop horse's trot is D ([Cooke], memory) beside the napoleonic B (Nolan);
1863's `max_charges` 1 against 3; the 1917 Waler's walk 1.8 (CT1912, memory) against the light
horse's 1.7 and its gallop 6.7 against 6.3; the 390 peltasts' `reform_quiet_s` 10 s (XEN 4.5.15);
the 1879 Zulu `charge_pace_m` 600 m (Chard, A); the hoplite's and the Confederates' `charge_pace_m` 0
with their own sources (Thucydides 5.70; Oates). A default changes no number a run reads where a pack
states its own. D4's seven close-order keys alike in the Union and hoplite tables but not in the
napoleonic ones (column gap 2.0 m, quick 1.3 m/s, waver 0.3, charge_m 0) are a coincidence of two
estimates, not a general value: left.

**A table nothing reads is not required.** rb-doctrine `controller_for` gives the close-order
controller to a doctrine with a `close_order` table, and now also to one with only a `cavalry` table:
its riders ride the cavalry drill (as before: a man with a horse, even one down, never reads the
close-order table), and a man on foot of such an army is handed to the open-order soldier (rb-doctrine
`close_order::Formed::foot`). An army of mounted bodies only (Beersheba's Light Horse) states no
close-order table. A formed body on foot still needs one (rb-sim `scenario_formed`: its dressing).

**A load per army** (`[load.army.<army id>]`, rb-sim `physique`; `load.army` a keyed kind of its own
under inheritance, as `load.role`): `equipment_kg` and optionally `approach_kg` for the men of that
army (an ally army of a side included: rb-core `Unit::army`); an army not named carries the pack's
`[load]`, so every pack loads and runs as before. A formed body names its army, so a load per formed
body is a load per army: no second key. For Lechaeum (not applied: it would change the runs of a
held-out scenario; the value is the builder's to source), in `data/eras/390bc/org/` beside the
peltasts' army:

```toml
[load.army.peltasts]
equipment_kg = { value = <the pelta, javelins, a light helmet or none: sourced>, unit = "kg", grade = "D", source = "..." }
```

**Cartridges, stated once** (`[cartridge.<name>]`, a keyed kind; a `[[weapon]]` says
`cartridge = "<name>"` or `"<pack>:<name>"`). The weapon takes every key of the cartridge it does not
write itself (bullet mass, G1 coefficient, calibre), with their unit, grade and source; a weapon keeps
its barrel's own numbers (muzzle velocity, dispersion, report). Done in the loader with `like`: the
named pack's hash enters this pack's; `--origins` shows `<weapon> (keys of <pack>:cartridge.<name>)`.
A cartridge may itself be `like` another pack's and add a key. Applied: 1916 states the .303 Mk VII
and the 7.92 mm S once (each was stated by three and two weapons); 1944-british's three .303 arms
(rifle, Bren, Vickers: the fifth statement) take `1944-british:303 Mk VII`, which is
`like = "1916:303 Mk VII"` plus its nominal calibre 7.7 mm A. The 1916 pack leaves the .303 at its
8 mm for all (`[defaults.weapon] calibre_mm`, a hedge stem's width, docs/12 §7a): one cartridge, two
calibres, both sourced, kept (§3.13's convention is the nominal one; 1916 not moved to it here: it
would change its runs).

**Applied.**
- 1917-palestine (allowed: its builder has finished; scenario and bands untouched, held out): the
  Waler `like = "napoleonic:light"` with its five own numbers (mass, withers, walk, gallop, W'); the
  squadrons B and C `like` the A and B squadrons beside them; the cavalry drill `like =
  "napoleonic:french"` with its five own keys (file, rank, trot, gallop, through); the close-order table
  (25 keys, 9 words) gone. Grades that change in the dump (provenance only): the drill's `charge_m`
  73 m is the French drill's B (1799 Regulations) where 1917 restated it as D "as the napoleonic"
  (its source says no 1917 source was reached).
- 390bc (its builder has finished): the aspis, its lower part, the helmet and the greaves `like =
  "classical:<name>"` with `armies` (52 restated numbers go; the builder's notes on the aspis and the
  pilos moved into the file's comment).
- 1916 `18-pdr HE` `filler_kg = 0.37` (the filling its `burst_db` source already names, D): read only
  by the suppression law (off in every pack) and by the wall-blast rule (no 1916-family scenario turns
  `walls_damage` on).
- Not done, for want of a source: a `grain` material for the mealie bags (docs/36 §10: the law's S for
  grain has none); `capacity` provenance (a bare integer read by `read::int`: a `[defaults.weapon]`
  header for it needs the catalogue reader to accept a record there; the per-weapon sources are the
  builders').

**The measure** (`tools/pack-lint` (f), every pack, before at 1e68a56 with that commit's defaults,
after with this pass; numbers are keys with a numeric value, rosters apart; restated = the base, the
doctrine's parent, the entry a `like` names, or a general default says the same value):

| Pack | Base | Stated | Taken | Restated | Unsourced | Alike |
|---|---|---|---|---|---|---|
| 1415 | classical | 67 | 551 | 0 | 2 | 0 |
| 1811 | napoleonic | 0 | 680 → 692 | 0 | 0 | 0 |
| 1863 | napoleonic | 210 → 173 | 101 → 145 | 5 | 54 → 39 | 38 → 4 |
| 1879 | 1863 | 87 | 1039 | 1 | 4 | 0 |
| 1904 | 1916 | 0 | 589 → 594 | 0 | 0 | 0 |
| 1914 | 1916 | 0 | 589 → 594 | 0 | 0 | 0 |
| 1916 | - | 340 → 335 | 11 | 3 | 41 → 42 (`filler_kg`: its source in a comment) | 27 |
| 1917-palestine | 1916 | 110 → 19 | 745 → 794 | 0 | 15 → 0 | 53 → 0 |
| 1940 | 1944 | 66 | 432 | 0 | 5 | 0 |
| 1943-pacific | 1944 | 31 | 217 | 0 | 4 | 0 |
| 1944 | - | 2120 | 11 | 15 | 89 | 111 |
| 1944-british | 1944 | 92 → 84 | 3345 → 3353 | 0 | 6 | 0 |
| 1973 | - | 954 | 11 | 1 | 68 | 109 |
| 1982 | 1973 | 52 | 434 | 0 | 3 | 0 |
| 1991 | 1973 | 498 | 427 | 3 | 3 | 4 |
| 390bc | classical | 73 → 57 | 517 → 533 | 16 → 0 | 4 | 6 |
| classical | - | 139 → 128 | 0 → 3 | 0 → 1 | 51 → 42 | 44 → 32 |
| napoleonic | - | 303 → 248 | 0 → 53 | 0 → 1 | 54 → 30 | 108 → 35 |
| all | | 5142 → 4919 | 9699 → 9894 | 44 → 30 | 403 → 341 | 500 → 328 |

1917-palestine states 19 numbers of its own (its builder's estimate was 25): the Waler's five, the
cavalry drill's five, the hand bayonet's four, the first squadron's four and its mount's one (the
other five squadrons state none: `like` the first); the 794 others are taken.
390bc's 16 restated are gone (52 numbers in check-pack's count, which counts units and grades'
records too). The roots' restated 0 → 1 is the counting of general defaults at `*` paths, new in
the lint: the napoleonic British `word_s` (B, Dundas) and the hoplite `charge_pace_m` (Thucydides
5.70) state the default's value with sources of their own, kept. Stated numbers in all packs
5142 → 4919; alike 500 → 328.

**What a new pack must state (ten minutes).** The smallest pack that loads is 1811's `pack.toml`
(20 lines, 0 numbers): `id`, `title`, `version`, `base`, `sides`, one `[army.<side>]` each naming its
doctrine, and `[take]`/`[drop]` of what it does not field. Then, in order:

1. **Stand on the nearest pack** (`base`, §3.10): the one whose weapons, roles and doctrine your armies
   share most. `python3 -I tools/new-pack data/eras/<id> --base <pack> --sides a,b` writes the skeleton.
2. **Armies** (`[army.<id>]`): name, doctrine, grenade and smoke (or none). Never inherited.
3. **Doctrine per army**: `parent = "<base>:<doctrine>"` and only the keys your sources give otherwise
   (`rb doctrine-diff` shows what you take). Close order: a table only if a body fights on foot in
   ranks; `words`, `word_s`, `reform_quiet_s`, `charge_pace_m` are defaults. Cavalry: write
   `like = "napoleonic:french"` and your frontage, depth and ranges.
4. **Equipment your armies field that the chain lacks**: a weapon, horse, blade, protection or formed
   body of any other pack is `like = "<pack>:<name>"` plus what differs (a horse: its size and gaits;
   the species' physiology is a default). Re-scoping a taken entry (who wears it) is `like` plus
   `armies`.
5. **Cartridges**: a weapon names its `cartridge` (`"<pack>:<name>"` for another pack's) and states
   only its barrel's numbers; a cartridge new to the catalogue is one `[cartridge.<name>]`.
6. **Loads**: `[load]` only if your men's kit differs from the base's; `[load.army.<id>]` for an army
   that carries another load.
7. **Every number you write**: value, unit, grade, source; `fit_on` if it was fitted; a ledger row.
8. **What is the scenario's, not the pack's**: a unit with no establishment (Merville's parachute
   parties that night, made up of whoever landed) is stated man by man in the scenario file; an
   organisation table (`org/`) is for a body the sources give an establishment for. The pack states
   what holds for every encounter of its armies; one night's improvisation is the encounter's.
9. **Check**: `rb check-pack data/eras/<id>` (states / takes), `--origins` (from where), and
   `python3 -I tools/pack-lint --pack <id>` (f): restated should be 0; what is unsourced is yours.

## 4. Migration plan

Each step must leave `rb batch --scenario all --runs 8` identical (apart from the build hash, timing and thread ids) and all tests passing, unless the step says otherwise. Steps 0–6 are pure refactors; 7–9 change interfaces with 1944 weights equal to today's; 10–12 add mechanisms.

### Step 0 (done 2026-12-08): stoppage rate and cartridge mass into `WeaponType`

- `core/src/data.rs`: `WeaponType` gains `stoppage_per_round: Param` (1/round) and `cartridge_kg: Param` (kg).
- `sim/src/era1944.rs`: the catalogue sets them:
  - default 1/3000 per round and 0.025 kg, both grade D;
  - a `stoppage(wt, rounds_per_stoppage)` helper gives the BAR 1/1500, the MG 42 1/2000 and the MP 40 1/1000.

  The name-matching `stoppage_per_round(name)` is removed.
- `sim/src/kernel.rs:867, :876`: the stoppage draw and the load decrement read the weapon type. The `use crate::era1944` in the kernel is gone.
- `sim/src/scenario.rs:72, :82`: the initial carried load uses `cartridge_kg`.
- Test fixtures in `effects/src/tests.rs` and `senses/src/tests.rs` get the two fields.

Verified:
- `rb batch --scenario all --runs 8` before and after differ only in the build hash, CPU-time lines and a thread id;
- `cargo test --release` all pass.

(The batch ends with a panic at `harness/src/main.rs:148`, `partial_cmp(..).unwrap()` on a NaN in some scenario after `relay`. It is the same before and after, and not part of this work.)

### Step 1 (done 2026-12-08): remove side-coded and duplicated munition data

Goal: no munition fact in kernel or doctrine literals; nothing keyed on side index.

Done:
- `core/src/data.rs`: `ThrowableType { name, kind: ThrowableKind::{Frag, Smoke(SmokeKind)}, mass_kg, throw_s, fuse_s, max_range_standing_m, max_range_prone_m, burst_db, danger_radius_m }` (all `Param`s), `ThrowableTypeId`, `Catalogue.throwables` with `throwable(id)` and `find_throwable(name)`.
- `core/src/person.rs`: `Kit.grenade_type` and `Kit.smoke_type` (`Option<ThrowableTypeId>`). A man is issued a type even when he carries none: it is what he knows of the item.
- `core/src/control.rs`: `SelfView.grenade_fuse_s` (throw plus fuse, from the start of the throw to the burst) and `SelfView.grenade_danger_m`, from his own grenade type (P3 holds); 0 if he has none.
- `sim/src/era1944.rs` (`throwables()`): Mk II and M24 (throw 1.5 s, fuse 3.5 s after it, range 33/18 m, burst 165 dB, mass 0.6 kg, danger radius = rb-effects `FRAG_RADIUS`), M8 HC and Nb.Hgr. 39 smoke (range 30/15 m, throw 1.5 s, fuse 0). `throwables_of(side)` names the types a side is issued.
- `sim/src/scenario.rs` (`Builder::person`): sets both types from `throwables_of(side)`; the grenade mass in the carried load reads the type (was a `0.6` literal). The side choice is now in the force table, until step 5 makes it data.
- `sim/src/kernel.rs`: the grenade and smoke throw ranges, throw time and fuse, the danger radius of the throw check, the smoke kind and the burst level all read the type. `PendingGrenade` carries its type for the burst.
- `doctrine/src/individual.rs`: `GRENADE_FUSE_S` and `GRENADE_DANGER_M` are gone; the grenade warning, grenade caution, throw checks and `throw_clearance` read `obs.me`. The doctrine throw distances moved to `DoctrineParams` in step 2.

Not done here: rb-effects keeps its own throw model (`GRENADE_MAX_RANGE` 35 m with posture factors, the landing error) and the fragment data (`FRAG_*`, E8). They are the physics of one ~0.6 kg grenade and move into the throwable entry with the generic weapon model (§3.2). The 1944 entries take `FRAG_RADIUS` itself for their danger radius, so the figure has one source. The kernel's refusal limits (33/18 m) and effects' physical limit (35 m × posture factor) are still different numbers for different things.

Byte-identity: every value is the same literal, and the kernel's grenade RNG draws are unchanged. `GRENADE_FUSE_S` (5.0) equals `throw_s + fuse_s` (1.5 + 3.5) exactly in binary, and the kernel still sums `t + throw_s + fuse_s` left to right.

### Step 2 (done 2026-12-08): `DoctrineParams` replaces `match self.era`

Done:
- `doctrine/src/lib.rs`: `DoctrineParams` with the fields of §3.5 needed today: `open_range_m: [(f64, f64); 7]` (attacking, defending; indexed by `WeaponClass` declaration order, which is `stats::class_ix` order), `max_range_m`, `fire_interval_s: [(f64, f64); 7]`, `burst: [(u32, u32); 7]`, `support_standoff_m`, `squad_frontage_m`, `base_displace_m`, `scouts_lead`, `scout_team` (US Able: scouts are a team of their own; was `(Us1944, Scout)` in `team_of`), `react_range_m` (D8), `leader_place: LeaderPlace::{Behind(m), AheadOfFront(m)}` (D9), `gunner_slot: Vec<(Billet, GunnerSlot::{CentrePlus1, Last})>` (D10), `prone_throw_m`, `standing_throw_m`, `entry_throw_m` (D12), `signal_latency_s` and `interval_kept` triples (D20). `open_range_m`, `max_range_m`, `fire_interval_s`, `burst` (same `rng.below` draw), `signal_latency`, `interval_kept` and `team_of` are methods over the tables.
- `enum Doctrine` is gone (point 4 of the plan done at once): `Soldier::new`, `controller_for` and `explaining_controller_for` take `Arc<DoctrineParams>`; `Individual`, `SquadLeaderDrill` and `PlatoonLeaderPlan` hold it as `doc`.
- The three inline matches (`squad.rs` `enemy_in_sight`, `platoon.rs` `movement_place`, `individual.rs` `line_slot`) read `react_range_m`, `leader_place` and `gunner_slot`.
- `sim/src/era1944/doctrine.rs`: `us()` and `german()`, with the comments and sources that were beside the match arms. `sim/src/lib.rs` (`default_controllers`) builds one `Arc` per side and still picks it by side (M2) until the scenario names it.
- rb-doctrine's tests include the same file by `#[path]` (with `extern crate self as rb_doctrine` under `cfg(test)`), so the test fixtures are the real 1944 tables, not a copy. Step 4 replaces this with the pack file.

### Step 3 (done 2026-12-08): billet capability tags

Done: `core/src/org.rs`: `BilletTraits { leader_echelon: Option<Echelon>, assistant_leader, hq, crew_number: Option<u8>, assistant_to: Option<Billet>, fire_weight: u8, messenger, medic, scout, file_closer, rank }` and `Billet::traits()`, the one table that names the 1944 billets. `is_leader`, `crew_served` and `rank` derive from it. Moved to tags:
- D2 `team_of`: `hq` → Hq, `scout` and the doctrine's `scout_team` → Scouts, any crew number → Base, else Manoeuvre;
- D18 `gunner_billet`: `assistant_to`; the assistant's and the ammunition bearer's places by the gun: `crew_number == 1` or not;
- D22 `fire_power`: `fire_weight` (MG 2, BAR 1);
- D23 `squad_lagging`: scouts and gun numbers (`assistant_to`) are not counted;
- platoon HQ stations in `individual.rs` (platoon sergeant, guide, medic, messenger): `assistant_leader`, `file_closer`, `medic`, `messenger`; the scout leading the squad: `scout`; buddy aid by the medic: `medic`;
- the messenger layer in `doctrine/src/lib.rs` and the kernel's messengers (`billet_view`, the runner channel in `say`): `messenger`;
- E12 `effects/src/body.rs`: `medic`;
- the drill measures in `sim/src/drills.rs`: `scout`, `crew_served`.

Differences from the plan: `crew_of: Option<RoleSet>` became `crew_number` plus `assistant_to`, since there is no `RoleSet` yet and doctrine needs the crew position (gunner, assistant, ammunition bearer). `assistant_leader`, `hq`, `fire_weight`, `file_closer` and `rank` were added because the code asked those questions. `DoctrineParams.gunner_slot` stays keyed by billet: it is a doctrine table (a `RoleId` key once step 5 lands), not a `match`.

Byte-identity check for steps 1–3: `rb batch --scenario all --runs 8` and `rb run --log --limit 600` on all 29 scenarios (registry, close-combat exercises and drills), seeds 1–3, give identical output after each step (build id, CPU time and speed lines filtered); `cargo test --release` passes.

Still naming 1944 things after step 3 (as of step 6, see the list at the end of step 6).

### Step 4 (done 2026-12-08): `rb-data` loader and the 1944 weapons file

Done:
- New crate `crates/data` (`rb-data`, depends on rb-core only):
  - `toml.rs`: a hand-written parser for the TOML subset the packs use (comments; `[table]` and `[[array]]` headers with bare or quoted keys; dotted keys; basic and literal one-line strings; integers and floats; booleans; arrays over several lines; inline tables). No multi-line strings, dates, `inf`/`nan` or non-decimal integers. Numbers keep their text and parse with `str::parse::<f64>`, so a decimal in a pack is the `f64` of the same Rust literal. Tables keep key order. Duplicate keys and reopened tables are errors with a line number.
  - `Pack`: every file's top-level keys merged into one root (a key may not be defined in two files; arrays of tables append), the FNV-1a 64 hash over each file's path and bytes in path order, and `[doctrine.<id>]` tables with their `parent` chain resolved (tables merge key by key, arrays replace).
  - `read::param`: a `Param` from `{ value, unit, grade, source }` or a bare number completed from `[defaults.<list>]`; `{ param = "NAME" }` names a model parameter (resolved by the caller: rb-sim looks up `rb_effects::params::all()`). A value without unit, grade or source is a load error.
  - `catalogue::catalogue`: `[[weapon]]` and `[[throwable]]` in list order (the order is the type id). `rounds_per_stoppage` is stored and `stoppage_per_round = 1.0 / x` derived, as in Rust.
  - Built-in packs embedded with `include_str!` (`rb_data::builtin("1944")`, parsed once); `load_dir` reads a pack directory.
- `data/eras/1944/`: `pack.toml`, `weapons.toml` (eight weapons, four throwables, the stoppage figures; the danger radius names `FRAG_RADIUS`), `doctrine/us.toml` and `doctrine/german.toml` (`DoctrineParams` with unit, grade and source per value or per weapon-class table; signal plans; German inherits from US and overrides).
- `DoctrineParams::from_pack` in rb-doctrine (`doctrine/src/pack.rs`). rb-doctrine's tests read the built-in pack; the `#[path]` include and `extern crate self` are gone.
- `sim/src/era1944.rs` and `era1944/doctrine.rs` are deleted. `sim/src/pack.rs` loads the pack in use once per process (`pack::current()`; `pack::select` for `rb --pack DIR`) and checks it: every army's doctrine and grenades, every weapon an organisation table names. Scenario builders call `pack::catalogue()` and `pack::current().signals(side)`.
- The run header reads `# build <id> · pack 1944 <hash>` (one line, as before), and replay `meta` gains `pack` and `pack_hash`. The harness `build.rs` reruns when `data/` changes.
- Verified (temporary test, then removed): the loaded catalogue, both `DoctrineParams`, both signal plans, the grenade issue and the role table print the same `Debug` text as the old Rust tables, sources included (`Debug` of an `f64` round-trips, so equal text is equal bits).

### Step 5 (done 2026-12-08): organisation tables to data

Done:
- `org/roles.toml`: the capability tags of every role (`BilletTraits`), by role id (the `Billet` variant name). rb-core keeps the `BilletTraits` struct; `Billet::traits()` reads the table the pack installs (`install_role_traits`, a process-wide `OnceLock`: one role table per process; a test fixture installs the built-in one with `rb_data::install_roles(None)`). `Billet::ALL`, `name` and `from_name` give role ids.
- `pack.toml` `sides = ["us", "german"]`: the army of each scenario side. `org/us.toml` and `org/german.toml`: `[army.<id>]` (doctrine, hand and smoke grenade types) and `[unit.us_platoon]`, `[unit.german_platoon]` (HQ placement and roster, squad names, spacing or frontage share, formation, placing interval, jitter sd, grenades, members with `unless`/`only` variant flags for `--no-bar` and `--no-mg`).
- `default_controllers` takes each man's doctrine from his side's army; `Builder::person` takes his grenade types from it (`era1944::throwables_of` is gone).
- `scenario::us_platoon` and `german_platoon` became one `build_unit(b, "<table>", centre, facing, frontage, cfg)`; the drills' lone squad is the first squad of the same table (`drills::lone_squad`). Members are visited in the old order with the same jitter draws, so the RNG sequence of `Builder::person` is unchanged; `ScenarioConfig::quality(side)` and `variant(flag)` map the side and the flags.

### Step 6 (done 2026-12-08): validation bands to data

Done: `data/eras/1944/validation.toml` holds every band of `rb validate` (metric id, label as printed, limits, source, grade, scenario for the per-scenario bands, metric arguments: regions for the wound shares, `range_m` for the hit-range shares) and the ORO-T-160 Ph table (`[oro_ph]`, with its 50 yd bin checked against `stats::RANGE_BIN_M`). `crates/harness/src/validate.rs` is the metric registry; unknown metrics, regions or scenarios are errors. Output identical.

Byte-identity check for steps 4–6: reference = HEAD plus the effects-agent's uncommitted changes; each step built from the same tree with that step's changes on top. `rb run --log --limit 600` on all 29 scenarios × seeds 1–3, `rb batch --scenario all --runs 8` and `rb validate --runs 4` (89 outputs) are identical after each step, with the `# build` line (build id and pack hash), CPU-time and speed lines filtered. `cargo test --release` passes apart from `effects::tests::a_grenade_in_the_trench_is_deadly_and_one_outside_mostly_not`, which fails the same way on the reference tree (the effects agent's work in progress).

Still naming 1944 things after step 6:
- `Billet` itself: the role ids are still a closed Rust enum (16 variants), so a pack can give them new traits but not add a role. `kind()` names in `doctrine/src/lib.rs` and `Billet::Rifleman` as the role assumed for an unknown member (`individual.rs` `roles`) remain. A `RoleId` from the pack is the next step for roles.
- `WeaponClass` matches in doctrine, senses and stats (steps 8 and later); the doctrine tables are keyed by class.
- Side constants `US`, `GER`, side names in `empty_world`, `ScenarioConfig`'s `us_*`/`ger_*` fields and the variant-flag names; vignettes and close-combat exercises still build their own rosters in Rust (they are scenario-specific forces, M15).
- Effects parameters (grenade physics, wound tables) are still rb-effects constants (step 10); the pack names `FRAG_RADIUS` rather than copying it.
- `stats::RANGE_BIN_M` and the 183 m in the per-scenario line of `rb validate` are still Rust.

### Step 7: threat cues

Replace `supersonic: bool` in `Stimulus::NearMiss`, `Percept::NearMiss` and `RoundOutcome.near` with `ThreatCue::{Crack, Pass, Strike}`. Senses weights per kind: Crack 1.0, Pass and Strike `NM_SUBSONIC`. Byte-identical. This touches senses (`integrate.rs`, `lib.rs`), so it must be coordinated with the scale work there.

### Step 8: weapon signatures and recognition per weapon type

`SIGNATURE_*`, `CLASS_SIGHT_*` and `CUE_FIRE_*` (S2, S3, S7, S11) become `Signature` fields on `WeaponType`, with 1944 values equal to the class constants. `WeaponClass` is still present but no longer matched in senses.

### Step 9: channels as instruments

`Channel::Whistle` becomes `Channel::Instrument(WHISTLE)`, and `HandSignal` becomes `Visual(HAND)`, with today's comms parameters as their data. Byte-identical.

### Step 10: drag law and mechanism per projectile; wound tables by mechanism to data

- `Drag::G1` for every 1944 weapon (identical). Add `Drag::Sphere` with a unit test against a published round-ball table.
- `medical.toml` holds the AIS, bleeding and incapacitation tables.
- Blade and Blunt tables are added (grade D, Towton- and Visby-shaped). They have no effect on 1944, which has no such hits.

### Step 11: controller policies

Add `CoverPolicy`, `FireControl` and `AdvanceScheme`, with 1944 values `SeekCover`, `Individual` and `Rushes`. They are the current code paths, moved behind the switch. Byte-identical for 1944. New paths (`HoldRanks`, `Volley`, `InStep`) come with their own exercises in `rb cqb`-style test beds before any pack uses them.

### Step 12: the second pack

The Napoleonic line (§2.2):
- `Kit` becomes item lots (C10) as far as the musket, bayonet and cartridge box need;
- formation defs with close order;
- drums;
- a black-powder smoke source;
- round-ball drag;
- `Closing` threat cues;
- cavalry mounts.

Then validation bands from Hughes and Scharnhorst, and Maida as the vignette.

Order and size: steps 1–3 (done) were each about a day and independent of the scale work, except for the `SelfView` field in step 1, which touches `core/control.rs`. Steps 4–6 (done) built the loader. Steps 7–9 touch senses and comms and should wait for the scale agent's current round. Steps 10–12 are the M3 milestone.

### The 1916 pack and the raid (as built, 2026-12-08)

`data/eras/1916/` is the second built-in pack: British and German infantry on the Western Front, 1915–16, at the scale of a trench raid (§2.1). Sources and grades are in the files (`pack.toml` lists the main sources; "verified" means read on the page named, "secondary" means read in an encyclopedia or secondary work).

- **Weapons.** SMLE Mk III, Gewehr 98, Lewis gun, MG 08, Webley Mk VI revolver, Pistole 08: bullet, velocity, capacity, rate and mass grade C (Wikipedia, secondary); BC, dispersion, intervals and stoppage rates grade D, as in the 1944 pack. No tracer.
- **Grenades.** Mills No. 5: 0.765 kg (C), a 5 s fuse (B, verified: *The Training and Employment of Bombers*, Sept 1916, App. III; the 4 s fuse dates from 1940), throw 32 m (B). Stielhandgranate 15: 0.82 kg (C), fuse 4.5 s and throw 32 m (D). The fragment physics are the 1944 grenade's (rb-effects constants, step 10).
- **Munitions.** `[[munition]]` "18-pdr HE": shell 8.4 kg (C); fragment data (count, mass, speed, radius) and burst level all D. This is the area-fire munition.
- **Organisation.** `raid_party`: a commander's party of 5 (officer with a revolver, sergeant, 2 runners, medic) and four bombing squads of 1 NCO and 8 men (B, verified in the same pamphlet: 2 throwers, 2 carriers, 2 bayonet men, spare men; throwers and carriers carry 10 bombs each, B). Members may override their group's grenade load (`grenades = N`). `trench_platoon`: a German Zug of 28 in 3 Gruppen (D). The covering party (2 NCOs, a Lewis team, riflemen) and the MG 08 crew are built in the scenario.
- **Doctrine.** Short night ranges for opening fire (Dawkins 1916: fire "within 30 yards" at night), bombing distances (`standing_throw_m` 30 m, B), and whistle codes (British: 1 open fire, 2 advance, 3 fall back; German: 1 open fire, 5 fall back), all D except where noted.
- **Bands** (`validation.toml`, scenario raid-1916, after the Petite Douve raid of Nov 1915, wide): runs ending with the party back out ≥ 0.5 (D); prisoners per raid 1–15 (C; Petite Douve took 12); share of raiders lost ≤ 0.25 (D).

Generic mechanisms added for it. All of them are empty, and skipped, in the 1944 scenarios, which therefore stay byte-identical:

- **Obstacles** (rb-core `Terrain::obstacles`, `Obstacle`): a belt (a segment with a depth) that does not block sight or fire, with gaps (cut lanes). A man inside it outside a gap moves at no more than `pass_speed_mps` (picking through the wire). A man routes through the nearest gap (`Terrain::obstacle_detour`, called by the individual's move). `Terrain::cut_obstacles` cuts a gap: a shell burst cuts one `wire_gap_m` wide. Hand cutting (a timed act) is not built.
- **Area fire** (rb-core `World::fires`, `AreaFire`; rb-sim kernel `area_fire`): scheduled fire by an off-map battery on a line from `start` to `end`, at a given number of rounds a minute (Poisson), with Gaussian error along and across the line, resolved by the fragment code with the munition's `FragSpec` (rb-effects `detonate_with`, `BallisticsModel::shell`). It makes a sound, a blast stimulus and a `Detonation` event, and is attributed to the man whose fire plan it is. A box barrage is a set of such lines. Its hits are counted apart (`Stats::area_rounds`, `area_hits`). Time of flight, fuses, shrapnel and calls for fire are not built.
- **Light** (rb-core `World::light`: `ambient` level and `flares`, each a point light with a radius and a burn time; `Light::at`): rb-senses reads the light on the target. The search term is taken at range r / L, and is nil where r / L exceeds `MAX_VISUAL_RANGE` (1200 m); the near-field term is taken at r / √L. A firing man counts as lit (`LIGHT_FLASH`). Cue ranges scale with L. Reference levels, set so that 1200 m × L is the distance at which a standing man is still seen: `LIGHT_DARK_NIGHT` 0.04 (~50 m) and `LIGHT_MOON` 0.125 (~150 m) (D). Flares can be placed by a scenario, but no one fires them yet (no act).
- **Raid outcome** (`scenario::Kind::Raid`, `Outcome::Withdrew`): after the last timetabled order is due, the raid ends when no able raider is within `RAID_CLEAR_M` (120 m) of the objective. Prisoners are counted from `Event::Surrendered` (`SideSummary::surrendered`).
- **Timetabled withdrawal signal**: a platoon leader with a `Withdraw` order triggered `AtTime` blows his signal plan's fall-back code when it falls due (rb-doctrine `platoon`). Squads briefed with `Withdraw` on `OnCode(code)` go back.

**raid-1916** (rb-sim `raid1916.rs`) is an exercise on the Petite Douve pattern, not a reconstruction. Night (dark), two lanes cut through the German wire, a minute of 18-pounder fire on the raided stretch, then a box on its flanks and the support line; four bombing squads go in through the gaps at ZERO and bomb along the trench (the clearing drill); a covering party with a Lewis gun is out on the flank; withdrawal by whistle at ZERO + 15 min.

Missing for a fuller 1916 simulation:
- dugouts, where most of a night garrison sat (bombed in them, or emerging);
- escorting prisoners and carrying back the wounded;
- melee: bayonets, clubs and knives have no strike mechanism yet (the Napoleonic work adds `bayonet_*` fields);
- flares fired by the sentries, German SOS fire on no man's land, machine guns firing on fixed lines at night;
- the field telephone, rockets as signals;
- cutting wire by hand;
- rifle grenades, trench mortars, shrapnel;
- sentry alertness;
- a 1916 `RoleId` set (the 1944 billets are reused);
- 1916 wound-agent shares as a band (Mitchell & Smith 1931).
