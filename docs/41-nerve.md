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
- **The men who lose heart give ground** (added after the first classical runs, before any band
  was read: no culmination word was ever given there, because a shaken man standing in the
  ranks shows nothing): a shaken man of an attacking body stands `hang_m` + 1 m behind his place
  (du Picq: the men who lose heart shrink back where they can). A man pressed by the ranks
  behind him cannot (body space, docs/29 §9.2), so it is the rear ranks and the files with room
  that melt first, and his officer sees it as hanging back, halted or on the march.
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
- his body has recoiled `max_pushes` times (repeated repulse), or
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
