# 40. Cover against any projectile: one penetration law (2026-12-11, stream G, agent A3)

Code: rb-effects `crates/effects/src/cover.rs` (the law, the media, the penetrators, unit tests
against the sources), called from `ballistics.rs` (the `CrossingKind::Wall` arm, hedge stems,
the trunks of a wood). Switch: pack `[params] COVER_PEN` (0 = the energy-linear stopping rule of
rb-core `Material::stop_thickness_m`, bit for bit; 1 = this rule). Ledger rows F-rows in
docs/28 §4 (G17-G21).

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
replace the estimate (request, §8).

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
the round's own passage is all. Named for later (§8).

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

(filled in below as run)

## 8. Not built, and requests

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
