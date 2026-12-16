# 65. El Firdan, 8 October 1973

Source dossier for a new encounter: the Israeli 162nd Division's counterattack on the Egyptian
2nd Infantry Division's bridgehead at the Firdan bridge (strongpoint Hizayon), Suez Canal,
8 October 1973. Written 2026-12-16 under the Method of docs/43 (grades A-D; quotation rules;
**written blind to the model**: no simulation was run, no panel file, validation result or model
output was read). The ATGM numbers already in docs/42 §2 (Sagger flight time, MCLOS, trial hit and
kill figures, WSEG Report 249 loss shares, TRADOC Bulletins 1 and 2) are cited, not repeated.

**The weak point first.** The Egyptian side was reached only through Shazly's memoir (his
organisation figures), Gawrych's use of Hamad, and Wikipedia's paraphrase of Hammad and el-Gamasy.
No Egyptian unit document, no Egyptian account at battalion level and no Egyptian loss figure for
the slice was reached. No source gives the hits by weapon at El Firdan. The Israeli side is good:
an IDF History Department report of the time on strongpoint Hizayon (grade A), Adan's memoir
(division commander, B), Gawrych (B), Rabinovich (B/C) and a company commander's own account (D).
Positions are known to about 1-2 km, not to metres. No contemporary map with coordinates was
reached. The IDF report gives Hizayon a map reference, but its grid could not be converted.

## 65.1 Why this encounter, and the slice

A held-out test of **unsupported armour against prepared infantry anti-tank defence**. One tank
battalion attacks across about 5 km of flat open sand. It has no infantry, almost no artillery
and no air support. The sun is low ahead of it, and the dust is thick. It runs into a divisional
bridgehead dug in to 3 km depth. Tanks fire from the canal ramparts on both banks. The infantry
in foxholes let the tanks into the position before firing. Most of the battalion is hit "within
minutes", and the commander is captured. The simulator has not yet met: a mixed anti-tank defence
in range bands (tank guns at 1-3 km from the ramparts, wire-guided missiles, RPG-7 at a few
hundred metres); fire held until the attacker is inside the position; armour charging without
infantry; and a radio net that is jammed and split between two brigades.

**Two attacks, the same ground.** Both are documented at a similar level: times to 15-30 min,
nearest approach to the canal in metres, tank counts.

| | Adini (Bn 19, attached to Gabi Amir's Bde 460) | Yaguri (Bn 113, Natke Nir's Bde 217) |
|---|---|---|
| clock | 10:00-11:30 (HIZ) or 11:00 (GAW, RAB) | ~13:30-14:30 start (ADAN, GAW, HIZ), withdrawn ~16:30 (HIZ) |
| tanks | 21-26 | 18-25 |
| nearest approach to the canal | 450-800 m (three sources agree on 800 m) | ~1,500-2,500 m (ambush sprung) |
| weapons named | Sagger first, then RPG-7 from foxholes, tanks on both ramparts (RAB, ADAN) | tanks on ramparts, Saggers, RPGs, MGs, artillery, all together (ADAN, RAB, BRIK) |
| participant account | Adini via Adan and Rabinovich (interviews) | Brik (company commander, own text); Yaguri's memoir not reached |
| Egyptian account | none reached | el-Gamasy, Hammad (both as cited by en-WP) |

**Recommendation: build Yaguri's attack (afternoon, ~14:30) as the scenario**, because it is the
one with the prepared kill zone ([GAW] p. 49: "killing zone (ard qatl)"), the held fire, the
capture, a first-hand participant text and an Egyptian account. **Adini's attack (late morning)
is the second scenario on the same map and the held-out test.** It crosses the same plain about
1 km further south, and its nearest approach (800 m) is the best-attested distance of the day.
Fit nothing on one and judge the other. Adini met a less ready defence (the morning) and got much
closer. Yaguri met a defence that had been warned and had seen Adini's attack ([GAW] p. 49).
That difference is exactly what a model must reproduce without tuning.

**Slice.** In space, a window of **4.0 km (E-W) x 3.0 km (N-S)**, from 0.3 km west of the old
canal (so it holds the west-bank rampart) to 3.7 km east of it, centred on the Haviva axis just
north of the Firdan bridge (§65.3). The battalion enters at its east edge already moving: it has
crossed 1.5-3 km of plain from the foot of the Havraga ridge, which is outside the window. In
time, from the battalion's entry into the window to its withdrawal past the east edge, **20-40
minutes**. The Egyptian counterattack after ~16:00 and Brik's tank fight at 18:00 are outside
the slice.

## 65.2 Sources and grades

| Key | Source | Reached? | Grade |
|---|---|---|---|
| [HIZ] | IDF General Staff, History Department, Southern Front research branch, file הד-7-116, "מעוז חיזיון" (Strongpoint Hizayon), report with general report and maps, classified "סודי" at the time; scanned on Wikimedia Commons as "Hizayon stronghold. General Report.pdf" (38 pp.) | **page images read** (pp. 1, 2, 14, 16-19; text transcribed here from the images, translation ours) | A (official report of the time, built from unit files: Bde 460 file 271, Bde 217 files 261 and 265, Bde 500, IAF) |
| [GAW] | G. W. Gawrych, *The 1973 Arab-Israeli War: The Albatross of Decisive Victory*, Leavenworth Papers 21, CSI 1996 (armyupress.army.mil PDF, read via web.archive.org) | text and Map 4 image | B (careful official history; Arabic and Hebrew sources, interviews) |
| [AAW] | *An Army at War: Change in the Midst of Conflict*, CSI 2005, ch. on 1973 (armyupress.army.mil PDF, via web.archive.org), pp. 63-69 | text | B/C |
| [ADAN] | A. Adan, *On the Banks of the Suez* (Presidio 1980; English ed.), archive.org item "on-the-banks-of-the-suez-an-israeli-generals-personal-account-of-the-kippur-war", OCR text with printed page headers | text | B (division commander's memoir, with radio logs and interviews) |
| [RAB] | A. Rabinovich, *The Yom Kippur War* (Schocken 2004), ch. 21 "Failed Counterattack"; archive.org e-text (no printed page numbers) | text | B/C (journalist's history from interviews) |
| [BRIK] | Y. Brik, "הקרב על גשר פירדאן" (The battle of the Firdan bridge), kippur-center.org, personal stories (https://kippur-center.org/personal-stories/the-battle-of-the-firdan-bridge/), no date | text (HTML read directly) | D (company commander in Bn 113, decades later) |
| [SHAZ] | S. el Shazly, *The Crossing of the Suez* (American Mideast Research 1980), archive.org e-text with page headers | text | B/D (Egyptian Chief of Staff's memoir) |
| [D42] | docs/42 §2 (this repo): Sagger table, TRADOC Bulletins 1-2, WSEG Report 249, CIA SR IR 75-16 | in repo | A/B |
| [HEWP] | he.wikipedia "מתקפת הנגד של 8 באוקטובר", "עוצבת הסוס הדוהר" (Bde 217), "חטיבה 27", "חטיבה 460", "אסף יגורי", raw text 2026-12-16 | text | C at best (pointer; cites Adan Hebrew ed., Haber & Schiff, Yad Lashiryon, Agranat) |
| [ENWP] | en.wikipedia "2nd Infantry Division (Egypt)", raw text | text | C/D (pointer; its Hammad and el-Gamasy passages are "as cited, not verified") |
| [ARWP] | ar.wikipedia "كوبري الفردان" | text | C |
| [OSM] | OpenStreetMap via Nominatim and Overpass, retrieved 2026-12-16 | data | B for present features |
| [SRTM] | SRTM 30 m via api.opentopodata.org (srtm30m), retrieved 2026-12-16 | data | B (±10 m height; 30 m cells) |
| [AST] | sun computed here (low-precision solar series; ±2 min, ±1°) | computed | B |
| [HAM] | Gamal Hammad, *al-Ma'arik al-Harbiyya 'ala al-Jabha al-Misriyya*, pp. 195-201 | **not reached** (as cited by GAW n. 80, 84 and ENWP) | B/D |
| [GAM] | M. A. el-Gamasy, memoirs (*The October War*) | **not reached** (as cited by ENWP) | D |
| [SHEM] | E. Shemshi, *Storm in October* (Hebrew, Ma'arachot 1986) | **not reached** (cited by GAW n. 84) | D |
| [YAG] | A. Yaguri, *לחיות איתם, כולם שלי* (1978) | **not reached** | D |
| [BRIK2] | Ma'arachot chapter on Brik and Bn 113 (maarachot.idf.il "פרק חמישי") | **not reached** (HTTP 403) | D |
| [YL] | Yad Lashiryon, "עוצמה וכאב" chapters (Adini's attack) | **not reached** (as cited by HEWP) | B/C |
| [DUP] | T. N. Dupuy, *Elusive Victory*; E. O'Ballance, *No Victor, No Vanquished*; C. Herzog, *The War of Atonement*; Asher & Hammel | **not reached** (archive.org lending only) | B/C |
| [SABRI] | Musa Sabri, *Watha'iq Harb Oktobir*, pp. 530-35; H. Abu Sa'ada's own accounts | **not reached** | D |
| [AGR] | Agranat Commission report and testimonies | **not reached** (images only; cited by HEWP) | A |

## 65.3 The ground

**Clocks.** Israeli and Egyptian accounts give the same clock times for shared events: the war
began at "1405" for the Egyptian barrage ([GAW] p. 28), and Israeli accounts give 14:00. Both are
taken here as **UTC+2**. Whether either side kept summer time on 8 October 1973 was **not
verified** (gap). All times below are as printed.

**Light** [AST], 30.66 N, 32.37 E, 8 October 1973, UTC+2:

| Event | Time | Sun azimuth / altitude |
|---|---|---|
| Civil twilight begins | 05:24 | |
| Sunrise | 05:49 | 96° |
| Adini's attack | 10:00-11:30 | 143-170°, 47-53° |
| Yaguri's attack | 14:30 | **236°, 35°** |
| | 15:00 | 242°, 29° |
| | 16:00 | 252°, 18° |
| Sunset | 17:28 | 264° |
| Civil twilight ends | 17:52 | |

Yaguri attacked roughly west (axis about 260-280°). The sun was about 30-40° left of his axis and
35° up: in the crews' eyes, but not on the horizon. Sources: "השמש מסנוורת בעיניים" ("the sun
dazzles the eyes", 13:00 on Havraga; [BRIK]); "It was difficult to make out details because of the
glare" ([RAB], Yaguri scanning Hizayon from Havraga); "אבק רב והשמש בעיניים. הרבה אנחנו לא רואים
במצב הזה, אנחנו רואים רק מטרים בודדים קדימה" ("a lot of dust and the sun in our eyes... we see
only a few metres ahead", [BRIK], during the descent); in the later Egyptian counterattack, "The
setting sun in the Israelis' eyes made aiming difficult" ([RAB]). Adini attacked with the sun
high and to the south. **Weather:** no source reached gives wind, temperature or cloud. Dust from
the tracks and the shelling is in every account ("Dust clouds lifted up around them as they
picked up speed", [RAB] on Adini).

**Points.** Lat/lon WGS84. "Est." = placed from narrative distances on the OSM canal line and SRTM
relief; error is the honest radius.

| Point | WGS84 lat, lon | How fixed | Likely error |
|---|---|---|---|
| Firdan rail swing bridge (modern, opened 2001) | 30.65716, 32.33393 | OSM way 29566925 "كوبري الفردان" (Nominatim) | 50 m; it is a proxy for the 1973 crossing site, see below |
| Old Suez Canal centreline at the bridge latitude | 30.657, 32.3335 | OSM way 5038117, interpolated | 30 m |
| East bank of the old canal (top of the 1973 Israeli sand rampart) | 30.657, ~32.335 | canal width "only 195-220 yards" ([SHAZ] p. 7); SRTM 8-26 m cells at 32.340 | 100 m |
| New Suez Canal centreline (dug 2014-15; **did not exist in 1973**) | 30.657, 32.3454 | OSM way 411577627 | 30 m; it lies 1.1 km east of the old canal, across the inner kill zone |
| Hizayon B (the manned post) | ~30.66, ~32.337 (est.) | [HIZ] p. 1: "על-יד גשר פירדן" (next to the Firdan bridge), at "ק"מ ה-68 של התעלה" (canal km 68); he-WP: north of the Firdan bridge; GAW Map 4 puts "Khizayon" at the bridge | 1,500 m along the canal, 200 m across. The modern bridge is at canal km 65 ([ARWP]); if both kilometre counts are the same, Hizayon is ~3 km south of it: unresolved |
| Hizayon A (day observation post) | ~0.5 km north of Hizayon B | [HIZ] p. 1: "במרחק כחצי ק"מ מצפונו" | as above |
| The two Egyptian bridges of 8 October | north and south of Hizayon | [HIZ] p. 14: "שני הגשרים שהמצרים הקימו, מצפון ומדרום למעוז"; [RAB]: "The Egyptians had erected two bridges adjacent to Hizayon" | 1,500 m |
| Lexicon road (the canal road) | parallel to the canal, < 1 km east of it | [HIZ] p. 1: "ועובר במרחק של פחות מ-ק"מ מהמעוז" | 500 m |
| Haviva road (axis of both attacks) | from the Firdan bridges area east, 9 km to the lateral road Hazizit | [HIZ] p. 1: "... באורך 9 ק"מ, הנמשך מאזור גשרי פירדן מזרחה עד כביש הרוחב "חזיזית"" | course not fixed; 1 km |
| Arov road and the palm grove with swamp (Sagger and tank fire on Yoffe's and Natan's battalions) | ~30.69, ~32.365 (est.) | [ADAN] p. 121: "a palm grove in a swampy area, 3 km east of the canal on the Arov Road"; [RAB]: "two miles north of Hizayon"; [HIZ] p. 18: Arov is "כ-4 ק"מ מצפון ל'חביבה'" | 1,500 m |
| Foot of the Havraga ridge / east edge of the plain (Bn 113's descent) | ~30.665, ~32.39 (est.) | [BRIK]: "לרגלי גבעות הברגה נפרס מישור מערבה של חמישה ק"מ עד קו התעלה" (a plain of 5 km west to the canal); SRTM: the plain at 0-15 m rises to 20-30 m at 32.39-32.40 | 1,500 m |
| Havraga (prepared position on Artillery Road) | on the ridge, ~30.66-30.68, ~32.42 (est.) | [ADAN] p. 120: "the prefortified stronghold of Havraga, on the Artillery Road"; [RAB]: "Havraga Ridge six miles away" from Hizayon | 2,000 m |
| Zrakor (Adan's observation post, "the central and highest dune") | ~30.68, ~32.43 (est.; SRTM 82 m cell) | [ADAN] p. 137: "Zrakor, a high dune hill about 8 km from the canal"; Gawrych Map 4 "Zerakor" NE of Hizayon | 2,000 m |
| Artillery Road (Israeli lateral road on the dune ridge) | ~8-10 km east of the canal | [ADAN] p. 137: "the Artillery Road ridge line on which Zrakor was located" | 2,000 m |
| Zangwill (the plain between Havraga and the bridge; Bn 430 deployed "משני צידי "חביבה" במתחם "זנגביל"") | the plain itself | [ADAN] p. 120; [HIZ] p. 18 | an area, not a point |
| Where Bn 113 was ambushed / Yaguri's tank hit | ~30.665, ~32.355-32.36 (est.), 1.5-2.5 km east of the old canal | [ADAN] p. 140: "About 1,500 meters from the canal"; [BRIK]: after "כ-2500 מטרים של תנועה, כשאנו באמצע המישור"; [RAB]: "slightly north of the route that Adini had taken", "eight hundred yards short of Lexicon Road" | 1,500 m |
| Adini's nearest approach | ~30.657, ~32.342 (est.), 800 m east of the old canal | [HIZ] p. 18; [ADAN] p. 136; [GAW] p. 48 (all 800 m) | 1,000 m N-S, 300 m E-W |

Computed (flat earth at 30.66 N: 0.01° lon = 0.958 km, 0.01° lat = 1.109 km): the New Suez Canal
centreline is 1.14 km east of the old one; Zrakor (est.) is 9.3 km east of the old canal, which
fits Adan's "about 8 km" within the error.

**Window.** 4.0 km x 3.0 km: lon 32.330-32.372, lat 30.650-30.677 (centre 30.6635, 32.351). It
holds the west-bank rampart, the canal, both bridge sites (within the error), the east-bank rampart,
Lexicon, the inner 3.5 km of the plain and both nearest approaches. A 6 x 4 km window (to lon
32.393) would add the foot of the Havraga ridge and the whole charge.

**The 1973 surface.**
- **A flat sand plain**, 10-12 km wide, passable everywhere. [HIZ] p. 1: "המעוז נבנה במישור החולי
  המשתרע ממזרח לתעלה ברוחב 10-12 ק"מ. המישור עביר כמעט ללא מגבלות לתנועות כלי רכב, ונשלט מגבעות
  החול ממזרח ומסוללות התעלה" ("The strongpoint was built on the sandy plain that stretches east of
  the canal, 10-12 km wide. The plain is passable almost without limit to vehicles, and is
  overlooked by the sand hills to the east and by the canal ramparts"). SRTM (2000) across the
  window: 0-15 m, mostly 8-15 m, local bumps of 2-5 m; at 32.39-32.41 it rises to 20-30 m, and the
  dune belt (Havraga, Zrakor, Artillery Road) at 32.41-32.44 has crests of 50-86 m.
- **The ramparts.** The Israeli sand barrier on the east bank: "There the barrier towered 60 feet
  high and as thick at its base" ([SHAZ] p. 8); his diagram (p. 9): "The Sand barrier is 20-25
  meters at base and about 20 m high". The Egyptian west-bank ramparts were not measured in any
  source reached. Both banks held tanks on 8 October: "tank fire from ramparts and barriers on
  both banks of the canal" ([ADAN] p. 136).
- **Egyptian foxholes and trenches.** "Egyptian infantrymen rose out of shallow foxholes" ([RAB],
  Adini); "enemy trenches from which infantry opened fire" ([ADAN] p. 140, Yaguri); "מערך חפוז
  מצרי" (a hasty Egyptian position, [BRIK]). Craters: Yaguri sheltered in "a large bomb crater"
  ([RAB]), "בור שנפער מנפילתו פגז ארטלריה" ([BRIK]).
- **Roads**: Lexicon (paved canal road), Haviva (paved, old road), Arov; "Hoker", a paved tank
  road close to the canal into the strongpoints ([HIZ] p. 1).
- **Water other than the canal**: the swampy palm grove on the Arov road ([ADAN] p. 121), north of
  the window. No sweet-water or irrigation canal on the east bank is mentioned in any source
  reached. The Sweet Water Canal of 1973 ran on the west bank, outside the window (not verified
  here).
- **What a modern map shows that did not exist**: the **New Suez Canal** (2015) and its spoil
  banks, 1.1 km east of the old canal, which cut the inner kill zone; the 2001 rail swing bridge and
  its approach embankments; an unnamed modern canal at 32.39-32.41 south of 30.65 (OSM way
  329684175); farms, roads and settlements east of the canal. The canal itself was widened in
  1975-80 (not verified here).
- **What SRTM (flown February 2000) shows and does not show.** It predates the New Suez Canal, so
  the plain is still whole in it. It shows the dune belt and the general rise to the east well
  (±10 m). It does not resolve 2-5 m dunelets, foxholes, the ramparts' crest (a 20 m barrier on a
  25 m base is about one cell wide; the cells beside the old canal read 8-26 m), the 1973 roads, or
  craters. It also includes whatever was built or levelled between 1974 and 2000. Use SRTM for the
  plain and the ridge; draw the ramparts by hand from [SHAZ]; treat the canal as impassable water
  195-220 yd wide.

## 65.4 Forces by sub-unit

**Israeli: the Yaguri slice.**

| Sub-unit | Tanks / men | Type and gun | State | Source |
|---|---|---|---|---|
| Bn 113, Bde 217 (Lt Col Assaf Yaguri), three companies | **18-25 tanks**: 20 ([HIZ] p. 18: "גד' 217/113 שמנה 20 טנקים"; [BRIK]: "אנו 20 טנקים בגדוד"); 23 entered, 12 "reached right in front of the bridge" (brigade commander, [HIZ] p. 18 n. 2); 25 ([ADAN] p. 140; [GAW] p. 49); 18 "had charged" ([RAB]) | **Sho't Kal (Centurion, 105 mm)**: Bde 217 "הורכבה משלושה גדודי שריון (שוט קל)" ([HEWP], C; not verified in A/B). Ammunition: APDS named only for the evening fight ("פגזי הח"ש", [BRIK]); load not reached | Reservists; leading the brigade since 6 Oct; began the war with 36 tanks, 22 left, about ten hit before 8 Oct "ועוד מספר טנקים עם תקלות" ([BRIK]); "Several tanks with mechanical problems fell behind" ([RAB]) | HIZ, BRIK, ADAN, GAW, RAB |
| Bde 217 commander, Col Natke Nir, with Bn 113 | 1 tank | | rode "with Yaguri's battalion" ([ADAN] p. 140); "bringing up the rear" ([RAB]) | ADAN, RAB |
| Bn 142 (Lt Col Natan), on the right | ~25 (Nir had "some fifty tanks in two battalions", [GAW] p. 49) | Sho't Kal ([HEWP]) | halted: engaged by tanks and Saggers from the palm grove, "two of our tanks and a half-track had been hit" ([ADAN] p. 139); gave covering fire "from behind the hillocks" ([RAB]) | ADAN, RAB, GAW |
| Bn 430, Bde 500 (Lt Col Eliashiv Shemshi), to the south, attached to Gabi Amir | "twenty-five tanks, two half-tracks, and two jeeps" ([GAW] p. 49) | not reached | ordered to give covering fire; did not advance: "they halted at the edge of the hills" ([ADAN] p. 140); "no direct communication between their two tactical headquarters" ([GAW] p. 49) | GAW, ADAN, HIZ |
| Infantry | **none** with the tanks | | "only mine was to attack: without infantry, without artillery, and ... without air support" ([ADAN] p. 161) | ADAN, AAW |
| Artillery | division: "a single battery of four self-propelled 155-mm artillery guns" ([GAW] p. 44); "only three understrength artillery batteries" ([ADAN] p. 139) | | "The most effective weapon for dealing with the advancing infantry was artillery but there was none" ([RAB], later) | GAW, ADAN |
| Air | none for this attack | | [HIZ] p. 18: "התחילה ההתקפה באיחור, רק ב-1430 בערך, וגם אז ללא סיוע אווירי"; over the day 46 sorties in the Hizayon area, 16 against bridges and 30 against forces ([HIZ] p. 19); 24 "around the Firdan Bridge — of which ten took place early in the morning ... two around noon, and the other twelve in the later afternoon" ([ADAN] p. 161) | HIZ, ADAN |
| Radios | jammed; split nets | | "radio communications were terrible and unreliable, primarily due to Egyptian jamming efforts" ([AAW] p. 68); Bn 430 on Bde 500's net took Bn 113 for Bde 460's ([HEWP]); Yaguri's officers did not know of Adini's failure ([RAB]) | AAW, ADAN, RAB |

**Israeli: the Adini slice (second scenario).** Bn 19 (Lt Col Haim Adini), reservists, attached to
Bde 460 (Col Gabi Amir): 26 tanks at 05:00 ([HIZ] p. 18: "גד' 19, בפיקודו של סא"ל חיים עדיני
(26 טנקים)"), 25 ([ADAN] p. 136; [GAW] p. 48), "twenty-one" ([RAB]), 22 ([HEWP] after Yad
Lashiryon). Type: **disputed**: "Magach 3" (M48 with 105 mm; [HEWP] "חטיבה 27", C) against
"Gabi Amir's Armored Brigade with only fifty
M-60 tanks" ([GAW] p. 43). Formation "two companies
in line and a third in reserve" ([GAW] p. 47). Deputy brigade commander Shilo Sasson rode with it
and gave the order ([RAB]). Bn 198 (Yoffe/Yaffe, 25 tanks, [HIZ]) broke off for fuel and ammunition.
No infantry, no artillery preparation. Air: "bombs tossed from a distance without visible effect
by two aircraft" ([RAB]); "at 1050 2 aircraft attacked Egyptian forces in the Firdan area" ([HIZ]
p. 19).

**Egyptian: 2nd Infantry Division (Brig. Gen. Hasan Abu Sa'ada).**

| Element | What is known | Source |
|---|---|---|
| Layout | "Two Egyptian infantry brigades formed the first echelon, with a mechanized infantry brigade constituting the second echelon. The 24th Armored Brigade formed the divisional reserve, but Brigadier General Hasan Abu Sa'ada could commit the tank brigade only in the event of an Israeli penetration" ([GAW] p. 46, after Hamad pp. 195-200) | GAW (B) |
| Brigade numbers | 4th and 120th Infantry, 117th Mechanized, plus 24th Armoured from 23rd Mech Div ([HEWP], citing Shazly Hebrew ed. p. 172; C). [HIZ] p. 1 prints "חט' 14, חט' 120, חט' 17". **Disputed** | HEWP, HIZ |
| The kill zone | "Yaguri now stumbled into a killing zone (ard qatl) between the two forward brigades and straight into the Egyptian mechanized infantry brigade" ([GAW] p. 49); "Warned in advance by intelligence, Brigadier General Abu Sa'ada ... had prepared his forces for the expected attack" (same) | GAW |
| Organic anti-tank weapons of an Egyptian infantry division (Shazly's figures, given for 17 Oct) | "four tank battalions; one BMP battalion; one anti-tank guided weapon battalion; one anti-tank battalion; nine artillery battalions (124 tanks; 36 MALOTKAs; 40 PMPs; 36 anti-tank guns, 85mm; 90 recoiless guns, 82 and 107mm; 535 RPGs; and 108 field artillery pieces ...)" ([SHAZ] p. 258) | SHAZ (B/D) |
| Reinforcement for the crossing | "we reinforced each infantry division with 36 extra anti-tank guided weapons; 21 pieces of self-propelled SU-100 anti-tank guns; and an entire armored brigade" ([SHAZ] p. 258); earlier: "a brigade of tanks (three battalions); one battalion of self-propelled SU-100 anti-tank guns; and an anti-tank guided-weapon (ATGW) battalion" (p. 225); but p. 261: "We had sent over two such anti-tank guided weapon battalions, split into six companies". [GAW] p. 23: "one armored brigade of ninety-six tanks, one commando battalion, and one SU-100 battalion" | SHAZ, GAW |
| ATGWs stripped from other units | "We stripped not merely our strategic reserves, but all units or formations not directly involved in the initial crossing of their organic anti-tank guided weapons in order to reinforce our spearhead infantry" ([SHAZ] p. 34) | SHAZ |
| **Sagger count in the 2nd Division's sector** | **not reached**. From Shazly's figures: 36 organic + 36 reinforcing = **~72 Malyutka launchers in the division** (derived, D); man-pack or BRDM not stated; how many faced Bn 113 not known | SHAZ (derived) |
| Tanks in the sector | "ערב הקרב היו בגזרה זו כ-120 טנקים מצרים" (~120 Egyptian tanks on the eve; [HEWP] citing Adan Hebrew ed. p. 92, C); T-54/55 and T-62 types at Firdan not established. "scores of enemy tanks opened fire from the ramparts and barriers on both sides of the canal" ([ADAN] p. 140) | HEWP, ADAN |
| Bridges | two, adjacent to Hizayon ([RAB]; [HIZ] p. 14); at 12:45 "many enemy tanks" crossing the Firdan Bridge and moving south ([ADAN] p. 138) | RAB, HIZ, ADAN |
| Artillery | heavy all day ([HIZ] p. 18, [ADAN] p. 135); numbers not reached | |
| Digging in | infantry across since 14:20-17:30 on 6 Oct ([GAW] p. 28; [SHAZ] p. 228): about 44-48 h by 14:30 on 8 Oct; first ordered to entrench "approximately three miles east of the canal" ([SHAZ] p. 34); bridgeheads "from two to two-and-a half miles deep" on the evening of 6 Oct ([SHAZ] pp. 228-29); planned expansion on 8 Oct "to a depth of ten to twelve kilometers" ([GAW] p. 50) | GAW, SHAZ |
| Strongpoint Hizayon | Egyptians inside the perimeter from ~01:00-02:00 on 8 Oct; 19 Israelis in three bunkers from 04:00; firing into the bunkers 14:00-17:30; resistance over by ~18:00 ([HIZ] pp. 16-19); "Hizayon was captured late on 8 October as the survivors attempted to exfiltrate out" ([AAW] p. 69) | HIZ, AAW |

## 65.5 The sequence with times (as printed; probably UTC+2)

| Time | Event | Source with quotation |
|---|---|---|
| 05:45-08:00 | IAF strikes bridges and forces at Firdan before the division arrives | [HIZ] p. 18: "משעה 0545-0800 תקף גשרים וכוחות באזור פירדן (2 גיחות נגד גשרים, 2 - נגד כוחות)" |
| 07:53 / 08:06 | Adan orders the attack north to south; Bde 460 moves | [ADAN] p. 119: "At 0753 hours I gave the order to attack from north to south." |
| ~09:00 | Bde 460 reaches the Zangwill plain between Havraga and the bridge | [ADAN] p. 120: "Around 0900 Gabi reached Zangwill, the plain between the prefortified stronghold of Havraga, on the Artillery Road, and the Firdan Bridge." |
| 09:00-11:00 | Bde 460 waits under artillery fire for air support, "constantly moving" | [RAB]: "the force bided its time for close to two hours under heavy artillery fire, constantly moving to avoid presenting a stationary target on the open plain" |
| **10:00 (HIZ) / 11:00 (GAW, RAB)** | **Adini charges** from south of the Haviva road, ~3.5 km from the canal | [HIZ] p. 18: "בשעה 1000 התחיל הגדוד להסתער"; [ADAN] p. 136: "Deployed south of the Haviva Road, some 3.5 km from the canal"; [GAW] p. 47: "At 1100, Adini attacked with two companies in line and a third in reserve." |
| minutes later | Saggers and rampart tanks first, then RPGs from foxholes; stopped at 800 m | [RAB]: "As the tanks raced across the sandy plain, missile and tank fire erupted from the rampart across the canal and from the rampart on the Israeli side. Four tanks were hit by Saggers and began to burn, but the others continued forward. Suddenly, from the seemingly empty terrain to the front, Egyptian infantrymen rose out of shallow foxholes and unleashed RPGs at the charging tanks." [ADAN] p. 136: "When he reached a point 800 meters from the canal he found himself under tank fire from ramparts and barriers on both banks of the canal ... in front of him he saw salvos of Sagger and RPG-7 antitank missiles being fired. Within minutes his tanks were being hit, one after another." |
| ~11:30 | Adini withdraws | [HIZ] p. 18: "ונאלץ לסגת (1130 בערך)" |
| 11:20-11:40 | Adan, on Zrakor, hears fragments: "burning tanks and crewmen being cut down" | [ADAN] p. 137 |
| 12:30-12:45 | Nir and Amir confer; Nir back with his brigade | [ADAN] p. 138: "Gabi and Natke met at 1230 hours. By 1245 Natke was back with his brigade." |
| 13:00 | Bn 113 on the Havraga ridges, looking west into the sun | [BRIK]: "השעה 13:00 ... גדוד שריון מילואים 113 ... עומד על גבעות הברגה וצופה מערבה לעבר תעלת סואץ" |
| 13:15 | Bde 217 moves into the area; Haviva road fixed as boundary with Bde 460 | [ADAN] p. 138 |
| **13:30** | Natan's battalion halted; **Yaguri's still moving forward** | [ADAN] p. 139: "At 1330 hours I noticed that Natke's right battalion (Natan) had halted, while the battalion on the left (Assaf) was still moving forward." [GAW] p. 49: "a second attack toward Firdan bridge at 1330" |
| ~13:30-14:30 | Bn 113 descends "three companies abreast", "wide dispersal", "move fast"; crosses ~2.5 km of plain without contact | [RAB]: "Yaguri's tanks descended from the hills and deployed, three companies abreast."; [BRIK]: "ירדנו מן הגבעות, הגענו לשטח פתוח בשקט יחסי ... אחרי כ-2500 מטרים של תנועה, כשאנו באמצע המישור" |
| **~14:15-14:30** (HIZ: start "1430 בערך") | **Ambush sprung** about 1.5 km from the canal (Adan), in mid-plain (Brik); infantry rise "around them"; tanks on both ramparts, Saggers, RPGs, MGs, artillery together; fire "from three sides" | [ADAN] p. 140: "About 1,500 meters from the canal, they suddenly found themselves almost on top of enemy trenches from which infantry opened fire on them with machine guns and antitank RPGs. At the same time, scores of enemy tanks opened fire from the ramparts and barriers on both sides of the canal, and Sagger missiles were also directed at them." [RAB]: "Almost a mile from the canal, Egyptian soldiers rose out of foxholes around them ... tank and artillery shells, Sagger missiles, and RPGs exploded around the tanks ... with fire coming from three sides." [BRIK]: "אני מזהה שאנו נעים בתוך מערך חפוז מצרי! חי"ר מימין, חי"ר משמאל ... כשבבת אחת נפתחה עלינו אש תופת ממאות קני ארטלריה, טנקים וטילי נ"ט סאגר" |
| 14:15 | Nir reports tanks "being hit and set afire one after another"; Adan orders him back | [ADAN] p. 139 |
| within minutes | 14 tanks hit; Yaguri's tank hit in the tracks; he orders "Keep on firing and pull back"; crew to a crater; captured by an Egyptian officer and put in an APC | [ADAN] p. 140: "Natke ordered a retreat, but within minutes fourteen tanks were hit." [RAB]: "His own tank lurched and stopped as it was hit in the treads." |
| after | Survivors reverse out ~2.5 km; 4 tanks come back, 5 more found with faults | [BRIK]: "אנו נוסעים בהילוך אחורי כ-2500 מטרים!"; [ADAN] p. 140: "Only four tanks, including those of the brigade commander and of company commander Brik, managed to make it back. On the way back they picked up five more tanks which had been delayed due to technical faults." |
| 14:30 | Nir loses radio contact with Yaguri | [ADAN] p. 140 |
| ~16:30 | Withdrawal complete, "many tanks were left in the field" | [HIZ] p. 18: "טנקים רבים נותרו בשטח (1630 בערך)" |
| ~16:00-18:00 | Egyptian counterattack with tanks, APCs and infantry; halted about 18:00 (outside the slice) | [HIZ] p. 18; [BRIK]: "השעה היתה שש אחר הצהריים" |

## 65.6 The quantities

| Quantity | Value (range) | Source | Quotation | Grade |
|---|---|---|---|---|
| **Yaguri: tanks committed** | 18-25 (20 in two independent sources) | HIZ p. 18; BRIK; ADAN p. 140; GAW p. 49; RAB | "20 טנקים"; "23 טנקים, חלק מהם נעצרו בדרך בגלל תקלות טכניות 12 - הגיעו ממש עד לפני הגשר, ונותרו 8 טנקים" (brigade commander, HIZ n. 2); "Of Yaguri's twenty-five tanks"; "Of the eighteen tanks that had charged, only four returned." | A/B/D |
| Yaguri: tanks hit or lost in the charge | 12-18 (ADAN 14 "within minutes"; GAW 18 destroyed; RAB 14 of 18 failed to return; HIZ 23 − 8 = 15) | ADAN p. 140; GAW p. 49; RAB; HIZ | "within minutes, an avalanche of Egyptian fire destroyed eighteen tanks" (GAW) | A/B |
| Yaguri: tanks back the same day | 4 returned from the charge (+5 with faults = 9 of 25, ADAN); 4 left by evening of the war's original 36 (BRIK) | ADAN p. 140; BRIK | "Of Yaguri's twenty-five tanks, only nine made it through that day."; "נשארנו לאחר הקרב הזה בערב 8 באוקטובר רק ארבעה טנקים בלבד" | B/D |
| Yaguri: killed | 32-36 | GAW p. 49; BRIK | "killed thirty-two Israelis"; "הגדוד איבד בקרב זה 36 מאנשיו" | B/D |
| Yaguri: captured | 4 (CO and three) | GAW p. 49; HIZ p. 18; RAB | "Yaguri and three other soldiers were captured."; "ו-4 נפלו, בכללם המג"ד, בשבי" | A/B |
| Bde 217 missing at evening | 54 | ADAN p. 140; GAW p. 49 | "Natke's brigade would report fifty-four men missing in action" | B |
| Yaguri: distance at which the ambush was sprung (from the canal) | 1.5-2.5 km (ADAN 1,500 m; RAB "almost a mile" and "eight hundred yards short of Lexicon Road"; BRIK mid-plain after 2.5 km of a 5 km plain; Hammad: penetration allowed "until a distance of 3km from the channel", as cited by ENWP, not verified) | ADAN p. 140; RAB; BRIK; ENWP | see 65.5 | B/C/D |
| Yaguri: range from the nearest Egyptian infantry when fire opened | point-blank to a few hundred metres ("around them", "infantry right, infantry left", "almost on top of enemy trenches"); no number | RAB; BRIK; ADAN p. 140 | | B/D (qualitative) |
| Yaguri: time from fire opening to the losses | "within minutes" (ADAN, GAW); "Within seconds we lost contact" ("בתוך שניות איבדנו קשר", BRIK); half an hour (el-Gamasy, as cited by ENWP: "thirty tanks were destroyed during a battle that lasted half an hour", not verified) | ADAN; GAW; BRIK; ENWP | | B/D |
| Yaguri: tanks the Egyptians claim | 30 destroyed of 35 (el-Gamasy); "8 intact tanks were seized" (Hammad); both as cited by ENWP, not verified | ENWP | | D |
| **Adini: tanks committed** | 21-26 (RAB 21; HEWP 22; ADAN, GAW 25; HIZ 26 at 05:00) | as named | | A/B/C |
| Adini: tanks hit | 18-20 (HIZ "20 טנקים נפגעו"; GAW "eighteen of his twenty-five tanks within minutes"; ADAN: 6 "burning, totally destroyed", only 7 of 25 operable; RAB: 7 left behind, 14 returned, 7 fit; HEWP 15 of 22 destroyed) | HIZ p. 18; GAW p. 48; ADAN p. 136; RAB | | A/B |
| Adini: Sagger hits named | 4 tanks "hit by Saggers" early in the charge | RAB | "Four tanks were hit by Saggers and began to burn" | B/C (the only weapon-specific count found) |
| Adini: nearest approach to the canal | 450-800 m (HIZ, ADAN, GAW 800 m; RAB "five hundred yards"; HEWP 500 m) | HIZ p. 18; ADAN p. 136; GAW pp. 47-48; RAB | "הגדוד התקרב למרחק של כ-800 מ' מהתעלה"; "penetrated to within 800 meters of the canal" | A/B |
| Adini: start distance from the canal | ~3.5 km | ADAN p. 136 | "some 3.5 km from the canal" | B |
| Adini: killed / wounded | killed 7 + 12 missing (HIZ); 19 (RAB); 20 (ADAN, GAW); wounded 13 (HIZ), "dozens" (ADAN) | HIZ p. 18 and n. 1; ADAN p. 136; GAW p. 48 | "האבדות הסתכמו ב-7 הרוגים, 13 פצועים, בכללם המג"ד ו-20 טנקים נפגעו"; n. 1: "כך היו 12 נעדרים" | A/B |
| Adini: duration of the charge | 1.5 h start to withdrawal (HIZ 10:00-11:30); losses "within minutes" | HIZ; GAW; ADAN | | A/B |
| Division, whole day | 170 tanks at the start, 100 at the end; ~40 severely damaged, 25 left behind | ADAN p. 153 | "We had started the fighting on the morning of 8 October with 170 tanks and finished with 100." | B |
| Egyptian losses in either slice | **not reached**; named dead: "Colonel Fatin Diyab and Lieutenant Colonel Ibrahim Zeydan, the latter a battalion commander" | GAW p. 49 | | B |
| Missiles fired | **not reached** for Firdan. War-wide: "6,000 to 8,000 SAGGERs" (Israeli estimate) | D42 (WSEG p. 9) | | A/B |

## 65.7 Saggers at El Firdan: what the sources establish

- **They were there and were fired.** Every account names Saggers among the weapons. Adini's charge
  is the only case with a weapon-specific count: "Four tanks were hit by Saggers" ([RAB]; source
  of the count not given). For Yaguri, Saggers are named in a list with rampart tanks, RPGs,
  machine guns and artillery ([ADAN] p. 140; [RAB]; [BRIK]). [AAW] p. 67 says each battalion "was
  virtually destroyed within minutes by Egyptian antitank missile and rocket fire". [GAW] (pp.
  48-49) and [HIZ] (p. 18) name tanks, AT missiles, guns, mortars and artillery without weights.
- **The shares cannot be separated.** No source counts hits by weapon at El Firdan. The tank
  guns on both ramparts were firing at 0.8-2.5 km, the Saggers' best band (D42: trial kill over
  60 % at 1-3 km), so they had the same reach. War-wide, Saggers killed 6.7-24.3 % of a sample of
  Israeli tank losses, and tanks and AT guns killed 70-90 % (D42, WSEG). Nothing reached shows
  that El Firdan differed.
- **Range bands, as far as they go.** Adini: Saggers and rampart tanks first, during the run-in;
  RPGs only when infantry rose from foxholes close in, the closest at "five yards" ("An Egyptian
  soldier five yards in front of his tank hit the turret with an RPG before he was run down",
  [RAB]). Yaguri: all at once, with infantry "around them" ([RAB]; [BRIK]). Earlier that day,
  Sagger teams with tanks in the palm grove 3 km east of the canal engaged at long range ([RAB]:
  "long-range fire from tanks and Sagger teams"; [ADAN] pp. 121, 139). Brik, in his evening
  counterattack at 1-1.5 km: "לשמחתי לא ירו המצרים טילי נ"ט סאגר בזמן תנועתנו לכיוונם" ("to my
  relief the Egyptians fired no Sagger missiles while we moved towards them"). His own tank in the
  charge was disabled by artillery, not by a missile:
  "הטנק נפגע מארטילריה, התותח נפגע והפסיק לתפקד".
- **Visible missiles, wires, crew reactions**: Adini "saw salvos of Sagger and RPG-7 antitank
  missiles being fired" ([ADAN] p. 136). No account of wires, launch sites or evasive drill at El
  Firdan was reached.
- **Egyptian doctrine reached.** Saggers and RPG-7 were to be the main tank killers: "(both
  infantry weapons that could be effective at maximum ranges of one mile and 325 yards,
  respectively)" ([GAW] p. 20). The first waves, "armed with Saggers, bypassed the Israeli
  strongpoints and deployed one kilometer in depth, establishing ambush positions" ([GAW] p. 28).
  ATGWs were stripped from all other units to thicken the spearhead, and the bridgeheads were
  shortened to "raise the density of ATGWs along each mile of front", with "supporting artillery
  and anti-tank fire from our own west bank" ([SHAZ] p. 34). The kill zone was a deliberate choice:
  "attract his armored forces to a killing zone inside the head of the division bridge and allow it
  to penetrate the forward defense position", fire opened "under the orders of the commander of
  the second division" (Hammad, as cited by ENWP, not verified). **Not reached**: ranges assigned
  to RPG, Sagger and guns; team size and missiles carried at Firdan (D42 gives the Soviet man-pack
  team of 3 with four missiles); man-pack versus BRDM; who gave the order to fire below division.
- **Israeli tactics that day and the change after.** Tanks only, a charge "in line, cavalry style"
  ([GAW] p. 49): "Israeli armor units lacked enough infantry, mortars, or artillery to suppress
  Egyptian foot soldiers armed with antitank missiles" ([GAW] p. 20). No anti-Sagger drill is
  mentioned on 8 October. The change came within days: "Adan ensured each of his tank battalions
  had a small armored infantry unit attached to it, with the infantry mounted in the modern M113
  armored personnel carriers" and parachute battalions were attached ([AAW] p. 69). The Sagger watch
  and the suppression drill are in TRADOC Bulletin 2 (1975), D42.

## 65.8 What is disputed

- **Adini's start time**: 10:00 ([HIZ], from Bde 460's file) or 11:00 ([GAW], [RAB]); Adan hears
  of it at 11:20-11:40. Range **10:00-11:00 start, losses by 11:30-11:40**.
- **Yaguri's start time**: moving at 13:30 ([ADAN], [GAW]); "about 1430" ([HIZ]). Losses reported
  at 14:15 ([ADAN]). Range **13:30-14:30 start**. The charge across the plain took perhaps 10-30
  min (no speed is given anywhere).
- **Yaguri's strength**: 18-25 tanks (see 65.6). The brigade commander's 23 includes tanks that
  stopped with faults; [RAB]'s 18 is those that charged. Use **18-23 in the window**.
- **Where the ambush was sprung**: 1.5 km ([ADAN]) to ~2.5 km ([BRIK]) from the canal; 3 km
  (Hammad, as cited). Gawrych's Map 4 draws Yaguri's arrow coming down from the north-east near
  Zerakor, not straight from the east (schematic, 10 km scale bar).
- **Tank types**: Bn 113 Sho't Kal ([HEWP] only); Bn 19 Magach 3 ([HEWP]) or M-60 ([GAW]).
- **Egyptian brigade numbers**: 4/120/117 ([HEWP] after Shazly) or 14/120/17 ([HIZ] p. 1).
- **Egyptian ATGW battalions**: one per division ([SHAZ] p. 225) or two for the whole front
  "split into six companies" ([SHAZ] p. 261). The division's total launchers are therefore
  36-72 (derived).
- **Egyptian claims** (el-Gamasy: 35 tanks, 30 destroyed in half an hour; Abu Sa'ada: around 300
  tanks over several days, as cited by ENWP) are well above every Israeli count.
- **Losses in the slice by weapon**: not separable (65.7).

## 65.9 What this encounter tests

Existing mechanisms it exercises:
- Tank gunnery at 0.8-3 km from hull-down rampart positions against moving tanks in dust and glare.
- Infantry anti-tank fire at short range (RPG-7) from foxholes; machine guns against crews who
  bail out; capture of crews (prisoners_taken).
- Artillery on a moving battalion (Brik's tank disabled by shellfire).
- Morale and the decision to break off: "Keep on firing and pull back".
- Command state: one of three battalions attacks; flank battalions halt; two brigades share no
  net; the attacker's officers do not know the morning attack failed; the brigade commander rides
  at the rear.
- Light: low sun ahead and to the left (az 236°, alt 35° at 14:30) and dust.

What it needs that does not exist (one line each):
- **Fire held to a set range or trigger** ("let them in"): a defender doctrine knob: fire on
  order, or when the enemy is inside a line. Report the knob; do not fit it.
- **Mixed anti-tank defence by range band**: tank guns at the ramparts, Saggers, RPG-7, recoilless
  guns (B-10/B-11), 85 mm and SU-100 guns. The first build has tank guns, RPG-7 and MGs; the 9M14
  (guided, D42 §2) comes second.
- **Ramparts as terrain**: a 20 m sand wall with tank positions on top, on both banks; the canal as
  impassable water 180-200 m wide.
- **Dust** raised by tracks and shells as a line-of-sight block that grows with speed and fire.
- **Sun glare** in the attacker's sights (no source gives a number; docs/42 may hold one).
- **Jammed and split radio nets** between units of two brigades.
- **Mechanical drop-out** during the approach (several of 20-25 tanks fell out with faults).
- **Reverse withdrawal** under fire ("go back in reverse gear", [RAB]; 2,500 m in reverse, [BRIK]).

## 65.10 Proposed bands (from the sources only; wide)

Scenario `firdan-yaguri` (window 65.3, ~14:15-14:45 UTC+2). The attacker is Bn 113 with 18-23
Centurions entering from the east at speed, Bde 217 commander's tank at the rear; no infantry,
artillery or air. The defender is the 2nd Infantry Division's position in the window: infantry in
foxholes with RPG-7 and MGs at 1.5-3 km from the canal, tanks on both ramparts, and (second build)
Sagger teams. Weapon counts on the Egyptian side are **not sourced at this scale**: give them as
a range and say so. Scenario `firdan-adini` uses the same map, entering 1 km further south, and
is the held-out test.

| # | Metric | Label | lo | hi | Grade | Source |
|---|---|---|---|---|---|---|
| 1 | attacker_wins | Bn 113 reaches the canal or a bridge | 0.0 | 0.05 | A/B | HIZ, ADAN, GAW, RAB, BRIK |
| 2 | attacker_tanks_lost_share | share of tanks committed that are hit and not brought back | 0.55 | 0.9 | A/B | HIZ (15/23), ADAN (14/18-25), GAW (18/25), RAB (14/18) |
| 3 | attacker_tanks_lost | tanks hit and not brought back | 12 | 18 | A/B | as row 2 |
| 4 | loss_within_10min_share (new) | of the tanks finally lost, the share hit within 10 min of the Egyptian fire opening | 0.6 | 1.0 | B/D | ADAN "within minutes fourteen", GAW "Within minutes", BRIK "בתוך שניות" |
| 5 | nearest_approach_m (new) | closest a tank gets to the old canal's east bank | 1,000 | 3,000 | B/C/D | ADAN 1,500 m; RAB "almost a mile"; BRIK ~2,500 m; HIZ "12 reached right in front of the bridge" (pulls lo down) |
| 6 | defender_open_fire_gap_m (new) | distance from the lead tanks to the nearest Egyptian infantry when fire opens | 0 | 500 | C/D | RAB "rose out of foxholes around them"; BRIK; ADAN "almost on top of enemy trenches" |
| 7 | attacker_killed | crew killed | 25 | 40 | B/D | GAW 32; BRIK 36 |
| 8 | prisoners_taken | Israeli crew captured | 2 | 8 | A/B | GAW, HIZ: 4 |
| 9 | destruction_duration_s (new) | from fire opening to the last tank of the battalion leaving or stopping | 300 | 1,800 | B/D | ADAN, GAW "within minutes"; el-Gamasy "half an hour" (as cited) |
| 10 | defender_losses | Egyptian killed and wounded | — | — | — | **not reached: no band** |
| 11 | loss_by_weapon_share | share of tank losses by weapon (tank gun, Sagger, RPG, artillery) | — | — | — | **cannot be separated from the sources** (65.7); war-wide Sagger share 0.07-0.24 (D42) is not an El Firdan band |

Held-out `firdan-adini`, same columns: attacker_wins 0.0-0.05 (A/B); tanks hit 18-20 of 21-26,
share 0.7-0.95 (A/B; HIZ "20 טנקים נפגעו" of 26; GAW 18/25); nearest_approach_m 450-800 (A/B);
killed 7-20 plus up to 12 missing (A/B); attack start to withdrawal 1.0-1.5 h with the losses
"within minutes" (A/B); Sagger hits 4 of the early losses (RAB, C, one source).

## 65.11 Not reached / gaps

- **Egyptian sources**: Hammad, *al-Ma'arik al-Harbiyya* pp. 195-201; el-Gamasy's memoir; Musa
  Sabri's documents; any account by Abu Sa'ada or by the 2nd Division's brigades or battalions;
  sis.gov.eg communiqués (the brief's starting URL, not opened); group73historians.com. No Egyptian
  figure for this slice was verified; Egyptian losses are unknown.
- **Egyptian weapons at the point of attack**: Saggers (number, man-pack or BRDM, which unit),
  RPG-7 per platoon, recoilless guns, 85 mm guns, SU-100s, tank numbers and types (T-54/55 or
  T-62) in and behind the window. Only division-level figures from Shazly were reached.
- **Positions in metres**: Hizayon's grid reference "436393" ([HIZ] p. 1) could not be converted
  (grid not identified); the aerial photographs in [HIZ] were not georeferenced. The 1973 Firdan
  bridge site against the modern bridge (km 65 vs Hizayon at km 68) is unresolved. Havraga, Zrakor,
  Zangwill, Arov and the Artillery Road are placed from narrative distances only, to 1.5-2 km.
- **Clocks**: summer time on 8 October 1973 on either side not verified.
- **Weather**: no wind, temperature or visibility figure reached.
- **Israeli detail**: Yaguri's memoir (1978); Shemshi's *Storm in October*; Brik's Ma'arachot
  chapter (403); Yad Lashiryon's chapters and maps; the Bde 217 and Bde 460 unit files themselves
  (cited inside [HIZ]); Adan's Hebrew edition; Bergman and Meltzer; the Agranat testimonies;
  Herzog, Dupuy, O'Ballance (lending only). Speeds, formation intervals, ammunition loads and the
  exact tank models (Sho't Kal; Magach 3 or M60) are not established in A/B sources.
- **[HIZ] pages read**: 1, 2, 14, 16-19 of 38 (the chronology tables on pp. 22-33 and the
  aerial photographs were not read).
- **Kills by weapon at El Firdan**: no source; WSEG Report 249's sample was not checked for
  8 October tanks.
- **Unverified from memory, left out**: Yaguri's tank's exact place; the "hold fire until 300 m"
  form of Abu Sa'ada's order (reached only as Hammad's general kill-zone description, as cited);
  the Egyptian unit that captured Yaguri.

## 65.12 The build and the claim record (frozen 2026-12-16, before the first run)

Sections 65.1-65.11 are the dossier, written blind to the model. This section is the builder's:
what was built from it, what had to be assumed, and the claims the first run is judged by. It was
committed before any run of the scenario.

**Built**: pack `data/eras/1973-sinai` on the 1973 pack (Israel and Egypt; one weapon added, the
RPD; the Egyptian infantry platoon; `anti_tank.at_fire_m` 300 m from [GAW] p. 20), scenario
`el-firdan` written by `tools/gen/1973-el-firdan/gen.py`. No Rust was changed for the first build.
Yaguri's attack is the scenario; Adini's (the held-out second attack, 65.10) is not built yet.

**Inputs that no source gives at this scale (all D; the first things to doubt if a band fails)**:

| Input | Taken | Range the sources allow |
|---|---|---|
| Egyptian tanks on the ramparts in the 3 km window | 20 T-55, 10 on each bank | 12-36; the type is not established |
| Egyptian infantry in the window | 12 platoons of 29: 6 across the axis ~1.6 km from the canal, 3 on each flank ~2.5-3 km from it | not counted in any source |
| RPG-7 | one a squad (36) | one or two a squad ([SHAZ] p. 258: 535 in the division) |
| Where fire opens | an Israeli within 600 m of the centre of the trench line: the leading tanks ~2 km from the canal | 1.5 km ([ADAN]), ~2.5 km ([BRIK]), 3 km (Hammad, as cited) |
| The order to pull back | given when 3 tanks are knocked out | "one after another" ([ADAN] p. 139); no count |
| West-bank rampart | 24 m | not measured; the east-bank barrier is 18 m ([SHAZ] p. 8) |
| Intervals of the Israeli line | 70 m | "wide dispersal" ([RAB]) |
| Wind, dust | 2 m/s northerly, dusty ground | no source |

**Left out of the first build**: wire-guided missiles (second build, docs/66); the Egyptian
artillery (heavy in every account; Brik's own tank was disabled by it); recoilless guns, 85 mm
guns, SU-100s; radio jamming; the flank battalions; mechanical drop-outs on the approach (the 20
tanks are those that charged). With the missiles and the artillery missing, the first build
should if anything **lose fewer tanks** than the record: a result inside the loss band without
them would itself need explaining.

**The ground as built**: SRTM heights (2000) for the plain, which is not flat at 30 m sampling:
hollows and swells of 5-10 m (data error ~5-10 m, so partly noise) leave about half of the plain
out of sight of a tank on either rampart at any one place. The canal zone is re-levelled and the
1973 ramparts drawn on it (the scenario file's header gives the figures).

**Claims** (bands in `data/eras/1973-sinai/validation.toml`, `role = "held_out"`):

| # | Claim | Source, grade | Measured by | Band |
|---|---|---|---|---|
| C1 | The battalion does not reach the bridge | HIZ, ADAN, GAW (A/B) | `attacker_wins` | 0-0.05 |
| C2 | 12-18 of its tanks are knocked out or left on the field | ADAN, GAW, RAB, HIZ (A/B) | `attacker_vehicles_lost` | 12-18 |
| C3 | A few crewmen are captured | GAW, HIZ (A/B) | `prisoners_taken` | 2-8 |
| C4 | 30-75 crewmen are hit | GAW, BRIK (B/D; the mapping D) | `attacker_incapacitated` | 30-75 |
| C5 | Most of the tanks lost are lost within 10 minutes of the fire opening | ADAN, GAW, BRIK (B/D) | read from the event log (no metric yet) | 0.6-1.0 of the losses |
| C6 | No tank gets nearer the canal than 1-3 km | ADAN, RAB, BRIK (B/C/D) | read from the tracks (no metric yet) | 1,000-3,000 m |
| C7 | From the fire opening to the last tank leaving or stopping: 5-30 min | ADAN, GAW; el-Gamasy as cited (B/D) | read from the event log | 300-1,800 s |
| C8 | Losses by weapon | none (65.7) | reported, **not judged** | no band |

C5-C7 have no metric in the harness: they are read by hand from the first runs and reported
with them. Egyptian losses have no band (65.6: not reached).

## 65.13 First result (2026-12-16; recorded unchanged)

One run, seed 1, of the scenario and bands as committed in `b6d4e0a8`, on the engine of
`670ca0f5` (no Rust changed): `RB_WIP=1 rb replay --pack "$(tools/stage-pack
data/eras/1973-sinai)" --scenario el-firdan --seed 1`, 5.5 min of wall time for 1,800 s. The
four-seed `rb validate` read-out has not been run yet (about 25 min); the figures below are read
from this one run's record.

**What happened.**

| Time | Event |
|---|---|
| 0 s | 21 tanks at the east edge, moving west at about 6 m/s |
| 103 s | C Company's machine guns open on men of the south flank platoons seen at 250-550 m; the Egyptians fired on answer with small arms from 126 s |
| 175 s | the first tank is within 600 m of the trench line (the cue for the defence to open fire) |
| 220 s | A Company 3 stops with a broken track, hit by rifle fire at 400 m (see finding 3) |
| 243-292 s | 8 RPG-7 hits at 26-228 m, 7 of them through the armour; A Company 1, 4, 6, 7 and B Company 6 are knocked out between 274 and 308 s, all in the centre trench line, 1.5-1.6 km from the canal |
| 278-284 s | one T-55 on the east rampart is knocked out by two 105 mm APDS rounds at 1,590 m (three such rounds were fired in the whole run) |
| 288 s | the third tank is knocked out: the order to pull back |
| 507-572 s | the 15 tanks still running are back at the east edge |
| to 1,800 s | the run goes to its limit (finding 5) |

**The 20 Egyptian tanks on the ramparts never fired a round.**

**Against the claims.**

| # | Claim (band) | Seed 1 | |
|---|---|---|---|
| C1 | does not reach the bridge (0-0.05) | no tank nearer than 1.5 km | met |
| C2 | tanks knocked out or left (12-18) | 5 knocked out and 1 immobilised and left: 6 of 21 | **missed, low** |
| C3 | crewmen captured (2-8) | none in the event log | **missed** |
| C4 | crewmen hit (30-75) | 19 down (13 of them dead) and 4 routed: 23 | **missed, low** |
| C5 | losses within 10 min of the fire opening (0.6-1.0) | 5 of 5 within 3 min of the first fire | met |
| C6 | nearest approach to the canal (1,000-3,000 m) | 1,511 m (A Company 5) | met |
| C7 | fire opening to the last tank leaving (300-1,800 s) | 126 s to 572 s: 446 s | met |
| C8 | losses by weapon (no band) | all 5 by RPG-7 at 26-145 m; tank guns none | reported |

Egyptian losses: 1 tank of 20; 13 infantrymen down (9 dead) of 348, most of them RPG gunners
hit by the tanks' machine guns.

**Findings (nothing was changed to meet a band).**

1. **The rampart tanks are silent because of a key fitted on the Golan.** The Egyptian doctrine
   takes the base pack's Syrian tank doctrine, whose `ap_min_p` (0.55: a crew opens on armour
   only when it judges a first-round hit at least that likely) was fitted on the Valley of Tears,
   where attacking Syrian tanks closed to under 1 km. A T-55 at 1.5-2.2 km judges its chance
   below that and holds its fire for the whole run. The record has "scores of enemy tanks"
   firing from both ramparts at those ranges ([ADAN] pp. 136, 140). This is what a held-out
   encounter is for: the fitted rule does not carry over from tanks attacking to tanks firing
   from prepared positions. General mechanisms to weigh, none built: a range known from a
   prepared position (a range card) raising both the judged and the true first-round chance;
   fire by platoon on order at long range. Until one is built and sourced, the model has no
   tank-gun fire at 1-3 km in this defence.
2. **The whole loss is the RPG-7 at under 150 m.** Only the tanks that drove onto the centre
   trench line were hit; the others, 300 m or more from any foxhole, were untouched and drove
   home. With no missiles, no artillery and silent tank guns, the 300-3,000 m band is empty: the
   loss is low in the direction 65.12 expected, and this is the gap the wire-guided missile
   (second build) and finding 1 have to fill, not the RPG count.
3. **A rifle bullet broke a Centurion's track at 400 m** (A Company 3, 220 s: "track_right_front
   hit" after AKM hits). 269 small-arms hits on tanks were logged in the run. Suspect as a
   mobility kill; logged for the armour rules, not changed here.
4. **The tanks saw the flank infantry first.** Men of the south flank platoons were seen in
   their shallow foxholes at 250-550 m and machine-gunned 70 s before the leading tanks reached
   the trench line, so the "sack" was not silent. [BRIK] does say they saw "infantry right,
   infantry left" before the fire opened; whether the Egyptians were that visible is the
   scenario's (foxholes without camouflage on open sand), not sourced either way.
5. **The scenario's end rule did not hold**: the immobilised tank of finding 3 still counts as
   in action, so the run went to its limit. A fault of the scenario file's rule, corrected with
   the second build; it changes no figure above.
6. **No crewman was captured**, though 5 crews bailed out among the trenches.

## 65.14 Second build: the missile teams (frozen 2026-12-16, before its first run)

The wire-guided missile is now a general mechanism of the engine (docs/66, commit `421f8706`):
flown tick by tick under its operator's control, fitted on the 1975 trial figures on a firing
range (`drill-atgm-range`) and on nothing from this battle. The scenario `el-firdan` now has
the missile teams; the first build is kept as the variant `el-firdan-no-missiles`. The bands and
claims of 65.12 are unchanged.

**Added to the scenario (all D):**

| Input | Taken | Range the sources allow |
|---|---|---|
| 9K11 Malyutka man-pack teams in the window | 12, four missiles each (48) | 36-72 launchers in the division ([SHAZ] pp. 258, 261); pro rata 11-22 in the window, thickened at the point of attack by an unknown amount |
| Where | 4 on the east-bank barrier between the tanks ([RAB]: "missile and tank fire erupted from the rampart across the canal and from the rampart on the Israeli side"); 4 on the plain 0.8 km behind the trench line; 2 behind each flank; those on the plain on the highest ground within 150 m | not in any source |
| Operators | `trained` (8 months) | the trials' "skilled operator" is `veteran` (12); the Egyptian gunners' training is not in a source reached |
| Fire discipline | sited to cover the kill zone, fire held until armour reaches it or the defence's cue (the same cue as the others) | 65.9 |

**Not added**: any Israeli reaction to the missiles (none is in the record of 8 October; the
countermeasure rules are queued in docs/66 §6, so the tanks neither see a missile coming nor
turn away from it); the missile's 500 m minimum range and its operator's exposure to the tanks'
machine guns are in the mechanism.

**Scenario fault of the first build corrected**: a second end rule (after 15 min, no Israeli
tank still in action within 1.2 km of the bridge), so that an immobilised tank does not keep the
run going (65.13, finding 5). No other change; the rampart tanks' opening rule (finding 1) is
left as it is.

**What the builder expects, written before the run** (a guess, not a band): the missiles reach
the tanks the RPGs could not, so more are lost than the first build's 6, most of the added
losses at 1-2.5 km and during the withdrawal (15 tanks reversing 1.5 km in the open for four
minutes); something like 9-15 of 21. Fewer if the rise-and-fall of the plain hides the tanks
from the teams on the ground, or if the tanks' machine guns pin the operators.

## 65.15 Second build, first run (2026-12-16; recorded unchanged)

Seed 1 of the scenario as committed in `d235c406`, on the engine of `421f8706`; the run ended
by its rule at 326 s (78 s of wall time).

| Time | Event |
|---|---|
| 53.5 s | C Company 4 sees the south flank's first missile team at 1,121 m and destroys its launcher with one 105 mm APDS round, before any missile is fired |
| 83.5 s | the north flank teams open fire on A Company crossing their front at 760-1,040 m, with the leading tanks still 2.8 km from the canal |
| 90-168 s | 11 missiles launched by three teams at 760-1,180 m, flights of 6.6-10.3 s: 4 hits, all through the armour (A Company 4, 5, 6, 7 knocked out), 7 misses; no operator lost control |
| 151.5 s | the third tank is knocked out: the order to pull back, with the leading tanks 2.2 km from the canal |
| 160-170 s | C Company 1 knocked out by an RPG-7 in the rear at 289 m, passing the south flank |
| 326 s | the 16 tanks still running are back at the east edge: the defender has held |

| # | Claim (band) | Seed 1 | |
|---|---|---|---|
| C1 | does not reach the bridge (0-0.05) | no tank nearer than 2.2 km | met |
| C2 | tanks knocked out or left (12-18) | 5 of 21 | **missed, low** |
| C3 | crewmen captured (2-8) | none | **missed** |
| C4 | crewmen out of action or broken (30-75) | 1 (5 wounded in all, 1 of them out of action) | **missed, low** |
| C5 | losses within 10 min of the fire opening (0.6-1.0) | 5 of 5 within 90 s | met |
| C6 | nearest approach (1,000-3,000 m) | 2,243 m | met |
| C7 | fire opening to the last tank leaving (300-1,800 s) | 83 s to 326 s: 243 s | **missed, short** |
| C8 | losses by weapon (no band) | 4 by missile at 764-897 m, 1 by RPG-7 at 289 m, tank guns none | reported |

**Findings.**

1. **The missile works as a weapon of the defence**: 4 hits of 11 by `trained` operators on
   tanks crossing at 0.8-1.2 km, every hit through the side armour and every tank hit knocked
   out. The losses now come at the range the record gives them, not at 100 m.
2. **A fault of the scenario, not of the model: the flank teams did not hold their fire.** Their
   order (cover the kill zone, fire held) opens when armour is within the team's own distance to
   that place, which for a team on the flank, 1.5 km from the centre of the trench line, is any
   tank passing its front. The ambush was therefore sprung at its mouth, 2.8 km from the canal,
   by three teams; the eight teams on the barrier and behind the trench line, the infantry of
   the centre and the tanks never came into it. 65.14 says the teams hold until the defence's
   cue: the file did not do what it says. Corrected next (the teams hold their fire until the
   cue), and run again; this run stands as recorded.
3. **The order to pull back at three tanks burning ends the fight early in both builds.** Once
   it is given the battalion reverses out with few further losses (here none to missiles after
   168 s). In the record the order was given and fourteen tanks were hit all the same
   ([ADAN] p. 140). How deep the battalion is when the fire opens, and how much of the defence
   can then reach it, decides the loss far more than the number of launchers.
4. **A tank's gunner picked out a three-man missile team at 1.1 km before it fired** and hit its
   launcher with the first round. The team was sited by the generator on the highest ground
   near its place. Suspect (a launcher case and three men lying on a rise against the sky at
   over a kilometre, seen from a moving tank in dust); logged, not changed.

## 65.16 Second build, the teams holding their fire (2026-12-16; recorded unchanged)

Seed 1 of the scenario as committed in `8fff0a52` (the one change from 65.15: the missile
teams hold their fire until the defence's cue), on the same engine; the run ended by its rule
at 425 s (107 s of wall time). This is the recording in the viewer's gallery (`el-firdan`),
beside the first build's (`el-firdan-no-missiles`, the same seed on the same engine: 5 of 21
tanks knocked out, all by RPG-7 under 150 m).

| Time | Event |
|---|---|
| 53.5 s | as in 65.15: C Company 4 destroys the south flank's first launcher at 1,121 m before any missile is fired |
| 171.5 s | C Company 1 knocked out by an RPG-7 in the hull side at 279 m, passing the south flank |
| 177.5 s | the leading tanks are within 600 m of the centre of the trench line, 2.1 km from the canal: the cue. Ten teams launch within 8 s |
| 177-301 s | 31 missiles: 8 hits, every one through the armour; 21 misses; 2 into the ground (one with its wire run out at 3 km) |
| 195-246 s | A Company 5, 6, 7 and C Company 5, 7 knocked out by missiles |
| 202 s | the third tank is knocked out: the order to pull back; nearest approach 1,884 m at 206 s |
| 425 s | the 15 tanks still running are back at the east edge: the defender has held |

| Teams | Range | Missiles | Hits |
|---|---|---|---|
| on the flanks (3; the fourth lost before it fired) | 620-1,030 m, flights of 5-9 s | 12 | 7 (one on the neighbour of the tank aimed at) |
| behind the trench line (3 of 4 fired) | 1,130-1,950 m, 10-17 s | 7 | 1 |
| on the east-bank barrier (4) | 1,700-3,300 m, 15-29 s | 12 | 0 |

| # | Claim (band) | Seed 1 | |
|---|---|---|---|
| C1 | does not reach the bridge (0-0.05) | no tank nearer than 1.9 km | met |
| C2 | tanks knocked out or left (12-18) | 6 of 21 | **missed, low** |
| C3 | crewmen captured (2-8) | none | **missed** |
| C4 | crewmen out of action or broken (30-75) | 6 (10 wounded in all, 5 of them out of action; 1 broken; none killed) | **missed, low** |
| C5 | losses within 10 min of the fire opening (0.6-1.0) | 6 of 6 within 75 s | met |
| C6 | nearest approach (1,000-3,000 m) | 1,884 m | met |
| C7 | fire opening to the last tank leaving (300-1,800 s) | 171 s to 425 s: 254 s | **missed, short** |
| C8 | losses by weapon (no band) | 5 by missile at 620-1,160 m, 1 by RPG-7 at 279 m, tank guns none | reported |

**Findings.**

1. **With the teams holding, the fire opens where the record puts it** (2.1 km from the canal;
   65.8 gives 1.5-2.5 km) **and the missile is the main killer** (5 of 6), from the sides of
   the sack: crossing shots at 0.6-1.0 km with flights of 5-9 s.
2. **Beyond 1.2 km the missiles hit almost nothing: 1 of 19.** For 8 of the barrier's 12 the
   missile ended where its operator had last seen the tank, 50-270 m from where the tank then
   was: he lost sight of it during a flight of 17-24 s. *Corrected 2026-12-16:* this note first
   said that the ground does not hide these tanks from the top of the barrier and blamed the
   tanks' dust alone. That check had misread the recording's height grid (it is delta-coded).
   Read correctly, the plain rises from 11 m at the canal to swells of 20-24 m at 1.4-2.9 km,
   against a barrier top of 29 m, so the sight lines graze: over each flight the tank's
   turret top is in view from the launcher for a quarter to all of the time (median about
   60 %) and its hull middle for 0-65 %. The tanks drive in and out of sight behind the
   swells, and their own dust (`ground = "dusty"`) lies on the same lines. Both are in play;
   their shares are examined in 65.17. The swells are SRTM's at 30 m posting, error included.
3. **The count still misses its band (6 against 12-18) and the fight still ends early.** The
   order to pull back comes 25 s after the fire opens and the battalion is out of the flank
   teams' reach within a minute. Of what the record has, this run lacks three things: tank
   fire from the ramparts (65.13 finding 1: the 20 T-55s again fired nothing), missile hits
   from the barrier at 2 km and beyond (finding 2), and the artillery (not modelled). Nothing
   was changed to close the gap.
4. **Few crewmen are hit**: six tanks perforated and knocked out, 10 of their 24 crewmen hit
   (5 of them out of action) and none killed, against 32-36 killed in the record. Examined in
   65.17. (*Corrected 2026-12-16:* this line first said 15 hit; the run summary's count of
   the wounded already includes the incapacitated.)
5. The launcher lost to a tank gun at 53.5 s again (65.15 finding 4).

**Four seeds** (`rb validate --only el-firdan --runs 4`, the same commit and engine; every run
ended by its rule, the defender holding; 3.5 min of wall time):

| Band (held out) | Band | Mean of 4 | |
|---|---|---|---|
| Battalion 113 reaches the bridge (share of runs) | 0-0.05 | 0.00 | in |
| Israeli tanks knocked out or left (of 21) | 12-18 | 5.00 | **out, low** |
| Israeli crewmen captured | 2-8 | 0.00 | **out** |
| Israeli crewmen incapacitated or broken (of 84) | 30-75 | 5.25 | **out, low** |

Seed 1 is not an unlucky draw: the missiles move the kill out to 0.6-1.2 km and make it the
missile's, but they do not raise it. The encounter stays `wip`, its bands where they were
frozen, and the gaps are those of findings 2 to 4 above and 65.13 finding 1.

## 65.17 The gaps investigated (2026-12-16)

The owner's instruction after 65.16: "The gunnery rule looks simply incorrect to me. Investigate
the gaps, and never leave unreasonable behavior just to match the numbers." Each gap of 65.13,
65.15 and 65.16 was traced to its cause in the code and the data. What was found wrong on its
face is corrected by a general rule, whatever it does to a band; what a band then reads is
recorded, and no band moves.

### 65.17.1 The tanks' rule for opening fire (removed)

**The rule as it was.** A tank crew engaged enemy armour only when the drill book's chance of a
first-round hit (`first_round_ph`: a stationary target, the gun laid from a halt, the range
estimated) was at least the doctrine's `ap_min_p`: 0.55 for the Syrian doctrine (and so the
Egyptian and the 1991 Iraqi), 0.65 for the Israeli (and so the 1982 and the 1991 US), 0 in the
1944 packs. The Israeli figure was moved six times against the Valley of Tears bands (docs/24
§5-6; ledger T1, already marked suspect).

**Why it is wrong for any army.**

1. *The manuals in the project's own digest say otherwise.* FM 17-12 (1943) sets the limit of
   armour-piercing fire by range ("Do not use it at ranges over 500 yards for 37-mm and over
   2,000 yards for 75-mm") and tells the crew to "bracket the target" beyond 1,000 yards
   (docs/42 §8.2, A). At 2,000 yards the first-round chance of that gun by eye is 0.02-0.08
   (docs/42 §8.1): the crew is told to open where a first hit is unlikely and to shoot its way
   on. TRADOC Bulletin 8 (docs/42 §8.2, A): the 1944 medium tank "could fire 13 rounds, and
   would still have only a 50-50 chance" at 1,500 m.
2. *The model already corrects the later rounds* (`bracket_keep`: the range error halves with
   each round at the same target), so a gate on the first round alone refuses fire that the
   model itself would make effective.
3. *It is absolute.* Below the gate a crew never fires: not when fired on, not at a tank
   closing on it, not from a prepared position on an order to open fire. At El Firdan twenty
   T-55s watched a battalion at 1.9-2.5 km (book chance 0.1-0.3) for the whole fight.

**Removed** from the 1973 Syrian and Israeli and the 1991 Iraqi doctrines (the 1982 and 1991
US doctrines took it through `parent`): inside its range limit (`ap_range_m`, the manuals'
form) a crew free to fire opens and ranges by its fall of shot. Four seeds of each battle that
read the gate, before and after (the engine of `421f8706`):

| Battle, band | Band | Gate in | Gate removed |
|---|---|---|---|
| Valley of Tears: Israeli defence holds | 0.75-1.00 | 1.00 | 1.00 |
| Valley of Tears: Israeli tanks knocked out | 5-15 | 8.75 | **2.75** |
| Valley of Tears: Syrian tanks knocked out | 20-45 | 23.5 | 30.0 |
| Valley of Tears: Syrian tanks lost per Israeli | 2-6 | 2.69 | **10.9** |
| Valley of Tears: median Israeli perforation range | 300-915 m | **1,313** | **2,534** |
| Valley of Tears: nearest Israeli perforation | 0-46 m | **216** | **1,663** |
| Valley crisis slice (six bands) | | 4 out | the same 4 out, values within 25 % |
| 73 Easting (five bands) | | 5 out | the same 5 out, values within 10 % |
| El Firdan, seed 1: Israeli tanks lost of 21 | 12-18 | **6** | **6** |
| El Firdan, seed 1: Egyptian tanks lost of 20 | (none) | 0 | 20 |

(Bold: outside its band.) The gate was holding two Valley bands in place and nothing else:
with it the Valley's two range bands were already out at four seeds, and 73 Easting and the
crisis slice do not move.

### 65.17.2 What the gate was hiding (open)

With the gate gone the Israeli tanks at El Firdan halt on their start line at 14 s and shoot
the twenty hull-down T-55s off the ramparts from 3 km in six minutes (545 rounds, 37 hits, all
through the armour, median range 2,978 m), while the T-55s fire nothing; on the Golan the
Centurions on the ramps break the attack at a median of 2.5 km. The record has neither. What
makes it so, in the order of its weight:

1. **Long-range fire is far too good.** The Sho't Kal's range error is 0.15 of the range at
   every range (0.10 for a 12-month crew), so the model's first-round chance on a 2.3 m
   target is 0.29-0.35 at 2,000 m, 0.17-0.22 at 2,500 m and 0.11-0.14 at 3,000 m. The
   digest's figures for the same gun: with the ranging machine gun 0.45 at 1,500 m and "none
   beyond 1.8 km"; by eye, 0.06 at 2,000 m and 0.01 at 2,500 m (docs/42 §8.1; the digest's
   own conclusion is that the packs' range errors are those of the best tenth of men). The
   model is 5 to 20 times too good beyond 2 km on the first round, and then:
2. **Every round is taken as observed.** The range error halves after each round at the same
   target at any range, with any round. A sub-calibre shot at 3 km against a turret on a sky
   line is rarely sensed; nothing in the model asks whether it was.
3. **No crew counts its ammunition.** Twenty-six rounds a tank in six minutes at 3 km. The
   Israeli doctrine's own source says of 9 October that "the crews held for the moving targets
   and fought at 50-900 m": the gate had stood in for that holding. The rule that belongs
   there is the one the drill regulations give ("fire is opened as soon as it is possible to
   ... inflict material loss, but this rule must be modified to suit the ammunition supply",
   docs/42 line 4368): not built.
4. **A defending tank under fire it cannot answer sits still.** The Syrian doctrine has
   `shelled_back_m = 0` with the source "not read in the slice (the Syrian tanks attack)", and
   the Egyptian tanks defend with it: hit from 3 km, beyond their own 2,500 m limit, they
   neither reply nor reverse off the crest. Backing into dead ground is true of any crew; it
   is switched on for the Israeli doctrine alone.
5. **A tank that shifts its firing point may take one it cannot fire from.** `shift_plan`
   (rb-doctrine `tank`) asks that the new point sees the enemy and has dead ground behind,
   not that the gun can be laid from it: "West rampart 4" shifted 50 m onto the rampart's
   back slope and was refused 33 times ("beyond the gun's elevation or depression").
6. **The attackers saw twenty silent, hull-down tanks at 3 km in their first 14 s.** Whether
   that is reasonable belongs with the spotting questions of 65.17.7, which are set aside.

None of these is corrected yet. Until they are, the Valley's bands read as in the table and
El Firdan's tank duel is not to be believed in either direction.


## 65.18 The defects corrected (2026-12-16)

Four parallel pieces of work on the defects of 65.13-65.17 and the investigations behind them,
each a general rule with its source; El Firdan is re-run after them.

### 65.18.1 Tank gunnery: range error, observed rounds, ammunition, back-off, firing points (U1-U5)

Five corrections of the tank crew's gunnery (ledger §8u U1-U11), each a general rule with its
source, applied to every pack that has what it reads. Code: rb-core `Gunnery::range_err_at` and
`Ranging`, rb-data `ranging`, rb-sim `kernel::platform` (`strike_seen`, `ph_at`,
`FoeAssessment::rounds_even`), rb-doctrine `tank` (the ammunition rule, `can_lay`). Commits
928448b8, 653b4de8, 61aa0779.

**U1. Range error by the means the crew has.** *As it was:* one fraction of the range at every
range per type (`range_err_sd`: the Sho't Kal 0.15, fitted; the Soviet tanks 0.11, the 1944
figure), scaled by training with no floor. *Why wrong:* every primary source puts the eye at
0.21-0.30 of the range, not below 0.20 with training (docs/42 §8.2: Brown 1955, Giordano 1976,
Ogorkiewicz 1991), and an instrument's error is in metres with its own law and range limit, not a
fraction. *Correction:* `Gunnery::range_err_at(months, range)`: the eye, `range_err_sd` scaled by
training but not below `eye_floor`; or, where it reaches and is better, the crew's instrument
(`ranging = { means, sd_1km_m, exp, frac_floor, max_m }`, an error in metres
sqrt((floor R)^2 + (sd_1km R_km^exp)^2): a stadiametric sight R^2 with an aspect floor, a ranging
machine gun ~R to its limit, an optical rangefinder R^2, a laser R^0). Instruments are not scaled
by training (docs/42 §8.1). It sets the lay's error, the crew's judged chance (`first_round_ph`)
and the bias of their judgement. *Data (1973):* the Sho't Kal, T-55, T-62 and BMP-1 by eye 0.25
at 8 months, floor 0.20; the T-55, T-62 and BMP-1 with their stadiametric scales (floor 0.07,
HEL TM 11-76; 104 m x R_km^2, 0.17 at 1.5 km, Ogorkiewicz), the eye beyond about 2.2 km. The
Sho't Kal keeps the eye: the pack's own source has no rangefinder on it in 1973 (a ranging machine
gun, if one was fitted, reaches 1.8 km and changes nothing beyond it). Check: the T-62 with APFSDS
judges 0.51 at 1,500 m on a 2.3 m tank against TRADOC Bulletin 10's 50-50 (A).

| First-round chance, 2.3 m tank / 0.9 m turret | 1,000 m | 2,000 m | 2,500 m | 3,000 m |
|---|---|---|---|---|
| Sho't Kal APDS, before (0.15) | 0.86 / 0.44 | 0.30 / 0.11 | 0.18 / 0.06 | 0.11 / 0.04 |
| Sho't Kal APDS, now (0.20-0.25) | 0.77-0.82 / 0.36-0.40 | 0.21-0.25 / 0.07-0.09 | 0.12-0.14 / 0.04-0.05 | 0.07-0.09 / 0.02-0.03 |
| T-55 APHE, before (0.11) | 0.70 / 0.31 | 0.17 / 0.06 | 0.09 / 0.03 | 0.06 / 0.02 |
| T-55 APHE, now (stadia, eye beyond) | 0.66 / 0.28 | 0.09 / 0.03 | 0.04 / 0.02 | 0.03 / 0.01 |
| digest, eye, high-velocity gun (docs/42 §8.1) | 0.45 | 0.06 | 0.01 | — |

*Still open:* the model's chance by eye stays 2-10 times the digest's eye row beyond 2 km and
cannot be brought to it by any range error alone (the fraction that would fit grows from 0.56 at
1 km to 2.6 at 2.5 km); with the range known (the digest's laser row) the model is within 0.05 of
it to 2 km and 0.04 over it at 2.5 km. What else falls off so fast at long range in the source
(sensing, wind, jump, the heavy tail of the eye: one estimate in six over 40 % off, Freedman) is
not established. The 1944 and 1916 tanks keep 0.11 with no floor ("fitted on drill-tank-gunnery";
ledger G1, MK1): wrong by the same sources, left for a pass with the 1944 drills and battles.

**U2. The bracket closes only on a round the crew saw strike.** *As it was:* `range_err *=
bracket_keep` after every round, at any range. *Why wrong:* a correction needs a sensing; the
gunnery manuals' sensings are over, short, target and lost, and a lost round corrects nothing
(FM 17-12, 1943, bracketing by the observed fall of shot; FM 6-40; practice C). *Correction:*
`strike_seen`: from the sight (0.5 m over the muzzle) to a point 1 m over where the round ended
(its dust or flash; D), not behind the ground or a wall, smoke and dust transmittance above 0.1,
within the day's visibility; a strike on the vehicle laid on is seen. Rounds over a turret on a
crest land in the dead ground beyond it and are lost. `MountState::sensed` counts the seen ones.

**U3. An ammunition rule.** *As it was:* none; the first-round gate had stood in for it. *Source:*
"fire is opened as soon as it is possible to inflict material loss, but this rule must be
modified to suit the ammunition supply" (Infantry Drill Regulations, 1911, ¶323; docs/42).
*Correction (no number set):* the crew judges the rounds it would take for an even chance of a
hit from here, each seen round closing the bracket (`FoeAssessment::rounds_even`, from its
rounds already seen at that target), and engages enemy armour only while that is within its
budget: (a) the range closing (the target comes on toward it, or its orders take it toward the
target): an even chance with the first round (1): the chance is better for waiting; (b) else its
armour-piercing rounds left over the enemy armour it knows of (seen within 2 min): rounds enough
for the same chance at each; (c) at a tank seen or heard firing within 30 s with its gun on it:
all it has left. A target the rule holds fire on is still a threat to back away from. Every pack.

**U4. A Soviet-pattern tank backs off fire it cannot answer.** *As it was:* `shelled_back_m` 0
in the Syrian table ("not read in the slice"), inherited by the Egyptian. *Correction:* 150 m to
the first dead ground behind (`shelled_dead_ground` 1), and back up when enemy armour is
believed within the crew's own direct-fire range (`shelled_armour_m` 2,500 = `ap_range_m`): fire
it can answer is answered from the position. Sources: docs/27 §1.2 (any crew); FM 100-2-1 (1984)
ch. 6, read secondhand: main and alternate positions with covered ways (C). The 1944 US table
(0, "the 1944 fit") and the 1991 Iraqi (0, sourced: they stayed in their revetments) are not
changed.

**U5. A firing point the gun can be laid from.** `shift_plan` now takes a point only if the gun
can be laid from it on the three nearest enemy vehicles (`can_lay`: the mount's `elev` from the
hull pitched on the ground there, as the kernel's `within_elev`; the aim 1 m up, D). The
refusals "beyond the gun's elevation or depression" at El Firdan: 178 a run before, 0 after.

**Readings, four seeds each** (before: bfe93ddf, the gate removed; after: the same commit with
these corrections; El Firdan from clean copies of the packs at each):

| Battle, measure | Band | Before | After |
|---|---|---|---|
| El Firdan: Battalion 113 reaches the bridge | 0-0.05 | 0.00 | 0.00 |
| El Firdan: Israeli tanks knocked out or left (of 21) | 12-18 | **5.75** | **7.25** |
| El Firdan: Israeli crewmen hit or broken (of 84) | 30-75 | **9.25** | **6.75** |
| El Firdan: Israeli crewmen captured | 2-8 | **0** | **0** |
| El Firdan (batch, medians): Egyptian tanks knocked out (of 20) | (none) | 19 | 6 |
| El Firdan: Israeli gun rounds; hits on vehicles; median hit range | (none) | 545; 55; 2,979 m | 188; 7; 2,220 m |
| El Firdan: Israeli first shot; opening range | (none) | 14 s; 2,979 m | 99.5 s; 293 m (p90 1,133 m) |
| El Firdan: Egyptian gun rounds; hits; median hit range | (none) | 30; 9; 675 m | 94; 14; 1,110 m |
| El Firdan: refusals "beyond the gun's elevation or depression" a run | (none) | 178 | 0 |
| Valley of Tears: Israeli defence holds | 0.75-1 | 1.00 | 1.00 |
| Valley of Tears: Israeli tanks knocked out | 5-15 | **2.75** | 5.25 |
| Valley of Tears: Syrian tanks knocked out | 20-45 | 30.0 | 30.0 |
| Valley of Tears: Syrian lost per Israeli lost | 2-6 | **10.9** | 5.71 |
| Valley of Tears: median Israeli perforation range | 300-915 m | **2,534** | **1,906** |
| Valley of Tears: nearest Israeli perforation | 0-46 m | **1,663** | **303** |
| Valley crisis: defence holds; Israeli lost; Syrian lost; exchange | 0.75-1; 5-15; 20-45; 2-6 | **0.00**; 14.5; **9.75**; **0.67** | **0.00**; 13.75; **11.0**; **0.80** |
| Valley crisis: median; 10th percentile perforation range | 100-915; 0-300 m | 440; **311** | 544; **323** |
| 73 Easting: US lost; Iraqi lost; through; first-round range; Iraqi gun rounds | 0-1; 40-61; 0.75-1; 1,000-2,000 m; 2-15 | **15.5**; **36.25**; **0**; **237**; **88** | **16.5**; **37.0**; **0**; **237**; **89** |
| Singling 1944: US mediums lost (of 7); German AFVs lost | 0-2; 0.5-2 | **5.00**; 1.25 | **4.00**; 1.50 |
| Singling: US crewmen hit per tank lost; share to infantry AT | 1.5-3.5; 0-0.25 | 1.50; 0.24 | 1.81; 0.14 |
| Kommerscheidt 1944: US tanks lost (of 3); German tanks lost | 0-1; 1-5 | **2.25**; 1.75 | **1.50**; 2.50 |
| Kommerscheidt: median range of US perforations | 183-274 m | **164** | **277** |

(Bold: outside its band. Before: El Firdan, the crisis slice and 73 Easting at bfe93ddf; the
Valley, Singling and Kommerscheidt at 9fef1b99, which differs from it only in the batch report.
After: the corrections as committed (61aa0779) put on bfe93ddf, so that the other agents' work
of the same day is not in the difference. El Firdan "after" is from 4 seeds of `batch` and
`validate`.) The intermediate step without the closing-range clause of U3 (the ammunition share
alone) left El Firdan almost as before (503 Israeli rounds, 18 Egyptian tanks lost at a median
2.8 km): at first sight an Israeli crew knows of only a few of the twenty tanks, its share is
large, and once it has seen its rounds strike, its judged chance closes; the share alone does not
make a crew advancing on the enemy wait.

**What it does at El Firdan.** The Israeli tanks no longer halt on the start line to duel at 3 km:
they advance, and the battle's first shot comes at a median of 99.5 s and 293 m (14 s and 2,979 m
before); they fire 188
rounds, not 545, and destroy 6 T-55s, not 19; the T-55s fire 94 rounds (30 before) and hit at a
median 1.1 km. The battalion is still stopped and loses 7.25 tanks (band 12-18): the gap is now on
the side of too few Israeli losses, where the missiles' and the infantry's share stands (65.18.4,
65.18.2). **On the Golan** the Centurions open later, losses and the exchange come into their bands,
the nearest kill comes in from 1.7 km to 300 m; the median perforation range stays out (1.9 km
against 300-915 m).

**Still open** (not built here, candidates for the generalisation pass):
1. The long-range chance by eye (U1 above): 2-10 times the digest's beyond 2 km.
2. `bracket_keep` 0.5 a seen round, every pack (grade T, "bracketing FM 17-12"): TRADOC Bulletin 8
   (1975, A) has the Second World War medium tank "13 rounds, and would still have only a 50-50
   chance" at 1,500 m, Korea 3, the mid-1970s 1; the model's 1944 tank has an even chance in
   about two rounds there. The halving after a sensing is the likeliest reason the median kill
   range on the Golan stays at 1.9 km: once two rounds are seen, a crew's chance at 2 km is that
   of a rangefinder. Measure against drill-tank-gunnery before changing it.
3. The 1944 and 1916 eye (0.11, no floor) and the stadiametric scale's bias on a target smaller
   than the 2.7 m it is set for (a hull-down tank read as two or three times its range).
4. The Soviet-pattern crews' back-off: whether the T-55s now leave the rampart under fire from
   beyond 2,500 m was not traced run by run (the Israelis no longer fire from there); the 1944
   US 0 is the base's "1944 fit".

The bands do not move; those still out are open gaps (§8u).

### 65.18.2 Wounds inside a perforated or exploding vehicle

Agent W, ledger W-F1 to W-F7 (docs/28 §8u). Commits `bfe93ddf` (counts only), `35df969c`
(rb-effects), `391c5d7e` (rb-sim kernel).

**The rule as it was.** Every wound a man took inside a vehicle went through one severity
table, the hand-grenade fragment's (rb-effects `body` AIS_FRAG, fitted to Beebe and DeBakey's
5 killed per 100 men hit by grenade fragments), whatever wounded him; energy above 150 J added
at most one AIS step, with a chance capped at 0.4. So:

- a man on the line of an armour-piercing shot (20 kJ and more) or of a shaped-charge jet
  (rb-effects `armour`: "the shot (or the jet) along its line: everything within reach of the
  line is struck") died at once 1.1 % of the time;
- a man inside when the ammunition exploded took three 3 kJ "burns" off the same table and died
  at once 7 % of the time, though the code's own comment says the men "die or are terribly
  burned";
- a burn bled like a fragment wound of the same region and AIS;
- an explosion or fire set off by the first round through the armour was credited to each victim
  himself: rb-sim `platform_strike` recorded the hit after it had disabled the parts, so
  `fire_cause` found no perforating hit and fell back to the victim.

The earlier read-only count (scripts in the agents' cache) found about one man wounded per
perforation and none killed in the 6-9 perforated Israeli tanks of a run, against 32-36 killed in
12-18 tanks in the record (65.8; Adini 19-20 dead or missing and 13 wounded in 18-20 tanks).

**Why it is wrong.** Severity is a property of the wounding agent. A full-calibre shot or a jet
through a man's trunk or head crushes or transects what it meets; through a limb it takes the
limb off. An ammunition explosion in a closed compartment is not survived except by chance. A
burn is graded by the body surface burnt, does not bleed, and kills by burn shock over hours. None
of these is a grenade fragment.

**Sources.** Fitting check (general, not one battle): Dupuy, *Attrition* pp. 80-81 (US First Army,
898 tanks): about 1.0 crew casualty per tank lost, 1.28 a burnt tank and 0.78 an unburnt one;
rockets 13 % of the losses and 21 % of the crew casualties (docs/13 §3, §4.2; C); British
~1.4 per tank, ~38 % of them killed (docs/13 §4.2, unverified). Burns: Shafir, Nili and Kedem,
*Isr J Med Sci* 20 (1984) 311-313, as indexed (C): about a fifth of the Israeli tank crews' burns
in 1973 minor (half in 1982); 1982: a third of the wounded tank crewmen burnt, 47 % of the burnt
crewmen burnt to death, "all" of them with other injuries that kept them from getting out (DTIC
ADP004403, search excerpt; C). The burn AIS by body surface: AIS dictionary from memory
(unverified). Held out: Adini and Yaguri (65.8).

**The correction** (general; every pack):

- `Mechanism::Shot`: a man the shot or jet passes through (its line within his radius,
  0.28 m) draws from AIS_SHOT: head and neck 0.90-0.95 AIS 6, thorax 0.75, abdomen 0.50, pelvis
  0.30, the rest AIS 4-5; an arm AIS 3-4, a leg AIS 3-5 (taken off). A man within the shot's reach
  outside his radius is grazed: a heavy fragment, as before. Below 2 kJ (a jet's residual) one
  step less with the usual chance. Grade D.
- `Mechanism::Blast`: the ammunition exploding round him, once per man (was three burns):
  AIS 6 0.85, 5 0.10, 4 0.05. Grade D.
- `Mechanism::Burn`: AIS_BURN 0.08/0.13/0.27/0.24/0.23/0.05 (AIS 1-2 = 0.21, the 1973 share
  minor); no bleeding; not in the AIS 5 death hazard; puts a man down at once only 0, 0, 5, 15, 30 %
  of the time (AIS 1-5), so the dead of a fire are the men held inside by other wounds, who burn
  again at the kernel's rate and die at the cook-off: the 1982 finding.
- The hit is recorded before the parts it disables, so a fire or explosion is the firer's.
- Counts for the check: `VehicleSummary::ko_burnt`, `ko_crew_hurt`, `ko_crew_killed`, and a
  batch-report line "crew hurt, vehicles lost" (killed or wounded per vehicle knocked out, burnt
  and not burnt, killed per vehicle).

**Before and after** (4 seeds each; before = the commit without these changes):

| scenario, side | crew hurt / vehicle lost | burnt / not burnt | crew killed / vehicle lost | killed share of hurt |
|---|---|---|---|---|
| el-firdan, Israel (batch) | 2.26 -> 2.27 | 1.90 / 2.54 -> 1.80 / 2.67 | 0.35 -> 0.77 | 0.15 -> 0.34 |
| el-firdan, Egypt (batch) | 1.57 -> 1.57 | 2.29 / 0.95 -> same | 0.34 -> 0.74 | 0.22 -> 0.47 |
| valley-of-tears, Israel (batch) | 0.64 -> 0.79 | 11 and 14 tanks | 0.09 -> 0.36 | 0.14 -> 0.45 |
| valley-of-tears, Syria (batch) | 1.72 -> 1.75 | 2.44 / 1.11 -> 2.51 / 0.88 | 0.17 -> 1.04 | 0.10 -> 0.59 |
| singling, US (batch) | 2.10 -> 2.22 | 4.00 / 1.76 -> 4.33 / 1.80 | 0.70 -> 0.78 | 0.33 -> 0.35 |
| kommerscheidt, US (batch) | 2.11 -> 2.00 | 3.00 / 1.86 -> 2.50 / 1.83 | 0.33 -> 0.88 | 0.16 -> 0.44 |

The two 1944 US samples pooled: killed share of the crewmen hurt 0.28 -> 0.38 (British check
~0.38); a burnt tank 3.6 hurt, an unburnt one 1.8 (Dupuy 1.28 and 0.78: the ratio 2.0 against
1.6). The model's "hurt per vehicle" counts every wound of the vehicle's crew in the run (men shot
after bailing out, head-out commanders), so it stands above Dupuy's ~1.0; the singling band
(B, 1.5-3.5, 2.4 historically) counts the same way.

Cropped validates (4 seeds, before -> after): singling all bands as before (US crewmen hit per US
tank lost 1.44 -> 1.39, band 1.5-3.5, out before and after; US mediums lost 4.5 -> 4.5);
kommerscheidt all bands as before; valley-of-tears the same bands met and missed (Israeli
tanks knocked out 2.75 -> 3.50, band 5-15; exchange 10.9 -> 8.9, band 2-6), Syrians incapacitated
27.8 -> 42.8 and killed of all men hit 0.10 -> 0.58; el-firdan (held out) the same bands met and
missed: Israeli tanks lost 5.75 -> 5.50 (band 12-18), Israeli crewmen hit or broken 9.25 -> 10.50
(band 30-75), captured 0 -> 0 (2-8), killed of all men hit 0.20 -> 0.42. The El Firdan crew band
stays out because too few tanks are lost (65.18.1, 65.18.4), not because of the wounds in them:
per tank lost the Israeli killed went 0.35 -> 0.77.

**Still open.**

- The fire hazard inside does not depend on what burns (0.03/s for any fire, grade T from
  singling-lite; then the 90 s cook-off). A propellant fire fills the compartment in seconds, a
  fuel or engine fire behind the bulkhead gives longer; no rate in hand to set either, and the
  vehicle does not yet keep what caught fire (a field on rb-core `Platform`, another agent's
  file at present). Left as it was.
- Dupuy's burnt / unburnt split wants more burnt tanks than these crops give (3-5 in 1944);
  a pooled run over the 1944 tank scenarios would read it.
- The Syrian killed share in valley-of-tears (0.59) is above the British 0.38; how much of it is
  the shot and jet table, how much the explosion of tanks left burning with men inside, is not yet
  split.
- El Firdan's Israeli killed per tank lost is still below the record (0.77 against roughly 1-2),
  with fewer tanks lost than the record (65.18.1, 65.18.4).

### 65.18.3 Giving up and being taken

**The rule as it was.** Being taken existed only as a man's own act (`Act::Surrender`, rb-sim
`kernel.rs`), chosen in rb-doctrine `Individual::give_up`. That needed a Defend order, his nerve
gone (shaken, falling back, broken) or nothing left to fight with, an able enemy he sees within
10 m (or an enemy tank within 30 m), and no way out. Three things kept the crews of knocked-out
tanks from ever being taken:

1. A crewman who has bailed out is caught by the bail-out drill (rb-doctrine `tank`
   `bailed_out`, always an answer) before `give_up` is asked; and he is on an attack order, not
   Defend. In the earlier investigation's run without missiles, 16 men bailed out 20-94 m from
   able Egyptians; three lay routed with able enemies 1-10 m from them for 126-202 s and never
   gave up; others were shot at for minutes (one gunner took 30 wounds).
2. No rule let a captor take a man who cannot act: a man lying hit, or unconscious in his tank in
   the trench line, was nobody's prisoner however long the enemy stood over him.
3. The band itself read the wrong side: `prisoners_taken` counts the defender's men who gave up,
   and at El Firdan the men taken are the attacker's. Every El Firdan reading of "Israeli
   crewmen captured" before this (65.13-65.16) was the count of Egyptians who gave up.

**Why it is wrong.** Whether a man can be taken does not depend on his order. The sources on
surrender (docs/42 §20) speak of men caught by the enemy, not of defenders: "the overrun
remnants will then have to surrender or withdraw under the most hazardous circumstances" (SR99
p. 58, B); passive surrender, men "waiting to be overrun" (SJ48 p. 283, A/B); "unless they could
withdraw, then twice as many defenders surrendered, or surrendered wounded, as were killed"
(ROW89 p. 589, B), the wounded counted among the taken. A crew on foot by its wreck, with
enemy infantry rising round it, is such a remnant; so is the wounded man left on ground the
enemy holds, in any army and era.

**The correction** (general, on everywhere; commits `1c90457b`, `f7dceb7d`, `12640a34`):

- (a) `give_up` no longer asks for a Defend order. Any man on foot whose nerve has gone or who
  has nothing to fight with, with an enemy he sees within `CLOSE_ASSAULT_ENEMY_M` (10 m, as
  before) and no way out, gives himself up. What the order still decides is the way out: a man
  holding a work gets away only along it (`withdraw_route`, as before); an attacker who has
  broken into a work and loses his nerve goes back the way he came, over the parapet (so in a
  work only the defender is trapped); in the open no one gets away from an enemy at grenade
  range who sees him (SR99's "most hazardous circumstances"). The tank on him (`tank_on_me`)
  stays with the defender, as built for Singling. A bailed-out crewman is asked `give_up`
  before the bail-out drill (rb-doctrine `Soldier::step`). No new number (C-F2).
- (b) The captor's half (rb-sim `kernel/capture.rs`, new): every 5 s, a man alive and not yet
  out of the fight who cannot act or cannot walk, on foot or in a knocked-out vehicle neither
  burning nor a wreck with no able man aboard, is taken (`out_of_action`, `Event::Surrendered`)
  when an able enemy on foot is within `CAPTURE_REACH_M` 10 m of him and no able man of his own
  side is within `CAPTURE_HELD_M` 30 m: he is taken when the enemy reaches him and his comrades
  have gone. 30 m is docs/42 §20.4's `enemy_in_position_m` (grenade range of the place, 15-50,
  D). A first form, with "no friend nearer than the enemy", took wounded raiders 5 m from a
  German while their party fought 8 m off (raid-1916: 9 British taken a raid); that is not what
  happens while a man's comrades are round him, and it was changed before measuring (C-F3).
- A man taken is already "down" to the enemy's senses (rb-senses: `is_casualty` includes
  `out_of_action`) and `Belief::hostiles` leaves down contacts out, so no one aims at him once
  seen so. Area fire (shells, beaten zones) still falls where he lies.
- Measurement: the El Firdan band now reads `side_count` attacker `surrendered` (C-F1, band
  unchanged). `attacker_loss_share` added the surrendered to `incapacitated`, which already
  counts them, and `kwc` added them to the wounded; each man taken now counts once (new
  `SideSummary::taken_unhurt`, C-F4).

**Readings.** Each pair is one commit, `12640a34` (everything up to G-U3 and W-F), against the
same commit with (a) and (b) taken out (a scratch commit, not on a branch); `validate --only S
--runs 4` (Little Round Top 2), the same seeds.

| Scenario (band) | role | without | with |
|---|---|---|---|
| el-firdan: Israeli crewmen captured (2-8) | held out | 0.00 | 0.00 |
| singling: Germans who gave themselves up (5-40) | fitted | 10.00 | 19.50 |
| singling: US crewmen hit per US tank lost (1.5-3.5) | fitted | 1.71 | 1.43 (out) |
| brecourt: Germans who gave themselves up (3-12) | held out | 1.25 (out) | 3.25 |
| raid-1916: prisoners taken per raid (1-15) | fitted | 6.25 | 11.00 |
| raid-1916: raiders incapacitated or taken (0-0.25) | fitted | 0.36 (out) | 0.38 (out) |
| raid-1916: party back out (0.5-1) | fitted | 1.00 | 0.75 |
| benouville-canal-bridge: Germans taken (1-15) | held out (wip) | 4.00 | 6.75 |
| merville-battery-breach: Germans surrendering (15-45) | held out (wip) | 8.00 (out) | 9.50 (out) |
| merville-battery-breach: garrison k+w+captured share (0.5-1) | held out (wip) | 0.28 (out) | 0.28 (out) |
| goose-green-darwin-hill: defenders who surrendered (30-74) | held out (wip) | 9.25 (out) | 7.25 (out) |
| goose-green-darwin-hill: A Coy + Tac HQ killed and wounded (12-24) | held out (wip) | 50.50 (out) | 36.00 (out) |
| beersheba-charge: prisoners taken (500-900) | held out (wip) | 275.25 (out) | 280.00 (out) |
| little-round-top-1863: Alabamians taken prisoner, share (0.05-0.3), 2 runs | fitted (wip) | 0.04 (out) | 0.06 |
| little-round-top-1863: Alabamians k+w+captured, share (0.2-0.5), 2 runs | fitted (wip) | 0.55 (out) | 0.57 (out) |
| little-round-top-1863: 20th Maine rounds a man (30-65), 2 runs | fitted (wip) | 30.61 | 25.93 (out) |

The raid's batch report: British raiders taken, median 0 -> 4 a raid (p10-p90 3-6), with the
British incapacitated unchanged (median 22 of 52 both): the men taken are the wounded left in
the German trench when the party withdrew, not men giving up. The raid's excess is in how many
raiders are hit (0.36-0.38 against 0-0.25) and in leaving them; the capture makes it visible.
Little Round Top's 20th Maine fires fewer rounds once Alabamians give up in front of it (2 runs;
not traced). Singling's crew band moves by one crewman in 14 tanks lost over four runs (vehicle losses the
same, 3.50); Bénouville's PIAT bands go to NaN because the one German vehicle knocked out in
four runs without the change is not knocked out with it: both are within what divergent runs
do, not a mechanism of this change. Agincourt's formed bodies do not use these paths (identical over 2 runs in the first
comparison, `bfe93ddf` against `1c90457b`); Beersheba moves within noise.

**El Firdan, the test, is not yet a test of this.** At `12640a34` the Israeli tanks lose 6.75
of 21, and their crews bail out 200-290 m from the nearest able Egyptian (seed 1, the
investigator's script): no rule that takes men at the enemy's side can take them, and none
should. On the older engine with the first-round gate in (`96fe7e3a`, 5.0 tanks lost) the
same: 0.00 captured with and without, 5.25 crewmen hit or broken of 84. Where tanks are lost
nearer the infantry, the rule reaches the crews: the no-missile variant on that engine (`batch
--runs 4`, the investigator's case) has Israelis taken in one run of four (p90 3, median 0),
none in any run without the change. In the record the tanks drove in among the foxholes ("rose out of foxholes around
them") and the crews were taken where they fell. Two things stand between the model and the
band: the tanks have to get there (65.18.1, 65.18.4), and nothing yet sends the defender's
infantry out of its holes to take the crews of the tanks knocked out in front of it once the
fire has died down (below).

**Still open.**
- *Taking prisoners as a task.* The captor's half here is passive: the enemy must already be at
  the man's side. Men who walk out to round up the crews of knocked-out vehicles, or to collect
  the wounded on ground they hold, are not built. It is a general behaviour (the Egyptian
  infantry at El Firdan; the 20th Maine's charge; Darwin Hill after the white flags) and wants
  its own source for when a holding force leaves its holes to do it.
- *Giving up at a distance.* A man pinned in the open 20-100 m from the enemy who can neither
  go forward nor back (the crews at El Firdan) gives up in the record by raising his hands or
  walking in; the model's 10 m is the distance of the trench fight. No source in docs/42 gives
  the distance at which men in the open surrender; until one does, 10 m stands.
- Darwin Hill's and Merville's surrender counts are far below their bands in both columns:
  those are posts giving up as a body (I32, docs/31 §10.4), not this.

### 65.18.4 Missile launch and guidance by the operator's own sight; two dust faults

From the read-only investigation of why the rampart's 9M14 teams hit almost nothing beyond
1.2 km (ten of twelve rampart missiles launched at a tank the operator himself could not see;
two blind from the start behind the launcher's own parapet, by 5 cm). Ledger M-F1-M-F9 (docs/28
§8u); the mechanism's own write-up docs/66 §1.1.

**The rules as they were, and why each is wrong for any army.**

1. *Launch on another man's report.* `fire_mount` launched at the believed contact of the man
   ordering fire; the operator, 10 m behind the rails (TRADOC Bulletin 2: "up to 15 meters"),
   was never asked whether he saw it. An MCLOS missile is flown by eye: "the operator must
   observe both missile and target and guide the one towards the other" (FM 100-2-3, docs/42
   §2.2, A). The team's leader also chose the nearest tank he knew of, whether or not his
   operator could see it.
2. *Two sight tests.* In flight the operator "saw" by one ray to the centre of what shows of the
   tank, light and smoke together at least 0.1; the vehicle senses (every crewman's and
   infantryman's sight of a vehicle) use the top and the hull middle, terrain over 0.05 to
   acquire and 0.1 to keep, and the sight's own threshold in smoke. One man's eye, two answers.
3. *The operator fed what he cannot see.* Unseen, the line froze at the last place seen, but the
   offset subtracted the hidden tank's true place while his hand "held the last rate": the miss
   was the tank's crossing speed times the time unseen, whatever the tank did (#14 slid 50 m to
   one side).
4. *The flight ended at the stale range.* Unseen, the terminal ray was cast 30 m short of the
   range last seen: #18 ended 95 m short of a tank 11 m off its line. A missile flies on until
   it strikes something or its wire runs out.
5. *A gun pit for a suitcase.* Every dug-in served weapon got the towed gun's pit (FM 5-15: 6 m
   across, 0.25 m parapet). For a 0.6 m launcher whose operator sits 10 m behind it, the far
   parapet stood in his line of sight; kneeling on the rampart's back slope he cleared the crest
   by 0.2 m and the parapet not at all.
6. *Dust ahead of a reversing tank.* The puff was dropped at the hull rear by heading.
7. *Smoke beyond a line's end counted as if beside it.* `depth_along` clamped the cloud's place
   to the segment: a cloud centred past the end counted as half a cloud beside the line at that
   distance. A tank driving at the viewer was dimmed to T 0.28 by its own dust behind it. This
   is in rb-core and touches every smoke and dust cloud of every pack.

**Corrections** (all general; none fitted).

1-2. One test, `guided::operator_sees`, from the operator's own eye, at launch (refused "the
   operator cannot see the target"), for the team's target (`GunView::operator_sees`: the tanks
   of the leader's belief his operator sees) and every tick of the flight: for a vehicle the
   vehicle senses' keep-in-view test (`platform_senses::sees_vehicle`, the same code path);
   for a point, terrain and smoke at least 0.1.
3. Unseen, he flies at his reckoning: the last line carried across at the crossing speed he last
   judged. If he still sees the missile's flare (a point test eye to missile) he steers it onto
   that line by the same law; if not, his hand holds its rate and the offset from that line
   holds. His tracking error wanders either way.
4. Unseen, the flight ends `TERMINAL_M` short of the target's true range: the missile goes on
   past the reckoned point and meets the tank or misses it there.
5. A launcher whose round is guided gets a scrape of its own size, 0.5 m about it (1.6 m for the
   9P111), its spoil a ring 0.9 m wide by volume (0.05 m). The towed guns' pits are unchanged.
6. The puff goes at the trailing end: the front when reversing.
7. The cloud is integrated along the segment from its distance to the line and the share of its
   chord between the end points (`erf` of each end's signed distance); for a centre projecting
   onto the segment the value is bit for bit the old one.

**Tests** (`crates/sim/tests/guided.rs`, `crates/effects/src/smoke_tests.rs`): no launch from a
team under dense smoke while a team in clear air launches; a tank driving straight away while
its operator is blinded is reached at its true range (seeds 1-4); a cloud 2 sigma past a line's
end gives 0.023 of a full chord (was 0.068). The old drift test (blinded from 8 s, at most 3 of
12 hit) now holds its smoke as laid: left to spread and thin, the screen let the operator see the
tank again in the last seconds under the one test (smoke over 0.05, where the flight's own test
wanted 0.1), and he brought 6 of 12 back.

**Before and after** (engine `3a862b28` with and without these changes, the same pack):

| Reading | Band | Before | After |
|---|---|---|---|
| drill-atgm-range, `--runs 24`: hits per missile at 500 / 1,000 / 1,500 / 2,000 / 2,950 m | see docs/66 §4.1 | 0.26 / 0.81 / 0.84 / 0.90 / 0.85 | identical |
| drill-atgm-range: perforations at 1,000 / 2,950 m; hull down at 1,500 m | | 0.80 / 0.82; 0.36 | identical |
| El Firdan, 4 seeds: Battalion 113 reaches the bridge | 0-0.05 | 0.00 | 0.00 |
| El Firdan: Israeli tanks knocked out or left (of 21) | 12-18 | 6.75 | 6.75 |
| El Firdan: Israeli crewmen captured | 2-8 | 0.00 | 0.00 |
| El Firdan: Israeli crewmen hit or broken (of 84) | 30-75 | 6.50 | 9.75 |

The trials' drill is unchanged to the digit: in clear air on a range the operator sees what he is
ordered to fire at, and the flight laws only differ unseen. At El Firdan the missiles hit
more often (`rb run --log`, seeds 1 and 2, the engine of `12640a34` with and without):

| Seed | Missiles launched, before / after | Hits, before / after | Rampart teams: hits of launched, before / after |
|---|---|---|---|
| 1 | 23 / 25 | 5 / 10 | 0 of 4 / 3 of 8 |
| 2 | 30 / 29 | 10 / 12 | 3 of 8 / 4 of 13 |

Pooled, 15 hits of 53 missiles (0.28) before and 22 of 54 (0.41) after; the rampart teams 3 of 12
and 7 of 21. A team now holds its missile until its operator sees a tank, so it launches later
and at a seen tank. The bands hardly move (tanks knocked out 6.75 -> 6.75; crewmen hit or broken
6.50 -> 9.75; Israeli vehicles logged knocked out in the two runs 6 -> 6 and 8 -> 9). Where the
added hits went (tanks already knocked out, or strikes that did not stop a tank) was not traced;
the bands' gap stays that of 65.16-65.17 (the tanks' fire, the artillery).

**Still open.** Dust emission has no source (M-F9): one figure for every vehicle, speed and soil;
fresh dust at full height from the start; puffs 8 m apart at sigma 3 m, so a tank's own trail
swings in depth 1.5-4.5 every 1.3 s. Nothing in docs/42 measures vehicle dust (EPA AP-42 §13.2.2
and the Army's COMBIC are named but unread); these stay as they are until a source is read. The
operator's eye is a kneeling man's 1.0 m; the 9S415's periscope sight is not modelled (it would
raise the eye some tenths of a metre over a parapet; no figure reached). Ground remains the
largest single cause of lost sight at El Firdan (the investigation: 38 % of the rampart missiles'
flight time), as designed.

### 65.18.5 El Firdan with all four corrections (2026-12-16)

`RB_WIP=1 rb validate --pack data/eras/1973-sinai --only el-firdan --runs 4` at `eb3c6d07`
(engine of `61aa0779`; the four pieces of 65.18.1-65.18.4 together), 2.0 min of wall time;
every run ended by its rule with the defence holding. Against the last four-seed reading with
the gate removed and nothing else changed (65.17, 65.18.4's "before"):

| Band (held out) | Band | Before the corrections | All four |
|---|---|---|---|
| Battalion 113 reaches the bridge | 0-0.05 | 0.00 | 0.00 (met) |
| Israeli tanks knocked out or left (of 21) | 12-18 | 6.75 | **8.00** |
| Israeli crewmen captured | 2-8 | 0 | **0** |
| Israeli crewmen hit or broken (of 84) | 30-75 | 6.50 | **10.0** |

Of 82 men hit on both sides, 30 were killed (0.37). The tank duel is no longer the
start-line shoot of 65.17.2: the first shot falls at about 100 s and 300 m (65.18.1), the
Egyptian tanks fire back and lose about 6 of 20, and the rampart missile teams launch only at
tanks their operators see (65.18.4).

What still holds the three bands low, in the order of its weight (none of it is moved to meet
a band; each is a general rule still missing or a figure still unsourced):

1. Too few tanks are lost: 8 of 21 against 14-18. The gunnery agent's open items (ledger U6-U11):
   `bracket_keep` 0.5 a seen round (T) against TRADOC Bulletin 8's 13 rounds for an even
   chance at 1,500 m, and the chance by eye still 2-10 times the digest's beyond 2 km. Neither
   bears on missiles and RPGs, which do most of the killing here; where the added missile hits
   of 65.18.4 went is not traced.
2. No prisoners: the crews bail out 200-290 m from the nearest Egyptian, and no rule sends a
   holding force out to take the crews of vehicles knocked out in front of it (65.18.3,
   candidate rule 1; it needs its own source).
3. Crewmen hit follow the tanks lost (about 1.25 a tank); the wounds themselves are now
   sourced by agent (65.18.2).

The encounter stays `wip`.

### 65.18.6 The four corrections on every battle; the canal drawn (2026-12-16)

`tools/panel --runs 4 --seed0 1 --only-pack 1944,1916,1973,1991` before (`9fef1b99`: the gate
removed, nothing else) and after (`e25db45e`: 65.18.1-65.18.4), about 48 CPU-min each; saved as
`docs/panel/firdan-before-9fef1b99.json` and `docs/panel/firdan-after-e25db45e.json`
(`tools/panel diff` reads them). Ready battles and banded drills only (El Firdan, the Valley's
crisis slice and 73 Easting are `wip` and left out; no ready 1991 battle moved).

Bands that changed side (none went out):

| Battle: band | Band | Before | After |
|---|---|---|---|
| Omaha Dog White: platoon incapacitated, wall to crest | 0-6 | 7.75 | 4.0 (in) |
| Brécourt: Germans who gave themselves up | 3-12 | 1.25 | 3.5 (in) |
| Valley of Tears: Israeli tanks knocked out | 5-15 | 2.75 | 5.0 (in) |
| Valley of Tears: Syrian tanks lost per Israeli | 2-6 | 10.9 | 6.0 (in, at the edge) |

Still out after, moved: Kommerscheidt's median US perforation range 164 -> 284 m (183-274: now
just above, from below); the Valley's median and nearest Israeli perforation ranges 2,534 ->
2,102 m and 1,663 -> 730 m (300-915, 0-46); Singling's US mediums lost 5.0 -> 3.75 (0-2); the
1916 raid's raiders hit or taken 0.36 -> 0.39 (0-0.25), its prisoners 6.25 -> 14.25 (1-15,
in). Singling's crewmen hit per tank lost reads 1.5 -> 1.93 (1.5-3.5, in throughout): the
loss 65.18.3 saw at four seeds of its own was not repeated here. Which of the four pieces moved
Omaha is not separated (the smoke-depth fix of 65.18.4 is the likeliest: the platoon crosses
under smoke).

**The canal and a bridge drawn.** The viewer drew no water in any replay: water was read only as
going, and the replay did not carry it. The terrain now keeps the depth of standing water at
each node and the bridge decks, the replay writes both (render/SCHEMA.md `water`, `bridges`),
and the viewer paints the water by depth and draws each deck (`716dac47`, `de268565`; this also
shows Bénouville's canal and the Lechaeum water once their replays are regenerated). In the
scenario (tools/gen/1973-el-firdan) the canal's surface lies 2.2 m below its banks (D), and one
of the two Egyptian bridges by Hizayon ([HIZ] p. 14, [RAB]) crosses it at the objective, 6.5 m
wide (site within the 1.5 km of 65.3; type and width D: no source reached gives them). The
second bridge is not drawn: its site is no better known. Four seeds after these changes read
exactly as 65.18.5 (no man or vehicle comes within 1.9 km of the canal).

