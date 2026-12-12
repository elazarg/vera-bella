# 49. Slow and arcing missiles (agent J1, 2026-12-11, stream J; WIP)

**What this is.** Agincourt (docs/46, E10) showed that the model could not fly an arrow: every
round under 90 m/s was spent at the bow; the archers behind the front rank were refused "friend in
line of fire" by a straight-line check; the aim was a firearm's battle sight; the archers wore the
men-at-arms' plate. This note gives slow, arcing missiles the treatment rifle bullets have, from
published measurements, stated by a projectile's mass, speed, frontal area and drag and by the
weapon's way of aiming, never by a weapon's name. Code: rb-effects `missile` (new), `ballistics`
(the aim), `body` (arrival against what a man wears); rb-sim kernel (the line-of-fire check) and
kernel `protection` (who wears what); rb-core `Drag::Form`, `Aim`, `Cover::rigid`; rb-data the
weapon keys `drag = "form"`, `drag_cd`, `aim`. Tests: `crates/effects/src/missile_tests.rs`.
Sources: docs/42 §11 (the sheet; keys WIL, MAG, JHD, KAR, PG as there).

## 1. Spent: by what the projectile can still do, not by a speed

**Rule.** A projectile is spent when its kinetic energy over its frontal area falls below the
energy density that perforates human skin, `SKIN_ENERGY_DENSITY` = 0.1 J/mm^2 (Sellier &
Kneubuehl; Kneubuehl et al., *Wound Ballistics*, the skin threshold as an energy density; grade B
as recalled from the literature, the page not re-read here: to verify). The speed it gives:
v = sqrt(2 x 0.1 J/mm^2 x A / m).

| Projectile | m | frontal diameter | spent at (this rule) | before |
|---|---|---|---|---|
| rifle bullet (M1 ball) | 9.7 g | 8 mm | 32 m/s | 90 m/s |
| musket ball | 31 g | 17.5 mm | 39 m/s | 90 m/s |
| war arrow (1415 pack) | 80 g | 12 mm | 17 m/s | 90 m/s (spent at the bow) |

An arrow lands faster than 40 m/s at every range it can reach, so by this rule it is never spent
in the air: it ends in a body, a wall or the ground. The rule is the switch `[params]
SPENT_BY_ENERGY` (rb-effects `missile`; 0 = the old 90 m/s floor for every small arm, bit for
bit). A vehicle's or anti-tank weapon's round keeps its own rule (a third of its muzzle velocity,
at most 90 m/s). **On in 1415; off elsewhere** (docs/27 §1.4), queued: §7 says what moves in the
firearm and musket packs with it on.

Why not reproduce the 90 m/s: the old floor was a rifle bullet's "~40 J" (params `SPENT_SPEED`,
grade D, no source). By energy density a 10 g bullet at 90 m/s still carries 0.8 J/mm^2, eight
times what breaks skin. The two can only agree if the floor is an incapacitation criterion, not a
wounding one; the wound tables (rb-effects `body::severity`) already scale the wound down with the
energy (`BULLET_E_REF`), so the floor's only job is to say when nothing at all can happen.

## 2. Drag of a slow missile

**Rule.** `drag = "form"`: a constant drag coefficient `drag_cd` on the frontal area of
`calibre_mm`, a = rho Cd (pi d^2 / 8 m) |v| v. Below Mach 0.3 the coefficient of a shape does not
change with speed; the G1 standard (built for bullets near Mach 1) and the sphere table are not the
right laws for an arrow.

**The arrow.** Cd 1.1 (MAG p. 74: fitted by him to a greatest range of 250 m at 43 deg, 96 g at
53 m/s) on a 12 mm arrow (Mary Rose shafts 12-13 mm, JHD) gives, against MAG's Table 1
(`missile_tests::arrow_flight_matches_the_sheet`):

| range | energy, MAG | energy, law | descent, MAG | law | flight, MAG | law |
|---|---|---|---|---|---|---|
| 25 m | 130 J | 130 | 2.6 deg | 2.6 | 0.5 s | 0.48 |
| 50 m | (126-128 by his law) | 125 | | 5.3 | | 0.97 |
| 100 m | 118 J | 116 | 11 deg | 11.3 | 2.0 s | 2.0 |
| 200 m | 106 J | 103 | 27 deg | 27.9 | 4.5 s | 4.53 |
| greatest range | 250 m at 43 deg | 245 m at 44 deg | | | | |

Within the sheet's spread everywhere (energy within 3 %). The sheet's measured disagreement stays
open: Karger's light hunting arrows lose 0.10-0.18 m/s per metre near the bow, MAG's heavy war
arrow 0.04 (this law: 0.04); the war arrow is heavier for its area, which explains part of it, not
all (docs/42 §11 caveats). The 1415 pack's own arrow (80 g at 50 m/s, 100 J, E10's middle of the
sheet's ranges) reaches **216 m**: the doctrine's opening range of 220 m (Payne-Gallwey's 230-250
yd) is just beyond it, so an archer who judges 220 m looses at the angle of greatest range and
falls 4 m short. That is the data's consequence, not changed here: a heavier bow (MAG's 150 lbf,
135 J) carries 245 m.

**Not entered as data:** the crossbow bolt (PG: an 85 g bolt to 421 m from a 1,200 lbf prod; the
military bow 338-347 m at 45 deg; 192-200 J), the javelin, the sling bullet and the Zulu throwing
spear. The law takes them by mass, area and Cd; the sheets give no drag coefficient for any of them,
and no pack carries one (the classical pack's hoplites have the dory and the aspis only; its
`stop_missile_j` notes arrows and javelins stuck in shields, but no thrown weapon is in its
catalogue; the 1879 pack has no thrown spear). A bolt's Cd could be fitted to PG's ranges as MAG
fitted the arrow's (C) when a pack needs one.

## 3. Aiming by elevation

**Rule.** A weapon key `aim = "elevation"` (rb-core `Aim::Elevation`; default `"sight"`, every
firearm as before). The man estimates the range as every man does (rb-effects `RANGE_EST_BASE`,
`RANGE_EST_SKILL`, lognormal, wider when he is under fire or shaken: the same D-grade numbers,
nothing new) and gives the missile the launch angle that carries it to his estimate, from the arc
table (rb-effects `missile::ArcTable`: one free-air flight per 0.1 deg of launch angle up to the
angle of greatest range, inverted on the low branch). He has no battle sight to hold. The error of
his estimate puts the missile short or over **along the line of fire**: on a high arc that is the
whole of the error, against the hold and the weapon's dispersion across it. Beyond the greatest
range he looses at its angle and falls short. The time of flight he leads a mover by and the
crosswind lag are the arc's.

No practice records of hits at the butts were reached (docs/42 §11 "not reached"): the range
error of an archer is grade D, the same as a rifleman's, and says so.

**Massed shooting at an area** is what this gives without more: each archer looses at the man in
front of his own file (the close-order drill's mark, rb-doctrine `close_order::mark`), the arrow
comes down somewhere along the line within the range error, and strikes whichever body its falling
path meets first (rb-effects `fly`: bodies as cylinders; a path coming down at 27 deg passes
through the height of a man over 3.5 m of ground). The density of bodies under the falling pattern
decides the hit, as it should; no hit chance is stated.

## 4. Arrival against a protected body

**Rule** (rb-effects `body::through_cover_at`, docs/42 §11.1 "Rule for the model"): a missile from
a weapon aimed by elevation comes down on the upright faces of the trunk and limbs at the arc's
angle of descent at the range it struck. A **rigid** item (`rigid = true`: plate, a helm, a
shield's face) meets it with the share cos(obliquity) of its energy (with the draw of how square it
lands, E x U(0.5, 1.5), as before), and turns it aside with the chance `glance_p`: 0 below 35 deg
from the normal, 1 beyond 50 deg, linear between (`GLANCE_ONSET_DEG`, `GLANCE_FULL_DEG`: the
sheet's "ricochet cut-off near 35-50 deg"; MAG: every head ricochets at 52.6 deg; Stretton's
brigandine perforated to 40 deg: C). Mail and padding are not rigid: the angle is not weighed. The
helm's curve gives every angle whatever the arrival, which the U(0.5, 1.5) already stands for, so
the head takes no descent. The region struck is where the falling path enters the body's cylinder:
a path coming down over a man's top enters at the head. A flat-shooting weapon's descent (under
2 deg within its ranges) is not weighed: the rule is the old one draw for draw (tested).

What gets through wounds with the energy left, through the bullet table scaled by energy (the
existing rule; see §8 for what that understates).

**The sheet against the rule** (`missile_tests::arrows_against_plate_mail_and_bare`, MAG's arrow,
one layer on the trunk): 2 mm mild steel (175 J) is perforated only at short range on near-normal
hits, never at 200 m; 1 mm (55 J) is perforated at every range, less at the steep end; mail over
padding (120 J) is a contest at short range. The sheet's key result: "Plate of 1.5-2 mm in good
steel stopped war arrows except at short range on near-normal hits. The kill came from hits on
unarmoured or thinner parts."

**E10's hand calculation** (docs/46 §5, end: legs 84-96 %, trunk 1-4 %) checked with this pack's
arrow (80 g, 50 m/s) and harness (share of hits on a region that get through; 20,000 draws each;
`~/.cache` script, the rule as built):

| range | energy | descent | head | neck | thorax | abdomen | pelvis | arms | legs | legs, no angle (E10's rule) |
|---|---|---|---|---|---|---|---|---|---|---|
| 25 m | 95 J | 2.9 deg | 0.10 | 0.32 | 0.03 | 0.03 | 0.31 | 0.14 | 0.94 | 0.94 |
| 50 m | 91 J | 6.0 deg | 0.10 | 0.26 | 0.03 | 0.03 | 0.27 | 0.12 | 0.91 | 0.92 |
| 100 m | 83 J | 13 deg | 0.10 | 0.16 | 0.02 | 0.01 | 0.15 | 0.09 | 0.86 | 0.87 |
| 150 m | 77 J | 22 deg | 0.10 | 0.10 | 0.01 | 0.01 | 0.10 | 0.08 | 0.78 | 0.82 |
| 200 m | 73 J | 36 deg | 0.10 | 0.10 | 0.01 | 0.01 | 0.10 | 0.06 | 0.63 | 0.79 |
| 216 m | 73 J | 48 deg | 0.10 | 0.10 | 0.01 | 0.01 | 0.10 | 0.02 | 0.24 | 0.80 |

E10's figures are right for the rule he had; the angle takes the legs from 0.8 to 0.6 at 200 m
and to a quarter at the greatest range. **Is 1 mm right for the legs of 1415?** The sheet says
only "the limbs would have been protected with thinner armour" than the 1.5-3 mm breast (WIL p. 172,
B) and "two times thinner" in places (MAG p. 79): 1 mm is the thin end of what it allows, not a
measurement of a 1415 leg harness. At 1.5 mm (110 J) the legs would let through about a third of
hits at 100 m instead of 0.86. Waurin p. 210's "long coats of steel reaching to the knees or lower"
puts mail over the thighs too, which the pack's `mail_padding` (neck, trunk, pelvis, arms) leaves
off; mail alone is perforated at 37 J (JHD) and takes little from a 75-95 J arrow. Both are left as
E10 stated them (no source for a thickness was reached); the sensitivity is stated here.

## 5. Protection and load per body

Before: `[protection.<item>]` was worn by every man of the pack (rb-sim kernel `protection`), and
`[load] equipment_kg` was every man's load, so the 1415 archers wore plate and carried 30 kg.

Now (rb-sim kernel `protection`): an item may name the armies that wear it, `armies = [ids of the
pack's [army.<id>]]` (absent: every man, as before); an item's `mass_kg` goes onto its wearer's
carried load (absent: nothing, its mass in `[load] equipment_kg` as before); `rigid = true` for
§4. **Identity**: an item that names no army and no mass is worn by every man and adds nothing, the
old code path itself (the equip function keeps the old loop when no item says either); the
classical pack (the only other pack with `[protection]`) states neither: unchanged. The 1415 pack:
the four items worn by `england` and `france` (the men-at-arms), not by `english_archers` ("in their
doublets ... some barefooted", Waurin p. 211, A); the harness 25 kg by piece (D) and `[load]` 5 kg,
so the men-at-arms carry E10's 30 kg and the archers 5 kg plus the bow and arrows.

## 6. Drills (expected values written before the first run)

### 6.1 One archer at a butt, 50, 100, 200 m (`missile_tests::archer_at_the_butts`)

No expected hit rate: no practice record was reached (the sheet's "not reached": Strickland &
Hardy's appendix, the 1542 statute's marks at 220 yd). Expected only in shape: hits fall with
range; the arrows' spread along the line of fire (range error through the arc) larger than across
it. Both hold (the test asserts them; rbq 5443).

### 6.2 A company at a standing formed body, 100, 140 and 200 m (`drill-missile-volley-100`, `-140`, `-200`)

32 archers (4 m of front, eight deep) at will at 416 men-at-arms standing (24 m of front, sixteen
deep), five minutes, dry ground. Written before the run:
- arrows loosed per archer per minute: 5-6 (reload 10 s and a second's aim; MAG 5-6 a minute, B);
- every rank shoots (the arc clears the heads in front: §3 and the kernel's check);
- share striking a man: at 100 m 0.15-0.35, at 200 m 0.05-0.15 (range error sd ~0.29 of the
  range in a fight against a body 16 m deep; a man's height over the ground the path falls through,
  3.5-8 m deep);
- regions at 200 m: more head than at 100 m (the path enters over the top), the legs less;
- wounds among men struck: 0.10-0.25 (the table of §4 weighted by region).

### 6.3 An arrow against bare, padded, mailed and plated men, by range

The table of §4 and `missile_tests` (one layer); bare: every hit wounds.

### 6.4 Results (seed 1, 300 s, binary a432bcb's code; rbq 5495, 5530, 5529, 5539, 5493)

| drill | archers' ranks | arrows loosed | archers who loosed | a man struck | regions struck | wounds | French down | "friend in line of fire" refused |
|---|---|---|---|---|---|---|---|---|
| 100 m | 0.9 m (the pack, classical's hoplite interval) | 208 | 8 (the front rank of each company) | 27 (0.13) | head 12, arms 9, legs 5, abdomen 1 | 5 | 0 | 7,119 |
| 100 m | 2 m (scratch) | 208 | 8 | 29 (0.14) | head 17, legs 9, arms 3 | 8 | 3 | 7,117 |
| 140 m | 0.9 m | 208 | 7 | 19 (0.09) | head 8, legs 4, arms 3, neck 3, abdomen 1 | 5 | 2 | 7,125 |
| 140 m | 2 m (scratch) | 310 | 20 | 37 (0.12) | head 24, arms 5, legs 5, neck 2, abdomen 1 | 14 | 2 | 991 |
| 200 m | 2 m (scratch) | 0 | 0 | - | - | - | - | 0 |

Against what was written before the run:
- **Rate**: 26 arrows in 300 s by each archer who loosed, 5.2 a minute: in the 5-6 expected (MAG).
- **Every rank shoots: not met in the pack as it stands.** The arc rule works (at 140 m with 2 m
  between ranks 20 of 32 loosed and the refusals fell from 7,125 to 991), but with the hoplite rank
  interval of 0.9 m the pack inherits from classical, the bow of a man in the second rank is 0.2 m
  behind the head of the man in front, and no arc short of the vertical clears it with the kernel's
  margin (0.15 m over his top). At 100 m even 2 m is not enough (the arc rises 0.26 m over the
  1.3 m to the man in front). This is a fact of the drill, not of the rule: archers who shot over
  others stood with room to draw, in staggered files ("herse"). The interval of archers' ranks is a
  doctrine number the pack does not state: **request** (§9).
- **Share striking a man**: 0.13-0.14 at 100 m (expected 0.15-0.35: just under), 0.09-0.12 at 140 m
  (between the two expectations). The range error of the man (RANGE_EST, D, a rifleman's) is most
  of it.
- **Regions**: the head is the region struck most (44-65 %): a missile coming down into a column
  0.9 m deep per rank meets the first man whose top it reaches, at the top: helm and face
  ("umbracula cassidum", Gesta p. 53). Expected "more head at 200 m than at 100": not testable at
  200 m (no arrow: next point).
- **Wounds among men struck**: 0.19-0.38 (expected 0.10-0.25; above at 2 m ranks: more legs and
  unarmoured faces).
- **200 m: not one arrow.** A man tells friend from foe only within `IDENT_RANGE` (150 m, rb-senses,
  D: "uniform/helmet shape readable at ~150 m"), and the close-order drill marks only a contact
  whose side he knows: the French at 200 m are not yet "the enemy". The same limit made E10's
  archers open at 149 m (docs/46 §4.2) and E9's British at 149 m instead of 549 (docs/45 §4). A
  formed body of the enemy coming from the enemy's side is known for what it is long before its
  uniforms can be read (the senses' own `IDENT_RANGE_MOUNTED` 400 m for a body of horse says the
  same for cavalry): **request** to the senses' owner (§9).

## 7. What moves in the firearm and musket packs

**Identity, the switch off (as committed).** `rb fingerprint --vs` the base binary (ca868e6 = the
same tree without these changes), state mode, 300 s: hedgerow, raid-1916, valley-of-tears seeds 1-3
**IDENTICAL 9 of 9** (rbq 5496); maida-1806, quatre-bras-1815, little-round-top-1863 seed 1
**IDENTICAL 3 of 3** (rbq 5497). Nothing a firearm does reads the new code but through the
unchanged branch (`Drag::G1`/`Sphere` integration bit for bit; `Aim::Sight`; descent 0 against
armour; protection with no `armies` or `mass_kg` the old loop).

**The switch on everywhere** (a scratch binary with `SPENT_BY_ENERGY` compiled to 1): the same
fingerprints: hedgerow, raid-1916, valley-of-tears **IDENTICAL 9 of 9** (rbq 5499); maida-1806 and
quatre-bras-1815 identical, **little-round-top-1863 seed 1 differs** (rbq 5500). The timelines
(rbq 5578 off, 5579 on, 300 s) part at 2:24.5 with a hit at 79 m that was not there before: at 79 m
a rifle-musket ball flies at well over 200 m/s, so the ball had come through the trees or rocks of
the hill (cover by Young's law is on in 1863, docs/40) with under 90 m/s left; it used to end there
as spent, and now goes on while it can still break skin (32 m/s for the 1863 ball). Hits in 300 s:
86 -> 94; men down 22 -> 19 (chaos after the first difference). In the 1944, 1916 and 1973
scenarios fingerprinted no round reaches the floor (jacketed bullets leave cover fast or not at
all), so no panel run was needed (the brief's rule). Recommended: on in 1863 and napoleonic after
LRT's bands at 4 seeds (about 40 CPU-minutes, not run here); on everywhere after that.

## 7a. Agincourt, as E10 left it, before and after (nothing changed in its scenario or bands)

Binary a432bcb (HEAD with these rules, T2's metrics and N1's culmination work); `validate --pack`
at the run limit of 2,400 s. **Before**: the 1415 pack as at 9902db6 (E10's data: the bow by G1 and
a battle sight, the harness on every man) with today's validation.toml (rbq 5576, 4 seeds).
**After**: the pack as committed here (rbq 5575, 8 seeds). E10's own 8 seeds at 1df0920 (docs/46
§4.1) for reference: 3 of 9 met, by nothing happening.

| band (held out) | range | E10, 1df0920 | before (4) | after (8) |
|---|---|---|---|---|
| French fail to break the centre | 0.9-1 | 1.00 ok | 0.00 MISS | 0.00 MISS |
| English centre holds | 0.9-1 | 0.00 | 0.00 | 0.00 |
| French first division collapses | 0.8-1 | 0.00 | 0.00 | 0.00 |
| time from contact to the collapse (new) | 1,800-10,800 s | - | NaN | NaN |
| English recoil at the first clash (new) | 1.5-4.5 m | - | 0.00 | 0.00 |
| range of the first arrows | 180-280 m | NaN | NaN | NaN |
| arrows per man of the English side | 24-100 | 2.85 | 0.94 | 1.51 |
| French killed+wounded share | 0.35-0.85 | 0.01 | 0.03 | 0.06 |
| English killed+wounded share | 0.01-0.15 | 0.01 ok | 0.08 ok | 0.11 ok |
| French / English losses | 4-100 | 27 ok | 0.06 | 0.16 |
| French prisoners share | 0.03-0.3 | 0.02 | 0.01 | 0.03 (edge: MISS as printed) |
| met | | 3 of 9 | 1 of 11 | 1 of 11 |

What changed between E10's runs and "before" is not this note's: the column no longer recoils on
the mud (N1's culmination as pack data), so it marches in and breaks the English centre in every
run at ~320 s, by depth and fear, as in E10's own dry-ground counterfactual (docs/46 §4.3). Against
that, the arrows:

**Seed 1, to 900 s, logged** (rbq 5621 before, 5622 after): both open at 116.5 s at 148.7 m (the
identification range, §6.4); the English centre breaks at 323 s and 325 s.

| | before | after |
|---|---|---|
| arrows loosed | 131 | 211 |
| arrows that struck a man | 0 (spent at the bow) | 63 |
| French incapacitated / wounded alive (all causes) | 5 / 9 | 17 / 32 |
| "friend in line of fire" refused | 11,100 | 10,325 |

The 63 arrow hits by range and region: beyond 100 m 8 (head 3, arms 3, legs 2: what a plunging
arrow meets of a column), 50-100 m 14 (legs 6, head 2, neck 2, thorax 2, arm 1, pelvis 1), under
50 m 41 (arms 23, thorax 8, abdomen 4, legs 4, head 1, pelvis 1: flat shots at the men coming on,
where breast and vambrace face the arrow square). So the arrows now do what docs/42 §11 says they did: little through plate at
range, wounds to limbs, face and neck as the French close; they triple the French losses before
the clash, and do not stop the column. Still failing, and not this note's: the column is not
stopped by anything (no press, no fallen men as ground, no mud as effort: docs/46 §5.2, 5.6-5.8,
N1/N2); the archers open at 149 m (identification, §9.2); only the front rank of each company
shoots (rank interval, §9.1), so 1.5 arrows per man (3 per bow) against 24-100; the wound of an
arrow is the bullet table's at 100 J (§8).

## 8. What remains

- An arrow's wound: the bullet table scaled by energy (`BULLET_E_REF` 3,000 J) shrinks a 100 J
  arrow's wound, where Karger finds 17-60 cm of penetration and every rib perforated at 45 m/s
  (KAR, B): an edged missile cuts; its wound wants its own entry (mechanism by head type).
- Head types (bodkin, broadhead, needle bodkin: MAG's needle bodkin folds on plate) are not
  stated; one stop energy per item for all.
- Fear of missiles without wounds (docs/46 §5.10): an arrow passing near is a near miss (rb-effects
  `fly`); whether armoured men are suppressed by what they are proof against is untested.
- The bolt, the javelin, the sling: the law is ready, the data is not (§2).
- The doctrine's opening range (220 m) against this bow's reach (216 m): a data question for the
  pack (a heavier bow, or the opening range), not changed here.
- The archers' rank interval and the identification range (§6.4, §9) decide how many arrows fly
  in Agincourt; neither is this note's to set.

## 9. Requests (keys for others; nothing here was changed in their files)

1. **Doctrine (the 1415 pack's doctrine, or whoever states archers' drill):** the interval between
   ranks of archers, `[doctrine.english_archers.close_order] rank_m = { value = ?, unit = "m",
   grade, source }` (today classical's hoplite 0.9 m by inheritance). With 0.9 m only the front rank
   of a company can loose (the bow of the man behind is 0.2 m from the head in front); at 2 m, all
   ranks at 140 m and beyond. A source on the order of archers (staggered files, the "herse") is
   wanted before a number; none was reached here.
2. **Senses (O1):** a formed body coming from the enemy's side is told for the enemy beyond
   `IDENT_RANGE` (150 m, D): banners, the side it comes from, its mass (rb-senses already has
   `IDENT_RANGE_MOUNTED` 400 m for a body of horse). It decides the opening range of every
   close-order missile drill (Agincourt's 220 m, Rorke's Drift's 549 m volley: both open at 149 m).
3. **The opening range against the bow:** `fire_at_will_m` 220 m (Q6) is 4 m beyond the greatest
   range of the pack's arrow (216 m, Q8): a data question for the 1415 pack (a heavier bow, as MAG's
   135 J carrying 245 m, or the opening range), to settle with its sources.

## 10. Sources wanted (for B5 and the Lechaeum builder, docs/43 §8)

No javelin, sling or bolt entry was made here: none of their numbers stands on a source reached
(§2). The law takes any of them by four numbers; each is wanted with page and grade:

1. **Hand-thrown javelin of the 4th c. BC (peltast's akontion)**: mass (head and shaft), length,
   shaft diameter; launch speed with and without the throwing loop (ankyle); effective and greatest
   range. Leads named by B4, not reached: Bertosa 2014 (experiments with the amentum/ankyle);
   Pritchett, *The Greek State at War* V. Wanted besides: sports biomechanics of the modern javelin
   (release speeds of 25-30 m/s for 800 g are the common figure for elite throwers: to be sourced,
   not used); any experimental archaeology with replicas (Roman pilum trials, e.g. the Junkelmann
   reconstructions, for the heavy end).
2. **Drag of a javelin**: a Cd on the frontal area of the shaft, or a measured range at a known
   launch speed and angle to fit one as MAG fitted the arrow's (grade C). A javelin flies point
   first only if thrown well; a tumbling shaft has far more drag (the loop's spin is said to
   steady it: to source).
3. **What a javelin does against a shield and a man**: energy to pierce a hoplite's aspis (bronze
   facing over wood, ~1 mm over 10-15 mm of wood: to source); the classical pack's 300 J
   (`stop_missile_j`, D) is an estimate. Lechaeum's light troops struck the hoplites' unshielded
   right sides (Xenophon, Hellenica 4.5.13-17, as B4 cites).
4. **Sling bullet** (lead glandes, 20-60 g; stones): launch speed (published trials: to source),
   Cd of an almond-shaped bullet.
5. **Crossbow bolt**: Payne-Gallwey's ranges (docs/42 §11) at a known launch speed would give a Cd
   (C); a measured speed of a 15th-c. military crossbow with its bolt mass is the gap.
6. **The archer's range error and hits at the butts**: practice records (the 1542 statute's marks,
   Strickland & Hardy's appendix, Soar's trials) to replace the rifleman's RANGE_EST (D) for a man
   aiming by elevation (§3).
7. **The interval between ranks of archers who shoot over one another** (§9.1).
8. **The skin threshold's page**: Sellier & Kneubuehl / Kneubuehl et al. on 0.1 J/mm^2 (§1: grade B
   as recalled).
