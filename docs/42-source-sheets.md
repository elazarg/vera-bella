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
