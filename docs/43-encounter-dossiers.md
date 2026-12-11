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

## 4. The Waal crossing at Nijmegen, 20 September 1944

(Being written.)

## 5. Goose Green: Darwin Hill, 28 May 1982

(Being written.)

## 6. An action decided by an observer directing indirect fire

(Being written.)
