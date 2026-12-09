# 17. Wounds: lethality per man hit

Status: December 2026. What decides whether a man hit dies before he could reach an aid
station, what was measured when `rb validate` missed both lethality bands, what was changed and
tuned on what. The wound model is `crates/effects/src/body.rs` (AIS tables, bleeding,
physiology, first aid) with its parameters in `crates/effects/src/params.rs`; where a bullet or
fragment strikes is `crates/effects/src/ballistics.rs`.

## 1. The metric and the sources

`killed_per_man_hit_bullet` and `_fragment` (`crates/harness/src/validate/lethality.rs`, counts
from `rb_sim::stats::RunSummary`) count every man with at least one wound once, by agent (bullet
wounds only, fragment wounds only), and call him killed if he is dead at the end of the run.

That is the sources' definition, so the metric was not changed:

- Beebe & DeBakey 1952 (T65-T70) give KIA per 100 men hit; a man hit by several bullets is one
  man hit (their MG lethality is high "because of its capacity for multiple hits"). KIA is
  dead before reaching an aid station, including men seen alive (p. 9, AR 40-1025).
- The runs have no evacuation: a man still alive at the end is not counted, a man who dies on
  the field during the run is. With runs of 15-30 min that is close to "before the aid
  station" (WWII litter carries to the battalion aid station took tens of minutes to hours).
  Deaths after 15 min were 5-8 % of the single-bullet dead in the measurements below.

Bands (1944 `validation.toml`, docs/03 §4 row 13a): bullet wounds only 0.20-0.35 (B&D T67 23,
T68 rifle + MG 31.7 %, ORO-T-160 ~0.30; grade C); fragment wounds only 0.03-0.30 (B&D grenades
5, US grenades 5 of 19; grade C). Targets used besides the bands: regional fatality *derived*
from Reister 1973 T38 + T45 (all agents: head 0.46, neck 0.48, thorax 0.45, abdomen 0.42, leg
0.05, arm 0.03; grade C derived), Reister T45 KIA by region (head, face and neck ~0.49 of the
KIA with a known region), B&D T68 by agent (rifle 26 %, MG 42 %, artillery 15 %, mortar 9 %,
grenade 5 %).

## 2. What was measured (6456f52 / 3d160ee, 2026-12-09)

`rb validate --runs 24`: bullet 0.49 (2712 of 5499 men), fragment 0.40 (845 of 2121), both
MISS; earlier commits gave 0.38-0.43 and 0.30-0.36 (docs/10 §calibration, docs/03 §5).

Each hit and each death was logged (an env-gated `eprintln` in `RegionalBody::apply_hit` and
`physiology`, removed again; 8 runs per scenario of the 1944 roster). Findings:

1. **The roster changed under the metric.** Kommerscheidt and Singling (vehicle battles, added
   with docs/13-14) give about half of all bullet casualties, and in them German and US tank
   MGs fire 15-25-round bursts from a mount with 0.6 mrad dispersion: the man a burst is laid
   on takes on average 3.7 bullets. Men first hit by a tank MG were 18 % of all bullet
   casualties and died at 0.80 (Singling bullet 0.75, Kommerscheidt 0.57). The infantry-only
   battles were where they had been: bullet 0.39 (Lanzerath 0.47, bocage 0.38, hedgerow 0.23).
2. **Multiple hits per man.** 42 % of bullet casualties took two or more bullets (dead 0.59-
   0.65); of the follow-up hits, about half struck men already down: the rest of the same burst
   (MG, BAR, SMG, tank MG), and later rounds, mostly aimed at others, into men lying in the
   open. A man hit once died at 0.35-0.37.
3. **One bullet was too lethal on the head and neck,** and torso wounds killed with time: per
   single hit head 0.53, neck 0.62, thorax 0.46 (Lanzerath, where the wounded lie for half an
   hour: thorax 0.67, AIS 4 0.54). Head and neck made 0.68 of the single-bullet dead (Reister
   ~0.49). A torso AIS 4 wound bleeds 2-6 ml/s, a dressing stops at most 0.2 of it, and the
   bleeding went on at that rate until 55 % of the blood was gone: every such man died in
   8-25 min if the run lasted that long.
4. **One fragment was too lethal.** A man struck by a single fragment died at 0.15 (0.06 even
   under 150 J); grenade-only casualties 0.34, shell-fragment casualties (tank HE) 0.50; men with
   4-9 fragments of one burst 0.61, 10 or more 0.91.
5. Hit location is not the cause: the first bullet to strike a man fell on the head in 0.23 of
   men (Reister derived ~0.20, Bougainville rifle bullets 0.29); single-hit men show 0.35-0.37
   on the head only because a man killed by a head shot is not hit again.
6. Not causes: KIA vs DOW (metric matches), men hit while dead (skipped, not counted).

## 3. What was changed

| Change | Where | Grade |
|---|---|---|
| A man struck by a round of a burst drops: rounds that come `FALL_S` = 0.7 s or more after the one that struck him meet him lying (lying box, lying regions). Rounds of a burst come at 60/cyclic rate (single shots at `min_interval_s`). Before, every round of a burst met him standing. | `ballistics.rs` (`Burst`, `Scratch::fallen`, `build_cands`, `fire`, `fire_mount`); `params.rs` `FALL_S` | D (fall of the centre of mass ~0.4 s plus the knees giving) |
| Bleeding follows the pressure: full rate up to `LOSS_MOBILITY_ONSET` (0.15, compensated, ATLS I-II), then falling linearly to `BLEED_FLOW_AT_DEATH` = 0.35 of it at `LOSS_DEATH` (0.55). | `body.rs` (`perfusion`, `physiology`); `params.rs` | shape C (flow follows arterial pressure; ATLS classes), number D |
| Bullet AIS rows, head 6: 0.40 -> 0.36, 5: 0.12 -> 0.11; neck 5-6: 0.25/0.25 -> 0.20/0.20 (weight to AIS 2-4). | `body.rs` `AIS_BULLET` | D, tuned (T) on Reister T38 + T45 regional fatality (C derived) |
| Fragment AIS rows: weight to AIS 1-2, mostly from AIS 4-6 (thorax AIS >= 4: 0.20 -> 0.10; head AIS >= 5: 0.20 -> 0.10). | `body.rs` `AIS_FRAG` | D, tuned (T) on B&D T67-T68 (C) |

The burst fall changed little in the end: the tank MGs of Kommerscheidt fire at 1200 rounds/min
(the mount uses the MG 42 entry), so a 15-round burst has gone by before the man is down. It is
kept because it is the right geometry for the slower guns (M1919A4 450, BAR, rifles fired in
strings).

Tuning was done on the 1944 roster with the logged hits replayed through an offline copy of the
body model (sweeps of the four changes), then checked in the simulator. Nothing was tuned on
Maida or the 1916 raid (held out, §5).

## 4. Results

`rb validate --runs 24`, before (6456f52) and after:

RESULTS_TABLE

Per region, one bullet, 8 runs per scenario (before -> after): head 0.53 -> 0.50, neck 0.62 ->
0.47, thorax 0.46 -> 0.49 (Lanzerath 0.67 -> 0.72, n = 29), abdomen 0.30 -> 0.39, AIS 4 0.33 ->
0.22. Fragments, one burst (before -> after): grenade-only casualties 0.34 -> 0.20 (one
fragment 0.19 -> 0.08), shell-fragment casualties 0.50 -> 0.36.

## 5. Held out

Maida (napoleonic, musket balls) and the 1916 raid were not looked at while tuning.

HELDOUT

## 6. Open

- **Tank MG bursts** (Kommerscheidt, Singling) still put 3-4 bullets into the man they are laid
  on and are what keeps the bullet band out of reach: men first hit by a tank MG are a quarter
  of the bullet casualties and die at ~0.67, the rest at ~0.36. The burst length (15 / 25
  rounds, `crates/doctrine/src/tank.rs`), the mount dispersion (0.6 mrad, `platforms.toml`, as
  for an MG 42 on its bipod), the burst walk (1 mrad, `kernel/platform.rs`) and the MG 42 rate
  for the MG 34 mounts are vehicle and doctrine data, not wound data; a Sherman bow gunner had
  no sight and laid by tracer. Not changed here.
- **Wounded men stay in the fire.** Men lightly wounded stay up and are hit again (`laterUp`
  ~14 % of bullet casualties, dead ~0.5), men down in the open are hit again by fire meant for
  others. Walking wounded going back, and buddies dragging men into cover, are doctrine.
- No source found for the share of WWII bullet casualties with more than one bullet wound.
