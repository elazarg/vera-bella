# 05 — Performance: where the time goes, and the plan for the next 10–100×

Status: December 2026. The measurements below were taken with `rb run --profile` (stage timers,
`crates/sim/src/profile.rs`) and with valgrind/callgrind instruction counts (Ir). perf is not
available on the development machine. Competing jobs made wall times noisy. **Ir is the progress metric.** On a quiet core, 1 G Ir ≈ 0.24 s (baseline bocage:
5.79 G Ir for 300 s × 75 men; 213× real time).

## 1. How to measure

- `rb run --scenario S --seed N --profile [--quiet]` prints, per pipeline stage:
  - seconds, share, µs per man-second and calls;
  - decisions taken.

  The timers cost one `Instant::now()` pair per stage per tick. They are off (`None`) unless
  `--profile` is set.
- `rb batch --scenario S --runs 12` prints the `speed:` line (× real time per core).
- Callgrind on a 300 s run:

  ```
  CARGO_PROFILE_RELEASE_DEBUG=true cargo build --release
  valgrind --tool=callgrind rb run --scenario bocage --seed 1 --limit 300 --quiet
  ```

  Then use `callgrind_annotate --inclusive=yes` and `--tree=calling`.
- Bit-exactness:
  - `--features rb-core/legacy-numerics` builds the former arithmetic (§4). Compare
    `rb run --log` timelines (strip the `speed`/`cpu` lines) of all scenarios, seeds 1–3,
    against a build without the change.
  - Everything in §3 except the two `FAST_NUMERICS` items gives identical timelines with or
    without the feature.

## 2. Where the time goes (Entity tier, full fidelity)

Bocage, seed 1, first 300 s (75 men). Lanzerath, seed 1, first 300 s (158 men).

| | bocage before | bocage after | lanzerath before | lanzerath after |
|---|---:|---:|---:|---:|
| total Ir | 5.79 G | 2.24 G | 16.8 G | 8.42 G |
| Ir per man-second | 257 k | 100 k | 354 k | 178 k |
| perceive (senses) | 33 % | 46 % | 43 % | 65 % |
| — friend pass (seeing own men) | 16 % | 21 % | 31 %* | 37 % |
| — smoke transmittance | 6 % | 9 % | 35 %* | 31 % |
| integrate (beliefs, situation) | 27 % | 23 % | 27 % | 17 % |
| controllers (doctrine) | 32 % | 19 % | 22 % | 8 % |
| comms | 3 % | 3 % | 3 % | 5 % |
| movement, ballistics, physiology, rest | < 5 % | < 5 % | < 5 % | < 5 % |

\* Overlapping: in Lanzerath most smoke queries come from the friend pass.

"Before" is the code at the start of this work. "After" includes other work that landed in the
meantime (perception rewrite, excavations). Part of the Lanzerath gain is the perception
rewrite; the same-tree comparison is in §3.

Stage timers, bocage seed 1 (full 736 s run, after; loaded machine):
- perceive 54 % (44 µs/man-s);
- controllers 19 % (15);
- integrate 16 % (13);
- comms 3 % (2.5);
- views 3 % (2.5);
- movement 2 % (1.6);
- every other stage under 1 %.

The kernel stages outside senses, doctrine and comms cost under 3 µs per man-second together.
**The simulator's cost is perception, belief integration and decision-making, in that order.**

Heaviest single functions after the work (bocage, inclusive):
- `friend_pass` 21 %;
- `situation::update` 12 %;
- `Clearance::sight` 9 %;
- `Individual::assess` 8 %;
- smoke transmittance 9 %;
- `Terrain::ground` 4 %.

## 3. What was done (exact: same timelines, bit for bit)

- **Wall index** (`crates/core/src/wallgrid.rs`).
  - Wall queries were linear scans over every wall, and they ran per person per decision:
    `prepared_position`, `protected`, `wall_behind`, `cover_near`, sight-line wall crossings.
  - Point and box queries now use a 25 m uniform grid. Segment queries use a bbox-prefiltered
    scan (grid rows when there are more than 256 walls).
  - Candidates come in ascending wall index, so float accumulation order and tie-breaking are
    unchanged.
- **Sight-line block maxima in `Terrain::sight`.** This is the scheme `rb_senses::clearance`
  already uses: a run of samples provably above every ground node and vegetation top it can
  touch is skipped.
- **Exact distance comparisons without `hypot`** (`V2::dist_lt`, `dist_le`). A squared test
  with a 1e-9 relative margin decides; the exact comparison runs only inside the margin.
  - Used in senses (context radius, tracer and strike tests) and in smoke `depth_along`.
- **Smoke.**
  - Clouds whose 3σ box misses the segment's box are skipped before the ground lookup
    (`SmokeCloud::misses_box`).
  - `World::index_smoke` / `smoke_transmittance_on` (`crates/core/src/smokeindex.rs`) cache the
    ground under each cloud per tick, for every caller.
  - Perception stops summing once a line is surely opaque. Every caller tests against
    `SMOKE_OPAQUE` before using the value.
  - `erf(4)` is a constant at the cap.
  - A spatial grid of clouds was tried and was slower: a plume's puffs are compact and the
    queried lines cross it.
- **Senses bookkeeping.**
  - Per-observer friend index (`Noticed::fidx`) and seen-posture index, replacing linear
    searches in `situation::update` and `integrate`.
  - Sector test by dot product (no `atan2` per pair).
  - A cheap necessary test before the friendly-fire bearing test of heard shots.
- **Comms.** The terrain sight query is skipped when the voice or whistle outcome is already
  decided by the open-air level.
- **Doctrine.** Preallocated scratch vectors in `assess`.

Same-tree result (current tree; reference = these edits reverted, legacy numerics), callgrind,
seed 1, 300 s:

| | reference | after | factor |
|---|---:|---:|---:|
| bocage | 5.63 G Ir | 2.24 G Ir | 2.5× |
| Lanzerath | 11.96 G Ir | 8.42 G Ir | 1.4× |

Lanzerath is dominated by the friend pass through smoke (§8).

Wall clock (12 runs, shared machine under load, so ratios only):

| | bocage | lanzerath |
|---|---:|---:|
| before | 112× | 64× |
| after | 210× | 92× |

The earlier quiet-machine baseline was 213× bocage, 71× Lanzerath.

## 4. Rounding-level changes (`FAST_NUMERICS`, feature `legacy-numerics`)

`rb_core::FAST_NUMERICS` (default on) selects two shortcuts. Both change results only at the
last bits:
- `V2::len` by `sqrt(x² + y²)` instead of `hypot`. `hypot` was 18 % of all instructions at the
  start.
- `voice_reach` by safeguarded Newton (about 4 `log10` calls) instead of 50 bisection steps.

Their effect on behaviour was checked with the same tree and the same seeds, fast against
`--features rb-core/legacy-numerics`:
- Timelines: 15 of 18 fingerprints identical. Bocage seeds 1–3 diverge after a rounding-level
  difference and then evolve chaotically.
- `rb batch --scenario all --runs 24`: every outcome share and every median within noise, max
  |z| = 1.55 (bocage "attacker broken" 25 % → 8 %, n = 24). Hedgerow, counterattack, Lanzerath,
  Brécourt and meeting statistics are unchanged.
- `rb validate --runs 24`: the same 8 bands missed with and without the feature, values within
  ±0.01.

## 5. Budget: what 3000× (and beyond) requires

3000× real time per core for a 75-man fight is 1/(3000 × 75) s = **4.4 µs per man-second**,
about **18 k Ir per man-second**. The current cost is 100 k (bocage) to 178 k (Lanzerath). The
next 5–10× cannot come from tuning the same work. It has to come from doing less of it, at
documented rates (docs/04 §4).

Per-man-second budget at the 3000× target, against today:

| subsystem | today (k Ir / man-s, bocage) | budget | lever |
|---|---:|---:|---|
| perception: enemy vision | 20 | 4 | see §6.1 |
| perception: friend pass | 19 | 2 | see §6.1 |
| perception: fire, sound | 4 | 1 | — |
| integrate / situation | 22 | 4 | see §6.2 |
| controllers (doctrine) | 18 | 4 | see §6.3 |
| views (self, billet) | 3 | 0.5 | build once per decision rate, reuse |
| comms | 3 | 1 | cache voice/whistle reach per (speaker, listener cell) per second |
| kernel physics (move, fire, physiology, smoke) | 3 | 1.5 | already cheap; SoA if it grows |
| **total** | **≈ 95** | **18** | |

Levers by subsystem:
- Enemy vision: perceive at 1 s instead of 0.5 s outside contact. Cells at a coarse rate
  (P8), refined near contacts.
- Friend pass: refresh friend cues and line of sight every 2 s instead of 0.5 s;
  dead-reckon between refreshes.
- Integrate / situation: recompute the situation estimate at the decision rate of the billet,
  not every perceive tick.
- Controllers: decision rates per echelon (rifleman 0.5 s in contact, 2 s otherwise; squad
  leader 1–2 s; platoon leader 5 s).

## 6. Plan for the next 10–100×

Ordered by expected gain per unit of risk. Every change that alters results is a named,
parameterised rate with a documented default, statistically checked as in §4.

1. **Rates (docs/04 §4), about 3–5×.** The perceive / integrate / decide period is one global
   5 ticks (0.5 s). Make it per person and per state:
   - in contact (fired on, enemy seen within 30 s): 0.5 s;
   - alert: 1 s;
   - quiet: 2 s;
   - echelon multipliers for leaders' planning layers (platoon leader 5 s).

   Most man-seconds in every scenario are quiet or alert. The friend pass separately at 2 s.
   Expected cost: about 25–35 k Ir per man-second.
2. **Per-pair caches across ticks, about 1.5×.**
   - Line-of-sight results between pairs that moved less than a cell (both ends) are reused,
     with a refresh period. The senses friend cache does this already
     (`FRIEND_LOS_REFRESH_CALLS`); extend it to enemy pairs.
   - Smoke transmittance per pair, refreshed with puff release.
3. **Transcendentals, about 1.2×.** `exp`, `log10`, `pow` and `atan2` are still 10–15 % of Ir:
   - noise and signal levels in power units instead of dB, where only comparisons are needed;
   - bearings as unit vectors (as the sector test now does);
   - a fast `exp` for optical depth.

   These are rounding-level changes and go under `FAST_NUMERICS`.
4. **Data layout, about 1.3×.** Persons are an array of large structs. Perception touches
   position, posture and side for every pair. A per-tick structure-of-arrays snapshot (senses
   builds part of one) with a spatial hash per side makes the pair loops cache-resident and
   prunes out-of-range pairs before any geometry.
5. **Parallelism, not counted in "per core".** Perceive and decide are per-person functions of
   one world snapshot. The two-phase `decide` already separates proposal from application.
   They parallelise over persons with deterministic merge order (P7 holds: no shared RNG).
   About 4× with six parallel tasks for battalion-scale runs.

Items 1–4 together reach the 18 k budget. Beyond that, 10–100× more comes only from the
coarse tiers (§7).

## 7. The Element tier today, and what P9 needs at war scale

Measured with `rb lodcheck` and callgrind on hedgerow, where both platoons start about 1 km
apart and are Elements until 90 s.

- **Consistency:** `rb lodcheck --runs 24` (hedgerow, paired seeds, coarse-enabled minus
  all-fine) **fails on first shot**, which comes earlier when coarse-enabled:
  - current tree: −25.3 ± 2.0 s;
  - original baseline: −17.5 ± 3.7 s. The baseline also failed on German incapacitated and
    German rounds.

  Casualties, rounds and outcome are consistent on the current tree. This predates the
  performance work: the reference build reproduces it to within the numbers above.

  A likely cause is the refinement instant: members resume individual perception only when a
  unit refines at 800 m, so first detection timing depends on the switch. It needs fixing
  before the tier is extended.
- **Cost:** hedgerow, first 89 s:

  | | Ir |
  |---|---:|
  | coarse-enabled | 740 M |
  | all-fine | 746 M |

  **The Element tier saves under 1 %.** The reasons:
  - Only units with members and no children coarsen, plus HQs. In hedgerow these are the two
    platoon HQs; whether the squads coarsen depends on the policy distances (800/1000 m)
    against the start positions.
  - Element members still perceive and integrate at full rate. Only their bodies (movement)
    and non-leader decisions are replaced. Perception and integration are 60–70 % of the cost.
  - `element_step` itself is about 1.5 k Ir per unit per tick (15 k Ir per unit-second, about
    4 µs), so it is already cheap.

What the coarse tiers must deliver (P9, framework §13a):

| scale | men | target speed | CPU per sim-second | Entity share | requirement |
|---|---:|---:|---:|---|---|
| battalion attack | 800 | 100× real time per core | 10 ms | 20 % | Entity at 18 k Ir/man-s (≈ 4.4 µs) leaves ≈ 3 ms for 640 coarse men |
| division front | 10 000 | 10× real time per core | 100 ms | 5 % | 500 Entity men ≈ 2.2 ms; ~600 elements must fit in tens of ms |

For the battalion, ≈ 3 ms for 640 coarse men means ≤ 5 µs per coarse man-second, or
**≤ 50 µs per squad-element-second**. For the division front, that is **≤ 50 µs per
element-second** for perception, decisions and movement of the element together.

Required changes to the Element tier:
1. **No member perception in an Element.** The element perceives as one observer: the leader's
   eye, plus a coverage rule for the element's frontage. Integration writes the leader's
   belief. Members' beliefs are refreshed on refinement from the leader's (and that seeding is
   a declared invariant).
2. **Element perception at the element rate** (2–5 s), against enemy units or elements as
   single targets with a size-dependent signature.
3. **Leader decisions at the echelon rate** (squad leader 2 s, platoon leader 5 s), and
   `assess` / `situation` evaluated for the element, not per member.
4. **A higher tier for war scale** (platoon/company as one element, closed-form attrition and
   movement) at ≤ 10 µs per element-second. It is used only beyond detection range plus the
   look-ahead.
5. **Policy coverage:** squads, not only leaf HQs, must be eligible. `refine_m` should be
   derived from the actual detection range bound and look-ahead rather than fixed.

## 8. Recommendations for the senses crate (owner: perception)

1. Friend pass (21–37 %): refresh friend cues and line of sight at a rate parameter (2 s);
   reuse the cached transmittance between refreshes. The smoke part of the friend pass
   dominates Lanzerath.
2. Smoke per pair: cache transmittance per (observer, target) with the puff-release interval
   as the refresh. `World::smoke_transmittance_on` with `World::index_smoke` (core) already
   removes the per-query ground lookups. Comms and effects can use the same API.
3. `situation::update` (12 %):
   - `main_threat` is evaluated several times per update; compute it once.
   - Run the update at the decision rate.
4. `enemy_cues`: replace `atan2`/`angle` with unit-vector dot products, as done for the sector
   test.
5. Use `Terrain::sight_run` (core) or the shared block maxima instead of a second copy in
   `Clearance`. It is the same structure, built twice.
