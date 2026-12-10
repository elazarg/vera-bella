# 05 — Performance: where the time goes, and the plan for the next 10–100×

Status: December 2026. Round 2 (per-person rates, pair caches, a working Element tier) is in
§9, round 3 (pair-loop index, doctrine memos, smoke arithmetic) in §10, Elements on the march
(fidelity policy from the detection bound, scale test) in §11; §2–§7 describe the
state before them. The measurements below were taken with `rb run --profile` (stage timers,
`crates/sim/src/profile.rs`) and with valgrind/callgrind instruction counts (Ir). perf is not
available on the development machine. Competing jobs made wall times noisy. **Ir is the progress metric.** On a quiet core, 1 G Ir ≈ 0.24 s (baseline bocage:
5.79 G Ir for 300 s × 75 men; 213× real time).

## 1. How to measure

- `rb run --scenario S --seed N --profile [--quiet]` reports elapsed seconds per stage,
  share of measured kernel time, elapsed microseconds per simulated person-second, and calls.
  Person-seconds use the roster present on each tick. `PlatformSenses` has its own row in runs
  with vehicles. Older profiles included it in `Integrate`. Stage timers are enabled by
  `--profile`. The engagement percentages count person slots each time the perception
  schedule is built, including people waiting for their next look.
- `rb batch --scenario S --runs 12` reports total simulated seconds divided by the sum
  of individual run wall times. For batch throughput, divide the simulated seconds by the
  elapsed time of the whole batch. For local jobs the queue record gives process CPU seconds
  and wall time. The CPU field for a remote job measures the local SSH wrapper.
- `rb scale --platoons N --minutes M [--no-lod] [--profile]` marches N rifle platoons (9 a
  battalion, 27 a regiment) out of contact and prints the real-time factor, the Element share
  and the refinements (§11).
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

## 11. Round 4 (December 2026): Elements on the march

Goal (§9.4 item 4, §10.4 item 5): squads and HQs stay Elements while they march out of contact,
not only at rest, with `refine_m` derived from the detection bound, and a scale test for a
battalion and a regiment. Code: `crates/sim/src/fidelity.rs` (policy, Element model), the
refinement hooks in `crates/sim/src/kernel.rs` (`decide`, `deliver`), scenarios `approach` and
`march` and the synthetic `march_world` in `crates/sim/src/scenario.rs`, `rb lodcheck` and
`rb scale` in `crates/harness/src/cmd/{lodcheck,scale}.rs`.

### 11.1 The policy now

**Distances from the detection bound.** `FidelityPolicy::derived(detect_m, period_s)`: refine at
`detect_m` + look-ahead, where the look-ahead is both sides closing at a rush (4.2 m/s) for two
policy periods (the check runs every 5 s and refinement must come first). With the senses'
`MAX_VISUAL_RANGE` of 1200 m: **refine at 1284 m, coarsen beyond 1484 m** (were fixed 800 / 1000 m).
No opponent can see a member of an Element. The distance is a lower bound, the leader's distance
less the unit's radius, so the check is linear in the number of opponents.

**Coarsen** (every policy period) when all of these hold: the layout has been steady for
`settle_s` 30 s (at rest or on the march); no able opponent within 1484 m; not fired on for 120 s
(belief and rounds at a member); the leader believes no hostile within 1484 m; no seat or focus.

**The Element on the march** (`element_step`, every 1 s):
- moves along the leader's route by the Entity speed law (load, fatigue, mobility, Tobler slope,
  vegetation), steered by the leader's own decisions (`steer`);
- carries the members in the layout they held when it coarsened, the record and not a doctrinal
  template (rule 3, framework §13a): the template as the fine model realised it, scouts ahead,
  gun numbers at the gun, stragglers where they were. The layout turns with the route about the
  leader (turns of 0.15–0.6 rad; smaller ones are heading noise);
- each follower keeps station by a reduced model of the doctrine's (`keep_station`): he carries
  a lag behind his place; within the doctrine's tolerance (0.6 × interval, at most 3 m) he goes
  at his own speed at the unit's pace, beyond it at the quick time. A man slower than his leader
  (heavier load, more tired) falls back to the tolerance and keeps up in bursts. Energy and
  fatigue are booked by Pandolf at each man's own speed, so the bursts tire him as in the fine
  model.

Fitted against the fine model on the company march (seed 1, 1300 s): leaders' energy and fatigue
identical; mean position of all men within 1 m; follower fatigue 0.59 coarse, 0.60 fine; energy
within 1 %. Two alternatives were measured and rejected: rigid carriage with the duty cycle of
hurrying booked but no lag (fatigue right, column 4–6 m ahead after 1500 s, march arrival 5.8 s
early, DIFFERENT), and hurrying only beyond three intervals, the doctrine's quick-time rule taken
literally (column 12 m behind, fatigue 25 % low).

**Refine** (`LodState::refined` counts each trigger):

| trigger | when | where |
|---|---|---|
| range | an able opponent within 1284 m (lower bound) | `apply`, 5 s |
| contact, fire | the leader believes a hostile (or unidentified) man within 1284 m, or that he is under fire; rounds came at a member within 120 s | `element_step`, 1 s |
| order | an order, command or signal reaches a member addressed to him or his unit; or the leader gives one to his own men (formation change, new task: the men react as men) | `Sim::deliver`, `Sim::decide` |
| move from rest | the leader moves off after a halt of `rest_s` 10 s or more (a halt at a waypoint is not rest) | `Sim::decide` |
| turn | the route turns by more than 0.6 rad (34°): the men wheel, a transient | `element_step` |
| terrain | a member would enter or leave vegetation that changes his speed by more than 5 % (wood, grain), or a work (trench, foxhole) | `element_step` |
| seat, focus | a human seat within 300 m or in the unit; an observer's focus area (`Sim::set_focus(Vec<Focus>)`, a hook for the viewer, no caller yet) | `element_step` |

After a refinement the layout must be steady for 30 s again before the unit coarsens (no
flapping). The leader of an Element still decides at `element_s` 2 s (5 s was tried: regiment
1.3× faster, approach first shot −0.41 ± 0.16 s; kept at 2 s, decisions are not coarsened).
`invariants()` is asserted on every switch, as before.

### 11.2 Consistency (`rb lodcheck`)

New metrics: **arrival** (first time half the attacker's able men are within 1.5 km of the
objective, `RunSummary::arrival_t`; inside the coarse part of a march) and **duration** (not
compared for exercises: fine men keep adjusting their places after arrival, an auto-rifleman
oscillating between two slots, so an exercise "ends" at the time limit in the fine model). Times
now carry a declared tolerance, 0.2 % of the all-fine mean and at least the 1 s element step
(framework §13a: agreement within tolerance); paired marches diverge so little that a bias of a
second over half an hour is otherwise significant. Counts have no tolerance.

New scenarios: `approach` (a US platoon moves to contact at the walk 3.2 km onto the hedgerow
position; run with `--limit 3600`), `march` (three platoons walk 3.25 km, no enemy).

| scenario, seeds | before (round 3 policy, 800 / 1000 m) | now |
|---|---|---|
| meeting, 24 | first shot +1.25 ± 0.33 s and US incapacitated −1.50 ± 0.81 DIFFERENT (units coarse 60–150 s) | identical to all-fine (no unit within the new bound coarsens) |
| hedgerow, counterattack, bocage, Lanzerath, Brécourt | identical (nothing coarsened) | identical (zero switches; `rb run --log` of coarse-enabled and `--no-lod` byte-identical) |
| approach, 48 | — | first shot −0.19 ± 0.16 s (within tolerance 3.1 s); arrival −1.2 ± 1.2 s; duration −11 ± 53 s; US incapacitated −0.12 ± 0.83; German +0.12 ± 0.42; US rounds +20 ± 159; German rounds +10 ± 88; success 0: all consistent. Element share 32 % of man-seconds; refinements per run: range 8, order 2 (the platoon leader's whistle signal to his HQ at 78 s) |
| march, 24 | — | arrival −2.5 ± 1.0 s over ≈ 1300 s (within tolerance 2.6 s); element share 96.5 %; no refinement |
| relay, relay2, 12 | — | all consistent (one-man units coarsen on their walk) |

So existing scenario outcomes are unchanged: with the bound derived from detection range, none
of the platoon engagements has a unit beyond 1484 m of the enemy, so coarse-enabled runs are the
all-fine runs, bit for bit. The previous meeting artefact is gone with them.

Unit tests (`crates/sim/tests/scenarios.rs`): `march_stays_coarse_and_focus_refines` (every unit
coarse by 300 s, no refinement, a focus refines exactly one unit, the others march on) and
`entering_a_wood_refines`.

### 11.3 Cost

Callgrind Ir (1 G Ir ≈ 0.24 s on a quiet core). Steady state is the difference of two run lengths.

| run | coarse-enabled | all-fine | gain |
|---|---:|---:|---:|
| approach, first 1200 s (march out of contact; seeds 1/2/3) | 0.83 / 0.80 / 0.81 G | 3.37 / 3.37 / 3.39 G | 4.2× |
| approach, steady 600–1200 s | 0.56 M Ir per sim-second (11 elements, 82 men): 50 k per element-second | 2.65 M Ir/s: 32 k per quiet man-second | 4.8× |
| battalion (9 platoons, 369 men), steady | 2.38 M Ir/s (10 → 30 min): 66 k per element-second, 6.4 k per man-second | 19.3 M Ir/s (5 → 10 min): 52 k per man-second | 8.1× |
| regiment (27 platoons, 1107 men), steady | 8.46 M Ir/s (10 → 20 min): 78 k per element-second, 7.6 k per man-second | ≈ 58 M Ir/s (at the battalion's 52 k per man-second; not run under callgrind) | ≈ 6.8× |

Real-time factors (one core):

| force, marching out of contact | coarse-enabled | all-fine |
|---|---:|---:|
| platoon (approach, first 1200 s; from Ir) | ≈ 6 000× | ≈ 1 500× |
| company, 3 platoons, 123 men (`rb scale --platoons 3`, 30 min, wall) | 5 300× (steady 6 000–9 700×) | 760× |
| battalion, 9 platoons, 369 men (30 min) | 1 340× wall (steady ≈ 1 750× from Ir) | 171× wall (≈ 215× from Ir) |
| regiment, 27 platoons, 1107 men (30 min) | 302× wall including the fine start (steady 560–620× wall, ≈ 490× from Ir) | 61× wall (≈ 72× from Ir) |

Wall times were taken with the machine loaded (load average 11–14), so the Ir-based
figures are the reliable ones. Each run includes the first 85–100 s at full fidelity while the
units shake out (the steadiness rule).

**Where the Element cost is now.** On the regiment, 53 % of the kernel time is perception and 18 %
belief integration, nearly all of it the coarse leaders' friend pass: a leader still reads every
comrade of *other* units within the friend ranges by a sight line (only his own men are read by
presence), and in a regiment's march that is dozens of men. Then controllers 8 %, the Element
step 8 % (per-member terrain checks) and the per-tick loops over all persons (movement, busy)
7 %. The cost per element-second grows with the force, 50 k Ir (platoon), 66 k (battalion),
78 k (regiment, ≈ 19 µs), because of that friend pass; it is within the §7 target of ≤ 50 µs per
squad-element-second, but a division would not be.

### 11.4 Open problems and next plan

1. **Elements perceive other elements as single targets** (§7 items 1–2): the friend pass of a
   coarse leader should read other units by their element position, not man by man. Expected:
   regiment perception −80 %, about 2× on the whole.
2. **A platoon/company tier** (§7 item 4) for war scale: one element per platoon, closed-form
   march along a route, no per-member records stepped. The squad Element is now cheap enough that
   the per-tick loops over all persons (movement, busy, schedule, the organisation fingerprint)
   matter: they should iterate the Entity units' men only.
3. **Terrain-aware bound.** 1284 m is the open-field bound. In bocage, woods or behind a crest a
   unit could stay coarse much closer (no line of sight, no sound), which is where most of the war
   happens. That needs a conservative viewshed bound (sight lines from the unit's hull to the
   opponents', refreshed with the look-ahead), and lodcheck against it.
4. **Doctrine artefacts seen by this work** (owner: doctrine): in the movement to contact the
   platoon leader walks 300 m ahead of his squads (same in coarse and fine); an auto-rifleman
   oscillates between two places after arrival, so a fine exercise never comes to rest; the
   assault approach march at the quick time strings squads out continuously, so they never become
   steady and never coarsen (hence `approach` is a movement to contact at the walk).
5. **March arrival bias** of −2.5 s over 1300 s (0.2 %): the Element column is 3–4 m ahead of the
   fine one. The station-keeping model starts every follower at his place when the unit
   coarsens; fine followers lag their places by a little more (they steer by a believed leader
   position a few seconds old). Within the declared tolerance; a lag seeded from the fine
   follower's distance to his doctrinal slot would remove it.
6. Long marches change direction: turns above 34° refine (the column wheels as men). A road
   network would need a turn model for columns (the column follows the road, each man turning at
   the same point) so that road moves stay coarse through bends.

## 12. Round 5 (December 2026): element-level perception, column turns

Goal (§11.4 items 1, 2, 5, 6): Elements see other friendly Elements as groups, not man by man;
the per-tick loops skip the men an Element carries; road moves with bends stay coarse; the march
arrival bias goes. Code: `crates/senses/src/pairs.rs` (groups), `crates/senses/src/lib.rs`
(`groups`, `element_cues`, need levels), `Percept::SawElement` (`crates/core/src/ports.rs`),
`Belief::elements` / `ElementMark` (`crates/core/src/belief.rs`, integrated in
`crates/senses/src/integrate.rs`), the `loose` list in `crates/sim/src/kernel.rs`, `carried` in
`crates/comms/src/lib.rs`, `column_place` and the lag seed in `crates/sim/src/fidelity.rs`. Tests:
`crates/sim/tests/element_cues.rs`, `crates/sim/tests/column_turns.rs`, `pairs::tests::element_groups`,
`fidelity::tests::column_place_follows_the_track`.

Scope note: nothing here assumes a period's unit structure or speeds. Groups are whatever units
are at Element fidelity; extents, strengths and postures come from the men; the column model
takes the track from the leader's own route and the station-keeping speeds from each man's
load, fitness and the unit's pace (`own_speed`), the tolerances from the formation interval in
the data. 1944 US/German rifle units are only the calibration set.

### 12.1 What an Element perceives now

**Groups in the pair index.** Each perception step the men an Element carries (INACTIVE in the
schedule: coarse unit, not its leader, not carrying) form one group per unit: centroid, bounding
radius, side, member list (`PairIndex::elems`). They are kept out of the per-side lists and the
spatial hash, so no observer visits them man by man unless he needs to.

**Who reads whom, and at what level of detail:**

| observer | own Element's men | another friendly Element | its leader (active) | enemy Element |
|---|---|---|---|---|
| leader of an Element | by presence, as before (`element_eye`: no sight line) | one `SawElement` cue: centre, extent, men up, men down, posture of most, when its bounding circle is within the friend range (150 m if most stand, else 60 m) | man by man (he perceives and decides; the platoon leader keeps track of his squad leaders) | passed over by one bounding-circle test |
| man at Entity fidelity | — | man by man, within the friend ranges (60 m / 150 m standing) | man by man | passed over by one bounding-circle test |

**The per-man range for a fine observer is the friend range itself (60 m, 150 m for a man
upright).** Justification: (1) it is the range at which the model already resolves comrades as
individuals for spacing, fire safety and "who went down" (FRIEND_RANGE, FRIEND_RANGE_STANDING,
grade D), so any shorter range would change what fine men know and break byte identity in combat;
(2) beyond it the fine model gives no per-man friend percept at all, so nothing is lost by
reading the group; (3) the group test is on the bounding circle (centre distance less radius), a
lower bound of every member's distance, so no member inside the range is ever missed. A fine
man thus sees exactly what he saw before, whatever the fidelity of his neighbours.

**Enemy Elements.** By the policy (§11.1) no able opponent is within 1284 m of an Element, beyond
MAX_VISUAL_RANGE 1200 m. The group's bounding circle is tested against the visual range; only if
it ever fails (it cannot while the policy holds) are its members merged in, sorted, man by man.
Exact by construction.

**Need levels.** A group no one reads man by man (`NEED_NONE`) gets no body or target-factor
refresh this step (only its position is kept current); its own leader alone (`NEED_PRESENCE`)
reads by presence, which uses neither; an enemy within visual range, a fine friend within the
friend cell, or a near miss on one of its men makes it `NEED_FULL`, the old path.

**P2 and P3.** The cue is formed by the leader's own senses step from his own position (no input
without a body), and only the aggregate (centre, extent, counts, posture) goes into his belief;
the truth stays in the kernel. Belief carries one `ElementMark` per seen unit; when the unit
refines, its men are read man by man again and their friend marks resume.

**Byte identity.** With no fidelity switch nothing above changes a single value. Checked with a
reference build of the same tree with only these changes reverted (switched off in the files
another agent was editing at the same time): `rb run --log` on meeting, hedgerow, counterattack,
bocage, Lanzerath and Brécourt, seeds 1–3, 600 s, byte-identical (18/18); `rb cqb --runs 2` and
`rb trace --scenario meeting --seed 2` byte-identical.

### 12.2 Per-tick loops over the carried men

`Sim::loose` lists the men the per-tick loops visit (finish_busy, movement, treatments, runners):
everyone except free, able, unhurt men of an Element who carry nothing. A superset is harmless,
since each loop keeps its own tests, so it is rebuilt only when it might have to grow: a fidelity
switch, an act by a man of an Element (speech makes him busy, a runner leaves), a hit on one.
Comms skips carried men as overhearers (`carried`). Cost scales with the fine men plus the
elements.

### 12.3 Column turns

Before, a route turn above 0.6 rad (34°) refined the unit: the layout turned rigidly about the
leader, and a large rigid turn swings the flanks and rear several metres sideways at once. Now
each man's place is (distance behind the leader *along his track*, offset to the left of it),
recorded at coarsening. The element keeps the leader's turning points (a vertex wherever his
heading leaves the frame by more than the 0.15 rad deadband; pruned behind the rearmost man),
and a man's place is found by walking back that polyline (`column_place`): each man turns where
the leader turned, as in a column movement. Corners are rounded to a radius just above the
widest offset in the layout, so a man offset to the side walks a concentric arc and a wedge keeps
its shape through the bend instead of folding at the corner. Each man then moves toward his place
at no more than his own quick-time speed (a scout ahead whose place swings goes there at the
double, as in the fine model), and his energy is booked at his station-keeping speed. On a
straight leg this is exactly the old rigid carriage. A turn sharper than a right angle
(`turn_refine_rad` now 1.75 rad) still refines: a countermarch is not a column movement.

Checked against the all-fine run (`column_turns.rs`): every squad leader of the company march is
given a dog-leg route (500 m on, 45° right for 200 m, then about 48° left back onto his own
destination); both bends are beyond the old 34° threshold. Seeds 1 and 2, at 1000 s: **no
refinement, element share > 80 %; unit centres coarse − fine 1.05 m mean, 2.3 m worst; mean
fatigue +0.020; energy +0.7 kJ per man.** The platoon HQs keep their own route; a route with a
longer leg after the first bend made the platoon HQ, walking straight, pass within the steadiness
area of its squads and refine on "order" when it re-formed them (doctrine, not the column model).

### 12.4 March arrival bias: the lag seed

`keep_station` measures each follower's lag from his place; at coarsening it was 0 for everyone,
so the Element column started in its ideal layout while fine followers trail their slots. Now
each follower's lag is seeded from his fine state: a man walking to his slot (his move order is
the doctrine's slot) starts behind it by his distance to it along the route, capped at the
station tolerance; a man standing is taken as at the tolerance (he waits until he is beyond it).
His place is his position moved on by that lag. A man halted within tolerance now stays where he
is while the element is halted (`keep_station`), as the fine man does.

Diagnostics on the march (6 seeds), follower position coarse − fine along the route at 1300 s:
no seed −3.25 m; seed from the move order, else 0, −1.9 m; seed from the move order, else the
tolerance, capped at three intervals, −0.74 m with rigid carriage but +5 m with the column
model (a follower far from his slot was taken as that far behind his place and hurried at the
quick time onto it, where the fine man did not); capped at the tolerance (adopted) **+1.1 m**. A literal stop-and-go model (stand until beyond the tolerance, then hurry)
put followers 28 m behind and was rejected.

### 12.5 Consistency (`rb lodcheck`)

Coarse-enabled minus all-fine, paired seeds; "reference" is the same tree with this round's
changes reverted or switched off.

| scenario, seeds | reference | now |
|---|---|---|
| approach (`--limit 3600`), 200 | first shot −0.06 ± 0.14 s; arrival +1.06 ± 0.13 s (tolerance 2.5); duration +10.6 ± 15.2 s; US incapacitated −0.18 ± 0.51; rounds consistent; element share 34.6 % | first shot −0.14 ± 0.16 s; arrival −0.70 ± 0.14 s (tolerance 2.5); duration +9.1 ± 15.4 s; US incapacitated −0.01 ± 0.49; German +0.10 ± 0.23; rounds consistent; element share 34.7 %; refinements per run: range 8, order 2 |
| march, 200 | arrival +1.12 ± 0.11 s (tolerance 2.6); share 94.2 % | arrival −0.67 ± 0.10 s; share 94.2 %; move from rest 0.1 per run |
| march, 24 (final build, with the column model's facing and terrain-cell check) | — | arrival −0.71 ± 0.38 s |
| relay, relay2, 12 | all zero | all zero (share 79.6 %, 75.9 %) |
| meeting, hedgerow, counterattack, bocage, Lanzerath, Brécourt, 24 | — | all zero, no switch (and byte-identical to the reference, §12.1) |

The arrival bias is now under 1 s over a 1300 s march (0.05 %) and of the other sign: the Element
column is about 1 m ahead of the fine one (§12.4). In round 4 (HEAD of this round) it was
−2.5 ± 1.0 s; the reference's +1.1 s reflects other changes in the tree since (doctrine, senses).
The column turns are checked by `column_turns.rs` (§12.3), since no scenario has a bending route.

### 12.6 Cost

Callgrind Ir, steady state = difference of the 10- and 20-minute runs (`rb scale`, coarse-enabled);
real-time factor from Ir at 1 G Ir ≈ 0.24 s on a quiet core, as in §11.3.

| force | before (round 4) | now | gain |
|---|---:|---:|---:|
| battalion, 9 platoons, 369 men | 2.38 M Ir/s (≈ 1 750×) | 1.41 M Ir/s (≈ 2 950×) | 1.7× |
| regiment, 27 platoons, 1 107 men | 8.46 M Ir/s (≈ 490×) | 4.83 M Ir/s (≈ 860×) | 1.75× |

Wall clock, 30 min (division 20 min), the before and after binaries run side by side on a
machine at load average 25–27 (other jobs), so only the ratios mean anything:

| force | before: whole run / steady 5-min windows | now: whole run / steady | steady gain |
|---|---:|---:|---:|
| battalion | 304× / 480–540× | 382× / 770–840× | 1.6× |
| regiment | 73× / 102–105× | 90× / 148–164× | 1.5× |
| division, 81 platoons, 3 321 men, 324 elements (RSS 2.1 GB both) | 14× / 22–23× | 16× / 29–31× | 1.35× |

On a quiet machine round 4 measured battalion 1 573× and regiment 394× wall for the whole run;
the whole-run figure is dominated by the first 100–300 s at full fidelity while units shake out
(steadiness rule), which this round does not touch.

Steady regiment profile now: perception 40 % (pair index build over all persons 9 %, the
vision loop's per-person cache pass and the group bookkeeping most of the rest, friend pass 4 %),
Element step 23 % (placement, terrain-cell checks), belief integration 15 % (per due man, a scan
of all rallying leaders), controllers 6 %. Before: perception 53 %, integration 18 % (of which
`ralliers` 15 %, now a bit vector), Element step 8 %. The gain shrinks with force size (division
1.35×): the remaining terms are linear in all persons per step (pair index, cache pass) or in
due men × leaders/groups (rallying, group need levels), not in fine men plus elements.

### 12.7 Open problems

1. **Follower fatigue on the march.** Coarse followers end the march (1300 s, 6 seeds) at
   fatigue 0.85–0.89 against 0.82–0.87 fine (+0.027 mean; energy within 0.1 %). Earlier in this
   round, with the tree as it was then, the gap was 0.95 against 0.76: fine followers stood about
   30 % of the time waiting within the tolerance and recovered (recovery only below REST_SPEED,
   `effects/body.rs`), the station-keeping model walks them on above the 450 W threshold. The
   gap depends on how much the fine doctrine lets followers stand; a duty cycle in
   `keep_station` would track it, re-fitted with the arrival bias.
2. **Where the cost is now** (regiment, steady): perception about a third (the pair index build
   over all persons each step, the schedule and the target-cache loop over all persons), the
   Element step about a quarter (per-member placement, terrain-cell checks), belief integration
   13 %. The next step is the platoon/company tier (§11.4 item 2): one element per platoon with
   no per-member records stepped, and a pair index that is rebuilt incrementally (Elements
   change cells rarely).
3. **Routes in doctrine.** The doctrine has no multi-leg route task; `column_turns.rs` wraps the
   leaders' controllers to give them one. Road moves need a route task and a road network.
4. **Terrain-aware bound** (§11.4 item 3) remains the largest lever for staying coarse in
   close country.

## 13. Memory (December 2026): peak RSS next to speed

`rb run`, `rb batch` and `rb scale` now print the process's peak resident set (`VmHWM` from
/proc/self/status, rb-harness `mem`) next to simulated seconds per wall second; a batch reports
all its workers together. Measured on the tree of 2026-12-08 (load average 21–26 from other jobs, so the speeds are low and only indicative; the memory figures are not
affected by load):

| run | men | peak RSS | simulated s per wall s |
|---|---:|---:|---:|
| `rb run --scenario hedgerow` (one seed) | 75 | 13 MB | 61 |
| `rb batch --scenario hedgerow --runs 12` (6 workers) | 75 each | 62 MB | 317 (all workers) |
| `rb scale --platoons 9 --minutes 10` (battalion) | 369 | 38 MB | 577 |
| `rb scale --platoons 27 --minutes 10` (regiment) | 1 107 | 247 MB | 55 |
| `rb scale --platoons 81 --minutes 10` (division) | 3 321 | 2 048 MB | 17 |

Memory grows with the square of the roster: about 200 bytes per ordered pair of persons
(regiment 247 MB / 1.23 M pairs, division 2 048 MB / 11.0 M pairs). That is the perception
pair storage (`rb-senses` `HumanSenses::ensure`: six `n × n` arrays, tracks, sight-line cache,
friend dwell, friend cue, pair smoke, friend seen), allocated over the whole roster although
four fifths of the man-seconds are carried by Elements. Consequences:

* one division seed needs 2 GB; `rb batch` starts one worker per core, so six division seeds
  at once would need about 12 GB. A worker limit by roster size
  (or by free memory) is needed before division batches; at 5 000 men one seed would need about
  5 GB.
* Allocating the pair arrays only for fine persons is not a cheap exact change: every pair
  array is indexed by person index throughout perception, and the set of fine persons changes
  at every fidelity switch, so it needs a remapped (or sparse, keyed by fine pair) store whose
  contents survive refinement unchanged. That is the next round of work on scale, with the
  pair index rebuild (§12.7 item 2), not a side fix; nothing was changed here.

## 14. Sparse pair storage and threads inside a run (December 2026; docs/09 WP 1.3, 1.4)

Both exact: `rb fingerprint --vs df3022e` IDENTICAL 93/93 with one thread per run, and again
with `RB_SIM_THREADS=4` (every run four threads inside, `--no-cache`).

### 14.1 Pair storage (`rb-senses` `rows.rs`)

The six `n × n` tables of §13 are now per observer (`ObsState::row`): one entry per pair ever
written, each field in its own array (track, friend last-in-range step, friend cue, sight cache,
pair smoke, friend in-view time), the layout the dense tables had, per row. A row starts sparse
(open addressing keyed by target, at most half full) and goes dense, indexed by target as the
old tables, once it holds more than an eighth of the targets up to its highest (a man in a
battle sees most of the other side; hashing every pair cost Maida ~40 % of perception). The
enemy loop looks its pair up once and reuses the index. A pair never written reads as the old
defaults, so every read sees what it saw before. Only men who look write rows: carried Element
members cost nothing; a dead observer's row is dropped (never read again); a man gone coarse
keeps his row as it was, so on refinement he finds exactly what the dense table held (nothing
changed in `fidelity.rs`).

| run | before | after |
|---|---:|---:|
| `rb scale --platoons 81 --minutes 2` (division, 3 321 men) | 2 048 MB, 6.85 s | 120 MB, 5.5 s |
| `rb scale --platoons 27 --minutes 2` (regiment, 1 107 men) | 247 MB, 2.2 s | 49 MB, 1.6 s |
| `rb run --scenario maida-1806 --limit 60` (1 197 men, all in contact) | 585 MB | 687 MB |

Maida is dense (everyone in sight of everyone), so its rows cost what the tables did plus the
per-thread scratch (~100 MB more). The division's remaining ~120 MB is the world, the per-person caches and the rows of the fine
men; the pair rows are no longer the term that grows as n².

### 14.2 Threads (`rb-senses` `par.rs`)

`par::map` runs fixed chunks of 16 persons (independent of the thread count) on
`std::thread::scope` threads; each chunk reads state shared read-only and writes only its own
persons; results merge in chunk order. Parallel now:

- vision (`Look::look` per observer: his `ObsState`, his percept list, per-thread scratch; the
  `Detected` events concatenated in observer order) and hearing (listeners in chunks, shots in
  order inside; SNR table by listener);
- the belief step (`integrate`): each man's context, belief, situation and nerve, with
  per-thread `Noticed`; nerve events pushed in person order. The global synthetic-key counter:
  a man's new keys are placeholders during the step and are numbered afterwards from
  `next_key`, men in index order, keys in creation order (`assign_keys`): the numbers the
  sequential step gave. No key made in a step is compared within it (percepts carry person
  keys; heard shots and reports associate by position);
- phase A of `decide` (`Sim::observe_and_propose`): views built from a read-only `Views`
  (world, refused, speaking), controllers and billet caches split by chunk; `sample_reason`,
  inbox clears and the proposals in person order after.

Sequential still: `groups`, the per-person target table `tg`, `fire_seen`, `thrown`,
`ralliers`, arbitration (phase B of `decide`) and everything after it in the tick. RNG draws in
these stages were already counter-based per person (P7), none from a shared stream.

**Thread rule** (`par` module doc). `RB_SIM_THREADS=N` if set. A process that runs a pool of
runs (the harness's `pool::threads()`, called by batch, validate, gallery, drill, facing,
fingerprint, xab) gives each run one thread and sets `RB_SIM_THREADS=1` for its children, so
pool workers × threads per run ≤ the job's cpus. A run off the process's main thread uses one.
A single run (`rb run`, `rb scale`) uses `RB_THREADS`, else the cores it may use: in a
`tools/rbq` job, its `--cpus`. A phase uses at most one thread per 64 men due
(`par::threads_for`; a thread start costs tens of µs, and Lanzerath's 158 men were slower on
four threads than on two). Results never depend on any of this.

Measured as `--exclusive` queue jobs (`--cpus N` = N threads), kernel seconds:

| run | df3022e | 1 thread | 2 threads | 4 threads |
|---|---:|---:|---:|---:|
| `rb run --scenario maida-1806 --limit 60 --profile` | 18.9 | 20.1 | 10.7 | 6.1 |
| `rb run --scenario lanzerath --profile` (1 800 s) | 9.5 | 9.8 | 6.9 | 6.9 ¹ |
| `rb scale --platoons 81 --minutes 2` (wall s) | 6.85 | 5.5 | — | 2.45 |

¹ 158 men: at most two threads (one per 64 men due). Maida at one thread is ~6 % slower than
df3022e (perception 10.3 s against 9.3 s; the ignored test `bench_crowd_perceive`, 600 v 600
in sight, shows the same ~10 % perception gap, cause not pinned down); two threads already win,
four give 3.1×. Maida's integrate scales less well than perception (8.7 → 2.6 s at four threads).

What remains: the one-thread perception overhead in dense battles; a persistent pool (a thread
start per phase and step is what limits small battles; the rule of std threads only allows scoped threads, so a pool would need one scope
across perceive, integrate and decide); `groups` and `tg` in parallel for large rosters; phase B
of `decide` and the per-tick passes (movement, element step) are sequential by design
(arbitration order).

## 15. Reusing candidate lists and seeing formations

Each occupied friendly grid cell now shares one sorted candidate list per side and perception
step. Each observer applies the original distance and sight tests in person order. Belief
integration also counts freshly seen fleeing comrades while updating the friend marks. The two
local counts feed the existing nerve model.

For a large single replay, the queue's `--cpus 4` lets the existing parallel stages use four
cores. A batch spreads its cores across seeds. Use exclusive jobs for timings, and read total
CPU from the local job's queue record when comparing throughput. The stage profiler reports elapsed time.

Hougoumont seed 1, first 300 simulated seconds, in exclusive queue jobs. The one-core baseline
took 297.2 s elapsed. On four cores, candidate reuse and the belief pass brought elapsed time
from 105.3 to 103.8 s and total CPU use from 302.6 to 296.5 CPU-s. The timings are from one run
per configuration. The person-level work saved here was small relative to the gain from
using four cores.

### Formation perception pilot

Try `--variant formation_perception` on a formed battle such as Maida or Hougoumont. The
experiment passes the setting to perception for runs, replays and batches. The option is
recorded with the other scenario variants.

Number perception in vision research distinguishes **subitizing** (quick recognition of a
small set), approximate estimation and perception of dense arrays as texture. The pilot
uses qualitative apparent size and broad motion when bodies cannot usefully be picked out
individually. Its distances and size bands are simulation estimates. [Anobile, Cicchini and
Burr, *Number As a Primary Perceptual Attribute*](https://pmc.ncbi.nlm.nih.gov/articles/PMC5040510/).

The current experiment indexes compact bodies before it enumerates person candidates.
A shared tree bounds standing members of each close-order unit. An observer can skip a
distant branch, see it as a body, or descend to inspect smaller parts. Closeness, loose
spacing and uncertain sight open branches. Nearby individuals, own ranks, immediate
subordinates, skirmishers and individually salient activity keep their detailed treatment.

A sighting carries a region, placement error, motion, optional affiliation and apparent
magnitude. On open ground the magnitude uses the projected frontage of visible samples.
Where terrain, walls or smoke may hide people between the samples, the magnitude is
`Unclear`. Mixed samples cause further subdivision. The model applies a search probability
based on apparent width, light and attention. Its distances, bands and search rate are
simulation estimates. Group sight checks use their own geometry and do not fill individual
sight caches. In the pilot, observing a ground strike also checks its own sight line.
Group and event rays each have a bounded memo keyed by exact endpoints and invalidated
by terrain changes. Smoke is checked on every observation.

Some members of a steady formation make fewer routine forward searches. This happens only
when standing comrades actually screen them from ahead. Close observation, flank watches,
leaders and the independent event and hearing passes retain their normal update. A nearby
blast or a direct hit or near miss suspends the restriction. In a broken or dispersed
formation the screen can disappear as people move or drop out of the ranks.

Group impressions can persist briefly through missed glances. A leader can report one
through the existing voice channel, carrying its observation time and uncertainty.
Orders and other speech already due that step take priority over the report.
A recent group impression of unknown affiliation can raise attention. Individual contact
and group tracks remain separate, and aiming still uses the established contact model.
Inspect the group evidence with `rb probe --scenario hougoumont-1815 --variant formation_perception --out 0@3`.

The [earlier investigation](arch-review/perception.md) compared both algorithms on each
trajectory. Its timings and fixture findings apply to the original fixed-grid version.
The formation experiment remains opt-in while speed and scenario results are evaluated.

#### Replacing the fixed-grid pilot

Hougoumont seed 1, first 300 simulated seconds, on the same host with four cores allocated.
A gallery job was active on a separate core. The comparison includes the work generated
by each model's own trajectory.

| Pilot | Run wall time | Process CPU time | Perception wall time | Out of action, defenders / attackers | Surrenders |
| --- | ---: | ---: | ---: | ---: | ---: |
| Fixed-grid patches | 97.0 s | 351.1 s | 73.6 s | 82 / 94 | 71 |
| Body tree, initial reporting | 139.2 s | 512.5 s | 108.2 s | 4 / 136 | 0 |
| Body tree with exact ray memo, initial reporting | 132.7 s | 488.3 s | 101.7 s | 4 / 136 | 0 |
| Body tree with exact ray memo, orders take priority | 93.9 s | 340.0 s | 66.9 s | 0 / 90 | 0 |

These runs ended with the defender holding. The ray memo saved 6.4 s with the same reporting
rule, and all 21 checked summary lines agreed. A 90 s fingerprint matched as well. The final
change moved reports behind orders already due and deferred reports from busy leaders.
In that run the sides fired 1,986 and zero rounds, compared with 2,201 and 388 before the
change. Its speed reflects a different course of events. With one seed and concurrent work
on a separate core, the comparison gives a measured example of replay latency.

The same 14-person line yielded a consistent rough magnitude after translation and rotation.
A screen blocked that magnitude for the distant observer while a closer observer kept seeing
individuals. Other checks covered memory expiry, repeated reports and a nearby blast in the
rear ranks. Three final default fingerprints matched for Hougoumont, Lanzerath and
Kommerscheidt at 45 s. The normal replay entry point records the variant and logs the reports.
Queue jobs 2824, 2829, 2834 and 2838 contain the benchmark summaries.

The pilot's search cadence and visibility cutoffs remain estimates. It still uses unit
membership to build internal bounds, processes loose people individually, and may need to
descend to individuals in screened terrain. These limits matter most in large scenes where
little of the terrain permits an uninterrupted view of a body.
