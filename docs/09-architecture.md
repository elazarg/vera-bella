# 09 — Architecture: readiness for other eras, scales, arms, and parallel work

Status: plan, 2026-12-08. Synthesised from four read-only reviews kept in `docs/arch-review/`
(`era.md`, `arms.md`, `scale.md`, `modularity.md`; each finding there has file:line, effort and
a note on 1944 bit-identity). This document is the decision record and the work breakdown; the
reviews are the evidence.

## 1. Verdict

The *values* are in good shape: parameters carry grades and sources, three packs load and hash,
determinism and the 1944 fingerprint make refactoring safe. The *shapes* are not ready:

1. **Closed enums where a pack needs open sets.** `Billet` (16 roles), `WeaponClass`, `Echelon`
   (tops out at Company), `Formation`, `Channel`, `Command`, `Act`. Maida already shows the cost:
   a battalion is `Echelon::Company`, a drummer is a `Messenger`, a musket is `rifle`.
2. **"Side" is nation + army + alliance + hostility at once**, with `[_; 2]` arrays (a third side
   panics), `side != mine` as hostility, and `us_quality` / `ger_quality` / `no_bar` / `no_mg` in
   `ScenarioConfig` and the CLI.
3. **The person is the only simulated thing.** No platform (vehicle, gun, cart, horse), no
   structure (wall section, gate, rampart), no item lots (ammunition, food, casualties carried).
   Terrain is static except wire cutting. Walls do not block movement at all (kernel
   `movement`), and controllers read the true `Terrain` (a P3 leak once mines/breaches exist).
4. **Battles do not scale; marches do.** Maida (1,197 men) runs at 2× real time, ~400 µs per
   man-second, against 7.5 µs on a march. The cost is per-man contact association (linear scans,
   O(n·V²)), cubic hearing in volleys, six full-roster pair tables (~200 B/pair), and no spatial
   index for enemies. The Element tier is generic but one level deep and out of contact only.
   One fixed 0.1 s tick, no event queue, no parallelism inside a run.
5. **Everyone edits the same files.** `harness/main.rs` (23 of the last 49 commits), `kernel.rs`,
   `senses/params.rs`, `individual.rs`, `scenario.rs` registry, `gallery.rs` `kind_of`, the
   viewer's `CAT`, `validate.rs` metric matches. Era tuning lives in shared `const`s, so
   calibrating one era moves every era's fingerprint. Commits captured other agents' WIP
   (`git add -A`), and builds/tests saw other agents' half-edits.

## 2. Decisions

| # | Decision | Why |
|---|---|---|
| D1 | **Extend the current structs; no ECS rewrite.** Add parallel lists with their own ids: `World::platforms`, `World::lots`, `Terrain::structures`; link fields on `Person` (`aboard`, `carrying`); a `Target` enum where effects/senses need one. | Few kinds of thing, each with its own hot loop; `PersonId`-as-index runs through every crate; an ECS migration could not be bit-identical. |
| D2 | **Open sets come from the pack**: role ids with trait sets, weapon tags, echelon as depth, channels as instruments/nets. Rust keeps *mechanisms* keyed by traits/tags, never by names. | Medieval, siege, modern and coalitions need roles and arms no enum can foresee. |
| D3 | **Sides are indices with a relations matrix** (hostile/allied/neutral), `Vec` counters, army per unit; unknown contacts are *unidentified*, not hostile. | Coalitions, civilians, three-sided fights. |
| D4 | **Era is a value, not a process global** (role table in `World`, doctrine from the unit's army). Retire the child-process fan-out once done. | Mixed-era tests, pack inheritance, one-process validate. |
| D5 | **Scenarios become data files** plus Rust terrain generators and named outcome conditions; migrate one at a time with log diffs. Until then: one Rust file per scenario, auto-registered, with metadata (title, section, biome, limit, `Ready`/`Wip`) on the scenario. | Scenario authors stop colliding; `Wip` scenarios stop breaking others' tests. |
| D6 | **Per-pack parameter overrides by name** (`[params]` in a pack), starting with the Napoleonic `CO_*` block and doctrine thresholds. | Calibrating one era must not move another era's results. |
| D7 | **Keep the hand-written TOML-subset parser** (exact number parsing, strict keys); shrink the ~900 lines of typed loaders with declarative field tables. No runtime serde. | Bit-identity depends on exact parsing. |
| D8 | **Scale by structure, not by tuning**: indexed contact association, spatial grids for enemies, sparse pair storage for active observers, then formation-level perception beyond ~300 m, multi-level Elements, event-queue/coarse ticks out of contact, deterministic parallel perceive/integrate/decide. | Each step is measurable; the exact ones keep 1944 fingerprints. |
| D9 | **Terrain gets a version counter and a mutation API**; sight caches key on it; controllers get a *believed* map overlay (equal to truth until something changes unseen). | Engineers, sieges, breaches, mines without P3 leaks or stale sight. |
| D10 | **All CPU work goes through the queue** (`tools/rbq`): builds batched per source (HEAD + own files), sims and tests admitted within CPU/memory budgets, results cached. Non-CPU work (data, docs, viewer, scenario text) needs no queue. Agents commit only their own files. | Concurrent work within shared CPU and memory limits. |

**Bit-identity rule** for every step: new behaviour is inert when its list is empty or its flag
is off; new RNG draws use new tags; `rb fingerprint --vs $(tools/refbin.sh)` must say IDENTICAL
for 1944 unless the step is declared result-changing, in which case `rb xab` and `rb validate`
results go in the commit message.

## 3. Work packages

Ordered so packages that run at the same time touch disjoint files. "Exact" = 1944 fingerprints
unchanged.

### Phase 0 — friction (now)

| WP | Scope | Files owned | Effort | Exact |
|---|---|---|---|---|
| 0.1 | Queue + batched builds + `tools/commit.sh` (own files only, build check) + docs/08 rules | `tools/rbq`, `tools/commit.sh`, `tools/refbin.sh`, `tools/test.sh`, harness `devtools.rs`/`pool.rs`, docs/08 | M | yes |
| 0.2 | Scenario metadata on `Scenario` (title, subtitle, section, biome, limit, hz, `Ready`/`Wip`) carried in the gallery manifest; delete `kind_of`/`limit_for` and the viewer `CAT`; one file per scenario under `sim/src/scenarios/<era>/`; neutral `Side(0/1)`; `ScenarioConfig { quality: [Quality; N], variants }`; generic `--quality SIDE=` / `--variant NAME` | `sim/src/scenario*.rs`, `sim/src/scenarios/**`, `sim/src/lib.rs` (outcome), `harness/gallery.rs` (after 0.1 lands) | M | yes |
| 0.3 | Viewer as ES modules (no build step): `render/js/*.js`, `render/css/viewer.css`, `render/catalogue/eras.json`; stop committing `render/replay.json`/`drill.json`; retire `viewer/index.html` | `render/**` except `SCHEMA.md` | M | n/a |
| 0.4 | Harness split: `main.rs` dispatch table, `opts.rs`, `cmd/*.rs`, `export/{replay,trace,era_meta}.rs` (the viewer contract, co-owned with `render/SCHEMA.md`) | `crates/harness/**` (after 0.1) | M | yes |
| 0.5 | Packs without rebuilds: `rb check-pack DIR|ID` (load + cross-checks, no sim); dev builds read packs from disk; move `include_str!` tables to a leaf crate | `crates/data/**`, new `crates/packs` | S | yes |

Done (December 2026): **0.4** — `crates/harness` is a library (`rb_harness`) plus the `rb` binary;
`src/main.rs` is the dispatch table, one line per command; `src/cmd/<name>.rs` one file per
command (`pub const CMD: Command` with its help lines; build.rs writes the module list, so a new
command is one file plus one table line); `opts.rs` the shared flags; `runner.rs`, `report.rs`;
`export/{replay,trace,era_meta}.rs` (+ `options_json` in `export/mod.rs`); `validate.rs` plus
`validate/{lethality,ph,battle,line}.rs`, each a `pub const METRICS: &[Metric]` listed in
`validate::MODULES` (a new metric is one entry in its module). **0.5** — `rb check-pack [DIR|ID...]`;
the `include_str!` tables moved, not to a leaf crate (cargo rebuilds every target of a package
when a dependency changes, and the harness alone is 12 s in release) but into the binary's own
`src/packs.rs`, installed with `rb_data::embed`; elsewhere `rb_data::builtin` reads
`data/eras/<id>` from the source tree. A TOML edit: 13.5 s → 0.2 s release (docs/08 §0).

### Phase 1 — exact performance (parallel with phase 0; owns `crates/senses`)

| WP | Scope | Effort | Gain |
|---|---|---|---|
| 1.1 | Contact-key index and gated association scans (`integrate.rs:236/306/392`); per-person contact keys (removes the global `next_key`, prerequisite for 1.4) | S | Maida ~2–2.5× |
| 1.2 | Spatial grids: enemies in vision, ballistics corridor, ralliers, fidelity nearest-opponent, blast wake; dead observers' rows not cleared each tick | S–M | large n |
| 1.3 | Sparse pair storage for active (fine) observers | M | division 2 GB → <50 MB |
| 1.4 | Deterministic parallel perceive/integrate/decide (scoped threads, fixed merge order) | M | 3–4.5× with six parallel tasks |
| 1.5 | Volley hearing: one sound per unit volley, masking once per listener | M | removes cubic term (partly exact) |


Done (December 2026), all bit-identical (`fingerprint` 93/93, also at 4 threads):
**0.1** queue `tools/rbq` + `tools/commit.sh` (c3ca340); **0.2** scenario metadata, one file per
scenario, neutral sides/config (eb35aa3); **0.3** viewer as ES modules (309dfab); **1.1/1.2**
contact index, gated scans, spatial grids (65abb6d, df3022e); **1.3** sparse per-observer pair rows
(division 2,048 → 120 MB, regiment 247 → 49 MB); **1.4** deterministic parallel perceive,
integrate and decide phase A (`crates/senses/src/par.rs`; fixed 16-man chunks merged in order;
thread rule in docs/05 §14). Maida 60 s: 18.9 s → 6.1 s at 4 threads (3.1×). Open: ~6 %
one-thread overhead in dense battles; integrate scales less well; persistent thread pool; groups
and tg still sequential; 1.5 volley hearing not started.

### Phase 2 — generality (sequential where they share files)

| WP | Scope | Effort |
|---|---|---|
| 2.1 | N sides + relations matrix + `Vec` stats + army per unit; unidentified ≠ hostile | M |
| 2.2 | Era as a value; role ids from the pack with trait sets; echelon as depth; close-order code keyed by traits | M–L |
| 2.3 | Per-pack `[params]` overrides; move doctrine thresholds into `DoctrineParams` | M |
| 2.4 | Generic weapon/item model: projectile, thrown, strike, area modes; pack weapon tags replace `WeaponClass`; `Kit` as lots; `Act::Use`; `Event::Hit` records weapon and mechanism | L |
| 2.5 | Wound tables by mechanism (blade, blunt, point, burn), armour coverage by region, era treatment | M |
| 2.6 | Controller family per unit (line + skirmishers in one army) | M |
| 2.7 | Scenarios as data files with named outcome conditions (after 0.2) | L |

#### WP 2.7: what is data and what is still code (2026-12-11)

Every scenario of every pack is a data file (`data/eras/<pack>/scenarios/*.toml`, docs/11)
except four 1944 drills. On 2026-12-11 the last Rust-built 1944 scenarios were moved to files,
each proven bit-identical to its builder (`rb fingerprint --vs` HEAD, seeds 1-3 at 300 s, state
hashes and the text of `rb run --log` without machine lines equal; commits 3aa813d, 468d497):
`relay`, `relay2`, `march`, `approach`, `meeting`, `counterattack`, the eight remaining CQB
exercises (`cqb-duel-open`, `-duel-smg`, `-duel-trench`, `-traverse`, `-pair`, `-pair-grenade`,
`-team`, `-team-supported`) and seven drills (`drill-squad-ger`, `-platoon-us`, `-platoon-ger`,
`-fm-us`, `-fm-ger`, `-march-us`, `-march-ger`). The format grew one construct for them, a
force's `load = "approach"` (docs/11 §2.5); everything else they do was already sayable (units
written out man by man, alerts, fixed quality, timetables, position limits, squad formations).

Still code, and why:
- **`drill-squad-us-mixed`, `drill-squad-ger-mixed`, `drill-attack-us`, `drill-attack-ger`**
  (`src/scenarios/1944/drills/`, built by `drills.rs`): their ground adds a fold to the open
  field's heights in the f32 grid, rounding each node twice; a file's formula rounds once, and
  4,875 of 48,750 nodes differ by one ulp. Making that exact would need a rounding function for
  one ground (a hack); converting them means accepting a change of results (one formula, `xab`).
- **`rb scale`'s synthetic march** (`src/scenarios/1944/march.rs`, `march_world`): any number of
  platoons laid out by a rule, a command-line test, not a scenario (the company march of three is
  the file `march.toml`).
- **`sides.rs`**: the constants `US`, `GER` that `drills.rs` and `exercises.rs` read.
- Helpers in code that files call: organisation tables (`build_unit`), formed bodies
  (`scenario_formed`, `scenario_mounted`), engineering (`scenario_eng`), the measurement of
  drills and exercises (`drills.rs`, `exercises.rs`).

No code anywhere is keyed on a scenario's name (grep of crates/ outside scenario definitions and
tests, 2026-12-11), apart from the harness's default scenario (`hedgerow`) and `rb drill
--combat`'s list of battles to measure; the knobs the old builders held (walls blocking movement,
fixed troop quality, alerts) are now visible in the files and listed in docs/28 §8.

### Phase 3 — combined arms and the world (after 2.1/2.2; each inert when empty)

| WP | Scope | Effort |
|---|---|---|
| 3.1 | Terrain version + mutation API + sight-cache keyed on it; believed-map overlay for controllers | S–M |
| 3.2 | **Walls block movement** (behind a flag first; turning it on for 1944 is a calibration change validated separately) | S + validation |
| 3.3 | Item lots: give/take/pick-up acts (MG belts to the gun, pick up a fallen gunner's weapon); carry a casualty | M |
| 3.4 | Platforms with seats (cart/truck first): carry hook via `body_base`/`exposed_span`, crew acts routed by seat; crew excluded from own-platform line-of-fire scan | M |
| 3.5 | Channels as instruments and nets: drum, bugle, flag; then wire and radio (docs/06 §3.6) | M+M |
| 3.6 | Fire missions as messages: observer → fire direction → `AreaFire` with preparation and time of flight, adjustment on observed bursts; guns as platforms later | M |
| 3.7 | Platforms as targets; then armour (per-face plates, components, behind-armour effects, vision ports) | M, then L |
| 3.8 | Work acts with data rates: dig, wire, mines, charges, bridges; mines found only by senses | M |
| 3.9 | Structures: wall sections with integrity, gates, walkways (person level), ladders, breaches | L |
| 3.10 | Mounts (horse as platform with its own nerve); multi-day physiology (water, food, sleep) | M each |

### Phase 4 — large scale and long time (results change; gated by era/scenario, validated)

| WP | Scope | Effort |
|---|---|---|
| 4.1 | Formation-level perception beyond ~300 m (groups seen as targets; each man still decides from his own belief) | L |
| 4.2 | Echelons as data, multi-level Elements whose members update only on refinement | L |
| 4.3 | Event queue, coarse ticks when nothing is fine, staleness constants in seconds; finer close-combat rate | M |
| 4.4 | Streaming binary replay, one sample per Element | M |
| 4.5 | Terrain tiles with mixed resolution, sight hierarchy, indoor features; Ledger tier (day/night, rations, sleep) for sieges and campaigns | L |

## 4. Ownership and workflow

- **Era agent:** `data/eras/<era>/**`, `sim/src/scenarios/<era>/**`, its doc, its test file. No
  shared edits once 0.2 lands.
- **Mechanism agent:** one module (`kernel/<mech>.rs`, `effects/<mech>.rs`), one `Event` variant,
  one dispatch line.
- **Doctrine-family agent:** `doctrine/<family>/**`, one line in `controller_for`.
- **Viewer agent:** `render/js`, `render/css`, `render/catalogue`. The replay contract
  (`harness/export/**` + `render/SCHEMA.md`) is co-owned: change both together.
- **Tools agent:** `tools/**`, `harness/cmd/<new>.rs`, one dispatch line.
- **Everyone:** builds/tests/sims via `tools/rbq` against HEAD + own files; commit with
  `tools/commit.sh -m MSG FILE…` (never `git add -A`, `git add .`, `commit -a`); timing runs as
  exclusive jobs; announce splits of hot files before starting them.

## 5. Bugs found by the reviews (fix independently of the plan)

- Walls and hedges do not block movement (kernel `movement`) — WP 3.2.
- Sight cache invalidated only when the *count* of walls changes (`senses/lib.rs:1123`) — WP 3.1.
- A third side would panic in stats (`[_; 2]`) — WP 2.1.
- `explaining_controller_for` always builds the 1944 controller, so `rb probe`/explain on a
  Napoleonic run explains the wrong controller.
- Close-order army selection (per army) and the senses `close_order` flag (per unit) can disagree.
- Napoleonic drummers carry the messenger trait; open-order runner logic would grab them.
- Deputy saw a fallen leader through a 3 m bank at 25 m (succession test note) — check sight
  through banks at short range. Cause found 2026-12-10: rb-senses `friend_pass` delivers a
  `SawFriend` for every comrade within FRIEND_RANGE (60 m; 150 m for a man upright) with his
  true position and `down` flag, sight line or not ("known by sight and sound"); a man who falls
  drops to the 60 m range and out of the list. A P3 leak in the senses, not in the observation
  builder: presence and falls behind a bank are known at once. Fixed 2026-12-10 (docs/23 §1):
  heard within FRIEND_HEAR_M (20 m), seen with a sight line, placed by his voice, or reported;
  Lanzerath's loss ratio ~19 -> ~7 (historical ~6).
- Observation builder read truth (review 938cc52 §1), fixed 2026-12-10: subordinate leaders,
  a leader's superior, subordinate units' able roles and the runners on offer were the world's;
  refusals told a far runner's state and believed friends' true state. Now beliefs and the
  briefed roster (docs/01 §6.1; test `observations`). Remaining: the true map unless
  `believed_maps` (D9); message ids are a global count (bookkeeping only); kernel "who leads"
  (`acting_leader`, which also decides `is_leader`) passes over a routed leader by truth and
  keeps an able leader his deputy believes out.
- The end of a run was checked in six loops (run, replay, facing, two drill runners, the
  exercises), fixed 2026-12-10: `Experiment::advance` (review 938cc52 §3).
- Staleness constants count perception calls, not seconds (`senses/lib.rs:228-232`); harmless at
  fixed rates, wrong under multi-rate stepping.
