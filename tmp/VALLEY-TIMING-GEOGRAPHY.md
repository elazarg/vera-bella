# Valley of Tears, 9 Oct 1973: when and where

Research note for rebuilding the scenario on SRTM terrain with the real sun.
Grades: **C** = a credible source states it; **D** = derived or estimated here. **CONFLICT** = the sources disagree.

## Sources used

| Key | Source |
|---|---|
| KAH | Kahalani, *The Heights of Courage* (Greenwood 1984; English edition of *Oz 77*). Full text: https://archive.org/details/heightsofcourage007500mbp. Chapters "Oct 9 MORNING" pp. 93-113 and "Oct 9 AFTERNOON" pp. 114-123. |
| RAB | Rabinovich, *The Yom Kippur War* (Schocken 2004/2005), the chapter on the Seventh Brigade, 9 Oct (pp. ~295-301 per en.wikipedia's citations). Full text: https://archive.org/details/the-yom-kippur-war-the-epic-encounter-that-transformed-the-middle-east |
| HER | Herzog, *The War of Atonement* (1975), pp. 109-113, as quoted by en.wikipedia "Battle of the Valley of Tears". |
| MOD | Israeli Ministry of Defence Yom Kippur War site, "קרב עמק הבכא": https://yomkipurwar.mod.gov.il/events/Pages/קרב-עמק-הבכא.aspx |
| HEW7 | he.wikipedia "חטיבה 7 במלחמת יום הכיפורים", 9 Oct section. Its times follow Ilan Sahar, *עד קצה היכולת* pp. 274-276 (fn 17); the 08:30, 09:00 and 10:30 times carry no footnote. |
| HEWB | he.wikipedia "קרב עמק הבכא" (cites Sahar pp. 117-130, 274-276). |
| KICH | Kichen, "The Saga of OZ 77", *ARMOR* Fall 2019. Read from the archive.org copy of https://www.benning.army.mil/Armor/eArmor/content/issues/2019/Fall/4Kichen19.pdf |
| HN | HistoryNet, "A Line in the Sand": https://historynet.com/a-line-in-the-sand/ |
| OSM | OpenStreetMap via Nominatim/Overpass, queried 2026-12-11. |
| SRTM | SRTM 1-arcsecond tile N33E035, sampled locally. Elevations are surface heights in metres, ±~5-10 m. |
| TZDB | IANA tz database (Python zoneinfo): Asia/Jerusalem and Asia/Damascus. |

Asher & Hammel (*Duel for the Golan*), Herzog and Dunstan (Osprey) exist on archive.org only as lending copies, so their full text could not be read. Herzog is used only as en.wikipedia quotes him.

## 1. Clock and times

### Time zone

| Fact | Grade | Source |
|---|---|---|
| Israel was on **UTC+2 (IST), with no daylight saving in 1973**. Summer time came back only in 1974 (7 Jul-12 Oct 1974), after the war. | C | TZDB Asia/Jerusalem (rules "Zion" 1974/1975; 1973 has none). timeanddate.com/time/dst/1973.html lists Israel as having no DST in 1973. en.wikipedia "Israel Summer Time". |
| Syria: TZDB gives summer time (UTC+3) until **1 Oct 1973**, so Syria was also **UTC+2** on 9 Oct. TZDB marks pre-1980s Syrian data as uncertain. | C (tzdb) / D (reliability) | TZDB Asia/Damascus |
| **Use local = UTC+2 for both sides.** The war's well-known 14:00 start on 6 Oct is Israeli time on this clock. | D | — |

### Event times, 9 Oct 1973 (local, UTC+2)

| Event | Local | UTC | Grade | Source / notes |
|---|---|---|---|---|
| Last darkness quiet; the "tank offensive against Yos [Eldar, 74th Bn] began at dawn" | ~05:30-06:00 | 03:30-04:00 | C (no clock time) / D | KAH p. 93. Dawn computed below: civil twilight 05:12, sunrise 05:37. |
| Syrian artillery preparation: "the most massive barrage", "at dawn" | dawn → **08:00** | — | **CONFLICT** | RAB and HER (via en.wiki): "at dawn". MOD and HEW7 (Sahar): barrage opened **08:00** on the brigade area between outposts 105 and 109, and HEW7 says it lifted around 09:00. KAH has Syrian tanks moving at dawn under shelling. Reading: fire from dawn, with the main preparation from about 08:00. |
| Syrian armour advances (~100 tanks plus APCs) | **08:00** (HER) / **~09:00** (HEWB, HEW7) | 06:00 / 07:00 | **CONFLICT** | HER p. 109: "At 08:00 a Syrian force of 100 tanks... began to advance". HEWB: "09:00 Syrian tanks open their attack". HEW7: columns seen at 800-1,000 m after the barrage lifted, about 09:00. |
| Ben-Gal pulls the tanks off the ramps (a few hundred yards; en.wiki gives 360 m) | ~08:00-08:30 | — | C (order), D (time) | HER p. 109; RAB; KAH p. 96 (the tanks were in "a ploughed field 300 yards farther back"). |
| Kahalani ordered from reserve to the Valley of Tears | **08:30-08:45** | 06:30-06:45 | C | MOD 08:45; HEW7 08:30. |
| Lt Col Ratess (71st Bn) killed south of Hermonit | **09:50-10:00** | ~08:00 | C | MOD 09:50; HEW7 ~10:00. |
| Crisis: Kahalani down to 7 tanks of his own, about 10 in view; Zamir down to 3, then 2 tanks with no ammunition; Syrians topping the ramps | **~10:00-10:30** | ~08:00-08:30 | D | Order of events in KAH pp. 96-110 and RAB, placed between Ratess's death and Ben-Hanan's arrival. |
| Ben-Hanan's "Morning Exercise" force arrives and engages | **~10:30** | ~08:30 | C (HEW7, no footnote) | HEW7 "~10:30"; MOD gives no time ("at a critical point"). KAH p. 108: when Zamir reports, the relief is "another quarter of an hour" away. RAB: arrived "at precisely the moment that Zamir was pulling back". |
| Kahalani's line retakes the ramps (with Geva's company) | ~10:30-11:00 | — | D | KAH pp. 110-112; RAB. |
| Super Sherman platoon (181st Bn) joins in the south of the gap | 11:00 | 09:00 | C (no footnote) | HEW7 |
| **Syrian withdrawal; the battle is over** | **~12:00** ("noon hours") | ~10:00 | C | MOD "around 12:00 the battle ended". HEW7 "~12:00 began to withdraw" (Sahar fn 17). HEWB "בשעות הצהריים". KAH: the battle ends inside the "MORNING" chapter, and the "AFTERNOON" chapter opens with a lull and a midday meal. |
| Later artillery on the ramps, and the Buq'ata recon-company disaster (a separate fight 2 mi north) | ~13:00-14:00 | — | C | KAH p. 119: "At roughly 1400 hours the reconnaissance company... was no longer effective." |
| Refit; Kahalani meets Ben-Gal and Ben-Hanan | afternoon | — | C | KAH pp. 117-122; RAB |
| Outlier: "repelled... late afternoon of October 9" | — | — | CONFLICT (low weight) | Only a search snippet of warfarehistorynetwork.com, which could not be fetched (403). Outweighed by MOD, Sahar and KAH. |
| Outlier: "At 01:00 the Syrians retreated" | — | — | not 9 Oct | en.wiki: this is the night of 7/8 Oct (HER p. 107). |

**Recommended scenario clock:** sunrise 05:37 → harassing fire and probes from dawn → main barrage 08:00 → armour closes 08:00-09:00 → ramps lost and crisis 09:00-10:30 → Ben-Hanan engages ~10:30 → ramps retaken ~10:45 → Syrian withdrawal from ~11:30, over by ~12:00. All UTC+2.

### Sun at the valley (33.175 N, 35.805 E), 9 Oct 1973, computed with the NOAA algorithm (D)

| Local | Elevation | Azimuth |
|---|---|---|
| 05:12 | civil twilight begins | |
| 05:37 | sunrise | 097° |
| 06:00 | 4° | 100° |
| 07:00 | 16° | 109° |
| 08:00 | 28° | 119° |
| 09:00 | 38° | 132° |
| 10:00 | 46° | 149° |
| 10:30 | 49° | 159° |
| 11:00 | 50° | 171° |
| ~11:26 | 50.5° (solar noon) | 180° |
| 12:00 | 50° | 194° |
| 14:00 | 36° | 231° |
| 17:12 | sunset | 263° |

The ramps faced roughly ENE (about 065°; see section 3). From dawn to about 09:00 the sun was low in the ESE, close to the Israeli line of fire. By 10:00-12:00 it was high in the south-south-east to south and no longer in anyone's eyes.

## 2. Weather and sun remarks

| Fact | Grade | Source |
|---|---|---|
| No weather record for 9 Oct found. Accounts imply dry, clear weather: vehicle dust clouds and the dust trails of the retreating Syrians are seen at range, and the Air Force flew close support in the valley. | D | KAH pp. 95, 110; KICH ("dust trails of withdrawing Syrians", citing Herzog) |
| Midday was hot: "We were exhausted, it was hot". | C | KAH p. 119 |
| **Morning sun in Israeli eyes, 9 Oct:** "Through the blinding beams of the rising sun, I could make out the shapes of some of Yos' tanks... with the sun in his eyes, he couldn't really judge the force that was coming at him." | C | KAH p. 93 |
| Evening sun in Syrian eyes, 8 Oct: "The sun was behind us... Probably they wouldn't attack while the sun was still in their eyes." This was near Position Nine, a different sector, but the same east-facing geometry. | C | KAH p. 88 |
| 7 Oct: "In the last light of a sun sinking behind our backs, we tried to spot enemy movements to the east." | C | KAH p. 78 |
| "While the sun was at their backs, the Israelis held the advantage" (afternoon and evening, general). | C | HN |
| Smoke and dust from burning vehicles and shellfire over the battlefield. | C | HN; KAH p. 112 ("a mass of bonfires") |

## 3. Geography (WGS84, decimal degrees)

| Feature | Lat | Lon | Grade | Source / notes |
|---|---|---|---|---|
| Har (Tel) Hermonit summit | 33.18555 | 35.79349 | C | OSM peak "הר חרמונית / Mt. Hermonit", ele tag 1215 |
| Oz 77 memorial / Valley of Tears lookout, on the ridge between Hermonit and Booster | 33.17732 | 35.79802 | C | OSM; en.wiki gives 33.17721, 35.80170 for the article as a whole |
| Booster Ridge (memorial "רכס הבוסטר") | 33.15403 | 35.80926 | C (location) | OSM monument. Booster is the south side of the valley (KICH: "Hermoniet and Booster Hills, the ground on the north and south of the Valley of Tears"; HEWB photo caption). |
| Tel el-Makhfi, the high point at the SW of the Booster ridge | 33.14905 | 35.80766 | C | OSM peak, ele 1056. Whether "Booster" means this tel or the ridge NE of it is D. |
| Valley floor (central, the low ground east of the ramps) | ~33.170 | ~35.825 | D | SRTM profiles. The "valley" is really a gentle east-falling slope between the Hermonit and Booster spurs, opening east toward the Purple Line. |
| Purple Line / anti-tank ditch, valley sector | ~33.16-33.19 | ~35.835-35.845 | D | OSM maps ditch remnants at 35.837-35.842 for lat 33.132-33.162 (the Kuneitra sector, just south). The current Israel-Syria line is the 1974 line, close to but not identical with the 1967 Purple Line. Strongpoint 107 sat about 500 m east of the ditch (gcores.com; low reliability). |
| Strongpoint (outpost) 107 | ~33.17 | ~35.835 | D | RAB: the Hermonit ridge is "a mile" west of 107, and the Syrian breach was 2 mi east of 107. Not geocoded; verify on an IDF map. |
| Kuneitra (town centre) | 33.1244 | 35.8230 | C | OSM. The Kuneitra Gap is the corridor between Kuneitra/Booster and Hermonit. |
| El Rom (kibbutz) | 33.1796 | 35.7721 | C | OSM. RAB: "the ramp east of Kibbutz El-Rom". |
| Merom Golan (kibbutz) | 33.1321 | 35.7773 | C | OSM |
| Mas'ade | 33.2312 | 35.7575 | C | OSM |
| Buq'ata | 33.2008 | 35.7780 | C | OSM |
| Wasset (Vaset) junction | 33.1376 | 35.7314 | C | OSM "ווסט" |
| Mt Bental / Mt Avital (rear) | 33.1289, 35.7856 / 33.1081, 35.7944 | | C | OSM |
| Ufana (Syrian village at the tail of the Syrian column, 2 mi east) | ? | ? | — | RAB. Not geocoded here. |

### Directions

| Fact | Grade | Source |
|---|---|---|
| The ridge from Hermonit (N) to Booster (S) runs NNW-SSE. Bearing from Hermonit summit to the Booster memorial is about 157°, distance 3.8 km. | D | computed from OSM points |
| **The ramps faced east (ENE, about 065°) over the valley.** The Syrians attacked from the east, westward up the slope. | C (east) / D (065°) | RAB: the Syrian tanks "thundered west towards the Hermonit ridge"; KAH p. 78 ("enemy movements to the east"); HEWB (Syrians advanced westward); MOD (they withdrew eastward) |
| Syrian approach: through breaches in the ditch and earth barrier about 2 mi east of the ramps, in two columns heading for the Kuneitra Gap; a wadi (Wadi Shabrik) leads up onto the plateau at the north end near Hermonit. Kahalani mentions two roads through the valley, code-named "Kirton" and "Kasserine", and an "America" axis. | C | RAB; HEW7 (Wadi Shabrik, bridged ditch); KAH pp. 96-98, 112 |
| Main Syrian tail: APC and supply column stretching 2 mi east to Ufana; the withdrawal began from the rear of this column. | C | RAB |
| **Ben-Hanan's force:** assembled at Camp Yarden (Nafah area) from Barak Brigade remnants (11-13 tanks), and came up on the "Kirton" axis from Merom Golan toward Booster. It took over the **right (southern) flank** from Zamir's Tiger company, facing the valley; Kahalani saw it "on the north slopes of Bustar". Contact was near outpost 107. It struck the flank of the Syrian 81st Brigade. | C | KAH pp. 108-109, 112; MOD (Karton axis, outpost 107); HEW7 ("block the breach in the south of the gap"); KICH ("moving to Booster Hill, he attacked the flank of the advancing 81st Brigade"); en.wiki/HER ("from the south") |
| Kahalani's own sector: the centre and left (north), from the wadi below Hermonit to the ramp east of El Rom. Ratess (71st) was on the north flank toward Hermonit. | C | KAH pp. 97-100; RAB |
| Ben-Gal's CP: "a hill west of the crossing of the Kuneitra-Mas'ade and Wasset roads" (Yakir-Kirton) per KAH p. 93; "near Merom Golan, three miles behind the ramps" per RAB. | CONFLICT (minor) | |
| Eitan watched from "a ridge just south of the Hermonit". | C | RAB |

## 4. Elevations and ground

| Feature | m ASL | Grade | Source |
|---|---|---|---|
| Hermonit summit | 1212 (SRTM); 1215 (OSM tag) | C / D | OSM, SRTM. HN calls it "750-foot Tel Hermonit", i.e. relative height. |
| Ramps and ridge crest, Hermonit-Booster | ~1015-1065 (Oz 77 point 1066) | D | SRTM along lon 35.795-35.805, lat 33.165-33.178 |
| Booster memorial / Tel el-Makhfi | 1015 / 1046-1056 | C/D | SRTM / OSM |
| Valley floor, centre | ~960-980 | D | SRTM, lon 35.82-35.83 |
| Ditch / Purple Line area | ~945-955 | D | SRTM, lon ~35.84 |
| Relief: ramps to floor ~60-100 m over ~2-3 km; summit to floor ~240 m | — | D | SRTM |
| Ramps: three-tier earthen tank platforms, hull-down; the forward slope steep enough to block a direct assault | — | C | KICH (citing BG Gideon Avidor) |
| **Anti-tank ditch: 3.5-4 m wide, 2.5 m deep, with a 1.2 m spoil bank on the Israeli side;** wide minefields in front | — | C | KICH |
| Ground: basalt boulders and rock fields; stone walls and piles cleared by kibbutz farmers (a "15-foot high wall of stones" across a ploughed field); thick weeds; irrigation pipes; a wadi cutting from the valley onto the plateau | — | C | KAH pp. 95-96; RAB ("dark basalt stones"); KICH ("volcanic rock restricted... avenues of approach") |

## 5. Front width and depth

| Fact | Value | Grade | Source |
|---|---|---|---|
| Kahalani's sector on the 9th: Hermonit to Booster | ~3.5-3.8 km straight line (HN "about 3 miles") | D / C | OSM points; HN |
| Main Syrian effort on 7 Oct: "a 4-km-wide front in the valley" | 4 km | C | HER pp. 106-107 via en.wiki |
| 7th Brigade deployment on 9 Oct: between outposts 105 and 109 | ~8-10 km (whole brigade sector) | C (outposts) / D (km) | MOD |
| Ramps to ditch | "About 2,200 yards ahead was the anti-tank ditch" (≈2.0 km), 7 Oct from the ramps | C | KAH pp. 64-65 |
| Ramps to ditch, from SRTM and OSM | ~3 km (ridge ~35.800 to ditch ~35.835-35.84) | D | conflicts with KAH's 2 km; KAH's ramps probably lay forward of the crest line, east of Oz 77 |
| Fallback position off the ramps | ~300-500 yd (270-460 m); en.wiki gives 360 m | C | KAH pp. 96-97; RAB; HER |
| Engagement ranges on retaking the ramps | furthest ~1,000 yd, closest ~50 yd | C | RAB |
| Syrian breach east of 107 | ~2 mi (3.2 km) east of the Hermonit ridge line | C | RAB |

## Open items

- Asher & Hammel and Dunstan were not readable (lending-only); they may give hour-by-hour times for the 9th.
- The exact Purple Line and ditch trace north of 33.162 was not retrieved (Overpass servers overloaded). Digitise it from a 1973 map or from aerial imagery of the ditch scar.
- Strongpoint 107 and Ufana still need coordinates.
