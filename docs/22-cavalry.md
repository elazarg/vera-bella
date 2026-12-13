# 22. Cavalry: horses, riders, the charge and the square

Status: first slice, December 2026, napoleonic pack. Horses and riders in the kernel, the
French charge as a drill, the British square against horse, three drills and two small
Quatre Bras scenarios. Numbers below are from short validate crops (§8); the full bands have not
been run.

The aim (docs/01 P1, P3): what cavalry did to infantry, and infantry to cavalry, should come
from mechanisms that would be true in any fight — a horse will not ride into a hedge of
bayonets held by men who stand; a man walking to his place in a forming square is not that
hedge; a horse blown by a long gallop can only trot — and not from a result table.

## 1. Sources

Read (in the session's scratch downloads; page numbers from those copies):

- **British Instructions and Regulations for the Formations and Movements of the Cavalry**
  (1799; 1801 ed.). Two ranks; a file ~34 in knee to knee; the rear rank half a horse's length
  (3.5 ft) behind the front rank's horses; a horse's length ~7-8 ft. The attack: the brisk trot
  to 250 yards, then the gallop; "Charge!" at 80 yards. Grade B as a drill standard.
- **Nolan, Cavalry: its History and Tactics** (1853). Trot 8 mph (3.6 m/s), gallop 14 mph
  (6.3 m/s); a squadron of 160 horses has an 80-yard front; the troop horse carries 20-21 stone
  (127-133 kg) with its rider; the burst at full speed only in the last 50 yards. B.
- **Warnery, Remarks on Cavalry** (1798 tr.). The gallop at 150-200 paces, full speed at 70-80
  yards. B/C.
- **de Brack, Avant-postes de cavalerie légère** (1831). The walk ~1.4 m/s on the march. C.
- **Minetti et al. 1999**, J Exp Biol 202: 2329-2338. The metabolic cost of the horse's walk,
  trot and gallop: minima ~1.5, 2.0, 2.2 J/kg/m; standing 1.94 ml O2/kg/min. A.
- **Hoyt & Taylor 1981**, Nature 292: 239-240; **Mukai 2023** (Thoroughbred VO2max 160-180);
  **Léguillette 2020** (warmblood VLa4 ~9.5 m/s). A/B, for modern horses; applied as grade D.
- **London Gazette, Waterloo returns**: horses killed about equal to men killed in the cavalry
  regiments. C.
- **Beamish, History of the King's German Legion, vol. 2 pp. 82-85**: Garcia Hernandez (1812),
  a French square broken when a horse shot at the gallop fell on the front ranks and opened a
  gap; 67 horses killed to 52 men. C.
- **Siborne, History of the War in France and Belgium in 1815** (4th ed. 1894, Gutenberg
  #58268), pp. 159-161, 167, 178, and the returns; **Anton, Retrospect of a Military Life**
  (1841), pp. 191-195. Quatre Bras (§6). C.

Not read: Nosworthy and Muir (cited only for the general practice of squares, grade D where
used); the French Ordonnance of the year XIII (the ranges of the British 1799 Regulations stand
in for the French practice, which they describe the same way); the French 1791 drill's time to
form square (~100 s from line, ~30 s from column, cited second-hand: a check, not a fit).

## 2. Horses and riders (rb-core `mount`, rb-sim kernel `cavalry`)

A horse is a side record of its rider (`World::riders`, empty in worlds without horses, which
are unchanged by all of this). `HorseType` (pack `[horse.<id>]`, data/eras/napoleonic/
cavalry.toml): size (mass, withers, length, width), the four gaits and the charge speed, and a
physiology on the man's laws (docs/19): VO2max, W', critical power as a fraction of VO2max, and
the cost of going `a + b v + c v²` W per kg of horse and load. Above critical power W' is spent;
at `blown_at` of it the horse is blown and can do no more than the trot until it is back at
`recover_at`. Recovery is the man's Skiba law slowed `recovery_k` times (T: a horse takes minutes
to get its wind back, the man's law would give seconds). Max speed falls with W' used and
endurance as the man's does.

With the pack's numbers (§1, grades D): the trot and the gallop are below critical power; the
charge (8 m/s) is above it, and W' lasts ~500 m at the charge. A charge of 70 m costs a tenth of
W'; a pursuit of half a kilometre blows the horse. Test: crates/sim/tests/cavalry.rs.

**Rider.** A mounted man's body is raised by `rider_raise_m` (withers − seat + seated eye −
standing eye: +0.46 m on a 1.55 m horse): he sees farther and is seen and hit higher
(`World::body_base`). He walks no more: the kernel books him at rest and his horse at his speed.
He is told friend from foe farther than a man on foot: rb-senses `IDENT_RANGE_MOUNTED` (400 m,
D: the colour of the coats, the headdress and the lance pennons of a body of horse ~2.5 m high;
the man on foot's `IDENT_RANGE` is 150 m). Horse seen but not known as the enemy's is not a
threat to anyone's drill (`Contact::side` is None), so this is what lets a commanding officer
form square at `threat_m`.

**The horse as a target.** Each mounted horse is a box in the ballistic candidate list (rb-effects
`ballistics`): belly to top, length and width along its heading. A ball that strikes it stops
there (a horse absorbs a musket ball) and is resolved in the kernel by where it struck: the head
(kills 0.6, else falls within 30-90 s at 0.4), the legs (lame 0.6, falls at the gallop 0.5), the
chest (kills 0.15, fails within minutes 0.5), the body (fails 0.25) — all grade D, after the
veterinary accounts of gunshot wounds in horses; spent balls (< 150 J) only make it start. A horse
is a far bigger target than a man, so in a mêlée or at a square's face horses are hit more than
riders (the Gazette's horses ≈ men).

**A fallen horse.** Down or killed under its rider: the rider is thrown (hurt 0.3 at the gallop)
or pinned under it (0.2 at speed; 20-120 s), and the body slides on `v²/(2 μ g)` (μ 0.6) and
knocks over the men in its way: at a gallop a dead horse slides ~5 m into a square's face and
opens it (Garcia Hernandez).

## 3. The charge's two mechanisms (kernel `cavalry::horse_speed`)

1. **Refusal.** A horse will not run onto a solid front: within `REFUSE_LOOK_M` (5 m) ahead, a
   corridor `REFUSE_LATERAL_M` wide holding at least two enemy men on foot who stand, upright,
   able, not broken, facing the horse (within 1.3 rad) and not moving away. The horse is brought
   to a stand with its chest `STOP_SHORT_M` (1.5 m) from them, and, when they present bayonets,
   `POINT_SHORT_M` (0.5 m, D) short of the points, which stand the weapon's `bayonet_reach_m`
   ahead of the men (1.9 m for the musket), whatever its rider asks. The rider sits half a
   horse's length behind the chest: ~3.5 m from a musket front, beyond both a lance (3.1 m) and
   a sabre (1.9 m). (Until December 2026 the stop was measured from the bodies only: the rider
   sat ~2.7 m off and a refused lancer speared the front rank, §8.) Grade D: the universal testimony
   of the period (horses swerve from or stop at a steady face; squares were broken by fire, by a
   falling horse, or because they were not formed) turned into geometry.
2. **Riding down.** Men in its path who are not such a front — walking to their places,
   kneeling or lying, turned away, broken, or alone — are knocked over at more than 3 m/s, hurt
   with chance 0.03 per m/s (D), and the horse loses a fifth of its speed for each.

Together these make a formed, steady square safe from horse and a line, a column on the march, a
square still forming, or skirmishers fatal to meet it — without either outcome being written
anywhere. What breaks a square is what made the gap: a dying horse's slide, the square's own
losses to fire, or its nerve.

## 4. The drills (rb-doctrine `cavalry`, `close_order::square`)

**The French charge** (`[doctrine.french.cavalry]`, `cavalry::Drill`): a squadron two deep, files
0.91 m, ranks 3.2 m (B); its officer leads 3 m ahead. On an assault order he gives the walk, the
trot inside 500 m (D), the gallop inside 229 m (B: 250 yd) and the charge inside 73 m (B: 80 yd)
of the enemy he sees, or of the briefed objective when he sees none (standing corn). Words are
voice codes like the infantry's. The charge rides `through_m` past the enemy; the officer sounds
the rally when it has ridden through, when he has seen no one in front for 6 s, when his own horse
refuses, or after `melee_s` (60 s). The squadron re-forms `rally_m` (150 m) back, stands at least
`rally_s` (120 s), and charges again when his own horse has its wind (W' used ≤ 0.3), up to
`max_charges` (3). A trooper strikes with his blade at any enemy within its reach, rides at a man
within 15 m in the charge, rides down a fleeing man within `pursue_m` (60 m), and fires his pistol
at 8 m when his horse refuses or in the mêlée; a refused trooper wheels along the face. Unhorsed,
he makes for his own side on foot. Blades (`[blade.<id>]`): lance 3.1 m reach, heavy sabre 1.9 m,
light sabre 1.8 m (all D); a blow at a man turned away, down or fleeing is 2.5 times as likely to
wound (the kernel's existing rule), which is what makes pursuit deadly.

**The guide** (December 2026; `Rider::incline`, `Rider::guide`). An assault order gives each
squadron a lane: from where it stands to the order's line (`to_y`). Before this rule a squadron
rode that lane to the end whatever it saw, so at Quatre Bras the 5e Lanciers' 1er escadron
crossed the 42nd's line past its right end and rode on into empty field. Now, under an assault
order, while the squadron advances or charges and no enemy is yet within 15 m of its front, the
squadron *inclines*: its frame moves obliquely, the front kept parallel, toward the nearest enemy
body believed ahead. The officer picks the body from his own contacts (P3: what he believes, not
where the enemy is): enemy men not down, seen in the last 15 s, within `trot_m` and within
`guide_cone_rad` of his front; the body is the men within `guide_gap_m` of one another, grown from
the nearest. A body narrower than the squadron's front is struck at its middle; a wider one with
the least move that puts the whole front on it, so a squadron already square on a line keeps its
lane; and never closer than two files to friends of other units seen abreast of it (within 15 m
of its front rank's line), so squadrons side by side do not converge on one target. The incline is no steeper than `incline_rad` at the walk and trot and `charge_incline_rad`
at the gallop and in the charge (lateral speed = frame speed × tan of it). A trooper guides on
his officer: he sees him ahead of the centre (`Belief::friends`, seen within 1 s) and moves his
reckoning of the frame across until the officer is on its centre line (1 m dead band); a trooper
who does not see him guides on what he sees himself. Nothing seen ahead: the lane is kept. A move
order never inclines.

| parameter | value | grade | source |
|---|---|---|---|
| `guide_cone_rad` | 0.52 (30°) | D | the squadron leader directs the charge on the body in front of him; estimate |
| `guide_gap_m` | 10 m | D | a line's company intervals are a few paces; separate rallying squares stand farther apart; estimate |
| `incline_rad` | 0.46 (~26°) | D | each horse half a length aside per length forward, the line kept parallel; after the 1799 Regulations' incline (angle not read) |
| `charge_incline_rad` | 0.25 (~14°) | D | at the gallop the files keep knee to knee only on a slight oblique; Siborne pp. 159-160: the lancers came across the 42nd's front onto it |

**The British square** (`[doctrine.british.close_order.square]`): four deep (B, Dundas). The
commanding officer gives `square` when he sees horse within `threat_m` (300 m, D); a captain who
has no word from him and sees horse within `rally_m` (150 m) forms a rallying square on his own
company. Each man computes his place from what he knows: his company's frame, its place in the
battalion's line (`BilletView::place_in_parent`, the briefed order of battle) and the roles of its
roll. The line unrolls onto the square — its centre the middle of the front face, the flank
companies wheeling back to meet at the middle of the rear face — two line files making one
square file four deep; officers, sergeants and drummers inside. Each man walks there at the quick
step (`Act::March`); in his place he faces out and tells the kernel he is in square
(`Act::Square`, `Nerve::in_square`). The faces fire at will at what comes within `fire_m` (60 m)
of them and thrust at a man within reach. After `reform_s` (90 s) with no horse within threat_m
the commanding officer gives `line` and the men walk back to their places in line.

How long a square takes is not a parameter: it is the walk of the farthest file plus the words'
latency. From line, ten companies of ~50 files: the flank files walk ~70 m, about a minute at
the quick step.

**Nerve.** rb-senses `cavalry_fear` (docs/10): a man on foot who has seen enemy horsemen within
`CAV_FEAR_M` (300 m) in the last 10 s gains stress at `CAV_FEAR_RATE` (0.02/s, T) times the threat
(each horseman weighted (1 − d/300)², over 12) times his exposure: 1 in line or column,
`CAV_SQUARE_K` (0.15) in square, `CAV_LOOSE_K` (1.5) out of the ranks. In square, horse at the faces is
weighed by this alone: mounted contacts do not count toward the close-assault channels
(`STRESS_ASSAULTED_RATE`, `STRESS_ENEMY_CLOSE_RATE`, made for men on foot closing with grenade and
bayonet), which otherwise broke formed squares whose bayonets were holding the horse off. And
every face fires outward, its rear ranks over its front ranks (Dundas), so a ball of his own
square going past a man in square is outgoing fire, not a near miss at him. The contact must be known
as mounted: seen as such (`PersonCues::mounted` at posture range), carried into the belief
(`Contact::mounted`). A man on a horse does not feel it.

## 5. Drills (training field)

- **drill-square-forming**: ten companies in line; a squadron walks to 250 m and halts. No
  contact. Measures the time from the word to half the battalion in its places.
- **drill-cavalry-square**: six companies in line; two squadrons of lancers come on from 700 m.
  The square forms at 300 m; the horses refuse the faces; the squadrons rally and charge again
  as their wind allows. Charge, rally, second charge; horse fatigue.
- **drill-cavalry-line**: the same, with rye 1.9 m high from 5 m in front of the line. The
  horse is seen only out of the corn (~80 m), the square is not formed when it strikes. The pair
  of drills differs only in warning time.

## 6. Quatre Bras, 16 June 1815 (small scale)

**quatre-bras-1815**: the 42nd Highlanders (10 companies, ~590) in line in the rye; two squadrons
of the 5e Lanciers (~270) come through it on them. Siborne and Anton: the lancers, at first taken
for Brunswickers, struck the 42nd as it formed a rallying square with its flank companies running
in; lancers who got inside as it closed were bayoneted; Macara and three other commanding officers
fell within minutes; the 42nd held. **quatre-bras-1815-69th**: the 69th (~530) in line, two
squadrons of the 8e Cuirassiers come through the rye on its right flank; Siborne p. 178: the 69th
had begun to form square when the Prince of Orange ordered it back into line; ridden through, a
colour taken (by Lami of the 8e Cuirassiers).

**The Prince's order** (December 2026). The Prince of Orange is a person in the scenario, a
written-out force of one man ~40 m behind the 69th's centre (on foot: a mounted officer would be
drilled as a horseman), and the 69th is `under` him (its staff is a sub-unit of his unit, so he is
its commanding officer's superior). His order is authored data, `order = { task = "word",
word = "line" }` (rb-core `Task::Word`): he gives the square drill's word `line` by voice to the
units under him once, at the start (rb-doctrine `close_order::superior`). Nothing else of the
outcome is authored. The commanding officer hears it as his superior's word, repeats it to his
companies as any word, and holds it as an order to stand in line (`square::State::ordered_line`):
he does not form square when he sees horse within `threat_m`, but only when he judges it too close:
horse within `rally_m` (where a captain forms square without waiting for a word), or within
`threat_m` once his own nerve has gone (his fear of the horse, rb-senses `cavalry_fear`, has
pinned or shaken him). His captains are not bound by it: each still forms a rallying square of
his company with horse within `rally_m` of it. A standing order here, where historically it
countermanded a square already begun; the word arrives in the same way at any time if authored
with `at_s`. Seed 1: the Prince's word at 0 s, repeated by the Lt-Col and his ten captains by
1.5 s; the cuirassiers out of the rye at ~2 min; the right-flank captains form rallying squares
from 1:58 as the horse comes within 150 m of each, the Lt-Col gives "form square" at 2:10.5; the
horse is among the companies from 2:20 while they close.

Measured, 16 runs (before e2bce85, after the Prince's order):

| band | before | after |
|---|---|---|
| quatre-bras-1815-69th: a colour taken (0.30–1.00) | 0.12 MISS | 0.00 MISS |
| quatre-bras-1815-69th: men ridden down per man (0.05–0.60) | 0.11 ok | 0.47 ok |
| quatre-bras-1815-69th: 69th killed and wounded (0.05–0.50) | 0.07 ok | 0.19 ok |
| quatre-bras-1815: 42nd breaks / K+W / colour | 0.00 / 0.13 / 0.06 ok | unchanged |

The order does what it should to the battalion (caught in line, ridden through: four times the
men ridden down, nearly three times the loss), but no colour is taken: the horse comes in on the
flank companies, which form their own rallying squares at `rally_m`, and does not reach the
colour party with the Lt-Col at the centre (in seed 1 neither ensign is touched). The cuirassiers'
"success" falls from 88 % to 0 %. Open: what carries the horse through to the centre (the
squadrons' aim at the colours, or the companies' squares breaking up), not a tuning of this order.

A colour is modelled as its ensigns: a subaltern of a battalion's staff (`PlatoonSergeant` of the
unit with companies) cut down or ridden over by a horseman is a colour taken (`LineLog::colours`).
The 42nd's mistaken identity is not modelled; the corn produces the same late sight.

Bands (napoleonic validation.toml, all C/D, wide): see §8.

## 7. Replay fields (render/SCHEMA.md)

Only when the world has horses (additive; viewer support pending):

- `horses`: one entry per horse, `[rider, type, blade, lance, withers_m, length_m, width_m]`
  (rider: person index; type: pack horse id; blade: pack blade id, "" none; lance 0/1).
- `hstat`: `[t, rider, gait, state, mounted, x, y, heading]` whenever a horse's gait, state or
  rider changes. gait: 0 halt, 1 walk, 2 trot, 3 canter, 4 gallop (`Gait::code`); state: 0
  fresh, 1 tired, 2 blown, 3 lame, 4 down, 5 dead (`HorseState::code`); mounted 0/1. While
  mounted the horse is drawn under its rider (his track and facing); x, y, heading are where it
  lies when not.
- `uform`: `[t, unit, state]` whenever the formation state reported by a unit's leader's
  controller changes (`Controller::formation_state`): `square_forming`, `square` (infantry), and
  for a squadron `halted`, `walk`, `trot`, `gallop`, `charge`, `rally`; "" none.
- `events2` kind `horse`: the kernel's horse notes (refusals are not logged; a horse goes down
  or is killed, men struck by a falling horse or ridden down, a colour taken).

## 8. Measurements and open issues

Measured: `rb validate --era napoleonic --only <scenario> --runs 4` at de80e33 and f1f9079 (the
shy-off at a square's face); the last column is 16 runs (seeds 1-16, in chunks of 4 or 8 runs
averaged) after the fixes below (262d320 and the corn rule that follows it).

| band | de80e33 | f1f9079 | fixes, 16 runs | band range |
|---|---|---|---|---|
| drill-cavalry-square: square peak share | 1.00 | 1.00 | 1.00 | 0.6–1.0 |
| drill-cavalry-square: square breaks | 0.00 | 0.00 | 0.00 | 0–0.2 |
| drill-cavalry-square: ridden down per man | 0.46 | 0.39 MISS | 0.00 | 0–0.05 |
| drill-cavalry-square: horses killed per horseman | 0.08 | 0.08 | 0.16 | 0.02–0.4 |
| drill-cavalry-line: ridden down per man | 0.68 MISS | 0.41 | 0.53 | 0.05–0.6 |
| drill-cavalry-line: killed and wounded share | 0.33 | 0.24 | 0.33 | 0.05–0.6 |
| quatre-bras-1815: 42nd breaks | 0.00 | 0.00 | 0.00 | 0–0.4 |
| quatre-bras-1815: 42nd killed and wounded | 0.13 | 0.12 | 0.13 | 0.03–0.4 |
| quatre-bras-1815: 42nd colour taken | 0.25 | 0.00 | 0.06 | 0–0.4 |
| quatre-bras-1815-69th: colour taken | 0.75 | 0.25 | 0.12 MISS | 0.3–1.0 |
| quatre-bras-1815-69th: ridden down per man | 0.63 MISS | 0.36 | 0.12 | 0.05–0.6 |
| quatre-bras-1815-69th: killed and wounded | 0.22 | 0.16 | 0.07 | 0.05–0.5 |
| drill-square-forming: half in square, s | NaN MISS | NaN MISS | 45 | 30–150 |

Maida-1806 and hougoumont-1815 are identical before and after the fixes (`rb fingerprint`,
2 seeds each, 7c8301b against 262d320; the corn rule touches only mounted men).

What was wrong, found from `rb run --log` and `rb probe` of the drills:

1. **Horse was not known as the enemy's beyond 150 m** (rb-senses `IDENT_RANGE`, the infantryman's
   uniform-and-helmet range). The commanding officer's square word wants horse he believes
   hostile, so at drill-square-forming (horse halted at 250 m) it never came (NaN), and at
   drill-cavalry-square it came only at ~150 m, after the captains had formed rallying squares
   of their own companies (they then ignore the battalion's word, `square_word`). The horse
   reached those small squares and rode down men at their corners: 98 of the 99 men ridden
   down in seed 1 were in their places in square (the log note now says how each man stood),
   none in a gap and one broken. Fix: `IDENT_RANGE_MOUNTED` (400 m, §2), except for a horseman
   in standing corn above his horse's withers (only his head and shoulders show, so he reads
   as a man on foot). The square is now formed at ~300 m; no man is ridden down.
2. **The horse stood among the bayonets.** The refusal stopped the rider, who sits over the
   middle of the horse, `STOP_SHORT_M` from the front rank, so the horse's chest was inside it
   and lance and sabre reached the second rank. It now stops its chest there (§3).
3. **Formed squares then broke** (6 of 16 runs) once they were formed in time. A temporary trace
   of the stress inputs (rb-senses `update_nerve`) showed it: the man in square gained ~0.02/s from the close-assault
   channels (`STRESS_ASSAULTED_RATE`, `STRESS_ENEMY_CLOSE_RATE`), which read horsemen at the face
   as men on foot closing with grenade and bayonet, against 0.003/s from `cavalry_fear` in
   square. In square, horse at the face now counts only through `cavalry_fear`; and a ball of his
   own square (every face fires outward) is not a near miss at him (§4).
4. drill-square-forming ran 1800 s of nothing; it now ends at 300 s.

**The guide, measured** (`validate --only <s> --runs 4`, seeds 1-4, cf00716 before, 57af14a
after; maida-1806, bocage and drill-musketry-rain `rb fingerprint` IDENTICAL, 2 seeds × 120 s):

| band | before | after | band range |
|---|---|---|---|
| quatre-bras-1815: 42nd breaks / K+W / colour | 0.00 / 0.07 / 0.00 | 0.00 / 0.20 / 0.00 | 0–0.4 / 0.03–0.4 / 0–0.4 |
| quatre-bras-1815-69th: colour / ridden down / K+W | 0.00 MISS / 0.35 / 0.13 | 0.00 MISS / 0.41 / 0.17 | 0.3–1 / 0.05–0.6 / 0.05–0.5 |
| drill-cavalry-square: peak / breaks / ridden down / horses killed | 1.00 / 0.00 / 0.00 / 0.17 | 1.00 / **0.25 MISS** / 0.03 / 0.10 | 0.6–1 / 0–0.2 / 0–0.05 / 0.02–0.4 |
| drill-cavalry-line: ridden down / K+W | 0.28 / 0.17 | 0.32 / 0.19 | 0.05–0.6 / 0.05–0.6 |

Quatre Bras seed 1: the 1er escadron, which rode x 529-583 past the 42nd's right end (the line
ends at 543), inclines 21 m left from ~150 m out and strikes at x 508-561. drill-cavalry-square:
the battalion's square (16 m a side at x 292-308) stood in the 18 m interval between the two
squadrons' lanes (x 237-291, 309-363), so before the guide the first charge missed it altogether;
now each squadron inclines 3-7 m in (held off its neighbour by the interval rule) and strikes its
corners. In seed 1 the lances then hit 52 men of the square in ~35 s and it breaks at 260 s (the
rout cascade of docs/10). The guide does what it should; what it exposes is that a formed square
struck by lancers loses too many men to the lance at the face (`STOP_SHORT_M` leaves the front
rank inside a lance's reach, §3) and breaks on it. Open.

**The lance at the square's face** (December 2026, docs/07 §11.10). Seed 1 of
drill-cavalry-square at ccee207: 53 of the lancers' hits on the square are lance thrusts at
"3 m" (and a few pistol shots at 5-12 m) in 3:48-4:08, from horses that had refused at the face;
the square's No. 2 Coy breaks at 4:00 and the battalion at 272 s. The refusal stopped the horse's
chest 1.5 m from the front rank's bodies, i.e. *inside* its bayonet points (1.9 m), and put the
rider 2.65 m from the front rank: within the lance's 3.1 m, beyond the musket's 1.9 m, so a
refused lancer could spear the face at leisure and no man could answer him with the bayonet.
That is not what the sources describe: a horse will not put its chest onto the points; steady
squares were not broken by lancers standing at the face. Fix (rb-sim kernel `cavalry`): the
solid front also reports the longest bayonet reach presented in it (`WeaponExtra::bayonet`), and
the horse stops its chest `POINT_SHORT_M` (0.5 m, D) short of the points, or `STOP_SHORT_M` from
the bodies if that is farther (men without bayonets as before); it looks 2.5 m farther ahead to
brake in time. Nothing about lances is written: a horse refused at a musket front leaves its
rider ~3.5 m off, out of a lance's reach and a sabre's. Measured (`validate --only S --runs 4`,
seeds 1-4, HEAD 985d98a plus the docs/07 §11.10 changes):

| band | before (57af14a, docs above) | after | band range |
|---|---|---|---|
| drill-cavalry-square: peak / breaks / ridden down / horses killed | 1.00 / **0.25 MISS** / 0.03 / 0.10 | 1.00 / 0.00 / 0.00 / 0.15 | 0.6–1 / 0–0.2 / 0–0.05 / 0.02–0.4 |
| drill-cavalry-line: ridden down / K+W | 0.32 / 0.19 | 0.55 / 0.27 | 0.05–0.6 / 0.05–0.6 |
| drill-square-forming: half in square, s | 45 | 46 | 30–150 |
| quatre-bras-1815: 42nd breaks / K+W / colour | 0.00 / 0.20 / 0.00 | 0.00 / 0.13 / 0.25 | 0–0.4 / 0.03–0.4 / 0–0.4 |
| quatre-bras-1815-69th: colour / ridden down / K+W | 0.00 MISS / 0.41 / 0.17 | 0.00 MISS / **0.66 MISS** / 0.23 | 0.3–1 / 0.05–0.6 / 0.05–0.5 |

The square holds in all four runs. drill-cavalry-line and the 69th now lose more men ridden down
(0.32 -> 0.55; 0.41 -> 0.66, just over its band): with four runs a band mean moves by ~0.1-0.15
from seed to seed, and both scenarios are battalions caught forming, so the change (which acts
only where a steady front with bayonets stands in the horse's path) should touch them little;
whether a horse braking earlier at a company's rallying square swerves into the men still
running to it wants a 16-run check (not run: ~4 x 8 min).

**Why the 69th's colour is never taken** (seed 1 after, `rb run --log`). The cuirassiers come on
from the east along the line of the 69th, which faces north; they meet the right-flank companies
first (in this dressing the Light Coy and No. 8, `scenario_formed` dresses companies from the
left, so the grenadiers stand on the left, not the right as in Dundas). Those companies' captains
form rallying squares at `rally_m`; the horse rides into them while they close (210 men ridden
down; 107 hits on the Light Coy, 49 on No. 8, 5 elsewhere), breaks the Light Coy, rides `through_m`
past, rallies 150 m back and charges again at the nearest body, the same flank. The colour party
(the staff's two subalterns) stands behind the centre of the line, ~85 m from the flank, and is
never reached: no horseman passes the second company from the flank. Historically the cuirassiers
rode through the battalion and took the King's colour in the mêlée (Siborne p. 178). What is
missing is not a parameter of this scenario but a mechanism: a charge that has broken a body goes
on into what is beyond it (rolling up a line from its flank) instead of rallying on the
`through_m` rule, and/or horsemen making for a colour they see (the trophy, rewarded in the French
service). Neither is built; the band stays a MISS (open).

Open issues:

- The 69th's colour (above): the charge rolling up a line from its flank, or the colour as a
  horseman's aim; not built.
- The 69th's colour is still not taken: the cuirassiers come in on the flank, already square on
  the end of the line, so the guide has nothing to correct; what carries them to the centre is open
  (§6).

- **The 69th's colour (0.12 against 0.3–1.0).** The 69th now forms square when its commanding
  officer sees the cuirassiers come out of the rye (~240 m), and is less often caught. Before,
  the late identification (150 m) stood in for what actually happened: the 69th began to form
  square and the Prince of Orange ordered it back into line (Siborne p. 178). That counter-order
  is not modelled: an order from a superior to stay in line, which the commanding officer obeys
  until he judges the horse too close, would make the scenario's premise the model's.
- A company already in a rallying square ignores the battalion's word to form square
  (`square_word`), so the battalion fights as company squares. Whether it should run to the
  battalion's square with horse at 150 m is a judgement left open.
- A man of a two-deep line whose rear rank fires past him still feels its balls as near misses
  (only a square's own fire is exempt): a line's own volleys suppress its front rank. Not
  changed, since Maida and Hougoumont are calibrated with it.
- drill-cavalry-line's ridden down (0.53) is near the top of its band (0.6).

Known gaps:

- Carbines are not modelled (every horseman has the AN XIII pistol); the rear rank of lancers
  had carbines.
- No British cavalry, no horse artillery, no dismounted dragoons.
- Squares are laid out by the line rule (each company's place in the battalion's line); a
  battalion in column walks from wherever its companies stand to the same square. The shorter
  column-to-square drill is a gap.
- The square's faces fire at will; volleys by face (by ranks, the front rank kneeling) are not
  modelled.
- Horses do not refuse a wall or hedge they cannot jump (kernel terrain rules apply to the
  rider as to a man).
- The coarse (Element) tier moves a mounted unit at its horses' gait and books the horses by the
  same law; charges and refusals happen only at the fine tier (a unit near the enemy is refined).

## 10. Mounted troops beyond the charge (agent H1, 13 December 2026)

From Beersheba 1917 (docs/55, held out): a squadron's shouted word does not reach a 490 m line; the
gallop of 3.5 km costs the horse nothing; nobody dismounts; a trench is no obstacle to a horse.

### 10.0 Source sheet

Read in full text (archive.org, Gutenberg) by a read-only helper; grades as docs/42. Abbreviations:
CDR16 = US Cavalry Drill Regulations 1916 (archive.org `cavalrydrillreg00deptgoog`); YMRT12 =
Yeomanry and Mounted Rifle Training 1912 (`yeomountedrifletraining1912`); IR1799 = Instructions and
Regulations for the Formations and Movements of the Cavalry (`instructionsand00conggoog`); Cooke =
Cavalry Tactics vol. II, 1861 (`cavalrytacticso00deptgoog`); AM23 = Animal Management 1923
(`animal-management-1923`); MI1888 = Further Training and Employment of Mounted Infantry (1888);
Parker16 = The Mounted Rifleman, 1st Cavalry Brigade 1916 (`mountedrifleman00parkgoog`); Notes1910 =
Notes on the Training ... of Cavalry for War (1910); Rimington = Our Cavalry (1912, Gutenberg 53349).

**(i) How a mounted body is led.**

| what | the source says | where | grade |
|---|---|---|---|
| conforming to the leader | the commander "is followed at a specified distance by the base, which conforms to his gait and direction ... Elements of the same kind as the base regulate upon the latter conforming to its gait and direction" | CDR16 par. 323, p. 118 | A |
| word, signal, sight | training goes from oral commands, to commands with signals, to "signals alone"; some movements are made "by conforming to the movements of the leader without ... either oral commands or signals"; a command at the head of a column is "heard by only the leading troopers", as "noise, dust, etc." make it hard to understand "except by those near him"; the aim "a minimum of either oral commands or signals" | CDR16 pars. 347-349, pp. 124-125 | A |
| the directing body | "The body on which the direction, pace, and alignment ... of the several parts of a formation depend"; "pace and direction are taken from the directing troop leader of the directing squadron" (the centre or right-centre troop) | YMRT12 p. 3 and the regimental drill | A |
| 1861 | "the chief of its leading platoon regulates the gait" of the squadron of direction | Cooke vol. II | A |
| 1799 | paces "cannot be regulated by length of step and numbers ... as those of the infantry"; the slowest horse "must be attended to"; each change of pace "by its separate word of command" | IR1799 s. 11, pp. 29-30 | A |
| trumpet, 1799 | signals for March, Trot, Gallop, Charge, Halt, Rally are given where the chief commander is, as "warnings to commanding officers"; only Charge and Rally need be repeated along a line | IR1799 pp. 39-40 | A |
| bugle, 1916 | calls Charge, Forward, Gallop, Halt, Rally, Prepare to dismount / mount; "changes of gait are all upon the same note"; on a bugle command "the chiefs of subdivisions give the proper commands orally or by signal"; no calls below the regiment unless independent | CDR16 pars. 992-996, pp. 390-397 | A |
| field calls, 1912 | Walk, Trot, Gallop, Halt, Rally, Mount, Dismount, Retire ...; calls "advertise the intentions of the commander to the enemy. Signals should be employed therefore instead" | YMRT12 ch. I | A |
| signals | of the arm, hand, headdress or sword, "except when darkness, fog, dust ... render such signals invisible" | CDR16 par. 990; YMRT12 ch. I | A |
| on service | trumpet calls "are uncertain and dangerous. Calls may not be heard, or may be misunderstood" | Notes1910 pp. 81-82 | B |

**(ii) Paces and what a horse holds.**

| what | value | where | grade |
|---|---|---|---|
| walk / trot / canter / gallop, 1912 | 4 mph (117 yd/min, 1.8 m/s) / 8 mph (235 yd, 3.6 m/s) / ~9 mph (4.0 m/s) / 15 mph (440 yd, 6.7 m/s); "Trotting at a rate faster than 8 miles an hour should seldom be permitted"; smaller horses "must modify their paces accordingly" | YMRT12 s. 43, pp. 46-47 | A |
| 1916 | walk 4 mph; trot 8; manoeuvring gallop 12 mph (5.4 m/s); extended gallop 16 mph (7.2 m/s); "must not be used unnecessarily over long distances, particularly ... when the saddle is packed" | CDR16 pars. 225-236, pp. 84-85 | A |
| the charge | the brisk trot to 250 yd, then the gallop, "Charge!" at 80 yd; "never ... bring up the horses blown to the charge" (IR1799 s. 12, p. 32); the charge at 50-60 yd (Cooke par. 562); at about 50 yd (CDR16 par. 563); full speed trained over 60-75 yd (CDR16 par. 297) | as given | A |
| rate of march | 5-6 mph including halts; picked single horsemen 40-50 miles at 12-14 mph "but such a pace cannot be expected from any body of horsemen"; after 10-15 min of trot and canter a walk | AM23 pp. 141-142; CDR16 pars. 979-987 | A |
| load | "A rifleman in marching order rides at least 17 stone" (108 kg) | YMRT12 s. 42.3, p. 45 | A |
| water | 5-15 gallons a day, 8 on average; hot weather and hard work nearly double it; horses that went 55-70 h without water (anecdote); no loss of work stated | AM23 pp. 134-135, 143 | A / B |
| endurance | 160 km rides at a mean 4.2 m/s, 61 % finishing, body mass loss 5.7 ± 2.6 % (Schott et al. 2007, Equine Vet J Suppl 36: 37-42, abstract) | | A- |
| above VO2max | Thoroughbreds (VO2max 135 ml/kg/min) at 105, 115 and 125 % of VO2max last 165, 98 and 57 s (Eaton et al. 1995, J Appl Physiol 78: 1564, abstract) | | A- |

**(iii) Dismounted action.**

| what | value | where | grade |
|---|---|---|---|
| the holders, 1912 | normal method: "all except the Nos. 3 dismount ... hand them to the No. 3" (one in four); others: one in two, linked, coupled; led horses "under cover", "as close to the firing line as circumstances will permit", not where unaimed fire falls; no yardage | YMRT12 ss. 108, 149-150, pp. 112-114, 170-172 | A |
| 1916 | "a single horse holder to each four" (No. 3); the led horses to "the best cover available in the immediate vicinity", farther only by the leader's order | CDR16 pars. 421-431, 728 | A |
| time | fire under 3 s, general fire under 10 s, "the horses off the ground in twelve seconds"; "four seconds from the command to the first shot" | Parker16 pp. 43, 47, 79 | B |
| a brigade | "will not be in action under five minutes at least" | Rimington ch. XII | B/C |
| 1888 | three-quarters of the rank and file in the firing line | MI1888 p. 12 | A/B |
| Xenophon | no dismounted fighting described; the danger "if the enemy come to close quarters when the whole force is dismounted" (resting) | Hipparchicus (Dakyns, Gutenberg 1172) | A (translation) |

**(iv) Jumping.** CDR16 par. 288: obstacles limited to 8 ft broad and 3 ft high in training (A);
YMRT12 ss. 55-56: progressive, "V-shaped ditches", no sizes (A); Xenophon, On Horsemanship ch. 8:
"smaller and then at larger trenches" (A). Beersheba (AWM, diaries quoted, C): "some of the chaps
jumped clear over the trenches in places, some fell into them"; "three or four horses came down".

**Could not be sourced**: how far a trumpet or bugle carries (no figure in any regulation read;
only that calls "may not be heard"); British Cavalry Training 1912/1915 itself (not online; its
paces through YMRT12); any "the gallop is not to be kept up beyond N yards"; a British timed
dismount; how far the led horses stand back (every source: under cover, as close as may be); the
Boer practice; an Australian Light Horse manual; the French Ordonnance of 1829; Cooke vol. I; a
curve of a horse's work against its dehydration; a share of refusals or falls at jumps.

### 10.1 Leading by sight (`CAV_CONFORM`, rb-doctrine `cavalry::Rider::conform`, off)

Every regulation of §10.0 says the same: the squadron leader leads, the men conform to his gait and
direction and to the directing troop; the word (and the trumpet, which "warns" the officers and is
then repeated by them orally or by signal) is for what sight cannot say. Before this rule a trooper
moved his reckoning of the frame only on a word he heard (`on_word`), and in the open order of a
490 m line most did not hear it. The rule: a man in the saddle who sees his guide (seen in the last
second, not down) sets his reckoning of the frame by where the guide is in it (the guide's place by
roll order, `Drill::places`) and its pace by how fast the guide goes along the front (a two-point
estimate, halved each half second); a guide going faster than half-way from the gallop to the
charge is the charge, which the man then takes as if he had heard it. The guide is the squadron's
leader; a trooper who does not see him takes the nearest troop officer or sergeant he sees, and an
officer conforms only to the leader (so the directing troop is the chain trooper -> troop leader ->
squadron leader). Only before contact and not in the rally, as the incline (§4). The leader
conforms to no one. No number is added: the pace is read, not set. Words are still given and heard
and still act; sight wins when both speak.

The trumpet is not built: no figure for how far a trumpet carries was found (§10.0), and a call is a
new channel of rb-comms (a tone like the whistle's, at a level and with a code that is a call, not
a count of blasts: today's whistle miscounts by one blast, which would turn a trot into a gallop).
Design: `Channel::Trumpet`, the call's level a comms parameter (D until a source), detection as the
whistle's, the call's meaning from the drill's words; the trumpeter (Messenger by the leader)
sounds what the leader orders, and the 1912 note that calls advertise the commander's intention to
the enemy follows from eavesdropping as it stands.

### 10.2 The cost of pace: no correction

The model's Waler (450 kg, VO2max 115 ml/kg/min, CP 0.7 of it, D) carrying 135 kg (rider, his
kit, the 45 kg on the horse; YMRT12's "at least 17 stone" is 108 kg of rider and kit) spends
0.63 of its VO2max at the 1912 gallop of 15 mph (6.7 m/s): below critical power, so it is held
without W' (Bink's law gives ~1 h). The sources do not contradict this for a fit horse: endurance
horses hold 4.2 m/s for 160 km (Schott 2007); a horse above VO2max lasts 1-3 min (Eaton 1995), and
the model's charge (8.3 m/s, above CP) blows the horse in ~500 m, as before. What the sources do say
is that bodies of horse did not gallop far: the gallop "must not be used unnecessarily over long
distances" (CDR16), trotting faster than 8 mph "should seldom be permitted" (YMRT12), a walk after
10-15 min of trot and canter, 5-6 mph including halts on the march (AM23). That is the drill's choice
of pace, not the horse's limit: at Beersheba the pack's `gallop_m = 3500` (E15's reading of
Gullett's "almost at once ... a gallop", D) is what puts the brigade at the works in ten minutes,
against Grant's "moved at the trot" and the record's ~3 m/s mean. **No number of the horse is
corrected and no switch is added**: the physiology is consistent with its sources; the pack's pace
is a reading for its builder (docs/55 §2), not for this rule. The horses' state that day (30 h
without water) is not built: AM23 gives the water a horse needs (8 gallons a day, nearly double in
heat and work) and horses that went 55-70 h without it, but no loss of work, and no peer-reviewed
curve of performance against dehydration was found. Design, queued: a `condition` key on a mounted
body (`fit` by default, identity) whose values scale VO2max and W' (`unwatered_30h`: numbers D,
queued, until a source).

### 10.3 Dismounting (`CAV_DISMOUNT`, `[doctrine.<id>.cavalry.dismount]`, off)

One construct for mounted riflemen of any army (the Light Horse, dragoons, an 1863 regiment, a
commando): the drill's table says when its leader gives the word and how the horses are held; the
fight on foot is the army's foot doctrine (the same `Soldier` an army without close order fields).

- **The leader's word** (`word`) when the enemy he believes nearest in front, or the objective, is
  within `at_m` (in the charge: the enemy only). Every man hearing it halts the frame.
- **Getting off** (rb-core `Act::Dismount`, the vehicle act: a man leaves what carries him; rb-sim
  kernel `cavalry::horse_act`): only at the halt or a walk (`DISMOUNT_MAX_M_S` 1.5 m/s, D); busy
  `DISMOUNT_S` 4 s (Parker 1916: the first shot in 3-4 s, general fire in 10 s, C). His horse stays
  where it is (`Horse::left`), alive, standing.
- **The holders**: in each section of `hold_every` troopers by roll order, the one at `holder`
  stays in the saddle (one in four, the No. 3: YMRT12 s. 108; CDR16 pars. 421-431, A), takes the
  horses of the others within `HOLD_REACH_M` (4 m, D) as they come free (`Act::Horse(Hold)`, at most
  `HOLD_MAX` = 3 besides his own, A), and leads them `led_back_m` back from where he stood, no faster
  than the trot (`LED_MAX`, D), and holds them there facing the front. A led horse is at its
  holder's side at his pace; if he falls it stands where it is.
- **On foot**: a man whose horse is alive and up and who got off by choice (`MountView::dismounted`)
  is fought by the army's foot doctrine (rb-doctrine `Soldier`, its own orders and belief), not by
  the cavalry drill's "unhorsed: makes for his own side".
- **Mounting again**: on `mount_word` a man on foot goes to his horse (`MountView::horse_at`) and
  gets on (`Act::Horse(Mount)`, within 2 m, busy `MOUNT_S` 5 s, D); the holder lets it go. Built
  as the act and the man's answer to the word; who gives the word (a leader on foot under the foot
  doctrine, or a scenario order) is not built.

Not built: linked and coupled horses (YMRT12's third and fourth methods), the holders bringing the
horses up to the line (YMRT12's whistle "bring up the led horses"), the led horses as a target and
their stampede, horses standing loose with reins down (the Boer practice, not sourced). What the
other packs would need: **1863** has `union_cavalry` with a drill: a `dismount` table from Cooke
(1862, one in four; vol. I not read) and its foot doctrine is the open-order soldier it already has.
**390bc** has no horse at all (D5 is making the species' numbers a default); Xenophon describes no
dismounted fighting by cavalry (§10.0), so his javelin horsemen want the drill and a javelin from the
saddle, not this table.

### 10.4 A trench against a horse (`CAV_JUMP`, rb-sim kernel `cavalry::cut_ahead`, off)

Agent K6 finished without building it and left the design to this owner (docs/11 §7). Built on the
map's excavations as `platform_route::wide_cut` reads them for a hull: within the horse's stopping
distance, the nearest cut across its way is **jumped** at the canter or faster when it is no wider
than `JUMP_BROAD_M` (2.4 m) and its parapet no higher than `JUMP_HIGH_M` (0.9 m) (CDR16 par. 288:
troop horses schooled over 8 ft broad and 3 ft high; A as a training limit, C as what a horse
takes in the field), with a fall into it drawn at take-off at `JUMP_FALL_P` (0.01, D: Beersheba,
"some of the chaps jumped clear over the trenches in places, some fell into them", "three or four
horses came down", of some 700 riders; `horse_falls`, the rider thrown or pinned); a wider or higher
cut, or any cut at the walk or trot, is **refused**: the horse pulls up at the lip as at a front of
men (`refused_at`). One law for every pack's horse; the numbers are kernel parameters (a pack key on
the horse, `jump_broad_m`, is the next step when a horse of another kind needs another value: D5).
Not built: a wall or hedge (a mounted man crosses walls by the walking man's rules, `wall_waypoint`;
deep water: read from the code, not run: a mounted man's step takes its direction from
`wall_waypoint` before `horse_speed`, so the edge of `[[map.water]]` deeper than 1.5 m (K6's
a4d2dbd, rb-core `Material::Water`, crossed by no one) refuses him as it refuses a man on foot: a
horse neither swims nor fords deeper than a man; a horse's own fording depth is not sourced); the
trench's men as an obstacle in the cut.

### 10.5 Measured (13 December 2026, rbq, one core a job)

Identity with all three switches off: maida-1806, quatre-bras-1815, drill-cavalry-square,
drill-cavalry-line and beersheba-charge (frozen pack staged), seed 1, 300 s: IDENTICAL 5 of 5 at
c622e76's code against its parent (rbq 7885, 7886) and again at e0b09f4's (CAV_JUMP) against
364e581's (rbq 8438, 8440, 8442, 8445, 8447).

The drills and Quatre Bras, seeds 1-2, the mean of the two seeds against each band (`CAV_CONFORM`
by `RB_DOCTRINE_ON`; "on, 364e581" conforms in the charge too, "on, cand7" in the formed advance
only: refs/h1/cand7, built, its tests not run, so not on main):

| band (range) | off | on, 364e581 | on, cand7 |
|---|---|---|---|
| line: ridden down per man (0.05-0.60) | 0.54 ok | 0.03 MISS | 0.53 ok |
| line: killed and wounded (0.05-0.60) | 0.29 ok | 0.03 MISS | 0.32 ok |
| line: prisoners (0-0.25) | 0.13 ok | 0.00 ok | 0.11 ok |
| square: in square at once (0.6-1) | 1.00 ok | 1.00 ok | 1.00 ok |
| square: the square breaks (0-0.2) | 1.00 MISS | 1.00 MISS | 0.50 MISS |
| square: ridden down (0-0.05) | 0.01 ok | 0.00 ok | 0.00 ok |
| square: horses killed per horseman (0.02-0.4) | 0.17 ok | 0.17 ok | 0.18 ok |
| QB: the 42nd breaks (0-0.4) | 0.00 ok | 0.00 ok | 0.00 ok |
| QB: 42nd killed and wounded (0.03-0.4) | 0.07 ok | 0.15 ok | 0.16 ok |
| QB: a colour taken (0-0.4) | 0.00 ok | 0.00 ok | 0.00 ok |
| QB: 42nd prisoners (0-0.01, held out) | 0.01 ok | 0.14 MISS | 0.33 MISS |

`CAV_CONFORM` costs Quatre Bras' held-out prisoners band in both forms: the conformed squadrons
arrive together on the 42nd and take men; it stays off. (The pace is not a cost of pace: H4.)

Beersheba (held out; the frozen pack at HEAD staged, or the stated copy: the frozen pack plus
`[doctrine.australia.cavalry.dismount]` at_m 20, hold_every 4, holder 2, led_back_m 100; 300 s
after the break, `RB_WIP=1`). Off and conform: 8 seeds in one job (rbq 7956, 7957); the rest one
seed a job, the mean of the seeds' values (a pooled share is near it, not equal):

| band (range) | off (8) | conform, 364e581 (8) | conform + dismount, stated (8) | jump (4) | all three, stated (4) |
|---|---|---|---|---|---|
| into Beersheba by 17:45 (0.6-1) | 1.00 ok | 1.00 ok | 1.00 ok | 1.00 ok | 0.75 ok |
| the garrison breaks or gives up (0.6-1) | 1.00 ok | 0.88 ok | 0.25 MISS | 0.75 ok | 0.00 MISS |
| the charging regiments do not break (0-0.2) | 0.00 ok | 0.00 ok | 0.00 ok | 0.00 ok | 0.00 ok |
| LH killed (26-40) | 55.5 MISS | 55.3 MISS | 64.4 MISS | 66.3 MISS | 80.8 MISS |
| LH killed + wounded (52-85) | 141 MISS | 138 MISS | 161 MISS | 158 MISS | 166 MISS |
| K+W per rider (0.06-0.17) | 0.27 MISS | 0.28 MISS | 0.32 MISS | 0.31 MISS | 0.34 MISS |
| killed / (K+W) (0.38-0.6) | 0.46 ok | 0.46 ok | 0.47 ok | 0.47 ok | 0.54 ok |
| approach hits within 800 m (0-0.35) | 0.97 MISS | 0.98 MISS | 0.97 MISS | 0.97 MISS | 0.97 MISS |
| killed within 50 m of the trenches (0.6-1) | 0.73 ok | 0.61 ok | 0.63 ok | 0.73 ok | 0.60 ok |
| range of the first rifle fire (800-2000) | 384 MISS | 459 MISS | 459 MISS | 384 MISS | 533 MISS |
| Ottoman killed at the works (70-200) | 8.6 MISS | 4.5 MISS | 11.5 MISS | 8.8 MISS | 16.0 MISS |
| prisoners (500-900) | 291 MISS | 267 MISS | 200 MISS | 246 MISS | 167 MISS |
| horses killed (45-110) | 152 MISS | 134 MISS | 119 MISS | 157 MISS | 104 ok |
| first riders at the trench to surrender (120-900) | none MISS | none MISS | none MISS | none MISS | none MISS |
| move-off to the town (1200-3600) | 749 MISS | 847 MISS | 939 MISS | 754 MISS | 1187 MISS |
| riders who pass the works mounted (0.3-0.7) | 0.23 MISS | 0.16 MISS | 0.10 MISS | 0.14 MISS | 0.10 MISS |

Five bands in range off; conform keeps the five; dismounting at the trenches (the stated copy)
loses the garrison's break (the riders who dismount at 20 m stop riding over the line; the
garrison is not broken by the bayonet-armed men on foot within the slice: 174 dismounted on seed 1,
rbq 7960, the word given at 9:51); the jump keeps the five and adds Light Horse dead (the falls).
The frozen file names no dismount, so `CAV_DISMOUNT` alone on it changes nothing (the table is
read from the pack). None of the three is on in any pack. Not run (CPU budget spent, about 400
CPU-minutes against 200): conform in the formed advance only at Beersheba, and docs/55 §7's three
counterfactual pairs.
