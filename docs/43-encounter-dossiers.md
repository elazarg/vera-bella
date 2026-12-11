# 43. Encounter dossiers for the next arenas (2026-12-11, stream G, agent B3)

Six small actions chosen so that each is a held-out test of mechanisms built on other battles
(docs/27 §1) and brings one arena, technology or role the simulator has not met: breech-loaders
behind barricades against a charge with spears (§1), archers and men-at-arms in plate in mud (§2),
ski troops in snow forest against a road-bound column (§3), an opposed river crossing in boats
(§4), a dawn infantry attack that stalled for hours and restarted (§5), and an action decided by
an observer directing indirect fire (§6). §7 ranks them. Each is laid out so that a builder can
put it on the ground from this text in an hour and judge it on sourced numbers nobody tuned:
points with WGS84 coordinates and how they were fixed, forces by sub-unit, the sequence with
times, the quantities with their quotations, what is disputed as a range, what it tests and what
it needs. The proposed bands (the claim record, written before anything is built) are in
`docs/panel/claims-next.toml`; the numbers for what does not yet exist are in docs/42 §11-§17.

**Method** (docs/38 §1, binding). Grades: A, a document of the time by a participant or the
unit, or an official report or manual of the time; B, an official history or a careful secondary
account (and peer-reviewed technical papers); C, a general secondary account; D, memory or an
estimate. Text in quotation marks was copied from the text at the URL or page given; "as cited
by X, not verified" marks a figure seen only second-hand; paraphrase is marked. The reading was
delegated to research sub-agents, one topic each, under that standard; their quotations carry the
URL they read. **Written blind to the model**: no simulation was run, no panel file or model
result was read for any range. Coordinates are from OpenStreetMap (ids given) or a monument
register unless said otherwise; distances are flat-earth over the window (error under 1 %).

**For the builder.** The map format has no water, boats, snow, dugouts or fences and no
reinforcement arriving at a time (docs/11 §6): each dossier's "needs" lists which of these it
needs and which docs/42 sheet holds the numbers. A band whose metric does not exist yet is marked
`new_metric = true` in claims-next.toml.

## 1. Rorke's Drift, 22-23 January 1879

(Being written.)

## 2. Agincourt, 25 October 1415

(Being written.)

## 3. The Haukila road cut, Raate road (Suomussalmi), night of 1-2 January 1940

### 3.1 Why this encounter, and the slice

The held-out test: ski-borne light infantry with no armour and almost no artillery against a road-bound
motorised division in deep snow, dark forest and about -30 C, at night. The simulator has met none of it:
snow, skis, sledges, cold as a casualty cause, polar-night light, campfire-lit targets, a column of
vehicles packed on one forest road. **Slice:** the night attack of Capt. Eino Lassila's I/JR 27 (about 1,000
men) on the Raate road east of Haukila, from the start line on a ridge about 400 yd (366 m) south of the road
(about 23:00, 1 Jan) to the road held and blocked both ways (about 02:30, 2 Jan), plus two short follow-on
fights on the same 500-yd (457 m) segment: the Soviet tank counterattack from the east at about 07:00 on 2 Jan
(about 15 min) and the two-company Soviet attack from the west in the afternoon of 2 Jan.
**Why this one (3 lines):** it is the only action of the Raate/Suomussalmi battles reached at company
level with clock times, distances, weapon counts and a loss statement (Chew, from correspondence with Lassila
himself); its outline is confirmed by the Finnish official history (as cited); it is bounded (one battalion,
about 1 km of road, 2-3 h). Alternatives weighed: the 6 Jan Kokkojärvi roadblock and ErP 15's 3-hour Tyynelä
fight (one line each in Chew, no counts); Tolvajärvi (Dec 1939: lake-ice crossing, good but not a road column);
the Kuhmo mottis (siege weeks long, not 10-60 min); Kollaa (static defence); the Dec 163rd Division fights
(regimental scale, no small-unit detail reached).

### 3.2 Sources and grades

| key | source | reached? | grade |
|---|---|---|---|
| CHEW81 | Allen F. Chew, *Fighting the Russians in Winter: Three Case Studies*, Leavenworth Papers No. 5, Combat Studies Institute, 1981, ch. 2 "The Destruction of the Soviet 44th Motorized Rifle Division" pp. 17-30. Full text: https://archive.org/download/DTIC_ADA528263/DTIC_ADA528263_djvu.txt (DTIC ADA528263). Page numbers from the OCR page markers (±1 page). Chew's note 1 (p. 45 ff.): ch. 2 "adapted almost entirely from Chapter IV of the author's book, The White Death ... pp. 97-125 ... The additions ... consist of a few technical details obtained in more recent correspondence between the author and Colonel Eino Lassila, USA (Ret.), who - as a captain in the Finnish Army - participated in the battles on the Raate Road." | text (OCR) | B (the Lassila details rest on participant recollection ~40 years later: D underneath) |
| CHEW71 | Allen F. Chew, *The White Death: the Epic of the Soviet-Finnish Winter War*, Michigan State UP, 1971, ch. IV pp. 97-125 (Finnish-language sources) | not reached (archive.org whitedeathepicof0000chew is lending-only) | B |
| THIST3 | Sotatieteen laitos, *Talvisodan historia* vol. 3 (1977-79), pp. 281-294 | as cited by Finnish Wikipedia "Raatteen tien taistelu" (https://fi.wikipedia.org/wiki/Raatteen_tien_taistelu, wikitext read 2026-12-11), not verified | B |
| KULJU07 | Mika Kulju, *Raatteen tie: talvisodan pohjoinen sankaritarina*, 2007, pp. 130, 217-231 | as cited by fi/en Wikipedia, not verified | B/C |
| RK05 | Ari Raunio & Juri Kilin, *Talvisodan taisteluja*, 2005, pp. 151, 153 (Kilin: Soviet commission figures) | as cited by fi/en Wikipedia, not verified | B |
| KANT98 | Pekka Kantakoski, *Punaiset panssarit*, 1998, p. 283 (Finnish 9th Division losses) | as cited by en Wikipedia, not verified | C |
| RAMB | "Катастрофа на Раатской дороге", weekend.rambler.ru (citing O. Kiselev 2014, Red Army archive documents) https://weekend.rambler.ru/read/56644812-katastrofa-na-raatskoy-doroge-glavnyy-pozor-krasnoy-armii-v-voyne-s-finlyandiey/ | text | C |
| FINNMIL | "Infantry divisions 1939-40", https://www.oocities.org/finnmilpge/fmp_div39_40.html | text | C |
| OSM | OpenStreetMap via Overpass API / Nominatim, queried 2026-12-11 (ids below) | data | (map) |
| TROTTER | W. R. Trotter, *A Frozen Hell*, 1991 | not reached (archive.org frozenhellrussof0000trot lending-only) | C |
| IRIN | Bair Irincheev, *War of the White Death*, 2011 | not reached | B/C |
| SPK | War diaries (sotapäiväkirjat) of I/JR 27, JR 27, 9. D, National Archives digi.narc.fi | not reached (handwritten page images; no searchable text found) | A |
| TS | talvisota.fi (Finnish Military Museum, A. Raunio), Raate road page | text; no small-unit numbers | C |

### 3.3 The ground

| point | WGS84 lat, lon | how fixed | likely error (m) |
|---|---|---|---|
| Haukila (village/school; "Haukila farm" of Chew) | 64.85424, 29.27924 | OSM node 6259752783 (bus stop "Haukila koulu I", Kuhmontie) | 300-500 for the 1940 farm |
| Puras road fork at Haukila (Chew's "minor road leading northeast to the border near Puras") | 64.85442, 29.27844 | OSM way 1193830353 (Puraksentie) | 100-200 |
| Lassila's cut, Chew's version ("some five hundred yards east of ... the Haukila farm") | ~64.8525, 29.2900 | 457 m east of Haukila along Kuhmontie (OSM way 22653161, road 912, centre 64.85249, 29.28997) | 300-500 |
| Lassila's cut, THIST3 version ("pari kilometriä Haukilan kylästä itään", a couple of km east of Haukila village) | ~64.850, 29.320 | 2 km east of Haukila along the road | 500-1000 |
| Kokkojärvi road fork (Raate road 9125 leaves road 912) | 64.84775, 29.32722 | OSM way 1409208989 (Raatteentie, ref 9125, west end) | 100-200 |
| Kokkojärvi (lake) | 64.85364, 29.32922 | OSM way 31734099 (centroid) | lake |
| Raatteen Portti (Winter War museum) | 64.84835, 29.32671 | OSM way 218727148 | 50 |
| Talvisodan monumentti (national Winter War monument, "Avara syli") | 64.84978, 29.32448 | OSM way 54982774 (park) | 100 (park extent) |
| Kuivasjärvi (lake; roadblock isthmus to its N/NE) | 64.84859, 29.17727 | OSM way 31733684 (centroid) | lake |
| Kuomanjärvi (= Kuomasjärvi of the sources) | 64.87775, 29.22788 | OSM way 31733775 (centroid) | lake |
| Kuomanjoki (river on the isthmus) | 64.86821, 29.19739 | OSM way 54595176 (centre) | 300 |
| Eskola | 64.82484, 29.34116 | OSM way 1351239806 | 300 |
| Raatteentien taisteluiden muistomerkki | 64.82614, 29.48966 | OSM node 687208986 | 20 |
| Purasjoen puolustusasema 1939 (memorial) | 64.82995, 29.51403 | OSM node 5377719645 | 20 |
| Raate (hamlet) | 64.81246, 29.65855 | OSM node 689811370 | 300 |
| Raatteen vartiomuseo (Raate border-guard station museum) | 64.80821, 29.67812 | OSM node 687202472 | 30 |

Note: the monument in Suomussalmi church village (Talvisodan muistomerkki "Liekkipatsas", OSM node 5377721271,
64.88256, 29.02313) is not the national monument; the national one is at the Kokkojärvi fork above, not at
~64.85 N 29.6 E as guessed in the task. The modern Raate road is road 9125 (Raatteentie, OSM relation 19368270)
from Kokkojärvi to the border (asphalt at the west end, compacted/gravel east); west of Kokkojärvi the 1940 road
is today's road 912 (Kuhmontie) through Haukila.

**Window to cut:** 2,500 m (E-W along the road) x 1,500 m (N-S), centre 64.8520, 29.2950; axis of the
attack bearing ~0 deg (south to north, across the road); the road runs roughly W-E (bearing ~95-100 deg).
If the THIST3 site is preferred, shift the centre 1.5 km east (64.850, 29.315) or cut 4,000 m wide to hold both.

**What the map must show:** the road (a "single narrow dirt road through a pine forest", CHEW81 p. 21; no
width given: 4-6 m with a cleared strip is an estimate, D); continuous boreal conifer forest on both sides
(pine named by Chew; spruce/pine mix in reality, density not sourced); the low ridge ~366 m south of the road
(Lassila's start line: locate on SRTM); frozen lakes (Kuivasjärvi, Kokkojärvi) as passable ice - the map has
no water and no snow, so lakes would read as open ground: that is acceptable for ice but snow must be
represented; snow 40 cm (THIST3, 5 Jan, as cited) to >=90 cm (CHEW81 "at least three feet"); vehicles,
guns and campfires packed on the road. Modern items to remove: asphalt road 912 and its realignments, the
museum and monument (the monument's field of stones), the school, clearings and farm fields of today, power
lines, the Puraksentie realignment.

**Light (computed, low-precision solar/lunar formulas, place 64.853 N 29.29 E, Finnish time 1940 = EET =
UTC+2 (assumed: Finland on UTC+2 since 1921, no summer time until 1942)):**

| date | nautical dawn | civil dawn | sunrise | sunset | civil dusk | nautical dusk | sun max alt | moon |
|---|---|---|---|---|---|---|---|---|
| 1 Jan 1940 | 07:35 | 08:46 | 10:09 | 14:05 | 15:27 | 16:38 | 2.1 deg | sets 10:59; 60% lit |
| 2 Jan 1940 | 07:35 | 08:45 | 10:08 | 14:07 | 15:29 | 16:40 | 2.1 deg | rises ~00:13, sets 11:09; last quarter, 49% lit |
| 5 Jan 1940 | 07:33 | 08:43 | 10:03 | 14:14 | 15:34 | 16:44 | 2.4 deg | rises ~04:59; 17% |
| 6 Jan 1940 | 07:33 | 08:42 | 10:02 | 14:16 | 15:36 | 16:45 | 2.5 deg | rises ~06:21; 10% |

Errors: sun times ±5 min (low sun makes refraction dominate), moon times ±30 min. At the 00:30 assault the half
moon was at the horizon: no moonlight under the canopy; the light was the Soviet campfires ("they could see the
enemy grouped around numerous campfires", CHEW81 p. 25). The approach (from ~16:40) and the whole fight were in
full dark. Day length about 4 h of sun (Chew: "Daylight lasted only about five hours", p. 21, a looser figure,
probably including twilight).

**Weather:** CHEW81 p. 21: "By then the snow was at least three feet deep and the mercury dipped to -30° to
-40°." THIST3 pp. 288-289 as cited by fi-Wikipedia (5 Jan): "pakkasen kiristyessä liki 30 asteeseen ja maassa
oli noin 40 senttimetrin lumipeite" (frost tightening to nearly 30 degrees, about 40 cm of snow cover). On 2 Jan
the Finnish moves were covered by "sankan lumipyryn" (a dense snowstorm), THIST3 pp. 284-286 as cited. No
Suomussalmi station observation found (FMI archive not reached). Ice thickness on the lakes: not found; the
lakes carried a snow-plough truck and horse-sledge columns (CHEW81 p. 23), so at least ~20-30 cm (D, inferred).

### 3.4 Forces by sub-unit

| side | sub-unit | men | weapons and counts | ammunition | state | source |
|---|---|---|---|---|---|---|
| FIN | I/JR 27 (Capt. Eino Lassila), whole | "about a thousand" | rifles (M/28-30, M/91 types; not stated); Suomi SMGs: division authorised 250 (CHEW81 p. 23 fn), per company not reached; LMGs (Lahti-Saloranta M/26) per company not reached; 12 HMG (Maxim) on the ridge | not stated | skied ~6 h, hot meal at 17:00, warm tents later; reservists, many lumberjacks; "all of the Finns were experienced skiers" | CHEW81 pp. 21, 25 |
| FIN | two assault rifle companies, "abreast and very close to one another" | ~2 x 150-200 (D: from battalion 1,000 / 3 coys + MG coy + staff) | rifles, SMGs, LMGs | not stated | as above | CHEW81 p. 25 |
| FIN | reserve rifle company, near the CP behind the ridge | ~150-200 (D) | not committed at night; on 2 Jan afternoon flanked the western Soviet attack | - | - | CHEW81 pp. 25-26 |
| FIN | MG company: "six heavy machine guns on each side of the assault force on the ridge" | ~100-150 (D) | 12 HMG (FINNMIL: MG coy of 12 Maxims, consistent) | not stated | pulled on akhios | CHEW81 p. 25 |
| FIN | attached engineer platoon | ~30-40 (D) | axes, mines: "throw up roadblocks in both directions by felling trees and mining them" | - | - | CHEW81 p. 25 |
| FIN | 2 anti-tank guns (type not given; Finnish 37 mm Bofors is likely, D), arrived ~07:00 2 Jan by the new sledge road | crews | 2 AT guns | - | - | CHEW81 p. 25; THIST3 p. 286 as cited ("pst-tykki", singular) |
| SOV | artillery battalion of the 44th Motorised Rifle Division on the road ~500 yd east of Haukila (regiment and calibre not given) | not given (a 1939 Soviet artillery battalion of 3 batteries would be ~250-350 men, D) | field guns "all ... facing west"; four-barrelled AA machine guns on trucks | not stated | cold, hungry, around open campfires; summer leather boots for most (division-wide) | CHEW81 pp. 24-25 |
| SOV | 44th Motorised Rifle Division (Kombrig A. Vinogradov): 25th, 146th, 305th rifle regiments (two battalions of the 305th elsewhere), artillery; with it the 3rd NKVD Regiment | 13,962 at the turn of the year (Soviet commission, Kilin, via KULJU07 p. 130 / RK05 p. 153, as cited); "about fifty tanks" (CHEW81 p. 21) | ~50 tanks (T-26), 55 field kitchens (CHEW81 p. 26) | - | "none of the Russians had been trained to use [skis]"; infantry confined "to a radius of a few hundred yards on either side of the roadway" (CHEW81 p. 21) | CHEW81; RK05 |
| SOV | tank-infantry counterattack from the east, ~07:00 2 Jan | not given | >=7 tanks (all lost) + infantry | - | - | CHEW81 p. 25 |
| SOV | "about two companies of Russian infantry" from the west, afternoon 2 Jan | ~2 x 100-150 (D) | rifles, MGs | - | "waddled through deep snow" | CHEW81 p. 26 |

Whole-battle Finnish force: 9th Division about 11,500 men by Christmas (CHEW81 p. 20: "By Christmas the Finnish forces totaled 11,500 men"), of which ~6,000 at
Raate (fi-Wikipedia infobox, unsourced); "six of his eight field guns" went to Task Force Mäkiniemi
(CHEW81 p. 28): the whole division had eight field guns.

### 3.5 The sequence with times (local, EET)

| time | event | source |
|---|---|---|
| 1 Jan, afternoon | "a rifle company moved ahead as a trail security party during the afternoon of 1 January. The remainder of the battalion followed about an hour later." | CHEW81 p. 25 |
| 1 Jan, 17:00 | "By 1700 the entire battalion had reached the end of the horse trail (the winter road), where they ate a hot meal before proceeding to their objective some three miles to the north." | CHEW81 p. 25 |
| 1 Jan, ~17:30-23:00 | "Pulling machine guns and ammunition along on akhios, they traversed those last miles through dark woods in deep snow and bitter cold silently on skis." | CHEW81 p. 25 |
| 1 Jan, ~23:00 | "About 2300 the advance guard reached a ridge about four hundred yards from the Raate road, where they could see the enemy grouped around numerous campfires." 12 HMG placed, 2 coys abreast, 1 in reserve. | CHEW81 p. 25 |
| 2 Jan, 00:30 | "A half hour after midnight the assault companies advanced, overran the sentries posted about sixty yards from the roadway, and reached the road with little opposition." | CHEW81 p. 25 |
| 2 Jan, ~00:35-01:00 | Emerged ~500 yd east of Haukila on an artillery battalion: "all of the field guns were facing west; although the Russians managed to turn two pieces towards the south, their crews were shot down before they could fire a single round." AA quad MGs "fired over the Finns' heads". | CHEW81 p. 25 |
| 2 Jan, ~02:30 | "The Finnish assault companies completed their task in about two hours with only light casualties; they did not even need the reserve company." Road held ~500 yd, blocked both ways by felled, mined trees. THIST3 (as cited): an eastbound truck column also destroyed; the road not cut outright, its use denied by fire. | CHEW81 p. 25; THIST3 p. 286 as cited |
| 2 Jan, night | Supply troops extend the sledge road to the battle area all night. | CHEW81 p. 25 |
| 2 Jan, ~07:00 | "About 0700 the first priority shipment arrived via this route - two antitank guns. They saw action almost immediately when the Russians launched their first counterattack from the east. Within fifteen minutes they destroyed seven tanks on or near the road ... The Finns also beat off an infantry attack." | CHEW81 p. 25 |
| 2 Jan, morning | Hot meals forward, tents behind the ridge; "they were routinely relieved after two hours of exposure to the cold." | CHEW81 pp. 25-26 |
| 2 Jan, afternoon | "about two companies of Russian infantry waddled through deep snow to hit Lassila's roadblock from the west, but the Finnish reserve company caught them from the flank and forced them to withdraw." | CHEW81 p. 26 |
| 2 Jan | III/JR 27 (Capt. Airimo) attacks on Lassila's left near Haukila, gets close but cannot sever the road. | CHEW81 p. 26 |
| 5 Jan | Lassila's battalion, "holding its stretch of the road since 2 January, lost ninety-six men that day as the Russians desperately attempted to break through to the east." | CHEW81 p. 28 |
| 6 Jan, ~21:30 | Vinogradov orders the retreat (RK05 p. 151 via en-Wikipedia, as cited); 7 Jan, 02:00-03:00 JR 27 resumes, "after an hour's battle" the enemy abandons heavy equipment (CHEW81 p. 29). | CHEW81 p. 29; RK05 |

Dispute on the date/time of the cut: fi-Wikipedia (THIST3 p. 286, as cited) puts I/JR 27's arrival "illan
hämärtyessä" (as evening darkened) under 1 Jan; Chew puts the assault at 00:30 on 2 Jan. Compatible if the
approach was at dusk and the assault after midnight. The Soviet-side RAMB: "Первый крупный завал финны
устроили 2 января на 23-м километре дороги" (the Finns made the first big roadblock on 2 January at km 23 of
the road) - C, km origin unknown.

### 3.6 The quantities

| quantity | value (range) | source | quotation | grade |
|---|---|---|---|---|
| Finnish battalion strength | ~1,000 | CHEW81 p. 25 | "Numbering about a thousand men, Capt. Eino Lassila's battalion (I/JR27)" | B |
| HMGs in support | 12 (6 each side) | CHEW81 p. 25 | "positioned six heavy machine guns on each side of the assault force on the ridge" | B |
| start line to road | ~400 yd = 366 m | CHEW81 p. 25 | "a ridge about four hundred yards from the Raate road" | B |
| Soviet sentries from road | ~60 yd = 55 m | CHEW81 p. 25 | "overran the sentries posted about sixty yards from the roadway" | B |
| road segment seized | ~500 yd = 457 m | CHEW81 p. 25 | "one company would push east, the other west, to seize about five hundred yards of the roadway" | B |
| last approach on skis | ~3 mi = 4.8 km in ~5.5 h incl. meal and deployment (~0.9 km/h) | CHEW81 p. 25 | "some three miles to the north" ... 1700 ... "About 2300" | B (rate derived) |
| duration of the assault | ~2 h (00:30-~02:30) | CHEW81 p. 25 | "completed their task in about two hours with only light casualties" | B |
| Finnish losses in the assault | "light"; no number | CHEW81 p. 25 | as above | B |
| Soviet gun rounds fired at the assault | 0 | CHEW81 p. 25 | "their crews were shot down before they could fire a single round" | B |
| Soviet guns captured at the cut | an artillery battalion (count not given) | CHEW81 p. 25 | "fell upon an artillery battalion, which they easily captured" | B |
| tanks killed by 2 AT guns at 07:00 | 7 (Chew) - 8 (THIST3) in ~15 min | CHEW81 p. 25; THIST3 p. 286 as cited | "Within fifteen minutes they destroyed seven tanks"; "pst-tykki onnistui pian asemiin tulonsa jälkeen tuhoamaan 8 Puna-armeijan panssarivaunua" | B |
| Soviet western counterattack | ~2 companies, repulsed by a flanking company | CHEW81 p. 26 | "about two companies of Russian infantry waddled through deep snow" | B |
| Lassila battalion loss on 5 Jan | 96 men (one day) | CHEW81 p. 28 | "lost ninety-six men that day" | B |
| field kitchens destroyed/captured | 55 (Chew) / 47 (THIST3) | CHEW81 p. 26; THIST3 p. 294 as cited | "eventually destroyed or captured all fifty-five of them"; "47 kenttäkeittiötä" | B |
| booty, whole Raate battle (Finnish count) | 4,822 rifles, 190 LMG, 106 MG, 29 AT guns, 71 field and AA guns, 43 tanks, 10 armoured cars, 16 AA MG, 1,170 horses, 260 trucks, 20 tractors, 15 motorcycles, 47 field kitchens, 2 cars | THIST3 pp. 281, 294 as cited by fi-Wikipedia | list as given | B (as cited) |
| booty (Chew) | 43 tanks, 70 field guns, 278 trucks/cars/tractors, ~300 MG, 6,000 rifles, 1,170 horses | CHEW81 p. 30 | "the Finns captured 43 tanks, 70 field guns, 278 trucks, cars, and tractors, some 300 machine guns, 6,000 rifles, 1,170 live horses" | B |
| booty (Soviet count, as cited) | 4,340 rifles, 97 MG, 252 LMG, 55 guns, 30 AT guns, 37 tanks | en-Wikipedia table ("citation needed") | - | D |
| Finnish 9th Div losses at Raate | 310 KIA, 618 WIA, 92 MIA | KANT98 p. 283 as cited | - | C |
| Finnish losses, all Suomussalmi (163rd + 44th) | ~2,700 K+W+M, ~12% frostbite | CHEW81 p. 30 | "Finnish losses were approximately 2,700 (only about 12 percent of these casualties were frostbite cases)" | B |
| Soviet 44th Div losses (Soviet commission, from 1 Jan) | 1,001 dead, 1,430 wounded, 2,243 missing, 82 frostbite; strength 13,962 -> 9,288 | RK05 p. 153 as cited | - | B (as cited) |
| Soviet 44th Div losses 15 Dec-10 Jan (Kiselev 2014) | 1,144 killed, 2,354 missing, 1,807 wounded | RAMB | "потеряли убитыми 1144 человека и пропавшими без вести 2354 человека" | C |
| Soviet dead, Finnish estimate | 7,000-9,000 (old Finnish figure ~17,000) | KULJU07 pp. 225, 229 as cited | - | B/C |
| Soviet prisoners | ~1,300 (fi-Wiki) ; 1,100 (infobox) | KULJU07/THIST3 as cited | - | C |
| Soviet tanks with the division | ~50 | CHEW81 p. 21 | "about fifty tanks, all of which were confined to a single narrow dirt road through a pine forest" | B |
| Soviet ski-less radius from road | "a few hundred yards" | CHEW81 p. 21 | "even the infantry was confined to a radius of a few hundred yards on either side of the roadway" | B |

Not found: rounds fired, Soviet losses at the cut itself, Finnish losses at the cut as a number, forest
visibility in metres for this action, SMG/LMG counts per company.

### 3.7 What is disputed

- Where the cut was: ~457 m east of Haukila farm (CHEW81, Lassila) vs "a couple of km" east of Haukila village
  (THIST3 as cited). 0.5-2 km east of Haukila.
- Tanks killed at 07:00: 7 (Chew) vs 8 (THIST3); two AT guns (Chew) vs one (THIST3, singular "pst-tykki").
- Whether the road was "cut" on 2 Jan: Chew says seized and blocked; THIST3 says not cut outright, use denied by fire.
- Snow depth: >= 3 ft / 0.9 m (Chew, end Dec) vs ~40 cm (THIST3, 5 Jan). Temperature -30 to -40 (Chew) vs nearly -30 (THIST3).
- Soviet division strength and losses: 13,962 men and 4,674 casualties (Soviet commission, from 1 Jan only)
  vs Finnish 7,000-9,000 dead; older Western figures ~17,000-25,000 strength. The Finnish booty count is the firmest number.
- Booty: tanks 43 (Finnish) vs 37 (Soviet); trucks 260 (+20 tractors) vs 278 incl. cars and tractors (Chew).

### 3.8 What this encounter tests

Existing mechanisms it exercises: night approach and surprise (senses: sight in dark; campfires as light sources
on targets; sound of men moving), HMG fire support from a ridge at ~370 m, close assault onto a gun line,
morale and breaking of gun crews, a felled-tree obstacle (existing obstacles), AT guns vs light tanks
(T-26) on a road, a reserve company's flank attack, culmination.

Needs that do not exist (one line each; sheet to hold the numbers):
- Snow as ground: depth, foot speed vs ski speed by depth, track left in snow (snow sheet).
- Skis and akhio sledges as a movement mode with loads (snow sheet).
- Cold as a casualty cause by exposure hours, clothing, shelter (heated tent vs campfire vs none) (snow/cold sheet).
- Weapons stoppage rate by temperature and lubricant (cold sheet; or weapons sheet field).
- Frozen lakes: water as a map class with an ice state (map format).
- Vehicles packed nose-to-tail on a road as targets and obstacles; guns limbered facing the wrong way (vehicle sheet).
- AA quad MGs on trucks unable to depress (elevation limits per mount) (weapons sheet).
- Campfire as light source and a cue to the enemy (senses; light sheet).
- Engineered roadblock built during the fight (felled and mined trees: time to build) (engineering sheet).
- Reinforcement arriving at a time (the AT guns at 07:00 by sledge road) (scenario format).
- Relief rotation (2 h on, then tent) as a sustain/cold mechanism (cold sheet).

### 3.9 The proposed bands (docs/panel/claims-next.toml; pack "1940", standing on "1944": same weapons generation and
small-arms ballistics, adds snow, skis and cold)

| scenario | metric | range | grade |
|---|---|---|---|
| haukila-night-cut | attacker_wins | 0.6-1.0 | B |
| haukila-night-cut | attacker_loss_share | 0.0-0.10 | B (light) |
| haukila-night-cut | assault_duration_s (new) | 3600-10800 | B |
| haukila-night-cut | defender_gun_rounds (new) | 0-3 | B |
| haukila-night-cut | first_volley_m | 0-150 | C (derived) |
| haukila-night-cut | reserve_committed_share (new) | 0.0-0.3 | B |
| haukila-roadblock-armour | defender_holds | 0.7-1.0 | B |
| haukila-roadblock-armour | attacker_vehicles_lost | 5-8 | B |
| haukila-roadblock-armour | vehicles_lost_within_s (new) | 600-1800 | B |
| haukila-roadblock-west | attacker_withdrew | 0.6-1.0 | B |
| haukila-roadblock-west | defender_holds | 0.7-1.0 | B |
| haukila-roadblock-5jan | defender_incapacitated | 60-140 | B |

### 3.10 Notes for the data sheets: snow and cold

| quantity | value | conditions | source | quotation | grade |
|---|---|---|---|---|---|
| ski march on a ploughed ice road | ~15 mi = 24 km in a day, "easily" | Paavola's light bn, 1 Jan 1940 | CHEW81 p. 24 | "Paavola's troops easily skied along it for fifteen miles on New Year's Day" | B |
| ski approach off-road at night with akhios | ~4.8 km in ~5.5 h incl. hot meal and deployment (<1 km/h) | deep snow, dark forest, -30 C | CHEW81 p. 25 | "some three miles to the north" / "By 1700" / "About 2300" | B (derived) |
| snowshoes (small "bear paw") in powder | "only a kilometer or so an hour"; ~6 mi (9.7 km) first day, then exhausted | N. Russia Dec 1918, snow 3-4 ft | CHEW81 p. 14 | "Floundering in the deep snow in the woods, his men covered only a kilometer or so an hour." | B |
| foot march (non-ski) retreat | 35-40 mi in 2 days on a winter trail | N. Russia Jan 1919 | CHEW81 p. 13 | "the long and difficult march that covered thirty-five to forty miles in two days" | B |
| radius of non-ski infantry from a road | "a few hundred yards" | 44th Div, deep snow | CHEW81 p. 21 | "confined to a radius of a few hundred yards on either side of the roadway" | B |
| effective flanking depth in roadless forest without winter roads | 3 mi (4.8 km); with ploughed winter roads 15 mi | Ladoga experience, Raate | CHEW81 p. 23 | "three miles was the extreme limit for effective flanking attacks in wooded wilderness" | B |
| akhio crew and loads | 3 skiers pull + 1 steadies; one akhio carries a 20-man tent with stove; also mortars, HMGs, supplies, wounded | Finnish 1940 | CHEW81 p. 24 | "easily transported on one skifflike sled called an akhio, which was harnessed to three skiers, with a fourth behind it to steady the load"; "kept twenty men comfortably warm" | B |
| relief rotation in cold | 2 h exposure, then warm tent and tea | Finnish roadblock, -30 C | CHEW81 pp. 25-26 | "they were routinely relieved after two hours of exposure to the cold" | B |
| horse in deep snow | proceeds by jumps; lead horses rotated; trail compacted by horse + empty sled + progressively heavier sleds | Finnish winter roads | CHEW81 p. 23 | "in deep snow the horse proceeded by a series of jumps, which necessitated the rotation of lead animals" | B |
| Soviet cold losses vs battle losses | cold losses "as high as their battle casualties" (Finnish estimate) | 44th Div | CHEW81 p. 24 | "Finnish estimates put Russian losses from the cold as high as their battle casualties." | B (estimate) |
| Soviet frostbite (Soviet commission) | 82 frostbite of 4,674 casualties, 1-~10 Jan | 44th Div | RK05 p. 153 as cited | - | B (as cited; likely undercounts the frozen missing) |
| Finnish frostbite share | ~12% of ~2,700 casualties | 9th Div, Dec-Jan, tents, skis, winter kit | CHEW81 p. 30 | "only about 12 percent of these casualties were frostbite cases" | B |
| frostbite, ill-trained ski company | 160 frostbite vs 18 battle casualties in 3 weeks | British coy, N. Russia 1918-19 | CHEW81 p. 14 | "it suffered 160 cases of frostbite (compared to only eighteen battle casualties)" | B |
| frostbite and shelter | 800/day without shelter -> 4/day with blasted, roofed, heated craters (3-5 men each) | German 6th Pz Div, Jan 1942 | CHEW81 p. 41 | "New frostbite cases immediately fell from eight hundred to four a day." | B |
| frostbite temperature | possible above -18 C; thaw and wet boots worse than deep cold | general | CHEW81 p. 34 | "susceptible to frostbite even at temperatures warmer than -18°C (0°F)" | B |
| summer boots | "the summer leather boots which most wore contributed to many frostbite cases" | 44th Div | CHEW81 p. 24 | as quoted | B |
| weapons in cold: Vickers/auto-cannon oil frozen; Lewis guns frozen | -30 to -36 C | N. Russia 1918-19 | CHEW81 p. 15 | "neither the automatic cannon nor the Vickers machine guns were working because their oil had frozen" | B |
| weapons in cold: German tanks | 1 of 5 could fire at -35 C | Tikhvin 1941 | CHEW81 p. 39 | "when the temperature was -35°C (-31°F) and only one of the five German tanks could fire" | B |
| weapons in cold: mechanisms, recoil liquid, springs | rigid mechanisms, frozen recoil liquid, strikers broke | German 1941-42 | CHEW81 p. 39 | "Strikers and striker springs broke like glass." | B |
| Soviet weapons winterised | "Soviet weapons were designed for winter, and they used appropriate lubricants" (1941-42; no -40 C Degtyarev/Maxim data found for 1940) | | CHEW81 p. 39 | as quoted | B |
| AA quad MG on trucks at close range | fired over attackers' heads (mount too high, cannot depress) | Raate, 2 Jan 1940 | CHEW81 p. 25 | "mounted so high on trucks that they fired over the Finns' heads" | B |
| sound in snow | sound carries far in cold; powder snow damps movement noise, crusted spring snow does not | 1942 | CHEW81 p. 38 | "(Powdery snow tends to reduce the sound of movement, but that is not true of the heavy crusted snow common by early spring.)" | B |
| white camouflage detection range | not detected beyond 50-125 ft (15-38 m) | white over-garments on snow, 1919, daylight | CHEW81 p. 11 | "they could not be detected beyond 50-125 feet" | B |
| mines in snow | fail when deep snow cushions the fuse or ice bridges the detonator | 1941-42 | CHEW81 p. 42 | "Mines often failed in winter." | B |
| shelter: Finnish tent vs Soviet campfire | tent + stove keeps 20 warm; Soviets in snow holes, lean-tos, "Many literally froze to death in their sleep"; fires became targets | Raate | CHEW81 p. 24 | as quoted | B |
| snow depth, Suomussalmi | >=0.9 m (end Dec 1939) vs ~0.40 m (5 Jan 1940) | | CHEW81 p. 21; THIST3 pp. 288-289 as cited | see 3.3 | B / B (as cited) |
| temperature | -30 to -40 C (end Dec); nearly -30 C (5 Jan) | | CHEW81 p. 21; THIST3 as cited | see 3.3 | B |

Page numbers in the sheet-notes are from the OCR page markers (±1 page).

### 3.11 Not reached / gaps

War diaries of I/JR 27 and 9th Division (digi.narc.fi: handwritten images, no text found); *Talvisodan historia*
vol. 3 itself (only via Wikipedia's citations); Chew 1971, Trotter 1991 (archive.org lending-only); Irincheev;
Soviet 44th Division records (RGVA) beyond the commission figures; Suomussalmi weather observations (FMI);
ice thickness; road width; forest density; per-company SMG/LMG counts; rounds fired; Soviet losses at the cut.

## 4. The Waal crossing at Nijmegen, 20 September 1944

(Being written.)

## 5. Goose Green: Darwin Hill, 28 May 1982

(Being written.)

## 6. An action decided by an observer directing indirect fire

(Being written.)
