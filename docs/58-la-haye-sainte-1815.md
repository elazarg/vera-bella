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

Pack staged at a4d2dbd (`tools/stage-pack data/eras/1815-kgl --rev a4d2dbd`, scenario as in
6adee65), RB_WIP=1, one seed a job on one core, seeds 1-8, 360 s each. Seed 1 with `--log`.

| seed | outcome | opening range m | KGL incap. | KGL killed | KGL gave up | KGL ever routed % | KGL rounds | French incap. | French rounds | wall s |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | defender held | 61 | 99 | 18 | 1 | 8 | 250 | 9 | 1,386 | 1,278 |
| 2 | defender held | 59 | 131 | 19 | 58 | 32 | 247 | 39 | 1,229 | 1,387 |
| 3 | defender held | 67 | 94 | 12 | 42 | 30 | 195 | 29 | 862 | 728 |
| 4 | defender held | 59 | 125 | 17 | 11 | 13 | 329 | 21 | 1,300 | 1,088 |
| 5 | defender held | 59 | 114 | 23 | 6 | 8 | 331 | 10 | 1,486 | 903 |
| 6 | defender held | 61 | 113 | 21 | 11 | 16 | 224 | 23 | 1,514 | 940 |
| 7 | defender held | 58 | 115 | 18 | 50 | 42 | 193 | 29 | 1,468 | 1,374 |
| 8 | defender held | 63 | 126 | 18 | 13 | 17 | 239 | 20 | 1,750 | 1,344 |

**The band table** (held out; the cut slice's 360 s):

| # | band | range | grade | model (8 seeds; band 1 from 4 seeds of `rb validate`) | |
|---|---|---|---|---|---|
| 1 | orchard abandoned by the KGL during the first assault | 0.7-1.0 | A | 0.25 (1 of 4 seeds: seed 2, where 58 KGL gave themselves up and 32 % ever routed; seeds 1, 3, 4: KGL men still in the orchard at 360 s) | MISS (low). In no seed do the companies retire on the barn: they stand at the hedge under the skirmish chains and are shot, broken or taken where they stand; the band's window (the whole first assault, ~1 h) is longer than 360 s, so a part of the miss may be the clock |
| 2 | buildings still held at the end of the first assault | 0.6-1.0 | A | 1.0 (8 of 8: no Frenchman reached the yard in 360 s) | met, trivially: the French columns reach the orchard hedge at ~320 s and never come near the buildings in the cut slice |
| 3-14 | | | | not read (§4) | |

**What happened (seed 1's trace, 347 hits).** The French voltigeur companies (each battalion's
6e Cie, the base's skirmish screen 80 m ahead of its column) halt in a chain ~58 m from the
orchard hedge and shoot the three orchard companies, standing in line two deep behind it, for
five minutes: 255 hits on the orchard companies from the two screens (median range 58 m)
against 23 by the KGL on the screens (56 m). The columns come up at ~320 s and close: 50 more
hits at 3-18 m in the last 40 s. The KGL fire 250 rounds in all (~1.2 a man of the orchard,
where a Baker at its 45 s cycle allows ~7), the French 1,386. Over 8 seeds the KGL lose 94-131
men (a quarter to a third of the battalion; the record's day loss was 155 in five hours) and
8-42 % of them ever rout; the French 9-39. No KGL man in the barn, the stables or the garden
fires or is hit in any seed: the French never come into the arc of a loophole in 360 s, so the
loopholes and the posture question (K7) are not reached by this slice. No `resupplied` event in
any seed: nobody falls to half his load (the most a man can fire is 8 rounds of 61).

**The cause, in one sentence: an open-order chain against a close-order line.** The KGL's three
companies were riflemen of a light battalion behind a hedge; in the model they are a formed
body of the British drill (inherited from the base: two deep, standing, volleys on the word),
which has no open order of its own in defence (the base's Nassau doctrine has one: a chain at
the edge of a wood, docs/07 §11.10), so they stand in the open at the hedge while a chain of
skirmishers at 3 m intervals shoots them at a range where the rifle should have had the better
of it (Baker 2.5 mrad against the musket's 8.5). The KGL's rifle is never fired at its rate:
the volley control and the "friend in line of fire" refusals (25,000 a run, most of every
refusal) hold it. That is a finding about the doctrine a builder takes, not about the weapon;
no number was changed.

**Counterfactual pairs: none run.** Each pair is two more seeds of ~20 minutes of one core; the
budget went on the 8 seeds and band 1's validate. The cheap pairs that would show the cause:
the KGL with the Nassau's defending chain (a skirmish table for `kgl`, which needs a source for
the KGL's light drill, not read here); `spare = 40` and 80 (the dossier's ends: no effect is
possible inside 360 s, since nobody fires more than 8 rounds); `I7_FIRE_RATE` on (one seed was
asked for: not run, for the same cost).

## 6. Cost

1,608 men (404 KGL, 1,204 French). 60 s: 140 s of one core (0.43 simulated s per s). 360 s:
728-1,387 s of one core a seed (median ~1,180 s, 3.3 CPU-s a simulated s with the fight at the
hedge), on the remote pool under load: over the brief's 10-minute job. 8 seeds: ~151
CPU-minutes; band 1's validate (4 seeds again: `validate` re-runs, it does not read the runs
above) ~75 more: ~225 CPU-minutes in all, about twice the ~120 asked; said here. **For the
final panel: ~20 minutes of one core a seed** (`gallery.limit_s` 360). The dossier's whole
slice (18,000 s) would be ~16 CPU-hours a seed at this density.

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

- **Of the base, taken without change:** a defender's skirmish order (above, §5); the French
  doctrine's screen built 80 m ahead at the start (a file must leave room for it: a check-pack
  warning when a screen would stand among the enemy would have saved one run).
- **The queue**: a 4-cpu job waited 45 minutes and never started (one-core jobs backfill the
  remote workers); one core a seed is the way, and it set the cut to 360 s.

## 8. What the next builder of this era inherits; what remains

**Inherits:** the pack `1815-kgl` (the army `kgl` beside the British, its doctrine with the
supply table on, the 2nd Light Battalion's bodies by posting, every weapon and drill from
napoleonic); the farm as buildings with doors, loopholes and roofs (a model for Hougoumont's
buildings, which the napoleonic files draw as closed blocks); the frame recipe
(tools/gen/1815-la-haye-sainte/frame.py). The scenario is `status = "wip"`: no replay was
exported or looked at (the replay of seed 1 costs another ~20 minutes of one core; it was
cancelled for the seeds), so it is not called ready for the viewer.

**What remains, in order:**
1. A defending open order for a light battalion (doctrine: I6 for open order, N3/N4 for formed
   bodies), from a source on the KGL's or the British light infantry's drill (not read here);
   then the orchard fight again (band 1).
2. K7's posture switch on this file as committed (the file states the loopholes as the record
   gives them; nothing raised, no sill lowered): with the slice cut to 360 s the French never
   reach the loopholes, so K7 needs a longer slice (900 s: ~50 minutes of one core) or a file
   starting with the columns at the hedge.
3. The full slice needs: assaults renewed by fresh columns (arrivals on cues, K6, are there),
   the reinforcements (`arrive_s`), a metric for rounds left a man (bands 5, 6, 12), the request
   to the rear (band 7), fire in the barn (band 8), climbable roofs and breakable gates (band 10),
   and a cost the queue can serve (~16 CPU-hours a seed today).
4. Schwertfeger's loss row (band 11) read on the page image (the dossier's caution).
5. The viewer: a `[look]` for the pack (it takes napoleonic's, which has none of its own) and
   one replay looked at.

## 9. The claim record (docs/18 §7)

- **Frozen before the first run** (583ff4b; the slice cut and the French start moved in
  e76003b and 6adee65 before any full-length run; ranges never changed): the pack, the
  scenario, the 14 bands of docs/43 §16.9, 2 readable.
- **First result** (a4d2dbd, 8 seeds of 360 s; band 1 on 4 seeds of `rb validate`, seeds 1-4,
  the same runs, identical numbers): band 1 MISS (0.25 against 0.7-1.0), band 2 met (1.0,
  trivially: no Frenchman near the buildings in 360 s). 12 bands not read.
- **Changed after:** nothing.
