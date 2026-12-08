# Modularity and parallel-agent friction: review of real-bellum @ fd5c32c

Read-only. Timings were taken on a private source copy in the scratchpad with its own target dir. Load was 0.3 at the start and 4.5 at the end, so the machine was quiet.

## 1. Measurements

### Crate graph (no external crates)

```
core ─┬─ data ──────────┬─ doctrine ─┐
      ├─ effects ───────┼────────────┼─ sim ── harness (rb)
      ├─ senses ────────┤            │
      └─ comms ─────────┴────────────┘
harness deps: core, sim, data
```

The external-crate ban is a convention, not a hard rule. docs/06 §3.1 says "no external dependencies today", recommends the hand-written TOML subset, and says to "reconsider if the pack grammar grows". So `inventory`/`linkme` are not used. Everything proposed below is std-only (`build.rs` codegen is allowed).

### Rebuild cost of one edit

The edit adds a `pub fn`, so the crate's metadata changes. "Crates" counts the crates Cargo recompiles.

| edited | crates | fast | release |
|---|---|---|---|
| clean build | 8 | 16.4 s (67 s CPU) | 15.8 s |
| core/events.rs | 8 | 2.2 s | 16.3 s |
| **any data/eras/\*.toml** | **4 (data, doctrine, sim, harness)** | 1.7 s | **15.1 s** |
| data/bands.rs | 4 | 1.8 s | – |
| senses/params.rs | 3 | 1.8 s | – |
| doctrine/individual.rs | 3 | 1.4 s | 12.9 s |
| sim/scenario.rs | 2 | 2.3 s | 11.3 s |
| harness/main.rs | 1 | 0.5 s | 7.3 s |

What this shows:

- On a quiet machine, `fast` makes compile time a non-issue. Collisions in shared files and half-written source are the real problems.
- A TOML-only edit costs as much as a clean release build. The cause is `include_str!` of all 24 pack files in `crates/data/src/lib.rs:115-145`.
- Release builds are what validation needs, and their cost is dominated by rebuilding doctrine and sim.

### Hotspots: commits touching a file in the last 3 days (49 commits)

| file | commits | size |
|---|---|---|
| harness/src/main.rs | 23 | 65 KB |
| senses/src/params.rs | 20 | 49 KB, 240 `Param` (111 `Grade::T` tuned) |
| senses/src/lib.rs | 20 | 64 KB |
| sim/src/kernel.rs | 17 | 83 KB |
| doctrine/src/individual.rs | 17 | **143 KB**, 34 bare `const f64` |
| sim/src/scenario.rs | 16 | 40 KB |
| senses/integrate.rs, effects/tests.rs | 16 each | – |
| render/index.html | 9 | 182 KB, one inline `<script type=module>` |

The data TOML files appear rarely, because they are per-era and per-side. That layout is already the right shape.

Evidence of collisions in the history:

- c66eb35, titled "Review fixes", carries 77 files, including both new era packs, the raid, Maida, the dev-loop tools and an 832-line viewer change.
- ed1b29f and 72a0806/2915cbb are WIP captures of other agents' work.
- Right now the working tree holds another agent's uncommitted edits to harness (main.rs, gallery.rs, devtools.rs, pool.rs, facing.rs) and to tools/refbin.sh and tools/test.sh. refbin.sh now mentions `--test` and a `tools/rbq` queue. That overlaps recommendations R1 and R6: coordinate with it rather than duplicate it.

### Central registries an unrelated feature must edit

| registry | location | who must touch it |
|---|---|---|
| Scenario list | `sim/scenario.rs:248` `registry()` (+ `exercises::registry`, `drills::registry`, aggregated in `all()`) | every new scenario, any era |
| Scenario presentation | `harness/gallery.rs:30` `kind_of` (matches on the name prefix `cqb-` and the summary substring "docs/03 V"/"docs/07 N"), `limit_for` (by name) | new scenario, new category |
| Viewer catalogue | `render/index.html` `CAT` (33 entries: title, section, subtitle), `SCENARIO_BIOME`, `ERA_INFO`, `UNIFORMS`, `ERAS` | every new scenario or era: edits the 182 KB file |
| Built-in packs | `data/lib.rs:115-152` (3 arrays of `include_str!`, `BUILTIN_PACKS`, `BUILTIN`) | every new pack file |
| Validation metrics | `harness/validate.rs:102-178`: three `match` blocks ending in `unreachable!` and a `LINE` list | every new metric |
| Era-specific CLI and config | `Opts`/`parse` in main.rs:64-104 (`--us-green`, `--ger-veteran`, `--no-bar`, `--no-mg`); `ScenarioConfig` (`us_quality`/`ger_quality`, `variant()` panics on anything but `no_bar`/`no_mg`); `US`/`GER` side constants, so the 1916 British raiders are `attacker: US` | any new era or variant |
| Outcome rules | `sim/lib.rs:43` `outcome()` matches on `Kind`, plus `drills::is_drill(name)` | new end condition |
| Controllers | `doctrine/lib.rs:210` `controller_for` (an `if close_order` branch) | new doctrine family, e.g. cavalry |
| Event enum | `core/events.rs` (25 variants); main.rs matches on it 54 times (trace and replay export) | a new event rebuilds all 8 crates and changes every state fingerprint |
| Tuning constants | `senses/params.rs` (Napoleonic `CO_*` constants tuned to Maida sit next to 1944 sensing) | any era's calibration |

### Harness main.rs (935 lines, 65 KB)

- One `Opts` struct with 20 fields, used by every subcommand.
- One `parse` that accepts every flag for every subcommand.
- A 150-line `main` match containing the inline bodies of `run`/`batch`/`ab`/`trace`/`probe`/`scale`/`replay`.
- About 330 lines of replay and trace JSON export (`trace_json`, `era_meta`, `replay_run`, lines 600-935). This is the viewer's data contract, and it lives in the CLI file.

### Tests

- Unit tests sit in one big `tests.rs` per crate: doctrine 78 KB with 48 tests, senses 55 KB, effects 38 KB.
- sim has 8 integration-test binaries. `tests/scenarios.rs` runs every registered scenario, so another agent's half-built scenario panics your test run.
- There is no test or check for pack data alone apart from `rb-data` unit tests on the built-in packs.

## 2. Where unrelated features collide today

| feature A ↔ feature B | shared file(s) |
|---|---|
| tanks ↔ Napoleonic cavalry | kernel.rs (new fire/move rules), individual.rs, senses/params.rs, events.rs (new events), controller_for, main.rs (export of new fields) |
| viewer change ↔ new 1916 scenario | index.html (`CAT`, biome, uniforms), gallery.rs `kind_of`/`limit_for`, main.rs `era_meta`/replay export |
| new 1916 scenario ↔ new Napoleonic scenario | scenario.rs `registry()`, gallery.rs, index.html `CAT`, validate.rs (new metrics), tests/scenarios.rs (another agent's WIP scenario breaks yours) |
| any two dev-tool changes | main.rs (`Opts`, `parse`, `main` match) |
| any calibration ↔ any calibration | senses/params.rs, plus the state fingerprint of every scenario |
| any commit ↔ anything | `git add -A`/`commit -a` captures other agents' WIP (c66eb35) |

### Rust recompiles that could be data

- Scenario presentation: title, subtitle, section, biome, gallery time limit, track rate (hz), kind label. These belong as fields on `Scenario` or in a sidecar TOML. Today they are spread over gallery.rs and index.html.
- Era-tuned `Param`s (111 `Grade::T` in senses, 14 in effects), most urgently the era-specific `CO_*` close-order block. docs/06 §3.1 already promises that "a pack may override any Param by name". That is not implemented: I found no `[params]` handling in rb-data or sim/pack.rs.
- The 34 bare `const f64` in individual.rs (doctrine thresholds) belong in `DoctrineParams`/TOML.
- Variant flags (`no_bar`/`no_mg`) and side quality should be generic, e.g. `--variant NAME`, `--quality SIDE=green`, with names checked against the org tables.
- Validation bands are already data. Only the metric functions are Rust, which is correct; they need a registry, not a match.
- The scenarios themselves (terrain, forces, orders) are Rust functions, though the comment at scenario.rs:230 says "all as data (P5)". Moving them to data is the long-term step (L), not urgent.

### Validating data without building the sim

All the pieces exist:

- `rb_data::load_dir`
- `rb_sim::pack::load` (catalogue, orgs, doctrine, throwables, weapons of every org member)
- `validate::prepare` (metric names and scenarios of bands)

What is missing is an entry point that does not run a simulation, and a way to avoid the rebuild on a TOML edit. `rb --pack data/eras/X …` already reads packs from disk with no rebuild, and `rb memo` already hashes `--pack` files.

## 3. Proposed restructuring

### R1. Agent workflow (S, highest leverage, no code moves)

- **Build and test only HEAD plus your own files.** Make `tools/refbin.sh HEAD --with <own files> [--test]` (which another agent is extending now) the default loop for Rust agents. Another agent's half-written edit then cannot break your build or panic your tests, and you need no scratch copy of your own.
- **`tools/commit.sh -m MSG FILE...`** (new, about 30 lines of shell). It:
  1. refuses if the index already contains files outside the list;
  2. runs `git add -- FILES`;
  3. runs `tools/refbin.sh HEAD --with FILES` plus `cargo check` (and optionally `--test`), so the commit compiles on its own;
  4. runs `git commit -m MSG -- FILES`.

  Forbid `git add -A`, `git add .` and `commit -a` in the docs and in the agent brief. "Commit always, WIP included" then means "WIP of *your* files".
- **Claims file.** `tmp/claims` (git-ignored) holds lines of `agent  path-glob  since`. `commit.sh` and a `tools/claim.sh` warn when you touch a file another agent holds. This is advisory, not a lock.
- **Separate target dirs for the shared checkout.** Agents that build the working tree directly use `CARGO_TARGET_DIR=target/agent-$NAME`. That is 110 MB fast or 40 MB release each; disk has 18 GB free. A first clean build is 67 CPU-s; incremental builds after that take 1-2 s. This ends the "extern location does not exist" races from concurrent and feature-mixed builds in one target dir.
- **CPU slots.** `tools/heavy.sh CMD` takes one of N flock slots in `~/.cache/rb-cpu/` (N=2) and runs CMD under `nice -n 10`. Wrap validate, fingerprint, xab, release builds and gallery with it. `tools/heavy.sh --exclusive` takes all slots for timing work. Record the load average in every timed output and reject timings taken at load above 2.

### R2. Packs loaded at runtime in development, plus `rb check-pack` (S)

- Move the `include_str!` tables out of rb-data into a new leaf crate `crates/packs` (`rb-packs`). Only harness depends on it; sim and doctrine take it as a dev-dependency for tests. A TOML edit then rebuilds `rb-packs` and relinks harness: about 7 s release instead of 15 s, and test binaries only relink.
- Better still: when `RB_PACKS` is set (or `rb` finds `data/eras/` next to the repository root), harness reads built-in pack ids from disk. Pack edits then need no rebuild at all. `memo`/`fingerprint` already key on `--pack` file hashes; extend that to this path, and print the pack hash in `# build` as now.
- Add `rb check-pack [DIR|ID…]`. It runs `load_dir`, then `pack::load` (that function already checks orgs, weapons, throwables and doctrine), then a band check (metric names known, scenario names exist and run in this pack), then unit-tag and `param =` references. It exits non-zero with file:key messages. It runs in milliseconds and needs no simulation. Hook it into `commit.sh` whenever `data/` changes.

### R3. Scenarios: one file each, auto-registered through build.rs (M)

- Layout:
  - `crates/sim/src/scenarios/<era>/<name>.rs`, e.g. `1944/bocage.rs`, `1916/raid.rs`, `napoleonic/maida.rs`, `cqb/*.rs`, `drills/*.rs`.
  - Each file exports `pub fn scenario() -> Scenario`, or `scenarios() -> Vec<Scenario>` for families.
- `crates/sim/build.rs` (std only) walks `src/scenarios/**`, writes `$OUT_DIR/scenarios.rs` with the `mod` tree and `pub fn all() -> Vec<Scenario> { vec![...] }`, and prints `cargo:rerun-if-changed=src/scenarios`. Adding a scenario then means adding a file, with no shared edit. This gives inventory-style registration without an external crate.
- Extend `Scenario` with `title`, `subtitle`, `section` (history/battle/drill/cqb/other), `group`, `era`, `biome`, `gallery_limit_s`, `gallery_hz`, and `status: Ready | Wip`.
  - `gallery.rs` `kind_of`/`limit_for` disappear.
  - The manifest carries these fields, and the viewer `CAT`/`SCENARIO_BIOME` become fallbacks to delete.
  - `Wip` scenarios are skipped by `tests/scenarios.rs`, `fingerprint`, `validate` and `gallery` unless `RB_WIP=1`.
- Replace `US`/`GER` with neutral `Side(0)`/`Side(1)` plus army names from the pack. In `ScenarioConfig`, use `quality: [Quality; 2]` and `variants: Vec<String>`, with variants checked against the org tables' `unless`/`only`.
- Later (L): scenario terrain, forces and orders as TOML in `data/scenarios/`, with the Rust builder kept only for procedural terrain.

### R4. Harness split per subcommand (M; S for a mechanical first pass)

```
crates/harness/src/
  main.rs          ~60 lines: dispatch table [(name, fn(&[String]), help)]
  opts.rs          common flags (seed, runs, limit, scenario, pack/era, log, out, hz, quiet)
  cmd/{run,batch,ab,trace,probe,facing,cqb,drill,scale,replay,validate,gallery,lodcheck,check_pack}.rs
  devtools/{fingerprint,xab,memo,validate_quick}.rs
  export/{replay,trace,era_meta}.rs   # the viewer contract; owned with render/SCHEMA.md
  pool.rs, mem.rs
```

- Each command parses its own extra flags; `opts.rs` holds only the shared ones.
- Era-specific flags become `--quality`/`--variant`.
- The dispatch table is a single line per command. A new command touches `main.rs` once, with a one-line, conflict-light edit.

### R5. Validation metric registry (S)

Split validate.rs into `validate/{mod.rs,lethality.rs,battle.rs,line.rs}`. Each module exports `pub const METRICS: &[Metric]`, where `Metric { name, needs: Scope, f: fn(&Ctx) -> f64 }`. `prepare` checks band metric names against the concatenated list. Adding a metric then edits only the module that owns it. `check-pack` reuses the same list.

### R6. Split the hot Rust files by concern (M each; do them one at a time, after announcing it)

- `kernel.rs` (83 KB): follow the existing `kernel/musket.rs` precedent and make `kernel/{fire,throw,move,speech,melee,casualty,snapshot}.rs`. New mechanisms (tank, cavalry charge) arrive as new files plus one dispatch line.
- `individual.rs` (143 KB): it already has `individual/incoming.rs`. Add `individual/{assess,fire,cover,move,nerve,surrender}.rs`.
- `senses/lib.rs` and `senses/params.rs`: split params by subsystem (`params/{vision,hearing,close_order,…}.rs`) re-exported from `params`. Era-tuned groups move to pack data (R7).
- `tests.rs` (doctrine 78 KB, senses 55 KB): split into `tests/<topic>.rs` submodules so two agents adding tests don't conflict at the end of one file.
- `events.rs`: keep one enum. Add `#[non_exhaustive]`-style catch-alls (`_ =>`) in the export, trace and stats matches so a new event is a single-file edit outside core. The rebuild of all 8 crates cannot be avoided, but it takes about 2 s on fast.

### R7. Era-tuned parameters as pack data (L; M for the close-order subset only)

- Implement the promised `[params]` override. Each pack may set `NAME = value` (with grade and source). At pack load, resolve the overrides into the model structs: `HumanSenses` already holds params, so add an override pass there.
- Keep `Param` consts as defaults. Hot paths read a struct field, not a lookup.
- Start with the `CO_*` close-order block. It is Napoleonic-only and today lives in the shared senses file. Move doctrine thresholds in individual.rs to `DoctrineParams` as they are touched.
- Effect: calibrating one era stops moving every other era's fingerprint and stops editing the most-contended file.

### R8. Viewer as ES modules, no build step (M)

- `render/index.html` keeps only the shell: CSS link, DOM, and `<script type=module src="js/main.js">`.
- `render/js/`: `config.js` (BIOMES, SIDES, ERAS, UNIFORMS, TUNE), `math.js`, `decode.js`, `query.js`, `camera.js`, `sprites.js`, `gl.js`, `scene.js`, `frame.js`, `ui.js`, `input.js`, `loading.js`, `browser.js`. These follow the existing numbered sections. Section sizes are 13-46 KB, and UI at 46 KB should split into ui, input, loading and browser.
- `render/css/viewer.css`.
- Data goes to `render/catalogue/eras.json`, plus per-scenario presentation from the manifest (R3). A new era or scenario then needs no viewer edit.
- Coupling is low: there are only 6 top-level `let` lines of shared mutable state (camera, M/TER/SCENE, tNow/playing, inspect, drag, loadToken). Put them in one `state.js` object.
- Constraints: the page must be served over HTTP. That is already required for fetching replays, and `tools/shot.mjs` already serves `.js` as `text/javascript`. Use no bundler and no import maps.
- Separately: `render/replay.json` (2.3 MB) and `render/drill.json` (2.5 MB) are committed. Move them to git-ignored `render/gallery/`. `viewer/index.html` is the legacy viewer that README still points to: delete it or point README at `render/`.

### Ownership boundaries (after R2-R8)

| owner role | files (theirs alone) | shared touch points (one-line edits) |
|---|---|---|
| era agent (1916, Napoleonic, …) | `data/eras/<era>/**`, `sim/src/scenarios/<era>/**`, `docs/0x-<era>.md`, `sim/tests/<era>.rs` | none (build.rs registers; `[params]` overrides tuning) |
| doctrine-family agent (cavalry, armour crews) | `doctrine/src/<family>/**`, `data/eras/*/doctrine/*.toml` keys | `controller_for` dispatch line |
| mechanism agent (tanks, melee) | `kernel/<mech>.rs`, `effects/<mech>.rs`, `senses/<mech>.rs` | `events.rs` variant, kernel dispatch line |
| viewer agent | `render/js/**`, `render/css/**`, `render/catalogue/**` | `harness/export/**` + `render/SCHEMA.md` (the contract, owned jointly and versioned) |
| tools agent | `tools/**`, `harness/cmd/<new>.rs`, `harness/devtools/**` | `main.rs` dispatch line |
| docs | `docs/<own>.md` | `docs/08` table rows |

## 4. Top 10, prioritised

1. **R1a: `tools/commit.sh` with only your own files, a pathspec commit, and a build check of HEAD plus those files.** Ban `add -A`/`commit -a`. (S) This stops WIP capture and broken HEADs.
2. **R1b: build and test only HEAD plus your own files** (`refbin.sh --with … --test`, which another agent is extending now; finish and document it as the default loop). (S) This stops other agents' half-edits and panicking WIP tests from reaching you.
3. **R1c: a private target dir per agent and a CPU slot lock (`tools/heavy.sh`, nice, `--exclusive` for timing).** (S) This ends target-dir races and makes timings reproducible.
4. **R2: `rb check-pack`, packs read from disk in development, and `include_str!` moved to a leaf `rb-packs` crate.** (S) Pack, doctrine and band authoring needs no rebuild: today a TOML edit costs 15 s release and rebuilds doctrine, sim and harness.
5. **R3a: presentation metadata and a `status: Wip` field on `Scenario`, carried in the manifest.** Delete `kind_of`/`limit_for` and the viewer `CAT`/`SCENARIO_BIOME`. (S-M) This removes three registries every scenario author edits today, and WIP scenarios stop breaking the all-scenario tests.
6. **R3b: one file per scenario under `sim/src/scenarios/<era>/`, registered by build.rs.** (M) A new scenario touches no shared file.
7. **R4: harness main.rs split into `cmd/*`, `opts.rs` and `export/*`; generic `--quality`/`--variant`.** (M) This is the most-committed file (23 commits in 3 days).
8. **R8: viewer as ES modules plus a catalogue JSON.** (M) Viewer work stops colliding with scenario and era work. Also stop committing the 5 MB of replay JSON.
9. **R5: validation metric registry modules.** (S) A new metric touches one module.
10. **R6 and R7: split kernel.rs, individual.rs, senses params and tests.rs by concern, then move era-tuned params and doctrine thresholds into pack `[params]` and `DoctrineParams`.** (M per file; L for the full `[params]` work) These are the remaining hot spots for mechanism and calibration agents. Do them one file at a time, announced in the claims file, because the split itself is a collision magnet.
