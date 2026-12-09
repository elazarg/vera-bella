# 13. Armour and anti-tank, 1944: evidence base and data

Draft 0.1 · 2026-12-09 · supports docs/12 §5 step 4 (platforms as targets and armour, WP 3.7)

Purpose: the evidence for adding tanks, assault guns and anti-tank weapons to the 1944 pack, and
a draft data layout (`data/eras/1944/drafts/platforms.toml`) the platform code can load. Grades
as docs/01 §14 and docs/12 §3: **A** engineering/measurement, **B** trials, **C** combat records,
**D** informed estimate. *derived* marks a number computed here from a cited one; *unverified*
marks a figure seen only in a secondary source or recalled from a standard reference without
the page in hand during this pass. Ranges are given where sources disagree; the TOML carries a
central value with the range in its source text.

Conversions: 1 yd = 0.914 m; 1 in = 25.4 mm; 1 short ton = 0.907 t; 1 US gal = 3.785 L.

Key references (abbreviations used below):

- **Hunnicutt** = R. P. Hunnicutt, *Sherman: A History of the American Medium Tank* (Presidio,
  1978): US armour, dimensions, stowage, penetration at 30° (p. 562). Standard secondary built on
  Ordnance records; treat as A/B for engineering data.
- **TM 9-759 / TM 9-731B** = War Department technical manuals for the M4A3 and M4A1 (1942–44);
  **FM 17-12** *Tank Gunnery* (1943). Primary for crew duties, stowage, sights.
- **Jentz** = T. L. Jentz, *Germany's Panther Tank* (Schiffer, 1995) and *Germany's Tiger Tanks*
  (1996); **Doyle & Jentz**, *Panzer Tracts* and *Panzerkampfwagen IV Ausf. G, H and J* (Osprey
  NV 39, 2001); **Spielberger**, *Sturmgeschütz and its variants*. Built on German records
  (H.Dv., Wa Prüf reports). A/B.
- **B&L** = L. R. Bird and R. D. Livingston, *WWII Ballistics: Armor and Gunnery* (Overmatch,
  2001): calculated 0° penetration on a common US/UK 50 % criterion for every gun. B (a model fitted
  to trials).
- **ORO-T-117** = A. D. Coox and L. Van Loan Naisawald, *Survey of Allied Tank Casualties in World
  War II*, Operations Research Office, 1 March 1951 (https://tankdestroyer.net/things/articles/1293-survey-of-allied-tank-casualties-by-operations-research-office-march-1-1951/).
  C. Not read in full in this pass: its tables were seen only as quoted by others (flagged).
- **2ORS** = No. 2 Operational Research Section, 21 Army Group, collected in *Operational Research
  in North West Europe* (1945; DTIC ADA951850, https://apps.dtic.mil/sti/pdfs/ADA951850.pdf; index
  at https://chris-intel-corner.blogspot.com/2013/11/operational-research-in-northwest.html). C.
  DTIC was unreachable during this pass; figures from it are via Copp (below).
- **Copp** = T. Copp, *Montgomery's Scientists* (LCMSDS, 2000) and "Mayhem in Normandy"
  (https://terrycopp.com/2017/05/19/mayhem-in-normandy/), summarising AFV School ORS and 2ORS.
- **Dupuy** = T. N. Dupuy, *Attrition* (1990) pp. 80–81, US First Army tank and crew losses, as
  summarised at https://dupuyinstitute.org/2016/08/26/u-s-tank-losses-and-crew-casualties-in-world-war-ii/.
- **WO 205/1165** = H. B. Wright and R. D. Harkness, *A survey of casualties amongst armoured
  units in N.W. Europe* (RAMC, 1946), https://discovery.nationalarchives.gov.uk/details/r/C3186871. C,
  figures only via forum quotations (unverified).

---

## 1. Vehicles

Frame used everywhere (also in the TOML): **hull frame**, origin on the ground directly below the
centre of the hull footprint, **x forward, y left, z up**, metres. Armour **obliquity** is the
angle of the plate normal from horizontal for front/side/rear plates (0° = vertical plate,
i.e. the usual "angle from vertical" of US and German tables), and from vertical for roofs and
floors (so a flat roof is 0° to a plunging round). Thickness in mm. RHA = rolled homogeneous,
CHA = cast homogeneous (≈ 5–15 % less resistant than RHA of equal thickness at 0°, B&L; grade B),
FHA = face-hardened (German plates up to 1943, rare on the 1944 types here).

The vehicles chosen cover what a 1944 tank–infantry fight in France or the Reich border needs:
US M4 (75 mm) and M4A3(76)W, German Pz IV H/J, StuG III G, Panther A/G, Tiger I as optional.
Values below are the TOML's central values; the TOML carries each with grade and source.

### 1.1 M4 / M4A1 / M4A3 Sherman (75 mm)

- **Variants in Normandy:** M4 (welded, Continental R975 radial), M4A1 (cast hull, R975), M4A3
  (welded, Ford GAA V8; the US Army's preferred type). All 1944 production had "wet" stowage and
  the 47° hull (M4A3(75)W from early 1944). Units in June–July 1944 mostly had dry-stowage
  M4/M4A1 with appliqué plates over the sponson ammunition racks (Hunnicutt; Zaloga, *Armored
  Thunderbolt*, 2008). B.
- **Crew 5:** commander (turret right rear), gunner (turret right front, below and ahead of the
  commander), loader (turret left), driver (hull left front), assistant driver / bow gunner
  (hull right front). Hatches: commander (split hatch, from 1944 the vision cupola with 6
  laminated vision blocks), loader (oval hatch on the turret roof added late 1943; earlier tanks
  had none, and the loader left through the commander's hatch), driver and co-driver (one each in
  the hull roof), escape hatch in the floor behind the co-driver. TM 9-759; Hunnicutt. A.
- **Vision:** M6 periscopes (unit power, ≈ 1x, field ≈ 35° × 8°, *D*, rotating in the hatch) for
  driver, co-driver, loader, commander; gunner's M4A1 periscopic sight (1.44x, ≈ 9° field *D*)
  plus M55/M70F direct telescope (3x, ≈ 12–13° field; TM 9-759, B). Commander's cupola 6 blocks,
  ≈ 360° coverage with gaps, unit power. The commander's normal fighting position was head out
  (FM 17-12, period memoirs: C), which is why tank commanders were a large share of crew
  casualties (see §4).
- **Armour (75 mm types, 1944 production):** upper front 63.5 mm at 47° (M4A3(75)W "47° hull";
  earlier welded hulls 51 mm at 56°, cast M4A1 51 mm at 37–55° varying); lower front (cast
  differential housing, rounded) 51–108 mm, ≈ 0–56°; hull sides 38 mm at 0° (+25 mm appliqué
  over the ammunition racks on dry hulls); rear 38 mm at 0–20°; roof 19 mm; floor 13–25 mm.
  Turret (cast, CHA): front 76 mm at ≈ 30° (curved), gun shield M34A1 89 mm, sides and rear
  51 mm at ≈ 5°, roof 25 mm. Hunnicutt pp. 140–170 and appendix. A (cast thicknesses ± 10 %).
- **Dimensions:** hull length 5.84–5.92 m (M4A3 5.88 m), width 2.62 m, height 2.74 m (M4A1) to
  2.95 m (M4A3, with AA MG mount). Combat mass 30.3 t (M4A1) to 31.6 t (M4A3(75)W). Hunnicutt
  data sheets. A.
- **Presented area (*derived*, D):** front ≈ 5.0 m² (2.62 × 2.8 m box × 0.7 fill), side ≈ 12 m²
  (5.9 × 2.8 × 0.75), turret front ≈ 1.6 m². Hull-down cuts the front to the turret, ≈ 1.6–2 m².
- **Mobility:** road speed 38–42 km/h governed (M4A3 26 mph sustained, Hunnicutt, A);
  cross-country 15–25 km/h (D; field and track dependent; bocage fields at walking pace when
  working with infantry). Ground pressure ≈ 0.9–1.0 kg/cm² (A), poor in mud (the 4th Armored
  Division's December mud: docs/03 V5).
- **Turret traverse:** hydraulic (Oilgear) or electric (Westinghouse) 360° in ≈ 15 s
  (≈ 24°/s; Hunnicutt, TM 9-759, B); ≈ 60–90 s per 360° by hand
  (D). Gyrostabiliser (elevation only) fitted; often switched off by crews (C, memoirs).
- **Armament:** 75 mm M3 L/40 in mount M34/M34A1, 90–104 rounds (dry 97, wet 104 in M4A3(75)W;
  Hunnicutt, A); coaxial .30 M1919A4; bow .30 M1919A4 (≈ 4,750 rounds .30 total); .50 M2 on the
  turret roof (300–600 rounds); 2-inch smoke mortar M3 in the turret on 1944 tanks (12 rounds).
- **Ammunition and fuel (catastrophic kills):** dry stowage: main ready racks in the sponsons
  above the tracks (left and right of the fighting compartment) and a ready rack on the turret
  floor; wet stowage: 100+ rounds in water-jacketed bins on the hull floor below the turret ring.
  Fuel: M4A3 gasoline ≈ 636 L (168 gal) in four tanks, two vertical in the engine compartment
  sponsons and two horizontal behind the bulkhead; radial-engine types ≈ 660 L. All in the rear
  half, behind the fighting-compartment bulkhead (Hunnicutt, A). The ammunition, not the fuel, was
  the main cause of fire after perforation (2ORS/AFV School, Copp; ORO-T-117 via Zaloga: C).
- **Radio:** SCR-508 or SCR-528 (FM, tank–tank) in the turret bustle; platoon leaders' tanks
  SCR-508 (two receivers). No common set with infantry (SCR-300/536) in 1944 except improvised;
  from July 1944 an infantry telephone (EE-8 in a box) on the rear deck in First Army units
  (Doubler, *Busting the Bocage*, CSI 1988, https://www.ibiblio.org/hyperwar/USA/CSI/CSI-Bocage/; B/C).

### 1.2 M4A3(76)W and M4A3E8

Same hull (63.5 mm at 47°), T23 turret: front ≈ 64 mm cast at ≈ 0–40° plus mantlet 89 mm, sides
64 mm at ≈ 13°, rear 64 mm, roof 25 mm (Hunnicutt, A, cast ± 10 %). Mass 32.0 t (M4A3(76)W
VVSS) to 33.7 t (M4A3E8, HVSS). Gun 76 mm M1A1/M1A2 L/52, 71 rounds; otherwise as 1.1. First used
in action July 1944 (Cobra); in December 1944 about a third of US mediums in the ETO had the 76
(Zaloga, *Armored Thunderbolt*: C). The 76's HE was weaker than the 75's (0.39 vs 0.67 kg TNT),
which is why many crews preferred the 75 against infantry (Zaloga; C, qualitative).

### 1.3 Pz.Kpfw. IV Ausf. H and J

- **Crew 5:** commander (turret rear centre, cupola with 5 vision blocks and a two-part hatch),
  gunner (turret left front, TZF 5f/5f1 monocular telescope 2.5x, ≈ 25° field; Doyle & Jentz, A),
  loader (turret right; vision port in the side hatch), driver (hull left; Fahrersehklappe 50
  visor; the KFF 2 binocular periscope was dropped in 1943), radio operator / bow gunner (hull
  right; MG 34 in Kugelblende 50 with KZF 2 sight 1.75x, ≈ 18° field). Hatches: cupola, two
  turret side hatches (two-piece), two hull roof hatches. A.
- **Armour:** driver's front plate 80 mm at 10°; nose plate 80 mm at 14°; glacis between them
  25 mm at 72°; hull sides 30 mm at 0°; rear 20 mm at 10°; roof 10–16 mm; floor 10 mm. Turret
  front 50 mm at 10°, mantlet 50 mm, sides 30 mm at 25°, rear 30 mm at 15°, roof 10–16 mm (J: 18).
  Schürzen (spaced skirts) 5 mm on the hull sides, 8 mm round the turret: they defeat AT-rifle
  rounds and degrade some HEAT, but not hollow charges like the bazooka in general (Jentz; B/D).
  Plates RHA (A).
- **Dimensions:** length 7.02 m with gun (hull 5.89 m), width 2.88 m (3.29 m with skirts), height
  2.68 m; mass 25.0 t (H), 25.0 t (J). A.
- **Mobility:** road 38 km/h, cross-country 16–25 km/h (A road, D cross). Track 400 mm, ground
  pressure ≈ 0.89 kg/cm² (A).
- **Turret traverse:** H: electric (DKW 2-stroke generator) 360° in ≈ 14–26 s (sources differ;
  D), hand ≈ 75 s; J (from mid-1944): hand only, two-speed, ≈ 60–75 s per 360° (Doyle & Jentz
  give the handwheel ratios; seconds D).
- **Armament:** 7.5 cm KwK 40 L/48, 87 rounds; MG 34 coaxial and bow, 3,150 rounds. A.
- **Ammunition and fuel:** rounds in bins in the hull sponsons and on the fighting-compartment
  floor (A); fuel 470 L (H) / 680 L (J) in three (J: four) tanks under the fighting-compartment
  floor (Doyle & Jentz, A). So in the Pz IV, unlike the Sherman, both fuel and ammunition sit in
  the fighting compartment: a perforation of the lower hull side is often a fire.
- **Radio:** Fu 5 (USW transmitter/receiver, 10 W) + Fu 2 receiver for commanders (A).

### 1.4 StuG III Ausf. G (late 1943–44 production)

- **Crew 4:** commander (rear left, rotating cupola with 7 periscopes from late 1943; SF 14Z
  scissors binocular 10x, ≈ 5° field), gunner (front left, Sfl.ZF 1a periscopic sight 5x, ≈ 8°),
  loader (right; also radio operator; remote-controlled or shielded MG 34 on the roof), driver
  (front left, Fahrersehklappe visor). No turret: the gun traverses 10° left and right by hand;
  beyond that the driver slews the vehicle. Spielberger; Panzer Tracts 8; A.
- **Armour:** superstructure front 80 mm (50 + 30 bolted, or 80 single plate from 1944) at 10°;
  hull nose 80 mm at 21°; glacis ≈ 25–50 mm at ≈ 75° (D: varied by batch); sides 30 mm at 0° (superstructure 30 at
  11°); rear 50 mm/30 mm; roof 10–17 mm; floor 15 mm; gun mantlet 50 mm (Topfblende) or cast
  Saukopf (≈ 45–60 mm, curved). Schürzen 5 mm. A/B.
- **Dimensions:** length 6.77 m with gun (hull 5.40 m), width 2.95 m (3.41 with skirts), height
  2.16 m; mass 23.9 t. The low silhouette (≈ 0.5 m lower than a Pz IV, 0.6–0.8 m lower than a
  Sherman) mattered in ambush (C, qualitative). A.
- **Mobility:** road 40 km/h, cross-country 20 km/h. Fuel 310 L, under the fighting compartment
  and in the engine bay (A).
- **Armament:** 7.5 cm StuK 40 L/48 (same ballistics as KwK 40 L/48), 54 rounds; MG 34, 600
  rounds. A.
- **Radio:** Fu 15 or Fu 16 (A).

### 1.5 Panther Ausf. A and G

- **Crew 5:** commander (turret rear left, cast cupola with 7 periscopes, ≈ 50° each, overlapping;
  AA ring), gunner (turret left front, TZF 12a monocular 2.5x/5x, 30°/15° field; Ausf. D: TZF 12
  binocular), loader (turret right; periscope in roof from Ausf. A), driver (hull left; D/A:
  armoured visor + two fixed periscopes; G: one rotating periscope, no visor), radio operator /
  bow gunner (hull right, MG 34 in a ball mount with KZF 2 from Ausf. A). Hatches: cupola, loader's
  roof hatch (G), turret rear escape hatch, two hull roof hatches. Jentz pp. 120–150; A.
- **Armour:** upper glacis 80 mm at 55°; lower nose 60 mm at 55° (G: 50); hull upper sides 40 mm
  at 40° (G: 50 mm at 30°); lower sides 40 mm at 0°; rear 40 mm at 30°; hull roof 16 mm (40 mm
  forward); floor 16–30 mm. Turret front 100 mm at 12°, mantlet 100 mm cast, rounded (the lower
  half of the curved mantlet deflected rounds into the thin hull roof: the G's "chin" fixed it
  late 1944); sides 45 mm at 25°; rear 45 mm at 25°; roof 16 mm (later 40). Jentz; A. Quality:
  1944 plates had lower Brinell hardness and more brittle failures as alloying elements ran
  short (Allied metallurgy reports, e.g. Watertown Arsenal 1945; 2ORS reported plates cracking:
  C/B, qualitative, magnitude unclear).
- **Dimensions:** length 8.86 m with gun (hull 6.87 m), width 3.27 m (3.42 with skirts), height
  2.99 m; mass 44.8 t (A), 45.5 t (G). A.
- **Mobility:** road 46 km/h (maximum 55, governed later), cross-country ≈ 24 km/h (Jentz, A/B).
  Mechanical reliability poor (final drives); in Normandy more Panthers were abandoned with
  mechanical failure than knocked out, in some periods (2ORS, Gullachsen 2016: C).
- **Turret traverse:** hydraulic from the engine: 360° in ≈ 15 s at 3,000 rpm (Ausf. A), ≈ 18 s at
  2,500, much slower at idle (≈ 60 s); by hand ≈ 90 s (D). Jentz (A
  for the governed figures). So a Panther with the engine idling in ambush traversed slowly:
  a real effect for flank shots.
- **Armament:** 7.5 cm KwK 42 L/70, 79 rounds (A), 82 (G); MG 34 coaxial and bow, ≈ 4,800–5,100
  rounds. A.
- **Ammunition and fuel:** rounds in the hull sponsons (both sides, under the turret ring and
  forward), a few in the turret floor; fuel ≈ 730 L in four tanks in the engine compartment
  (rear), behind a firewall. A.
- **Radio:** Fu 5 (+ Fu 2; commanders' tanks Fu 8). A.

### 1.6 Tiger I Ausf. E (optional)

Crew 5; front hull 100 mm at ≈ 10°, nose 100 mm at 25°, glacis 60 mm at 80°; sides 80 mm (lower
60 mm behind the wheels); rear 80 mm; turret front 100 mm, mantlet 100–145 mm (up to ≈ 200 at
places), sides and rear 80 mm, roof 25 mm (40 late). 8.8 cm KwK 36 L/56, 92 rounds; turret traverse
hydraulic 360° in ≈ 60 s (Jentz; depends on rpm). Mass 54–57 t; road 38–45 km/h; cross-country
≈ 20 km/h. Length 8.45 m with gun, width 3.70 m (combat tracks), height 3.00 m. Rare in US sectors in
1944 (heavy battalions mostly against the British); not needed for the two candidate battles. A.

### 1.7 Disagreements and caveats

- Exact obliquities of cast parts (M4A1 hull, Sherman turret, Panther mantlet) are not one
  number: the TOML gives a central value and the plate's range in the source text.
- Turret traverse times vary by engine rpm (Panther, Tiger) and power source; hand-traverse
  figures are estimates (D).
- Sherman stowage counts differ between TMs and Hunnicutt by a few rounds for the same model.

---

## 2. Guns and ammunition

### 2.1 Projectiles

| Gun | Round | Mass kg | MV m/s | HE filler | Grade, source |
|---|---|---|---|---|---|
| 75 mm M3 L/40 (M4) | M61 APC (APCBC-HE-T) | 6.79 | 619 | ≈ 0.064 kg Expl. D, often inert in 1944 | A, Hunnicutt; TM 9-1904 |
| | M72 AP-T | 6.32 | 619 | none | A |
| | M48 HE (normal / supercharge) | 6.67 | 463 / 604 | 0.67 kg TNT | A |
| | M89 smoke (WP) | 3.0 | 259 | WP | A |
| 76 mm M1A1 L/52 (M4A3(76)) | M62 APC | 7.0 | 792 | 0.065 kg | A, Leventhal 1996 via Wikipedia |
| | M93 HVAP (late 1944, scarce) | 3.4 | 1,036 | none | A |
| | M42A1 HE | 5.84 | 820 | 0.39 kg TNT | A |
| 7.5 cm KwK 40 / StuK 40 L/48 | Pzgr. 39 (APCBC-HE) | 6.8 | 750 (L/43: 740) | ≈ 0.018 kg | A, H.Dv. 481/? via Doyle & Jentz |
| | Pzgr. 40 (APCR, scarce in 1944) | 4.1 | 930 | none | A |
| | Gr. 38 HL/C (HEAT) | 4.6–5.0 | 450 | hollow charge | A |
| | Sprgr. 34 (HE) | 5.74 | 550 | 0.68 kg amatol | A |
| 7.5 cm KwK 42 L/70 (Panther) | Pzgr. 39/42 (APCBC-HE) | 6.8 (some sources 7.2) | 925–935 | ≈ 0.017 kg | A, Jentz |
| | Sprgr. 42 (HE) | 5.74 | 700 | 0.65 kg amatol | A |
| 8.8 cm KwK 36 L/56 (Tiger) | Pzgr. 39 | 10.2 | 773 (780 in some tables) | ≈ 0.06 kg | A, H.Dv. 481/60 |
| | Sprgr. (HE) | 9.0 | 820 | 0.9 kg | A |

### 2.2 Penetration

Two criteria coexist and must not be mixed (B&L; Jentz): US/UK tables give the thickness
perforated by 50 % of rounds (Navy/Army ballistic limit, roughly), German tables give the
thickness defeated with most of the projectile passing, at 30° from vertical. B&L recompute all
guns at 0° on the US/UK 50 % criterion, which is what the model should use. B.

**At 30° from vertical (as published):**

| Round | 100 m | 500 m | 1000 m | 1500 m | 2000 m | Source |
|---|---|---|---|---|---|---|
| 75 mm M61 APC, RHA | — | 66 (457 m) | 60 (914 m) | 55 (1,372 m) | 50 (1,829 m) | Hunnicutt p. 562 (yd ranges) |
| 75 mm M61 APC, FHA | — | 74 | 67 | 60 | 54 | Hunnicutt |
| 76 mm M62 APC | — | 93 (457 m) | 88 (914 m) | 82 | 75 | Bovington 1975 via Wikipedia; Zaloga & Sarson: 98 at 500 m, 90 at 1,000 m |
| 76 mm M93 HVAP | — | 157 | 135 | 116 | 98 | same |
| 7.5 cm KwK 40 L/48 Pzgr. 39 | 106 | 96 | 85 | 74 | 64 | Doyle & Jentz; Spielberger (German criterion) |
| 7.5 cm KwK 42 Pzgr. 39/42 | 138 | 124 | 112 | 99 | 89 | Jentz 1995 p. 125 (German criterion) |
| 8.8 cm KwK 36 Pzgr. 39 | 132 (120) | 110 | 99 (100) | 91 | 83 (84) | Jentz 1996 p. 9 (German) |

**At 0°, US/UK 50 % criterion (B&L p. 61–63, RHA, mm):**

| Round | 100 m | 500 m | 1000 m | 1500 m | 2000 m |
|---|---|---|---|---|---|
| 75 mm M61 | 88 | 77 | 69 | ≈ 64 *derived* | 59 |
| 7.5 cm KwK 40 L/48 Pzgr. 39 | 135 | ≈ 123 *derived* | ≈ 110 *derived* | ≈ 99 *derived* | ≈ 89 *derived* |
| 7.5 cm KwK 42 Pzgr. 39/42 | 185 | 168 | 149 | 132 | 116 |
| 8.8 cm KwK 36 Pzgr. 39 | 162 | 151 | 138 | 126 | 116 |

The 76 mm M62 at 0° on the same criterion is ≈ 125 mm at 100 m, ≈ 116 at 500 m, ≈ 109 at 1,000 m
(B&L as quoted in secondary sources; *unverified*). KwK 40 intermediate values are interpolated
from B&L's 100 m and 3,000 m end points (135 → 68) assuming the same decay shape as KwK 42 (D).

**Obliquity.** For a first model: a plate of thickness T at obliquity θ resists like
T / cos(θ)^n, n ≈ 1.0 for APCBC at θ ≤ 30° (the US 30° and 0° tables for M61 agree with n ≈ 1:
69 × cos 30° = 60, matching Hunnicutt's 1,000 yd value; *derived*), rising to n ≈ 1.3–1.6 above
≈ 45° when the plate is thin relative to the shot (T/d < 1.2), plus ricochet above ≈ 60–70°
(B&L; Okun's "Armor and its use", 1999; B/D). Worked example for the fitting: 75 mm M61
against the Panther glacis (80 mm at 55°) needs ≈ 80 / cos 55°^1.3 ≈ 166 mm: never perforated at
any range, which matches the record (2ORS: "Panther front armour survived 75 % of direct hits"
via Copp, including 17-pdr hits; AFV School: 75 mm unlikely to defeat the Panther front at any
range; C). Against the Panther hull side (40 mm at 40°) M61 needs ≈ 52–60 mm: perforated to ≈ 2,000 m.
76 mm M62 against the Panther glacis: ≈ 166 mm needed vs 109 available at 1,000 m: no; the
Panther mantlet (100 mm, curved) is sometimes perforated by the 76 at short range (C, anecdotal).
KwK 42 against the Sherman 47° glacis (63.5 at 47°): ≈ 93–105 mm: perforated beyond 2,000 m;
KwK 40 against it: perforated to ≈ 1,500–2,000 m. This lopsidedness is the core of 1944 armour.

**Material and quality.** Cast armour ≈ 0.85–0.95 of RHA (B); German 1944 RHA hardness higher
than US practice and more brittle late in the year (C, qualitative). Keep a per-plate
`quality` factor (1.0 default) for fitting.

### 2.3 HE effect

HE against infantry: fragments from 75 mm M48 (0.67 kg TNT) and 7.5 cm Sprgr. 34 (0.68 kg)
comparable to a 75 mm field gun or 81 mm mortar bomb (lethal radius against standing men in the
open ≈ 10–15 m, casualty radius ≈ 20–25 m; D, from period lethal-area rules of thumb in FM 6-40
and British "effective radius" figures; re-use the pack's mortar frag model when it exists).
76 mm and KwK 42 HE are weaker (≈ 0.4–0.65 kg). Against buildings: 75 mm HE opens a small hole in
brick at a few rounds; Singling shows a 105 mm assault gun knocking down a 4–6 ft garden wall
(docs/03 V5; C). Against tanks HE does little beyond tracks, sights, and crew shock (Kommerscheidt:
two 75 mm HE hits on a Panther "without effect", crew bailed out and re-entered; §6.2; C).

### 2.4 Accuracy: first-round hit probability

**German trials (B).** Jentz gives two columns against a 2.5 m wide × 2.0 m high target: "test"
(proving ground, range known) and "practice" (troop training, range estimated). Verified for
the 8.8 cm KwK 36 Pzgr. 39 (Jentz 1996 p. 9 via Wikipedia):

| Range m | 100 | 500 | 1000 | 1500 | 2000 | 2500 | 3000 |
|---|---|---|---|---|---|---|---|
| test % | 100 | 100 | 100 | 98 | 87 | 71 | 53 |
| practice % | 100 | 100 | 93 | 74 | 50 | 31 | 19 |

The equivalent KwK 40 L/48 and KwK 42 tables exist in Doyle & Jentz and Jentz 1995 (not in hand
this pass). As recalled (*unverified*, central values only): KwK 42 practice ≈ 100/100/89/66/47/
32/~20 %, KwK 40 L/48 practice ≈ 100/100/85/61/43/30/~18 % at the same ranges. Jentz's own warning:
in battle the first-round hit chance was "much lower" (range estimation, target movement, haste).

**US (B/D).** No equivalent US table found this pass. The 75 mm M3 has a lower muzzle velocity
(619 vs 925 m/s), hence a curved trajectory and much larger sensitivity to range error. The
ballistic way to model this, which the code should take: dispersion σ ≈ 0.3 mil (75 mm M3) and
≈ 0.2–0.25 mil (KwK 42) per axis (D, typical for tank guns of the time, B&L ch. 4), and range-
estimation error by eye with σ ≈ 15–25 % of range (US post-war trials, e.g. Human Resources Research
Office range-estimation studies, 1950s: B; without a rangefinder, as all these tanks were). With
those, a 75 mm M61 first round at 1,000 m against a tank-sized target hits ≈ 35–50 %, a KwK 42 first
round ≈ 60–75 % (*derived* D). Bracketing: a second round after an observed miss (tracer, burst)
roughly doubles the chance (D; FM 17-12 drill "bracket and adjust").

**Combat (C).** The 1st Army / ORO sample shows most German gunfire kills of US tanks between ≈ 300
and 1,000 yd (275–915 m; ORO-T-117 / First Army Ordnance via secondary; *unverified*). Bocage
engagements were mostly < 400 m (Doubler; C). A crude fitting target: in the first engagement
of a 1944 tank duel at 500–900 m, the first shot fired hits in ≈ 1/3–1/2 of cases (D, consistent
with Jentz's warning and the ballistic estimate).

### 2.5 Rates of fire and time to fire

- **Sustained aimed rate:** 75 mm M3 ≈ 6–10 rounds/min (short rounds, loader standing; burst
  maximum ≈ 20/min; TM 9-759, B/D); KwK 40 ≈ 6–10/min; KwK 42 ≈ 5–8/min (long, heavy round);
  KwK 36 ≈ 5–8/min. Loader time per round ≈ 4–7 s 75 mm, 6–9 s 7.5 cm L/70 and 8.8 (D, from
  rate). Ready-rack depletion slows this sharply: a Sherman with 8–12 ready rounds then fetches
  from floor bins (D).
- **Detection-to-first-round time (D):** commander detects and designates (verbal interphone
  fire order, FM 17-12 fire command), gunner traverses (Sherman 24°/s powered), finds the target
  in a 3x sight, lays and fires: ≈ 6–10 s for a target already near the gun line, ≈ 10–20 s for a
  target well off the gun line or hard to see. Assault guns add the hull slew (≈ 5–10 s). A
  Panther with the engine idling may need 15–30 s for a 90° traverse. Speed of the first shot
  was decisive and widely remarked (Sherman crews' fast power traverse; C qualitative).
- **Firing on the move:** US tanks fired on the move with the stabiliser at short range; hit
  rates low (D). German doctrine fired from the halt. Model: firing on the move multiplies
  dispersion by ≈ 3–5 (D).

---

## 3. Infantry anti-tank weapons

| Weapon | Penetration (0°) | Effective range vs tank | Crew | Rate | Notes, grade |
|---|---|---|---|---|---|
| 2.36" Rocket launcher M1A1 / M9 (bazooka), rocket M6A1/M6A3 | ≈ 80–100 mm RHA (M6A3 ≈ 100; M6A1 ≈ 80–90) | 100–140 m (≈ 110–150 yd); max 640 m | 2 (gunner, loader) | 4–6 aimed rounds/min | Rocket 1.59 kg, ≈ 81–83 m/s. FM 23-30 (1944): "effective" 300 yd vs stationary vehicles, 200 yd moving (doctrinal, optimistic). Penetration A/B (Ordnance data), range B/C. 6 rockets carried by the team, more on vehicles. |
| Panzerfaust 30 (klein / großer) | 140 mm (klein) / 200 mm | 30 m | 1 | single-shot | 30 m/s; warhead 3 kg incl. 0.8 kg (klein 0.4) hollow charge. A (H.Dv.), B. In service from late 1943. |
| Panzerfaust 60 | 200 mm | 60 m (sight graduated 30/60/80) | 1 | single-shot | 45 m/s. From Sept 1944, the main late-1944 type. A/B. |
| Panzerschreck RPzB 54 (and 54/1) | 160–210 mm (sources differ; 160 at 0° most often given as service figure) | 150 m (54/1: 180) | 2 | 4–5 rounds/min | 88 mm rocket 3.25 kg, ≈ 110 m/s; shield on RPzB 54. A/B. |
| PIAT (British, optional) | ≈ 100 mm | ≈ 100 m (115 yd) vs tanks | 2 | 2–3 rounds/min | 1.36 kg bomb, ≈ 77 m/s. A/B. |
| US M9A1 AT rifle grenade | ≈ 50–100 mm (*unverified*; often given as ≈ 50 mm effective) | ≈ 100 m (practical ≈ 50) | 1 (M1 with M7 launcher) | 2–3/min | Disliked; weak. D. |
| German Gewehr-Panzergranate 30/40, Gross-Panzergranate 46/61 | 30–40 mm / 70–80 mm | ≈ 40–100 m | 1 | 2–3/min | Schießbecher on Kar 98k. B/D. |
| 57 mm Gun M1 (6-pdr) | M86 APC ≈ 69–73 mm at 30°, 500 yd; ≈ 60 at 1,000 yd (British APCBC 74/63; APDS 1944 ≈ 140/130 but scarce in US use) | ≈ 500–900 m | crew 10 (5–6 serve) | 10–15/min | 1.2 t, towed by 1½-t truck or halftrack; 823 m/s APC. A/B. Hunnicutt; FM 23-75. |
| 7.5 cm PaK 40 L/46 | Pzgr. 39 at 30°: ≈ 106 at 100 m, 96 at 500 m, 80–85 at 1,000 m (German criterion; MV 792 m/s, slightly above KwK 40) | ≈ 1,000–1,500 m (killed Shermans frontally to ≈ 1,500 m) | 6 | 10–15/min | 1.43 t; low (1.2 m) and hard to see. A/B (Jentz/Spielberger, *unverified* exact table). |
| Tellermine 42/43 | 5.5 kg TNT | — | — | — | Pressure ≈ 100–180 kg (fired by vehicles, not men). Breaks a track and 1–2 road wheels; sometimes the hull floor of light vehicles. A (charge), C (effect). |
| US M1A1 AT mine | 2.7 kg TNT | — | — | — | Pressure ≈ 230–360 kg (*unverified*). A/D. |

**Hit probability for rocket launchers (B/D).** No good US trial table found this pass. Low
velocity (80–110 m/s) means range-estimation error and crosswind dominate: a 15 % range error at
100 m drops a bazooka rocket ≈ 0.4–0.6 m (*derived* from flight time ≈ 1.2 s). Reasonable
first-shot hit probabilities against a stationary tank (side): ≈ 0.6–0.8 at 30–50 m, ≈ 0.3–0.5 at
100 m, ≈ 0.15 at 150 m; halve against a moving tank (D). Panzerfaust at ≤ 30 m: ≈ 0.6–0.8 when the
firer is not suppressed (D). Late-war British tests and German training literature put
Panzerfaust practical range at 30–40 m whatever the sight said (Gander, *Tank Destroyers*; C/D,
*unverified*).

**Hollow-charge effect.** A hollow charge either perforates with a narrow jet and spall, or
stops; when it perforates, crew casualties per perforation were higher than for AP shot in the
US First Army data (rockets 13 % of tank losses but 21 % of crew casualties; Dupuy; C). Schürzen
and sandbags on Shermans: little measured value against Panzerfaust (US trials 1945 found
sandbags useless; C/B *unverified*); field-added track links and logs were common.

---

## 4. Effects of a hit

### 4.1 Outcome tree (proposed for the model)

For each hit: (a) **non-perforation** (ricochet, shatter, stopped): crew shock, sometimes spall
from the inner face (cast armour, brittle 1944 German plate; D: ≈ 5–10 % of non-perforating
hits of large rounds cause inner spall), sights/periscopes/tracks/gun damage if the impact point
is on them. (b) **perforation:** behind-armour debris cone (half-angle ≈ 30–45° for AP shot;
narrower jet + spall for hollow charge; D, from post-war vulnerability methods, Ballistic Research
Lab), which hits crew slots and components along the shot line. Then per-component effects:
ammunition hit → fire/explosion with probability p_ammo; fuel hit → fire with p_fuel; engine →
mobility kill; gun/breech → firepower kill; crew hit → wounds by fragment model.

### 4.2 Rates for fitting

| Quantity | Value | Grade, source |
|---|---|---|
| Penetrating hits that set a Sherman (dry stowage, Normandy) on fire | 73 % of 45 examined tanks "brewed up"; almost every hit perforated | C, AFV School ORS (Sargeaunt) via Copp |
| Shermans burned, US First Army sample (mixed dry/wet) | 40 % of 898 losses burned | C, Dupuy pp. 80–81 |
| Burning share, dry vs wet stowage | dry ≈ 60–80 %, wet ≈ 10–15 % of penetrated tanks | C, ORO-T-117 as widely quoted (*unverified*) |
| Crew casualties per US tank lost | ≈ 1.0 killed + wounded (burning 1.28, not burning 0.78) of 4–5 crew | C, Dupuy (First Army, 898 tanks) |
| Crew casualties per British tank knocked out | ≈ 1.4 (AP shot); ≈ 38 % of crew casualties killed | C, WO 205/1165 via forum (*unverified*) |
| Crew casualties by position | "evenly distributed" (US, Dupuy fig. 50); commanders head-out over-represented in British data | C |
| Infantry AT rockets: share of losses vs share of crew casualties | 13 % vs 21 % | C, Dupuy |
| Hits needed to knock out a Panther | often survived 1–2 perforations; 38 % of 75 mm / 6-pdr hits on German tanks perforated | C, Copp (2ORS/AFV School) |
| German tanks found burnt | high (petrol engines, ammunition in sponsons); share not in hand | C gap |
| Mine hit | track/suspension damage in almost all; crew casualties rare (≈ 0.1–0.3 per mine hit) | C/D (ORO-T-117 has a "mine/tank exchange rate" table, *unverified*) |

So a working rule for the first model (D, to be fitted): a perforation of a Sherman kills the
tank as a fighting unit ≈ 90 % of the time (crew bail out), burns it ≈ 60–75 % (dry) or ≈ 15 %
(wet), and costs ≈ 1–1.5 crew casualties; a perforation of a Panther or Pz IV burns it
≈ 50–70 % (D), kills it as a fighting unit ≈ 70–80 % after one perforation (C, "survived 1–2").

### 4.3 Mobility kills

Tracks and running gear: a hit by any AP round on track or sprocket, an HE hit on the track
(75 mm HE breaks track in a fraction of hits, D ≈ 0.3), or a mine: immobilised, not killed.
Immobilised tanks fought on (Kommerscheidt: a Pz IV immobilised by P-47 bombs kept firing; C) but
crews often abandoned them under fire or at dusk. Bogging (mud, bocage banks, ditches) is a
frequent non-combat mobility loss: Singling's 105 mm assault gun bogged and was towed out (C).

### 4.4 Crew bail-out

- Crews bailed out after almost any perforation and often after a non-perforating hit that
  wounded someone or shook the tank (memoirs, ORS commentary on abandoned German tanks; C).
  Many German tanks in the Falaise and Seine pockets were abandoned intact or destroyed by their
  own crews (2ORS; one quoted figure: 171 of 223 vehicles examined for 8–31 August 1944, 76 %, but
  this is from a blog comment and covers all AFVs; *unverified*).
- Bail-out time ≈ 5–15 s for a well-drilled crew through hatches (D); the Sherman loader without
  a hatch (pre-1944) and the bow gunner whose hatch was blocked by the turret gun were slowest.
- Crews of knocked-out tanks became infantry and were often shot getting out (Singling: SP crew
  "bailed out and two were shot by basement men"; C). Model them as persons leaving the hull.
- Re-manning: rarely during a fight, but documented (Kommerscheidt: Panther crew "bailed out,
  re-entered, and missed with their first shot"; C).

---

## 5. Combat statistics for fitting (grade C)

### 5.1 Causes of tank losses

| Sample | AP gunfire (tanks + AT guns) | Infantry AT (rockets) | Mines | Artillery / mortar | Other | Source, notes |
|---|---|---|---|---|---|---|
| US tanks, ETO 1944 (2,065 losses with cause) | ≈ 51 % (1,051) | ≈ 13–15 % | ≈ 20 % (16.5 % in another quoting) | small | rest | ORO-T-117 as quoted (feldgrau and WoT forums; *unverified*) |
| US First Army, Jun 1944–Apr 1945 (759 write-offs) | ≈ 30 % (tanks + AT guns) | ≈ 10 % | ≈ 19 % | ≈ 29 % | rest | First Army Ordnance study via a 1999 *Citadel* article (*unverified*; the 29 % artillery share is out of line with other samples and may include unknown causes) |
| US First Army, 898 tanks | most | 13 % | — | — | — | Dupuy 1990 |
| British, NW Europe (sample size not in hand) | 46.2 % | 13.6 % | 18.2 % | 7.3 % + 1.8 % | 12.9 % | Post-war British survey via forum (*unverified*) |
| British Shermans, Normandy (45 examined) | 40/45 = 89 % (75 mm 77 %, 88 mm 18 % of damage) | — | — | — | — | AFV School ORS (Sargeaunt) via Copp |
| Dupuy cross-case average | AP 68.7 % of losses where cause known; artillery 12.8 % | | | | | dupuyinstitute.org, *Artillery effectiveness vs armor* (2018) |

**Panzerfaust share over time.** Small in Normandy (≈ 5–10 % of British and US losses; the
2ORS Normandy samples), rising to ≈ 30 %+ in the 1945 fighting in Germany (2ORS reports on 1945
operations as widely quoted; *unverified*, D for the exact shares). For a December 1944 battle use
≈ 10–20 %. This trend tracks the Panzerfaust 60's issue (autumn 1944) and close terrain (towns).

**German losses to the US Ninth Army (C):** of 8,190 German tanks counted to May 1945, 22 %
destroyed by air, 53 % by ground action, 25 % destroyed or abandoned by their own side; SP guns
similar (5,607: 18/53/29 %). Letter HQ Ninth Army to 12th Army Group, 4 June 1945,
https://www.lonesentry.com/blog/destruction-of-german-vehicles.html. Counts are inflated by
double-claiming (the letter says so).

### 5.2 Ranges

- German gunfire kills of US tanks: most often 300–1,000 yd (275–915 m) (First Army study via
  *Citadel*; *unverified*). Artillery-classified losses at 100–600 yd suggest misclassified
  direct fire.
- Normandy: AFV School ORS judged the Sherman 75 unlikely to destroy German armour beyond
  ≈ 455 m (500 yd) and the 17-pdr effective to ≈ 900 m (Copp; C/B).
- Bocage engagements mostly ≤ 200–400 m, field to field (Doubler; C). Panzerfaust and bazooka
  engagements ≤ 30–100 m (all sources).
- Singling (December, village + ridge): 75–200 yd inside the village, 800–1,400 yd from the north
  ridge (docs/03 V5; §6.1).

### 5.3 Hits per kill (C/D)

- Shermans: about one perforating hit; ≈ 1.2–1.5 hits per kill including non-perforating (C,
  Sargeaunt: "almost every hit penetrated").
- Panther: ≈ 2–3 hits per kill by 75 mm / 6-pdr; frontal hits mostly failed (C, Copp).
- Singling examples: US tanks took 3 AP (Farese, burned), 1 ricochet (Hauptman, loader killed),
  1 + 4 (Hayward, burned), 2 (Goble, burned on the first), 2 (Gray). Fitzgerald killed one Panther
  with one round at < 150 yd, another with two at ≈ 800 yd (§6.1; C).

### 5.4 Tanks and infantry

- **Tanks lost to infantry in close country:** US 747th Tank Battalion, July 1944 near Couvains:
  tanks knocked out by AT guns, Panzerfaust and Panzerschreck in the hedgerow lanes; conclusion
  that tanks could not advance along the lanes (AAR,
  https://eucmh.com/2023/07/02/747th-tank-battalion-aar-july-1944-france/; C). Bocage solution:
  tanks breach hedges (dozers, Culin cutters, demolitions) and move field to field with an
  infantry squad and engineers each (29th Division, 11 July 1944; Doubler; C).
- **Infantry casualties to tank fire:** no good rate found. US medical statistics (Beebe & DeBakey,
  *Battle Casualties*, 1952) put artillery/mortar at ≈ 60–70 % of infantry wounds and small arms
  ≈ 20–30 %, but do not separate tank guns and tank MGs (fold into "shell" and "bullet"). D gap.
  Qualitative (C): tanks with HE and MG are what make infantry give up a strongpoint (Singling:
  German infantry surrender after tanks close; US doctrine FM 17-36 1944).
- **Infantry protecting tanks:** riding infantry dismounts at first fire; tanks without close
  infantry lose to Panzerfaust in villages (C, qualitative, many AARs).

---

## 6. Candidate battles

### 6.1 First (fit): Singling, 6 December 1944

**Why:** one tank company + one weak armoured-infantry company, a village, documented by a
Third Army interview team within weeks, with names of each tank, who hit whom and how many
times (docs/03 V5). Source: *Small Unit Actions* (WD Historical Division, 1946), "Singling",
https://www.ibiblio.org/hyperwar/USA/USA-A-Small/USA-A-Small-4.html. Grade C, reliability high on
the US side; German strengths from US intelligence and POW interrogation (medium).

**Forces.**
- US Team B, Task Force Abrams (CCA, 4th Armored Division): Co. B, 37th Tank Battalion (Capt.
  J. H. Leach), 14 mediums (13 M4 75 mm — some may be 76 —, 1 M4 105 mm assault gun), three
  platoons and HQ; Co. B, 51st Armored Infantry Battalion (1Lt D. M. Belden), only 57 men (three
  platoons of ≈ 11–25), riding the tanks (half-tracks left behind in the mud). Support: 94th
  Armored FA Battalion (105 mm), the 37th's assault guns and mortars on Hill 356: 131 smoke rounds
  at 08:30, 107 HE at 10:15.
- German: I/111th Panzer-Grenadier Regiment (11th Panzer Division), 150–200 men, 8–10 LMG, 1 HMG,
  ≥ 5 81 mm mortars, three 20 mm flak, one towed 75 mm AT gun, ≥ 3 Panthers in or near the village,
  2 SP guns (assault guns or Jagdpanzer), further Panthers/tanks on the ridge north of town
  (≈ 1,200 yd), divisional and corps artillery (75–210 mm).

**Map sketch (text).**
```
                N
   north ridge (German tanks, 1,100-1,300 m from the main street)
        |   open valley, pillbox in the valley
   Welschoff farm (N)          rocket launcher ~800 yd W of the farm
   ===== main street (Achen W  <-- 800 m, S-curve, ~50 stone houses -->  E Bining/Bitche) =====
     [west end, never cleared]   church  square  No.39 fortress farm (3 ft concrete)
     walled gardens S of the street: 4 ft concrete walls, 6 ft at NW corner
   two Maginot pillboxes S of the main road (one domed, one MG outpost into the road)
        |   open fields and orchards, rising S
   US approach from the S/SE; dismount at a hedge S of town; Hill 356 (US support) further S
   start line ~3,000 yd (2.7 km) from Singling
```

**Timeline.** 08:30 smoke; 10:15 attack after HE preparation; tanks with riders cross the fields,
lead tank (Farese) hit by three AP rounds ≈ 75 yd from the houses and burns; the company gets into
the south and east parts of town; the 105 mm knocks a gap in a garden wall; infantry clear houses
with a bazooka team firing five rounds from an attic (last hits an SP, crew bails out); during
the afternoon German tanks from the west end and the north ridge knock out four more US mediums
(Hauptman by a ricochet, Hayward 1 + 4 hits, Goble 2, Gray of the relieving company 2); Fitzgerald
kills one Panther at < 150 yd with one round and a second at ≈ 800 yd with two; 12 Germans surrender
at the valley pillbox; a battalion artillery concentration of ≈ 5 min falls on the US; ≈ 14:00 a
relief team (C/8th Tank Bn, B/10th AIB) arrives; Abrams orders withdrawal; dusk: the tanks pull
back under covering fire, the infantry later after ≈ 3 h isolated.

**Outcome.** US 22 casualties (6 killed), 5 mediums lost (4 of Team B plus 1 of the relief), one
bogged and recovered. German: 56 prisoners, 2 Panthers destroyed (known), 1 SP crew driven out.
Village half taken, then given up; Singling taken 10 December.

**What a run should show ("reasonably possible"):**
- Outcome: US in the south/east of the village, no clearance of the west and north, in most runs;
  a clear US win (village cleared, German tanks gone) or a US rout before the houses both rare.
- US tank losses 2–8 of 14 (band), mostly to AP from German tanks/SP guns firing from the ridge
  and the west end at 100–1,300 m; few or none to Panzerfaust (the source mentions none; D: ≤ 1).
- German AFV losses 1–4; German prisoners 10–80 when US infantry and tanks reach the houses.
- US personnel casualties 10–40, of them tank crew ≈ 1 per tank lost (§4.2).
- Timing: contact to stalemate in ≈ 1–2 h; the fight lasts ≥ 4 h without either side giving way.
- Behaviour: riders dismount under first fire; tanks stay close to houses and walls; crews of hit
  tanks bail out; a Panther that is hit in the side by a 75 burns; frontal 75 mm hits on Panthers
  fail.

Requirements: village (houses with interiors, concrete walls), ridge line of sight, smoke,
artillery as fire missions (docs/09 3.6), tanks as platforms with crews, Panthers, SPs. This is
heavy; a reduced first version can keep only the village and the ridge tanks and treat the
artillery as scripted events.

### 6.2 Held out: Kommerscheidt, 4 November 1944 (afternoon German counterattack)

**Why:** a mirror case — US infantry with three Shermans and bazookas defending a village against
German tanks and infantry — documented from interviews in MacDonald & Mathews, *Three Battles:
Arnaville, Altuzzo, and Schmidt* (CMH, 1952), ch. "Action at Schmidt",
https://www.ibiblio.org/hyperwar/USA/USA-SS-Three/USA-SS-Three-III-3.html (and III-4 for 5 Nov).
Grade C, reliability medium-high on US side (the authors corrected interviews that claimed Tigers:
the tanks were Pz IVs and Panthers, footnote 17); German infantry strength unknown.

**Forces.** US: remnants of 1st and 3rd Battalions, 112th Infantry (28th Division) at Kommerscheidt:
Companies A and D, ≈ 200 reorganised men of the 3rd Battalion (Co. I ≈ 72, ≈ 26 of Co. L, two weak
Co. K platoons), three heavy MGs, 81 mm mortars without ammunition; three M4s of Co. A, 707th Tank
Battalion (Lt R. Fleig, Sgts Barton and Spooner); at least one bazooka team (Kudiak, Lealsy); P-47s
overhead 13:37–15:00; US artillery ≥ 462 rounds into the Kommerscheidt–Schmidt area 10:00–17:00.
German: ≥ 5 tanks (Pz IV and Panther; 16th Panzer Regiment of 116th Panzer Division) with a "small"
infantry force of the 1055th Regiment (89th Infantry Division); further direct fire from Schmidt.

**Map sketch (text).**
```
            N   Kall gorge and trail (the only US supply route), wooded
     US battalion CP in an orchard N of town; aid station in a cellar, N edge
     ===== Kommerscheidt: a few houses along an E-W street, on the lower slope =====
     US defences on both flanks of the village and S of the houses on the main street;
     houses on the road toward Schmidt unoccupied
     wooded draws on three sides; a draw curving toward the SE front (German approach)
            |  open slope rising SE ~ 1 km (*unverified* distance)
     Schmidt (German-held since the morning), on the ridge crest
```

**Timeline.** ≈ 14:00 at least five German tanks with infantry come out of the SE draw; Fleig's
three tanks, in a draw NW of town, engage: Fleig claims two, his companions a third; Fleig moves to
the left flank and duels a Panther at 200–300 yd (two HE hits without effect, Panther crew bails out
and re-enters, misses; Fleig switches to AP: first round cuts the Panther's gun, three more into the
left hull side, it burns, crew killed); on the SW trail a tank immobilised by P-47 bombs keeps firing
until Kudiak's single bazooka rocket sets it on fire; a second tank backs off; ≈ 16:00 the German
attack stops, having reached only the unoccupied southern houses.

**Outcome.** German ≥ 5 tanks knocked out (claims: Fleig 1 + 2, companions 1, bazooka 1; some
by air/artillery), unknown infantry losses; US keeps all three tanks, "numerous" infantry casualties
(no figure). Kommerscheidt held that day (lost on 7 November).

**What a run should show:** the US position holds in at least half the runs; German tank losses 1–6
of ≥ 5; US tank losses 0–3; at least some kills by flank shots at 200–600 m by the Shermans and by
bazooka at < 100 m; Shermans' frontal hits on Panthers fail; German tanks that reach the houses
without infantry suffer from bazookas; HE on a Panther does not kill it. Held out means: run it
with Singling's fitted parameters and judge with §1 of docs/12, no retuning first.

**Alternatives considered.** Villers-Bocage (13 June 1944): famous but squadron-to-regiment scale and
dominated by one Tiger and contested accounts. A 29th Division bocage tank–infantry–engineer attack
(11 July, Hill 192 / Couvains; Doubler; 747th Tk Bn AAR): good for behaviour (hedge breaching,
Panzerfaust in lanes) but no company-level account with counts found this pass; keep as a third
case. Singling's sequel at Bining (7 Dec) and Puffendorf (16 Nov 1944, 2nd Armored) are larger.

---

## 7. Data layout

File: `data/eras/1944/drafts/platforms.toml` (draft; the code agent wires it up). Principles:

1. **Coarse now, fine later.** A platform type can be used as one entity: its crew are capacities
   (`crew.slot` entries with role and whether the slot is required to move/shoot), its armour is
   read per face (`front`, `side`, `rear`, `top`, `floor`, `turret_front`, ...), its weapons fire
   from the hull origin. The same file carries positions so a later model can seat persons, trace
   rays to a hit point and look up the plate and components behind it.
2. **Hull frame** as §1: metres, x forward, y left, z up, origin on the ground at the centre of the
   hull footprint. Turret parts are given in the **turret frame** (origin on the turret ring centre
   at the ring plane, same axes when the turret faces forward) and the turret's ring position in the
   hull frame.
3. **Plates** are boxes (or slabs) with a face, thickness, obliquity, material, quality, and an
   extent in the hull frame (`x`, `y`, `z` ranges). A ray that enters a plate's extent from outside
   meets that plate. The coarse model reads only `face`, `thickness_mm`, `obliquity_deg`, `area_m2`.
4. **Components** (`ammo`, `fuel`, `engine`, `transmission`, `gun_breech`, `radio`, `track_left`, ...)
   are boxes in the hull or turret frame with a kill effect and probabilities (`p_fire_if_hit`,
   `p_explode_if_hit`), so catastrophic kills come from where the ammunition and fuel are.
5. **Crew slots** have role, seat position, eye offset (head in and head out), hatch, and the
   vision devices usable from the seat (each with mount, field of view, magnification).
6. **Weapon mounts** say where the gun is (frame and position), traverse and elevation limits and
   rates, sight, which slot fires and which loads, and the ammunition carried by type and where it
   is stowed.
7. **Ammunition** types carry mass, muzzle velocity, drag (for trajectories), a penetration table at
   0° on the US/UK 50 % criterion, the obliquity exponent, and HE filler for the frag model.
8. **Every value** is a Param: `{ value, unit, grade, source }` inline, or a bare value under a
   `[defaults.*]` entry that gives unit/grade/source for the whole list (the pack's style). Source
   keys refer to `[sources]` at the top.

Coarse-to-fine path: (a) platform = one entity with crew capacities and face armour; (b) hit point
in hull coordinates + face → plate; (c) behind-armour cone → components and crew slots; (d) crew as
persons in seats with their own senses through the listed vision devices.

---

## 8. Weak spots and open questions

- **ORO-T-117 and 2ORS were not read at the primary.** Cause-of-loss shares and burn rates are from
  quotations; the shares differ between samples (gunfire 30–51 %, artillery 7–29 %). Fetch the PDFs
  (DTIC ADA951850 for 2ORS) before fitting tight bands.
- **Hit probability:** German test/practice tables are verified only for the 8.8 cm; KwK 40/42 values
  are recalled. No US first-round table found; the ballistic route (dispersion + range error) is the
  recommendation, with range-estimation error the parameter to fit (D/T).
- **Infantry casualties caused by tanks** have no rate in hand.
- **Hand traverse times, bail-out times, detection-to-fire times** are D.
- **Panzerfaust and bazooka hit probabilities** are D; Panzerfaust share over time partly D.
- German 30° penetration tables use a different criterion; use B&L 0° for the model.
- Cast-armour and 1944 German plate quality factors: qualitative only.

## 9. Walls, going and fuel (sources for docs/14 §11-13)

- **Masonry against HE (grade C/D).** The US Army breaching formula P = R³ K C (FM 5-25
  *Explosives and Demolitions*, 1945; the same in FM 5-250 later): P lb TNT to breach a wall of
  thickness R ft; K material factor (earth 0.07; poor masonry, timber and earth construction
  0.23; ordinary masonry and concrete 0.35; dense concrete and first-class masonry 0.45, for
  breaching radii under ~5 ft; reinforced concrete higher); C tamping factor (≈ 3.5 untamped
  against the face). Values are as recalled, not checked against the manual's table: verify.
  How much of a shell's filling counts as a placed charge is not in hand (fuze delay and case
  matter): 0.5 is an estimate (D/T). The street-fighting accounts (FM 31-50 *Attack on a
  Fortified Position and Combat in Towns*, 1944) say tank and 105 mm fire "breach walls for
  entry" with several rounds on one spot, and that thick stone walls resist 75 mm HE: the law
  gives one 75 mm round per first hole in brick, 5 in a 0.4 m stone garden wall, 17 in a
  0.6 m stone house front.
- **Going (D).** Tanks "can knock down trees up to about 8 in. in diameter" (US tank field
  manuals, as commonly quoted; German practice similar); mature stands of 400-600 stems/ha;
  orchards planted 8-10 m apart. No trafficability trial data in hand (the post-war WES / NRMM
  vegetation override model uses stem diameter and spacing, the same description).
- **Fuel (A/B).** Capacities and road / cross-country ranges: Hunnicutt *Sherman* (M4A3,
  168 US gal, ~100 mi on roads); Jentz and Doyle & Jentz (Pz IV H 470 L, 210 / 130 km; StuG III
  G 310 L, 155 / 95 km; Panther 730 L, 200 / 100 km). Idling consumption is not in hand (D).
