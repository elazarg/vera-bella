# 46. Agincourt 1415: the centre at the banners (agent E10, 2026-12-11, stream E)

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
