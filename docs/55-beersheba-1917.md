# 55. Beersheba, 31 October 1917: the charge of the 4th Light Horse Brigade (agent E15)

Status: WIP, 2026-12-13 (expansion run, stream E; docs/27). A held-out test of the general rules on
a new arena and a new role: about seven hundred mounted riflemen riding ~4 km of open, gently
falling desert at the trot and gallop into the setting sun, onto entrenched infantry with rifles
and machine guns, and on into the town. Built from data only (no Rust): a new pack
`data/eras/1917-palestine` standing on 1916, a scenario written by `tools/gen/1917-beersheba/gen.py`,
the bands of the claim record copied unchanged from `docs/panel/claims-next.toml` and committed
before the first full-length run (7dcedb2). Dossier: docs/43 §11 (its weak point first: the
Ottoman side was not reached, so the garrison's strength is an estimate, and the trench line is
placed to about ±1 km).

**The pack is not registered** (`data/eras/packs.toml`): run it with
`RB_WIP=1 rb run --pack data/eras/1917-palestine --scenario beersheba-charge`.

## 1. The slice

From the move-off at 16:30 (UTC+2) to 17:45: six squadrons (the 4th and 12th Light Horse
Regiments, each in three lines of a squadron) against the works south-east of the town (a forward
trench, the main trench, a redoubt with a gap beside it, a line west of it, a reserve trench) and
two machine guns on Hill 1180 on the left flank, which a battery's fire silences. The town is the
ground north of the Wadi es Saba. Not in the slice: the 11th LHR following, Tel el Saba, the
infantry battle west of the town, the Ottoman guns, the night's round-up of prisoners.

## 2. How the disputed things were placed (once, before any run)

| disputed (docs/43 §11.7) | the record | as placed | why |
|---|---|---|---|
| where the trenches were | GUL Map 15, the brigade diary's "about one mile E of the town", 12-R's road: ±1 km | the map's +y is the line of the charge (true bearing 306°); the main trench 3.8 km from the leading line, the mosque 2.4 km beyond it, the wadi 0.8 km beyond it (the dossier's distances) | nothing finer than the record's ±1 km is claimed; the distances between the works, the wadi and the mosque are the dossier's |
| the length of the charge | 2.7 km (Preston, from dead ground) to ~5 km (Gullett, 4 miles to the town less ~1 mile) | 3.8 km, the middle | no source is better than the others |
| how many charged | 500-900 riders; establishment 1,044; "only 400 or 500 ... made touch" | six squadrons of 119 (a leader, three troop officers, four sergeants, a trumpeter, 110 troopers), 714 riders, and the two regiments' colonels and adjutants | two-thirds of establishment (Murray, GUL p. 342), the regiment's three squadrons each; FALLS's squadron of the 12th sent with the MG squadron is not taken out (12-R has the 12th's C Sqn in the third line): the 12th has three lines |
| the garrison | battalions of the 2nd Regiment; 300-800 men in the works charged (D) | 16 platoons of 28 (a forward trench 1, main trench 6, redoubt 3, west trench 2, reserve trench 4) and five MG 08 crews: 463 men | two battalions "300 strong or a little more" (FALLS p. 55 n.) less detachments; the middle of the dossier's range |
| the formation | files 4 yd (Grant) or 5 yd (Gullett); lines 300 yd (12-R) to 500 yd (Grant) apart | files 4.1 m; the 4th's lines 457 m apart (Grant), the 12th's 274 m (12-R) | each regiment's own A source |
| the pace | "moved at the trot" (Grant); "almost at once ... a gallop" (Gullett) | the trot from the start, the gallop inside 3.5 km of the works (~300 m after the move-off), the charge inside 73 m (the napoleonic drill's figure: none for 1917) | the two sources together |
| the order | "attack direct on Beersheba ... take the place before it was dark" (Grant) | an assault on the trench line; the charge rides on 2.4 km past it (the drill's `through_m`) | the drill has no "ride on to the objective" (§6) |
| the Hill 1180 guns | Hill 1180 (GUL, Grant) or "point 980" [?]; silenced by the Essex (GUL) or the Notts battery (Grant) | two MG 08 in a pit ~1 km left of the 12th's flank, 1.1 km short of the works; a battery's fire on them from t = 540 s (the leading line ~3 km out, "after going nearly two miles") for 3 min | the lower end of the dossier's 1-2 km |
| the Ottoman 16:00 order to retire | FALLS p. 62 | not given: every man holds his trench | the trenches were held when the charge came (GUL pp. 397-398) |
| the clock | move-off 16:30 (Grant, 12-D, GUL) or 16:00 (4-D) | t = 0 at 16:30 | three sources against one |

**Ground** (docs/34 not used, and why). The city of Be'er Sheva covers the ground of the charge;
SRTM (2000) shows its built surface, and no period trench map was reached. So the plain is a
formula: ~320 m at the deployment falling 1 in 84 to ~275 m at the trench line (the dossier's SRTM
values at its three points), the Wadi es Saba as a cut 4 m deep and ~45 m wide 800 m behind the
main trench, three rain-cut tracks 0.7 m deep down the slope ("a long, slight slope broken
occasionally by tracks cut by heavy rains, but bare of growth or other cover", GUL p. 395, D), the
open-field micro-relief. What real elevation could add here is the wadi's course and the slope's
shape; what no elevation can give is the trenches, the redoubt and the gap, which are placed from
the record's words. **Light**: `sun` at 31.222 N 34.825 E, 31 Oct 1917, 16:30 UTC+2, north 54°
clockwise from map +y (the riders ride into the low sun: glare for the riders, the targets lit from
behind the garrison); the light log-linear from day at sunset (16:54, t = 1440 s) to 0.07 at the end
of nautical twilight (17:48), which puts ~0.3 at the end of civil twilight (17:19), as rb-senses'
lux anchors give (~3 lux; ~0.01 lux plus the low full moon). `[weather] ground = "dusty"`.

## 3. What the pack states and what it takes

`rb check-pack data/eras/1917-palestine` (7dcedb2): ok; **states 22 entries with 194 numbers,
takes 77 entries with 745 numbers** from 1916 (7 weapons, 4 grenades, 2 munitions, 17 roles, the
loads, the physique, the defaults, the 1916 British doctrine under the Australian one and the 1916
German under the Ottoman one).

What it states, and of that what another pack already holds (the finding for D4: **a pack that
stands on 1916 cannot take a horse**, because `take` names only the base chain's entries and the
1916 pack has no horse, blade, mounted body, close-order or cavalry table; docs/06 §3.13 chose not
to allow a `take` from a pack one does not stand on):

| entry | numbers | its own (sourced for 1917) | restated from another pack (same value) |
|---|---:|---:|---:|
| `horse.waler` | 18 | 4 (mass, withers, walk, gallop: D, memory) | 14 (napoleonic light horse: length, width, trot, canter, charge, VO2max, cp, recovery_k (T, fit_on the napoleonic drills, carried), cost a/b/c, blown_at, recover_at; W' 105 kJ = 1863's union_troop) |
| `blade.bayonet_hand` | 4 | 4 (D) | 0 |
| `doctrine.australia.close_order` | 25 + 9 words | 0 | 25 + 9 (the napoleonic British table, **read by nothing**: a mounted body needs a close-order doctrine only to be given the close-order controller) |
| `doctrine.australia.cavalry` | 18 + 6 words | 5 (file_m, rank_m, trot_m, gallop_m, through_m: Grant, Gullett) | 13 + 6 (the napoleonic French drill: officer_ahead_m, charge_m, rally, recharge, pursue, melee, pistol, guide, incline; its words) |
| six `formed.lhr*` + `mounted.lhr*` | 6 x 6 | 36 (strengths, spare rounds, kit; D) | 0 |
| `unit.ottoman_platoon` | ~12 | 3 (spacing, interval, spare, grenades changed) | ~9 (the 1916 German trench Zug's layout: an army is never inherited) |
| `doctrine.ottoman` | 2 | 2 (rifle opening and longest range from SCHV 1909) | 0 |

So of ~120 numbers the Light Horse needed, **~70 are restatements** of the napoleonic pack (the
horse's physiology, the drill's rally and guide, and a whole close-order table nothing reads). A
general default for the horse table (`horse.*`: cost, cp, blown/recover, recovery_k) and for the
cavalry drill's keys a mounted army need not state, and a rule that a mounted body's army needs no
`close_order` table, would bring the Light Horse to ~25 numbers of its own. Proposed for D4 (§8).

## 4. Claim record (docs/18 §7)

**Frozen before the first full-length run** (7dcedb2, 2026-12-13 ~18:30): the 18 bands of
docs/43 §11.9 with their ranges and sources unchanged, 15 as bands (`data/eras/1917-palestine/
validation.toml`), 3 as comments for want of a metric (the sight setting of a shot, the guns
taken, horses killed as a count); grades written single (the weaker of a pair: "A/B" as B) because
the band reader takes one letter, the dossier's pair kept in a comment. The scenario, the
placements of §2 and the pack of §3, built from the ground, the forces and the orders only.

**The first result** (8 seeds, `validate --pack data/eras/1917-palestine --only beersheba-charge
--runs 8`, rbq 6987, rev 7dcedb2; the 1916 base as committed at 7dcedb2, which the checkout's
data/eras/1916 equals: no uncommitted or later change, so the run is the staged one of docs/08 §0).
Seed 1 traced (`run --log`, rbq 6977). **4 of 15 bands met.**

| # | band | range | grade | model, 8 seeds | |
|---|---|---|---|---|---|
| 1 | riders in the town by 17:45 | 0.6-1.0 | A | 1.00 | ok |
| 2 | the garrison breaks or gives itself up (`defender_breaks`) | 0.6-1.0 | B (A/B) | 0.00 | MISS (measurement: see below) |
| 3 | the regiments do not break | 0-0.2 | A | 0.00 | ok |
| 4 | Light Horse killed | 26-40 | A | 61.5 | MISS high |
| 5 | Light Horse killed + wounded | 52-85 | A | 148.5 | MISS high |
| 6 | K+W per rider | 0.06-0.17 | D (A/D) | 0.28 | MISS high |
| 7 | killed / (K+W) | 0.38-0.60 | A | 0.49 | ok |
| 8 | approach hits from under 800 m | 0-0.35 | B | 0.97 | MISS |
| 9 | killed within 50 m of the works | 0.6-1.0 | B (A/B) | 0.74 | ok |
| 10 | rifle shots under 400 m with the sight at 700 m or more | 0.5-1.0 | A | — | not readable: no sight state |
| 11 | first rifle fire from the trenches, m | 800-2000 | D (D/A) | 384 | MISS |
| 12 | Ottoman killed | 70-200 | D (B/D) | 10.3 | MISS low |
| 13 | prisoners | 500-900 | B (A/B) | 280 | MISS low |
| 14 | guns taken | 6-10 | A | — | not readable: no Ottoman guns |
| 15 | horses killed | 45-110 | D (A/D) | seed 1: 163 (of 802 horse hits) | MISS high (by hand) |
| 16 | first rider at the main trench to its surrender, s | 120-900 | C (B/C) | NaN | MISS (measurement: see below) |
| 17 | move-off to the first rider in the town, s | 1200-3600 | B (A/B) | 749 | MISS low (too fast) |
| 18 | riders able beyond the works at the end | 0.3-0.7 | D (B/D) | 0.25 | MISS (just) |

What the trace of seed 1 shows, in order:
- **The ride.** The trot at 0 s, the gallop at 84 s, the charge word at the works at 586 s (16:40)
  for the leading lines, 14 minutes before sunset: at the drill's gallop (6.7 m/s, below the horse's
  critical power, so held for 3.5 km without cost) the brigade is at the trenches in ten minutes and
  in the town in 12.5 (band 17: 749 s against at least 1,200). The record's ~25 minutes from the
  move-off to the works (the attack "launched" about sunset, FALLS) is a mean of ~3 m/s.
- **The lines break up at once.** 387 of the squadrons' words are "masked by noise" in the first two
  minutes: one shouted word does not carry along a squadron 490 m wide, a trooper moves his frame
  only on the word he hears (rb-doctrine `cavalry::Rider::on_word`), so those who heard the gallop
  leave those who did not, and the six lines become clumps by t = 200 s (viewer, §7).
- **The fire.** The garrison's first rifle shot at 462 s at 386 m: the rifle opens at the doctrine's
  400 m (SCHV's individual-fire limit, §3), and inside 350-400 m the shot keeps the Gewehr 98's
  battle zero (400 m), whose path stays within ~0.35 m of the line of sight to 400 m: the fire hits.
  329 hits on riders, 300 of them under 300 m; 802 hits on horses, 96 % under 800 m and 44 % under
  100 m; 163 horses killed. Band 8's 0.97 is this. **The sight rule as it is gives the opposite of
  the record**, as the dossier predicted (docs/43 §11.8): the last 800 m are where the riders are hit.
- **At the works.** The horses do not refuse at the trenches: the men in them are not an upright
  front in the open, so the horses go on and ride them down (144 "ridden down in the ranks"); a
  trench 3 m deep and 1.2 m wide is no obstacle to a horse (no jump, no fall). Garrison men with
  riders on and past them give themselves up from 579 s (252 in seed 1); few are killed (8: the
  troopers carry rifles and bayonets but fire 38 rounds in all and seldom strike).
- **After.** The squadrons charge through 2.4 km (`through_m`) to the town, rally and charge again
  at what they see; the colonel of the 12th, riding behind, inclines onto the Hill 1180 pit and
  shoots its crew from the saddle at 5-38 m. The Hill 1180 guns never fire on the 12th: their
  MG 08s open at the 1916 doctrine's 400 m (a night raid's value) and the regiment passes ~1 km off.

**Two bands measured the wrong thing** (found in the first result, fixed after it, not re-run:
the corrected readings are the next run's):
- #2: `defender_breaks` reads the close-order line log (`linefight::break_at`); an open-order
  garrison giving itself up never enters it (0.00 with 280 of 463 taken, 0.61 of the garrison on
  the mean). The band's quantity is `side_broke` (side defender, share 0.5), docs/38 §13's general
  form. Seed 1 by hand: 252 taken + routed of 463 at the end, so broken.
- #16: the condition counted the fallen as well as the able men in the trench strip, so "no
  defender left" never came; `state = "able"` added.

**Counterfactual pairs** (staged at 7dcedb2; rbq 7019-7022; few seeds, so a difference under
~10 % is noise):

| pair | seeds | town | LH killed | LH K+W | killed/(K+W) | approach hits < 800 m | first rifle shot | prisoners | town entry s |
|---|---|---|---|---|---|---|---|---|---|
| base (dusk, the guns on Hill 1180) | 8 | 1.00 | 61.5 | 148.5 | 0.49 | 0.97 | 384 | 280 | 749 |
| by full day (12:30) | 4 | 1.00 | 60.3 | 150.5 | 0.47 | 0.97 | 384 | 281 | 740 |
| without the battery's fire on Hill 1180 | 2 | 1.00 | 70.5 | 173.0 | 0.48 | 0.98 | 383 | 255 | 749 |
| one regiment's frontage (the 4th and the works before it) | 2 | 1.00 | 37.0 | 84.0 | 0.48 | 0.96 | 385 | 124 | 856 |
| the same at the walk (a move order) | 2 | 1.00 | 55.0 | 86.5 | 0.70 | 0.94 | 392 | 116 | 2,763 |

- **Dusk changes nothing**, because in the model the charge is over before the sun sets (the
  riders reach the works at 16:40). The record's charge met the trenches at about sunset and the
  town in the dusk; the model's horses are too fast for the light to enter at all.
- **The guns on Hill 1180 change nothing measurable** (2 seeds, within noise): the guns they
  silence never open fire at their record range (the 1916 MG 08 opening range, 400 m).
- **Speed does not save men in the model**: at the walk the regiment loses as many (K+W 86.5
  against 84.0, more killed), taking 46 minutes to the town. The record's own explanation (the
  pace beat the defenders' sights) needs a sight that lags the target; with a sight re-judged at
  every shot, a fast target is only a target crossing the 400 m of effective fire sooner.
- **The dismounted alternative at 800 m** (the brigade's manual way) cannot be run: no mounted
  rifleman dismounts (§6).

**What changed after the first result**: the two measurement corrections above (bands #2, #16,
range, source and grade unchanged). No rule, no pack number and no scenario line was moved.

### 4.1 Claims table (docs/18 §4)

| claim | evidence | result |
|---|---|---|
| The general rules carry a mounted charge of 700 riders over 4 km onto trenches into the town | bands 1, 3 | yes: 1.00 and 0.00 |
| The killed-to-wounded signature of a fight at the works (killed ≈ wounded, killed at the trenches) | bands 7, 9 | yes: 0.49, 0.74 |
| Losses of the right size | bands 4-6, 15 | no: twice the record (61 killed, 148 K+W, 163 horses) |
| The approach inside 800 m nearly free of hits | band 8 | no: 0.97 of approach hits are inside 800 m; the cause is the sight rule (§6.1) |
| The garrison breaks and is taken | bands 2, 12, 13 | partly: 0.61 of the garrison taken on the mean, but 10 killed and 280 prisoners against 70-200 and 500-900 (the garrison is 463: the band's prisoners exceed this model's whole garrison, a strength chosen from the dossier's 300-800 before the run) |
| The time of the charge | bands 16, 17 | no: twice the record's speed |

## 5. The sights: the mechanism the record needs, written precisely (finding for I6 / the effects owner)

What the record says: "it was afterwards found that the sights of their rifles were never lowered
below 800 metres. The enemy Artillery was also unable to estimate the pace, and the shells all went
over the heads of the advancing troops" (GRANT-2 p. 2, A); "As they came within half-a-mile of the
earthworks ... the casualties among the horsemen almost entirely ceased, despite an increase in the
firing" (GUL p. 397, B).

What docs/42 §29 holds for it: the German leader sets the sight for collective fire beyond 400 m and
the men keep it until ordered (SCHV §§147-150, A); "Innerhalb 700 m ist gegen Reiterziele
Visierwechsel nicht mehr erforderlich" (§152, A), safe only from a sight of 700 m or less; from 800 m
the Gew 98 S path passes over a rider aimed at mid-height from ~140 to ~720 m (table T1, c). Proposed
keys: `sight_reset_p` (ordered 0.8; surprise or a fast closer 0.1, D), `sight_reset_delay_s` 10,
`sight_self_reset_p` 0.05 per 30 s, `fast_closer_mps` 4, `no_reset_doctrine_m` (GER 700, GB 640),
`individual_fire_max_m` (GER 400), `battle_sight_m` (Gew 98 400), per-cartridge path tables.

What the model does: every shot draws a fresh range estimate and sets the sight from it
(rb-effects `ballistics.rs`, the block at "Range estimate -> sight setting / holdover", ~l. 1149-1157:
`r_est = range * exp(N(0, sd_re))`; `keep_battle_sight = r_est <= max(BATTLE_SIGHT_MAX 350 m,
battle_zero + margin)`; `sight_el = zt.el(r_est)` or `zt.el(zero)`). Nothing persists between shots;
a fast closer is always shot at with the sight for where it is now; inside 400 m the Gew 98 falls back
to its 400 m zero, which hits a rider.

Where a sight setting would live (no Rust edited here): a `sight_m` on the shooter's weapon state
(rb-core, beside the rounds loaded, `kit.weapon`), set by an order in the fire controller (rb-doctrine
`individual.rs`, where the doctrine's `open_range_m` decides to open fire, ~l. 2404, and the squad
leader's fire order), read in `ballistics.rs` in place of `r_est` whenever it is set, and re-set
only on an order carried out with `sight_reset_p` after `sight_reset_delay_s`, or by the man with
`sight_self_reset_p`. The setting also on the shot's mark (rb-sim `stats::record`), so band #10 can
be read. With it, the opening range of collective fire (the leader's, beyond `individual_fire_max_m`)
is a second key of the doctrine, and band #11 (first fire at 800 m or more) tests it. Not imitated
here with another number (a battle zero of 800 m would be a fit to band #8 and #10).

## 6. What the format and the rules could not say (one line each: what, where, whose)

1. **A sight setting that persists** (§5): rb-effects / rb-doctrine (I6 and the effects owner).
2. **A collective-fire opening range** beyond the man's own: the doctrine has one opening range per
   weapon class (`open_range_m`), so the Ottoman rifle opens at SCHV's individual-fire 400 m (I6).
3. **The 1916 doctrine's ranges are a night raid's** (rifle 100 m, MG 08 400/1000 m): a day defence
   inheriting them (this pack's MG 08, the 1914 pack's whole German doctrine) opens far too late; the
   1916 pack's owner / I6.
4. **A squadron's word does not reach its line**: one shouted voice over 490 m; troopers move only
   on a word heard, so the line breaks into clumps at the first change of pace. The trumpet call and
   "conform to the leader" by sight are missing (rb-doctrine `cavalry`, N3/docs/22).
5. **The gallop costs nothing**: below critical power at 6.7 m/s, held for 3.5 km; the horses'
   state that day (unwatered 30 h after a night march) is no state; the brigade arrives in half the
   record's time (docs/22, rb-core `mount`).
6. **A trench is no obstacle to a horse**: no jump, no fall, no refusal at a trench; the horse rides
   down the men in it (K5/X2: the trench profile as an obstacle to a mount; docs/22).
7. **Mounted riflemen do not dismount**: no horse-holders, no led horses, no rider becoming a
   rifleman in the trench; the bayonet in the hand is a short blade from the saddle (rb-doctrine
   `cavalry`; N3).
8. **A charge riding on to an objective**: the drill has `through_m` past the enemy and then the rally;
   the order "through the works to the town" is put into `through_m` (2.4 km), a doctrine number
   that is the scenario's geometry (rb-doctrine `cavalry`, the scenario reader: an assault order
   with a `then` point for mounted bodies).
9. **A single-rank line**: the drill dresses two deep; a drill file of 8.2 m holds two of the record's
   files (rb-doctrine `cavalry::Drill::places`).
10. **Dust from horses**: rb-sim raises dust behind vehicles only (`kernel/weather.rs::raise_dust`);
    a galloping body on dusty ground raises none ("swallowed up in their own dust", GUL): O2.
11. **Horses killed as a count, horse hits as marks**: the record has no horse mark; the metric is a
    share of the attacker's men (T / record.rs).
12. **Ottoman field guns, limbering to escape and taken**; shrapnel overshooting a fast target (P2,
    the artillery owner).
13. **An order to retire in force at the start** (the 16:00 Ottoman order) as a defender state (I5).
14. **A horse jumping, a horse's wind when unwatered, a rider whose horse falls in a trench**: no
    sheet (docs/43 §11.8 needs 2, 4, 5).

## 7. The viewer

The pack draws its own looks (`look.toml`: the era, khaki Light Horse with a brimmed hat standing
for the slouch hat, Ottoman khaki-drab with a cloth cap). Seed 1 exported (`replay --out`, rbq 6992,
172 MB, deleted after) and looked at with `tools/shot.sh` at t = 200 s and 590 s: the squadrons have
lost their lines by 200 s (clumps, the words not heard: §6 item 4) and reach the trenches as a mass
at 9:50 (16:39 by the clock). **Not plausible as the record's six tidy lines at 4 yd: the scenario
stays `status = "wip"`.** `look_for` in the scenario says what to watch.

## 8. Cost, and what the next builder of this era inherits

**Cost.** 1,185 men; 60 s of the ride 26 s of a job (12x real time); a full run ends at ~1,410 s
(the town at ~810 s plus the 600 s run-on) in 6.2 min wall on one cpu (3.8x real time during the
fight, peak 417 MB). The 8-seed validation 8.1 min on 8 cpus. Used here: ~120 CPU-minutes in all
(trace, 8 seeds, the pairs, the replay), over the 90 asked; no further run made. A regiment's
frontage (619 men) runs at about half the cost.

**What the next builder inherits.** The Waler, the bayonet in the hand, a Light Horse squadron as a
formed + mounted body (copy a `[formed.lhr*]` table), the Light Horse doctrine (the 1916 British
open-order keys under the mounted drill), the Ottoman platoon and doctrine with day rifle ranges from
SCHV, the looks, the generator's pattern (squadrons as separate forces for lines hundreds of metres
apart; garrisons placed along trenches with `place_on_trench`). Whoever builds mounted men on a pack
without horses restates ~70 numbers (§3): **proposed for D4**: general defaults (docs/06 §3.11) for
the horse table's physiology keys (`cost_*`, `cp_fraction`, `blown_at`, `recover_at`, `recovery_k`)
and the cavalry drill's rally, guide and incline keys; and a reader rule that an army fielding only
mounted bodies needs no `close_order` table (rb-doctrine `controller` picks the close-order
controller from it; the mounted man never reads it).

## 9. What remains, in order

1. Re-run the 8 seeds with bands #2 and #16 as corrected (~50 CPU-min; staged at the commit).
2. The sight state of §5 (I6 / effects owner), then this encounter is the held-out test of it,
   with bands #8, #10, #11 held out (a rule written from docs/42 §29's other cases, not from here).
3. The squadron's words (§6 item 4): until a line keeps its dressing at the gallop, the viewer
   shows clumps, and the arrival is ragged.
4. The trench as an obstacle to a horse, and dismounting (§6 items 6-7): what the trench fight's
   bands (#12, #13, #16) need.
5. The horse's long gallop (§6 item 5): band #17.
6. Ottoman guns (band #14); horse counts as a metric (band #15).

## 10. How to run it

```
S=$(tools/stage-pack data/eras/1917-palestine --rev REV)
RB_WIP=1 tools/rbq run --rev REV -- validate --pack "$S" --only beersheba-charge --runs 8
python3 -I tools/gen/1917-beersheba/gen.py --variant daylight|noguns|regiment|walk+regiment --out FILE
```
