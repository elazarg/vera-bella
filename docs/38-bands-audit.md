# 38. The bands audit (2026-12-11, stream G, agent B1)

For family overlap, selection bias and first predictions, see
[52. What the historical panel can tell us](52-generalization.md).
`tools/panel audit` checks the inventory without running simulations.

An audit of every validation band of the packs 1944, 1916, napoleonic, 1973 and 1863 against
the text of its sources (classical, 1943-pacific and 1991 are being built and are left out).
The coordinator's direction for the run: general rules with minimal per-encounter overfit; a
rule can only be as general as the bands it is measured against are honest.

**Blind to the model.** This audit was written from the sources and from each band as written
in `data/eras/*/validation.toml`. No simulation was run; no panel file, gallery result or
pass/fail state was read for it, so no verdict below can have been bent toward what the model
produces. Proposed changes are in `docs/panel/bands-proposed.toml` (only those the text clearly
supports, each with its quotation); the coordinator applies them.

## 1. Method

For each band: the band as written (quantity, range, the source as cited); what the source says,
quoted with page or paragraph where the text was reached; whether the range follows from the text
(the count and its uncertainty, the unit it covers, the time span it covers); a grade of the
source; a verdict.

**Grades.** A: a document of the time by a participant or the unit. B: an official history or a
careful secondary account. C: a general secondary account. D: memory or an estimate.
**Verdicts.** *sound*; *too wide* (to test anything); *too narrow* (for what is known); *wrong*
(the source supports something else, given); *measures something not modelled* (the band's
figure includes events the scenario leaves out, or measures another quantity); *unsourced*;
*not reached* (the text could not be reached; the verdict then rests on the citation).
A band can carry two verdicts (e.g. *sound* in range, *unsourced* in grade).

**Quotations.** Text in quotation marks was checked against the source at the URL given unless
marked "as cited, not verified" (seen only second-hand, or through a research summary that could
not be re-opened here). Paraphrase is marked as such. Research was partly delegated to four
sub-agents that read the web texts; their quotations carry the URL they read.

## 2. Counts by verdict

| Pack | Bands | sound | too wide | too narrow | wrong | not modelled / another quantity | unsourced | not reached | no test (S7) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1944, over every scenario | 12 | 6 | 2 | 0 | 0 | 3 | 1 | 0 | 0 |
| 1944, drills | 6 | 2 | 0 | 0 | 0 | 0 | 3 | 1 | 0 |
| 1944, battles (Lanzerath and -real, Brécourt, Singling, Kommerscheidt and -real, La Fière, Omaha) | 27 | 19 | 4 | 0 | 1 | 3 | 0 | 0 | 0 |
| 1916 | 9 | 5 | 0 | 0 | 1 | 0 | 3 | 0 | 0 |
| napoleonic | 17 | 13 | 0 | 0 | 0 | 0 | 4 | 0 | 0 |
| 1973 | 5 | 2 | 1 | 0 | 0 | 0 | 0 | 1 | 1 |
| 1863 (Little Round Top and -real) | 12 | 10 | 0 | 0 | 0 | 0 | 2 | 0 | 0 |
| **all** | **88** | **57** | **7** | **0** | **2** | **6** | **13** | **2** | **1** |

Each band is counted once, under its main verdict (the tables give the second one where there is
one). "Unsourced" bands are mostly loss shares and ratios for actions whose sources give no figure
(Hougoumont, Flers) and drill times; the four Hougoumont loss bands and the two Kommerscheidt US
tank bands are also too wide to test anything. Most "sound" bands also had a source string that was
wrong in a detail (a page, a figure misattributed, "memory" where the report says it): those are in
the proposals as source-only changes. No band was found **too narrow**.

The changes of range proposed (docs/panel/bands-proposed.toml): Kommerscheidt (and -real) US tanks
lost 0-3 -> 0-1 and German tanks 1-6 -> 1-5; Singling crewmen hit per tank lost 0.4-2.0 -> 1.5-3.5
and US mediums lost 1-4 -> 0-2 for the first hour (or run the day); Brécourt US incapacitated 2-8 ->
1-5; the 1916 wire drill 15-60 -> 0-10 lanes for HE (or fire shrapnel); the Valley of Tears median
kill range 300-1500 -> 300-915 m.

## 3. The 1944 pack

### 3.1 The bands over every scenario

These apply to all men of all 1944 scenarios; they are the wound, lethality and range bands.

| Band | Range | Source as cited | What the source says | Grade | Verdict |
|---|---|---|---|---|---|
| killed / men hit, bullet wounds only | 0.20-0.35 | B&D 1952 T67, T68; ORO-T-160 ~0.3 | Beebe & DeBakey, *Battle Casualties* (1952), Table 67 "Approximate percentages killed among total hit, by agent and by theater": "Bullet 23 23" (Pacific, Mediterranean), p. 157. Table 68 "Ratio of killed to total hit by weapon, Oughterson and Hopkins' data": "Machine gun 261 110 42 / Rifle 522 138 26", p. 158. Table 70 (Bougainville, deaths among men hit, KIA + DOW): rifle "445 ... 32", machine gun "152 ... 58". ORO-T-160 (Hitchman 1952) p. 7: "its lethal index (ratio of kills to hits) exceeds 30 percent"; footnote: "the figure 30 percent refers only to enemy weapons of World War II type". | B (B&D: AG tabulations and wound-ballistics surveys) | **sound**. 0.23 (theatre, adjusted to AG totals) to 0.32 (rifle + MG, close perimeter fighting) is the spread of the sources; 0.35 is the upper confidence limit of the latter. Note B&D's KIA excludes died of wounds; Table 70 includes them, so its 32 % is an upper reading. |
| killed / men hit, fragment wounds only | 0.03-0.30 | B&D T67-T68; T70 US grenades 5/19 | T67: "Grenade or Booby-trap Fragment 5 5". T68: "Grenade 260 14 5". T70: U.S. weapons "Grenade 19 26" (hits, percent deaths); Japanese "205 4"; text p. 161: "The 19 recorded hits by grenade fragments provide a small basis for comparison, but their mortality is significantly higher than that for the 205 hits by Japanese grenade fragments." | B | **sound but wide**. The top is held up by 19 hits; the text supports a band 0.03-0.30 only if the pack's grenades are taken as US-type. A narrower band needs German stick-grenade data, which no source here gives. |
| survivor wounds: lower limbs | 0.35-0.50 | Reister T45: 41.5 % | Reister, *Battle Casualties and Medical Statistics* (1973), Table 45 "Percent distribution for anatomical location of wounds, by category of casualty, U.S. Army, World War II and Korean War", WWII nonfatal: "Lower extremities 41.5"; note: "Excluded are cases where the specific anatomical location of wounds was not recorded or was unknown." | B | **measures a different mix.** Table 45 is all agents (shell and mortar fragments dominate WWII wounds: T40, small arms 19.7 % of nonfatal wounds); the scenarios' wounds are mostly bullets and grenades. B&D p. 168 on Table 74: "Table 74 reveals an excess of bullet hits in the chest and a deficit in the extremities, particularly the lower extremities." So for a bullet-dominated fight the lower-limb share should sit at or below 41.5 %; the band 0.35-0.50 is centred correctly for all agents but its top is too high for bullets. No change proposed (B&D give ratios to expectation, not shares one can quote as a range). |
| survivor wounds: upper limbs | 0.20-0.33 | Reister T45: 26.6 % | T45: "Upper extremities 26.6". | B | **sound** (all agents; same caveat: B&D T74 deficit of bullet hits in the extremities). |
| survivor wounds: head, face, neck | 0.08-0.22 | Reister T45: 7.4 + 7.6 (+ neck) | T45: "Head 7.4", "Face 7.6", "Neck 1.6": together 16.6 %. B&D p. 168 footnote: "Rifle bullets made head hits 29 percent of the time, machine gun bullets 39 percent, and all others 24 percent" (Bougainville, all hits, not survivors). | B | **sound** (16.6 % inside; the top allows for aimed bullet fire). |
| survivor wounds: thorax | 0.05-0.13 | Reister T45: 8.3 % | T45: "Thorax 8.3". B&D T74: an excess of bullet hits in the chest. | B | **sound**, top could be argued higher for bullets; no figure to quote. |
| survivor wounds: abdomen | 0.04-0.11 | Reister T45: 6.9 % | T45: "Abdomen 6.9". | B | **sound**. |
| share of hits under 183 m | 0.65-0.95 | ORO-T-160 p. 8: ~80 % of effective fire < 200 yd | ORO-T-160 pp. 7-8: "For attack and defense in European actions, it was found that about 80 percent of effective rifle and LMG fire takes place at less than 200 yd and 90 percent at less than 300 yd, according to the estimates made by the men interviewed." | C (interview estimates; British AORG ETO, ORO Korea) | **measures another quantity.** The source is where *fire* is delivered, by the firers' own estimate; the band counts *hits*. Hits fall closer than fire (hit probability falls with range: ORO Table 1), so the share of hits under 200 yd should be at least the share of fire, ~0.8. The band's low end (0.65) is below what the source implies; the top is fine. Not proposed as a change (the step from fire to hits is an inference, not a quotation); recorded for the coordinator. |
| share of hits under 274 m | 0.80-1.00 | ORO-T-160 p. 8: ~90 % < 300 yd | as above, "90 percent at less than 300 yd"; Korea: "87 percent said that at least 95 percent of all their firing was done at targets within 300 yd range (day time offensive fighting)". | C | same: **another quantity**, and the low end 0.80 is under the ~0.9 the source gives for fire. |
| rifle Ph/P(hit), lowest and highest over 50-400 yd | 15-100 | Rowland 1986 via Dupuy | Dupuy (1990 MORS talk, posted by the Dupuy Institute 12 Oct 2017, "Military History and Validation of Combat Models"): "there is an additional degradation of performance by a factor ranging between 10 and 7", after "a comparable built-in degradation to allow for the difference between field conditions and proving ground conditions" (no figure for the latter). | C (secondary; Rowland's RUSI article not read) | **too wide / not reached at primary.** Combat is 7-10 x below field exercises; exercises below range firing by an unstated factor. 15 needs an exercise:range factor of only 1.5-2; 100 needs ~10-14. The band is the product of one sourced factor and one unsourced one; it cannot be narrowed without Rowland's article. |
| small-arms rounds per small-arms hit | 75-300 | Rowland via secondary, unverified (D) | docs/03 row 18: Salt, attributed to Rowland, seen via a blog; "ammunition-load assumptions are Salt's, not Rowland's". | D | **unsourced** at primary. Keep as a tripwire only. |

The ORO range-trial table (`[oro_ph]`, Table 1) is a component input, not a band; it was checked in
docs/03 row 5 and is not audited here.

### 3.2 The field-engineering drills (no enemy)

Drills test a technique against a manual's or an estimate's time, not a battle. They were audited
for whether a source stands behind the number; none of them can be overfit to a battle.

| Band | Range | Source as cited | Finding | Grade | Verdict |
|---|---|---|---|---|---|
| drill-wire-bangalore: time to a gap 60 m off | 60-240 s | docs/20 §6: approach ~40 s, placing 20-60 s, fuse ~15 s ("FM 5-250 / OSI as quoted; times D") | The Bangalore's gap width is from FM 5-250 and the OSI data sheet (docs/20 §2 table, grade B); the times are estimates. | D | **unsourced** (times). A period figure would be the Engineer School's or a 1944 training memorandum's time to place a two-section torpedo; not found. |
| drill-wire-cutters: time to a cut lane through a 3 m double apron | 180-600 s | docs/20 §2: 1-3 man-minutes a metre of belt by hand (estimate) | docs/20 §2: "The crossing, catching and cutting rates have no source found (grade D estimates...)". | D | **unsourced**. |
| drill-wire-cutters: share through the wire | 0.6-1.0 | a drill without enemy | a sanity check of the movement, grade T | T | **sound as a tripwire** (not a source band). |
| drill-mine-lane: time to sweep 1.5 x 40 m | 900-2700 s | docs/20 §5: 100-200 m2/h a detector team (C/D) | the rate is cited C/D in docs/20 without a page; 60 m2 at 100-200 m2/h is 18-36 min, so the band follows from the cited rate. | C/D | **sound arithmetic, rate not reached** at primary (TM 5-325 / FM 5-31 1943 would give it). |
| drill-mine-lane: men hurt by mines in a swept lane | 0-0.3 | docs/20 §4 | qualitative ("walked without loss as a rule"), no page. | D | **unsourced** but harmless (expects ~0). |
| drill-mine-blunder: men hurt walking into an unmarked field | 0.5-4 | docs/20 §3: P(meet) = 1-exp(-rho w L), "the first blast stops the rest (FM 5-31, 1943)" | a computation from the field's own density, not a record. | D | **sound as a model check**, not a source band. |
| drill-wire-shelling-1916 (1916 pack, listed here with the drills): lanes cut in 100 m by 600 18-pdr HE | 15-60 | SS 98/5 (June 1916): ~6 rounds a yard at 1800 yd | see §4.3. | C | see §4.3. |
| drill-wire-shelling-1916: share through | 0.75-1.0 | drill without enemy | T | T | **sound as a tripwire**. |

### 3.3 Lanzerath ridge, 16 December 1944 (`lanzerath`, `lanzerath-real`: the same bands)

Sources reached: Della-Giustina, "The Heroic Stand of an Intelligence Platoon", *MIPB* 1996
(https://irp.fas.org/agency/army/mipb/1996-1/delagius.htm, not paginated); Cole, *The Ardennes*
(CMH 1965) ch. V (https://www.ibiblio.org/hyperwar/USA/USA-E-Ardennes/USA-E-Ardennes-5.html).
Wijers (2009) not reached.

| Band | Range | Source as cited | What the source says | Grade | Verdict |
|---|---|---|---|---|---|
| frontal assaults fail | 0.8-1.0 | docs/03 V1: three frontal attacks failed | MIPB: "The Germans attempted three separate concerted assaults at Lieutenant Bouck's positions and the Americans repulsed them each time"; then the dusk flank move: "about 50 paratroopers flanked the platoon's position and were quickly inside the perimeter." Cole gives no count of attacks and no losses; he calls it "the 30-man I and R Platoon" (p. 85), MIPB "the 18 men". | C (MIPB: a secondary article from veterans' accounts and Finch & Mordica 1992) | **sound**. The three failures are in the text; the position fell to a flank move, not a frontal one. |
| attacker/defender losses | 4-100 | docs/03 V1: Wijers 92 German vs ~15 US over the whole day | MIPB, US: "Only one soldier had been wounded" during the day; at the end Bouck and his foxhole mate wounded; "Every platoon member became a prisoner, except one who was killed in action." German: "The 18 men of the I&R platoon had inflicted between 400 and 500 casualties" (inflated). Wijers' "16 killed, 63 wounded, and 13 missing" (p. 87) only as cited by Wikipedia, not verified. The "~14 of 18 wounded" is Wikipedia's, uncited. | C (US side), D (German: Wijers not reached) | **sound** (the ratio is at least 4 on any reading: 92 : 15 = 6, 92 : 4 = 23, 400 : 4 = 100), **too wide** at the top. A whole-day ratio over a 30-min run is acceptable for a ratio but not for absolute losses (no absolute band exists). The source string should not say "~15 US" as if sourced. |

Unused sourced quantities: the field "over a hundred yards long and bisected by a fence"; the
automatic weapons "zeroed ... on the fence line which ran parallel to their location" (MIPB): a
check that the defenders hold fire to the fence. MIPB does not give the fence's height or wire;
the "4-foot barbed wire fence" in docs/03 V1 is Wikipedia's, not MIPB's. Cole: the radio link
failed "less than an hour" after 1140; "by dusk had troops in Lanzerath" (p. 90).

### 3.4 Brécourt, 6 June 1944 (`brecourt`)

The sources and the layout are in docs/39 (read it first). No long narrative (Ambrose, Winters
2006, Alexander, Marshall's *Night Drop*) was reached as text; the contemporary DSC citation and
Marshall's unit study were, and the excavation's public summary (Utah Beach Museum, 2026).

| Band | Range | Source as cited | What the sources say | Grade | Verdict |
|---|---|---|---|---|---|
| attacker takes the position | 0.5-1.0 | guns 1-3 by Winters' group | later accounts (Ambrose, Winters 2006, the museum): three guns by Winters' group, the fourth by Speirs'; the DSC citation (1 July 1944): "putting out of action two guns of the battery of four ... He returned with tank support and the remaining two guns were put out of action"; Marshall (RUS 3): tanks "brought the battery under fire and destroyed it". | A (DSC), C (later) | **sound as a band**; the success condition behind it (three guns in 30 min) takes the later version and a tighter time than any source (docs/39 §6.5-6). Not a band change: a condition the coordinator should look at. |
| US incapacitated (of 13) | 2-8 | 4 killed, 2 wounded of 13-18 | the 4 killed and 2 wounded include Speirs' party at gun 4 (Houck, a D Co man killed, a D Co man wounded), which the scenario leaves out; Winters' group: Halls and Hill killed, Wynn wounded (C); Winters 2004: "with the loss of only one man". | C | **measures something not modelled**: proposed 1-5 for Winters' group of 13. |
| German incapacitated (of 53) | 15-40 | ~20 killed, 12 captured (Wikipedia, D) | 15 (Ambrose and Winters as cited; mvtdday) or 20 (Wikipedia; beachesofnormandy) killed, 12 prisoners, "many more injured" (mvtdday), of ~50-60; gun 4's share (Speirs) included. | C/D | **sound** (wide enough to take the gun 4 share out); the grade stays D-C until Ambrose is read. |
| defender/attacker losses | 2-15 | ~32 German vs 6 US | 27-32 : 6 with Speirs; without him ~20-28 : 1-3. | C/D | **sound**. |

Unused sourced quantities (docs/39): the covered approach "to within 50 metres of Gun #1"; a second
MG 42 ~80 m east of gun 2; gun 1 within ~15 min of the base of fire, gun 2 by ~30 min, gun 3 at ~60
min (a guide's reconstruction, C); an ammunition run back to Le Grand-Chemin; 12 prisoners.

### 3.5 Singling, 6 December 1944 (`singling`, half scale, "the run covers the first hour")

Source reached: *Small Unit Actions* (War Department, 1946), "4th Armored Division at Singling",
https://www.ibiblio.org/hyperwar/USA/USA-A-Small/USA-A-Small-4.html (pages as printed there).
The totals, p. 210: "All 4th Armored Division units directly involved suffered a total of 22
casualties, of which 6 were killed; they lost 5 medium tanks. Known enemy losses were 2 Mark V
tanks and 56 prisoners." These cover the whole day, from 1015 ("Before the attack at 1015 ...",
p. 185) to the withdrawal after dark. The tanks, in the order the text gives them: (1) Farese,
2d Plt B/37th, soon after entering: "hit three times by armor piercing shells and immediately was
set on fire. Lieutenant Farese and his loader ... were killed. The gunner ... slightly wounded"
(p. 187); (2) Hauptman: "A German AP shell hit the crest ... ricocheted ... into the right side of
Hauptman's turret. His loader ... was killed" (p. 201); (3) Hayward: "hit four times and the tank
began to burn. Gunner ... and the bowgunner ... were killed; Hayward and his loader ... were
wounded" (pp. 201-202), "early in the afternoon" (p. 208); (4) Goble, later in the afternoon: "The
first round set it on fire and wounded Goble and his gunner" (p. 205); (5) Gray, C/8th Tank Bn
(the relief, not Team B), after ~1400: "The gunner ... was killed. Gray, seriously wounded"
(pp. 206-207). All six US dead are tank crewmen.

| Band | Range | Source as cited | What the source says | Grade | Verdict |
|---|---|---|---|---|---|
| the village is not cleared | 0-0.3 | docs/13 §6.1 | p. 179: "Combat Command A attacked Singling and secured the southern and eastern portion of the town"; the west end held by the Germans; withdrawal ordered. | B (Third Army combat-interview team; official) | **sound**. |
| US mediums lost (of 7) | 1-4 | 5 historically, 4 of Team B, halved | the five above, over the whole day; in the first hour only Farese's tank (1 of 14, i.e. 0.5 at half scale). | B | **measures something not modelled (time span)**: the band is the whole day's loss on a one-hour run. Either the run covers the day, or the band is the first hour's: 0-2 at half scale (proposed, docs/panel/bands-proposed.toml). |
| German AFVs lost (of 3) | 0.5-2 | 2 Panthers, 1 SP crew driven out, halved | Fitzgerald (1st Plt) destroyed both Mark Vs, one "at point-blank range"; a third Mark V at ~800 yd shrugged off 75 mm and 76.2 mm rounds "off the front armor plate" (p. 205); the bazooka "launched five rounds in turn at the SP. Only the last hit, and it did no more than knock a fragment off the right side of the turret. It did, however, cause the crew to jump out, and two were shot." Times: not given to the hour; Fitzgerald's kills read as later in the day. | B | **sound in count, time span uncertain** (whole day). |
| share of vehicles lost to infantry AT | 0-0.25 | the source mentions no Panzerfaust | "Panzerfaust" does not occur in the chapter; the US tanks fell to AP fire from tanks, an SP or an AT gun (pp. 187, 201, 205, 207). | B | **sound**. |
| US men incapacitated | 5-20 | 22 (6 killed), halved | 22 over the day (p. 210). First hour: not given (Farese's crew: 2 killed, 1 wounded, plus infantry losses not timed). | B | **measures something not modelled (time span)**: half the day's 22 is 11, but a first-hour count cannot be read from the text; no change proposed. |
| crewmen hit per vehicle lost | 0.4-2.0 | docs/13 §4.2, §6.1: about one crewman per tank lost | crewmen hit in the five tanks: 3, 1, 4, 2, 2 = 12 in 5 tanks, 2.4 a tank (pp. 187, 201-202, 205, 206-207); every US killed was a crewman. | B | **wrong**: the source gives 2.4 (single tanks 1-4). Proposed 1.5-3.5. (The "about one" of docs/13 §4.2 is a general figure; this band names Singling as its source.) |
| Germans who gave themselves up | 5-40 | 56 historically, halved | 56 (p. 210), most in the morning soon after entry: 11 at two pillboxes south of the town; 12 from the valley pillbox; "28 German enlisted men and 2 officers" from a cellar (Scharz's squad); one to a tank; "the last prisoner of the day" during the withdrawal. | B | **sound** (and fits the first hour better than the tank bands do). |

Unused sourced quantities: 107 rounds of HE and 131 of smoke before 1015 (p. 185); the German
battalion "150-200 men" and at the farm "at least three Mark V tanks, two SP guns, one towed
antitank" gun; the Panther that took 75 mm and 76.2 mm hits on the front at ~800 yd without
effect (a frontal-armour check); the bazooka's 5 rounds for 1 hit on the SP (a misfire on the
second bazooka); Farese's tank hit three times, Hayward's four times (hits to a kill).

### 3.6 Kommerscheidt, 4 November 1944 (`kommerscheidt`, `kommerscheidt-real`: the same bands; run 60 min)

Source reached: MacDonald and Mathews, *Three Battles: Arnaville, Altuzzo, and Schmidt* (CMH
1952), "Action at Schmidt (4 November)", pp. 295-322,
https://www.ibiblio.org/hyperwar/USA/USA-SS-Three/USA-SS-Three-III-3.html; Map X ("Defense of
Kommerscheidt, 4 November 1944").

The attack: p. 307: "Then, about 1400, at least five enemy tanks, [n. 16] accompanied by a small
force of infantry, attacked from the wooded draw on the southeast." N. 16: "If later claims of
enemy tanks destroyed are correct, there were probably more than five which entered this
battle." P. 309: "the German assault was stopped about 1600." The claims, p. 308: "The tankmen
pulled their Shermans up on a slight rise and fired at the enemy tanks, Fleig claiming two of the
attackers knocked out and his companions a third"; Fleig's Panther "At a range of 200 to 300
yards ... Three more rounds in quick succession tore into the left side of the Panther's hull,
setting the tank afire and killing all its crew"; and "a P-47 airplane roared down and dropped two
bombs. The first German tank was so damaged by the bombs that it could not move, although it
still continued to fire. Sergeant Kudiak finished it off with one bazooka rocket"; the air unit
"claimed one armored vehicle destroyed and two damaged". P. 309: "they had knocked out at least
five German tanks without losing one of their own three."

| Band | Range | Source as cited | What the source says | Grade | Verdict |
|---|---|---|---|---|---|
| the village holds | 0.5-1.0 | held that day (lost 7 Nov) | "the German assault was stopped about 1600" (p. 309); "Companies A and D and three tanks and the remnants of the 3d Battalion had managed to hold in Kommerscheidt"; lost after the attack of 7-8 Nov (ch. III-6). | B | **sound**. |
| German tanks lost (of 5) | 1-6 | ">= 5 knocked out (claims, some by air and artillery, which are left out)" | five claimed: three by the Shermans from the rise (claims), Fleig's Panther (described in detail), one by bombs and a bazooka together. None by artillery alone. The bands' "some by air and artillery" is half wrong: one claim is shared with a P-47, none is artillery's. | B for the account; the kills are claims | **too wide at the top / source string wrong**. The scenario has five; 6 cannot be reached. The ground-only claims are four, one of them shared with the air: 1-5 spans "the tank claims are inflated" to "all five as claimed". Proposed 1-5 with the corrected source. |
| US tanks lost (of 3) | 0-3 | "none of the three lost that afternoon" | "without losing one of their own three" (p. 309). Five more Shermans of A/707th were disabled on the Kall trail that morning (mines, thrown tracks, shellfire: p. 304), none at Kommerscheidt. | B | **too wide to test anything**: 0-3 of 3 admits every outcome, including all three lost against a source that says none. Proposed 0-1 (one loss allowed for one historical case). |

Time span: the fight ran from about 1400 to about 1600 (pp. 307, 309); the 60-min run is half of
it. Unused sourced quantities: Fleig's Panther duel at 200-300 yd, two HE hits without effect then
AP (four rounds) to a kill; the German tank that came "within twenty-five yards of a stone building
in the southern edge of town" (p. 308); the German tanks "standing out of effective bazooka range
and firing round after round into the foxholes" (p. 307): a behaviour check; 229th FA fired at least
462 rounds 1000-1700; Company I "about seventy-two men", Company M's mortars "without ammunition";
German side (Map X / the German account cited in the book): 1055th Regt with tanks of the 16th
Panzer Regt, an attack that "penetrated only the southern edges of the village, which the
Americans had not occupied".

### 3.7 La Fière, 6 June 1944 (`la-fiere`; run 30 min)

Sources reached: Ruppenthal, *Utah Beach to Cherbourg* (CMH 1947) p. 39,
https://www.ibiblio.org/hyperwar/USA/USA-A-Utah/USA-A-Utah-2.html; Dolan's letter to Gavin, 23
March 1959 (Cornelius Ryan papers, Ohio University, box 7 folder 52; transcription at
fromthepage.com, letter pp. 4-6). Marshall, *Night Drop*: not reached.

| Band | Range | Source as cited | What the source says | Grade | Verdict |
|---|---|---|---|---|---|
| the bridge holds | 0.5-1.0 | Marshall; Dolan | Ruppenthal p. 39: "Company A's road block covered by bazooka men stopped the attack, destroying both tanks." Dolan: "this bridge was held by Company 'A' from the time of its capture on 'D' Day." | A (Dolan), B (Ruppenthal) | **sound**. |
| French tanks lost (of 3) | 1.5-3 | Dolan: all three (two by bazookas, the third by the 57 mm) | Dolan: "They attacked with three tanks ... The first tank received several direct hits. The treads were knocked off, and within a matter of minutes it was on fire. Then they went to work on the second tank, and within about 30 seconds, it was on fire ... The 57MM during this time was firing and eventually knocked out the last tank." Ruppenthal: "Two German tanks attempted ... destroying both tanks." | A / B, disagreeing on the number | **sound**: 1.5-3 spans Ruppenthal's two and Dolan's three. The source string should name the disagreement. |
| run limit 30 min ("beaten off within the hour") | | docs/21 §6 | Dolan describes minutes; no clock time; times of 1600 or ~1700 for the attack are secondary only (as cited, not verified). | | an inference, harmless. |

Unused sourced quantities (Dolan): the 57 mm sited "about 150 yards from the bridge" half an hour
before the attack; "three bazooka teams" on the bridge; the tanks "within 15 or 20 yards of each
other, the third was back about 50 yards"; the bazookas rose "When the lead tank was about 40 or
50 yards away from the bridge"; the second tank on fire "within about 30 seconds". These are a
ready-made held-out check of the bazooka and AT-gun rules (ranges at first shot, the order of
kills).

### 3.8 Omaha, Dog White, C/116th (`omaha-dog-white`; run 60 min)

Source reached: *Omaha Beachhead* (CMH 1945), https://www.ibiblio.org/hyperwar/USA/USA-A-Omaha/USA-A-Omaha-3.html
and -4.html. The Company C passages are on pp. 50-51 and 59-62; pp. 99-103 (cited by two bands)
are "Afternoon on the Beach" and Colleville and say nothing of Company C.

P. 50: "Company C came in at 0710 a thousand yards east of the Vierville exit ... behind the
four-foot timber sea wall." P. 60: "From sea wall to the foot of the rise was only 150 yards, but
the flat ground, with patches of marsh near the hill, was nearly devoid of cover." P. 61: "Company
C's movement began about 0750. Across the promenade road ... was a double-apron wire entanglement.
Pvt. Ingram E. Lambert jumped over the wall, crossed the road, and set a bangalore torpedo. When he
pulled the friction igniter, it failed to act and Lambert was killed by a machine-gun bullet. The
platoon leader, 2d Lt. Stanley M. Schwartz, went over and fixed the igniter. The explosive blew a
large gap. The first man to try it was shot down ... After a delay of 5 to 10 minutes ... progress
was slowed by fear of mines." P. 62: "Company C had taken only half-a-dozen casualties after
leaving the sea wall."

| Band | Range | Source as cited | What the source says | Grade | Verdict |
|---|---|---|---|---|---|
| a gap blown in the wire on the road | 0.7-1.0 | pp. 55-61 | p. 61 as quoted. | B | **sound** (page: 61). |
| men hurt by mines | 0-0.5 | pp. 99-103 and the C/116th interview: the signed fields were bypassed | for Company C only "fear of mines"; the warning signs are the Rangers': "German warning signs enabled the Rangers to avoid a minefield from which engineers later took 150 mines." No mine casualty mentioned. | B | **sound in range, source string wrong** (pages, and the signs were the Rangers'). |
| time for half the platoon to reach the bluff foot | 600-1800 s | off the wall ~0750, on the bluff ~0810-0820 | 0750 is in the text; no time for Company C at the foot or the crest; "a delay of 5 to 10 minutes" after the gap; "By 0830 the last groups were leaving the sea wall" (the Dog White force as a whole). | B for 0750; the rest inferred | **sound as an inference** (150 yd with a 5-10 min halt at the gap; the whole force off the wall by 0830, 40 min after the start). The 0810-0820 is the C/116th interview's (dday-overlord.com transcription), not *Omaha Beachhead*'s; not re-checked. |
| platoon incapacitated (of ~44) wall to crest | 0-6 | the interview: ~5-6 of ~180, two killed crossing the road, two wounded in the marsh | p. 62: "only half-a-dozen casualties after leaving the sea wall" (the company); the text names Lambert killed and "The first man to try it was shot down". The road/marsh split is not in *Omaha Beachhead*. | B | **sound** (the company's six as the platoon's ceiling is generous; a platoon's share is 1-2); source string should cite p. 62 and drop the split, or cite the interview for it. |

Unused sourced quantities: Company C landed 0710 with "five or six casualties ... in disembarking
and getting across the open sand" (p. 50), "on a front of about a hundred yards"; the 5-10 min halt
at the gap after the first man through was shot; the Rangers lost "only eight men" on the same
ground; "upwards of 600 men went off Dog White" between 0800 and 0900 (p. 92).

## 4. The 1916 pack

### 4.1 The raid (`raid-1916`, an exercise on the Petite Douve pattern)

Sources reached: Nicholson, *Canadian Expeditionary Force 1914-1919* (official history, 1962),
reprint text https://archive.org/details/micro_IA40243314_3141, pp. 107-109 of the reprint (the
original's index: "model raid, 122-5"; the band's "p. 132" is neither); an RCR officer's diary
(https://regimentalrogue.com/rcr_great_war/rcr_offr_diary_1915_11.html); the 7th Bn's Operation
Order No. 59 only through a blog summary ("If Ye Break Faith", as cited, not verified). The 7th Bn
*Short History* was not re-read.

Nicholson: "five officers and 85 volunteers from the 7th Battalion (including 23 men to be in
reserve)"; the wire shelled from 9 a.m. on the 16th, and at night "another group completed
cutting the wire by hand where the guns had failed in their task"; "At the end of twenty minutes
the raiders withdrew, having killed or wounded an estimated thirty Germans ... they escorted with
them twelve prisoners"; "The 7th Battalion's only casualties had been one man accidentally shot
and killed and another slightly wounded." The same night the 5th Battalion's half of the double
raid failed: caught in wire in a water-filled moat, it withdrew "shortly before three" without
prisoners and without casualties. RCR diary: "killing about 40 of the enemy, it retired with 12
German prisoners. This was done with one casualty and that one accidental." Raids at large,
Nicholson p. 115 (reprint): "Between the middle of December 1915 and the end of May 1916, British
(including Canadian) forces carried out 63 raids in strengths of 10 to 200 men, of which 47
succeeded; of 33 German raids on the British front, 20 were successful."

| Band | Range | Source as cited | What the source says | Grade | Verdict |
|---|---|---|---|---|---|
| raid ends with the party back out | 0.5-1.0 | raid practice, withdrawal on the signal after 10-20 min (D) | both halves of the Petite Douve raid came back (the 7th after twenty minutes; the 5th "shortly before three" having failed at the wire). | B | **sound**; grade can rise to B (Nicholson). |
| prisoners taken per raid (mean) | 1-15 | 12 (7th Bn); failures took none | 12 and 0 on the same night; 47 of 63 British raids "succeeded" in Dec 1915-May 1916 (success not defined as a prisoner). | B | **sound, wide**. The "a third to a half taking no prisoner" of the validation comment is not supported: the one rate found is a quarter failing (16 of 63), and "failing" is not "no prisoner". |
| raiders incapacitated or taken (mean share) | 0-0.25 | 1-2 of ~65; heavier losses common (D) | 2 of 85 (7th), 0 (5th). No source found for raiders' losses in general (Ashworth, SS 107 not reached). | B for the two raids; D for the top | **sound at the bottom, unsourced at the top**. The source string's "~65" is the blog's "less than seventy" in no man's land; Nicholson's 85 includes the reserve. |

Unused sourced quantities: the guns cut the wire only in part and hand-cutters finished it (a
check for the wire drill: shelling alone not enough); the German counter-attack "forty minutes
later", met by artillery; the 5th Bn's failure at a moat (an obstacle check). Note: Nicholson's
"thirty" Germans are killed *or wounded*; "about 40 killed" is the RCR diary's, not the 7th's.

### 4.2 Flers, D1 at Hop Alley, 15 September 1916 (`flers-d1-1916`)

Sources reached: the Landships narrative after Pidgeon (1995)
(https://sites.google.com/site/landships/home/narratives/1916/15-september-1916-supporting-14th-division);
the Tank Museum (https://tankmuseum.org/article/first-tank-action). Pidgeon, Miles (1938) and the
KOYLI war diary: not reached (docs/33 keeps them back to test the result).

Landships: "765 started five minutes late at 5:15am, and advanced on Delville Wood with the KOYLI
advancing down a communication trench behind it. The tank reached Hop Trench, the Germans fled at
its approach and were shot down by the tank's MGs. The tank then advanced on Ale Alley and cleared
it too. When the main attack started at zero the tank set off with the infantry but after 300 yds
... was hit by a shell which broke the left track." The Tank Museum's own text: "hit by artillery
fire and knocked out"; "own artillery" is the family's account (Mortimore's daughter).

| Band | Range | Source as cited | Finding | Grade | Verdict |
|---|---|---|---|---|---|
| Hop Alley taken | 0.5-1.0 | Landships after Pidgeon | as quoted. | C | **sound**. |
| German garrison hit, broken or taken (of 31) | 5-31 | "fled and were shot down"; numbers not given (D) | no count in any text reached. | D | **unsourced** in number (qualitatively: most of the garrison gone). |
| KOYLI bombers hit or broken (of 41) | 0-15 | no figure found | none found. | D | **unsourced**. |
| D1 knocked out by the garrison | 0-0.25 | armour proof against ball; stopped by a shell later | as quoted: the shell came 300 yd into the main attack, after Hop Alley. | C | **sound**. |

Unused: planned start 5:10, Hop Alley at 5:30, zero 6:20 (Landships): about 15-20 min for the tank to
reach and clear the pocket, a timing check.

### 4.3 The wire drill (`drill-wire-shelling-1916`)

The band cites SS 98/5 (June 1916), not reached. The nearest text reached is the artillery notes in
Monash's files for June 1916 (AWM, https://transcribe.awm.gov.au/transcription/item/rcdig0000613-5):
"It is now generally agreed that 18-pdr. shrapnel is the most effective projectile"; "The best
ranges have been found to be from 1800 yards to 2400 yards"; "5 or 6 rounds per yard are then
required for an entanglement 10 yards deep"; and "Experiments with H.E., whether burst on graze or
with No. 100 delay action fuse, have given practically no effect"; "N.B. These notes are not
official."

| Band | Range | Source as cited | Finding | Grade | Verdict |
|---|---|---|---|---|---|
| lanes cut in 100 m of belt by 600 rounds of 18-pdr HE | 15-60 | SS 98/5: ~6 rounds a yard at 1800 yd cut a belt | the rate (5-6 a yard at 1800-2400 yd, belt 10 yd deep) is for **shrapnel**; HE "practically no effect". | C (unofficial notes of the time; SS 98/5 itself not reached) | **wrong for the munition**: the band applies a shrapnel rate to HE. Either the drill fires shrapnel and the band stays, or the band for HE is near nothing (proposed: 0-10, with the alternative stated). |

## 5. The napoleonic pack

### 5.1 Maida, 4 July 1806 (`maida-1806`)

Sources reached: Oman, *Studies in the Napoleonic Wars* (1929), "The Battle of Maida", pp. 37-69,
tables pp. 70-72 (https://archive.org/details/studiesinnapoleo0000unse_b4q8; the p. 70 table read
on the page image); Fortescue, *History of the British Army* vol. V (https://archive.org/details/bwb_KV-186-310),
pp. 346-354; Bunbury, *Narratives of Some Passages in the Great War with France* (1854)
(https://archive.org/details/cu31924024332912), pp. 244-245; Guthrie, *Commentaries on the Surgery
of the War* (6th ed. 1855) §23 (https://www.gutenberg.org/ebooks/65622). Hopton (2002): only as
cited by J. R. Arnold (Napoleon Series), not verified.

Oman p. 54: "The French received three volleys, at 150 yards, 80 yards, and 20 yards. The first
laid low almost the whole first line, but the mass still came on. The second tore well into the
heart of the disordered crowd... The third turned the whole to flight." Fortescue p. 347: "At a
range of one hundred and fifteen yards Kempt poured in his first volley ... at eighty yards' range
the British delivered their second volley... Biding his time until the French were within thirty
yards, Kempt gave the word to fire, and a third volley sent almost every Frenchman flying back."
Reynier's dispatch (Oman p. 54): "when the columns were only fifteen paces from the hostile line
and could have broken it by one more thrust, the soldiers of the 1st turned their backs and ran to
the rear all together." Oman p. 57: "of 1,810 present at Maida only 953 were under arms when the
next regimental muster was taken a month later. Four hundred and thirty were prisoners, four
hundred and twenty-seven were killed or wounded there—176 of the former, 254 of the latter
apparently" (176 + 254 = 430: Oman's own arithmetic slips); the 1,810 is the p. 71 table ("Total at
Maida 1,810"), not p. 72. Oman p. 70 table: the light battalion (25 officers, 510 men) and the
flankers of the 1/35th (8, 151): 694; killed 1 + 7, wounded 1 + 42: 51. Fortescue p. 348: the 1st
Light "had lost nearly nine hundred men in killed, wounded, and prisoners". Guthrie §23: Kempt "has
assured me that no charge with the bayonet took place, the French being killed in line by the fire
of musketry." Bunbury p. 245: "the rest of the enemy's brigade broke before their bayonets
crossed." Oman p. 57: "a few desperate men staggered on to cross bayonets ... There is said to
have occurred in this quarter a little of that rarest of things in the Napoleonic Wars—bayonet
fighting."

| Band | Range | Source as cited | Finding | Grade | Verdict |
|---|---|---|---|---|---|
| attacker breaks | 0.6-1.0 | one case; Muir | every account: the 1er Léger broke. | B (Oman, Fortescue), A (Bunbury, eyewitness) | **sound**. |
| sustained melee | 0-0.2 | Bunbury p. 245, Oman p. 57, Fortescue p. 347; Guthrie | as quoted: at most a few men crossed bayonets at one end; Fortescue pp. 353-354 calls the crossing of bayonets "at best doubtful". | A/B | **sound**. |
| volleys before the break | 2-4 | three (Oman p. 54, Fortescue p. 347) | three in both. | B | **sound**. |
| range of the first volley | 90-150 m | 115-150 yd | Fortescue 115 yd (105 m), Oman 150 yd (137 m). | B | **sound**; the two authors disagree and the band spans both (say so in the source). |
| gap at the break | 10-35 m | 20-30 yd; Reynier's 15 paces | third volley at 20 yd (Oman, 18 m) or 30 yd (Fortescue, 27 m); Reynier's 15 paces (~11 m). | B, A (Reynier) | **sound**. |
| defender killed and wounded, share | 0.03-0.15 | 51 of ~694 (Oman p. 70) | 51 of 694 = 0.073 (table read on the page image). Oman p. 64: "fifty-nine killed and wounded, including the Corsicans"; Fortescue p. 348: "hardly lost fifty". | B | **sound**. |
| attacker killed and wounded, share | 0.15-0.35 | ~427 of 1,810, Oman pp. 57-62, table p. 72 | 427 of 1,810 = 0.24, from a muster a month later (stragglers, and men hit in the pursuit, included); Fortescue's "nearly nine hundred" includes prisoners. | B | **sound**; the time span (battle plus a pursuit "for a mile or more") is wider than the firefight, which the band's width allows. Cite p. 71 for 1,810 (proposed). |
| loss ratio, K+W | 4-20 | ~427 : 51 | 8.4. | B | **sound**. |

The formation (not a band, but it decides the scenario): Oman p. 53, "two heavy columns of 800 men
each, drawn up in column of companies ... The front of each was not more than sixty yards", and
Fortescue p. 347, "in columns of companies three ranks deep", against Bunbury p. 244, an
eyewitness on the staff: "Their 1st Légère (three battalions) led on by General Compère...
advanced in line upon the brigade of British Light Infantry", and Hopton (as cited): "General
Compère's brigade formed into line to attack Kempt's Light Battalion." Oman himself, in "Column and
Line in the Peninsular War", writes "column of divisions". Both formations are attested by sources
of standing; a scenario that fixes one should say so, and the bands above hold either way.

Unused sourced quantities: Acland's brigade against the 42nd opened at 300 yd, two volleys (Oman
p. 58, Fortescue p. 348); Cole came into action 20 minutes after Kempt (Oman p. 59); the 78th's
close fight lasted "ten minutes" (Oman p. 59); prisoners 430 of 1,810 (0.24), taken in the pursuit;
Oman's "only 240 French could fire" from the column front (p. 53).

### 5.2 Hougoumont, 18 June 1815 (`hougoumont-1815`, `hougoumont-1815-wall`)

Source reached: Siborne, *History of the War in France and Belgium in 1815*, 3rd ed. (1848), ch. X
(https://archive.org/details/HistoryOfTheWarInFranceAndBelgiumIn1815_3rdEdition). The passages
are on **pp. 234-238**, not 375-379 as every band cites (the 2nd ed. 1844 vol. I has them at
pp. 384-389). All six quotations of the bands are in the text, word for word:
p. 236 "they soon drove the Nassau battalion and Hanoverian riflemen before them"; p. 236 the
Guards light companies "blazing away in the very faces of their opponents, whose further advance
they completely checked"; p. 237 "Retiring from tree to tree, and frequently hazarding a bold and
obstinate stand, by which they suffered most severely, they at length withdrew"; p. 237 "A deadly
fire bursting forth from the loop-holes and platforms along the garden-wall, which was parallel
to, and about 30 yards distant from, the hedge, laid prostrate the leading files"; p. 237 "Not
venturing upon an escalade, they were forced to take advantage of such cover as was afforded by
the hedge and trees, whence they kept up a popping fire, though at fearful odds with opponents so
well concealed by the wall". The time: "about half-past eleven o'clock" (p. 234). The garrison
(p. 210): the four light companies of Cooke's division, "the 1st battalion of the 2nd regiment of
Nassau, a company of Hanoverian field-riflemen, and a detachment of a hundred men from the
field-battalion Lüneburg". No strengths by unit and no losses for the episode in Siborne; none
found in Glover's *Waterloo Archive* either.

| Band | Range | Source as cited | Finding | Grade | Verdict |
|---|---|---|---|---|---|
| hougoumont-1815: French get into the garden | 0-0.1 | p. 378 | p. 237 as quoted. | B (Siborne: built on officers' letters) | **sound**; page wrong. |
| hougoumont-1815: the wood garrison breaks | 0.5-1.0 | p. 376 | p. 236 as quoted. | B | **sound**; page wrong. |
| hougoumont-1815: sustained melee | 0-0.2 | pp. 376-378; estimate | fire only in the text; no melee. | B | **sound**. |
| hougoumont-1815: K+W ratio | 1.5-20 | p. 378; no figures | no figures. | D | **unsourced; too wide** to test anything. |
| hougoumont-1815: attacker K+W share (30 min) | 0.05-0.40 | no figure; Maida's 24 % as a scale | no figures. | D | **unsourced; too wide**. |
| hougoumont-1815-wall: French get into the garden | 0-0.1 | p. 378 | p. 237. | B | **sound**; page wrong. |
| hougoumont-1815-wall: sustained melee | 0-0.2 | p. 378 | p. 237: "Not venturing upon an escalade". | B | **sound**; page wrong. |
| hougoumont-1815-wall: attacker K+W share (20 min) | 0.05-0.40 | no figure | "laid prostrate the leading files": no figure. | D | **unsourced; too wide**. |
| hougoumont-1815-wall: K+W ratio | 2-30 | "at fearful odds" | no figure. | D | **unsourced; too wide**. |

Unused sourced quantities: the wall "about 30 yards distant from" the hedge (p. 237): a fixed
range for the wall fight, which the scenario's ground should match; the time ~11:30.

## 6. The 1973 pack: the Valley of Tears, 9 October 1973 (`valley-of-tears`, a 12-min slice)

Sources: Herzog, *The War of Atonement* (1975) pp. 111-113 and Kahalani, *The Heights of Courage*:
**not reached** (archive.org lending copies only; search-inside refused). Rabinovich, *The Yom
Kippur War* (2004): reached in a text without page numbers, so pp. 296-301 could not be checked.

Rabinovich: "The Kuneitra Gap was dark with armor... scores of tanks were moving doggedly forward.
The furthest were a thousand yards distant, the closest only fifty"; Ben-Hanan "saw a T-55 heading
towards him just fifty yards away"; a tank set ablaze "just forty yards" off. The Syrian force that
morning: "Syrian tanks in this sector now numbered 160, four times Ben-Gal's strength" (elements of
the 7th and 9th Divisions, a brigade of the 3rd Armored, "seventy tanks from the Presidential
Guard"). Afterwards: "In the valley lay 260 Syrian tanks as well as numerous armored personnel
carriers... which his brigade, and Nafshi's tanks, had stopped during the past four days." Israeli
counts: Rattes had "only seven of his thirty-five tanks remaining"; Kahalani could see "ten tanks"
behind the ramp; Zamir was down to "three tanks", then "two". The crisis has no clock time
("Hang on five minutes more"; "Just fifteen minutes"; over before "Close to noon").

| Band | Range | Source as cited | Finding | Grade | Verdict |
|---|---|---|---|---|---|
| Israeli defence holds | 0.75-1.0 | Herzog pp. 112-113; Bar-Joseph | held (Rabinovich). | C | **sound**. |
| Israeli tanks knocked out | 5-15 | Herzog pp. 111, 113: ~15 at the crisis, 7 left at the end | Herzog not reached. Rabinovich's "seven of his thirty-five" is Rattes's battalion, not the brigade: the band's "7 left" may be a misreading (not settled without Herzog). Losses in the 12-min slice: no source. | D | **not reached**; the mapping onto the slice is an estimate (D), as the band says. |
| Syrian tanks knocked out (of 60) | 20-45 | Herzog p. 113: ~30 by Ben-Hanan; 260 in the valley | Herzog not reached; 260 is the four days' total (Rabinovich). The scenario has 60 of the morning's 160. And (ledger S7) the scenario's end rule fires on 30 Syrian tanks out: the run stops at about the count the band measures. | D | **not a test while the end rule shares its count** (S7): the band cannot fail low and barely high. The end rule must come from the attacker's nerve (ledger S7) before this band means anything. |
| Syrian per Israeli tank lost | 2-6 | Herzog pp. 111-113; ~260 against 60-80 | 260 over four days (Rabinovich); 60-80 Israeli hit not reached. | D | **sound as an estimate**, same S7 caveat on the numerator. |
| median Israeli gun perforation range | 300-1500 m | Rabinovich pp. 300-301: 50-910 m; Herzog p. 111: 250-500 yd; p. 79: 1.8 km on 6 Oct. | Rabinovich in yards: 50-1,000 yd (46-914 m) for the whole Syrian mass when the Israelis opened fire on the 9th. A median above 914 m would put half the kills beyond the furthest Syrian tank. The 1.8 km of 6 October is another day. | C (Rabinovich), D (Herzog not reached) | **too wide at the top**: proposed 300-915 m. |

Unused: the Syrian strength of 160 tanks that morning (four times the brigade); the closest
engagements at 40-50 yd (Rabinovich): a check of the close fight from the ramps.

## 7. The 1863 pack: Little Round Top, 2 July 1863 (`little-round-top-1863`, `-real`: the same six bands)

Every band was written "from memory" (grade D). The primary texts were reached for this audit:
*Official Records*, Ser. I vol. 27 pt 1 (https://archive.org/details/warofrebellion271unit):
Chamberlain's report (No. 196, 6 July 1863, pp. 622-626), Rice's (No. 195, pp. 616-619), Barnes's
(pp. 603-604), the return of casualties (p. 179); pt 2 (https://archive.org/details/warofrebellion272unit):
Oates's report (No. 444, 8 Aug 1863, pp. 392-393), Campbell's for the 47th Alabama (No. 446,
p. 395); Oates, *The War Between the Union and the Confederacy* (1905), pp. 210-226
(https://archive.org/details/01897724.3053.emory.edu). Quotations are from the archive.org OCR,
read by a research sub-agent; the return's table (p. 179) is garbled in the OCR and was
rebuilt from its column sums (every column and regiment closes): check it on a page image before
quoting it as final. Desjardin (1995) and Pfanz (1987) were not read; they are no longer needed for
any band.

The forces as modelled: 342 of the 20th Maine in the nine companies of the line; ~575 Alabamians
(the 15th and part of the 47th).

| Band | Range | Source as cited | What the source says | Grade | Verdict |
|---|---|---|---|---|---|
| the 20th Maine breaks | 0-0.25 | Chamberlain; Oates; Pfanz: memory | Chamberlain p. 624: "Forced from our position, we desperately recovered it"; Oates 1905: "The Twentieth Maine was driven back from this ledge, but not farther than to the next ledge." Rice: "For above half an hour the struggle was desperate ... He then ordered a charge, and repulsed the enemy at every point." | A | **sound**; the regiment gave ground locally and recovered it: a break of the whole is what the band forbids, correctly. Source string to the OR (proposed). |
| 20th Maine killed and wounded, share | 0.18-0.42 | ~125 K, W and M of 386 (~32 %), Chamberlain 136: memory | Chamberlain p. 626: "We went into the fight with 386, all told — 358 guns." "The loss, so far as I can ascertain it, is 136 — 30 of whom were killed". Return p. 179 (1-3 July): killed 29, wounded 6 officers + 85 men, missing 5: 125. Barnes: "380 men and officers"; "30 ... killed, over 100 were wounded, but not one was taken a prisoner". Mid-fight, Chamberlain p. 624: "a third of my regiment lay just behind us, dead or badly wounded." | A | **sound**. K+W 120/386 = 0.31 (return); 136/386 = 0.35 (Chamberlain); of the 358 muskets 0.34-0.38. The return covers 1-3 July (the night advance up Big Round Top included: Barnes "1 officer mortally wounded and 1 man taken prisoner"), so the spur's own share is a hair lower. The band spans it with room for one case; only the source string and grade change (proposed). |
| Alabamians killed, wounded and captured, share | 0.20-0.50 | 15th ~170 of ~450 (Oates's return ~161): memory | Oates's report p. 393: "Recapitulation.— Killed, 17; wounded, 54; missing, 90; total, 161" (no strength in the report). Oates 1905: "less than four hundred officers and men who made that assault"; elsewhere "Its effectives numbered about five hundred"; the 47th: "seven companies ... an aggregate of but 154 men. Only four or five of these were killed and about twenty wounded"; "at least one hundred and twenty-odd of the Forty-seventh escaped." Campbell p. 395: "About one-third of the whole number of men were killed and wounded" (his 47th, seven companies in the fight). | A (report), B-ish (Oates 1905: a participant's memoir 40 years on) | **sound**. 15th: 161 of 400-500 = 0.32-0.40; 47th: ~25-34 of 154 = 0.16-0.22 (Oates) or ~0.33 (Campbell); together ~0.29-0.36. The "~450" and "~170" of the source string have no primary basis: fix the string. |
| Alabamians taken prisoner, share | 0.05-0.30 | ~85-100 of the 15th: memory | Oates 1905: of the 15th "the names were given of the captured without wounds, and there was a total of but eighty-four"; the report's "missing, 90" includes wounded left behind; the water detail ("two men from each of the eleven companies ... were captured, canteens and all") was lost before the fight. Chamberlain p. 625: "Four hundred prisoners ... mainly from the Fifteenth and Forty-seventh Alabama Regiments, with some of the Fourth and Fifth Texas"; Barnes: "368 prisoners"; and that night "we laid hold of 25 prisoners". | A / B | **sound**: 84-100 of ~550-650 = 0.13-0.18, inside. Chamberlain's 400 spans several regiments and the wounded; it is not a share of the modelled force. The two counts disagree by 4 to 1 and the band (to 0.30) leans toward Oates, which is right for the modelled force; say so in the source. |
| rounds fired per man by the 20th Maine | 30-65 | "60 rounds carried, 'utterly exhausted' at the charge" (Chamberlain; memory) | Neither "sixty rounds" nor "utterly exhausted" is in the OR report. Chamberlain p. 624: "to gather ammunition from the cartridge-boxes of disabled friend or foe on the field"; "our scanty ammunition snatched from the field"; "My ammunition was soon exhausted. My men were firing their last shot and getting ready to 'club' their muskets." Barnes: "Their ammunition was exhausted; they replenished it from the cartridge-boxes of the men lying around them, whether friends or foes, but even this resource soon failed them." Rice: "their commands were out of ammunition." | A (qualitative) | **unsourced in number**: the texts say every round carried was fired and more were scavenged, but no text reached gives the load. The range (30-65) cannot be checked; its low end (30) sits oddly with "exhausted" if the men carried 40 or more. Source string to be corrected (proposed); a period load (regulations' 40 in the box, plus any issue before the fight) would fix the range. |
| the 20th Maine charges | 0.5-1.0 | once, on the colonel's decision | Chamberlain p. 624: "It was imperative to strike before we were struck ... At that crisis, I ordered the bayonet"; "we made an extended 'right wheel'"; the men "sprang forward upon the enemy, now not 30 yards away." | A | **sound** (the 0.5 is a plausibility judgement, not a source figure; say so). |

Unused sourced quantities (each a held-out check): the firing range, "within a dozen yards"
(Chamberlain), "within 10 paces" four times (Barnes), "within a few yards" (Rice, the 44th NY and
83rd PA); the charge launched at "not 30 yards"; Oates first saw the Union line "within forty or
fifty steps"; the Alabamians' attacks: four (Barnes: "A second, third, and fourth time"), five
(Oates's report: "he charged me five times" is the Union counter-charges; Oates 1905: "five times
they rallied and charged us"); duration "for an hour the fighting was severe" (Chamberlain), "above
half an hour" for the crisis (Rice); Oates's enfilade forced a change of front "in less than five
minutes"; enemy in front of the 20th Maine: "One hundred and fifty ... killed and wounded", "50 of
the enemy's dead" buried; "300 stand of arms" taken; after the charge the regiment "deployed at
intervals of 5 paces" (Barnes); Oates's skirmish fire "two or three rounds" before his first charge.

## 8. Sourced quantities no band uses (free held-out checks)

Each is in a text reached for this audit (section given); none was used to set anything.

| Battle | Quantity | Source | Grade |
|---|---|---|---|
| La Fière | the bazookas rose with the lead tank at 40-50 yd; tanks 15-20 yd apart, the third ~50 yd back; the second tank on fire "within about 30 seconds" of the first; the 57 mm ~150 yd from the bridge got the third | Dolan 1959 (§3.7) | A |
| Kommerscheidt | Fleig's Panther duel at 200-300 yd: two HE hits without effect, then four AP rounds to a kill; German tanks fired from beyond bazooka range into the foxholes; the attack ~1400-1600 | Three Battles pp. 307-309 (§3.6) | B |
| Singling | crewmen hit per tank lost 2.4; a Panther's front proof against 75 mm and 76.2 mm at ~800 yd; the bazooka: 5 rounds for 1 hit (crew bailed out); 3 and 4 AP hits to burn a Sherman; most of the 56 prisoners in the morning | Small Unit Actions pp. 185-210 (§3.5) | B |
| Omaha, Dog White | off the wall ~0750; a 5-10 min halt at the gap after the first man through was shot; Company C's six casualties wall to crest; Rangers' eight | Omaha Beachhead pp. 50-62 (§3.8) | B |
| Lanzerath | the platoon's automatic weapons laid on the fence across a field "over a hundred yards long"; one man wounded before the dusk flank move | MIPB 1996 (§3.3) | C |
| Brécourt | the covered approach to within ~50 m of gun 1; a second MG 42 ~80 m east of gun 2; 12 prisoners; an ammunition run | docs/39 | C |
| Little Round Top | firing ranges "within a dozen yards" / "10 paces"; the charge launched at "not 30 yards"; Oates saw the line at 40-50 steps; 4-5 Alabamian attacks; "for an hour the fighting was severe"; 50 enemy dead buried, 150 K+W in front; 300 stand of arms | OR I/27/1-2, Oates 1905 (§7) | A |
| Maida | Acland's opening range 300 yd, two volleys; the 78th's close fight "ten minutes"; prisoners 430 of 1,810 (0.24) in the pursuit | Oman 1929 pp. 57-59 (§5.1) | B |
| Hougoumont | the garden wall ~30 yd from the hedge; time ~11:30 | Siborne 3rd ed. pp. 234-237 (§5.2) | B |
| Petite Douve | withdrawal at twenty minutes; the counter-attack forty minutes later; the 5th Bn's failure at a wire-filled moat (0 prisoners, 0 losses) | Nicholson (§4.1) | B |
| Raids at large | 47 of 63 British raids succeeded, Dec 1915-May 1916; 20 of 33 German | Nicholson p. 115 (reprint) | B |
| Wire cutting | shrapnel 5-6 rounds a yard at 1800-2400 yd for a 10-yd belt; HE "practically no effect"; little effect beyond ~3200 yd | AWM, Monash files, June 1916 (§4.3) | C |
| Valley of Tears | Syrian strength 160 tanks that morning; closest engagements 40-50 yd | Rabinovich 2004 (§6) | C |
| Wounds | bullet head hits 29 % (rifle), 39 % (MG), others 24 % (Bougainville); bullets over-represented in the chest, under in the lower limbs | B&D pp. 168 (§3.1) | B |

The first three (La Fière, Kommerscheidt, Singling) are the most useful: they test the anti-tank and
tank-gunnery rules at ranges and counts the sources give exactly.

## 9. Period maps and woods for today's real-ground scenarios (task 3)

**Little Round Top.** The Warren survey (surveyed 21 Oct 1868 to 23 Oct 1869 under G. K. Warren,
revised on the ground by P. M. Blake in May-June 1873; proof copy National Archives RG 77, ID
486117714, https://docsteach.org/documents/document/battle-field-gettysburg; derivatives at the
Library of Congress, e.g. Woeltje & Cutting 1888 "based on Warren's map", 1:12,000,
https://www.loc.gov/item/99448798, and the War Department 1895 edition, 1:23,000, at the Rumsey
collection) shows woodland, fields, fences, boulders and contours, with its own warning of "woods
cleared" since the battle. The Bachelder troop-position maps (1876, three sheets, 1:12,000, on the
Warren survey; e.g. https://purl.stanford.edu/bd755zv2383) cover both Round Tops on the second-day
sheet. What a scenario author must change from modern cover (sources: Tilberg's NPS "Vista Cutting
Project", https://www.npshistory.com/publications/gett/vista-cutting.pdf; Chamberlain's and Oates's
reports): (1) the **west face** of Little Round Top was open in 1863: "A year prior to the Battle ...
the entire western slope of Little Round Top had been cut clear of woods, with the exception of a
few scattered trees and light undergrowth" (Tilberg); the Warren map's "considerable growth of pine
and oak" there is regrowth by 1868-69, so do not copy Warren for the west face. (2) The **spur and
the saddle** where the 20th Maine fought were open woodland without understory, boulders and loose
stone: Chamberlain "rough, rocky, and stragglingly wooded ground" and "a smooth and thinly wooded
hollow" (OR I/27/1 p. 623); Oates 1905 "the woods being open without undergrowth" and first sight of
the line at 40-50 steps. Modern canopy and thickets (before the park's restoration since ~2000)
overstate the cover: model it as open oak wood with rocks, sight lines of tens of metres. (3) Big
Round Top's slopes: "a heavy growth of round leaf, oak and pine" (Tilberg after Warren). (4) The
east side behind the 20th Maine: a wall and a fence (Morrill's skirmishers), an open park of
ordnance wagons within 300 yd (Oates). The Little Round Top Cultural Landscape Report (NPS 2012,
https://www.nps.gov/gett/getinvolved/upload/FinalCLR_LittleRoundTop_AllSections-508.pdf, 54 MB) has
the vegetation chapter; it was not read (over the size limit here).

**Marsh Creek, west of Gettysburg** (the vedette scenario: the Chambersburg Pike crossing, Knoxlyn
Ridge). Only the 1858 Adams County map certainly covers it: G. M. Hopkins, *Map of Adams County,
Pennsylvania* (Philadelphia: M. S. & E. Converse, 1858), https://www.loc.gov/item/2004629149/ (a
tiled scan also at the Pennsylvania State Archives, Map #22). It gives roads, houses and owners'
names; county wall maps of this kind usually do not show woodland (not checked). Whether the Warren
survey and Bachelder's first-day sheet reach Marsh Creek (~4 miles west of the town) was not
confirmed; their western edge is probably near Herr Ridge. What to change from modern cover: remove
the subdivisions and the tree lines along US 30; treat the pike corridor between Marsh Creek and
Knoxlyn Ridge as farm fields with fences and farmsteads, placing woodlots from the 1858 owners'
pattern (grade D until a woodland source is found: the 1872 county atlas, or the 1863 Bachelder
isometric view, which is pictorial). The first shot (Lt M. Jones, 8th Illinois Cavalry, about 07:30)
was fired from Wisler's house at Knoxlyn Road at a man "some 600 yards away" across the creek
(HistoryNet, quoting Jones; secondary): a sight line the period ground must allow.

**Kommerscheidt.** MacDonald's own warning: "No overlays or maps exist showing the Kommerscheidt
defenses. Positions ... on Map X are approximate" (Three Battles n. 13); terrain from "maps and
photographs in OCMH files, combat interviews, the V Corps Factual Study, and a visit by the author to
the area some five years after the action" (bibliographical note); the Kall trail "very difficult
to locate on the available maps and aerial photographs" (p. 252). The woods as of 1944 in the text:
the village "on the lower portion of the Kommerscheidt-Schmidt ridge, with dense wooded draws on
three sides, and another wooded draw curving around slightly to their front (southeast)" (p. 305);
"Schmidt and Kommerscheidt were also surrounded by dense woods and deep draws" (p. 253); a northern
woods line (Company C in reserve), a western woods line (Fleig's tanks "in a slight draw in the open
just northwest of Kommerscheidt near the western woods line"), Froitscheidt "across a shallow wooded
draw to the east". Map X: https://www.ibiblio.org/hyperwar/USA/USA-SS-Three/maps/USA-SS-Three-X.jpg.
The 1:25,000 GSGS 4414 sheet was not found online; GSGS 4414 carries the German TK25 sheet numbers,
and Schmidt and Kommerscheidt should fall on TK25 **5304 Nideggen** (inference, not confirmed); the
German TK25 5304 is listed by the Deutsche Digitale Bibliothek (Düren district collection); look
for "GSGS 4414 Nideggen" at the University of Texas PCL, McMaster University (WWII Central Europe
series), the British Library and the Library of Congress. What to change from modern cover: keep the
woods MacDonald names (north, west, the wooded draws east and south-east); the open plateau toward
Schmidt was open fields; the small modern wood on the Germans' way (docs/34 §3.2, OSM relation
10018838) has no support in the text and should go until a 1944 sheet shows it; the village was
smaller than today's (the 1944 street ~400 m).

## 10. What could not be reached

- Herzog, *The War of Atonement* (1975) and Kahalani, *The Heights of Courage*: lending copies only.
  Every Herzog figure in the 1973 bands stays "as cited, not verified"; Rabinovich read without page
  numbers.
- Wijers (2009) for the German losses at Lanzerath (only through Wikipedia).
- Ambrose (1992), Winters and Kingseed (2006), Alexander (2005), Marshall's *Night Drop*, Winters'
  1944 sketch and 1984 plan, the West Point sketch, the Brécourt excavation report (docs/39).
- Rowland's RUSI article (1986) and *The Stress of Battle* (the Ph ratio and rounds-per-hit bands).
- SS 98/5 itself (the wire drill rests on unofficial notes of the same month); SS 107; any general
  statistics of raiders' losses.
- Pidgeon (1995), Miles (1938) and the KOYLI war diary for Flers (docs/33 holds them back on purpose).
- The Gettysburg maps at the Library of Congress (pages refused the fetch; the item IDs are from
  catalogue searches) and the Little Round Top CLR (54 MB).
- The GSGS 4414 sheet for Kommerscheidt; the 1947 IGN photographs of Brécourt.
- The OR return of casualties (p. 179) and the Confederate return (pp. 338-339) are garbled in the
  OCR: the 20th Maine's 29/91/5 was rebuilt from the column sums and should be read on a page image
  before it is quoted as final.

## 11. The bands B1 did not reach (agent B2, 2026-12-11)

Same method (§1), same blindness, with one exception to record: a `grep` of docs/22 for source
names printed three lines of drill-cavalry-square results (docs/22 lines 269, 313, 344); no range
was set or changed on account of them, and the only proposal for that scenario is a source string.
The reading was delegated to a research sub-agent (and two of its own for Marsh Creek and the
Valley crisis), under the standard of §1; proposals are in `docs/panel/bands-proposed-2.toml`.

Texts reached: Siborne, *History of the War in France and Belgium in 1815*, 3rd ed. (1848),
archive.org `historyofwarinfr00sibouoft` (the Quatre Bras return, Appendix XXIII p. 555, read on the
page image; text pp. 79-84, 93-94); the 4th ed. (Gutenberg 58268), which **omits** Appendix XXIII
("Omitted in this Fourth Edition.--E.A."), so cavalry.toml's return figures cannot come from the
edition it cites; *Waterloo Letters* (1891), archive.org `waterlooletterss00sibo`; Oman, *History of
the Peninsular War* IV (Gutenberg 56812; Albuera with its appendix) and V (archive.org
`historyofpenins05oman` pp. 477-481); Beamish, *History of the King's German Legion* II p. 85;
Kahalani, *The Heights of Courage* (1984), archive.org `heightsofcourage007500mbp`; Asher (ed.),
*Inside Israel's Northern Command* (2016) pp. 304-309; Dunstan, *The Yom Kippur War 1973 (1): The
Golan Heights* (Osprey 2003); the Official Records for Marsh Creek (Gamble, Buford, Shepard, Davis);
Beveridge's history of the 8th Illinois Cavalry (1894).

### 11.1 Quatre Bras and the cavalry drills (`data/eras/napoleonic/cavalry.toml`, 13 bands)

The return (Siborne 3rd ed. p. 555, page image): **42nd** killed 3 officers, 2 serjeants, 40 rank
and file; wounded 15 officers, 14 serjeants, 1 drummer, 213 rank and file: **288**, none missing.
**2/69th** killed 1 officer, 4 serjeants, 33 rank and file (38); wounded 4 officers, 6 serjeants, 1
drummer, 103 rank and file (114): **152**, none missing. Strengths in Siborne's Appendix VI ("Men"):
42nd 526, 2/69th 516; the scenarios' 589 and 533 are in no text reached.

| Scenario | Band | Range | What the sources say | Grade | Verdict |
|---|---|---|---|---|---|
| drill-square-forming | half in square, s | 30-150 | French 1791 drill as cited second-hand; Muir, Nosworthy, the Règlement not reached | D | **unsourced** |
| drill-cavalry-square | peak share in square | 0.6-1.0 | definitional (officers and drummers inside) | D | sound (a definition) |
| drill-cavalry-square | square breaks | 0-0.2 | Oman V p. 477: "In most cases where cavalry reached the bayonets of a square during the Peninsular War, it had proved unable to break in, and had recoiled with loss"; p. 478, Garcia Hernandez: "it is said by several eye-witnesses that the breach was originally made by a mortally-wounded horse"; the Quatre Bras squares held (Siborne) | B | **sound**; source string to the text |
| drill-cavalry-square | ridden down per man | 0-0.05 | Siborne 3rd ed. pp. 80-82 (Picton's squares): "although the Lancers individually dashed forward and frequently wounded the men in the ranks, yet all endeavours to effect an opening ... completely failed" | C/D | sound |
| drill-cavalry-square | horses killed per horseman | 0.02-0.4 | Beamish II p. 85: Garcia Hernandez "sixty-seven horses killed" of ~770 present (Oman V p. 481): 0.09, against squares that broke; fire "at eighty yards", then "at twenty yards range" (Oman V p. 477); the Waterloo returns not checked | C | sound (wide at the top); source string |
| drill-cavalry-line | ridden down per man | 0.05-0.6 | no count in any source; the 69th 0 missing; the Buffs 179 missing | D | sound as an estimate |
| drill-cavalry-line | battalion K+W share | 0.05-0.6 | Oman IV, Albuera appendix: the Buffs 464 K+W of 755 (0.61), 179 missing; Colborne's three broken battalions 779 of 1,648 (0.47); the text: "Fifty-eight officers out of 80, 1,190 men out of 1,568 were slain, wounded, or captured"; the 69th 152 of 516-533 (0.28-0.29) | B | **sound in range**; the source string's "Colborne ~60 %" is the Buffs alone (**wrong** in detail) |
| quatre-bras-1815 | 42nd breaks | 0-0.4 | Siborne 3rd ed. p. 79: "a considerable portion of their leading division penetrated the Square ... these Lancers ... were themselves fairly hemmed into it, and either bayoneted or taken prisoners"; McEween (Waterloo Letters No. 163 pp. 376-377): "The Lancers overtook two Companies in the act of completing the Square. Several of the 42nd were cut off" | B / A | **sound** |
| quatre-bras-1815 | 42nd K+W share | 0.03-0.4 | 288 for the whole day (0.49 of 589, 0.55 of 526); no source splits the lancers' onset from the later artillery, skirmishers and cuirassiers ("Their line soon became fearfully thinned") | B day, D slice | sound as a bound; **unsourced** for the slice ("much of it to the lancers' first onset" is not in the text) |
| quatre-bras-1815 | 42nd colour taken | 0-0.4 | Siborne is silent on the 42nd's colours (the 44th nearly lost one, p. 160) | C | sound (rests on silence) |
| quatre-bras-1815-69th | colour taken | 0.3-1.0 | Siborne 3rd ed. pp. 93-94: "succeeded in completely rolling up the Regiment, riding along and over the unfortunate men, of whom great numbers were cut down, and in the midst of the confusion thus created, captured and carried off one of the Colours"; Halkett (Waterloo Letters p. 323): "the Cavalry did attack, rode through the 69th Regiment" | B / A | **sound** |
| quatre-bras-1815-69th | ridden down per man | 0.05-0.6 | "great numbers were cut down"; none missing | B (qualitative), D (number) | sound |
| quatre-bras-1815-69th | K+W share | 0.05-0.5 | 152 (38 killed, 114 wounded: the string's "150 (1+37 killed, 3+109 wounded)" misreads the return); 0.29 of 533; the share in the charge not given | B | **sound**; source string to fix |

Not bands, but cavalry.toml: `[formed.lanciers_5e]` "Siborne returns: 5e Lanciers 412" and
`[formed.cuirassiers_8e]` "8e Cuirassiers 425" are not in Siborne, who gives Piré's division as a
whole (15 squadrons, 1,729 men) and "8th and 11th Cuirassiers" within Kellermann's 3,245: the
per-regiment figures need another source (Adkin, Hamilton-Williams: not reached). Siborne has the
lancers come on the 42nd's rear from the high road, taken at first for Brunswickers; McEween
recognised them as "the 3rd French Lancers" and fired: a free check of the identification delay.

### 11.2 Bands added since B1

No new band has been added to any `validation.toml` since B1 (the git history since 17:00 and the
working tree show only B1's applied changes). The bands of the new scenarios exist only as frozen
blocks in their docs: `valley-of-tears-crisis` (docs/34 §9.2), `brecourt-real` (docs/39 §8.2);
Marsh Creek (docs/30) has **no bands**; `flers-d1-1916` is unchanged (§4.2 stands).

**Valley of Tears crisis (docs/34 §9.2).** Kahalani (A, participant) p. 95: "With my tank, we were
seven"; Yos's tanks "it couldn't be more than fifteen"; p. 106: "Of the ten tanks in my immediate
neighborhood"; p. 111: "Some of them were only yards from the ramps". Asher (ed.) 2016 (B, the IDF
History Department) pp. 304-309: the brigade 50-54 usable tanks that morning, the 77th 7-8; Syrian
~90 (81st Brigade) + ~30 (the Assad force), about 120 (Rabinovich: 160); 08:00 barrage, 08:30 attack,
Ben-Hanan briefed "around 10:00", "These 'few minutes' lasted a quarter of an hour", he came "with
eleven tanks, and two more joined later"; the Syrians breaking about 12:00. Dunstan (C) p. 55:
ranges "never exceeded 500m"; p. 59: Ben-Hanan "destroyed some 30 Syrian tanks". No source gives
Israeli or Syrian losses for 9 October alone; Herzog still not reached.

| Band | Range | Finding | Grade | Verdict |
|---|---|---|---|---|
| defender holds | 0.75-1 | held (all) | B | **sound** |
| Israeli tanks lost | 5-15 | no day total; "7 left" is Ben-Gal's radio claim; ~52 to ~20 operational over the day (Asher; Asher and Hammel) | D | **not reached** as a count; source string |
| Syrian tanks lost (of 60) | 20-45 | ~30 by Ben-Hanan's force (Dunstan p. 59; Blum p. 248); no day total | C / D | sound as an estimate; source string |
| exchange ratio | 2-6 | 250-260 Syrian against 60-80 Israeli over 6-9 Oct: 3-4 | C/D | sound as an estimate |
| median kill range | 300-915 m | kills at 20, 40, 50 yd named (Rabinovich); "only yards from the ramps" (Kahalani); "never exceeded 500m" (Dunstan); ramps 250-500 yd (Herzog as cited) | C | **too narrow at the bottom**: 100-915 m proposed |
| 10th-percentile kill range | 0-300 m | kills at 20-50 yd | C | **sound** |

Scenario notes (not bands): Ben-Hanan's arrival about 10:15 by Asher (the scenario's t = 0 moves
him at 660 s); with Asher's ~120 Syrian tanks against the 77th's 15, the slice's 60 may be high
(4:1 holds against the whole brigade). The same source fixes apply to `valley-of-tears`.

**Brécourt-real (docs/39 §8.2).** attacker wins (two or more guns at 90 min) 0.5-1: **sound** (the DSC
citation, A, supports "two"); US incapacitated 1-5, German incapacitated 15-40, the loss ratio 2-15:
sound (as §3.4); **prisoners 4-15: the top is above the attested 12 for the whole action** (Speirs'
party included) and the split between the parties is an estimate: 3-12 proposed (D).

**Marsh Creek (`vedette-marsh-creek-1863`, `-hold`): facts for the claim record, no band yet.**
Gamble, OR I/27/1 p. 934 (A): "About 8 o'clock ... the officer commanding the squadron on picket in
front gave me notice that the enemy, consisting of infantry and artillery, in column, were
approaching his pickets from the direction of Cashtown, with deployed skirmishers in strong force,
about 3 miles distant." **No number in the report.** The first shot 07:30 (the 1886 marker, as
printed by Beveridge p. 92), so word reached Gamble about 30 min after it. Buford, OR p. 927 (A):
"between 8 and 9 a. m., reports came in ... that the enemy was coming down from toward Cashtown in
force." Beveridge (commanded the 8th Illinois; 1894) p. 91: the dust first seen "over Cashtown,
seven miles away"; about 08:00 Capt. Buck "sent word that the enemy was advancing in force in two
columns". The 9th New York's standing order (Cheney p. 106): "a Corporal and three men ... not to
fire ... but to send a man each direction to notify the line and the reserve". The first shot at
~600-700 yd (Petruzzi 2006, C); Jones's picket 35 men, the post at the Wisler house 4 men under Sgt
Shafer (C); Archer's brigade 1,048 (Shepard, OR I/27/2 p. 647, A), the pickets "gradually fell back
before us for about 3 miles" (p. 646). Errors in the scenario header: Cpl Hodges was 9th New York at
Willoughby Run, not 8th Illinois at Marsh Creek; word went through the squadron commander (Buck or
Dana), not straight to Gamble; Gamble was "in camp at the seminary building" at dawn. **Candidate
bands** (bands-proposed-2): word at the brigade commander 20-60 min after the first shot (A); the
report says "in force", "in column", with no count (a band on a count's error cannot be sourced).

### 11.3 73 Easting (`1991`)

The three bands frozen by E7 against the primary reports: docs/35 §9; proposals in
bands-proposed-2 (US lost 0-2 -> 0-1; Iraqi armour 30-70 -> 40-61; the troop goes through: source
only; three new quantities: main-gun rounds per kill, Iraqi rounds at Eagle, the first-fire range).

### 11.4 The 1916 wire drill, quantified

docs/42 §4: no period source gives a rate for 18-pdr HE on graze or delay before the No. 106 fuze;
the June 1916 notes: "practically no effect". 600 rounds at 0-0.2 m2 clear at most ~120 m2: at most
one lane through a 10 yd belt. B1's 0-10 stands as a safe band; 0-1 is what the texts support. With
shrapnel at 1.4 m2 a round the same 600 rounds clear ~840 m2, ~92 m of a 10 yd belt.

### 11.5 What could not be reached

Muir, Nosworthy and the 1791 Règlement (no source for the square-forming time); Hamilton-Williams,
Adkin, Robinson, Anton (the 589, 533, 412, 425); the London Gazette return of 8 July 1815; Herzog and
Asher and Hammel in text; Jones's own account of Marsh Creek, the Bachelder papers, Busey and Martin.

## 12. Held-out measures: the quantities no band read, measured (agent T1, 2026-12-11)

A battle judged on three numbers can be fitted; one judged on many sourced numbers, most of which
nobody tuned against, cannot. This section writes the measures for the quantities of §8 and §11
(and the four `new_metric` proposals of `docs/panel/bands-proposed-2.toml`) that a run already
records, adds them as bands marked held-out, and reports how the model does on them.

### 12.1 Held-out and fitted, told apart

A band may now say how it has been used: `role = "held_out"` (set blind from a source; nothing
has been tuned against it) or `role = "fitted"` (a parameter was chosen with this band's value in
view); absent, not stated (legacy). rb-data `bands::Band::role` (`crates/data/src/bands.rs`, the one
reading function; any other value is an error at `rb check-pack`); `rb validate` prints the role
between the status and the source (`ok    held-out  [...]`); `tools/panel` prints beside "bands
met: n of m" the split `held-out a of b, fitted c of d, unstated e of f`, and `panel diff` prints
the same split for A and B; `panel rescore` takes the roles of the files as they stand (an old
panel file shows every band unstated until rescored).

Marked `fitted`, only where the ledger or the band's comment plainly says so: the eight
`maida-1806` bands (docs/28 N1, N4, N5: ROUT_ON, CO_DOWN_SHOCK, CO_PIN_K "tuned to the Maida
bands"), the five `valley-of-tears` bands (docs/24 §5-6: ap_min_p, range_err_sd and the shelling
keys moved "each against the bands in validation.toml"; docs/28 T1, G3, T6), the six
`little-round-top-1863` bands (docs/25 §6, docs/28 N3: FALLBACK_ON/OFF tuned on its fitting
seeds). The `-real` copies of Little Round Top were not fitted on and are left unstated, like every
other old band: 85 bands carry no role (1944 45, 1916 9, napoleonic 22, 1863 6, 1991 3). Several of
them were probably in view during the 1944 calibration (docs/28 I1-I6 "the 1944 battles were
calibrated with them"), but no text says which band, so none is marked.

### 12.2 The general metrics (`crates/harness/src/validate/general.rs`)

Each takes from the band what it reads, so one metric serves any battle; all are pooled so that
chunks of seeds give the full value (`rb validate-quick`).

| Metric | Arguments | Value |
|---|---|---|
| `side_count` | `side`, `what` (killed, wounded, kw, incapacitated, surrendered, kwc), `share` (opt.) | mean per run of the side's count; with `share`, per man of its strength |
| `vehicle_kill_range_q` | `side`, `q` | quantile `q` (0 nearest, 1 farthest) of the ranges of the side's rounds through enemy armour, m (generalises `defender_kill_range_pNN`) |
| `first_vehicle_kill_range_m` | `side` | range of the side's first round through enemy armour, mean over the runs with one |
| `first_vehicle_hit_range_m` | `side` | the same for the side's first round to strike an enemy vehicle |
| `vehicle_gun_rounds` | `side` | rounds of the side's vehicle and towed guns, mean per run |
| `side_crew_hit_per_vehicle_lost` | `side` | the side's crewmen incapacitated per vehicle of the side knocked out |
| `hit_range_q` | `q` | quantile `q` of the ranges of hits on men, both sides, m (one scenario; `share_hits_under` is pack-wide) |

### 12.3 The bands added (all `role = "held_out"`, ranges set from the quotations before any run)

| Pack | Scenario | Quantity (metric) | Band | Grade | From |
|---|---|---|---|---|---|
| 1944 | la-fiere | range of the first US round to strike a tank (`first_vehicle_hit_range_m`, defender) | 25-60 m | A | Dolan 1959: bazookas rose at 40-50 yd from the bridge (§3.7) |
| 1944 | kommerscheidt, -real | median range of US rounds through German armour (`vehicle_kill_range_q` 0.5) | 183-274 m | C | Fleig's Panther "at a range of 200 to 300 yards" (§3.6) |
| 1944 | brecourt | Germans who gave themselves up (`prisoners_taken`) | 3-12 | D | 12 for the whole action, Speirs included (§3.4, §11.2) |
| 1944 | lanzerath, -real | US incapacitated in the frontal phase (`defender_incapacitated`) | 0-1 | C | MIPB: "Only one soldier had been wounded" (§3.3) |
| 1944 | singling | US crewmen hit per US tank lost (`side_crew_hit_per_vehicle_lost`) | 1.5-3.5 | B | 3, 1, 4, 2, 2 in five tanks (§3.5) |
| 1973 | valley-of-tears | nearest Israeli kill (`vehicle_kill_range_q` 0) | 0-46 m | C | Rabinovich: 40 and 50 yd (§6) |
| 1863 | little-round-top-1863, -real | Alabamians killed (`side_count` killed) | 21-50 | B | Oates's report 17 + the 47th 4-5; Chamberlain 50 buried (§7) |
| 1863 | little-round-top-1863, -real | Alabamians killed and wounded (`side_count` kw) | 96-150 | B | Oates ~96; Chamberlain 150 in front (§7) |
| 1863 | little-round-top-1863, -real | median range of hits on men (`hit_range_q` 0.5) | 0-38 m | A | "a dozen yards", "10 paces"; first seen at 40-50 steps (§7) |
| 1991 | eagle-troop-73-easting | range of Eagle's first round through Iraqi armour (`first_vehicle_kill_range_m`, attacker) | 1,000-2,000 m | A | McMaster: lased 1,420 m (bands-proposed-2) |
| 1991 | eagle-troop-73-easting | Iraqi vehicle-gun rounds (`vehicle_gun_rounds`, defender) | 2-15 | A | McMaster: 5 rounds seen (bands-proposed-2); counts the BMP-1's 73 mm too |
| napoleonic | drill-cavalry-line | battalion taken prisoner, share (`side_count` surrendered, share) | 0-0.25 | B | the Buffs 179 of 755 at Albuera; the 69th none (§11.1) |
| napoleonic | quatre-bras-1815, -69th | the regiment taken prisoner, share | 0-0.01 | B | Siborne's return: none missing (§11.1) |

Two proxies, said in the band's source: the 73 Easting first kill counts any US round (the
text's is the tank's), and the Iraqi rounds count the BMP-1's 73 mm with the T-72's 125 mm.

### 12.4 The model on them (94424fa, 4 seeds from 1; written after the bands were committed)

The bands were committed (94424fa) before any run of a new measure; nothing was moved after.
Runs: `tools/panel run --rev 94424fa --runs 4 --only la-fiere,kommerscheidt,brecourt,lanzerath,
singling,valley-of-tears` (27.6 CPU-min) and `RB_WIP=1 validate --only` for
eagle-troop-73-easting and little-round-top-1863 (both wip today). Not run, for the CPU budget:
the `-real` copies (lanzerath-real, kommerscheidt-real, little-round-top-1863-real: same bands as
their originals), drill-cavalry-line (13 CPU-min), quatre-bras-1815 and -69th (30 and 53).

| Battle | Quantity | Band | Model (4 seeds) | | What the miss points at (docs/27 §7, docs/42; not investigated here) |
|---|---|---|---:|---|---|
| La Fière | range of the first US round to strike a tank | 25-60 m | 181 m | MISS | the 57 mm fires and hits first at ~150 yd; the bazookas do not hold fire until the lead tank is at 40-50 yd: fire discipline of infantry anti-tank teams (an ambush held to short range), not the gunnery |
| Kommerscheidt | median range of US rounds through German armour | 183-274 m | 48 m | MISS | the kills come at bazooka range, not from the Shermans' duel at 200-300 yd; with US tanks lost 2.5 of 3 (band 0-1) the US tanks die before they fight: the tank duel (who sees and lays first, hull-down on the rise) |
| Brécourt | Germans who gave themselves up | 3-12 | 4.25 | ok | — (the other four Brécourt bands miss at this HEAD: attacker wins 0, US incapacitated 9) |
| Lanzerath | US incapacitated in the frontal phase | 0-1 | 9.25 | MISS | the same as the loss-ratio miss logged in docs/27 §7 (I3's rules: the paratroopers press home, US losses 3.2 -> 9.2): nothing lets a section that cannot advance say so and stop; and the defenders' cover (log-covered foxholes) against fire at the fence line |
| Singling | US crewmen hit per US tank lost | 1.5-3.5 | 2.65 | ok | — |
| Valley of Tears | nearest Israeli kill | 0-46 m | 586 m | MISS | with the fitted median at 1,428 m (band 300-915), the Israelis kill from far and never at the ramps' close range: acquisition and lay at short range under the barrage (docs/34 §9.2 "kills that stay at 1 km"), the back-off rules keeping tanks off the ramps |
| Little Round Top | Alabamians killed | 21-50 | 96.0 | MISS | killed per man hit 0.40 here against ~0.2-0.25 for the black-powder musket in the returns (17 killed, 54 wounded: 0.24): the wound lethality of a 0.58 ball at 10-30 m, or men left lying who are counted dead (docs/42, the wounds-and-function sheet) |
| Little Round Top | Alabamians killed and wounded | 96-150 | 222 | MISS | the fitted K+W+C share is also over (0.80, band 0.2-0.5) and prisoners under (0.03): the attackers stay in the fire instead of going back or giving up: when attacks stop (docs/42, the sheet on when attacks stop: no fixed threshold, the triggers) |
| Little Round Top | median range of hits on men | 0-38 m | 24 m | ok | — |
| 73 Easting | range of Eagle's first round through Iraqi armour | 1,000-2,000 m | 2,520 m | MISS | the duel opens beyond eye and thermal range in the storm: the obscurant by sensor (docs/42 obscurants by sensor; thermal 1.5 km in the storm, eye 400-600 m, IDA P-2770 p. 10), which O1 is building; the scenario is being laid out again (docs/27 §7) |
| 73 Easting | Iraqi vehicle-gun rounds | 2-15 | 208 | MISS | crews all aboard and firing back (docs/35 §9: crews away, IDA D-1110; docs/42 crews away: 18 min to first Iraqi return fire, Biddle n. 74); the measure's proxy (BMP-1 73 mm counted) cannot account for a factor of 14 |

Counts, held-out met / held-out run: **1944 2 of 5** (la-fiere, kommerscheidt, lanzerath missed;
brecourt, singling met), **1973 0 of 1**, **1863 1 of 3**, **1991 0 of 2**, **napoleonic: not run
(0 of 0; three bands waiting)**; all packs **3 of 11** measured (19 held-out bands in the files).
For comparison, on the same runs the five fitted bands of the Valley met 4 of 5 and the six fitted
bands of Little Round Top 4 of 6; the unstated bands of the 1944 battles 11 of 18. The held-out
measures are where the model is weakest, as they should be if the fitted bands were fitted: the
misses are in short-range anti-tank fire discipline, the tank duel's ranges, when an attack stops,
and the lethality of the ball; none of them is a number to move to meet a band.

### 12.5 What could not be measured, and what each needs

A run's summary (`rb_sim::stats::RunSummary`) is all a metric sees; nothing below was added to it
(the owners decide). Every emit point but the last three reads the event log the kernel already
writes, in `crates/sim/src/stats.rs` `summarise`.

| Battle | Quantity (source) | What is missing | Where it would be emitted |
|---|---|---|---|
| 73 Easting | US tank main-gun rounds per Iraqi vehicle knocked out, 0.8-2.5 (IDA P-2770 p. 14: 125 rounds) | rounds by gun: `gun_rounds` lumps the M1A1's 120 mm with the M3's 25 mm | `summarise`, the `Event::PlatformShot` arm: count by `round` (or by the round's calibre/kind), e.g. `VehicleSummary::gun_rounds_by_round` |
| 73 Easting | Iraqi tank rounds only (the band now counts the BMP-1's 73 mm too) | as above | as above |
| Singling | the bazooka: 5 rounds for 1 hit on the SP | infantry anti-tank rounds are counted with grenades and guns in class 6 (`class_ix`) | `stats.rs` `class_ix` / `Stats::on_shot`, `on_hit`: a class of its own for `WeaponClass::AntiTank` (changes `Stats`' shape: the fingerprint digest) |
| Singling, Kommerscheidt | hits to knock out a tank: Farese 3, Hayward 4 (Small Unit Actions pp. 187, 201); Fleig's Panther 2 HE + 4 AP (Three Battles p. 308) | `strikes` counts hits on every vehicle, survivors too | `summarise`, the `for pl in &w.platforms` loop after `if !pl.knocked_out { continue }`: `ko_strikes[k] += pl.hits.len()` (and the perforating ones) |
| La Fière | the second tank on fire "within about 30 seconds" of the first; the order of the kills (bazookas, then the 57 mm) | the time a vehicle was knocked out, and by what | `summarise`: the `Event::PlatformState { what: "knocked out" }` times (pushed in `crates/sim/src/kernel/platform.rs` ~l. 710) with the last perforating hit's round |
| Kommerscheidt | German tanks firing from "out of effective bazooka range" | the range of each gun round by side (only the first gun shot's range is kept, either side) | `summarise`, the `PlatformShot` arm: push `from.dist(*aim)` per side |
| Marsh Creek | word of the column at Gamble 1,200-3,600 s after the first shot (bands-proposed-2) | (1) the first shot: the scenario abstracts Jones's reserve and the skirmish at the post, so the zero of the band is not in the run; (2) the time a report reaches a named commander | (2) `summarise`: the first `Event::MsgReceived` whose receiver leads the side's top unit (or a unit the band names) after the side's first `Event::Detected`; (1) is the scenario's (owner of the Marsh Creek files) |
| Marsh Creek | the first shot at ~600-700 yd (Petruzzi, C) | as (1): no shot in the scenario | the scenario |
| Little Round Top | the charge launched at "not 30 yards" | the time (and gap) of the defender's first bayonet strike: `LineLog::strikes` is a count | where `strikes` is incremented (rb-sim `linefight` / the close-order kernel, agent N1's), a time beside the count; the gap then comes from `LineLog::samples` |
| Little Round Top | four or five Alabamian attacks | no event marks an attack wave | close-order doctrine (N1): an event when a body is ordered forward |
| Quatre Bras | the lancers taken for Brunswickers until McEween saw them | the time a man first knew an enemy as enemy (not only `Detected`) | rb-senses (S1): an identification event |
| Wounds | bullet head hits 29 % rifle, 39 % MG (B&D p. 168) | the weapon class of a survivor's wound | `rb_core::body::Wound` (effects, A3) carries the mechanism only |
| Omaha | the 5-10 min halt at the gap after the first man through was shot | the time the first man passed through a gap | rb-core engineering `EngSummary` (I3's files): time of the first crossing of a gap |
| Petite Douve (raid-1916) | withdrawal at twenty minutes | none: the scenario's withdrawal is scripted at ZERO + 15 min, so it would test the input | — |
| Maida | Acland's 300 yd, the 78th's ten minutes, 430 prisoners in the pursuit | not in the scenario (Kempt's fight only; no pursuit) | — |
| Brécourt-real (G3) | guns destroyed, and by a time: "two or more guns" (DSC citation) | the guns are platforms with `target = true`; `summarise` skips them for `fielded` / `knocked_out` (only `strikes` / `perforations` count them, mixed with vehicles), and no knock-out time is kept | `summarise`, the `for pl in &w.platforms` loop before `if pl.target { continue }`: count knocked-out targets per side (and per platform type, from the platform's catalogue name), with the time of their `PlatformState` "knocked out (range target perforated)" event (`kernel/platform.rs` ~l. 644). Then one general metric `platforms_knocked_out` (`side`, optional `kind` = vehicle/target or a type name, optional `by_s`) would carry brecourt-real's "two or more guns destroyed" (now read by the `attacker_wins` stand-in) and could replace `attacker_vehicles_lost` / `defender_vehicles_lost` (`kind = "vehicle"`) |
| Valley crisis | "ranges never exceeded 500m" (Dunstan p. 55), Ben-Hanan's ~30 | `valley-of-tears-crisis` is not in `packs.rs`, so no band of it can be read | its owner's registration (G3) |

### 12.6 No simulation change, checked

The metrics read only run summaries and the bands are data; checked once: `rb fingerprint --vs`
the parent's binary (bd3a5eb) for 94424fa, cqb-duel-open and hedgerow, seeds 1-3, 300 s, state
mode: **IDENTICAL: 6 of 6 runs** (queue job 5032).

## 13. Event-reading measures: a band for any battle from TOML (agent T2, 2026-12-11)

**The honest score.** Of the bands the panel ran, with roles as the files state them after §13.7
(`tools/panel rescore`): **held-out 8 of 9 met, fitted 29 of 38, unstated 12 of 13** (the 223d1aa
baseline of 1944, 1916 and 1973: held-out 8 of 9, fitted 17 of 25, unstated 3 of 4; the Napoleonic
panel b83a5ee: held-out 0 of 0, fitted 12 of 13, unstated 9 of 9). The held-out bands that panel
reached are the easy ones (drill times, La Fière holds, the wire and mine drills, Kommerscheidt-real);
the hard held-out set is T1's (§12.4, 94424fa, other runs): **3 of 11 met**, and on T1's panel file
rescored now held-out 3 of 7, fitted 12 of 19. Read: fitted bands meet at about three in four;
held-out bands that test anything new meet at about one in four. The 28 bands of the new
encounters (1982, 1879, 1415: all held out) and the ones §13.4 makes readable are not in either
panel yet.

The brief: three builders today (Goose Green 1982, Rorke's Drift 1879, Agincourt 1415) left a
third of their bands as comments because no metric could read them. This section adds a small
set of general metrics that read the events and the men's places and states, so that the author
of a new encounter writes such a band in TOML from arguments and never writes Rust.

### 13.1 What a run now records (`rb_sim::stats::record`)

`RunSummary::rec` (new, last field) holds, after every run:

- **marks**: a compact copy of the events a band may ask about, built from the event log in
  `summarise` (`record::record`): shot (with the weapon class, from `Stats::shot_class`, a byte
  per `Event::Shot` pushed in `Stats::on_shot`; rounds; range to the aim point), hit on a man not
  already down (shooter, victim, range, **cause**: bullet / shell / gun / explosive / blade / blunt
  / burn, from the victim's wound at that instant and the burst it came with; own-side flag; the
  shooter's class), a man's first wound (cause of his worst wound), casualty and death (one per
  man; cause, class, shooter of the last hit), surrender, nerve change (to and from), a side's
  first sight of each enemy man, gun round (round, platform), a gun or anti-tank round on an enemy
  vehicle (perforated; target later knocked out; range target or gun), knock-out of a vehicle or
  gun **with its time**, range targets and guns included (killing round, firer, range), burst
  (area fire, a vehicle gun's round, anything else; the area fire's side), boarding, dismounting,
  log notes (`Event::Note`; `Event::Reason` when the log is verbose), with the names the indices
  stand for (units and their parents, platforms and their type, rounds, note texts);
- **track**: every man's place (quarter metres) and state (nerve, casualty, taken, posture, able)
  sampled by `record::Tracker` in `Experiment::run` (read only, at the end-check rate), every
  max(2 s, limit/400, limit x men / 1.5 million): at most 400 samples and 1.5 million
  man-samples, 5 bytes each (7.5 MB) per run. Drills and runs go through `Experiment::run`, so
  they all have it.

Memory: marks are 40 bytes each, one per shot burst, hit, wound, casualty, nerve change, first
sight, gun round, burst and note: a run of a 1944 battle holds some thousands to tens of
thousands (well under 2 MB); the track is capped at 7.5 MB a run. `rb validate` keeps every run
of the pack until its bands are computed: at the panel's 4 runs a pack's largest scenarios add
some tens of MB; a full 24-run validate of the Napoleonic pack could add a few hundred MB at worst
(the cap binds on Hougoumont and Quatre Bras). Nothing else keeps summaries in bulk.

Nothing in a run reads the record: `rb fingerprint-one` empties `rec` and `shot_class` before
digesting the summary and cuts them (as `vehicles`, `eng`, `lived_s` before them), so old and
new binaries compare: the proof is in §13.6.

**Delayed arrivals.** A waiting person or platform counts toward roster size. Before
entry it contributes to none of the sampled states, including `any` and `out`. It
cannot set the front or turn a whole unit into a loss. `moved_m` uses the entry
location as the origin. A person's interpolated position is unavailable before
the actual cue time and starts at the entry location at that time. State conditions
still resolve at the track's sampling interval.

During validation each worker measures the track and marks before dropping them.
The pooled report retains their contributions in seed order. See docs/08 §7 for the
per-seed records and missing observations. For `event_count`, `missing = "drop"`
also applies to peak windows.

### 13.2 The metrics (`crates/harness/src/validate/events.rs`)

A *selection* is the band's own keys or an inline table under `since`, `after`, `before`, `at`,
`per`: `event` = shot, hit, wounded, casualty, killed, surrendered, pinned, shaken, routed,
falling_back, steady, detected, gun_shot, vehicle_hit, perforated, knocked_out, burst, boarded,
dismounted, note, contact (the first shot, gun round or hit on an enemy, either side), and any of
`side` (attacker, defender, any: the side that does it, or to whom it happens), `class` (rifle,
carbine, smg, lmg, gpmg, pistol, grenade, antitank, cannon), `cause` (bullet, shell, gun,
explosive, blade, blunt, burn), `own` (own-side fire), `round`, `platform` (type names), `target`
(range targets and guns), `lost` (a hit on a vehicle knocked out then or later), `infantry` (a
round of an infantry weapon), `unit` (a unit and all under it; `name*` a prefix), `text` (notes),
a place (`near` = point + `within_m`, or `area` = [x0, y0, x1, y1]), a window (`after`, `before`).
A *point* is [x, y] in map metres, a `[points]` name of the scenario, or "objective". A *time* is
seconds, "start", "end", a selection with `n` / `which = "last"` / `share_of_side`, or a derived
time: `event = "condition"` (the first sample at which a side's or unit's men in a `state`, in a
place, or `moved_m` from where they began, are `count_at_least` / `count_at_most` /
`share_at_least` / `share_at_most`), `"stall_start"`, `"stall_end"` (an interval of at least
`min_s` (120) after `after` (default: contact) in which the side's front (`front_q`, 0.1 of its
able men's distances) got no more than `advance_m` (25) nearer `to` (a point or "enemy"); `stall`
= "first" or "longest").

| Family | Metric | Arguments | Value |
|---|---|---|---|
| (a) time | `event_time` | a selection; `n`, `which = "last"` or `share_of_side`; `since` (a time: the difference); `missing` = drop / end | s, mean over runs |
| (a) time | `event_share` | as `event_time` | share of runs in which it happens |
| (a) time | `stall_s` | the stall keys | length of the stall, s |
| (b) count | `event_count` | a selection; `distinct`, `weight = "rounds"`; `per` = run / man / a selection (ratio of pooled counts); `peak_window_s` | mean |
| (c) distance | `event_value` | a selection; `value` = range / gap_enemy / gap_own / time; `stat` = q (+`q`), first, mean, min, max | m (or s) |
| (c) distance | `distance_m` | `side`, `unit`, `to`, `front_q`; `at` or `over` = min / max / mean in `after`..`before` | m |
| (c) distance | `displacement_m` | `side`, `unit`, `after`, `window_s` (60), `toward`, `direction` = back / forward, `front_q` | m |
| (d) state | `share_at` | `side`, `unit`, `state` (able, out, present, standing, kneeling, prone, steady, pinned, shaken, routed, falling_back, casualty, surrendered, any), a place, `moved_m`, `at` (default end) | share of the side's men |
| (d) state | `units_lost` | `side`, `under`, `at`, `share` | lowest units whose men are all out |
| (d) state | `side_broke` | `side`, `share` (0.5) | share of runs the side broke (outcome, or routed + taken share) |
| (d) state | `outcome_share` | `outcome` = one or more of attacker_took_objective, defender_held, attacker_broken, defender_broken, time_limit, withdrew | share of runs |

Each takes everything from the band; all pool over chunks of seeds (mean as sums, quantiles as
observations), so `validate-quick` gives the full value. Unit tests: `record::tests` (marks from a
hand-made event list: one sight per side and man, the class of each shot, a hit at a grenade's
burst caused by it, the casualty and death taking the last hit's cause; the track's interval and
interpolation) and `validate::events::tests` (each metric on a hand-made record of two attackers
and two defenders: times, counts, values, distances, a stall, a recoil, shares, units lost).
`attacker_breaks` reads only the close-order line log (it reads 0 in an open-order battle and
cannot fail there: E8's note); its general form is `share_at` with `state = "routed"` or `"out"`,
or `event_share` of a `condition` with `share_at_least`, or `outcome_share`. N1 found the
same fault in close order: `defender_breaks` (validate/line.rs `def_breaks`, the line log's
samples) reads 0 for drill-cavalry-square's "the square breaks" in runs whose outcome is
DefenderBroken. **`side_broke`** (`side`, `share` 0.5) is the one general reading: a run counts
when its outcome says the side broke or when at some sample `share` of its men were routed or
taken, close or open order. The old two are left as they are (fitted bands read them: moving
their values is the bands' owners' call); the bands that should move to `side_broke`:
drill-cavalry-square "square breaks", quatre-bras-1815 "42nd breaks", goose-green "A Coy does not
break", rorke-first-assaults both, agincourt-centre "French first division collapses".

Words and reports: `event = "said"` selects messages sent, `text` matched against the summary
comms writes (`"<channel> → <addressee>: <content>"`): N1's words of command (docs/41 §7: the
`forward`, `charge`, `recoil` = 31, `retire` = 32 codes) and I4's checked section (docs/31 §8: the
squad leader's reply Unable; going on again is the Advance shout) are countable this way: the
number of attacks as `event_count` of the top officer's `forward` words (`unit` = the
regiment's), the range of a charge as `event_value`, `event = "said"`, `text = "<charge>"`,
`value = "gap_enemy"`, `stat = "first"`. The controllers' reason strings (`regiment: renews the
assault`, `checked: down, returning fire, the advance stopped`) are `Event::Reason`, which the
kernel logs only in verbose runs: `event = "note"` reads them only there; an always-logged event
for "assault stalled" and "assault renewed" (I4, N1) would make the stall exact where the track's
`stall_s` approximates it. Losses in a pursuit, once N1's `run_on_s` end rule exists (R1, the
scenario reader: the key wanted is `[outcome] run_on_s`, seconds the run goes on after a side
breaks): `event_count`, `event = "casualty"`, `side = "attacker"`, `after = { event =
"condition", side = "attacker", state = "routed", share_at_least = 0.5 }`.

### 13.3 To measure X, write this band

| To measure | Write (besides scenario, label, lo, hi, source, grade, role) |
|---|---|
| time from contact to the attacker's collapse | `metric = "event_time"`, `event = "routed"`, `side = "attacker"`, `share_of_side = 0.5`, `since = { event = "contact" }` |
| time from the first shot to the n-th casualty of a side | `metric = "event_time"`, `event = "casualty"`, `side = "defender"`, `n = 5`, `since = { event = "contact" }` |
| a platform knocked out by a time; guns destroyed (targets included) | `metric = "event_share"`, `event = "knocked_out"`, `side = "defender"`, `target = true`, `n = 2`, `before = 5400` |
| time between two kills | `metric = "event_time"`, `event = "knocked_out"`, `side = "attacker"`, `n = 2`, `since = { event = "knocked_out", side = "attacker" }` |
| rounds of one gun type per kill | `metric = "event_count"`, `event = "gun_shot"`, `side = "attacker"`, `platform = "M1A1"`, `per = { event = "knocked_out", side = "defender", target = false }` |
| hits needed per knock-out | `metric = "event_count"`, `event = "vehicle_hit"`, `side = "defender"`, `lost = true`, `per = { event = "knocked_out", side = "attacker" }` |
| bazooka rounds per hit | `metric = "event_count"`, `event = "shot"`, `class = "antitank"`, `side = "defender"`, `weight = "rounds"`, `per = { event = "vehicle_hit", side = "defender", infantry = true }` |
| share of a side's losses by cause (bullet, blade, shell, own fire) | `metric = "event_count"`, `event = "casualty"`, `side = "defender"`, `cause = "bullet"`, `per = { event = "casualty", side = "defender" }` (own fire: `own = true`) |
| the opening range of a side | `metric = "event_value"`, `event = "shot"`, `side = "defender"`, `stat = "first"` |
| a side's gun rounds by range | `metric = "event_value"`, `event = "gun_shot"`, `side = "attacker"`, `q = 0.5` |
| gap to the enemy when a side halted | `metric = "distance_m"`, `side = "attacker"`, `at = { event = "stall_start", side = "attacker" }` |
| how far an attack got | `metric = "distance_m"`, `side = "attacker"`, `to = "objective"`, `over = "min"`, `front_q = 0` |
| the recoil of a line in the first minute of contact | `metric = "displacement_m"`, `side = "defender"`, `after = { event = "hit", cause = ["blade", "blunt"] }`, `window_s = 60` |
| share of a side standing / routed / taken / inside an area at a time | `metric = "share_at"`, `side = "attacker"`, `state = "routed"`, `at = 1800` (+ `near`, `within_m`) |
| who holds a named point at the end | `metric = "share_at"`, `side = "defender"`, `near = "crest"`, `within_m = 30` (and the attacker's) |
| the time a line was held | `metric = "event_time"`, `event = "condition"`, `side = "defender"`, `near = "north_wall"`, `within_m = 10`, `count_at_most = 0`, `since = { event = "shot", side = "defender" }` |
| the first man through a gap | `metric = "event_time"`, `event = "condition"`, `side = "attacker"`, `area = [x0, y0, x1, y1]` (beyond the gap), `count_at_least = 1` |
| a reserve committed | `metric = "event_share"`, `event = "condition"`, `unit = "<reserve>"`, `moved_m = 100`, `share_at_least = 0.5` |
| a company's own report (when doctrine logs it as a note) | `metric = "event_time"`, `event = "note"`, `text = "<words of the note>"` |

What the scenario format lacks for these: polygons (an area is a rectangle or a circle round a
point today: an L-shaped barricade or a trench line needs several bands or a polygon key; K3's
docs/11 §7 already asks for polygons as data); a name for a line (distance to a line or trench:
today a point); the force label as a unit name is used as written in the scenario (`unit` matches
`Unit::name`). `[points]` names are read from the scenario's file in the pack.

### 13.4 The 28 `new_metric` bands of `docs/panel/claims-next.toml` and three requests

Readable now (the builder pastes the keys below in place of the proposed `metric`; ranges,
sources and roles unchanged). "Missing" names the event and its owner.

| # | Band | Readable now as | or missing (owner) |
|---|---|---|---|
| 1 | rorke-first-assaults `first_rush_check_m` 30-60 | `metric = "distance_m"`, `side = "attacker"`, `to = "south_wall"`, `at = { event = "stall_start", side = "attacker", to = "south_wall", stall = "first", min_s = 60, advance_m = 10 }` | — |
| 2 | rorke-first-assaults `outer_line_held_s` 4500-7200 | `metric = "event_time"`, `event = "condition"`, `side = "defender"`, `near = "north_wall"`, `within_m = 10`, `count_at_most = 0`, `since = { event = "shot", side = "defender" }` (the place is the builder's: the stretch of the outer line given up for the biscuit boxes) | — |
| 3 | rorke-first-assaults `hospital_lost_share` 0.6-1 | `metric = "event_share"`, `event = "condition"`, `side = "defender"`, `near = "hospital"`, `within_m = 10`, `state = "able"`, `count_at_most = 0`, `after = 60`, `before = 9000` (a `hospital` entry in `[points]` is needed) | — |
| 4 | rorke-defence `attacker_killed` 350-600 | `metric = "side_count"`, `side = "attacker"`, `what = "killed"` (T1) | — |
| 5 | rorke-defence `killed_ratio_attacker_per_defender` 15-40 | `metric = "event_count"`, `event = "killed"`, `side = "attacker"`, `per = { event = "killed", side = "defender" }` | — |
| 6 | rorke-defence `defender_kw_share_bullet` 0.4-0.75 | `metric = "event_count"`, `event = "wounded"`, `side = "defender"`, `cause = "bullet"`, `per = { event = "wounded", side = "defender" }` | — |
| 7 | agincourt-centre `attacker_break_s` 1800-10800 | `metric = "event_time"`, `event = "routed"`, `side = "attacker"`, `share_of_side = 0.5`, `since = { event = "hit", cause = ["blade", "blunt"] }` | — |
| 8 | agincourt-centre `defender_recoil_m` 1.5-4.5 | `metric = "displacement_m"`, `side = "defender"`, `after = { event = "hit", cause = ["blade", "blunt"] }`, `window_s = 60` (track sampled every ~6 s at a 2,400 s limit: a recoil shorter than a sample is not seen) | — |
| 9 | agincourt-centre `heap_max_height_m` 1.5-2.5 | — | the model piles no bodies: a body as an obstacle with height (rb-core / N1); nothing to record until then |
| 10 | agincourt-centre `attacker_strikers_rank_max` 2-3 | in metres, not ranks: `metric = "event_value"`, `event = "hit"`, `side = "attacker"`, `cause = ["blade", "blunt"]`, `value = "gap_enemy"`, `q = 0.95` (the striker's distance to the nearest enemy; a band in ranks needs the rank) | the striker's rank in his file: a `rank` field on the blow (N1, the close-order kernel `musket.rs` l. 205-208, where the blade `Hit` is pushed) |
| 11 | haukila-night-cut `assault_duration_s` 3600-10800 | `metric = "event_time"`, `event = "condition"`, `side = "attacker"`, `area = [road segment]`, `share_at_least = 0.5`, `since = { event = "contact" }` (pack 1940 not built) | — |
| 12 | haukila-night-cut `defender_gun_rounds` 0-3 | `metric = "event_count"`, `event = "gun_shot"`, `side = "defender"` | — |
| 13 | haukila-night-cut `reserve_committed_share` 0-0.3 | `metric = "event_share"`, `event = "condition"`, `side = "attacker"`, `unit = "<reserve company>"`, `moved_m = 100`, `share_at_least = 0.5` | — |
| 14 | haukila-roadblock-armour `vehicles_lost_within_s` 600-1800 | `metric = "event_time"`, `event = "knocked_out"`, `side = "attacker"`, `target = false`, `which = "last"`, `since = { event = "gun_shot", side = "defender" }` | — |
| 15 | waal-crossing-first-wave `boats_lost_share` 0.35-0.6 | if boats are platforms: `metric = "event_count"`, `event = "knocked_out"`, `side = "attacker"`, `platform = "<boat>"`, band restated as boats (9-16 of 26) | water and boats (no owner yet; P2 if boats are platforms) |
| 16 | waal-crossing-first-wave `crossing_minutes` 8-25 | — | a landing event per boat (`PlatformState "landed"`), with the boat as a platform: then `event_time` of `note`/state since `boarded` (P2) |
| 17 | waal-crossing-bridges `boat_trips_afternoon` 5-6 | — | as 16: a count of landings (P2) |
| 18 | goose-green-darwin-hill `attack_stall_s` 3600-10800 | `metric = "stall_s"`, `side = "attacker"`, `to = "enemy"`, `advance_m = 25`, `min_s = 600` (from the track); or, when the company's stall and restart are logged as notes (I4: the "checked" state; today the company's "stalled" is a controller reason, logged only in verbose runs), `metric = "event_time"`, `event = "note"`, `text = "<restart>"`, `since = { event = "note", text = "<stalled>" }` | an always-logged event when a company judges its assault stalled and when it starts another (I4 / N1) |
| 19 | goose-green-darwin-hill `halt_gap_m` 90-500 | `metric = "distance_m"`, `side = "attacker"`, `to = "enemy"`, `over = "mean"`, `after = { event = "stall_start", side = "attacker", min_s = 600 }`, `before = { event = "stall_end", side = "attacker", min_s = 600 }` | — |
| 20 | goose-green-darwin-hill `restart_to_surrender_s` 300-1800 | `metric = "event_time"`, `event = "surrendered"`, `side = "defender"`, `after = { event = "stall_end", side = "attacker", min_s = 600 }`, `since = { event = "stall_end", side = "attacker", min_s = 600 }` | — |
| 21 | goose-green-darwin-hill `lead_rush_trenches_taken` 4-9 | `metric = "units_lost"`, `side = "defender"`, `at = { event = "stall_start", side = "attacker", stall = "first", min_s = 600 }` (counts the lowest defending units all out: right when each trench is a unit, as E8 laid them out per trench or not) | a trench as a named position (I4) if trenches are not units |
| 22 | goose-green-darwin-hill `attacker_mortar_dry_share` 0.5-1 | — | an `Event::OutOfAmmunition { t, who, weapon }` when a weapon's last round is drawn (kernel fire path, `kernel.rs` near the `w.loaded -= rounds` of `fire`, N1; mortars as area fire: the fire's rounds left, F1) |
| 23 | long-tan-real `share_attacker_incap_by_indirect` 0.3-0.7 | `metric = "event_count"`, `event = "casualty"`, `side = "attacker"`, `cause = "shell"`, `per = { event = "casualty", side = "attacker" }` (pack 1966 not built) | — |
| 24 | long-tan-real `call_to_first_round_s` 60-420 | — | F1's call event (docs/47): then `metric = "event_time"`, `event = "burst"`, `cause = "shell"`, `side = "defender"`, `since = { event = "fire_called" }` once `record.rs` maps the call to a mark (a `Kind` and five lines) |
| 25 | long-tan-real `indirect_rounds_fired` 2000-3300 | `metric = "event_count"`, `event = "burst"`, `cause = "shell"`, `side = "defender"` | — |
| 26 | long-tan-real `indirect_closest_own_m` 30-150 | `metric = "event_value"`, `event = "burst"`, `cause = "shell"`, `side = "defender"`, `value = "gap_own"`, `stat = "min"` (the fall of shot; the band's aim point needs F1's call event) | — |
| 27 | long-tan-real `defender_incapacitated_by_own_indirect` 0-3 | `metric = "event_count"`, `event = "casualty"`, `side = "defender"`, `cause = "shell"`, `own = true` | — |
| 28 | long-tan-real `indirect_peak_rounds_per_min` 70-145 | `metric = "event_count"`, `event = "burst"`, `cause = "shell"`, `side = "defender"`, `peak_window_s = 60` | — |
| G3 | brecourt-real: two or more guns destroyed by 90 min | `metric = "event_share"`, `event = "knocked_out"`, `side = "defender"`, `target = true`, `n = 2`, `before = 5400` (or `platform = "leFH 18"`) | — |
| I3 | omaha-dog-white, drill-mine-lane: the first man through the gap | `metric = "event_time"`, `event = "condition"`, `side = "attacker"`, `area = [the ground beyond the gap]`, `count_at_least = 1` | a crossing event per man in the engineering summary would be exact (I3's files); the track is good to its sample interval |
| I3 | Omaha: number of waves | — | an event when a body or section is ordered forward again (N1 formed bodies, I4 sections): then `event_count`, `event = "note"`, `text = ...` |

So 22 of the 28 and two of the three requests are readable today; missing: bodies as heaps, the
striker's rank (N1), boats and landings (P2 / water), ammunition exhausted (N1, F1), the call for
fire (F1), waves (N1 / I4). The other quantities of §12.5: 73 Easting main-gun rounds per kill
(`gun_shot` with `platform`, `per` knocked out), Iraqi tank rounds only (`platform = "T-72M1"`),
Singling's bazooka rounds per hit (`class = "antitank"`), hits to knock out a tank (`lost = true`),
La Fière's 30 s between kills, Kommerscheidt's gun ranges by side, Little Round Top's charge gap
(`distance_m` at the defender's first blade hit), Brécourt-real's guns: all readable. Still
missing: Marsh Creek's report at Gamble (a mark for `MsgReceived` by a named receiver: record.rs,
mine, not built: the scenario lacks the first shot anyway), Little Round Top's waves (N1), Quatre
Bras' identification (O1: an identification event), the wound region by weapon class (a region on
the wound mark: record.rs, mine, not built).

### 13.5 Cost

`rb validate` (and `--only`) runs each scenario once per seed and computes every band of it from
those runs (`validate::run`: `batch_many` once, then each band's metric over the same
summaries): a scenario with ten bands costs one run per seed, as with one. T1 ran out of CPU on
the `-real` copies because they are separate scenarios with their own runs, not because of band
count. 

The held-out set as the files now state it (§13.7), 4 seeds, CPU-minutes per pack, from the
panels' per-scenario CPU (c7f1270, 223d1aa, b83a5ee, T1's) and, for scenarios no panel ran, the
smallest wall x cpus per run of a queue job (an upper bound: those ran on a loaded machine):

| Pack | Scenarios with held-out bands (held-out bands) | CPU-min, 4 seeds |
|---|---|---:|
| 1944 | la-fiere 2, kommerscheidt 1, kommerscheidt-real 4, lanzerath 1, lanzerath-real 1, brecourt 1, singling 1, omaha 2, five engineering drills 5 | 25 |
| 1916 | flers-d1-1916 4, drill-wire-shelling 2 | 1 |
| 1973 | valley-of-tears 1, valley-of-tears-crisis 6 | 13 |
| 1863 | little-round-top-1863 3, -real 9 | 43 |
| 1991 | eagle-troop-73-easting 5 | 14 |
| 1982 | goose-green-darwin-hill 8 | 30 |
| 1415 | agincourt-centre 9 | 11 |
| 1879 | rorke-first-assaults 4 | not measured |
| napoleonic | drill-cavalry-line 1, quatre-bras-1815 1, quatre-bras-1815-69th 1 | 124 |

About 260 CPU-minutes for all, of which the Napoleonic three are 124 for three bands: without
them about 140. The cheapest way to more held-out evidence per CPU-minute is the bands §13.4 makes
readable on battles already run (no new scenario, the same runs), not new copies of a battle.

### 13.6 No simulation change, checked

`rb fingerprint --vs` the parent's binary (89ddc30) for 796f40c, cqb-duel-open, hedgerow and
la-fiere, seeds 1-3, 300 s, state mode: **IDENTICAL: 9 of 9 runs** (queue job 5488, on the pool).
The record is read only and cut from the digest; nothing else in a run changed.

One validate of a small battle with a scratch band per family (a copy of the 1944 pack with
nine bands added, not committed; `validate --pack DIR --only la-fiere --runs 2`, job 5489, 58 s
wall, peak 35 MB): first German tank knocked out at 161 s; the second **5.9 s** after the first
(Dolan: "within about 30 seconds"); US rounds striking a tank per tank lost 1.83; US casualties
to bullets 0.88 of all; the US opening range 446 m (by the first shot: the band T1 wrote for the
first round on a tank still reads 190 m against 25-60); the Germans' nearest approach to the
objective 69 m; German share able at the end 0.80; the Germans broke in 0 of 2 runs; their longest
stall 262 s. Each family gives a number on a real run.

### 13.7 Roles for the bands T1 left unstated

The evidence (git history of each band and of the parameters the ledger ties to its battle, the
battle's docs, docs/28) was gathered by a reading sub-agent under the rules of the brief and
spot-checked (8ea0876). A band is `fitted` when a commit or doc presents a parameter or scenario
change, kept or tried and dropped, as an answer to that band's value or miss (including "weak"
cases: the miss prompted the fix though the fix's stated reason is behaviour or a source);
`held_out` when it was committed with or before its scenario, frozen before the first run, and no
later text cites it; left unstated when the battle had changes built on it but no text names the
band. Ranges, sources and metrics untouched.

**Marked: 35 fitted, 30 held-out; 30 left unstated** (of 95: 1944 57 in HEAD order, 1916 9,
napoleonic 9 + cavalry 13, 1863 6, 1973 6, 1991 2).

| Pack | fitted | held_out | unstated |
|---|---|---|---|
| 1944 | killed/hit bullet and fragment (AIS rows moved on purpose, docs/17 §3-4); survivor thorax share (a row tried against it, docs/17 §4); hits under 183 and 274 m, Ph ratios, rounds per hit (COMBAT_UNAIMED "calibrated to docs/03 rows 6, 7 and 18", 8fb0b14); Lanzerath both (docs/10 step 4, 4da3b0e, 398b48e; 780dcbf); Brécourt all four (ledger N8 "set for Brécourt's German nerve"; docs/31); Singling all seven (docs/13 names it the fit battle; docs/14 §7; ledger T3b, T9c; docs/23 §4); La Fière tanks lost (e067187 -> 1549f87); wire-cutters crossed share (lo 0.8 -> 0.6 after the model's 0.71: 8ea0876, **suspect**); mine-lane casualties (8ea0876, 476f0ad, ef889b0); Omaha crossed time and losses (8ea0876, 4aa96e7, docs/20 §9) | Kommerscheidt-real three (frozen f15d384, "nothing tuned"); La Fière holds (c5c379a, never cited); Bangalore and cutters gap times, mine-lane lane time, blunder casualties (1d505b8, never cited); Omaha gap and mine casualties | survivor lower limb, upper limb, head, abdomen shares; Lanzerath-real two (rules I18-I22 built on its seed 1, no band cited); Kommerscheidt three (scenario rewritten after the first build, run limit 30 -> 60 min: reasons stated as source and physique); Brécourt-real five (rule I26 built on its seed 1, kept with a table of two bands gained, not cited as the reason) |
| 1916 | raid back out (docs/10 step 3; docs/23 §2; docs/31); raider loss share (docs/31 §1.3, §4, §6) | wire-shelling lanes and crossing (1d505b8; the range was moved from sources away from the model); Flers four (frozen 9a999ee; ledger V5, MK2 "not fitted") | raid prisoners (in docs/10's tuning set, never named) |
| napoleonic | Hougoumont-wall K+W (a hedge-opacity experiment tried against the miss, docs/07 §11.8); cavalry: square forming time, square breaks, ridden down (square), ridden down (line), the 69th's colour (4af8a11, the order added after "0.12 against 0.3-1.0"), the 69th ridden down (docs/22 §6, §8) | — | Hougoumont five and -wall three (layout fixed before any band, but mechanisms of docs/07 §11.8-11.10 built on it with before/after band tables); cavalry: square peak share, horses killed, line K+W, Quatre Bras three (ledger N6 tuned on Quatre Bras qualitatively, no band named), the 69th K+W |
| 1863 | — | Little Round Top -real six (frozen f15d384; 1ff352d kept C1 on the original's result although -real did better) | — |
| 1973 | — | Valley of Tears crisis six (frozen 8fd89b0; 1e60ada "nothing in the layout was changed after the runs"; one range widened from a source after the first run, no status change) | — |
| 1991 | — | 73 Easting US lost and goes through (frozen 3640311; re-laid from primary reports with a new frozen claim record, 495f7fb) | — |

Bands that look wrong (listed, not changed): 1944 wire-cutters crossed share (lo moved 0.8 -> 0.6
right after the model gave 0.71: a band moved to the model); Singling crew hit per vehicle lost
(B1 moved it 0.4-2 -> 1.5-3.5 from Small Unit Actions, 2.4; the new range covers the model's
2.4-2.8 that had missed: worth a second look); 1944 hits-under bands measure another quantity
(ORO's share of effective fire, B1); 1916 wire-shelling: the texts support 0-1 lanes, the band is
0-10 (B2); the -real copies' bands (Lanzerath, Brécourt) were fitted on their originals, so their
"unstated" is generous and a "held-out" there would be only in the sense that the copy was frozen
before its first run.

## 14. Ranges back to their sources, roles, and the held-out score of every pack (agent T3, 2026-12-11)

The user's direction: general rules and calibrations with minimal per-encounter overfit, measured
by the held-out score. That score is honest only if (i) a band's range is what the sources say, not
what the model gives; (ii) a band called held out reads no number fitted on its own battle; (iii) it
can be run for every pack at a known cost. This section does (i) for every band of the built-in
packs, (ii) for the bands T2 left without a role (D3's report of numbers fitted on their own battle
has not landed: §14.9), and (iii) as one command.

### 14.1 Ranges that followed the model: the sweep

Method: every revision of every band file of the built-in packs (`git log --follow -p` of 1944,
1916, napoleonic and cavalry.toml, 1973, 1863, 1991, classical, 1943-pacific), each band followed by
scenario and label from its first commit; a change of `lo`, `hi`, `metric` or a metric argument after
the band first existed is a row (the script: a TOML diff per commit; the Rust bands before 568613f,
12-08, were swept the same way in `crates/harness/src/main.rs`: no range ever changed there, one
label did). For each row: was the new range stated from a source (commit message, docs/38, the
dossier), or did it follow a run?

| # | Band | Change | Commit | Stated from | Verdict | Done now |
|---|---|---|---|---|---|---|
| 1 | 1944 killed / men hit (all agents, 0.18-0.40) | one band -> two by agent: bullet 0.20-0.35, fragment 0.03-0.30 | c66eb35 (12-08) | B&D 1952 T67, T68, T70; ORO-T-160 p. 7, quoted in the file | sourced (B1 §3.1: sound) | — |
| 2 | drill-wire-cutters: share of the squad through the wire | lo 0.8 -> 0.6 | 8ea0876 (12-10) | "a file at 10 m is 120 m long: its tail is still short of the wire when its head is at the objective", in the commit that first reports the drill's 0.71 | **followed the model** | **put back to 0.8-1.0**, held out (set in 1d505b8 before any run; nothing tuned to it); `points_at` the drill's end rule (the run ends at the head's arrival; K4's `run_on_s`) |
| 3 | brecourt: US incapacitated (of 13) | 2-8 -> 1-5 | 31c4a87 (B1) | the audit, written blind to the model (§3.4) | sourced | — |
| 4 | singling: US mediums lost (of 7) | 1-4 -> 0-2 | 31c4a87 | §3.5: the first hour's loss at half scale | sourced | — |
| 5 | singling: crewmen hit per vehicle lost | 0.4-2.0 -> 1.5-3.5 | 31c4a87 | §3.5: Small Unit Actions pp. 187-207, 3, 1, 4, 2, 2 in five tanks | sourced, blind; **but the metric pools both sides' crews over both sides' vehicles** while the text counts US crews in US tanks | **kept as a comment**; the source's quantity is T1's band "US crewmen hit per US tank lost" (`side_crew_hit_per_vehicle_lost`, same range, held out). The second look T2 asked for: the range came from the text before any run was read (B1); that it covers the model's 2.4-2.8 is not evidence that it followed it |
| 6-7 | kommerscheidt, -real: German tanks lost (of 5) | hi 6 -> 5 | 31c4a87 | §3.6 | sourced | — |
| 8-9 | kommerscheidt, -real: US tanks lost (of 3) | hi 3 -> 1 | 31c4a87 | §3.6 | sourced | — |
| 10 | 1916 drill-wire-shelling: lanes cut by 600 rounds of 18-pdr HE | 15-60 -> 0-10 | 31c4a87 | §4.3: HE "practically no effect"; 15-60 was the shrapnel rate | sourced, but wider than the text | **0-10 -> 0-1**: docs/42 §4.1 (0-0.2 m2 a round before the No. 106 fuze; 600 rounds clear at most ~120 m2, about one lane through a 10-yd belt; §11.4). Away from the model (29), not toward it; `points_at` the munition's rate (the pack's 1.4 m2 a round is shrapnel's, docs/42 §4) |
| 11 | Valley of Tears: Israeli defence holds | lo 0.5 -> 0.75 | 13c56a4 (12-11 02:17) | Herzog pp. 112-113, "held in most seeds, not every one (the margin was narrow)" | sourced outcome, the 0.75 a judgement (D); the band is fitted (T1) | — |
| 12 | Valley of Tears: Israeli tanks knocked out | hi 18 -> 15 | 13c56a4 | Herzog pp. 111, 113: ~15 tanks at the crisis, 7 at the end | sourced (narrowed) | — |
| 13 | Valley of Tears: Syrian tanks knocked out | lo 18 -> 20 | 13c56a4 | Herzog p. 113: ~30 by Ben-Hanan's force | sourced (narrowed) | — |
| 14 | Valley of Tears: median range of the Israeli gun kills | label and statistic (perforations; the quantile bug) dd4fa10; hi 1500 -> 915 31c4a87 | dd4fa10, 31c4a87 | Rabinovich pp. 300-301: 50-910 m (§6) | sourced | — |
| 15 | 73 Easting: US vehicles knocked out | 0-2 -> 0-1 | ac49616 (B2) | McMaster pdf p. 23: Eagle lost nothing | sourced | — |
| 16 | 73 Easting: Iraqi armoured vehicles knocked out | 30-70 -> 40-61 | 495f7fb | McMaster pdf p. 30, with the scenario re-laid to 61 vehicles before its first run | sourced | — |
| 17 | 1944 share of hits under 183 m and 274 m (0.65-0.95, 0.80-1.00) | none: the quantity | — | ORO-T-160 pp. 7-8: "about 80 percent of effective rifle and LMG fire takes place at less than 200 yd and 90 percent at less than 300 yd" | **another quantity** (fire, by the firers' estimate, not hits: B1 §3.1) | **the source's quantity written**: "share of rifle and LMG rounds fired under 183 m / 274 m" (`event_count`, `event = "shot"`, `class` = rifle, carbine, lmg, gpmg, `range_max_m`, `weight = "rounds"`, `per` = the same shots), same ranges, fitted (COMBAT_UNAIMED was calibrated with the ORO figures in view, 8fb0b14); the hits bands kept as comments |

Of the sixteen range changes, one followed the model (row 2); the rest came from a source, most of
them from B1's and B2's audits, which were written without reading a run. T2's four: row 2 (put
back), row 5 (sourced range, wrong metric: replaced), row 17 (another quantity: replaced), row 10
(narrowed to the text). Not swept: a metric's Rust changing what an unchanged band reads (one case
seen, row 14's statistic fix; a sweep of `crates/harness/src/validate*` history against the bands is
open).

The two Rust additions this needed (rb-harness `validate/events.rs`, `validate.rs`): a selection may
bound the mark's own range (`range_min_m` <= range < `range_max_m`: a shot's to its aim point, a
hit's, a sight's), and `event_count` may stand in a band over every scenario of a pack (no `side`,
since each scenario has its own attacker, and no named point); `validate` looks a band's metric up
by name and scope (`validate::find_for`). Tests: the range selection on the hand-made run, the
pack-wide argument checks. The two new 1944 bands are pack-wide: like the bands they replace, they
are read only by a full `rb validate --era 1944` (or `tools/panel run --whole-packs`), not by a
per-scenario panel, so no value is given here (§14.8).

Before and after, met or missed on the latest stored values (no new runs but §14.5's proof):

| Band | Before | After | Value (where from) | Status before -> after |
|---|---|---|---|---|
| drill-wire-cutters: share through the wire | 0.6-1.0, fitted | 0.8-1.0, held out | 0.71 (every panel since 8ea0876) | ok -> **MISS** |
| 1916 drill-wire-shelling: lanes cut | 0-10, held out | 0-1, held out | 29.0 (proof 693c8c5) | MISS -> MISS |
| singling: crewmen hit per vehicle lost (two-sided) | 1.5-3.5, fitted | comment | 2.68 (847f256) | ok -> (gone) |
| singling: US crewmen hit per US tank lost | 1.5-3.5, held out | unchanged | 2.61 (847f256) | ok -> ok |
| 1944 share of hits under 183 / 274 m | fitted | comments | pack-wide, not in any stored panel | — |
| 1944 share of rifle and LMG rounds fired under 183 / 274 m | — | 0.65-0.95 / 0.80-1.00, fitted | not run (pack-wide) | — |

### 14.2 Roles for the 30 bands T2 left unstated

T2 left 30 bands unstated where the battle had rules built on it but no text names the band. The
rule used here: `held_out` means blind; a band whose battle's rules were built on its runs, or kept
or dropped by a table of its bands' values, was in view and is `fitted`, whether or not a text names
the band. All 30 meet that test, so all 30 are now `fitted` (each with the evidence in a comment on
its `role` line):

| Pack | Bands | Evidence |
|---|---|---|
| 1944 | survivor wound shares: lower limbs, upper limbs, head, abdomen | printed by every full 1944 validate since e01d80d (12-07); the wound geometry and AIS rows set with them in view (275c66c "lying-head geometry"; docs/17 §3-4) |
| 1944 | lanzerath-real: frontal assaults fail; attacker/defender losses | rules I18-I22 and I24 built on its seed 1 (docs/31 §7.3, §8.1) |
| 1944 | kommerscheidt: the village holds; German tanks lost; US tanks lost | the scenario rewritten and its run 30 -> 60 min after its first runs (§13.7) |
| 1944 | brecourt-real: all five | rule I26 built on its seed 1 and kept with a table of the bands it gained (docs/31 §8.2, §8.6) |
| 1916 | raid prisoners per raid | in docs/10 step 3's tuning runs with the other raid bands |
| napoleonic | hougoumont-1815 five, hougoumont-1815-wall three | docs/07 §11.8-11.10: each mechanism kept by a before/after table of these bands |
| napoleonic | cavalry.toml: square in time, horses killed, line K+W, the 42nd's three, the 69th's K+W | docs/22 (ll. 223-348): rules kept or dropped by before/after tables of these bands |

No band is left without a role in the built-in packs. Counts at 8fdf1fb: 1944 fitted 39, held out
18 (the two pack-wide fire bands included; the two hits bands and Singling's two-sided band are now
comments); 1916 fitted 3, held out 6; napoleonic fitted 30, held out 3; 1863 fitted 6, held out 12;
1973 fitted 5, held out 7; 1991 held out 5; 1943-pacific fitted 1; classical none.

### 14.3 Classical and 1943-pacific, audited

**Classical** (`ridge-open`, `ridge-outcrop`; docs/29): 0 bands. The encounter is an authored
formation test (two identical bodies of 96 hoplites, a ridge, a rock), judged by its paired check
(gaps between files, the time to close up again), not by a historical outcome. The one sourced
figure in the pack's notes (Krentz 1985: victors ~5 %, vanquished ~14 % killed) is for a whole
battle with its pursuit, not a few minutes of contact: no band can read it in these scenarios, and
none was written. The pack's numbers that matter for a band elsewhere are carried fits (ROUT_ON 0.9
from Maida: pack.toml says so), which is D3's report's business.

**1943-pacific** (`jungle-patrol-day`, `-dusk`, `-night`; docs/32): 0 bands before. Of the twelve
claims of docs/32 §2, one is a number a run can be held against: claim 1, [Miller] ch. XIII, "most
targets lay less than fifty yards" (verified by the pack's author). Quantity: the range of fire
(where the targets were), so the median range of shots: `event_value`, `event = "shot"`, `q = 0.5`,
band 0-46 m, grade B, on `jungle-patrol-day` (the night scenario has no contact at all, §4.1 of
docs/32; dusk is the same quantity). Role `fitted`: the vegetation's extinction (0.26 /m, ledger J1)
was derived from this very sentence (ln(50)/15), so the band reads a number fitted on its own
source. The other claims are qualitative (friendly fire at night in perimeters, not on a patrol),
compositions, or the brief's; none gives a held-out number. In numbers: classical 0 bands (none
possible from its sources), Pacific 1 band (fitted), 0 held out.

### 14.4 One reading of "a side broke"

The fitted bands of 1944, 1916, 1973, 1991 and 1943-pacific that read `attacker_breaks`,
`defender_breaks` or `def_breaks`: **none**. These packs read the close-order line log nowhere;
their outcome bands are `attacker_wins`, `attacker_fails`, `defender_holds` (the run's outcome),
which `side_broke` would not replace. So nothing moved, no value changed and no run was needed.
The bands that do read them are in the close-order packs (napoleonic: maida's attacker breaks,
hougoumont's wood garrison; cavalry.toml: the square, the 42nd; 1863: the 20th Maine twice), which
are N2's: N2's working tree already moves drill-cavalry-square's to `side_broke` (uncommitted at
this writing); the role lines added here (§14.2) touch none of those keys.

### 14.5 The held-out score as one command: `tools/panel heldout`

```
tools/panel heldout [--rev REV | --with FILE...] [--runs N] [--seed0 S] [--packs P,..] [--plan] [--force] [--max-job-min M] [--out FILE]
```

It finds, at the revision (its committed files, never the working tree), every scenario that carries
at least one band with `role = "held_out"`, in every pack directory under data/eras, built in or
not; runs `validate --only SCENARIO --runs N` for each with `RB_WIP=1` (wip scenarios included), a
built-in pack by `--era`, a pack not built in by `--pack DIR` from a copy of the revision's data/eras
(`git archive`, so other agents' edits never enter, and the base packs stand beside it as rb-data
reads them); prints the matrix, the held-out score by pack (with the same runs' fitted and unstated
bands beside it) and the held-out misses by `points_at`; stores docs/panel/heldout-REV.json.
`--plan` prints the scenarios, the held-out bands each carries, the CPU estimate per scenario and per
pack at N runs and at 2 runs, and runs nothing. A job whose wall would pass the job cap (10 min) is
left out and listed unless `--force` (the score is over the same seeds everywhere: no scenario gets
fewer runs, as `tools/panel run` gives a long one). Costs come from the queue's past jobs of the
scenario (median CPU s a run of the latest five of the best kind: validate, then batch/run); for a
scenario only ever run with `--limit L`, those jobs scaled to its own run length (an upper bound).
Also new: `tools/panel rescore FILE --rev REV` (the ranges and roles of a revision) and
`--drop-gone` (bands no file has any more are left out), for §14.6.

The plan at 8fdf1fb (4 runs):

```
heldout plan: 21 scenarios (5 skipped), --rev 8fdf1fbdf324, runs 4, seed0 1, RB_WIP=1
  pack       scenario                       held-out   s/run  CPU-min   at 2  from
  1944       brecourt                              1      14      0.9    0.5  validate x5 
  1944       drill-mine-blunder                    1       5      0.4    0.2  validate x5 
  1944       drill-mine-lane                       1       5      0.4    0.2  validate x5 
  1944       drill-wire-bangalore                  1       5      0.4    0.2  validate x5 
  1944       drill-wire-cutters                    2       5      0.4    0.2  validate x5 
  1944       kommerscheidt                         1     140      9.3    4.7  validate x5 
  1944       kommerscheidt-real                    4     111      7.4    3.7  validate x5 
  1944       la-fiere                              2      62      4.2    2.1  validate x5 
  1944       lanzerath                             1      45      3.0    1.5  validate x5 
  1944       lanzerath-real                        1      46      3.1    1.5  validate x5 
  1944       omaha-dog-white                       2      15      1.0    0.5  validate x5 
  1944       singling                              1     117      7.8    3.9  validate x5 
  1916       drill-wire-shelling-1916              2       5      0.3    0.2  validate x5 
  1916       flers-d1-1916                         4       9      0.6    0.3  validate x5 
  napoleonic drill-cavalry-line                    1     194     12.9    6.5  validate x5 
  napoleonic quatre-bras-1815                      1     720     48.0   24.0  validate x5 SKIPPED: ~12 min wall, over the 10-min job cap (--force runs it)
  napoleonic quatre-bras-1815-69th                 1     675     45.0   22.5  validate x5 SKIPPED: ~11 min wall, over the 10-min job cap (--force runs it)
  1973       valley-of-tears                       1     221     14.7    7.4  validate x5 
  1973       valley-of-tears-crisis                6      36      2.4    1.2  validate x5 
  1863       little-round-top-1863                 3     761     50.7   25.4  validate x5 SKIPPED: ~13 min wall, over the 10-min job cap (--force runs it)
  1863       little-round-top-1863-real            9     681     45.4   22.7  validate x5 SKIPPED: ~11 min wall, over the 10-min job cap (--force runs it)
  1991       eagle-troop-73-easting                5     198     13.2    6.6  validate x1 
  1415       agincourt-centre                     11     261     17.4    8.7  --limit jobs x5 scaled to 2400 s [--pack] 
  1879       rorke-first-assaults                  7    4260    284.0  142.0  --limit jobs x5 scaled to 5400 s [--pack] SKIPPED: ~71 min wall, over the 10-min job cap (--force runs it)
  1940       haukila-night-cut                     6      43      2.8    1.4  batch/run x1 [--pack] 
  1982       goose-green-darwin-hill              12     456     30.4   15.2  --limit jobs x5 scaled to 14400 s [--pack] 
  pack       scenarios held-out   CPU-min, 4 runs  2 runs
  1944              12       18              38.1    19.1
  1916               2        6               0.9     0.5
  napoleonic         3        3              12.9    53.0   (+93 skipped)
  1973               2        7              17.1     8.6
  1863               2       12               0.0    48.1   (+96 skipped)
  1991               1        5              13.2     6.6
  1415               1       11              17.4     8.7
  1879               1        7               0.0   142.0   (+284 skipped)
  1940               1        6               2.8     1.4
  1982               1       12              30.4    15.2
  planned: ~133 CPU-min at 4 runs (~66 at 2), 66 held-out bands; longest job ~7.6 min wall
  with the skipped (--force): ~606 CPU-min at 4 runs (~303 at 2), 87 held-out bands; longest job ~71 min wall
  (costs: the median CPU s a run of the scenario's latest queue jobs; '--limit jobs' scaled to the run length are upper bounds)
```

The proof, on the three cheapest packs (1415's validation file loads at the revision):

```
tools/panel heldout --rev 693c8c5 --packs 1916,1415,1973 --runs 4 --out docs/panel/heldout-693c8c5-proof.json
  pack       scenario                   runs  bands  att.win att.inc def.inc  missed (value / band)
  1916       drill-wire-shelling-1916      4  1/2       1.00     0.0     0.0  lanes cut ... 29.00 [0-1]
  1916       flers-d1-1916                 4  2/4       0.00    19.2     9.5  Hop Alley taken 0.00 [0.5-1]; KOYLI bombers hit or broken 19.25 [0-15]
  1415       agincourt-centre              4  2/11      1.00    17.5    90.2  (nine missed: §14.7)
  1973       valley-of-tears               4  4/6       0.00    28.2     5.5  median perforation range 1409.88 [300-915]; nearest 204.15 [0-46]
  1973       valley-of-tears-crisis        4  2/6       1.00    14.5     9.8  holds 0.00 [0.75-1]; Syrian KO 13.25 [20-45]; ratio 0.91 [2-6]; p10 311.98 [0-300]
  bands met: 11 of 29   (held-out 7 of 24, fitted 4 of 5, unstated 0 of 0)
held-out score by pack: 1916 3 of 6; 1415 2 of 11; 1973 2 of 7; all 7 of 24
```

28.3 CPU-min and 20.5 min of wall in a loaded queue (the plan said ~33: Agincourt's upper bound
from `--limit` jobs was high by ~5); five jobs, four of them on the pool, 1415 run with `--pack`
from the revision's own copy of data/eras (`check-pack` of that copy first: ok, 361 ms). 693c8c5 is
8fdf1fb's tree on an older parent (the commits between touch docs and the 1879 pack only).

### 14.6 The score as a history, in one currency

Every stored panel, rescored from its file (no new runs) by `tools/panel rescore FILE --rev REV
--drop-gone`: "old" = the ranges and roles at bdb7c72 (T2's last commit, before §14.1-14.2), "new"
= at 8fdf1fb (after them). Each cell: held-out met/total · fitted met/total · unstated met/total;
all met/total.

| revision (file) | runs | old: ranges and roles at bdb7c72 | new: at 8fdf1fb |
|---|---:|---|---|
| 6ec2661 baseline (G1) (`baseline-6ec2661.json`) | 4 | 8/9 · 25/40 · 12/14; 45/63 | 8/10 · 35/52 · 0/0; 43/62 |
| c7f1270 baseline, all packs (`baseline-c7f1270.json`) | 4 | 8/9 · 25/40 · 13/14; 46/63 | 8/10 · 36/52 · 0/0; 44/62 |
| 223d1aa (A2, I2), no napoleonic (`baseline-223d1aa-no-napoleonic.json`) | 4 | 8/9 · 17/25 · 3/4; 28/38 | 8/10 · 18/27 · 0/0; 26/37 |
| b83a5ee napoleonic (M1 contact rules) (`napoleonic-b83a5ee-contact-rules.json`) | 4 | 0/0 · 12/13 · 9/9; 21/22 | 0/0 · 21/22 · 0/0; 21/22 |
| 94424fa T1's held-out panel (`t1-heldout-94424fa.json`) | 4 | 3/7 · 12/19 · 2/3; 17/29 | 3/7 · 13/21 · 0/0; 16/28 |
| 1df0920 baseline (I4 before) (`baseline-1df0920.json`) | 4 | 10/15 · 16/25 · 3/4; 29/44 | 10/16 · 17/27 · 0/0; 27/43 |
| 847f256 I4 checked section (`i4-checked-847f256.json`) | 4 | 10/15 · 16/25 · 3/4; 29/44 | 10/16 · 17/27 · 0/0; 27/43 |
| ca868e6 N1 final (Maida, LRT-real) (`n1-final-ca868e6.json`) | 4 | 4/9 · 8/8 · 0/0; 12/17 | 4/9 · 8/8 · 0/0; 12/17 |
| 693c8c5 T3's proof: 1916, 1415, 1973, wip included (`heldout-693c8c5-proof.json`) | 4 | 7/22 · 4/5 · 0/0; 11/27 | 7/24 · 4/5 · 0/0; 11/29 |

T2's rescoring (§13: held out 8 of 9, fitted 29 of 38, unstated 12 of 13) is the 223d1aa and b83a5ee
rows together in the old currency; in the new currency the same files give held out 8 of 10, fitted
39 of 49, unstated 0 of 0. Read: the unstated bands have all become fitted (§14.2) and meet as the
fitted ones do; the held-out count per panel rises by one (the wire-cutters band, now held out and
missed). The held-out rate in the per-scenario panels stays at about 2 in 3 because those panels
reach the easy held-out bands (drills, outcomes); T1's hard set stays 3 of 7 (3 of 11 with T1's wip
runs of 73 Easting and Little Round Top, which are in no stored file). The proof row (693c8c5) is the first score with a new pack (1415) run from its directory and wip
scenarios included: held out 7 of 24; the old currency there counts 22, since J1 added two
Agincourt bands after bdb7c72.

The score as it stands, over every held-out band with a value in a stored file or in T1's runs
(§14.7): **21 of 51 met** (0.41); fitted bands in the panels of the new currency meet about 4 in 5
(223d1aa + b83a5ee: 39 of 49). The gap between the two is the measure of overfit this section was
asked to make honest.

### 14.7 The held-out misses by `points_at`, as they stand

The latest stored value of every held-out band (the proof of §14.5 for 1916, 1973 and 1415; I4's
847f256 panel for 1944; N1's final panel for Little Round Top on the real ground; T1's §12.4 runs
for Little Round Top and 73 Easting), grouped by the
mechanism each miss points at, with the agent working on it today (docs/27 §7):

| `points_at` | Battle: band | Value | Band | Where from | Who works on it today |
|---|---|---:|---|---|---|
| tank-duel-acquisition (6) | valley-of-tears: nearest Israeli perforation | 204 m | 0-46 | proof 693c8c5 | **nobody**: A4 stopped at 23:49 (safeguards), the armour stream set aside until the user decides |
| | valley-of-tears-crisis: defence holds; Syrian tanks KO; exchange ratio; p10 range | 0.00; 13.25; 0.91; 312 m | 0.75-1; 20-45; 2-6; 0-300 | proof 693c8c5 | as above |
| | kommerscheidt: median range of US rounds through German armour | 283 m | 183-274 | 847f256 (I4) | as above |
| close-order-contact (5) | agincourt-centre: vanguard fails to break; centre holds; French division collapses; time to collapse; English recoil | 0; 0; 0; none; 0 m | 0.9-1; 0.9-1; 0.8-1; 1800-10800 s; 1.5-4.5 m | proof 693c8c5 | N2 (bodies in contact; its rules are switches, off in every pack at e4b2aa9) |
| missile-volume (4) | agincourt-centre: archers' opening range; arrows per archer; French K+W share; loss ratio | none; 1.52; 0.07; 0.19 | 180-280 m; 24-100; 0.35-0.85; 4-100 | proof 693c8c5 | nobody since J1 (done 00:14: "only the front rank shoots", docs/49) |
| attack-culmination (4) | lanzerath: US incapacitated in the frontal phase | 8.5 | 0-1 | 847f256 | I5 (open order: an attack that stops and renews); U1 (suppression) moves it too |
| | little-round-top-1863-real: Alabamians K+W; K+W+C share | 187.5; 0.67 | 96-150; 0.2-0.5 | n1-final ca868e6 | N2 |
| | little-round-top-1863: Alabamians K+W | 222 | 96-150 | T1 §12.4 (94424fa, no stored file) | N2 |
| wound-lethality (2) | little-round-top-1863-real: Alabamians killed; -1863 the same | 66; 96 | 21-50 | n1-final; T1 §12.4 | **nobody** (docs/42 §5 sheet; N1's WOUND_WILL is off) |
| tank-infantry-cooperation (2) | flers-d1-1916: Hop Alley taken; KOYLI bombers hit | 0.00; 19.25 | 0.5-1; 0-15 | proof 693c8c5 | **nobody** (P2 done; the infantry side of cooperation was left for I4, then I5) |
| infantry-at-fire-discipline (1) | la-fiere: range of the first US round to strike a tank | 181 m | 25-60 | 847f256 | **nobody** (nearest: I5's launchers) |
| obscurants-by-sensor (1) | eagle-troop-73-easting: first kill range | 2,520 m | 1,000-2,000 | T1 §12.4 | O1 (senses) |
| crews-away-return-fire (1) | eagle-troop-73-easting: Iraqi vehicle-gun rounds | 208 | 2-15 | T1 §12.4 | O1 (crews away is docs/42 §3; nobody else) |
| surrender-as-a-body (1) | little-round-top-1863-real: Alabamians taken prisoner, share | 0.02 | 0.05-0.3 | n1-final | I5 (a position giving itself up; docs/42 §20) and N2 |
| rate-of-fire-in-line (1) | little-round-top-1863-real: rounds per man of the 20th Maine | 27.2 | 30-65 | n1-final | nobody (not investigated) |
| wire-cutting-by-munition (1) | drill-wire-shelling-1916: lanes by 600 rounds of 18-pdr HE | 29 | 0-1 | proof 693c8c5 | nobody: the pack's 1.4 m2 a round is the shrapnel rate (docs/42 §4); D3's lint is the place a pack number is reconciled |
| drill end rule (1) | drill-wire-cutters: share of the squad through the wire | 0.71 | 0.8-1.0 | 847f256 | K4 (`run_on_s`, the end rule) |

That is 30 held-out misses of the 51 held-out bands with a value as they stand (21 met; 87
held-out bands at 8fdf1fb). With no value in any stored file or in T1's runs, so not scored: Goose
Green 12 (E8's first result was 2 met of 13, docs/27 §7; I5 works on it), Rorke's Drift 7 (E9),
Haukila 6 (E11), Kommerscheidt-real 4, 73 Easting's other 3, Lanzerath-real 1, the three
Napoleonic prisoner bands. The final run of §14.8 scores all of them.

### 14.8 The final integration run

At the end of the 24 hours, on the final commit FINAL (one command; nothing else is needed for the
held-out score of every pack):

```
tools/panel heldout --rev FINAL --runs 4 --force
```

It runs 26 scenarios (87 held-out bands at 8fdf1fb; more as the builders add bands), every pack, wip
included, the four packs not built in from FINAL's own files, and writes
docs/panel/heldout-FINAL.json. Cost at 8fdf1fb's plan: **~606 CPU-min at 4 runs** (~303 at 2), of
which Rorke's Drift is ~284 (an upper bound: its only jobs ran with `--limit 1500` and are scaled to
its 5,400 s), Little Round Top and -real ~96, Quatre Bras and the 69th ~93, Goose Green ~30,
Agincourt ~27, the 1944 battles and drills ~38, the Valley ~17, 73 Easting ~13. The longest job is
Rorke's (~71 min wall at 4 cpus); every other is under 13 min wall. Run `--plan` first: the costs are
re-learned from every job since. Without Rorke's (`--packs 1944,1916,napoleonic,1973,1863,1991,1415,1940,1982`): ~322 CPU-min. On the
pool (10 cpus) the whole is about an hour of wall.

Besides, once: the two pack-wide 1944 fire bands (§14.1) are read only by a full validate of the
pack: `tools/panel run --rev FINAL --only-pack 1944 --whole-packs` (~40 CPU-min at 4 runs).

### 14.9 What remains

- **D3's report** (task 6) had not landed when this was written: no band was marked from it. When
  it lands, a held-out band that reads a number fitted on its own battle becomes `fitted`, the
  number named in the comment (the Pacific band of §14.3 is such a case, marked by hand).
- **Events from I5 and N2** (task 7): neither had committed an event of its own by 00:30 (N2's
  e4b2aa9 adds rules, no event; I5 nothing yet). For the next measures agent, each about five
  lines in `crates/sim/src/stats/record.rs` (a `Kind`, its arm in `record`, the selection name in
  `validate/events.rs` `Sel::parse` and `EVENTS`) and a line in `record::tests`: I5's checked,
  unable, renewed, a successor taking over the order, a position giving itself up (if they come
  as `Event::Note` texts always logged, `event = "note"`, `text = ...` reads them today with no
  code); N2's halt, recoil, rally, retreat, renewed assault (`Controller::formation_state` shows
  them in the viewer but logs no event; one `Event::Note` per change of state would do).
  stats.rs and record.rs hold other agents' uncommitted hunks (K4's end rule): commit through a
  private index.
- The two 1944 fire bands (§14.1) have no value yet: a full 1944 validate (§14.8).
- A sweep of the metrics' Rust history against the bands (a metric whose code changed what an
  unchanged band reads): one case seen (§14.1 row 14), the rest not swept.
- Haukila's cost in the plan (43 s a run, from one batch job) looks low for a 10,800 s run: the
  plan re-learns it from the first heldout job.
- The held-out bands of the -real copies (Lanzerath-real, Kommerscheidt-real) are held out only in
  the sense that the copy was frozen before its first run: their originals were fitted (§13.7);
  D3's report should say whether they read numbers fitted on the original.

## 15. The held-out score: what it rests on, contamination removed, the final run, new measures (agent T4, 2026-12-13)

T3's §14 made the held-out score one command; this section makes it honest against the fits the
packs now name (`fit_on`, docs/06 §3.13-§3.14), ready for the final run on a 16-cpu pool, and
adds the measures the builders asked for. §15.1 is the page for a reader who asks whether the
simulation is getting more general; the rest is how it was obtained.

### 15.1 Is the simulation getting more general?

**The measure.** A band is a quantity from the historical record with a range. It is `fitted` if
anything in the model was chosen with that band, or that battle, in view; `held_out` if it was
written from the sources before any run of it and nothing was tuned to it. If the rules and
numbers are general, held-out bands should be met about as often as fitted ones; the gap between
the two rates is the overfit. Since this pass the score is split three ways by what the model had
seen of the battle (`tools/panel` prints it, §15.2): held-out bands on a battle with **no fitted
band** (the cleanest test), on a battle that **has fitted bands** (another quantity of a battle the
model was tuned on), and **drills** (a mechanism in isolation, no historical battle).

**The history, from stored panels only** (no new runs but §15.3's proof; each panel rescored to
the ranges and roles at dfb2153). Cells: held-out met / held-out with a value.

| Panel (date, runs) | No fitted band on the battle | A fitted band on the battle | Drills | Fitted bands, same panel |
|---|---|---|---|---|
| 6ec2661 baseline (12-11 15:10, 4) | — | 3 / 3 (1944) | 5 / 7 | 35 / 52 |
| c7f1270 baseline, all packs (12-11, 4) | — | 3 / 3 | 5 / 7 | 36 / 52 |
| 94424fa T1's held-out panel (12-11 21:26, 4) | — | 2 / 5 (1944) | — | 14 / 23 |
| 847f256 I4's checked section (12-11 23:24, 4) | — | 4 / 7 (1944) | 5 / 7 | 18 / 29 |
| ca868e6 N1 final (12-12 00:00, 4) | — | — (LRT-real: now fitted, §15.2) | — | 12 / 17 |
| 693c8c5 T3's proof (12-12 00:28, 4) | 4 / 15 (Flers 2/4, Agincourt 2/11) | — | 1 / 2 | 6 / 12 |
| 0c7ffcf T4's proof (12-13, 4; 1916 and Bénouville) | 3 / 5 (Flers 3/4; Bénouville 0/1, the job stopped after its first band) | — | 1 / 2 | — |

T1's §12.4 runs of 73 Easting (no stored file) add 0 of 2 to the first column; E13's own runs of
Bénouville (docs/51 §7, not a panel file) met 2 of 12 on the frozen file (3 of 12 at c073a38).

**The score as it stands** (the latest stored value of every held-out band at dfb2153's roles): on battles with no fitted band **5 of 16** (Flers 3 of 4 at 0c7ffcf, Agincourt 2 of 11 at 693c8c5, Bénouville 0 of 1; with T1's 73 Easting, 5 of 18); on battles with
fitted bands **4 of 7** (1944); drills **5 of 7**. Fitted bands in the same panels: about 2 in 3
(847f256: 18 of 29; 693c8c5: 6 of 12). 46 of the 76 held-out bands at HEAD have no stored value
(Rorke's Drift 7, Goose Green 12, Bénouville 11, Haukila 6, 73 Easting 5 (T1's
2 not stored), Kommerscheidt-real and Lanzerath-real 1 each, the three Napoleonic prisoner bands);
the final run (§15.3) scores all of them.

**What each pack's score rests on** (held-out bands at 9316637; "run shares" are bands whose value
is a share of runs, met or missed by 1 run in 4):

| Pack | Held-out bands | Scenario(s) | No fitted band / fitted band on it / drill | Grades A, B / C, D, T | Run shares |
|---|---:|---|---|---|---:|
| 1944 | 14 | 5 battles, 4 drills | 0 / 9 / 5 | 3 / 11 | 2 |
| 1916 | 6 | Flers, a wire drill | 4 / 0 / 2 | 0 / 6 | 1 |
| napoleonic | 3 | Quatre Bras x2, a drill | 0 / 2 / 1 | 3 / 0 | 0 |
| 1991 | 5 | 73 Easting | 5 / 0 / 0 | 5 / 0 | 1 |
| 1415 | 11 | Agincourt (centre) | 11 / 0 / 0 | 4 / 7 | 3 |
| 1879 | 7 | Rorke's Drift (first assaults) | 7 / 0 / 0 | 7 / 0 | 4 |
| 1940 | 6 | Haukila (night cut) | 6 / 0 / 0 | 4 / 2 | 1 |
| 1944-british | 12 | Bénouville (canal bridge) | 12 / 0 / 0 | 7 / 5 | 2 |
| 1982 | 12 | Goose Green (Darwin Hill) | 12 / 0 / 0 | 3 / 9 | 2 |
| 1863, 1973 | 0 | (all their bands are fitted since §15.2) | | | |
| classical, 1943-pacific, 1811, 1904, 1914 | 0 | (§14.3; §15.3) | | | |
| **all** | **76** | 9 packs, 13 battles, 6 drills | 57 / 11 / 8 | 36 / 40 | 16 |

So the honest test of generality is 57 bands on seven battles of seven packs, each battle the
only one of its pack, and until the final run 16 of them (18 with T1's) have ever had a value.

**The three things that would most change one's confidence in it:**

1. *A second battle per pack, held out, before any rule is built with it in view.* Every battle in
   the first column is the only battle of its pack, and its builder or a later agent watched its
   runs while building general rules (I5 on Goose Green, J1, N2 and N3 on Agincourt, E9's and E11's
   counterfactual runs on Rorke's Drift and Haukila). No number was fitted on them, but "no fitted
   band" is not "never in view"; tools/panel audit (docs/52) calls the same set "history without
   recorded fit". A battle frozen and scored once before any rule is tried on it is the only
   fully blind test; there is none yet.
2. *The score's noise.* Four runs a scenario: a run-share band moves in steps of 0.25, and a mean
   of four runs of a small action has a spread of the same order as many bands' widths. 16 of the
   76 bands are run shares. A score difference of one or two bands between two revisions is within
   noise; the history above is not yet a trend.
3. *How many bands a single mechanism decides.* Agincourt's eleven bands miss together (the French
   column is not stopped: nine misses, one mechanism, §14.7 close-order contact); Bénouville's and
   Goose Green's twelve each are one battle. The score counts bands, but the evidence is closer to
   the number of independent mechanisms tested: about 15 `points_at` groups in §14.7. Weighting
   each battle (or each mechanism) once would change the score more than any fix of one band.

### 15.2 Contamination: bands that read a number fitted on their own battle

**The rule** (one rule, applied everywhere). A band is not held out when (a) the run reads a number
fitted on its own scenario, or (b) its scenario is another ground or slice of the same battle
(`-real`, `-crisis`, `-lite`; one family of docs/panel/families.toml) and either the same quantity
is a fitted band on another ground of the battle, or the run reads a number fitted on another
ground of it. Such a band becomes `role = "fitted"`, the fitted number named on its role line. No
third role: the score must not count such a band, and `fitted` with a reason says so in the
vocabulary every tool already reads. A number fitted on a **different** battle and carried (the
Israeli `ap_min_p` in the 1982 and 1991 doctrines, the Confederate pace in the 1879 Zulu doctrine,
the 1944 gunnery fitted on drill-tank-gunnery in the 1916 Mark I) leaves the band held out: that is
the transfer the held-out score exists to test.

Checked against `tools/pack-lint` (e) at c073a38 (binary fe54bdf, packs from `git archive HEAD`)
and the tuning records it does not see (numbers without `fit_on`):

| Band (scenario: label) | The fitted number it reads | Old role | New role |
|---|---|---|---|
| little-round-top-1863: Alabamians killed; killed and wounded; median range of hits (3) | `FALLBACK_ON` 0.9 (1863 pack.toml) and the Confederate `close_order.ordinary_m_s` 0.6, both `fit_on = ["little-round-top-1863"]` | held_out | fitted |
| little-round-top-1863-real: the six copies (20th Maine breaks, K+W share; Alabamians K+W+C share, prisoners; rounds per man; the charge) | the same two, fitted against these very bands on the other ground (docs/25 §6) | held_out | fitted |
| little-round-top-1863-real: T1's three (killed, K+W, median hit range) | the same two (same battle) | held_out | fitted |
| valley-of-tears: nearest Israeli perforation | Israeli `ap_min_p` 0.65, `shelled_armour_m` 800, `shelled_quiet_s` 90; Syrian `shelled_armour_m`, `shelled_quiet_s`: `fit_on = ["valley-of-tears"]` (docs/24 §5-6) | held_out | fitted |
| valley-of-tears-crisis: holds; Israeli KO; Syrian KO; exchange ratio; median range (5) | the same five, fitted against these quantities on the 12-min slice of the same fight | held_out | fitted |
| valley-of-tears-crisis: 10th percentile of perforation ranges | the same five (same battle) | held_out | fitted |
| singling: US crewmen hit per US tank lost | spall and filler fragments, burn rate and the bail-out drill, set on singling and singling-lite with this very quantity as the target ("~1 crew casualty per tank lost", "3-4 crewmen lost per tank": docs/14 §7 tuning table); the tank AP opening range 1,400 m (singling-lite, the same table) | held_out | fitted |
| kommerscheidt-real: the village holds; German tanks lost; US tanks lost (3) | copies of kommerscheidt's fitted bands, against which that scenario was rewritten and its run lengthened (§13.7, §14.2) | held_out | fitted |

23 bands (dfb2153). Left held out, with the reason: kommerscheidt and kommerscheidt-real's median
range of US rounds through German armour (held out on both grounds; the 1,400 m opening range it
reads was fitted on Singling, another battle); lanzerath and lanzerath-real's frontal-phase loss
(held out on both grounds; no number has `fit_on` Lanzerath, though rules I18-I24 were built on
lanzerath-real's seed 1: docs/31 §7.3, a rule and not a number; it is in the "fitted band on the
battle" column of §15.1 in any case); Rorke's Drift's seven (the Zulu doctrine's pace is the
Confederate one fitted on Little Round Top, carried through `parent`: transfer; ledger W12 says the
pace itself is wrong for the Zulu, which is a model question, not contamination).

**The unnamed fits (`fit_on = ["?"]`)**, read against their records:
- `ap_range_m` 1,400 m of the 1944 US doctrine (taken by the German, the 1940 Finnish and Soviet,
  and the 1944-british doctrines through `parent`): docs/14 §7's tuning table, "tank AP opening range
  1,200 -> 1,000 -> 1,400 m, singling-lite: the ridge tank never fired" (ce613fa). Its `fit_on`
  should read `["singling-lite"]` (the pack owner's line, below). Effect on bands: Singling's
  held-out band is fitted already (above); Kommerscheidt's, Haukila's and Bénouville's read it as a
  carried fit (transfer, held out).
- 1863 `horse.union_troop.recovery_k` ("as the napoleonic horses, tuned there to ~3 min") and the
  napoleonic horses' `recovery_k`: the working tree of `data/eras/napoleonic/cavalry.toml`
  (uncommitted, not mine) names them `fit_on = ["drill-cavalry-line", "drill-cavalry-square"]`. When
  that lands, drill-cavalry-line's held-out band "battalion taken prisoner, share" reads a number
  fitted on its own scenario and becomes fitted (role line in §15.6). No 1863 scenario with horses
  has a held-out band.

**What it does to the score.** The stored panels rescored (`tools/panel rescore FILE --rev REV
--drop-gone`), T3's currency (8fdf1fb) against this one (dfb2153); each cell held out met/total ·
fitted met/total; all:

| Panel | 8fdf1fb (T3) | dfb2153 (T4) |
|---|---|---|
| 6ec2661 baseline | 8/10 · 35/52; 43/62 | 8/10 · 35/52; 43/62 |
| c7f1270 baseline | 8/10 · 36/52; 44/62 | 8/10 · 36/52; 44/62 |
| 223d1aa no napoleonic | 8/10 · 18/27; 26/37 | 8/10 · 18/27; 26/37 |
| b83a5ee napoleonic | 0/0 · 21/22; 21/22 | 0/0 · 21/22; 21/22 |
| 94424fa T1's held-out panel | 3/7 · 13/21; 16/28 | 2/5 · 14/23; 16/28 |
| 1df0920 baseline | 10/16 · 17/27; 27/43 | 9/14 · 18/29; 27/43 |
| 847f256 I4 checked | 10/16 · 17/27; 27/43 | 9/14 · 18/29; 27/43 |
| ca868e6 N1 final (LRT-real, Maida) | 4/9 · 8/8; 12/17 | 0/0 · 12/17; 12/17 |
| 693c8c5 T3's proof | 7/24 · 4/5; 11/29 | 5/17 · 6/12; 11/29 |

The latest stored value of each held-out band, at dfb2153's roles: **13 of 29** met before this pass's proof, 14 of 30 with it (Flers' new value replaces
T3's; 14 of 32 with T1's two 73 Easting misses), against T3's "21 of 51" (§14.6). Within one panel the held-out
rate barely moves (1df0920 0.63 -> 0.64, 693c8c5 0.29 -> 0.29, 94424fa 0.43 -> 0.40); what changes
is its meaning: 1863 and 1973 had no held-out band that was not fitted on its own battle, so they
drop out of the held-out score.

`tools/panel` (9316637, 0c7ffcf): `heldout` and `rescore` print the three-way split of §15.1
(`battle_tiers`: the family of docs/panel/families.toml, else the scenario; "a fitted band on the
battle" when any member scenario has a `fitted` band at the revision). docs/panel/families.toml:
Bénouville registered under its pack, 1944-british (the claims' `1944/` alias kept), so `tools/panel
audit` no longer counts its 12 bands as unregistered.


### 15.3 The final run, made ready

**What it sees.** `tools/panel heldout --plan` at 9316637 finds every pack directory under
data/eras (16) and runs the scenarios of the 9 with a held-out band: the built-in 1944, 1916,
napoleonic and 1991, and by directory 1415, 1879, 1940, 1944-british (new today) and 1982; 22
scenarios, 76 held-out bands. The other seven carry none:

- **1863 and 1973**: none since §15.2 (every held-out band read a number fitted on its own
  battle). The next held-out test of either is a second battle, written blind (1863 has the Marsh
  Creek vedette scenarios with no band; T2 §13.4 says what their report band needs).
- **classical, 1943-pacific**: §14.3 (no source gives a number these scenarios can read; the
  Pacific band is fitted).
- **1811 (Barrosa), 1904 (Nanshan), 1914 (Göritten)**: built by another session as "equal-duration
  sector experiments, not complete reconstructions" for the inactivity rule's transfer
  (docs/research/three-sectors/protocol.md; fb120af): a few companies of each battle, positions,
  clocks and boundaries assumed, no parameter fitted. Decided: **no bands**. The record's numbers
  are for whole brigades and divisions, which these slices do not hold, and all three have been run
  and their recordings compared (results.json), so a band written now would not be blind to the
  model's output. To make one of them a held-out test it would need its scope set from a source
  first (which companies, which hour), bands written from that source, then one run.

**Costs, re-learned** (every queue job since T3; `tools/panel heldout` now counts a `--limit` job
run to the scenario's own length as a full run, and says whether each cost is from this machine,
measured, or from the remote pool, where the wall times the runs in parallel is an upper bound of
the CPU and is the wall the pool will see):

| Scenario | s a run (plan) | from | Note |
|---|---:|---|---|
| rorke-first-assaults (5,400 s) | 3,413 | 5 remote `--limit 1500` jobs, scaled x3.6 | upper bound; the one local job of that kind measured 444 CPU-s a run at 1,500 s (1,599 scaled). No run has ever gone to 5,400 s: 27-81 min wall for the job |
| goose-green-darwin-hill | 346 | 2 full validates (1 local: 271 CPU-s a run) | was 458 (T3, scaled `--limit` jobs) |
| haukila-night-cut | 217 | one 8-run validate on the pool | upper bound; T3's 43 s was one `run` that ended early. A local full run is 43-90 CPU-s |
| benouville-canal-bridge | 102 | one `run` on the pool | E13's first record; §15.3's proof below replaces it |
| quatre-bras-1815, -69th | 720, 675 | remote validates | local ones measured 230 and 130 CPU-s a run |

**The plan for a 16-cpu pool** (`--plan --pool-cpus 16`, at 9316637; each job is one scenario at 4
cpus, so 4 at a time, longest first):

```
python3 tools/panel heldout --plan --rev FINAL --force --pool-cpus 16          # the costs, nothing run
python3 tools/panel heldout --rev FINAL --runs 4 --force                       # the score
```

| Pack | Scenarios | Held-out | CPU-min, 4 runs | 2 runs |
|---|---:|---:|---:|---:|
| 1944 | 11 | 14 | 31.2 | 15.6 |
| 1916 | 2 | 6 | 1.0 | 0.5 |
| napoleonic | 3 | 3 | 105.9 | 53.0 |
| 1991 | 1 | 5 | 13.2 | 6.6 |
| 1415 | 1 | 11 | 8.3 | 4.2 |
| 1879 | 1 | 7 | 227.5 | 113.8 |
| 1940 | 1 | 6 | 14.4 | 7.2 |
| 1944-british | 1 | 12 | 6.8 | 3.4 |
| 1982 | 1 | 12 | 23.0 | 11.5 |
| **all** | **22** | **76** | **~432** | **~216** |

Wall on 16 cpus: **~57 min**, all of it Rorke's Drift's one job (its 4 runs in parallel, ~57 min,
upper bound); every other job is done within ~13 min (the longest, Quatre Bras, ~12 min). The costs
are upper bounds where they come from the pool; the true CPU is likely 60-70 % of them.

The two cheaper variants, and what each leaves out:

| Variant | Command (add to the line above) | CPU-min | Wall, 16 cpus | Leaves out |
|---|---|---:|---:|---|
| 2 runs | `--runs 2` | ~216 | ~57 min (Rorke's runs are parallel: no shorter) | half the seeds; the 16 run-share bands move in steps of 0.5 (a 0.7-1.0 band is then met only at 1.0, a 0-0.25 one only at 0); means of 2 runs. Saves CPU, not wall |
| Rorke's Drift to its first assaults | `--cut rorke-first-assaults=1500` | ~267 | ~17 min | Rorke's bands of later events: "time the outer line was held before the order to retire" (4,500-7,200 s: no value), "hospital entered and abandoned" (no value or partial); "post held through the first assaults" and the two `side_broke` bands read at 25 min, not 90. Keeps its opening range and the first rush's check (4 of 7 fully read) |
| without Rorke's Drift | `--packs 1944,1916,napoleonic,1991,1415,1940,1944-british,1982` | ~204 | ~13 min | all 7 of 1879's bands |

Recommended: the full run if the pool has an hour; else `--cut rorke-first-assaults=1500` and say
in the result that 3 of Rorke's 7 bands are partial. Besides, once, for the two pack-wide 1944 fire
bands (§14.1; they are fitted, not part of the held-out score): `tools/panel run --rev FINAL
--only-pack 1944 --whole-packs` (~40 CPU-min, T3).

**The proof on HEAD** (`python3 tools/panel heldout --rev 0c7ffcf --packs 1916,1944-british --runs 4
--out docs/panel/heldout-0c7ffcf-proof.json`; build dfb2153, the bands of dfb2153): 26.8 CPU-min
(the pool's upper bound), 63.6 min wall, nearly all of it waiting in a full queue.

| Scenario | Held-out met | Missed | CPU s a run, measured (plan) |
|---|---|---|---|
| drill-wire-shelling-1916 | 1 of 2 | lanes cut by 600 rounds of 18-pdr HE: 29 (0-1) | 28 (5) |
| flers-d1-1916 | 3 of 4 (T3's proof: 2 of 4) | Hop Alley taken: 0.00 (0.5-1) | 49 (9) |
| benouville-canal-bridge | 0 of 1 read (12 written) | the bridge taken and held: 0.00 (0.7-1); the job then stopped (exit 2): a band names the point `bridge_c`, which the scenario at 0c7ffcf did not have; E13 added it in 004bcd3 | 325 (102) |

So the pipeline runs a directory pack end to end, and the first new pack showed what the plan
cannot: a band whose place is not in its scenario stops the validate after the bands before it.
Bénouville's 12 bands are first scored in the final run (E13's own runs, docs/51, are not a panel
file). The pool's CPU (wall x 4) is 3-6 times the plan here: with a full pool the remote wall is
not a CPU measure; the plan's Bénouville cost becomes ~22 CPU-min, and the full plan ~447 CPU-min
(wall unchanged: Rorke's Drift).

### 15.4 Measures added, events mapped, and band texts for the builders

**Losses after the end rule was met: what a pursuit costs** (rb-harness `validate/events.rs`). Since
K4 (3716a44) a scenario's end rule may carry `run_on_s` (the run goes on after the rule first held)
and the record keeps when it first held (`rec.end_met_s`). Two keys make that a measure any band can
use, no new metric name:
- a time `"end_met"` (wherever a time is taken: `after`, `before`, `since`, `at`): when the end rule
  was first met; none in a run where no rule held;
- `missing = "drop"` on `event_count`: runs in which a time of the selection's window does not
  exist are left out (default: they count nothing, as before; no existing band changes).

The pursuit is then `event_count`, `event = "casualty"` (or `killed`, `surrendered`), `side`,
`after = "end_met"`, `missing = "drop"`, with `per` for a share. Test
`validate::events::tests::after_the_end_rule_and_messages` (a hand-made run: the end rule met at
30 s, a casualty at 40 s: 1 after, 0 before, 0.5 per man; a run with no rule met counts 0, or is
left out with `missing = "drop"`; the time from the end rule to the surrender, 65 s).

Band text for a builder (docs/42 §23; the scenario must carry `run_on_s` on the end rule that
marks the break, e.g. `run_on_s = 900`, about the reach of a formed line's pursuit, ~1.6 km at a
quick step, Maida):

```toml
# Share of the beaten side's dead taken after the break (hoplites: (14-5)/14, Krentz 1985,
# derived; du Picq; Thucydides on Solygea and Delium). For close-combat eras only.
[[band]]
scenario = "<a scenario whose end rule is the loser's break, with run_on_s>"
metric = "event_count"
event = "killed"
side = "<the beaten side>"
after = "end_met"
missing = "drop"
per = { event = "killed", side = "<the beaten side>" }
label = "share of the beaten side's dead killed after the break"
lo = 0.4
hi = 0.8
source = "docs/42 §23.1: Krentz, GRBS 26 (1985) 13-20 (winner 5 %, loser 14 % dead); the share after the break derived if fight losses were about even (D)"
grade = "D"
role = "held_out"

# Musket era: the loser's surplus is prisoners, taken after the break (Livermore: missing 0.30-0.80
# of a routed army's loss; the winner's 0.00-0.01).
[[band]]
scenario = "<as above>"
metric = "event_count"
event = "surrendered"
side = "<the beaten side>"
after = "end_met"
missing = "drop"
per = { event = "casualty", side = "<the beaten side>" }
label = "the beaten side's men taken after the break, per man of his hit"
lo = 0.4
hi = 4.0
source = "docs/42 §23.1: Livermore, Numbers and Losses (1901): missing 0.30-0.80 of the loss of a routed army (Bull Run 0.45, Richmond Ky 0.80, Gaines's Mill 0.41, Chattanooga CS 0.62, Cedar Creek CS 0.36), i.e. 0.4-4 taken per man hit"
grade = "B"
role = "held_out"
```

K5's lines for the same (a `TimeRef::EndMet`, `"end_met"`) are what f028d87 landed; nothing of
them is missing. N3's "the killed and surrendered after the side broke", where the break is not the
end rule, is a time already: `after = { event = "routed", side = "attacker", share_of_side = 0.5 }`
(the time half the side's men have been routed), with `missing = "drop"`.

**A man's billet in a selection** (`billet = [...]`; rb-sim `stats::record` `Record::person_billet`,
rb-harness `events.rs`; not `role`, which is the band's own key): the man the mark names (the doer
of a shot, the one wounded, down, dead or taken) must hold one of the billets (`PlatoonLeader`,
`PlatoonSergeant`, `SquadLeader`, ...: rb-core `Billet`). Test: the same test (the attackers'
platoon leader is their casualty, with the band's `role = "held_out"` beside the selection; the
defenders' leader gave himself up only after 90 s; the rifleman's shot). Band text for Bénouville's
`leaders_hit_early` (E13, `1944-british`, from its comment; E13 to check that 17 Pln's leaders are
not engaged in the first 900 s, else three bands with `unit` per platoon):

```toml
[[band]]
scenario = "benouville-canal-bridge"
metric = "event_count"
event = "wounded"
side = "attacker"
billet = ["PlatoonLeader", "PlatoonSergeant"]
before = 900
label = "of the three canal platoon commanders and their three sergeants, those hit by fire in the first 900 s"
lo = 2
hi = 4
source = "WD Appx A; Fowler p. 41"
grade = "A"
role = "held_out"
```

**Bénouville's PIAT bombs before the first kill** (E13's comment says "a run with no kill counts all
its bombs"): with `before = { event = "knocked_out", ... }` a run with no kill has no window and
counts **nothing** (0), not all its bombs; the dossier's "mean over runs with a kill" is exactly
`missing = "drop"`. Band text: add `missing = "drop"` to the band as it stands.

**Events of I5/I6 and N2/N3, mapped** (`git log -- crates/doctrine crates/sim/src/kernel` to
9316637). None of them needs a new mark: each is a message or a word of command, and messages are
always logged (`event = "said"`, `text` against the summary "channel -> addressee: content"):

| Event | Read as | Owner, commit |
|---|---|---|
| a section checked, cannot advance | `event = "said"`, `text = "Report Unable"` | I4 (847f256) |
| an attack stops / is renewed (company) | `said`, `text = "Order Rally"` (break-off), then `"Order Assault"` (renewal) | I5's rules, I6's switches (a7e01e0) |
| a successor takes over | his first order: `said` with `unit` = the unit, `after` the leader's `casualty` | I5 (`I5_PLAN_PASSES`) |
| a post gives itself up | `said`, `text = "Code"` of the pack's surrender word, then `surrendered` of the post's `unit` | I5 (docs/31 §9.4) |
| a formed body halts to fire, recoils, retreats, comes on again | the words of command: `said`, `text = "Code <n>"` with the pack's codes (`words.halt`; `culminate.recoil`, `culminate.retire`; `words.forward` after a halt) | N1/N2 (regiment.rs, close_order/culminate.rs) |
| ammunition called for / out | `said`, `text = "Report Ammo"`; resupply `note`, `text = "resupplied"` | C2 (ba36380) |

Test: the same test reads a word of command (`said`, `text = "Code 5"`: 1 mark at 50 s) and an
order that was not given (0). Two caveats: `text` matches a part of the summary, so `"Code 1"` also
matches `"Code 10"` (write the codes of a pack so that none is a prefix of another, or select by
`unit`); and what has no message has no mark: a body's rally (`culminate: comes on again` is a
controller reason, logged only in verbose logs), the company commander's judgement that the attack
has stalled before he orders anything, a successor who gives no order at once. For those, the
owner's line (N3 for the close-order states, I6 for the stall): one `Event::Note` with a fixed text
at the change of state, e.g. in `close_order/culminate.rs` where `self.reason` becomes "culminate:
comes on again", push the same text as a note (`plan.note` as C2 does); `event = "note"`,
`text = "comes on again"` then reads it with no code of mine.

**Bands builders left as comments** (1415, 1879, 1940, 1982, 1944-british read only; §13.4):

| Pack: band | Readable now? | Text for the builder / what is missing |
|---|---|---|
| 1944-british: `leaders_hit_early` | yes (this pass) | above (`billet = [...]`) |
| 1944-british: PIAT bombs before the first kill | yes (this pass) | add `missing = "drop"` |
| 1944-british: `leaderless_section_continues` | yes (this pass: `given` on `event_share`, E13's request) | one band per platoon: `metric = "event_share"`, `event = "condition"`, `side = "attacker"`, `unit = "25 Pln"`, `near = "<its objective point>"`, `within_m = 25`, `count_at_least = 1`, `after = { event = "casualty", side = "attacker", unit = "25 Pln", billet = "PlatoonLeader" }`, `given = { event = "casualty", side = "attacker", unit = "25 Pln", billet = "PlatoonLeader" }`: of the runs in which the platoon's officer fell, the share in which its men are at the objective after his fall (a fall after the objective was taken counts as reached: close to the dossier's "falls in the assault"). Test `after_the_end_rule_and_messages` (1 of 1; NaN when the given event never happens) |
| 1944-british: `vehicle_attack_withdraws` | no, not cheap | platforms' places in the record's track (the track samples men only; record.rs would sample each platform as a man, ~a column per platform), then `event = "condition"` with `platform = true`; until then read from the trace by hand. The `[points]` lookup that failed on a scenario file without `name` (E13: "no point") now also finds a file by its stem, as the scenario reader does (64fc9e9); test `scenario_found_by_file_stem` |
| 1415: `heap_max_height_m` | no | the model piles no bodies (N1/N3) |
| 1415: `attacker_strikers_rank_max` | no (metres only) | the striker's rank on the blade hit (N3); T2's metres form changes the quantity |
| 1982: `attacker_mortar_dry_share` | no, and should not be | the 81 mm are a timetable (E8's note): it would test the input |
| §13.4 #22 Goose Green ammunition | yes since C2 (ba36380) | `said`, `text = "Report Ammo"` (if the pack gives `[doctrine.<id>.supply]`) |

**X2's two requests (engineers, b8f1a0e).**
- *A drill's run limit.* `validate::check` accepted a drill's band but refused its `[[run_limit]]`
  (the drill is not in the scenario registry `check-pack` passes). The test of "known" now also
  accepts a drill of the pack (`rb_sim::drills::registry()`, `d.pack == pack.id`), one rule for bands
  and limits; for a directory pack the same test holds, since its drills carry its id. The 1944
  `[[run_limit]] drill-mine-probe-path 10800` is uncommented (before, that drill ran to the default
  1,800 s and missed with no lane).
- *drill-mine-lane misses (20,811 s against 900-2,700).* Decided from the source: **the band stands,
  and it is a team's time**. Its 18-36 min is "100-200 m2/h a detector team" over 60 m2; docs/42
  §26.3 says doctrinal lane rates are for a party, and FM 5-34 Table 19 (detector with probing,
  9.3-13.5 m2 a man-hour) gives 100-150 m2/h for a party of 11, the same quantity from an A source.
  The drill fields one engineer, so it measures a quantity the band does not state; the miss is the
  drill's layout, not the model's rate, and the range is not moved. The band's `source` now says
  so (range, label, role unchanged). **For the scenario's owner (X2/X1, `drill-mine-lane.toml`):**
  field a detector party, an NCO and up to ten engineers of one unit within 50 m of the lane
  (`PARTY_UNIT_M`), as drill-mine-probe-path does; at the pack's 11 m2 a man-hour ten engineers
  need ~33 min, inside the band. Until then the band's miss is a layout fault (this list), not
  evidence on the model's rate; it still counts as a miss in the drill column of §15.1.
- *drill-wire-cutters "crossed share" misses* (X2's observation, for the events list): the squad
  halts in file on an objective 90 m past the wire and its file is ~110 m long, so the last four
  men stand short of the line. A fault of the drill's layout (objective too close for a file) or of
  a squad that does not deploy on reaching its objective; not of the measure, which counts men past
  the line correctly. Owner: the drill's builder (objective at >= 150 m past the wire, or a
  deployment on arrival: I-stream).

**Ammunition in action (C2's request, ba36380, docs/53, docs/42 §25).** What is readable now, and
the lines for the next agent who edits the kernel and comms (I do not own them):

| Quantity (docs/42 §25) | Readable now as | Missing |
|---|---|---|
| the call for ammunition | `event = "said"`, `text = "Report Ammo"` | "low" and "out" are one text: comms' `content_summary` drops the fraction |
| a hand-over of rounds | `event = "note"`, `text = "resupplied"` (notes are marks of the record; one note a hand-over, `who` the man who got them) | the rounds handed over (they are only in the note's text) |
| time from the first call to the first hand-over | `metric = "event_time"`, `event = "note"`, `text = "resupplied"`, `since = { event = "said", text = "Report Ammo" }`, `missing = "drop"` | — |
| rounds fired a man | `metric = "event_count"`, `event = "shot"`, `weight = "rounds"`, `side`, `per = "man"` | — |
| a casualty carried | `event = "carried"` (new here: rb-sim `Kind::Carried` from `Event::CasualtyCarry` with `carrying`; `who` the man carried, `other` the carrier) | — |
| men out of rounds at a time | — | a state, not an event: the "out" call below gives the first time each man is out (`distinct = true`, `before = T`) |

The lines (smallest first):
1. `crates/comms/src/lib.rs`, `content_summary`, before the generic `Content::Report(r)` arm:
   `Content::Report(Report::Ammo { fraction }) => format!("Report Ammo {}", if *fraction <= 0.0 { "out" } else { "low" }),`
   then `text = "Report Ammo out"` and `"Report Ammo low"` read the two calls (and `"Report Ammo"`
   both). No record change.
2. `crates/core/src/events.rs`: `Resupplied { t: Time, who: PersonId, from: PersonId, rounds: u32 },`;
   in the kernel's `supply`, push it in place of (or beside) the two `Event::Note { text:
   format!("resupplied: ...") }`; in `crates/sim/src/stats/record.rs` a `Kind::Resupplied` and
   `Event::Resupplied { t, who, from, rounds } => { let mut m = Mark::new(*t, Kind::Resupplied, side(*who), who.0); m.other = from.0; m.item = (*rounds).min(u16::MAX as u32) as u16; r.marks.push(m); }`;
   in `validate/events.rs` `"resupplied" => (vec![Kind::Resupplied], vec![])` (with the name in
   `EVENTS`; `weight = "rounds"` already sums `m.item`); and in `export/replay.rs` an
   event line beside `Dismounted`'s. Then "rounds handed over a man" is `event_count`,
   `event = "resupplied"`, `weight = "rounds"`, `per = "man"`.

### 15.5 The sweep: measurement code that changed what an unchanged band reads

Method: every commit that touched the code a band's value comes from after the bands became data
(568613f, 12-08 10:09): `crates/harness/src/validate*` (21 commits), `crates/sim/src/stats.rs` (13),
`stats/record.rs` (3) and `linefight` measures (4), each diff read for a change to how an existing
metric counts (new metrics and new optional keys are not cases). Nothing was repaired; each case is
named so a reader of a band's history knows its value can move without the band.

| # | Commit (date) | What changed in the measurement | Bands that read it | Effect on a stored value |
|---|---|---|---|---|
| 1 | bbc00d3 (12-08 14:04) | the gap between two formed bodies and the first-volley range measured from each body's front as its forward 10 % of able men (`FRONT_QUANTILE`, grade D), no longer the single most forward man; in the commit that made Maida pass its 8 bands, 1 h 46 min after they were written | Maida's break gap and first-volley range (fitted); every `first_volley_m` and `break_gap_m` since (Rorke's Drift's opening range, held out, was written after it) | not measured; the commit's own note: "gap convention grade D" |
| 2 | 9969f99 (12-09 01:13) | `SideSummary::broken`: men in the permanent `Broken` state became men `routed()` at the end of the run (graded, recoverable nerve) | none (no metric reads `broken`; the gallery shows it) | none on a band |
| 3 | 19e5479, f6941a4 (12-09, 12-11) | the per-class statistics' seventh class: grenade, then anti-tank and cannon lumped into it ("explosive/gun") | none (the pack-wide ORO bands read rifle and LMG classes; T2's `class` selection uses rb-core's own classes) | none on a band |
| 4 | dd4fa10 (12-11 11:25) | `defender_kill_range_p50/p10/p90`: the quantile pooled over every run's perforations (was a per-call sort with a bug: §14.1 row 14) | Valley of Tears' median and 10th percentile (now fitted) | §14.1 row 14 (T3): the label and statistic changed with the fix |
| 5 | 3716a44 (12-12 00:27) | `run_on_s`: a run may go on after its end rule; every count to the end of the run then includes the run-on | only drill-casualty-transfer and drill-team-patient-transfer carry it (4 s); no band | none today; any scenario that adds `run_on_s` changes every loss band it has (§15.4's metric is the way to read the pursuit apart) |
| 6 | b6578a8 (12-13 11:46) | a ground encounter quiet for 5 min ends as `Inactive` (new outcome) instead of running to its limit | `outcome_share` with `time_limit` (none uses it); every band read "at the end" (`share_at` default, `missing = "end"`: Haukila's "time from step-off to the road segment held", 1940) where the scenario is eligible (ground attacks and meetings, no vehicles, no horses, no timed holds) | the run ends earlier; counts are protected by the physiology look-ahead, times "at the end" are not |
| 7 | 82d54bf (12-07), 863847d (12-10) | outcome readings: `attacker_wins` counts DefenderBroken (before bands were data); `defender_holds` added (a new metric) | outcome bands of every pack | the rule as the bands were written; no change of an existing metric since |

Read: two cases matter for a band's value (1, 6), one is a design to know (5), the rest touch no
band. Seen on the way, a band that looks wrong (1940, E11's, read only here): Haukila's "time from
step-off to the road segment held" counts a run that never takes the segment as the end of the run,
10,800 s, which is the band's own top (3,600-10,800): a failed assault meets the band. Since b6578a8
a quiet run may end earlier and then misses it. The band text that reads the record's quantity:
`missing = "drop"` in place of `"end"` (the share of runs that take it is the band "Finnish night ski
assault takes the road segment" beside it). Case 1 is the only one where the measurement changed in the same commit that made the bands
pass; the bands it touched are fitted and were not held out, so the held-out score is not affected,
but the Maida history before bbc00d3 is in another currency.

### 15.6 What remains, and the lines needed from other owners

- **The final run** (§15.3), by the coordinator; then the history of §15.1 gets its first row
  with every pack. The first column of §15.1 is what to read.
- **Lines for the pack owners** (not mine to edit):
  - `data/eras/1944/doctrine/us.toml` `[doctrine.us.tank]` `ap_range_m`: `fit_on = ["?"]` ->
    `fit_on = ["singling-lite"]` (docs/14 §7, ce613fa). No band changes role (§15.2).
  - `data/eras/napoleonic/cavalry.toml` (N3): when the horses' `recovery_k` lands with
    `fit_on = ["drill-cavalry-line", "drill-cavalry-square"]`, the band "drill-cavalry-line:
    battalion taken prisoner, share" becomes
    `role = "fitted"  # fitted (T4, docs/38 §15.2): reads the horses' recovery_k 15, fit_on this scenario`;
    and `data/eras/1863/cavalry.toml` `recovery_k`'s `["?"]` becomes the same list (it is "as the
    napoleonic horses").
  - `data/eras/1940/validation.toml` (E11's): Haukila's "time from step-off to the road segment
    held": `missing = "drop"` (§15.5).
  - `data/eras/1944-british/validation.toml` (E13): the `leaders_hit_early` band (§15.4, `billet`);
    `missing = "drop"` on "British anti-tank rounds (PIAT bombs) fired before the first vehicle kill".
  - N3 (close order) and I6 (infantry): a fixed-text `Event::Note` where a body rallies and comes on
    again (`culminate.rs`) and where a company commander judges the attack stalled before any
    order; `event = "note"` then reads them (§15.4).
- **Not built here**: a per-run condition on a unit (Bénouville's leaderless platoon), platforms'
  places in the track (the withdrawing tanks), heaps of bodies and the striker's rank (Agincourt).
- **A weighting by battle** (§15.1, third point): `tools/panel` could print the held-out score with
  each battle counted once (the mean of its bands' met share); not done, since it changes no
  decision until more than one battle per pack is held out.
- **Engineers' drills** (§15.4): drill-mine-lane to field a detector party (X2/X1); drill-wire-cutters'
  objective past the file's length, or a deployment on arrival.
- **Ammunition** (§15.4): the "low"/"out" summary in comms and `Event::Resupplied` (C2's request).
- **Bénouville** first scored by the panel in the final run (the proof stopped on `bridge_c`,
  fixed by E13 in 004bcd3).

### 15.7 Late findings from the builders (coordinator, 18:30)

**`attacker_breaks` / `defender_breaks` were a trap.** Both read the line log of formed bodies
(rb-sim `linefight`), which the kernel keeps only when the pack has black-powder weapons
(`kernel::musket::line_probe`, `smoke_kg`), and which counts men broken, not men taken. In a pack
without black powder they read 0 in every run by construction; in one with it, a garrison that
gives itself up is not a break. Three builders fell into it today (N2/N3's cavalry square, E13's
Bénouville, E15's Beersheba #2). Since this pass the two metrics have **no value (NaN)** in a
scenario where no run kept a line log, so a band cannot be met or missed by construction; the
general form is `side_broke` (any era, from the record, men routed or taken). Test: in
`after_the_end_rule_and_messages`. The bands that used them on a side the log cannot see, whose
stored scores are wrong:

| Pack: band | Metric | Role | What its stored value was |
|---|---|---|---|
| 1415 agincourt-centre: "French first division collapses" | attacker_breaks | held out | 0 by construction (no black powder in 1415): a miss in 693c8c5 that measured nothing; now no value until it reads `side_broke` |
| 1982 goose-green-darwin-hill: "A Coy goes to ground but does not break" | attacker_breaks | held out | 0 by construction: would be met by construction; now no value |
| 1917-palestine beersheba-charge: "the charging regiments do not break" | attacker_breaks | held out | as Goose Green (E15's first result counted it met) |
| napoleonic hougoumont-1815: "wood garrison driven out" | defender_breaks | fitted | black powder, so the log is kept, but a garrison taken in the wood is not counted (taken = 0) |
| 1863 little-round-top(-real), napoleonic quatre-bras-1815 | defender_breaks | fitted | formed lines in black-powder packs: what the metric was built for |

Lines for the owners (not mine): 1415 (J1/N2), 1982 (E8), 1917-palestine (E15): `metric =
"side_broke"`, `side = "attacker"`, `share = 0.5` in place of `attacker_breaks`, range unchanged
(the measurement, not the band, changes: the score after it is a first value, not a re-score).

**Beersheba #16 (`state = "able"` added).** The default state of a condition is already `"able"`
(`Cond::parse`, since T2's 796f40c): the addition changes nothing, and the NaN on 8 seeds has
another cause. "Able" (rb-sim record: can act, not a casualty, not routed) includes men pinned
or shaken in the trench: a garrison that is pinned but neither hit, routed nor taken keeps the
count above 0, so the time never comes. That is a reading of the model (the garrison does not
give itself up when ridden over), not of the measure; E15 to re-run before reading it.

**Wanted forms.** A count of horses killed: `horses_killed` (new, rb-harness `validate/cavalry.rs`:
the attacker's horses killed by fire, mean per run; Beersheba #15 is then `metric =
"horses_killed"`, 45-110). A grade as two letters (value and attribution, as the dossiers give
them): not built; the reader takes one `grade`; the convention until it is, as E15's files already
do, is the weaker letter in `grade` and the pair in a comment. Building it means rb-data `bands`
reading `grade = "B/C"` and every consumer of the grade (tools/panel, pack-lint) choosing one: a
change of format for the next measures agent.

**Beersheba in the final run.** 1917-palestine (15 held-out bands, bands frozen at 7dcedb2, two
measurements corrected after the first result at b97889f and not re-run) is found by
`tools/panel heldout` through its pack directory; at ~6 CPU-min a seed it adds ~24 CPU-min at 4
runs (one job, ~6-10 min wall on 4 cpus), so the full plan of §15.3 is ~470 CPU-min and still
~57 min wall (Rorke's Drift). Its bands #2 and #16 were changed after a result: they stay held out
under §15.2's rule (no number of the model was moved), but the report should say they were
re-measured.

**Lechaeum 390 BC (pack 390bc, 12 bands frozen at 60e6ba5, ~3.5 CPU-min a run: ~14 CPU-min at 4
runs in the final run, found through its directory).** Its builder's two notes on the measures:
- `melee_share` is the share of *runs* with a sustained melee (more than `MELEE_STRIKES` thrusts),
  not the share of the dead killed by hand weapons; the name misleads. Not renamed here (stored
  panels key on it); its doc line in `validate/line.rs` says what it is, and the quantity the
  builder wanted is `event_count`, `event = "killed"`, `cause = ["blade", "blunt"]`, `per = { event =
  "killed" }`, as the builder wrote.
- "Share killed after the break" met at 0.30 by an artefact: a `killed` mark is dated by the death,
  so men wounded in the fight who die after the break count as killed in flight; and the run stops
  at the break. The band text that reads the quantity: `event = "casualty"` (dated when the man was
  first put out of the fight) with the same `after` and `per = { event = "casualty", side =
  "defender" }` (the share of the mora's losses taken after the break), and the scenario's break rule
  given `run_on_s` (K4) so that a flight exists to be measured. A share of the *dead* dated by
  their wound needs a key not built (`killed` selected by the time of its casualty mark).

**A band met while its scenario's main event misses.** At Lechaeum the mora breaks at 157 s
against 3,600-18,000 s, and three of the four met bands are met trivially or for another cause.
How the score treats it: the held-out score counts each band; it does not discount a met band
because another band of the scenario misses, since that would make one band's result depend on
the reading of another, chosen after the fact. What the score does instead: (a) §15.1's third
point, the per-battle view: a battle whose main event misses by orders of magnitude is one miss of
one mechanism, and its other bands say little either way; the report of the final run should give
the score per battle beside the score per band; (b) a band that is met by construction (a quantity
that cannot move in this scenario, e.g. the breaks without a line log, §15.7 above) is a fault of
the band and gets no value. The next measures agent can make (a) mechanical: `tools/panel` printing
each battle once (its share of bands met) and flagging a battle whose outcome or timing band misses
by more than its own width.

## 16. Readings corrected before the final run, the score per battle, the final run re-planned (agent T5, 2026-12-13)

T4 left the corrections of §15.4-§15.7 as lines for the builders; the builders have finished, so
they are applied here. Each is a correction of **how a band is read** (its metric or a reading key),
never of its range, value, grade or role, with one exception said as such (the drill-mine-lane
scenario, row 14). Each has a dated comment line in its pack file saying what the metric was and
why it read wrongly. None was re-run here: the final panel reads them; a stored value of the old
reading is of another measurement, and `tools/panel report` (§16.2) counts it as "re-read",
neither met nor missed.

### 16.1 The corrections

Role "HO" held out, "F" fitted. "Stored value before": the latest value of the old reading in a
stored panel or the builder's own runs (docs/44, /48, /51, /54, /55: not panel files). Every row:
**not re-run: the final panel reads it.**

| # | Pack: scenario: band (role) | Metric / reading before | After | Stored value before |
|---|---|---|---|---|
| 1 | 1415 agincourt-centre: "French first division collapses" (HO) | `attacker_breaks` (the line log, kept only where black powder is fired: none in 1415) | `side_broke`, attacker, share 0.5 | 0.00 (693c8c5): a miss by construction; no value since 8f29028 |
| 2 | 1415 agincourt-centre: "range at which the English archers opened" (HO) | `first_volley_m` (volleys of the line log: an arrow is never in it) | `event_value`, shot, defender, `stat = "first"` (§13.3) | none (693c8c5) |
| 3 | 1982 goose-green-darwin-hill: "A Coy goes to ground but does not break" (HO) | `attacker_breaks` | `side_broke`, attacker (A Coy and Tac 1: the scenario's whole attacker) | 0 in 8 runs (docs/44 §7: "vacuous"): met by construction |
| 4 | 1917-palestine beersheba-charge #3: "the charging regiments do not break" (HO) | `attacker_breaks` | `side_broke`, attacker | 0.00 on 8 seeds (docs/55): met by construction |
| 5 | 1917-palestine beersheba-charge #15: "horses of the 4th and 12th LHR killed" (HO) | a comment (no count form) | `horses_killed` (8f29028), the claim record's range 45-110, grade D (dossier A/D) | 163 on seed 1, by hand (docs/55) |
| 6 | 1917-palestine beersheba-charge #16: "from the first riders at the main trench to its surrender" (HO) | condition `state = "able"`, `count_at_most = 0` in the trench strip | **unchanged**: the record says the reading is right and the NaN is the model's. One run (seed 1, 1,500 s, rbq 7386, binary 8e9e365, the strip's men by state from `share_at` bands in a scratch copy of the pack): the first rider enters the strip at 574 s; the strip holds 36 % of the garrison (~167 men), and of them at 700 / 900 / 1,200 / 1,500 s: surrendered 7 / 13 / 19 / 21 % of the side, able 28 / 20 / 13 / 10 % (steady 21 / 16 / 7 / 6, falling back 7 / 4 / 6 / 5), **pinned 0 at every sample**, routed 1-3 %. T4's cause (pinned men counted as able) is not what the run shows: ~46 men, steady or falling back, stay in the 800 m strip to the end, the part of it no rider reaches; so "no able defender left" never comes. Any threshold short of none would be a new judgement; the default state is `able` already (T4), so the line E15 added changes nothing and is left. A line for the scenario's owner: the strip is the 4th's whole front, the dossier's "there" (Gullett p. 398) is where the riders went in | NaN on 8 seeds (docs/55) |
| 7 | 1940 haukila-night-cut: "Time from step-off to the road segment held" (HO) | `event_time` with `missing = "end"`: a run that never took the segment counted as 10,800 s, the band's own top | `missing = "drop"` (the time of the runs that take it; the share that take it is the band beside it) | 10,800 (docs/48 §6: "met only formally") |
| 8 | 1940 haukila-night-cut: "Range at which fire is first opened on the attackers" (HO), the `first_volley_m` copy | `first_volley_m` (line log: no value in 1940) | a comment: the same claim is read by E11's `event_value` band beside it | none; the claim was counted twice |
| 9 | 1944-british benouville-canal-bridge: `leaders_hit_early` (HO) | a comment (no billet in a selection) | `event_count`, wounded, attacker, `billet = ["PlatoonLeader", "PlatoonSergeant"]`, `before = 900` (T4's text; the attacker's only such billets are 25, 24 and 14 Pln's) | none |
| 10 | 1944-british benouville-canal-bridge: "PIAT bombs fired before the first vehicle kill" (HO) | `before` an event: a run with no kill counted 0 bombs (not "all its bombs", as the file said) | `missing = "drop"`: the mean over runs with a kill, as the dossier says | 0.25 (docs/51 §7), 0.12 at c073a38 |
| 11 | 1944-british benouville-canal-bridge: `leaderless_section_continues` (HO) | a comment (no per-run condition) | three bands, one per canal platoon: `event_share` of the platoon within 25 m of its assault objective after its officer's fall, `given` his fall (T4's text) | none |
| 12 | 390bc lechaeum-mora #11: "share of the mora's dead killed after the break" (HO) | `event = "killed"` (dated by the death: men wounded in the fight who died after the break counted as killed in flight) | `event = "casualty"`, `per` casualty: the share of the mora's losses taken after the break (label kept: the panel keys on it) | 0.30, met by that artefact (docs/54 §7) |
| 13 | napoleonic drill-cavalry-line: "battalion taken prisoner, share" | role HO | role F: reads the horses' `recovery_k` 15, `fit_on` this drill (3f6b821; §15.2's rule). A role, not a reading: the one row that changes the held-out count | met in the baselines (0.0 within 0-0.25) |
| 14 | 1944 drill-mine-lane: "time to a swept lane through 40 m of marked field" (HO) | the drill fielded one engineer with a detector; the band (900-2,700 s) is a detector team's time (§15.4) | **the scenario, not the reading**: an engineer lane party of an NCO and ten engineers (FM 5-31 1943 para 43.12, as drill-mine-probe-path fields it) in place of the one engineer; `[[run_limit]]` 3,600 s (the band's top and the squad's passage; a drill's default is 1,800 s) | no lane by 3,600 s on 4 runs (rbq 7302, binary 8e9e365; X2: 20,811 s with a 25,000 s limit, docs/20 §14); **after: 1,887 s on 4 runs, inside 900-2,700** (rbq 7303, same binary; the squad through 0.75, men hurt by mines 0.25: both in their fitted bands) |
| 15 | data/eras/1944/doctrine/us.toml `ap_range_m` 1,400 m | `fit_on = ["?"]` | `fit_on = ["singling-lite"]` (docs/14 §7, ce613fa). No band changes role (§15.2) | — |
| 16 | 1944-british merville-battery-breach: "British hit by mines in the slice (count)" (HO) | `mine_casualties`, both sides: Germans falling back through their own field counted | `side = "attacker"` (new key: rb-core `EngSummary::mine_casualties_side`, a counter only) | 3.25-3.50 a run, met falsely; British only 0.25-0.38 (docs/56) |
| 17 | 1944-british merville-battery-breach: "both Bangalore gaps blown" from the O group (HO) | a comment (no gap event) | `event_time`, `event = "gap"`, `text = "bangalore"`, `n = 2`, since the start (the gap is now a mark of the record) | none (docs/56 reports the first gap only) |
| 18 | 1944-british merville-battery-breach: "gaps opened in the inner wire, mean per run" (HO) | a comment (no count of gaps) | `event_count`, `event = "gap"`, `text = "bangalore"` | none |
| 19 | 1944-british merville-battery-breach: "first gap blown to the garrison overcome" (HO) | a comment | `event_time` of the defender's able men within 90 m of the objective at most 0 (the scenario's own overrun test), since the first Bangalore gap; not `end_met`, which also holds when the time runs out | none (docs/56: end_met_s - first_gap_s by hand) |
| 20 | 1944-british merville-battery-breach: "British killed+wounded+missing, share of about 150" (HO) | `side_count` share of the 107 the scenario fields | **a comment**: the record's share is of ~150; the count band beside it (30-75) reads the record's quantity; a range re-derived for 107 would be set after the first result | the builder's first result (docs/56) |
| 21 | the metrics `first_gap_s`, `first_lane_s`, `crossed_s` (every band on them: the 1944 wire and mine drills, merville-paths, Omaha) | a run without a gap, lane or crossing gave 0, and a scenario with none read 0 s: a time band with `lo` 0 met by the absence of what it times (the breaks trap again) | no value (NaN) where no run had one; the mean over the runs that had one, as before | drill-mine-lane before row 14: "0.00" |

| 22 | docs/28 §8o: Lechaeum's ledger rows (E14) | IDs P1-P6, the same as U2's suppression rows P1-P10 (G5, docs/57 §7 row 7) | A1-A6 (no row used the letter A; `tools/ledger` counts single-letter IDs); docs/54 cites none of them | — |

**Agincourt: 2 of 11 at 693c8c5, 0 of 11 at 9d36863** (G5's question: the measure's or the model's?).
The two bands met at 693c8c5 were "English killed+wounded share in the slice" (`defender_kw_share`,
0.11 in 0.01-0.15) and "French taken prisoner in the slice" (`attacker_prisoner_share`, 0.03, the
band's bottom). Neither reading changed between the two revisions: the 1415 file has no band change
from 693c8c5 to 9d36863 (`git diff 693c8c5 9d36863 -- data/eras/1415/validation.toml`: comments
only), and both metrics read the run summary, which neither T4's trap nor any front's definition
touches. At 9d36863 (G5's 4 runs, hearing and the classical switches on or off) they read 0.26 and
0.01-0.02. **So the loss is the model's**: the English lose more (bb17af4's message: English lost
0.66-0.69 of the centre in its own runs with BODY_UNDERFOOT and CO_CONTACT_HOLD on) and take fewer
prisoners. The bands whose reading changed (rows 1-2: the collapse and the archers' range) were
missed at both revisions and are "re-read" in `tools/panel report` of either panel; they cannot
account for the loss. (Prisoners at 0.03 was met at the band's edge on 4 runs: one of the two was
inside the noise.)

**Checked at 3fe81b3** (rbq 7684: merville-battery-breach, 2 runs, the committed pack; not a panel):
both Bangalore gaps at 102 s (band 600-2,400, MISS); gaps a run 4.00 (band 1.5-2.0, MISS); first
gap to the garrison overcome no value (it is never overcome: overrun 0.00); British hit by mines
2.00 (ok; both sides counted 3.25-3.50 before); British K+W 56.5 (ok). The 4 gaps are the four
torpedoes, two a party: the reading counts every gap the engineers' log records, and two torpedoes
fired at one place are two gaps in the log where the record has one. Whether gaps within a few
metres are one is for the scenario's owner (a `within_m` merge on the mark would be the general
form; not built). The fingerprints of 3fe81b3 against 5d81ee7 (same crates as its parent; rbq 7652,
seed 1, 300 s): hedgerow, la-fiere, drill-wire-bangalore identical; drill-mine-lane differs (its
scenario changed in this commit, row 14); Bénouville not run (a wip scenario the fingerprint mode
refused). The record's platforms and gaps are read only.

Merville's two other comments stay comments: "Bangalore sections fired to open one gap" is 4 or 8 by
construction (the scenario fixes four lengths a torpedo: docs/56 §1); "MGs outside the wire silenced
before the gaps" can now be timed (`before = { event = "gap" }`) but "silenced" is not "all its
men out" (`units_lost`): a count of MG teams not firing in a window is not built.

**A band on a share whose denominator the scenario does not field** (row 20; the coordinator's
question). Write the record's quantity as a **count** when the scenario fields fewer men than the
record's denominator (the count of men hit is the same quantity on any map that holds the men who
were hit); or, before any run, the share of those fielded with its range re-derived by the builder
from the record and the cut (stated in `why`: "45 of ~150 is 0.30; the 107 on the map hold all the
assault's losses, so 0.28-0.70 of 107"). Never after a result: a range re-derived then is a range
that may follow the model (§14.1). A share band already run on the wrong denominator becomes a
comment, as row 20.

**`end_met` includes the time limit** (seen on the way; rb-sim `lib.rs::end`): the end rule
"first met" is any rule, the time-up rule and the quiet run's `Inactive` included. A window
`after = "end_met"` (§15.4's pursuit) in a run that ran out of time is empty, not missing, and
counts 0. Read with a scenario whose time-up rule is not the break, or select the break itself as
a condition (`after = { event = "condition", ... }`), as row 19 does.

**Hougoumont** ("wood garrison driven out: defender breaks", fitted; not changed here: N4 is
measuring the close-order nerve on the napoleonic battles tonight, and a fitted band's reading moved
under that work would confuse its before and after). `defender_breaks` there is read from the line
log (black powder: kept), but counts the garrison's men broken in the log, not men taken or fallen,
and the whole defending side, not the wood's. The reading that says what the text says is the wood
emptied of able defenders: `metric = "event_share"`, `event = "condition"`, `side = "defender"`,
`area = [72, 300, 328, 612]` (the scenario's `wood`), `state = "able"`, `count_at_most = 0` (the
share of runs in which at some sample no able defender is left in the wood: routed, taken, fallen or
gone; the garden garrison stands outside it at y 644). For the band's owner after N4 (range
unchanged).

**The sweep for the same trap**, every validation file (built-in and directory packs): the metrics
that read the line log (`attacker_breaks`, `defender_breaks`, `defender_break_s`,
`volleys_before_break`, `first_volley_m`, `break_gap_m`) are now used only in
packs that fire black powder (napoleonic, 1863, 1879), since rows 1-4 and 8 above moved off them
(`melee_share` counts thrusts, which every era records); `attacker_kw_share` / `defender_kw_share` read the run's summary, not the log, and are
sound in any era. 390bc #1 and Bénouville's garrison had been moved to `side_broke` by their
builders. `missing = "end"` was used by one band (row 7). No band of the built-in packs was in
the trap.

### 16.2 The score per battle: `tools/panel report`

T4's answer to "a band met while the battle's main event misses by orders of magnitude" (§15.7) made
mechanical. `tools/panel report` reads stored panels only (no jobs), rescored to the bands of a
revision (`--rev`, default the working tree), and prints:

- **a row per scenario**: its tier (§15.2: `unseen` no fitted band on the battle, `seen` a fitted
  band on it, `drill`), its **outcome band(s) first** (a band whose metric reads the run's outcome:
  `attacker_wins`, `defender_holds`, `outcome_share`; chosen by the metric alone, no new judgement,
  and nothing is weighted by it), then the bands **met / read** (read: with a value), the bands with
  **no value** named as such (the metric gave none: never met or missed), and the bands **re-read**
  (the band's reading keys differ between the panel's revision and `--rev`, as rows 1-12 of §16.1:
  the stored value is of another measurement, so it is neither met nor missed in this currency);
  a flag when an outcome band misses by more than its own width;
- **a line per pack**, and per tier the bands and **each battle once** (the mean over battles of
  their share of bands met; a battle is a family of docs/panel/families.toml, else the scenario):
  §15.1's third point, so that Bénouville's or Goose Green's twelve bands on one battle weigh as
  one battle beside Flers' four;
- `--history`: one row per stored panel, all in the currency of `--rev`; `--latest`: the latest
  stored value of each band in one table, and the bands of the files that have no stored value at
  all; `--role fitted` or `all` for the other roles.

```
python3 tools/panel report docs/panel/heldout-FINAL.json --rev FINAL     # the final run, for the log
python3 tools/panel report --history --rev FINAL                         # the stored panels in its currency
python3 tools/panel report --latest --rev FINAL                          # the latest value of each band
```

The latest stored panels, in the currency of this pass's bands (no new run):

```
score per battle: HEAD latest   runs   (latest value of each band); bands of the working tree, role held_out
  cells: bands met / bands read (with a value); 'no value': the metric gave none (never met or missed);
  're-read': the band's reading changed since this panel's revision (its stored value is another measurement)
  pack           scenario                     tier    runs  outcome band(s)            met/read               share
  1415           agincourt-centre             unseen        MISS 0.00                  2/8 +1 no value +2 re-read  0.25  outcome missed by more than its width
  1916           drill-wire-shelling-1916     drill         -                          1/2                     0.50
  1916           flers-d1-1916                unseen        MISS 0.00                  3/4                     0.75
  1944           brecourt                     seen          -                          0/1                     0.00
  1944           drill-mine-blunder           drill         -                          1/1                     1.00
  1944           drill-mine-lane              drill         -                          1/1                     1.00
  1944           drill-wire-bangalore         drill         -                          1/1                     1.00
  1944           drill-wire-cutters           drill         -                          1/2                     0.50
  1944           kommerscheidt                seen          -                          0/1                     0.00
  1944           la-fiere                     seen          -                          1/2                     0.50
  1944           lanzerath                    seen          -                          0/1                     0.00
  1944           omaha-dog-white              seen          -                          2/2                     1.00
  1944-british   benouville-canal-bridge      unseen        MISS 0.00                  0/1                     0.00  outcome missed by more than its width
  1415           (pack)                                                                2/8 +1 no value +2 re-read  0.25  1 battle(s)
  1916           (pack)                                                                4/6                     0.67  2 battle(s)
  1944           (pack)                                                                7/12                    0.58  9 battle(s)
  1944-british   (pack)                                                                0/1                     0.00  1 battle(s)
  all: bands 13/27 +1 no value +2 re-read
    no fitted band on the battle   bands 5/13 +1 no value +2 re-read; each battle once (mean of its share met): 0.33 over 3 battle(s) with a value
    a fitted band on the battle    bands 3/7; each battle once (mean of its share met): 0.30 over 5 battle(s) with a value
    drill                          bands 5/7; each battle once (mean of its share met): 0.80 over 5 battle(s) with a value
  88 held_out bands of the files have no stored value in any of these panels:
    1879           drill-open-ground-1879         1
    1879           rorke-first-assaults           7
    1917-palestine beersheba-charge               16
    1940           drill-surprise-night           2
    1940           haukila-night-cut              5
    1944           drill-supp-volume-105          4
    1944           kommerscheidt-real             1
    1944           lanzerath-real                 1
    1944-british   benouville-canal-bridge        15
    1944-british   merville-battery-breach        6
    1944-british   merville-paths                 3
    1982           goose-green-darwin-hill        12
    1991           eagle-troop-73-easting         5
    390bc          lechaeum-mora                  8
    napoleonic     quatre-bras-1815               1
    napoleonic     quatre-bras-1815-69th          1
```

```

stored panels in one currency: bands of the working tree, role held_out; cells met/read (+ no value, + re-read)
  panel                                  created           no fitted band on the batt   a fitted band on the battl   drill                        each battle once, all tiers (battles)
  baseline-6ec2661.json                  2026-12-11 15:10  -                            3/3                          5/7                          0.86 (7)
  baseline-c7f1270-audited.json          2026-12-11 16:01  -                            3/3                          5/7                          0.86 (7)
  baseline-c7f1270.json                  2026-12-11 16:01  -                            3/3                          5/7                          0.86 (7)
  napoleonic-b83a5ee-contact-rules.json  2026-12-11 19:01  -                            -                            -                            -
  baseline-223d1aa-no-napoleonic.json    2026-12-11 19:34  -                            3/3                          5/7                          0.86 (7)
  t1-heldout-94424fa.json                2026-12-11 21:26  -                            2/5                          -                            0.38 (4)
  baseline-1df0920.json                  2026-12-11 22:11  -                            4/7                          5/7                          0.65 (10)
  i4-checked-847f256.json                2026-12-11 23:24  -                            4/7                          5/7                          0.65 (10)
  n1-final-ca868e6.json                  2026-12-12 00:00  -                            -                            -                            -
  heldout-693c8c5-proof.json             2026-12-12 00:28  4/12 +1 no value +2 re-read  -                            1/2                          0.42 (3)
  i6-on-a7e01e0.json                     2026-12-13 17:11  -                            4/7                          5/7                          0.65 (10)
  heldout-0c7ffcf-proof.json             2026-12-13 17:29  3/5                          -                            1/2                          0.42 (3)
  supply-off-ba36380.json                2026-12-13 17:50  -                            3/7                          4/5                          0.56 (9)
  i6-off-a7e01e0.json                    2026-12-13 17:52  -                            3/7                          5/7                          0.55 (10)
  supply-on-40bec04.json                 2026-12-13 17:52  -                            3/7                          4/5                          0.56 (9)
```

Read: of the held-out bands with a value, 5 of 13 are met on battles with no fitted band (Flers 3
of 4, Agincourt 2 of 8, Bénouville 0 of 1); counted once a battle, 0.33. Agincourt's two corrected
bands (rows 1-2) leave its old score: its 2 of 11 at 693c8c5 was 2 of 8 read, 1 with no value and 2
re-read. 88 held-out bands have never had a value; the final run gives most of them their first.
drill-mine-lane's stored 1,135 s is the drill before X2's rates and before its party (row 14): the
final run's value replaces it.

**Job files** (G5's `g5-pass2-9d36863.json`, `g5-maida-e91d170.json`: `{"what", "rev", "jobs"}`, written
by hand) are read too, one row per job with bands, named `scenario [job]`; each row is rescored
against the bands at its job's own source commit, so a re-read band is found per job. `--latest`
leaves them out (pack copies with switches set by hand are not the packs' model); `--history` and a
named file read them. `python3 tools/panel report docs/panel/g5-pass2-9d36863.json` (held out, the
bands of the working tree after §16.1):

```
  pack           scenario                     tier    runs  outcome band(s)            met/read               share
  1415           agincourt-centre [agin-on-cl unseen     4  MISS 0.00                  0/8 +1 no value +2 re-read  0.00  outcome missed by more than its width
  1415           agincourt-centre [agin-off-c unseen     4  MISS 0.00                  0/8 +1 no value +2 re-read  0.00  outcome missed by more than its width
  1991           eagle-troop-73-easting [h-73 unseen     2  MISS 0.00                  0/5                     0.00  outcome missed by more than its width
  1940           haukila-night-cut [h-hauk-on unseen     2  MISS 0.00                  2/4 +1 re-read          0.50  outcome missed by more than its width
  1944-british   benouville-canal-bridge [h-b unseen     2  MISS 0.00                  2/9 +2 no value +1 re-read  0.22  outcome missed by more than its width
  1415           agincourt-centre [h-agin-on] unseen     2  MISS 0.00                  0/8 +1 no value +2 re-read  0.00  outcome missed by more than its width
  1991           eagle-troop-73-easting [h-73 unseen     2  MISS 0.00                  0/5                     0.00  outcome missed by more than its width
  1940           haukila-night-cut [h-hauk-of unseen     2  MISS 0.50                  1/4 +1 re-read          0.25
  1944-british   benouville-canal-bridge [h-b unseen     2  MISS 0.00                  2/10 +1 no value +1 re-read  0.20  outcome missed by more than its width
  1415           agincourt-centre [h-agin-off unseen     2  MISS 0.00                  0/8 +1 no value +2 re-read  0.00  outcome missed by more than its width
  1944           kommerscheidt [v0-kommersche seen       4  -                          0/1                     0.00
  1944           la-fiere [v0-la-fiere]       seen       4  -                          1/2                     0.50
  1944           lanzerath [v0-lanzerath]     seen       4  -                          0/1                     0.00
  1944           brecourt [v0-brecourt]       seen       4  -                          0/1                     0.00
  1944           kommerscheidt [v1-kommersche seen       4  -                          0/1                     0.00
  1944           la-fiere [v1-la-fiere]       seen       4  -                          1/2                     0.50
  1944           lanzerath [v1-lanzerath]     seen       4  -                          0/1                     0.00
  1944           brecourt [v1-brecourt]       seen       4  -                          0/1                     0.00
  1982           goose-green-darwin-hill [h-g unseen     2  MISS 0.00                  0/10 +1 no value +1 re-read  0.00  outcome missed by more than its width
  1982           goose-green-darwin-hill [h-g unseen     2  MISS 0.00                  0/10 +1 no value +1 re-read  0.00  outcome missed by more than its width
  1415           (pack)                                                                0/32 +4 no value +8 re-read  0.00  1 battle(s)
  1991           (pack)                                                                0/10                    0.00  1 battle(s)
  1940           (pack)                                                                3/8 +2 re-read          0.38  1 battle(s)
  1944-british   (pack)                                                                4/19 +3 no value +2 re-read  0.21  1 battle(s)
  1944           (pack)                                                                2/10                    0.20  4 battle(s)
  1982           (pack)                                                                0/20 +2 no value +2 re-read  0.00  1 battle(s)
  all: bands 9/99 +9 no value +14 re-read
    no fitted band on the battle   bands 7/89 +9 no value +14 re-read; each battle once (mean of its share met): 0.12 over 5 battle(s) with a value
    a fitted band on the battle    bands 2/10; each battle once (mean of its share met): 0.12 over 4 battle(s) with a value
    drill                          bands 0/0
```

### 16.3 The final run, re-planned at HEAD

`python3 tools/panel heldout --plan --force --pool-cpus 16` at HEAD fb136d7 with this pass's
validation files (`--with` them): 11 packs, 29 scenarios, **118 held-out bands** (76 at §15.3;
new since: Beersheba 16, Lechaeum 8, Merville 9, Bénouville +4 of this pass, drill-supp-volume-105 4,
the two surprise drills 3; less Haukila's duplicate and drill-cavalry-line, now fitted). The plan's
costs are the median of each scenario's latest queue jobs (remote ones: wall x runs, an upper bound).

| Pack | Scenarios | Held-out | CPU-min, 4 runs | 2 runs | Note |
|---|---:|---:|---:|---:|---|
| 1944 | 12 | 18 | 32.5 | 16.3 | drill-mine-lane with the party: 12 s of wall for 4 runs on the worker (rbq 7303), under a CPU-minute |
| 1916 | 2 | 6 | 1.5 | 0.7 | |
| napoleonic | 2 | 2 | 98.9 | 49.4 | the two Quatre Bras prisoner bands; drill-cavalry-line left (row 13) |
| 1991 | 1 | 5 | 9.5 | 4.7 | |
| 1415 | 1 | 11 | 7.3 | 3.6 | |
| 1879 | 2 | 8 | 231.5 | 115.8 | Rorke's Drift, below |
| 1917-palestine | 1 | 16 | 20.2 | 10.1 | one remote validate |
| 1940 | 2 | 7 | 12.0 | 6.0 | drill-surprise-night unknown (60 s assumed) |
| 1944-british | 3 | 25 | 25.6 | 12.8 | Bénouville 16, Merville 9 |
| 1982 | 1 | 12 | 31.4 | 15.7 | |
| 390bc | 1 | 8 | 16.2 | 8.1 | one remote validate |
| **all** | **29** | **118** | **~487** | **~243** | wall on 16 cpus ~57 min: Rorke's Drift's job |

**Rorke's Drift at full length (5,400 s), from the queue's records** (`~/.cache/rbq/jobs/*/job.json`,
every job of the scenario; none has run past 1,500 s):

| Job | Where | Run | Wall | CPU |
|---|---|---|---:|---:|
| 5220 | worker-2, 1 run | to 900 s | 650 s | (remote: none) |
| 5284 | worker-2, 1 run | to 1,500 s | 1,183 s | |
| 5282, 5283 | worker-2, 4 runs on 4 cpus | to 1,500 s | 1,329, 1,346 s | |
| 5749 | worker-2, 4 runs (E9's snapshot) | to 1,500 s | 948 s | |
| 5750 | **local**, 4 runs on 4 cpus | to 1,500 s | 702 s | **1,777 CPU-s: 444 a run** |

The cost of a simulated second rises at contact: on one pool core 1.38 simulated s a wall s to 900 s
(the approach), 1.13 from 900 to 1,500 s (the rush at the wall, hand to hand; docs/45 §4). The rest,
3,900 s, is the same fight with the 400 of the push and what is left of the rush, so taken at the
contact rate (an assumption: losses thin it, the push's arrival and the melee thicken it; ±30 %).
Then a full run is ~4,630 s of a pool core, **3.9 times the 1,500 s run**:

- **CPU**: 444 x 3.9 = **~1,740 CPU-s a run locally (29 CPU-min), ~116 CPU-min for 4 runs**; the
  plan's 3,413 s a run (228 CPU-min) is the pool's wall scaled, an upper bound twice the CPU.
- **Wall of the one job (4 runs on 4 cpus)**: locally 702 s x 3.9 = **~46 min**; on worker-2
  1,330 s x 3.9 = **~87 min**; on the other worker not measured for this scenario. E9's own
  estimate was 63 CPU-min a run on the pool (docs/45 §4, at the approach's rate).

So the final run's wall is Rorke's Drift's job, 45-90 min depending on where the queue puts it;
every other job is done within ~13 min (Quatre Bras the longest, ~14 min on the pool).

**Recommendation: run Rorke's Drift at full length**, in the same command (the plan submits the
longest job first). The integration window (02:30-05:10) holds even the slow case, 90 min, and the
cut costs bands: `--cut rorke-first-assaults=1500` reads only 4 of its 7 bands as written (the
outer line held 4,500-7,200 s and the hospital have no value or a partial one at 1,500 s; the two
`side_broke` bands and "post held" read at 25 min, not 90; T4 §15.3); it saves ~85 CPU-min and
~30-60 min of wall. Cut only if the pool is offline at 02:30 and the local cores are taken (the
local wall at full length is ~46 min with 4 free cores). `--runs 2` saves CPU, not wall (the runs
are parallel).

```
python3 tools/panel heldout --plan --rev FINAL --force --pool-cpus 16     # the costs, nothing run
python3 tools/panel heldout --rev FINAL --runs 4 --force                  # the score (~490 CPU-min, ~45-90 min wall)
python3 tools/panel report docs/panel/heldout-FINAL.json --rev FINAL       # per battle, for the log
```

**Re-planned at 3fe81b3** (this pass's files committed; `tools/panel heldout --plan --force
--pool-cpus 16` with the same files, after Merville's builder finished): **11 packs, 29 scenarios,
120 held-out bands** (118 above, + Merville's three gap bands, - the share of ~150, row 20),
**~463 CPU-min at 4 runs (~231 at 2), ~51 min wall** on 16 cpus, the longest job ~50.5 min
(Rorke's Drift). By pack, CPU-min at 4 runs: 1944 32.5; 1916 1.5; napoleonic 98.9; 1991 9.5;
1415 6.0; 1879 225.2; 1917-palestine 20.2; 1940 10.1; 1944-british 23.8 (Bénouville 14.2,
merville-battery-breach 8.6, merville-paths 0.9); 1982 19.9; 390bc 15.1. **merville-battery-breach
is under-costed**: the plan takes the median of its latest queue jobs (129 CPU-s a run, remote
walls of short runs); its builder measured ~6 CPU-min a run (docs/56), so ~24 CPU-min at 4 runs:
the total is ~480 CPU-min. The recommendation on Rorke's Drift stands.

### 16.4 What remains

**Platforms in the record's track** (task 4, this pass). rb-sim `stats::record::Track` samples
every platform's place and state (able / knocked out or destroyed) at the men's sample times
(`pn`, `pxy`, `pst`; read only: the simulation is unchanged); a condition or `share_at` with
`platform = true` (or type names) counts the side's platforms, range targets and guns left out, in
`state` able, out or any. Test `validate::events::tests::platforms_in_the_track`. **A gap in wire
is a mark** (`event = "gap"`, `text` how: "cutters", "bangalore", "shell", "tracks"; its width as
the value, its place; no side or man, the engineers' log does not say who; a charge too short for
the belt is not a gap): test `gaps_as_marks`. So Bénouville's
`vehicle_attack_withdraws` is readable; its band is not written here, because the record's
quantity ("the surviving vehicles withdraw without reaching the bridge after the first is knocked
out") is the complement of what a condition finds ("a surviving vehicle reaches the bridge"), and
writing it means `lo`/`hi` of 0-0.4 for the claim's 0.6-1.0, a step the band's owner should take
with the claim record in view: `metric = "event_share"`, `event = "condition"`, `platform = true`,
`side = "defender"`, `state = "able"`, `near = "bridge_c"`, `within_m = 100`, `count_at_least = 1`,
`after` and `given` = `{ event = "knocked_out", side = "defender", target = false }`, range 0-0.4
(the share of runs in which one comes on to the bridge after the first kill).

What remains, in order:
1. **The final run** (§16.3) by the coordinator, then `tools/panel report` on it for the log.
2. **Lines for owners** (not applied here): Hougoumont's wood band (above; after N4); Lechaeum's end
   rule `run_on_s` so that a flight exists to be measured (row 12; the scenario's owner, after N4,
   who measures on Lechaeum tonight); Beersheba #16's strip (row 6); Bénouville's vehicles (above);
   1863 `horse.union_troop.recovery_k` `fit_on = ["?"]` -> the napoleonic drills (T4 §15.6; D5 is
   moving the horses' numbers to defaults tonight, so it is D5's).
3. **A grade as two letters** (T4 §15.7): not built; the convention stays the weaker letter in
   `grade`, the pair in a comment.
4. T4's events for the kernel and the comms (`Event::Resupplied`, notes when a body rallies or an
   attack stalls): their owners' (I7, I8, N4), as §15.4 says.

## 17. The final run of 14 December: readiness of HEAD and the plan (agent T6, 2026-12-13)

First pass at HEAD `1fa8890` (code) / `dc63f94` (docs/27 only on top), 21:34-23:30 UTC. A second
pass follows at about 00:45 when the agents in flight have landed; this section is re-checked then.

### 17.1 HEAD whole

- **Tests**: `tools/rbq test --rev 1fa8890` (job 8099, 3.3 min wall, 435 CPU-s): 32 test binaries,
  **394 passed, 0 failed**, 5 ignored (rb-senses). Nothing to repair. Again at `2e64367` (I8's
  and I9's code landed; job 8563, 3.9 min): **395 passed, 0 failed**, 5 ignored.
- **Packs**: `rb check-pack` of all **19** packs (8 built in, the 10 directory packs and 1815-kgl),
  each read from `git archive 1fa8890 data/eras` with its base packs beside it, `RB_WIP=1` (wip
  scenarios built), binary of I9's candidate `53fc31b` (the same `crates/` tree as 1fa8890; the
  built-in packs identical; only 1815-kgl, a directory pack, differs and was read from the archive):
  job 8245, **19 of 19 ok**. Four warnings, all "men start off the map" (K6's check, left to the
  scenarios' owners by K6): benouville-canal-bridge 7 of 139, la-fiere 4 of 166, drill-mine-lane 1
  of 24, goose-green-darwin-hill 3 of 204.
- **`python3 -I tools/pack-lint`** on the same archive and binary: exit 0, no error (its report is
  of twins and unsourced numbers, not errors).
- **Again at `68e2ce5`** (22:30: I8, I9, O4, N5, E17's 360 s cut and E18's lechaeum-hill landed
  since): check-pack of the 19 packs from `git archive 68e2ce5`, binary of N5's `0ce4fe6` (the
  same `crates/` tree): job 8636, **19 of 19 ok**, the same four warnings.

### 17.2 Every held-out band of the final run reads a number

Held-out bands added or changed since `e3c4001` (T5's last commit): **two**, both la-haye-sainte-1815
(pack 1815-kgl, E17, `583ff4b`, `e76003b`). The other validation edits since `e3c4001` are U3's five
drill-supp-trial-pass bands, all `fitted`. Measurement code changed once since `e3c4001` (I9,
`1fa8890`): a shot's sight setting is kept in the record's `Shot` mark (`other`) and selected by the
new keys `sight_min_m` / `sight_max_m`. No other selector reads `other` on a shot (vehicle marks
only; `events.rs` l. 552-554), so no band's reading moved. Three scenarios with held-out bands
changed since `e3c4001` (K6: drill-mine-blunder, drill-wire-bangalore, drill-wire-cutters start 5 m
nearer, their tails on the map): the readings are unchanged; their stored values are stale.

- la-haye-sainte "orchard abandoned by the KGL during the first assault" (`event_share` of the
  condition "no able defender in the orchard area [155,178,226,400]", 30-600 s): the orchard
  companies start inside the area (at [190,181]), the barn company outside it (y 401): readable.
  One run (job 8236, seed 1, `--limit 300`, the archive's pack, RB_WIP=1; 598 s of a worker core
  for 300 simulated s): **0.00** (the orchard still held by able men at 300 s; KGL incapacitated
  77, French 8): a number. Not a result: one seed, half the window.
- la-haye-sainte "buildings still held by the KGL at the end of the first assault"
  (`defender_holds`: DefenderHeld or AttackerBroken): the scenario's end rules give
  `defender_held` at 600 s or on time-up, `attacker_took_objective` at 4 French within 18 m of the
  yard: always a value (job 8236: **1.00**). E17 then cut the slice to 360 s (`6adee65`): the
  orchard band's window (30-600 s) is read to the run's end, so it still reads.
- lechaeum-hill (390bc, E18, `c1f99b0`, 1,500 s, four held-out bands; read by its code, not run:
  ~32 CPU-min a run): `side_broke` defender and `side_count` attacker killed per man always give
  a number; "share of the mora's dead killed hand to hand" (`per` killed) gives none only in a run
  set with no Lacedaemonian killed; "killed in the final flight" (`after` the condition "half the
  defenders routed") counts 0 in a run with no break, so with no break it reads 0 against
  100-150: a miss, never a false meet. Readable.

The 29 scenarios' latest validate outputs in the queue's records (agents' runs at near-HEAD
revisions, many on pack copies) were read for held-out bands with no value. Each such band was
checked against its metric's code; **none is a misreading**: each is an event the model does not
produce, as the band's own reading intends (`missing = "drop"` or a time of an event):
Bénouville 14 Pln and 24 Pln (no officer falls, so `given` selects no run), the PIAT's range and
bombs (no vehicle knocked out), Haukila's time to the road (never taken), Merville's path time (no
path in 3 h) and garrison overcome (never overcome), Rorke's Drift's outer line held (the runs end
early: the Zulu break), Lechaeum's time and distance to the break (with N4's rule the mora does
not break), Agincourt's time to the collapse (no collapse), Beersheba #16 (T5 §16.1 row 6). One
looked like a misreading and is not: Agincourt's archers' opening range read NaN in N5's job 8018
because N5's pack copy still has the old `first_volley_m`; the committed band is `event_value` of
`shot` (T5 row 2), and arrows are `Event::Shot` (kernel.rs `fire`, l. 1167; the same path counts
the 1.5 arrows an archer in "arrows shot per archer"), so it reads at HEAD. Corrections made: none.

### 17.3 The plan of the final run

**Before**: the agents stopped and `tools/rbq status` showing nothing queued or running (the queue
is shared: at 22:00 it held 136 queued jobs; a held-out job waits behind them otherwise). FINAL is
the commit to measure; every pack file of the run must be committed in it (the directory packs are
read from `git archive FINAL`, never the working tree: `tools/panel heldout` does that itself into
`~/.cache/rb-agents/panel-heldout/<sha12>/`; no `tools/stage-pack` is needed). `RB_WIP=1` is set by
`heldout` on every job (16 of the 29 scenarios are wip: kommerscheidt-real, lanzerath-real,
flers-d1-1916, eagle-troop-73-easting, agincourt-centre, la-haye-sainte-1815,
drill-open-ground-1879, rorke-first-assaults, beersheba-charge, drill-surprise-night,
haukila-night-cut, benouville-canal-bridge, merville-battery-breach, merville-paths,
goose-green-darwin-hill, lechaeum-mora). The scenarios are found from the band files at FINAL: a
held-out band committed later (E18's second Lechaeum slice) comes in by itself.

```
cd /path/to/vera-bella
python3 tools/panel heldout --plan --rev FINAL --force --pool-cpus 20      # 0 CPU: the list and costs; check 29+ scenarios
python3 tools/panel heldout --rev FINAL --runs 4 --force                   # the score: docs/panel/heldout-<FINAL7>.json
python3 tools/panel run --rev FINAL --only-pack 1944 --whole-packs --out docs/panel/whole-1944-<FINAL7>.json
python3 tools/panel report docs/panel/heldout-<FINAL7>.json --rev FINAL    # per battle and per band, for the log
python3 tools/panel report docs/panel/heldout-<FINAL7>.json docs/panel/whole-1944-<FINAL7>.json --rev FINAL --role all
tools/commit.sh --no-build -m "..." docs/panel/heldout-<FINAL7>.json docs/panel/whole-1944-<FINAL7>.json
```

- `--force`: several jobs pass the 10-minute job cap (lechaeum-mora, lechaeum-hill, la-haye-sainte,
  Quatre Bras); without it they are skipped. `--runs 4`, seeds 1-4, every job on 4 cpus; jobs are submitted longest
  first. The second command (`panel run`) writes to `~/.cache/rb-agents/panel-<t>.json` unless
  `--out` is given; it can be started in a second shell as soon as the first has submitted (its
  jobs are not those of `heldout`: other arguments, no shared cache). Its cost: 22 scenarios of
  the 1944 registry in one job of 4 cpus, ~500 CPU-s a run at the queue's medians, **~35 CPU-min,
  ~10-15 min wall**.
- **No `--cut` recommended.** Every long scenario is already a cut slice by its file (lechaeum-mora
  600 s, lechaeum-hill 1,500 s, la-haye-sainte 360 s since `6adee65`, Quatre Bras 600 s). Rorke's Drift is the exception to watch: at `cf56387`
  (N4's rules, as landed in `46c5637`) a run to its full 5,400 s took 380-492 s of one pool core,
  because the Zulu break and the run ends early (both side_broke bands then read 1.0); T5's
  ~116 CPU-min (46 min local, ~87 min on worker-2 for the job) holds only if the rush does not
  end. If at FINAL the plan shows Rorke's job over ~30 min and the pool is short, `--cut
  rorke-first-assaults=1500` reads 4 of its 7 bands (T5 §16.3); otherwise run it whole.
- **When a job dies.** A remote job whose ssh drops (a worker asleep) is queued again by the
  queue, and run here after a second loss; a worker that hears nothing for 90 s stops its copy
  (docs/08 §0). Nothing else is resubmitted: a job that exits non-zero (an OOM kill, a panic)
  appears in the panel as `NO RESULT (job N failed, exit X)`. Then: `python3 tools/panel heldout
  --rev FINAL --runs 4 --force --packs P --out docs/panel/heldout-<FINAL7>-P.json` for its pack
  (a built-in pack's other jobs come from the result cache; a directory pack's are run again, since
  `--pack` runs are never cached) and give both files to `report`. If the `heldout` command itself is
  interrupted, the jobs run on: `python3 tools/panel collect ~/.cache/rb-agents/heldout-<t>.json.pending`.

**Cost**, `heldout --plan` at 1fa8890 (21:55) and again at `10e432e` (22:40; per run: the median of each scenario's latest queue
jobs, remote ones as wall x cpus, so upper bounds on a local core; the medians move as agents run;
re-plan at FINAL):

| Pack | Scenarios (held-out bands) | s / run | CPU-min, 4 runs | Measured by the builders |
|---|---|---:|---:|---|
| 1815-kgl | la-haye-sainte-1815 (2) | 1,503 -> 810 | 100 -> 54 | the slice cut 600 -> 360 s at `6adee65`; E17: 60 s cost 140 s of one core (1,608 men); job 8236: 300 s took 598 s of a worker core |
| napoleonic | quatre-bras-1815 (1), -69th (1) | 1,068, 675 | 71, 45 | |
| 390bc | lechaeum-hill (4), new at `c1f99b0` (E18) | 787-1,912 | 52-128 | 1,500 s; E18's runs, few: the widest uncertainty of the plan |
| 390bc | lechaeum-mora (8) | 511-1,393 | 34-93 | 3.5 CPU-min a run when the mora broke at 157 s (docs/54 §6); with N4's rule it does not break and runs its 600 s: 1,093 s on one worker-2 core (job 7752) |
| 1879 | rorke-first-assaults (7), drill-open-ground-1879 (1) | 436, 279 | 29, 19 | Rorke at full length 380-492 s a run at cf56387 (runs end early); T5: up to 1,740 CPU-s a run if they do not |
| 1917-palestine | beersheba-charge (16) | 381 | 25 | E15: 8 seeds 8.1 min on 8 cpus |
| 1982 | goose-green-darwin-hill (12) | 299 | 20 | |
| 1944-british | benouville (16), merville-battery-breach (8), merville-paths (3) | 164, 157, 13 | 11, 10, 1 | E13: 4.4 CPU-min a run of 8,040 s; E16: Merville breach ~6 CPU-min a run (so ~24, not 10) |
| 1944 | 12 scenarios (18) | 5-134 | 31 | kommerscheidt 134, -real 111, la-fiere 56, lanzerath 42 |
| 1991 | eagle-troop-73-easting (5) | 142 | 10 | |
| 1940 | haukila-night-cut (5), drill-surprise-night (2) | 145, 12 | 10, 1 | |
| 1415 | agincourt-centre (11) | 99-173 | 7-12 | |
| 1916 | flers-d1-1916 (4), drill-wire-shelling-1916 (2) | 17, 5 | 1.4 | |
| **all** | **30 (126 held-out bands) at `10e432e`** | | **~457 (range ~420-560)** | |

**Estimated wall time.** With five jobs running concurrently, the plan gives **~23-32 min**, the longest
job lechaeum-hill or lechaeum-mora, ~18-32 min (four runs in parallel); add the FINAL build (~3-5 min
local, one build), the pool's slower cores (worker-2 ran Rorke's Drift 1.9 times slower than a
local core, T5 §16.3) and the 1944 whole-pack job: **~45-60 min in all if the queue is empty**,
~90 min if Rorke's Drift runs its full 5,400 s on worker-2. Order: `heldout` submits longest
first (the Lechaeum slices, Quatre Bras, la-haye-sainte, Rorke's Drift, ...), then the 1944 job.
**The queue must be empty of other work**: since about 21:00 a 4-cpu job goes to a worker only
when 4 of its slots are free at once, and 1-cpu jobs keep them filled (docs/27 §10, 22:15: 40
4-cpu jobs waiting, the oldest 52 minutes); every job of `heldout` and `panel run` asks for 4
cpus. With nothing else queued they fit; with agents' 1-cpu jobs beside them they are served one
at a time by the local queue (~2 h for the plan, its sum of job walls). The repair of tools/rbq the log names (a
remote-eligible job blocked past the backfill time reserves the remote workers too) is not in HEAD.

**The interim numbers are stale** (`tools/panel report --latest --role held_out` at 22:00, no new
runs): every stored held-out value comes from a panel older than at least one of today's
changes. Agincourt's 11 bands from `693c8c5` (12 December: before T5's readings, N4's switches at
`46c5637` on the classical pack that 1415 inherits, K5's walls at `4dbe46c`); Flers' 4 and
Bénouville's 1 from `0c7ffcf` (before all three); the 1944 and 1916 drills and battles from I8's
panels at `766b20b`/`e3aa2c9` (after K5's walls, before T5's readings and K6's moved drills; N4's
switches do not touch 1944 or 1916; I7's supply repair at `a200fd0` changes nothing without a
`supply` table, and no pack has one). **And `report --latest` takes I8's `i8-on-e3aa2c9.json`
(I8's five rules switched on: a candidate, not the packs' model) as the latest value for 18 bands**,
because it is a panel file, not a job file; read `--latest` only with that file out of
docs/panel (or name the files), until the final run replaces them. drill-mine-lane's stored 0 s
there is the old trap (T5 §16.1 rows 14 and 21: before the party and before "no value").
