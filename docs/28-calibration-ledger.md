# 28. The calibration ledger

Started 2026-12-11 (wave 1 of the expansion run, docs/27 §4). One row per parameter, rule or
scenario knob that is **not plain equipment data** and that differs between packs, sides or
scenarios, or was fitted. The count of *queued* and *suspect* rows is the run's measure of
overfit (docs/27 §1): it should fall wave by wave. The baseline the coordinator diffs against
is at the end (§9), made with `tools/panel` (docs/08 §11).

States:
- **general**: one value and the rule on everywhere it applies (it may still have been fitted on
  one case; the column "built/fitted on" says so).
- **sourced**: a difference between packs or sides that a source states (a manual, a drill book,
  an account of the army's practice, an equipment fact).
- **queued**: built on one battle and on in one pack only, to be tried everywhere it is true
  (docs/27 §1.4).
- **suspect**: differs between packs or sides with no source of its own, or was fitted to the
  very bands it is judged by.

Audited at `6ec2661` (doctrine tables resolved through their `parent` chain and compared key by
key; pack `[params]`; scenario files; platform `gunnery`; the T-graded tunables of rb-senses).
Not audited: the `classical` pack (E1, not committed at the audit; E1 appends its rows), the
Rust-built scenarios of the 1944 pack (hedgerow, bocage, meeting, counterattack, relay, relay2,
approach, march), weapon and platform tables beyond gunnery (equipment data). (R1, 2026-12-11:
all of those scenarios but four mixed-field drills are now data files, their knobs in S13-S16;
no code is keyed on a scenario's name.)

## 1. Counts and the ten most likely overfits

| State | Rows |
|---|---:|
| general | 80 |
| sourced | 133 |
| queued | 54 |
| suspect | 41 |
| **total** | **308** |

(A row counts under the first state in its last column; G7, G8 and T1 are partly another state.
Queued and suspect together: 95 of 308.)

The ten rows most likely to be overfit (ID links to the row below; brought up to date by G5 on
2026-12-13 from that day's evidence: docs/57, docs/06 §3.14, docs/38 §15.2):

| # | Row | Why it is suspect | What would settle it |
|---|---|---|---|
| 1 | N4/N5 `CO_DOWN_SHOCK`, `CO_PIN_K`, with N1 `ROUT_ON` 0.9 (napoleonic, 1863) | tuned to the Maida bands under the flat friend-hearing law (every fall within 20 m perceived); with `HEAR_MOVE` on (509f682) Maida falls from 8 of 8 to 5 of 8 (melee 0 -> 0.25, British K+W 0.105 -> 0.18, ratio 6.5 -> 3.8; docs/57 §2): the fit did not survive a general change of perception | a formed body perceives the falls of its adjacent files and ranks by touch and sight whatever the noise (a perception rule, not a number); then Maida, Quatre Bras, the square drill and Little Round Top on the panel with these constants as they are |
| 2 | G3 `range_err_sd` 0.15 (Sho't Kal) | moved from the general 0.11 against the Valley's own range band (docs/24 §5); the source says "fitted" | the same range error on a second tank battle in open ground, or a ranging-accuracy source for eye estimates at 1.5-2.5 km |
| 3 | T1/W11 Israel `ap_min_p` 0.65 | fitted 0.3->0.5->0.65->0.55->0.6->0.55->0.65 on the Valley (`fit_on`, D4); carried by `parent` into the 1982 and 1991 doctrines, whose held-out battles (Darwin Hill, 73 Easting 0 of 5) read it | one opening rule (judged first-round chance) for every army from gunnery manuals; the panel on the 1944 tank battles |
| 4 | G8 1944 `us.tank.ap_range_m` 1,400 m | `fit_on = ["?"]`, in fact singling-lite ("the ridge tank never fired", docs/14 §7; T4 docs/38 §15.2); taken through `parent` by the German, 1940 Finnish and Soviet and 1944-british doctrines: one fit sets the opening range of every tank in five packs | the US and German manuals' opening ranges (docs/13 §2.4 gives 600-1,000 m); the 1944 tank battles and Bénouville's junction with it |
| 5 | T6 Israel `shelled_armour_m` 800 | fitted 1000->600->800 against the Valley bands (docs/24 §6); its bands now `fitted` (T4) | the panel with the rule on in Singling and Kommerscheidt; any account of when crews went back up |
| 6 | N3 `FALLBACK_ON/OFF` 0.9/0.75 (1863) | tuned on Little Round Top's fitting seeds; T4 (docs/38 §15.2) moved every Little Round Top band to `fitted` because of it: 1863 has no held-out band left | a second 1863 action, held out; or a general mechanism (men in cover under long fire at 40-100 m) that makes 1944 and 1863 agree on one threshold |
| 7 | C1/W12 Confederate `ordinary_m_s` 0.6 (T) | the pace measured in the model so the frame does not run ahead of the men up the slope; `fit_on` Little Round Top, carried to the 1879 Zulu doctrine (W12) | the frame's pace following the ground as men's walking does; then the drill-book 1.07 m/s |
| 8 | M2 the classical ridges' 240 s clock (`after_s`, `limit_s`) | a scenario knob that fitted the old contact rule: with `BODY_UNDERFOOT` and `CO_CONTACT_HOLD` on (bb17af4) both ridges end on the clock in 4 of 4 with nobody broken (docs/57 §3) | the cap at 900 s (the break comes at 391-567 s); docs/29 §9.5's "a minute and a half to two minutes" replaced by what the sources say ("long and stubborn", no figure) |
| 9 | N8 `STRESS_ENEMY_CLOSE_RATE` 0.005 | general constant set for Brécourt's German nerve (docs/23 §2); Brécourt meets 0 of 5 at 9d36863 | the panel: the other close-assault battles with the value halved and doubled |
| 10 | S7 Valley disengagement end rule (540 s, 30 Syrian KO) | the end condition shares its threshold with the loss band it is judged by (docs/24 baseline table) | an end rule from the attacker's own nerve (losses seen, momentum), as other battles end |

Left the list since the last update: I1-I5 (the 1944 infantry numbers: one value for both armies,
general, I2's panel); N4/N5 and N1 are merged into #1 with the new evidence.

## 2. How to append a row

- One row per key (or per group of keys that move together). Give: ID (next free in the
  section), `file:key`, value per pack/side (`1944 us=300 · german=200`), grade, source as the
  data file gives it (short), **what it was built or fitted on** (scenario and seeds; "unknown" if
  the files and docs do not say), where it is on and off, and the state.
- A new rule that arrives off in other packs (docs/27 §1.4) is **queued** from the start; say
  what evidence would turn it on everywhere.
- A number moved to meet a band of the battle it is judged by is **suspect** even with a grade
  and a source: say which band and the sequence of values tried.
- When a generalisation pass changes a row's state, keep the row, change the state and add the
  panel diff that justified it (file under `docs/panel/`) in the last column.
- After adding rows run `python3 -I tools/ledger --write`: it recounts §1 from the rows (never by
  hand). This file is shared and append-only: if it holds other agents' uncommitted rows when you
  commit yours, commit them too (a row is never half-done work), and say so in the message.
- Raw material: `python3` over `data/eras/*/doctrine/*.toml` resolved through `parent` (the
  script used for this audit is described in §8); `rb check-pack` proves the pack still loads.

## 3. Nerve and morale

| ID | Where | Value per pack / side | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| N1 | `pack.toml [params] ROUT_ON` | 1944 0.95 (compiled) · napoleonic 0.9 · 1863 0.9 | T | "tuned to the Maida bands (docs/07 §7 N1) as BROKEN_ON before docs/10"; 1863: "the napoleonic pack's value, kept unchanged" | maida-1806 bands | override in napoleonic, 1863 | suspect |
| N2 | `[params] PIN_FINE` (fidelity switch, docs/10 §6) | 1944 0 · napoleonic 1 · 1863 1 | T | "fidelity switch on for this pack (docs/10 §6)" | napoleonic loose order (Hougoumont); docs/10 §6 | on in napoleonic, 1863 | queued |
| N3 | `1863/pack.toml [params] FALLBACK_ON / FALLBACK_OFF` | 1944 0.8 / 0.68 · 1863 0.9 / 0.75 | T | "docs/25 §6, tuned on little-round-top-1863 (fitting seeds)" | little-round-top-1863 seeds 1-4 (r8) | 1863 only | suspect |
| N4 | `rb-senses params CO_DOWN_SHOCK` 0.03 | one value | T | "tuned to the Maida bands (break at 10-35 m after 2-4 volleys)" | maida-1806 bands | close-order packs read it | suspect |
| N5 | `CO_PIN_K` 3.0 | one value | T | "tuned so a column falters under volleys at 30-80 m rather than at the first volley" | maida-1806 | close order | suspect |
| N6 | `CAV_FEAR_RATE` 0.02 | one value | T | "tuned: a steady line facing a squadron at the gallop is shaken after ~30 s, as the 44th at Quatre Bras…" | quatre-bras-1815 (44th, 69th) | horse present | suspect |
| N7 | `CO_FLIGHT_RATE` 0.15 | one value | T | "tuned: half the men around fleeing breaks a steady man in ~10 s" | a qualitative target, no battle | close order | general |
| N8 | `STRESS_ENEMY_CLOSE_RATE` 0.005 | one value | T | "close-combat fear; Brécourt German nerve (docs/23 §2)" | brecourt | everywhere | suspect |
| N9 | `STRESS_RELIEF_RATE` 0.002 | one value | T | "docs/10 §3; tuned on lanzerath, bocage, meeting" | three 1944 battles | everywhere | general |
| N10 | `STRESS_ASSAULTED_RATE` 0.015, `STRESS_SEVERITY_RATE`, `SEV_W_DOWN` | one value | T | "calibrated to the qualitative target in the doc comment"; "gives ~ the former STRESS_FRIEND_DOWN impulse" | 1944 calibration (docs/04, docs/10) | everywhere | general |
| N11 | the other ~90 T-graded nerve, evidence and ambiguity weights in `crates/senses/src/params.rs` (`PIN_ON/OFF`, `SHAKEN_*`, `W_*`, `AMB_*`, `TAU_*`, `SEV_W_*`, `RALLY_*`) | one value each | T | "estimate", "docs/04 §3.2", "hysteresis" | the 1944 calibration (docs/04); unknown battle by battle | everywhere | general |
| N12 | `close_order.cover_losses` | napoleonic british=french=0.1 (T) · 1863 union 0.01 · confederate 0.05 (D) | T / D | napoleonic: "estimate, tried on hougoumont-1815-wall only (docs/07 §11.8)"; 1863: estimates, union "the first man seen to fall within 40 m" | hougoumont-1815-wall; 1863 values on little-round-top | close-order packs | suspect |
| N13 | `close_order.waver_frac` | british 0.4 · french 0.25 · 1863 0.3 | D | british "estimate"; french "as the British table, estimate" (yet 0.25, not 0.4); 1863 "as the napoleonic pack" (0.3, neither) | unknown | close order | suspect |
| N14 | `regiment.*` (`charge_ammo` 0.5, `give_up` 0.45, `halt_m` 80, `stall_losses` 0.06, `push_halt_m` 35, `renew_s` 240, `call_rounds` 20, `report_s` 30, `form_s` 6, `charge_m` 90, `waver_frac` 0.3) | 1863 union (both sides through `parent`) only | D | Chamberlain, Oates 1905, Desjardin 1995, "memory"; estimates | little-round-top-1863 runs r2-r10 (docs/25 §6) | 1863 only (napoleonic: no `regiment` table) | queued |
| N15 | `close_order.surrender_m` | napoleonic 4 · 1863 5 · classical 3 | D | estimates; 1863 "the 20th Maine took ~100 prisoners" | unknown / little-round-top | close order | suspect |
| N16 | `close_order.pursue_m` | napoleonic 40 · 1863 150 · classical 30 | D | 1863 "the 20th Maine's charge swept down the spur… a few hundred yards"; classical Thucydides 5.73.4; napoleonic estimate | 1863: the battle's own event | close order | queued |
| N17 | `cavalry.toml recovery_k` 15 (heavy and light horse) | napoleonic only | T | "a horse blown by a charge needs minutes to recover…; slowed this many times" | the cavalry drills (docs/22) | napoleonic | queued |
| N18 | quality presets `Quality::TRAINED/GREEN/VETERAN` (crates/sim/src/scenario.rs) | one table | — | no grade in code | 1944 calibration | every scenario without a `quality` block | general |
| N19 | `[params] CONTACT_FEAR` (rb-senses `integrate::contact_threat`, docs/29 §9.1): the fear of an enemy close as T = E/(1+F) (enemies within 30 m against the friends up beside him, each (1-d/30)²), felt whatever the order; the assault-evidence term weighed by the same balance over the enemies seen coming on at him | classical, napoleonic 1 (1863 through base) · every other pack 0 (off: N8, Defend only, and the assault term unweighed) | T | "switch on: the fear of an enemy close weighed against the friends beside him, felt by both sides" | built on the principle (docs/29 §9.1, written before it was built); the assault weighting on ridge-open seed 1 ablation (docs/29 §9.5); checked against N8's cases in prose only | on in napoleonic after the panel: 21/22 against 19/22, none lost; Little Round Top 3/6 and 4/6 against 2/6 and 1/6 (docs/29 §9.7) | queued |
| N20 | `CONTACT_T_MAX` 3 | one value | D | "a man alone with three enemies at his throat is as afraid as he gets from numbers; estimate" | nothing (a cap) | with CONTACT_FEAR | queued |
| N21 | `close_order.culminate.halt_share` 0.25, `recoil_share` 0.5, `hang_m` 3 (rb-doctrine `close_order::culminate`, docs/41 §1.2) | napoleonic (base doctrine; british, french, nassau, 1863 union and confederate inherit) · classical hoplite (held out) | D | halt 0.2-0.33 (Muir 1998, Griffith 1981, Hess 2008); recoil 0.33-0.67 (du Picq, Griffith 1989); hang 2-5 m; memory | nothing (written before the runs) | absent table = off; on in napoleonic, 1863, classical | queued |
| N22 | `close_order.culminate.recoil_m` 100, `rally_s` 300, `retire_m` 150 | as N21 | D | recoil 50-150 m (Hughes 1974, Hess 2008); rally 120-600 s (Oates OR I/27/2 p. 393, Oates 1905, Barnes); retire estimate | nothing | as N21 | queued |
| N23 | `close_order.culminate.spent` 0.26 (only after a recoil) | as N21 | B | 0.06-0.48: Clark ORO-T-289 via HERO 1988 p. C-2 (attacking battalions 7-48 %, mean 26 %; 2-4 days 6 %); docs/42 §6. Clark and HERO reject a fixed threshold: losses one input only | nothing | as N21 | queued |
| N24 | `close_order.culminate.max_pushes` 3 | as N21 | D | 1-5: Barnes four, Oates five assaults; Peninsula columns seldom came again (memory) | nothing | as N21 | queued |
| N25 | `close_order.culminate.flank_m` 180, `flank_n` 3 | as N21 | C / D | flank_m 100-300: Oates OR I/27/2 p. 393, "not 200 yards distant" (docs/42 §6.2); flank_n 1-10 estimate | nothing | as N21 | queued |
| N26 | `[params] WOUND_WILL` (rb-effects `body::pain_handling`, `body::leave_p`; rb-sim kernel `wound_will`, docs/41 §4): pain cuts handling (head/neck 0.9/0.7/0.5, torso 0.9/0.8/0.6, leg 0.95/0.85/0.7 for AIS 1/2/3); a walking man goes back with 0.5/0.8/0.95 | one table | D | Beebe and DeBakey 1952, Wound Ballistics 1962 (incapacitation by region, not fire); Mitchell and Smith 1931 ("remained at duty" a small column); K&S 1965 (A) would set the arm and leg cells (docs/42 §5) | nothing (measured on raid-1916, lanzerath, bocage, hedgerow, counterattack, 2 runs: toward the raid and Lanzerath bands, none entered; bocage attack 0/2 -> 2/2; docs/41 §4.1) | switch, off in every pack | queued |
| N27 | `[params] BODY_UNDERFOOT`, `UNDERFOOT_R_M` 0.5 m, `UNDERFOOT_PACE_K` 0.5, `UNDERFOOT_TRIP_RATE` 0.05/s (rb-sim `kernel/bodyspace.rs`, docs/41 §10): a man down or lying is ground underfoot; a step over n of them at 0.5^n, a trip at 0.05 n/s | switch 0 compiled · classical 1 (1415 inherits) · napoleonic 0 | C / D | disc: a man lying ~1.7 x 0.45 m (anthropometry, memory); pace: obstacle-crossing gait studies (memory) and estimate; trip: estimate; scale: Agincourt chronicles (Gesta ch. 13, Waurin; docs/43 §2.7, disputed) | ridge-open/-outcrop 4 seeds each, agincourt-centre 2, maida-1806 4 (docs/41 §11; nothing tuned) | classical | on in classical (measured: heaps where a fight lasts; small elsewhere); napoleonic measured, left off (Maida British K+W 0.18 -> 0.24, 4 seeds) |
| N28 | `[params] CROWD_PRESS`, `CROWD_PUSH_N` 6 men, `CROWD_FALL_RATE` 0.1/s (rb-sim `kernel/bodyspace.rs` push chain, `musket::strike` room, docs/41 §11): the weight of the rear ranks that close up passes forward; under 6 men's weight no arm is lifted; held in front under it, knocked down at 0.1/s | switch 0 everywhere | C / D | Fruin 1993: 4,500 N from six or seven people pushing; Still 2000: above ~6/m2 people pushed off their feet (both memory); fall rate estimate | as N27: the push is exactly zero in every measured battle (CROWD_PUSH_N 0.5 changes nothing) | off | queued: waits on the drive that makes a rear close up (docs/41 §13 (1)) |
| N29 | `[params] CO_CONTACT_HOLD`, `CO_HOLD_M` 2.5 m, `CO_HOLD_BEHIND_M` 1.5 m (rb-senses `close_nerve::held_in_contact`, `integrate::update_nerve`, docs/41 §12): a man of the ranks with an enemy at his face and a friend in the rank behind does not break | switch 0 compiled · classical 1 (1415 inherits) · napoleonic 0 | B (rule) / D (distances) | du Picq 1880; Thucydides 5.72-73 and Krentz 1985 (the rear and the wings go first); Goldsworthy 1996 | as N27 | classical | on in classical (the first breakers move to the 2nd-3rd rank, du Picq); napoleonic measured, off (Maida: sustained melee in 2 of 2 seeds); refinement: held only when already fighting (docs/41 §12) |
| N30 | `[params] CAV_SQUARE_ORDER`, `CAV_ORDER_R_M` 2 m, `CAV_ORDER_N` 4 (rb-senses `close_nerve::face_closed`, `integrate::cavalry_fear`, docs/41 §13): in square, a man whose face is closed round him has no fear of horse; an opened face, exposure 1 | switch 0 compiled · napoleonic 0 (1863 inherits) | B / D | Gronow, Mercer (men in square felt safe); Siborne (no square broken by the French horse at Waterloo); Oman V pp. 477-481 (Garcia Hernandez: opened by a falling horse) | drill-cavalry-square 4 seeds with and without; quatre-bras-1815 2 seeds (docs/41 §11) | off | queued: the drill's square stands in 3 of 4 runs (4 of 4 rout at HEAD), but Quatre Bras loses two bands (a colour, prisoners: the 42nd forming); refinement: an open face at CAV_SQUARE_K, not 1 (docs/41 §12) |
| N31 | `[params] CONTACT_SCREEN` (rb-senses `close_nerve::screened`, `integrate::contact_threat`, docs/41 §12.1): the fear of an enemy close (CONTACT_FEAR's E and the rushed evidence) counts only the enemies not screened by a nearer enemy (within BODY_W_M/2 of the line to him) | switch 0 everywhere | D | a man behind the enemy's front cannot come at him until the man in front has gone (du Picq: the men fight the men before them; estimate of the geometry) | ridge, Agincourt (docs/41 §11) | off | queued: against du Picq's mass; with N29 no side breaks on the ridge in 600 s (docs/41 §12) |

## 4. Fire and gunnery

| ID | Where | Value per pack / side | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| G1 | `platforms.toml gunnery.range_err_sd` etc. (1944 tanks and guns) | 0.11, bracket_keep 0.5, lead_err 0.3, lay 3.0→0.5 mrad, moving x4 | T | "sights without rangefinder (commander's estimate…)" | the 1944 tank drills and battles | 1944 | general |
| G2 | `gunnery.moving_mult` | 1944 4 · Sho't Kal 4 · T-55, T-62 3 | D | "two-plane stabiliser STP-2… fire on the move at short range, poorly in practice (Zaloga; qualitative C): moving factor 3" | equipment fact | 1973 | sourced |
| G3 | `gunnery.range_err_sd` Sho't Kal | 0.15 (T-55, T-62, BMP-1 0.11; 1944 0.11) | D | "fitted (D, docs/24 §5: the 1944 0.11 put every kill at 2-2.4 km against 50-900 m in the sources)" | valley-of-tears range band | 1973 Centurion | suspect |
| G4 | `gunnery.skill_ref_months` 8, `skill_exp` 1.0 (range error scaled by the crew's training months) | 1973 every vehicle · 1944 absent (exp 0: off) | D | in the 1973 gunnery records; docs/24 §6 | valley-of-tears (§6: Syrian 4-month crews) | 1973 only | queued |
| G5 | mount `elev_deg` (gun depression and elevation limits) | 1973 every mount · 1944 none | equipment | Sho't [-10, 20], T-55 [-5, 17], T-62 [-6, 16], BMP-1 [-4, 33] | valley-of-tears real ground (docs/24 §7) | 1973 only (no limit where absent) | queued (data: 1944 mounts need theirs) |
| G6 | `weapons.toml dispersion_mrad` musket, rifle | napoleonic | T | "fitted with the standing hold to Scharnhorst 1813 pp. 81-82, 95"; rifle "fitted to Scharnhorst's rifle panel hits" | Scharnhorst's range trials (not a battle) | napoleonic (1863 has its own) | sourced |
| G7 | doctrine fire tables `open_range_m`, `max_range_m`, `fire_interval_s`, `burst` per weapon class | 1944 us · german (rifle opening 300 / 200 m; rifle interval 2-4 / 3-5 s) · 1916 (night opening 100 m; Lewis 4-8, MG 08 8-15 rounds) · 1973 = 1944 US copy | D | "opening ranges by weapon under fire at will, estimate"; 1916 "[Dawkins] within 30 yards" at night | unknown (the 1944 calibration) | per army | suspect (1944 us/german); sourced (1916 night) |
| G8 | `tank.ap_range_m` | 1944 1400 · Israel 3000 · Syria 2500 | T / C / D | 1944 "US and German doctrine opened at 600-1000 m against tanks (docs/13 §2.4); fitted"; Israel "Tal trained… long-range fire" (C); Syria FM 100-2-1 (D) | 1944: the 1944 tank battles; 1973: sources | all | suspect (1944: fitted above its own source); sourced (1973) |
| G9 | `tank.mg_range_m` 600, `he_range_m` 1200, `ap_hopeless_m` 500, `ambush_m` 400 | 1944 = 1973 (copied) | T / D | "docs/13 §4"; 1973 "1944 US figure carried over, not checked for 1973" | 1944 tank battles | all | general |
| G10 | `anti_tank.*` (9 keys: `at_fire_m` 90, `at_stalk_attack_m` 300, `close_assault_m` 60, …) and `coop.*` (7 keys) | 1944 = 1973 (copied) | T / D | H.Dv. 469/3, FM 7-10 "grade C practice"; 1973 "carried over" | 1944 (Singling, Kommerscheidt, La Fière) | all with infantry and tanks | general |
| G11 | `rb-senses SUN_GLARE_EYE` 0.7, `SUN_GLARE_BUTTONED` 0.5, `SUN_GLARE_DEG` 10, `SUN_FRONT_LIT` 0.15 | one value | D | CIE 146, FM 21-75, Stiles-Holladay | general physics; read where a scenario places the sun | only valley-of-tears places a sun | general |
| G12 | `BURST_SHELL_DB` 178, `BURST_NOTICE_DB` 136 (`Percept::Burst`) | one value | D | "between the pack's grenades and its mortar bombs and shells"; FM 6-40 | valley-of-tears (§7) | everywhere; read by `shelled_dead_ground` (1973) | general |
| G13 | `LAMBDA0`, `SIZE50_MRAD`, `SIGNATURE_*`, `MOTION_*` (detection) | one value | T | "tuned to the three calibration cases (tests::calib_*)"; "tuned to 10-30 s spotting" | the senses calibration tests | everywhere | general |
| G14 | rb-sim `platform::exposed`: a vehicle hull down is judged (`first_round_ph`) and laid on (`fire_mount`) by what shows of it over the ground or a wall; the hull middle in view: unchanged (full silhouette, 1.2 m aim) | one rule, no number | C practice ("aim at the centre of the visible mass", FM 17-12) | FM 17-12 | built on valley-of-tears (docs/24 §8, A1); 1944: La Fière, drill-atgun-column, drill-tank-gunnery identical over 4 seeds, Singling and Kommerscheidt in docs/24 §8 | everywhere (no key) | general (panel to confirm) |
| G15 | 1944 tank guns' mount `elev_deg` (A2) | M4 75/76 [-10, 25] · Pz IV H [-8, 20] · Panther A/G [-8, 18] · StuG III G [-6, 20] (coax the gun's) | B (as recalled, C until checked page by page) | Hunnicutt, Sherman (1978); Jentz and Doyle, Panzer Tracts 4-3, 8; Jentz, Germany's Panther Tank (1995); Chamberlain and Doyle (1978) | equipment fact; measured on the panel (docs/24 §9 table): no refusal "beyond the gun's elevation" in Kommerscheidt seeds 1-3 | 1944 tanks (towed guns, R35, H39 still none) | sourced (closes G5's 1944 gap for tanks) |
| G16 | rb-sim `platform_senses::AREA_SHOWN` / `shown_root`: a vehicle hull down is detected as a smaller target, r0 x sqrt(area shown / full face) (Johnson 1958; ACQUIRE) | one rule, no number; const off | B law, D the shown shares (`exposed`'s cases) | Johnson's criteria; ACQUIRE (NVESD) | measured (docs/24 §9 (d)): Valley of Tears Israeli KO 12.25 -> 8.75 (seeds 1-4), 15.0 -> 13.25 (101-104); Singling 8 seeds Germans gave up 5.50 -> 4.25 (band 5-40 out), US men 17.75 -> 14.12 | off everywhere | queued (helps one battle, moves a Singling band out at 8 seeds: 16 seeds of Singling and Kommerscheidt to settle) ; A3 (docs/40 §9), 16 seeds on top of the cover rule: Valley 8 seeds Israeli lost 14.12 -> 11.88, exchange 2.05 -> 2.40, holds 0.88 -> 1.00; Singling 16 seeds no band out (gave up 8.62 -> 7.62: the 8-seed 4.62 was the first half, the second 10.62), kommerscheidt-real US tanks 1.12 -> 0.88; recommended on everywhere (not flipped) |
| G17 | rb-effects `cover` (`[params] COVER_PEN`): a round through a wall, hedge stem or tree trunk by Young's law D = 1.8e-5 S N K(m) (m/A)^0.7 (V - 30.5), K = 0.46 m^0.15 for every material and mass; speed after the passage on Young's line; 1-sd turn 0.03 f + 0.30 f^4 rad (f the share of depth used); HE and HEAT burst at the face; a long rod rigid in earth and timber, eroding in masonry (L sqrt(rho_p/rho_t)) (docs/40) | 1944 (and 1943-pacific by base), 1916, 1973, classical, 1863: 1 · napoleonic, 1991: 0 | B law; D the turn | Young 1997 SAND97-2426 App. A; FM 5-15 (1944) Table XXIII; Mahan 1862; Petry via Ben-Dor et al. 2013; FM 5-103 (1985) p. 4-13; Tate 1967 | no battle: media from FM 5-15 Table XXIII, checked on Mahan and the 1892 Pionier-Taschenbuch; measured: panel 1944/1916/1973 at 223d1aa 28 -> 29 of 38, no band out; hougoumont-1815-wall 2 runs defenders' losses 16.5 -> 30.0 with no band moving (why it stays off in napoleonic); LRT-1863 4 runs one band in (docs/40 §7) | on where listed; off in napoleonic (8 paired Hougoumont-wall runs to settle) and 1991 (unmeasured, wip) | queued (on in five packs; napoleonic and 1991 to measure) |
| G18 | rb-effects `cover::medium` S (perforation penetrability): earth 6.5, timber 4.3, brick 2.7, stone 1.9 | one value | B | FM 5-15 (1944) Table XXIII, median over its single-round columns (spread by column: loam 4.5-6.6, wood 3.4-5.2, brick 2.2-3.3, stone masonry 1.7-3.2, plain concrete 1.6-2.6); Young's concrete S 0.9 x Petry's perforation 2 = 1.8 | FM 5-15 Table XXIII (a source, not a battle) | with G17 | sourced |
| G19 | rb-effects `cover::Penetrator::of`: N 1.03 bullet, 0.65 ball, 0.78 AP shot, 0.81 rod; APCR core 0.25 of the mass and 0.42 of the calibre; a rod (kind apcr, muzzle >= 1,300 m/s) 15,000 kg/m^3, L/d 10; a bullet with no calibre a lead cylinder of L/d 2.5 | one value | B N formula (Young); D shapes, shares, rod | Young 1997 (N); Hunnicutt, Jentz (cores, as recalled) | sources | with G17 | sourced (D: round data `rod_diam_mm` etc. would replace) |
| G20 | rb-effects armour reads the striking speed: penetration x (v / v_clean)^1.43 (De Marre) for a kinetic round slowed by cover (`ballistics::round_speed_at`, docs/40 §5) | not built (scratch only: armour.rs is not A3's) | B (De Marre) | De Marre (as docs/13) | Singling 8 seeds: of 44 US 75 mm strikes 7 came through a wall, none perforated with it (vs perforating at the table's range without it) | off (not in code) | queued (request to the armour.rs owner) |
| G21 | rb-effects `missile` (`[params] SPENT_BY_ENERGY`): a projectile is spent when E / frontal area < `SKIN_ENERGY_DENSITY` 0.1 J/mm^2 (rifle bullet 32 m/s, musket ball 39 m/s, war arrow 17 m/s); a vehicle's or AT round keeps a third of its muzzle velocity (docs/49 §1) | 1415: 1 · every other pack: 0 (the 90 m/s floor, `SPENT_SPEED`, D, no source) | B (as recalled: verify the page) | Sellier & Kneubuehl; Kneubuehl et al., Wound Ballistics (skin threshold as energy density) | no battle: a wound-ballistic threshold; measured: see docs/49 §7 (fingerprints with it on) | on in 1415 only | queued (docs/49 §7 says what moves in the firearm and musket packs) |
| G22 | rb-core `Drag::Form` (`drag = "form"`, `drag_cd`): constant Cd on the frontal area of `calibre_mm` for missiles below Mach 0.3 | 1415 bow Cd 1.1 on 12 mm | B | MAG p. 74 (Cd 1.1, fitted by Magier to 250 m at 43 deg) | checked against MAG Table 1 at 25-200 m (energy within 3 %, descent within 1 deg; missile_tests); not against a battle | weapons with `drag = "form"` (1415 bow) | sourced |
| G23 | rb-effects `missile::ArcTable` / `aim = "elevation"`: launch angle for the range judged (the existing range-estimation error, no new number), the arc's time of flight and descent, greatest range in free air | one rule, no number | B law (point mass); D the archer's range error (a rifleman's: no practice record reached) | docs/42 §11 (MAG Table 1) | missile_tests (lands at its range within 2 %; butts: error along the line larger than across) | weapons with `aim = "elevation"` (1415 bow) | general |
| G24 | rb-sim kernel "friend in line of fire" for a weapon aimed by elevation: blocked only where the arc passes less than 0.15 m + 30 mrad x distance over a comrade's top (lying or upright; friend marks beyond 40 m at 1.75 m) | one rule (margins as the lying-body and cone margins, D) | D | the kernel's own margins | docs/49 §6 drills (every rank shoots) | weapons with `aim = "elevation"` | general |
| G25 | rb-effects `body::through_cover_at` / `missile::glance_p`: a missile from a weapon aimed by elevation meets a `rigid` item on the trunk and limbs with E cos(descent) and glances off with chance 0 below 35 deg, 1 beyond 50 deg, linear between (`GLANCE_ONSET_DEG`, `GLANCE_FULL_DEG`); the head takes no descent | one rule | C (cut-offs) / D (linear) | docs/42 §11.1 rule (35-50 deg), MAG pp. 81-82 (52.6 deg ricochet, model B), Stretton as cited (40 deg, C) | missile_tests (2 mm never through at 200 m; the sheet's key result) | items with `rigid = true` (1415 plate) | sourced |
| G26 | rb-sim kernel `protection`: `[protection.<item>] armies = [...]` (who wears it; absent: every man), `mass_kg` (onto the wearer's load; absent: nothing), `rigid` | one rule; identity for every pack that states none of the three (classical) | — | docs/49 §5 | no battle | 1415 (the men-at-arms' harness on england and france only) | general |

## 5. Tank doctrine (`[doctrine.<id>.tank]`, rb-doctrine `tank`)

All the 1973 additions below are on in 1973 only (1944 states them "off", grade T) and were built
on valley-of-tears (docs/24 §5-7). The 1944 off-values were checked identical on Singling,
Kommerscheidt and Omaha seed 1 (commit 6aceb86), not measured with the rules on.

| ID | Key | 1944 us/german · Israel · Syria | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| T1 | `ap_min_p` (open fire only at a judged first-round chance) | 0 · 0.65 · 0.55 | T · D · D | Israel: "fitted to the kill-range and exchange bands (docs/24 §5-6)"; Syria: placed at the T-62's direct-fire range | valley-of-tears bands | 1973 | suspect (Israel); queued (the rule) |
| T2 | `call_armour` (armour seen called on the net) | 1 · 1 · 0 | C · C · D | Syria: "Soviet-pattern radio discipline: line tanks listen… (FM 100-2-1, read secondhand; Pollack)" | valley-of-tears (docs/24 §6) | Syria off | sourced |
| T3 | `face_armour_rad` (pivot the hull front to the threat) | 0 · 0.6 · 0.6 | T · D · D | 1944: "turning the front to the threat was taught, FM 17-12, 1943, but is not yet calibrated here" | valley-of-tears | 1973 | queued (1944's own source says it was taught) |
| T4 | `shelled_back_m` (off the position under shelling) | 0 · 450 · 0 | T · D · D | Israel: "on 9 Oct. the barrage drove the 77th Battalion's tanks back off the ramps… 300-500 yd (Rabinovich)" | the account of the battle being fitted | Israel | queued |
| T5 | `shelled_dead_ground` (back only to ground the front cannot see) | 0 · 1 · 1 | T · D · D | "the crews had sited and rehearsed their ramps" (Kahalani) | valley-of-tears real ground (§7) | 1973 | queued |
| T6 | `shelled_armour_m` (go back up when armour is this close) | 1000 · 800 · 800 | T · D · D | "back up under fire only when Syrian tanks are believed within 800 m" | fitted 1000→600→800 on the Valley bands (docs/24 §6 table) | 1973 | suspect |
| T7 | `shelled_quiet_s` | 60 · 90 · 90 | T · D · D | "estimate" | moved in the §5 fit ("the shelled-off quiet time") | 1973 | suspect |
| T8 | `unseen_advance_mps` (armour last seen advancing reckoned still coming) | 0 · 6 · 6 | T · D · D | "some 20 km/h… Soviet attack rates 200-300 m/min (FM 100-2-1)" | valley-of-tears (§7) | 1973 | queued |
| T9 | `line_of_fire_m` (no shot with a friend in the line) | 0 · 6 · 6 | T · D · D | "half a hull's width and a few metres' margin (FM 17-12, 1943)"; 1944: "turning it on is a recalibration of the tank battles" | valley-of-tears (§7) | 1973 | queued |
| T10 | `position_first_m` (onto the firing position before a long duel) | 0 · 600 · 600 | T · D · D | "IDF armour practice on the Golan ramps, Kahalani" | valley-of-tears (§7) | 1973 | queued |
| T11 | `assault_bound_s` / `assault_halt_s` (fire from short halts) | 0 / 12 · 0 / 12 · 10 / 12 | T · D · D | Syria: FM 100-2-1 (read secondhand; practice C) | doctrine source | Syria | sourced |
| T12 | `overwatch_s` (bounding overwatch) | 15 · 15 · 0 | D | Syria: "no bounding overwatch in the Soviet-pattern assault (FM 100-2-1)" | doctrine source | Syria | sourced |
| T13 | the other 1973 tank keys (`back_off_*`, `futile_*`, `flank_*`, `hatch_*`, `line_lead_m`, `bound_m`, …) | 1944 = 1973 | T · D | "1944 US figure carried over, not checked for 1973" | 1944 | all | general |
| T9b | `line_of_fire_m` in 1944 (A1, 2026-12-11) | 6 · 6 · 6 | D | as T9 | tried on 1944: validate --only singling,kommerscheidt,la-fiere --runs 4 at 16eabf1: every band's state unchanged (Singling US mediums lost 3.50 -> 3.75, German AFVs 1.5 -> 1.5, US men 13.75 -> 13.25; Kommerscheidt 2.0 / 2.75 unchanged; La Fière identical); xab 4 seeds: drill-atgun-column, -assault, drill-tank-gunnery identical, drill-tank-range 3 of 4 identical (no |z| > 1) | 1944 and 1973 | general (on everywhere; panel to confirm) |
| T3b | `face_armour_rad` 0.6 tried on 1944 (A1) | 0 · 0.6 · 0.6 | D | as T3 | validate singling,kommerscheidt,la-fiere --runs 4: Singling US mediums lost 3.50 -> 4.50 (band 1-4: MISS), German AFVs 1.5 -> 1.0, vehicles to infantry AT 0.30 -> 0.14; Kommerscheidt German tanks 2.0 -> 1.5 | 1973 only (not flipped: moves a band) | queued |
| T9c | `line_of_fire_m` fixed (A2): friends counted only if seen within 10 s (`LINE_OF_FIRE_SEEN_S`); a masked target passed over for the next clear one, none clear: no halt | 6 · 6 · 6 | D | FM 17-12 (a gunner shifts target with a friend in his sight picture) | Singling 8 seeds (docs/24 §9 (a)): Germans gave up 3.50 -> 5.88, US mediums lost 4.25 -> 3.88, both back in band; panel docs/24 §9 table | 1944 and 1973 | general |
| T9d | `line_of_fire_m` also covers comrades on foot and every mount (MGs, HE at infantry, area fire, anti-tank guns): `man_in_line`, the infantry's own margins (1 m + 8 % of range to 3 m; 1 m + 25 % to 5 m about the target; marks beyond 40 m 1.5 m + 1 %) | as T9 | D | as rb-doctrine `individual` `friend_in_line` | E3's flers-d1-1916 seed 4 (a Mark I's Hotchkiss guns hit the British infantry beside it 95 times, docs/33 §5); panel P3 (docs/24 §9 table): 0 band status changes in 1944 and 1973, Singling US men incapacitated 17.25 -> 13.75 | where `line_of_fire_m` > 0 (1944, 1973; 1916 has no tank table: E3's pack needs one to use it) | general |
| T14 | `shift_rounds`, `shift_m`, `shift_back_m`, `shift_close_m` (fire and shift) | 0 (1944) · 3, 50, 100, 500 · Syria inherits | D (C practice) | FM 5-103 (1985) p. 4-13; FM 17-30 (1942); Kahalani | built on valley-of-tears seed 1 (5 shifts, 1 without a covered way); 1944 tried, docs/24 §9 table | 1973 | queued (1944: see docs/24 §9) ; A3 (docs/40 §9), 1944 at 3 rounds on top of the cover rule, 16 seeds: Kommerscheidt and La Fière identical (no shift happens), Singling US mediums 3.94 -> 3.56, gave up 8.62 -> 8.56, infantry AT 0.18 -> 0.16 (A2's 0.34 not reproduced), kommerscheidt-real German / US tanks 1.31 / 1.12 -> 1.62 / 1.38; recommended on in 1944 (sourced practice, effect within noise; not flipped) |
| T15 | `deploy_m`, `column_interval_m` (column until the deployment distance, then line) | 0 · 0 · 1000, 35 | C practice, D figures | FM 100-2-1 (1984) ch. 5, read secondhand | valley-of-tears (the Syrian columns of §8); the other packs state no distance | Syria | sourced (an army's doctrine); 1944 queued until FM 17-33's figure is found |

## 6. Infantry doctrine (open order, the 1944-pattern controllers)

| ID | Key | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| I1 | `react_range_m` | 1944 us 300 · german 400 · 1916 british 200 · german 300 · 1973 300 | D | "a squad reacts to a visible enemy within the riflemen's opening range; estimate"; german "what its MG can reach; estimate" | unknown | all | general for 1944 (german inherits the US value since I2's change; panel 1944 3aa813d vs with it, docs/31 §3 row 10, §6.8: no band out for the worse); 1916/1973 values still differ, untried |
| I2 | `support_standoff_m` | 1944 us 250 · german 400 · 1916 150 · 1973 250 | D | "estimate"; 1916 "Lewis gun of a covering party firing from no man's land" | unknown | all | general for 1944 (german inherits the US value since I2's change; panel 1944 3aa813d vs with it, docs/31 §3 row 10, §6.8: no band out for the worse); 1916/1973 values still differ, untried |
| I3 | `squad_frontage_m` | 1944 us 70 · german 60 · 1916 50 · 1973 70 | D | "estimate" | unknown | all | general for 1944 (german inherits the US value since I2's change; panel 1944 3aa813d vs with it, docs/31 §3 row 10, §6.8: no band out for the worse); 1916/1973 values still differ, untried |
| I4 | `base_displace_m` | 1944 us 100 · german 80 · 1916 100 | D | "estimate" | unknown | all | general for 1944 (german inherits the US value since I2's change; panel 1944 3aa813d vs with it, docs/31 §3 row 10, §6.8: no band out for the worse); 1916/1973 values still differ, untried |
| I5 | `company.flank_gain` | 1944 us 0.7 · german 0.5 · 1973 0.7 | D | US: "FM 7-10 and FM 100-5 (1944) put envelopment before frontal attack… estimate"; german "estimate" | hedgerow-company, lanzerath (company plans) | 1944, 1973 | general for 1944 (german inherits the US value since I2's change; panel 1944 3aa813d vs with it, docs/31 §3 row 10, §6.8: no band out for the worse); 1916/1973 values still differ, untried |
| I6 | `open_range_m.rifle` / `fire_interval_s.rifle` | us 300 m, 2-4 s · german 200 m, 3-5 s | D | "estimate" | the 1944 calibration | 1944 | suspect (see G7) |
| I7 | `scouts_lead`, `scout_team` | us true · german false · 1916 false · 1973 israel true, syria false | — | FM 7-10 (1942/44) squad Able-Baker-Charlie (docs/06 §3.5) | organisation | all | sourced |
| I8 | `gunner_slot`, `signals.whistle` | per army | — | the armies' signal plans and squad drill (docs/06) | — | all | sourced |
| I9 | the close-order packs' copies of the open-order keys (`support_standoff_m`, `react_range_m`, `interval_kept`, `signal_latency_s`, the weapon tables, …) | napoleonic, 1863, classical state 0 / "not used by the close-order controllers" | D | "not used" | — | n/a | general (but see §8: these lines exist only because the loader requires every key) |
| I10 | `signal_latency_s` | open order 3-8 / 1-3 / 0.5-2 s · close order 0.6-1.6 / 0.3-1.0 / 0.2-0.7 s | D | estimates | unknown | by drill | suspect |
| I11 | `CLEAR_THROWERS_IN_FILE` 2, `THROWER_WAIT_S` 6 s (rb-doctrine individual.rs, the clearing drill's throwers in file behind the lead pair) | all packs (code constants) | C (the drill) / D (the wait) | [SS-Bombers] (1916) paras. 4, 8: two throwers behind the two bayonet men; SS 143 (1917); FM 21-100 (1941) | built on raid-1916 seeds 1-8 (docs/31 §3 rows 1, 3); no value fitted: the wait is the pair's own throw interval | on everywhere the clearing drill runs | general (rule; measured on the 1944 and 1916 panel, docs/31 §3) |
| I12 | covering fire of the manoeuvre element in fire and movement (`area_target`: only the base team and scouts fire at the objective with no enemy in sight) | all open-order packs | C | FM 7-10 (1942, 1944): one part fires while the other moves | tried and dropped (docs/31 §3 row 2): broke raid-1916's withdrawal (0.62 → 0.12) and raised Omaha's losses (9.25 → 10.9) | off (as before) | queued: needs a covered fire position for the covering half first (docs/31 §4) ; I2 retry (2026-12-11, docs/31 §6.5, §3 row 8): fire only lying where he went down, no coming up on a knee: Omaha incapacitated 9.25 -> 12.25, success 0.75 -> 0.25 on the panel: dropped again; needs a covered fire position, not only a line of fire |
| I13 | `LIP_NEAR_M` 3 m, `LIP_THROW_IN_M` 6 m, `LIP_STRETCH_M` 15 m, `LIP_WAIT_S` 8 s (rb-doctrine individual.rs `bomb_before_entry`: the bay bombed from the lip before it is entered, in on the burst) | all packs (code constants) | C (the drill) / D (the numbers) | [SS-Bombers] (1916), SS 143 (1917): bays bombed before they are entered; FM 21-100 (1941), FM 7-10 (1944); Winters 2006 at Brécourt; a bay ~10 m, FM 5-15 (1944) | built on Brécourt seed 2 and raid-1916 seeds 1-4 (docs/31 §6.3); no value fitted | on everywhere a final assault enters a cut | general (panel 1944+1916, docs/31 §3 row 7: 0 band status changes; Brécourt German incapacitated 6.75 -> 9.75) |
| I14 | `engineer::MIN_STEP_M` 1.5 m and `reachable_place` (a bound the mines halt goes to the nearest place to its end reachable straight; a man left less than a pace does not rise) | all packs | C (rule) / D (1.5 m) | FM 7-10 (1944), FM 21-100 (1941): rushes from cover to cover by a way that can be taken | built on omaha-dog-white seed 1 (docs/31 §6.1) | on everywhere | general (panel, docs/31 §3 row 7; drill-mine-lane bands kept, its success share 1.0 -> 0.5 on 4 runs) |
| I15 | `displace_base`: only squads `base_displace_m` past the base count; failing a place that sees the objective, one with a line of fire through grass or smoke (no new number) | all open-order packs | C | FM 7-10 (1942, 1944): the support displaces to keep the objective under fire; H.Dv. 130/2a | built on omaha-dog-white seed 1 (docs/31 §6.2) | on everywhere | general (panel, docs/31 §3 row 7) |
| I16 | `LEADER_LOST_S` 60 s (individual.rs `follow`: withdrawing with the leader not seen for 60 s, or down or hit, back to the order's place alone) | all packs | C (rule) / D (60 s) | the raid's briefing ("goes back by his watch"); FM 7-10 (1944) on the withdrawal | built on raid-1916 seeds 1-4 (docs/31 §6.4) | on everywhere | general (panel, docs/31 §3 row 7) |
| I17 | `FRIEND_VEHICLE_AGE_S` 30 s, `VEHICLE_HALF_M` 2.5 m (individual.rs `friend_vehicle_in_line`: no shot through a friendly vehicle believed in the line) | all packs | C (rule) / D (numbers) | FM 17-36 (1944), FM 7-10 (1944): infantry fire past, not into, its armour | asked for by E3 (flers-d1-1916: 5-12 rifle bullets a run into the Mark I) | on everywhere | general (no key; singling, kommerscheidt, la-fiere, flers-d1-1916 8 runs each: no band changed state, docs/31 §3 row 9) |
| I18 | `engineer::MIN_STEP_M` 1.5 m applies only to a move the mines cut short (a halt, `reachable_place`, the wire halt), not to a step onto a lane's mouth or round a corner (rb-doctrine engineer.rs `filter`) | all packs | C (rule) / D (1.5 m) | FM 5-31 (1943): the squad goes through the lane its engineers mark | drill-mine-lane seeds 1-4 (docs/31 §7.1): the leader 1.2-1.7 m from the lane's mouth never took the step after 914f6be | on everywhere | general (defect fix; drill-mine-lane success 0.5 -> 1.0, 4 runs; panel docs/31 §7.6) |
| I19 | `rb_core::engineering::CORNER_M` 2 m: `mine_route` also goes round a believed mined strip by its near corner alone (2 m clear both ways), then straight on | all packs, men and vehicles | C (rule) / D (2 m) | FM 7-10 (1944), FM 21-100 (1941): a way that can be taken; I2's request (docs/31 §6.1) | the Omaha fold geometry (seed 1; unit test) | on everywhere | general (panel docs/31 §7.6) |
| I20 | keeping touch: `TOUCH_S` 6 s, `TOUCH_WAIT_S` 60 s, `TOUCH_CLOSE_M` 2 m, the regained interval x 0.8 (rb-doctrine individual.rs `touch_station`, `rear_lost`; squad.rs Move) | all packs (code constants) | C (rule) / D (numbers) | FM 21-75 (1944) night movement; FM 31-20, FM 72-20 (1944) jungle trails: touch man to man, the file closes up as the light falls, halt when touch is lost | jungle-patrol-day/-dusk/-night seeds 1-2 (docs/32 §4.2, docs/31 §7.4); no value fitted | on everywhere (reads nothing while the unit leader is perceived; the rear halt only on a march in file or column without fire) | general (patrol one group in every light; panel docs/31 §7.6). Makes J4's night interval 2 m redundant (it now comes from perception): J4 can go when E6 reruns |
| I21 | `squad::LEAD_GAP_M` 36 m: in fire and movement the leader does not rush while the middle of his riflemen is more than this behind him | all open-order packs | C (rule) / D (36 m: two rushes of BOUND_M) | FM 7-10 (1944), FM 21-100 (1941): rushes under the leader's control from fire position to fire position; H.Dv. 130/2a | lanzerath-real seed 1 (docs/31 §7.3): the Gruppenführer 40-80 m ahead of his men, shot alone | on everywhere | general (panel docs/31 §7.6) |
| I22 | company commander judges the attack from the first attacking platoon's report that its assault goes in (`Report::InPosition` on release, platoon.rs), else after `first_look_s` + 2 `stall_s` (no new number) | every pack with a company plan | C | H.Dv. 300, FM 7-10 (1944): the attack is launched from the line of departure | lanzerath-real seed 1 (docs/31 §7.3): the company pulled back at 295 s, 55 s after the first assault went in | on everywhere | general (panel docs/31 §7.6) |
| I23 | rifle `open_range_m` [attacking, defending]: tried US [300, 457] and German [300, 457] (from [300, 300] and [200, 200]); **set 2026-12-11 (I4, docs/31 §8.4)**; was not set (old values kept) (data/eras/1944/doctrine us.toml, german.toml) | 1944 | B (the sourced values) / D (the kept ones) | FM 7-10 (1942) para 76a: defence opens "within effective rifle range (500 yards)"; H.Dv. 130/2a para 282: fire opens on the Gruppenfuehrer's order, examples at Visier 400-450 (B2, docs/42 §10); no source for the German 200 m | validate seeds 1-4 at 01123f7, without -> with (docs/31 §7.9): lanzerath frontal assaults fail 1.00 -> 0.75 (band 0.8-1, LOST: one attack took the position), ratio 3.3 -> 4.6; omaha-dog-white platoon incapacitated 13.75 -> 5.0 (band 0-6, gained), half at bluff 766 -> 1049 s; hedgerow, bocage, la-fiere, kommerscheidt no band moved | old values on | sourced (set after the checked rule, 847f256: validate 8 seeds, no band lost: lanzerath frontal fail 1.00 -> 0.88 ok, omaha-dog-white incapacitated 9.25 -> 5.12 gained; docs/31 §8.4) |
| I24 | the checked section: `squad::CHECK_GAIN_M` 6 m, `squad::CHECK_CYCLES` 2 (a cycle = two bounds); failed cycle = under fire and a man hit, or < 6 m gained with half the squad pinned | all packs | C (rule) / D (numbers) | FM 7-10 (1944) rifle squad in the attack; H.Dv. 130/2a; HERO 1988, Clark 1954 via docs/42 §6 | lanzerath, lanzerath-real seed 1 (docs/31 §8.1) | on | general (panel 1944+1916+1973+1943-pacific, 4 runs, 1df0920 -> 847f256: 0 band status changes, 29/44 both; docs/31 §8.6) |
| I25 | platoon answer to a checked squad: `platoon::ANSWER_FIRE_S` 60 s (base of fire on, then Advance), `platoon::CHECKED_MEMORY_S` 300 s (all assault squads checked within it: Unable to the company) | all packs | C / D | FM 7-10 (1944); H.Dv. 130/2a | lanzerath seeds (docs/31 §8.1) | on | general (panel 1944+1916+1973+1943-pacific, 4 runs, 1df0920 -> 847f256: 0 band status changes, 29/44 both; docs/31 §8.6) |
| I26 | gun's area traverse passes over a part of the target with no line of fire (no number) | all packs | C | FM 23-55 (1942), distribution of fire | brecourt-real seed 1 (docs/31 §8.2) | on | general (panel 1944+1916+1973+1943-pacific, 4 runs, 1df0920 -> 847f256: 0 band status changes, 29/44 both; docs/31 §8.6) |
| I27 | keeping touch: a man with no order follows the man he dresses on when he has moved 10 m (`leader_moved`'s 10 m reused); a man lost for `TOUCH_WAIT_S` goes on by the route (no new number) | all packs | C | FM 21-75 (1944), night movement | drill-dawn-patrol seed 1 (docs/31 §8.3) | on | general (panel 1944+1916+1973+1943-pacific, 4 runs, 1df0920 -> 847f256: 0 band status changes, 29/44 both; docs/31 §8.6) |
| I28 | an order in execution passes with the command: orders overheard for one's unit or the units under it noted (`Individual::noted`); a successor takes those given to his unit; a company successor holds the plan as far as he knows it (orders from a member of his own headquarters only: 7d9aa72) and goes on from the phase he saw (`company::take_over`; rally orders within `RALLY_SAME_S` 60 s are one break-off); switch `I5_PLAN_PASSES` | all packs | A (who, briefed) / C (mechanism) / D (60 s) | docs/42 §21: FM 7-10 (1942) par. 8b(2), 15b(1), 24, 101b; FM 7-10 (1944) par. 22a; MTP 37 p. 7; H.Dv. 300 §§36-37 | unit tests (Darwin Hill seed 1's 2IC "awaiting orders", E8) | off (switch `I5_PLAN_PASSES`, I6) | queued (docs/31 §10.7: helps omaha (platoon incapacitated 6.75 MISS -> 4.25 ok) and worsens Darwin Hill, held out, seeds 1-2 at fe54bdf: Argentine k+w 22.5 -> 11, surrendered 9 -> 0.5, gap while pinned 213 ok -> 61 MISS; to trace) |
| I29 | the checked section goes on at the one position holding it: `squad::HOLDER_M` 200 m, `SILENT_S` 30 s, `FIGHT_S` 60 s, `TAKEN_PAUSE_S` 30 s; switch `I5_GO_ON_SILENCED` | all packs | C (rule) / D (numbers) | FM 7-10 (1944); FM 21-100 (1941); H.Dv. 130/2a | none (designed from the manuals; Darwin Hill held out) | on | general (docs/31 §10.4: alone off -> lanzerath-real US incapacitated in the frontal phase 1.25 -> 2.25 (held out 0-1, MISS both); no band status change) |
| I30 | company: "every platoon unable" answered with more fire first (`fire_answer_s` 120 s), then break off; withdrawal on triggers only (`withdraw_flank_m` 180 m, `withdraw_flank_n` 3, `withdraw_spent` 0.26 of the men he knows, after a repulse); optional keys of `[doctrine.*.company]`; switches `I5_FIRE_ANSWER`, `I5_WITHDRAW` | all packs (defaults) | C / D (120 s, 3) / B (0.26) | docs/42 §6 (HERO 1988, Clark 1954, Oates OR I/27/2 p. 393); N1's culminate values (docs/41 §6) | none (N1's values reused) | on | general (docs/31 §10.4, §10.7: neither changes a band in 1944, 1916 or Darwin Hill; the fire answer did not act in any run measured) |
| I31 | flanking fire past one's own men: an LMG/GPMG holds fire for a friend seen in the last `SAFETY_FRESH_S` 120 s within `SAFETY_ANGLE_RAD` 3 deg (+0.5 m) of the line from the target out to `SAFETY_BEYOND_M` 275 m beyond it; switch `I5_FLANK_SAFETY` | all packs | A (3 deg, 275 m) / D (120 s) | docs/42 §22: SAT7-39 Lesson 126 (British 1939) | Darwin Hill own-fire hits (E8) as the test | on | general (docs/31 §10.4, §10.7: inert in 1944, 1916 and Darwin Hill; E8's GPMG own-fire hits are gone with and without it) |
| I32 | a post gives itself up as a body: its leader's word when an enemy is within `POST_ENEMY_M` 30 m of the post, no way back, and half the post hit or he shaken or disarmed; the men follow unless they can get away along the work; switch `I5_POST_GIVES_UP` | all packs | B/C (rule) / D (30 m) | docs/42 §20: Shils & Janowitz 1948, Rowland 1989, AOH pp. 209-214 | none (Brecourt, Goose Green prisoners held out) | on | queued (docs/31 §10.4, §10.7: bocage attacker success 0.00 -> 0.75 with it; prisoners fewer, not more, at brecourt-real 5.50 -> 3.50 (band ok both); Darwin Hill unchanged: to trace why) |
| I33 | an order held for a time or a signal ranks from when it came into force (`util::current_order`, no number); switch `I5_ORDER_IN_FORCE` | all packs | C | raid orders of 1915-16 (withdrawal by the watch or the whistle) | raid-1916 (docs/31 §8.6 watch item) | on | general (docs/31 §10.4: no effect on raid-1916 now; alone off -> brecourt-real defender/attacker losses 2.68 ok -> 1.91 MISS, lanzerath-real frontal 1.25 -> 2.50) |
| I34 | launchers against works: a shoulder launcher (class AntiTank, battle zero > 5 m) fired at an enemy seen firing from an excavation between 15 m (D) and its battle_zero_m, under fire, no enemy armour believed about; put away after 20 s (D) or when spent; switch `I6_LAUNCHER_WORKS` | all packs | C (rule) / D (15 m, 20 s) | FM 23-30 (1944) rocket launcher against pillboxes and emplacements (to quote) | none (Darwin Hill held out) | off | queued (docs/31 §10.5: Darwin Hill 4 seeds: fragment-wounded 1 -> 4 men in all, defender incapacitated 17.0 both; 1944 identical but omaha platoon incapacitated 4.25 -> 4.50) |

## 7. Close order and melee

| ID | Key | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| C1 | `close_order.ordinary_m_s` Confederate | 0.6 (union 1.07, british 0.95, french 0.82, classical 1.0) | T | "as the men could make it up the rocky slope of ~1 in 10 in the model (0.6 m/s measured, run 2026-12-11)" | little-round-top-1863 r6 | Confederate | suspect: compensates for the authored ground (G2, docs/34 §6.1: on the real ground most of the Alabamians go down 5 m and up 4-5 m, not up 15-18 m at 10 %; the frame keeps 0.6 m/s on any grade; candidate rule: frame pace = drill pace x the kernel's slope factor) N1 tried Hardee's quick time, 1.30 m/s (docs/42 §5 C1b, A), on 2026-12-11: little-round-top-1863-real fell to 2 of 6 bands; left at 0.6 (docs/27 §7, 23:12). |
| C2 | `close_order.first_volley_m` british | 120 (1863 100; french 0) | C | "Kempt held his fire to 115-150 yd… A doctrine input taken from the vignette itself: the band on the first-volley range then tests only perception and timing" | maida-1806 (its own band) | napoleonic british | suspect |
| C3 | paces and geometry: `file_m`, `rank_m`, `closer_m`, `line_ranks`, `column_ranks`, `quick_m_s`, `charge_m_s`, `volley_wait_s`, `firing_ranks` | per army (Dundas 1798, Règlement 1791, Hardee 1855, Asclepiodotus) | B / D | drill books; 1863 "memory" | drill books | close order | sourced |
| C4 | `fire_control`, `fire_at_will_m`, `charge_m`, `charge_pace_m` | british volley, 0 m, charge 35 m · french at will 90 m, charge pace 150 m · 1863 at will 150 m | C / D | Maida accounts (Oman, Fortescue), Chamberlain | maida-1806 (british, french); little-round-top (1863) | close order | sourced |
| C5 | `loose_k`, `column_gap_m`, `company_gap_m` | british 3, 2.3, 4.0 · french 3, 2.6, 2.0 · 1863 2, 2.0, 1.0 | D | "estimate" | unknown | close order | suspect |
| C6 | `close_order.skirmish.screen_m` | french 80 · nassau 50 | D | "skirmishers commonly 100-300 paces in front (memory)"; nassau "~60 paces, estimate" | hougoumont-1815 | napoleonic | sourced |
| C7 | `close_order.pass_m` (rb-doctrine `close_order::Formed::pass_by_files`): passing an obstacle by files | classical 3 m; every other pack 0 (off: a man walks round to his place through the files beside it) | D | "a few paces, enough to step behind the next file at the walk"; the drill of Dundas 1798 / Règlement 1791 (memory), Xenophon Anabasis 4.8.10-13 | ridge-outcrop seed 1 (docs/29 §3: 16 men held at the rock to contact without it; all back in place 28 s after the rock with it, front dressed at contact) | on: classical; off elsewhere. Identity with it compiled in: maida-1806, hougoumont-1815, little-round-top-1863, drill-cavalry-square seed 1 --limit 200 identical to HEAD apart from timing lines. To generalise: turn on in napoleonic and 1863 and run the panel; Hougoumont (walls block) is the battle it can move | queued |
| C8 | classical `[params]` ROUT_ON 0.9, PIN_FINE 1; `bayonet_p_wound` 0.08 and the thrust region table for a spear against a shield and armour | carried unchanged from napoleonic (Maida-tuned) | T / D | "the napoleonic pack's value, carried unchanged as the 1863 pack did"; "the bayonet's figure" | maida-1806 (held-out on ridge-open/ridge-outcrop: the waiting body breaks ~16 s after the fronts meet, 94-95 of 96 routed, docs/29 §5.5) | classical | suspect (no hoplite source; shield and armour not expressible) |
| C9 | `[params] BODY_SPACE`, `BODY_W_M` 0.5, `BODY_D_M` 0.33 (classical 0.45), `SQUEEZE_M_S` 0.4 (rb-sim `kernel/bodyspace.rs`, docs/29 §9.2): men on foot occupy ground; an enemy cannot be walked through, a friend passed only at the squeeze and not when pressed | classical on (D 0.45: the aspis), napoleonic on (1863 through base); every other pack off | C / C / D / D | shoulder breadth (ANSUR, memory) and the drill books' files (Dundas 22 in, Hardee 24 in); chest to back from the Règlement 1791 and Hardee rank distances; squeeze an estimate | a physical fact; sizes from drill books, not fitted; classical held-out | on in napoleonic after the panel (docs/29 §9.7) | queued |
| C10 | `[params] MELEE_REACH` (SelfView.reach_m, thrust_past; kernel `THRUST_PAST` 1, `THRUST_LINE_M` 0.3): the thrust within the weapon's reach, past one friend's shoulder, not two | classical, napoleonic on (1863 through base); every other pack off (the drill's constant 2.0 m, no limit) | D | weapons' `bayonet_reach_m` (equipment data); one shoulder: Polybius 18.29-30 for how many ranks reach (memory), the line width an estimate | classical held-out | on in napoleonic after the panel (docs/29 §9.7) | queued |
| C11 | `[protection.<item>]` (rb-sim `kernel/protection.rs`, rb-core `body::Cover`, docs/29 §9.4): aspis 0.85 / 0.35, 300 J; corslet 0.6, 70 J; helmet 0.8, 80 J; greaves 0.4, 60 J | classical only (no table elsewhere) | D | Jarva 1995, Schwartz 2009, Krentz 2010, Blyth 1977 (memory); energies estimates | not fitted; classical held-out | classical | sourced (grade D; the energies want a trial or Blyth's figures read) |
| C12 | `close_order.frame_slope` (rb-doctrine `close_order`, docs/29 §9.6): the frame's pace times the kernel's slope law at the centre of its front rank | off in every pack (absent = false) | D | the kernel's Tobler-style law for men on foot (grade D) | proposed by G2 from little-round-top-1863-real (C1) | tried with C1 back to 1.07: Little Round Top 1/6 against 2/6 (authored), 2/6 against 1/6 (real): C1 stays, the rule stays off (docs/29 §9.6) | queued |

## 8. Command, comms, senses, wounds and scenario knobs

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| S1 | `little-round-top-1863` `quality.hold_mrad` 2.5 (both sides, 5 bodies) | presets 0.7-1.3 | T | docs/25 §6 r1 "hold_mrad 2.5 (T)" | little-round-top-1863 seed 1 | that scenario | suspect |
| S2 | `brecourt` `quality` blocks (US 0.75 mrad / 20 months / 0.75 / 0.8; German 1.3 / 4 / 0.35 / 0.45 and 1.0 / 6 / 0.5 / 0.5) | — | — | none in the file | brecourt | that scenario | suspect (no source in the file; docs/03 V2, docs/23 may hold it) |
| S3 | `lanzerath` `quality` (US 0.8 / 10 / 0.7 / 0.7; German 1.1 / 3 / 0.35 / 0.4) | — | — | none in the file | lanzerath | that scenario | suspect (as S2; docs/03 V1) |
| S4 | `valley-of-tears` platform `quality` (Israel 12 months, Syria 4; the rest the trained preset) | — | D | scenario header: "Syrian conscripts of 4 months' training, Israeli regulars of 12 (docs/24 §6, D)" | sources | that scenario | sourced |
| S5 | `map.walls_block` / `walls_damage` (walls stop movement; walls take damage) | true in bocage, la-fiere, hougoumont-1815-wall, drill-tank-range (block) and la-fiere, singling, kommerscheidt, drill-tank-he (damage); default off | — | "men route to gaps or climb (docs/09 WP 3.2)" | per scenario | per-scenario switch | general for `walls_block` (default on since K4, docs/36 §10: `walls_block = false` only with `walls_block_reason`); `walls_damage` still queued |
| S5b | rb-core `nav` / kernel `walls` (docs/36): a wall nobody can climb is an area to routes (no leg enters its footprint), a waypoint is passed only when the way on is clear, a place inside a wall or out of reach is approached as near as he can; replan on a blocked leg at most every 0.5 s (`REPLAN_BLOCKED_S`, T) | one rule; runs only where `walls_block` is on and a wall cannot be climbed | D (geometry; the 0.5 s is T) | the footprint the body was already held to (`Wall::on_foot`, `climb_cap`) | the eleven drills of crates/sim/tests/walls_routing.rs (docs/36 §3; held-out: none yet) | wherever `walls_block` (S5) is on; maps whose walls can all be climbed step as before | general (panel with S5 on everywhere: docs/36 §6) |
| S5c | `walls_block` as reported by W1: on in 21 data scenarios (every 1944 battle with walls but approach and Omaha; valley-of-tears, eagle-troop-73-easting, hougoumont-1815 and -wall, ridge-outcrop, drills mg-sustained, tank-he, tank-range), off in the cqb exercises, approach, drill-atgun-displace, omaha-dog-white, little-round-top-1863 and -real | — | — | docs/36 §1 | — | per scenario | general (superseded: walls block by default, K4, docs/36 §10; the flip measured there) |
| S6 | `valley-of-tears` barrage `fire[].sd_*` and timing | — | D | "the barrage's spread" moved in the §5 fit | valley-of-tears bands | that scenario | suspect |
| S7 | `valley-of-tears` end rule: disengagement after 540 s with 30 Syrian KO and 2 Israeli survivors | — | — | docs/24 evidence table: "The disengagement cutoff and loss band therefore share an assumption" | valley-of-tears | that scenario | suspect |
| S8 | `[physique.*]` per pack (mass, VO2max, W') | 1944 70 kg · napoleonic 60 kg · 1863 (Gould 1869) | C / D | army stature series, Knapik, Gould | sources | per pack | sourced |
| S9 | `validation.toml [[run_limit]]` per scenario | — | — | the time each battle needs | — | validate | general |
| S10 | `rb-senses RALLY_GLIMPSE_DB` 52, comms calibration | one value | T | "tuned so the comms calibration firefight leaves ~18 m of shouting range" | comms calibration test | everywhere | general |
| S11 | wound tables, killed/hit bands (rb-effects) | one table | B / C | Beebe & DeBakey 1952, Reister | sources | everywhere | sourced |
| S12 | 1916 `map.wire[].pass_speed_mps`, `gaps` (raid-1916) | — | D | scenario | raid-1916 | that scenario | sourced (scenario fact) |
| S13 | `map.walls_block = true` in the scenarios moved from Rust (R1, 2026-12-11): `counterattack` and `meeting` (one Rust ground, so `meeting` had it silently), and (block) not in S5's list: `hedgerow`, `hedgerow-company`, `brecourt`, `lanzerath`, `drill-mg-sustained`, `kommerscheidt`, `singling`, `singling-lite`, `valley-of-tears`, `hougoumont-1815`, `ridge-outcrop` (grep at 2026-12-11) | true there; false in `approach`, `march`, the drills and CQB beds | — | "men route to gaps or climb (docs/09 WP 3.2)" | per scenario (WP 3.2 calibration, commit b2c6ed5) | per-scenario switch | general (superseded: the `walls_block = true` lines removed, the default does it; K4, docs/36 §10) |
| S14 | the CQB beds' fixed troop quality (`quality = "trained"` on every force of the nine `cqb-*` files; in Rust `exercises::Q`) | trained preset whatever `--quality` | — | "so that a difference between the sides comes from the situation, not the men" (exercises.rs) | design of the test beds (docs/03 §6) | cqb-* only | general (a test-bed convention, not a fit; listed because it overrides the run's flag) |
| S15 | the CQB beds' `alert_toward` (fire heard 5 s before the start: `under_fire_at = -5`, threat bearing) on every man | — | — | exercises.rs module doc | design of the test beds | where written | general (situation; the -5 s is a code constant of `scenario_data`) |
| S16 | drills built by code still (`drills::lone_squad`, `drills::field_mixed`): the squad drills ignore `--no-whistles` and the variant flags (`no_bar`, `no_mg`) that every file scenario honours | — | — | none | drill-squad-*-mixed, drill-attack-* | those four drills | general (resolved: the four drills are data files, K4; their ground one `height` formula, 10 % of nodes 1 ulp apart, accepted) |
| J1 | `1943-pacific` `jungle-patrol-*` `map.vegetation` primary rainforest: extinction 0.26 /m (2 % transmittance at 15 m), height 30 m; the track 0.13 /m, 3 m wide, winding | one value (scenario) | D | sight 5-20 m in primary jungle by day (brief; Bergerud); [Miller] "most targets lay less than fifty yards"; derived ln(50)/15 | sources, before the first run (docs/32 §3) | those scenarios | sourced (scenario fact) |
| J2 | `jungle-patrol-night` `light = 0.003` (a standing man seen to ~4 m): the light under a closed canopy on a moonless night; `jungle-patrol-dusk` day to 0.003 in 900 s (log-linear) | — | D | "by touch and sound, an arm's length to a few metres" (FM 21-75, 1944; Bergerud); stands in for the missing canopy-light mechanism (docs/32 §6.2) | sources, before the first run | that scenario | queued (replace by canopy light per cell when built) |
| J3 | `jungle-patrol-*` `ambient_db` 45 by day, 50 at dusk, 55 at night | — | D | rainforest insects and frogs, estimate; [Miller] men firing at night noises | sources | those scenarios | sourced (scenario fact, weak) |
| J4 | `jungle-patrol-*` patrol `interval_m` 5 by day, 2 at night | — | D | Japanese patrols ~5 yd apart ([IB-Oct43]); FM 21-75 night patrols close up | sources | those scenarios | queued (stands in for pace and interval by light, docs/32 §6.3) |
| J5 | `1943-pacific` doctrine/us.toml: every top-level key and weapon-class table copied from 1944 US ("as 1944"); company, tank, anti_tank, gun_drill, coop absent (code defaults) | 1944 = 1943-pacific | as 1944 | as 1944 | 1944 | 1943-pacific | general (copy: evidence for pack inheritance, §8 above) |
| J6 | `1943-pacific` doctrine/japanese.toml: `fire_interval_s.rifle` [3, 5] (Type 38 bolt action), everything else the US table (parent) | us [2,4] · japanese [3,5] | D | as the 1944 German Kar 98k entry (a fact of the weapon) | sources | 1943-pacific | sourced |
| J7 | `1943-pacific` weapons: Type 38 rifle, Type 96 LMG (6.5 mm, 9 g, 762 / 735 m/s, 550 rpm, 30 rd), Type 97 grenade (0.45 kg); bc 0.36 and report 157 dB estimates | — | A (as commonly quoted) / D | TM-E 30-480 as commonly quoted, not verified on the page | sources | 1943-pacific | sourced (equipment) |
| H1 | rb-senses `HEAR_MOVE` (switch) and the source levels of a man moving (`MOVE_WALK_DB_1M` 60 dB at 1.3 m/s, `MOVE_SPEED_DB_DEC` 25, `MOVE_CRAWL_DB_1M` 40, `MOVE_BRUSH_DB` 10, `MOVE_FIELDCRAFT_DB` 8 at most `MOVE_CAREFUL_MPS` 0.8, `MOVE_HORSE_DB_1M` 70, `MOVE_GROUP_M` 5) | one value | D (levels), B (walking speed) | footfall levels 50-65 dB(A) at 1 m (memory); FM 21-75 (1944) §19-20, §59 (walker heard at ~50 yd in quiet; silent walking and creeping) | sources, before any run (docs/37 §1); checked on the jungle-patrol triple (docs/37 §5) | on in the compiled-in calibration since 509f682 (O1) | sourced (on by default; measured by O2, docs/37 §9.5: same commit on/off, 1944/1916/1973 bands 28 -> 30 of 44, none lost; napoleonic, 1863, classical and the packs not built in moved in fingerprints and are not measured: queued) |
| H2 | rb-senses hearing physics for H1 and H3: `FOLIAGE_DB_PER_M` 0.08 (ISO 9613-2 Annex A, 2 kHz), `FOLIAGE_KH_FULL` 0.1 /m, `HEAR_SNR_STILL_DB` -3, `HEAR_SNR_MOVING_DB` +3, `OWN_MASK_DB` 13.5, `HEAR_ABS_DB` 10, `RAIN_DB_1MMH` 40 + `RAIN_DB_DEC` 12, `HEAR_MAX_M` 300; the din masker reuses `RALLY_GLIMPSE_DB` (row S10) | one value | B (ISO foliage, absolute threshold), D (the rest) | ISO 9613-2:1996; ISO 389-7; psychoacoustics texts (masked threshold of broadband signals); FM 21-75 "stop frequently and listen" | sources (docs/37 §1) | on in the compiled-in calibration since 509f682 (O1) | sourced (on by default; measured by O2, docs/37 §9.5: same commit on/off, 1944/1916/1973 bands 28 -> 30 of 44, none lost; napoleonic, 1863, classical and the packs not built in moved in fingerprints and are not measured: queued) |
| H3 | rb-senses `HEAR_FOE_VOICE` (switch): a voice or whistle of the other side heard (by H2's physics) is a heard contact, the side told when made out (`Reception::Partial`) | one rule | D | docs/32 §6.4; FM 21-75 (1944) listening | the jungle patrol (docs/37 §2) | on in the compiled-in calibration since 509f682 (O1) | sourced (on by default; measured by O2, docs/37 §9.5: same commit on/off, 1944/1916/1973 bands 28 -> 30 of 44, none lost; napoleonic, 1863, classical and the packs not built in moved in fingerprints and are not measured: queued) |
| H4 | rb-senses `CANOPY_LIGHT` (switch): canopy transmittance `CANOPY_MIN_H_M` 5, `CANOPY_CLUMP` 0.5, `CANOPY_CLOSED_T` 0.05 (stems at most 8 m apart), `CANOPY_CROWN_M` 5 | one value | C (closed-canopy light, clumping), D (heights, crown) | Canham et al. 1990; Chazdon & Fetcher 1984; Chen & Black 1992 (from memory, not re-read) | sources (docs/37 §3) | on in the compiled-in calibration since 509f682 (O1) | sourced (on by default; measured by O2, docs/37 §9.5: same commit on/off, 1944/1916/1973 bands 28 -> 30 of 44, none lost; napoleonic, 1863, classical and the packs not built in moved in fingerprints and are not measured: queued) |
| H5 | rb-senses `LIGHT_ANCHORS` (100 lux = 1, 0.2 lux = 0.125, 1e-3 lux = 0.04, 2e-5 lux = 0.003) and `LIGHT_DAY_LUX` 1e4: the eye's reach against illuminance | one table | B (illuminances, IES), D (the mapping; the last anchor is docs/32 claim 4) | IES Handbook; FM 21-75 (1944); the existing LIGHT_MOON and LIGHT_DARK_NIGHT | sources (docs/37 §3) | with H4 | queued (with H4) |
| H6 | `1943-pacific` scenarios: night light `dark_night` and dusk to `dark_night` (the open sky; was 0.003 for the whole map, row J2) | — | D | as LIGHT_DARK_NIGHT | sources | those scenarios | sourced (scenario fact; replaces J2's stand-in when H4 is on) |
| H7 | rb-senses `sound::running_vehicles` / `vehicles_at`: every running vehicle (someone able aboard, not knocked out) is a sound source of its type's `idle_db` / `moving_db` at 1 m in every listener's masker; its crew at ~1 m | per platform type (data) | B (interior levels) | Abrams in vehicle 93 dB(A) idle, 108-117 moving; Bradley 101-115; M113 106-118 (US Army Hearing Program, Fort Campbell, "Common noise levels", B); the platform data's 95 / 112 match | sources (docs/37 §8.1); the trace of Singling and Kommerscheidt (crews heard footfalls at 9-35 m over their engines) | wherever HEAR_MOVE is on | general (with H1) |
| H8 | rb-senses `friend_look`: a comrade firing (his signature window) is heard, whatever the footfall physics | one rule | B (a report is located by ear far beyond the friend ranges) | docs/37 §8.1 | the Lanzerath trace (attackers lost ~1.7 million friend readings in 30 min against the flat 20 m) | wherever HEAR_MOVE is on | general (with H1) |
| H9 | rb-senses `optics`: contrast through the air by channel, C(R) = C0 / [1 + SGR (e^(sigma R) - 1)] (visible, near-IR), dT e^(-sigma R) (thermal); Koschmieder 3.912 / V; only the excess over clear air (0.17 /km) applied; f* = f0 ln(C / thr0) capped; R_eff = R x f*_eye / f*_sensor | one law | A (Koschmieder, MOR), B (V&J 2004 eq. 8.41, Howe 1993), D (the exponential curve form; the gain on range as the bridge to the calibrated search law) | docs/42 §1.2 | sources (docs/37 §8.2); unit tests against the sheet | everywhere (inert in clear air without smoke: identical by construction and by test) | sourced |
| H10 | rb-senses `optics::SENSORS` (eye; 6x binocular; 1x-12x optical sights; FLIR1 TIS 10x and ISU 12x; active IR TPN-1/L-2 800 m, TKN-1/OU-3 350 m, 1PN22/OU-3 400 m; II gen-2 4x gain 1,000, TPN-1M passive gain 300) | one table | A-C per row (docs/37 §8.3), D for II gains and lamp-seen ranges | FM 100-2-3 (1991); Army-Guide; FAS; ARI TR 778; TC 23-11; Howe 1993 | sources | read by the vehicle law (a port's fourth element names its row, docs/37 §8.4); named in 1991 (M1A1 TIS, M3A2 ISU) | sourced |
| H11 | rb-senses `optics` eye curve: threshold 0.01 (SMOKE_CONTRAST_INF), 1.72 cycles/mrad at full contrast (f0 0.373); FLIR1 curve f0 0.84 c/mrad, thr0 0.0033 K, cap 6 | one value | C (20/20 acuity), B (Howe's two points, fitted exactly), D (cap) | Howe 1993 §2.5 (3.8 km / 3.1 km recognition of an M60 front) | Howe's calibration (FLIR); the eye from acuity | everywhere | sourced |
| H12 | rb-senses `optics` target contrasts: visible 0.4 (man, vehicle); thermal vehicle running 10 K, at rest 1.25 K, man 5 K | one value | C (0.4: Soviet sight rating), B (1.25 K Howe), D (10 K, 5 K) | docs/42 §1.2; Lute (IDA D-1110) "Virtually all of them showed hot" | sources | everywhere | sourced (D figures) |
| H13 | rb-senses `DUST_THERMAL_RATIO` 0.5 (thermal over visible extinction of wind-raised dust) and the other ratios of `Obscurant` | one value | B (neutral rain, fogs, haze: ARL-MR-35, TACOM TR 12685), D (dust 0.5: middle of 0.4-0.7) | docs/42 §1.1 | sources (before the 73 Easting storm run) | everywhere | sourced (dust D) |
| H14 | rb-senses `WEATHER_VIS_M`, `WEATHER_OBSCURANT`, `WEATHER_SGR` (interim pack keys for the scenario's visibility) | 0 (clear), haze, 3 | B (SGR table) | V&J 2004 Table 8.1 | — | no pack sets them; since O2 the scenario's `[weather] visibility_m / obscurant / sgr` is read first (`optics::Atmosphere::of_world`); `WEATHER_SGR` 3 stays the default when a scenario gives no `sgr` | sourced (the scenario keys replace the interim ones) |
| H15 | rb-senses `optics::best_sight`: a crewman's best sight on the bearing (score gain x sqrt(light), the vehicle law's factor), read by the person look as by the vehicle look; a man is seen through a thermal sight at `DT0_MAN_K` 5 K; 1973 T-55 / T-62 gunner's second port `ir-tpn1-l2` (TPN-1 with the L-2G, 800 m, 5.5x) | one rule; per platform (data) | A (FM 100-2-3: 800 m), C (5.5x), D (the score) | docs/37 §8.3, §9; docs/42 §1.3 | unit tests (old `port_mag` in clear air; the night sight wins only in the dark); drill-sight-night-ir | everywhere (identical by day with plain sights: test and fingerprint) | sourced |
| H16 | rb-senses `optics::night_edge_m` / `man_crit_m`: a target is not found beyond MAX_VISUAL_RANGE x light x (its critical dimension / a man's 0.94 m) when the light the sight reads is under 1 (the person law's edge, scaled by Johnson); read by the vehicle law (`vehicle_scale`), with no edge for a vehicle that fired in the last 10 s (its flash); a vehicle in view stays in view only while a sight still finds it (smoke, fog, night): behind the switch `VEHICLE_LOST_IN_OBSCURANT`, off until measured (docs/37 §9.7) | one rule | B (Johnson scaling), D (man 1.75 x 0.5 m; the person law's edge is LIGHT_* anchors, row H5) | docs/37 §9.4; docs/42 §1.3 (vehicle 2-3 times a man: D) | the drill drill-sight-night-ir (the control pair of Centurions engaged at 600 m on a dark night within 5 s under the old law) | night and dusk only (no edge at light 1: day battles unchanged by construction) | sourced (D figures) |
| H17 | rb-senses `READINESS` (switch, off) and `readiness` (rb-core `Readiness`): a man at his post, at rest, asleep or turning out; the scenario key `readiness` on a force, sub-unit or man; not stepped by his doctrine until turned out; alarmed by a shot heard, rounds at him, a comrade's voice (asleep: a shout, whistle or runner), or an enemy he knows | one rule; the state per scenario (data, from the record) | A/B (the alarm cues: FM 26-5 1940 three shots; Trench Orders 1917), D (the rule's form) | docs/37 §10.1; docs/42 §30 | unit tests (rb-senses `readiness`); drill-surprise-night (1940); Haukila, Bénouville stated (522561b) | off in every pack | queued (docs/37 §10.5) |
| H18 | rb-senses `WAKE_DB` 55 dB(A) at the sleeper's ear; `TURN_OUT_REST_LO_S`/`HI_S` 10/60 s; `TURN_OUT_ASLEEP_LO_S`/`HI_S` 30/180 s (uniform per man) | one each | C (WAKE_DB: Nober 1981 as cited by Bruck 1998), C (asleep: Bruck 1998 waking 32-64 s, clear-headed 3 min, A, read as a bound), D (rest: no manual) | docs/42 §30 | not fitted: no run was read before they were set | with READINESS | sourced (rest D) |
| H19 | rb-senses `IDENT_BY_LIGHT` (switch, off): a seen man's detail read at r / light / magnification < IDENT_RANGE (as formed bodies and detection already read range) | one rule | B (the light law, docs/37 §8), A (the 1889 appearance table puts uniform detail at 100-150 yd, consistent with IDENT_RANGE 150 m) | docs/37 §10.2; docs/42 §30 | drill-surprise-night | off in every pack | queued |
| H20 | rb-senses `IDENT_BY_FRONT` (switch, off): a man or body seen beyond his detail, inside the enemy cone, where none of the observer's own is believed (`friends_there`), is taken for the enemy (the observer's belief: a friend there is taken for the enemy too) | one rule | A (Blunt 1889: a line of men and its direction known to 1,000 yd; FM 21-75 1944: persons met presumed unfriendly), D (the cone and the friend test reused) | docs/37 §8.11 rule 4, §10.2; docs/42 §30 | drill-open-ground-1879; Rorke's Drift | off in every pack | queued |

### Pack defaults and inheritance (how it works today, and what it would take)

**Today.** Doctrine tables are pack-local. `rb-data` resolves a doctrine through its `parent`
chain inside one pack (`resolve_doctrine`, `crates/data/src/lib.rs`: the chain is merged key by
key, tables recursively, the child last; at most 8 deep), so Syria inherits every Israeli key and
names only its differences, and the German 1944 table only its own. There is no inheritance
across packs: the 1973 Israeli table is a full copy of the 1944 US one (with "carried over"
sources), and the close-order packs restate every open-order key as 0 "not used". Then
`DoctrineParams::from_pack` (`crates/doctrine/src/pack.rs`) reads the resolved table:

- top-level keys and the weapon-class / training-level groups are **required** (`read::param`
  with no defaults table: "no value (give it in the entry or in its defaults)");
- the sub-tables `tank`, `anti_tank`, `gun_drill`, `coop` (macro `doctrine_table!` in
  `crates/doctrine/src/tank.rs`) and `company`, `close_order`, `regiment`, `cavalry` are
  **all or nothing**: absent, the code's `Default` is used (the 1944 figures, with no grade or
  source); present, every key is required. That is why each new tank rule needs an "off" line in
  `1944/doctrine/us.toml`: the 1944 pack has a `tank` table, so a missing key fails the load.
- `[params]` (pack.toml) is the only true default mechanism: a pack names only the tunables it
  overrides (`crates/sim/src/pack.rs apply_params`); the rest keep their compiled-in value.

**(a) Code-side defaults with grade and source** (design; not built: the macro is in A1's
`tank.rs`). Give `doctrine_table!` a third item per field, `$default, $grade, $source`, and make
`from_table` fall back to it when the key is absent (keeping `read::only` for unknown keys), with
a `Provenance::Default` recorded so `check-pack` and the ledger can list which keys a pack takes
from the code. Every pack that loads today states every key, so loaded values cannot change
(proof: `rb check-pack` on every pack and `rb fingerprint --vs` HEAD, which must say IDENTICAL).
Then the 1944 "off" lines and the 1973 "carried over" copies can go, and a pack states only its
sourced differences. The same for the top-level keys (`read::param` with a defaults table built
from the code values) and, for the close-order packs, a rule that the open-order keys are not
required when `close_order` is present. Cost: about a day of careful work in
`crates/doctrine/src/{tank,atgun,coop,company,pack}.rs` and `crates/data/src/read.rs`, plus
deleting the copied lines from the data. Danger: a default silently used where a pack should
have stated a value; mitigated by `check-pack` printing the defaulted keys per pack.

**(b) A listing of how one pack's doctrine differs from another's: built, `rb doctrine-diff`**
(`crates/harness/src/cmd/doctrine_diff.rs`; reads the TOML only, milliseconds, no queue needed).

```
rb doctrine-diff                 # every built-in pack: keys whose stated values differ, grouped by value
rb doctrine-diff 1944 1973       # two packs
rb doctrine-diff data/eras/1973  # a pack directory (your edit, no rebuild)
rb doctrine-diff --all | --tsv   # every key | one line per doctrine and key with unit, grade, source
```

Each doctrine is resolved through its `parent` chain as the loader does and flattened
(`tank.ap_min_p`, `open_range_m.rifle`); a key's grade and source are its record's or its group's.
A `tank`, `anti_tank`, `gun_drill` or `coop` table a doctrine leaves out shows as "(code
default)" (the 1944 figures in the code); keys of another drill's tables (close order, cavalry,
regiment) that a doctrine does not have are not differences. At HEAD with the classical pack:
220 keys over 14 doctrines, 130 listed (most of them the tank keys, left to the code by the packs
without vehicles). This audit used an equivalent script (python3 `tomllib`) before the command
existed.

### 8.1 Outposts, reports and couriers (docs/30, E2)

| ID | Where | Value per pack / side | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| O1 | `1863/cavalry.toml [doctrine.union_cavalry.cavalry.vedette] report_first` | 1863 union_cavalry true · union_cavalry_hold false | D | Mahan (memory): a vedette reports at once; the hold branch is an authored order for the pair | vedette-marsh-creek-1863 pair, drill-vedette | 1863 cavalry only (no table elsewhere) | queued |
| O2 | `vedette.first_look_s` 30 s · `complete_quiet_s` 90 s · `max_hold_s` 900 s · `change_frac` 0.5 | 1863 | D | estimates (no source for when a post judged a column's end passed) | set before the first run, not moved | 1863 cavalry | queued |
| O3 | `vedette.count_sd` 0.25 (log), drawn once per witness | 1863 | C (lab) / D (use) | Izard & Dehaene 2008: Weber fraction ~0.15-0.3, consistent individual bias | not fitted | 1863 cavalry; a candidate general constant of the eye (any pack's count of many men) | queued |
| O4 | `vedette.withdraw_m` 350 · `retire_m` 250 | 1863 | D | Mahan (memory): fall back out of musket range keeping the enemy in sight | not fitted | 1863 cavalry | queued |
| O5 | `vedette.courier_gait` gallop; `horse.union_troop` gallop 5.4 m/s, walk 1.8 | 1863 | D | Cooke 1862 (memory): ~12 mph gallop, ~4 mph walk | not fitted | 1863 | sourced |
| O6 | rb-core `SIGHTING_WORDS` 25 (a scout's report briefed to a courier, ~10 s at 2.5 words/s) | one value | D | Mahan: what, how many, where, which way, when | not fitted | everywhere a Sighting is sent (1863 only today) | general |
| O7 | rule: a report keeps its observation time; one per witness, the latest observed (rb-core `Belief::note_sighting`) | one rule, no number | B (docs/18 §4) | docs/18 §4 | drill-vedette, the pair | everywhere a Sighting is received | general |
| O8 | rule: a mounted man carrying a message rides straight to the addressee's believed place (rb-doctrine `cavalry::Rider::courier`) | one rule | D | practice | the pair | every pack with horses (no mounted runner existed before: identical runs) | general |
| C1b | `1863 [doctrine.confederate_march.close_order] ordinary_m_s` 1.07 | 1863 confederate_march (C1's 0.6 is little-round-top's slope workaround) | D | Hardee common time | the column on the road | the Marsh Creek column | sourced (and evidence for C1: the drill-book pace on level road) |

### 8b. The Mark I, 1916 (E3, docs/33)

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| MK1 | `data/eras/1916/platforms.toml` "Mark I (male)" `gunnery` | the 1944 tanks' table (range_err_sd 0.11, lead_err 0.3, lay 3.0/0.5 mrad, moving x4) | T | "sights without rangefinder", fitted on drill-tank-gunnery (1944) | 1944 drills; carried to 1916 with no 1916 figure | 1916 Mark I | suspect (no 1916 source) |
| MK2 | Mark I `mobility.cross_mps` 0.5 (was 0.335), `max_slope_deg` 26.6 (was 22), `turn_deg_s` 3 | 1916 only | B (speed, slope) / D (turn) | Fuller (1920) p. 49: "over ground intersected by trenches at 30 to 40 yards a minute"; pp. 48-49 "climb a slope of 1 over 2" (docs/42 §7, §10; applied by P2); turning by braking one track (WP) | not fitted: the 05:30 arrival in the plan is the held-out sign | 1916 | sourced (D; to read Fletcher) |
| MK3 | Mark I sponson mounts `arc_deg` 60 about the bow | 1916 only | D | format limit: hull arcs are centred on the heading (docs/33 §5.1) | none | 1916 | sourced (replaced: the arcs about the beam, row V1, docs/33 §8) |
| MK4 | Mark I plate `quality` 0.8 (boiler-plate quality steel) | 1916 only | D | estimate: 1916 hardened plate, not RHA | none; moot against ball ammunition | 1916 | sourced (D) |
| MK5 | flers-d1-1916 `relief` 1.0 m (shell-torn, the raid's 0.5 m doubled) | scenario knob | D | estimate: two months of shelling | none | flers-d1 pair | suspect (scenario number without a source) |
| MK6 | `tank_fear_k` and the infantry's reactions to tanks (`Coop::react`, FM 21-100 / Merkblatt drill) applied to 1916 Germans who had never seen a tank | one rule, 1944 | C/D | 1943-44 "tank-proofing" sources | 1944 battles | everywhere, 1916 included | suspect for 1916 (taught drill applied to men who had none; docs/33 §5) |
| MK7 | 1944 `TankDoctrine` defaults (mg_range 600, he_range 1200, coop constants `TANK_LEAD_OPEN_M` 150, `INF_AHEAD_OPEN_M` 40 ...) used by a 1916 crew and 1916 infantry (no `[doctrine.british.tank]`) | 1944 = 1916 | T/B | FM 17-36 (1944) | 1944 | 1916 | suspect (no 1916 tank-infantry doctrine stated; docs/33 §5) |
| Y1 | `1991` platforms.toml `M1A1.gunnery`: range_err_sd 0.01, lead_err 0.1, lay 1.5→0.2 mrad, moving x1.5; mount dispersion 0.2 mrad, load 4 s, lay 3 s | 1991 M1A1 only | D | laser rangefinder ±10 m and ballistic computer (Zaloga NV 2; Hunnicutt), moving-fire tables FM 17-12-1 (C practice); figures estimates | sources, before the first run (docs/35 §3) | 1991 | sourced (equipment; figures D). First result: 6.6 rounds a hit on the move against the 2nd ACR's ~1.2 (docs/35 §4) |
| Y2 | `1991` `T-72M1.gunnery`: range_err_sd 0.03 (TPD-K1 laser, set by hand), moving x3, lead 0.3; load 8 s (autoloader, `loader = gunner`) | — | D | Zaloga NV 6 (C for the equipment) | sources | 1991 | sourced (equipment; figures D) |
| Y3 | `1991` `M3A2 Bradley.gunnery`: range_err_sd 0.11 (reticle, no rangefinder), moving x2; 25 mm as a gun, load 0.6 s | — | D | Zaloga NV 18 | sources | 1991 | sourced (equipment; figures D) |
| Y4 | `1991` `ammo_fire`: M1A1 0.05 / 300 s (bustle, blow-off panels), T-72M1 0.6 / 30 s (carousel), M3A2 0.2 / 120 s | 1973 T-55/T-62 0.45 / 60 · 1944 0.3 / 90 | D | qualitative C (Zaloga; the 1991 wrecks) | sources | 1991 | sourced difference (figures D) |
| Y5 | `1991` plates: KE line-of-sight equivalents at slope 0 (M1A1 front 600, side 70; T-72M1 glacis 400, turret 380; M3A2 front 45) | — | D | Zaloga 2009 via WP; Russian figures via WP (C as quoted) | sources | 1991 | sourced (D); the CE figures cannot be entered (docs/35 §7.3) |
| Y6 | `1991` doctrine/us.toml tank `assault_bound_s` 900, `assault_halt_s` 0 (fire on the move through the position), `ap_range_m` 4000, `call_armour` 1 | Syria 10 / 12 (short halts) · Israel 0 | C practice / D | McMaster; Krause; FM 17-12-1 | sources | 1991 us | sourced difference; the short-halt key stretched to say "no halt" (docs/35 §7.8: a `fire_on_move` key wanted) |
| Y7 | `1991` doctrine/us.toml: every other key copied from 1973 Israel (ap_min_p 0.65, back_off_m, face_armour_rad 0.6, the infantry tables) and the six keys stream A added mid-build (shift_rounds 0, deploy_m 0) | = 1973 israel | D | "copied" | none (copy) | 1991 | suspect (ap_min_p 0.65 is the Valley's fitted value, docs/28 T1); evidence for pack inheritance (docs/35 §6) |
| Y8 | `1991` doctrine/iraq.toml tank: ap_range_m 2500, ap_min_p 0.55, call_armour 0 (as 1973 Syria); face_armour_rad 0 (a hull in a revetment cannot turn); shelled_back_m 0 | = 1973 syria except face_armour_rad | D | FM 100-2-1 secondhand; Krause | sources | 1991 iraq | suspect (ap_min_p copied); face_armour_rad 0 sourced (practice) |
| Y9 | `eagle-troop-73-easting` crews: training_months US 24, Iraq 8 (proficiency, cohesion 0.6 both, as 1973) | 1973: Israel 12, Syria 4 | D | regulars Table VIII qualified (McMaster); Republican Guard (Biddle) | sources, before the first run | that scenario | sourced (weak: months are an authored proxy for gunnery skill) |
| Y10 | `eagle-troop-73-easting` berms: 1.8 m high, 3 m thick, 8 m long, earth, west of each Iraqi vehicle | — | D | Biddle 1996: loose sand above ground; size authored | sources | that scenario | sourced (scenario fact; size D) |
| Y11 | docs/35 variant `light = 0.03` for the sandstorm (r0 of a x10 sight 1.2 km, x8 0.97 km) | — | D (proxy) | optical visibility 400-1,500 m (WP; DMN; CALL 92-4) | the variant pair only, not the scenario | variant only | queued: stands in for visibility by channel (docs/35 §7.1); a proxy that also blinds the thermal sights |

### 8c. Platforms as data (P2, docs/33 §8)

Each key absent leaves the behaviour as it was; the rules without a key act only where a vehicle
has more than one gun or a hull gun beside a turret (none in 1944, 1973 or 1991).

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| V1 | mount `arc_az_deg` (a hull mount's arc about its own centre) | Mark I 6-pdr ±50 about ±50 deg, sponson Hotchkiss ±50 about ±110 deg, front MG ±15 about 0; every other mount 0 (the bow) | D | [WP-6pdr] "able to fire forwards or to the side"; plan views as remembered | equipment geometry; checked in flers-d1-1916 (docs/33 §8.3: both 6-pdrs fire, each on its side) | 1916 Mark I | sourced (D; replaces MK3) |
| V2 | rb-doctrine `tank` the directed gun and the other guns: at armour the first manned gun with an AP round, else the manned gun needing least turn of the hull; every other manned gun fires at what is in its own arc (armour AP, else infantry beyond 60 m HE); rb-sim a hull gun out of its arc slews the hull (any vehicle), a turretless hull turns for the gun needing least turn | one rule, no number | C practice (the M3's 75 mm laid by turning the tank; sponson gunners each on their side) | Hunnicutt, Sherman (1978) on the M3; Fuller (1920) on the Mark I | Mark I (flers-d1-1916), a scratch M3 Lee (docs/33 §8.3) | everywhere; acts only on vehicles with two guns or a hull gun beside a turret | general |
| V3 | mobility `trench_m` (widest cut spanned; a wider one stops the hull, routes go round) | Mark I 3.5 · M4A3 2.29 · Pz IV H 2.2 · Panther 2.45 · StuG III G 2.3 · R35 1.6 · H39 1.8 · Centurion 3.35 · T-55 2.7 · T-62 2.8 · BMP-1 2.0 | Mark I B, M4A3 A, T-62/BMP-1 A/B, others C (R35/H39 D) | docs/42 §7 (B2): Fuller 1920 pp. 48-49; TM 9-759 (1944); FM 100-2-3 (1991); Grabenbreite 245 cm | equipment data; no map today has a cut wider than 1.2 m (fingerprints identical) | every pack with these vehicles | sourced |
| V4 | mobility `step_m` (highest step climbed; absent: rb-sim `CLIMB_MAX_M` 0.8 m for all) | Mark I 1.52 | B | Fuller (1920) pp. 48-49: "surmount an obstacle 5 ft. high" (docs/42 §7) | equipment data; Flers has no walls | 1916 | sourced (D); 1944/1973 figures in the files' comments, off (they move behaviour: the generalisation pass) |
| V5 | mobility `mtbf_km` (mean distance between failures that stop it; drawn per metre driven) | Mark I 2.5 | D | 9 of the 32 tanks that started on 15 Sept 1916 broke down crossing 0.5-1 km (Official History and Fuller, read secondhand): 0.75 / -ln(1 - 9/32) = 2.3 km | the Flers record; not fitted to the flers-d1 bands | 1916 | sourced (D); 1944/1973: no distance found (availability figures only), off |
| V6 | mobility `wire_lane_m` (a belt driven through is crushed: a gap this wide, the cutters' and shells' lane object) | Mark I 0.52 (a track), two lanes `track_gauge_m` 2.0 apart | B (two lanes) / D (widths) | Fuller (1920) p. 49: "crushing down two paths through them which were passable by two single files of infantry"; track 20.5 in, gauge from the 8 ft 4 in hull, D | flers-d1-1916, a scratch belt (docs/33 §8.3) | 1916 | sourced (D); 1944: off until a battle with wire and tanks is measured |
| V7 | `[doctrine.british.tank]` `with_infantry` 0 (the tank keeps its own timetable: no waiting for or leading infantry, no targets taken from them); `coop_range_m`, `urged_s`, `hold_s`, `indicated_s` now keys (500, 45, 45, 45) | 1916: 0 · all others 1 and the 1944 figures | C (practice) / T (the times) | [Landships] after Pidgeon (1995); SS 164 (1917) for the first drill | flers-d1-1916 | 1916 British | sourced (replaces part of MK7) |
| V8 | `[doctrine.british.tank]` `line_of_fire_m` 6 | 1916 = 1944 = 1973 | D | FM 17-12 (1943) margin; the rule of any gunner | A2's scratch test (British fratricide hits 26 -> 0); docs/33 §8.3 | 1916 British | general |
| V9 | `doctrine_table!` `optional { }` block: a key left out of a pack's table takes the code's default; every TankDoctrine key optional | no number | — | docs/28 §8 (a) (pack defaults) | 1916 British table (two keys) | TankDoctrine only (anti_tank, coop, gun_drill still require every key) | general |

### 8d. General defaults (D2, docs/06 §3.11)

A key in `crates/data/src/defaults.rs` `KEYS` is filled in by the loader into every table at its
path that does not state it; `rb check-pack --origins` shows it from `default`. Each is a claim
about every pack that does not say otherwise.

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| F1 | `[defaults.frag]` `throw_s` 1.5 s, `land_db` 70 dB SPL @1m (rb-data `defaults.rs`) | one value; 1916, 1944, 1973 stated the same (1916 "as the 1944 pack"); 1943-pacific and 1991 by their bases | D | "time to take, arm and throw a hand grenade, estimate"; "impact of a 0.5-0.8 kg grenade or canister on hard ground, estimate" | none (estimates; land_db for hearing a grenade land, rb-senses) | every pack with a `[defaults.frag]` table | general (an exact refactor: the packs' dumps and fingerprints unchanged) |
| F2 | `[defaults.smoke]` `throw_s` 1.5 s, `fuse_s` 0 s, `burst_db` 0, `danger_radius_m` 0 m, `land_db` 70 dB | one value; 1916, 1944, 1973 stated the same | D | "no burst: a smoke grenade has no bursting charge"; "the smoke source starts where the grenade lands (no fuse delay modelled)"; throw and landing as F1 | none (definitions and estimates) | every pack with a `[defaults.smoke]` table | general (as F1) |

### 8e. pack-lint findings (D2, 2026-12-11; `tools/pack-lint`, docs/06 §3.12)

At HEAD with F1-F2, eight packs. No value was changed: each line is for the owner of the
table to settle (a source for the difference, or one value).

- **(a) the same entry, two numbers, in packs not on one another: 194 pairs** (167 more stated
  alike: copies). By kind: `[defaults.weapon]` fields 133 (80 differ only in grade: the same
  field, e.g. `bullet_kg`, graded A in one pack and B or D in another; 23 in grade and value),
  physique 23 (populations: sourced), loads 22, roles 6, doctrines 4, grenade defaults 4,
  one tool, one weapon. The ones without a source for the difference:
  - `weapon M1919A4`, 1944 against 1973: 1944 has `barrel_hot_rounds` 250 and `barrel_cool_s`
    400 (D), 1973 none (its barrel never heats); 1973 has `calibre_mm` 7.62, 1944 none.
  - `[defaults.smoke] max_range_standing_m`: 1916 25 m, 1944 and 1973 30 m, all D "estimate".
  - `load.role MgAssistant` / `MgAmmo` `crew_ammo_share`: 1916 0.35 (MG 08, "estimate"), 1944
    and 1973 0.4 (MG 42 crew); `AsstAutoRifleman` / `AmmoBearer` `kg` 6 (Lewis pans) against 4
    (BAR magazines): sourced each, keep.
  - `load equipment_kg`: 9 (1863 light marching order; 1916 raiders), 12 (classical), 15 (1944,
    1973), 19 (napoleonic), all D with a description of the kit: sourced as descriptions, keep.
  - `role SquadLeader rank`: 7 in 1916, 1944, 1973; 6 in napoleonic and classical (no source;
    who succeeds whom).
  - `doctrine german`, 1916 against 1944: 19 keys (open ranges 100 against 200 m for rifles, 300
    against 400 m for the LMG; bursts; fire intervals; the whistle signals; frontage 50 against
    70 m; leader behind against ahead): the 1916 values' sources are listed by (c) partly as
    "as the 1944 pack".
  - `doctrine us`, 1944 against 1991: 1991's own keys only (tank ranges, assault_bound_s 900,
    face_armour_rad 0.6 ...): sourced (rows Y6, Y7).
- **(b) dead restatements: 9**, all in 1863 over napoleonic `[defaults.weapon]` (`cyclic_rpm`,
  `min_interval_s`, `report_db`, `tracer_ratio`, `rounds_per_stoppage`, `smoke_kg`, three
  `bayonet_*`): the same value, unit and grade, 7 with their own source text. They can go
  (an exact refactor) unless the 1863 source is a statement of its own.
- **(c) carried fits: 262** (1973 102, 1863 86, 1916 31, classical 17, 1944 14, 1991 7,
  napoleonic 4, 1943-pacific 1). By phrase: 1973 "carried over" 98 (its doctrines from 1944 US:
  §3.10's recipe makes them 1944's own); 1863 "as the napoleonic ..." 80 (the cavalry doctrine,
  horses, sabre, bayonet); 1916 "as the 1944 pack" 27; classical "as the napoleonic pack" 14;
  and the fits proper:
  - 1944 `gunnery` of every gun platform (12): "range error fitted on drill-tank-gunnery", and
    1916 Mark I `gunnery` "the 1944 tanks' table ... carried to 1916 unchanged" (row MK1); B2's
    sources (docs/42) replace it with a law per rangefinder type.
  - `params ROUT_ON` 0.9: napoleonic "tuned to the Maida bands", classical "the napoleonic
    pack's value ... carried unchanged" (a fit to one battle carried to another era).
  - 1863 `params FALLBACK_ON` 0.9 "tuned on little-round-top-1863 (fitting seeds); 1944 value
    0.8" (row S1's neighbour: a fit on the battle that judges it).
  - 1863 `horse.union_troop.recovery_k` 15 "as the napoleonic horses (tuned there to ~3 min)".
  - napoleonic `weapon Baker rifle.dispersion_mrad` 2.5 "fitted to Scharnhorst's rifle panel"
    (a fit to a trial, not a battle: acceptable, T).
- **(d) weak numbers, each pack's own: 1,454** (1944 391, 1863 293, 1973 277, napoleonic 265,
  1916 112, classical 79, 1991 25, 1943-pacific 12), most of them doctrine keys (118, 232, 193,
  199, 35, 43, 15); then 1944's munitions (101) and weapons (47); and the 7 general defaults
  (F1-F2), all D.

### 8f. Agincourt 1415 (E10, docs/46)

Pack `1415` on `classical`; every value set from sources before the first run, none fitted (docs/46 §4).

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| Q1 | `1415` weapons.toml "English war bow": bullet_kg 0.080, muzzle_v 50 m/s (100 J), bc_g1 0.20, calibre 12 mm | 1415 only | B / C (bc derived) | docs/42 §11.1 (WIL, MAG): 50-100 g, 43-62 m/s, 70-135 J; bc from MAG's 21 % energy loss to 250 m | sources, before the first run | 1415 | sourced (inert: rb-effects `SPENT_SPEED` 90 m/s ends every arrow at the bow, docs/46 §5.1) |
| Q2 | "English war bow" reload_s 10 s, spare 47 (48 arrows), dispersion 10 mrad, battle_zero_m 100 | 1415 only | B (rate) / C (stock) / D | MAG p. 70 5-6 a minute; two sheaves of 24 (as cited); dispersion and zero estimates | sources | 1415 | sourced (dispersion, zero D) |
| Q3 | `1415` pack.toml `[protection.*]`: plate_breast 0.9 / 175 J, plate_helm 0.9 / 175 J, plate_limbs 0.8 / 55 J, mail_padding 0.9 / 120 J | hoplite items dropped | B (energies, WIL p. 172) / C (mail, as cited) / D (coverage) | WIL: 55/110/175 J at 1/1.5/2 mm mild steel; Williams as cited by Bane 120 J for mail and padding | sources | 1415, worn by every man of the pack (archers too: format limit) | sourced (coverage D); queued: protection per army or role |
| Q4 | `1415` `[load] equipment_kg` 30 kg | classical 12 | C | Askew 2011 press release: armour 30-50 kg | sources | 1415, every man (archers too) | sourced; queued: load per body |
| Q5 | `1415` "Lance cut down, poleaxe and sword" reach 2.5 m, 100 J, p_wound 0.08; archers' hand weapon reach 1.2 m, 100 J | dory 2.2 m, 100 J | D | Waurin p. 210 (shortened), Gesta p. 53; energies the pack's thrust carried | none | 1415 | sourced (D) |
| Q6 | `1415` doctrine england line_ranks 4; english_archers line_ranks 4 (two companies: 8 deep), firing_ranks 4, at_will, fire_at_will_m 220 | hoplite 8, firing 1 | D / B / C | [WP] uncited "four deep"; dossier densities (derived); MAG impact angles; PG 230-250 yd | sources | 1415 | sourced (D for depths) |
| Q7 | `agincourt-centre` slice 26 m wide, side walls for the neighbours, French start 250 m, stakes as a wire belt 2 m at 0.3 m/s, ground mud | scenario knobs | D | dossier densities; "within bowshot" ~300 yd as cited; Gesta p. 42 (stakes); RSD p. 558 (mud) | none | that scenario | sourced (D: authored geometry) |
| Q8 | `1415` "English war bow" `drag = "form"`, `drag_cd` 1.1 on `calibre_mm` 12, `aim = "elevation"` (bc_g1 0.20 and battle_zero_m 100 kept, unused); `[params] SPENT_BY_ENERGY` 1 | replaces Q1's bc and Q2's zero | B (Cd, MAG) | MAG p. 74; docs/49 §2-3 | MAG Table 1 (missile_tests); greatest range of this 80 g / 50 m/s arrow 216 m, under the doctrine's 220 m opening (Q6) | 1415 | sourced |
| Q9 | `1415` `[protection.*] armies = ["england", "france"]` (the archers wear none: Waurin p. 211 "in their doublets"), `rigid` on the three plate items, `mass_kg` breast 8, helm 3.5, limbs 9, mail and padding 4.5 (25 kg); `[load] equipment_kg` 30 -> 5 kg | replaces Q3's "every man" and Q4 | A (archers unarmoured, Waurin) / D (the split by piece; the total E10's 30 kg, Askew 30-50 kg C) | Waurin p. 211; Askew 2011 | sources | 1415 | sourced (split D) |

### 8g. Darwin Hill, Goose Green 1982 (E8, docs/44)

Pack `1982` on `1973`; every value set from sources before the first run, none fitted (docs/44 §5, claim record in commit 08e0ac3).

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| Z1 | `1982` weapons.toml "L2A3 Sterling": 9 mm, 7.45 g at 390 m/s, 34 rounds, 550 rpm, 3.5 kg; dispersion 1.2 mrad | 1973 Uzi 600 rpm, 32 | C / D | Hogg & Weeks 2000 as commonly published; dispersion as the Uzi | sources | 1982 | sourced |
| Z2 | `1982` weapons.toml "FN FAP" (FAL 50.41): lmg, 30 rounds, 675 rpm, 6.9 kg, bipod, 0.50 mrad | none | C / D | Hogg & Weeks 2000; one to each Argentine rifle group as commonly published (D) | sources | 1982 | sourced (issue D) |
| Z3 | `1982` weapons.toml "M72 LAW" + round "66 mm HEAT M72A2": 1.0 kg at 145 m/s, 300 mm, 2.3 kg, zero 200 m | none | C / D (bc, dispersion, fragments) | Jane's Infantry Weapons, Hogg & Weeks as commonly published | sources | 1982 | sourced (inert: an anti-tank weapon fires only at vehicles, docs/44 §6) |
| Z4 | `1982` doctrine uk: scouts_lead false, scout_team false (parent 1973:israel) | 1973 israel true / true | C | British section of the 1960s-80s: gun group and rifle group, no scouts (as commonly described) | sources | 1982 uk | sourced |
| Z5 | `1982` org/uk.toml `unit.uk_para_platoon`: HQ 5, 3 sections of 8 (GPMG, 2 LAW), 140 rounds a rifle, 600 a GPMG, 2 grenades | none | C (organisation) / D (counts) | British parachute platoon 1982 as commonly described; LAW "carried in numbers" (docs/43 §5.4) | sources | 1982 | sourced (counts D) |
| Z6 | `goose-green-darwin-hill` quality presets: A Coy veteran; RI 12 green; RI 25 trained | scenario knobs | D | docs/43 §5.4 (FH "trained and fit regulars"; BAL "personal agotado"; BOTE) | none | that scenario | sourced (D: preset choice) |
| Z7 | `goose-green-darwin-hill` positions: 22 Argentine positions in four groups, A Coy start at the inlet head, gorse strip (extinction 0.3/m, 1.5 m), water as ground 0.05 | scenario knobs | D | docs/43 §5.3-5.6 (FH, BRA, VC, MC; SRTM) | none | that scenario | sourced (D: authored geometry) |

### 8h. The 1879 pack (E9, docs/45)

Built from sources before the first run of `rorke-first-assaults`; nothing fitted. Everything not
listed is inherited from 1863 and napoleonic with their rows (N*, C*, the culmination N21-N24).

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| U1 | `1879` weapons `Martini-Henry Mk II`: bullet 31.1 g, v0 401 m/s, dispersion 0.42 mrad, reload 2.4 s, cartridge 50 g | one entry | A (bullet, v0, reload), C (dispersion: our conversion of the figure of merit), D (bc 0.21, cartridge) | TA 1877 pp. 8, 81, 253-255; WTF 1877 p. 47 (docs/42 §12, §17) | sources | 1879 | sourced |
| U2 | `1879` Martini `barrel_hot_rounds` 32, `barrel_cool_s` 300 (the machine-gun heat rule: hot = stoppages x10, `HOT_STOPPAGE_F`) | one entry | B (32: Albini trial, 9/min for ~3.5 min), D (300 s) | Mayne 1888 pp. 99-101 | sources | 1879 | queued (the heat rule was built for MGs: a hot rifle in the sources is one a man cannot hold, a slower rate, not more jams) |
| U3 | `1879` Martini `rounds_per_stoppage` 50 | one value | C (Springfield analogue) | Scott 2010 pp. 101-102 (2 % of cases) | sources | 1879 | sourced |
| U4 | `1879` `Iklwa` reach 1.3 m, interval 1.5 s; p_wound 0.08 and 100 J carried from the bayonet and the dory | one entry | C (reach), D | Peers ('30-in. shaft'); classical pack | sources | 1879 | sourced (reach) / suspect (p_wound, energy: carried) |
| U5 | `1879` `Trade musket`: the napoleonic Brown Bess's ball, diameter, dispersion (T, Scharnhorst), v0 300 m/s | one entry | A/T (copied), D (v0) | docs/07 §1.1-1.2; docs/42 §12 | napoleonic's trials | 1879 | sourced (a copy of a sourced entry) |
| U6 | `[doctrine.britain.close_order]` `fire_control` volley, `first_volley_m` 549, `volley_wait_s` 20, `close_fire_m` 274; `max_range_m.rifle` 1280 | 1863 union: at will, 150 m | C | Field Exercise 1884 as quoted by Knight ('At 600 yards ... on a thicker line with 3 paces intervals'); Mayne 1888 (sight 1,400 yd) | sources (a doctrine, not the vignette; the band on first_volley_m is held out) | 1879 | sourced |
| U7 | `[doctrine.zulu.close_order]` `charge_pace_m` 600, `fire_at_will_m` 366 | confederate: 0 m, 150 m | A | Chard 1879 ('advanced at a run'; the ledge 'about 400 yards') | sources | 1879 | sourced |
| U8 | `1879` org: barricade sections of 8 rifles under 2 leaders; iNdluyengwe 600; uThulwana/uDloko 400 (the cut); 100 with trade muskets, 20 rounds | per table | A (600, ~100 guns), D (splits, the 400, rounds) | Chard 1879; Smith; docs/43 §1.4 | sources | rorke-first-assaults | sourced / suspect (the 400) |
| U9 | `rorke-first-assaults` ground: Chard's plan laid on the hospital site at axis 093 deg; mealie walls 1.2 x 0.8 m earth, biscuit boxes 0.8 m timber, buildings 3 m stone rings without openings, rock step 1.5 m as a height formula | scenario | A (4 ft), D (the rest) | NFO plan facing p. 45; CHA; docs/43 §1.3 | sources | that scenario | sourced (scenario fact) |

### 8i. The 1940 pack, Haukila (E11, docs/48)

Built from sources before the first run of `haukila-night-cut`; nothing fitted. Everything not
listed is inherited from 1944 with its rows.

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| X1 | `1940` weapons "M/28-30 rifle": 5 rounds; bullet 9.6 g at 865 m/s, 4.4 kg | one entry | C (capacity) / D (bullet, v0, mass: the Soviet light ball and M91/30 taken) | Wikipedia Mosin-Nagant, read 2026-12-11 | sources | 1940 | sourced (D: D-166 not reached) |
| X2 | `1940` weapons "Suomi KP/31": 9 mm 7.5 g at 396 m/s, 40-round drum, 825 rpm, 5.8 kg | one entry | C / D (mass) | Wikipedia Suomi KP/-31 | sources | 1940 | sourced |
| X3 | `1940` weapons "Lahti-Saloranta M/26": 800 m/s, 20 rounds, 500 rpm, 9.3 kg | one entry | C | Wikipedia Lahti-Saloranta M/26 | sources | 1940 | sourced |
| X4 | `1940` weapons "Maxim M/32-33": 200-round belt, 750 rpm, 24 kg; v0 800 D | one entry | C / D | Wikipedia Maxim M/32-33 | sources | 1940 | sourced |
| X5 | `1940` weapons "Mosin M1891/30": 9.6 g at 865 m/s, 5 rounds, 4.0 kg | one entry | C | Wikipedia Mosin-Nagant | sources | 1940 | sourced |
| X6 | `1940` org: grenades Mk II / M24 and smokes M8 HC / Nb.Hgr. 39 as class stand-ins for the Finnish and Soviet ones | army records | D | none reached | none | 1940 | suspect (stand-ins with no source) |
| X7 | `haukila-night-cut` campfires as 8 flares, radius 6 m, level 0.27 (~2 lux) from 0 to the end | scenario | D | Chew 1981 p. 25 ("grouped around numerous campfires"); the level an estimate on the docs/37 lux mapping | sources (the fact), none (the level) | that scenario | sourced (fact) / suspect (level: no photometry of a wood fire reached) |
| X8 | `haukila-night-cut` forces: Finnish company 121 (platoon of 2 LMG + 2 rifle squads; 8 Suomis) + 6 Maxims x 4; Soviets 126 round 8 fires, 3 sentry pairs at 55 m, rifles 30 rounds | scenario | B (366 m, 55 m, 12 HMG, 457 m: Chew) / C (platoon) / D (counts, rounds) | Chew 1981 pp. 21-25; Wikipedia L-S M/26 | sources | that scenario | sourced (D: counts) |
| X9 | `haukila-night-cut` quality trained (Finns), run default (Soviets); ambient 40 dB and wind 3 m/s defaults | scenario knobs | D | none on training, noise or wind | none | that scenario | sourced (D: preset choice) |

### 8j. The scenario kit's ground (K4, docs/36 §10, docs/11 §2)

General constructs of the scenario reader; every key absent leaves a file as it was. Nothing
fitted.

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| K1 | rb-data `scenario.rs` `WALLS_BLOCK_DEFAULT` (`[map] walls_block`) | true; `false` needs `walls_block_reason` | — (a rule: a wall a man cannot pass is physics) | docs/36 §1-§4; what crosses is the wall's own `climb_s` (S5b) and a vehicle's `wall_pass` | measured on the sixteen files whose walls it turns on (the CQB beds, Omaha Dog White, Little Round Top and -real, agincourt-centre, approach and six drills; the eleven of S13 already blocked): docs/36 §12 (K5); Little Round Top and -real keep walls_block = false until measured to a verdict (-real lost three bands in 4 runs, the twin none; candidate: close_order.pass_m, C7, off in 1863) | every scenario file | general |
| K2 | rb-data `OPENINGS_DEFAULT` (`[map.openings]`, a building's `openings`) | door 1.0 m, one per 40 m of outline; window 1.0 m every 4 m, sill 0.9 m | D | the usual ground floor of a European farmhouse (W1, docs/36 §5) | no battle yet (drill-kit-ground) | `[[map.building]]` entries only | general (default of a new construct) |
| K3 | rb-data `LOOPHOLE_DEFAULT` (a building's `loophole`, `[[map.loophole]]`) | sill 1.3 m, 0.3 m high, 0.2 m wide | D | K3's proposal (docs/11 §7); loopholes "as high as a man's chest" (Hougoumont, Rorke's Drift accounts) | no battle yet | loopholes only | general (default of a new construct) |
| K4 | rb-core `terrain::WADE_FOOT` (`[[map.water]] depth_m`) | speed factor 1.0 at 0, 0.9 at 0.2 m, 0.72 at 0.5, 0.5 at 0.9, 0.25 at 1.3, 0.05 past 1.5 m | D (C for waist depth) | aquatic walking at a self-selected pace ~0.5-0.7 m/s against 1.2-1.4 on land (Masumoto et al. 2004; Barela et al. 2006); fording limit ~1.2 m with equipment (FM 90-13) | no battle yet (drill-kit-ground) | water entries only | general (default of a new construct) |
| K5 | rb-data `BANK_THICKNESS_M`, `FORD_W_M` (`[[map.water]] bank_m`, `fords`, `ford_w_m`) | 1.0 m; 5 m | D | a cut bank climbed in a stride or two; a cart or cattle crossing | no battle yet | water with banks only | general (default of a new construct) |
| K6 | rb-data `FOG_BELOW_M` (`[weather] obscurant` default) | fog under 1,000 m visibility, haze above | B | WMO, International Meteorological Vocabulary (fog: visibility below 1 km) | — | `[weather] visibility_m` only | general |
| K7 | rb-data building `roof` default; rb-core `RoofKind::burns` | tile; thatch and timber burn | D (default) / A (that thatch burns) | Rorke's Drift's thatched hospital fired (docs/43 §1.3) | — | buildings only; read: sight from above (`roof_block`) | general |
| K8 | rb-data trench `width_m`, `depth_m`, `parapet_m`, `fire_step` | defaults the fire trench (1.2, 1.5, 0.3, yes; FM 5-15) | D (as rb-core `Excavation::trench`) | FM 5-15 (1944) | — | entries that state them; read by the vehicle's `trench_m` (docs/33 §8) | general |
| K9 | `run_on_s` (`[outcome]`, `[[outcome.end]]`) | default 0 | — | — | — | where written | general (situation: the length of what is measured after the end) |

### 8j. One thing, one value; fit_on (D3, 2026-12-11; docs/06 §3.13)

Settled from D2's §8e lists. `tools/pack-lint` now skips `[defaults.*]` provenance headers and
twins marked `note = "not the same ..."`, matches equipment names loosely, and reports fitted
numbers (`fit_on`) against held-out bands (its section (e)).

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| F3 | `[defaults.frag]` `burst_db` 165 dB, `max_range_prone_m` 18 m; `[defaults.smoke]` `max_range_prone_m` 15 m (rb-data `defaults.rs`) | one value; 1916, 1944, 1973 stated the same (1916 "as the 1944 pack") | D | "burst level of a hand grenade's ~50-250 g filling, estimate"; "longest throw lying down, estimate" | none (estimates) | every pack with the table | general (an exact refactor: sorted dumps identical but source text, fingerprint identical) |
| F4 | `[defaults.smoke]` `max_range_standing_m` 30 m | one value; was 1916 25, 1944 30, 1973 30 (all D "estimate") | C | FM 23-30 (1988), AN-M8 HC 0.7 kg: "an average soldier can throw it 30 meters" (also FAS m8-hc); taken for any 0.5-0.7 kg canister | none | every pack with `[defaults.smoke]`; a change for 1916 only (25 -> 30) | general (behaviour change in 1916: see the fingerprint below) |
| W1 | `weapon.*.calibre_mm`, 1944 small arms (M1 rifle, M1 carbine, BAR, M1919A4 7.62; Kar 98k, MG 42, MG 34 7.92; MP 40 9.0; Thompson 11.43; M2 HB 12.7) | was the pack's `[defaults.weapon]` 8.0 for all; 1973 and 1991 state their own | A | nominal calibre of the cartridge | none | 1944, and 1943-pacific, 1940, 1982 through their base; read by rb-effects cover (stems in a hedge) | sourced (behaviour change; was 8.0 D) |
| W2 | `weapon M1919A4` 1973 `barrel_hot_rounds` 250, `barrel_cool_s` 400 | was none in 1973 (its barrel never heated), 250/400 in 1944 | D | FM 23-45 (1943) as commonly quoted: cook-offs after ~150-250 rounds; heavy barrel cools slower (estimate) | none | 1973, 1991 by base | sourced (one gun, one value; behaviour change where the 1973 M1919A4 fires long) |
| W3 | `weapon M2 HB` (1944) against `M2HB` (1991) | bullet 45.9 against 42.8 g, belts 105 against 100, bipod false against true; same .50 BMG | A / C | M2 ball (TM 9-1225) against M33 ball | none | each its pack | sourced (different ammunition of another period and mount; `note` on the 1991 entry) |
| W4 | `tool Bangalore torpedo` 1916 against 1944 | gap 3.0 against 3.5 m, 3 x 1.8 m against 2 x 1.52 m, 20 against 11.8 kg, fuse 20 against 15 s, place 90 against 40 s | D against B/D | 1916 "estimate, as the 1944 M1A1" (gap); 1944 FM 5-250 via Wikipedia, [OSI] | none | each its pack | suspect (unreconciled, D3: a different charge, noted; the 1916 gap_m says "as the 1944 M1A1" and is not; source it from a 1916-18 RE manual) |
| W5 | `load.role` AsstAutoRifleman, AmmoBearer `kg` 6 (1916, Lewis pans) against 4 (1944, 1973 BAR magazines); MgAssistant, MgAmmo `crew_ammo_share` 0.35 (MG 08) against 0.4 (MG 42) | as stated | D | each describes its own gun | none | each its pack | sourced (`note` "not the same" on the 1916 entries) |
| W6 | `load equipment_kg` 30 (1415 harness), 9 (1863 light order, 1916 raiders), 12 (classical panoply), 15 (1944, 1973 fighting load), 19 (napoleonic knapsack) | as stated | C / D | each a description of its kit | none | each its pack | sourced (different kit) |
| W7 | `role SquadLeader rank` 7 (1916, 1944, 1973) against 6 (napoleonic, classical) | as stated | - | none | none | each its pack | sourced (another scale: the close-order body's leaders and file closers; `note` on the napoleonic and classical entries) |
| W8 | `[defaults.weapon]` records without a value (unit, grade, source of a pack's own weapon fields): 123 of D2's 133 pairs | grade A in one pack, C or D in another | - | each pack's sources for its own list | none | - | sourced (a pack's statement about its own entries, not a number: the lint no longer counts them) |
| W9 | 1863 `[defaults.weapon]` cyclic_rpm, min_interval_s, report_db, tracer_ratio, bayonet_interval_s, bayonet_p_wound, bayonet_energy_j | removed: napoleonic's (the base) with the same value, unit and grade | as napoleonic | napoleonic's text; 1863's Medical and Surgical History reference moved into it | none | 1863 by base | general (an exact refactor) |
| W10 | `fit_on` written: 13 gun platforms' `gunnery` (drill-tank-gunnery; the 1916 Mark I's carried to another pack), 1944 `us.tank.ap_range_m` ("?"), 1973 `israel.tank.shelled_armour_m`, `shelled_quiet_s` (valley-of-tears, rows T6-T7; Syria and the 1982 and 1991 doctrines take them), `params ROUT_ON` napoleonic and classical (maida-1806; carried to classical), 1863 `FALLBACK_ON` (little-round-top-1863), 1863 `horse.union_troop.recovery_k` ("?"), napoleonic dispersion (Scharnhorst's trials) | - | T / D | as the rows | as the rows | - | suspect (the held-out bands they touch: below) |

**Held-out bands a fit touches** (`tools/pack-lint` (e); for T2: no validation file edited).
Fitted on the band's own scenario, so not held out: 1863 `little-round-top-1863` side_count (x2)
and hit_range_q (`FALLBACK_ON`); 1973 `valley-of-tears` vehicle_kill_range_q (`shelled_armour_m`,
`shelled_quiet_s`, rows T6-T7). Fitted on another ground of the same battle (held out only in
the ground): `little-round-top-1863-real`, 9 bands (defender_breaks, defender_kw_share,
attacker_kwc_share, attacker_prisoner_share, defender_rounds_per_man, defender_charge_share,
side_count x2, hit_range_q); `valley-of-tears-crisis`, 6 bands (defender_holds, both
vehicles_lost, vehicle_exchange_ratio, defender_kill_range_p50 and p10). Fits with `["?"]` (the
source says fitted or tuned, not on what): 1944 `us.tank.ap_range_m` (and the German, 1940
Finnish and Soviet doctrines that take it), 1863 `horse.union_troop.recovery_k`.

### 8k. The 1944-british pack, Bénouville (E12/E13, docs/51)

Built from sources before the first run of `benouville-canal-bridge`; nothing fitted. Everything
not listed is inherited from 1944 with its rows.

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| B1 | `1944-british` weapons "Rifle No. 4 Mk I": .303 Mk VII 11.28 g at 744 m/s, BC 0.47, 10 rounds, 1.5 s, 4.11 kg | one entry | C (v0, mass, capacity, rate) / D (BC, reload, zero) | Wikipedia Lee-Enfield, read 2026-12-12; the 1916 SMLE's figures | sources | 1944-british | sourced (the cartridge restated from 1916: docs/51 §3) |
| B2 | `1944-british` weapons "Bren Mk II": 28 rounds, 510 rpm, 11.3 kg; dispersion and reload as the BAR, barrel figures as the MG 42 | one entry | C / D | Wikipedia Bren light machine gun | sources | 1944-british | sourced (D: the borrowed estimates) |
| B3 | `1944-british` weapons "Sten Mk V": 9 mm at 365 m/s, 32 rounds, 550 rpm, 3.9 kg; the MP 40's estimates | one entry | C / D | Wikipedia Sten | sources | 1944-british | sourced (D: mass, dispersion) |
| B4 | `1944-british` weapons "PIAT" and round "PIAT bomb": 1.13 kg at 76 m/s, 100 mm, reload 15 s, dispersion 4 mrad | two entries | C (mass, speed, penetration) / D (reload, dispersion, filling, fragments) | Wikipedia PIAT; Fowler 2010 p. 43 | sources | 1944-british | sourced (D: no trial report reached; the docs/43 §10.8 wish) |
| B5 | `1944-british` throwable "No. 36M Mills": 765 g, 4 s from the release, 27 m | one entry | C | Wikipedia Mills bomb | sources | 1944-british | sourced |
| B6 | `1944-british` org: airlanding platoon of 22 (HQ 4, 3 sections of 6, one Bren each), rifles 100 spare, Sten 160, Bren 168, 6 grenades; spacing as the US table | one table | C (loads, weapons) / D (split, ammunition, spacing) | Fowler 2010 pp. 21-25 (Edwards' roll), p. 25 (Clark) | sources | 1944-british | sourced (D: split) |
| B7 | `1944-british` doctrine "british" `parent = "1944:us"`, no key restated; army smoke M8 HC stand-in | doctrine, army record | D | none (no British manual of 1944 read) | none | 1944-british | suspect (the US 1944 drill tables stand for the British) |
| B8 | `benouville-canal-bridge` garrison: 26 men, quality green, lying in cover at their posts (no alert state), 2 MG 42; 3 H39 at 3,540 s | scenario | A/C (about 50 for two bridges, 2 sentries, 2-3 vehicles) / D (the split, the MG type, green, the vehicle type) | WO 171/1357 Appx A; Op Order No 1 as repr.; Fowler p. 13; By Air to Battle p. 77 | sources | that scenario | sourced (D: green as the lowest preset for a static division) |
| B9 | `benouville-canal-bridge` the canal as a 3 m unclimbable wall in an 8 m, 3.2 m trough; the gliders as timber walls | scenario | D | docs/51 §2 (OSM, Fowler p. 13) | none (a stand-in for water that stops a man) | that scenario | suspect (stand-in until water refuses a man without a ford) |
| B10 | `1944-british` weapons "Vickers Mk I": .303 Mk VII, 475 rpm, 250-round belt, 15 kg, dispersion and reload as the M1919A4 (E16, docs/56 §3) | one entry | C (cartridge) / D (rate, belt, mass, from memory) | the 9 Para CO's report "One MG" (A, for its presence); figures commonly quoted, not read in a manual | sources | 1944-british | sourced (D: the Vickers handbook would source it) |
| B11 | `1944-british` tool "Bangalore torpedo (British, 4 lengths)": 1.524 m lengths, gap 3.66 m; four lengths a torpedo; place 40 s, fuse 15 s, misfire 0.15, re-prime 20 s as the M1A1; burst the M1A1's | one entry | B (length, gap: Ellis I p. 155 fn) / D (four lengths: the builder's choice; the times as the base's estimates) | Ellis, Victory in the West I p. 155 fn; 9 Para Bn WD Appx 'A' (15 ft of wire, 20 lengths) | sources | 1944-british | suspect (four lengths sets the held-out "sections a gap" by construction: docs/56 §1) |
| B12 | `merville-paths`, `merville-battery-breach` minefield: 100 yd deep (south), 90 yd (east), 5.0 S-mine 35 a metre of front, known to the attackers; B: unmined paths 1.2 m wide at the three gaps | scenario | A (depths: CO's report, Op Order Appx A) / B (density: Appx A's two air-photo patterns) / D (type, uniform spread, the paths as gaps between strips) | 9 Para Bn WD WO 171/1242 Appx 'A'; Op Order No 1 Appx A | sources | those scenarios | sourced (D: type and spread) |
| B13 | `merville-*` light 0.076: full moon under 10/10 cloud at 1,000 ft taken as ~0.02 lux (10 % of 0.2), mapped on LIGHT_ANCHORS; B: to 0.11 from 1,200 to 3,600 s (nautical twilight under cloud) | scenario | B (the cloud: By Air to Battle p. 84) / D (the cloud's transmission, the twilight level) | docs/43 §14.3; By Air to Battle p. 84 | sources | those scenarios | sourced (D: a 1944 table of illuminance under overcast would source it) |
| B14 | `merville-battery-breach` garrison 130: 6 MG 42 teams outside the wire, 4 inside, flak post 4, four gun crews of 12 in the casemates, 48 at the quarters; quality green; casemates 18 x 14 m stone with 2 m walls, concrete roof, two open doors | scenario | A (MG counts: CO's report; walls 2 m, doors: Op Order Appx A) / C (130: Pegasus Archive) / D (places, the split, MG type, green, the outline, stone for concrete) | docs/43 §14.4; docs/56 §1-§2 | sources | that scenario | sourced (D: the split and places) |

### 8l. Fits named, fits that stay with their value; what a pack on a base states (D4, 2026-12-13; docs/06 §3.14)

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| W11 | `fit_on` written: 1973 `israel.tank.ap_min_p` 0.65 | unchanged | D | "fitted to the kill-range and exchange bands (docs/24 §5-6)" (row T1) | valley-of-tears (`fit_on`); taken by the 1982 `argentina`, `uk` and 1991 `us` doctrines through `parent = "1973:israel"` | 1973, 1982, 1991 | suspect (fitted on valley-of-tears: its held-out band and the six of valley-of-tears-crisis are not held out from it) |
| W12 | `fit_on` written: 1863 `confederate.close_order.ordinary_m_s` 0.6 m/s | unchanged | T | "as the men could make it up the rocky slope ... (0.6 m/s measured, run 2026-12-11)" (docs/25 §5) | little-round-top-1863; carried to the 1879 `zulu` doctrine (`parent = "1863:confederate"`), which states no pace of its own | 1863, 1879 | suspect (a pace measured on one slope of the model, carried to Zulu infantry on other ground) |
| W13 | `fit_on` written: napoleonic `british`, `french` `close_order.cover_losses` 0.1 (and `nassau` by parent) | unchanged | T | "estimate, tried on hougoumont-1815-wall only (docs/07 §11.8)" | hougoumont-1815-wall (fitted bands only) | napoleonic | suspect |
| W14 | `fit_on` written: 1879 `Trade musket` `dispersion_mrad` 8.5 | unchanged | T | "the napoleonic pack's Brown Bess, fitted to Scharnhorst's wall trials" | trial: Scharnhorst 1813 wall and panel | 1879 | sourced (a trial, not a battle) |
| W15 | rb-data `unfit_restated`: a child doctrine's record stated with a value and no `fit_on` does not carry its parent's `fit_on` | provenance only | - | docs/06 §3.14 | before: the Syrian and 1991 Iraqi `ap_min_p` (their own 0.55) and the 1863 `confederate_march` pace (its own 1.07) reported the parent's fit | all packs | general (no value a run reads changes) |

### 8m. Engineers' work as rates (X1/X2, 2026-12-12/13; docs/20 §10-§14)

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| E1 | 1944 `[[tool]] probe`: `m2_per_man_h`, `party_max`, `night_factor` (replaces `speed_mps` 0.02) | 5 m²/man-h, 11, 0.67 | B (rate) / A (party) / C (night) | FM 5-34 (1962) T.19 p. 70 (16-22 man-h per 100 m of footpath); FM 5-31 (1943) para 43.12; FM 5-35 (1941) T.XCI | sources; checked (not tested) on drill-mine-probe-path, whose band is drawn from the same table (fitted) | 1944 (and 1944-british by base) | sourced |
| E2 | 1944 `[[tool]] SCR-625 mine detector`: `m2_per_man_h`, `party_max`, `night_factor` (replaces `speed_mps` 0.04) | 11 m²/man-h, 11, 0.67 | B / C (party) / C | FM 5-34 (1962) T.19 (27-33 man-h per 100 m of a 3.65 m lane, detector assisted by probing) | sources | 1944 | sourced |
| E3 | rb-sim `kernel/engineering` `PROBE` (a man probing his own way, bayonet; was `PROBE_MPS` 0.03 m/s) | 5 m²/man-h alone, night 0.67 | B / C | as E1 | sources | all packs | sourced |
| E4 | rb-sim `PARTY_M` / `PARTY_UNIT_M` (idle engineers within this of the lane count in its party; of the clearer's own unit), `NIGHT_LIGHT` 0.125 to `DAY_LIGHT` 0.5 linear | 15 m / 50 m; 0.125-0.5 | D | estimates (FM 5-31's party; LIGHT_MOON) | drill-mine-probe-path seed 1 (the party in line, then in file, did not count: docs/20 §14) | all packs | sourced (D: estimates) |
| E5 | rb-sim: a found mine stops the clearing man for `lift_s` only when he is alone; with a mate at the lane the lift is in the party rate | rule | A (rule) | docs/42 §26.4 rule 3; FM 5-31 para 43.12 (two lifters) | sources | all packs | general |
| E6 | 1916 `[[shell_cut]] 18-pdr HE` `area_m2` | 1.4 -> 0.1 m² a round | D (from A quotations) | June 1916 artillery notes (AWM RCDIG0000613): "practically no effect"; Hist. Min. Munitions X pt II p. 5 (docs/42 §4.1); 1.4 was shrapnel's [SS98] | sources (drill-wire-shelling-1916 held out: 28.6 -> see docs/20 §14) | 1916 | sourced (D) |
| E7 | 1944 `[[shell_cut]] 105 mm HE M1`, `10.5 cm FH 18 HE` `area_m2` | 8.0 / 7.0 -> 1.5 m² a round | D | French 1917 instantaneous HE 75 mm 0.6-1.25, 155 mm 2.1-5.0 (AWC Doc. 696 T.I); FM 6-40 (1945) par. 18 "poor" | sources | 1944 | sourced (D) |
| E8 | rb-sim `shell_cut`: cuts in a belt of a kind add up per strip of front one gap wide; a lane opens when they reach the depth (was a whole lane per round with chance area / (gap × depth)) | rule | A (form) | [SS98] "6 rounds a yard of front" (a rate per front); docs/42 §4.1 "practically no effect" | drill-wire-shelling-1916 (held out; the form, not a number) | packs with `[[shell_cut]]` (1916, 1944) | general |
| E9 | 1916 `[[tool]] Bangalore` `gap_m` | 3.0 -> 3.1 m | C | the line-charge law L/m = W²·c·d (PDAW-36 para 76, p. 105: ~3 kg/m opens 3-5 m) for 1.85 kg/m | sources | 1916 | sourced (C) |

### 8n. Ammunition in the firing line (C2, 2026-12-13; docs/53 §2)

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| L1 | rb-doctrine `supply`: a man at `refill_below` of his first load takes a casualty's rounds within 2.5 m (goes `gather_m` for one in a quiet moment); at `level_below`, in a lull, levels with a comrade | 0.5, 15 m; 0.25 | A (practice) / D (numbers) | IDR 1911 ¶550; FM 7-10 1949 ¶48; OR 27/1 pp. 249, 603, 624 (docs/42 §25.2) | drill-ammo-hold (training field); none fitted | off: no pack has `[doctrine.<id>.supply]` | queued: docs/53 §4.3 |
| L2 | `[doctrine.<id>.supply] take_s` | 30 s | D | docs/42 §25.4 `redistribute_time_s` 30 (10-60), none measured | none | off | queued |
| L3 | `economy_rounds`, `economy_interval_k`: from 30 rounds fire only at an enemy seen now, at twice the interval | 30 rounds, 2 | A (US 1911) / D (1944, the factor) | IDR 1911 ¶551 (30 rounds held for an officer's order) | none | off | queued |
| L4 | `hold_rounds`, `hold_range_m`: the last rounds held for an enemy within the range | 5 rounds, 50 m | A (one case) / D | Trepp, OR 27/1 p. 517 "not more than about 5 rounds per man"; not La Haye Sainte (held out, docs/43 §16) | none | off | queued |
| L5 | carriers: `carrier_roles` (a headquarters' men only), `carrier_returns`, `carrier_issue_rounds`, `carrier_load_rounds`, `carrier_refill_below`, `carrier_reach_m`, `call_rounds` | 1 (return), 48, 1,000, 48, 300 m, 30 | A (practice) / C (48: ROTT) / D | FSPB 1914 §33; IDR 1911 ¶552; FM 7-10 1949 ¶357e; docs/42 §25.4 `carrier_capacity` man ~1,000 (not sourced) | drill-ammo-hold | off | queued |
| L6 | rb-sim kernel `supply::same_round`: rounds pass only between weapons of one type or small arms whose bullets weigh the same and leave within 10 % of the speed | rule | D (A: rifles could not use musket rounds, docs/42 §25.2) | BAR p. 458 fn | none | all packs, when a doctrine has the table | general (no calibre key: docs/12 §7) |
| L7 | rb-doctrine `supply` constants: reach 2.5 m (as `Act::Treat`), `RETRY_S` 120, `STAND_BY_S` 40, `RESERVE_M` 6, `CARRY_PRIO` 50 | as stated | T | engineering of the rule | drill-ammo-hold (the carrier faults of the first run, docs/53 §4) | with the table | sourced (T: no historical meaning) |

### 8o. The 1917-palestine pack, Beersheba (E15, 2026-12-13; docs/55)

Built from sources before the first run of `beersheba-charge`; nothing fitted. Everything not listed
is inherited from 1916 with its rows; the napoleonic values restated in it are counted in docs/55 §3.

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| R1 | `1917-palestine` `horse.waler`: mass 450 kg, withers 1.55 m, walk 1.8 m/s, gallop 6.7 m/s; 14 more keys the napoleonic light horse's restated (recovery_k T, fit_on its drills, carried) | one entry | D | memory of remount descriptions and Cavalry Training 1912 (not read) | none | 1917-palestine | suspect (no Waler figure reached) |
| R2 | `blade.bayonet_hand`: reach 1.4 m, 2 s, p_wound 0.15, 60 J | one entry | D | GRANT-2 (bayonets in the hand, A); the numbers estimates beside the napoleonic light sabre | none | 1917-palestine | suspect (estimate) |
| R3 | `doctrine.australia.cavalry`: file_m 8.2 (two 4 yd files), rank_m 4.1, trot_m 8000, gallop_m 3500, through_m 2400 | 5 keys | A (files, trot, the order) / D (gallop_m, rank_m) | GRANT-2; GUL p. 395, p. 402; dossier §11.3 (the trench line to the mosque 2.4 km) | none | 1917-palestine | sourced (through_m is the order's depth put in a drill key: docs/55 §6 item 8) |
| R4 | `doctrine.australia.close_order` (25 keys, 9 words) and 13 keys + 6 words of `.cavalry`: the napoleonic British and French tables restated | restated | as the napoleonic rows | napoleonic pack | none (close_order read by nothing) | 1917-palestine | queued (general defaults / no close_order for mounted-only armies: docs/55 §8, D4) |
| R5 | six `formed.lhr*` squadrons of 119 (110 troopers), spare 90 rounds; `mounted.lhr*` kit 45 kg | 6 entries | D | GUL p. 54 (establishment), p. 342 (two-thirds); memory (90 rounds, 18-20 stone) | none | 1917-palestine | sourced (D: strengths) |
| R6 | `unit.ottoman_platoon`: the 1916 German Zug restated, sections 30 m apart, men 4 m, spare 100, no grenades | one entry | D | FALLS Note (2nd Regiment); no Ottoman table reached | none | 1917-palestine | suspect (no Ottoman organisation reached) |
| R7 | `doctrine.ottoman` rifle opening range 400 m, longest 2000 m | 2 keys | C | SCHV 1909 §132, §23 (docs/42 §29.1, A); the use for an Ottoman garrison C | none | 1917-palestine | sourced |
| R8 | `beersheba-charge`: the main trench 3.8 km from the start, garrison 16 platoons + 5 MG crews (463), light 1.0 -> 0.07 from 16:54 to 17:48, the battery on Hill 1180 540-720 s at 8 rounds/min with the 18-pdr HE for the 13-pdr | scenario | B (distances, light: dossier) / D (counts, the fire) | docs/43 §11.3-§11.5 | none | that scenario | sourced (D: counts) |

### 8o. Lechaeum 390 BC (E14, 2026-12-13; docs/54)

Pack `390bc` on `classical`; every value set from sources before the first run, none fitted (docs/54 §5).

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| P1 | `390bc` weapons.toml "Peltast javelin": 0.35 kg, 22 m/s (the loop), `drag = "form"` Cd 1.3 on 18 mm, `aim = "elevation"` | no thrown weapon in classical | D (from B) / B (Cd) | docs/42 §28.1/§28.4: KLEJ ranges 31.7 / 49.2 m, Šmihel heads as cited, Polybius 6.22, SEO Fig. 10a | sources, before the first run | 390bc | sourced |
| P2 | "Peltast javelin" dispersion 50 mrad, reload 3.5 s; javelins carried 3 (1 + 2 spare) | — | D (from B) / B / C | MILKS Table 2 (25 % at 10-15 m, 17 % at 20 m: derived); JUNK p. 190; docs/42 §28.4 (2-5), KON pp. 100, 109 (1-2) | sources | 390bc | sourced (re-use of thrown javelins not expressible: docs/54 §2.4) |
| P3 | `390bc` `[protection.*]`: corslet dropped; aspis, aspis_lower, helmet, greaves restated with `armies = ["sparta", "athens"]`; pelta (peltasts) 0.6 / 60 J / 2 kg | classical corslet 0.6 / 60-70 J worn by every man | B (no corslet) / D (pelta) | KON p. 109; the pelta an estimate (Bertosa 2014 not reached) | sources | 390bc | sourced |
| P4 | `390bc` doctrine peltast (child of classical:hoplite): open/max range 40/50 m, fire interval 3.5-6 s, fire_at_will_m 40, quick_m_s 2.5, reform_quiet_s 10; skirmish screen_m 100, interval_m 3, fire_m 40, retire_m 25, bound_m 50, commit never | the hoplite has no missile and no skirmish drill | D (orders A) | XEN 4.5.13, 4.5.15 (the orders); KLEJ (range) | sources | 390bc | sourced |
| P5 | `390bc` formed: mora 576 in 4 lochoi; peltasts 1,500 (15 x 100, 14 in the chain), the slice's 500 + 100; Callias 600 | — | A / B / D | XEN 4.5.12; Sekunda as cited by BMCR; KON n. 52, pp. 94-95 | sources | 390bc | sourced |
| P6 | `lechaeum-mora` knobs: ground formula from the SRTM profile, sea 1.0 / 2.5 m deep, chain 40 m off the path, the cut (600 s, 750 m of chain, no Callias) | scenario | D | docs/43 §8.3; docs/54 §3 (cost) | sources, cost | lechaeum-mora | sourced |


### 8o. Suppression by fire that does not hit (U1, U2; docs/50)

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| P1 | rb-core `person::SUPP_LAW` (pack `[params]`): the CDEC log law decides who goes down (Pinned while `Nerve::down_until` lasts); off = near-miss weights and PIN_ON | 0 / 1 | T (switch) | docs/50 | the trials' table only (P2-P3); measured on the panel, docs/50 §6 | off in every pack | queued (built and measured, docs/50 §4, §6: the training field as the trials; the battles need the doctrine that reads the hold, docs/50 §5) |
| P2 | rb-effects `suppress::PASS_R0_M`, `PASS_R0_EXP`, `PASS_K`: R0 = 32.20 m x (muzzle energy, kJ)^0.731, k = 4.802 | one value each | A | BRYSON Table I, ALLEN A/B (Fort Sill symposium 1979; docs/42 §19) | least squares on ln d over the M3, M16A1, M60, M2 trial distances only (rms x1.37); no battle | with P1 | sourced (acts only with P1, off in every pack) |
| P3 | rb-effects `suppress::BURST_R0_M`, `BURST_R0_EXP`, `BURST_K`: R0 = 191.36 m x (filling, kg)^0.447, k = 1.883 | one value each | A | as P2 | least squares over the 60 mm, 81 mm, 4.2 in, 105 mm, 155 mm, 8 in trial distances only (rms x1.36); ALLEN's 60 mm slope read as -1.2799 (OCR) | with P1 | sourced (acts only with P1, off in every pack) |
| P4 | `suppress::HOLD_S` 3 s down per event, renewed | one value | B | MUELLER via docs/42 §15 (e): ~3 s a round, gamma means 2.9-4.4 s | small arms (MUELLER); the 105 mm volume drill (held out) wants ~4x longer for shells: open | with P1 | sourced (acts only with P1, off in every pack) |
| P5 | `suppress::PARAPET_K` 0.38, `PARAPET_MIN_M` 0.3 m | one value each | A / D | SASE II: frontal-parapet holes 62 % less suppressed | trials; the 0.3 m threshold (trench, pit vs a foxhole's 0.15 m spoil) is an estimate | with P1 | sourced (acts only with P1, off in every pack) |
| P6 | `suppress::ALONE_K` 1.8, `ALONE_R_M` 20 m | one value each | A / D | SASE II: alone 43-115 % more suppressed (the middle); 20 m = rb-senses ISOLATION_R_M | trials | with P1 | sourced (acts only with P1, off in every pack) |
| P7 | `suppress::BEHIND_K` 0.25 (bursts behind the man) | one value | A (one point) | SUPEX IIIB: 60 mm at 50 m, P 0.11 behind against 0.47 in front | trials | with P1 | sourced (acts only with P1, off in every pack) |
| P8 | `suppress::GRENADE_FILLER_KG` 0.06 kg (also a munition with no filling in its data, e.g. the 1916 18-pdr); `P_MIN` 0.02, `REACH_MAX_M` 250 m (numerical search bounds) | one value each | C / T | TM 9-1900 (Mk II 57 g, Mills ~71 g; from memory) / numerical | none | with P1 | sourced (acts only with P1); the 18-pdr's filling should be data (1916 weapons owner) |
| P9 | 1944 `validation.toml` bands of `drill-supp-trial-105` (3, fitted) and `drill-supp-volume-105` (4, held out) | — | A | BRYSON Tables I and II | the trials | 1944 | sourced |
| P10 | rb-sim `kernel/suppress.rs`: a man aboard an armoured vehicle with his hatch shut is reached by no event (head out: as the trials' man) | rule | D | BRYSON p. III-C-10 ("reasoned suppression": cover taken from perceived physical danger); the trials had no vehicles | none | with P1 | sourced (acts only with P1, off in every pack) |

### 8p. Generalisation pass 2 (G5, 2026-12-13; docs/57)

**The count, then and now** (every row read by the rule of `tools/ledger`: the state is the
first word of the last cell; the §1 tables of the day were behind the rows):

| When | Rows | queued | suspect | queued + suspect |
|---|---:|---:|---:|---:|
| a4a10fd, 12 Dec 00:00 (before the night's agents) | 205 | 48 | 29 | 48 + 29 |
| 1e4a04f, 13 Dec 14:57 (the run resumed) | 240 | 50 | 31 | 50 + 31 |
| this commit (13 Dec, after this pass) | 310 | 54 | 41 | 54 + 41 (+2 rows with no state word: N27, N29, on in classical only, queued by their own text) |

**What today's agents did to it** (since 1e4a04f): 70 rows added (8 general, 41 sourced, 11 queued, 10 suspect); state changes:
N27 queued -> (none); N29 queued -> (none); H1 queued -> sourced; H2 queued -> sourced; H3 queued -> sourced; H4 queued -> sourced; H14 queued -> sourced. By agent: O2 resolved five queued rows to sourced (H1-H4 the hearing switches and canopy
light, H14 the weather keys: measured on one commit, docs/37 §9.5) and added two sourced (H15,
H16); D4 added W11-W13 suspect (fits written with `fit_on`: the Israeli `ap_min_p`, the
Confederate pace, the napoleonic `cover_losses`), W14 sourced, W15 general; I6 added I28, I32,
I34 queued and I29-I31, I33 general; X2 E1-E9 (seven sourced, two general); C2 L1-L5 queued, L6
general, L7 sourced; E13 and E16 B1-B14 (eleven sourced, B7, B9, B11 suspect); E15 R1-R8 (R1,
R2, R6 suspect, R4 queued); E14 P1-P6 sourced; U2 P1-P10 (SUPP_LAW queued, the rest sourced;
**its IDs P1-P6 collide with E14's**: one of the two should renumber, the counting tool does not
see the collision); N3 left N27 and N29 without a state word (they read "on in classical ...":
queued by the rule of §2, on in one pack, built on the ridge). This pass adds M1 (queued) and M2
(suspect).

**What the count says.** Queued and suspect rows went from 50 + 31 to 54 + 41 today while
the ledger grew by 70 rows: the count of overfit candidates **rose**, by the new packs'
unsourced numbers (R1, R2, R6, B7, B9, B11), the fits that were named for the first time (W11-W13:
not new fits, old ones now written down) and the rules that landed off (L1-L5, I28, I32, I34,
SUPP_LAW). Five queued rows were resolved (O2's), none by turning a queued rule on everywhere.
The share of rows queued or suspect went from 50+31 of 240 to 54+41 of 310.

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| M1 | rb-senses `VEHICLE_LOST_IN_OBSCURANT` (switch, `platform_senses`): a vehicle keeps a target in view only while a sight still finds it through smoke, fog or the night edge | 0 (off) | T (a switch) | docs/37 §9.7 (O2) | O2's smoke drill; measured here on Kommerscheidt, Singling, La Fière, Lanzerath, Brécourt (4 seeds) and the Valley (2): no band changes status in 28; La Fière first-round range 155 -> 113 m, the Valley's nearest perforation 601 -> 283 m, Singling US mediums lost 2.25 -> 3.50 (docs/57 §5) | off in every pack | queued (G5: switch it on; owner the senses stream) |
| M2 | `ridge-open.toml`, `ridge-outcrop.toml` `[gallery] limit_s` 240 and `[[outcome.end]] after_s` 240 | 240 s | D | the gallery window (docs/research/thyrea/protocol.md: "reuse the drill's 240-second gallery window") | fitted in effect to the old contact rule (breaks at 193-231 s); with bb17af4 both ridges end on the clock in 4 of 4 (docs/57 §3) | both ridges | suspect (G5: the cap at 900 s; the classical stream's file) |

## 9. Baseline (6ec2661, `docs/panel/baseline-6ec2661.json`)

`tools/panel --rev 6ec2661 --runs 4 --seed0 1`: 28 jobs, 109.6 CPU-minutes (remote jobs counted
as wall × cpus), 12 minutes of wall; the dry run had estimated 138 CPU-minutes. Over the 60
CPU-minute budget, so the long Napoleonic battles and drills ran **2 seeds** (1-2) instead of 4
(maida, hougoumont-wall, both Quatre Bras, cavalry-square, square-forming; cavalry-line kept 4);
**Hougoumont 1815 is not in the panel** (one run ~27 CPU-minutes, over the 10-minute job cap:
run it apart, `--force`, when a change touches it). The 1863 pack has no ready battle
(Little Round Top is wip). Pack-wide bands (wounds, hit ranges, rounds per hit) are not in a
per-scenario panel (`--whole-packs` gives them).

**48 of 63 bands met.** Missed, per battle (4 seeds unless said; values are pooled means):

| Battle | Bands | Missed (value / band) |
|---|---|---|
| brecourt | 0/4 | attacker takes the position 0.00 / 0.5-1; US incapacitated 8.5 / 2-8; German incapacitated 6.8 / 15-40; loss ratio 0.79 / 2-15 (the take-position band has missed in every validate of it in the queue's history, seeds 1-32) |
| valley-of-tears (wip) | 2/5 | Israeli defence holds 0.25 / 0.75-1; Israeli tanks knocked out 16.3 / 5-15; exchange 1.51 / 2-6 |
| singling | 5/7 | share of vehicles lost to infantry AT 0.30 / 0-0.25; crewmen hit per vehicle lost 2.25 / 0.4-2 |
| omaha-dog-white | 3/4 | platoon incapacitated wall to crest 9.0 / 0-6 |
| raid-1916 | 2/3 | raiders incapacitated or taken 0.44 / 0-0.25 |
| maida-1806 (2 seeds) | 7/8 | sustained melee 0.50 / 0-0.2 (one run of two) |
| hougoumont-1815-wall (2 seeds) | 3/4 | attacker killed and wounded 0.41 / 0.05-0.4 (at the edge) |
| quatre-bras-1815 (2 seeds) | 2/3 | a colour of the 42nd taken 0.50 / 0-0.4 (one run of two) |
| quatre-bras-1815-69th (2 seeds) | 2/3 | a colour taken 0.00 / 0.3-1 |
| all bands met | | lanzerath 2/2, kommerscheidt 3/3, la-fiere 2/2, drill-wire-cutters 2/2, drill-wire-bangalore 1/1, drill-mine-lane 2/2, drill-mine-blunder 1/1, drill-wire-shelling-1916 2/2, drill-cavalry-square 4/4 (2 seeds), drill-cavalry-line 2/2, drill-square-forming 1/1 |
| no bands (rates only) | | hedgerow, bocage, counterattack, meeting, relay, relay2, approach, march |

With 2 or 4 seeds a share-of-runs band moves by 0.25-0.5 per run: the Napoleonic misses above
are one run each and within seed noise; Brécourt, Valley of Tears, Singling's crew band, Omaha
and the raid are clear of their bands. To compare after a change: the same command with
`--with FILES` or `--rev`, then `tools/panel diff docs/panel/baseline-6ec2661.json NEW.json`.
