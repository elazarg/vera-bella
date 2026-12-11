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

Sheets 11-17 (agent B3, 2026-12-11) serve the encounters of docs/43; same method, same
blindness to the model. A sheet listed here and not yet below is still being written.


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
