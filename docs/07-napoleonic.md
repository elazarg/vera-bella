# 07. The Napoleonic pack: calibration dossier

Draft 0.1, 2026-12-08. Extends docs/06 §2.2 (the Napoleonic stress test) and §4 step 12 (the second pack). Follows the standards of docs/03: every value has a number, a unit, a source with page or table, a grade (docs/01 §14: A engineering, B trial, C combat record, D estimate, T tuned), and a reading status.

Reading status, used in every table:
- **read**: I read the primary text, or the paper itself, and the page or table given. For the 1813 Scharnhorst tables and the Baker appendix this means the page scan, not only the OCR.
- **cited**: seen only as a quotation or summary in another work, which is named. Not checked against the source.
- **memory**: from general knowledge, not checked anywhere in this session. **Not to be used as a parameter until verified.**

*Derived* marks a unit conversion or a ratio I computed from a table.

Conversions: 1 Prussian (Rhenish) foot = 0.3139 m; 1 Prussian pound = 467.7 g, 1 Loth = 1/32 lb = 14.6 g; 1 Prussian *Schritt* (pace) ≈ 0.75 m (2.4–2.5 Rhenish ft; the trial texts do not define it, so ranges in paces carry about ±5%); 1 French *pied* = 0.325 m; 1 *toise* = 1.949 m; 1 in = 25.4 mm; 1 yd = 0.914 m.

Summary:
- **The strongest data is the Prussian trial series of 1800–1810 published by Scharnhorst (1813)**, read here from the scan. It gives hits on a 1.9 m × 31 m board wall by range for nine muskets, rifles against muskets on a man-sized panel, penetration in boards, time per 20 rounds, the effect of uneven ground, and how much repeated trials scatter. It is the component rung for musket fire (§1.2).
- **Muzzle velocity and decay** come from the Graz test of original arms (Krenn, Kalaus & Hall 1995, read): mean 454 m/s, a round ball losing about 2.5 m/s per metre near the muzzle (§1.1).
- **The battle side of musketry is weak.** Hit rates in battle are known only through a few reconstructions (Hughes 1974; Nafziger), seen here second-hand, grade C/D. The gap between trial and battle is large, the same order as docs/03 row 6 (Rowland), but no source gives it as a clean factor (§1.3).
- **Wounds**: Guthrie's Toulouse 1814 hospital return gives region shares and deaths for 1,242 wounded men, a good grade C table (§3). Bayonet wounds were rare by every surgeon's account, but no period source puts a number on it.
- **Drill** comes from the regulations themselves, both read: Dundas (British, 1798 edition of the 1792 *Rules and Regulations*) and the French *Règlement* of 1 August 1791 (§4). One value in docs/06 §3.4 needs correcting: British ranks are 30 in (0.76 m) apart, not 0.9 m, and French ranks are one *pied* (0.33 m, chest to back).
- **Morale** is qualitative: Muir 1998 and Guthrie agree that bayonets rarely crossed and that units broke at very different loss levels. That supports a nerve model, not a casualty threshold (§5).
- **Vignettes**: §7. **What the simulation needs, and what docs/06 missed**: §8.

---

## 1. Musket ballistics and accuracy

### 1.1 The weapon and the ball

| Quantity | Value | Source | Grade | Status |
|---|---|---|---|---|
| Muzzle velocity, original early-modern muskets, modern hunting black powder, charge ≈ 1/3 ball weight | mean 454 m/s; 10 of 13 guns between 400 and 500 m/s; all supersonic | Krenn, Kalaus & Hall, "Material culture and military history: test-firing early modern small arms", *Material History Review* 42 (1995) 101–109, ¶18 (https://journals.lib.unb.ca/index.php/MCR/article/download/17669/22312) | A | read |
| Velocity loss of a round ball, first 24 m | ≈ 2.5 m/s per metre (modern bullets 0.6–1.0); "spherical shot loses speed, on average, three times faster than modern bullets" | Krenn et al. 1995 ¶20 | A | read |
| Kinetic energy | "lost most of their kinetic energy within 30–50 metres" (abstract). This is the authors' summary for the whole sample, which includes guns older than 1750; treat it as qualitative | Krenn et al. 1995, abstract | B | read |
| Test sample | 14 arms from 1571 to after 1750 (5 flintlocks, 3 of the 14 rifled), 325 shots, fixed mounts, electric ignition, velocity measured at 7.5–8.5 m and 24 m | Krenn et al. 1995 ¶4–5 | — | read |
| Historical velocity measurements | Robins (1742): 509 m/s at 7.6 m; Hutton (late 18th c.): 406–504 m/s | Krenn et al. 1995 ¶19, citing Robins and Hutton | A (period ballistic pendulum) | cited |
| Hughes's figure for the French musket | 320 m/s; Krenn et al. note that Hughes gives no source | Krenn et al. 1995 ¶19 n. 10, on Hughes 1974 | D | cited |
| Replica Brown Bess (Roberts, Brown, Hammett & Kingston, *J. Conflict Archaeology* 4 (2008) 1–22) | a ball at 150 yd could pass through at least two men, even striking bone; maximum range ≈ 1,200 m computed, 202 m fired horizontally; the authors assumed 1,500 ft/s (457 m/s) and, per a blog summary, could not reach it with three modern powders | abstract, reproduced at https://bowvsmusket.com/2019/04/29/... | B | abstract read; body not read |
| Prussian infantry musket (new pattern, c. 1809) | barrel 3 ft 4 in Rhenish (1.05 m, *derived*); balls 17 to the pound (27.5 g, *derived*); service charge ¾ Loth (11.0 g, *derived*) in the new musket, 1 Loth (14.6 g) in the old; weight 10 lb 15 Loth with bayonet (≈ 5.1 kg, *derived*) | Scharnhorst, *Über die Wirkung des Feuergewehrs* (Berlin 1813), pp. 78–79, 85, 100 (archive.org `10256228bsb`) | A | read |
| French infantry musket | barrel 3 ft 7½ in (the longest of the time, says Scharnhorst); 20 balls to the pound (≈ 23 g if the Prussian pound is meant, *derived*); weight 10 lb 30 Loth | Scharnhorst 1813, pp. 78, 82 | A | read |
| British musket | 15 balls to the pound (≈ 31 g, *derived*); ¾ Loth charge in the trial; 12 lb | Scharnhorst 1813, p. 82 | A | read |
| Windage (clearance of ball in bore) | 0.07–0.10 in in Prussian trial muskets; Scharnhorst argues the lower charge is acceptable only with good powder and small windage | Scharnhorst 1813, pp. 81, 85, 102–103 | A | read |
| Powder quality | with poor powder the effect of two charges differed by as much as 83:5 (Hanover trials of 1800); "good powder" defined as one that is almost as effective damp as dry | Scharnhorst 1813, pp. 102–103 | B | read |
| Black-powder combustion products | ≈ 56% solids (K₂CO₃, K₂SO₄, K₂S), ≈ 43% gas, ≈ 1% water by mass | patent literature summarised in a search result (US 4128443); Koshi & Hatanaka 2018 model K₂CO₃/K₂SO₄ smoke nucleation | A (chemistry) | cited; agrees with docs/06 §2.2 (~55%) |
| Bullets lethal through period clothing | 36.1 g, 18.55 mm ball (a 17th-century load): V50 through linen, wool and a buff coat on gelatin 102 m/s, reached only at ≈ 600 m from a 457 m/s muzzle; clothing gave essentially no protection against direct hits | May, Critchley, Carr, Peare & Dowen, *Int J Legal Med* (2020), doi 10.1007/s00414-020-02378-x | B | read (by the wound sub-search, §3) |

**Use.** The drag law is the sphere (docs/06 `Drag::Sphere`). Graz gives the check: 454 m/s falling by ≈ 60 m/s in the first 24 m. A 27–31 g lead ball leaves supersonic and drops below the speed of sound at a range that the sphere law fixes; docs/06 §2.2 guesses 50–100 m, and that guess should become an output of the drag model, checked against the Graz deceleration, not an input.

### 1.2 Trials: hit rates by range (the component rung)

**Scharnhorst 1813, §4–§7, pp. 80–84, table pp. 81–82 (read from the scan).** Trials at Berlin, 1810 (one 1810 trial is dated in the text; the series ran 1800–1810). Target: a wall of 1-inch pine boards **6 ft high and 100 ft wide** (1.88 m × 31.4 m, *derived*), the frontage of a company. Firers: **10 infantrymen in one rank, each firing 20 rounds in his own time** (no word of command), so 200 rounds per cell. Level grassy sandy ground. Aiming points: at 100 paces 3 ft high (Prussian, French) or 1 ft (British, Swedish, Russian, which shot high); at 200 paces the middle of the wall (straight-stocked muskets fired level without aiming); at 300 paces 5 ft; at 400–600 paces 7 ft (bayonet height, one foot above the wall).

Hits per 200 rounds (first number) and balls passing through the board (second):

| Musket | 100 paces | 200 | 300 | 400 | 500 | 600 | Min. for 20 rounds at 300 paces |
|---|---|---|---|---|---|---|---|
| Old Prussian, straight stock, 1 Loth charge | 92 / 56 | 64 / 58 | 64 / 56 | 42 / 23 | 26 / 8 | 19 / 2 | 9 |
| New Prussian, curved stock, ¾ Loth | 149 / 141 | 105 / 98 | 68 / 48 | 32 / 14 | 29 / 10 | 14 / 0 | 8 |
| Same musket, larger charge (fraction partly illegible in the scan) | 153 / 153 | 113 / 113 | 70 / 70 | 42 / 34 | — | — | — |
| Prussian, Nothardt pattern, 26 balls to the lb | 145 / 145 | 97 / 94 | 56 / 43 | 67 / 22 | — | — | 8¾ |
| New Prussian on the old system, curved stock | 150 / 148 | 100 / 100 | 68 / 64 | 42 / 30 | — | — | 8¾ |
| French | 151 / 151 | 99 / 99 | 53 / 49 | 55 / 38 | — | — | 10 |
| British | 94 / 94 | 116 / 116 | 75 / 75 | 55 / 53 | — | — | — |
| Swedish | 80 / 80 | 116 / 116 | 58 / 58 | 47 / 39 | — | — | — |
| Russian | 104 / 104 | 74 / 74 | 51 / 51 | 49 / 46 | — | — | 10 |

*Derived* over the nine rows: mean hits 62% at 100 paces (range 40–77%), 49% at 200 (32–58%), 31% at 300 (26–38%), 24% at 400 (16–34%). Haythornthwaite, *Napoleonic Infantry* (1983), gives the Nothardt row as 72.5 / 48.5 / 28 per cent, which agrees with this reading (snippet via archive.org full-text search; cited).

Scharnhorst's own summary (§7, p. 84): at best, against a 6-ft wall, about **⅔ to ¾** of the balls fired pass through at 100 paces, **½** at 200, **¼** at 300, **1/9** at 400, **1/20** at 500, **1/100** at 600.

**Trial-to-trial scatter (§8, p. 85; read).** The same new musket, 200 rounds at 200 paces on level ground, repeated: **113, 105, 79 and 73 hits**; at 300 paces: **70, 69, 64, 63, 58**. A footnote says these trials "were often repeated and gave these different results". **Uneven ground**: at 300 paces hits fall by about 3 to 2 (new musket 42 against 70; old 35 against 64), because balls that fall short no longer skip into the target. At 200 paces the ground made little difference.

**Rifles against muskets (§10–§15, pp. 86–96; read).** Target: a 4 ft × 6 ft panel (1.26 × 1.88 m, about two men wide) in the middle of a 24-ft board wall. Prussian *Jäger* (10 picked men of the Guard Jäger, own rifles, patched balls, own charges), 100 rounds per range; the new infantry musket fired by infantrymen, 100 rounds per range.

| Weapon | Range (paces) | Hits on panel /100 | Hits on 24-ft wall /100 | Minutes for 10 rounds |
|---|---|---|---|---|
| Prussian Jäger rifle | 150 | 68 | 93 | 18–26 |
| — | 200 | 49 | 87 | 11–22 |
| — rested | 300 | 31 | 72 | 30–37 |
| — rested | 400 | 20 | 53 | 28–37 |
| New infantry musket | 200 | 21 | 62 | 5–8, mostly 6 |
| — | 300 | 4 | 36 | — |
| — rested | 200 | 21 | 66 | 5–8 |
| — rested | 300 | 7 | 30 | — |

Scharnhorst's conclusions (§15, p. 96): on the panel the rifle hits 2:1 at 200 paces and 4:1 at 300; on the wall 4:3 and 2:1. Rifles take 5:2 the time per round at 200 paces and 5:1 at 300, so "rifle and smooth musket achieve roughly equal effect in equal times; but the smooth musket needs three to four times as much ammunition". He adds that under enemy fire a Jäger is more likely than a line infantryman to aim at all. **Fouling**: the Jäger declared that after 20 rounds each they had to clean their rifles before firing again, and fired only 20 a day (p. 92). Russian rifles fired by trained musketeers took 15 min per 10 rounds at 300 paces, 30 min at 400 (p. 92).

**Other trials** (lower weight, mostly second-hand):

| Trial | Result | Source | Grade | Status |
|---|---|---|---|---|
| Thierbach (1866), hits on target by range | 60% at 75 m, 40% at 150, 25% at 225, 20% at 300 | Krenn et al. 1995 ¶14 | B | cited |
| Graz, original muskets fixed in a frame at 100 m, target 167 × 30 cm | scatter larger than the target for 4 of 13 guns; 6 of 10 long arms hit no better than chance; only one (a rifle) significantly better | Krenn et al. 1995 ¶9, ¶15 | B | read |
| Baker rifle, Woolwich 1800 | Baker's barrel, fixed in a frame at 300 yd, preferred over all others tried (target shown as a figure); 1803: a rifle fired from the shoulder at 100 yd with musket cartridges put about 18 rounds on the target in under 7 min (OCR of the appendix is damaged; count of hits not legible) | Baker, *Twenty-three Years Practice and Observations with Rifle Guns* (1804 ed.), appendix (archive.org `twentythreeyear00bakegoog`) | B | read (OCR, partly illegible) |
| Baker on range | "I have found 300 yards the greatest range I could fire to any certainty"; at 400–500 yd he "sometimes struck the object" | Baker 1804, text | D (one expert's opinion) | read |
| French target practice standard | target 5½ ft × 21 in; practice at 50, 100 and 150 toises (97, 195, 292 m, *derived*), first man by man without command, then on command | *Règlement* 1791, "Instruction pour tirer à la cible" (archive.org `rglementconcer12fran`) | B (regulation) | read |
| Winterfeldt's Prussian grenadiers, 1755 (outside the era) | 46% at 150 paces, 16.6% at 200, 10–13% at 300 on a 30 × 30 ft screen | Duffy, *Army of Frederick the Great*, p. 128, via kabinettskriege.blogspot.com (2016) | C | cited |
| A trial quoted by Haythornthwaite (unidentified) | 75% at 100 paces, ≈ 37% at 200, ≈ 33% at 300 | Haythornthwaite 1983, snippet | D | cited |

**Use as component targets.** Scharnhorst's wall is the musket analogue of ORO-T-160 Tables A1–A2 (docs/03 rows 1–2): the same structure (men firing in their own time at a fixed target by range), the same noise (100–200 rounds per cell, with repeat trials scattering ±20%). Proposed component bands, for a trained infantryman with a well-made musket firing in his own time, no stress, level ground:

| Range | Hits on a 1.9 × 31 m wall | Hits on a 1.26 × 1.88 m panel |
|---|---|---|
| 75 m (100 paces) | 0.40–0.77 | — |
| 150 m (200 paces) | 0.32–0.58 | 0.15–0.30 (one cell: 0.21) |
| 225 m (300 paces) | 0.25–0.38 (×⅔ on broken ground) | 0.02–0.10 (cells: 0.04, 0.07) |
| 300 m (400 paces) | 0.16–0.34 | — |

Rifle (patched ball, aimed, unhurried): panel 0.55–0.80 at 113 m, 0.40–0.60 at 150 m (one cell each, so the bands are judgement, grade B/T).

### 1.3 From trials to battle

The trial-to-battle gap is the musket analogue of docs/03 row 6. The data on the battle side is weak and second-hand.

| Datum | Value | Source | Grade | Status |
|---|---|---|---|---|
| Göhrde, 1813: a single volley at 70 yd | 66 French muskets, 27 casualties: 41% | Nafziger, *A Guide to Napoleonic Warfare*, pp. 14–15, citing von Quistorp, *Die Kaiserlich Russisch-Deutsche Legion*, p. 99; via palousewargamingjournal.blogspot.com (2012) | C | cited (two steps removed) |
| Albuera 1811: French musketry against the British | ≈ 1,500 casualties, ≈ 1.3 per 100 rounds; Hughes is said to find 3–5 casualties per 100 rounds the Napoleonic norm | Hughes, *Firepower* (1974), as summarised in an r/AskHistorians answer (2024) seen only through a search-engine summary; the post itself could not be fetched | D | cited (unreliable path) |
| Fontenoy 1745, first British volley (outside the era) | "about 25% of the shots" | Hughes 1974, quoted in a blog comment, no page | D | cited |
| Chotusitz 1742 (outside the era) | Prussians fired ≈ 650,000 rounds during their advance; enemy loss scarcely 2,500 killed and about as many wounded: ≈ 130 rounds per casualty if all were from musketry (*derived*, an upper bound on effectiveness since artillery also hit) | Mauvillon, *Histoire de la dernière guerre de Bohême*, I, 100–101, translated in Duffy, *Military Experience in the Age of Reason*, p. 209; via kabinettskriege blog | C | cited |
| Scharnhorst's warning | the trial infantryman fired at leisure; under fire a line infantryman often does not aim at all (p. 96) | Scharnhorst 1813 | D (expert) | read |

**What to do with it.** Until Hughes is read, the battle band is wide: **1–5 casualties per 100 rounds** in a firefight at 50–150 m between formed lines, with single first volleys at close range much higher (Göhrde 41%, a single case). That is a factor of roughly 5–30 below the trial wall hits at the same ranges (*derived* from §1.2), which brackets Rowland's 7–10 (docs/03 row 6). As in docs/03, the degradation must come from the nerve, smoke and fire-control mechanisms, not from a fitted factor. Hughes, *Firepower*, is on archive.org (`firepowerweapons0000hugh`) as a lending-only scan and is the first source to read for this section.

### 1.4 Rate of fire

| Quantity | Value | Source | Grade | Status |
|---|---|---|---|---|
| Prussian trial, aimed, own time | 20 rounds took the fastest man never less than 7½ min, the slowest 13–14 min; "in general 2 to 2½ rounds a minute" | Scharnhorst 1813, §4, p. 80 | B | read |
| Same, per musket type, 20 rounds at 300 paces | 8–10 min | Scharnhorst 1813, table pp. 81–82 | B | read |
| Musket, 10 rounds against the panel | 5–8 min, mostly 6 | Scharnhorst 1813, p. 95 | B | read |
| Rifle, 10 aimed rounds | 11–26 min (loose patched ball); 7–13 min with the quicker rifle cartridge | Scharnhorst 1813, pp. 91–92 | B | read |
| French drill standard, loading at will (*charge à volonté*, the combat load) | train the men to load "at least three rounds, and even four, a minute, with regularity and ease" | *Règlement* 1791, École du soldat / École de peloton, art. "charge à volonté" (§43 in the archive.org copy) | B (drill standard) | read |
| British drill: interval between the words *Make ready*, *Present*, *Fire* | one beat of ordinary time, 1/75 min (0.8 s, *derived*); "no other pause" | Dundas, *Rules and Regulations* (1798 ed.), Part on the inspection of a battalion, "firings" | B | read |
| British company firing by wings | with five companies in a wing, two pauses between one company's *Fire* and the next *Make ready*; with four, three pauses, so the first company has reloaded by the time the last fires | Dundas 1798, same section | B | read |

**Use.** Loading cycle, trained man, no stress: 15–20 s (3–4 rpm, drill standard) on the parade ground; 24–40 s (1.5–2.5 rpm) when aiming at a target in his own time (Scharnhorst). Battle rates of fire are not measured anywhere I found; they should emerge from the cycle, fatigue, fouling, misfires and stress.

### 1.5 Misfires, flints, weather, fouling

| Quantity | Value | Source | Grade | Status |
|---|---|---|---|---|
| Flintlock misfire rate, British trials 1834 | about 1 in 6.5 (≈ 15%) for flint, 1 in 165 for percussion | civilwartalk.com forum posts, no document cited | D | cited (unverified at source) |
| Rifle fouling | cleaning needed after 20 rounds (Prussian Jäger rifles) | Scharnhorst 1813, p. 92 | B | read |
| Smooth "oval" rifles foul less and clean faster; patched balls loaded carelessly turn over in the bore and change the point of impact | Scharnhorst 1813, pp. 98–99 | B | read |
| Pan priming lost on loading | with an ordinary touch-hole too much powder is spilt priming the pan in action; a conical touch-hole (self-priming through the touch-hole) lets a smaller charge be used | Scharnhorst 1813, p. 102 | B | read |
| Rain stops flintlock fire (e.g. the Katzbach, 1813) | qualitative | memory | — | memory |
| A flint lasts ≈ 20–30 rounds before needing to be changed or knapped | — | memory | — | memory |

The misfire figure is the weakest number in this section that a mechanism depends on. Docs/06 §2.2 gives "15–25% in damp, grade C/D" without a source; the only number found here is the forum's 1 in 6.5, and it is for dry trials. Keep `rounds_per_stoppage` as a grade D parameter with a weather multiplier (grade T) until the 1834 Ordnance trial report or a period source is found.

**Rain (docs/23, December 2026).** A scenario's `[weather] rain_mm_h` adds a rain misfire chance on top of the dry one: 0.25 per pull at 4 mm/h (moderate rain), proportional to the rate, at most 0.6 (rb-sim kernel `weather`, `RAIN_MISFIRE_*`, grade D after the Katzbach and Dresden accounts). At 6 mm/h a lock fails about 1 time in 2.6. A misfired lock keeps its charge and is re-primed (`Act::ClearStoppage`) as in the dry. The rain's noise (~45 dB at 1 mm/h, +10 dB per tenfold rate) is added to the ambient level and masks words of command. Training field: `drill-musketry-rain`.

### 1.6 Smoke

| Quantity | Value | Source | Grade | Status |
|---|---|---|---|---|
| Solid products | ≈ 56% of the charge mass (§1.1) | chemistry | A | cited |
| Charge per round | 11–15 g including priming (Prussian ¾–1 Loth, §1.1) | Scharnhorst 1813 | A | read |
| Persistence in a firefight | "For the two or three succeeding hours there was no variety with us, but one continued blaze of musketry. The smoke hung so thick about, that, although not more than eighty yards asunder, we could only distinguish each other by the flashes of the pieces" (Waterloo, 95th Rifles) | Kincaid, *Adventures in the Rifle Brigade* (1830), ch. on Waterloo (Gutenberg #28981) | C (eyewitness) | read |
| Smoke as a target cue | French companies passing the riflemen "gave us a volley; but as they had nothing to guide their aim, except the smoke from our rifles, we had very few men hit" | Kincaid 1830 (Gutenberg #28981) | C | read |
| Advancing out of the smoke | "This movement had carried us clear of the smoke; and, to people who had been for so many hours enveloped in darkness…" | Kincaid 1830 | C | read |
| Mass extinction coefficient of black-powder smoke | not found | — | T | — |

**Use.** A ~6 g aerosol per shot at 2 rpm per man gives ≈ 6 kg per minute from a 500-man battalion firing (*derived*). The Kincaid passage is a band for the smoke model: in still air after sustained fire, formed bodies at 80 yd (73 m) can see each other only as flashes. The puff model should produce visibility below ~70 m between two lines in sustained fire with light wind, and the musket flash and the smoke puff should themselves be cues that locate firers (§8).

---

## 2. Artillery, as far as infantry needs it

Scharnhorst 1813 covers artillery in pp. 3–77 and was read only in part here.

| Quantity | Value | Source | Grade | Status |
|---|---|---|---|---|
| Canister spread | about 25 ft per 100 paces of range: 75 ft at 300 paces, 150 ft at 600 (≈ 8 m per 100 m, *derived*); two-thirds of the balls spread inside this cone | Scharnhorst 1813, first part, section on canister (*Kartätschschüsse*), and the explanation of the first plate | B | read (OCR; page not recorded) |
| Roundshot from a gun laid level, 3½ ft above the ground | first graze ≈ 400 paces; then ricochets at ½–1° (point-blank) and onward; at 1° elevation first graze 700–800 paces, at 3° 900–1,100 | Scharnhorst 1813, explanation of the first plate | B | read (OCR) |
| A 6-ft wall hit by roundshot | at 800–1,000 paces about half the shots, at 1,500 about one in six or seven, at 1,800 one in ten (in OCR; not checked against scan) | Scharnhorst 1813, first part (page not recorded) | B | read (OCR only) |

This is enough for the area-fire port's first napoleonic munitions: roundshot as a bouncing projectile that strikes everything along its ground track, canister as a cone with a ⅔-inside-25-ft-per-100-paces spread. Full tables (pp. 3–77) should be transcribed from the scan if artillery enters the first vignettes.

---

## 3. Wounds

Collected by a sub-search on 2026-12-08; the reading status is that search's.

### 3.1 Agent

No 1792–1815 return counts wounds by weapon. What the surgeons say:

| Statement | Source | Grade | Status |
|---|---|---|---|
| Of the punctured wounds seen after Waterloo, "the greater part had been inflicted by the lance, and a few only by the bayonet"; incised wounds all by the sabre, mostly on head, face, back of neck and shoulders | J. Thomson, *Report of observations made in the British military hospitals in Belgium after the battle of Waterloo* (Edinburgh 1816), pp. 26–29 (archive.org `b33090294_0001`) | C | read |
| Chest wounds: "some … by the lance or bayonet; but by far the greater part … by musket-balls" | Thomson 1816, chest chapter | C | read |
| "A great delusion is cherished in Great Britain on the subject of the bayonet"; at Maida all the killed and wounded "suffered from bullets, not bayonets" (on Kempt's authority); "Wounds from bayonets were not less rare in the Peninsular war" | Guthrie, *Commentaries on the Surgery of the War*, 6th ed. (1862), §23, pp. 38–39 (archive.org `commentariesonsu01guth`) | C | read |
| Officers' wounds: 10 bayonet injuries of 579 | Haythornthwaite 1983 (snippet; the underlying return is not named in the snippet) | C | cited |
| Bayonet wounds ≈ 1–2% of wounded (often repeated) | no source found | — | memory |

### 3.2 Region and lethality

**Guthrie 1862, p. 158, Return No. 1, General Hospital at Toulouse, 10 April – 28 June 1814** (read from the page image by the sub-search). 1,242 men who reached hospital alive; 790 later moved to Bordeaux with outcome unknown, so death rates are minimums.

| Region | Treated | Died | Died % | Share of all |
|---|---|---|---|---|
| Head | 95 | 17 | 17.9 | 7.6% |
| Chest | 96 | 35 | 36.5 | 7.7% |
| Abdomen | 104 | 24 | 23.1 | 8.4% |
| Upper limbs | 304 | 3 | 1.0 | 24.5% |
| Lower limbs | 498 | 21 | 4.2 | 40.1% |
| Compound fractures | 78 | 29 | 37.2 | 6.3% |
| Spine | 3 | 3 | 100 | 0.2% |
| Joints | 16 | 4 | 25 | 1.3% |
| Amputations | 48 | 10 | 20.8 | 3.9% |
| **Total** | **1,242** | **146** | **11.8** | |

The region shares among the hospital wounded (limbs ≈ 65%, head/chest/abdomen ≈ 24%) are close to Reister's WWII nonfatal table (docs/03 row 15: limbs 68%), which supports docs/03 row 17: exposure, not weapon, sets where men are hit. They are survivors' shares; head, chest and abdominal hits are under-represented relative to all hits because many died on the field.

| Quantity | Value | Source | Grade | Status |
|---|---|---|---|---|
| Killed : wounded, many battles of many periods | 10 : 35; 12–15% of the wounded later die of wounds | Bodart, *Losses of Life in Modern Wars* (Oxford 1916), Austria-Hungary part, pp. 18–19 | C | read |
| Officers 1805–1815, French and allied armies | killed (incl. DOW, missing, drowned) 12,343, wounded 39,879: 10 : 32; infantry officers 10 : 29 | Bodart 1916, France part, pp. 122–124 (a misprint in the infantry row noted by the sub-search) | C | read |
| Field (primary) amputations, Peninsula 1813 | 317 operations, 27 died (Guthrie's text on p. 161 gives 310 and an estimated 45 deaths, ≈ 14.5%, inconsistent with his own table) | Guthrie 1862, pp. 160–161, Return No. 4 | C | read |
| Secondary amputations, Spain 1813 | 584 operations, 287 died, 173 cured, 124 still under treatment: more than half died | Guthrie 1862, p. 159, Return No. 3 | C | read |
| Gunshot compound fracture of the thigh | ≈ ⅔ died whether amputated or not (Guthrie); "scarcely two in ten" recovered (Percy) | Hennen, *Principles of Military Surgery* (1820), pp. 108–109 | C | read in Hennen; Guthrie, Percy cited |

**Use.** Band for "killed per man hit": Bodart's 10:29–10:35 gives KIA ≈ 22–26% of men hit (*derived*), close to docs/03 row 13 for WWII (24.5%). With 12–15% of the wounded dying later, total deaths ≈ 33–36% of men hit (*derived*). The musket ball wound table (docs/06 §2.2 "Body" row) can start from the 1944 bullet table reweighted by the Toulouse region shares, with the lower energy giving fewer through-and-through limb wounds that are fatal; nothing period-specific beyond this was found.

### 3.3 Archaeology

| Site | What it shows | Source | Status |
|---|---|---|---|
| Vilnius 1812 mass grave | MNI 3,269, mostly young men; the trauma seen is perimortem handling of bodies and looting, **not combat wounds**. The dead are retreat casualties (cold, hunger, disease). No wound data | Signoli et al., *C. R. Palevol* 3 (2004) 219–227 | read |
| Probstdorf charnel house (Aspern–Wagram 1809), 75 skulls | sharp ≈ 30%, semi-sharp ≈ 34%, blunt ≈ 25%, gunshot ≈ 11% of injuries (unit of count unclear); ≈ 47% healed, so mixed timing | Rendl, diploma thesis, Univ. Vienna (2011), abstract summary only | cited |
| Waterloo, Mont-Saint-Jean field hospital | amputated limbs with saw marks; horses killed by musket balls to the head; no lesion counts published | Glasgow University press releases (2019, 2024) | read (press only) |

Skull-only and survivor-biased: not usable for a weapon or region distribution.

---

## 4. Drill and tactics

### 4.1 British: Dundas

Source: *Rules and Regulations for the Formations, Field-Exercise, and Movements, of His Majesty's Forces*, 1798 edition of the 1792 regulations (archive.org `rulesandregulat00offigoog`), read in OCR. Section numbers are those of the 1798 edition. Grade B (drill standard), like FM 21-100 in docs/03 row 24.

| Quantity | Value | Where | Status |
|---|---|---|---|
| Pace length, heel to heel | 30 in (0.762 m) | Part I, §6 Ordinary Step | read |
| Ordinary time | 75 steps/min (0.95 m/s, *derived*) | §6 | read |
| Quick time | 108 steps/min, "making 270 feet in a minute" (1.37 m/s, *derived*) | §16 | read |
| Quickest or wheeling time | 120 steps/min of 30 in, 300 ft/min (1.52 m/s, *derived*); used for wheels, doubling and passing obstacles | §17 | read |
| Route march | ordinary step "or near two miles and a half in an hour" (≈ 4.0 km/h, *derived*), files loosened, rear ranks opened to one or two paces | Part on the march of the column, §3 | read |
| Close order | three ranks; files lightly touching, each man ≈ 22 in (0.56 m) of front | Platoon exercise; "The company is formed three deep" | read |
| Rank distance | "proper distance of one pace (30 inches)" | recruit squad, ranks | read |
| Two-deep | regulations provide for forming from three ranks into two (§64) | §64 | read |
| Officers and NCOs | one officer on the right of the front rank of each company or platoon, covered by a sergeant in the rear rank; the remaining officers and sergeants in a **fourth (supernumerary) rank three paces behind**; lieutenant-colonel six paces behind the colours; major and adjutant behind the 3rd and 6th companies | Part III, battalion formation, p. 68–69 | read |
| Purpose of the fourth rank | "The essential use of the fourth rank is, to keep the others closed up to the front during the attack, and to prevent any break beginning in the rear; on this important service, too many officers and non-commissioned officers cannot be employed" | same | read |
| Colours | between the 4th and 5th battalion companies, front rank, each covered by an NCO; three sergeants between them who move out to direct the march in line | same | read |
| Fire on halting | when the advancing line halts, firing begins "instantly … at the word Halt", the battalion having been told the kind of firing during the march | inspection section | read |
| Firing by files | each company fires independently; "when the right file presents, the next makes ready, and so on"; each man reloads and fires again without waiting | inspection section | read |
| Platoon firing begins from the centre, not the flanks, after an advance | | inspection section | read |

### 4.2 French: Règlement of 1791

Source: *Règlement concernant l'exercice et les manœuvres de l'infanterie du 1er août 1791* (archive.org `rglementconcer12fran`), read in OCR. **Caution:** this copy mentions voltigeurs and gives the rank distance as "un tiers de mètre" in a footnote, so it is a later printing (after 1804) of the 1791 text, possibly with amendments. Grade B.

| Quantity | Value | Where | Status |
|---|---|---|---|
| Ranks | three, by height: tallest third in front, shortest in the second rank, the rest in the third. In peacetime manoeuvres, two ranks | Formation, opening | read |
| Rank distance | one *pied* (0.325 m), measured from chest of the man behind to back of the man in front ("sera d'un tiers de mètre") | Formation | read |
| Ordinary pace | 2 *pieds* (0.65 m) heel to heel, 76/min (0.82 m/s, *derived*) | École du soldat, 3rd lesson, §20 | read |
| Accelerated pace | 100/min (1.08 m/s, *derived*) | §107–108 | read |
| Charge pace | "in the charge and whenever great speed is needed this pace may be brought up to 120 a minute", but troops are exercised normally only at 100 because a body marching long at 120 "can hardly fail to come apart" | §108 | read |
| Touch of elbows | men keep light contact with the elbow of the neighbour on the guide side | École du soldat | read |
| Officers | captain at the right of the front rank of his company; lieutenant and sous-lieutenant as file-closers two paces behind; sergeants as file-closers or in the third rank | Formation, "Place des officiers et sous-officiers" | read |
| Loading at will | 3, even 4 rounds a minute (§1.4) | École du peloton | read |

### 4.3 Line, column, square, skirmish order

- **Line against column.** The classic analyses are Oman's ("Column and line in the Peninsular War", 1910), Ross, *From Flintlock to Rifle* (1979), Nosworthy (1996) and Muir (1998). Not read here. Muir's argument, through his reviewers, is that most combats were "a test of will or nerve" and that formation mattered through its effect on cohesion and fire (§5).
- **Square against cavalry**: Muir, p. 130, quoted in a review (deepfriedhappymice.com): cavalry "would not charge home on steady well-formed infantry"; its hope was that the infantry "would waver and give way" (cited). Square frontages and the number of ranks (four deep in British practice) are in Dundas §207 onward and were not extracted.
- **Skirmish order**: British light infantry drill (de Rottenburg, *Regulations for the Exercise of Riflemen and Light Infantry*, 1798/1803) and the bugle-horn calls are the sources for intervals and signals. **Not read.** Pairs of men ("files") with one always loaded is a common description (memory).
- **Pace of an attack**: the French charge pace of 120/min (§4.2) and British quickest time 120/min are the same cadence; with the French 0.65 m step and British 0.76 m step that is 1.3 and 1.5 m/s (*derived*). A column closing from 300 m at these speeds needs 3½–4 min, which is the time a defending line has for three to eight rounds per man at the rates in §1.4 (*derived*).

### 4.4 Command signals

| Quantity | Source | Status |
|---|---|---|
| Words of command: *Make ready, Present, Fire*, one beat of ordinary time apart (0.8 s) | Dundas 1798 | read |
| Drum beats (the French *batteries d'ordonnance*: *la générale*, *l'assemblée*, *aux champs*, *la charge*, *le ban*…) and British bugle-horn calls for light infantry | regulation sets exist; **not read** | — |
| Officers to be "loud, decided, and pointed, in their words of command" (inspection criterion) | Dundas 1798 | read |

The code sets for drum and bugle are still missing. They are short (a dozen to two dozen calls) and should be transcribed from the regulations before the comms pack is written.

---

## 5. Morale and cohesion

| Claim | Source | Grade | Status |
|---|---|---|---|
| Bayonet fighting was rare; the British belief in it is "a great delusion"; at Maida no one was wounded by the bayonet | Guthrie 1862, §23, pp. 38–39 | C | read |
| Most combats were "primarily a test of will or nerve"; casualties "played a smaller role than one might think"; some units rout after very few losses, others take "very severe casualties and still hold"; casualties act through cohesion | Muir, *Tactics and the Experience of Battle in the Age of Napoleon* (1998), via a review (deepfriedhappymice.com) | C/D | cited |
| Cavalry is "essentially a weapon of fear" against infantry and does not charge home on steady infantry | Muir 1998, p. 130, via the same review | C/D | cited |
| The supernumerary rank exists to keep the ranks closed and stop a break starting in the rear | Dundas 1798 (§4.1) | B (doctrine) | read |
| Under fire a line infantryman often does not aim | Scharnhorst 1813, p. 96 | D | read |
| Ardant du Picq, *Études sur le combat* (1880): moral effect of the advancing mass, the rear ranks as the place where flight starts | — | D | not read here |

**Use.** There is no source for "a battalion breaks at X% casualties", and Muir explicitly argues against such a threshold. The bands should be outcome shapes, not thresholds:
- contact with the bayonet is rare: in most charges one side gives way before contact (Guthrie, Muir; qualitative, so as a band: bayonet wounds < 5% of wounds, and charges ending in sustained melee are the exception, not the rule);
- loss at the moment of breaking varies widely across units (Muir), so the nerve model, not a casualty threshold, must decide it. A run set where all broken units break at the same loss fraction fails this band;
- the Albuera Fusiliers (§7) are the high end: units that held through very heavy loss.

---

## 6. Fatigue, load, marching

| Quantity | Value | Source | Grade | Status |
|---|---|---|---|---|
| Route march, British | ordinary step, near 2½ miles an hour (4.0 km/h) | Dundas 1798 | B | read |
| Prussian musket mass with bayonet | ≈ 5.1 kg (10 lb 15 Loth) | Scharnhorst 1813, p. 100 | A | read |
| Old Prussian, British, Swedish, Russian muskets | 12 lb each (≈ 5.6 kg, Prussian pound, *derived*) | Scharnhorst 1813, pp. 81–82 | A | read |
| Total soldier's load, Peninsula, ≈ 25–30 kg (often quoted ≈ 60 lb) | — | — | memory |
| Rounds carried, ≈ 60 per man (cartridge box plus pouch) | — | — | memory |
| The Light Division's march to Talavera (1809), distance and time disputed | — | — | memory; Oman vol. II to check |

The Pandolf model already in the kernel handles load and speed. What is missing is the load itself (knapsack, greatcoat, blanket, canteen, 60 rounds, musket), which is grade A once taken from a period equipment list, and the ordinary-time march as the cadence for long approaches.

---


## 7. Vignettes

Collected by a sub-search on 2026-12-08 from Oman, Fortescue, Bunbury and Verner, read on archive.org and Gutenberg; return tables were checked on the page images. Status labels are that search's. Not obtained: Hughes, *Firepower*; Fortescue vol. VIII; Napier; the London Gazette return; Reynier's dispatch (only Oman's quotations of it).

### 7.1 Summary

| # | Action | Scale | Why | Reliability | Fits the entity tier? |
|---|---|---|---|---|---|
| N1 | Maida: Kempt's light battalion against the 1er Léger, 4 July 1806 | ≈ 700 in line, two deep, against ≈ 1,600 in two battalion columns | Line against column on open level ground, with a volley count, ranges, and returns for both sides at battalion level | **Medium–high** | Yes: two to three battalions, no artillery in the decisive phase |
| N2 | Albuera: the Fusilier brigade against Werlé, 16 May 1811 | 2,015 in line against 5,621 in three regimental columns | A sustained close-range firefight that neither side broke at once; the winner lost half its strength | **Medium** (French loss uncertain by ≈ 30%) | Yes, at brigade scale; needs artillery firing into the line |
| N3 | Barba del Puerco, night of 19–20 March 1810 | ≈ 200 riflemen (95th) against ≈ 600 voltigeurs, 1,500 in reserve | Small-unit night fight at a bridge, fire at ≈ 15 yd, no artillery | **Medium–low** (British loss 14 or 23 by source) | Yes; individual tier, uses the existing night machinery |
| N4 (reserve) | Bussaco: Light Division at Sula, 27 Sept 1810 | 43rd and 52nd (≈ 1,750) hidden in a sunken road, skirmish screen ≈ 1,400, against ≈ 6,500 of Loison | Reverse-slope ambush: volley at "ten paces" and a wrap-around | Medium | Partly: the steep climb dominates and there are no timings |

### N1. Maida, 4 July 1806: Kempt against the 1er Léger

**Sources.** Oman, *Studies in the Napoleonic Wars* (1930), ch. III, pp. 37–72, with tables pp. 70–72 (archive.org `studiesinnapoleo0000unse_b4q8`): Oman worked from Reynier's dispatch and the French morning states in the French archives, de Watteville's notes, a Colborne letter and Boothby's diary (read). Bunbury, *Narratives of Some Passages in the Great War with France* (1854), pp. 242–249: Stuart's quartermaster-general, an eyewitness (read). Fortescue, *History of the British Army* V, pp. 344–355, from War Office records (read).

**Map sketch (text).**
```
   French position on the heights (Maida) ── descend ≈ 08:45 ──►
   level sandy plain; mirage and dust; heat
   1er Léger: 2 battalion columns, ≈ 800 each,         42e Ligne    23e Léger
   column of companies ≈ 60 wide × 14 deep (Oman)      (vs Acland)  (vs Cole)
            │  closing at the charge pace
            ▼
   Kempt: light battalion + 35th flankers, line two deep, 7 coys,
   ≈ 700 men on ≈ 350 yd (320 m) of front          Acland   Cole   (Oswald)
   Lamato stream and scrub on the British right; 20th Foot arrives late on the left flank
```

**Forces.**
- British (Oman p. 70, read): Kempt's light battalion 25 officers, 510 men, plus the 35th's flankers 8 officers, 151 men; Fortescue (p. 346 n.) "say 630 firelocks". Whole force ≈ 5,200 all ranks, ≈ 4,400 in the advance.
- French (1 July return, Oman pp. 46, 71, read): 1er Léger 1,810; 42e Ligne 1,046; 23e Léger 1,266; 1st Poles 937; Swiss 630; 9th Chasseurs 328; total 6,440. Reynier claimed 5,050–5,360, contradicted by his own morning state.
- **Conflict:** Bunbury (p. 244) says the 1er Léger had "three battalions" and "advanced in line"; Oman (p. 53) and Fortescue (p. 347) say two battalion columns, front ≤ 60 yd, ≈ 240 muskets able to fire.

**Timeline.**
- ≈ 08:45 the French descend (Oman p. 50; Fortescue p. 344).
- Kempt fires **three volleys**: at **150, 80 and 20 yd** (Oman p. 54) or **115, 80 and 30 yd** (Fortescue p. 347, who adds that Kempt halted before the third and the French fire was feeble). Neither names his source.
- Reynier (quoted by Oman p. 54): the British held fire to "half musket shot"; the column broke at **15 paces**.
- Bunbury (p. 245): "the rest of the enemy's brigade broke before their bayonets crossed"; only a few reached the bayonets (Oman p. 57, Fortescue p. 347). Stuart's dispatch claimed bayonets crossed; Fortescue (p. 354) calls this "at best doubtful". Guthrie (§3.1): no bayonet wounds at Maida.
- Next to it: Acland's brigade opened on the 42e at **300 yd**, which broke after **two volleys** (Oman p. 58; Fortescue p. 348). Cole engaged ≈ 20 min after Kempt; the 20th's volley at 50 yd broke the chasseurs. The whole battle lasted "little more than two hours" (Fortescue p. 351).

**Losses.**
- Kempt's light battalion and flankers: 1 officer, 7 men killed; 1 officer, 42 men wounded: **51** (Oman p. 70 table). British total 327 (the table; Oman's text on p. 64 differs by two).
- 1er Léger: 1,810 present, 953 at the next muster: ≈ **427 killed and wounded and ≈ 430 prisoners** (Oman pp. 57–62, table p. 72). The muster was later, so stragglers are included.

**Limits.** The volley ranges disagree and are unsourced; the formation of the 1er Léger is disputed (column in Oman and Fortescue, line in Bunbury); the French losses come from a later muster; nobody times the interval from first volley to rout.

**Proposed bands** (the 1er Léger attacks Kempt's line on open level ground; no artillery):

| Metric | Band | Basis |
|---|---|---|
| Outcome | attacker breaks in ≥ 60% of runs | one historical case; Muir's point that well-handled lines usually won the firefight |
| Contact | sustained melee in < 20% of runs; contact limited to a fringe | Bunbury, Oman, Fortescue, Guthrie |
| Volleys by the line before the break | 2–4 | 3 in both accounts |
| Range of the first volley | 90–150 m | 115–150 yd (105–137 m) |
| Range at the break | 10–35 m | 20–30 yd; Reynier's 15 paces |
| Defender killed and wounded | 3–15% of the line | 51 of ≈ 694 (7%) |
| Attacker killed and wounded | 15–35% | 427 of 1,810 (24%) |
| Attacker prisoners | counted separately; ≈ 20–30% when a pursuit is modelled | ≈ 430 of 1,810 |
| Loss ratio, killed and wounded only | 4:1 to 20:1 | ≈ 8:1 |

A second slice (Acland against the 42e, opened at 300 yd, broke after two volleys, ≈ 36% loss) is a counter-check that a shaken column can break at long range.

### N2. Albuera, 16 May 1811: the Fusilier brigade against Werlé

**Sources.** Oman, *History of the Peninsular War* IV (Gutenberg #56812; page numbers from the scan): narrative pp. 382–393; Appendix XV (Beresford's report and British returns); Appendix XVI (French strengths from the 1 May return in the Archives Nationales; losses from Soult's return signed by Mocquery, 19 July) (read). Blakeney's letter (CO 2/7th, *United Service Journal* 1841), quoted by Oman p. 392 (cited).

**Forces.** Myers's brigade in line: 1/7th 27 officers / 687 men, 2/7th 28/540, 1/23rd 41/692: **2,015**. Werlé's brigade in three regimental columns, each two companies wide and nine deep: 12e Léger 62/2,102, 55e 58/1,757, 58e 55/1,587: **5,621**. Oman (p. 391): about 120 French muskets could fire against about 500 British per column.

**Terrain and timeline.** Rolling open ground; the French came up to meet the Fusiliers, who had advanced under artillery fire. Each battalion engaged one column. Blakeney: "The French faced us at a distance of about thirty or forty paces" (23–30 m, *derived*). French officers tried to deploy and failed. Duration "some minutes—possibly twenty" (Oman's estimate). The French broke uphill; the Fusiliers followed, firing, under artillery fire.

**Losses.** Fusiliers **1,045** (4 officers, 186 men killed; 39 officers, 810 men wounded; 6 missing): 52%. Werlé **1,448** by Soult's return (26%); Oman estimates "well over 1,800" or "close on 2,000" (pp. 392, 395), because Martinien's lists name 362 officer casualties against 241 returned.

**Context in the same battle.** Hoghton's brigade lost 1,044 of 1,651 (63%) in a half-hour duel at about 20 yd (Sherer, eyewitness, in Oman p. 387) without breaking. Colborne's brigade was caught in line by ≈ 800 Polish lancers and hussars in a hailstorm: the 1/3rd, 2/48th and 2/66th "annihilated in five minutes", losing 1,258 (table; the text gives 1,190 men), 479 of them prisoners; the 2/31st formed square and lost 155.

**Limits.** French loss uncertain by ≈ 30%; the Fusiliers' loss includes artillery fire in the advance and pursuit; brigade scale.

**Proposed bands** (needs artillery on the French side, or the band for the line's loss is lowered):

| Metric | Band | Basis |
|---|---|---|
| Outcome | the columns break in ≥ 50% of runs, despite being 2.8:1 in men | history; ≈ 4:1 in muskets able to fire |
| Range of the firefight | 20–40 m | 30–40 paces |
| Duration of the close firefight | 5–30 min | "possibly twenty" (estimate) |
| Line's loss, winning | 35–60% | 52% |
| Columns' loss | 20–40% | 26% returned, 32–35% estimated |
| A unit can lose more than half and still not break | must occur in some runs | Fusiliers 52%, Hoghton 63% |

Colborne gives a cavalry band for later: a line taken in flank by cavalry in poor visibility loses ≈ 80% in ≈ 5 min, a large share as prisoners.

### N3. Barba del Puerco, night of 19–20 March 1810

**Sources.** Oman, *History of the Peninsular War* III, p. 238 (read). Verner, *History and Campaigns of the Rifle Brigade* pt 2 (1919), pp. 93–97, drawing on Simmons's journal and Wellington's dispatches (read; Simmons and the dispatches cited).

**Map sketch (text).**
```
   French side (Ferey's brigade, ≈ 3,000; 6 voltigeur coys ≈ 600 lead, ≈ 1,500 in reserve)
   ───────────── deep rocky gorge, river loud ─────────────
                bridge ≈ 300 ft (90 m) long
   British side: picket at the bridge (O'Hare's company, 53), sentries overrun;
   rest of 4 companies 1/95th (≈ 200 in the 3 engaged) in the village behind
   night dark and stormy; the river masks the approach
```

**Timeline (Verner).** Sentries overrun; fire exchanged at "about fifteen yards"; Simmons's party held ≈ 15 min; O'Hare's company came up and held ≈ another 15; Beckwith arrived with two companies and charged with sword-bayonets; the French were driven back over the bridge.

**Losses.** British: 1 officer and 3 men killed, 10 wounded, **14** (Oman); **23** (Verner: O'Hare's company 1 officer and 5 men killed, 7 wounded; the reserve companies 2 killed, 8 wounded). French: 2 officers and 45 men killed and wounded (Oman); "over fifty", with 2 officers and 12 men killed and 5 wounded left on the ground (Verner).

**Limits.** One side's memoirs and regimental history; French strength is a British estimate; two British loss figures.

**Proposed bands.**

| Metric | Band | Basis |
|---|---|---|
| Outcome | defenders hold the bridge in ≥ 50% of runs | history |
| Duration of the fight before the counter-attack | 15–45 min | ≈ 30 min |
| Engagement range | ≤ 30 m | ≈ 15 yd |
| Defender loss | 5–15% of ≈ 200 | 14–23 |
| Attacker : defender loss | 1.5:1 to 4:1 | ≈ 50 : 14–23 |

### N4 (reserve). Bussaco, Light Division at Sula, 27 September 1810

Oman III, pp. 370–382, Appendices X, XII–XIII (read). The 43rd (40 officers / 804 men) and 52nd (29/946) lay in a sunken road behind a skirmish screen of the 95th (> 700) and 3rd Caçadores (600). Loison's ≈ 6,500 climbed in battalion columns (the 26e "a front of a company only … depth of three battalions", p. 380). The volley came "at ten paces", then three companies at each end wheeled in (p. 381). Losses: 43rd 8, 52nd 16, 95th 41, Caçadores 89 (table) or 78 (text); Loison 1,252 by the French return. Bands it would carry: hidden line loss ≈ 1–3%, screen ≈ 5–15%, attacker ≈ 15–25% across the whole climb. Not first choice: the steep climb in mist dominates and there are no timings.

### Ranking

1. **N1 Maida (Kempt)** first: the cleanest line-against-column case, open ground, no artillery in the decisive phase, returns both sides, a volley count.
2. **N2 Albuera (Fusiliers)** second: calibrates sustained close-range attrition and units holding under very heavy loss; needs artillery.
3. **N3 Barba del Puerco** as the small-unit check: it uses the night, voice and individual-tier machinery already built for docs/03 V3.

---

## 8. What the simulation needs

Cross-referenced to docs/06 §2.2 ("What is missing or breaks") and §4 step 12.

### 8.1 Already in docs/06, now with data

| Need (docs/06) | Data from this dossier |
|---|---|
| Close order (§2.2, §3.4) | Dundas: 22 in per file, three ranks, ranks one pace (30 in) apart, supernumerary rank 3 paces behind; French: three ranks, 1 *pied* chest to back, touch of elbows (§4) |
| Standing under fire | Dundas's fourth rank and its purpose (§4.1); lying down on order exists in practice (Sula, N4) |
| Volley fire control | words 0.8 s apart; firing by companies and wings with set pauses; file firing; fire on the halt (§1.4, §4.1) |
| Loading cycle, misfires, fouling | 3–4 rpm drill, 1.5–2.5 rpm aimed (§1.4); misfire 1 in 6.5 (grade D, §1.5); rifle cleaning after 20 rounds |
| Round-ball drag | Graz deceleration as a component check (§1.1) |
| Black-powder smoke source | 11–15 g charge, ≈ 56% solids; Kincaid's 80-yard band (§1.6) |
| Threats that are not bullets (`Closing`) | column closing at 1.3–1.5 m/s from ≈ 300 m: 3½–4 min of fire (§4.3) |
| Drum and bugle codes | regulations exist; **code sets not yet transcribed** (§4.4) |
| Musket-ball wounds | Toulouse region and death table; Bodart's 10:29–35 killed to wounded (§3) |
| Cavalry | Colborne at Albuera as the band (N2); Muir's "weapon of fear" |
| Organisation | British 10 companies, French battalion of 6 fusilier + grenadier + voltigeur companies (§4; *Règlement* copy is a post-1804 printing) |

### 8.2 Missed or under-specified in docs/06

1. **Correct a value.** Docs/06 §3.4 gives `rank_distance_m = 0.9` citing Dundas. Dundas gives one pace, **30 in (0.76 m)**. The French rank distance is **0.33 m chest to back**. And `step_m = 0.76` is British; the French pace is **0.65 m at 76, 100 and up to 120 per minute**.
2. **Musket balls ricochet.** Docs/06 gives ricochet only to roundshot. Scharnhorst shows hits at 300 paces falling by a third on broken ground because balls that fall short no longer skip into the target, and level-aimed balls first strike at 200–250 paces and skip to 400–500 (pp. 79, 85). Ground grazing needs a bounce law for spheres by soil type.
3. **One ball, several men.** Roberts et al.: a ball at 150 yd passes through at least two men; Scharnhorst: 3⅗ one-inch boards at 100 paces, 2⅖ at 200, 1⅖ at 300 (p. 80). A ball must continue after a body hit with its remaining energy, so rear ranks and the second line take hits. Today a projectile probably stops at its first hit.
4. **Aim point by doctrine and weapon bias.** Without a rear sight the firer holds a point set by range and by the musket (Scharnhorst's aiming points; British, Swedish and Russian muskets shot high, so they hit more at 200 paces than at 100). `Sights::PointOfAim` needs a per-weapon vertical bias and a per-doctrine aim-height table. "Level, without aiming" is a fire mode of its own.
5. **Own ranks block fire.** In a column only the front companies fire (≈ 120–240 muskets of 800–2,000, N1 and N2). The number of muskets that can fire must come from geometry: a man may not fire through a friend in front of him. The three-rank line fires its third rank poorly or not at all (memory: the French practice and Napoleon's complaint; to verify).
6. **Deploying under fire fails.** Werlé's officers tried to deploy from column to line and could not (N2). Formation changes need a duration, and the drill must be breakable by fire and nerve.
7. **Prisoners as a main loss.** Half the 1er Léger's loss and 479 of Colborne's were prisoners. Surrender exists (docs/03 V2) but pursuit and the taking of prisoners in a rout do not; docs/06 mentions pursuit only for the ancient melee. Bands must count prisoners separately.
8. **The strike mechanism is needed here too.** Docs/06 assigns melee to the ancient pack. The Napoleonic pack needs at least the bayonet for the fringe contact and the sabre and lance for cavalry against broken or flanked infantry (Colborne: ≈ 80% loss in 5 min).
9. **File-closers as an input to nerve.** Dundas's fourth rank exists "to prevent any break beginning in the rear". That is a nerve input (an NCO behind you) and a doctrine role (closing gaps after casualties), not only a slot.
10. **Smoke and flash as cues.** Firing at flashes through the smoke (Kincaid at Waterloo) and at the smoke of the riflemen (Kincaid's retreat) means a discharge must create a percept that locates the firer, and its own smoke must blind the firing line. Docs/06 has smoke as an obscurant only.
11. **Weather on the weapon.** Rain and damp raise misfires and can stop fire (memory: the Katzbach); powder quality changes velocity (Scharnhorst pp. 102–103). Colborne's disaster came in a hailstorm that hid the cavalry. A weather state must reach the lock, the powder and the senses.
12. **Rifle cleaning as a state.** After ≈ 20 rounds a rifle must be cleaned (Scharnhorst p. 92); the patched ball's loading time is 2½–5 times the musket's. Fouling is a weapon state that lengthens loading and, for rifles, forces a pause.
13. **Lying down on order.** Docs/06's `HoldRanks { kneel_on_order }` should also allow lying down on order (the Light Division in the sunken road, N4).
14. **Trial scatter in the bands.** Repeat trials scattered 73–113 hits per 200 rounds in the same conditions (§1.2). Component bands should be at least that wide; the harness should not chase the mean of one trial cell.
15. **Loss categories.** Returns split killed, wounded, missing and prisoners, and musters taken weeks later include stragglers (N1). Run summaries need the same categories to be comparable.

---

## 9. Gaps and next sources

- **Hughes, *Firepower* (1974)**: archive.org lending scan `firepowerweapons0000hugh`. The battle-effectiveness reconstructions (Albuera, Talavera, Maida) and the trial-to-battle comparison are the main missing data (§1.3). Highest priority.
- **Muir 1998** (`tacticsexperienc0000muir`, lending) and **Nosworthy 1996** (`withmusketcannon0000nosw`, lending): only reviews and search snippets were seen. Muir's casualty analyses would give the spread of losses at which units broke.
- **Misfire rates**: the 1834 Ordnance flint/percussion trial is quoted only by forum posts. Find the report or a period source (e.g. *Aide-mémoire to the Military Sciences*; Hawker).
- **Drum and bugle code sets**: French *batteries d'ordonnance*; British bugle-horn calls; de Rottenburg's light infantry regulations (1798) for skirmish intervals.
- **Scharnhorst's artillery chapters** (pp. 3–77): to transcribe from the scan when artillery enters a vignette.
- **Larrey** and the 1816 *Edinburgh Medical and Surgical Journal* Waterloo reports: not searched; the only weapon-share data would come from these.
- **Sources of the Maida volley ranges**: Oman's 1908 *RA Journal* article and Kempt's or Colborne's letters, to resolve 150/80/20 against 115/80/30 yards and line against column.
- **Albuera cross-checks**: Fortescue VIII, Napier, Dempsey (2008).
- **Smoke**: no mass extinction coefficient for black-powder smoke; grade T until a measurement or a re-enactment visibility test is found.
- **Load and marching**: a period equipment list for the soldier's load; Oman II on the Light Division's march to Talavera.

---

## 10. Implementation status (pack `napoleonic`, first version)

What exists, so the gaps above can be read against it.

- **Pack** `data/eras/napoleonic`: Brown Bess India Pattern, Charleville 1777 AN IX, Baker rifle
  (sphere drag, ball masses from Scharnhorst, Graz muzzle velocity, dispersion fitted to
  Scharnhorst's wall and panel, misfire 1 in 6.5, fouling, smoke solids, muzzle reach, bayonet);
  British (Dundas) and French (*Règlement* 1791) close-order drill as doctrine `close_order`
  tables; role tags (captain, subaltern, sergeant as file closer, drummer, private); formed
  bodies `[formed.*]` for Kempt's light battalion and a battalion of the 1er Léger; Maida bands.
- **Mechanisms** (era-agnostic, inert without the pack's data, 1944 results unchanged):
  `Drag::Sphere` with a sphere Cd(Mach) table (rb-effects `ballistics`); muzzle ahead of the eye
  (`muzzle_ahead_m`: a musket fires past the rank in front, not through it); a misfire that
  keeps the charge (re-prime with `ClearStoppage`); fouling slowing the reload; a black-powder
  puff per discharge merged into drifting clouds (`SmokeKind::BlackPowder`, rb-effects `powder`)
  that blinds the firing line through the existing smoke model; `Act::March` (cadence) and
  `Act::Strike` (bayonet thrust, kernel `musket`); close-order controllers (rb-doctrine
  `close_order`: places in the ranks, rear rank closing up, words of command by voice codes with
  the commanding officer's words repeated by the captains, volleys, fire at will on the halt or
  when faltering, the charge, pursuit and halt, flight, surrender to a standing enemy);
  close-order nerve inputs for units marked `close_order` (rb-senses: formation comfort against
  pinning, the shock of men falling around, contagion of flight); the line-fight record and
  measures (rb-sim `linefight`) behind the bands.
- **Scenario** `maida-1806` at half scale (4 of Kempt's 7 companies against one battalion of the
  1er Léger, ~395 against ~800), the columns starting 250 m out.
- **Not yet**: ricochet and pass-through of balls (§8.2 items 2–3), per-weapon aim bias and
  level fire (4), formation changes under fire (6), pursuit by formed bodies beyond a short
  charge (7: prisoners come only from broken men overtaken), drum and bugle codes (§4.4),
  weather on the lock (11), lying down on order (13), cavalry and artillery, the full-scale
  fight (every man perceives every man: ~3 CPU s per simulated s at 2,300 men).

---

## 11. Hougoumont, 18 June 1815: the held-out test

Scenario `hougoumont-1815` (data/eras/napoleonic/scenarios/hougoumont-1815.toml), added
2026-12-09 as the out-of-sample check of docs/12 §2 step 3: the second Napoleonic action, run
with the pack exactly as fitted on Maida (no parameter, drill or nerve value touched), then
graded against the sources. Its new stress is enclosed ground: wood, hedge, orchard, a high
loopholed wall.

### 11.1 Sources

- **Siborne**, *History of the War in France and Belgium in 1815*, 3rd ed. (1848), Gutenberg
  #58268 (read, text). Ch. IX: the ground and the garrison: the four light companies of Cooke's
  division, 1/2nd Nassau, a company of Hanoverian field riflemen and 100 men of the Lüneburg
  field battalion; the Nassauers and Hanoverians mainly in the wood; the wood ~350 yd long
  (south–north) and ~280 yd wide; its north edge a hedge, prolonged east as the south hedge of
  the great orchard; the south garden wall of brick, "high", ~30 yd beyond that hedge, with a
  row of apple trees between that hid it from the wood; loopholes cut in the night, platforms
  raised inside and earth banked against the wall "to fire down from the tops of the Walls".
  Ch. X pp. 375–379: the battle begins "about half past eleven"; a column from the right of
  Jérôme's division "rapidly extended itself into a strong line of Skirmishers"; the
  skirmishers and supports "soon drove the Nassau Battalion and Hanoverian Riflemen before
  them"; after a counter-attack by the Guards light companies the renewed attack "gained the
  Wood"; the French rushed the hedge at the *pas de charge*, were stopped by fire "from the loop
  holes and platforms" ("laid prostrate the leading Files"), did not try an escalade and kept up
  "a popping fire" from the hedge and trees. Siborne gives no times after 11:30, no strengths by
  unit and no casualties for the episode. Grade C for the sequence and the ground, D for any
  number derived from it. His account rests on letters solicited from British officers (the National
  Army Museum's note on his model, NAM 1975-05-56-1, cited); French and German testimony is
  thin.
- **Paget & Saunders, *Hougoumont* (1992); Adkin, *The Waterloo Companion* (2001)**: not
  obtained in this session. Their strengths, times (the wood is commonly said to have taken
  about an hour to clear) and casualty estimates are **memory** and are not used for a band.
- **Waterloo Uncovered** (2015–2019 seasons): the activity reports were not readable here (the
  2018 report returns 403). Press summaries (University of Glasgow, 30 April 2015, cited) say
  musket balls lie along one path through the former wood and at its southern tip, and pistol
  balls near them: fire along routes through the wood, not on a front. Cited only; no number.

### 11.2 The episode as built

Bauduin's first attack, from the open fields south of the wood to the south garden wall, 30
simulated minutes, about half scale as Maida (P9 cost): two French battalions of six companies
in column of divisions (~1,200) against three Nassau companies, each in line two deep just
inside the south edge of the wood and posted along it (~300), and two companies on the garden
wall (~190). Historically ~4,000
of Bauduin's brigade against a garrison of ~1,500 (strengths by unit not in Siborne; grade D).

Ground (data only, existing features): the wood as `forest` going with extinction 0.10/m
(undergrowth not described, grade D); the hedge along its north edge (`hedge` wall, 2 m, a gap
for the lane); the apple row (`orchard`) between hedge and wall; the south and east garden walls
brick, 2.3 m (no man climbs above 2.2 m without a ladder: rb-core `Wall::climb_s`, which gives
Siborne's "not venturing upon an escalade" for free); the buildings a closed block of 6 m walls;
the great orchard empty. `walls_block = true`.

Loopholes could not be cut: a gap in a wall is a passage (rb-core `nav`), so a loophole would be
a door. Siborne's platforms and banks were modelled instead: the garden ground is raised 1 m,
so the defenders' heads and shoulders clear the wall top by ~0.3 m and they fire over it; the
foot of the wall is dead ground to them (which is what the loopholes were for).

New pack data: formed bodies (`nassau_left`, `nassau_centre`, `nassau_right`, one company each,
and `garden_garrison` under the British army; `bauduin_battalion` under the French), no new
parameter. The Nassauers take Dundas's drill
(two deep, volleys from 120 m), the drill of the side's army, which they did not use.

New code: two validation metrics in the harness (`defender_breaks`, `defender_break_s`,
rb-harness `validate/line.rs`: the share of runs the defender breaks and when, from the same
`LineLog::break_at` as `attacker_breaks`). Nothing in the simulation changed: Maida is
bit-identical by construction and by `rb fingerprint --scenario maida-1806 --limit 0` against
the build before (3 of 3 runs to their end IDENTICAL).

### 11.3 The first run, and the one change made after it

Seed 1 of the first layout (the three Nassau companies dressed as one battalion, 87 m of line
across the middle of the 256 m wood front; 1,689 men; 860 CPU s for 30 simulated minutes):

- 0:48 the Nassau line, 6 m inside the wood, gives its first volley at 110 m at the western
  column crossing the open field (Dundas's `first_volley_m` 120 m: they see out of the wood's
  edge). The column comes on at the charge step, is shaken and breaks in two minutes, 60 m out;
  the Nassauers charge (`charge_m` 35 m) and take ~120 prisoners. This is Maida again, in the
  field south of the wood.
- The eastern column, whose track passed the Nassau line's flank, marched straight on, untouched
  (0 hit), through the wood (about 6 min for its 312 m, at the ordinary step), across the
  hedge, and halted at the foot of the garden wall at 9 min. There it stood for 21 minutes, 594
  able men, with 7 casualties: the defenders on their platforms could not see the foot of the
  wall over its top, and the French at its foot could not see the defenders' heads. Nobody
  climbed (2.3 m), nobody went back to the hedge, nobody went round.
- A garden company charged when it judged the French to waver and, its slots now beyond a wall
  it could not cross, walked round the east end of the garden into the wood (~70 men).

The first point is a fault of the authoring, not of the model: Siborne has the Nassauers holding
the wood, not 87 m of it. The three companies were therefore posted apart along the edge (one in
front of each column, one to the west), before any band was computed. Nothing else was changed.

The wall phase is a second file, `hougoumont-1815-wall`: the same ground with the wood already
taken (no Nassauers), one French battalion starting 190 m inside the wood against the two
garden companies, 20 minutes. It isolates the enclosed ground from the fight for the wood, which
in the model is decided at the wood's edge (below).

### 11.4 Results (8 runs each; HEAD 69956ae / af431a5 with these files; Maida pack unchanged)

**hougoumont-1815** (both columns, the wood, the wall). Every run ends the same way, at
2 min 12 s – 2 min 25 s (median 142 s): the Nassau companies give their first volley at 109 m
(first shot 49 s), the columns come on at the charge step and meet the companies at the edge of
the wood; at the point of contact both break, the French first and wholesale (the attack rules
end the run when fewer than a quarter of the attackers are able). French: 283 incapacitated
(23.5 %), 168 taken; Nassauers: 98 incapacitated, 58 taken (half of the three companies out
of the fight). No Frenchman entered the garden ground or reached the wall.

| Band | Value | Band | Grade | Verdict |
|---|---:|---|---|---|
| French get into the garden | 0.00 | 0–0.10 | C | ok (trivially: they never reach the wall) |
| Wood garrison driven out (defender breaks) | 0.00 | 0.50–1.00 | C | **MISS** |
| Sustained melee | 0.12 | 0–0.20 | D | ok |
| Loss ratio, attacker : defender | 2.71 | 1.5–20 | D | ok |
| Attacker killed and wounded | 0.26 | 0.05–0.40 | D | ok |

**hougoumont-1815-wall** (out of the wood, across the hedge, at the wall). Every run ends the same
way at 4–4.5 min: the column comes through the wood unseen, the garden companies on their
platforms give their first volley at ~60 m (first shot 201 s, as the head of the column clears
the edge of the trees), and within about a minute the column breaks at the hedge, ~30 m from the
wall, having fired ~95 rounds. French 78 incapacitated (13 %), of 168 wounded; the garden
companies 2 incapacitated (rounds per hit: French 24, British 2.1).

| Band | Value | Band | Grade | Verdict |
|---|---:|---|---|---|
| French get into the garden | 0.00 | 0–0.10 | C | ok |
| Sustained melee | 0.00 | 0–0.20 | C | ok |
| Attacker killed and wounded | 0.30 | 0.05–0.40 | D | ok |
| Loss ratio, attacker : defender | 35.4 | 2–30 | D | **MISS** (too one-sided) |

How to read them against Siborne:

- **The wall**: the place (stopped at the hedge, ~30 yd from the wall), the absence of an escalade
  and the one-sidedness are Siborne's. What is not is the time and the manner: the French did not
  break and run within a minute; they "took advantage of such cover as was afforded by the hedge
  and trees; whence they kept up a popping fire", and the wall was fought over for hours. In the
  model a formed body has two states, in its ranks or broken: it cannot go to ground behind a
  hedge and fire from cover, so the only alternative to standing in the open at 30 m from a
  concealed line is flight. The loss ratio misses for the same reason: the French fire ~95
  rounds in the minute they stand, at heads above a wall.
- **The wood**: not reproduced. Siborne's French went into the wood as "a strong line of
  Skirmishers" followed by supports, and drove the Nassauers "from tree to tree"; the wood
  changed hands more than once. The model has only formed bodies, so the fight for the wood
  becomes Maida at the wood's edge: a column against a line, decided in two minutes at 0–20 m.
  The French lose; the Nassauers break too. The wood itself plays almost no part (the
  Nassauers stand 6 m inside its edge and see out of it).
- **The first layout** (§11.3) showed the third behaviour: a column that meets nobody marches
  through the wood in 6 minutes, comes to the foot of the wall and stands there, out of sight of
  the defenders on their platforms, for twenty minutes. Nothing makes it go back to the hedge,
  go round, or fire.

### 11.5 What transferred from Maida, and what did not

Transferred unchanged and behaving as the sources describe, or at least not against them:
musket ballistics and smoke; volleys on the word of command at a range set by sight (109 m in
the open, ~60 m out of the trees); the column's charge step and its break under close volleys;
no bayonet fighting at a wall nobody can climb; the formed bodies keeping their order in a
wood (the column marched its ~310 m of wood in ~6 min, its ordinary step of 0.82 m/s: in the
`forest` going, 4.5 m between trunks, a man's walk is still faster than the cadence, so trees
cost a column nothing: doubtful for dressed ranks among trunks, left as found); walls
and hedges as obstacles (the 2.3 m wall, unclimbable without ladders, gives "not venturing
upon an escalade" with no rule written for it); men on raised ground firing over a wall.

Did not transfer:
1. **Open order.** The attack on the wood was a skirmish attack and the defence of it a
   skirmish defence. The pack has no open-order controller (rb-doctrine `controller_for` gives
   every man of a close-order army a `close_order::Formed`): skirmishers, a chain of men using
   trees, extending from a column into a line of skirmishers and closing again, have nothing to
   run on. This decides the wood fight. **Gap; large** (a Napoleonic open-order controller, or the
   1944 individual controllers under a period doctrine; not attempted then). **Built 2026-12-10 for a battalion's light company and its supports, §11.8.**
2. **Formed body to cover.** A formed body under fire it cannot return cannot leave its ranks
   for the hedge and fire from cover, then form again; it holds or it breaks (and broken men
   only run). Siborne's French at the hedge are exactly this. **Gap; medium** (a "dispersed"
   mode of `close_order::Formed`: break ranks to cover within N m, fire at will, re-form on the
   word; with nerve inputs for it). **Built 2026-12-10, §11.8.**
3. **Formed bodies do not manoeuvre.** Each company advances straight along its frame to its
   line; it does not wheel to an enemy on its flank, stop at an obstacle it cannot pass and
   choose to go round, or fall back from dead ground (§11.3). **Gap; medium** (the frame would
   need a route and a re-planning rule: `Ground::assault_route` exists for the 1944 company).
4. **Loopholes.** A gap in a wall is a passage for the router (rb-core `nav`): a loophole
   cannot be cut. Platforms (raised ground) stand in for them; the foot of the wall is then dead
   ground both ways. **Gap; small** (a wall opening with a sill height that passes sight and fire
   but not men: a field on `[[map.gap]]` read by `Terrain::sight` and ignored by `nav`).
5. **The defenders' sortie.** A garden company that charges from behind its wall walks round the
   end of the garden after its slots (§11.3). Siborne has the Guards dashing out "from the
   flanks", so the act is right; the route is a side effect of gap 3.
6. **Armies and drill.** The Nassauers fight with Dundas's two-deep drill because a side's drill
   is its army's (pack `sides`); they drilled three deep on the French model. Small; a third army
   on a side needs the side to map to several armies.
7. **Time.** Formed bodies decide in minutes; the first attack on Hougoumont lasted the better
   part of an hour (Siborne gives no times after 11:30; the hour is commonly given, memory). The
   model's timescale here comes from gap 1–2, not from a parameter.

None of these was coded: each is larger than "the smallest general change", and the episode
was run with what exists. No docs/12 §7 row (the only code is two harness metrics, which
measure; they are not a mechanism).

### 11.6 Claims (docs/18 §4)

| Claim | Source | Status | Used for |
|---|---|---|---|
| Wood ~350 × 280 yd; hedge on its north edge; garden wall ~30 yd beyond; apple row between | Siborne ch. IX (1848, from his survey and correspondence) | attested (one chain: Siborne) | map |
| Garden walls brick, "high", loopholed, platforms and banks inside | Siborne ch. IX | attested; 2.3 m and the 1 m platform are authored | map |
| Nassauers and Hanoverians hold the wood; light companies of the 2nd Guards brigade the buildings and garden | Siborne ch. IX, ch. X p. 375 | attested; strengths by unit authored (D) | forces |
| French attack by a line of skirmishers with columns behind, ~11:30 | Siborne ch. X p. 375 | attested | not expressible (gap 1) |
| French stopped at the hedge by fire from the wall, no escalade, fire from cover | Siborne ch. X p. 378 | attested | bands; gap 2 |
| Musket balls along one path through the wood | Waterloo Uncovered press note 2015 | cited | not used |
| The wood took about an hour; casualty figures | Paget & Saunders; Adkin | memory, not read | not used |

Construction and test are not kept apart here (docs/18 §4): Siborne sets the scene and is the
only constraint on behaviour; a reserved source (Paget & Saunders, or French accounts) is the
next check.

### 11.7 Cost

1,690 men in the first file: ~250 CPU s a run for its ~2.5 simulated minutes (the first
minute is the setup and the march across the field); the first layout's 30-minute run took
860 CPU s (2× real time per core); the wall file (791 men) ~30 CPU s a run. Run with
`rb validate --era napoleonic --only hougoumont-1815,hougoumont-1815-wall --runs 8` (`--only`
was another agent's uncommitted harness change when these were run). The numbers of §11.4 predate
c5afd67 (per-man physique and fatigue), which changes every run; rerun before comparing.

### 11.8 The quiet garden, and formed bodies taking cover (December 2026)

**Why nothing happened** (seed 1 at 938cc52, as in the gallery; 1 Hz replay frames, both sides
per 10 s). The run lasted 264 s. For the first 200 s the French column marched through the wood
at the ordinary step (0.82 m/s, mean y 420 → 567) out of sight of the garden: no shot, no near
miss, every man of both sides Steady. Nobody was pinned, shaken, out of range or without
orders: the two bodies could not see each other through ~30 m of trees, the apple row and the
hedge. The first volley came at 204 s, at ~65 m as the head of the column cleared the trees; the
column marched on to the hedge under three volleys (76 men pinned for a few seconds, i.e. at
half pace), was shaken at 240 s and routed at 260 s (197 routed, 87 incapacitated, French 64
rounds fired in all). So the quiet is the approach march, three quarters of the run, and the
rest a one-minute rout: the pinning rule played no part in it. What was missing is what Siborne
describes: the column taking cover at the hedge and keeping up a fire.

**What was built** (all generic; Maida unchanged, see below):
- *Loose order in a formed body* (`close_order::Formed`, `Mode::Loose`; data
  `[doctrine.*.close_order]` `cover_m`, `cover_losses`, `loose_k`, `reform_quiet_s`, words
  `cover` = 8 and `form` = 9). An officer (company or battalion) gives "cover" when rounds have
  come near him in the last 10 s, he has seen `cover_losses` (0.1) of the men within 40 m of the
  head of his company fall (more than when he last fell in), no enemy is within `close_fire_m`,
  and a wall, hedge or bank lies within `cover_m` (40 m) of the head. His men leave the ranks
  (`Act::Ranks(false)`): each goes to the cover nearest the place of his file spread `loose_k`
  (3) times, rear ranks a little behind, at the run under fire (a pinned man crawls, a shaken
  one will not go forward and lies down where he is), lies down behind it and, steady, kneels
  to fire at will at the enemy he saw last (in the last 90 s, at where he saw him; through a
  hedge too). The officer says "form" after `reform_quiet_s` (60 s) with no round near him; the
  men march back to their places in the halted frame.
- *Out of the ranks, a man's nerve follows the open-order rules*: no formation comfort
  (CO_PIN_K), no close-order shock and contagion; pinned by his own appraisal (docs/10 §6,
  PIN_FINE = 1 in this pack); he can fall back.
- *No charge across a wall a man cannot climb* (`barred`): the garden companies' charge from the
  halt, which before took them round the end of the wall into the open (§11.3, gap 5), is not
  ordered when such a wall stands between the body and the nearest enemy in front.

**Results** (`rb validate --era napoleonic --only hougoumont-1815-wall --runs 4`; before:
938cc52; after: HEAD eda1ce7 with these files):

| | before | after |
|---|---:|---|
| duration (seed 1) | 264 s, attacker broken | 1200 s, defender held |
| French get into the garden | 0.00 ok | 0.00 ok |
| sustained melee | 0.00 ok | 0.00 ok |
| attacker killed and wounded (0.05–0.40) | 0.31 ok | 0.57 **MISS** |
| loss ratio (2–30) | 82.3 **MISS** | 11.0 ok |
| attacker / defender incapacitated (mean) | 86.8 / 1.0 | 190 / 22.5 |
| rounds per hit (both sides) | 2 | 8 |

Seed 1 over time: the first volley at 180-200 s as before; at 254 s the chef de bataillon orders
the charge step and, a second later, cover; the leading companies go to ground along the south
side of the hedge (prone 140-200, kneeling 100-130 at any time) and fire 40-80 rounds a minute
for the next 15 minutes; ~100 men had routed before the word reached them; the garden companies
stay on their platforms and fire 100-350 rounds a minute; French hits taper from 180 per two
minutes to a few after 14 min; companies that have had a quiet minute form and, hit again, take
cover again. The British lose 34 men hit in 20 minutes (none before), the French ~560.

How to read it: the manner now is Siborne's (stopped at the hedge, a "popping fire" from cover,
no escalade, the wall held for the whole period), and the loss ratio comes into its band
because the French fire for 20 minutes instead of one. The French losses are now too high
(0.57 of the battalion hit in 20 minutes). The hedge was suspected (a hedge stopped a ball only
after 4 m of it). Since 2026-12-10 the wood in a hedge stops or turns rounds (rb-core
`HedgeWood`, here the `trimmed` kind: thin stems, mostly turning balls), but it is not the cause:
attacker killed and wounded 0.58 -> 0.55 (8 runs, hits 3513 -> 3302). In seed 1 every French man
hit was south of the hedge, 30-60 m from the wall, and 271 of 332 hits fell on men standing: the
companies not yet in loose order stand in their ranks behind the hedge, and a ball turned by a
stem still finds a man in a mass three ranks deep. A hedge the British cannot see through
(optical depth 4/m instead of 2.5, an experiment, not kept) leaves it at 0.48 against 0.46 (6 runs
each, with the wound changes of e7a1cea) and only cuts the British losses (22 -> 6). What would
change it is how long the French stand formed behind the hedge before "cover", or the apple trees
and the dead ground at the foot of the wall. Not tuned: the parameters above were set once
(grade D/T) and tried on this file only.

Maida: unchanged by construction (no wall or hedge on its map, so no officer can give "cover",
and men in the ranks keep the coarse pinning rule) and checked: see the fingerprint below.

**Gap 1, skirmish order: the design.** Loose order here is a formed body dispersing where it
stands; a skirmish screen is a different body: light companies or voltigeurs sent ahead of the
column in extended order (2-6 paces, docs/07 §4.3) in pairs, advancing by bounds from cover to
cover, firing at will at aimed ranges (100-200 m), supported by a formed reserve behind, and
closed back on the column or the reserve on the drum. The pieces exist: the loose mode (cover
spot, fire at will, form), the 1944 individual layer (bounds, cover search, pairs), and the
appraisal. What is missing: (a) a scenario/organisation flag that a company is light (its drill
`skirmish = true`, a screen distance and interval); (b) a `Mode::Skirmish` in `Formed` whose frame
moves ahead of the parent at the screen distance and whose men bound in pairs (one fires while
the other loads and moves: the 1944 `pair` logic, with the musket's 15-20 s load); (c) the
words "extend" and "close"; (d) the opposing screen's fight (the Nassauers "driven from tree to
tree"), which needs falling back by bounds for formed light troops. Estimated one to two days;
not started.

**Gap 1, skirmish order (built December 2026).** Loose order above is a formed body dispersing
where it stands; a skirmish screen is a different body, sent ahead. Built (rb-doctrine
`close_order::skirmish`, data `[doctrine.french.close_order.skirmish]`, `[formed.*] light`):

- *The screen.* A battalion's light companies (`light = N`: the last N of its companies; the
  1808 battalion's voltigeurs, `bauduin_battalion` has `light = 1`) are dressed by the builder
  `screen_m` (80 m) ahead of the column as a chain of pairs, files `interval_m` (3 m) apart, the
  rear man 1.5 m behind his file partner (`CloseOrder::skirmish_places`), unit formation
  `Skirmish`. Every man of the chain is out of the ranks from the first step (open-order nerve,
  docs/10 §6). The chain advances with its frame at the ordinary step, each man walking to his
  own place. Its captain gives `halt` on contact (an enemy seen in front within `fire_m`, 150 m,
  or rounds near him): each man goes to the cover nearest his place in the chain (wall, hedge or
  bank within `cover_m`), kneels behind it and fires at will from it (the loose-order fire);
  after `reform_quiet_s` with no contact he gives `forward` (the next bound). When an enemy comes
  on within `retire_m` (50 m), closing at over 0.3 m/s, he gives `close` (word 10): the chain
  falls back `bound_m` (30 m) at the run, and again while the enemy keeps coming.
- *The supports.* The battalion's other companies and its staff get unit formation `Column`. An
  officer of a support halts his company when he hears fire in front of it (a shot heard within
  60 degrees of its facing, over 20 m off) or has rounds near him; with rounds coming in where he
  waits he gives `cover`, and his men, with no cover at hand, lie down where they stand (loose
  order without cover is now prone; behind cover they kneel to see and fire over it). He goes
  on (`forward`, which now restores the briefed goal of the advance) after `reform_quiet_s` with
  no fire heard in front and none near. While he holds his company as a support he does not
  take the charge step.
- *Falling back from loose order.* A formed company in loose order (the `cover` of §11.8 above)
  whose officer sees an enemy in front come on within `retire_m`, closing, is given `form`: it
  falls in to receive him in its ranks.
- Replay: `units[k].formation = "skirmish"` on a screen (render/SCHEMA.md).

Not built: pairs alternating their fire (each man fires when loaded; the 1.5 m pair is a
position only), the Nassauers' own screen (their companies are formed bodies; gap 1 (d)), and
any rule for when the supports are launched at the enemy (they wait for the screen's fight to
go quiet). All parameters grade D, set once.

**Results** (paired builds: 7138af2, after the senses fix of docs/23 §1, against 7138af2 with
these files; `rb validate --era napoleonic --only S`):

| | wall, before | wall, after | main file (600 s), before | main file (600 s), after |
|---|---:|---:|---:|---:|
| runs | 4 | 4 | 2 | 2 |
| attacker killed and wounded (0.05–0.40) | 0.50 **MISS** | 0.34 ok | 0.27 ok | 0.19 ok |
| loss ratio (wall 2–30; main 1.5–20) | 18.4 | 11.8 | 3.5 | 13.4 |
| attacker / defender incapacitated (mean) | 173 / 21.0 | 105 / 11.8 | 291 / 68 | 148 / 51 |
| rounds per hit | 7 | 10 | 3 | 12 |
| French in the garden, sustained melee | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
| wood garrison driven out (main, 0.5–1) | | | 0.00 **MISS** | 0.00 **MISS** |

The main file is cropped to 600 s (`--limit 600`; its runs before end in ~2.5 min, so the crop
changes only the new runs, which now last): the columns no longer meet the Nassau line at the
wood's edge and break there; the voltigeurs engage the Nassauers at 100-150 m from the open
field, the columns halt behind them out of the fight, and French losses halve. The Nassauers
are still not driven out of the wood (the band still misses): nothing launches the supports at
them, and the screen's fire at 100-150 m does not break a formed line.

Seed 1 of the wall file over time: the voltigeurs halt at the wood's edge at ~110 s on seeing the
garden companies, go to the hedge and keep up a fire from it for the rest of the 20 minutes
(~900 rounds); the five formed companies halt ~130 m from the wall, 100 m inside the wood, at
~110 s on hearing it, and lie down when balls reach them; they stay there, forming after quiet
minutes and going down again. Their losses (~60 % of the French hits) are overs from the
garden's fire at the chain, carried 100 m through the wood: the forest going thins sight
(extinction) but nothing in it stops or turns a ball (only hedges do, rb-core `HedgeWood`);
trunks in a wood would take some of these, an open issue. Maida: identical (`rb fingerprint --scenario maida-1806` against 7138af2, 3 of 3 runs IDENTICAL):
its formed bodies have no light company, so no screen, no support and no loose order.


**Committing the supports, and trunks that stop balls (December 2026).** Two gaps left above:
nothing launched the supports, and a ball crossed any width of wood untouched.

- *The supports committed* (rb-doctrine `close_order::skirmish`, `Formed::commit`; data
  `[doctrine.french.close_order.skirmish]` `commit_s` = 180 s, grade D, and the word `commit` = 11).
  The battalion's commanding officer, who waits with his supports, commits them when the fight in
  front has gone on for `commit_s` while he holds them and without a lull of `reform_quiet_s` (the
  quiet on which the supports would go on anyway: the screen is held up, not through). On his word
  every officer of a support stops holding his company (it no longer halts for fire in front),
  falls in if his men lay down, and goes on to the briefed goal at the ordinary step; within the
  drill's `charge_pace_m` the column takes the charge step as any advancing column (Siborne
  ch. X p. 376, the skirmishers *and supports*; Foy's and Bachelu's columns later in the day).
  Maida has no screen, so no supports and no commit.
- *Trunks* (rb-core `Terrain::stems_at`, rb-effects ballistics). A cell whose going the scenario
  describes (`[[map.vegetation]] kind`) with stems (forest: 4.5 m spacing, 35 cm trunks; orchard
  9 m, 25 cm; brush, plantation, hedgerow their own) is a field of trunks below the vegetation's
  height, struck as the stems of a hedge are (`HedgeWood::draw`: Poisson with mean
  n·(d + calibre)·path per 7.5 m flight step; each strike costs the round the chord of wood it
  crosses against `Material::Timber`, and turns it by `STEM_DEFLECT` per strike). Cells whose going
  is inferred from height and extinction keep the law of before (they stop nothing), so only
  scenarios that name a kind change: hougoumont-1815 and -wall (the wood, the apple row, the great
  orchard), and in the 1944 pack kommerscheidt, la-fiere, singling, singling-lite and
  drill-tank-range (fingerprint below). Impact-fuzed rounds pass (no tree bursts: open issue).

Measured (`rb validate --only ... --era napoleonic`; main file 2 runs at `--limit 900`, the wall
4 runs; before = e2bce85, after = bb7213e):

| band | before | after |
|---|---|---|
| hougoumont-1815: garden entered (0–0.10) | 0.00 ok | 0.00 ok |
| hougoumont-1815: defender breaks (0.50–1.00) | 0.00 MISS | 0.00 MISS |
| hougoumont-1815: sustained melee (0–0.20) | 0.00 ok | 0.50 MISS |
| hougoumont-1815: loss ratio (1.5–20) | 14.79 ok | 14.08 ok |
| hougoumont-1815: attacker K+W share (0.05–0.40) | 0.23 ok | 0.42 MISS |
| hougoumont-1815-wall: garden entered (0–0.10) | 0.00 ok | 0.00 ok |
| hougoumont-1815-wall: sustained melee (0–0.20) | 0.00 ok | 0.00 ok |
| hougoumont-1815-wall: attacker K+W share (0.05–0.40) | 0.30 ok | 0.14 ok |
| hougoumont-1815-wall: loss ratio (2–30) | 8.91 ok | 3.36 ok |

Seed 1 (900 s): both commanding officers give the commit at 3:03, the companies repeat it, and
the columns take the charge step at 3:31-3:34; the Nassau companies counter-charge at 5:18 and
5:54. The garrison still does not break, and now there is a melee in one run of two, because the
French screen hardly fires: 369 rounds against the Nassauers' 4379 in seed 1 (0 rounds in the
first 300 s before this change as well). The chain halts on the wood's edge and does not mark the
Nassauers a few metres inside it (sight through the wood and its smoke, 4aa96e7), so the columns
go in against a garrison nobody has shaken. That is the open gap; the commit is not tuned to hide
it. The wall file's French losses halve because trunks of the orchard and wood now stop the
overs that carried through to the supports.

### 11.9 The attack sequence: screen, commit, rally, the next line (December 2026)

**Why the columns stood at y ≈ 185** (seed 1 at 4a02221, replay at 1 Hz). Two faults, neither
tactical:

- *The commit was never heard as a commit.* The French doctrine inherits the British tables key
  by key (`parent = "british"`), so it carries the British square drill of cavalry.toml, whose
  word `line` is code 11, the French skirmish `commit`. Every man who heard "commit" took it as
  "form line" (`square_word` runs first) and stayed down in loose order. Only the commanding
  officer, who acts on his own decision directly, went forward; his charge step (`charge`, 28 s
  later) reached companies whose frames were halted, which is a *charge from the halt*: forward
  `pursue_m` (40 m) at the charge step, then `halt`. That is the ~30 m step to y ≈ 185 and the
  stand for the rest of the run. Fix: the French skirmish words renumbered (`close` 13, `commit`
  14, `rally` 15), and `CloseOrder::from_table` now refuses a doctrine whose words (its own,
  skirmish and square, inherited or not) share a code.
- *The screen hardly fired* (369 rounds against 4,379). The chain saw and marked the Nassauers
  (contacts with side, 77-100 m, within the musket's 100 m): it was its posture. A man in loose
  order with no wall or hedge at hand wants to lie flat, and kneels to fire; the posture was
  chosen every step, also while he was busy changing it, so a man who began to kneel was told to
  lie down again before he was up, and never presented. A man now changes posture only when free
  (`Formed::loose`). In seed 1 the screen fires 1,153 rounds in the first five minutes (0 before).
  Also: fire heard in front whose side he cannot tell (a volley's smoke in a wood) is taken as the
  enemy's when no friend he knows of stands between (`friend_between`; `HEARD_MARK_S` 10 s).

**The sequence** (rb-doctrine `close_order::skirmish`; data `[doctrine.french.close_order.skirmish]`
`clear_s`, `flank_m`, word `rally`; all grade D, in the pack with sources):

1. *Screen ahead, supports behind* (§11.8, unchanged): the chain `screen_m` ahead, halting and
   firing from cover on contact; the supports halt when fire is heard in front.
2. *Commit* when the screen is held up (`commit_s` of fire without a lull, as before) or has won
   its fight: the commanding officer has seen at least five of the enemy in front (within
   `fire_m + screen_m`) fall, and at least `waver_frac` of those he believes there.
3. *Through the screen*: on `commit` each skirmisher in the way of the columns (his place within
   `flank_m` of the lateral span of the friends of his battalion he believes behind him) goes to
   `flank_m` beyond its nearer edge and fires from there; the columns go on and take the charge
   step within `charge_pace_m` (the pas de charge with the bayonet, §11.8).
4. *A position carried*: when the commanding officer has seen or heard no enemy in front within
   `fire_m + screen_m` for `clear_s`, and no round has come near him, he gives `rally`: the
   companies halt and fall in, supports again; the chain goes back to its places and out again,
   at the quick step, until its captain judges it `screen_m` ahead of the head of the columns
   (the farthest forward of the men of his battalion he has seen in the last minute). Then the
   cycle repeats against the next line of the order (the wood's north hedge, the wall).
5. *A position that cannot be carried*: an officer of a committed company whose nearest enemy in
   front (within `fire_m`) stands behind a wall no man can climb (`barred`, `Wall::climb_s`),
   with a wall, hedge or bank within `cover_m` of his head, gives `cover`: his men go to it and
   fire (Siborne's "popping fire" from the hedge). No escalade rule is written: the wall is
   simply not climbable.

Maida and Quatre Bras have no light company in their formed bodies (no screen, supports, commit or
rally) and no man in loose order; the posture change touches loose order only. Checked below.

**Seed 1 after** (HEAD 3656eae, 1 Hz replay; company centroids, y north, the wood's south edge at
y = 300, its north hedge at 614, the garden wall at 640):

- 0:00-2:30 both screens halt where dressed, ~77 m from the Nassauers, and fire from the open
  (1,014 rounds, 234 hits in 150 s; the Nassauers 621 rounds); the Nassau centre and east
  companies break at about 2 min and run back through the wood (the west company, which no
  column faces, holds the whole run).
- 1st battalion: its commanding officer is hit at 0:04 and his adjudant-major at 2:52; nobody
  gives the commit, its supports hold at y ≈ 150 for 30 minutes and its screen fires on the
  Nassau west company (a headless battalion: open issue).
- 2nd battalion: commit at 3:03 (the screen held up); the columns enter the wood (y 247 at 5:00,
  366 at 7:30, 481 at 10:00), the screen ahead of them to the north edge; nothing seen or heard
  in front for 30 s at 11:30: rally at y ≈ 560, the chain out to the hedge; the supports go on at
  13:48, halt at 13:55 (the chain's fight with the garden heard in front), go down under the
  overs at 14:34, form and go down again; second commit at 16:55; the columns go in at the pas de charge to the hedge and the foot of the
  wall (y 610-640 by 20:00), are stopped there (no escalade, the wall not climbable) and fire
  from the hedge until the end (the Coldstream company loses ~10 men, the garden is not entered).

**Results** (`rb validate --era napoleonic --only S --runs 1 --seed0 k`, one job per seed; before =
4a02221, after = 86f7aa5; the seed-1 timeline above is the replay at 3656eae, before the last
change, which touches only the wall phase):

| band | before (4 runs) | after (4 runs) | after (16 runs) |
|---|---|---|---|
| hougoumont-1815: garden entered (0–0.10) | 0.00 ok | 0.00 ok | 0.00 ok |
| hougoumont-1815: defender breaks (0.50–1.00) | 0.00 MISS | 0.75 ok | 0.88 ok |
| hougoumont-1815: sustained melee (0–0.20) | 0.50 MISS | 0.25 MISS | 0.12 ok |
| hougoumont-1815: attacker K+W share (0.05–0.40) | 0.51 MISS | 0.18 ok | 0.17 ok |
| hougoumont-1815: loss ratio (1.5–20; pooled incapacitated) | 5.3 ok | 1.0 MISS | 0.86 MISS |
| hougoumont-1815-wall: garden entered, melee | 0, 0 ok | 0, 0 ok | |
| hougoumont-1815-wall: attacker K+W share (0.05–0.40) | 0.13 ok | 0.45 MISS | |
| hougoumont-1815-wall: loss ratio (2–30) | 3.6 ok | 11.0 ok | |
| maida-1806, quatre-bras-1815 (4 runs each) | | identical to before, every band | |

1944: `rb fingerprint --vs 4a02221 --scenario hedgerow,lanzerath,kommerscheidt --runs 2 --limit 200`:
6 of 6 IDENTICAL (the changes are in close-order code only).

How to read it:
- The wood is now taken as Siborne has it: the screen's fire breaks the Nassau companies in front
  of it in a few minutes, the columns go through the wood behind the chain, rally, and go on to
  the hedge, where the wall stops them. The defender-breaks band, which no version had met, is in.
- The loss ratio now misses on the low side (the Nassauers lose about as many as the French).
  The Nassauers stand in their ranks two deep at the wood's edge as formed bodies against a chain
  firing at 77 m from the open; they have no skirmish order of their own (§11.8 gap 1 (d)), so
  ~90 voltigeurs out-shoot ~100 men in line (screen 1,014 rounds and 234 hits in the first 150 s
  of seed 1). The model's answer to "who wins a firefight at the edge of a wood" is the open issue,
  not the attack sequence; nothing was tuned to it.
- The wall file's French losses rise (0.13 -> 0.45 K+W) because its supports are now committed at
  all: before this change the commit was heard as "form line" and the supports never left the
  wood. They go in to the hedge and lose men there in the first minutes (seed 1 at 2b56d86, before the last change: ~330 French hit
  between 6 and 10 min, ~190 of them standing in their ranks). Siborne's "laid prostrate the leading files" is a
  heavy loss; the band (D, Maida's 24% as a scale) is an estimate. Not tuned.
- A battalion whose commanding officer and adjudant-major fall (seed 1, 1st battalion) never
  commits: nothing makes a captain take the decision (open issue).

Open: the Nassauers' own skirmish order; a successor commanding officer for a headless battalion;
the screen firing past the flanks of its own columns (no friendly-fire check beyond
`friend_between` for heard marks); a light company dressed 77 m from the enemy in this file
(`screen_m` 80 m from the columns' start at 150 m from the wood), so the screen's first halt is
where it is dressed.

### 11.10 The Nassauers' own skirmish order, succession of command, the French square (December 2026)

Follow-ups of §11.9 (its open issues), each a mechanism with its sources; nothing tuned.

**1. An allied army with a doctrine of its own** (rb-data `org::Army::side`, rb-sim
`pack::Era::allies`, rb-core `Unit::army`). Until now a doctrine was chosen by side: every man of
Wellington's side followed Dundas, so the Nassauers in the wood, drilled on the French model
(three ranks; formerly of the Rheinbund), stood in line two deep under the British drill (§11.2
named the misfit). An `[army.<id>]` may now name `side = "<army of pack.toml sides>"`: it fights
on that side with its own doctrine and signal plan. A formed (or mounted) body's `army` chooses
its units' `army` index and so its men's controllers (`default_controllers`); 0, the side's own
army, everywhere else, so no other scenario changes (the 1944 text fingerprints below). The
`rb fingerprint` state digest hashes the units' Debug text, which now carries the new field:
state mode reports every run DIFFERENT for that reason alone; compare in `--mode text`.

**2. The Nassau skirmish order** (`[army.nassau]`, `[doctrine.nassau]` in doctrine/french.toml,
`[formed.nassau_*]` in org/british.toml). Sources, grade D, read second-hand: Büsgen's own report
of the 1/2nd Nassau at Hougoumont (Glover, *The Waterloo Archive* II: German Sources, 2010,
pp. 157-58), as quoted by A. W. Field ("The true tactical significance of the château of
Hougoumont", napoleon-series.org): "the skirmish fire, however, lasted with hardly an
interruption until the end of the battle"; secondary accounts put the battalion's light company
at the wood's edge facing the French beside the Hanoverian riflemen, with ~260 Nassauers of a
light and a line company in the wood (History of War, "The battle for Hougoumont", 2018). Siborne
(ch. IX-X) has only "the Nassauers and Hanoverians" holding the wood. Hofschröer, Paget &
Saunders and Adkin were not read. What is built:

- `[doctrine.nassau]`: `parent = "french"` (the French drill as a whole: three ranks, fire at
  will, the French square) with its own `skirmish` table, which differs in `screen_m` only: 50 m
  (D), the chain along the wood's edge with its support a short way behind among the trees (the
  French 80 m is an attacker's distance ahead of its columns). The defending chain uses the same
  rules as the French screen (§11.8): on contact each pair goes to the cover nearest its place
  and fires from it; when the enemy comes on within `retire_m` it falls back `bound_m` by bounds;
  after `reform_quiet_s` without contact it goes forward again to its place at the edge.
- Each of the three Nassau forces is a company split in two halves of 44 (`light = 1`): the
  closed half in line three deep 50 m inside the wood (y = 356), its light men in pairs along the
  edge (y ~ 306), where the companies stood before. Strength unchanged (~100 a company), officers
  split between the halves. The split by halves is an estimate (D).

Seed 1 at 600 s, before the supports' retirement (hits by shooter and target group, 2-min bins): in the first two minutes the
Nassau chain (in the wood's edge) and the voltigeurs (in the open, ~80 m) exchange 68 hits for 91;
from 4:35 the chains fall back by bounds before the columns' commit (3:02, both battalions); the
columns then hit the Nassau halves 187 times in 4-8 min for 52 in return.

**3. Succession beyond the unit** (rb-core `BilletView::heir_of_parent`, rb-sim kernel `heir`,
rb-doctrine `close_order::skirmish::commands_battalion`). The 1944 code has succession within a
unit only (kernel `acting_leader`: the next man of the roll takes command once he believes those
before him out; FM 7-10, H.Dv. 130/2a, C); nothing passed the command of a unit whose roll is all
down to a leader of its sub-units, so a French battalion whose chef de bataillon and
adjudant-major fell never committed its supports (§11.9 seed 1). Now a unit leader who believes
every member of his parent unit down or out, and is, as he believes, the senior surviving leader
of the parent's units, is its heir: a designated leader (the first of his roll, the captain)
before a man acting for a fallen one, then the parent's order of battle (Dundas 1798 and the
Règlement 1791 give command to the senior officer present, C; the order of battle as seniority,
D). He learns nothing he has not seen or been told (P3): a captain who has not seen his commanding
officer fall does not take over. The billet view carries the flag for any era; the close-order
controllers act on it (`commands_battalion`): the heir takes the commanding officer's decisions
to commit and to rally, and gives the words to the whole battalion (to the parent unit, which every
company hears). The 1944 controllers do not read it (fingerprints identical). Test:
`rb-sim/tests/succession.rs::senior_captain_succeeds_a_fallen_staff_on_belief`. Not done: the
heir's battalion square (a captain forms only his rallying square), and the 1944 platoon or
company whose HQ is lost (the flag is there for them).

**4. The French square and inheritance chosen, not taken** (doctrine/british.toml,
doctrine/french.toml, cavalry.toml). The shared fields (the 1944 controllers' fields, unused; the
musket's ranges; a drilled man's latency) moved into a base `[doctrine.napoleonic]` that is no
army's doctrine; `british` and `french` both name it as parent, and each gives its own drill.
French now has its own `square` table (three ranks, the line's, without doubling; threat, rally,
reform and fire ranges as the British, all D: the 1791 bataillon carré section not read) instead
of the British one inherited by accident; the Nassau doctrine takes the French drill as a whole on
purpose. Maida and the wall file are unchanged by it (no horse; text fingerprints below).

**5. The lance at the square's face, and the 69th's colour**: docs/22 §8.

**Results** (`rb validate --era napoleonic --only S --runs 1 --seed0 k`, k = 1-4, one job per seed;
before = §11.9's 4 runs at 86f7aa5; after = the Nassau skirmish order *before* the supports fall
back with their chain, i.e. their closed halves stood in the wood and awaited the columns):

| band | before (4 runs) | after (4 runs) |
|---|---|---|
| garden entered (0–0.10) | 0.00 ok | 0.00 ok |
| defender breaks (0.50–1.00) | 0.75 ok | 0.00 MISS |
| sustained melee (0–0.20) | 0.25 MISS | 0.75 MISS |
| attacker K+W share (0.05–0.40) | 0.18 ok | 0.26 ok |
| loss ratio (1.5–20) | 1.0 MISS | 1.48 MISS (just under) |
| hougoumont-1815-wall (4 runs), maida, drill-musketry-rain | | wall 0.45 MISS / 11.0 ok as before; text fingerprints identical |

The loss ratio rose (the chain in the trees loses fewer men than companies in line at the edge),
but the closed halves, 50 m back and unshaken, now await the columns and fight them with the
bayonet: melee in 3 of 4 runs, and no Nassau body breaks. The supports of a defending chain now
fall back a bound with it when the enemy comes on within `retire_m` (`skirmish::support`, the
word `close` acted on by formed companies; f4b4a32): the chain and its supports give ground
together, as Siborne's "drove ... before them". **Not yet measured**: its 4 runs were cancelled
at hand-off (each Hougoumont run takes 25-45 min). Note that `defender_breaks` counts routed men;
an orderly retirement through the wood does not count as being driven out, so that band may stay
a MISS even if the fight is right.

Open: measure the retiring supports (4 runs, ~45 min wall); the heir's battalion square; the
wall file's attacker K+W (0.45) unchanged by any of this.
