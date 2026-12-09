# Real Bellum: platoon against platoon (M1)

Draft 0.1 · 2026-12-07 · builds on `01-framework.md`

The first playable slice and the reference fidelity for everything coarser. Scope: two infantry platoons, 1944 western Europe, daylight, one terrain patch of about 1 km², small arms and hand grenades, no radios below company. Each model below is the *first* model of its node (P8); each names its port so it can be replaced.

## 1. Forces

Values are grade D/B until checked against the cited establishment; see `data/eras/1944/`.

**US rifle platoon** (T/O&E 7-17, 1944): 41 men.

| Element | Billets | Weapons |
|---|---|---|
| Platoon HQ (5) | Platoon leader (2Lt), platoon sergeant, platoon guide, 2 messengers | M1 carbine, M1 rifles |
| Rifle squad ×3 (12) | Squad leader, assistant squad leader, 2 scouts, BAR team (gunner, assistant, ammunition bearer), 5 riflemen (one with grenade launcher) | M1 rifle; one M1918A2 BAR |

**German rifle platoon** (Schützenzug, KStN 131, 1944 pattern, simplified): about 34 men.

| Element | Billets | Weapons |
|---|---|---|
| Zugtrupp (4) | Zugführer, Zugtruppführer, 2 messengers | MP 40, Kar 98k |
| Gruppe ×3 (10) | Gruppenführer, MG team (Schütze 1 gunner, Schütze 2, Schütze 3), 6 riflemen (one is deputy leader) | MG 42; Kar 98k; MP 40 for the leader |

Doctrinal contrast the simulation must reproduce: the US squad's fire is spread across semi-automatic rifles with the BAR as a strong point; the German Gruppe is built around the MG 42, with riflemen protecting and feeding it.

## 2. World

- **Terrain**: heightmap on a 2 m grid; per cell a vegetation layer (height, optical extinction per metre); vector walls and hedgerows (height, thickness, material). Materials carry an equivalent mild-steel thickness or a penetration depth table for rifle ball.
- **Light and weather**: daylight, clear, light wind (M1 constants; the port exists).
- **Noise field**: ambient dB plus transient contributions from every shot and explosion, decaying with distance. Feeds voice and whistle reach and the stress model.

## 3. Models and their ports

### 3.1 Movement (port: `Locomotion`)

Speed by posture and pace (walk, quick, rush, crawl) from trial data, reduced by slope, vegetation and load. Energy cost by the Pandolf equation; cumulative energy feeds fatigue. Rushes are limited in duration (3–5 s: "I'm up, he sees me, I'm down") by doctrine and by fatigue.

Body mass, fitness (VO2max, W'), the itemised load, fatigue (W' used, recovering below critical power) and endurance (Bink), who carries what and who gets the heavy roles: docs/19-physique.md.

### 3.2 Perception (port: `Senses`)

Per observer–target pair, each perception tick (0.5 s):

- Line of sight against terrain and walls, with the target's visible height by posture (standing 1.7 m, kneeling 1.1 m, prone 0.35 m) and eye height of the observer.
- Detection as a hazard: `λ = λ0 · g(range / apparent size) · τ · m · s · a`, where `τ` is optical transmittance through vegetation, `m` is a motion factor, `s` a signature factor (firing: muzzle flash and blast), `a` the observer's attention to that sector (scanning a sector, or suppressed and not looking). `P(detect in dt) = 1 − exp(−λ dt)`. The form follows the search models of NVL/Johnson lineage; constants are T-graded until calibrated against detection-time trials.
- Once detected, a target is *tracked* while visible; position error shrinks with observation time and grows with time unseen.
- **Hearing**: every shot is heard far beyond sight. The listener gets a bearing with error (± 15–30°) and a weapon class (rifle, MG, SMG) by skill, and a rough range. A supersonic bullet passing within a few metres gives a crack, which alerts and suppresses but gives poor direction.
- Identification of side: by uniform and silhouette at short range; beyond that a contact is "unknown" unless seen firing from the enemy side.

### 3.3 Fire (port: `Ballistics`)

- **Aim**: the shooter aims at a point (a tracked target's believed position, or an area). Angular error per shot is Gaussian in two axes: `σ² = σ_weapon² + σ_hold²(skill, posture, support, fatigue, stress) + σ_range_est² + σ_lead²(target motion)`. Time spent aiming reduces `σ_hold` towards its floor.
- **Flight**: point-mass with drag (G1 form, ballistic coefficient), resolved in segments against terrain, vegetation (deflection ignored at M1), walls (penetrate or stop, with residual velocity) and bodies. Bodies are posture-dependent cylinders split into regions.
- **Suppression input**: every round that passes within 10 m of a person or strikes within 5 m is a near-miss event, weighted by proximity and by being supersonic.
- **Automatic fire**: bursts at cyclic rate; per-round dispersion grows with burst length and with poor support (bipod prone vs. hip). MG beaten zone emerges from dispersion and flight.
- **Grenades**: thrown to an aimed point with error; fuse delay; fragments as a radial distribution with a lethal-area model (M1: per-target hit probability by distance and exposure, fragments become wounds).

### 3.4 Wounds and physiology (port: `Body`)

- A hit picks a region from the struck point. Severity from region and impact energy, with distributions shaped after the AIS and the casualty-criteria literature.
- Each wound sets: immediate incapacitation probability (central nervous system or massive thorax damage: immediate; limbs: rarely immediate), a bleeding rate, and capacity reductions (mobility, arm use, consciousness).
- Blood volume 5 L; class III–IV haemorrhage (>30–40 % loss) gives shock, loss of consciousness and death if untreated. Tourniquets did not reach routine use in 1944: buddy aid is pressure dressing, which reduces limb bleeding; torso bleeding is not controllable in the field.
- Psychological incapacitation is handled by `Nerve`, not by wounds: a lightly wounded man often stops fighting.

### 3.5 Nerve (port: `Nerve`)

Two quantities per person:

- **Suppression** (fast; seconds): rises with near misses and nearby impacts, decays with a time constant of a few seconds once fire stops. Above thresholds: seek cover, stop moving, fire unaimed, stop observing.
- **Stress** (slow; minutes): rises with suppression, casualties seen nearby, being wounded, isolation, and inaction under fire; falls with a leader close by, comrades close by, success, time without fire. Training and cohesion scale both.

States: *steady* → *pinned* (stays down, may fire blindly) → *shaken* (will not advance, may withdraw on own initiative) → *broken* (flees or surrenders). Leaders can restore a pinned man by presence and voice; this costs them exposure and attention.

Participation emerges: a pinned man does not fire aimed rounds. Target band for the M1 validation: a substantial fraction of riflemen deliver little effective fire, with crew-served weapons and leaders firing most (Rowland 2006); Marshall's specific ratio is not a target.

### 3.6 Communication (port: `Comms`)

| Channel | M1 model |
|---|---|
| Voice | Normal speech or shout. Received if the speech level at the listener exceeds the noise level by a margin (speech level falls 6 dB per doubling of distance; shout ~ 88 dB at 1 m, normal ~ 60 dB). Message duration from word count (~2.5 words/s). Garbling probability rises as the margin falls. |
| Whistle | Codes from the plan's table (e.g. 1 blast: attention / fire; 3 blasts: cease fire, shift). Louder than voice (~ 110 dB at 1 m), carries only codes. |
| Hand and arm signals | Receiver must have line of sight and be looking towards the sender (attention). Fixed vocabulary from the field manual. |
| Runner | A messenger person physically carries a verbal or written order. Verbal orders lose detail with length. The runner is a target and may be hit. |

### 3.7 Organisation, orders, controllers (port: `Command`)

Every person has a controller. M1 AI controllers:

- **Individual**: immediate actions (react to fire: get down, find nearest cover in the direction of advance, return fire at a known contact), use of the weapon (aimed vs. suppressive fire, ammunition discipline), buddy aid, following the leader and keeping interval.
- **Team and squad leader**: drills from the 1944 manuals (FM 7-10, FM 21-100; German H.Dv. 130/2a): movement formations (column, wedge, skirmish line), react to contact, fire and movement by teams, base of fire and manoeuvre element, assault, consolidate, defend a position, break contact. Reports upward.
- **Platoon leader**: receives a mission from company (scripted in M1), makes a simple plan (base of fire + manoeuvre or hasty defence), issues orders by voice, runner and signals, places himself, reacts to reports.

Seat policy Chain: the player can sit in any person of their platoon.

### 3.8 Fidelity (P9)

Two models for a squad:

- **Entity**: each soldier individually, everything above.
- **Element**: the squad moves as one body along its route at the slowest member's pace; per-person energy, water and fatigue are booked; no fire, no perception at individual level (the element has a leader-level perception check against a conservative horizon).

Policy: a squad is entity-modelled when any enemy is within *max detection range + 2 × policy period × max speed* with possible line of sight, or within 300 m of a human seat. Disaggregation places soldiers in the unit's formation around the element position with seeded jitter.

## 4. Validation targets (M1)

| Rung | Target | Source to check against |
|---|---|---|
| Component | Rifle and MG drop and time of flight match firing tables within 5 % to 600 m | TM / firing tables |
| Component | Hit probability of an unstressed trained rifleman against a standing man-target, 100–500 m, matches range-trial curves | Trial data (e.g. BRL, Weiss 1950s) |
| Component | March speeds and energy cost by load match Pandolf and FM 21-18 | Pandolf 1977; FM 21-18 |
| Engagement | Rounds expended per enemy casualty in the thousands at platoon level over a typical firefight, not tens | OR literature (Rowland; Dupuy) |
| Engagement | Cause of casualties: most from crew-served weapons when present | |
| Engagement | Duration and distance: most small-arms engagements opened under 300 m | |
| Engagement | Attacker without fire superiority stalls; with it, closes | Qualitative, doctrine |

## 5. Experiments M1 must support

- A/B by common random numbers: e.g. same scenario with and without the BAR, with and without whistle signals, with green vs. trained troops.
- Monte Carlo of 1 000 runs per configuration in minutes on this machine.
- Event log per run; summary statistics per batch.

## 6. Status (2026-12-07): first integrated build

All models above exist at their first fidelity; the hedgerow scenario (US platoon attacks a German platoon behind a stone wall across ~1 km of open, rolling ground with a crest at 380 m) runs end to end at ~300× real time per core. 51 unit tests; `rb lodcheck` passes on 120 paired seeds.

First batch (120 seeds, trained vs trained, no supporting arms):

| Measure | Median (p10–p90) |
|---|---|
| Outcome | defence holds ~90%; defender breaks ~7%; attacker takes the wall ~1% |
| First shot | 282 s, opened by the MG 42 at ~500 m (doctrinal 600 m in defence) |
| US / German incapacitated | 8 (4–13) / 5 (1–10) of 41 / 34 |
| Rounds fired US / German | ~1 000 / ~2 300 |
| Rounds per enemy hit | US ~200, German ~120 |
| German hits by weapon | MG 42 ~50%, rifles ~35%, grenades and MP ~15% |

Reading: a lone rifle platoon attacking an MG-armed platoon over 500 m of open ground without mortars or artillery stalls at the crest, which is the qualitative validation target "attacker without fire superiority stalls". The MG 42 dominates German effect as expected. Rounds per hit at platoon level fall in the hundreds; the OR band to check against is still to be sourced (section 4).

A/B on common random numbers (60 seeds): removing the MG 42 cuts German fire by ~60% and raises German losses; attacker success remains ~0% because the US still crosses the open without suppression.

Integration fixes worth remembering:

- Arbitration refuses a shot through a friend within 40 m in the line of fire (removed most fratricide).
- A garbled order is not adopted; the man follows his leader. Garbling as a confident *wrong* order produced phantom fire missions.
- Full orders by voice only within reliable reach (≈ 60 m shouted in quiet, 18 m in a firefight); beyond that, runner or walk over.

Known gaps, next iteration:

- Refused acts are invisible to controllers; doctrine should see refusals (e.g. a runner it thought it had sent).
- Noise field: `NoiseField::level_at` overstates impulse masking (comms compensates with a tuned constant); replace with a proper impulse-to-equivalent-level model and retune.
- `Terrain::sight` dominates perception cost on hilly ground; add a coarse max-height grid in core.
- Core requests from the subsystem builds: member roles in `BilletView`, `Wound.dressed`, `Percept::NearMiss.supersonic`, visible weapon class in `Percept::Saw`, contact source in `Contact`, doctrine seed, battle-sight zero per weapon.
- The US plan does not use the crest as a support position or the hedgerow as a covered approach: terrain analysis in the platoon leader is the next doctrine task.
- Validation suite: firing-table and Pandolf component checks exist as unit tests; engagement bands need sourced numbers.

## 7. Status, round 2 (2026-12-07)

**Scenarios.** `rb batch --scenario all` covers five scenarios, so calibration is not fitted to one map:

| Scenario | Description |
|---|---|
| hedgerow | Open ground and a stone wall |
| bocage | 180 × 200 m fields; earth banks topped with hedges that block sight (optical depth 2.5 /m); firing ports and gates are cut through them |
| counterattack | Germans attack a crest held by the US |
| lanzerath | Vignette V1: 22 US in foxholes against four FJ platoons in two waves |
| meeting | Meeting engagement |

**Validation.** `rb validate` checks the docs/03 §4 bands over every scenario. Results after this round:
- In band: wound-region shares; hits within 200 yd.
- Misses:
  - killed per man hit: 0.44 against a band of 0.18–0.40;
  - hits within 300 yd: 0.77 against ≥ 0.80;
  - rounds per hit: 70 against 75–300;
  - Lanzerath attacker-to-defender loss ratio: about 1 against ≥ 4.

**Mechanisms added**
- Smoke: Gaussian puffs with Beer–Lambert attenuation; FieldSmoke supports HC, WP and Nb 39.
- Leader rally, and recognising a weapon by sight.
- Gap-aware hearing.
- Perception about 6× faster.
- Terrain analysis for support positions and covered routes (doctrine `ground.rs`).
- Defensive slots spread across the facing and snapped to walls.
- Hold-fire orders.
- Feedback when an act is refused.
- Eavesdropping rules.
- Voice reach derived from the noise level.

**Fratricide fixes.** Fratricide was 7–25 hits per run in the bocage. The causes:
- the ray started at the eye, so a comrade lying alongside got hit at 0 m;
- grenades were thrown with friends inside the 15 m fragment radius.

The muzzle now sits 0.7 m forward, and a throw is refused if a comrade, or the thrower, is exposed to the burst. A friend-in-line check uses where the shooter believes his friends are. Fratricide is now about 1–2 per side per run.

**Open issues**
- Smoke is never thrown in practice.
- Foxholes are rings of walls because the terrain has no pits.
- The Lanzerath assembly area is visible from the ridge.
- Lethality is too high.
