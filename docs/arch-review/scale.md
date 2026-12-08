# Scale review: real-bellum, both directions (read-only, tree fd5c32c)

## 0. Measured today (quiet machine, load 1.5; `target/release/rb` built 14:02)

| run | men | speed | µs/man-s | peak RSS | notes |
|---|---:|---:|---:|---:|---|
| `rb scale --platoons 9 --minutes 3` (battalion march) | 369 | 342× | 7.9 | 38 MB | perceive 58 %, integrate 14 %, ctrl 11 %, movement 11 %; element share 43 % |
| `rb scale --platoons 27 --minutes 4` (regiment march) | 1 107 | 121× | 7.5 | 247 MB | same profile; element share 57 % |
| `rb run --era napoleonic --scenario maida-1806 --limit 60` | 1 197 | **2×** | **≈ 400** | **585 MB** | 99 % of man-steps "contact"; **integrate 62 % (259 µs/man-s)**, perceive 34 % (141), ctrl 4 % |
| `rb run --scenario cqb-duel-open` | 2 | 12 800× | ≈ 15 | 5 MB | 0.5 s decision quantum |
| `rb replay lanzerath --limit 300 --hz 1 --no-legacy` | 158 | — | — | — | 1.26 MB file; frames2 1.03 MB = **22 B per man-sample**; legacy frames at 2 Hz: 3.2 MB |

docs/05 §13 (division 3 321 men, march): 2 GB, ~17–30×. Maida is the important new data point: **in contact at
Napoleonic density the code is already at 2× real time for 1.2 k men, and the cost per man grows with the
number of enemies he sees, not with n.** Out-of-contact marches scale fine; battles do not.

## 1. What is O(n²) (or worse), and where

| # | term | where | complexity | bites at |
|---|---|---|---|---|
| Q1 | six dense n×n pair tables (tracks, sight, fdwell, fcue, esmoke, fseen ≈ 32+48+8+~60+32+4 ≈ 200 B/pair), rebuilt by copying on any roster growth | `crates/senses/src/lib.rs:118-183`, `ensure` `:465-494` | **memory n²**, allocated over all persons incl. carried Element men | division 2 GB, 5 k men 5 GB, 50 k men 500 GB |
| Q2 | contact lookup by key: `contacts.iter().position(|c| c.key == key)` per `Saw` percept; merge scan of synthetic contacts | `crates/senses/src/integrate.rs:236-241` | **O(V²) per due man → O(n·V²)** (V = enemies he sees) | Maida: likely the bulk of integrate's 62 % (inferred from code + profile, not callgrind'd) |
| Q3 | heard-shot association: per heard shot, scan all contacts with `atan2`, `ln`, `hypot` | `integrate.rs:306-316`; report association `:392` | O(H·C) per man | volleys (H in hundreds) |
| Q4 | hearing SNR: shots × listeners × maskers; `others` rebuilt per shot from the whole noise field; `shot_snr` loops `others` with `log10` per listener | `lib.rs:1009-1060`, `shot_snr :511` | **O(S·L·R)**, i.e. cubic in a volley | 50 k-man battle: 10⁴·5·10⁴·10⁴ = 5·10¹² per step |
| Q5 | enemy vision: each due observer visits every present enemy (no spatial pruning; hash only for friends, only sides ≥ 96) | `lib.rs:727` (`pi.enemies`), `pairs.rs:18,93-140` | O(n_obs·n_enemy) | division front 10 km; Napoleonic field |
| Q6 | dead observer row clear: `for t in 0..n { tracks[row+t] = None }` every perception step for every man who can't act | `lib.rs:684` | O(dead·n) per 0.5 s | long battles (10 k down × 50 k = 10⁹ writes/s) |
| Q7 | belief size: one `Contact` per seen enemy man; percept vectors one entry per seen man | `crates/core/src/belief.rs:60-63` | memory O(n·V) | Maida ≈ 300 MB beyond the pair tables (585 − 1.43 M pairs × 200 B) |
| Q8 | rally context: each due man scans all ralliers (leaders) | `integrate.rs:171-183`, `ralliers :152` | O(due·leaders) ≈ n²/8 | 50 k men: ~6·10⁸/s |
| Q9 | ballistics candidates: every round scans all persons | `crates/effects/src/ballistics.rs:297-318` (also `:853`) | O(rounds·n) | volley of 10⁴ muskets × 5·10⁴ men = 5·10⁸ per volley |
| Q10 | fidelity policy: nearest able opponent per unit, linear | `crates/sim/src/fidelity.rs:182,196` | O(units·n) per 5 s | corps (3 k units × 30 k) |
| Q11 | comms overhearing: scan all persons per utterance | `crates/comms/src/lib.rs:512` | O(msgs·n) | mild |
| Q12 | blast / grenade wake: scan all persons per blast | `crates/sim/src/kernel.rs:352-364` | O(blasts·n) | artillery barrages |

Linear-in-all-persons passes per perception step (fine to ~100 k, but they keep coarse men costing):
`schedule` (`kernel.rs:340`), org fingerprint (`kernel.rs:554-570`), `tg` precompute and body cache (`lib.rs:607-668`, `:1144`), pair index build (`pairs.rs:93`), `ralliers`, `unit_leaders`, the inbox `vec![vec![]; n]` (`kernel.rs:280`), `line_probe` once a second over all persons, two sides assumed (`kernel/musket.rs:91`).

## 2. Time

- **One fixed tick, dt = 0.1 s** (`World.dt`, set in `scenario.rs:108`). Periods are tick counts (`kernel.rs:48-58`: perceive 5, physiology 10, fidelity 50, element 10). No event queue, although framework §4.2 promises one; everything resolves on tick boundaries.
- **Multi-rate exists for cognition only**: per-person perceive/integrate/decide at 0.5 / 0.5 / 2 s, leaders ≤ 1 s, Element leaders 2 s (`Rates`, `kernel.rs:82-131`, `schedule :340-420`). Decisions all happen on perception steps (every 0.5 s); fire is resolved in `decide` (`kernel.rs:476`), so **a duel's reaction time is quantised to 0.5 s and two men due in the same step fire "simultaneously"** (deferred rounds).
- Several staleness constants are in **perception calls, not seconds**: `STALE_CALLS` (`lib.rs:228`), `DIN_REFRESH_CALLS` (`:232`), `FRIEND_LOS_REFRESH_CALLS`. Changing `Periods::perceive` silently changes their meaning.
- **No hours/days scale**: no time skipping when everything is coarse, no Ledger tier (framework §13 table), no diurnal light (`Light::ambient` constant, `world.rs:183`), no sleep, food or water. A week is 6.05 M ticks; every tick still runs comms, runners, loose-list, movement, succession over all units.

## 3. Space and terrain

- `Terrain` (`crates/core/src/terrain.rs:213`): one dense raster, f32 height at nodes + f32 veg height + f32 extinction per cell ≈ **12 B/cell**, plus vector walls (25 m `WallGrid`), excavations, obstacles. All scenarios ≤ 3.4 km, cell 2–4 m.
  - 10 × 8 km Napoleonic field @ 4 m: 60 MB. 20 × 20 km @ 4 m: 300 MB; @ 2 m: 1.2 GB. 50 × 50 km corps @ 4 m: 1.9 GB. Batch workers each clone it (`scenario.rs:603`).
  - Sight lines sample every cell/2 (`terrain.rs:445`), with block maxima skipping (`wallgrid.rs` `BlockTops`); fine up to MAX_VISUAL_RANGE 1200 m (600 samples @ 4 m). Artillery observation at 5–10 km needs a mip hierarchy.
  - Room scale: walls are vectors, so rooms are representable as wall segments, but there are no floors, doors, windows or roofs, and the **sight cache quantises positions to 2 m and may reuse a stale line for `STALE_CALLS`** (`lib.rs:745-757`). Around a door jamb at 3 m that is wrong, not just coarse.
- `MAX_VISUAL_RANGE` 1200 m is global (`senses/src/params.rs:8`). It drives the fidelity bound (refine 1284 m, coarsen 1484 m). Napoleonic armies stand 0.5–1.5 km apart all day, and formed bodies are visible at 2–4 km (dust, colour, glint, telescopes), so **the Element tier never engages in a Napoleonic or medieval battle.**

## 4. The Element tier: how general it is

- Generic in data: any leaf unit with members and a leader (`fidelity.rs:176-214`). The layout is the record, speeds come from each man's load and fitness, tolerances from the formation interval. Nothing is US-specific except `rb scale` (`march_world`, `scenario.rs:602`: `us_platoon` only).
- Structurally limited:
  1. **One level only.** There is no company, battalion or brigade element. `Echelon` is a hard-coded enum `{Team, Squad, Platoon, Company}` (`core/src/org.rs:80`, parser `data/src/org.rs:8`). Maida has to call a battalion `Company` and a company `Platoon` (`maida.rs:77,86`). That violates P5 for any higher echelon.
  2. **Out of contact only**, by the open-field detection bound. Elements never fight (framework §13: aggregated combat deferred).
  3. **Members are still persons in every array.** n×n tables, `schedule`, pair index, `tg`, fingerprint and `element_step` per-member placement are all O(members). docs/05 §12.6 measures it: the gain shrinks with size (division 1.35×).
- Element perception (`SawElement`, groups in `pairs.rs`) exists, but only for friendly Elements. Enemy groups are "beyond range by policy".

## 5. Parallelism inside a run

None. The kernel is single-threaded; `std::thread::scope` is used only across seeds (`harness/src/pool.rs`, gallery). The design already permits deterministic parallelism:
- RNG is counter-based per (seed, tag, tick, observer[, target]) (`lib.rs:700` `key_o`, `pair_draw`), so no shared stream.
- Vision writes only row `o` of the pair tables (`row = o*n`) and `out[o]`. Shared mutable scratch: `clearance`, `fnear`, `pi.escratch`, `pending` events, `los_queries`. Make those per-thread, merge events in observer order.
- Hearing: iterate listeners in parallel with shots inner (same per-listener order). The snr table is indexed `[si*n+l]`.
- Integrate: each man mutates only his own belief and nerve. Shared: `next_key` (global synthetic-key counter, `integrate.rs:98,224`), which is a true sequential dependency; replace it with per-person keys (bit-identical only if keys never feed RNG streams or orderings; check `AimPoint::Contact`), plus `w.log.push`.
- Controllers: `observe_and_propose` (`kernel.rs:554`) is already phase A of a two-phase step. It needs `Controller: Send`, a per-index billet cache (already per index) and per-thread proposal vectors concatenated in index order.
- Amdahl: Maida 99 % in these three stages, so six parallel tasks give ≈ 4.5×. Regiment march 83 % gives ≈ 3×. It is a lever for a single interactive or large run, not for batches, which already fill the cores.

## 6. Memory per person

- Pairs: ≈ 200 B × n per person (n = roster), so the pairs term is about 200·n bytes per man.
- In contact: + ~250 KB/man at Maida (beliefs and percepts proportional to the enemies he sees).
- Out of contact otherwise: < 10 KB/man.
- Replay: 22 B per man-sample (JSON text) at 1 Hz. Division 1 h = 263 MB; 50 k men × 8 h = 32 GB. It is built as **one in-memory `String`** (`harness/src/main.rs:694-860`), so peak RAM is about the file size. Full-resolution terrain is also written as text, ≈ 3 B/node (75 MB for 20 km² @ 4 m). Carried Element men get a per-man record every sample (`:820-831`).
- Event log: unbounded `Vec<Event>` in memory, some variants with `String` (`core/src/events.rs:54`).

## 7. Scaling architecture (concrete)

Items marked **[exact]** keep every 1944 timeline bit-identical: same candidates in ascending index, same arithmetic. That has to be checked with `rb fingerprint --vs` as in docs/05 §10.

### A. Exact algorithmic fixes (do first)
1. **Contact index in Belief** [exact, S]. Keep a key→slot map next to `contacts`, like `Noticed::fidx` does for friends: a sorted vec or a small open-addressing table keyed on `ContactKey`. Use it in `integrate.rs:236` and `:306`. Gate the synthetic-merge scan (`:238`) and report association (`:392`) through a coarse grid of the man's own contacts. Expected: Maida integrate 259 → ~30–50 µs/man-s, **≈ 2.3× on Maida overall**; nothing changes at platoon scale.
2. **Clear dead rows once** [exact, S]. Clear a row on the can-act → can't transition, not every step (`lib.rs:684`). Removes O(dead·n).
3. **Enemy spatial hash** [exact, S–M]. Reuse the friend hash (`pairs.rs`) with a 1200 m cell (MAX_VISUAL_RANGE × light): gather 3×3 cells, sort ascending, as `friends_near` already does. Lazy clearing of `tracks` for pairs that left range, using the `fseen`/`ostep` trick (otherwise a track survives out of range). Gain: front length / 2.4 km. A 10 km division front gives ≈ 3–4× on enemy vision; zero at platoon scale (docs/05 §10.1 already measured that).
4. **Ballistics corridor query** [exact, S]. Bucket persons in the same per-tick grid and walk the cells along the ray (DDA) at `NEAR_MISS_RADIUS`. Sort candidates by index before `Cand` processing (`ballistics.rs:297`). O(rounds·n) becomes O(rounds·k).
5. **Rallier grid** [exact, S]. A grid of ralliers per side with cell = `LEADER_R_M` (`integrate.rs:171`). The result is a max, so it is order-free.
6. **Fidelity nearest-opponent grid** [exact, S] (`fidelity.rs:196`): ring search on a per-side coarse grid (500 m).
7. **Calls → seconds** [exact at default periods, S]. Express `STALE_CALLS`, `DIN_REFRESH_CALLS` and `FRIEND_LOS_REFRESH_CALLS` in seconds (`lib.rs:228-232`), so `Periods::perceive` can change for small scale.

### B. Sparse pair storage, fine observers only (`lib.rs:118-494`) [exact, M]
Replace the six n×n tables with one `PairState` struct (all six fields, ~200 B, or ~120 B with f32 times relative to t0). Store it per **active observer** (DUE/LISTENING: fine men and Element leaders) in an open-addressing map keyed by target index, inserted on first non-default write and removed when it returns to the defaults (track None, dwell NaN, cue never read...). Rows of INACTIVE men cost 0. Remap on fidelity switch is just "row exists or not": a refined man starts with an empty row, which is what `NEED_NONE` men effectively have now. Their pair state is not read while inactive, but on refinement the fine model currently finds their **old** rows, so verify that `disaggregate` + seeding make old rows irrelevant, or keep a cold copy.
- Expected: division march 2 GB → < 50 MB (≈ 700 active × ~100 live pairs × 200 B ≈ 14 MB). Batches of division seeds fit 6-wide. Maida unchanged (dense), so B alone does not solve battles; C does.
- Also stops the n² copy in `ensure` on every roster growth (reinforcements).

### C. Formation perception: range-LOD of percepts (result-changing; the battle-scale lever) [L]
Beyond `R_ind`, enemies (and non-own friends) in a formed group are perceived as one target. `R_ind` ≈ the longest per-man cue range, `CUE_POSTURE_M` 400 m × light; or a per-era parameter, e.g. 150–300 m for close order. The target carries centroid, frontage, depth, count up/down, posture of most, firing, smoke, as `SawElement` does for friends now (`lib.rs:542` `groups`, `Percept::SawElement`, `Belief::elements`). This is perception aggregation, not decision aggregation: **each man still decides from his own belief** (rule 1 holds); his belief simply holds "French column, ~600, 700 m, closing" instead of 600 contacts. That is also more faithful (a man at 700 m sees a body, not men).
- Groups: units whose able men lie within a hull/radius gate (close order, columns, lines); otherwise fall back to per-man.
- Detection hazard: group signature (N, frontage) with the same `lam` form; `eyes` for the observer's formed body (one observer per file of N can stand for N: the leader's-eye rule already used by Elements).
- Fire at groups: area/volley fire (`area_target` exists in doctrine) aims at the group's centroid and frontage; ballistics then resolves rounds against real bodies via item A4 (exact physics).
- Cost: O(observers × groups) instead of O(observers × enemies). 50 k men, ~100 visible battalions: 5·10⁶ vs 1.25·10⁹ per step, **≈ 250× on vision, similar on integrate and belief memory** (Q7: 25 k contacts → ~100 marks per man).
- Check: the lodcheck method with a per-man reference run of Maida at R_ind = ∞ vs 300 m (casualties, first volley, time to break, line-gap curve from `linefight`).

### D. Hearing at volley scale (Q4) [M; first part exact]
- Exact part: compute the masker per listener once per step (power sum of impulses in arrival windows binned at `IMPULSE_MASK_WINDOW_S`), not per shot × listener. Requires the masking test to be expressible per bin; it is not identical as written (per-shot window), so that is likely FAST_NUMERICS-grade.
- Result-changing part: a unit's discharge within one step is one source (N muzzles, +10·log10 N dB, centroid, spread). The listener hears "a volley from the column at bearing b". O(S·L·R) becomes O(units_firing · L).
- `din` per listener from a coarse noise grid (e.g. 50 m, refreshed every 1 s) instead of `level_parts` over all recent sounds (`world.rs:36`).

### E. Hierarchical aggregation above the leaf [L]
- Make `Echelon` data (a rank number plus name from the era pack) instead of an enum (`core/src/org.rs:80`, `data/src/org.rs:8`). Needed anyway for battalion, brigade, division, legion and banner.
- **Composite Element**: when every child of unit U is coarse, steady, and U's leader is steering them as one (march column, bivouac), U becomes the element. One step, one perceiver (U's leader; child leaders become LISTENING with decisions on order arrival only, P9 rule 1 kept by waking them for any order or contact), and no per-member work at all.
- **Lazy member records**: store (layout offset, element track index, fatigue/energy integrator state). Fatigue and energy on piecewise-constant speed are closed form (Pandolf × dt), booked only on refinement or query. `element_step`'s per-member `keep_station` and terrain-cell checks (23 % of steady regiment cost, docs/05 §12.6) go away for composite elements.
- Remove carried men from per-step passes: maintain `active` and `loose` lists incrementally (already done for `loose`, `kernel.rs:322`). `schedule`, `tg`, the pair index and the fingerprint iterate active men plus elements only.
- Expected: division march ~30× → ~300–1 000×. Corps march (30 k) feasible at ~100×.

### F. Multi-rate stepping and long time [M → L]
1. **Macro tick when nothing is fine** [M; exact for every 1944 scenario, which has zero switches or fine men throughout]. If no Entity unit is within `refine_m` of an opponent, no loose man and no message in flight, advance `w.t` by `Periods::element` (1 s), or up to the next due perception or element step. Comms deliveries need true timestamps: implement the §4.2 event queue (sub-tick times for message end, round arrival and runner hand-off) instead of per-tick polling (`kernel.rs:261`). That gives 10× fewer ticks on marches.
2. **State-dependent rates for coarse leaders**: bivouac, entrenching or at rest at 30–60 s, with wake on order, contact or fire. This is result-changing but only out of contact, and lodcheck-able.
3. **Ledger tier** for sieges and camps: day-scale rates on rosters (food, water, disease, sleep debt, works dug in m³/man-h). Needs new physiology (sleep, rations) and a diurnal light/temperature model (`world.rs:183`). L.
4. A siege day is then ≈ 8.6 k macro ticks + a few thousand leader decisions per unit. Fine periods are spent only on sorties and assaults.

### G. Terrain tiles and LOD [M–L]
- Tile the raster (e.g. 256×256 cells; `Arc` shared across batch workers instead of `terrain.clone()`). Allow per-tile resolution: 0.5–1 m tiles where Entity men are (towns, trenches, rooms), 8–32 m where only Elements and long sight lines pass.
- Keep `ground()` bilinear on the finest tile present; 1944 maps are single-resolution, so they stay exact.
- Max-mip pyramid (extend `BlockTops` to several levels) for long sight lines (artillery observers, telescopes at 2–5 km): O(log) per line.
- Indoor: floors, doors and windows as vector features (walls exist), and the sight cache with a finer quantisation or no cache below ~20 m (`lib.rs:745`).
- Expected: 50 × 50 km at mixed resolution in < 300 MB, against 1.9 GB dense @ 4 m.

### H. Small scale (duel, room, 2-man patrol)
- Headroom: a duel runs at 12 800×, so a finer resolution is affordable by ~50×.
- After A7 (calls → seconds), allow `Periods::perceive` = 1 (0.1 s) and a **close-range rate**: `contact_close_s` 0.1–0.2 s when an enemy is believed within ~30 m (`Rates`, `kernel.rs:82`).
- Sub-tick fire timing from the event queue (F1): a shot's time = decision time + the man's reaction/aim latency (drawn, not quantised). The deferred-rounds rule (`kernel.rs:473-519`) then orders exchanges by time.
- dt = 0.05 s for room clearing (walk 1.5 m/s → 7.5 cm per tick).
- Gate all of this by scenario or option, so the 1944 platoon timelines remain bit-identical.

### I. Deterministic parallelism (section 5) [M]
- Vision and hearing: by observer/listener over rows. Integrate by man, after `next_key` becomes per-person. Controllers: phase A in parallel, phase B (arbitration) sequential as now.
- Merge events, percepts and proposals in index order. Use a fixed chunking independent of thread count, so results do not depend on core count.
- Expected 3–4.5× wall with six parallel tasks for single large runs. [exact if `next_key` is handled]

### J. Replay and log [M, exact for the sim]
- Binary columnar chunks: varint delta per man per sample, posture/state bits only on change. Expect ~3–5 B/man-sample, against 22.
- For carried Element men, write one element sample (centroid, heading); the layout is written once at coarsening.
- Stream to file in chunks (bounded RAM); terrain as binary tiles (f16/delta). Events streamed to disk as well, not kept in a `Vec`.
- Expected: division 1 h 263 MB → ~20–40 MB; 50 k × 8 h → ~1–2 GB with elements, and streaming means RAM is no longer O(file).

## 8. What stays bit-identical for 1944

| item | exact | evidence needed |
|---|---|---|
| A1–A7, B, I (with `next_key` care), J, G (single-resolution maps) | yes | `rb fingerprint --vs` all scenarios × seeds 1–3, `--features rb-core/legacy-numerics` |
| E, F1 | yes for all current 1944 scenarios: they have zero fidelity switches (docs/05 §11.2, §12.5), so composite Elements and macro ticks never trigger; approach/march/relay change → lodcheck | lodcheck on approach, march, relay |
| C, D (aggregate part), F2, H rates | no, result-changing; gate by era/scenario, or validate by z-runs as in docs/05 §9.2a | `rb validate`, lodcheck vs per-man reference |

## 9. Prioritised top 10

| # | item | effort | expected gain | exact? |
|---|---|---|---|---|
| 1 | **Contact key index + gated association scans** (`integrate.rs:236,306,392`) | S | Maida ≈ 2–2.5× now; removes the cubic term in every big fight | yes |
| 2 | **Sparse per-active-observer pair store** (`senses/src/lib.rs:118-494`) | M | division 2 GB → < 50 MB; division batches 6-wide; no n² copy on growth | yes (check refine path) |
| 3 | **Formation perception beyond R_ind** (enemy `SawElement`, group fire targets) | L | 50–250× on vision/integrate/belief memory in Napoleonic, medieval and WWI battles; the only route to 30–70 k men | no, lodcheck vs per-man Maida |
| 4 | **Volley hearing + per-listener masker** (`lib.rs:1009-1060`, `world.rs:36`) | M | removes the O(S·L·R) term; required before any 5 k+ musket fight | partly |
| 5 | **Spatial grids: enemies, ballistics corridor, ralliers, fidelity nearest, blast wake** (`pairs.rs`, `ballistics.rs:297`, `integrate.rs:171`, `fidelity.rs:196`, `kernel.rs:352`) + dead-row fix (`lib.rs:684`) | S–M | 3–4× on wide fronts; kills every remaining O(n²) | yes |
| 6 | **Data-driven echelons + composite Elements with lazy member records** (`org.rs:80`, `fidelity.rs`) | L | division/corps march 10–30×; corps feasible | yes for 1944 battles |
| 7 | **Deterministic parallel perceive/integrate/decide** (`kernel.rs:268-292,554`) | M | 3–4.5× wall per run with six parallel tasks | yes (`next_key`) |
| 8 | **Event queue + macro tick when nothing is fine; calls → seconds** (`kernel.rs:249`, `lib.rs:228-232`) | M | 10× fewer ticks on marches and sieges; unlocks small dt for CQB | yes for current scenarios |
| 9 | **Streaming binary replay with element samples** (`harness/src/main.rs:694-860`) | M | 5–10× smaller; bounded RAM; 50 k × 8 h viewable | yes |
| 10 | **Terrain tiles/LOD + mip sight + indoor features; Ledger tier and diurnal/sleep/ration models for days–weeks** (`terrain.rs:213,445`; new) | L | 20–50 km maps < 300 MB; sieges at day scale; rooms at 0.5 m | yes for single-res maps |

Small-scale rider (cheap, after #8): close-range contact rate 0.1–0.2 s, sub-tick shot times, finer or no sight cache under 20 m. The duel has 50× speed headroom for it.
