# 38. The bands audit (2026-12-11, stream G, agent B1)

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

(Filled at the end of the audit: §9.)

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

(Written with docs/39 at the end of the audit: see the section "3.4 Brécourt" below §8.)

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

