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
