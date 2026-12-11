# 46. Agincourt 1415: the centre at the banners (agent E10, 2026-12-11, stream E)

**Verdict (wip).** The model does not fight this battle: 3 of 9 held-out bands met, and those three
are met for the wrong reason, because nothing happens. Two defects of general rules decide it, and
neither is about the contact rules being tested. First, no arrow ever flies: every round under
90 m/s is "spent" at the muzzle. Second, the French column recoils at about 150 m without a blow
struck: in mud its men cannot keep up with a frame that marches at the dry-ground pace, and the
culmination rule reads every lagging man as "hanging back". On dry ground (a counterfactual) the
column marches in and the English centre breaks in 4.5 minutes, 93-98 of 140 giving themselves
up. That is the wrong side breaking, and the contact rules say nothing about why it was the
French who broke.

A new pack `1415` standing on `classical`, built from data only, and one scenario,
`agincourt-centre`: the French first division on foot against the English centre at the King's
banners, with the archers beside it behind their stakes. A held-out test: the contact rules
(body space, reach, the fear of an enemy close, protection by region: docs/29 §9) were built on
hoplites and Napoleonic infantry, the projectile and armour laws on rifle bullets and shells.
Nothing here is tuned to this battle. The pack is **not registered** in the Rust lists (they are
being replaced by generated lists today): run it with `--pack data/eras/1415`.

Dossier: docs/43 §2 (B3). Source sheet: docs/42 §11 (bows against armour). Bands: docs/panel/
claims-next.toml, copied unchanged into data/eras/1415/validation.toml, all `role = "held_out"`.

## 1. The pack (what it states; everything else is classical's)

| What | Value | Grade | Source |
|---|---|---|---|
| war bow: arrow mass | 80 g | B | 50-100 g war arrows (docs/42 §11.1) |
| launch speed | 50 m/s (100 J) | B | 43-62 m/s; 70-135 J for war bows (WIL, MAG) |
| drag | G1 bc 0.20 lb/in² | C | derived from MAG's 21 % energy loss to 250 m |
| rate | reload 10 s (5-6 a minute) | B | MAG p. 70; Strickland & Hardy as cited |
| arrows carried | 48 (one nocked, 47 spare) | C | two sheaves of 24 (as cited) |
| dispersion | 10 mrad | D | no grouping trial reached |
| archer's hand weapon | reach 1.2 m, 100 J | D | Gesta p. 53, RSD p. 562 (what, not how hard) |
| men-at-arms' weapon (both sides) | lance cut down: reach 2.5 m, 100 J | D | Waurin p. 210 (shortened), Gesta p. 53 (lances first) |
| breast and back | 0.9 of the trunk, 175 J | B (energy) / D (coverage) | 2 mm mild steel 175 J (WIL p. 172) |
| helm (bascinet, visor) | 0.9 of the head, 175 J | B / D | as breast; Gesta p. 53 "umbracula cassidum" |
| limb plate | 0.8 of the limbs, 55 J | B / D | 1 mm 55 J (WIL); limbs thinner (WIL, MAG) |
| mail and padding | 0.9 of neck, trunk, pelvis, arms; 120 J | C | Williams as cited by Bane |
| load | 30 kg | C | Askew 2011 press release: 30-50 kg |
| men-at-arms' depth | 4 ranks | D | [WP] uncited |
| archers' depth | 8 (two companies of 4) | D | 400-700 on 50 m (dossier, derived) |
| archers' firing ranks | all 4 of a company | B | the arc (MAG impact angles) |
| archers open fire | at will from 220 m | C | PG 230-250 yd; MAG 250 m |
| French depth | 16 (two companies of the classical 8) | D | 1,700-2,700 on 100-150 m (dossier, derived) |

The French doctrine states nothing (no French drill of 1415 that differs in a number the format
reads). Lines stated against inherited: §6.

## 2. The slice and the ground

**The cut.** The dossier's slice is ~150 m: the centre's men-at-arms (300-500 on ~100 m, four deep)
and the inner halves of the archers' wedges beside it (400-700 on 2 x 25 m), against the third of
the French vanguard that made for the banners (1,700-2,700). At that size one run would hold
2,400-3,900 men for up to three hours of fighting: several times the Hougoumont slice (791 men,
~13 CPU-minutes). The scenario takes 26 m of it, the same men per metre: 68 men-at-arms (16 m, four
deep), 32 archers each side (4 m, eight deep), 416 French (24 m, sixteen deep); with officers and
staff 556 men. Ratios kept: archers to men-at-arms 0.94 (dossier 0.8-2.3), French to English 3.0
(dossier 2.0-4.3).

**What the neighbours did, and the edges.** On the field the slice had neighbours on both sides:
the rest of the centre and the other two banner points on the English side, the rest of the
French column on the other. They kept every man of the slice from spreading sideways: that is
the crowding the woods made (0.8-1.05 km between them for 5,000-8,000 men on foot). Two walls
nobody climbs run along the slice's sides for the whole field. They keep the press; they lose
the flank shooting of the archers outside the slice into the column's sides ("per latera", Gesta
p. 53), and they add a wall's friction nobody had (body space slides men along a wall).

**Ground.** Flat, open, freshly ploughed and sown, waterlogged: `[weather] ground = "mud"`, the
format's one muddy state (foot speed x 0.65, `MUD_FOOT_F`, D), for "above the ankles in mud"
(RSD p. 558). The format has no depth of mud, no extra effort per step on it (the gait cost's
terrain factor is one constant, `TERRAIN_ETA` 1.2), no falls and no rising again.

**Stakes.** A wire belt without a kind, 2 m deep before each archer strip, threaded at 0.3 m/s (D):
it slows men, not sight or fire. Chosen over a wall with gaps (a wall stops arrows and lets
nobody through but at a gap) and over nothing (the stakes kept the French off the archers and
onto the banners).

**Sun.** 3 November 1415 (Gregorian), 10:15 UT at 50.4565 N, 2.141 E: low in the south-south-east,
in the faces of the French coming south (docs/43 §2.3).

**Start.** The French front 250 m from the English line (the English had halted "within bowshot",
about 300 yd as cited: D), at a walk, sixteen deep. The English stand. Nothing scripts the recoil,
the heaps or the outcome. End: either side below 40 % able, or 3,600 s.

## 3. The claims table

| Claim | Source | Status | Sets |
|---|---|---|---|
| English men-at-arms four deep at the banners | [WP] uncited | inferred (D) | `england` line_ranks 4 |
| archers in wedges beside the battles | Gesta p. 50 "cuneos" (Waurin: on the wings) | attested, disputed | the two archer bodies |
| archers behind stakes | Gesta p. 42 | attested | the wire belts |
| French dismounted, lances shortened | Waurin p. 210 | attested | the weapon |
| French very deep and pressed | Waurin p. 211; RSD p. 563 | attested | 16 deep |
| mud above the ankles | RSD p. 558 | attested | `ground = "mud"` |
| low sun in the French faces | computed (docs/43 §2.3) | inferred | `sun` |
| arrows 100 J; plate 175 J at 2 mm | WIL, MAG | B | weapon, protection |
| 5-6 arrows a minute, 48 carried | MAG; as cited | B / C | reload 10 s, spare 47 |
| the French start at 250 m | as cited (C) | authored (D) | `at` |

## 4. The claim record (docs/18 §7): frozen before the first run

**Bands** (data/eras/1415/validation.toml, held out): attacker_fails 0.9-1; defender_holds 0.9-1;
attacker_breaks 0.8-1; first_volley_m 180-280 (but the doctrine sets 220 m: not a test);
defender_rounds_per_man 24-100 (per archer: the metric divides by all 140 English, so the value
per bow is x 2); attacker_kw_share 0.35-0.85; defender_kw_share 0.005-0.15;
attacker_defender_losses 4-100; attacker_prisoner_share 0.03-0.3. Four more need metrics
nobody has written (time from contact to the break 1,800-10,800 s; the recoil 1.5-4.5 m; the heaps
1.5-2.5 m; the deepest striking rank 2-3): kept as comments.

**What I expect the model to do** (written from reading the code, before any run):
1. **No arrow does anything.** rb-effects `ballistics::fly` ends a round whose speed is under
   `SPENT_SPEED` (90 m/s, a rifle bullet's figure) at its first step: an arrow at 50 m/s is spent
   at the bow. No hit, no near miss, no suppression; the arrows are counted as shot. So the French
   arrive whole.
2. The archers shoot about 6 a minute from 220 m for the ~6 minutes of the approach (250 m at
   0.65 m/s in mud): ~35 arrows each, then they fight with hand weapons, in plate (the protection
   and the load are pack-wide: §5).
3. At the line: a front of men-at-arms in plate on both sides, the same weapon and armour, a thrust
   of 100 J against 175 J of plate: wounds come through the 10 % gaps, the mail (120 J) and the
   limbs (55 J). The French are four times deeper; the rear ranks close up behind the front
   (body space) and cannot push it (no force between bodies). I expect the fight at the line to
   last minutes, not the half hour to three hours of the sources, and either side may break; with
   arrows inert and the same men on both sides, nothing in the model makes the French the ones who
   lose. So attacker_fails and defender_holds are at risk; attacker_kw_share 0.35-0.85 and the loss
   ratio 4-100 likely missed.
4. No heaps: a fallen man is no obstacle (docs/29 §9.2: men pass a casualty by stepping over him).
5. No prisoners worth the name: surrender in the format is a routed man taken within 3 m.

**What would count against the rules being tested** (not against the missing mechanisms): the
French rear ranks walking through their own front (body space failing); the fight at the line
lasting seconds (reach and contact fear wrong for armoured men); a break that starts anywhere but
where the pressure is (the rear and the wings of the side that is losing, per the hoplite
evidence); if arrows did fly in a counterfactual, perforation of the breastplate beyond ~25 m.
What would not count against them: the English breaking because arrows do nothing and the French
are fresh, unwounded and four times deeper. That is the absence of the bow, mud fatigue and the
crush, which are §5's findings.

**First result** (seed 1, `--limit 600`, rbq 5173, binary 1df0920, the pack at a598c94): time limit;
the archers loosed 336 arrows from 116.5 s, the first at 148.7 m (the doctrine says 220 m); the
French reached the line before 600 s; three hits in all, every one a hand blow at 1.0-2.3 m: one
Frenchman wounded and one who gave himself up; no Englishman touched. Refusals: "friend in line
of fire" 26,643 (the archers behind the front rank: the kernel's flat-fire check), "recovering
from a thrust" 141. Cost: 4.75 simulated s per wall s on the remote pool, 199 MB for 559 men:
~12.6 CPU-minutes for the scenario's 3,600 s. After it, and for that reason only, a `[[run_limit]]`
of 2,400 s was added to validation.toml (no band, no scenario number changed).

### 4.1 The bands over 8 seeds (rbq 5228; binary 1df0920, pack 9902db6; 2,400 s a run)

| Band | Range | Model (8 seeds) | |
|---|---|---|---|
| attacker_fails | 0.9-1.0 | 1.00 | ok (nothing breaks: every run ends at the time limit) |
| defender_holds | 0.9-1.0 | 0.00 | MISS (a time limit is not a hold: the French never break) |
| attacker_breaks | 0.8-1.0 | 0.00 | MISS |
| first_volley_m | 180-280 | NaN | MISS (no volley: the archers shoot at will; first arrow at 149 m in the batch summaries) |
| defender_rounds_per_man | 24-100 | 2.85 (5.7 a bow) | MISS (only the front rank shoots: §4.2) |
| attacker_kw_share | 0.35-0.85 | 0.01 | MISS (6.8 French incapacitated a run of 416) |
| defender_kw_share | 0.005-0.15 | 0.01 (0.2 a run of 140) | ok |
| attacker_defender_losses | 4-100 | 27 | ok (6.8 over 0.2: a ratio of near-nothings) |
| attacker_prisoner_share | 0.03-0.3 | 0.02 | MISS |

3 of 9; 37 hits on men in 8 runs, all of them blows at 1-2.3 m (killed / hit 1 of 30). The four
new-metric bands (time to the break, the recoil, the heaps, the striking rank) cannot be read:
there is no break, no clash, no heap.

### 4.2 The trace of seed 1 against the sequence (rbq 5250, `--log`, 700 s; batch 5229, 1,200 s)

- **The arrows.** The archers open at 116.5 s, the French at 149 m (the doctrine says 220 m: the
  first rank waits until it sees a mark it can present at; not traced further). In 1,200 s they
  loose 384 arrows, 5.5 a bow: only the front rank of each company shoots. The other ranks are
  refused 60,256 times "friend in line of fire": the kernel checks the straight line from the eye,
  not the arrow's arc. Not one arrow strikes a man: each is ended at the bow as spent (§5.1). So
  nothing of the dossier's arrow phase happens (no wounds to limbs or faces, no stooping, no
  bunching into three columns): the French reach the line, or would, whole and steady.
- **The recoil without contact.** At 148.5 s and 158.5 s the two French company officers shout the
  recoil (word 31, docs/41 culmination): "half his men will not go on". Nobody had been hit. The
  column's frame marches at the drill's ordinary pace (classical 1.0 m/s); in mud the kernel lets a
  man walk at 0.65 of his pace (`MUD_FOOT_F`); within seconds every man is more than `hang_m` (3 m)
  behind his place, and the officer reads that as his men hanging back. The column falls back
  100 m, rallies, comes on, and falls back again (6.8 incapacitated a run over 2,400 s: the few
  who reach the English). The battalion's staff officer, who does not read his company, walks on
  alone and is cut down at the English front at 5:28-5:35 (three blows: neck, arm, chest), the one
  French surrender of the run.
- **So:** no clash, no recoil of a lance's length, no press, no heaps, no rout, no prisoners from
  the heaps. The state in which the French reach the line, the length of the fight, and where the
  rout starts cannot be read from these runs.

### 4.3 Counterfactual pairs (seeds 1-2, 1,200 s; scratch copies of the pack, deleted)

| Pair | Fact | Outcome (2 seeds) | English incapacitated | French incapacitated |
|---|---|---|---|---|
| as built (rbq 5229) | mud | time limit, 2 of 2 | 0 | 1 |
| dry ground (5230) | `ground = "normal"` (no source: the counterfactual Waurin and RSD deny) | **English broken** at 267-268 s, 2 of 2 | 94-99 of 140 (93-98 gave themselves up, 13 wounded) | 3-7 wounded |
| no archers (5231) | the wings-only reading (docs/43 §2.7) | time limit | 0 | 1 |
| thinner plate (5232) | breast and helm 1.5 mm, 110 J (WIL) | time limit | 0 | 1 |
| frame at the ground's pace (5261) | mud, the French drill's pace x 0.65 (tests §5.2's diagnosis; not a fact, a check) | **English broken** at 400-401 s, 2 of 2 | 77-78 (77 gave themselves up) | 0-1 (4-5 wounded) |

Dry ground, and mud with the frame slowed to the ground's pace, are the runs where the contact rules are exercised: the column, sixteen deep, walks into
four ranks and the English break soon after the first blows by the fear of an enemy
close (weighed against the friends beside: four deep against sixteen) and are taken where they
stand. The French barely lose a man. Against the record: what counts against the rules is there.
The side that breaks is decided by depth and fear, not by blows: 7 French wounded for 99 English
out of action. In the sources the deep side is the one that loses, crushed by its own press (Waurin
p. 211, Gesta p. 55). The model has no force between bodies and no crowd limit, so depth is pure
gain. The archers and the plate thickness change nothing, because no arrow flies and the only
blows struck in mud are the staff officer's three.

## 5. What the data could not say: the general mechanisms missing, ranked

Ranked by how much of this battle hangs on them, then by how many other encounters need them.

1. **A slow missile (any projectile under 90 m/s).** rb-effects `ballistics::fly` ends a round
   whose speed is under `SPENT_SPEED` (90 m/s, "a rifle bullet below this speed is treated as
   spent") at the start of its flight; the arrow (43-62 m/s) never leaves the bow. The constant is
   a per-weapon fact: the speed below which a projectile can no longer wound is an energy, not a
   speed (40 J is the figure behind the 90 m/s for a 10 g ball): `spent_j` per round, or the wound
   table's own energy floor. Lives in rb-effects `ballistics` (`spent_speed` already varies by
   class for rockets). Needed by: every bow and crossbow (Agincourt; Crécy; any 13th-17th c.
   battle), thrown javelins and spears (the classical pack's peltasts; the Zulu throwing spear at
   Rorke's Drift, docs/43 §1), slings, rifle grenades and mortar bombs fired flat, musket balls at
   long range (they fall under 90 m/s past ~300 m and stop dead: the Napoleonic long-range fire).
2. **A formed body's pace on the ground it crosses.** The close-order frame marches at the
   drill's pace (`ordinary_m_s`) whatever the ground; the kernel slows each man by the ground
   (`foot_going` x `MUD_FOOT_F`); the culmination rule (docs/41, N1) counts a man more than
   `hang_m` behind his place as hanging back. On mud every man lags, and the attack recoils at
   ~150 m with no one hit (§4.2). The check (§4.3, the frame at 0.65 m/s) brings the column in.
   The frame should march at the pace its men can keep on the ground under them (the slowest file's
   `foot_going` x weather), and "hanging back" should be measured against that. Lives in rb-doctrine
   `close_order` (the frame) and `culminate`. Needed by: every close-order attack over wet, muddy,
   ploughed, wooded or broken ground (Waterloo's wet rye; Hougoumont's wood and orchard; Little
   Round Top's slope; the 1879 Zulu over the rocks). **Tell N1, whose rule it is.**
3. **Aim by elevation for a high arc.** The sight is a firearm's: within 350 m (`BATTLE_SIGHT_MAX`)
   a man in a fight holds his battle-sight elevation, beyond it the flat-fire superelevation of a
   zero table built by the small-angle rule (drop / range), which is wrong past ~15 deg. An archer
   (or a mortar man, a grenadier with a rifle grenade, a thrower) sets the elevation for the range
   he judges. Wanted: a weapon flag `arc = true` or an elevation solver (the zero table by shooting
   at angles, not by flat drop); and shooting over friends: the kernel refuses "friend in line of
   fire" 26,643 times in 600 s for the archers' rear ranks, a check of the straight line from eye
   to aim where the arrow's path is 10-30 m over their heads. Needed by: bows, mortars and rifle
   grenades (the Long Tan and Goose Green dossiers' 2-inch and 60 mm mortars), grenades over a wall.
4. **Protection and load per body (army, formed body or role), not per pack.** `[protection]` and
   `[load] equipment_kg` are worn by every man of a pack. So the English archers here wear plate
   and carry 30 kg. Needed by: any battle of armoured and unarmoured men (archers and men-at-arms;
   Rorke's Drift has none, but cuirassiers against line infantry in 1815, hoplites against
   peltasts, the Zulu against the British load, the 1944 armoured vests of 1982 and 1991). Lives in
   rb-sim `kernel/protection` and `physique` (the formed body or army names its items and load).
5. **The angle of arrival against armour.** One stop energy per item for every hit: a plunging
   arrow at 27-52 deg (MAG Table 1) and a square hit are the same; no ricochet beyond 35-50 deg.
   `through_cover` would take the cosine of the angle between the path and the plate's normal
   (the region's facing) and a ricochet angle per item. Needed by: every armour (the vehicle armour
   model has slope; personal armour does not), helmets of 1916-1944 if they leave the wound tables.
6. **Fallen men as ground.** A man down takes no space: men "pass a casualty by stepping over him"
   (docs/29 §9.2). So no heap can form; nobody trips; the press cannot crush. Wanted: a body down
   occupies its ellipse as rough ground (slower going, a chance to fall for a man pressed onto it),
   bodies on bodies as a height. Lives in rb-sim `kernel/bodyspace`. Needed by: every dense melee
   (Agincourt; the breach of a fortress; Rorke's Drift's barricade where the Zulu dead lay; a
   crowd crush).
7. **Force between bodies (the press).** Body space stops a man walking into an enemy and makes the
   rear close up; nothing transmits a push, so 16 ranks press no harder than 4 and a front man
   cannot be driven back or crushed by his own rear. The Gesta's recoil of a lance's length and
   the heaps both need it. Lives in `bodyspace` (a pressure carried rank to rank, capped by the
   men's footing). The dry-ground pair (§4.3) shows the cost of its absence: depth is pure gain, so
   the deep side wins, the reverse of every source here. Needed by: hoplite othismos (docs/29 §9.5), the Napoleonic column, any crowd.
8. **Mud as going and as effort.** `[weather] ground = "mud"` is one class for the whole map and a
   speed factor (0.65) only; the gait's cost has one terrain factor (`TERRAIN_ETA` 1.2) for every
   ground, so wading ankle-deep in plough costs a man no more than a road. Wanted: ground state as
   depth (cm) and the Pandolf/Soule terrain coefficient by surface (1.0 road, 1.2 dirt, 1.5 light
   brush, 1.8 swamp, 2.1 loose sand: Soule & Goldman 1972), on a raster (a field can be ploughed
   and the next one grass); falls and rising again in armour. Needed by: the Haukila road (snow,
   docs/43 §3), Passchendaele and the Hürtgen (1916/1944 packs' "mud" today), Goose Green's peat.
9. **Armour's own cost of carrying.** Askew 2011: walking in armour costs more than twice the energy
   of walking unladen, more than the same mass in a pack (the limbs are loaded, the breathing
   restricted). The gait model carries load on the trunk only. A per-item `limb_kg` and a breathing
   factor would say it. Needed by: every armoured man on foot (also cuirassiers dismounted; 1991's
   body armour).
10. **Fear of missiles without wounds.** The French "held down their heads" and split into columns
   "for fear of the missiles" (Gesta p. 53) though their plate stopped most of them. Suppression
   here comes from rounds passing near; with arrows inert nothing was felt. Whether the rule lets
   an armoured man be suppressed by what he is proof against is untested (needs 1 first).
11. **Blunt blows through plate.** A strike is always a blade (`Mechanism::Blade`) with one energy;
    the poleaxe's and the lead maul's concussion through a helm (the reason they were carried) is
    not expressible. A `mechanism = "blunt"` on the strike, and a wound table for blunt trauma
    through a rigid shell. Needed by: maces, rifle butts (1916 trench raids), clubs (the Zulu
    iwisa).
12. **Prisoners for ransom.** Surrender in the format is a routed man within 3 m of an enemy; the
    English took men of rank from the heaps to ransom (Gesta p. 55 "separare vivos a mortuis"). A
    man down and alive taken after the fight is a different act. Needed by: every pre-modern battle,
    and the 1944/1982 battles' surrenders of wounded.
13. **A slice's edges.** The slice's sides had to be walls; a periodic edge (a man leaving east
    enters west) or "neighbours" as a pressure would keep the press without the walls' friction.
    Needed by every slice of a long front (Hougoumont, the Valley of Tears, the Waal).

What the format would do with arrows if they flew (a check by hand of `body::through_cover` with
this pack's items, 20,000 draws a region; not a run): at 100 J (the bow) a hit wounds the head 10 %
(the visor's share), neck 37 %, thorax and abdomen 4 % (residual ~36 J), pelvis 37 %, arms 15 %,
**legs 96 %** (55 J of limb plate, no mail under it); at 78 J (200 m) the same order with the trunk
1 % and the legs 84 %. So the format, given the bow, would put the arrows' work in the legs, which
fits Tod's "hips and thighs" (C) and the Visby "lower half of the body" (C), and overstates it,
because the plunging angle of 27-52 deg does not reduce the hit (item 5).

## 6. Lines stated against lines inherited (the measure of "simpler")

`rb check-pack`: the pack states 15 entries with 62 numbers of its own (plus the 4 protection
items, 20 numbers) and takes 41 entries with 541 numbers from classical (roles 16, params 6,
physique 3, weapon defaults 12, and the three doctrines' every key but 5). In lines (no comments,
no blanks): the pack's own files 158 against classical's 270 it stands on (of which it drops the
hoplite weapon, armour and bodies); the scenario 93. Without inheritance the three doctrines alone
would be ~3 x 120 lines of the hoplite table.

Hand-work, minutes: reading the dossier, sheets and the code paths that decide the bow (spent
speed, the battle sight, protection pack-wide) 35; the pack 25; the scenario 15 (authored ground:
the slice is 26 m of flat plough, so neither `tools/real-ground` nor `tools/place` was needed);
the record and the ledger 15; waiting on the queue ~75 (one 600 s run took 2.3 minutes of wall, the
8-seed validate 17 minutes running after ~10 waiting); reading results and writing 35.

Cost: 4.65-4.75 simulated s per wall s on the remote pool, ~200 MB, for 559 men: about 8.4
CPU-minutes for a 2,400 s validation run, 4.3 for 1,200 s. Chosen: a slice of 26 m (556 men),
validation runs of 2,400 s.

## 7. How to run, and requests

    tools/rbq run -q -- check-pack data/eras/1415
    RB_WIP=1 tools/rbq run -q -- run --pack data/eras/1415 --scenario agincourt-centre --seed 1 --limit 600 --log
    RB_WIP=1 tools/rbq submit -- validate --pack data/eras/1415 --runs 8      # ~70 CPU-minutes

The pack is not registered in the Rust lists (generated lists are coming): `--pack` only.

Requests: (1) to N1: the frame's pace on muddy ground against `hang_m` (§5.2): it decides this
battle and any close-order attack on wet ground. (2) To whoever builds missiles next: a spent
*energy* per round and an elevation solver (§5.1 and §5.3); with those two alone this scenario
becomes a test of the plate tables. (3) Protection and load per body (§5.4), or the archers stay
in plate. (4) Metrics for the four new-metric bands once there is a clash to measure. The
scenario stays `wip`.
