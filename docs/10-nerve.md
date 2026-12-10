# 10 — Nerve: graded, recoverable responses to stress

Status: December 2026. Replaces the single permanent "Broken" state (docs/02 §3.5) with
graded states, each with a way back, and makes the nerve thresholds per-pack data (the first
slice of docs/09 WP 2.3). Code: `rb_core::person::NerveState`, `rb-senses integrate::update_nerve`
and `params.rs` (nerve block), `rb-doctrine individual::{reflex, fall_back}`, `close_order`;
`rb-sim pack::apply_params`; report lines in `rb run`/`rb batch` (`<side> nerve: ...`).

## 1. States and transitions

Suppression (seconds) and stress (0..1, minutes) are unchanged inputs (docs/02 §3.5; docs/04
§3.2 severity). What a man does with them:

| state | enters | does | leaves |
|---|---|---|---|
| Steady | — | fights, follows orders | — |
| Pinned | suppression > PIN_ON | stays down where he is, crawls only | suppression < PIN_OFF (seconds) |
| Shaken = gone to ground | stress > SHAKEN_ON | stays in or crawls to the nearest cover, will not advance (doctrine and kernel refuse moves toward the threat), fires little (unaimed share SHAKEN_UNAIMED) | stress < SHAKEN_OFF (+ rally): quiet, cohesion, a leader nearby |
| FallingBack (open order only) | stress > FALLBACK_ON | goes back to cover in the rear: to his leader if the leader is behind him, else to the nearest friend behind him, else FALLBACK_STEP_M (50 m) straight back to cover; there lies facing the threat; goes back again if fire still finds him after 40 s. In a hole of a position he holds he stays down in it while no enemy is within 30 m; otherwise he leaves a hole only once the fire slackens; a rearward order (withdrawal) he follows | stress < FALLBACK_OFF (+ rally) → Shaken → Steady, then his standing order takes him forward again |
| Broken = routed | stress > ROUT_ON + 0.05·leadership and drive ≥ ROUT_DRIVE_MIN | runs from the threat until no known enemy within 250 m and no fire, then lies hidden; holds fire; gives himself up to an enemy on him (close order; a defender in his trench, `give_up`) | stress < ROUT_OFF (+ rally): minutes of quiet far from the fight — rare in a battle |
| (surrender) | enemy on him, nerve gone, no way out (unchanged) | `Act::Surrender` | — |

drive = ROUT_K_FLIGHT (0.6) × share of the friends he sees within ROUT_SEE_R_M (50 m) who are
fleeing + ROUT_K_LEADER (0.25) if his leader is believed down + ROUT_K_FLANK (0.3) × evidence of
an enemy on flank or rear + ROUT_K_GREEN (0.5) × (1 − cohesion) + ROUT_K_CLOSE (1) in close
order; ROUT_ON 0.95, ROUT_DRIVE_MIN 0.6. The terms are the man's own percepts and situation
estimate (docs/04 §3), so the rout follows what he perceives (P3). Stress alone, however high,
leaves him gone to ground or falling back: a trained man (0.2 from cohesion) routs with his
leader down and a quarter of the men round him running, or with an enemy in his rear and a few
running; a green one (0.35) with his leader down or an enemy behind him.

Recovery: stress falls at STRESS_QUIET_RATE once all is quiet for QUIET_S (no shot heard near),
at STRESS_RELIEF_RATE (0.002/s, × (0.5 + 0.5 cohesion)) once nothing has come *at him* for
QUIET_S though he still hears the fight (added with docs/10: without it a man who had fallen
back 50 m stayed shaken for the rest of a battle), at STRESS_LEADER_RATE × leadership with a
leader rallying him, faster when winning (momentum); the appraisal of the situation (losses,
leader down, friends falling back) keeps adding, so a leaderless, battered unit stays down. In close order a man does not fall back alone: he
holds with the body (Shaken halts it) or breaks with it.

Who is able: Pinned, Shaken and FallingBack men count as able (outcomes `side_able`, the
acting leader, drill/exercise measures); only Broken (routed) men do not. A routed man who
rallies counts again. Replay code 3 is the rout (it was the permanent "broken"); 4 is falling
back (render/SCHEMA.md).

## 2. Sources (what the shape rests on)

All qualitative; no source gives rates. Grades as docs/01 §14; "not re-read" means taken from
the summaries in docs/02-04, docs/07 and the task brief, not checked at the primary for this
change.

- Stouffer et al., *The American Soldier* vol. 2 (1949), ch. 2-3: fear rose with felt
  helplessness and exposure; men froze, went to ground, stopped firing far more often than
  they fled. C, survey data, not re-read.
- S. L. A. Marshall, *Men Against Fire* (1947): non-firers, men drifting back to cover and to
  others and being collected and sent forward by leaders. D (his figures are disputed; used only
  for the shape).
- D. Rowland, *The Stress of Battle* (2006): suppression rather than casualties stops attacks;
  defenders reached by the assault withdrew or surrendered. C via secondary summaries (docs/03
  row 21).
- Shils & Janowitz, "Cohesion and Disintegration in the Wehrmacht" (1948): surrender and flight
  came when the primary group broke up or the leader was lost. C, qualitative.
- German practice, H.Dv. 130/2a (Schützenkompanie): fall back to the next position, immediate
  counterattack (Gegenstoß). C, not re-read; Lanzerath (docs/03 V1): the Fallschirmjäger made
  repeated frontal assaults, fell back after each, regrouped and attacked again. C/D.
- Napoleonic: formed bodies broke as a whole (docs/07 §8.2 item 9; Maida, docs/07 §7 N1); many
  rallied behind and were brought back later (Muir, *Tactics and the Experience of Battle in the
  Age of Napoleon*, 1998). C, not re-read.

## 3. Calibration

See §5 for the numbers. Method (the user's): tune parameters and the approach so that the
current battles look reasonably possible on several signs at once — per side the share ever
in each state, time in state, how many come back, outcomes, casualties, and the `rb validate`
bands — not to re-enact one historical result.

## 4. Per-pack parameters (`[params]`)

A pack may override any parameter listed in `rb_senses::params::tunables()` (the nerve block:
thresholds, stress rates, rally, rout drivers, close-order shock) by name:

```toml
[params]
ROUT_ON = { value = 0.95, unit = "1", grade = "T", source = "why, where it was tuned" }
```

Every part is required (an override carries its own provenance); the unit must match the
parameter's. Applied when the pack is selected (`rb_sim::pack::select`, one pack per process);
parameters not named get their compiled-in value (the 1944 calibration). `rb check-pack`
rejects unknown names and wrong units. A parameter becomes overridable by declaring it
`pub static X: Tunable = Tunable::new("X", ...)` (rb-core `data::Tunable`, one relaxed atomic
load per read) and listing it in `tunables()`.

## 5. Calibration record (December 2026)

Tuned on (12 seeds each, `rb batch`, per-side nerve line of the report): **lanzerath, bocage,
meeting, counterattack, brecourt, raid-1916** (1944/1916 packs) and **maida-1806** (napoleonic).
Hold-out for the next change: **hedgerow**, the cqb exercises and any new battle. "old" is the
pre-docs/10 model reproduced by a pack override (`FALLBACK_ON` 5, `ROUT_ON` 0.9,
`ROUT_DRIVE_MIN` 0, `ROUT_OFF` −1, `STRESS_RELIEF_RATE` 0), which matched the gallery figures
(lanzerath Germans 36 % ever broken).

Steps, each measured on all seven:
1. Thresholds only (FALLBACK 0.8/0.68, rout = stress > 1 − drive): almost every man who fell
   back routed seconds later (the drive pulled the rout threshold to or below FALLBACK_ON).
   → Rout made an AND of stress and drive (ROUT_DRIVE_MIN), contagion from men *seen fleeing*.
2. Men who fell back stayed so for the rest of the battle (no quiet while shots were heard);
   raiders who fell back before the withdrawal stayed at their cover. → STRESS_RELIEF_RATE;
   falling back goes with a rearward order; ROUT_DRIVE_MIN 0.5 → 0.6 (lanzerath Germans still
   24 % routed).
3. STRESS_RELIEF_RATE 0.0012 → 0.002 (more men back within the battle; raid withdrawals up).
4. `rb validate`: lanzerath fell out of both its bands (assaults fail 0.75, losses 3.6): US
   riflemen who fell back left their foxholes in lulls and were shot. → A man falling back in a
   hole of the position he holds stays in it while no enemy is within 30 m (both bands back:
   1.00, 4.1). Within 30 m he may still leave it (the cqb-pair grenade test needs that).

Per side: share of men ever shaken (sh), fell back (fb; in brackets: came back from it), routed
(rt; came back), median incapacitated; percentages of strength, 12 seeds (maida 4 new, 12 old).

| scenario | model | outcomes | nerve | incapacitated |
|---|---|---|---|---|
| lanzerath | old | DefenderBroken 25%, DefenderHeld 75% | US: sh 30 fb 0 rt 8; German: sh 40 fb 0 rt 36 | US 9, German 39 |
| lanzerath | new | DefenderBroken 25%, DefenderHeld 75% | US: sh 31 fb 9 (2) rt 0; German: sh 36 fb 34 (11) rt 13 (5) | US 11, German 43 |
| bocage | old | AttackerBroken 17%, DefenderBroken 83% | US: sh 35 rt 23; German: sh 53 rt 35 | US 14, German 21 |
| bocage | new | TookObjective 8%, DefenderBroken 58%, DefenderHeld 33% | US: sh 39 fb 32 (12) rt 3; German: sh 55 fb 39 (14) rt 3 | US 16, German 26 |
| meeting | old | DefenderBroken 33%, TimeLimit 67% | US: sh 22 rt 13; German: sh 63 rt 48 | US 2, German 4 |
| meeting | new | TimeLimit 100% | US: sh 17 fb 14 (9) rt 0; German: sh 49 fb 34 (29) rt 0 | US 3, German 4 |
| counterattack | old | DefenderBroken 25%, DefenderHeld 75% | US: sh 32 rt 18; German: sh 30 rt 26 | US 11, German 13 |
| counterattack | new | DefenderHeld 100% | US: sh 25 fb 15 (8) rt 1; German: sh 35 fb 31 (11) rt 0 | US 13, German 13 |
| brecourt | old | AttackerBroken 25%, DefenderHeld 75% | US: sh 40 rt 28; German: sh 3 rt 2 | US 6, German 2 |
| brecourt | new | AttackerBroken 17%, DefenderHeld 83% | US: sh 30 fb 25 (8) rt 9 (4); German: sh 4 fb 2 rt 0 | US 9, German 2 |
| raid-1916 | old | AttackerBroken 8%, TimeLimit 25%, Withdrew 67% | British: sh 41 rt 34; German: sh 42 rt 23 | British 21, German 25 |
| raid-1916 | new | TimeLimit 42%, Withdrew 58% | British: sh 37 fb 31 (12) rt 3; German: sh 35 fb 21 (11) rt 0 | British 26, German 25 |
| maida-1806 | old | AttackerBroken 100% | French: sh 86 rt 74 | British 20, French 163 |
| maida-1806 | new | AttackerBroken 100% | French: sh 84 rt 75 | British 20, French 173 |

Reading: in the 1944 battles individual flight fell from a quarter to a half of a side to
0-13 %, replaced by falling back (15-40 %), of which a third to a half come back within the
battle (more in the open meeting engagement, fewer where leaders fall); outcomes move toward
"held"/time limit because men gone to ground or fallen back still count as able. Lanzerath:
the Fallschirmjäger fall back and some rout in a body when leaders fall and the men round them
run; most of the routed rally 10-15 min later (stress below ROUT_OFF, out of range) — the
regroup-and-come-again pattern, though the second assault is not organised by anyone yet.
Maida is unchanged by construction (close order: no individual falling back; napoleonic
`[params]` ROUT_ON 0.9 = the old BROKEN_ON).

Bands (`rb validate --runs 12`; old = b6a01ef, before docs/10; new = f46dabb). Every band not
listed kept its status; values moved by seed noise only unless noted.

| band | old | new | why |
|---|---|---|---|
| lanzerath: frontal assaults fail (0.8–1) | 0.83 ok | 1.00 ok | Germans fall back instead of routing; the US hold their holes |
| lanzerath: attacker/defender losses (≥ 4) | 4.59 ok | 4.12 ok | Germans stay in the fight longer and keep pressing: US losses 8.7 → 10.1 |
| raid ends with the party back out (≥ 0.5) | 0.50 ok | 0.42 MISS | 48 seeds: 0.60 → 0.50. Raiders no longer rout away; those left near the objective at the end are mostly medics and buddy aid (doctrine), some fallen-back men |
| raiders incapacitated or taken (≤ 0.25) | 0.41 MISS | 0.51 MISS | raiders stay in the fight instead of running |
| killed / men hit, bullet only (0.20–0.35) | 0.38 MISS | 0.43 MISS | more men stay exposed in close fighting; the band was already missed |
| killed / men hit, fragment only (0.03–0.30) | 0.30 ok (edge) | 0.36 MISS | the same |
| attacker success: bocage / counterattack / meeting | 75 / 25 / 25 % | 67 / 0 / 0 % | (no bands) the side gone to ground or fallen back still counts as able |
| Maida (all eight bands) | ok | ok | unchanged by construction |

Brécourt (attacker takes the position, German losses) missed before and after.

Open: no one leads the fallen-back men forward as a body (a leader's "rally and go again"
order); the routed come back straight to Steady; raid stragglers after the withdrawal are
mostly medics and buddy aid at the objective, not nerve; brecourt was outside its attacker-wins
band before and after.

## 6. Pinned as the man's own appraisal (the fine model, December 2026)

The threshold of §1 (Pinned while suppression S > PIN_ON, released below PIN_OFF) stays as the
coarse model. The fine model (`rb_senses::appraisal`, called from `integrate::update_nerve`) makes
Pinned the man's own judgement of the danger of getting up against the danger of staying down,
from what he perceives and believes (P3). It keeps the coarse structure and its factors (leader,
rally, assault commitment, close-order comfort) and scales S by a factor g, the product of:

| factor | reads | g | grade |
|---|---|---|---|
| aimed or area | share a of S from rounds within AIMED_MISS_M (1 m) of him (`Nerve::aimed`) | 1 + PIN_AIM_K (a − 0.5), K 0.6 | D |
| cover within a short rush | not in cover, cover (`Terrain::cover_near`) d ≤ PIN_RUSH_M (15 m) from him away from the threat | clamp((PIN_RISE_S (1 + fatigue) + d / PIN_RUSH_MPS) / PIN_T0_S, 0.4, 1): getting up costs a dash, not a 5-s bound | D |
| task | an Assault or Move order he holds | 1 / (1 + PIN_TASK_K), K 0.3 | D |
| comrades | share of the friends he sees within 50 m on the move toward the enemy | 1 / (1 + PIN_COMRADES_K s), K 0.5 | D |
| fatigue (docs/19) | `Physio::fatigue` | 1 + PIN_FATIGUE_K f, K 0.5 | D |
| fear | stress | 1 + PIN_STRESS_K stress, K 0.5 | D |

g is clamped to [PIN_G_MIN, PIN_G_MAX] = [0.3, 3]. Pinned when g S passes the coarse threshold,
released below the coarse lower one (`appraisal::pinned`, shared by both models). His choice is
recorded (`Nerve::choice`, `SelfView::pin_choice`): pinned, he stays down, or crawls to cover
within PIN_CRAWL_M (10 m; the 1944 reflex then crawls to it); not pinned under fire, he fights
from the cover he is in, bounds to cover within a rush, or goes on.

In cover (behind a parapet or in a hole) the cover factor is 1: the coarse model's behaviour,
kept because Rowland's central finding is that defenders in positions are suppressed by fire.

**Fidelity (P9).** PIN_FINE = 0 (the compiled-in value): the coarse model everywhere, so the 1944
calibration is unchanged. PIN_FINE = 1 (the napoleonic pack): the appraisal for a man near
contact (an enemy believed within PIN_FINE_R_M = 400 m and rounds near him), the threshold
elsewhere. Men in the ranks of a formed body always keep the coarse rule (CO_PIN_K): their choice
is the drill's, not theirs; out of the ranks (loose order, docs/07 §11.8) they appraise.

**Invariants the two share** (tested: `appraisal::tests`):
1. In the reference situation (in the open, no cover within a rush, fire half aimed at him, no
   task, no comrade moving, fresh, calm) g = 1: the two models give the same states at the same
   steps.
2. No fire, no pin, in either.
3. The same thresholds on the effective suppression; g bounded, so under the same fire the fine
   model pins no earlier than a coarse man with PIN_ON / PIN_G_MAX, and after the fire stops
   releases within SUPP_TAU_S |ln g| of the coarse release.
4. More fire never unpins (monotone in S at fixed situation).
5. What Pinned makes a man do (stay down, crawl; the kernel's refusals) is the same.

The coarse-against-fine test runs one man's suppression under the same fire with both models in
the reference and four other situations and checks 1-4.

**Sources.** No source gives these numbers; the shape follows the suppression literature as
known here from secondary summaries, none re-read for this change: Rowland, *The Stress of
Battle* (2006), and the DERA/DSTL field trials summarised there (suppression grows with the
closeness and volume of fire and lasts seconds after it; men with cover within reach and a
known source of fire went on fighting); the US Army (ARI) work on behaviour under fire (men
weigh moving against staying; an attack goes on where some men move and leaders are up);
Marshall (1947, D) and Stouffer (1949, C) for comrades and leaders; docs/19 for fatigue.
Every K above is grade D or T: they want a trial (the training field: a line of men under a
fixed stream of near misses with and without cover at 5-15 m) before any is trusted.

**1944 check (out of sample; nothing tuned).** The same binary (fe4f7c3 + the change), the 1944
pack as committed and with `PIN_FINE = 1`, `rb validate --only lanzerath,hedgerow --runs 8`:

| | coarse | fine |
|---|---:|---:|
| lanzerath: frontal assaults fail (0.8–1) | 1.00 ok | 1.00 ok |
| lanzerath: attacker/defender losses (≥ 4) | 8.9 ok | 13.0 ok |
| lanzerath incapacitated, German / US | 33.5 / 3.8 | 35.9 / 2.8 |
| hedgerow: attacker success | 0 % | 12.5 % (1 of 8) |
| hedgerow incapacitated, US / German | 7.5 / 4.2 | 9.0 / 4.2 |
| killed / men hit, both scenarios | 0.31 | 0.37 |

Both Lanzerath bands hold; the attackers, urged up by their orders and by men moving beside
them, stay up a little more and lose a little more, the US defenders in their holes (cover
factor 1) are unchanged in kind. Eight seeds cannot separate these shifts from noise (hedgerow's
one success is one seed). The fine model stays off for 1944 until a full 24-run validate of the
pack with it on (about 700 CPU s by docs/08 §1, more since docs/19) is run and read.

Gaps: cover to the appraisal is walls only (`Terrain::cover_near`): holes, vegetation, smoke and
dead ground are not; "aimed" is a miss distance, not the man's belief that a shooter has him in
his sights; the choice is recorded and used for the pinned crawl, while bound / return fire are
still the 1944 doctrine's own rules; no player seat exists yet to drive the fidelity policy.
