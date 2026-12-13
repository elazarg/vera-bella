# 54. Lechaeum, 390 BC: Iphicrates' peltasts against the Spartan mora (agent E14)

A held-out encounter (docs/27 §1, docs/43 §8): light javelin men who will not be met, against a
formed body of heavy spearmen on the march that cannot reply. Pack `data/eras/390bc` (on classical,
not built in: `--pack DIR`, `RB_WIP=1`), scenario `lechaeum-mora` (wip). Built by agent E14 on
2026-12-13 from the dossier (docs/43 §8), the javelin's sheet (docs/42 §28), J1's missile law
(docs/49) and what the classical pack holds. No rule, pack number or scenario number was moved to
meet a band.

## 1. The pack: what it states, what it takes

`rb check-pack` (job 6923): the pack **states 15 entries with 124 numbers and takes 46 entries with
517 numbers** from classical (doctrine 3 stated + 4 taken, protection 5 stated of which 4 restate
the base's, weapon 1 + 1, role 0 + 16, load 0 + 1, params 0 + 9, physique 0 + 3, defaults.weapon
0 + 12). Of the 124 numbers stated, 52 are the classical protection tables restated unchanged only
to name their wearers (`armies`, so that the peltasts do not carry the aspis); the numbers new to
this pack are about 72: the javelin (19 fields), the pelta (5), the peltast doctrine (open, max and
interval tables, 6 close-order and 11 skirmish keys), the formed bodies (strengths, companies,
javelins carried).

| Stated | Value | Grade | Source |
|---|---|---|---|
| javelin mass | 0.35 kg | D (from B) | docs/42 §28.4: 77 g head (Šmihel, as cited by KLEJ), Polybius 6.22 |
| javelin launch speed | 22 m/s (with the loop) | D (from B) | KLEJ's ranges 31.7 / 49.2 m; Murray +26 % as cited |
| javelin Cd, calibre | 1.3, 18 mm | B, D | SEO Fig. 10a; Polybius "a finger" |
| javelin spread | 50 mrad | D (from B) | MILKS Table 2: 25 % at 10-15 m, 17 % at 20 m on a man-sized mark |
| throw interval | 3.5 s | D (from B) | JUNK p. 190 (the pilum) |
| javelins carried | 3 (1 + 2 spare) | B / C | docs/42 §28.4 (2-5, the velite); KON 1-2 |
| mora | 576 in 4 lochoi of 144 | A / B / D | XEN 4.5.12; Sekunda as cited; Lak. Pol. 11.4 (memory) |
| peltasts | 1,500 (14 companies of 100 in the chain, 1 in support) | D | KON n. 52 (1,000-4,000 cited) |
| Callias' hoplites | 600, 8 deep | D | KON pp. 94-95 (500-700) |
| no corslet | dropped | B | KON p. 109 |
| peltast drill | skirmish chain: fire_m 40 m, retire_m 25 m, bound_m 50 m, interval 3 m, never committed | D (orders A) | XEN 4.5.13, 4.5.15 |

Taken unchanged: the hoplite's dory and aspis, the aspis's 75 deg arc and 300 J (docs/42 §28.3 item
4: no trial reached; D), the helmet and greaves, every close-order and culmination number, the
nerve parameters, the physique, the load (one load per pack: the peltasts carry the hoplite's
12 kg, a finding below).

## 2. What the format could not say (findings, by owner's area)

Each with what the record needs, what the model does, and the nearest thing used.

1. **A sally by part of a formed body** (N3, bodies in close order). The record: "the polemarch
   ordered the first ten year-classes to drive off their assailants" (XEN 4.5.14), then the first
   fifteen, then with the cavalry, "again and again"; the sally runs out, turns, and walks back to
   the body, losing men on the way. The model: a formed body's charge from the halt needs a volley
   fired first (`close_order.rs` l. 499, `self.volleys > 0`: a body without missiles never charges
   from the halt); a charge runs `pursue_m` along the body's own facing and halts there (it does not
   return to its place); a body on a `move` task has no culmination at all (`culminate.rs` l. 237:
   assault only). Nothing used: the mora marches on without a sally. Wanted: a part of a body (a
   company by its place, the youngest by a flag on the man) sent at an enemy that harms it and
   cannot be closed with, chasing until it outruns its breath or `pursue_m`, then recalled to its
   place; the four sally bands (#6-#9) read it as words of command (docs/38 §13.2).
2. **A keep-out distance in any direction** (I6 open order, or N3 for the screen). The record: the
   peltasts "retire before the hoplites got near them" and "others on the flank, running along to
   reach their unprotected side" (XEN 4.5.15). The nearest construct is the Napoleonic skirmish
   chain (docs/07 §11.8): it halts at `fire_m`, falls back `bound_m` when an enemy closes within
   `retire_m`, comes on after `reform_quiet_s`. Its frame moves only along its own facing: it cannot
   run along a moving column's flank, and it sees only what lies within 70 deg of its facing.
3. **Throwing from the ground.** A skirmisher halted with no cover within `cover_m` lies prone and
   throws from there (`close_order.rs` `loose`, l. 898): a javelin man stands to throw (a posture
   per weapon: N3/I6).
4. **Javelins picked up again** (C2, ammunition as a stock): "re-used when picked up" (KON p. 100).
   C2's supply layer (ba36380) moves rounds between men and from casualties; a missile lying on the
   ground where it fell is not a stock anyone can take.
5. **Load per army** (D4/the pack schema): `[load]` is per pack (and per role); the peltasts and the
   hoplites are both `Rifleman`, so the peltasts carry the hoplite's 12 kg of bronze. A load per army
   or per formed body.
6. **The shield-bearers carrying the wounded off** (the other session's casualty carrying, C1's
   litters): "they directed the shield-bearers to take up these wounded men and carry them back to
   Lechaeum ... the only men in the regiment who were really saved" (XEN 4.5.14). The casualty
   transfer of the scenario format (`casualty_transfer`) is a one-patient drill; no party of
   non-combatants that takes the wounded out of a formed body to a place off the map.
7. **An arrival at a time and a trigger on an enemy's place** (K5, the scenario reader): the Spartan
   cavalry arrives after the second sally; Callias advances "when the mora is on the hill"; the boats
   row out when the men in Lechaeum see the mora on the hill. Triggers are a time, a signal, or the
   unit's own phase line (`TriggerDef`); none is "an enemy reaches a place". Also no horse in the
   classical pack (the napoleonic horse would have to be taken across: D4), and no boat.
8. **A year before Christ** (K5): `sun.date` takes four digits; 390 BC is written as a modern 15 June
   (the season's declination, the same within a degree).
9. **The sea as an exit** (K5): the sea is water 1.0 and 2.5 m deep (wading, then swimming); a man
   who reaches a boat or swims off is neither out nor safe in the outcome. "Some of them plunged into
   the sea" (XEN 4.5.17) can be walked into; it cannot be counted as an escape or a drowning.

## 3. The slice and its cost: what was cut

The dossier's slice is the whole action, "several hours" (KON, D) from the first javelins near D to
the flight into the sea: 576 hoplites, about 1,500 peltasts and about 600 Athenian hoplites. Cost
measured on 60 s of it at full strength (job 6924, seed 1, HEAD 3041541 with the pack at 60e6ba5):
**0.26 simulated s per wall s for 2,699 men, 1.9 GB**: an hour of the action would cost about 3.8
CPU-hours, the whole action 4-19, eight seeds 30-150. Not inside the cap (one job ~10 min, about
90 CPU-minutes in all).

The cut, decided before any longer run and for cost only:
- **In time**: the run covers the first ten minutes of the attack on the march (`[[run_limit]]`
  600 s). The sallies, the cavalry, the hill and the flight are not in the run (the sallies and the
  cavalry cannot be said anyway: §2).
- **In space, at the same density**: the peltast chain is the 750 m of it the mora meets in ten
  minutes of march (five of the fourteen chain companies and the support, 100 men to 150 m of
  chain, `formed.peltasts_slice`), not 2.1 km.
- **Callias' hoplites are not fielded**: they stood 500 m from the path until the end (XEN 4.5.17).

So the bands of the whole action (#1-#3, #10-#12) are not reached by the run and are reported as
what the slice shows, not scored. #4 and #5 (shares) are read on the slice. What the slice does
test: the javelin against the mora's right side (J1, M1's protection by arc), the chain's keep-out
(the skirmish drill), and whether a formed body on the march does anything under missiles it cannot
answer (N1-N3). The rate of loss on the slice is set against the record's rate as a check, not a
band: about 250 dead in 1-5 h (XEN 4.5.17; KON), 50-250 an hour, of which 100-150 before the hill
in 1-4 h (KON n. 112, D).

The phases as separate scenarios (the brief's other way of cutting) were not built: the sallies and
the flight need the constructs of §2 (1, 7, 9) before a scenario of them would test anything but
their absence.

## 4. The claims table

| Claim | Source | Status | Sets |
|---|---|---|---|
| mora about 600, marching back to Lechaeum without its cavalry | XEN 4.5.12 | attested (A) | `formed.mora` 576, `move` to the way to Lechaeum |
| peltasts attack its unshielded (right) side | XEN 4.5.13-14 | attested (A) | the chain on the south-east of the path |
| peltasts retire before the hoplites come near; return when they turn | XEN 4.5.15 | attested (A) | the skirmish drill (retire_m, bound_m, reform_quiet_s; numbers D) |
| peltasts about 1,500 | KON n. 52 (1,000-4,000 as cited) | inferred (D) | 1,500 |
| javelins 1-2 each, re-used | KON pp. 100, 109 | inferred (C/D) | 3 carried (docs/42 §28.4), no re-use |
| javelin 0.35 kg, 22 m/s with the loop, Cd 1.3 | docs/42 §28 | B/D | weapon |
| aspis stops a javelin (300 J) | classical pack; docs/42 §28.3 item 4 | estimate (D) | protection (inherited) |
| no corslet in 390 | KON p. 109 | B | dropped |
| Callias formed not far from the city, near C | XEN 4.5.14; KON pp. 91-93 | attested / inferred | `defend` at C |
| start near D at midday, clear day | KON pp. 92, 97, p. 90 n. 46 | inferred (D) | `at`, `sun` |
| the plain falls 1:100 north; the spur; the shore | SRTM profile (docs/43 §8.3) | B (formula D) | `height`, `[[map.water]]` |

## 5. The claim record (docs/18 §7): frozen before the first run

**Bands** (validation.toml, held out, committed at 60e6ba5 before any run longer than 60 s): the
twelve of docs/panel/claims-next.toml, ranges unchanged; eight read (side_broke, side_count killed,
killed share, attackers' killed share, the hand-to-hand share as blade/blunt kills per kill, the
time to the break, the share killed after the break, the distance from D at the break); the four
sally bands kept as comments (no construct).

**Seen before this was written** (not blind, said so): the 60 s cost run at full strength (job 6924):
203 javelins thrown from 4.5 s, the first at 37.4 m, 65 hits on the mora (3.1 javelins a hit, hits
at 28-42 m), 4 killed, 23 incapacitated, 56 wounded and on their feet; no peltast touched.

**What I expect** (from the code and that minute, before the 600 s runs):
1. The mora marches on at its pace and does nothing else: a body on `move` has no culmination, and
   no charge from the halt without a volley (§2.1). No sally, so the four sally bands have nothing
   to read and the hand-to-hand share is 0.
2. Each stretch of the chain throws its three javelins a man in the first 10-20 s it is in reach,
   then has nothing (no picking up, §2.4): the killing comes as the mora passes each stretch and
   stops behind it. About 500 chain men in reach of the mora's 600 m: at most ~1,500 javelins, ~30 %
   hits, so a few hundred hits, a few tens killed, well over a hundred incapacitated in 600 s.
3. That rate (tens killed in ten minutes) is above the record's (50-250 killed an hour over the
   whole action, fewer before the hill): if the javelin were re-used it would destroy the mora in
   well under an hour. The aspis's arc does keep hits on the right and the flanks.
4. The chain falls back (retire_m) where the mora's head comes on it; no peltast is hit (band #4
   met, trivially).
5. The mora's nerve: unknown. CONTACT_FEAR needs an enemy close; losses seen (`spent` 0.26) belong
   to the culmination of an assault. If it breaks, it breaks on the nerve of men under fire, not on
   "seeing the Athenian hoplites also coming against them" (not fielded).

**What would count against the rules being tested**: javelins piercing the aspis from the front
(300 J against 50-85 J: they should not); hits spread evenly round the body rather than on its right
and its flanks; peltasts caught by men who march past them; the mora turning on the chain without a
sally rule (contact rules inventing a fight). **What would not**: no sally, no re-use, no cavalry, no
break on seeing the Athenians: the missing constructs of §2.

**First result** (seed 1, `--limit 300 --log`, job 6971, build a3ab7df, the pack at 5b35b89, run with `--pack data/eras/390bc` from the checkout: the classical base read from the working tree, whose pack.toml, doctrine, weapons and org were then as committed at bb17af4 (N3's BODY_UNDERFOOT and CO_CONTACT_HOLD on; the only uncommitted classical file at the time was K5's line in a classical scenario, which this pack does not read). Every later run stages classical from a named commit beside a copy of the pack (`~/.cache/rb-agents/E14/stage.sh`, the coordinator's note of E13's hazard); 0.87
simulated s per wall s for 1,188 men on 2 cpus, 779 MB): **the mora broken at 271 s, 85 % of it
routed, after a hand-to-hand fight with the peltasts it walked into.**
- 0-90 s: the chain company abreast of the mora throws from 37-42 m (first javelin at 10 s, 38.2 m):
  39 hits in the first 30 s, 10 in each of the next two, then nothing: three javelins a man are gone
  in a minute and a half (expectation 2 held). Hits by region on the mora over the run (peltasts'
  hits, javelins and blows): right arm 30, left arm 9; right leg 29, left leg 12; head 43; thorax 11,
  abdomen 4, pelvis 6, neck 4. The aspis's arc keeps the trunk and the left side (expectation 3: the
  unshielded side, as XEN 4.5.13 has it); the open face of the helmet (0.8 coverage) lets in the most.
- 90-180 s: a lull; the mora marches on.
- 3:22: the mora's head reaches company 3 of the chain, **which had marched onto the mora's road**: its
  task was an assault onto the path (the file's), it saw no enemy within `fire_m` in front, so it went
  on to its goal and stood on the road; when the column came on across its front, the captain's
  `retire_m` rule did not fire (it measures the nearest enemy's closing speed toward him; a column
  marching past at 1 m/s barely closes). 150 blows in 90 s at 1-7 m; the mora's men strike the
  peltasts in their way (25 peltasts incapacitated, 1 killed), the peltasts strike back; 130 of the
  mora give themselves up to peltasts within 3 m once routed; **mora 172 incapacitated, 6 killed by
  300 s.**
- The support company, on its assault task, gave `retire` (32: the culmination of an assault, enemy on
  its flank within 180 m) at 2:37 and went back.
- Own javelins: a peltast of a pair hits the man of his own pair (at 1 and 4 m, twice): the rear man of
  a pair throws through the front man (the friend-in-the-line check passes a 22 m/s arc over a man
  1.5 m ahead; J1's arc rule, docs/49 §3).

What this says before anything changes: the javelin, the aspis's arc and the region model do what the
record says (losses from the right side, few through the shield); the contact rules **do** invent a
fight when the file puts the javelin men in the column's way, and the skirmish chain's keep-out does
not see a column crossing its front as a threat (finding §2.2, owner N3/I6). The break came from that
fight, not from the javelins.

**After the first result, one fault of the file fixed** (no number, rule or band changed): the chain's
task is `defend` facing the path from where it stands (a javelin's cast off the road: "attacked with
javelins on their unprotected side", XEN 4.5.13), not an assault onto the road. The record never puts
the peltasts on the road; the assault was this builder's reading of "attacked". It also removes the
support company's culmination (an assault's), which no source asks for.

## 6. After the fix: the trace of seed 1 and the counterfactual pairs

All runs below: classical staged from 9eaa041 beside a copy of the pack as committed at 6b29d81
(`~/.cache/rb-agents/E14/stage.sh`), 600 s, seed 1, `--log`, 1,188 men, 2.5-3.5 simulated s per
wall s on 2 cpus (650 MB): about 3.5 CPU-minutes a run.

**The trace** (job 6994): the chain throws from 1.5 s (first at 39 m); 498 javelins; 119 hits on
the mora at 34-49 m (80 in the first minute, 32 in the second, 7 in the third); **1 killed, 33
incapacitated, 90 wounded on their feet; 554 men shaken and 501 broken (86 %) between 0:54 and 2:32:
the mora broken at 157 s** (the run ends on DefenderBroken: no flight is run, `[outcome] run_on_s`
not given). No blow struck, no peltast touched. Hits by region: right arm 24 / left arm 0, right leg
34 / left leg 4, head 35, neck 8, thorax 5, abdomen 6, pelvis 3: the unshielded side, as XEN 4.5.13.

The record: the mora stood "again and again" for hours, lost 100-150 dead before the hill (KON, D)
and broke at about 40 % dead on "seeing the Athenian hoplites also coming against them" (XEN 4.5.17,
A). The model: it breaks in two and a half minutes with one man dead and a fifth of it hit, without
any enemy within 30 m. **Cause in one sentence**: the nerve of a man in a formed body (Steady ->
Shaken -> Broken, ROUT_ON 0.9 fitted on Maida's volleys) reaches its break from friends falling
round him and missiles arriving within a minute or two, and nothing in it weighs that the enemy
cannot close, that the wounds are light (AIS 1-2 limbs), or a body's drill and pride (Xenophon's
Spartans "contemptuous of peltasts", 4.5.12). Points at N3 (bodies in close order: the nerve of a
formed body under missile fire it cannot answer and is not closed by) and U2 (whether a javelin's
near pass is a suppressing near miss as a bullet's crack is).

**No javelins** (job 6995; the peltasts carry none): nothing happens: no hit, no blow, no nerve
change in 600 s; the mora marches on past the chain. The contact rules invent no fight when the
chain stands a javelin's cast off; the first result's fight was the file's (the chain on the road).

**The chain on the mora's left, shielded side** (job 6996; the chain mirrored across the path): 718
javelins, 192 hits; 10 killed, 38 incapacitated, 103 wounded on their feet; 61 % routed, **not broken
in 600 s**; hits: left arm 41 / right arm 1, left leg 58 / right leg 9, head 49, neck 12, thorax 10,
abdomen 10. The aspis does not keep the flank: its arc is ±75 deg about the man's facing, the same on
both sides, so a javelin from 90 deg left finds the left arm and leg as one from the right finds
the right. **Finding (M1/J1, protection by arc)**: the aspis on the left forearm covers the front and
the left, not the right ("the unprotected side", τὰ γυμνά): an arc that is not centred on the facing
(e.g. from 30 deg right to 120 deg left) is what the record needs; today the "unshielded side" is
both flanks. More men killed on the left than on the right is the run being longer (no break); the
rate per javelin is about the same (0.25 and 0.27 hits a javelin).

**Sallies forbidden** is the model as it stands (no sally construct, §2.1): the pair "standing under
the javelins against chasing" cannot be run until a sally can be said. What standing costs is the
trace above.

## 7. The bands over 8 seeds

`validate --only lechaeum-mora --runs 8` (job 6997; classical staged from 9eaa041, the pack as at
6b29d81; 8.1 min on 4 cpus, ~32 CPU-minutes). Every run ended with the mora broken (outcome
DefenderBroken), mean 157 s after the first javelin; 1,043 hits in all (4 javelins a hit), the
mora's killed 6.6 and incapacitated 38.5 a run, no attacker hit. The slice is cut (§3): the bands of
the whole action are not reachable by a run that stops at the break, and the break itself comes in
the first three minutes.

| # | Band | Range | Grade | Model (8 seeds) | | Note |
|---|---|---|---|---|---|---|
| 1 | the mora breaks (side_broke) | 0.7-1.0 | A | 1.00 | met | for the wrong cause: missiles in 157 s, not the Athenian advance after hours |
| 2 | Lacedaemonians killed | 200-300 | A | 6.6 | miss | the run ends at the break (no flight run); before it, ~150 killed an hour |
| 3 | killed share | 0.33-0.55 | A | 0.01 | miss | as #2 |
| 4 | attackers killed per man | 0-0.02 | A/D | 0.00 | met | trivially: nobody can reach them |
| 5 | share of the dead by hand | 0-0.3 | D | 0.00 | met | trivially: no contact once the chain stands off |
| 6-9 | the sallies | | A/D | not read | | no sally construct (§2.1) |
| 10 | first javelin to the break | 3,600-18,000 s | D | 157 s | miss | the nerve (§6) |
| 11 | share of the dead after the break | 0.3-0.7 | D | 0.30 | met (artefact) | the run stops at the break: these are wounded men dying after it, not a flight |
| 12 | distance from D at the break | 1,200-3,000 m | D | 133 m | miss | the break comes after two and a half minutes of march |

**Held-out score**: 4 of 8 read bands in, of which only #1 says anything, and for the wrong cause;
#4 and #5 are met because the mora cannot reach anyone and #11 is an artefact of the end. The model's
loss rate before the break (6.6 killed and 38.5 incapacitated in 157 s, about 150 killed an hour)
sits inside the record's 50-250 killed an hour; the javelin's lethality is not what fails. What fails
is how long a formed body stands under it.

**Each miss, its cause, the mechanism it points at** (by owner's area):
- #10, #12 and, through them, #2 and #3: the mora breaks on its nerve in two and a half minutes of
  missile fire with one man dead (§6). N3: the nerve of a formed body under fire it cannot answer
  and that cannot close (the record: hours; Xenophon's break on the approach of a fresh hoplite
  body); U2: whether the javelin's near pass suppresses as a bullet's crack does.
- #2, #3, #11 (as a test): no flight is run after the break (`[outcome] run_on_s` absent in this
  file, as frozen; the dossier's flight into the sea is §2.9's missing exit). K5/T: a run_on after a
  formed body's break for every close-order scenario with a pursuit in its record.
- #6-#9: no sally (N3, §2.1).

## 8. What the next builder of this era inherits

From this pack, standing on classical: the light javelin as a J1 missile with every number sourced
(docs/42 §28) and its look; the peltast as a skirmish chain of the classical drill (`doctrine
peltast`, 23 keys over the hoplite's), usable for any javelin men (Sphacteria 425, the Thracians,
Roman velites with Polybius's numbers); protection per army for hoplites and the pelta; the mora as
a four-lochos formed body; the ground of the Corinthian plain as a formula from the SRTM profile.
The next encounter of the era states only its forces, its ground and, where a source gives one, a
different javelin or drill. What it cannot have yet: §2's nine items.

## 9. For the viewer

`look.toml`: the era (390 BC, summer), the three armies (the Lacedaemonians in red with bronze
helmet and greaves, the Athenians undyed, the peltasts bare-headed and unarmoured), the dory and
aspis as a spear with a round bronze shield, the javelin as a short arm with an oval wicker shield
(the crescent pelta and the pilos are not in the viewer's lists). One replay of seed 1 (600 s,
exported at b97889f with the staged pack, 56 MB, in the scratch) was looked at with `tools/shot.sh`
at 60 s: the column on the plain and the chain beside it, the javelin hits in the event list. The
side panel names side 1 by its first army, "Athens: the hoplites under Callias", though Callias is
not fielded and the men counted are the peltasts (the viewer names a side by the pack's `sides`
army, not by its allies: V's area). **The scenario stays `wip`**: the mora breaking in two and a half
minutes of javelins is not plausible behaviour (§6), and the sallies are missing.

## 10. What remains, in order

1. N3: the nerve of a formed body under missiles it cannot answer (§6); then rerun the 8 seeds as they
   are (nothing in this pack changes).
2. N3: a sally by part of a formed body and its return (§2.1); then the four sally bands read as words.
3. M1/J1: an arc of protection not centred on the facing (the aspis's front-and-left), §6.
4. K5/T: `run_on_s` for a flight after the break, and the sea as an exit (§2.7, §2.9); then the phases
   of the action (the hill, the flight) as scenarios of their own, with Callias' advance on a trigger.
5. C2: a thrown missile lying on the ground as a stock to pick up (§2.4).
6. I6/N3: a keep-out that sees a column crossing its front, and a thrower who stands (§2.2-§2.3).
7. Real elevation for the window (tools/dem-crop) in place of the profile formula; Bertosa 2014 for
   the pelta and the javelin; the aspis's stop energy by trial (still D).

## 11. The last phase as its own slice: `lechaeum-hill` (E18, 13 December)

Built with the reader's arrivals and cues (docs/11 §2.7, K6) as the real test of N4's rule (docs/41
§14: a formed body's urge to break counts only what can close with it; on in the classical pack).
On lechaeum-mora the rule left the mora standing under the javelins, and the break band missed
because the 600 s slice has no Athenian hoplites, whom the record names as the cause ("seeing the
Athenian hoplites also coming against them", XEN 4.5.17). This slice has them. lechaeum-mora and its
bands are not changed.

### 11.1 The claim record: frozen before the first run

Committed (scenario and bands together) before any run longer than 60 s; the commit message says so.
What is stated, each once, with why (the file's header has the quotations):

| Claim | Source | Status | Sets |
|---|---|---|---|
| the mora "gathered together on a small hill, distant from the sea about two stadia" | XEN 4.5.17 | A | a `move` to A [1870, 3336] |
| it came there by drifts of a few hundred metres a sally | KON p. 103 | D | the start: 400 m short of A on the line D-A |
| the mora on the hill: 100-150 dead before it and the wounded carried off | KON n. 112; XEN 4.5.14 | D (disputed) | 3 of 4 lochoi (432): the nearest whole-company strength to 450-500 or fewer |
| the peltasts on its unshielded side, more and more of them | XEN 4.5.13-16 | A | lechaeum-mora's cut chain (600), at its offsets, along the way to the hill (the corps of ~1,500 cut for cost) |
| Callias formed "not far from the city", near C | XEN 4.5.14; KON pp. 91-93 | A / D (±500 m) | `callias` (600) in line; his march from C cut (§11.2) |
| he advanced when the mora was on the hill | docs/43 §8.9 (builder's reading of 4.5.17) | inferred | `arrive_on = "mora on the hill"` 600 m short of A on his line from C, `assault` on A |
| "on the hill": most of the mora there | XEN 4.5.17 | D | cue: 216 of the 432 within 150 m of A (the spur ~220 m across) |
| the flight to the sea, two stades | XEN 4.5.17 | A (distance) / D (time) | `run_on_s = 300` after the break |
| the sea | OSM; K6 | B / D | lechaeum-mora's shelf (1.0 m) and gulf (2.5 m, refusing men) |

Not sayable, so not in the slice: the boats off the hill, the cavalry ("some few
made their escape with the horsemen"), the sallies (N5's area, not built), the shield-bearers,
leaving the field by the sea (docs/11 §7).

**Bands** (validation.toml, `role = "held_out"`, from docs/43 §8.6 and §8.9 for this phase, ranges,
sources and grades as stated there): H1 the mora breaks 0.7-1.0 (A, XEN 4.5.17); H2 killed in the
final flight 100-150 (D, KON p. 107); H3 attackers killed per man 0-0.02 (A qualitative, D upper
end, XEN 4.5.17); H4 share of the mora's dead killed hand to hand 0-0.3 (D; "they break the mora
without, it seems, contact", docs/43 §8.7). Not bands: the cause of the break (read from the trace:
when the mora breaks against when Callias' line is within 30 m), "into the sea" (no exit), the
sallies, the survivors (a whole-action figure).

### 11.2 The cost, and the cut (decided before any run longer than 60 s)

60 s of the slice (seed 1, 364e581, jobs 8106 and 8107: the second with Callias fielded from 1 s):
1,645 men, 0.8-1.1 simulated s per wall s on one cpu of the pool, 0.5-0.8 GB. Callias' 2.7 km from
C at a walk is 30-40 minutes in which nothing acts but the javelins: as first written (3,000 s) a
seed would cost about 50 CPU-minutes, four seeds 200, over the hour this slice can have. Cut by the
record's own phases: the drift to the hill (400 m, ~350 s) is run; the Athenian line's walk from C
is run only for its last 600 m: it arrives on the cue 600 m short of the hill on its line from C
([1884, 2736]), "coming against them" (where it was when the mora first saw it is not recorded, D);
then the break and 300 s of flight. `[[run_limit]]` 1,500 s. Under N4's rule the start distance sets
only how long the javelins work before the line is close (the rule counts no enemy beyond 30 m).

### 11.3 The first result (held out; 4 seeds, staged pack at c1f99b0, binary 364e581)

`validate --only lechaeum-hill`, one seed a job (jobs 8631-8634, 1,210-1,320 s of wall time each on
one cpu of the pool: about 21 CPU-minutes a seed); seed 1 traced (`run --log`, job 8322) and
replayed (job 8646, 1 Hz).

| # | Band | Range | Grade | Model (4 seeds) | |
|---|---|---|---|---|---|
| H1 | the mora breaks | 0.7-1.0 | A | 0.00 | miss |
| H2 | killed in the final flight | 100-150 | D | 0 (no flight) | miss |
| H3 | attackers killed per man | 0-0.02 | A/D | 0.00 | met (trivially: nobody reaches them) |
| H4 | share of the dead killed by hand | 0-0.3 | D | 0.00 (137 killed in all, none by hand) | met (trivially: no contact) |

**What happens (seed 1).** The chain throws from 1.5 s; the mora marches for the hill and loses
about 35 killed and 30 more incapacitated a run to the javelins (137 killed in 4 runs; 4-5 javelins
a hit). Under N4's rule the body does not break as a whole, but men of its near files do: 126
"Shaken -> Broken" in the first 3 minutes, mostly the first lochos (the drive from friends fleeing
round them, which N4's rule keeps), 29 % of the mora ever routed; they drift back south along the
way they came. The cue is met at 283 s (216 men within 150 m of A). **Callias' line arrives and,
within the same second, its leader orders the retreat** ("culminate: orders the retreat (enemy on
his flank or rear)", the word `retire`, 32): 83 Lacedaemonians, most of them broken or shaken
men who left the mora, are within 180 m of the line's centre and level with it (`flank_m` 180,
`flank_n` 3). The line goes back 150 m (`retire_m`) and stands there to the end. Nothing can close
with the mora, so by N4's rule it never breaks; the run ends at the time limit with the mora on and
about the hill.

**Each miss, its cause in one sentence, and the owner's area.**
- H1, H2: the attacking body's culmination reads the enemy's broken men and stragglers within
  180 m as an enemy on its flank and retires the moment it is on the field, so the threat the
  record names as the cause of the break never comes on: N3/N5 (docs/41 culmination: the flank
  test should count what can close, a formed or advancing enemy, as N4's rule already does for the
  break; a routed or wounded man walking away is not a flank threat). Not a fault of the file: had
  the line walked from C it would have met the same men between C and the hill.
- (Seen, not a band) the near files of the mora still break singly under the javelins through the
  contagion of friends fleeing round them, which N4's rule keeps: N3/N5.
- The sallies (docs/54 §2.1): built by N5 (`[close_order.sally]`, off) and not recommended yet
  (docs/41 §15.6 item 4); this slice runs without them, so it cannot show the mora answering the
  javelins, the drift north by sallies (here a plain `move`), the dead of the returning sallies, or
  the "fewer and fainter of heart" by which the record brings the mora to the hill. Lechaeum-mora's
  bands #6-#9 stay unreadable; none of this slice's bands is a sally band, but H1 and H2 depend on
  the mora reaching the hill in the state the sallies left it in.
- Not sayable, so not tested: the boats off the hill, the cavalry, leaving the field by the sea
  ("some of them plunged into the sea"): docs/11 §7.

**What the kit did.** The cue and the arrival did what the record says (Callias is on the field
from the moment the mora is on the hill, and not before: 0 of his men are perceived or decide
before 283 s); the sea refusing men was never reached (nobody fled). The slice states 9 claims in
130 lines, the ground copied from lechaeum-mora. **The scenario stays `wip`**: an Athenian line
that retires from stragglers is not plausible behaviour.
