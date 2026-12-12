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

Nothing in §1-§5 or in the pack changed after the first run. One change came between the first
commit (b31bd8c) and the first result read: when T2's event metrics landed (796f40c) the duration
and gun-round bands were written with them, ranges unchanged (4d028a4, committed before the 8-seed
result was read; the seed-1 log of job 5519 had been read while that commit was being checked).

### 6.1 First result (8 seeds, `validate --only haukila-night-cut --runs 8`, HEAD a4a10fd, job 5688)

Runs used a scratch copy of the committed pack beside HEAD's 1944 (the pool resolved the base
wrongly from the bare directory: `throwable "Mk II".max_range_prone_m: no value`, jobs 5544 and
5569; a queue matter, reported below). **Cost: ~216 s of CPU per 10,800-s run on the pool** (8 runs,
433 s wall on 4 cpus), ~550 s locally (a 1,800-s run took 91 s on one local core): 3.5-9
CPU-minutes a run, 272 men, 20 simulated s per wall s.

| band | range | model (8 seeds) | |
|---|---|---|---|
| attacker_wins (half segment taken in 3 h) | 0.6-1.0 | **0.00** | MISS |
| attacker_loss_share | 0-0.10 | **0.33** (48.8 of 146; Soviets 69.2 of 126) | MISS |
| time from step-off to the segment held (`event_time`, missing = end) | 3,600-10,800 s | 10,800 (never held: met only formally, the band's top edge is the run's end) | (ok) |
| Soviet field-gun rounds (`event_count` gun_shot) | 0-3 | 0 (no guns in the slice: by construction) | (ok, untested) |
| first_volley_m (close-order volley log) | 0-150 m | NaN (no volleys in open order, as foreseen) | MISS (no value) |
| first Soviet shot range (`event_value`, T2 form) | 0-150 m | **213 m** | MISS |
| reserve_committed_share | 0-0.3 | (comment: no reserve in the slice) | untested |

**Honest score: 0 of 3 tested held-out bands met** (outcome, losses, opening range); two are met
only formally (duration at the run's end, gun rounds with no guns); one untested.

### 6.2 Seed 1 against the record (`run --log`, job 5519, 1,800 s; `trace` to 120 s, job 5829)

| record (Chew p. 25) | model, seed 1 |
|---|---|
| 23:00-00:30: the battalion on the ridge 366 m out, unseen; "they could see the enemy grouped around numerous campfires" | **t = 0-1 s: every Soviet fire group's leader shouts "get down" and his men go prone "fighting from where I am"**: the `defend` order (the only order the format has for a unit at rest) is a unit that knows it is about to be attacked. At the same moment the six Finnish MG gunners shout "Enemy", "Open fire", then their orders (shouts of 88 dB at 1 m), and their Maxims open on the objective at 3 s from 330-370 m without a target seen (support by fire: "keeping fire on the target"); the Soviets overhear the Finnish shouts at 330 m ("garbled (overheard)", 2 s). First shot of the run at 6-13 s at 330 m in every seed and every variant, day or night. |
| 00:30: "overran the sentries posted about sixty yards from the roadway, and reached the road with little opposition" | the Finns walk the 310 m to the fires in ~7 min under the Maxims' fire, pinned at times; the first hit is at 7:18, a Soviet at a fire hitting a Finn at 4 m; the sentries fire their first hits at 13 min, on Finns going back past them |
| the guns "facing west ... their crews were shot down before they could fire a single round"; the artillery battalion "easily captured" | a close fight at the fires from 7 to 13 min (Finnish hits on Soviets at a median 8 m, Soviet hits on Finns at 15 m, max 41; 17 Soviets give themselves up in 30 min); **at 10:00 the company commander orders a rally** (the 1944 company rule: no ground gained, men pinned) and the platoons fall back, then go in again (a second rally at 21:51) |
| "completed their task in about two hours with only light casualties" | at 30 min: Finns 33 down (17 dead), Soviets 44 down and 17 prisoners; the position not taken; over 8 seeds and 3 h never taken, Finns losing a third of the slice |
| losses by cause | Finnish hits on Soviets: rifle 85 %, SMG 6 %, grenades 10 %; Soviet hits: all rifle. One Finnish own-side hit by a Maxim at 53 m; 4 own-side hits in all (2 grenades at 2 m). By phase (Finns down / Soviets down): 0-5 min 0/0, 5-10 2/2, 10-15 9/5, 15-20 12/8, 20-30 4/9 (+17 surrenders) |
| what each side knew | the Soviets knew of the attack from t = 0 by their order; the Finns knew where the Soviets were by their orders and the fires' light |

### 6.3 Pairs (seeds 1-4, 3,600 s, the same seeds; scratch copies of the pack, deleted afterwards)

Medians of 4 seeds (batch at HEAD a4a10fd; jobs 5689-5692, 5874).

| variant (the fact it tests) | taken | Finns down | Soviets down | Soviet prisoners | Finnish own-side hits | first shot |
|---|---|---|---|---|---|---|
| as committed (night, fires) | 0/4 | 44 | 73 | 23 | 3 | 6 s, 330 m |
| daylight (`light = "day"`) | 0/4 | 38 | 81 | 36 | 0 | 6 s, 330 m |
| no fires (the flares out) | 0/4 | 48 | 71 | 29 | 2 | 6 s, 330 m |
| hearing on (HEAR_MOVE, HEAR_FOE_VOICE, CANOPY_LIGHT, docs/37) | 0/4 | 49 | 51 | 15 | 5 | 6 s, 330 m |
| Soviets on `halt`, not `defend` (a column at rest; a scenario-representation test) | (pending: job 5874) | | | | | |

Read: the fires help the attacker a little (as they should: they light the defenders), but **night
helps the defender, not the attacker** (day: fewer Finnish losses, more Soviet): the darkness that
hid the Finns in the record hides nothing here, because the Soviets know from t = 0 and the
Finnish MGs announce the attack. Hearing as physics makes it worse for the attackers (the Finns'
movement is heard; their own shouts were already heard). None of the variants takes the road.

### 6.4 Verdict

The model loses the Haukila night attack it should win easily: 0 of 8 runs take the road, the
attackers lose a third of their men, and the defenders' first shot comes at 213 m on average (at the Maxims' fire, from men already prone: not traced further). The trace
shows why, and it is not a number: **no surprise is possible in the model** — a unit given any
defensive order is alert at t = 0, there is no state of men at rest round their fires who must
first be woken, and attackers waiting in the dark announce themselves by shouted drill commands
heard at 330 m and by machine guns that open on a support-by-fire order before anyone has seen a
target. Snow, skis and cold (none expressible) would change the speeds and the defenders' state,
but the first failure comes before any of them matters.

## 7. The missing general mechanisms, ranked (by what the trace shows first)

1. **Men at rest and surprise.** A unit's state before it knows of the enemy: asleep, at rest round
   a fire, on sentry, at work, with the time to wake, arm and turn out (minutes for men asleep in
   the cold), set by what the men perceive (a sentry's shot, a shout, the noise of men close) and
   not by the order the scenario must give them. Today `defend` = alert at t = 0, and nothing else
   exists for a unit at rest. Where: rb-core belief/alertness and a scenario task (`rest`,
   `bivouac`) read by rb-doctrine. Needed by: every surprise in the record — Haukila, the 44th
   Division's other bivouacs, Rorke's Drift's warning, Long Tan's opening, Lanzerath's
   paratroopers, any dawn attack on a sleeping position.
2. **Fire discipline of a supporting group before the assault is detected** (hold fire until the
   assault is seen or fired on, or on a signal) and **quiet orders** (drill commands passed by
   whisper, touch or runner when the enemy is near; a shout is 88 dB at 1 m and the comms reach
   ignores the forest, docs/37 §2). Where: rb-doctrine fire control and the support-by-fire task;
   rb-comms voice level by doctrine. Needed by: every night or ambush approach (Haukila, the
   jungle patrol, Brécourt's base of fire, the 1916 raid's silent approach, Long Tan).
3. **Snow as ground and skis as a means of moving** (§5 rows 1-2), with docs/42 §13's numbers:
   the Finns' approach and the Soviets' inability to leave the road. Needed by: every winter
   battle.
4. **Cold on men and weapons** (§5 rows 3-4): the Soviets' state after days in the open, stoppages
   at -30 to -40 C. Needed by: every winter battle.
5. **A fire as a beacon and its effect on night sight** (§5 row 7): the flares say only that men
   near a fire are lit; the effect measured here is small (fires out: Finns 48 down for 44).
6. **The column as targets and obstacles** (§5 row 8): field guns firing over open sights, trucks
   as cover, MG mounts that cannot depress.
7. Format: squads of two kinds in one table; a unit arriving at a time (§5).

## 8. Lines and numbers stated against inherited; hand-work

**Stated by the pack: 10 entries with 73 numbers** (five weapons, two armies, two doctrine names,
the band file's ranges counted apart; `check-pack`, which with the six bands counts 84); **taken
from 1944: 74 entries with 432 numbers** (22 roles, loads, physique, 30 defaults of weapons and
grenades, four grenades, the two doctrines' every key, the model parameters). Lines: pack.toml 17,
weapons.toml 91, org 10, doctrine 6 non-comment lines (124 in all); the scenario's 2,467 lines are
written by a 420-line generator (gen.py), of which ~150 are comments carrying sources. E8 stated 10
entries with 95 numbers and took 70 entries with 433: the same shape. The pack is simpler than
1982's in one way: no organisation table (the Finnish platoon could not be one, §5).

Hand-work (minutes; waiting on the queue apart): reading the briefs and docs 30; the pack and its
sources (four Wikipedia pages, one failed organisation source) 25; ground (`real-ground` 8 s, the
profiles and the ridge question) 10; the generator and scenario 30; bands and claim record 15;
fixing what check-pack found (an integer field as a table, two smoke grenades, plan roles, units
without leaders) 15; reading the runs and the trace 25; this write-up and the ledger 25: **about
2 h 55 min**. Waiting on the queue: about 75 min (check-packs waited 6-15 min each behind builds;
a 3-h validate waited 20 min).

## 9. How to run it, and requests

```
RB_WIP=1 tools/rbq run -q -- check-pack data/eras/1940
RB_WIP=1 tools/rbq submit -- validate --pack <dir>/1940 --only haukila-night-cut --runs 8   # <dir> holding a copy of 1940 and HEAD's 1944
RB_WIP=1 tools/rbq submit -- run --pack data/eras/1940 --scenario haukila-night-cut --seed 1 --log
```

Requests: (a) the queue: a `--pack` job sent to the pool failed to resolve its base 1944 (jobs 5544,
5569: `throwable "Mk II".max_range_prone_m: no value`) while the same pack ran locally (5519); with a
copy of HEAD's 1944 beside it, it ran. (b) The second slice (`haukila-roadblock-armour`) was not
built: it needs T-26s and the Finnish 37 mm Bofors as platforms and a unit arriving at 07:00.
(c) Mechanisms 1 and 2 of §7 to the infantry and senses agents, with this scenario as their
held-out test.
