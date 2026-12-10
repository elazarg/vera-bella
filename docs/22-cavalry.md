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
   to a stand `STOP_SHORT_M` from them, whatever its rider asks. Grade D: the universal testimony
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
`CAV_SQUARE_K` (0.15) in square, `CAV_LOOSE_K` (1.5) out of the ranks. The contact must be known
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
fell within minutes; the 42nd held. **quatre-bras-1815-69th**: the 69th (~530) in line (the Prince
of Orange's order, the scenario's), two squadrons of the 8e Cuirassiers come through the rye on
its right flank; Siborne p. 178: ridden through, a colour taken (by Lami of the 8e Cuirassiers).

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

Measured: `rb validate --era napoleonic --only <the five cavalry scenarios> --runs 4`. The first
column is commit de80e33. The second adds the shy-off at a square's face (a horse will not go
onto a steady man of a square whose bayonet points at it, even alone).

| band | de80e33 | + shy-off | band range |
|---|---|---|---|
| drill-cavalry-square: square peak share | 1.00 | 1.00 | 0.6–1.0 |
| drill-cavalry-square: square breaks | 0.00 | 0.00 | 0–0.2 |
| drill-cavalry-square: ridden down per man | 0.46 | 0.39 | 0–0.05 MISS |
| drill-cavalry-square: horses killed per horseman | 0.08 | 0.08 | 0.02–0.4 |
| drill-cavalry-line: ridden down per man | 0.68 MISS | 0.41 | 0.05–0.6 |
| drill-cavalry-line: killed and wounded share | 0.33 | 0.24 | 0.05–0.6 |
| quatre-bras-1815: 42nd breaks | 0.00 | 0.00 | 0–0.4 |
| quatre-bras-1815: 42nd killed and wounded | 0.13 | 0.12 | 0.03–0.4 |
| quatre-bras-1815: 42nd colour taken | 0.25 | 0.00* | 0–0.4 |
| quatre-bras-1815-69th: colour taken | 0.75 | 0.25* | 0.3–1.0 |
| quatre-bras-1815-69th: ridden down per man | 0.63 MISS | 0.36 | 0.05–0.6 |
| quatre-bras-1815-69th: killed and wounded | 0.22 | 0.16 | 0.05–0.5 |
| drill-square-forming: half in square, s | NaN MISS | NaN MISS | 30–150 |

\* That run also had a charge that rode on to the briefed objective. It lowered the 69th's colour
count, so it was reverted. These numbers come from 4 runs, so a colour count is 0, 1, 2, 3 or 4
runs in 4.

Maida-1806 and hougoumont-1815 were identical before and after de80e33 (4 runs).

Open issues:

- The square still loses men "ridden down" (0.39 per man, band 0.05). Most likely causes:
  - men knocked over in the intervals between companies before the faces close;
  - riders pursuing men who leave the faces (Broken).
  This needs a look at a replay.
- drill-square-forming never registers half the battalion in square (NaN). The squadron now
  starts 320 m off (threat_m 300), but no square word is logged. The halted squadron is
  probably not taken as a threat (the drill's trigger wants horse that is advancing or seen
  within threat_m). Not yet found.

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
