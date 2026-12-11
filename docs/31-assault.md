# 31. The open-order attack on a prepared position (expansion run, agent I1)

Started 2026-12-11 (wave 1-2 of docs/27). Three battles of the baseline panel (docs/28 §9) show
the same thing from three sides: the open-order infantry attack against men in pits or a trench
fails or costs too much, while the same doctrine code meets its bands in meeting fights and
defences (Lanzerath, La Fière, Kommerscheidt). The aim here is what is general in the three
misses, fixed for every army (docs/27 §1.2), not any one of them fitted.

| Battle | Band missed at 6ec2661 (4 seeds) |
|---|---|
| brecourt (1944) | attacker takes the position 0.00 / 0.5-1; German incapacitated 6.8 / 15-40; US 8.5 / 2-8; ratio 0.79 / 2-15 |
| omaha-dog-white (1944) | platoon incapacitated wall to crest 9.0 / 0-6 |
| raid-1916 | raiders incapacitated or taken 0.44 / 0-0.25 |

## 1. Diagnosis, battle by battle (HEAD 16eabf1 / 90c94c4, before any change)

Read from `rb run --log`, `rb trace` and replays (`rb replay`, tracks decoded per person) of
seeds 1-2 of each. "Fired" counts are rounds in the replay's shot records.

### 1.1 Brécourt (docs/03 V2)

**As the sources give it** (Winters 2006; Ambrose 1992; Marshall's interview, as reported in
both; docs/03 V2): the two M1919s were placed to fire on the trench; Winters led the assault
team along the hedgerow to the western end; grenades went in first (Compton, Guarnere, by the
accounts); the team entered and worked along the trench from gun to gun with grenades and TNT;
the gunners left the trench toward the manor or gave themselves up as the assault rolled along
it (12 prisoners). Ambrose and Winters differ on the order of the guns taken and on how many
men went with each team; neither gives distances. Marshall's own report credited Winters with
far more men (docs/03 V2).

**As the model plays it.**
- Seed 1 (DefenderHeld; German incapacitated 21, 8 gave themselves up): the team gets into the
  trench at 1:09-1:34, kills the Gruppe leader and the MG crew (2:10-3:13), the cascade of
  surrenders begins (4:42-4:59), it reaches gun 1 by 6:06, and is then shot down there one man
  at a time at 1-3 m by gun 1's section (7:02-8:50), which fights at arm's length rather than
  giving way. No gun is destroyed, so the run is "held".
- Seed 2 (AttackerBroken, German incapacitated 1): the team crosses from the gate at 1:10-1:25
  and arrives at the trench end (x 122-124) three men within 2 m of one another, 6-8 m short of
  the Gruppe leader (MP 40), kneeling in the same bay. From 1:27 the team is pinned
  (suppression 3.8) and fires 4 rounds in all; he, pinned too, fires 93 (pinned: "firing back
  at the enemy close in front") and hits six men in 20 s. The men behind the first cannot fire
  past him (friend in line of fire); the entry grenade (1:06) fell at the entry point, 5-8 m
  short of him; at 6-8 m in his own bay no grenade may be thrown (MIN_THROW_M 8 m, the thrower
  in his own burst).
- The team throws 15 grenades in the two runs, the Germans 6; the clearing drill gives every
  throw to the lead pair (2 men of 7, 4 grenades each).

### 1.2 Omaha Dog White (docs/20 §7)

**As the sources give it** ([OB] pp. 55-61, 99-103; [C116]): through one Bangalore gap at
~0750, across the marsh, up the fold in a narrow column feeling for mines; the crest lightly
held; ~5-6 lost wall to crest of ~180, none to mines.

**As the model plays it** (seed 1, DefenderHeld; US incapacitated 6, German 0):
- The platoon leader puts 1st Squad as the base of fire behind the sea wall at (219, 41), 310 m
  from the crest and ~40 m below it; it fires 330 rounds in the first 3 minutes and **none after
  10 minutes**.
- 2nd and 3rd Squads reach 35-60 m below the rifle pits by 13 min and stay there to the end
  (30 min), lying prone in 0.8 m grass. Their bounds point into the two marked minefields that
  flank the 44 m wide fold (x 178-222): 2nd Squad's assistant leader at (179, 292) and rifleman
  24 at (222, 292) alternate "my half rushes" / "covering the other half" for 10 minutes
  without moving a metre (the destination is in the marked field, so the man stays).
- **From 10 to 30 minutes the 40 US men fire 19 rounds; the five green German riflemen 101**
  (riflemen 46 and 47 fire their pouches empty). The US men "covering the other half" fire only
  at an enemy in plain view, and men in rifle pits on the crest, seen from below through grass,
  are seldom in view: the covering half lies silent. The squad leader who finally rushes (14:21,
  after the 60 s "waiting for fire superiority") is hit at 36 m.

### 1.3 raid-1916 (docs/06, the 1916 pack)

**As the sources give it** (Petite Douve operation order, secondhand; [SS-Bombers] Sept 1916,
verified for the squad; SS 107 and SS 143 for the drill): each bombing squad works along the
trench with the two bayonet men leading, the two throwers close behind them throwing over
their heads into the next bay, the NCO next, two carriers bringing up bombs; bays are bombed
before they are entered; the garrison, bombed in its bays, gives up or goes.

**As the model plays it** (seed 1, Withdrew; British incapacitated 30 of 52, German 19 with 8
prisoners; seed 2 similar): the squads enter (4:37-5:05) and clear; the German riflemen in the
bays shoot the leading men at 0-3 m (rifle hits on raiders: 90 % of German hits; median hit
range 3.4 m). In two seeds the British throw 29 bombs and the Germans 34, though each squad
carries 48 (throwers and carriers 10 each): the clearing roster makes the two first men of the
squad (the bayonet men, 2 bombs each) the only throwers; the throwers and carriers follow in
file with 40 bombs and throw almost none. When the pair's four are gone the party "bounds with
fire alone".

## 2. Common causes, as rules a section leader would know

| Rule (any army after 1915) | What the code did | State |
|---|---|---|
| Fire and movement: the half that is down fires on the enemy's position while the other half rushes | only the base team (gun crews, scouts) fires at the objective; the covering half of the manoeuvre element fires only at an enemy in plain view (`area_target`) | **missing** (Omaha: 19 rounds in 20 min) |
| Grenades first into a trench bay, thrown by the throwers behind the leading men | only the lead pair throws; the men carrying the grenades follow in file and never throw (`clear_drill`) | **blocked** (raid: 40 of 48 bombs a squad never in play) |
| No rush without the position suppressed; the assault waits at the assault position for fire superiority | present (squad `assault`: waits for fire superiority or 60 s) | present, but the fire it waits for never comes when the base cannot see the objective and the covering half does not fire |
| The base of fire lifts or shifts at the last moment | present (`call_shift` at the lip, 12 m) | present |
| A defender whose trench is entered and bombed gives ground or gives up | present (`give_up`, STRESS_ENEMY_CLOSE_RATE, STRESS_ASSAULTED_RATE) | present; works when the bombing comes (Brécourt seed 1: 8 prisoners) |
| The attacker does not stop in the open | the bounds aim straight at the objective; a bound whose end lies in a marked minefield is not made, and the man stays where he is | **defect** at Omaha (geometry of the fold); not addressed here |

## 3. Changes and their first results

(One row per change; first result kept; never deleted.)

| # | Change | brecourt | omaha | raid-1916 | other bands |
|---|---|---|---|---|---|
| 0 | none: HEAD 1743a53, `validate --only`, 8 runs (seeds 1-8) | taken 0.00, US 9.25, German 4.25, ratio 0.46 (0/4) | incapacitated 9.25 (MISS); gap 1.00, mines 0.00, crossed 697 s ok (3/4) | back out 0.62 ok, prisoners 7.0 ok, loss share 0.42 MISS (2/3) | (not run) |
| 1 | Throwers v1 (`individual.rs`): the clearing throw goes to whoever of the pair and the first two in file has the most grenades left (`grenades_left`) | identical to row 0 | identical | back out 0.62, prisoners 6.88, loss 0.44: no throw by a man in file (0 in seed 1) | not run: **dropped**. `grenades_left` estimates every comrade's load as the man's own (Individual::grenade_load), so the 10-bomb thrower believed the 2-bomb pair held 10 and the pair believed the thrower held 2: nobody behind ever had the turn |
| 2 | Covering fire (`individual.rs` `area_target`): in fire and movement every man down covers the rush with fire at the enemy's position (heard reports near the objective, else the objective), not only the base team; on top of row 1 | taken 0.00, US 9.12, German 6.38, ratio 0.70 | incapacitated 10.9 (worse), success 0.25 → 0.12 | back out 0.62 → **0.12** (MISS), loss 0.39 | not run: **dropped**. Breaks the raid's withdrawal and costs Omaha more men: the rule is right (FM 7-10), but here the men come up on a knee to fire over the grass (`fire_up`) and are seen and shot, and at Omaha their bounds still go nowhere (§1.2). A covering half needs a covered fire position first; noted as a candidate, not built |
| 3 | Throwers v2 (`individual.rs` `thrower_grenade`, kept): by turn, not by count. One of the first two men in file behind the lead pair, at his place, throws over the pair into the stretch ahead of its front man when no grenade has been announced into the work ahead for THROWER_WAIT_S (6 s; the second after 12 s); the pair bounds "with fire alone" only after that wait too. Without row 2 | identical to row 0 in all 8 runs: the new throw never happened (not traced why; likely the fight is decided at the entry before a clearing file forms, §1.1) | identical | seed 1: British throws 18 → 25 (carrier No. 10 alone 8), British incapacitated 30 → 26, German 19 → 24, prisoners 8 → 11, but the party was still in at the time limit. 8 runs: back out 0.62 → 0.50 (ok, at the band's edge; one run of 8), prisoners 7.0 → 7.4, loss share 0.42 → 0.41 (MISS) | see §5 (panel) |

## 4. What the three misses have in common, and what is left

What is general: the attack is lost **at close range against men below cover whom the
attackers do not see**, and in each battle the attackers' own means of beating such men (fire
on the position by the half that is down, grenades into the bay) were not in play. Two rules a
section leader of 1916 or 1944 would name were missing or blocked in the code; one is fixed
(throwers), one was tried and is not yet right (covering fire). Neither moves the bands.

The causes that remain are each battle's own, and none is a number:
- **Brécourt: the entry.** Every run is decided in the first bay, 0-10 m from the trench end,
  in the first 20-40 s: the team arrives in a file through one 4 m gate (docs/23 §2), three men
  within 2 m, and meets one SMG at 6-8 m in the same bay, where no grenade may be thrown
  (MIN_THROW_M 8 m) and only the front man has a line of fire. Seed 1, where the Gruppe leader
  fell first, shows the rest of the chain working as the sources tell it (surrenders cascade,
  8 prisoners, the trench rolled to gun 1). What would be general: the first man into a bay
  where an enemy is heard within a few metres throws first from the lip (outside the cut, not
  in the bay: the 8 m rule is for a man in the same open cut), and the men behind deploy along
  the lip rather than file into the bay (tried in docs/23 §2 as "lip men", no significant
  change then; not retried).
- **Omaha: bounds into marked fields.** The fold between the two signed fields is 44 m wide;
  bound points straight at the objective fall in the fields, `engineer::clear_place` turns
  them to the nearest clear point, which for a man already at the field's edge is where he
  lies, so he stands up and lies down every 8 s in view of the crest without moving (2nd Squad's
  assistant leader and a rifleman, 10 minutes each in seed 1). General rule missing: a bound
  goes along the lane (the way the man's route takes, `engineer` turns the route, not the
  point), and a man whose bound would not move him does not get up for it. In `engineer.rs` /
  `individual.rs::bound`; not built for lack of time.
- **Omaha: the base of fire.** The platoon's plan, made at the sea wall, sets 1st Squad's
  support position where it lies, 310 m below the crest; it fires 330 rounds in 3 minutes and
  none after 10. FM 7-10's base of fire displaces to keep the objective under fire; the
  platoon does not re-plan the support position as the assault climbs. `platoon.rs`; not built.
- **raid-1916: the fight in the bays.** Raiders are hit at 0-3 m by German rifles (90 % of
  German hits). Throwers now throw, the Germans still shoot the leading men; this needs the
  trench-fight duel itself looked at (who sees whom at 1-3 m round a traverse; docs/23 §2),
  and the dugouts (not modelled, docs/06) where most of a garrison sat at night.

Bands: none is judged wrong against its source. Brécourt's "US incapacitated 2-8 of 13" and
"German 15-40" stand on docs/03 V2 (4 killed, 2 wounded; ~20 killed and 12 captured, the latter
grade D); Omaha's 0-6 is a platoon's share widened (C116: ~5-6 of ~180 wall to crest); the
raid's 0-0.25 rests on one successful raid (1-2 of ~65) "and heavier losses were common (D)":
it is the loosest of the three, but not shown wrong.

Ledger (docs/28 §6): I11 (throwers, new, general), I12 (covering fire, tried, queued). Rows
I1-I6 (the US/German differences in opening range, react range, base-of-fire distance, flank
gain) were not tried at a common value in this round: the time went to the diagnosis.

## 5. Panel (1944 and 1916, 4 seeds, seeds 1-4)

`tools/panel --rev c7f1270 --only-pack 1944,1916 --runs 4` (24 of 33 bands met) against the same
with row 3 (`--with crates/doctrine/src/individual.rs`, HEAD a7012f2; no crate changed between):
every 1944 scenario identical in every band and rate (Brécourt, Omaha, Lanzerath, La Fière,
Kommerscheidt, Singling, hedgerow, bocage, meeting, counterattack, the drills). raid-1916 only:
attacker incapacitated 23.0 → 22.0, defender 19.8 → 21.0, back out 0.75 → 0.50 (band 0.5-1, at
its edge; one run of four), prisoners 7.0 → 7.75, loss share 0.44 → 0.42 (MISS). 3 band values
moved, no band changed state. Kept as a sourced drill rule that does not fit any band; it does
not fix the raid's losses.
