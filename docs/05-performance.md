# 05 — Performance: where the time goes, and the plan for the next 10–100×

Status: December 2026. Round 2 (per-person rates, pair caches, a working Element tier) is in
§9, round 3 (pair-loop index, doctrine memos, smoke arithmetic) in §10; §2–§7 describe the
state before them. The measurements below were taken with `rb run --profile` (stage timers,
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
- `exp` in the smoke optical depth by `rb_core::exp_fast` (round 3, §10.3).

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

- **Consistency (fixed in round 2, §9.3):** `rb lodcheck --runs 24` (hedgerow, paired seeds, coarse-enabled minus
  all-fine) **failed on first shot**, which comes earlier when coarse-enabled:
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

Status after round 3 (§10): items 1, 2, 3 and 5 are done; item 4 is done for the cone test.
The `enemy_cues` bearings were left as they are: they cost 0.03 % of Ir (§10.1).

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

## 9. Round 2 (December 2026): rates, pair caches, a working Element tier

Measured against a **reference build** = the same tree (including the doctrine calibration work
landed meanwhile) with the round-2 hunks removed. Ir are means over seeds 1–3 (single-seed Ir
are not comparable once timelines diverge: the bocage seed-1 reference had no smoke in its first
300 s, the new build had some).

### 9.1 Result

| first 300 s | reference | round 2 | gain |
|---|---:|---:|---:|
| bocage, seeds 1/2/3 (G Ir) | 2.17 / 2.65 / 2.21 (mean 2.34) | 2.04 / 2.39 / 2.00 (mean 2.14) | 1.09× |
| lanzerath, seeds 1/2/3 (G Ir) | 10.92 / 9.90 / 10.57 (mean 10.46) | 8.72 / 10.19 / 8.73 (mean 9.21) | 1.14× |
| bocage with `alert_s` = 1 s (not the default, see §9.2) | | 2.03 / 1.98 / 2.06 (mean 2.02) | 1.16× |
| meeting, all units Element from ~100 s, 300 → 600 s | — | 55 k Ir per squad-element-second (≈ 10 µs) | vs 0.92 M Ir per fine squad-second: 17× |

**The 5× target for full fidelity (bocage ≤ 0.45 G) was not reached.** The reason is
measured, not guessed: in bocage and Lanzerath nearly every man is legitimately in contact or
alert for the whole first 300 s (bocage: contact 46 %, alert 50 %, quiet 4 % of man-steps; mean
perception interval 0.68 s with `alert_s` = 1 s; with the default 0.5 s nearly every man-step
is at the full rate). The per-state rates cannot save where the state is "in contact", and
slowing alert men moved bocage outcomes (below). The remaining cost per man-step (≈ 57 k Ir) is spread over
friend pass (≈ 26 %), integrate (≈ 20 %, of which situation ≈ 9 %), controllers (≈ 19 %), smoke
(≈ 13 %) and enemy sight lines (≈ 10 %); none dominates. Further gains need the structural items
of §6 (SoA + spatial hash, transcendentals) and doctrine-side decision rates (controllers are
owned by the doctrine work), not more caching.

Callgrind, bocage seed 2, first 300 s, inclusive (round-2 column measured with `alert_s` = 1 s):

| function | reference | round 2 |
|---|---:|---:|
| total | 2.65 G | 1.98 G |
| perceive | 1.42 G | 1.02 G |
| — friend pass | 0.71 G | 0.51 G |
| — smoke transmittance | 0.47 G | 0.26 G |
| — `Clearance::sight` | 0.26 G | 0.20 G |
| integrate | 0.53 G | 0.39 G |
| — `situation::update` | 0.27 G | 0.18 G |
| controllers | 0.44 G | 0.38 G |
| `billet_view` | 0.04 G | ≈ 0 (cached) |

### 9.2 Levers (each a named parameter with a realism note in the code)

1. **Per-person, per-state rates** (`kernel::Rates`, `kernel::engagement`, `Sim::schedule`).
   A man perceives, integrates and decides every `contact_s` 0.5 s in contact (fired or struck
   within 10 s, rushing, nerve not steady, an enemy seen within 5 s, or an enemy believed within
   `contact_near_m` 150 m), `alert_s` when alert (fire noticed within 60 s, or any hostile
   contact), `quiet_s` 2 s otherwise. **`alert_s` defaults to 0.5 s**: at 1 s, bocage over 72
   seeds moved from 50 % to 71 % defender broken (z 2.6), outside noise; at 0.5 s, 64 % (z 1.7).
   The scheduling machinery itself is exact (all periods 0.5 s gives timelines bit-identical to
   rates off); the mechanism of the 1 s shift is not yet identified. Leaders ≤ `leader_s` 1 s (docs/04 §4). Deterministic stagger
   by roster index. Wakes: rounds at him or a blast within 50 m, an addressed message, a shot
   within 200 m while quiet, first look. Between due steps a man is LISTENING: what he hears is
   kept for his next integration, which runs over his own interval (`Schedule::since`).
   `contact_near_m` was added after the first z-run: without it Brécourt (close assault) moved
   from 62 % to 96 % attacker broken (z 2.8); with it, within noise.
2. **Friend cues** (`FRIEND_REFRESH_S` 2 s; `FRIEND_REFRESH_NEAR_S` 1 s within 50 m or in the
   watched sector). Re-read sooner when attention moves onto or off him, and every step while he
   throws (a grenade must not go unseen). Sight line and smoke between comrades at most every 2 s.
3. **Smoke per (observer, target) pair** (`SMOKE_PAIR_REFRESH_S` 1.5 s, half the puff interval;
   same 2 m cells; reset when a canister lands), plus an exact union-bbox prefilter in
   `smoke_transmittance_on`.
4. **situation / clearance**: `main_threat` once per update; integrate constants per interval;
   enemy cone test by dot product; `Clearance` uses core's block maxima through
   `Terrain::sight_runs` (one setup per line). `enemy_cues` still calls `atan2` for bearings
   (≈ 2 % of Ir; open).
5. **BilletView cache**: rebuilt only when the organisation fingerprint (who can act, is a
   casualty, carries a message, is broken) changes; exact.

### 9.2a Outcome checks (reference vs round 2, 24 seeds; bocage 72)

- `rb batch`-equivalent per-seed runs, two-proportion z for outcome shares, Welch z for means:
  - lanzerath, brécourt: all |z| < 1.8;
  - bocage (72 seeds): defender broken 50 → 64 % (z 1.7), defender held 8 → 1 % (z −1.9), first
    shot 36.6 → 38.3 s (z 2.3), duration 1009 → 891 s (z −2.6); casualties and rounds |z| ≤ 1.1;
  - hedgerow, meeting, counterattack: the reference itself carries the old Element artefact,
    so they are compared with the reference run all-fine (`--no-lod`): all |z| ≤ 1.3 except
    counterattack US incapacitated 7.8 → 5.5 (z −2.0) and US rounds 311 → 370 (z 2.1). Against
    the coarse-enabled reference, first shot moves +25 s (hedgerow), +54 s (meeting), +88 s
    (counterattack): that is the lodcheck fix.
  - relay: same outcome, 145 → 147 s.
- `rb validate --runs 24`: the same bands missed as the reference (lower-limb share, hits under
  183 / 274 m, rounds per hit, Brécourt ×4); "killed / men hit" 0.41 (miss) → 0.39 (ok).

### 9.3 Element tier

- Members of an Element unit (except its leader and detached runners) are INACTIVE: they
  neither perceive, integrate nor decide. The leader's controller still runs and steers the
  element. He perceives at `element_s` (2 s) or faster, searching for all able members
  (`Schedule::eyes`: his detection hazard times their number) and reading his own men by
  presence (no sight line per comrade).
- `element_step` runs every `Periods::element` (1 s) with the Entity speed law (Tobler slope,
  vegetation; speed from the leader's load, mobility and fatigue) and books energy, fatigue and
  breath as the kernel does.
- Refinement seeds members' beliefs from the leader's (contacts, fire noticed, threat bearing,
  comrades' positions). `fidelity::invariants()` is still asserted on every switch.
- Coarsening needs a steady layout (`settle_s` 30 s within `settle_m` 3 m of the leader); a
  leader's move from rest refines the unit first; coarsening clears members' own move orders.
- Cost: 55 k Ir ≈ 10 µs per squad-element-second (target ≤ 50 µs), measured on meeting with all
  units coarse from 100 s (Ir 300 → 600 s over 8 elements). The fine equivalent is 0.92 M Ir.

**lodcheck** (24 paired seeds, coarse-enabled minus all-fine), reference → round 2:
- hedgerow first shot −25.1 ± 1.7 s, German incap and US rounds DIFFERENT → all consistent (no
  unit coarsens before contact any more: the steadiness rule);
- meeting first shot −52.5 ± 1.2 s, German incap and rounds DIFFERENT → +1.3 ± 0.3 s, everything
  else consistent (units coarsen at 60–100 s and refine at 125–150 s);
- counterattack first shot −95.6 ± 71.6 s → consistent.

**lodcheck cause.** The first shot came 25 s (hedgerow) and 52 s (meeting) early with coarse
enabled, for three reasons found in turn:
1. Units coarsened at t = 0 with their compact start layout, while in the fine model an HQ
   strings out 40–60 m behind its platoon leader within the first minute. The coarse platoon
   leader was further forward and did not wait for his messengers, so the German MG saw him
   first. Fixed by the steadiness rule and refine-on-start.
2. The element moved at a different speed than the fine unit (no slope/vegetation; slowest
   member instead of the leader) and did not book fatigue, so after refinement the fine leader
   was fresher and faster. Fixed by the Entity speed law and fatigue booking in `element_step`.
3. Element members perceived nothing and the leader's single search was weaker than 10 pairs of
   eyes: refinement then started from a weaker picture. Fixed by element-level perception
   (`eyes`) and belief seeding.

### 9.4 Next plan

1. Structure-of-arrays snapshot per tick and a spatial hash per side for the pair loops
   (friend pass, enemy vision): expected 1.3–1.5×.
2. Decision rates inside doctrine (assess / plan at the echelon rate; the kernel now provides
   `Schedule`): controllers are 19 %.
3. `FAST_NUMERICS`: `atan2` in `enemy_cues`, `exp` in smoke depth (≈ 8 % of Ir in smoky runs).
4. Element tier: let squads coarsen at the start of approach marches (the steadiness rule now
   delays it by 30 s), and derive `refine_m` from the detection-range bound.

## 10. Round 3 (December 2026): pair-loop index, doctrine memos, smoke arithmetic

Reference: the same tree with the round-3 hunks removed (built from a copy, as in §9). Ir means
over seeds 1–3, first 300 s, callgrind.

### 10.1 Result

| first 300 s | reference | round 3, exact part only | round 3 | gain |
|---|---:|---:|---:|---:|
| bocage, seeds 1/2/3 (G Ir) | 2.028 / 2.195 / 2.014 (mean 2.079) | 1.826 / 1.975 / 1.816 (1.872) | 1.826 / 1.958 / 1.814 (mean 1.866) | 1.11× |
| lanzerath, seeds 1/2/3 (G Ir) | 8.039 / 9.787 / 9.995 (mean 9.274) | 7.835 / 9.153 / 9.347 (8.778) | 7.512 / 8.917 / 9.142 (mean 8.524) | 1.09× |
| Ir per man-second | bocage 92 k, lanzerath 196 k | | bocage 83 k, lanzerath 180 k | |

"Exact part only" is round 3 with `exp_fast` switched off: its timelines are bit-identical to the
reference, so its per-seed Ir compare directly. **The structural plan of §9.4 gave 1.1×, not the
1.3–1.5× expected**, and the reasons are measured:
- At platoon scale there is nothing for a spatial index to prune. Every enemy is inside the
  1200 m visual range and nearly every comrade inside the 60/150 m friend ranges (27 friends per
  observer in bocage). The pair loops' cost is the work done per *valid* pair, not the visiting
  of pairs. Callgrind counts instructions, not cache misses, so the locality of a
  structure-of-arrays layout does not show in Ir either.
- `atan2` in `enemy_cues` is 26 calls per 300 s in Lanzerath (0.03 % of Ir); left unchanged. The
  `atan2` that costs (1.4 % in Lanzerath) is in the heard-shot association in `integrate` (below).
- libm's `exp` is already cheap (≈ 50 Ir a call). A polynomial `exp` of the same accuracy is no
  cheaper; only the table method below is.

Inclusive Ir per stage (M), reference → round 3, on seeds whose timelines are identical:

| stage | bocage seed 2 | lanzerath seed 1 |
|---|---:|---:|
| total | 2195 → 1958 | 8039 → 7512 |
| perceive | 1010 → 907 | 5471 → 5118 |
| — friend pass | 519 → 473 | 3166 → 2771 |
| — smoke transmittance | 172 → 131 | 2243 → 1638 |
| — `Clearance::sight` | 148 → 153* | 1435 → 1487* |
| integrate | 513 → 507 | 1187 → 1145 |
| — `situation::update` | 252 → 252 | 477 → 477 |
| controllers | 466 → 337 | 755 → 623 |
| — `assess` | 151 → 100 | 279 → 219 |
| — `personal` | 41 → 19 | 59 → 32 |
| — `area_target` | 61 → 39 | 92 → 50 |
| comms | 50 → 50 | 272 → 272 |

\* Same calls (246 447 in Lanzerath), same results; the inlining of `Terrain::sight_runs` moved.

### 10.2 What was done (exact: same timelines, bit for bit)

- **Pair-loop index** (`crates/senses/src/pairs.rs`). Per step: a structure-of-arrays snapshot
  (position, side, friend range²), the present men per side and, per side, the present men of the
  other sides, all ascending. A due observer visits the other sides' men and finds his comrades
  within the friend ranges by a scan of his side's list or, for a side of `HASH_MIN_SIDE` (96) or
  more men, by a uniform spatial hash (cell ≥ the 150 m friend range, 3×3 cells). Candidates come
  in ascending index, so percepts, cache updates, draws and sums keep their order. The full loop
  cleared a comrade's in-view time (`fdwell`) at every step he was out of range; that is now
  done lazily on his return (`ostep` / `fseen`), with the same values. Test:
  `pairs::tests::friends_near_matches_brute_force`. The hash pays only at company scale and above.
- **Friend pass**: the throwing test reads the step's snapshot instead of the person record, and
  a cached reading is copied out only when reused.
- **Smoke transmittance** (`smokeindex.rs`, `world.rs`): the clouds' 3σ boxes are precomputed
  contiguously and the segment's box is hoisted out of the loop; `depth_along` computes the
  closest point once (it was computed twice) and the chord length from the same vector. Blocks of
  16 consecutive puffs with a union box were tried and cost more (+2 % in Lanzerath): a queried
  line crosses most of the plume.
- **Heard-shot association** (`integrate.rs`): each contact's bearing offset is computed once (it
  was recomputed inside every `min_by` comparison) after a cheap necessary range-ratio test.
- **Doctrine memos** (`doctrine/src/util.rs`, `TerrainMemo`). A man who holds still asks the same
  questions at every decision. `prepared_position`, `fighting_spot`, `Terrain::cover_near` and
  voice reach are memoised per controller, two entries each, keyed on the bits of their
  arguments, and checked against the map's identity and shape. In `area_target` the friends
  outside the unit are read once instead of three times. Controllers: −28 % (bocage), −17 %
  (Lanzerath).

Checks: `rb run --log` and `rb trace` of all 8 scenarios, seeds 1–3, 600 s, identical with
`--features rb-core/legacy-numerics` against the reference (48 of 48 files). The same holds
with the hash forced on for every side (`HASH_MIN_SIDE` = 1).

### 10.3 `exp_fast` (a `FAST_NUMERICS` item)

`rb_core::exp_fast` is used for the three exponentials of `SmokeCloud::depth_along` (the
Gaussian and the two in the A–S `erf`). It is a table method, 2^(j/64) by table, a degree-5
polynomial and the exponent added into the bits. Relative error is below 1e-15 against libm,
checked on [−20, 0] (test `exp_fast_matches_libm`). Lanzerath depth_along: 1529 → 1205 M Ir;
total −2.9 %.

Effect on behaviour (same tree, reference vs round 3, default numerics):
- `rb run --log` / `rb trace` fingerprints: 48 of 48 identical.
- Per-seed summaries (outcome, duration, first shot, incapacitated and rounds per side) of bocage
  (72 seeds), Lanzerath, Brécourt, hedgerow, meeting and counterattack (24 seeds each): every
  seed identical, so every z = 0. At this accuracy the smoke values never fall on the other side
  of a threshold in these runs; the item stays behind the feature because that is not guaranteed.

No lever that changes results was added in this round.

### 10.4 Where the cost is now, and the next plan

Bocage, 83 k Ir per man-second, against the 18 k budget:
- perception 46 %, half of it the friend pass;
- integrate 26 % (situation 13 %);
- controllers 17 %;
- comms 3 %.

Lanzerath, 180 k: perception 68 % (friend pass 37 %, smoke 22 %, sight lines 20 %, mostly comrades'),
integrate 15 %, controllers 8 %, comms 4 %.

The dominant cost is per-comrade traffic. Every man emits a `SawFriend` percept for each of about
27 comrades at every perception step. Each one costs about 230 Ir in the friend pass, plus its
handling in `integrate` and `situation` (evidence added per percept). Exact work can no longer
remove it; rates must.

1. **Comrade percepts at the cue rate** (result-changing, a named parameter). Emit `SawFriend`
   only when the comrade's reading is refreshed (`FRIEND_REFRESH_S` / `_NEAR_S`), keep his
   believed position by presence between readings, and weight situation evidence by the interval
   instead of per percept. Expected: friend pass −50 %, integrate −30 %, together about 1.4×. Check
   with z-scores as in §9.2a.
2. **Smoke as fewer, larger clouds** (result-changing). A plume of a few hundred puffs is summed
   per sight line. Merge aged neighbouring puffs by moment matching (same total depth, combined
   σ). Lanzerath smoke 22 % → a few %.
3. **Comrades' sight lines** (most of Lanzerath's 20 %): refresh by movement (cell change of either end)
   rather than by the 2 s clock alone, and share one trace for both directions of a pair.
4. **Enemy index at war scale.** The 1200 m visual range covers a platoon fight, so enemies are
   not hashed now. At battalion scale use a coarse hash per side, with the lazy clearing of
   tracks that `fseen` does for `fdwell`.
5. **Parallel perceive and decide** over persons (deterministic merge order), and the Element
   tier items of §9.4 (squads coarsen on approach marches; `refine_m` from the detection bound).

