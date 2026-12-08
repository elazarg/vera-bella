# Combined arms and the entity model: architecture review (read-only)

## 0. What the entity model is today

- **The only simulated actor is `Person`** (core/src/person.rs:105). `World` (core/src/world.rs:214) holds `persons: Vec<Person>`, `units`, plus some side lists: `thrown`, `smoke`, `fires: Vec<AreaFire>`, `light`. `PersonId` is the index into `persons`. The kernel indexes it directly 34 times (sim/src/kernel.rs), senses 18, effects/body 10. RNG streams are keyed by `who.0` and tick (e.g. kernel.rs `fire`: `[BALLISTICS, tick, who]`).
- **Everything is a field on Person (AoS):**
  - Weapon: `kit.weapon: Option<WeaponState{ty, loaded, spare, stoppage}>` (person.rs:53). That is one weapon. Ammunition is two integers, not items.
  - Grenades and smoke are `u32` counts. `carried_kg` is a single scalar (person.rs:63).
  - Posture is a 3-value enum with hard-coded heights (person.rs:10-17).
  - Movement: `pos: V2`, `vel`, `move_to`, `pace`. There is no z coordinate: height comes from `World::body_base` (world.rs:250, ground or excavation floor).
  - Damage: `body: Body` (wounds by region, `Capacities`). `Mechanism` is {Bullet, Fragment, Blunt, Blade} (body.rs:13).
  - Physiology: `Physio{mass, energy_kj, fatigue}` only. There is no hydration, food or sleep.
  - Perception: `belief: Belief` per person. Vision runs over persons only (senses `Tgt`, lib.rs:60). A target's silhouette comes from its posture.
- **Catalogue** (data.rs:163) holds `weapons` (cartridge-firearm schema plus `WeaponExtra`) and `throwables`. `Munition` (data.rs:197) is a burst only: FragSpec and wire_gap. There is no item, lot, container, vehicle, structure or animal type.
- **Org:** `Billet` is a **closed 16-variant enum** (org.rs:6) with `ROLE_TRAITS: [BilletTraits;16]` (org.rs:43). The traits are installed process-wide from the pack's roles.toml, and every role must be listed. "Crew" is `crew_number`/`assistant_to` on a billet. The MG crew is only a placement rule (doctrine individual.rs:1280-1304): the gun is the gunner's personal `kit.weapon`.
  - Ammo bearers carry nothing transferable. No code ever increments `spare`.
  - Nobody can pick up a fallen gunner's MG.
- **Orders and fire missions:**
  - `Act` (control.rs:111) has 17 verbs.
  - Messages travel by `Channel{Voice, Whistle, HandSignal, Runner}` (c2.rs:139), a closed set with no wire or radio.
  - `Task` (c2.rs:7) has 8 infantry tasks. `Report` has no call-for-fire.
  - `AreaFire` (world.rs:166) is a **timetable** fixed at scenario build. `by` is an officer used for attribution only, with no message, observer or adjustment. The kernel resolves it each tick (kernel.rs:1206): Poisson rounds that burst instantly, with no time of flight and no sound of the gun.
- **Terrain mutability:** `Terrain` (terrain.rs:213) is mostly static:
  - Heightmap and vegetation rasters.
  - `walls: Vec<Wall{a,b,height,thickness,material}>` with Material {Stone, Brick, Earth, Timber, Hedge}.
  - `excavations`, and `obstacles` (wire belts with `gaps`).
  - Runtime mutation exists only as `cut_obstacles` (terrain.rs:340, a shell cuts wire). `cut_gaps` (terrain.rs:631) runs at setup only, and `wall_grid` needs `index_walls()` after any wall edit (wallgrid.rs:8-11).
  - Senses invalidates its n×n sight cache **by wall count** (senses/lib.rs:1123). A breach that keeps the count, a new excavation or a lowered wall would silently use stale sight lines.
- **Walls do not block movement.** `Sim::movement` (kernel.rs:1089) checks slope, vegetation, load and obstacle belts, but never walls. A man walks through a stone wall or a hedge. Castles, gates, bocage and vehicles all need this fixed.
- **`Observation::map: &Terrain` is ground truth** (control.rs, "M1: everyone has the map"). Once terrain mutates (mines, breaches, new wire, demolished bridge), this leaks truth to controllers and breaks P3.
- **Penetration** is a linear energy law: `stop_thickness_m(material) * E / E_ref` (ballistics.rs:532). It has no calibre, sectional density, obliquity or plate law.
- **Hit candidates** are every person near the ray (`build_cands`, ballistics.rs:297). It has no notion of being inside something.
- **Fidelity:** `Unit.fidelity` is Entity or Element (org.rs:88). An Element carries its members rigidly (sim/fidelity.rs), which is already a "carrier moves passengers" mechanism, applied at unit level.
- **Bit-identity precedent:** `fires`, `obstacles`, `excavations`, `light` and `blank_fire` are all "empty/default ⇒ exactly the old behaviour", with each path gated on `is_empty()`. `rb fingerprint` (harness/devtools.rs:187) checks byte identity. New subsystems should follow the same pattern, with **new RNG tags**, and must **not add persons to 1944 scenarios** (that would shift indices and therefore streams).

## 1. ECS or extend structs? Recommendation: extend, with typed arenas and occupancy links. No ECS.

Why, from the code:
- **Few entity kinds with different physics.** Persons, platforms (vehicle, gun, horse, boat), item lots, structures and projectiles each have a dedicated hot loop. Generic component queries would buy little.
- **Hand-made SoA already exists where it matters.** senses/pairs.rs builds SoA snapshots of persons each step. The `loose` index list (kernel.rs) and `Schedule` are the performance layer. An ECS would duplicate it and threaten the bit-identical iteration orders those files depend on ("candidates always ascending person index … identical bit for bit").
- **PersonId-as-index runs through every crate.** It is used in RNG keys, `ContactKey(k)` (kernel `fire` treats `k < persons.len()` as a person), comms receivers and stats. Migrating to ECS handles touches everything, and the migration itself could not stay bit-identical.
- **P8 ports already give swap-ability per subsystem.** The refinement tree of docs/01 §13a is a composition of records, not an archetype store.

What to do instead:
- Add arenas `World::platforms: Vec<Platform>`, `World::lots: Vec<ItemLot>` and `Terrain::structures: Vec<Structure>`, each with its own Id type.
- Add **link fields** on Person: `aboard: Option<(PlatformId, SlotIx)>`, `holding: Option<LotId>`, `carrying_body: Option<PersonId>`.
- Use sparse side tables only for rare data, e.g. `Vec<Option<Mount>>`.
- Use a unified `Target` enum `{Person(PersonId), Platform(PlatformId), Structure(StructId, section)}` where effects and senses need it. Keep `ContactKey` opaque: allocate platform keys at `persons.len() + id`, or via a high bit. Never reuse person keys.

## 2. Capability by capability

### 2.1 Vehicles (tanks, trucks): crews, hull and turret, armour, vision blocks, radios

**Exists:**
- Persons and posture.
- An MG crew as a placement rule.
- The `Material` penetration law.
- docs/01 §5 promises "components with functional states; crew are persons".

**Missing:** everything else.
- No platform, slots or mobility model.
- No armour law, behind-armour effects or component kills.
- No eye positions decoupled from posture.
- No limited field of view (`watch` exists as a sector, person.rs).
- No radio.
- No vehicle silhouette for senses.
- No collision or wall blocking.

**Minimal design:**
- `Platform { id, ty: PlatformTypeId, side, pos: V2, heading, turret_az, vel, mobility_state, components: Vec<ComponentState>, slots: Vec<Slot{role, occupant: Option<PersonId>, eye_offset: V3, view: Vec<ViewPort{az, half_width, magnification}>, can_operate: Vec<WeaponMountIx>}>, mounts: Vec<WeaponMount{weapon: WeaponTypeId, loaded, stowed_lot, stoppage, on_turret}>, fuel_l, body: Option<Body> /*animals*/ }`
- `PlatformType` in the catalogue:
  - hull and turret boxes (length, width, height);
  - an armour plate list per face: (thickness_mm, obliquity, material, which component it guards);
  - a component list with positions (engine, track, gun, ammo stowage, radio, fuel);
  - mobility (power, mass, ground pressure, max speed per surface).
- **Crew are Persons** with `aboard`. Their acts route through the platform:
  - `Act::Move` by the driver slot moves the platform.
  - `Act::Fire` by the gunner slot fires the mount.
  - The commander's `Say` on `Channel::Radio(net)` or the intercom.
  - Add `Act::Board{platform, slot}`, `Act::Dismount`, `Act::Hatch(open)`.
- `World::body_base(p)` (world.rs:250) and `exposed_span` (world.rs:264) become the single hook. When aboard, base = platform deck + slot offset, and exposure = 0 buttoned or head and shoulders with the hatch open. The private `body_base` in ballistics.rs:220 must route through it.
- **Senses:**
  - An aboard person's eye is `slot.eye_offset`. Vision is masked by `view` ports (multiply the hazard by 0 outside a port, apply magnification to range).
  - The platform is a **target** with its own silhouette (size response from box dimensions, not posture). Add `Tgt.size: Option<(h, frontal_m2)>` (senses/lib.rs:60).
  - Percept `SawPlatform{key, pos, class: Option<PlatformClass>, cues}`.
- **Effects:**
  - `build_cands` (ballistics.rs:297) must skip persons that are aboard and enclosed, and add platform boxes.
  - Add `BallisticsModel::fire_ap(...)` or a `Projectile.penetration: PenLaw` (docs/06 §3.2 already names `PenLaw`): DeMarre for steel plate vs AP shot, energy vs mild steel for small arms.
  - On perforation, cast behind-armour debris as fragments (`detonate_with` with a spall FragSpec, origin inside the hull) against crew slot positions and components. Each component has a functional state: mobility kill, firepower kill, catastrophic kill (ammo or fuel fire leads to new `Mechanism::Burn`).
- **Kernel:**
  - `platform_movement(dt)` after `movement`.
  - Aboard persons copy pose from the platform. This mirrors the Element carry in fidelity.rs, so reuse that pattern.
  - Collision against walls and other platforms (see 2.5).

**Plugs in at:**
- control.rs:111 (Act)
- kernel.rs:673 (`apply_inner` dispatch: route by `aboard`)
- kernel.rs:1089 (movement)
- world.rs:214/250/264
- ballistics.rs:297/532
- senses lib.rs:60 and the vision pass (lib.rs:588)
- c2.rs:139 (Channel)

**Breaks:**
- Every `persons.iter()` loop that assumes "near ⇒ hittable or visible": the friend-in-line-of-fire check in kernel `fire`, grenade `near_friend`, and the comms receivers by distance.
- `ContactKey` as person index (kernel `fire`).
- `SelfView` (control.rs) needs `aboard`, a platform state view and the hatch state.
- Doctrine has no vehicle drills. A minimal `CrewDrill` controller layer selected by slot role, as billets are today, is needed.

**Effort:** L (the biggest item). Start with a truck (no armour; slots, mobility, passengers), then armour.

### 2.2 Mortars and artillery: crew-served weapons, indirect fire, FOs, fire missions, time of flight

**Exists:**
- `AreaFire` timetable (world.rs:166) and `Munition` + FragSpec (data.rs:197).
- `shell()` on the BallisticsModel port (ports.rs:209).
- Wire cut by bursts.
- docs/06 §3.2 sketches `Mode::Area` and "fire mission is a message on a channel".

**Missing:**
- Guns as objects. Crews are "not modelled (their acts are the timetable)".
- Ballistic flight of shells, time of flight, sound and flash of the gun (counter-battery, "incoming" cue).
- Observer adjustment, a call-for-fire message, a fire-direction centre, ammunition stocks at the gun, and a `Report` variant for a call for fire.

**Minimal design (two steps):**
- **(a) Fire mission as a message, guns stay off-map.**
  - Add `Content::FireMission{target: V2, err_m, munition, rounds, sheaf, adjust: Option<(V2 shift)>}` (c2.rs:117 Content).
  - Add a `Battery { by: PersonId /*FDC/battery commander*/, guns: u8, pos_offmap: V2, ready_at, stock: LotId, sd_m, tof_law }` in `World::batteries`.
  - When the FDC person receives the mission (P2: an act of a person), the kernel turns it into a scheduled `AreaFire` with `start = now + prep_s + tof`, and the dispersion from the battery.
  - Adjustment is the FO's `Report` of fall of shot. The FO must *see* the burst: add `Percept::SawBurst{at, err}` from the existing `Stimulus::Blast`.
  - This keeps `World::fires` unchanged for 1916 (the timetable is just a pre-arranged mission).
- **(b) Guns on the map.** A gun or mortar is a **Platform** (2.1) with a mount, slots for the layer, loader and ammo numbers, and a stowed ammo lot. `Act::Fire{at: AimPoint::Area}` by the layer slot on an `Indirect` mount schedules a `Shell{from, land, lands_at = now + tof(range, charge)}` in a new `World::shells` (the same shape as `Thrown`, world.rs:136). It lands via the same `shell()` port. Rate of fire comes from crew capacities (`weapon_handling`) and slot occupancy: a gun with one crew left fires slower.
- **Direct-fire guns** (Napoleonic roundshot or canister, anti-tank guns) reuse `fly()` with `Drag::Sphere` plus a ricochet and multi-hit option (`WeaponExtra` has Drag already; docs/07 §2 has the data).

**Plugs in at:**
- world.rs:238 (`fires`)
- kernel.rs:1206 (`area_fire`, generalised to `shells_due`)
- c2.rs Content and Report
- comms crate (new channel)
- senses `Stimulus::Blast` → new percept for observers

**Breaks:** nothing if `batteries` and `shells` start empty. The raid1916 timetable remains valid.

**Effort:** (a) M, (b) M once Platform exists.

### 2.3 Engineers: digging, wire, mines, bridging, demolitions

**Exists:**
- `Excavation` (terrain.rs:67): foxhole, trench, pits, all built at setup.
- `Obstacle` wire belts with gaps, `cut_obstacles`.
- `Material` walls.
- `cut_gaps` at setup.

**Missing:**
- Work acts (dig, lay or cut wire, lay or lift mines, place charges, build a bridge) and work as a timed busy state with energy cost.
- Mines.
- Water and bridges. Water is not even a raster: no trafficability layer, while docs/01 §4.4 calls for "trafficability".
- Terrain versioning.
- Believed map vs true map.

**Minimal design:**
- **`Terrain::version: u64`**, bumped by every mutator. Senses replaces `walls_seen` (lib.rs:1123) with `version_seen`. `index_walls()` runs inside wall mutators, or lazily on version change.
- **`Act::Work{task: WorkTask, at: V2}`** with `WorkTask {Dig{kind}, LayWire{to}, CutWire, LayMine{lot}, Lift, PlaceCharge{lot, on: Target}, Fire(charge), Bridge{...}}`. This leads to `Busy::Working{task, until}` (person.rs:88). Progress is booked per tick by work rate from data (m³/h per man by soil; FM 5-15 rates), energy via the existing `book_energy` (kernel.rs:1140). Partial results are real: a half-dug foxhole is an `Excavation` with smaller depth, so `depth_m` grows over time.
- **Mines:** `Terrain::mines: Vec<Mine{pos, ty, armed, side_laid}>` (truth). Kernel triggers on person or platform footprint entering the radius (in `movement`), resolves via `detonate_with`. Anti-tank mines trigger on platform mass. Laid by an act; detected by senses only by probing or seeing the field (P3).
- **Demolition:** a charge lot placed on a wall section or bridge. On firing, the structure section takes damage (2.5). Charges against platforms reuse 2.1 components.
- **Bridges:** a `Structure` of kind Bridge spanning a water polyline. Movement asks `terrain.passable(from, to, kind)`, where water is impassable except at fords or bridges.
- **P3 fix:** split `Observation::map` into a static `&Terrain` base (heights, vegetation) and the person's `belief.map_overlay` (known wire, gaps, mines, breaches, bridges, with time of observation), fed by percepts and reports. Keep 1944 identical by initialising the overlay from the truth at t=0, exactly what "everyone has the map" means today, and changing it only on mutation events.

**Plugs in at:**
- terrain.rs:213 (fields plus version)
- person.rs:88 (Busy)
- control.rs:111 (Act) and Observation (map)
- kernel.rs:673/1069 (finish_busy books work)
- kernel.rs:1089 (mine triggers)
- senses lib.rs:1123

**Breaks:** doctrine reads `obs.map` everywhere (ground.rs, util.rs). The overlay must stay a superset accessor so call sites don't change. Use `obs.map` as a `MapView` type that derefs to Terrain plus overlay queries.

**Effort:**
- version plus cache: S
- Work acts and dig/wire: M
- mines: M
- bridges and water: M (needs a water/trafficability raster)
- believed map: M

### 2.4 Cavalry: mounts, dismounting, horse casualties

**Exists:**
- `Strike` (data.rs, bayonet) and musket.rs melee.
- Close order.
- docs/06 §2.2 and docs/07 list cavalry as a break.

**Missing:**
- The animal.
- Speed by gait above 4.2 m/s (`base_speed`, kernel.rs:214).
- Rider height (eye 1.6 m is hard-coded, person.rs:13).
- The horse as a target; horse panic and refusal.
- A charge as a threat cue (docs/06 §3.3 `Closing`).

**Minimal design:**
- A horse is a **Platform with `body: Some(Body)` and an `AnimalNerve`**, one slot (rider; two for a gun team or limber). Do not make it a Person:
  - persons get controllers, beliefs, comms reception, succession and `side_able` counts, all wrong for a horse;
  - Platform gives the rider-height hook (`body_base` = saddle height), mobility and carry for free.
- `PlatformType::Animal{gaits: [(name, speed, W/kg)], mass, body_regions}`. Body wounds reuse `BodyModel::apply_hit` generalised over a `&mut Body`.
  - `apply_hit` takes `&mut World` and a `Hit{victim: PersonId}` (ports.rs:225). Add `Hit.victim: Target`, or a sibling `apply_hit_body(&mut Body, &AnatomyTable, ...)`.
- Horse nerve: suppression and stress from the same stimuli. Arbitration of the rider's `Move`: refuses toward a formed, steady, bayonet-fronted body (docs/07 Muir), bolts when broken.
- Horse down: the rider is thrown (Blunt wound draw) and becomes dismounted.
- `Act::Mount`, `Act::Dismount` (time from data).
- Lance or sabre `Strike` with reach and energy boosted by closing speed.

**Plugs in at:** as 2.1, plus kernel.rs:214 (`base_speed` per platform gait), and senses for a large silhouette and the `Closing` cue.

**Breaks:** stats per side counting persons only (fine).

**Effort:** M after Platform. Horse anatomy and wound tables are the long pole (data).

### 2.5 Siege engines and castles: walls, gates, breaching, defenders on walls, ladders

**Exists:** walls with height, thickness and material; `cut_gaps`; the excavation fire-step idea (base below ground).

**Missing:**
- Elevated standing surfaces: a man on a rampart must have base = wall top. Currently `body_base` is ground or excavation only.
- Movement blocking by walls.
- Gates (stateful openings).
- Section damage.
- Ladders and stairs (vertical links).
- Masonry damage from roundshot or trebuchet stones.
- Interiors and roofs (buildings are only walls today).

**Minimal design:**
- `Structure { id, kind: Wall|Gate|Tower|Building|Bridge, sections: Vec<Section{wall_ix: usize, integrity_j: f64 /*energy to breach*/, state: Intact|Damaged|Breached(rubble_height)}>, walk: Vec<Walkway{poly, deck_z, parapet_h}>, links: Vec<Link{a, b, kind: Stair|Ladder|Breach|Gate(open), climb_s}> }`.
- Walls stay in `Terrain::walls` (the ballistics and sight code is tuned there). A section references wall indices, so penetration, sight and the wall_grid are untouched until a section changes state. Then the wall is replaced by a lower rubble wall (`Material::Rubble`: passable slowly, partial cover), `version` is bumped and `index_walls()` re-run.
- **Walkways:** generalise `Excavation::floor_depth` into "standing surface at p": `Terrain::base_z(p, posture)` (terrain.rs:524) becomes `max(walkway deck if p in walkway and person.level == Upper, ground − cut floor)`. A person needs a **level** discriminator (`Person.level: u8` or `aboard: Structure(walkway)`), because a man at the foot of the wall and a man on its top share the same x,y.
- The parapet on a walkway works exactly like `exposed_span`'s excavation parapet (world.rs:264). Reuse that logic with the sign flipped.
- **Movement:** `Sim::movement` must test `wall_grid.any_wall_crossing(pos, next)` (wallgrid.rs:251). It is blocked unless crossing at a link (gate open, breach, ladder → climb time as `Busy`).
  - Gate this on a scenario flag `walls_block_movement` (default **false**) so 1944 stays bit-identical. Today's bocage men pass through hedges. Turning it on for 1944 later is a deliberate, re-validated change.
- **Ladders** are item lots (2.6) carried by persons and placed with `Act::Work{PlaceLadder}`, creating a `Link`. Defenders can push them off (`Act::Work{Displace}`).
- **Engines:** trebuchet or cannon as Platforms with an `Indirect` or direct mount. A stone or ball hitting a wall section adds its KE to `integrity_j` damage (Grade D masonry law: energy per m³ by material). The same port serves demolition charges (2.3).

**Plugs in at:**
- terrain.rs:213/524
- world.rs:250/264
- kernel.rs:1089
- wallgrid.rs (rebuild)
- senses (eye height from `body_base` already flows)

**Effort:** L (levels and links are the hard part; section damage alone is M).

### 2.6 Support and logistics: resupply, carrying parties, medics and evacuation, food, water and fatigue over days, transport

**Exists:**
- `Treat` act and `BodyModel::treat`.
- `first_aid_dressings`.
- Pandolf energy and fatigue (kernel.rs:1140).
- `carried_kg`.
- `Report::Ammo{fraction}`.
- The `CarryingCasualty` cue (ports.rs:76) **with no act behind it**.
- Element tier for marches (fidelity.rs).
- docs/01 §12 designs item lots in containers.

**Missing:**
- Items and lots, containers and transfer.
- Picking up weapons.
- Casualty carrying and evacuation chain.
- Hydration, nutrition and sleep.
- A long-run clock (0.1 s ticks for days is too slow; ledger tier absent).
- Transport (trucks, carts: Platform plus cargo).

**Minimal design:**
- `ItemType{name, mass, volume, kind: Ammo{for: WeaponTypeId or calibre}|Grenade(ThrowableTypeId)|Food{kJ}|Water{l}|Medical|Mine|Charge|Ladder|Wire{m}|Weapon(WeaponTypeId)}` in the catalogue.
- `ItemLot{ty, qty, at: Holder}` with `Holder = Person(PersonId)|Platform(PlatformId, compartment)|Ground(V2)|Depot(id)`.
- **Migration without breaking 1944:** keep `WeaponState.loaded/spare` and `Kit.grenades` as the person's *ready* stock (the hot path). Lots are the *reserve*: bandoliers, belt boxes, the ammo bearer's load, a carrying party's boxes.
  - `Act::Give{to, lot, qty}` and `Act::Take{from: Holder, ...}` (within 2 m) add to `spare`.
  - `carried_kg` is recomputed from the lots.
  - A 1944 run never creates lots, so it stays bit-identical.
  - Weapons dropped on casualty become `Ground` lots only when the flag is on.
- **Casualty carrying:** `Act::Carry(PersonId)` sets `carrying_body`. The patient's pos follows (the same carry pattern as Element and Platform). The carrier's speed comes from load (`load_f`, kernel.rs:1104) with the patient's mass added to `carried_kg`. Stretcher teams: two carriers on one patient (Grade C/D rates).
  - An aid post is a place (a Structure or a Ground point) where `treat` rates are higher. Evacuation beyond is the ledger tier.
- **Physiology over days:** extend `Physio` with `water_l_deficit`, `energy_balance_kj`, `sleep_debt_h`, updated in `BodyModel::physiology` (effects/body.rs:191) on a slower period (60 s) and booked in closed form at Element tier (docs/01 §13 already requires this).
  - Consumption is `Act::Eat/Drink` taking lots.
  - Effects: fatigue ceiling, hold_mrad, perception attention (senses `attention_base`, lib.rs:324).
- **Transport:** truck or cart as Platform with a cargo compartment holding lots and passenger slots. A convoy is a unit whose leader drives.
- **Request and allocation:** `Report::Ammo` exists. Add `Report::Request{item, qty, at}` and `Task::Resupply{to, lots}`. Doctrine layer `SupplyDuty` (like `MessengerDuty`, doctrine/messenger.rs).
- **Long runs:** a Ledger tier for units out of contact, stepping at 60 s with closed forms. Needed before multi-day scenarios; not before.

**Plugs in at:**
- data.rs:163 (Catalogue)
- person.rs:63 (Kit)
- control.rs:111
- kernel.rs:1069 (finish_busy), 1089, 1140
- effects/body.rs:191
- c2.rs:7/93
- doctrine new layer

**Effort:**
- items and give/take: M
- casualty carry: S
- multi-day physiology: M
- transport: after Platform, S
- ledger tier: L

### 2.7 Cross-cutting needs every arm hits

- **Comms channels** (wire, radio, intercom): docs/06 §3.6 already specifies them. Radio needs a net (`World::nets`) and a set (an item or a platform component, so it can be destroyed). Wire is a laid line feature (Terrain, versioned) cut by blasts (the `cut_obstacles` pattern). Effort M.
- **Roles:** `Billet` closed enum, `[BilletTraits;16]` (org.rs:6/43). Needed: Driver, VehicleCommander, Gunner (platform), Loader, Layer, Observer, Signaller, Sapper, StretcherBearer, Rider, Farrier, Carrier. Either append variants (cheap; roles.toml must list them, so loosen to "missing ⇒ default traits") or make roles pack-defined ids (docs/06 P5). Appending is S and bit-identical. Ids are M and touch the doctrine `match Billet::X` sites (close_order.rs:135-533).
- **Damage mechanisms:** `Mechanism` lacks Blast (overpressure), Burn and Crush. Add the variants (S). Wound tables per mechanism are data (M).
- **Target abstraction for effects and senses:** `Hit.victim: PersonId` (ports.rs:187) and `RoundOutcome.near: Vec<(PersonId,…)>`. Introduce `Target`. Keep the `PersonId` fields and add `platform_hit: Option<PlatformHit>`, so existing consumers don't change (S–M).

## 3. Prioritised plan (top 10), 1944 kept bit-identical

Each step lands behind empty-collection or default-flag gates, uses new `rng::tag` constants (never new draws on existing streams), adds no persons to existing scenarios, and is checked with `rb fingerprint` against the previous binary.

1. **Terrain version and mutation API (S).**
   - `Terrain::version`; all mutators (`cut_obstacles`, `cut_gaps`, new ones) bump it and rebuild `wall_grid` when walls change.
   - Senses keys its sight-cache invalidation on version instead of wall count (senses/lib.rs:1123).
   - Prerequisite for engineers and sieges. Fixes a latent stale-cache bug for any section damage that keeps the wall count.
2. **Item lots and holders (M).** `ItemType`/`ItemLot`/`Holder` in core, plus `Act::Give/Take/PickUp`. `spare`/`grenades` stay the ready stock. Unblocks resupply, ammo bearers that actually carry, picking up the MG, mines, charges, ladders and cargo.
3. **Platform arena with slots and the carry hook (M).**
   - `World::platforms`, `Person.aboard`, `World::body_base`/`exposed_span` aware of slots.
   - Platform movement step, `Act::Board/Dismount`, acts routed by slot.
   - First type: an unarmoured truck or cart.
   - Exclude aboard-enclosed persons in `build_cands` and the friend-in-line checks.
4. **Fire mission as a message (M).** `Content::FireMission` plus `Report` adjust, `World::batteries`, an FDC person converting to `AreaFire` with prep and time of flight, `Percept::SawBurst` for observers. Raid1916 timetable unchanged. Gives P2-true artillery for 1944 too.
5. **Channels: wire and radio (M).** Per docs/06 §3.6. Radio set as an item or component, wire as a versioned terrain line cut by blasts. Needed by 4 (a cut line stops adjustment) and by vehicles.
6. **Target abstraction plus platform as a seen and hit target (M).** Senses `Tgt` size field and `SawPlatform`, ballistics platform boxes, `ContactKey` space for platforms. Still no armour law: hull hits stop the round, with a per-material `stop_thickness`.
7. **Armour and components (L).** `PenLaw` per projectile (DeMarre-type for AP, energy for small arms), plate per face, behind-armour spall via `detonate_with`, component functional states, `Mechanism::Burn`. Then tanks with vision ports (FOV masks in senses).
8. **Walls block movement, gates, walkways, levels and links (L).** Behind a `walls_block_movement` flag, off for 1944. Structure sections with integrity, rubble on breach, ladders as lots placed by `Act::Work`. Gives sieges and, later, honest bocage.
9. **Work acts: dig, wire, mines, demolition (M).** `Act::Work`/`Busy::Working` with data rates. Growing excavations, mines as truth with probing or sighting percepts, charges against sections and components. Requires 1, 2 and the believed-map overlay (do that overlay here: `MapView`, initialised from truth so 1944 stays identical).
10. **Mounts, casualty carry and multi-day physiology (M each).**
    - Horse as a Platform with Body and AnimalNerve (rider refuses or bolts in arbitration).
    - `Act::Carry` for stretcher parties.
    - `Physio` water, food and sleep on a 60 s period, with closed forms at Element tier.
    - Defer the Ledger tier until a multi-day scenario exists.

## 4. Things to watch

- `Billet` is closed at 16 with traits that must all be listed (org.rs:43; data/eras/*/org/roles.toml). Every new arm adds roles: decide early between appending variants (fast) and pack-defined ids (docs/06 P5).
- `Observation::map` returning truth `Terrain` becomes a P3 leak the moment any terrain feature is hidden or changes (mines, gaps, breaches).
- `Hit`/`RoundOutcome`/`Stimulus` carry `PersonId` victims. Extend them rather than replace them, or the fingerprint will move through stats.
- Kernel `fire` scans all persons within 40 m for friends in the cone (kernel.rs, `fire`). Crew inside a hull and riders must be excluded or they will block their own vehicle's MG.
- AP/AoS: `Person` is already fat. Put platform and lot state in arenas, not in Person, or the senses SoA snapshot and cache locality suffer (docs/05).
