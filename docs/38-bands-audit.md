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

