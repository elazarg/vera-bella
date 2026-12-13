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
| 4 | (I2) §6.1 v1: `clear_place` prefers a clear place reachable straight; a man the mines leave short of a pace does not rise (`engineer.rs`). §6.2 v1: the base displaces behind the squads that have left it behind (`platoon.rs`). 8 runs, HEAD 27b3d90 | (not run) | incapacitated 9.25 -> 8.75 (MISS), success 0.25 -> 0.25, mines 0 -> 0.12; seed 1 traced: base still at the sea wall, the two squads still at the field's edge (both rules missed their case, §6.1-6.2) | (not run) | — |
| 5 | rows 4 + §6.3 bomb the bay before entering (`individual.rs`, `squad.rs`) | taken 0.00, US 9.25 -> 9.00, German 4.25 -> 9.88, ratio 0.46 -> 1.10 (0/4) | as row 4 | back out 0.50 -> **0.12** (MISS), prisoners 7.4 -> 9.1, loss 0.41 -> 0.36: stragglers, §6.4 | — |
| 6 | rows 5 with §6.1 v2 (`reachable_place` when `mine_route` halts), §6.2 v2 (a place with a line of fire through grass), §6.4 (withdrawing with the leader lost) | as row 5 | success 0.25 -> **0.75**, incapacitated 9.25 -> 9.62 (MISS), mines 0, half on the bluff 697 -> 819 s | back out 0.62 ok, prisoners 9.1, loss 0.36 (MISS) | hedgerow identical to HEAD; drill-mine-lane bands ok |
| 7 | row 6, panel (4 seeds, `docs/panel` style, against baseline-c7f1270): kept | German 6.75 -> 9.75, ratio 0.79 -> 1.11, US 8.50 -> 8.75 (0/4) | success 0.25 -> 0.75, incapacitated 9.00 -> 9.25 (3/4) | back out 0.75 -> 0.50 ok, prisoners 7.0 -> 8.25, loss 0.44 -> 0.38 (2/3) | 0 band status changes; hedgerow, bocage, lanzerath, meeting, counterattack, approach and the drills identical; la-fiere attacker incapacitated 6.8 -> 8.8, kommerscheidt defender 71.0 -> 67.8 (HEAD runs, the rest of the diff is other agents' commits since c7f1270); drill-mine-lane success 1.0 -> 0.5 (no band) |
| 8 | row 7 + §6.5 covering fire lying where he is (I12, reduced) | German 9.75 -> 9.00, US 8.75 -> 8.50 | success 0.75 -> 0.25, incapacitated 9.25 -> **12.25** | loss 0.38 -> 0.40 | lanzerath attacker/defender losses 8.0 -> 4.1 (band 4-100, at its edge); singling 4/7 -> 6/7 (two tank-battle bands, not explained). **Dropped**: a man firing lying in the grass is still found and shot (his reports and flashes place him); the rule needs a fire position with cover, not only a line of fire |
| 9 | `friend_vehicle_in_line` (§6.7, for E3), 8 runs against HEAD | — | — | — | singling, kommerscheidt, la-fiere, flers-d1-1916 (wip): no band changes state; US men incapacitated at Singling 16.5 -> 17.25, KOYLI bombers hit 17.5 -> 16.9, La Fière attackers 8.4 -> 7.0: noise-sized. Kept |
| 10 | §6.8: the German 1944 infantry keys at the US value (`support_standoff_m` 400 -> 250, `squad_frontage_m` 60 -> 70, `base_displace_m` 80 -> 100, `react_range_m` 400 -> 300, company `flank_gain` 0.5 -> 0.7); panel 1944, 4 runs, against the same revision without it (3aa813d) | German 9.75 -> 11.0, US 8.75 -> 8.0 | success 0.75 -> 0.50, incapacitated 9.25 -> 10.75 (MISS before and after) | — | 1 band status change (Singling share lost to infantry AT MISS -> ok); bocage attackers 9.2 -> 15.0, meeting 1.8 -> 3.8, la-fiere defenders 32.2 -> 27.0, lanzerath ratio 8.0 -> 8.85; nothing out of plausibility. Kept |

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

## 6. Round two (agent I2): the rules, stated before they were built

Traced first at HEAD 0ef7234 (`rb trace`, `rb probe`, replays decoded per person; scripts in
`~/.cache/rb-agents/I2/`), each rule then built as a general mechanism in the shared doctrine
(no key, no per-battle switch).

### 6.1 A bound that goes nowhere (Omaha) — `engineer.rs`

**Found.** 2nd Squad's assault objective is (146, 379), west of the crest, beyond the west
signed field (x 40-178, y 250-310). Its men climb the fold and end against the field's east
edge at x 178-179. A bound from (179, 291) toward the objective ends at about (176, 309), inside
the field; `clear_place` turns it to the nearest clear point in rings round that end, which is
just over the field's NE corner (176.5, 310.6), and the straight way to it cuts the corner.
`mine_route` then finds no way round (its candidates go to the corner on his side *and then* to
the field's end, or to both corners, never to the near corner alone), and halts him 3 m short
of the first mined point: where he lies. He rises for the rush and lies down for the cover every
4 s for ten minutes (seed 1: the assistant squad leader 18 and the 3rd Squad's leader 29, at
(179, 292) from 13 min to the end).

**Rule.** A bound is a way, not a point: when the straight way to the bound's end crosses
ground he believes mined and neither a lane nor a way round the field's end serves
(`mine_route` would halt him), he goes to the nearest place to that end he can reach in a
straight line without crossing it (`reachable_place`; the corner is passed by going up beside the
field to its end). (A first version put the preference into `clear_place`, which runs only when
the bound's end is itself in the field: in the run traced the end lay 0.7 m past the field's
north edge, so it never applied; seed 1 identical.) A man whose
bound the mines shorten to less than a pace (MIN_STEP_M 1.5 m) stays down: he does not stand
up for a rush that ends where he lies. (Grade C for the rule: a section commander does not
order a rush into a marked field nor stand his men up for nothing; FM 7-10 (1944) and FM 21-100
(1941) on rushes from cover to cover; grade D for 1.5 m.) The near-corner candidate missing from
`rb_core::engineering::mine_route` is a defect in crates/core, not fixed here (not my file):
request below.

Not built: a section whose way is closed reporting so to its platoon leader (`Reply::Unable` or
a report "held up at X"), so that he re-plans; with the two rules above the case did not recur
in the traces looked at.

### 6.2 The base of fire left behind (Omaha) — `platoon.rs`

**Found.** `displace_base` (FM 7-10 (1942, 1944): the support moves forward by bounds when the
assault carries the fight beyond its effective support) already existed, but it moved the base
only once *every* assault squad leader the platoon leader can place is `base_displace_m` (US
100 m) nearer the objective than the base, and put it behind the *rearmost*. The wire team is
one of the platoon's assault elements; its leader stays at the road (202, 96), holding his
breach order, for the whole run, 254 m from the crest. So after one displacement at 2:28 the
base at the sea wall (220, 41), 310 m from the crest, is never ordered on (seed 1: it fires 330
rounds in the first 3 minutes and none after 10 while two squads lie 35-60 m below the pits).

**Rule.** The base supports the assault that has gone forward: only the squads that have left
it behind (`base_displace_m` nearer the objective than the base) count, and the new position is
behind the rearmost of *those*. A squad still level with the base, or one holding elsewhere, does
not freeze it. FM 7-10 (1944) and, for the German Gruppe, the MG following the Schützen from
position to position (H.Dv. 130/2a, 1941): the base keeps the objective under fire from where
it can; grade C. No new number.

**Found next** (the same seed with the rule): the base was still not moved. Every candidate
place had to *see* the objective from a lying or kneeling eye, and in the 0.8 m grass of the bluff
none on the slope does (the transmittance of 50-100 m of grass is near zero), so each attempt
found nothing. **Rule, second part:** failing a place that sees the objective, one with a line of
fire to it that only grass or smoke hides (no ground or wall between) is taken: fire through
concealment at the known or suspected position is still support (FM 7-10, 1944; grade C).

### 6.3 The entry: bomb the bay before entering (Brécourt, raid-1916) — `individual.rs`, `squad.rs`

**Found** (Brécourt seed 2, trace and replay): the entry grenade is thrown 8-25 m out at the
trench end (1:06) and bursts 16 s before the team goes in, 5-8 m short of the Gruppe leader; the
leader and his men then run into the cut one after another through the gate (1:22-1:23, "final
assault: into the trench"); from 1:27 he fires on them from 6-8 m along the bay; in the cut with
him no grenade may be thrown (MIN_THROW_M 8 m), and only the front man can fire. docs/23 §2 tried
"lip men" (two men abreast along the lip) and "grenade, then rush" (no assault-fire pauses until
6 s after the entry burst, 20 m out): neither was the drill at the lip itself.

**Rule** (`Individual::bomb_before_entry`, called by the leader in the final assault and by
each man of the assault where he would step into the cut). Do not enter a bay that has not been
bombed. At the lip (the step into the cut within LIP_NEAR_M 3 m), a man throws a grenade from
outside the cut into the stretch he is going into (at the enemy placed there, else
LIP_THROW_IN_M 6 m along the work in the direction of the clearing, CUT_MIN_THROW_M 3 m at least,
the walls of the cut take the fragments) unless one has been announced into that stretch; he
and the men at the lip lie down outside the cut until it has burst and go in on the burst; a
man with no grenade waits LIP_WAIT_S (8 s) for a comrade's, then goes in. Sources: [SS-Bombers]
(1916) and SS 143 (1917): bays are bombed before they are entered; FM 21-100 (1941) and FM 7-10
(1944), the assault of a trench: grenades in, then in on the burst; Winters (2006) at Brécourt:
grenades first at each gun position. Grade C for the drill, D for 3 m, 6 m, 8 s, 15 m.

### 6.4 Withdrawing with the leader lost (raid-1916) — `individual.rs`

**Found** (raid-1916 with §6.1-6.3, 4 seeds traced): the party did better in the trench (8 runs:
raiders incapacitated 21.1 -> 18.6, Germans 19.9 -> 23.6, prisoners 7.4 -> 9.1) but was back out
in 1 run of 8 instead of 4: at the time limit, men of squads whose leaders were already back in
their own trench (210, 44) lay 100-160 m out, 70-110 m from the objective, "keeping place and
interval in formation" on the last place they had seen their leader in the dark; the raid is
over only when no able raider is within 120 m of the objective. More men alive, more men
stranded: a defect in the withdrawal, not in the entry.

**Rule.** A man withdrawing who has lost his leader (not seen for LEADER_LOST_S 60 s, or seen
down or hit) goes back to the place the withdrawal order names on his own, instead of keeping
station on a stale mark. The raid's briefing: "a man who has not heard [the whistle] goes back
by his watch"; FM 7-10 (1944), the withdrawal: every man knows the route and the assembly area;
grade C, 60 s grade D.

### 6.5 Covering fire by the half that is down, lying where it is (I12) — tried, dropped (§3 row 8)

**Rule as built** (a reduced form of the brief's): in fire and movement the half that is down
fires on the enemy's known or suspected position (the heard reports near the objective, else the
objective: `area_target`), but only lying where it went down with a line of fire from the ground;
a man who would have to come up on a knee to clear the grass or a fold stays down and silent.
Not built: picking a covered fire position within a few metres (a spot with cover from the
objective *and* a line to it needs a search like `cover_near` that also tests the line of fire;
the bound's 4 s halves leave no time to move to it without changing the rhythm of the rushes).
FM 7-10 (1944): the part not moving fires on the known or suspected position; grade C.

### 6.6 The duel in the bays (raid-1916), a diagnosis

raid-1916 seed 1 at HEAD (replay, `hits.py`): 26 raiders were put down; 14 of them in the
trench by German rifles at 3.5 m or less, 5 in the trench by German rifles further off, 7 in no
man's land (5 rifle, 2 MG). Of the 66 German hits on raiders (34 at 3.5 m or less), 28 came from
German riflemen already wounded and still firing; at 3.5 m or less the shooters were standing
(17) or crouched (16), the raiders crouched in the cut. The raiders' hits at close range outnumber the
Germans' several times over (fragment hits are counted one by one), and most of them fall on
men already wounded or down: the fight in the bays is not one-sided in hits, it is one-sided in
whom the hits put out of action. What decides who sees whom first round a traverse at 1-3 m is in
rb-senses (detection at arm's length in the dark, the man round the corner) and rb-sim (who may
fire at a man who appears 1 m off): not in this agent's files; a request below.

**Dugouts.** Not modelled (docs/06). Where a dugout would live: a `[[map.dugout]]` (an
excavation under the parados of a bay, with its entrance and depth: a man inside is out of
sight and out of fire, and comes out at the stand-to after a delay), its effects in rb-sim
(protection; a grenade or a P-bomb thrown down the entrance; men inside give up when bombed),
and a doctrine rule (the garrison shelters in it under bombardment and mans the fire step when
the barrage lifts, which is the race the raid is about: SS 143's "get in before they come up").
Which battles need it: raid-1916 (most of a front-line garrison sat in deep dugouts by night),
Flers-Courcelette (E3), any 1916-1918 trench attack, and in 1944 the bunkers of the Atlantic
Wall (Omaha's WN strongpoints) and Brécourt's gun crews' shelters.

### 6.7 Notes for other work

- **Station keeping in a file** (for S1/E6, docs/32 §6 item 8): a man in `Mode::Follow` keeps
  station on his *unit leader's believed position*, not on the man ahead:
  `Individual::follow` (crates/doctrine/src/individual.rs), the `_ =>` arm, `to_world(lp,
  heading, formation_offset(f, k, kept))` with `lp = sit.leader`; the leader's mark goes stale
  when he is out of sight and the whole file stops on it. The withdrawal case of the same defect
  is §6.4 (`leader_lost`); keeping touch with the man ahead is the general fix and is not built.
- **A friendly vehicle in the line of fire** (E3, docs/33 §5 item 12): `friend_in_line` now also
  counts a friendly vehicle believed (seen in the last 30 s) within 2.5 m of the line, short of
  the aim point (`friend_vehicle_in_line`); §3 row 9. Whether it stops the bullets into the
  Mark I was not counted here (E3's measure).
- **An attacking section whose next cover is further than a bound under fire** (G2's
  lanzerath-real, docs/34): the same family as §6.1 and §6.5; not built here.
- **Brécourt as a test** (docs/38, docs/39, coordinator 2026-12-11): the scenario contradicts
  the sources in layout (the base of fire and the open field on the wrong side, a second MG 42
  missing, artillerymen rather than an infantry Gruppe, too many guns too fast; US incapacitated
  band now 1-5). Its numbers here are read as a test of the entry drill and the grenades at a
  trench, not as a band target. Held-out checks from docs/38 §8 not yet run against these rules:
  Omaha's 5-10 minute halt at the gap, Petite Douve's withdrawal at 20 minutes, Lanzerath's
  three repulsed assaults.

### 6.8 The suspect German 1944 infantry numbers at the common value (ledger I1-I5)

`support_standoff_m`, `squad_frontage_m`, `base_displace_m`, `react_range_m` and the company's
`flank_gain` differed between the US and German 1944 doctrine with no source for the difference
("estimate" on both sides; H.Dv. 300 puts envelopment no lower than FM 100-5 does, so a lower
German `flank_gain` has no support either). Set to the US values (deleted from german.toml, which
inherits them) and run on the 1944 panel against the same revision without the change (§3 row
10): no band left its state for the worse, one Singling band entered, the rates moved by amounts
of the size four seeds give. Kept as one value: rows I1-I5 are now general for 1944. The 1916
and 1973 values (I1 1916 200/300, I2 1916 150) were not tried. `open_range_m.rifle` (I6) was
not touched: "riflemen hold their fire and let the MG lead" is H.Dv. 130/2a doctrine, a
candidate sourced difference once the text is checked.

## 7. Round three (agent I3): the mine lane, the near corner, the open field, keeping touch

Traced at HEAD 223d1aa-bdd242c (`rb run --log`, `rb replay` decoded per person, `rb trace`;
scripts in `~/.cache/rb-agents/I3/scripts/`). Each rule general, no key, no per-battle switch.

### 7.1 drill-mine-lane: success 1.0 -> 0.5 after 914f6be (I2's `MIN_STEP_M`), explained and fixed — `engineer.rs`

**Found** (seed 1, replays at 914f6be~1 and 223d1aa): the lane is swept at the same time in both
(1149 s mean, 4 runs; seed 1 1193 s), but at 223d1aa the squad leader, halted 3 m short of the
field at (99, 142), never steps into the lane: its mouth (100, 143.3) is 1.2-1.7 m from him, the
`MIN_STEP_M` rule ("a move the mines leave shorter than a pace is not made") takes the step to the
mouth for a move cut short, drops it, and he stays where he is to the time limit, his squad on him
(seeds 1 and 3: time limit at 1800 s). The rule was meant for a bound the mines *shorten* (a halt
short of the field, or I2's nearest reachable place), not for a waypoint of a way that goes on.

**Rule.** A step the mines cut short to less than a pace is not made; a short step onto a lane's
mouth or round a field's corner (`MineRoute::Through`, `Around`) is the way on and is made. Grade
C (FM 5-31, 1943: the squad goes through the lane the engineers mark), no new number.
Result (4 runs, seeds 1-4): success 0.5 -> 1.0, lane 1149 s both, mine casualties 0 both.

**A band to watch it?** Yes: `drill-mine-lane` success (the squad through and at rest) has no band,
so two runs of four at a time limit went unflagged. Proposed (not added: the drill's outcome is set
by the drill's own design, "a drill without enemy: the squad goes through the lane", grade T):
`attacker_wins` 0.75-1.0 for drill-mine-lane, source "training-field drill: the squad passes the
lane its engineer has swept (docs/20 §6)", grade T. For the coordinator to add with the panel's
drill bands (it is a regression guard, not a calibration band).

raid-1916 "party back out" at the band's edge (0.75 -> 0.50 on 4 runs, 0.62 on 8) is not the same
defect: the raid has wire but no mine marks, so `MIN_STEP_M` applied only to the wire halt. Its
cause is I2's §6.4 (stragglers); see §7.6 for the panel's value with these rules.

### 7.2 `mine_route`: the way round by the near corner alone (I2's request 1) — `rb_core::engineering`

The ways round a believed mined strip went to a point ROUND_END_M (8 m) past its end on its axis,
by the corner on his side and then that point, or by both corners; never by the near corner alone,
so a man beside the end of a field whose goal lay just past its far side (Omaha's fold, seed 1:
from (179, 291) to (176.5, 310.6), the west field's NE corner between) had every way over 1.6 times
the straight one and was halted. **Added:** the corner of the strip's end on his side, CORNER_M
(2 m, grade D) clear of the marked edge both ways, then straight on (unit test with the Omaha
geometry: `Around((180, 312))`, 24.8 m against 19.8 m straight). Vehicles use the same route
(`mine_route_by`).

**Is `reachable_place` still needed?** It is kept: the near corner covers the case it was built on,
but `reachable_place` is the fallback when no way round is short enough (a long field, the goal
deep behind it), where the bound now ends at the nearest place reachable straight instead of a halt
3 m short. Not measured separately (the queue's wait made each variant an hour): omaha-dog-white
with both is in the panel (§7.6).

### 7.3 Open ground under fire (lanzerath-real) — `squad.rs`, `company.rs`, `platoon.rs`

**Found** (seed 1 at 223d1aa, replay decoded per Gruppe; `scripts/lz.py`, `scripts/hitr.py`). The
picture of docs/34 §6.3 (the assault goes to ground at the shoulder 300 m out and stays) is no
longer what happens after I2's rules: the Gruppen do cross the field by fire and movement, and
the first hits on Germans have a median range of 192 m (11 % within 91 m; 38 men hit in 30 min).
Two defects stop them short, neither a number:
1. **The company commander pulled the attack back 55 s after it went in.** He judges the attack
   from the moment he gave his orders (`Wave::since`, `improved_at`); his platoons first spent
   ~225 s moving sideways to their attack positions (the platoon plan's staging, unknown to him),
   in which the front he saw did not close, and at 295 s "no ground gained for 2 x stall_s" made
   him reorganise: Rally orders by runner, the Gruppen turned back from the field (the successor
   of a fallen Gruppenführer adopted "Rally at (588, 316)" at 622 s and led his men back).
2. **The Gruppenführer crossed the field alone.** He rushed every other 4 s phase as his men did,
   but from in front: his riflemen, who took the "Advance!" a few seconds later and lost time to
   the reflex "under fire: getting down", lay 25-80 m behind him; he was hit 110 m from the line
   (10:05, MG at 105 m), and his men, strung out 170-200 m out, stopped there.

**Rules.**
- *The attack is judged from when it goes in* (`company.rs`): a platoon leader reports
  `Report::InPosition` up when he releases his assault (`platoon.rs`, `release_and_shift`); the
  commander's stall and overdue clocks start at the first such report from an attacking platoon,
  or, with none, after first_look_s + 2 x stall_s (the old overdue limit, no new number). H.Dv.
  300 and FM 7-10 (1944): the attack is launched from the line of departure; the time to reach it
  is not time the attack has stalled. Grade C.
- *The leader rushes with his men, not ahead of them* (`squad.rs`, Bounding): with the middle of
  the riflemen he can place more than LEAD_GAP_M (36 m, two rushes; grade D) behind him toward the
  objective, he stays down, fires and calls them on ("Advance!" is repeated as before) until they
  come up. FM 7-10 (1944) and FM 21-100 (1941): the squad advances by rushes from fire position to
  fire position under its leader's control; H.Dv. 130/2a: the Gruppenführer leads the Schützen
  forward by bounds. Grade C.
- What the brief also asked, and what already existed: the half that is down fires (I2's covering
  fire is still off, I12); the rushes go from where the man is (`bound`, 18 m); a Gruppe pinned
  is reported (`Report::Pinned`, squad `bookkeeping`), the platoon leader shifts the base of fire
  onto what holds it and pushes the other squads on (`on_pinned`), and passes it up; the company
  commits the reserve or reorganises and renews (`judge`). The new report (`InPosition`) is the
  "one use" built here. Not built: a Gruppenführer who judges he cannot advance (`Reply::Unable`
  to the assault order) and a platoon that shifts the attack to another approach on it.

**Result, seed 1** (replay at bdd242c + these files): the commander reorganises at 747 s instead
of 295 s and renews the attack at 1139 s (a second assault); German first-hit median range 192 ->
166 m, share within 91 m 0.11 -> 0.22; six men of FJ Zug 2 reach the US line at 15 min (hits at
2-26 m), the assault is repulsed there; DefenderHeld both; Germans hit 38 -> 36.

### 7.4 Keeping touch in a file (docs/32 §6 item 8) — `individual.rs`, `squad.rs`

**Rule** (`Individual::touch_station`, `rear_lost`; the `_` arm of `follow`):
- With his unit leader out of touch (not seen or heard for TOUCH_S, 6 s, grade D), a man keeps
  station on the man he dresses on, as he perceives him: of the men before him in the order of
  march (the unit's roll, the scouts out ahead left out, men he believes down left out), the one
  whose formation place is nearest his own (the man ahead in a file; ahead in his own file of a
  column; the next inward in a line or wedge; the leader for the first). In a file he follows that
  man's trail at his interval; in another formation he keeps his place relative to him.
- Having lost that man too, he closes up to where he last perceived him, then halts there (kneeling).
- Once he has had to close up to regain him, he keeps him at the distance he regained him at
  (0.8 of it, at least MIN_SPACING_M): the interval shortens with the distance a man can perceive,
  by night, in jungle, in smoke, from perception alone (no light parameter is read).
- On the move in a file or a column, out of the fight (no fire in the last 30 s), a man (the
  leader too, `squad.rs` Move) whose follower (the man who dresses on him) has been out of touch
  for TOUCH_S, and whom he does not believe down, halts for him, at most TOUCH_WAIT_S (60 s, as
  LAG_WAIT_S) at a time; the halts carry up the file to the leader, as "halt, lost touch" was
  passed forward.
- Sources: FM 21-75 (1944), night movement and patrols: each man keeps the man ahead in sight,
  contact is kept from front to rear, the file closes up as visibility falls; FM 31-20 (1944) and
  FM 72-20 (1944) on jungle trails: touch is kept man to man, the column halts when touch is lost.
  Grade C for the rule (wording not checked on the page), D for the numbers.
- Identical where the leader is in touch: the rule reads nothing while he is perceived; a man
  waiting for the man behind needs a march (Move) in file or column with no fire.

**Measure** (`rb friend-track --every 60`, seeds 1-2; before 223d1aa, after bdd242c + files):

| | before (day / dusk / night) | after (day / dusk / night) |
|---|---|---|
| groups (chain 20 m) at 1 / 3 / 5 min | [12, 4] / [12, 4] / [12, 4] (night: [16]/[11, 5]/[11, 4, 1]) | [16] / [16] / [16] in all three lights |
| patrol length at 1 / 3 / 5 min, m | 113 / 173 / 237 (night 91 / 150 / 217) | 113 / 121 / 124 (night 75 / 80 / 82) |
| fresh marks per man at 3 min (of 15) | 4.5 (night 4.5) | 3.8 (night 5.4) |
| mean error of all marks at 5 min, m | 35 (night 41) | 102 (night 84) |
| the lieutenant knew of the enemy after the first man (day, seed 1) | 58 s | 58 s |
| night: contact | none | none |

Read: the patrol stays one body in every light (it lost 4-5 men at the head before, its whole
body of 11-12 by 1 min); at night the file closes to ~5 m a man by itself (82 m for 16 men against
217 m), the interval the data had to set at 2 m (ledger J4) now comes from perception. The patrol
moves at the pace of the man who regains touch: 124 m long, the head ~0.5 m/s against 0.8 before.
The mean error of *all* marks rises (35 -> 102 m by day) because the men out of earshot now walk
on while their comrades' marks of them stay where they were last perceived: a man holds fresh
marks only of the 4-5 men within 20 m (FRIEND_HEAR_M), as before. That is what S1's sound of a man
moving would change.

**What I would take from S1** (rb-senses, `HEAR_MOVE`): (1) a `SawFriend`-like refresh with a
bearing error for a comrade heard moving beyond FRIEND_HEAR_M (the file keeps touch by ear at
night, and `in_touch` would read it with no change here); (2) the hearing range from the man's
pace and the going, so that a file at the walk in brush keeps touch at a shorter interval than on
a track (the interval rule above already reads whatever range perception gives); (3) a voice
percept for a low call ("halt", "pass it on"), so that the word is passed forward explicitly rather
than by the halts carrying up the file. None of these needs a change in the doctrine beyond
reading the percepts.

**Lanzerath, 8 runs each** (`validate --only`, seeds 1-8; base cb6c1e2, with = bdd242c + these
files; the two bases differ only in other agents' non-doctrine commits):

| | lanzerath-real base -> with | lanzerath base -> with |
|---|---|---|
| frontal assaults fail (0.8-1) | 1.00 -> 1.00 ok | 1.00 -> 1.00 ok |
| attacker / defender losses (4-100) | 11.2 -> 8.0 ok | 8.9 -> 5.4 ok |
| German incapacitated | 21.0 -> 20.9 | 31.2 -> 33.0 |
| US incapacitated (of 18) | 1.9 -> 2.6 | 3.5 -> 6.1 |
| hits under 183 m | 0.37 -> 0.35 | 0.71 -> 0.76 |

Read: the attack goes on longer and comes closer, and the defenders pay for it (on the original
ground US 3.5 -> 6.1 of 18; MIPB: one man wounded before the dusk flank move, docs/38 §3.3): the
ratio falls toward the band's floor. The bands still pass; the US losses are the sign to watch
(no absolute band exists; docs/38 says why). On the real ground the share of hits under 183 m did
not rise over 8 runs although seed 1's first-hit range fell: the assaults' arrival is not yet the
sources' "charging straight up the hill"; what holds them is now the men's fear on the open slope
(pinned and falling back after the leader falls), not the commander's clock.

### 7.5 Held-out quantities (docs/38 §8) as bands

None added, for these reasons (a band is added with its source at HEAD's value, never fitted; here
no metric exists and none is an hour's work in my files):
- **Petite Douve: the party withdrawing at about 20 minutes.** Not a held-out check in raid-1916:
  the scenario's timetable orders the withdrawal at 1140-1200 s (data/eras/1916/scenarios/
  raid-1916.toml), so the time is an input. A held-out version needs the withdrawal on the raid
  commander's judgement (prisoners taken, the bays cleared), not on the clock.
- **Omaha: off the sea wall by a stated time with a 5-10 minute halt at the gap.** Needs the time
  of the first man through the gap after it is blown (`EngStats` has `first_gap_s` and
  `half_crossed_s`, no first crossing); the stat is computed in the kernel's engineering
  (crates/sim/src/kernel/engineering.rs, P2's file). Request: `first_through_s` beside
  `half_crossed_s`; then a band "gap to first through" 300-600 s (Omaha Beachhead p. 61, B) and
  "off the wall" from the scenario's 0750 start.
- **Lanzerath: the number of separate assaults repulsed** (MIPB: three). The company commander
  counts his waves (`company::Commander::attacks`), but nothing carries them out of the doctrine
  into the run's statistics. Request: an outcome stat "attack waves launched" (the kernel would
  read it from an event the commander emits; rb-sim, not mine); with it a band 2-4 on lanzerath
  and lanzerath-real (MIPB 1996, C). Seed 1 with these rules shows two waves in 30 min (the run
  covers half an hour of a day-long fight).

### 7.6 Panel

`tools/panel run --rev 6d4793b --only-pack 1944,1916,1973 --runs 4` (6d4793b = these rules; base
73fb4a4, the same packs; between them only these files and other agents' export and inheritance
code). The fingerprint first: maida-1806 and quatre-bras-1815 seed 1 with and without the rules
IDENTICAL (2 of 2), so the Napoleonic pack was left out. Bands met 28 -> 27 of 38 (the same
against docs/panel/baseline-223d1aa-no-napoleonic.json):

| scenario | band change | other moves |
|---|---|---|
| lanzerath | **attacker/defender losses 8.85 -> 3.32, band 4-100: lost** | US incapacitated 3.2 -> 9.2 of 18; German 28.8 -> 30.8 |
| drill-mine-lane | success 0.50 -> 1.00 (band 2/2 both) | |
| raid-1916 | party back out 0.50 -> 1.00 (band edge 0.5 now cleared) | raiders hurt 0.38 -> 0.54 (band 0-0.25, missed before too); prisoners 8.25 -> 4.75 |
| omaha-dog-white | none | platoon incapacitated 10.75 -> 13.75 (band 0-6, missed before too); half at the bluff 989 -> 766 s |
| la-fiere, brecourt, singling, kommerscheidt, counterattack, bocage, hedgerow, meeting | none | small moves (la-fiere German incap 7 -> 12) |

The lost band is the one to read: on the original Lanzerath ground the German assault now presses
home (the company no longer pulls back while its platoons are still moving up, and the
Gruppenführer stays with his men), and the US platoon loses about half its men in 4 runs (8 runs
at bdd242c gave 6.1 and a ratio of 5.4, §7.3 table: the seeds 1-4 are the worse half). MIPB has
one man wounded before the dusk flank move. What the sources say stopped the assaults (the
Fallschirmjäger going to ground in the open under the platoon's fire, docs/38 §3.3) is not what
stops them here; it needs the section that cannot advance and says so (docs/42 §6: triggers, not
a loss share) before the company renews. Until then the band is lost with these rules: the
coordinator's call whether to keep the rules (drill-mine-lane and raid-1916 gain, the patrol keeps
together) or to take back the company rule (I22) alone, which is what presses the attack on.

The two drill friend-tracks (seed 1, base 73fb4a4 -> with): **march and approach identical**
through 30 min (the leader in sight throughout, as intended). **drill-dawn-patrol** (a squad in
file at the end of a dark night, the light coming up over 15 min) moves, and not for the better:
groups at 5 min [5, 3, 2, 1, 1] -> [3, 2, 2, 1, 1, 1, 1, 1], length 498 -> 507 m (the squad was
strung over 500 m before too). The halt for the man behind and the close-up to a stale mark break
a file whose men see each other only at a few metres into pieces that each wait. Not explained
yet; the first thing to look at next (a replay of seed 1 at 1-5 min).

### 7.7 Tasks not done

- **Task 4, the covering half's fire position (I12):** not tried a third time (no time left after
  tasks 0-3 in a queue running 100+ jobs deep). The two tries and their reasons stand (§3 rows 2
  and 8).
- **Task 6, the suspect 1916 and 1973 infantry numbers:** 1973 (israel, syria by `parent`) already
  holds the 1944 US values for every key of rows I1-I5. 1916: `support_standoff_m` 150, 
  `squad_frontage_m` 50, `react_range_m` british 200 / german 300 differ from the general values
  (250, 70, 300) with "estimate" sources (the 150 m names its reason, a Lewis gun of a covering party
  in no man's land, which is a raid's geometry, not a source). Not set: data/eras/1916/doctrine/
  british.toml holds P2's uncommitted tank table, and a panel of the change alone was not
  affordable in the time left. Left as suspect in I1-I3.

### 7.8 What remains

- Dugouts (§6.6): unchanged, the largest gap for raid-1916 and any 1916 trench attack.
- The trench duel at 1-3 m (§6.6): rb-senses and rb-sim.
- Evacuation of casualties: E7's.
- A Gruppenführer's "cannot advance" (`Reply::Unable` to the assault) and the platoon shifting the
  attack on it: the report and its use beyond `Pinned` and `InPosition`.
- The rest of the open field: the defenders' fire is what stops the Germans now; whether the men's
  fear stops them where the sources have them fall (within ~100 yd) is the next question, read
  through the US losses band that does not exist.

### 7.9 Rifle opening ranges from the sources (B2, docs/42 §10): tried, not set

B2 found no source for the German riflemen's 200 m; H.Dv. 130/2a para 282 has fire open on the
Gruppenführer's order, its examples at Visier 400-450; FM 7-10 (1942) para 76a has the defence
open "within effective rifle range (500 yards)". Tried `open_range_m.rifle` = [300, 457] for both
sides of 1944 (attacking kept at 300 m: no source read for it). `validate --runs 4` seeds 1-4 at
01123f7, without -> with:

| scenario | band moved | other |
|---|---|---|
| lanzerath | frontal assaults fail 1.00 -> **0.75 (0.8-1: lost)**; ratio 3.3 (miss) -> 4.6 (ok) | German incap 30.8 -> 35.8, US 9.2 -> 7.8 |
| omaha-dog-white | platoon incapacitated wall to crest 13.75 (miss) -> **5.0 (0-6: gained)** | half at the bluff foot 766 -> 1049 s; attacker success 0.25 -> 0.75 |
| hedgerow, bocage, la-fiere, kommerscheidt | none | hedgerow US incap 10.5 -> 7.8 |

A band is lost, so the old values stay (ledger I23, suspect). That a longer defending range lets
one attack in four take Lanzerath is itself the finding: the defenders opening earlier spend
their fire on men going to ground at long range and are short of it when the assault comes; worth
a replay before the values are set. Note also lanzerath's ratio 3.3 at 01123f7 on seeds 1-4 (with
§7.1-7.3's rules): under the band's floor 4, where 8 runs gave 5.4 (§7.3); the panel (§7.6) says
more.

## 8. Round four (agent I4): the checked section, the base of fire, keeping touch

Code: 847f256 (`squad.rs`, `platoon.rs`, `company.rs`, `individual.rs`); tests 7560d29.

### 8.0 The three failing clearing-drill tests

`clearing_drill_*` in `tests.rs` failed since af929be (12-10, "Brécourt trench clearing ... ASL last
in the roster"): `clear_roster` now puts the assistant squad leader last, so persons 11/12/13 of the
tests' squad were no longer the lead pair and the first of the file. The code is right (the ASL
brings up the rear, FM 7-10); the tests were stale. Fixed in the tests (persons 12, 13, 14).

### 8.1 A section that cannot advance says so (the "checked" rule)

Rule (grade C; FM 7-10 (1944) on the rifle squad in the attack: the leader who cannot advance
reports it and builds up fire; H.Dv. 130/2a: "Liegenbleiben" under fire is reported and fire won
before the next bound; HERO 1988 and Clark 1954 via docs/42 §6: an attack under effective fire
stops in place within a few rushes, it does not go on by inches):

1. The squad leader judges his rushes a cycle (two bounds, `2 x BOUND_S`) at a time, from what he
   perceives: the squad's front (median distance to the objective of himself and the men he
   places), the men he knows were hit, the men he sees pinned.
2. A cycle under fire fails if it cost a man, or gained less than `CHECK_GAIN_M` (6 m, D) with half
   the squad pinned. `CHECK_CYCLES` (2, D) failed cycles in a row: the section is **checked**
   (`Phase::Checked`): down, returning fire, the advance stopped; `Report::Unable(order id)` to the
   platoon leader by voice if he is in reach (squad.rs `check`).
3. The platoon leader answers by means (platoon.rs `on_unable`): another covered route to the
   objective if the ground offers one (once per squad); else the base of fire onto the nearest
   enemy to the squad and `Advance` to it after `ANSWER_FIRE_S` (60 s, D), the other assault squads
   pushed on. Every assault squad checked within `CHECKED_MEMORY_S` (300 s, D): `Unable` to the
   company.
4. The company counts every attacking platoon unable as the stall (reorganise, then renew by
   another axis or hold: the existing judge, H.Dv. 300).
5. Renewal only on a change: a checked squad goes again on its superior's `Advance` given after the
   check, or when the fire on it has stopped (30 s quiet). Not per pack: the numbers are the same
   for every army (no manual read gives them army by army; a pack may override when one does).

What a checked section reads: fire received (`sit.under_fire`, `fire_recent`), its own hit and
pinned men. A heard-only contact (S1's `Percept::HeardMove`, docs/37 §4) does not check a section
and does not renew one; S1's hearing-on Lanzerath change (defenders 3.2 -> 10.2) is not touched by
this rule either way.

**Events for counting (T2).** No new event kind: a checked section's report is a message, logged
as `MsgReceived` with `reply = unable` from a squad leader (the `SAY ... Report Unable` line of
`run --log`), and the trace reason "checked: down, returning fire, the advance stopped"; going on
is the squad leader's `Advance` shout (reason "advance"). A count of `reply = unable` by echelon
and the time from it to the next `Advance` would give "time halted short and the gap at the halt".

**Kernel/core side.** Nothing is required: `Report::Unable(MsgId)` with the order's id is already a
reply (core c2.rs, `Content`'s reply id, l.185) and is logged. Two requests, not blocking: (a) a
squad leader's report goes up only by voice in reach (beyond it the platoon leader learns of the
check only by what he sees); a runner from squad to platoon would be doctrine, not kernel (not
built); (b) `Pace::Careful` is not wanted by this rule.

Results (8 seeds, `validate --runs 8`, HEAD 1df0920 -> with the rule; v2, before the traverse fix):

| scenario | band | HEAD | with |
|---|---|---|---|
| lanzerath | frontal assaults fail (0.8-1) | 1.00 | 1.00 |
| lanzerath | attacker/defender losses (4-100) | 5.39 | 7.78 |
| lanzerath | US incap in the frontal phase (0-1, held out) | 6.12 MISS | 4.00 MISS |
| lanzerath-real | frontal assaults fail | 1.00 | 1.00 |
| lanzerath-real | losses ratio | 7.95 | 6.45 |
| lanzerath-real | US incap frontal (held out) | 2.62 MISS | 4.12 MISS |

The held-out frontal-phase loss stays missed on both: the US riflemen at Lanzerath were in dug
holes and lost one man before dusk; here the checked sections lie out returning fire, and that
fire hits the defenders (2.6 -> 4.1 on lanzerath-real, 6.1 -> 4.0 on lanzerath: the two move
opposite ways on 8 seeds, so the rule is not what sets it). The likely reason, named: the
defenders' exposure when firing from their holes (kernel/effects), not the attack's persistence.

### 8.2 The base of fire that does not suppress (brecourt-real)

Seed 1 at HEAD: the "MG teams" (two M1919A4, ordered `support_by_fire` at (324.5, 432.7) on the
trench's west end) fired 7 rifle rounds in the first two minutes and nothing from the guns; gunner
1 began at 145 s, gunner 3 fired 2 shots in 15 min. Both are behind the north hedgerow's corner
(a 1 m bank under a 2.8 m hedge); `fighting_spot` puts them prone behind the bank, and their area
traverse (`area_target`) began on a part of the work they had no line of fire to: `weapon()` then
did nothing, silently, and the traverse stepped on only after a burst, so it never stepped.

Fix (individual.rs, `area_target`; FM 23-55 (1942): the gunner distributes fire over the part of
the target he can engage; grade C): a part with no line of fire is passed over like a part with
friends in it. Tried first and dropped: moving the gun along the line to a place with a line of
fire (`fire_position`, up to 20 m): the gunner fired from 120 s instead of 145 s, no more.

After (seed 1): both guns and both assistants fire from the shift at 180 s, ~160 rounds per 30 s
(HEAD: gunner 1 alone, ~70); before the shift still nothing: no part of the west end is in their
line of fire from the ordered place, so the fault before 180 s is the scenario's support position
(R1's file: the position or the target must be moved, or a position given from which the target
can be seen). Suppression of the watched gun crews stays near 0: the shifted fire falls ~30 m from
them (gun 3's trench), and suppression in the effects comes from near misses within a few metres.
8 seeds (`validate --runs 8`, HEAD -> with all of 847f256): German incapacitated 14.1 (MISS) ->
16.1 (15-40, gained), defender/attacker losses 1.71 (MISS) -> 2.08 (2-15, gained, at the edge),
prisoners 3.9 -> 6.8 (ok both), US incapacitated 8.25 -> 7.75 (1-5, MISS both), guns destroyed 0
-> 0 (MISS both).

Rear-arm troops' will to fight (not built, as asked): its doctrine side would be a gun crew's
`fire_perm` held by its own NCO, not by the infantry leader it supports, and a crew that has not
been fired on keeps serving its gun (H.Dv. 130/2a's Bedienung under fire); a crew fired on from a
flank it cannot answer leaves the gun (individual.rs `weapon` would read the crew's own threat, the
nerve model the rest).

### 8.3 Keeping touch: drill-dawn-patrol (§7.6's open question)

Seed 1 at HEAD, friend-track every 60 s: the last two men (#10, #11), 100-110 m behind the
leader at the briefing, received it garbled ("no orders: holding my place") and never moved; #9
and #8 then halted for the man behind (`rear_lost`), up to TOUCH_WAIT_S each, and fell further
back each time (at 5 min #9 168 m, #8 275 m behind the head). Two rules (individual.rs), grade C,
no new number:

- a man with no order moves off when the man he dresses on, perceived, has moved 10 m (the cue
  observed, as `leader_moved` already did for the leader; FM 21-75 (1944): each man follows the
  man ahead);
- a man lost from the man ahead for `TOUCH_WAIT_S` at the place he last perceived him goes on by
  the order's route (FM 21-75, 1944: a man who has lost touch goes on along the route).

Seed 1, groups (chain 20 m) at 1/3/5 min: HEAD [6,3,2,1] / [4,2,2,1,1,1,1] / [3,2,2,1,1,1,1,1],
length 193 / 352 / 507 m -> with [8,3,1] / [8,2,1,1] / [8,2,1,1], length 162 / 166 / 138 m; at 5 min
every man has every other fresh (11 of 11, HEAD 5.2). The file is still in four pieces by the 20 m
chain (the interval kept in the dark is wider than 20 m for the last three), but it moves as one.

### 8.5 How far the checked rule goes (for the next infantry agent, I5)

Built: the section judges its own rushes and stops (§8.1); its report goes up; the platoon answers
once by another covered route, else by the base of fire on the nearest enemy and "go again" after
60 s; the company counts all platoons unable as the stall. Not built, and what Darwin Hill (docs/44,
held out: not looked at by I4), Lanzerath and Omaha would test:

- **Fire superiority won, then forward on that one position.** The checked section goes on when
  the superior says so or when fire on it stops; it does not judge that its own fire has won over
  the single trench holding it and then work forward on that trench alone (a few men, a GPMG, a
  rocket; one position at a time). That is the counterpart rule and belongs in `squad.rs`'s
  `Phase::Checked` arm: the enemy position perceived, its fire on the section ceased or suppressed
  (the section's own `sit.threat` quiet for N s while it is firing), then a bound by a part of the
  section toward that position only.
- **The plan dies with the commander** (Darwin Hill seed 1: the second-in-command "awaiting
  orders" for hours): `company.rs`'s Commander keeps its waves and judgment per person; leader
  succession (core/sim `succession`) hands over the unit but not the plan. A doctrine fix: the
  successor's Commander adopts the last order of the company and the waves' state (needs the plan
  readable from the unit, not from the dead man's controller: a kernel/core hand-over hook).
- **Renewal after a long stall.** Nothing renews an attack after the company holds; the record has
  the attack go on piecemeal for two hours. Not built.
- **Light anti-tank launchers on works** (M72, bazooka at a pillbox, RPG): rb-doctrine `tank.rs`
  (`TankHunt`, `anti_tank.at_fire_m`) fires them only at vehicles; a general rule (a shaped-charge
  or HE launcher used on a field work or building in range) is a `tank.rs`/`individual.rs` weapon
  choice, not built. La Fière's first round at 181 m against `at_fire_m` 90: some path other than
  `TankHunt` (line 1100) fires the bazooka beyond its cap; to trace (not done).
- **Fratricide from a base of fire on its own closing section**: §8.2's traverse rule passes over a
  part with friends in it (`clearing::endangers`), but only for friends the gunner believes are
  there; the 12 m case is a belief or a check-order fault, to trace.

### 8.4 Rifle opening ranges (I23) retried after the checked rule: set

The same values as §7.9 (`open_range_m.rifle` = [300, 457] for US and German 1944), on top of
847f256 (v4), `validate --runs 8` seeds 1-8, without -> with:

| scenario | band | without | with |
|---|---|---|---|
| lanzerath | frontal assaults fail (0.8-1) | 1.00 | 0.88 ok |
| lanzerath | attacker/defender losses (4-100) | 5.27 | 5.72 |
| lanzerath | US incap frontal phase (0-1, held out) | 5.50 MISS | 5.75 MISS |
| lanzerath-real | frontal assaults fail | 1.00 | 1.00 |
| lanzerath-real | losses ratio | 9.65 | 10.27 |
| lanzerath-real | US incap frontal (held out) | 2.12 MISS | 1.88 MISS |
| omaha-dog-white | platoon incapacitated wall to crest (0-6) | 9.25 MISS | **5.12 ok** |
| omaha-dog-white | half at the bluff foot (600-1800 s) | 891 | 960 |
| hedgerow | (no band status moved) | ratio 5.6 | 4.3 |

No band lost; one gained. With the checked rule a Fallschirmjäger section stopped by fire at long
range stays down and reports instead of pressing on, and one seed in eight takes the position
(0.88, inside 0.8-1) where §7.9 had one in four. Set in data/eras/1944/doctrine us.toml and
german.toml (ledger I23 sourced). The German attacking value stays at 300 m (no source read).
Napoleonic fingerprint (maida-1806, quatre-bras-1815, hougoumont-1815-wall, seed 1, 600 s, 847f256
v4 vs 1df0920): IDENTICAL 3 of 3, so the Napoleonic packs are left out of the panel.

Not covered: anti-tank weapons. Their opening range is `anti_tank.at_fire_m` (90 m, us.toml, read
by rb-doctrine `tank.rs` l.1100), not this table; La Fière's first round at 181 m (held-out band
25-60 m) comes by another path, to trace (§8.5).

### 8.6 Panel (§8.1-8.3 together)

`tools/panel run --runs 4 --only-pack 1944,1916,1973,1943-pacific`, base 1df0920
(docs/panel/baseline-1df0920.json) -> 847f256 (docs/panel/i4-checked-847f256.json), without the
opening ranges of §8.4: **0 band status changes**, bands met 29 of 44 both (held out 2 of 6 both).
Values that moved (4 seeds, no noise estimate): lanzerath US incapacitated frontal 9.25 -> 8.50
(MISS both), ratio 3.32 -> 3.56 (MISS both); omaha-dog-white platoon incapacitated 13.75 -> 11.50
(MISS both; §8.4's ranges take it in), success 0.25 -> 0.50, half at the bluff 766 -> 965 s;
raid-1916 party back out 1.00 -> **0.50 (band 0.5-1: at the edge)**, the watch item: raid parties are
assault squads, and a checked squad in the German wire now lies down instead of pressing in or
falling back; 8 seeds and a trace are the next step; singling prisoners 6.75 -> 11.25;
kommerscheidt median range of US rounds through German armour 48 -> 283 m (held out 183-274; few
events a run, not traced; no infantry anti-tank rule changed). brecourt-real (wip) is not in the
panel: §8.2's 8 seeds stand for it.

## 9. Round five (agent I5): the plan passes with the command, the attack that stops and goes on, own fire, the post that gives up

Code: `individual.rs`, `squad.rs`, `platoon.rs`, `company.rs`, `util.rs`, `pack.rs`, `lib.rs` (rb-doctrine).
Sources: docs/42 §6 (when attacks stop), §20 (a position that gives itself up), §21 (command
passing on), §22 (fire past and over one's own troops), all B4's sheets; nothing here was set from
a battle's record.

### 9.1 An order in execution passes with the command

Rule (grade A for who succeeds and that he is told the plan, docs/42 §21: FM 7-10 (1942) par.
8b(2), 15b(1), 24, 101b; FM 7-10 (1944) par. 22a "orders for the attack to his platoon leaders
and the second-in-command"; MTP 37 p. 7; every case read: the successor kept the mission and
re-planned, none waited for orders; grade C for the mechanism below):

1. Every man notes the orders he overhears that concern his unit or a unit under it
   (`Individual::noted`: his leader's orders to the sub-units, his superior's to his leader). An
   order not understood (garbled) is not noted. What he knows of the plan is his briefing (his
   belief) plus what he heard.
2. A man who comes to lead his unit (the kernel's succession, which already waits for him to
   believe those before him out) and holds no order for it takes the orders he heard given to it
   as his own (`assess`), and goes on with them: the squad and platoon layers run them.
3. A company successor holds the plan as far as he knows it (`company::holds_plan` reads belief,
   held and noted orders). He goes on from the phase he saw reached (`Commander::take_over`): the
   last orders he knows the attacking platoons got say it; a rally: the company is reorganising
   since then, each break-off he knows of counted as an attack spent; a hold: he holds; else the
   attack goes on, judged from the moment he took over. Orders he heard given are not given
   again (the company's opening is skipped; a platoon successor does not re-send a squad an order
   he heard it given, which would start it over).
4. He never "awaits orders" while he knows any order of the plan. If he heard nothing at all and
   holds nothing, his platoons go on with their last orders (no rule here invents a plan for him).

No new number but the 60 s within which rally orders count as one break-off (D).

What the scenario data says matters: in data a company `[force.plan]` with `briefed = true`
gives the platoon leaders their first tasks; only a force `briefed = true` gives the
headquarters (the second-in-command) the plan. FM 7-10 (1944) par. 22a says the
second-in-command hears the company order: **request to the sim owner** (rb-sim
`scenario_data::plan`, l. ~334): when the plan is briefed, the man next in the company's
succession holds the held orders too (exact lines in the report). Until then the successor knows
what he overheard.

Other echelons, for their owners: the close-order regiment (`regiment.rs`, N2) keeps its colonel's
state per controller: a successor colonel starts his judge afresh; the tank platoon (`tank.rs`,
A4) holds no plan above the crew.

### 9.2 One rule for an attack that stops and goes on

**At the section (squad.rs).** The checked section (§8.1) went on only on its superior's
"Advance!" or when all fire on it stopped. Added, the counterpart rule (grade C: FM 7-10 (1944)
and FM 21-100 (1941): the squad that has gained fire superiority over the resistance holding it
advances on it by rushes, its fire keeping it down, grenades at the last; H.Dv. 130/2a: the
Gruppe that has won the fire fight goes forward by bounds): after `FIGHT_S` (60 s, D) of the fire
fight, when the nearest enemy he places (seen, not heard only) within `HOLDER_M` (200 m, D: two or
three cycles of rushes) and every enemy within that distance have not been seen or heard firing
for `SILENT_S` (30 s, D: the window of `fire_recent`), and no man of his has been hit in that
time, the leader gives his own men an assault order on that position (by voice, under fire
too: a fire command, not a briefing) and the squad goes at it by the existing fire and movement
by halves and its final assault with grenades. Fire from farther off may go on: that is what
distinguishes it from the old "fire on him stopped". Once the position is taken (on it, or the
clearing drill done) he consolidates `TAKEN_PAUSE_S` (30 s, D) and gives the order in force
before again (a new id: the squad goes on to its objective, judged afresh). Each position is gone
on at once; an order from above ends it.

**At the company (company.rs).** The older judge stays (reorganise, renew by a covered approach
if the map has one, up to `attempts`, then hold), with two changes:

1. Every attacking platoon unable (I4's report chain): first **more fire on what holds them**:
   the base of fire and an uncommitted reserve shift onto the enemy nearest the checked platoons'
   leaders (FM 7-10, 1944: the company commander supports with the fire of his weapons; H.Dv. 300:
   a stalled attack is helped by fire and renewed only after fresh fire preparation), and the
   attack is given `fire_answer_s` (120 s, D: two of the platoon's 60 s answers) before it is
   broken off. The sections' own going-on (above) runs in that time.
2. **Withdrawal on triggers only** (docs/42 §6; N1's culmination values, docs/41 §6, the same
   numbers and sources): `withdraw_flank_n` (3) enemies seen up within `withdraw_flank_m` (180 m,
   Oates "not 200 yards") of his men's centre, level with it or behind it; or, once thrown back,
   the men he knows of seen down or wounded reaching `withdraw_spent` (0.26, Clark via HERO). The
   company's men are ordered back to where he started. Repeated repulse (`attempts`) still ends in
   holding what was gained, not in a withdrawal. Optional keys of `[doctrine.<id>.company]`.

Each break-off is a repulse (the count the successor of §9.1 reads back from the rally orders).

**Not built:** the company asking for fire from above (no fire-support net in the model: F1's
work); renewal of a company attack after the hold (the sections' own rule is what can restart it).

### 9.3 Do not shoot your own assault

docs/42 §22 (B4; SAT7-39 Lesson 126, British 1939, grade A): a machine gun firing past its own
men stops when a friend comes within 3 degrees of its line of fire, and the limit runs to 300 yd
(275 m) beyond the fall of the top bullet. The model already held a shot for a friend short of the
target within an angle (`FRIEND_LINE_LAT_PER_M` 0.08 m/m, about 4.6 degrees, plus 1 m) and within
a few metres of the aim point, and passed over parts of a target with friends in them
(`clearing::endangers`, I4's traverse); it did not look beyond the target. Added for the
automatic weapons (LMG, GPMG: the source is the machine gun): a friend he has seen in the last
`SAFETY_FRESH_S` (120 s, D: the assault is where he last saw it going in) within 3 degrees (plus
half a man's width, 0.5 m) of the line from the target out to 275 m beyond it holds the burst.
Fire on a trench lifts while the section closing on it is at it or past it. The lift signal: the
assaulting leader's "shift fire" whistle and flare exist already (`call_shift`, the company's
`lift_due`); unchanged.

### 9.4 A post gives itself up as a body

docs/42 §20 (B4): once a position is entered, defenders who cannot withdraw surrender about
twice as often as they are killed (Rowland 1989); the decision is the post's, given by its NCO,
when the enemy is at grenade range or firing into the pits, there is no way back and its weapons
are being silenced; losses are a weak and late term (Shils & Janowitz 1948; the Tobruk posts,
AOH pp. 209-214: 11 of 13 entered posts gave up). Rule (`Individual::post_gives_up`): the leader
of a unit holding a position (a `Defend` order), by his belief: an enemy seen within
`POST_ENEMY_M` (30 m, D: hand-grenade range) of him or of a man of his he sees up; no way back for
himself (not in a work, or no route along it, or he cannot walk); and one of: half or more of his
post believed hit, he himself shaken or broken, or nothing left to fight with. He says the word
(`Task::Word "surrender"`, by voice to his unit: logged as a message, so T2's `said` reads it) and
gives himself up the next step. A man of his post who has the word gives himself up unless he can
get away along the work. Troop quality enters through nerve (the leader shaken); no per-army
key was added: the sheets give no army-by-army rate (B4's "hard core" 10-15 % is the German
army's alone). Rear-arm gun crews: unchanged (their `GunDrill` runs before the infantry layers:
a crew at its gun is not a post holding a `Defend`); the record's "gunners retire into the
nearest infantry" (Mercer 1815) is a gun-drill rule for A4's file.

### 9.5 Launchers against works: not built

Not reached in the time. Where it goes: the weapon choice is `tank.rs` (`TankHunt`, A4's file)
and `individual.rs::weapon` (mine): a man whose `second` weapon is of class `AntiTank` would, when
his section is checked (§8.1) by a position within the weapon's range for a point target, no
vehicle believed within its `at_fire_m`, fire it at the position (`Act::SwitchWeapon`, then
`Fire` at the contact). Data needed on the weapon: its roles (`roles = ["vehicle", "work"]`) and
its range against a work (FM 23-30 (1944) on the bazooka against pillboxes: to cite from the
page, not read here). The effect of the round on men behind the cover it strikes is A3's cover
law and J1's/A4's effects; not measured here.

### 9.6 The raid's "party back out" and orders that come into force later

A raid squad holds its withdrawal pre-loaded twice (on the whistle, and by the watch at 1,200 s),
issued at the briefing. `current_order` ranked active orders by when they were *given*: any order
given to the squad after the briefing (the platoon's new route for a checked squad, I4's
`on_unable`; now also a squad's own going on, §9.2) outranked the withdrawal for ever, and the
squad stayed in the wire. Now an order held for a time or a signal ranks from when it came into
force (its time, or the first hearing of its signal). No number. (§8.6's watch item.)

raid-1916, `validate --runs 8` seeds 1-8, 8b49bec^ -> 8b49bec (all of §9 together; the squads'
going on and the post surrender also act here): party back out **0.38 MISS -> 0.88 ok** (0.5-1);
prisoners 7.88 -> 8.38 (ok both); raiders incapacitated or taken 0.49 -> 0.43 (0-0.25, MISS both).

### Events for counting (T2)

All four decisions are messages, so `event = "said"` with the summary's text reads them without a
new event: the check, `Report Unable` (I4); the section going on at a position, an `Order Assault`
from a squad leader to his own squad (issuer = the speaker; the id has bit 30 set); the company's
break-off, `Order Rally` to every attacking platoon at once, and its renewal, `Order Assault`; the
withdrawal, `Order Withdraw`; a post giving up, `Order Word "surrender"` followed by that post's
`surrendered` marks. A successor taking over the plan is visible as his first order (or his
`Report Command` up, where he has a superior). What has no message, and would want a note (a
kernel hook: `Controller::notes()` drained into `Event::Note`, request below): the company
commander's judgement that the attack has stalled before he orders anything, and a successor's
taking over when he gives no order at once (rallying).

## 10. Round six (agent I6): I5's rules measured one by one; launchers against works

I5 (§9) was stopped mid-work on 12 December at about 00:35 and never measured its rules. This
round puts each of them behind a switch, measures each alone, and decides their defaults from
the measurements. Code: `util.rs` (switches), `individual.rs` (launchers), rb-doctrine tests.

### 10.1 What I5 left, and the narrowing of 7d9aa72

- One commit, 8b49bec (rules of §9.1-§9.4, §9.6), all on and unmeasured; the §9 text in its
  scratch only (landed here unchanged above, as I5 wrote it). Its base and candidate panels
  (cbd658e -> 8b49bec, 4 seeds) are kept in ~/.cache/rb-agents/I5/: Omaha "attacker success"
  0.75 -> 0.00 and the time to the bluff 922 s -> none; bocage attacker incapacitated 17.2 ->
  0.8, counterattack 6.2 -> 0.0, Lanzerath frontal-phase US incapacitated 7.25 -> 3.0. Attacks
  that no longer happen: the signature of the fault 7d9aa72 later found (below).
- **7d9aa72** (another session, 12 December): the platoon leader on a march overheard his own
  squad leader relay a movement order, noted it as an order to a unit under him, and from then
  on ran the company controller (`holds_plan`), at 18 s. The fix admits noted orders to the
  company plan only for a man who has succeeded (not the unit's first man) and only when the
  order's issuer is another member of his own headquarters. **Judgement: right in general.** The
  sources (docs/42 §21) name the successor by billet inside the headquarters (company 2IC,
  platoon sergeant, section second), and what passes is what *his fallen leader* ordered: an
  order from a member of the same headquarters. Two cases are excluded and should be: a
  subordinate's relay (the bug) and an order the original leader merely overheard. The case it
  would hide: the senior subordinate who takes over when the whole headquarters is down (FM 7-10:
  the senior platoon leader takes the company; the senior squad leader the platoon). His
  predecessor is not in his unit, so the filter would drop the plan he heard. That case cannot
  arise today: the kernel's succession (`acting_leader`) only passes command within a unit's own
  roster. When it learns to pass command across units, the filter must admit orders whose issuer
  was the unit's leader before him, not only "a member of my unit".

### 10.2 The failing test `grenades_help_the_pair`

Bisected with `rb cqb --runs 48` (pair wins of 48, bare / with grenades): 3716a44 38/40,
78f111a 38/40 (pass), **509f682 41/40 (fail)**: O1's hearing switches on by default
(HEAR_MOVE, HEAR_FOE_VOICE) let the pair without grenades hear the defender. The test encoded a
two-win margin at a ceiling: the bare pair wins 79-85 %, above its own expectation (30-70 %,
`exercises::EXPECT`), so grenades cannot add successes. What grenades still do is spare the
pair (US down 0.54 -> 0.40 before, 0.44 -> 0.35 after). The test now asserts that, and that
successes do not fall by more than the noise (66c829f). The bare pair's success above its
expectation is a close-combat matter for the senses and effects owners.

### 10.3 Switches

`util.rs`: `I5_PLAN_PASSES` (§9.1), `I5_GO_ON_SILENCED` (§9.2, section), `I5_FIRE_ANSWER` and
`I5_WITHDRAW` (§9.2, company), `I5_FLANK_SAFETY` (§9.3), `I5_POST_GIVES_UP` (§9.4),
`I5_ORDER_IN_FORCE` (§9.6), `I6_LAUNCHER_WORKS` (§10.5). Tunables (1 on, 0 off), listed by
`util::tunables()` for rb-sim's `apply_params` (one line there makes them pack `[params]`: a
request to the sim owner); until then `RB_DOCTRINE_OFF=NAME,...` / `RB_DOCTRINE_ON=NAME,...`
set them for a process (runs so made must not be cached: `--no-cache`, or `--pack`). With a
switch off the code is as before 8b49bec for that rule (the company reads only its belief's
orders when `I5_PLAN_PASSES` is off).

### 10.5 Launchers against works (built, off: `I6_LAUNCHER_WORKS`)

A man with a shoulder launcher (weapon class `AntiTank` whose `battle_zero_m` is over 5 m: the
bazooka, Panzerschreck, Panzerfaust, PIAT, M72, RPG; never a placed charge), slung or in hand,
fires it at the nearest enemy he *sees firing* from a field work (an excavation on the map: a
trench, pit or foxhole) between 15 m and the launcher's `battle_zero_m` (the range the pack gives
it against a point target: M72 200 m; in the 1944 pack M9 bazooka 100 m, Panzerschreck 150 m, Panzerfaust 60 m), when rounds
came at him in the last 30 s, his nerve is steady or shaken, and he believes no enemy armour about
in the last 60 s (then the launcher is kept for it: `TankHunt`, A4's file, takes over). He takes
it up, aims for the anti-tank aim time (`anti_tank.at_aim_s`), fires one round and puts it away for
his own weapon when it is spent or no such target has been held for 20 s. Numbers: 15 m (D: the
shoulder rockets' backblast and arming distance) and 20 s (D). Source: FM 23-30 (1944), the
rocket launcher's secondary use against pillboxes, emplacements and buildings, and the British
66 mm and 84 mm against bunkers and sangars (grade C: the page is to be quoted; not read in this
round). The round goes through the kernel's ordinary fire path: its warhead bursts where the round
ends (`he_burst`, with the round's fragments); the cover law (A3) decides what the burst at the
face of a trench or sangar does to the men behind it. Not built: building openings (the map has
no "opening" a man can be believed to fire from: only excavations count), and the squad leader
designating the work (here each launcher man judges for himself).
Test: `launcher_is_fired_at_the_work_holding_him` (takes up, aims, fires, puts away; not at a man
in the open, not within 15 m).

### 10.4 Each rule alone (a7e01e0; `validate`, seeds 1-4, raid seeds 1-8; RB_DOCTRINE_OFF)

"on" is HEAD (every rule on), "off" every rule of §9 off, then each rule off alone. Bands:
held-out marked (h). Values that differ from "on" in bold.

| scenario: value (band) | on | off | -plan | -go on | -fire ans. | -withdraw | -flank | -post | -in force |
|---|---|---|---|---|---|---|---|---|---|
| bocage: attacker success (none) | 0.75 | **0.25** | 0.75 | 0.75 | 0.75 | 0.75 | 0.75 | **0.00** | 0.75 |
| bocage: attacker / defender incap. | 8.8 / 24.0 | **15.0 / 19.0** | **10.0 / 25.8** | 8.8 / 24.0 | 8.8 / 24.0 | **8.2 / 24.5** | **9.0** / 24.0 | **13.0 / 18.5** | 8.8 / 24.0 |
| lanzerath-real: US incap. frontal phase (0-1, h) | 1.25 MISS | **3.00** MISS | 1.25 | **2.25** | 1.25 | 1.25 | 1.25 | 1.25 | **2.50** |
| lanzerath-real: attacker/defender losses (4-100) | 15.0 | **6.4** | 15.0 | **8.4** | 15.0 | 15.0 | 15.0 | 15.0 | **7.6** |
| lanzerath: US incap. frontal phase (0-1, h) | 3.00 MISS | **3.25** | (not run) | | | | | | |
| brecourt: Germans who gave themselves up (3-12, h) | 0.75 MISS | **2.00** MISS | 0.75 | 0.75 | 0.75 | 0.75 | 0.75 | 0.75 | **1.50** |
| brecourt: German incap. (15-40) | 4.5 MISS | **7.5** | 4.5 | 4.5 | 4.5 | 4.5 | 4.5 | 4.5 | **6.0** |
| brecourt-real: prisoners (3-12) | 3.50 ok | **5.50** | 3.50 | 3.50 | 3.50 | 3.50 | 3.50 | **5.50** | **6.25** |
| brecourt-real: US incap. (1-5) | 6.25 MISS | **8.00** | 6.25 | 6.25 | 6.25 | 6.25 | 6.25 | **5.50** | **8.25** |
| brecourt-real: defender/attacker losses (2-15) | 2.68 ok | **2.06** | 2.68 | 2.68 | 2.68 | 2.68 | **2.64** | **3.36** | **1.91 MISS** |
| omaha: platoon incap. (0-6) | 4.25 ok | **6.25 MISS** | **6.75 MISS** | 4.25 | 4.25 | 4.25 | 4.25 | 4.25 | **4.75** |
| omaha: time to the bluff foot, s (600-1800) | 950 | **1040** | **885** | 950 | 950 | 950 | 950 | 950 | **1011** |
| raid-1916: party back out (0.5-1) | 0.62 | **0.88** | **0.75** | 0.62 | 0.62 | (n/a) | 0.62 | **0.75** | 0.62 |
| raid-1916: prisoners (1-15) | 6.25 | **5.38** | **6.62** | 6.25 | 6.25 | | 6.25 | **5.25** | 6.25 |
| raid-1916: raiders incap. or taken (0-0.25) | 0.47 MISS | 0.46 | 0.47 | 0.47 | 0.47 | | 0.47 | 0.45 | 0.47 |

hedgerow: identical on and off (10.8 / 0.8). Lanzerath (old ground) on/off only.

### 10.6 Darwin Hill seed 1 at fe54bdf, every rule on (`run --log`, 14,400 s)

The company commander is not hit in this seed at this revision (E8's seed 1 lost him at 27 min),
so the succession case does not arise here; the unit tests carry it. What the log shows: the
platoons assault at 1 min, are thrown back and rally at 8-10 min; the commander renews twice
(assault orders at 20 and 31 min, each followed by a rally, at 23 and 39 min), then orders his
platoons to hold (`Defend`, 44 min). Nothing moves after that: hits by half hour 71, 24, 5, 4, 1,
0, 1; the action ends `DefenderHeld`, UK 37 incapacitated, Argentines 9, no surrender. Own-fire
hits: 2 (rifles), none by the GPMGs (E8: 12 a run, a GPMG on its own section at 12 m).
The sections' own going on (§9.2) works only inside an assault (`Phase::Checked`): once the company
holds, its sections hold `Defend` orders and nothing restarts the attack.

**What Darwin Hill lacks, as a general rule (not built: designed here).** A company that holds
after a repulse renews the attack when its commander judges the fire fight won on his front:
by his belief, no enemy within the assault distance seen or heard firing for a stated time, no
man of his hit in that time, after the reorganising time (the company counterpart of §9.2's
section rule, the same SILENT_S logic at the company's scale), or when fresh means come to him
(a reserve, a fire support asked for above). Each renewal counts as an attempt; the withdrawal
triggers stay. Sources: H.Dv. 300 (1933) on renewing a stalled attack after fresh fire
preparation; FM 7-10 (1944) on the company commander's renewal by fire and manoeuvre (docs/42 §6).
The record's 1.5-3 hours pinned before the restart (docs/44 band 3) is the test, not the source.

### 10.8 Two rules for the next infantry agent (from X2's findings, docs/20 §12-§14)

**A squad on its objective closes up and deploys (not built).** In `drill-wire-cutters` the
objective is 90 m past the wire and the file about 110 m long: the squad halts in file when its
head reaches the objective, and its last four men (two riflemen, the grenadier, the engineer)
stand short of the wire's far side to the end; "share through the wire" (0.8-1) reads 0.72 for
that reason alone. The manuals' consolidation drill: on the objective the squad reorganises and
deploys to hold it, every man moving up to a firing position on or beyond it (FM 7-10 (1944) and
FM 21-100 (1941), consolidation and reorganisation; H.Dv. 130/2a, the Gruppe "setzt sich fest";
grade C, the paragraphs to quote). Rule: when the leader reaches the objective of a Move or
Assault order, the order is complete for the squad only when each man has reached his slot of
the halt formation about the objective (the line or the squad's defensive arc, `squad_frontage_m`),
not when the leader is there; a man more than one formation interval short keeps walking to his
slot. No new number. Where: `squad.rs` (the objective-reached phase) and `individual.rs` (keep
formation). Test: drill-wire-cutters' crossed share; hedgerow and bocage unchanged.

**Who digs in action, and when (design; the kernel act and the `[dig]` rates are X2's, docs/20
§12).** A man digs (`EngAct::Dig` at his place, prone with the small tool when under fire, else
kneeling) when (a) his order is to hold a place (`Defend`), or (b) his section has halted, is not
assaulting and not moving within the next order, and the halt has lasted `dig_after_s` (D: a
few minutes; FM 21-45 (1942): the rifleman halted under fire scrapes a prone shelter at once,
"fair protection" in about 10 minutes), and (c) he carries a tool (kit `tool`; the small tool
by default for infantry 1914 on). He stops to fire when he has a target the fire rules give him
(digging never outranks the weapon), and stops when he moves. The section leader orders it in a
halt of more than `dig_after_s` that is not a checked assault (a checked section waits to go on:
§9.2), and in every `Defend`; sentries and the automatic rifle's crew keep watching (one man of
each pair digs, the other watches: FM 21-45 on digging in pairs). Sources for the rates: docs/42
§26 (FM 5-15 (1944) paras 22, 31-32, Table II: 1.5 man-hours a rifle foxhole; FM 5-35 Table XCI;
Beach 1907; PDAW-36). Where: `individual.rs` (the act and when it is outranked) and `squad.rs`
(the order to dig), reading a pack key `dig_after_s` under `[doctrine.<id>.squad]` (armies differ
in when the order is given: none in the sheets yet: one default). Tests: a halted squad under
fire has scrapes at 10-15 min; Rorke's Drift and Darwin Hill's defenders (who were dug in from
the start: scenario data, not this rule) unchanged.

### 10.9 First task of the next infantry agent: the rate of fire set by order (C2's finding, docs/53)

C2 (ba36380, switched off) found defenders empty their pouches in the half hour the sources give
one to three hours for (docs/42 §25: hedgerow's Germans 134 rounds a man, 22 of 34 out;
Lanzerath's Americans 136 a man, 13 of 22 out; drill-ammo-hold: every man empty in 5 min). The
cause is this file's: `Individual::weapon` fires every `fire_interval_s` at any enemy in sight;
nothing but "hold fire until a range" (the opening range, I23) and the leader's "open fire" is an
order about fire. **Design (not built: there was no time to measure it, and it is not to be
rushed).**

- The fire command carries a rate: the leader's fire order names the target, the range and the
  rate or a number of rounds (FM 23-10 (1943) and FM 21-100 (1941), the fire command's elements;
  FM 7-10 (1944) on fire control and fire discipline; British SAT Vol. I (1937-42): "slow",
  "rapid" (the trained rifleman's 15 a minute as the ceiling, for moments only), "five rounds";
  H.Dv. 130/2a (1941) paras 282-288: the Gruppenführer opens fire, names the target and the kind
  of fire, single shots as the rule, *Schnellfeuer* by order only). Grade C until the paragraphs
  are quoted on a sheet (docs/42 §25 has the expenditure, not the commands: a source sheet first).
- In the model: `Order` (rb-core, shared) or the squad's own `Command::OpenFire` gains a rate:
  `Rate::Slow` (the default in a defence and for a base of fire not covering a movement),
  `Rate::Rapid { for_s }` (to cover a rush or meet an assault, then back to slow), `Rate::Rounds(n)`.
  Each man's interval becomes `max(fire_interval_s, 60 / rate_per_min)`; pack keys per army in
  `[doctrine.<id>]`: `slow_per_min`, `rapid_per_min`, `rapid_s` (numbers from the manuals; none
  invented). The squad leader's choice: rapid while his men move or the enemy is within assault
  distance and moving, slow otherwise; the automatic rifle and MG by bursts at their own
  sustained rates (already in `burst`).
- A switch (`I7_FIRE_RATE`), off until measured: fingerprint, then the bands most sensitive to it
  (Lanzerath frontal losses, Brécourt, hedgerow, Rorke's Drift's volleys, drill-ammo-hold's
  minutes to empty against the 1-3 hours of docs/42 §25).

**C2's three lines (b), not landed here.** For a reorganising squad to level its ammunition C2
asks: (1) in the squad and platoon reorganisation set `ind.reorganise_until = obs.t +
reorganise_s` on each man (a new field of `Individual`; note: platoon.rs ~l. 546 is only the
successor's reorganisation on the objective, the general one is the platoon's `Consolidate` /
the company's `Reorganise` phase, and the squad's `Phase::Consolidate`: all three should set it);
(2) in lib.rs pass `&self.individual` to `self.supply.step(...)`; (3) in supply.rs
`let level_at = if ind.reorganise_until > obs.t { 1.0 } else { d.level_below };`. Identity holds
where no pack has a `[doctrine.<id>.supply]` table (the field is written, never read without
one). Not landed for want of time to build and fingerprint it inside this round: it is the next
agent's second step, after C2 (owner of supply.rs) agrees the field name.

### 10.4b Darwin Hill (held out; fe54bdf; `validate --pack` with a committed copy of the 1982 and 1973 packs, `--limit 14400`)

Every band below is held out; none is met by any variant but "gap to the trenches while pinned"
(90-500 m) and "A Coy does not break". Four seeds for on / off / launcher, two seeds (1-2) for each
rule off alone and for "on" again on the same two seeds.

| value (band) | on, s1-4 | off, s1-4 | launcher on, s1-4 | on, s1-2 | -plan, s1-2 | -go on / -fire ans. / -flank / -post, s1-2 |
|---|---|---|---|---|---|---|
| A Coy + Tac HQ killed and wounded (12-24) | 36.8 | 37.8 | 36.5 | 41.0 | **38.5** | 41.0 (all four identical to "on") |
| Argentine killed + wounded (25-60) | 17.0 | **21.2** | 17.0 | 11.0 | **22.5** | 11.0 |
| defenders who surrendered (30-74) | 6.0 | **8.75** | 7.75 | 0.5 | **9.0** | 0.5 |
| gap to the trenches while pinned (90-500 m) | 114 ok | 201 ok | 141 ok | 61 MISS | **213 ok** | 61 MISS |
| attacker / defender losses (0.15-0.6) | 2.16 | 1.78 | 2.15 | 3.73 | **1.71** | 3.73 |
| Hill taken; restart; trenches in the first rush | 0; none; 0 | same | same | same | same | same |

`I5_WITHDRAW` alone was not run on Darwin Hill (cancelled for time; it changed nothing in 1944).
Seed 1 with every rule off (`run --log`): the company's course is the same as with every rule on
(assault 21 min, rally 25, assault 30, rally 36, hold 43); Argentines incapacitated 35 against 9
with the rules on; own-fire hits 1 (rifle) against 2.

### 10.7 What moved, why, and the defaults

- **`I5_PLAN_PASSES` helps one battle and makes another worse: it is incomplete, and is now off
  by default** (util.rs; its two unit tests turn it on). On Omaha it keeps the platoon's losses in
  band (4.25 against 6.75 off, band 0-6); on Darwin Hill, alone of the six rules, it moves every
  band: Argentine killed and wounded 22.5 -> 11 (band 25-60), surrendered 9 -> 0.5 (30-74), the gap
  while pinned 213 m ok -> 61 m MISS (sections lying closer to the trenches and hit more), on the
  same two seeds. Not traced in the time (the company commander is not hit in seed 1 at this
  revision, so the effect is a platoon's or a section's successor taking up orders he heard: a
  section second re-launching an assault order heard given to his fallen leader, the platoon
  successor's "no re-send" of §9.1 point 3, or a successor of the defenders'). The trace is the
  next step: `run --log` seed 1 with the switch on and off, the `Succession` events of the British
  sections and what each successor did next. Until then the plan dies with the commander again,
  as before 8b49bec (the unit tests show what the rule does when on).
- **`I5_GO_ON_SILENCED` on.** Lanzerath (real ground): the Germans' frontal-phase toll of US 1.25
  with it, 2.25 without (held out 0-1, MISS both: towards the band); nothing else moves.
- **`I5_FIRE_ANSWER`, `I5_WITHDRAW` on.** Measured and inert: neither changed a value in 1944,
  1916 or Darwin Hill (the fire answer needs every attacking platoon reporting "unable" at once;
  that did not happen in any run measured). Kept on as sourced rules that do no harm; they are not
  tested by these battles.
- **`I5_FLANK_SAFETY` on.** Inert in the panel scenarios; on Darwin Hill the GPMG own-fire hits of
  E8's runs (12 a run) are gone with and without it (seed 1: 2 and 1 rifle hits): something else
  changed since (the friend-mark and line-of-fire work of other agents); the rule is not what
  stops them now.
- **`I5_POST_GIVES_UP` on, row queued.** It is what lets the bocage attack succeed (0.75 against
  0.00 without it, no band); it leaves Brécourt and Darwin Hill unchanged; at brecourt-real it
  gives fewer prisoners, not more (3.5 against 5.5, band 3-12 met both): a post that gives up as
  a body should raise the count. To trace (which men of the post run along the work instead).
- **`I5_ORDER_IN_FORCE` on.** No effect on raid-1916 at HEAD (the case it was built for no longer
  arises there); in 1944 it keeps brecourt-real's loss ratio in band (2.68 against 1.91 MISS) and
  Lanzerath's frontal toll lower (1.25 against 2.50).
- **`I6_LAUNCHER_WORKS` off.** Measured: 1944 identical but Omaha's platoon losses 4.25 -> 4.50;
  Darwin Hill four seeds: men with fragment wounds 1 -> 4 in all (one killed), Argentine killed and
  wounded 17.0 both. The 66 mm fires, a few times a run, and its burst at the face of the trench
  does almost nothing to the men behind it (A3's cover law): the launcher is not what Darwin Hill
  lacks. Kept off until the FM 23-30 page is quoted and a drill shows the rounds fired.

What Darwin Hill lacks after this round: the company's renewal after a hold (§10.6), not any of
§9's rules.

### 10.10 Panel

`tools/panel run --runs 4 --only-pack 1944,1916,1973,1943-pacific` at a7e01e0 (every §9 rule on):
30 of 44 bands met (held out 10 of 16, fitted 20 of 28). The same with every rule off (a commit of
util.rs alone on a7e01e0): 28 of 44 (held out 9, fitted 19). Off -> on, two status changes, both to
ok: omaha platoon incapacitated 6.25 -> 4.25 (band 0-6; `I5_PLAN_PASSES`, §10.4) and kommerscheidt's
median range of US rounds through German armour 88 -> 269 m (held out 183-274: a few events a run,
no infantry rule of §9 acts on it: noise until traced). Files: docs/panel/i6-off-a7e01e0.json,
docs/panel/i6-on-a7e01e0.json (`tools/panel diff`). With `I5_PLAN_PASSES` now off, Omaha's band is
expected back at MISS (6.75, §10.4).

## 11. Round seven (agent I7): the rate of fire set by order; C2's ammunition rule repaired

Sources: docs/42 §31 (new: the named rates, the fire order, fire held to a range, from IDR 1911,
FM 7-10 1942/1944/1949, FM 23-5, FM 23-15, FM 23-45, SAT 1924/1937/1942, TM-E 30-451, MIS 14).

### 11.1 The rule (`I7_FIRE_RATE`, rb-doctrine `fire_order`; off by default)

One mechanism for any army in open order, the open-order counterpart of the close-order volley on
the word of command (`close_order`: `fire_control`, `first_volley_m`, `fire_at_will_m`: the same
name and meaning here):

1. The leader of a squad, section or team decides the rate from his belief, each step of a fire
   fight (after the squad's first fire: holding fire to a range stays the opening range's, I23,
   and the "open fire" command): **rapid** while his own men rush under his order (Phase
   `Bounding`), while the element his squad supports by fire is closing on its target (friends he
   sees, not his own, nearer the target than his stand-off from it), or to meet an enemy he
   believes within `rapid_m` (183 m: FM 23-15 1943 ¶132c, bursts against moving men from 200 yd;
   C as the reading); **slow** in any other fire fight. Rapid lasts `rapid_s` (120 s, the final
   protective line's "125 rounds per minute for two minutes and then 60", FM 7-10 1944, A), then
   slow until the need has passed. A leader who has heard a man of his call for ammunition
   (`Report::Ammo`, C2's call) orders no rapid fire except to meet an assault (IDR 1911 ¶249 "prevents
   exhaustion of the ammunition supply"; FM 7-10 1944 "the fire of automatic rifles is conserved";
   the rule D).
2. He gives it as a drill command by voice (`Command::FireRate(Slow | Rapid)`, rb-core) when it
   changes, at most every `RATE_HOLD_S` 15 s (T), and keeps it himself.
3. A man who hears it fires no faster than the rate for his weapon class: the interval between
   pulls is `max(fire_interval_s, rounds of his last pull x 60 / rate)` (an automatic weapon counts
   the rounds of its bursts), until a new rate is ordered; at a target within `fire_at_will_m`
   (91 m: FM 23-15 ¶132c, "larger bursts ... against mass assaults" at 100 yd; FM 7-10 1944 ¶149,
   the order reduced to "commence firing", control released; C as the range) he fires at will.
   A man who has heard no rate fires as before. Under a rate, fire ceases when the enemy
   disappears: no area fire at a place where he was believed, unless the man's order is to fire on
   a place (support by fire, suppress) (IDR 1911 ¶254 "a cessation of fire when the enemy
   disappears", ¶419; A).
4. The rates (`[doctrine.<id>.fire_order.rate_per_min]`, `class = [slow, rapid]`, rounds a minute;
   the general defaults in Rust, docs/42 §31.1, all A): rifle and carbine 5 / 25, light MG and
   automatic rifle 40 / 120, medium MG 60 / 150; none for sub-machine guns and pistols (not found).
   No pack states its own: the only army-specific numbers read are a US report's German practical
   rates, not an ordered rate (docs/42 §31.3).

Code: crates/doctrine/src/fire_order.rs (the table, the interval), squad.rs (`fire_order`, the
leader), individual.rs (`fire_gap`, the man), rb-core c2.rs (`Command::FireRate`), rb-comms (slow
and rapid misheard for each other). Not built: a number of rounds as the order's content ("five
rounds", SAT 1924); the platoon leader's own fire order over his squads; the sight setting and the
opening range as part of the same order (§11.5).

### 11.2 Doctrine switches in a pack's `[params]` (I6's request)

`rb_doctrine::tunables()` (re-exported from util) is registered in rb-sim `pack::apply_params`: a
pack may now set `I7_FIRE_RATE = { value = 1, unit = "1", ... }` (or any I5-I8 switch) in its
`[params]`. Identical where no pack sets one (every switch is reset to its default, then
`RB_DOCTRINE_OFF`/`ON` apply as before).

### 11.3 Ammunition levelled at a reorganisation (C2's line (b))

A squad leader reaching `Phase::Consolidate` gives his men the word "redistribute ammunition" (a
`Task::Word` order to his unit, `individual::REDISTRIBUTE_WORD`; FM 7-10 1949 ¶48 and 1944: "he
causes ammunition to be redistributed", A for the practice). While it stands (until a later order
of a task to the unit) a man takes a casualty's rounds and levels with a comrade at any count
below his first load (rb-doctrine `supply`, `reorganising`), not only below `level_below`. The word
is given only where the army has a `[doctrine.<id>.supply]` table, the only rule that reads it, so
nothing changes where no pack has one. Not wired: the platoon's Consolidate and the company's
Reorganise (their leaders' men are leaders; the word would have to be passed down by each squad
leader: a relay of a superior's word, not built).

### 11.4 C2's supply table and the tank battles: the trace, and the repair

The coordinator's reading of the panel (docs/27 §10, 17:52): the thresholds are counts of rounds
read for every weapon, so tank and anti-tank guns fire at half rate from their first shot and
launchers hold their fire to 50 m. **The trace refutes that mechanism and finds a different one.**
`run --log`, seed 1, `ba36380` (no table) against `40bec04` (C2's 1944 table):

- **Tanks, towed guns and launchers aimed at tanks never reach the rule's fire economy.** In
  `Soldier::step` a man aboard a vehicle runs the crew drill and returns; a gun detachment runs
  the gun drill and returns; a man with a launcher and a tank about runs the tank hunt
  (`TankHunt::step`) and returns, all before `Supply::fire_control`. The economy filters only the
  infantry weapon layer's `Act::Fire`, which never fires a launcher at men.
- **What does reach them is the call.** A launcher's load is one to a few rounds, under the
  30-round `call_rounds`, so every launcher man shouts "ammunition" (`Report::Ammo`) at his first
  step: at Singling the Panzerschreck team's leader at 0:09; at Kommerscheidt the two US bazooka
  team leaders at 0:07; a rifleman who takes up his Panzerfaust calls when he does (Singling
  5:05, 5:46). After his first rocket he is at half his load and goes for a casualty's rounds
  (`refill_below`). The shout is heard by both sides and changes the comms draw; the run
  diverges from there (Singling: the US platoon leader's "Forward" at 1:25 exists only with the
  table; by the end US gun rounds fired 166 -> 44, German infantry Panzerfaust kills of US tanks
  1 -> 4, US men incapacitated 7 -> 19, German 79 -> 40). Kommerscheidt's median range rests on
  two or three perforations a run (seed 1: 3 at 269-283 m without the table, 2 at 43 m with
  it): it moves by chance with any change of the first minutes (I6 saw it move 88 -> 269 m with
  no rule acting on it, §10.10).

**The repair, general** (rb-doctrine `supply`): (1) the rule is a rifleman's: it runs only for
small arms carried by the man (`supply::small_arm`: rifle, carbine, sub-machine gun, light and
medium MG, pistol; not a launcher, a grenade or a gun), which the sources speak of (IDR 1911
¶¶550-552: the belt and the bandoleer; docs/42 §25); (2) the thresholds are shares of the man's
own first load, as `refill_below` and `level_below` already were: `economy_below` 0.3 (IDR 1911
¶551, 30 rounds of the belt's 100), `hold_below` 0.08 (Trepp's "about 5 rounds per man" of 60,
OR 27/1 p. 517), `call_below` 0.3; the count keys `economy_rounds`, `hold_rounds`, `call_rounds`
are gone (no pack had the table). A pistol's 21 rounds no longer put its man under economy from
the start either.

### 11.5 Two findings of Beersheba (docs/55 §5) that belong to the fire order: designed, not built

**The sight set by the fire order.** A fire order names a range as well as a rate (IDR 1911 ¶249
"announces the sight setting"; FM 7-10 1942 ¶136 "announces the range"; docs/42 §29 (a): the
leader sets the sight and it stays set until a new order, MR 1909 ¶¶281-283, Schv 1909 §§147-150,
FM 23-5 §82). Today rb-effects draws a fresh range estimate at every shot (ballistics.rs, "Range
estimate -> sight setting / holdover"), so a sight is never left high and Beersheba's defenders
hit riders inside 800 m that the record says they fired over. Design: a `sight_m: Option<f32>` on
the shooter's weapon state (rb-core `WeaponState`), set by the man when he hears a fire order that
names a range (the leader's own estimate of the target's range, with the leader's error, docs/42
§29 (d)), read in ballistics.rs in place of the fresh estimate when set, cleared only by a new
order, by `sight_reset_p` / `sight_reset_delay_s` of docs/42 §29 at close range, or inside
`individual_fire_max_m` where the man judges for himself; the `Command::FireRate` of §11 would
become a fire order carrying `{ rate, sight_m }`. Not built here: the read is in rb-effects
(agent U2's, at work today) and the state in rb-core; it needs its own switch and the Beersheba
bands as its test.

**The opening range follows from light, weapon and order.** The 1916 German doctrine opens rifle
fire at 100 m and the MG 08 at 400 m, numbers set for the night raid, and every pack on 1916
inherits them by day (Beersheba: first rifle fire at 384 m against 800-2,000 m; the flanking MGs
silent at 1 km). The sources give the opening range as the leader's choice from the light and the
weapon's effective range: US defence "withheld until ... effective rifle range (500 yards)" (FM
7-10 1942-1949, docs/42 §31), IDR 1911 ¶¶323, 404 (open as soon as fire can break the enemy up,
ammunition allowing), collective fire by the leader beyond the man's own range (Schv 1909, docs/42
§29). Design: `open_range_m` becomes the day value of the pack (from the manual), scaled at night
by the same sight limit the senses already use (a man does not open at what he cannot see: at
night the opening range is the range at which he sees, not a pack number), and a leader's fire
order with a sight setting opens collective fire beyond the man's own `open_range_m` up to the
weapon's `max_range_m`. The 1916 German values would then be the day values of the 1909
*Schießvorschrift* (unreadable OCR: docs/42 §31.3) or the general default, and the raid's 100 m
would come from the night. Not built: it changes every 1916-based pack and needs its own panel.

**The rate of a base of fire from the front it must hold down** (U2, docs/50 §5, from the
trials: a rifle about 0.7 rounds a metre of front a minute holds half the men down, 2.3 for nine
in ten; the .50 about 0.26 and 0.86). It is the sourced reason for what "rapid" must deliver and
for how long: a leader supporting an assault on a front of W m with n men firing can state the
rate his order needs (W x 0.7 / n rounds a minute a man for half held down) and see whether his
named rates reach it. Not built: with U2's law off (as it is in every pack) the rate here stays
the order's named content; the next step is the support-by-fire order computing its rate from
the target's front and the law's numbers, capped by the named rapid rate and `rapid_s`.

### 11.6 Measured (seed 1 replays; the identity; the tank battles with the repaired table)

**Identity.** `rb fingerprint` (state mode, seed 1, 300 s) of the code with the switch off
against the binary of its parent's code: 12 of 12 identical (1944 hedgerow, lanzerath,
omaha-dog-white, singling, brecourt, kommerscheidt, bocage; 1916 raid-1916, flers-d1-1916; 1973
valley-of-tears-crisis; 1943-pacific jungle-patrol-day, jungle-patrol-dusk), twice: candidate
438994c against 8e9e365 (jobs 7297-7300) and the landed code (a200fd0's crates) against b1049fd
(jobs 7470-7473).

**The drill** (drill-ammo-hold, 3 h, the US rifle squad's mean count; bands docs/53 §5):

| read | off | `I7_FIRE_RATE` on | band |
|---|---|---|---|
| time to mean count < 5, no table | 219 s | 1,077 s (68 at 5 min, 41 at 10, 18 at 15) | 1-3 h: out, both |
| the squad's rounds, 3 h, no table | 1,104 | 1,104 | — |
| with the repaired table: mean at 5 / 15 / 30 / 60 min | 31 / 11 / 8 / 8 | 69 / 40 / 23 / 7 | — |
| with the table: mean count at 3 h | 7.9 | 7.1 | above 5: in, both |

The order works as written: the squad leader orders rapid while the enemy is within reach of
an assault and slow otherwise, and at slow fire (5 rounds a minute, SAT 1942) a rifleman's 96
rounds last 19 minutes. The drill's band asks for 1-3 h: the sources' slow rate against a target
that **never goes to ground** spends the load in twenty minutes, so the band's hours come from
the targets' disappearing (IDR 1911 ¶254: "cessation of fire when the enemy disappears"), which
the drill's kneeling German squad never does. With the order, a man under it does no area fire
at a place where the enemy was believed unless his order is to fire on a place (support by
fire); it changed neither the drill (the enemy stays in sight) nor the battles beyond the noise
of the order itself (below).

**The defenders, rounds a man in the first 30 minutes** (seed 1; sheet: 60-160 over one to
three hours, docs/53 §2):

| | off | on (first build) | on (with fire ceasing) |
|---|---|---|---|
| hedgerow, Germans (34): rounds a man / out of rounds at 30 min | 134 / 22 | 115 / 17 | 105 / 15 |
| hedgerow, US attackers (41): rounds a man | 24 | 13 | 18 |
| lanzerath, US defenders (22): rounds a man / out | 136 / 13 | 158 / 5 | 121 / 3 |
| lanzerath, German attackers (140): rounds a man / out | 46 / 9 | 38 / 9 | 32 / 1 |

At Lanzerath the US platoon now keeps its rounds: 13 of 22 empty at half an hour becomes 3; at
the hedgerow the German MG 42s still fire their 950 rounds (the rate for the class is a ceiling
on bursts; an MG 42 team in the fire fight at slow fire may fire 40 bursts of 5 a minute) and 15
of 34 are out. The sheet's rate is met for the rifles and not yet for the German MGs: the slow
rate for an MG is FM 23-45's US figure, given to the German MG 42 for want of a German one
(§31.3).

**The tank battles with the repaired table** (1944, `validate --only singling, kommerscheidt,
omaha-dog-white --runs 4`; C2's table as shares; job 7260 no table, 7305 with it):

| band | no table | repaired table | C2's table |
|---|---|---|---|
| singling: US mediums lost (0-2) | 2.00 | 2.00 | 6 on seed 1 (trace) |
| singling: US men incapacitated (5-20) | 6.75 | 9.25 | — |
| singling: share lost to infantry AT (0-0.25) | 0.13 | 0.13 | out (Panzerfausts at 50-59 m, seed 1) |
| kommerscheidt: US tanks lost (0-1) | 2.00 MISS | 1.75 MISS | — |
| kommerscheidt: median range of perforations (183-274 m) | 274.45 MISS | 76.6 MISS | moved by chance |
| omaha-dog-white: platoon incapacitated (0-6) | 6.50 MISS | 8.25 MISS | — |

The losses of US tanks at Singling no longer move; Kommerscheidt's median range rests on two or
three perforations a run and moves with anything (§11.4), and Omaha's platoon losses move within
their noise (6.5 to 8.25 on 4 runs).

Misses with the table 3 of the 15 bands, as without it (3 of 15).

### 11.7 The panel, and what is on

`tools/panel run --runs 4 --only-pack 1944,1916,1973,1943-pacific`, started about 19:10 UTC (off,
438994c: the code with the switch off) and 19:59 UTC (on, 17808d1: the same code with the fire
order and its ceasing, `I7_FIRE_RATE` 1 by default; a measuring commit not landed). Files:
docs/panel/i7-off-438994c.json, docs/panel/i7-on-17808d1.json (`tools/panel diff`).

Three band status changes, 21 band values moved; 30 -> 31 of 52 bands met (held-out 8 of 18 both):

| band | off | on | |
|---|---|---|---|
| singling: US mediums lost (of 7), 0-2 | 2.00 | 5.25 | ok -> **MISS** |
| brecourt: US incapacitated (of 13), 1-5 | 9.50 | 5.00 | MISS -> ok |
| omaha-dog-white: platoon incapacitated, wall to crest, 0-6 | 6.50 | 3.50 | MISS -> ok |

Moved without a change of status: singling US men incapacitated 6.75 -> 18.0 (5-20) and Germans
incapacitated 79 -> 47; Kommerscheidt's median range 274 -> 157 m (two or three perforations a
run, §11.4); Lanzerath's loss ratio 11 -> 24 and US losses in the frontal phase 3.0 -> 1.25
(band 0-1, still out); raid-1916 raiders lost 0.43 -> 0.31 (0-0.25, still out). The 1943-pacific
scenarios and the 1916 drills did not move.

At Singling the US riflemen at slow fire kill fewer Germans in the village (79 -> 47
incapacitated), and the German Panzerfaust and Panzerschreck men who live take more of the US
tanks (5.25 lost of 7). Not traced: whether the squads there should be ordered rapid while the
tanks close on the houses (the rule orders rapid for a squad whose task is support by fire when
it sees friends nearer the target than itself; a squad in the assault behind its tanks has no
such task), or whether the German anti-tank men simply live because fewer rounds come at them.
Seed 1 (`run --log`, jobs 7773 off and 7774 on): US vehicles knocked out 1 -> 5 (Hauptman 6:35
off; Hauptman 4:55, Farese 5:09, Hayward 7:23, Fitzgerald 19:15 on). Farese's Panzerfaust at
4:56, 56 m, is fired by a German rifleman whom the off run's Hauptman shoots at 5:48, before he
has fired; Hayward falls to the Panzerschreck at 22 m at 7:12. The runs part well before (the
Germans' own fire orders begin at 1:29); the first difference that matters is not found.

**On by default: nothing.** The panel gives two bands for one, and the one lost is a fitted band
moved far (2.0 -> 5.25 tanks) by a mechanism not yet traced. `I7_FIRE_RATE` stays off, with its
rows I35-I38 queued; C2's supply table stays in no pack (its repair is in the code; a pack that
writes `[doctrine.<id>.supply]` gets the shares). Valley of Tears did not move.

## 12. Round eight (agent I8): carrying an attack through

Three held-out encounters built in the last two days, their bands frozen before any run and none
used to build a rule, miss for one family of reasons: Darwin Hill 1982 (the company holds at
about 43 minutes and nothing renews its attack), Bénouville 1944 (nobody rushes the bridge) and
drill-wire-cutters (the squad halts in file on its objective). This round traces each, reads the
manuals on the three questions (docs/42 §32), and puts one rule for each behind a switch, off by
default (`util.rs`: `I8_RENEW`, `I8_RUSH`, `I8_DEPLOY`, `I8_PLAN_HEARD`, `I8_BOUND_ROUTE`; `RB_DOCTRINE_ON` for
every measurement). Code: `company.rs`, `platoon.rs`, `squad.rs`, two small hunks in
`individual.rs`, a test in `tests.rs`.

### 12.1 Traces (no code)

Each cause in three sentences; the evidence under it.

**(a) Darwin Hill, `I5_PLAN_PASSES` on and off (seed 1, 14 400 s; staged 1982 at 77cf190).** The
two runs are one run until 7:03, an hour before any British success: at 6:03.5 the Argentine
company headquarters' leader falls and "Darwin Hill positions now led by Messenger 1" in both, and
with the rule on that messenger inherits the "Order Defend" he overheard at 0:07.5 and with it the
attack layer, `company::Commander`, whose `take_over` of a successor who heard only defensive
orders is a company *holding* ("company commander: holding what he has", every few seconds from
6:03 to 11:29, then shaken and falling back). Everything after is chaotic divergence from that
one man (on: British 37 incapacitated, Argentine 9, 0 prisoners; off: 42, 35, 15), so I5/I6's
two-seed "worse with the rule" was this defect plus noise, not a property of a plan passing in an
attack. Repaired in §12.5.

**(b) Brécourt, `I5_POST_GIVES_UP` on and off (seeds 1-4, at 7a5a401 = HEAD + my rules off).** The
run logs are identical line for line in all four seeds: the rule never fires at Brécourt, because
the attack breaks (AttackerBroken at 644-952 s, seeds 2-4) before any assault team enters a
post; the one prisoner (seed 3, the German squad leader at 2:08.5) gives himself up by the older
law in both. The "2.00 -> 0.75" of §10.4 is the column with every §9 rule off against HEAD;
the column with the post rule alone off reads 0.75 as HEAD does: the prisoners went with some
other §9 rule, not this one. For Merville (docs/56: a garrison in a closed work never gives in as
a body), the same holds: the rule's case, a post entered by the enemy, needs an assault that
reaches the work, and at Merville none does (no overrun in any run): the missing prisoners are the
missing assault's, not a missing surrender rule, as far as this trace can say.

**(c) Bénouville, seed 1 (staged 1944-british at HEAD's committed scenario, without O3's
readiness key; log and `trace` to 900 s).** At the first shot (0:03) every section leader of 25 Pln
shouts "get down" (`react_to_contact`), the platoon leader's `make_plan` makes a deliberate
attack (1 Section sent to a support position, 2 and 3 Sections held for the whistle) and he is
killed at 0:18; the sergeant re-issues the orders by 2:03 and whistles at 3:46. From then on 2
Section's men alternate "my half rushes" and "covering the other half" every 4 s for ten minutes
without moving (they end within 10 m of where they lay at 3:47: (659-671, 321-323) and (629-633,
368-369), the objective at (563, 426)): each man's bound goes straight along the attack's lane,
and the straight line from there is barred by ground no man can walk (the canal's bed, an
unclimbable wall in the file, or a glider wreck), so the kernel has no way to the bound's end and
he stays. The section does not stay down from fire (nerve Steady throughout); it stays because
its rushes are aimed where no man can go, which no rule of the attack's decision (§12.3) can
reach: hence the fifth switch, §12.6.

### 12.2 The attack renewed after a hold (`I8_RENEW`, company.rs)

The sources (docs/42 §32, A): a stopped platoon does not renew the attack itself; it holds what
it gained, digs in, reports and waits "for the first change in the situation" (FM 7-10, 1942
par. 108g; 1944 par. 116g). The company commander renews it: he commits his support "without
hesitation" once the attack can no longer advance, on a flank or in a new direction rather than
through the stopped unit (FM 7-20, 1944, par. 143), or puts in a prepared assault behind
concentrated fire; "supporting fires alone" may permit a resumption. No manual gives a waiting
time or a number of attempts.

Rule: a company that holds after its repulses (`attempts`, or a successor who took over a hold)
renews the attack when, by its commander's belief, something has changed on its front:
- fresh means: a reserve not yet committed (it goes in with the renewed attack, by the covered
  approach `renew` finds where the map has one); or
- the fire from the objective has died: no enemy within `assault_zone_m` of the objective seen
  or heard firing, and none of his men newly seen hit, for `RENEW_QUIET_S` (120 s, grade D, ledger
  queued: the company's counterpart of the section's `SILENT_S` and of the platoons' `stall_s`;
  grade C for the trigger: the manuals' "fire alone permits a resumption", read by belief).
Never before `reorganise_s` (the most of it) has passed since the hold: H.Dv. 300's "renewed only
after reorganising". Each renewal is one attack: repulsed, the company holds again. The end is the
withdrawal's (I5's triggers: losses seen after a repulse, an enemy on the flank or behind), not
a count. No pack key.

Caveat, from the sheet: "a renewal that sends the same men at the same point again has no
support in the sources". The quiet trigger does that when the company has no reserve and the map
no covered approach; it is the weaker half of the rule.

### 12.3 The immediate assault (`I8_RUSH`, squad.rs, platoon.rs)

The sources (docs/42 §32, A): the assault goes in "at the earliest moment that promises success
and without regard to the progress of adjacent squads" (FM 7-10); a section that reaches its
assault position "will go in"; men under fire aimed at them go to ground only when surprised
(Instructor's Handbook, 1942); the night attack deploys 100-200 yd from its objective and
assaults "when resistance is encountered" (FM 7-10, 1944, pars. 38-39). No source gives a range
at which men fired on must charge rather than go to ground: the one number is the night
attack's near edge, 100 yd (`squad::RUSH_M` 91 m, grade C for its use, ledger queued).

Rule:
- Section: a squad with an assault order, fired on while its objective or the enemy it places
  is within `RUSH_M`, does not go to ground for a fire fight: its leader shouts "follow me", the
  squad goes straight into the final assault (the existing `Final` phase: at the run, firing as
  it goes, grenades at the entry, never checked once launched); the men are called into the
  assault line again within 60 m (the individual's own final-assault distance).
- Platoon: the platoon leader makes no deliberate attack (no base of fire sent to a support
  position, no squad held for the signal) when his objective is within `RUSH_M` when he makes
  his plan, or when an enemy he places is firing on him from within it; a deliberate assault not
  yet released becomes an immediate one at that moment: every squad assaults at once.
- The defender's unreadiness is not modelled here (O3's readiness, docs/37 §10, when it lands):
  this rule is the attacker's decision only.

### 12.4 A squad at the end of its movement deploys (`I8_DEPLOY`, individual.rs)

The sources (docs/42 §32, A): the section goes on through the post and consolidates at least
50 yd beyond it, in a half arrowhead facing the axis, the automatic weapon covering
(Infantry Training 1944 Part VIII par. 101); the German Gruppe regroups at once and holds what it
has won (H.Dv. 130/2a Nr. 309). Rule (I6's design, docs/31 §10.8 (1)): once the squad leader is
at the end of a movement (within the 5 m at which he reports it done: no new number), each man
goes to his place in a line about the point, across the direction they came, at the formation's
interval, instead of keeping station in file behind the man ahead. Not built: the 50 yd beyond,
the arrowhead's shape and the facing-about man (the line is the existing consolidation's).

### 12.5 The plan passing with the command, repaired (`I8_PLAN_HEARD`, company.rs)

Cause (§12.1 a): `I5_PLAN_PASSES` let a successor note any order he heard given to the
command's subordinates and run the attack layer on it; in a defence the overheard orders are
Defend orders, and a successor of a defending headquarters then ran `company::Commander` as a
company holding after an attack. Repair (`I8_PLAN_HEARD`; it acts as the plan passing does, and
I5's switch, if on, keeps its old reading):
- the plan passes only if the successor heard at least one *attack* order (Assault, SupportByFire,
  Suppress) given to the command's subordinates: an attack plan passes by hearing, a defence's
  does not (its posts were given their tasks and hold them without a commander's scheme);
- orders the successor holds himself (belief) count as before.
Not done: "heard from the fallen leader himself" (the switch's text): the noted orders are
already admitted only from the same headquarters (7d9aa72), which at company level is the fallen
leader's own net. The test `a_company_holding_renews_the_attack_when_the_fire_on_its_front_has_died`
uses the plan passing.

### 12.6 A rush the ground bars goes the way open to it (`I8_BOUND_ROUTE`, individual.rs, squad.rs)

Cause: §12.1 (c). Rule: when the straight line to a man's next bound (`individual::bound`, and
the squad-leader's own in `squad.rs`) cannot be walked at all (`nav::walk_cost` infinite: an
unclimbable wall or its footprint in the way), the bound's end is the objective itself, which the
kernel reaches by its route around the obstacle; the rest of fire and movement is unchanged (he
still rushes in his half's turn and lies down in the other's). No new number; grade C (FM 7-10,
1944: the squad advances by the covered and open routes the ground allows; the manuals do not
consider a lane barred). This is a defect of the bound's geometry, found by the Bénouville trace;
it is in my subject because it is what stops the rush.

### 12.7 Identity

With every I8 switch off the code is the old code: `rb fingerprint --mode state` (stricter than
`text`: the states hash the same, so the logs do) of 12 scenarios across the four packs (bocage,
brecourt, brecourt-real, hedgerow, hedgerow-company, lanzerath-real, omaha-dog-white,
counterattack, raid-1916, flers-d1-1916, valley-of-tears, jungle-patrol-day), seed 1, 300 s:
766b20b against its parent's code (2f31df6; nothing in crates/ between them): IDENTICAL 12 of 12.
Again after the rebase on I7's commit (d41d9fb against b386d9b's code, rbq 7732): IDENTICAL 12 of 12. The doctrine tests: 64 passed, the new one included (d41d9fb).

### 12.8 Measurements

Every run on one build (7a5a401 for the first columns, 766b20b with `I8_BOUND_ROUTE` added; the
rules are the same code), `RB_DOCTRINE_ON` naming the switches ("none" for off), 4 seeds, held-out
packs staged from HEAD's committed files (O3's `readiness` key, uncommitted, left out: no readiness
column, O3 has not landed). "all4" = RENEW, RUSH, DEPLOY, PLAN_HEARD; "all5" adds BOUND_ROUTE.
Bands met in bold.

Darwin Hill (held out; staged 1982; 14 400 s):

| band (h) | off | renew | plan | all4 |
|---|---|---|---|---|
| Darwin Hill taken (0.6-1) | 0 | 0 | 0 | 0 |
| time pinned before the restart (3600-10800 s) | 12501 | 12501 | 12546 | 12870 |
| gap while pinned (90-500 m) | **202** | **203** | **203** | **159** |
| Argentine K+W (25-60) | 22.2 | **30.5** | 22.8 | **38.5** |
| share of the defenders hit (0.35-0.65) | 0.21 | 0.28 | 0.23 | 0.35 (0.349) |
| A Coy + Tac HQ K+W (12-24) | 36.8 | 43.5 | 38.8 | 47.5 |
| A Coy share (0.08-0.22) | 0.34 | 0.40 | 0.35 | 0.43 |
| losses ratio (0.15-0.60) | 1.65 | 1.43 | 1.70 | 1.23 |
| defenders surrendered (30-74) | 9.2 | 12.8 | 8.5 | 14.5 |
| trenches in the first rush (4-9) | 0 | 0 | 0 | 0 |
| bands met (of 12; two NaN in every column) | 1 | 2 | 1 | 2 |

Bénouville (held out; staged 1944-british; frozen pack and bands):

| band (h) | off | rush | route | all4 | all5 |
|---|---|---|---|---|---|
| bridge taken and held (0.7-1) | 0 | 0 | 0 | 0 | 0 |
| glider at rest to the west end (300-900 s) | 1809 | 2412 | 1608 | NaN | NaN |
| first German shot (10-120 s) | 3.2 | 3.2 | 3.2 | 3.2 | 3.2 |
| British killed (0-3) | 37.0 | 35.0 | 29.0 | 29.2 | 36.0 |
| British K+W (3-12) | 48.5 | 49.5 | 41.2 | 44.8 | 51.5 |
| garrison breaks (0.6-1) | 0 | 0 | 0 | 0 | 0 |
| prisoners (1-15) | **3.0** | **2.5** | **3.5** | **3.0** | **4.0** |
| range of the first knock-out (10-50 m) | NaN | 65 | 85 | **35** | NaN |
| vehicles knocked out (0.7-1.5) | 0 | 0.25 | 0.25 | 0.25 | 0 |
| PIAT bombs (1-2) | 0 | 0.25 | 0.50 | 0.25 | 0 |
| German K+W (3-20) | **14.5** | **16.5** | **15.5** | **16.5** | **16.8** |
| bands met (of 12) | 2 | 2 | 2 | 3 | 2 |

Merville (held out; staged 1944-british at 1e68a56, validation and weapons as committed; bands
frozen):

| band (h) | off | all5 |
|---|---|---|
| battery overrun (0.6-1) | 0 | 0 |
| British K+W+M (30-75) | **57.8** | **61.2** |
| British share (0.2-0.5) | 0.54 | 0.57 |
| British hit by mines (1-10) | **2.75** | **2.75** |
| Germans surrendering (15-45) | 9.75 | 6.50 |
| garrison inside the wire hit or taken (0.5-1) | 0.36 | 0.34 |

Bénouville with O3's readiness on (`READINESS` set to 1 in the staged pack's `[params]`, a copy of
HEAD's pack at 5388ba1 with the garrison asleep but for the sentries; 4 seeds, 15 bands): off
2 of 15, all5 1 of 15; British K+W 52.0 -> 60.8, killed 34.5 -> 42.5, prisoners 0.75 -> 0.25.
The first German shot is still at 3.2 s in both: the sentries fire at once, and the rush then goes
into a garrison already awake. A rush "by surprise" would hold the attacker's fire and close in
silence until it is discovered. That is not built (§12.9).

drill-wire-cutters (held out; 4 seeds): share of the squad through the wire (0.8-1): off 0.71,
`I8_DEPLOY` **0.98**, all4 **0.98**; time to a cut lane 307 s in all three (ok).

Brécourt, Brécourt-real and Omaha Dog White (1944, 4 seeds, at 766b20b):

| band | off | plan | all5 |
|---|---|---|---|
| brecourt: position taken (0.5-1) | 0 | 0 | 0 |
| brecourt: US incapacitated (1-5) | 9.50 | 8.25 | 9.50 |
| brecourt: German incapacitated (15-40) | 3.0 | 3.0 | 3.0 |
| brecourt: prisoners (3-12, h) | 0.25 | 0.25 | 0.00 |
| brecourt-real: two guns destroyed (0.5-1) | 0 | 0 | 0 |
| brecourt-real: US incapacitated (1-5) | 5.50 | 5.50 | **4.50** |
| brecourt-real: German incapacitated (15-40) | **15.8** | **15.8** | **19.5** |
| brecourt-real: ratio (2-15) | **2.86** | **2.86** | **4.33** |
| brecourt-real: prisoners (3-12) | **3.25** | **3.25** | **5.25** |
| omaha-dog-white: platoon incapacitated (0-6) | 6.50 | 6.50 | 7.75 |
| omaha-dog-white: the other three bands | ok | ok | ok |

Read: the renewal does what it says at Darwin Hill (the attack goes in again: Argentine losses and
prisoners up, two of twelve bands) and pays for it with A Coy's men, as the sheet warned: the
same men against the same trenches. The rush and the bound's route change nothing at Bénouville
beyond the noise: the decision is now right (no deliberate attack, "follow me"), the men's bounds
still do not carry them (§12.9). The deploy closes the drill's band. The repair of the plan
passing is neutral where it was harmful.
Panel (`tools/panel run --runs 4 --only-pack 1944,1916,1973,1943-pacific`, about 59 CPU-min a
side). Off: 766b20b, `docs/panel/i8-off-766b20b.json`. On: e3aa2c9 = 766b20b with `I8_DEPLOY`,
`I8_BOUND_ROUTE` and `I8_PLAN_HEARD` compiled on, `docs/panel/i8-on-e3aa2c9.json`. The
environment does not enter the result cache's key, so the on side is its own build. Off: 30 of 52
bands (held-out 8 of 18). On: 30 of 52 (held-out 9 of 18).

Two bands changed status:
- drill-wire-cutters, share through: 0.71 MISS -> 0.98 ok (held out).
- singling, US mediums lost (of 7): 2.00 ok -> 2.25 MISS. This is the same band that I7's switch
  moved (docs/31 §11.7). It sits at its edge. Other values moved within their bands: singling
  prisoners 14.2 -> 10.8, US men 6.8 -> 9.2, la-fiere tanks 2.75 -> 2.50, the 1916 belt drill
  0.84 -> 0.94.

Values that changed without a change of status:
- brecourt prisoners 0.25 -> 0;
- the raid share 0.43 -> 0.47;
- drill-mine-blunder 1.0 -> 1.25.

### 12.9 What is on, and what remains

Nothing is on by default. The rule: on only what the panel and both held-out encounters
support. The renewal (`I8_RENEW`) gains two Darwin Hill bands and costs A Coy six more men: the
sheet's warning, not a support. The rush (`I8_RUSH`) and the bound's route (`I8_BOUND_ROUTE`)
move no Bénouville band. The deploy (`I8_DEPLOY`) closes the drill's band but was not measured
alone on the two held-out battles. The plan repair (`I8_PLAN_HEARD`) is neutral. The panel with the three
repairs on is 30 of 52 either way: it gains the drill's band and loses Singling's US mediums
(2.00 -> 2.25, the band's edge). None goes on. `I8_DEPLOY` alone is the first candidate. It
needs Singling run with it alone, to see which of the three moved the tanks.

What remains:
- **Bénouville: the sections do not move during their rushes.** 25 Pln's 2 and 3 Sections
  alternate "my half rushes" and "covering" for ten minutes and end within 10 m of where they
  started, nerve steady. Their objective is across the canal, with the bridge as the only way.
  Neither the decision (§12.3) nor the bound's end (§12.6) reaches the cause. Next step: trace a
  man's motion in the kernel (`Motion::Go` with `Pace::Rush` to an end across the canal: the
  route, the posture change at every 4 s phase, the going of the patch he lies in).
- **The rush should read an order that says so** (the coordinator, from Merville: parties with
  named objectives rushing in the dark). `Task::Assault` has no manner field. The design: an
  `immediate` (or `by surprise`) flag on the assault order, set in the scenario. It holds the
  base of fire silent until the assault is discovered or a signal (O3's finding: at Haukila and
  Bénouville the attacker's own fire is the alarm), and makes the squad go in at once whatever
  the distance. This is a change in rb-core's `Task` and the data reader, not built here.
- **Orders take no time** (Merville: the wire breached at 100 s against 15-30 min). A renewal costs
  the time to make, give and pass the order on. The sheet (docs/42 §32) has no order times. Its
  one rate is the night attack's 100 yd in 6-10 minutes (FM 7-10 1944 par. 38d, A). For the
  command delays it points to docs/42 §21's (D).
- **Renewal by a fresh direction.** The sources' renewal is the reserve on a flank, not the same
  men at the same point. `renew` picks a covered approach only where the map has one. A flank
  manoeuvre with the reserve is the sourced form.
- **The prisoners** (Brécourt, Merville): `I5_POST_GIVES_UP` never fires at Brécourt (§12.1 b),
  because no assault reaches a post. A work entered by the enemy is the missing case only after
  the assault gets there.
- **SUPP_LAW:** my rules read the enemy's silence through belief (`last_fired`), not
  `Nerve::down_until`. They neither need the law nor are broken by it. Whether it can come on is
  not settled by these runs: none was made with it on (budget). The assault that waits for the
  position to be down is the "by surprise / immediate" order above, and the law's natural reader.
- **Ammunition levelled at a reorganisation** (I7, docs/31 §11.3): passing the word down from the
  platoon's Consolidate and the company's Reorganise is not three lines beside the renewal (it
  needs the word's addressees and the platoon's phase hook). Left.

## 13. Round nine (agent I9): the sight kept set, the opening range by light and order; Singling's tanks

Sources: docs/42 §29 (sights and ranging: SCHV 1909 §§23, 132, 147-152; MR 1909 ¶¶161, 281-283,
305, 314, 325; FM 23-5 1940 §§82, 157; AMRL; GLEAVES 1909; GRANT-2, LANDOR, TIGER, STNAZ,
STEEVENS) and §31 (fire control: IDR 1911 ¶¶249, 323, 404; FM 7-10 1942-1949).

### 13.1 Singling's tanks under the rate of fire (I7's open question)

Traced at seed 1 with `I7_FIRE_RATE` off and on (I7's rbq 7773, 7774). In five sentences:

1. The first difference is not a shot but a message: the German squad leaders' `FireRate(Slow)`
   shouts at 0:24 and 1:08 take ids from the one message counter, so every later message is
   renumbered and every later reception drawn anew (76 rate orders in the run).
2. The first difference of behaviour follows from that draw: the US platoon leader's "Forward"
   reaches the 2nd Squad at 1:25 instead of 1:34; it goes forward instead of halting, and the
   tanks breach the hedges earlier.
3. The mediums added to the losses fall to the German armour and to the close-range launchers
   (Hauptman to the Panther on the ridge at 1,208 m, Farese to a Panzerfaust at 56 m, Hayward to
   the Panzerschreck at 22 m), not to riflemen kept slow: the share lost to infantry AT is 0.19
   off and on.
4. The band misses with the rule off as well: US mediums lost 3.12 off and 4.62 on over 8 seeds
   (rbq 7815, 7816; band 0-2), 3.83 off over 24 (rbq 7853); I7's 2.00 on 4 seeds was a lucky draw.
5. The band's battle is the larger part (the off model misses it on 24 seeds), but the rule
   adds about 1.5 mediums lost on the same 8 seeds, more than seed noise, by a path seed 1 shows
   only as chaos; the trace also showed two faults of the rule, repaired (commit 2e64367, read
   only with the switch on), which do not close the gap.

The two faults: (a) a slow rate ordered in the fire fight stayed in force through the assault
and the clearing, which are not `in_fight`, and its ceasing blocked area fire there: a man with
`assault_fire` now fires at will and does not cease (FM 7-10 1944 ¶149, "fire control must be
released to the individual skirmishers"; IDR 1911 ¶255); (b) the 1st Squad's leader called rapid
and slow by turns every 15 to 17 s from 8:53 to 12:06, because the spent rapid rate was renewed
the moment the need lapsed: it is now renewed only after `rapid_s` (120 s, I38) without the need
(FM 7-10 1944's "for two minutes"). With the repairs, I7's rule alone, seeds 1-8 (rbq 8409-8429, 1 cpu each): US mediums lost 4.75
(off 3.12, unrepaired 4.62), US men incapacitated 16.25 (off 10.9), share lost to infantry AT
0.17. The repairs are right by the sources and change nothing that the band reads; the rate stays
off. What remains is the cause of the 1.5 mediums, to be traced over the seeds that differ most.

### 13.2 The sight is a state (`I9_SIGHT`, off by default)

One mechanism for any rifle or machine gun of any army, docs/42 §29.4 as written:

1. **The setting is kept.** rb-core `WeaponState::sight_m`: the range his sight is set to. Set
   by the man (`Act::Sight`), read by rb-effects `ballistics` in place of the fresh judgment of
   each shot (the path of that setting, whatever the range now: a sight left high passes over a
   closing target by the trajectory alone, §29.4 item 4). With none set (the switch off, or a man
   who has not fired) every shot is sighted as before.
2. **Who sets it.** Beyond the doctrine's `individual_fire_max_m` fire is collective: the squad
   leader judges the range of the enemy he sees (log-sd `LEADER_RANGE_LOGSD` 0.15, MR 1909 ¶305,
   GLEAVES; B), sets it on the graduation (`SIGHT_STEP_M` 50 m, SCHV §23) and orders it by voice
   (`Command::Sight(m)`, IDR 1911 ¶249 "announces the sight setting"; SCHV §§147-148); he orders
   a new one when the range he judges is `SIGHT_REORDER_M` 100 m from the one in force (SCHV §150's
   step; D as the trigger), at most every 15 s. When the enemy is inside the individual range he
   orders the battle sight once (GLEAVES: "Chief of Platoon orders 'Battle Sight'"); against
   horsemen he orders nothing new inside `no_reset_mounted_m` (SCHV §152: 700 m, MR 1909 ¶161:
   700 yd, A). Never while his order holds the squad's fire. A man opening fire sets the setting
   ordered, or his own: his battle sight (his weapon's zero) when he judges the range (log-sd
   0.30, AMRL) within his own range, else the range he judges.
3. **Set again only by an order carried out or by the man.** A setting ordered is carried out
   `SIGHT_RESET_DELAY_S` 10 s after it is heard with `SIGHT_RESET_P` 0.8 (GLEAVES: "many men ...
   failed to lower their sights as instructed"), 0.1 against a fast closer (the nearest enemy he sees
   closing faster than `FAST_CLOSER_MPS` 4 m/s, judged over 2 s or more: GRANT-2, LANDOR, TIGER,
   STNAZ); with no order a man re-sets to his own
   judgment with `SIGHT_SELF_RESET_P` 0.05 every 30 s (STEEVENS's static defence as the upper
   case), falling in the same ratio against a fast closer. Nothing returns it to the battle sight
   by itself (the old automatic return inside 350 m is not used for a kept sight).
4. **On the mark.** rb-sim `Stats::shot_sight` and the Shot mark's `other` carry the setting; a
   band selects shots by it (`sight_min_m`, `sight_max_m`, rb-harness `validate::events`).
   Beersheba's band #10 ("share of defender rifle shots at targets within 400 m fired with the
   sight set at 700 m or more") is readable now; its text stays a comment in the held-out file
   (not edited here) and was read with a staged copy of the band written as the comment says.

Not built: the fall of shot seen (dust, water) as the leader's correction (SCHV §150's ±200 m on
no effect): the leader corrects by his judgment of the range only; "when in doubt the shorter
sight" (SCHV §148); per-cartridge path tables (the model's own trajectory is used).

### 13.3 The opening range by light, weapon and order (`I9_OPEN_RANGE`, off by default)

A doctrine may say for which condition its `open_range_m` was stated: `[doctrine.<id>.fire_order]
open_range_for = "night"` (default "any": the table is a hold in every light, as the FM 7-10
defence held to 500 yd is). The 1916 pack's British table says in its own words "opening ranges
by weapon at night ... night fire was held to close range", and the German one inherits it; both
now say `open_range_for = "night"`. With the switch on, for such a doctrine:

- the rifle and carbine open on the man's own initiative at `individual_fire_max_m` (1916 British
  549 m, MR 1909 ¶314; German 400 m, SCHV §132; A), and beyond it, to the weapon's `max_range_m`,
  only when his leader has ordered a collective setting beyond it (§13.2: the order that names a
  range opens the collective fire);
- a machine gun, fired on its commander's order, opens as soon as it can reach (its `max_range_m`):
  IDR 1911 ¶¶323, 404, "fire is opened as soon as it is possible to break up the enemy's
  formation ... modified to suit the ammunition supply" (A for the principle; C for the MG);
- at night nothing changes by rule: only a contact the man knows for an enemy is a target, and
  the senses give how far that is in this light (no second model of seeing).

A doctrine that states no `individual_fire_max_m`, or whose table is a hold in every light (every
1944, 1973, 1943-pacific doctrine), is unchanged.

### 13.4 Identity

With both switches off (and `I7_FIRE_RATE` off) the fingerprint state is identical to the base
binary's (d6f55c9) on 12 of 12 scenarios at seed 1, 300 s: 1944 7 of 7, 1916 2 of 2, 1973 1 of
1, 1943-pacific 2 of 2 (rbq 7892-7895). The repair commit (2e64367): 1944 7 of 7, 1916 2 of 2
(rbq 8204, 8205). The `r_est` draw in ballistics is kept whether or not a setting is read, so
the random stream does not move with `I9_SIGHT`.

### 13.5 Measurements (both rules on against off, H1's switches off throughout)

**raid-1916, 8 seeds (the opening range's first test: a night raid must not move).** Party back
out 0.75 / 0.75 (band 0.50-1.00); prisoners 5.5 / 6.0; raiders lost share 0.49 / 0.46 (band
0-0.25, MISS both); hits within 183 m 1.00 / 0.99 (rbq 7896, 7897). Within noise: at night the
men open where they know an enemy, as before. (The panel's 4 runs with all three rules: 0.43 ->
0.24, MISS -> ok, against I8's off panel; read as noise until more seeds say otherwise.)

**Flers D1, 4 runs, held out (rbq 7940, 7941).** Hop Alley taken 0 / 0 (MISS both); German
garrison hit, broken or taken 9.75 / 10.0 (ok); KOYLI bombers hit 14.5 / 18.5 (band 0-15, **ok ->
MISS**); D1 knocked out 0 / 0. The garrison opening by day at the individual range hits more of
the attackers crossing to it: the direction the rule predicts, and a held-out band lost.

**Beersheba, 8 seeds, held out (rbq 7900 off, 7901 on; pack, scenario and bands not edited;
band #10 read from a staged copy written as the file's comment says).**

| band | off | on | band range |
|---|---|---|---|
| #4 Light Horse killed | 55.5 | 60.1 | 26-40 MISS / MISS |
| #5 killed + wounded | 141.0 | 144.0 | 52-85 MISS / MISS |
| #6 per rider | 0.27 | 0.29 | 0.06-0.17 MISS / MISS |
| killed / (killed + wounded) | 0.46 | 0.48 | 0.38-0.60 ok / ok |
| #8 approach hits within 800 m, share | 0.97 | 0.93 | 0-0.35 MISS / MISS |
| #10 shots within 400 m with the sight at 700 m or more (staged) | 0.00 | 0.13 | 0.50-1.00 MISS / MISS |
| #11 range of the first rifle fire, m | 384 | 1,149 | 800-2,000 **MISS -> ok** |
| riders passing the works mounted | 0.23 | 0.14 | 0.30-0.70 MISS / MISS |
| killed within 50 m of the trenches | 0.73 | 0.68 | 0.60-1.00 ok / ok |

The opening range moves the first fire into the band (the leader's collective setting opens fire
at ~1,100 m), and the sight is now readable and sometimes left high (0.13 of the shots within
400 m), but the losses do not fall: most shots within 400 m are still fired at a setting near
the range (a man who opens late sets his own battle sight; an order carried out at 0.8), so the
riders are still hit inside 800 m (0.93), and the opening at 1,100 m adds hits far out without
taking any away close in.

With the repair of the fast closer (2e64367: the nearest enemy's closing, not the aimed man's),
seeds 1-4, 1 cpu each (rbq 8376, 8385, 8394, 8402): sight at 700 m or more 0.26 (band
0.50-1.00, MISS), first rifle fire 1,138 m (ok), approach hits within 800 m 0.91, Light Horse
killed 64.8 and killed and wounded 146.5 (MISS), riders passing mounted 0.16. More sights are left high; the
losses do not move.

**At the walk against at the gallop** (variants generated by the committed gen.py, 2 seeds each;
rbq 7903 off, 7904 on): the regiment at the gallop, Light Horse killed and wounded 87.5 off,
70.5 on; at the walk 15.5 off, 12.0 on (the walk fails in both: 0 of 2 reach the works).
Approach hits within 800 m: gallop 0.97 -> 0.90, walk 0.94 -> 0.60; sight at 700 m or more
within 400 m: gallop 0.00 -> 0.13, walk 0.00 -> 0.28. In this candidate the walk kept sights
high more often than the gallop, the opposite of the sources: a man judged the closing speed of
the rider he aimed at, and every change of target reset it. Repaired in 2e64367 (the nearest
enemy's closing speed: a line of riders is one fast closer).
After it (rbq 8203, 8559, 8560): the gallop 77.0 killed and wounded, sights high 0.21; the walk
15.0, sights high 0.63 of a few shots. The pair does not answer whether speed saves men here: the
regiment at the walk never comes within 400 m (it is stopped short in every run, off and on), so
the two are not the same fight at different speeds.

**Little Round Top on the real ground, 2 seeds:** identical off and on in every value (the
1863 close-order controller does not take the individual's fire path). Haukila (1940, night, wip, held out), 2 seeds, the sight on
(rbq 8637, 8639 off; 8638, 8640 on): 2 of 5 bands met off and on; Finnish losses 0.41 -> 0.37
(band 0-0.10, MISS); the first Soviet shot at 4.4 -> 2.5 m (band 0-150, ok); the road segment
not taken in any run. No change beyond noise: at night the man fires where he knows an enemy.

**The panel, 1944, 1916, 1973, 1943-pacific, 4 runs, all three rules on** (`docs/panel/i9-on-c2a4708.json`,
started 21:39 UTC; the "before" is I8's all-off panel `i8-off-766b20b.json` of 20:49, the same
code with the switches off, and I7's `i7-on-17808d1.json`). Bands that changed status against
the off panel: Singling US mediums lost 2.00 -> 4.75 (ok -> MISS); raid-1916 raiders lost 0.43 ->
0.24 (MISS -> ok); drill-mine-lane two bands MISS -> ok (the swept lane: not touched by fire, a
change in HEAD since 766b20b, not these rules). Against I7's on panel: Brécourt US incapacitated
5.00 -> 6.75 (ok -> MISS), Omaha Dog White platoon incapacitated 3.50 -> 7.50 (ok -> MISS). Valley
of Tears was run apart, seeds 1-2 in 1-cpu jobs (rbq 8373, 8381): 4 of 6 both, as off (the two
perforation-range bands miss as before; armour only, no rule of this round reads it). The panel
without it (and without drill-supp-trial-pass, new since the off panel): 26 of 46 met off, 28 of
46 on; drill-mine-lane's two gains are not these rules', so the rules' own count is even
(Singling's mediums lost, raid-1916's raiders' losses gained).

### 13.6 What is on, and what remains

Nothing is switched on. `I9_OPEN_RANGE` meets Beersheba's first fire (#11, held out) but loses
Flers' KOYLI band (held out) and moves no loss band at Beersheba; `I9_SIGHT` makes band #10
readable and moves it 0.00 -> 0.13 of a 0.50 band; I7's rate, repaired, still loses Singling's
mediums band (by the chaos of renumbered messages more than by the rate). Rows I45-I50 queued.

Remaining: the leader's correction from the fall of shot (docs/42 §29's SCHV §150, ±200 m on no
effect) is not built: it needs the strike seen, which the senses do not give yet; the message
ids from one global counter make any extra order a chaos amplifier (a per-sender stream would
keep the draws of others' messages); the rate a base of fire keeps to hold its target down
(docs/50 §5) and a German MG's ordered rates were not reached.

## 14. Round ten (agent I10): the rush that does not carry, the place beyond a wall, I8's repairs one by one

I8 left four things (§12.9): Bénouville's sections rushing in place, K6's bridge drill, which of
its three repairs moved Singling, and the assault order that says how it is made. All runs here
are one binary (the candidate named in each table), switches set in the `[params]` of staged pack
copies, one seed a job at 1 cpu.

### 14.1 Bénouville: why the sections do not move (trace, HEAD's frozen file, seed 1, 600 s)

A replay at 1 Hz (2e64367, staged 1944-british) of 25 Pln's 2 and 3 Sections from the whistle
(3:46) to 10:00, the men's track against their reason and the ground under them:
- **Time spent.** Of the twelve men's time: "my half rushes" or "bounding" 25 %, "covering the
  other half" 25 %, base of fire 20 %, "get down: fighting from where I am" 16 %, "under fire:
  getting down" 7 %, buddy aid 3 %. Nerve steady nearly throughout.
- **On land a rush barely carries.** In the seconds a man is in his half's rush he goes 0.78 m/s
  on average; 39 % of those seconds he is getting up (the kernel's `ChangingPosture`, prone to
  standing 1.5 s times his agility factor under load: rb-sim kernel `change_posture`), and the
  4 s phase (`individual::BOUND_S`) then ends and he lies down (1 s). A rush meant to cover
  `BOUND_M` 18 m covers 3-5 m. This is general (every fire and movement in the model), not
  Bénouville's: the bound's time and length are stated without the time the body takes to rise.
  The 4 s is the maxim "I'm up, he sees me, I'm down", which includes the rise; the 18 m is
  not reachable inside it at 4.2 m/s once 1.5-2.2 s go to rising.
- **The ground on the lane is water drawn as slow going.** The frozen file draws the modern
  canal's 66 m of water as open ground of going 0.05 (docs/51 §2), and the attack's lane from
  the landing zone toward the objective on the west bank runs into it south of the bridge. Men
  in it moved 0.08 m/s in their rush seconds (0.04 m/s over all their time) against 0.78 (0.2)
  on land; at 600 s 5 of the 12 were in the
  water, 30-60 m south of the bridge's east end, wading toward the unclimbable wall in the bed.
  Nothing routes round slow ground: the route graph (`rb_core::nav`) knows walls only, and
  `I8_BOUND_ROUTE` turns a bound only when its line is barred (infinite cost), not when it is
  slow. A defect of the file (the water should refuse a man and the deck be a bridge: E18's
  restatement, K6's `[[map.water]]` and `[[map.bridge]]`), and a missing general mechanism (a
  route that weighs the going: not built).
- **The near-side rule is not what held them**, as far as the geometry of their places at the
  whistle says (bounds of 18 m down the lane from them, not traced in the kernel): no bound's
  end falls within 5 m beyond a wall the straight line crosses, but one (2 m beyond the Horsa 91
  wreck, a 2.2 m timber body a man can climb: "at the wall" there is right, switch or not).

So the "rush in place" is three things at once: the rise eating the rush (general, doctrine and
kernel together), the water as slow ground across the lane (the file), and the fire reactions.
I8's seed-1 picture ("within 10 m in ten minutes") is the same men a few commits earlier.

### 14.2 The place beyond a wall nobody crosses (`I10_WALL_PLACE`, rb-sim kernel walls.rs; off)

K7's trace of K6's bridge drill (drill-kit-ground, seed 1, 1,500 s) found the kernel's
"at the wall" rule (`walls::near_side`: a destination within `NEAR_M` 5 m beyond a wall that costs
over `SHORT_M` 20 m of extra going is taken as the near side of the wall) stopping a man whose
place was beyond something no man crosses, and a scout inside the store his place lay beyond.
The rule was tuned on hedgerow for slots that fall across a hedge (2cdeeba, docs/36): there it is
right, a man in line along a hedge stops at it. It is wrong when nobody can cross the wall: the
place is on the other side, and he gets there by the way round, as his leader did.

The rule: with `I10_WALL_PLACE` on, a wall no man can climb (`Wall::climb_s` none: deep water's
edge, a building's walls, a stone wall over 2.2 m) is never "at the wall"; a place beyond it is
reached by the route (a bridge, a gap, a door). A wall he could climb (a hedge, a field wall, a
wreck) keeps the old rule. No new number. Grade C for the rule (a place across a river is reached
by the bridge: FM 7-10 1944, the squad advances by the routes the ground allows; the manuals do
not consider a slot across a wall); it subsumes K7's line (a wall of no height). Read by the
kernel through `rb_doctrine::cavalry::switch_on` (the switch lives in rb-doctrine util.rs so a
pack's `[params]` sets it).

Tests: `kernel::walls::tests::a_man_stops_short_at_a_wall_he_could_cross_not_at_one_nobody_crosses`
(near_side on a hedge, a 1 m and a 3 m stone wall, deep water's edge, the switch on and off);
crates/sim/tests/rush_beyond_a_wall.rs: six men rushing every other 4 s to points 3 m beyond a
200 m line with one 4 m gap 50 m off: a 3 m stone wall and deep water's edge, 0 of 6 arrive with
the switch off, 6 of 6 with it on; a hedge, 0 and 0 (still a place to stop at).
A third case (`the_file_crosses_by_the_bridge`: four men south of a canal with a 4 m bridge, their
places just beyond the north edge, the tail of K7's file) prints its trace and asserts nothing in
the committed candidate: it was built and passed (rbq 8744) but its output was not read before
the queue's local work stopped at 23:19 (§14.3).

**Identity.** `rb fingerprint --mode state`, seed 1, 300 s, the twelve scenarios of §12.7, the
candidate with the switch on against its parent's code: 11 of 12 IDENTICAL; brecourt-real
differs (its Le Grand Chemin houses are stone walls 6 m high a man cannot climb: a place beyond a
house wall is now reached round the house instead of at the wall). Hence the switch, off.
Brécourt-real (4 seeds, the same binary, the switch off and on in the staged pack): German
incapacitated 15.75 -> 16.00 (15-40), prisoners 3.25 -> 3.00 (3-12), US incapacitated 5.50 -> 6.50
(1-5, a miss either way), guns 0 -> 0. No status changes; the one band that moves moves the wrong
way by one man. The switch stays off: it is measured on no panel.

### 14.3 The bridge drill (task of K6, K7)

Same binary (candidate 2, c6fe16c), drill-kit-ground to 1,500 s, men across the canal (y > 352)
of 12: seed 1 off 5, on 6; seed 2 off 5, on 5. With the switch on, the man whose place lay a
metre beyond the north edge at the deck's end now steps off the deck (the near-side case K7
found); the rest of the file's tail does not move. The tail is held by something else: from
160-234 s man 7 stands at (76, 314) and man 8 at (35, 337), 3-26 m south of the canal and away
from the bridge, both "keeping place and interval in formation", and men 9-11 keep station on
man 8 ("keeping touch: halted, waiting for the man behind" and "station on the man ahead").
The near-side rule cannot be it for them: with water the spot it would give lies in the canal
and crosses the near edge, so it returns none. My reading, not tested: their file places fall
in the water itself, a place no route reaches, and the kernel then approaches "as near as he
can" (`nav::route_near` -> the reachable node nearest the place, with `short`), which stops him
on the near bank. If so, the repair is the place, not the walk: a file's places behind a leader
who has crossed by a bridge lie along his track (the way he went), not on the straight line
behind him. The case in rush_beyond_a_wall.rs prints the trace to settle it when tests run
again. The scout in the store (man 3, "scout: leading the squad", inside the store from about
100 s to the end) is not moved by the switch either (in both seeds).

### 14.4 Which of I8's repairs moved Singling (4 seeds each; one binary, 2e64367)

| band | off | `I8_DEPLOY` | `I8_BOUND_ROUTE` | `I8_PLAN_HEARD` | all three |
|---|---|---|---|---|---|
| singling: US mediums lost (0-2) | **2.00** | **2.00** | **2.00** | 2.25 | 2.25 |
| singling: Germans who gave themselves up (5-40) | **14.25** | **14.25** | **14.25** | **11.00** | **10.75** |
| singling: US men incapacitated (5-20) | **6.75** | **6.75** | **7.50** | **8.75** | **9.25** |
| singling: share lost to infantry AT (0-0.25) | **0.13** | **0.13** | **0.13** | **0.19** | **0.19** |
| singling: US crewmen hit per tank lost (1.5-3.5) | **1.88** | **1.88** | **1.88** | **2.11** | **2.11** |
| drill-wire-cutters: share through the wire (0.8-1) | 0.71 | **0.98** | 0.71 | 0.71 | **0.98** |
| la-fiere: French tanks lost (1.5-3) | **2.75** | **2.50** | **2.75** | **2.75** | **2.50** |
| raid-1916: party back out (0.5-1) | **0.75** | **1.00** | **0.75** | **0.75** | **1.00** |
| raid-1916: raiders hit or taken (0-0.25) | 0.43 | 0.47 | 0.43 | 0.43 | 0.47 |
| raid-1916: prisoners (1-15) | **7.75** | **7.50** | **7.75** | **7.75** | **7.75** |

(Other bands of these scenarios equal in every column: singling AFVs 1.75, village 0;
wire-cutters lane 305 s; la-fiere first strike 155 m and the bridge 0.)

`I8_PLAN_HEARD` alone is what moved Singling's mediums (2.00 -> 2.25, the band's edge) and its
prisoners and US men. The verdicts:
- `I8_DEPLOY`: **a candidate to be on for the final run.** It gains the held-out drill's band
  (0.71 -> 0.98) and the raid's back-out (0.75 -> 1.00), moves La Fière inside its band and no
  band for the worse here; the raid's hit share (0.43 -> 0.47) is a miss either way. Not
  measured on Darwin Hill alone (I8's "all4" carried it with the renewal).
- `I8_BOUND_ROUTE`: neutral on these four (Singling's US men 6.75 -> 7.50 inside the band); a
  repair of a defect: a candidate to be on, with `I10_WALL_PLACE`, on maps whose water refuses.
- `I8_PLAN_HEARD`: **off.** It costs Singling's mediums band; its repair is neutral elsewhere
  (§12.8).

### 14.5 Bénouville, 4 seeds, the frozen bands; and the restated file

One binary (candidate 2, c6fe16c, `I10_WALL_PLACE` on by its default there), the frozen file
and bands, staged 1944-british, 4 seeds (2 for the last column). "off": `I10_WALL_PLACE` = 0;
"repair": on; "+ I8": on with `I8_RUSH` and `I8_BOUND_ROUTE`; "+ O4": as "+ I8" with O4's and
O3's switches (`READINESS`, `IDENT_BY_LIGHT`, `IDENT_CHALLENGE`, `IDENT_FRONT_NIGHT`,
`READINESS_ROUSE`, `NIGHT_EDGE_POSTURE`). I8's columns at its HEAD: off 2 of 12, British K+W
48.5, bridge at 1,809 s.

| band (held out) | off | repair | + I8 | + O4 (2 seeds) |
|---|---|---|---|---|
| canal bridge taken and held (0.7-1) | 0 | 0 | 0 | 0 |
| glider 91 at rest to the west end held (300-900 s) | 1809 (1 of 4) | 1830 (1 of 4) | 1789 (1 of 4) | none |
| first German shot or flare (10-120 s) | 3.25 | 3.25 | 3.25 | **19.0** |
| British killed (0-3) | 32.8 | 36.8 | 41.3 | 42.0 |
| British K+W (3-12) | 42.8 | 51.3 | 58.8 | 53.0 |
| British K+W per man engaged (0.03-0.11) | 0.40 | 0.48 | 0.55 | 0.50 |
| German K+W (3-20) | **14.8** | **15.0** | **16.8** | **13.5** |
| prisoners (1-15) | **2.75** | **3.00** | **2.75** | **1.00** |
| garrison breaks (0.6-1) | 0 | 0 | 0 | 0 |
| officers and sergeants hit in 900 s (2-4) | 0.25 | 0.25 | 0.50 | 0.50 |
| 25 Pln reaches its objective, officer fallen (0.8-1) | 0 | 0 | **1.00** | **1.00** |
| 24 Pln, the same (0.8-1) | n/a | 0 | n/a | **1.00** |
| 14 Pln, the same (0.8-1) | n/a | 0 | 0 | 0.50 |
| vehicles knocked out, PIAT bombs, first knock-out range | 0, n/a, n/a | the same | the same | the same |
| bands met | 2 | 2 | 3 | 5 |

Read: on the frozen file the repair moves nothing it should (the canal there is a stone wall in
a trough and slow water, not a wall at a place: §14.1); British losses rise with every column
that gets men forward, into a garrison that is awake from 3 s. With O4's sentries the first shot
waits 19 s and three platoons reach their objectives, and still nobody holds the west end.

**The restated file** (E18's, not landed: the canal as `[[map.water]]` 3.0 m deep with a 6 m
`[[map.bridge]]`; staged copy; seed 1, 900 s, replays at 1 Hz, 1 cpu each; about 7 times slower
than the frozen file): men ever on the deck by 300/600/900 s and the first times:

| column | on the deck by 300 / 600 / 900 s | first on it |
|---|---|---|
| off (`I10_WALL_PLACE` 0) | 0 / 0 / 2 | 603 s |
| repair | 0 / 0 / 1 | 697 s |
| repair + `I8_BOUND_ROUTE` | 0 / 1 / 1 | 483 s |
| repair + `I8_BOUND_ROUTE` + `I8_RUSH` | 0 / 4 / 5 | 363 s |

Nobody crosses in 900 s in any column: the men who reach the deck are hit or pinned on its east
half (the west-bank MG pit fires down its length), the furthest at 25-30 m from the east end. So
on a file whose water refuses a man, the movement no longer stops them short: they reach the
bridge, and the deck is where the fight is lost (fire, the garrison awake: O4's sentries and the
assault "by surprise" of §14.6 are the next things to put together on this file). What the repair
needs the file to say: water deep enough to refuse a man as `[[map.water]]` with a polygon and a
`[[map.bridge]]` for the crossing (not a stone wall in a trough, not slow ground), so that the
route sees the barrier and the bridge; and the deck clear of the near-side case (it is: the deck's
sides are water edges, never "at the wall" with the switch on).

Why the restated file is slow (one line, not pursued): `walls::wall_waypoint`'s fast path for
water applies only when every wall of the map is water; with the canal's ring (82 points, about
four route nodes each) beside the glider and building walls, every man whose straight line meets
any wall routes over a graph of some 300+ nodes every `REPLAN_S` 2 s, each replan computing
`walk_cost` from him and to his goal for every node (uncached) and an O(n^2) linear-scan A*.

### 14.6 Design (not built): an assault order that says how it is made

I8 named the construct (§12.9) and did not build it. This is its design: what changes, which
source states each part, what no source gives.

**The order.** rb-core `Task::Assault { obj }` gains one field, `manner: AssaultManner`, with
three values (default `Deliberate`, today's behaviour, so every file and every order made in
code reads as before):
- `Deliberate`: the fire fight first (base of fire placed, fire and movement to the assault
  position, the assault on the platoon leader's signal): FM 7-10 (1944) pars. 116-120, as now.
- `Immediate`: no base of fire placed; every squad goes in at once from where it is, whatever
  the distance, by rushes if fired on (FM 7-10 1942 par. 145, 1944 par. 154: "at the earliest
  moment that promises success and without regard to the progress of adjacent squads"; the
  Instructor's Handbook 1942 sec. 30 (e): a section in an assault position "will go in";
  docs/42 §32 (ii), A). `I8_RUSH` today infers this from the distance (`RUSH_M` 91 m); with the
  field, the order says it and the distance rule stays only for an attack ordered without one.
- `Surprise`: as `Immediate`, and every man of the attacking body, the base of fire with
  them, holds his fire until the assault is discovered or the party reaches its assault
  position (`squad::RUSH_M`, I8's 91 m, already the immediate assault's distance). Discovered
  means, as the attacking leader believes it (O4's request, docs/37 §11.7): fire at any man of
  the body (his belief `under_fire_at`, or a man of his hit), a challenge heard (the sentry's
  `Command::Halt` shout, in the record since O4), or a flare seen. The base of fire opens on
  discovery through the order's `Trigger` (a new `Trigger::Discovered`, beside the existing
  `Trigger::Signal` for a named signal), not at H-hour. Night attacks: "the bayonet only" until resistance is met, then the
  assault (FM 7-10 1944 par. 38b-d, A; the deployment at 100-200 yd and the 100 yd in 6-10 min
  are the only figures, both A, already in docs/42 §32). This is the coup de main of
  Bénouville and of the Merville parties: O3's finding that at Haukila and Bénouville the
  attacker's own fire is the alarm (docs/37 §10) is the reason for the field.

**Reading the defender's time down.** Under the suppression law (`SUPP_LAW`, docs/50 §7) a man
fired on is down for the hold (`Nerve::down_until`, about 3 s after a burst: MUELLER & PIETSCH
1978, A; 3.22 s mean with `SUPP_HOLD_DRAW`). The attacker cannot read another man's
`down_until` (truth); he reads what he believes: the position's fire silent since his own side's
last burst on it (`last_fired` of the believed enemy, the belief I5's rules already use). The
rule, for an assault inside the lift distance: the assaulting squad leader times his last rush
to start while the base of fire is still firing on the position (his belief that his own side
fired at it within the last `HOLD_S`), and the base of fire lifts or shifts at the lift
distance (I5's flank safety, §9.3, and the masked traverse of §8, which already lift on the
gunner's belief of his own men's place). Sources: "assault the moment it lifts (any delay ...
allows the enemy to man his defenses)" (FM 100-5 1944 par. 534; FM 7-10 par. 22a; H.Dv. 130/2a
Nr. 304, 468; A); "immediate covering fire over the last 200 or so yards" (Instructor's
Handbook 1942, A, OCR). The 3 s is the law's, not a new number.

**What changes in the code.** rb-core c2.rs: the field and its `Display`; rb-data scenario.rs:
the key `manner = "deliberate" | "immediate" | "surprise"` on a `task = "assault"` order and on
a plan's assault role (an unknown value is an error), and `lift_m` optional (default: the
doctrine's); rb-sim scenario_data.rs: passes it through (every `Task::Assault { obj }` built in
code gets `manner: Deliberate`); rb-doctrine platoon.rs `make_plan` (no base of fire for
`Immediate`/`Surprise`; for `Surprise` the base of fire, if any, gets `fire_at_will = false`
until discovered or signalled), squad.rs and individual.rs `bound` (go in at once), the fire
order (I7/I9: hold fire until discovered). Behind a switch, off, until measured on Bénouville,
Merville and Darwin Hill (held out), the drills of the assault, and the panel.

**What no source gives.** The time from discovery to the defenders' fire reaching full volume
(the race to the parapet of docs/42 §20 is the 1916 figure for a garrison in dugouts: 0.5-3 min,
B/C; nothing for men asleep in a bunker beside the bridge). The distance at which troops fired
on charge instead of going to ground (docs/42 §32: not found). How long an assault party waits
for a signal that does not come before it goes in on its own (no manual read gives it).

### 14.7 What is on, and what remains

Nothing is switched on. `I10_WALL_PLACE` is off (it moves Brécourt-real's fingerprint and was
measured on no panel); `I8_DEPLOY` is the candidate to go on (§14.4), `I8_PLAN_HEARD` stays off.
The code is in the candidate `refs/rb-agents/I10/cand4` (built and tested, rbq 8744: rb-doctrine
66, rb-sim lib 31, walls_routing 1, rush_beyond_a_wall 2, all passed) on d8bd02e; HEAD has since
moved only in rb-doctrine cavalry.rs (H1, independent): it lands after one build and test on HEAD.

Remains, in order:
1. **The rush that does not carry** (§14.1): a rush of `BOUND_S` 4 s from the prone gives 1.5-2.2 s
   of running after the rise, 3-5 m against `BOUND_M` 18 m, in every fire and movement. The
   sourced form is a rush by distance to the next fire position (the maxim's 3-5 s is the time
   exposed, rise included), with the other half going when the first is down. Doctrine
   (individual.rs `bound`) with the kernel's rise time; measure on the panel.
2. **A route that weighs the going** (§14.1): slow ground (deep mud, water drawn as going) is
   not avoided; a bound's lane runs into it. Kernel/core (`nav`), not doctrine.
3. **The drill's file tail** (§14.3): read the trace of `the_file_crosses_by_the_bridge`; if the
   places fall in the water, a file's places behind a leader who has crossed lie along his track.
4. **The scout inside the store** (drill-kit-ground): not the near-side rule; not traced.
5. **The deck** at Bénouville (restated file): the assault by surprise (§14.6) with O4's sentries.
