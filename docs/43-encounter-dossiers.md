# 43. Encounter dossiers for the next arenas (2026-12-11, stream G, agent B3)

**Source clarification, 15 December 2026.** The 16:45 entries in §1 infer an
interval from the sequence. [Chard's report](https://samilitaryhistory.org/misc/rorke.html)
gives no such clock reading. See the [comparison of opening events](research/chronology/README.md).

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

Research sub-agent "rorke" for B3, 2026-12-11. Written blind to the model (no runs, no panel files).
Quotations are copied from the text at the URL named; where a figure was seen only second-hand it
is marked "as cited by X, not verified".

### 1.1 Why this encounter, and the slice

Held-out test for contact rules built on hoplites and Napoleonic infantry, met here in a form the
simulator has not seen: single-shot breech-loaders (Martini-Henry .577/.450) and bayonets behind a
waist-to-chest-high improvised barricade (mealie bags, biscuit boxes, two wagons, two loopholed
buildings, a stone kraal) against a shock infantry of spear and shield that charged repeatedly,
recoiled into cover and came again, supported by poor musketry from a terrace 300-400 yd above and
behind the defenders. It tests fire against a rush, the barricade as a contact obstacle (one side of
a wall held by each side), fire in reverse from high ground, a retrenchment and the shrinking
perimeter, ammunition, and the night fight lit by a burning building.
**Slice chosen:** the post and its approaches (about 900 x 700 m), from the first rush at about
16:30 to the withdrawal behind the biscuit-box line (about 18:00) and the loss of the hospital
(about 18:00-19:00): scenario `rorke-first-assaults`. Because the sources give the totals (losses,
Zulu dead, ammunition) only for the whole action, a second scenario `rorke-defence` (16:30 to
about 04:00, Zulu withdrawal by dawn) carries the whole-action bands. I bound the slice at the
hospital's evacuation rather than at 18:00 because the sources put the retirement and the hospital
fight in the same hour and do not separate their losses.

### 1.2 Sources and grades

| key | source | reached? | grade |
|---|---|---|---|
| [C79] | Lt J. R. M. Chard RE, official report to Col. Glyn, Rorke's Drift, 25 Jan 1879 (with the CRE covering letter of 12 Feb 1879), transcription by the SA Military History Society, https://samilitaryhistory.org/misc/rorke.html | text (transcription; the list of killed is cut short in it) | A |
| [C80] | Chard, account written for Queen Victoria, January 1880 (Royal Archives VIC/MAIN/O/46), transcription "kindly supplied by Victorian Voices", rorkesdriftvc.com via the Wayback Machine, http://web.archive.org/web/20240223210743/https://rorkesdriftvc.com/vc/chard_account.htm | text (transcription) | A (participant; one year after) |
| [NFO] | War Office Intelligence Branch, *Narrative of the Field Operations connected with the Zulu War of 1879* (1881), pp. 44-50 and plan facing p. 45 "Rorke's Drift, Commissariat Stores, Hospital &c. defended 22nd Jan 1879", signed John R. M. Chard, lithographed at the Intelligence Dept, March 1881. https://archive.org/details/zuluwar1879 (OCR text and page image of the plan read) | text + page image | A (official; quotes C79) |
| [SM] | Rev. George Smith (acting chaplain, present), account "from his diary", transcription via Victorian Voices, http://web.archive.org/web/2015id_/http://www.rorkesdriftvc.com/defenders/smith_account.htm | text (transcription) | A (participant, 1879) |
| [RE] | Surgeon J. H. Reynolds, account "from contemporary A.M.D. Reports published at a later date (1928) in the Journal of the Royal Army Medical Corps", transcription, http://web.archive.org/web/2020id_/https://rorkesdriftvc.com/vc/reynolds_account.htm | text (transcription) | A (participant) |
| [HK] | Pte Henry Hook VC, account in *The Royal Magazine* (1905), transcription via Victorian Voices, http://web.archive.org/web/2020id_/https://rorkesdriftvc.com/vc/hook_account.htm | text (transcription) | C (participant, 26 years on; ghost-written) |
| [HT] | Pte Frederick Hitch VC, account "kindly supplied by John Young", http://web.archive.org/web/2020id_/https://rorkesdriftvc.com/vc/hitch_account.htm | text (transcription; date of the original not given) | C |
| [COL] | F. E. Colenso and E. Durnford, *History of the Zulu War and its Origin* (London 1880), chapter "Rorke's Drift-Helpmakaar-Court of Inquiry", Gutenberg #75320, https://gutenberg.org/cache/epub/75320/pg75320.txt | text | B/C (contemporary secondary; paraphrases C79) |
| [MIT] | B. Mitford, *Through the Zulu Country* (1883), pp. 89-93 (a uMbonambi veteran's account), https://archive.org/details/throughzulucount00mitfrich | text | B (Zulu participant, as recorded 1882) |
| [CHA] | G. A. Chadwick, "The Anglo-Zulu War of 1879: Isandlwana and Rorke's Drift", *Military History Journal* 4/4 (Jan 1979), https://www.samilitaryhistory.org/vol044gc.html | text | B/C |
| [MAC] | F. Machanik, "Firepower and firearms in the Zulu War of 1879", *Military History Journal* 4/6 (Dec 1979), https://www.samilitaryhistory.org/vol046fm.html | text | C (the 20,000-round figure is his estimate) |
| [ROLL] | "The Roll of those present at Rorke's Drift", compiled from Whybra and Holme ("largely based on the Chard and Bourne Rolls"), rorkesdriftvc.com, http://web.archive.org/web/2015id_/http://www.rorkesdriftvc.com/battle/roll.htm | text | B (list; counted here) |
| [YNG] | J. Young (Anglo-Zulu War Research Trust), "The Defence of Rorke's Drift", rorkesdriftvc.com, http://web.archive.org/web/2015id_/http://www.rorkesdriftvc.com/battle/full_defence_account.htm | text | C (quotes Lugg, not verified) |
| [PEE] | C. Peers, "Rorke's Drift: why did the Zulus lose?", *Military History Matters* 124, https://the-past.com/military-history/124/feature/rorkes-drift-why-did-the-zulus-lose/ | text | C |
| [RUN] | P. Rundgren, "British ammunition expenditure / kill ratio at ... Rorke's Drift", The Heritage Portal (2023), https://www.theheritageportal.co.za/article/british-ammunition-expenditure-kill-ratio-battles-isandlwana-and-rorkes-drift | text | C (battlefield guide; arithmetic on cited figures) |
| [WP] | Wikipedia "Battle of Rorke's Drift" (raw wikitext, 2026-12-11), as an index to Whybra 2004, Knight 1996/2003, Laband 1992, Lock & Quantrill 2005, Porter 1889 | text | C/D: all it cites is "as cited, not verified" |
| [WTF] | *Text Book of Fortification and Military Engineering*, RMA Woolwich (1877), pp. 47, 62, 65, https://archive.org/details/textbookfortifi00acadgoog | text | A (official manual of the time) |
| [SPB] | G. Wolseley, *The Soldier's Pocket-Book for Field Service* (1886 ed.), infantry arms (index "Penetration of rifle bullets, 26"), mules, field works p. 499, https://archive.org/details/b28710332 | text | A/B |
| [OSM] | OpenStreetMap, Overpass and Nominatim, retrieved 2026-12-11 | data | B for present features |
| — | Dunne, *Reminiscences of Campaigning in South Africa* (1891); Bromhead's report; C.2260 (Parliamentary Papers) itself; Laband *Kingdom in Crisis*; Knight *Rorke's Drift 1879* and *Nothing Remains But to Fight*; Snook *Like Wolves on the Fold*; Whybra *Roll Call*; Webley's excavation report (1988-) and any *Journal of Conflict Archaeology* paper; the 1882 Zulu accounts of the uNdi corps; Hythe/Enfield penetration trials of the .450 | **not reached** | — |

### 1.3 The ground

| point | WGS84 lat, lon | how fixed | likely error (m) |
|---|---|---|---|
| Rorke's Drift Museum (rebuilt mission house on the hospital site) = hospital | -28.35793, 30.53645 | OSM node 7201124054 (tourism=museum); that the museum stands on the hospital site is common knowledge in the guides, not checked against a plan here | 30 |
| Commissariat store (site of the present church) | about -28.3580, 30.5367 | derived: [NFO] p. 45 "at their nearest points were about 30 yards apart"; Chard's plan puts the store about 33 yd (30 m) east-south-east of the hospital on the page. OSM has no tagged church; untagged building way 216820649 (13 x 8 m, axis 100°) lies 30 m east of the museum node and is the likeliest candidate | 40 |
| Battle memorial and cemetery | -28.35798, 30.53735 | OSM node 95643816 (historic=monument, "Battle of Rorke's Drift Memorial & Cemetary 1879") | 10 |
| Well-built (inner) kraal, east end of store | about -28.3579, 30.5369 | derived from Chard's plan (adjoins the store's east end on its north side) | 40 |
| Rough stone (outer) cattle kraal | about -28.3578, 30.5373 | derived from Chard's plan (about 25-60 yd east of the store); not fixed on the ground | 50 |
| The rock ledge and Oskarberg terrace ("ledge of rock and caves") | about -28.3610, 30.5365 (centre of a band some 300-400 yd S of the post) | derived: [C79] "about 400 yards to our south"; [C80] "about three or four hundred yards to our south" (magnetic). iShiyane peak is OSM node 11936579347 (-28.35691, 30.54808), and the ISHIYANI point node 7208645058 has ele 1317.3 | 150 |
| The drift / pont on the Buffalo (Mzinyathi) | about -28.3486, 30.5415 | nearest point of OSM river way 273663056 to the museum: 1,150 m at 026°. [NFO] p. 45: the station stood "about a mile from the crossing-place"; [CHA]: "about one kilometre from the drift". The pont site itself not found tagged | 300 |
| Fugitives'/crossing point of the uNdi corps "below" the drift | not fixed | [NFO] p. 45: the enemy "had crossed the river below Rorke's Drift" | — |

**The post as drawn by Chard ([NFO], plan facing p. 45, scale bar 0-50 yd, measured here on the
page image, error about ±15 %):** hospital about 24 x 13 yd, its verandah facing the rock ledge
(north); store about 23 x 12 yd; south wall "Mealie Bags 4' high" with two wagons, hospital to store,
about 33 yd; north wall "Wall of Mealie Bags 4' high" along the rock ledge from the hospital to the
well-built kraal, about 90-95 yd, with a forward loop of mealie bags in front of the hospital;
"Biscuit Boxes" retrenchment from the north wall to the store's west corner, about 23 yd; "Heap of
Mealie Bags" (the redoubt) in front of the store; "Well built Kraal" about 19 x 15 yd east of the
store; "Rough Stone Kraal" about 40 x 31 yd further east. North of the ledge: "Wall 5'", a bush belt,
the "Road", "Ditch", "Fence" and the "Garden". South: "Ditch" and "Bank 2'", "Oven", "Cook Ho."
Whole first line about 230 yd (210 m) round, of which about 130 yd barricade, 70 yd building walls,
35 yd kraal. The plan's north arrow is "APPROX: MAG. N." and leans about 27° right of the page's
top; the 1879 declination there (westerly, roughly 25-30°, not verified) means "south" in Chard's
text is roughly SSE true, and the plan must be laid on imagery by the two buildings, not by its arrow.

**Window to cut:** 900 m (E-W) x 800 m (N-S), centred about -28.3595, 30.5368 (between the post
and the terrace), axis 160-180° (from the terrace to the post). It must show the rock step under the
north wall (1.5 m, [CHA]; "a rock step almost the height of a man", [PEE]), the garden, bush, road
and its walls north of the ledge, the dongas and the stream on the southern approach ([SM]: "A great
number of Dongas in their line of approach, a stream with steep banks, the garden with all its trees"),
the Oskarberg slope with its ledge. Remove: the present church, museum extensions, the school
(OSM way 1287008635, "KHULA Education"), the village houses, the 1879-80 stone fort ("Fort Bromhead",
"Our mealie-bag walls were afterwards replaced by loopholed walls of stone", [C80]), Fort Melvill,
modern roads and the cemetery.

**Light (computed here, NOAA solar algorithm, 28.358 S 30.537 E):** 22 Jan 1879 sunset 18:58,
end of civil twilight 19:24, of nautical 19:55 (UTC+2; local mean time is 2 min later); 23 Jan
sunrise 05:22. Moon: new (age 29.0 d by mean lunation; the annular solar eclipse of 22 Jan 1879,
remembered at Isandlwana, [MIT] p. 92 "the sun got very dark", confirms a new moon), so the night was
moonless and the only light after about 19:30 was the burning hospital ([C79]: "the light afforded by
the burning hospital being of great help to us"). Weather: hot summer afternoon; no source reached
gives cloud or rain for the evening.

### 1.4 Forces by sub-unit

| side | sub-unit | men (range) | weapons | ammunition | state | source |
|---|---|---|---|---|---|---|
| British | B Coy 2/24th (Lt Bromhead) | "about 80 strong" fit; 24th Foot all told 1 officer + 109 OR, 22 of them ill | Martini-Henry .577/.450, socket bayonet (22-inch sword bayonet for sergeants) | each man's pouches (70 rounds per man as carried in the field, [SPB]) plus the commissariat reserve | fresh, had built the barricade since about 15:30 | [NFO] p. 45; [CHA] |
| British | Lt Chard RE, Driver Robson RE | 2 | revolver, rifle | | | [C80], [ROLL] |
| British | commissariat (Dalton, Dunne, Byrne), AHC (3), Surgeon Reynolds, RA (4), NMP (3), NNC NCOs, 1/24th men, chaplain Smith, Buffs sergeant, others | about 25-30 | rifles, carbines, revolvers | | | [ROLL], [CHA] |
| British | hospital patients | 35 of 139 sick ([NFO]); "15 were walking patients and could help" ([CHA]) | some armed | | sick; some fought from loopholes | [NFO] p. 45; [CHA] |
| British total in the slice | | 139 ([NFO], [COL], [C79] via Colenso); 141 incl. 36 patients ([RUN]); 154-156 (Whybra 2004, as cited by [WP], not verified); about 150 names counted here on [ROLL]; "120 to man the post" ([CHA]) | | | | |
| British, left before the attack | NNC company (Capt. Stephenson) | "three hundred and fifty natives" ([SM]); "four hundred friendly natives" ([HT]) | mostly spears; a few rifles | | fled about 16:20-16:30 | [C79], [SM], [HT] |
| British, left before the attack | Durnford's Horse (Natal Native Horse, Lt Henderson) | "about 100" | carbines | short of ammunition (as cited by [WP], not verified) | from Isandlwana; "would not obey his orders" | [C79] |
| Zulu | iNdluyengwe ibutho (young, unmarried, late 20s) | 500-700 (Knight 1996 p. 23, as cited by [WP]); the first wave "500 or 600" ([C79]) | iklwa stabbing spear, throwing spears, cowhide shield; few firearms | | had pursued fugitives at Fugitives' Drift, crossed the river first ([CHA]) | [C79], [CHA], [YNG] |
| Zulu | uThulwana, iNdlondlo, uDloko amabutho (married men, 30s-40s): the uNdi corps under Prince Dabulamanzi kaMpande | uThulwana "about 1 500", uDloko "some 2 000" ([CHA]); c. 3,000 for the three (Knight, as cited by [WP]); [NFO] p. 49 names "the Tulwana and Qikazi" (2,450 and 1,220 at the muster) as the force that "formed the force which attacked the post" | as above; marksmen on the terrace with muskets and (debated) captured Martini-Henrys | | the reserve at Isandlwana, did not fight there ([MIT] p. 92: "The Undi and Udhloko regiments, which had been in reserve, then went on 'kwa Jim'"); crossed the river by linked arms ([CHA]); about 20 mi marched since about 08:00 ([WP], not verified); food: **not reached** (the "unfed since the day before" figure was not found in any text read) | [CHA], [NFO], [MIT] |
| Zulu total | | "about 3,000" ([C79]; [COL]); "at least 4,000" ([C80]); "at least four thousand" ([HT]); 3,000-4,500 overall | | captured at dawn: "about one hundred rifles and guns and some four hundred assegais" ([SM]) | | |

### 1.5 The sequence

| time (local) | event | source with quotation |
|---|---|---|
| about 15:15 | Adendorff and a carbineer reach Chard at the ponts | [C79]: "About 3.15 p.m. on that day, I was at the ponts when two men came riding from Zululand at a gallop" |
| 15:15-16:20 | barricade built: "loopholing and barricading the store building and hospital and connecting the defence of the two buildings by walls of mealie bags and two waggons" | [C79] |
| about 15:30 | Chard back at the store; Durnford's Horse arrive | [C79]: "We arrived at the post about 3.30 p.m." |
| about 16:20 | firing behind the hill; Durnford's Horse and the NNC leave; Cpl Anderson shot by the garrison | [C79]: "About 4.20 p.m. the sound of firing was heard behind the hill to our south"; [SM] |
| 16:20-16:30 | biscuit-box retrenchment begun | [C79]: "We had not completed a wall two boxes high when about 4.30 p.m." |
| about 16:30 | 500-600 Zulu round the Oskarberg, at a run against the south wall; fire opened at 500-600 yd | [C80]: "We opened fire on them, between five and six hundred yards, at first a little wild, but only for a short time"; [RE]: "We opened fire on them from the hospital at 600 yards" (Reynolds puts their appearance "At about 3.30") |
| 16:30-16:40 | rush checked at 50 yd; most swing left round the hospital and rush the NW mealie wall; driven back to the bush | [C79]: "continued the advance to within 50 yards of the wall, when they met with such a heavy fire from the wall, and cross fire from the store, that they were checked"; "made a rush at our N.W. wall of mealie bags, but after a short but desperate struggle were driven back with heavy loss into the bush" |
| from about 16:45 | main body lines the ledge and caves about 300-400 yd south, fires into the defenders' backs; others fill the garden, hollow road and bush to the north | [C79]: "had lined the ledge of rock and caves overlooking us about 400 yards to our south from where they kept up a constant fire" |
| 16:45-18:00 | repeated rushes along the north wall from the hospital to the end of the bush; "one side of the wall, while we held the other"; repulsed with the bayonet | [C80]: "Then, as if moved by a single impulse, they rose up in the bush as thick as possible rushing madly up to the wall ... seizing, where they could, the muzzles of our men's rifles, or their bayonets" |
| about 18:00 | withdrawal behind the biscuit boxes; the Zulus occupy the abandoned wall | [C79]: "about 6 p.m. were forced to retire behind the retrenchment of biscuit boxes"; [SM]: "Five of our men were here shot dead in a very short space of time, so at 6 p.m. the order was given"; [C80]: "the eneny [sic] immediately occupied the wall we had abandoned and used it as a breastwork to fire over" |
| 18:00-about 19:00 | hospital forced room by room, roof fired, patients passed out through a window and across the yard; mealie-bag redoubt built | [C79]: "The garrison of the hospital defended it room by room ... holding the doorway with the bayonet their own ammunition being expended"; [RE]: "The engagement continued more or less until about 7 o'clock p.m." |
| dusk to about 22:00 | kraal attacked, garrison driven from outer to middle to inner kraal wall; no massed charge after 21:00-22:00 | [C80]: "they did not actually charge up in a body to get over our wall after about 9 or 10 o'clock"; kraal "evacuated by 10:00 p.m." ([WP], not verified) |
| to about 24:00 | heavy fire from all sides | [C80]: "kept up a heavy fire from all sides until about 12 0'clock" |
| 00:00-04:00 | desultory fire, feints | [C80]: "This sort of thing went on until about 4 a.m." |
| dawn 23 Jan (sunrise 05:22) | Zulus gone "over the hill to the South West" | [C79] |
| about 07:00 | a large body reappears on the hills to the SW | [C79] |
| about 08:00 | Chelmsford's column in sight; the Zulus fall back | [C79] |

### 1.6 The quantities

| quantity | value (range) | source | quotation | grade |
|---|---|---|---|---|
| range of first fire | 500-600 yd (460-550 m) | [C80]; [RE] | "between five and six hundred yards"; "at 600 yards" | A |
| range of first hits claimed (marksman) | 350-450 yd | Trooper Lugg, as cited by [YNG], not verified | "the first man I fired at roll over at 350"; "the best shooting at 450 yards" | C |
| closest approach of the first rush on the south wall | 50 yd (46 m), then to cover at the cookhouse and ovens | [C79] | "to within 50 yards of the wall" | A |
| range of the Zulu fire from the terrace | 300-400 yd (270-370 m); Hook says 100 yd | [C79]; [C80]; [HK] | "about 400 yards to our south"; "about three or four hundred yards"; "only about a hundred yards away" | A (Chard); C (Hook) |
| effect of the terrace fire | "badly directed" but in reverse and costly; most Zulu bullets high | [C79]; [C80] | "though badly directed, took us completely in reverse, and was so heavy that we suffered very severely"; "most of the Zulu bullets went high" | A |
| fighting at the north wall | contact across the wall, bayonet, rifles seized | [C79]; [SM] | "soon held one side of the wall, while we held the other"; "they seized hold of the bayonets of our men and in two instances succeeded in wresting them off the rifles" | A |
| duration of the first line | about 16:30 to about 18:00 (75-100 min) | [C79]; [SM]; [HK] | "about 6 p.m."; Hook: "about six o'clock in the evening, nearly two hours after the opening shot" | A |
| British killed (whole action) | 15 killed + 2 died of wounds = 17 | [C79]; [COL]; [ROLL] | [C79]: "making a total killed of 17"; [COL]: "15 non-commissioned officers and men killed, and 12 wounded (of whom two died almost immediately)" | A |
| British wounded | 10-15 (Porter 1889: "17 killed and 10 wounded", as cited by [WP]; 12 incl. 2 who died, [COL]; "Dalton and 7 others severely wounded", [MAC]) | | | A/B |
| British losses by cause | of 15 dead 4 shot, 8 stabbed, 3 unknown; of 13 wounded 10 shot, 3 stabbed ([RUN]); "about 19 of the defenders were killed or wounded by bullets" ([PEE]); 5 of the 17 killed at the north wall by fire ([WP], citing Bourquin, not verified; [SM] "Five of our men were here shot dead") | [RUN]; [PEE]; [SM] | as given | C (A for the five at the wall) |
| British losses by place | north wall 5 shot dead before 18:00 ([SM]); hospital: "The only men actually killed in the hospital were three, excluding a Kaffir" ([RE]); others killed leaving the hospital (Hunter, Cole, Adams) and in the yard (Byrne "by a bullet through the head", [C80]) | [SM]; [RE]; [C80] | | A |
| Zulu dead | "about 350" ([C79]); "we buried 351 bodies" ([C80]); "About three hundred and fifty were subsequently buried by us" ([SM]); "about 400 bodies were found round the post" ([NFO] p. 49); "375" (Clarke's diary, as cited by [WP]); "400-500" ([MAC]); 600 (Shepstone's Zulu estimate, accepted by Laband 1992 p. 108, as cited by [WP]); "500 wounded" (Crealock, as cited by [WP]) | | | A (351); B-D above |
| wounded Zulus killed after | yes; "it is possible that all the Zulu wounded were put to death" (Lock and Quantrill, as cited by [WP]) | | | C |
| prisoners | none taken by the Zulu; no defender surrendered | [C79] | | A |
| rounds fired | not counted in any A source; "each active man fired about 200 rounds, a total of 20 000 cartridges" ([MAC], an estimate); "reserve stock of 20 000 rounds ... almost 29000 rounds were fired" ([RUN], adding 70 per man); "out of a store of some 20,000 rounds only nine hundred were left" ([YNG]) | [MAC]; [RUN]; [YNG] | as given | C/D |
| ammunition left at dawn | pouches full plus 1.5 boxes; a box held 600 rounds ([SPB]: "a mule carries 2 boxes (1200 rds.) of M. H. ammunition"), so about 900 rounds in reserve | [C80] | "each man had a good supply of ammunition in his pouches, we had only about a box and a half left besides" | A |
| hospital defenders' ammunition | ran out | [C79]; [HK] | "their own ammunition being expended"; "held the other room ... for more than an hour, until they had not a cartridge left" | A/C |
| Zulu firearms | about 100 guns and 400 assegais picked up at dawn | [SM] | "about one hundred rifles and guns and some four hundred assegais" | A |
| British rate of fire at the rushes | "very rapid" | [C80] | "Our fire at the time of these rushes of the Zulus was very rapid" | A |
| rifle overheating, extraction jams | reported | [MAC] | "the barrels overheated and the cartridge cases frequently jammed" | C |
| fire vs bayonet share of Zulu dead | **no source gives it** | | | — |

### 1.7 What is disputed

- Garrison: 139 (NFO, Chard via Colenso) against 154-156 (Whybra, as cited); the difference is the
  roll of casuals, patients and civilians. Fit men about 100-120.
- Zulu strength: 3,000 (Chard 1879) to 4,000+ (Chard 1880, Hitch); regiments named differently
  (NFO "Tulwana and Qikazi"; others uThulwana, iNdlondlo, uDloko, iNdluyengwe).
- Time of first appearance: 16:30 (Chard, Smith, Hook) vs 15:30 (Reynolds).
- Terrace range: 300-400 yd (Chard) vs 100 yd (Hook, late).
- Rounds fired: 20,000 is an estimate (Machanik "it is estimated"); 29,000 is Rundgren's sum; neither
  is a count. Chard gives only what was left.
- Zulu dead: 351 buried (Chard, Smith) to about 400 (NFO), 375 (Clarke), 600 (Laband/Shepstone);
  and whether wounded were killed afterwards.
- Captured Martini-Henrys among the Zulu marksmen: Machanik says yes, Peers says "debated" and that
  the wound reports show no .45 wounds.
- Wall heights: Chard's plan "4' high" for the mealie walls; Hook "above four feet high" for the
  biscuit boxes (but Chard: only two boxes high at 16:30); garden wall "5'" on the plan, "one metre"
  in [CHA].

### 1.8 What this encounter tests

Existing: men on SRTM ground with OSM cover (the terrace, the bush, the garden); walls as outlines
(the two buildings, the kraals); rifles with ballistics and hit probability at 50-600 yd; suppression
and morale; contact between formed bodies (here an attacker that reaches the wall and fights across
it); culmination (halt at 50 yd, recoil into the bush, rally and rush again: Chard's "A brief interval
and the attack would be again made"); ammunition counts per man; sight and light (night lit by a
burning roof).
Needs, one line each:
- A barricade that is waist-to-chest high, fired over, and that both sides can hold at once (one side
  each); crossing it costs time under bayonet (sheet below).
- A retrenchment: an inner line and a commander's order to fall back to it (perimeter shrink).
- A building fought room by room with no internal doors, sick men inside, a roof that can be set alight.
- Fire into the defenders' backs from high ground (reverse fire defeats the barricade's cover).
- A burning building as a light source for the night fight (senses: light from fire).
- Spear-and-shield shock infantry as a contact side (iklwa reach 30-in. shaft vs rifle + bayonet "a
  reach of around six feet", [PEE]); thrown spears.
- Ammunition resupply inside the perimeter by the wounded and the chaplain (carriers).
- Captured weapons used by the attacker (Martini-Henrys from Isandlwana), if any.
- Data sheet homes: barricades and improvised cover (below); ammunition carried and reserve (docs/42
  ammunition sheet); Zulu weapons and musketry (a new sheet).

### 1.9 The proposed bands (in docs/panel/claims-next.toml)

Pack: a new pack "1879" standing on "1863": the British side (rifled, black-powder, single-shot
breech-loader, field works, ammunition by the man) is the nearest kin of 1863, while the Zulu charge
goes to the core contact rules either way.

| scenario | metric | lo-hi | grade |
|---|---|---|---|
| rorke-first-assaults | defender_holds | 0.7-1.0 | A |
| rorke-first-assaults | first_volley_m | 320-550 | A |
| rorke-first-assaults | first_rush_check_m (new) | 30-60 | A |
| rorke-first-assaults | outer_line_held_s (new) | 4500-7200 | A |
| rorke-first-assaults | hospital_lost_share (new) | 0.6-1.0 | A |
| rorke-first-assaults | defender_breaks | 0.0-0.1 | A |
| rorke-first-assaults | attacker_breaks | 0.0-0.3 | A |
| rorke-defence | defender_incapacitated | 22-35 | A |
| rorke-defence | attacker_killed (new) | 350-600 | A/C |
| rorke-defence | killed_ratio_attacker_per_defender (new) | 15-40 | A/C |
| rorke-defence | prisoners_taken | 0-0 | A |
| rorke-defence | defender_kw_share_bullet (new) | 0.4-0.75 | C |
| rorke-defence | defender_rounds_per_man | 100-260 | D |
| rorke-defence | rounds_per_hit | 15-80 | D |

## 2. Agincourt, 25 October 1415 (Julian; 3 November Gregorian): the French first division against the English centre

Research sub-agent of B3 (key agincourt), 2026-12-11. Written blind to the model (no runs, no panel
files). Medieval chronicles were read as page text on archive.org (Waurin in Hardy's English, the
Gesta in Latin, Monstrelet in Johnes's English, the Religieux de Saint-Denis in Latin and Bellaguet's
French, Le Fèvre in French). The modern books (Curry 2000/2005, Barker, Rogers 2008, Sumption 2015,
Strickland & Hardy) were **not reached**: their numbers below are "as cited by Wikipedia, not
verified". English renderings of the Latin are mine and marked (paraphrase).

### 2.1 Why this encounter, and the slice

A held-out test with no firearms. Men in plate who are hard to kill with missiles; ground that
tires and trips them; a field that narrows; a column so packed that only the front ranks can strike;
the dead and fallen piling into heaps the defenders climb. The simulator has met formed bodies
colliding (hoplites, Napoleonic lines). It has not met missiles against which most of the target is
proof, and it has not met men crushed by their own press.
**Slice:** one of the three points where the French first division struck the English line: the
King's own battle (the English centre) at its banners, about 150 m of front. That is the centre
men-at-arms, some 100 m of them four deep, plus about 25 m each side of them, the inner halves of the
archer "wedges" placed between the battles. Against them comes the third of the French dismounted
vanguard that made for the banners there. Time: from the French advance at bowshot (about 10:00-11:00
local) to the collapse of the first division, between half an hour (Religieux, literal Latin) and two
or three hours (Gesta). The mounted French wings, the second and third divisions, the baggage raid and
the killing of the prisoners are outside the slice.
**Why the centre (from the sources):** the Gesta has the French nobility "diviserunt se in tres
turmas, invadentes bellum nostrum in tribus locis ubi erant vexilla" (they split into three bodies,
attacking our battle at the three places where the banners were; paraphrase), and it says the heaps
rose "in tribus locis ubi erat fortitudo et acies vexillorum nostrorum" (at the three places where our
strength and the line of our banners stood; p. 55). So the heaps, the press and the man-at-arms combat
were all at the banners, and the King's banner was at the centre. The Gesta gives one battle under
York as the right wing and one under Camoys as the left, "et intermiscuisset cuneos sagittariorum
suorum cuilibet aciei" (and he mixed wedges of his archers into each battle; p. 50). Waurin puts the
archers on the wings of the whole line instead (see 2.7). A 150 m slice centred on the King's banner
holds the centre battle either way, plus whatever archers stood next to it.

### 2.2 Sources and grades

| key | source | reached? | grade |
|---|---|---|---|
| [Gesta] | *Henrici Quinti Angliae Regis Gesta*, ed. B. Williams (English Historical Society, 1850), Latin; the chaplain's eyewitness account (he was with the baggage, behind the line) https://archive.org/stream/henriciquintiang00bord/henriciquintiang00bord_djvu.txt | text (Latin, pp. 36, 42, 49-58) | A |
| [Gesta-TR] | Taylor & Roskell, *Gesta Henrici Quinti* (Oxford 1975), translation | not used (an archive.org copy exists but is a pirated upload; not relied on) | — |
| [Waurin] | Jean de Waurin, *A Collection of the Chronicles... of Great Britain*, vol. 2 (1399-1422), trans. W. & E. Hardy (Rolls Series, 1887); Waurin was in the French army ("I was in this assemblage on the French side") https://archive.org/stream/collectionofchro0000john_q2h4/collectionofchro0000john_q2h4_djvu.txt | text (English, pp. 202-225) | A (participant; written c. 1440s-60s and partly shared with Monstrelet and Le Fèvre) |
| [LeFèvre] | Jean Le Fèvre de Saint-Rémy, *Chronique*, ed. F. Morand, vol. 1 (SHF, 1876); Le Fèvre was with the English https://archive.org/stream/chroniquedejeanf01lefuoft/chroniquedejeanf01lefuoft_djvu.txt | text (French, pp. 237, 252-253) | A |
| [Monstrelet] | Enguerrand de Monstrelet, *Chronicles*, trans. T. Johnes, vol. 1 (London 1840), ch. 146-147 https://archive.org/stream/chroniclesengue17monsgoog/chroniclesengue17monsgoog_djvu.txt | text (English, pp. 336-344) | B (not present; contemporary; same source as Waurin) |
| [RSD] | *Chronique du Religieux de Saint-Denys*, ed. & trans. L. Bellaguet, vol. 5 (Paris 1844), book 36 ch. 8, Latin with French translation https://archive.org/stream/chroniquedurelig05dionuoft/chroniquedurelig05dionuoft_djvu.txt | text (pp. 558-563) | B (contemporary; not present; informants "vera relacione") |
| [Nicolas] | N. H. Nicolas, *History of the Battle of Agincourt* (1833) | downloaded, not used (time) | B/C |
| [Juvénal], [Livius], [Ps-Elmham] | Juvénal des Ursins; Titus Livius Foro-Juliensis; Pseudo-Elmham | **not reached** (Livius and Elmham only through Williams's notes to the Gesta, e.g. "Elmham and Livius make it one hundred", p. 55 n.) | — |
| [Curry00] [Curry05] | A. Curry, *The Battle of Agincourt: Sources and Interpretations* (2000); *Agincourt: A New History* (2005/2006) | **not reached**; as cited by [WP] | B |
| [Rogers08] | C. J. Rogers, "The Battle of Agincourt", in *The Hundred Years War (Part II)*, ed. Villalon & Kagay (2008) | **not reached**; as cited by [WP] | B |
| [Sumption15] | J. Sumption, *Cursed Kings* (2015) | **not reached**; as cited by [WP] | B |
| [Barker] | J. Barker, *Agincourt* (2005; cited ed. 2015) | **not reached**; as cited by [WP]; use with caution | C |
| [Mortimer] | I. Mortimer, *1415: Henry V's Year of Glory* (2009) | **not reached**; as cited by [WP] | C |
| [WP] | Wikipedia, "Battle of Agincourt", read 2026-12-11 https://en.wikipedia.org/wiki/Battle_of_Agincourt (index to the modern books only) | text (first 100k chars) | D as a source; its citations are "as cited" |
| [Williams] | A. Williams, "What can scientific analysis tell us about the effectiveness of medieval arms and armour?", *Wratislavia Antiqua*, pp. 170-172 https://wratislavia.antiqua.uwr.edu.pl/wp-content/uploads/sites/573/2025/02/10-What-can-scientific-analysis-tell-us-about-the-effectiveness-of-medieval-arms-and-armour.pdf | text | B |
| [Williams03] | A. Williams, *The Knight and the Blast Furnace* (2003) | **not reached** (its test results only as [Williams] reports them) | B |
| [Jones92] | P. N. Jones, "The metallography and relative effectiveness of arrowheads and armor during the Middle Ages", *Materials Characterization* 29 (1992) 111-117 | **not reached** (bibliographic record only, Smithsonian MCI) | B |
| [Askew11] | G. N. Askew, F. Formenti, A. E. Minetti, "Limitations imposed by wearing armour on Medieval soldiers' locomotor performance", *Proc. R. Soc. B* (2011), doi:10.1098/rspb.2011.0816 | press release only (ScienceDaily 19 July 2011) | B (paper) / C (release) |
| [Tod] | Tod's Workshop / J. Todeschini, "Arrows v Armour" (2017 film and blog) https://todsworkshop.com/blogs/blog/arrows-v-s-armour-agincourt-myth-busting | **not reached** (403); a search summary only | C |
| [C&H04] | R. R. Clements & R. L. Hughes, "Mathematical modelling of a mediaeval battle: the Battle of Agincourt, 1415", *Mathematics and Computers in Simulation* 64 (2004) | as cited (medievalists.net summary in a search result); not read | B |
| [Suth05] | T. Sutherland, "The Battle of Agincourt: an alternative location?", *Journal of Conflict Archaeology* 1 (2005) | as cited (search result): the 2002 survey of the traditional field found it "archaeologically sterile" | B |
| [S&H05] | M. Strickland & R. Hardy, *The Great Warbow* (2005) | **not reached** | B |
| [OSM] | OpenStreetMap (Nominatim, Overpass), retrieved 2026-12-11 | data | B for present-day features |

### 2.3 The ground

| point | WGS84 lat, lon | how fixed | likely error (m) |
|---|---|---|---|
| Azincourt village (place node) | 50.46329, 2.12845 | OSM node 287440092 | 100 (village centre) |
| Centre Azincourt 1415 (the museum, formerly Centre Historique Médiéval), centroid | 50.46317, 2.12729 | OSM way 1482312407 (tourism=museum) | 20 |
| Site of the old Azincourt castle | 50.46190, 2.13157 | OSM node 13644722312 (historic=archaeological_site) | 30 |
| Calvaire de la Gacogne: a wayside cross tagged war_memorial, in a small copse (OSM wood way 741344870 around it) | 50.46519, 2.14057 | OSM node 6940284257 | 10 for the cross; whether this is the calvary over the French grave pits is **not verified** (no register reached). No "Calvaire des Anglais" was found in OSM or any source reached. |
| Stèle "A ceux qui n'ont pas de tombe / Azincourt 1415 2015" | 50.46297, 2.13979 | OSM node 13395893022 | 10 |
| Stèle to Le Gallois de Fougières ("Ici est tombé le 25 octobre 1415...") | 50.46299, 2.13986 | OSM node 13395893023 | 10 (the spot is tradition) |
| Le Monument d'Azincourt (1963 memorial), with the observation tower and viewpoint | 50.45409, 2.15128 | OSM node 3203213164; tower way 1059774958 | 10 |
| Tramecourt village / château | 50.46351, 2.15058 / 50.46232, 2.15268 | OSM node 1709293972; castle way 245981672 | 50 |
| Tramecourt wood, south-west corner (today) | 50.46450, 2.14558 | OSM way 42196749 (natural=wood; spans 50.4645-50.4778 N, 2.1436-2.1521 E) | 15 |
| Maisoncelle (the English camp on the night of 24/25 Oct) | 50.44730, 2.14242 | OSM node 1709293730 | 150 (village centre; the camp's extent is unknown) |

**Distances (computed here, flat-earth ±5 m):** Maisoncelle to the Calvaire 1,983 m at 356° (true);
Maisoncelle to the 2015 stèle 1,743 m at 354°; the Monument d'Azincourt to the stèle 1,276 m at
320°. So the field's axis runs about N-S: the French to the north (towards Ruisseauville), the English
to the south (from Maisoncelle).
**Width between the woods:** across the traditional French line (about 50.462-50.465 N), today's open
ground runs from the Azincourt castle site to the SW corner of Tramecourt wood, **1,034 m** at 074°;
from the easternmost Azincourt copse (OSM way 826253904) to Tramecourt wood, **785 m**. So the modern
narrowest gap is **about 0.8-1.05 km**. [WP] uses "a 750-yard (690 m) part of the defile" (no
citation). Waurin and Le Fèvre say the French were "between two small thickets" ("entre deux petis
bois"), which suggests the 1415 woods were *not* great forests. Larger woods in 1415 are commonly
asserted (Curry, as cited) but **not verified**. No LIDAR study of the woods' 1415 edges was found.
Sutherland (as cited) found the traditional field "archaeologically sterile" (2002) and proposed an
alternative site; later trenches (2007, 2013) gave nothing (as cited, a Wikipedia talk page, not
verified). Check the Cassini map (c. 1750) and the IGN 1950 photographs at remonterletemps.ign.fr for
the woods' older edges. **Not done.**
**Window to cut:** 1,400 m (E-W) by 2,200 m (N-S), centred 50.4570 N, 2.1410 E, axis 355°. That holds
both woods' edges, Azincourt, Tramecourt and Maisoncelle. The slice itself is about 150 m by 600 m,
centred on the English centre, about 50.4555-50.4580 N, 2.1410 E. The English line's exact position
is not fixed by any source reached: put it about 700-1,000 m south of the D104 Azincourt-Tramecourt
road, i.e. somewhat north of the 1963 monument (grade D).
**What the map must show:** open, gently rolling arable land (loess plateau, about 120-130 m a.s.l.:
check on SRTM), freshly ploughed and sown with winter wheat ("a fine field of young corn" [Waurin
p. 202]; "recenter cultro et vomere culto" (newly worked with coulter and ploughshare) [RSD p. 558]).
Waterlogged mud: "ultra cavillas pedum per lutum" (above the ankles in mud) [RSD p. 558]. Hedged
closes at Maisoncelle ("clausuris" [Gesta p. 50]). The two woods' edges. The castle of Azincourt and
the two villages, as walls. **Remove:** the D104 and D71 roads, the modern copses (check against older
maps), the memorials, the museum, the car parks, the 2015 stèles and the observation tower.
**Light (computed here):** low-precision solar formulae (Meeus-style), Julian date 25 Oct 1415 = JD
2238183.5 (equivalent proleptic Gregorian 3 Nov), 50.46 N, 2.14 E. Nautical dawn 05:32 UT; civil dawn
06:11 UT; **sunrise 06:45 UT (06:53 local mean time)**; transit 11:35 UT, the sun at 24.6°; sunset
16:26 UT (16:34 LMT); civil dusk 17:01 UT. Solar altitude at 09, 10 and 11 LMT: 15°, 21° and 24°;
azimuth 139°, 153° and 168°. **So the French, advancing south, faced a low sun (about 20-24° high,
SSE) during the advance.** Moon: elongation about 267°, a waning moon about 45% lit (last quarter;
±1 day). Error about ±2 min for the sun. Weather: rain in the night ("it rained" [Waurin p. 209];
"prodiga inundacione pluviarum" (a lavish flood of rain) [RSD p. 558]); evening rain again after the
battle ("seeing that it rained and evening was drawing on" [Waurin p. 215]).

### 2.4 Forces by sub-unit

| side | sub-unit | men (range if disputed) | weapons and counts | ammunition | state | source |
|---|---|---|---|---|---|---|
| English (whole) | army | 6,000 (Gesta, "sex millia"; Barker/Rogers/Sumption as cited: ~900-1,000 men-at-arms and 5,000 archers) to 8,700-9,000 (Curry, from the pay records, as cited) | longbow; men-at-arms in plate, on foot | — | hungry ("victualium penuria" [Gesta p. 54]; some had "not tasted bread for eight days" [Waurin p. 217]), sick (dysentery after Harfleur), marched about 17 days | Gesta p. 36: "nongentas lanceas et quinque millia sagittariorum" (900 lances and 5,000 archers, at the departure from Harfleur); Gesta p. 57: "nostra paucitas sex millia virorum pugnantium non excessit" |
| English | the King's battle (centre), in the slice | men-at-arms: 300-500 (a third of 900-1,500), 4 deep ("four deep" is from [WP], uncited: **not verified**) on about 75-125 m | lance (shortened?), poleaxe, sword; plate armour; the King's banners | — | as above | derived here (D) |
| English | archers next to the centre, in the slice | 400-700 (the inner halves of two "wedges") | longbow; stakes 6 ft, sharpened both ends; hatchets, swords, mauls ("clavam plumbeam", leaden maces [RSD p. 562]) | "sagittae consumptae" (the arrows were used up [Gesta p. 53]); per archer: 60-72 (two or three sheaves of 24; commonly cited, source **not reached**) | lightly equipped, "in their doublets... some barefooted" [Waurin p. 211] | Gesta p. 42 (stakes), p. 50 (cuneos) |
| French (whole) | army | 12,000 (Curry, as cited); 12,000-15,000 (Schnerb, as cited); 14,000 (Sumption, as cited, after the Religieux); about 24,000 counting the valets (Rogers, as cited). The chroniclers: "at least fifty thousand" (Waurin p. 204); "plus quam LX millia" (Gesta p. 57); "one hundred and fifty thousand" (Monstrelet, Johnes p. 339) | — | — | a night in the rain on wet plough; "hunger and want of sleep" [Waurin p. 210] | |
| French | first division (vanguard), dismounted men-at-arms | **5,000** ("près de cinq mille hommes" / "ex quinque fere milibus" [RSD p. 561-562]) to **8,000** ("eight thousand knights and esquires" [Waurin p. 205]; "about eight thousand helmets" [Monstrelet p. 340]); Rogers/Sumption/Mortimer: about 10,000 men-at-arms in the whole army (as cited) | lances cut down ("every one should shorten his lance" [Waurin p. 210]), axes, swords; "long coats of steel reaching to the knees or lower... leg harness... plate armour... hooded helmets" (bascinets) [Waurin p. 210] | — | tired, wet, hungry; marched in mud "ultra cavillas" | |
| French | the vanguard's archers and crossbowmen | 4,000 archers + 1,500 crossbowmen [Waurin p. 205] | — | — | "they would not let them shoot, for the plain was so narrow" [Waurin p. 210]; the crossbows "after a first, too hasty, shot, in which they harmed very few, withdrew" (paraphrase of Gesta p. 52) | |
| French | in the slice | about 1,700-2,700 men-at-arms (a third of 5,000-8,000), striking on about 100-150 m | as above | — | as above | derived here (D) |
| French | mounted wings (outside the slice) | 800 to 1,000 under Clugnet de Brabant (Waurin; RSD "mille electos") + 600 to 1,500 under Vendôme (Waurin/Monstrelet) | lance, horse | — | — | of Clugnet's 800, "there were but six score left" at contact [Waurin p. 212]; "seven score" [Monstrelet p. 342] |

### 2.5 The sequence with times

| time (local) | event | source with quotation |
|---|---|---|
| night 24/25 | French in the field between Azincourt and Tramecourt, in the rain; ground broken by the horses | "the pages, grooms, and others, in leading about the horses, had broken up the ground, which was so soft that the horses could with difficulty step out of the soil" [Waurin p. 209]; "en pourmenant leurs chevaulx, avoient tout desrompu la place qui estoit molle" [LeFèvre p. 252] |
| dawn (about 06:10-06:55) | both sides form up; the English after Lauds and Mass, near their quarters | "Gallici, surgente aurora, se constituerunt in aciebus" (the French, at daybreak, formed in battles) [Gesta p. 49]; the King asks the time: "Prime" (MS Cott. Claud. A viii, in Williams's note, p. 49) |
| to 09:00-10:00 | French wait, seated by companies | "In this state they remained until between nine and ten o'clock in the morning" [Monstrelet p. 340]; "till nine or ten oclock" [Waurin p. 206] |
| about 09:00-10:00 (?) | parley fails; stakes set; the English advance "in very fine order", halting to shout and take breath, to within bowshot; the archers open | "Inter horam diei nonam et decimam" (between the ninth and tenth hour) the mounted wings were sent against the archers "jam emissos" (already shooting) [RSD p. 560]; "they marched dashingly towards them... and again raised a loud cry as they stopped to take breath. Then the English archers... saw that they were near enough, and began to send their arrows" [Waurin p. 211] |
| soon after | the mounted wings fail; the horses, maddened by the arrows, bolt back into the vanguard | "their horses had been so wounded by the arrows that the men could no longer manage them" [Waurin p. 212]; RSD p. 560: they fled "as though from lightning" |
| then | the vanguard advances on foot, heads down against the arrows, losing men before contact | "the French began to hold down their heads... for the impetuosity of the English arrows... Thus they went forward a little, then made a little retreat, but before they could come to close quarters, many of the French were disabled and wounded by the arrows" [Waurin p. 211] |
| contact | the vanguard splits into three columns onto the banners; the English are driven back about a lance's length, then regain the ground | "in prima mixtione lancearum tam feroci impetu grassati sunt nostros, quod eos fere ad longitudinem lanceae retrocedere compulerunt" (at the first clash of lances they fell on ours with such fury that they forced them back almost a lance's length) [Gesta p. 53] |
| melee | only the front ranks can strike; the archers shoot into the flanks, then go in with axes, stakes and swords | "so closely pressed one against another that none of them could lift their arms to strike their enemies, except some that were in front" [Waurin p. 211]; "ceux qui étaient au troisième rang pouvaient à peine se servir de leurs épées" (the third rank could barely use their swords) [RSD p. 563]; "cum sagittae consumptae fuerant, arreptis securibus, palis, gladiis..." [Gesta p. 53] |
| heaps | the front ranks fall and the press behind falls on them; the English climb the heaps | "tanta erat indisciplinata violentia et pressura posterioris multitudinis, quod vivi super mortuos caderent... tanta crevit congeries occisorum... quod nostrates ascenderunt ipsas congeries, quae creverant ultra altitudinem longitudinis hominis" (the press from behind was such that the living fell on the dead... the heaps grew higher than a man's height, and ours climbed them) [Gesta p. 55] |
| +0.5 h to +3 h | the first division is pierced and crushed; the second is engaged | "post duas vel tres horas perforata et contrita erat vis illa anterior" (after two or three hours that front force was pierced and crushed) [Gesta p. 55]; "ultra diei horam dimidiam... acriter dimicatum" (it was fought fiercely for more than half an hour of the day) [RSD p. 560]. Bellaguet translates this as "jusqu'au milieu du jour" (until midday), p. 561. |
| later (outside the slice) | the alarm at the rear and the killing of the prisoners; the battle ends; the English stay on the field "more than four hours" and leave in the rain towards evening | [Waurin pp. 213-215]; [Gesta pp. 55-56] |

### 2.6 The quantities

| quantity | value (range) | source | quotation | grade |
|---|---|---|---|---|
| stakes | one per archer, 6 ft, sharpened both ends, set to slope towards the enemy at more than a man's mid-height; set before the archers and staggered behind | Gesta p. 42 | "unum palum vel baculum quadratum seu rotundum, sex pedum longitudinis... acutum in utroque fine... ad altitudinem plusquam medii hominis à terra" | A |
| stakes' hold | poor in soft ground | Waurin p. 212 | "who had their stakes fixed in front of them, but these had little hold in such soft ground" | A |
| English at Harfleur departure | 900 lances + 5,000 archers | Gesta p. 36 | "nongentas lanceas et quinque millia sagittariorum" | A |
| | 2,000 men-at-arms + about 13,000 archers | Monstrelet p. 336-337 | "two thousand men-at-arms and about thirteen thousand archers" | B (too high) |
| English at the battle | 6,000 (Gesta); 8,700-9,000 (Curry, as cited); "about ten thousand good fighting men" (Waurin p. 203) | Gesta p. 57; Waurin p. 203 | "nostra paucitas sex millia virorum pugnantium non excessit" | A/B |
| English archers on the field | 5,000 (Gesta, Rogers, Sumption as cited); 7,000 (Curry, as cited; [WP] "approximately 1,500 men-at-arms and 7,000 longbowmen", uncited) | | | B |
| English line depth | 4 deep | [WP], uncited | "placed shoulder to shoulder four deep" | D (not verified) |
| French vanguard (dismounted) | 5,000 (RSD) to 8,000 (Waurin, Monstrelet) | RSD p. 561; Waurin p. 205 | "Leur avant-garde, qui se composait de près de cinq mille hommes, se trouva d'abord si serrée..." | A/B |
| French front ranks able to strike | the first 2 (the 3rd barely) | RSD p. 563 | "ceux qui étaient au troisième rang pouvaient à peine se servir de leurs épées" | B |
| the English recoil at the first clash | about a lance's length (shortened lance: guess 2-4 m) | Gesta p. 53 | "fere ad longitudinem lanceae retrocedere compulerunt" | A |
| heap height | more than a man's height (> about 1.7 m) at the three banner points | Gesta p. 55 | "ultra altitudinem longitudinis hominis" | A (an eyewitness from behind the line) |
| mud | above the ankles (not "to the knees": [WP]'s gloss is not what the Religieux's Latin says) | RSD p. 558 | "ultra cavillas pedum per lutum deambulando"; Bellaguet "jusqu'aux chevilles" | B |
| armour's load on locomotion | more than double the energy cost of walking or running, in armour of 30-50 kg ("typically weighing 30-50kg", press release); Askew's estimate of at least ×4 with mud is as cited (Scientific American), not verified | [Askew11] via ScienceDaily | "would have been using more than twice the amount of energy" | B/C |
| duration at the line, first division | 0.5 h ("ultra horam dimidiam") to 2-3 h ("post duas vel tres horas") | RSD p. 560; Gesta p. 55 | see 2.5 | A/B |
| the French dead (all) | Gesta: 3 dukes, 5 counts, 90+ barons and bannerets, "plusquam mille quingenti milites" (1,500+ knights) "et inter quatuor et quinque millia nobilium aliorum" (and 4,000-5,000 other gentlemen), i.e. about 5,600-6,600; Waurin p. 224: "The number of the slain was ten thousand; of whom it is hoped that about sixteen hundred were varlets", with "six score banners"; Curry/Sumption (as cited): about 6,000 | Gesta pp. 57-58; Waurin p. 224 | quoted | A/B |
| French prisoners | "at least sixteen hundred, all men of note" (Waurin p. 224); 700-2,200 (Barker, as cited) | | | A/C |
| English dead | Gesta p. 58: "non reperiebantur caesae in campo ultra novem vel decem personae" (no more than 9 or 10 found slain) besides York, Suffolk and two new knights; Elmham/Livius 100 (Williams's note p. 55); 112 at least (Barker, as cited); 600 (Monstrelet as cited by Curry, as cited); "about sixteen hundred men of all ranks" (Waurin p. 214; Monstrelet p. 343) | | | A (but partisan both ways) |
| the French cavalry wing that reached the archers | 120-140 of 800 | Waurin p. 212 ("six score"); Monstrelet p. 342 ("seven score") | | A/B |
| arrow energy | 70 J (50 g field arrow at 53 m/s) and 83 J (90 g broadhead at 43 m/s), from an 80 lb yew bow; "archers with powerful bows were able to shoot arrows... delivering as much as 200 J initially" | Williams p. 170 (after McEwen, Bergman et al. 1988) | quoted | B |
| plate defeat | 55 J to defeat 1 mm of mild steel, 110 J for 1.5 mm, 175 J for 2 mm (flat plate, struck normally); against medium-carbon steel "an arrowhead with 100 J behind it would only penetrate by 9 mm... this means that the plate protected the wearer"; breastplates 1.5-3 mm; limbs thinner | Williams p. 171 | quoted | B |
| arrows against breastplate vs face and limbs | a good breastplate is proof at all ranges; the limbs (thinner plate), the visor slits, the armpits, the mail and the horses are not. Rogers: arrows could "penetrate the thinner armour on the limbs even at 220 yards (200 m)" (as cited by [WP], not verified). Tod 2017: hits on the hips and thighs did the damage; the visor and arms were hard to penetrate (forum summaries, not verified). The Gesta: the French split into columns "vel timore telorum, quorum adversitas eos reptabat per latera et umbracula cassidum" (for fear of the missiles, which got at them through the sides and the visors of their helmets) [Gesta p. 53] | | | A (Gesta) / B-C |
| archers' rate | 10-12 a minute (commonly cited; source **not reached**) | — | — | D |
| first fire | "within bowshot": the English halted at extreme range, about 300 yd (Mortimer, as cited); Rogers: a bowshot apart (as cited) | [WP] | — | C |

### 2.7 What is disputed

- **Numbers.** English: 6,000 (Gesta; Barker, Rogers, Sumption as cited: 900-1,000 men-at-arms + 5,000
  archers) against 8,700-9,000 (Curry, from the pay records, as cited). French: 12,000 (Curry);
  12,000-15,000 (Schnerb); 14,000 (Sumption); about 24,000 with valets (Rogers; the brief's "20,000+");
  the chroniclers 50,000-150,000. Ratio: 4:3 (Curry) to 4:1 or more (Barker, Rogers). The slice
  avoids most of this: what it needs is the vanguard (5,000-8,000) and the centre battle.
- **Where the archers stood.** The Gesta has "cuneos sagittariorum" mixed into each battle (wedges
  between the battles: Burne's reading). Waurin, Monstrelet and Le Fèvre put them on the wings of the
  whole army ("At each side of the men-at-arms were the archers"; Erpingham "to place his archers in
  front in two wings"). Monstrelet: "placed the archers in front, and the men-at-arms behind them".
  Sumption (as cited): "likely" on either flank. The slice takes the centre battle with a strip of
  archers on each side. If the wings-only reading is right, set those strips to zero; the heaps and
  the press stand either way.
- **The 200 archers at Tramecourt** (Monstrelet yes; Waurin "there was nothing of this", on the word of
  an Englishman who was there). Outside the slice.
- **How long.** Half an hour (RSD literal) to 2-3 hours (Gesta) for the first division; the brief's
  30-60 min sits at the short end.
- **What killed the French.** Arrows (Monstrelet: "numbers of the French were slain and severely
  wounded by the English bowmen" before the attack) or the press, mud, fatigue and the melee (the
  Gesta's heaps; Waurin's "kept them as if immovable"; Askew 2011; Clements & Hughes 2004 on the
  crowd). The armour papers say arrows rarely went through good plate, so the arrows' work was mostly
  wounds to the limbs and face, horses maddened, and the column made to bunch and stoop.
- **The site itself** (Sutherland 2005: perhaps further west; no finds on the traditional field).
- **English dead:** 13+ (Gesta) to 1,600 (Waurin): a factor of 100.

### 2.8 What this encounter tests

Existing mechanisms: men on real SRTM ground with OSM cover; formed bodies in contact (hoplite push,
Napoleonic lines); culmination, halt, recoil; suppression and morale; missiles with a probability of
hit; obstacles (the stakes as an obstacle line); light (a low sun in the French eyes). Needs that do
not exist (one line each, with the data sheet that should hold the numbers):
- **Archery as a weapon class:** bow, draw weight, arrow mass, energy with range, plunging fire over
  friends; arrows carried and resupplied. Sheet: the bow sheet (being written by another agent).
- **Armour as coverage by body region**, and a missile's energy against plate, mail and padding by
  thickness and material, with glancing hits (Williams's 55/110/175 J for 1/1.5/2 mm mild steel;
  harder steel proof at 100 J). Sheet: an armour-protection sheet.
- **Missile fear without wounds:** men stooping and closing up under arrows they are proof against
  (Waurin "hold down their heads"; Gesta: the split into three columns "for fear of the missiles").
  This is suppression for armoured men; check that it is allowed when the hit probability is low.
- **Mud as ground state** (fresh plough, waterlogged; above the ankles): speed and fatigue per step,
  falls, a fallen armoured man's chance of rising. Sheet: a ground-trafficability sheet (loess, wet
  plough).
- **Fatigue from armour load** (Askew: more than twice the energy cost) feeding the contact rules.
- **The press: depth-limited fighting** (only rank 1-2 strike; RSD's third rank barely) with pressure
  from behind; **crush deaths and heaps** (fallen bodies as an obstacle that grows and can be climbed:
  "higher than a man"). Contact today is built on hoplite othismos; it needs the crowd-density limit
  (Clements & Hughes 2004). Sheet: a crowd/press sheet.
- **A narrowing field funnelling a column** (route and frontage set by the woods' edges): this exists
  in routing; check that a formed body compresses instead of overlapping.
- **Stakes** as a horse obstacle that soft ground weakens (Waurin: "little hold"); horses bolting back
  through their own foot. Outside the slice, but the obstacle data belongs in the fortifications sheet.
- **Archers leaving their bows to fight hand to hand** once the arrows are gone (a weapon switch on
  ammunition out). Exists for firearms? Check.
- **Taking prisoners from the heaps** (separating the living from the dead) rather than surrender by
  formed units.
- **Map:** no new features beyond crops/plough state, the copses, and the absence of modern roads.

### 2.9 Proposed bands

Pack: a new pack **"1415"** standing on **"classical"**. Why: the contact, push and press rules for
armoured men on foot in dense bodies are the classical (hoplite) ones; 1415 adds bows, plate and mud
on top of them, and shares nothing with the firearm packs.

| scenario | metric | range | grade | from |
|---|---|---|---|---|
| agincourt-centre | attacker_fails | 0.9-1.0 | A | all chroniclers: the vanguard never broke the line |
| agincourt-centre | defender_holds | 0.9-1.0 | A | Gesta p. 53: pushed back a lance's length, then "repulerunt hostes" |
| agincourt-centre | attacker_breaks | 0.8-1.0 | A | Gesta p. 55 "perforata et contrita"; Waurin p. 212 |
| agincourt-centre | attacker_break_s (new) | 1,800-10,800 s | B | RSD p. 560 (> half an hour) to Gesta p. 55 (2-3 h) |
| agincourt-centre | defender_recoil_m (new) | 1.5-4.5 m | C (text A; lance length estimated) | Gesta p. 53 "fere ad longitudinem lanceae" |
| agincourt-centre | heap_max_height_m (new) | 1.5-2.5 m | A | Gesta p. 55 "ultra altitudinem longitudinis hominis" |
| agincourt-centre | attacker_strikers_rank_max (new) | 2-3 | B | RSD p. 563, Waurin p. 211 |
| agincourt-centre | first_volley_m | 180-280 m | C | "within bowshot", about 300 yd (Mortimer as cited); Waurin p. 211 "near enough" |
| agincourt-centre | defender_rounds_per_man (archers) | 24-100 | D | Gesta p. 53 arrows "consumptae"; 60-72 carried (as cited) |
| agincourt-centre | attacker_kw_share | 0.35-0.85 | C | Gesta pp. 57-58 and Waurin p. 224 dead against 10,000-16,000 French men-at-arms on foot |
| agincourt-centre | defender_kw_share | 0.005-0.15 | C | English dead 13+ (Gesta) to 1,600 (Waurin), with wounded, out of 6,000-9,000; the centre bore the shock |
| agincourt-centre | attacker_defender_losses | 4-100 | C | French dead about 6,000-10,000 over English 112-1,600 (Barker as cited; Waurin) |
| agincourt-centre | attacker_prisoner_share | 0.03-0.3 | C | 700-2,200 prisoners (Barker as cited); 1,600 "of note" (Waurin p. 224), out of the engaged men-at-arms |

**Not reached / gaps:** the modern books (Curry, Rogers, Sumption, Barker, Strickland & Hardy): their
numbers are only as cited by Wikipedia. Jones 1992 and the Royal Armouries / Arms & Armour 2019 test
paper: not found (the search turned up no such 2019 Arms & Armour article). Tod 2017: blog blocked.
No study of the Agincourt soil itself was found: the "mud" is Askew 2011 (armour locomotion) plus the
Religieux's "above the ankles". The crowd model is Clements & Hughes 2004 (Keith Still's work is on
crowds generally, not on Agincourt). Juvénal des Ursins, Titus Livius and the Pseudo-Elmham were not
read. Old maps of the woods (Cassini, IGN 1950) were not checked. The "four deep" English line has no
source reached. The archers' rate of 10-12 a minute has no source reached.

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

## 4. The crossing of the Waal at Nijmegen, 20 September 1944

Research sub-agent `waal` for B3, 2026-12-11. Written blind to the model (no runs, no panel files).
**The weak point first.** The 504th's own papers were not reached as text: the regimental AAR and
unit journal, Kappel's 1947 Infantry School monograph on H Company (the Donovan Library host would
not resolve from here; warhistoryonline's copy returned 404/blocked), Cook's and Gavin's accounts,
Burriss (*Strike and Hold*), Megellas (*All the Way to Berlin*), Carter, Nordyke, Van Lunteren
(*The Battle of the Bridges*, 2014: the best modern small-unit study), Kershaw (German side) and the
307th Engineers' history (archive.org copies are lending-only, full text 401). What was reached as
text: MacDonald's official history ch. VIII (grade B, written from the combat interviews), three
magazine accounts that quote the participants (C), commemorative pages (C), OpenStreetMap. So the
crossing's numbers are B (MacDonald) and the dike fight's detail is C.

### 4.1 Why this encounter, and the slice

The held-out test: an **opposed daylight crossing of a wide, fast river in frail boats**, then an
assault across open flood meadow on a dike line. The simulator has met no water, no boats, no
current, no men who cannot fire while paddling, and no smoke screen torn by wind. Everything after
the landing (scattered boat-loads rallying into ad hoc groups, a frontal rush on a dike with
grenades, a moated fort) tests the existing small-unit mechanisms under total loss of organisation.

**Slice proposed: the first wave only, from launch (H-hour 15:00) to the dike road taken
(roughly 15:30-16:00; no source reached gives the time: D).** Forces: H and I Companies and the 3rd
Battalion command group of 3/504 PIR in 26 boats with C Company 307th Airborne Engineer Battalion
paddlers, against the north-bank defenders between the landing and the dike. Space: the south
bank by the power station to the dike road, about 1.0 km north-south by 1.5 km east-west. Why
here: after the dike, later waves (the rest of 3/504, then 1/504, six trips) arrive by time, the
fort and the railway bridge become separate fights, and from about 17:00 the Germans retreating
over the railway bridge from Nijmegen enter the slice (267 dead counted on that bridge alone). That
needs reinforcement on a timetable and a second scenario. A second slice (dike to the north ends of
the bridges, ~16:00-19:10) is listed in 4.7 as a later option.

### 4.2 Sources and grades

| key | source | reached? | grade |
|---|---|---|---|
| [MacD] | Charles B. MacDonald, *The Siegfried Line Campaign* (USA in WWII, OCMH 1963), ch. VIII "Nijmegen and the Groesbeek Hills", pp. 179-182. HyperWar text: https://www.ibiblio.org/hyperwar/USA/USA-E-Siegfried/USA-E-Siegfried-8.html (page = the `--N--` marker that follows the text) | text | B (official history, from combat interviews; fn 13: "Combat interviews on this operation are available in considerable detail") |
| [Lipp] | David H. Lippman, "3rd Battalion, 504th PIR crosses the Waal River at Nijmegen", Warfare History Network, https://warfarehistorynetwork.com/article/3rd-battalion-504th-pir-crosses-waal-river-nijmegen/ | text | C (quotes Holabird, Keep, Sims, Burriss, Megellas, Vandeleur; no notes) |
| [HN] | "When in doubt, lash out: the 82nd Airborne's crossing of the Waal River", HistoryNet / Military Times 2019, https://historynet.com/when-in-doubt-lash-out-the-82nd-airbornes-crossing-of-the-waal-river/ | text | C |
| [Kap] | Capt. Carl W. Kappel, "The Operations of Company H, 504th Parachute Infantry ... in the Invasion of Holland, 17-21 September 1944", Advanced Infantry Officers Course monograph, 1947 (Donovan Research Library) | **as cited only** (search-engine snippets of the warhistoryonline transcription; the page itself 404/blocked) | would be A/B; here D |
| [Army] | army.mil 2018, "All American engineers honor valor, sacrifice of WWII Waal River crossing", https://www.army.mil/article/212170/ ; Fort Bragg 307th memorial plaque (docsouth.unc.edu/commland/monument/390) | as cited only (search snippets) | C |
| [Def] | Ministerie van Defensie, "Voor een soldaat is geen brug te ver", 20-9-2024, https://www.defensie.nl/actueel/nieuws/2024/09/20/voor-een-soldaat-is-geen-brug-te-ver | as cited only | C |
| [WP] | Wikipedia, "Battle of Nijmegen" (index to Saunders, Van Lunteren, Spanjaard) | text, via a summarising tool | C/D: "as cited" |
| [Burr] [Meg] [Cart] [Nord] [VL] [Kersh] [Ryan] | Burriss *Strike and Hold* (2000); Megellas *All the Way to Berlin* (2003); Carter *Those Devils in Baggy Pants* (1951); Nordyke *All American, All the Way* (2005); Van Lunteren *The Battle of the Bridges* (2014); Kershaw *It Never Snows in September* (1990); Ryan *A Bridge Too Far* (1974) | **not reached** (archive.org lending copies, full text 401); Burriss and Megellas only through [Lipp]'s quotations | — |
| [AAR] | 504th PIR AAR and unit journal, 82nd Abn Div Market report (NARA RG 407; CARL) | **not reached** | — |
| [OSM] | OpenStreetMap (Nominatim, Overpass, API 0.6), retrieved 2026-12-11 | data | B for present-day features |
| [Boeve] | R. Boeve, "En weer verandert Lent", Geografie (on the Ruimte voor de Waal dike relocation) https://geografie.nl/sites/default/files/paragraph/attachment/file/Boeve%20-%20En%20weer%20verandert%20Lent.pdf | text (pdftotext) | C |
| [Sun] | NOAA solar algorithm computed here for 51.858 N 5.845 E, 20-9-1944 | computed | A (astronomy), time-zone caveat below |

### 4.3 The ground

| point | WGS84 lat, lon | how fixed | likely error (m) |
|---|---|---|---|
| Launch area, south bank (east of the Maas-Waal Canal mouth, by the power station) | 51.85611, 5.84008 | south end of the "De Oversteek" bridge, OSM way 845533364; the modern bridge (2013) was sited at the crossing and the Sunset March starts there; [MacD] p.179: "from a point near a power plant a mile northwest of the Nijmegen railway bridge"; [WP]: near the old Gelderland power plant | 200 (the launch was a front of 26 boats, perhaps 200-300 m wide) |
| South water edge on the crossing line (today) | 51.85645, 5.84150 | OSM river multipolygon rel. 1163441, cut along 5.8415 E | 20 (but see water level) |
| North water edge on the crossing line (today) | 51.86036, 5.84150 | same polygon | 20 |
| The 1944 PGEM power station (Cook's observation post, "ninth floor" [Lipp]) | not fixed: somewhere about 51.854-51.857, 5.833-5.840 | the later Centrale Gelderland site (OSM rel. 14972947, now a solar park, 51.8567, 5.8342) is near but is a post-war plant: **do not use its buildings** | 300 |
| Waal crossing memorial (1984), north bank: "U.S. 82ND AIRB. DIV. WAALCROSSING 20 SEPT. 1944 ... HIER VOND PLAATS OP 20-9-1944 DE HELDHAFTIGE OVERSTEEK VAN DE WAAL" | 51.86368, 5.84713 | OSM node 2824860335 (historic=memorial, inscription as quoted from the OSM tag); 307th memorial stone "WAALCROSSING BRIDGEHEAD • KILLED IN ACTION • DIED OF WOUNDS" beside it, OSM node 13866918204 | 50 for the stone; **unknown whether it stood here in 1984 or was moved during the dike relocation of 2013-2016** |
| Landing zone, north bank | about 51.8600-51.8605, 5.838-5.848 | no source reached fixes it; opposite the launch, set downstream (west) by the current [MacD p.180: "could do little but point the boats toward the far shore and pray that the current would carry them across"] | 300 |
| Fort Hof van Holland | 51.86208, 5.85216 (centre; outline 51.8611-51.8631 N, 5.8504-5.8539 E) | OSM way 609411108, "Fort Beneden Lent", historic=fort, moated; identified by position: the only fort west of the railway on the north bank; "Hof van Holland" is the name of the surrounding district (OSM address). Identification grade C | 50 if the identification holds |
| Railway bridge, north end of the river span | 51.85692, 5.85903 | OSM way 572436049 "Spoorbrug Nijmegen" (north extremity) | 50 |
| Railway bridge, north foot / Dutch casemate | 51.85809, 5.85966 | OSM way 354337202 "Brugkazemat Lent Zuid" (1936) | 30 |
| Road (Waal) bridge north end, Lent casemate | 51.85659, 5.87335 | OSM way 693475377 "Brugkazemat Lent Oost" | 50 |

Distances computed here (flat earth, ±5 %): launch to north water edge 483 m at 012°; water edge
to water edge on 5.8415 E **435 m** (today's OSM polygon, which includes the groyne fields); launch
to the 1984 memorial 971 m at 030°; launch to the fort 1,063 m; fort to the railway bridge north end
743 m at 141°; launch to the railway bridge north end 1,305 m at 086°.

**River width, disputed:** [MacD p.179] "the 400-yard width of the Waal" (366 m); [Lipp] "400
yards"; Military Times/army.mil 2018 "250 yards" (as cited, not verified); OSM today 435 m bank to
bank. In September at low water the groyne fields dry out and the open water is narrower (300-350 m
between groyne heads: D, estimate from the OSM groynes, not measured); the open sand and mud on
both sides lengthen the dash. [MacD p.180]: "Because the water close to the south bank was
shallow, the paratroopers had to wade far into the stream."

**Meadow and dike, disputed and modern-altered:** [MacD p.180]: "a diked road about 800 yards from
the water's edge" (730 m). Present-day OSM puts the memorial 535 m and the fort 757 m from the water
edge on the crossing line (but the fort only ~250-300 m from the nearest bank). **The 1944 dike no
longer exists in place**: the Ruimte voor de Waal project (2013-2016) removed the old Waal dike at
Lent, built a new one further north and dug a secondary channel between: [Boeve]: "ligt er een
nevengeul achter de huidige Waalbandijk, ontstaat er een eiland tussen rivier en nieuwe geul, en is
de dijk enkele honderden meters 'landinwaarts' verschoven"; a Nijmegen zoning plan gives 350 m (as
cited by a search engine, not verified). OSM rel. 10364978 (the secondary channel, 51.8627-51.8641
on 5.8415 E) is modern: **remove it and restore the old dike from a pre-2013 source** (Kadaster
TOP25/TOP10 of c. 2005, AHN1/AHN2 elevation flown before 2013, or RAF air photographs of 1944).
Meadow width therefore 250-730 m depending on where one measures and which source: **an open item;
do not cut the map from today's OSM north of the river**. Dike height: not given by any source reached.
[Lipp] calls the railway embankment "15-foot-high" (4.6 m). Old Waal dikes here stood about 4-6 m
above the floodplain (D, estimate); fix it from AHN before 2013.

**Window to cut:** 2.4 km E-W x 1.6 km N-S, centre about 51.8590 N, 5.8500 E, axis 015° (launch to
dike), extended east to 5.875 E if the bridge slice is wanted. The map must show: the river as
deep water with a current (the format has no water today), the shallow south-bank margin
(wadeable), the groynes, the open flood meadow (grass, hedgeless, a few willows/orchards; [Lipp]
"open field"), the dike road and its embankment, the railway embankment, the moated fort with its
causeway ([MacD p.181] "swam underwater to get across a moat ... a narrow causeway"), the houses of
Veur-Lent on the dike, the bridges. Modern and to be removed: the Oversteek bridge (2013) and the
Gen. James Gavinsingel, the secondary channel and island, the new dike, the new district Hof van
Holland / Woenderskamp, the post-war Centrale Gelderland, the solar and wind parks.

**Light (computed, [Sun]):** sunrise 05:19 UTC, sunset 17:40 UTC, civil dusk 18:14 UTC. The
occupied Netherlands kept German summer time (UTC+2) until early October 1944; British forces had
left double summer time in mid-September (UTC+1) (both D: from memory, not checked). Which clock the 504th's "1500" used is not stated: H-hour
was 13:00 or 14:00 UTC. In UTC+2 sunset is 19:40, in UTC+1 18:40. Sun elevation 36° at 13:00 UTC,
23° at 15:00 UTC: **full daylight throughout the slice either way**. Moon 2.7 days old (a thin
crescent, set soon after the sun): irrelevant to the slice. Weather: not given by any source
reached except wind: [MacD p.180] "an erratic wind generally denied an effective smoke screen";
[Lipp]: "A brisk wind ripped apart the 2nd Irish Guards' smoke screen".

**River current, disputed:** [MacD p.179]: "the current is swift, running eight to ten miles an
hour" (3.6-4.5 m/s). This is high for the Waal at September flows. Hydraulic estimate (D, not
sourced here): Rhine at Lobith ~1,500-2,000 m³/s in a dry autumn, two-thirds to the Waal, through a
summer bed of ~300 m x 5-7 m gives a section mean of ~0.6-1.0 m/s and a surface current mid-stream
of ~1-1.5 m/s. Not found: Rijkswaterstaat's discharge for Lobith in September 1944. Propose a
current of 1.0-2.0 m/s for the model, with the 8-10 mph figure as the participants' perception.

### 4.4 Forces by sub-unit

| side | sub-unit | men | weapons and counts | ammunition | state | source |
|---|---|---|---|---|---|---|
| US | H Co 3/504 PIR (Capt. Carl W. Kappel) | ~100-130 (D: a parachute rifle company of ~8 officers and ~120 men at jump strength, after 3 days' fighting) | M1 rifles, BARs, Thompson SMGs, M1919 LMGs, 60 mm mortar, grenades, Gammon grenades, bazookas ([Lipp]: BARs, Gammon grenades) | not given | veterans of Sicily, Italy and Anzio; tired; **untrained in boats** ([Lipp] Vandeleur: "inexperienced in handling assault boats") | [MacD], [Lipp] |
| US | I Co 3/504 (Capt. T. Moffatt Burriss) | ~100-130 (D) | as H | not given | as H | [MacD], [Lipp] |
| US | 3/504 command group (Maj. Julian A. Cook) and part of HQ Co (communications, medics) | ~20-40 (D) | | | | [MacD p.181]: G Co's commander found "parts of the battalion communications and medical sections" |
| US | first wave in the boats | 26 boats x 13 paratroopers = **~338** + 3 engineers per boat = 78; [Def]/europeremembers: "260 soldiers ... in 26 canvas boats" (as cited) | | | "dangerous overloading" [MacD p.180] | [Kap] as cited: "divided into group of thirteen men (capacity of boats 16 men)" |
| US | C Co 307th Airborne Engineer Bn (paddlers) | 3 per boat, ~78 | | | had not handled these boats | [MacD p.180]; [Kap] as cited: "Company C, 307 Airborne Engineers would furnish three men to man each assault boat" |
| US | later waves (outside the slice) | G Co, rest of 3/504, then 1/504 (Maj. Willard Harrison) | | | | [MacD p.181] |
| Allied support | 2nd (Armoured) Bn Irish Guards, two squadrons of Shermans on the south bank | ~30 tanks (D: two squadrons) | 75 mm HE and WP, overhead MG | ran short of ammunition [Lipp] | | [MacD p.179]: "Two squadrons of British tanks"; [Lipp] |
| Allied support | artillery (376th PFAB and British) | — | "approximately 100 American and British artillery pieces"; 15-min preparation, HE then WP smoke, then 10 min HE | not given | | [MacD pp.179-180] |
| Allied support | 2/504 HQ Co MG platoon; 504th mortars | — | .50-cal Brownings [Lipp]; 81 mm mortars "began to cough" [MacD p.180] | | | |
| Allied support | RAF Typhoons | — | rockets, strafing "for thirty minutes before H-Hour" (plan) | | | [MacD p.179] |
| German | north-bank defenders between the river and the dike and in the fort | **not found**: no strength reached. [MacD p.179]: "Just what strength the Germans had on the north bank of the Waal, no one on the Allied side knew with any assurance" | MGs on the bank and dike, "machine guns and 20-mm. antiaircraft guns on and near the railway bridge", 20 mm and MGs "firing from [the fort's] towers", occasional artillery and mortars | | mixed: [Lipp]: "ranged from 15-year-old Hitler Youth to 60-year-old Volkssturm men" (C) | [MacD pp.180-181] |
| German | railway bridge garrison | not found (267 dead counted later include men retreating from Nijmegen) | "34 machine guns, 2 20-mm. antiaircraft guns, and 1 88-mm. dual-purpose gun" [MacD p.181] | | | [MacD] |
| German | units named (as cited only) | KG Henke (Fallschirmjäger training troops, Oberst Henke; ~750 older men plus flak batteries, as cited by a search summary of an unnamed web source, not verified) on the railway bridge approaches; KG Euling (~500, II/SS-Pz.Gren.Rgt 19 + 1./SS-Pz.Pi.Abt. 10) at the road bridge; KG Reinhold (10th SS) in Lent with 88 mm flak among the houses | | | | [WP] and search summaries of [Kersh]: **not verified** |

### 4.5 The sequence

| time (local, clock unstated) | event | source with quotation |
|---|---|---|
| 19 Sep night / 20 Sep morning | crossing planned pre-dawn, postponed for the boats: "delayed from pre-dawn, to 8 am, then to 11 am, and then to 1:30 pm" | [Lipp] (C) |
| — | "H-Hour eventually was set back an hour to 1500" | [MacD p.179] |
| 14:00 | 3rd Bn at the (south) dike, divided into boat teams | [Kap] as cited: "arrived at the dike about 1400 hours" (not verified) |
| 14:30-14:40 | the boats arrive: "Not until twenty minutes before H-Hour ... did the paratroopers get their first look at the frail little craft" ; [Kap] as cited: "arrived at 1430 and were hastily assembled"; [Lipp]: "15 minutes before H-Hour" | [MacD pp.179-180] |
| H-30 to H | Typhoons on the north bank (plan: 30 min) | [MacD p.179] |
| 14:45 | "Fifteen minutes before H-Hour, the artillery began to pound the north bank. After ten minutes, the artillerymen changed from high explosive shells to white phosphorus" | [MacD p.180] |
| 15:00 | boats carried over the dike to the water on shoulders; German shellfire on the launch site; artillery back to "ten minutes of high explosive fire"; tanks' overhead fire; mortars | [MacD p.180] |
| 15:00-15:15? | the crossing: wading out, the current, a boat "whirled crazily for a while in a dizzy circle"; MG and 20 mm fire; "Some boats sank" ; one capsized "only about twenty yards from the north bank" | [MacD p.180] |
| ~15:15-15:45? (no time in any source reached) | landing; "Killing more than fifty Germans near where the boats touched ground, the men dashed across an open field exposed to grazing fire to gain a diked road"; "flushed Germans with bayonets, knocked out machine guns with hand grenades" | [MacD pp.180-181] |
| on the dike | Burriss: a mass grenade volley over the dike, then "Our men, in frenzy over the wholesale slaughter of their buddies, continued to fire until every German on the dike lay dead or dying." | [Lipp], quoting [Burr] (C, not verified against the book) |
| afternoon | 13 boats start back; "Eleven boats made it"; "these eleven boats made six crossings of the Waal" | [MacD p.181] |
| afternoon | Fort Hof van Holland taken by a platoon of H Co (Richmond swims the moat); A Co (1/504) later takes 18 prisoners there [Lipp] | [MacD p.181]; [Lipp] |
| from ~16:20 | in Nijmegen, the tank-infantry assault on the road-bridge approach at 1620 drives Germans back across the railway bridge into H and I Co's fire | [MacD p.181] |
| 19:10 | "Three tanks reached the far end [of the road bridge]. ... The time was 1910." | [MacD p.182] |
| dusk | "about 200 to 300 German soldiers approached the Americans to surrender" (railway bridge) | [WP] as cited (Van Lunteren?), not verified |

### 4.6 The quantities

| quantity | value (range) | source | quotation | grade |
|---|---|---|---|---|
| boats promised / arrived | 33 (28: Gavin) / 26 | [MacD p.179-180, fn 1] | "There were not thirty-three as expected; only twenty-six." ; fn 1: "Gavin says twenty-eight boats, but most combat interviews say thirty-three." | B |
| boat | 19 ft (5.8 m), canvas sides, reinforced plywood bottom; sides 30 in; carried by 16 men (heavy) | [MacD p.180]; [Lipp] | "nineteen feet in length, of canvas with a reinforced plywood bottom"; [Lipp] Holabird: "they had to be to carried by 16 men" | B / C |
| load per boat | 13 paratroopers + 3 engineers (rated 16) | [Kap] as cited; [MacD p.180] | "Three engineers went along in each boat" | B (engineers) / D (13) |
| paddles | too few; rifle butts used | [HN] | "With only three paddles per boat, many men resorted to furious paddling with the butts of their rifles." | C |
| boats available for the return | 13 of 26 (half) | [MacD p.180] | "only thirteen of the twenty-six boats remained to make the return trip" | B |
| boats reaching the north bank, disputed | 13 [Lipp], 11 [HN], "half" [MacD], "at least 16" [WP] | | [HN]: "only 11 made it to the far shore" | B-C |
| boats back to the south bank | 11 of 13 | [MacD p.181] | "Eleven boats made it." | B |
| trips that afternoon | 6 (MacDonald); 5 (army.mil) | [MacD p.181]; [Army] as cited | "these eleven boats made six crossings" | B / C |
| river width | 366 m [MacD] - 435 m [OSM]; 229 m (250 yd, as cited) | | "the 400-yard width of the Waal" | B |
| current | 3.6-4.5 m/s as stated; 1-1.5 m/s hydraulic estimate | [MacD p.179]; D | "running eight to ten miles an hour" | B (as perceived) / D |
| meadow, water to dike road | 730 m (800 yd) as stated; 250-550 m on today's map | [MacD p.180]; [OSM] | "a diked road about 800 yards from the water's edge" | B / B (modern) |
| time on the water | not found (D: 400 m at 0.3-0.6 m/s net cross speed = 11-22 min; at the Rhine 1945, "The leading companies made it in twelve minutes" [MacD Last Offensive p.275], a width not given) | | | D |
| 3/504 losses, the afternoon | 28 killed, 1 missing, 78 wounded = 107 | [MacD p.182] | "During the afternoon, Major Cook's 3d Battalion alone lost 28 men killed, 1 missing, and 78 wounded." | B |
| losses, other counts | "Over 40 of Cook's men had been killed. Another 151 wounded." [HN]; 48 killed in the crossing [WP; Def as cited]; two battalions plus 2/505 "probably were about 200" [MacD p.182] | | | C |
| 307th Engineers C Co | 34 casualties incl. 8 killed (whole operation?) | [Army] memorial plaque, as cited | not verified | C |
| Germans killed near the landing | > 50 | [MacD p.180] | "Killing more than fifty Germans near where the boats touched ground" | B |
| Germans dead on the railway bridge | 267 (counted later; includes the retreat from Nijmegen) | [MacD p.182] | "On the railway bridge alone the paratroopers subsequently counted 267 German dead." | B |
| German weapons on the railway bridge | 34 MG, 2 x 20 mm, 1 x 88 mm | [MacD p.181] | "Armament on this bridge alone totaled 34 machine guns, 2 20-mm. antiaircraft guns, and 1 88-mm. dual-purpose gun." | B |
| prisoners on the dike | ~0 (Burriss) | [Lipp] quoting [Burr] | "continued to fire until every German on the dike lay dead or dying" | C |
| prisoners later | 12-14 (Fowler, railway bridge); 18 (A Co at the fort); 200-300 at dusk | [Lipp]; [WP] as cited | [Lipp]: "impressed 12 to 14 others to surrender" | C |
| unit organisation on landing | lost | [MacD p.180-181] | "Any hope of maintaining unit organization upon touching the far shore was quickly dispelled." ; G Co's commander commanded "much of Company H, a platoon of Company I" | B |
| smoke | ineffective | [MacD p.180] | "an erratic wind generally denied an effective smoke screen" | B |

### 4.7 What is disputed

- Boats reaching the north bank: 11 [HN], 13 [Lipp, MacD's "half"], 16+ [WP]. MacDonald's 13 is
  boats *left for the return*; some boats that landed were holed. Range 11-16 of 26.
- Losses: 107 for 3/504 in the afternoon [MacD, from records] against "over 40 killed, 151
  wounded" [HN] and 48 killed [WP, Def]. The higher counts probably include 1/504, the engineers
  and men who died later. Use 107 for 3/504 to 19:10, B.
- The current: 8-10 mph [MacD] against a hydraulic 1-1.5 m/s (D). Width: 250-475 yd.
- Meadow depth: 800 yd [MacD; Lipp also puts the fort 800 yd from the river] against 250-550 m
  on today's map; the old dike line must be restored from a pre-2013 source.
- The time zone of "1500" (UTC+1 or UTC+2): does not change the daylight.
- German strength on the north bank: unknown in every source reached.
- Second slice (not proposed now): dike to the north ends of the bridges, 16:00-19:10, with the
  fort, the railway embankment fight and the German retreat over the railway bridge (needs
  reinforcement by time and an enemy entering from the far side).
- If the small-unit record stays thin after the AARs are read: the **Moselle at Dornot (8-11
  Sep 1944)** is the best-documented alternative: MacDonald and Mathews, *Three Battles* (CMH
  1952), is a small-unit study written from interviews, gives river width (90 yd), boat trips,
  a casualty table by unit and cause (945, A/B), and the swim back.

### 4.8 What this encounter tests

Existing: men on SRTM ground with OSM cover; MGs, 20 mm flak and artillery with ballistics against
men in the open; suppression, morale and breaking (the defenders on the dike); grenades at close
range; contact between small groups; culmination; smoke (sight); ammunition per man.
Needed and absent (one line each; sheet in brackets):
- **water** as terrain: deep (impassable on foot), shallow (wadeable, slow), with a current vector
  [new sheet "small boats and opposed river crossings", W.1];
- **boats** as vehicles: capacity, crew, paddling speed, drift with current, embark and disembark
  times, carried on shoulders overland [W.1];
- **boat damage**: canvas holed by bullets and fragments, sinking, capsize; men in water with a load
  (drowning, walking ashore when shallow) [W.1];
- **no fire from a boat** (paddlers do not shoot) and loss of formation on landing: boat-loads as
  the unit on the far bank, regrouping by proximity, not by company [W.1 / docs/42 §6];
- **smoke torn by wind**: screen density as a function of wind speed and direction [W.1 smoke rows];
- **overhead fire from tanks across the river** (exists in principle: direct fire at 400-800 m);
- **reinforcement by waves on a timetable** (later slice);
- **moat** around the fort (water again) and a causeway;
- old dike from a pre-2013 elevation model (map pipeline, not a mechanism).

### 4.9 Proposed bands (in docs/panel/claims-next.toml; pack "1944", scenario "waal-crossing-first-wave")

| metric | lo-hi | grade | basis |
|---|---|---|---|
| attacker_wins | 0.6-1.0 | B | the first wave took the dike line [MacD] |
| boats_lost_share (new) | 0.35-0.6 | B/C | 10-15 of 26 boats did not come back into use for the next wave |
| crossed_share | 0.45-0.8 | B/C | half the boats "made it" [MacD]; 11-16 of 26 boats; men of sunk boats partly reached shore |
| attacker_incapacitated | 30-107 | B (hi) / D (lo) | 107 is 3/504's afternoon total to 19:10; most fell on the water and the meadow |
| attacker_kw_share | 0.08-0.35 | B/D | 106 K+W of ~416 embarked (26 x 16) = 0.25 for the whole afternoon; widened both ways |
| defender_incapacitated | 50-150 | B (lo) / D (hi) | ">50 killed near where the boats touched ground" |
| prisoners_taken | 0-20 | C | "every German on the dike lay dead or dying" (Burriss); 12-14 and 18 taken later |
| first_volley_m | 300-900 | B/D | fire opened on the boats at the launch and on the water; river 366-435 m, dike 250-730 m back |
| boat_trips_afternoon (new; scenario waal-crossing-bridges) | 5-6 | B/C | six crossings [MacD], five [Army]; for the later slice |
| crossing_minutes (new) | 8-25 | D | not in a source reached; paddling physics and the Rhine 1945 analogue (12 min) |
| attacker_breaks | 0.0-0.2 | B | no account of the first wave turning back; the boats kept going under fire |
| defender_breaks | 0.6-1.0 | B/C | the dike line fell to grenades and bayonets; defenders ran or died |

## 5. Goose Green: Darwin Hill and the gorse gully, 28 May 1982

Written blind to the model (no runs, no panel files), sub-agent of B3, 2026-12-11. **The weak point
first.** The minute-by-minute books were **not reached** as text: Adkin, *Goose Green: A Battle is
Fought to be Won* (1992); Fitz-Gibbon, *Not Mentioned in Despatches* (1995); Frost, *2 Para Falklands*
(1983); Middlebrook, *Task Force* / *The Fight for the "Malvinas"*; Bicheno, *Razor's Edge* (2006);
Piaggi, *El combate de Goose Green / Ganso Verde*; the 2 Para war diary or post-operation report;
the Rattenbach report. archive.org holds Adkin, Fitz-Gibbon and Middlebrook only as lending copies
(text not readable here). What was reached as text: four *London Gazette* citations of 11 Oct 1982
(grade A: the VC, DSO, MC and DCM citations, page images converted to text); Bradbeer's chapter in
the US Army University Press *The Last 100 Yards* (2019), which footnotes Adkin, Frost, Fitz-Gibbon,
Wilsey and Thompson by page (grade B/C); Farrar-Hockley's own reflections (OC A Company, written
2025, Paradata; grade D, but the only source reached that counts both sides on the hill); General
Balza's Infobae article (2021), which quotes Peluffo; an Argentine regimental blog on Estévez's
platoon; English and Spanish Wikipedia (as an index only); OSM; SRTM. Every figure below carries
its source and grade.

### 5.1 Why this encounter, and the slice

A held-out test of **when an attack stops and what restarts it**. A rifle company attacks at dawn
up a convex slope against a dug-in position about a company strong, with machine guns. There is no
armour. Fire support is thin and runs out. The attack goes to ground at first light 90-500 m short
of the trenches. It stays down for between one and three hours. Two company officers and the CO are
killed in local charges. Then 66 mm LAWs and GPMGs against individual trenches restart it, and the
position surrenders within about 20 minutes. Peat, gorse and an inlet of the sea shape the ground.
The simulator has not met the following: a modern (7.62 NATO) infantry fight; a shoulder-fired
rocket used against trenches; burning scrub; sniper head shots as the stopping cause; and a
position that surrenders trench by trench rather than breaking.

**Slice.** In space, A Company's axis from Burntside House (start) past Coronation Point to the gorse
gully and Darwin Hill. In time, from crossing the start line (~02:35 local) to the surrender of the
Darwin Hill position (~09:30-10:00 local by the best reading; see 5.7). The forces are A Company 2
Para with Battalion Tac HQ, against the Argentine platoons on Darwin Hill/Ridge. B Company at Boca
House and the later fight for Goose Green are outside the slice. The bands need only the
**dawn-to-surrender phase in the gully** (~07:00 to ~10:00 local), cut to a window of about
1.2 x 1.2 km.

### 5.2 Sources and grades

| Key | Source | Reached? | Grade |
|---|---|---|---|
| [VC] | London Gazette Suppl. 49134, 11 Oct 1982, p. 12831: VC citation, Lt Col H. Jones (https://www.thegazette.co.uk/London/issue/49134/supplement/12831/data.pdf) | page image, text | A (official, of the time) |
| [DSO] | same, p. 12844: DSO citation, Maj C. P. B. Keeble (…/supplement/12844/data.pdf) | page image, text | A |
| [MC] | same, p. 12846: MC citation, Maj C. D. Farrar-Hockley (…/supplement/12846/data.pdf) | page image, text | A |
| [DCM] | same, p. 12848: DCM citation, Cpl D. Abols (…/supplement/12848/data.pdf) | page image, text | A |
| [DFC] | same, p. 12838: DFC citation, Lt R. J. Nunn RM (Scout pilot) (…/supplement/12838/data.pdf) | page image, text | A |
| [BRA] | T. G. Bradbeer, "2 Para and the Battle of Darwin-Goose Green, May 1982", ch. 3 in P. E. Berg (ed.), *The Last 100 Yards*, Army University Press 2019, pp. 35-60 (https://www.armyupress.army.mil/Portals/7/combat-studies-institute/csi-books/the-last-100-yards-lsco-volume-9.pdf, read via web.archive.org) | text (PDF) | B/C (careful secondary; footnotes Adkin, Frost, Fitz-Gibbon, Thompson, Wilsey by page) |
| [FH] | Maj Gen D. Farrar-Hockley, "OC A Coy's reflections on the battle for Darwin Hill…", Paradata, 14 Jun 2025 (https://paradata.org.uk/content/4664385) | text (the fetch tool gave quotes of 125 characters or less; sentences marked "(truncated)" are cut at the tool's limit, not by the author) | D (participant memory, 43 years on; the A Coy commander) |
| [BAL] | M. Balza, "Las memorias de los combatientes argentinos e ingleses…", Infobae, 12 Jun 2021 (https://www.infobae.com/sociedad/2021/06/12/las-memorias-de-los-combatientes-argentinos-e-ingleses-de-la-gran-batalla-terrestre-de-malvinas-pelearon-como-leones/) | text | C (ex-Chief of the Argentine Army; quotes Peluffo from Balza (coord.), *Malvinas: relatos de soldados*) |
| [BOTE] | "Sección Bote de la Compañía C del RI 25 Teniente Estévez", unionsuboficialesbahiablanca.blogspot.com, 22 Jul 2020 (reproduces infanteria.com.ar) | text | C/D (regimental tradition; Argentine clock) |
| [WP-en] | Wikipedia, "Battle of Goose Green" (cites Adkin, Fitz-Gibbon, Hastings & Jenkins, Van der Bijl, Freedman by page) | text | index only: its figures are "as cited, not verified" |
| [WP-es] | Wikipedia, "Batalla de Pradera del Ganso" (cites Ruiz Moreno 2016) | text | index only |
| [NH] | naval-history.net, "Goose Green Battle" (https://naval-history.net/F48goosegreen.htm) | text | C |
| [PD] | Paradata, "Goose Green" (https://paradata.org.uk/content/4663479-goose-green) | text | C (museum summary) |
| [OSM] | OpenStreetMap (Nominatim, Overpass), retrieved 2026-12-11 | data | B for present features |
| [SRTM] | SRTM 30 m via api.opentopodata.org, retrieved 2026-12-11 | data | B (±10 m height; 30 m cells) |
| [AST] | sun and moon computed here (low-precision solar and lunar series; ±2 min sun, ±10 min moon) | computed | B |
| [ADK] | Adkin, *Goose Green* (1992) (archive.org goosegreenbattle0000adki, lending only) | **not reached** (as cited by BRA, WP-en) | B |
| [FG] | Fitz-Gibbon, *Not Mentioned in Despatches* (1995) (archive.org notmentionedinde0000fitz, lending only) | **not reached** (as cited) | B |
| [FR] | Frost, *2 Para Falklands* (1983) | **not reached** (as cited by BRA p. 76) | B/C |
| [MID] | Middlebrook, *The Fight for the "Malvinas"* (1989) | **not reached** | B |
| [PIA] | Piaggi, *El combate de Goose Green / Ganso Verde* | **not reached** (as cited by WP-en) | A/D (Argentine commander's memoir) |
| [BIC] | Bicheno, *Razor's Edge* (2006) | **not reached** | B/C |
| [2PR] | 2 Para war diary / post-operation report | **not reached** (not found online) | A |

### 5.3 The ground

**Clocks.** The Falklands kept Falkland Islands Time, UTC−4, all year until 25 September 1983, so
no summer time applied in May 1982 (Wikipedia "Time in the Falkland Islands"; timeanddate: "DST
was not in use in 1982", Stanley). British forces kept Zulu (GMT). Argentine forces kept Argentine
time (UTC−3; as cited by a search summary, not verified). **Local (FKT) = Z − 4 = Argentine − 1.**
All times in this dossier are FKT unless marked. British secondary accounts print "local" times
(BRA: start line 0235, first light 0630). Those can only be FKT: read as Zulu they would put the
start line before the battalion left Camilla Creek. Argentine accounts are an hour ahead of FKT.

| Point | WGS84 lat, lon | How fixed | Likely error (m) |
|---|---|---|---|
| Darwin settlement (hamlet node) | −51.80703, −58.95878 | OSM node 139144921 | 50 |
| Darwin House | −51.80582, −58.95809 | OSM way 210831383 (building) | 20 |
| Lt Col H. Jones VC memorial (marks where he fell, per the WP photo caption) | −51.80424, −58.97012 | OSM node 12360038344 "Lieutenant Colonel H. Jones VC - Memorial" | 20 on the stone; 50-100 to where he fell |
| Darwin Hill / Darwin Ridge crest (highest SRTM cells, 41 m) | −51.8071, −58.9701 (crest runs ~−58.972 to −58.965) | SRTM grid (this work); no OSM feature | 60 |
| Gorse gully (re-entrant from the inlet head rising SW towards the memorial) | mouth ~−51.8030, −58.9665; head ~−51.8045, −58.9690 | SRTM (heights 6-9 m at the mouth to 21-27 m at the head) and BRA/FH narratives; **not on OSM** | 150 |
| Head of the inlet (arm of Darwin Harbour north-west of Darwin) | ~−51.8017, −58.9650 | SRTM 0 m cells | 100 |
| 2nd Para Group memorial | −51.81159, −58.96511 | OSM node 1583352843 | 20 |
| Burntside House ("Burnside House" in OSM) | −51.78580, −58.94188 | OSM way 436548441 | 30 |
| Boca House (ruins) | −51.80086, −58.98469 | OSM way 463336517 | 30 |
| Coronation Point | ~−51.799, −58.955 (estimate) | **not in OSM, Nominatim or the FI place-name list**; placed from narratives (A Coy south from Burntside to the point, then round the inlet head) and the SRTM shoreline | 400 |
| Camilla Creek House (battalion start) | −51.74326, −58.96198 | OSM way 618543415 | 30 |
| Argentine cemetery (orientation only) | −51.79674, −58.94073 | OSM node 1684139448 | 20 |

Computed distances (flat earth, ±5 m): the memorial is 318 m north of the SRTM crest, 452 m
south-west of the inlet head, 840 m west-north-west of Darwin, 1,071 m from Boca House at 291°, and
2,827 m from Burntside House at 223°. [FH] gives the ridge as "some 100 feet above us", and SRTM's
relief from the gully floor (~10 m) to the crest (41 m) is ~30 m: they agree.

**Window.** 1,200 m (E-W) x 1,200 m (N-S), centre −51.8045, −58.9680. The axis of A Company's
assault runs from the inlet head toward the crest, about 210-230° (SW). The window holds the inlet
head, the gully, Darwin Ridge, the memorial, and the western edge of Darwin settlement. Boca House is
just outside it (1.1 km west). A 2.0 x 2.0 km window would add Coronation Point and the approach.

**What the map must show.**
- **Water: the inlet and the shore of Darwin Harbour, north and east of the gully.** It matters.
  Tac HQ moved "into the inlet and … the protection of a bank" ([BRA] p. 49, quoting Adkin
  pp. 100-1) and later "all the way round the edge of the inlet" ([BRA] p. 51, quoting Bilton and
  Kosminsky). The map format has no water, so it must at least be impassable ground with a low bank.
- **Gorse.** A gorse hedge or line along the gully and the foot of Darwin Hill, about 1-2 m high.
  It gives concealment but not cover. It burned during the fight: "With gorse bushes around both
  companies on fire from burning phosphorus grenades" ([BRA] p. 49); "Back in the gorse gully, still
  smouldering from our artillery fire the night before" ([FH]). WP-en, after Van der Bijl p. 116,
  has the RI 12 key position "along the gorse hedge from Darwin Hill to Boca House" (paraphrase; as
  cited, not verified).
- **Slope.** A convex slope from the gully (~10 m) to the crest (~41 m). [FH]: "the crest of the
  convex slope of the hill" (truncated). [BAL] calls the isthmus "una zona llana, sin vegetación ni
  alturas importantes". The relief is small, but on a convex face it hides the trenches from the
  foot of the slope.
- **Peat and white grass.** Open moorland with no trees and no walls. [FH] describes "a bleak
  landscape devoid of cover". The peat takes trenches, and it smothers fragments and HE (no source
  reached gives numbers).
- **Buildings.** Darwin settlement, a few houses at the east edge of the window. Burntside House is
  outside it.
- **Remove what is modern.** The Goose Green bypass road, the memorials themselves, and present-day
  fences. The 1982 fence lines are not known from sources reached.

**Light** [AST], computed for 51.807 S, 58.959 W:

| Event, 28 May 1982 | FKT (local) | Zulu |
|---|---|---|
| Nautical twilight begins | 06:25 | 10:25 |
| Civil twilight begins | 07:08 | 11:08 |
| Sunrise | 07:47 | 11:47 |
| Sun at its highest | ~11:55, 16.7° | |
| Sunset | 16:00 | 20:00 |
| Civil twilight ends | 16:39 | 20:39 |

- **Moon.** It set at 20:57 FKT on 27 May, so the approach march and the night phase were
  **moonless**. On 28 May it rose at 12:45 FKT, a waxing crescent about 34 % lit.
- **"First light."** [BRA] p. 48 gives "first light (0630)", which matches the start of nautical
  twilight. [FH]'s "Five minutes into a new dawn" sits between 06:30 and 07:15 FKT.

**Weather.**
- Rain at the start of the move: "Around 1800, C Company began their advance to the start line as
  rain began to fall" ([BRA] p. 47).
- Fog at sea and on the ground: "the close air support he expected from Royal Navy Harriers had
  been cancelled due to fog at sea" ([BRA] pp. 48-49). [FH]: "foggy, blowy night", "incessant
  wind". WP-en has the third A Coy attempt "faltered in morning fog" (paraphrase; unsourced there).
- Wind: it dispersed the smoke: "As the attack began, the wind began dispersing the smoke screen"
  ([BRA] p. 52).
- Cold: Southern Hemisphere early winter. No temperature was reached in any source; about 0-5 °C is
  an estimate (D).

### 5.4 Forces by sub-unit

| Side | Sub-unit | Men (range if disputed) | Weapons and counts | Ammunition | State | Source |
|---|---|---|---|---|---|---|
| British | A Company 2 Para (Maj Farrar-Hockley): Coy HQ, 1, 2, 3 Platoons | 112 [FH] (D); ~90-112 | L1A1 SLR; one GPMG per section (doctrine of the day, not verified here); 66 mm LAW (M72) carried in numbers; 2-inch mortar per platoon (smoke, illumination; not verified); WP grenades ([BRA] p. 51: "used phosphorus grenades to provide some concealment") | first-line only: "we were fighting with what we stood up in" ([FH], said of a later operation); resupply was "requesting for a while" until Keeble came forward ([FH]) | Trained and fit regulars, but after a 14-mile approach march and a night fight; cold and wet. 2 Para had evacuated 27 sick and 12 with trench foot after five days on Sussex Mountain ([BRA] n. 19, after Hastings & Jenkins p. 236) | FH, BRA |
| British | Battalion Tac HQ ("TAC 1") with the CO | 11-12: "three officers and eight soldiers" ([BRA] p. 49); n. 31 lists Jones, Wood, Rice, Worsley-Tonks, Norman, Beresford, Blackburn "and four other enlisted radio men" | SMG (Jones: "seized a sub-machine gun" [VC]), rifles, radios | — | — | BRA, VC |
| British | Battalion mortars | **2 x 81 mm** ("the two 81 mm Mortars", [DSO]) | — | ran out during the stall: "After a brief smokescreen was established, the mortars ran out of ammunition" ([BRA] p. 52, after Adkin/Frost); "His own mortars were running very low on ammunition" ([BRA] p. 48) | — | DSO (A), BRA |
| British | 8 (Alma) Cdo Bty RA | **3 x 105 mm Light Gun** ("three 105 mm Guns, which was all that was available", [DSO]) | — | "320 high-explosive (HE) rounds for each gun" ([BRA] p. 47, after Thompson, *No Picnic* p. 75): 960 in all | ready by 2400 on 27 May ([BRA] p. 47) | DSO, BRA |
| British | HMS *Arrow*, 4.5 in gun (night only) | — | 1 x 4.5 in Mk 8 | 22 star shell + 135 HE over 90 min (Roberts 2009 p. 161, as cited by WP-en, not verified); Geddes p. 156 says one star shell and then "gun out" (as cited, not verified) | a turret fault stopped her "for more than thirty minutes" ([BRA] p. 48); she withdrew to San Carlos at dawn ([NH], paraphrase) | BRA, NH |
| British | Support Coy MILAN | not in the slice (used at Boca House) | MILAN: "ordered six rounds be fired from his Milan anti-tank weapons" (D Coy at Boca, [BRA] p. 54) | — | — | BRA |
| Argentine | 1st Platoon ("Sección Bote"), C Coy RI 25 (Teniente Roberto Estévez) | ~25-40 (no count reached) | FAL; MAG | short: "la escasez de munición hicieron que el volumen de fuego disminuyera considerablemente" ([BOTE]) | Ordered forward from Goose Green to counter-attack and reinforce at dawn ([BOTE]: at Boca House "A las 5 de la mañana" Argentine time); RI 25 was the better-trained regiment | BOTE, WP-es |
| Argentine | Platoon of RI 12 (Subteniente Ernesto Peluffo) on the northern heights of Darwin Hill | ~25-40 (no count reached); WP-es calls it men of the RI 12 Command and Service Company, "(cocineros, abastecedores)" | FAL; MAG | Peluffo: "Habíamos consumido casi toda la munición y el combate estaba definido" ([BAL]) | conscripts of RI 12 (Corrientes); worn out: "con su personal agotado, escasas armas pesadas y munición y, lo peor, sin una clara misión" ([BAL], of RI 12 as a whole) | BAL, WP-es |
| Argentine | Remnants of A Coy RI 12 (Tte 1° Juan Manresa), falling back from the night positions | WP-es: "Los 145 soldados del teniente primero Manresa" (company strength before the night fight); joined the Darwin line "alrededor de las 06:30" (Argentine clock?) | FAL; MAG | — | broken up by the night fight | WP-es (as cited, Ruiz Moreno 2016, not verified) |
| Argentine | **All the defenders A Company met on Darwin Hill** | **92** ([FH], D); WP-es: "Unos 200 soldados argentinos" for Boca House and Darwin Hill together; [MC]: "a vastly numerically stronger enemy" | positions: "at least eleven trenches" ([VC], A); "some twenty well sited strong points" ([MC], A); [FH]: "a determined enemy company well dug in with superior firepower" | see above | — | FH, VC, MC |
| Argentine | Fire support for the Goose Green garrison (TF Mercedes) | — | "dos obuses de artillería de 105 mm del GA 4" (OTO Melara pack howitzers); "una sección de artillería antiaérea (Oerlinkon-Contraves con dos cañones bitubo de 35 mm)" ([BAL]); 81 mm mortars, three per WP-es (as cited); 120 mm mortars disputed (WP-en talk page) | Piaggi said 7.62 mm was plentiful but 81 mm rounds ran out, and 394 rounds of 105 mm were left (WP-en after [PIA], not verified) | the artillery observer Chanampa "esperaba encontrar una unidad de artillería (18 obuses) y no dos piezas" ([BAL]) | BAL |

### 5.5 The sequence with times (FKT; Argentine-clock figures converted, marked "Arg")

| Time (FKT) | Event | Source with quotation |
|---|---|---|
| 27 May ~18:00 | C Coy moves to the start line in rain; the battalion follows at 22:00 | [BRA] p. 47: "Around 1800, C Company began their advance to the start line as rain began to fall. The rest of the battalion followed at 2200." |
| 27 May ~24:00 | 3 x 105 mm in position at Camilla Creek | [BRA] p. 47: "The guns were ready to provide fire support by 2400." |
| 28 May 02:35 | A and B Coys cross the start line, each with two platoons up | [BRA] p. 47: "At 0235, A and B companies crossed the start line, with each having two platoons forward and one behind." |
| ~03:00-03:30 | A Coy fires on Burntside House from 500 yards. The Argentine platoon has left; four civilians unhurt; two Argentine dead | [BRA] p. 48: "When they were 500 yards short of the house, the soldiers began laying down heavy machine gun fire … The Argentinean platoon that had been occupying the area around the house had displaced on first contact, leaving two dead soldiers behind." [NH] gives 3.30 am. |
| night (time not reached) | A Coy reaches Coronation Point and finds it empty | [FH]: "To our considerable surprise, the position was devoid of enemy." |
| ~06:30 | "First light": the CO orders A Coy on to Darwin Hill | [BRA] p. 48: "A Company had occupied Coronation Point when at first light (0630) Jones directed Farrar-Hockley to begin the assault on Darwin." |
| ~06:30-07:15 | The lead platoons are caught in the open ~500 m from the hill and go to ground in the gully. Six or seven trenches at the base of the gully are taken quickly | [BRA] p. 48: "His lead two platoons were crossing open ground approximately 500 meters from Darwin Hill when they were caught in the open by heavy machine-gun, mortar, and artillery fire". [FH]: "Five minutes into a new dawn, 2 PARA was forced to take cover, outgunned by the enemy." [FH]: "The immediate action of the leading sections had been to take six or seven trenches at the base of the gully in short order." |
| ~07:00 (08:00 Arg) | Argentine account: the fight for Darwin Hill begins. Estévez's platoon counter-attacks or reinforces | [BOTE]: "eran cerca de las 08.00". WP-en: "At around 7:30 am the 1st Rifle Platoon from the RI 25's C Company" (clock unstated). |
| ~07:00-09:00 | **The stall.** The companies are mixed in the gully; the gorse burns; snipers kill with head shots; the CO is held ~1 h in the inlet; D and C Coys are kept back | [BRA] p. 49: "soldiers from various platoons within the companies became intermingled in the narrow gully … Argentinean sniper fire was also taking its toll—killing several 2 Para soldiers, all shot through the head." [BRA] p. 51: "Lieutenant Colonel Jones spent most of an hour in the inlet". [VC]: "held up for over an hour and under increasingly heavy artillery fire". |
| during the stall | Estévez, wounded, directs artillery until killed. His radio passes to Cpl Castro, then to Carrascul; both are killed | [BAL]: "se lanzó al ataque a la cabeza de su sección … a pesar de encontrarse herido en un hombro y en una pierna. Murió junto con uno de sus hombres, el soldado Fabricio Carrascul." |
| ~08:30-09:15 | **Dent's group** (~15 men) attacks the high ground of the spur under mortar smoke. The mortars run out and the wind lifts the smoke. Capt Dent, Capt Wood (Adjt) and Cpl Hardman are killed "within seconds of one another" | [BRA] p. 52: "Eager to break the deadlock between the two forces which had now lasted more than two and a half hours … The A Company commander quickly assembled fifteen men to attack the high ground … After a brief smokescreen was established, the mortars ran out of ammunition. As the attack began, the wind began dispersing the smoke screen. … Capt. Chris Dent, second-in-command of A Company; Cpl. David Hardman; and Captain Wood, the battalion adjutant, were all killed within seconds of one another." (citing Frost p. 76) |
| **~09:00-09:30** (range 08:50-10:30) | **Jones charges a trench and is hit from a flanking trench. "Sunray is down."** | [BRA] p. 52: "Jones was struck by a single bullet below his right shoulder blade from an enemy machine gunner located several hundred meters to the right … 'Sunray is down.' It was approximately 0900, 28 May 1982." [VC]: "he was seen to fall and roll backward downhill … He was hit by fire from another trench which he outflanked, and fell dying only a few feet from the enemy he had assaulted." [FH]: "after something approaching three hours fighting — I found myself with an ad-hoc group of a dozen or so men" (truncated), followed by "Suddenly, from behind us down the hillside, the CO shouted: 'Come on, A Coy. Get your skirts off.'" |
| minutes after | **Restart.** CSM Price and Cpl Abols fire 66 mm LAWs at the trenches. Abols scores two hits; men come out with their hands up | [BRA] pp. 52-53: "Sergeant Major Price and Corporal Abols fired 66-mm anti-tank rockets on the Argentinean trenches where the intense fire was coming from. Abols scored two direct hits; moments later, a number of Argentinian soldiers emerged from the trenches with their hands in the air." [DCM]: "Later, well to the fore, he destroyed an enemy position which resulted in effective enemy resistance being ended in that area." |
| ~20 min after Jones's charge | **White flags: the Darwin Hill position surrenders** | [FH]: "Within twenty minutes, white flags appeared, a combination of hand-held light anti-tank weapons and machine guns finally proving decisive." / "The enemy were surrendering." [VC]: "A short time later a company of the Battalion attacked the enemy, who quickly surrendered." |
| after | Jones dies before the helicopter arrives. Nunn's Scout, sent for Tac HQ casualties, is shot down by Pucarás | [BRA] p. 53: "Lt. Col. H. Jones died of his wounds before the helicopter arrived." [DFC]: "After flying continuously for three and a half hours, it was learnt that the Commanding Officer and others in Battalion Tactical Headquarters forward had been severely wounded." |
| ~1 h after Jones fell | Keeble comes forward with the ammunition requested | [FH]: "An hour or so after 'H's' death, Major Keeble (Bn 2IC), who had now taken command of the Battalion" (truncated); "Thankfully, he had brought with him the ammunition we had been requesting for a while." |
| 13:13 (clock disputed) | A Coy reports Darwin Hill captured | WP-en: "reporting its capture at 13:13 local time" (after Fitz-Gibbon pp. 190-197; not verified). WP-es: "A las 13.15 horas recién pudieron los británicos tomar Darwin Hill" (Ruiz Moreno; probably Argentine clock, = 12:15 FKT; not verified). See 5.7. |

### 5.6 The quantities

| Quantity | Value (range) | Source | Quotation | Grade |
|---|---|---|---|---|
| Distance from the hill when the lead platoons were caught | ~500 m (from Darwin Hill) | BRA p. 48 | "approximately 500 meters from Darwin Hill when they were caught in the open" | B/C |
| Range of the first heavy MG fire on A Coy | ~400 m | Livingstone in Hastings & Jenkins p. 243, as cited by WP-en (not verified) | "A massive volume of medium machine-gun fire was unleashed on us from a range of about 400 metres." | C (as cited) |
| Range from the leading group to the nearest trenches near the crest, late in the stall | 90-100 m | FH | "we quickly came under withering fire from the nearest trenches 90 to 100 metres away." | D |
| Range from which Jones was hit | "several hundred meters" to the flank (BRA); "another trench which he outflanked" (VC) | BRA p. 52; VC | see 5.5 | A/B (they disagree on the range) |
| Open ground crossed by Tac HQ to reach A Coy | ~200 m | BRA p. 51 | "they moved over nearly 200 meters of open ground to join A Company" | B/C |
| Relief, gully to crest | ~30 m | FH; SRTM | "some 100 feet above us" | D / B |
| Length of the stall (going to ground to the restart) | > 1 h (A); "more than two and a half hours" (B/C); "approaching three hours" of fighting (D). **Range 1.0-3.0 h** | VC; BRA p. 52; FH | "held up for over an hour"; "the deadlock … had now lasted more than two and a half hours" | A/B |
| Time from the restart (Jones's charge, the LAWs) to the white flags | ~20 min (5-30 min) | FH; BRA p. 53 ("moments later"); VC ("A short time later … quickly surrendered") | "Within twenty minutes, white flags appeared" | D/B/A |
| Argentine positions on the hill | ≥11 trenches (VC) to "some twenty well sited strong points" (MC). **11-20** | VC p. 12831; MC p. 12846 | "at least eleven trenches on an important ridge"; "some twenty well sited strong points" | A |
| Trenches taken in the first rush at the gully base | 6-7 | FH | "six or seven trenches at the base of the gully in short order" | D |
| Men engaged | A Coy 112; Argentines 92 | FH | "Just over 200 men had fought against one another: 112 from A Coy and 92 Argentine soldiers" (truncated) | D |
| Argentine losses on Darwin Hill | 18 killed, 39 wounded (57 = 62 % of 92) | FH | "we had inflicted more than 60% casualties upon the enemy: 18 dead and 39 wounded." | D |
| Argentine dead by unit, whole battle | RI 12: 32; C/RI 25: 13 (Adkin p. 363, as cited by WP-en). Balza: 48 (36 RI 12, 12 RI 25) | WP-en; BAL | "La Agrupación Litoral tuvo 48 muertos (36 del RI 12 y 12 del RI 25)" | C |
| A Coy casualties | 15 (killed and wounded, A Coy only) | FH | "A Coy had suffered fifteen casualties" (truncated) | D |
| Tac HQ killed | Jones, Wood (Adjt), with Dent and Hardman of A Coy: **4 killed** in the Darwin Hill fight | BRA pp. 52-53; VC | see 5.5 | A/B |
| Prisoners from the Darwin Hill position | **not reached as a number.** At most 92 − 18 = 74 (FH's own figures). The brief's "~76" is unverified | FH (derived) | "The enemy were surrendering." | D (derived) |
| LAW hits that restarted the attack | 2 direct hits by Abols (plus CSM Price's rockets) | BRA p. 53 | "Abols scored two direct hits" | B/C |
| Sniper effect | "several" of 2 Para killed, all by head shots | BRA p. 49 | "killing several 2 Para soldiers, all shot through the head" | B/C |
| British guns | 3 x 105 mm, 320 HE per gun (960) | DSO; BRA p. 47 | "two 81 mm Mortars and three 105 mm Guns, which was all that was available, was insufficient to neutralise enemy positions" | A |
| 81 mm mortar ammunition | run out during the stall | BRA pp. 48, 52 | "the mortars ran out of ammunition" | B/C |
| Whole battle, British | 15-16 of 2 Para + 1 RE + 1 RM pilot killed (17-18); 30-64 wounded | NH; WP-en (Van der Bijl p. 140; Freedman p. 575, as cited) | NH: fifteen men of 2 Para, a Royal Engineer and the Marine pilot killed, 30-40 Paras wounded (paraphrase) | C |
| Whole battle, Argentine prisoners | 961 (Freedman p. 575, as cited) to "some 1,200" (VC) | VC; WP-en | "forced the surrender of some 1,200 of the enemy" | A (official at the time) / B |
| Argentine ammunition at the end (Peluffo) | "casi toda la munición" spent | BAL | "Habíamos consumido casi toda la munición y el combate estaba definido" | C (participant quoted) |

### 5.7 What is disputed

- **The clock of the restart and the surrender.** Three readings:
  - *Early* (H hit ~09:00-09:30 FKT, flags ~20 min later, so ~09:20-09:50): [BRA] p. 52 ("approximately 0900"); [FH] (stall from ~07:00, "approaching three hours"); a search summary of another account ("at 9.30am, Jones decided to lead the assault", not verified).
  - *Later* (H hit ~10:00-10:30): Nunn's citation [DFC] has him "flying continuously for three and a half hours" "from dawn" before being tasked to the casualties. From ~07:00 that gives ~10:30, but "dawn" may be loose. WP-en: "By 10:30 and following the death of Lieutenant Colonel Jones".
  - *13:13*: WP-en's "13:13 local time" for the capture of Darwin Hill, and WP-es's "13.15" (Argentine clock = 12:15 FKT). If 13:13 is Zulu (2 Para's clock), it is 09:13 FKT and agrees with the early reading. If it is FKT, the hill held ~3-4 h after Jones fell, which contradicts [VC] "A short time later … quickly surrendered" and [FH] "Within twenty minutes". The Argentine 13:15 may mark the last resistance on the ridge further west (Olmos's surrender of Estévez's survivors; Fitz-Gibbon p. 197, as cited by WP-en), not A Coy's position.
  - **Range used here: Jones hit 08:50-10:30 FKT; the A Coy position surrendered 09:10-10:50 FKT; the whole ridge was quiet by about 12:15-13:15 FKT.** Adkin is the source that would settle it (not reached).
- **Length of the stall.** 1 h (VC: "over an hour"), 1.5 h (Keeble's knowledge: "pinned down for more than ninety minutes", [BRA] p. 53), 2.5 h or more ([BRA] p. 52), ~3 h ([FH]), and 5-6 h if the 13:13 FKT reading holds (WP-en "after five hours of fighting"; WP-es "más de seis horas"; [BOTE] "Durante casi cuatro horas"). Range: 1-3 h to the restart, and 3-6 h for the whole defence of the ridge.
- **Argentine strength on the hill.** 92 ([FH]); 11-20 positions ([VC]/[MC]); "Unos 200" for Darwin Hill and Boca House together ([WP-es]); "vastly numerically stronger" ([MC]). A platoon or two plus remnants, against a company. Range **60-120 men** on A Coy's front.
- **Who killed Jones.** Corporal Osvaldo Olmos (Snow p. 282, as cited); Cpl José Luis Ríos (Bicheno, as cited by WP-en), later killed by Abols's 66; conscripts Huircapan and Ledesma, "MAG" ([BOTE], WP-es); [BAL]: "un disparo propio no identificado". It does not matter for the bands, but it is evidence for flanking trenches.
- **Fitz-Gibbon against the regimental (Frost/Wilsey) line.** Fitz-Gibbon (1995) argues that Jones "did more to hinder than to help 2 Para" by holding company commanders on a tight leash. This is as cited by the WP "H. Jones" article, not verified. [BRA] shows the instances: Neame's offer of a shoreline flank refused ("Stop clogging the net; I'm trying to conduct a battle", p. 51); C Coy's MGs kept off the net; D Coy held back. The VC citation and Frost credit Jones's charge with breaking the position ([VC]: "had completely undermined their will to fight further"). [FH] and [BRA] credit LAWs, GPMGs and A Company's section fights ("a combination of hand-held light anti-tank weapons and machine guns finally proving decisive"). For the model the question is whether the restart came from the CO's personal action, or from LAWs/GPMGs plus the arrival of a second company on the flank. Both readings put the restart within ~20 min of a burst of close-range direct fire on the key trenches.
- **Naval gunfire.** HMS *Arrow*: 22 star + 135 HE (Roberts, as cited) or one star shell and "gun out" (Geddes, as cited). Either way it was gone at dawn and is outside the gully phase.
- **British dead, whole battle.** 16-18 (NH; WP-en; [FH] "24 dead" combined counts something else).

### 5.8 What this encounter tests

Existing mechanisms it exercises:
- Small arms with ballistics (7.62 NATO rifles and GPMG/MAG); probability of hit at 90-500 m on a convex slope.
- Suppression and going to ground; **culmination of an attack**: the halt here is a prolonged stall, not a recoil.
- Morale and surrender trench by trench (prisoners_taken), not rout.
- Mortar and artillery HE on peat; smoke and wind; ammunition counts per man, including the mortars running dry.
- Carried reports and beliefs (the CO's picture from the inlet); dawn light rising across the slice (civil twilight 07:08 FKT).

What it needs that does not exist (one line each):
- **Water.** The inlet and the shore must be impassable, with a bank for cover (map format; the terrain sheet for Darwin).
- **Burning scrub.** Gorse set alight by WP and HE: smoke, concealment lost, men driven out. This is a new process; the data sheet is "vegetation fire" (rate of spread of gorse; not reached).
- **Shoulder-fired rocket against a trench** (66 mm LAW / M72): a hit probability at 50-200 m against an embrasure, and its effect on a trench's crew. This is a new weapon row; data sheet "light anti-armour weapons in the bunker role" (M72 FT/TM; not reached).
- **MILAN against bunkers:** same sheet. It is outside this slice but in the same battle.
- **Sniper head shots** as the stopping cause: aimed fire at exposed heads, with officer and NCO selection. Check whether aimed fire is already modelled.
- **A CO's control friction:** reserves held and flanking moves refused. This needs a doctrine knob for "commander holds reserves until X". Report the knob; do not fit it.
- **Peat** soaking up HE and fragments: fragment lethality on soft ground (data sheet "ground and fragmentation").
- **Ammunition resupply arriving with the 2IC ~1 h later:** a reinforcement or resupply arriving at a time does not exist yet.

### 5.9 The proposed bands (pack "1982", standing on "1973")

**Why 1973:** the 1973 pack already carries the closest kit: 7.62 NATO FAL/FN MAG, the M72 LAW, 81 mm
mortars, 105 mm artillery, wire-guided ATGW, dismounted infantry. 1991 adds thermal sights, GPS and
mechanised desert fighting, which Goose Green did not have.

Scenario `goose-green-darwin-hill`. The attacker is A Company 2 Para with Tac HQ; the defender is
the Darwin Hill platoons. Window as in 5.3. Run from ~06:30 FKT (first light) to ~10:30 FKT.

| # | Metric | Label | lo | hi | Grade | Source |
|---|---|---|---|---|---|---|
| 1 | attacker_wins | position taken the same morning | 0.6 | 1.0 | A | VC, DCM, FH |
| 2 | attacker_breaks | A Coy does not break | 0.0 | 0.2 | A/B | VC, MC, BRA |
| 3 | attack_stall_s (new) | time pinned before the restart | 3600 | 10800 | A/B | VC, BRA p. 52, FH |
| 4 | halt_gap_m (new) | gap to the trenches while pinned | 90 | 500 | B/D | BRA p. 48, FH |
| 5 | restart_to_surrender_s (new) | from the restart to the white flags | 300 | 1800 | B/D | FH, BRA p. 53, VC |
| 6 | defender_incapacitated | Argentine killed+wounded on the hill | 25 | 60 | D | FH |
| 7 | defender_kw_share | killed+wounded share of the defenders | 0.35 | 0.65 | D | FH |
| 8 | attacker_incapacitated | A Coy + Tac HQ killed+wounded | 12 | 24 | D/B | FH, BRA |
| 9 | attacker_loss_share | share of A Coy + Tac HQ lost | 0.08 | 0.22 | D | FH |
| 10 | attacker_defender_losses | ratio of attacker to defender losses | 0.15 | 0.6 | D | FH |
| 11 | prisoners_taken | defenders surrendered | 30 | 74 | D | FH (derived) |
| 12 | lead_rush_trenches_taken (new) | trenches taken in the first rush at the gully base | 4 | 9 | D | FH |
| 13 | attacker_mortar_dry_share (new) | runs in which the 2 x 81 mm run dry before the restart | 0.5 | 1.0 | B/C | BRA pp. 48, 52 |

## 6. Long Tan, 18 August 1966 (D Company 6 RAR and the guns of 1st Field Regiment under a New Zealand forward observer)

Written 2026-12-11 by B3's sub-agent "observer", blind to the model (no runs, no panel files). Local
time is "H" (UTC+8), as in the 1966 documents.

**Choice of encounter (3 lines).** Long Tan wins because its core record was reached as page images,
grade A: the 1 ATF Combat Operations After Action Report with the task force log at minute scale
(every fire mission with time and grid) and Maj Smith's D Company report (strength, ammunition by
type, casualties by cause, "50%" of enemy dead to artillery), plus the official history as cited. Runners-up:
Hill 314 at Mortain (rich, but the 230th FA journal and Weiss's book were not reachable online and the
fire is spread over six days, so one attack's call-to-round times would come from memoir); Elsenborn /
Dom Bütgenbach (fire plans known, but FO logs not online); Chipyong-ni, Tumbledown, Coral-Balmoral
(official narratives, no minute log reached); the 1916 Petite Douve raid (a timed barrage, not an observer
adjusting). Long Tan is the one where an observer's adjusted fire, its timing and its effect are all on record.

### 6.1 Why this encounter, and the slice

The held-out test is **observed, adjusted indirect fire in close support of a company in the open**:
a forward observer (Capt Maurice Stanley RNZA, with Bdr Walker and Bdr Broomhall) with D/6 RAR
calling 105 mm fire from 18 guns at Nui Dat 4.6-5.6 km away, plus a US 155 mm battery, onto infantry
assaulting a dispersed company in a rubber plantation, in monsoon rain and failing light, the fire
walked in to 50-100 m of own troops. The simulator has never met fire whose falling point is set by
a man on the ground who must see (or hear) the burst, a radio link that fails, an adjustment loop,
and a regiment massing on one grid. **Slice:** 18 Aug 1966, 15:40-19:10 H (contact to the APC
relief's arrival), a window about 2.0 x 2.0 km centred on the 11 Platoon position, D/6 RAR (108)
against the attacking elements of 275 Regiment and D445 Battalion (some 700 to 2,500, disputed), the
guns at Nui Dat off-map. The APC relief (3 Tp 1 APC Sqn with A/6 RAR) arriving 18:50-19:10 is a
reinforcement at a time, which the map format lacks: the slice for scoring should end at 18:50.

### 6.2 Sources and grades

| key | source | reached? | grade |
|---|---|---|---|
| [ATF] | HQ 1st Australian Task Force, "Combat Operations After Action Report, Operation SMITHFIELD", R723-1-5, December 1966 (Brig O.D. Jackson; to CG II Field Force Vietnam). AWM95 1/4/26, RCDIG1028408, https://s3-ap-southeast-2.amazonaws.com/awm-media/collection/RCDIG1028408/bundled/RCDIG1028408.pdf (catalogue https://www.awm.gov.au/collection/C1373496). Typed pages 1-16 incl. the log (para 12b, serials 1-124) | page image (scans read page by page; PDF pages 2-19) | A |
| [DCOY] | Maj H.A. Smith, "D Coy After Action Report: Operation 'Smithfield'", enclosure to [ATF] (typed pp. 1-8, sketches 1-12), with Lt Col C.M. Townsend's "CO's Comments" | page image (PDF pages 21-32) | A |
| [CUBIS] | Lt Col R.M.C. Cubis (CO 1 Fd Regt 1966), interview by David Chinn, 21 Sep 1989, AWM Sound S00635, transcript https://s3-ap-southeast-2.amazonaws.com/awm-media/collection/S00635/document/9163067.PDF | text | D (participant, 23 years on) |
| [SMITH00] | Harry Smith interviewed 30 Apr 2000, Australians at War Film Archive, https://australiansatwarfilmarchive.unsw.edu.au/archive/htmlTranscript/2571 | text (via fetch tool; short quotes) | D |
| [EKINS] | Ashley Ekins, "A very close thing indeed", Wartime 55, AWM, https://www.awm.gov.au/wartime/55/long-tan | text | B |
| [McN] | Ian McNeill, *To Long Tan: The Australian Army and the Vietnam War 1950-1966* (Official History vol. II), Allen & Unwin 1993 | as cited only (by Wikipedia "Battle of Long Tan", https://en.wikipedia.org/wiki/Battle_of_Long_Tan, page keys e.g. McNeill1993 p.320, 323, 351) | B (as cited, not verified) |
| [McG] | Ian McGibbon, *New Zealand's Vietnam War*, Exisle 2010, pp. 150-155 | as cited only (Wikipedia) | B (not verified) |
| [McA] | Lex McAulay, *The Battle of Long Tan*, Arrow 1986, pp. 30, 52, 56-57, 115-116 | as cited only (Wikipedia) | C (not verified) |
| [VV] | Bindley, Griggs et al., *Vietnam Vanguard*, ANU Press, ch. 12 "Fire Support: 103 Field Battery", https://press-files.anu.edu.au/downloads/press/n6124/html/ch12.xhtml | text | C/D (memoir chapter) |
| [TL] | "Timeline - Battle of Long Tan", https://battleoflongtan.com/timeline/ (no references) | text (paraphrased by the fetch tool) | C/D |
| [OSM] | OpenStreetMap Nominatim, node 5437425449 "Long Tan Cross"; node 5522545751 "Núi Đất" (peak), retrieved 2026-12-11 | data | B for present features |
| — | Stanley's own fire-mission log or report; 1 Fd Regt and 161 Bty war diaries (AWM95 3/6); the 1 ATF radio log in full; Grandin *As told by the commanders* (2004); NZ site vietnamwar.govt.nz (HTTP 403) | **not reached** | — |

### 6.3 The ground

Grid references in [ATF]/[DCOY] are on the 1:50,000 Sheet 6442 I / 1:25,000 6430 IIS (Indian 1960
datum, Everest ellipsoid, MGRS 48P YS). Converted here: UTM inverse on Everest 1830, then the NIMA
three-parameter shift Indian 1960 (Vietnam, near 16°N) to WGS84 (dX +198, dY +881, dZ +317 m).
**Check:** the Long Tan Cross (OSM, placed in 1969 "on the site of 11 Platoon's last stand", AWM
https://www.awm.gov.au/wartime/55/long-tan-cross) converts back to YS 4833 6711; [DCOY] Sketch 2 puts
11 Platoon at "YS484671": 70 m apart. Conversion error is put at ±100 m plus the 100 m resolution of a
6-figure grid.

| point | WGS84 lat, lon | how fixed | likely error (m) |
|---|---|---|---|
| Long Tan Cross (11 Platoon's last stand) | 10.55301, 107.26545 | OSM node 5437425449 (memorial; the present cross is a replica on the 1969 site) | 30-100 |
| 11 Pl position at the main contact, YS484671 | 10.55318, 107.26654 | [DCOY] Sketch 2, converted | 150 |
| 10 Pl when 11 Pl was hit, YS484673 | 10.55498, 107.26655 | [DCOY] Sketch 2 | 150 |
| Coy HQ / 12 Pl at the mortaring, YS480674 | 10.55591, 107.26290 | [DCOY] p.2, [ATF] serial 9 | 150 |
| Coy HQ moved to, GR482674 | 10.55590, 107.26473 | [DCOY] p.2 | 150 |
| 12 Pl reached, YS483673 ("about 150 metres behind 11 Pl") | 10.55499, 107.26564 | [DCOY] p.2 | 150 |
| house cleared 16:00, YS481672 | 10.55410, 107.26380 | [DCOY] p.1 | 150 |
| final company position / LOCSTAT 19 Aug, YS480672 | 10.55410, 107.26289 | [ATF] serial 88; Coy HQ engaged enemy "in area YS480673" | 150 |
| enemy fire base holding 11 Pl, GR475672 (as typed; see 6.7) | 10.55414, 107.25832 | [DCOY] para 10 | 150 (grid doubtful) |
| enemy HMG/MMG firing into Coy area, YS485674 | 10.55588, 107.26747 | [DCOY] p.2 | 150 |
| spur the enemy came down, GR485675 | 10.55678, 107.26748 | [DCOY] para 12 | 150 |
| 11 Pl's first fire-mission target, YS487674 | 10.55587, 107.26930 | [ATF] serials 7-8 | 150 |
| fire came from, YS485669 (11 Pl's left front) | 10.55136, 107.26744 | [ATF] serial 6 | 150 |
| enemy mortar location (airstrike target), YS488661 | 10.54411, 107.27012 | [ATF] serial 21 | 150 |
| D Coy start point (track fork), YS475675 | 10.55685, 107.25834 | [DCOY] p.1 | 150 |
| first contact, YS478673 | 10.55502, 107.26107 | [ATF] serial 2 | 150 |
| casualty LZ (circle of 9 APCs), YS473675 | 10.55686, 107.25652 | [DCOY] p.3 | 150 |
| Nui Dat (the 1 ATF base hill) | 10.55611, 107.22044 | OSM node 5522545751 (peak) | 50 |
| guns (1 Fd Regt: 103, 105, 161 Btys; A/2/35 Arty 155 mm) | within the 1 ATF base around Nui Dat, positions **not located** | gun-area grids not reached | 1,000 |

Note: "NUI DAT feature YS 4868" in [ATF] is the hill north-east of the plantation (10.565, 107.267;
"Nui Dat 2"), not the base hill.

**Range guns to target**, computed from the base hill: 4.6-5.6 km on a bearing of about 090-095°
(11 Pl 5.05 km at 094°; final position 4.65 km at 093°). [McN] p.323 as cited: "5,000 to 6,000 metres";
[SMITH00]: "the guns which were four thousand metres behind us".

**Window:** 2,000 m (E-W) x 2,000 m (N-S), centre 10.5535 N, 107.2650 E; the main enemy axis from the
SE and E toward the company (attack bearing about 300-315°). It holds the start point (W), the final
position, 11 Pl's stand, the HMG spur, the mortar site (S edge). **Map must show:** the rubber
plantation ("five year old rubber plantation containing mostly clean rubber with some undergrowth in
places", [ATF] p.4) in rows (Carl Gustav "along rows of rubber trees" [DCOY] p.7) as open ground with
light canopy, no walls; the house at YS481672; "thick scrubby timber with virtually impenetrable spiky
bamboo thickets" outside the rubber and "thick scrub" to the north ([ATF] p.4; [DCOY] p.3); a "gradual
slope, the final position being a reverse slope position facing SE" ([ATF] p.4); the swollen creek the
APCs crossed (Suoi Da Bang to the east; water not representable). Modern: the plantation has been
replanted and the cross site cleared; roads DT 996 and houses are modern and must be removed; the
1966 rubber was 5 years old (short trees, open canopy) and must be laid as such, not as today's.

**Light and weather.** Computed here (NOAA algorithm, 10.553 N 107.265 E, UTC+8): sunrise 06:41,
sunset 19:08, civil dusk 19:30, nautical dusk 19:55. Moon about 1.8 days old (computed from the mean
synodic month): a thin crescent setting about 1.5 h after the sun, no useful light. [ATF] p.15: "There was
no moonlight at all and it was literally pich dark"; [DCOY] CO's comments: "The night was pitch black
with NIL visibility at ground level". Weather: [ATF] p.4 "The battle was fought in a heavy monsoonal rain
storm which reduced visibility to thirty metres or less during the late afternoon and early evening";
[ATF] p.2 "Low cloud and torrential monsoonal rain prevented recognition of the target or of own troops"
(the airstrike). [DCOY] p.3: "Visibility was about 150 metres but fell to 100 metres when the heavy rain
started about 1730 hrs."

### 6.4 Forces

| side | sub-unit | men | weapons and counts | ammunition | state | source |
|---|---|---|---|---|---|---|
| AUS/NZ | D Coy 6 RAR (Maj H. Smith): Coy HQ, 10, 11, 12 Pl | 108 all ranks (incl. FO party) | L1A1 SLR (the main rifle), M60 MG, M16 (some), 9 mm Owen (OMC), M79; Claymores and M26 grenades "carried but NOT used" | rifle: 3 magazines (60 rds) on the man ("60 rounds in magazines is not sufficient ... scale of magazines be increased from 3 to 8"); expended ~3,500 SLR, 5,000 MG link, 1,500 M16, 300 9 mm, 10 x 40 mm (approx.) | trained regulars and national servicemen, 3 months in country; had patrolled since 11:00 | [DCOY] pp.1, 5-6; [ATF] serial 1 |
| AUS/NZ | 11 Pl (2Lt Sharp, killed; then Sgt Buick) | 28 present; ~10 able at the peak | as above | | | [McN] pp.319-320 as cited |
| AUS/NZ | 12 Pl (sent to 11 Pl 17:15) | about 20 | | | | [TL] (C) |
| AUS/NZ | FO party 161 Bty RNZA: Capt M. Stanley, Bdr W. Walker, Bdr M. Broomhall | 3 | radio on the artillery net (set type not reached) | | | [McN] p.314, [McG] p.150 as cited; [TL] |
| AUS/NZ | 1 Fd Regt RAA: 103 Fd Bty, 105 Fd Bty (RAA), 161 Fd Bty (RNZA, in direct support) | 18 x 105 mm L5 pack howitzer (6 per battery) | 105 mm HE | holdings at 19:26 after the battle: 105 Bty 2,400, 103 Bty 1,300, 161 Bty 1,800 rounds | at Nui Dat, under Maj Honnor (fire control) | [ATF] pp.2, 8; [VV]; [McN] p.323 as cited |
| US | A Bty 2/35 Arty | 6 x 155 mm M109 SP | 155 mm HE | 155-242 (500 approx. per Smith) rounds fired | counter-battery and depth | [ATF] serial 30; [McN] p.351 as cited |
| AUS | relief: A/6 RAR in 3 Tp 1 APC Sqn (later 9-10 M113), B(-)/6 RAR on foot (28 men) | ~100 + crews | .50 cal MGs on M113 | | arrive 18:50-19:10 | [ATF] serials 39-42; [McN] pp.330-338 as cited |
| VC/NVA | 275 Regt (two battalions engaged, third in depth), D445 Provincial Mobile Bn, at least one NVA bn integrated (45 Regt NVA per PW) | 1,500-2,500 estimated in total, ~1,000 engaging D Coy ([McN] p.351 as cited); "700" (Vietnamese participant, as cited); "6 groups of 20-25" around 11 Pl ([DCOY] para 10) | "Almost every man carried an automatic AK or SKS rifle"; RPD LMG, SGM HMG on wheels, 12.7 mm HMG, MG-34, 57 mm RCL, 75 mm RCL, RPG-2, 60 mm and 82 mm mortars | "Personal ammunition was up to 250 rounds, mainly in magazines"; "grenadiers" with 10-12 grenades; all had 2-3 grenades | well equipped, rehearsed fire and movement "without voice or obvious signals" | [ATF] pp.4, 11; [DCOY] paras 10-18 |

### 6.5 The sequence (H = UTC+8)

| time | event | source with quotation |
|---|---|---|
| 15:00 | D Coy advances NE then E from YS475675, two up | [DCOY] p.1: "The Coy covered a frontage of 400 metres and a similar distance in depth." |
| 15:40 | first contact, 6-8 VC at YS478673 | [ATF] serial 2: "1540 hours: D/6 RAR contacted 6 to 8 enemy believed to be local guerillas dressed in khaki at YS 478673" |
| 15:42 | first fire mission logged (on YS458665, 2.5 km W: purpose unclear) | [ATF] serial 3: "1542 hours: Artillery fire mission on YS458665." |
| 16:08 | 11 Pl under heavy fire from its left front | [ATF] serial 6: "1608 hours: 11 Platoon D/6 RAR came under heavy small arms fire from YS 485669" |
| 16:10 | 11 Pl calls for fire on YS487674 | [ATF] serial 7: "11 Platoon D/6 RAR estimated that an enemy platoon was located at YS 487674 and called for artillery fire on YS487674." |
| 16:11-16:12 | Stanley's call; 161 Bty firing | [TL] (paraphrased, C): Stanley calls the mission 4.11pm; 161 Battery "begins firing" 4.12pm |
| 16:16 | fire mission on the called grid | [ATF] serial 8: "1616 hours: Artillery fire mission on YS 487674." |
| 16:19-16:22 | regimental mission requested and fired (all guns) | [McA] pp.56-57 as cited by Wikipedia (not verified): 16:19 request "using all 24 guns"; 16:22 another, adjusting "over an area of 200 metres" by map; [TL]: 4:19 request "initially refused", 4:22 "First Fire Mission Regiment (18 guns)" |
| ~16:26 | ~20 x 82 mm bombs on Coy HQ; CB by 155 mm | [DCOY] p.2: "Approx 20 rounds 82mm mortar fell on the RIGHT flank of Coy HQ Area ... The MFC gave a Mortrep bearing of 2300 mils and the info was passed back by the FO. The mortar ceased to fire after CB, but fired again" |
| 16:30, 16:38 | fire missions YS490672, YS485660 | [ATF] serials 10b, 12 |
| ~16:50 | 11 Pl nearly surrounded; FO talks to the platoon sergeant | [ATF] serial 15 = [DCOY] p.2: "Artillery fire continued to support them, with the FO talking to the Pl Sgt after the Pl Comd was killed. Regrettably, there was some confusion as to exact location of enemy and own troops, and initially fire support was not close, but in fact did untold damage to the enemy in depth." |
| ~17:00 | fire mission YS487669; 17:02 airstrike requested | [ATF] serials 17d, 18 |
| 17:05-17:07 | enemy attacks Coy HQ from E; mission YS480467 80 (8-fig: 4804 6780) | [ATF] serials 19-20 |
| 17:20, 17:24, 17:26, 17:36 | missions YS481669, YS481664, regimental YS486678, YS485669 | [ATF] serials 23-25, 28: "1726 hours: TF Artillery fired regimental fire mission on YS 486678." |
| ~17:25 | ~200 enemy in front of D Coy; artillery within 100 m | [TL] (C) |
| 17:40 | airstrike cannot see the target, bombs dropped elsewhere | [ATF] serial 29a: "Aircraft unable to strike primary target due to low cloud cover and heavy monsoonal rain." |
| 17:45 | regimental mission YS477668; A/2/35 engages the mortar | [ATF] serial 30a: "Artillery engaged YS 477668. Regimental mission, Bty A, 2/35 Arty engaged mortar location." |
| ~17:50-18:15 | fire halted for the helicopters ([EKINS]); 18:00 ammunition dropped | [ATF] serial 33: "1800 hours: 9 Sqn RAAF dropped ammunition to D Company headquarters in a small clearing indicated by coloured smoke."; [EKINS]: "The artillery briefly halted fire while RAAF helicopter crews flew a daring resupply mission." |
| 18:10-18:15 | company concentrated, 11 Pl survivors in | [ATF] serial 34a: "D/6 RAR were concentrated with the exception of 15 dead and missing from 11 Platoon."; [DCOY] p.2 "The time was about 1815 hrs" |
| 18:20-19:10 | repeated assaults, mainly from the SE | [ATF] serial 36: "1820 to 1910 hours: Enemy launched repeated assaults, mainly from the SE, but also from the EAST, NE and SOUTH." |
| 18:32, 18:37, 18:58 | regimental mission YS482671; missions YS485654, YS434675 | [ATF] serials 37, 38, 40: "1832 hours: Artillery regimental fire mission was fired at YS 482671." (YS482671 is about 100-200 m S/SE of the final company position YS480672) |
| 18:32 (C) | Stanley asks fire at 30-50 m; refused at first | [TL] (C); [SMITH00]: "Drop another fifty and back over." / "We consider that is too dangerous." |
| 18:50 | APC troop hits two companies moving to D Coy's rear | [ATF] serial 39: "A cavalry assault caused heavy casualties amongst the enemy who broke contact and withdrew EAST." |
| 19:00-19:10 | B(-) Coy, then CO, A Coy and APCs arrive; enemy breaks contact | [ATF] serial 42: "Enemy broke contact and withdrew Eastward." |
| 19:15-19:35 | missions on the withdrawal route YS493671 | [ATF] serials 43b, 44, 46 |
| 19:26 | gun ammunition state | [ATF] serial 45: "Artillery ammunition state - 105 Fd Bty RAA 2400 rounds, 103 Fd Bty RAA 1300 rounds, 161 Fd Bty RNZA 1800 rounds." |
| 24:00 | day's expenditure | [ATF] serial 64a: "Artillery sitrep advised that 2638 rounds of 105mm ammunition and 155 rounds of 155mm ammunition had been expended between 180001 and 182400 hours." |
| 19 Aug 11:05 | bodies collected | [ATF] serial 88: "Enemy. 113 bodies and 2 WIA collected at this time. ... 13 bodies recovered which accounts for all MIA." |

### 6.6 The quantities

| quantity | value (range) | source | quotation | grade |
|---|---|---|---|---|
| D Coy strength | 108 | [DCOY] p.1 | "D Coy 6 RAR; strength 108 All Ranks." | A |
| duration of action | 15:40-19:10, 3.5 h | [DCOY] p.1 | "1540 - 1910 hrs 18 Aug 66. Duration: 3½ hours." | A |
| call to logged fire mission (11 Pl's first call) | 6 min (16:10 to 16:16); 1 min per [TL] (16:11 to 16:12) | [ATF] serials 7-8; [TL] | see 6.5 | A (log times, the log is HQ 1 ATF's, not the gun line's) / C |
| request to regimental mission | 3 min (16:19 to 16:22) | [McA] as cited | "At 16:19 ... requested a regimental fire mission"; "At 16:22 ..." (paraphrase from Wikipedia) | C, not verified |
| fire missions logged at HQ 1 ATF, 15:42-19:35 | 18 (incl. 5 regimental) | [ATF] serials 3-46 | counted here | A (lower bound: the artillery net carried more) |
| 105 mm rounds fired 18 Aug | 2,638 (day); 2,500 approx. (Smith); 3,198 (McNeill, probably to 19 Aug) | [ATF] serial 64a; [DCOY] para 24; [McN] p.351 as cited | "2638 rounds of 105mm"; "Artillery 2500 rds 105 How 500 rds 155 How" | A / A / B |
| 155 mm rounds | 155 (day); 242 ([McN]); 500 approx. (Smith) | same | | A / B / A(approx.) |
| peak rate, 18 guns | "over 100 rounds per minute" (≈ 5.5+ rds/gun/min) | [EKINS] | "At times, the fire of all 18 guns totalled over 100 rounds per minute." | B |
| mean rate over 16:16-19:15 | ≈ 0.8 rds/gun/min (2,638 / 18 / 180) | computed here from [ATF] | | derived |
| closest fire to own troops | 50-100 m in front of 11 Pl; asked 30-50 m (18:32) | [McN] p.320, [McG] p.155 as cited; [TL] | "50 to 100 metres ... in front of 11 Platoon's position" (Wikipedia paraphrase) | B (not verified) / C |
| first rounds placed | away from 11 Pl, then walked in to 200-300 m | [McG] p.150 as cited | "walking" the fire in "to between 200 and 300 metres" (Wikipedia) | B (not verified) |
| own casualties by own artillery | 1 WIA | [DCOY] paras 23, p.3 | "One WIA was caused by own artillety called in close by Coy Comd."; "at times some rounds fell in the Coy area (but only one WIA from Arty)" | A |
| D Coy losses | 17 KIA, 19 WIA (+3 shock cases); force: 17 KIA, 21 WIA, 1 DOW | [DCOY] paras 21-23; [ATF] para 13 | "17 KIA 19 WIA"; "KIA: 17 WIA: 21 MIA: None DOW: 1" | A |
| cause of own KIA | small arms, mainly head wounds | [DCOY] para 23 | "Own KIA were caused by small arms fire, mainly head wounds; death instantaneous. WIA were caused mainly by SA fire, and by mortar shrapnel." | A |
| 11 Pl | 28 present, ~10 able at the peak; 13 dead found in position next day | [McN] pp.319-320, 345 as cited; [ATF] serial 88 | | B / A |
| enemy dead counted | 245 (body count, by 20-21 Aug); 113 by 11:05 on 19 Aug | [ATF] para 13; [DCOY] para 19; serial 88 | "KIA (BC): 245"; "(It is estimated that the enemy evacuated at least 350 casualties)" | A (count); disputed, see 6.7 |
| enemy losses, other side's figure | 47 killed, 100 wounded | Vietnamese official history as cited by Wikipedia | | C, not verified |
| share of enemy dead near the company to artillery | 50% (and 50% small arms) | [DCOY] para 20 and p.7 | "Enemy casualties in the immediate Coy area were caused by small arms fire (50%) and Artillery fire (50%)."; "there is no doubt that 50% of the dead around the Coy area were killed by SA fire" | A (a commander's estimate) |
| artillery effect in depth | "untold damage to the enemy in depth" | [DCOY] p.2 | see 6.5 | A (qualitative) |
| enemy mortar bombs on D Coy | ~20 x 82 mm at ~16:26 | [DCOY] p.2 | "Approx 20 rounds 82mm mortar" | A |
| small arms expended, D Coy | ~10,300 rounds (≈95 per man) | [DCOY] para 24 | "3500 rds 7.62mm (SLR) / 5000 rds 7.62mm link (MG) / 1500 rds 5.56mm (M16) / 300 rds 9mm (OMC)" | A (approx.) |
| ammunition resupply | 2 UH-1B, 18:00, free drop through the canopy | [ATF] serial 33; [DCOY] p.2 | "dropped the ammunition through the trees 'right into the CSM's lap'" | A |
| visibility | 30 m or less (1 ATF); 150 m falling to 100 m (Smith); 50 m ([McN] p.318 as cited) | [ATF] p.4; [DCOY] p.3 | see 6.3 | A / A / B |
| artillery resupply | 1,000 rounds requested 19:30 (as cited); by Chinook; complete 03:20 | [McA] pp.115-116 as cited; [ATF] serials 53, 71 | "0320 hours: Resupply of gun ammunition completed." | C / A |

### 6.7 What is disputed

- **Number of guns.** 18 x 105 mm ([EKINS] "all 18 guns"; [TL]; Walker as quoted in the press) vs "all 24 guns" ([McA] as cited, i.e. counting the six US 155 mm). Both: 18 x 105 mm plus 6 x 155 mm.
- **Rounds.** 105 mm: 2,500 (Smith, approx.), 2,638 (1 ATF, calendar day 18 Aug), 3,198 ([McN], probably the whole operation to 19 Aug); Smith in 2000: "over three and a half thousand rounds that afternoon". 155 mm: 155 / 242 / 500.
- **Call to first round.** 6 min in the 1 ATF log (16:10 call reported by 11 Pl to 16:16 mission logged at task force HQ: each time is when HQ heard it, so the true delay may be shorter) vs about 1 min in [TL] (16:11 to 16:12, no source). The 15:42 mission on YS458665 is 2.5 km west of the fight, at B Coy's stop point: its purpose is not explained.
- **Enemy losses.** 245 bodies (1 ATF, A) against "no more than 50" (Burstall 1990 as cited) and 47 killed / 100 wounded (Vietnamese history as cited). 245 is a count of bodies over three days in an area shelled also by airstrikes and 155 mm in depth: take killed 47-245.
- **Enemy strength.** 1 ATF: two battalions of 275 Regt plus D445, an NVA battalion integrated; [McN] 1,500-2,500, ~1,000 engaging; Vietnamese participant 700.
- **Visibility.** 30 m (1 ATF), 50 m ([McN]), 100-150 m (Smith).
- **Grid "GR475672"** for the enemy fire base ([DCOY] para 10) lies west of the first contact, behind the company: probably a typing error (an easting of 485 or 487 fits the narrative). "YS 478570" for the APC contact ([ATF] serial 39) is 10 km south: read 478670.

### 6.8 What this encounter tests

Existing mechanisms: rifles/MGs with probability of hit, suppression, morale and breaking (D Coy did not break; 11 Pl held to ~10 able men), culmination of the attack (the assaults of 18:20-19:10 broke), artillery with ballistics (105 mm HE at 4.6-5.6 km), senses (rain, dusk, the canopy that stops smoke), ammunition counts per man (60 rounds on the rifleman; resupply).
Needs that do not exist (one line each, sheet named):
- **An observer who adjusts fire**: target located by the observer's belief (map error, own-position error), first round placed away from own troops then walked in by bounds of 50-200 m; corrections need the burst seen or heard (rain, canopy, dusk). Sheet: indirect fire (call for fire).
- **Call-for-fire delay** by channel: platoon to FO to gun line, battery vs regiment (minutes); a fire mission regiment massing 18 guns on one grid. Sheet: indirect fire.
- **A radio link that can be shot away or lost** (11 Pl antenna, 10 Pl operator hit) and relayed through another man (FO talking to the platoon sergeant). Sheet: communications.
- **Dispersion of 105 mm at 5 km** (range and line probable error) and a danger-close rule (rounds in the company area: 1 WIA). Sheet: indirect fire.
- **Lethality of HE on men standing/advancing in the open vs prone** in a plantation (no cover except trees). Sheet: indirect fire / fragmentation.
- **Gun ammunition at the battery** (holdings, resupply by helicopter) and a cease-fire for aircraft: fire halted ~17:50-18:15. Sheet: indirect fire / logistics.
- **Counter-battery on an enemy mortar** located by a mortar report (bearing 2300 mils). Sheet: indirect fire.
- **Reinforcement at a time** (APC troop at 18:50-19:10) and **water** (the swollen creek): not in the map format; end the scored slice at 18:50.
- **Darkness without moon** after 19:30 and a monsoon sky: light model from cloud and rain. Sheet: senses.

### 6.9 Proposed bands

Pack proposal: **"1966" standing on "1973"** (1973 already has the AKM, FN FAL ≈ L1A1 SLR, FN MAG, M26 and 155 mm M107 HE; 1966 adds the L5 105 mm with M1 HE, M60, M16, RPD, SGM, RPG-2, 57/75 mm RCL, 60/82 mm mortars, rubber plantation ground). Scenario `long-tan-real`; attacker = 275 Regt/D445; defender = D/6 RAR with the guns; scored to 18:50 unless the relief can be added.

| metric | lo | hi | grade | basis |
|---|---|---|---|---|
| defender_holds | 0.7 | 1.0 | A | D Coy held its final position to the relief |
| defender_breaks | 0.0 | 0.2 | A | the company never broke |
| defender_kw_share | 0.25 | 0.40 | A | 36 KW of 108 (D Coy) |
| attacker_incapacitated | 140 | 600 | B | 47+100 (Vietnamese) to 245 counted + 350 estimated evacuated |
| attacker_defender_losses | 4 | 17 | B | ratio of the above to 36 |
| share_attacker_incap_by_indirect (new) | 0.3 | 0.7 | A/D | Smith: 50% near the company |
| call_to_first_round_s (new) | 60 | 420 | A/C | 16:10 to 16:16 (log); 16:11 to 16:12 ([TL]) |
| indirect_rounds_fired (new; 105 mm, slice) | 2,000 | 3,300 | A/B | 2,500-2,638 on the day; 3,198 to 19 Aug |
| indirect_closest_own_m (new) | 30 | 150 | B/C | 50-100 m cited; 30-50 m asked |
| defender_incapacitated_by_own_indirect (new) | 0 | 3 | A | 1 WIA |
| indirect_peak_rounds_per_min (new) | 70 | 145 | B | "over 100" from 18 guns |
| defender_rounds_per_man | 60 | 130 | A | ~10,300 rds / 108, incl. the 18:00 resupply |
| attacker_withdrew | 0.6 | 1.0 | A | broke contact and withdrew east 19:10 (with the APCs) |

### 6.10 Notes for the data sheets: call for fire

Numbers met on call-to-first-round times, adjustment, fire-for-effect volumes and danger-close
distances, Australian/New Zealand field artillery, South Vietnam 1966 (for the indirect-fire sheet).

| quantity | value | conditions | grade | source |
|---|---|---|---|---|
| call (platoon to FO) to fire mission logged at task force HQ | 6 min (16:10 to 16:16) | company in contact, FO with the company, battery in direct support at 5 km, times as logged at HQ 1 ATF | A | [ATF] serials 7-8 (AWM95 1/4/26) |
| call to first rounds, 161 Bty | ~1 min (16:11 to 16:12) | same, unreferenced timeline | C/D | [TL] |
| regimental mission request to fire | ~3 min (16:19 to 16:22) | request "initially refused" by higher HQ | C | [McA] pp.56-57 as cited by Wikipedia; [TL] |
| first round of any shoot | at least 1,000 m from where the observer thought he was; then brought in; a battalion CO could authorise 500 m (interviewer's recollection) | 1 Fd Regt rule, 1966, jungle, map-reading doubt | D | [CUBIS] PDF p.8: "the first round of any shoot had to be delivered at least a thousand metres away from where the observer thought he was"; the interviewer (himself ops officer 1 RAR then): "the CO had authority I think to ... his judgment to bring it to 500 metres" |
| walking in | first rounds away from 11 Pl, walked in to 200-300 m; then 50-100 m in front | | B (not verified) | [McG] p.150, [McN] p.320 as cited |
| adjustment bound | "Drop another fifty and back over." | Smith asking the FO, close fire | D | [SMITH00] |
| adjustment by map | over an area of 200 m using just a map | regimental mission, 16:22 | C (not verified) | [McA] pp.56-57 as cited |
| opening with WP | not used: US WP "ranged about 200 yards differently from HE rounds"; shoots opened with HE | 1966 | D | [CUBIS] PDF p.8 |
| danger close in practice | rounds in the company area: 1 WIA in ~2,500 rounds | 18 Aug 1966 | A | [DCOY] para 23, p.3 |
| closest asked | 30-50 m (refused at first by the fire support coordination centre) | 18:32 | C | [TL] |
| regimental mission (FFE) | 18 x 105 mm (+6 x 155 mm); "Fire Mission Regiment"; 10 rounds per gun = 240 rounds in the 17 Aug counter-bombardment | | B/C | [ATF]; [McA] p.30 as cited ("240 rounds") |
| "Bombard" application | 108 rounds of 105 mm HE per suspect location (18 guns x 6) | night 17/18 Aug, whole regiment | C | [VV] (Griggs): "Each application delivered 108 rounds of HE (high explosive) 105 mm artillery shells onto each suspect location." |
| peak rate of a regiment | over 100 rounds/min from 18 guns | rain, men from the base carrying ammunition | B | [EKINS] |
| day's expenditure | 2,638 x 105 mm + 155 x 155 mm (18 Aug); 3,198 + 242 (operation, as cited) | one company action, ~3 h of close support | A / B | [ATF] serial 64a; [McN] p.351 as cited |
| holdings after the battle | 2,400 / 1,300 / 1,800 rounds per battery (6 guns each) | 19:26 | A | [ATF] serial 45 |
| replenishment | 1,000 rounds asked at 19:30; Chinook; complete 03:20 | | C / A | [McA] as cited; [ATF] serial 71 |
| counter-battery | 155 mm "silenced the enemy 82mm mortars"; mortar located by an MFC mortar report "bearing of 2300 mils" | | A | [ATF] p.2; [DCOY] p.2 |
| range guns-target | 4.6-5.6 km (computed); "5,000 to 6,000 metres" ([McN] p.323 as cited) | L5 105 mm pack howitzer, max range ~10.5 km (not sourced here) | A(computed) / B | |
| first-round rule's reason | "the infantry might not be where they think they are and when you're in the jungle, that's bloody dicey" | | D | [CUBIS] PDF p.8 |

Not reached: Stanley's own log of fire missions (mission numbers, adjustments, rounds per mission);
the 161 Bty and 1 Fd Regt war diaries (AWM95 3/6) for August 1966; the full 1 ATF radio log; McNeill
pp.314-351 in text. These would give rounds per mission and the true gun-line times; the AWM95 3/6
August 1966 diaries are the next thing to fetch (digitised AWM PDFs, scans: read as page images).

## 7. Ranking: cheapest to build against most tested

Cost is what has to exist before the first run would test the rules and not a stand-in. Test is
how many existing mechanisms the encounter exercises, held out, and how well its numbers are
sourced. Each "needs" line points to the dossier's §N.8 and to the docs/42 sheet that holds its
numbers.

| rank | encounter | pack (base) | builds today with | needs first | sources | what it tests that nothing else does |
|---|---|---|---|---|---|---|
| 1 | §5 Goose Green, Darwin Hill | 1982 (1973) | every weapon (FAL, MAG, M72, mortars, 105 mm) in the 1973 pack; trenches; scrub; no water or snow on the slice | a shoulder-fired rocket against a trench (data, not code); burning gorse and the resupply at a time can be left out of the first run | A for the outline (Gazette citations), B/C for times, **D for losses** (one participant, 2025) | culmination and restart: the attack that stopped for 1-3 h against 11-20 trenches and went in again in ~20 min. The thread of docs/27 §7, held out |
| 2 | §1 Rorke's Drift, first assaults | 1879 (1863) | walls and wall outlines (W1's routing), the contact rules (M1), per-man ammunition | the Martini-Henry and the Zulu weapons (docs/42 §12 and the classical spear); a man climbing a 4-ft barricade held from the other side; fire out of loopholes; the building is an outline only (no rooms: the slice ends at the hospital's fall) | **A** (Chard 1879 and 1880, Reynolds, Smith, the Narrative and its plan); rounds fired only C/D | fire against a rush at 500 yd down to arm's length; contact at a wall; the hospital fight as a loss of ground |
| 3 | §6 Long Tan | 1966 (1973) | weapons in the 1973 pack; the rubber as wood; rain as a light/visibility level | an observer who calls and adjusts fire (call delay, bracket, danger close: docs/42 §15); the APC relief cut off by ending at 18:50 | **A** (the 1 ATF report and its minute log, the company commander's report) | a new role: the forward observer; indirect fire as the decider; a company perimeter against a regiment's rushes in rain |
| 4 | §2 Agincourt, the centre | 1415 (classical) | the contact rules (hoplite press), protection by body region | the longbow (docs/42 §11: energy by range, impact angle, perforation by plate thickness); stakes as an obstacle line; mud as going; the heaps of fallen as an obstacle; crowd density | A/B chronicles for the events; numbers disputed by 2-3x (Curry against Rogers, as cited) | missiles against plate; a press of men in mud in a narrowing field; the time the French spent at the line |
| 5 | §3 the Haukila road cut | 1940 (1944) | 1944 weapons and ballistics; night; woods | snow as ground (docs/42 §13: speed by depth, skis), campfires as the only light, the column as a target array | B (Chew, from Lassila's letter: a D base) | ski troops in snow forest; a night assault on a road-bound column |
| 6 | §4 the Waal crossing | 1944 | every weapon; the dike as a wall | **water and boats** (docs/42 §14), the current, smoke that blows away; the north bank's 1944 dike was moved in 2013-16 and must be cut from a pre-2013 source | B (MacDonald) for numbers, C for the dike fight; the 504th's own papers not reached | an opposed crossing: men under fire who cannot fire back |

**Recommendation.** Build §5 and §1 first: both need almost nothing new, and both test the two
mechanisms built today (culmination, contact at a wall) on battles they were not built on. §6
next, because it is the best-documented of the six and brings one new role (the observer) that
docs/42 §15 already prices. §2 waits for the bow; §3 and §4 wait for snow and water in the map
format, each a general feature that will serve many later battles.

## 8. Lechaeum, 390 BC: Iphicrates' peltasts against the Spartan mora

This dossier was written blind to the model: no runs were made and no panel file or model result was read. A research sub-agent of B4 wrote it on 2026-12-11.
**The weak point first.** Only one source describes the action, Xenophon (Hell. 4.5.11-17), and he gives **no clock, no
count of the peltasts or the Athenian hoplites, no distances except the hill's, and one loss figure (about 250
killed)**. Everything below that is not in his text comes from one careful modern reconstruction: A. Konecny,
"Κατέκοψεν τὴν μόραν Ἰφικράτης. Das Gefecht bei Lechaion im Frühsommer 390 v. Chr.", *Chiron* 31 (2001)
79-128. It was read in full, as text from the DAI's open offprint. Konecny made his own map from the
Greek army's 1:50,000 sheets and walked the ground. His times, phase losses and sally distances are **his estimates**,
and he says so ("mangels konziser Angaben bei Xenophon muß hier mit diesen groben Schätzungen operiert
werden", n. 93). They are graded D here, however careful the paper. The source map itself (his Abb. 1) is a page image
that did not come through as text, so the points he lettered A-D are placed here from his prose and SRTM (±300-600 m).

What was **not reached**: Pritchett, *The Greek State at War* II (1974), and Anderson, *Military Theory and Practice in the
Age of Xenophon* (1970), are archive.org lending copies only. Best, *Thracian Peltasts* (1969), and Lazenby, *The Spartan Army*
(1985), were not found as text. Sekunda and Burliga (eds.), *Iphicrates, Peltasts and Lechaeum* (Gdańsk 2014), was not
reached; it contains Konecny's chapter in English, Sekunda on the mora's composition and Bertosa on peltast equipment, and only the
BMCR review of it was read. The brief's "Klio 2001" for Konecny is wrong: the paper is in **Chiron** 31. Polyaenus 3.9
was not reached as text; a CAMWS abstract cites 3.9.22 and 3.9.32 for Iphicrates' combined arms and drill, not for
this action. No javelin mass, frontal area or launch speed was found from a source.

### 8.1 Why this encounter, and the slice

The simulator has not met **light infantry that will not close**. Javelin-men skirmish against a formed body of heavy
infantry on the march, retire before every counter-charge, and come back when the chasers turn. The heavy
infantry cannot reply at range. It loses men on each return from a sally, and its losses come mostly from its unshielded
right side and from the flanks. It drifts to a hill near the sea and breaks when fresh hoplites advance on it. A cavalry
detachment rides with the sallies "with an even front with the hoplites" and achieves nothing. The test is **held out** for:
- J1, javelins: the arced-missile law with a thrown weapon, a shield arc against missiles from the side, and
  protection per body.
- N1, culmination: a formed body under missile attrition with no contact. How long it holds, when it falls back,
  and what breaks it: losses seen, an enemy body approaching, the sea behind.
- docs/41 §2, rout and pursuit: Konecny's reconstruction puts 100-150 of the ~250 dead in the final flight.
- Cavalry (docs/22) used badly, as a role.

None of these rules was built on this ground or on this role.

**Slice in space.** The coastal plain west of Lechaeum, from the slope under Corinth's north-west walls to the sea.
The window is about **3.0 km (E-W) x 3.0 km (N-S)**, centred near **37.922 N, 22.865 E**. It holds:
- Konecny's start point D, on the fan about 500 m west of Corinth's NW corner (about 37.912, 22.855).
- The hill A (about 37.934, 22.861).
- The present shore (about 37.937).
- The Athenian position C, on the first rib west of the city (about 37.910, 22.862).

Lechaeum harbour (37.932, 22.892) lies about 2.7 km east of A, at the window's edge or just outside it. The 12-13 km
march back from near Sicyon is outside the slice.

**Slice in time.** From the first javelins to the flight into the sea and to the boats. By Konecny's estimate that is
about **midday to late afternoon**: "mehrstündig" (p. 84), "mehrere Stunden" (p. 107). Xenophon gives no time.

**Forces in the slice:**
- The Lacedaemonian mora of about 600 hoplites, with their shield-bearers (hypaspistai).
- The Spartan cavalry mora, which arrives during the action (strength not given; Konecny: about 100-120 nominal,
  probably fewer).
- Iphicrates' peltasts of the mercenary corps at Corinth (number not given; modern estimates 1,200-4,000, Konecny about 1,500).
- Callias' Athenian hoplites (number not given; Konecny guesses 500-700).
- Boats from Lechaeum, at the end.

### 8.2 Sources and grades

| Key | Source | Reached? | Grade |
|---|---|---|---|
| [XEN] | Xenophon, *Hellenica* 4.5.1-19 (also 2.4.32, 4.2.16, 4.4.14-17, 6.4.17), Greek: Marchant, OCT 1900; English: C. L. Brownson, Loeb 1918. Perseus, e.g. https://www.perseus.tufts.edu/hopper/text?doc=Perseus%3Atext%3A1999.01.0206%3Abook%3D4%3Achapter%3D5%3Asection%3D15 (English; 1999.01.0205 for the Greek) | text, Greek and English, section by section | A for the sequence (a contemporary with access to Spartan officers, Konecny p. 85); B for the numbers ("about") |
| [PLU] | Plutarch, *Agesilaus* 22, tr. B. Perrin, Loeb 1917 (Perseus "Plut. Ages. 22") | text | C (late, from Xenophon) |
| [PLU-P] | Plutarch, *Pelopidas* 17.2 (mora size by Ephorus, Callisthenes, Polybius) | text | C |
| [DIO] | Diodorus 14.91.2, tr. C. H. Oldfather (Perseus "Diod. 14.91") | text | C (no detail) |
| [NEP] | Nepos, *Iphicrates* 1.3-4, 2.1-3 (Teubner text, Latin, Perseus) | text (Latin) | C |
| [PAU] | Pausanias 3.10.1, tr. Jones and Ormerod 1918 (Perseus) | text | C (says the Amyclaeans themselves were destroyed; garbled) |
| [XAN] | Xenophon, *Anabasis* 3.3.7, 3.3.15, tr. Brownson 1922 (Perseus): javelin-men outranged by slingers, chases | text | A (participant), on range only qualitative |
| [KON] | A. Konecny, "Κατέκοψεν τὴν μόραν Ἰφικράτης. Das Gefecht bei Lechaion im Frühsommer 390 v. Chr.", *Chiron* 31 (2001) 79-128, https://publications.dainst.org/journals/chiron/article/download/935/5319 | text (OCR of the offprint; letter-spacing of the OCR normalised in quotations) | B (careful, peer-reviewed, autopsy of the ground); his reconstructed times, losses by phase and distances D (his own "grobe Schätzungen") |
| [BMCR] | J. Rzepka, review of Sekunda and Burliga (eds.), *Iphicrates, Peltasts and Lechaeum* (2014), BMCR 2017.02.18, https://bmcr.brynmawr.edu/?p=35598 | text | B (for Sekunda's mora strength, as cited, not verified) |
| [CAMWS] | Anonymous abstract, "The Spartan Defeat at Lechaeum", CAMWS 2015, https://camws.org/sites/default/files/meeting2015/Abstracts2015/137.Lechaeum.pdf | text | C |
| [GAR] | E. N. Gardiner, "Throwing the javelin", *JHS* 27 (1907) 249-273, pp. 257-258 (archive.org journalofhelleni27sociuoft, djvu text) | text | B (reports Reffye's and Jüthner's experiments, which are "as cited by Gardiner, not verified") |
| [MOR] | C. Morhange, P. A. Pirazzoli, N. Evelpidou, N. Marriner, "Late Holocene tectonic uplift and the silting up of Lechaion, the western harbor of ancient Corinth", *Geoarchaeology* 27 (2012) 278-283 | abstract only (via search summary; the PDF at ancientportsantiques.com was not opened) | B (as cited, not verified) |
| [OSM] | OpenStreetMap via Nominatim and Overpass, retrieved 2026-12-11: inner harbour way 327916155; churches way 541354933 (Ag. Gerasimos) and way 863200241 (Ag. Konstantinos, Lechaio); coastline ways in 37.925-37.950 N, 22.820-22.905 E | data | B for present features |
| [SRTM] | SRTM 30 m via api.opentopodata.org, retrieved 2026-12-11 | data | B (±5-10 m height; a surface model: buildings and trees included) |
| [PRI] | Pritchett, *The Greek State at War* II (1974), pp. 117-125 on Iphicrates (cited by KON) | **not reached** (archive.org lending only) | B |
| [AND] | Anderson, *Military Theory and Practice in the Age of Xenophon* (1970), pp. 120 ff. | **not reached** (lending only) | B |
| [BES] | Best, *Thracian Peltasts and their Influence on Greek Warfare* (1969), pp. 85 ff. | **not reached** | B |
| [LAZ] | Lazenby, *The Spartan Army* (1985), pp. 7 ff., 150 | **not reached** | B |
| [SEK] | Sekunda and Burliga (eds.), *Iphicrates, Peltasts and Lechaeum* (Gdańsk 2014): Konecny pp. 7-48; Sekunda, "The Composition of the Lakedaimonian Mora at Lechaeum", pp. 49-65; Bertosa, "Peltast Equipment and the Battle of Lechaeum", pp. 113-125 | **not reached** (known only from BMCR) | B |
| [POL] | Polyaenus 3.9 (Iphicrates) | **not reached** (no text found; the CAMWS abstract cites 3.9.22, 3.9.32 on drill and combined arms) | C |

### 8.3 The ground

**Date, clock, light.** Xenophon names the year only through the Isthmian games and the Hyacinthia. Konecny (p. 95, n. 59)
argues for **June 390 BC**, after the grain campaign of April-May. Trümpy (1997, as cited by KON) has high summer. Some
moderns put the battle in 391. Xenophon gives no hour.

Konecny's clock is his estimate:
- The mora left Lechaeum in the morning.
- Lechaeum to Sicyon, about 18 km, takes "vier bis fünf Stunden" (p. 95).
- The mora turned back 4-5 km short of Sicyon and had about 12 km to march back (p. 96).
- The peltasts attacked at about **midday** (p. 97: "wenn die Amyklaier Lechaion am Morgen verlassen hatten, war es
  jetzt Mittag").
- About **14:00** after two sallies and the arrival of the cavalry (p. 102, n. 93).
- The hill was reached in the afternoon (p. 103).
- The fight lasted several hours, and the mora gathered at Lechaeum "am Abend" (p. 107).

Light is not a limit. On a June day at 37.9 N the sun is up from about 04:40 to 19:20 local apparent time (computed here
with declination +22.5 deg; ±10 min).

Weather: rain and hail on the evening two days before ("there had been rain and hail towards evening", Hell. 4.5.4,
Brownson). Konecny (p. 90, n. 46) infers a clear day with good visibility on the day of the battle. That is an inference.

**Points** (WGS84; distances flat-earth, scale 87.8 km per degree of longitude, 111.2 km per degree of latitude).

| Point | lat, lon | How fixed | Likely error |
|---|---|---|---|
| Lechaeum, ancient inner harbour (basin centre) | 37.9320, 22.8919 | OSM way 327916155 "Ancient Inner Harbor of Lechaion" | 100 m (the harbour's fortifications, from which Xenophon may have measured, extend some hundreds of metres; KON n. 33 measures to the western fortification after Carpenter and Parsons) |
| A: the hill "about two stadia from the sea, and from Lechaeum about sixteen or seventeen stadia" | 37.934, 22.858-22.862 (terrace spur at the church of Ag. Gerasimos, OSM way 541354933, 37.9340, 22.8613) | KON p. 87 places it at "eine von Süd nach Nord flach ansteigende ... Erhebung im Gebiet des rezenten Dorfes Lechaion. Die heute von der Dorfkirche eingenommene Erhebung fällt nach Norden hin steil zur Uferterrasse ab", "etwa 3 km westlich des Hafens und 350 m von der Küste". Of the two churches, Ag. Gerasimos fits both distances: 2.70 km from the basin centre and 256 m from the present OSM coastline. Ag. Konstantinos (37.9354, 22.8446), the main church of modern Lechaio, is 4.18 km and 821 m away and does not fit. SRTM: 15-20 m on the spur, falling to 5 m within 100-150 m to the north and to 0 m at 37.937 | 300 m (KON's map not seen; identification by prose and SRTM) |
| C: Callias' hoplites, "not far from the city" | about 37.910, 22.862 | KON pp. 91-93: the lower flank of the first ridge west of Corinth, about 500 m from the walls, a slope of about 10 % | 500 m |
| D: first attack on the mora, on the road to Sicyon | about 37.912, 22.855 | KON p. 92: "auf einem sanften Schuttkegel 500 m vor Korinth"; the road ran between the 30 m and 40 m contours (p. 90). SRTM along 37.912: 30-46 m between 22.840 and 22.863 | 500 m |
| Corinth, the terrace edge under the NW walls | about 37.906-37.908 | SRTM: 45 m at 37.908 rising to 72 m at 37.906 on 22.861 | 200 m |
| Ancient Sicyon (stadium) | 37.9844, 22.7093 | OSM way 461979106 | 300 m |
| Acrocorinth | 37.8913, 22.8735 | OSM way 146863144 | 200 m |

**Distances computed:**
- A to the inner harbour: 2.70 km. Xenophon's 16-17 stades are **2.5-3.1 km** for a stade of 157-185 m; 2.8-3.0 km
  at 177.6 m.
- A to the present coast: 256 m. Xenophon's 2 stades are **310-370 m**.
- D to A: about 2.4 km. KON p. 103, n. 97: "die knapp 2 km bis zum Hügel".
- Lechaeum to Sicyon: 17.1 km in a straight line; KON says about 18 km by the road.
- The turning point, "twenty or thirty stadia" from Sicyon, is **3.5-5.5 km** short of it, so the mora marched about
  12-14 km back before the slice opens.

**Profile** (SRTM along 22.861 E, south to north):
- 110 m at 37.902, below Corinth.
- 72 m at 37.906, then 45 m at 37.908: the scarp.
- 30 m at 37.912.
- 23 m at 37.915, then a smooth plain of 20 to 12 m down to 37.931.
- 15 m on the spur at 37.934.
- 5 m at 37.935-936, then the sea.

East of 22.865 the plain lies below 8 m. The plain is open alluvium today: fields, villages and the Corinth-Patras
road and rail. In antiquity it was farmland. This campaign's grain had been destroyed (Hell. 4.4.19-4.5.1; KON n. 59)
and fruit trees were cut later (Hell. 4.5.10).

**Shoreline change.** The Lechaion basin was raised about 1.2 m by co-seismic uplift. Morhange et al. 2012 (MOR, abstract,
as cited, not verified) date it about 340 BC. A 2018 reply in *Z. f. Geomorphologie* puts it in AD 69-79, and Riddick
(PhD, McMaster 2021) puts the harbour's decline at the 524 and 551/552 AD earthquakes. All three are as cited by a search
summary, not read. On every reading the uplift is **after 390 BC**. So the shore in 390 BC lay inland of today's, by an
amount set by the beach gradient: tens of metres on a steep shingle beach, perhaps 100+ m on a flat one. That is an
estimate (D); no shoreline reconstruction for 390 BC was found. On a steep beach this moves A's distance to the sea from
256 m toward Xenophon's 2 stades, and makes the north face of the spur a former sea cliff or shore terrace, which
KON also describes. The terrace edge in the present SRTM (5-15 m within 100 m) is a usable stand-in.

**What the map must show:**
- The scarp under Corinth (C on its lower slope).
- The gentle plain (fall about 1:100 northward).
- The spur A with its steep north face.
- The beach and the sea (water: the docs/43 K4 map reader).
- The road to Sicyon along the 30-40 m contour.
- Lechaeum's walls to the east, as an exit edge only.

### 8.4 Forces by sub-unit

| Side | Sub-unit | Men (range) | Weapons | Ammunition | State | Source |
|---|---|---|---|---|---|---|
| Lacedaemonian ("defender") | hoplite mora | **about 600** (500-600) | dory (2.5 m) and aspis; pilos helmet; mostly no corslet by 390 (KON p. 109: "Thorakes und andere Körperpanzer ... zählten allerdings schon seit einigen Jahrzehnten nicht mehr zur Standardausrüstung") | none | had marched 25-30 km since morning (KON est.); contemptuous of peltasts (Hell. 4.5.12) | XEN 4.5.12 "the hoplites, who were about six hundred in number" (ὡς ἑξακοσίοις); Sekunda "between 500 and 600 men (with nominal 576 rank and files plus some officers)" (BMCR, as cited); Ephorus 500, Callisthenes 700, others 900 (Plut. *Pel.* 17.2) |
| | of which the youngest 10 year-classes ("τὰ δέκα ἀφ᾽ ἥβης", age 20-29) | **150-200** (KON est.); 25 % of 600 if classes were equal over 40 years of service | as above | | the first sally | KON p. 98, n. 74 |
| | of which the year-classes 10-14 (the 15-class sally adds these) | **about 100** (KON est.), or the youngest 15 classes as a whole (KON reads "the next five"; the Greek "τὰ πεντεκαίδεκα ἀφ᾽ ἥβης" names the first fifteen) | | | the second sally | XEN 4.5.16; KON p. 100 |
| | hypaspistai (shield-bearers, servants) | about 1 per hoplite? (KON p. 95: "etwas mehr als 1000 Hypaspisten" for both sides) | none | | carry the wounded to Lechaeum: "these were the only men in the regiment who were really saved" | XEN 4.5.14; KON |
| | cavalry mora | **unknown**: KON 100-120 nominal, perhaps half present; at Nemea "horsemen of the Lacedaemonians to the number of about seven hundred" for the whole army | horse, spear/javelins (not stated) | | away escorting the Amyclaeans at the start; arrives after the second sally | XEN 4.5.12, 4.5.16, 4.2.16; KON p. 93, n. 50 |
| Athenian and allied ("attacker") | peltasts of the mercenary corps at Corinth (ξενικὸν ἐν Κορίνθῳ), under Iphicrates | **unknown**: "many peltasts" (4.5.12). Estimates: Sage 1,200; Parke 1,000-1,500; Best "possibly several thousand"; Burckhardt 3,000-4,000 (all as cited by KON n. 52); KON about 1,500, most of it engaged. Iphicrates later took 1,200 to the Hellespont | javelins (1-2 each, KON p. 109; re-used when picked up, p. 100), pelta (wicker), sword or dagger; mostly no helmet | not stated; picked javelins up again (KON est.) | trained and drilled (Nep. *Iph.* 2.1-2); ordered to retire before the hoplites came close (XEN 4.5.15) | XEN; KON pp. 93-94 |
| | Athenian hoplites under Callias son of Hipponicus | **unknown**: KON 500-700 (one taxis of about 1,000 at mobilisation, younger classes only) | dory, aspis | | formed "not far from the city"; advance at the end | XEN 4.5.13-14, 4.5.17; KON pp. 94-95 |
| Lacedaemonian | garrison of Lechaeum (allies) in small boats | unknown | | | coast west to opposite the hill | XEN 4.5.11, 4.5.17 |

### 8.5 The sequence with times

The clock is Konecny's estimate (D) throughout; Xenophon has none.

| Time (KON est.) | Event | Source with quotation |
|---|---|---|
| morning | The polemarch leaves the allies on the wall and escorts the Amyclaeans "along past the city of the Corinthians" with the hoplite mora and the cavalry mora | XEN 4.5.11 |
| late morning | At 20-30 stadia from Sicyon the hoplites turn back; the cavalry goes on and is to follow later | XEN 4.5.12: "when they were distant from Sicyon about twenty or thirty stadia, the polemarch with the hoplites, who were about six hundred in number, set out to return to Lechaeum, and ordered the commander of horse to follow after him" |
| about 12:00 | Callias and Iphicrates see the mora unescorted and attack. Callias forms "not far from the city"; the peltasts attack the column on its unshielded side | XEN 4.5.13: "if they should proceed along the road, they could be attacked with javelins on their unprotected side and destroyed; and if they should undertake to pursue, they with their peltasts, the nimblest of all troops, could easily escape the hoplites." 4.5.14: "Callias formed his hoplites in line of battle not far from the city, while Iphicrates with his peltasts attacked the Lacedaemonian regiment" |
| | First losses; the wounded are sent to Lechaeum by the shield-bearers | XEN 4.5.14: "when the Lacedaemonians were being attacked with javelins, and several men had been wounded and several others slain, they directed the shield-bearers to take up these wounded men and carry them back to Lechaeum" |
| | **Sally 1**, the ten youngest year-classes: no one caught; 9-10 killed on the way back | XEN 4.5.14-15: "the polemarch ordered the first ten year-classes to drive off their assailants. But when they pursued, they caught no one, since they were hoplites pursuing peltasts at the distance of a javelin's cast; for Iphicrates had given orders to the peltasts to retire before the hoplites got near them; and further, when the Lacedaemonians were retiring from the pursuit, being scattered because each man had pursued as swiftly as he could, the troops of Iphicrates turned about, and not only did those in front again hurl javelins upon the Lacedaemonians, but also others on the flank, running along to reach their unprotected side. Indeed, at the very first pursuit the peltasts shot down nine or ten of them." (Greek: "ἐξ ἀκοντίου βολῆς", "κατηκόντιζον ἐννέα ἢ δέκα αὐτῶν") |
| | **Sally 2**, the fifteen youngest year-classes: more killed than in the first | XEN 4.5.16: "the polemarch again ordered the first fifteen year-classes to pursue. But when these fell back, even more of them were shot down than at the first retirement." KON p. 101: "Nach einer Strecke von kaum mehr als 200 Metern ging den Schwerbewaffneten der Schwung aus" (est.) |
| about 14:00 | The cavalry arrives; **sally 3** with the cavalry, which keeps level with the hoplites | XEN 4.5.16: "now that the best men had already been killed, the horsemen joined them, and with the horsemen they again undertook a pursuit. But when the peltasts turned to flight, at that moment the horsemen managed their attack badly; for they did not chase the enemy until they had killed some of them, but both in the pursuit and in the turning backward kept an even front with the hoplites." KON p. 102, n. 93 (two o'clock, est.) |
| 14:00 to afternoon | Repeated sallies and losses; the mora moves north a few hundred metres during each sally (KON est.) | XEN 4.5.16: "what with striving and suffering in this way again and again, the Lacedaemonians themselves kept continually becoming fewer and fainter of heart, while their enemies were becoming bolder, and those who attacked them continually more numerous." KON p. 103: "die Mora ging während jedes Gegenangriffs einige hundert Meter nach Norden" |
| afternoon | The mora gathers on the small hill; boats from Lechaeum row west to lie off it | XEN 4.5.17: "Therefore in desperation they gathered together on a small hill, distant from the sea about two stadia, and from Lechaeum about sixteen or seventeen stadia. And the men in Lechaeum, upon perceiving them, embarked in small boats and coasted along until they came opposite the hill." |
| later afternoon | The Athenian hoplites advance; the mora breaks. Some run into the sea; a few escape with the cavalry | XEN 4.5.17: "Then the troops, being now desperate, because they were suffering and being slain, while unable to inflict any harm themselves, and, besides this, seeing the Athenian hoplites also coming against them, took to flight. And some of them plunged into the sea, and some few made their escape with the horsemen to Lechaeum. But in all the battles and in the flight about two hundred and fifty of them were killed." |
| evening / next day | Truce for the dead; Agesilaus hears at the Heraeum | XEN 4.5.7-8 ("the bodies of the dead had been recovered"); KON p. 107 |

### 8.6 The quantities

| Quantity | Value (range) | Source | Quotation | Grade |
|---|---|---|---|---|
| Mora hoplites at the start | about 600 (500-600) | XEN 4.5.12; Sekunda via BMCR | "the hoplites, who were about six hundred in number"; "morai numbered between 500 and 600 men (with nominal 576 rank and files plus some officers)" (BMCR, as cited) | A / B |
| Lacedaemonians killed, whole action | **about 250** | XEN 4.5.17 | "in all the battles and in the flight about two hundred and fifty of them were killed" (περὶ πεντήκοντα καὶ διακοσίους) | A |
| Killed share of the mora | 0.42 (250/600); 0.38-0.50 with 250 ±10 % on 500-600 | derived | CAMWS: "killing approximately 250 out of 600 hoplites, or about 40%" | A (derived) |
| Killed on the return from sally 1 | **9-10** | XEN 4.5.15 | "at the very first pursuit the peltasts shot down nine or ten of them" | A |
| Killed on the return from sally 2 | more than in sally 1 (KON: "vielleicht 15", est.) | XEN 4.5.16; KON p. 101 n. 87 | "even more of them were shot down than at the first retirement" | A (order); D (number) |
| Sallies | at least 3 named (10 classes; 15 classes; with the cavalry), then "again and again" | XEN 4.5.14-16 | "ποιοῦντες δὲ καὶ πάσχοντες τὰ ὅμοια τούτοις καὶ αὖθις" | A (at least 3); D (KON: "noch mehrmals", 2-3 more after the cavalry, n. 97) |
| Men in sally 1 | 150-200 (KON est.) | KON p. 98, n. 74 | "Das waren etwa 150 bis 200 Mann" | D |
| Men in sally 2 | about 100 more (KON's reading) or the first 15 classes (literal) | KON p. 100 | "Etwa 100 Mann machten sich bereit für den erneuten Vorstoß" | D |
| Peltasts caught by a sally | **0** in sally 1 | XEN 4.5.15 | "they caught no one" (ᾕρουν τε οὐδένα) | A |
| Lacedaemonian harm to the attackers, whole action | near nil | XEN 4.5.17 | "unable to inflict any harm themselves" | A (qualitative) |
| Distance a sally chased | within "a javelin's cast" at the start; sally 2 "kaum mehr als 200 Meter" (KON est.) | XEN 4.5.15; 4.4.16; KON p. 101 | 4.4.16: "the peltasts ... did not approach within a javelin's cast of the hoplites; for it had once happened that the younger men among the Lacedaemonians, pursuing even from so great a distance as that, overtook and killed some of them" | A (qualitative); D (200 m) |
| Javelin range, hand thrown and with the thong (amentum, ἀγκύλη) | 20 m by hand, **80 m with the amentum** (Reffye); 25 to 65 m for an inexperienced thrower (Jüthner) | GAR pp. 257-258 | "In the experiments made by General Reffye for the Emperor Napoleon it was found that a javelin which could be thrown only 20 metres by hand could be thrown 80 metres with the amentum. According to Jüthner an inexperienced thrower increased his throw from 25 to 65 metres. These records are with a light javelin." | B (Gardiner), the figures as cited by him, not verified |
| Peltasts' range advantage over hoplites | "einige Dutzend Meter" | KON p. 99 | "Ihre Wurfspeere verschafften den Peltasten einen Reichweitenvorteil von einigen Dutzend Metern" | D |
| Javelins each | 1-2 | KON p. 100, p. 109 (citing Best, Lissarrague) | "Jeder der Leichten hatte zu Beginn des Angriffs einen oder zwei Wurfspeere mit sich geführt" | C/D |
| Losses before the hill | 100-150 killed (KON est.) | KON p. 107, n. 112 | "Etwa 100 bis 150 Mann hatte die Mora bereits verloren" | D |
| Losses in the final flight | 100-150 killed (KON est.), so **0.4-0.6 of all the dead** | KON p. 107 | "Diese letzte Phase des Gefechts kostete weiteren 100 bis 150 Mann das Leben" | D |
| Time from first javelin to the break | "several hours": midday to afternoon (KON est. about 3-5 h) | KON pp. 84, 97, 102-103, 107 | "in einer mehrstündigen Aktion quer durch die Ebene bis auf einen niedrigen Hügel" (p. 84); "Das Gefecht, das mehrere Stunden gedauert hatte" (p. 107) | D |
| Distance driven, D to the hill | about 2-2.4 km | KON p. 103 n. 97; computed here | "die knapp 2 km bis zum Hügel" | D |
| Hill to the sea; to Lechaeum | 2 stades (310-370 m); 16-17 stades (2.5-3.1 km) | XEN 4.5.17 | "distant from the sea about two stadia, and from Lechaeum about sixteen or seventeen stadia" | A |
| Survivors | about 350 alive, about 300 fit (KON est.) | KON p. 107 | "Von den ursprünglich etwa 600 Mann der Einheit waren noch annähernd 350 am Leben" | D |

### 8.7 What is disputed

- **Strength of the mora.** Xenophon: about 600. Sekunda: 500-600 (576 nominal). Ephorus 500, Callisthenes 700, others 900
  (Plut. *Pel.* 17.2). The killed share is therefore 0.38-0.50.
- **Peltasts.** Their number is unknown: 1,000 to 4,000 (KON n. 52). Their losses are never stated. Xenophon's
  "unable to inflict any harm" may be literary, but the sources have no peltast dead at all.
- **The Athenian hoplites.** Their number is unknown (KON 500-700). Whether they meant to attack or only to come closer is
  unknown (KON p. 106). They break the mora without, it seems, contact.
- **The year-classes.** "τὰ δέκα / πεντεκαίδεκα ἀφ᾽ ἥβης" are the 10 or 15 youngest classes (Brownson's note on 2.4.32: "the youngest ten
  year-classes, each year-class including those who reached military age (I.e., the age of 20) in the same year").
  Konecny reads the second sally as the next five classes only, about 100 men. The literal reading is the first fifteen,
  i.e. the young men again plus five more. Their size depends on how many old classes were called up (KON n. 74).
- **Clock and duration.** Xenophon gives none. Konecny gives midday to afternoon, "several hours", and he notes that the
  Anabasis rate (25 stades a day under harassment) would give 3-4 h for the last 2 km, "etwas zu hoch gegriffen" (n. 97).
  The range is 1 to 5 h.
- **Losses by phase.** Konecny reckons about 35 dead by the cavalry's arrival (n. 87), about 100 at the hill (n. 99), and
  100-150 in the flight. These are his estimates.
- **Place of the hill.** Konecny identifies it with the church in the village of Lechaion without coordinates. Here it is
  placed at Ag. Gerasimos (37.934, 22.861), because that point fits both of Xenophon's distances and the other church does
  not. ±300 m.
- **Date.** 390 (Konecny; Xenophon's sequence); 391 in some handbooks. Early summer (June) or high summer.
- **Shoreline.** It has moved seaward since 390 BC by an unknown amount (uplift of about 1.2 m, of disputed date).

### 8.8 What this encounter tests

- **J1, slow arcing missiles (docs/49).** A held-out test of the javelin, which J1 names as "the law is ready, the data
  is not". The test needs:
  - mass, area and Cd for a javelin;
  - aim by elevation at 20-80 m;
  - the arrival angle against the aspis, the pilos and an unarmoured trunk;
  - protection per body, with the aspis's arc of 75 deg covering the left and front but not the right (the "unprotected
    side", τὰ γυμνά).

  The encounter shows whether javelins at a few dozen metres can kill about 250 shielded men over hours, and whether the
  dead come mainly from the flanks and right side and from men scattered by a sally. If J1 gives either far fewer or
  far more than the 9-10 killed in sally 1, that is a finding.
- **N1, culmination (docs/41 §1; classical `[doctrine.hoplite.close_order.culminate]`).** A formed body attacked by
  missiles with no enemy body in contact. The test is whether halt-to-fire, fall-back-100 m-at-a-half and the three-repulse
  retirement do anything sensible when the enemy will not be met. Seen losses 0.26 is a trigger, and the mora took about
  0.15-0.25 before the hill. "Enemy seen level with or behind the centre within 180 m" would fire constantly against
  peltasts on the flanks. The break came on seeing a fresh hoplite body advance, at about 40 % dead (KON).
- **docs/41 §2, rout and pursuit.** The model makes the fight costly and the pursuit cheap. Here, by Konecny's reckoning,
  **0.4-0.6 of the dead fell in the final flight**, by javelins and by drowning, so this is a held-out test of that inversion.
- **M1, close-order contact (docs/29).** Barely used: the sources have no clash of bodies. A melee share near zero is
  itself a test that the contact rules do not invent contact.
- **Cavalry (docs/22).** A held-out role test: cavalry that keeps level with its infantry instead of pursuing. This needs
  doctrine, not physics.
- **I5, attack that stops and renews.** The peltasts' return after each sally is a stop-and-renew cycle, with the side
  roles reversed.
- **Wounds and function (docs/42 §5), and the casualty evacuation by the hypaspists** ("the only men in the regiment who
  were really saved").
- **Senses.** Not a limit (open plain, daylight).

**What it needs that does not exist:**
- A thrown javelin in a pack: mass, frontal area, Cd, launch speed with and without the amentum, stop energy against the
  aspis. No sourced data was reached; Gardiner gives ranges only. Try Bertosa 2014 [SEK] and Pritchett, GSW V (1991), on
  missiles.
- A **peltast role and doctrine**: skirmish order, a keep-out distance ("retire before the hoplites got near them"), turn
  and throw when pursuers turn, and running at the flanks. The classical pack has only the hoplite (docs/29;
  `data/eras/classical/doctrine/hoplite.toml`, `org/roles.toml`).
- **A sally by part of a formed body chosen by age class**, the 10 or 15 youngest. The model has no age or year-class on a
  man; a sally by the front ranks or by a named sub-unit would do.
- Speed and fatigue in a heavy-armed chase: hoplites "scattered because each man had pursued as swiftly as he could".
  Per-man speed and W' exist (classical pack `w_prime_kj`).
- **Casualty evacuation** by non-combatant shield-bearers.
- A **reinforcement on the map at a time** (the cavalry; the Athenian advance) and **boats** off the shore with the sea as
  an obstacle and an exit (water: K4).
- The **mora's unshielded side on the march** (column facing versus threat bearing). The protection arc already does this
  if the men face along the road.

### 8.9 Proposed bands (pack "390bc", standing on "classical")

**Why classical.** The classical pack already holds the hoplite (dory and aspis), the close-order table with culmination,
protection per body with the aspis's arc, M1 contact and the J1 switches. What is new is the javelin (weapon data), the
peltast role and doctrine, Spartan cavalry (docs/22's horse, with a doctrine that keeps level), and the corslet. That
last is a pack fact: for 390 Konecny says the corslet was no longer standard (p. 109), where the classical pack has 0.6
coverage for the fifth century, so the 390bc pack should state its own.

Scenario `lechaeum-mora`. Side "attacker" is Iphicrates' peltasts and Callias' hoplites; side "defender" is the mora and,
from its arrival, the cavalry. It runs from the first javelins (the mora on the road near D, marching east to north-east)
until the mora is gone from the window (dead, in the sea, or off the east edge). Ranges below follow Xenophon where he
speaks and widen to Konecny's reasoning where he does not.

| # | Metric | Label | lo | hi | Grade | Source |
|---|---|---|---|---|---|---|
| 1 | defender_breaks | the mora breaks before reaching Lechaeum | 0.7 | 1.0 | A | XEN 4.5.17 |
| 2 | side_count (side defender, what killed) | Lacedaemonian hoplites killed | 200 | 300 | A | XEN 4.5.17 |
| 3 | side_count (side defender, what killed, share) | killed share of the mora | 0.33 | 0.55 | A/B | XEN 4.5.12, 17; Sekunda via BMCR |
| 4 | side_count (side attacker, what killed, share) | attackers killed per man (peltasts and Athenians) | 0.0 | 0.02 | A (qual.) / D | XEN 4.5.15, 17 |
| 5 | melee_share | share of the mora's dead killed in hand-to-hand | 0.0 | 0.3 | D | XEN 4.5.13-17 (javelins throughout); KON pp. 100, 111 (the disabled finished off at close quarters) |
| 6 | sally_count (new) | sallies (counter-charges by part of the mora) before the break | 3 | 8 | A/D | XEN 4.5.14-16; KON n. 97 |
| 7 | first_sally_return_killed (new) | mora killed during the first sally and its return | 5 | 20 | A | XEN 4.5.15 ("nine or ten") |
| 8 | sally_catch_share (new) | share of sallies that kill or catch any peltast | 0.0 | 0.34 | A/D | XEN 4.5.15 ("caught no one"), 4.5.16 |
| 9 | sally_chase_m (new) | mean greatest distance from the mora reached by a sally's men | 40 | 300 | D | XEN 4.5.15 ("a javelin's cast"); 4.4.16; KON p. 101 (about 200 m); GAR (20-80 m javelin) |
| 10 | defender_break_s (new; the defender's analogue of attacker_break_s) | time from the first javelin to the mora's break | 3600 | 18000 | D | KON pp. 84, 97, 102-103, 107 ("mehrstündig") |
| 11 | rout_loss_share (new) | share of the mora's dead killed after the break (the flight, the sea) | 0.3 | 0.7 | D | KON p. 107 (100-150 of 250); XEN 4.5.17 |
| 12 | defender_retreat_m (new) | net distance the mora's centre moves from the first javelin to the break | 1200 | 3000 | D | KON pp. 92-93, 103 n. 97; computed D to A about 2.4 km |

Notes on the bands:
- #2 is Xenophon's "about 250" widened by ±20 %, with the dead of the flight and the drowned included.
- #3 takes 200-300 killed over 500-600 men.
- #4: Xenophon gives no figure, and his "unable to inflict any harm" (4.5.17) makes a near-zero loss the only reading.
  The band allows 30 dead in 1,500.
- #6 counts sally 1, sally 2 and the cavalry sally, then "again and again".
- #9 runs from the throwing range at the lower end to Konecny's "kaum mehr als 200 Meter", widened.
- #10 is the most uncertain band. Xenophon gives nothing; Konecny reasons from midday to the afternoon, and the march
  rate gives 1 to 5 h.

**What a builder may read before building:**
- the ground of 8.3: the points, the SRTM profile, the road along the 30-40 m contour, the spur A, the shore;
- the forces of 8.4, with the peltasts and the Athenian hoplites as given ranges: choose a value inside the stated
  range from the sources (about 1,500 and about 600) and state it before any run;
- the orders: the mora marches for Lechaeum and its polemarch answers attack with sallies by the youngest men. The
  peltasts attack the unshielded side and retire before hoplites come near. Callias forms on the slope near C and
  advances when the mora is on the hill;
- the cavalry's arrival after the second sally (an event) and the boats' arrival off the hill (an event);
- the weather (clear, June) and the equipment (8.4; javelins, 1-2 each, re-used);
- the start: the mora in column on the road near D, the peltasts formed near C.

The builder must not script the sallies' length, the break, the losses or the retreat to the hill.

**Held out:** every band above (#1-#12). The builder may read none of these quantities for tuning: the dead (total, per
sally, in the flight), the number of sallies, the sally distance, the time to the break, the retreat distance, the
attackers' losses. Also out of bounds for tuning: Konecny's loss-by-phase reckoning (n. 87, 99, 112) and Xenophon's 4.5.15-17
figures.

## 9. Outpost Snipe, El Alamein, 26-27 October 1942 (2nd Rifle Brigade and 239 Battery, 76th Anti-Tank Regiment RA: a ring of 6-pdrs on open ground against tanks and SP guns, from first light to last light)

Written blind to the model (no runs, no panel files), research sub-agent "snipe" of B4, 2026-12-11.
**The weak point first.** None of the three documents of the time that the books are built on was
reached as text: the report of the 1st Armoured Division Committee of Investigation (about a
month after the action), the post-action report by Bird and Marten (with Flower's report), and the
war diaries of 2 RB, 76 A/Tk Regt and 1st Armoured Division (WO 169). Nor was Lt-Col M. E. S. Laws's
Cabinet Office narrative (1953, at Kew). An archive copy of the Bird/Marten account exists at the
University of East Anglia (Zuckerman papers SZ/BSU/1/8/1, 44 pp., with a 10-page appendix), but
only the catalogue entry was reached. What was reached: Lucas Phillips, *Alamein* (1962), as full text
(Sapere Books reissue on archive.org). He compiled his account "mainly from the report of the
Committee of Investigation" and the Bird/Marten report, and he reproduces the committee's sketch
of the guns and wrecks. Also reached: Playfair, *The Mediterranean and Middle East* vol. IV (official
history), pp. 53-57, as full text; the VC citation (*London Gazette* 35790, 20 Nov 1942, p. 5023),
as a page image converted to text (grade A); and Bierman and Smith, *War Without Hate* (2002),
pp. 298-311, as full text. They worked from Turner's IWM lecture, the Laws narrative and the
Marten/Bird account. Hastings, *The Rifle Brigade in the Second World War* (1950), was reached
**only as search snippets** of about 100 characters each (archive.org full-text search on a lending
copy). These include fragments of the committee's conclusion (his Appendix C) and of an Italian
battalion diary. The German divisional war diaries (15. and 21. Pz.Div.) and the Littorio
diary were **not reached**. The enemy side therefore stands on Playfair, the Rommel Papers (as
quoted by Lucas Phillips) and the Italian fragments in Hastings. Every 6-pdr round count before
the evening, and the ammunition held at the start, is **not reached**: no source read gives a
number.

### 9.1 Why this encounter, and the slice

This encounter puts the gun line in the defender's role. The simulator has met that only in drills
and at La Fière (docs/21 §6). About 19 dug-in, towed 6-pdr anti-tank guns stand on featureless
ground with scrub, in a shallow oval about 900 x 400 yd. They are cut off for a whole day and
attacked from three sides by German and Italian tanks and self-propelled guns (in mass, in small
groups, broadside and head-on), at ranges from 30 yd to 1,800 yd. They are shelled all day by HE,
and also by their own armour and artillery. Ammunition runs out, resupply fails, the crews dwindle
to one or two men a gun, and officers man the guns. The position holds until it is ordered out
after dark. The action also tests tank gunnery of the 1942 generation (Pz III/IV "Specials",
Italian M13/M14 and Semoventi) against concealed guns that are seen only when they fire, and
"fire-and-shift" (tanks backing off to hull-down at 800 yd, out of reach of the guns).

**Slice.** In space, a window of **4 x 4 km** centred on the position (9.3). This takes in the
targets the guns engaged at up to 1,800 yd (1.65 km) to the north and the "Hill 37" mound to the
south-west, which was the enemy's observation post and hull-down line. In time there are two scenarios:

- `snipe-day`: from first light, 27 October (~05:30 local; the VC: "continuously attacked from
  5.30 a.m. to 7 p.m."), to last light (~19:30; Lucas Phillips: "When last light came at 7.30").
  This is the unit the committee counted. Its totals (wrecks, guns lost, casualties) are the
  best-graded quantities, and they cannot be split by phase.
- `snipe-evening`: from ~16:45 to ~18:00, the 21st Panzer Division's attack past the north-east
  corner, the 15 Mk IIIs' direct assault, and the end state of ammunition. This is the best-told
  phase (named guns, ranges and counts), on a small enough scale to build first. Its forces at the
  start are stated in the sources: four RA guns on the north-east, two or three RB guns on the north,
  and about ten rounds a gun on the north side.

The night move (23:10-03:45) and the 03:45 night attack are left out. They test night navigation
and the 6-pdr's sights at night, which matter less, and only one engagement is recorded.

Forces in the slice: 2nd Bn The Rifle Brigade (motor battalion, under 300 men in all with
attachments, 13 x 6-pdr), 239 Battery 76th Anti-Tank Regiment RA (6 x 6-pdr), 16 sappers of 7 Field
Squadron RE. Against them: Kampfgruppe Stiffelmayer under Oberst Teege (15th Panzer Division
elements, with XII/133 Battalion of the Littorio's tanks and Semoventi), III/115 Panzer
Grenadiers and 33rd Panzerjäger Battalion; in the evening, about 70 tanks of the 21st Panzer
Division with Italian tanks. 24th and 2nd Armoured Brigades (Shermans, Grants, and Priests of 11th RHA)
stood 1,500-2,000 yd to the east on the Oxalic ridge.

### 9.2 Sources and grades

| Key | Source | Reached? | Grade |
|---|---|---|---|
| [VC] | *London Gazette* Suppl. 35790, 20 Nov 1942, p. 5023: VC citation, Maj (T/Lt-Col) V. B. Turner (https://www.thegazette.co.uk/London/issue/35790/supplement/5023/data.pdf) | page image, text | A (official, of the time; written for an award) |
| [LP] | C. E. Lucas Phillips, *Alamein* (Heinemann 1962; Sapere Books reissue), ch. "Kidney Ridge", section "The Great Stand at 'Snipe'"; map 15 "The guns of 'Snipe' and their victims" (from the committee's report); notes 57-64; Appendix G. Read as the archive.org djvu text of the Sapere edition (item titled "The Battle of El Alamein": https://archive.org/details/the-battle-of-el-alamein_20260329_2358, file `The Battle of El Alamein_djvu.txt`; the ebook has no page numbers, so citations give the section) | text | B (careful secondary; built on the committee report, the Bird/Marten report and interviews with Turner, Bird, Marten, Baer, Atkins, Swann) |
| [PF] | I. S. O. Playfair et al., *The Mediterranean and Middle East* vol. IV (HMSO 1966), pp. 53-57 (https://archive.org/details/med-middle-east-vol-4, djvu text) | text | B (official history) |
| [HAS] | W. H. S. Hastings, *The Rifle Brigade in the Second World War 1939-1945* (Aldershot 1950), the Snipe chapter (pp. ~162-180, plate facing p. 173) and Appendix C, "The Snipe action" (p. ~416) (https://archive.org/details/bwb_KV-749-795, lending only) | **search snippets only** (archive.org full-text API, ~100 characters each; no page numbers except running heads "SNIPE 173", "SNIPE 179", "416") | B (regimental history of the time), but read as fragments: grade each quotation C |
| [BS] | J. Bierman and C. Smith, *Alamein: War Without Hate* (Viking 2002; Penguin as *War Without Hate*), pp. 298-311 and notes to ch. 25 (https://archive.org/details/war-without-hate-the-desert-campaign-1940-1943, djvu text) | text | C (general secondary; their sources are Turner's IWM lecture 13023/4, the Laws narrative and the Marten/Bird account, plus interviews in 2001) |
| [ROM] | *The Rommel Papers* (ed. Liddell Hart, 1953), as quoted by [LP] | as cited by LP, not verified | B |
| [IT] | Italian diary of XII/133 Battalion (Capt. Preve), as quoted by [HAS] | snippets, as cited by HAS, not verified | A (if the diary), read as C |
| [CI] | Report of the 1st Armoured Division Committee of Investigation (Nov 1942) | **not reached** (known through LP and HAS; Lucas Phillips's Appendix G lists it among the "Reports of Committees of Inquiry") | A |
| [BM] | Bird and Marten, account of the action by 2 RB at "Snipe" (1942/43); UEA Zuckerman archive SZ/BSU/1/8/1 (https://archivecollections.uea.ac.uk/sz.bsu.1.8.1) | **not reached** (catalogue entry only: "Extent: 44 pp."; a 10-page appendix) | A |
| [LAWS] | M. E. S. Laws, Cabinet Office narrative of the Snipe action (1953), TNA | **not reached** (as cited by BS) | B |
| [WD] | War diaries: 2 RB, 76 A/Tk Regt, 1st Armd Div, 7th Motor Bde (WO 169); 15./21. Pz.Div., Littorio | **not reached** (no online transcription found; 1st Armd Div WD only as cited by LP n. 64) | A |
| [DCM] | DCM citations for Calistan, Swann, Chard | **not reached**: WWII DCMs were gazetted by name without citation; the recommendations (WO 373) are not online free. The Gazette lists "CALISTON ... D.C.M., M.M." (Suppl. 36427, 17 Mar 1944, p. 1271, from a search snippet) | — |
| [NZ] | NZ official history, *Alamein* (NZETC) | **not reached** (the site refused automated fetches; the NLNZ web-archive copy too) | B |
| [SRTM] | SRTM 30 m via api.opentopodata.org, retrieved 2026-12-11 | data | B (±5 m, which is as large as the relief here) |
| [OSM] | OpenStreetMap Overpass, retrieved 2026-12-11 | data (one query answered; others refused at capacity) | B for present features |
| [AST] | Sun and moon computed here (low-precision series; ±2 min sun, ±15 min moon) | computed | B |

### 9.3 The ground

**Clocks and light.** British times are those of the books. They fit a clock of **UTC+3**
(Egyptian summer time), on three checks. Lucas Phillips has the sun's "huge crimson globe" begin
"to climb" at 7.30 a.m., and the computed sunrise is 04:16 UTC = 07:16 at UTC+3. He has "last
light ... at 7.30" p.m., and the end of nautical dusk is 16:16 UTC = 19:16 at UTC+3. He has the
"pewter" dawn at about 06:15, and the start of nautical dawn is 03:23 UTC = 06:23 at UTC+3. That
Egypt kept UTC+3 in October 1942 is **not verified from a source**. If the clock was UTC+2, every
light reference is an hour out. The Italian diary's clock (9.7) is unknown.

| Event (27 Oct 1942, at 30.835 N, 28.737 E) | UTC | Local (UTC+3) |
|---|---|---|
| Nautical dawn / civil dawn | 03:23 / 03:51 | 06:23 / 06:51 |
| Sunrise | 04:16 | 07:16 |
| Sunset | 15:23 | 18:23 |
| Civil dusk / nautical dusk | 15:47 / 16:16 | 18:47 / 19:16 |
| Moonrise, 26 Oct (moon 93 % lit) / moonset 27 Oct | 17:14 / 07:00 | 20:14 / 10:00 |

The moon on the night of the move was two days past full. The computed moonrise (20:14 local)
disagrees with Lucas Phillips ("The moon not yet being up" at about 22:50; "The moon was now up"
by 23:10). Dust in the air, or a different clock, may explain it; it does not matter for the
daylight slice. The weather is not given as a measure. The texts say hot: "The desert was quivering
with heat", and afternoon heat exhausted Turner. There was a bitter wind before dawn, and dust and
smoke from bursting HE. Mirage was common in this battle ("the stifling hour of the mirage").

**Where Snipe was.** The garrison never reached the Snipe it was ordered to. Lucas Phillips gives
three map references (notes 57, 58, 61) on the British 1942 military grid. The 61st is OCR'd
"36622939" in the text read; it is taken here as **8662 2939** (a "3" for an "8", as elsewhere in
this OCR). The references are converted here as the Egyptian Purple Belt transverse Mercator grid
(Egypt 1907 datum, Helmert 1906 ellipsoid; origin 30 N 27 E; false easting 700 km, false
northing 200 km; EPSG:22993). No datum shift is applied, which may add 100-200 m. **One check
was made**: Lucas Phillips n. 83, "Contour 45, map square 859290", falls on SRTM cells of 41-46 m
in that square. That is consistent, but it is a weak test. A second check (Point 29 against the
square 869301) failed to find a 29 m point (SRTM 15-24 m), and it is not certain which feature that
note names. Wikipedia's coordinate for "Outpost Snipe" (30°40′24″N 28°34′59″E) lies 18 km
further south-west. It has no stated source and is not used.

| Point | WGS84 lat, lon | How fixed | Likely error (m) |
|---|---|---|---|
| **Snipe as held** (the garrison's oval) | **30.8354, 28.7371** | LP n. 61 "At 36622939" read as 8662 2939, Purple Belt converted here; LP: "finished up 900 yards approximately SSE of it" | **300** (100 m grid precision, datum, conversion); **up to 1,000** if the reference was itself written in the 1st Armoured Division's faulty map frame. Playfair: "Subsequent evidence showed the 51st Division's map-reading to have been the [more] accurate" |
| Snipe as ordered | 30.8435, 28.7331 | LP n. 58 "Map ref.: 86582948" | 300 |
| Woodcock (ordered) | 30.8598, 28.7302 | LP n. 57 "86552966" | 300 |
| "Hill 37" (Teege's leaguer and hull-down line) | ~30.833, 28.722 (higher SRTM ground, 35-38 m, 0.8-1.6 km W to SW of the oval) | LP: "an oval mound about three-quarters of a mile in length, seen on the map as a 35-metre ring contour and rising to 37 metres ... to the south-west"; SRTM grid (this work) | 500 |
| Oxalic ridge (24th Armd Bde's hull-down line) | ~1.8-2.0 km east of the oval | LP: "Two thousand yards ahead they saw a strongpoint"; "a void of a mile and a quarter" | 400 |
| 15th Panzer Division's night leaguer | ~1 km north of the oval | LP: "another tank leaguer about 1,000 yards to the northward"; HAS (snippet): "The enemy tanks leaguered about one thousand two hundred yards north- west of Snipe" | 400 |

Computed distances: the position as held is 985 m at 156° from Snipe as ordered (LP: "900 yards
approximately SSE"). The ordered Snipe is 1.8 km south of Woodcock (LP: "about a mile to the
south").

**Relief and cover.** On SRTM the ground in a 4 x 4 km window around the point lies at 24-38 m. A
low patch of 25-27 m lies 200-600 m east of the point, which may be the "shallow oval". Higher
ground of 34-38 m lies 0.5-2 km west and south-west, which is "Hill 37". SRTM noise (±3-5 m) is
the size of the relief, so **SRTM cannot show the fold that hid the guns**: "Most of the edges of
the depression were no more than three or four feet high" ([BS] p. 300). The map must carry the
oval's rim (1-1.5 m), the "faint undulations" and "strips and zones of dead ground" that Turner
noted ([LP]), scattered camel-thorn scrub ("ankle-deep camel thorn", [BS] p. 310), and soft sand that
bogged the guns. LP: "The sand was excessively loose and would not hold to the shape of a trench";
guns "dug themselves into the soft sand in the last shoot ... and had to be pulled out and resited".
The ground beyond the Oxalic ridges "changed suddenly from hard rock to treacherous soft sand and a
scattering of low camelthorn scrub". There was a German engineer-stores dump with dug-outs inside
the position. Wire, and probably a minefield, lay about 250 yd out to the south-west (Flower).

**Changes since 1942.** OSM shows primary roads (one named in Arabic for the "Petroleum road"
turning) and an orchard within 3 km of the point. Land reclamation and new roads have reached
this part of the desert, so present land cover is not 1942's. Bierman and Smith (2002) found the
ground at the oval "still littered with the rusted debris" ([BS] pp. 412-413, "Requiem"), so the
oval was intact then. A 1942 1:25,000 or 1:50,000 sheet ("El Alamein", Survey of Egypt / 512
Field Survey Coy) and the committee's sketch (LP map 15) are the sources the map should be built
from. Neither was reached as an image (LP's map 15 came through only as OCR'd legend text).
Air photos of 1942 are at TNA/JARIC (not reached).

### 9.4 Forces by sub-unit

| Side | Sub-unit | Men (range) | Weapons and counts | Ammunition | State | Source |
|---|---|---|---|---|---|---|
| British | 2 RB motor companies A, B, C | 76 riflemen (of ~90) | rifles, Brens; "the only men armed with the rifle, bayonet and grenade" | small arms adequate at the start ("Water, rations and machine-gun ammunition arrived in sufficient quantities") | 3 days of mine-clearing, little sleep; "Tim Marten ... had not slept for five days" | LP |
| British | 2 RB scout platoons (carriers) | ~60-70 (est., D) | 22 Bren carriers (of 33 on establishment), carrier MGs incl. aircraft MGs | C Coy carriers "having fired 45,000 rounds, had no more ammunition" by 16:00 | 16 carriers wrecked by night | LP |
| British | 2 RB anti-tank company (Bird; Lts Naumann, Toms, Irwin, Holt-Wilson) | ~60-80 (est., D) | **13 x 6-pdr** (16 on establishment: "two of the anti-tank portees had collided") | "far too little ammunition for the 6-pdrs"; **number not reached** | riflemen "had had little practice with it so far" | LP; PF p. 54 |
| British | 239 Bty, 76 A/Tk Regt RA (Lt Baer, 2/Lt Willmore) | ~30-40 (est., D) | **6 x 6-pdr** (11 detachments allotted, "Five of these guns, however, did not succeed in arriving") | "a little ammunition" towed up with the guns | "more experienced with the 6-pdr than the riflemen" | LP; PF p. 54 |
| British | 2 RB MG and mortar platoons | (in the total) | Vickers MGs; 3-in mortars (one platoon) | — | — | LP |
| British | 7 Fd Sqn RE (Lt Graham) | 16 | — | — | casualties "not ascertained" | LP |
| British | FOO, 2 RHA (Capt Noyes) | FOO + signallers | radio to 2 RHA | — | **FOO lost at ~04:00** ("lost his way"); a replacement was "promised, but never arrived" | LP |
| British | **Whole garrison** | **"less than 300"**; ~280 (BS: ~70 casualties = "about 25 per cent") | **19 x 6-pdr** ("thirteen of the Rifle Brigade and six of the 239th Battery R.A.") | — | — | LP; PF p. 54; BS p. 309 |
| Axis | Kampfgruppe Stiffelmayer (Oberst Teege): 15 Pz Div tanks with SP guns, and Italian XII/133 Bn (Littorio; Capt Preve) | — | at night "some thirty-five tanks" seen in the SW leaguer; at 08:00 "about twenty-five German tanks, nearly all ... long-gunned 'Specials'"; at 10:00 "twenty-five to thirty German tanks" and "thirteen M13 tanks" | — | — | LP |
| Axis | XII/133 Bn (Preve) and Semoventi (Major Barone's group) | — | "nineteen M14 tanks, with nine Semoventi (self-propelled 105-mm. guns in M13-tank hulls)" | — | — | HAS (snippet, from the Italian account) |
| Axis | III/115 Pz Gren Regt; 33 Pz Jäger Abt | — | anti-tank guns; a "Russian 7-62 cm self-propelled gun" was among the first kills | — | "resisted strongly" | PF p. 54; LP |
| Axis | 21 Pz Div and Italian tanks, evening | — | "seventy German and Italian tanks, accompanied by self-propelled guns": forward group "thirty Germans and ten Italians", rear group "another thirty Germans"; of these "15 Mark III tanks" were detached against the outpost | — | 21 Pz had come north overnight | LP; BS p. 307 |
| Axis | Artillery and mortars | — | medium artillery; 75 mm; mortars ("almost continuous shell and mortar fire") | — | Hill 37 used as the OP | LP |
| British (outside) | 24th Armd Bde (Shermans, Grants); 2nd Armd Bde with 11 RHA (Priests) | — | shelled Snipe with HE at 07:30 and at ~16:00 | — | withdrew to hull-down on Oxalic | LP |

Enemy totals for the period: "the fit tanks in the D.A.K. fell from 148 to 77, and the Littorio
lost 27" over 26-28 October ([PF] p. 57). The VC gives "not less than 90 German tanks which advanced
in successive waves".

### 9.5 The sequence with times (British clock, probably UTC+3)

| Time | Event | Source with quotation |
|---|---|---|
| 26 Oct 23:00-23:10 | Barrage; the force wheels from 233° to ~270° to follow it | LP: "the barrage was on a bearing not of 233 degrees, but of about 270 degrees ... it was not until ten past eleven ... that the carriers advanced" |
| ~00:15, 27 Oct | Halt after ~3,000 yd; success signal | LP: "when some 3,000 yards had been traversed ... halted the advance"; "The success signal was given ... at a quarter past midnight". VC: "for 4,000 yards"; BS p. 300: "about 2,000 yards"; PF p. 54: "about two miles" |
| to 03:45 | Guns towed and portéed forward; 19 arrive; off-loading done | LP: "making, together with the RA guns, nineteen 6-pdrs in all ... Off-loading was completed by 3.45 a.m." |
| ~03:45 | Night attack by a tank column: Mk IV hit at 30 yd; SP gun knocked out | LP: "hit at a range of thirty yards by Sergeant Brown"; HAS (snippet): "one self-propelled 7.62-mm. gun at two hundred yards' range" |
| ~04:00 | The FOO leaves and is lost | LP |
| 05:45 | Soft vehicles and prisoners go back; **no vehicle returns** | LP: "Pearson returned ... He also was never able to get back to the position" |
| ~06:15-07:00 | **Dawn shoot**: tanks break cover at 600-800 yd; "eight or nine guns" fire; 16 claimed; then the position is shelled, one gun is destroyed and two are damaged | LP: "broke cover at ranges of from 600 to 800 yards"; "Eight tanks and self-propelled guns were destroyed to the north (all being found derelict on the battlefield subsequently) and a further eight were claimed ... of which three were still derelict on the ground a month later"; "Sergeant Saunders was killed and his gun knocked out by a direct hit and two other guns were damaged beyond immediate use" |
| 07:30 | 24th Armd Bde appears 2,000 yd east and shells Snipe with HE | LP: "they promptly opened fire on it with high explosive. Much of the fire fell on 239th Battery" |
| 08:00 | ~25 German tanks go hull-down behind Hill 37; 3 brewed up at 1,100 yd | LP: "brewed up three of them at 1,100 yards" |
| ~08:30 | Shermans join the garrison; "Within fifteen minutes seven Shermans were on fire within Turner's position"; two RA guns knocked out beside them; the armour withdraws | LP |
| ~09:00 | Binks hits a Mk IV at ~1,800 yd with his third shot (immobilised, towed away); Italian infantry seen off by carriers; carriers make one evacuation run, and resupply then fails for the rest of the day | LP: "A Mark IV was clearly visible at about 1,800 yards ... With his third shot Binks hit and halted the tank, which was immediately towed away"; "whenever he attempted to cross the ridge the convoy was immediately lashed with fire" |
| 10:00 | **Two-pronged attack**: 13 M13s against Snipe (4 hit; the rest withdraw); German tanks crossing the southern front at ~1,000 yd broadside: "not fewer than eight German tanks were set on fire" | LP |
| ~11:00 | 13 guns in action; detachments down to 2-3 men | LP: "only thirteen remained in action"; BS p. 304: "By midday there were only thirteen of the battalion's six-pounders left in action" |
| **13:00-13:30** | **Italian attack** from the SW: 8 tanks and Semovente(s) (LP) or 9 M14s with Semoventi (BS); one gun bears (Calistan, Turner, Toms); fire held to 600 yd; Turner wounded; all are knocked out, the last three at ~200 yd | LP: "Turner ordered fire to be held until the enemy tanks were within 600 yards ... Five of the eight tanks and the Semovente were hit very quickly"; "there were only two rounds of ammunition left"; "now within 200 yards ... With three shots he killed all three tanks". HAS (snippet): "the action by Sergeant Calistan's gun in which nine Italian tanks were knocked out took place from 1300 to 1330 hours". VC: "acted as loader and with these two destroyed 5 enemy tanks" |
| 13:30-16:00 | Shelling and mortaring only; officers fall; C Coy carriers out of ammunition at 16:00 | LP: "No further tank activity ... for another three hours"; "By 4 p.m. the carriers of C Company, having fired 45,000 rounds, had no more ammunition" |
| ~16:00 | 2nd Armd Bde and 11 RHA (Priests) shell Snipe | LP: "the most vicious shelling by the 105-mm guns of their Priests" |
| ~16:30-17:00 | ~70 tanks form up at ~1,200 yd | LP: "watched them mustering at about 1,200 yards" |
| **17:00-17:25** | **21 Pz Div's first group** passes the NE sector broadside; 4 RA guns hold fire to 200 yd; "In two minutes a dozen tanks were crippled"; a Mk IV Special reaches 100 yd; Binks's gun destroyed; Pearson's and Brett's guns knocked out; the enemy calls off the attack "twenty-five minutes after he had begun" | LP; BS p. 307: "within minutes they had stopped nine Panzers, some of which were on fire" |
| ~17:30 | **15 Mk IIIs** come at the north side; 2-3 guns bear with "an average of only ten rounds"; fire opens at ~200 yd; 6 knocked out (the last at 100 yd); the other 9 back off to hull-down at ~800 yd; "three rounds each" left; codes burnt | LP: "All four of the leading tanks were knocked out. Two others ... were also knocked out"; "hull-down positions about 800 yards away, whence, immune from the fire of the 6-pdrs"; "now left with only three rounds each". BS p. 308: "Between them they quickly disabled four Panzers". HAS (snippets): "These three guns had an average of ten rounds per gun left"; "About three rounds per gun remained to the guns firing on this front" |
| 17:40 | Brigade promises relief "at dinner time" | LP: "at 5.40 Bosvile himself spoke on the air" |
| 19:30-19:50 | Last light; the tanks pull back; one hit at 1,200 yd with the last rounds | LP: "scoring one hit at 1,200 yards" |
| 21:30 | Breech-blocks removed; relief has not come (4th Royal Sussex misdirected) | LP |
| 22:30-23:15 | Withdrawal ordered and made; one 6-pdr towed out | LP: "At 11.15 ... the gallant company withdrew in good order"; "One 6-pdr was successfully towed out"; BS p. 309: "began to do so by companies at around 10.30 p.m." |

### 9.6 The quantities

| Quantity | Value (range) | Source | Quotation | Grade |
|---|---|---|---|---|
| 6-pdrs in the position | 19 (13 RB + 6 RA) | PF p. 54; LP | PF: "The nineteen 6-pdr anti-tank guns (thirteen of the Rifle Brigade and six of the 239th Battery R.A.) greatly distinguished themselves." | B |
| Men in the garrison | < 300 (est. 260-300) | LP; BS p. 309 | LP: "the whole combined force of riflemen, gunners and sappers in the epic battle now to be fought numbered less than 300" | B |
| Enemy tanks destroyed (burnt or wrecked), committee minimum | **32** (21 German + 11 Italian), plus **3 or 5** SP guns | HAS App. C (snippet); LP; PF n. | HAS: "the minimum number of tanks destroyed was thirty-two, twenty- one German and eleven Italian, as well as three self-propelled guns"; LP: "the minimum number of tanks burnt and totally destroyed was thirty-two — twenty-one German and eleven Italian — plus five self-propelled guns"; PF p. 56 n.: "An official committee of investigation subsequently put the 'bag' of hostile tanks as 22 German and 10 Italian." | A via B (C for the snippet) |
| Enemy tanks knocked out and recovered, committee estimate | 15-20 more; "a grand total of fifty-seven" | LP; BS p. 310 | LP: "certainly another fifteen, perhaps twenty, tanks had been knocked out and recovered, making a grand total of fifty-seven"; BS: "thirty-three Axis tanks, five self-propelled guns ... possibly damaged another twenty tanks" | B / C |
| The same, by the VC citation | ≥ 35 in flames + ≥ 20 immobilised = ≥ 55, of ≥ 90 attacking | VC | "attacked by not less than 90 German tanks which advanced in successive waves. All of these were repulsed with a loss to the enemy of 35 tanks which were in flames, and not less than 20 more which had been immobilised." | A (written for an award, a month before the committee) |
| Caution on claims | — | HAS (snippet) | "It is always difficult to be certain of the 'bag' after a battle against tanks. Two guns often claim the same tank"; "it is quite likely that more were destroyed. Thirty-two is as good a number as any other." | C |
| 6-pdrs lost by last light | 10 wrecked + 5 damaged = 15 of 19; "not more than six" usable; ~8 working before the last attack (BS) | LP; BS p. 308 | LP: "the wreckages of sixteen bren-carriers, several jeeps and ten guns. Five other guns had been damaged; out of the original nineteen, not more than six remained that could be relied upon to engage." BS: "the number of working six-pounders reduced to about eight" | B / C |
| Guns brought out | 1 (RA, Sgt Wood's); the rest had their breech-blocks removed | LP; BS p. 309 | LP: "One 6-pdr was successfully towed out ... that of Sergeant Ronald Wood." | B |
| Defender killed and wounded | **72** (riflemen and gunners, RE not counted); "about seventy ... including ten officers"; "over 100" (1st Armd Div WD); 2 RB alone "ten officers and thirty-eight riflemen" (snippet; whether this means killed and wounded is not certain) | LP; BS p. 309; LP n. 64; HAS | LP: "seventy-two riflemen and gunners had been killed or wounded, to which number were to be added some RE casualties, not ascertained"; LP n. 64: "1st Armd Div. War Diary, however, gives the casualties as over 100." | B (A as cited) |
| Defender killed | **not reached** as a total; named dead in LP include Sgt Saunders, Capt Salmon, Bdr Barnes, Gnr Mercer, Lt Salt "and three men", and three of Binks's detachment | LP | "Except for himself, all his detachment were killed or mortally wounded" | — |
| Officers hit | 10 (BS); in the RB anti-tank company, all platoon commanders but Holt-Wilson | BS p. 309; LP | LP: "all but the last-named were to be hit and knocked out during the coming fight"; Bird (BS p. 310): "I had lost all my officers [one killed and the rest wounded] and all my guns." | B/C |
| 6-pdr ammunition at the start | **not reached** as a number: "far too little" | LP | "as the unexpected events were to prove, there was far too little ammunition for the 6-pdrs" | B |
| 6-pdr ammunition near the end | ~10 rounds a gun on the north side before the 17:30 attack; ~3 a gun after it; the last fired at dusk | LP; HAS (snippets) | LP: "The three guns had an average of only ten rounds of ammunition left"; "now left with only three rounds each" | B |
| Resupply | none after 05:45; the convoy tried "most of the day" | VC; LP | VC: "so isolated that replenishment of ammunition was impossible owing to the concentration and accuracy of the enemy fire" | A |
| Small-arms ammunition | C Coy carriers 45,000 rounds by 16:00, then dry | LP (from Flower's report) | "having fired 45,000 rounds, had no more ammunition" | B |
| Ranges of kills and hits (yards) | 30 (night); 200 (SP, night); 600-800 (dawn, 16 claimed); 1,100 (3 tanks, 08:00); 1,800 (Binks, hit with the third shot, immobilised); ~1,000 (broadside, 10:00); 600 down to 200 (13:00; BS: first shot at 300); 200 down to 100 (17:00, 17:30); 1,200 (dusk, one hit); 800 (hull-down tanks "immune") | LP; BS pp. 305-308; HAS | see 9.5 | B |
| Opening range ordered | 600 yd (13:00); 200 yd (RA, 17:00) | LP | "Turner ordered fire to be held until the enemy tanks were within 600 yards"; "at 200 yards, Baer gave the order to open fire" | B |
| Shots per kill (anecdotal) | Calistan: 3 shots, 3 kills (last three tanks at ~200 yd); Binks: 3rd shot at 1,800 yd | LP | "With three shots he killed all three tanks" | B (anecdote) |
| British tanks lost at Snipe | 7 Shermans burnt within the position in ~15 min (08:30) | LP | "Within fifteen minutes seven Shermans were on fire within Turner's position" | B |
| Gun pits found by the enemy | "never really pin-pointed" | LP | "The gun-pits were never really pin-pointed by the enemy." | B (Turner's view) |
| Concealment | a gun "invisible from fifty paces ahead" | LP | "Wood's gun being invisible from fifty paces ahead" | B |
| Prisoners | 20 (+14 by Flower, lost); VC: 40 | LP; VC | VC: "where 40 German prisoners were captured" | A/B |
| Axis tank losses, 26-28 Oct (whole front) | DAK fit tanks 148 → 77; Littorio −27 | PF p. 57 | "the fit tanks in the D.A.K. fell from 148 to 77, and the Littorio lost 27" | B |

### 9.7 What is disputed

- **The bag.** The committee's minimum of tanks destroyed is 32, read three ways: 21 German + 11
  Italian (LP, HAS) or 22 German + 10 Italian (PF). The SP guns are "three" (HAS) or "five" (LP,
  BS). The total with the knocked-out-and-recovered is 47-57 (LP: 32 + 15-20 = "fifty-seven";
  he adds the 5 SPs to reach 57). The VC, a month before the committee, gives ≥ 35 burnt + ≥ 20
  immobilised. The brief's "between 52 and 57" is **not** a phrase found in any text read. The
  nearest are LP's "fifty-seven" and a citation quoted by HAS: "after inflicting losses on the
  enemy of fifty-seven tanks burnt. 'During this action his superb gallantry was outstanding" (a snippet; whose citation, not seen). Some
  wrecks around Snipe were made by 24th and 2nd Armoured Brigades: BS: "All this quite apart from
  the losses inflicted on the enemy by the British armour"; and the cross-fire at 10:00 and 17:00
  was shared. **Ranges used here: destroyed 25-45; destroyed plus disabled 35-65.**
- **How far they marched and where they stopped.** The distance is 2,000 yd (BS), "about two miles"
  (PF), 3,000 yd (LP) or 4,000 yd (VC). The stop was 900 yd SSE of the ordered point (LP n. 61), or
  "about half a mile" off (BS). The 1st Armoured and 51st Divisions' maps differed by "1,000 yards"
  (LP), and PF holds the 51st's to be the more accurate. Placement error up to 1 km.
- **The 13:00 Italian attack.** It was 8 tanks + 1 or more Semoventi, 6 hit, then 3 (LP: "Five of the
  eight tanks and the Semovente ... three remaining", nine in all). Or 9 M14s with Semoventi, 6 then
  3 (BS). Or "nine Italian tanks ... from 1300 to 1330" (HAS). The VC credits the crew with "5
  enemy tanks". **5-9 vehicles knocked out by one gun.**
- **The Italian diary's clock.** HAS quotes an Italian battalion diary with an attack at "0630
  hours ... 0645 hours——Two tanks of 5 Company hit and immobilized ... 0700 hours.—The battalion
  attacks", and comments that "this account refers to the attack by thirteen Italian tanks
  mentioned in Colonel Turner's account". That attack was at 10:00 on the British clock. Either
  the Axis clock differed by 2-3 h, or HAS's identification is uncertain (he offers "two possible explanations of this. Perhaps the Italians or ourselves";
  the rest was not reached). Not resolved.
- **Casualties.** 72 (LP, from the committee/Bird report) or "about seventy" (BS), against "over
  100" (1st Armd Div WD, as cited by LP). **Range 60-105 killed and wounded.**
- **The ammunition at the start.** Not given. A portée might carry a few dozen rounds. Baer towed
  his guns up "with their detachments and a little ammunition". Whether the guns started with
  20 or 60 rounds each decides when they ran dry. The Laws narrative or the Bird/Marten report
  would settle it (not reached).
- **The 17:00 attackers.** LP has 21st Panzer Division (inferred by Turner: "it is inconceivable
  that the tanks which had been engaging us all day should have been so unwise"). PF has the main
  thrust "by the 21st Panzer Division to the south of 'Snipe'". The count is 40 in the first
  group (LP), or "about seventy ... divided into two groups" (BS).

### 9.8 What this encounter tests

Rules built in the repo today, and what Snipe would show of each:
- **Anti-tank guns (docs/21).** This is the main test: the gun's drill, laying and firing; displacement
  and manhandling in soft sand (guns "dug themselves into the soft sand" and needed carriers with
  tow ropes, which drew fire: "Lieutenant R. M. Salt and three men were killed"); the gun crew
  shrinking until officers lay and load; holding fire to a set range (600 yd, 200 yd); crews driven
  into their slit trench by MG fire and another man taking the gun. The question is how many tanks a
  ring of 19 guns stops before the guns are lost or empty.
- **Tank gunnery by fire-control generation (docs/42 §8).** 1942 German and Italian tank gunners
  against guns they cannot find. The 8-9 Mk IIIs that went hull-down at 800 yd were "immune from
  the fire of the 6-pdrs". HE and MG against gun shields ("bullets were beating like rain upon the
  gun-shield"). The German smoke-then-AP technique against Shermans (LP).
- **Hull-down exposure; fire-and-shift; backing off to ground the enemy cannot see.** Tanks used
  "small, scrub-smudged folds in the ground" and the "brilliant use of ground" by the 15 Mk IIIs.
  Their withdrawal to hull-down at 800 yd is the rule exercised from the attacker's side.
- **Detection by the area a vehicle shows; senses (docs/37).** Here it is the reverse: a 6-pdr
  behind a 1 m rim in scrub ("invisible from fifty paces"), seen only when it fires, and "never
  really pin-pointed". Dust and smoke from HE and burning tanks over the field; mirage; the
  morning sun in the British gunners' eyes from the east.
- **No shot with a friend in the line of fire.** The British armour shelled the garrison twice,
  which is a test the other way: a friend not recognised at 2,000 yd.
- **Crews not at their posts (docs/42 §3).** Detachments in slit trenches between attacks, manning
  the guns as tanks came on; Hill 37 overlooking them.
- **Wounds and function (docs/42 §5); per-man ammunition counts.** Guns run dry; ammunition is moved
  between guns by jeep under fire; the carriers' 45,000 rounds; the last rounds at dusk.
- **A3 one penetration law against cover.** HE against shallow gun pits in loose sand, which "would
  not hold to the shape of a trench".
- **I5 (being built): an order passes when the commander falls; a position giving itself up as a
  body.** Turner and Bird were wounded and command fell to sergeants ("No officer was left on the
  western sector and command fell to Sergeant Brown"). The position did **not** give up. The test
  is that the I5 rule does not make it give up.
- **N1 culmination.** For the attacker: Italian attacks halted after 4 of 13 and 9 of 9 lost; the
  German evening attack "called off ... twenty-five minutes after he had begun", with "half his
  forty tanks halted in confusion"; the 15 Mk IIIs recoiled after 6 of 15. This tests a
  culmination rule for an armoured attack, not a formed body of foot.
- **Suppression today (near misses only).** At Snipe, MG fire from tanks drove crews off guns
  ("Miles was hit and his detachment forced into their slit trench") and men returned. The near-miss
  rule may or may not reproduce it.

What it needs that does not exist (one line each):
- **Resupply that fails under fire**: a supply column that tries to cross 2,000 yd of observed
  ground and turns back. The data sheet would be "resupply under observed fire".
- **Moving ammunition between guns inside a position** (jeep or crawling), with exposure.
- **Soft sand bogging a gun after each shoot** (recoil spade digging in): a gun-state penalty and
  time to re-lay. It would be a ground property on the map.
- **Burning vehicles as smoke sources and as light at dusk**, and wrecks as cover and sniper posts
  ("a gunfight in a junk yard", BS p. 304).
- **Friendly armour and artillery that do not recognise a friendly position**: an IFF failure at range.
- **Recovery of disabled tanks by night** (towing away; the "unspoken truce"): the difference between
  "knocked out" and "destroyed" in the bands needs a vehicle state for "immobilised, recoverable".
- **The 6-pdr's sights at night** ("the 6-pdr's poor sights made night-shooting very chancy"),
  outside the slice.

### 9.9 Proposed bands (pack "1942", standing on "1944")

**Why 1944.** The 1944 pack already carries a 57 mm gun (the US 57 mm Gun M1, the licence-built
6-pdr Mk II) and its APC round, the Pz IV H, towed anti-tank drill (docs/21) and tank gunnery of
the period. 1942 needs the British 6-pdr with the AP shot of October 1942 (not the later APCBC or
APDS; this writer's reading, D), the Pz III J/L (short and long 5 cm), the Pz IV F2 "Special", the M13/40 and M14/41, the
Italian Semovente (LP and HAS say "105-mm"; HAS: "self-propelled 105-mm. guns in M13-tank hulls"; that the
Littorio's were 75/18s is this writer's belief, grade D, to be checked), the Marder (76.2 mm), the Sherman, the Grant and the Bren carrier. A
1940 pack exists (data/eras/1940), but it has no armour of this kind.

Scenario `snipe-day` (27 Oct, ~05:30 to ~19:45 local; window 4 x 4 km centred on 30.8354 N, 28.7371 E):

| # | Metric | Label | lo | hi | Grade | Source |
|---|---|---|---|---|---|---|
| 1 | defender_holds | the garrison holds the position until last light | 0.7 | 1.0 | A | VC; LP; PF p. 56 |
| 2 | attacker_vehicles_lost | enemy tanks and SP guns knocked out by the garrison (destroyed + disabled, incl. recovered) | 35 | 65 | A/B | VC; LP (committee); BS p. 310 |
| 3 | attacker_vehicles_destroyed (new) | enemy tanks and SP guns destroyed (burnt or wrecked beyond recovery) | 25 | 45 | A/B | committee via HAS, LP, PF; VC |
| 4 | defender_guns_lost (new) | 6-pdrs destroyed or unserviceable by last light, of 19 | 11 | 16 | B | LP; BS p. 308 |
| 5 | side_count (defender, kw) | garrison killed + wounded | 55 | 105 | B | LP; LP n. 64 (1st Armd Div WD); BS p. 309 |
| 6 | side_count (defender, kw, share) | garrison killed + wounded per man (of 260-300) | 0.18 | 0.40 | B | same |
| 7 | vehicle_kill_range_q (defender, q=0.5) | median range of the garrison's rounds through enemy armour, m | 180 | 750 | C | LP; BS; HAS (claims by phase, 9.6) |
| 8 | vehicle_kill_range_q (defender, q=1.0) | farthest kill or disabling hit, m | 900 | 1700 | B/C | LP: 1,100 yd, 1,200 yd, 1,800 yd |
| 9 | vehicle_kill_range_q (defender, q=0.0) | nearest kill, m | 0 | 100 | B | LP: 30 yd (night), 100 yd (17:30) |
| 10 | at_rounds_left_per_gun (new) | 6-pdr rounds per serviceable gun at ~17:45 | 0 | 10 | B | LP; HAS |
| 11 | resupply_reached (new) | ammunition vehicles reaching the position 06:00-19:30 | 0 | 0 | A | VC; LP |
| 12 | defender_vehicles_lost | carriers wrecked (of 22) | 10 | 18 | B | LP: "sixteen bren-carriers"; "six bren-carriers out of the twenty-two" left |

Scenario `snipe-evening` (~16:45 to ~18:00; same window; the garrison as it stood at 16:45: four RA guns on
the north-east, two to three RB guns bearing north, ~10 rounds a gun on the north side, crews at 2-3
men; the attack by ~40 tanks in a first group past the north-east corner, then 15 Mk IIIs at the
north side):

| # | Metric | Label | lo | hi | Grade | Source |
|---|---|---|---|---|---|---|
| E1 | defender_holds | the position is not overrun | 0.7 | 1.0 | A/B | LP; BS; VC |
| E2 | attacker_vehicles_lost | tanks and SP guns knocked out in the first group's pass (RA guns + RB left) | 9 | 16 | B/C | LP ("a dozen", plus Pearson's "Three tanks and a self-propelled gun"); BS p. 307 ("nine") |
| E3 | attacker_withdrew | the first group calls off within 30 min of opening fire | 0.6 | 1.0 | B | LP ("twenty-five minutes") |
| E4 | units_lost (attacker, the 15-tank group) (new scope) | Mk IIIs knocked out in the assault on the north side | 4 | 7 | B/C | LP (6); BS p. 308 (4 + Swann's) |
| E5 | vehicle_kill_range_q (defender, q=0.0) | nearest kill, m | 60 | 185 | B | LP, BS: "100 yards" |
| E6 | vehicle_kill_range_q (defender, q=0.5) | median kill range, m | 90 | 280 | B | LP: fire opened at 200 yd; kills at 200-100 yd |
| E7 | defender_guns_lost (new) | 6-pdrs knocked out in the phase | 2 | 5 | B | LP (Binks, Pearson, Brett; Miles's crew driven off) |
| E8 | at_rounds_left_per_gun (new) | rounds per firing gun on the north side at 18:00 | 0 | 6 | A/B | LP; HAS ("About three rounds per gun") |

**What a builder may read before building.** The ground of 9.3: the point and its error, the oval
of 900 x 400 yd with a rim of 1-1.5 m, the scrub, the soft sand, Hill 37 to the SW, the Oxalic ridge
2,000 yd east, and the wire 250 yd SW. The forces of 9.4 and their state at the slice start. The
orders: "last man, last round"; hold as the 24th Armoured Brigade's pivot; all-round defence by
company sectors. The equipment: 6-pdr, Bren carriers, Vickers. The weather and light of 9.3
(clear, hot, dust and smoke; sunrise 07:16, last light ~19:30 local). The start positions: guns
sited at night for all-round defence, re-sited at dawn. The FOO lost (no artillery support).
Resupply tried and turned back. The friendly shelling at 07:30 and ~16:00. The enemy's arrivals:
the times, directions and strengths of each attack in 9.5 (inputs, as the
attacker's plan). The enemy's medium artillery and mortars firing all day from Hill 37's observation.

**Held out.** Every band above: the bag of tanks (knocked out and destroyed), the guns lost, the
casualties, the kill ranges, the rounds left, whether resupply arrived, whether the position held,
the phase counts of the evening. None may be tuned to. The per-attack kill counts in 9.5 (16 at
dawn, 3 at 08:00, 4 + 8 at 10:00, 9 at 13:00) are part of the held-out record too. They are not
inputs.

## 10. The canal bridge at Bénouville, 6 June 1944: the coup de main and the first counter-attack

Written blind to the model (no runs, no panel files, no render output), research sub-agent "benouville" of B4,
2026-12-11. **The weak point first.** Major Howard's own report (the notes he wrote at about D+14; ParaData
media article 11050 "Pegasus Bridge 'coup de main' Report by Major Howard") was **not reached**: ParaData gave
HTTP 404 to the fetch, and the search result shows it as page images only. The glider pilots' reports
(Wallwork and others), the 6th Airborne Division report on operations, the 716th Infantry Division's report of
23 June 1944 (seen only as cited by Stacey), and the German armour's own records were **not reached**. The
detailed books (Ambrose, *Pegasus Bridge*, 1985; Shilleto, *Pegasus Bridge & Merville Battery*, 1999; Barber,
*The Pegasus and Orne Bridges*, 2009) are lending-only on archive.org, so their text could not be read. What
was reached as text:
- the 2nd Ox & Bucks war diary (TNA WO 171/1357), with its Appendix A "Coup de Main Party", as transcribed
  on the Pegasus Archive (A);
- the war diaries of 6th Airborne Division HQ (WO 171/425) and 5th Parachute Brigade (WO 171/595), same site (A);
- a letter from Howard of autumn 1944 printed in the regimental journal of November 1944, reproduced by the
  regimental museum (A, participant, of the time);
- the official accounts: Ellis, *Victory in the West* I (1962) pp. 150-151 (B); Stacey, *The Victory
  Campaign* (1960) pp. 91-93 and ch. VI, which cites the 716th Division report (B); and *By Air to Battle*
  (HMSO, 1945), the official account of the airborne divisions, which quotes Howard and Gondrée (B);
- Fowler, *Pegasus Bridge: Bénouville D-Day 1944* (Osprey Raid 16, 2010) (C). Fowler prints 5 Para Bde
  Operation Order No 1 Appendix A, the orders to Howard (A, as reproduced), Sgt Thornton's MM citation (A, as
  reproduced), the load table by glider, and veterans' memories (D, as quoted).

The German side rests on the British order's intelligence estimate, one sentence of the 716th Division report
cited by Stacey, and memories. **The vehicle hit by the PIAT is not identified.** The sources call it:
- "tanks" (war diary);
- "three old French tanks" (*By Air to Battle*);
- a "Mk IV" (Thornton, as quoted by Ambrose via Fowler);
- "an armoured carrier" (Thornton's MM citation);
- perhaps a half-track of an engineer company (Fowler's own suggestion).

### 10.1 Why this encounter, and the slice

**What is new to the simulator.** Gliders land at night within tens of metres of a defended bridge. The
defenders are a small, not fully alert garrison. Three things decide the first minute:
- whether the sentries take the crash for an attack or for falling aircraft wreckage;
- grenades into the bunker that holds the firing point for the demolition;
- a rush across an 80 m bridge into fire.

In the first minutes all three platoon commanders at the canal bridge are hit. One is killed on the bridge,
and command of another platoon passes to a corporal. The bridge is held. Within one to two hours German
vehicles probe down the road from Bénouville to the T-junction, 270 m west of the bridge. One PIAT shot from
about 30 yd stops the leading vehicle and the rest withdraw.

**What it tests**, from rules built elsewhere:
- hearing and light at night (docs/37, H1-H14);
- a defender's surprise;
- the 1944 close fight with grenades and SMGs;
- a launcher against a vehicle at close range;
- an order passing on when the commander falls (I5).

**Slice in space.** A window of 700 m (W-E) × 600 m (S-N). Its centre is at WGS84 49.2422 N, 0.2757 W
(between the landing zone and the T-junction). It runs from the pond at the south end of LZ-X (49.2410,
-0.2732) to beyond the T-junction and the mairie (49.2435, -0.2782). The Le Port church (49.2466, -0.2759) is
just outside it; widen the window to 900 m N-S if the church matters. The river bridge at Ranville (about 540 m
east of the canal bridge) is a separate, cheaper slice: one platoon arrives, a few rounds are fired and two 2-in
mortar bombs fall, the bridge is taken, and the German commander's half-track is ambushed later. It is
mentioned below only where it touches the canal bridge.

**Slice in time.** Local clock, British Double Summer Time = UTC+2 (Ellis p. 150: "the Allies were using
double summer-time"). German summer time in 1944 was also UTC+2, so the German and British clocks agree; this
comes from the tz database and was not checked in a source. The slice runs from 00:16 (first glider at rest;
the sources give 00:15-00:25, §10.7) to about 02:30, when the first vehicle has been knocked out and the rest
have withdrawn, before 7 Para arrives in strength (02:30-03:30).

**Forces in the slice.**
- British: three Horsa loads at the canal bridge, 84 passengers and 6 pilots (§10.4). Later 17 Platoon (one
  load of 28) arrives from the river bridge and is sent to the T-junction with the only working PIAT.
- German: the canal bridge part of a garrison of "about 50" for both bridges, then two or three armoured
  vehicles of unknown type.

### 10.2 Sources and grades

| Key | Source | Reached? | Grade |
|---|---|---|---|
| [WD] | War diary 2nd Bn Oxf & Bucks LI, June 1944, TNA WO 171/1357, incl. Appx A "Coup de Main Party", transcription on the Pegasus Archive (https://pegasusarchive.org/normandy/war_2ndOxBucks.htm) | text (transcription; the transcriber marks the take-off time "[2354 hrs??]") | A (unit document; the appendix was written after the event, date not given) |
| [DIV] | War diary HQ 6th Airborne Division, June 1944, TNA WO 171/425 (https://pegasusarchive.org/normandy/war_divhq.htm) | text (read through the fetch tool; quotations short) | A |
| [BDE] | War diary 5th Parachute Brigade, June 1944, TNA WO 171/595 (https://pegasusarchive.org/normandy/war_5thBde.htm) | text (as [DIV]) | A |
| [OO] | 5 Para Bde Operation Order No 1, Appx A, orders to Maj R. J. Howard, as reproduced in [FOW] pp. 22-24 | text of the reproduction | A as reproduced (C carrier) |
| [HL] | Howard, letters printed in the Ox & Bucks LI Quarterly Journal, Nov 1944, reproduced by the Soldiers of Oxfordshire Museum (https://www.sofo.org.uk/?p=7760) | text | A (participant, months after) |
| [MM] | Sgt C. Thornton, MM citation, as reproduced in [FOW] p. 45 | text of the reproduction | A as reproduced (the original is in TNA WO 373, not reached) |
| [ELL] | L. F. Ellis, *Victory in the West* I, HMSO 1962, pp. 150-151 (https://archive.org/details/victory-west-vol-1, djvu text) | text | B |
| [STA] | C. P. Stacey, *The Victory Campaign*, Ottawa 1960, pp. 91-93 and ch. VI (https://ibiblio.org/hyperwar/UN/Canada/CA/Victory/Victory-5.html, …/Victory-6.html) | text | B (cites the 716 Inf Div operations report of 23 June 1944) |
| [BATB] | Ministry of Information, *By Air to Battle*, HMSO 1945, pp. 5-7, 76-79 (https://archive.org/details/byairtobattle, djvu text) | text | B (official account of 1945; quotes Howard and Gondrée) |
| [FOW] | W. Fowler, *Pegasus Bridge: Bénouville D-Day 1944*, Osprey Raid 16, 2010 (https://archive.org/details/pegasus-bridge-benouville-d-day-1944, djvu text) | text | C (quotes veterans: D as quoted) |
| [PA] | Pegasus Archive, "The Bénouville and Ranville Bridges" and "Major John Howard" (https://pegasusarchive.org/normandy/depth_bridges.htm, …/john_howard.htm) | text | C (compiled from Ambrose and others; used only as a pointer and for quoted memory) |
| [OSM] | OpenStreetMap, ids in §10.3, Overpass query 2026-12-11 | data | (positions) |
| [HOW-R] | Howard's report, about D+14, ParaData media/article/11050 | **not reached** (HTTP 404; it appears to be page images) | (A if reached) |
| [GP] | Glider pilots' reports (Wallwork, Boland, Barkway), Glider Pilot Regiment | **not reached** (no transcription found; only memories as quoted by [FOW]) | — |
| [6AD] | 6th Airborne Division report on operations in Normandy | **not reached** (searched Pegasus Archive and archive.org; not found as text) | — |
| [716] | 716 Inf Div operations report, 23 June 1944 | **not reached**; one sentence as cited by [STA] | B as cited |
| [AMB], [SHI], [BAR] | Ambrose 1985; Shilleto 1999; Barber 2009 | **not reached** (archive.org lending only, text 401) | C/B |
| [LG] | *London Gazette* notices (Howard DSO, Thornton MM, Wallwork DFM) | **not tried**: Gazette notices of these WWII awards carry names, not citations | — |
| [CdM] | cheminsdememoire.gouv.fr, "Pegasus Bridge" (bridge dimensions, widening) | **not reached** (DNS failure); seen only as a search summary | as cited, not verified |

### 10.3 The ground

**Light.** Computed with a low-precision lunar and solar series (accuracy about 0.3°; script
`scripts/benouville/moon.py`) for 49.2424 N, 0.2742 W:

| Local (UTC+2) | Moon altitude, azimuth | Moon lit | Sun altitude |
|---|---|---|---|
| 00:16 | 22.5°, 164° | 0.99 | −14.5° |
| 01:00 | 23.6°, 175° | 0.99 | −16.9° |
| 02:00 | 23.1°, 190° | 0.99 | −18.1° |
| 02:30 | 21.9°, 198° | 0.99 | −17.8° |

The moon was almost full, low in the south, and the sky was astronomically dark throughout. Ellis (p. 150)
gives sunrise at "about five minutes to six" and "dark till about five o'clock". There was cloud:
- [BATB] p. 76 has "patchy cloud" at 4,000-5,000 ft;
- the pilots remembered "Clouds covered the moon" ([FOW] p. 29, D as quoted);
- on the ground Gondrée saw a sentry's face "clearly visible in the moonlight" ([BATB] p. 5), and Smith saw
  his wrist "in the moonlight" ([FOW] p. 39).

Flares were fired:
- a German sentry fired one: "a red warning flare" ([FOW] p. 38), "fire a warning flare into the sky a
  split-second before he was shot" ([PA]);
- by about 01:00-01:30 Gondrée saw "a number of flares burning in the sky, so that I could see quite plainly"
  ([BATB] p. 6).

Moonlight, partly clouded, with flares later on: the illumination runs from about 0.01 to 0.1 lux (H5 anchors)
and should be stated per phase.

**Points** (WGS84; distances are flat-earth within the window, error under 1 %):

| Point | lat, lon | How fixed | Likely error |
|---|---|---|---|
| Canal bridge, east end (modern bridge) | 49.242238, −0.273709 | OSM way 30319467 ("Pegasus Bridge", movable) | 5 m for the modern bridge; the 1944 east abutment may differ by 5-15 m (canal widened, see below) |
| Canal bridge, west end (modern) | 49.242556, −0.274729 | same way | as above |
| Glider 91 (Wallwork; Howard, Brotheridge, 25 Pln) | 49.241644, −0.273572 | OSM node 1707314535, memorial stele, "landed on this spot … at 0016 hours" | 20-40 m (a marker, not a survey; sources put the nose at the wire, 20-50 yd from the bridge) |
| Glider 92 (Boland; Wood, 24 Pln) | 49.240955, −0.273245 | OSM node 1707314687, stele, "0017 hours" | 20-40 m |
| Glider 93 (Barkway; Smith, 14 Pln) | 49.241251, −0.273499 | OSM node 1707314569, stele, "00:18 hours" | 20-40 m |
| Pond where L/Cpl Greenhalgh drowned | about 49.2410, −0.2732 (way centre) | OSM way 514226445 (natural=water); plaque node 13535825246 | 10 m (the pond still exists) |
| Café Gondrée (west bank, south of the road) | 49.242362, −0.275016 | OSM way 128916122 | 5 m |
| T-junction: the bridge road meets the Caen–Ouistreham road (today a roundabout of D514/D35/Avenue du 5 Juin 1944) | about 49.24350, −0.27820 | OSM junction nodes 31773532-31773550 (the roundabout); the mairie, OSM way 489749364, is at its SE corner, 49.243084, −0.278201 | 20 m (the 1944 junction lay inside today's roundabout) |
| Bénouville war memorial (damaged in the fight, [FOW] p. 44 caption) | 49.243087, −0.277700 | OSM node 1700323861 | 5 m |
| Le Port church (Fox "inside the church … gateway", [FOW] p. 44; which church is uncertain) | 49.246638, −0.275945 | OSM way 109430172 | 10 m |
| River (Horsa) bridge, glider 96 stele | 49.240503, −0.267362 | OSM node 4408859563, "landed north west of this bridge" | 30 m |
| Original 1934 bridge (moved, now in the Mémorial Pegasus) | 49.242733, −0.271089 | OSM way 220507364 | not the 1944 position |

Distances, computed:

| From → to | Distance | Bearing |
|---|---|---|
| Glider 91 stele → bridge east end | 67 m | 351° |
| Glider 93 stele → bridge east end | 111 m | — |
| Glider 92 stele → bridge east end | 146 m | — |
| Glider 91 → glider 93 | 44 m | — |
| Glider 91 → glider 92 | 80 m | — |
| Bridge east end → west end (modern bridge) | 82 m | — |
| Bridge west end → café | 30 m | — |
| Bridge west end → T-junction | 273 m | 293° |
| Bridge centre → river bridge | about 540 m | — |
| T-junction → Le Port church | 385 m | — |

The landing distances in the sources:
- [WD]: "within 20x of Benouville Br." (x = yards, 18 m);
- [BATB] p. 76: "within forty-seven yards of the swing bridge" (43 m);
- [OO] and [BATB] p. 76: briefed "within fifty yards of the east end";
- [FOW] p. 35: "150ft from the bridge" (46 m) and "the 30yds to the bridge";
- [ELL] p. 150: "The nose of the first was in the barbed wire round the German post guarding Bénouville
  bridge and the second and third within a hundred yards."

The stele lies 67 m from today's east end. Take the nose of glider 91 at **18-67 m** from the bridge's
east end. Gliders 92 and 93 were 40-100 m behind it.

**Defences** ([OO]; [FOW] pp. 13, 29-31; memory where marked):
- on the east bank, an MG bunker "just north of the bridge, on the east side";
- an anti-tank gun in a concrete Tobruk across the road from it, unmanned at the landing ([FOW] p. 29, C);
- zigzag trenches linking the two;
- barbed wire round the post;
- a pillbox or bunker that held the firing point for the demolition;
- on the west bank, a movable wire barrier and an MG in a sandbagged position;
- a water tower to the east ([FOW] p. 31);
- the charges were not laid: "Brs were prepared for demolition but charges were not in posn. Later found
  stored in neighbouring hut." ([DIV], 0020).

**Elevation and land cover.** The ground is flat, a few metres above sea level, between a ship canal and a
tidal river.
- SRTM 1″ (30 m) covers it, but at this scale it is too coarse for banks and ditches.
- IGN RGE ALTI 1 m covers Calvados and has been free (Etalab licence) since 2021. It was not downloaded here;
  the next step is to fetch the tile for 49.24 N, 0.27 W.
- Period evidence: the IWM air photographs (B7032, B7033, MH24891, captions in [FOW] pp. 29-35) show the
  gliders, the bridge and the café. The Bigot maps marked the pond "only as a drainage ditch" ([FOW] p. 37).

**What has changed:**
- The canal was widened, probably around 1960. A search summary of [CdM] says the bridge was then lengthened
  by 5 m (as cited, not verified).
- The bridge was replaced in 1994 by "a new slightly larger design", and the original was moved to the museum
  (https://selmec.org.uk/articles/116-pegasus-rolling-lift-bascule-bridge, C).
- The original bridge was "just over thirty metres long and nearly seven metres wide" (summary of [CdM], as
  cited, not verified). The modern span in OSM is 82 m including its approaches. The modern east end is
  therefore not the 1944 east end. Fix the 1944 bridge from an air photograph or from the 1:25,000 sheet
  40/16 NW cited in [OO].
- The trenches, wire and the demolition bunker have gone. The gun in its Tobruk remains but was moved when the
  canal was widened ([FOW] p. 48).
- The T-junction is now a roundabout, and Bénouville and Le Port have grown.

**What the map must show:**
- the canal (impassable except by the bridge) and its banks;
- the triangular LZ-X, about 500 yd long, tapering to the bridge ([FOW] p. 31), with a line of trees on the
  canal side ([FOW] p. 13);
- the pond;
- the wire, the trenches and the two concrete works on the east bank;
- the café and the houses on the west bank;
- the road from the bridge to the T-junction (about 270 m), with the houses at the junction, the mairie and
  the war memorial, and a "hollow" at the junction (Lovat, as quoted by [FOW] p. 45: "The road junction at
  Bénouville dipped into a hollow").

### 10.4 Forces by sub-unit

Load table: [FOW] pp. 21-25, after Denis Edwards' roll. Counts made here from the names; [OO] §14 orders "One
rifle pl less handcart. 5 Sprs" per glider.

| Side | Sub-unit | Men | Weapons and ammunition | State | Source |
|---|---|---|---|---|---|
| British | Glider 91 (chalk 91): 25 Pln D Coy (Lt Brotheridge), Maj Howard and his signaller Cpl Tappenden, 5 RE | 21 inf + 2 Coy HQ + 5 RE = 28; 2 pilots | Sten Mk V, rifles, Bren; No. 36 and No. 77 grenades; 2-in mortar per platoon; PIATs carried in the gliders, "most of which had been damaged beyond use during the landing" ([PA]; [FOW] p. 43) | stunned "for a few seconds" by the landing ([FOW] p. 35); pilots thrown through the canopy | [FOW] pp. 21, 35 |
| British | Glider 92: 24 Pln D Coy (Lt Wood), Capt Neilson RE, 1 RAMC | 22 + 1 + 5 RE = 28; 2 pilots | as above | glider broke up; men thrown out ([FOW] p. 39) | [FOW] p. 22 |
| British | Glider 93: 14 Pln B Coy (Lt Smith), Capt Vaughan RAMC | 22 + 1 + 5 RE = 28; 2 pilots | as above | heavy landing; Smith hurt in the knee; men trapped; one drowned in the pond | [FOW] pp. 22, 37 |
| British | 17 Pln B Coy (Lt Fox, Sgt Thornton), from the river bridge after it fell, to the T-junction | 22 + 1 RAMC (+5 RE stay?) | the one usable PIAT ([FOW] p. 43), "only issued with three rounds" (Thornton, D as quoted p. 44); 2-in mortar | intact; took the river bridge with no losses | [FOW] pp. 24, 42-44; [WD] |
| British | Load per man (one man's memory) | — | "four Bren magazines, two bandoleers of .303 ammo, six Mills grenades …, two No. 77 phosphorus smoke grenades, two Norwegian stun grenades …, a Hawkins anti-tank grenade" (Pte Clark, [FOW] p. 25); the pilots reckoned "each man with his weapons equipment would weigh 240lbs" | — | D as quoted |
| German | Bridge garrison, both bridges (736 Gren Rgt, 716 Inf Div; commander Maj Hans Schmidt, [FOW] p. 13, C) | "about 50" for both bridges ([OO] §1(a); [WD] "the German garrison of 50") | [OO]: "four LAA guns, probably 80mm [sic]. Four to six LMG, one AA MG and possibly two A.Tk guns of less than 50 cm [sic] cal."; [FOW]: AT gun in a Tobruk (called 75 mm in a photograph caption, p. 40), an MG bunker, a sandbagged MG on the west bank | not stood to; "Except for the two sentries on each bridge, his troops were either asleep in their bunkers, or dozing … or enjoying late night hospitality in Bénouville" ([FOW] p. 13, C). Many were "conscripts from occupied countries but with a stiffening of German NCOs" ([FOW] p. 13); "Such of the German garrison as fought, N.C.Os. for the most part, did so bravely, but the men … ran off into the night towards the sea" ([BATB] p. 77) | [OO] A as repr.; [FOW] C; [BATB] B |
| German | Armour probing from Bénouville (unit unknown: "may have been from the Panzerjager Company 1 of 21st Panzer Division", or a Panzer Pioneer company, [FOW] pp. 44-45, C) | 2-3 vehicles; the leading one had five crew (Fowler: "a crew of five since Thornton's number two … engaged four men who had jumped clear, but the driver was trapped") | type disputed (§10.7) | probing without infantry ([FOW] p. 44) | [WD]; [BATB]; [ELL]; [MM] |
| German | Mobile reserve expected by the British | "One bn of 736 GR … LEBISEY - BIEVILLE with probably 8 to 12 tks under comd" | — | in fact II/192 Pz Gren Rgt was placed under 736 GR at 02:35 "with orders to recover the Benouville bridges" ([STA] ch. VI, citing [716]): after this slice | [OO]; [STA] |

Totals:
- At the canal bridge: 84 passengers, of whom 65 platoon infantry, 2 Coy HQ, 15 RE and 2 medical, plus
  6 pilots, who later fought in the defence ([BATB] p. 77).
- The whole force: 6 × 28 = 168 plus 12 pilots ([ELL] p. 150: "five platoons" [sic; six] "and thirty
  officers and men of the 249th Field Company").
- Howard's own figure in [HL] is "150 men and 20 odd sappers".

### 10.5 The sequence with times (local, UTC+2)

| Time | Event | Source, with quotation |
|---|---|---|
| 22:56-23:02 (5 Jun) | Six Halifax-Horsa combinations take off from Tarrant Rushton | [BATB] p. 76: "Between 10.56 and 11.2 p.m. … six combinations of Halifaxes and Horsa gliders took off"; [BDE] "2300 - Comd Post and 'Coup de Main' Force take off" |
| 00:07-00:09 | Release over the coast | [BATB] p. 76: "June 6th was nine minutes old when the first combination crossed the French coast"; [FOW] p. 28: "At 0007hrs, Wallwork released"; Howard: "the long time that elapsed between the moment of release and the moment of landing, though it was only seven minutes" ([BATB] p. 76) |
| 00:16 (00:15-00:25) | Glider 91 at rest, nose in the wire | [FOW] p. 35 "at 0016hrs, Wallwork landed Horsa Chalk 91"; stele "0016 hours"; [BDE] "0015 … 5 out of 6 gliders land close up to brs"; [DIV] "0020"; [HL] "We pranged at 0020 hours"; [WD] "At 0025 hrs. the first glider crash-landed within 20x of Benouville Br." |
| +0-30 s | The landing is heard but not taken for an attack | Gondrée, woken by his wife: "'It sounds like wood breaking.' … I did hear snapping and crunching sounds"; both "thought at that moment that what the sentry had seen was the crew of a bomber baling out" ([BATB] p. 5; Gondrée dates his waking "A few minutes after one o'clock", which does not fit, §10.7); "The noise of the crash had not alerted the Germans at the bridge … the guards had disregarded the noise that they heard as that of debris falling from a damaged Allied bomber" ([PA], C) |
| +~30-60 s | 25 Pln out; grenades into the bunker; a sentry shouts and a flare goes up; rush across the bridge | Gray: "they raced the 30yds to the bridge … saw a German on the right-hand side and let rip"; Parr on the bunker: "I got the grenade, opened the door and threw the grenade in … sprayed bullets inside" ([FOW] pp. 35-38, D as quoted); "A startled sentry cried 'Fallschirmjäger!' … another managed to fire a warning flare" ([PA], C) |
| +~1-2 min | Brotheridge hit on the west side; command of 25 Pln passes on | [WD]: "Lt Brotheridge was unfortunately shot while crossing the Br. and died two hours later"; Parr: "It had only lasted twenty or thirty seconds and he was dead" ([FOW] p. 38, D) |
| 00:17 (+1 min) | Glider 92 (24 Pln) lands; clears the east-bank trenches | [WD]: "The 2nd Glider, 24 Pln. … touched down a minute after 25"; stele "0017"; Clark: "We cleared the trenches on the other side very quickly … nothing really in the way of strong opposition" ([FOW] p. 39) |
| 00:17-00:18 (+1.5 min) | Glider 93 (14 Pln) lands, breaks up; Greenhalgh drowns in the pond; 14 Pln is sent over to the west bank | [WD]: "14 Pln … ½ minute later … 14 were ordered to reinforce 25 and start to form a small bridgehead"; stele "00:18" |
| first minutes | Wood, his platoon sergeant and his batman are hit; command of 24 Pln falls to a corporal. Smith is wounded by a stick grenade on the west bank | [WD]: "Both the Pln. Cdr. and the Pln. Sgt. of 24 Pln. were wounded in the initial assault, subsequent command falling on Cpl. Godbold."; Wood: "all three were hit by a burst of sub-machine-gun fire" ([FOW] p. 41); Smith: "A fragment hit him in the wrist … I shot him" ([FOW] p. 39) |
| ~00:26-00:31 | Both bridges taken, charges searched for; "Ham and Jam" sent | [WD]: "Both Brs. were captured intact and consolidation effected after mopping up, within 15 mins of landing."; [BATB] p. 77: "the bridge was taken within a quarter of an hour"; [ELL] p. 150: "Within fifteen minutes both were in our hands"; [FOW]/[PA]: "ten minutes"; the signaller sent the success signal "for a solid half an hour" ([FOW] p. 43) |
| ~00:30-01:00 | Two armoured vehicles pass along the Le Port–Bénouville road without turning to the bridge; search for PIATs; 17 Pln brought over and pushed to the T-junction | [FOW] p. 43 and [PA] (C): "two armoured vehicles could be heard approaching from Le Port, but … continued south along the road towards Bénouville"; [WD]: "this Pln. was brought over from the River Br. to form part of the bridgehead on the WEST bank" |
| 00:50 | 5 Para Bde drop seen; Howard blows "V" on his whistle | [FOW] p. 43; [DIV] "0050 … 7 Para Bn dropped" |
| ~01:15-02:00 | 2-3 vehicles come down the road from Bénouville towards the junction; Thornton's PIAT stops the leader at about 30 yd; its ammunition burns "for more than an hour"; the others withdraw | [WD]: "within an hour some two or three tanks approached the Brs. from the WEST, the first tank was put out of action by a well aimed bomb from a PIAT fired by 17 Pln."; [FOW] p. 44: "It was 0200hrs and in the darkness tracked vehicles could be heard approaching"; Thornton: "I decided to get about 30yds from the T-junction … this thing appears … moving slowly towards the bridge … 'Bang!' — off it went. The thing exploded." ([FOW] p. 44, D); [ELL] p. 150: "a patrol of three tanks approached but withdrew after the leader had been hit and set on fire by a Piat"; [MM]: "he knocked out and killed the crew of an armoured carrier with a PIAT" |
| 02:30-03:30 | 7 Para Bn arrives (the end of the slice) | [BDE] "0230 - 7 Para Bn (approx one coy in strength) move from Bn RV., cross brs"; [DIV] "bn did not reach br until 0300 hrs"; [WD] "3 hours after our landing"; [HL] "3.30 a.m. instead of 1.30 a.m."; [ELL] p. 150: "By half-past one about half of the 7th Battalion … had reached the rendezvous" |

### 10.6 The quantities

| Quantity | Value (range) | Source | Quotation | Grade |
|---|---|---|---|---|
| Glider 91 nose to bridge (east end) | 18-67 m | [WD]; [BATB]; [FOW]; stele | "within 20x"; "within forty-seven yards"; "150ft from the bridge"; stele 67 m from today's east end | A/B/C |
| Interval between landings | +1 min (92), +1.5 min (93) | [WD] | "touched down a minute after 25, with 14 Pln … ½ minute later" | A |
| Time to take the canal bridge | 10-15 min (both bridges consolidated within 15 min) | [WD]; [BATB]; [ELL]; [FOW] | "within 15 mins of landing"; "within a quarter of an hour"; "ten minutes" | A/B/C |
| Defenders at the bridges | about 50 (both bridges); 2 sentries per bridge awake | [OO]; [WD]; [FOW] | "consists of about 50 men"; "Except for the two sentries on each bridge" | A as repr./C |
| British at the canal bridge | 84 passengers + 6 pilots; 17 Pln (28) joins later | [FOW] roll | names counted | C (roll after Edwards) |
| British killed at the canal bridge in the slice | 1 by enemy fire (Brotheridge) + 1 drowned on landing (Greenhalgh) | [WD]; [FOW] | "Lt Brotheridge was unfortunately shot while crossing the Br."; "LCpl Greenhalgh … drowned in the marshy pond" | A/C |
| British wounded at the canal bridge in the first minutes | ≥ 4 by enemy fire (Wood, Sgt Leather, Wood's batman, Smith) plus landing injuries (pilots of 91, Smith's knee, men trapped in 93) | [WD]; [FOW] pp. 39-41 | "Both the Pln. Cdr. and the Pln. Sgt. of 24 Pln. were wounded"; "all three were hit" | A/C |
| The whole force's losses (6 gliders, to about 7 June; includes the Dives glider and the day's fighting) | 4 killed (1 off, 3 OR), 17 wounded (2 off, 15 OR), 2 missing | [WD] Appx A | "Total casualties 1 offr 3 O.R's killed, 2 Offrs 15 O.R's wounded, 2 O.R's missing" | A (upper bound for the slice) |
| Platoon commanders at the canal hit in the first minutes | 3 of 3 (1 killed, 2 wounded) | [WD]; [FOW] p. 41 | "all three of the platoon commanders at Bénouville Bridge had been wounded" | A/C |
| German losses at the canal bridge | **not established**: some killed in the bunker and trenches, some captured (several named prisoners), most of the garrison ran | [BATB]; [ELL]; [FOW] | "the men … ran off into the night"; "other prisoners taken came from the 736th Grenadier Regiment" | B (qualitative only) |
| Time of the armour probe | within an hour of landing (about 01:15-01:25) to 02:00 | [WD]; [FOW] | "within an hour some two or three tanks approached"; "It was 0200hrs" | A/C |
| Vehicles in the probe | 2-3 | [WD]; [BATB]; [ELL]; Woods | "some two or three tanks"; "three old French tanks"; "a patrol of three tanks" | A/B |
| PIAT range at the hit | about 30 yd (15-45 m) | Thornton, quoted by [FOW] p. 44 | "I decided to get about 30yds from the T-junction" (his position from the junction; the vehicle was at or near the junction) | D (memory as quoted) |
| PIAT position | at the T-junction ([PA], [FOW], [WD] "17 Pln" at the west bridgehead) or "near the café" ([BATB] p. 77) | — | "A Piat was rushed forward … and placed in position near the café" | disputed, §10.7 |
| PIAT bombs to the first kill | 1 | [FOW] p. 44 (Thornton, Woods) | "you must never, never miss … it is only issued with three rounds"; "hitting the foremost tank broadside on" | D |
| Aspect of the hit | broadside | Woods, quoted by [FOW] p. 44 | "hitting the foremost tank broadside on" | D |
| Vehicle crew | 5: 4 bailed out and were engaged, driver trapped (lost both feet, brought in alive) | [FOW] pp. 44-45 | "a crew of five since Thornton's number two … engaged four men who had jumped clear"; "He had lost both feet" | C/D |
| Duration of the secondary explosions | more than an hour | [BATB] p. 77; Woods | "its ammunition continued to explode for more than an hour" | B |
| Effect on the other vehicles | withdrew | [ELL]; Woods | "withdrew after the leader had been hit"; "The two remaining tanks quickly retreated" | B/D |
| Relief by 7 Para | 02:30-03:30 | [BDE]; [DIV]; [WD]; [HL] | quotations in §10.5 | A |

### 10.7 What is disputed

- **Landing time: 00:15-00:25.**
  - 00:16: [FOW], the steles, [PA].
  - 00:20: [DIV], [HL], [STA] ("at 20 minutes past midnight, and they did so").
  - 00:25: [WD].
  - 00:15: [BDE].
  Take 00:16 as the zero of the scenario clock and measure everything else from it.
- **Glider 91 to the bridge: 18-67 m** (§10.3). The memorial stele is not a survey.
- **The vehicle's type and unit.**
  - A unit tank: "tanks" in [WD] (A); "a Mk IV" from Thornton, via Ambrose (C/D).
  - Captured French tanks: "three old French tanks" in [BATB] (B, 1945); "three French tanks which had been
    commandeered" from Woods (D). A Char B1 is suggested on the web (no source).
  - A light vehicle: "an armoured carrier" in [MM] (A, written for the award).
  - Fowler's own suggestion: a half-track carrying engineer stores, which would explain the long secondary
    explosions (C).

  The unit is unknown: 1./Panzerjäger of 21 Pz Div or a Pioneer company "may have been" ([FOW]). **Model it as
  a lightly armoured tracked vehicle of 10-30 mm with a turret, or a half-track; run both.** The band is on
  the fact of a hit at close range, not on penetration of a particular plate.
- **Time of the armour probe: 01:15-02:00.** "within an hour" of a landing at 00:16-00:25 ([WD]) against
  02:00 ([FOW]). 7 Para men arriving at 02:30-03:00 still heard the ammunition exploding, which fits a hit at
  01:30-02:00 burning for more than an hour.
- **Where the PIAT was.** The T-junction, 270 m west of the bridge ([PA], [FOW], memories of Fox and
  Thornton), or "near the café", 30 m from the bridge ([BATB]). The 1945 text is the older; the detailed
  memories agree on the junction. Use the junction, and run the café as a variant.
- **Which church Fox sheltered behind.** "I stayed inside the church, protected by the church gateway" ([FOW]
  p. 44). The nearest church is Le Port, 385 m north of the junction; there is none at the junction. This is
  probably a slip of memory, perhaps for the mairie's wall.
- **Gondrée's clock.** "A few minutes after one o'clock" ([BATB] p. 5) for the landing does not fit 00:16-00:25.
  Read it as a memory error, or as France on another clock. It does not change the sequence.
- **The anti-tank gun: 50 mm or 75 mm.** [OO] says "less than 50 cm [mm] cal"; a [FOW] caption calls it 75 mm.
  It was unmanned at the landing.
- **The relief:** 7 Para's first men at about 01:30 (memorial plaque OSM node 11374811351: "relieved Major
  Howard's force at 01:30hrs") or 02:30-03:30 (the diaries). Use the diaries.

### 10.8 What this encounter tests

Mechanisms built in the repo that it exercises:
- **Senses by night (docs/37, H1-H14).**
  - Gliders land in moonlight at 0.01-0.1 lux, under partial cloud, 18-67 m from two awake sentries, and are not
    taken for an attack for some seconds.
  - Voices: 25 Pln shouts codenames, "Able-Able-Able", "Baker-Baker-Baker" … "Sapper-Sapper-Sapper"
    ([FOW] p. 38, H3).
  - Vehicles are heard before they are seen ("we heard the sound of tracks coming", "low dim yellow lights",
    H7), and the "tracked vehicles could be heard approaching" before the PIAT shot.
  - A flare changes the light (H5); a burning vehicle lights the junction for an hour.
- **Surprise and the alert state of a defender.** The garrison is not stood to: men asleep in bunkers, an
  unmanned AT gun. The question is whether the model lets about 65 assault infantry overrun it in 10-15
  minutes with one killed by fire.
- **The 1944 close fight.** Grenades into a bunker door and weapon slits, SMG fire from the hip, trench
  clearing at 0-30 m, a stick grenade at close range. This tests per-man ammunition and the wounds-and-function
  sheet (docs/42 §5).
- **I5, an order passes with the command.** The orders were rehearsed so that each glider load could do any
  task ([PA]; [FOW] pp. 13, 49). 25 Pln loses its officer on the bridge and carries on. In 24 Pln the officer
  and the sergeant fall and "subsequent command [falls] on Cpl. Godbold". Smith commands two platoons while
  wounded.
- **I5, launchers against works.** Grenades into the MG bunker. A PIAT was later used against a gunboat at
  "within 50yds", outside the slice.
- **Tanks.** A vehicle probing at night without infantry. Detection by sound, then by the area it shows at
  30 m. A crew bailing out of a burning vehicle. Fire-and-shift and backing off to ground the enemy cannot see:
  the other two "quickly retreated".
- **A3, one penetration law.** The PIAT's 3 lb hollow charge (about 75-100 mm, [FOW] p. 43, C: "about 3in"
  in earlier British documents, "about 4in or more" later) against the side of a light vehicle at 30 m.
- **N1, culmination, for the defender's side.** This is a garrison giving itself up or fleeing as a body
  (I5): "the men … ran off into the night towards the sea" while the NCOs fought.
- **Wounds and function.** Wood is wounded in the leg and cannot move. Smith fights on with a knee injury and
  a wrist wound. Brotheridge dies two hours after his wound.

What it needs that does not exist (one line each):
- **Gliders landing as a start state:** men arriving at a time and place, stunned for 5-30 s, with some
  trapped or injured ("left a dozen men trapped in the wreckage", [PA]) and some equipment lost (PIATs
  "damaged beyond use"). Needs a "landing" entry with a stun time and a share injured.
- **The noise of a glider landing** as a sound source (a crash of wood, about 50-100 m from listeners) that a
  defender may misread ("debris from a damaged bomber"). Needs a source level and a rule for "heard but not
  taken for the enemy" (a prior belief by alert state). No source for the level was found; the data sheet is
  "the sound of a glider landing" (not reached).
- **A garrison's alert state:** men asleep in shelters taking a time to man their posts. This is docs/42 §3
  (times to man) applied to infantry posts; the numbers are needed for a dozing garrison.
- **Water as an obstacle with a bridge:** the canal is impassable except by the bridge, and a man can drown
  in the pond (the map format has no water, docs/11 §6; docs/42 §14).
- **The PIAT as a built weapon:** it exists only in `data/eras/1944/drafts/platforms.toml` ("optional",
  `hit_p` "est as bazooka", grade D). It needs a sourced row: a trial report on the PIAT's penetration and
  accuracy, which was not reached here.
- **Secondary explosions** of a vehicle's load lighting and denying the junction for an hour, and their effect
  on the others' will to press on.
- **Vehicles arriving at a time, unit unknown:** a reinforcement entry (as docs/43 §5.8) with a type left
  open (light tank, half-track).
- **Prisoners and civilians at the bridge** (the Gondrées, two Italian labourers): not needed for the bands;
  note only.

### 10.9 Proposed bands (pack "1944", scenario `benouville-canal-bridge`)

**Why the 1944 pack itself.** British and German small arms of 1944 are already there: Sten, Bren, rifles, MG
34/42 and grenades. So are the senses rules and tanks. Nothing new is needed of the era except the PIAT (in
drafts) and the glider start state. The British are the "attacker" until the bridge is taken. In the second
phase the German vehicles are the attackers. To avoid confusion, the bands below use `side_count` with
explicit sides ("british", "german") where the metric allows it.

| # | Metric | Label | lo | hi | Grade | Source |
|---|---|---|---|---|---|---|
| 1 | attacker_wins | canal bridge taken intact and held to the end of the slice (02:30) | 0.7 | 1.0 | A | [WD], [DIV], [BDE], [ELL] |
| 2 | objective_taken_s (new) | from glider 91 at rest to the bridge's west end held and the east-bank posts cleared | 300 | 900 | A/B/C | [WD] "within 15 mins", [BATB], [ELL], [FOW] "ten minutes" |
| 3 | defender_first_fire_s (new) | from glider 91 at rest to the first German shot or flare | 10 | 120 | C/D | Gray, Parr ([FOW] pp. 35-38), [PA] |
| 4 | side_count (side british, what killed) | British killed by enemy fire at the canal bridge, 00:16-02:30 | 0 | 3 | A | [WD] (Brotheridge; the drowning is a landing loss, excluded) |
| 5 | side_count (side british, what incapacitated) | British killed + wounded by enemy fire at the canal bridge in the slice | 3 | 12 | A/C | [WD], [FOW] pp. 39-41; [WD] Appx A totals as the upper bound |
| 6 | side_count (side british, what incapacitated, share) | the same per man of the 84 + 28 engaged | 0.03 | 0.11 | A/C | as #5 |
| 7 | leaders_hit_early (new) | the three canal platoon commanders and their sergeants hit by fire in the first 900 s (count of 6) | 2 | 4 | A/C | [WD]; [FOW] p. 41 |
| 8 | leaderless_section_continues (new) | share of runs in which a platoon whose officer falls in the assault still reaches its objective | 0.8 | 1.0 | A | [WD] "subsequent command falling on Cpl. Godbold"; Brotheridge's 25 Pln took the west end |
| 9 | defender_breaks | the canal garrison breaks (most of it flees or surrenders) before the bridge is consolidated | 0.6 | 1.0 | B | [BATB] p. 77; [PA] |
| 10 | prisoners_taken | Germans taken at the canal bridge in the slice | 1 | 15 | D | [FOW] pp. 48-49 (prisoners named singly); [ELL] (prisoners, no number) |
| 11 | first_vehicle_kill_range_m (side british) | range of the first British round to knock out a German vehicle | 10 | 50 | D | Thornton, as quoted by [FOW] p. 44 ("about 30yds") |
| 12 | side_vehicles_lost (new; side german; side_count has no vehicle count) | German vehicles knocked out at the T-junction in the slice, mean per run | 0.7 | 1.5 | A/B | [WD], [ELL], [MM] |
| 13 | vehicle_attack_withdraws (new) | share of runs in which the surviving German vehicles withdraw without reaching the bridge after the first is knocked out | 0.6 | 1.0 | A/B | [WD], [ELL], Woods |
| 14 | at_rounds_to_first_kill (new) | British anti-tank rounds fired before the first vehicle kill | 1 | 2 | D | Thornton, Woods ([FOW] p. 44) |
| 15 | side_count (side german, what incapacitated) | German killed + wounded at the canal bridge and the junction in the slice | 3 | 20 | D | no count in any source; qualitative ([BATB], [FOW], [ELL]) |

**What a builder may read before building.**
- Ground: §10.3, the points, the bridge corrected to its 1944 length, the pond, the wire and the works, the
  road to the T-junction.
- Light: moon 99 % lit at 22-24° in the south, patchy cloud, flares after the first minute.
- Forces and loads: §10.4, by glider, with 17 Pln arriving at the junction after the river bridge falls
  (about 00:30-01:00).
- Orders: [OO] (take both bridges intact, hold a close bridgehead on the west bank, expect a counter-attack
  "down one of the rds leading from WEST or SW").
- The German garrison's state: two sentries awake, the rest asleep or dozing, the AT gun unmanned, no charges
  laid.
- The German armour's arrival: 2-3 vehicles from Bénouville between 01:15 and 02:00, run at both ends, type
  per §10.7.
- Start positions: gliders at the steles, adjusted toward the wire (18-67 m).
- The PIAT: one usable, three bombs.

**Held out.** Every band above. In particular the builder must not tune:
- the time to take the bridge;
- the defenders' first-fire delay;
- the British losses and the leaders hit;
- the PIAT range and the rounds to the kill;
- whether the vehicles withdraw.

The German losses (#15) and prisoners (#10) are D. They are recorded so that a model which wipes out or fully
captures the garrison is seen, not to be fitted.

## 11. Beersheba, 31 October 1917: the charge of the 4th Light Horse Brigade (the ride from the move-off at 16:30 to the horsemen in the town, about 17:30)

Written blind to the model (no runs, no panel files, no render/), sub-agent "beersheba" of B4,
2026-12-11. **The weak point first.** The Ottoman side was **not reached** at first hand: no
Ottoman or German document, no Erickson or Uyar, nothing from Kress's *Sinai* except what Falls
quotes. So the strength of the trenches charged is an estimate (D) from Falls's note on the
Turkish dispositions. The 4th Light Horse Regiment's own report on the charge ("Appendix E" of its
October diary) is **not in the digitised file** (AWM4 10/9/34 holds appendices A-D only; the
November file AWM4 10/9/35 holds a later narrative that refers to "full reports" without giving
them). So the 4th's horse losses are not known from a document. What *was* reached, as page images
read here: the 4th Light Horse Brigade's war diary and **Brigadier-General Grant's two reports on
the operation** (AWM4 10/4/10, grade A). The second of these is the source of the sights: "never
lowered below 800 metres". Also read: the 12th Light Horse Regiment's war diary and **Lt-Col
Cameron's handwritten report** (AWM4 10/17/9, A; my transcription of pencil handwriting, so the
words are uncertain where marked [?]); the 4th Light Horse Regiment's diary page for 31 October
(AWM4 10/9/34, A). As full text: Gullett, *Official History* vol. VII ch. XXIII (B), with its Map
No. 15 as a page image; Falls, *Military Operations Egypt and Palestine* vol. II pt 1 ch. III and
its Note on the Turkish side (B); Preston, *The Desert Mounted Corps* (1921), by a gunner present
(B/C). Sun and moon were computed here. The ground was set from OSM, SRTM and Gullett's sketch map.
**Modern Be'er Sheva covers the ground of the charge, and no period trench map was reached**, so
the trench line is placed to about ±1 km (§11.3).

### 11.1 Why this encounter, and the slice

Mounted riflemen with no sword or lance, "bayonets in their hands", charge entrenched infantry with
rifles and machine guns across 3-5 km of open, gently falling ground at sunset. Field guns support
them, and the defenders have field guns. The simulator has horses and the charge only for 1815
(docs/22: horses, W', refusal at a steady front, riding down). It has not met:
- the horse against **magazine rifles and machine guns at long range**: the approach under fire;
- horses **jumping trenches** (the main line "in places ten feet deep and four feet wide");
- riders **dismounting at the works** and fighting in the trenches with the bayonet, while others
  ride through a gap into the town;
- the defender's **sight setting** against a fast target: the sights not lowered from 800 m, so
  "they mostly fired high" (Grant, A);
- **dusk**: sunset at 16:54, "practically dark" by the time the supporting battery engaged, dust
  clouds from the gallop;
- a garrison that has been ordered to retire (16:00) and gives itself up.

**Slice.** In space: a window about 6 x 4 km, from the deployment ridge south-east of the town to
the Wadi es Saba and the town's edge, centred about 31.222 N, 34.825 E (§11.3). In time: from the
move-off about 16:30 to the first squadrons in the town about 17:30 (12th LHR diary: "BEERSHEBA
taken" at 1730). The forces are the 4th and 12th Light Horse Regiments (the 11th following at the
trot, and two RHA batteries). They meet the Ottoman troops in the trenches south-east of the town
(probably of the 2nd Regiment, 24th Division: Falls, Note) and a machine-gun redoubt on Hill 1180
on the left flank. Tel el Saba (taken at 15:00), the infantry battle west of the town, the 11th
LHR's 400 prisoners and the night are outside the slice.

### 11.2 Sources and grades

| Key | Source | Reached? | Grade |
|---|---|---|---|
| [BDE-D] | 4th Australian Light Horse Brigade war diary, Oct 1917, AWM4 10/4/10, pp. 57-58 (handwritten) (https://www.awm.gov.au/collection/C1351491 ; PDF https://s3-ap-southeast-2.amazonaws.com/awm-media/collection/RCDIG1012913/bundled/RCDIG1012913.pdf, PDF pp. 9-10) | page image, read here | A |
| [GRANT-1] | "Report on Operations (Attack on BEERSHEBA) By 4th A.L.H. Brigade, 31-10-17", signed W. Grant, dated 2 Nov 1917, 2 pp. (Appendix 188 of the same file, PDF pp. 43-44) | page image (typed), read | A |
| [GRANT-2] | "Report on Operations (Attack on Beer Sheba) by 4th A.L.H. Brigade", signed W. Grant, 3 pp. (same file, PDF pp. 45-47): the longer version, with the sights, intervals and the killed-to-wounded remark | page image (typed, faint), read | A |
| [12-D] | 12th Australian Light Horse Regiment war diary, Oct 1917, AWM4 10/17/9, p. VII (https://www.awm.gov.au/collection/C1351638 ; PDF RCDIG1013060, PDF p. 8) | page image (handwritten), read | A |
| [12-R] | "Report of the assault on BEERSHEEBA", Appendix XIV, signed D. Cameron, Lt-Col (same file, PDF pp. 35-36) | page image (pencil handwriting, partly faint; my transcription) | A (reading uncertain where marked) |
| [4-D] | 4th Australian Light Horse Regiment war diary, Oct 1917, AWM4 10/9/34, p. 7, signed Bourchier (https://www.awm.gov.au/collection/C1350919 ; PDF RCDIG1012341) | page image, read | A |
| [4-E] | 4th LHR "report on the operation", Appendix E of the same diary | **not reached**: not in the digitised file (appendices A-D only); AWM4 10/9/35 (Nov) checked, it is not there either | A |
| [GUL] | H. S. Gullett, *The A.I.F. in Sinai and Palestine*, Official History vol. VII (1923), ch. XXIII pp. 385-403 and Map No. 15 (archive.org australianimperi07gulluoft, djvu text and page image n474) | full text + map image | B |
| [FALLS] | C. Falls, *Military Operations Egypt & Palestine* vol. II pt I (1930), ch. III pp. 35, 54-62 and the Note on the Turkish side (archive.org historyofgreatwa0000unse_z8h9, djvu text) | full text | B |
| [PRES] | R. M. P. Preston, *The Desert Mounted Corps* (1921), pp. 28-31 (archive.org desertmountedcor00pres, djvu text) | full text | B/C (participant, with the RHA; written up after the war) |
| [KRESS] | Kress von Kressenstein, *Mit den Türken zum Suezkanal* / "Sinai" | **not reached** except as quoted by FALLS p. 62 | B |
| [YILD] | Hüseyin Hüsnü (Emir), *Yıldırım* (Turkish General Staff account) | **not reached**, only as quoted by FALLS p. 61-62 | B |
| [ERICK] | E. J. Erickson, *Ordered to Die* (2001) / *Palestine: The Ottoman Campaigns* (2022) | **not reached** (no open text; a web search turned up only encyclopedia mirrors) | B |
| [WAV] | A. P. Wavell, *The Palestine Campaigns* (1928) | **not reached** (the archive.org DLI copy gave no text) | B/C |
| [OSM] | OpenStreetMap via Overpass/Nominatim, 2026-12-11 | data | B for present features |
| [SRTM] | SRTM 30 m via api.opentopodata.org, 2026-12-11 | data | B (±10 m) |
| [AST] | sun and moon for 31.2416 N 34.7883 E, 31 Oct 1917, UTC+2, computed here (low-precision series; checked against the modern sunset for the date, 16:51 IST) | computed | B (±2 min sun, ±10 min moon) |

Encyclopedia pages (the 800-rider and 70-horse figures, the "4,400 rifles") were used as pointers
only. They are marked where they appear.

### 11.3 The ground

**Clocks.** The war diaries keep a 24-hour clock. EEF time was taken as Egyptian standard time,
UTC+2 (no summer time in 1917). That is an assumption, but it is consistent: the computed sunset
is 16:54, Preston has "sunset was due at five o'clock", and Falls says "the sun went down just after
the attack was launched".

**Light (AST).** 31 Oct 1917, at Beersheba:

| | time (UTC+2) |
|---|---|
| sunset (upper limb, refraction) | 16:54 |
| end of civil twilight (sun -6 deg) | 17:19 |
| end of nautical twilight (-12 deg) | 17:48 |
| moonrise (in the east-north-east, behind the riders) | 17:41, 97 % lit (full on 30 Oct: "the moon, which was full on the 30th October", FALLS p. 71) |

The riders charged north-west, **towards the setting sun**: "a bee-line for the mosque shining
white in the setting sun" (GUL p. 402). The defenders had the sun behind them and looked into the
dusk to the east. By the time the Notts Battery was ordered to fire on Hill 1180, "It was then
practically dark and impossible to take distances with the range finder" (GRANT-1). The gallop
raised dust: "swallowed up in their own dust and the gathering twilight" (GUL p. 402);
"half obscured in clouds of reddish dust" (PRES p. 29).

**Points.**

| Point | WGS84 lat, lon | How fixed | Likely error |
|---|---|---|---|
| The mosque (the riders' aim point; "Mosque" on GUL Map 15) | 31.24161, 34.78833 | OSM way 372312369 ("The Large Mosque", now the Negev museum) | 10 m |
| Turkish railway station | 31.24535, 34.78529 | OSM way 372316411 | 10 m |
| Railway viaduct over the Wadi es Saba ("12th Regiment ... in reserve near the Railway Viaduct", GRANT-1) | 31.23407, 34.80330 | OSM way 624434434 (Turkish railway bridge on Nahal Be'er Sheva) | 20 m |
| Tel el Saba (taken 15:00) | 31.24554, 34.84089 | OSM way 96320718; check: FALLS "three miles due east of the town" = OSM 5.0 km | 20 m |
| **Trench line charged** (south-east of the town, south of the wadi, east of the railway) | **31.230, 34.810** (estimate) | GUL Map 15 ("Turkish Trenches" ESE of the mosque, beside the railway and the wadi); BDE-D "the lines of trenches on the plain about one mile E of the town"; 12-R: the 12th "entered BEERSHEEBA along the ASLUJ-BEERSHEEBA road" and crossed the Wadi Saba | **±1,000 m** |
| Hill 1180 redoubt (machine guns on the 12th's left flank; "N.E. of RAS GHANNAM", GRANT-1) | not fixed: south / south-west of the line of advance, about 1-2 km from the 12th's left | GRANT-1; GUL p. 395; BDE-D reads "point 980" [?] | — |
| **Deployment point** (start of the charge: "where that road crosses the 1100 contour", GRANT-1; "a ridge about a mile north of Hill 1280 ... Beersheba ... four miles away to the north-west", GUL p. 394; "from a point 1 mile N of Pt 1280", 12-R) | **31.205, 34.850** (estimate) | SRTM: ground rising to 380-420 m (1,250-1,380 ft) about 31.18-31.19 N, 34.87-34.90 E; 7.1 km (4.4 mi) from the mosque on a bearing of 305 deg | **±2,000 m** |
| Australian Soldier Park (memorial; **not** on the charge ground: north-west of the old town) | 31.2598, 34.7733 | OSM way 421851685 | — |
| Be'er Sheva ANZAC Memorial Centre (pointer only) | 31.2436, 34.7829 | OSM relation 21816572 | — |

**Distances** (flat-earth): deployment to the trench line 4.7 km (bearing 306 deg), with an
uncertainty of ±2 km on the start; the trench line to the mosque 2.4 km; the trench line to the
viaduct 0.8 km. The sources' own distances are these. "four miles" from the deployment ridge to
Beersheba (GUL p. 394, = 6.4 km to the town). "fully three miles from Beersheba", and the brigade
moved "to the shelter of some dead ground about 3000 yards from the enemy trenches" before the
charge (PRES p. 28-29, = 2.7 km). Machine-gun fire "after going nearly two miles" (GUL p. 395,
= ~3.2 km). The brigade waited "about 6 miles East of Beersheba" before the move-off (GRANT-2). So
**the charge ran 2.7-5 km from the deployment to the trenches**, at the trot and then the gallop.

**Elevation and cover (SRTM).** The deployment is at about 310-340 m; the 1,100 ft contour of
GRANT-1 is 335 m. The trench line is at about 270-280 m and the wadi at the viaduct at 261 m. So the
riders went down 40-70 m over 4-5 km: "a long, slight slope broken occasionally by tracks cut by
heavy rains, but bare of growth or other cover" (GUL p. 395); "the gentle slope towards Beersheba"
(FALLS p. 58). The trenches had "neither barbed wire nor pits" (GUL p. 395, from air photographs).

**What has changed.** The city of Be'er Sheva (about 200,000 people) covers the old town and most
of the ground south-east of it: the neighbourhoods south of Nahal Be'er Sheva, the industrial
zones and the roads. SRTM (2000) shows the built surface, not the 1917 plain. Under the town the
error is ±5-10 m, and the old wadi tracks are gone. **Proposed ground:** a synthetic plain built
from SRTM, smoothed over the built-up cells, with a uniform fall of 1 in 70-100 to the north-west.
Add the Wadi es Saba as a cut 3-5 m deep and 30-60 m wide along OSM's Nahal Be'er Sheva, with the
viaduct, and a few rain-cut tracks 0.5-1 m deep across the line of advance (D).

**What the map must show** (from GUL pp. 397-398, FALLS p. 59, 12-R):
1. A shallow, unfinished forward trench facing east, "held by only a few riflemen" (GUL), which the
   4th "swept across ... without checking" (FALLS).
2. "Close behind", the main line, "a trench in places ten feet deep and four feet wide" (3 m x
   1.2 m), facing mostly south ("The principal Turkish trenches on the front of the charge faced
   south", FALLS), with "a nest of tents and dugouts" behind it.
3. A small redoubt on the 12th's front; the line is **not continuous** ("The Turkish defences were
   not continuous", GUL p. 398), and the 12th's following squadrons rode through the gap close on
   the redoubt's right.
4. A reserve trench further back.
5. The machine-gun redoubt on Hill 1180 on the left flank.
6. The wadi with the viaduct, the railway running south from the station, and the town.

No period trench plan at 1:20,000 (12-R cites the "1/20000 map", "Trenches E. of BEERSHEEBA") was
reached. The Palestine Exploration Fund 1:63,360 sheet and the 1917 1:40,000 or 1:20,000 sheets
would fix the line to ±100 m. Routes to try: the AWM map collection, the National Library of
Australia's Trove maps, and the Survey of Israel / National Library of Israel's Eran Laor map
collection.

### 11.4 Forces by sub-unit

| Side | Sub-unit | Men (range) | Weapons | State | Source |
|---|---|---|---|---|---|
| Aus | 4th LHR (Bourchier): A Sqn (Lawson) leading, B (Reid), C (Parkin) "in close support"; all three squadrons in the charge | establishment 25 officers 497 men a regiment (GUL p. 54); in the field "not more than two-thirds of establishment" (Murray, May 1917, GUL p. 342); so **~300-450 riders** (D) | SMLE rifle, bayonet (in hand); Hotchkiss automatic rifle in the troops (D: not stated for this day); 1 sub-section 4th MG Sqn with RHQ | horses fed and rested from ~09:00, **not watered for ~30 h** after a night march of 30+ miles | 4-D; GUL pp. 394-396; FALLS p. 58; GRANT-2; AWM4 10/9/35 appendix (squadron commanders) |
| Aus | 12th LHR (Cameron): A Sqn (Hyman) leading, B (Fetherstonhaugh / Davies) 300 yd behind; C Sqn with RHQ and 1 MG sub-section 300 yd behind B | as above; **~200-450 riders in the charge** (D); FALLS: "one squadron of the 12th had been directed to co-operate with the machine-gun squadron" | as 4th | as 4th | 12-R; FALLS p. 58 |
| Aus | Both regiments together | **~500-900 riders**; "only 400 or 500 light horsemen actually made touch with the enemy" (GUL p. 403); the common "800" is from encyclopedia pages (not verified) | | | GUL; D |
| Aus | 4th MG Sqn less 2 sub-sections, with the 12th's reserve squadron, down a wadi on the left against Hill 1180 | ~100 (D) | Vickers MGs (D) | | GRANT-1, FALLS |
| Aus | 11th LHR, following at the trot as reserve; arrived after the battery was in action | ~350-450 (D) | | outside the charge | GRANT-1 |
| Brit | Notts Battery RHA (Harrison) and "A" Battery HAC | 2 x 4 guns (D) | 13-pdr QF (D; not stated) | in action from the point of deployment; PRES: "at a range of about 2500 yards" | GRANT-1; PRES p. 29 |
| Brit | Essex Battery (fire on the Hill 1180 MGs, GUL p. 395) | 4 guns (D) | 13-pdr (D) | | GUL |
| Ott | Trench garrison south-east of the town: "first one and then apparently a second battalion of the 2nd Regiment south-east of the town" | **~300-800 men in the works charged** (D: a battalion at Tel el Saba was "300 strong or a little more", FALLS p. 55 n.) | Mauser rifles (7.65 mm M1903 or 7.92 mm; not stated in the sources reached); some MGs (3-4 taken by the brigade, GUL p. 401 / GRANT-1) | at 16:00 the corps commander had ordered a general retirement "to north of the town" (FALLS p. 62); engineers had charges laid at the wells | FALLS Note pp. 61-62; GUL |
| Ott | Machine guns in the redoubt on Hill 1180 (left flank) | ? | MGs | silenced by the Essex Battery (GUL) / the Notts Battery (GRANT-1) "with the first few shells" / "second shot" | GUL p. 395; GRANT-1 |
| Ott | Field artillery of the garrison: 28 guns in all at Beersheba (FALLS p. 35); 9 field guns taken by the 4th and 12th in and near the town | 9 of 28 in the slice (D) | field guns | limbering up to escape when overrun | FALLS pp. 35, 60; GRANT-1 |
| Ott | Whole garrison (context) | "approximately 5,000 rifles and sabres, 60 machine guns, and 28 guns" (FALLS p. 35) | | | FALLS |

### 11.5 The sequence with times (UTC+2)

| Time | Event | Source |
|---|---|---|
| 15:00 | Tel el Saba taken by the Aucklands | FALLS p. 57 |
| ~15:00-15:30 | Chauvel's order: "Put Grant straight at it" | GUL p. 393; FALLS p. 58 (at 15:30 a message ordered the Australian Mounted Division to attack "without mention of mounted action") |
| 15:45 | 12th LHR: "Received orders to saddle up & get ready to move immediately" | 12-R |
| 16:00 | Ottoman III Corps orders a general retirement "to 'north of the town'" | FALLS Note p. 62 |
| 16:15 | Brigade: "At 1615 orders were received ... to attack direct on Beersheba ... and to take the place before it was dark" | GRANT-2 |
| ~16:30 | Move-off: "The Brigade started about 1630 and moved at the trot" (GRANT-2); "1630 Regt moved off in the attack on BEERSHEBA" (12-D); "At 4.30 the two regiments moved off at the trot ... almost at once the pace was quickened to a gallop" (GUL p. 395); 4-D gives 1600 | A/B |
| shortly after | "two enemy planes passed over and dropped bombs and on return one flew low and Machine gunned Brigade Headquarters" | GRANT-2 (GRANT-1: "About 1700") |
| on deployment | Ottoman shrapnel: "the range was long, the target scattered and fleeting, and the casualties trifling" | GUL p. 395 |
| after ~2 mi | MG fire from Hill 1180 on the 12th's left; silenced by RHA fire | GUL p. 395; GRANT-1 |
| next | rifle fire from the trenches: "after an erratic opening, settled down to sustained rapid fire. Many horses in the leading line were hit and dropped" | GUL p. 395 |
| last ~800 m | "As they came within half-a-mile of the earthworks ... the casualties among the horsemen almost entirely ceased, despite an increase in the firing" | GUL p. 397 |
| 16:54 | sunset | AST |
| ~100 yd out | 12th: "On reaching a point about 100 yards from these trenches, one troop of A Sqdn dismounted for action & the remainder of the Sqdn[?], B & C Sqdns galloped on" | 12-R (reading uncertain) |
| at the works | 4th: forward trench taken in stride; main trench jumped; dismount among tents and dugouts; bayonet fight; "between thirty and forty had been killed with the steel" before the rest surrendered. 12th: Hyman's party "killed sixty of them"; most of the 12th rides through the gap for the town | GUL pp. 397-398; 12-R ("about 60 of the enemy ... including 3 officers") |
| "ten minutes" | "The whole position was in our hands in ten minutes" | PRES p. 29 |
| ~17:19 | end of civil twilight | AST |
| ~half a mile short of the town | riders overtake "fugitive troops and guns. Nine guns were overrun" | GUL p. 399 |
| 17:30 | "BEERSHEBA taken" | 12-D |
| ~17:30 | the Turkish commander's staff "had fled about ten minutes before the Australians entered the town" | GUL p. 401 (a German prisoner) |
| 17:41 | moonrise | AST |
| by 18:00 | 4-D: "BEERSHEBA was taken by 1800"; PRES: "Before six o'clock the town ... was in our hands" | A / B-C |
| 23:00 | 12th hands over "37 officers, 637 O/R (enemy prisoners) ... also 4 guns" | 12-D |

### 11.6 The quantities

| Quantity | Value (range) | Source | Quotation | Grade |
|---|---|---|---|---|
| Formation | each regiment in three lines of a squadron each; files 4-5 yd apart; 300-500 yd between lines | GRANT-2; GUL p. 395; 12-R | "each in three successive lines, of a Squadron each line. The files were at about 4 yards interval, and 500 yards distance between Squadrons" (GRANT-2); "lines from 300 to 500 yards apart" ... "a space of five yards between the horsemen" (GUL); "extended to 5 yards ... B. Sqdn ... 300 yards in rear of A. Sqdn" (12-R) | A |
| Weapon in hand | bayonet | GRANT-2 | "ordered to charge with drawn bayonets, held in the hand, as no swords were issued to these troops" | A |
| Charge distance, deployment to trenches | 2.7-5 km | PRES p. 29; GUL pp. 394-395; §11.3 | "dead ground about 3000 yards from the enemy trenches" (PRES); "Beersheba was in full view, four miles away" (GUL) | B |
| **Defender's rifle sight** | **not set below 800 m** | GRANT-2 p. 2 | "The rapidity of the attack seemed to demoralise the enemy as they mostly fired high, and it was afterwards found that the sights of their rifles were never lowered below 800 metres. The enemy Artillery was also unable to estimate the pace, and the shells all went over the heads of the advancing troops." | A |
| Same, official history | as above | GUL p. 397 | "the Turks, surprised and bewildered at the sheer audacity of the charge, had failed to change the sights on their rifles, and their fire was passing harmlessly overhead" | B (follows Grant) |
| Hits stop inside ~800 m | casualties "almost entirely ceased" within half a mile | GUL p. 397 | "As they came within half-a-mile of the earthworks ... the casualties among the horsemen almost entirely ceased, despite an increase in the firing. Over the last few hundred yards Lawson's men galloped untouched" | B |
| Where the losses fell | killed mostly at the trenches; wounded mostly on the approach | GRANT-2 p. 3; GUL p. 401 | "The high percentage of killed to wounded was due to the hand to hand fighting against superior numbers at the trenches. The majority of the wounded fell before the trenches were reached." (GRANT-2); "Nearly all the casualties occurred at the trenches." (GUL) | A / B (they disagree on the wounded) |
| Light Horse killed | 31 (2 officers, 29 other ranks) + 1 missing believed killed; later count 35 | GRANT-1 table; BDE-D; GUL p. 401 | GRANT-1: "4th L.H. Regt. 2 Off. 9 O/R [killed] ... 13 O/R [wounded] / 12th ... 20 [killed] 4 Off. 14 [wounded] 1 O/r (believed killed.) / 4th M.G. Sqdn ... 1 [wounded] / Total 2 Off. 29 O/R. 4 Off. 28 O/R ... 1 O/R"; BDE-D: "Our casualties were 2 officers 33 ORs killed / 4 — 35 ORs wounded"; GUL: 4th "two officers and nine other ranks killed and four officers and thirteen other ranks wounded; the 12th had twenty other ranks killed and four officers and fifteen other ranks wounded" | A / B |
| Light Horse wounded | 32 (GRANT-1), 36 (GUL), 39 (BDE-D) | as above | | A/B |
| 12th LHR horses | 44 killed; 60 "evacuated, sick & wounded" | 12-D; 12-R | 12-D 1 Nov 1800: "Confirmation of casualties. Officers killed nil, Officers wounded 4, O/R killed 20, O/R wounded 15, horses killed 44 wounded & evacuated 60" | A |
| 4th LHR horses | not known (4-E not reached); total for the two regiments "70" in encyclopedia pages, **not verified** | — | | D |
| Turks killed with the bayonet at the 4th's main trench | 30-40 | GUL p. 397 | "After between thirty and forty had been killed with the steel, the rest threw down their rifles and begged for pity" | B |
| Turks killed by Hyman's party at the 12th's redoubt | ~60 | GUL p. 398; 12-R | "not until the Australians had killed sixty of them ... did the enemy surrender" (GUL); "about 60 of the enemy [killed?] including 3 officers" (12-R, reading uncertain) | B / A |
| Turkish dead buried at Beersheba (whole battle, both fronts) | "over 500" | PRES p. 31 | "over 500 Turkish corpses were buried on the battle-field" | C (whole battle) |
| Prisoners, 4th and 12th LHR (the slice) | ~674-738 | GUL p. 401; 12-D; GRANT-1 | "thirty-eight officers and 700 other ranks" (GUL); 12-D: "37 officers, 637 O/R" handed over; GRANT-1: "about 700 prisoners" | A/B |
| Prisoners, whole brigade incl. 11th LHR | 59 officers + 1,090 other ranks | GRANT-1; GRANT-2 | "The number of prisoners captured is 59 Officers and 1090 other ranks" | A |
| Guns and MGs taken | 9 field guns, 7 limbers, 3-4 MGs (GRANT-2 p. 3 has 10 guns and 5 MGs for the brigade) | GRANT-1; GUL p. 401 | "9 field guns, 7 ammunition limbers, 4 machine guns and about 700 prisoners" | A |
| Duration of the trench fight | a few minutes to ten minutes | GUL p. 398; PRES p. 29 | "In a few minutes the fight there was over" (GUL); "The whole position was in our hands in ten minutes" (PRES) | B / C |
| Move-off to the town | ~60 min (16:30-17:30); "less than an hour" from orders to saddle to the entry | 12-D; GUL p. 400 | "From the time when the 4th and 12th Regiments received orders to saddle to that of the entry into Beersheba, less than an hour had passed" | A / B |
| Ottoman artillery effect | shrapnel from the deployment on; "casualties trifling"; "the shells all went over the heads" | GUL p. 395; GRANT-2 | | A/B |
| Main trench | up to 10 ft deep, 4 ft wide; no wire | GUL pp. 395, 397 | | B |
| RHA support range | ~2,500 yd | PRES p. 29 | "galloped into action in the open, at a range of about 2500 yards" | B/C |

### 11.7 What is disputed

- **How many charged.** 500-900 riders. The establishment of two regiments is 1,044. GUL p. 403
  says "only 400 or 500 ... made touch". FALLS has one squadron of the 12th sent with the MG
  squadron, and 12-R has the 12th's C Sqn and RHQ "halted about 1 mile from BEERSHEEBA" in a wadi.
  The often-quoted 800 is not in any source reached.
- **The start and the length of the charge.** 2.7 km (PRES, from dead ground) to ~5 km (GUL,
  4 miles to the town less ~1 mile). The 1,100 ft contour (GRANT-1) gives a third fix, ±2 km.
- **Where the wounded fell.** GRANT-2: most on the approach. GUL: "nearly all the casualties ...
  at the trenches". They agree that the killed fell at the trenches, and that within ~800 m the
  approach was nearly free of hits.
- **The casualty count.** Killed 31-35; wounded 32-39. GRANT-1 (2 Nov) is the earliest. BDE-D's
  2/33 and 4/35 may include later deaths or the 11th LHR.
- **Times.** Move-off 16:30 (GRANT-2, 12-D, GUL) against 16:00 (4-D). In the town 17:30 (12-D)
  against "by 1800" (4-D) and "before six o'clock" (PRES).
- **Prisoners by the two regiments.** 674 (12-D, the 12th's hand-over, possibly the 12th alone)
  to 738 (GUL; 12-R's "In all 38 officers & 700 O/R" is probably both regiments). The brigade's
  1,149 includes the 11th's ~400, taken after the slice.
- **The sights.** Grant's report (A) is the only first-hand statement, and he wrote it as "afterwards
  found". It is the inference of officers who inspected captured rifles, not a count. GUL repeats
  it. No Ottoman account reached says anything. The **opposite reading**, sights lowered but the
  men shooting high from fear, cannot be excluded. Range for a band: a majority of rifles, not all.
- **Who held the trenches.** FALLS's Note: battalions of the 2nd Regiment (24th Division) south-east
  of the town; the 48th Regiment from the Khalasa road to Ras Ghannam (south). 300-800 men in the
  works charged (D).
- **The left-flank redoubt.** Hill 1180 (GUL, GRANT-1, 12-R) against "point 980" [?] (my reading
  of BDE-D). Silenced by the Essex Battery (GUL) or the Notts Battery (GRANT-1, FALLS).

### 11.8 What this encounter tests

Rule by rule, as built today:
- **Cavalry and horses (docs/22).** The horse's W' and blowing over a 3-5 km trot-then-gallop. At
  docs/22's numbers W' "lasts ~500 m at the charge", so the brigade would arrive blown unless the
  gallop is short or the speed lower: a direct test of the horse physiology over a distance 8x the
  Napoleonic charge. Horses unwatered for 30 h are a state (D) the model does not carry. Refusal
  at a steady front: men in a trench are not an upright front in the open, so the horses should
  jump or stop at the trench as an **obstacle**, not refuse. Riding down does not apply.
- **Obstacles (docs/20).** A trench 1.2 m wide and up to 3 m deep, to be jumped at the gallop
  (several horses shot "as Lawson's men galloped at this obstacle"; one horse "fell into the
  trench"). Does the map's trench profile (K4: "trench profile") give a horse a jump or a fall?
- **Small arms against a fast target (the effects law, A3, battle sight).** The repo's sight rule
  (`ballistics.rs`): within `BATTLE_SIGHT_MAX` (350 m) a man holds his weapon's `battle_zero_m`;
  beyond it, half the time he sets the judged range. Beersheba says the opposite at close range:
  sights left at 800 m, fire high, the last ~800 m nearly free of hits. Under the present rule the
  defenders would come down to their battle sight inside 350 m and the band below would fail.
  That is the point of the test.
- **Opening ranges by army (I4).** The defender's rifles open at long range (≥800 m by the sights).
  Its artillery, with shrapnel, overshoots a target closing at ~20-30 km/h (fuze and range not
  corrected).
- **N1 culmination / I5 a position giving itself up.** The trench garrison, under an order to retire
  and with horsemen behind it, surrenders after "a few minutes" and 30-60 killed with the bayonet
  at each point. The garrison breaks once riders are level with and behind it (N1's "enemy seen
  level with or behind the centre within 180 m"): a held-out test of that clause with horsemen.
- **M1 contact.** Men dismounted from horses fight in the trench with the bayonet against
  "superior numbers"; the killed-to-wounded ratio near 1:1 (GRANT-2) is the signature.
- **Senses (docs/37).** Light by lux at sunset and civil twilight (the defenders looking east into
  the dusk; the attackers riding into the sun); dust from the gallop as an obscurant (docs/42 §1);
  the battery's rangefinder useless "practically dark".
- **Wounds and function (docs/42 §5).** Horse hits as the main early loss: "many horses in the
  leading line were hit and dropped", 44 of the 12th's horses killed against 20 men.
- **Indirect fire (docs/42 §15).** The RHA batteries silencing the Hill 1180 MGs "with the first
  few shells" / "second shot" at ~2,500 yd in the dark.

What it needs that does not exist (one line each):
1. **A sight setting that persists**: each rifleman's sight is a state, changed at a cost in time and
   attention (D) and not changed under surprise. Sheet wanted: the Ottoman/German rifle drill on
   sight changes; the trajectory over the 800 m sight (the height of the path above the point of
   aim at 100-600 m) for the 7.65/7.92 mm Mauser (docs/42 has no table).
2. **Horses jumping trenches**: the take-off and the chance of a fall by width and speed (docs/22 has
   no jumping); sheet wanted (the cavalry manuals of 1907-1912 on jumping ditches).
3. **Mounted riflemen dismounting under fire**: horse-holders (one in four) and led horses taken
   "at the gallop to cover"; a rider who becomes a rifleman.
4. **A long approach for the horse model**: walk, trot and gallop over 3-5 km with W', and the speed
   of the Waler (no number reached; D).
5. **Horse hits as a separate target**: a rider whose horse falls (the horse is the larger target).
6. **An order to retire in force at the start** (Ottoman 16:00 order) as a defender state.
7. **Dust from horses** as a moving obscurant.
8. **A garrison's guns limbering to escape** and being overrun (9 taken).

### 11.9 Proposed bands (pack "1917-palestine", standing on "1916")

**Why 1916.** It has the SMLE and the Gewehr 98 (the nearest to the Ottoman Mauser), the Lewis,
the Hotchkiss, the MG 08, the 18-pdr and trench engineering. The horse and rider records come from
the napoleonic pack (`[horse.*]`, docs/22), with a Waler's numbers to be sourced. 1917 Palestine
adds horses, mounted riflemen, open desert and dusk. Scenario `beersheba-charge`: window as in
§11.3; run 16:25-17:45 (UTC+2); side 0 the 4th and 12th LHR with two RHA batteries, side 1 the
trench garrison, the Hill 1180 MGs and a share of the garrison guns.

| # | Metric | Label | lo | hi | Grade | Source |
|---|---|---|---|---|---|---|
| 1 | attacker_wins | the leading squadrons ride into the town by 17:45 | 0.6 | 1.0 | A | 12-D, 4-D, GRANT-1 |
| 2 | defender_breaks | the trench garrison breaks or gives itself up | 0.6 | 1.0 | A/B | GRANT-1, GUL pp. 397-398 |
| 3 | attacker_breaks | the charging regiments do not break | 0.0 | 0.2 | A | all |
| 4 | attacker_killed | Light Horse killed (incl. missing) | 26 | 40 | A | GRANT-1, BDE-D, GUL |
| 5 | attacker_incapacitated | Light Horse killed + wounded | 52 | 85 | A | GRANT-1 (64), GUL (67), BDE-D (74) |
| 6 | attacker_kw_share | killed + wounded per rider in the charge | 0.06 | 0.17 | A/D | as #5 over 500-900 riders |
| 7 | attacker_killed_share_kw (new) | killed / (killed + wounded) | 0.38 | 0.60 | A | GRANT-2: "high percentage of killed to wounded" |
| 8 | approach_hits_inside_800m_share (new) | share of the riders' mounted approach hits taken within 800 m of the works | 0.0 | 0.35 | B | GUL p. 397 |
| 9 | attacker_killed_share_at_works (new) | share of Light Horse killed within 50 m of the trenches | 0.6 | 1.0 | A/B | GRANT-2 p. 3, GUL p. 401 |
| 10 | defender_sight_high_share (new) | share of defender rifle shots at targets within 400 m fired with the sight at 700 m or more | 0.5 | 1.0 | A (one statement) | GRANT-2 p. 2 |
| 11 | first_volley_m | range of the first rifle fire from the trenches on the charge | 800 | 2000 | D/A | GRANT-2 (sights ≥800 m), GUL p. 395 |
| 12 | side_count (side = "defender", what = "killed") | Ottoman killed at the works in the slice | 70 | 200 | B/D | GUL pp. 397-398, 12-R |
| 13 | prisoners_taken | prisoners taken by the 4th and 12th LHR in the slice | 500 | 900 | A/B | GUL p. 401; 12-D; GRANT-1 (widened: in the slice, before the night's round-up) |
| 14 | defender_guns_taken (new) | Ottoman field guns taken | 6 | 10 | A | GRANT-1, GUL |
| 15 | attacker_horses_killed (new) | horses of the 4th and 12th LHR killed | 45 | 110 | A/D | 12-D (12th: 44, A); 4th not reached (D) |
| 16 | trench_fight_s (new) | from the first rider at the main trench to its surrender, s | 120 | 900 | B/C | GUL p. 398; PRES p. 29 |
| 17 | town_entry_s (new) | from the move-off to the first riders in the town, s | 1200 | 3600 | A/B | 12-D; GUL p. 400 |
| 18 | ride_through_share (new) | share of the charging riders who pass the works mounted and go on towards the town | 0.3 | 0.7 | B/D | GUL p. 398; FALLS p. 59; 12-R |

**What a builder may read before building.** The ground and the points of §11.3 (the trench line
and the start with their errors), the light (§11.3), the forces and their weapons (§11.4), the
orders (Grant's: three lines of a squadron, 4-5 yd between files, 300-500 yd between lines, the
gallop, bayonets in hand, through the town; the Ottoman 16:00 order to retire, and the wells to be
blown), the horses' state (fed and rested, not watered for ~30 h, a night march of 30+ miles), the
battery positions (at the point of deployment, ~2,500 yd), the trench profile (forward shallow
trench; main trench up to 3 m deep and 1.2 m wide, no wire; a redoubt; a gap).

**Held out** (the quantities he must not tune to): every band above. That includes the sight
statement of GRANT-2 and GUL p. 397 as a band (#10), the fall of hits within half a mile (#8), and
the killed-to-wounded ratio (#7). If a builder sets a defender sight rule from this encounter, #8
and #10 stop being held out and must be marked fitted. The rule should come from a source on
sight drill and surprise elsewhere (§11.8 need 1).

**Sources not reached (to try next).** The 4th LHR's Appendix E (AWM, perhaps filed under AWM4
10/9/34 in a part not digitised, or in AWM25 / AWM 3DRL papers of Bourchier); the Australian
Mounted Division diary for 31 Oct 1917 (AWM4 1/58/4 Part 3, C1351117, 42 pp.: seen in a search,
not read); the 4th MG Squadron diary; Erickson; *Yıldırım* (Hüseyin Hüsnü Emir, Turkish General
Staff); Kress; the 1:20,000 trench map "Trenches E. of BEERSHEEBA"; Wavell.

## 12. Ortona, 20-28 December 1943: a block of house-to-house fighting (written in place of Villers-Bocage)

Sub-agent "villers" for B4, 2026-12-11. Written blind to the model: no simulation was run, and no
panel file or model result was read. **The weak point first.** None of the battalion war diaries
of 2nd Canadian Infantry Brigade were read: The Loyal Edmonton Regiment, the Seaforth
Highlanders of Canada and 12th Canadian Armoured Regiment (Three Rivers) for December 1943 are on
LAC/Canadiana Héritage only as microfilm page images, and I did not try them for lack of time.
Neither the German 1. Fallschirmjäger-Division records nor the Tenth Army KTB were read; I have
them only as Nicholson quotes and cites them (C.R.S. 42092). The two texts read in full are
official: the Historical Section's **CMHQ Report No. 165** (1946), which quotes the war diaries
and HQ 1 Cdn Div's "Ortona" lessons paper of 16 Feb 1944, and **Nicholson's official history**
(1956), which adds the German side from captured records. Neither gives a chronology hour by
hour. Report 165 says so itself: "It is not desirable, nor possible from records available to
give a chronological or detailed account of the street fighting" (n. 70). The bands therefore
rest on day-level positions, distances and totals, not on minutes.

### 12.0 Why not Villers-Bocage: the judgement of the record

The task was to judge first whether the first fifteen minutes at Villers-Bocage (13 June 1944)
could be bounded in numbers from A/B sources. **With what could be reached here, they cannot.**
The A and B sources I read give day totals and disagree on the clock. The breakdown of the first
strike (vehicles by type, ranges, the minutes) is only in Taylor (1999) and Forty (2004). I
reached neither: Taylor's books are not on open-access shelves, and on archive.org both are
lending or browse copies whose text cannot be read. I had their figures only as cited by
Wikipedia, which the standard does not allow as a source of numbers. What the open A/B record
does give:

| Quantity | Value | Source (reached as text) | Grade |
|---|---|---|---|
| 4 CLY vehicle losses, the whole of 13 June | "20 Cromwells, 4. Fireflys, 3 Humber SCs, 3 Staurts [sic], 1 1/2 - track" | 4 CLY war diary, WO 171/856, 13 Jun, transcribed at https://www.normandywarguide.com/war-diaries/4-county-london-yeomanry-june-44 | A (transcription) |
| the column split, RHQ lost | "Coln split at 823578 by two Tigers, RHQ brewed up complete." | same | A |
| times | "A Sqn surrounded and attacked at 1000 hrs by Tigers and infy ... At 1030 hrs, CO ... reports posn untenable, withdrawal impossible. 1035 hrs all stations go off the air." | same | A |
| 4 CLY men | 12 officers missing; "76 ORs missing, 5 wounded in action, 4 killed in action" | same | A |
| losses, all of the engagement | "In all 25 tanks, 14 armoured trucks and 14 Bren carriers had been lost in the engagement." | Ellis, *Victory in the West* I (HMSO 1962) p. 254, https://archive.org/download/victory-west-vol-1/VictoryWestVol1_djvu.txt | B |
| the clock disagrees | "1000 hrs. 4 C.L.Y. entered VILLERS BOCAGE and passed through it"; 4 CLY: "Regt move fwd first light" | 1/7 Queen's war diary, 13 Jun 1944, https://queensroyalsurreys.org.uk/ww2/ww2-diaries/1-7th-bn-queens-royal-regiment/1944/1-7th-War-Diary-June-1944.pdf | A |
| the afternoon in the town | "Bn. 6 pdrs. Claimed 4 Mk. VI"; "At least one Tiger & one Mk. IV were K.O'd" by PIAT and sticky bomb | same | A (claims) |

Taylor's figures, as cited by Wikipedia and not verified: 13-14 tanks, two anti-tank guns and
13-15 transport vehicles in under 15 minutes (Forty 2004 p. 66); the Tiger first seen "fifty
yards away" (Forty p. 57); and less than 250 yd of view on either side of the road (Taylor p. 16;
Hastings 1950 p. 350). The 1 RB and 22 Armd Bde diaries (WO 171) are not transcribed online. The
German claim, in the PK report, Wittmann's radio talk and the Swords recommendation, was not
reached; Agte is not on open shelves. So no band for the 15-minute slice would stand on A/B text
that I read, and fewer than eight could be written. Villers-Bocage could still be done from Taylor
and Forty on paper; the sources above are the start. The rest of this section is Ortona, as the
brief directs.

### 12.1 Why this encounter, and the slice

**What is new to the simulator.** Fighting inside a built-up town of masonry houses four storeys
high, packed wall to wall: houses defended floor by floor, rubble barricades with mines in them,
houses blown down onto the attackers, and "mouse-holing" through party walls with demolition
charges. Tanks fight in streets as assault guns and are stopped by rubble. Anti-tank guns fire HE
and AP into houses at a few metres. Mortar area fire is used and found to do little. Ortona is
the case Report 165 calls "a new model on which training for street fighting could be based" (para 244).

**The slice (main scenario `ortona-corso-22dec`).** One day of the Edmontons' advance up the
Corso Vittorio Emanuele, 22 Dec 1943. It runs from Piazza Vittoria (about today's Piazza Porta
Caldari) to the Piazza Municipale (about today's Piazza della Repubblica), 385 m along the axis.
The window is about 450 x 350 m, centred near 42.3537 N, 14.4032 E. The time is from first light
(~07:00 local) to nightfall (~16:45). **The forces in the slice:** L Edmn R "A" Coy (left of the
Corso) and "D" Coy (right), with "B" Coy guarding the flank towards the esplanade. Tanks of "C" Sqn
12 Cdn Armd Regt (Three Rivers) follow the infantry, and two 6-pdrs fire HE into the windows. On
the German side, part of II./Fallschirmjäger-Regiment 3, the only German battalion in the town
until 24 Dec.

**Second scenario (`ortona-week`).** The whole fight in the town, 21 Dec at first light to 08:00
on 28 Dec, about 1,100 x 550 m. Its totals carry the loss bands. It is costly to build (two
battalions, a week, four storeys) and is a stretch case.

**Drills (`drill-mouse-hole`, `drill-house-charge`).** One row of houses cleared by charges
through party walls, and one occupied house blown by a prepared charge, for the per-event bands.

### 12.2 Sources and grades

| Key | Source | Reached? | Grade |
|---|---|---|---|
| [R165] | Historical Section CMHQ, Report No. 165, *Operations of 1 Cdn Inf Div and 1 Cdn Armd Bde in Italy, 25 Nov 43 - 4 Jan 44* (J.A. Porter, 1946), paras 239-266, Appx "B". The DND PDF via the Wayback Machine: https://web.archive.org/web/20220326232507/http://www.cmp-cpm.forces.gc.ca/dhh-dhp/his/rep-rap/doc/cmhq/cmhq165.pdf | full text (Word-made PDF) | B (an official narrative quoting A: the war diaries and HQ 1 Cdn Div's "Ortona" lessons of 16 Feb 44) |
| [NIC] | G.W.L. Nicholson, *The Canadians in Italy 1943-1945* (Official History of the Canadian Army in the Second World War, vol. II, Ottawa 1956), ch. XI pp. 323-333 and notes 119-174. DND PDF via Wayback: https://web.archive.org/web/20150621204820/http://www.cmp-cpm.forces.gc.ca/dhh-dhp/his/docs/Italy_e.pdf | full text | B (quoting the German records as A) |
| [LESS] | HQ 1 Cdn Div, "Ortona - Resume of Lessons Learned and Experience Gained", 16 Feb 1944 (NIC n. 126; R165 "Ortona, loc cit") | only as quoted in R165/NIC | A, quoted in B |
| [10A] | Tenth Army KTB and appendices, 21-29 Dec 43; 1. FJ-Div daily reports (NIC nn. 129-173) | only as quoted in NIC | A (German), quoted in B |
| [WD-LER] | War diary, The Loyal Edmonton Regiment, Dec 1943 (LAC RG 24) | **not reached** (microfilm images on Canadiana Héritage; not tried for lack of time) | A |
| [WD-SH] | War diary, Seaforth Highlanders of Canada, Dec 1943 | only as quoted in R165 paras 248, 265 | A, quoted in B |
| [WD-12] | War diary, 12 Cdn Armd Regt, Dec 1943 | **not reached** | A |
| [ATK] | 1 Cdn A/Tk Regt WD, Appx 12, "Employment of A/Tk Guns, Ortona Area" (R165 para 253; NIC n. 137) | only as quoted | A, quoted in B |
| [HYP] | HyperWar's copy of Nicholson ch. XI (https://ibiblio.org/hyperwar/UN/Canada/CA/Italy/Italy-11.html) | an empty page (footnote numbers only) | - |
| [OSM] | OpenStreetMap, Overpass API, 2026-12-11 | yes | survey of today |
| [SRTM] | SRTM 30 m via api.opentopodata.org (srtm30m), 2026-12-11 | yes, 7 points | surface model |
| - | Zuehlke, *Ortona* (1999); Christie, *Hard-won Victory* (2001); McGeer; the DTIC report "Breaching Walls in Urban Warfare" (ADB006686, 1975) | not read (archive.org lending/browse only; the DTIC item not opened) | C |

### 12.3 The ground

**Light.** Computed with the NOAA approximation at 42.355 N, 14.404 E, on UTC+1. The clock the
Canadians kept is not stated (D). Sunrise 07:27 and sunset 16:32 on 20 Dec; 07:29 and 16:34 on
24 Dec; 07:31 and 16:36 on 28 Dec. Civil twilight begins about 30 min before sunrise and ends
about 30 min after sunset. The moon was 23 days old on 20 Dec, 27 days on 24 Dec, and new on
about 27 Dec, so the nights of the battle were dark: a waning crescent rising before dawn, then
none. Weather: R165 para 272 records "heavy rain during the night" of 22/23 Dec on 1 Bde's front.
Dust and smoke "curtained attacker and defender from beyond their immediate house or block"
(R165 para 256).

**The town as the sources give it.** NIC p. 324: "This newer part of the town was laid out in a
system of rectangular blocks, although only the main thoroughfares were wide enough to allow
the-passage of a tank. The buildings were packed wall to wall, and rose generally to a height of
four storeys." NIC p. 325: "A deep ravine west of Ortona restricted the townsite to an average
width of 500 yards-about one third of its length from north to south." R165 para 245: "stone and
brick buildings several storeys high were built one against the other; narrow straight streets
divided the town into recognizable but irregular blocks." The old town lies round the castle at
the north-east, "with its tall, narrow houses and dark, cramped streets" (NIC p. 324).

**Points** (WGS84). Distances are flat-earth.

| Point (1943 name) | lat, lon | How fixed | Likely error |
|---|---|---|---|
| Piazza Vittoria, south end of the built-up Corso (21 Dec night line) | 42.35202, 14.40269 | taken as OSM way 923764147, Piazza Porta Caldari, at the south end of the Corso Vittorio Emanuele (way 315003085). An inference: NIC p. 325 puts Piazza Vittoria "within a quarter of a mile" (402 m) of the central square, and this point is 385 m from it | 80 m (D) |
| Corso Vittorio Emanuele (the axis) | 42.3523-42.3549, 14.4027-14.4035 | OSM ways 315003085, 1415162928, 466892048, 1415162927, 466892047 (pedestrian today) | 10 m |
| Piazza Municipale (night line, 22 Dec) | 42.35541, 14.40363 | taken as OSM way 466894060, Piazza della Repubblica, next to the town hall (way 438509583, amenity=townhall, 42.35565, 14.40348). The 1943 name is not on OSM: an inference | 50 m (D) |
| Piazza San Tommaso, before the cathedral (night line, 23 Dec) | 42.35715, 14.40490 | OSM way 207889126; Basilica di San Tommaso, relation 19179208 | 15 m |
| Corso Umberto I (to the castle) | 42.35652, 14.40409 (centre) | taken as today's Corso Giacomo Matteotti, OSM way 207888298, running from the square towards the castle. The renaming is my inference and is unsourced | 100 m (D) |
| Via Tripoli (exit to the coast road) | 42.35822, 14.40294 | OSM way 58887757 | 10 m |
| Via Cavour, Corso Garibaldi, Via Monte Maiella (Seaforth sector, esplanade) | 42.35671, 14.40317; 42.35416, 14.40388; 42.35491, 14.39952 | OSM ways 207888704, 815856826, 183653209 | 10 m |
| Castello Aragonese (taken 28 Dec) | 42.358833, 14.406327 | OSM relation 3907217 (ruins) | 20 m |
| Santa Maria di Costantinopoli (Seaforth "C" Coy, 21 Dec; Christmas dinner) | 42.349348, 14.406456 | OSM way 846710128 | 15 m |
| cemetery (the Edmontons' final objective) | 42.360328, 14.400044 | OSM way 207895468 (Cimitero di Ortona) | 30 m |

**Distances.** Porta Caldari to Piazza della Repubblica 385 m: the 22 Dec advance. Piazza della
Repubblica to Piazza San Tommaso 220 m: NIC gives "200 yards" (183 m) for 23 Dec. San Tommaso to
the castle 221 m. Piazza della Repubblica to Via Tripoli 317 m. Porta Caldari to the castle
814 m. Santa Maria di Costantinopoli to the castle 1,054 m.

**Elevation.** SRTM 30 m, sampled 2026-12-11. It is a surface model, so it includes roofs.
Porta Caldari 73 m, Piazza della Repubblica 68 m, Piazza San Tommaso 65 m, the castle 51 m,
Santa Maria di Costantinopoli 73 m, cemetery 60 m. A point 330 m east of the cathedral, by the harbour, is
2 m. So the town is a plateau sloping gently north from about 73 to 60 m, with a fall of about
60 m within some 300 m to the harbour on the east (NIC p. 324: "an almost precipitous cliff") and a ravine on the west. Better data: Italy's TINITALY 10 m DEM
(INGV) and the Regione Abruzzo DTM/LiDAR exist as far as I know (D: not checked or downloaded).

**What survives.** Today's street names and line match the 1943 axis: Corso Vittorio Emanuele,
Via Cavour, Corso Garibaldi, Via Monte Maiella, Via Tripoli, Piazza San Tommaso. The OSM grid of
rectangular blocks in the newer town matches NIC's description. Two names changed: the town hall
square is now Piazza della Repubblica, and there is a "Piazza degli Eroi Canadesi" (old_name
Piazza Plebiscito, way 438509585) beside it. Corso Umberto I is not on today's map. The town was
heavily damaged and rebuilt; how much of it was rebuilt was not measured (D). Not reached: the
1943 town plan (R165 Map "F", not in the text PDF); the IGM 1:25,000 sheet of the period;
1943-44 air photographs (NCAP holds Italian sorties; not checked).

**What the map must show.** Terraced blocks of 4-storey masonry houses with party walls. Streets
5-10 m wide; only the Corso and the main thoroughfares are wide enough for a tank. Rubble
barricades with mines across the side streets. A clear Corso, "free of barricades for 300 yards
or more" (NIC p. 325), with a rubble pile 25 yd short of the square. Upper storeys and
windows. Cellars, where the civilians sheltered (R165 para 258). The cliff to the east and the
ravine to the west.

### 12.4 Forces by sub-unit

| Side | Sub-unit | Men (range) | Weapons and counts | State | Source |
|---|---|---|---|---|---|
| Can | L Edmn R, A, B, C, D Coys + Bn HQ | 4 rifle coys of 60-90 each on 21-22 Dec (D, from the "80 - 90" usual fighting strength); "three companies of 60 men each" from 23 Dec | rifles, Brens, Stens/Thompsons (D: counts not sourced), PIATs, 2-in and 3-in mortars, No. 36 grenades, Beehive charges; pioneers | worn by the Gully fighting; "none of the infantry battalions ... had received any reinforcements since crossing the Sangro" (NIC p. 327); two drafts of over 100 each arrived after Christmas (R165 para 256) | NIC p. 327; R165 paras 252, 256, Appx "B" para 6 |
| Can | Seaforth of C.: "C" Coy from 20 Dec; the battalion committed on the afternoon of 21 Dec (NIC p. 325); "D" Coy on the Edmontons' left on 22 Dec (NIC p. 327) or the morning of 23 Dec (R165 para 251); the rest of the battalion in the town on the afternoon of 23 Dec (R165 para 253) | as above | as above | "C" Coy "had already suffered heavily" at Santa Maria di Costantinopoli (R165 para 248) | R165 paras 248, 251, 253; NIC pp. 325, 327 |
| Can | "C" Sqn 12 Cdn Armd Regt (Three Rivers), relieved by "B" Sqn on 24 Dec | 12 tanks with the force on 20 Dec; 4 disabled by mines on the approach | Shermans, 75 mm (model not stated) | a troop at a time in the streets | R165 paras 242, 247, 253; NIC p. 323 |
| Can | battalion 6-pdrs; 90 A/Tk Bty R.C.A. (6- and 17-pdrs) | "eight anti-tank guns" forward on the night of 20 Dec | AP then HE into walls; 17-pdrs from a ridge at 1,500 yd | dragged into houses and rubble | R165 paras 242, 251, 253; NIC pp. 323, 327 |
| Can | a platoon of medium machine-guns (Saskatoon Light Infantry, D: unit not named in the text) | 1 platoon | Vickers (D) | - | R165 para 242 |
| Ger | II./FJR 3 (in the town from the start) | not given (D: 300-600) | "heavy allotment of automatic weapons"; MG; grenades; anti-tank guns behind barricades; a flamethrower; Panzerschreck ("Ofenrohre"); Faustpatrone | "fresh, well trained and equipped" (NIC p. 326) | NIC pp. 326, 328-329; R165 paras 246, 262 |
| Ger | II./FJR 4 (from 24 Dec) | not given | as above | held in reserve at Torre Mucchia, 3 mi north | NIC p. 328 and note |
| Ger | engineers (demolitions, mines, booby traps) | not given | Teller and S-mines, prepared charges | - | R165 para 250 |

### 12.5 The sequence with times (local; the Canadian clock, D)

| Time | Event | Source with quotation |
|---|---|---|
| 20 Dec 10:00 | bridge on the main axis done; tanks to "Cider" crossroads | NIC p. 323: "By 10:00 a.m. on the 20th sappers of the 4th Field Company R.C.E. had repaired the blown bridge" |
| 20 Dec 12:00-14:26 | Edmontons + C Sqn advance 3,000 yd behind a barrage to the edge of town | NIC p. 323: "At 2:26 p.m. the Edmontons were on their objective ... and had produced 14 German prisoners"; R165 para 241: "Zero was 1200 hrs" |
| 20 Dec night | the outskirts held | NIC p. 323: "eight anti-tank guns and a platoon of medium machine-guns. were brought forward to join the twelve tanks" |
| 21 Dec first light to nightfall | two companies clear the outskirts to Piazza Vittoria | NIC p. 325: "spent the whole of 21 December clearing the score or more of scattered buildings ... By nightfall they had reached the Piazza Vittoria"; R165 para 247: the tanks "had destroyed two of the anti-tank guns" |
| 22 Dec before first light | patrols find the demolitions | NIC p. 325: "The Corso Vittorio Emanuele was free of barricades for 300 yards or more, but all other lines of advance were blocked by the debris of houses" |
| 22 Dec day | A Coy left, D Coy right, B Coy on the flank; house by house to the square | NIC p. 326: "Company tasks were divided into platoon and section objectives, and commanders instituted a strict system of reporting each house clear before starting on the next ... By nightfall the Edmontons had reached the Piazza Municipale, but 25 yards short of it a high pile of rubble stopped further advance by the tanks." |
| 23 Dec day | a troop of tanks crosses the rubble; 200 yd to Piazza San Tommaso; another company to the south end of Corso Umberto I; the Seaforth come in on the left | NIC p. 326: "it took the infantry the whole of that day to cover the 200 yards to the wide Piazza San Tommaso" |
| 23 Dec | the German side admits the entry | NIC p. 328, Tenth Army KTB: "two battalions, supported by flamethrowers* and 17 tanks ... used as artillery" |
| 24 Dec | II./FJR 4 committed; B Sqn relieves C Sqn | NIC p. 328; R165 para 253 |
| 24-27 Dec | house by house; mouse-holing; Seaforth to Via Monte Maiella | R165 paras 253-256; NIC p. 327 |
| night 24/25 Dec | Seaforth A Coy section buried by charges under the school | R165 para 265 (WD Seaforth): "the enemy below prepared charges under the building, burying six of the men" |
| 25 Dec | Christmas dinner in relays, 11:00-19:00, in Santa Maria di Costantinopoli | NIC p. 330 |
| night 26/27 Dec (R165) / "the 27th" (NIC) | an Edmonton house blown with an officer and 23 men in it; two German-held houses blown in reply | R165 para 257; NIC p. 331 |
| 27 Dec morning | Herr gets leave to withdraw "during the coming night" | NIC p. 332 |
| 28 Dec 08:00 | the Seaforth report the enemy gone; the castle empty; PPCLI occupy without a shot | R165 para 259: "at 0800 hrs 28 Dec ... the Seaforth reported that the enemy had withdrawn" |

### 12.6 The quantities

| Quantity | Value (range) | Source | Quotation | Grade |
|---|---|---|---|---|
| advance on 22 Dec along the axis | 385 m (Piazza Vittoria to Piazza Municipale, OSM), +-100 m for the two identifications | NIC pp. 325-326; OSM | "within a quarter of a mile of the central square" (p. 325); "By nightfall the Edmontons had reached the Piazza Municipale" (p. 326) | B (+ D for the identification) |
| advance on 23 Dec | 183 m (200 yd); 220 m on OSM | NIC p. 326 | "the whole of that day to cover the 200 yards" | B |
| advance on 21 Dec | "the score or more of scattered buildings" of the outskirts | NIC p. 325 | as quoted | B |
| tanks stopped by rubble | 25 yd (23 m) short of the square on the night of 22 Dec | NIC p. 326; R165 para 249 | "25 yards short of it a high pile of rubble stopped further advance by the tanks" | B (A: WD 12 CAR, 22 Dec) |
| clear length of the main street | 300 yd (274 m) or more | NIC p. 325; R165 para 249 | "free of barricades for 300 yards or more" | B |
| tanks lost in the town, 21-28 Dec | no more than 3 destroyed beyond repair | R165 para 261 | "no more than three of 12 Cdn Armd Regt's tanks wee [sic] destroyed beyond repair" | B (quoting A) |
| tanks disabled by mines on the approach, 20 Dec | 4 (1 "completely blown up") | R165 para 242 | "had four tanks disabled in the drive to Ortona, one of which was completely blown up" | B |
| German anti-tank guns destroyed by tanks, 21 Dec | 2 | R165 para 247 | "the tanks had destroyed two of the anti-tank guns" | B |
| L Edmn R casualties, nine days to the castle | 172, of which 63 fatal | NIC p. 333 | "its casualties for the nine days which ended at Ortona Castle numbered 172, of which 63 were fatal" | B |
| Seaforth casualties | 41 killed, 62 wounded (103) | NIC p. 333 | "The Seaforth Highlanders lost 41 killed and 62 wounded." | B |
| killed share of killed+wounded | 0.37 (LER), 0.40 (Seaforth) | derived from the above | - | B |
| all Canadian casualties, the eight-day battle | 650 all ranks (incl. 1 Bde west of the town) | NIC p. 333 | "the total Canadian casualties in the eight-day battle to 650 all ranks" | B |
| German losses, 1. FJ-Div, 20-28 Dec | 455 in all (68 killed admitted; 205 missing); about 100 bodies found unburied in the town | NIC p. 333, from Tenth Army returns | "the 1st Parachute Division reported total losses of 455 for the period 20-28 December ... Although Heidrich admitted only 68 killed, the finding by the Canadians of the unburied bodies of about 100 paratroopers in the town" | B (quoting A) |
| German battalions at the end | each "merely one company" strong | NIC p. 333 (Wentzell, 29 Dec) | "Each of Heidrich's battalions has now a strength of merely one company" | A quoted in B |
| Edmonton strength from 23 Dec | three companies of 60 | NIC p. 327; R165 para 252 | "Jefferson was reduced to fighting on a basis of three companies of 60 men each" | B |
| usual rifle-company fighting strength | 80-90 (light-scale 110) | R165 Appx "B" para 6 (Fighting State, 2 Jan 44) | "the usual fighting strength of a rifle coy (110 at light scale) seldom exceeds 80 - 90 men" | A (in B) |
| mouse-holing: charges to the first breach | 2 (the first met a double wall) | R165 para 255, quoting [LESS] Appx "B", "Company Commander's Story" | "there was no hole. What we through [sic] was one wall was actually two walls. Again we set a 'Beehive' ... and this time found ourselves in the next house." | A (in B) |
| mouse-holing effect on the houses opposite | the Germans left them | R165 para 255; NIC p. 327 | "to their surprise they found that automatically the Germans vacated the houses on the opposite side" | A (in B) |
| 3-in mortar area shoot | 1,100 rounds, "limited" effect | R165 para 260 | "1,100 rounds of 3-inch mortar ammunition was expended; but the effect had been limited and it became necessary for the infantry to clear house by house" | A (in B) |
| grenades, the week | 4,000 No. 36; 2,000 No. 77 smoke | R165 para 260 | "4,000 No. 36 grenades and 2,000 No. 77 smoke grenades had been expended during the week" | A (in B) |
| demolition charge | 30 lb of explosive in a 4-gallon tin | R165 n. 71 | "30 pounds of explosive in a \"non returnable\" four gallon petrol tin" | A (in B) |
| anti-tank guns against houses | AP through the wall, then HE; "one round ... usually sufficient" for a tile roof; 17-pdrs at 1,500 yd | NIC p. 327 ([ATK]) | "first penetrating an obstructing wall with an armour-piercing round fired at close range, and then sending a high-explosive shell through the breach"; "From a ridge south-east of the town two 17-pounders, firing at a range of 1500 yards" | A (in B) |
| PIAT indoors | unsafe | R165 para 260 | "soon discovered to be unsafe to discharge inside houses because of the heavy back blast and the danger of the roof collapsing" | A (in B) |
| the house blown on 26/27 Dec | 24 in the house (1 officer + 23); of 12 under the ruins, 4 out alive, 1 more after 72 h (R165); "only four men were dug out of the ruins alive" (NIC) | R165 para 257; NIC p. 331 | as quoted | B |
| the reply | two houses blown, "nearly two German platoons" estimated destroyed | NIC p. 331; R165 para 257 | "it was estimated that nearly two German platoons were destroyed" | B (an estimate) |
| houses re-taken | a platoon pulled back to mortar a block; the Germans back in it afterwards | R165 para 253 | "After a heavy concentration the enemy were found to be in possession again, and had to be cleared out a second time." | B |

### 12.7 What is disputed

- **The house blown on 26/27 Dec.** R165 says 1 officer and 23 men were lost and gives the night
  of 26/27. Of "the twelve men" dug for, four came out alive and one more after 72 hours, and
  "the remainder ... were dead". NIC says "On the 27th ... only four men were dug out of the ruins
  alive". So the dead are 7 to about 20 of 24. Range: dead 7-20, out alive 4-17.
- **German losses in the town.** 455 is the whole division for 20-28 Dec, partly outside the
  town against 1 Bde. The 68 killed is Heidrich's figure. About 100 bodies were found in the town.
  Range for the town (killed + wounded + missing): about 250-455 (D for the lower bound).
- **German strength.** No source read gives the strength of II./FJR 3 or II./FJR 4. A battalion
  "of merely one company" at the end, after losses of about 250-455 across two battalions,
  suggests a start of about 300-600 each (D).
- **Edmonton strength on 22 Dec.** Between 4 x 60 and 4 x 90 rifle-company men (D). The NIC
  count of 172 casualties over "nine days" includes 20 Dec, outside the town.
- **Clock.** No source read gives an hour inside the town except 08:00 on 28 Dec. Day-level
  phases only.
- **Place names.** Piazza Vittoria = Porta Caldari, Piazza Municipale = Piazza della Repubblica
  and Corso Umberto I = Corso Matteotti are my inferences from OSM and the distances in the
  text (D). A period town plan would settle them.

### 12.8 What this encounter tests

Rule by rule, against what is built today:

- **I4, the checked section** (two failed bound cycles, then down and "unable"; the platoon
  answers once). The Ortona method is the opposite of a bound across the open: section and
  platoon objectives of one house each, and "a strict system of reporting each house clear
  before starting on the next". The test is whether a checked section in a house turns to the
  next wall rather than the street.
- **I5** (an attack that stops and renews; lifting fire for one's own assault). A company
  stopped by a defended house pulls back so the block can be mortared, then attacks again. It
  finds the Germans back in (R165 para 253): fire that lifts lets the defender return.
- **N1, culmination of a formed body.** Not applicable. Neither side was a formed body. The
  Germans did not rout; they left by order on the night of 27/28 Dec. A model that breaks the
  defenders on seen losses of 0.26 would be wrong here.
- **A3, one penetration law against cover** (docs/40): brick 2.7, stone 1.9. The 6-pdr AP
  through a house wall, then HE through the breach; one 6-pdr round to break a tile roof; a 75 mm
  tank shell "smashing gaping holes in the walls" (NIC p. 326). Rifle and MG fire through party
  walls should mostly fail.
- **Tanks** (docs/13, 24): "no shot with a friend in the line of fire" in a 7 m street;
  acquisition at very short range; the anti-tank gun sited behind a barricade to hit a tank's
  belly as it climbs the rubble (R165 para 251). The tanks were stopped by a rubble pile 25 yd
  short of the square, and only 3 or fewer were destroyed in a week, so tank losses in the town
  should be small.
- **Anti-tank guns** (docs/21): crews firing from inside houses and over rubble at a few metres,
  and at 1,500 yd into a sea front; the gun used against houses, not tanks.
- **Obstacles** (docs/20): rubble barricades with Teller and S-mines; booby-traps; prepared
  charges in houses (`walls_damage`, `rubble_span`).
- **Walls and routing** (docs/36): walls block by default; the outline with doors and windows
  (`[[map.building]]`); a breach by charge as the preferred entry (docs/36 §5, the FM 31-50 row).
  Ortona gives the numbers for that: 2 charges for the first breach of a double party wall, and
  the drill sequence.
- **Senses** (docs/37): dust and smoke inside a block; 2-in mortar smoke to cross streets
  (R165 para 260); dark nights for infiltration and charge-laying.
- **Suppression** (only near misses within a few metres today): the 1,100-round 3-in mortar
  area shoot with "limited" effect on men inside masonry houses. The present rule may be right
  here; the area-fire gap does not hurt this case.
- **Wounds and function; per-man ammunition counts**: the killed share 0.37-0.40, and the
  grenade expenditure of the week (4,000 No. 36).

**What it needs that does not exist** (from docs/36 §5 and §9, "not built"):
- storeys and floors: an eye and fire height per man inside, upstairs windows over the street;
- inner walls and rooms, or at least party walls between terraced houses as separate breachable walls;
- a breaching drill: a charge on a party wall, the section waiting at ground level, the rush through;
- a house demolished by a prepared charge with men inside (collapse of a whole building, not one span);
- cellars as shelter (civilians and troops);
- re-occupation of a cleared house by the defender (a "held" state for a cleared building);
- a defender who leaves by order at night (withdrawal as a decision, not a rout);
- the PIAT's back-blast hazard indoors; the Panzerfaust, Panzerschreck and a flamethrower on the German side;
- the Commonwealth small arms, the 6- and 17-pdr guns and the Sherman for an Italian 1943 pack.

### 12.9 Proposed bands (pack "1943-italy", standing on "1944")

**Why 1944.** The 1944 pack has the German small arms (Kar 98k, MG 42, MP 40, MG 34), the
Panzerfaust and Panzerschreck, the M4 Sherman (75 mm), the 57 mm (6-pdr) gun, mines and demolition
charges. The 1943 Italian fight adds the Commonwealth infantry weapons, the 6-pdr and 17-pdr
(57 mm and 76.2 mm), the No. 36 grenade, the Beehive charge and the PIAT. Weather and light are
December's.

Scenarios: `ortona-corso-22dec` (main), `ortona-week` (stretch), `drill-mouse-hole`,
`drill-house-charge`.

| # | Scenario | Metric | Label | lo | hi | Grade | Source |
|---|---|---|---|---|---|---|---|
| 1 | ortona-corso-22dec | event_time | first light to the leading infantry at Piazza Municipale | 21600 | 36000 | B | NIC pp. 325-326; R165 para 249 |
| 2 | ortona-corso-22dec | displacement_m (attacker, the day) | advance along the Corso in the day | 250 | 480 | B | NIC pp. 325-326; OSM |
| 3 | ortona-corso-22dec | tank_stop_gap_m (new) | tanks stopped short of the square by rubble | 0 | 60 | B | NIC p. 326; R165 para 249 |
| 4 | ortona-corso-22dec | attacker_vehicles_lost | tanks destroyed beyond repair in the day | 0 | 1 | B | R165 para 261 (3 at most in a week) |
| 5 | ortona-corso-22dec | attacker_incapacitated | Edmonton killed+wounded in the day | 8 | 40 | D | NIC p. 333 (172 in nine days, mean 19) |
| 6 | ortona-week | attacker_wins | the town clear (the defender gone) by the end of the week | 0.6 | 1.0 | B | R165 para 259; NIC p. 333 |
| 7 | ortona-week | attacker_breaks | the Canadian battalions do not break | 0.0 | 0.2 | B | NIC pp. 326-333 |
| 8 | ortona-week | defender_breaks | the paratroopers do not rout before ordered out | 0.0 | 0.2 | B | NIC p. 332 (withdrawal by leave, 27 Dec) |
| 9 | ortona-week | attacker_vehicles_lost | tanks destroyed beyond repair in the town | 0 | 3 | B | R165 para 261 |
| 10 | ortona-week | killed_share_of_kw (new; side_count killed over kw, attacker) | killed share of Canadian killed+wounded | 0.30 | 0.45 | B | NIC p. 333 |
| 11 | ortona-week | attacker_defender_losses | Canadian to German losses in the town | 0.5 | 1.5 | D | NIC p. 333 |
| 12 | ortona-week | defender_loss_share (new) | share of the German garrison lost by 28 Dec | 0.5 | 0.85 | D | NIC p. 333 (Wentzell) |
| 13 | ortona-week | grenades_per_man_day (new) | No. 36 grenades per attacking infantryman per day | 0.5 | 2.0 | D | R165 para 260 |
| 14 | drill-mouse-hole | charges_per_breach (new) | Beehive charges to open a party wall | 1 | 2 | A | R165 para 255 ([LESS] Appx "B") |
| 15 | drill-mouse-hole | opposite_houses_abandoned (new) | the defenders leave the houses opposite a row cleared from inside | 0.5 | 1.0 | B | R165 para 255; NIC p. 327 |
| 16 | drill-house-charge | side_count killed, share (attacker: the men in the house) | dead of the men in a house blown by a prepared charge | 0.3 | 0.85 | B | R165 para 257; NIC p. 331 |

**Ranges, from the text, not narrowed.**
- #1: the day ran from first light (about 07:00) to nightfall (about 16:45). The square was
  reached "by nightfall", so after 6-10 h.
- #2: 385 m on OSM, widened for the two identifications (+-100 m) and for the start line
  within Piazza Vittoria.
- #3: 25 yd = 23 m, widened.
- #4: no more than 3 tanks in a week; 0-1 in a day.
- #5: 172 casualties over nine days (20-28 Dec) is a mean of 19 a day. The spread across days
  is unknown (D).
- #11: Canadian in-town losses about 275-350 (LER 172 + Seaforth 103 + the tank and anti-tank
  crews, D) against German losses in the town of about 250-455.
- #12: at the end each battalion was "merely one company", which for a battalion of 3-4
  companies (D) is a loss of 0.6-0.8, widened.
- #13: 4,000 grenades over 7 days by about 300-700 infantry of two battalions at the front (D)
  gives 0.8-1.9.
- #16: of 24 men, 7 to 20 dead.

**What a builder may read before building:** the ground of 12.3 (OSM, SRTM, the descriptions of
the houses, the clear Corso, the rubble piles and the 25-yd stop, the cliff and ravine); the
forces and weapons of 12.4; the orders of the day (22 Dec: A left of the Corso, D right, B the
flank by the esplanade, section objectives a house each, report each house clear; tanks follow
when the street is swept; two 6-pdrs fire HE into the windows ahead); the light (12.3); the start
line at Piazza Vittoria, the defenders in the blocks either side of the Corso and in the upper
storeys, the mines in the rubble; the drill sequence of the Beehive breach (R165 para 255) as a
doctrine, not as a result.

**Held out:** every band above. The builder must not tune to: the day's advance and its time,
where the tanks stop, the tank losses, the casualties and their killed share, the exchange
ratio, the German losses, grenade use, the charges per breach, the houses abandoned opposite, and
the dead in a blown house.

### 12.10 Not reached / routes tried

- Villers-Bocage: Taylor, *Villers-Bocage Through the Lens* (1999) and *Operation Perch: the
  Complete Account*; Forty (2004); Agte; Marie (2004); Hastings, *The Rifle Brigade in the Second
  World War* (1950, archive.org bwb_KV-749-795, browse only); the 1 RB, 22 Armd Bde and 7 Armd
  Div war diaries (not among the normandywarguide.com transcriptions); the German PK report and
  Wehrmachtbericht text. Routes: archive.org full-text search (lending and browse copies only),
  web search, normandywarguide.com.
- Ortona: the L Edmn R, Seaforth and 12 CAR war diaries (Canadiana Héritage microfilm, not
  tried); HQ 1 Cdn Div "Ortona - Resume of Lessons Learned" (16 Feb 44) in full; the AHQ
  "Capture of Ortona" annex; Zuehlke and Christie (archive.org browse only); the DTIC report
  ADB006686 "Breaching Walls in Urban Warfare" (1975: found, not opened); the canada.ca copies
  of R165 and Nicholson (canada.ca did not answer from this host; the Wayback copies were used);
  German KTB (only via Nicholson); period town plan and air photographs.

## 13. Ranking, second pass: cheapest to build against most tested (agent B4)

This replaces §7 as the ranking of what to build next; §7 is kept as B3 wrote it. Of B3's six, four
have since been built and run held out (§5 Goose Green, docs/44; §1 Rorke's Drift, docs/45; §2
Agincourt, docs/46; §3 Haukila, docs/48), §6 Long Tan is set aside (docs/27 §7, 22:33), and §4 the
Waal is not built. They are not ranked again; what they found missing is what sheets §19-§23 of
docs/42 and dossiers §8-§12 were chosen to test. Same measure as §7: cost is what must exist before
a first run tests the rules and not a stand-in; test is how many rules built today the encounter
exercises held out, and how good its numbers are. Bands: `docs/panel/claims-next.toml`, all
`role = "held_out"`.

| rank | encounter | pack (base) | bands | builds today with | needs first | record | what it tests that nothing else does |
|---|---|---|---|---|---|---|---|
| 1 | §10 Bénouville canal bridge, 00:16-02:30 | 1944 (itself) | 15 | every 1944 weapon; the senses rules by night (moon 99 %, flares); tanks | gliders as a start state (men landing stunned at a time and place); the PIAT as a sourced weapon row (only in `drafts/`); water with one bridge (or the canal as a no-go strip); a garrison's alert state (docs/42 §3) | **A** for the outline and the clock (2 Ox & Bucks war diary), B (Ellis, *By Air to Battle*); German losses D; the vehicle disputed | surprise and hearing at night with a held-out time to take the bridge (300-900 s); command passing on under fire (all three platoon commanders hit early; I5, docs/42 §21); a launcher against a vehicle at ~30 yd; a small garrison giving itself up (docs/42 §20) |
| 2 | §8 Lechaeum, 390 BC | 390bc (classical) | 12 | hoplite, close order, culmination (N1), protection per body, J1's missiles | a javelin as data (no sourced mass, drag or launch speed reached: D until Bertosa or Pritchett is read); a peltast doctrine (keep-out distance, turn and throw); a sally by part of a body; cavalry and boats arriving at a time; the sea as an edge | **A** for events and the ~250 dead (Xenophon, a contemporary, one source); times and phase losses D (Konecny) | missiles against a body that cannot close; sallies that catch nobody; the break and the flight on held-out losses; the pursuit's share (docs/42 §23); the culmination rules on a body under missiles, not in contact |
| 3 | §11 Beersheba, the 4th Light Horse Brigade | 1917-palestine (1916) | 18 | the SMLE, Gewehr 98, MGs, 18-pdr, trenches; the napoleonic horse records (docs/22) | a sight setting that persists per rifleman (the rule today returns to the battle sight inside 350 m; the record says sights stayed at 800 m); horses jumping trenches; a 3-5 km approach at the trot and gallop; mounted riflemen dismounting; ground rebuilt from SRTM and period maps (the town covers it) | **A** (Grant's two brigade reports and the 12th LHR diary, page images; losses to the man); Ottoman side not reached (strength D) | horses under fire at speed; the defender's range setting against a fast target; nerve against a charge; dusk light (sunset 16:54) |
| 4 | §9 Outpost Snipe, 27 October 1942 | 1942 (1944) | 20 | the 57 mm M1 for the 6-pdr; dug-in guns and their exposure (docs/21); tank gunnery by generation (docs/42 §8) | Pz III/IV and M13/40 of 1942 with sourced plates and guns; desert going; "immobilised, recoverable" as a vehicle state (the bag is in knocked-out and destroyed); burning wrecks as smoke and cover; a day-long run (snipe-day) besides the evening phase | B (Playfair IV, Lucas Phillips, Hastings as snippets; Turner's VC citation A); **the committee's report and all war diaries not reached**; position ±300 m to 1 km | a gun line as the defender all day against tanks and SP guns; ammunition running down with no resupply (~10 rounds a gun before the last attack, ~3 after); guns lost against tanks killed |
| 5 | §12 Ortona, the Corso, 22 December 1943 | 1943-italy (1944) | 16 | the 1944 German weapons, the Sherman, charges and mines | storeys, rooms and party walls as breachable walls; a breaching drill (mouse-holing); a house blown with men inside; cellars; a cleared house re-occupied; withdrawal by order at night; Commonwealth weapons for 1943 | B (CMHQ Report 165 quoting the battalions' accounts; Nicholson's official history); daily losses D; diaries not reached | buildings, openings and rooms: the largest arena the model lacks, and the most code before the first run |
| — | §4 the Waal (B3) | 1944 | 12 | as §7 | water and boats in the map format (docs/42 §14) | B | as §7 |

**Dropped and why.** *Villers-Bocage* (13 June 1944, the first fifteen minutes): the open A/B record
(the 4 CLY diary, Ellis) gives only the day's totals and clocks that disagree; the first-strike
breakdown by vehicle, range and minute is in Taylor (1999) and Forty (2004), not reached; §12.0 keeps
what was found. *An early-firearms action at small scale* and *another opposed crossing*: not
researched this pass (the Waal stays the crossing; a pike-and-shot action with numbers at company
scale is still to be found).

**Recommendation.** Build §10 first: it needs one sourced weapon row (the PIAT) and a start state,
uses the 1944 pack as it stands, and tests at once three of today's rules (senses by night, command
passing on, surrender as a body) and a launcher at close range, on an A-graded clock. §8 next, as
the held-out test of J1's missiles and of the rout and pursuit (docs/42 §23) away from Agincourt
and the classical ridge; the javelin's numbers must come from a source first (they are the one D
that would make it a fit). §11 then tests the cavalry and the range-setting rule and needs a
persisting sight state, which serves every rifle battle. §9 waits for 1942 tanks and a vehicle state
for "recoverable"; §12 waits for buildings with rooms, the largest single piece of work and the one
that opens a whole arena (towns).

## 14. The Merville Battery, 6 June 1944: paths made by hand through the minefield, two Bangalore gaps in the inner wire, and the assault (agent B5)

Written blind to the model (no runs, no panel files, no render output) by research sub-agent "breach" of B5,
2026-12-12. B5 checked the key quotations against the war-diary transcription (all found as quoted). Chosen over
Eben-Emael (hollow charges against concrete: no mechanism, and the 1940 pack has no engineering file), the Amazon
Bridge on the Gari 1944 and Riqueval 1918 (both need water and bridging that the map format still lacks in part),
and the Siegfried Line pillbox teams (MacDonald is B but seldom timed in minutes).

**The weak point first.** The German side rests on British estimates and C/D compilations. The battery commander's
account and the German unit records were **not reached**: Jefferson, *Assault on the Guns of Merville* (1987);
Tootal, *The Manner of Men* (2013); and Barber, *The Day the Devils Dropped In* (2002) are lending-only on
archive.org. The garrison's strength, its losses and the gun calibre are therefore ranges (§14.7). Three other gaps:
- **No time is recorded for the Bangalores themselves.** The battalion's own sheets disagree on when the assault
  began: the war diary has "0415" for "Assault commenced", the CO's report the plan time of 04:30. Both give the
  success signal at 04:45.
- **The sappers never arrived.** The troop of 591 Para Sqn RE and all the engineer stores (detectors, tapes,
  ladders, footbridges, Wade charges) were lost in the drop. Infantry did the engineers' tasks: the recce party,
  the taping party and B Company's breaching parties. This is a held-out test of *the engineer act done by men
  without the engineer kit*, not of trained sappers.
- **Losses among the breaching parties are not broken out.** Only the battalion total is.

What was reached as text:
- the 9th Parachute Bn war diary (TNA WO 171/1242), with Op Order No 1 and its Appx A (the battery) and Appx B
  (the breach drill), the CO's report "Capture of Coastal Bty Position…" and Maj Parry's report of 27 June 1944 (A);
- the 3rd Parachute Brigade war diary's intelligence on the battery (A);
- Ellis, *Victory in the West* I, pp. 154-155 (B);
- *By Air to Battle* (HMSO 1945), pp. 83-85, which quotes the CO's report (B);
- the Pegasus Archive's compiled narrative (C), and its reproduction of Maj Smith's account (D) with his MC
  citation (A as reproduced).

### 14.1 Why this encounter, and the slice

It has an A-grade unit record of a breach at company scale:
- the obstacle dimensions from air photographs (belt depths, mine rows and spacings, wire thickness);
- the stores that actually arrived (20 Bangalore lengths, no detectors, no tape, no sappers);
- the parties' sizes (recce 3, taping party about 4-5, two breaching parties of 15);
- two gaps blown;
- a success signal timed to the minute;
- the battalion's losses.

It uses what the 1944 pack already models (double-apron and Dannert wire, AP mines, Bangalores, probing, the
engineer role, docs/20) and adds what it lacks: paths felt by hand and marked with heel marks, and trip wires.

**What it tests**, from rules built elsewhere:
- the engineer act of docs/20 §4 done with no detector: crawling and feeling at night, trip wires found by hand;
- the believed-lane rule (docs/20 §1) when the lane is not taped;
- Bangalores under fire (place, fuse, misfire);
- an assault through a minefield in nautical twilight;
- surrender (docs/42 §20);
- suppression of flank MGs by one Vickers and a 7-man party (docs/42 §19).

**Slice in space.** About 900 m E-W × 800 m N-S, centred near 49.2675 N, 0.1955 W, from the casemates (NW) to the
firm base and the edge of "Wood Two" (SE).

**Slice in time** (local clock BDST = UTC+2).
- **Sub-slice A, the paths:** about 01:00-04:00. Three men of the recce party, joined later by about half of the
  9-man taping party, cut the outer cattle fence, cross about 100-200 yd of minefield by hand and lie up at the
  inner wire.
- **Sub-slice B, the breach and assault:** 04:00 (the CO's O group at the lay-up) to 05:00. Two breaching parties
  of 15 place Bangalores in the inner wire. Four assault parties of about 12 go through two gaps; the diversion
  forces the main gate; the success signal goes up at 04:45. B is the main slice; A is a drill-sized slice with
  its own bands.

### 14.2 Sources and grades

| Key | Source | Reached? | Grade |
|---|---|---|---|
| [WD] | War diary 9th Bn The Parachute Regiment, June 1944, TNA WO 171/1242, transcription https://pegasusarchive.org/normandy/war_9thBatt.htm (6 June entries) | text | A |
| [OO] | 9 Para Bn Op Order No 1, 30 May 44, with Appx A "Details of Bty 155776" and Appx B "Drill for attack on Bty 155776", same page | text | A (plan and air-photo intelligence of the time) |
| [CO] | Appendix "A" to [WD]: "Capture of Coastal Bty Position at 155775 by 9 Para Bn 6 Jun 44" (the CO's report; *By Air to Battle* p. 83 calls it Otway's "staccato official report"), same page | text | A |
| [PAR] | Appendix "B" to [WD]: Maj A.J.M. Parry, "Report on Assault on 'Salemmelles Bty'", "Field 27.6.44", same page | text | A (participant, three weeks after) |
| [OPS] | Appendix "C" to [WD]: "Report on Operations of 9 Para Bn 6-12 June 1944", same page | text | A |
| [BDE] | War diary 3rd Parachute Bde, intelligence appreciation (battery at 155776), https://pegasusarchive.org/normandy/war_3rdBde.htm | text | A (estimate of the time) |
| [ELL] | L.F. Ellis, *Victory in the West* I, HMSO 1962, pp. 154-155, https://archive.org/download/victory-west-vol-1/VictoryWestVol1_djvu.txt | text | B |
| [BATB] | *By Air to Battle*, HMSO 1945, pp. 83-85, https://archive.org/download/byairtobattle/%20ByAirToBattle_djvu.txt (the file name begins with a space) | text | B |
| [PA] | Pegasus Archive, "The Merville Battery" (compiled), https://pegasusarchive.org/normandy/depth_merville.htm | text | C |
| [SMI] | Maj G. Smith's account and MC citation, as reproduced from Barber 2002 at https://pegasusarchive.org/normandy/george_smith.htm | text | D (memory; date of writing not given); citation A as reproduced |
| [RYM] | C. Rymen, "The Merville Gun Battery and its Role After 9th Parachute Battalion's Attack", https://pegasusarchive.org/normandy/repMervilleBattery.htm (quotes Jefferson, Tootal and Steiner's 1997 letter) | text | C (Steiner D as cited, not verified) |
| [OSM] | OpenStreetMap, Overpass and Nominatim 2026-12-12, ids in §14.3 | data | (positions) |
| [JEF], [TOO], [BAR], [SHI] | Jefferson 1987; Tootal 2013; Barber 2002; Shilleto 1999 | **not reached** (lending-only) | B/C |
| [6AD] | 6th Airborne Div report on operations | **not reached** | — |
| [591] | 591 Para Sqn RE war diary | **not reached** (no Pegasus Archive page found: 404) | — |
| — | German records of 1./AR 1716 and 716 ID | **not reached** | — |

### 14.3 The ground

**Points.**

| Point | WGS84 | How fixed |
|---|---|---|
| Casemate (E) | 49.26981 N, 0.19681 W | OSM way 188104765 (bunker, casemate) |
| Casemate | 49.26968 N, 0.19768 W | OSM way 262987421 |
| Casemate | 49.26962 N, 0.19835 W | OSM way 262987438 |
| Casemate (W) | 49.26920 N, 0.19865 W | OSM way 262987442 |
| Battery (relation centre) | 49.26949 N, 0.19704 W | OSM relation 5206803 "Batterie d'artillerie de Merville" |
| Museum | 49.26981 N, 0.19680 W | OSM node 1236676693 |
| Firm base, road junctions 158773-159774 | about 49.2669 N, 0.1937 W, ±150 m | derived: grid offset +300 m E, −300 m N from 155776, taking 155776 as the casemate centroid (49.2696, −0.1979); not checked on a 1944 sheet |
| Bn RV, wood 169757 | about 49.2525 N, 0.1785 W, ±200 m | derived the same way |

- The numbering of the casemates 1-4 is not fixed by OSM; [OO] says Nos 1 and 2 were earthed. They lie in an arc
  about 150 m long facing NW (E to W: 134 m E-W, 68 m N-S).
- Firm base to the inner wire on the south-east: about 300 yd planned ([CO]: "A 'Firm base' to be established about
  300 yds outside the Perimeter"). RV to the battery: "2400 yds approx" by the marching route ([OO] para 15).

**Obstacle belts** ([OO] Appx A from air photographs, A as intelligence; [CO]; [SMI]).

| Belt | Kind and size | Source |
|---|---|---|
| Outer fence | "probably no more than a cattle fence", enclosing "725 yds x 515 yds" | [OO] Appx A |
| Minefield between the fences | the "lane between the two belts of wire varies from 90 yds on the EAST side to approx 170 yds on the NORTH and SOUTH"; [CO]: "a minefield of an approximate average depth of 100 yds" | [OO]; [CO] |
| Mine pattern, seen NE | "a belt of seven rows 180 ft long, total width 55 ft, average distance between mines approx 6 ft" | [OO] Appx A |
| Mine pattern, set off by bombs in a field to the E | "four rows, 13 ft between each row and 11 ft between mines" | [OO] bomb-damage report 19-20 May |
| Inner wire | "a Dannart wire fence 15 ft thick and 5 ft high. In places this inner fence was doubled" ([CO]); [OO]: "approx 10 ft wide"; [ELL] p. 154: "fifteen feet thick and five feet high" | A/B |
| Inner wire at the assault point | Smith: "This was the only place where there was one" belt; bombs had broken it and "the Germans had joined the wire together around the inner sides of these craters" | [SMI] D |
| Anti-tank ditch | "15 ft wide and 10 ft deep" on one side ([CO]); not on the south-east approach used ([SMI]) | A/D |
| Booby traps | trip wires on the approach: "Several trip wires were encountered and neutralised as they felt their way forward with their hands" | [CO] A |
| Craters | "approx 400 bomb craters, the largest being approx 60 ft in diameter" (raid of 19-20 May); the D-Day raid "had missed the Bty completely"; Parry: "Progress was slow on account of the cratered condition of the ground" | [OO]; [CO]; [PAR] A |

**Planned gaps.** Smith chose three: one on the track, one "about seventy yards to the right by a telegraph pole",
and one "about seventy yards to the right again" ([SMI], D). Two were used.

**Light** (computed by the sub-agent with a low-precision solar and lunar series, about 1°, for 49.2695 N,
0.1975 W; D until checked against an almanac):

| Local time | Sun altitude | Moon altitude, azimuth |
|---|---|---|
| 04:00 | −13.2° | 14° at 219° |
| 04:15 | −12.0° | 13° at 223° |
| 04:30 | −10.7° | 11° at 226° |
| 04:45 | −9.2° | 9° at 229° |
| 05:00 | −7.6° | 8° at 232° |

The moon was about 99 % lit (as at Bénouville, §10.3); the assault falls in nautical twilight. Cloud heavy: a glider
pilot flew "beneath cloud which was 10/10ths at 1,000 feet" ([BATB] p. 84). Wind "at least twenty-five miles an hour
gusting to thirty" at take-off ([SMI]).

### 14.4 Forces by sub-unit

**British: 9 Para Bn group at 02:50, "approximately 150 all ranks"** ([WD]; [CO]). The CO's list of what had
arrived: "Each Coy was about 30 strong. Enough signals to carry on - no 3" Mortars - One MG - one half of one Sniping
party - No 6-pr guns - No Jeeps or trailers, or any glider stores - No sappers - No Fd Amb, but 6 unit medical
orderlies. No mine detectors - One Coy Comd missing."

| Party | Men | Kit | Source |
|---|---|---|---|
| Recce (Troubridge) party | 3 (Maj Smith, CSMIs Miller and Harold) | wire cutters; no detector ("decided was too burdensome") | [OO] para 17; [SMI] |
| Taping party | planned "1 Off and 8 ORs" with "Polish mine detectors"; "Half the Taping party got away fairly easily, but without tape" (about 4-5) | no tape, no detector | [CO] |
| Breaching (B Coy) | 2 × 15 | 20 lengths of Bangalore ("10 lengths" by 02:35 plus "an additional 10" by 02:50) | [CO] |
| Assault (A + C Coys amalgamated) | 4 parties of "about twelve men" (about 48) | Sten, rifles, Bren, grenades, Gammon bombs | [PAR] |
| Diversion | "now only 1 Sgt and 6 men" | | [CO] |
| Vickers | one MMG | | [CO] |
| Sniping | half of one party | | [CO] |
| Firm base | "a mere handful of men" and the MO | | [SMI] |

- **Gliders.** Of three Horsas one tow parted over England; one landed about half a mile away ([BATB]) or "4 and 5
  miles away" ([CO]); Kerr's came down outside the battery ("fifty yards from the perimeter", [BATB] p. 85; "in an
  orchard behind the bn", [CO]; "about two hundred yards away", [ELL]) and its men fought a German platoon outside
  the slice. None landed inside.
- **Planned stores, all lost** ([CO]): "24 lengths of scaling ladder", "60 lengths of lightweight Bangalore
  Torpedo", "12 specially constructed duralumin foot bridges"; "A further 120 lengths of Bangalore Torpedo, and 48
  lengths of scaling ladder to drop with parachutists".
- **The Bangalore**: "5-foot lengths of 2-inch pipe … When exploded it blows a gap about 12 feet wide" ([ELL] p. 155
  fn). The British lightweight pattern's mass was not found.

**German: 1st Bty, Artillery Regiment 1716 (716 ID)** ([RYM], C).

| Item | Value | Source |
|---|---|---|
| Strength | "Approx 120 - 160. Large proportion low category consisting of elderly German or foreign conscripts" | [BDE] (A, estimate) |
| | "not above 160 all ranks of which approx 100 - 120 would be manning the guns, defs and comns at action stas" | [OO] Appx A |
| | "180 to 200 all ranks" | [CO] |
| | "approximately numbered one hundred and thirty" | [PA] (C) |
| Weapons | "6 enemy MGs from positions outside the wire, 3 on each flank, and … 4 MGs from positions inside the wire" | [CO] |
| | a 20 mm flak gun inside, "Not more than thirty yards" from Smith at the wire | [SMI] |
| | four guns in casemates: "75 mm only" ([CO], [ELL], [BATB]); "obsolete 100mm" ([PA]); LFH 14/19(t) ([RYM] quoting [TOO]) | |
| State | alert after a glider overflew: "a frightful hullabaloo in the Battery" | [SMI] D |
| | supporting fire: "shelled by enemy" during the approach; after capture "the Germans began to shell the position accurately and fast from FRANCEVILLE PLAGE" | [CO] |

### 14.5 The sequence with times (local, UTC+2)

| Time | Event | Source |
|---|---|---|
| 00:20 | Recce party drops "accurately" | [WD] |
| 00:30 | "OBOE of 100 Lancasters bombed DZ area"; the bombs miss the battery and nearly hit the recce party | [WD]; [CO] |
| 00:50 | Main body drops "over a wide area"; taping party in a marsh, tape lost | [WD]; [CO] |
| about 01:00-03:30 | Recce party walks about 2,400 yd, cuts the cattle fence and crosses the minefield on hands and knees, feeling for wires (not timed); "waited for half an hour observing" at the inner wire ([CO]); Smith crawls half-way into the wire and takes "a good five minutes" to get clear ([SMI]); the taping party joins and marks the routes "by digging their heels in the dust" ([CO]); [PA] (C): "four paths" | [CO]; [SMI]; [PA] |
| 02:35 | 110 at the RV, 10 Bangalore lengths | [WD]; [CO] |
| 02:50 | 150 strong, 20 lengths; the battalion moves off ([ELL]: "At five minutes to three") | [WD]; [ELL] |
| about 03:00-04:00 | Approach march under shelling; a German patrol of 20 avoided | [CO] |
| 04:00 | "C.O. summoned 'O' Group and issued orders for the assault"; two gaps, 15 men each | [WD]; [CO] |
| about 04:00-04:30 | Six MGs fire from the flanks; the Vickers silences the left, the diversion party deals with the right; two gliders circle, none lands in the battery | [CO]; [BATB] |
| 04:15 (WD) / about 04:30 (plan, [PA]) | Bangalores blown: "As soon as the gaps were blown the Assault Party went in for the guns"; the diversion forces the main gate "at the same time"; mines inside: "two men were I believed killed"; Parry wounded "Approximately 50 yds inside the wire" | [WD]; [CO]; [PAR] |
| after the guns are reached | "some thirty to forty Bosches came out of the casemates and surrendered" | [PAR] |
| 04:45 | Success signal | [CO]; [ELL] "at quarter to five" |
| about 05:00 | "by 05:00 it was all over" | [PA] (C) |
| 06:00 | Battalion reorganised, "Strength now approximately 80 all ranks" | [WD] |

### 14.6 The quantities

| Quantity | Value (range) | Source | Quotation | Grade |
|---|---|---|---|---|
| Men making the paths | 3 recce + about 4-5 taping | [OO]; [CO] | "Half the Taping party got away fairly easily, but without tape" | A |
| Their losses | 0 | [CO]; [BATB] p. 84 | "It is an amazing fact that these two parties accomplished what they did without mine detectors, and without a single casualty." | A |
| Paths through the minefield | 2 used; 3 planned; 4 made ([PA]) | [CO]; [SMI]; [PA] | "As a result of OC Recce Party's report the CO decided to make two gaps only, detailing 15 men to each gap from the Breaching Coy." | A/C |
| Minefield depth crossed | 90-170 yd (about 100 average) | [OO]; [CO] | "minefield of an approximate average depth of 100 yds" | A |
| Path-making time | at most about 3 h (00:30-03:45), not timed | [WD]; [CO] | (inferred from the drop and march times) | C |
| Breaching parties | 2 × 15 | [CO] | as above | A |
| Bangalore lengths available | 20 | [CO]; [ELL] p. 155 | "By 0250 hrs the Bn had grown to 150 strong with an additional 10 lengths of Bangalore Torpedo"; "twenty Bangalore torpedoes" | A/B |
| Lengths needed a gap | at least 3 (15 ft of wire, 5-ft lengths); at most 10 | [CO]; [ELL] fn | "15 ft thick"; "5-foot lengths" | A/B (derived) |
| Gaps blown | 2 of 2 | [CO]; [BATB] p. 85 | "Two gaps were blown by the Bangalore torpedoes in the wire" | A/B |
| Gap width | about 12 ft | [ELL] p. 155 fn | "blows a gap about 12 feet wide" | B |
| Gaps blown to success signal | 15-30 min | [WD]; [CO] | "0415 - Assault commenced"; "The success signal was fired at 0445 hrs" | A |
| British losses, 02:50-06:00 | 5 officers + 65 OR (70 of 150) | [CO]; [ELL] p. 155 | "Casualties - 1 Officer killed and 4 wounded, 65 ORs killed, wounded and missing." | A |
| Strength at the finish | 80 | [CO]; [WD] | "The bn strength at the finish was 80" | A |
| Killed by mines inside the wire | about 2 (plus strays) | [PAR]; [PA] | "Minefields were crossed during the passage of which two men were I believed killed" | A/C |
| Prisoners | 22 ([OPS], [BATB]); 30-40 surrendered ([PAR]) | [OPS]; [BATB] p. 85; [PAR] | "The CO further had 22 prisoners on his hands, and his wounded personnel to consider."; "such as were left alive, twenty-two in number, surrendered" | A/B |
| German unhurt | "only six were unscathed" of about 130 | [PA] | as quoted | C |
| German MGs engaging | 6 outside + 4 inside | [CO] | "fire was opened by 6 enemy MGs from positions outside the wire" | A |

### 14.7 What is disputed

1. **Assault time:** 04:15 ([WD]) against 04:30 ([PA], following the plan's glider time). Gap to success is 15-30 min.
2. **The gliders:** Kerr's at 50 yd ([BATB]), 200 yd ([ELL]), an orchard behind the battalion ([CO]) or 750 yd ([PA]).
   All agree none landed inside.
3. **Paths:** 2 used ([CO]), 4 made ([PA]). How many were cleared of mines, as distinct from walked and marked, is
   unknown: the record says trip wires were felt and neutralised, not whether pressure mines were found or lifted.
4. **German strength** 120-200 by estimate, 130 by [PA]. Losses: 22 prisoners, or 30-40 surrendering, or "six …
   unscathed".
5. **The guns:** 75 mm, 100 mm or 150 mm, and whether they were disabled (Steiner says three worked: [RYM], D as
   cited). Outside the bands, which judge the breach and the assault, not the guns' later firing.
6. **British losses:** the 70 cover the approach (shelling), the assault and the firm base; those in the minefield
   and the gaps are not separated.

### 14.8 What this encounter tests and what it needs that the model lacks

**Tests:** a path through mines by hand with no detector at night (docs/20 §4 `Probe`, rate and find chance, grade D;
docs/42 §26 for the rates); a lane known only to those shown it; Bangalores placed under MG fire, with misfire; men
keeping to an untaped path in twilight and strays onto mines; flank MGs suppressed by one MMG and a small party
(docs/42 §19); the garrison's surrender in the casemates (docs/42 §20); the assault's loss share.

**Needs (one line each):**
- A British 1944 side (organisation, Sten, Bren, No. 36, Gammon No. 82, Vickers, the British lightweight Bangalore
  in 5-ft lengths); the pack's sides are `us`/`german` only. Shared with Bénouville (§10).
- Trip-wire (pull-fuzed) mines, and a hand search that finds and neutralises the wires.
- A lane marked by heel marks: a lane mark seen only within a few metres, not tape.
- A fence material (the cattle fence; docs/11 §6 lists fences as missing).
- Crater fields as ground (about 400 craters, up to 60 ft): cover and slow going.
- Casemates as buildings with steel doors.
- The guns as objects to disable (no act exists).
- Defender flares, and German shelling on fixed lines (scripted fire exists).
- Bugle signals as codes.
- A glider overflight as a stimulus that alerts the garrison (no aircraft).
- A start state with the recce and taping men at the wire (sub-slice B).

### 14.9 Proposed bands (pack "1944", scenarios `merville-paths` (sub-slice A) and `merville-battery-breach` (sub-slice B))

| # | Metric | Label | lo | hi | Grade | Source |
|---|---|---|---|---|---|---|
| 1 | event_time | merville-paths: seconds for the parties to make a path from the cattle fence to the inner wire (90-170 yd) | 1800 | 10800 | C | [CO], [WD] |
| 2 | side_count | merville-paths: recce + taping men hit while making the paths | 0 | 1 | A | [CO] |
| 3 | event_count | merville-paths: paths made to the inner wire | 2 | 4 | A/C | [CO], [SMI], [PA] |
| 4 | attacker_wins | battery overrun by 05:00 | 0.6 | 1.0 | A | [CO], [ELL] |
| 5 | event_time | seconds from the O group (04:00) to both gaps blown | 600 | 2400 | A | [WD], [CO] |
| 6 | event_count | gaps opened in the inner wire, mean per run | 1.5 | 2.0 | A | [CO], [BATB] |
| 7 | charges_per_breach (new) | Bangalore sections fired a gap | 3 | 10 | A/B | [CO], [ELL] |
| 8 | event_time | seconds from the first gap blown to the garrison overcome (success) | 600 | 2400 | A | [WD], [CO] |
| 9 | side_count | British killed+wounded+missing, 04:00-05:00, of about 150 | 30 | 75 | A | [CO], [ELL] |
| 10 | side_count | the same as a share of the about 150 | 0.2 | 0.5 | A | [CO] |
| 11 | event_count | British hit by mines, 04:00-05:00 | 1 | 10 | C | [PAR], [PA] |
| 12 | prisoners_taken (new) | Germans surrendering in the slice | 15 | 45 | A/B | [OPS], [BATB], [PAR] |
| 13 | side_count | German incapacitated or captured, share of the garrison inside the wire | 0.5 | 1.0 | D | [PA] |
| 14 | event_count | flank MGs (of 6 outside the wire) silenced or quiet before the gaps are blown | 3 | 6 | A | [CO], [BATB] |

Note on #9: the 70 casualties include the approach (02:50-04:00) and the firm base, so the slice band is 30-75 (the
lower bound allows up to about half to have fallen before 04:00).

**What a builder may read before building:**
- §14.3: the ground, the belts and their dimensions, the mine patterns as air-photographed, and the light;
- §14.4: forces as they arrived, with stores (20 Bangalore lengths, no detector, no tape);
- [OO] Appx B, the drill (the plan as briefed);
- the CO's decisions at 04:00 (two gaps, 15 men each, four assault parties, diversion at the gate);
- the German weapons and positions as reported (6 MGs on the flanks, 4 inside, the 20 mm flak);
- shelling on the approach as scripted fire.

**Held out (the builder must not tune):** the time to make the paths and their zero losses; the time to blow the gaps
and the sections used; the time from the gaps to success; the British losses and the mine casualties; the prisoners;
whether the flank MGs are silenced. The German losses (#13) are D: recorded so that a model which annihilates the
garrison, or leaves it intact, is seen, not to be fitted.

## 15. Ostend, 7 January 1602: the storm of Sand-hill and the old-town curtain (the west side of the general assault) (agent B5)

Written blind to the model (no runs, no panel files, no render output) by research sub-agent "pikeshot" of B5,
2026-12-12. B5 re-found the main Hexham quotations in the archive.org text of Vere's *Commentaries* (long s and OCR
errors normalised, as below); the Grimeston quotations are the sub-agent's normalised readings of a poor OCR and were
only partly re-found (the "repulsed three times" passage is there); the Dutch pamphlet was read by the sub-agent from
page images and **was not re-checked by B5**.

**Why Ostend.** It has a participant account with numbers (Hexham, Vere's page; Ogle for the garrison's strength), a
town-side pamphlet printed within weeks with its own loss figures (from a deserter and an enemy drummer), a daily
journal of the time, and a besieger-side historian with a much lower loss figure: the record and its dispute are both
visible. Weighed and not chosen (from the brief and memory, not read in this pass): Nieuwpoort 1600 (a field battle,
hard to bound), Cerignola 1503 and Bicocca 1522 (chroniclers whose numbers vary widely, no count at the ditch), Lathom
House 1644 (an excellent journal, but many small sallies), Bristol and Basing 1645 (Sprigge, A: good second choices),
the Irish ambushes (thin numbers on the Irish side).

**The weak point first.**
- Hexham's order of battle, loss figures and list of the named dead follow, almost word for word, the anonymous
  French daily journal of the siege (read in Grimeston's translation, 1604); Dillingham himself cites "the French
  diary" (p. 175). **For numbers Hexham and Grimeston are one witness.** Hexham's eyewitness details stand alone: the
  sentinel, the men falling flat, the order to open the sluice.
- The two accounts independent of that witness are the Middelburg pamphlet *Cort verhael* (1602; its blackletter OCR
  is unusable: transcribed from the page images by the sub-agent) and Bentivoglio, *Della guerra di Fiandra*
  (1630s; his brother was in the assault). **They disagree on the besiegers' losses by a factor of about 3**; the
  bands are wide to cover it.
- **Not reached:** Philips Fleming's diary (Leiden 1621; the garrison's auditor, a participant); van Haestens (1613;
  OCR garbled, the 7 January entry not found); Vere's letters to Cecil (SP 84, only as cited by Markham); the French
  original of 1604; any Spanish relation (Carnero 1625, CODOIN); Simoni, *The Ostend Story* (2003).
- **The works of 1602 are not georeferenced** (§15.3).

### 15.1 Why this encounter, and the slice

**What is new to the simulator:** matchlock muskets in close defence of a rampart; "double arms" (one man given a
pike and a musket); pike, sword and clubbed musket at the crest of a breach; hand grenades and thrown obstacles
(ashes, caltrops, stones, fire-hoops); case and chain shot from flanking bastions; an assault timed by the tide,
wading a channel at low water; a sluice released into the retreat; dusk under a full moon with fires lit on the
walls; a deliberate "fall flat" order against the attackers' volley. The numbers for the weapons are docs/42 §27.

**Slice in space.** The west front of the old town: Sand-hill bulwark and the breach under it, with the abandoned
false-bray at its foot; the old-town curtain from Sand-hill to the Schottenburch redoubt; the flanking works
(Helmont, the Porc-espic, the West bulwark and the West ravelin); the old (West) haven, which the attackers waded.
The east side (Bucquoy's force, the Spanish half-moon) is context only; its losses are subtracted where the sources
allow.

**Slice in time.** From Farnese's troops wading the old haven at dusk (about 17:00-18:00 local) to the west-side
retreat and the opening of the West sluice: about 1 to 2 hours.

**Forces.** Attackers about 6,000 on the west (Grimeston and *Cort verhael* list 2,000 + 2,000 + 500 + 500 + 1,000),
the core Farnese's 2,000 Italians and Spaniards against Sand-hill and the curtain. Defenders about 1,200 able men in
the whole town (Hexham): about 20 "weak" companies plus 300 Zeelanders on the breach sector, 10 weak companies on
Helmont as the reserve.

### 15.2 Sources and grades

| Key | What | How read | Grade |
|---|---|---|---|
| [HEX] | Henry Hexham, account of the assault, in *The Commentaries of Sr. Francis Vere*, ed. W. Dillingham, Cambridge 1657, "A Continuation of the siege of Ostend", pp. 165-177, https://archive.org/details/commentariesofsr00vere (text: .../commentariesofsr00vere_djvu.txt) | djvu text; long s and OCR errors normalised in the quotations | A for what he saw (participant, page to Vere); B for numbers, which follow [GRIM] |
| [OGLE] | Sir John Ogle, "Sir Francis Vere his parlie at Ostend", same volume pp. 143-160 | djvu text | A (participant) |
| [DIL] | Dillingham's editorial links, same volume pp. 164-165, 175 | djvu text | B |
| [GRIM] | *A True Historie of the Memorable Siege of Ostend*, tr. out of French by Edward Grimeston, London 1604, pp. 99-110, https://archive.org/details/bim_early-english-books-1475-1640_a-true-historie-of-the-m_ostend_1604 | djvu text (poor OCR) | B (a day-by-day journal of the time; anonymous; translated) |
| [CORT] | *Cort verhael van sulcx alsser ghepasseert is so binnen als buyten Oostende, sedert den vij. Januarij 1602*, Middelburg (Symon Moulert) 1602, https://archive.org/details/ned-kbn-all-00014696-001 | page images, PDF pp. 7-13, transcribed by the sub-agent; not re-checked by B5 | A (town-side report of the time; anonymous; figures partly "men acht" (it is reckoned), partly from a deserter and a drummer) |
| [BEN] | G. Bentivoglio, *Della guerra di Fiandra*, parte III libro VI, Milan 1831, pp. 1441-1444, https://archive.org/details/bub_gb_9vjs8x39MoEC | djvu text | B (besieger-side historian of the 1630s; his brother present) |
| [MAR] | C. R. Markham, *"The Fighting Veres"*, Boston 1888, pp. 309-329, https://archive.org/details/thefightingveres00markiala | djvu text | C (synthesis; layout only) |
| [FLEM], [HAE], [SP], [ESP] | Fleming 1621; van Haestens 1613; Vere to Cecil; Spanish relations | **not reached** | — |

### 15.3 The ground

Ostend of 1602 lay under the centre of today's town, west of the present harbour channel; the "Geule", the new gullet
on the east, became the present harbour ([MAR] p. 310, C). The coastline and every work of 1602 are gone.

**Modern anchors** (Nominatim on OpenStreetMap, 2026-12-12):

| Anchor | OSM id | Position |
|---|---|---|
| Wapenplein | way 34345271 | 51.23208 N, 2.91768 E |
| Kursaal | node 1597357628 | 51.23177 N, 2.91206 E |
| Sint-Pieterstoren (Peperbus) | way 111499152 | 51.22967 N, 2.92036 E |
| Vuurtorendok, east of the harbour channel | way 725097883 | 51.23605 N, 2.93112 E |

**The siege works are not fixed.** A builder must georeference a contemporary plan: [GRIM] has "the portrait of the
Towne" with a legend of 49 works (1 Sand-hill, 2 False-bray, 3 Schottenbruch, 4 the old-town church site, 39 West
bulwark, 40 West ravelin, 41 Porke-espike, 42 Helmont, 43 the West haven with the trenches, 45 the old sluice); the
engraved siege plans also exist. Every distance below is from the texts or is marked D.

- **The old (West) haven**: a tidal channel waded at low water: Farnese crossed "wading and putting over the old-haven
  above their pile-battery" ([HEX] p. 171). Width at low water not reached; the sluice release later carried men
  "into the sea" ([HEX] p. 174).
- **The strand**: "the bare strand", where the attackers formed in "battalions and divisions" ([HEX] pp. 171-172):
  open sand under the flanking guns.
- **Sand-hill and its breach**: battered all day, "above two and twenty hundred Cannon-shot" on Sand-hill and the
  curtain ([HEX] p. 166; [CORT] "meer als derthien hondert schoten" from early morning to midday); "very mountable"
  ([HEX] p. 170); "all the breast-work and parapet was beaten down flat to the rampier that day" ([HEX] p. 172). At
  dusk "some fiftie stout workmen, who had a rose-noble apiece for a quarter of an houres work" threw up a small
  breastwork and palisades on it ([HEX] p. 170). The attackers carried scaling ladders and "light Bridges for an
  assault" ([GRIM] p. 106).
- **The false-bray** at the foot of Sand-hill: abandoned by order, its guns dismounted ([OGLE] p. 152).
- **Piles** "strook under the wall" at the foot of the curtain ([HEX] p. 172).
- **Flanking works**: Helmont "flanked directly the breach and Sand-hil" ([HEX] p. 168); the West bulwark's casemate
  guns swept the old haven ([HEX] p. 169).
- **Light** (the sub-agent's low-precision computation, about 1°, D until checked; 51.232 N, 2.915 E, 7 January 1602
  Gregorian): sunset about 16:08 local mean time; sun at −6° about 16:40, −12° about 17:30; **full moon** rising at
  sunset, about 21° up by 18:10. The defenders lit "molti lumi da varie parti" ([BEN] p. 1443); "Now were the walls
  of Ostend all on a light fire" ([HEX] p. 174); wind south that night ([HEX] p. 173). [CORT] (Zeeland, Gregorian)
  gives the same 7 January, so New Style is assumed.

### 15.4 Forces by sub-unit

| Side | Sub-unit | Men | Weapons and armour | State | Source |
|---|---|---|---|---|---|
| Besieger | Count Farnese ([CORT]: "Graue van Trustie", perhaps Trivulzio), Italians and Spaniards, against Sand-hill, the breach and the curtain | 2,000 | ladders, light bridges, hand grenades, spades; muskets (they volleyed); "buff-jerkins", "targets", "Spanish pistols", "blades" taken as spoil ([HEX] p. 174); armour of the pikes not stated | waded the haven at low water at dusk; "two or three dayes victuals" in sacks to entrench ([DIL] p. 175; [CORT] p. 13) | [HEX] p. 166; [GRIM] p. 110; [CORT] p. 8 |
| Besieger | Governor of Dixmude, against the Porc-espic and Helmont | 2,000 | as above | — | same |
| Besieger | a captain, against the West ravelin | 500 | — | — | same |
| Besieger | a captain, against the South quarters | 500 | — | — | same |
| Besieger | the sergeant-major (the late hostage), against the West quarter | 1,000 ([GRIM], [CORT]); no number in [HEX] | — | — | [GRIM] p. 110; [CORT] p. 9 |
| Besieger | Count Bucquoy, east side (outside the slice) | 2,000 | — | about two hours late because of the tide | [GRIM] pp. 106, 110 |
| Garrison | Sir Horace Vere and Sir Charles Fairfax on Sand-hill and the breach | 12 weak companies, "whereof some were not above ten or twelve men strong" (D: about 120-250) | "double arms, a pike and a musket, and good store of ammunition" | — | [HEX] p. 167 |
| Garrison | Sir Francis Vere and Capt. Zeglin, curtain from Sand-hill to Schottenburch | 6 weak companies | — | — | [HEX] p. 167 |
| Garrison | Utenhoven and Haughton, Schottenburch redoubt | 2 companies | — | — | [HEX] p. 167 |
| Garrison | Col. Loon, curtain from Schottenburch to the old church | 300 Zeelanders | — | arrived 25 Dec ([GRIM] p. 99) | [HEX] p. 167 |
| Garrison | Zithan, from the old church north | 6 weak companies | — | — | [HEX] p. 168 |
| Garrison | Porc-espic | "four of the strongest companies that could be found in the town" | — | — | [HEX] p. 168 |
| Garrison | Helmont, the reserve (Meetkerk, Sgt-maj. Carpenter) | 10 weak companies | "nine brass and yron pieces, laden with chained-bullets, boxes with musket-bullets, and cartridge-shot" | — | [HEX] pp. 168-169 |
| Garrison | West bulwark casemate | gunners | "two whole and two half Cannons … charged with musket-bullets, chained-bullets, and yron-bullets" | sweeping the old haven | [HEX] p. 169 |
| Garrison | West ravelin | 2 companies | 1 whole and 2 half cannon | — | [HEX] p. 168 |
| Garrison | stores on the breach | — | firkins of ashes, barrels of caltrops, stones and brick-bats, pitch ropes, fire-hoops, hand grenades, "Hercules-clubs" | women brought powder "with their laps full" | [HEX] pp. 170, 173 |
| Garrison | whole town | "could not make above twelve hundred able fighting-men" ([HEX] p. 169); "Two thousand and an hundred men was our strength" before Christmas, unfit included ([OGLE] p. 148) | — | tired, ill ("poor snakes and sick souldiers", [HEX] p. 173) | as cited |

### 15.5 The sequence with times (clocks of 1602: local, about UTC+0:11)

| Time | Event | Source |
|---|---|---|
| 7 Jan, morning to evening | 18 cannon and half-cannon batter Sand-hill, the Porc-espic and Helmont | [HEX] pp. 165-166; [GRIM] p. 105; [CORT] p. 7 |
| day | Vere has houses pulled down for palisades and shuts the West sluice at high water to hold the water | [HEX] p. 167 |
| dusk, "a little before low-water" | the besiegers' guns pause; 50 workmen build a breastwork on the breach in about 15 min | [HEX] p. 170 |
| twilight | a sentinel perdu sees Farnese wading the old haven and forming up | [HEX] p. 171 |
| about 18:00 ("about sixe of the clocke at night the tide being spent", [GRIM] as read by the sub-agent) | general assault on the west; [BEN]: "all'imbrunir della notte nell'ore della bassa marea"; a signal gun to Bucquoy | [GRIM] p. 105; [BEN] p. 1442; [HEX] p. 172 |
| +0 | Vere's held fire opens, "raking through their battalions, and making lanes amongst them upon the bare strand"; the attackers waver, then rally "tumbling over their dead bodies" to the foot of the wall | [HEX] p. 172 |
| +minutes | at the piles they "make ready to send us a volley"; Vere "commanded all the souldiers to fall flat down upon the ground, while the enemies shot flew like a shower of hail over their heads" | [HEX] p. 172 |
| +minutes to 1 h | climbing the breach and the curtain; ashes, caltrops and stones thrown down; at the crest "knocked on the head with the stocks of our muskets, our Hercules-clubs, or run through with our pikes and swords. Twice or thrice when they strived to enter, they were beaten off" | [HEX] p. 173; [GRIM] p. 106 ("repulsed three times") |
| to about +1 h | "The fight upon the breach and the old town continued hotter and hotter for the space of above an houre" | [HEX] p. 173 |
| about +2 h (east) | Bucquoy attacks "about two houres too late", takes the half-moon, is driven out; 300 dead there | [GRIM] pp. 106, 109; [HEX] pp. 175-176 |
| end | the west retreats; the West sluice is opened into the haven; the defenders follow down the walls, kill, plunder and take prisoners | [HEX] p. 174; [BEN] p. 1444 |
| whole assault | "continued above two houres" | [HEX] p. 176; [GRIM] p. 109 |
| 8 Jan | a trumpet asks leave to collect the dead; four hours granted | [GRIM] p. 110 |

### 15.6 The quantities

| Quantity | Value (range) | Source | Quotation | Grade |
|---|---|---|---|---|
| Garrison able men, whole town | about 1,200 (2,100 on the rolls before Christmas) | [HEX] p. 169; [GRIM] p. 103; [OGLE] p. 148 | "could not make above twelve hundred able fighting-men, to resist an armie of ten thousand men" | A |
| Company strength on Sand-hill | some 10-12 men | [HEX] p. 167 | "twelve weak companies, whereof some were not above ten or twelve men strong" | A |
| Besiegers, west side | 6,000 (list); [HEX] "eight thousand" | [GRIM] p. 110; [CORT] pp. 8-9; [HEX] p. 166 | "making in all eight thousand men to assault the West-side" | B |
| First wave on Sand-hill | 2,000 | [HEX]; [GRIM]; [CORT] | "Chef ouer twee duysent Italianen, is op het Zand-hil aengeuallen" | A/B |
| Breach fight | more than 1 h | [HEX] p. 173 | "for the space of above an houre" | A |
| Whole assault | more than 2 h | [HEX] p. 176 | "which on both sides of the town continued above two houres" | A/B |
| Repulses at the breach | 2-3 | [HEX] p. 173; [GRIM] p. 106 | "Twice or thrice when they strived to enter, they were beaten off" | A/B |
| Garrison killed | 30-40; [CORT] not over 30 | [HEX] p. 177; [CORT] p. 9 | "On our side there were slain between thirty and fourty souldiers, and about an hundred hurt"; "hebbender ouer de dertich mannen niet gelaten" | A |
| Garrison wounded | about 100 | [HEX] p. 177 | as above | A/B |
| Besiegers' loss, whole assault | "above two thousand" ([HEX], [GRIM]); more than 1,000 dead besides the wounded ([CORT], estimate); 1,200 dead and 1,000 wounded besides the drowned ([CORT], a drummer); about 1,200 ([CORT], a deserter); more than 600 killed and wounded plus "un buon numero" drowned ([BEN]) | as cited | [CORT] p. 13: "datter twaelff hondert mannen gebleuen ende duysent ghequetst zijn, sonder die met waghenen wech ghevoert, ende vant water vander Sluys inde Zee gejaecht ende verdroncken zijn"; [BEN] p. 1443: "ne rimasero più di seicento parte morti e parte feriti" | A/B, disputed |
| East-side dead (half-moon) | 300 | [HEX] p. 176; [GRIM] p. 109 | "the next day they told three hundred men slain in the half-moon" | A/B |
| Senior besieger officers killed | 6 named ([HEX], [CORT]); [BEN]: Gambaloita killed, Durango "gravemente ferito" | [HEX] pp. 176-177; [CORT] p. 12; [BEN] pp. 1443-1444 | — | A/B |
| Bodies on the west front | "fourty or fifty upon a heap" | [HEX] p. 174 | "lay whole heaps of dead carcases, fourty or fifty upon a heap" | A |
| Workmen and time for the breach breastwork | 50 men, about 15 min | [HEX] p. 170 | "a rose-noble apiece for a quarter of an houres work" | A |
| Attackers' volley range | from the foot of the wall (D: 5-40 m) | [HEX] p. 172 | "to the very piles that were strook under the wall, where they began to make ready to send us a volley" | A (place); D (metres) |
| Defenders' loss in that volley | few; the men lay flat | [HEX] p. 172 | as §15.5 | A |

### 15.7 What is disputed

- **The besiegers' loss**, the main dispute: town side 2,000+ ([HEX]/[GRIM]) or 1,200 killed plus 1,000 wounded
  ([CORT], the drummer); [CORT]'s own reckoning more than 1,000 dead; [BEN] more than 600 killed and wounded plus
  drowned (the Archdukes' side, but his brother was there). The bands take the west-side killed at 300-1,800 and all
  losses at 500-2,500.
- **Who led the Sand-hill column**: "Count Farnese" ([HEX], [GRIM]); "Graue van Trustie, Italiaen" ([CORT]); [BEN]
  puts Durango (Spaniards) at the sea bulwark and Gambaloita (Italians) beside him. Durango killed ([HEX], [CORT]) or
  badly wounded ([BEN]).
- **How many real attacks**: "at one instant in all places" ([HEX]/[GRIM]); [BEN]: the defenders soon saw "che il
  vero assalto si riduceva in un luogo solo" and that the rest were false alarms.
- **The west-side total**: [HEX] 8,000, but the list sums to 6,000.
- **Who ordered the sluice**: Vere ([HEX]) or Fleming (as cited by [MAR] p. 328 from Motley, not verified).
- **Dependence**: [HEX] and [GRIM] are one witness for numbers.

### 15.8 What this encounter tests, and what it needs

**Tests** (mechanisms built elsewhere): an assault in close order on a rampart; a held fire opened at short range on a
formed column; flank fire with case shot; a rally after the first shock (they "were at a non-plus … yet at last taking
courage"); repeated waves beaten off; a defender outnumbered 5:1 holding by position; losses in the retreat (docs/42
§23); officer losses in a storm (docs/42 §21).

**Needs (one line each):**
- a matchlock musket and caliver row (rate, misfire, match at night) for both sides (docs/42 §27);
- pike-and-shot drill, and one man carrying pike and musket ("double arms");
- fighting at the crest of a breach: slope, height and the advantage of standing above;
- thrown obstacles: ashes (blinding), caltrops, stones, fire-hoops, grenades;
- a tide clock: water depth in the haven against time, the ford closing, the east column made late;
- a sluice release as a timed flood in a channel;
- a "fall flat" order that cuts exposure to a volley;
- a lit perimeter and full moonlight (the night rules of docs/37);
- case and chain shot from flanking guns;
- a breastwork thrown up in 15 minutes (docs/42 §26 for rates);
- a georeferenced 1602 plan (the ground is missing).

### 15.9 Proposed bands (pack "1600" on "napoleonic", scenario `ostend-west-storm`)

| # | Metric | Label | lo | hi | Grade | Source |
|---|---|---|---|---|---|---|
| 1 | defender_holds | garrison holds Sand-hill and the curtain to the end of the slice | 0.85 | 1.0 | A | [HEX], [GRIM], [CORT], [BEN] |
| 2 | storm_fight_s (new) | from the attackers at the foot of the wall to the west-side retreat | 3000 | 7200 | A/B | [HEX] pp. 173, 176 |
| 3 | attacker_waves_repulsed (new) | attacks on the breach beaten off before the retreat | 2 | 4 | A/B | [HEX] p. 173; [GRIM] p. 106 |
| 4 | breach_crest_contact (new) | share of runs in which the attackers reach the crest and fight hand to hand | 0.7 | 1.0 | A | [HEX] p. 173 |
| 5 | side_count (defender, killed) | garrison killed | 15 | 45 | A | [HEX] p. 177; [CORT] p. 9 |
| 6 | side_count (defender, incapacitated) | garrison killed and wounded | 70 | 170 | A/B | [HEX] p. 177 |
| 7 | side_count (defender, incapacitated, share) | the same over the about 1,200-1,500 able | 0.05 | 0.14 | A/B | [HEX] pp. 169, 177 |
| 8 | side_count (attacker, killed) | besiegers killed on the west, drowned included | 300 | 1800 | C (disputed) | [CORT] pp. 9, 13; [HEX] p. 176; [BEN] p. 1443 |
| 9 | attacker_incapacitated (new) | besiegers killed, wounded and drowned on the west | 500 | 2500 | C | as #8 |
| 10 | attacker_loss_share (new) | the same over the about 6,000 committed on the west | 0.08 | 0.40 | C | as #8; [GRIM] p. 110 |
| 11 | killed_ratio_attacker_per_defender (new) | besieger dead per garrison dead | 8 | 60 | C | as #5, #8 |
| 12 | first_volley_m (side attacker) | range of the besiegers' first formed volley at the wall | 5 | 40 | D (A qualitative) | [HEX] p. 172 |
| 13 | melee_share (new) | share of besieger casualties caused by pike, sword, club or musket-butt | 0.05 | 0.35 | D | [HEX] pp. 172-173 |
| 14 | rout_loss_share (new) | share of besieger casualties after the attack breaks (pursuit, sluice) | 0.15 | 0.6 | D | [HEX] p. 174; [BEN] p. 1444 |
| 15 | senior_officers_killed (new; side attacker) | colonels and above killed | 2 | 7 | A/B | [HEX] pp. 176-177; [CORT] p. 12; [BEN] |
| 16 | prisoners_taken (side defender) | besiegers taken | 3 | 80 | D | [HEX] p. 174; [CORT] p. 9 |

**What a builder may read before building:**
- **Ground:** §15.3, with the [GRIM] plan georeferenced: Sand-hill, the false-bray, the curtain to Schottenburch,
  Helmont, the Porc-espic, the West bulwark and ravelin, the West haven; the breach "mountable", the parapet flat, a
  small breastwork and palisades at its crest.
- **Forces:** §15.4, by sub-unit.
- **Orders:** Vere: hold all fire until his signal, then fire as fast as possible; men lie flat against a volley; the
  false-bray abandoned; the sluice shut, and opened on the retreat. Besiegers: wade at low water at dusk and storm in
  several columns at once.
- **Start state:** dusk, full moon low in the east, walls lit, wind south; the attackers formed on the strand after
  wading; the garrison tired and under strength.

**Held out.** Every band; in particular the duration, the number of repulses, either side's losses and their ratio,
the melee and rout shares, the officers killed. Bands 8-11 are disputed by a factor of about 3: they are there to
catch a model far outside the record, not to be fitted.

## 16. La Haye Sainte, 18 June 1815: the farm under the 2nd Light Battalion KGL, from the first French assault (~13:30) to the order to leave the yard (~18:00-18:30) (agent B5)

Written blind to the model (no runs, no panel files, no render output) by research sub-agent "lhs" of B5, 2026-12-12.
B5 re-found the key quotations of Baring (Beamish II) and Siborne (1848) in the archive.org texts. Chosen as the action in
which **the supply of ammunition is the visible, documented constraint**: the commander counted his rounds as a stock,
asked five times for more and got none, and gave the post up when the fire "gradually diminished". Casualty care plays
almost no part in the record (§16.1); this dossier serves the ammunition sheet (docs/42 §25) and, in part, the care
sheet (docs/42 §24). It stands on the napoleonic pack, beside Hougoumont (the same day, a walled farm).

**The weak point first.** The commander's own account was reached, in the German original and the 1837 English
translation. It is the backbone, and it is one man's account written "a few weeks" after the battle. It gives no clock
times after "shortly after noon", only durations ("half an hour", "about an hour", "an hour and a half"), which must be
joined to the army-wide clock of Siborne and Schwertfeger. **Not reached:** Lindau's memoir (the 2009 English edition is
lending-only; the German of 1846 was not found as open text; one sentence seen via a snippet of Kershaw 2014); Adkin,
*Waterloo Companion*; Simms, *The Longest Afternoon*; Barbero, *The Battle*; Glover, *Waterloo Archive*; the *Wellington
Dispatches* morning state; every French primary account (13e léger, Lt Vieux of the engineers, the Donzelot and
Alix/Quiot division reports). French strengths and losses are **not established**. Two figures need care:
- **The 42.** Baring's "only forty-two remained effective" counts the men left **with him at night**, not the number
  who got out of the farm, though Charras (1857) and later writers read it that way.
- **The day's losses.** Schwertfeger's loss table comes from a badly scanned page: the row must be read on the page
  image before band 11 is frozen.

### 16.1 Why this encounter, and the slice

**What is new: ammunition as a stock that runs out.**
- After the second assault more than half was gone; after the third, an average of 3-4 rounds a man was left.
- He sent at least five messages to the rear; none brought rifle rounds. The rifles could not use the ordinary
  infantry cartridge ([HMJ] editor's note), and the one cart of rifle ammunition for both light battalions had gone into
  a ditch on the Brussels road ([SIB] p. 305 n.; [BEA] p. 363).
- Reinforcements did get in: two companies of the 1st Light, the skirmishers of the 5th Line, 200 Nassauers.
- The farm was lost when the fire "gradually diminished" and the French climbed the roofs and walls.

**Also tested:** a walled farm with a barn opening that had no gate; two barn fires put out with the Nassauers' camp
kettles; a close fight at a doorway (17 French dead on one spot); a withdrawal through a narrow house passage.

**Casualty care.** The record shows almost none. Wounded men stayed at their posts ("So long as our officers fight,
and we can stand, we will not stir from the spot", [BEA] p. 457); Lindau fought on with two head wounds bound with a
cloth; wounded men left in the dwelling-house were shot when it was entered ([WL] No. 180); one surgeon (G. Heise) is on
the officers' list ([BEA] p. 463). No evacuation is described. The model needs lightly wounded men who keep fighting,
and wounded who are lost with the building.

**Slice in space.** About 450 m N-S × 300 m E-W, centred on the farm (50.6780 N, 4.4119 E), from the south end of the
orchard (~50.6755) to the crossroads with the Ohain road (50.6804); with the sandpit east of the chaussée and the hollow
road behind the farm.

**Slice in time.** t0 = the first French assault on the orchard: Siborne's d'Erlon advance "about half-past one, or
perhaps a quarter before two" (p. 248); Baring has "shortly after noon" by his own watch. The slice ends at the order to
leave the yard, about 18:00-18:30 (Siborne p. 304 "about six o'clock"; Schwertfeger p. 620 "gegen 6½ Uhr"). Kincaid and
Charras date the fall much earlier (§16.7).

### 16.2 Sources and grades

| Key | Source | Reached? | Grade |
|---|---|---|---|
| [HMJ] | G. Baring, "Erzählung der Theilnahme des 2ten leichten Bataillons der königl. deutschen Legion an der Schlacht von Waterloo", *Hannoversches militairisches Journal* 1831, 2. Heft, pp. ~69-88, https://archive.org/details/hannoverschesmi00unkngoog | text (OCR; pages from running heads, ±1) | A ("wenige Wochen nach jenen denkwürdigen Tagen als Privatmittheilung", p. 69) |
| [BEA] | N. L. Beamish, *History of the King's German Legion* vol. II, 1837: narrative pp. 352-370; App. XXI pp. 453-462 = the English translation of [HMJ]; officers pp. 463-464; Guelphic medal list p. 514, https://archive.org/details/historykingsger00beamgoog | text | narrative B; App. XXI A in translation |
| [SIB] | W. Siborne, *History of the War in France and Belgium in 1815*, 3rd ed. 1848: the farm pp. 206-208; actions pp. 248, 255-256, 280-281, 293-294, 304-308; reply to Gleig pp. xxii-xxiii, https://archive.org/details/historyofwarinfr00sibouoft | text | B (he lived at the farm six months, p. xxii) |
| [WL] | H. T. Siborne (ed.), *Waterloo Letters*, 1891: editor's note pp. 403-405; Graeme No. 179 (1842) pp. 406-408; No. 180 (extract, June 1815) pp. 408-409; Leach No. 160 p. 365, https://archive.org/details/waterlooletterss00sibo | text | No. 180 A; No. 179 and Leach D (25+ years on); editor B |
| [KIN] | J. Kincaid, *Adventures in the Rifle Brigade*, 1830, pp. 332-339, https://archive.org/details/adventuresinrif00kincgoog | text | D (participant next door, 15 years on) |
| [SCH] | B. Schwertfeger, *Geschichte der Königlich Deutschen Legion 1803-1816* I, 1907: farm p. 589; defence pp. 603-620; losses pp. 630-631; arms p. 63; Rügen issue p. 85, https://archive.org/details/geschichtederkn01schwgoog | text (two-column OCR, garbled in places) | B (Hanover lists of 1837/42, medal rolls) |
| [CHA] | J.-B.-A. Charras, *Histoire de la campagne de 1815: Waterloo*, 1857, p. 277, https://archive.org/details/histoiredelacamp00char | text | B (French side; his timing disputed) |
| [HAR] | *Recollections of Rifleman Harris*, 1848, pp. 26-27, https://archive.org/details/recollectionsofr00harr | text | D (95th, 1808: an analogue for the rifleman's load) |
| [KER], [SIM] | Kershaw 2014 quoting Lindau; Simms 2014 | search snippets only | as cited, not verified |
| [LIN], [ADK], [GLO], [WD], French primaries | as above | **not reached** | — |
| [OSM] | OpenStreetMap API, 2026-12-12; ids in §16.3 | data | (positions) |

### 16.3 The ground

From the sources:
- A quadrangle: on the north the dwelling-house and stables; on the west stables and cow-houses; on the south
  "principally a large barn"; a brick wall along the chaussée closes the east ([SIB] p. 207).
- Openings: a large gate onto the road almost facing the east end of the barn, and a doorway by the house; a gate at the
  south end of the western stables; "a large door from the west end of the great barn" into the fields ([SIB] p. 208).
  That barn door had been "broken up ... for fire-wood" the evening before ([SIB] p. 208); Baring: "broken and burned by
  the troops" ([BEA] p. 453).
- A passage through the house from the yard to the kitchen-garden ([SIB] p. 208; [WL] p. 403); a pond in the yard
  ([SIB] p. 294).
- The orchard "about 240 yards long and 80 wide" south ([SIB] p. 207; [SCH] p. 589: 280 m), with a hedge; the garden
  north, walled on the road side, hedged elsewhere.
- The pioneers were sent to Hougoumont and the mule with the tools was lost: "I had not even a hatchet" ([BEA] p. 453).
- An abatis across the road at the south end of the wall ([SIB] p. 208; [WL] p. 404), made by the 95th ([KIN]
  pp. 332-333), held by Corporal Wiese's few men, who fell back into the yard ([BEA] p. 514).
- The farm "lies in a hollow"; a small rise in front of the orchard hid the enemy's approach ([BEA] p. 454).
- Loopholes: disputed (§16.7).

| Point | WGS84 | How fixed |
|---|---|---|
| Farm buildings (quadrangle), centroid | 50.67801 N, 4.41187 E | OSM way 105616615 "Ferme de la Haie Sainte", bbox 50.67770-50.67828 N × 4.41155-4.41226 E = **64 m N-S × 50 m E-W** |
| Barn (south range); its west door | ~50.67772 N, 4.4118 E; door ~50.67772, 4.41160 | estimated from the OSM outline and [SIB] p. 207 |
| Road-side wall (yard and garden), east | 50.67772 → 50.67873 N along 4.4121-4.4123 E (**112 m**) | OSM way 105616622 barrier=wall |
| Farmyard plot with the garden | bbox 50.67736-50.67881 N × 4.41070-4.41236 E (161 × 117 m) | OSM way 430920208 (modern; indicative) |
| Orchard (1815) | ~50.6757-50.6777 N, 4.4112-4.4122 E | estimated: 240 × 80 yd south of the barn, west of the road |
| Kitchen-garden | ~50.6783-50.6787 N, 4.4115-4.4122 E | estimated |
| Abatis on the chaussée | ~50.6777 N, 4.4123 E | estimated: [SIB] p. 208 "in prolongation of the south wall" |
| Sandpit and knoll (95th) | ~50.6788-50.6795 N, ~4.4128 E | estimated: east of the road opposite the garden ([SIB] p. 206); Hanoverian monument OSM way 948692730 (50.67945, 4.41248) beside it |
| Crossroads with the Ohain road; the elm; the hollow road (1st Light) | 50.68041 N, 4.41198 E | OSM ways 513113841 / 35428814 |
| La Belle Alliance (French line) | 50.66848 N, 4.41352 E | OSM way 425515585 |
| Plaque: "Vers 18h30 la ferme ... fut enlevée" | 50.67791 N, 4.41229 E | OSM node 9176179495 (inscription; D) |

Distances (flat-earth): farm to the crossroads 267 m; to La Belle Alliance 1,065 m; barn's south wall to the abatis
~10 m; the yard's west wall to the hollow road behind ~250-280 m.

The map format (as read from `hougoumont-1815-wall.toml`) has walls with height, thickness and material, gaps, hedges
and orchards; it has no roofs, no doors that can be barricaded or broken, no fire and no interior passage.

### 16.4 Forces by sub-unit

| Unit | Men | Weapon and ammunition | State | Source |
|---|---|---|---|---|
| 2nd Light Bn KGL (Maj. G. Baring), 6 coys: 3 in the orchard, 2 in the buildings, 1 in the garden | "amounting, inclusive of serjeants, to three hundred and seventy-six men" ([BEA] p. 352); "did not number four hundred men" ([BEA] p. 453); 386 NCOs and men by the medal rolls ([SCH] p. 630); ~19 officers ([BEA] p. 463) | rifles, which "could not make use of the ordinary infantry ammunition" ([BEA] p. 458 n.; [SCH] p. 63). Rounds a man **not found for 1815**: 60 an infantryman in the KGL's Rügen order ([SCH] p. 85, analogue), 80 in a 95th rifleman's pouch in 1808 ([HAR] p. 27): take 40-80 (D) | slept in the farm on a wet night ([BEA] p. 453). In the first assault "the greater part reached the main position; the rest secured themselves in the farmyard and buildings" ([BEA] pp. 354-355) | A/B |
| Lüneburg field bn (Hanoverian, Col. v. Klencke) | a battalion | muskets | arrives in the first assault, broken by cuirassiers, gone | A |
| 2 coys 1st Light Bn KGL (Capts v. Gilsa, H. v. Marschalck), to the garden after the first assault | not given (~150 if a third of 476, D) | rifles | fresh | [BEA] p. 455; [SCH] p. 630 |
| Skirmisher coy 5th Line Bn KGL (Capt. v. Wurmb), "in the court" | not given; Wurmb and 14 men killed on the way in ([SCH] pp. 617-618) | rifles ([SCH] p. 63) | arrives in the third assault | A/B |
| Nassau (1st Regt; flank coys) | "two hundred" ([BEA] p. 457) or "two flank companies" ([SIB] p. 293) | muskets, their own ammunition; large field kettles | arrive in the third assault | A/B |
| Outside: 2 coys 1st Light and a coy of Hanoverian riflemen to the right of the farm in the first assault; 1/95th in the sandpit | — | rifles | — | [SIB] p. 255 |
| French, first assault | one brigade in two columns ("one of which attacked the buildings, and the other threw itself in mass into the orchard", [BEA] p. 454): Quiot's (54e, 55e) per [CHA], "the left brigade of Donzelot's division" per [SIB] p. 255 | muskets | — | strengths **not reached** |
| French, last assault (~18:00) | columns of Donzelot's division, "two columns" ([BEA] p. 458), with engineers (plaque; [SCH] pp. 618-619) | muskets; an axe at a door | — | strengths **not reached** |

### 16.5 The sequence with times

Clock: Siborne's and Schwertfeger's; Baring's own intervals as given.

| Time | Event | Source |
|---|---|---|
| 17 Jun evening | the battalion occupies the farm; the barn door burnt; pioneers sent to Hougoumont; the tool mule already lost | [BEA] p. 453; [SIB] p. 208 |
| 18 Jun dawn-11:00 | work: loopholes or apertures, the abatis | [BEA] p. 453; [WL] p. 407 |
| ~13:30-13:45 (Baring "shortly after noon") | **Assault 1.** Skirmishers, then two columns; the orchard lost, the KGL fall back on the barn; the Lüneburgers arrive, then cuirassiers; the garden surrounded and lost; the buildings held by Lts Graeme and Carey and Ensign Frank; the Household Cavalry clear the front. Loss "besides three officers killed, and six wounded" a considerable number of men | [SIB] pp. 248, 255-256; [BEA] pp. 454-455 |
| ~14:30 | two coys of the 1st Light sent in (garden); the orchard not re-occupied | [BEA] p. 455 |
| +"About half an hour's respite" | **Assault 2**, "by two close columns"; at the open barn entrance "seventeen Frenchmen already lay dead" | [BEA] p. 455 |
| after it | ammunition "reduced more than one half": **request 1**, "which was promised" | [BEA] p. 456; [SIB] p. 281 |
| +"About an hour" (~16:00, [SCH] "gegen 4 Uhr") | columns advance: **request 2** | [BEA] p. 456; [SCH] p. 617 |
| ~16:00-17:30 | **Assault 3.** The 5th Line skirmishers arrive (Wurmb killed); after "half an hour more" **request 3**; 200 Nassauers arrive; the barn set on fire and put out with the Nassau kettles from the pond; "This attack may have lasted about an hour and a half" | [BEA] pp. 456-458; [SCH] pp. 617-618 |
| ~17:30 | the count: "not more than from three to four each"; "most urgent representations" (**request 4**) | [BEA] p. 458 |
| ~18:00 ([SIB] p. 304 "about six o'clock") | **Assault 4.** The barn fired again and put out. **Request 5**: "I must and would leave the place if no ammunition was sent me". "Our fire gradually diminished". A door broken in; the French mount the roofs and walls | [BEA] p. 459; [SIB] pp. 304-307 |
| ~18:00-18:30 | order to retire through the house to the garden; the house entered (Frank hides; wounded shot); the men go back singly to the hollow road | [BEA] pp. 459-460; [SCH] p. 620 |
| after | in the hollow road: "Although we could not fire a shot, we helped to increase the numbers"; later to the village "in consequence of the total want of ammunition" | [BEA] pp. 460-461 |
| night | "Out of nearly four hundred men, with which I commenced the battle, only forty-two remained effective" | [BEA] p. 462; [HMJ] p. 87 |

### 16.6 The quantities

| Quantity | Value (range) | Source | Quotation | Grade |
|---|---|---|---|---|
| 2nd Light strength at the start | 376-400 (NCOs and men 386) | [BEA] pp. 352, 453; [SCH] p. 630 | "three hundred and seventy-six men"; "did not number four hundred men" | A/B |
| Posting | 3 coys orchard, 2 buildings, 1 garden | [BEA] p. 453 | "I posted three companies in the orchard, two in the buildings, and one in the garden" | A |
| Assaults on the farm | 4 | [BEA] pp. 454-459 | (sequence, §16.5) | A |
| Respite after assault 1 | ~30 min | [BEA] p. 455 | "About half an hour's respite was now given us by the enemy" | A |
| French dead at the barn opening, assault 2 | 17 | [BEA] p. 455 | "On this spot seventeen Frenchmen already lay dead" | A |
| Ammunition after assault 2 | more than half spent | [BEA] p. 456 | "my greatest anxiety was respecting the ammunition, which, I found, in consequence of the continued fire, had been reduced more than one half" | A |
| Interval before assault 3 | ~1 h | [BEA] p. 456 | "About an hour had thus passed when I discovered the enemy's columns again advancing" | A |
| Duration of assault 3 | ~1.5 h | [BEA] p. 458 | "This attack may have lasted about an hour and a half" | A |
| Rounds a man after assault 3 | 3-4 (mean) | [BEA] p. 458; [HMJ] p. 80 | "on counting the cartridges, I found that, on an average, there was not more than from three to four each!"; "der Mann im Durchschnitte nur noch 3 bis 4 Stück hatte" | A |
| Rounds a man at the start | 40-80 (not found for 1815) | [SCH] p. 85; [HAR] p. 27 | "Jeder Infanterist war mit 60 ... Patronen ausgerüstet"; "eighty rounds of ball cartridge in my pouch" | D |
| Requests for ammunition | 5 | [BEA] pp. 456-459 | "I sent off an officer with the same request. This was as fruitless as the other two applications" | A |
| Rifle rounds received | 0 | [BEA] p. 363; [SIB] pp. 305-306 n. | "But no rifle ammunition was to be had; the cart which should have brought it, was upset in the general confusion"; "there existed only one cart with rifle ammunition for the two light battalions ... thrown into a ditch" | B |
| Reinforcements | 2 coys 1st Light; the 5th Line skirmishers; 200 Nassau | [BEA] pp. 455-457 | "two hundred Nassau troops were sent me" | A |
| Wurmb's company on the way in | captain + 14 killed | [SCH] pp. 617-618 | "wurde ihr Hauptmann Kapitän v. Wurmb ... durch einen Schuß in den Kopf und 14 Mann getötet" (OCR normalised) | B |
| Barn fires | 2, both put out | [BEA] pp. 457, 459 | "they again succeeded in setting on fire. It was extinguished, luckily, in the same manner as before" | A |
| Officer loss, assault 1 | 3 killed, 6 wounded | [BEA] p. 455 | "besides three officers killed, and six wounded" | A |
| Day's loss, 2nd Light NCOs and men | 46 k, 80 w, 29 m = 155 of 386 (0.40); garbled OCR, check | [SCH] p. 630 | row "2 … 386 46 80 29 15[5]" | B |
| With Baring at night | 42 of ~400 | [BEA] p. 462; [HMJ] p. 87 | "only forty-two remained effective" | A |
| Time of the fall | ~18:00-18:30 | [SIB] p. 304; [SCH] p. 620 | "It was now about six o'clock"; "Gegen 6½ Uhr waren die Franzosen Herren des so lange vergeblich bestürmten Bollwerks" (OCR normalised) | B |
| French loss at the farm | ~2,000 rank and file (an estimate) | [SIM] | "the fighting for La Haye Sainte accounted for about 2,000 French casualties among the rank and file" | as cited, not verified (D) |

### 16.7 What is disputed

1. **When the farm fell.** The weight is 18:00-18:30: Siborne p. 304 "about six o'clock"; Schwertfeger p. 620 "gegen 6½
   Uhr"; the French plaque "Vers 18h30"; Baring's intervals sum to about 4.5-5 h from the first assault. Kincaid p. 338
   ("Between three and four o'clock ... The Germans, occupying La Haye Sainte, expended all their ammunition, and fled
   from the post") and Charras p. 277 ("Un peu avant quatre heures") put it near 16:00; Schwertfeger p. 617 n. calls the
   earlier dating "ganz unzutreffend" (OCR garbled). Band 4 takes 3.5-5.5 h.
2. **The start.** Baring "Kurz nach Mittag" by his watch; Siborne 13:30-13:45.
3. **Strength.** 376 with sergeants (Beamish); "not quite 400" (Baring); 386 NCOs and men plus ~19 officers (Schwertfeger).
4. **The 42** (see the weak point). About 231 of 386 were not casualties (Schwertfeger): most of the gap is men dispersed
   in the first assault and later, not dead.
5. **Nassau:** "two hundred" (Baring) or "two flank companies from the 1st regiment of Nassau" (Siborne p. 293).
6. **Loopholes.** Beamish p. 353: "some loop-holes were made in the wall, and a scaffolding placed behind"; Siborne p. 208:
   "Loop-holes were pierced through the walls"; Graeme ([WL] No. 179 p. 407, 1842): "We had no loopholes excepting three
   great apertures, which we made with difficulty ... We had no scaffolding"; the enemy later took the aperture near the
   pond and fired in through it.
7. **Where the French got in.** Siborne pp. xxii-xxiii: "It was here [the west opening of the barn] where the French
   penetrated ... They never effected an entrance from the 'Charleroi road.'"; Schwertfeger pp. 618-619 (from French
   sources) and the French plaque: the road gate broken open by engineers with an axe. Band 10 is wide.
8. **Why no ammunition.** The overturned cart (Beamish; Siborne's Hanoverian informant); the calibre (the HMJ editor);
   Siborne's own doubt that the road was cut: communication was "frequently open" and reinforcements got through
   (p. 305 n.).
9. **The barn straw:** Graeme (p. 407): carried off in the night, "a fortunate circumstance"; the barn was fired twice all
   the same.
10. **The first attackers:** Quiot's brigade ([CHA]) or "the left brigade of Donzelot's division" ([SIB] p. 255).

### 16.8 What this encounter tests and what it needs that the model lacks

- Ammunition a man as a stock that runs down with fire, by calibre: rifle stock cannot be filled from musket stock;
  reinforcing riflemen share the scarcity, reinforcing musketeers bring their own (docs/42 §25).
- A commander's request for resupply as an event carried by an officer messenger; its failure is a scenario input
  (no rifle rounds arrive).
- Fire that slackens as the stock nears zero, and the will to hold falling with it (docs/42 §25 `fire_slackens_below_rounds`;
  docs/42 §20).
- Buildings: walls with apertures, gates and doors that can be barricaded or broken, one open gateway (the barn), a
  narrow house passage, roofs the attacker can climb and fire down from (the map has walls and gaps only).
- Fire in a barn, set by attackers who cannot get in, put out by men carrying water from a pond in borrowed kettles
  under fire.
- Reinforcements arriving at times through fire (Wurmb's company lost its captain and 14 men on the way).
- Cavalry on the flank of a farm (the first assault's rout of men in the open).
- Lightly wounded men who keep fighting; wounded left in a building that is lost (docs/42 §24).
- A withdrawal singly over 250 m to a hollow road.

### 16.9 Proposed bands (pack "napoleonic", scenario `la-haye-sainte-1815`)

t0 = the first French assault on the orchard (~13:30). Every band is held out.

| # | Metric | Label | lo | hi | Grade | Source |
|---|---|---|---|---|---|---|
| 1 | event_share | orchard abandoned by the KGL during the first assault | 0.7 | 1.0 | A | [BEA] pp. 454-455 |
| 2 | defender_holds | buildings still held by the KGL at the end of the first assault | 0.6 | 1.0 | A | [BEA] p. 455; [SIB] p. 256 |
| 3 | event_count | French assaults on the farm before it falls | 3 | 5 | A | [BEA] pp. 454-459 |
| 4 | event_time | t0 to the order to leave the yard | 12600 s | 19800 s | B | [SIB] p. 304; [SCH] p. 620 |
| 5 | ammo_fraction_left (new) | rifle rounds left over issued, at the end of the second assault | 0.30 | 0.50 | A | [BEA] p. 456 |
| 6 | defender_rounds_left_per_man (new) | mean rifle rounds left a man at the count after the third assault | 2 | 6 | A | [BEA] p. 458 |
| 7 | resupply_requests (new) | requests for ammunition sent to the rear in the slice | 4 | 6 | A | [BEA] pp. 456-459 |
| 8 | barn_fires (new) | barn fires set by the French and put out before the fall | 1 | 3 | A | [BEA] pp. 457, 459 |
| 9 | event_count | French killed at the open barn entrance in the second assault | 10 | 30 | A | [BEA] p. 455 |
| 10 | event_share | runs in which the first lasting French entry is by the west side or over the roofs, not the road gate | 0.5 | 1.0 | B | [SIB] pp. xxii-xxiii, 306-307 |
| 11 | side_count | 2nd Light NCOs and men killed+wounded+missing by the end of the slice, share of 386 | 0.25 | 0.50 | B | [SCH] p. 630 |
| 12 | event_time | from the mean falling to 4 rounds or fewer a man to the order to leave | 900 s | 5400 s | B | [BEA] pp. 458-459 |
| 13 | fire_rate_ratio (new) | KGL shots a minute in the last assault over those in the third | 0.1 | 0.6 | C | [BEA] p. 459 |
| 14 | share_at | 2nd Light NCOs and men still under Baring's command at the end of the slice, share of 386 | 0.08 | 0.40 | C | [BEA] pp. 354-355, 462 |

**What a builder may read before building:** the ground and the farm's layout (§16.3); the strengths and postings at the
start, the reinforcements and their arrival times (§16.4, §16.5 left column); that no rifle ammunition arrives (an
input); the rifle/musket calibre split; rounds a man at the start as an input in 40-80 (run both ends); the French
forces as columns of a brigade an assault, timed by §16.5; the cavalry in the first assault; that the barn has no door;
that the pioneers and tools are absent.

**Held out (not to be tuned to):** the time the farm falls; the number of assaults; rounds left at any point (half after
the second, 3-4 at the count); the number of requests; the barn fires and whether they are put out; the dead at the
barn door; where the French get in; the KGL losses and the men left under command; the slackening of the fire.

## 17. Ranking, third pass (agent B5)

Same measure as §13: what a builder can make with the packs as they stand, against what the encounter tests that no
other one does. §6 (Long Tan) and the built encounters are left out. At the time of writing a `1944-british` pack with
`benouville-canal-bridge` is being built (uncommitted in the working tree), so §10 is no longer ranked; it is noted
because §14 shares its British side. The sheets of docs/42 §24-§29 (this pass) supply numbers that some earlier
dossiers lacked; where one does, the "needs first" column says so.

| rank | encounter | pack (base) | bands | builds today with | needs first | record | what it tests that nothing else does |
|---|---|---|---|---|---|---|---|
| 1 | §16 La Haye Sainte, 18 June 1815, 13:30-18:30 | napoleonic (itself) | 14 | the napoleonic foot, horse and guns; Hougoumont's walled farm (walls, gates, loopholes) | ammunition as a stock per man spent per shot, with redistribution and a resupply that can fail (docs/42 §25 keys); a commander's request as an event; a building that burns and is put out; entry over roofs | A (Baring's own account, two versions) and B (Siborne, Schwertfeger) | the fall of a post for want of ammunition rather than for want of men: the stock, the slackening fire and the decision to leave, on a counted record (3-4 rounds a man) |
| 2 | §14 Merville Battery, 6 June 1944 | 1944 (with the British side of `1944-british`) | 14 | the German 1944 side; mines and wire (docs/20); Bangalores; the night senses (docs/37) | the British side shared with §10; a lane made by hand without a detector at a sourced rate (docs/42 §26: a party's rate, 7-20x slower than docs/20's probe); trip-wire mines; casemates with steel doors; the guns as objects to disable | A (war diary, the CO's and Parry's reports, the operation order) | a minefield crossed by hand under a clock: the path party's rate, strays off the path, and a Bangalore breach under fire, with an A clock for each step |
| 3 | §8 Lechaeum, 390 BC | 390bc (classical) | 12 | hoplite, close order, culmination (N1), J1's missiles | a peltast javelin as data: now B for range and mass (docs/42 §28: ~0.35 kg, 17 m/s by hand, 22 m/s with the loop, Cd 1.3), the aspis's stop energy still D; a peltast doctrine | as §13 | as §13; the javelin is no longer the one D that would make it a fit |
| 4 | §11 Beersheba, the 4th Light Horse Brigade | 1917-palestine (1916) | 18 | as §13 | a sight setting that persists per rifleman, set by order (docs/42 §29 keys `sight_reset_p`, `no_reset_doctrine_m`, the Gew 98 table) | as §13 | as §13 |
| 5 | §9 Outpost Snipe, 27 October 1942 | 1942 (1944) | 20 | as §13 | as §13; ammunition running low at the guns (docs/42 §25) can now be a sourced input | as §13 | as §13 |
| 6 | §12 Ortona, the Corso | 1943-italy (1944) | 16 | as §13 | as §13; the charge law and placing times for mouse-holes (docs/42 §26) | as §13 | as §13 |
| 7 | §15 Ostend, the storm of 7 January 1602 | "1600" on napoleonic (new) | 16 | the napoleonic close-order foot, the culmination rule, case shot | a whole 1600 pack: matchlock musket and caliver rows (docs/42 §27), pike and shot, "double arms"; a tide clock and a sluice; thrown obstacles; a georeferenced 1602 plan | A (Hexham and Ogle, participants; the Dutch *Cort verhael*), the losses disputed threefold | an early-firearms storm of a rampart by night: held fire at short range, flank case shot, the attack by waves, against a defender outnumbered 5:1 |
| — | §4 the Waal (B3) | 1944 | 12 | as §7 | water and boats in the map format (docs/42 §14) | B | as §7 |

**Dropped and why.** No new encounter was dropped. *A pike-and-shot action at company scale with numbers* (§13's
open question) is answered by §15 at the scale of a storm rather than a field fight; a field fight of 1600 with counts
by company was not looked for. *Hougoumont* is built; La Haye Sainte is ranked first in part because it reuses it.

**Recommendation.** Build §16 first: it stands on the napoleonic pack and Hougoumont's walls, and its new piece,
ammunition as a stock with a resupply that fails, serves every later defence (Rorke's Drift, Snipe, the Imjin). Its
hard bands are the rounds left (A, but two new metrics), the time of the fall and the point of entry (disputed: the
road gate or the west side). §14 next, once the British side from §10 is committed: it is the held-out test of the
engineers' rates (docs/42 §26) and the first minefield crossed by hand; its path-making time (C) and the charges per
breach are the weak bands. §8 and §11 are now cheaper (the javelin and the sight state have sourced numbers). §15 is
last: it needs a pack of its own, and its ground has not been found.
