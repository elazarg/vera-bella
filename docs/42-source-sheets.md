# 42. Source sheets for the mechanisms being built (2026-12-11, stream G, agent B2)

A general rule is only as good as the numbers it starts from. The mechanisms the expansion run
found missing (docs/27 §7; docs/35 §7; the culmination thread) are being built with numbers
graded D "until a source is found". Each section below is a data sheet for one of them: the
quantity, the values with their unit, the source with page and a quotation where the text was
reached, a grade, and the spread between sources; and at its head a table an engineer can use
without reading the sources again. §10 is the ledger sweep (docs/28 rows in state *suspect* or
*queued*, or graded D "not verified", "as recalled", "estimate").

**Method** (as docs/38 §1). Grades: A, a document of the time by a participant or the unit, or
an official trial report or technical manual of the time; B, an official history or a careful
secondary account (and peer-reviewed technical papers); C, a general secondary account; D, memory
or an estimate. Text in quotation marks was copied from the text at the URL or page given.
"As cited by X, not verified" marks a figure seen only second-hand (a citing page, a summary, a
search snippet). Paraphrase is marked as such. Part of the reading was delegated to research
sub-agents, one topic each, under the same standard; their quotations carry the URL they read.
No simulation was run and no model result was read for any number here.

**For the engineer.** Where a sheet gives a range, the middle of the range is the default and
the ends are the panel's sensitivity test; where it gives only a D, the number is no better than
what the pack has now, and the sheet says what source would settle it.

## Contents

1. Seeing through obscurants, by sensor (dust, fog, rain, smoke, haze; eye, image intensifier,
   active infrared, thermal; night)
2. Anti-tank guided missiles, 1973-1991
3. Crews not at their posts: times to man a vehicle or a gun
4. Wire and shells, 1915-1918 and 1944
5. Wounds and function
6. When attacks stop
7. Vehicles and ground: trench, step, ford, gradient; breakdowns
8. Gunnery by fire-control generation
9. The sound of movement and voices by night (docs/37)
10. The ledger sweep
11. Bows against armour (agent B3)
12. Single-shot breech-loaders and early repeaters, 1866-1880 (agent B3)
13. Movement on snow; cold (agent B3)
14. Small boats and opposed river crossings (agent B3)
15. Indirect fire at small scale (agent B3)
16. Trenches, dugouts and overhead cover (agent B3)
17. Barricades and improvised cover (agent B3)
18. Sources not reached before, tried again (agent B3)
19. Suppression by fire that does not hit (agent B4)
20. A position that gives itself up (agent B4)
21. Command passing on in action (agent B4)
22. Fire past and over one's own troops (agent B4)
23. Pursuit and the losses of a broken body (agent B4)
24. The care and evacuation of casualties at company scale and below (agent B5)
25. Ammunition in action: carried, spent, resupplied (agent B5)
26. Engineers' tasks as times and rates (agent B5)
27. Early firearms and their contemporaries, 1500-1700 (agent B5)
28. Hand-thrown missiles and the sling (agent B5)
29. Sights and ranging by riflemen under stress (agent B5)
30. Surprise: sentries, waking, the alarm, the challenge, recognition by day (agent O3)
31. Fire control in open order: named rates, the fire order, holding fire (agent I7)
32. Carrying an attack through: renewal, the immediate assault, the objective (agent I8)
33. A formed body under missiles it cannot answer: losses, time and what breaks it (agent N4)

Sheets 11-17 (agent B3, 2026-12-11) serve the encounters of docs/43; same method, same
blindness to the model.


## 1. Seeing through obscurants, by sensor

**For the mechanism** (docs/35 §7.1-7.2: a scenario visibility with a kind, extinction per channel,
ports with `channel = day | ii | ir_active | thermal`, smoke on the vehicle sight line). The 1991
record (docs/35 §9) gives the target this must meet: eye 400-600 m, thermal 1,500 m or more in the
26 February storm (IDA P-2770 p. 10).

### 1.1 The engineer's table: extinction sigma (per km) by obscurant and channel

Visible from the visibility by Koschmieder, sigma = 3.912 / V (V the distance at which a black
object on the horizon falls to 2 % contrast). A *reported* meteorological visibility (MOR) uses 5 %:
MOR = 2.996 / sigma, so V_Koschmieder = 1.306 x MOR.

| obscurant | visible 0.55 um | near-IR 0.8-1 um (ii, active IR) | thermal 8-12 um | grade |
|---|---|---|---|---|
| clear, 23 km | 0.17 | ~0.12 (D) | 0.16 (mostly water vapour; 15 C, 50 % RH) | A / D / B |
| haze, 5 km | 0.78 | ~0.55 (D) | 0.51 (27 C, 75 % RH) | A / D / B; FM 3-50: thermal "two- to four-fold" the range in haze (A) |
| thin fog, mist, 1-2 km | 2-4 | ~2-4 (D) | ~0.6-1.2 (D: ratio 0.3) | A / D / D |
| moderate (radiation) fog, V 450 m | 8.7 | ~8.7 (D) | 2.7 | B (ARL-MR-35) |
| dense (advection) fog, V 130 m | 30 | ~30 (D) | 33 | B (ARL-MR-35): thermal gains nothing in large-drop fog |
| rain, R mm/h | ~0.365 R^0.63 (D; ~1.6 at 10 mm/h) | as visible | as visible | ratio ~1 B; magnitude D |
| snow, I mm/h water | 2.5 I^0.53 | ~as visible (D) | 3.5 I^0.71 | B/C (Bisyarin 1971 as cited; dB/km / 4.343) |
| dust haze, V 2-5 km | 0.8-2 | ~0.8-2 (D) | 0.4-2 (ratio 0.5-1 by soil) | A (FM 3-50, qualitative) / D |
| blowing or heavy dust, V 1-2.5 km | 1.5-4 | 1.5-4 (D) | 1.3-4 (neutral) | B (ARL-MR-35, after Shirkey et al. 1987) |
| sandstorm, V 200-1,000 m | 4-20 | 4-20 (D) | 4-20 (ratio ~1) | ratio B; magnitude A (from V) |
| smoke haze (FM 3-50: a small vehicle identified at 50-150 m) | ~8-25 (D, converted) | ~8-25 | fog oil / HC ~0.1-2.5 (ratio 0.01-0.1, D) | A (definition) / D |
| smoke blanket (identified 0-50 m) | > 40 | > 40 | fog oil / HC ~0.4-4 (D) | A / D |
| WP / RP burst | > 40 | > 40 | opaque while hot (tens of seconds, D), then ratio ~0.1 | A (qualitative) / D |

**A caution for 1991 (to be faced, not hidden).** Laboratory and model data (ARL-MR-35, Shirkey
et al.) say heavy dust is *neutral*: thermal sees no farther than the eye in it. The 1991 record
says the eye 400-600 m and thermal 1,500 m+ in the same storm. The two reconcile through the
**contrast term**, not the extinction: a thermal sight sees a hot engine (Lute: "Virtually all of
them showed hot") against cool sand, an apparent temperature contrast far above the threshold,
while the eye's contrast of a sand-coloured tank in a bright sand haze starts low (SGR, below) and
falls to threshold at a shorter range; FM 3-50 adds that on dry soils "dust generally has less
effect on IR sensors than on visual sensors" (A). So the rule must carry both a per-channel
extinction and a per-channel target contrast; the 1991 numbers then come out of ratio ~0.4-0.7 for
dry dry-soil dust (D) and the contrast. FM 3-50's "These storms will usually effectively obscure all
observation and target acquisition devices" is the storm's core.

### 1.2 The unified form (with its sources)

- Transmission per channel c: tau_c(R) = exp(-sigma_c R), sigma_c = sigma_clear,c + sum over
  obscurants of sigma_vis,k x ratio_c,k; smoke: tau = exp(-alpha_c CL) (alpha in m2/g, CL the
  concentration-path in g/m2; Smoke Week XIV, ARL, DTIC ADA286473: the form only).
- **Eye and image intensifier** (contrast-limited): C(R) = C0 / [1 + SGR (e^(sigma R) - 1)]
  (Vollmerhausen and Jacobs, NVESD TTP metric 2004, eq. 8.41; SGR = 1 is Koschmieder). SGR (sky to
  ground ratio): desert clear 1.4, overcast 7; forest clear 5, overcast 25; "typical" 3 (V&J Table
  8.1, B). Seen when |C(R)| >= epsilon: 0.02 (Koschmieder; the WMO notes proposals "from 0.007 7 to
  0.06, or even 0.2"), 0.05 the meteorological basis. C0 for a tank: 0.3-0.5 (D; the Soviet night
  sights are specified for "target contrast against background is not less than 0.4", C).
- **Resolution gate** (all channels): N = f x M x H / R cycles across the critical dimension H (m;
  R in km so H/R is mrad); Johnson's N50: detection 1.0 +- 0.25, orientation 1.4 +- 0.35,
  recognition 4.0 +- 0.8, identification 6.4 +- 1.5 (Howe, *IR & EO Systems Handbook* vol. 4,
  1993, Table 2.4, from Johnson 1958; "Later field testing using FLIRs indicated that the N50 for
  identification was closer to 8 cycles than 6.4"). P(N) = (N/N50)^E / [1 + (N/N50)^E], E = 2.7 +
  0.7 N/N50 (Howe eqs. 2.24-2.25; "Predictions for recognition are thought to be accurate to ± 20%
  in range"). The NVESD TTP form uses V50 (e.g. recognising tank-truck-APC N50 3 = V50 8.1-14.5)
  and E = 1.51 + 0.24 N/V50 (V&J 2004 Table 6.2, eqs. 6.5-6.7; OCR-reconstructed coefficients).
- **Thermal**: the apparent difference dT_app = dT0 x tau_IR(R); f* where the sight's MRT(f*) =
  dT_app; N = f* H / R; P from the same curve (Howe §2.5.2, steps 1-4). **Calibration anchor**:
  a first-generation common-module FLIR (the TOW night sight) on an M60's front (3.6 x 3.2 m, dT0
  1.25 C, NETD 0.17 C): 50 % recognition (N50 4) at about 3.8 km in a "good" atmosphere (0.16 /km)
  and 3.1 km in a "poor" one (0.51 /km); detection still at 6 km (Howe §2.5; "the poor atmosphere
  results in approximately 3.1 km and the good atmosphere about 3.8 km", B). The M1A1's TIS is of
  that family (D). A running tank's dT0: well above 1.25 C on the engine deck and exhaust (D; the
  NTEC thermal-target report: "the highest temperatures occur in the area where the tank engine is
  located").
- **Active IR**: the beam goes out and back (tau^2) and is capped at the rated range; a lamp in use
  is seen by any enemy IR or ii viewer far beyond its own range.

### 1.3 Night devices and the eye by night

| device or case | range | source | grade |
|---|---|---|---|
| T-55, T-62 gunner's IR searchlight | "All T-55s mount an infrared gunner's searchlight above and to the right of the main gun"; T-62 also "A smaller IR searchlight ... on the commander's cupola" | FM 100-2-3 (1991) | A |
| Soviet IR night sight, tank target (T-64 family, as proxy) | 800 m: "Even with the IR searchlight, visibility decreases to 800 meters when the night sight is used." | FM 100-2-3 (1991), T-64 | A |
| gunner's IR sight with L-2G lamp (TPN-1 family) | >= 800 m active, >= 1,300 m passive (later TPN-1M-49-23) | Army-Guide (Russian specification) | C |
| commander's TKN-1 class with OU-3K lamp | 300-400 m | Army-Guide (TKN-1SM); a dealer's 300-400 m | C |
| T-62 night firing (1K13 retrofit, not 1973) | 850-1,300 m | FAS T-62 page | C |
| AN/VSS-1 xenon searchlight, seen by the enemy | pink filter glow 800-1,000 m; IR (black) filter 100 m | TM 11-5855-250-12&P: "The pink filter emits a glow which may be visible from 800 to 1000 meters." | A |
| US sniperscope (active IR) | "over 115 meters on a dark night" | FM 21-75 (1962) §101 | A |
| starlight scope (passive ii, AN/PVS-2 era) | "Dependent on ambient light level" (TC 23-11); AN/PVS-4: "400 to 600 meters (for man targets) in starlight and moonlight"; PVS-2 ~300 m starlight, 400 m moonlight (D) | TC 23-11; Army Intelligence IS3004B | A / B-C / D |
| illuminance | full moon 0.05-0.3 lux; quarter moon 0.01; clear moonless 0.002; overcast moonless 0.0001 | Wikipedia "Lux" (Kyba et al. 2017; Schlyter) | C |
| dark adaptation | "about 30 minutes" (1962); "about an hour" (1944) | FM 21-75 (1962) §33; FM 21-75 (1944) §13 | A |
| rifle at night | "effective range of 30 to 50 yards at night" (white tape on the barrel) | FM 21-75 (1944) §169 | A |
| a man or vehicle seen by the eye under moon or stars | no table in FM 21-75 (1944, 1962, 1984); proposal: a standing man 100-200 m full moon, 50-100 quarter moon, 20-50 starlight, < 20 overcast; a vehicle 2-3 times (D) | — | D |

**Other figures found.** The international visibility code (classes 0-9) was **not** found in a
source (values from memory only: not given here). WMO defines the duststorm without a number ("An
ensemble of particles of dust or sand energetically lifted to great heights by a strong and turbulent
wind", Cloud Atlas, A); ICAO's light / moderate / heavy dust storm < 3,000 / < 1,500 / < 500 m with
gusts >= 20 / 30 / 40 kt is as cited, not verified. Rain: "the extinctions of 0.63, 3.5, and 10.6
micrometers are all identical" (Winchester and Gimmestad, TACOM TR 12685, 1982, reviewing Chu and
Hogg 1960: B). Fog: "the ratio of the infrared extinction to the visible extinction is very
sensitive to particle size" (same). WP: "the most effective smoke agent to defeat thermal imagery
systems"; fog oil against far-IR "Attenuation Only" (FM 3-50, 1990, Table 1 and App. G: A). The
1991 M1: "Engagement ranges approaching 4000 meters were successfully demonstrated during
Operation Desert Storm"; "On average, an Abrams outranged an Iraqi tank by about 1,000 meters"
(FAS M1 page, C).

**Sources.** WMO-No. 8 (CIMO Guide) ch. 9, prelim. 2018 ed. (A); Williams, *Infrared Transmission
and Path Radiance through Dust and Fog*, ARL-MR-35 (1993), DTIC ADA265825 (B); Winchester and
Gimmestad, *Propagation of Visible and Infrared Radiation by Fog, Rain, and Snow*, TACOM TR 12685
(1982), DTIC ADA126062 (B); Howe, "Electro-Optical Imaging System Performance Prediction", *IR & EO
Systems Handbook* vol. 4 (SPIE/ERIM 1993), DTIC ADA364024 (B); Vollmerhausen and Jacobs, *The
Targeting Task Performance (TTP) Metric*, NVESD AMSEL-NV-TR-230 (2004), DTIC ADA422493 (B); FM 3-50
*Smoke Operations* (1990) (A); FM 100-2-3 (1991) (A/B); FM 21-75 (1944, 1962) (A); all read as
archive.org OCR copies. **Not reached:** smoke mass extinction coefficients in text (the m2/g
values are in figures only; memory values not given); official M1A1 TIS or Bradley ISU
detection/recognition/identification ranges; the 1973 TPN-1-22-11 rating in a primary source;
FM 7-93 App. K (lights seen at night).

## 2. Anti-tank guided missiles, 1973-1991

**For the mechanism** (docs/35 §7.4: a mount kind `guided`: flight speed, min and max range, the
gunner tracking until impact, his exposure, suppression breaking the guidance). **Two corrections
to what is commonly said**: the Sagger takes 25-27 s to 3,000 m (12.5 s is the time to 1,500 m); and
the "~25 %" figure for 1973 is the Sagger's share of Israeli tank losses in a sample (6.7-24.3 %),
not a hit rate: tanks and guns did 70-90 % of the killing.

### 2.1 The engineer's table

| missile | v mean m/s | r min m | r max m | flight to r max s | guidance | penetration mm (0 deg) | P(hit) trial / combat | grade |
|---|---:|---:|---:|---:|---|---|---|---|
| 9M14 Malyutka / AT-3 Sagger (BMP-1 rail: 1 + 4 carried; 9K11 man-pack) | 115-120 | 500 (captured 500-800 m out) | 3,000 | 25-27 (12.5 to 1,500 m) | MCLOS, wire, joystick: gunner watches missile and target | 400-406 (9M14M ~460, C) | > 80 % hit, > 60 % kill on an exposed M60A1 at 1-3 km (trial, A); 31 % kill against hull-down at 1,500 m; falls off "rapidly" under 1 km; in combat a few % a missile (D, derived) | A / D |
| 9K111 Fagot / AT-4 Spigot | 182-186 | 70-75 | 2,000 (9M111M 2,500) | 11 (~13.4) | SACLOS, wire | 500-600 (US estimate) | 90 % ("should be", A estimate) | A |
| BGM-71A TOW | ~200 | 65 | 3,000 | ~15 | SACLOS, wire | >= ~610 (derived, D; C range 430-760) | 0.88 beyond 500 m, insensitive to target speed to 20 mph (trial) | A / D |
| BGM-71C I-TOW | 183 | 65 | 3,750 | ~20 (20.5) | SACLOS, wire | ~600 (C, not verified) | as TOW | A / C |
| BGM-71D TOW-2 (M2A2/M3A2, two tubes) | 183 | 65 | 3,750 | ~20 | SACLOS, wire | 800-900+ (C) | 1,426 TOW fired by the Army in Desert Storm; kills at 800-3,700 m; no hit count | A / C |
| MILAN 1 | 160 | 25-400 (disputed) | 2,000 | 12.5 | SACLOS, wire | 352 | — | C |
| HOT 1 | 230-240 | 75 | 4,000 | ~17 | SACLOS, wire | ~800 | — | C |

**Firing cycle and exposure.** Sagger: "Successive missiles can be fired and tracked within five
seconds of the previous missile's impact" (cycle = flight + 5 s); the gunner may sit "Up to 15
METERS away from a suitcase SAGGER Launcher; or ... Up to 80 METERS away from a BRDM Launcher"
(TRADOC Bulletin 2 pp. 8-10, A): return fire at the launch flash misses the gunner. Man-pack team
of 3: four missiles set up in 12-15 min, one in about 5 (TB2 p. 10). TOW: "A 1. 5-second delay
normally occurs" after the trigger (FM 23-34 p. 4-12); the gunner "keeps tracking the target until
the missile impacts", and the Bradley "must remain in a stationary position" (GAO/NSIAD-92-94 p.
17); line-of-sight height matters (20 in: missile survival 0.61 at 1,000-3,750 m; 30 in: 0.93;
FM 23-34 Fig. G-1); standard: "THE GUNNER MUST HIT THE TARGET WITHIN 30 SECONDS AFTER THE TARGET IS
EXPOSED" (FM 23-34). Reload of the Bradley's TOW from defilade; time not found.

**What suppresses the gunner** (all A, qualitative; **no measured curve of P(hit) under fire was
found**). "if they fired at the point of launch, they could distract the missile controller and
cause the missile to go astray" (CIA, *The 1973 Arab-Israeli War*, SR IR 75-16, p. 16); "To be
able to distract a SAGGER gunner while his missile is in flight you have to fire within 5-10
seconds" (TB2 p. 26); suppression is to "cause him to overcorrect and thereby lose control of the
missile" (p. 23); the target's "violent turn to the right or left at the last few seconds of
missile flight" (p. 25); "one tank in the platoon is designated to be on "SAGGER WATCH."" (p. 23);
about 70 % of commanders could see the missile in flight, the launch almost never (p. 13, as
paraphrased); artillery and infantry fire on likely sites "significantly reduced" its effect (p.
21); HC smoke lasts 5-6 min, WP 1-1.5 min; no Soviet ATGM night sight (p. 29). A SACLOS gunner
still needs a steady final 2-4 s (Yugoslav 9K111 manual §412). For the model (D from these):
a gunner who takes fire (a near miss he perceives) in the last ~5-10 s of flight loses the missile
with a high chance for MCLOS, lower for SACLOS.

### 2.2 Quotations

| quantity | source | quotation | grade |
|---|---|---|---|
| Sagger flight | FM 100-2-3 (1991), AT-3 | "The missile has a very long flight time to the target: 12.5 seconds to 1,500 meters, and 25 seconds to 3,000 meters." | A |
| Sagger table | TRADOC Bulletin 2, *Soviet ATGMs: Capabilities and Countermeasures* (1975), DTIC ADA392783, p. 5 | "Average Velocity (m/sec) ... 120"; "Time of Flight (sec) to Max Range ... 27"; "Armor Penetration (in @ 0 Deg) ... 16" | A (Missile Command exploitation tests) |
| Sagger MCLOS | FM 100-2-3 | "the operator must observe both missile and target and guide the one towards the other"; "this requires extensive training and constant practice." | A |
| Sagger kill, trial | TB2 p. 12 | "The probability of a first round kill against a stationary, fully exposed M60A1 tank at ranges from 1000 to 3000 meters is over 60%."; "At 1500 meters it is only half as effective (31%) against tanks in hull defilade"; "At close ranges its effectiveness falls off rapidly." | A |
| Sagger hit, skilled operator | TRADOC Bulletin 1 (1975), DTIC ADA392784, p. 11 | "hit probabilities for a skilled operator are better than 80%" | A |
| 1973 firings | WSEG Report 249 (Oct 1974) p. 9 (CIA reading room copy) | "The Israelis estimate that 6,000 to 8,000 SAGGERs were fired by Arab infantry during the war." | A/B |
| 1973 share of losses | WSEG p. 10; p. 6 | "Thus, the sample includes from 8 to 29 IDF tanks (from 6.7 to 24.3 percent) killed by SAGGERs."; "Arab tanks and antitank guns caused about 70 to 90 percent of the Israeli losses" | A/B |
| 1973 tanks by tanks | CIA SR IR 75-16 | "at least 75 percent of the Israeli tanks destroyed during the war were hit by enemy tanks." | A/B |
| Spigot | FM 100-2-3 | "Missile speed is estimated at 185 meters per second, with a maximum flight time of 11 seconds."; penetration "500 to 600 millimeters"; "Probability of first-round hit should be at least the same as for the semiautomatic AT-3c/SAGGERC; that is, 90 percent." | A (estimates) |
| TOW flight | GAO/NSIAD-92-94 p. 17 | "At its maximum range of 3,750 meters, the TOW takes about 20 seconds to hit its target."; "Crews reported destroying tanks at ranges from 800 to 3,700 meters." | A/B |
| TOW range | FM 23-34 (1994) p. 1-1 | "The ITOW missile can destroy targets at a minimum range of 65 meters" | A |
| TOW accuracy | TB1 p. 23 | "significantly higher accuracy (.88), at all ranges greater than 500 meters" | A |
| TOW fired, 1991 | GAO/NSIAD-91-320BR Table I.1 p. 17 | "TOW ... 1,426" | A |
| range against field | HEL TN 5-91 (1991) | "hit probabilities were substantially reduced during NTC conditions as compared with range conditions." | A |

Timeline of a TOW (aircav.com, C, consistent with GAO and FM 23-34's 1.6 s motor burn): 2.0 s to
500 m, 3.9 s to 1,000 m, 8.6 s to 2,000 m, 14.8 s to 3,000 m, 20.5 s to 3,750 m. At 73 Easting the
BMP-1s carried no missiles ("not observed on the Iraqi BMPs ... although the rails for the weapons
frequently were present", IDA P-2770 p. 8; docs/35 §9) and the three troops fired 80 TOW.

**Not reached:** TB2's P(kill)-range curve and FM 23-34's time-of-flight figures (images); Herzog,
Rabinovich, Dupuy's *Elusive Victory*, Zaloga's Sagger title; primary MILAN and HOT data; primary
penetration of 9M14P, I-TOW, TOW-2; a measured gunner-under-fire trial.

## 3. Crews not at their posts: times to man a vehicle or a gun

**For the mechanism** (docs/35 §7.5: crew placed as men on foot beside the vehicle, an order to man
it on the alarm). Few phase times exist in any manual reached; the strongest numbers are a
whole-unit delay at 73 Easting and the engagement times of a crew already aboard.

### 3.1 The engineer's table

| phase | value | grade | source |
|---|---|---|---|
| the alarm | crews under air threat took the first shots for an air raid and stayed under cover until "the attack's nature became clear" | B | Biddle 1996 n. 74; Lute in IDA D-1110 pdf 115 (A): "they thought they were under air attack" |
| whole unit: first contact to first return fire, surprised crews in shelters | ~18 min (Ghost Troop's sector) | B | Biddle 1996 n. 74, citing Krause p. 16 (Biddle's text checked) |
| run to the vehicle | no figure; shelters "adjacent" / "nearby": take 10-50 m at the sprint the kernel already has (3-5 m/s) | D (distance), A (that they were adjacent) | Lute, IDA D-1110 pdf 114; Biddle n. 74 |
| mount (climb in, hatches) | no manual time found; 10-20 s for a crew of 3-4 | D | FM 17-76 para 8 gives the sequence only ("PREPARE TO MOUNT", "MOUNT", "Close battery master switches", "Turn on radio") |
| power up: valve radio | 30 s (US 1943); about 1 min (Soviet 1948) | A | FM 17-69 (1943): "(Allow 30 seconds for tubes to warm on receiver and interphone amplifier.)"; T-34-85 manual (GBTU 1948) pt 3: "подождать около минуты, пока прогреются лампы приемника" |
| engine, warm diesel | not found as a number (starter cranking <= 15 s an attempt in US tracked-vehicle TMs: as cited, not verified) | C | |
| engine, cold diesel | V-2: start, then 3 min at 1,000-1,200 rpm before moving off (winter, after a hot-water fill); V-92 at 0 to -20 C: 30-40 min with the heater | A / C | T-34 manual pt 1 (OCR damaged in part); www1.ru, 2 Feb 2025 (Russian MoD press, C) |
| engine, AGT-1500 (M1) | not found ("fast starting" only) | C | Honeywell |
| aboard and ready to first main-gun round | 35 s (moving tank target) to 45 s (stationary or AT target), from the command to halt; coax 55 s; range-card target 1 min 30 s | A | FM 17-12 *Tank Gunnery* (Apr 1961) pp. 312-313: "The exercise must be completed within 35 seconds. Time starts on the command to halt the tank."; ranging with a trained operator "5 seconds or less" (para 80) |
| anti-tank gun into action, detachment at the gun | 14 s (a 2-pdr record; the earlier record 17 s) | C | Calgary Highlanders regimental site, uncited |
| alerted crews, alarm to battalion ready | under 5 min (barrage 13:55, ready "before 14:00", crews already waiting for a 14:00 orders group) | C | Wikipedia "Valley of Tears", citing Asher and Hammel, *Duel for the Golan*, pp. 81, 85 (not verified) |

**Reading for the model.** Two distinct delays: (1) recognising that it is a ground attack (minutes:
the 18 min of Ghost's sector includes it; the Iraqis read the first fire as air attack), and (2)
the physical manning (tens of seconds to a few minutes: run, mount, power, warm). A full
crew-away rule needs both: an alarm that is not the first shot but the first *recognised* ground
threat (a tank seen or a round from the ground), then 30-90 s to fire (D, from the phases above).
Biddle n. 74 adds: "by the time the remounting crews could get their weapons into action still more
had been lost", and "Properly-manned defending vehicles would ordinarily return hostile fire
immediately". Manning in peacetime and under air threat (Biddle n. 80-81, B): "only a few on-watch
vehicles were fully manned, while others would have been empty or manned by skeleton crews". No
source gives the share (docs/35 §9).

**Villers-Bocage, 13 June 1944** (C; the B sources only as cited by Wikipedia): A Squadron 4 CLY
"moved into hull down positions", the Rifle Brigade's carriers "pulled over nose-to-tail" and the
riflemen dismounted; the officers were at an orders group (Milner, as cited by Marie 2004 p. 126);
"In less than 15 minutes, 13 to 14 tanks, two anti-tank guns and 13 to 15 transport vehicles had
been destroyed" (Forty 2004 p. 66, as cited). No count of tanks hit unmanned.

**Not reached:** the M1 and T-72 operator manuals (start, turret power without the engine);
Soviet crew norms (*normativy*); 1980s US studies of Soviet tank crew training; British gun-drill
pamphlets ("action front" times); German "in Stellung" times; Kahalani; Asher. DTIC did not resolve
from the sub-agent's host.

## 4. Wire and shells, 1915-1918 and 1944

**For the mechanism** (`[[shell_cut]] area_m2`, docs/20; the band of `drill-wire-shelling-1916`,
docs/38 §4.3). Three tables of the time give rates by area; converted to square metres of belt cut
per round they agree with one another. **No period source reached gives a rate for 18-pdr HE
before the No. 106 fuze: every source says it was close to useless.** The pack's 1.4 m2 a round
for "18-pdr HE" is the shrapnel rate.

### 4.1 The engineer's table (m2 of belt made passable per round)

| munition | area_m2 a round | grade | source |
|---|---|---|---|
| 18-pdr shrapnel, 1,800-2,400 yd | 1.4 (1.0-1.7) | A | Artillery notes June 1916 (Monash papers, AWM RCDIG0000613): 5-6 rounds a yard for 10 yd of depth; *Artillery in Offensive Operations* (SS 139, Jan 1917) App. IV p. 51: 7 1/2 rounds + 5 % HE a yard for the gun's 50 % zone |
| 18-pdr shrapnel beyond 3,200 yd | "much larger expenditure"; "little, if any, effect" beyond | A- | June 1916 notes |
| 18-pdr HE before the No. 106 (graze or delay) | 0-0.2 | D (from "practically no effect") | June 1916 notes; *History of the Ministry of Munitions* X pt II p. 5 |
| 18-pdr / 4.5-in / 6-in HE with the No. 106, 1917-18 | ~1 (the French 75 instantaneous rate as proxy) | D | no British rate found; qualitative: "results in wire-cutting were excellent" (Ministry of Munitions X pt II p. 55) |
| French 75 HE, instantaneous fuze, 2,500 / 3,000 / 4,000 m | 1.25 / 1.07 / 0.94 | A | *General Notes on the Use of Artillery* (French, trans. AWC Doc. 696, Nov 1917) App. II Table I p. 42: 600 / 700 / 800 shells for a 25 m breach through 30 m |
| French 75 HE, instantaneous, 5,000 / 7,000 m | 0.75 / 0.63 | A | same: 1,000 / 1,200 shells |
| French 75 HE as taught to the AEF, <= 4,000 m | 1.0-1.25 | A | *Field Artillery Notes No. 8* (AWC, Jan 1918) pp. 56-58: 500-600 rounds for 25 m depth, 900 for 50 m, gap 20-25 m |
| 2-in trench mortar, No. 107 instantaneous, barbed wire | 8.4 | A | SS 139 App. IV p. 51: "1 round per 10 square yards of barbed wire" |
| 2-in trench mortar, loose wire | 5.0 | A | same: "1 round per 6 square yards of loose wire" |
| French 58 mm No. 2 / Van Deuren, small / large bomb | 6 / 10 | A | *General Notes* Table I: 200 small or 120 large bombs for a 40 m breach through 30 m |
| French 155 howitzer HE, 2,000-4,000 m | 2.1-5.0 | A | same: "150 A and 300 D, at 2,000 meters" ... (A and D not defined in the table) |
| 1944, 75 mm and 105 mm HE, quick fuze | no rate; the 1917 French 75 instantaneous figure is the nearest (0.6-1.25) | D (carried over) | FM 6-40 (1945) par. 18: "The wire cutting effectiveness of shell is poor. The employment of artillery fire to breach wire requires extravagant use of ammunition." (A, no figure); FM 5-15 and FM 6-20 (1944): none |

Gap widths of the time: 25 m (French 75, 155), 40 m (58 mm), 20-25 m (AEF 1918), "two of these
gaps every 100 yards" (FA Notes 8); "at least 25 meters wide ... spaced at less than 100-meter
intervals" (*General Notes* p. 16). Depth beyond 30 m: "use 400 additional rounds for every 30
linear meters increase in depth" (75 mm, footnote 5). Unseen wire: "these numbers must be
considerably increased" (FA Notes 8). Chevaux de frise: "always use the retarded-action fuse".

### 4.2 Quotations on HE before the 106 fuze

- June 1916 notes (A-, "not official"): "Experiments with H.E., whether burst on graze or with No.
  100 delay action fuse, have given practically no effect"; "10 or 15 per cent H.E. mixed with the
  shrapnel is sometimes useful for dispersing the posts and the wire when cut"; "On hard ground
  percussion shrapnel is very effective"; "Trench mortars should also take part in wire cutting;
  the 2" is particularly useful."
- *History of the Ministry of Munitions* X pt II (B): p. 5, "Compared with the French 75-mm. H.E.
  which gave instantaneous effect on graze or burst very soon after ricochet, the British 18-pdr.
  H.E. shell that buried themselves on graze or burst from 10 to 15 ft. in the air after ricochet
  were comparatively valueless for wire-cutting"; p. 6 (GHQ, 19 April 1916), "The assumption that
  H.E. was as effective for wire-cutting as shrapnel, which had been the basis of the 50 per cent.
  demand, had been proved wrong"; p. 4 (Du Cane, 18 Jan 1916), the French planned "more than double
  the number of shells calculated by the British to be necessary for a similar task. This was
  because the British used shrapnel for wire-cutting".
- SS 139 (Jan 1917) p. 25 (A): "The provision of instantaneous and nondelay fuses for howitzers
  introduces an entirely new factor into the wire-cutting problem".
- Official History 1916 vol. 1 (B): p. 303, 18-pdrs "expended as much as 400-500 shells per gun
  every 24 hours on wire-cutting and night firing"; p. 433 n., the 29th Division's battery
  commanders "could not manage the difficult task of cutting wire with shrapnel."
- Messines orders, May 1917 (A): "wire on the front of the Sixth Corps was successfully cut by
  18-pounders with H. E. up to a range of 4,000 yards" (the fuze not named in the sentence).

**For the 1916 drill band (docs/38 §4.3, bands-proposed.toml).** B1's proposal stands and is now
quantified. 600 rounds of 18-pdr HE on graze before the 106 fuze, at 0-0.2 m2 a round, clear at
most ~120 m2: about one lane through a 10 yd belt, so a band of 0-1 lanes rather than B1's 0-10
(either is consistent with "practically no effect"). If the drill fires shrapnel instead: 600 x
1.4 m2 = 840 m2, i.e. ~92 m of front through a 10 yd (9.1 m) belt, nearly the whole 100 m; with
lanes 3-6 m wide that is 15-30 lanes, which the present 15-60 band covers only at its low end.
What a "lane" is in the drill (its width) decides the band; the source gives area, not lanes.

**Not reached:** SS 98/5 itself (May/June 1916); any British rate for the No. 106 fuze; SS 139/1-4;
Farndale, Bidwell and Graham, Prior and Wilson; the French *Instruction sur la destruction des
réseaux* (Gallica refused); German Minenwerfer rates; US Engineer Board wire tests 1943-44.
## 5. Wounds and function

**For the mechanism**: what a hit does to what a man can still do (fight in place, walk to the rear,
lie helpless, die), by region and agent, and how fast. docs/17 has the regions and the killed/hit
shares (rb-effects; ledger S11). No source gives the four-way split by region and agent measured in
action: it is assembled from four sources, and the split between "fights on" and "walks back" is
grade D in every cell (the sources say a man *could* fight; not that he did).

### 5.1 The engineer's table (shares of men hit once; each row sums to 1)

"Fights on" = can use a weapon in place (the Oughterson / Kokinakis-Sperrazza defence criterion);
"walks" = walks to the rear unaided and does not fight; "litter" = alive and cannot walk;
"dies" = within about an hour. The *dies* column is B (from B&D T69, T83 and the Bougainville
autopsies); *litter* uses the British CCS "severe" share as a stand-in on the trunk and legs (B as
a figure, D as litter); the split of the rest is D.

| region | agent | fights on | walks | litter | dies <= 1 h |
|---|---|---:|---:|---:|---:|
| head (skull) | bullet | 0.10 | 0.15 | 0.15 | 0.60 |
| face, neck | bullet | 0.25 | 0.30 | 0.15 | 0.30 |
| thorax | bullet | 0.10 | 0.20 | 0.30 | 0.40 |
| abdomen | bullet | 0.05 | 0.10 | 0.45 | 0.40 |
| upper limb | bullet | 0.55 | 0.35 | 0.06 | 0.04 |
| lower limb | bullet | 0.35 defending / 0.10 attacking | 0.20 | 0.40 | 0.05 |
| head (skull) | fragment | 0.35 | 0.30 | 0.10 | 0.25 |
| face, neck | fragment | 0.40 | 0.35 | 0.10 | 0.15 |
| thorax | fragment | 0.25 | 0.25 | 0.30 | 0.20 |
| abdomen | fragment | 0.10 | 0.15 | 0.50 | 0.25 |
| upper limb | fragment | 0.65 | 0.30 | 0.04 | 0.01 |
| lower limb | fragment | 0.40 defending / 0.15 attacking | 0.25 | 0.33 | 0.02 |

Checks the table must meet (each B): at Bougainville, dead plus "lost to combat" per man hit
(light cases excluded) rifle 0.52, MG 0.76, artillery 0.30, mortar 0.25, grenade 0.19 (WB T84); with
the 23 % of light cases put back, about 0.40 / 0.58 / 0.23 / 0.19 / 0.14 (derived). British CCS
arrivals 42-49 % lying (M&S); the planning split at the front 30 % walking, 70 % sitting or lying.

**Time constants.** Death at once (seconds) for 0.65 of the dead (68 of 104 autopsies; rifle above
two-thirds, mortar just over a half). A man hit by a bullet stops what he is doing and goes down at
once; about 90 % of men hit by blast or fragments fall and "frequently remained lying there for
some minutes" (CW). Incapacitation onset: a leg or spine deficit is complete at 30 s and does not
change; a trunk wound's incapacitation grows between 5 and 30 min and again to 12 h (bleeding): for
a light flechette, complete incapacitation of the whole body roughly doubles from 5 min to 12 h (K&S
Table VIII, A). For the engine (D from these): onset time constant 10-30 min for the trunk, 0 s for a
limb fracture; a man who fights on with a limb wound can go on for hours (Oughterson's criterion:
"a number of hours"), with a trunk wound tens of minutes. Pick-up: median ~1.5 h to first care in
Korea (Reister T72, survivors); 5 h 55 min on average at the Rapido (WB p. 539-540).

**Function by limb (Kokinakis and Sperrazza, BRL 1269, 1965, Table III, A as an official report;
the values are a panel's judgement).** % disability by deficit, assault / defence:

| deficit | assault | defence |
|---|---:|---:|
| one leg weak | 50 | 25 |
| both legs weak | 75 | 25 |
| one leg lost | 100 | 50 |
| one arm weak | 50 | 25 |
| both arms weak | 75 | 50 |
| one arm lost | 75 | 75 |
| both arms lost | 100 | 100 |
| all four weak | 75 | 75 |

(Reserve and supply columns and the other groups in the sub-agent's notes; the defence task is
"approximately 10 to 20 feet" of movement, crawling enough; assault must run and "load, aim, and
fire a rifle". "A 75% probability of incapacitation means that there is a 100% probability that a
soldier will be unable to perform 75% of the tasks" (CW p. 74): a share of tasks, not a coin.)
This is the table a wound's effect on a man's fire and movement (N1's task) can read directly.

### 5.2 The sources and quotations

Sources (all through archive.org OCR texts; words split across a line rejoined):
**WB** Beyer (ed.), *Wound Ballistics* (Medical Department, US Army, 1962), DTIC ADA291697,
https://archive.org/stream/DTIC_ADA291697/DTIC_ADA291697_djvu.txt (B). **B&D** Beebe and DeBakey,
*Battle Casualties* (1952), https://www.generalstaff.org/BBOW/LOV-DUP/Battle_Casualties_Beebe-DeBakey.pdf
(B). **K&S** Kokinakis and Sperrazza, *Criteria for Incapacitating Soldiers with Fragments and
Flechettes*, BRL Report 1269 (Jan 1965), DTIC AD0359774 (A). **M&S** Mitchell and Smith, *Casualties
and Medical Statistics of the Great War* (1931), https://archive.org/details/casualties-medical-statistics-gw
(B). **CW** *Textbook of Military Medicine: Conventional Warfare* (1991) ch. 2 (B, citing the
Vietnam WDMET data). **Reister**, *Battle Casualties and Medical Statistics: U.S. Army Experience
in the Korean War* (1973) ch. 5 (B).

| quantity | value | source | quotation | grade |
|---|---|---|---|---|
| "Lost to combat" criterion | unconsciousness or paralysis; intrathoracic or intraperitoneal haemorrhage and shock; long-bone fracture, major vessel, amputation; extensive soft-tissue wound with shock | WB p. 336 (also B&D p. 162) | "An arbitrary criterion based on the seriousness of the wound seemed justified in order to determine whether a soldier will be able to continue in battle for a number of hours, if his life were at stake" | B (a clinical judgement, not observed) |
| Bougainville: lost to combat per man hit, by weapon (light cases excluded) | rifle 233/445 = 52.4 %; MG 114/151 = 75.5 %; artillery 59/194 = 30.4 %; mortar 170/693 = 24.5 %; grenade 42/224 = 18.8 % | WB Table 84, p. 337 | "Table 84.—Relative effect of weapons: Casualties lost to combat" | B |
| light cases left out of the tables | 547 of 2,335 = 23.4 % | WB pp. 311-312 | "Of these, 547 (23.4 percent) were lightly wounded and were returned to duty immediately from the battalion aid or collecting stations." | B |
| New Georgia-Burma: out of action at once per man hit | MG 55.5 %; rifle 38.3 %; artillery 36.4 %; mortar 24.2 %; grenade 17.3 % (small n: 33-119 a weapon) | WB Table 47, p. 268 | "This includes men who could not have fought during any period before evacuation or death, their injuries putting them immediately out of action." | B |
| men who held on badly wounded | anecdote; and a questionnaire on fighting on "was found to be misleading" (men went for treatment when they could) | WB p. 333 | "there were numerous instances of soldiers who were severely wounded and yet who continued to hold their position in the line until relieved" | B |
| behaviour on being hit, bullets | stop, most fall and lie | CW ch. 2 p. 73 | "Almost every casualty who was shot—whether in the head, trunk, legs, or arms—immediately stopped his pre-wounding behavior. In fact, most casualties fell to the ground and lay there" | B |
| behaviour on being hit, explosive munitions | ~90 % fall at once | CW ch. 2 p. 75 | "the great majority (about 90%) of casualties who were wounded by exploding munitions immediately fell to the ground and frequently remained lying there for some minutes." | B |
| KIA per man hit by region (WWII, all agents) | head/face/neck 43.5 %; thorax 37.1 %; abdomen 39.7 %; upper limb 3.9 %; lower limb 4.6 %; all 19.5 % | B&D Table 83, p. 186 | "Expected distribution of 10,000 hits by regional location and type of casualty resulting" | B |
| DOW per wounded, by region | head/face/neck 6.3 %; thorax 9.1 %; abdomen 17.9 %; upper limb 1.1 %; lower limb 2.4 % | B&D Table 83 (derived) | | B |
| deaths per hit, Bougainville, head only | MG 74 %, rifle 50 %, artillery 51 %, all 39 % | B&D Table 69, p. 160 | "death came to 38 percent of the men hit in the head, to 38 percent of those hit in the chest, and to 42 percent of those hit in the abdomen" | B |
| fragments: helmet and ribs | the abdomen relatively worse than head or chest | WB p. 333 | "The risk of death when hit in the abdomen by mortar or grenade is relatively greater than when hit in the head or thorax" | B |
| severe share of CCS admissions (WWI, 48,290 cases) | bullet 42.7 %, shell 48.6 %, grenade 33.6 %; by region (bullet / shell): head-face-neck 38.5 / 37.2; chest 56.9 / 63.7; abdomen 74.3 / 75.7; upper limb 36.5 / 38.7; lower limb 41.9 / 50.1; hands 25.2 / 28.5; feet 30.9 / 38.7 | M&S Table 16, p. 41 | "Regional Incidence of Wounds caused by different Types of Weapon in 48,290 Cases admitted to Casualty Clearing Stations" | B ("severe" is a clinical grade) |
| walking against lying at the front (planning) | 30 % walking, 70 % sitting or lying | M&S p. 44 | "Until experience is gained, the approximate percentages may be taken as 30 per cent. walking and 70 per cent. sitting or lying-down." | B |
| sitting against lying at the CCS | 58 / 42 overall; 51 / 49 in active operations | M&S p. 45 | "transport accommodation had to be provided for 58 per cent. sitting cases and 42 per cent. lying-down cases, but during active operations it was found that 51 per cent. were sitting cases and 49 per cent. lying-down cases." | B |
| a train return, Quéant, 27 Sep - 1 Oct 1918 | stretcher 2,347 of 7,992 = 29 % | M&S Table 10, p. 27 | as printed | B |
| killed instantly (autopsies, Bougainville) | 68 of 104 = 65 %; head 20/26, thorax 23/32, abdomen 6/12, lower limb 4/10 | WB Table 94, pp. 370-373 | "There were 104 post mortem examinations; 68 of these dead were killed instantly, and 36 were wounded, treated, and died later." | B |
| instant deaths by weapon | rifle > 2/3; mortar just over 1/2; MG 8 of 13 | WB pp. 377-378 | "Only slightly more than half of the autopsied dead, wounded by the mortar, died instantly; whereas, over two-thirds of all autopsied cases struck by rifle bullets were killed instantly." | B |
| incapacitation against time (K&S, 7.2-grain flechette, assault) | share of body area giving 100 % incapacitation: 30 s 16.0, 5 min 16.3, 30 min 26.8, 12 h 37.5, 5 d 41.0; thorax 0.5 at 5 min -> 4.4 at 30 min (of 12.8); lower legs 5.5 throughout | K&S Tables VII-VIII, pp. 17-18 | as printed | A |
| K&S times and roles | 30 s, 5 min, 30 min, 12 h, 24 h, 5 d; personal weapons judged on case 1 (defence 30 s), artillery on case 3 (assault 5 min) | K&S pp. 7-8, App. A | "weapons of the artillery type are evaluated, in general, using the criterion for Case 3 and weapons of the personal type (rifles, hand grenades, etc.) ... Case 1" | A |
| time to first medical care, Korea (evacuees) | <= 1 h 39 %, <= 2 h 58 %, <= 6 h 85 %; median ~1.5 h | Reister Table 72 | "The data in table 72 are based on the records of 9,549 of a total of 19,465 Army wounded evacuees" (the figures through a summarising fetch: as cited, not verified) | B |
| time to the aid station, Rapido, 21 Jan 1944 | 5 h 55 min average | WB pp. 539-540 | "The average time taken for a casualty to reach the nearest aid station after wounding proved to be 5 hours and 55 minutes." | B |

**Not reached:** the K&S P(I/H) constants (App. B, classified in the report); the Allen-Sperrazza
bullet curves; WB Tables 79-80 (light against severe by region and weapon, Bougainville: OCR
scrambled; the page images are in an 85 MB PDF); the B&D Table 71 MG, mortar and grenade cells
(illegible); Napoleonic and ACW walking-wounded shares (Larrey, Guthrie, the *Medical and Surgical
History*); Holmes. **What would settle the D cells:** WB Tables 79-80 from the page images (a
region x weapon split of light and severe wounds at Bougainville), read on a machine with room for
the 85 MB file.

## 6. When attacks stop

**For the mechanism** (culmination: halt and fire, recoil and rally, the order to retire; docs/27
§7, "nothing makes an attack stop short of rout"). **Key result: no source gives a fixed loss
threshold, and the best quantitative studies reject one.** Attacks halted on triggers (close-range
fire received, a flank or rear threat, the adjacent unit giving way, loss of leaders, reserves
spent, repeated repulse); losses are a weak term that depends on unit size and time span. A
culmination rule built on a loss share alone would be the "gross oversimplification" Clark warned
of; a rule built on triggers, with perceived (not true) losses as one input, follows the sources.

### 6.1 The engineer's table (attacker's loss share when the attack halted)

| era, echelon | halted (went over to defence or paused) | withdrawn / broke | main triggers | grade |
|---|---|---|---|---|
| WWII battalion, 2-4 day engagement | mean 6 % (enlisted, cumulative) | defending battalions withdrawn at 13 % | flank or envelopment, adjacent unit, key terrain, leaders, reserves | B |
| WWII battalion, 6-11 days / 13-22 days | 14 % / 28 % (net of replacements 7-9 %) | defenders 26 % / 52 % | as above | B |
| WWII battalion, all durations | 7-48 %, mean 26 % (enlisted) | defenders withdrawn at 37-69 %, mean 52 % | as above | B |
| WWII regiment, 1-4 days (14 cases) | median ~5 %, range 0.8-32 % | defenders median ~20 % (4.5-96 %) | advance rate and force ratio first | B |
| WWII division, 1-6 days | mostly under 2 % (0.2-4.4 %) | defenders 5-35 % | manoeuvre | B |
| 80 battles, any size (McQuie) | median under 4 %, under 0.2 %/h | defender median under 8 % | manoeuvre, reserves, orders | B (as cited by HERO) |
| British battalions, 1 July 1916 | 60-91 % (the worst cases) and not withdrawn: survivors went to ground | — | machine guns, barrage, uncut wire | C (selected maxima) |
| ACW regiments (Fox's maxima) | 54-82 %, in failed and in successful attacks alike | the 15th Alabama withdrew at roughly 30-40 % (D: engaged strength not in the report) on a flank and rear threat | close fire from works, flank or rear threat, repeated charges | B (selected) |
| Napoleonic column against line | small, unquantified: the column halts at the line's "ready" and short range, opens a wavering fire, breaks at the volley and charge | 33 % at Maida (whole battle with pursuit); 75 % at Albuera (cavalry on a bare flank: destruction) | the silent line at 300 yd, the volley, the charge; a bare flank | A (Bugeaud via Oman), B |

**For a single assault of minutes to hours** (the model's battles): the halt of an attack is
better read from the short-engagement rows (battalion 6 %, regiment ~5 %) and from the triggers
than from the 26 % mean, which is cumulative over days with replacements. Clark: a battalion
taking more than half its loss within 24 h "may be able to continue the attack after a few hours":
a pause, then the attack again (recoil and rally). Defenders take about twice the attacker's
loss before they are withdrawn. Losses as a commander perceives them are local and noisy (HERO
p. VII-3): drive the rule from losses and fire seen near the leader.

### 6.2 Sources and quotations

**HERO** = Fain, Anderson, Dupuy, Hammerman, Hawkins, *Forced Changes of Combat Posture*
(Historical Evaluation and Research Organization for the US Army Concepts Analysis Agency, 30 Sep
1988), DTIC ADA201405, https://www.generalstaff.org/BBOW/LOV-DUP/ADA201405_ForcedCombatPos.pdf (B;
read through OCR). It reports Clark, *Casualties as a Measure of the Loss of Combat Effectiveness of
an Infantry Battalion* (ORO-T-289, 1954): 44 battalions in 7 ETO engagements of 2-22 days. Clark
is quoted only through HERO (not verified against ORO-T-289).

| quantity | value | source | quotation | grade |
|---|---|---|---|---|
| the folklore tested | N = 20-30 %, "30% widely used" | HERO App. C p. C-1 (Clark) | "investigate the validity of the statement that a unit may be considered no longer combat effective when it has suffered N% casualties" | B |
| Clark's verdict | — | HERO p. C-1 | "The statement that a unit can be considered no longer combat effective when it has suffered a specific casualty percentage is a gross oversimplification not supported by combat data." | B |
| attacking battalion unable to go on | 7-48 % EM, mean 26 % | HERO p. C-2 | "Cumulative losses of enlisted men in the range of 7 to 48% (average 26%) are associated with the inability of an attacking infantry battalion to fulfill its mission. The unit may be able to continue the attack after a few hours if more than half the losses are incurred in a short time (no longer than 24 hours); otherwise it must revert to defense." | B |
| defending battalion withdrawn | 37-69 % EM, mean 52 % | HERO p. C-2 | "Cumulative losses of enlisted men in the range of 37 to 69% (average 52%) are associated with the withdrawal of an infantry battalion in defense to prevent its collapse" | B |
| ranges by breakpoint type (all ranks) | attack-reorganise-attack 0-55 %; attack then defend 6-99 %; defend then withdraw 11-73 % | HERO p. C-2 Table 1 | as printed | B |
| means by duration (EM, cumulative / net) | see 6.1 (attack then defend: 6/5, 14/7, 28/9 % for 2-4, 6-11, 13-22 days) | HERO p. C-4 Table 3 | as printed | B |
| ammunition and communications | not decisive | HERO pp. C-4 to C-6 (Clark) | ammunition "did not play a major role in breakpoints"; communications "usually preceding and often contributive but apparently never the decisive factor." | B |
| regiments, attack to defence (14 cases, 1-4 days) | 13.4, 5.1, 8.8, 2.1, 7.6, 4.4, 2.6, 1.9, 2.4, 3.3, 8.6, 27.0, 31.7, 0.8 % | HERO App. E Fig. E-1 p. E-13 | as printed (OCR) | B |
| fitted thresholds (after advance-rate and force-ratio tests) | attacker change of posture 5.0 % (regiment), 16.6 % (division); defender withdrawal 17.1 % / 39.8 % | HERO Fig. VI-6 p. VI-15 | the parameters "will not, we suspect, survive transplantation to a new engagement set" (p. E-12) | B |
| HERO's conclusion | — | HERO pp. VII-2/3 | "casualties appear to be neither a necessary nor a sufficient condition for a posture change" | B |
| veterans' panels: factors decisive or significant when present | enemy manoeuvre, enemy on key terrain, the adjacent unit, low ammunition, communications, intelligence, leadership, inexperience: 100 %; "heavy personnel casualties" 42 % | HERO Fig. III-3 pp. III-10/11 | as printed (OCR partly garbled) | B (subjective ratings) |
| McQuie, 80 battles | attacker < 4 %, < 0.2 %/h; defender < 8 % | HERO p. C-7 Table 4, citing McQuie, "Battle Outcomes: Casualty Rates as a Measure of Defeat", *Army* 1987 | as printed | B (as cited) |
| Helmbold, *Decision in Battle*, RAND R-772-PR (1971) | — | summary p. v, https://www.rand.org/content/dam/rand/pubs/reports/2007/R772.pdf | "the breakpoint hypothesis yields theoretical implications that are at variance with the available battle termination data in several essential respects"; models using it are "suspect" | B |
| the 20/40 wargame rule (FM 105-5, *Maneuver Control*) | attacker ~20 %: halt near certain, break 0.4; defender ~40 %: break near certain | Dupuy Institute blog, "C-WAM 4 (Breakpoints)", 16 Apr 2018; "The 40% Rule", 26 Mar 2024 | "Once an attacking unit reached around 20 percent casualties, the chance of it halting (type I break) approached 100%" (as cited, not verified) | C (doctrine, not evidence) |
| 1st Minnesota, Gettysburg, 2 July 1863 | 215 of 262 (82 %) in minutes; a counterattack that held until relieved | Fox, *Regimental Losses* (1889) ch. III p. 26, archive.org regimentallosses00infoxw | "the loss on the 2d was 215 killed and wounded, out of 262" (Colville as quoted by Fox) | B |
| 25th Massachusetts, Cold Harbor, 3 June 1864 | 211 of 310 in a quarter hour; failed against works | Fox p. 27 | "a loss of 24 per cent. in killed, and over two-thirds in killed and wounded" | B |
| 26th North Carolina, Gettysburg | ~72 % over 1-3 July; attacked successfully on day 1 with most of it | Fox pp. 355-356 | "there were only 216 left for duty after the fight on the 1st" | B |
| 15th Alabama, Little Round Top (the 1863 scenario's attacker) | 161 lost (17 k, 54 w, 90 missing); withdrew on a flank and rear threat after repeated repulses | Oates, report 8 Aug 1863, OR I/27/2 pp. 392-393, https://www.nps.gov/gett/learn/historyculture/official-report-of-colonel-william-c-oates.htm | (through a summarising fetch, not checked word for word): the enemy "had flanked me on the right"; two regiments "moving rapidly upon my rear and not 200 yards distant"; retreated "to save my regiment from capture or destruction" | A (trigger), D (share) |
| Bugeaud on the column against the British line | halt at short range, wavering fire, volley, charge, retreat; renewed with reinforcements | Oman, *Wellington's Army* (1913), quoting Bugeaud via Trochu (Gutenberg 56318) | "An indefinable sensation nailed to the spot many of our men, who halted and opened a wavering fire. The enemy's return, a volley of simultaneous precision and deadly effect, crashed in upon us like a thunderbolt." | A as quoted (B) |
| Albuera, Colborne's brigade, 1811 | 1,200 of 1,600 | Oman, *Wellington's Army* | "with a loss of 1200 men out of 1600 present, and five colours" | B |
| du Picq | the decision before contact | *Battle Studies* (Gutenberg 7294) | "one of the two forces, at some stage of the advance, perhaps only at two paces, makes an about and gets the bayonet in the back." | B |

**Caveats.** Fox's and the Somme figures are selected extremes (what units could endure, not
when the typical attack stopped); HERO's and Clark's cases end in a breakpoint by construction.
The Dupuy Institute's "average around 40 %" for Clark conflicts with HERO's transcription (26 %
attack, 52 % defence): prefer HERO. **For Little Round Top** (docs/27: the Alabamians lose 83-87 %
against a band of 20-50 %): the source's trigger for the 15th Alabama's withdrawal is a flank and
rear threat plus repeated repulse, not losses.

**Not reached:** ORO-T-289 itself; Dupuy, *Understanding War*; Rowland, *The Stress of Battle* and
the RUSI 1986 paper; Griffith (both books), Hess, Muir, Nosworthy (lending-only); Middlebrook App. 5;
Helmbold's distributions beyond the summary.

## 7. Vehicles and ground: trench, step, ford, gradient; breakdowns

**For the mechanism** (mobility `trench_m`, `step_m`, `mtbf_km`, slope; ledger V3-V5, MK2). Four
values in the packs look wrong against the sources (§7.3).

### 7.1 Crossing (value, grade)

| vehicle | trench m | step m | ford m (unprepared) | gradient % | side slope % | source |
|---|---|---|---|---|---|---|
| Mark I (1916) | 3.51 B (the 1916 trial: 2.74) | 1.52 B (trial 1.37) | n/f | 50 B | n/f | Fuller, *Tanks in the Great War* (1920) pp. 48-49: "It could span a trench 11 ft. 6 in. wide, surmount an obstacle 5 ft. high, and climb a slope of 1 over 2."; the prototype trial pp. 32-33: "cross a 9 ft. gap after climbing a 4 ft. 6 in. high perpendicular parapet" |
| Mark IV (1917) | 3.05 B | 1.37 D | n/f | n/f | n/f | Fuller p. 140: "the span of the Mark IV machine was only 10 ft." (Hindenburg trenches "over 12 ft. wide": the fascine) |
| M4A3 | 2.29 A (TM 9-2800, 1943: 1.83) | 0.61 A | 0.91 A | 60 A | n/f | TM 9-759 (15 Sept 1944) par. 5: "Maximum width of ditch tank will cross 90 in."; "Maximum vertical obstacle, such as wall, that the tank will climb over 24 in."; "Maximum fording depth (at slowest forward speed) 36 in."; "Maximum grade ascending ability 60 pct" |
| M4A4 | 1.98 A | 0.61 A | 1.07 A | 60 A | n/f | TM 9-2800 (1943) |
| Pz IV H | 2.74 B (2.2 C) | 0.76 B (0.6 C) | 0.91 B | 58 (30 deg) B | n/f | TM-E 30-451 (Mar 1945) ch. VII: "Trench crossing 9 feet. Step 2 feet 6 inches. Gradient 30°. Fording 3 feet." |
| Panther A/G | 2.45 C (3.05 B) | 0.91 B | 1.83 B / 1.9 C | 58 B / 70 C | n/f | TM-E 30-451: "Trench crossing 10 feet. Step 3 feet. Gradient 30°. Fording 6 feet"; de.wikipedia: Grabenbreite 245 cm, Wattiefe 190 cm (uncited) |
| T-54/55 | 2.70 A/B | 0.80 | 1.4 (5.5 snorkel) | 58 | n/f | FM 100-2-3 (June 1991), medium tank characteristics (archive.org leaf n232, page image) |
| T-62 | 2.80 A/B | 0.80 | 1.4 (5.5) | 58 | n/f | same |
| T-72 (M1) | 2.70 A/B | 0.80 | 1.4 (5.5) | 58 | n/f | same |
| BMP-1 | 2.00 A/B (BMP-2 2.50) | 0.80 | amphibious | 58 | n/f | FM 100-2-3, light armoured vehicle characteristics (leaf n218) |
| Centurion | 3.35 C | 0.91 D | 1.45 D | 60 D | n/f | commonly quoted; Dunstan not reached |
| M60A1/A3 | 2.59 B | 0.91 B | 1.22 B | 60 A | 40 A / 30 B | CRREL CR 99-03 App. G; FM 17-15 (1996) fig. 1-5 |
| M1A1 | 2.74 C | 1.07-1.24 C | 1.09 A | 60 A | 40 A | FM 17-15 (1996) fig. 1-7; man.fas.org (trench, step) |
| M2/M3 Bradley | 2.54 A/B | 0.91 A/B | 1.07 A/B (swims with kit) | 60 A/B | 40 A/B | Army Ordnance subcourse OD0456 lesson 1 p. 4: "The BFV can climb and descend slopes of up to 60 percent, and traverse side slopes of 40 percent."; "cross an 8 foot 4 inch trench, climb a 36 inch vertical wall, and ford 42 inches of water" |

n/f = not found. FM 100-2-3's row labels are cut off on the scan's fold-out; they were taken from
the same row order in the manual's other tables (trench, step, gradability, fording).

### 7.2 Breakdowns (MTBF = d / -ln(survivors / started), constant hazard)

| vehicle, period | data | distance per tank | MTBF km | grade |
|---|---|---|---|---|
| Mark I, Flers approach | 49 allotted, 32 at the start (Fuller) or 36 (Official History) | 2.4 km (the last night's move, OH 1916 vol. 2 p. 297; earlier moves ignored) | 5.6-7.8 (longer if earlier moves count) | B data, D distance |
| Mark I, Flers in action | 9 mechanical of 32 (Fuller p. 57) | 0.5-2 km D | 1.5-6 (the pack's 2.5 is inside) | B / D |
| Mark IV, Cambrai 20 Nov 1917 | 71 mechanical, 43 ditched or other, 65 by hits, of <= 378 fighting tanks (OH 1917 vol. 3 p. 90 n. 1) | 8-12 km D | mechanical 38-58; all non-enemy 22-33 | B / D |
| Panther D, Kursk 5-10 July 1943 | 44 mechanical of 184 starters (plus ~6 engine fires, 2 burnt on the approach); 16 of 200 not ready on 5 July | 30-60 km D | 110-220 | C (*The Panther V in Combat*, as cited; Jentz not verified) |
| M4A3, US trial 1943 | engines averaged 255 h (first failure 87 h) over 20,336 miles by 10 tanks | — | ~3,500 (engine); 1,000-2,000 for any stopping failure D | C (Tank Archives, as cited) |
| M4A4, British FVPE trials | 2 stopping failures in 5,132 km; 3 serious in ~3,200 km | — | 1,000-2,500 | C |
| British armour, NW Europe pursuit Aug-Sept 1944 | 13-16 mechanical casualties per 100 miles of divisional advance | ~250 tanks D | ~2,500-3,100 a tank on the road | D (an uncited table, probably 21 AG ORS) |
| T-55, Centurion 1973 | not found | | | |

Quotations: Fuller pp. 55-57, "Of the forty-nine machines allotted for the attack, thirty-two
reached their starting-points in time for the battle, the remainder failing to arrive through
becoming ditched on the way, or breaking down through mechanical trouble" and "Of the remaining
fourteen, nine broke down from mechanical trouble, and five became ditched"; OH 1917 vol. 3 p. 90
n. 1, "The number of fighting tanks (378 were available but not all were used) put out of action was
179: 65 by direct hits, 71 by mechanical troubles, 43 by ditching or other causes." **Reading:** a
new type in its first battle breaks down every few km to tens of km (Mark I 2-8; Mark IV 40-60;
Panther 110-220); a mature type on roads every 1,000-3,000 km. `mtbf_km` is a property of type and
maturity, not of the era; the Mark I's 2.5 holds (B/D).

### 7.3 Pack values to change (for the ledger sweep, §10)

| row | key | pack value | source value | verdict |
|---|---|---|---|---|
| V3 | Panther `trench_m` | 1.9 | 2.45 (C) or 3.05 (TM-E 30-451, B) | change to 2.45: 1.9 is the fording depth (Wattiefe 190 cm) |
| V3 | BMP-1 `trench_m` | 2.5 (as listed in the ledger row) | 2.00 (FM 100-2-3, A/B); 2.50 is the BMP-2 | change to 2.0 |
| V3 | Mark I `trench_m` | 3.0 | 3.51 (Fuller, B); the 2.74 m is the prototype trial | change to 3.5 |
| V4 | Mark I `step_m` | 1.37 | 1.52 (Fuller, B); 1.37 is the prototype trial's parapet | change to 1.52 |
| — | Mark I `max_slope_deg` | 22 | 26.6 ("1 over 2", Fuller, B) | change to 26.6 |
| V3 | M4A3 `trench_m` | 2.26 | 2.29 (TM 9-759, A) | holds (round to 2.29) |
| V3 | Pz IV H `trench_m` | 2.2 | 2.2 (German figure, C) or 2.74 (TM-E 30-451, B, an intelligence estimate) | holds (C); the US 9 ft looks generous |
| V3 | T-62 `trench_m` | 2.85 | 2.80 (FM 100-2-3, A/B) | change to 2.8 |
| V5 | Mark I `mtbf_km` | 2.5 | 1.5-6 in action, 5.6-7.8 on the approach (B data / D distance) | holds |

**Not reached:** Hunnicutt, Jentz, Dunstan, Fletcher, Glanfield; the M1A1 and Bradley operator
manuals' tabulated data; side slopes for any WWI, WWII or Soviet vehicle; 1973 breakdown counts.

## 8. Gunnery by fire-control generation

**For the mechanism** (docs/35 §7.7: `rangefinder = eye | stadia | coincidence | laser` with its own
error law; skill on the laying only; `computer`; fire on the move). **The finding that matters
most: every primary source puts range estimation by eye at sd 0.21-0.33 of range, with a heavy
tail; the packs' 0.11 (ledger G1, G3, MK1) is what a stadia reticle or the best tenth of men
achieve.**

### 8.1 The engineer's table

P(first-round hit), stationary firer on a stationary target about 2.3 x 2.3 m. "D" marks cells
interpolated by the sub-agent; B where read off Ogorkiewicz's graph (+-0.05).

| generation | range-error law | 500 m | 1,000 m | 1,500 m | 2,000 m | 2,500 m | firer moving | target moving |
|---|---|---|---|---|---|---|---|---|
| G0 eye, low-velocity 75 mm (Sherman) | sd 0.21-0.25 of range (A); raw trainees 0.30-0.33 with a heavy tail (A); best men ~0.19 | 0.85 D | 0.25-0.28 A | 0.05-0.08 A (derived) | 0.02 D | ~0 D | M4 (elevation-only stabiliser): x0.05-0.2 at <= 550 m, no hits expected beyond (A) | not found; x0.5 D |
| G0' eye, high-velocity gun (Panther, 105 mm APDS) | as G0 | 0.90 B | 0.45 B | 0.18 B | 0.06 B | 0.01 B | as G0 | as G0 |
| ceiling, range known (Panther KwK 42, Pzgr. 39/42, "practice" column, 2 x 2.5 m) | 0 | 1.00 | 0.97 | 0.72 | 0.49 | 0.29 | — | — |
| G1 stadia (T-55, T-62 TSh sights) | sd 0.15-0.20 (B); floor 0.06-0.07 from target aspect (A); needs the target's true height (2.7 m set) | 0.95 D | 0.80 D | 0.50 T-62 APFSDS (A); 0.20 HEAT | 0.20-0.25 D | 0.10 D | two-plane stabiliser (STP-2, Centurion), gun error 1 mil: x0.95 / 0.8 / 0.75 at 370 / 640 / 910 m; 3 mil (rough ground): x0.5 / 0.3 / 0.25 (A, computed) | T-62 APFSDS at a tank approaching at 12 mph, 30 deg: > 0.70 at 1 km (A): ~x0.85 D |
| G1b ranging machine gun (Centurion 105 from 1962, Chieftain) | sd ~50 m at 1 km (B); none beyond 1.8 km (Centurion) | 0.97 D | 0.80 D | 0.45 D | eye beyond | eye | as G1 | as G1 |
| G2 coincidence or stereo rangefinder (M47, M48, M60A1, Leopard 1, T-72 M1975) | sd = (10-20) x R_km^2 metres (B; TRADOC graph A); on the move mean error 7 % (A); stereo needs picked operators | 0.97 B | 0.76 B | 0.38 B (M60A1 ~0.5, TRADOC 10) | 0.17 B | 0.06 B | x0.9 with a feed-forward stabiliser (gun 0.5 mil) D | x0.5 D |
| G3 laser, early computer (M60A3, Leopard 1A4; T-72M TPD-K1 by hand) | +-5-10 m, plus a chance of a gross false return (A; weight not found) | 0.98 B | 0.85 B | 0.62 B | 0.38 B | 0.20 B | x0.9 D; T-72M "poorly suited to firing on the move" (C): x0.3-0.5 D | x0.5 D |
| G4 laser, digital computer, independently stabilised sight (M1A1, 120 mm KE 1,600 m/s) | +-5-10 m; range contributes nothing (A, model) | 0.98 D | 0.93 A (model) | 0.78 D | 0.60 A (model) | 0.46 D | sight 0.05-0.1 mil, gun 0.2-0.4 mil (B): x0.85-0.9 D | evasive targets x0.33-0.49 at 1 km, x0.23-0.36 at 2 km (A, model) |

Combat record against G4: the 2nd ACR's "182 of 215, or 85 percent, of the shots fired by 2nd ACR
crews struck their targets at ranges of up to 2000 meters, under combat conditions" (Biddle 1996,
note 76, checked) and Bloedorn's "somewhere around 0.95" (IDA D-1110): above the ARL model's 0.60
at 2 km, i.e. most shots were well inside 2 km or at stationary, large targets (docs/35 §9).

**For the parameters.** (1) Eye: `range_err_sd` 0.21-0.25 for a trained crew, 0.30 for a green one
(AMRL found no improvement with practice; individual medians 6-40 %): the 1944 0.11 is too small
by two (ledger G1, MK1; G3's "fitted" 0.15 for the Sho't is between the eye and a ranging gun).
(2) Optical rangefinder: an absolute error in metres growing with R^2, not a fraction of range,
and not scaled by training. (3) Laser: +-10 m with a mixture of gross returns. (4) Moving: the
1944 M4's horizontal laying error on the move was 5-12 mil against the Centurion's 0.6-1.2 (1948
Aberdeen tracking test, A): `moving_mult` 4 understates the 1944 penalty (x10 or more on azimuth),
matching FM 17-12 (1943): "At longer ranges, it is always necessary to stop before firing."

### 8.2 Sources and quotations

| quantity | value | source | quotation | grade |
|---|---|---|---|---|
| eye estimation, tank-crew trainees | mean abs error 26.6 %, median 20 %; 1/6 over 40 % off; 4,472 estimates, 149-1,045 yd | AMRL Fort Knox Project 6-1, Freedman, "Study of Errors in Range Estimation with the Unaided Eye" (c. 1943), DTIC AD658582 (archive.org OCR) | "The mean error for all 4472 estimates was 26.6%. This was considerably higher than the median error of 20% for the reason that one-sixth of all estimates were in error by more than 40%"; "the errors, being of the order of 20% or more, necessitate bracketing" | A |
| eye estimation in a 1955 Ordnance study | sd = 1.25 x mean error; mean error 17-20 % | Brown, *Tank Fire Control Systems Study*, Frankford Arsenal R-1108 (Apr 1955) p. 7, DTIC AD065653 | "In the case of visual range estimation, σEst = 1.25 X (% Mean Range Estimation Error) where experimental data places the figure for MREE at from 17% to 20%" | A |
| eye, "generally accepted" | sd 21 % | Giordano, *Sights for Light Antitank Weapons*, HEL TM 11-76 (1976), DTIC ADA026187 | "the RMS errors for each group are near the generally accepted value of 21 percent of range" | A |
| eye, summary | sd 25-30 %, not below 20 % with training | Ogorkiewicz, *Technology of Tanks* (1991) §7.2 p. 169 | "the errors produced by it having a standard deviation equal to 25 to 30 per cent of the range. Intensive training can reduce the standard deviation of the ranging errors somewhat but, in general, not below 20 per cent of the range" | B |
| stadia | sd 15-20 % | Ogorkiewicz p. 171 | "the standard deviation of the ranging errors produced by it has been of the order of 15 to 20 per cent of the range" | B |
| stadia, aspect floor | RMS 6.3-7.4 % | HEL TM 11-76 | "The RMS error is 7.4 percent of range." | A |
| ranging machine gun | sd ~50 m at 1,000 m; to 1,800 m | Ogorkiewicz p. 170 | "the standard deviation of ranging errors being about 50m at 1000m"; "the maximum range to which the ranging machine gun could be used was actually 1800m" | B |
| optical rangefinder law | sd (10-20) R_km^2 m | Ogorkiewicz p. 173 | "the standard deviation of the ranging errors has been of the order of 10 to 20 times the square of the range in kilometres" | B |
| coincidence RF on the move (T41 trials) | 363 readings 500-2,500 yd: 5.2 % over 17 % off; mean error ~7 % | Brown 1955 p. 8, quoting BRL Report 739 | "only 5.2 % of the observations were in error by more than 17% of true range" | A |
| stereo RF at night, M48A2 | sd 191 yd at 1,500 yd (12.7 %) | HumRRO TR 54 (1959), DTIC AD309249 | "The distribution was normal, with a mean of 1,500 yards and a standard deviation of 191 yards." | A |
| laser | +-10 m or +-5 m; multi-modal | Ogorkiewicz §7.4 p. 175; Olah and Bunn, BRL-TR-2799 (1987) | "with an accuracy as high as ± 10m. or even ± 5m"; the laser error is "very tight, but is multi-modal. This multi-modalness is caused by the laser hitting objects other than the target" | B / A |
| Panther rangefinder | none in service | Jentz and Doyle, *Germany's Panther Tank* §6.1.2.9 | "Zeiss did not succeed in producing a single 1.32 m rangefinder before the end of the war" | B |
| 1944 US doctrine | eye estimate; bracket beyond 1,000 yd; no fire on the move beyond 600 yd | FM 17-12 *Tank Gunnery* (1943) paras 47-48, 54c, 55 | "Estimation by eye.—This is the usual means of determining range."; "At ranges over 1,000 yards (or even less, when visibility is poor) bracket the target."; "At ranges below 600 yards, expert crews can obtain hits when firing from moving tanks. At longer ranges, it is always necessary to stop before firing." | A |
| Panther KwK 42 accuracy table | see 8.1 (ceiling row) | Jentz and Doyle Table 9.1.2 p. 126 | "These accuracy tables do not reflect the actual probability of hitting a target under battlefield conditions." | B (A table quoted) |
| rounds for 50 % at 1,500 m | WWII US medium 13; Korea 3; mid-1970s 1 | TRADOC Bulletin 8 (1975) pp. 4-5 | "Trying to hit another stationary tank at a range of 1500 meters, the US Army medium tank of World War II could fire 13 rounds, and would still have only a 50-50 chance of hitting." | A |
| WWII 75 mm AP, eye (17 % mean error), 7.5 ft square | 400 yd 0.98; 700 yd 0.58; 1,000 yd 0.28 | Brown 1955 Table 9 p. 34 | computed | A |
| tracking error on the move (1948) | Centurion straight 6 mph H 0.6-1.0, V 0.9-1.6 mil; M4 straight 6 mph H 5.2-8.8, V 1.8-2.2; M4 zigzag 6 mph H 18.9-27.0 mil | Brown 1955 Table 3 (Aberdeen) | as printed | A |
| stabiliser generations | first two-plane ~1 mil; feed-forward ~0.5 mil; independent sight <= 0.1 mil | Ogorkiewicz §8.3-8.4 pp. 199-202 | "a reduction in the standard deviation of the motion-induced gun-pointing errors from about 1 mil to 0.5 mil, in each axis" | B |
| P(hit) by fire control, 105 mm APDS | see 8.1 (G0', G2, G3) | Ogorkiewicz Fig. 7.5 p. 179 | "Single shot hit probability attainable with a typical 105mm tank gun firing APDS with the aid of different fire control systems." | B (read off the graph) |
| M1A1-class P(hit), KE | 1 km 0.93, 2 km 0.60, 3 km 0.34, 4 km 0.20; evasive targets 0.31-0.46 at 1 km | Bunn, *Hit Probability of a High Velocity Tank Round*, ARL-MR-49 (1993), DTIC ADA262846, App. B Tables 1, 4, 6, 7 | AMSAA model | A (model) |
| T-62 | APFSDS 50 % at 1,500 m stationary; > 70 % at 1 km on a moving tank | TRADOC Bulletin 10 (1979) §II | "If a tank halts in the open, the T-62, using HVAPFSDS, has a 50-50 chance of scoring a first round hit at 1500 meters." | A (a US estimate) |
| T-72M fire control | laser read by the gunner, entered by hand | Zaloga, *M1 Abrams vs T-72 Ural* (Osprey Duel 18) | "The system was poorly suited to firing on the move due to the complexities of manual data input" | C |

**Not reached:** AORG Report 225 and the 21 Army Group ORS gunnery reports; Israeli 1973
long-range gunnery data; Soviet (Grau) figures; Hunnicutt on the Sherman stabiliser; a primary
M1A1 moving-firer table; TRADOC Bulletin 10's curves beyond the two points quoted.

## 9. The sound of movement and voices by night

Agent S1 has built this (docs/37 §1-2; ledger H1-H3) with the walker's level graded D ("footfall
levels 50-65 dB(A) at 1 m (memory)") and calibrated on FM 21-75 (1944) §59 (an ordinary walker heard
at ~50 yd in quiet). Not re-researched here beyond one cross-check: Sarradj (TU Dresden, "Walking
noise and its characterization", ICA 2001), a footnote giving rough sound power levels over 100 ms
of "75 dB heels shoe single step" (against 95 dB for the standard tapping machine) on a hard floor
indoors (read by B2 in the paper's text; the figure is the author's rough estimate after his ref. 1).
A sound power of 75 dB is a pressure level of ~64-67 dB at 1 m (free field to hemispherical), so
docs/37's 60 dB walking on soft ground outdoors is of the right size (C as a check; the outdoor
level on grass or leaves stays D). The speech levels (ANSI S3.5; Pearsons, Bennett and Fidell 1977)
were not reached in text (the EPA copy is a scan without a text layer).

## 10. The ledger sweep (docs/28 rows suspect, queued, or D "estimate" / "not verified")

One row per ledger row (or per value inside it) for which a source was looked for. Verdicts:
*holds*, *change to*, *no source found*. Rows that are model tunables with no literature
counterpart (the nerve constants N1-N11, the T-graded senses weights) were not swept; for those
the sheets give the general evidence (§6 for culmination and breaking). Quotations copied from the
texts at the places given (sub-agent reading under the docs/38 standard); the gunnery and
mobility rows are argued in §7 and §8.

| row | the pack's value | the source's value, with quotation | grade | verdict |
|---|---|---|---|---|
| G15 M4 75/76 elevation | [-10, +25] | TM 9-759 (15 Sept 1944) para 171: "Maximum elevation is 25 degrees and maximum depression is 10 degrees."; para 190 (76 mm) the same | A | **holds** (now A) |
| G15 StuG III G | [-6, +20] | TM-E 30-451 (Mar 1945) ch. VII sec. V para 2a, "Stu. G. III für 7.5 cm Stu. K. 40 (L/48)": "Elevation —6° to 17°." (the +20 is the StuH 42's in the same table) | A (US intelligence) | **change to [-6, +17]** |
| G15 Pz IV H, Panther A/G | [-8, +20], [-8, +18] | no primary reached; web figures conflict (Panther -8/+18 and -8/+20) | C | **no source found** (Jentz and Doyle to read) |
| G5 T-55 | [-5, 17] | FM 100-2-3 (1991) p. 233, medium tank armament, ELEVATION: "-4 to +17 (T-54), -5 to +18 (T-55)" | B | **change to [-5, +18]** |
| G5 T-62 | [-6, 16] | same table: T-62 "-5 to +18" | B | **change to [-5, +18]** |
| G5 BMP-1 | [-4, 33] | same manual, light armoured vehicle armament: 2A28 "-4 to +33" | B | **holds** |
| (1991) T-72M1 | — | same table: T-72 "-6 to +14" | B | for the 1991 pack |
| T15 Soviet deployment | 1,000 m; column interval 35 m | FM 100-2-1 (1984) pp. 5-9/5-10: "Attack formation normally is assumed within about 1000 meters of enemy positions."; p. 5-22: deploy "8 to 12 kilometers in battalion columns; 4 to 6 kilometers in company columns" (platoon columns printed "1 to 5-4"); march table: "Between vehicles in a company 25-50 M" | B | **holds** (now read first hand; 35 m is the middle of 25-50) |
| T15 1944 US armour | deploy 0 | FM 17-33 (18 Sept 1942) para 33c: "Before reaching the attack position, assume a deployed or semideployed formation" (the attack position "as near the line of departure as practicable, considering concealment"); para 16c: march distances "not less than 50 yards and usually will be approximately 90 yards" | A | **no fixed deployment distance in the manual** (terrain-defined); `column_interval_m` for 1944 US: 82 m (90 yd), minimum 46 m |
| I6 / G7 German rifle opening range | 200 m | H.Dv. 130/2a (1941) para 282: "Die Feuereröffnung behält sich der Gruppenführer in der Regel vor."; the worked examples (paras 286-288) open the group at "Ganze Gruppe Visier 450!", "Schützen! Visier 400!", the LMG at "Visier 600!"; para 270: riflemen join early "wenn das feindliche Feuer oder die Notwendigkeit, sich vorwärtszuhelfen, dazu zwingen" | A | **change**: no fixed range; the manual's examples put the group's rifles at 400-450 m and the LMG at 600 m on the leader's order; 200 m is unsupported |
| I6 / G7 US rifle opening range | 300 m | FM 7-10 (1942) para 76a (defence): "The hostile attacking force is not engaged by riflemen ... until the enemy is within effective rifle range (500 yards)."; para 21a(1) (attack): fire opened "on orders of the platoon leader" when compelled | A | **change to 457 m in defence**; attack: no figure. So the two armies' sources do not support a German range shorter than the US one (ledger I6's difference has no source: one value, ~400-460 m) |
| G9 tank `mg_range_m` 600, `he_range_m` 1200, `ap_hopeless_m` | 600, 1200, 50 (ledger) | FM 17-12 (1943) para 33: AP "Do not use it at ranges over 500 yards for 37-mm and over 2,000 yards for 75-mm"; "At ranges over 2,000 yards, use 75-mm HE shell against tanks"; para 47c: "At ranges below 600 yards, expert crews can obtain hits when firing from moving tanks"; MG subcalibre training "at ranges up to 800 yards" | A | **no source found** for the 600 and 1,200 as engagement ranges (600 yd is the fire-on-the-move limit); AP limit 1,830 m for the 75 mm |
| G1 / MK1 `range_err_sd` (eye) | 0.11 | AMRL (c. 1943): mean error 26.6 %, median 20 %, 1/6 over 40 %; Brown 1955: sd = 1.25 x 17-20 %; HEL 1976: "the generally accepted value of 21 percent of range"; Ogorkiewicz: 25-30 % | A / B | **change to 0.21-0.25** (trained), 0.30 (green); training does not reduce it much (AMRL); §8 |
| G3 Sho't `range_err_sd` | 0.15 (fitted) | eye 0.21-0.25; a ranging machine gun ~0.05 at 1 km (Centurion 105 conversions from 1962, Ogorkiewicz p. 170) | B | **suspect stands**; the Sho't Kal's ranging equipment in 1973 decides between eye (0.21+) and ranging gun (0.05): to check per tank |
| G2 / G1 `moving_mult` 1944 | 4 | 1948 Aberdeen tracking: M4 horizontal 5.2-8.8 mil at 6 mph straight, 18.9-27.0 zigzag, against the Centurion's 0.6-1.0; FM 17-12 (1943): no fire on the move beyond 600 yd | A | **change**: x10 or more in azimuth for the 1944 M4 (or no fire on the move beyond 550 m) |
| Y1 M1A1 `range_err_sd` 0.01 | 0.01 | laser +-5-10 m (Ogorkiewicz; BRL-TR-2799), i.e. 0.005 at 2 km, with a mixture of gross false returns | A/B | **holds** (better as an absolute 10 m) |
| Y2 T-72M1 TPD-K1 | 0.03 | laser +-10 m but read and entered by hand, "poorly suited to firing on the move" (Zaloga, C) | C | range error **holds**; `moving_mult` 3 plausible (C) |
| Y3 M3A2 Bradley `range_err_sd` 0.11 | 0.11 | no rangefinder: eye or reticle, 0.15-0.25 (§8) | B | **change to ~0.2** (or the stadia 0.15-0.20) |
| Y5 3BM9 | 245 mm at 2 km | Isakov (1982) as cited by Tank Archives (2016): 3BM9 at 2,000 m, 0 deg 245 mm, 60 deg 140 mm | C | **holds** (C) |
| Y5 M829A1 | 600 mm at 2 km | no authoritative figure (M829: 540 mm at 2 km, Jane's as cited) | D | **no source found** (stays D) |
| C1b, C1 (1863) common time | 1.07 m/s | Hardee (1855/61) para 94: "The length of the direct step, or pace, in common time, will be twenty-eight inches ... at the rate of ninety in a minute"; para 102: quick time 110 a minute; para 104: double quick 33 in at 165; para 101: "Common time will be employed only in the first and second parts of the School of the Soldier ... he will be practiced only in quick time, the double quick time, and the run." (Casey 1862 the same) | A | **change**: field manoeuvre was quick time, 1.30 m/s; 1.07 is the recruit's common time only; double quick 2.31 m/s |
| C1 British ordinary time | 0.95 | Dundas (1792) sect. 1: "The length of each pace, from heel to heel, is 30 inches, and the recruit must be taught to take 75 of these steps in a minute"; quick time "108 steps in the minute"; "QUICKEST TIME (120 in the minute)" | A | **holds** (0.953); quick 1.372, quickest 1.524 |
| C1 French pas ordinaire | 0.82 | Règlement 1791 not reached | D | **no source found** |
| C11 hoplite gear | weights and energies D | aspis ~0.9-1.0 m, ~7 kg; Corinthian helmet 2-2.4 kg; bronze cuirass 5.6-6 kg (general secondary works as cited); Jarva, Schwartz, Krentz, Blyth not reached | C | **no source found** for the energies |
| N16 1863 `pursue_m` | 150 | Chamberlain's report (OR I/27/1 pp. 622-627): "now not 30 yards away"; "swept the valley and cleared the front of nearly our entire brigade"; no yardage | A | **no source found** (a distance; the valley is the measure: from the map) |
| N15 1863 note "~100 prisoners" | ~100 | Chamberlain: "Four hundred prisoners, including two field and several line officers, were sent to the rear."; went in with "386, all told"; lost "136" | A (a claim) | **change the note** to 400 claimed (likely inflated; Oates: 90 missing for the 15th Alabama) |
| N16 Napoleonic `pursue_m` | 40 | Bugeaud via Oman: the British "did not pursue their advantage for more than some hundred yards" | A as quoted (B) | **change to ~90 m** (a few hundred yards at most; a line's pursuit) |
| O4 vedette withdraw / retire | 350 / 250 | Mahan (1864) para 242: cavalry vedettes "from 600 to 800 paces in advance" of their posts; para 262: "no post should ever retire before an inferior force ... the officer should draw in his sentinels as skirmishers, and retire upon the grand-guard" | A | **no figure for withdraw**: the vedette falls back to its post 600-800 paces (430-640 m) behind; 350/250 stay D |
| O5 gaits | walk 1.8, gallop 5.4 m/s | Cooke (1862): "The walk should be at the rate of three and three-fourths miles an hour, the trot seven and a half miles an hour, and the gallop ten miles an hour." | A (transcription) | **change**: walk 1.68, trot 3.35, gallop 4.47 m/s (drill rates; a courier's best pace not stated, 5.4 stays D for him) |
| O1 report at once | true | Mahan para 257 (the officer): "Accurate written reports should be promptly sent to the officer in command, in the rear"; the 9th NY's order (Cheney p. 106, via the band agent): a vedette "not to fire ... but to send a man each direction to notify the line and the reserve" | A | **holds** (partly) |
| MK2 Mark I `cross_mps` | 0.335 | Fuller (1920) p. 49: "The Mark I tank could move over flat ground at 100 to 120 yards a minute, over ground intersected by trenches at 30 to 40 yards a minute, and at night time at 15 yards a minute." | B | **change to ~0.5 m/s** across trenches by day (0.46-0.61); 0.23 at night; 1.5-1.8 on flat ground |
| MK4 Mark I plate | 6-12 mm, quality 0.8 | Fuller p. 49: "the maximum thickness of its armour being 12 mm."; n.: "The sponsons of the Mark I were only 10 mm. armour and not proof against A.P. bullets." | B | **holds** (12 mm; sponsons 10 mm; not proof against AP) |
| V6 Mark I `wire_lane_m` 2.5 | 2.5 | Fuller p. 49: "crushing down two paths through them which were passable by two single files of infantry"; the 8 ft 4 in width not found | B | **change**: two track-width lanes, not one 2.5 m lane (the hull width unverified) |
| V3 / V4 / V5 | see §7.3 | Mark I trench 3.0 -> 3.5, step 1.37 -> 1.52, slope 22 -> 26.6 deg; Panther trench 1.9 -> 2.45; BMP-1 2.5 -> 2.0; T-62 2.85 -> 2.8; M4A3 2.26 holds; Pz IV 2.2 holds (C); Mark I MTBF 2.5 holds | A-C | §7.3 |
| Y9 / S4 training months; Y10 berm size; docs/35 | | docs/35 §9: berms loose, ~1.2 m of earth passed; the hulls 20-60 deg off west; crews in bunkers adjacent | A/B | see docs/35 §9.2 |
| J1-J3, H1-H6 (senses) | | §9 | | |

**For the ledger owner.** Rows whose state can move on this evidence alone: G15 (StuG change; M4
now A), G5 (two Soviet changes, A/B), T15 (sourced at first hand), I6 (the US-German difference has
no source: one value, from FM 7-10 and H.Dv. 130/2a, ~400-460 m, and still "on the leader's order"),
G1/MK1 (eye range error 0.11 -> 0.21-0.25, the largest single change in this sweep; it moves
every 1944 tank fight), C1 (quick time 1.30 m/s is the drill-book field pace: C1's slope workaround
should be measured against 1.30, not 1.07), O5, MK2, the Mark I mobility (§7.3).

## 11. Bows against armour

**For the mechanism.** This sheet covers a missile that is slow and heavy: 45-55 m/s, 50-100 g, and several seconds of flight at long range. It loses little speed but drops steeply, so at long range it arrives plunging. Archers shoot it at a rate limited by fatigue and by the arrows they carry, at men in plate, mail, padded textile or no armour. The simulator's generic weapon model (muzzle energy, drag, probability of hit) and its protection by body region (built for hoplites) would use these numbers as follows:
- (i) launch speed, arrow mass and a drag fitted to the known maximum range;
- (ii) the impact angle, which grows fast beyond ~150 m and decides between ricochet and bite on plate;
- (iii) a perforation threshold in joules for each armour type, thickness and metal quality;
- (iv) the residual depth beyond the last layer as the wound criterion, because padding under mail turns a perforation into a bruise;
- (v) a rate of shooting with a burst and a sustained value, against a finite stock per archer.

**Key result.** Plate of 1.5-2 mm in good steel stopped war arrows except at short range on near-normal hits. The kill came from hits on unarmoured or thinner parts: limbs, face, joints, horses. Mail alone was defeated at short range. Mail over thick padding mostly was not.

### 11.1 The engineer's table

| quantity | value (range) | conditions | grade | key |
|---|---|---|---|---|
| draw weight, war longbow (16th c.) | 100-185 lbf (445-820 N); peak ~110 lbf (Mary Rose Trust) or 150-160 lbf (Hardy) | Mary Rose bows, estimated by modelling and from replicas; dissenters say 80-90 lbf | B (as cited) / C | MRT, SH, JHD |
| draw weight, 13th-c. military bow | 60-100 lbf (270-445 N) | from arrow socket diameters and the Waterford bow | B | JHD |
| war arrow mass | 50-100 g (53.6, 64, 95.9, 102, 124.7 g in tests) | heavy bodkin or broadhead, 11-13 mm shaft | B / C | MAG, WIKI, SOAR |
| launch speed | 43-62 m/s; typical 47-53 | 80 lbf: 53 m/s (50 g), 43 m/s (90 g). 144-150 lbf: 47-53 m/s with 96-102 g | B | WIL, MAG |
| launch energy | 70-135 J for war bows. Low end 37 J (72 lbf, measured). 80 lbf bow: 70-83 J | 150 lbf, 96 g: 135 J. 144 lbf, 102 g: 114 J | B | WIL, MAG, JHD |
| energy and speed at range (96 g, 150 lbf, Cd 1.1, model) | 25 m: 130 J, 52.1 m/s. 100 m: 118 J, 49.6. 150 m: 111 J, 48.1. 200 m: 106 J, 46.9. 250 m: 103 J, 46.4 | point-mass model fitted to 250 m maximum range at 43° elevation | B (model) | MAG |
| flight time | 25 m: 0.5 s; 100 m: 2.0 s; 150 m: 3.1 s; 200 m: 4.5 s; 250 m: 7.1 s | same model. Pope measured 2.2 s at 100 yd (light arrow, 65 lbf) | B / C | MAG, POPE |
| impact angle below horizontal | 25 m: 2.6°. 100 m: 11°. 150 m: 18°. 200 m: 27°. 225 m: 33°. 250 m: 52° | same model | B | MAG |
| speed loss near the bow | 0.10-0.18 m/s per m (light hunting arrows). Heavy war arrow in MAG's model ~0.04 m/s per m in the first 25 m | the two disagree. MAG's drag is fitted to range, KAR's is measured at 3-16 m | B | KAR, MAG |
| maximum range, war arrow | 210-270 m (230-250 yd PG; 250 m for 96 g; 267 m for 64 g from 170 lbf) | heavy arrows. Light 54 g arrow: 328 m from a 150 lbf replica | B / C | PG, MAG, WIKI |
| crossbow, steel prod | ~1,200 lbf over a 7 in draw. 85 g (3 oz) bolt to 460 yd (421 m). Military 15th-c. 370-380 yd (338-347 m) at 45°. "Point-blank" 65-70 yd | Payne-Gallwey's tests of originals | C (experimenter, 1903) | PG |
| crossbow bolt energy | ~190-200 J (90 lbf target crossbow 62 m/s, 100 g bolt: 192 J by calculation; a steel-prod replica 81 g at 69 m/s ~195 J) | short power stroke, so energy far below what the draw weight suggests | B (calc) / D (forum) | WIL, FOR |
| crossbow rate | 1 per min (windlass); 2 per 3 min (cranequin); drawing alone 12 s with a windlass | Payne-Gallwey's trials | C | PG |
| composite bow (Turkish) | 1-oz (28 g) iron-tipped war arrow to 280 yd (256 m) from bows "of only moderate power"; flight arrows 400-480 yd; heavy-arrowed Chinese/Tartar bows 250-260 yd | fast with light arrows ("velocity but not momentum": Pope) | C | PG, POPE |
| rate of shooting, sustained | 5-6 per min (heavy bow); 6-8 aimed | fatigue-limited; ~7 s for a heavy aimed shot (replica test) | B (as cited) / C | MAG, SH, SOAR |
| rate of shooting, burst | 10-12 per min often claimed. Up to 15 claimed in popular works | not sustainable beyond a minute or so | C / D | PG, SUD |
| arrows carried | sheaf = 24. 60-72 per archer in the battle line. 2 sheaves (48) at Agincourt | resupply from carts and by recovering enemy arrows (Towton) | B / C (as cited) | SH, RILEY |
| arrows allocated per campaign | 20 sheaves (480) per archer, 1415 (Mortimer). 51,350 sheaves bought 1341-1359 | stock in the train, not on the man | C (as cited) | RILEY, WADGE |
| plate perforation energy (normal hit, 64 g bodkin-type) | mild steel: 1 mm 55 J; 1.5 mm 110 J; 2 mm 175 J. Medium-carbon steel at 100 J: tip only 9 mm deep | lab tests on flat modern plate, normal impact | B | WIL |
| scaling with thickness | E ∝ t^1.6: doubling the thickness ~trebles the energy | Wierzbicki, via Atkins & Blyth | B | WIL |
| by metal quality (2 mm, normal) | wrought iron ~90 J; better iron/steel ~130 J; modern mild steel ~175 J; Milanese/Greenwich steel ~190 J; hardened (tempered martensite) 1.6 mm ~190 J, 2 mm >250 J (extrapolated) | derived tables attributed to Williams 2003 | D (forum, as cited, not verified; agrees with WIL at 1-2 mm mild steel) | FOR |
| breastplate thickness | 1.5-3 mm. Maximum ~2 mm in the 15th c., ~6 mm by the late 16th. Limb defences thinner. Plate could be half as thick in places | museum measurements | B | WIL, MAG |
| 2 mm medium-carbon steel plate vs 150 lbf heavy bodkin (model) | perforated out to 225 m at impact angles up to ~33°. Residual depth beyond the plate 14 mm (25 m) to 5 mm (225 m). At 52° (250 m) ricochet, no perforation. Needle bodkin: not perforated even at 25 m (the head folds) | ANSYS Autodyn simulation, Johnson-Cook model, normal plate | B (model) | MAG |
| plate vs 160 lbf longbow (physical test) | no perforation of a 15th-c.-type breastplate by wrought-iron or case-hardened bodkins; arrows striking below the plate went through the protection there | range given variously as ~10, 15 or 25 m | C (as cited) | TOD |
| thin plate (1.2 mm) vs ~75 lbf at 10 yd | bodkin shallow perforation; other heads none | steel heads | C (as cited) | BANE |
| riveted mail alone, ~70 lbf, 9 m (37 J) | perforated at "almost every shot". Depth >40 mm, "potentially lethal" | mild-steel riveted mail, M8 long bodkin | B | JHD |
| mail over linen, same bow (mean depth beyond the last layer) | 3 layers 45 mm; 5 layers 36 mm (45 mm waxed); 8 layers 25 mm (45 mm waxed); 24 layers waxed 5.6 mm (2 of 10 shots reached 12 mm) | 10 shots each. Criterion: >9 mm is a failure | B | JHD |
| padding needed under mail | 15 mm of compressed woven linen to keep depth ≤10 mm | 65 lbf bow | B | JHD |
| mail over 24 linen layers, 140 lbf, 10 yd | most bodkins through the mail, none through the linen | Loades | C (as cited) | WIKI |
| gambeson alone / riveted mail / coat of plates (~75 lbf, 10 yd) | >89 mm / 71 mm / bodkin 7.6 mm, broadhead none | Bane | C (as cited) | BANE |
| unarmoured flesh | soft-tissue penetration 17-60 cm; ribs always perforated; "every arrow wound carries a lethal potential" | 52 lbf longbow, pig carcasses, 8 m | B | KAR |

**Rule for the model.** Perforation if the arrow's energy, times cos(impact angle) or a ricochet cut-off near 35-50°, exceeds E0(material)·(t/1 mm)^1.6:
- E0 ≈ 30-40 J for wrought iron;
- E0 ≈ 55 J for mild steel or munition plate;
- E0 ≈ 60-80 J for good or hardened steel.

Then the residual depth beyond the plate and the padding decides the wound. Mail is a weak plate (perforated by 37 J). Its protection comes from the padding under it.

### 11.2 Sources and quotations

| quantity | value | source with page and URL | quotation | grade |
|---|---|---|---|---|
| Mary Rose draw weights, arrows | 65-175 lb, peak 110 | Mary Rose Trust, "Longbows and arrows", https://maryrose.org/discover/collections/the-weaponry-of-the-mary-rose/longbows-and-arrows/ | "There are 172 longbows (of 250 listed for the ship), over 2,000 complete arrows and about 7,000 fragments." "Draw-weights suggested are between 65 and 175 pounds, with a peak at 110 pounds." | B (museum) |
| Mary Rose draw weight (Hardy) | 150-160, range 100-185 lbf | Strickland & Hardy 2005, p. 17, as cited by Wikipedia "English longbow" | as cited, not verified | B (as cited) |
| Mary Rose median draw weight, arrow diameter | >100 lb median, some ≥160 lb; arrows 12-13 mm | Jones & Herbert-Davies, "Evaluation of Mail Horse-Armour", EXARC Journal 2022/1, https://exarc.net/ark:/88735/10624 (citing Hildred et al. 2011, pp. 616-618, 682) | "with general agreement that the median draw-weight was in excess of 100 lb and with some bows of 160 lb (712 N) or more" | B |
| 13th-c. bows | 60-100 lb | same | "military bows of the thirteenth century were perhaps in the range of 60 to 100 lb (270 to 445 N) draw-weight." | B |
| velocities, 80 lb yew (Bergman, McEwen & Miller 1988, Antiquity 62: 658-70) | 53 m/s (50 g), 43 m/s (90 g) | A. Williams, "What can scientific analysis tell us about the effectiveness of medieval arms and armour?", Wratislavia Antiqua, p. 171, https://wratislavia.antiqua.uwr.edu.pl/wp-content/uploads/sites/573/2025/02/10-What-can-scientific-analysis-tell-us-about-the-effectiveness-of-medieval-arms-and-armour.pdf | "from a yew longbow of 36 kg (80 lb) draw-weight, a 50g field arrow might travel at 53 m/sec, and a 90 g broadhead arrow at 43 m/sec. So these would have had an initial energy of 70 and 83 J respectively." | B (Bergman as cited by Williams) |
| crossbow (modern target) | 62 m/s, 192 J | same, p. 171 | "the velocity of a modern target bolt (62 m/sec) shot from a crossbow of 41 kg (90 lb) draw weight, so the initial energy of a 100 g bolt would have been 192 J." | B |
| upper launch energy | up to 200 J | same, p. 171 | "archers with powerful bows were able to shoot arrows at their opponents delivering as much as 200 J initially" | B (assertion) |
| plate perforation energy | 55/110/175 J at 1/1.5/2 mm | same, p. 172 | "an arrow would have needed 55 J to defeat 1 mm of mild steel plate (110 J to defeat 1.5 mm and 175 J to defeat 2 mm). This was an attack on flat plates struck normally, so that an addition has to be made for arrows striking a glancing blow." | B |
| medium-carbon plate | 9 mm tip penetration at 100 J | same, p. 172 | "Replacing the mild steel with a medium-carbon steel ... showed that an arrowhead with 100 J behind it would only penetrate by 9 mm." "Armour of quality was sold by Milanese armourers as 'proof against the crossbow' with good reason." | B |
| thickness law | t^1.6 | same, p. 172 | "Wierzbicki's equation relates the energy needed to pierce a metal plate with the thickness of the plate raised to the power of 1.6. In other words doubling the thickness of a plate trebles the work needed to pierce it (Atkins & Blyth, 2001)." | B |
| breastplate thickness | 1.5-3 mm; max 2 mm (15th c.) to 6 mm (late 16th) | same, p. 172 | "Breastplate thickness between 1.5 and 3 mm corresponds of course to an armour of comfortable weight. The limbs would have been protected with thinner armour. But there is a steady rise in the maximum thickness, from around 2 mm in the 15th to around 6 mm which is regularly found by the late 16th century." | B |
| plate tables by quality | see 11.1 | forum post attributing tables to Williams 2003 and Stretton, https://physicsforums.com/threads/arrows-vs-plate-armor-kinetic-energy-momentum-test-results.856971 | wrought iron "2mm = 87.5 J"; modern mild steel "1mm = 55 J ... 2mm = 175 J"; hardened "1mm = 82,5 J ... 1.6mm = 190 J". Stretton "penetrated a 1.6-1.8 mm modern plate with around 0.5 % carbon with a 124.74 gram arrow" "at 40.843 m/s,104.08 joule" | D (as cited, not verified) |
| ballistic table, 150 lbf, 96 g | Table 1 | Magier, Nowak, Merda, Żochowski, "Numerical Analysis of English Bows Used in Battle of Crécy", Problemy Techniki Uzbrojenia 142 (2/2017) pp. 69-85, p. 74-75, https://yadda.icm.edu.pl/baztech/element/bwmeta1.element.baztech-ebf88139-0751-4044-aac3-36d04a644b32/c/Analiza_numeryczna_Magier.pdf | "For the longbow with the pulling force of 150 lbf (667 N) the arrow gets a velocity of 174 fps (53 m/s) and the range of 250 m." "The required maximal range was achieved for the shooting elevation of 43° and drag coefficient 1.1." "kinetic energy at flying on the maximal range is lower by 21% than for the shot delivered at 25 m distance." Table 1 rows: "25 2,6 0,5 52,1 130,4 2,6" ... "250 43 7,1 46,4 103,4 52,1" (distance, elevation, time, speed, energy, impact angle) | B (model) |
| plate armour assumed | 2 mm, Re 200-300 MPa | same, p. 79 | "The thickness of armour in all analyses has to correspond to a specific value of the thickest breast plates used in the analysed period of time i.e. 2 mm. In reality some parts of the breast plates could be even two times thinner" | B |
| perforation by range | to 225 m; residual 14-5 mm | same, pp. 81-82 | "The Heavy War Bodkin head at the same conditions penetrates the armour and is stopped at the depth of ca. 24 mm"; "For impact angles of 52.6° (250 m range) the armour is not destroyed by any type of the head"; "the arrow heads ricochet from the armour surface"; "the depth of arrow head penetration is still low and falls between 14 mm for 25m and 5 mm for 225m distance." | B (model) |
| needle bodkin | no perforation | same, p. 81 | "In the case of Needle Bodkin head the armour is not pierced but only deformed plastically in the area of direct contact." | B (model) |
| rate | 5-6 per min; crossbow 2 | same, p. 70 | "a well trained English bowman ... shot up to 5-6 arrows per minute whereas a crossbowman could deliver at least two shots." | B (secondary statement) |
| draw weight | 300-500 N, max 800 N; range 320 m | same, p. 71 | "the force of pulling for the bow was averagely within the range of 300-500 N (maximally to 800 N)"; "range of a shot arrow could reach even 350 yards (320 m)" | B (secondary statement) |
| mail and padding, ~70 lb | >40 mm at almost every shot | Jones & Herbert-Davies 2022 (EXARC), citing D. Jones 2020 p. 169 | "When shot from a bow of moderate strength (about 70 lb, 311 N) an arrow with this head is capable of penetrating mail armour to a potentially lethal depth, exceeding 40 mm at almost every shot, unless there is a substantial thickness of padding beneath the mail." "with a bow of 65 lb (289 N) draw weight, a15 mm thickness of compressed woven linen under the mail was needed to prevent penetration exceeding 10 mm" | B |
| test energy | 37 J from 72 lb | same | "longbow of Pacific yew ... of 72 lb draw-weight at 27 inches ... This archer, bow and arrow combination delivers a kinetic energy of 37 J (Jones 2020, p. 160)." | B |
| mail + linen results | Table 3 | same, Table 3 | "3 No 10 10 9 5 4 2 0 45.2 62.2"; "8 No 10 10 1 0 0 0 0 24.8 25.5"; "24 Yes 2 0 0 0 0 0 0 5.6 5.75"; "With 24 layers of linen under the mail, the waxed arrowhead pierced the final layer on eight out of ten shots, with two shots reaching 12 mm." | B |
| bodkin metallurgy (Jones 1992) | iron, unhardened steel, hardened steel | same | "medieval bodkin points were made in iron, unhardened steel (Starley 2005) and also in fine-grained hardened steel (Jones 1992)." | B (Jones 1992 as cited) |
| textile and mail (abstract) | mail alone inadequate | D. Jones, "Experimental Tests of Arrows against Mail and Padding", Journal of Medieval Military History XVIII (2020) pp. 143-172, https://www.cambridge.org/core/books/abs/journal-of-medieval-military-history/experimental-tests-of-arrows-against-mail-and-padding/BEBF228DC18DB9A7F8CACE58AFAEA4C3 | "Penetration to a potentially lethal depth occurred at almost every shot" (abstract). Also (paraphrase): linen with cotton wadding best against bodkins; padding without mail poor against sharp-edged heads | B |
| Pope's mail test | through mail and 1 in of wood at 7 yd | S. T. Pope, Hunting with the Bow and Arrow (1923), ch. IV, https://www.gutenberg.org/ebooks/8084 (no page numbers in this edition) | "Indoors at a distance of seven yards, I discharged an arrow at it with such force that sparks flew from the links of steel as from a forge. The bodkin point and shaft went through the thickest portion of the back, penetrated an inch of wood and bulged out the opposite side of the armor shirt." Mail: "It weighed twenty-five pounds"; box "padded with burlap" | C |
| Pope, ballistics | 150 ft/s; 2.2 s at 100 yd; 25 ft-lb | same, ch. IV | "A light arrow from a heavy bow, say a sixty-five pound yew bow, travels at an initial velocity of one hundred and fifty feet per second, as determined by a stopwatch." "Shooting at one hundred yards, such an arrow is discharged at an angle of eight degrees ... Its time in transit is of approximately two and one-fifth seconds." "The striking force of a one-ounce arrow shot from a seventy-five pound bow at ten yards, is twenty-five foot pounds." | C |
| Pope, Turkish bow | velocity not momentum | same, ch. IV | "they are incapable of projecting heavier shafts to the extent of the yew long bow, that is, they can transmit velocity but not momentum" | C |
| crossbow draw and range | 1,200 lb, 460 yd | R. Payne-Gallwey, The Crossbow (1903), https://archive.org/details/TheCrossbowMediaevalAndModern (djvu text; page numbers not legible in the text layer) | "Shooting this crossbow from the shoulder, with a bolt 3 oz. in weight and 14 in. in length, I have attained a range of 460 yards"; "The total weight required to draw the string of its bow 7 in. ... is 1,200 lbs. or over half a ton!" "The ordinary military crossbow of the fifteenth century, with a thick steel bow, was able, if elevated to 45°, to propel its bolt from 370 to 380 yards. The so-called point-blank range of a weapon of this description, was from 65 to 70 yards." | C |
| crossbow rate; claim of 10-12 | 1 per min | same | "Various writers on archery and mediaeval warfare, have asserted that the longbowman was able to discharge ten to twelve arrows in the time taken by the crossbowman to shoot off one bolt. But the crossbow was not nearly so slow as alleged ... A military crossbow of the fifteenth century, 15 lb. in weight, can be discharged at a mark once in a minute." "bolts can be discharged from a windlass crossbow at the rate of one a minute, whilst with a cranequin crossbow, the rate of discharge is two bolts in three minutes." | C |
| longbow war range; composite | 230-250 yd; Turkish 280 yd | Payne-Gallwey, treatise on Turkish bows (appendix to Projectile-throwing Engines, 1907), https://archive.org/details/cu31924102030891 | "It is not probable that the English bowmen of mediaeval days were able to shoot the arrows they used in warfare farther than from 230 to 250 yards." "those of only moderate power are capable of sending an iron-shod arrow weighing 5s., or one ounce, to a distance of 280 yards." | C |
| ranges, replicas; rate; stock | 328 m / 250 m; 6 per min; 60-72 arrows; 7 s per shot | Wikipedia "English longbow", citing Strickland & Hardy 2005 pp. 18, 31 and Appendix; Loades 2013 p. 65; Soar et al. 2010 pp. 127-151; Wadge 2007 pp. 160-161 | as cited, not verified: 150 lbf replica, 53.6 g arrow 328 m, 95.9 g arrow 249.9 m. Gibbs, 64 g, 170 lbf: 267 m. Heavy bows not more than ~6 a minute. 60-72 arrows per archer. ~7 s to draw, aim and loose a heavy arrow. Stretton 102 g at 47.23 m/s, 113.76 J, brigandine perforated up to 40° from normal. Sheaves of 24; 51,350 sheaves 1341-1359 | B (as cited) |
| Loades, mail + linen | through mail, not linen | Loades 2013 pp. 72-73, as cited by Wikipedia "English longbow" | as cited, not verified: 140 lbf at 10 yd; most bodkins through riveted mail, none fully through 24 linen layers | C (as cited) |
| Bane tests | see 11.1 | M. Bane, "English Longbow Testing against various armor circa 1400" (2006), https://www.medievalists.net/2011/12/english-longbow-testing-against-various-armor-circa-1400/ and Wikipedia | figures as cited by Wikipedia, not verified. Bane cites Channel 4: "would dent the armour at 260ft, puncture it at 98ft" and "penetrate right through plate and underlying doublet coat to the flesh at 65ft"; Williams: "would only need to deliver 120 Joules to pierce the mail and padding underneath" | C |
| Tod's Workshop 2019 | no perforation of breastplate | Wikipedia "Bodkin point" (citing the video "Arrows vs Armour – Agincourt myth busting", 2019) | "Both wrought iron and case hardened arrows were shot at the target from a distance of 25 meters." "neither arrow type successfully penetrated the breastplate." (Wikipedia text, as cited, not verified; the blog https://todsworkshop.com/blogs/blog/arrows-v-s-armour-agincourt-myth-busting refused the fetch) | C (as cited) |
| wound ballistics | 45 m/s; 0.10-0.18 m/s per m; 17-60 cm | H. Sudhues, Wundballistik bei Pfeilverletzungen, Diss. Münster 2004, English abstract (same work as Karger, Sudhues, Kneubuehl, Brinkmann, J Trauma 45 (1998) 495-501), https://repositorium.uni-muenster.de/document/miami/d2b89d5d-7135-4e3c-a251-1f1b2fc5023b/SUDHUES.PDF | "The mean velocities recorded ranged from 45 m/s (longbow) to 67 m/s (compound bow). The excellent exterior ballistics of arrows results in only a small initial decrease in velocity of 0.10 to 0.18 m / s per meter." "In nonbone tissue, the penetration depth was substantial (17-60 cm)" "Flat bones such as ribs were always perforated." Longbow: "maximales Zuggewicht von 23,6 kg"; arrows 15-46 g | B |
| medieval text: penetration | oak door 4 fingers; thigh, armour, saddle, horse | Gerald of Wales, Itinerary through Wales (1188; tr. Hoare), Bk I ch. IV, https://www.gutenberg.org/ebooks/1148 | "the Welsh ... penetrated with their arrows the oaken portal of the tower, which was four fingers thick"; "wounded by an arrow, which passed through his thigh and the armour with which it was cased on both sides, and, through that part of the saddle which is called the alva, mortally wounded the horse." Bows "of wild elm ... not calculated to shoot an arrow to a great distance, but to inflict very severe wounds in close fight." | A (anecdote, close range) |
| Agincourt stock | 2 sheaves; 20 sheaves allocated | Country Life; Riley essay (core.ac.uk 41241324) citing Mortimer, via search snippets | as cited, not verified: "the archers planted their two sheaves of 24 arrows"; "twenty sheaves of twenty-four arrows per archer"; "up to six arrows per minute" sustained | C (as cited) |
| Towton (1461) | 28 skulls, 27 with perimortem injury; few projectile | Medievalists.net (2015) summarising Novak in Fiorato, Boylston & Knüsel (eds.), Blood Red Roses (2000; 2nd ed. 2007), https://www.medievalists.net/2015/02/23/week-medieval-manuscript-images-21/medieval-battle/ | "28 skulls were analyzed and 27 of them had injuries from the time of the battle." "13 individuals had wounds to the body." Search snippets (not verified): Novak 2007 found "only two of 12 puncture wounds" were projectile trauma; Holst & Sutherland (2014) reportedly none | C (as cited) |
| Visby (1361) | 1,185 individuals; 456 cutting, 126 arrow/bolt | same page, summarising Ingelmark in Thordeman, Armour from the Battle of Wisby (1939) | "1185 individual remains were uncovered"; "there were 456 cases of wounds caused by cutting weapons such as swords and axes, with another 126 cases of injuries from arrows or crossbow bolts." "Most of these injuries happened in the lower half of the body." | C (as cited) |

### What hit where

The two mass graves contradict any image of arrows as the main killer of armoured men in close battle:
- **Towton:** skulls dominated by blade and blunt trauma, and almost no positively identified arrow wounds. This is a selected grave of men probably killed in the rout, and arrows leave soft-tissue wounds that do not show on bone.
- **Visby:** arrow and bolt wounds are ~22 % of recorded weapon wounds (126 of 582 counted). The defenders were peasant militia in mail and coats of plates with little head protection, and crossbows were present.

Williams (p. 172) notes the many missile wounds to the face recorded when knights lifted their visors (paraphrase; Strickland & Hardy). For the model:
- Arrows against plate-armoured men work through the unarmoured share of the body, the face and visor, the horse, and suppression and fatigue. Perforation is not the main route.
- Against mail or padded men, arrows work by perforation at short range.

### Caveats
- **Disagreement.** Magier (a model) has a heavy bodkin perforating 2 mm plate out to 225 m with ≤14 mm residual depth. Williams (lab plates) puts the requirement at 175 J for 2 mm mild steel, more for good steel: no war arrow perforates beyond close range. Tod/Capwell/Gibbs (physical, 160 lbf) found no perforation of a period-type breastplate even at 10-25 m. Magier's plate is a soft steel (Re 200-300 MPa) and gives a small residual depth. The two can agree if "perforated" means a 5-14 mm tip behind the plate, stopped by the padding beneath. Treat Magier as the upper bound.
- **Launch energy spread.** Measured energies span 37 J (72 lbf; Jones) to ~135 J (150 lbf, 96 g; model) and are claimed up to 200 J (Williams; 160 J at point blank in an amateur test). Draw weight is the main uncertainty: the Mary Rose estimates themselves run 65-185 lbf.
- **Pope's conversion.** Williams' paper converts Pope's "20 ft. lbs" and "25 ft. lbs" to "~170 J" and "~212 J". This is an error: 25 ft·lbf ≈ 34 J. Pope's paraffin method is crude in any case. Do not use either figure.
- **Drag.** Karger's speed loss is for light hunting arrows close to the bow. Magier's drag is fitted to give 250 m, so his energy loss over the flight (21 %) rests on an assumed maximum range. The impact angle at long range, not the energy, is what defeats the arrow against plate.
- **Rates.** "10-12 a minute" traces to later writers (Payne-Gallwey already called it an assertion). Sustained rates in modern heavy-bow trials are 5-8 a minute. No medieval text giving a rate was reached, so no grade-A rate.
- **Medieval armour quality.** Medieval plate is heterogeneous (slag, delamination). Williams' modern-steel plates overstate the toughness of iron armour and may understate hardened Italian work.

### Not reached
- P. N. Jones, Materials Characterization 29 (1992) 111-117: bibliographic record only. Its finding is known only through Jones & Herbert-Davies 2022 (bodkins in iron, unhardened and hardened steel). No numbers.
- A. Williams, The Knight and the Blast Furnace (2003) §9: the per-quality tables were seen only in a forum transcription (D). The 1/1.5/2 mm mild-steel figures are verified in his later paper.
- Strickland & Hardy, The Great Warbow (2005), its appendix and the Pratt tests; Hildred (ed.), Weapons of Warre (2011): seen only as cited.
- Bergman, McEwen & Miller 1988 (Antiquity): only as cited by Williams and tDAR.
- The Tod/Capwell/Gibbs video and the Tod blog (blog refused the fetch). No peer-reviewed "Arms & Armour 2019" paper on that test was found; the test appears to be published only as video.
- Loades, Warbow / The Longbow (2013) and his TV tests; Selby's tests; the Rees/Liston gelatine work.
- Novak's chapter in Blood Red Roses (Towton counts only via a popular summary); Thordeman/Ingelmark 1939 (not on archive.org).
- A. Parkes' Southampton thesis on the Mary Rose bows (2025, eprints 500151): 403.

## 12. Single-shot breech-loaders and early repeaters, 1866-1880

**For the mechanism.** This sheet feeds the generic small-arms model: aimed and rapid rate of fire, reload, stoppage (extraction failure) rate and its growth with heat and fouling, cartridge and bullet mass, muzzle velocity, top sight graduation, and P(hit) by range and training, set against the hit rates seen in battle. It also gives two things the model needs for this period. First, **endurance of rapid fire**: the barrel heats until it cannot be held after about 4 min, and efficacy falls off with the duration of rapid fire. Second, **black-powder smoke**: a front firing rapidly is soon hidden in its own cloud, men lying down see under it, and fire sometimes stops until the smoke clears. Four findings stand out:
- **Peace and war differ about tenfold.** Contemporaries took 1 % hits in war against 10 % in peacetime experiments (Mayne 1888, pp. 144, 258; grade A/B as a statement of the doctrine of the time).
- **Few rounds were fired against charging Zulus.** British infantry fired few rounds per man in the Zulu battles: "not over 10 rounds a man" at Ulundi and Gingindlovu (Callwell, *Small Wars* 3rd ed. p. 396; grade B). The mass killing was done in 20-40 min at under 300 yd, and the enemy got no nearer than 20-30 yd.
- **The Little Bighorn extraction failure rate is measured.** It is about 5 % of carbines (2 % of cases), from the archaeology (Scott 2010, NPS Tech. Rept. 124, p. 102; grade B). It was "not significant to the outcome."
- **Long-range fire against dense columns worked.** Turkish Peabody-Martini fire was felt at 2,000-2,400 yd and losses became "considerable" at 1,700 yd (Todleben as quoted by Mayne pp. 250-251). St Privat's defenders ran out after about 90 rounds a man (Mayne p. 281).

### 12.1 The engineer's table

Velocities are converted from ft/s at 0.3048. Gr = grains (1 gr = 0.0648 g). The grade applies to the number in that cell. "D" means memory or an estimate, not verified, and is to be replaced when a manual is reached.

| weapon | calibre | bullet g | charge g | v0 m/s | top sight | aimed rate /min (trial) | rate in battle | stoppages | grade / key |
|---|---|---:|---:|---:|---|---|---|---|---|
| Martini-Henry Mk II rifle, Mk III Boxer-Henry cartridge (rolled brass) | .450 in (11.4 mm) | 31.1 (480 gr) | 5.5 (85 gr R.F.G²) | 401 (1,315 ± 25 ft/s; 396 in winter, 403 in summer) | 1,400 yd (backsight "only graduated up to 1,400 yards", 1888); 1,450 yd with the long-range side sight (D) | 17-18 (1870, as cited); 9 in a 4-min rapid burst with the Belgian single-shot (the nearest measured analogue) | Zulu War: ≤10 rounds a man per battle (Ulundi, Gingindlovu); 33 in 4 h (Kambula); Rorke's Drift ~15 an hour (C); 6/min "overheated" (Transvaal 1881, C) | extraction failure in heat and sand: "25-50 %" of rifles at Tofrek 1885 (C, as cited); jams at Tamai 1884 and Abu Klea 1885 (C) | A (TA 1877 pp. 8, 253-4); A/B (Mayne); C (Heptinstall) |
| Snider-Enfield (Boxer .577) | .577 in (14.7 mm) | 31.1 (480 gr, pure lead, hollow) | 4.5 (70 gr R.F.G.) | ~375 (~1,240 ft/s, D) | 1,000 yd (D) | ~10 ("upwards of ten", C); 14 (Snider naval, 1868 trial, timed over 20 rounds) | as Martini, slower by ~2/min | "the rifle constantly fouled and jammed" (1867, as cited); breech blown open by damaged cartridges (1868 trials) | A (TA p. 255); C |
| 1868 British trial rifles (Peabody; Alexander Henry's falling block, not B. T. Henry's repeater; Albini-Braendlin; Fosbery; Burton; Joslyn) | — | — | — | — | — | Peabody 16, A. Henry 16, Fosbery 14, Albini 14, Burton 13 and 11, Joslyn 10 (trial standard ≥14) | — | the Martini failed the sand test; its cartridges burst at the base | C (Heptinstall, Table 4, citing OSC Sub-Committee 12/02/1868) |
| Chassepot M1866 (paper cartridge, rubber obturator) | 11 mm | ~25 (D) | 5.6-5.7 | 420-436 (C; the brief's ~1,380 ft/s = 421 m/s lies in this range) | 1,200 m (D) to 1,600 m (C, Wikipedia): disputed; the Gras M1874 sight goes to 1,600 m (A/B, Mayne) | 7-12 (D) | Army of Metz 14-18 Aug: 25-30 rounds a man; St Privat defenders ~90 a man, then retired "purely for want of ammunition" | fouling: barrel and bolt "so fouled that the cartridges could not be put into the barrel" (Mayne p. 499, of both needle guns) | A/B (Mayne pp. 281, 499); C |
| Dreyse needle gun M1841/62 | 15.4 mm | ~31 (D) | 4.85 | ~300-330 (C, from "436 m/s, 33 % over the Dreyse") | 600 m (C); Prussians could advance to 400 yd, "the then maximum range of their rifle" (Mayne p. 91) | ~6 (British trials, C) | Germans fired 30,000,000 cartridges in 1870-71; XII Corps 6-15 rounds a man per battle | gas escape at the breech; fouling (Mayne p. 499) | B (Mayne pp. 91, 281); C |
| Mauser M1871 | 11 mm | 25 (D) | 5.0 (D) | ~430-440 (D) | fixed sight 0-270 m, flap 270-350 m, leaf above (Mayne p. 78); top 1,600 m (D) | 8-10 (D) | — | drawn brass cartridge: few extraction failures (Mayne p. 499, qualitative) | B (Mayne); D |
| Berdan II (Russia, 1870) | 10.75 mm | ~24 (D) | 5.0 (carbine 4.5, C) | ~430-440 (D) | 1,500 arshin (~1,070 m, D); a long-range sight was added after Plevna (C) | ~8-10 (D) | — | — | C / D |
| Peabody-Martini (Turkey, 1874) | .45 in (11.43 mm) | ~31 (D) | ~5.5 (D) | ~400 (D) | ~1,800 yd? (D) | as Martini | Plevna: "500 rounds per man" available in the works; fire felt at 2,000-2,400 yd, losses "considerable" at 1,700 yd | — | A/B (Mayne pp. 250-251, 258); D |
| Springfield M1873 "trapdoor" (.45-70-405 rifle; .45-55 carbine; copper cases) | .45 in | 26.2 (405 gr) | 4.5 rifle (70 gr); 3.6 carbine (55 gr) | 411 rifle (1,350 ft/s, C); ~370 carbine (D) | — | 8 (recruits) to 15 (experienced) (trials, C) | — | extraction failure **≈5 % of carbines** (2 % of recovered cases; 4.3 % of guns on the Custer field, 5.6 % at Reno-Benteen); warriors' .50-70 and Spencer ~8 % | B (Scott 2010 p. 102); C |
| Henry 1860 / Winchester 1866 (.44 Henry rimfire); Winchester 1873 (.44-40 CF) | .44 in | 13-14 (200-216 gr) | 1.6-1.8 (25-28 gr) | ~340-370 (D) | — | magazine 15 (Henry, C); 1868 trial for a single-loader n/a | Little Bighorn: ≥61 lever-actions at Reno-Benteen, ≥30 on Greasy Grass Ridge | — | B (Scott 2010 pp. 69, 76); C |
| Zulu trade guns (Tower and Brown Bess pattern flintlocks and percussion muskets), captured Martinis after Isandlwana | ~.75 in | ~30-35 (D) | — | ~300 (D) | none | 1-2 (D) | "firing wildly" (Ulundi); British loss at Ulundi 12 killed and 88 wounded | misfires (D) | A (Narrative p. 116); D |
| Gatling .45 (contrast) | .45 in | 31.1 (480 gr) | 5.5 | ~400 | — | — | — | figure of merit ~20 in at 500 yd | A (TA 1877 p. 258) |

**Accuracy (peace).** Martini-Henry figure of merit (mean deviation from the point of mean impact over 20 shots from a rest): **9-10 in** averaged over a year in all weathers, best 6.26 in. The Snider's is **15-16 in** (TA 1877 p. 255; the 500-yd proof test is on p. 310: condemn a Snider lot above 20 in; "The Martini-Henry should shoot about five inches better than the Snider"). Collective peace fire: an Austrian company (211 men) firing at a known 1,500 yd at a gun-battery target got **9 % hits**, and 11.5 % at 1,000 yd (Mayne p. 175). Contemporary rule: **1 % hits in war against 10 % in peace** (Mayne pp. 144, 258). Martini trajectory: greatest height 8.1 ft at 500 yd; the Snider's is 11.9 ft (TA p. 254 n.).

**Rapid fire and heat** (Belgian Albini trials, as reported by Mayne pp. 99-101). 100 men, aimed, as fast and as long as possible: an average of 35 shots in 5 min (7/min), with individual totals from 7 to 70. In 1883, at 250 m, 9 aimed shots a minute (36 in 4 min). The barrel "though hot, could be held" after 3 min, "but not so at the end of four minutes." Relative efficacy fell with longer rapid fire, from heat, fouling, smoke, fatigue and excitement, so "four minutes is the extreme limit during which a rapid fire can be kept up." For the model: rapid fire at 7-9/min for at most 3-4 min, then heat forces a stop or a slower rate; efficacy falls during the burst.

**Smoke.** "At the very shortest ranges, when rapid fire takes place, the whole front is soon covered with a cloud of smoke, which hides the enemy from view" (Mayne p. 71). The smoke disperses "from the lowest part", so men lying down can see when men standing cannot (Mayne, ch. I). "Several times during Zulu War battles it was necessary to cease firing for a few moments to allow the smoke to clear" (Knight, *Go To Your God Like a Soldier* p. 182, as cited by Rundgren 2020; not verified). The claim that "one or two volleys would be sufficient to obscure the target" on a still day is Knight's, unsourced (C).

**Battle hit rates (derived, D: the arithmetic is ours; the inputs are graded).**

| battle | rounds fired | enemy hit/dead | rounds per enemy killed | hits per round (if wounded ≈ 1-2 × killed) |
|---|---|---|---|---|
| Rorke's Drift, 22-23 Jan 1879 (~10 h, ~140 men) | ~20,000 (Knight, C); 19,100-29,000 (Rundgren, C) | ~400 bodies (Narrative p. 49, A); 351 buried (C); 500-600 (C) | ~33-80 | ~2-6 % |
| Ulundi, 4 Jul 1879 (~25-40 min of fire; 4,166 Europeans, 12 guns, 2 Gatlings) | ≤10 rounds a man (Callwell, B), so ≤~35,000-40,000 rifle rounds | ≥1,500 dead "estimated" (Narrative p. 117, A), many killed in the lancer and mounted pursuit | ≥~20-25 (upper bound on rifle effect) | ≤~4-8 % |
| Kambula, 29 Mar 1879 (4 h) | 33 rounds a man; ~40,000 by ~1,200 infantry (Wood, as cited by Knight, C) | up to ~2,000 (C) | ~20 | ~5-10 % |
| Gingindlovu, 2 Apr 1879 | under 7 rounds a man (60th), 16 (marines) (Hutton, as cited, C) | 61 dead within 500 yd of one face (C) | ~80 (Knight's calculation, C) | ~1-3 % |
| Franco-Prussian War, whole war | 30 million German rifle cartridges (Mayne p. 281) | 35,000 French killed or died of wounds (all arms) | ~1,300 "by weight", artillery converted to bullets (Mayne p. 258 n., citing *La Nature* 1885) | ≪1 % |
| Solferino 1859 (muzzle-loader contrast) | 8,400,000 Austrian shots | 2,000 killed, 10,000 wounded | 4,200 per kill, 700 per wound (Mayne p. 258 n.) | ~0.15 % |

**Ammunition carried and supply (British, 1879).** 70 rounds a man in pouches: the force left camp "each carried one day's cooked rations and 70 rounds of ammunition" (Isandlwana, Narrative p. 31). "the usual 70 rounds in their pouches" (Intombe, Narrative p. 70). Reserve: Grierson gives 150 a man in all, with sacks of 300 in the carts (C, as cited). A wooden ammunition box with Martini-Henry cartridges weighs about 78 lb, 70 lb with Snider (TA 1877 p. 81). The box holds 600 rounds (C: inferred from "a box and a half (900 rounds)"). The *Field Force Regulations* 1878-79 were not reached.

### 12.2 Sources and quotations

| quantity | value | source with page and URL | quotation | grade |
|---|---|---|---|---|
| M-H bullet, charge | 480 gr, 85 gr R.F.G² | TA 1877 p. 253, https://archive.org/details/TreatiseOnAmmunition1877 | "The bore of the Martini-Henry rifle is ·45"; the bullet is made of lead hardened with tin, 1"·27 long, weight 480 grains"; "The charge is 85 grains R.F.G²." | A |
| M-H case | rolled brass 0.004 in | TA 1877 p. 253 | "The case is formed of two turns and a ·5" overlap of ·004" brass." | A |
| M-H cartridge in heat | weakness in moist heat | TA 1877 p. 254 | "The cartridge is found to stand rough usage and wet well, what tries it most is a moist hot climate" | A |
| M-H Mk III approval; Mk IV | 10/8/78; 410 gr, withdrawn | TA 1877 p. 254 | "Mark III. is the present service pattern, and was approved on 10/8/78." | A |
| M-H v0 | 1,290-1,340 ft/s | TA 1877 p. 8 | "to give a muzzle velocity, when fired from a Martini-Henry rifle, of between 1,290 and 1,340 feet per second,a velocity of 1,315 ft. ± 25 ft." | A |
| v0 by season | 1,323 / 1,300 ft/s | Mayne, *Infantry Fire Tactics*, 2nd ed. 1888, p. 36, https://archive.org/details/infantryfiretact00mayn | "the mean muzzle velocity of the Martini-Henry ritle from April to September was 1,323 f.s., while from October to March it was only 1,300 f.s." | A/B |
| figure of merit | M-H 9-10 in; Snider 15-16 in | TA 1877 p. 255 | "The figure of merit of the Snider is from 15" to 16", that of the Martini-Henry from 9" to 10". This is taking an average of the shooting throughout the year in all weathers. Under favourable circumstances the Martini has given as low a figure as 6"·26." | A |
| trajectory | 8.1 ft vs 11.9 ft at 500 yd | TA 1877 p. 254 n. | "At 500 yards range the greatest height of the Martini-Henry trajectory is 8·1 feet ... The greatest height of the Snider trajectory at the same range is 11·9 feet" | A |
| Gatling FoM | ~20 in at 500 yd | TA 1877 p. 258 n. | "The ·45" Gatling at 500 yards gives an average figure of merit of about 20 inches." | A |
| Snider cartridge | .577, 480 gr, 70 gr | TA 1877 p. 255 | "The diameter of the bore is ·577", the diameter of the bullet is ·573" ... The charge is 70 grs. ... of R.F.G."; "The bullet is made from pure lead, weight 480 grs." | A |
| ammunition box | ~78 lb | TA 1877 p. 81 | "The box weighs about 70 lbs. when packed with Snider cartridges, and 78 lbs. with Martini-Henry cartridges." | A |
| M-H backsight | to 1,400 yd | Mayne 1888, Notice on the 2nd ed. (front matter) | "our backsight is only graduated up to 1,400 yards !" (the French Gras: "1,600 metres") | A/B |
| rapid fire, heat (Albini) | 35 shots in 5 min; 9/min; ≤4 min | Mayne pp. 99-101 | "the average per man was 35 shots in five minutes"; "at the end of three minutes, the barrel, though hot, could be held, but not so at the end of four minutes"; "fired nine shots a minute, or thirty-six in four minutes"; "four minutes is the extreme limit during which a rapid fire can be kept up" | A/B (a Belgian trial, reported) |
| decline of efficacy | qualitative | Mayne pp. 100-101 | "the relative efficacy of fire diminishes with the greater duration of the fire. This is due to the heating of the barrel ... to the fouling of the barrel, to the accumulation of smoke which made it harder and harder to aim, to the fatigue of the men" | A/B |
| smoke | front hidden | Mayne p. 71 | "the whole front is soon covered with a cloud of smoke, which hides the enemy from view" | A/B |
| war vs peace hits | 1 % / 10 % | Mayne p. 258 (also p. 144) | "The proportion accepted abroad is 1 per cent, in war, or 10 per cent, in peace experiments." | A/B |
| collective fire trial | 9 % at 1,500 yd, 11.5 % at 1,000 yd | Mayne p. 175 | "a company of 211 infantry fired at 1,500 yards (the range being known) ... Ten rounds were fired by each man in 3½ minutes. 189 balls, or 9 per cent, struck the targets ... At 1,000 yards they obtained 11·5 per cent. of hits." (189 of 2,110 is 9 %, so "211" is the company's strength) | A/B |
| shots per kill 1859, 1870-71 | 4,200 and ~1,300 | Mayne p. 258 n. | "at Solferino, it is estimated that 8,400,000 shots were fired by the Austrians ... 4,200 shots were required to kill, and 700 to wound one man"; "with an expenditure of thirty million rifle bullets and 362,000 artillery projectiles, the French lost 35,000 killed ... reducing the average number of shots required to kill a man to 1,300" (OCR uncertain in the figures 362,000 and 1,300) | B (secondary, via *La Nature*) |
| Gravelotte cause of loss | 94 % by infantry fire | Mayne p. 249 n. | "At the battle of Gravelotte, on the 18th Aug., 1870, of the German losses, 94 per cent. were due to the French infantry fire, 5 per cent. to artillery fire, and 1 per cent. to swords, lances and bayonets." | B |
| French rounds per man | 25-30; St Privat ~90 | Mayne p. 281 | "the French Army of Metz, during the three days of the 14th, 16th and 18th August ... expended 25 to 30 rounds per man, but the troops defending St. Privat fired away all their cartridges (90 rounds per man), and had to retire purely for want of ammunition." (OCR "1^90"; read as 90) | B |
| German expenditure | 30 M; XII Corps 6-15 a man | Mayne p. 281 | "the Germans expended 30,000,000 cartridges"; "The XII. German Corps fired in various battles from 6 to 15 rounds per man, using short range fire only" | B |
| Guard at St Privat | ~8,000 of 18,000; 6,500 men + 240 officers "within half an hour" | Wikipedia, Battle of Gravelotte (citing Howard); cheminsdememoire.gouv.fr | as cited, not verified. The "8,000 in twenty minutes" appears only in popular sites. | C |
| Dreyse range | 400 yd | Mayne p. 91 | "this infantry could always advance up to 400 yards, the then maximum range of their rifle" | B |
| fouling of needle guns | qualitative | Mayne p. 499 | "the barrel and breech-action became so fouled that the cartridges could not be put into the barrel, and the working of the bolt became so laborious as to "utterly destroy the steadiness of a man's hand ..."" | B |
| rolled vs drawn case | extractor | Mayne p. 499 | "a solid-drawn cartridge case is known to require a stronger extractor than the rolled sheet brass ones that we use" | B |
| Plevna long-range fire | 2,000-2,400 yd; 1,700 yd | Mayne p. 250 (quoting Todleben) | "at even 2,500 yards the effect of infantry fire began to be felt" (OCR "'2,o00"; 2,000 or 2,500); "the fire of the Turkish infantry fell like a hail at distances over 2,400 yards ... Divisions of 10,000 men were reduced to 4,000 or 5,000 men." "At 1,700 yards the losses from this fire became considerable" | B (Todleben as quoted) |
| Turkish rifle and training | Peabody-Martini, untrained | Mayne p. 251 | "The Turkish infantry were armed with a good rifle (the Martini-Peabody), but were essentially uninstructed — a large proportion of them being even perfectly ignorant of the proper use of the sights" | B |
| Plevna supply | 500 rounds a man | Mayne p. 258 | "such a supply of ammunition as the Turks had at Plevna (500 rounds per man)" | B |
| Winchester accuracy | more accurate, higher trajectory | Mayne p. ~12 | "In some French experiments it was found that the Winchester rifle was more accurate than the French rifle, but it has a much higher trajectory" | B |
| 1868 rapidity | Peabody 16 ... Snider 14 | Heptinstall 2016 (MA thesis, Huddersfield), Table 4, https://eprints.hud.ac.uk/id/eprint/30321/ | table, citing "Mcanlis, Crofts, Rapidity Tests, Special Sub-Committee (12/02/1868)"; "the competition standard requiring a score of at least fourteen rounds per minute" | C (the OSC report itself not reached) |
| M-H rate | 17-18/min | Heptinstall pp. 75-76, quoting W. Marshall, *Comparative Merits of the Martini Rifle* (1870) pp. 3-4 | "from seventeen to eighteen shots per minute could be fired, and a good aim taken" | C (as cited) |
| Snider rate | ~10/min | Heptinstall (Snider chapter) | "Proficient users could achieve upwards of ten rounds per minute by firing in this manner" | C |
| Snider jams | qualitative | Heptinstall, citing IGM Hay 1867 | "the rifle constantly fouled and jammed" | C (as cited) |
| Sudan jams | 25-50 % at Tofrek | Heptinstall, citing Jones and Welch, *A Cultural History of Firearms in the Age of Empire* pp. 243-244 | "Martini-Henry's jammed in Tamai in 1884, Abu Khea in 1885 and Tofrek in 1885 (in the latter as many as half of the British rifles jammed.)" | C (as cited, not verified) |
| overheating, Transvaal | 6/min | Heptinstall, citing Laband, *The Transvaal Rebellion* (2005) p. 29 | "The rifle often overheated, limiting its rate of fire to a mere six rounds per minute" | C (as cited) |
| rounds carried | 70 | Narrative of the Field Operations connected with the Zulu War of 1879 (WO 1881), p. 31, https://archive.org/details/zuluwar1879 | "each carried one day's cooked rations and 70 rounds of ammunition" | A/B |
| | 70 in pouches | Narrative p. 70 (Intombe) | "who had the usual 70 rounds in their pouches" | A/B |
| Rorke's Drift Zulu dead | ~400 | Narrative p. 49 | "at Isandhlwana not less than 1,000 fell, while at Rorke's Drift about 400 bodies were found round the post" | A/B |
| Rorke's Drift rounds | ~20,000 in ~10 h | Knight, reproduced at https://www.1879zuluwar.com/t4846-old-steady-shot-firepower | "the defenders fired off nearly 20,000 rounds in ten hours, killing some 600 Zulus"; "rather less than 15 rounds per man per hour" | C (Chard's report not reached) |
| | 19,100-29,000; 351 buried | Rundgren 2023, https://www.theheritageportal.co.za/article/british-ammunition-expenditure-kill-ratio-battles-isandlwana-and-rorkes-drift | "British ammunition expenditure was 19100 rounds"; "some 351 dead Zulus were buried"; "each Zulu death required, on average, about 80 shots" | C |
| Ulundi force | 4,166 Eur., 958 native, 12 guns, 2 Gatlings | Narrative p. 114 | "a total strength of 4,166 European and 958 native troops, with 12 guns and 2 Gatlings" | A/B |
| Ulundi closest approach | 30 yd | Narrative p. 116 | "at no point did they succeed in approaching nearer than 30 yards"; "The Zulus, firing wildly, pressed forward in their usual loose order" | A/B |
| Ulundi losses | 12 k, 88 w; Zulu ≥1,500 | Narrative p. 117 | "The British loss this day amounted to 12 killed and 88 wounded, and that of the Zulus, whose force is set down at 20,000, was estimated at not less than 1,500." | A/B |
| Gingindlovu closest | 20 yd | Narrative (Gingindhlovu, 2 Apr 1879; page not read) | "pushing on in spite of the deadly fire of breech-loaders and Gatlings, at some points got to within 20 yards of the shelter trench" | A/B |
| rounds a man, colonial battles | ≤10 | Callwell, *Small Wars*, 3rd ed. 1906, p. 396, https://archive.org/details/in.ernet.dli.2015.201641 | "At the actions in Ulundi, Ginghilovo and Ahmed Khel, all of them fights where the enemy showed daring and resolution in attack, the expenditure was not over 10 rounds a man. At Charasia the 72nd fired 30 rounds a man"; "At El Teb the troops most committed fired about 50 rounds a man" | B |
| Kambula | 33 a man in 4 h | Wood, *From Midshipman to Field Marshal* (1906), as cited by Knight (forum reproduction above) | "the Line Battalions were very steady, expending in four hours an average of 33 rounds per man" | C (as cited) |
| Zulu use of captured rifles | qualitative | Narrative (Zulu statement, Isandlwana) | "we broke up the ammunition boxes, and took out all the cartridges. We practised a great deal at our kraals with the rifles and ammunition. Lots of us had got the same sort of rifle that the soldiers used" | A (participant, as recorded) |
| LBH firearm types | 47 types; ≥371 guns; >300 warriors' guns | Scott, *Uncovering History* (NPS Midwest Archeological Center Tech. Rept. 124, 2010) pp. 96-100, https://www.npshistory.com/series/archeology/mwac/tech/124.pdf | "The Little Bighorn firearms analysis has identified 47 different types of guns used by the Indian warriors"; "evidence for the use of over 300 specific and individual firearms by the warriors"; "evidence for at least 371 individual guns among the forty-seven firearm types" | B |
| LBH case shares | .44 Henry/Win 27 %; .45-55 54 % | Scott 2010 p. 100 | "The .44-caliber Henry and Model 1873 Winchester cases represent about twenty-seven percent of the total, and .45-55 Model 1873 Springfield cases account for another fifty-four percent" | B |
| repeaters at Reno-Benteen | ≥61 | Scott 2010 p. 69 | "The .44-caliber cases represent at least sixty-one individual lever action repeating guns that were used in the fighting around Reno-Benteen." | B |
| Greasy Grass Ridge | ≥55 guns, ≥30 lever-actions | Scott 2010 p. 76 | "At least thirty .44-caliber rimfire lever action weapons ... a total of at least 55 different firearms." | B |
| Springfield extraction failure | ~5 % of guns | Scott 2010 pp. 101-102 | "He found three cases out of 1625 he examined had evidence of extraction problems"; "two percent of the total number of archeologically recovered specimens"; "This yields an average of five percent as an overall failure rate"; "about thirty of the total battle carbines would have been involved"; "extraction failure did occur, but not in large numbers ... it was not significant to the outcome of the battle." | B |
| Springfield rate, v0 | 8-15/min; 1,350 ft/s | Wikipedia, Springfield Model 1873 | "the average rate of fire for the Springfield was 8 rounds per minute for new recruits and 15 rounds per minute for experienced soldiers"; "a muzzle velocity of 1,350 feet per second" | C |
| Chassepot vs Dreyse | 436 m/s; sights 1,600 m vs 600 m | Wikipedia, Chassepot | "the Chassepot ammunition had more gunpowder (5.68 grams vs 4.85 grams), resulting in higher muzzle velocity (436 meters per second, 33% over the Dreyse)"; "the sights on the Chassepot could be elevated up to 1,600 meters, while the maximum sight setting of the Dreyse was only 600 meters" | C |
| Mauser M1871 sights | 0-270 m, 270-350 m | Mayne p. 78 (German regulations) | "The fixed sight can be used for all ranges between 0 and 270 metres: the flap sight between 270 and 350 metres." | B |

**Caveats.**
- The Zulu-war "hits per round" rows are our own arithmetic on graded inputs (D). Dead counts include men killed by guns, Gatlings, lances and the pursuit (Ulundi), and bodies were counted round a post after a night fight (Rorke's Drift). The two Rorke's Drift expenditures (20,000 and 19,100-29,000) both come from the same few lines of Chard. Rundgren argues that much of the ammunition was dropped or lost rather than fired.
- The Belgian rapid-fire figures are for the Albini, a single-shot rifle like the Martini. Use them as the endurance curve for every single-loader in this sheet unless a better curve is found.
- Mayne's page numbers are read from the OCR page markers and may be one page out where marked "~". The OCR of some figures is poor: "2,o00" yd (2,000 or 2,500); "1^90" (read as 90); "1,:U)0" (read as 1,300); "211" vs 2,110 shots.
- The Chassepot top sight is disputed: 1,200 m (the brief, D) against 1,600 m (Wikipedia, C; the Gras's is 1,600 m in Mayne). The rear sight of the M1866 needs a French manual.
- The Isandlwana "screwed boxes" question is **not settled here**. The Narrative records only that companies held "till, their ammunition being expended, they were overpowered" (p. 32). From a forum, unverified: Snook "couldn't open" a replica; a Knight and Pollard TV reconstruction splintered the lid and bent the screw. Rundgren (C) and Pollard (as cited) reject the myth. The 2009/2011 tests on Mk V/VI boxes were not reached as documents.
- The Sudan jam rates (25-50 % at Tofrek) come from a cultural history via an MA thesis: two removes from the reports.

**Not reached.** The *Text Book of Small Arms* 1884/1888 (not on archive.org under that title; HathiTrust refused automated access). *Musketry Regulations* 1879/1887. The Ordnance Select Committee reports 1868-71 (seen only through Heptinstall). *Field Force Regulations, South Africa* 1878-79. Chard's report (RCT VIC/MAIN/O/46; TNA). Knight's and Castle's books directly. Wawro 2003 and Howard 1961. The German General Staff official history (no archive.org hit in this session). Scott, Fox, Connor and Harmon 1989 (archive.org lending only; Scott 2010 was used instead). French and Russian regulation manuals for Chassepot, Gras and Berdan sight tables and trial hit rates. The Hythe figure-of-merit-by-range tables for 100-800 yd (TA 1877 gives the method, p. 260, and the proof standard, but no table by range).

## 13. Movement on snow; cold

For the mechanism. Four things in the simulator would use this sheet. (1) The movement model (pace from going, slope and load) needs a snow layer: depth, kind (unbroken, broken trail or track, crust) and the means of moving (foot, snowshoe, ski, ski towed, sled, horse, vehicle). Speed then comes from a fixed effort through the Pandolf equation with a snow terrain factor, checked against the field rates of the manuals of the time. (2) The cold state of a man: hands (dexterity, rate of fire, grenade range), feet (frostbite, a non-battle loss that is a share of the force per day or week), and the time he can lie still. (3) Weapons in cold: stoppage rate, and the first rounds after a weapon has stood in the cold. (4) The senses: snow absorbs sound near the ground, but still cold air carries it; tracks last and show from the air; falling snow has an extinction; breath, muzzle blast and fires make vapour plumes that betray a position; light at high latitude in winter is short. The map format has no snow today. It needs, per cell, snow depth (cm), the foot's sinkage or the snow's density, and whether there is a crust or a broken trail.

### 13.1 The engineer's table

Unit conversions are mine: 1 mph = 1.609 km/h; 1 in = 2.54 cm; 1 lb = 0.4536 kg.

| quantity | value (range) | conditions | grade | source key |
|---|---|---|---|---|
| On foot, snow < 30 cm (12 in), cross-country | 1.6-3.2 km/h (1-2 mph) | flat or gently rolling, rifle and packed rucksack | A | FM31-70 ¶88c(2) |
| On foot, snow < 30 cm, broken trail | 2.0-3.2 km/h (1¼-2 mph) | same | A | FM31-70 |
| On foot, snow > 30 cm, cross-country (unbroken) | 0.4-1.2 km/h (¼-¾ mph) | same | A | FM31-70 |
| On foot, snow > 30 cm, broken trail | 2.0-3.2 km/h (1¼-2 mph) | same | A | FM31-70 |
| Snowshoes, cross-country / broken trail | 1.6-3.2 / 3.2-4.0 km/h (1-2 / 2-2½ mph) | same | A | FM31-70 |
| Skis, cross-country / broken trail | 1.6-5.6 / 4.8-5.6 km/h (1-3½ / 3-3½ mph) | same | A | FM31-70 |
| Skijoring (skiers towed by vehicles) | 8-24 km/h (5-15 mph), by terrain; to 48 km/h (30 mph) on a beaten track | towed behind a cargo carrier | A | FM31-70; FM70-15 app II ¶40 |
| German ski march, difficult terrain, moderately deep snow | small units 3.2-4.0 km/h (2-2½ mph); large units 2.4 km/h (1½ mph) | Finland and North Russia, 1941-44 | B | PAM20-291 p.72 |
| German foot march, same conditions | 0.8 km/h (½ mph); 0.54 km/h (⅓ mph) with loads or casualties | same | B | PAM20-291 p.72 |
| Foot marches by snow depth (thresholds) | 50 cm (20 in): slow; > 50 cm: exhausting; > 100 cm (40 in): foot and wheeled movement impossible | Russia, 1941-45 | B | PAM20-291 pp.7-8 |
| Snowshoe troops, standard of proficiency | 16-19 km/day (10-12 mi) carrying 23 kg (50 lb) on a packboard, over easy terrain, making and breaking camp | US, 1944 | A | FM70-15 ¶39 |
| Breaking trail | rotate the lead man; "a relief may become necessary every 300 feet" (≈ 90 m) in very deep, heavy snow; a trail-breaking detail is a leader and 6-10 men; it starts ahead of the column by about ½ h for each 3 miles (4.8 km) | ski units | A | FM70-15 app II ¶47 |
| Load a man can carry on foot in winter and still be effective | 29-34 kg (65-75 lb); the combat load in moderate cold is about 29 kg (65 lb), against 18-20 kg (40-45 lb) in temperate zones; a further 20-25 kg (45-55 lb) in extreme cold, to be carried by transport | US, 1959 | A | FM31-70 ¶6 |
| Snow terrain factor for the Pandolf equation | η = 1.30 + 0.082·D, D = depth of the footprint (cm): 10 cm → 2.1; 15 → 2.5; 25 → 3.35; 35 → 4.2 | walking in boots; the original data are from Pandolf, Haisman & Goldman 1976 | B | Knapik 1996 p.6-7; Wikipedia (as cited) |
| Pandolf at fixed effort (my computation) | with the effort of a march on a road at 4.8 km/h held fixed, speed on the flat ≈ 4.8/√η km/h: footprint 10 cm 3.3 km/h; 20 cm 2.8; 30 cm 2.5; 40 cm 2.25. On a 5 % grade: 1.8 / 1.4 / 1.15 / 1.0. On 10 %: 1.15 / 0.86 / 0.68 / 0.57 | W = 75 kg; the speeds do not depend on the load L when the effort is the one for that load on a road | derived | §13.3 |
| Measured energy per metre walked in snow (Heinonen 1959) | 0.63, 1.42, 2.05, 5.72, 8.30 cal/kg/m at footprints of 0, 10, 20, 30, 40 cm (×1, 2.3, 3.3, 9.1, 13.2 the cost on hard ground) | | B (as cited) | Heinonen 1959 |
| Same cost converted to speed at fixed power (my computation) | if the cost per metre does not depend on speed: 4.8 km/h ÷ the ratio → 2.1, 1.5, 0.53, 0.36 km/h at 10, 20, 30, 40 cm. Matches the FM 31-70 rate of ¼-¾ mph for snow > 30 cm | | derived | §13.3 |
| Snowshoes: the Pandolf equation underestimates | measured VO2 7-16 % above the Pandolf prediction at 4 km/h on a 2.4 % grade with a footprint of about 5 cm; each 1 kg added to the foot adds 7-10 % to the energy cost | 4 Marines | B | Knapik 1996 |
| Man-hauled sled (ahkio) | sled 17 kg (38 lb), 2.2 m long; load 45-90 kg (100-200 lb) "over difficult terrain"; towed by a team of 4 men; slows a patrol (no rate given) | US, 1959 | A | FM31-70 ¶146 |
| Reindeer draught | 68-113 kg (150-250 lb) pulled, up to 56 km/day (35 mi); 2 days' work to 1 day's rest; pack load 18-27 kg | German experience in the Arctic | B | PAM20-291 p.73 |
| Horses | usable at a snow depth ≤ 30 cm (1 ft); horse-drawn wheeled vehicles move "with difficulty" when the snow is 1 ft deep; cavalry only at < 12 in; unsheltered horses freeze to death below −20 °C (−4 °F) | US 1944; German 1941-42 | A / B | FM70-15 ¶62, 63, 115; PAM20-291 pp.21-22 |
| Tracked vehicles | restricted to snow ≤ 61 cm (24 in) unless they have extra-wide tracks, high clearance and a smooth belly; wide-track tractors about 10 km/h (6 mph) | US 1944 | A | FM70-15 ¶116, ¶143g |
| Assault guns (German StuG experience) | 30 cm (12 in): no loss of speed; above the ground clearance (≥ 40 cm, 16 in) speed falls quickly; > 74 cm (29 in) impassable as a rule | 1944 manual, German-derived | A | FM70-15 app II ¶55 |
| Wheeled scout cars breaking trail | 24-32 km/h (15-20 mph) up to 36 cm (14 in) of snow; change the lead vehicle often | US 1944 | A | FM70-15 ¶143 |
| Frostbite: Soviet, Winter War 1939-40 | 17,867 frostbitten out of about 265,000 sanitary losses (6.7 %; 9.4 % of the surgical losses); 188,671 wounded, 58,370 sick | Red Army, 105 days | B | Skvortsov 2016 |
| Frostbite: Finnish, Winter War | cold injuries "12 %" relative to 66,000 wounded | | B (as cited, second-hand) | Skvortsov 2016, ref. 14 |
| Frostbite: 1st Marine Division, Chosin, 26 Oct-15 Dec 1950 | 7,313 non-battle casualties ("largely minor frostbite") against 4,418 battle casualties; about a third returned to duty during the operation | | B | Montross vol. III p.351 |
| Frostbite: German Fourth Army, 1 Jan-31 Mar 1942 | 14,236 of 96,535 casualties (14.7 %); by 5 Jan 1942, 2,000 frostbite against about 1,000 from enemy action; a panzer division had up to 800 frostbite cases a day (Jan 1942); one company lost 65 of 93 men in a single night of severe cold after a day of thaw | inadequate clothing | B | PAM20-291 pp.6, 17-18 |
| Lying still | "When men are immobilized for hours in such temperatures [−29 °C], no amount of clothing will keep them warm". At −40 °C in a full modern extreme-cold ensemble: a finger or toe reaches 15 °C in 0.56 ± 0.20 h and 10 °C in 0.80 ± 0.17 h; the core stays at about 37.3 °C | | B | Montross pp.160-163; Cartwright 2022 |
| Hand dexterity | important loss at a hand or finger skin temperature ≤ 15 °C (reduction from 20-22 °C, strong at 15-16 °C); nerve 20 °C; muscle 28 °C | | B (as cited) | Heus 1995 |
| Mitts | even warm (21 °C), arctic mitts slow fine tasks (nut and bolt; peg and ring) and lower grip strength; at −40 °C the decrements were about 8-34 %, tracking hand skin temperature (R² 0.48-0.98) | | B | Cartwright 2022 |
| Grenades in snow and mitts | heavy mittens reduce accuracy and throwing range; grenades sink into snow and lose effect; delay-fuzed shells are smothered in snow; 3 ft (0.9 m) of snow protects against most light artillery; superquick fuzes and air bursts restore the effect | | A | FM31-70 ¶160 |
| Weapons: threshold | most equipment works to −29 °C (−20 °F) on temperate lubricants; below that it must be winterized | | A | FM70-15 ¶94 |
| Weapons: failures in the field | Chosin, −29 °C (−20 °F): carbines and BARs "unreliable or, in some cases, completely unserviceable"; the M1 rifle and the Browning MGs kept working if cared for. German, Moscow 1941: bolts jammed, strikers broke "like glass", recoil fluid froze; the cure was to remove all grease and oil | | B | Montross pp.160-163, 121-123; PAM20-291 pp.4, 19 |
| Weapons: first rounds | breakages and malfunctions come early in firing while the weapon warms; fire slowly at first; condensation ("sweating") when a weapon is brought into a warm shelter freezes later and causes stoppages | US, 1959 | A | FM31-70 app V ¶2 |
| Muzzle velocity and the powder's temperature | about 1.7 ft/s per °F (≈ 0.9 m/s per °C); others give 1-1.5 ft/s per °F (0.55-0.8 m/s per °C) | modern sporting loads; military powders differ | C | Harrison, as cited by Johnston 2011 |
| Ice fog from firing | below −29 °C (−20 °F) automatic and heavier weapons raise ice fog along the line of fire; in still air it hangs "for many minutes"; the gun must be moved to see again | | A | FM31-70 app V ¶2d, ¶156c |
| Optics | eyepieces fog from the breath; no antifog was found satisfactory at low temperature; lenses fog when brought indoors | | A | FM70-15 ¶95d |
| Vapour plumes | firing, breath, exhausts and fires make local fogs visible to the enemy "even though the weapon, vehicle, or soldier is well concealed"; smoke hangs over fires in still cold air | | A | FM31-70 ¶166; FM70-15 ¶131 |
| Sound over snow (near the ground, 1-80 m) | peak amplitude falls as r^-1.6 to r^-1.9 over snow covers 5-35 cm deep, against about r^-1.1 with little or no snow; pulses over bare ground were about 5 × larger (≈ 14 dB) at the same ranges; effective flow resistivity of the snow 10-35 kN s m^-4 | blank pistol, 5-500 Hz | B | Albert 1990 |
| Sound in still cold air | "carries sound much farther than in temperate climates"; men coughing, motors and skiers breaking crust "may warn the enemy ... at extreme distances"; troops on a hard crust "can be heard at great distance", so crust is used only by night | | A / B | FM31-70 ¶167; FM70-15 app II ¶49b; PAM20-291 pp.7-8 |
| Tracks | every movement leaves tracks; tracks frozen overnight remain "indefinitely"; from the air a track through woods appears "like a white scar"; the depth of a track shows the amount and direction of movement | | A | FM31-70 ¶165, ¶169 |
| Visibility in falling snow (by the meteorologist's definition) | light: > 1 km (≥ 5/8 mi); moderate: 0.5-1 km; heavy: < 0.5 km (< 5/16 mi). The US surface-observation rule cuts at ½ mi and ¼ mi (0.8 and 0.4 km). Extinction σ ≈ 3.0/V (5 % contrast): light ≤ 3/km, moderate 3-6/km, heavy > 6/km | daylight; by night, the visibility through the same snowfall can be twice the daytime value | B (as cited) | AMS glossary; FMH-1; Rasmussen 1999 |
| The same snowfall rate gives different visibilities | a factor of 3-10 by crystal type, wetness and riming | | B (as cited) | Rasmussen 1999 |
| Light, 64.9° N (Suomussalmi), computed | 21 Dec: sun up 3 h 40 min, civil twilight 6 h 32 min end to end (≈ 86 min at each end), noon elevation ≈ 1.7°; 7 Jan: 4 h 20 min / 6 h 57 min; 31 Jan: 6 h 44 min / 8 h 44 min; 28 Feb: 9 h 55 min / 11 h 35 min | solar noon ≈ 10:10 UTC ≈ 12:10 Finnish time (UTC+2) | computed | §13.3 |
| Light, 60.5° N (Karelian Isthmus), computed | 21 Dec: 5 h 42 min / 7 h 41 min; 31 Jan: 7 h 46 min / 9 h 24 min | | computed | §13.3 |

### 13.2 Sources and quotations

Keys. FM70-15: War Department, FM 70-15 *Operations in Snow and Extreme Cold*, 4 Nov 1944, https://archive.org/details/fm-70-15-operations-in-snow-and-extreme-cold-1944 (OCR text read; a second copy, Fm70-15, was checked for a doubtful figure). Its appendix II (skiing) numbers its paragraphs separately. FM31-70: Dept of the Army, FM 31-70 *Basic Cold Weather Manual*, Feb 1959, https://archive.org/details/FM_31_70_B_C_W_M_1959 (OCR text; the rate table was read on the page image, PDF p.101 = printed p.99); the 1968 edition, https://archive.org/details/fm-31-70-basic-cold-weather-manual-1968 (ch. 4), repeats the table with the same values. PAM20-291: DA Pam 20-291 *Effects of Climate on Combat in European Russia* (German Report Series), Feb 1952 (reprinted as CMH Pub 104-6), https://archive.org/details/cmh-pub-104-6-effects-of-climate-on-combat-in-european-russia-1952 (pages from OCR running heads, ±1). PAM20-292: DA Pam 20-292 *Warfare in the Far North*, Oct 1951, https://archive.org/details/da-pam-20-292-warfare-in-the-far-north-1951. Montross: L. Montross & N. Canzona, *U.S. Marine Operations in Korea 1950-1953*, vol. III *The Chosin Reservoir Campaign*, HQMC 1957, https://archive.org/details/USMCOperationsInKorea1950-1953VolThree (pages from OCR page markers, ±1; p.351 agrees with the book's index, "Frostbite, 351, 354"). Knapik 1996: J.J. Knapik et al., *Energy Cost of Walking in Four Types of Snowshoes*, ARL-TR-1175, Oct 1996 (DTIC ADA318339), https://archive.org/details/DTIC_ADA318339. Albert 1990: D.G. Albert, "Preliminary analysis of measured sound propagation over various seasonal snow covers", in *Fourth Int. Symp. on Long-Range Sound Propagation*, NASA CP-3101, 1990, pp.51-57, https://ntrs.nasa.gov/citations/19910007374. Skvortsov 2016: Yu.R. Skvortsov, I.V. Chmyrev, V.A. Sokolov, M.Yu. Tarasenko, "Problema termicheskoi travmy v gody Velikoi Otechestvennoi voiny...", *Vestnik Rossiiskoi Voenno-meditsinskoi akademii* 2016, pp.237-240, https://www.vmeda.org/wp-content/uploads/2016/pdf/237-240.pdf (citing the archive summary of the Main Military-Sanitary Directorate used by Krivosheev's team). Cartwright 2022: J.M.T. Cartwright et al., "Duration limits for exposure ... at an ambient temperature of −40 °C", *Temperature* 9(2):211-222, 2022, https://pmc.ncbi.nlm.nih.gov/articles/PMC9467527.

| quantity | value | source with page and URL | quotation | grade |
|---|---|---|---|---|
| Rates on snow | table | FM31-70 ¶88c(2), p.99 (page image) | "Rates of movement over snow-covered terrain cannot be given exactly. They vary in each situation. However, the following rates are given as a rough guide. Rates given are for movement over flat or gently rolling terrain when a man is carrying a rifle and packed rucksack." Table, Cross country / Broken trail: "On foot—less than 12-inch snow 1-2 mph / 1¼-2 mph; On foot—over 12-inch snow ¼-¾ mph / 1¼-2 mph; Snowshoeing 1-2 mph / 2-2½ mph; Skiing 1-3½ mph / 3-3½ mph; Skijoring N/A / 5-15 mph (depending on terrain)" | A |
| Snowshoe vs foot | | FM31-70 ¶88a | "By using snowshoes, individual mobility will be restored to a point approximately equal to that of foot movement on hard ground. By using skis, individual mobility will usually exceed that possible on foot." | A |
| Skijoring | 24 km/h | FM31-70 (1968) ¶4-44a | "Speeds up to 24 KmPH (15 MPH) may be maintained on level ground by trained troops, depending on weather and trail conditions. Normally, one rifle squad can be towed behind a light carrier and two squads behind a squad carrier." | A |
| Skijoring (1944) | 48 / 24 km/h | FM70-15 app II ¶40b | "On such terrain speeds up to 30 miles per hour can be maintained without fatigue or danger to the personnel being towed. Speeds up to 15 miles per hour can be maintained on slopes up to 15 degrees where unpacked snow does not exceed 18 inches in depth." | A |
| German ski and foot march rates | | PAM20-291 p.72 | "In difficult terrain with a moderately deep snow cover, the Germans found that small units should not exceed two to two and one-half miles per hour, and larger units about one and one-half miles per hour. Foot troops should move about one-half mile per hour, or about one-third mile per hour when carrying loads or evacuating casualties. Unreasonable speed on skis or on foot stimulates perspiration and induces chills and frostbite." | B |
| Depth thresholds | 20 / 40 in | PAM20-291 pp.7-8 | "Foot marches in twenty inches of snow are slow; in depths of more than twenty inches they are exhausting." ... "Movements on foot or with wheeled vehicles are impossible in snow depths above forty inches. Snow crust is sometimes strong enough to bear the weight of small groups. Hard-frozen snow, however, can be used only for night movement, because the approach of troops over a snow crust can be heard at great distance." | B |
| Trail packing | | PAM20-291 pp.7-8 | "The Russians used T34 tanks to pack down snow; the tracks used on German tanks during the first year of the war were too narrow for this purpose." | B |
| Snowshoe standard | 50 lb, 10-12 mi/day | FM70-15 ¶39 (p.41-42) | "Minimum performance should be the ability to carry 50-pounds on a packboard, 10 to 12 miles per day over easy terrain, breaking camp before departure and making camp on arrival. ... Since trail breaking by man power is fatiguing work, trail breakers should be changed at frequent intervals." (the two OCR copies read ",0-pounds" and "'50-pounds") | A |
| Snowshoe troops' daily march | | FM70-15 ¶114b, p.89 | "Properly trained and hardened they should be capable of nearly the same daily marches as foot troops on roads, even though carrying heavier loads. They are not capable, however, of making forced marches of as great duration as foot troops in temperate zones." | A |
| Trail breaking | | FM70-15 app II ¶47a(2), (4), b(6) | "A trail-breaking detail usually consists of a leader and 6 to 10 men." ... "In general, it will be about ½-hour for each 3 miles." ... "To maintain endurance and to guarantee an uninterrupted march, the leading men of the trail-breaking details must be regularly relieved. In very deep and heavy snow, a relief may become necessary every 300 feet." | A |
| Ski halts | | FM70-15 app II ¶51a | "After about 15 minutes of marching, a short halt of 5 minutes is ordered ... Small units on separate missions may often find that long slow marches with infrequent rests (5 minutes every 1½ hours) are best." | A |
| Loads | | FM31-70 ¶6a-c | "under normal winter conditions, 65 to 75 pounds is the maximum weight a man can normally wear and carry and still be effective on reaching his destination." ... "the individual combat load for field operations in moderately cold regions total approximately 65 pounds as compared to a combat load total of 40 to 45 pounds in temperate areas." ... "another 45 to 55 pounds of clothing and equipment is required ... under conditions of extreme cold." | A |
| Snow terrain factor | η = 1.30 + 0.082 D | Knapik 1996 pp.6-7 | "Energy expenditure during walking in the snow appears to be largely dependent on the depth to which the individual sinks into the snow (Heinonen, Karvonen, & Ruosteenoja, 1959; Pandolf et al., 1976; Ramaswamy ... 1966)." ... "T = 1.30+0.082D in which T = Terrain Factor and D = depth of the depression (in cm)." Reference: "Pandolf, K.B., Haisman, M.F., & Goldman, R.F. (1976). Metabolic energy expenditure and terrain coefficients for walking on snow. Ergonomics. 19. 683-690." | B |
| Snow η values | 2.5 / 3.3 / 4.1 at 15 / 25 / 35 cm | Wikipedia, "Pandolf equation", https://en.wikipedia.org/wiki/Pandolf_equation | table of terrain factors (paraphrase): soft snow 15 cm 2.5, 25 cm 3.3, 35 cm 4.1 (they agree with the line above) | as cited, not verified |
| Snowshoes vs Pandolf | | Knapik 1996, abstract and p.29 | "The Pandolf equation underestimated the oxygen consumption rate by 7%, 16%, 11%, and 3% for the Pride, Montana, British, and Standard snowshoes, respectively." ... "For each 1 kg added to the foot, the increase in energy expenditure is 7% to 10%". Snowshoe footprint "about 5 cm" | B |
| Heinonen 1959 | cost by depth | Heinonen, Karvonen & Ruosteenoja, *Ergonomics* 2(4):389-394, 1959, abstract | "Depressions of 0, 10, 20, 30 and 40 cm gave an energy expenditure of 0·63, 1·42, 2·05, 5·72 and 8·30 cal/kg body weight per horizontal metre" (as cited by a catalogue record of the abstract, found through search; the full text was not read); the cost is linear in depth, with separate lines below and above 15 cm | B, as cited |
| Revised snow η (Richmond 2019) | η = 0.0005z³ + 0.0001z² + 0.1072z + 1.2604, z = sinkage (cm); z = h(1 − ρ0/1.186) from depth h and snow density ρ0 (units as given in the source) | Richmond, Potter, Looney & Santee, *Applied Ergonomics* 74:48-54, 2019, doi:10.1016/j.apergo.2018.08.017 | as cited by search snippets of the highlights; not verified. NB: at z = 0 it gives 1.26, near Pandolf's 1.30 | B, as cited |
| Ahkio | 100-200 lb, 4 men | FM31-70 ¶146a, p.186 | "They can carry a load of 100 to 200 pounds over difficult terrain ... Sleds are seldom used by small reconnaissance patrols because of the decreased speed of the individuals." ... "The sled has an approximate weight of 38 pounds, is 88 inches long, 25 inches wide ... It is towed by a team of four men." | A |
| Reindeer | | PAM20-291 p.73 | "Trained reindeer are capable of pulling 150 to 250 pounds up to thirty-five miles a day, with one day's rest alternating with two days' work. As a pack animal, the reindeer can carry forty to sixty pounds." | B |
| Horses | 1 ft | FM70-15 ¶62, ¶63 | "Horse-drawn and mule-drawn vehicles on wheels are moved with difficulty over roads when the snow is as much as a foot deep. During subzero temperatures, wheeled vehicles are harder to pull through snow than when the weather is warmer." ... "A snow depth of 1 foot or less permits the use of horses and mules." | A |
| Horses, cold | | PAM20-291 pp.21-22 | "In the open, horses freeze to death at temperatures under −4° F." | B |
| Tracked vehicles | 24 in | FM70-15 ¶116, p.89 | "Vehicles of the track-laying type can operate in snow which is packed sufficiently to provide traction, but unless they are equipped with extra wide treads and have a high clearance and smooth underbody, their use is restricted to snow of 24 inches or less in depth." | A |
| Assault guns | 12 / 16 / 29 in | FM70-15 app II ¶55 (4) | "They can move through snow 12 inches deep without material loss of speed. If, however, the snow is deeper than the ground clearance of the vehicles (16 inches and up), their speed begins to decrease rapidly. Snow more than 29 inches deep cannot, as a rule, be negotiated by assault guns." | A |
| Wheeled vehicles | | FM70-15 ¶143i | "Heavy vehicles will break trail better than light vehicles. Scout cars can break trail at 15 to 20 miles per hour up to a snow depth of 14 inches. Mechanical strain as well as driver fatigue requires that the leading vehicles be changed frequently." | A |
| Tractors | 6 mph | FM70-15 ¶143g | "They travel at a rate of about 6 miles per hour." | A |
| Finnish ski troops | | PAM20-292 pp.15-16 | "The superior skill of the Finnish troops in covering long distances gave them a high mobility and consequently a decided ascendency over troops of the Red Army in the Winter War." ... "Finnish ski units, whose marching speed is surprisingly great even in especially difficult terrain." ... "Nothing is heard or seen of Finnish troops whether resting or marching, even from the closest proximity." ... "The crouching skiers, camouflaged in snow shirts, rapidly approach the enemy in short bounds." | B |
| Soviet frostbite, Winter War | 17,867 | Skvortsov 2016, p.238 | "общее число санитарных потерь ... составило около 265 тыс. чел., из них: ранеными, контуженными и обожженными – 188671, обмороженными – 17867 и больными – 58370. Таким образом, число отморожений составило 6,7% от общего числа санитарных потерь и 9,4% от санитарных потерь хирургического профиля" (about 265,000 sanitary losses: 188,671 wounded, contused or burnt; 17,867 frostbitten; 58,370 sick; frostbite 6.7 % of all sanitary losses and 9.4 % of the surgical ones) | B |
| Finnish cold injuries | 12 % | same, p.238 | "в финской армии на 66000 раненых приходилось 12% пострадавших от холода" (in the Finnish army there were 12 % cold injuries to 66,000 wounded) | B, second-hand |
| Soviet WWII frostbite pattern | | same, p.238 | 95.6 % of all frostbite came from November to March, a third in January; incidence by year of the war 51.3 %, 30.6 %, 12 %, 6.1 % (paraphrase); 83-91 % of cases were to the lower limbs | B |
| Chosin | 7,313 | Montross p.351 | "Marine losses in northeast Korea ... included a total of 4418 battle casualties from 26 October to 15 December 1950—604 KIA, 114 DOW, 192 MIA, and 3508 WIA. The 7313 non-battle casualties consisted largely of minor frostbite and indigestion cases who were soon restored to active duty." ... "General Smith estimated that a third of the non-battle casualties were returned to duty during the operation." | B |
| Chosin weapons | | Montross pp.160-163 (27 Nov 1950, Yudam-ni) | "The temperature dropped to 20 degrees below zero." ... "When men are immobilized for hours in such temperatures, no amount of clothing will keep them warm. Yet, even more disturbing ... was the effect of the weather on carbines and BARs. These weapons froze to such a degree that they became unreliable or, in some cases, completely unserviceable. The M-1 rifle and Browning machine guns showed stubborn streaks but retained their effectiveness, provided they had been cared for properly." | B |
| Chosin, Koto-ri | | Montross pp.121-123 | "Cold weather clothing is a handicap to movement and the use of firearms; and some weapons, particularly the carbine, are not dependable at low temperatures." Hagaru, East Hill (pp.214-216): the Army engineers "had a great deal of difficulty with our weapons because they were cold and fired sluggishly. ... it had not occurred to us to clean the oil off our weapons." | B |
| German, Moscow 1941 | | PAM20-291 p.4 | "Paralyzed by cold, the German troops could not aim their rifle fire, and bolt mechanisms jammed or strikers shattered in the bitter winter weather. Machine guns became encrusted with ice, recoil liquid froze in guns, ammunition supply failed. Mortar shells detonated in deep snow with a hollow, harmless thud, and mines were no longer reliable." (the same passage gives the temperature as "—80° F", an OCR error or misprint; probably −30 °F, not checked) | B |
| German weapons | | PAM20-291 p.19 | "German rifles and machine guns developed malfunctions because the grease and oil used were not cold-resistant. Strikers and striker springs broke like glass; fluid in artillery recoil mechanisms solidified, crippling the piece. ... troops found an emergency solution in the removal of every trace of grease and oil from their weapons." | B |
| Arctic small arms | | PAM20-291, Arctic part (c. pp.70-72) | "The early type of German submachine gun frequently jammed at low temperatures and, until an improved design was brought out, German troops preferred to use the Russian model. In extreme cold air-cooled weapons are superior to water-cooled" | B |
| German frostbite | | PAM20-291 p.6 | "By 5 January ... Fourth Army counted 2,000 frostbite casualties and half as many from enemy action" ... "Fourth Army suffered 96,535 casualties between 1 January and 31 March 1942, of which 14,236 were frostbite cases." ... "A German company that spent a day during a thaw entrenching itself lost sixty-five of its ninety-three men as a result of a sudden severe cold wave at night." pp.17-18: "a panzer division near Volokolamsk in January 1942 had up to 800 frostbite casualties a day." | B |
| Weapons, US 1944 | | FM70-15 ¶94, ¶98b, ¶99b | "Most equipment will function satisfactorily down to 20° below zero with lubricants and preservatives prescribed for +32° to 0°. Below that temperature all matériel requires winterization." ... "Diesel fuel oil or engine oil SAE 10 may be used as coolant in water cooled machine guns. A mixture of glycerin or alcohol with water may also be used." ... "Set gas ports on Browning automatic rifles to widest opening." | A |
| Weapons, US 1959 | | FM31-70 app V ¶2a-d, p.269 | "Normal lubricants thicken in low temperature and stoppage or sluggish action of firearms results." ... "breakages will occur early in the firing while the weapon is warming up. Many malfunctions also occur during this period due to the presence of ice or snow in the weapon or freezing of working parts. The weapons should first be fired at a slow rate of fire." ... "when an automatic or heavier weapon is fired in temperatures below —20°... If the air is still, the ice fog will remain for many minutes and hover in one place." | A |
| Muzzle velocity | 1.7 ft/s/°F | J. Johnston, "Can outside temperature affect cartridge velocity?", *American Hunter*, 29 Nov 2011, https://www.americanhunter.org/content/can-outside-temperature-affect-cartridge-velocity, quoting E.H. Harrison, NRA Fact Book p.241 | "each change of temperature of one degree Farenheit changes the muzzle velocity by 1.7 fps in the same direction" | C |
| Muzzle velocity, others | 1-1.5 ft/s/°F | *Guns & Ammo* 2017; *Outdoor Life* (search snippets) | "approximately one to 1½ fps in velocity change per degree" (as cited, not verified) | C/D |
| Shells and grenades | | FM31-70 ¶160 | "Loose snow greatly reduces the explosive and fragmentation effects of shells. ... Three feet of snow will provide some protection against most light artillery fire." ... "Hand grenades often sink into the snow and muskeg before exploding and are consequently restricted in effect. The use of heavy mittens will decrease accuracy and throwing range." | A |
| Dexterity threshold | 15 °C | Heus, Daanen & Havenith, "Physiological criteria for functioning of hands in the cold: a review", *Applied Ergonomics* 26(1):5-13, 1995 | minimum local skin temperature 15 °C, nerve 20 °C, muscle 28 °C (as cited by search abstracts and by Cartwright 2022: "important" losses of dexterity at hand skin temperatures ≤ 15 °C) | B, as cited |
| Extremity time at −40 °C | 0.56 h to 15 °C | Cartwright 2022, abstract | "the DLIM for the extremities was 0.56 ± 0.20 h for TSK decreasing 15°C." ... "The DLIM for the whole-body ensemble ranged from 2.2 h to > 8 h" | B |
| Optics and breath | | FM70-15 ¶95d(2), p.78 | "The exposed surfaces of optical elements also fog up when placed close to the face, due to condensation of moisture in the breath. ... No antifog solution has been found satisfactory for use on lenses at low temperature." | A |
| Vapour clouds | | FM31-70 ¶166, p.214 | "Firing of weapons, vehicle exhausts, and breathing will, in extreme cold, cause local fogs or vapor clouds which can be seen by the enemy even though the weapon, vehicle, or soldier is well concealed. Smoke from fires hangs immediately above and will disclose the position if there is no wind to blow it away." | A |
| Sound in cold | | FM31-70 ¶167 | "The still, cold air of the North carries sound much farther than in temperate climates. All sounds must be kept to a minimum. Noise caused by motors, men coughing, and skiers breaking through snow crust may warn the enemy of activity at extreme distances." | A |
| Sound in cold (1944) | | FM70-15 ¶129, ¶131; app II ¶49b | reconnaissance "is aided by the better transmission of sound in cold air, the manner in which smoke hangs without dispersion in cold clear air"; "In still air, conversations and the noise of woodcutting will carry long distances."; "Over snow and in cold, noises carry long distances." | A |
| Snow absorbs sound | r^-1.6...-1.9 | Albert 1990, pp.51, 55-56 | "Snow thicknesses ranged from 0.05 to 0.35 m, and densities varied from 100 to 350 kg m-3 during the 10 separate measurement days. Preliminary analysis indicates that the peak pulse amplitude decayed in proportion to r^-1.7 for most conditions" ... "Values of α for snow range from 1.6 to 1.9, compared with the expected 1.0 from spherical spreading. For the last two experiments, with little or no snow present, the coefficient is around 1.1." ... "The two largest arrivals were recorded on days when there was little or no snow cover present, and have amplitudes about five times larger than the pulses recorded when snow was present." Array 80 m long; 5-500 Hz. | B |
| Tracks | | FM31-70 ¶165a, ¶169a-b, pp.214-215 | "every movement by vehicles or dismounted troops leaves tracks in the snow." ... "Tracks made in a soft surface may become quite firm if the temperature drops during the night, and will remain indefinitely as indications of movement." ... "From the air, tracks, even through wooded areas, appear like a white scar." ... "The depth of a track will show the amount and the direction of movement." | A |
| Tracks (1944) | | FM70-15 ¶131 | "Tracks in the snow reveal the strength of the enemy and the type of equipment used. His location may be deduced from the smoke haze which hangs low over fires in extremely cold weather" | A |
| Snow visibility classes | 1 km / 0.5 km | AMS *Glossary of Meteorology*; NCAR (Rasmussen) | light ≥ 5/8 mi (≈ 1 km), moderate 5/16-5/8 mi, heavy < 5/16 mi (≈ 0.5 km) (as cited through search; the page refused the fetch) | B, as cited |
| US observation rule | ½ / ¼ mi | Federal Meteorological Handbook No.1, ch.8 (archived 2005 edn) | "Light Visibility > 1/2 mile. Moderate Visibility > 1/4 mile but ≤ 1/2 mile. Heavy Visibility ≤ 1/4 mile." (as cited through search; fetch empty) | B, as cited |
| Snowfall rate vs visibility | | Rasmussen, Vivekanandan, Cole, Myers & Masters, "The estimation of snowfall rate using visibility", *J. Appl. Meteor.* 38:1542-1563, 1999 | the relation depends on crystal type, riming, aggregation and wetness; "for the same snowfall intensity, visibility at night can be twice as great" as by day (as cited by abstract records; not read) | B, as cited |
| Reconnaissance in winter | | FM70-15 ¶129 | "Reconnaissance is hindered by the ground fogs encountered at temperatures around 40° below zero or lower, snow storms, drifting snow, heavy woods, and the longer hours of darkness and poor light characteristic of winter in higher latitudes." | A |

### 13.3 Computations (mine; reproducible)

- Pandolf, Givoni & Goldman 1977: M = 1.5W + 2.0(W+L)(L/W)² + η(W+L)(1.5V² + 0.35VG), with M in W, W and L in kg, V in m/s and G in %. For snow, η = 1.30 + 0.082·D (D = footprint, cm). Fix M at the value for the same man and load on a road (η = 1) at 1.34 m/s and solve for V. On the flat, V_snow = 1.34/√η, whatever the load. The table in §13.1 is for W = 75 kg, L = 20-40 kg (identical results), at grades of 0, 5 and 10 %. With a fixed 425 W instead (W 75, L 30), the results are almost the same (4.79 / 3.29 / 2.79 / 2.47 km/h at D = 0 / 10 / 20 / 30).
- Pandolf at fixed effort gives 2.5 km/h for a 30 cm footprint. The manual gives 0.4-1.2 km/h for snow over 30 cm, unbroken. Heinonen's measured cost per metre (×9.1 at 30 cm, ×13.2 at 40 cm) gives 0.5 and 0.36 km/h. So above a footprint of about 20 cm the linear η underestimates the cost; Heinonen's two-line fit (break at 15 cm) and the FM rates agree. Recommend: use η = 1.30 + 0.082 D up to 15-20 cm, and Heinonen's steeper line above (or simply cap the speed at the FM 31-70 values). Broken trail: the footprint is a few cm, so the speed is 2.0-3.2 km/h whatever the depth beside the trail, as in FM 31-70.
- Snowshoes cut the footprint to about 5 cm (Knapik) → η ≈ 1.7, plus 7-10 % per kg on the foot (a snowshoe weighs 2.5-3 kg, FM 31-70, chapter on snowshoes: "The trail snowshoe weighs approximately 6.5 pounds and the bearpaw, 5.5 pounds") → ≈ 3.2-3.7 km/h at road effort. The FM's 3.2-4.0 km/h on broken trail fits.
- Light: a NOAA-type solar position (declination and equation of time from the low-precision almanac), sunrise and sunset at altitude −0.833°, civil twilight at −6°, nautical at −12°. At 64.88° N, 29.0° E the noon elevation on 21 Dec is 90 − 64.9 − 23.4 ≈ 1.7°. Check: the published day length at Oulu (65.0° N) on 21 Dec is about 3 h 40 min. Nautical twilight end to end at 64.9° N: 8 h 56 min (21 Dec), 9 h 16 min (7 Jan). For Chosin (40.5° N), early December is not computed here; 21 Dec: day 9 h 16 min, civil 10 h 18 min.
- Extinction from visibility: Koschmieder, σ = −ln(ε)/V; ε = 0.05 → σ = 3.0/V; ε = 0.02 → 3.91/V.
- Sound: an amplitude ratio of 5 is 20·log10 5 = 14 dB. The exponent difference (1.7 against 1.1) gives 20·0.6·log10(r/r0) extra loss: ≈ 12 dB from 1 m to 10 m, ≈ 23 dB from 1 m to 80 m. This is near-ground propagation only (source and microphones at or near the snow). It must not be extrapolated to km. Over long ranges the "still cold air carries sound" of the manuals is a refraction effect (a temperature inversion bends sound down), and it acts on top of this.

### 13.4 From the Finland dossier's sheet-notes (finland.md; Chew 1981, *Fighting the Russians in Winter*, Leavenworth Paper 5; quoted there, not re-read here)

| quantity | value | source (per finland.md) | grade |
|---|---|---|---|
| Ski march on a ploughed ice road | about 24 km (15 mi) in a day, "easily" (Paavola's light battalion, 1 Jan 1940) | Chew p.24 | B |
| Ski approach off-road at night with ahkios | about 4.8 km in about 5.5 h, including a hot meal and deployment (< 1 km/h), deep snow, −30 °C | Chew p.25 (derived) | B |
| Small snowshoes in powder 0.9-1.2 m deep | "only a kilometer or so an hour" (N. Russia, Dec 1918) | Chew p.14 | B |
| Radius of infantry without skis from a road in deep snow | "a few hundred yards" (Soviet 44th Division) | Chew p.21 | B |
| Ahkio team (Finnish) | 3 skiers pull and a 4th steadies; one ahkio carries a 20-man tent with stove | Chew p.24 | B |
| Horse in deep snow | goes by jumps; lead horses rotated; a trail is packed by a horse with an empty sled, then heavier sleds | Chew p.23 | B |
| Finnish 9th Division frostbite | about 12 % of about 2,700 casualties (Dec-Jan); agrees with the "12 %" cited in Skvortsov 2016 | Chew p.30 | B |
| Soviet 44th Division cold losses | "as high as their battle casualties" (Finnish estimate) | Chew p.24 | B (estimate) |
| Shelter and frostbite | German 6th Panzer Division, Jan 1942: 800 a day falling to 4 a day once there were heated, roofed shelters | Chew p.41 | B |
| Exposure rotation | Finnish roadblock at −30 °C relieved after 2 h of exposure | Chew pp.25-26 | B |
| Sound | powder snow damps the sound of movement; spring crust does not | Chew p.38 | B |
| White over-garments on snow | not detected beyond 15-38 m (50-125 ft), daylight, 1919 | Chew p.11 | B |
| Snow depth at Suomussalmi | ≥ 0.9 m (end of Dec 1939); about 0.40 m (5 Jan 1940); −30 to −40 °C | Chew p.21 | B |

### Caveats

- The FM 31-70 rates are "a rough guide". They are trained US troops' rates with a rifle and packed rucksack (about 29 kg), over flat or rolling ground. They are not sprint or assault speeds. The German rates (PAM 20-291) are for "difficult terrain" and are lower for foot troops (0.8 km/h) than FM 31-70's unbroken-snow rate. Use the range.
- No A-grade source reached gives the "3-5 km/h breaking trail vs 6-8 km/h on a track" figures named in the task; they are not adopted. FM 31-70 gives skiing as 1.6-5.6 km/h cross-country and 4.8-5.6 km/h on a broken trail. The German figure is 2.4-4 km/h in difficult terrain.
- Pandolf's snow factor was measured in boots on snow of moderate depth. Above about 20 cm it underestimates (see §13.3). Crust that bears a man makes η ≈ 1.1-1.3 (no source for crust reached; this is my estimate, D). Breaking through a crust is costlier than powder of the same depth (no figure reached).
- The frostbite shares depend on clothing and on the population at risk. The Soviet 6.7 % is of sanitary losses over the whole 105 days. Other sources lump frostbite with wounded (Kilin: 207,538 "wounded and frostbitten") or with sick (Wikipedia: "at least 61,506 sick or frostbitten"). These were not used.
- The Montross and PAM page numbers come from OCR page markers (±1), except p.351 (Montross) and pp.99, 186, 214, 269 (FM 31-70), which are printed in the text read.
- The muzzle-velocity figures are for modern sporting loads (C). Military single-base and double-base powders differ. No ordnance test report was reached.
- The temperature of the PAM 20-291 p.4 passage on Moscow reads "—80° F" in the OCR. This is not checked against the page image; do not use it.

### Not reached

- Pandolf, Haisman & Goldman 1976 (*Ergonomics* 19:683-690) itself; Soule & Goldman 1972; Richmond 2015 (the abstract only: it reviews terrain factors and CRREL's trafficability work and gives no snow values on the page); Richmond et al. 2019, full text (the equation only, through search snippets).
- Heinonen 1959, full text (the abstract only, as cited).
- Rasmussen 1999, full text; the AMS glossary and FMH-1 pages (refused or empty; the thresholds come through search).
- Finnish and Soviet ski-march norms of 1939-40 (the Red Army ski manual *Nastavlenie po lyzhnoi podgotovke*, the Finnish *Suomen armeijan* ski regulations): not found online in the time. The 10th Mountain Division test reports were not searched.
- US Army Korean War cold-weather reports on small arms (for example, the Ordnance Corps "cold weather" reports of 1950-51): not reached. DTIC and .mil hosts did not resolve during this session.
- Suomussalmi road columns (Soviet 163rd and 44th Divisions' speeds on the Raate road) are left to the encounter dossier (finland.md). Its "SHEET-NOTES: snow and cold" section (Chew 1981) is summarized in §13.4, without re-verification.
- Albert's later CRREL report, *Attenuation of outdoor sound propagation levels by a snow cover* (CRREL Report 93-20, DTIC ADA275387), gives levels in dB for 5-500 Hz over 1-274 m. It was not reached and should be the next source for the sound-in-snow factor.
- No source was found for how long a man can lie still in snow by temperature and clothing, other than Cartwright 2022 (modern ensemble, −40 °C) and Montross's qualitative "hours".

## 14. Small boats and opposed river crossings

**For the mechanism.** Water as terrain and boats as carriers: a boat is a vehicle with a crew who
paddle and cannot fire, a passenger capacity, a speed through still water by crew, a drift with the
current, a carrying weight and the number of men to carry it to the water, a vulnerability (canvas
and rubber hulls holed by bullets and fragments, plywood less so) and a failure mode (sinking or
capsize, men in water with a load). The sheet also gives the losses in opposed crossings (whole
operation) so that a scenario can be checked against them, and what smoke did.

### 14.1 The engineer's table

| quantity | value with unit (range) | conditions | grade | source key |
|---|---|---|---|---|
| US M2 assault boat (plywood) | 13 ft (4.0 m) long, > 5 ft (1.5 m) wide, 410 lb (186 kg); 12 men + crew of 2; nested 7 per 2½-ton truck | 1943-45 | B | [Blum] p.329 |
| M2 assault boats per light ponton company | 70 | T/O 5-87, 1943 | A | [FM5-5] par. 147c(4) |
| US pneumatic float used as a ferry | 24 men, 14 of them paddling, + 4 men on shore with a rope | Rapido, Jan 1944 | B | [Blum] p.329 |
| British folding/assault boat (Waal) | 19 ft (5.8 m), canvas sides 30 in on a reinforced plywood bottom; 13 infantry + 3 engineer paddlers (rated 16); carried by ~16 men | Sep 1944 | B (size) / C-D (load) | [MacD] p.180; [Lipp]; [Kap] as cited |
| carrying distance practical for assault troops | 200-300 yd (180-275 m) | boats and footbridges carried from the dump | B (quoting the engineer commander) | [Blum] p.334 |
| current, swift European rivers | Waal "eight to ten miles an hour" (3.6-4.5 m/s, perceived); hydraulic estimate 1-1.5 m/s surface (D) | | B / D | [MacD] p.179 |
| drift | boats carried downstream so that a launch from the planned concealed site would land "too far downstream"; at Rhens 1945 "the swift current snatched assault boats downstream before they could return for subsequent waves" | | B | [MacD] p.179; [MacD-LO] p.275 |
| crossing time, opposed | Rhine at Boppard (1945): leading companies across in 12 min, boats back in 8 more | width not given in the text, night | B | [MacD-LO] p.275 |
| crossing time, paddling estimate | 10-20 min for 400 m with 3 paddlers and 13 passengers in a current | D, not sourced | D | — |
| trips per boat | Waal: 11 boats made 6 crossings in an afternoon; Dornot: "Two crossings per boat were made without mishap until the last boat on its second trip was hit" | | B | [MacD] p.181; [3B] p.29 |
| boat attrition, first wave under daylight fire | Waal: 13 of 26 left after one crossing (50 %); 11 of 13 got back | | B | [MacD] pp.180-181 |
| boat attrition, follow-up waves | Rhine 1945 (180th Inf): "more than half the assault boats in the second and third waves were lost" | night, alerted defence | B | [MacD-LO] p.287 |
| equipment lost before launch | Rapido: "at least 25 percent of the engineer assault equipment was lost" by H-hour; about half the footbridges damaged beyond use before reaching the stream | night, fog, mines, shelling | B | [Blum] p.334 |
| losses, opposed daylight crossing | Waal: 3/504 lost 28 K, 1 M, 78 W in the afternoon (~107 of ~500) | strong fire, little smoke | B | [MacD] p.182 |
| losses, failed crossing | Rapido: 36th Div 1,681 in 48 h (143 K, 663 W, 875 M) | night, fog, alerted defence, mines | B | [Blum] p.346 |
| losses, held then evacuated bridgehead | Dornot: 945 (55 KIA, 90 MIA, 467 WIA, 333 non-battle) | 8-11 Sep 1944 | A/B | [3B] table, p.39 ff. |
| losses, surprise crossing | Oppenheim: "the entire 11th Infantry incurred only twenty casualties" | night, no preparation, weak defence | B | [MacD-LO] p.270 |
| losses, alerted night crossing | Rhens: one battalion 7 K, 110 W; Boppard: one battalion 1 K, 17 W; 89th Div at St Goar: 29 K, 146 M, 102 W | Mar 1945 | B | [MacD-LO] p.275-276 |
| swimming with a load | Dornot: river "only about ninety yards wide and six to seven feet deep ... intensely cold and the current swift, and many men were drowned" (men stripped, used ropes and empty cans) | Sep, at night | B | [3B] p.36 |
| walking ashore under water | Waal: Pvt. Jedlicka, with a BAR and heavy ammunition, "sank to the bottom in about eight feet of water. Holding his breath, he walked ashore" (20 yd from shore) | anecdote | B | [MacD] p.180 |
| smoke, wind | Waal: "an erratic wind generally denied an effective smoke screen" (artillery WP + tank WP) | daylight, wind | B | [MacD] p.180 |
| smoke, generators | Arnaville: M-2 generator ~50 gal fog oil/h; 1,535 smoke pots and ~2,200 gal oil/day for 12 days; German fire on the site "apparently unobserved, possibly because of an area smoke screen" | Sep 1944 | B | [3B] pp.61, 70 |
| widths of comparison rivers | Moselle at Arnaville ~250 ft (76 m) plus an 80 ft canal; at Dornot ~90 yd (82 m); Waal 366-435 m | | B | [3B] pp.36, 70 |

### 14.2 Sources and quotations

Keys: [Blum] = Martin Blumenson, *Salerno to Cassino* (USA in WWII, OCMH 1969), ch. XIX "The Rapido
River Crossings", https://www.ibiblio.org/hyperwar/USA/USA-MTO-Salerno/USA-MTO-Salerno-19.html
(text; B). [3B] = Charles B. MacDonald and Sidney T. Mathews, *Three Battles: Arnaville, Altuzzo,
and Schmidt* (OCMH 1952), part I, https://www.ibiblio.org/hyperwar/USA/USA-SS-Three/USA-SS-Three-I-1.html
(-I-2, -I-3) (text; B, written from combat interviews). [MacD-LO] = Charles B. MacDonald, *The Last
Offensive* (OCMH 1973), ch. XIII, https://www.ibiblio.org/hyperwar/USA/USA-E-Last/USA-E-Last-13.html
(text; B). [MacD] as in §4.2. [FM5-5] = War Department FM 5-5, *Engineer Field Manual: Engineer
Troops*, 11 Oct 1943, https://archive.org/details/FM5-5EngineerFieldManualEngineerTroops (OCR text; A).
Page numbers for the HyperWar texts are those of the `--N--` marker that follows the quoted text.

| quantity | value | source with page and URL | quotation | grade |
|---|---|---|---|---|
| M2 assault boat | 13 ft, 410 lb, 12 + 2 | [Blum] p.329 | "The M-2 assault boat, a scow-type plywood boat with square stern and flat bottom, was about 13 feet long and more than 5 feet wide. It weighed 410 pounds. It would hold 12 men and a crew of 2. Designed to be transported in a nest of 7 per 2½-ton truck, the boats were bulky, heavy, and awkward to carry." | B |
| pneumatic float | 24 men | [Blum] p.329 | "Each would hold 24 men, 14 of whom would have to paddle. In addition, 4 men were needed on shore to pull and guide the craft across the stream by rope. The pneumatic craft, which presented large and attractive targets to enemy fire and were easily punctured by shell fragments and bullets, were hard to beach and difficult to paddle" | B |
| boats per battalion (Rapido) | 30 recon + 20 assault boats per battalion | [Blum] p.328/329 | "Each battalion was to provide at least 30 pneumatic reconnaissance boats, 20 assault boats, and 4 improvised footbridges" | B |
| assault boats in a ponton company | 70 | [FM5-5] par. 147c | "(4) Seventy assault boats M2," | A |
| carrying distance | 200-300 yd | [Blum] p.334 | "It was a mistake to expect troops to carry boats and bridges so far from dump to crossing site--no more than 200 or 300 yards at most was practical" | B |
| loss before launch | ≥ 25 % | [Blum] p.334 | "By H-hour, as men struggled to get to the crossing site, at least 25 percent of the engineer assault equipment was lost." | B |
| boats sinking | | [Blum] p.334 | "Some boats were placed in the river despite holes in them and went down quickly, sometimes carrying with them men loaded with combat equipment. Other boats sank because they were improperly launched or incorrectly paddled." | B |
| Rapido losses | 1,681 | [Blum] p.346 | "the 36th Division had incurred 1,681 casualties in its organic organizations--143 killed, 663 wounded, and 875 missing during the 48-hour operation" | B |
| Rapido smoke | 600 pots/regiment | [Blum] p.335 | "600 smoke pots per regiment were available at an army dump in the rear" | B |
| Waal boats | 19 ft canvas | [MacD] p.180 | "They were nineteen feet in length, of canvas with a reinforced plywood bottom. There were not thirty-three as expected; only twenty-six." | B |
| Waal current | 8-10 mph | [MacD] p.179 | "Not only is the river wide, but the current is swift, running eight to ten miles an hour." | B |
| Waal smoke | failed | [MacD] p.180 | "After ten minutes, the artillerymen changed from high explosive shells to white phosphorus, but an erratic wind generally denied an effective smoke screen." | B |
| Waal boats left | 13 of 26 | [MacD] p.180 | "Almost incredibly, half of the boats made it. ... only thirteen of the twenty-six boats remained to make the return trip for the next wave." | B |
| Waal trips | 11 boats, 6 trips | [MacD] p.181 | "Eleven boats made it. Through the course of the afternoon, engineers and paratroopers manning these eleven boats made six crossings of the Waal" | B |
| Waal handling | | [MacD] p.180 | "Unfamiliar with the craft and buffeted by the current, the engineers and paratroopers could do little but point the boats toward the far shore and pray that the current would carry them across." | B |
| Dornot trips | 2 per boat | [3B] p.29 | "Two crossings per boat were made without mishap until the last boat on its second trip was hit near the far shore by an enemy shell and five men were killed." | B |
| Dornot swim | drowning | [3B] p.36 | "The able-bodied shed their equipment and clothes and began to make their way individually across the river, by swimming, by holding to the one available rope, or by utilizing buoyant devices such as empty water cans or ammunition tins. Although the river was only about ninety yards wide and six to seven feet deep, the water was intensely cold and the current swift, and many men were drowned." | B |
| Dornot losses | 945 | [3B] table after p.39 | "Total* 55 90 467 333 945" (KIA, MIA, WIA, non-battle, total; "* Exclusive of artillery forward observer parties") | A/B |
| Arnaville smoke | 50 gal/h | [3B] p.70 | "An M-2 generator consumed an average of fifty gallons of fog oil per hour; during the first twelve days of operation 1,535 smoke pots and a daily average of 2,200 gallons of fog oil were expended." | B |
| Arnaville smoke effect | | [3B] p.61 | "most of their fire against the crossing site was apparently unobserved, possibly because of an area smoke screen being maintained at Arnaville by the 84th Chemical Smoke Generator Company" | B |
| Moselle width | 250 ft | [3B] p.70 | "The first was the deep Moselle Canal, 80 feet wide. Next came the Moselle itself, approximately 250 feet wide." | B |
| Oppenheim | 20 casualties | [MacD-LO] p.270 | "In the assault crossing of the Rhine, the entire 11th Infantry incurred only twenty casualties." | B |
| Boppard speed | 12 + 8 min | [MacD-LO] p.275 | "The leading companies made it in twelve minutes, and engineers were back with most of the assault boats in eight more. In contrast to 7 men killed and 110 wounded in the battalion of the 347th Infantry that crossed at Rhens, one of the battalions at Boppard lost 1 man killed and 17 wounded." | B |
| drift, Rhens | | [MacD-LO] p.275 | "the swift current snatched assault boats downstream before they could return for subsequent waves. Reluctance of engineers to leave cover on the east bank to paddle another load of infantrymen across the exposed river added to the problem." | B |
| St Goar losses | 29 K, 146 M, 102 W | [MacD-LO] p.276 | "Most of the 89th Division's casualties (29 killed, 146 missing, 102 wounded) were sustained by the 354th Infantry." | B |
| follow-up waves | > 50 % boats lost | [MacD-LO] p.287 | "In the 180th Infantry's sector more than half the assault boats in the second and third waves were lost" | B |
| boat in water, weight carried | walked ashore | [MacD] p.180 | "Loaded down by an automatic rifle and heavy ammunition, Pvt. Joseph Jedlicka sank to the bottom in about eight feet of water. Holding his breath, he walked ashore without loss of equipment." | B |

**Caveats.** The FM data are thin: FM 5-35 *Reference Data* reached was the 1941 edition (before the
M2 assault boat; its ponton ferry table is OCR-garbled, not used). Paddling speeds by crew in still
water were not found in any text reached; the 12-minute Rhine figure is for an unstated width at
night. Loss figures are whole-operation and mix the water, the far bank and the days after: do not
read them as losses on the water. The Waal boat's British designation (Mk III folding boat?
"Goatley"?) is not settled by any source reached: [MacD] says "canvas assault boats" offered by the
British, 19 ft with a plywood bottom; the Goatley is remembered as a smaller boat (about 12 ft: D, from memory, not
checked), so the identification is open.

**Not reached.** FM 31-60 *River-Crossing Operations* (archive.org has only 1962-1972 editions);
FM 5-6 / FM 5-35 of 1943-44; FM 21-18 or FM 21-20 swimming paragraphs; War Office *Notes on River
Crossings*; German Pionier manuals (H.Dv. 316) and the Sturmboot 39 and large/small Floßsack data;
the 1944 Rijkswaterstaat discharge; Kappel's monograph and the 504th AAR; the Donovan Library
(host would not resolve).

## 15. Indirect fire at small scale

**For the mechanism.** Today the simulator has scripted fire (a barrage at a set time and place)
and HE shells whose fragments are ballistic. What this sheet supports is the step from "a barrage
at a time" to "an observer calls for fire": (1) a delay from the call to the first round, set by era,
net and target state (registered or new); (2) an adjustment loop: rounds that are sensed and
corrected, closing a bracket of 800/400 -> 200 -> 100 -> 50 m, with a time per round; then fire for
effect at a given volume; (3) dispersion about the mean point of impact (MPI): range and deflection
probable errors (PE) from the firing tables, plus an MPI error for unobserved (map) fire that
adjustment removes; (4) the effect on men by posture: lethal areas for standing, prone and crouching
in holes, and the move from standing to prone to holes after the first volley ("posture
sequencing"); (5) suppression: how long it lasts per round and after the fire lifts. For dugouts and
the 1916 "race to the parapet" see sheet 16. Where the shell's fragments are already modelled, use
(4) as a check (the model's casualty area per round by posture should land inside these ranges)
rather than as a parameter.

### 15.1 The engineer's table

| quantity | value (range) | conditions | grade | key |
|---|---|---|---|---|
| **(a) Call to first round** | | | | |
| SOS barrage on a pre-registered line after the rocket, 1916 | <= 1 min ("within a minute") | British field brigade RFA, Gommecourt, 19 Mar 1916; guns laid on SOS lines, fuzes set beforehand | C | GEDYE |
| SOS fire rate on a line, French 75, 1915 | "50 or 60 rounds in almost the same number of seconds" (per battery) | Hebuterne, 1915, seen by British officers | C | GEDYE |
| British observer to shells on the way, new target, 1940-45 | 90-120 s (observer's data ~60 s, + battery 30-60 s) | battery/troop target, British procedures, radio | C | EVANS-M |
| British Mike (regimental) target | ranging time only: <= 4 ranging rounds, ~90 s apart (about 2-6 min to fire for effect) | authorised observer, NW Europe, good maps | C | EVANS-M |
| British Victor (corps, 668 guns), early | 33 min to time on target | 1 Cdn Corps, Italy; "a slow method" | C | EVANS-M |
| British guns "quick action" off the move | ~8 min from call to ready | unprepared position, desert | C | EVANS-M |
| US FO -> FDC -> first rounds, 1944 | ~3 min; +3 min if division artillery added | typical fire mission, NW Europe | C | FERRARO |
| German, attack from an unexpected direction | 10-12 min free of artillery fire | as claimed by a wargame-design site; no source given | D | FAF |
| Mission reaction time, 1991 doctrine (plus time of flight) | priority targets 30-60 s; on-call targets 90-120 s; targets of opportunity 150-180 s | US, FM 6-30 (1991) | A | FM630-91 |
| Mortar gun crew: fire command to FIRE (piece already laid nearby) | pass if <= 35 s (small shift) to <= 60 s (new deflection and elevation); 80 s for 4 rounds with relaying | 81 mm, gunner's test | A | FM2390-72 |
| Time of flight of an adjusting round (example) | ~37-41 s | 1945 example of a battalion FDC firing three batteries | A | FM640-45 |
| **(b) Adjustment and fire for effect** | | | | |
| Bracketing (US 1944) | bracket <= 200 yd before FFE for one battery; <= 100 yd for a battalion; FFE covers a 200-yd zone, "roughly 200 yards square" | forward observer sensing in yards | A | FM6135-44 |
| Example adjustment (US 1944) | 3 salvos: "400 short", "200 over", "100 short, fire for effect" | FM 6-135 fig. 21 | A | FM6135-44 |
| Successive bracketing (US 1991) | corrections of 800, 400, 200, 100 m, then +/-50 and FFE: about 4-5 adjusting rounds; centre of FFE within 50 m of the point | inexperienced observer or precision | A | FM630-91 |
| Hasty bracketing (US 1991) | 2 adjusting rounds, then FFE (worked example) | experienced observer | A | FM630-91 |
| British bracketing (WWII) | long bracket 400 or 800 yd, halved to a short bracket (usually 100 yd), split, then FFE "usually gunfire" | | C | EVANS-M |
| Time per adjusting round | ~45-90 s (TOF 30-40 s + sensing and correction; British ~90 s apart; 1945 air-observed: "45 seconds to 2 minutes") | | B (assembled from A and C) | FM640-45, EVANS-M |
| FFE rates allowed, US 1945 (rounds per piece) | 105 mm how: 4 in 1st min, 16 in 4 min, 30 in 10 min, 100/h; 75 mm how: 8, 24, 48, 150; 155 mm how: 2, 8, 16, 40 | pieces cooled | A | FM640-45 |
| FFE volume examples | "BATTALION, ABLE, 3 VOLLEYS" (1944); French 1918: neutralising fire "2 to 5 rounds" per gun on a 50-m bracket, doubled if the enemy fires again | | A | FM6135-44, FAN8 |
| Mortar FFE vs a platoon (US 1992) | 60 mm section: >= 5 rounds per mortar; a guide from 14 to 140 rounds (60 mm) by terrain, posture and position | JMEM-based guide | A | FM790 |
| **(c) Dispersion** | | | | |
| Range PE, field guns and howitzers (firing table) | ~0.4-0.7 % of range (table below); deflection PE ~ 1/5 to 1/10 of range PE | 1941 tables; "the actual probable errors of an ammunition lot can be twice the firing table values" | A | TM6215, FM640-50 |
| 75 mm gun M1897, HE Mk I, normal charge | PE range 12 / 14 / 17 / 21 yd at 1,000 / 2,000 / 3,000 / 4,000 yd; deflection < 0.5 yd ("0") | | A | TM6215 |
| 75 mm gun, HE Mk I, reduced charge | 10 / 12 / 15 / 18 / 23 / 29 yd at 1,000-6,000 yd; deflection 0-1 yd | | A | TM6215 |
| 155 mm how M1917/18, HE Mk I | ch. 3: 9 / 12 / 16 / 20 / 25 yd at 1,000-5,000; ch. 4: 16 / 20 / 24 / 28 / 32 at 3,000-7,000; ch. 5: 30 / 34 / 39 / 43 at 5,000-8,000; ch. 6: 35 / 39 at 7,000 / 8,000; deflection 0-5 yd | | A | TM6215 |
| Heavy pieces at 18,000 yd | 155 mm gun M1: range 43, defl 9 yd; 8-in how: 19 / 6; 240 mm how: 36 / 8 | maximum charge | A | FM640-45 |
| 60 mm mortar, high angle | range PE 20 m at 3,000 m; deflection PE "much smaller" | as cited, not verified | C | FM30611 |
| 105 mm / 155 mm "indicative accuracy" (CEP, modern) | 105: 60 / 97 / 120 / 163 m at 5 / 10 / 15 / 20 km; 155: 95 / 115 / 140 / 275 m at 15 / 20 / 25 / 30 km | not clear whether MPI error is included | B | ARES |
| Unobserved fire: extra area to cover | transfer from registration: 0-5 mils each side, range 0 to ~1/2 fork; metro data: 5-10 mils each side, range ~1/2 to 1 fork over and short (1 fork = 4 PE) | US 1945; OCR of the fractions uncertain | A (reading B) | FM640-45 |
| Target location error, map + compass + binoculars | "about 500 meters" mean; "no better than it was in World War II" | US 1991 | A | FM630-91 |
| **(d) Effect by posture** | | | | |
| Relative risk from ground bursts, average ground (standing = 1) | lying 1/3; firing from open trenches 1/15-1/50; crouching in open trenches 1/25-1/100 | British WWII OR (AORG Report 179, 1944), as given by Evans | C (as cited) | EVANS-W |
| Natural ground vs level ground, prone man | natural ground gives ~5x the protection | same | C | EVANS-W |
| 25-pdr: casualties for a density of 0.1 lb/sq yd (= 40 rounds per 100x100 yd) | 20 % troops in the open; 2 % in weapon pits | AORG 179 via Evans; implies ~45-50 m2 per round in the open, ~4 m2 in pits (derived) | C | EVANS-W |
| 60 mm mortar M720, 1 round, lethal area | standing 250 (impact) / 600 (proximity) m2; prone 100 / 200; crouching in open positions 1 / 25 | US 1992; M49A4 (1950s-70s round) "only 55 percent as effective" | A | FM790 |
| 81 mm mortar M374, 1 round | standing 700 / 900 m2; prone 300 / 600; crouching 5 / 30 | | A | FM790 |
| 4.2-in (107 mm) mortar M329A2, 1 round | standing 600 / 750 m2; prone 250 / 460; crouching 5 / 35 | | A | FM790 |
| 120 mm mortar, 1 round | standing ?00 (OCR "goo") / 4,100 m2; prone 350 / 600 | | A (one cell unread) | FM790 |
| Generic fragmentation area (no posture) | 105 mm 495; 122 mm 550; 152 mm 605; 155 mm 665 m2; mortars 60 mm 150, 81/82 mm 250, 120 mm 650 m2 | "generic estimates" | B | ARES |
| 105 mm M1 HE lethal area by posture | 390 / 140 m2 (contact, 60 deg), 330 / 40 m2 (air burst) | forum post, columns unlabelled | D (not verified) | FORUM |
| Mortar platoon effect | 60 mm section, 5 rounds per mortar on a standing platoon: "about 20 percent casualties"; if prone, "less than 10 percent" | | A | FM790 |
| Posture sequencing (planning assumption) | first volley: 60 % standing, 40 % prone; later volleys: 25 % prone, 75 % in foxholes | US 1978, 155 mm vs a 200-m personnel target | A | FM630-78 |
| **(e) Suppression and neutralisation** | | | | |
| Suppression per single round (trial) | mean ~3 s (gamma fits: 81 mm 3.2 s, 105 mm 2.9 s, 155 mm 4.4 s); observed up to ~14-17 s | CDEC, Fort Hunter Liggett, men in protected bunkers, single rounds 10-20 s apart | B (A data) | MUELLER |
| Suppression duration used in models, 1970s | 10-60 s constant; CDEC rule 3.6 s + 0.6 s per extra round; Mideast 1973 tank crews stopped up to 8-10 min after a non-killing hit | literature review; "merely 'best guesses'" | A (review) | KUBALA |
| Suppression time after a series of volleys (model) | fire duration + 4 mean inter-arrival times | analytical, 1979 | B | SYMP |
| Doctrine on lasting effect | "The effect of suppressive fires usually lasts only as long as the fires are continued"; neutralisation = "10 percent or more casualties" | US 1978 | A | FM630-78 |
| British WWII ORS neutralising effect | "Effect to last during the bombardment"; neutralising 0.02-0.08 lb/sq yd/hr (25-pdr: ~8-32 rounds per 100x100 yd per hour); "no information about recovery rates" | AORG 179 via Evans | C | EVANS-W |
| French doctrine 1918, recovery | "If the enemy starts firing again, after a few minutes, fire rapidly, twice as many shells"; concentrations "not to last more than a few minutes, until ... all men have had time to get under shelter" | | A | FAN8 |
| Recovery after fire lifts (WWII, men back on weapons) | ~1-2 min (Rowland, ORS) | NOT REACHED: as stated in the task brief only | D | - |

### 15.2 Sources and quotations

Source keys:

| key | source | reached? | grade |
|---|---|---|---|
| FM6135-44 | War Department, FM 6-135 *Field Artillery Forward Observation*, 10 Aug 1944. https://archive.org/details/FM6-135 | text (OCR) | A |
| FM640-45 | War Department, FM 6-40 *Field Artillery Gunnery* (1945, with C1, C2). https://archive.org/details/FM_6_40_F_A_G_1945 | text | A |
| FM640-50 | Dept of the Army, FM 6-40 *Field Artillery Gunnery* (1950). https://archive.org/details/FM_6_40_F_A_G_1950 | text | A |
| TM6215 | War Department, TM 6-215 *Abbreviated Firing Tables*, 15 Dec 1941 (extracts of FT 75-B-4 and FT 155-D-2). https://www.govinfo.gov/content/pkg/GOVPUB-W-ffa0bf85457422dc46c7463809b99c1b/html/GOVPUB-W-ffa0bf85457422dc46c7463809b99c1b.htm (also archive.org TM6-215) | text (tables OCR) | A |
| FM630-78 | FM 6-30 *The Field Artillery Observer* (1978, C1). https://archive.org/details/FM_6_30_T_F_A_O_C1_1978 | text | A |
| FM630-91 | FM 6-30 *Tactics, Techniques, and Procedures for Observed Fire* (1991). https://archive.org/details/FM_6_30_T_T_P_O_F_1991 | text | A |
| FM2390-72 | FM 23-90 *81-mm Mortar* (1972). https://archive.org/details/fm-23-90-81-mm-mortar-1972 | text | A |
| FM790 | FM 7-90 *Tactical Employment of Mortars* (1992), App. B. https://archive.org/details/FM_7_90_T_E_M_1992 | text | A |
| FAN8 | Army War College, *Field Artillery Notes No. 8* (1918; French doctrine for the AEF). archive.org DTIC_ADA592950 | text | A |
| SYMP | USAFAS Directorate of Combat Developments, *Fire Suppression Symposium Report, 24-25 July 1979* (14 Jan 1980). archive.org DTIC_ADA081134 | text | A |
| KUBALA | Kubala & Warnick, *A Further Look at the Prediction of Weapons Effectiveness in Suppressive Fire*, ARI TR-79-A19 (May 1979), reprinted in SYMP | text | A (as a review) |
| MUELLER | Mueller & Pietsch, *Human Factors in Field Experimentation: Design and Analysis of an Analytical Suppression Model*, NPS thesis (1978), analysing USACDEC suppression trial data. archive.org DTIC_ADA061417 | text | B (data A) |
| ARES | Dullum, Fulmer, Jenzen-Jones, Lincoln-Jones, Palacio, *Indirect Fire: A technical analysis...*, ARES for the ICRC, Jan 2017. https://www.icrc.org/en/download/file/36109/ares-icrc-report-indirect-fire.pdf | text | B |
| EVANS-W | N. F. Evans, "British Artillery in World War 2: Effects & Weight of Fire". https://britishartillery.co.uk/wt_of_fire.htm (cites AORG Report No 179, 20 Mar 1944, and No 234) | text | C |
| EVANS-M | N. F. Evans, same site, main page on organisation and fire control. https://britishartillery.co.uk/maindoc.htm | text | C |
| GEDYE | Capt F. S. Gedye MC, narrative history of 1 (South Midland) Brigade RFA 1915-17. https://bristolgunners.org/1smbde1915-17.htm | text (via a reader) | C |
| FERRARO | P. Ferraro, "American Artillery Practices WWII", warhistory.org (cites Fetherstone 1993; Dupuy 1978). https://warhistory.org/article/american-artillery-practices-wwii | text (via a reader) | C |
| FAF | Fire and Fury Games, US artillery tutorial. https://www.fireandfury.com/artillerytutorial/artyus.shtml | search snippet only | D |
| FM30611 | FM 3-06.11 App. K (globalsecurity.org) | search snippet only | C |
| FORUM | secretprojects.co.uk thread "lethal areas of 105mm and 155mm shell" | search snippet only (403) | D |

Quotations:

| quantity | value | source with page and URL | quotation | grade |
|---|---|---|---|---|
| SOS time, 1916 | <= 1 min | GEDYE (19 Mar 1916, German raid on 6th Gloucesters) | "Our S.O.S. barrage came down within a minute of the firing of the S.O.S. rockets by battalion" (text as returned by the page reader) | C |
| SOS lines, 1915 | | GEDYE (Hebuterne) | "50 or 60 rounds in almost the same number of seconds"; "the guard would receive the order during the night 'Test S.O.S.' and each subsection timed in getting in to action" | C |
| British time to fire | 90-120 s | EVANS-M | "Observers were supposed to be able to produce their data in about a minute from identifying the target and it generally took about 30 – 60 seconds from receiving the observer's data in the battery to firing the first ranging shells.  In total about 90 - 120 seconds from the time an observer decided to engage a target to the shells being on their way." | C |
| Mike target | <= 4 ranging rounds ~90 s apart | EVANS-M | "A Mike target by an authorised observer probably took just ranging time ... there were probably seldom more than four ranging rounds, perhaps 90 seconds between each." | C |
| Victor target | 33 min | EVANS-M | "a Victor target by 1st Canadian Corps in Italy using 668 guns ... was timed at 33 minutes to time on target (which was a slow method)" | C |
| Quick action | ~8 min | EVANS-M | "The time from a call to being ready was about 8 minutes." | C |
| British bracket | 400/800 -> 100 yd | EVANS-M | "he establish a long bracket (successive shells over and short of the target) usually of 400 or 800 yards.  The bracket length was halved until achieving a short bracket (usually 100 yards)" | C |
| US time to fire | ~3 min | FERRARO | "there were about three minutes elapsed time from the initial fire support call"; "the inclusion of the division support added an additional three minutes to the fire mission" | C |
| German | 10-12 min | FAF (snippet) | "Under the German system, an attack from an unexpected direction could expect to be free from artillery fire for about 10-12 minutes as the fire was adjusted onto the target. Using the American system, this time was sometimes reduced to under 3 minutes." (as cited by a search engine, not verified) | D |
| Mission reaction times 1991 | 30-180 s | FM630-91, ch. 5 (moving targets, trigger point) | "Normal mission reaction times are as follows: Priority targets — 30 to 60 seconds (plus time of flight) ... On-call targets — 90 to 120 seconds (plus time of flight). ... [targets] of opportunity — 150 to 180 seconds (plus time of flight)." (OCR cleaned) | A |
| Target location error | ~500 m | FM630-91, ch. 1 (par. on FA effectiveness, sub-par. d) | "The traditional forward observer, equipped with a map, compass, and binoculars, can expect a mean target location error of about 500 meters. This is not enough for reliable first-round FFE or [target] suppression; it is no better than it was in World War II. Lengthy adjustments of fire are required to move the rounds onto the target. This wastes time and ammunition and gives the enemy a chance to take cover or leave the area." | A |
| Mortar crew times | 35-60 s | FM2390-72, gunner's examination (pp. ~89-92) | "Time is taken from the announcement of the elevation element of the fire command to the command FIRE by the candidate ... No credit is given when the— 1, Time exceeds 35 seconds."; second test: "Time exceeds 60 seconds." | A |
| TOF example | 37-41 s | FM640-45 (example of a battalion mission) | "Computer A: FIRE. 'Able on the way, 41 seconds.' ... Computer B: FIRE. 'Baker on the way, 37 seconds.'" | A |
| Interval between rounds, air observation | 45 s-2 min | FM640-45 p. 414 | "time interval between rounds of a center of impact or of precision in fire for effect (normally 45 seconds to 2 minutes depending on the speed with which the weapon may be served accurately)" | A |
| Bracket before FFE | 200 / 100 yd | FM6135-44 par. 18e, p. 41 | "On a mission in which the battalion is to be used, it may be desirable for the forward observer to narrow his bracket to 100 yards or less before calling for fire for effect." "On a mission in which a single battery is used, the forward observer usually narrows his bracket to at least 200 yards before calling for fire for effect. Unless otherwise specified, the battery will fire through a 200-yard zone." | A |
| FFE area | 200 yd square | FM6135-44 par. 14c(3), p. 35 | "The firing for effect, either by a battery or a battalion, will usually cover an area roughly 200 yards square." | A |
| Bracket rule | <= 200 yd | FM6135-44 par. 14c(1), p. 35 | "If shorts are sensed at one range and overs at another and these ranges differ by not over 200 yards, subsequent fire started at the center of this bracket will be effective unless the mission is destruction." Fig. 21: "Sense first salvo: '400 short' ... second salvo: 'too right, 200 over' ... third salvo: '50 left, 100 short, fire for effect'" | A |
| Successive bracketing | 800/400/200/100 m -> 50 m | FM630-91 par. 5-6a, pp. 5-8, 5-9 | "Normally, range changes of 100, 200, 400, or 800 meters are used to make the bracket ... The observer enters FFE when he is sure of rounds impacting within 50 meters of the adjusting point." "[successive bracketing] is a slow and unresponsive technique." "Experience has shown that effectiveness on the target decreases as the number of rounds used in adjustment increases." | A |
| Rates of fire | | FM640-45 par. 348b, p. 330 | "105-mm howitzer 4 16 30 100" (rounds per piece: 1st min / 1st 4 min / 1st 10 min / prolonged per hr); "75-mm howitzer 8 24 48 150"; "155-mm howitzer 2 8 16 40" | A |
| FFE volume | 3 volleys | FM6135-44 (example in par. 17-18; page not noted) | "BATTALION, ABLE, 3 VOLLEYS" (fragment of an example) | A |
| French neutralising fire 1918 | 2-5 rounds per gun | FAN8 p. 52 | "Neutralizing fire to keep the enemy down when their fire is wearing our own troops; get a 50-meter bracket ... Fire rapidly on the short, middle and long range (2 to 5 rounds for instance ...). If the enemy starts firing again, after a few minutes, fire rapidly, twice as many shells as before." | A |
| French concentrations 1918 | a few minutes | FAN8 p. 53 | "Fire for effect (usually on successive ranges) is not to last more than a few minutes, until, in fact, it may be assumed that all men have had time to get under shelter." | A |
| PE definition and lot spread | x2 | FM640-50 par. 15a, b, pp. 10-11 | "Firing table values for range probable errors are representative of carefully selected ammunition; the actual probable errors of an ammunition lot can be twice the firing table values." "50 percent of the shots will fall within one range probable error of the center of impact, approximately 82 percent within two probable errors, and 96 percent within three" | A |
| Fork | 4 PE | FM640-45 par. 24, p. 16 | "The fork is the change in elevation necessary to move the center of impact four probable errors." | A |
| 75 mm and 155 mm PE | table rows | TM6215 Sec. III and IV, Table A cols 7-8 (pp. ~33-50) | 75 mm HE Mk I normal charge (MV 1,784 f/s): "1000 ... 12 0", "2000 ... 14 0", "3000 ... 17 0", "4000 ... 21 0"; reduced charge (MV 1,115 f/s) "1000 ... 10 0" ... "6000 ... 29 1"; 155 mm charge 3 "4000 331.4 9 11.2 9 16.4 20 2"; charge 4 "6000 436.6 13 11.8 9 23.5 28 3"; charge 5 "8000 491.2 19 11.0 9 29.4 43 4"; charge 6 "8000 354.2 11 6.8 15 24.9 39 5" (range, elevation, fork, c, yd/mil, TOF, PE range, PE deflection). Also "The lighter the charge the steeper the angle of fall and, in general, the greater the dispersion." (par. 8a) | A |
| Heavy PEs | | FM640-45 par. 27d, p. 19 | table: "155-mm gun M1 43 9 ... 8-inch how M1 19 6 ... 240-mm how M1 36 8" (range PE, deflection PE, yd; range 18,000 yd, maximum charge) | A |
| Unobserved fire allowances | | FM640-45 par. 347c, p. 329 | "Observed fire : None None / Transfer of fire (K or VE) 0-5 mils 0 to 14 fork / Metro data 5-10 mils Y% to 1 fork" (OCR; read as 0 to 1/2 fork and 1/2 to 1 fork, not verified on the page image). Also: "Since gunnery methods reduce all but errors in target location, this may be considered the controlling factor." | A (reading B) |
| CEP 105/155 | | ARES Table 3.1, p. 62 | "105 mm ... 5 km 60 m, 10 km 97 m, 15 km 120 m, 20 km 163 m"; "155 mm ... 15 km 95 m, 20 km 115 m, 25 km 140 m, 30 km 275 m"; "Sources: Hill, 2007; Hill, 2011; Dullum, 2010" | B |
| Fragmentation areas | | ARES Tables 1.1 (p. 24) and 1.2 (p. 29) | "Fragmentation 495 m2 550 m2 605 m2 665 m2" (105/122/152/155 mm); "Fragmentation 150 m2 250 m2 650 m2 1800 m2" (60/81-82/120/240 mm mortars); "All values are genericised estimates." | B |
| Mortar lethal areas | | FM790 App. B, Table B-1, p. B-9 | "Table B-1. Approximate lethal areas (square meters), US mortars." Rows (IMP, PRX): "60-mm ... STANDING ENEMY, OPEN TERRAIN 250 600 / PRONE ENEMY, OPEN TERRAIN 100 200 / CROUCHING ENEMY, OPEN POSITIONS 1 25"; "81-mm ... (M374) 700 900 / 300 600 / 5 30"; "107-mm ... (M329A2) 600 750 / 250 460 / 5 35"; note: "THE M49A4 HE ROUND ... IS ONLY 55 PERCENT AS EFFECTIVE AS THE NEWER M720 ROUND." "AGAINST PERSONNEL IN OPEN POSITIONS, USE THE LOWEST ANGLE OF FALL POSSIBLE. IT GIVES TWICE THE COVERAGE OF THE STEEPEST ANGLE OF FALL." | A |
| Mortar casualties | 20 % / < 10 % | FM790 par. B-3f, p. B-9 | "Against a standing, platoon-size enemy unit, a 60-mm mortar section that fires five rounds per mortar should inflict about 20 percent casualties. If the enemy is prone, these fires should inflict less than 10 percent casualties." | A |
| Posture sequencing | 60/40 -> 25/75 | FM630-78 fig. 1-3 (p. 1-3) and par. A-2a(2) | fig.: "TARGET POSTURES ... INITIAL VOLLEY 60% STANDING 40% PRONE ... SUBSEQUENT VOLLEYS 25% PRONE 75% FOXHOLE" (155 mm M109A1, target diameter 200 m); text: "Normally, personnel targets will seek a more protective posture during an engagement (e.g., from standing to prone position). This change is called posture sequencing. This characteristic causes considerable degradation of effects as additional volleys are fired and is the reason for the emphasis on surprise or mass fires." | A |
| Neutralisation | 10 % | FM630-78 par. A-2e(2), p. A-2 | "Experience has shown that 10 percent or more casualties will neutralize a unit." ; (1): "The effect of suppressive fires usually lasts only so long as the fires are continued." | A |
| Relative risk by posture | 1, 1/3, 1/15-1/100 | EVANS-W ("The Effects of Target Posture") | "The following estimates the relative risks of becoming a casualty to ground-burst shells on 'average' ground:- Standing 1 Lying 1 / 3 Firing from open fire trenches 1 / 15 – 1 / 50 Crouching in open fire trenches 1 / 25 – 1 / 100"; "'Natural' or 'average' ground offers about 5 times as much protection to a prone soldier as an 'unnatural' level surface like a football field." | C |
| AORG densities | | EVANS-W Table 3 (citing AORG Report No 179, 20 Mar 1944) | "'Neutralising' 0.02 - 0.08 lb/sq yd/hr, enemy in open positions"; "'Morale' 0.1 lb/sq yd/hr for 4 hrs, or 0.25 lb/sq yd/min for 15 mins"; "'Lethal' 0.1 lb/sq yd gives 2% casualties to troops in weapon pits, 20% casualties to troops in open"; "the evidence for achieving the defined demoralisation in 15 minutes was based on a single operation, at Wesel"; "there were indications that neutralisation correlated with the number of rounds fired rather than their lethality." | C |
| ORS definitions | | EVANS-W ("Battlefield effects") | "'Neutralising' To prevent enemy movement and observation, and in cases of greater effect to prevent the effective use of enemy weapons. Effect to last during the bombardment." "'Morale' To produce, in addition to neutralisation, a lack of will to resist continuing for some time after the end of the bombardment." "There was no information about recovery rates or how long the effect lasted." | C |
| Suppression per round (trial) | ~3 s | MUELLER ch. III-2 pp. ~60, 80 and table | setup: "four foxhole-bunkers were constructed ... (81 mm, 105 mm, and 155 mm among others) were placed and randomly detonated one at a time with the time between detonations randomly selected from three possibilities of ten, fifteen, and twenty seconds." "The suppression time data, which were collected in seconds, represent the time for which an individual remains suppressed as a reaction of a single round." Table: "81 mm 0.686 2.174 445 ... 0 to 16.15; 105 mm 0.468 1.374 348 ... 0 to 13.7; 155 mm 0.587 2.591 101 ... 0 to 16.75" (gamma lambda, r, N, range in s; mean r/lambda = 3.2, 2.9, 4.4 s, computed here) | B |
| Suppression durations in models | 10-60 s | KUBALA in SYMP, p. 13 of the paper | "The duration of suppression was .06 minutes, but could be extended for .01 minute for each projectile that passed within two meters of the target while it was suppressed. Translating this into seconds, the minimum suppression time appears to be 3.6 seconds, which is incremented by .6 seconds for each additional round." "most suppression models use constant durations with suppression time running from 10 to 60 seconds ... in the recent Mideast War, a non-killing hit on the turret would cause a tank crew to stop activity for as much as 8 to 10 minutes. Unfortunately, actual combat data ... are practically nonexistent. Therefore, the current authors view these time estimates as merely 'best guesses.'" | A |
| Suppression after volleys (model) | T + 4/lambda | SYMP (paper on random-interval volleys), p. 13 of the paper | "The suppressed time is approximately the time taken to fire the suppressing volleys plus four interarrival times." ; "more reasonable than such bald assumptions as 'Suppressed units will stay in foxholes for thirty minutes after the last volley impacts.'" | B |
| Suppressive region 155 mm (model input) | 170 m lateral x 70 m forward | SYMP p. 18 of a model-comparison paper | "Input values of 170 for lateral radius and 70 for forward radius were obtained for the suppressive region for a 155mm Howitzer firing an HE projectile, ground burst." (DYNTACS input, not a measurement) | B |

### Caveats

- **Lethal areas disagree by an order of magnitude between sources.** The US JMEM-based mortar areas
  (FM 7-90: 81 mm vs standing men in the open, 700 m2) are far above what the British 1944 densities
  imply for the 25-pdr against "troops in open" (~45-50 m2 a round, derived: 40 rounds on 10,000 sq yd
  giving 20 %). The two use different casualty criteria (JMEM: incapacitation within a set time;
  AORG: "a 50% military loss occurs when a wound causes a disability lasting approximately 6 days",
  per Evans), different ground (flat test ground vs "average" ground with folds), and the British
  "in the open" probably means men lying in the field. The ratios between postures agree better
  than the areas: prone ~ 1/3 to 1/2 of standing (both); in holes 1/15 to 1/140 (crouching, impact
  fuze). Proximity/air bursts lift the hole value 5-25x (FM 7-90: 5 -> 30 m2 for 81 mm). For the
  simulator, check the fragment model against the ratios first, the areas second.
- **Firing-table PEs are the best case.** FM 6-40 (1950) warns a lot's PE can be twice the table.
  Range PE ~0.5 % of range; deflection PE a few yards (often < 1 yd for the 75 mm at short range):
  the 1940s sheaf is dominated by the battery's own spread (guns ~20-30 yd apart) and by MPI error,
  not by per-gun dispersion. The table values are yards.
- **MPI error dominates unadjusted fire.** A mean target-location error ~500 m for a map-and-compass
  observer (FM 6-30, 1991, "no better than ... World War II") is two orders above the PE; hence the
  4-5 round bracket. For registered or SOS targets the MPI error is small (transfer: 0-5 mils), which
  is why the 1916 SOS line could be fired in under a minute.
- **Times are mostly C.** The 1-3 minute WWII figures come from secondary writers (Evans, Ferraro);
  the one grade-A set (FM 6-30, 1991: 30-180 s plus time of flight) is for a later, computer-aided
  FDC. The German 10-12 min figure is D and should not be used as a band without a primary source.
  Dastrup, Bailey and the Field Artillery Journal were not reached.
- **Suppression durations.** The only measured values (CDEC, ~3 s a round) are from men who knew they
  were safe in bunkers; the 1970s reviewers call all duration figures "best guesses". The claim that
  WWII men resumed fire 1-2 min after the lift (Rowland/ORS) was not found in any text reached; the
  1918 French note ("after a few minutes" the enemy may fire again) is the only primary statement on
  recovery after fire, and it is qualitative.
- Some quotations come through a page reader (GEDYE, FERRARO) or OCR; wording may differ slightly from
  the page. OCR fractions in FM 6-40 par. 347 are uncertain.
- The FM 7-90 120 mm "standing, impact" cell is unreadable in the OCR ("goo"); left blank.

### Not reached

- Rowland, *The Stress of Battle* (2006); Rowland & Speight (2007); DOAE/Dstl suppression reports.
- SUPEX (Fort Benning) and HEL TM reports on suppressive fire (only the CDEC data via the NPS thesis).
- Copp (ed.), *Montgomery's Scientists* (2000): the 2 ORS reports on the 25-pdr, Le Havre; AORG
  Report 179 itself (only via Evans). DTIC ADA951850 (*Operational Research in North West Europe*,
  1946) not mirrored on archive.org; apps.dtic.mil refused downloads.
- Firing tables FT 105-H-4 (105 mm M2) and FT 81 (M43 mortar); FM 23-90 (1943); German Granatwerfer 34
  and leFH 18, British 2-in / 3-in mortar, 18-pdr and 25-pdr dispersion: none reached. TM-E 30-451
  (1945) was fetched but its OCR gave nothing on fire speed.
- BRL/ORO lethal-area reports for 105 mm by posture (ARBRL-TR-02234 reached; it is a method survey
  without a table); FM 101-62 and JMEMs are classified.
- Dastrup, *King of Battle*; Bailey, *Field Artillery and Firepower* (the "five requirements");
  the Field Artillery Journal 1943-45; Dupuy (1978) on high rates of fire.
- 1916-18 shells per casualty (Somme): no source found giving the ratio; Notes on Artillery 1917 and
  German Sperrfeuer times not found.
- Long Tan 1966 call-to-round times: only a fan timeline with conflicting times (3.42 pm vs 4.12 pm);
  not used.
- B3/out/observer.md did not exist when this sheet was written.

**See also** docs/43 §6.10: seventeen call-for-fire rows from Long Tan, 18 August 1966 (the 1 ATF after-action report and its minute log, A: call 16:10, mission logged 16:16; 2,638 rounds of 105 mm; fire 50-100 m from own troops), written in parallel with this sheet and not merged into its table.

## 16. Trenches, dugouts and overhead cover

**For the mechanism.** The simulator has trenches: a man in a trench sits lower and is less exposed. It has shells with fragments and blast, but no overhead cover and no dugouts, and the map format cannot say "dugout". This sheet gives four things:
(1) the **thickness of each material that stops** a bullet, a fragment, or a direct hit by a field shell. This is what a cover or roof needs as `material -> thickness -> stops {bullet, burst of MG, fragment at 15 m, direct hit 75/105/155}`.
(2) a **dugout as a place below ground**, with the number of entrances, the depth, and what it survives. Men inside are safe from fragments and from most direct hits. They cannot fire, and they need time to get out. A shell or mine at an entrance can shut them in.
(3) **the race to the parapet**: the time from the lift of a barrage to rifles and MGs firing from the parapet.
(4) **the digging rates** that set how long a foxhole, a trench or a covered shelter takes.
Posture factors (standing, prone, in a hole) are the weakest part of the sheet: no period OR figure was reached.

### 16.1 The engineer's table

Metric conversions are mine (1 ft = 0.305 m; 1 in = 25.4 mm; 1 cu ft = 0.0283 m3).

| quantity | value (range) | conditions | grade | key |
|---|---|---|---|---|
| **Overhead cover against a direct hit (penetration plus burst), 75 mm HE** | reinforced concrete 0.30 m; stone masonry 0.46; 8-in logs wired 0.61; crushed stone 1.07; tamped earth 2.13 m | single hit only | A | FM515-44 T.XXII |
| same, **105 mm HE** | 0.76 / 1.07 / 1.52 / 2.59 / 5.49 m (same order of materials) | single hit | A | FM515-44 T.XXII |
| same, **155 mm HE** | 1.07 / 1.52 / 2.13 / 3.35 / 7.62 m | single hit | A | FM515-44 T.XXII |
| same, GP bombs 100 / 250 / 500 lb, tamped earth | 6.1 / 8.2 / 12.2 m (RC 1.2 / 1.5 / 2.1 m) | single hit | A | FM515-44 T.XXII |
| relative thickness for equal overhead protection | RC 1 : rubble masonry 1.5 : 8-in logs 2 : crushed stone/gravel 3.5 : tamped earth 7 | design rule | A | FM515-44 T.VII |
| roof proof against a **6-in HE** shell (1916) | composite ~1.8 m (6 ft): rails/beams, 18 in earth, brick, 2.5 ft earth, brick 0.5-1 ft, 6 in earth; such a dugout "at least 10 feet deep" (3 m) | British GS, Nov 1916 | A | NFIO-16 p.35 |
| earth cover that is shell-proof (1941) | "some 20 to 30 feet" (6-9 m) of earth | British | A | MTP30-41 Sec.31 |
| **Splinter-proof roof** | logs/beams >= 6 in (0.15 m) + >= 1 ft (0.3 m) earth (1916); 12 in-2 ft 6 in earth (0.3-0.76 m) (1941) | fragments and shrapnel, not direct hits | A | NFIO-16 p.35; MTP30-41 Sec.31 |
| burster layer | 6 in-1 ft brick/stone with 6-12 in earth over (1916); 9 in of broken brick or stone (1941); concrete 8 / 16 / 24 in against 75 / 105 / 155 mm (1944) | top of roof | A | NFIO-16; MTP30-41; FM515-44 T.VI |
| **Fragments of a burst at 15 m (50 ft)**, 75 / 105 / 155 mm | earth parapet (dry) 0.6 / 0.9 / 1.2 m; sand parapet 0.3 / 0.46 / 0.6 m; earth sandbags 0.5 / 0.5 / 0.76 m; sand or gravel sandbags 0.25 / 0.25 / 0.5 m; brick 10 / 15 / 20 cm; RC 7.6 / 10 / 13 cm; timber 20 / 25 / 36 cm | | A | FM515-44 T.XXIV |
| HE fragments with instantaneous fuze | stopped by a 9-in wall (0.23 m) or 2 ft (0.6 m) of earth; fragments fly flat to 200-300 yd (180-275 m) | 1941 | A | MTP30-41 Sec.21 |
| shrapnel bullets | stopped by a 9-in brick wall, 18 in (0.46 m) of earth, or a good building's roof or floor | 1941 | A | MTP30-41 Sec.21 |
| **Rifle/MG, 7.92 mm at 100 yd, one 5-round burst** | loose earth parapet: sand 0.6 m, loam 0.9 m, clay 1.07 m; sandbags: sand/gravel 0.5 m, loam 0.76 m, clay 1.0 m; brick masonry 0.46 m; plain concrete 0.30 m; RC 0.23 m; wood 0.6 m, timber 0.9 m | add 50-100 % if wet; "five or six hits in the same area": thickness x2 | A | FM515-44 T.XXIII |
| same, British 1941 (S.A.A. up to 7.92 mm, 5-round LA burst or single AP shot) | earth/loam parapet 36 in (0.91 m); loose clay 36 in; loose chalk 24 in (0.61 m); loose sand 24 in; sandbags (earth, clay) 30 in (0.76 m); sandbags (sand, chalk, shingle, brick rubble) 20 in (0.5 m); brickwork in lime 13.5 in (0.34 m); concrete 6 in (0.15 m); hard timber 24 in, soft 48 in; mild steel 1 in | range in the header not legible (probably 100 yd) | A | MTP30-41 Table p.39 |
| same, US .30 (1907) | sand 24 in (0.61 m); earth 30 in (0.76 m); oak 24 in; soft wood 60 in; brickwork with broken joints 20 in; packed snow 79 in (2.0 m); grain sheaves 16 ft; a 9-in wall of fine joints in cement "practically bullet-proof" | "all ranges"; penetration less at 50-100 ft than at 500 yd | A | Beach-07 pp.17-18 |
| same, .303 pointed (1915) | earth "not less than 3½ feet" (1.07 m), 4 ft if free of stones | bullet-proof cover | B | Solano-15 Sec.31.6 |
| light AT (<= 20 mm, 7.92 AT rifle) at 100-200 yd | earth parapet 60 in (1.5 m); loose sand 46 in; brickwork 27 in; concrete 15 in (1941). Loose loam 4-5 ft; brick masonry 2-2.5 ft (1944) | | A | MTP30-41; FM515-44 T.XXIII |
| direct fire 75 / 88 mm at 500-1,000 yd | plain concrete 4.5 / 6.5 ft (1.4 / 2.0 m); RC 4 / 5 ft | | A | FM515-44 T.XXIII |
| "field artillery" against an earth bank (1907) | sand 10 ft (3 m); earth 13 ft (4 m); clay 17 ft (5.2 m); packed snow 27 ft (8.2 m) | full-calibre impact, period of 3-in guns | A | Beach-07 p.18 |
| **Shelter classes (1944)** | splinterproof: SA, grenades, light mortars, most fragments, 100-lb bomb at >= 50 ft, not direct hits; light shellproof: direct hits of 105 mm; shellproof: "continuous bombardment of shells up to 8 inches" | | A | FM515-44 para 67 |
| **Dugout depth, Somme 1916 (German)** | 6-9 m (20-30 ft), deepened from 1.8-2.7 m; one every ~46 m (50 yd), each for ~25 men | front line, chalk | B (as cited) | Wynne via Wiki |
| same, other figures | 8-10 m (a man of RIR 119); "sometimes two storeys below ground" (Edmonds); entrance shafts "about twenty feet" long at 45° (~4.3 m of drop to the first level) with mouths ~4 ft high (Masefield) | | A-/C/D | Edmonds-32 p.316; Masefield-17; Walter (as cited) |
| entrances per dugout | "several" (Edmonds p.438); 4 at Hawthorn (Edmonds p.452); >= 2 (British rule 1916); large shelters >= 2 + 1 emergency, entrances >= 40 ft apart, 1 per 25 men in caves (1944) | | A/B | Edmonds-32; NFIO-16 p.34; FM515-44 para 68d |
| what deep dugouts survived (1 July 1916) | a 7-day bombardment, mostly: "Only the dug-outs were still intact" (RIR 91); IR 180 lost 78 killed + 124 wounded in the bombardment and kept enough men to hold Ovillers. Failures: single heavy shells (French 240 mm mortar at Montauban; a heavy shell at a redoubt killed a regimental staff); mines; entrances blocked | | B (quoting A) | Edmonds-32 pp.335, 327, 392, 466-467, 452 |
| **The race to the parapet**: from lift to MG firing | **0.5-3 min** for a garrison that is ready on the steps; "within a minute" (Masefield); "In a few minutes the shelling ceased, and we rushed up the steps" (RIR 119); "a matter of a very few minutes, perhaps seconds" (Edmonds); where entrances are damaged or the attack comes in close behind the barrage, the defenders were overrun in their dugouts | barrage lifting at zero; attackers 100+ yd away at the lift | B/C | Edmonds-32 pp.392, 431, 488; Masefield-17 |
| the race lost by the attacker | 46th Div at Gommecourt: "only halfway across No Man's Land when the defenders came up"; VIII Corps' heavy artillery lifted at zero-10 min: "Even before the heavy barrage lifted ... Germans appeared in the front line" | | B | Edmonds-32 pp.431-432, 466 |
| the race won by the attacker | 56th Div at Gommecourt: damaged entrances meant "the men could not get out quickly enough, and were overrun"; at Hawthorn the 4 entrances were buried by the mine and the company was "imprisoned until the British retired" | | B | Edmonds-32 pp.452, 475 |
| British rule (Nov 1916): deep dugouts in the front line | "inadmissible ... except for the protection of machine guns ... and company headquarters" because "it takes an appreciable time to get men out of them" | | A | NFIO-16 p.33 |
| **Slit trench (1916)** | 1-2 ft (0.3-0.6 m) wide, 7 ft (2.1 m) deep, 10-12 men each; "Very good protection from a hostile bombardment" | | A | NFIO-16 p.34 |
| foxhole (1944) | 2 ft x 3.5 ft x 4-5 ft deep (0.6 x 1.07 x 1.2-1.5 m); "excellent protection against small-arms fire, artillery shell fragments" and tanks | | A | FM515-44 paras 31-32 |
| standard trench / special trench (1944) | 4 ft at top, 2 ft at bottom, 5.5 ft deep; special trench <= 2 ft wide, 3-5 ft deep | | A | FM515-44 App. I, para 39 |
| **Digging rate** | 20-30 cu ft/h (0.57-0.85 m3/h): medium soil, standard tools, fit man (1944); 1 cu yd/h (0.76 m3/h) for 4 h, untrained (1907) | | A | FM515-44 para 22; Beach-07 para 111 |
| rifle foxhole | 37 cu ft (1.05 m3), **1½ man-hours** | medium soil | A | FM515-44 T.II |
| other 1944 emplacements | LMG horseshoe 123 cu ft, 7 man-h; HMG horseshoe 140 cu ft, 8 man-h; 81 mm mortar pit 108 cu ft, 6 man-h; 57 mm AT 410 cu ft, 21 man-h; 105 mm howitzer 430 cu ft, 22 man-h | | A | FM515-44 T.II |
| lying trench / kneeling / standing (1907) | 5 ft of trench per man: lying 15 min (pick and shovel) or 20-25 min (small entrenching spade); +25 / +45 min to kneeling; +1 h to standing (4 ft deep) | | A | Beach-07 paras 29-31 |
| covered OP (1944) | 21 cu ft of excavation per foot of length; "takes considerable time"; splinterproof only | | A | FM515-44 para 36 |
| **Posture factor against shellfire** | standing 1.0 : prone 0.6 : shallow trench or foxhole 0.1 (share hit) | "Basic Field Manual", edition not identified | C (as cited, not verified) | Isegoria |

### 16.2 Sources and quotations

Keys:
- **FM515-44**: War Department, *FM 5-15 Field Fortifications*, 14 Feb 1944. Text and page images of https://archive.org/details/fm-5-15-field-fortifications-1944 and https://archive.org/details/Fm5-15. Tables XXII-XXIV were read from the page images (pp. 222-224); the OCR text of those pages is garbled.
- **NFIO-16**: General Staff, *Notes for Infantry Officers on Trench Warfare*, Nov 1916, US reprint WD Doc. 582 (May 1917). https://archive.org/details/wd-no.-582-notes-for-infantry-officers-on-trench-warfare-1917
- **MTP30-41**: *Field Engineering (All Arms), Military Training Pamphlet No. 30, Part V, Protective Works* (1941, Canadian issue of the British pamphlet). https://wartimecanada.ca/sites/default/files/documents/Field%20Engineering%20%28All%20Arms%29%20Military%20Training%20Pamphlet%20No.%2030%20-%20Part%20V%20Protective%20Works%20%281941%29.pdf . The table on p.39 was read from the page image; the text was read through pdftotext and is noisy.
- **Beach-07**: Beach, Root, Slavens, *Manual of Military Field Engineering for the use of officers and troops of the line*, 9th ed. (US Infantry and Cavalry School, 1907). https://archive.org/details/manualofmilitar00unit
- **Solano-15**: E. J. Solano (ed.), *Musketry (.303 and .22 cartridges)*, Imperial Army Series, Jan 1915, "Based on Infantry Training, 1914". https://www.gutenberg.org/ebooks/56395
- **Edmonds-32**: J. E. Edmonds, *Military Operations France and Belgium 1916*, vol. I (1932). https://archive.org/details/in.ernet.dli.2015.210679 (OCR text; page numbers taken from the running heads in the OCR).
- **Masefield-17**: John Masefield, *The Old Front Line* (1917). https://www.gutenberg.org/ebooks/20616
- **Wynne via Wiki**: Wikipedia, "First day on the Somme", citing G. C. Wynne, *If Germany Attacks* (1940; repr. 1976), pp. 100-101. https://en.wikipedia.org/wiki/First_day_on_the_Somme
- **Isegoria**: https://www.isegoria.net/2014/08/how-modern-is-the-modern-foxhole/ (quotes "The Basic Field Manual").

| quantity | value | source with page and URL | quotation | grade |
|---|---|---|---|---|
| Overhead cover against a direct hit | see 16.1 | FM515-44 App. II, Table XXII p.222 (page image) | Title: "Required thickness in feet of overhead cover for protection against penetration plus explosion". Rows read: 75-mm 1, 1½, 2, 3½, 7; 105-mm 2½, 3½, 5, 8½, 18; 155-mm 3½, 5, 7, 11, 25 (RC 4,000 psi / stone masonry or plain concrete / logs 8-in wired / crushed stone / tamped earth). Note: "Protective thickness given is for a single hit only." | A |
| status of the 1944 figures | approximations | FM515-44 App. II para 3, p.221 | "The figures given in tables XXII, XXIII, and XXIV are approximations and are not necessarily minimum safe figures. They are based upon empirical formulas checked against such tests as previously were made, and contain a factor of safety large enough to give the indicated protection under ordinary conditions." | A |
| Fragments at 50 ft | see 16.1 | FM515-44 Table XXIV p.224 (page image) | Title: "Thickness of materials required to protect against penetration of fragments from projectiles and bombs exploding at a distance of 50 feet". Parapets, earth (dry): 2, 3, 4 ft for 75, 105, 155 mm; sand (dry) 1, 1½, 2 ft | A |
| Small arms and AT direct fire | see 16.1 | FM515-44 Table XXIII pp.222-223 (page image) | Column: "Small-arms and MG (7.92-mm) fire at 100 yards", footnote "One burst of five shots". Note: "Where direct-fire weapons are able to get five or six hits in the same area, the required protective thickness is approximately twice that indicated." Remarks: "Add 100 percent if wet" (clay, sand), "Add 50 percent if wet" (loam) | A |
| shelter classes | | FM515-44 para 67a, pp.124-125 | "Light shellproof shelters protect against direct hits by 105-mm shells and fragmentation bombs." "Shellproof shelters protect against continuous bombardment of shells up to 8 inches and direct hits by bombs up to 200 pounds" | A |
| exits | | FM515-44 para 68d, p.127 | "troops must be able to get out and occupy their fighting positions in the small time available between the enemy bombardment and the infantry assault." "Entrances should be spaced a minimum of 40 feet apart to avoid the danger of one shell or bomb burst blocking two entrances." "Large systems of cave shelters should provide one entrance for every 25 men." | A |
| cut-and-cover limit | 6-in shells | FM515-44 para 67b, p.126 | "Unless they are constructed partially or wholly of concrete, cut-and-cover shelters do not offer much protection against shells heavier than the 6-inch type." | A |
| digging rate | 20-30 cu ft/h | FM515-44 para 22, p.33 | "As a rough guide, it may be stated that in medium soil, using standard size tools, a man in good condition can excavate between 20 and 30 cubic feet per hour." | A |
| foxhole time | 37 cu ft, 1½ man-hours | FM515-44 Table II p.34 (page image) | "Rifle ... Foxhole ... 10 x 10 [area camouflaged] ... 37 [cu ft] ... 1½ [man-hours required to construct in medium soil]" | A |
| foxhole | | FM515-44 paras 31-32, pp.47-48 | "They provide excellent protection against small-arms fire, artillery shell fragments, airplane fire or bombing, and the crushing action of tanks." "2 feet wide, 3½ feet long, 4 to 5 feet deep depending upon the height of the man" | A |
| deep dugouts in the front line | no, except for MGs | NFIO-16 Sec. 19 para 3, p.33 | "Bombproof shelters to insure protection against heavy high-explosive shells have to be dug deep and entered by a narrow opening and steps. This means that it takes an appreciable time to get men out of them, and as in a well-planned attack the assault will be sudden and unexpected, and the fire of the artillery will not be lifted from the front trench until the leading infantry of the assaulting line is almost into it, they are usually inadmissible in the front line, except for the protection of machine guns and their detachments, and for company headquarters." | A |
| slit trench | 1-2 ft x 7 ft | NFIO-16 para 8, p.34 | "Very good protection from a hostile bombardment is afforded by 'slit' trenches. These are trenches 1 foot to 2 feet wide and 7 feet deep ... Each 'slit' should be long enough to hold 10 to 12 men" | A |
| dugout rules | >= 2 exits; roofs | NFIO-16 para 9, pp.34-35 | "Every deep dugout must have two or more separate exits to facilitate rapid egress and in case one gets blocked." "Splinter-proof cover is afforded by a layer of logs or beams, 6 inches or upward in depth, covered over with a layer of not less than 1 foot of earth. The following forms a roof proof against a 6-inch high-explosive shell: A layer of rails or beams, 18 inches of earth, a layer of brick, 2½ feet of earth, another layer of brick 6 inches to 1 foot thick, and over all 6 inches of earth. ... this roof is fully 6 feet thick. Hence the dugout will require to be at least 10 feet deep" | A |
| traverses and breastworks | 9-12 ft; >= 10 ft | NFIO-16 pp.25-27 | traverses "should be made from 9 to 12 feet thick"; "Earth breastworks must be at least 10 feet thick at top" | A |
| shrapnel and instantaneous HE | 18 in / 2 ft earth | MTP30-41 Sec.21 paras 2-3, pp.40-41 | "A brick wall 9 in. thick, a bank of earth 18 in. thick, or the roof or floor of a good building, will be sufficient to stop the[m]"; instantaneous-fuze splinters "have a flat trajectory and sometimes [fly] for distances of 200 or 300 yds., but they have very [little] penetrative power and are stopped by a 9-in. wall, or a [bank] of earth 2 ft. thick." (pdftotext of a two-column page, words in brackets restored) | A |
| splinter-proof vs shell-proof earth | 1-2.5 ft vs 20-30 ft | MTP30-41 Sec.31 para 1 | "This protection is given by 12 in. to 2 ft. 6 in. of earth. It is unnecessary to have more than this amount as an earth cover is not shell-proof unless some 20 to 30 feet is used, and any thickness much less than this and more than 2 ft. 6 in. only increases the explosive force of the shell which may penetrate it." | A |
| bullet-proof thicknesses (1941) | see 16.1 | MTP30-41 Protection Table p.39 (page image) | Column (2): "Safe thickness in inches at [range illegible] yds. against (a) S.A.A. up to 7.92 mm. (bursts of 5 rounds L.A. fire or single shots A.P.); (b) bomb splinters". Remarks: chalk loose "Consolidation decreases protection"; clay "Much depends on type of clay"; coal "Unsatisfactory owing to pulverising effect of bullets"; sandbags "Thicknesses are the lowest multiples of sandbag dimensions" | A |
| bullet-proof (US 1907) | see 16.1 | Beach-07 para 15, pp.17-18 | "The following thickness of material may be considered as proof against small-arm projectiles at all ranges: Sand 24 in. Earth 30 in. ... Oak or other hard wood 24 in. ... Against field artillery. Sand 10 ft. Earth 13 ft. Clay 17 ft"; "Penetration in earth and sand is always less at very close ranges (50 to 100 feet) than at 500 yards." "A well-built wall with fine joints set in cement mortar, 9 inches thick, is practically bullet-proof." | A |
| hasty trench times (1907) | 15 min per 5 ft lying | Beach-07 paras 29-31, pp.28-29 | "The average time required by one man to make 5 ft. (2 paces) of this trench is, with large pick and shovel, 15 minutes; with small intrenching spade, 20 to 25 minutes." Kneeling: "25 minutes; with small intrenching spade, 45 minutes." Standing: "with large pick and shovel, 1 hour." | A |
| task (1907) | 1 cu yd/h | Beach-07 para 111 | "An untrained workman can excavate in ordinary soil one cubic yard of earth per hour for four consecutive hours." (the next figure, "[?] hours per man for the lifting of 4 cu. yds.", is OCR-garbled) | A |
| .303 bullet-proof earth | 3½ ft | Solano-15 Sec.31 para 6 | "Earth should not be less than 3½ feet thick to afford bullet-proof cover. If the soil is free from stones, a thickness of 4 feet is desirable." | B |
| German deep dugouts | | Edmonds-32 p.316 | "at the Somme it was to be deep mined dug-outs, with sometimes two storeys below ground, sheltering machine guns and their crews from harm during the bombardment. The garrisons of the first position remained below ground, close packed, uncomfortable, short of food, depressed, but still alive and ready on their officers' orders, when the barrage lifted, to issue forth with morale unbroken" | B |
| Allies had none | | Edmonds-32 p.156; pp.284-285 | "Deep-mined dug-outs, of which the enemy, as it was to be discovered at the Somme, had sufficient to shelter most of the garrison of the front defences, were practically unknown on the Allied side." "No deep (mined) dug-outs were constructed at this period in the front system" | B |
| several entrances | | Edmonds-32 p.438 | "Unfortunately the enemy's deep dug-outs had not been touched. Some of the entrances had been hit, but, as every dug-out had several, this was of small importance." | B |
| Unterstände vs Stollen | | Edmonds-32 p.451 (quoting Somme-Nord and the Württemberg history *Schwaben*) | "most of the shelters (Unterstände, not the mined dug-outs, Stollen) crushed in." "great, deep-mined dug-outs like tunnels, painfully constructed during the winter of 1914-15. Whole companies found shelter in them." | B (quoting A) |
| entrances buried | 4 entrances | Edmonds-32 p.452 | "The rest of the company in question was in a large mined dug-out, but the four entrances were covered up by the explosion, and the inmates imprisoned until the British retired." RIR 121: "the British arrived so quickly that there was not time for all the men to climb out of the deep dug-outs." | B |
| the race (doctrine) | | Edmonds-32 pp.288-289 | the assault "was not a race for the parapet between the attackers crossing the last lap of No Man's Land and the defenders clambering out of their dug-outs, but something which could be done at leisure." [Edmonds giving the British staff's expectation, which he criticises] | B |
| the race (verdict) | seconds to minutes | Edmonds-32 p.488 | "It might be a matter of a very few minutes, perhaps seconds ... The Germans, carefully trained in leaving their dug-outs quickly, were as a rule on the parapet first." | B |
| the race at Ovillers (IR 180) | | Edmonds-32 p.392, quoting *Schwaben* pp.108-9 | "It was of vital importance to lose not a second in taking up position in the open ... At 7.30 a.m. the hurricane of shells ceased as suddenly as it had begun. Our men at once clambered up the steep shafts leading from the dug-outs to daylight and ran singly or in groups to the nearest shell craters. The machine guns were pulled out of the dug-outs and hurriedly placed in position, their crews dragging the heavy ammunition boxes up the steps and out to the guns. A rough firing line was thus rapidly established." IR 180 "lost 78 killed and 124 wounded in the bombardment" | B (quoting A) |
| the race at Beaumont Hamel (RIR 119) | "a few minutes" | Edmonds-32 p.431 n.2, quoting the RIR 119 history | "everyone got ready and stood on the lower steps of the dug-outs, rifles in hand, waiting for the bombardment to lift. In a few minutes the shelling ceased, and we rushed up the steps and out into the crater positions." | B (quoting A) |
| VIII Corps gap | lift at zero-10 | Edmonds-32 pp.431-432 | heavy artillery "ordered to lift at 7.20 a.m., ten minutes before the assault"; "within five minutes it seemed that every enemy machine gun along the front was shooting incessantly ... Even before the heavy barrage lifted at 7.20 A.M., Germans appeared in the front line" | B |
| Gommecourt | | Edmonds-32 pp.466-467, 474-475 | 46th Div "were only halfway across No Man's Land when the defenders came up out of their dug-outs"; RIR 91: "Only the dug-outs were still intact"; 170th Rgt: "owing to the damage done to the entrances of the dug-outs, the men could not get out quickly enough, and were overrun by the Londoners"; "the losses in men, in consequence of there being plenty of deep dug-outs, were small." | B (quoting A) |
| single shells that did penetrate | | Edmonds-32 p.327 n.2; p.335 n. | "A heavy shell had penetrated a deep dug-out in this redoubt, killed a regimental staff"; French 240-mm mortar at Montauban: "The German dug-outs in the village were very deep, but one shell had entered the artillery command dug-out and killed the occupants." | B |
| shafts and the race | ~20 ft at 45°; within a minute | Masefield-17, ch. on the front line | "They have open mouths about four feet high, and slant down into the earth for about twenty feet at an angle of forty-five degrees. ... When the fire 'lifted' to let the attack begin, they raced up the stairs with their machine guns and had them in action within a minute. Sometimes the fire was too heavy for this ... and in these cases the garrison was destroyed in the shelters." | C (written 1917 from the ground and British accounts; not a participant) |
| dugout depth | 6.1-9.1 m | Wynne via Wiki | "Dugouts had been deepened from 6–9 ft (1.8–2.7 m) to 20–30 ft (6.1–9.1 m), 50 yd (46 m) apart and large enough for 25 men." | B (as cited by Wikipedia, not verified) |
| dugout depth | 8-10 m | Grenadier Walter, RIR 119, in R. Baumgartner, *This Carnival of Hell* (2010), as quoted at https://roadstothegreatwar-ww1.blogspot.com/2013/07/the-german-experience-at-battle-of-somme.html | "Our dugouts were eight to ten meters deep and had been strengthened with heavy wooden beams and railroad ties." | D (memory, as cited, not verified) |
| posture | 10 : 6 : 1 | Isegoria (2014), quoting "The Basic Field Manual" | "under artillery shell fire, ten out of ten men would be hit by shell fragments if they were standing. Only six of the ten would be hit if all were prone. Only one would be hit if they were in shallow trenches or in foxholes." | C (as cited; FM 21-100 (1941) was searched and does not contain it) |

**Caveats.**
- The 1944 thickness tables are design figures with a factor of safety. They are not thresholds where penetration stops: "approximations ... not necessarily minimum safe figures". The 1907, 1941 and 1944 bullet-proof figures for earth still agree within a factor of about 1.5: 0.6-1.1 m of loose earth or sand.
- Wet soil needs 50-100 % more (FM 5-15).
- A burst of MG fire on one spot needs about double the thickness (FM 5-15, MTP 30).
- The 1941 British pamphlet says earth thicker than 2 ft 6 in but well short of 20-30 ft makes a shell that penetrates more dangerous. A roof is therefore splinter-proof, or shell-proof only at great depth. A mechanism should not scale protection linearly with earth between those two points.
- The race: no source reached gives a measured time. "Within a minute" (Masefield), "a few minutes" (RIR 119), "a very few minutes, perhaps seconds" (Edmonds), and "within five minutes ... every enemy machine gun" (Edmonds) together give a band of about 0.5-5 min from the lift to MGs firing. The garrisons were ready on the steps, and the time falls as the shaft gets shorter.
- Dugout depth comes only from secondary or memory sources (6-12 m). No German regulation was reached.
- 1 July 1916 is a case where the attacker's shells were mostly shrapnel and 18-pdr HE with poor fuzes (see §4). Heavy hits did penetrate single dugouts.
- The posture ratio 10 : 6 : 1 is from a field manual not identified and is quoted only second-hand. The figures in the brief, "prone ~1/3 of standing" and "foxhole ~1/10-1/50", were not found in any source reached.

**Not reached.**
- WWII OR "casualty reduction by posture": BRL, ORO and the 21 AG ORS reports in Copp's *Montgomery's Scientists*. DTIC searches turned up only post-war lethal-area methodology (e.g. BRL-MR-3823, FM 6-141-1 (1975) with postures standing, prone and foxhole, but no values seen).
- Sheldon, *The German Army on the Somme* (2005), and Middlebrook, *The First Day on the Somme* (1971): archive.org lending copies only. Their search-inside was not used, because the automatic permission check refused it.
- Prior and Wilson.
- The German *Einzelheiten über Stellungsbau* (15 Dec 1916) and *Allgemeines über Stellungsbau* (1917/1918). The Tübingen scan of the 1918 edition, https://opendigi.ub.uni-tuebingen.de/opendigi/Ef503p-1a, timed out. The requirement of sentries at dugout mouths was not found.
- H.Dv. 316 and the Pionier manuals.
- The British "Notes on dugouts".
- *Manual of Field Engineering* 1911 (archive.org copy has no OCR; the PDF is 125 MB, over the limit), 1933 and 1936 (no OCR).
- *Textbook of Small Arms* 1909 (not found). The 1929 edition was read through its OCR and has no penetration table into earth or brick.
- FM 7-10 (1944) was read: it gives no foxhole time and refers to FM 5-15.
- The "~3 minutes" claim for RIR 99 / RIR 119 MGs was not found in any source reached. The RIR 119 text quoted by Edmonds says "In a few minutes".

## 17. Barricades and improvised cover

**For the mechanism:** walls and obstacles as contact and cover objects (the barricade that a
charging man must climb, that a defender fires over and both sides can hold at once), the protection
a wall gives against bullets of the period (whether a ball or bullet goes through), and loopholes as
firing positions. Used by the map's wall outlines (height, bullet-proof or not), the contact rule at
a wall, and by penetration checks for black-powder rifles and muskets.

### 17.1 The engineer's table

| quantity | value with unit (range) | conditions | grade | source key |
|---|---|---|---|---|
| mealie (maize) bag weight | about 200 lb (91 kg); "approximately 100 kilograms" | full sack of grain, Rorke's Drift | C (Hook), B/C (Chadwick) | [HK], [CHA] |
| biscuit box weight | "about a hundredweight" (51 kg); "approximately 50 kilograms" | full wooden box of ship's biscuit | C, B/C | [HK], [CHA] |
| mealie-bag wall height | 4 ft (1.2 m) | on top of a rock step of about 1.5 m on the north face | A (Chard's plan) | [NFO] plan |
| biscuit-box retrenchment height | 2 boxes at 16:30; "above four feet" later | | A / C | [C79], [HK] |
| mealie-bag redoubt height | "high above our walls"; "eight feet high" | two heaps of bags, hollow centre | A / C | [C80], [YNG] |
| stone kraal walls | "strongly built with high walls"; "too high for them to use it effectively to fire over" | dry stone | A | [C80] |
| garden wall | 5 ft (plan); "one metre" ([CHA]) | north of the ledge, gave the attacker cover | A / B | [NFO] plan, [CHA] |
| what the bags stopped | Zulu musket balls and spears, though bags were burst | | C | [HK]: "many of them were burst open by assegais and bullets"; "queer thuds as they plumped into the bags of mealies" |
| what biscuit boxes stopped | rattled under bullets; a man shot "through the space between two biscuit boxes" | gaps are the weak point | C | [HK] |
| Martini-Henry penetration (1877 manual) | about 12 in. fir, 5 in. oak, 0.3 in. iron, "nearly 2 feet" (60 cm) into earth | range not stated | A | [WTF] p. 47 |
| Martini-Henry penetration (1886 pocket-book) | "12 or 13'' into loose soil" (30-33 cm) | | A/B | [SPB] p. 26 per index |
| minimum parapet "even against musketry" | 3 ft (0.9 m) earth | measured crest to exterior crest | A | [WTF] p. 65 |
| sandbag size | empty: ? x 16 in. (first figure lost in the OCR); filled and flattened 18 x 10 in. (or ? x 6 in.); "about a bushel", about 1 cu ft of earth | British service sandbag | A/B | [SPB] p. 499 |
| loophole | 3 in. wide outside, splayed inside; vertical about 12 in. long; one per 15 man-minutes in a wall; loopholes in sandbags "3" wide in front, and 10" wide in rear", not less than 3-4 ft apart in walls | | A | [WTF] p. 62; [SPB] p. 499 |
| rates of fire (Martini-Henry) | 12 aimed or 25 unaimed per minute; "8 rounds per minute is a fair average at fixed target" | | A/B | [WTF] p. 47; [SPB] |

### 17.2 Sources and quotations

| quantity | value | source with page and URL | quotation | grade |
|---|---|---|---|---|
| mealie bags | ~200 lb | [HK] http://web.archive.org/web/2020id_/https://rorkesdriftvc.com/vc/hook_account.htm | "The mealie-bags were good big heavy things, weighing about 200 pounds each, and during the fight many of them were burst open by assegais and bullets" | C |
| biscuit boxes | ~1 cwt | [HK] | "They were big square wooden boxes, weighing about a hundredweight each." | C |
| bags and boxes | 100 kg, 50 kg | [CHA] https://www.samilitaryhistory.org/vol044gc.html | "heaps of mealie bags (approximately 100 kilograms in weight) and biscuit boxes (approximately 50 kilograms in weight) were made in front of the store" | B/C |
| ledge and garden wall | 1.5 m, 1 m | [CHA] | "a wall one metre high in the garden, which lay below the 1,5 metre high rocky outcrop on which the buildings stood" | B/C |
| wall heights | 4 ft | [NFO] plan facing p. 45, https://archive.org/details/zuluwar1879 | labels "Wall of Mealie Bags 4' high", "Mealie Bags 4' high", "Wall 5'", "Bank 2'" | A |
| biscuit-box line | above 4 ft | [HK] | "Lieutenant Chard instantly reduced the space by having a row of biscuit boxes drawn across the middle, above four feet high" | C |
| gaps | | [HK] | "another man was shot in the neck, I think by a bullet which came through the space between two biscuit boxes that were not quite close together" | C |
| bullets on the barricade | | [HK] | "there was an extraordinary rattle as the bullets struck the biscuit boxes, and queer thuds as they plumped into the bags of mealies" | C |
| kraal wall | high | [C80] | "the kraal, which was strongly built with high walls ... This wall was too high for them to use it effectively to fire over, and a Zulu no sooner showed his head over it than he was dropped" | A |
| rock step + bags | man-high | [PEE] | "A rock step almost the height of a man ran along the front of the position, and when it was surmounted by a row of mealie bags it proved impossible for the Zulus to climb it without exposing themselves to a bayonet thrust from above." | C |
| loopholed hospital | mattresses in windows | [SM] | "The windows and doors of the hospital were blocked up with mattresses, etc., and loopholes made through the walls both of the hospital and the storehouse." | A |
| Martini-Henry penetration | | [WTF] p. 47, https://archive.org/details/textbookfortifi00acadgoog | "It will pierce about 12 in. of fir, about 5 in. of oak, about 0·3 in. of iron and penetrate nearly 2 feet into earth." | A |
| Martini-Henry penetration | | [SPB] (1886), index "Penetration of rifle bullets, 26", https://archive.org/details/b28710332 | "The bullet has a penetration 12 or 13'' into loose soil." | A/B |
| Martini-Henry data | 480 gr bullet, 85 gr powder, MV about 1,353 ft/s | [SPB] | "wt. of bullet 480 grs."; "The powder charge is 85 grs."; "Its muzzle velocity is about 1353'" (OCR) | A/B |
| parapet | 3 ft | [WTF] p. 65 | "This should not be less than 3 feet, even against musketry" | A |
| walls vs shell | 3 ft+ | [WTF] p. 62 | "While walls will protect the defenders from shrapnel fire and splinters of shells, they will not resist the common shell from field guns unless they are of unusual thickness, 3 feet and upwards." | A |
| sandbag | | [SPB] p. 499 | "The sandbag, when empty, measures X 16 , and when filled and partially flattened down in a revetment, &c. measures 18" x 10", or n" x 6" : it holds about a bushel" (OCR as read; the first figures are lost at the margin) | A/B |
| loopholes | | [WTF] p. 62 | "(generally 3 inches wide) ; when vertical, the length ... is usually about 12 inches"; "A loophole generally takes 15 minutes for one man to make" | A |
| sand, earth, brick vs .303 (later period, for comparison) | sand in bags 18 in., unrammed earth 40 in., brick in lime 14 in., cement 9 in.; "50 rounds concentrated on one spot will breach a 9-inch brick wall at 200 yds." | a penetration table in the Clutterbuck diary, Christchurch City Libraries, https://heritage.christchurchcitylibraries.com/Archives/OSullivan/Clutterbuck/Diary/PDF/0050-010.pdf, as cited by a search summary, not verified; .303, not .450 | | D (not verified) |

Caveats: the 1877 and 1886 penetration figures give no range or target state; "2 feet" into earth
(1877) and "12 or 13 in." into loose soil (1886) disagree by half and must be held as a range (0.3-0.6
m). Grain in sacks is not earth; no figure for maize or for biscuit tins was found. A mud-brick wall
(the hospital and store were stone below and brick or mud-brick above, not settled here) has no
figure reached; the Zulus did not breach the walls with fire but broke in at doors and by fire to the
thatch. Nothing reached gives the penetration of round ball from a trade musket.
Not reached: the Hythe and Enfield trial reports for the Martini-Henry; the *Textbook of Small Arms*
1904/1909 (archive.org holds only the 1929 edition); *Treatise on Ammunition* of 1877-1887;
*Instruction in Military Engineering* Part I; Webley's excavation report (which would give the
foundations and the line of the walls); Dunne's *Reminiscences* (the redoubt as he built it).

## 18. Sources not reached before, tried again (agent B3)

The "not reached" lists of docs/38 §10, docs/42 §6 and §10 and B2's report, each tried once by
another route. Where each belongs: item 1 to docs/35 §9 (73 Easting); 2 to §10 row G15; 3 and 4
to §6 (when attacks stop); 5 to §6 and docs/38 (rounds per hit, suppression, buildings); 6 to the
1863 bands (musketry ranges); 7 to §4 (wire); 8 to §10 row Y5. They are kept here, in one place,
so that no other agent's section is edited; the owners of those rows can carry them over.

Standard of docs/38 §1. "pdf p." = page of the PDF file; "p." = printed page. "Snippet" = text seen only as an
archive.org full-text-search (search-inside) highlight of the scanned book, page image not opened: the words are the
scan's own words but the page number is not seen, so those are marked "snippet, page not seen".
Archive.org full-text search used: `https://archive.org/services/search/beta/page_production/?service_backend=fts&user_query=...`.

| # | Item | Route tried | Reached? | Numbers (quotation, page, URL) | Grade |
|---|---|---|---|---|---|
| 1 | Krause, *The Battle of 73 Easting, 26 Feb 1991: A Historical Introduction to a Simulation* (CMH/DARPA, 2 May 1991) | Web search -> Army Maneuver Center library PDF "73_Easting_Simulation_DARPA-1.pdf" (direct host timed out; got the Wayback copy). 142 pdf pp.; title list, Krause "Team Chief"; contents "Executive summary ... 'Toujours Pret' ... 'Action Front' ... Observations ... Methodology" | **Text reached** (OCR of a scan; the executive summary is two-column and the OCR interleaves the columns: quotations from it below are re-ordered by me, marked [reordered]) | Visibility: "a blowing sandstorm - a Shamal - which reduced visibility to between 200 to 1400 meters. For the morning and part of the afternoon helicopters were grounded." (pdf p. 10); "Visibility varied over time due to the sand storm from 200-1400 plus meters" (Observations, pdf p. 25); "At noon, the fog cleared only to be replaced by high winds and blowing sand.' Captain Dan Miller called this a real Shamal - visibility down to 200 meters." (pdf p. 12). Times: "At 1500 hours the long awaited order came" (pdf p. 12); "at about 1530 hours air burst artillery fell on SSG Lawrence's scout section" (pdf p. 12); "The Troop resumed eastward movement at about 1600 hours" (pdf p. 12); first kills "less then a minute. The time was 1607 hours" (pdf p. 13); "Eagle troop reported no casualties. The time was 1630 hours. This action of punching through the defenses took just 23 minutes." (pdf p. 14); "Echo's main action took less than 30 minutes" (pdf p. 25); exec. summary [reordered]: "At 1637 the defensive position was taken" and "Action for all three troops stopped at dusk, about 1700-1715" (pdf p. 3). Ranges: first Eagle tank engagement "Immediately finding the range through the laser-range finder at 1420 meters" (pdf p. 13); "Ten feet rise in ground over 500 meters did make the difference between being seen and unseen" (pdf p. 13); "Once T-72 were found and ranges up to 3750m for engagement were used" (pdf p. 25; the 3,750 m hit is a Ghost Troop tank, pdf p. 16); exec. summary [reordered]: "Visibility was limited at best with ranges of fire of 200-1400 meters" (pdf p. 3). Rounds: one HEAT round per tank into the building complex, "Near simultaneous fire from nine tanks" (pdf p. 12); three T-72 by one tank in under a minute (pdf p. 13). Iraqi losses (three troops, surveyed) [reordered]: "In the north 13 BMP's, 3 T-72 (more in 3AD sector, but not surveyed), in the center and south 24 T-72, 2 T-55, 11 BMP, 3 MTLB were killed. Numerous bunker positions and vehicles were destroyed. Eagle captured close to 300 EPW and Iron 237 EPW, with unknown numbers from Ghost troop." (pdf p. 3). Regiment, whole war: "Over 300 Iraqi armored vehicles were destroyed, over 2000 EPW's captured. The losses to the Regiment were: 6 killed in action and 17 wounded; with 4 M2 Bradley's and 2 M113 ... destroyed" (pdf p. 11). URL: https://web.archive.org/web/2025id_/https://mcoecbamcoepwprd01.blob.core.usgovcloudapi.net/library/ABOLC_BA_2018/Research_Modules_B/73_Easting/73_Easting_Simulation_DARPA-1.pdf | B (official historian's report from interviews, logs and a GPS ground survey 2 months after; the Eagle narrative quotes McMaster, A-like) |
| 1b | CALL Newsletter 92-4 / CALL Desert Storm bulletins | archive.org full-text search ("Center for Army Lessons Learned" "92-4") | Not reached (no hit) | - | - |
| 2 | Pz IV H and Panther A/G main-gun elevation/depression | (a) US TM-E 30-451 *Handbook on German Military Forces* (15 Mar 1945), archive.org `TME-30-4511945` djvu text; (b) US *Catalog of Enemy Ordnance Materiel* (1945), archive.org `CatalogOfEnemyOrdnanceMateriel`; (c) Lone Sentry *Tactical and Technical Trends* No. 20 and 27 (1943); (d) archive.org full-text search inside Chamberlain & Doyle, *Encyclopedia of German Tanks of World War Two* (lending copy `encyclopediaofge0000cham`) and Carruthers (ed.), *Panzer Combat Reports* (Pen & Sword 2013, `panzercombatrepo0000unse`) | **Primary not reached** (TM-E 30-451 and the Catalog give no elevation in their Pz IV / Panther tank specifications; TTT 20/27 none). **Secondary reached as snippets** | Chamberlain & Doyle (snippet, page not seen): Panther entries "Armament: One 7.5cm Kwk42 L/70 Traverse: 360° (hydraulic) 5° left 5° right (hand) Elevation: —8° +18° ... Sight: TZF12a ... Ammunition: 79" and a second entry "Elevation: —8° + 18° ... Sight: TZF12a ... Ammunition: 81" (Ausf A and, probably, G); a third KwK42 L/70 entry "Elevation: —8° +20°" (probably Ausf D, not checked). Pz IV with "7.5cm KwK40 L/48 Traverse: 360° (electric) Elevation: —8° +20° Sight: TZF5f/1 Ammunition: 87 Pzgr, Sprgr+Nebel" (87 rounds = Ausf H, inferred). https://archive.org/details/encyclopediaofge0000cham . Contrary wartime figure, Carruthers (snippet, page not seen), a reprinted Allied intelligence report on the long-75 Pz IV: "PzKw 4 Special is provided. Maximum elevation if 15° and depression -8°" and "Elevation - 15° ... Depression - 8°" https://archive.org/details/panzercombatrepo0000unse . TM-E 30-451 gives only the sight joint: "usually limited to — 20 degrees depression and +30 degrees elevation" (sights section; not the gun) https://archive.org/details/TME-30-4511945 | C/B for Chamberlain & Doyle (careful secondary, Jentz technical editor; snippet); C for the Carruthers snippet (wartime report, early Pz IV F2/G, page not seen) |
| 3 | ORO-T-289, D. K. Clark, *Casualties as a Measure of the Loss of Combat Effectiveness of an Infantry Battalion* (ORO, 1954) | archive.org `DTIC_AD0059384` (AD 059384), djvu text | **Text reached** | p. 20: "(1) Cumulative losses of enlisted men in the range of 7 to 48 percent (average 26 percent) are associated with the inability of an attacking infantry battalion to fulfill its mission. The unit may be able to continue the attack after a few hours if more than half the losses are incurred in a short time (no longer than 24 hours); otherwise it must revert to defense. (2) Cumulative losses of enlisted men in the range of 37 to 69 percent (average 52 percent) are associated with the withdrawal of an infantry battalion in defense to prevent its collapse which may be presumed to be imminent." Same page: "time to breakpoint ranged from 2 to 11 days [cat. I], in category II from 2 to 22 days, in category III from 6 to 17 days." Sample (p. 19 area): categories "I. Attack -> rapid reorganization -> attack 9; II. Attack -> defense ... 21; III. Defense -> withdrawal by order to secondary line 13; IV. Defense -> collapse 5". Conclusions (front matter): "The statement that a unit can be considered no longer combat effective when it has suffered a specific casualty percentage is a gross oversimplification not supported by combat data." Category III, about two-thirds "with high cumulative casualties, in the range of 42 to 71 percent" (later page, not pinned). 2-4-day breakpoints: "category I, enlisted men 13 to 34 percent, officers 0 to 31 percent; category II, enlisted men 4 to 23 percent". https://archive.org/download/DTIC_AD0059384/DTIC_AD0059384_djvu.txt | B (official OR study from corrected morning reports of WWII battalions; analysis, not a participant document) |
| 4 | Dupuy, *Understanding War* (1987), breakpoint chapter | archive.org title search and full-text search; Dupuy Institute blog ("C-WAM 4 (Breakpoints)") | **Not reached** (no scan on archive.org; the blog quotes only *Understanding Defeat* and Clark) | Only as cited: Combat Modeling for C3 primer (DTIC ADA226114) cites "T.N. Dupuy, Understanding War: History and Theory of Combat, pp. 81-89" (on defeat/suppression). Dupuy Institute blog (paraphrase): FM 105-5 shows attacker halting near 20 % and defender breaking near 40 % casualties; 15 of Clark's 43 cases broke after >40 %. https://dupuyinstitute.org/2018/04/16/c-wam-4-breakpoints/ | D (as cited, not verified) |
| 5 | Rowland, *The Stress of Battle* (2006) and "Assessments of combat degradation" (RUSI J. 131(2), 1986) | archive.org full-text search -> Rowland's own conference paper "Assessment of Combat Performance with Small Arms", in MORIMOC II proceedings (MORS, Feb 1989), DTIC ADA227842, pp. 582-592 | **Book and RUSI article not reached; Rowland's own 1989 paper reached** (it presents the same DOAE study; MORIMOC lists the RUSI 1986 article as its ref. 2) | p. 583: "Putting these factors together we obtained total degradations of the order of ten times between range and tactical trials although larger for rifles, and smaller for machine guns." p. 585: "battle casualties/rifleman about one tenth those attributable on trials, possibly down to one eighth at 3:1 force ratio. In absolute value, attack casualties inflicted by each defending rifleman present in a real battle were about 0.5 at 3:1 force ratio falling to the 0.25 at unity force ratio." and "This 10:1 ratio between the trials results and the results of the wars studied, is consistent with Marshal's participation factor of at most 15% for riflemen (which implies a degradation factor of at least 7:1" and "MGs in combat were about 15-25% as effective as on interactive combat trials, a degradation factor of about 1 in 5". p. 587 (bombardment): "to achieve 90% degradation a density of 0.4 lb. HE/square yard over a duration of one hour is as effective as a density of 4 lb. HE/square yard in 100 hours" and "for a given total weight of bombardment the shortest/sharpest provides the greatest degradation". p. 588: fortified defence a "1.65 factor"; at zero AFV and zero fortification "2 casualties/m.g. at 1:1 force ratio ... indicating a degradation factor of 6 on tactical trials". p. 590 (urban): "urban being 60% less effective with no attack tanks"; live urban "0.51 cas/defender at trial force ratio (of approx 3:1) to set against trial figures of 2 to 3.8:1 ranging with experience - differing by a factor of between 3.7 and 7.2:1 respectively, to be compared to the 7.2:1 to be expected in rural combat (for a machine gun-rifle mix.)". Suppression duration: not given in this paper (only bombardment duration as above). https://archive.org/download/DTIC_ADA227842/DTIC_ADA227842_djvu.txt | B (the analyst's own paper on DOAE trials + historical data) |
| 6 | Griffith, *Battle Tactics of the Civil War* (1987/89) = *Rally Once Again*; *Forward into Battle* (1981) | archive.org full-text search inside the lending copies `battletacticsofc0000grif`, `rallyonceagainba0000grif`, `forwardintobattl0000grif` | **Reached as snippets** (page numbers from the running heads that show in the snippets, "146 The Infantry Firefight", "147 The Infantry Firefight") | "the general average works out at 122 yards"; "one other 'early war' results, we find the average range itself is only 104 yards. 146 The Infantry Firefight"; "The average works out at 127 yards, with five references — exactly half - mentioning ..."; "The average works out as a range of 141 yards, or rather more than for the two earlier periods"; "the general difference between 104 yards for 'early war' and 141 yards for 'late war' is less impressive ..."; "the overall average range in the West, from my sample, was exactly 100 [yards]"; a comparison table: "Total ranges mentioned, in yards 1,033 Average range in yards 68 147" and "The average range for the seventeen fights was 68 yards" (comparator set, probably Napoleonic; not checked). https://archive.org/details/battletacticsofc0000grif (pp. ~145-147, chapter "The Infantry Firefight") | C (general secondary; his sample of reports; snippets) |
| 7 | British wire cutting with No. 106 fuze (1917), rounds per yard | archive.org full-text search -> Marble, *"The Infantry cannot do with a gun less"* (PhD 2003, archive.org `artillerybefmarble`), its appendices of transcribed GHQ documents | **Reached for 1916-17 rates; no per-yard figure for No. 106 found** | Artillery Notes No. 5, *Wire Cutting*, June 1916 (Marble App. 15, transcribed from IWM SS/CDS pamphlets): 2-in. trench mortar "one round per 10 sq. yds. of barbed wire, and one round per 6 sq. yds. of loose wire, would be a generous allowance"; trials "at the rate of one round per 40 sq. yds." and "1 round per 24 sq. yds."; 18-pr "best ranges ... between 1,800 and 2,400 yards"; "Wire can be cut up to about 3,500 yards"; "A rough rule is to allow 1/3 the number of hundreds of yards in the range for each yard of front" (i.e. 6-8 rounds/yard of front at 1,800-2,400 yd); heavy howitzers "unless a quick acting fuze is employed (such as No. 106), they are liable to create awkward obstacles". *Notes on Artillery*, June 1916 (App. 13, WO33/756): "five or six rounds per yard are then required for an entanglement ten yards deep" (18-pr shrapnel at 1,800-2,400 yd). SS139/4 *Artillery in Offensive Operations*, March 1917, App. IV "Ammunition in Relation to Tasks" (App. 19): "Wire-cutting 18-pdr. 7 (Shrapnel) + 5% H.E. per yard of front, for a depth of wire not exceeding the 50% zone of the gun at the range" (OCR "7_", digit read as 7). Same document: 4.5-in. how. "(when No. 106 fuze is provided) for cutting wire which is beyond the wire-cutting range of field guns (3,200-3,400 yards)". Marble's own text (p. 89): "The fuze allowed howitzers to cut wire reliably. This had two effects: one howitzer shell could cut twice as much wire as an 18-pounder gun shell, and howitzers could also cut wire on a reverse slope"; and "despite a paper in-service date of March 1916, meaningful quantities only arrived in early 1917". https://archive.org/download/artillerybefmarble/Pt4AppendicesMarble_djvu.txt ; https://archive.org/download/artillerybefmarble/Pt1ArtilleryBEFMarble_djvu.txt | A for the GHQ pamphlets (documents of the time, seen in Marble's edited transcription); B for Marble's 2:1 howitzer/18-pr statement |
| 8 | M829A1 120 mm APFSDS-T penetration | archive.org full-text search -> Zaloga, *Tanks at the Iron Curtain 1975-1990* (Osprey); web: Wikipedia "M829", Wikipedia/wikiwand "120x570mm NATO" | **Reached (secondary only)** | Zaloga, table "Estimated APFSDS performance in the 1980s (2,000m, RHA, vertical)": "M829A1 ... USA 1990 730"; same table M829 "1986 560", M829A2 "1992 850", DM33 "1987 480"; with his caveat "performance data on many of these rounds remains classified and the figures here are based on available public sources and should be treated with a bit of skepticism". Text on archive.org is a user upload of the Osprey book (https://archive.org/details/tanks-at-the-iron-curtain-1975-1990-the-ultimate-generation-of-cold-war-heavy-armor), page not given in the OCR. Wikipedia "M829" gives no A1 figure; M829 "540 mm ... at up to a 2,000 m range" citing Jane's (as cited, not verified). wikiwand "120x570mm NATO" table: M829A1 "650 mm at 2000 m (LoS at 60°)" (as cited, not verified). Spread for M829A1 at 2 km: ~650 (60° LoS basis, unclear) to 730 mm RHA (Zaloga, vertical); the requested 610-700 band not confirmed from Ogorkiewicz/Jane's | C (Zaloga, an estimate); D (wiki tables) |

## 19. Suppression by fire that does not hit

**For the mechanism.** Today a man is suppressed only by near-miss events: a round passing within
10 m or striking within 5 m, weighted by closeness and by the crack (docs/02 §3.5; senses
`near_miss_weight`; docs/06 S4/S10). A base of fire striking 30 m from a gun crew therefore
suppresses no one (Brécourt, docs/03 V2). The US field trials of 1970-78 measured how close fire
must come to make a man in a foxhole take cover. They found a logarithmic fall-off whose reach
grows steeply with the weapon: half the men took cover at about 3 m for a rifle or SMG round,
6 m for a 7.62 mm MG, 25 m for a .50 HMG, 35-50 m for a 60 mm bomb and about 100 m for a 105 mm
shell. A 7.62 mm burst striking 30 m away still put about one man in five down. **The reach of
suppression is set by the weapon's signature (bullet energy, burst size), not by a fixed few
metres; and at the scale of a section the volume of fire per metre of front matters more than
the miss distance of any one round.** A man stays down about 3 s per event (CDEC, docs/42 §15).
Doctrine of every period says the effect lasts about as long as the fire.

### 19.1 The engineer's table

The "P(S)" values are the share of men in foxholes (task: track a tank through a periscope) who
lowered the periscope after one round or one burst at that radial miss distance. These are
"reasoned suppression" trials (men safe, scored for staying up and for not being "hit"). The
curve is P(S) = ln(A/d)/B, clipped to [0,1]. Values marked (c) were computed here from the
fitted A, B.

| quantity | value (range) | unit | conditions | grade | key |
|---|---|---|---|---|---|
| **(1) Distance for P(S) = 0.5 / 0.9, direct fire, one round or burst** | | | | | |
| .45 SMG (M3) | 3 (1-3) / <1 | m | rounds past or into the berm in front; man in foxhole | A | BRYSON T.I |
| 5.56 mm rifle (M16A1) | 3 (1-3) / <1 | m | same | A | BRYSON T.I |
| 7.62 mm MG (M60) | 6 / 0.7 | m | pooled CDEC data | A (via review) | KUBALA, ALLEN |
| .50 HMG (M2) | 24-26 / 5-8 | m | players in protective bunkers, fire at a target just in front | A | BRYSON T.I |
| 20 mm cannon (M139) | 30-39 / 7-14 | m | same | A | BRYSON T.I |
| 40 mm HE grenade (Mk19) | 59-70 / 9-20 | m | same | A | BRYSON T.I |
| **(1) Same, indirect fire, ground burst, single round** | | | | | |
| 60 mm mortar | 35-48 / 16-24 | m | detonation in front of the man | A | BRYSON T.I; McKEARN |
| 81 mm mortar | 58-87 / 15-41 | m | same | A | same |
| 105 mm howitzer | 51-118 / 21-55 | m | same | A | same |
| 155 mm howitzer | 104-144 / 63-77 | m | same | A | same |
| 8 in howitzer | 257-392 / 126-169 | m | same | A | same |
| 2.75 in rocket; 105 mm HEP-T | 83-84; 93 / 43-49 | m | same | A | BRYSON T.I |
| Air burst instead of ground burst | larger reach (4.2 in to 8 in) | — | no number reached | B | WATSON-01 (citing DAR) |
| **(3) Fall-off with miss distance (P(S) per event, (c))** | | | | | |
| 7.62 mm MG | 0.83, 0.63, 0.50, 0.41, 0.33, **0.20**, 0.11, 0 | at 1, 3, 6, 10, 15, **30**, 50, 90 m | A = 89.556, B = 5.395 | A (fit), (c) | ALLEN, KUBALA |
| .50 HMG | 1.0, 1.0, 0.88, 0.74, 0.63, **0.45**, 0.31, 0.13, 0 | at 1, 3, 6, 10, 15, **30**, 50, 100, 161 m | A = 160.94, B = 3.740 | A (fit), (c) | ALLEN |
| 5.56 mm rifle | 0.74, 0.52, 0.39, 0.29, 0.21, **0.07**, 0 | at 1, 3, 6, 10, 15, **30**, 43 m | A = 42.719, B = 5.086 | A (fit), (c) | ALLEN |
| .45 SMG | 0.67, 0.47, 0.35, 0.26, 0.18, 0.06, 0 | at 1, 3, 6, 10, 15, 30, 42 m | A = 41.724, B = 5.549 | A (fit), (c) | ALLEN |
| 81 mm / 105 mm (ground burst) | 81: 0.97, 0.70, 0.33 at 30, 50, 100 m; 105: 1.0, 0.95, 0.59, 0.22 at 30, 50, 100, 200 m | | A, B in 19.2 | A (fit), (c) | ALLEN |
| Range at which the effect is zero (A) | rifle/SMG ~42; 7.62 MG ~90; .50 ~160; 81 mm ~184; 105 mm ~305; 8 in ~1,120 | m | same fits | A (fit) | ALLEN |
| Shape between 3.5 and 15 m (subjective "perceived danger") | linear, shallow: going from 0 to 15 m costs less than 9 extra rounds add | 0-6 scale | men in a pit, rounds overhead at 0-15 m lateral, 1/3/10 rounds | A | KUSHNICK |
| Attention to a passing round | "within approximately 13 meters" taken as dangerous; beyond it attention wanes | m | estimate of miss distance by sound | A (as cited there) | KUSHNICK p. 5-36 |
| **(2) Duration** | | | | | |
| Time down per round (measured) | ~3 (gamma means 2.9-4.4; up to 17) | s | already in docs/42 §15 (e) | B (A data) | MUELLER |
| Field-trial target rule, 1960s | 3.6 s, + 0.6 s for each further round within 2 m | s | a model input for pop-up targets, **not** a measurement | A (as a rule) | KUSHNICK p. 2-23; KUBALA |
| Model inputs of the 1970s | 10-60 constant; AMSWAG mean 15 (men), 10 (vehicles); NWC 5-10 s per state, 1-3 states | s | "merely best guesses" | D (model inputs) | ALLEN; KUBALA |
| Vietnam veterans: first act on fire / second act | 62 % "Hit the ground"; of those 48 % "Fired toward the sound" within 2.5 s | % / s | questionnaire, US troops RVN, 1971 | B (recall) | KUSHNICK pp. 4-35/36 |
| Interval between bursts | 4 s more suppressive than 12 s; 3 vs 6 rounds a burst "little or no effect" | — | SASE II, M60/M2/M16 | A | BRYSON (SASE II) |
| Doctrine on lasting effect | as long as the fire (US 1944, 1978); "after a few minutes" fire again (French 1918) | — | | A | FM710-44; docs/42 §15 FM630-78, FAN8 |
| **(4) Area fire: rate per front** | | | | | |
| Small arms, 50 % / 90 % of men suppressed, 100 m front | rifle 68-128 / 293-413; SMG 103-135 / 342-450; .50 HMG 23-25 / 75-100; 20 mm 19-25 / 63-75; 40 mm 16-25 / 45-50 | rounds/min | i.e. rifle 0.7-1.3 / 2.9-4.1, HMG 0.23-0.25 / 0.75-1.0 rounds per m of front per min | A | BRYSON T.II |
| Indirect, 50 % / 90 %, 500 m front | 60 mm 15-17 / 47-50; 81 mm 8-10 / 24-25; 105 mm 5-10 / 15-25; 155 mm 4-10 / 12-25; 8 in 2-5 / 5-10 | rounds/min | 0.01-0.03 / 0.03-0.1 rounds per m per min | A | BRYSON T.II |
| US indirect MG fire, 1945 | neutralization 2,000; interdiction 500; harassing 250 | rounds/min per 100 x 100 yd square | ~22 / 5.5 / 2.7 rounds per m of front per min (c); 8 guns for neutralization | A | FM2355 par. 212 |
| British MG, 1942 | at most 50 yd of front per gun; bursts 25 rounds; frontal barrage at least 1 gun per 30 yd | — | | A | SAT7-3 Lessons 96, 123 |
| US MG rates of fire, 1945 | HMG slow 60-65, medium 125, rapid 250; LMG 40, 75, 150 | rounds/min | | A | FM2355 par. 182 |
| Beaten zone, one HMG, level ground, M2 ball | ~150 x 1 (500 yd, range read from the figure), 90 x 2 (1,000), 65 x 3 (1,500), 55 x 4 (2,000) | yd long x wide | 82 % of shots; 4 guns in battery ~150 x 20 yd at any range | A | FM2355 pars. 157, 212 |
| British ORS neutralising density (artillery) | 0.02-0.08 lb/sq yd/hr | | in docs/42 §15 (e), not repeated | C | EVANS-W |
| **(5) Cover, training, company, cue** | | | | | |
| Frontal-parapet foxhole against a standard foxhole | 62 % less suppressed | | SASE II | A | BRYSON (SASE II) |
| Concealed against visible positions | less suppressed (no number) | | DACTS | A | KUBALA |
| Covered against open foxhole, simulated 155 mm | less suppressed; no difference for 81 mm | | SUPEX IIIA | A | BRYSON |
| Burst behind the man against in front | 60 mm at 50 m: P(S) 0.11 behind, 0.47 in front | | SUPEX IIIB; men said they use the sight of the burst | A | SYMP SUPEX IIIB exec. summary |
| Alone against in a group | alone 43-115 % more suppressed | | SASE II | A | BRYSON (SASE II) |
| Told how lethal the weapons are (indoctrinated) | 40 % more suppressed | | SASE II | A | BRYSON (SASE II) |
| Overhead bursts against bursts into the berm in front | about the same | | SESDA, M60 | A | BRYSON (SESDA) |
| Experience | combat veterans fear what really kills; new troops fear signature | — | Stouffer, Marshall (Korea) via the 1972 review | C | KUSHNICK pp. 2-16/18 |

### 19.2 Sources and quotations

Keys:
- **KUSHNICK** = S. A. Kushnick and J. O. Duffy, *The Identification of Objective Relationships between Small Arms Fire Characteristics and Effectiveness of Suppressive Fire*, Litton-Mellonics for ARPA, Final Report TR-72/002, April 1972, DTIC AD519874. https://archive.org/download/DTIC_AD0519874/DTIC_AD0519874_djvu.txt (also https://apps.dtic.mil/sti/pdfs/AD0519874.pdf). A (field experiments and interviews of the time; some subjective scales).
- **KUBALA** = Kubala & Warnick, ARI TR-79-A19 (1979), DTIC ADA071116, https://archive.org/download/DTIC_ADA071116/DTIC_ADA071116_djvu.txt. Already in docs/42 §15. A as a review.
- **SYMP** = *The Fort Sill Fire Suppression Symposium Report, 24-25 July 1979*, DTIC ADA081134, https://archive.org/download/DTIC_ADA081134/DTIC_ADA081134_djvu.txt. Already in docs/42 §15. It reprints the next two items.
- **BRYSON** = Marion R. Bryson (Scientific Advisor, HQ USACDEC), "CDEC Suppression Experimentation", in SYMP pp. III-C-1 to III-C-24. It summarises DUCS (1975), DACTS (1975), the DAR (Apr 1976, AD-B010579L), SASE II (Aug 1976, AD-B013211), SUPEX (Feb 1977, FC029B, AD-B017116L), SESDA (1977), SUPEX IIIA (Jun 1978) and IIIB (Nov 1978), with Tables I and II (p. III-C-23). A: the experimenting command's own summary of its trials. The OCR of the tables is clean enough to read, and the slide copy (SYMP slides 11-12) agrees with it.
- **ALLEN** = Philip M. Allen (AMSAA), "Review and Evaluation of Current Suppression Models with Proposal for Interim Model", reprinted in SYMP (§2.3, "The CDEC Model", report pp. 9-10). It gives the fitted A, B. A for the fit (CDEC data), B as a review.
- **McKEARN** = C. F. McKearn & D. E. Brown (CDEC), "Three dimensional curve fitting techniques to express suppression as a function of range and aspect angle", *Proc. 23rd Conference on the Design of Experiments* (1978), DTIC ADA058134, https://archive.org/download/DTIC_ADA058134/DTIC_ADA058134_djvu.txt. Fig. 2 gives the SUPEX II fits. A.
- **WATSON-01** = *The Operational Effectiveness of Medium Caliber Airburst Munitions* (2001), DTIC ADA401417, https://archive.org/download/DTIC_ADA401417/DTIC_ADA401417_djvu.txt, pp. 36-38. B. Author not noted. It cites the DAR and D. J. J. Jaya-Ratnam (DERA), "Close Combat Suppression" (NDIA 1999), the latter not reached.
- **FM2355** = War Department, FM 23-55, *Browning Machine Guns, Caliber .30, M1917A1, M1919A4, and M1919A6* (1945), https://archive.org/details/FM23-55 (djvu text). A.
- **FM710-44** = FM 7-10, *Infantry Rifle Company, Infantry Regiment* (1944), https://archive.org/details/fm-7-10-infantry-rifle-company-infantry-regiment-1944. A.
- **SAT7-3** = *Small Arms Training, Vol. I, Pamphlet No. 7, .303-inch Machine Gun, Part III: Fire Control* (War Office, 1942), https://archive.org/details/1942-uk-sat-1-pam-7-pt-3. A.
- MUELLER, EVANS-W, FM630-78, FAN8: as in docs/42 §15.2 (not repeated here).

| quantity | value | source (page/table) | quotation (verbatim) | grade |
|---|---|---|---|---|
| What the CDEC series measured | reasoned suppression | BRYSON p. III-C-10 | "Reasoned suppression was defined as that suppression resulting from a conscious decision by the suppressee to take cover because of perceived physical danger. This is as opposed to physical suppression (injury, death, obscuration) and unreasoned suppression (panic, fear, etc.)." | A |
| SUPEX method | periscope up = silhouette up | BRYSON p. III-C-16/17 | "The players' mission was to acquire target tanks and simulate firing an antitank missile at these targets located at ranges of approximately 1400 meters. The players were instructed to respond to in¬ coming rounds by lowering or raising their periscopes as they believed they would if they were the silhouette immediately to the front of their foxhole." ... "an analysis performed on the percent of the players tha[t] suppressed as a function of the distance that a round impacted from the player's silhouette." ; "the proximity within which single rounds and five- round bursts of various weapon systems must impact to achieve a .5 and .9 probability of suppression." | A |
| Table I (distance for P(S) .5 / .9) | as in 19.1 | BRYSON Table I p. III-C-23 (OCR) | "TABLE I PROXIMITY OF FIRE REQUIRED FOR GIVEN PROBABILITY OF SUPPRESSION WEAPON DAR ... SUPEX ... M-3 3 1 ... M- 16A1 3 1 0 0 ... M-2 24 26 0 5 8 0 Ml 3 9 30 39 0 7 14 0 MK1 9 59 70 0 9 20 0 60mm 35 48 46 21 24 16 81mm 72 87 58 34 41 15 105 How 118 91 51 55 4 6 21 105 HEP-T 93 93 0 43 4 9 0 2.75" 84 83 0 43 44 0 155mm 144 106 104 77 72 63 8" 392 257 0 169 126 0" (columns: DAR, SUPEX I/II, SUPEX III at .5; the same at .9; 0 = not tested or under 1 m) | A |
| Table II (volume) | as in 19.1 | BRYSON Table II p. III-C-23 | "VOLUME OF FIRE NECESSARY TO CAUSE GIVEN PERCENT OF SUPPRESSION OVER A 100 (or 500) METER FRONT (RDS per minute) ... M-3 100 103 135 342 450 M-16A1 100 68 128 293 413 M* 2 100 23 25 75 1 00 M139 100 19 25 63 75 MK19 100 • 16 25 45 50 60mm 500 . 17 IS 47 50 81mm 500 * 8 10 24 25 105 How 500 5 10 15 2S 105 HEP-T 500 6 10 19 25 2.75" 500 7 10 20 30 155mm 500 4 10 12 25 8" 500 2 5 5 10"; "The repetition of the 10 and the 2S in the SUPEX is a peculiarity of the scenario used, not an indication that those weapons are equally effective." | A |
| The fit | P(S) = ln(A/RMD)/(-B) | ALLEN §2.3 | "Suppression was assumed to follow a logarithmic function ... where RMD is the radial miss distance of a given round." "Direct Fire M3 M16A1 M60 M2 M139 ■ A 41.724 42.719 89.556 160.940 674.37 B -5. S49 -S .086 -5.395 -3.740 -4.8 60 Indirect Fire (Ground Burst) 60mm Mortar 81mm Mortar 4. 2 in Mortar 105mm Howitzer 8in Howitzer A 65, 482 183.800 213.840 304,990 1120.78 B -11.2799 -1.8674 -1.740 -1.8960 -2.1009" ; "the only target posture considered was personnel in foxholes with head and shoulders exposed" | A (fit) |
| M60 at 6 m / under 1 m | 0.5 / 0.9 | KUBALA p. 2-9, Fig. 2-1 | "For the M60 machinegun, A = 89.556 and B * 5.395. ... a miss distances of 6 meters results in a .5 prof ability of suppression, while a miss distance of less than 1 meter is required for a .9 probability of suppression." | A |
| SUPEX II exponential fits | P = A e^(bx) | McKEARN Fig. 2 | "60mm Mortar 1.61911 -.02453 81 mm Mortar 1.50512 -.01262 105mm Howitzer 1.64851 -.01306 105mm. HEP - T 1.70799 -.01317 2.75 in Rocket 1.77098 -.01530 155mm Howitzer 3.26843 -.01773 8 in Howitzer 1 .58806 -.00450" | A |
| SASE II findings | interval, cover, company, indoctrination | BRYSON pp. III-C-14/15 | "The number of rounds (e.g., 3 vs. 6) of ball ammuni¬ tion per burst of automatic fire has little or no effect on the suppressiveness of the fire. However, the time interval (e.g., 4 sec vs. 12 sec) between bursts has a significant effect"; "The degree that a soldier is suppressed by incoming fire can be approximated by a mathematic[a]l model which in¬ cludes the natural logarithm of his distance to the incoming fire."; "Soldiers who have received indoctrination stre[s]sing the lethality and dangerousness of weapon systems are more suppressed (401) by the systems" [OCR "(401)" = (40 %)]; "Soldiers operating independently were found to be more suppressed (43% t[o] 115%) under similar conditions than collocated soldiers operating in groups."; "Soldiers defending from frontal parapet foxholes were significantly less suppressed (624) than soldiers de¬ fending from standard foxholes." [OCR "(624)" = (62 %)] | A |
| Random beats systematic | | same | "Classes of fire whi[ch] result in a random distribution of fire throughout the target area are more suppressive than classes which result in fire being distri¬ buted in a systematic pattern." (SESDA, p. III-C-18, says the opposite for traversing against pseudorandom bursts: see 19.3) | A |
| Overhead against berm | same | BRYSON p. III-C-18 (SESDA) | "bursts of fire directed overhead by the M60 machinegun at a player's position had relatively the same probability of suppressing the player as did bursts of fire directed into the berm forwar[d] of the player." | A |
| Aspect | front and back | SYMP, SUPEX IIIB exec. summary | "if a 60 mm mortar shell was detonated 50 meters from a player, the probability of his being suppr[e]ssed by the detonation would be .47 if the shell exploded in front of him (0 degrees) and .11 If It exploded behind him (180 degrees)." ; "this varia¬ tion In suppression was due to the lack of visual Information available to them from detonations occurlng behind them." | A |
| DUCS | tracking time cut | BRYSON p. III-C-10/11 | "When subjected to simulated ,50 cal. machinegun fire, the mean tracking (productive) time of player personnel was degraded approximately 57 percent." ; 7.62 mm "approximately 61 percent"; blanks "approximately 44 percent" | A |
| Concealment; single shots | | KUBALA p. 2-10 | "targets in concealed positions were less suppressed than those in visible positions." ; "rounds fired singly over a 30-second period tended to be more suppressive than rounds fired in 3-round bursts when the same total number of rounds were fired per unit of time." | A |
| Volume against proximity | | KUSHNICK p. 6-1, 5-59/60 | "It is concluded from the fie[l]d experiments that volume of fire is a better determinant of suppression than is proximity of passing rounds. Also, project[ile] impact signature is, at the least, as effective a producer of suppression as the auditory signa[t]ure of passing projectiles." ; "for all of the weapons, the predicted value of the perceived dangerousness scale is higher for 10 round[s] at 15 meters lateral miss distance, than for one or three rounds at zero meters." | A |
| Perceived-danger regression | Y = B0 + B1·rounds + B2·metres | KUSHNICK Table 5-19 (OCR) | "6o 1.5127 2.0506 2.8463 3.0748 3.7603 4.0823 61 0.1657 0.1977 0.2215 0.2364 0.1076 0.2092 0.0053 ..." (XM19, M1A1, M16, AK47, M60, .50; B1 per round 0.11-0.24; the B2 column is lost in the OCR, magnitudes ~0.005-0.04 per m, sign lost) | A (OCR partly garbled) |
| 13 m | | KUSHNICK p. 5-36 | "within approximately 13 meters rounds are considered dangerous and the individual soldier is atten¬ tive to the nearness of the rounds. Beyond 13 meters, the rounds are not considered dangerous and attention to their location w[a]nes" (citing CDEC Project Analysis 21.9, 1969) | A (as cited there) |
| Safe-trial caveat | | KUSHNICK p. 6-2 | "Under the recognizably safe conditions that were [e]nforced during the experiments of this study, indi¬ vidual subject variables such as intelligence, edu¬ cation, time in service, and time in combat were found to be more related to the individual's choice of suppressive behavior than were weapons character¬ istics and situational variables." | A |
| Mediators | | KUSHNICK p. 6-10 | "Factors which tend to mediate the suppressive effects of weapons are: Nature of the mission - Availability of cover Combat experience of the individual - Training Time in co[m]bat Psychological makeup of the individual" | A |
| The 2-m / 3.6-s rule | a target program | KUSHNICK p. 2-23 | "if two b[u]llets pass within 2 meters of a single target in 0.04 minutes (and the target is not hit in this period), the target will fall and remain down for 0.06 minutes." ; "one grenade nea[r] miss within 5 meters also caused sup¬ pression for 0.06 minutes. Each additional near miss (rifle or grenade) caused the target to remain suppressed for an additional 0.01 minutes" | A (a rule, not data) |
| Return fire in 2.5 s | Vietnam questionnaire | KUSHNICK pp. 4-35/36 | "In question 22 the most frequently given response was "Hit the ground." This response accounts for 62 percent of all answers"; "of the persons responding with the "Hit the ground" answer to question 22, 48 percent or nearly half responded with "Fired toward the sound of enemy weapons."" ; "the elapsed time between action 1 ("Hi[t] the ground") and action 2 ("Fired toward the sound of enemy weapons") was only 2-1/2 seconds" | B (recall) |
| Low volume, total effect | Vietnam interviews | KUSHNICK p. 4-40 | "In spite of the low volume of fire as described in the interview q[u]oted above, the sup¬ pressive effects of the fire were immediate and complete." | B |
| Experience | | KUSHNICK p. 2-18 | "Marshall (96) concludes that except for some initial sup¬ pressive effects when sounds and visual effects of weapons were unfamiliar, our troops in Korea were suppressed only when th[e] enemy threat was real." | C (Marshall, as cited) |
| Model durations | | ALLEN §2.1, §2.7 | "us is an input mean duration of suppression (usually 10 seconds for vehicles and 15 seconds for personnel)"; NWC: "a target will become unsuppressed (provided no new fire is received) afte[r] the next battle interval (S to 10 seconds)" | D (inputs) |
| "Tens of seconds" | | KUBALA, in SYMP | "Kinney states that "suppression is a short-term transient degradation...," and defines "short-term" as being "in the order of tens of seconds."" ; "the literature reports great variability in the estimated duration of suppression." | D (opinion) |
| Defender takes cover during the fire | US 1944 | FM710-44 par. 132a, pp. 158-159 | "The platoon takes cover during the hostile artillery prepara- tion and assumes firing positions as soon as the artillery fire has lifted." | A |
| Fire superiority | US 1944 | FM710-44, squad fire and maneuver, pp. 175-176 | "Fire -superiority is gained by subjecting the enemy to fire of such accuracy and intensity that his fire becomes so in- accurate or so reduced in volume as to be ineffective; once gained, it must be maintained." ; "Complete fire superiority is required for men to advance over open ground in the face of an unbeaten enemy." | A |
| Indirect MG neutralization | US 1945 | FM2355 pars. 211c and 212c-d, pp. 213-215 | "Neutralization fire is fire delivered to cancel, balance or limit the effectiveness of an enemy area, weapon, installation, or force. Its chief use is to prevent the enemy from using his weapons effectively and to deny him effective observation."; "A square 100 yards on a side is employed as a target unit. Except for neutraliza- tion fire[,] which requires the fire of two platoons per square, two such squares can be covered, by one platoon."; "the beaten zone of four guns firing in battery about 1[5]0 yards long and 20 yards wide, at any range."; table: "Neutralization 1 sq. ... Ammunition per minute Rounds 2,000 ... Interdiction ... 500 1,000 ... Harrassing 250 500" | A |
| MG rates | US 1945 | FM2355 par. 182h, pp. 182-183 | "(c) Rapid, approximately one belt (250 rounds) per minute, fired in 15 bursts of from 15 to 20 rounds each." (HMG; slow 60-65, medium 125; LMG 40, 75, 150) | A |
| Beaten zone | US 1945 | FM2355 par. 157, Fig. 98, p. 165 | "90 YDS LONG 2 YDS WIDE" at 1,000 yd; "65 YDS. LONG 3 YDS WIDE" at 1,500; "55 YDS LONG 4 YDS WIDE" at 2,000 (M2 ball); "82 percent of the shots are [u]niformly grouped around the center of impact" | A |
| MG front per gun | British 1942 | SAT7-3 Lesson 96 par. 3 | "The greatest width of front which can be effectively engaged at any range is 50 yards per gun. The length of bursts of machine guns will normally be 25 rounds at all ranges." ; "as the range, the error in determining the range ..., the area of the beaten zone, and the angle of descent of the bullet increase, the destructive or neutralizing effect of the fire of each machine gun becomes greatly reduced." | A |
| MG barrage | British 1942 | SAT7-3 Lesson 123 | "As a rough guide, for a frontal barrage, at least one gun per 30 yards of front will be needed." | A |

### 19.3 What is disputed

- **Linear or logarithmic fall-off.** Litton (KUSHNICK) found perceived danger falling linearly from 0 to 15 m; CDEC found a logarithmic fall. Kubala & Warnick reconcile them: Litton's nearest miss was about 3.5 m, and "most of the curvilinearity occurs below 3.5 meters". Prefer the CDEC form: it is behavioural (the periscope goes down), not a rating.
- **2 m / 5 m against 25-100 m.** The 2-m, 3.6-s rule (and docs/03's "P = 0.5 at 6 m" for every weapon) was a 1960s target program or the M60 curve alone. CDEC shows the reach scales with the weapon, by about x4 from 7.62 mm to .50 and x10-20 from rifle to mortar. The pack's 10 m pass / 5 m strike window cuts off a tail that the M60 fit puts at P ~ 0.2 at 30 m and 0.1 at 50 m. The two CDEC fits for the same weapons differ by up to ~2x in distance (Table I: DAR and SUPEX columns; 105 mm 51-118 m for P = 0.5). Use the middle of the range as default and the ends as sensitivity.
- **Label of the fifth direct-fire fit.** ALLEN's "M139" (A = 674.37) gives P = 0.5 at 59 m, which is Table I's Mk19 value; Table I gives the M139 30-39 m. One of the two is mislabelled. Use Table I.
- **Burst or round.** SUPEX gives one figure for "single rounds and five-round bursts". SASE II says rounds per burst (3 against 6) hardly matter but the interval does, and DACTS found single shots more suppressive than 3-round bursts for the same rounds per minute. Read one event as one trigger pull (a burst), not one bullet.
- **Random or systematic fire.** SASE II found random distribution more suppressive; SESDA (selected SASE II trials) found traversing bursts more suppressive than pseudorandom ones. Unresolved; no rule should depend on it.
- **Safe men, and the absolute level.** Every number here comes from men who knew they were safe: periscopes, scoring, a buzzer. Kushnick states the safe condition made individual traits matter more than the weapon, and that the physiological measures showed little anxiety. Real fire should suppress more and longer at the same distance. Vietnam and Korea recall says low volumes gave "immediate and complete" suppression, yet half the men who hit the ground fired back within 2.5 s. Rowland's ~1/10 degradation (docs/42 §18 item 5) is the only absolute calibration reached. Prefer the trial distances as **lower bounds on reach** and as ratios between weapons.
- **Duration.** The only measured value is ~3 s a round (docs/42 §15). The SASE II finding that a 4-s interval suppresses more than a 12-s interval is consistent with a decay time of a few seconds (my inference). Model inputs of 10-60 s and AMSWAG's 15 s are guesses by their authors' own account. Doctrine (US 1944: defenders man positions "as soon as the artillery fire has lifted") agrees with seconds, not minutes. The minutes-long "morale" effect (ORS, docs/42 §15) needs heavy bombardment and is a separate state (stress), not suppression.
- **Rates per front differ ~20x between sources.** SUPEX: 90 % suppression of a 100-m front with ~1 HMG round per metre per minute, rifles ~3-4, **observed fire on known foxholes**. FM 23-55: 2,000 rounds a minute on a 100-yd square (~22 per metre of front) for **unobserved indirect MG fire** at 1,000+ yd. The difference is aim: the manual fills an area whose men are not seen, the trial lays bursts near men seen. Use SUPEX for observed or located targets and FM 23-55 or SAT for area fire on a position not seen.

### 19.4 The rule, stated generally, with data keys

A man suppresses when he perceives a threat event near him: a crack or whine overhead, a strike
he sees or hears, a burst. Each event, at radial distance d from him, puts him down (stops
firing, stops observing, goes to ground or stays in his hole) with probability
p = clamp(ln(R0/d) / k, 0, 1), with R0 and k per **cue class**. The class is set by what he
perceives: projectile energy for bullets, and charge for bursts. These are ratios measured in
safe trials; the absolute scale is a pack calibration (the Rowland degradation, docs/42 §18).
Once down he stays down for a hold time drawn about `supp_hold_s`; each further event within
the hold renews it. When events stop he comes up within a few holds; doctrine of every era: the
effect lasts as long as the fire. Repeated events raise stress (slow, minutes; docs/10), and
that, not suppression, carries a longer effect. A burst behind him, unseen, counts less; a man
in a parapet hole or concealed, less; a man alone, more. For area fire on men not seen, the
rule reads the rate per metre of front over the frontage the man is in, as an event rate. The
events then fall at random within the beaten zone, so the distance rule applies unchanged.

Keys (per pack; defaults are the 1944-1990 US trial values, any era by cue class):

| key | unit | default | range | grade | note |
|---|---|---|---|---|---|
| `supp_d50_m.small_bullet` (pistol / 5.56, under ~1.8 kJ) | m | 3 | 1-3.4 | A | BRYSON, ALLEN |
| `supp_d50_m.rifle_mg_burst` (7.62-.30 MG burst) | m | 6 | 3-10 | A (one fit) | KUBALA; .30-06 vs 7.62 NATO not tested |
| `supp_d50_m.hmg` (.50) | m | 25 | 24-26 | A | |
| `supp_d50_m.cannon_20_40` | m | 35 (20 mm), 65 (40 mm HE) | 30-70 | A | |
| `supp_d50_m.burst_60mm` / `81mm` / `105mm` / `155mm` / `203mm` | m | 42 / 72 / 90 / 120 / 320 | 35-48 / 58-87 / 51-118 / 104-144 / 257-392 | A | ground burst, in front |
| `supp_slope_k` | — | 5.4 (small arms), 3.7 (HMG), 1.9 (HE) | 1.3-5.5 | A (fits) | R0 = d50·e^(k/2) |
| `supp_hold_s` | s | 3 | 2-5 (tail to 17) | B (A data) | docs/42 §15 MUELLER |
| `supp_hold_extend_s` | s | 0.6 per further event | 0.6-3 | D | KUSHNICK rule, not data |
| `supp_aspect_behind_factor` | — | 0.25 | 0.2-0.5 | A (one point: 0.11/0.47) | SUPEX IIIB |
| `supp_parapet_factor` | — | 0.4 | 0.3-0.6 | A (62 % less) | SASE II |
| `supp_alone_factor` | — | 1.8 | 1.4-2.2 | A | SASE II |
| `supp_naive_factor` (untrained or told the weapon is lethal) | — | 1.4 | 1.0-1.6 | A (indoctrination) / C (experience) | SASE II; Marshall via KUSHNICK |
| `area_fire_r_per_m_min.observed_50` | rounds/m/min | rifle 1.0, HMG 0.24, 60 mm 0.03, 105 mm 0.015 | Table II | A | BRYSON T.II |
| `area_fire_r_per_m_min.observed_90` | rounds/m/min | rifle 3.5, HMG 0.9, 60 mm 0.1, 105 mm 0.04 | Table II | A | |
| `mg_front_per_gun_m` (area fire, unobserved) | m | 27 (1 gun per 30 yd) | 27-46 (30-50 yd) | A | SAT7-3 |
| `mg_neutralize_r_per_m_min` (indirect, 100-yd deep) | rounds/m/min | 22 | 5.5 (interdiction)-22 | A | FM2355 |

Era and army differences with a source: the cue class carries the era (a musket ball or an arrow
has no CDEC value; docs/06 §3.3 already gives cue kinds: Crack, Pass, Strike, Blast). For
pre-1900 missiles R0 is D until a source is found; KUSHNICK's finding that perceived danger rises
with projectile kinetic energy is the only general handle (A, qualitative). British 1942 and US
1945 MG area-fire rules agree within 2x. Covered elsewhere: HE lethal areas and posture
(docs/42 §15, §16); ORS neutralising and "morale" densities and their duration (docs/42 §15 (e),
EVANS-W); suppression-to-pin thresholds and stress (docs/10); cue kinds (docs/06 §3.3).

### 19.5 What would test it

- **Drill (training field, no live fire; memory "training-field-baseline").** One man in a foxhole
  with a task (observe a moving vehicle at 1,400 m). Bursts at fixed radial distances 1-100 m in
  front. Read the share who stop the task after one event, against Table I and the fits: 7.62 MG
  0.5 at 6 m, 0.2 at 30 m; .50 0.5 at 24-26 m; 81 mm 0.5 at 58-87 m. Same with the burst behind
  (0.11 against 0.47 for 60 mm at 50 m).
- **Drill: volume.** A 100-m front of 10 men in holes under 1, 3 and 10 rounds per metre per
  minute of rifle fire and 0.25 and 1 of HMG fire. Read the share of man-time suppressed against
  Table II (50 % / 90 %).
- **Drill: hold.** Single events 10, 15 and 20 s apart (the CDEC design). Read time down per event,
  mean ~3 s, against MUELLER; then the same fire with 4-s and 12-s burst intervals, where 4 s should
  suppress more.
- **Brécourt (docs/03 V2; held out for this rule).** Two .30 cal MGs strike ~30 m from the gun
  crews. By the fits, a single burst at 30 m puts ~0.2 of the crew down (M60 curve). By volume,
  two LMGs at medium-rapid (75-150 rounds a minute each) on a ~50-100 m position give 1.5-6
  rounds per metre per minute, above the 90 % rifle-class level. Read the share of crew-time
  suppressed during the base of fire and the German fire on the assault team; band from Winters's
  account (not set here).
- **Hedgerow / Lanzerath (in the repo) and Goose Green Darwin Hill (docs/43 §5).** Read how long
  defenders stay down after a base of fire lifts, against "as soon as the fire has lifted"
  (seconds to tens of seconds).
- **Long Tan (docs/43 §6)**, where fire fell 50-100 m from own troops. Read whether the attackers
  in the 105 mm beaten zone stopped firing, against 105 mm d50 51-118 m.

### Not reached

- The CDEC reports themselves: DAR (AD-B010579L), SASE II (AD-B013211), SUPEX final (FC029B, AD-B017116L), SESDA, SUPEX IIIA/IIIB full reports, DACTS (FC023). Archive.org full-text search found only citations; these are AD-B (limited) numbers, not mirrored. Reached only through BRYSON, ALLEN, KUBALA and McKEARN.
- Aiken, Phillips & Stribling, "Individual Suppression as Induced by Direct Fire Solid Projectile Weapons: Its Effect and Duration", ARI paper, 30 Apr 1975: cited in SYMP; not found on archive.org.
- Army Scientific Advisory Panel Ad Hoc Group on Fire Suppression (1975), DTIC ADA017784: downloaded (text on archive.org), not read for numbers in the time.
- Rowland, *The Stress of Battle* (2006); Rowland & Speight, *Military Operations Research* (2007): web search found no open text. Storr, RUSI Defence Systems (2009): not tried beyond a search. Wigram (1943) as quoted: not reached.
- Dstl/DERA: Jaya-Ratnam, "Close Combat Suppression: Need, Assessment and Use" (NDIA 1999): only as cited in WATSON-01. Cook (SDE), NDIA Small Arms 2007 slides (suppression measures feeding Dstl CAEn): host unreachable, the Wayback copy truncated at 1 MB.
- German H.Dv. 130/2a, H.Dv. 73 (Niederhalten): archive.org full-text search gave only Bundeswehr manuals. FM 7-10 1942 and FM 23-45 not read (FM 7-10 1944 and FM 23-55 1945 read instead). Small Arms Training Pam. 7 Pt. II (rates for the Vickers): not read.
- JANUS/CASTFOREM near-miss radii documentation: not searched (time); ALLEN's model survey (AMSWAG, DYNTACS, CARMONETTE, NWC) stands in for 1970s model inputs.

### 19.6 How long a man stays down; shields; ranks; habituation (agent U3, 13 December)

Read for the suppression law's hold (docs/50 §8). **The finding corrects 19.1 (2) and docs/42
§15 (e): MUELLER's ~3 s was measured after single shell bursts (81, 105, 155 mm), not after
passing rounds.** No measured time down after a passing round was found.

| quantity | value (range) | unit | conditions | grade | key |
|---|---|---|---|---|---|
| Time down after one burst, 81 mm | mean 3.17 (0-16.15) | s | N 445; gamma lambda 0.686, r 2.174 (mean r/lambda, computed here) | A | MUELLER-P p. 81 |
| same, 105 mm | mean 2.94 (0-13.7) | s | N 348; lambda 0.468, r 1.374 | A | MUELLER-P p. 81 |
| same, 155 mm | mean 4.41 (0-16.75) | s | N 101; lambda 0.587, r 2.591 | A | MUELLER-P p. 81 |
| pooled by sample (computed here) | mean 3.22, shape 1.91 | s, 1 | the three above | A | — |
| Growth with the shell | none monotone (105 mm the shortest); "we know of no evidence" that a more lethal weapon takes longer to recover from | — | | A (data) / B (review) | MUELLER-P; SYMP (Horrigan section) |
| Neutralisation and the number of rounds | "correlated with the number of rounds fired rather than their lethality" | — | British OR, 1944 (AORG Report 179, as summarised) | C | BRITART |
| Duration data in 1975 | "There is no data available, either qualitative or quantitative, on the duration of suppression"; models use "a constant duration of suppression of 10 - 60 seconds" | — | expert panel | D | ADHOC p. 87 |
| Model inputs | AMSWAG 15 s (men), 10 s (vehicles); NWC 1-3 intervals of 5-10 s; DIVLEV (artillery against a battery) "total suppression during period of attack and subsequent 15 min" (30 min on later attacks within 5 h) | s, min | inputs, "best estimates" | D | SYMP; ADHOC App. D |
| Recovery after a bombardment lifts (WW II, abstracts) | Il Casone 1944: effect "disappeared after 3 minutes" (a prisoner); Garigliano 1944: Germans had 1-2 h to recover, no neutralisation; Gothic Line: a 10-min delay, "neutralized"; Fontanelice: infantry arrived "before they had time to take up their weapons" | min | No 1 ORS and AORG reports, abstracted 1989 | C | SAIC App. E |
| Densities (Goodwood) | 0.17 lb/sq yd neutralises with an armoured attack; 0.56 lb/sq yd in 45 min then 0.1 neutralised troops in open defences | lb/sq yd | MORU 23 | C | SAIC App. E |
| The authors' conclusion | "some durational effect after the bombardment ceases. This effect is transitory"; a threshold intensity below which nothing | — | WW II data review | C | SAIC p. 7-3 |
| Doctrine and review on lasting effect | "as long as the fires continue and for some brief, indeterminate period thereafter" | — | | D | DUPUY p. 251 |
| Overhead cover | MUELLER-P's men sat under "several layers of wire mesh and steel plates" and still went down per burst for ~3 s; SUPEX IIIA: covered less suppressed than open for simulated 155 mm, no difference for 81 mm (no number) | — | | A (qualitative) | MUELLER-P p. 60; BRYSON III-C-18 |
| Gun shield; a tank's crew head out | **no number found** | | only a 1973 anecdote (a non-killing hit on a turret stopped a crew 8-10 min) | D | ADHOC; KUBALA |
| Men in ranks under passing balls | **no number found**: du Picq, qualitative ("fearful whistlings that make heads duck"; "one flinches and the bullets are fired into the air") | — | | C | DUPICQ |
| Habituation | **no rate found**; 46 % of ~700 wounded (N. Africa) said their most-feared weapon became less frightening with time, against ~1/4 of 48 psychiatric casualties; with experience men fear weapons "with real striking power" more and the others less | % | survey | B | STOUFFER vol. 2 ch. 5 |
| Expectation | Germans came up after 3 min "because [they] knew infantry attacks followed bombardment" | — | | C | SAIC serial 10.05 |

Keys:
- **MUELLER-P** = M. P. Mueller and K.-H. Pietsch, *Human Factors in Field Experimentation: Design and Analysis of an Analytical Suppression Model*, Naval Postgraduate School MS thesis, September 1978, DTIC ADA061417, https://archive.org/download/DTIC_ADA061417/DTIC_ADA061417_djvu.txt. Set-up pp. 60-62 (CDEC SUPEX II, Fort Hunter Liggett: four foxhole-bunkers "covered with several layers of wire mesh and steel plates"; 81, 105, 155 mm projectiles or equivalent charges "randomly detonated one at a time with the time between detonations randomly selected from three possibilities of ten, fifteen, and twenty seconds"); p. 80: "The suppression time data, which were collected in seconds, represent the time for which an individual remains suppressed as a reaction of a single round."; table p. 81 ("Caliber λ r N interval range: 81 mm 0.686 2.174 445 0.5 0 to 16.15; 105 mm 0.468 1.374 348 0.4 0 to 13.7; 155 mm 0.587 2.591 101 0.5 0 to 16.75"). A. The 10-20 s spacing caps what one event can show.
- **ADHOC** = Army Scientific Advisory Panel, Ad Hoc Group on Fire Suppression (1975), DTIC ADA017784, archive.org text. p. 87 and summary.
- **SAIC** = Frame, McEnany and Kladivko, *Combat Operational Data Analysis: An Examination of World War II Suppression Data*, SAIC-89/1098 (1989), DTIC ADA206606, https://archive.org/download/DTIC_ADA206606/DTIC_ADA206606_djvu.txt, App. E (abstracts of No 1 ORS, AORG and MORU reports), p. 7-3.
- **BRITART** = britishartillery.co.uk, "Weight of Fire" (citing AORG Report 179, 1944): "There was no information about recovery rates or how long the effect lasted." C.
- **DUPUY** = T. N. Dupuy, *Understanding War* (1987), p. 251, as quoted. D.
- **STOUFFER** = Stouffer et al., *The American Soldier*, vol. 2 (1949), ch. 5 (~pp. 231-237), archive.org text. B.
- **DUPICQ** = Ardant du Picq, *Battle Studies* (Project Gutenberg 7294). C.
- SYMP, BRYSON, KUBALA, KUSHNICK as in 19.2.

What it means for the law (docs/50 §8): the fixed 3 s hold is the measured hold of a shell burst
(A), and an extrapolation for a passing round (D; the 1960s target rule's 3.6 s agrees); no
source scales the hold with the shell. Table II's volume (19.1 (4)) needs ~10-22 s down per burst
that puts a man down under the law (docs/50 §8) and no measured single-event hold gives it: the
gap is not in the single event. Whether a man under a continuing rate of fire stays down between
events (the doctrine of every period: "as long as the fire"; the 1970s Horrigan rule "the firing
time plus four mean intervals", a model) has no measurement. Table II's columns carry the names of
the reports that gave Table I (DAR, SUPEX); how its volumes were obtained (observed, or computed
from the single events with a model's duration) is not said in BRYSON: not resolved.

Not reached (U3): Rowland, *The Stress of Battle* (2006) and Rowland & Speight (2007) (no open
text); AORG Memos 635 and 535A, No 2 ORS Memo 7 ("The morale effects of artillery"), 24/Gen/2431
(1943), Wigram's notes, Copp's *Montgomery's Scientists* (titles in SAIC's bibliography; none
online); DTIC ADA951850 (No 2 ORS NW Europe; DTIC direct PDFs failed); SUPEX/DAR/SASE II
themselves; Aiken, Phillips & Stribling 1975; AMSAA TM 142 (Blakeslee 1972); Hughes *Firepower*,
Janis *Air War and Emotional Stress*, Rachman *Fear and Courage* (lending only); Swank & Marchand
1946.

## 20. A position that gives itself up

**For the mechanism** (docs/41 §8 (b): "Men surrender one by one, never as a body"). Today the
contact rules act on formed bodies. A man in open order or in a trench gives up on his own nerve,
and nothing makes a trench bay, a section post or a gun crew give up together. The sources agree on
what the gap needs. In the WWII West the usual end of a position was a **group surrender, decided
in the group and authorised by its NCO or officer**. It came when the enemy was in or over the
position, or the position was cut off and its weapons silenced (Shils and Janowitz 1948). Once
entered, defenders who could not withdraw surrendered about twice as often as they were killed
(Rowland 1989). **The decision belongs to the post, not the man: the triggers are the enemy at
grenade range or firing into the pits, no way back, ammunition gone and the neighbouring posts
taken. Losses are a weak and late term. Tanks matter by getting the attacker into the post (they
suppress and blow in the pits); once a post is entered, the surrender share does not depend on
them.**

Not redone here: when an *attack* stops (docs/42 §6: triggers, not a loss threshold; Clark, HERO).
§6 also gives the defender's side at battalion level: withdrawal at 37-69 % cumulative losses, mean 52 %.

### 20.1 The engineer's table

| quantity | value (range) | unit | conditions | grade | key |
|---|---|---|---|---|---|
| surrendered (incl. wounded) : killed, defenders of a position that is entered and cannot withdraw | **2 (1.5-3)** | ratio | WWII, European, mostly urban historical battles (DOAE sample); the ratio was not sensitive to AFV density or force ratio; it changed only when the position was completely surrounded | B (Rowland's own paper); 3 is D (as cited) | ROW89; SOB-blog |
| the same when completely surrounded | 20 % killed, 60 % captured (incl. wounded), 20 % withdraw | share of defenders | as above | D (as cited, not verified) | SOB-blog |
| missing (nearly all captured in overrun posts) : killed, a defending battalion front entered by tanks and infantry | **6.5** (383 missing : 59 killed; missing = 48 % of 797 losses) | ratio | Tobruk, 29 Apr-4 May 1941, Australian posts without anti-tank weapons, overrun at dawn by tanks with infantry | B (official history from the records) | AOH p. 235 n. 7 |
| attacker's missing : killed in the same fight, the side not overrun | 1.3 (213 : 167) | ratio | Axis, same battle | B | AOH p. 235 n. 7 |
| section posts entered (pits blown in by tank fire, grenades into the pits) that surrendered | **~11 of 13** named posts (R6 and R7 held; R4 held "until after midday", end not stated) | share of posts | Tobruk 1 May 1941; posts of ~10-26 men with 2 LMG/MMG each and rifles; tanks at 100-200 yd | B (count by me from the text) | AOH pp. 209-214 |
| losses at which an entered post gave up | 65 % (17 of 26, S6); otherwise "until their ammunition was exhausted" (S7, 11 men) | share of the post | Tobruk | B | AOH p. 210 |
| tanks per defending MG for near-total suppression of resolute posts | 2 (no defending AT fire) | tanks per MG | Tobruk 1941 as Rowland reads it | B | ROW89 p. 586 |
| "shock" (defenders could act but do not) from "invulnerable" tanks | ~50 % of cases; tank attacks in general ~10 % of battles; surprise + invulnerable tanks 70 % | share of battles | DOAE historical analysis (WWII) | D (as cited by a review, not verified) | SOB-blog5 |
| "hard core" who hold the group to fighting | 10-15 % of enlisted men; more among NCOs, much more among junior officers | share | German army, West, 1944-45 | A/B | SJ48 p. 286 |
| gun crew's standing order when charged home | leave the guns, "retire with them into the adjacent squares of infantry" | rule | British horse artillery, Waterloo 1815 | A | MERC |
| rear-arm position at close range, out of ammunition | white flags ~20 min after the attack restarted; prisoners ≤ 74 of ~92 | min; men | Darwin Hill 1982, a platoon of RI 12's command and service company ("cocineros, abastecedores", D) beside rifle platoons | A/B (time), D (count) | docs/43 §5 |
| gun position entered by a small party | ~12 prisoners, 15-20 killed of ~50-60 (the rest ran) | men | Brécourt 1944, four 105 mm guns in a trench | C | docs/39 §5 |
| surrender contagion between battles | +0.27 SD (0.21-0.32) in logged POWs per SD of recent POWs from the same army; +0.13-0.25 SD after commanders surrendered | standardised coefficients | 597 battles, 1939-2011 (operational scale) | B (working paper) | LZ17 |

**For a single assault of minutes to an hour** (the model's scale): take the ratio of 2 surrendered to 1
killed for defenders caught in a position they cannot leave. Take the Tobruk count, about 11 posts in
13, as the chance that a post the enemy enters, or whose pits are being blown in, gives up rather
than dies in place. The decision falls in the minutes after the enemy reaches grenade range or the
post's weapons are silenced. Accumulated losses do not set it.

### 20.2 Sources and quotations

Keys:
- **SJ48** = Edward A. Shils and Morris Janowitz, "Cohesion and Disintegration in the Wehrmacht in
  World War II", *Public Opinion Quarterly* 12(2), Summer 1948, pp. 280-315 (from front-line
  interrogations and interviews of POWs by the Intelligence Section, PWD SHAEF). Read as page images
  for pp. 280-289 in the copy at
  https://patcosta.com/wp-content/uploads/2024/07/Cohesion-and-Disintegration-in-the-Wehrmacht-by-Edward-Shils-and-Morris-Janowitz-Public-Opinion-Quarterly-Vol-12-No-2-1948-.pdf
  (a JSTOR print of 11 pages; it stops at p. 289). For pp. 290-315 I saw only a summarising fetch of
  https://pdfcoffee.com/shils-janowitz-cohesion-and-disintegration-in-the-wehrmacht-pdf-free.html
  (marked "fetch"). Grade A for what interrogators of the time recorded; B as analysis.
- **ROW89** = David Rowland, "Assessment of Combat Performance with Small Arms", in *MORIMOC II*
  (MORS, Feb 1989), DTIC ADA227842, pp. 582-592 (figures ~pp. 600-620; OCR page footers, so a page number may be off by one), DOAE trials plus historical
  analysis. https://archive.org/download/DTIC_ADA227842/DTIC_ADA227842_djvu.txt (B; the analyst's
  own paper; this is the paper docs/42 §18 item 5 used; in quotations the OCR's "v" for "w" is corrected).
- **SR99** = L. R. Speight and D. Rowland, "Modelling the Mobile Land Battle: Combat Degradation and
  Criteria for Defeat", *Military Operations Research* 4(3), 1999, pp. 57-58 and exec. summary p. 3,
  DTIC ADA368840, https://archive.org/download/DTIC_ADA368840/DTIC_ADA368840_djvu.txt (B).
- **AOH** = Barton Maughan, *Tobruk and El Alamein* (Australia in the War of 1939-1945, Army, vol.
  III, AWM 1966), ch. 6 "Assault Withstood", pp. 195-235, quoting Maj. Fell's written account (A
  within B). https://s3-ap-southeast-2.amazonaws.com/awm-media/collection/RCDIG1070057/document/5519386.PDF
  (B; official history).
- **LZ17** = Todd Lehmann and Yuri Zhukov, "Until the Bitter End? The Diffusion of Surrender Across
  Battles", working paper, 22 June 2017,
  https://sites.lsa.umich.edu/wp-content/uploads/sites/140/2017/07/2017_LehmannZhukov_Surrender_201706.pdf
  (B; published later in *International Organization*, not checked against the journal version).
- **MERC** = Cavalié Mercer, *Journal of the Waterloo Campaign* (1870), vol. II, the 18 June
  narrative (page not pinned in the OCR), https://archive.org/download/journalwaterloo02mercgoog/journalwaterloo02mercgoog_djvu.txt (A).
- **SPIL** = Roger J. Spiller, "S.L.A. Marshall and the Ratio of Fire", *RUSI Journal* 133(4),
  1988, pp. 63-71, https://archive.org/download/pdfy-zueukhIJDa6woF9R/1988-spiller_djvu.txt (B).
- **SOB-blog**, **SOB-blog5** = a personal blog's chapter notes on Rowland, *The Stress of Battle*
  (TSO 2006): https://www.themself.org/2013/12/stress-of-battle-part-2-op-research-on-urban-battles/
  and https://www.themself.org/2013/12/stress-of-battle-5-ww2-heroism-surprise/ (read through a
  summarising fetch). They are only a pointer to the book: every figure from them is D, "as cited,
  not verified".
- **ORO-K** = a US Army thesis, *PSYOP in Stabilization and Reconstruction Operations: Preparing for Korean ...*, DTIC ADA432971, citing ORO-T-12, ORO-T-16 and
  ORO-T-40 (Kahn and Segal, *Psychological Warfare and Other Factors Affecting the Surrender of North
  Korean and Chinese Forces*, ORO 1953), https://archive.org/download/DTIC_ADA432971/DTIC_ADA432971_djvu.txt
  (C; ORO reports as cited, not verified).
- **WAT** = Alexander Watson, *Enduring the Great War* (CUP 2008) and *Ring of Steel* (2014):
  archive.org full-text-search snippets only (page not seen); B for the book, the words are snippets.

| quantity | value | source | quotation (verbatim) | grade |
|---|---|---|---|---|
| how resistance ended in the West | units fought on until overrun and cut into pieces | SJ48 p. 281 | "resistance which was more than token resistance on the part of most divisions continued until they were overpowered or overrun in a way which, by breaking communication lines, prevented individual battalions and companies from operating in a coherent fashion. Disintegration through desertion was insignificant, while active surrender, individually or in groups, remained extremely limited throughout the entire Western campaign." | A/B |
| the causes of disintegration | separation, communications, leaders, losses, supply | SJ48 p. 281 | "Once disruption of primary group life resulted through separation, breaks in communications, loss of leadership, depletion of personnel, or major and prolonged breaks in the supply of food and medical care, such an ascendancy of preoccupation with physical survival developed that there was very little 'last-ditch' resistance." | A/B |
| the classes of surrender | active (single, group by agreement, group "by order of or with approval of NCO or officer"), passive (non-resistance, token resistance), routine resistance, last-ditch | SJ48 p. 282 | "Active surrender (deliberate decision to give up to the enemy as he approaches and taking steps to facilitate capture, e.g., by sending emissaries, by signalling, by calling out, etc.)"; "Routine resistance: rote or mechanical, but effective execution of orders as given from above with discontinuance when the enemy becomes overwhelmingly powerful and aggressive" | A/B |
| the sampling bias | last-ditch fighters are missing from POW samples | SJ48 p. 282 | "(This type of soldier is greatly underrepresented in studies of samples of Ps/W. Therefore the study of Ps/W alone does not give an adequate picture of the resistive qualities of the German soldier.)" | A/B |
| group surrender as a decision | discussion in the group; emissary; refusing aggressive orders | SJ48 p. 283 | "the decision to surrender as a group was arrived at as a result of group discussion and mutual agreement"; "There were other forms of group surrender ... e.g., the sending of an emissary to arrange terms with the enemy, the refusal to carry out aggressive orders, or to fight a way out of encirclement." | A/B |
| passive surrender: waiting to be overrun | — | SJ48 p. 283 | "Non-resistant passive surrender frequently occurred in the case of soldiers who lay in their foxholes or hid in the cellars or barns, sometimes self-narcotized by fear, or sometimes deliberately waiting to be overrun." | A/B |
| the leader's authorisation | — | SJ48 p. 286 | "one of the chief forms of disintegration which occurred in the last stages of the war took the form of group surrender in which, after ample discussion within the unit, the authorization of the leading personalities and often of the NCO's had been granted for the offering of token resistance to facilitate capture, or even for outright group surrender." | A/B |
| hard core | 10-15 % of EM | SJ48 p. 286 | "the 'hard core,' who approximated about ten to fifteen per cent of the total of enlisted men; the percentage was higher for non-commissioned officers and was very much higher among the junior officers." | A/B |
| scratch units break first | hastily formed, mixed units; Volkssturm | SJ48 p. 288 | "Deterioration of group solidarity ... was most frequently found in hastily fabricated units"; Volkssturm: "As soon as they were left to their own devices, they disintegrated from within, deserting in large numbers to their homes, hiding, permitting themselves to be captured, etc." | A/B |
| isolation in small groups | groups of 3-4 under artillery; days alone in a cellar or bunker | SJ48 pp. 288-289 | "In February and March of 1945, isolated remnants of platoons and companies were surrendering in groups with increasing frequency. The tactical situation of defensive fighting under heavy American artillery bombardment and the deployment of rear outposts forced soldiers to take refuge in cellars, trenches, and other underground shelters in small groups of three and four." | A/B |
| when a retreat breaks up | — | SJ48 p. 289 | "An army in retreat breaks up only when the retreat is poorly organized, when command is lost over the men, so that they become separated from their units and become stragglers, or when enemy penetrations isolate larger or smaller formations from the main group." | A/B |
| officers and NCOs, 1945 | officers rarely led a group surrender; senior NCOs allowed token resistance | SJ48 p. 296 (fetch) | (fetch, not checked word for word) desertion by officers "extremely rare" and "only occasionally did they bring about the group surrender of their men"; senior NCOs "made it possible for them to offer only token resistance or to allow themselves to be overrun" | B (fetch) |
| surrendered : killed once entered | 2 : 1 unless they could withdraw | ROW89 p. 589 (Fig. 16) | "on trials battles, with no more real threat than simulators, most defenders fought to the end - that is until 'killed' ... In real, live fire, battles a very different picture was apparent (Fig 16); unless they could withdraw, then twice as many defenders surrendered, or surrendered wounded, as were killed. So given the possibility of defence withdrawal the outcome would typically be as shown here. These ratios were not sensitive to attack AFV density or force ratio - or to anything except to being totally surrounded." | B |
| tanks and grenades at Tobruk | 2 tanks per post; surrender | ROW89 p. 586 | "Typical actions described in the Australian Official History recounted the attack on each half platoon post by two German tanks. These bombarded the posts, then a few infantry dismounted under cover of tank fire and dropped grenades into the weapon pits forcing the defenders to surrender. Here near total suppression was achieved with two tanks per machine gun" | B |
| the model's surrender probabilities came from history | — | ROW89 p. 592 | "Probabilities of withdrawal and surrender were based on analyses of historical data." (the values are not printed in the OCR) | B |
| armies differ in the loss at which they surrender | — | SR99 p. 3 (exec. summary) and p. 58 | "armies which characteristically impose low casualty rates on their attackers tend to surrender when their own casualty rates are low"; "a very significant association between the ability of an army to inflict casualties in the defence; the casualty level at which a force will surrender; and the expected rate of retreat ... The relationship between the first index and the second appears to be linear" | B (the studies are "not yet in the public domain") |
| the overrun remnant | — | SR99 p. 58 | "The overrun remnants will then have to surrender or withdraw under the most hazardous circumstances." | B |
| a post taken by tanks | Fell's account | AOH p. 209 | "By 0730 hrs the ground mist had cleared and I could see two German tanks surrounding S1. S1 was bombarded from a range of 100 to 200 yards by these tanks ... These tanks then moved on S2 and when within 200 yards they concentrated on the sangars and pits, blowing away the sandbags and destroying the sangars. Each tank had two or three infantrymen, riding in or on the tank. These men, under cover of the tank fire, eventually dropped grenades into the weapon-pit. We then surrendered and were taken out by the tank crews" | A (in B) |
| posts in turn | — | AOH p. 210 | "Some surrendered after their gun emplacements had been blasted in; in others the garrison held off the enemy until their ammunition was exhausted. In turn Posts S3, R, R1, R2 and R3 were captured but Post R4 ... held out until after midday. ... S5 in the centre of the main penetration was overrun at first light but S6 ... was not surrendered until 9 a.m., when 17 out of the garrison of 26 had become casualties. S4 (Corporal Deering) resisted until after 11 a.m." | B |
| a surrounded post | 11 men, 2 Brens, a rifle | AOH p. 210 | "It was manned by eleven men under Corporal Thomson, who were armed with two Bren guns and a rifle. They were surrounded during the night when the penetration was made, and next day held the enemy off until their ammunition was exhausted. Grenades thrown into the underground shelters enforced their surrender about 11 a.m." | B |
| the posts' weapons and cover | no overhead cover; tanks drove men below ground | AOH p. 210 | "There was no overhead cover above the fire-bays and communication trenches of the posts. Fire directed from the tanks standing over them damaged the automatic weapons and drove most of the defenders below ground." | B |
| one more post | — | AOH p. 214 | "Post R5 was surrounded, its weapon-pits blown in and its surrender enforced about 1 p.m." | B |
| the attackers expected surrender to bombing | — | AOH p. 224 n. 5 | "The Germans who captured the garrison of S2 expressed surprise that they had not come out and surrendered after the Stuka attacks." | A (in B) |
| losses, both sides | fortress 59 k, 355 w, 383 missing (797); Axis 167 k, 574 w, 213 missing (954) | AOH p. 235 n. 7 | table as printed ("Fortress casualties from 29th April to 4th May"; Axis "from 30th April to the evening of 3rd May") | B |
| contagion between battles | — | LZ17 pp. 16-17 | "a standard deviation increase in recently-surrendered troops from the same army increases the logged number of troops surrendering in the current battle by .27 SD (95% confidence interval: .21, .32)" | B |
| leaders' surrender spreads | — | LZ17 p. 18 | "A standard deviation increase in surrender by commanders within the same army yields an increase in the logged number of surrendering troops of between .13 (95% CI: 0.04, 0.2) and .25 SD (95% CI: 0.2, 0.3)." | B |
| gunners' orders | run to the infantry | MERC vol. II | "The Duke's orders, however, are positive ... that in the event of their persevering and charging home, you do not expose your men, but retire with them into the adjacent squares of infantry!"; Mercer kept firing because the Brunswick squares "appeared too unsteady"; he quotes a French officer: "Through the smoke I saw the English gunners abandon their pieces, all but six guns" | A |
| 1918: surrender ordered from below | — | WAT (snippets, page not seen) | Enduring the Great War: "not a 'covert strike' but rather an 'ordered surrender' led by junior officers brought about Germany's defeat in 1918"; Ring of Steel: "officers was crucial in making surrender attractive. A collective surrender organized by an officer was more likely to be recognized" | B (snippet) |
| Korea: conditions over persuasion | 63 % said leaflets influenced them; 3 % leaflets alone | ORO-K pp. 35-37 | "the particular conditions that soldiers operate under are the most important aspects in inducing their surrender"; "Only 3 percent mentioned that leaflets were the sole 'reason' why they surrendered." | C (as cited) |
| Marshall's numbers | not used | SPIL p. 68 | "His surviving field notebooks show no signs of statistical compilations that would have been necessary to deduce a ratio as precise as Marshall reported later in Men Against Fire. The 'systematic collection of data' that made Marshall's ratio of fire so authoritative appears to have been an invention." | B |

### 20.3 What is disputed

- **Tanks.** The brief recalls Rowland's claim that tanks raise surrender. His own 1989 paper says
  the surrender-to-killed ratio "was not sensitive to attack AFV density" (urban set). Its Tobruk
  case and the book's shock figures (D, as cited) put tanks behind *entry and suppression*: two
  tanks per MG and no defending AT fire, and a post is entered. Both hold if tanks raise the chance
  that a post is entered or neutralised, and with it the trigger, but not the share who give up once
  it is. Prefer that reading. It is a reconciliation of mine; Rowland does not state it.
- **Ammunition.** Clark (docs/42 §6) found ammunition "did not play a major role" in battalion
  breakpoints. At post level it is the trigger the sources name most: Tobruk S7 and "in others ...
  until their ammunition was exhausted"; Peluffo at Darwin Hill (docs/43 §5): "Habíamos consumido
  casi toda la munición". The two do not conflict: a battalion is resupplied, a cut-off post is not.
  Use ammunition as a trigger at post scale only.
- **How large the ratio is.** Rowland's measured urban set gives 2:1. The book, as cited, gives 3:1
  ("surrender ... as are killed or withdraw", D). Tobruk's missing-to-killed is 6.5:1 because the
  posts were surrounded and had no way back, and missing includes the wounded taken. Brécourt's
  12:15-20 is below 1 because most of the crew could run. The spread follows the "can they
  withdraw" term, as Rowland says. Use 2 as the default where a route back exists for some, and 3
  to 6 where none does.
- **Leader present or lost.** In SJ48 the leader usually *authorises* a group surrender. Losing
  leaders makes for passive, individual surrender: men "waiting to be overrun" (p. 283; fn. 21,
  fetch: men who saw no officers for weeks were "more likely to desert or to allow themselves to be
  captured"). LZ17 finds a commander's surrender spreads to his troops. Watson finds 1918's mass
  surrenders led by junior officers. **The sources do not give the probability that a leaderless
  post surrenders as a group** (D).
- **Army and era.** SR99: the loss at surrender is a property of the army. It is linear in that
  army's defensive effectiveness. The values are not public. The German "hard core" of 10-15 %
  (SJ48) is for 1944-45 and would be larger in the elite and SS divisions (p. 286). Japanese
  garrisons (docs/43, Pacific cases) and Zulu-war defenders (Rorke's Drift: "no defender
  surrendered", docs/43) sit at the no-surrender end because the enemy took no prisoners. Ferguson
  (2004), not reached, is the source for that link between surrender and the expectation of being
  killed.
- **Marshall.** Not used for any number (SPIL).

### 20.4 The rule, stated generally, with data keys

**Rule.** A *position* is a set of men who can hear one voice: a trench bay, a section post, a gun
pit and its crew. Its leader is the senior man up and not down. Each tick he judges what he can see:

1. the enemy *in* the position or at grenade range of it, or firing into the weapon-pits from
   close range (an AFV with no weapon of ours to answer it);
2. no way back: the route to the rear is under fire or held, or enemy are behind him;
3. the position's weapons silenced: automatic weapons destroyed, or ammunition below a few rounds a man;
4. his neighbouring positions taken, given up or gone;
5. his own men down: a weak term, and only once 1 or 3 holds.

With 1 and any one of 2-4, he gives up, at a rate per minute set by the weights below and by the
army's surrender propensity. His word reaches the men within voice range. Each of them follows
unless he has a covered route back, in which case he runs. A *hard core* share, drawn once per man,
fights on regardless. If the leader is down and no one takes his place, there is no group
decision. Each man then decides alone, with a higher chance of passive surrender: he lies still
and is taken when the enemy reaches his hole. Once a post has surrendered, its men lay down
their weapons and do not fight again (the kernel's surrender state, docs/41 §8 (b)).

**Rear-arm crews** (gun crews, drivers, service and headquarters troops) do the same, with two
differences. First, their standing reaction to a close threat is to *leave the weapon and run to
the nearest formed infantry* (MERC, A), so for them term 2 decides between running and giving up.
Second, their propensity is higher and their hard core smaller (Darwin Hill's service platoon,
Brécourt's crews: C/D; no rate reached).

Keys (pack `[surrender]`; defaults are the middle, ends the sensitivity test):

| key | unit | default | range | grade | note |
|---|---|---|---|---|---|
| `group_surrender` | bool | true | — | A/B | SJ48: group surrender the usual form |
| `enemy_in_position_m` | m | 30 | 15-50 | D | grenade range; Fell: grenades into the pits |
| `afv_close_m` | m | 180 | 100-200 | B | AOH p. 209: 100-200 yd |
| `surrender_p_entered` | probability that an entered or neutralised post gives up rather than fights to the last | 0.85 | 0.7-0.95 | B/D | AOH: ~11 of 13 posts; ROW89 2:1 |
| `surrendered_per_killed_trapped` | ratio (check, not input) | 2 | 1.5-6.5 | B | ROW89; AOH |
| `decision_rate_per_min` | 1/min once triggered | 0.1 | 0.05-0.3 | D | Darwin Hill: white flags in ~20 min (5-30) after the restart (docs/43 §5) |
| `w_no_way_back` | weight | 1.0 | 0.5-1.0 | B | ROW89 "unless they could withdraw"; SJ48 p. 289 |
| `w_weapons_silenced` | weight | 0.8 | 0.5-1.0 | B | AOH S7, "ammunition was exhausted"; Peluffo |
| `w_neighbours_gone` | weight | 0.5 | 0.2-0.8 | B/D | AOH (posts in turn); LZ17 contagion (operational scale) |
| `w_own_losses` | weight | 0.2 | 0-0.4 | B | weak: docs/42 §6; S6 at 65 % |
| `ammo_low_rounds_per_man` | rounds | 5 | 0-20 | D | |
| `hard_core_share` | share of men | 0.12 | 0.10-0.15 | A/B | SJ48 p. 286 (German army 1944-45); higher in NCOs and officers |
| `leaderless_passive_mult` | multiplier on each man's chance of passive surrender | 1.5 | 1-2 | D | SJ48 p. 283, fn. 21 (fetch) |
| `rear_arm_run_first` | bool | true | — | A | MERC |
| `rear_arm_surrender_mult` | multiplier on the propensity | 1.5 | 1-2.5 | D | Darwin Hill, Brécourt (C/D) |
| `army_surrender_propensity` | multiplier, per army | 1.0 | 0 (no quarter expected) to 2 (scratch units, 1945) | B/D | SR99 (linear in defensive effectiveness, values not public); SJ48 p. 288 (scratch units, Volkssturm); docs/43 (no prisoners taken) |

Era and army differences with a source: `hard_core_share` (SJ48, the German army 1944-45; more in
elite units). `army_surrender_propensity`: scratch units and Volkssturm high (SJ48 p. 288); an
enemy who takes no prisoners sets it near 0 (Rorke's Drift, docs/43 §2). Rear-arm running
(Napoleonic squares: MERC). Already covered elsewhere: when an attack stops (docs/42 §6); the
commander's retreat and rout contagion of formed bodies (docs/41 §1-2); the decision belongs with
`Commander::judge` made at post level (docs/41 §8 (b)).

### 20.5 What would test it

- **Drill A (the Tobruk post).** A post of 11-26 men with 2 LMGs and rifles, no AT weapon and no
  overhead cover. Two tanks halt at 150 m and fire into the pits, and 4-6 infantry close to grenade
  range. Read: the share of runs in which the post surrenders (0.7-0.95), the minutes from the tanks'
  halt to the surrender (AOH: from ~07:30 to 09:00-13:00 across posts, D for each post), and the
  post's losses when it gives up (S6: 65 %; most posts much less).
- **Drill B (way back or not).** The same post entered by infantry alone. In variant 1 a covered
  trench runs to the rear; in variant 2 there is none. Read the ratio of surrendered (incl. wounded)
  to killed: about 1 or below with a way back, 2-3 without (ROW89); and the share that withdraws.
- **Drill C (a gun crew).** A crew of 5-8 at a gun with a formed infantry body 100 m away, charged
  by a body that reaches it. Read: the crew leaves the gun for the infantry (MERC), or surrenders
  when the infantry is not there.
- **Battles, held out:** Brécourt (`prisoners_taken` 3-12 already banded, docs/39 §5); Goose Green,
  Darwin Hill (`prisoners_taken` 30-74 and `restart_to_surrender_s` 300-1800, docs/43 §5); the
  Tobruk Salient, 1 May 1941, as a new encounter (posts taken in order; missing : killed ~6.5 for
  the defenders; ~11 of 13 posts entered surrendered; AOH pp. 195-235 has the post-by-post record and
  the maps). Read in each: prisoners as a share of defender losses, and whether the prisoners come in
  groups (one decision per post) or one by one.

### Not reached

- Rowland, *The Stress of Battle* (TSO 2006): not on archive.org (title and full-text search); seen
  only through a blog's chapter notes (D). The RUSI 1986 article and Rowland's JORS urban paper were
  not reached (paywalled). The values behind "probabilities of withdrawal and surrender" (ROW89 p.
  592) are not printed.
- *Analysing Conflict and its Resolution* (IMA, 1997; archive.org `analysingconflic0000unse`): its
  Fig. 8 is "historical analysis by David Rowland of battles where ... the defender retreat or
  surrender" (full-text snippet only); search-inside refused (403). Not reached.
- Ferguson, "Prisoner Taking and Prisoner Killing in the Age of Total War", *War in History* 11(2),
  2004, pp. 148-192: web search and archive.org full-text search found only citations. The book
  *The Barbarization of Warfare* (archive.org `barbarizationofw0000unse`), where a version appears,
  is lending-only. Not reached.
- Kahn and Segal, ORO-T-40 (1953), and ORO-T-2, *A Preliminary Study of North Korean and Chinese
  Surrenders*: listed in DTIC AD0608380 and AD0046374 bibliographies. Not on archive.org, and no
  DTIC full text found. Not reached.
- Dupuy, *Numbers, Predictions and War* and *Attrition* (1990), on prisoners; HERO studies of
  prisoners: not on archive.org by title. The CAA bibliography (DTIC ADA268787) lists only Goodman,
  "Mass Surrenders" (CORDA 1989, "no specific findings") and Kuhn (LMI 1990-91: "a radical increase in
  missing and captured casualties" in collapsed-front cases, numbers not given in the abstract).
  Not reached.
- Kellett, *Combat Motivation* (1982): no scan on archive.org. Not reached.
- Marshall, *Men Against Fire*: lending-only scans, so its text was not read. It is not used for numbers anyway (SPIL).
- Watson, *Enduring the Great War*: lending-only (401 on the text). Only full-text snippets, page not seen.
- SHAEF PWD interrogation surveys themselves: not looked for separately; SJ48 is their summary.
- Darwin Hill's "cooks and storemen": only WP-es as cited in docs/43 §5 (D); Adkin and Fitz-Gibbon
  not reached. Brécourt's crews: Winters' and Ambrose's text not reached (docs/39, docs/38 §3.4).
- Pegasus Bridge, Dieppe, Longstop, Napoleonic squares broken (Garcia Hernandez): not tried for lack of time.

## 21. Command passing on in action

**For the mechanism** (docs/27 §7, 22:32 entry; docs/44 §5; docs/16 §2.1). Today a successor holds
the plan only if the force is `briefed`; otherwise he "awaits orders" for the rest of the run, and
at Goose Green the company's plan dies with its commander. Every manual read names the successor
by billet: the section second or Truppführer, the platoon sergeant, the company and battalion
second-in-command. In close order the covering sergeant and the file closers fill the gaps. The
manuals also tell the commander to brief that man beforehand. Every case read in which the
successor knew of the fall shows him taking command and acting. He did not wait for orders.
**The successor's pause is the time to learn of the fall plus the time to reach a place he can
command from: about nothing for a man who sees it happen, minutes by radio, about an hour for a
battalion second-in-command 1.5 km back, and hours to a day for units told only by runner or at
nightfall. Once in command, he keeps the mission and re-plans the method, or he holds if he is
isolated.** No study was found that measures the pause statistically. The times below come from
cases, and the minute values for "seen" are D.

### 21.1 The engineer's table

| quantity | value (range) | unit | conditions | grade | key |
|---|---|---|---|---|---|
| who takes over | the designated second by billet: section second / Truppführer; platoon sergeant; company 2IC; battalion 2IC; in close order the covering sergeant, then file closers (officers replaced by sergeants, sergeants by corporals) | — | US 1942-44, UK 1940-80, German 1934-, ACW 1862, British 1795 | A | FM42, FM44, MTP37, UK80, AHM34, CAS, REI |
| successor told the plan beforehand | yes: the company order is given to the platoon leaders **and the second-in-command**; platoon sergeants attend "when conditions permit"; an extra leader goes to the orders group in case the commander is an early casualty | — | US 1942-44; 2 Para 1982 also named a "third-in-command" | A (doctrine), B (practice) | FM42 15b, FM44 22a, BRA pp. 42-43 |
| pause, successor sees the fall (same section or platoon) | 0 (immediate) to ~1 | min | platoon or patrol in contact | C (cases say "immediately", "at once"); the minute value is D | IIB pp. 87-88, 222; DSTO App. C; McA |
| time to learn, by radio | 0 (the radio operator's "Sunray is down" goes to the 2IC and all company commanders) | min | battalion with net radio, 1982 | B | BRA p. 53 |
| first orders by a 2IC who is away from the fight | minutes (D): at once he names an interim commander on the spot and sends ammunition forward | min | battalion, 1982 | B | BRA p. 54 |
| successor's physical takeover, battalion, from 1.5 km back | ~60 (range 45-90) | min | 2IC on foot with his signaller under fire | B/D ("an hour or so", as cited) | BRA p. 54; FH as cited in docs/43 §5.5 |
| a strange commander takes over a scattered battalion and launches its attack | 75 (07:05 to 08:20) | min | WWI, telephone order, battalion scattered under shellfire | A (participant's monograph, as edited) | IIB pp. 11-13 |
| time to learn, with no radio (runner, word of mouth) | hours, up to the next day | h | WWI battalion; ACW brigade (the regiment learned "at dusk") | A/B | IIB pp. 268-270; CHA |
| successor goes on with the mission | yes, in every case read; he re-plans the method if the plan has failed (Keeble: "Jones's detailed plan of attack was no longer feasible") | — | all echelons | B | BRA p. 54; IIB pp. 163, 173 |
| successor halts and holds | when isolated (no friends in sight, no orders) or when he cannot move his wounded; he withdraws on his own judgement when the position cannot be held | — | company, platoon | A/B | IIB p. 270; DSTO App. C |
| a successor who keeps his own sub-unit as well loses control | yes: loss of direction and "some delay" | — | WWI battalion | A (case), C (lesson) | IIB pp. 163-164 |
| officers' loss rate relative to men's | WWII battalions: 0.70 (to breakpoint) to 0.92 (whole engagement) of the enlisted % | ratio | ETO 1944-45, 2-22 day engagements | B | CLA pp. 25-26 |
| same | ACW Union killed: 1 officer per 16 men killed against 1 per 21-28 present, i.e. ~1.3-1.75x; Gettysburg 27 % vs 21 % k+w (1.29x); Shiloh 21.3 vs 17.9 % (1.19x); in close thickets (Wilderness) equal | ratio | ACW | B | FOX ch. IV |
| same | German army 1870-71, killed and mortally wounded: men 3.1 %, line officers 8.0 % (OCR "S.O"), about 2.6x | ratio | Franco-Prussian war | B (OCR doubtful) | FOX ch. IV |
| officers' share of all battle casualties | ground arms 46,613 of 820,877 = 5.7 %; of deaths 12,810 of 182,701 = 7.0 % | % | US Army WWII, all theatres, non-air branches | A | ABC |
| effect of officer loss on the unit's breakpoint | "No evidence ... demoralizing effect out of proportion to their numerical incidence" | — | WWII battalions | B | CLA p. 25 |
| effect of the battalion commander's survival on the result | none measurable in 40 NTC deliberate attacks | — | 1986-87, laser-engagement exercises | B | PRA |

### 21.2 Sources and quotations

Keys:
- **FM42** = War Department, FM 7-10 *Infantry Field Manual, Rifle Company, Rifle Regiment*, 2 Jun 1942. https://archive.org/details/fm-7-10-infantry-company-1942 (djvu text). A.
- **FM44** = War Department, FM 7-10 *Rifle Company, Infantry Regiment*, 1944. https://archive.org/details/fm-7-10-infantry-rifle-company-infantry-regiment-1944 (djvu text). A.
- **MTP37** = War Office, *Military Training Pamphlet No. 37: The Training of an Infantry Battalion*, 1940. https://archive.org/details/1940-uk-mtp-37 (djvu text). A.
- **UK80** = *Infantry Training Vol. IX, Pamphlet No. 45 Part 2: The Infantry Platoon (Basic Tactics)*, 1980. https://archive.org/details/the-infantry-platoon-basic-tactics-1980-uk (djvu text). A for 1982.
- **AHM34** = *Allgemeine Heeresmitteilungen*, 1. Jg., Blatt 4, Berlin 18 Oct 1934 (amending the march orders under H.Dv. 130). https://archive.org/download/heft-07/AHM%201934/Heft%2004_djvu.txt. A.
- **HDV487** = H.Dv. 487 *Führung und Gefecht der verbundenen Waffen* (FuG), 1 Sep 1921, Ziff. 5, p. 7. https://archive.org/details/hdv-487-fu-g-1-sep-1921 (djvu text). A.
- **CAS** = S. Casey, *Infantry Tactics*, vol. I, New York 1862, Title First, paras 19-32, pp. 12-14. https://archive.org/details/infantrytactics01casegoog (djvu text). A.
- **REI** = T. Reide, *A Treatise on the Duty of Infantry Officers, and the Present System of British Military Discipline*, London 1795, pp. ~108-110 (the section on the battalion in close order, after Dundas's 1792 Rules and Regulations). https://archive.org/details/bim_eighteenth-century_a-treatise-on-the-duty-o_reide-thomas_1795 (djvu text). A (a manual of the time).
- **IIB** = *Infantry in Battle*, Infantry Journal, Washington (the archive.org item is titled "1934 Edition"). Cases from officers' personal-experience monographs, with the Infantry School's discussion. https://archive.org/details/binder-1x-2 (djvu text). A for the participants' narratives as edited; C for the lessons drawn.
- **BRA** = T. G. Bradbeer, "2 Para and the Battle of Darwin-Goose Green, May 1982", in P. E. Berg (ed.), *The Last 100 Yards*, Army University Press 2019, pp. 35-60. The PDF was read via https://web.archive.org/web/2024id_/https://www.armyupress.army.mil/Portals/7/combat-studies-institute/csi-books/the-last-100-yards-lsco-volume-9.pdf. B. (It is already key [BRA] in docs/43 §5.)
- **FH** = Farrar-Hockley, Paradata 2025, as quoted in docs/43 §5.5 (not re-read by me). D.
- **DSTO** = Defence Science and Technology Organisation (Australia), DSTO-TR-3087, *Biotechnology on the Battlefield: An Application of Agent-based Modelling for Emerging Technology Assessment*, 2015, App. C "Chronology of Long Tan", pp. 50-52. https://archive.org/download/DTIC_ADA620202/DTIC_ADA620202_djvu.txt. B/C (a defence-science reconstruction from published accounts; its sources were not checked).
- **McA** = L. McAulay, *The Battle of Long Tan*, 1986. archive.org `battleoflongtan0000mcau`, full-text-search snippets only, page not seen. C.
- **CHA** = Col. J. L. Chamberlain, report, 20th Maine, 6 Jul 1863 (OR I/27/1), as reprinted in O. W. Norton, *The Attack and Defense of Little Round Top*, 1913, p. 215. https://archive.org/details/cu31924030924934. A, as reprinted. The same book (p. 193) reprints a superior's report on the brigade succession; its author line was not confirmed in the OCR.
- **CLA** = D. K. Clark, *Casualties as a Measure of the Loss of Combat Effectiveness of an Infantry Battalion*, ORO-T-289, 1954, "Significance of officer losses", pp. 25-26; front-matter conclusion 3. https://archive.org/download/DTIC_AD0059384/DTIC_AD0059384_djvu.txt. B. (The same source is used in docs/42 §18 item 3.)
- **FOX** = W. F. Fox, *Regimental Losses in the American Civil War*, 1889, ch. IV "Loss in officers" (the index gives p. 38). https://archive.org/download/regimentallosses00infoxw/regimentallosses00infoxw_djvu.txt; cross-checked in `regimentallosses00foxwuoft`. B.
- **ABC** = Department of the Army, *Army Battle Casualties and Nonbattle Deaths in World War II, Final Report, 7 Dec 1941 - 31 Dec 1946* (1953), summary table "Battle casualties by grade in which serving and duty branch". https://archive.org/download/DTIC_ADA438106/DTIC_ADA438106_djvu.txt. A. (The OCR of the table was read row by row; the column alignment was inferred.)
- **PRA** = T. I. Pratt, *Analysis of the Effects of the Commander's Battle Positioning on Unit Combat Performance*, AFIT/GOR/ENS/91M-11, 1991 (DTIC ADA238872), abstract and ch. V. https://archive.org/download/DTIC_ADA238872/DTIC_ADA238872_djvu.txt. B.

| quantity | value | source | quotation (verbatim; OCR errors fixed only where marked) | grade |
|---|---|---|---|---|
| company 2IC's duty | replaces the commander; runs the command post until then | FM42 par. 8b(2) | "The second-in-command (first lieutenant) keeps abreast of the tactical situation as it affects the company, re[p]laces the company commander should the latter become a casualty, and performs any other duty assigned him by the company commander. During combat, he is in charge of the command post until he assumes command of the company or of a platoon." ([p] = OCR "P") | A |
| insurance against an early casualty | an extra leader goes to the orders group | FM42 par. 15b(1) | "the company commander should take with him an additional leader to insure that the order is received by the company even though the company commander becomes an early casualty. This additional leader may be the second-in-command, a platoon leader, or a senior noncommissioned officer." | A |
| replacement during the fight | at once | FM42 par. 24 | "Whenever a leader or key man becomes a casualty during fighting, he is promptly replaced." | A |
| platoon sergeant | second-in-command | FM42 par. 101b; FM44 par. 109b (same words) | "The platoon sergeant is second-in-command. ... He replaces the platoon leader when the latter is not with the platoon or becomes a casualty." | A |
| assistant squad leader | takes the squad in the leader's absence; posted at the rear | FM42 par. 134b and the squad-in-attack paragraph | "The assistant squad leader performs duties assigned by the squad leader and takes command of the squad in his absence." / "The assistant squad leader is usually posted in rear of the squad to prevent straggling" | A |
| who hears the company order | platoon leaders and the 2IC; NCOs when possible | FM44 par. 22a | "The company commander issues orders for the attack to his platoon leaders and the second-in-command. In addition, when conditions permit, the first sergeant, the communication sergeant, the supply sergeant, platoon sergeants, and the section leaders of the weapons platoon may be assembled to hear the issuance of the order." | A |
| 2IC told the tentative plan early | yes | FM44 (march outpost / preliminary orders) | "the company commander makes a map reconnaissance, informs his second-in-command as to his tentative plan" | A |
| British battalion 2IC | commands if the CO falls | MTP37 p. 7 | "In war, he will command the battalion if the commanding officer becomes a casualty, and it is essential therefore that he should be capable of command and conversant with the training efficiency of each part of the battalion." | A |
| British C.S.M.'s stand-in | the C.Q.M.S. | MTP37 (company training) | "the C.Q.M.S.. must be trained to take the place of the C.S.M. should the latter become a casualty." | A |
| British platoon sergeant, 1980 | dismounts so as to be able to take over | UK80 par. 01233 | "The platoon sergeant should dismount with the platoon. He is then in a position to take over if the platoon commander becomes a casualty, and he can generally assist during the assault." | A |
| German section second | the Truppführer | AHM34, item D | "Bei der Gruppe wird der »Stellvertretende Gruppenführer« in »Truppführer« umbenannt. Der Truppführer ist grundsätzlich Stellvertreter des Gruppenführers." | A |
| German rule on acting | omission is worse than a wrong choice | HDV487 Ziff. 5 | "Die vornehmste Führereigenschaft bleibt die Verantwortungsfreudigkeit. Alle Führer müssen sich stets bewußt bleiben und ihren Untergebenen einprägen, daß Unterlassen und Versäumnis eine schwerere Belastung bilden als ein Fehlgreifen in der Wahl der Mittel." | A |
| the same in Truppenführung (1933) | Ziff. 9 (as cited) | van Creveld, *Kampfkraft* (1989), archive.org full-text snippet `kampfkraftmilita0000vanc`, page not seen | "... Soldat, muß sich stets bewußt sein, das[s] Unterlassen und Versäumnis ihn schwerer belasten als Fehlgreifen ..." | B (as cited, not verified) |
| ACW succession in the company | officers by sergeants, sergeants by corporals | CAS paras 21-22, 32 | "The first sergeant in the rear rank, touching with the left elbow, and covering the captain." / "The remaining officers and sergeants will be posted as file closers, and two paces behind the rear rank." / "Absent officers and sergeants will be replaced—officers by sergeants, and sergeants by corporals." | A |
| British close order, 1795 | the supernumerary rank closes the gaps | REI pp. ~109-110 | "This rank is of the greatest consequence ; the officers and serjeants must be very careful in keeping the rear rank well closed up, during an attack, or in firing, [f]or the least break in it might be of great detriment to those in front. For [s]o useful a purpose there cannot be too many officers employed." / "A serjeant from the supernumerary rank moves up, to supply the place of the one who was between the colours." | A |
| Goose Green, how the 2IC learned | by radio, ~09:00 | BRA p. 53 | "Sgt. Guy Blackburn, Lieutenant Colonel Jones's radio operator, notified the battalion second-in-command, Major Keeble, as well as 2 Para's six company commanders that Jones had become a casualty when he sent the message: 'Sunray is down.' It was approximately 0900, 28 May 1982." | B |
| Goose Green, 2IC's knowledge beforehand | he followed the net for hours | BRA p. 54 | "Maj. Chris Keeble, located with the battalion headquarters 1,500 meters to the rear of A Company, had been monitoring the battalion command net for several hours." | B |
| Goose Green, continue or halt | continue the mission; new plan | BRA p. 54 | "Keeble recognized that Jones's detailed plan of attack was no longer feasible." / "His first decision as 2 Para's new commander was to direct Major Crosland, B Company commander, to assume command of the battalion until Keeble could move forward and join him. He also directed that additional ammunition be sent forward to the two companies in contact" / "Upon linking up with Major Crosland, Keeble took command of 2 Para. ... Keeble quickly developed his plan to continue the attack." | B |
| Goose Green, mission orders | the company commanders choose the means | BRA p. 55 | "Having received the equivalent of 'mission orders' from Major Keeble, Neame moved his company to the right of B Company" | B |
| Goose Green, a named third | designated before the battle | BRA pp. 42-43 | "Lieutenant Colonel Jones designated Ryan to be the battalion's 'third-in-command' if anything happened to either the battalion commander or his second-in-command." | B |
| Goose Green, time to arrive | ~1 h | FH as quoted in docs/43 §5.5 | "An hour or so after 'H's' death, Major Keeble (Bn 2IC), who had now taken command of the Battalion" (truncated there) | D (as cited, not re-read) |
| Long Tan, platoon commander killed | ~16:25 | DSTO p. 51 | "1625 hrs ~ PI COMD 11 PL killed (GSW to throat)." | B/C |
| Long Tan, the order the platoon could not carry out | withdraw ordered at 16:16 | DSTO p. 51 | "COY COMD orders 11 PI to withdraw." | B/C |
| Long Tan, the sergeant's decisions | holds (wounded cannot be carried); withdraws at 17:50 | DSTO p. 52 | "The PL SGT assessed they could not withdraw because they had too many wounded to carry." / "1750 hrs PL SGT 11 PI assesses they cannot hold-out much longer and decides to withdraw." | B/C |
| Long Tan, takeover at once | at once | McA (snippet) | "Sharp was hit in the throat and killed at once, still holding the captured AK47. Bob Buick took" (snippet ends) | C |
| Long Tan, a neighbour long uninformed | — | McA (snippet) | "Kendall asked Buick, 'Where's Mr Sharp?' Buick replied, 'Oh, he's been dead for a" (snippet ends) | C |
| Pegasus Bridge, the next man sought | the platoon sergeant | J. Barber, *The Pegasus and Orne Bridges* (2009), snippet, page not seen, `pegasusornebridg0000barb` | "Lieutenant Brotheridge severely wounded, Wally Parr had begun to look for Sergeant Ollis, next in line" | C |
| a private takes over at once | at once, and attacks | IIB pp. 87-88 | "The platoon leader of the right platoon was killed and all the noncommissioned officers of the platoon were killed or wounded. Private Walter Detrow saw the situation. He immediately assumed command on the right of the company and led that part of the line forward in the face of heavy machine-gun fire." | A |
| German patrol, leader killed | the second (an ensign) takes charge, breaks contact, then resumes the task | IIB pp. 222-223 | "suffered two casualties, the leader being killed. The ensign then took charge and, not wishing to become involved in a fight, he withdrew the patrol to the rear." / "The patrol crawled forward again after a slight detour" | A |
| battalion, the CO falls in the advance | the senior company commander takes command but keeps his company too | IIB pp. 163-164 | "This advance was hardly started when the battalion commander became a casualty." / "The company commander of Company B (left assault company) assumed command of the battalion." / "At the same time he continued actively in command of Company B— his own company." / "The battalion commander, after some delay, took steps to rectify the error in direction" / Discussion: "the loss of control can be attributed primarily to faulty organization of command." | A (case), C (lesson) |
| battalion, the CO absent | the senior captain takes command and attacks | IIB p. 173 | "The B Company commander, being senior, took command and organized an attack to the north." | A |
| learning by runner | at dark; or the next day | IIB pp. 268, 270 | "We were now advised that the new battalion commander had been killed and that the company commander of Company M would take command of the battalion." / "The following day I learned that the battalion commander had been killed and that his adjutant died of wounds that night." | A |
| isolated company | halts and holds | IIB p. 270 | "The attack of Company M progressed 500 yards in about two hours. At the end of this time the company commander, seeing no other troops near, stopped the attack and held his position." | A |
| new commander, scattered battalion | 75 min to launch | IIB pp. 11-13 | "'7:05 a.m.'" / "The commander of the 2d Battalion took charge. At 8:20 a.m. he managed to launch the attack that should have started at 4:35 a.m." | A |
| ACW brigade succession | at once, by seniority | Norton p. 193 (a superior's report, author not confirmed) | "Upon the removal of Colonel Vincent from the field, the command of the brigade devolved upon Colonel Rice, of the Forty-fourth New York Volunteers." | A (as reprinted) |
| ACW, a regiment learns of it | at dusk, after its whole fight | CHA, Norton p. 215 | "At dusk Colonel Rice informed me of the fall of Colonel Vincent, which had devolved the command of the brigade on him" | A |
| officers' loss vs men's, WWII | 0.70:1 to 0.92:1 | CLA p. 25 | "average loss percentages in officers were consistently slightly below those in enlisted men. For example, in average cumulative losses, in percent, from start of engagement to breakpoint, the ratio was 0.70:1, In average cumulative losses, in percent, from start to termination of engagement, the difference was less marked— 0.92:1." | B |
| officer losses and breaking | no excess effect | CLA p. 25 | "No evidence was found to indicate that casualties among officers had a demoralizing effect out of proportion to their numerical incidence." / "disproportionately high losses in officers on a single day is not a factor of sufficient magnitude to contribute materially to a breakpoint." | B |
| field promotions | the posts that matter are refilled first | CLA p. 26 | "to change the assignment of remaining officers and NCO's within the battalion so that the most vital [p]osts were immediately filled." (OCR "vita .Assts") | B |
| ACW officers killed | 6,365 officers to 103,705 men = 1:16 against 1:21-28 present | FOX ch. IV | "there were 6,365 officers, and 103,705 enlisted men ; or, one officer to 16 men. In the common regimental organization there was one officer to 28 men" / "the morning reports showed one officer to every 21 men 'present for duty, equipped.'" (The sentence opens "Of the total number killed and wounded", but the totals are the killed and mortally wounded.) | B |
| ACW battles | Gettysburg 27 vs 21 %; Shiloh 21.3 vs 17.9 % | FOX ch. IV | "At Gettysburg, the officers lost 27 per cent, in killed and wounded, while the enlisted men lost 21 per cent." / "At Shiloh, the loss in officers killed and wounded was 21.3 per cent., and in men 17.9 per cent." (OCR "17.!»", read as 17.9) | B |
| why officers fall more | exposure, being picked out | FOX ch. IV | "because the duties of their position while under fire involved a greater personal exposure. Sharpshooters were always on the alert to pick them off" / at the Wilderness, in thickets, "their casualty lists show a like percentage of loss." | B |
| 1870-71 | men 3.1 %, line officers 8.0 % (OCR) | FOX ch. IV | "Enlisted men, 3.1 ; Line officers, S.O ; Staff officers, 0.6." (as OCR'd; "S.O" read as 8.0) | B (OCR doubt) |
| US Army WWII, officers among battle casualties | 95,998 of 936,259 in all; 46,613 of 820,877 outside the Air Corps; deaths 12,810 of 182,701 | ABC summary | table rows "Total" 936,259 / 115,382 / 820,877 and "Officers" 95,998 / 49,385 / 46,613; deaths 234,874 / 52,173 / 182,701 and 35,984 / 23,174 / 12,810 (OCR "12,S10") | A |
| commander's survival, NTC | no effect | PRA abstract | "Results of this analysis indicated that neither the Commander's location, nor his survival, had a measurable effect on unit combat performance." | B |

### 21.3 What is disputed

- **Pause length.** No source measures it. The cases bracket it: "immediately" or "at once" for a man
  who sees the fall (Detrow, Long Tan, the German patrol); minutes for a battalion 2IC with radio
  to give his first orders (BRA: he names an interim commander, sends ammunition, has the guns
  registered); ~1 h for him to take physical command from 1.5 km back (FH, as cited); 75 min
  (IIB, 104th Inf) for a strange commander to launch a scattered battalion; hours to a day when
  word goes by runner (IIB 47th Inf; Chamberlain). Prefer: pause = time to perceive + time to
  reach a command position + time to issue orders by the existing order mechanism. Do not use a
  fixed pause per echelon.
- **Did Keeble continue the plan?** BRA says he judged Jones's plan "no longer feasible" and made
  a new one to "continue the attack". So the *mission* went on and the *plan* changed. The
  restart on Darwin Hill (LAWs, minutes after Jones fell, docs/43 §5.5) was the company's own
  local action before Keeble arrived. Both readings support the rule: sub-units go on with the
  task they hold; the successor re-plans.
- **Long Tan timing.** DSTO gives Sharp's death as "~1625", 30 minutes after contact at 1608
  (it is "about 30 minutes into the battle" in an RSL page that was not used). It also gives the
  company's withdraw order at 1616, before Sharp's death. Accounts disagree on whether 11
  Platoon could have obeyed it. McAulay was seen only as snippets.
- **Officer loss rates.** The sources disagree by era. ACW and 1870 officers fell at 1.2-2.6x
  the men's rate (exposure; close order; leading from in front). WWII ETO battalions lost officers
  at 0.7-0.9x the men's rate in percentage terms (Clark), although Clark's interviewees expected
  more. This is an era-and-posture key, not one number. Fox's own Wilderness remark (equal rates
  when everybody is hidden) points the same way: officers are hit more when they are more exposed
  and more visible. In the model, exposure should produce this, not a multiplier. The
  multiplier is only a check.
- **Does leader loss break units?** Clark found no excess effect on battalion breakpoints, and
  Pratt found no effect of the battalion commander's survival at the NTC. Docs/42 §6 lists "loss of
  leaders" among the attack-stopping triggers (HERO panels). These differ by echelon and time
  scale. A leader's fall matters to the men who see it, for minutes (docs/04 §3.3, "succession
  cue"). It does not show in multi-day battalion statistics.

### 21.4 The rule, stated generally, with data keys

Each leader has a successor known to all, by billet. In loose order: section second, platoon
sergeant, company second-in-command, battalion second-in-command, then the senior present. In
close order: the covering sergeant or file closer next to the gap, and for the unit the next
officer by seniority. The successor takes command when *he* believes his leader is down. He
believes it when he sees him fall, hears it called by voice or radio, or is told by a runner. He
also takes command when he cannot reach his leader for a time.

On taking command he always does three things, as fast as the existing order mechanism allows:
he goes on with the task his unit already holds; he reports upward; he moves to where he can
command. If he was briefed (the default for a 2IC in every army read from 1918 on, and for
platoon sergeants when time allowed), he holds the plan and re-plans its method if it has
failed. If he was not briefed, he holds the mission as far as he knows it: at least "take or hold
what is in front of us".

He halts and holds instead when all three hold: no friendly unit is in sight, he has no order,
and the task cannot be pressed with what he has. He withdraws on his own judgement when the
position cannot be held. A successor never "awaits orders" for longer than the time for word to
reach a higher leader and come back. After that he decides himself (H.Dv. 487 Ziff. 5: omission
weighs more than a wrong choice). Once a successor commands a higher unit, he hands his own
sub-unit to its second. If he keeps both, control and direction are lost (IIB pp. 163-164).

Keys (snake_case, unit, default, range, grade):
- `succession_by_billet` — ordered list per unit type; default by the army's TO&E (A: FM42/44,
  MTP37, UK80, AHM34, CAS, REI).
- `successor_briefed` — bool per billet. Default true for company and battalion 2IC from 1918 on.
  Platoon sergeant: true if `orders_time_s` > ~600, else false. ACW/Napoleonic: false beyond the
  drill (FM44 par. 22a; BRA). A for doctrine, D for the threshold.
- `takeover_delay_seen_s` — 5 s, range 0-60 (D; the cases say "immediately").
- `takeover_delay_told_s` — time to perceive by voice, radio or runner, from the existing senses
  and messenger mechanism. No constant: on a radio net it is zero.
- `interim_delegate` — bool, true when the successor is more than ~200 m away (D on distance):
  he names the senior on the spot to command until he arrives (BRA p. 54).
- `successor_moves_to_command` — he goes to the unit's main effort or to the interim commander.
  The time is the move time (Goose Green: ~1 h for 1.5 km under fire; B/D).
- `mission_persists_on_succession` — true (all cases; B).
- `halt_if_isolated_s` — the time with no friend seen and no order before an advancing successor
  halts and holds: ~7,200 s in the one case (IIB p. 270; A for the case, D as a general value).
- `officer_exposure_check` — a result to read, not to set. Ratio of officers' loss % to men's:
  ACW 1.2-1.75 (B), Prussia 1870 ~2.6 (B, OCR doubt), WWII ETO 0.7-0.9 (B).
- `hold_own_subunit_after_promotion` — false (hand it to its second; C lesson).

Already covered elsewhere (not repeated here): docs/04 §3.3 and its line 154 ("a squad that sees
its leader fall stops, until someone who believes himself next in line acts"); docs/16 §2.1 (the
`briefed` flag; a new acting platoon leader gets the order again); docs/42 §6 (loss of leaders as
one trigger for an attack halting; Clark and HERO).

### 21.5 What would test it

- **Drill A (seen fall).** A section advances by bounds. Its leader is removed at t0 in sight of
  the second. Read the time to the second's first order (expect 0-60 s; FM42 par. 134b) and
  whether the advance resumes (yes).
- **Drill B (told by radio, successor away).** A battalion's CO is removed. The 2IC is at the main
  HQ 1.5 km back with a radio. Read three times: to his first order (minutes), to the naming of
  an interim commander (minutes), and to his arrival at the front (~1 h, BRA/FH). Expect no
  sub-unit waiting idle for orders for the whole time.
- **Drill C (runner only).** The same with no radio. Read when each company learns of the fall:
  hours, or at the end of the action (IIB pp. 268-270; CHA).
- **Drill D (isolated successor).** A company whose commander has fallen goes on with its advance.
  Its flanks are empty, no orders come, and the enemy is in front. Expect it to halt and hold
  within about 2 h (IIB p. 270).
- **Goose Green 1982 (docs/43 §5, docs/44; held out on these numbers).** Read: after A Coy's OC (or
  the CO) is hit, does the 2IC take command and issue an order within minutes? Does the battalion
  2IC arrive in ~45-90 min? Does the attack resume (in history it did, through the company's
  own LAW action and Keeble's new plan)? A model run in which the successor "awaits orders" to the
  end fails this sheet.
- **Little Round Top 1863 (docs/25).** Read: the brigade passes to Rice at once, by seniority; the
  20th Maine fights on without knowing and is told at dusk.
- **Long Tan 1966 (not in the repo; a candidate for docs/43).** 11 Platoon's sergeant takes over at
  ~16:25. Read: he holds for ~85 min, then withdraws on his own decision at ~17:50.
- **Officer loss ratio.** Read it in any 1863 or 1944 battle and compare with 21.1. A WWII run
  well above 1, or an ACW run below 1, points to wrong exposure of leaders.

### Not reached

- *Infantry Section Leading* (1938): the archive.org scan `1938-uk-infantry-section-leading` has
  no OCR text (736-byte djvu), and its PDF is 89 MB, over the size limit. *Infantry Training*
  1937 and *Platoon Training*: not searched for lack of time. The British evidence here is MTP 37
  (1940) and the 1980 pamphlet.
- H.Dv. 130/2a (1941) itself: not found on archive.org. Only the 1934 AHM amendment naming the
  Truppführer as deputy was reached.
- H.Dv. 300 *Truppenführung* (1933): not on archive.org under its title. Ziff. 9 was seen only
  as a snippet in van Creveld's *Kampfkraft*. Condell and Zabecki's translation was not reached.
- French *Règlement concernant l'exercice et les manœuvres de l'infanterie* (1791) on the
  serre-files: one archive.org full-text search, no hit. Dundas (1792) was read only through
  Reide (1795). Hardee: not read (Casey 1862 follows him).
- FM 22-10 / FM 22-100 and FM 7-15: not searched (time).
- ORO and HumRRO studies of leader loss: HumRRO *Basic Problems in Small-Unit Leadership* (1965,
  DTIC AD0637727) was read and has nothing on succession. The ORO Korea studies, the HumRRO
  "Fighter" studies, Hamby, and *Leadership in Combat: An Historical Appraisal* (DTIC ADA203571,
  found, not read): not reached.
- Beebe & DeBakey, *Battle Casualties* (1952): an archive.org title/creator search found nothing.
- Marshall, *Men Against Fire*: lending copies only; not searched.
- Pratt (PRA): the number of the 40 NTC battles in which the TF commander was "killed" was not
  found in the OCR.
- Long Tan primary documents: the 6 RAR after-action report and the AWM/DVA pages (the Buick
  interview, anzacportal) returned HTTP 403. McNeill, *To Long Tan* (official history): not
  reached.
- Pegasus Bridge: only snippets (Barber; Ambrose; Howard's *Pegasus Diaries*). No clock time
  for Sgt Ollis taking over.
- Brécourt and Rorke's Drift: not searched. Neither has a leader killed in the slice that matters
  here.

## 22. Fire past and over one's own troops

**For the mechanism.** Today a shooter holds fire only when a friend stands within a fixed 6 m of
the straight line to the target (ledger V8, "FM 17-12 (1943) margin", not re-read here), and J1
(docs/49 §3) lets an arcing missile pass over a friend when the arc is higher than him. Nothing
says *how much* higher, *how far to the side*, or *when* supporting fire stops or moves as an
assault closes in. That is why at Goose Green a gunner fired into the trench his own section was
closing on, and why at Agincourt only the front rank of archers shot. The manuals of 1918-1996
agree on one rule: **overhead fire is allowed only from a fixed mount (a tripod; never from the
shoulder or a bipod unless safety is obvious), and only when the centre of the cone passes over
the friends' feet by a clearance of about 16-20 mils of their range (10 m at 550 m, 18 m at 900 m).
On level ground that cannot be done at small-unit ranges, so in practice support comes from a
flank: fire stops when a friend comes within 3 deg of the line of fire (tripod MG, in combat;
15 deg in peacetime training), and stops or shifts on a prearranged signal when the assault
reaches a safety limit (MG barrage 400 yd ahead; artillery's mean point of impact about 200 yd
ahead in 1917 doctrine, 50-100 yd in practice).** The older counterpart was the same rule
expressed in drill: rear ranks fired only when their muzzles reached past the heads of the men in
front (1791: the front rank kneels in three-rank fire; in two-rank fire the third rank does not fire).

### 22.1 The engineer's table

| quantity | value (range) | unit | conditions | grade | key |
|---|---|---|---|---|---|
| **Overhead fire: who may deliver it** | tripod (fixed mount) only; bipod-mounted LMG "unless the vertical interval of the troops below the line gun-target is such as to make safety obvious"; LMG only when the gunner can see the friends being fired over | rule | MG, 1943-1996 | A | FM23-55-45 §185a; FM23-45-43 §214c; MCWP-96 §8 |
| **Minimum clearance of the cone's centre above the friends' feet** (sum) | man 2 yd (1.8 m) + half the vertical 100 % cone at the friends' range + max(5 mils x range, 10 ft / 3 m) + allowance for a 15 % error in range | m | direct laying, US MG 1943-1996 | A | FM23-55-45 §185c; FM23-45-43 §214d; MCWP-96 §8 |
| Same, as a table (indirect fire; includes map errors) | 10 m (<= 550 m), 12 (640), 14 (730), 16 (820), 18 (915), 21 (1,005), 25 (1,100), 28 (1,190), 32 (1,280), 37 (1,370), 42 (1,465), 48 (1,555), 55 (1,645), 63 (1,735), 73 (1,830) | m above troops, by range from gun to troops | Vickers MG, 1918 | A | SS192-18 Sec. 12 |
| Same, as an angle (derived: table / range) | 18 mils at <= 550 m, 20 at 915 m, 27 at 1,370 m, 40 at 1,830 m | mils | 1918 table | A (arithmetic mine) | SS192-18 |
| Cross-check (US): minimum elevation for troop safety | troops at 700 yd: 25 mils; at 1,000 yd: 35 mils (M2 ball); M240G troops at 600 m: 23.2 mils (gun elevation, not the clearance itself) | mils | US MG | A | FM23-55-45 App. V para 4, §186a; MCWP-96 §6801a |
| German MG34 heavy-MG mount: the sheaf's clearance | "noch mindestens 4 m über die eigene Truppe" with 100 m depth fire | m | MG 34 on Lafette, c. 1940 | A as text, snippet only (page not seen) | MG34-NMP |
| British direct overhead fire: safety angle (angle between the line of sight to the target and to the friends' safety limit) | 30 min (target <= 1,000 yd); 60 min (1,000-1,500 yd); 100 min (> 1,500 yd) | arc minutes | Vickers, direct laying, 1918 | A | SS192-18 Sec. 7 |
| **Overhead fire forbidden: troops too close or too far from the gun** | US: troops < 400 or > 1,800 yd from the gun (366-1,646 m) unless safety obvious (1945); target < 350 or > 850 m (M60, 1984; M240G/M2, 1996) | m | US MG | A | FM23-55-45 §186g(2); FM23-67-84 p. 7-26; MCWP-96 §8 |
| Same, British | direct: troops not more than 2,000 yd (1,830 m) from the gun (1918); indirect: not when the range to the troops exceeds 3,800 yd (3,470 m) (1939) | m | Vickers | A | SS192-18 Sec. 7, 12; SAT7-39 Lesson 127 |
| **Overhead fire over level ground** | not possible at short target range: on level ground the US M1917A1 could fire over troops only when the target was >= 1,300 yd (troops safe 500-700 yd from the gun); M60: "not delivered over level or uniformly sloping terrain" | - | US MG | A | FM23-55-45 §186f; FM23-67-84 p. 7-25 |
| Gunner's rule (the safety limit found with the sight) | lay on target; raise the sight to 1,500 yd (1945) / 1,100 m and depress 10 mils (M60, 1984) / 1,500 m (M240G) / 1,600 m (M2); where the new line of aim meets the ground is the safety limit; fire ceases or shifts when the friends' feet reach it | rule | US MG | A | FM23-55-45 §186b; FM23-67-84 p. 7-26; MCWP-96 §6801b |
| Same, British 1918 ("tangent sight method") | lay on target, run the sight up 300 yd; the new line of sight is the limit | rule | Vickers 1918 | A | SS192-18 Sec. 7 III |
| Other conditions | tracer not used beyond 750 yd/m; not through woods/trees; no worn barrel (> 5,000 rounds) ; LMG barrels changed every 750 rounds; depression stops; friends warned | rule | US MG | A | FM23-55-45 §186g-i; FM23-45-43 §214b |
| **Flanking fire past friends: minimum lateral angle** | **3 deg** (53 mils) between the line of fire and the line gun-to-friends' flank, plus the wind allowance; the 3 deg limit runs to 300 yd (275 m) beyond the top bullet's fall | deg | tripod MG, British 1939 | A | SAT7-39 Lesson 126 |
| Same, peacetime live fire | **15 deg** between the limit of fire and the closest individual; low elevations; all rounds beyond the manoeuvre unit; traverse and depression stops | deg | all small arms, US training 1993 (AR 385-63 para 16-4 l) | A (training safety, not combat) | TC7-9-93 App. G-3 |
| What the 3 deg covers | aiming, tapping and wind errors; the tripod settling; half the width of the beaten zone | - | British 1939 | A | SAT7-39 Lesson 126 para 2 |
| Equivalent lateral distance of 3 deg (arithmetic) | 5 m at 100 m; 16 m at 300 m; 31 m at 600 m (the model's fixed 6 m equals 3 deg only at ~115 m) | m | - | A (arithmetic mine) | SAT7-39 |
| **MG barrage ahead of advancing troops** | at least **400 yd** (365 m) ahead "except where the ground is favourable"; flanking barrages "much closer" | m | MG barrage, British 1939 | A | SAT7-39 Lesson 125 |
| **Creeping artillery barrage, distance ahead of the infantry** | mean point of impact "200 yards or so in front of them" (180 m); lifts of 100 yd, every 3 min at average ranges | m; min | 18-pdr, 1917 doctrine | A | AOO-17 pp. 34-35, 39 |
| Same, in practice (unit records) | 50 yd; 50-80 yd; 60 yd; dug in 30 yd from it waiting for the lift | m | WWI, British/Australian | B (unit histories; snippets, pages not seen) | GLOS-31; RBC-19; 17HLI-20; SF28-20; 5AUS-20 |
| Same, 1943 practice and Korea | "less than 100 yards behind the barrage" (1943); Korea: infantry "closed to within 50 or 100 yards, with the artillery still banging away, the tolerance depending largely on whether the infantry is moving on the same line as the fire or at right angles to it"; defensive fires 50-75 yd from the perimeter, asked for within 25 yd | m | 25-pdr/US arty, 1943, 1951 | B | FAJ-43 (snippet); ORO-R-13 |
| **Light mortar fire from friendly troops** | at least **100 yd** (90 m); first round 100 yd beyond the target (creeping method) when close to friends | m | 60 mm M2, 1940 | A | FM23-85-40 para 75 |
| Light mortar over friends (German) | the light mortar is suited to firing over own troops "bis auf Handgranatenwurfweite" (to hand-grenade range); ranges 70 m and up | - | 5 cm l.Gr.W. 36, c. 1940 | A as text, snippet only | GRC-42 |
| "Danger close" (procedure, not a ban) | artillery or mortars 600 m; naval 5-in 750 m; larger 1,000 m | m | US 1991 | A | FM6-30-91 |
| **Signal to lift or shift** | prearranged signal from the assaulting leader (flare, star cluster, Very light), radio, wire or visual; or a time schedule based on a rate of advance; a tripod MG fires a tracer burst every 15 s to mark the near limit at night | - | US 1942-1992 | A | FM7-10-42 §22; FM100-5-44 §§525, 534; FM23-67-84 p. 7-26; FM7-8-92 |
| Three-rank musket fire | front rank kneels on "apprêtez" (knee 10-12 in. behind); third rank steps 8 in. to the right to fire through the gap; in two-rank fire "le premier rang tirera debout" and the third rank only loads | rule | French infantry 1791 | A | REG-1791 II.e partie paras 77, 82, 174; Ecole de peloton paras 61, 66 |
| Roman missile ranks | ranks 1-2 heavy; 3-4 archers and javelin men go out ahead to provoke, and when driven back pass between ranks 1-2 "ad loca sua"; rank 5 slingers and hand-ballistae fight from behind | rule | Vegetius III.14 (late 4th c. AD, idealised) | B (a text of its time, but antiquarian) | VEG |
| Clearance an arc needs over a friend (archer, javelin) | no source: take man 1.8 m + half the vertical spread of the volley at the friend's range + 1 m | m | - | D | - |
| Delay from the signal to the lift | not found | s | - | D | - |

### 22.2 Sources and quotations

Keys:
- **FM23-55-45** = US War Dept, FM 23-55, *Browning Machine Guns, Caliber .30, M1917A1, M1919A4, and M1919A6*, 30 July 1945, Ch. 7 Sec. XI "Overhead fire" §§185-186 (pp. 190-196) and App. V; https://archive.org/details/FM23-55 (djvu text https://archive.org/download/FM23-55/FM23-55_djvu.txt). A.
- **FM23-45-43** = US War Dept, FM 23-45 (Basic Field Manual), *Browning Machine Gun, Caliber .30, HB, M1919A4, Ground*, 1943, Sec. IX §214; https://archive.org/details/FM23-45_201405. A.
- **FM23-67-84** = HQDA, FM 23-67, *Machinegun 7.62-mm, M60*, 1984, pp. 7-25 to 7-27; https://archive.org/details/fm-23-67-machinegun-7.62-mm-m-60-1984. A.
- **MCWP-96** = USMC, MCWP 3-15.1, *Machine Guns and Machine Gun Gunnery* (foreword 1 Sep 1996; text covers the M240G), Ch. 6 Sec. 8 "Overhead Fires", pp. 6-36 to 6-41, §6801; https://archive.org/details/Machine_Guns_and_Machine_Gunnery_MCWP_3-15.1. A.
- **SS192-18** = British General Staff, S.S. 192, *The Employment of Machine Guns, Part II: Organization and Direction of Fire*, January 1918, Sec. 7 "Direct overhead fire" (pp. 40-44) and Sec. 12 "Safety clearances"; https://archive.org/details/1918-uk-ss-192-part-2 (scan by the Vickers MG Collection & Research Association). A.
- **SAT7-39** = War Office, *Small Arms Training, Vol. I, Pamphlet No. 7, .303-inch Machine Gun, Part III*, 1939, definitions (p. 6), Lessons 125 "Barrages", 126 "Flanking fire" (p. 97), 127 "Overhead fire (theory)" (pp. 98-102), 128; https://archive.org/details/1939-uk-sat-1-pam-7-pt-3. A.
- **TC7-9-93** = HQDA, TC 7-9, *Infantry Live Fire Training*, 30 Sep 1993, App. G-3 (citing AR 385-63 para 16-4 l); https://archive.org/details/milmanual-tc-7-9-infantry-live-fire-training. A (peacetime range regulation).
- **AOO-17** = US War Dept Document No. 660, *Artillery in Offensive Operations* (reprint of the British GHQ pamphlet), 31 Aug 1917, §§5-6, 11, pp. 33-39; https://archive.org/details/artilleryinoffe00sgoog. A.
- **FM23-85-40** = US War Dept, FM 23-85, *60-mm Mortar, M2*, 1940, para 75; https://archive.org/details/fm-23-85-60-mm-mortar-m-2-1940. A.
- **FM6-30-91** = HQDA, FM 6-30, *Tactics, Techniques, and Procedures for Observed Fire*, 1991, "Danger close"; https://archive.org/details/FM_6_30_T_T_P_O_F_1991. A.
- **FM7-10-42** = US War Dept, FM 7-10, *Rifle Company, Rifle Regiment*, 1942, §§22, 108c, 145; https://archive.org/details/Fm7-10. A.
- **FM100-5-44** = US War Dept, FM 100-5, *Field Service Regulations, Operations*, 1944, §§525, 534; https://archive.org/details/FM100-5. A.
- **FM7-8-92** = HQDA, FM 7-8, *Infantry Rifle Platoon and Squad*, 1992, Ch. 2 (fire control by night; battle drills 1-2); https://archive.org/details/FM_7_8_I_R_P_S_1992. A.
- **ORO-R-13** = S.L.A. Marshall, *Commentary on Infantry Operations and Weapons Usage in Korea, Winter of 1950-51* (ORO-R-13, 1951), section "Adjustment to artillery"; https://archive.org/details/commentary_on_infantry_weapons_korea_1950_51. B (operations-research report from post-combat interviews).
- **REG-1791** = *Règlement concernant l'exercice et les manœuvres de l'infanterie, du 1er août 1791* (Paris, Magimel, 1791), École du soldat II.e partie paras 76-82 (pp. 37-39), 155-174 (pp. 53-57); École de peloton paras 61, 66 (pp. 91-92); https://archive.org/details/bub_gb_oVAf_0KIv-gC. A.
- **VEG** = Vegetius, *Epitoma rei militaris* II.15-17, III.14-15 (Latin text at https://www.thelatinlibrary.com/vegetius2.html and vegetius3.html). B for practice (a 4th-c. compiler describing an idealised "ancient legion").
- **MG34-NMP** = German MG 34 manual reprint, *Mg34* (Naval & Military Press, 2009), section "C. Das Überschießen eigener Truppen" (snippet shows "158"); archive.org lending item mg340000abut, seen only as full-text-search snippets. A as text, graded down to snippet.
- **GRC-42** = *The German Rifle Company: For Study and Translation* (1942; German text of the period), archive.org lending item germanriflecompa0000vari, snippets only.
- **FAJ-43** = *Field Artillery Journal* 33(8), Aug 1943, archive.org sim_field-artillery_1943-08_33_8, snippet only. B/C.
- **GLOS-31** = *The Gloucestershire Regiment in the War 1914-1918* (1931); **RBC-19** = *The Rifle Brigade Chronicle for 1919* (1920); **17HLI-20** = *The Seventeenth Highland Light Infantry* (1920); **SF28-20** = *The Sherwood Foresters in the Great War, 2/8th Bn* (1920); **5AUS-20** = Ellis, *The Story of the Fifth Australian Division* (1920). All archive.org full-text-search snippets; pages not seen. B (unit histories), graded down for snippet.

| quantity | value | source (page) | quotation (verbatim) | grade |
|---|---|---|---|---|
| who may fire overhead | tripod | FM23-55-45 §185a, p. 190 | "A machine gun on a tripod is capable of delivering this type of fire because of the small and uniform dispersion of the cone of fire." "Note. Overhead fire will not be delivered by the M1919A6 gun when mounted on the bipod, unless the vertical interval of the troops below the line gun-target is such as to make safety obvious." | A |
| minimum clearance | sum of four | FM23-55-45 §185c, pp. 190-191 | "The center of the cone of fire must clear the feet of the friendly troops by a prescribed distance. This distance, known as minimum clearance, is found by adding together the following elements: (1) The height of a man standing, taken as 2 yards. (2) Half the vertical dimension of the 100 percent cone of fire at the range to the troops. (3) A margin of safety equal to the vertical distance which subtends a 5-mil angle at the gun, or 10 feet, whichever is greater. (4) An additional allowance to compensate for a 15 percent error in range determination." | A |
| same, metric | 1.8 m, 3 m | MCWP-96 p. 6-37 | "The height of a man. standing, taken as 1.8 meters." ... "A margin of safety equal to the vertical distance which extends a 5-mil angle at the gun or 3 meters, whichever is greater." (OCR) | A |
| range error allowance can drop | after adjustment | FM23-45-43 §214d(3) | "An additional allowance to compensate for a 15 percent error in range determination. This may be disregarded when fire has been adjusted." | A |
| troop safety elevation | 35 mils at 1,000 yd | FM23-55-45 §186a(1) | "The troop safety angle for troops at a range of 1,000 yards is 35 mils ... In table I the range for 35 mils is 1,500 yards ... Thus, no target at a closer range than 1,500 yards can be engaged over level or uniformly sloping ground when the troops are 1,000 yards from the gun." | A |
| same | 25 mils at 700 yd | FM23-55-45 App. V para 4, p. 278 | "Note in table II opposite the range 700 that the minimum AE for troop safety is 25 mils. Note in table I under AE (col. 2) that 25 mils is the AE for a range of 1,300 yards." | A |
| same, M240G | 23.2 mils at 600 m | MCWP-96 §6801a | "with the M240G. the angle of elevation for troop safety for troops at a range of 600 meters, with 7.62 ball ammunition, is 23.2 mils ... the range for 23.2 mils is 1,175 meters ... Thus, no target at a closer range than 1,175 meters can be engaged over level or uniformly sloping ground when the troops are 600 meters from the gun." | A |
| gunner's rule | 1,500 yd | FM23-55-45 §186b | "(2) Without disturbing the lay of the gun, set the rear sight at 1,500 yards. (3) Look through the sights and note the point where this new line of aim strikes the ground. This point is the safety limit. If this point is beyond the feet of the friendly troops, overhead fire can be delivered safely until the troops reach this point. It is not safe to fire when the friendly troops pass this point." | A |
| fire ceases at the limit | - | FM23-55-45 §186d | "When the friendly troops reach the safety limit, firing ceases." | A |
| range band | 400-1,800 yd | FM23-55-45 §186g(2) | "If safety has been checked only by application of the leader's or gunner's rule, overhead fire will not be delivered if the troops are less than 400 or more than 1,800 yards from the guns, unless the vertical interval of the troops below the line gun-target is such as to make safety obvious." | A |
| level ground | target >= 1,300 yd | FM23-55-45 §186f (table "Troop safety zones") | "Such conditions will usually obtain only when the target is at a long range, and the guns, troops, and target are at about the same elevation." Table: target 1,300 yd, "500 to 700 yards"; 1,400, "400 to 800"; ... 2,000, "200 to 1,500 yards" (OCR; the 1,500 row is garbled) | A |
| tracer, woods, barrels | - | FM23-55-45 §186g | "Since the trajectories of tracer ammunition beyond 750 yards are impredictable [sic, OCR], it will not be used for overhead fire." "Overhead fire will not be delivered through woods which are likely to deflect bullets into friendly troops." "A barrel that has fired 5,000 rounds ... will not be used for overhead fire." | A |
| M60 band, level ground, signal | 350-850 m | FM23-67-84 pp. 7-25, 7-26 | "Overhead fire CANNOT he safely delivered on a target at a range greater than 850 meters from the M60 machinegun, and it is not delivered over level or uniformly sloping terrain." "The squad leader normally controls overhead fire. He lifts or shifts the fire when the friendly troops reach an imaginary line, parallel to the target, where further fire would cause casualties to friendly troops. This imaginary line is called the SAFETY LIMIT. The leader of the friendly troops may direct lifting of fire by prearranged signals transmitted by radio, wire, or visual means." "Raise the rear sight slide to 1,100 meters. Depress the muzzle of the gun 10 mils" (OCR) | A |
| ideal ground | a dip | FM23-67-84 p. 7-26 | "Ideally, overhead fire is delivered when there is a depression in the terrain between the gun position and the target. The depression should place the gunner's line of aim well above the heads of friendly troops." | A |
| LMG limits | - | FM23-45-43 §214b-c | "Use of the light machine gun in the delivery of overhead fire has decided limitations ... Being an air-cooled weapon, overheating of the gun results in considerable dispersion in range." "it is a mandatory provision that any light machine gun delivering overhead fire shall change barrels at every 750 rounds fired". "Overhead fire with the light machine gun should be delivered only when the gunner or observer can see the friendly troops being fired over." | A |
| British 1918 safety angles | 30/60/100 min | SS192-18 Sec. 7 para 2, p. 40 | "(i.) If the range to the target is 1,000 yards or under, the safety angle is 30 min. If the range to the target is between 1,000 and 1,500 [OCR "1,600"] yards, the safety angle is 60 min. If the range to the target is over 1,500 yards, the safety angle is 100 min." "(ii.) Direct overhead fire must not be employed if the attacking troops are more than 2,000 yards from the gun. (iii.) The range to the target must be known to within 5 per cent." | A |
| what they allow for | - | SS192-18 Sec. 7, p. 41 | "(a) That a maximum error of 5 per cent. of the range may have been made in range-finding. (b) That the lowest bullet may fall short an additional 10 per cent. of the range on account of bad holding, aiming, worn barrel or defective ammunition. (c) ... allowance is also made for the known distance of the lowest shot of the cone below the centre shot." | A |
| British 1918 clearance table | 11 yd (10 m) at <= 600 yd ... 80 yd (73 m) at 2,000 yd | SS192-18 Sec. 12 para 1 | "The clearance at any point over which fire is being directed is the vertical distance of the centre of the cone above that point." "(i.) The following minimum clearances of the centre of the cone are required:" Range to friendly troops / minimum clearance yards / metres: "600 yards and under 11 10; 700 13 12; 800 15 14; 900 17 16; 1,000 20 18; 1,100 23 21; 1,200 27 25; 1,300 31 28; 1,400 35 32; 1,500 40 37; 1,600 46 42; 1,700 53 48; 1,800 60 55; 1,900 69 63; 2,000 80 73" (rows reassembled from the OCR columns) "(ii.) Our own troops must not be more than 2,000 yards from the guns." | A |
| British 1939 definitions | - | SAT7-39 p. 6 | "Minimum clearance,—A term used to denote the minimum height of the centre bullet of the cone above the heads of our own troops for the latter to be safe." "Safety angle for flanking fire.—The minimum lateral angle by which a line of fire must clear our own troops in order to ensure their safety." | A |
| flanking 3 deg | 3 deg | SAT7-39 Lesson 126, p. 97 | "i The line of fire must not be closer than 3° to the line joining the gun and the flank of our own troops." "Attack, ... If our riflemen are advancing in the direction shown, as soon as any man reaches the line GC, fire must cease." "The 3° limit extends to a point 300 yards beyond the place where the top bullet of the gun on the highest elevation is expected to fall." "iii. This type of fire must not be attempted if the position of our own troops in the vicinity of the danger area is unknown." | A |
| what 3 deg covers | - | SAT7-39 p. 97 | "2. The lateral allowance of 3° covers :— Minor inaccuracies in aiming, tapping, and in estimation of the strength of side winds. ii. Movement of the tripod settling in during the first burst of fire, etc. iii. Half the width of the beaten zone." | A |
| 1939 overhead limit | 3,800 yd | SAT7-39 Lesson 127 | "ii. Fire must not be delivered over the heads of our own troops when the range to those troops exceeds 3,800 yards." | A |
| MG barrage 400 yd | 400 yd | SAT7-39 Lesson 125 | "Except where the ground is favourable for safety reasons overhead fire must be at least 400 yards ahead of the advancing troops. Unlike artillery support, when the infantry can see the fall of the shells, the infantry have no means of knowing how close they are to a machine gun barrage." "The flanking barrage may be put down much closer to our own troops than a frontal barrage" | A |
| training 15 deg | 15 deg | TC7-9-93 App. G-3 a | "small arms may be fired near the flank of the maneuver unit. When firing near the flank of the maneuver unit, there must be at least an angle of 15 degrees between the limit of fire and the closest individual, all firing must be conducted at low elevations, and all rounds must impact beyond the maneuver unit. Additionally, traversing and depression stops will be provided on machine guns to ensure that the minimum 15 degree angle is maintained." | A |
| mortars over heads (training) | avoid | TC7-9-93 G (mortars) | "mortar firing points must be planned to avoid firing over the head of soldiers." | A |
| creeping barrage 200 yd | 200 yd | AOO-17 p. 34 | "a "creeping" barrage should precede the advancing infantry, with its mean point of impact at a distance of 200 yards or so in front of them" ... "the infantry shall be able to move as close up to the barrage as is possible, so that "the time which elapses between the barrage lifting and the infantry entering the trench may be less than that required by the enemy to man their parapets" and install their machine guns. Success or failure is a matter of a few seconds." | A |
| lifts | 100 yd / 3 min | AOO-17 p. 39 | "Field artillery lifts should be approximately 100 yards at a time. ... experience both in the field and on the range shows that at average ranges a 100-yard lift every three minutes completely searches the whole ground." | A |
| enfilade | - | AOO-17 p. 39 | "Enfilade fire is of value in the support of an infantry assault not only on account of its great effect, but also because of the accuracy with which it can be used." | A |
| practice 50-80 yd | - | RBC-19 (snippet) | "the leading Company say they were fifty to eighty yards from the barrage, varying according to the slight [irregularity]" | B (snippet) |
| practice 50 yd | - | GLOS-31 (snippet); 5AUS-20 (snippet) | "were able to get within 50 yards of the barrage before the first lift"; "moving up to within 50 yards of the barrage" | B (snippet) |
| practice 60 yd | - | 17HLI-20 (snippet) | "walked over to within 60 yards of the barrage. At 7.30 the barrage lifted and we rushed the front line" | B (snippet) |
| practice 30 yd | - | SF28-20 (snippet) | "they decided to dig themselves in about 30 yards from the Barrage, waiting for it to lift" | B (snippet) |
| 1943 | < 100 yd | FAJ-43 (snippet) | "train our infantry to follow less than 100 yards behind the barrage. But we have carriers. These can hang back 200 yards behind the barrage and yet, when the lift comes, can cover that space in half a minute" | B/C (snippet) |
| Korea | 50-100 yd; 25 yd | ORO-R-13, "Adjustment to artillery" | "In night defense, artillery fires are laid in very close to the infantry perimeter, 50 to 75 yards being not uncommon." "Finally, the infantry may have closed to within 50 or 100 yards, with the artillery still banging away, the tolerance depending largely on whether the infantry is moving on the same line as the fire or at right angles to it." "They were willing to have defensive fires brought within 25 yards of their positions." | B |
| 60 mm mortar | 100 yd | FM23-85-40 para 75 | "c. General safety rule.—60-mm mortar fire should be at least 100 yards from friendly troops." "(b) Creeping method.—In a situation requiring fire close to friendly troops, the bracketing method cannot be used. ... The observer estimates the range to the target, adds 100 yards for safety" (OCR cleaned) | A |
| danger close | 600 m | FM6-30-91 | "Danger close distances are as follows: Artillery or mortars - 600 meters. Naval gun 5-inch or smaller- 750 meters. Naval gun larger than 5-inch - 1,000 meters." (OCR cleaned) | A |
| signal / schedule | - | FM100-5-44 §§525, 534 | supporting fire "may be regulated by a time schedule based upon a. A signal given by assaulting troops. b. A probable rate of advance of the attacking troops. c. A desirable duration of fire." "When the supporting fires are lifted from the objective, the assault unit overruns the hostile resistance in a single rush. Any delay in launching the assault after the fires lift allows the enemy to man his defenses." (OCR cleaned) | A |
| when to lift | - | FM7-10-42 §22a | "When the attacking echelon has progressed as close to the hostile position as it can get without masking its supporting fires, these fires lift and the assault is launched. If necessary, the company commander causes the lifting of supporting fires by giving a prearranged signal" | A |
| flank MG keeps firing | - | FM7-10-42 §21 | "It is particularly desirable to get these guns into positions on the flank of hostile resistance just prior to an assault, so that they can maintain flanking fire on the enemy after all other supporting fires have been forced to lift." | A |
| marking near limit, signal | 15 s | FM7-8-92 Ch. 2 (limited visibility) and Drill 1 | "The support element positions a machine gun on a tripod on the flank nearest the assault force. This weapon fires a burst of tracers every 15 seconds to indicate the near limit of the supporting fires." "Star clusters can signal to lift or shift support fires" "the platoon leader gives the prearranged signal for the base-of-fire element to lift or shift direct fires to the opposite flank of the enemy position." | A |
| German MG34 clearance | 4 m | MG34-NMP (snippet; page not seen) | "Geschoßgarbe geht jetzt bei 100 m Tiefenfeuer noch mindestens 4 m über die eigene Truppe bzw. den obersten Rand der Deckung hinweg, d. h., eigene Truppen ..." (long s normalised) | A text, snippet |
| German light mortar | grenade range | GRC-42 (snippet) | "Der l. Gr. W. eignet sich zum Überschießen bis auf Handgranatenwurfweite. Die Schußweiten liegen zwischen 70 m und ..." ; also "Ein Überschießen der Schützenkompanie wird nur unter günstigen Geländeverhältnissen ..." | A text, snippet |
| 1791 front rank kneels | - | REG-1791 para 77, pp. 37-38 | "Porter vivement le pied droit en arrière ... poser le genou à terre à dix ou douze pouces en arrière" (Position du premier rang, Apprêtez) | A |
| third rank's muzzle | - | REG-1791 para 82, p. 39; observation p. 57 | "Les hommes du troisième rang seulement porteront en même temps le pied droit à huit pouces sur la droite"; [in oblique fire] "Afin d'éviter les accidens, parce que sans cette précaution les armes du troisième rang ne déborderoient pas suffisamment le premier rang" | A |
| two-rank fire | 3rd rank does not fire | REG-1791 para 174, p. 57 | "Le feu des deux rangs s'exécutera par les deux premiers rangs; le troisième, ne faisant que charger et passer l'arme au second rang, ne tirera point : au moyen de cette disposition, le premier rang tirera debout." | A |
| aim of kneelers | - | REG-1791 École de peloton para 66, p. 92 | "l'instructeur habituera le rang qui aura mis genou en terre à viser horizontalement, et ceux qui tirent debout à baisser tant soit peu le bout du canon en visant." (OCR "ho- 1 bornaient" read as "horizontalement") | A |
| Roman ranks | - | VEG III.14 | "Tertius ordo disponitur de armaturis uelocissimis, de sagittariis iuuenibus, de bonis iaculatoribus ... Sciendum ergo est stantibus duobus primis ordinibus tertium et quartum ordinem ad prouocandum cum missilibus et sagittis primo loco semper exire. ... sin uero ab hostibus pulsi fuerint, redeunt ad primam ac secundam aciem et inter ipsos recipiunt se ad loca sua." "In quinta acie ponebantur interdum carroballistae et manuballistarii fundibulatores funditores." Spacing (III.15): "singuli pugnatores ternos occupant pedes"; "Senos pedes a tergo inter singulas acies" | B |

### 22.3 What is disputed

- **Clearance at a range, two expressions.** The US manuals give a sum (man + half cone + 5 mils or
  3 m + 15 % range error), the British 1918 manual a table. They agree where both can be compared:
  US troops at 700 yd need 25 mils of gun elevation, at 1,000 yd 35 mils; with plausible hit
  elevations for those ranges (about 8-9 and 15 mils, my estimate, D) the clearance is 16-20 mils,
  i.e. 12-20 yd, against the British 13 yd (700) and 20 yd (1,000). The British table is for
  indirect (map) fire and the US sum for direct laying; take the table as the default and the sum
  (which grows with the weapon's cone) as the general form.
- **German 4 m.** The MG34 snippet gives 4 m over the troops with 100 m of depth fire, much less
  than the Anglo-American 10 m at short range. It may be the lowest shot of the sheaf (not its
  centre), at a short range, as a per-gun table value; the page was not seen. Do not use it as the
  default; it is the low end of the sensitivity test.
- **Lateral angle: 3 deg vs 15 deg.** The 3 deg (British 1939) is a combat rule for a tripod MG
  with traverse stops, plus wind; the 15 deg (US 1993) is a peacetime range-safety rule for any
  small arm. A combat default of 3 deg for a fixed mount and something wider for a shoulder or
  bipod weapon (no source; D: 5-10 deg) is a reasoned split, not a sourced one.
- **How close to the barrage.** Doctrine (1917) put the barrage's mean point of impact ~200 yd ahead;
  unit histories record 30-80 yd, and the 1943 FAJ writer trained "less than 100 yards". The gap is
  the accepted risk: infantry accepted some losses from their own shells to arrive before the
  defenders manned the parapet (docs/42 §16 "the race to the parapet"). Prefer 50-100 yd as the
  default for *practice* with artillery; 200 yd for a cautious or untrained force.
- **Agincourt.** Whether the archers stood in wedges between the battles or on the wings is
  disputed (docs/46 §2, Gesta p. 50 "cuneos", Waurin "on the wings"); either way they did not stand
  behind the men-at-arms, so the question "how high must an arrow pass over a man-at-arms" did not
  arise there. No medieval text reached gives a clearance; the arc rule must come from geometry.

### 22.4 The rule, stated generally, with data keys

A shooter does not fire if a friend he knows of is within the cone of his fire plus a margin.
**Past a friend** (the friend beside the line of fire): fire only if the friend's bearing differs
from the line of fire by at least `flank_safety_angle` (more with a crosswind he must allow for),
out to the far end of his fall of shot plus `flank_beyond_strike_m`. **Over a friend**: only from
a fixed mount (or with a missile whose arc is obviously high), and only if the centre of the
trajectory at the friend's range passes over his feet by at least H(R) = man height + half the
vertical spread of the fire at R + max(margin angle x R, margin minimum) + the range-error
allowance; in practice this needs the friends below the line gun-target (a dip), and over level
ground it fails at small-unit ranges. **Lifting**: supporting fire on an objective stops or moves to
the far side when the assault reaches the safety limit (the point where the overhead rule above,
or the flank rule, first fails), or when the assault leader signals, or at the scheduled time; the
supporting gunner knows where friends are only as well as he can see or has been told
(`overhead_requires_sight_of_friends`). The defenders' race to the parapet after the lift is
docs/42 §16. Drill-era ranks: a rear rank fires only if its muzzles reach past the heads in front,
which a kneeling or stooping front rank allows (`rank_fire_front_kneels`).

Keys (snake_case, unit, default, range, grade):

| key | unit | default | range | grade | source / era difference |
|---|---|---|---|---|---|
| `overhead_fixed_mount_only` | bool | true | - | A | FM23-55-45, SAT7-39; bipod only if "safety obvious" |
| `overhead_man_height_m` | m | 1.8 | 1.8-1.83 | A | FM23-55-45 (2 yd), MCWP-96 |
| `overhead_margin_mils` | mils | 5 | 5 | A | FM23-55-45 |
| `overhead_margin_min_m` | m | 3 | 3-3.05 | A | MCWP-96 (3 m), FM23-55-45 (10 ft) |
| `overhead_range_error` | fraction | 0.15 | 0.05 (range-found, 1918) - 0.15; 0 after adjustment | A | FM23-45-43; SS192-18 |
| `overhead_clearance_table` | m by m | SS192-18 table (10 m at 550 m ... 73 m at 1,830 m) | low end 4 m (MG34 snippet) | A | SS192-18 |
| `overhead_min_friend_range_m` | m | 350 | 350-366 | A | FM23-67-84 / FM23-55-45 |
| `overhead_max_friend_range_m` | m | 1,650 | 1,650-1,830 (direct); 3,470 (indirect, British 1939) | A | FM23-55-45; SS192-18; SAT7-39 |
| `overhead_requires_sight_of_friends` | bool | true for a light (bipod/air-cooled) gun | - | A | FM23-45-43 §214c |
| `flank_safety_angle_deg` | deg | 3 (fixed mount, combat) | 3 (A, combat) - 15 (A, peacetime); 5-10 for a shoulder/bipod weapon (D) | A/D | SAT7-39; TC7-9-93 |
| `flank_beyond_strike_m` | m | 275 | 275 | A | SAT7-39 (300 yd) |
| `lift_mg_barrage_m` | m | 365 | 365 frontal; less when flanking (no number) | A | SAT7-39 |
| `lift_artillery_m` | m | 70 | 25 (Korea, defensive) - 180 (1917 doctrine MPI) | A/B | AOO-17; unit histories; ORO-R-13 |
| `lift_light_mortar_m` | m | 90 | 90 (60 mm, 1940); "hand-grenade range" ~30-40 m (German l.Gr.W., snippet) | A | FM23-85-40; GRC-42 |
| `barrage_lift_step_m`, `barrage_lift_interval_s` | m, s | 90, 180 | - | A | AOO-17 |
| `lift_signal` | enum | prearranged visual (flare) or time schedule | radio, wire, whistle (whistle not found) | A | FM100-5-44, FM23-67-84, FM7-8-92 |
| `lift_signal_delay_s` | s | 10 | 5-30 | D | not found |
| `rank_fire_front_kneels` | bool | true when three ranks fire | false in two-rank fire (third rank loads only) | A | REG-1791 |
| `missile_arc_clearance_m` | m | 1.8 + half the volley's vertical spread + 1 | - | D | no source |

Era/army differences with a source: the clearance and safety-angle rules are the same in substance
in the British 1918 and 1939, US 1943-1996 and (partly) German c. 1940 texts; what changes is the
sight-setting arithmetic per weapon. The 3 deg flank angle is British 1939; the 15 deg is a US
peacetime rule and should not be used for combat. Already covered elsewhere: the race to the
parapet after a lift (docs/42 §16); the arc of slow missiles and the comrade check (docs/49 §3);
Agincourt's archer positions (docs/46 §2).

### 22.5 What would test it

Drills (each answer is the source's number):
- **Overhead MG over level ground**: tripod MG, friends 600 m out on flat ground, target 800 m.
  Expected: no fire (FM23-55-45 §186f; FM23-67-84). Then a 15 m dip at the friends' position:
  expected fire, ceasing when the friends' feet reach the gunner's-rule limit.
- **Flank fire**: tripod MG firing across a section's front at 300 m; the section advances toward
  the line of fire. Expected: fire ceases when the nearest man is 3 deg (16 m) from the line.
  The same with a bipod gun or rifle: ceases earlier (D).
- **Barrage following**: a company behind a creeping barrage lifting 100 yd every 3 min. Read the
  distance kept (expected 50-100 yd for trained infantry, AOO-17 / unit histories) and own-fire
  casualties per 100 men (no number sourced).
- **Three-rank volley** (1791 drill): front rank kneeling, all three ranks fire; front rank
  standing, the third rank holds (REG-1791 para 174).
- **Archers behind a line**: archers 10 m behind a body of men-at-arms, target at 100 and 200 m:
  read who looses (all ranks once the arc clears `missile_arc_clearance_m`).

Battles (held out): Goose Green (docs/43 §5): read own-fire hits on the British sections from
their own GPMGs and the support line's fire as they close on trenches (the record has few or none
from that cause; the model gave 12). Agincourt (docs/46): read the share of archers loosing.
1916-1918 barrage scenarios in the repo: the distance between the leading wave and the barrage at
the lift, and the time from lift to entry (docs/42 §16).

### Not reached

- German H.Dv. 73 (MG training) and H.Dv. 130/2a (Schützenkompanie): not found on archive.org as
  open text; only full-text-search snippets of two lending items (the MG34 reprint and *The German
  Rifle Company*, 1942); the lateral ("Vorbeischießen") angle and the full "Überschießen" table
  not seen. The Bundeswehr *Zentralrichtlinie A2-222/0-0-4750* (archive.org) has the modern rules
  but was not read.
- FM 17-12 (1943) tank gunnery margin (the source of ledger V8's 6 m): archive.org full-text search
  found only FM 17-69 and FM 17-33 citing FM 17-12; not reached.
- FM 23-90 (81 mm mortar, WWII edition) minimum safe distance: only the 1972 and 2002 editions on
  archive.org; not read. Risk-estimate distances (FM 3-21.8 / FM 7-8 tables, 60/81/120 mm "75 80 80
  165 185 230") seen only as an unattributed snippet; not used.
- SS 135, *Instructions for the Training of Divisions for Offensive Action* (Dec 1916): cited by
  AOO-17; not searched further. FM 6-20 (1944) close-support distances: not tried.
- British *Small Arms Training* Bren pamphlet and *Infantry Section Leading* (1938) on overhead fire
  with the LMG: not reached (search found only the Vickers pamphlets).
- Arrian, *Ektaxis kata Alanon* (archers shooting over the legionaries): seen only as cited in the
  *Cambridge History of Greek and Roman Warfare* vol. 2 (snippet: "backing them up with archers
  deployed to shoot over their heads"); the text not reached.
- British drill (Dundas, *Rules and Regulations*, 1792) on the kneeling front rank: not tried.
- The FM 23-55 (1945) Table II columns (troop safety by range) are garbled in the OCR; only the
  two values quoted in the text were used.

## 23. Pursuit and the losses of a broken body

**For the mechanism** (docs/41 §2: in the classical runs the fight costs the loser 0.31-0.47 of his
men "down" (killed, wounded, taken) before the break and the pursuit adds 0.00-0.13; the rout
starts in the front rank). What the sources give: (a) in every era where the two can be told
apart, the winner and the loser lose about alike in the fight, and **the loser's surplus (his
extra dead in close-combat eras, his prisoners from the 17th century on) is taken after the
break, by pursuers who are few, fresh or mounted, and who stop at dark, at broken ground, at an
unbroken enemy body (above all cavalry), at the camp and its plunder, or on an order**; (b) the
whole-battle loss of a beaten army is 10-20 % dead (hoplites) or 15-25 % killed and wounded plus
prisoners (1600-1870), with its winner at a third to a half of that; (c) flight begins where a man
can turn without an enemy on him: in the rear ranks and on an overlapped or threatened flank.

Two corrections to docs/41 §2 before anything is built. **Krentz's 14 % is dead only** (casualty
lists of the fallen), not killed, wounded and taken; and **Krentz does not say most of it was in
the pursuit**: he says the Greeks "did not usually pursue far", which is *why* the loser's dead
"were rarely more than a fifth". That most of the loser's dead fell in the rout is du Picq's claim
and Thucydides' for single battles (Solygea, Delium), and an inference from the winner/loser ratio
(§23.3); no source measures the split for a hoplite battle. Second, army-wide shares dilute: the
bodies that actually met lost far more (Bodart: "an army corps cannot lose as high a percent ... as
may a regiment"; at Maida the French 1st Light lost ~900 against Kempt's ~50). The model's
small-body runs should be held to the ratio (winner : loser, fight : pursuit), not to 14 %.

### 23.1 The engineer's table

| quantity | value (range) | unit | conditions | grade | key |
|---|---|---|---|---|---|
| Loser's whole-battle dead, army | 14 (10-20) | % of engaged | Greek hoplite battles 472-371 BC, both sides hoplite | B | KRENTZ |
| Winner's whole-battle dead, army | 5 (3-10) | % | same | B | KRENTZ |
| Winner : loser dead | 1 : 2.9 (1 : 1.7 - 1 : 5.2) | ratio | same; 1:1.7 at Coronea (little pursuit), 1:5.2 at Syracuse 415 (pursuit checked by cavalry, storm) | B | KRENTZ |
| Share of the loser's dead taken after the break (hoplites) | ~0.65 (0.4-0.8) | fraction | if fight losses were about even and the winner lost none in the pursuit: (14-5)/14 | D (derived from B) | KRENTZ, DUPICQ |
| Loser's casualties (k+w), army, by era (victor / defeated) | 16th c 10/40; 1618-48 15/30; 1648-1715 11/23; Frederick 11/17; 1792-1800 9/16; 1805-15 15/20 | % | 30 largest battles of each period; prisoners not wounded *in addition* | B (as summarised; method not shown) | BODART |
| Loser's total : winner's total loss | ~2 : 1 | ratio | 18th-19th c battles; "bloody" (k+w) losses about equal, the surplus prisoners and missing | B (as summarised in translation) | BERNDT |
| Loser's missing (= mostly taken) as share of his whole loss, a routed army | 0.30-0.80 (Bull Run 0.45, Richmond Ky 0.80, Gaines's Mill 0.41, Chattanooga (CS) 0.62, Cedar Creek (CS) 0.36) | fraction | ACW, one-day or two-day battles ending in rout | B | LIVERMORE |
| Winner's missing as share of his loss, same battles | 0.00-0.01 (Bull Run 12 of 1,981; Richmond Ky 1 of 451) | fraction | same | B | LIVERMORE |
| Defender's captured share of his losses, by outcome | failed attack 0.13; attack advances 0.36; defender penetrated 0.47; defender enveloped 0.80 | fraction | WWII division engagements, Italy, Ardennes, Kursk (195 cases) | B | TDI |
| Defender's loss rate, by outcome | 2.6 / 3.0 / 6.4 / 36 | % of strength per day | same; attacker 3.0 / 1.2 / 0.8 / 1.2 | B | TDI |
| Pursuit reach, hoplites | short: "for a short time and not far"; "so far as was safe in a body" | — | heavy infantry pursuing heavy infantry; no own cavalry | B | THUC 5.73.4, 6.70.3 |
| Pursuit reach, formed line infantry | ~1,600+ (some hundreds of yards to "more than a mile") | m | Maida 1806, after volley and charge, no cavalry on either side in the pursuit; halted and rallied by the brigadier at a village | B | FORT |
| Pursuit reach, light company keeping touch | ~15-25 (D: Maida field to Borgia, map) | km | one company, not attacking, night | B (fact), D (distance) | FORT |
| Pursuit reach, cavalry with some infantry, by night | ~15 (D: Maison du Roi to beyond Frasne, map); ~21:30 to after 01:00 | km; h | Waterloo, Prussian advance guard, moonlight; at the end "a few squadrons and a party of the 15th" | B (events and two times), D (distance, start) | SIB |
| Pursuit reach, cavalry and legions, by day | "many miles", until sunset | — | Caesar's cavalry + 3 legions on a retreating column | B | CAES 2.11 |
| Pursuit kill or capture rate per pursuer-minute | no source | men/min | — | D | — |
| Where a rout starts | rear ranks (ancient close order); the wings and the overlapped flank (musket era); a body struck in rear or flank | — | du Picq's general claim; Thucydides and Polybius for single cases | B (claim with cases) | DUPICQ, THUC, POLYB |

**The middle values an engineer would start from:** the loser's loss at the break is about the
winner's (ratio 1 to 1.5); the pursuit then adds 1-2 times that again for the loser (Krentz's
1:2.9 overall), taken mostly by the pursuers who are mounted, light or fresh; the winner adds
little in a pursuit unless an unbroken enemy body (cavalry, light troops) catches his scattered
pursuers (Lechaeum, Nemea), when he can lose as many as in the fight.

### 23.2 Sources and quotations

**Keys**

- KRENTZ = P. Krentz, "Casualties in Hoplite Battles", *GRBS* 26 (1985) 13-20,
  https://grbs.library.duke.edu/index.php/grbs/article/view/5321 (PDF
  .../article/download/5321/5325). B (peer-reviewed).
- THUC = Thucydides, tr. R. Crawley, Perseus, Perseus:text:1999.01.0200,
  e.g. https://www.perseus.tufts.edu/hopper/text?doc=Perseus%3Atext%3A1999.01.0200%3Abook%3D5%3Achapter%3D73 .
  B (contemporary historian; translation).
- XEN = Xenophon, *Hellenica*, tr. C. L. Brownson, Perseus:text:1999.01.0206 (4.2.22, 4.5.13-17).
  B (contemporary, probably present in the Corinthian war; translation).
- POLYB = Polybius, *Histories*, tr. E. S. Shuckburgh, Perseus:text:1999.01.0234 (3.116-117,
  18.26-27). B (near-contemporary historian).
- CAES = Caesar, *Gallic War*, tr. McDevitte and Bohn, Perseus:text:1999.02.0001 (1.53, 2.11).
  A for what his army did (the commander's own account), C for enemy numbers.
- DUPICQ = Ardant du Picq, *Battle Studies*, tr. Greely and Cotton (1921), Gutenberg 7294,
  https://www.gutenberg.org/cache/epub/7294/pg7294.txt . B for the reasoning (an officer's
  study); his ancient battle numbers are copied from the ancient authors (C as he gives them; one
  is miscopied, see 23.3).
- FORT = J. W. Fortescue, *A History of the British Army* vol. V (1910), ch. xi, pp. 347-354,
  https://archive.org/download/historyofbritisharm05fort/historyofbritisharm05fort_djvu.txt . B
  (official-scale history from despatches and Bunbury's memoir).
- SIB = W. Siborne, *The Waterloo Campaign, 1815* (4th ed. 1895/1900), pp. 583-586,
  https://archive.org/download/waterloocampaign00sibouoft/waterloocampaign00sibouoft_djvu.txt . B.
- BODART = G. Bodart, *Losses of Life in Modern Wars* (Carnegie Endowment, Oxford 1916), pp. 13-16,
  20-21, 58, https://archive.org/download/lossesoflifeinmo00bodauoft/lossesoflifeinmo00bodauoft_djvu.txt .
  B (the standard compilation; his era averages give no list of the battles used).
- BERNDT = O. Berndt, *Die Zahl im Kriege* (Vienna 1897), as summarised and translated in US Army
  CAA, *Personnel Attrition Rates in Historical Land Combat Operations: An Annotated
  Bibliography*, CAA-RP-93-2 (June 1993), DTIC ADA268787, pp. D-28/D-29,
  https://archive.org/download/DTIC_ADA268787/DTIC_ADA268787_djvu.txt . B as cited (Berndt not read).
- LIVERMORE = T. L. Livermore, *Numbers and Losses in the Civil War in America, 1861-65* (2nd ed.
  1901), pp. 75-77, 83, 89-90, 107-108 and the Cedar Creek page (not pinned),
  https://archive.org/download/numberslossesinc00live/numberslossesinc00live_djvu.txt . B (from the
  Official Records; OCR read, figures checked against his "hit in 1000" where the strength line was garbled).
- FOX = W. F. Fox, *Regimental Losses in the American Civil War* (1889), pp. 23-24,
  https://archive.org/download/regimentallosses00infoxw/regimentallosses00infoxw_djvu.txt . B.
- TDI = C. A. Lawrence and R. C. Anderson, *Capture Rate Study, Phases I and II*, The Dupuy
  Institute for the Center for Army Analysis, 6 Mar 2000, DTIC ADA401069, pp. 18, 74-79 (Table 7 p. 77),
  https://archive.org/download/DTIC_ADA401069/DTIC_ADA401069_djvu.txt . B (an official study from
  unit records of both sides, 202 engagements).
- CLARK = D. K. Clark, ORO-T-289 (1954), DTIC AD059384, p. 11 and a later page (not pinned),
  https://archive.org/download/DTIC_AD0059384/DTIC_AD0059384_djvu.txt . B (see docs/42 §18 item 3).
- HANSON = V. D. Hanson, *The Western Way of War* (1989), archive.org `westernwayofwari00vict`,
  full-text-search snippets only (page not seen). C.
- VERB = J. F. Verbruggen, *The Art of Warfare in Western Europe during the Middle Ages* (1977),
  archive.org `artofwarfareinwe0000verb`, snippets only (page not seen). C as snippets.

**Quotations**

| quantity | value | source (page) | quotation (verbatim) | grade |
|---|---|---|---|---|
| hoplite battle losses | loser ~14 %, winner ~5 % (dead) | KRENTZ p. 18 | "The defeated army rarely lost more than 20%: typical is 10-20%, the average approximately 14%. The winning side never lost more than 10%: typical is 3-10%, the average approximately 5%." | B |
| ratio | 1 : 2.9 | KRENTZ p. 19 (table) | "Approximate Average 5% 14% 1 : 2.9" | B |
| the short pursuit, and why | — | KRENTZ p. 20 | "the Greeks (as Thucydides says specifically of the Lacedaemonians) did not usually pursue far once a battle was decided. This reluctance to go too far in killing enemy soldiers once their line had broken stemmed as much from the fear of a reversal if the troops dispersed as from a gentlemanly hesitation to kill fellow Greeks; but it did mean that the losers' losses, while twice or three times as heavy as those of the winners, were rarely more than a fifth of their engaged forces." | B |
| pursuit stopped by enemy cavalry | — | KRENTZ p. 18 on Syracuse 415 | "pursuit was prevented by the unchallenged Syracusan cavalry" | B |
| what Krentz counts | the fallen | KRENTZ pp. 13-14 | "the Greeks regularly retrieved corpses and saw to their proper burial. In classical Athens the names of the dead were normally inscribed on stone" | B |
| Spartan pursuit at Mantinea | short | THUC 5.73.4 | "The flight and retreat, however, were neither hurried nor long; the Lacedaemonians fighting long and stubbornly until the rout of their enemy, but that once effected, pursuing for a short time and not far." | B |
| a whole wing goes without contact | — | THUC 5.72.4 | "fell on the older men of the Argives and the five companies so named, and on the Cleonaeans, the Orneans, and the Athenians next them, and instantly routed them; the greater number not even waiting to strike a blow, but giving way the moment that they came on, some even being trodden under foot, in their fear of being overtaken by their assailants." | B |
| Delium: panic from cavalry on the flank; killing by cavalry; night ends it | Athenians ~1,000 of 7,000 dead (Krentz) | THUC 4.96.5-8 | "their sudden appearance struck a panic into the victorious wing of the Athenians, who thought that it was another army coming against them" ... "pursued and cut down by the Boeotians, and in particular by the cavalry ... who had come up just as the rout began. Night however coming on to interrupt the pursuit, the mass of the fugitives escaped more easily than they would otherwise have done." | B |
| Delium: a body surrounded dies fighting | — | THUC 4.96.3 | "The troops alongside them having given way, they were surrounded in a narrow space and cut down fighting hand to hand" | B |
| Syracuse 415: pursuit in a body only | — | THUC 6.70.3 | "The Athenians did not pursue far, being held in check by the numerous and undefeated Syracusan horse, who attacked and drove back any of their heavy infantry whom they saw pursuing in advance of the rest; in spite of which the victors followed so far as was safe in a body" | B |
| Solygea: most killed in the rout; a fresh body ends it | Corinthians 212, Athenians <50 dead | THUC 4.44.2, 4.44.5-6 | "It was in this rout of the right wing that they had the most killed" ... "The rest of the army, broken and put to flight in this way without being seriously pursued or hurried, retired to the high ground" ... "The Athenians seeing them all coming against them ... withdrew in haste to their ships" | B |
| pursuers by age class; heavy foot cannot catch light | 10, then 15 year-classes sent | XEN *Hell.* 4.5.14-16 | "the polemarch ordered the first ten year-classes to drive off their assailants." ... "But when they pursued, they caught no one, since they were hoplites pursuing peltasts at the distance of a javelin's cast" ... "when the Lacedaemonians were retiring from the pursuit, being scattered because each man had pursued as swiftly as he could, the troops of Iphicrates turned about" ... "at the very first pursuit the peltasts shot down nine or ten of them." ... "the polemarch again ordered the first fifteen year-classes to pursue." | B |
| the pursuers' own losses | ~250 of a mora (strength not read here) | XEN *Hell.* 4.5.17 | "But in all the battles and in the flight about two hundred and fifty of them were killed." | B |
| returning pursuers caught in flank | — | XEN *Hell.* 4.2.22 (Nemea) | "the Lacedaemonians did come upon the Argives as they were returning from the pursuit ... they struck them on their unprotected sides as they ran past, and killed many of them." | B |
| Cannae: pursuit given to light horse; the encircled die | of 6,000 Roman horse ~370 escaped; ~3,000 foot escaped; 10,000 taken (camp guard) | POLYB 3.116-117 | "Seeing the Numidians to be strong in numbers, and more effective and formidable to troops that had once been forced from their ground, he left the pursuit to them" ... "the outer files of the circle continually falling, and the circle becoming more and more contracted, they at last were all killed on the field" ... "the Numidian horse were pursuing the fugitives, most of whom they cut down or hurled from their horses" | B (the numbers are C: Polybius' total of 70,000 dead is disputed) |
| attack in rear breaks a phalanx | — | POLYB 18.26 | "The nature of the phalanx is such that the men cannot face round singly and defend themselves: this tribune, therefore, charged them and killed all he could get at; until, being unable to defend themselves, they were forced to throw down their shields and fly" | B |
| plunder ends the pursuit; killed vs taken | Romans 700 dead; Macedonians 8,000 killed, ≥5,000 taken | POLYB 18.27 | "the Romans, after following the fugitives for a certain distance, returned; and some employed themselves in stripping the dead; others in collecting the captives; while the majority hurried to the plunder of the enemy's camp." ... "In the battle the Romans lost seven hundred men; the Macedonians eight thousand killed, and not less than five thousand taken prisoners." | B |
| darkness ends a day's pursuit | — | CAES *BG* 2.11 | "These, attacking their rear, and pursuing them for many miles, slew a great number of them as they were fleeing" ... "our men killed as great a number of them as the length of the day allowed; and at sunset desisted from the pursuit, and betook themselves into the camp, as they had been commanded." | A (Caesar on his own army) |
| a pursuit to a river | "about fifty miles" (MS reading disputed) | CAES *BG* 1.53 | "nor did they cease to flee until they arrived at the river Rhine, about fifty miles from that place" ... "our horse pursued and slew all the rest of them." | C (distance) |
| rout starts in the rear | — | DUPICQ, "Morale in ancient battle" (Gutenberg text lines ~2930-2960, 3025) | "If, to make room for those pushed back, the last lines turn their backs, there is small chance that they will face the front again. Space has tempted them." ... "the contagion of flight spreads from the last ranks to the first. The first, closely engaged, has been held to the fight in the meantime, under pain of immediate death. There is no need to explain what follows; it is butchery." ... "It is unnecessary to repeat that in ancient conflicts, demoralization and flight began in the rear ranks." | B (claim) |
| modern: rear; musket era: wings | — | DUPICQ (lines ~4582, ~4865) | "To-day more than ever flight begins in the rear, which is affected quite as much as the front." ... "When confused battalions shot at each other some two hundred paces for some time with arms inferior to those of our days, flight commenced at the wings." | B (claim) |
| ancient: the loser's loss is in the flight; modern: in prisoners | — | DUPICQ (lines ~3229, ~3237, ~2849) | "the victors lost but few and the vanquished were exterminated" ... "The vanquished loses prisoners, but often, in dead and in wounded, he does not lose more than the victor." ... "In pursuit it was possible to plunge into the midst of the fugitives" | B (claim) |
| light troops flee, then return to pursue | — | DUPICQ (line ~3029) | "The light infantry of both sides took to flight, as Thucydides states. They returned later to pursue and massacre the vanquished." | B (claim) |
| Maida: infantry pursuit, distance and loss | 1st Light ~900 k/w/p; Kempt <50 | FORT pp. 347-348 | "The fugitives fled headlong up the hill towards their camp with the red-coats dashing savagely after them. Through the camp and along the hill-side for more than a mile the pursuit continued, until at last, at village of Maida, Kempt succeeded in halting and rallying his men. By that time the 1st Light had lost nearly nine hundred men in killed, wounded, and prisoners, whereas Kempt had hardly lost fifty. None the less, for the future purpose of the battle, Kempt's brigade was useless and out of action." | B |
| Maida: the overlapped battalion breaks first | — | FORT p. 347 | "Compere's right-hand battalion, which being overlapped on both flanks may be presumed to have suffered the more heavily, broke and fled without attempting to close." | B |
| Maida: pursuers' disorder, enemy horse and guns check it | — | FORT p. 349 | "Acland pressed forward in his pursuit, but the French cavalry and horse-artillery came forward to check him ... Being young troops, flushed by their first action and their first success, they were already in some disorder" | B |
| Maida: rear guard; no cavalry; no order to pursue | — | FORT pp. 349-351 | "Reynier used this force as a rear-guard, which was very skilfully handled by General Digonet" ... "Had the British possessed but two or three squadrons of cavalry, hardly a man of Reynier's army could have escaped." ... "he decided that there should not. The men were indeed jaded by the march and the fight and choking with thirst" ... "in the absence of orders from Stuart, Kempt dared not take the initiative. After a while therefore he halted, only detaching the Light Company of the Twentieth under Captain Colborne ... to keep touch with the enemy" ... "hung closely to Reynier's skirts as far as Borgia, within ten miles of Catanzaro, when finding himself unsupported he was fain to return." | B |
| Maida: whole losses, killed vs taken | British 327 of 5,200; French >2,000 of 6,400: 500-700 dead buried, >1,000 prisoners (wounded and not), ~1,000 wounded not taken | FORT pp. 353-354 | "Of the British there fell in all three hundred and twenty-seven, of whom one officer and forty-four men were killed" ... "Reynier acknowledged a loss of thirteen hundred killed, wounded, and prisoners; but the true figure was probably over two thousand." ... "The prisoners, wounded and unwounded, exceeded a thousand, and the wounded who were not captured cannot have fallen far short of another thousand." | B |
| Waterloo: a night pursuit, its pace and end | Genappe ~23:00; Napoleon at Quatre Bras 01:00; halted beyond Frasne | SIB pp. 583-586 | "no sooner did the Prussian Advance appear, in the moonlight, descending from the Heights overlooking Genappe, with drums beating and bugles sounding, than the rearmost of the French troops (for Rear Guard there was none ...) immediately after firing a few shots, fled from the place. This was at about eleven o'clock." ... "He succeeded in driving the French from not less than seven bivouacs ... each of which they abandoned the moment they heard the sounds of the Prussian drums or bugles." ... "His followers, however, having been on the march or in action, since daybreak, were becoming weary, especially the Infantry : besides which, several, impelled by hunger, stopped on the way to plunder provision waggons ; so that their numbers had greatly diminished." ... "this favoured companion of Blucher halted his followers, who then consisted but of a few Squadrons and a party of the 15th Regiment" | B |
| defile blocks the pursuit | — | SIB p. 584 | "The Infantry of Bulow's and Zieten's Corps halted at Genappe" (after the defile "blocked up" with waggons) | B |
| losses by era | see table | BODART pp. 14-16 | "the losses in killed and wounded were, on the average, for the victors ten per cent, and for the defeated army forty per cent of the effective strength. The number of killed was considerably in excess of the number wounded, and in comparison with the battles of later centuries, few prisoners were taken." (16th c.) ... "Quarter was given only to knights, nobles, and the higher officers, from whom a high ransom might be extorted ; common soldiers were put to the sword." ... (1648-1715) "The number of prisoners not wounded often equals the total casualty loss, as at Hochstadt (August 13, 1704), where the French lost 15,000 killed and wounded and the same number of prisoners." ... (Frederick) "The number of prisoners rises notably, not infrequently exceeding that of the killed and wounded." ... (Napoleonic) "The victors here show an average loss of fifteen per cent, the defeated army twenty per cent." | B |
| small units lose more than armies | — | BERNDT via CAA-RP-93-2 p. D-29 | "an army corps cannot lose as high a percent of its manpower as may a regiment, battalion, or company, for the devastating action of enemy fire lies unequally over the units of the corps." | B as cited |
| prisoners come after the decision | loser's total ≈ 2× winner's | BERNDT via CAA-RP-93-2 p. D-29 | "in the great majority of cases the loser has about double the winner's losses. However, the total losses are not really the cause of winning and losing, but the result thereof, since the losses in prisoners, missing, stragglers, etc. as a rule impinge in greater number on the defeated, but only after the outcome has already been decided." | B as cited |
| ACW routs | see table | LIVERMORE p. 77 (Bull Run) | Union "Effectives estimated at 93 percent ... 28,452 ... Killed, 481. Wounded, 1011. Total, 1492. Missing, 1216." Confederate "Killed, 387. Wounded, 1582. Total, 1969. Missing, 12." | B |
| | | LIVERMORE pp. 89-90 (Richmond, Ky.) | Union "Killed, 206. Wounded, 844. Total, 1050. Missing, 4,303." "Hit in 1000, 161" (so ~6,500 engaged, derived); Confederate "Killed, 78. Wounded, 372. Total, 450. Missing, 1." | B |
| | | LIVERMORE p. 83 (Gaines's Mill) | Union "Effectives estimated at 93 percent ... [3]4,214 ... Killed, 894. Wounded, 3107. Total, 4001. Missing, 2836." | B |
| | | LIVERMORE pp. 107-108 (Chattanooga) | Union "Killed, 753. Wounded, 4722. Total, 5475. Missing, 349." Confederate "Killed, 361. Wounded, 2160. Total, 2591, Missing, 4146." | B |
| | | LIVERMORE (Cedar Creek, Oct 19 1864; page not pinned, ~128-129) | Union "Killed, 644. Wounded, 3430. Total, 4074. Missing, 1591." Confederate "Killed, 320. Wounded, 1540. Total, 1860. Missing, 1050." | B |
| | | LIVERMORE p. 75 note | "note should be made of Five Forks, where 5000 to 6000 Confederates were taken." | B |
| missing hides the dead where the field is lost | — | FOX p. 24 | "In those battles the Union Armies lost possession of the field, and consequently a large number of the killed are included with the missing" | B |
| WWII capture by outcome | see table | TDI pp. 78-79 | (defender) "The CIA rate for the defender for 'defender penetrated' is a hefty 2.98% per day of strength, with 47.20% of the total losses as CIA. This is more than 100 times the attacker's CIA loss rate." ... "The CIA rate for the defender for 'enveloped' is 30.43% per day with, 79.70 percent of the total casualties as CIA." ... "The CIA rate for the defender for 'failed attack' is the only case in which the defender performed better than the attacker, with .34% per day CIA and 12.98% of the total casualties as CIA." ... (attacker) "The CIA rates for 'failed attack' produce the highest capture rates for the attacker, resulting in 0.43% of the attacker's strength CIA with 16.21% of the casualties being captured in action." | B |
| TDI outcome definitions | — | TDI p. 18 | "Defender Penetrated - An engagement where the attacker achieves a penetration of the defender's position." "Defender Enveloped - An engagement where the attacker achieves a penetration or breakthrough of the defenders position and successfully envelops or surrounds major parts of the defending force." | B |
| collapse cases too few | 5 cases, discarded | CLARK p. 11 | "The sample of breakpoints coming under category IV, defense > collapse, proved to be very small (5) and unduly weighted in that four of the examples came from the same engagement. It was, therefore, discarded" | B |
| one battalion broke straight to collapse | 48 % EM lost, 46 % on the day | CLARK (page not pinned; text after p. 20) | "an attacking battalion which broke directly to collapse on the second day of an engagement. The unit was reported to have ceased to exist as a fighting unit, incapable even of defense, when it had lost 48.29 percent of its enlisted men and 44.6 percent of its officers (46.35 percent and 35.5 percent respectively, occurring on the day of breakpoint)." | B |
| Greek pursuit short | — | HANSON (snippet, page not seen) | "Long-drawn-out pursuit was also rare; unlike Napoleon, the victors ..."; "only to be rid- den down by cavalry or light-armed pursuers" | C (snippet) |
| medieval pursuit short; knights taken for ransom | — | VERB (snippets, pages not seen) | "why the pursuit could not be carried very far"; "weakness during the pursuit, when dispersed cavalrymen are on the heels"; "could ride faster and take more prisoners. The pursuit was a calamity for the Brugeois."; "Flemings, Scots, and Swiss did not usually take prisoners, but killed their enemies." | C (snippets) |

Other cases already in the repo, not redone: 73 Easting, Eagle and Iron troops took ~300 and 237
prisoners against a few hundred vehicles destroyed (docs/42 §18 item 1, Krause, B); Albuera, the
Buffs 179 of 755 taken by cavalry on a bare flank (docs/38 §12.3); Ulundi, many of ≥1,500 dead
"killed in the lancer and mounted pursuit" (docs/42 line ~901).

### 23.3 What is disputed

- **Krentz's figures are dead only.** The model's 0.31-0.47 "down" includes wounded. No source read
  here gives a hoplite wounded-to-killed ratio; Bodart says that in the 16th century "the number of
  killed was considerably in excess of the number wounded" (close combat, no quarter), and the
  later 18th-c. ratio is 1:2 to 1:1.5 killed : wounded (Bodart p. 20, Zorndorf and Kunersdorf).
  If hoplite wounded were as many as the dead, the loser's whole-battle "down" is ~0.28, and the
  model's fight-only 0.31-0.47 is still too high, but by ~1.5x, not by 3x. The ratio test
  (winner : loser at the break near 1) holds whatever the wounded share.
- **The split fight/pursuit is never measured.** Every number for it is inferred: from the
  winner's loss (if both lose alike while the lines hold, the loser's surplus is the pursuit's:
  Krentz gives ~0.65 of the loser's dead after the break), from Thucydides' "it was in this rout
  ... that they had the most killed" (Solygea), or from the missing column (ACW, WWII). Krentz's
  own Coronea (1:1.7) is the counter-case: a hard fight with little pursuit, so the loss was in
  the fight. Use ~0.65 as the default and 0.4-0.8 as the test.
- **Pursuit distance of a formed line.** Bugeaud via Oman (docs/42 §10 row N16): the British "did not
  pursue their advantage for more than some hundred yards"; Fortescue on Maida: "for more than a
  mile" before Kempt could halt them. Both may be true: Bugeaud describes the line's usual
  practice; Maida is a brigade that got out of hand and was "useless and out of action" after it.
  The key `pursue_m` (napoleonic British 40 m, D; classical 30 m, D; 1863 150 m, D) is the
  *ordered* halt; a pursuit that escapes control is a separate state, ended by the triggers below,
  not by a distance. Prefer: ordered halt 90-300 m (Bugeaud), uncontrolled pursuit to the first
  trigger (Maida ~1.6 km).
- **Caesar's "fifty miles" (BG 1.53)** is the reading of the translation used; some editions read
  five. Not used for a number.
- **Polybius' Cannae totals** (70,000 dead) are high against Livy's; the qualitative sequence
  (cavalry pursuit of the broken horse, the encircled infantry killed from the outside in) is the
  part used here. du Picq's "eighty thousand" Macedonians at Cynoscephalae is a misprint for
  Polybius' 8,000 (POLYB 18.27).
- **Where the rout starts.** du Picq claims the rear for ancient close order and for his own day,
  and the wings for the 18th-c. firefight. Single cases support a flank or rear cause (Delium:
  cavalry appearing; Cynoscephalae: maniples in the rear; Maida: the battalion overlapped on both
  flanks; Mantinea: a whole wing of older men gives way before contact). No source counts where in
  a body the first men turned; du Picq's is a reasoned claim from accounts (B), not a count. The
  front rank's being "held to the fight ... under pain of immediate death" is his reason, and is
  the rule proposed in docs/41 §2.
- **Prisoners vs killed is a convention of the age, not of weapons.** 16th c.: common soldiers
  killed, nobles ransomed (Bodart; Verbruggen: Flemings, Scots, Swiss took none); 1648-1800:
  prisoners equal or exceed killed and wounded; ACW: the routed side's missing 30-80 % of its loss;
  WWII: 13-80 % by outcome. Fox's caution: where the loser lost the field, "missing" includes
  dead, so missing overstates prisoners somewhat.

### 23.4 The rule, stated generally, with data keys

A body breaks; its men turn when they can (§ docs/41 §2: the rear and the threatened flank first,
the man with an enemy on him last). From then:

1. **Who pursues.** Only men not themselves engaged, in order of readiness: horsemen, then light
   foot, then the youngest and least loaded of the formed foot (Xenophon's "first ten year-classes"),
   then the formed body if its officer does not halt it. A formed body is ordered to halt at
   `pursue_m` (the drill); whether it obeys is the officer's control against the men's excitement
   (Maida: the brigadier halted them only at the village).
2. **What he can do.** A fugitive is struck at the pursuer's best chance (his back is turned: the
   kernel's existing x2.5 strike against a fleeing man, docs/42 §11 / cavalry.toml). A pursuer on
   foot only catches a fugitive slower than himself: armoured foot do not catch light foot
   (Lechaeum: "they caught no one"); horse catch anyone on open ground. A fugitive within
   `surrender_m` of a pursuer gives himself up or is cut down, by the era's quarter convention
   (`quarter_share`).
3. **What stops it** (any one): darkness (light below what the pursuer can see a man at
   `pursue_min_visibility_m`); an unbroken enemy body within reach, above all horse
   (Syracuse 415; Maida, the French horse and guns), which makes the pursuers re-form or be
   cut up (Lechaeum, Nemea); a defile or obstacle that the fugitives have blocked (Genappe); the
   enemy's camp or baggage (plunder: Cynoscephalae, Waterloo); the pursuers' own fatigue and
   thirst (`pursuit_fatigue`, Maida, Waterloo); the commander's order or the absence of one
   (Maida); fear of a fresh enemy body (Solygea). Absent these, it runs to the fugitives' refuge
   (camp, river, defile, town).
4. **What it costs the pursuer.** Nearly nothing against fugitives; as much as the fight if an
   unbroken enemy catches him dispersed (`pursuer_disorder`: dispersal grows with distance run;
   Xenophon's "scattered because each man had pursued as swiftly as he could").

Keys (snake_case; unit; default; range; grade):

| key | unit | default | range | grade | note |
|---|---|---|---|---|---|
| `pursue_m` (exists) | m | 90 (napoleonic line), 30-60 (hoplite) | 30-300 | B/D | the *ordered* halt; Bugeaud via Oman; THUC 5.73.4 qualitative |
| `pursuit_uncontrolled_p` | probability per body | 0.3 | 0.1-0.6 | D | that a victorious close-order body is not halted at `pursue_m` (Maida yes; Bugeaud's lines no) |
| `pursuers` | list of roles | ["horse", "light", "young"] | — | B | POLYB 3.116; XEN 4.5.14-16; DUPICQ |
| `pursue_min_visibility_m` | m | 50 | 20-150 | D | pursuit continues by moonlight with drums (Waterloo) but "night ... interrupt[s]" it (Delium) |
| `pursuit_halt_on_enemy_horse_m` | m | 300 | 150-600 | D | an unbroken enemy squadron this near halts foot pursuers (THUC 6.70.3; FORT p. 349) |
| `plunder_stop_p` | probability per man passing a camp or baggage | 0.5 | 0.2-0.8 | D | POLYB 18.27 "the majority hurried to the plunder"; SIB |
| `quarter_share` | fraction of overtaken fugitives taken alive | 16th c. 0.1; 1648-1815 0.5; 1861-65 0.6; 1939-45 0.5 (penetrated) to 0.8 (enveloped) | 0-0.9 | B (Bodart, Livermore, TDI), D for the per-man reading | era/army difference |
| `loser_fight_to_winner_ratio` (a test, not a key) | ratio | 1.0-1.5 | 0.6-2 | D from B | KRENTZ; BERNDT |
| `pursuit_share_of_loser_loss` (a test) | fraction | 0.65 | 0.4-0.8 | D from B | KRENTZ, LIVERMORE, TDI |

Already covered elsewhere: gaits of horse (docs/42 §10 row O5, Cooke: walk 1.68, trot 3.35, gallop
4.47 m/s); the strike against a fleeing man (napoleonic `cavalry.toml`); `surrender_m`
(napoleonic, classical; D); when an attack stops short of rout (docs/42 §6); the rout-start rule
(docs/41 §2, as a request to S1). Nothing here repeats them.

### 23.5 What would test it

- **Drill, "break and run on"** (classical and napoleonic packs): two equal formed bodies, one made
  to break at a set loss; run on 600 s after the break (`[[outcome.end]] run_on_s`, requested in
  docs/41 §2). Read: winner's down and loser's down at the break (ratio, band 0.6-2); loser's
  down added after the break as a share of his total (band 0.4-0.8); the pursuers' distance at
  halt (band: ordered 30-300 m; uncontrolled to the first trigger). Variants: (a) the loser has an
  unbroken squadron in reserve (band: pursuit halted, added loss under 0.2 of the total;
  Syracuse 415); (b) the break at dusk (band: pursuit ends within minutes of dark; Delium); (c)
  the winner has horse (band: added loss at least the fight's; Cannae, Delium).
- **Drill, heavy foot pursue light foot** (classical): band, no catches beyond a javelin's cast
  (Lechaeum), and the pursuers' loss on return greater than on the way out.
- **Maida** (napoleonic, in the repo): Kempt's brigade against the 1st Light: loser's down
  (killed, wounded, taken) ~900 against the winner's ~50 (band 600-1,000 vs 20-100; FORT), the
  pursuit ~1.6 km with no cavalry (band 0.5-2.5 km), and the French 42nd's ~1/3 down before it
  ran (FORT p. 348).
- **Classical ridge scenarios** (docs/41 §2): held out on the ratio and the share, not on Krentz's
  army-wide 14 %.
- **1863** (Little Round Top, docs/38 §12.3): the 15th Alabama's 90 missing of 161 (Oates; docs/42
  §6) as a held-out share of taken in a broken withdrawal (band 0.3-0.6, from the ACW rout row
  and Oates).
- **1944 and later**: TDI's captured share by outcome as a held-out general metric
  (`side_count` surrendered over kwc) on any scenario where the defender is penetrated (band
  0.3-0.6) or enveloped (0.6-0.9).

### Not reached

- Sabin, "The face of Roman battle", *JRS* 90 (2000): JSTOR only; archive.org title and full-text
  search found no copy.
- Goldsworthy, *The Roman Army at War* (1996): no copy found on archive.org (title search).
- Hanson, *The Western Way of War*: lending copy `westernwayofwari00vict`; full-text snippets only
  (above), pages not seen.
- Verbruggen, *The Art of Warfare in Western Europe*: lending copy `artofwarfareinwe0000verb`;
  snippets only, no numbers with pages.
- Hess (*The Rifle Musket in Civil War Combat*, or *Pickett's Charge*) on the limits of pursuit:
  not searched for want of time; not reached.
- Dupuy, *Numbers, Predictions and War* and *Understanding Defeat*: no scan found (archive.org
  title search); TDI 2000 (above) used instead as Dupuy's institute's own data.
- Gneisenau's official report of 18-19 June 1815 (the "last breath of man and horse" text):
  archive.org full-text search found only secondary echoes; Siborne used instead.
- Oman, *Studies in the Napoleonic Wars* ("The Battle of Maida"): lending copy
  `studiesinnapoleo0000unse_b4q8`, not opened; Fortescue used.
- Jena-Auerstedt pursuit (Petre, *Napoleon's Conquest of Prussia*): not tried for want of time.
- Xenophon *Hell.* 4.5.12 (the mora's strength, ~600): not fetched; the 250 dead are given
  without a verified denominator.
- Thucydides 4.101.2 (Delium totals) not read directly; Krentz's reading used.


## 24. The care and evacuation of casualties at company scale and below

Research sub-agent "care" of B5, 2026-12-12, same method; B5 re-found in the archive.org texts Hammond's letter as
quoted by Longmore, the 1861 regulation, Longmore's dhooly-bearer rate and Knapik's carry times. No model result read.

**For the mechanism.** What the model has: docs/42 §5 (what a wound leaves a man able to do; the 30 % walking, 70 %
sitting or lying planning split, M&S p. 44; times to first care: Korea median about 1.5 h, Rapido 5 h 55 min) and
docs/17 §7 (a man who cannot walk crawls to cover or lies still; walking wounded give themselves aid and walk 200 m
back). In the doctrine, buddy aid reaches 5 m (2 m when pinned) and treats for up to 60 s; a medic reaches 80 m and
treats for up to 180 s. Nobody carries a casualty; there are no litter bearers and no aid post. What the sources say:
- **Who goes to a wounded man.** From the 1790s to 1945 every army's orders were the same: the fighting man gives first
  aid only if his duty allows, he does not leave the ranks to carry the wounded, and trained bearers collect them
  (Percy's *brancardiers*, Letterman's ambulance corps 1862-63, the German company *Krankenträger* 1914-18, US aid men
  and litter squads 1942, British regimental stretcher-bearers 1940).
- **What men did.** Where no bearers were organised, unwounded men left the line with the wounded and "seldom return"
  (Hammond 1862); Percy said the soldier "too often" seized the chance; Crimean orders had to forbid it; in siege
  trenches comrades did not wait for the bearers (Wasserfuhr 1857).
- **No study measured the share of unwounded men who leave the line with a casualty.** Marshall cannot be used for it:
  Spiller (1988) found his "systematic collection of data" "appears to have been an invention".
- **Carrying is slow and costs many men.** On firm ground 4 bearers to a litter; a 500-yard carry takes at least 20 min
  for the round trip and a squad makes no more than two trips an hour; in mud and mountains 6-8 bearers, relays every
  300-400 yd, carries of 5-15 hours.

**The answer: a non-walking casualty in the attack is left where he lies, after first aid if a comrade is beside him,
for bearers who come at a lull or after dark. Comrades carry him off only where no bearers are organised, or in a
static position, and the men who take him back are mostly lost to the line. Litter speed depends on the ground and the
number of bearers.**

### 24.1 The engineer's table

| quantity | value (range) | unit | conditions | grade | key |
|---|---|---|---|---|---|
| Orders: unwounded men leave the ranks to help the wounded | forbidden "unless by express permission ... after the action is decided" | — | US Army Regulations 1861 ¶734 | A | USREG |
| Orders: the fighting man's first aid | only "without interfering with his combat duties"; put the man in cover and mark the spot | — | US 1943 | A | FM2111 |
| Who may take wounded to the rear | only medical officers and the ambulance corps | — | Army of the Potomac, GO 85, 24 Aug 1863 ¶12 | A | LETT |
| Share of unwounded men who leave with a casualty | **not measured**; "seldom return"; "as many as six ... assisting one slightly wounded man" | men per casualty | ACW 1862; Russo-Japanese War (a story) | A (claim) / C (story) | LONG, DUNCAN |
| Comrades carry at once when no bearer is at hand | qualitative | — | Sevastopol siege trenches, 1854-55 | B (second-hand) | WASS |
| Aid men per company | 2 (1-3) | men | US 1942 | A | FM810 |
| Company bearers | 4 *Krankenträger* + 1 medical NCO; bandsmen as auxiliaries | men | German infantry company, 1914-18 | B | HOFF |
| Bearers per litter, firm ground | 4 ("fewer being unable, except in very short carries") | men | US 1942 | A | FM810 |
| Bearers per litter, mud or steep ground | 6 (6-8); relays of 18 over 3 miles; 50 bearers in relays on one 9-h carry | men | NZ Division 1916-17; Sicily 1943; Attu 1943 | B | NZ, WILT, JAPAN |
| Loaded round trip, firm ground, 500 yd each way | ≥ 20 min ("under best conditions"); ≤ 2 trips/h sustained | — | US 1942 | A | FM810 |
| Same, as a mean speed | ≤ 0.76 (with loading); ~0.51 sustained | m/s | derived | A (derived) | FM810 |
| Trained bearers, sustained | 2½ mph = 1.12 m/s including halts, for 5-6 h | m/s | Indian dhooly-bearers, 4 men | B | LONG |
| Two-man hand carry, 80 kg, 4.8 km/h | 2.7 ± 1.4 min to fatigue (about 215 m) | min | 11 soldiers, treadmill | A | KNAP |
| Same, with a harness | 14.5-25.4 min | min | same | A | KNAP |
| Litter carry in deep mud | 3,700 yd in 6-7 h with 6 bearers = 0.13-0.16 m/s; 2 miles in 3 h = 0.30 m/s | m/s | Passchendaele, Oct 1917 | B | NZ |
| Mountain carries | 5-7 h (one 9 h); 12-15 h with 6-man squads in relays; up to 12 miles with 14 relay posts | h | Sicily 1943; Mt Pantano 1944; Fondi-Priverno 1944 | B | WILT |
| Relay interval | 300-400 yd (275-365 m); a relay post when the carry is ≥ 1,000 yd | m | Sicily 1943; US 1942 | B / A | WILT, FM810 |
| Bearer endurance | 20-24 h at first, then relieved every 12 h; a long mud carry needs "several hours rest" | h | US 1942; NZ 1917 | A / B | FM810, NZ |
| Aid station behind the line | 300-800 yd (275-730 m); 400-800 yd at Troina | m | US 1942; Sicily 1943 | A / B | FM810, WILT |
| First aid after wounding | "within a few minutes", by an aid man or a fellow soldier | min | Rapido, Jan 1944 | B | WB |
| Wound to aid station | before Larrey: ambulances "never ... in less than twenty-four or thirty-six hours"; Rapido 1944: mean 5 h 55 min; Vietnam: serious cases to hospital in 1-2 h | h | as stated | A / B / B | LARREY, WB, NEEL |
| Walking wounded, ACW planning claim | "fifty per cent ... may possibly escape from the field unaided" | fraction | ACW commentary, about 1912 | C | DUNCAN |
| Effect of aid on willingness to go forward | **not measured**; claims of "marked supportive value" and "universal source of reassurance" | — | 1912; 1949 | C / B | DUNCAN, STOUF |

**Middle values an engineer would start from:** in the attack 0 escorts per casualty; in a static position 1-2; with no
organised bearers 2. First aid after 1-3 min if a comrade is within reach and halted. Litter: 4 bearers on firm ground
at about 1 m/s moving and about 0.5 m/s over a shift; 6 bearers in mud or on slopes at 0.15-0.3 m/s. Aid post about
500 m back.

### 24.2 Sources and quotations

**Keys** (archive.org full texts unless stated; OCR rejoined across line breaks)

- USREG = *Revised Regulations for the Army of the United States* (1861), ¶734, as printed in D. Butterfield, *Camp and
  Outpost Duty for Infantry* (1863) p. 100, https://archive.org/details/101089097.nlm.nih.gov . A.
- LETT = J. Letterman, *Medical Recollections of the Army of the Potomac* (1866), https://archive.org/details/medicalrecollect00lettuoft . A for the orders printed in full; B otherwise.
- LONG = T. Longmore, *A Treatise on the Transport of Sick and Wounded Troops* (1869), https://archive.org/details/treatiseontransp00longuoft . B; quotes A documents (Hammond's 1862 letter, the War Office committee, Percy).
- HERM = Hermant, *Aide-mémoire du médecin militaire* (1876), pp. 214-216, https://archive.org/details/aidemmoiredumde00hermgoog . B; C for the Percy story.
- WASS = A. F. Wasserfuhr, *Beiträge für die Militär-Heilpflege im Kriege und im Frieden* (Erlangen 1857), pp. 250-251, https://archive.org/details/11739353bsb . B (the Sevastopol remark second-hand).
- DUNCAN = L. C. Duncan, *The Medical Department of the United States Army in the Civil War* (about 1912-14), ch. I "Comments", https://archive.org/details/cu31924030749588 . C.
- NAP = W. F. P. Napier, *History of the War in the Peninsula* vol. V pp. 249-250, https://archive.org/details/dli.ministry.02932 . B.
- LARREY = D. J. Larrey, *Memoirs of Military Surgery*, tr. Hall (1814), vol. I p. 23, https://archive.org/details/2561003RX1.nlm.nih.gov . A.
- NZ = A. D. Carbery, *The New Zealand Medical Service in the Great War 1914-1918* (1924), https://archive.org/details/new-zealand-medical-service-in-the-great-war . B.
- HOFF = W. Hoffmann (ed.), *Die deutschen Ärzte im Weltkriege* (1920), p. 261, https://archive.org/details/unknown0000vari_g8z0 . B.
- FM810 = FM 8-10, *Medical Service of Field Units* (1942), https://archive.org/details/FM_8_10_M_F_M_M_S_F_U_1942 . A.
- FM835 = FM 8-35, *Transportation of the Sick and Wounded* (1945), https://archive.org/details/FM_8_35_T_S_W_1945 . A (carries; no speeds).
- FM2111 = FM 21-11, *First Aid for Soldiers* (1943), https://archive.org/details/Fm21-11 ; 1989 ed. https://archive.org/details/fm-21-11-first-aid-for-soldier-1989 . A.
- CTFO = *Corporal to Field Officer*, 4th ed. (1940), ch. I sec. 7 p. 30, https://archive.org/details/CorporalToFieldOfficer . B (a handbook, not an official manual).
- WILT = C. M. Wiltse, *Medical Service in the Mediterranean and Minor Theaters* (1965), https://archive.org/details/DTIC_ADA293126 . B.
- JAPAN = Condon-Rall and Cowdrey, *Medical Service in the War Against Japan* (1998), https://archive.org/details/MedicalServiceInTheWarAgainstJapan . B.
- WB = Beyer (ed.), *Wound Ballistics* (1962), p. 539, https://archive.org/details/DTIC_ADA291697 . B.
- NEEL = S. Neel, *Medical Support of the U.S. Army in Vietnam 1965-1970* (1973), p. 70, https://archive.org/details/DTIC_ADA291701 . B.
- KNAP = J. J. Knapik et al., *Standard and Alternate Methods of Stretcher Carriage*, ARL-TR-1596 (1998), https://archive.org/details/DTIC_ADA339585 . A (a trial report).
- STOUF = S. A. Stouffer et al., *The American Soldier* vol. II (1949), pp. 144-145, https://archive.org/details/studies-in-social-psychology-in-world-war-ii-2-the-american-soldier-combat-and-its-aftermath . B.
- SPILLER = R. J. Spiller, "S.L.A. Marshall and the Ratio of Fire", *RUSI Journal* 133:4 (1988), p. 67. B.

| quantity | value | source with page | quotation | grade |
|---|---|---|---|---|
| ACW regulation | leaving the ranks forbidden | USREG ¶734 (OCR "784"), Butterfield p. 100 | "Soldiers must not be permitted to leave the ranks to strip or rob the dead, nor even to assist the wounded unless by express permission, which is only to be given after the action is decided." | A |
| ACW practice, 1862 | men leave and do not come back | LONG p. 16 (Hammond to the Secretary of War, 21 Aug 1862) | "men under the pretence of carrying them off the field leave the ranks, and seldom return to their proper duties." | A (quoted letter) |
| AoP ambulance corps, 1862 | 2 men and a driver an ambulance; 3 ambulances a regiment | LETT p. 24, SO 147, 2 Aug 1862 | "The privates of the ambulance corps will consist of two men and a driver to each ambulance" | A |
| AoP, 1863 | only the corps may carry the wounded back | LETT p. 170, GO 85 ¶12 | "No person except the proper Medical officers, or the officers, non-commissioned officers, and privates of this corps, will be permitted to take or accompany sick or wounded to the rear, either on the march or upon the field of battle." | A |
| Stretcher men a regiment, 1863 | 6 | LETT p. 117 | "followed by six men from the Ambulance Corps with stretchers." | A |
| British practice, 1867-69 | soldiers carry the wounded | LONG p. 63 (committee report) | "the practice of soldiers leaving the ranks to carry away wounded affects the efficiency of a regiment, and is open to abuses." | A (quoted) |
| Percy's reason for bearers, ~1800 | soldiers use the wounded as a pretext | LONG p. ~111 (Percy, translated) | "men specially destined to carry off the wounded instead of leaving them to the care of soldiers who too often seized this opportunity for leaving the ranks" | B (OCR damaged, words restored) |
| Crimea | orders needed | HERM p. 215 | "on fut forcé de donner des ordres sévères pour empêcher les soldats de quitter les rangs pour porter secours à leurs camarades blessés, à cause des désordres graves auxquels cela donnait lieu." | B |
| Siege trenches | comrades carry at once | WASS p. 251 | "warten die Kameraden eines Verwundeten nicht auf jene Krankenträger, sondern sorgen sogleich selbst für den Schwerverwundeten und tragen ihn sofort zurück" | B |
| Escort numbers | up to 6 (a story) | DUNCAN ch. I | "if aid is not at hand, many able-bodied men will leave the field under the pretext of assisting the wounded. During the recent war as many as six burly Russians were often seen assisting one slightly wounded man to the rear." | C |
| Peninsula, British | no corps of bearers | NAP V pp. 249-250 | "in the British army, the carrying off the wounded, depended, partly upon the casual assistance of a weak waggon train" | B |
| Before Larrey | 24-36 h | LARREY I p. 23 | "they never arrived in less than twenty-four or thirty-six hours, so that most of the wounded died for want of assistance." | A |
| German company, 1914-18 | 4 bearers | HOFF p. 261 | "Jede Kompagnie der Infanterie, Jäger und Schützen verfügte über 4 Krankenträger." | B |
| US doctrine, 1943 | first aid only if duty allows | FM2111 (1943) par. 5, p. 2 | "The combat soldier will administer first aid only when he can do so without interfering with his combat duties." | A |
| Tourniquet, 1943 | loosen every 20-30 min | FM2111 (1943) par. 8e | "It should be loosened every 20 or 30 minutes, and then tightened again after 10 or 15 seconds." | A |
| British, 1940 | a dressing on every man; bearers carry to the RAP | CTFO p. 30 | "Every officer and man carries two identity discs and a first field dressing. All are trained in the use of the first field dressing." / "Regt. Stretcher Bearers do not carry wounded further back than R.A.P." | B |
| US, 1989 | one combat lifesaver a squad | FM2111 (1989), preface | "Normally, each squad, team, or crew will have one member who is a combat lifesaver." | A |
| Litter squad | 4 | FM810 par. 32a, p. 45 | "Litter squads consist ordinarily of four bearers each, fewer being unable, except in very short carries, to withstand the fatigue." | A |
| Litter rate | ≥ 20 min for 500 yd each way | FM810 par. 32c, p. 45 | "a round trip of 500 yards in each direction requiring, under best conditions, at least twenty minutes; and, at such a distance, a squad cannot be expected to maintain an average greater than two trips per hour." | A |
| Aid men | 2 a company | FM810 par. 33b, p. 46 | "The average allotment is two aid men per company or comparable unit" | A |
| Aid station site | 300-800 yd | FM810 par. 31, p. 44 | "from 3[00] to 800 yards in rear of the front line" (OCR prints "3 to 800"; read the page image before use) | A |
| Relay post | at ≥ 1,000 yd | FM810 par. 47 | "If the litter carry is 1,000 yards or more, a litter relay post is established" | A |
| Bearer endurance | 20-24 h, then 12-h reliefs | FM810 par. 47b(8) | "fresh litter bearers can be expected to work the first twenty to twenty-four hours with but little rest. Thereafter they should be relieved and rested every twelve hours." | A |
| Sight of the wounded | cleared quickly | FM810 par. 47 | "it is essential that the wounded be removed from the sight of the combatant troops." | A |
| Abandonment | morale | FM810 par. 11h, p. 12 | "Abandonment of living casualties to the enemy is always destructive of morale even when it is not inhumane." | A |
| Two-man carries | farther than one-man | FM835 sec. I | "Two-man carries are more comfortable for the victim, will enable you to carry him farther" | A |
| Trained bearers | 2½ mph for 5-6 h | LONG p. 181 | "for five or six hours continuously, at the rate of 2½ miles an hour, including halts" | B |
| Somme, Sept 1916 | 6 bearers; 5-h return trip | NZ p. 211 | "six bearers were required to each stretcher, the time taken for the return trip, five hours" | B |
| Passchendaele, Oct 1917 | 3,700 yd in 6-7 h | NZ p. 346 (running head "Sept."; the text is the 12 Oct attack) | "It required six bearers working for six to seven hours to bring one stretcher case the 3,700 yards from the R.A.P.'s to Spree Farm, and when the squad arrived it was so fatigued as to require several hours rest." | B |
| Same | 2 miles in 3 h; relays of 18 | NZ p. 339 | "there was two miles of hand carriage which cost three hours of hard trudging ... consumed four hours and required relays of 18 men to one stretcher." | B |
| Same | bearers needed | NZ p. 352 | "at least 600 fresh bearers are required on each divisional front every 12 hours" | B |
| Sicily, 1943 | relays every 300-400 yd | WILT p. 161 | "Litter squads were stationed at intervals of 300 to 400 yards to relay casualties back to the stations." | B |
| Sicily, 1943 | 5-7 h; carries stopped | WILT p. 162 | "litter carries took from 5 to 7 hours. One patient was carried for 9 hours by 50 bearers in relays." ... "the wounded suffered more from the journey than they would have by waiting." | B |
| Mt Pantano, 1944 | 12-15 h | WILT pp. 240-241 | "Litter carries ran as long as 12 to 15 hours, with 6-man squads working in relays." | B |
| Fondi-Priverno, 1944 | 12 miles | WILT p. 295 | "litter carries were up to twelve miles from the moving front back to Fondi, with as many as fourteen relay posts along a single trail." | B |
| Attu, 1943 | 6-8 bearers | JAPAN pp. 164-166 | "forcing medical officers to augment the squads from the customary four to six or even eight men." | B |
| Two-man hand carry | 2.7 min | KNAP p. ii | "Average (SD) carriage times (in minutes) were 2.7 ±1.4, 14.5 ±8.3, 25.4 ±8.1, and 21.7 ±9.9 with the hand, cross-shoulder, hip-shoulder, and LCE-integrated systems" | A |
| Same, earlier trial | 4 min by hand, 26 min with a harness (82 kg) | KNAP p. 10, citing Rice et al. 1996b | "Two-man carriage times to exhaustion were 4 minutes for hand carriage and 26 minutes with the harness." | as cited, not verified |
| Rapido, 1944 | first aid within minutes | WB p. 539 | "Within a few minutes after they were wounded, men who could not help themselves were given first aid either by a medical aidman or by one of their fellow soldiers." | B |
| Vietnam | 1-2 h to hospital | NEEL p. 70 | "The more seriously wounded usually reached a hospital within 1 to 2 hours after they were injured." | B |
| Aid and morale | reassurance (an attitude) | STOUF pp. 144-145 | "The presence of medical aid men with each combat company was a universal source of reassurance" | B |
| Patrols | bring back their wounded | STOUF p. 144 | "every attempt would be made by a patrol to bring back all its wounded personnel." | B |
| Marshall's data | not usable | SPILLER p. 67 | "The 'systematic collection of data' that made Marshall's ratio of fire so authoritative appears to have been an invention." | B |

### 24.3 What is disputed

1. **Shirking or caring.** Hammond, Letterman, Percy and the 1869 committee saw men who carry the wounded back as
   shirkers who do not return; Wasserfuhr, Stouffer and the Rapido report describe comrades who give aid within minutes
   or carry a man to safety at once. Both are true, under different conditions: shirking where nothing is organised and
   the line is moving, care in a static position or on a patrol. Nobody counted either.
2. **Marshall** (*Men Against Fire*) would be the obvious WWII source; Spiller shows its numbers lack a data trail, so
   none is used. The book was not reached.
3. **Speed: trials against the field.** The treadmill (1.33 m/s) and the dhooly-bearers (1.12 m/s) are moving speeds of
   fresh or trained men; FM 8-10's ≤ 2 round trips an hour of 500 yd includes finding, loading, rests and cover (about
   0.5 m/s). Mud and mountains cut speed to 0.13-0.3 m/s with 6 bearers. Speed should come from the ground and the
   number of bearers, with a separate loading time and rests.
4. **Two bearers or four.** Letterman put 2 men with each ambulance's stretchers; FM 8-10 says 4, with 2 only for very
   short carries; the trials agree (two men carrying 80 kg by hand tire in 2-4 min).
5. **Carry now or wait.** In Sicily long carries were stopped as worse for the wounded than waiting; in WWI bearers
   waited for night. A rule that always carries at once is wrong.
6. **Tourniquet.** 1943: loosen every 20-30 min; later doctrine (TCCC, not reached) says do not loosen in the field.
   This matters for bleeding deaths, not for movement.

### 24.4 The rule, stated generally, with data keys

1. **First aid.** A comrade within reach gives first aid when his task allows (in defence; in the attack only when
   halted in cover), after `buddy_aid_delay_s`. A man who can use his hands gives himself aid first. (The model does
   most of this already.)
2. **Nobody carries in the attack where bearers exist.** The casualty is put in cover, marked and left (1861 regulation;
   FM 21-11 1943; British 1940).
3. **Carrying by comrades** happens where no bearers are organised (French before Percy, British before the 1870s, ACW
   1861-62), in a static position or trench (Wasserfuhr), or on a patrol (Stouffer): each non-walking casualty is
   carried off with probability `care_carry_p` by `care_carry_escorts` men, each of whom comes back to the line with
   probability `care_escort_return_p` within the action.
4. **Bearers** (aid men, stretcher-bearers, the ambulance corps; numbers by era) reach the casualty, treat him and
   carry him to the aid post: `bearers_per_litter` by ground (a squad short of men waits for more); moving speed
   `litter_speed_m_s` by ground; a two-man hand carry rests after `litter_two_man_endurance_s`; relays every
   `litter_relay_m` on long carries; the squad rests after a long carry; under fire, carrying waits for a lull or dark.
5. **The aid post** stands `aid_post_distance_m` behind the line; walking wounded walk there (replacing docs/17's fixed
   200 m).
6. **Morale.** Nothing measured the effect of aid on going forward. Add no term until a source measures one; the sight of
   uncollected wounded is already an input of the existing "sight of casualties" nerve terms.

| key | unit | default | range | grade | note |
|---|---|---|---|---|---|
| `care_carry_p` | probability per non-walking casualty | attack with bearers 0.05; static or trench 0.5; no organised bearers 0.7 | 0-0.9 | D | USREG, LONG, WASS, STOUF (qualitative) |
| `care_carry_escorts` | men | 2 | 1-6 | D | FM835 two-man carries; DUNCAN's 6 is a story |
| `care_escort_return_p` | probability during the action | 0.3 | 0.1-0.7 | D | Hammond: "seldom return" |
| `buddy_aid_delay_s` | s | 120 | 30-300 | D from B | WB "within a few minutes" |
| `aid_men_per_company` | men | before 1792 0; Percy / ACW 1862-65 about 0.6 (6 stretcher men a regiment); German 1914-18 4 + 1 NCO; US 1942 2; 1989 one combat lifesaver a squad | — | A/B | LETT, HOFF, FM810, FM2111 |
| `bearers_per_litter` | men | firm 4; short carry (< 200 m) 2; mud, steep slope or snow 6 | 2-8 | A/B | FM810; NZ; WILT; JAPAN |
| `litter_speed_m_s` | m/s, moving loaded | firm 1.1; mud 0.2; steep slope 0.2 | firm 0.8-1.33; mud 0.13-0.30; slope 0.1-0.3 | A/B, D for slopes | KNAP, LONG; NZ; WILT |
| `litter_load_s` | s to reach, lift and secure | 120 | 60-300 | D | sets FM810's ≥ 20 min a 914 m round trip |
| `litter_sustained_trips_per_h` (a test) | trips | 2 at 457 m each way | ≤ 2 | A | FM810 |
| `litter_two_man_endurance_s` | s, hand carry of 80 kg | 160 | 80-240 | A | KNAP; Rice 1996b as cited |
| `litter_relay_m` | m | 330 | 275-365; a relay post when the carry ≥ 914 m | B/A | WILT; FM810 |
| `bearer_rest_after_carry_s` | s | firm 0; mud or slope carry > 2 km: 10,800 | 0-14,400 | B (qualitative) / D | NZ "several hours rest" |
| `bearer_shift_h` | h | 12 | 12-24 | A | FM810 |
| `aid_post_distance_m` | m | 500 | 275-730 | A/B | FM810; WILT |
| `carry_wait_under_fire` | flag | true | — | B | NZ, WILT |
| `wound_to_aid_post_h` (a test) | h | Napoleonic before 1792 24-36 (to the ambulance); WWI mud 5-7 a carry RAP to ADS; WWII Rapido mean 5.9; Korea median ~1.5 (first care, §5); Vietnam 1-2 (to hospital) | — | A/B | LARREY, NZ, WB, NEEL |

### 24.5 What would test it

- **Drill, "litter carry" (no enemy; 1944 and 1916 packs).** A 4-man squad carries an 80 kg casualty 457 m to the aid
  post and back on firm ground; then 6 bearers on mud and on a steep slope; a 2-man hand carry as a variant. Bands:
  firm ground round trip ≥ 1,200 s and no more than 2 trips an hour over 2 h; mud 0.13-0.30 m/s one way with 6
  bearers; the two-man hand carry stops within 80-240 s.
- **Drill, "man down in the attack" (1944; an 1863 variant).** A section advances; one man is made a non-walking
  casualty at a set time. 1944: first aid starts within 30-300 s only if a comrade is halted in cover within reach;
  ≤ 0.1 unwounded men leave the line per casualty while the attack goes on; the man is collected by an aid man or
  bearers, not by riflemen. 1863 (Army of the Potomac under SO 147): the same, with ambulance-corps stretcher men behind
  the regiment. An 1861-62 variant with no ambulance corps: 1-3 escorts per casualty, most not back within 30 min (D).
- **Drill, "static line" (1916 trench).** A man falls in a fire trench with no bearers near: carried along the trench
  within 5 min by 2 men, who return within 15 min (D).
- **Flers (1916, in the repo)**, from NZ p. 211: stretcher cases need 6 bearers; a return trip from the RAP takes
  hours; no stretcher case reaches the dressing station within a scenario shorter than about 2 h unless the carry is
  under about 1 km.
- **A Rapido-like 1944 river attack** (held out, not built): mean time to the aid station 4-8 h for men wounded beyond
  the river; first aid within minutes.
- **Rorke's Drift (1879, in the repo), qualitative:** moving non-walking patients ties up 2 men per patient, who cannot
  fire while carrying.
- **La Haye Sainte (docs/43 §16):** no evacuation; lightly wounded men fight on; wounded left in the house are lost
  with it.

### Not reached

- Marshall, *Men Against Fire* (lending only); Chambers 2003 on fire ratios.
- Hess on ACW men leaving the line with the wounded; the *Official Records* passages on it (not searched).
- Beebe and DeBakey (1952), time-lag tables (the PDF host refused the request; no archive.org copy found).
- Macpherson, *Medical Services General History* (British official, WWI); Butler (Australian official) on bearers.
- H.Dv. 21 / *Kriegs-Sanitätsordnung* (1907); the Wehrmacht's company bearers.
- The French Règlement of 1791/1792 on the wounded and the ranks; Wellington's General Orders on bandsmen.
- British *Infantry Training* (1914, 1937) on falling out for the wounded; a memoir (Lynch, *Somme Mud*: "orders are that
  no man is to fall out to attend the wounded", archive.org snippet only, D).
- FM 8-35 (1945, 1941) give carries but no speeds or distances.
- Korea: Cowdrey, *The Medics' War*; Falklands 1982 (not searched).
- First-field-dressing issue dates by army, apart from the 1876 French doubt (HERM p. 216), the British 1940 issue and
  the US 1943 packet; Rice et al. (1996a, b, USARIEM), only as cited by KNAP.


## 25. Ammunition in action: carried, spent, resupplied

**For the mechanism.** Packs can already give a man or a weapon a count of rounds (`rounds_carried`, `ammo`, `rounds_total`, `ready_rounds`, `crew_ammo_share` in data/eras). Earlier sheets give single figures. docs/42 §12 has the British 1879 load of 70 rounds a man, a reserve box of 600 rounds (~78 lb), 25-30 rounds a man for the French at Metz, St Privat at 90 a man and then a retirement "purely for want of ammunition", the Zulu-war expenditures and Kambula. docs/42 §11 has 60-72 arrows an archer. docs/42 §20 has the Tobruk posts held "until their ammunition was exhausted". docs/43 §1 covers Rorke's Drift (supply at the wall), §5 Goose Green (the mortars run dry; the 2IC brings ammunition about 1 h after Jones fell), §6 Long Tan (60 rounds on the rifleman; the helicopter drop at 18:00) and §9 Snipe.

What the sources add:
- (a) First-line loads have stayed within about 60-150 rifle rounds a man for 200 years. Behind each man the reserve held by his own unit is about the same again, and higher echelons hold as much once more.
- (b) In an open fight a man fires far less than he carries: 6-50 rounds in an ACW battle, about 20 at Vitoria. A defence pressed at close range for hours runs through the whole load and more: 60-160 rounds a man at Gettysburg, and the Korean basic load lasted "2 and 8 hours". The night rate is 2-4 times the day rate.
- (c) Every manual from 1911 on says the same three things. Ammunition goes forward and men do not go back for it. Carriers who come forward stay in the line. Men take the cartridges of the dead and wounded.
- (d) Where a post was lost or a line nearly broke for want of ammunition, the source names a resupply that failed, not a shortage of stocks. At La Haye Sainte there was one rifle-ammunition cart for two battalions, and it went into a ditch. The Glosters' ammunition was left in the valley.

**The answer: ammunition should be a count per man and per weapon, spent per shot. It is refilled from three places: casualties within reach, carriers who come forward from a company or battalion reserve after a delay, and nothing beyond that inside the time of one small action. Fire slackens and men stop holding when the count falls to a few rounds a man. The rule belongs at post and company scale. Clark (docs/42 §6) found ammunition "did not play a major role" in battalion breakpoints.**

### 25.1 The engineer's table

| quantity | value (range) | unit | conditions | grade | key |
|---|---|---|---|---|---|
| Rounds on the man, French line infantry | 50 cartridges + 3 flints | rounds | 1800-1815 | C | UNIF |
| Rounds on the man, ACW | 40 in the box + 20 in the pockets = 60 | rounds | 1861-65; "60 rounds per man" stated in several Gettysburg reports | A | MANN, OR27 |
| Rounds on the man, German infantry | 120 (+72 in company wagons, 130 in corps columns = 322) | rounds/rifle | c. 1905 | A/B | BRON |
| Same, issued at mobilization | 150 | rounds | 1st Jäger Bn, Aug 1914 | B (quoting A) | OH14 |
| Rounds per British infantry rifle | 120 on the soldier; 100 regimental reserve; 80 bde amm. col.; 50 div. amm. col. = 350 with field units; 550 in the field | rounds/rifle | 1914 | A | FSPB |
| Rounds per British infantry MG | 3,500 with the gun; 8,000 regt reserve; 5,000 + 5,000 columns = 21,500 with field units; 41,500 in the field | rounds/gun | 1914 (my reading of a garbled OCR table; the sums check) | A | FSPB |
| German MG, all echelons | 14,550 | rounds/gun | c. 1905 | A/B | BRON |
| Carrier capacities | SAA cart 16,000; limbered GS wagon 16,000; GS wagon 40,000; pack animal 2,000; 3-ton lorry 80,000 | rounds | 1914 | A | FSPB |
| Held-back reserve on the man | 30 (right pocket of the belt; bandoleers spent first) | rounds | US 1911 | A | IDR |
| German rifleman | 60 (two pouches); one pouch for men "not expected to use a great deal" | rounds | 1939-45 | A/B | TME |
| US M1 rifleman | 80 belt + 48 bandoleer | rounds | 1942-45 | C | ROTT |
| US M1 rifleman, "natural load" | 94-120 | rounds | Korea 1950-51 | B | ORO13 |
| US company weapons, Korea | MG 3-4 boxes a gun; 60 mm 50-100 rounds a tube; bazooka ~10; 57 mm RCL 10-20; BAR 4-8 magazines; ≤2 grenades a man | per weapon | Korea, going into the attack | B | ORO13 |
| Rounds fired per man in a battle (open battle) | ~20 (Vitoria); 6 to ~50 (ACW; 35 Perryville, 40 Stones River) | rounds/man | whole battle | B (as cited) | MUIR, HESS |
| Rounds fired per man, close defence under pressure | 60 to 160 | rounds/man | Gettysburg, regiments with resupply | A | OR27 |
| Rounds fired before falling back, a regiment in a fire fight | ~25 average | rounds/man | 4th Maine, 2 July 1863 | A | OR27 |
| How long the company basic load lasts | 2-8 (night, veteran company: 6-8) | h | Korea, heavy close pressure | B | ORO13 |
| Night expenditure : day | 2-4 | ratio | same | B | ORO13 |
| Strong thrusts per night attack | ~3 (1-7) | count | same | B | ORO13 |
| Time to go back, refill and return | 45 | min | a regiment relieved in line, Culp's Hill | A | OR27 |
| Request to arrival, airdrop | 6 | h | Kapyong, Apr 1951 | B | EBB |
| Request to arrival, battalion 2IC | ~1 | h | Goose Green | B/C | docs/43 §5 |
| Rounds left when fire slackened and the post was given up | 3-4 a man | rounds | La Haye Sainte, KGL rifles | A | BAR |
| Field-gun expenditure, 3-day battle | >100 a gun of 270 carried | rounds/gun | Army of the Potomac, Gettysburg | A | OR27 (Hunt) |

**Middle values an engineer would start from:**
- About 100 rifle rounds on a man after 1870, 60 in the ACW, 50 for a Napoleonic musketeer.
- A unit reserve equal to the man's load.
- Spending about 1/4 to 1/2 of the load in an open fight. A close-pressed defence spends all of it in 1-3 hours of fighting by day, faster by night.
- A resupply from the battalion that takes 45-60 min, and a resupply from outside that takes hours.

### 25.2 Sources and quotations

**Keys**

- BAR = G. Baring, narrative of La Haye Sainte (Hannoversches Militärisches Journal 1831), tr. in N. L. Beamish, *History of the King's German Legion* vol. II (1837), appendix pp. 456-459, https://archive.org/download/historykingsger00beamgoog/historykingsger00beamgoog_djvu.txt . A (participant, the commander; translation).
- BEAM = the same volume, Beamish's narrative p. 373. B.
- SIB = W. Siborne, *The Waterloo Campaign* (4th ed.), pp. 476-477 and footnote, https://archive.org/download/waterloocampaign00sibouoft/waterloocampaign00sibouoft_djvu.txt . B.
- WL = H. T. Siborne (ed.), *Waterloo Letters* (1891), pp. 19-20 (Sir Horace Seymour), https://archive.org/details/in.ernet.dli.2015.279259 . A (participant letter, written years later).
- MUIR = R. Muir, *Tactics and the Experience of Battle in the Age of Napoleon* (1998), citing Hughes, *Firepower* (1974), https://archive.org/details/tacticsexperienc0000muir . B. Search snippet only, page not seen.
- UNIF = *L'Uniforme et les armes des soldats du Premier Empire* t. 1, snippet, https://archive.org/details/l-uniforme-et-les-armes-des-soldats-du-premier-empire-tome-1 . C, page not seen.
- OR27 = *War of the Rebellion: Official Records*, ser. I vol. 27 pt 1 (1889), https://archive.org/download/warofrebellion271unit/warofrebellion271unit_djvu.txt . A (reports written days after the battle). Pages: Hunt 241; Doubleday 249; Wister 333; Dana 336; Sawyer 510; Trepp 517; Barnes 603; Rice 617-618; Chamberlain 624-625; Rickards 852; Walker 855.
- MANN = *Colonel Mann's Infantry and Cavalry Accoutrements* (1864), p. 12, https://archive.org/download/colonelmannsinf00manngoog/colonelmannsinf00manngoog_djvu.txt . A for the box size. C for his loss claim (he was selling a new box).
- HESS = E. J. Hess, *The Rifle Musket in Civil War Combat* (2008), https://archive.org/details/riflemusketinciv0000hess . B. Snippets only, pages not seen.
- BRON = P. Bronsart von Schellendorff, *The Duties of the General Staff* (4th ed., War Office tr. 1905), ch. II p. 273, https://archive.org/download/dutiesofgenerals00bron/dutiesofgenerals00bron_djvu.txt . A/B.
- FSPB = *Field Service Pocket Book 1914*, tables 13-14 pp. 162-163 and sec. 33 pp. 164-165, https://archive.org/details/b28998558 . A.
- OH14 = J. E. Edmonds, *Military Operations France and Belgium 1914* vol. I (3rd ed. 1933), p. 55 fn and p. 400, https://archive.org/download/3edmilitaryopera01edmouoft/3edmilitaryopera01edmouoft_djvu.txt . B.
- IDR = *Infantry Drill Regulations, US Army, 1911* (corr. to Nov 1913), paras 547-553, pp. 124-125, https://archive.org/download/infantrydrillreg00unit/infantrydrillreg00unit_djvu.txt . A.
- FM49 = FM 7-10 *Rifle Company, Infantry Regiment* (1949), para 48 pp. 41-42 and para 357 pp. 348-350, https://archive.org/details/FM7_10_1949 . A. The 1942/44 editions were not reached.
- TME = TM-E 30-451 *Handbook on German Military Forces* (15 Mar 1945), personal equipment section (page not found in the text file), https://archive.org/details/TME-30-4511945 . A/B.
- ROTT = G. Rottman, *US Army in World War II* / *WWII US Army Combat Equipment* (Osprey), snippet, https://archive.org/details/isbn_1841764418 . C.
- ORO13 = S. L. A. Marshall, *Commentary on Infantry Operations and Weapons Usage in Korea, Winter 1950-51*, ORO-R-13 (1951), pp. 9-12 and ch. V "The Natural Load", https://archive.org/details/commentary_on_infantry_weapons_korea_1950_51 . B: interviews after action; see 25.3.
- SLOAD = Marshall, *The Soldier's Load and the Mobility of a Nation* (1950), https://archive.org/details/soldiersload0000slam . Lending copy, snippet only. C.
- SPILLER = R. J. Spiller, "S.L.A. Marshall and the Ratio of Fire", *RUSI Journal* 133:4 (1988) p. 68, https://archive.org/details/pdfy-zueukhIJDa6woF9R . B.
- EBB = B. C. Mossman, *Ebb and Flow* (CMH 1990), pp. 407, 411, https://archive.org/download/DTIC_ADA232745/DTIC_ADA232745_djvu.txt . B.

| quantity | value | source with page | quotation | grade |
|---|---|---|---|---|
| La Haye Sainte, first state | > half spent after two attacks | BAR p. 456 | "my greatest anxiety was respecting the ammunition, which, I found, in consequence of the continued fire, had been reduced more than one half. I immediately sent an officer back with this account, and requested ammunition, which was promised." | A |
| requests, timing | ~1 h, then +0.5 h, then more; none arrived | BAR pp. 456-457 | "About an hour had thus passed when I discovered the enemy's columns again advancing on the farm; I sent another officer back ... and repeated the request for ammunition." / "after half an hour more of uninterrupted fighting, I sent off an officer with the same request." | A |
| rounds left | 3-4 a man | BAR p. 458 | "on counting the cartridges, I found that, on an average, there was not more than from three to four each!" | A |
| fire slackens; the post is given up | — | BAR p. 459 | "Our fire gradually diminished, and in the same proportion did our perplexity increase; already I heard many voices calling out for ammunition, adding:—"We will readily stand by you, but we must have the means of defending ourselves!"" | A |
| wrong calibre | rifles could not use musket rounds | BAR p. 458 fn (editor of the Hanoverian journal) | "the battalion were armed with rifles, and, therefore, could not make use of the ordinary infantry ammunition." | A/B |
| why none came | one cart, ditched | SIB p. 476 fn | "there existed only one cart with rifle ammunition for the two Light Battalions of the King's German Legion; and that this cart was involved in the precipitate retreat of a great part of the baggage, &c., and thrown into a ditch." | B |
| battalion leaves the field | — | BEAM p. 373 | "they had been obliged to leave the field from the want of ammunition!" | B |
| Hougoumont, a cart got through | — | WL pp. 19-20 | "I fell in with a private of the Waggon Train in charge of a tumbril on the crest of the position. I merely pointed out to him where he was wanted, when he gallantly started his horses, and drove straight down the hill to the Farm, to the gate of which I saw him arrive." | A |
| Vitoria, rounds a man | ~20 | MUIR (snippet; after Hughes) | "about twenty rounds per man, or a full sixty rounds to one third of the" [infantry; rest of the line not seen] | B (as cited, not verified) |
| ACW box | 40 + 20 | MANN p. 12 | "contains but forty rounds. The extra twenty must be carried in the pockets, and is almost invariably wasted." | A / C (the "wasted" claim) |
| ACW range per battle | 6 to ~50; 59th Ill. up to 80 | HESS (snippet) | "it ranged from six rounds per man to nearly fifty. But the Fifty-ninth Illinois fired up to eighty rounds per man"; "Cheatham's Division fired thirty-five rounds per man at Perryville, while Hardee's Corps fired forty" | B (as cited, not verified) |
| 60 a man spent and renewed | 60 | OR27 p. 333 (Wister, quoting a subordinate's report) | "The supply of ammunition, 60 rounds per man, becoming exhausted, was here renewed." | A |
| average before falling back | 25 | OR27 p. 510 (Sawyer, 4th Maine) | "the men expending on an average 25 rounds before falling back." | A |
| rotation and refill time | 60 rounds; 45 min | OR27 p. 852 (Rickards, 29th Pa.) | "My regiment, having fired their 60 rounds of ammunition, was relieved by the One hundred and eleventh Pennsylvania Volunteers, and moved to the field to replenish. After an absence of forty-five minutes, I returned" | A |
| long defence with rotation | 160 a man | OR27 p. 855 (Walker, 111th Pa.) | "We expended 160 rounds to the man." | A |
| state found on checking | ~5 a man | OR27 p. 517 (Trepp, 1st USSS) | "I found that we had not more than about 5 rounds per man." | A |
| from casualties | — | OR27 p. 249 (Doubleday) | "When out of ammunition, their boxes were replenished from those of their killed or wounded comrades." | A |
| 20th Maine, from casualties, then out | — | OR27 p. 603 (Barnes) | "Their ammunition was exhausted; they replenished it from the cartridge-boxes of the men lying around them, whether friends or foes, but even this resource soon failed them" | A |
| same, the colonel | — | OR27 p. 624 (Chamberlain) | "The intervals of the struggle were seized to remove our wounded ... to gather ammunition from the cartridge-boxes of disabled friend or foe on the field"; "My ammunition was soon exhausted. My men were firing their last shot and getting ready to "club" their muskets." | A |
| brigade resupply by messengers | "promptly", no time given | OR27 pp. 617-618 (Rice) | "Colonel Chamberlain and other officers immediately informed me that their commands were out of ammunition." / "I sent four of them, one after another, with orders for ammunition. The ammunition came promptly, was distributed at once, and the fight went on." | A |
| artillery | 32,781 rounds; >100 a gun; 270 carried | OR27 p. 241 (Hunt) | "The expenditure of ammunition in the three days amounted to 32,781 rounds, averaging over 100 rounds per gun." / "The supply carried with the army being 270 rounds per gun, left sufficient to fill the ammunition chests and enable the army to fight another battle." | A |
| German c. 1905 | 120 / 72 / 130 | BRON p. 273 | "for every rifle in the Infantry and Rifle Battalions (reckoning 800 rifles per battalion) 120 rounds are carried on the man, 72 in the Company ammunition wagons, 130 in the four Infantry Ammunition Columns of the Army Corps ; a total of 322 rounds per rifle. 14,550 rounds are carried for each machine gun." | A/B |
| German 1914, issued | 150 | OH14 p. 55 fn (quoting *Im Yorckschen Geist*) | "Every man received 150 rounds of ammunition." | B |
| British 1914 doctrine | never go back | FSPB sec. 33 p. 164 | "A fundamental principle of this system is that troops in action should never have to go back to fetch ammunition. It is the business of the troops in rear to send it forward." | A |
| distances of reserves | refilling points ~2 miles behind bde cols; bde cols ~1 mile behind battery wagon lines | FSPB sec. 33 p. 165 | "should usually be about two miles in rear of brigade ammunition columns"; "about a mile in rear of the battery wagon lines" | A |
| US 1911 | casualties; hold 30 rounds; carriers stay | IDR paras 550-552, pp. 124-125 | "In the firing line the ammunition of the dead and wounded should be secured whenever practicable." / "Thirty rounds in the right pocket section of the belt will be held as a reserve, to be expended only when ordered by an officer." / "Men will never be sent back from the firing line for ammunition. Men sent forward with ammunition remain with the firing line." | A |
| US 1949, squad | casualties | FM49 para 48 p. 41 | "he sees that his squad collects ammunition from casualties." | A |
| US 1949, company point | supply sergeant; hand carry | FM49 para 357b, e, pp. 349-350 | "each rifle company establishes a company ammunition supply point as close to the forward elements as enemy fire, defilade, and vehicular routes permit"; "When conditions prohibit the movement of weapons carriers forward of the company supply point, the ammunition is distributed by hand carry from that point." | A |
| German WWII | 60 | TME | "Normally two pouches are worn, one on each side of the belt buckle, allowing the rifleman to carry 60 rounds of ammunition." | A/B |
| Korea natural load | 94-120 M1 | ORO13 ch. V | "For men with carbines, the natural load was four clips; for men with M1s, between 94 and 120 rounds." | B |
| Korea duration | 2-8 h; night 2-4x | ORO13 p. 10 | "The answer is anywhere between 2 and 8 hours"; "the rate of ammunition expenditure in night engagement will be from two to four times as rapid as during daylight fighting" | B |
| Korea, automatic weapons first | — | ORO13 pp. 9, 12 | "In perimeter defense, the time almost invariably comes when the automatic weapons run short of ammunition, with the local issue still to be decided."; "when the BARs and machine guns fire excessively and exhaust ammunition supply in the early stages of the fight, the position becomes bankrupt." | B |
| Omaha | "as many as 15" | SLOAD (snippet) | "number of riflemen had expended as many as 15 rounds on the first day" (context not seen) | C |
| Kapyong airdrop | 6 h | EBB p. 407 | "C-119s from Japan delivered the supplies six hours later. By that time, however, the Chinese fire had begun to diminish" | B |
| Glosters, reserve abandoned | — | EBB p. 411 | "the valley, where much of the battalion's ammunition, food, and other supplies lay abandoned after the hasty evacuation of the headquarters site" | B |
| Aisne 1914 | — | OH14 p. 400 | "with more than half of the men down and with ammunition failing, the Highlanders gradually dribbled back" | B |

### 25.3 What is disputed

- **Marshall's numbers.** Spiller (p. 68) found that his "68 surviving field notebooks show no signs of statistical compilations" and that his "systematic collection of data" "appears to have been an invention". That doubt is about the ratio of men who fired. The Korean loads and the durations in ORO-R-13 are his estimates from interviews: use them as bands (B), not as measured values. The Omaha snippet is C until the page is read.
- **The British 1914 load.** The FSPB gives "120" rounds on the soldier. The 1908 web equipment is commonly said to hold 150 (C, not verified). Either may hold: the table may count only what is issued, and men may have carried extra.
- **Losses as against firing.** Mann (1864) says half the ammunition issued was lost from poor boxes. Rundgren says the same of Rorke's Drift (docs/42 §12). Rounds "expended" in reports include rounds dropped and lost. Treat expenditure as an upper bound on rounds fired.
- **Gettysburg expenditures** come from regiments that were relieved and refilled (Culp's Hill). 160 rounds a man is a long fight with a rotation, not one load.
- **La Haye Sainte.** Siborne doubts that the road was cut, and blames the single cart. The KGL rifles' calibre is the agreed cause.
- **Isandlwana** stays unsettled (docs/42 §12). **Spion Kop, Le Cateau, Arnhem bridge and Chosin were not reached** (see below).
- **Vitoria's ~20 a man** is Hughes's figure seen through Muir. The total number of cartridges was not seen.

### 25.4 The rule, stated generally, with data keys

1. **Count.** Each man and each weapon carries a count of rounds, set by era and role. A shot spends one round. A burst spends its length.
2. **Held reserve.** In eras where doctrine says so (US 1911: 30 rounds), the last rounds are held unless an officer releases them. They are spent freely in the final crisis.
3. **Casualties.** A man within reach of a down friend, or of a down enemy with a compatible calibre, takes his rounds in a lull. Chamberlain did this "in the intervals of the struggle". Different calibres cannot be shared (KGL rifles).
4. **Carriers.** A request goes back by runner or radio. After a delay, carriers come forward from the reserve, hand over the rounds and stay in the line. Men in the line never go back to fetch ammunition, except when a body is relieved as a whole to refill (Culp's Hill). If the reserve is cut off or lost, nothing comes.
5. **Rate by circumstance.** A man fires at what he sees. In close defence at night the rate rises 2-4 times. Automatic weapons run dry first.
6. **Slackening.** When a body's average count falls below a threshold, its fire thins. Its men ask to fall back, and the body's will to hold drops sharply. With no rounds, the body charges with the bayonet (20th Maine), surrenders (Tobruk S7), or gives the post up (La Haye Sainte).

| key | unit | default | range | grade | note |
|---|---|---|---|---|---|
| `rounds_carried` (exists) | rounds | napoleonic 50; 1863 60; 1879 70; 1914 120 (GB), 150 (DE); 1944 60 (DE), 128 (US M1); 1951 US 100; 1966 AUS 60 | 40-250 | A/B/C | UNIF, MANN, §12, FSPB, OH14, TME, ROTT, ORO13, docs/43 §6 |
| `mg_rounds_with_gun` | rounds | 1914: 3,500; 1951: 3-4 boxes | 750-3,500 | A/B | FSPB; ORO13 |
| `reserve_rounds_per_rifle` | rounds | 1914 GB 100 (regt); DE 72 (coy wagons) | 50-150 | A | FSPB, BRON |
| `reserve_held_rounds` | rounds | 0; 30 for US 1911 | 0-30 | A | IDR |
| `carrier_capacity` | rounds | pack animal 2,000; SAA cart 16,000; man ~1,000 (D) | — | A / D | FSPB; man-load not sourced |
| `redistribute_from_casualties` | bool | true | — | A | IDR, FM49, OR27 |
| `redistribute_time_s` | s per casualty | 30 | 10-60 | D | none measured |
| `resupply_delay_s` (battalion, in contact) | s | 2,700 | 1,800-3,600 | A/B | Culp's Hill 45 min; Goose Green ~1 h |
| `resupply_delay_s` (from outside: air, brigade) | s | 21,600 | 10,800-36,000 | B | Kapyong 6 h; Long Tan drop |
| `resupply_fails_p` (cut off or mismatched calibre) | probability | 0.3 | 0-1 | D | La Haye Sainte, Glosters; set by the scenario where known |
| `night_expenditure_mult` | ratio | 3 | 2-4 | B | ORO13 |
| `fire_slackens_below_rounds` | rounds/man (mean) | 5 | 3-10 | A (one case) / D | BAR 3-4; Trepp 5; Chamberlain "last shot" |
| `out_of_ammo_hold_penalty` | weight toward giving up | 0.8 | 0.5-1.0 | B | same as `w_weapons_silenced` (docs/42 §20) |
| `rounds_per_man_battle` (a test, not a key) | rounds | open battle 20; close defence 60+ | 6-160 | A/B | MUIR, HESS, OR27, §12 |
| `basic_load_duration_h` (a test) | h | 4 | 2-8 | B | ORO13 |

### 25.5 What would test it

- **Drill, "hold with what you carry"** (no enemy). A section with its era load fires at pop-up targets that come in waves, with a reserve 300 m behind and carriers on call. Read: time to the section's mean count falling below `fire_slackens_below_rounds`. Band: 1-3 h by day and a third to a half of that by night (ORO13). Also read the time from a request to carriers in the line. Band: 30-60 min within the battalion. The number of men who go back for ammunition should be 0 (IDR). Variant: the reserve is the wrong calibre. Band: no refill (BAR).
- **Drill, "lull and gather"**: a body with casualties among its own men and the enemy's, with compatible calibres. Band: rounds recovered between attacks, so that the body fires on after its load (OR27 p. 624).
- **La Haye Sainte** (napoleonic): ~400 KGL rifles, then the Nassauers. Band: after two attacks about half the rounds are left. Three requests go back and nothing arrives. At 3-4 rounds a man fire slackens and the post is given up (BAR, SIB).
- **Little Round Top** (1863, in the repo, held-out bands): the 20th Maine refills from casualties between attacks, is out by the last assault, then charges. Also the 4th Maine's ~25 rounds a man before falling back.
- **Culp's Hill** (1863): regiments relieved in turn and refilled in ~45 min; 60-160 rounds a man over the morning.
- **Goose Green and Long Tan** (docs/43 §5, §6): the mortars run dry; resupply about 1 h later by the 2IC; the helicopter drop at 18:00.
- **A Korean perimeter** (if built): automatic weapons dry first, then the M1s decide; the basic load lasts 6-8 h by night for a veteran company.

### Not reached

- Hughes, *Firepower* (1974) and Nosworthy: only Muir's snippet citing Hughes was seen. Total Allied cartridges at Vitoria and Waterloo not seen.
- Marshall, *Men Against Fire* and *The Soldier's Load* (lending copies): snippets only.
- FM 7-10 of 1942/1944; FM 23-55; *Infantry Training* 1937; H.Dv. 130/2a: not found as text. The 1949 FM 7-10 was used instead. The German WWII rifle-company bulletin (MIS 15, 1942) is in Fraktur OCR and could not be read.
- ORO studies of Korean ammunition expenditure by unit and day (beyond ORO-R-13): not found. DTIC AD0000346 (Hall, ORO 1952) deals with hits, not loads.
- Mons and Le Cateau rounds a man a day in the Official History: no figure found in OH 1914 vol. I.
- Spion Kop; Arnhem bridge (Frost); Imjin, the Glosters' final ammunition state (Farrar-Hockley); Chosin (Appleman): not searched for want of time.
- Isandlwana boxes: as in docs/42 §12, not settled.


## 26. Engineers' tasks as times and rates

**For the mechanism** (docs/20 §4-§6: wire cutters "rate 1" D; Bangalore M1A1 place 40 s, fuse 15 s D, gap 3.5 m; SCR-625 0.04 m/s with a 1.5 m lane, lift 60 s D; probe 0.02 m/s with a 0.9 m lane, lift 60 s D; docs/42 §16 digging 20-30 cu ft/h, foxhole 1½ man-hours, Beach 1907 lying trench and 1 cu yd/h; §17 a loophole 15 man-minutes). The sources give five things.

(a) **Digging falls off with the hours.** One table of the time gives cumulative output for each of eight hours in three soils (FM 5-35, 1941). A man's second and later hours give about half his first. Night work is two-thirds as effective in the 1941 table (+50 % labour in the 1962 one). Hard soil gives about 0.65 of average and light soil about 1.3. With the small individual tool, a hole takes about 1.5 times as long as with full-size tools (FM 21-45, 1942; it agrees with Beach 1907).

(b) **Mine laying by a platoon costs ~770-1,000 man-seconds per mine**, all parties together. The figure is the same in 1943 and 1962.

(c) **Lane clearing by hand is slow.** A probed footpath costs 16-22 man-hours per 100 m, about 5 m² per man-hour for the whole party. The model's one-man probe (65 m²/h) and detector (216 m²/h) are 7-20 times faster than doctrine. The model's figures are an operator's sweep speed; doctrine's are a party's.

(d) **Breaching walls and wire by charge goes by one law across three armies.** The charge grows with the cube of the breaching radius for a concentrated charge (US P = R³KC; German L = W³·c·d). A line charge grows with the square (German L = W²·c·d per metre). About 3 kg per metre of line charge clears a 3-5 m lane in wire (German 1936; US expedient Bangalore 1959). Placing a ready charge takes minutes (German: 5 min, 3 men). Making it takes far longer (1½ h for a group).

(e) **Expedient crossings take minutes for a squad and an hour for a platoon-sized bridge.** A one-man float of a wagon sheet takes 2 men 20 min. A board mat takes 4 men 10 min per metre. A kapok footbridge takes 30 men 35 min to assemble and 90 men 20-40 min to shove across. An M1935 footbridge (432 ft) takes 43 men 1 h.

No source reached gives a **hand wire-cutting rate**, a **time per hedgerow gap**, or a **time to lift one mine**. Those keys stay D.

### 26.1 The engineer's table

Metric conversions are mine (1 cu ft = 0.0283 m³; 1 lb = 0.454 kg; 1 ft = 0.305 m). "Replaces" names the docs/20 or docs/42 value a row replaces or checks.

| quantity | value (range) | unit | conditions | grade | key | replaces |
|---|---|---|---|---|---|---|
| Digging, cumulative, hard soil | 15, 24, 32, 40, 47, 54, 61, 67 | cu ft per man after 1…8 h | day, single relief, pioneer (full-size) tools, 10 min rest per hour after the first; "all must be loosened with pick" | A | FM535-41 | new (fatigue) |
| same, average soil | 23, 37, 49, 60, 71, 81, 91, 100 | cu ft | "a pick for each shovel" | A | FM535-41 | checks §16's 20-30 cu ft/h (holds for the 1st hour only) |
| same, light soil | 30, 50, 66, 80, 94, 108, 121, 133 | cu ft | "little or no picking" | A | FM535-41 | new |
| Hourly output, hour 1 → hour 8 (average soil) | 0.65 → 0.25 (23 → 9 cu ft) | m³/h | derived from the row above | A (derived) | FM535-41 | new |
| Night factor, digging and clearing | 0.67 of day output (1941); +50 % labour (1962) | factor | night | A | FM535-41; FM534-62 | new |
| Soil factor vs average, first hour | hard 0.65, light 1.3 | factor | | A (derived) | FM535-41 | new |
| Small-tool factor | ~0.67 (foxhole 1 h with standard tools, ~1½ h with individual tools) | factor | average soil, standing foxhole | A | FM2145-42 | checks Beach 1907's 15 vs 20-25 min |
| Skirmisher's trench, lying down, individual tools | fair protection ~10 min; finished < 1 h | min | under small-arms fire, average soil | A | FM2145-42 | new |
| German use of natural cover (ditch, field bank) | 0.30 m³ in 20-30 min | per man | 1936, one rifleman | A | PDAW-36 | new |
| German kneeling rifle pit | 0.70 m³ in 1 h | 1 man | 1936; prone hollow 0.50 m³, "according to the tactical situation" | A | PDAW-36 | new |
| 1962 US task table | crawl trench 0.5 m³/m, 3 men ¼ h; standard trench 1.5 m³/m, 3 men ⅔ h; prone emplacement 0.7 m³, 1 man 1 h; 1-man foxhole 1 m³, 1 man 2 h; 2-man foxhole 1.8 m³, 2 men 1½ h | | average unfrozen soil, day | A (1962) | FM534-62 T.23 | new; the foxhole is slower than 1944's 1½ man-h |
| Weapon pits 1962 | M14 foxhole 1 m³ 2 man-h; LMG horseshoe 3.5 m³ 7 man-h; 81 mm pit 3 m³ 6 man-h; 106 mm RR pit 11 m³ 30 man-h | | medium soil, day | A (1962) | FM534-62 T.24 | checks §16 (1944 values alike) |
| Earthwork, 1862, a day's task | untrained 6 cu yd (4.6 m³); with a relay 4-5 cu yd; expert 8-10 cu yd at task-work | per man per day | ordinary soil, thrown ≤ 6 ft; length of day not stated | A | MAHAN-62 | new (period) |
| Clearing a field of fire | medium (undergrowth, trees < 12 in) 5; light (small brush) 2.5 | man-h per 100 m² | day; night +50 % | A (1962) | FM534-62 T.22 | new (hand gap in brush) |
| Mine laying, platoon, deliberate belt | 1st hour 2 sections (~100 yd, ~144 mines), then 2½ sections (~180 mines) per hour | per platoon (~38-40 men) | 1.5 mines per yd of front; standard 48-yd section | A | FM531-43 | new |
| same, per man | ~1,000 s (1st h), ~800 s (later) | man-s per mine | derived; covers siting, laying, burying, marking, recording | A (derived) | FM531-43 | new key `mine_lay_man_s` |
| Mine laying, 1962 | 1,071 mines / 230 man-h; 1,989 / 415; 2,127 / 445; 2,264 / 445 per 100 m of front | | defensive and barrier fields | A (1962) | FM534-62 T.16 | same ~770 man-s per mine |
| Lane by probing, footpath 1 m | 16-22 | man-h per 100 m | "average conditions of visibility and moderate enemy activity" | A (1962) | FM534-62 T.19 | model probe D (0.02 m/s) |
| same, vehicle lane 3.65 m | 38-44 | man-h per 100 m | | A (1962) | FM534-62 T.19 | |
| detector, assisted by probing, 3.65 m lane | 27-33 | man-h per 100 m | | A (1962) | FM534-62 T.19 | model detector D (0.04 m/s) |
| same, 23 m lane | 220-247 | man-h per 100 m | | A (1962) | FM534-62 T.19 | |
| Bangalore footpath through a minefield | 3.5-4.5 | man-h per 100 m | | A (1962) | FM534-62 T.19 | |
| Derived area rates | probe 4.5-6.3; probe, vehicle lane 8.3-9.6; detector + probe 9.3-13.5 | m² per man-hour (whole party) | from the rows above | A (derived) | FM534-62 | model: probe 65, detector 216 m²/h per man |
| Detector operator relief | ≤ 20 min continuous sweeping; one operator sweeps a 9-ft front | | 1943 | A | FM531-43 | new (fatigue) |
| Humanitarian manual clearance (comparator only) | 1.6-17.4 m² in 4 working hours (0.4-4.4 m²/h) | per deminer | trials of drills, full depth, 2005 | B | GICHD-05 | lower bound only |
| Wire: line charge | ~3 kg per m → lane 3-5 m wide; 30 kg concentrated → ~5 m radius | | German 1936, area wire obstacle | A | PDAW-36 | checks Bangalore gap 3.5 m |
| Wire: expedient Bangalore | ~2 lb per ft (~3 kg/m) → path 10-15 ft (3-4.6 m) | | US 1959; also sets off AP and most AT mines in a narrower path | A (1959) | FM525-59 | checks the 3.5 m gap |
| Wire: hand-cut gap | no rate found; one case: a gap cut in ~40 min through a gully "choked" with wire (~7 ft deep), Puys, Dieppe 1942, under fire | | | C (as cited) | ATB | `cut_s_per_m` stays D |
| Safety fuse burning rate | ~40 s per ft (~131 s/m) | | time / safety fuse M700 | A (1959) | FM525-59 | model fuse 15 s = ~0.11 m of fuse |
| Breaching formula (US) | P = R³KC (lb TNT; R ft); +50 % for walls ≤ 1 ft; +10 % for charges < 50 lb; N = W/2R charges | | concrete, masonry, rock | A (1959) | FM525-59 | new |
| Material factor K | earth 0.05; poor masonry, timber and earth 0.23; good masonry, ordinary concrete, rock 0.35 (R < 3 ft); dense concrete, first-class masonry 0.45; reinforced concrete 0.70 (R < 3 ft; does not cut the steel) | | | A (1959) | FM525-59 T.X | new |
| Tamping factor C | 1.0 to 4.5 as printed; untamped values 2.5, 3.5, 4.5 (the position for each was not pinned from the OCR) | | | A (1959) | FM525-59 fig. 83 | new |
| Breaching formula (German) | concentrated L = W³·c·d (kg); line L per m = W²·c·d | | 1936 | A | PDAW-36 | new |
| German brick-wall breach, worked example | 0.4 m brick wall, 4 m lane: W 0.4, c 5, d 4.5 → 3.6 kg/m (Tafel 6: 3.8 kg/m) → 5 boxes per m, 20 for 4 m; making containers ~1½ h; placing 5 min; 1 group to make, 3 men to place and fire | | | A | PDAW-36 | new keys `charge_prep_s`, `charge_place_s` |
| British mousehole | 4 No. 75 grenades on a 2 ft × 1 ft frame, held by a pole: a hole "sufficiently large for a man to crawl through" in an 18-in brick, masonry or unreinforced-concrete wall | | 1945, other arms | A | FEAA-45 | new |
| British wall demolition | ≤ 9 in brick: 1 grenade per 2 ft of length, 6 in above the base; 9-18 in: continuous line of grenades; not for reinforced concrete | | 1945 | A | FEAA-45 | new |
| Hedgerow (Normandy) | earth bank 1-4 ft thick at the base, 3-15 ft high; hedge on top 1-3 ft thick, 3-15 ft high | | 1944 | B | DOUBLER | new |
| Hedgerow gap, charges | 2 × 24 lb, 8 ft apart, 18 in up, untamped: not always big enough for a Sherman; 50 lb tried; 2 × 15 lb in holes rammed by a pipe-fitted tank, in 105 mm cases: enough; 83rd Div: 2 × 25 lb buried 2 ft by hand and tamped | | 1944 | B | DOUBLER | new key `hedge_gap_charge_kg` |
| Hedgerow gap, time | not found; burying by hand "too laborious" in an attack | | | — | DOUBLER | `gap_hedge_s` D |
| Footbridge M1935 | 432 ft, 43 men, 1 h | | material unloaded on the spot | A | FM535-41 T.XXV | new |
| Kapok footbridge | assemble on the bank 264 ft, 30 men, 35 min; shove across 90 men, 20-40 min | | | A | FM535-41 T.XXV | new |
| Spar bridge | 40 ft, 40 men, 3 h | | | A | FM535-41 T.XXV | new |
| German expedients (materials at hand, not carried up) | wagon-sheet float (1 man): 2 men 20 min; round-log raft (1 man): 4 men 15 min; pole raft (1 man, no pack): 4 men 25 min; board mat (Bretterteppich), per running metre: 4 men 10 min; quick board footbridge on wagon-sheet bundles: 8 men 30 min | | 1936 | A | PDAW-36 | new |
| Concertina, erecting | 300 m of triple standard concertina: "a platoon job normally requiring less than 1 hour" | | 1962 | A (1962) | FM534-62 para 46 | new (obstacle building) |

**The middle values an engineer would start from.** Digging: 0.65 m³ in the first hour in average soil with full-size tools, then ~0.35 m³/h, times 0.65 in hard soil, 1.3 in light, 0.67 at night, 0.67 with the small tool. A party lays a mine for ~800 man-seconds. A probed footpath costs ~5 m² per man-hour of the party. A ready charge takes ~5 min to place. A line charge of ~3 kg/m opens a 3-5 m lane in wire or a 0.4 m brick wall.

### 26.2 Sources and quotations

**Keys**

- FM535-41 = War Department, FM 5-35 *Engineer Field Manual: Reference Data* (15 Feb 1941), Table XXV p. 78 and Table XCI p. 209. Page images: https://archive.org/download/FM5-35/FM5-35_jp2.zip/FM5-35_jp2%2FFM5-35_0043.jp2&ext=jpg (pp. 78-79) and https://archive.org/download/FM5-35/FM5-35_jp2.zip/FM5-35_jp2%2FFM5-35_0115.jp2&ext=jpg (pp. 208-209). Item: https://archive.org/details/FM5-35 . A. The OCR text is garbled in both tables; the numbers were read off the page images.
- FM534-62 = Dept of the Army, FM 5-34 *Engineer Field Data* (June 1962), Tables 16 (p. 59), 19 (p. 70), 22-24 (pp. 79-80), para 46. PDF: https://archive.org/download/FM_5_34_E_F_D_1962/FM%205-34%20Engineer%20Field%20Data%20%281962%29.pdf (PDF pp. 61, 72, 81-82). A for 1962. For WWII packs it is a later manual, so grade it B there. Numbers were read off page images; the text layer drops them.
- FM531-43 = War Department, FM 5-31 *Land Mines and Booby Traps* (1 Nov 1943), paras 31.04, 32.02, 33.10 (printed "33.10"; it sits in section 32), 43.12, 44.13. Text: https://archive.org/download/FM5-31/FM5-31_djvu.txt . A.
- FM525-59 = Dept of the Army, FM 5-25 *Explosives and Demolitions* (1959), paras 17, 125-126 (pp. 16-17, 127-129), fuse para (p. ~68), Table X, fig. 83. Text: https://archive.org/download/FM_5_25_E_D_1959/FM%205-25%20Explosives%20and%20Demolitions%20%281959%29_djvu.txt . A (1959). **The 1945 edition was not reached**; the formula is the same form in later editions, but the 1945 K and C values are not checked.
- FM2145-42 = War Department, FM 21-45 *Protective Measures, Individuals and Small Units* (10 Mar 1942), paras 22-24, pp. 41-43. https://archive.org/download/1308036R.nlm.nih.gov/1308036R_djvu.txt . A.
- PDAW-36 = *Pionierdienst aller Waffen* (H.Dv. 316, 1936), paras 71, 73-76, 117, 122, 349-350. Pages: brick wall pp. 68-69; wire p. 105; rifle pits pp. 262-263 (Bild 214-215); floats pp. ~113-120 (Bild 78, 86, 87); footbridges pp. 193-198 (Bild 141-142). PDF: https://archive.org/download/wehrmacht-1936-pionierdienst-aller-waffen/Wehrmacht%20-%201936%20-%20Pionierdienst%20aller%20Waffen.pdf (printed p. = PDF p. − 13; pp. 69 and 263 checked on the page image). Text: …/Wehrmacht%20-%201936%20-%20Pionierdienst%20aller%20Waffen_djvu.txt . A. Quotations are given in modern spelling (the original uses long s).
- FEAA-45 = War Office, *Field Engineering (All Arms) Part VI, Demolitions* (March 1945), Sections 11-12, p. 24 (fig. 16 p. 23). https://archive.org/download/pam30/pam30.pdf (PDF p. 29). A. Read off the page image; the OCR is unusable.
- MAHAN-62 = D. H. Mahan, *A Treatise on Field Fortification* (1862 ed.), para 67, pp. 34-35. https://archive.org/download/treatiseonfieldf00maha/treatiseonfieldf00maha_djvu.txt . A (the West Point text of the time).
- DOUBLER = M. D. Doubler, *Busting the Bocage* (CSI, 1988), pp. 15, 32-34, 41, 48. DTIC ADA211817, https://archive.org/download/DTIC_ADA211817/DTIC_ADA211817_djvu.txt . B.
- GICHD-05 = GICHD, *A Study of Manual Mine Clearance*, Book 3 *Operational Systems in Manual Mine Clearance* (2005), summary, PDF p. 7. https://www.gichd.org/fileadmin/uploads/gichd/Media/GICHD-resources/info-documents/Manual-mine-clearance-Aug2005/Manual_Mine_Clearance_Book3.pdf . B (comparator only).
- ATB = *After the Battle*, "Dieppe and Eben Emael" (1974), archive.org `after-the-battle-dieppe-and-eben-emael`, full-text-search snippet only (page not seen). C as cited, not verified; the official history (Stacey, *Six Years of War*) was not reached.

**Quotations**

| quantity | value | source (page) | quotation (verbatim) | grade |
|---|---|---|---|---|
| fatigue, night, soil | Table XCI | FM535-41 p. 209 | "TABLE XCI.—Man-hour estimates for day work, single relief, using pioneer tools" … "Number of cubic feet of excavation per man in—" … "Night work is two-thirds as effective as day work." "Contemplates rest of 10 minutes every hour after first hour." "All must be loosened with pick. Requires 2 picks to 1 shovel." "Requires a pick for each shovel." "Requires little or no picking. Requires 1 pick to 2 shovels." | A |
| footbridges | Table XXV | FM535-41 p. 78 | "Footbridge, M1935 … 432 feet … 43 men … 1 hour"; "Kapok footbridge: Assembling on bank … 264 feet … 30 men … 35 minutes … Successive bays. Shoving across … 90 men … 20-40 minutes … Launched as a unit." "Spar bridge … 40 feet … 40 men … 3 hours." "NOTE.—Material is assumed unloaded on the spot, with average conditions." | A |
| entrenchment times 1962 | Table 23 | FM534-62 p. 79 | "Crawl trench (per linear meter) 0.5 3 ¼"; "Standard trench (per linear meter) 1.5 3 2/3"; "Prone emplacement 0.7 1 1"; "1-man foxhole 1 1 2"; "2-man foxhole 1.8 2 1½"; "Time pertains to average, unfrozen soil." | A |
| night factor 1962 | +50 % | FM534-62 pp. 79-80 | "Figures are for daylight; for work at night, increase labor by 50 percent" | A |
| clearing | 5 / 2.5 man-h per 100 m² | FM534-62 p. 79, T.22 | "Medium clearing: Clearing undergrowth and trees less than 12" in diameter … Saws, axes … 5"; "Light clearing: Clearing small brush … Axes, brush-hooks, machetes, and hatchets … 2.5" | A |
| mine laying 1962 | ~4.7-5 mines per man-hour | FM534-62 p. 59, T.16 | "Defensive 1-2-4 … 1071 … 230"; "Defensive 1-4-8 … 1989 … 415"; "Barrier 3-4-8 … 2264 … 445" (total mines; man-hours per 100 m); note 4: "Time required based on a laying rate of mines per hour per man in an A/T and A/Pers field (these figures are subject to revision upon publication of CONARC tests)." (the rate itself is not printed) | A |
| lane clearing | Table 19 | FM534-62 p. 70 | "Location by probing. Removal by rope or explosives. 1 (footpath) 16 - 22"; "3.65 (vehicle lane) 38 - 44"; "Location by detector, assisted by probing. Removal by rope or explosives. 3.65 (vehicle lane) 27 - 33"; "23 220 - 247"; "Bangalore torpedo … 1 (footpath) 3.5 - 4.5"; "NOTE: Based upon average conditions of visibility and moderate enemy activity" | A |
| laying speed 1943 | 2 then 2½ sections/h | FM531-43 para 33.10 | "It is estimated that in the first hour an engineer platoon can complete two sections, or approximately 100 yards of front, and two and one-half sections each hour thereafter." | A |
| section, density | 48 yd, 1½ per yd | FM531-43 para 32.02b | "its base is 48 yards wide … Its density is one and one-half mines per yard of front." | A |
| prodding | — | FM531-43 paras 43.04, 43.12 | "Prodding, for mines, followed by hand removal, is slow."; "The bayonet is inserted 2 to 4 inches in the ground at a 45° angle"; "The basic prodding party consists of one noncommissioned officer, eight prodders who also mark mines found, and two lifters. Breaching a 16-yard lane is a platoon task." | A |
| detector fatigue | 20 min | FM531-43 para 44.13 | "A trained detector operator can sweep a 9-foot front." … "operators should be relieved regularly, at no time using the detector for longer than 20 minutes continuously." | A |
| skirmisher's trench, foxhole | 10 min; < 1 h; 1 h vs 1½ h | FM2145-42 paras 23-24, pp. 41-43 | "In average soil you can get fair protection in about 10 minutes and finish the trench in less than an hour." … "In average soil you can dig the standing type, using standard size tools, in 1 hour or less; with individual infantry tools, in about an hour and a half." | A |
| German natural cover | 0.30 m³, 20-30 min | PDAW-36 para 349, p. 262 | "Aushub: für einen Schützen etwa 0,30 m³. Zeit: 20—30 Minuten für einen Mann." | A |
| German rifle pits | 0.50 / 0.70 m³ | PDAW-36 p. 263 (Bild 214-215) | "Schützenloch für liegenden Schützen (Schützenmulde). … Aushub: etwa 0,50 m³. Zeit: nach taktischer Lage." "Schützenloch für knienden Schützen. … Aushub: etwa 0,70 m³. Zeit: bei 1 Mann 1 Stunde." | A |
| brick-wall breach | 3.6-3.8 kg/m; 1½ h; 5 min | PDAW-36 pp. 68-69 | "In eine 0,4 m starke Ziegelmauer ist eine 4 m breite Gasse zu sprengen." "W = 0,4, c = 5, d = 4,5. L für 1 lfd m = 0,4² · 5 · 4,5 = 0,16 · 5 · 4,5 = 3,6 kg = 4 Sprengbüchsen." "Nach Tafel 6: L für 1 lfd. m = 3,8 kg" … "Zeit: für Herstellen der Behälter etwa 1½ Stunden, für Anbringen der Ladung 5 Minuten. Kräfte: etwa 1 Gruppe für Herstellen der Ladungen und Zündungen; 1 Trupp (3 Mann) für Anbringen der Ladungen und Zünden." | A |
| line charge law | W² | PDAW-36 para 76, p. 67 | "Reihenladungen (41 b) werden nach Tafel 6 u. 7 ermittelt. L für 1 lfd. m = W²·c·d" | A |
| walls to 1 m by line charge | — | PDAW-36 para 71 | "Ziegelmauern bis 1 m Stärke sprengt man auch durch Reihenladungen, die man am Mauerfuß … festlegt und durch Anschütten von Erde oder Aufpacken von Rasen- … oder Sandsäcken verdämmt" (OCR "Im" read as "1 m") | A |
| wire by charge | 3 kg/m → 3-5 m | PDAW-36 para 117, p. 105 | "Für 1 lfd. m Reihenladung benötigt man etwa 3 kg Pionier-Sprengmittel. Man erzielt dadurch Gassen von 3—5 m Breite." … "Geballte Ladungen von 30 kg zerstören das Hindernis in einem Umkreis von etwa 5 m um die Sprengstelle." | A |
| German expedients | | PDAW-36 Bild 78, 86, 87, 141, 142 | "Floß aus einer Wagenplane. Kräfte: 2 Mann. … Tragkraft: 1 Mann. Zeit: 40 Arbeitsminuten, bei 2 Mann 20 Minuten, ohne Anbefördern der Baustoffe."; (Bild 141 Bretterteppich) "Für das lfd. m … Kräfte: 4 Mann. … Tragkraft: 1 Mann. Zeit: 40 Minuten, bei 4 Mann 10 Minuten"; (Bild 142) "Zeit: 4 Arbeitsstunden, bei 8 Mann ½ Stunde, ohne Anbefördern der Baustoffe." | A (OCR text; Bild 141-142 not checked on the image) |
| breaching formula | P = R³KC | FM525-59 para 125, p. 127 | "The size of a TNT charge to breach concrete, masonry, rock, or similar material is calculated by the following formula." … "Note. For breaching walls 1 foot in thickness and under, increase the total calculated charge by 50 percent. Add 10 percent for charges under 50 lbs." | A |
| breaching radius | — | FM525-59 para 125b | "The breaching radius, for external charges, may be taken as the thickness of the mass to be breached." | A |
| Bangalore path; expedient | 10-15 ft; 2 lb/ft | FM525-59 para 17, pp. 16-17 | "packing it well with approximately 2 pounds of explosives per foot of length" … "The bangalore torpedo is capable of clearing a path from 10 to 15 feet wide through a barbed wire entanglement." | A |
| fuse | 40 s/ft | FM525-59 | "burns approximately at a uniform rate of 40 seconds per foot allowing the personnel firing a charge to walk to a place of safety" | A |
| mousehole | 4 grenades, man-size hole | FEAA-45 Sec. 11, p. 24 | "An 18-in brick, masonry or un-reinforced concrete wall may be holed successfully by placing against it four grenades lashed to a suitable wooden frame 2 ft by 1 ft" … "This charge will give a hole sufficiently large for a man to crawl through. It cannot be used against reinforced concrete walls" … "In a case like this where speed is normally essential it is best to light the safety fuze with percussion igniters so that no fumbling with matches is necessary." | A |
| wall demolition | 1 per 2 ft | FEAA-45 Sec. 12, p. 24 | "A brick wall up to 9 ins thick may be demolished by placing one grenade firmly against it every 2 ft of its length." "For walls over 9 ins and up to 18 ins thick use a continuous line of grenades placed flat end to flat end." | A |
| task-work 1862 | 6; 4-5; 8-10 cu yd | MAHAN-62 para 67, pp. 34-35 | "From troops unaccustomed to the use of ditching tools, six cubic yards may be considered a fair day's work in ordinary soils, when the earth is not thrown higher than six feet ; but when a relay is placed on an offset in the ditch, from four to five cubic yards may be taken as the result of a day's work for each man. Expert workmen will throw up from eight to ten cubic yards at task-work." | A |
| hedgerow size | | DOUBLER p. 15 | "At their base, they resemble dirt parapets and vary in thickness from one to four feet, with heights that range from three to fifteen feet. Growing out of this earthen wall is a hedge … This vegetation has a thickness of between one to three feet and varies in height from three to fifteen feet." | B |
| hedgerow charges | 2 × 24 lb; 50 lb; 2 × 15 lb; 2 × 25 lb | DOUBLER pp. 32-34 | "Two 24-pound explosive charges placed eight feet apart and eighteen inches above ground level blew a sizable hole in a hedgerow." … "the 24-pound charges did not always create a hole large enough for the Shermans." … "each tank company needed seventeen tons of explosives." … "Digging holes large and deep enough for the explosives in earthen embankments covered with vines and filled with roots proved too laborious." … "two charges of only fifteen pounds each could blow a gap large enough for a Sherman tank." … "The 83d Infantry Division … used two 25-pound explosive charges. Engineers packed the explosives in a sandbag, buried them by hand two feet into the hedgerow embankment, and then tamped the hole full of dirt" | B |
| demining comparator | 1.6-17.4 m² / 4 h | GICHD-05 Book 3 p. 7 | "During the trials of different manual clearance systems, the rates achieved by the deminers varied from 1.6 square metres to 17.4 square metres in four working hours." | B |
| hand-cut gap, Puys | ~40 min | ATB (snippet) | "Lieutenant-Colonel Catto with his company worked for forty minutes to cut a gap in the wire." | C (as cited) |

### 26.3 What is disputed

- **Day's work: 1862 against 1941.** Mahan's untrained man moves 6 cu yd (4.6 m³) a day. FM 5-35 has 100 cu ft (2.8 m³) in 8 hours in average soil. Beach 1907 has 1 cu yd/h for 4 h (3.1 m³). Mahan's "day" may be longer, his soil easier, and his earth only thrown, with no trench shaped. Take the 1941 curve as the default and Mahan as the top of the range for long earthworks.
- **The 1944 foxhole against 1962.** The 1944 foxhole is 37 cu ft (1.05 m³) in 1½ man-hours (§16). The 1962 one is 1 m³ in 2 man-hours. Both are "medium soil". The 1962 hole may be finished to a higher standard. Range 1.5-2 man-hours.
- **Doctrinal lane rates are for a party, not a man.** FM 5-34's man-hours cover prodders, markers, lifters and supervisors under "moderate enemy activity". The model's 0.02 m/s probe and 0.04 m/s detector are one man's speed, and they are 7-20 times doctrine's area per man-hour. If a lane party is ~1 NCO, 8 prodders and 2 lifters (FM 5-31), prodders are ~0.7 of the man-hours, which still leaves the model ~5-15 times too fast. The default should come from the party rate. Humanitarian rates (0.4-4.4 m²/h) are lower again, because they demand full depth and full certainty. Treat them as a floor, never as a wartime rate.
- **Breaching formula: C by placement.** The C values in fig. 83 (FM 5-25 1959) were read but not matched to their placements (the figure OCR is lost). The 1945 edition and its Table XI were not reached. Worked through for an 18-in good-masonry wall with an untamped contact charge (R 1.5 ft, K 0.35, C 2.5-4.5), it gives ~3-6 lb (1.4-2.6 kg) TNT (my arithmetic, D). The British 1945 answer is four No. 75 grenades; their filling weight was not read here.
- **Safe distance.** The model's engineer gets 12 m back from a Bangalore. FM 5-25 1959's personnel safe-distance formula (300 × √lb ft) is a training-range rule, not combat practice. The British 1945 pamphlet asks only that the firing party get "behind a *solid* wall" when mouseholing. No combat stand-off distance was found. Keep 12 m, D.
- **Hedgerow gap time.** Doubler gives charges, not minutes. The point he makes is that hand burying was too slow in an attack. The tank-rammed holes (pipes) removed the digging. A time comes only from unit after-action reports, which were not reached.
- **Night.** 1941: work two-thirds as effective. 1962: +50 % labour. These are the same factor. The German manual says camouflaged work by day under cover is so slow that "Nachts oder bei Nebel arbeitet man daher oft schneller" (para 338). So the night factor is for work in the open; it does not apply to work that must be hidden.
- **Frozen ground.** FM 5-15 (1949) para 12b says digging may be impossible and that explosives are used, but gives no factor. Any frozen-soil key is D.

### 26.4 The rule, stated generally, with data keys

1. **Digging.** A man's output in hour *h* of a single relief is `dig_m3_per_h[soil] × dig_fatigue[h] × tool_factor × night_factor`. Hour 1 has fatigue 1.0. The fatigue values come from Table XCI's increments (average soil: 1.0, 0.61, 0.52, 0.48, 0.48, 0.43, 0.43, 0.39). A new relief starts again at hour 1. A man digging lying down under fire uses `tool_factor` small and gets "fair protection" (`prone_cover_s`) before his trench is done.
2. **Laying mines.** A party lays at `mine_lay_man_s` per mine. The time is the number of mines × `mine_lay_man_s` ÷ men. It covers siting, burying, marking and recording, and is not split among them.
3. **Clearing a lane by hand.** A party clears at `probe_m2_per_man_h` (probing) or `detector_m2_per_man_h` (detector with probing). The lane time is its area ÷ (rate × men). One operator sweeps for at most `detector_relief_s` before relief. Lifting a found mine (`mine_lift_s`) is inside the party rate; it is a separate key only for a lone man.
4. **Charges.** A concentrated breaching charge is `P = R³·K·C` (with the thin-wall and small-charge additions). A line charge per metre is `R²·K·C` (the German form). Preparing is `charge_prep_s`, done before the action where it can be. Placing a ready charge is `charge_place_s`. The fuse delay is its length × `fuse_s_per_m`. A line charge of `line_kg_per_m` opens `wire_gap_m` in wire.
5. **Crossings.** An expedient crossing is built at `xing_man_s` per unit (per man-float, per metre of mat, per bridge), with materials at hand. Carrying the materials up is extra.
6. **Hedge or bank gap.** Two charges of `hedge_gap_charge_kg` each, in holes or tamped, give a gap a tank can pass. Untamped surface charges need about twice the weight. The time is `hedge_hole_s` (D) + `charge_place_s`.

| key | unit | default | range | grade | note |
|---|---|---|---|---|---|
| `dig_m3_per_h.average` | m³/h, hour 1 | 0.65 | 0.57-0.85 | A | FM535-41; FM 5-15 1944 20-30 cu ft/h |
| `dig_m3_per_h.hard` / `.light` | m³/h | 0.42 / 0.85 | | A | FM535-41 |
| `dig_fatigue` | factor by hour 1-8 | 1, .61, .52, .48, .48, .43, .43, .39 | hard soil similar (1, .60, .53, .53, .47, .47, .47, .40) | A (derived) | includes 10 min rest per hour |
| `dig_night_factor` | × output | 0.67 | 0.67 | A | FM535-41; FM534-62 |
| `dig_tool_factor.small` | × output | 0.67 | 0.6-0.75 | A | FM2145-42; Beach 1907 |
| `dig_frozen_factor` | × output | 0.25 | 0-0.5 | D | no source figure; FM 5-15 1949: often impossible without explosives |
| `prone_cover_s` | s to "fair protection" lying down | 600 | 300-900 | A (value), D (range) | FM2145-42 |
| `foxhole_man_h` | man-hours | 1.5 | 1-2 (1.5 with small tool from ≤1 h) | A | FM515-44; FM534-62; FM2145-42 |
| `mine_lay_man_s` | man-s per mine, party | 800 | 700-1,000 | A | FM531-43; FM534-62 |
| `probe_m2_per_man_h` | m² per man-hour, party | 5 | 4.5-9.6 | A (1962) | replaces the 0.02 m/s D for a party |
| `detector_m2_per_man_h` | m² per man-hour, party | 11 | 9.3-13.5 | A (1962) | replaces the 0.04 m/s D for a party |
| `detector_relief_s` | s | 1,200 | ≤ 1,200 | A | FM531-43 |
| `mine_lift_s` | s per mine, one man | 60 | 30-300 | D | no source found |
| `bangalore_man_h_per_100m` | man-h | 4 | 3.5-4.5 | A (1962) | minefield footpath |
| `line_kg_per_m` → `wire_gap_m` | kg/m → m | 3 → 3.5 | 3-5 m | A | PDAW-36; FM525-59 |
| `fuse_s_per_m` | s/m | 131 | ~120-140 (test each roll) | A | FM525-59 |
| `charge_place_s` | s, ready charge, 3 men | 300 | 60-600 | A (value), D (range) | PDAW-36; model's Bangalore 40 s stays D for one man pushing one |
| `charge_prep_s` | s, making containers, a group | 5,400 | | A | PDAW-36; normally done before the action |
| `breach_K` | factor | earth 0.05; poor masonry 0.23; good masonry/concrete 0.35; dense 0.45; reinforced 0.70 (R < 3 ft) | lower for larger R | A | FM525-59 T.X |
| `breach_C` | factor | untamped contact 3.5 | 1.0-4.5 | A (values), D (mapping) | FM525-59 fig. 83 |
| `breach_thin_wall_factor` | × | 1.5 for ≤ 1 ft; ×1.1 under 50 lb | | A | FM525-59 |
| `mousehole_kg` | kg, 18-in brick | 4 × No. 75 grenade | | A (count), D (kg) | FEAA-45 |
| `hedge_gap_charge_kg` | kg × 2 | in holes 6.8; buried and tamped 11.3; surface 11-23 | | B | DOUBLER |
| `hedge_hole_s` | s to dig a charge hole by hand | 1,800 | 900-3,600 | D | Doubler: "too laborious" |
| `gap_hedge_s` (by hand, infantry gap in brush) | s per m² for one man | 1.8 per m² × 100 → use 5 man-h/100 m² | 2.5-5 man-h/100 m² | A (1962) | FM534-62 T.22 |
| `xing.float_1man` | men × min | 2 × 20 | | A | PDAW-36 |
| `xing.board_mat_per_m` | men × min | 4 × 10 | | A | PDAW-36 |
| `xing.kapok_assemble` / `_launch` | men × min, 264 ft | 30 × 35 / 90 × 20-40 | | A | FM535-41 |
| `xing.footbridge_M1935` | men × min, 432 ft | 43 × 60 | | A | FM535-41 |
| `cut_s_per_m` (hand, by wire kind) | s per m of lane | stays D | | D | no rate found (§Not reached) |

### 26.5 What would test it

**Training field, no enemy.** (1) A squad digs in for 8 hours in average soil, one relief, by day, and again by night. The volume dug in hours 1, 4 and 8 must fall within ±20 % of Table XCI, and the night volume must be 0.6-0.75 of the day's. (2) A rifleman goes prone, digs with the small tool, and is "fairly" covered in 5-15 min, with a full skirmisher's trench in under 60 min. (3) An engineer platoon lays one 48-yd standard section and a second; two sections in the first hour, ±25 %. (4) A lane party of 11 (1 + 8 + 2) probes a 1 m × 100 m footpath through a marked field: 16-22 man-hours, i.e. 1.5-2 h. The same party with detectors on a 3.65 m lane: 27-33 man-hours. (5) A German group breaches a 0.4 m brick wall with a ready 4 m line charge: placing to firing ≤ 5 min plus the fuse; a 3-5 m lane. (6) A kapok footbridge: assemble 35 min, launch 20-40 min.

**Battles.** The Normandy bocage, June-July 1944 (29th Division, 747th Tank Battalion; 83rd Division): the rate of advance per hedgerow when engineers gap each one by charge. The ammunition limit is Ploger's "seventeen tons" per company. Dieppe, Puys (Blue Beach), 19 Aug 1942: the wire in the gully and the 40 min gap. The Rapido and Rhine crossings (docs/42 §14), now with bridge building times. The Ortona street fighting (B4 §12): mouseholing by charge, which tests `breach_K` and `charge_place_s` in a town.

### Not reached

The British *Manual of Field Engineering* 1911 and 1933 vol. I (archive.org holds only 125-670 MB PDFs with no text layer). MTP 30 and *Field Engineering (All Arms)* parts other than VI (mines, obstacles, digging task tables). FM 5-25 (1943/1945) with its Table XI. FM 5-34 (1945). FM 20-32 (1945; the 1985 file failed to download). FM 5-15 (1944) wire-breaching paragraphs (§16 has its digging). German Pionier mine-laying and lifting rates (H.Dv. 316 1936 has nothing on mines; the wartime *Merkblätter* were not found). US Engineer Board wire tests. A hand wire-cutting rate in any manual: FM 21-75 and the scouting manuals (1939/1943) say only "To cut a gap wastes time. A scout must walk over the low wire" (full-text snippet, page not seen). Stacey, *Six Years of War* (the Puys wire). 29th Division and 121st Engineer Combat Battalion after-action reports (time per hedgerow gap). The No. 75 grenade's filling weight.


## 27. Early firearms and their contemporaries, 1500-1700

**For the mechanism.** This sheet asks what the black-powder rules of the napoleonic pack (`drag = "sphere"`, `muzzle_v`, `bullet_kg`, `ball_diameter_m`, `dispersion_mrad`, `reload_s`, `rounds_per_stoppage`, `misfire`, `smoke_kg`, `fouling_per_round`, the rain misfire chance of docs/07 §1.5) and the bow rules (docs/49: mass, launch speed, frontal diameter, `drag_cd`; perforation by energy against `E0·t^n`; glance by angle) need as data to work back to 1600. The rule needs no change. The data does:
- (a) The ball and the barrel did not change in ballistics from 1570 to 1750 (Graz). The 1806 sphere law and the Graz speeds hold as they are. Only the ball mass changes: an arquebus or caliver ball is ~17-20 g, a musket ball is 30-50 g.
- (b) The lock changes the stoppage, the weather, the light and the loading time, but not the ball.
- (c) A ball against plate needs its own perforation curve, because a lead sphere flattens where an arrow bites.
- (d) Rate of fire was set by a long drill: de Gheyn gives 30 words of command from "Give fire" back to "Try your match". This explains the deep files: ten ranks at first, six by the mid-century.
- (e) The pike is a reach in front of a deep file. Pikes 16.5-18 ft (5.0-5.5 m) with ranks 3 ft (0.9 m) apart put 5 rows of points before a horse (Orrery).

**Key result.** A 1600 musket ball leaves at 400-530 m/s like an 1806 one. It loses ~2 m/s per metre near the muzzle and is around 260-350 m/s at 100 m. With ~600-1,200 J left at 100 m, it goes through ~1-2 mm of mild steel. Good hardened plate of ~3 mm stopped a 900 J pistol ball at 8.5 m. Plate made "proof" stopped what it was proved against. A musket ball could still kill at short range through common armour. Fixed in a frame, the guns scattered so widely that half of them hit a man-sized target at 100 m only by chance. Drill and period writers put fire at about one shot a minute at best. They held volleys to 20-40 paces (veterans, Smythe) or 8-10 score yards (musketeers, ~150-180 m).

### 27.1 The engineer's table

| quantity | value (range) | unit | conditions | grade | key |
|---|---|---|---|---|---|
| muzzle velocity, original arms 1571-c.1750 | 454 mean (385-543); matchlock LG 1514: 449; wheellock musket RG 33 (c.1595): 456; Doppelhaken G 358: 533 | m/s | modern hunting powder, charge ~1/3 ball weight, fixed frame, electric ignition | A (trial) | KRENN T1, ¶18 |
| velocity at 30 m / 100 m | LG 1514: 378 / 264. RG 33: 394 / 287. G 358: 470 / 349. RG 117: 349 / 238 | m/s | same | A | KRENN T1 |
| deceleration, first 24 m | ~2.5 (modern bullets 0.6-1.0) | m/s per m | same | A | KRENN ¶20 |
| drag coefficient of the ball (derived) | 0.95-1.05 to 30 m, 0.9-1.0 from 30 to 100 m | — | v = v0·exp(-ρCdA x/2m) fitted to LG 1514 and RG 33, ρ 1.2 | D (derived from A) | KRENN T1 |
| ball mass, arquebus/caliver class | 10.8-17.4 | g | RG 117 (1593), LG 1514 (early 17th c.) | A | KRENN T1 |
| ball mass, musket | 30-32 (Graz muskets); 45 (10 to the lb, Dutch c.1630); 38 (12 to the lb, 1670s); 32 (14 to the lb, Danish 1657, "too small") | g | lb taken as 453.6 g (avoirdupois); a Dutch pound would give ~10 % more | A / derived | KRENN T1; TURNER p.175 |
| ball mass, heavy "Spanish" musket / Doppelhaken | 38-49 | g | 1571-1580s, 13-18 kg guns | A | KRENN T1 |
| bore - ball (windage) | 0.5-1.3 (LG 1514: 15.1 vs 14.3) | mm | | A | KRENN T1 |
| charge : ball | 0.33-0.41 (Graz, modern powder); 1/2 fine powder, 2/3 common powder (1680s) | ratio | | A | KRENN ¶5, T1; TURNER p.175 |
| muzzle energy | matchlock 1,752; muskets 2,463-3,774; pistols 917-1,071 | J | | A | KRENN T2 |
| hits on a 167 x 30 cm target at 100 m, gun fixed | 33-83 % (matchlock 61; wheellocks 55; flintlocks 33-83); pistols at 30 m: 85, 99 | % | ~18 shots each; enclosing rectangle 29-118 cm high, 40-108 cm wide | A | KRENN T2, ¶9, ¶15 |
| dispersion of the gun alone (derived) | ~1.5-2.0 | mrad, 1 sd per axis | from hit % and spread width at 100 m; the napoleonic 8.5 mrad includes the man | D (derived from A) | KRENN T2 |
| plate penetrated by ball ("PS") | at 30 m: 2-4 mm; at 100 m: 1-2 mm | mm mild steel | Table 2; whether perforation or indent depth is unclear (27.3) | A (meaning B) | KRENN T2 |
| hardened breastplate vs pistol | 2.8-3.0 mm, 290 HB, Augsburg 1570-80: perforated, ball stopped in the linen; "bruises" only | — | 9.54 g ball at 436 m/s, 907 J, 8.5 m | A | KRENN ¶13 |
| 3 mm mild steel + 2 linen vs musket at 9 m | perforated; soap cavity 25 cm³ (369 bare); splinters 80 mm deep | — | STG 1288, 26.7 g | A | KRENN ¶12 |
| proof by pistol, 1590 | Greenwich breast of "Hungere" metal: a dent only; English-iron breast of the same weight: shot clean through | — | equal weighed charges, same pistol | A | LEE p.171 |
| proof grades of the 1680s | pikeman's head, breast, belly "Carrabine-proof", back "Pistol-proof"; horse armour "Musket-proof" exists "of no considerable weight" | — | a recommendation | A (statement) | TURNER pp.169-70 |
| period claim of musket reach | kills "the armed of proofe at ten skore yardes [183 m], the common armours at twenty score [366 m], and the vnarmed at thirty skore [549 m]" | — | an advocate's claim against archers; not a trial | A (as claim) / D (as data) | BARWICK |
| max range | 834-1,279 (muskets), 812-883 (pistols) | m | calculated, 60° elevation | A (calc) | KRENN T2 |
| volley range, practice | veterans: "20, 30 or 40 paces"; harquebusiers not above 3-4 score yd (55-73 m); musketeers not above 8-12 score (146-219 m) | — | Spanish practice as Smythe reports it | A (witness) | SMYTHE fol.15v-16, 28 |
| caliver's ranges | point blank "twelve score" (219 m) does more than an archer; "at randon" 20-24 score (366-439 m) | — | Barret's dialogue | A (statement) | BARRET bk 1 |
| shots per hour, harquebus | captain's guess 10; Barwick offers to fire 40 "single Bullettes" in an hour (90 s per shot) | /h | a wager, not made | A (witness) | BARWICK |
| musket shot a minute | "one musket shot a minute was considered good"; unskilled up to 10 min between shots | /min | 17th c. | B (as cited by Eltis, page not seen) | ELTIS |
| drill: words of command, musket | 43; from "Give fire" (12) to "Try your match" (42): 30 | commands | de Gheyn 1607; caliver 42 | A | GHEYN |
| ranks for continuous fire | proposed 6 (1594); "ten ranks were needed at first"; later 6, then 5 | ranks | Dutch, then Swedish/British | A (TURNER) / B (PARKER) | PARKER p.19; TURNER pp.215-16 |
| file depth, foot | 6, 8 or 10; Spaniards 12; "for service in the field ... 10" (1635); "our Foot-Batallions, which are six deep" (1683) | men | | A | BARRIFFE ch. IV; TURNER |
| file and rank intervals | order 3 ft, open 6, double 12; on the march the pike needs 6 ft between ranks | ft | | A | TURNER p.212; MARKHAM (OCR poor) |
| pike length | 17-18 ft (5.2-5.5 m) "at the least" (1598); 16.5 ft (5.0 m) standard, "as 'tis among the Switzers" (1677) | ft | ash staff, 3-4 ft iron cheeks | A | BARRET p.34; ORRERY p.27 |
| pike points before a horse | 5 ranks (16.5, 13.5, 10.5, 7.5, 4.5 ft out) | ranks | 3 ft between ranks, levelled | A (reasoned) | ORRERY p.27 |
| pike : shot | 1/3 pike, 2/3 shot (1670s); Orrery wanted 1/2 | ratio | English | A | ORRERY p.25 |
| multiple balls | 4 balls (Champlain 1609, 27 m); 5-6 pistol balls per musket "fired near" | balls | | A (witness, as cited) | KRENN ¶17; ORRERY p.30 |

### 27.2 Sources and quotations

**Keys**

- KRENN = P. Krenn, P. Kalaus and B. Hall, "Material Culture and Military History: Test-Firing Early Modern Small Arms", *Material History Review* 42 (1995), https://journals.lib.unb.ca/index.php/MCR/article/download/17669/22312. Tables are images: https://journals.lib.unb.ca/journalimages/MCR/1995/Vol_42/mcr42art09_ta1.jpg and .../mcr42art09_ta2.jpg. Part 1 (the trial) is A; Part 2 (Hall's reading) is B. Read in full, tables included.
- SMYTHE = Sir John Smythe, *Certain Discourses* (1590), EEBO scan, https://archive.org/details/bim_early-english-books-1641-1700_certain-discourses-c_smythe-sir-john_1590 (OCR at .../download/<id>/<id>_djvu.txt). A for Spanish practice as he saw it. He is a partisan of the bow.
- BARWICK = Humfrey Barwick, *A Breefe Discourse, concerning the force and effect of all manuall weapons of fire* (c.1594), https://archive.org/details/bim_early-english-books-1475-1640_a-breefe-discourse-conce_bavarick-h_1594. A (witness). He is a partisan of the gun. Folio numbers are not legible in the OCR.
- BARRET = Robert Barret, *The Theorike and Practike of Moderne Warres* (1598), https://archive.org/details/bim_early-english-books-1475-1640_the-theorike-and-practik_barret-robert_1598. A.
- GHEYN = Jacob de Gheyn, *The Exercise of Armes* (1607, English text), https://archive.org/details/bim_early-english-books-1475-1640_the-exercise-of-armes-fo_gheyn-jakob-de_1607. A for the drill.
- BARRIFFE = William Barriffe, *Military Discipline: or, the Yong Artillery Man* (1635), https://archive.org/details/militarydiscipli00barr. A for the drill.
- MARKHAM = Gervase Markham, *The Souldiers Accidence* (1625), https://archive.org/details/bim_early-english-books-1475-1640_the-souldiers-accidence_markham-gervase_1625. The OCR is too poor to quote, so it is not used for numbers.
- ORRERY = Roger Boyle, Earl of Orrery, *A Treatise of the Art of War* (1677), https://archive.org/details/bim_early-english-books-1641-1700_a-treatise-of-the-art-of_orrery-roger-boyle-ear_1677. A (a commander's own experience).
- TURNER = Sir James Turner, *Pallas Armata* (1683, written 1670-71), https://archive.org/details/bim_early-english-books-1641-1700_pallas-armata-military-_turner-sir-james_1683. A. Page numbers are from OCR running heads and are approximate (±1).
- LEE = H. A. Dillon, "A Letter of Sir Henry Lee, 1590, on the trial of Iron for Armour", *Archaeologia* 51 (1888) 167-172, https://archive.org/details/archaeologiaopt151sociuoft. A (the Master of the Armoury's holograph letter, 12 Oct 1590, printed in full).
- PARKER = G. Parker, *The Military Revolution* (1988), p. 18-19 and plate 5 (the letter of William Louis to Maurice, Groningen, 8 Dec 1594). Lending copy https://archive.org/details/militaryrevoluti00geof_0, seen only in full-text search snippets. B (as cited, not verified; page not seen).
- ELTIS = D. Eltis, *The Military Revolution in Sixteenth-Century Europe* (1995), https://archive.org/details/militaryrevoluti0000elti, seen only in snippets. B (as cited, not verified; page and his source not seen).

Quotations from the period books are copied from the archive.org OCR with long s printed as s. Where the OCR is broken, obvious misreads are mended in [brackets]. B5 should check these against the page images.

| quantity | value | source with page | quotation | grade |
|---|---|---|---|---|
| no ballistic progress 1570-1750 | — | KRENN ¶24 | "the Graz investigators expressly noted that there is no ballistically significant improvement in the firearms they tested" | A |
| accuracy, gun fixed | 6 of 10 long arms at chance | KRENN ¶15 | "six out often [of ten] long-barrelled weapons scattered their bullets so badly that they effectively hit the intended target solely by random variation" | A |
| hardened plate vs pistol | stopped | KRENN ¶13 | "The breast-plate was completely penetrated by the bullet, but the shot lost all its kinetic energy in piercing the armour." | A |
| mild plate vs musket, 9 m | perforated, small wound | KRENN ¶12 | "There was splintering of the shot and the armour plate, leaving splinters some 80-mm deep in the cavity." | A |
| proof of 1590 | pass/fail by metal | LEE p.171 | "I chose a good and stronge pystolle, I took very good powder and weighed it, so I dyde the bulletes" ... "that made in the Offyce and of the mettell of Hungere helde out and more than a littell dent of the pellet nothinge perced, the other clene shotte thereowe" | A |
| proof grades | carbine/pistol | TURNER pp.169-70 | "the Armour for their Heads, Breasts and Bellies, should be Carrabine-[p]roof, and that for their Backs, Pistol-proof" | A |
| musket vs armour (claim) | 10/20/30 score | BARWICK | "it will kill the armed of p[r]ofe at ten skore [y]ardes, the [c]ommon armours at twenty score, and the vnarmed at thirty sko[r]e" | A (claim) |
| volley range | 8-10 score | SMYTHE fol.15 | "[would not] permit their Mosquettiers to giue anie volees from their restes, either at horsemen or footmen in march, or anie motion, aboue 8, or 10. scores at the farthest" | A |
| veteran's range | 20-40 paces | SMYTHE fol.15v-16 | "they will neuer Skirmish, nor otherwise giue anie volee aboue ... 20. 30. or 40. paces off at the farthest" | A |
| harquebus rate | 40/h offered | BARWICK | "how many shot a harquebuzier might discharge in one hower" ... "[to] shot 40. ... fortie in the like time, single Bullettes" | A |
| musket rate | 1/min good | ELTIS | "In the seventeenth century one musket shot a minute was considered good." "An unskilled musketeer might take ten minutes between shots" | B (as cited) |
| ranks for constant fire | 6 proposed, 10 needed | PARKER p.19 | "argued that six rotating ranks of musketeers could replicate the continuous hail" ... "In the event, ten ranks were needed at first to maintain constant fire" | B (as cited) |
| why ten deep | reload = 9 ranks' firing | TURNER pp.215-16 | "after the first rank had fired their Guns, they could not be ready to fire again till the other nine ranks had all fired" | A |
| fire by rank, then back | — | BARRET bk 3 p.33 | "so retire, trailing his rest or forke by the stringe, and giuing place to others, go charge again" | A |
| file depth | 10 for the field | BARRIFFE ch. IV | "consisting (sometimes of 6. 8. or 10. men. on some occasions the Spaniards make them 12. deepe" ... "for service in the field ... 10. men is the fittest number" | A |
| pike length 1598 | 17-18 ft | BARRET p.34 | "a good Pike of ground Ashe, of seventeen or eighteen foote long at the least" | A |
| pike length 1677 | 16.5 ft | ORRERY p.27 | "sixteen Foot and a half ought to be the general length and standard of all the Pikes, as 'tis among the Switzers" | A |
| pike vs horse | 5 ranks of points | ORRERY p.27 | "an Enemies Cavalry will have as it were five Ranks at once to break, ere they can make their impression" | A |
| pike : shot | 1 : 2 | ORRERY p.25 | "Our Foot Soldiers generally are two thirds Shot, and one third Pikes" | A |
| match at night | betrays | ORRERY p.30 | "Marching in the Nights ... the Matches often discover you, and informs the Enemy where you are" | A |
| match in rain and wind | fails | ORRERY p.30-31 | "In wet weather ... the Rain often deads the Powder, and the Match too; and in windy weather, blows away the Powder, ere the Match can touch the Pan" ... "if they are to fight on a sudden, and in the Rain, you lose the use of your Small Shot" | A |
| firelock vs matchlock motions | one vs several | ORRERY p.30 | "with the Fire-lock you have only to Cock, and you are prepared to Shoot; but with your Match-lock, you have several motions" | A |
| match must be re-blown | — | ORRERY p.30 | "if you Fire not the Match-lock Musket as soon as you have blown your Match ... you must a second time blow your Match" | A |
| loose ball drops out | low aim fails | ORRERY p.31 | "if they aim low, the Bullet drops out ere the Musket is fired" | A |
| bore and charge | 10/lb, then 12/lb | TURNER p.175 | "the Estates of Holland to receive a Bullet, whereof ten were to be cast of one pound of Lead" ... "most allow twelve balls of one pound of Lead for a Musket" ... "A Musket requires the half weight of her ball in fine Powder, and two thirds of common Powder" | A |
| match carried | 3-4 yd | BARRET bk 3 | "some three or foure yards of match, in seuerall peeces hanging at his girdle, with one peece of match of a yard long in his left hand" | A |

### 27.3 What is disputed

- **What Graz's "PS" column measures.** The table's heading reads "penetration, steel target". Hall's text (¶12) calls it "the indenting test tabulated above". It may be the thickest mild-steel plate perforated, or the depth of a dent. Read as perforation, the column is self-consistent with the energies at the plate (derived): 1 mm ≤ ~300 J; 2 mm ≈ 600-650 J (RG 117 at 30 m, 660 J, perforated 2 mm; LG 1514 at 100 m, 606 J, only 1 mm); 3 mm ≈ 1,900-2,000 J; 4 mm ≈ 2,300-2,800 J, with scatter. Kalaus's German report (Krenn ed. 1989, pp. 41-113) settles this and was not reached.
- **Modern powder vs period powder.** Graz used modern hunting powder at the charge that worked best (~1/3). Period writers load 1/2 (fine) to 2/3 (common) of the ball's weight, which implies weaker powder. Hughes's 320 m/s (no source, KRENN n.10) is the low view. Muzzle velocity with period powder is therefore 400-480 (B), not known (D at the low end).
- **Rate of fire.** No period trial timed a matchlock. Barwick's 40 an hour is an offer of a wager. Eltis's "one a minute" is unsourced as seen. De Gheyn's 30 commands give a drill tempo, not seconds. Reenactor timings (often 30-60 s) are D and were not used.
- **Misfire by lock.** No period count was found for matchlock, wheellock or early flintlock. Orrery gives only reasons (re-blowing, ash, wind, rain, the ball dropping out). Graz bypassed the locks with electric ignition.
- **Barwick against Smythe.** Each is a partisan, Barwick for the gun and Smythe for the bow. Barwick's 200/400/600 yd lethal ranges are a claim. Graz's ~600-1,200 J at 100 m and the plate figures put "proof" armour safe well inside 200 yd. Smythe's 8-10 score (150-180 m) is the outer limit of volleys allowed, not of effect.
- **Six ranks or ten.** Parker reports the 1594 proposal of six and "ten at first"; Barriffe in 1635 still says ten "for service in the field"; Turner in the 1670s-80s argues for six or five and gives the ten-deep reason. The fall in depth may come from faster loading (cartridges, Orrery), or from volley by several ranks at once (the Swedish practice), or both.
- **Lb.** The pound in Turner's "ten to the pound" may be Dutch (~494 g), which would make the ball ~49 g, not 45 g.

### 27.4 The rule, stated generally, with data keys

1. **Ball flight.** Use the napoleonic sphere law unchanged (`drag = "sphere"`). Graz is the check: v(30 m)/v0 ≈ 0.84-0.88 and v(100 m)/v0 ≈ 0.59-0.66 for 17-32 g balls. The spent rule (docs/49 §1) applies as is.
2. **The gun.** Its dispersion is small (~1.5-2 mrad), and the man's hold and the want of sights dominate. Keep the napoleonic `dispersion_mrad` fitted to the man, with the gun's part as a floor.
3. **The lock.** `lock = "match" | "wheel" | "flint"` decides:
   - (a) the dry stoppage chance;
   - (b) the rain factor (match worst: rain also puts out the match);
   - (c) a wind chance of a pan blown dry or an early discharge (match);
   - (d) `match_glow`, a light source visible at night (a sense cue, docs/49 §9.2 style);
   - (e) a re-blow delay if the man holds fire longer than `match_hold_s`.
   None of these changes the ball.
4. **Loading.** `reload_s` is set by drill and by cartridge or flask (Orrery: the cartridge saves motions). A "loose ball" without wadding gives a chance that the ball drops out when the man aims low.
5. **Fire by rank (countermarch).** A file of n ranks keeps up continuous fire if each rank's fire-and-retire time t satisfies n·t ≥ `reload_s` + t (TURNER's reason). The doctrine key is `fire_by_rank` with `ranks_for_continuous_fire`, and the interval follows from `reload_s / (n-1)`. With reload 60 s and 10 ranks this is ~6.7 s per rank (derived D).
6. **Ball against plate.** The ball's energy over the plate (normal impact × cos, glance as docs/49 §4) must exceed `E_ball(t) = E1_ball·(t/1 mm)^n_ball`. Mild steel: E1 ≈ 160 J, n ≈ 2 (fit to Graz read as perforation; 27.3). Hardened ("proof") plate: a 2.8-3 mm plate stopped 907 J. Treat proof as a pass/fail attribute, `proof = "pistol" | "carbine" | "musket"`: the item stops what it was proved against at the proof range (assumed ~10 m), and is perforated by heavier balls at the energy the curve gives × a hardness factor ≥ 1.4 (D).
7. **Pike.** Reach = `pike_length_m` ahead of the front rank. With `rank_m` 0.9 the k-th rank's point is `pike_length_m - (k-1)·0.9` ahead, and ranks with points ahead of the front man count against a horse (ORRERY). A body counts as "unbroken against horse" while its angles are guarded (ORRERY p.25: his horse broke in "by the Angles").

| key | unit | default | range | grade | note |
|---|---|---|---|---|---|
| `bullet_kg` (exists), arquebus/caliver | kg | 0.017 | 0.011-0.020 | A | KRENN T1 |
| `bullet_kg`, musket c.1600-1640 | kg | 0.040 | 0.030-0.049 | A | KRENN T1; TURNER p.175 (10-12/lb) |
| `ball_diameter_m` (exists) | m | from mass (lead sphere) | — | A | windage 0.5-1.3 mm (KRENN) |
| `muzzle_v` (exists) | m/s | 450 | 385-533 (modern powder); 320-480 with period powder | A / D | KRENN ¶18; 27.3 |
| `cartridge_kg` / charge | kg | 0.5 × ball (fine), 0.67 × ball (common) + priming | 0.33-0.67 × ball | A | TURNER p.175; KRENN ¶5 |
| `smoke_kg` (exists) | kg | 0.56 × charge | — | A (chemistry, docs/07 §1.6) | larger than 1806 per shot: more powder per ball |
| `dispersion_mrad` (exists) | mrad | 8.5 (napoleonic man+gun) | gun alone 1.5-2.0 | T / D | KRENN T2 (gun part) |
| `reload_s` (exists), musket, matchlock, flask/bandolier | s | 60 | 40-120 (drill); up to 600 untrained | B / D | ELTIS (as cited); BARWICK 90 s for a caliver |
| `reload_s`, firelock with cartridge | s | 30 | 20-45 | D | ORRERY (fewer motions), docs/07 §1.4 for 1790s |
| `lock` | enum | "match" | match / wheel / flint | A | KRENN ¶6 |
| `rounds_per_stoppage` (exists), match, dry | rounds | 6 | 3-10 | D | no period count; Orrery's reasons |
| `rain_misfire_mult` by lock | factor | match 2.0, wheel 1.2, flint 1.0 | match 1.5-4 | D | ORRERY pp.30-31; docs/07 §1.5 rain rule |
| `wind_pan_fail_p` (match) | per pull in high wind | 0.1 | 0-0.3 | D | ORRERY p.30 |
| `match_glow_visible_m` | m | 300 | 100-1,000 | D | ORRERY p.30 (no distance given) |
| `match_hold_s` before re-blow | s | 20 | 10-60 | D | ORRERY p.30 |
| `loose_ball_drop_p` (aimed below horizontal, no wad) | per shot | 0.1 | 0-0.3 | D | ORRERY p.31 |
| `balls_per_load` | count | 1 | 1-6 at close range | A | ORRERY p.30; Champlain via KRENN ¶17 |
| `E1_ball_mild_j`, `n_ball` | J; — | 160; 2.0 | 100-300; 1.6-2.8 | D (from A) | 27.3 caveat |
| `proof` on an item | enum | none | pistol / carbine / musket | A | TURNER pp.169-70; LEE |
| breastplate `thickness_mm` | mm | 3.0 | 2-4 (infantry); heavier cavalry plate not measured here | A / B | KRENN ¶13 |
| `pike_length_m` | m | 5.0 | 4.6 (15 ft) - 5.5 (18 ft) | A | BARRET p.34; ORRERY p.27 |
| `rank_m` (exists) | m | 0.9 (3 ft, order) | 0.9-1.8 (6 ft marching) | A | TURNER p.212; ORRERY p.27 |
| `file_depth` | men | 10 (1600-35); 6 (1660-80) | 5-12 | A | BARRIFFE; TURNER |
| `ranks_for_continuous_fire` | ranks | 10 (c.1600), 6 (later) | 5-10 | A / B | TURNER; PARKER |
| `pike_share` | fraction of foot | 0.33 (1670s) | 0.33-0.5 (to source for 1600) | A | ORRERY p.25 |
| `volley_open_m` (doctrine) | m | 35 (veterans) | 15-180 | A | SMYTHE fol.15v-16 |

### 27.5 What would test it

- **Training field, no enemy: the Graz frame.** Fire a matchlock with a 17 g ball and a musket with a 30 g ball from a rest at a 167 × 30 cm board at 100 m, gun dispersion only. Bands:
  - velocity at 30 and 100 m within ±5 % of KRENN T1 (LG 1514 378/264; RG 33 394/287);
  - hits 50-65 % for the matchlock and musket;
  - pistol at 30 m: 85-99 %.
- **Training field: plate.** A 9.5 g pistol ball at 8.5 m against a 3 mm hardened item (`proof = "pistol"`): no wound beyond a bruise. A 27 g musket ball at 9 m against 3 mm mild steel over linen: through, with a small wound.
- **Training field: the countermarch.** Musketeers 10 deep, then 6 deep, with `reload_s` 60. Band: continuous fire (no gap > `reload_s/(n-1)` + 2 s) at 10 deep. At 6 deep, gaps appear unless `reload_s` ≤ 40.
- **Training field: rain and night.** The same company in rain at 4 mm/h with match and with flint. Band: match fails at least twice as often (ORRERY; D). By night, matches seen at ≥ 100 m by the watching side.
- **Training field: horse at pikes.** A squadron charges a 10-deep pike block with `pike_length_m` 5.0 and `rank_m` 0.9. Bands: 5 ranks' points ahead of the front; the horse stops or swerves unless the block is already broken or an angle is open (ORRERY p.25).
- **A battle (held out):** from the source list that follows this sheet (B5's choice). Useful when it comes: Orrery's own 1651 Irish fight (ORRERY p.25: twelve "handed" pikes without shot charged his horse, which had already routed the enemy's horse and shot, and did him more harm than the rest of the fight; it broke in at the angles). It is a small action with a commander's own account, and a band could be that a pike body without shot stands against horse while its angles hold.

### Not reached

- Kalaus, "Schießversuche ...", in Krenn (ed.), *Von alten Handfeuerwaffen* (Graz 1989), pp. 41-113: no open copy found. It would settle the "PS" column and give the gelatin and soap data in full.
- Krenn, *Zeitschrift für historische Waffen- und Kostümkunde* 32 (1990); Krenn/Schmidl, *Military Illustrated* 33 (1991): not searched.
- B. S. Hall, *Weapons and Warfare in Renaissance Europe* (1997): no archive.org copy found (title and full-text search). Its pages on misfire and rate (pp. 134-56, 176-79 as cited by Chase) not seen.
- A. Williams, *The Knight and the Blast Furnace* (2003), and Williams 1986 (*Metals and Materials* 2): no open copy. No published plate-thickness vs musket-ball figure was reached beyond Graz. Museum proof-mark pages (Met, Worcester) refused automated fetch (429/403).
- Parker's quotation of the 1594 letter itself: only snippets seen (lending copy). The letter (Koninklijk Huisarchief) is not reached.
- Elton (1650), Hexham (1637: OCR read for depth only, "ten deepe"), Venn (1672): not read for timings. Markham (1625): OCR unusable.
- Any period count of misfires by lock, or a period timing of the loading drill: none found.
- Match burn rate (length per hour) and smoke per shot by observation for 1600: not found. Use chemistry.


## 28. Hand-thrown missiles and the sling

**For the mechanism** (docs/49 §2 and §10: the arced-missile law takes any missile by its mass, frontal area, Cd and launch speed, and protection by stop energy). What the sources give:

(a) **A javelin's range is set by its launch speed, not by drag.** At 13-28 m/s a 0.3-2 kg shaft loses only 2-7 % of its range to air (§28.3). So a measured range gives the launch speed directly, and a launch speed gives the range. This check holds: Milks's measured mean release speed of 15.85 m/s and her mean distance throw of 26.3 m fit each other within 1 %, although they come from different throws.

(b) **The throwing loop (amentum, ankyle) adds about 25 % to the launch speed and 40-58 % to the range.** This comes from two independent modern series (Murray et al., as cited; Klejnowski, measured). Reffye's fourfold gain (20 m to 80 m, docs/43 §8 [GAR]) is not reproduced and is doubted in print.

(c) **The light javelin carries 60-130 J at every range it reaches; the heavy pilum carries about 150-200 J.** At 5 m a pilum went cleanly through 2 cm of plywood. The leaf-headed javelin penetrates "several times" less than a long narrow head. No trial against a bronze-faced aspis was reached.

(d) **The sling outranges the hand-thrown missile by 3-6 times and outranged the Persian bow** (Xenophon, a participant). The only measured sling speeds reached (30-40 m/s, Richardson, as cited) are too low to give the ranges reported. The sling's launch speed is the weakest number on this sheet.

### 28.1 The engineer's table

| quantity | value (range) | unit | conditions | grade | key |
|---|---|---|---|---|---|
| Light javelin, length | ~1.15 (0.9-1.8) | m | Polybius: velite's shaft "about two cubits", head "a span". Gardiner: athletic javelin "nearly equal to the height of a man". Klejnowski's replica 1.15 m | B (A for Polybius as a contemporary) | POLYB, GAR, KLEJ |
| Light javelin, shaft diameter | "a finger's breadth" (~15-20 mm, D) | mm | Polybius 6.22; Gardiner p. 249 | B (D for mm) | POLYB, GAR |
| Light javelin, head mass | 77 (max 128) | g | 16 unbroken velite heads, Šmihel hoard | B as cited by KLEJ (Horvat 2002), not verified | KLEJ |
| Light javelin, total mass | 0.30-0.50 | kg | Klejnowski's replica 495 g with a head made heavy on purpose (210 g). With a 77 g head, ~0.35 kg (D, derived) | B (replica) / D | KLEJ |
| Pilum, heavy (tanged) | 1.9 kg, 2.13 m, shaft 32 mm, iron 75 cm | — | Junkelmann's Oberaden-type replica. Originals "between 1 and 3 kg" | B | JUNK p. 187 |
| Pilum, light (socketed) | 1.3 kg, 2.05 m | — | replica | B | JUNK p. 187 |
| Release speed, modern elite, 800 g javelin | 24.8-29.6 | m/s | eight studies, with run-up | B as cited by CHOW, not verified | CHOW |
| Release speed, throwers without a run-up (seated) | 9.1-14.7; angle 29.6-35.8° | m/s | wheelchair athletes, 600/800 g javelin, 8.8-27.1 m | B | CHOW |
| Release speed, trained throwers, heavy spear | 15.85 (11.8-20.1) | m/s | 760-800 g Schöningen replicas, aimed throws, n=19 | B | MILKS Table 1 |
| Light javelin, range by hand | 31.7 ± 1.3 standing (max 34.4); 35.5 with a 4 m run (max 37.2) | m | 495 g, 1.15 m, one practised thrower | B (one thrower) | KLEJ |
| Light javelin, range with the loop | 49.2 ± 1.3 standing (max 51.6); 53.8 with a run (max 56.1); record 60.5 with a light wind behind | m | same, loop straight along the shaft (method B) | B | KLEJ |
| Range, beginners | "did not exceed 20 m" by hand; 31 m with the loop | m | Murray's beginners | B as cited by KLEJ fn 57, not verified | KLEJ |
| Gain from the loop | range +58 %, speed +26 % | — | Murray et al. 2010, Greek athletic javelin, no run-up | B as cited by KLEJ, not verified | MURRAY |
| Launch speed implied by the ranges | 17 (hand) / 22 (loop) / 23 (loop, run). Beginners 13.5 / 17 | m/s | point-mass model, release at 1.8 m, Cd 1.3 on 20 mm, best angle (this sheet's calculation) | D (derived from B) | KLEJ |
| Pilum, greatest range | 22 (heavy) / 26 (light) | m | Junkelmann's group. "Rarely" opened at much over 20 m | B | JUNK p. 188 |
| Pilum launch speed implied | ~14 (heavy, ~190 J) / ~15.5 (light, ~155 J) | m/s | as above | D (derived) | JUNK |
| Light javelin with loop, practised thrower | "about 70 m" | m | his statement, no trial given | B (statement) | JUNK p. 192 |
| Javelin drag coefficient | 1.3 at 0° incidence; ~2.0 at 10°; ~4.5 at 18° | — | modern women's javelin, 2.21 m, 24.7 mm, on the frontal area at the greatest diameter, 25 m/s. Read off Fig. 10a | B | SEO |
| Hit rate, aimed spear | 25 % at 10 m and 15 m; 17 % at 20 m | — | trained javelin athletes, hay-bale target, 102 throws | B | MILKS Table 2 |
| Impact energy, aimed spear | 108 (71-179); up to 444 | J | 760-800 g spear | B | MILKS Table 1 |
| Rate, pilum | one per 3-4 s per man, with the second rank handing forward | s | Junkelmann's trials | B | JUNK p. 190 |
| Rank interval to throw a pilum with force | ≥ 3 | m | otherwise the butt strikes the man behind | B (trial claim) | JUNK p. 189 |
| Javelins carried | 2 pila (legionary); 2-5 light javelins held with the shield grip | — | Polybius; Junkelmann | A / B | POLYB 6.23, JUNK p. 192 |
| Pilum vs board | at 5 m, through 2 cm plywood or 3 cm spruce "glatt" (cleanly) | — | 1.9 kg tanged pilum, ~190 J (D) | B | JUNK p. 187 |
| Pilum vs scutum | goes through at short range, but "so knapp" (only just) that the man is rarely hurt | — | statement after the trials | B | JUNK p. 175 |
| Spear vs mail over a cushion | a hard throw at the closest range burst butted (unriveted) mail; head 4 cm into the cushion (12 cm + 3 cm into the floor without mail) | — | one trial; riveted mail judged stronger | B (single trial) | JUNK p. 166 |
| Light javelin vs 12 mm three-ply oak shield and 0.8 mm bronze plate | penetrated at 15 and 25 m without the loop. Long narrow heads "several times" deeper than a leaf head. Loop adds >30 % penetration (polystyrene) | — | Table 1 values not in the text reached | B (numbers not reached) | KLEJ |
| Aspis facing | bronze ≤0.5 mm over ~2 cm of wood (poplar or willow) | mm | Seiterle 1982 / Blyth 1982 | C as cited, not verified | — |
| Sling bullet (lead glans) mass | 20-50 | g | "dattelkernförmig" (date-stone-shaped) | B | JUNK p. 193 |
| Sling stone | 60 g to 120 m "after only a couple of tries", 80 cm sling | m | Klejnowski fn 46 | B (one man, anecdotal) | KLEJ |
| Sling launch speed | 30-40 | m/s | Royal Armouries tests | C as cited (tDAR summary), not verified | RICH |
| Sling launch speed implied by ranges | ≥44 for 120 m (60 g stone). ≥50 for 178 m (30 g lead, Vegetius' 600 ft) | m/s | model, Cd 0.5 (D) | D | — |
| Sling range | "over 300 m" (Junkelmann, statement). Practice at 600 Roman ft (~178 m) for archers or slingers | m | — | B / B | JUNK p. 193, VEG 2.23 |
| Sling vs bow and hand-sling, 401 BC | Rhodian lead outranges Persian stones "twice as far", and the Persian bowmen; Greek javelin-men "could not throw far enough" | — | Xenophon, participant | A (events) | XEN-AN |
| Skin perforation (energy density) | 0.13-0.19 | J/mm² | human lower limbs; .177/.22 pellets and .38 lead bullet at 101/75/58 m/s. Energies computed here from the abstract | B (D for the conversion) | DIMAIO |

**The middle values an engineer would start from:**

- **Peltast javelin:** 0.35 kg, 1.2 m, 18 mm shaft, Cd 1.3 point-first (up to 4 when badly thrown). Launch speed 17 m/s by hand (~50 J) and 22 m/s with the loop (~85 J). Greatest range ~32 m by hand and ~50 m with the loop. Aimed hits on a man-sized mark ~1 in 4 inside 15 m.
- **Pilum:** 1.9 kg at 14 m/s (~190 J), 22 m.
- **Sling, lead:** 30 g at 40-50 m/s (24-38 J), 130-180 m. Stone: 60 g at ~44 m/s.

### 28.2 Sources and quotations

**Keys**

- GAR = E. N. Gardiner, "Throwing the javelin", *JHS* 27 (1907) 249-273, https://archive.org/download/journalofhelleni27sociuoft/journalofhelleni27sociuoft_djvu.txt . B. Already in docs/43 §8 for Reffye/Jüthner (pp. 257-258); not repeated here.
- POLYB = Polybius, *Histories* 6.22-23, tr. Shuckburgh, Perseus:text:1999.01.0234, https://www.perseus.tufts.edu/hopper/text?doc=Perseus%3Atext%3A1999.01.0234%3Abook%3D6%3Achapter%3D22 . A for what he saw of the Roman arms (contemporary; translation).
- JUNK = M. Junkelmann, *Die Legionen des Augustus* (Mainz 1986), pp. 166, 175, 186-193, https://archive.org/details/die-legionen-des-augustus-1986 (text: `Die Legionen des Augustus (1986)_djvu.txt`). B (published experimental archaeology, replicas thrown by his group).
- KLEJ = G. Klejnowski, "Hasta Velitaris: the first edge of the Roman army", *Res Militaris* II (Kalisz-Warszawa 2015), English version, https://archive.org/details/hasta-velitaris-the-first-edge-of-the-ro . B (published experiment, one experienced thrower, 4 × 20 throws per method). The English text reached has no page numbers: cite by section ("The impact of amentum on weapon range", "Penetration capabilities"). Table 1 is an image, not reached.
- MURRAY = S. R. Murray, W. A. Sands, N. A. Keck, D. A. O'Roark, "Efficacy of the Ankyle in Increasing the Distance of the Ancient Greek Javelin Throw", *Nikephoros* 23 (2010) 43-55. **Not reached**: as cited by KLEJ.
- MILKS = A. Milks, D. Parker, M. Pope, "External ballistics of Pleistocene hand-thrown spears", *Sci. Rep.* 9 (2019) 820, https://pmc.ncbi.nlm.nih.gov/articles/PMC6347593 . B.
- CHOW = J. W. Chow, A. F. Kuenster, Y.-T. Lim, "Kinematic analysis of javelin throw performed by wheelchair athletes of different functional classes", *J. Sports Sci. Med.* 2 (2003) 36-46, https://jssm.org/jssm-02-36.xml-Fulltext . B. Its list of elite speeds is as cited; the authors' citations do not all match their reference list.
- SEO = K. Seo et al., "Measurement of aerodynamic force and moment acting on a javelin using a magnetic suspension and balance system", *Sci. Rep.* 13 (2023) 391, https://pmc.ncbi.nlm.nih.gov/articles/PMC9829668/ . B. The values were read off Fig. 10a (±0.1).
- XEN-AN = Xenophon, *Anabasis* 3.3.7, 3.3.16-17, 3.4.16, tr. Brownson, Perseus:text:1999.01.0202, https://www.perseus.tufts.edu/hopper/text?doc=Perseus%3Atext%3A1999.01.0202%3Abook%3D3%3Achapter%3D3%3Asection%3D16 . A for events (a participant; translation).
- VEG = Vegetius, *Epitoma rei militaris* 2.23, Latin text, https://www.thelatinlibrary.com/vegetius2.html . B (late compiler of older practice).
- RICH = T. Richardson, "Ballistic testing of historical weapons", *Royal Armouries Yearbook* 3 (1998) 50-52, and "Ballistic testing of the sling", ibid. 44-49. **Not reached**. Summary in the tDAR record: https://core.tdar.org/document/415995/ballistic-testing-of-historical-weapons . C as cited.
- DIMAIO = V. J. DiMaio et al., "Minimal velocities necessary for perforation of skin by air gun pellets and bullets", *J. Forensic Sci.* 27 (1982) 894-898, abstract PMID 7175470 (https://pubmed.ncbi.nlm.nih.gov/7175470/). B (abstract read).

| quantity | value | source with page | quotation | grade |
|---|---|---|---|---|
| Velite javelin | 2 cubits, finger thick, head a span | POLYB 6.22 | "The spear of the velites has a wooden haft of about two cubits, and about a finger's breadth in thickness; its head is a span long, hammered fine, and sharpened to such an extent that it becomes bent the first time it strikes" | A |
| Athletic javelin | ~man's height, finger thick | GAR p. 249 | "a straight pole, in length nearly equal to the height of a man, though [occas]ionally longer, and about the thickness of a finger" | B |
| What the loop does | spin, carry | GAR p. 251 | "it enabled the thrower to give a rotatory motion to the javelin, which not only helped it to keep its direction ... but also increased its carry and its penetrating power" | B (claim) |
| Greek javelin lighter than 800 g | — | GAR p. 258 | "The old Greek javelin must have been a much lighter weapon." | B (inference) |
| Pilum mass, length | 1.9 kg, 213 cm, shaft 3.2 cm | JUNK p. 187 | "Unsere Zungenpila haben eine Gesamtlänge von 213 cm ... auf den 3,2 cm starken Schaft ... Das Gewicht liegt bei 1,9 kg." | B |
| Pilum vs board | 5 m | JUNK p. 187 | "daß das oben beschriebene Zungenpilum auf eine Entfernung von 5 m eine 2 cm starke Sperrholzwand oder eine 3 cm starke Fichtenholzwand glatt durchschlägt" | B |
| Pilum ranges | 26 / 22 m | JUNK p. 188 | "Die Höchstreichweite, die wir mit dem leichten Pilum erzielten, lag bei 26 m, mit dem schweren Pilum bei 22 m." | B |
| Rank interval | ≥3 m | JUNK p. 189 | "braucht der Soldat einen Gliederabstand von wenigstens 3 m, um das Pilum mit Wucht schleudern zu können" | B |
| Rate | 3-4 s | JUNK p. 190 | "daß ein Mann in dieser Weise alle drei bis vier Sekunden ein Pilum abschleudern kann" | B |
| Pilum vs scutum | only just through | JUNK p. 175 | "Volltreffer mit Ballistageschossen oder schweren Wurfspeeren wie dem pilum können den Schild auf kurze Entfernung durchdringen, die letzteren aber so knapp, daß der Mann selbst nur in Ausnahmefällen eine Verletzung davonträgt." | B |
| Spear vs mail | 4 cm into the cushion | JUNK p. 166 | "Ein wuchtiger Speerwurf aus kürzester Entfernung durchschlug den Panzer, der die Spitze, nachdem sie ein 4 cm tiefes Loch in das Kissen geschlagen hatte, zurückfedern und abprallen ließ." | B |
| Light javelin with loop | ~70 m | JUNK p. 192 | "Ein geübter Schleuderer konnte einen solchen leichten Speer mit Hilfe der Schlaufe etwa 70 m weit werfen, also zweieinhalbmal so weit wie das pilum" | B (statement) |
| Glandes | 20-50 g; >300 m | JUNK p. 193 | "dattelkernförmig gegossene Bleigeschosse (glandes) von 20-50 g Gewicht" ... "ihrer hohen Reichweite, die mit über 300 m die des Bogens weit übertrifft" | B (statement) |
| Replica | 495 g, 115 cm | KLEJ, "The impact of amentum" | "The overall javelin weight was 495 g and the total length — 115 cm. The weight of the head was 210 g, and the 90-centimeter shaft was made from beech wood" | B |
| Range by hand / loop | 31.7 / 49.22 m | KLEJ, same | "For all series of standing throws the average distance was 31.7 +1.3 m, and the maximum distance —34.4 m." ... "for technique B the average range rose to 49.22 + 1.3 m, i.e. by 55.28% (maximum distance —51.6m)" | B |
| Murray's gain | +58 %, +26 % speed | KLEJ, "Previous experiments" | "Murray found that by using the amentum the javelin range increased by 58%. And the prolonged contact between the hand and the weapon shaft led to a 26% increase in velocity" | B as cited |
| Reffye doubted | — | KLEJ, same | "The credibility of the experiment referred to by Gardiner, which had been conducted by general Reffye at the request of Napoleon III, seems highly questionable." | B |
| Head masses | 77 g | KLEJ fn 21 | "The average weight of heads found at Šmihel ... (16 pieces in total), is 77 g (and the maximum weight — 128 g)." | B as cited |
| Shield target | 12 mm oak | KLEJ, "Penetration capabilities" | "The target imitating a shield was made from three layers of oak strips ... with a total thickness of 12 mm" | B |
| Spear release speed | 11.8-20.11 m/s | MILKS, Results: Velocity | "Release velocities ranged from 11.8–20.11 m/s (Table 1)." | B |
| Seated throwers | 9.1-14.7 m/s | CHOW, Results | "the average speeds of release and the average angles of release for different classes ranged from 9.1 to 14.7 m·s-1 and 29.6° to 35.8°, respectively" | B |
| Cd reference area | max. section | SEO, Results, Eq. 1 | "A is the cross-sectional area at the maximum diameter" | B |
| Sling vs Persians | twice as far | XEN-AN 3.3.16-17 | "their missile carries no less than twice as far as those from the Persian slings. ... For the latter have only a short range because the stones that are used in them are as large as the hand can hold; the Rhodians, however, are versed also in the art of slinging leaden bullets." | A |
| Sling vs bow | farther | XEN-AN 3.4.16 | "the Rhodian slingers carried farther with their missiles than the Persians, farther even than the Persian bowmen" | A |
| Javelin-men outranged | — | XEN-AN 3.3.7 | "the Greek javelin-men could not throw far enough to reach the enemy's slingers" | A |
| Practice range | 600 ft | VEG 2.23 | "ita ut sexcentis pedibus remouerentur a signo, ut sagittis uel certe lapidibus ex fustibalo destinatis signum saepius tangerent" | B |
| Sling speed | 30-40 m/s | RICH (tDAR summary by J. Whittaker) | "Compared to spear 12.5 m/sec, slings and bows in 30-40s m/sec, arquebus bullet ca 400 m/sec." | C as cited |
| Skin | 101 / 75 / 58 m/s | DIMAIO abstract | "Caliber .177 air gun pellets weighing 8.25 grains required a minimum velocity of 101 m/s (331 ft/s) to perforate skin." | B |

### 28.3 What is disputed

1. **How much the loop gives.** Reffye: ×4 in range. Jüthner: ×2.6 for a novice (GAR, as cited). Murray: +58 %. Klejnowski: +43-55 %. Harris (1963): +25 %, which he himself thought a failure of method (as cited by KLEJ). Klejnowski's note: the better a man throws by hand, the smaller the gain. Reffye's 20 m by hand is a beginner's throw (~14 m/s); his 80 m with the loop needs ≥28 m/s, an elite modern release speed. **Use +25 % speed (×1.5 range) and treat Reffye as an outlier.**
2. **Whether drag matters for a javelin.** For a 0.4 kg, 20 mm shaft at 22 m/s, this sheet's point-mass model gives greatest ranges of 51.1 m (no drag), 49.9 m (Cd 1.3) and 47.3 m (Cd 4.5). So Cd cannot be fitted from any range reached, and does not need to be. SEO's Cd is for a modern javelin built to fly; an ancient shaft's Cd is not measured. KLEJ reports a wrongly bound loop making the shaft "swing and fall side-first", which is the case where Cd 4+ applies.
3. **Sling speed.** RICH's 30-40 m/s (as cited) gives only 80-130 m for a 30 g lead bullet (model). That cannot give Vegetius' 600 ft (≥50 m/s needed), KLEJ's 120 m stone (≥44 m/s) or Junkelmann's "over 300 m". The tDAR summarist also doubts RICH's low atlatl speeds. Skov's thesis (UNL 2013) says earlier work "significantly underestimated" sling velocity, but it was not reached.
4. **The aspis against a javelin.** No trial was reached. The pilum's ~190 J went cleanly through 2 cm of plywood at 5 m. The light javelin's 50-120 J went through 12 mm of oak ply at 15-25 m with a narrow head, but the depths were not reached. A broad leaf head penetrated "several times" less. The aspis (≤0.5 mm bronze over ~2 cm of poplar or willow, curved; as cited) is probably not pierced deeply by a peltast's leaf-headed akontion. This agrees with Xenophon's Lechaeum account, where the losses came on the unshielded right side (docs/43 §8). This is an inference (D), not a measurement.
5. **Mail.** Junkelmann's spear burst butted mail at the closest range; riveted mail was not tested against a throw.

### 28.4 The rule, stated generally, with data keys

1. A thrown or slung missile is a J1 missile: mass, frontal diameter, Cd on the frontal area, launch speed. The greatest range follows; it is not given as data. A javelin's launch speed is that of the man (`launch_speed_m_s`), times `loop_speed_factor` if the weapon has a throwing loop.
2. A javelin thrown point-first has Cd ≈ 1.3. A throw that fails (beginner, wrongly bound loop) tumbles: Cd ≈ 4 and the point does not lead. The point leads with probability `point_first_p`.
3. Arrival against a shield: perforation if the arrival energy exceeds `stop_energy_j` for that shield and head type. A leaf head needs ~3× the energy of a narrow (pilum-type) head (`head_form_factor`). A missile stuck in a shield without passing through costs the bearer the shield's use with probability `shield_fouled_p`. That probability is high for a pilum or a long soft head, low for a leaf head (KLEJ, JUNK p. 189).
4. Rate and stock: `throw_interval_s` per throw, `throws_carried` per man. A rank behind throws only if the rank interval is ≥ `throw_rank_m`.
5. Spent: by energy density (docs/49 §1). Javelins and sling bullets are never spent in the air at the ranges they reach.

| key | unit | default | range | grade | note |
|---|---|---|---|---|---|
| `javelin.mass_kg` | kg | 0.35 | 0.25-0.5 | D (from B: KLEJ, POLYB, head 77 g) | peltast/velite light javelin |
| `javelin.calibre_mm` | mm | 18 | 15-22 | D (POLYB "finger") | frontal area for Cd |
| `javelin.drag_cd` | — | 1.3 | 1.2-4.5 | B (SEO, modern javelin) | 4+ if tumbling |
| `javelin.launch_speed_m_s` (by hand, practised) | m/s | 17 | 13.5-20 | D derived from B (KLEJ; MILKS 11.8-20.1 measured) | beginners 13.5 |
| `loop_speed_factor` | — | 1.25 | 1.15-1.30 | B (KLEJ derived, MURRAY as cited 1.26) | Reffye's ×2 in speed rejected |
| `javelin.throws_carried` | — | 3 | 2-5 | B (JUNK p. 192) | Roman; Greek peltast not reached |
| `pilum.mass_kg` / `launch_speed_m_s` | kg; m/s | 1.9 / 14 | 1-3 / 13-16 | B / D | JUNK pp. 187-188 |
| `throw_interval_s` | s | 3.5 | 3-4 | B (JUNK p. 190) | with ammunition handed forward |
| `throw_rank_m` | m | 3 | ≥3 | B (JUNK p. 189) | pilum; light javelin not reached |
| `point_first_p` (practised, with loop) | — | 0.95 | 0.04-1 | D (KLEJ: wrong binding 1 in 25 point-first) | — |
| `stop_energy_j`, wooden ply shield 12-20 mm, narrow head | J | 150 | 60-200 | D (JUNK: 190 J through 20 mm plywood; KLEJ: 12 mm oak pierced at ≤120 J) | — |
| `stop_energy_j`, aspis, leaf head | J | 300 | 150-500 | D (the classical pack's 300 J stands; no trial) | test it |
| `shield_fouled_p`, pilum through | — | 0.8 | 0.5-1 | D from B (JUNK p. 189) | — |
| `sling.mass_kg` | kg | 0.030 (lead) / 0.06 (stone) | 0.020-0.050 | B (JUNK p. 193) | — |
| `sling.calibre_mm` | mm | 18 / 35 | — | D | — |
| `sling.drag_cd` | — | 0.5 | 0.4-0.6 | D (sphere-like; no source reached) | — |
| `sling.launch_speed_m_s` | m/s | 45 | 30-55 | D (RICH 30-40 C; ranges imply ≥44-50) | the weakest key |
| `aimed_hit_p` at 10-15 m, spear at a man-sized mark | — | 0.25 | 0.17-0.33 | B (MILKS Table 2) | aiming error source for J1 §3 |
| `SKIN_ENERGY_DENSITY` | J/mm² | 0.1 | 0.13-0.19 measured | B (DIMAIO, computed here) | the Sellier/Kneubuehl page was not reached |

### 28.5 What would test it

**Drill (no enemy).** Twenty men with 0.35 kg javelins throw at the greatest range by hand and with the loop. Expected: means ~32 m and ~49 m, the ratio 1.4-1.6 (KLEJ); a second series by "beginners", ≤20 m and ~31 m.

The same men throw aimed at a man-sized mark at 10, 15, 20 m. Expected: 25 %, 25 %, 17 % (MILKS).

A company of pilum-armed men, eight deep, throws on one front. Expected: all pila gone in ~25 s, ~7 pila per metre of front (JUNK p. 190).

Slingers against the same mark at 100 and 180 m: the range should be reached (VEG). Archers should not outrange them (XEN-AN 3.4.16).

**Battle.** Lechaeum (docs/43 §8). Peltasts with loops keep out of the hoplites' reach (~2 m spear; a sally of young men is caught at nothing). They throw from 20-50 m at a body whose shields face them, and from the right flank. The test: losses come mostly from hits on the unshielded side, and shields are rarely pierced. The ~250 dead come over a long time (Xenophon, A). If the model pierces shields freely at 40 m, `stop_energy_j` or the javelin's energy is wrong. Cunaxa's retreat (Anabasis 3.3-3.4) tests the sling against the bow and the javelin: Rhodian lead outranges both.

### 28.6 The answers to docs/49 §10 (J1's sources wanted), item by item

1. **Javelin mass and launch speed, with and without the loop.** Light javelin 0.30-0.50 kg (KLEJ replica 495 g; a
   77 g head from the Šmihel hoard, as cited by KLEJ, gives ~0.35 kg, D); 1.15 m (KLEJ), "about two cubits" (POLYB 6.22,
   A). Ranges measured: 31.7 m by hand and 49.2 m with the loop, standing (KLEJ, B, one thrower); launch speeds implied
   17 and 22 m/s (D, derived here); loop gain +26 % in speed and +58 % in range (MURRAY as cited by KLEJ, not verified).
   Pilum 1.9 kg, 22 m (JUNK pp. 187-188, B). Bertosa 2014 and Pritchett *GSW* V: not reached.
2. **Drag.** Cd 1.3 on the frontal area point-first, rising to ~4.5 at 18° incidence (SEO Fig. 10a, B, a modern
   javelin); at these speeds drag costs 2-7 % of range (D, this sheet's calculation). Whether the loop's spin steadies
   the shaft: claimed, not measured (not reached).
3. **Energy to pierce a hoplite's aspis.** Not measured. Nearest: a pilum at ~190 J (D) went "glatt" through 2 cm of
   plywood at 5 m (JUNK p. 187, B); a light javelin went through 12 mm oak and 0.8 mm bronze at 15 and 25 m without the
   loop (KLEJ, B; the depths are in an image table, not reached). Aspis facing ≤ 0.5 mm bronze over ~2 cm of wood
   (Seiterle and Blyth 1982, as cited, not verified, C). `stop_missile_j` 300 J stays D.
4. **Sling bullets.** Lead glandes 20-50 g (JUNK p. 193, B); launch speed 30-40 m/s measured (Richardson, as cited, C,
   not verified), but the reported ranges need ≥ 44-50 m/s (D). Cd of the almond shape: not reached (0.5 used, D).
   Skov 2013 and Richardson 1998: not reached.
5. **Crossbow bolt launch speed.** Not reached: no measured speed of a 15th-c. military crossbow was found; docs/42 §11
   stands.
6. **The archer's range-estimation error.** Not reached: no practice record giving an error at the butts was found.
   The rifleman's figures (§29: untrained median error 20 %, log-sd ~0.30) are the only measured ones and stay D for
   a man aiming by elevation.
7. **The interval between ranks.** For the pilum ≥ 3 m between ranks, or the butt strikes the man behind (JUNK p. 189,
   B, a trial claim); a throw every 3-4 s with the second rank handing forward (JUNK p. 190, B). For archers and
   slingers who shoot over one another: not reached. J1's finding that at 0.9 m only the front rank can throw agrees
   with Junkelmann for javelins.
8. **The skin threshold's page.** Sellier and Kneubuehl: not reached. DiMaio et al. (lower limbs; air-gun pellets and a
   .38 lead bullet at 58-101 m/s) give 0.13-0.19 J/mm² (B; the conversion to energy density is D, done here).

### Not reached

- Bertosa 2014 and Sekunda & Burliga (no peltast javelin mass).
- Pritchett, *GSW* V.
- Connolly, *JRMES* 8 (1997) 41-57.
- Harris, *G&R* 10 (1963) 26-36 (only as cited by KLEJ).
- Murray et al. 2010 and 2011 (only as cited).
- Blyth 1982 (Vatican aspis): no wood thickness from a source read; the facing thickness is as cited only.
- Hubbard & Rust 1984 (*J. Biomech.* 17: 769-776; coefficients paywalled; SEO used instead).
- Richardson 1998 (both papers), Skov 2013 (UNL thesis, blocked), Dohrenwend 2002, Korfmann 1973 (*Sci. Am.*, restricted).
- Sellier & Kneubuehl (page for 0.1 J/mm²; DiMaio used).
- Olynthus X (sling bullets, javelin heads: restricted).
- No measured speed for a 15th-c. crossbow (docs/42 §11 stands).
- No archer's range error at the butts, and no archers' rank interval.
- Klejnowski's Table 1 (penetration depths) is an image, not reached.


## 29. Sights and ranging by riflemen under stress

**For the mechanism** (docs/43 §11 Beersheba; docs/43 line ~2975; docs/49 §3 line ~80). Today the model draws a range estimate with a lognormal error (`RANGE_EST_BASE` 0.30 log-sd, `RANGE_EST_SKILL` 0.15 per unit of fieldcraft, both grade D; crates/effects/src/params.rs:83-84). Inside `BATTLE_SIGHT_MAX` (350 m, D) the man goes back to his weapon's `battle_zero_m`; beyond it, half the time he sets the range he judged (docs/43 line 2975-2979). The man has no sight that stays set. Grant's report says the Ottoman sights "were never lowered below 800 metres" (docs/43 line 2915, A). The sources below say:

(a) **The sight is a state, and the leader sets it.** In all three armies read, the leader sets the sight for fire beyond close range. The men set it on his order, and it stays set until a new order (MR 1909 paras 281-283; Schv 1909 §§147-150; FM 23-5 §82).

(b) **The drill expects men not to re-set it against a fast closing target, and that is safe only from a low setting.** All three drill books say the same thing. The British (Mk VII) say no change is needed within 700 yd against cavalry. The Germans say the same within 700 m. The US says hold the 300 yd battle sight against moving targets out to 600 yd. The trajectory tables show why: from a setting of 700 m or less, the bullet never rises above a rider. From 800 m or more it passes over him over most of the last 700 m.

(c) **A sight left high is reported again and again.** The men fail to lower it in the excitement: Boxers 1900, a US troop in peacetime field firing 1909, Mexican border 1915, Italians 1940, Germans at St Nazaire 1942, Ottomans at Beersheba 1917. The counter-case is men in a static defence "altering their sights" coolly (Nicholson's Nek 1899).

(d) **Range errors.** Untrained men judge range with a median error of about 20 % (log-sd about 0.30). Trained leaders get to 10-15 % (log-sd 0.12-0.18). The fractional error does not grow with range up to 1,300 yd. Today's 0.30 base value is supported.

The change proposed is in §29.4: a sight that stays set, with a reset that needs an order. The automatic return to the battle sight inside 350 m goes.

### 29.1 The engineer's table

| quantity | value (range) | unit | conditions | grade | key |
|---|---|---|---|---|---|
| Error of untrained men, by eye | mean 26.6 %, median 20 %; <1/3 within 10 %; 1/6 beyond 40 % | % of range | 4,472 estimates, 32 targets, 117-1,880 yd, US armour trainees c. 1943 | A | AMRL |
| Same, as log-sd | ~0.30 (0.28-0.33) (c) | ln units | median abs. 20 % / 0.674; mean 26.6 % / 0.80 | D from A | AMRL |
| Best 10 of 66 men | median error ≤13 % (best 6 %) | % | same | A | AMRL |
| Gain from the usual practice | none found over successive exercises | — | same | A | AMRL |
| Bias by target | sharp outlines (vehicles, conifers) under-estimated; half-hidden or low-contrast targets over-estimated; no effect of distance up to 1,300 yd | — | same | A | AMRL |
| British standard, privates | mean error ≤100 yd within 800 yd | yd | peacetime test, 4 objects 200-800 yd, 30 s each | A | MR1909 paras 304, 323-325 |
| British officers/NCOs | "about 20 per cent" falling to "about 10 per cent" with constant practice | % | same | A | MR1909 para 305 |
| US untrained (manual's claim) | average 15 % | % | by eye | A (claim, no data shown) | FM235 §124 |
| US field firing, squad and platoon leaders | mean abs. 13.9 %, median 11.9 %, log-sd 0.18, bias -4 % (c) | % | 28 estimates, 300-775 yd, one troop, 1909 (I computed these from his listed estimates) | A (participant report) | GLEAVES |
| US standards 1903 / 1981 | 1903: 10/15/20/25 % by marksmanship class (500-1,000 yd); 1981: ±20 % (50-3,000 m); USMC sniper 10 % | % | as cited | B | ARI |
| Who sets the sight | platoon leader (German) or fire-unit commander (British) chooses it; men set it on the order | — | collective fire beyond ~400 m / ~600 yd | A | SCHV §147-148; MR1909 paras 281-283 |
| Sight change on no effect | +/-200 m if no effect, 100 m if poor, 50 m to fine-tune | m | German collective fire | A | SCHV §150 |
| When in doubt | take the shorter sight: overshooting "must be avoided at all costs" | — | German | A | SCHV §148 |
| Time to judge and set, in peacetime test | 30 | s | British test standard | A | MR1909 para 325 iii |
| No sight change needed vs cavalry | within 700 | m | German, S cartridge | A | SCHV §152 |
| Same, British | Mk VII: 600 yd (man on foot), 700 yd (mounted), aim at the ground line | yd | sight set at that range | A | MR1909 para 161 |
| US battle sight | 300 yd (274 m); used 0-600 yd and on moving targets | yd | M1 rifle 1940 | A | FM235 §§82, 157e |
| US .30 danger space | continuous to 700 yd (path ≤68 in) | — | M1, 2,700 ft/s | A | FM235 §132 |
| German lowest sight setting | Visier 400 (setting used for the 150 m practice; the trajectory table begins at 400) | m | Gew 98, S cartridge | A (inferred from two passages) | SCHV §23, §262 |
| Path height, sights 400-700 m | §29.2 table T1 | m | Gew 98, S, 900 m/s | A | SCHV §23 |
| Path height, sights 800-1,000 m | §29.2 table T1 (c) | m | drag law fitted to the §23 table | D from A | SCHV §23 |
| Path height, .303 Mk VII | §29.2 table T2 | in / m | Hythe range table, TSA's ordinate formula | A (with (c) values) | TSA |
| Ottoman 7.65 mm M1903 trajectory | not reached | — | — | — | — |

### 29.2 Sources and quotations

**Keys**

- MR1909 = War Office, *Musketry Regulations, Part I, 1909* (reprinted with amendments 1914). Full text: https://archive.org/download/musketry-regulations-part-1-1909-reprinted-1914/Musketry%20Regulations%20Part%201%20-%201909%20Reprinted%201914_djvu.txt (item `musketry-regulations-part-1-1909-reprinted-1914`). Used: paras 161 (pp. 63-64), 164-167 (pp. 64-65), 281-283 (p. 110), 301-325 (pp. 122-128). A.
- SCHV = *Schießvorschrift für die Infanterie* (21 Oct 1909), https://archive.org/details/schiessvorschrif00prus . The text is Fraktur and the OCR is badly garbled. I read §§22-24 from the page images (PDF pp. 26-28 = printed pp. 12-14). Printed page + 14 = PDF page, so §§147-152 (pp. 60-63) are PDF pp. 74-77. A.
- TSA = War Office, *Textbook of Small Arms 1929*, https://archive.org/download/textbooksmallarms1929/TextbookSmallArms1929_djvu.txt . Used: "Table for negative angle for ·303 Mk. VII" (about pp. 316-317) and Appendix I, "Range table of ·303 Mk. VII from Hythe firings" (pp. 371-372). A.
- FM235 = War Department, *FM 23-5, U.S. Rifle, Caliber .30, M1* (1940), https://archive.org/download/FM23-51940-nsia/FM23-51940_djvu.txt . Used: §82 (p. 136), §84 (p. 137), §86 (p. 138), §124 (p. 175), §132 (p. 186), §157e (p. 205). A.
- AMRL = Armored Medical Research Laboratory, Fort Knox, Project No. 6-1, "Study of Errors in Range Estimation with the Unaided Eye". Signed by Capt. A. Freedman; authority letter dated 24 Sep 1942; DTIC dates it 1945. DTIC AD0658582, https://archive.org/download/DTIC_AD0658582/DTIC_AD0658582_djvu.txt . Used: para 3 (Conclusions) and Appendix I. A (trial report of the time).
- ARI = T. J. Thompson, *Range Estimation Training and Practice: A State of the Art Review*, ARI Research Report 1333 (July 1982), DTIC ADA132616, https://archive.org/download/DTIC_ADA132616/DTIC_ADA132616_djvu.txt . B. Its sources (Bell 1903, Schmidt 1956, FM 21-2) were not read.
- GLEAVES = 1st Lt S. R. Gleaves, "Field Firing for Company and Troop", *Journal of the U.S. Cavalry Association* 20 (Sept 1909) pp. 265-274, https://archive.org/details/sim_armor_1909-09_20_74 . Troop C, 1st Cavalry, Camp Stotsenburg, 4 Apr 1909. A (the officer's own report of the exercise).
- GRANT, GUL = as in docs/43 §11 (Grant's report AWM4 10/4/10, PDF pp. 45-47, A; Gullett, *Official History* vol. VII p. 397, B).
- LANDOR = A. H. S. Landor, *China and the Allies* vol. I (1901) pp. 97-98, https://archive.org/details/chinaallies0001ahen . C (correspondent; the passage reads as hearsay).
- TIGER = *The Tiger Strikes* (Government of India, 1942) pp. 27-28, Nibeiwa, Dec 1940, https://archive.org/details/in.ernet.dli.2015.127324 . B/C (official popular account; the cause is a guess: "probably").
- STNAZ = Admiralty, *Battle Summary No. 12: The Attack on St. Nazaire* (1948) p. 15 n., https://archive.org/details/battlesummaryno12royalnavy . B for the summary; the claim is Newman's belief (D).
- MILCORR = *Military Correspondence, Reports and Orders* (1921) pp. 58-59, https://archive.org/details/militarycorresp00tenngoog . A teaching problem set on named border fights of 1915. C (whether the details are real is not shown).
- STEEVENS = G. W. Steevens, *From Capetown to Ladysmith* (1900) pp. 86-87, https://archive.org/details/fromcapetowntola00stee . C (correspondent in Ladysmith, not at Nicholson's Nek).
- BOGUS = A. von Boguslawski, *Tactical Deductions from the War of 1870-71* (tr. 1872) pp. 52-53, https://archive.org/details/tacticaldeducti00bogugoog . C (an illustrative case, not a reported fight).
- CAMPBELL = G. Campbell, *Verdun to the Vosges* (1916), https://archive.org/details/verduntovosgesim00campuoft , page not pinned. D (the writer's inference about Uhlans firing at his car, 1914).

**Table T1. Gew 98, S cartridge: mean height of the path above (−: below) the horizontal line of sight, metres.** Rows 400-700 are copied from SCHV §23 (p. 13; read from the page image; the table gives every 50 m, shown here every 100 m).

Rows 800-1,000 are marked (c). I computed them with a point-mass model, drag a = k·v², v0 = 900 m/s (SCHV §22). I fitted k to all 46 entries of the §23 table: k = 0.00115 /m, RMS misfit 0.02 m, worst 0.05 m. These rows are an extrapolation beyond the table, so D.

| sight | 100 | 200 | 300 | 400 | 500 | 600 | 700 | 800 m | max |
|---|---|---|---|---|---|---|---|---|---|
| 400 | 0.25 | 0.35 | 0.30 | 0 | (−0.6 c) | | | | 0.35 |
| 500 | 0.40 | 0.65 | 0.70 | 0.50 | 0 | | | | 0.70 |
| 600 | 0.50 | 0.90 | 1.10 | 1.10 | 0.70 | 0 | | | 1.15 |
| 700 | 0.70 | 1.25 | 1.65 | 1.75 | 1.55 | 1.00 | 0 | | 1.75 |
| 800 (c) | 0.92 | 1.70 | 2.27 | 2.61 | 2.64 | 2.29 | 1.45 | 0 | 2.67 |
| 900 (c) | 1.17 | 2.19 | 3.01 | 3.60 | 3.87 | 3.76 | 3.17 | 1.97 | 3.88 |
| 1000 (c) | 1.46 | 2.78 | 3.89 | 4.77 | 5.34 | 5.52 | 5.23 | 4.32 | 5.53 |

Danger space against a rider 2.4 m high, from the T1 model (c):
- Sight 700, aim at the ground line: the bullet never passes over him. This matches SCHV §152.
- Sight 700, aim at 1.2 m (the horse's chest): it passes over from 190 to 570 m.
- **Sight 800, aim at 1.2 m: it passes over from about 140 to about 720 m.**
- Sight 800, aim at the ground line: it passes over from 330 to 570 m.
- Sight 900, aim at 1.2 m: it passes over from 110 to 840 m.

**Table T2. .303 Mk VII: height above the line of sight, inches (metres).** The method is TSA's own ordinate formula, h(x) = x·(E_s − E_x)/95.5 in inches, with x in yards and E in minutes. The elevations E come from TSA App. I: 100 yd 3′, 200 7′, 300 11′, 400 15′, 500 19′, 600 25′, 700 32′, 800 40′, 900 49′, 1,000 60′.
- Values TSA prints itself are marked p. Its table shows the sight-1,000 column 187/214/220/205, sight-800 105 at 400 yd and 95 at 600 yd, sight-600 38/44/42, and sight-400 13/17.
- All other values are (c). TSA's own note says the formula takes the line of sight as the bore axis.

| sight (yd) | 100 | 200 | 300 | 400 | 500 | 600 | 700 yd |
|---|---|---|---|---|---|---|---|
| 400 | 13p (0.33) | 17p (0.43) | 13 (0.33) | 0 | −21 | −63 | −125 |
| 600 | 23 (0.58) | 38p (0.97) | 44p (1.12) | 42p (1.07) | 31 (0.79) | 0 | −51 |
| 800 | 39 (0.99) | 69 (1.75) | 91 (2.31) | 105p (2.67) | 110 (2.79) | 94/95p (2.39) | 59 (1.50) |
| 900 | 48 (1.22) | 88 (2.24) | 119 (3.02) | 142 (3.61) | 157 (3.99) | 151 (3.84) | 125 (3.17) |
| 1000 | 60 (1.52) | 111 (2.82) | 154 (3.91) | 187p (4.78) | 214p (5.46) | 220p (5.59) | 205p (5.21) |

**US .30 (M1, 2,700 ft/s).** Only one figure was read: the 700 yd path stays under 68 in (FM235 §132, A). A drag law fitted to that single point (c, D) gives these heights at 100-700 yd:
- 300 yd battle sight: 0.16 / 0.18 / 0 / −0.42 / −1.13 / −2.21 / −3.76 m.
- 800 yd sight: 0.90 / 1.65 / 2.21 / 2.53 / 2.55 / 2.20 / 1.39 m.

TM 9-1990 and the M2 ball range table were not reached.

**Quotations**

| quantity | value | source (page) | quotation (verbatim from the OCR; [ ] = my correction of an OCR error) | grade |
|---|---|---|---|---|
| no sight change vs a rush or cavalry | Mk VII: 600 / 700 yd | MR1909 para 161, p. 64 | "with Mark V[I]I ammunition the ranges are 600 and 700 yards respectively. It is therefore evident that against a rush of [s]avages or a charge of cavalry, effective fire can be maintained within these ranges without alteration of the backsight provided that the aim is taken at the ground line." | A |
| errors even at close range | >100 yd | MR1909 para 302, p. 122 | "Errors in sighting cause a greater loss of fire effect than personal errors in shooting, except at close range, but even within close range mistakes of more than 100 yards are not infrequently made in judging distance." | A |
| standard, privates | ≤100 yd | MR1909 para 304, p. 123 | "The mean error of private soldiers in judging distances within 800 yards range should not exceed 100 yards." | A |
| officers/NCOs | 20 % → 10 % | MR1909 para 305, p. 123 | "by constant practice, will reduce their mean error in judging distance from about 20 per cent. of the correct distance to about 10 per cent., but much depends on the local conditions" | A |
| sights set before the target appears | — | MR1909 para 281, p. 110 | "It will often be best to give orders for adjusting the sights first, so that there may be no necessity for the firers to remove their [e]yes from the target" | A |
| German: fast closing targets; cavalry | 700 m | SCHV §152, p. 63 | "Vor- und zurückgehende Ziele erfordern bei Bewegungen, die den vom Visier beherrschten Raum überschreiten, Visierwechsel. ... Sehr schnell sich vor- oder zurückbewegende Ziele bedingen weitgreifende Änderungen. Innerhalb 700 m ist gegen Reiterziele Visierwechsel nicht mehr erforderlich." (restored from Fraktur OCR; check against PDF p. 77) | A |
| German: shorter sight when in doubt | — | SCHV §148, p. 61 | "so ist es zweckmäßig, bei der Feuereröffnung das kürzere Visier zu wählen, damit ein Überschießen des Ziels, das unbedingt vermieden werden muß, nicht eintreten kann." (restored) | A |
| German: who judges | platoon leader + 2 estimators | SCHV §147, pp. 60-61 | "Am Schätzen beteiligt der Zugführer seine hierin zuverlässigsten Gruppenführer; außerdem hält er zwei Schätzer in seiner unmittelbaren Nähe" (restored) | A |
| US: battle sight vs movers | 300 yd | FM235 §82b, p. 136 | "Accurate correction of sight setting is often impracticable, therefore instruction in technique should favor the use of the battle sight setting of 300 yards. Corrections for [r]ange are made by adjustment of the aiming point on the target." | A |
| US: battle sight defined | 0-600 yd | FM235 §157e, p. 205 | "The battle sight is a sight setting of 300 yards. It is used on targets from 0 to 600 yards when time is lacking for setting the sight or in firing at moving targets." | A |
| US: untrained error | 15 % | FM235 §124a, p. 175 | "Untrained men make an average error of 15 percent of the range when estimating by eye." | A (claim) |
| measured error | 26.6 % / 20 % | AMRL para 3a | "The mean error for all 4472 estimates was 26.6%. This was considerably higher than the median error of 20% for the reason that one-sixth of all estimates were in error by more than 40%." (OCR "26,6%, ... 2Q£ ... 4C£" corrected) | A |
| no gain from practice | — | AMRL para 3c | "The failure of the group as a whole to improve in successive exercises suggests that the technique and extent of instruction does not substantially increase the range estimation proficiency of trainees." (OCR corrected) | A |
| failure to lower sights, peacetime | "many men" | GLEAVES p. 274 | "when occasion arose for "rapid fire" many men in the second platoon failed to lower their sights as instructed; this error was not possible in the first platoon since the "battle sight" only had been in use since leaving the first firing position." | A |
| leader orders battle sight at 600 yd | — | GLEAVES p. 272 | "Estimates of Chiefs of Squads, 500, 600. Chief of Platoon orders "Battle Sight." True range about 600 yards." | A |
| Ottomans, Beersheba | ≥800 m | GRANT-2 p. 2 (docs/43 line 2915) | "it was afterwards found that the sights of their rifles were never lowered below 800 metres" | A |
| Boxers 1900 | — | LANDOR vol. I pp. 97-98 | "They all fired too high, evidently unaccustomed to the use of our sights when elevated, and when they drew nearer forgot to lower their sights, firing consequently much too high to inflict serious damage on the Allies." | C |
| Nibeiwa 1940 | lorries to 150 yd, no man hit | TIGER pp. 27-28 | "Although there was considerable rifle and machine gun fire no man was hit in the lorries, probably because in the excitement the Italians forgot to lower their sights" (OCR corrected) | B/C |
| St Nazaire 1942 | — | STNAZ p. 15 n. | "Colonel Newman believed that the Germans in their excitement had forgotten to lower their sights." | B (belief, D) |
| border 1915, battle sight high | strikes 7-12 ft up on trees; 400 rds, no hits | MILCORR pp. 58-59 | "the members of your platoon used the battle sight of the Springfield rifle and that, in the excitement of action, they neglected to make the necessary allowance for the curved trajectory, and hence fired high." | C |
| counter-case: men re-set sights | — | STEEVENS p. 87 | "they were sitting up well behind their breastworks, altering their sights, aiming coolly by the half-minute together." | C |
| 1870-71, militia fire high | — | BOGUS pp. 52-53 | "the fire of the militia, begun too soon, goes mostly over the enemies' heads, because the men have in the hurry of the moment neglected to alter their sights." | C (illustration) |

Snippets only (pages not seen; C, pointers): Sheldon, *The German Army on the Somme* (2005), German MGs on 1 July 1916 "engaged the assaulting British infantry with sights set at 1,400 metres (too long), then at 1,000 metres". This is a controlled, stepwise re-setting by crews. Also *Tanks & Weapons of World War I* (1973): "In their panic, the Germans forgot to lower their sights as the Australians with fixed bayonets ...". Also *Other Banners* (1971 anthology): "They had forgotten to lower their sights! The bullets were whistling harm-lessly ...".

### 29.3 What is disputed

- **Grant's "afterwards found".** He saw the sights after the fight, perhaps on rifles that had been dropped. A sight can be knocked, or left raised by the man who dropped the rifle. Gullett follows Grant, so he is not independent. The other evidence is independent and has the same form: Landor, Gleaves, MILCORR, TIGER, STNAZ, and the doctrine itself. That makes "not lowered against a fast closer" a regular event, not a single report. But every combat case except Gleaves is an *inference from misses* ("probably", "believed"). No source counts rifles found at each setting.
- **The doctrine works only from a low setting.** British, German and US drill books all tell the man *not* to change his sight against a rush, but each from ≤700 m (≤700 yd). From there the path stays under a rider's height (T1, T2). Above about 750 m the same "don't change" becomes the Beersheba failure. **So the model should not snap to a battle sight. It should keep whatever sight was set and let the trajectory decide.**
- **Range error size.** FM 23-5's "15 %" for untrained men is half the AMRL measurement (26.6 % mean). The manual gives no data and AMRL does, so use AMRL for untrained men. MR 1909's 10-20 % for leaders agrees with Gleaves's leaders (median 12 %). The ARI review says the ±20 % standard is reached by "most soldiers" only "when proper and complete training was provided".
- **Range dependence.** AMRL found no effect of distance on the *percentage* error up to 1,300 yd. MR 1909 para 302 reads as absolute errors ">100 yards" even close in. A constant fraction (lognormal) is the reading the data supports.
- **Stress.** No source measures range error or sight handling under fire against the same men without fire. Gleaves (no enemy) already shows failures to re-set under the "rapid fire" order. This is the training-field baseline: the reset failure exists without live fire, and fear can only add to it.
- **Marshall** (*Men Against Fire*): his ratio-of-fire claims are contested (Spiller, RUSI J. 1988; not re-read here). He says nothing on sights that was reached, so he is not used. **Korea** (fire over heads at night): ORO-R-13 (https://archive.org/details/commentary_on_infantry_weapons_korea_1950_51) was searched. It has night-sight complaints for the 3.5 in launcher (p. 92) but no statement that rifle fire went high, so it is not reached for this point.
- **The Ottoman rifle.** The trajectory of the 7.65 mm M1903 was not reached. Using the German S cartridge for it is a guess (D). TSA (about p. 12, Mauser list) notes the Turks "were provided with Mausers of different patterns from their standard patterns 1890 and 1903". A slower, round-nosed load would have a higher path and a wider gap.

### 29.4 The rule, stated generally, with data keys

1. **A sight setting is a state of each rifle** (`sight_m`). It is set when fire is opened and stays set until a reset event. There is no automatic return to the battle sight.
2. **Who sets it.** Beyond `individual_fire_max_m`, the fire-unit leader estimates the range, with his own estimate error, and orders the setting. The men copy it. Inside that range each man sets his own, or keeps the battle sight where his army has one. When in doubt the German leader takes the shorter setting (SCHV §148).
3. **Re-setting.** A reset is ordered when the leader sees no effect (Δ = 200 m for no effect, 100 m for poor effect; SCHV §150), or when the target has moved past the space his sight covers. Each man carries out an ordered reset with `sight_reset_p` after `sight_reset_delay_s`. A man without an order re-sets on his own with `sight_self_reset_p`. Both fall under surprise, a fast closer (closing speed above `fast_closer_mps`), or a broken chain of command.
4. **Effect.** The shot's mean point follows the cartridge's path for the sight in use (T1, T2), measured from the aim point (the target's centre, or the ground line if trained to aim there). A target lies in the danger space when the path at its range is between 0 and its height above the aim point. Overshoot of a closing target then comes out of the table; no extra rule is needed.
5. **Range estimate.** ln(est/true) ~ N(bias, sd). sd falls with training; it does not depend on range. Bias is negative for large or sharp targets (horses, vehicles) and positive for half-hidden or low-contrast targets and in failing light (MR1909 para 315; SCHV §211; AMRL).

| key | unit | default | range | grade | note |
|---|---|---|---|---|---|
| `range_est_logsd` untrained | ln | 0.30 | 0.25-0.35 | B (c from A) | AMRL median 20 %, mean 26.6 %; agrees with today's `RANGE_EST_BASE` |
| `range_est_logsd` trained leader | ln | 0.15 | 0.12-0.20 | B (c from A) | MR1909 para 305 (10 %); GLEAVES (0.18) |
| `range_est_bias` sharp/large target | ln | −0.10 | −0.2-0 | D (direction A) | AMRL para 3e; MR1909 para 315 ("When the object is large") |
| `range_est_bias` half-hidden / dusk | ln | +0.10 | 0-+0.2 | D (direction A) | same; SCHV §211 |
| `individual_fire_max_m` | m | GB 549 (600 yd); GER 400; US 549 | 400-700 | A | MR1909 para 314 (600 yd); SCHV §132 ("bis 400 m"); FM235 §82a |
| `battle_sight_m` | m | US M1 1940: 274; GER Gew 98: 400 (lowest setting); GB SMLE: none (lowest leaf 200 yd, today's 183 m) | — | A (US), A-inferred (GER), D (GB leaf) | FM235 §157e; SCHV §23/§262 |
| `no_reset_doctrine_m` (vs cavalry) | m | GER 700; GB 640 (700 yd, Mk VII) | — | A | SCHV §152; MR1909 para 161 |
| `sight_reset_p` (ordered, controlled, trained) | p per order | 0.8 | 0.5-0.95 | D | GLEAVES "many men ... failed" under rapid fire |
| `sight_reset_p` (surprise, fast closer, or no order) | p | 0.1 | 0-0.3 | D | GRANT; LANDOR; TIGER; STNAZ |
| `sight_self_reset_p` | p per 30 s | 0.05 | 0-0.2 | D | STEEVENS (static defence) as the upper case |
| `sight_reset_delay_s` | s | 10 | 5-30 | D (30 s test from A) | MR1909 para 325 iii; para 219 drills it |
| `fast_closer_mps` | m/s | 4 | 3-6 | D | a trot or gallop (docs/42 §23: trot 3.35, gallop 4.47 m/s) |
| trajectory per cartridge (`traj_table`) | m vs sight × range | T1 (Gew 98 S), T2 (.303 Mk VII) | — | A (rows read), D (c rows) | SCHV §23; TSA App. I |

### 29.5 What would test it

- **Drill (no enemy), "rider at the gallop":** 20 riflemen in a trench, Gew 98 S, sights set by their leader at 800 m when the target is first seen at 1,500 m. Ten riders close at the gallop (≈4.5 m/s) to 100 m. Run it twice:
  - (a) no reset order;
  - (b) the leader orders "Visier 400" when he judges the range at 600 m.

  Bands:
  - (a) hits from 720 m to 140 m should be ≤10 % of all hits (T1, aim at 1.2 m).
  - (a) hits per 100 m inside 140 m should be ≥5× those between 300 and 600 m.
  - (b) hits from 600 m inwards should be at least 3× those of (a).

  This is the training-field baseline for the reset rule; there is no fear in it.
- **Drill, "Gleaves 1909":** a troop advances by rushes against figures at 300-775 yd. Leaders estimate the range, and "rapid fire" is ordered after a change of range. Bands: leaders' log-sd 0.12-0.22, and a reset carried out by 50-95 % of men on order.
- **Drill, "judging distance test":** 4 objects, 200-800 yd, 30 s each. Band: privates' mean error ≤100 yd (MR1909 para 304); untrained median 15-25 % (AMRL).
- **Beersheba** (docs/43 §11): bands #8 and #10 there. Held out, not tuned to.
- **Held-out elsewhere:** Nibeiwa 1940 (lorries closing to 150 yd, no man hit, TIGER). The 1915 border fights (strikes 7-12 ft up, MILCORR) as a C-grade check of the US battle sight at short range.

### Not reached

- Elgin Commission (*Royal Commission on the War in South Africa*, Minutes of Evidence, 1903) on musketry and sights: not found in full text in the time.
- *Small Arms Training* 1924 / 1937: not searched for want of time.
- *Schießvorschrift* 1921 (Entfernungsschätzen errors): not found. The 1909 edition gives no percentage tolerance in §§207-225.
- HumRRO rifle range-estimation studies (Trainfire era) and the Infantry Board: only the ARI 1982 review was read. DTIC AD0669963 (1968) is about aircraft observers and was not used.
- TM 9-1990 / FM 23-5 1943 range table for .30 M2: not reached. The US heights above are D.
- Ottoman 7.65 mm M1903 range table or sight graduations: not reached.
- Mons 1914, German fire high: no source reached that says so.
- Korea, fire over heads at night: not found in ORO-R-13.
- Sheldon (Somme) and the two WWI "forgot to lower" snippets: page not seen.

## 30. Surprise: sentries, waking, the alarm, the challenge, recognition by day (agent O3)

**For the mechanism** (docs/37 §10: readiness before the alarm and knowing the enemy). Read for
O3 by a sub-agent from archive.org OCR texts (page numbers from the OCR headers: ±1), a civilian
fire-safety report and two abstracts; grades as the sheets above. Scratch copies in
~/.cache/rb-agents/O3/src/.

### 30.1 The engineer's table

| quantity | value | unit | grade | source | quotation |
|---|---|---|---|---|---|
| share of a trench garrison awake at night | 1 sentry to 4 men, evening to morning stand-to (~25 %, the next relief "within kicking distance") | ratio | A | *Specimens of British (and Canadian) Trench Orders*, AWC 1917, p. 10 §2(b)-(e) (`specimensofbriti00armyrich`) | "From evening 'stand to' till morning 'stand to' one sentry to every four men will be posted"; "Sentries will be posted every 2 hours" |
| the same, close to the enemy | 50 % sitting on the fire step; a post each 10 yd; double sentries, 1 h tours | % | A | same, pp. 20-22 §§5, 12, 13 | "50 per cent of the men on duty in the trenches are to be sitting on the firing platform with their rifles by their sides" |
| outposts, 19th century | double sentries, three reliefs (2 of 6 awake a post); relieved every hour by night | men, h | A | Wagner, *A Catechism of Outpost Duty* 1895, pp. 38-45 (`catechismofoutpo00wagn`) | "There being three reliefs for each post"; "relieved every two hours during the day and every hour during the night" |
| a picket at night | part under arms, the rest asleep with arms at hand | - | A | same, pp. 48-49 | "Part of the men must be constantly under arms at night … who keep their arms close at hand while sleeping" |
| a guard | three reliefs, 2 h on, 4 off (1/3 awake) | h | A | FM 26-5 *Interior Guard Duty* 1940 (`FM26-5`) | "He will see that all sentinels are relieved every 2 hours." |
| cavalry grand guard | 1/3 on posts, 1/3 on the alert, 1/3 resting | share | C | La Roche-Aymon, as cited in US *Instructions … Outpost and Patrol Duty* 1863 p. ~8 (`instructionsforo00unit_2`) | "one-third is on the alert, mounted, or ready to mount; and the remainder are resting" |
| stand-to | half an hour before dawn and dusk (British); an hour before daybreak (US 1863) | h | A | Trench Orders 1917 p. 21 §3; 1863 *Instructions* p. 55 | "Every company will stand to arms daily half an hour before dawn" |
| waking to an alarm | 95 % of adults awake within 32 s of a 60 dB alarm, the rest by 64 s; all 16 adults woke | s | A | Bruck, FCRC TR 98-04 (1998) | "95% of the subjects awoke within 32 seconds of alarm activation. The remaining 5% awoke between 32 and 64 seconds" |
| clear-headed after waking | most of the gain in the first 3 min | min | A | same | "The greatest period for improvement was within the first three minutes." |
| sleep inertia | 1 min to 4 h, rarely over 30 min | min | B | Tassi and Muzet, *Sleep Med Rev* 4 (2000), abstract | "the duration of sleep inertia rarely exceeds 30 min" |
| the level that wakes | 55 dB at the sleeper: adults awake within 21 s (field); 60 dB: every adult; conscious awakening above 42 dB(A); children ~10 dB higher | dB(A) | C / A / B | Nober et al. 1981 as cited by Bruck 1998; Bruck 1998; WHO *Night Noise Guidelines* 2009 pp. 67, 73, 117 | "adults will awaken within 21 seconds to a smoke detector alarm received by the sleeper at 55 dB" |
| the alarm signal | three shots in rapid succession, then a call; in the field, "firing rapidly"; gongs and bells (gas) | - | A | FM 26-5 (1940) par. 27h; FM 21-100 (1941) par. 223; Trench Orders 1917 | "he will discharge his piece three times in rapid succession before calling" |
| the challenge | at about 30 yd / 30 paces; shoot after the third "halt"; no challenge if sure it is the enemy; a friend brought to 2-3 m | m | A | *Manual of Interior Guard Duty* 1914 par. 186; FM 26-5 (1940) par. 27j; FM 21-100 (1941) par. 223b; FM 21-75 (1962) par. 18b | "when within about 30 paces will challenge sharply, 'HALT! who is there?'"; "You do not need to challenge if you are certain you have recognized the enemy." |
| trench sentries | challenge little and low | - | A | Trench Orders 1917 p. 10 §2(j) | "As little challenging as possible will be done by sentries, and then only in a low tone of voice." |
| scouts | anyone met is presumed hostile | - | A | FM 21-75 (1944) par. 19k | "All patrols or persons met should be considered unfriendly until the contrary is established." |
| at night | objects known by outline only | - | A | FM 21-75 (1944) par. 14 | "He cannot depend upon details" |
| recognition by day (the appearance table) | eyes 80 yd; uniform detail 100; buttons 150; face blurred 200; face a dot, limbs distinct 400; no details, files countable 600; a line of men "a broad belt", its direction seen 1,000; infantry told from cavalry 1,200 | yd | A | Blunt, *Firing Regulations for Small Arms* 1889 par. 787 p. 295 (`FiringRegulationsforSmallArms1889`); again in *Small-Arms Firing Regulations* 1906 par. 59 | "At 400 yards the face is a mere dot, but all movements of the legs and arms are still distinct. At 600 yards details can no longer be distinguished" |
| Rorke's Drift | fire opened at 500 yd | yd | C | Wikipedia (section without citations); Chard gives no range (docs/45 quotes Chard 1880 "between five and six hundred yards") | "The British opened fire when the Zulus were 500 metres (500 yd) away." |

### 30.2 Reading for the model

- **Who is awake**: a quarter (1 in 4 on sentry) to a half (close to the enemy) of a garrison
  in the line; a third of a guard; an outpost's sentries only. A garrison in the rear (Haukila's
  artillery men, Bénouville's bridge guard) is at the low end: its sentries. The scenario says
  who by the record (`readiness`), not by a share drawn.
- **Turning out**: no manual reached gives the minutes from alarm to men at their posts. Waking
  takes up to ~30 s (64 s for the last) and clear-headedness ~3 min: `TURN_OUT_ASLEEP_*` 30-180 s
  (C). Awake at rest with arms at hand: 10-60 s, a run to the post (D, docs/42 §3).
- **Waking**: `WAKE_DB` 55 dB(A) at the ear (C). A rifle report is far above it at any range at
  which it is heard; footfalls (60 dB at 1 m, docs/37 §1) only within ~2 m.
- **The challenge** at ~27 m (30 yd), fire after the third halt or at once if sure: the
  identification range by night is short (by outline only) and the challenge is the step between
  "perceived" and "fired on" (docs/37 §10.2, not built: doctrine).
- **By day**: the 1889 table gives detail (uniform, buttons) to 100-150 yd (the model's
  `IDENT_RANGE` 150 m, D, agrees: now A for its order of size) and **a line of men as a line, its
  direction of march, to 1,000 yd**, infantry from cavalry at 1,200: a body is known as a body,
  and as coming on, far beyond its detail. Who it is then comes from where it comes from (docs/37
  §8.11 rule 4).

### 30.3 Men seen by night, by posture and light (agent O4)

Read for O4 by a sub-agent from archive.org OCR texts and page renders (scratch copies in
~/.cache/rb-agents/O4/src/). [JNC]: *Japanese Night Combat, Part 1*, USAFFE/Eighth Army Japanese
Research Division 1955 (DTIC AD0673113), the Japanese Infantry School's tables of the 1930s;
[N&P]: Nichols and Powers, *Moonlight and Night Visibility*, HumRRO Task SWINGSHIFT RM, Jan 1964
(DTIC AD0438001: it resolved this time); [Tay]: J. E. Taylor, *Identification of Stationary Human
Targets*, USAIHRU RM 21, Fort Benning 1960 (DTIC AD0627217), with Jones and Ward (Fort Rucker
1953) in its appendix A; [Arm]: N. A. D. Armstrong, *Fieldcraft, Sniping and Intelligence*, 3rd
ed. 1941 (ran the Western Front sniping schools 1915-18).

| quantity | value | unit | grade | source | quotation / note |
|---|---|---|---|---|---|
| a still soldier seen, by moon and background (single man / patrol of 3-4 / platoon in column) | starlight: grass 25/30/40, bare 30/40/45, dark background 10/10/15, against the sky 35/55/80; half moon: 60/70/80, 35/50/55, 10/15/20, 140/170/230; full moon: 75/100/150, 50/80/100, 15/20/25, 180/250/300 | m | A | [JNC] Chart 4 pp. 102-104 = [N&P] Table 4 p. 20 (clear nights, Jan-Feb; detection or recognition not said) | "The above figures show the visible range when the object is not in motion. It is easier to identify an object in motion especially when it is moving crosswise." |
| full moon, by posture, halted / in motion, facing the moon / moon behind (single soldier) | standing 190 / 115 halted, 223 / 121 moving; kneeling 128 / 69, 150 / 75; **prone 79 / 41, 83 / 45** | m | A | [JNC] Chart 5 p. 105 = [N&P] Table 5 p. 21 (moon 60 deg up, grass 30 cm, full pack, camouflaged) | ratios (D, derived): prone / standing 0.36-0.42, kneeling / standing 0.60-0.67; moving +5 to +17 % |
| recognition only by outline | - | - | A | [JNC] p. 105 | "Recognition except at very close range is by silhouette or outline." |
| identification of a stationary man, 50 % correct | no moon 27-30 yd (all postures); ~20 % at 59 yd; mean range ~28 m no moon, ~85 m full moon | yd, m | A | [Tay] pp. 25-26; [N&P] p. 25 | "the full moon conditions ... extended the range of observation approximately three times the range for no moon" |
| posture steps (identification) | no moon: standing +7-8 yd over kneeling, kneeling +9-11 over prone; full moon: +13-20, +12-25 | yd | A | [Tay] summary, pp. 25, 37 | "standing targets could be seen approximately 7 to 8 yards beyond kneeling targets, which, in turn, could be seen approximately 9 to 11 yards beyond prone" |
| quarter moon, 50 % correct (observer prone) | standing 52-55, kneeling 33-37, prone 28-30, walking 40-45 yd; no moon ~18-23 yd for all | yd | A-fig (read off curves, ±3 yd) | [Tay] App. A Figs A-1 to A-8 (Jones and Ward 1953) | |
| detection, moonless, of equipment-sized targets | detection 55.5 yd, recognition 28.9 yd (550 men, Camp Blanding 1944) | yd | A | [N&P] p. 23 | |
| bounds | no moon at most ~55 m; full moon at least ~75 m (stationary targets) | m | A | [N&P] p. 34 | "Under no-moon conditions, the maximum visibility range was about 55 meters" |
| motion | helps in the Japanese tables (+5-17 %); hurt in one trial from 60 ft up (camouflaged figures, full moon: 50 % standing at 180 m, 25 % walking) | % | A (the second as cited by [N&P] Table 9, Humphreys and Gee 1962) | [JNC]; [N&P] p. 29 | the sign of motion's effect by night is not settled |
| close approach unseen | "within five meters of the target without being detected" | m | A | *Japanese Night Combat* Part 2 (AD0673114) | a training manual's claim, not a trial |

**Reading for the model.** The person law's night edge (MAX_VISUAL_RANGE x light: 150 m standing
under a full moon, 48 m by starlight) agrees with the Japanese standing figures (115-190 m full
moon; 25-35 m starlight, the model somewhat long) and with N&P's bounds. The edge did not depend
on posture; the sources put a prone man at 0.36-0.42 of a standing man's range and a kneeling one
at 0.60-0.67. Johnson's scaling by the root of the frontal area shown (the model's own areas 0.15
and 0.75 m²) gives 0.45 and 0.82: prone within 10 % of the table, kneeling 20 % long (NIGHT_EDGE_POSTURE,
docs/37 §11.3). Under a full moon a prone still man is then not found beyond 67 m (table: 41-79 m).

### 30.4 What a sentry does with what he cannot name (agent O4)

| quantity | value | unit | grade | source | quotation |
|---|---|---|---|---|---|
| a suspicious sound: waits for its repetition; relaxes after 1-2 min | 60-120 | s | B/C (an instructor's experience) | [Arm] p. 149 | "On hearing a suspicious sound a sentry should become doubly alert, but he usually waits for a repetition of the sound before taking action. If nothing recurs inside of one or two minutes his attention is relaxed. ... it is much more the reiteration than the intensity of sound that is to be feared." |
| at night: halt them, call the commander; fire rapidly as the alarm; no challenge if certain | - | - | A | FM 21-100 (1941) par. 223b pp. 175-176 | "At night when persons approach your post halt them and call your commander. ... If the enemy attacks or there is other great danger, give the alarm by firing rapidly. You do not need to challenge if you are certain you have recognized the enemy." "If you see signs of the enemy, notify your commander at once." |
| German guard: "Halt - wer da!" called (once); no answer or no stop: arrest; arms only after a loud call to halt if the situation allows | - | - | A (Fraktur OCR) | Reibert, *Der Dienstunterricht im Heere* 1941, pp. 116-117 (garrison guard) | "Antwortet oder steht der Angerufene auf 'Halt - wer da!' nicht, so ist er festzunehmen." |
| German forward security: warn by rapid shots | - | - | A (OCR) | Reibert p. ~284 | "Bei drohender Gefahr warnen sie durch schnell aufeinanderfolgende Schüsse." |
| Bénouville, 6 June 1944: the crash heard and explained away; no challenge; the alarm a shout and a flare | glider 1 at 00:16; the trenches and MG pits subdued by ~00:21 | min | B | Ambrose, *Pegasus Bridge* ch. 5 (from Romer's 1945 note; read on a web copy, not saved) | "heard the crash, but assumed it was a piece of wing or tail from a crippled British bomber ... He went on pacing." |

**Reading for the model.** The cue a man cannot place is no alarm; its repetition is (Armstrong),
and it is forgotten after 1-2 min: `ROUSE_WINDOW_S` 120 s (C); the interval that makes a second
cue a repetition is not given (`ROUSE_REPEAT_S` 20 s, D, queued). A challenge is called once
(Reibert) to three times (FM 21-100) at ~30 paces; at night the sentry calls his commander.

### 30.5 Alarm to a manned post (agent O4): not found

No manual or account reached gives a time from the alarm to men at their posts (searched again:
FM 26-5, FM 21-100, Trench Orders 1917, Wagner 1895, FSPB 1911, *Japanese Night Combat* 1-2,
Reibert 1941, TM-E 30-451). The nearest is a ceiling on the defender's window, not a turn-out:
a Finnish ski raid "took only two minutes" from the first shots (*Scouting and Patrolling,
Dismounted*, US 1943; C). `TURN_OUT_*` stay as O3 set them (rest D, asleep C).

### Not reached

(O4, 30.3-30.5:) DTIC itself (no name resolution from this machine): AD0149357 (*A Survey of
Human Factors in Military Night Operations*, a table of men in khaki by background: seen only as
a search snippet, not used); Henry and Uhlaner PRS 816 (1950); Humphreys and Gee 1962; SS 195
(1917; no OCR text); Dawkins, *Night Operations for Infantry* (no OCR text); FM 21-75 1967;
*Infantry Training* 1944 Part VIII; *Notes on Night Fighting*; AORG night trials; Middleton;
H.Dv. 130/2a; a timed account of a sentry who reported before he fired.

(O3:) Any manual time from alarm to posts (US alert drills, German *Alarm*, a bivouac falling in);
H.Dv. 130 and the *Feldwache* rules; FM 7-10; Bruck and Pisani 1999; Basner's dose-response
curve; NFPA 72's 75 dBA at the pillow; a table of men lying still or crawling seen by night, or
of sound ranges of men and vehicles (HumRRO "Moonlight and Night Visibility", DTIC AD0438001, did
not resolve); a British or French appearance table (Musketry Regulations 1909 has the method,
no numbers); a primary range for Rorke's Drift's first fire. The Field Service Pocket Book 1914
"groups relieved every 8 or 12 hours" is an OCR reading not checked against the page.

## 31. Fire control in open order: named rates, the fire order, holding fire (agent I7)

**For the mechanism** (docs/31 §11; docs/53 §1.1, §4). The model's open-order infantry fired at
the doctrine's sustained interval (`fire_interval_s`, 2-4 s a rifle, grade D) at any enemy in
sight, until the pouches were empty: defenders spent in half an hour what the sources give one to
three hours for (§25). The close-order packs already fire by volleys on the word of command
(`close_order`: `fire_control = "volley"`, `first_volley_m`, `fire_at_will_m`). The manuals of
every army read below say the same three things for open order:

(a) **The leader gives the fire order and its rate.** The order names the target, the range or
sight setting, the kind of fire (slow, rapid, bursts, a number of rounds) and when to open; the
men keep to it; fire control is released to the men only at close range or when the position is
too exposed for orders (IDR 1911 ¶¶249-252; FM 7-10 1942 ¶136, 1944 ¶¶145-149; SAT 1924 Sec. 31;
SAT Pam 2 1942 ¶3; FM 23-5 1951 ¶¶224-225).

(b) **There are two named rates for each weapon, and the slow one is a few rounds a minute.** A
rifleman 3-6 a minute (US 1911) or 5 (British 1942) at the slow rate; an automatic rifle or light
MG 30-60 a minute sustained; a medium MG 40-75 a minute, 60 for half an hour. The rapid rate is
three to five times as fast and is for moments: to cover the last rush, to meet an assault; the
final protective line fires rapid for two minutes and then 60 a minute.

(c) **Fire is held to a range and for a target worth the round.** US defence: withheld to
effective rifle range, 500 yd (FM 7-10 1942, 1944, 1949), or to a terrain feature, for surprise
and not to disclose the position; British: hold fire for surprise; economy of ammunition: "a
cessation of fire when the enemy disappears" (IDR 1911 ¶254).

**The answer: a fire order with a rate, given by the leader and kept by the men outside close
quarters; rapid only to cover a rush or meet an assault, and only for about two minutes at a time.**

### 31.1 The engineer's table

| quantity | value (range) | unit | conditions | grade | key |
|---|---|---|---|---|---|
| Rifle, slow (deliberate) rate | 5 (3-6) | rounds/min | British 1942: 5; US 1911: about 3 at effective ranges, 5-6 at close | A | SAT42-3, IDR |
| Rifle, rapid rate | 25 (10-25) | rounds/min | US M1 1940: "25 or more accurate shots per minute" (a training standard); British: "as quickly as possible, consistent with accuracy"; at least 10 on the miniature range (1924) | A | FM23-5-40, SAT42-3, SAT24 |
| Automatic rifle / LMG, slow or sustained | 40 (30-60) | rounds/min | BAR sustained 40-60 (US 1943); M1919A4 slow about 40 (US 1943); Bren slow about one magazine (30) a minute (1942), normal 5 bursts of 4-5 (1937) | A | FM23-15-43, FM23-45, SAT42-4, SAT37-4 |
| Automatic rifle / LMG, rapid | 120 (120-150) | rounds/min | Bren 120 (four magazines) a minute (1937, 1942); BAR effective rate 120-150 (1940, 1943) | A | SAT37-4, FM23-15 |
| Medium MG, slow / sustained | 60 (40-75) | rounds/min | M1919A4: slow 40, medium 75; accurate at 60 for about 30 min (1,800 rounds); the FPL goes on at 60 after two minutes | A | FM23-45, FM7-10-44 |
| Medium MG, rapid | 150 (125-150) | rounds/min | M1919A4 rapid about 150; the FPL 125-150 for two minutes | A | FM23-45, FM7-10-44 |
| Rapid fire, how long | 2 | min | the FPL: rapid "for two minutes and then 60 rounds per minute"; Bren: ten magazines at the rapid rate on one barrel, then reduce the rate or change the barrel | A | FM7-10-44, SAT37-4 |
| German MG 34 / MG 42 practical rate | 100-120 / 250 as LMG; 300 / 500 as HMG | rounds/min | US intelligence 1945 (no German manual read) | A (a US report; the OCR of the MG 42 line is garbled) | TME |
| German barrel change | 250 (400 in emergency) | rounds of full-automatic fire | US intelligence 1943 | A | MIS14 |
| German machine pistol, practical | 80-90 | rounds/min in short bursts | US intelligence 1943 | A | MIS14 |
| Japanese planning rates | rifle 10, LMG 150 | shots/min | a translated Japanese document (TTT 1943) | A (translation) | TTT31 |
| Range at which fire is held in defence | 457 (500 yd) | m | US squad and platoon 1942-1949: "withheld until the attacker approaches within effective rifle range (500 yards)" | A | FM7-10-42, FM7-10-49 |
| Range at which bursts begin against moving men | 183 (200 yd) | m | BAR: single or double shots at 300 yd and beyond, bursts of 2-4 at 200 yd, larger bursts at 100 yd against mass assaults | A for the text; C as the leader's "rapid" range | FM23-15-43 ¶132c |
| Range of fire at will (control released) | 91 (100 yd) | m | the BAR's "larger bursts ... against mass assaults" at 100 yd; FM 7-10 1944 ¶149: at close range the order is only "commence firing", control released when exposed | A for the text; C as the range | FM23-15-43, FM7-10-44 |
| British fire order, rounds named | 5 | rounds | "The number of rounds (normally 5) is named in order to control the expenditure of ammunition and to ensure a lull" | A | SAT24 |
| LMG single rounds as the rule | — | — | British 1942: single rounds unless the order says "bursts", to save ammunition | A | SAT42-2 |
| A fire fight's rounds, a dated count | 999,750 rounds, 10 Vickers, 12 h (about 139 a gun a minute) | rounds | High Wood, 24 Aug 1916, a barrage at the rapid rate kept up by order | B | MGC33 |
| Fire held to 30 yd, a dated case | 30 yd; about 40 Germans killed | — | 4th Pl., Co. A, 30th Inf., near Fossoy, 15 July 1918 | B | IIB |
| Bren magazines fired in a raid | about 12 of 16 a gun (about 360 rounds) | magazines | No. 4 Commando, Varengeville, 19 Aug 1942 | A (report) / B as a count | TTT21 |

**Defaults the model takes** (rb-doctrine `fire_order`, the general values; an army's pack
states `[doctrine.<id>.fire_order]` only where its own manual differs): rifle and carbine 5 / 25,
light MG and automatic rifle 40 / 120, medium MG 60 / 150 rounds a minute (slow / rapid); none
for sub-machine guns and pistols (not found); `fire_at_will_m` 91, `rapid_m` 183, `rapid_s` 120.
A German table is not stated: the only German numbers read are a US report's practical rates
(the MG 42's 250 and 500 a minute are not a rate a leader orders), and H.Dv. 130/2a was not found.

### 31.2 Sources and quotations

**Keys** (archive.org identifiers; the text read is `https://archive.org/download/ID/ID_djvu.txt`;
read by a research sub-agent of I7, 13 December 2026, quotations copied from the OCR, OCR errors
kept):

- IDR = *Infantry Drill Regulations, US Army, 1911*, ID `infantrydrillreg00unit`. A.
- FM23-5-40 = FM 23-5 *U.S. Rifle, Caliber .30, M1* (1940), ID `FM23-51940`; FM23-5-51 the 1951 edition. A.
- FM23-15-43 = FM 23-15 *Browning Automatic Rifle* (1943), ID `FM23-151943`; FM23-15-40 (1940), ID `Fm23-15`. A.
- FM23-45 = FM 23-45 *Browning Machine Gun, Caliber .30, HB, M1919A4* (1943). A.
- FM7-10-42 = FM 7-10 *Rifle Company* (1942), ID `Fm7-10-nsia`; FM7-10-44 (1944), ID `fm-7-10-infantry-rifle-company-infantry-regiment-1944`; FM7-10-49 (1949), ID `FM7_10_1949`. A.
- SAT24 = *Small Arms Training* Vol. I (1924), ID `1924-uk-satvol-1`. A.
- SAT37-4 = SAT Vol. I Pamphlet 4, *Light Machine Gun (Bren)* (1937), ID `small-arms-training-lmg-bren-1937`; SAT42-2, -3, -4 = Pamphlets 2 (Application of Fire), 3 (Rifle), 4 (LMG), 1942, IDs `1942-uk-sat-1-pam-2`, `-3`, `-4`. A.
- MR09 = *Musketry Regulations* Part I (1909, reprinted 1914), ID `musketry-regulations-part-1-1909-reprinted-1914`. A.
- TME = TM-E 30-451 *Handbook on German Military Forces* (1945), IDs `TME-30-4511945`, `tm-e-30-451-handbook-on-german-military-forces-1945`. A (a US report).
- MIS14 = MIS Special Series No. 14, *German Infantry Weapons* (1943), ID `GermanInfantryWeapons1943`. A.
- TTT31, TTT21 = *Tactical and Technical Trends* Nos. 31-40 and 21-30 (1943, 1942). A.
- IIB = *Infantry in Battle* (2nd ed. 1939), ID `lanham-1939-infantry-in-battle`. B.
- MGC33 = *History and Memoir of the 33rd Battalion Machine Gun Corps* (1919), ID `historymemoirof300unse`. B.

| quantity | value | source | quotation | grade |
|---|---|---|---|---|
| rifle, trained rate | 3; 5-6 | IDR ¶147 | "Men are trained to fire at the rate of about three shots per minute at effective ranges and five or six at close ranges, devoting the minimum of time to loading and the maximum to deliberate aiming." | A |
| rifle, top rate | (when) | IDR ¶255 | "In attack the highest rate of fire is employed at the halt preceding the assault, and in pursuing fire," | A |
| M1, rapid | 25+ | FM23-5-40 ¶60b | "Correct timing in firing will vary from about 5 seconds per shot for the beginner to about 2 seconds per shot for the experienced man. ... until the ability to fire 25 or more accurate shots per minute is acquired." | A |
| rifle, slow | 5 | SAT42-3 | "Slow fire is only five rounds per minute." | A |
| rifle, rapid | — | SAT42-3 | "On the order 'Rapid fire', fire as quickly as possible, consistent with accuracy." | A |
| rifle, rapid (miniature range) | 10+ | SAT24 | "A rate of at least 10 rounds per minute is easily reached with practice." | A |
| BAR | 550 / 350 cyclic; 120-150; 40-60 | FM23-15-43 ¶3 | "The normal cyclic rate is approximately 550 rounds per minute; the slow cyclic rate is approximately 350 rounds per minute. The most effective rate of fire for this weapon is from 120 to 150 rounds- per minute. The sustained rate, however, from 40 to 60 rounds per mini;" [OCR cut off] | A |
| BAR bursts by range | — | FM23-15-43 ¶132c | "at ranges of 300 yards and beyond, use single or double shots carefully aimed; at 200 yards, use bursts of 2 to 4 rounds; and at 100 yards against mass assaults, use larger bursts, even up to 10 or more rounds." | A |
| Bren, rapid | 120 | SAT37-4 ¶4 | "a trained man should be able to maintain, if required, an average rapid rate of 120 rounds (or four magazines) a minute with accuracy." | A |
| Bren, normal | 5 bursts/min | SAT37-4 | "The normal rate of automatic fire is five bursts a minute." | A |
| Bren, barrel | 10 magazines | SAT37-4 | "a man can fire ten magazines, at the above rate, using one barrel. After this ... it is advisable that the rate of fire should be reduced or the barrel changed" | A |
| LMG rates | 1 / 4 magazines a minute | SAT42-4 | "Slow.—About one magazine per minute ... Single rounds.—Up to one magazine per minute ... Rapid fire—Four magazines per minute." | A |
| LMG single rounds | — | SAT42-2 ¶8 | "The gunner will invariably fire single rounds unless the fire order includes the word 'bursts'. The reasons for this are :— i. It saves ammunition." | A |
| M1919A4 rates | 40 / 75 / 150 | FM23-45 ¶204 | "(a) Slow, about 40 rounds per minute. (b) Medium, about 75 rounds per minute. (c) Rapid, about 150 rounds per minute." | A |
| M1919A4 sustained | 60 for ~30 min | FM23-45 ¶2 | "retain accuracy at the rate of 60 rounds per minute for a period of approximately 30 minutes, or for the expenditure of about 1,800 rounds" | A |
| FPL | 125 for 2 min, then 60 | FM7-10-44 | "the usual section rate is 125 rounds per minute for two minutes and then 60 rounds per minute until ordered to cease fire. The latter rate of fire is maintained by firing single shots." | A |
| MG 34 | 900 cyclic; 100-120 / 300 | TME ch. VII | "(cyclic) 900 rounds per minute. (practical) As LMG 100 to 120 rounds per minute. As Hv MG 300 rounds per minute." | A |
| MG 42 | 250 / 500 practical | TME (second scan) | "(practical) ...\5 1.41; 250 rounds per minute, \ tly Ma; 500 rounds per minute." [OCR garbled]; "It has no provision for single-shot tire, however." | A (garbled) |
| MG 34/42 barrel | 250 (400) | MIS14 | "The barrel on this gun should be changed after firing 250 rounds in full-automatic fire, or, in cases of emergency, after firing 400 rounds." | A |
| machine pistol | 80-90 | MIS14 | "Rate of fire (practical) 80 to 90 rounds per minute (in short bursts)." | A |
| Japanese planning | 10; 150 | TTT31 | "Rate of flre--rlfle {10 shots per minute) --LMG {150 shots per minute)" [OCR] | A |
| who orders, what | — | IDR ¶249 | "He designates the target ... Before beginning the fire action he determines the range, announces the sight setting, and indicates the class of fire to be employed and the time to open fire." | A |
| the fire unit | 20-35 rifles | IDR ¶250 | "In combat the platoon is the fire unit. From 20 to 35 rifles are as many as one leader can control effectively." | A |
| squad leaders | — | IDR ¶252 | "Squad leaders transmit commands and signals when necessary, observe the conduct of their squads and abate excitement, assist in enforcing fire discipline and participate in the firing." | A |
| squad leader's control, its release | — | FM7-10-42 ¶136; FM7-10-44 ¶¶145-146 | "The squad leader announces the range, designates the target, and gives the command for opening fire."; "upon release of fire control by the squad leader to individual skirmishers, each member of the squad acts on his own initiative, selects his target, estimates the range, opens and ceases fire in accordance with the situation, and conserves his ammunition." | A |
| close range | — | FM7-10-44 ¶149 | "If the target is at close range and unmistakable, fire orders may be limited to the command 'commence firing.' ... Detailed fire orders are not practicable when the squad occupies an exposed position, and fire control must be released to the individual skirmishers." | A |
| who opens fire | — | FM7-10-44 ¶25a | "Ordinarily fire is opened on orders of the platoon leader; the company commander may, however, reserve to himself the authority for opening fire in order to gain surprise." | A |
| the fire command | six elements | FM23-5-51 ¶¶224-225 | "The six elements are- Alert. Direction. Target description. Range. Target assignment. Fire control."; "AR, ONE MAGAZINE, SHORT BURSTS, COMMENCE FIRING" | A |
| British fire order | rounds, kind | SAT24 Sec. 31 | "iv. Number of rounds, e.g., 'Five rounds.' v. Kind of fire, e.g., 'Fire,' or 'Rapid — Fire.'"; "The number of rounds (normally 5) is named in order to control the expenditure of ammunition and to ensure a lull in the firing" | A |
| individual fire | — | SAT42-2 ¶3 | "Individual fire may be allowed on the orders of the section commander when on account of battle conditions the best advantage can be obtained by each individual firing on his own," | A |
| MG fire held | — | FM23-45 ¶204 | "It is often of great importance that light machine-gun fire be withheld until the proper moment to secure maximum effect and that all guns open at the same instant." | A |
| range classes | 0-600 yd close | IDR ¶238 | "0 to 600 yards, close range, 600 to 1,200 yards, effective range." | A |
| attack, open fire | within 800 yd | IDR ¶307 | "Every effort should be made ... to arrive within 800 yards of the enemy before opening fire." | A |
| defence, open fire | as soon as effective, ammunition allowing | IDR ¶¶323, 404 | "fire is opened as soon as it is possible to break up the enemy's formation, stop his advance, or inflict material loss, but this rule must be modified to suit the ammunition supply." | A |
| defence, held | 500 yd | FM7-10-42 ¶¶76, 124, 153; FM7-10-49 ¶82a | "Fire is withheld until the attacker approaches within effective rifle range (500 yards)."; "withheld until the enemy comes within effective rifle range (maximum 500 yards) or when the enemy reaches a designated terrain feature. This gives maximum surprise and avoids the premature disclosure of the battle position." | A |
| British, held | — | SAT42-2 | "The value of holding fire in order to obtain the maximum of surprise as well as to ensure killing the enemy must be emphasized" | A |
| ammunition, the leader | — | IDR ¶249 | "Thereafter, he observes the fire effect, corrects material errors in sight setting, prevents exhaustion of the ammunition supply" | A |
| economy | — | IDR ¶¶254, 418-419 | "an increase of fire when the target is favorable, and a cessation of fire when the enemy disappears; economy of ammunition."; "True economy can be practiced only by closing on the enemy before first opening fire and thereafter suspending fire when there is nothing to shoot at." | A |
| automatic rifle conserved | — | FM7-10-44 | "the fire of automatic rifles is conserved for the actual needs of the situation. Thus, when the fires of individual riflemen serve to accomplish the desired effect, they are used in preference to the automatic rifle." | A |
| redistribution | — | FM7-10-44 | "he causes ammunition to be redistributed. If short of ammunition he secures more by bringing forward a loaded weapon carrier, by using carrying parties, or by calling upon the battalion." | A |
| LMG, ammunition limited | — | SAT42-2 ¶3 | "owing to the heavy expenditure of ammunition that continuous automatic fire will entail, and since the amount carried is limited, single round firing will be used unless the target calls for volume." | A |
| High Wood | 999,750 | MGC33 | "Captain Hutchison ordered that rapid fire should be maintained continuously for twelve hours ... During the attack on the 24th, 250 rounds short of one million were fired by ten guns"; "a record of just over 120,000 rounds." | B |
| Fossoy | 30 yd | IIB, Surprise, Example 3 | "The surprise effect was gained in this action by withholding fire until the enemy was within thirty yards of the position, then opening suddenly and simultaneously." | B |
| Meuse-Argonne plan | 100 a gun a minute | IIB, Fire of Machine Guns, Example 1 | "Fire was to be delivered at the rate of 100 rounds per gun per minute." (a plan; what was fired is not given) | B |
| Varengeville | ~12 of 16 magazines | TTT21 | "Each gun had 16 magazines [1 magazine holds 30 rounds] of which about 12 were fired." | A / B |

### 31.3 What could not be sourced

- **The British rifleman's "15 rounds a minute"** (the "mad minute" of 1914): not found in the
  *Musketry Regulations* 1909 OCR; in SAT 1924 the "Mad Minute course" is a bayonet exercise. D,
  not verified; the 1916 pack's comment that cites it stays a comment.
- **German doctrine in German**: H.Dv. 130/2a (1941) not found; the *Schießvorschrift für die
  Infanterie* 1909 (`schiessvorschrif00prus`) is unreadable Fraktur OCR. That single aimed shots
  are the German rifleman's rule and *Schnellfeuer* is by order only (docs/31 §10.9) stays C, not
  read. No German slow or rapid rate a leader orders was found; the MG 34/42 "practical" rates are
  a US report's.
- **Vickers rates** (SAT Pam 7 Parts II-III, 1939-41): read, no rounds-a-minute figure found; "If
  no order is given, normal is implied." The High Wood count is the only Vickers figure.
- **FM 23-55, FM 23-10 (1943), Infantry Training 1914 and 1937, Men Against Fire**: not found as
  text, or no rate in the text (FM 23-10), or lending-only.
- **Rounds a man over a dated infantry fire fight in 1914-45** with the time it took: none found
  beyond §25 (Gettysburg, Korea's 2-8 hours for a basic load). Mons and Hill 60 not looked up.
- **What a leader does to the rate as rounds run down**: the manuals say he "prevents exhaustion
  of the ammunition supply" and conserves the automatic weapons (IDR ¶249; FM 7-10 1944), with no
  number or threshold. The model's "a leader who has heard a call for ammunition orders no rapid
  fire, except to meet an assault" is D.
- **When rapid fire is ordered** beyond the two cases the sources name (the halt before the
  assault, IDR ¶255; meeting an assault, the FPL): the base of fire's rapid rate while the
  assault element moves is C (IDR ¶255 for the attacker's own halt; FM 7-10 1944 for the base of
  fire keeping the enemy down until the assault arrives, docs/31 §8).


## 32. Carrying an attack through: renewal, the immediate assault, the objective

**For the mechanism** (I8: the attack carried through). This section takes up where §6 (when
attacks stop) leaves off. It covers what the manuals tell the leader to do when the attack stalls,
when he gets the chance of a quick assault, and when he reaches the objective. A sub-agent read the
following texts: FM 7-10 (1942 and 1944), FM 7-20 (1944), FM 100-5 (1944), SS 143 (1917, in the US
reprint), *The Instructor's Handbook on Fieldcraft and Battle Drill* (1942), *Infantry Training*
Part VIII (1944, read from page images) and H.Dv. 130/2a (1941, read through a bilingual
German-Estonian OCR). Every manual gives the same answers.

**Key results.**

**(i) Renewing a stalled attack.**
- No manual gives a waiting time or a number of attempts.
- The platoon leader who has "employed all means at his disposal" reports the stall to the company
  commander. The platoon then holds the ground it has gained and digs in. It renews the attack at
  the first change in the situation: the neighbours outflank the enemy, more fire comes, or the
  company commits its support.
- The company or battalion commander commits the support or reserve. He does it "without
  hesitation" once the attacking echelon "can no longer advance". He does not do it while the
  platoons still have supports of their own uncommitted, or while "supporting fires alone will
  permit a resumption".
- The support goes in on a flank or in a new direction. It does not pass through the stalled unit
  and repeat the same attack.
- If the whole battalion is held up by a position that "cannot be outflanked", the battalion
  commander arranges a new, prepared and coordinated assault behind concentrated supporting fire.
- When the advance is "definitely halted", the leading companies "pass immediately to the
  defensive on the ground held".

**(ii) The immediate assault.**
- Any section that reaches an assault position "will go in". The 1942 handbook says it "is too
  dangerous to hang about attempting to synchronise".
- A squad assaults "at the earliest moment that promises success and without regard to the
  progress of adjacent squads". An assault begun by a few men is to be joined by "every individual
  and unit within sight".
- The British drill "Down-Crawl-Observe-Fire" is to be used "only if you are surprised". Men go to
  ground only under effective fire aimed at them.
- No manual read gives a distance in yards at which troops fired on must charge instead of going
  to ground. The distance is set by the friendly fire: the troops close up as near as they can
  without being hit by it, and they assault the moment it lifts. Night attacks give the only
  figures: deploy 100-200 yd from the objective, advance at 100 yd in 6-10 min, use the bayonet
  only, and assault "when resistance is encountered".

**(iii) On the objective.**
- The section does not halt. It goes through the post and **consolidates at least 50 yd beyond
  it** (British, 1942 and 1944, grade A).
- In the British platoon drill, the sections take the axis and the far flank, facing 4 or 8
  o'clock. The fire section covers the open flank. The Bren covers the reorganisation.
- The leaders replace casualties among leaders and key men and redistribute ammunition. Section
  commanders report "ammunition, casualties and intelligence". If the attack does not go on at
  once, the men dig in.
- Battalion level: small security groups "strong in automatic weapons" go forward of the
  objective, and the battalion reorganises on the reverse slope.
- The German group leader regroups at once and "das Gewonnene zunächst zu behaupten" (first holds
  what has been won). Then, by the situation, he pushes on, fires on the fleeing enemy, or repels
  the *Gegenstoß* (immediate counter-attack).

### 32.1 The engineer's table

| rule | value | unit | grade | source |
|---|---|---|---|---|
| who reports a stalled platoon attack | platoon leader, to company commander, after "all means at his disposal" are used | - | A | FM 7-10 (1942) par. 108g; (1944) par. 116g |
| what a stalled platoon does | holds the ground gained and digs in; watches "for the first change in the situation" to resume | - | A | same |
| who commits the support/reserve | company commander (company support); battalion commander (battalion reserve). The reserve moves only on his order "except in emergencies so grave as to justify immediate movement on the initiative of its commander" | - | A | FM 7-10 (1942) par. 21e(3); FM 7-20 (1944) par. 143 |
| German company reserve committed on its own leader's initiative | only "ausnahmsweise" (by exception): when the situation has changed fundamentally (e.g. a successful enemy *Gegenstoß*) or when contact with the battalion commander is lost | - | A (OCR) | H.Dv. 130/2a (1941) Nr. 557 |
| when the reserve is committed | "without hesitation whenever the attacking echelon can no longer advance"; not while platoons still hold supports, or while "supporting fires alone will permit a resumption" | - | A | FM 7-20 (1944) par. 143; FM 7-10 (1942) par. 21e(3) |
| where it goes | flank or envelopment, "where the enemy is weakening rather than to redeem failure"; "on the flank of the unit being relieved and attack in a new direction rather than pass through" it | - | A | FM 7-20 (1944) par. 143; FM 7-10 (1942) par. 21e(3) |
| a whole battalion held up, no flank | prepared, coordinated assault: fires concentrated, time fixed or signal; assault fire, then grenade and bayonet | - | A | FM 7-20 (1944) par. 145b; FM 100-5 (1944) par. 534 |
| the attack definitely halted | "pass immediately to the defensive on the ground held"; foxholes at once; complete the position after dark if need be | - | A | FM 7-10 (1944) par. 30a; FM 100-5 (1944) par. 535 |
| a temporary halt (to bring weapons up) | reorganise, replenish ammunition, dig foxholes | - | A | FM 7-10 (1944) par. 30b |
| holding to the first objective | the platoon commander presses his original plan on the post that first stopped him, "detaching as small a portion of his force as possible" against other posts | - | A | Instructor's Handbook (1942) Sec. 29-30 |
| WWI: a platoon held up | "obtain superiority of fire and envelop one or both flanks"; Lewis gun "traversing fire ... from the nearest cover", rifle bombers a "hurricane bombardment"; riflemen and bombers gain a flank "without halting" | - | A | SS 143 (US WD Doc. 613, 1917) sec. 7, pp. 12-13 |
| how long before renewing; how many attempts | **not given by any manual read** | min, n | - | - |
| who launches the assault | the leader on the spot once at assaulting distance; often a squad "or even ... a few individuals"; all within sight join | - | A | FM 7-10 (1942) pars. 22b, 108c |
| when | "at the earliest moment that promises success and without regard to the progress of adjacent squads" | - | A | FM 7-10 (1942) par. 145; (1944) par. 154 |
| a section in an assault position | "will go in": no waiting to synchronise with the other pincer | - | A | Instructor's Handbook (1942) Sec. 30, point (e) |
| assault distance | as close to the supporting fire as safety allows; assault the moment it lifts ("Any delay ... allows the enemy to man his defenses") | - | A | FM 100-5 (1944) par. 534; FM 7-10 par. 22a; H.Dv. 130/2a Nr. 304, 468 |
| Brens before the assault | "at very short range ... immediate covering fire over the last 200 or so yards" | yd | A (OCR) | Instructor's Handbook (1942), assault notes |
| a fixed distance at which troops fired on must charge instead of going to ground | **not found** | yd | - | - |
| going to ground | "Down-Crawl-Observe-Fire" "only ... if you are surprised"; only if effective fire is brought "ON THEM" | - | A | Instructor's Handbook (1942) |
| the final rush | "a single rush with the bayonet"; against an entrenched enemy "preceded by a hand-grenade volley"; assault fire from the hip/standing at a rapid rate | - | A | FM 7-10 (1942) pars. 145-146; IT 1944 par. 101(a) |
| German *Sturm* | group closes up for the *Einbruch*; rifles topped up to 5 rounds, bayonets fixed, grenades ready; the leader storms first; all weapons at the highest rate of fire just before and during the break-in | - | A (OCR) | H.Dv. 130/2a Nr. 304-308 |
| night attack: deployment | delayed "until within 100 or 200 yards of the objective" | yd | A | FM 7-10 (1944) par. 38b(12) |
| night attack: rate | "100 yards in from 6 to 10 minutes" (beyond the assembly area, ~1 mph to it) | yd/min | A | FM 7-10 (1944) par. 38d |
| night attack: front and spacing | skirmish line at not over 2 yd (1942) / 2 paces (1944); a squad covers ~20 yd | yd | A | FM 7-10 (1942) par. 34e(1); (1944) par. 38e(1) |
| night attack: fire | bayonet only; weapons unloaded (untrained troops) or loaded and locked, "firing ... only on order of an officer" | - | A | FM 7-10 (1944) par. 38g(3), (5) |
| night attack: the assault | "When resistance is encountered, the attacking personnel launch the final assault"; deployment may be forced "by the enemy opening fire at close range" | - | A | FM 7-10 (1942) par. 35b; (1944) par. 39b |
| night attack: objective taken by | at least half an hour before dawn, to reorganise in darkness | h | A | FM 7-10 (1944) par. 38c(2) |
| consolidation distance (section) | "without halting consolidates at least 50 yds. beyond the enemy post" | yd | A | IT 1944 Pt VIII par. 101(d) p. 56; Instructor's Handbook (1942) section drill (same words: "reorganises") |
| section layout | half arrowhead facing the axis, one man facing the flank, No. 2 rifleman facing about; Bren group completes the arrowhead, No. 2 Bren facing the flank | - | A | IT 1944 drills 12-13 p. 61 |
| platoon layout | leading section takes the axis; second section the opposite flank from which it assaulted, facing 4 or 8 o'clock; fire section on the open flank; platoon HQ 15 yd behind the O group | yd | A | IT 1944 drills 24-26 p. 72; Instructor's Handbook (1942) Sec. 30 |
| covering the reorganisation | Bren group "cover consolidation"; squad leader "may use the automatic rifle team to cover this reorganization" | - | A | IT 1944 drill 11; FM 7-10 (1944) par. 156 |
| actions | replace leaders and key men; collect and redistribute ammunition; report strength and ammunition; send prisoners back; dig in unless the attack resumes "almost immediately" | - | A | FM 7-10 (1942) pars. 24, 108e; IT 1944 pars. 116-118 |
| not lingering on the post | "likely to attract enemy mortar fire" | - | A | IT 1944 par. 102(c) |
| battalion | security groups "strong in automatic weapons" forward of the objective; reorganisation "on or near the reverse slope" | - | A | FM 7-20 (1944) par. 147 |
| platoon in the attacking echelon | does not stop to clean up isolated resistance; leaves it to succeeding echelons | - | A | FM 7-10 (1942) par. 108d; H.Dv. 130/2a Nr. 461 |
| night: patrols out | "far enough to prevent the enemy from secretly re-forming for counterattack within assaulting distance" | - | A | FM 7-10 (1944) par. 39c |
| times for consolidation | "reduced to a minimum"; no minutes given | min | - | FM 7-10 (1942) par. 24a |

### 32.2 Sources and quotations

- **FM42** = FM 7-10 *Rifle Company, Rifle Regiment*, 2 Jun 1942, archive.org `fm-7-10-infantry-company-1942` (djvu text; already §21).
- **FM44** = FM 7-10 *Rifle Company, Infantry Regiment*, 1944, archive.org `fm-7-10-infantry-rifle-company-infantry-regiment-1944` (already §19, §21).
- **FM7-20-44** = FM 7-20 *Infantry Battalion*, Oct 1944, archive.org `fm-7-20-infantry-battalion-1944`.
- **FM100-5-44** = FM 100-5 *Field Service Regulations, Operations*, 1944, archive.org `FM_100_5_O_1944`.
- **SS143** = *Instructions for the Training of Platoons for Offensive Action, 1917*, US War Department Document No. 613 (14 Jun 1917), a reprint of the British SS 143 (Feb 1917), archive.org `instructionsfor02offigoog`.
- **IH42** = *The Instructor's Handbook on Fieldcraft and Battle Drill* (1942), archive.org `1942-uk-instructors-handbook-on-fieldcraft-and-battle-drill` (djvu OCR, page numbers ±1).
- **IT44** = *Infantry Training, Part VIII: Fieldcraft, Battle Drill, Section and Platoon Tactics* (War Office, Mar 1944), archive.org `1944-uk-part-viii-fieldcraft-battle-drill-etc`. There is no OCR, so the pages were read from the scan images (leaf n = page + 6).
- **HDv130** = H.Dv. 130/2a *Ausbildungsvorschrift für die Infanterie, Heft 2a: Die Schützenkompanie* (approved 16 Mar 1941), read from the bilingual German/Estonian reprint at dspace.ut.ee. The OCR is broken in places, so the quotations below are reassembled from the German lines.

| source | par./page | quotation | grade |
|---|---|---|---|
| FM42 | 108g, pp. 117-118 | "When the advance of the platoon is stopped by hostile fire and the platoon leader has employed all means at his disposal to continue the advance, he notifies the company commander. The platoon holds the ground it has gained and starts digging protective trenches or foxholes. ... In the meantime, the advance of adjacent units may force the enemy to withdraw. The platoon leader watches for the first change in the situation permitting his advance to be resumed" | A |
| FM44 | 116g | same text ("starts digging foxholes") | A |
| FM42 | 21e(3), pp. 41-42 | "The support should not be used piecemeal. Except to take advantage of an opportunity to strike a decisive blow or to repel hostile counterattack, the company support should not be employed when the attacking platoons still have supports not committed to action, or when supporting fires alone will permit a resumption of the attack. However, when the opportunity occurs to strike a decisive blow or its use is necessary to renew the impetus of a stalled attack, the company support should be committed without hesitation. In either case, it should be employed, preferably for flank attack or envelopment, where the attack has progressed against enemy weakness rather than against strong resistance." | A |
| FM42 | 21e(4), p. 42 | "Whenever the support is committed, the company commander seeks to reconstitute another support. However, troops actually under hostile fire cannot be withdrawn for this purpose without suffering excessive casualties." | A |
| FM42 | 21a(4), p. 40 | "A platoon or company not stopped by fire pushes on to capture the final objective, even though adjacent units have been stopped. This advance outflanks resistances holding up adjacent units ... Islands of resistance are thus overcome by combined frontal and flanking action." | A |
| FM7-20-44 | 143 (reserve), pp. 125-126 | "The reserve should be employed to exploit success at points where the enemy is weakening rather than to redeem failure where he is offering stubborn resistance. ... it should, if practicable, be committed on the flank of the unit being relieved and attack in a new direction rather than pass through the unit being relieved and attempt to continue an unsuccessful attack." ... "It should be committed without hesitation whenever the attacking echelon can no longer advance" | A |
| FM7-20-44 | same | "The reserve moves only on orders of the battalion commander, except in emergencies so grave as to justify immediate movement on the initiative of its commander." | A |
| FM7-20-44 | 145b, p. 127 | "When the entire battalion is held up in front of a hostile position that cannot be outflanked, the battalion commander arranges for a prepared and coordinated assault by his attacking echelon, supported by the regimental cannon company, the artillery, and his heavy weapons." | A |
| FM44 | 30a, p. 58 | "When the advance of the battalion is definitely halted by hostile resistance, the leading rifle companies pass immediately to the defensive on the ground held. Foxholes are dug immediately. ... It may be necessary for the platoons and squads to dig in as best they can and wait for darkness to complete the organization of the position." | A |
| FM100-5-44 | 535, p. 144 | "Resistances are reduced by fire or are outflanked. ... If the attack is unable to make further progress, the captured terrain is promptly organized for all-around defense and held until the attack can be continued." | A |
| FM100-5-44 | 534, pp. 143-144 | "After the first onrush, a series of local assaults delivered by units of varying strength on their own initiative continues the action. Each unit delivers its assault at the earliest moment that promises success. ... When the supporting fires are lifted from the objective, the assault unit overruns the hostile resistance in a single rush. Any delay in launching the assault after the fires lift allows the enemy to man his defenses." | A |
| SS143 | sec. 7, pp. 12-13 | "(i) Push on to the objective at all costs and get in with the bayonet. (ii) If held up, obtain superiority of fire and envelop one or both flanks. (iii) If reinforcing another platoon which is held up, help to obtain superiority of fire and envelop a flank." ... "The section of Lewis gunners should in the first instance open traversing fire on the point of resistance from the nearest cover available. At a later stage it may be desirable to work round a flank." ... "If a neighboring platoon is held up, one of the surest ways of helping it is to push on." | A |
| SS143 | sec. 8, p. 13 | "'Consolidation' in trench warfare corresponds to the occupation of an 'outpost position' in open warfare." | A |
| IH42 | Sec. 29-30 (platoon flanking: complications) | "the platoon commander's task is clear—'maintenance of the objective'. He must try to carry out his original intention, namely attack and destroy the original enemy post which first barred his line of advance. ... The platoon commander must therefore press on with his original plan, detaching as small a portion of his force as possible to counter the enemy fire" | A (OCR) |
| IH42 | pincer, points to note (e)-(f), pp. ~69-70 | "Any section reaching an assault position successfully will go in. It is too dangerous to hang about attempting to synchronise." A late pincer, on the other's assault signal, "will either rush in and assault also or get down into a fire position and give covering fire" | A (OCR) |
| IH42 | assault notes, p. ~23 | "Begin the assault immediately your supporting fire stops or lifts. The enemy may be a bit 'rattled' and his shooting may be wild. Therefore, do not give him time to recover his composure." "Before you assault see if you can get one or two Brens in position at very short range, to give you immediate covering fire over the last 200 or so yards." | A (OCR) |
| IH42 | p. ~8 (faults) | "'Stickiness' when first fired on. Remember that the drill 'Down—Crawl—Observe—Fire' should only be applied if you are surprised." | A (OCR) |
| IH42 | section drill notes | "the section will only go to cover if effective fire is brought to bear ON THEM. They must never go to cover just because they hear the noise of fire directed at someone else." | A (OCR) |
| IH42 | day patrol, p. ~88 | "The enemy confusion may be such that a first-class opportunity for an immediate attack is presented and the platoon ... should always be ready to put in such an immediate attack." | A (OCR) |
| FM42 | 22b, p. 44 | "When the attacking echelon has reached assaulting distance, the assault usually is launched by subordinate leaders; otherwise, the company commander orders it by a signal or command" | A |
| FM42 | 108c, pp. 116-117 | "Frequently in the heat of battle the assault is started on the initiative of a squad or even of a few individuals. Wherever and whenever the assault begins, it should receive the immediate cooperation of every individual and unit within sight." | A |
| FM42 / FM44 | 145 / 154, p. 142 / 181 | "It is delivered at the earliest moment that promises success and without regard to the progress of adjacent squads. ... In the final stage of the assault the hostile position is overrun in a single rush with the bayonet. Against an intrenched enemy, the final charge may be preceded by a hand-grenade volley." | A |
| FM42 | 146, p. 142 | assault fire: riflemen "with bayonets fixed ... advance rapidly toward the enemy and fire as they advance ... usually delivered from the standing position and ... at a rapid rate." | A |
| FM44 | 151e (approach march: scouts fired on) | "When the scouts are halted by fire, the squad leader immediately gets the squad under cover ... and watches the platoon leader for orders." | A |
| HDv130 | Nr. 304-306 | "Der Einbruch geht oft von dem Entschluß des Gruppenführers aus. Zum Einbruch arbeitet er sich mit seiner Gruppe so nahe an den Feind heran, wie es ohne Gefährdung durch das auf der Einbruchsstelle liegende Feuer möglich ist." "Beim Heranarbeiten auf Einbruchsentfernung zieht der Gruppenführer meist die Gruppe näher zusammen" (the break-in is often the group leader's own decision; he works up as close as the fire on the break-in point allows, and closes up the group); riflemen "laden ihre Gewehre bis auf 5 Patronen nach. Sie pflanzen das Seitengewehr auf." | A (OCR) |
| HDv130 | Nr. 307-308 | "Beim Sturm reißt der Gruppenführer durch sein persönliches Beispiel die ganze Gruppe vor. Er stürmt allen voran." "Kurz vor und während des Einbruchs ist der Feind mit allen Waffen unter höchster Feuersteigerung zu bekämpfen." | A (OCR) |
| HDv130 | Nr. 309 | "Der Augenblick der Schwäche nach dem Einbruch verlangt vom Gruppenführer besondere Umsicht und Tatkraft. Es gilt, das Gewonnene zunächst zu behaupten. Die beim Einbruch durcheinandergeratene Gruppe ist vom Gruppenführer sofort auseinanderzuziehen und neu zu gliedern. Je nach Lage stößt die Gruppe in der befohlenen Richtung weiter, vernichtet fliehenden Feind durch Feuer oder wehrt feindlichen Gegenstoß ab." (the moment of weakness after the break-in: hold what is won, at once spread out and regroup the mixed-up group, then push on, fire on the fleeing enemy or repel the counter-thrust) | A (OCR) |
| HDv130 | Nr. 461 | "Oft läßt der Zugführer ein feindliches Widerstandsnest frontal mit Feuer bekämpfen und seine Gruppen seitlich daran vorbeistoßen. Wegnahme des feindlichen Widerstandnestes und Säubern des Geländes vom Feinde bleibt nachfolgenden Kräften überlassen." | A (OCR) |
| HDv130 | Nr. 468-470 | after the light mortar's last rounds the storm groups close "so ... daß sie ihre Waffen im Nahkampf zur Wirkung bringen können"; "Ist der erste Einbruch des Zuges geglückt, hat der Zugführer den Angriff ohne Aufenthalt fortzusetzen." | A (OCR) |
| HDv130 | Nr. 471 | resistance nests and close ground break the fight into single combats and *Kampfgruppen*: "Jeder Zugführer, Zugtruppführer und Gruppenführer kann Führer einer solchen Kampfgruppe werden. Meist reißt er die Führung durch eigenen Entschluß an sich." | A (OCR) |
| HDv130 | Nr. 557 | the company commander of the battalion reserve may commit it on his own decision only "ausnahmsweise", when "(1) sich die Lage grundlegend geändert hat und sofortiges Handeln notwendig ist, z. B. bei erfolgreichem feindlichem Gegenstoß (2) die Verbindung zum Bataillonskommandeur fehlt" | A (OCR) |
| HDv130 | Nr. 563-564 | "arbeiten sich die vorderen Züge so dicht an die Einschläge des Feuers der Steilfeuerwaffen und Artillerie heran, daß sie nach Verlegen dieses Feuers in einem einzigen Sturmanlauf in die feindliche Stellung einbrechen können." "Bei jedem Nachlassen des feindlichen Widerstandes stoßen die vordersten Züge ohne Rücksicht auf das Folgen der schweren Waffen weiter vor. Reserven folgen dichtauf." | A (OCR) |
| FM44 | 38b(12), pp. 67-68 | "If practicable, deployment as skirmishers should be delayed until within 100 or 200 yards of the objective. However, deployment should be completed before coming within view of hostile sentinels" | A |
| FM44 | 38c(2), p. 68 | "The attack should begin in time to complete the capture of the objective at least ½-hour before dawn in order to allow time for reorganization" (OCR "44-hour") | A |
| FM44 | 38d, p. 69 | "the rate will be limited to 100 yards in from 6 to 10 minutes, depending upon the visibility." | A |
| FM44 | 38e(1), p. 69 | "skirmish lines may be formed with not over 2-pace intervals between men ... a deployed rifle squad can usually cover about 20 yards." | A |
| FM44 | 38g(3), pp. 70-71 | "If troops are well trained, rifles may be kept loaded and locked and instructions given that firing will be opened only on order of an officer." (5) "only the bayonet will be used during the advance and attack" | A |
| FM42 / FM44 | 35a(3) / 39a(3) | a challenging sentinel: "the scouts or members of the leading patrol close in with the bayonet ... the rest of the troops lie down. The company commander must prevent firing by the enemy from bringing on a premature assault." | A |
| FM44 | 39b, pp. 73-74 | "Deployment may be forced by the enemy opening fire at close range ... The advance is then continued at a walk ... When resistance is encountered, the attacking personnel launch the final assault." | A |
| IT44 | par. 101, p. 56 | "(c) As soon as the post is captured, the group wheels and assumes its original line of advance. (d) The rifle group without halting consolidates at least 50 yds. beyond the enemy post. (e) The section commander calls up the Bren group to join in the consolidation. (f) The section commander checks section casualties and ammunition, redistributing this if necessary. (g) The advance continues." | A |
| IH42 | section drill (assault), p. ~61 | "Rifle group without halting reorganises at least 50 yards beyond the enemy post." | A (OCR) |
| IT44 | par. 102(c), p. 56 | "The section must not be allowed to linger in the area of the post because such lingering is likely to attract enemy mortar fire. If it is the intention to remain on the captured ground for any length of time, immediate attention must be paid to digging in" | A |
| IT44 | drills 11-15, p. 61 | Bren group: "Rapid fire—Bren group—stop (as soon as rifle group cross post)—cover consolidation." Section commander: "Consolidate—follow me" ... "halts them so as to form half arrowhead facing axis. Man on opposite flank to sec. comd. faces flank. No. 2 rifleman faces about." Then "Sec. comd. reports 'ammunition, casualties and intelligence'" | A |
| IT44 | drills 24-26, p. 72 | "Leading section in flank order of march takes axis, second section takes opposite flank from which it assaulted facing 4 or 8 o'clock." "Fire section consolidate on open flank facing 4 or 8 o'clock"; "Pl. sjt. marshals platoon H.Q. 15 yds. behind 'O' group." | A |
| IT44 | pars. 115-118, pp. 73-74 | "Troops arriving on an objective may be exhausted, and will often be temporarily disorganized. ... the platoon commander ... must at once set about the task of reorganization and consolidation." "If there is to be no further advance, the platoon must immediately dig in and prepare an all-round defensive position." He must "(a) Provide all-round defensive fire. (b) Establish communication ... (c) Report information, casualties, and ammunition requirements. (d) See that all men can get below ground if necessary. (e) Attend to any wounded men and deal with prisoners." | A |
| IH42 | pincer, Phase II | "The Platoon takes up a position well past the captured post having all round fields of fire." | A (OCR) |
| FM42 | 24, p. 45 | "If possible, complete reorganization is postponed until the final objective of the company is reached. ... If hostile fires permit, the rifle platoons move to defiladed positions for complete reorganization; if not, they must make a partial reorganization in place. Time consumed in reorganization must be reduced to a minimum." | A |
| FM42 | 108e, p. 117 | "Leaders and scouts are replaced; ammunition from dead and wounded is collected and redistributed ... even a squad of 5 men, including a competent leader, an automatic rifleman, and a rifle grenadier, may constitute an effective fighting unit. (2) Unless the attack is to be resumed almost immediately, the platoon should dig in" | A |
| FM44 | 156, p. 182 | "After a successful assault, the squad leader reorganizes his squad. He may use the automatic rifle team to cover this reorganization. He then prepares to advance or to repel hostile counterattacks." | A |
| FM7-20-44 | 147, pp. 129-130 | reorganisation "on or near the reverse slope of the objective captured in order to insure defilade from aimed fire of the retiring enemy"; "The first step in reorganization is placing small security groups, strong in automatic weapons and rocket launchers, forward of the objective to block counterattack" | A |
| FM44 | 39c, p. 74 | "Patrols should be pushed out far enough to prevent the enemy from secretly re-forming for counterattack within assaulting distance of the captured position." | A |

### 32.3 Reading for the model

- **Renewal is the commander's decision, made one level up.** The squad or platoon that is stopped
  holds its ground, digs in and reports. The company commander, or the battalion commander for the
  reserve, renews the attack. A renewal needs one of three triggers:
  1. new fire: the supports' fire, or a prepared assault behind concentrated fire;
  2. a fresh element committed on a flank or in a new direction;
  3. the neighbours' advance outflanking the resistance.

  A renewal that sends the same men at the same point again has no support in the sources (FM 7-20
  advises against it). The waiting time is the time for that trigger to arrive. The manuals give
  no minutes and no count of attempts. Use §6's triggers and §21's command delays (D).
- **"Definitely halted" leads to the defensive on the ground held**, with foxholes dug at once
  (FM 7-10 1944). This is the "attack then defend" type in §6 (HERO).
- **The immediate assault is a property of the leader on the spot, not of a range.** The
  conditions for it are these:
  - the men are as close as the supporting fire allows, or the enemy is "rattled" (fire just
    lifted, surprise, fire from the rear);
  - the assault position has been reached;
  - the leader goes in at once and does not wait for the neighbours.

  Men under effective fire aimed at them go to ground only when surprised and without an order. If
  the engine needs a distance, take the night-attack figures (deploy 100-200 yd out; assault when
  resistance is met) and the 1942 handbook's "last 200 or so yards" of Bren covering fire. Treat
  these as the only numbers available, D for any day rule.
- **On the objective:**
  - the section goes on through the post and consolidates **≥50 yd (46 m) beyond it**;
  - it forms a half arrowhead facing the axis, one man facing the flank and one facing about;
  - the automatic weapon covers the reorganisation and then joins;
  - the leader counts casualties and ammunition and redistributes it;
  - it digs in if it is staying;
  - it does not linger in the post itself.

  The German group does the same: it regroups at once, then pushes on, fires on the fleeing enemy,
  or repels the counter-thrust.

### Caveats

- The FM 7-10 and FM 7-20 texts are djvu OCR. Page numbers come from the running heads and may be
  off by ±1.
- IH42 is a 1942 semi-official training handbook (Battle School practice), not War Office
  doctrine. IT44 Part VIII repeats its 50 yd rule and its drill, so the rule is doctrine by 1944.
- The H.Dv. 130/2a text is reassembled from a broken bilingual OCR. The paragraph numbers (Nr.)
  are certain. The printed pages (~210-216, 340-345 of the reprint) are not.
- SS 143 was read in the US June 1917 reprint (WD Doc. 613), not in the British original.
- The 1944 IT Part VIII was read only at pp. ii, i, 56, 58, 61, 72-74. Section 26 (the attack,
  pp. 53-58) may hold further rules for a section fired on, and was not read in full.

### Not reached

- H.Dv. 300 *Truppenführung* (1933): no text found. Its rules for the stalled attack and for
  renewal after a fresh fire preparation are therefore unsourced here.
- FM 7-20 (1942); FM 100-5 (1941): the archive.org OCR is incomplete, so the 1944 text was used.
- The 1943 British battle-drill pamphlets; SS 144 and SS 135.
- *Notes from Theatres of War*: Nos. 8-9 were grepped, and only narratives of attacks held up were
  found, so they are not used here.
- *Infantry Training* Part III (consolidation, cited by IT44 par. 118).
- The 1918 *Stoßtrupp* instructions.
- FM 21-100 (1941) has nothing on the assault or consolidation.
- No source reached gives:
  - a fixed range at which troops fired on must charge instead of going to ground;
  - a waiting time before a stalled attack is renewed;
  - a number of attempts before an attack is given up;
  - minutes for consolidation.

## 33. A formed body under missiles it cannot answer: losses, time and what breaks it (agent N4)

**For the mechanism** (N4, docs/41 §14: when a formed body breaks). The rule of a close-order
body's nerve under missiles (javelins, arrows, round shot, skirmishers' musketry) that it cannot
answer or close with: how much a body bears, for how long, and what finally turns it. Cases
already in the repo are cited, not repeated: Lechaeum (docs/43 §8), Agincourt (docs/43 §2),
Rorke's Drift (docs/43 §1), the culmination studies (§6), the pursuit (§23). Read by a sub-agent
(Thucydides, du Picq, Mercer, the *Waterloo Letters*, Kincaid as OCR or plain text; Plutarch and
Dio through a summarising fetch); the Xenophon quotations through docs/43 §8.

**Key result: no source gives a loss share at which a body under unanswerable missiles breaks,
and no case breaks within minutes from missiles alone.** The shares borne run from about 20 % to
about 65 %, over 1.5 to 8 hours: the Lechaeum mora broke after roughly 17-25 % killed (estimate)
and 3-5 h; the Spartans on Sphacteria gave ground after "many" were wounded and held a strong
point "most of the day"; the Romans at Carrhae stood about six hours without breaking; the 27th
Foot at Waterloo lost about two-thirds in square and did not break. The primary texts name the
same triggers: (1) being *unable to harm* the enemy (Lechaeum, Sphacteria, in so many words);
(2) a **new threat that can close**: hoplites advancing (Lechaeum), men in the rear (Sphacteria);
(3) the loss of the best men, those who sally or lead; (4) the senses taken away: dust, noise,
commands unheard; (5) no end in sight, fresh arrows always arriving (Carrhae). Steadiness rests
on officers and sergeants physically keeping the ranks closed (Mercer). Du Picq: a man takes a
fixed *dose* of fear, which modern fire delivers faster: a rate argument, not a share.

### 33.1 The cases

| case | body, depth, training | missile; could the enemy close? | time under it before the break (or not broken) | losses borne | what broke it (per source) | source | grade |
|---|---|---|---|---|---|---|---|
| Lechaeum 390 BC | Spartan mora, ~600 hoplites, elite citizen troops; the youngest year-classes sallied | peltasts' javelins on the unshielded side; the peltasts could not close and did not try; Athenian hoplites came on at the end | ~3-5 h, midday to late afternoon (Konecny's estimate) | 250 killed in all (0.38-0.50 of 500-600); before the break ~100-150 (0.17-0.25, estimate); wounded carried off by the shield-bearers, number not given | "suffering and being slain, while unable to inflict any harm themselves, and, besides this, seeing the Athenian hoplites also coming against them"; the sallies cost "the best men" | Xen. *Hell.* 4.5.11-17 (Brownson) via docs/43 §8.5-8.6; Konecny 2014 | A (text) / D (time, losses before the break) |
| Sphacteria 425 BC | 420 hoplites (Spartiates and perioeci) and Helots, drafted by lot from all the companies | arrows, darts, stones, slings from ~800 archers, ~800 peltasts and armed rowers on the flanks and rear; the light troops would not stand; the Athenian hoplites stayed "stationary" | open ground "some little while", then the fort at the island's end "most of the day"; surrendered late in the day | killed 128 (420 - 292), ~30 of them at the outpost at dawn: ~98 of ~390 (0.25) in the missile phase and at the fort, and "many" wounded; 292 surrendered (~120 Spartiates) | gave ground blinded by dust, commands unheard, "helpless for offence", "many had been already wounded"; at the last the Messenians on the heights behind them, hunger, exhaustion: surrender, not rout | Thuc. 4.31-4.38 (Crawley, Gutenberg 7142) | A |
| Carrhae 53 BC, first day | 7 legions and horse (strength from memory); close order, shields locked | horse archers resupplied with arrows by camels; cataphracts charged whoever spread out; the Roman light troops driven in | noon to nightfall, ~6-8 h; **not broken that day**; withdrew by night | Publius' sortie (1,300 horse, 8 cohorts) destroyed; the main body's loss for the day not given | Crassus "began to lose heart" seeing the arrows would not run out; Publius' head "shattered and unstrung the spirits of the Romans" (26.4) | Plut. *Crassus* 24-31 (Perrin); Dio 40.21-24 (Cary), through a summarising fetch | A (texts) / C (size) |
| Waterloo, 27th (Inniskilling) | ~698-747 men in one square at the crossroads; veterans | French skirmishers (and guns, per Hamilton-Williams) after La Haye Sainte fell; the square could fire a face but the skirmishers knelt; cavalry or column could close | ~18:00-18:30 to the general advance ~20:00: ~1.5-2 h (derived); **not broken** | 105 killed, 373 wounded = 478 (0.64-0.68); Siborne: "in a few minutes it lost more than half its numbers" | did not break; Kincaid ~19:00: "lying literally dead, in square" | Siborne (ed.) *Waterloo Letters* (1891) pp. 390-391; Kincaid (1830) p. 342; losses Smith *Data Book* p. 543 via a summary | A (Kincaid) / B / C (numbers) |
| Waterloo, 40th Foot | ~720 rank and file, in line and column behind the Wavre road | tirailleurs lying across the road, and guns | all afternoon; not broken | 13 officers and 180 men killed and wounded (~0.27); one round shot put "more than twenty-five men" hors de combat | did not break | Stretton, *Waterloo Letters* no. 177, pp. 400-401 | A |
| Waterloo, 30th/73rd (Halkett) | two battalions reduced at Quatre Bras into one square | guns brought close, cavalry threatening | "nearly the whole of the day" in square | not given | "thrown into some confusion, but the Enemy retiring at the moment, it was brought into order again" | Halkett, *Waterloo Letters* no. 135, pp. 318-320 | A |
| Waterloo, Brunswick squares by Mercer's troop | young conscripts who had "fled panicstricken" the day before | round shot; cavalry closing | the afternoon; not broken | "falling fast", "great gaps" | held because "the officers and sergeants" kept the squares closed | Mercer, *Journal* (1870) I pp. 312-313 | A |
| Agincourt 1415, the French vanguard | dismounted men-at-arms, deep, packed | longbow; the archers could close and at the end did | half an hour to 2-3 h; "went forward a little, then made a little retreat" | arrows wounded limbs and faces, maddened the horses | the press, the mud and the melee, not the arrows alone | docs/43 §2 | A/B there |
| Rorke's Drift 1879 (the Zulu under fire) | amabutho, ~3,000-4,000 | Martini-Henry fire, answered in part by ~100 Zulu guns | ~16:30 to 04:00 with lulls; withdrew at dawn, did not rout | 351-600 dead (~0.09-0.20) | withdrew; no source gives the cause | docs/43 §1.6 | A/B there |
| Wagram 1809, Macdonald's column (du Picq's reading) | 22,000 in a closed column of deployed battalions | artillery and musketry on the advance | — | "Seven out of twenty-two ... may have been hit"; 1,500-3,000 reached the position | ~12,000 "had lain down on the road" | du Picq, *Battle Studies* (Gutenberg 7294), Part II | A (claim) / D (his numbers) |

### 33.2 What the record says on each question

**(a) Losses borne before breaking, share and time.** Ancient bodies that broke under missiles:
Lechaeum ~17-25 % killed before the break (estimate), 42 % with the flight, over ~3-5 h;
Sphacteria ~25 % killed in the missile phase and at the fort over most of a day, ending in
surrender. Killed is the only count in both; the wounded are "many". Bodies that did not break:
Carrhae ~6-8 h (loss not stated); the 27th 64-68 % killed and wounded in ~1.5-2 h; the 40th 27 %
over the afternoon. The spread (~20 % to ~65 %) shows a cumulative share does not set the break
(as §6: Clark, "gross oversimplification"; defending battalions withdrawn at 37-69 %). **Time:
1.5-8 h in every case; no case breaks within minutes from missiles alone.**

**(b) Wounds seen to kill against light wounds.** Thucydides: "darts had broken off in the armour
of the wounded"; Plutarch: men "break them off in their wounds", "died no easy nor even speedy
death"; Dio: the arrows "rendered many useless for battle". At Lechaeum the wounded left the rank,
carried off. The texts stress lingering, crippling wounds and the endlessness of it; the Spartan
prisoner's remark (the arrow cannot "tell men of honour from the rest") shows the selection was
seen as random. **Not sourced**: a share of light against mortal arrow or javelin wounds, and any
measure of the effect on his neighbours of a man hit who keeps his rank (for firearms §5: 23 %
"light", returned to duty, Bougainville).

**(c) Can the enemy close?** Where he cannot, bodies bear for hours (Carrhae, until the
cataphracts threatened whoever spread out; Lechaeum, 3-5 h of sallies). In both Greek breaks the
trigger named is a threat that *can* close: "seeing the Athenian hoplites also coming against
them" (Lechaeum); the Messenians on the heights behind ("attacked in front and behind, began to
give way", Sphacteria). Being unable to answer is named as a cause beside it ("unable to inflict
any harm themselves"; "helpless for offence"); du Picq's modern form: "The Frenchman wants to
fight, to return blow for blow. If he is not allowed to, this is what happens" (Wagram). **No
number separates the two (A as a rule; no rate).**

**(d) Training, officers, file closers.** Mercer (A): the Brunswick boys who had fled the day
before held in square under round shot because "officers and sergeants ... pushing their men
together, and sometimes thumping them" kept the squares closed. Halkett: the 30th/73rd "thrown into
some confusion" by guns and re-ordered when the enemy drew off. Elite bodies broke all the same
(Lechaeum, Sphacteria, the best-trained of the age); the sallies spent "the best men" first and
the mora grew "fewer and fainter of heart". **No numeric effect of training is sourced.**

**(e) Loss rate against loss so far.** Du Picq (B, a claim): "Man is capable of but a given
quantity of fear. To-day one must swallow in five minutes the dose that one took in an hour in
Turenne's day": a cumulative dose delivered at a faster rate. Against a break on rate (A): the
27th's "more than half ... in a few minutes" and the 40th's 25 men to one round shot, neither
broken; Clark (§6): a battalion that took half its losses within 24 h "may be able to continue the
attack after a few hours". **No source shows a body breaking on rate rather than share; the
record leans the other way (Lechaeum and Sphacteria broke after hours, on a trigger). Not sourced
as a rule.**

**(f) Men in ranks suppressed by fire that does not hit** (for docs/50). The one number is du
Picq's estimate for Macdonald's column: of 22,000 about 7,000 hit and about 12,000 "had lain down
on the road, had played dummy" (about 55 % of a closed column dropping out unhit; "one-half of the
men drop out on the way"): an estimate in an argument, D as a number, and it is men leaving an
advance, not men pinned in a standing body. Lying down at Waterloo was ordered (the Guards "ordered
to lie down", the Royal Scots "form line and lie down", the 92nd "lie down under cover in the
ditch", Somerset's cavalry, *Waterloo Letters* pp. 37, 254, 369-383). **No count of men in ranks
going to ground unordered under fire was found**; §19's pinning trials are of men in foxholes.

### 33.3 Quotations

- Xenophon, *Hell.* 4.5.16-17 (Brownson, via docs/43 §8): "the Lacedaemonians themselves kept continually becoming fewer and fainter of heart, while their enemies were becoming bolder"; "being now desperate, because they were suffering and being slain, while unable to inflict any harm themselves, and, besides this, seeing the Athenian hoplites also coming against them, took to flight."
- Thucydides 4.34 (Crawley): "their caps would not keep out the arrows, darts had broken off in the armour of the wounded, while they themselves were helpless for offence, being prevented from using their eyes to see what was before them, and unable to hear the words of command for the hubbub raised by the enemy".
- Thucydides 4.35: "At last, after many had been already wounded in the confined space in which they were fighting, they formed in close order and retired on the fort"; "For a long time, indeed for most of the day, both sides held out against all the torments of the battle, thirst, and sun".
- Thucydides 4.36: "being now attacked in front and behind, began to give way, and overcome by the odds against them and exhausted from want of food, retreated."
- Thucydides 4.38: "four hundred and twenty heavy infantry had passed over; three hundred all but eight were taken alive to Athens; the rest were killed ... The Athenian loss was small, the battle not having been fought at close quarters."
- Thucydides 4.40: the arrow "would be worth a great deal if it could tell men of honour from the rest".
- Plutarch, *Crassus* 24.6, 25.1, 25.5-6 (Perrin; summarising fetch): "if they kept their ranks, they were wounded in great numbers"; "Crassus, seeing no end to this, began to lose heart".
- Mercer, *Journal* (1870) I pp. 312-313: "The Brunswickers were falling fast — the shot every moment making great gaps in their squares, which the officers and sergeants were actively employed in filling up by pushing their men together, and sometimes thumping them ere they could make them move ... There they stood, with recovered arms, like so many logs".
- Siborne (ed.), *Waterloo Letters* p. 391: the French skirmishers "opened such a close and deadly fire on the Regiment, that in a few minutes it lost more than half its numbers."
- Kincaid (1830) p. 342: "The twenty-seventh regiment were lying literally dead, in square, a few yards behind us."
- Stretton, *Waterloo Letters* p. 401: a round shot "striking his Company on the left flank, put hors de combat more than twenty-five men."
- Halkett, *Waterloo Letters* p. 320: "The fire of some of these Guns on the Square of the 30th and 73rd was at one time so destructive, that it was thrown into some confusion, but the Enemy retiring at the moment, it was brought into order again."
- du Picq, *Battle Studies*: "Man is capable of but a given quantity of fear. To-day one must swallow in five minutes the dose that one took in an hour in Turenne's day"; (Wagram) "Seven out of twenty-two, a third, an enormous proportion may have been hit. What became of the twelve thousand unaccounted for? They had lain down on the road, had played dummy in order not to go on to the end"; "in ancient conflicts, demoralization and flight began in the rear ranks."

### 33.4 What could not be sourced

- Not read (anything known of them is memory and not used): Keegan, *The Face of Battle*; Muir 1998; Nosworthy; Hughes, *Firepower*; Sabin 2000; Goldsworthy 1996; Lendon; Hanson; Dupuy 1987; Rowland 2006 (only his 1989 and 1999 papers, §20).
- Losses before the break from a primary text (Lechaeum's killed before the hill, Sphacteria's wounded): killed totals only.
- The 27th's numbers (478 of 698-747) through a summary of Smith 1998, not read in Smith; its time in square derived; Siborne (musketry) and Hamilton-Williams (artillery at 300 yd) disagree on the fire.
- Carrhae: the main body's loss on the first day; the army's strength.
- Not found in any text: a share of light against mortal javelin or arrow wounds; a measure of the effect of men hit but standing on their neighbours; a body breaking on loss rate rather than share; a count of men in ranks going to ground unordered under fire (other than du Picq's estimate).
- Fox: no ACW regiment standing under artillery it could not answer was extracted (§6's Fox rows are assaults).

### 33.5 What the model takes from it (docs/41 §14)

The rule `CO_BREAK_CLOSING`: a man in the ranks breaks (beyond being shaken) only on a threat
that can close with him now (an enemy on foot within the close-assault distance, the evidence of
being rushed, horsemen, an enemy on his flank or in his rear, his neighbours fleeing): (c), A as a
rule from Xenophon 4.5.17 and Thucydides 4.36, with Carrhae and the Waterloo squares as bodies
that bore hours of loss without one. It adds no number. Not taken, for want of a source: a light
wound counted apart from a man seen to fall (b), steadiness per army (d), a rate law (e).

## Notes

- **Item 1.** This is the document the [Janus] and Biddle papers cite as "Krause, p. 16"; the Wayback PDF has 142 pdf
  pages (report ~30 pp. plus documentation: written AARs, transcribed oral AARs, sketch maps). The printed page
  numbers were not mapped to pdf pages; the "18 minutes" Biddle cites to p. 16 was not looked for. The weather
  sequence (night rain, morning fog, a Shamal from about noon, 200 to 1,400 m) and the 1607-1630 timing agree with
  McMaster [McM] as already in docs/35 §9. The surveyed kill count is for all three troops (and only the surveyed
  part of Ghost's sector). The OCR of the two-column executive summary had to be reordered (marked).
- **Item 2.** The two US wartime handbooks reached do not give tank-gun elevation for the Pz IV or Panther. The pack
  values (Pz IV [-8, +20], Panther [-8, +18]) agree with Chamberlain & Doyle's tables (snippets, page not seen).
  A wartime Allied report reprinted by Carruthers gives +15 for an early long-75 Pz IV (snippet; could be the F2/G
  mantlet, or an error in the report). Jentz & Doyle *Panzer Tracts*, Hunnicutt, the D-manuals (D 655/...), the
  Pantherfibel and the APG / British STT reports were not reached.
- **Item 3.** The 7-48 % and 37-69 % are now first-hand (p. 20). Clark's own warning goes with them: the figures are
  cumulative losses of enlisted men over engagements of 2-22 days, not losses in one action.
- **Item 4.** Not reached. *Understanding War* is not on archive.org. Clark (item 3) is the primary data behind most
  "breakpoint" percentages anyway.
- **Item 5.** The ~1/7 figure appears in Rowland's own words as "a degradation factor of at least 7:1" (riflemen,
  from Marshall's 15 % participation); his own measured rifle ratio is ~10:1 (8:1 at 3:1 force ratio), MGs ~5:1, and
  7.2:1 for a rural MG-rifle mix. *The Stress of Battle* (2006) and the RUSI article itself were not reached. The
  MORIMOC paper gives no suppression duration.
- **Item 6.** Only snippets (search-inside highlights), so the page numbers come from the running heads that show in
  them (pp. 146-147); the full table was not seen. *Forward into Battle*: searched, nothing on ACW ranges in the
  snippets.
- **Item 7.** No document reached gives a rounds-per-yard rate for HE with No. 106. The nearest are the 1916 shrapnel
  rules (5-8 rounds per yard of front at 1,800-2,400 yd for a belt about 10 yd deep), the March 1917 table (7 rounds
  per yard of front + 5 % HE) and Marble's 2:1 for a howitzer shell over an 18-pr shell with the 106. Farndale and
  Bidwell & Graham were not reached.
- **Item 8.** All open figures are estimates; the classified data are not public. Ogorkiewicz (2015) and Jane's
  entries for the A1 were not reached.
- **§19 (agent B4).** The CDEC suppression trials of 1975-78 are reached only through the 1979 Fort Sill symposium (DTIC ADA081134: Bryson's Tables I and II, Allen's fits) and McKearn & Brown (ADA058134); the CDEC reports themselves are limited AD-B numbers and were not reached. Kushnick & Duffy 1972 (AD519874) read. FM 23-55 (1945), FM 7-10 (1944) and Small Arms Training vol. I pam. 7 pt. III (1942) read for area fire. The 2 m / 3.6 s rule is a 1960s target program, not a measurement; docs/03's 'P = 0.5 at 6 m' is the M60's value only.
- **§23 (agent B4).** Krentz (GRBS 26, 1985) read: his ~14 % / ~5 % are dead only, from casualty lists, and he says the Greeks did not pursue far (p. 20), not that most losses fell in the pursuit (correcting docs/41 §2's reading). The share of the loser's dead after the break (~0.65, 0.4-0.8) is an inference (D), not a measurement. Livermore (1900), the Dupuy Institute *Capture Rate Study* (DTIC ADA401069), Berndt via CAA-RP-93-2, du Picq, Thucydides and Fortescue read; Sabin, Goldsworthy, Hess, Dupuy's books, Oman's *Studies* not reached.
- **§21 (agent B4).** No study reached measures the time a successor takes to act: the pauses are single cases (*Infantry in Battle*, 1934; Bradbeer 2019 on Keeble; Chamberlain), so the pause is given as time to learn of the fall plus time to reach a place to command from. The manuals' succession and briefing duties are A (FM 7-10 1942 and 1944, MTP 37 1940, the 1980 platoon pamphlet, AHM 1934, H.Dv. 487, Casey 1862, Reide 1795). Officer loss ratios from Clark ORO-T-289 and Fox. *Infantry Section Leading* 1938 (89 MB scan, no OCR), H.Dv. 130/2a, *Truppenführung*, the 1791 Règlement, the ORO/HumRRO leader studies and Marshall not reached.
- **§20 (agent B4).** Rowland's 2:1 (taken to killed once a position is entered, 'not sensitive ... to anything except to being totally surrounded') is from his own MORIMOC II paper (ADA227842 p. 589); *The Stress of Battle* itself, the RUSI article and his JORS urban paper were not reached (a 3:1 and a 20/60/20 split are seen only as cited, D). Tobruk 1941 from the Australian official history ch. 6 (posts by name, Fell's account). Shils and Janowitz 1948 read as page images. Mercer's journal for the gunners' order. Not reached: Ferguson 2004, ORO-T-40, Dupuy's books, Kellett, Marshall's text, Watson. The sheet's sub-agent opened docs/39 for Brécourt's historical record; no model result is used in the sheet.
- **§22 (agent B4).** Overhead and flanking limits read in FM 23-55 (1945) §185c, FM 23-45 (1943), SS 192 (1918) Sec. 12, Small Arms Training Pam. 7 Pt. III (1939) Lesson 126, FM 23-67 (1984), MCWP 3-15.1 (1996), FM 7-8 (1992), TC 7-9 (1993; a peacetime range rule), the 1917 barrage pamphlet, the 1791 Règlement and Vegetius III.14. Not reached: H.Dv. 73 and 130/2a (MG 34 manual snippets only, ~4 m clearance, page not seen), FM 17-12 (the source of ledger V8's 6 m), WWII FM 23-90, SS 135, FM 6-20, Arrian, Dundas; FM 23-55 Table II is garbled in the scan.
- **§24 (agent B5).** No source reached measures the share of unwounded men who leave the line with a casualty: orders (US 1861 ¶734, Letterman's GO 85 1863, FM 21-11 1943, *Corporal to Field Officer* 1940) and complaints (Hammond 1862 via Longmore, Percy, the Crimea via Hermant) are A/B but qualitative, so `care_carry_p` and `care_escort_return_p` are D. Litter rates from FM 8-10 (1942), Longmore, Knapik ARL-TR-1596, the NZ medical history and Wiltse. B5 re-found Hammond's letter, the 1861 regulation, Longmore's 2½ mph and Knapik's 2.7 ± 1.4 min in the archive.org texts; the other quotations were checked by the sub-agent only. FM 8-10's '300 to 800 yards' is OCR '3 to 800': read the page image. Not reached: Marshall, Beebe and DeBakey, Macpherson, the Kriegs-Sanitätsordnung, the 1791 Règlement.
- **§25 (agent B5).** Loads, expenditure and resupply from the IDR 1911 paras 550-552, FM 7-10 (1949), ORO-R-13 (Korea), the *Official Records* (Gettysburg reports), Baring in Beamish and Siborne. B5 re-found Baring's 'three to four each' and 'reduced more than one half', Siborne's single ditched cart (1848 *History* pp. 305-306; the sheet cites the *Waterloo Campaign* p. 476 for the same footnote), the IDR's 'never be sent back from the firing line', Rickards's 60 rounds and 'absence of forty-five minutes' and '160 rounds to the man' in OR 27.1; the rest were checked by the sub-agent only. `fire_slackens_below_rounds` rests on La Haye Sainte and two ACW reports (B). Not reached: Hughes *Firepower*, Marshall, FM 7-10 1942/1944, H.Dv. 130/2a, Spion Kop, Arnhem, the Imjin, Chosin.
- **§26 (agent B5).** Rates from FM 5-35 (1941) Table XCI, FM 5-34 (1962) Table 19, FM 5-31 (1943), FM 21-45 (1942), *Pionierdienst aller Waffen* (1936) and the 1959 expedient Bangalore. B5 re-found FM 5-31's 'two and one-half sections each hour' and FM 21-45's 'fair protection in about 10 minutes' and 'about an hour and a half'; Table XCI, Table 19 and the *Pionierdienst* figures were checked by the sub-agent only. It replaces the docs/20 §4-§6 D values for probe and detector (7-20x too fast against a party's rate) and the Bangalore placing time where a source gives one. No hand wire-cutting rate and no hedgerow-gap time were found. Not reached: the British *Manual of Field Engineering* 1911 and 1933 (image-only scans), MTP 30, FM 5-25 (1945).
- **§27 (agent B5).** The ballistics stand on the Graz trials of original arms (Krenn, Kalaus and Hall, 'Material Culture and Military History: Test-Firing Early Modern Small Arms', *Material History Review* 42, 1995, open at journals.lib.unb.ca); B5 re-found the 454 m/s mean, the ~2.5 m/s per metre deceleration and the Augsburg breastplate (907 J, 'only with bruises'); the table values (Tables 1-2) and the drill and order books (de Gheyn 1607, Barriffe, Turner 1683, Orrery 1677, Smythe and Barwick 1590-94, Barret 1598, Lee's 1590 proof) were checked by the sub-agent only. The meaning of Krenn's 'PS' column (perforation or indent) is unsettled; `E1_ball_mild_j` and `n_ball` are D from it. No period count of misfires and no period timing of the loading drill was found; `reload_s` 60 s rests on Eltis as cited (B). Not reached: Kalaus 1989 (the Graz report itself), Hall 1997, Williams 2003, the 1594 letter, Elton, Venn.
- **§28 (agent B5).** Klejnowski's range series (31.7 m by hand, 49.22 m with the loop, and his 'highly questionable' on Reffye's gain) re-found by B5; Junkelmann (*Die Legionen des Augustus*), Milks et al. 2019, Seo et al. (Cd), Chow et al. (release speeds), Polybius, Xenophon and DiMaio were checked by the sub-agent only. Launch speeds from ranges and the drag share of range are the sub-agent's point-mass calculation (D). §28.6 answers J1's docs/49 §10 list item by item, as the coordinator asked: crossbow bolt speed, the archer's range error, the archers' and slingers' rank interval and Sellier and Kneubuehl's page are not reached. Not reached besides: Bertosa 2014, Pritchett *GSW* V, Connolly 1997, Murray et al. 2010-11 (as cited only), Richardson 1998, Skov 2013, Korfmann 1973, Olynthus X, Klejnowski's Table 1 (an image).
- **§29 (agent B5).** B5 re-found the AMRL study's 4,472 estimates (mean error 26.6 %, median 20 %; DTIC AD0658582) and MR 1909's 'without alteration of the backsight', 'should not exceed 100 yards' and 'about 10 per cent'; the *Schießvorschrift* 1909 (§152, the §23 Flughöhen table), FM 23-5, Gleaves 1909 and the trajectory tables (T1 Gew 98, T2 .303) were checked by the sub-agent only, and the US heights are D. Sight left high: six reports across 1900-1942 (B/C), one counter-case. Not reached: the Elgin Commission evidence, *Small Arms Training* 1924/1937, *Schießvorschrift* 1921, the HumRRO studies, TM 9-1990, the Ottoman 7.65 mm table.
