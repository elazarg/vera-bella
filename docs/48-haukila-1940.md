# 48. The Haukila road cut, Raate road (Suomussalmi), night of 1-2 January 1940 (agent E11)

Status: WIP, 2026-12-11 (expansion run, stream E; docs/27). A held-out test of the rules on a
new arena: Finnish ski troops coming out of the forest at night onto a road-bound Soviet column in
deep snow and severe cold. Built from data only (no Rust): a new pack `data/eras/1940` standing on
1944, a scenario written by `tools/gen/1940-haukila/gen.py`, the bands of the claim record copied
unchanged from `docs/panel/claims-next.toml` and committed before the first run. Dossier: docs/43
§3; numbers the format cannot take: docs/42 §13 (snow, cold) and §9 (sound by night).

`rb check-pack data/eras/1940` (RB_WIP=1, at 809d16b): ok; the pack **states 10 entries with 73
numbers and takes 74 entries with 432 numbers** from 1944; the scenario builds with 272 men.

**The pack is not registered** (`data/eras/packs.toml`): run it with `--pack data/eras/1940`.

## 1. The pack: what it states and what it takes

Base: **1944** (the dossier's proposal, kept): the same generation of bolt-action rifles, light
and water-cooled machine guns and 9 mm sub-machine guns, the same small-arms ballistics, the 1944
infantry drill tables as the nearest stated doctrine. No better base exists: 1943-pacific is 1944
with Japanese equipment; 1916 lacks the sub-machine gun; 1973 the bolt-action rifle.

| file | states | takes from 1944 |
|---|---|---|
| pack.toml | base, sides (finland, ussr), `[take]` of five weapons and two grenades, no rounds, platforms or munitions; `[drop]` of the base's armies' tables and doctrines | physique, roles, loads, every model parameter (no `[params]` here) |
| weapons.toml | M/28-30 rifle, Suomi KP/31, Lahti-Saloranta M/26, Maxim M/32-33 (Finnish), Mosin M1891/30 (Soviet): engineering figures C from Wikipedia read 2026-12-11 where the page gives them, the rest D as the 1944/1982 estimates for the same kind of weapon | `[defaults.weapon]` (tracer, stoppage rate, barrel cooling), `.frag`, `.smoke`; the Mk II and M24 grenades as class stand-ins (D) |
| org/finland.toml, org/ussr.toml | the two army records (grenade stand-ins said as such) | the 22 roles |
| doctrine/finland.toml | `parent = "1944:us"`, the name | every key (no Finnish manual read) |
| doctrine/ussr.toml | `parent = "1944:german"`, the name | every key (PU-36 not reached) |

The Finnish company is written out man by man in the scenario: the platoon of two light-machine-gun
squads and two rifle squads has squads of two kinds, and an organisation table has one member list
for every squad (a format limit, §5).

## 2. The bands (claim record, copied unchanged, all `role = "held_out"`)

| band | range | grade | in the file as |
|---|---|---|---|
| attacker_wins (the half segment taken within 3 h) | 0.6-1.0 | B | band |
| attacker_loss_share ("light casualties") | 0-0.10 | B | band |
| first_volley_m (range at which fire is first opened on the Finns) | 0-150 m | C | band (reads the close-order volley log: may have no value; read by hand from the log) |
| assault_duration_s (step-off to the segment held) | 3,600-10,800 s | B | comment (new_metric; T2's form written beside it) |
| defender_gun_rounds (the surprised field guns) | 0-3 | B | comment: the guns are not in the slice as firing platforms (§5): untested |
| reserve_committed_share | 0-0.3 | B | comment: the reserve company is not in the slice: untested |

## 3. The slice and the scenario

`data/eras/1940/scenarios/haukila-night-cut.toml` (wip), from `tools/gen/1940-haukila/gen.py`.

- **Ground.** `tools/real-ground` with the dossier's points (§3.3): SRTM 1" N64E029 at 10 m,
  1,000 x 800 m centred 64.8516 N, 29.2900 E, north up. Under continuous forest the radar surface
  is the canopy top; only one modern wood (1 % of the window) is mapped in OSM and lowered, so the
  relief (6-9 m: the road on a slope rising north, a hollow 240-320 m south of it, a low rise
  ~550 m south) is the canopy's as much as the ground's. **No ridge stands at Chew's 366 m** on
  this ground; the start line is put at the record's distance. The cut's place is itself uncertain
  by 300-500 m (Chew) to 1.5 km (THIST3). The dossier's point for the cut lies 140 m off the mapped
  road; the cut is put on OSM's road at the dossier's x. Land cover: continuous forest (15 m,
  0.12 /m, the tool's default, D) and the road (OSM's line, 6 m, D); OSM's modern fields, scrub,
  tracks and 63 buildings removed (dossier: "Modern items to remove").
- **Light.** `dark_night` for the whole slice (moon at the horizon at 00:30, 49 % lit; under the
  canopy nothing: [AST] docs/43 §3.3). The fires are the only other light: eight `[[flare]]`
  entries burning from 0 to the end, radius 6 m, level 0.27 (~2 lux on the docs/37 mapping; D).
  What `tools/site`/`real-ground` give: the sun's position for the date and clock (the `sun` line:
  glare only); the moon is not computed by the kit (it is the dossier's).
- **Finns (146).** The western assault company of I/JR 27, written out: HQ 4, three platoons of
  39 (HQ 3, two LMG squads of 8, two rifle squads of 10), 8 Suomis, 6 M/26s; on line on a 200 m
  front 366 m south of the road at t = 0 = 00:30; the company plan: three platoons assault, each
  on its third of the western half. The western machine-gun group: 6 Maxims, 4 men each and a
  leader, on the start line's west flank, support by fire on the objective. Quality trained (D).
- **Soviets (126).** The artillery men on the western half of the segment: a battalion
  headquarters and two batteries' men, in eight groups of about fifteen round eight fires (each
  battery's commander at its first fire) on the road's verges (gun crews, battery and battalion men: D), each
  man standing and facing his fire; three sentry pairs 55 m south of the road facing the forest.
  Every man a rifle with 30 rounds, no grenade (D). No one alert or briefed of a threat. The
  unit's front is west (the guns faced west).
- **The slice and its neighbours.** Of ~1,000 Finns: one of two assault companies and six of
  twelve HMGs. Left out: the eastern company and its six guns (the same action on the other half:
  its fire and noise would have reached the slice's Soviets from the east; their absence makes the
  slice, if anything, quieter for the Soviets than the night was); the reserve company (not
  committed in the record); the engineer platoon (felled and mined trees after the fight); the
  battalion CP; the Soviet column beyond the segment (its reactions were the 07:00 tank attack and
  the afternoon infantry attack, other slices). The field guns and the quad AA machine guns on
  trucks are not on the map (§5).
- **End.** The built-in attack rules: 4 able Finns within 60 m of the objective and no able Soviet
  within 120 m (the half segment's 228 m), a side broken, or 10,800 s.

## 4. Claim record (docs/18 §7), frozen before the first run

What I expect the model to do, written before any run:

1. **The approach.** With hearing at HEAD (a flat 20 m for friends; for the enemy, sight and
   fire only) and `dark_night` (a standing man seen to ~50 m in the open; the forest's 0.12 /m
   extinction on top), the sentries 55 m out see the leading Finns at a few tens of metres at
   most, and the men at the fires see nothing of the forest beyond the light. Expected: first
   Soviet fire inside 50 m (band 0-150 m: met), probably by a sentry; most of the Soviets first
   learn of the Finns from the shots.
2. **The assault.** The Finns walk (no skis) 310 m to the sentry line in ~4-5 min; the sentries
   die or run; the Finns reach the fire-lit men, who are seen far better than they see (the
   flares light the Soviets; nothing lights the Finns). Expected: the half segment is taken in most
   runs (band 0.6-1.0: met), in well under an hour (the record's ~2 h was for the battalion's
   whole segment with the roadblock built: if the model takes it in 15-30 minutes, that is not by
   itself against the rules).
3. **Losses.** The Soviets, standing in the open round fires with rifles and 30 rounds, return
   fire once alerted; the Finns are in the dark. Expected Finnish losses 5-15 of 146 (0.03-0.10:
   near the top of the band); a miss above 0.10 would point at how the alerted defenders see
   attackers at night (the attackers' muzzle flashes light them) or at the absent cold and
   surprise (§5).
4. **What would count against the rules** (not against missing data): the Finns stalling in the
   forest against men lit by fires who cannot see them; the Soviets breaking contact into the
   forest at speed (they could not: snow; but the model has no snow, so if they do, that is the
   missing snow, not a rule); a fire fight at long range through 300 m of forest (the forest's
   extinction should forbid it); the HMGs shooting their own company on the road (fratricide by a
   base of fire as at Goose Green, docs/44 §7).
5. **What cannot be tested here:** the guns' rounds (no guns), the reserve, the snow, the cold,
   the ski approach, the sound of skis and of the column in still cold air (hearing is off at HEAD
   in this pack, as in every pack but 1943-pacific).

## 5. What the data can say and what it cannot (one line each: the general mechanism, where it lives, who else needs it)

| thing | in the format? | the general mechanism missing, and the other encounters that need it |
|---|---|---|
| snow on the ground | no: `[weather] ground` is normal / dusty / wet / mud only | a ground state with depth and kind (powder, crust, broken trail) per cell (`[[map.ground]]`, `[weather] snow_m`: docs/11 §7) read by `Going::foot` (Pandolf/Heinonen by footprint depth, docs/42 §13.3) and platform going (tracks <= 61 cm, wheels <= 36 cm): Haukila, the 5 Jan roadblock, Kuhmo, Chosin, the Ardennes, Moscow 1941, any winter battle |
| skis (and snowshoes, ahkios) | no movement mode but foot | a means of moving per man (foot, ski, snowshoe; towed sled) with speed by snow and trail (FM 31-70: skis 1.6-5.6 km/h cross-country, 4.8-5.6 on a trail), time to take skis off, firing only halted: rb-core body/`Going`; every ski or snowshoe action (Finland 1939-44, Norway, the Alps, Korea) |
| cold on men | no | a cold state per man by exposure hours, clothing and shelter (hands: dexterity and rate of fire below a skin 15 C; feet: frostbite as a non-battle loss; lying still), relief rotation: rb-core body; Chosin, Stalingrad, the Ardennes, the 44th Division's own losses |
| cold on weapons and engines | no: one stoppage rate per weapon | stoppage rate as a function of temperature and lubricant, first rounds after standing in the cold; tank engines that do not start (1 of 5 German tanks fired at -35 C): weapon and platform data; every winter battle |
| white over-garments against snow by night | no: no garment, no target-background contrast by season | a target's contrast against its background by clothing and ground (white on snow; dark on snow by day): rb-senses detection; Finland, Norway, the Ardennes |
| sound: skis, the column, still cold air | partly: `HEAR_MOVE` (docs/37) exists, off at HEAD here; no ground surface term (snow damps 12-23 dB over 10-80 m, docs/42 §13.3), no crust, no refraction in an inversion | snow and crust in the source level and the path (Albert 1990), an inversion's long-range carry, engines idling as a source: rb-senses `sound.rs`; every night action in winter, Long Tan's rain by analogy |
| a campfire | partly: a `[[flare]]` lights men within its radius | a fire as a light source *and* a beacon (seen far through the dark wood), that spoils the night sight of men who look into it and warms them: rb-core `Light` + senses; Haukila, every bivouac surprised at night (Isandlwana's eve, Rorke's Drift's burning hospital, Long Tan's flares) |
| the column packed on the road (guns, trucks, kitchens, horses) | no: towed guns fire only as anti-tank guns at vehicles; field guns are targets only; no truck with a mount | a field gun firing HE over open sights at men (a gun table for direct fire, its crew turning it), a vehicle as cover and obstacle, an MG mount's depression limit on a truck: rb-sim `atgun`, platform data; Haukila's guns and AA MGs, Brécourt's guns, the Waal's flak |
| squads of two kinds in one platoon table | no: one member list per table | per-squad member lists in `[unit.*.squads]` (rb-data org.rs): the Finnish platoon, the British platoon with its 2-inch mortar group, any platoon with a weapons squad |
| felled-tree roadblock built during the fight | no (engineering has wire, mines, bangalores) | an obstacle built by engineers at a time (abatis): rb-core engineering; Haukila, the Ardennes roadblocks |
| reinforcement arriving at a time | no (`at_s` only holds a unit back) | a unit entering the map at a time and place: scenario format; the AT guns at 07:00 (the second slice), Long Tan's APCs |

## 6. Results

(After the first run; nothing above changed after it.)

## 7. The missing general mechanisms, ranked

(After the first run.)

## 8. Lines and numbers stated against inherited; hand-work

(After the first run.)
