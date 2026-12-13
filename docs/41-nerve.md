# 41. Nerve and the end of an attack (agent N1, stream G)

Started 2026-12-11 19:30 (expansion run, docs/27). Continues M1's contact rules (docs/29 §9).
The question: **what makes an attacking body stop?** In the model a formed body breaks (routs) or
goes on. Historically most failed attacks did neither: they stalled into a firefight, drifted
back or were pulled back, re-formed and often came again, and were finally ordered off. The
same missing state shows across the eras:

| Battle | What the model does | The sources |
|---|---|---|
| little-round-top-1863 (-real), contact rules on | the Alabamians lose 0.83 (0.87) of their men, band 0.20-0.50 | Oates came on four or five times in about an hour, then ordered the retreat (OR I/27/2 p. 393; Oates 1905; Barnes: "a second, third, and fourth time") |
| hougoumont-1815-wall | attacker K+W 0.48 against a band topping at 0.40 | the French at the hedge "kept up a popping fire" and "at length withdrew" (Siborne 1848 pp. 236-237) |
| ridge-open / -outcrop (classical) | the losing side takes 12-29 % in the fight itself | Krentz 1985: ~14 % for the vanquished over a whole battle, most of it in the pursuit |
| valley-of-tears (1973) | ends by a count of knocked-out tanks (S7) | the Syrian brigades were pulled back when spent |
| lanzerath, raid-1916, omaha | attackers lie in the field or lose 0.38 / 9-10 against 0-0.25 / 0-6 | attacks that stalled were called off |

## 1. Rules as proposed (written before they were built)

### 1.1 The men (task 1a): what the contact threat gives a man in a dense body

M1's T = E/(1+F) (docs/29 §9.1), computed from the drill geometry of the packs (script
`~/.cache/rb-agents/N1/tcalc.py`; every friend and enemy within 30 m counted as seen):

| Case | E | F | T |
|---|---:|---:|---:|
| Maida: French column (4 divisions of 60 files x 3 ranks), front-rank centre, British line at 10 m / 2 m | 39 / 68 | 268 | 0.15 / 0.25 |
| ... the column's rear rank, line at 2 m | | | 0.06 |
| ... a British man of the two-deep line opposite the column's centre, column at 10 m / 2 m | 100 / 234 | 71 | 1.38 / 3.24 (cap 3) |
| Phalanx 12 x 8 against 12 x 8, front centre, at 10 m / 1.5 m | 29 / 64 | 69 | 0.42 / 0.92 |
| ... rear rank centre at 1.5 m | | | 0.54 |
| LRT: a Confederate company in loose order (11 x 2 at 1.2 m) against the Union line at 25 / 15 m | 1.3 / 19 | 16 | 0.08 / 1.13 |
| N8's own case: a man alone against one enemy at 10 m | | | 0.44 |

**So yes: a crowd of friends makes the man in it nearly fearless of the enemy close.** The
column's front rank at 2 m from the line feels a quarter of what a man alone feels of one enemy
at 10 m, because 268 friends weigh against 68 enemies, and the friends behind him count as
fully as those at his shoulder. The line opposite feels five to thirteen times as much. The
asymmetry by density is half right (du Picq, *Battle Studies*: the deep body's men are held up
by mutual surveillance and support), but it is felt from men he does not see (the press behind
him) and it does not saturate (du Picq: the support is of the men who know each other, the file
and the neighbours). Not changed here (rb-senses `integrate::contact_threat` is S1's file;
the Maida tuning, CO_DOWN_SHOCK, would move): a candidate, §6. What stops the man of a column
is therefore not T but the fire (suppression, CO_DOWN_SHOCK, the severity appraisal): his
stress reaches SHAKEN_ON (0.6), and a shaken man will not step toward the enemy (kernel
`apply`: "shaken: will not advance") but fires at will (close_order: a man who is not steady
fires though the body is on the march). The body then is a frame walking on with men standing
behind their places. The rules below are the body's answer to that.

### 1.2 The body (task 1b): halt, recoil, rally, come again

A sub-table `[doctrine.<id>.close_order.culminate]` (rb-doctrine `close_order/culminate.rs`);
no table = off, today's behaviour bit for bit. It is read by the officer who commands a formed
body that is attacking (his company's order is `Assault` or `Move`), from his own beliefs (P3):

- **His men:** the riflemen of his company's roll (an officer whose unit has none, as a
  battalion commander: every friend he believes within 250 m, as the 1863 colonel counts).
- **Faltering:** of his men he believes up, those he sees this step cowering or fleeing
  (`Display::Cowering`, `Fleeing`), or, in the ranks on the march, more than `hang_m` behind
  their places in his frame (a shaken man stops; the body walks away from him). In loose order
  behind cover only the first test applies.
- **Halt and fire:** an advancing body (frame on the move, not charging) whose officer sees at
  least `halt_share` of his men faltering, with an enemy in front within the body's fire range,
  halts: the word `halt` (the frame stops; the firing ranks fire at will once halted, as now).
  Muir 1998 ch. 5-6 and Griffith 1981 (*Forward into Battle*) on the Peninsula columns that
  halted and opened fire short of the line; Hess 2008 and Griffith 1989 on the Civil War
  firefight at 50-100 yd.
- **Recoil:** a halted or advancing body whose officer sees at least `recoil_share` of his men
  faltering falls back in order: the men in the ranks again (loose order: fall in), the frame
  back at the quick step until the nearest enemy he believes in front is `rally_m` off (at
  most `rally_m` of ground given). Not a rout: the men keep their places and face the enemy;
  none is shown fleeing. du Picq (the body fails through its men, from the rear and the wings,
  not by the arithmetic of losses); Oates's companies "driven back" and coming on again.
- **Tried and removed: the men who lose heart give ground.** Added after the first classical
  runs (no culmination word was ever given there: a shaken man standing in the ranks shows
  nothing): a shaken man of an attacking body stood `hang_m` + 1 m behind his place (du Picq).
  The classical runs did not change (the phalanx is decided by rout before any word); at Maida it
  spread the French rout from 26 m to 62-70 m (men stepping back read as falling back to their
  neighbours: 8/8 bands to 5/8 and 4/8). Removed before the a5 runs.
- **Rally and come again:** a body that has recoiled stands; when at least `rally_s` have passed
  since it stood and fewer than `halt_share` of its men are faltering, its officer (if he has no
  superior over him, or on his superior's word `forward`) gives `forward`: the frame goes on to
  the goal of the order. Each push counted.

### 1.3 The commander (task 1c): the retreat

The officer at the top of the attacking body (no superior; in the 1863 pack the regiment's
colonel, rb-doctrine `regiment`) gives the word `retire` to every unit under him, and his own
unit retires, on a trigger he perceives (revised after B2's sheet, docs/42 §6, before any band
was read: Clark (ORO-T-289) and HERO 1988 reject a fixed loss threshold; the triggers named are a
threat to the flank or rear, the adjacent unit giving way, leaders lost, reserves spent, repeated
repulse; the 15th Alabama withdrew on a flank and rear threat, Oates OR I/27/2 p. 393):
- he sees `flank_n` enemies up within `flank_m` of his body's centre, level with it or behind it
  (an enemy on his flank or in his rear: Oates's two regiments "not 200 yards distant"), or
- his body has recoiled `max_pushes` times (repeated repulse; in the 1863 regiment, which
  holds its line at 80 m and renews the assault when it has stood `renew_s`, each renewal
  counts the push before it as a repulse: the first seed-1 run showed the Alabamians in a
  firefight for 30 min that never fell back 50 m and never ended), or
- his body has recoiled at least once and the losses he has seen reach `spent` (losses one
  input, never alone).

Not built: the adjacent unit giving way (a recoil of his own body already follows from the men he
sees falter, friends of any unit counted), leaders lost (the friend marks carry no role), the
1863 `out_ammo` (Clark: ammunition "did not play a major role in breakpoints").

On `retire` the companies fall in and the frame goes back at the quick step past the start of
the advance by `retire_m`, in order. A scenario ends on it by its own data: an `[[outcome.end]]`
with `clear = { side = "attacker", within_m = ... }` (no able attacker left within that distance
of the objective: the attack is over) instead of a count.

### 1.4 Numbers (graded; ranges kept, middle taken)

| Key | Value | Range | Grade | Source |
|---|---|---|---|---|
| `halt_share` | 0.25 | 0.2-0.33 | D | Muir 1998 (the head of the column stops and the men open fire of their own accord: "a quarter to a third" of a column firing is the moment the officers lose it, memory); estimate |
| `recoil_share` | 0.5 | 0.33-0.67 | D | du Picq: a body gives way when "the half" will not go on (memory); Griffith 1989: regiments fell back when the line would no longer advance; estimate |
| `hang_m` | 3 | 2-5 | D | two ranks' depth behind his place: a man who has stopped while the body walks on (estimate) |
| `recoil_m` | 100 | 50-150 | D | ground given in a recoil, to out of effective range: Hughes 1974 (*Firepower*) musket hits fall off beyond 100-150 m; Hess 2008: little effect beyond 150-200 yd in woods (memory) |
| `rally_s` | 300 | 120-600 | D | Oates: four or five assaults in about an hour (OR I/27/2 p. 393; Oates 1905) -> 12-15 min a cycle, of which half or more the approach and firefight; estimate |
| `spent` | 0.26 | 0.06-0.48 | B | Clark, ORO-T-289 (1954), through HERO, *Forced Changes of Combat Posture* (1988) p. C-2: attacking battalions unable to go on at 7-48 % of enlisted men, mean 26 %; 2-4 day engagements mean 6 % (docs/42 §6.1). Counted only after a recoil |
| `max_pushes` | 3 | 1-5 | D | Oates 1905 "five times", Barnes "four"; Peninsula columns seldom came again the same day after a repulse (Oman, Muir, memory); the middle |
| `flank_m` | 180 | 100-300 | C | Oates, OR I/27/2 p. 393: two regiments "moving rapidly upon my rear and not 200 yards distant" |
| `flank_n` | 3 | 1-10 | D | more than a stray man; estimate |
| `retire_m` | 150 | | D | back past the start of the advance, out of the fight (estimate) |

### 1.5 What would count against it (checked on the runs, written before them)

- **Maida**: the 1er Léger broke under the third volley (band attacker breaks 0.6-1.0). If the
  recoil comes before the break in most runs (the column falls back in order at 30-80 m), the
  rule's thresholds are wrong for a column at the charge pace, or a column's men do not falter
  visibly before they break: a miss.
- **Little Round Top**: the Alabamians' losses must come down into 0.20-0.50 without the 20th
  Maine's bands leaving (breaks 0-0.25, charges 0.5-1: the charge is on a believed waver, which
  a recoil gives; if the run ends before the Maine's cartridges are low the charge band will
  fall).
- **Hougoumont-wall**: losses into 0.05-0.40, the garden never entered, no melee.
- **Quatre Bras and the cavalry drills**: no formed infantry attack on foot is in them (the
  French there are horse; the British form square or line on the defence): nothing should move.
  If they move, the rule is reaching a body it should not.
- **Classical**: the losing side's losses in the fight should not rise; a phalanx in contact
  whose men falter gives ground in order instead of standing to be speared.
- 1944, 1916, 1973: no `culminate` table: fingerprints identical.

## 4. A wound's effect on a man's fire and will (task 4; written before it was run)

What there is: an arm wound cuts that arm (`inflict`); a thorax or abdomen wound cuts both arms by
0.1 an AIS; blood loss over 15 % caps the arms with mobility (`physiology`). In a formed body any
wounded man falls out (close_order: "wounded: falls out"). In the 1944-pattern controllers a
wounded man fights on while he can run and his handling is 0.3 or more (`individual::casualty`):
a head, neck, leg AIS 1, a thorax or abdomen AIS 2 man goes on firing at full rate and nearly full
aim. I2's raid trench: 28 of 66 German hits by men already wounded (docs/31 §6.6).

**The rule** (`[params] WOUND_WILL` = 1; rb-effects `body::pain_handling`, `body::leave_p`;
applied by rb-sim kernel `wound_will` once per new wound, its own random stream):
- pain and shock on the hands and aim, by region class and AIS, for a man left on his feet
  (head and neck 0.9/0.7/0.5, torso 0.9/0.8/0.6, leg 0.95/0.85/0.7 for AIS 1/2/3; arm 1: its own
  row already cuts it); on top of the factors that exist;
- the will: a man who can still walk goes back out of the fight with chance 0.5 (AIS 1), 0.8
  (AIS 2), 0.95 (AIS 3): his gait is capped at a walk, which makes him one of the walking wounded
  the 1944 controllers send to the aid station (leaders and aid men excepted, as now).

Sources (memory, D): Beebe and DeBakey 1952 and the Surgeon General's *Wound Ballistics* (1962)
give incapacitation by region and time; neither gives a rate of fire. The casualty returns every
band uses count the lightly wounded who walked back among the wounded; "wounded, remained at duty"
is a small separate column (Mitchell and Smith, *Casualties and Medical Statistics*, 1931).

What would count against it: it should lower the defenders' hits in the 1916 trench duel and the
attackers' persistence everywhere, and raise no band's casualty count by much (men leaving are
already counted wounded). A battle whose band leaves on it shows the rule too strong there.

## 6. Ending Valley of Tears and Lanzerath by the attacker's own decision (task, design only)

What carries over. The commander's judgment (rb-doctrine `close_order::culminate::Commander::judge`)
reads only his belief: friend marks within `SEE_M` (fallen = down or wounded), enemy contacts
(side, down, last seen), and the centre of his men along the attack. Nothing in it is close
order; any controller that knows its attack direction can hold one and call it. The three
triggers carry as they stand: an enemy seen level with or behind his centre within `flank_m`
(Ben-Hanan's force on the Syrian flank, Herzog p. 113; at Lanzerath none: the Germans came on
from the front, so that trigger stays silent there, as it should), `max_pushes` repulses, and
losses as one input after a repulse (`spent`).

What changes with the arm:
- **Dispersed infantry (Lanzerath, 1944 pack).** The company controller (rb-doctrine `company`,
  I3's file) already pulls a stalled attack back to reorganise and renews it, `attempts` times
  (H.Dv. 300: three assaults), then "holds what he has". A recoil there is the company's own
  `reorganise` (not the centre moving back 50 m): count each one as a repulse. The battalion
  commander (the top of the German force) holds a `Commander`; on `Retire` his companies take
  the retire order (fall back past their start line). The scenario ends with the `clear` end
  used here (no able attacker within N m of the objective) instead of the time limit. Needed:
  a `[doctrine.<id>.culminate]` table read by `company` (the same `Rules`), and in it
  `max_pushes` = `attempts` (one number, not two).
- **Armour (Valley of Tears, 1973 pack).** The tank controller (rb-doctrine `tank`, P2's file)
  would count fallen as vehicles believed knocked out among the friends it sees (FriendMark
  `Down` already marks a knocked-out vehicle's crew? to check: the marks are per person) and its
  centre along the axis; the brigade commander's `Retire` turns the tanks about to the start
  line. The `knocked_out at_least = 30` proxy end then goes; the `clear` end (no attacking
  vehicle within 900 m of the ridge) takes its place. `flank_m` must scale with the arm's reach:
  for armour 1-2 km (a flank force under 2 km is in direct-fire range); a per-doctrine value.
- **Where the code would live:** `Commander` stays in `close_order/culminate.rs` (or moves to a
  neutral `culminate.rs` in rb-doctrine when a second user appears); calls from `company.rs`
  and `tank.rs` (owned by I3 and P2: requests, not edits of mine).

## 3. The square (task 3): defender incapacitated 27 -> 81 under the contact rules

Measured: one seed (1) of drill-cavalry-square on HEAD with the contact rules on (the pack) and
with BODY_SPACE, MELEE_REACH and CONTACT_FEAR set to 0 (a copy of the pack), replays.

| | rules on | rules off |
|---|---|---|
| hits on the square (all by lancers, at a median 4 m: the lance over the bayonets, and pistols) | 67 | 50 |
| the 42nd routs (men Broken) | 192, at 540 s | 182, at 420 s |
| outcome | DefenderBroken at 555 s | DefenderBroken at 463 s |

- The contact fear does not act on horsemen at all (`contact_threat` leaves mounted contacts out),
  so it cannot explain it; body space and the reach of the foot change the hits by about a third
  in this seed, no more.
- The square **routs in both**, by nerve: most of its men are Shaken by 230 s (cavalry fear,
  `CAV_FEAR_RATE`, tuned on the 44th's line at Quatre Bras), and some 50-70 men hit in a few
  minutes then tip it over (CO_DOWN_SHOCK, CO_FLIGHT_RATE). The defenders' 27 against 81 in
  M1's panel follows from how many of the four runs end in that rout (attacker success 0.25
  against 0.50): the men hit once a square has broken are many more.
- The band "the square breaks (share of runs)" still reads 0.00: its metric (rb-harness
  `validate/line.rs` `def_breaks`, `stats.line.break_at`) does not see this rout. A metric defect
  (not my file): the outcome says DefenderBroken in the same runs.

**Which is nearer the truth: 27, and neither run's rout.** A steady square charged by cavalry
lost very few and was not broken (Oman V pp. 477-478; Siborne on Waterloo: no square broken by
the French horse; Garcia Hernandez the exception, a falling horse). Fifty to seventy men hit by
lances in eight minutes from 357 (14-19 %) is already high; a rout is wrong. Not fixed here:
the rout comes from the nerve rules (rb-senses: the square's exposure in `cavalry_fear`, the
close-order down shock) in S1's file, and the hits from the lance against the faces
(kernel/cavalry.rs, mine, but changing the lance's reach over the bayonets needs a source I do
not have). Requests: S1 to try `cavalry_fear` exposure for a man in a formed square at a share
of a man in line (Muir: men in square felt safe from horse); the harness owner to make
`defender_breaks` see a close-order rout.

## 2. Where a rout starts, the roles, the pursuit (task 2)

**Where the rout starts.** In the classical runs (a3, 4 replays) the first ten men to break stand
0.0-0.9 m behind the most forward man of their side: the rout starts in the front rank. The
sources say the opposite: the rear and the wings go first (du Picq; Thucydides 5.73 for the
wings), the front being held by the enemy at its throat ("makes an about and gets the bayonet in
the back"). The cause in the model: the nerve rules (rb-senses `update_nerve`, S1's file) load
the front rank with the hits, the friends falling beside it and the contact threat, and give the
rear ranks nothing to fear but what they see fall. Not built here. The general rule the sources
support, as a request to S1: a man's flight drive is not the danger he faces but the danger he
believes the body faces with nothing holding him: the rear ranks see the front waver (cues of
the men ahead), hear the noise and have room to turn; a man in contact (an enemy within reach)
cannot turn without being cut down, so his flight is checked until the men behind him have gone.

**Roles in the pack's org data.** Already there: `file_closer = true` in `org/roles.toml`
(napoleonic: the platoon sergeant and the squad leaders). Used only by the 1944 individual
controller (rb-doctrine `individual`, I3's file); the close-order controllers do not read it.
The colour party is hard-coded in kernel/cavalry.rs ("a subaltern of a staff"): a `colour = true`
role trait would put it in the data. Not built (the rout-start rule must come first: the file
closer's part is to stop the rear from going, which only matters once the rear goes first).

**Pursuit.** Classical ridge-open and ridge-outcrop run on to 420 s (the scenarios' `able_below`
ends removed in a copy of the pack, `after_s` 420), four seeds each, HEAD and with the
culmination rules; the loser is the side 30 % of whose men are broken first:

| | loser's loss in the fight (at the break) | added by the pursuit (to 420 s) | winner's loss |
|---|---|---|---|
| HEAD | 0.34-0.47, mean 0.39 | 0.01-0.13, mean 0.07 | 0.03-0.29 |
| with culmination | 0.31-0.47, mean 0.36 | 0.00-0.12, mean 0.04 | 0.03-0.23 |

(down = killed, wounded and taken.) Krentz 1985: the vanquished lost ~14 % over a whole battle,
most of it in the pursuit. The model has it upside down: the fight itself costs the loser two to
three times the whole historical loss, the pursuit a fraction of it. The culmination rules change
neither (the phalanx is decided by rout within 80 s of contact, before any halt or recoil word).
A scenario key to run on a stated time after the break (`[[outcome.end]] run_on_s`) would let
every battle measure the pursuit; rb-data `scenario.rs` is another agent's file: request.

### 4.1 The wound rule measured (switch on by default in a candidate, against its parent; 2 runs each)

Not a full panel (the queue held ~110 jobs; each pack's battles where wounded men fight on: the
1944 and 1916 infantry; the close-order packs drop every wounded man already, so the rule moves
nothing there). Off: raid-1916, lanzerath, bocage identical to the parent (fingerprint).

| scenario | value | parent | on | band |
|---|---|---|---|---|
| raid-1916 | raiders incapacitated or taken | 0.60 | 0.38 | 0-0.25 (MISS both; toward it) |
| | party back out (share) | 1.00 | 0.50 | 0.5-1 (ok both) |
| | prisoners taken | 6.5 | 12.0 | 1-15 |
| | defenders incapacitated | 17.0 | 26.0 | |
| lanzerath | attacker / defender incapacitated | 29.5 / 11.5 | 25.5 / 8.5 | |
| | loss ratio | 2.57 | 3.00 | 4-100 (MISS both; toward it) |
| bocage | attacker success | 0 of 2 | 2 of 2 | no band |
| hedgerow | attacker / defender incapacitated | 10.5 / 1.0 | 9.0 / 0.5 | |
| counterattack | attacker / defender incapacitated | 5.0 / 7.0 | 6.5 / 10.0 | |

Direction: a wounded man who leaves takes his rifle with him, so the side that takes more hits
(the defender, once the attack is among it: the raid's trench, the bocage) fights with fewer:
the raiders lose fewer, take more prisoners, and the bocage attack succeeds in both runs. Size:
up to a band's width on the raid and a flipped outcome on the bocage, from two runs each. Left
off everywhere: the two bands it touches it moves toward, but none enters, and the bocage flip
needs its own bands before it can be judged. To turn it on: a panel at 4 runs of the 1944 and
1916 packs (~60 CPU-min) and the K&S 1965 limb table (docs/42 §5, grade A) for the arm and leg
cells in place of the D ones.

## 7. What a measures agent can count (for T2; docs/38 §12)

The culmination states raise no `Event` of their own (a controller cannot push to the log);
they show in two places a counter can read:
- **The replay's decision trace** (`trace` entries of kind `reason`, the officer's reason string,
  set on the step he decides). The strings, one per decision:
  `regiment: renews the assault` (a separate attack ordered: count these + 1 for the first
  approach), `regiment: halts the line to fire`, `regiment: charges (cartridges gone, the enemy
  wavers)` (the charge launched: the colonel's position and the nearest enemy he believes give
  the range), `regiment: orders the retreat (enemy on his flank or rear | thrown back again |
  thrown back, spent)`; in close-order bodies without a regiment: `culminate: halts to fire`,
  `culminate: falls back in order`, `culminate: comes on again`, `culminate: orders the retreat
  (...)`.
- **The words of command** (`Event` `say`, Content::Code): the pack's word codes, napoleonic and
  1863 `forward`, `halt`, `charge` (close_order.words) and the culmination's `recoil` = 31 and
  `retire` = 32 (`[doctrine.napoleonic.close_order.culminate]`). A `forward` said by the top
  officer after a halt is a new attack; `recoil` a repulse; `retire` the end.

The cleanest counters for rb-sim `stats` (T2's file): on a `say` of `forward` by an officer with
no superior while his body stands, `attacks += 1`; on `charge`, record t and the distance from
the speaker to the nearest enemy up (Chamberlain's "not 30 yards").

## 8. Two Goose Green findings (E8, docs/44: tests, not targets)

**(a) The machine-gunner who fought through 16 wounds; a man hit in both arms who goes on
firing.** With `WOUND_WILL` off (everywhere) nothing in a wound but an arm row, the torso cap and
blood loss touches his fire, and the 1944-pattern controllers keep a man who can run in the
fight. With it on, every new wound that leaves him on his feet draws `leave_p` again (0.5 for
AIS 1): sixteen wounds leave a man in the fight with odds below 1 in 60 000, which is what the
record calls exceptional. Both arms: `inflict` cuts each arm by its own row, and the weapon's
handling reads the arms (rb-core `Capacities::weapon_handling`); whether a two-handed weapon takes
the lesser arm or the product is the open question K&S 1965 Table III answers (both arms weak:
75 % disability in assault, 50 % in defence; one arm lost: 75 %): the A-graded table to set
those cells from (docs/42 §5), not done here.

**(b) Men surrender one by one, never as a body.** The rules here act on formed bodies only:
`culminate` reads a company's roll and frame, and the rout of a close-order body is each man's
nerve with the flight contagion (`CO_FLIGHT_RATE`) among neighbours. Nothing carries over to men
in open order or a trench as a group state. What would: the same judgment as the commander's
(`Commander::judge`: his men he sees down, the enemy he sees on his flank or behind him,
repeated failure) made by the leader of a position (a squad or a trench bay) for his group: when
the enemy is in the position or behind it, the men near him who are up and not down are few
against those he sees, and his neighbouring positions have given up or gone, he gives up and
the group with him (one decision, his word, the men who hear it follow unless they can run).
That is a rule of rb-doctrine `squad` / `individual` (I3's files) with the surrender itself in
the kernel; the inputs exist in every man's belief. Not built here.

## 9. Agincourt (E10, docs/46): a fault fixed, and the contact rules' gaps

**(1) Fixed: the recoil on mud with nobody hit.** The hang test measured each man against the
frame's drill pace; on mud (0.65 of his pace) every man fell more than `hang_m` behind and the
officers read it as hanging back. Now a man hangs back when he is `hang_m` further behind his
place than the middle (median) of his company's men up: the going slows them all alike, the
faltering man falls behind the rest. The same holds for Little Round Top's slope and Hougoumont's
orchard (whatever lag they had from the ground no longer counts). The other half of E10's fix (a
formed body's march pace set by the going under its slowest file) is left designed: rb-doctrine
`close_order` frame speed times the kernel's slope and surface factor at the front rank, the
`frame_slope` switch (docs/29 §9.6, C12) generalised from slope to surface.

**(2) Depth wins as pure gain.** Left designed for the next close-order agent, in E10's order
(docs/46 §5); none is taken in my remaining time:
1. fallen men take up ground (heaps underfoot; a man stepping over one slows and may fall);
2. a push passes between bodies in contact (the rear ranks' weight carried through the ranks,
   BODY_SPACE's `pressed` chain already knows who presses whom), with harm from being pressed
   (a man pressed front and back cannot lift his arms: his strike and his handling capped);
3. armour's own weight as a cost on a man's energy (Askew: more than twice the energy);
4. fear only of missiles a man is not proof against (the contact and fire fear reading his
   protection).
With 2, sixteen ranks stop being free: the front ranks are crushed between the press and the
enemy, which is the record at Agincourt.

**In the viewer** (`Controller::formation_state`, V4's unit label): each man of a formed body
reports "retiring" (the retreat ordered), "falling back" (a recoil under way), "rallying"
(recoiled, standing out of range until the word forward), "halted" (halted to fire by the
culmination rule); a square's states come first. The 1863 regiment adds "charge" as before.

## 10. Bodies in contact, second part: five rules as built (agents N2, N3)

Built by N2 (`e4b2aa9`, the fifth in the checkout when it stopped; landed by N3) and measured by
N3 on 13 December. Each rule is a `[params]` switch, off in the compiled-in calibration: with
every switch off the binary is the one before, bit for bit (`rb fingerprint --vs` at limit 300,
seed 1: maida-1806, quatre-bras-1815, drill-cavalry-square, ridge-open, ridge-outcrop,
little-round-top-1863, agincourt-centre: identical). Ledger N27-N31.

### 10.1 The fallen take up ground (`BODY_UNDERFOOT`)

A man down (dead, unconscious, unable to walk) or lying (a wounded man fallen out, a man knocked
over in the press) lies on a disc of `UNDERFOOT_R_M` (0.5 m: a man lying takes about
1.7 x 0.45 m). A man on foot whose step ends on n such discs goes at `UNDERFOOT_PACE_K`^n of his
pace (0.5: a high step onto a soft, rolling surface; a heap of two at a quarter) and, for each
second of such going, falls with `UNDERFOOT_TRIP_RATE` x n (0.05); a man who falls lies, and is
underfoot himself, until he has got up. Rb-sim `kernel/bodyspace.rs` (`under`, `underfoot`, in
`body_step`), on top of `BODY_SPACE`. Sources: the general rule is docs/29 §9.2's body space
kept after a man falls; for its scale the chronicles of Agincourt (heaps "higher than a man" at
the banners: Gesta ch. 13, Waurin; disputed in scale, docs/43 §2.7). Grades C (the disc), D
(pace, trip).

### 10.2 The press (`CROWD_PRESS`)

The weight of the rear ranks, passed forward through the men who hold each other: a man whose
step is held by a pressed friend pushes him with his own weight and the push he carries (one
tick later, split among the friends who hold him). The push reaches the front only when the
rear actually closes up behind it; rear ranks standing at their places push nobody. A man
carrying the weight of `CROWD_PUSH_N` = 6 men cannot lift his arms (his thrust at
(1 - push / 6) of its chance: rb-sim `musket::strike` through `bodyspace::press_room`), and,
held in front, is knocked off his feet at `CROWD_FALL_RATE` 0.1 a second (and lies underfoot,
§10.1). Only one's own side presses. Sources: Fruin 1993 (forces of about 4,500 N from "six or
seven people pushing"), Still 2000 (above about 6 persons a square metre a crowd moves as a
fluid and people are pushed off their feet); grade C for the weight, D for the fall rate.
Othismos (the literal push of hoplite battle) is disputed (Krentz 1985, van Wees 2004 against;
Hanson 1989, Luginbill 1994 for): the rule takes no side; it acts only when the rear closes up.

### 10.3 A man in contact cannot turn (`CO_CONTACT_HOLD`)

A man in the ranks of a close-order body who believes an enemy on foot within `CO_HOLD_M`
(2.5 m: the spear's reach and a step) and a friend up within `CO_HOLD_BEHIND_M` (1.5 m: the
next rank) on the side away from that enemy does not break, whatever his stress: he stays,
shaken. He goes when the men behind him have gone, and then turns with the enemy at his back.
The men who can leave first are those behind the front and on the wings with no enemy at their
face. Rb-senses `close_nerve::held_in_contact`, called from `integrate::update_nerve` (the rout
gate of a man with `ctx.close_order`). Sources: du Picq, *Battle Studies* (the front rank cannot
flee; the body fails from the rear and the wings), Thucydides 5.72-73 and Krentz 1985 (Mantinea:
wings and rear give way first), Goldsworthy 1996 ch. 5. Grades: the rule B, the distances D.

### 10.4 Only the enemies who can come at him (`CONTACT_SCREEN`)

N2's fifth rule, written after its first held-out runs of Agincourt: docs/29 §9.1's fear of an
enemy close counts every enemy within 30 m, so a man of a line four deep facing a column sixteen
deep feels all sixteen ranks. With the switch on an enemy counts (in E and in the evidence of
being rushed) only when no nearer enemy stands within half a body's width (`BODY_W_M` / 2) of
the line from him and more than 0.3 m nearer. Friends are counted as before. Rb-senses
`close_nerve::screened`, called from `integrate::contact_threat` (unit test: a file of four
straight ahead screens three; two men abreast screen nobody). Grade D (the geometry). Against
it stands du Picq's own reading that the mass of a deep column is what acts on the defender's
morale (the "moral impulse"): the rule takes the other side of a disputed point.

### 10.5 Horse against a closed square (`CAV_SQUARE_ORDER`)

The fear of horsemen as a function of what a man sees of his own body's order. In a square, a
man who sees at least `CAV_ORDER_N` = 4 friends up within `CAV_ORDER_R_M` = 2 m feels no fear
from horsemen (`cavalry_fear` exposure 0); a man whose face has opened fears them as a man in
line (exposure 1, not `CAV_SQUARE_K` 0.15). A line is unchanged. What horsemen do reach him with
is felt by its own rules (a man hit, friends falling near him, friends fleeing). Sources (docs/22
§4-5, docs/42): men in square "felt safe" (Gronow; Mercer); no square was broken by the French
horse at Waterloo (Siborne); squares broke when opened by fire, a falling horse (Garcia
Hernandez, Oman V pp. 477-481) or caught forming. Grade B for the rule, D for the counts.


## 11. The five rules measured (N3, 13 December)

Binary: `e91d170` + the screen (landed as `2738572`); each rule switched on in a copy of the
classical and napoleonic packs (1415 and 1863 stand on them), `--pack`. Replays read with a
script of N2's (who breaks first, measured from his body's front along the line between the two
bodies; losses at the moment 30 % of a side is broken or down, and after; heaps = men down
within 1 m of one).

**Fingerprints, seed 1, whole run** (does the rule touch the battle at all?):

| rule | maida-1806 | drill-cavalry-square | little-round-top-1863 |
|---|---|---|---|
| BODY_UNDERFOOT | moves | (not run) | moves |
| CROWD_PRESS | identical | identical | identical |
| CO_CONTACT_HOLD | moves | identical | (not run) |
| CONTACT_SCREEN | moves | moves | moves |
| CAV_SQUARE_ORDER | identical | see below | identical |

**The ridge (classical, 2 x 96 hoplites 8 deep; the scenario's 240 s end lengthened to 600 s in
the copy, 4 seeds x 2 grounds):**

| | side broken (time) | first ten to break, m behind their front | loser's loss at the break | heaps (max) |
|---|---|---|---|---|
| rules off | 8 of 8, 193-231 s | 0.0-0.6 (the front rank) | 0.31-0.38 | 1-3 |
| BODY_UNDERFOOT | 8 of 8, 198-237 s | 0.0-0.4 | 0.31-0.39 | 1-3 |
| CROWD_PRESS | identical to off | | | |
| CO_CONTACT_HOLD | 7 of 8, 391-550 s | 0.4-2.4 (mostly the 2nd-3rd rank) | 0.26-0.34 | 2-9 |
| CONTACT_SCREEN | 8 of 8, 247-321 s | 0.0-0.6 (the front rank) | 0.31-0.34 | 1-3 |
| all five | **0 of 8** in 600 s | - | (lost 0.12-0.28 by 600 s) | 4-10 |
| UNDERFOOT + HOLD (+ the square's) | 7 of 8, 401-567 s | 1.4-2.1 | 0.23-0.33 | 3-9 |

**Agincourt** (`agincourt-centre` as it stands, on mud, limit 1200 s; 2 seeds; the French front
reaches the English line at about 300 s): English broken (30 %) at / English lost / French lost:

| | English break | English lost | French lost | men down, largest heap |
|---|---|---|---|---|
| rules off | 319-320 s | 0.61-0.69 | 0.05-0.06 | 11-17, 1-3 |
| BODY_UNDERFOOT | 320-322 s | 0.57-0.69 | 0.05-0.07 | 11-19, 1-3 |
| CROWD_PRESS | identical to off | | | |
| CO_CONTACT_HOLD | 336-343 s | 0.67 | 0.06-0.08 | 13-23, 1-3 |
| CONTACT_SCREEN | 346-350 s | 0.66-0.74 | 0.08-0.09 | 12-20, 2-3 |
| all five | 510-575 s (one run not ended by 1200 s) | 0.52-0.64 | 0.14 | 78-89, 9-10 |
| UNDERFOOT + HOLD (+ the square's) | 337-339 s | 0.66-0.69 | 0.06-0.08 | 14-23, 2-3 |

With the hold the English first breakers are still mostly in the front rank (0.0-0.3 m; a few at
2-4 m): to be looked at (whether the English men-at-arms see the rank behind within
`CO_HOLD_BEHIND_M` 1.5 m in the press of their four ranks). The English still break in every run: the held-out bands (French fail, English hold, English
killed and wounded 0.005-0.15) are missed as before. With all five rules the fight at the line
lasts four minutes instead of twenty seconds and heaps of nine or ten form: what the chronicles
describe, but the losses fall the wrong way.

**The press is exactly zero.** With `CROWD_PUSH_N` set to 0.5 (any push would take a man's arms
and knock him down) the replays of Agincourt (2 seeds), the ridge (both grounds) and the
fingerprint of Maida are identical to the rule off: no man ever stepped into a held friend.
Why: §13 (1).

**Maida** (`validate --only maida-1806`, seeds 1-4 one per job, values the mean of the four;
fitted bands). At HEAD (`e91d170`, every rule off) Maida meets **5 of 8**, not the 8 of 8 of
`a4a10fd`: a melee in seed 2 (0.25 against 0-0.2), the British killed and wounded 0.18 (band
0.03-0.15), the loss ratio 3.80 (4-20). Not these rules (all off); something landed between
`a4a10fd` and `e91d170` (a bisect is a request, §13).

| | bands met | sustained melee | British K+W share | ratio | per seed British K+W |
|---|---|---|---|---|---|
| rules off (HEAD) | 5 of 8 | 0.25 | 0.18 | 3.80 | 0.14 0.17 0.27 0.15 |
| UNDERFOOT + SQUARE | 5 of 8 | 0.25 | 0.24 | 3.73 | 0.27 0.24 0.10 0.33 |
| UNDERFOOT + HOLD + SQUARE (2 seeds) | 5 of 8 | **1.00** | 0.25 | 2.71 | 0.26 0.24 |

**Little Round Top, the real ground** (held out; 2 seeds off, 1 with UNDERFOOT + SQUARE: the
1863 pack stands on the napoleonic): 5 of 9 either way; Alabamians lost 0.62 (0.59), prisoners
0.01 (0.04) for 0.05-0.3, killed 75 (75) for 21-50: the misses N1 left are unchanged.

**The cavalry square drill** (fitted bands; the band "the square breaks" read with `side_broke`,
N2's fix of the metric that missed the square's rout, docs/41 §3): 

| | the square breaks (runs) | bands met | defender incap (mean) | attacker incap | horses killed by fire per horseman |
|---|---|---|---|---|---|
| rules off (HEAD) | 4 of 4 | 3 of 4 | 119 | 51 | 0.15 |
| CAV_SQUARE_ORDER | 1 of 4 (seed 4) | 3 of 4 | 56 | 84 | 0.23 |

At HEAD the square of the 42nd routs by nerve in every run (docs/41 §3: the metric hid it). With
the rule it stands in three runs of four; the fourth (seed 4, replay) breaks after the horse
has closed: 25 hits on the square by 240 s, 73 and 43 men down by 450 s, the rout after that
(21 broken at 600 s): a square opened by losses, which the sources allow.

**Quatre Bras** (fitted bands, 2 seeds; the 42nd caught forming square by lancers): rules off,
4 of 4 bands (the 42nd's K+W 0.07, a colour taken 0.00, prisoners 0.01); with
`CAV_SQUARE_ORDER`, 2 of 4 (K+W 0.10, a colour taken 0.50, prisoners 0.14: seed 1 loses a
colour and 27 % prisoners; defender incapacitated 102 for 20). The band (0-0.2 of runs)
is missed by one run in four either way; the defender's loss halves and the horsemen lose more.

## 12. Decisions: what is on where, and why (N3)

| rule | classical (1415 inherits) | napoleonic (1863 inherits) | why |
|---|---|---|---|
| BODY_UNDERFOOT | **on** | off | the general rule of body space kept after a fall; small effects on the ridge and at Agincourt, heaps where a fight lasts. Napoleonic off: with it Maida's British killed and wounded rise from 0.18 to 0.24 (4 seeds; band 0.03-0.15, already missed at HEAD) and no band is gained; within the noise of four seeds, but not shown harmless |
| CROWD_PRESS | off | off | never acts in any measured battle (§11): on, it would be an unmeasured rule the first time a body drives on; it waits on the drive (§13 (1)) |
| CO_CONTACT_HOLD | **on** | **off** | classical: moves the first break from the front rank to the 2nd-3rd rank, as the sources have it, and the loser's loss at the break down toward the sources (§11). Napoleonic: both seeds run (1, 2) turn into a sustained melee (1.00, band 0-0.2; 0.25 at HEAD), the British losing 0.25 (0.18 at HEAD), the ratio 2.71 (3.80). A musket-era body that breaks as the bayonets come breaks before they meet (du Picq: one side always gives way before the shock); the hold must apply to a man already fighting, not to a man whom a charge reaches. Refinement to build: held only when he has struck or been struck within a few seconds (rb-sim `close.last_strike` into the nerve's context) |
| CONTACT_SCREEN | off | off | takes the opposite side of du Picq's moral impulse of the mass (a 25-deep Theban column would frighten no more than an 8-deep one); with the hold, no side breaks on the ridge in 600 s (8 of 8). It also moves Maida, the square drill and Little Round Top, unmeasured there |
| CAV_SQUARE_ORDER | (no squares) | off | on the drill the square stands in 3 runs of 4 (it routs in 4 of 4 at HEAD, the band 0-0.2 missed either way); at Quatre Bras (2 seeds, fitted bands) it costs two: a colour of the 42nd taken 0.50 (0-0.4) and prisoners 0.14 (0-0.01), the defender incapacitated 102 for 20. The 42nd forms its square as the lancers come: every face is open while it forms, and an open face now fears horse as a line (exposure 1 for `CAV_SQUARE_K` 0.15). Refinement to measure: a closed face 0, an open one the square's 0.15 (as before), a line 1 |

## 13. Left for the next close-order agent (N2's designs, N3's findings)

**(1) The drive that makes a press (the missing half of §10.2).** The press never arose in any
measured battle (§11): the push is exactly zero (with `CROWD_PUSH_N` 0.5, where any push would
cripple a man's thrust and knock him down, ridge and Agincourt replays are identical to the rule
off). The reason is the frame: an assault's frame stops at its objective (`init_frame`: goal =
the distance to `to`), and a man keeps his place in it, so the rear ranks halt at their
intervals and nobody steps into a held man. At Agincourt the French column closes to about
1.5 men a square metre at the English line, a quarter of the crush density body space allows.
Only in `Mode::Charge` (goal None) does the frame run on into a held front. The rule to build
(rb-doctrine `close_order`, pack data, default off): an attacking body whose front is held by
an enemy keeps its frame moving at its step (`[close_order] drive = true`), so its rear closes
up and the push of §10.2 passes forward; the officer's word "halt" ends it. Sources for whether
a body drove on are the same disputed literature as othismos (§10.2); for the French at
Agincourt the chronicles say the rear pressed the front (Gesta ch. 13; Waurin, docs/43 §2.7).

**(2) The pursuit** (N2, corrected by B4's sheet, docs/42 §23). Krentz's 14 % (loser) and 5 %
(winner) are the dead only, over whole hoplite battles, and Krentz does not say most fell in the
pursuit (the Greeks "did not usually pursue far", Thucydides 5.73.4); docs/41 §2's "upside down"
overstated it. What the sources give: at the break killed and wounded stand near 1 : 1 to
1 : 1.5 between the sides (Berndt; du Picq); the loser's surplus comes after the break, as dead
in close-combat eras and as prisoners from the 17th century on (missing 0.30-0.80 of a routed
side's loss, Livermore). To measure it: `run_on_s` on `[[outcome.end]]` (the run goes on that
long after the end's condition first holds; the scenario reader is K5's: the key and its two
lines are a request) and event metrics counted after a mark (docs/38 §13.3: `event_count` of
`killed` / `surrendered` with `after` = the time the side broke; harness, not mine). Bands then:
at the break the loser's dead over the winner's 1-1.5 (Berndt, du Picq; B); after it the
loser's prisoners as a share of his loss 0.3-0.8 (Livermore; B) in the musket packs; the hoplite
ratio of dead 1 : 1.7 to 1 : 5.2 (Krentz; B) over the whole run. The ridge as it stands cannot
show a pursuit: its end condition (a side under 0.4 able) stops the run at the break.

**(3) The weight of armour** (N2's design). J1 put each piece of harness on its wearer's load
(docs/49 §5), so the load model (rb-sim `physique`, docs/19) already charges a man-at-arms
25-30 kg as if carried in a pack. Askew, Formenti and Minetti 2012 (*Proc R Soc B* 279:
640-644): walking in 15th-century armour cost 2.1-2.3 times the unloaded energy, and per
kilogram 1.9 (walking) to 2.3 (running) times the same mass on the back (memory, B). The rule:
`[protection.X] worn_cost_k` (default 1), the item's mass counted k times in
`physique::metabolic_w`: 1.9 for plate on limbs and body, 1 for a helmet. Not built: `physique`
is shared rb-sim code outside these files, and the Agincourt fight is decided in minutes where
W' binds, not the walking cost. Fatigue on blows needs a source sheet first (Goldsworthy 1996;
Sabin 2000 give the pauses of close combat, not its cost).

**(4) Roles as data** (N2's design). File closers (`file_closer = true` in the napoleonic
roles) and the colour party (hard-coded in kernel/cavalry.rs) belong in the pack: rb-data
`org.rs` and rb-core `BilletTraits` gain `colour = true`, read by kernel/cavalry.rs (today's
rule when no role has it); the close-order nerve reads a file closer in his belief as §10.3
reads the rank behind: a rear-rank man with a file closer up within `CO_HOLD_BEHIND_M` behind
him is held as the front rank is (the file closers' duty "to keep the men in their ranks",
Dundas 1798; the serre-files a pace behind the rear rank, Reglement 1791; memory, B), until the
file closer is down or gone. Needs a role byte on rb-core `FriendMark` (shared; a request).

**(5) Fitted thresholds carried to other packs** (N2, answer to D2's lint). ROUT_ON 0.9
(napoleonic, fitted to Maida; carried to 1863, classical, 1415): the rules here change who may
break and what a man in square fears, not the stress at which a man free to go goes; it stays a
fit on Maida and contaminates the classical and 1415 break readings and Little Round Top's.
FALLBACK_ON / OFF (1863, Little Round Top's fitting seeds) and the horses' `recovery_k`
(napoleonic cavalry drills; now `fit_on` in cavalry.toml) are untouched.

**(6) The hold for the musket packs.** As built, a man is held whenever an enemy stands within
2.5 m with a friend behind him: at Maida that turns the French column's arrival into a melee
nobody can leave (§12). The refinement: held only while he is fighting (he has struck or been
struck in the last few seconds: rb-sim `close.last_strike` passed into the nerve's context, a
shared rb-core field), so a body that gives way as the bayonets come still runs before they
meet (du Picq). Then measure it on Maida again.

**(7) Two things seen, not looked into.** At Agincourt, with the hold on, the English first
breakers are still mostly in the front rank (0.0-0.3 m behind it); whether the men-at-arms see
the rank behind within `CO_HOLD_BEHIND_M` 1.5 m, or the enemy within 2.5 m in the last 2 s, is
unchecked. And Maida meets 5 of 8 at `e91d170` with every rule here off (seed 2 a melee; the
British losses 0.18): something landed after `a4a10fd` (8 of 8) moved it; a bisect on seed 2
(fingerprint first) is a request to the coordinator.

## 14. When a formed body breaks (agent N4, 13 December)

The held-out encounters with a formed body all break it far too soon: Lechaeum's mora 157 s
after the first javelin with 6.6 killed (the record: hours, docs/54 §6), Agincourt's English in
every run (docs/46, §11), the ridge before the hold (§11). The close-order nerve was tuned on one
battle (Maida: `ROUT_ON` 0.9, `CO_DOWN_SHOCK`, `CO_PIN_K`; ledger §1 rows 4 and 8).

### 14.1 The trace: which term carries a man from Steady to Broken

A scratch binary (`b42ce3f` + an `RB_NERVE_TRACE` hook in `integrate::update_nerve`, never
committed) adds up, for each man in the ranks, each term's share of his stress (times his
resilience and the step) from the start, and prints the sums when his state changes. Seed 1 of
each, staged packs at HEAD; the men who break first are the first tenth of the side's breakers
(script `~/.cache/rb-agents/N4/nt.py`; who fell near them checked against the replay with
`passed.py`). Percentages are of the summed rise; "fall" is what took stress off over the same
time.

| term (code) | Maida 1806, French column (fitted) | Lechaeum 390 BC, the mora (held out) | Agincourt 1415, the English (held out) |
|---|---|---|---|
| under what | volleys at 30-80 m, then the charge | javelins from a chain at 34-49 m that never closes | the French column at the line, blows |
| first breakers: when, how many | 190-216 s (57 men), from the first volley ~170 s | 54-101 s (50 men), from the first javelin 1.5 s | 309-331 s (6 men), from contact ~300 s |
| stress summed to the break | 1.07 | 1.15 | 1.61 |
| friends seen to fall within 10 m, impulse `CO_DOWN_SHOCK` 0.03 each | **57 %** (23.6 men each) | **37 %** (16.4 men each) | 11 % (7.2) |
| friends down, the appraisal (`STRESS_SEVERITY_RATE` x `SEV_W_DOWN`) | 6 % | 14 % | 19 % |
| missiles passing (suppression, `STRESS_SUPP_RATE`) | 22 % | 19 % | 11 % |
| his own wound (`STRESS_HIT`, `STRESS_WOUND_RATE`) | 9 % | 11 % | 16 % |
| friends round him fleeing (`CO_FLIGHT_RATE`) | 4 % | 10 % | 0 % |
| the enemy close: assault evidence and `CONTACT_FEAR` (`STRESS_ASSAULTED_RATE`, `STRESS_ENEMY_CLOSE_RATE`, `SEV_W_ASSAULT`) | 0 % | 0 % | **40 %** |
| flank, friends falling back, leader | 1 % | 8 % | 2 % |
| what took stress off (leader near, quiet, relief, winning) | -0.92 | -0.25 | -1.22 |
| the drive at the rout gate (≥ 0.6 needed) | 1.21, of which `ROUT_K_CLOSE` 1.0 | 1.40, of which `ROUT_K_CLOSE` 1.0 | 1.71, of which `ROUT_K_CLOSE` 1.0 |
| all the side's breakers: contagion `CO_FLIGHT_RATE` | 29 % | 48 % | 1 % |
| rate of friends falling within 10 m of a first breaker | ~0.65 a second (23.6 in ~36 s) | ~0.17 a second (16.4 in ~94 s) | ~0.3 a second (7.2 in ~20 s) |

**What it shows.** (1) The term that carries the first men of a column to the break is the same
at Maida and at Lechaeum: friends seen to fall round him (`CO_DOWN_SHOCK` and the friends-down
appraisal: 63 % and 51 %), then the missiles passing (22 %, 19 %). At Maida 24 friends fall within
10 m of a man in 36 s of volleys; at Lechaeum 16 fall within 10 m of a man on the javelin side in
94 s (the hits are on the near files: 16 of the mora's 33 down within 10 m of each of them, checked
in the replay: real falls, not counted twice). The stress is a sum of the dose: nothing in it
weighs the rate, and under a steady shower nothing takes it off (relief needs 30 s with nothing
arriving: -0.25 at Lechaeum against -0.92 at Maida). So a body takes the dose that broke the
French column in two and a half minutes whatever brings it. (2) **At the rout gate nothing is
asked of a man in the ranks but the stress**: `ROUT_K_CLOSE` 1.0 is above `ROUT_DRIVE_MIN` 0.6 by
itself, so in close order the drive (contagion, the leader down, a flank threat, greenness) that an
open-order man needs is always there. A man past `ROUT_ON` breaks; the rest follow by contagion
(48 % of what broke the other men of the mora). (3) Agincourt is another thing: the English break
on the enemy at their faces (assault evidence and contact fear 40 %, friends falling 30 %) a few
seconds after the column reaches them, as N2 found (docs/46): the close fight's balance, not the
missile nerve.

**The one cause across the packs**: a formed body breaks on a dose of stress alone, with no
trigger asked of it, and the dose's scale was set on Maida's volleys at 30 m. The record (docs/42
§33) says the dose alone does not break a formed body: bodies bore 20-65 % losses over 1.5-8 h
under missiles they could not answer, and the breaks named came on a threat that can close
(Xenophon 4.5.17: "seeing the Athenian hoplites also coming against them"; Thucydides 4.36:
"attacked in front and behind").

**From the other side (G5, docs/57 §2).** At Maida the same term is now too weak: until `509f682`
a flat 20 m friend-hearing let a man perceive every fall within `CO_SHOCK_R_M` (10 m); hearing by
physics (`HEAR_MOVE`, on since) hears a fall in a volley's din only within about 3 m, so the
column takes less shock, breaks later (294 s against 263 s), the British close to the bayonet and
Maida meets 5 of 8 at HEAD. In the trace above (HEAD, hearing on) the French first breakers still
perceive 23.6 of the 25.6 falls within 10 m of them (the men who break first are those who see
most); the mean man of the column perceives fewer. `CO_DOWN_SHOCK` 0.03 was fitted with every
fall within 10 m perceived.

### 14.2 Three rules, each a `[params]` switch, off in the compiled-in calibration

1. **A formed body breaks on a threat that can close (`CO_BREAK_CLOSING`).** At the rout gate the
   close-order drive `ROUT_K_CLOSE` counts times what the man believes can close with him now:
   1 for an enemy on foot up within `CLOSE_ASSAULT_M` (30 m; seen in the last 10 s or placed by
   his fire) or horsemen he fears; else the larger of the evidence of being rushed and the share
   of the friends round him (`CO_SHOCK_R_M`) seen fleeing. An enemy on his flank who stands off is
   a missile threat, not one that closes (`ROUT_K_FLANK` still adds its 0.3, as before: alone it
   is not enough). Under missiles from men who stand off he grows shaken and stays in his rank;
   the stress, the shaken state and everything it does are unchanged. Rb-senses
   `close_nerve::closing`, called from `integrate::update_nerve`. Sources (docs/42 §33): Xenophon
   *Hell.* 4.5.16-17 (the mora "fewer and fainter of heart" for hours; it fled "seeing the
   Athenian hoplites also coming against them"), Thucydides 4.34-36 (Sphacteria: given ground
   under missiles, broken when "attacked in front and behind"), Plutarch *Crassus* 24-27 (the
   legions stood a day under arrows), the Waterloo squares under guns and skirmishers (the 27th
   lost two-thirds and did not break: Siborne, Kincaid). Grade A for the rule as the texts state
   it; no new number (the distances are those of the close assault and of horse).
2. **The hold in contact only while he fights (`CO_HOLD_FIGHTING`, `CO_FIGHT_S` 4 s, D).** N3's
   first item (§13 (6)): `CO_CONTACT_HOLD` holds a man only if he has struck or fired, or a blow
   or a round has come at him (hit or near miss), within `CO_FIGHT_S` (two thrusts and their
   recovery, `bayonet_interval_s` 2 s). A body that gives way as the bayonets come runs before
   they meet (du Picq); one locked in the fight cannot turn. `integrate::update_nerve` reads the
   man's own `last_struck_t` and `last_shot_t` (no shared field needed).
3. **The ranks felt (`CO_RANKS_FELT`).** A man in the ranks of a formed body perceives the men of
   his side's formed bodies within `CO_SHOCK_R_M` round him (presence and a fall) whatever the
   sight line and the din: by touch, the gap that opens beside him, the voices of his files
   (Mercer: "the shot every moment making great gaps in their squares, which the officers and
   sergeants were actively employed in filling up"). G5's proposal (docs/57), the condition
   `CO_DOWN_SHOCK` was fitted under, now stated as what a man in the ranks knows rather than as a
   flat hearing range. Hearing stays on for everything else. Rb-senses `lib::friend_look`
   (`in_ranks_together`). Grade D for the 10 m (as `CO_SHOCK_R_M`).

With every switch off the binary is the one before (fingerprint, §14.3).

### 14.3 Measured (N4, 13 December)

One binary (`cf56387`: `b42ce3f` + the three rules; the code landed as `9a70316`), each switch on
in a copy of HEAD's packs (`--pack`, `RB_WIP=1`), one job a seed. **Identity**: `rb fingerprint
--vs` the trace binary (state, seed 1, limit 300): maida-1806, quatre-bras-1815,
drill-cavalry-square, ridge-open, ridge-outcrop, little-round-top-1863 **IDENTICAL 6 of 6**. The
"off" column is HEAD as it stands (Maida 5 of 8 since `509f682`, G5's finding, docs/57 §2).
C = `CO_BREAK_CLOSING`, F = `CO_HOLD_FIGHTING` (with `CO_CONTACT_HOLD` on in napoleonic; it is
already on in classical), R = `CO_RANKS_FELT`. Bands met on the mean of the seeds.

| encounter (seeds) | role | off | C | R | F | CF | CR | RF | CFR |
|---|---|---|---|---|---|---|---|---|---|
| lechaeum-mora (8; 4 for CFR, 2 CR) | held out | 4 of 8 readable (E14: broken 8 of 8 at 157 s) | 2 of 8: **broken in 1 of 8** (314 s); killed 16.8 in 600 s | | | | 2 of 6 (no break) | | 2 of 6 (no break) |
| agincourt-centre (4; 2 CFR) | held out | 0 of 11 (G5, docs/57 §3) | 0 of 9 (English K+W 0.26, as off) | | | | | | 0 of 9 |
| ridge-open, ridge-outcrop (4 each, clock 900 s) | (no bands) | broken 401-566 / 414-631 s; first ten breakers 0.8-2.1 m behind the front; loser's loss at the break 0.23-0.39 | **identical to off** in 8 of 8 | | | | | | broken 344-468 / 340-559 s; first breakers 0-0.9 m (the front rank) |
| maida-1806 (4) | fitted | 5 of 8 (melee 0.25, British K+W 0.18, ratio 3.8) | 6 of 8 (gap 31 m, melee 0.25, British 0.19) | **7 of 8** (no melee in 4 of 4, gap 25 m, ratio 5.3; British 0.21: seed 3 0.48) | 6 of 8 (melee 0.25, as off) | 7 of 8 (melee 0.50) | 3 of 8 | 6 of 8 (melee in seed 1) | 2 of 8 |
| quatre-bras-1815 (2) | fitted | 4 of 4 | | 4 of 4 | | | 3 of 4 (prisoners 0.04) | | 3 of 4 |
| drill-cavalry-square (4) | fitted | 3 of 4 (the square breaks 4 of 4) | 3 of 4 (**breaks 2 of 4**) | 3 of 4 (4 of 4) | | | 3 of 4 (2 of 4) | | |
| little-round-top-1863-real (2) | held out | 5 of 9 (Alabamians lost 0.63, prisoners 0.02) | 4 of 9 (lost 0.71) | 5 of 9 (lost 0.77; prisoners 0.05, met) | | | 5 of 9 | | 5 of 9 |
| rorke-first-assaults (1) | held out | 2 of 6 (the garrison holds and does not break; the Zulu rout 1.00) | | 2 of 6, every value as off | | | | | |

**Lechaeum** with C: the mora stands its 600 s under the javelins in 7 of 8 runs and loses about
17 killed (100 an hour, inside the record's 50-250 an hour) and grows shaken; in the eighth it
breaks at 314 s. Its "break" band (0.7-1.0) now misses: the slice ends at 600 s and does not field
Callias's hoplites, whose approach the record makes the cause (Xenophon 4.5.17); before, the band
was met in 157 s for the wrong cause (docs/54 §7). The time to the break and the distance are no
longer readable in a 600 s slice: a longer slice with the Athenian hoplites (docs/54 §3) is the
test. **Agincourt** is unmoved: its English break with the French at their faces (§14.1 (3)), a
closing threat by any reading. **The ridge** is identical with C (contact gives the trigger in
every run), and with the 900 s clock every run breaks a side (401-631 s; docs/57 §3's change, made
here). **Maida**: C alone 6 of 8, R alone 7 of 8 (G5's cause repaired: the column breaks again at
the volleys, no melee in 4 of 4), C with R 3 of 8: with every fall felt and the break waiting for
a closing threat, the column stands its shock until the British are within 30 m or charging, and
breaks at 3.6-70 m with melee. So the two rules answer the same question from two sides and do not
add: C says a dose of shock alone does not break a body; R restores the dose `CO_DOWN_SHOCK` was
fitted on.

### 14.4 What is on, where, and why

| rule | classical (390bc, 1415 inherit) | napoleonic (1863, 1879 inherit) | why |
|---|---|---|---|
| CO_BREAK_CLOSING | **on** | off | classical: the held-out Lechaeum moves the way the record does (no break under javelins alone in 7 of 8), the ridge is identical, Agincourt unmoved. Napoleonic: Maida 5 -> 6 and the square 4 -> 2 breaks of 4, but Little Round Top 5 -> 4 (the Alabamians stand longer under fire and lose more: their attack ends by breaking in the model, by an order in the record, docs/41 §1.3), and with R Maida falls to 3 of 8 |
| CO_RANKS_FELT | off (not measured alone) | **on** | Maida 5 -> 7 of 8, Quatre Bras, the square and Little Round Top lose no band (prisoners at Little Round Top now met): no measured napoleonic band lost |
| CO_HOLD_FIGHTING | off | off | napoleonic: the hold becomes possible (melee 0.25 as off, not N3's 1.00) but gains no band over R alone (RF 6 of 8, a melee in seed 1); classical: it frees the front rank between blows and the first breakers return to it (0-0.9 m), against du Picq |

**The Maida-tuned constants.** None is replaced. `CO_DOWN_SHOCK` 0.03 stays as fitted: R makes the
condition it was fitted under true again (every fall within 10 m perceived), which is why Maida
recovers. `ROUT_ON` 0.9 and `CO_PIN_K` 3 are untouched. What C shows about them: in the classical
pack the break no longer rests on the stress dose alone, so `ROUT_ON` there decides who is shaken
and stays, not who runs; in the napoleonic pack the column at Maida breaks on the dose at 30-70 m
before any closing threat (gap 36 m with C off), and with C and R together it no longer does: the
fitted column's break *is* a dose break, which the record allows for a column under volleys at
close range (Oman's 1er Léger broke "under the third volley") and which C, stated for missiles
from men who stand off, does not separate from a volley at 30 m. **The refinement this points
to**: a threat that can close is an enemy body within its charge's distance (a formed line at
30-80 m with bayonets fixed can close; peltasts who run from hoplites cannot), not a fixed 30 m;
that needs the enemy's ability to close (his order, his formation, the ground) in the man's
belief: not built.

### 14.5 Left, in order

1. **A closing threat as the enemy's ability to close** (above): a formed enemy body facing him
   within its charge distance counts; skirmishers or missile men who give ground do not. Then C
   for the napoleonic pack, measured with R.
2. **Lechaeum's longer slice** with Callias's hoplites (E14's cut, docs/54 §3): the test of C is
   whether the mora breaks when they come on.
3. **The sally** (docs/54 §2 item 1; N3's list): not designed today.
4. **A light wound that keeps its rank** (docs/42 §33.2 (b)): the record stresses lingering wounds
   but gives no share; not built. Steadiness per army: no source grades it (§33.2 (d)).
5. **F for the classical pack**: the window `CO_FIGHT_S` frees the front rank between blows; the
   refinement is to hold a man while the man facing him is still up and within reach, whatever the
   last blow.
6. Little Round Top's Alabamians (0.63-0.77 lost against 0.2-0.5): their attack ends by breaking,
   not by the colonel's order (docs/41 §1.3's culmination does not fire): the stream's oldest miss.

## 15. Agincourt's lost bands, the drive, a threat that can charge, the sally (agent N5, 13 December)

### 15.0 Agincourt: the commit and the cause

**The commit** (docs/57 §3: 2 of 11 at `693c8c5`, 0 of 11 at `9d36863`). `693c8c5` is T3's commit
before a rebase; its landed twin is `8fdf1fb` (the same code; the trees differ by one 1415 drill
file the scenario does not read). The 1415 pack is a directory pack, so each commit was run with
its own packs staged (`git archive` of 1415, classical, napoleonic at that commit), seed 1, 600 s,
`fingerprint-one`: `8fdf1fb` with its packs, state `8bb52d2f` (English broken at 325 s); `78f111a`
with its packs, `a766cf8c` (320 s). Between them every code commit and one data commit,
**`f7398c7`** (N2 at J1's request: the English archers' rank interval `rank_m` 0.9 -> 2.0 m, so that
every rank can draw). The binary of `78f111a` with the packs of `f7398c7`'s parent (`33b3645`) gives
`8bb52d2f`, with the packs of `f7398c7` `a766cf8c`: the code between the two commits changes nothing
here, the archers' interval moves it. One build (`8fdf1fb`); the rest ran on the cached `78f111a`.
`validate --only agincourt-centre`, one job a seed (1-4), binary `78f111a`, packs of `33b3645`
(the parent) against packs of `f7398c7` (rbq 8018-8025): **2 of 11 -> 0 of 11**; English killed and
wounded 0.11 -> 0.17 (band 0.01-0.15; per seed 0.11 0.13 0.12 0.09 -> 0.21 0.15 0.16 0.14), French
prisoners 0.033 -> 0.020 (0.03-0.3), arrows per archer 1.52 -> 2.48 (24-100), French K+W 0.07 -> 0.06,
the English broken in 4 of 4 either way. The rest of the way to `9d36863`'s 0.26 is later (the
classical hold and underfoot of `bb17af4`, docs/57 §3: 0.17 -> 0.26 with them).

**The trace at HEAD** (N4's trace binary `b42ce3f` + `RB_NERVE_TRACE`, the packs as committed at
`b42ce3f`, seed 1, `replay`, rbq 7890; the English broken at 320 s; scripts
`~/.cache/rb-agents/N5/py/faces.py`, `around.py`). The first twelve English to break (309-335 s,
contact at ~300 s):

| | first English breakers (309-335 s) |
|---|---|
| who | **archers of the left wedge's front rank** (Vintenar 70, Archers 71, 72, 75, 77, 79, 81, 83, 84, 86) where the French column (24 m) laps the men-at-arms' front (16 m) at x 10-14 m; two men-at-arms of the left end last |
| French up within 1.5 / 2.5 / 5 m | 0-6 / 2-19 / 18-62, their nearest at 0.45-2.3 m |
| their state | steady (6-18 of those within 2.5 m), 1-2 shaken |
| French within 30 m against English | 383-408 against 114-123: the contact fear E/(1+F) 1.9-3.9 (the cap `CONTACT_T_MAX` 3) |
| the French crowd at their faces | 0.4-1.4 men a m² (the crush is 4-7; `CROWD_PRESS` takes a man's arms at 6 men's weight): the press is zero |
| friend of his file behind him within `CO_HOLD_BEHIND_M` 1.5 m | 0 for 8 of 12, 1-2 for the rest (the archers' ranks stand 2.0 m apart): the hold (on in classical) cannot take them |
| down within 5 m | English 3-11, French 1 |
| their stress (N4's sums, first tenth) | assault evidence and contact fear 40 %, friends falling round them 30 % (seen to fall, appraised), their own hits 14 %, blows' suppression 11 % |

**The cause in five sentences.** (1) The first English to break are the front rank of the archers'
wedge, where the deeper and wider French column laps the men-at-arms' end, not the men-at-arms.
(2) Since `f7398c7` the archers' rear ranks loose through their own front rank (16 hits of English
arrows on English men in seed 1, "Archer 117 hits Archer 116 (Head) at 1 m"; 12-13 English down,
0.09 of 140, before the French arrive at ~300 s), which is most of the English loss's rise of
`f7398c7` (0.11 -> 0.17): the arc rule (J1, docs/49 §3) does not make an arrow clear the man in front.
(3) The same 2.0 m interval puts no man of the rank behind within the hold's 1.5 m, so
`CO_CONTACT_HOLD` (on in classical) never takes a front archer, and the wedge, thinned by its own
arrows, meets the column with fewer friends round each man. (4) The French at their faces stand at a
quarter of the crush, fresh and steady, because an assault's frame stops at its objective: the press
is zero, the French front strikes with whole arms, and the stress counts every one of the 400 French
within 30 m as a man who can come at him (the contact fear at its cap). (5) So the bands are lost by a
fault of missiles (the friendly arrows, not mine: §15.6 item 1) and by the hold's distance against a
drill's own interval; the drive that makes a press (§13 (1)) was the rule the trace pointed at for
the French side, and is built and measured below.

**K6's walls** (the coordinator's question): the slice's side walls are earth 3.0 m at x = 9 and 35 m,
which a man can climb since `4dbe46c` (after the bisected commit). In the trace no man of either side
leaves x 9.0-34.8 m in 600 s: the walls are not crossed and the break is not the file's. Left as they
are (the record's woods, restated by their owner if a run shows a crossing).

### 15.1 The drive (`[close_order] drive_m`; with `CROWD_PRESS`)

N2's design (§13 (1)), built. An assault whose frame has reached its objective (the frame's goal)
goes on at its ordinary step, up to `pursue_m` beyond the objective, while an enemy on foot, up and
seen in the last 2 s, stands ahead of its front (from 2 m behind the line of its front rank to
`drive_m` beyond it, within its half-front and a metre). Each man moves the frame himself, as every
man of a body does; the front rank is held by the enemy (body space), the ranks behind walk on into
it, and the push of §10.2 (`CROWD_PRESS`) passes forward: a front man under six men's weight cannot
lift his arms and, held in front, is knocked down at `CROWD_FALL_RATE`. The halt (a word, the
culmination's halt, recoil or retreat, a square, a charge) ends it; a body on `move` or `defend`
never drives. Rb-doctrine `close_order.rs` (`front_held`, in `Formed::step`); off when `drive_m`
is absent (0). `drive_m` 3.0 m (D: the spear's reach and a step, as `CO_HOLD_M` 2.5 m). Sources for
a body that drove on into a held front: the French at Agincourt, the rear pressing the front until
the front ranks were borne down (Gesta ch. 13; Waurin, docs/43 §2.7: B for the event); the push of
hoplite battle is disputed (§10.2: Krentz 1985, van Wees 2004 against; Hanson 1989, Luginbill 1994
for): the rule acts only when the body is at its objective with the enemy standing at its front.

### 15.2 A threat that can close is an enemy body able to charge (`CO_CLOSE_CHARGE`)

N4's refinement (§14.5 item 1), under its own key, with `CO_BREAK_CLOSING`. Besides an enemy on foot
within `CLOSE_ASSAULT_M` (30 m), the close-order drive counts in full an enemy on foot seen in the last
10 s within `CO_CHARGE_REACH_M` (100 m, D) **who stands in a body** (at least `CO_FORMED_N` 2 others of
his side seen within `CO_FORMED_R_M` 1.5 m of him: shoulder to shoulder, not a chain) and whom he does
not see this step going from him or fleeing (his own state). A formed line at 30-100 m can close; a
chain of javelin men or skirmishers who give ground cannot, at any distance beyond 30 m. Rb-senses
`close_nerve::charge_threat`, asked in `integrate::update_nerve` only of a man whose stress has passed
`ROUT_ON` (the one whose drive decides; the rule costs nothing for the others). Unit test
`a_formed_body_can_charge_a_chain_cannot`. Sources: Maida, the 78th's charge from 20-30 yd after its
third volley (Oman 1930 p. 54, C); the 20th Maine's from "less than 100 yards" (Chamberlain, memory,
D); the column's pas de charge from 150 m (napoleonic french.toml, D); against: "they caught no one,
since they were hoplites pursuing peltasts at the distance of a javelin's cast" (Xenophon Hell.
4.5.15, A). The enemy's own drill (`charge_m`) is not in the man's belief: what he knows is that a
body standing formed within a minute's run can be on him.

### 15.3 The sally (`[close_order.sally]`)

Docs/54 §2 item 1. The leader of each company (its acting leader; at Lechaeum each lochagos) gives
the word `word` when men of his company he believes up have newly gone down or been wounded (missiles
taken), an enemy on foot stands within `reach_m` of the company's front centre and none within 10 m
(he stands off: no close fight is on), the body is in its ranks (not charging, in square, loose or
recoiling), and `again_s` has passed since the last sally came back; he gives `recall` when the chase
has had its time (twice `pursue_m` at the charge pace). The party is the share `share` of his rank and
file whose places lie nearest the enemy (by each place's projection on the bearing from the frame's
centre to the nearest enemy: the ranks or files of the threatened side), as each man works it out
from his own place. A man of the party runs at the charge pace at the nearest enemy he sees, strikes
him if he reaches him, and turns back at `pursue_m` from his place, after 60 s, when no enemy is within
`reach_m` of him, or on the recall; he goes back to his place at the quick step and falls in. What
happens to him on the way is the model's (the javelins of the men he chased). The body's frame goes on
as ordered. Rb-doctrine `close_order/sally.rs`; off without the table. Classical hoplite (measured in
a pack copy): `word` 33, `recall` 34, `reach_m` 50 m (D: "at the distance of a javelin's cast",
Hell. 4.5.15, A; the light javelin's cast 32-49 m, docs/42 §28.4, B), `share` 0.25 (D: "the first
ten year-classes", 4.5.14, A, of the forty a Spartan served), `again_s` 120 s (D: no source gives
the interval of "again and again", 4.5.16: a party's time to fall in and get its breath). The
chase's length is the drill's `pursue_m` (30 m classical: Thucydides 5.73.4); no new number. Not
built: the commander's (the polemarch's) word over the companies (each lochagos decides for his
own), the cavalry with the third sally, the youngest men by a flag on the man (by place instead).

### 15.4 Measured (N5, 13 December)

One binary for everything: `ed397d1` (HEAD `c622e76` + the three rules; built once, rbq), each rule
switched on in a copy of HEAD's packs (`~/.cache/rb-agents/N5/mkpacks.sh`), `RB_WIP=1`, one job a
seed. **Identity** (`rb fingerprint --vs` the binary of `a4d2dbd`, state, seed 1, limit 300; rbq
8238-8243): ridge-open, ridge-outcrop, drill-cavalry-square, quatre-bras-1815,
little-round-top-1863 IDENTICAL; maida-1806 not run (cancelled after 40 min in a queue of 190 jobs; the code is the same for every pack and the rules are read only behind their keys). Variants: **off** = HEAD's packs (classical
with `CO_BREAK_CLOSING`, `CO_CONTACT_HOLD`, `BODY_UNDERFOOT` on; napoleonic with `CO_RANKS_FELT`
on); **D** = classical + `drive_m` 3 m in the hoplite drill + `CROWD_PRESS` on; **S** = classical +
the sally table; **K** = `CO_CLOSE_CHARGE` on (napoleonic: with `CO_BREAK_CLOSING` on beside
`CO_RANKS_FELT`); **DKS** = all three in classical, K in napoleonic.

| encounter (seeds) | role | off | D | S | K | DKS |
|---|---|---|---|---|---|---|
| agincourt-centre (4) | held out | 0 of 11; English K+W 0.26, French K+W 0.08, ratio 0.12, prisoners 0.005; English broken 4 of 4 | 1 of 11 (prisoners 0.033 met); **English K+W 0.37**, French 0.10, ratio 0.25; broken 4 of 4 | | | 0 of 11; English 0.39, French 0.10 |
| lechaeum-mora (8; off 4) | held out | 2 of 8; **broken 0 of 4**; killed 18 (7-26) | | 3 of 8; **broken 7 of 8** at 232-596 s (mean 324); killed 10.9 | | 3 of 8; broken 8 of 8 at 122-383 s (mean 234); killed 10.8 |
| ridge-open / ridge-outcrop (4 each, 900 s clock) | no bands | a side broken 4 of 4 (attacker 3) at 402-567 / 415-633 s; attacker incapacitated median 29 / 31 | a side broken 1 of 4 / 2 of 4 (the attacker), the rest at the clock; attacker incapacitated 38 / 37, wounded 29 / 30 (16 / 13 off) | | | identical to D |
| maida-1806 (4) | fitted | 7 of 8 (British K+W 0.21: seed 3 0.48) | | | **7 of 8** (British 0.15 met; the gap at the break 44 m, band 10-35: seeds 2-4 at 44-72 m) | |
| quatre-bras-1815 (2) | fitted | 4 of 4 | | | 3 of 4 (the 42nd taken prisoner 0.015, band 0-0.01: per seed 0.02 0.01; K+W 0.075) | |
| drill-cavalry-square (4) | fitted | 3 of 4 (the square breaks 4 of 4) | | | 3 of 4 (breaks 4 of 4) | |
| little-round-top-1863-real (2) | held out | 5 of 9 (Alabamians lost 0.77, killed 90.5) | | | 5 of 9 (0.735, killed 84.5) | |

**The drive at Agincourt** (seed 1 replay, `py/press.py`): no press forms. The English four ranks
do not hold the French front: by 330 s the French front stands at y 22.7 m, 17 m inside the English
line's place (off: at the line, y 40.2), the English down 36 (22 off), French 12 (7); the French in the
3 m behind their front 0.3 a m² (2.2 off, where they had piled at the halted frame). The drive carries
the column through a line that gives way instead of into one that holds; the press needs a front that
holds, which at Agincourt the English nerve (§15.0) does not give. **The friendly arrows**: in every
Agincourt run since `f7398c7` the archers' rear ranks loose through their own front rank (16 hits of
English on English in seed 1, 12-13 English down before the French arrive at ~300 s; "Archer 117 hits
Archer 116 (Head) at 1 m"): the arc rule of J1 (docs/49 §3) passes an arrow through the man 1-2 m in
front. That is most of the 0.11 -> 0.17 of `f7398c7` (13 of 140 = 0.09 before contact). Not mine
(missiles); a request below.

**The sally at Lechaeum** (seeds 1-4 replayed, `py/sally.py`): the four lochagoi give the word at
120 s (the first sally waits `again_s` from the start: a fault of the build, the leader's last recall
is 0 s, not never), 2-3 companies a sally, recalled at 144 s; one sally in 600 s in three runs, two in
one. Readings of the four commented bands (not scored; their ranges are the whole action's): #6 sallies
1-2 in 600 s (3-8 over hours); #7 the mora killed from the first word to 60 s after the recall 0-3
(5-20); #8 sallies that hurt a peltast 0 of 5 (0-0.34: met, "they caught no one"); #9 the farthest
man out about 27-28 m in the runs where nothing else moved (40-300 m: the drill's `pursue_m` 30 m
binds; Konecny's "barely more than 200 m" says the chase is the breath's, not the pursuit's). And
**the mora breaks in 7 of 8** (0 of 4 off): the first breakers stand 37-49 m from the peltasts, beyond
the 30 m of `CO_BREAK_CLOSING`; in two of four runs single men break before the first sally (42 s, 88 s).
What carries the break after a sally was not traced (no build was left for it): the candidates are the
peltasts coming back on at the run as the party turns (the evidence of being rushed, which
`CO_BREAK_CLOSING` counts as a closing threat; XEN 4.5.15-16 has exactly this: "when they turned
back, the peltasts pursued"), and the party's own men running back to the ranks seen as friends
falling back. **K at Lechaeum** (DKS against S, the same runs otherwise): the break comes sooner
(mean 234 s against 324): the peltasts' support company stands in close order 100 m behind the chain
(5-8 men within 1.5 m of each of its men), which `CO_FORMED_N` reads as a body able to charge. A body
in formation is not one that will charge: the peltasts' orders (never to close, 4.5.15) are not in the
hoplites' belief, and the rule cannot tell them from Callias's hoplites.

### 15.5 What is on, where, and why

| rule | classical (390bc, 1415 inherit) | napoleonic (1863, 1879 inherit) | why |
|---|---|---|---|
| the drive (`drive_m`, with `CROWD_PRESS`) | **off** (no `drive_m` in the hoplite drill) | off (no key) | Agincourt: the English loss 0.26 -> 0.37 (band 0.01-0.15), the French carried through a line that gives way, no press; the ridge: fewer breaks in 900 s and more men hurt, against no band. It is the half of the press N2 designed, built and shown to work only where a front holds |
| `CO_CLOSE_CHARGE` | off | **off** | napoleonic: with `CO_BREAK_CLOSING` and `CO_RANKS_FELT` it repairs N4's CR (Maida 3 -> 7 of 8, Little Round Top 5 of 9, the square 3 of 4) but gains no band over `CO_RANKS_FELT` alone (7 of 8, another band: the gap 44 m for the British K+W) and loses Quatre Bras's prisoners band (4 -> 3 of 4) and so gives no reason to switch `CO_BREAK_CLOSING` on there; classical: it reads the peltasts' formed support company as a charging body and breaks the mora sooner |
| the sally (`[close_order.sally]`) | off (no table) | off | the mora breaks in 7 of 8 runs with it (0 of 4 without); the sally readings: no peltast caught (met), the chase 28 m (the drill's pursuit, not the breath), killed in the first sally 0-3 |

No default changed; nothing changes for E17 (napoleonic as HEAD has it).

### 15.6 Left, in order

1. **The friendly arrows** (J1's area, missiles): the archers' rear ranks shoot through their own front
   rank at Agincourt since the 2 m interval let them loose (12-13 English down before contact, seed 1).
   An arrow loosed at a high angle must clear the men in front (docs/46 §5.3; docs/49 §3): until it does,
   the English loss band reads the archers' own arrows.
2. **The hold for a drill's own rank interval**: `CO_HOLD_BEHIND_M` 1.5 m cannot see the next rank of a
   body whose ranks stand 2 m apart (the archers); the next rank as the drill's `rank_m` plus a margin
   is the general statement (the man knows his drill's interval), then Agincourt's first breakers
   re-measured.
3. **What the fear of contact counts** at Agincourt (40 % of the first breakers' stress: 400 French
   within 30 m against 120 English): `CONTACT_SCREEN` (built, off, §12) or a cap of E by the men who
   can reach him; the disputed point of du Picq's mass stays the decision.
4. **The sally, traced**: why the mora breaks after its sallies (the peltasts' return as the evidence of
   being rushed, or the party's return as friends falling back); the leader's first sally not delayed by
   `again_s` (State::recall_at from -inf); the chase to the breath (W') rather than `pursue_m`; then
   Lechaeum's 8 seeds again. The longer slice with Callias (E18) is its real test.
5. **A charging body as the enemy's intent, not his formation**: K's formed test cannot tell a peltast
   support company from a hoplite line; what a man can know of an enemy body's will to close (it comes
   on at him; it carries no missiles; it is of the arm that closes) is the refinement.
6. **The drive where a front holds**: the ridge (D: fewer breaks, more wounded, against no band) is the
   test once the ridges have bands (docs/42's hoplite losses at the break, §13 (2)).
