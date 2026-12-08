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

