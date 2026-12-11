# 40. Cover against any projectile: one penetration law (2026-12-11, stream G, agent A3)

Code: rb-effects `crates/effects/src/cover.rs` (the law, the media, the penetrators, unit tests
against the sources), called from `ballistics.rs` (the `CrossingKind::Wall` arm, hedge stems,
the trunks of a wood). Switch: pack `[params] COVER_PEN` (0 = the energy-linear stopping rule of
rb-core `Material::stop_thickness_m`, bit for bit; 1 = this rule). Ledger rows
G17-G20 in docs/28 §4; G16 and T14 updated with part 2 (§9).

## 1. The finding

A wall stopped a round when its path through it exceeded `stop_thickness_m x E / 3,500 J`
(earth 0.9 m, timber 0.6, brick 0.45, stone 0.30 for the rifle bullet), and a round that got
through kept sqrt(1 - path/stop) of its speed. Those four figures are FM 5-15 (1944) Table XXIII
column (a), a burst of five 7.92 mm rounds at 100 yd, so the rule was right for its one point.
Linear in energy, it was wrong everywhere else: a 75 mm APC of 1.2-2.8 MJ passed 100-240 m of
stone (docs/24 §9 (a), (f): hull perforations at Singling through garden walls and house fronts),
a 100 mm APHE 1.5 km of earth, a 12-pdr ball 37 m of stone; and in the other direction a rifle
bullet at 600 m stopped in 0.38 m of earth, where the manuals and Mercur's trials (1894: sand
and earth 36 in at 330 yd, 33 at 440, 20 at 880) have it going further than at the muzzle.

## 2. The law and the media

Young (1997), *Penetration Equations*, SAND97-2426, App. A (SI), for soil, rock and concrete:

    D = 1.8e-5 S N K(m) (m/A)^0.7 (V - 30.5)            V >= 61 m/s
    D = 8.0e-4 S N K(m) (m/A)^0.7 ln(1 + 2.15e-4 V^2)   V <  61 m/s

D m, m kg, A m^2 (presented area), V m/s; N the nose factor (ogive 0.18 (CRH - 0.25)^0.5 + 0.56,
cone 0.25 L/d + 0.56, flat 0.56); K(m) = 0.46 m^0.15 below 182 kg (his factor for concrete and
rock). Grade B for the law (read in the report, App. A p. A-2). Young states the equations for
penetrators of 2-5 kg and more, intact, under 1,220 m/s.

**Extension to small projectiles, and the S of each material.** Young's form with K = 0.46 m^0.15
was put through FM 5-15, *Field Fortifications* (14 Feb 1944), Table XXIII pp. 222-223 (grade A,
read in the page image): the thickness of each material proof against single rounds of the 7.92
mm AT rifle at 100 yd (14.6 g, ~1,150 m/s), 20 mm at 200 yd (0.13 kg, ~760), the US 37 mm M51 at
400 yd (0.87 kg, ~840), 50 mm at 400 yd (2.06 kg, ~800), the US 75 mm M61 at 500-1,000 yd (6.79
kg, ~575) and 88 mm (10.2 kg, ~780), plus column (a), small arms, a burst of five at 100 yd. The S
at which the law gives each entry (striking speeds D, from the rounds' muzzle velocities):

| Material (FM 5-15) | a | b | c | d | e | f | g | median | taken (rb-core `Material`) |
|---|---|---|---|---|---|---|---|---|---|
| plain concrete 3,000 psi | 2.20 | 1.67 | 2.59 | 1.92 | 1.69 | 1.72 | 1.60 | 1.72 | |
| stone masonry | 2.20 | 1.67 | 3.24 | 1.92 | 1.90 | 1.91 | - | 1.92 | **Stone 1.9** |
| brick masonry | 3.30 | 2.23 | 3.24 | 2.74 | - | - | - | 2.99 | **Brick 2.7** |
| wood | 4.40 | 3.35 | 5.18 | - | - | - | - | 4.40 | **Timber 4.3** |
| timber | 6.60 | 5.58 | - | - | - | - | - | 6.09 | |
| loam parapet | 6.60 | 4.46 | 6.47 | - | - | - | - | 6.47 | **Earth 6.5** |
| sand parapet | 4.40 | 3.35 | 5.18 | - | - | - | - | 4.40 | |
| clay parapet | 7.70 | 5.58 | - | - | - | - | - | 6.64 | |
| sand between boards | 2.20 | 2.23 | 3.24 | 2.74 | 2.54 | - | - | 2.54 | |

One S per material carries the table from a 13 g bullet to a 10 kg shot within a factor 1.7 of
every entry: the law's mass, calibre and speed terms hold over four orders of mass. These S are
*perforation* figures (the thickness a round goes through), not Young's depth in a thick block:
for concrete his default S is 0.9, and Petry puts perforation at twice the penetration (Kennedy
1976 via Ben-Dor, Dubinsky and Elperin 2013, J. Mech. Mater. Struct. 8: 199; grade B): 1.8,
against the table's 1.7. For soil, where nothing scabs off the back face, Young's own S
for fill (8-10) and stiff silt and clay (5-10) brackets the loam parapet's 6.5. Taken: the median
over the single-round columns, rounded; the spread of each is in the `Medium` source strings.
Young's soil small-mass factor (0.27 m^0.4 below 27 kg, "may not be applicable when m < 2 kg") is
not used: with it a rifle bullet would go 0.15 m into a parapet every manual makes 0.9 m thick.

Held-out checks (not fitted; unit tests `mahan_roundshot_and_musket_ball`, below in §6):
Mahan, *A Treatise on Field Fortification* (4th ed., Richmond 1862, pp. 19-20; grade A): shot into
well-rammed earth (half sand, half clay), 9-pdr 3 ft 4 in and 18-pdr 5 ft 6 in at 440 yd; into
limestone masonry 1 ft 3 in and 1 ft 8 in at 110 yd; brick 1.75 x limestone; musket ball into the
same earth 8.5 in at 110 yd, 6 in at 220 yd, into oak 2.5 and 1.75 in. The law's figure divided by
Mahan's penetration: earth 1.12 (9-pdr), 0.89 (18-pdr), 0.98 and 1.11 (musket ball); limestone
0.99, 0.98; brick 0.79; oak with the musket ball 2.2 (a lead ball flattens in wood; Mahan's
parapet rule is 1.5 x the penetration). The German Pionier-Taschenbuch (1892, via Mercur 1894):
sandy earth 30 in against small arms (law 1.01 x), brick 15 in (0.99 x).

## 3. Projectiles

`cover::Penetrator::of` reads the weapon and its round's terminal data (rb-core `RoundType`):

| Kind | What | Mass, diameter | N |
|---|---|---|---|
| Bullet | rifle, MG, pistol | the bullet's mass; `calibre_mm`, else a lead cylinder of its mass 2.5 calibres long (7.6 mm for 9.7 g) | 1.03 (spitzer, CRH ~7) |
| Ball | musket, round ball (drag "sphere") | mass, ball diameter | 0.65 (CRH 0.5) |
| Shot | `ap` (AP, APC, APHE) | the round, its calibre | 0.78 (CRH 1.5-2 under the cap) |
| Core | `apcr` under 1,300 m/s (HVAP, Pzgr 40) | 0.25 of the mass, 0.42 of the calibre (the core; the light body strips at the face) | 0.78 |
| Rod | `apcr` at 1,300 m/s or more (APDS, APFSDS) | the given mass as a rod of 15,000 kg/m^3, 10 diameters long | 0.81 |
| Shell | `he`, `heat` (any impact-fuzed round) | bursts at the face of anything it meets | - |

Grades: N formulas B (Young); CRHs, core shares and the rod's density and length D. The
packs give no penetrator diameter for sub-calibre rounds; a `rod_diam_mm` per round would
replace the estimate (request, §10).

**Long rods.** Young's equations hold for intact penetrators under 1,220 m/s. In masonry and
concrete a rod at 1.4-1.7 km/s erodes: the depth is held to the hydrodynamic L sqrt(rho_p /
rho_t) (Birkhoff et al. 1948; Tate 1967; grade B for the law), 0.83 m of stone for the 115 mm
rod as modelled. In earth and timber it goes through as a rigid body by Young's law,
extrapolated (31 m of earth for the 115 mm rod at 1,550 m/s): FM 5-103 (1985) p. 4-13 (grade A):
"If the expected enemy uses kinetic energy direct fire armor piercing or hypervelocity
projectiles, it is impossible to construct parapets thick enough for protection"; crews at
73 Easting fired sabot through the Iraqi berms (2nd ACR oral history, C/D). Against that, Bless
et al. (2009) find tungsten rods break in sand above ~775 m/s and go less deep the faster they
strike (no depths read: grade D): a broken rod is not modelled. A rod loses length, not speed: the
speed passed on is the one at which a whole rod would penetrate armour as the shortened one
does (v (1 - f)^(1/1.43)).

**Shells.** An HE or HEAT round bursts at the face of a wall or hedge (impact fuze). HEAT was
treated as a kinetic round before and passed walls by its energy. A delay-fuzed shell (APHE's base
fuze, a delay HE round that bursts after a stated travel) is not represented: the packs have no
fuze delay. Shrapnel and canister balls are not flown by the ballistics.

## 4. After the passage

A round that has used a share f = x / D of its depth comes out with the speed of a round that
would still reach D - x (Young's line: V' = 30.5 + (V - 30.5)(1 - f) above 61 m/s), turned by a
random angle of 1-sd `YAW_LIN f + YAW_END f^4` (0.03 f + 0.30 f^4 rad: a few mrad through a
board as before; about 17 degrees at the end of its depth, the "J-hook" of projectiles near the
end of their path in soil; grade D). Its speed reaches the men it strikes (wound energy) and the
vehicle it strikes (`PlatformStrike::velocity`).

**Hedges** keep their own rule: the leaves as before (energy share of 20 m for 3.5 kJ) and the
stems and trunks drawn from `HedgeWood`, each chord now costing its share of the timber depth.
A 75 mm APC at 600 m/s has 3.6 m of timber depth: a bocage trunk of 0.4 m costs it 11 % of its
depth (speed 600 -> 535 m/s) and turns it by ~3 mrad plus the strike's own `STEM_DEFLECT` (60
mrad). Sane: field guns cut hedgerow trees (Doubler 1988). Concealment is unchanged (optical
depth of a hedge, opacity of walls).

**Behind the wall.** Spall and rubble off the far face (secondary fragments into men behind a
wall struck by a shot or a shell; Petry's scabbing at 2.2 x the penetration) are not built:
the round's own passage is all. Named for later (§10).

## 5. The armour model does not yet read the speed

rb-effects `armour::defeat` takes the penetration from the round's table *by range*
(`pen_at(range_m)`) and never reads the strike's speed. A round slowed by a wall therefore
still penetrates as at its range. The coupling is two lines in `defeat` (M1's file, not changed
here): for a kinetic round, with the rule on, scale the table's penetration by
(v_strike / v_clean)^1.43 (De Marre), v_clean = `ballistics::round_speed_at(round, range)`
(committed with this rule for that use). Measured below both without it (the committed state)
and with it (a scratch `armour.rs`).

## 6. Small arms: old, new, the manuals

Stopping (perforation) thickness, m, old / new, by material; the manuals' figures at the right.
Speeds at range: 7.92 / .30 ball from 760-850 m/s; Brown Bess from ~420 m/s; Minié from 290 m/s.

| Round | Range | Earth | Timber | Brick | Stone |
|---|---|---|---|---|---|
| 7.92 / .30 ball | 100 m (730 m/s, 3.4 kJ) | 0.88 / 0.94 | 0.58 / 0.62 | 0.44 / 0.39 | 0.29 / 0.28 |
| 7.92 / .30 ball | 300 m (620 m/s) | 0.63 / 0.79 | 0.42 / 0.52 | 0.32 / 0.33 | 0.21 / 0.23 |
| 7.92 / .30 ball | 600 m (480 m/s) | 0.38 / 0.60 | 0.25 / 0.40 | 0.19 / 0.25 | 0.13 / 0.18 |
| Brown Bess ball .75 | 50 m (400 m/s) | 0.64 / 0.23 | 0.43 / 0.15 | 0.32 / 0.10 | 0.21 / 0.07 |
| Brown Bess ball .75 | 100 m (350 m/s) | 0.49 / 0.20 | 0.33 / 0.13 | 0.24 / 0.08 | 0.16 / 0.06 |
| Brown Bess ball .75 | 200 m (280 m/s) | 0.31 / 0.16 | 0.21 / 0.10 | 0.16 / 0.07 | 0.10 / 0.05 |
| Minié .58 | 100 m (280 m/s) | 0.32 / 0.23 | 0.22 / 0.15 | 0.16 / 0.09 | 0.11 / 0.07 |
| Minié .58 | 300 m (230 m/s) | 0.22 / 0.18 | 0.15 / 0.12 | 0.11 / 0.08 | 0.07 / 0.05 |

The manuals: FM 5-15 (1944) column (a), 7.92 mm at 100 yd, burst of five: loam parapet 0.91,
wood 0.61, brick 0.46, stone masonry 0.30 (the old figures); single AT-rifle round 1.22, 0.91,
0.61, 0.46. British max penetration of the .303 (pocket notebook table, c. 1914-16, as in the
Manual of Field Engineering 1911; B): unrammed earth 1.02, oak 0.97, fir 1.47, brick in lime
mortar 0.36, in cement 0.23. FM 3-06.11 (2002), single 7.62 mm ball: pine 0.33 at 25 m, 0.46 at
100 m, 1.04 at 200 m (penetration *rises* with range, as Mercur's sand figures): the new rule's
slower fall with range is nearer than the old quadratic one. Mahan (1862), musket ball:
rammed earth 0.22 at 110 yd, 0.15 at 220 yd (penetration; x 1.5 for his parapet), oak 0.06
and 0.04; musket-proof: earth "3-4 ft", one brick, stone 6 in, oak 4 in, pine 9-12 in.

The rifle bullet at 100 m is where it was (+7 % earth, -12 % brick, -3 % stone); at 300-600 m it
goes further (the manuals and Mercur agree). The musket ball changes most: the old rule gave it a
third of a rifle bullet's energy and so a third of its stopping thickness; by the law (mass,
calibre, speed, a ball's nose) it is a quarter to a third of that again, and it meets Mahan's
measured penetrations (0.98-1.11 x in earth). Every wall in the napoleonic and 1863 packs (brick
0.4-0.6 m at Hougoumont, stone 0.6-1.0 m at Little Round Top) stops both under both rules: those
battles can move only through hedges and trunks.

## 7. Measurements

Variants as scratch commits (no branch moved): B = 223d1aa (the coordinator's baseline
`docs/panel/baseline-223d1aa-no-napoleonic.json`); ON = B + this rule with `COVER_PEN` compiled
on (every pack); ONA = ON + the armour coupling of §5 in a scratch `armour.rs` (not committed).

**Switch off: identical.** `rb fingerprint --vs` HEAD, hedgerow, lanzerath, singling, raid-1916,
maida-1806, little-round-top-1863, valley-of-tears, seeds 1-3, 300 s, state mode: IDENTICAL 21 of
21 (commit de79021).

**Which battles can move (switch on, seed 1, full length, state fingerprint against the base).**
Identical: maida-1806, quatre-bras-1815, vedette-marsh-creek-1863, ridge-outcrop, ridge-open,
jungle-patrol-night. Changed: hougoumont-1815-wall, little-round-top-1863 and -real,
jungle-patrol-day (rounds through tree trunks: the wood's stems are timber, `stems_at`).
(eagle-troop-73-easting is wip and not run by name in fingerprint.)

**Panel, 1944, 1916, 1973, 4 runs, seeds 1-4** (`tools/panel diff
docs/panel/baseline-223d1aa-no-napoleonic.json`): ON 29 of 38 bands against 28; **no band
leaves**; one enters (Omaha, platoon incapacitated wall to crest 10.75 -> 6.00, band 0-6: the
timber sea wall now lets MG rounds through at range and turns them, a 4-run move, not claimed).
raid-1916 and the field-engineering drills identical. Values that moved (B -> ON): Singling US
mediums 5.00 -> 4.25 (band 0-2, out in both), German AFVs 1.00 -> 1.25, surrendered 6.25 -> 8.00,
US men 19.75 -> 16.50; Kommerscheidt US tanks 2.75 -> 2.00 (0-1, out in both), German 1.50 ->
1.25; Valley Israeli tanks 11.75 -> 14.50 (5-15), exchange 2.43 -> 2.03 (2-6), perforation range
1,428 -> 1,410 (300-915, out in both). ONA: the same band states (29 of 38); Singling mediums
4.50, Kommerscheidt 2.00, Valley 13.75 / 2.13.

**Singling, 8 seeds** (`validate --only singling --runs 8`; then 24 logged runs, every 75 mm and
7.5 cm strike on a vehicle):

| | B | ON | ONA |
|---|---|---|---|
| US mediums lost (0-2) | 4.75 | 4.25 | 4.50 |
| German AFVs lost (0.5-2) | 1.12 | 1.25 | 1.12 |
| Germans who gave up (5-40) | 7.25 | 7.25 | 6.12 |
| US men incapacitated (5-20) | 16.0 | 15.0 | 17.1 |
| share lost to infantry AT (0-0.25) | 0.21 | 0.20 | 0.20 |
| crewmen hit per vehicle lost (1.5-3.5) | 2.32 | 2.48 | 2.51 |
| US 75 mm strikes on German AFVs: hull / hull perforated / turret | 41 / 14 / 29 | 41 / 16 / 4 | 40 / 16 / 4 |
| of them slowed by a wall (ONA: penetration below the clean table) | - | - | 7, none perforated |
| German 7.5 cm strikes on Shermans: all / perforated | 57 / 55 | 38 / 38 | 50 / 41 |
| of them slowed by a wall | - | - | 15, 6 still perforated |

ON alone does not take the hull perforations through masonry away: the law lets a 75 mm APC
through a 0.4 m concrete wall (FM 5-15 makes 1.5 m of stone masonry proof against the US 75 mm:
the wall is not proof, rightly) at 60-75 % of its speed, and the armour model reads the range,
not the speed. With the coupling (ONA) none of the seven US rounds that came through a wall
perforated; the Panther's 7.5 cm still perforates a Sherman through a garden wall 6 times in 15.
A2's 21 through-wall perforations at 6ec2661 were before the rule that a gunner lays on what
shows; at B, 14 hull perforations in 8 runs, and the 7 slowed strikes of ONA put the through-wall
share at about a sixth of the US hull strikes. The bands do not move outside the run-to-run noise
(seeds 9-16 with ON: US mediums 3.62, gave up 10.0: half-to-half differences of 0.6 and 2.8).

**The Golan ramp** (3 m earth berm; valley-of-tears, 8 seeds, 24 logged runs): B / ON / ONA
Israeli tanks lost 12.62 / 14.12 / 13.62, Syrian 29.12 / 29.00 / 29.12, exchange 2.31 / 2.05 /
2.14 (band 2-6), holds 0.75 / 0.88 / 0.75. Strikes: Syrian 100 mm APHE on Israeli tanks 93 / 106
/ 105 (perforated 60 / 76 / 68), 115 mm rod 93 / 84 / 84; in ONA 5 of the 100 mm and 9 of the
115 mm strikes had come through a berm (the 100 mm slowed to ~600 m/s, none perforated; the rods
nearly whole, all 9 perforated). No HEAT round was fired in these runs. A round through a berm is
rare here (~7 % of strikes): the Israeli losses move by divergence of the runs, not by the berm.
The law's numbers for the ramp: 100 mm APHE BR-412D at 800 m/s has 10.1 m of earth depth; after
3 m it keeps 571 m/s (half its energy) and a 1-sd turn of 9 mrad; 115 mm 3BM3 (4 kg rod at 1,550
m/s) has 31 m, keeps 93 % of its length; the old rule passed both at 99.9 % of their energy.

**Wip and held-out battles, 8 seeds, B / ON / ONA:** kommerscheidt German tanks lost 1.62 / 1.25 /
1.00, US 2.38 / 2.12 / 2.38 (0-1, out in all); kommerscheidt-real German 0.88 / 1.00 / 0.88, US
1.38 / 1.25 / 1.25; lanzerath-real identical in every value (11 earth walls of 1 m: nothing
crosses them); flers-d1-1916 identical (no walls).

**Hougoumont and Little Round Top (switch on, the changed fingerprints).** hougoumont-1815-wall, 2
runs, B / ON: bands in the same state (attacker killed and wounded 0.41 / 0.43, band 0.05-0.40,
MISS in both; loss ratio 10.6 / 14.3, ok), but the defenders' losses 16.5 / 30.0 men: no wall of
the farm is crossed by a ball under either rule (brick 0.4-0.6 m: the old rule stopped a musket
ball in 0.24-0.32 m, the new in 0.08-0.10 m), so the move comes from the hedge and the trees
(the stems now cost a ball 2-3 times more, §6) or from divergence: not settled on 2 runs.
little-round-top-1863 (wip), 4 runs: the 20th Maine breaks 0.75 / 0.25 (band 0-0.25: in),
charges 0.75 / 0.50 (0.5-1), Alabamians' losses 0.51 / 0.57 (0.20-0.50, out in both).

## 8. Where the switch is on

On (`[params] COVER_PEN = 1`): 1944 (and 1943-pacific, which stands on it: jungle-patrol-day
changes by the trunks it shoots through; the pack has no bands), 1916, 1973, classical (nothing
moves), 1863. Off: napoleonic (Hougoumont's defenders' losses doubled on 2 runs with no band
moving and no mechanism found: 8 paired runs of hougoumont-1815-wall would settle it, about
2 x 8 runs of the costliest scenario; ledger G17), 1991 (eagle-troop-73-easting is wip and was
not measured here: the case of rods through sand berms, where the rule leaves the rod nearly
whole, as the accounts have it). Maida and Quatre Bras are identical with it on.

## 9. Part 2: A2's two open decisions, on top of this rule

Scratch commits on ON (no commit): PA = `AREA_SHOWN` true (rb-sim `platform_senses`, from
223d1aa); PB = the 1944 US tank table's `shift_rounds` 0 -> 3 (German inherits; `shift_m` 50,
`shift_back_m` 100, `shift_close_m` 500 as stated). 16 seeds (two jobs of 8: seeds 1-8 and 9-16)
of singling, kommerscheidt, kommerscheidt-real, la-fiere; 8 of valley-of-tears. Noise: the two
halves of ON differ by up to 0.6 US mediums, 2.8 surrenders, 0.6 German tanks at
kommerscheidt-real; values below are 16-seed means (halves in brackets).

| | ON | PA (area shown) | PB (fire and shift) |
|---|---|---|---|
| Singling US mediums lost (0-2) | 3.94 (4.25 / 3.62) | 4.25 (4.62 / 3.88) | 3.56 (3.38 / 3.75) |
| Singling German AFVs (0.5-2) | 1.38 | 1.25 | 1.19 |
| Singling gave up (5-40) | 8.62 (7.25 / 10.00) | 7.62 (4.62 / 10.62) | 8.56 (7.62 / 9.50) |
| Singling lost to infantry AT (0-0.25) | 0.18 | 0.18 (0.26 / 0.10) | 0.16 |
| Singling US men (5-20) | 14.4 | 15.2 | 13.7 |
| Kommerscheidt German / US tanks lost (1-5 / 0-1) | 1.25 / 2.38 | 1.38 / 2.38 | 1.25 / 2.38 (identical to ON) |
| kommerscheidt-real German / US | 1.31 / 1.12 | 1.19 / 0.88 | 1.62 / 1.38 |
| La Fière French tanks lost | 1.38 | 1.38 | 1.38 (identical to ON) |
| Valley Israeli / Syrian lost, exchange, holds (8 seeds) | 14.12 / 29.00 / 2.05 / 0.88 | 11.88 / 28.50 / 2.40 / 1.00 | = ON (1973 pack untouched) |

(a) Detection by the area shown: the Valley improves (Israeli losses -2.2, exchange 2.05 ->
2.40, holds in every run), as A2 found; the Singling bands A2 saw leave at 8 seeds (surrenders
4.62, infantry AT 0.26) are the first half of 16 and come back in the second (10.62, 0.10): noise.
Recommendation: on everywhere (no key: the constant), G16 to general after a panel.
(b) Fire and shift in 1944: no shift ever happens at Kommerscheidt and La Fière (identical to
ON in all 32 runs), Singling within noise (US mediums 3.94 -> 3.56), kommerscheidt-real both sides
lose ~0.3 more tanks. Recommendation: on in 1944 as sourced practice (FM 17-30, FM 5-103), its
effect is small in these battles; T14 stays queued for the 1944 panel. Neither flipped here.

## 10. Not built, and requests

- The armour coupling (§5): a request to the owner of `armour.rs`.
- Yaw into the armour model: a yawed long rod loses much of its penetration (Bless and others on
  yawed rods); the strike carries no yaw. Needs a field in rb-core `PlatformStrike`.
- Spall and rubble off the far face as secondary fragments (§4).
- A house as a volume (two faces, floors, rooms), not a wall: today a round through a house
  front meets nothing more until the back wall line, if the scenario drew one.
- Concrete as its own material (Singling's garden walls are concrete, entered as stone; the
  table gives concrete S 1.7 against stone masonry 1.9: within the spread).
- A fuze delay (APHE's base fuze; delay HE against walls and log cover).
- Penetrator diameter and length for sub-calibre rounds as round data (`rod_diam_mm`,
  `rod_length_mm`), replacing the estimates in §3.
- Excavation parapets (`Terrain::cut_block`) stop every round as ground; they would take this
  law with their thickness (FM 5-15: 3 ft at the top).
- Breaking of long rods in sand above ~775 m/s (Bless et al. 2009) with numbers.
