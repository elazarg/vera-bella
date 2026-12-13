# 58. La Haye Sainte, 18 June 1815: the first assault on the farm, held out (agent E17)

A new encounter built from data as a held-out test of the general rules (docs/27 §1; the brief
ENCOUNTER-COMMON). The dossier is docs/43 §16 (agent B5, written blind to the model) with the
ranking note §17; the bands are docs/43 §16.9 = docs/panel/claims-next.toml "La Haye Sainte".
Pack `data/eras/1815-kgl` (on napoleonic; not built in: `--pack "$(tools/stage-pack
data/eras/1815-kgl --rev REV)"`, RB_WIP=1), scenario `la-haye-sainte-1815` (status wip).
Built 2026-12-13, 21:00-23:30 UTC, at HEAD a4d2dbd (K6's loopholes read by sight and fire).

## 1. The ground

From the dossier's points (§16.3), flat-earth from 50.6741 N, 4.4090 E: the quadrangle of the
farm (OSM way 105616615, 64 x 50 m) at x 181-230, y 400-465; the orchard of 1815 (estimated:
"about 240 yards long and 80 wide", [SIB] p. 207) at x 155-226, y 178-400, hedged; the
kitchen-garden north of the house to y 511, walled on the road side, hedged elsewhere; the
chaussée at x ~237 with the abatis across it at the barn's corner. Map 330 x 560 m, 4 m cells.

**No real elevation.** The farm "lies in a hollow; a small rise in front of the orchard hid the
enemy's approach" ([BEA] p. 454), but today's ground is not 1815's here: the Butte du Lion
(1823-26) was raised with earth cut from the ridge around the crossroads (300-600 m north of the
farm), and the chaussée has been widened and cut. SRTM 30 m would carry those changes, the
mound itself and today's roofs, and still not show a fold of a few metres in front of the
orchard. The map is flat (D); the rise is represented only by the French columns' start 70 m
short of the orchard hedge, where it would have hidden them. tools/gen/1815-la-haye-sainte/
holds the recipe of the frame (no data fetched).

**Sun.** 13:30 local mean time at 4.41 E = 13:12 UTC (`sun` in the file): high in the south;
a cloudy day after a wet night (no visibility given; none stated).

**The farm as the format says it** (docs/11 §2.6, K4's buildings, K6's loopholes): the barn
(south range), the western stables and the house (north range) as `[[map.building]]` with brick
walls 0.7 m, tile roofs, doors where Siborne puts them, no windows on the outer faces; the east
road wall (2.5 m brick, D) with the great gate shut (a timber leaf); the barn's west door, burnt
the evening before, an open 3 m doorway with nothing in it; the passage through the house as a
door in each face. Loopholes: §3 (disputed).

## 2. The slice, and why it is cut

The dossier's slice is four assaults over about five hours (t0 ~13:30 to the order to leave the
yard ~18:00-18:30), ~400 KGL against a French brigade at a time, with three reinforcements and
two barn fires. The napoleonic battles are the dearest in the model (Hougoumont's 300 s take
297 s on one core). The cost of 60 s of the first assault was measured first (§6): 140 s of one core for 60 simulated s with 1,608 men (0.43 simulated s per s; seed 1, a4d2dbd, on a loaded machine), so the whole dossier slice (18,000 s) would take ~12 CPU-hours a seed.
Cut, said here before any long run: **the first assault only, its first 360 s** (900 s first, cut to 600 s after the cost measure and to 360 s when the queue could serve only one-core jobs, so that a seed fits ~14 minutes of one core; all before any long run): the orchard
companies at the south hedge, the buildings' two companies at the loopholes, the garden's
company; two French battalions of the base's 1808 establishment (~600 each) as the brigade's
two columns, "one of which attacked the buildings, and the other threw itself in mass into the
orchard" ([BEA] p. 454). The record's density at the faces is kept (a column a face), the depth
of the brigade halved (its strength is not reached: four battalions would be ~2,400, D).
Left out: the Lüneburgers and the cuirassiers who broke them and swept the garden (late in the
assault), the Household Cavalry, Wiese's men at the abatis, the 95th in the sandpit, guns.

What the cut costs: two of the fourteen bands can be read (1 and 2, both of the first
assault), and both are read at 360 s rather than at the assault's end (~t0 + 1 h). The test of
ammunition as the record's constraint needs the five hours; in 360 s a Baker rifle at its
45 s loading cycle can fire at most 8 of its 61 rounds.

## 3. The forces, and what was stated against what was taken

| Force | In the file | Source |
|---|---|---|
| 2nd Light Bn KGL, 3 coys in the orchard | `kgl_orchard`: 3 companies of 3 officers, 4 serjeants, 1 bugler, 59 riflemen, with Baring and the adjutant; line two deep 3 m behind the orchard's south hedge, `defend` | posting [BEA] p. 453 (A); 386 NCOs and men [SCH] p. 630 (B); split by company D |
| 2 coys in the buildings | `kgl_barn` (front rank 0.6 m inside the barn's loopholed south wall, facing south), `kgl_stables` (inside the western range, facing west at its loopholes) | [BEA] pp. 453, 455 |
| 1 coy in the garden | `kgl_garden`, behind the garden's west hedge | [BEA] p. 453 |
| French, the orchard column | `bauduin_battalion` (base: six companies of ~100, the 1808 establishment; its voltigeurs as the screen), column of divisions, head at y 108, `assault` to y 398 | [BEA] p. 454 (two columns); strength not reached, D |
| French, the column on the buildings | the same, up the chaussée's west side, `assault` to y 430 (beside the road wall) | [BEA] p. 454 |

Weapons: the KGL's Baker rifle is the base's (napoleonic weapons.toml: 22.7 g ball, 45 s
loading cycle with the patched ball, Scharnhorst 1813); the French Charleville is the base's.
Rounds: `spare = 60` a man beside the one loaded (D: the KGL's Rügen order of 1807, 60 an
infantryman, [SCH] p. 85, an analogue; the dossier's range 40-80). Resupply: none (an input of
the dossier: the rifle cart was in a ditch on the Brussels road, [BEA] p. 363, [SIB] p. 305 n.).

**The supply table is on for the KGL** (`[doctrine.kgl.supply]`, every key the general default
of docs/53 §2, no carriers, no reserve holder): the record is a stock that runs out, and the
rule (taking a casualty's rounds, levelling in a lull, the call, economy and the last rounds
held, the same round only) is the general one; for 1815 its practice is grade D (docs/53 §5).
It is off for the French (no supply recorded; `[doctrine.french.supply]` not stated): the base's
close-order calls count their cartridges as before. The rifle cannot take the French or Nassau
musket rounds by `same_round` (bullet mass differs).

**Disputed, represented once:**
- Loopholes (docs/43 §16.7 item 6): Siborne's and Beamish's loopholes (B) taken over Graeme's
  "three great apertures" (D, 27 years on): one every 3 m in the barn's south face (15) and the
  western range's west face (12), the format's default shape; no scaffolding, no firing step.
- The first attackers (item 10): Quiot's or Donzelot's left brigade: the same in the model (the
  base's French line battalion); named Quiot's in the labels after Charras.
- Strength (item 3): 384 NCOs and men + 20 officers and staff (404) against 376-400.
- The start (item 2): t0 = Siborne's 13:30 (the sun's time); Baring's "shortly after noon" by
  his watch not used.
- Entry (item 7), the 42 (item 4), Nassau (item 5), the fall's time (item 1): outside the cut
  slice.

**Stated against taken** (check-pack at a4d2dbd): the pack states 8 entries with 16 numbers (the army `kgl` with its doctrine `kgl` and supply table, the stubs of `british` and `french` with names only, the four formed bodies with 4 numbers each: spare 60, 4 serjeants, 1 bugler, 59 riflemen) and takes 69 entries with 849 numbers from napoleonic (doctrine 5, formed 8, horse 2, blade 3, weapon 4, mounted 2, role 16, load 1, params 6, physique 1, weapon defaults 21). The two bands add 1 entry and 11 numbers (9 entries, 27 numbers in all). The army records are the pack's own by rule (armies are never inherited). Nothing of the French is stated.

## 4. The bands and the claim record (frozen before the first run)

**Frozen** in 583ff4b (the slice cut to 600 s and the French start moved back in e76003b, to 360 s in 6adee65; ranges unchanged) before any run longer than the 60 s cost measure (which ended before the
French reached the hedge and was read for cost only): the scenario as committed there, the
pack, and the bands of `data/eras/1815-kgl/validation.toml`: all fourteen of docs/43 §16.9 with
their ranges, sources and grades unchanged, role `held_out`. Read in the cut slice:

| # | Band | Metric as written | lo-hi | Grade |
|---|---|---|---|---|
| 1 | orchard abandoned by the KGL during the first assault | `event_share`, `event = "condition"`, defender, `state = "able"`, area = the orchard (x 155-226, y 178-400), `count_at_most = 0`, after 30 s, before 360 s | 0.7-1.0 | A |
| 2 | buildings still held at the end of the first assault | `defender_holds` (outcome at 360 s: no 4 French within 18 m of the yard's centre) | 0.6-1.0 | A |

Not read (comments in the file, each with what is missing): 3 (assaults: the slice; no assault
event; no renewal of an assault by the French doctrine), 4 (time of the order to leave: the
slice; no such event), 5, 6, 12 (rounds left: no metric reads a man's `WeaponState`), 7
(requests: no request carried to the rear), 8 (barn fires: no fire), 9 (dead at the barn door
in the second assault: the slice), 10 (entry by roofs or gate: roofs cannot be climbed, gates
cannot be broken), 11 and 14 (the day's losses and the men left under command: the slice), 13
(fire-rate ratio: the slice; a ratio of two counts is not a metric).

**The claims table** (docs/18 §4): construction = the ground (§1), the posting and strengths
(§3), the rifle and the musket as the base has them, rounds at the start (D) and no resupply
(inputs the dossier allows: §16.9 "what a builder may read"); test = the 14 bands, of which 2
are readable in the cut slice.

## 5. The runs

## 6. Cost

## 7. Findings by owner

Of the file, fixed before the first full run (e76003b): the French voltigeur screen is built
`screen_m` (80 m) ahead of its column at the start, so a column placed 70 m short of the
orchard hedge put its screen on top of the KGL line (melee at 0.2-0.9 m within the first 60 s);
the columns were moved back 68 m. A body of one company with `staff = []` panics at build
(rb-sim `scenario_formed.rs:26` "unit has a leader") while check-pack passes it: the captain is
now the body's staff.

Of the rules and the format (what the farm needed that HEAD could not give):
- **Loopholes and the man at them** (K6 landed sight and fire through a loophole at a4d2dbd;
  the man's posture is K7's, behind a switch): see §5 for what the garrison did at its walls.
  The file states the loopholes as Siborne and Beamish give them, the default shape, no
  lowered sills, no raised ground, no firing step: ready for K7's switch as it stands.
- **The barn's missing door**: said as an open 3 m doorway (a door in the outline). What cannot
  be said: a door or gate that is shut and barricaded but can be broken (the road gate the
  French plaque has broken with an axe), so the shut gates are walls of timber.
- **Roofs**: they stop sight from above; nobody can climb them or fire from them (the record's
  last assault: the French "mount the roofs and walls"). Fire in a building (`burns` is data
  only), water carried from the pond: absent.
- **Firing steps inside a building or behind a yard wall**: the format has `fire_step` on a
  trench only; Beamish's "scaffolding placed behind" the loopholed wall cannot be said (Graeme
  denies it; not needed for the cut slice).
- **Ammunition**: the rule is on, and nothing reads it back: no metric gives rounds left a man
  at a time (bands 5, 6, 12), no request is carried to the rear (band 7), no event marks an
  order to leave a post (band 4). docs/38 §13.3 owners (stream T) and C2/I6 (docs/53 §6).
- **Assaults as events** (band 3): a French column repulsed does not come again in the base's
  French doctrine; the record's four assaults are four fresh columns, which a file could bring
  on by `arrive_s`/`on_cue` (K6) but which the dossier times only by Baring's intervals.

## 8. What the next builder of this era inherits; what remains
