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

**First result** (seed 1, `--limit 300 --log`, job 6971, build a3ab7df, the pack at 5b35b89; 0.87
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
