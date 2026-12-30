# 37. The senses as physics: a man moving heard, the other side's voices, light under a canopy, keeping touch

[Repeated gunfire and attention](#12-repeated-gunfire-and-attention) covers the
optional listening experiment, its assumptions and a matched comparison.
[Shared attention](#13-shared-attention) adds competition from vision,
messages and changes of task.

Status: WIP, 2026-12-11 (expansion run, agent S1, stream G; docs/27). The missing mechanisms that
the jungle patrol (docs/32 §6.1, §6.2, §6.4, §6.8, §6.3) found, built as general physical rules
behind three `[params]` switches of a pack (0 = off: today's behaviour bit for bit), on in
`1943-pacific`, queued for the others (docs/28 rows H1-H6). Keeping touch in a file and pace by
light end in doctrine (I2's files): §4 is the design and the exact change; the senses side (the
belief field it reads) is built.

| Switch | What | Where |
|---|---|---|
| `HEAR_MOVE` | the sound of a man moving, friend or foe; replaces the flat `FRIEND_HEAR_M` (20 m) for individuals | rb-senses `sound.rs`; `lib.rs` (`friend_look`, the enemy loop of `look`, `heard_move`, `heard_place`); `integrate.rs` (`heard_someone`); rb-core `Percept::HeardMove` |
| `HEAR_FOE_VOICE` | a voice or whistle of the other side heard is a heard contact | `integrate.rs` (the inbox loop), `sound::heard_from` |
| `CANOPY_LIGHT` | the light on a man is the sky's times what the vegetation above him passes, through the eye's response | rb-senses `canopy.rs`, `light_on` |
| (either of the above) | `Belief::reach` (how far his sight and hearing reach now), for doctrine | rb-core `belief.rs` `Reach`; set in `integrate_scheduled` |

## 1. The sound of a man moving (HEAR_MOVE)

**Source** (per man, per step; `sound::source_db`). A man who can act and moves faster than 0.2 m/s
is a source of `MOVE_WALK_DB_1M` 60 dB at 1 m walking at 1.3 m/s, + 25 dB per decade of speed
(a run at 3.5 m/s: 71 dB), 40 dB crawling (prone), + 10 dB x `Going::brush` pushing through
undergrowth off a way, - 8 dB x fieldcraft when he moves deliberately (at most 0.8 m/s: FM 21-75's
night step); a horse 70 dB walking with the same speed law. A man still makes no sound of moving;
a man aboard a vehicle none (the vehicle is A2's `HeardPlatform`). Men moving within 5 m of one
another are one source: their energies are summed (a file is louder than a man: five men at 2 m
are +7 dB). Grades D (levels; FM 21-75 §59 calibrates the walk: an ordinary walker heard at about
50 yd by a blindfolded listener in quiet; 60 dB gives 44 m in a 30 dB night).

**Path** (`sound::level_at`). Spherical spreading from 1 m, the existing `ATM_DB_PER_M` and
foliage after ISO 9613-2:1996 Annex A (dense foliage, 2 kHz: 0.08 dB/m over a foliage path of 20 m
or more, 1 dB for 10-20 m, none under 10 m; grade B). The foliage path is the range times the mean
density at the two ends, the density the cell's optical extinction over 0.1 /m (the extinction
`Going::from_optics` takes for a forest; growth under 1 m none). No barrier term for ground or
walls (the sight line is not traced for sound; noted in §7).

**Listener** (`MoveSounds::prepare`). Masker: the scenario's `ambient_db`, rain (40 dB at 1 mm/h,
+12 dB per decade; D), the din between reports (the impulsive 1-s level less `RALLY_GLIMPSE_DB`,
the same glimpsing rule as a shouted voice) and his own movement (his own level less
`OWN_MASK_DB` 13.5 dB: the ear 1.5 m above the feet and glimpsing between his footfalls; D),
power-summed, never below the absolute threshold (10 dB) raised by his threshold shift from
gunfire and hearing damage. He hears a source whose level at his ear clears the masker by
`HEAR_SNR_STILL_DB` -3 dB halted, `HEAR_SNR_MOVING_DB` +3 dB on the move (D; FM 21-75: "stop
frequently and listen").

**What is heard.** A comrade heard and not seen is perceived (`SawFriend`, as before) but placed
where the ear puts him: his bearing with the faint-sound error of `bearing_sd` and his range times
a log-normal factor (`range_est_ln_sd`); it refreshes his mark. Who he is is taken as known (the
man of one's own file is expected there); a stranger's footfalls are not attributed. A man of the
other side heard is `Percept::HeardMove { bearing, bearing_err, range_est_m }` (no side, no key):
`integrate::heard_someone` takes it for one of ours if a friend mark or a group is believed there
(`friends_there`, as for a shot), else refreshes the contact it is consistent with (`heard_assoc`,
the gate of a heard shot, factored out unchanged) or makes a heard-only contact of unknown side,
sets a threat bearing if he had none, and never counts as fire (`last_fired` unset). Sight
confirms it (the existing merge of a sighting with a synthetic contact).

**The flat 20 m as a consequence.** One man walking (60 dB) on open ground, the listener halted:

| masker | walker | running man | 5 men walking together | creeping man |
|---|---|---|---|---|
| quiet night, 30 dB | 44 m | 140 m | 95 m | 4.5 m |
| countryside by day, 40 dB | 14 m | 47 m | 31 m | 1.4 m |
| moderate fire (impulsive 95 dB over 40 dB) | 8 m | 28 m | 18 m | 0 |
| a firefight (impulsive 105 dB) | 3 m | 11 m | 7 m | 0 |
| heavy fire (impulsive 115 dB: the comms firefight) | under 1 m | 3 m | 2 m | 0 |
| jungle by day 45 / at night 55 dB (docs/32 claim 11) | 8 / 2.5 m | 27 / 9 m | 18 / 6 m | 0 |

The listener walking himself: 1-3.5 m in every row (his own feet). So "a comrade moving heard at
~20 m in battle noise" is what the physics gives for a group of men moving in moderate fire, or a
single man in quiet; for one man walking in a firefight it is 3 m, and in heavy fire nothing.
The constant was 2-7 times too generous in battle and too mean in quiet.

**Cost.** One pass per step over the movers (group sums on a 5 m hash), a masker per listener (the
impulsive level recomputed every other call, as the din), and per pair a few flops where the pair
loops already are (the friend reading at its refresh, the enemy candidates of the spatial index
within the listener's reach). Ticks per second: §6.

## 2. The other side's voices (HEAR_FOE_VOICE)

rb-comms already delivers a voice or a whistle to every listener in acoustic reach, friend or foe
(eavesdropping; the enemy gets it garbled, or at best partial within `ENEMY_UNDERSTAND_M`);
`integrate` dropped every delivery of the other side. Now: a delivery of the other side's voice or
whistle that is heard at all by the physics of §1 (shout `RALLY_SHOUT_DB_1M` 88 dB, normal voice
60, whistle 110 at 1 m; foliage and the masker as above; comms reaches as over open ground and
does not know the foliage, which put a Japanese order through 220 m of jungle in the first try) is
a heard contact through `heard_someone`: bearing with the shot error by experience (x
`BEARING_LOW_SNR` when garbled), range by ear, and the side told when the words were made out
as foreign (`Reception::Partial`: close by), else unknown. A language difference as pack data
was not built: every pair of sides is taken as speaking different tongues within the comms
distance (true of every pack but the 1863 one: noted for E2's pack).

## 3. Light under a canopy (CANOPY_LIGHT)

**Transmittance** (`canopy::transmittance`). Vegetation of 5 m or more is overhead cover. A cell
passes exp(-0.5 x extinction x height) (Beer-Lambert through the stand with a clumping index 0.5:
Chen & Black 1992, grade C) and, if its going has stems at most 8 m apart (a forest or plantation:
closed crowns; an orchard's 9 m do not close), at most `CANOPY_CLOSED_T` 5 % (closed temperate
stands 2-10 %, beech in leaf 2-5 %, rainforest 0.5-3 %: Canham et al. 1990; Chazdon & Fetcher
1984; grade C, from memory). The man's light is the geometric mean over his cell and four points
5 m off (crowns close over a narrow track). Primary rainforest (0.26 /m, 30 m): 2.0 %; the 3 m
track through it: 6.5 %; a beech wood: 5 %; an orchard of 6 m, 0.03 /m: 91 %.

**The eye's response** (`canopy::light_of`, `lux_of`). The model's light is a fraction of
daylight's *reach* of the eye, not an illuminance, so the product is taken in lux and mapped back,
log-log between anchors: 1 at 100 lux and over (photopic: contrast thresholds flat), the full moon
(0.2 lux) at `LIGHT_MOON` 0.125, clear starlight (1e-3 lux) at `LIGHT_DARK_NIGHT` 0.04, and 2e-5 lux
(starlight under a 2 % canopy) at 0.003, a standing man made out at about 4 m (FM 21-75: by touch
and sound; the value E6 authored for the whole map). The two middle anchors are the model's
existing named lights; the illuminances are standard (IES), grade B; the mapping grade D.

**What changes.** By day nothing (a rainforest floor at 2 % of an overcast sky is ~200 lux). At
night and at dusk the light on each man depends on where he stands: a man in a clearing or on a
track under a thin canopy is seen from the dark wood farther than the reverse. The flare's light is
shaded the same way; a muzzle flash is not. Scenarios now give the open sky's light: the 1943-pacific
night is `dark_night`, the dusk ends at `dark_night` (before: 0.003 for the whole map, row J2).

## 4. Design for doctrine: keeping touch in a file, pace and interval by light

Not built (rb-doctrine `individual.rs` is I2's). What the senses now provide:

- `Belief::reach: Option<Reach { sight_m, hear_m, at }>` (rb-core `belief.rs`), set each step for a
  man due while `HEAR_MOVE` or `CANOPY_LIGHT` is on: `sight_m` the farthest a standing man is made
  out in the light on him (MAX_VISUAL_RANGE x light, canopy included), `hear_m` the farthest a man
  walking on clear ground is heard by him now (his own feet and the din included). None with both
  switches off (the doctrine change must then do nothing).
- Friend marks (`FriendMark { pos, at }`) refreshed by sight or by hearing (`HEAR_MOVE`), with a
  heard position's error. The age `t - at` of the mark of the man ahead is the touch test.
- `Percept::HeardMove` for an unexplained movement (the halt-and-listen trigger), and heard contacts
  (`ContactSource::Heard`, `last_fired` unset) for what a listening post hears.

The rule (FM 21-75, 1944, §19-20 and the night patrol; FM 31-20 / FM 72-20 on jungle movement:
contact kept from front to rear, "halt, pass the word"; grade C for the practice):

1. **Station on the man ahead.** In `Formation::File` (and `Column`), a man of slot k keeps station
   on the man of slot k-1 of the order of march (the unit's members in `BilletView::unit_members`
   order, the leader at 0), not on the leader. Where: `individual.rs` `follow()` (line ~1597), the
   default arm that ends `(to_world(lp, heading, formation_offset(f, k, kept)), "keeping place and
   interval in formation", false)` (line ~1682). Change: when `f` is File (or Column) and
   `obs.belief.reach.is_some()`, let `ahead = slot k-1`'s member; if `obs.belief.friend(ahead)` is
   fresher than `TOUCH_S` (5 s, D), the slot is `ahead_mark.pos - dir * kept` with `dir` the unit
   heading (the leader's `heading` argument), and the man walks at the unit's pace; else step 2.
   (Today 11-13 of 16 stop on a stale mark of the leader in the first minute, docs/32 §4.2.)
2. **Lost touch: halt, pass the word.** A man whose man ahead is staler than `TOUCH_S` closes on
   the mark at the quick for at most `TOUCH_SEEK_S` (10 s, D), then halts (`plan.stay`, kneeling)
   and passes the word forward: `Act::Say { channel: Voice { shout: false }, to: Person(ahead),
   content: Command(Command::Halt) }`; a man receiving a Halt from the man behind him passes it on
   to his own man ahead (the chain reaches the leader by voice, man to man). Restart when the man
   ahead's mark is fresh again (seen or heard) or a `Forward` arrives.
3. **The leader who has lost his rear halts.** The unit leader (slot 0) whose slot-1 man is staler
   than `TOUCH_S` (or who receives the passed Halt) halts the unit (`Command::Halt` to the unit by
   voice, the existing signal) until the rear is back in touch (slot 1 fresh), then `Forward`.
4. **Interval by light.** The interval kept `kept` (`follow`, from `interval_kept`) is capped at
   `0.7 x max(reach.sight_m, reach.hear_m)` and floored at `MIN_SPACING_M`: in the dark a file
   closes up to within sight or earshot of the man ahead (FM 21-75: night patrols close up; the 2 m
   E6 wrote into the night scenario, row J4, becomes a consequence).
5. **Pace by light.** In `follow`, `pace_default` falls to the careful step when `reach.sight_m` is
   under ~10 m (a man feeling his way: FM 21-75 §20 "the weight balanced on the rear foot"). The
   `Pace` enum has no slow walk: either a `Pace::Careful` (rb-core person.rs, kernel speed ~0.5
   m/s: M1/kernel) or a speed cap in `Plan` (`max_speed`). Needs the kernel; leave to after M1.

**What the senses add to I3's keeping touch** (built on HEAD's perception, `Individual::follow`,
the `_ =>` arm; docs/31 §6.7). With `HEAD`'s senses the man ahead is "perceived" by sight or inside
the flat 20 m, so a file within 20 m never loses touch and one beyond it loses it at once, by day
and night alike. With `HEAR_MOVE` on: (a) **a heard man ahead is a station mark**: his friend mark
is refreshed with his heard position (`SawFriend` with the ear's bearing and range errors), so `t -
at` stays small while he is within earshot and the station is kept on a slightly noisy point; a
man halted and listening hears farther than one walking (FM 21-75's "halt and listen" pays off in
the model: -3 dB against +3 dB and his own feet); (b) **a heard man who is not where anyone is
expected** (no friend mark or group believed there, `friends_there` false) is a heard-only contact
of unknown side (`ContactSource::Heard`, `heard_only`, `side: None`, `last_fired` unset): the
trigger for "halt, listen, challenge" rather than for fire; (c) `Belief::reach` says how far the
man's own sight and hearing go now, for the interval and the pace by light (4-5 below), so the
doctrine need not know the light or the noise.

A doctrine switch (`[doctrine] keep_touch = true`) so the 1944 battles stay as they are until the
panel says otherwise.

**The post that pools what its men see** (docs/30 §6.1). The belief side exists: `Report::Sighting`
received is kept one per witness (`Belief::note_sighting`, integrate). What is missing is a man of
the post telling his corporal by voice what he sees (rb-doctrine `cavalry.rs`, the outpost duty,
~line 640 sends only the corporal's own count by courier): a man of the post who sees enemy the
corporal has no sighting of from him says `Report::Sighting` (himself witness) by voice; the
corporal's count is the merge of the witnesses. Not in my files: proposed to the coordinator.

## 5. The held-out test: the patrol before and after

`rb friend-track` on `jungle-patrol-{day,dusk,night}`, seeds 1-4, side 0 (the US patrol) every
30 s and side 1 (the Japanese) every 60 s. Before: HEAD 9213290 (the switches did not exist; the
night and dusk files with E6's 0.003). After: the three switches on in the pack, the scenarios
giving the open sky's light (`dark_night`). No number was moved after the first after-run except
one correction of a defect (a Japanese order heard through 220 m of jungle in the first try,
because comms knows no foliage: the voice now passes the same physics, §2). The patrol's
behaviour (station kept on the leader, docs/32 §6.8) is unchanged: §4 is not built.

| | before day / dusk / night | after day / dusk / night |
|---|---|---|
| fresh marks per man (of 15) at 1 min | 4.8-5.0 / 4.8-5.0 / 5.5-5.6 | 4.2 / 4.2 / 1.1-1.6 |
| ... at 3 min | 4.5-4.8 / 4.5-4.8 / 4.5-4.6 | 4.0 / 4.0 / 1.2-1.6 |
| ... at 5 min | 4.4-4.6 / 4.4-4.6 / 4.2-4.4 | 4.0 / 4.0 / 1.2-1.7 |
| mean error of all marks at 1 / 3 / 5 min, m | 9 / 22 / 35 · same · 12 / 26 / 41 | 9 / 18 / 29 · same · 17 / 27 / 38 |
| groups (chain 20 m) at 3 min | [12, 4] · [12, 4] · [11, 5] | [13, 3] · [13, 3] · [13, 3] |
| first of the patrol to know of the enemy | scout by sight 11-20 m (2); messenger, leader by the shots (2) · scout by sight 5-8 m (3), by shots (1) · nobody | the same men and senses (day: leader by the shots 2, scout by sight 2) · same · nobody |
| the lieutenant's delay after the first man, s | 58, 44, 0, 32 · 50, 59, never, 8 | 0, 74, 0, 32 · 50, 5, 66.5, 8 |
| first of the Japanese to know | by sight at 12-20 m (3), by the shots (1) · — · nobody, ever | by sight 12-20 m (3), by the shots (1) · — · nobody, ever |

Read:

1. **Fresh marks are now set by the senses, not by a constant.** By day the patrol's men walk and
   hear each other only within 1-3 m over their own feet in 45 dB; what keeps marks fresh is
   sight (15 m): 4.0 instead of 4.5-5.0. At night sight is 4-8 m (§3: a man on the track under
   6.5 % of the canopy is made out at ~8 m, off it ~4 m) and hearing 1-2.5 m in the 55 dB chorus:
   1.1-1.6 fresh comrades instead of 4.4-5.6. Day and night now differ, as they must; before they
   were the same because both were the 20 m.
2. **Fresh marks stay close to exact** (0.1-0.8 m against 0.1-1.1 m before): a comrade heard and
   not seen is placed by ear (bearing 15-40 deg, range by a factor), but only those within 1-3 m
   are heard at all, so the error is small in metres.
3. **Nobody hears the ambush at night, still.** Six men lying still make no sound; the patrol on
   the track is 60 dB a man, +5-7 dB for the three to five men within 5 m of one another, so a
   Japanese listener lying 5-9 m off the track hears the head go by at 4-6 m in a 55 dB night:
   just short. With the night's ambient at 45 dB (a sensitivity run, not adopted: seeds 1-4, the
   same files otherwise) the Japanese hear the patrol at 6-8 m in 4 runs of 4 (heard-only
   contacts) and in one the lieutenant sees one of them at 7 m; nobody acts on a heard-only
   contact (doctrine: no fire, no halt, no report). So the night result now turns on two things
   with names: the ambient masker (one broadband 55 dB, row J3, grade D: §7, its spectrum) and a
   doctrine that does nothing with what is heard (§4, the halt and listen).
4. **The patrol still splits in the first minute** (13 of 16 stop on a stale mark of the leader):
   the senses cannot fix a station kept on the wrong man (§4).

## 6. Panel and performance

**Switches off = HEAD.** `rb fingerprint` (state mode, every float bit) of HEAD 4d68595 plus this
work against HEAD 4d68595: hedgerow, lanzerath, raid-1916, little-round-top-1863 and
valley-of-tears IDENTICAL, 3 of 3 seeds each at --limit 300; maida-1806 seed 1 at --limit 120
IDENTICAL. rb-senses tests: 56 pass.

**Performance** (rbq, not exclusive: the machine was shared, so differences under ~10 % are
noise). Switches off against HEAD 4d68595 (seed 1, own limit): maida-1806 339.3 s against 341.7 s
of wall, omaha-dog-white 9.0 against 8.8 s: no cost when off. Switches on (the scratch variant
f8bb6a0) against its base 223d1aa: maida-1806 349.5 s against 388.1 s (0.71 against 0.67
simulated s per wall s, +11 %), omaha-dog-white 3.5 against 5.7 s (+60 %, a short run on a loaded
machine; the order is what to take). The cost is `sound::prepare` (one pass over the men a tick
with a 5 m cell hash, the impulsive din every second call) and one `heard` test per observer and
unseen enemy inside `reach2`; worth an exclusive measurement before the switches go on in the
Napoleonic packs.

**Panel** (switches on in every pack: scratch commit f8bb6a0 = 223d1aa plus this work with the
three defaults at 1; `--runs 4`; not on any branch). Against `docs/panel/baseline-223d1aa-no-
napoleonic.json` (the same base, so every move is the switches): 21 band values moved, 3 band
status changes, all ok -> MISS: lanzerath attacker:defender losses 8.85 -> 2.12 (band 4-100;
defender incap 3.2 -> 10.2, attacker 28.8 -> 21.8), singling Germans who gave themselves up
6.25 -> 2.50 (band 5-40), kommerscheidt German tanks lost 1.50 -> 0.75 (band 1-5). Every 1944,
1916 and 1973 map is daylight (light 1), so `CANOPY_LIGHT` is inert there (under(1, t) = 1 for t
over 1 %) and the moves are hearing: the old flat 20 m for a friend's mark becomes 1-30 m by the
noise, and unseen enemies moving within earshot become heard-only contacts with a bearing
(`threat_bearing`, contacts that fire and fusion can use). Lanzerath is the one to read first:
the German assault crosses open pasture into a pine wood held by men in foxholes; three times the
defender losses in 4 runs is more than noise, and the likely path is defenders shifting in the
wood heard by attackers within 10-30 m. Not traced yet (request below: one switch at a time and a
trace of who hears whom there). Napoleonic was compared only against
`napoleonic-b83a5ee-contact-rules.json` (an older base: M1's contact rules have landed since),
so its moves (maida sustained melee 0 -> 0.5 MISS, hougoumont-wall attacker share 0.48 -> 0.37
MISS -> ok, cavalry-square breaks 0 -> 0.25 MISS) are not attributable here; the battles do run
the new code (maida +11 % cost), so they will move.

**Recommendation.** Keep the three switches on only in 1943-pacific, as committed. Do not flip
them in 1944, 1916 or 1973 until the lanzerath move is traced (it may be right: a man shifting in
a wood 15 m from the enemy is heard; it may be a heard-only contact drawing more fire than it
should, which is doctrine's use of the percept, not the physics). `HEAR_FOE_VOICE` and
`CANOPY_LIGHT` alone should be near-inert in daylight packs and could go first; a one-switch panel
of the 1944, 1916 and 1973 packs (43 CPU-min) would show it. Napoleonic: fingerprint first
(coordinator's method), then a panel against a same-base baseline.

## 7. Not built, and what the 1991 pack will need

- **The ambient masker's spectrum.** The scenario's `ambient_db` is one broadband number and masks
  footfalls as broadband. A night chorus of insects and frogs is loud in narrow high bands (3-8
  kHz) and leaves the band of footfalls and voices (0.3-2 kHz) quieter; a listener hears through
  the gaps. The jungle night's 55 dB (row J3, D) is therefore the most sensitive input of the night
  result (§5): a masker per band (or an `ambient_footfall_db` beside `ambient_db`) is the next
  refinement, from published rainforest soundscape spectra, not from the patrol.
- **Barriers for sound.** No ground or wall term (comms has `TERRAIN_BLOCK_DB` 12 dB on a traced
  line); a man behind a bank is heard as in the open. Adding it costs a sight trace per heard pair
  (the friend pass has one cached: reuse it).
- **Wind.** `World::wind` is not a masker yet: wind noise at the ear (~45-50 dB at 5 m/s,
  60-70 dB at 10-15 m/s; ear-level flow noise, D) belongs in `sound::masker_db` with the rain.
  Downwind and upwind refraction (ISO 9613 meteorological correction) neither.
- **Who it is.** A comrade heard is taken as the man he is; the heard friend is not "someone of
  ours" when no mark is near. An unknown footfall near no friend mark is a heard contact of unknown
  side, so men may take their own stragglers for the enemy (Miller: men fired at noises), which the
  doctrine does not yet do (no fire at heard-only contacts).
- **Element groups** (P9) keep the flat FRIEND_HEAR_M for their edge (`element_cues`).
- **For E7 (1991, thermal sights in a sandstorm).** (1) A sensor band on the observer (eye, image
  intensifier, thermal): for thermal the light factor (`lit_ranges`, `light_on`, the canopy) does
  not apply, the target factor is his temperature contrast (a man ~5-10 K over sand by night, less
  by day; a running engine more), and foliage still hides (leaves are at air temperature). For a
  man on foot the sight is a `Kit` item; for a crew A2's `platform_senses` ports carry it. (2) Dust
  and sand as an atmospheric extinction on every line of sight (`Weather::visibility_m`: sigma =
  3.912 / V by Koschmieder, applied as transmittance exp(-sigma r) in `line_of_sight` beside the
  vegetation), per band: sand particles of ~10-100 um attenuate visible and 8-12 um almost alike
  (thermal gains a factor of ~1.5-2 in range in a sandstorm, not more; the large gain is in smoke
  of sub-micron particles: HC smoke is near-transparent in LWIR). Smoke clouds need a per-band
  mass extinction coefficient (`World::smoke` today has one). (3) A vehicle's dust plume on dusty
  ground (`Ground::Dusty`, kernel `weather`) is the 1863 vedette's dust too (docs/30 §6.5): the
  plume as a smoke-like emitter that is seen from far before the men are (a column's dust read
  as "a column"). (4) Hearing in a sandstorm: the wind masker above; engines (`HeardPlatform`) are
  A2's and should use the same `sound::level_at` and masker.


## 8. Hearing made general and seeing through the air by channel (agent O1, 2026-12-11)

### 8.1 Two faults of the hearing mechanism, fixed in the mechanism

The three 1944 bands that went to MISS with the switches on (§6) were traced (seed 1 single runs,
the base against `HEAR_MOVE` alone, and a scratch build printing every heard movement, every
heard-only contact made and every friend reading where the physics and the flat 20 m disagree:
the table below). Lanzerath: no enemy movement heard at all (0 heard moves, 0 heard-only
contacts); the band moved because friend readings vanished where the flat 20 m had said "heard"
and the physics did not (US 63,523, Germans 1,701,370 readings in the run). Singling: 651 heard
moves (12 by US crew aboard, mean range 35 m), 4 heard-only contacts, friend readings lost
271,564 / 718,617. Kommerscheidt: 1,754 heard moves (42 by German crew aboard, mean range 9 m),
23 heard-only contacts, friend readings lost 706,315 / 320,797.

| seed 1, 30 min | base | `HEAR_MOVE` alone |
|---|---|---|
| Lanzerath US incapacitated / German incapacitated | 10 / 32 | 5 / 27 |
| Lanzerath Germans pinned (share of man-time) | 64 % | 86 % |
| Singling German incapacitated / gave up | 61 / 5 | 35 / 5 |
| Kommerscheidt US gave up / German incapacitated / German vehicles lost | 3 / 5 / 0 | 10 / 12 / 1 |

Fingerprints (seed 1, 300 s): `HEAR_MOVE` alone differs on all 13 of the 1944, 1916, 1973 and
drill battles; `HEAR_FOE_VOICE` alone on 9 of 13 (Lanzerath, hedgerow, Valley of Tears and the
dawn patrol identical); `CANOPY_LIGHT` is inert by day (its light factor is 1 above 1 % light)). Two faults, both of the mechanism, not of any pack:

1. **A crewman in a running vehicle heard men walking outside.** `sound::source_db` silenced a
   man aboard as a *source*, but as a *listener* he had only the ambient and the din as masker, so
   a tank crew "heard" footfalls at 10-40 m over their own engine (the vehicle side,
   rb-sim `platform_senses`, already says "not inside a vehicle: its own engine drowns the rest").
   Now every running vehicle (someone able aboard, not knocked out or destroyed: the rule of the
   fuel law) is a source of its type's `idle_db` / `moving_db` at 1 m in every listener's masker
   (`sound::running_vehicles`, `vehicles_at`), the crew at ~1 m from it. Inside a tank the crew
   hear 93 dB(A) at idle and 108-117 moving (Abrams; Bradley 101-115; M113 106-118: US Army
   Hearing Program, Fort Campbell, "Common noise levels", B), which the platform data's 95 / 112
   match; a man on foot beside a running tank is deafened to footfalls the same way. Cost: one
   pass over the platforms a step and one sum per listener over the running vehicles.
2. **A comrade firing was not "heard".** The flat 20 m stood for every sound a comrade makes; the
   physics replaced it by his footfalls only, so a comrade firing from the next hole, unseen, was
   no longer perceived and his mark went stale (the contact-fear balance `contact_threat` counts
   friends perceived in the last 10 s; I2's keeping touch, the pinned appraisal's comrades). A
   report is located by ear at any range the friend pass reaches: now a comrade firing (his
   signature window) is heard (`friend_look`).

What is left of the flat 20 m: a comrade still and silent, unseen, is not perceived. That is the
physics; what a man *believes* of a neighbour he cannot see or hear is a question of memory and
of voice contact (men in holes call to each other; noise discipline forbids it), not of the ear.

### 8.2 Seeing through the air: the law as built (rb-senses `optics`)

One path, every observer, every obscurant (docs/42 §1.2):

- **Extinction per channel** (visible, near-IR, thermal): sigma_c = sigma_vis x ratio_c of what
  makes it (`Obscurant`: haze, fog, dense fog, rain, snow, dust, smoke: the engineer's table, each
  ratio a test against the sheet); sigma_vis from a visibility by Koschmieder (3.912 / V; MOR
  2.996 / sigma, WMO, A). Only the **excess over clear air** (23 km, 0.17 /km) is applied: every
  calibrated battle is a clear day, so clear air is the calibrated case, not a new loss.
- **Apparent contrast**: visible and near-IR C(R) = C0 / [1 + SGR (e^(sigma R) - 1)] (V&J 2004
  eq. 8.41; SGR from the scenario: desert 1.4, typical 3); thermal dT(R) = dT0 e^(-sigma R); an
  active-IR lamp's light goes out and back (2 sigma R) and ends at its reach. Smoke on the line
  (World::smoke) multiplies C by its transmittance (the person rule SMOKE_MAN_CONTRAST is this
  with SGR 1), opaque under SMOKE_OPAQUE in the visible; thermal sees through it at T^0.05 (FM
  3-50: fog oil "Attenuation Only", the smoke row's 0.01-0.1).
- **What the sensor resolves**: f*(C) = f0 ln(C / thr0) cycles/mrad (an exponential minimum
  resolvable contrast or temperature curve), capped, 0 at or under threshold. The eye: thr0 the
  model's field threshold 0.01 (Blackwell x field factor, SMOKE_CONTRAST_INF), 1.72 cycles/mrad at
  full contrast (20/20: 30 c/deg), so f0 = 0.373; an optical sight multiplies both by its
  magnification. First-generation FLIR: f0 0.84 c/mrad, thr0 0.0033 K, fitted through Howe's two
  calibration points (an M60's front recognised at 3.8 km in 0.16 /km and 3.1 km in 0.51 /km: a
  unit test fails if either moves).
- **Into the search**: cycles on target N = f* H / R (Johnson). The search law already in the
  model (LAMBDA0, SIZE50_MRAD, SIZE_EXP; `size_response`) is Johnson's curve in apparent size for
  the unaided eye in clear daylight, so a sensor and an atmosphere enter as a **gain on range**:
  R_eff = R x f*_eye,clear / f*_sensor(C(R)) (`optics::view` -> `gain`), which is exactly the
  magnification for an optical sight in clear air (the old `rl / pmag`, the old `DETECT_R0_M x mag
  x sqrt(light)`); below threshold nothing is found however long the search (the hard edge E7's
  light proxy lacked). The light law (`lit_ranges`) stays for the eye; an intensifier multiplies
  the illuminance by its gain; a thermal imager needs none; an active-IR sight lights its own
  targets within its lamp's reach.
- **Target contrast**: visible 0.4 (man and vehicle; the Soviet night-sight rating "not less than
  0.4", C); thermal: a vehicle running 10 K (D; Lute: "Virtually all of them showed hot"), at
  rest 1.25 K (Howe's M60, B), a man 5 K (D).

### 8.3 The sensor table (`optics::SENSORS`, by name)

| name | channel | mag | what limits it | source, grade |
|---|---|---|---|---|
| eye | visible | 1 | light law; f* eye curve | Koschmieder/WMO (A), 20/20 acuity, field threshold 0.01 (D) |
| binocular-6x, periscope-1x, sight-3x/5x/7x/8x/10x/12x | visible | as named | eye curve x mag | M1A1 GPS 3x/10x (ARI TR 778, B-), TKN-3 5x, TSh2B-32P 7x, TPD-K1 8x, ISU 12x (C) |
| tis-flir1-10x | thermal | 10 | FLIR1 curve (f0 0.84, 0.0033 K, cap 6 c/mrad) | Howe 1993 §2.5 (B, fitted to his two points); M1A1 TIS 10x (C) |
| isu-flir1-12x | thermal | 12 | FLIR1 curve | Bradley ISU 4x/12x (C); same family (D) |
| ir-tpn1-l2 | near-IR active | 5.5 | lamp 800 m (out and back), lamp seen ~2 km | FM 100-2-3 1991: "visibility decreases to 800 meters when the night sight is used" (A); TPN-1 5.5x (C); seen-at D |
| ir-tkn1-ou3 | near-IR active | 5 | lamp 350 m, seen ~1 km | TKN-1/TKN-3 300-400 m (Army-Guide; T-62 manual, C); AN/VSS-1 glow 800-1,000 m (TM 11-5855-250, A, scale) |
| ir-1pn22-ou3 | near-IR active | 6.7 | lamp 400 m | BMP-1 1PN22M1, OU-3GA2 ~400 m (C) |
| ii-gen2-4x | near-IR passive | 4 | illuminance x 1,000 | AN/PVS-4: a man at 400-600 m in starlight and moonlight (TC 23-11, B-C); gain D |
| ii-tpn1m-passive | near-IR passive | 5.2 | illuminance x 300 | TPN-1M-49-23: a tank >= 1,300 m at 5e-3-5 lux (Army-Guide, C, modernised); gain D |

Unit tests pin the law against the sheet: Koschmieder and MOR; the table's ratios (rain and
advection fog neutral, radiation fog 2.7/8.7, haze 0.51/0.78, smoke 0.01-0.1, dust 0.4-0.7);
clear air = the old factor for every optical row (exactly); Howe's FLIR points (3.6-4.0 km good,
2.9-3.3 km poor, detection beyond 6 km); the 1991 storm (V 500 m dust, SGR 1.4: a 10x day sight
finds a tank to 0.35-0.65 km, the eye less, the FLIR 1.1-2.5 km); the active-IR lamps end at
their reach; the eye curve's 1.72 c/mrad at full contrast.

### 8.4 The platform side (done by O1 after P2 landed)

1. rb-core `platform.rs`: `ViewPort` gets `sight: &'static str` (a row of `optics::SENSORS`; ""
   = an optical sight of the port's magnification); `view_sights` returns (bearing, half width,
   magnification, sight) per port, as `view_ports` does for the first three.
2. rb-data `platform.rs`: a port may have a fourth element, the sight's name
   (`ports = [[0, 3.3, 10.0, "tis-flir1-10x"]]`); rb-senses' test
   `every_sight_named_in_a_pack_is_a_row` checks every name in every pack against the table
   (rb-data cannot depend on rb-senses).
3. rb-sim `kernel/platform_senses.rs`: `r0 = DETECT_R0_M * scale * ...`, with scale the best
   `optics::vehicle_scale` of the sights that hold the bearing (the atmosphere once a step;
   dT0 10 K for a vehicle with someone able aboard and not knocked out, else 1.25 K; the smoke
   transmittance of the sight line when there is smoke). `vehicle_scale` is exactly
   `mag * sqrt(light)` for an optical sight in clear air without smoke (unit test
   `vehicle_scale_is_the_old_factor_in_clear_air`); under the threshold of every sight the
   scale is 0 and the vehicle is not found.
4. 1991 `platforms.toml`: the M1A1 gunner's and commander's narrow field also as
   `tis-flir1-10x`, the M3A2's as `isu-flir1-12x`. No other pack names a sight yet.
5. Not done: `NightKit` (viewer_mag, searchlight_m) still holds the night sights of 1973; giving
   the T-55 and T-62 ports `ir-tpn1-l2` / `ir-tkn1-ou3` is the next step (§8.7). Vehicle smoke
   is new: before, a vehicle behind a smoke cloud was found as if the air were clear.

**What A4's gunnery should read from this path.** A gunner who cannot resolve the target cannot
lay on it. The same `vehicle_scale` (or `optics::view` for a man) at the gun's sight gives the
sight's apparent range gain on that line; laying and ranging should read (a) whether the sight
resolves the target at all (`None`: no aimed fire, only at the last known position), and (b) the
cycles on target, N = f*(C_app) H / R (`Sensor::f_star`), against Johnson's 1 (detect), 4
(recognise), 6.4 (identify): a gunner should lay a deliberate shot only from recognition, and
his range estimate (by stadia or by eye) should degrade as N falls, while a laser range finder
does not (it needs only the return, which the same transmittance two-way bounds). The obscurant
is in `Atmosphere::current()`, the smoke in `w.smoke_transmittance`; no gunnery code should
read visibility any other way.

### 8.5 The scenario keys wanted (for K4, who adds them to the reader: exact)

`[weather]`, three keys, each optional:

| key | unit, range | absent | meaning |
|---|---|---|---|
| `visibility_m` | m, > 0 | clear air (no excess extinction) | the meteorological visibility V (Koschmieder, 2 %); the excess extinction 3.912 / V - 0.17 /km is what the path applies |
| `obscurant` | one of `haze`, `fog`, `dense_fog`, `rain`, `snow`, `dust`, `smoke` | `haze` | what limits V: sets the near-IR and thermal extinction as ratios of the visible (`optics::Obscurant::ratio`) |
| `sgr` | > 0 | 3.0 | sky-to-ground ratio of the scene (V&J 2004 Table 8.1: desert clear sky 1.4, forest 5-25) |

rb-core `world::Weather` gains `visibility_m: f64` (0 = clear), `obscurant: u8` (the order
above, 0-6, `Obscurant::from_code`), `sgr: f64`; the scenario reader copies them. Then
`optics::Atmosphere::current()` takes them from the world (one line: it becomes
`Atmosphere::of_visibility(w.weather.visibility_m, Obscurant::from_code(w.weather.obscurant), w.weather.sgr)`,
O1 or whoever holds rb-senses), and the interim pack keys `WEATHER_VIS_M`, `WEATHER_OBSCURANT`,
`WEATHER_SGR` go. Ambient noise needs no new key: the scenario's `ambient_db` is read already
(`scenario_data.rs`, `w.noise.ambient_db`, with rain added); the 1991 storm's wind is the one
case that would want it raised (no source for a level yet).

### 8.7 Where else the path is needed (checks, not fits)

- **The Valley of Tears at night** (not built): the 1973 pack's T-55 and T-62 crews would carry
  `ir-tpn1-l2` (gunner: TPN-1-22-11 / TPN1-41-11 with the L-2G, 800 m out and back, 5.5x; the lamp
  seen by any IR or intensifier viewer to ~2 km) and `ir-tkn1-ou3` (commander: TKN-1 with the
  OU-3K, 350 m); the Israeli Centurions none (the pack's own comment: no night sight in 1973;
  crews found the Syrians by noise, flares and the Syrians' own IR lamps). With the law, an
  IR-equipped T-55 sees a Centurion at 800 m on a dark night and the Centurion sees nothing but
  the beam, which a viewer-equipped Israeli would see at 2 km: the asymmetry of the night battles
  comes out of the rows, not out of a light level. Today's `NightKit` (viewer_mag, searchlight_m)
  holds the same facts and is not read (P2: name the row instead, §8.4).
- **Flers-Courcelette at dawn** (1916): the scenario gives the light (moon to day by sunrise);
  the mist and the smoke of the barrage are not stated. With `[weather] visibility_m` and
  `obscurant = "fog"` (§8.5) the mist is one line; its value needs a source (none in the
  scenario's sources), so nothing is set.
- **The jungle patrol** (canopy): no atmosphere is set, so `optics` is inert there: identical by
  construction (the canopy is `CANOPY_LIGHT`'s, already on in that pack).
- **Smoke for vehicles**: placed smoke clouds are in one battle only, Omaha (grass fires), which
  has no vehicle. Smoke grenades thrown by infantry (`util::smoke_point`) and the smoke of bursts
  can occur in the eight 1944 battles and drills with vehicles (Singling, Kommerscheidt, La
  Fière, Brécourt and the tank and gun drills); a vehicle behind smoke is hidden from a gun only
  when §8.4 (2) passes `smoke_t`: fingerprint those when P2 lands it.

### 8.6 73 Easting laid out again and run (docs/35 §10; scenario and bands at 495f7fb)

The layout and the held-out bands were committed (495f7fb) before any run of it. Four runs
(seeds 1-4) per case, `RB_WIP=1`, `validate --runs 4`. Cases:

| case | binary | pack state | COVER_PEN |
|---|---|---|---|
| base (today's senses) | 495f7fb (switches off, no optics) | 495f7fb | off (before 809d16b) |
| head | 794103 (HEAD's crates, switches off) | HEAD 809d16b+ archive | on (1991 inherits 1973's) |
| clear | HEAD + O1 (switches on, sights, optics) | HEAD archive + O1 platforms | on |
| clear, cover off | same | same + `COVER_PEN = 0` | off |
| storm | same | + `WEATHER_VIS_M 500`, dust, SGR 1.4 | on |
| storm, cover off | same | same + `COVER_PEN = 0` | off |
| storm, no thermal | same | storm, the TIS / ISU ports removed | on |

| case (job) | US vehicles lost (0-1) | Iraqi armour lost (40-61, held out) | through (0.75-1) | first round through armour, m (1,000-2,000, held out) | Iraqi vehicle-gun rounds (2-15, held out) | men hit US / Iraqi |
|---|---|---|---|---|---|---|
| base (5253) | 20.5 | 31.0 | 0 | 3,025 | 349 | 19.0 / 27.2 |
| head (5296) | 20.0 | 33.25 | 0 | 3,025 | 359 | 21.2 / 26.8 |
| clear (5290) | 20.5 | 32.5 | 0 | 3,025 | 363 | 19.2 / 32.0 |
| clear, cover off (5291) | 20.25 | 30.0 | 0 | 3,025 | 365 | 16.5 / 29.5 |
| storm (5292) | 19.75 | 34.75 | 0 | 315 | 87 | 7.8 / 36.2 |
| storm, cover off (5293) | 20.75 | 28.0 | 0 | 315 | 75.5 | 10.0 / 22.5 |
| storm, no thermal (5294) | 19.5 | 19.5 | 0 | 269 | 91 | 14.2 / 17.8 |

Every band misses in every case (21 US vehicles fielded: the troop is lost).
An earlier storm pair on a scratch build (thermal chosen by type name, 495f7fb packs, cover off)
gave the same picture: Iraqi armour 36.0 with thermal against 25.75 without.

What the runs show. In clear air every case looks alike: the first US round flies at 3,025 m
(the same event on every binary: a contact on the open reserve or the BMPs), the Iraqis fire
350-375 rounds, the US loses 20 of 21 vehicles, about 31 Iraqi armoured vehicles fall, the troop
never goes through. The storm moves what it should move by channel: Iraqi vehicle-gun rounds
350-375 → 75-107, the first US round 3,025 m → 315 m, attacker men hit 19 → 8-11. Thermal against
no thermal in the storm (the Janus counterfactual): Iraqi armour knocked out 19.5 → 34.75 and
Iraqi men hit 17.8 → 36.2; it does not move the US losses. Clear weather against the storm (the
"about 1:1" counterfactual): US men hit 19 against 8, Iraqi 32 against 36, so the clear day is
the closer to even, as Biddle has it, but for the wrong reason (both are a lost troop).

Why the US still loses its troop (traced, storm, seed 1): the first US contact is at 4:18, at
~300 m, and the fight is at 200-300 m. The berms are 2.2 m high (generator, grade D: "too high to
fire over", against a T-72 of 2.23 m): the tank is hidden whole, so no channel can find it until
the troop is on the open sides of the U at a few hundred metres, where the T-72s shoot first
(3BM9 at 250 m perforates a Bradley's turret and an M1A1's hull side). The primary reports have
US gunners seeing the turrets over the berms by their heat at 1,400-1,500 m and firing sabot
through the earth (the cover law, A3, lets the rod through; it cannot help a gunner who has no
target). That is a layout question (berm height against the turret: the sources say the hulls
were in the berms, the turrets above), not a sense one: it is the next change and it needs its
own claim record, since the bands are held out and the scenario was frozen with 2.2 m. Second:
the Iraqi crews were mostly out of their vehicles at first (Lute, IDA D-1110); every Iraqi crew
in the scenario is aboard and alert. Both are the scenario's, neither is tuned here.

COVER_PEN (A3) for 1991: on against off, clear air: Iraqi armour knocked out 30.0 → 32.5, US
lost 20.25 → 20.5, the rest unchanged; storm: Iraqi armour 28.0 → 34.75, Iraqi rounds 75.5 → 87,
US lost 20.75 → 19.75. It moves toward the sources (sabot through the berms) and nothing leaves a
band it was in: 1991 should keep it on (it already inherits it from 1973 since 809d16b).

### 8.8 The identity proof (seeing through the air)

A build of HEAD with every O1 change but the three switches off (`HEAR_MOVE`, `HEAR_FOE_VOICE`,
`CANOPY_LIGHT` = 0), against HEAD (job 5285; `fingerprint --scenario all --runs 1 --limit 300`,
state mode): 57 of 61 identical. The four that differ, La Fière, Brécourt, the Valley of Tears and
`drill-tank-he`, are battles with vehicles in which clouds appear (burst smoke, burning wrecks,
the dust of tracks: `kernel.rs`, `effects::smoke`, `kernel/weather.rs`): a vehicle behind a cloud
is now found through its transmittance (`vehicle_scale(.., smoke_t)`), where before vehicles read
no smoke at all. That is the obscurant path doing what it is for, not a drift of the clear-air law:
the other 57 (every non-wip scenario the binary knows, vehicle battles such as Singling,
Kommerscheidt and the tank drills among them) are bit-identical, so `DETECT_R0_M * vehicle_scale(..)` equals the old
`DETECT_R0_M * mag * light.sqrt()` there. The clear-air person law is untouched (`look` takes the
through-the-air branch only when `Atmosphere::active()`).

### 8.9 The switches on by default: the panel

`HEAR_MOVE`, `HEAR_FOE_VOICE` and `CANOPY_LIGHT` are on in the compiled-in calibration since
O1's commit of the senses code; the panel of the 1944, 1916, 1973 and 1943-pacific packs
(4 runs) with them on against HEAD without them.

The panel (4 runs; A = HEAD 63ba382, B = HEAD at submit time, bdb7c72 and after, + O1's files
with the three switches at 1; so B also carries other agents' commits landed between: N1's
culmination metric, T2's event metrics; read the moves with that in mind):

| battle | band | A -> B | why (the traces of §8.1) |
|---|---|---|---|
| Lanzerath | attacker/defender losses [4, 100] | 3.56 -> 10.31, MISS -> ok | the friend-presence loss fixed by "a comrade firing is heard": the defenders keep their marks of each other; US hit 8.5 -> 3.2 |
| Kommerscheidt | German tanks lost [1, 5] | 0.75 -> 2.25, MISS -> ok | crews no longer hear footfalls over their engines (fault 1): the tanks stop turning on phantoms in the bocage and are engaged |
| Kommerscheidt | median range of US rounds through German armour [183, 274] | 134 -> 267, MISS -> ok | the same: German tanks no longer close blind |
| Omaha (Dog White) | half the platoon at the bluff [600, 1800] s; platoon hit at the wall [0, 6] | 0 -> 948 s; 13.8 -> 6.0, both MISS -> ok | under the wall men hear each other move (the flat 20 m had them all aware): the platoon moves up as men see comrades go (B's other commits may share this) |
| Singling | Germans who gave up [5, 40] | 9.25 -> 16.0, ok -> ok | (S1 had 6.25 -> 2.5 with the faults) |
| Brécourt | Germans who gave themselves up [3, 12] | 3.25 -> 1.0, ok -> MISS | not traced: German men hit also fall 11.75 -> 5.75 (MISS before and after), so fewer are pressed to surrender; Brécourt's gun crews in their trench now hear the paratroopers' approach (`HEAR_MOVE`) and are less often surprised. Owner of the surrender rule: doctrine (I-stream) |
| Valley of Tears | held / tanks | 4/6 -> 4/6 | moves within bands |

Bands met 28 -> 32 of 45 (held out 2/6 -> 10/15 is mostly the newly marked roles of T1/T2, not
O1). With that, the switches are on in the compiled-in calibration (`HEAR_MOVE`,
`HEAR_FOE_VOICE`, `CANOPY_LIGHT` = 1; the 1943-pacific pack's own lines are now redundant). Not measured: the napoleonic and 1863
packs (the panel was 1944, 1916, 1973, 1943-pacific); the 13-battle fingerprint said every one
moves, so those packs' bands should be checked by their owners on the next panel.

### 8.10 What remains

- A comrade still and silent behind cover is not perceived (physics); what a man believes of a
  neighbour he cannot see or hear is memory and voice contact (I3/I4's keeping touch; the 10 s
  freshness of `contact_threat` in rb-senses `integrate.rs`). A fall is not a sound source yet.
- The scenario's `[weather] visibility_m / obscurant / sgr` (R1, §8.5); the interim `WEATHER_*`
  pack keys until then.
- 1973: the T-55 / T-62 ports `ir-tpn1-l2` / `ir-tkn1-ou3`, the lamp seen by passive viewers (the
  row has `lamp_seen_m`; nothing reads it yet: a lamp on is a signature, like a muzzle flash).
- A4's gunnery reading the path (§8.4).
- 73 Easting: the berm height against the turret, and the crews out of their vehicles (§8.6); both
  the scenario's, each with its own claim record.
- Tank main-gun rounds per kill needs rounds counted by round type (`stats.rs`, T2's).

### 8.11 Knowing the enemy as the enemy: design for the next senses agent (not built)

The finding (J1 docs/49 §9; E9, E10): `IDENT_RANGE` (150 m, a `Param`, grade D, "uniform/helmet
shape readable") caps the range at which a man marks a seen man, or a formed body
(`formations.rs`: `range + radius < IDENT_RANGE * light`), as enemy, unless he is firing inside
the enemy cone or is mounted (`IDENT_RANGE_MOUNTED` 400 m, coats). So every opening is at
~149 m: Agincourt's archers never loose at 200 m, Rorke's Drift and Agincourt open at 149 m.

The rule, stated generally. A side is known when *any* of these holds, each a channel of what is
seen or known, not a range:

1. **Detail resolved** (today's rule, made the optics path's): the cycles across the man,
   N = f*(C_app) H / R with H his height (§8.2), reach Johnson's identification level
   (N50 = 6.4 for "which side", Johnson 1958, B; the eye's f* in clear day gives ~150-180 m for a
   standing man, the old number, so it stays where it was calibrated). Night, fog, smoke and a
   sight's magnification then move it by the same law as detection (a 6x binocular: ~900 m).
2. **The body's form**: a formed body (`SawFormation`) is identified by its size and order at the
   range where its *width* resolves the same N: a company front of 100 m is "a formed body in the
   enemy's dress and order" far beyond a single helmet. Per pack: `ident_formed_m` per the era's
   manuals (a battalion in line known at 1,000-1,500 paces in the black-powder drill books, a
   column's dust and glitter farther; to be sourced per era, D until then). The 1944 open order
   gives no form: absent key = today's single-man rule.
3. **Colours, standards, coats**: `ident_mounted_m` (today's 400 m) generalised to
   `ident_colours_m` for armies that carry them (standards, banners, livery: medieval, horse and
   musket; none in 1944).
4. **Where it comes from and what he was told**: a body moving from inside the believed enemy
   front toward his own line, in the sector his orders name, with no friend expected there, is
   marked enemy (`belief.threat_bearing`, the order's front, no friendly unit believed in that
   sector). This is what Agincourt's and Rorke's Drift's observers knew: nobody else was coming
   from there. Fratricide comes from the failure of exactly this (a friend where none is
   expected), so the rule must read the friendly units *believed* in the sector, not the truth.

Data and identity: the keys are optional `[params]` per pack (`IDENT_FORMED_M`,
`IDENT_COLOURS_M`, and a switch `IDENT_BY_FRONT`); `IDENT_RANGE` becomes a `Tunable` with the
same 150 m; absent keys leave every run bit-identical (fingerprint as §8.8). What it should do to
the three openings: Agincourt's archers know the advancing French as enemy at their first sight
of the formed body (rule 2 or 4), so the opening is set by the bow's own range and the order to
loose, not by 150 m; Rorke's Drift likewise by the defenders' fire order (the Zulu came from the
believed front); the 1944 battles unchanged (open order, no colours, keys absent). Measure: the
three openings (J1's, E9's, E10's bands) before and after, with the panel of §8.9 for the rest.

## 9. Agent O2 (2026-12-13): what O1 switched on, measured; the path through the air finished

### 9.1 The scenario keys: answer to K4's task 2e (for K5)

No new key is needed from the reader. What the senses read from a scenario:

- `[weather] visibility_m`, `obscurant`, `sgr`: already in the reader (`crates/data/src/scenario.rs`
  `WeatherDef`, copied to rb-core `world::Weather` by `scenario_data.rs`), exactly as §8.5 asked.
  Since O2 they are read: `optics::Atmosphere::of_world(w)` (person look and vehicle look) takes
  them, and falls back to the pack's interim `WEATHER_*` keys only when the scenario gives no
  visibility. The interim pack keys can go once no pack sets them (none does).
- `ambient_db` (top level of the scenario; with rain added by `kernel::weather::with_rain_noise`):
  the ambient masker of hearing (§1). It stays where it is: a key of the place and hour, not of the
  weather. A wind-noise term (the 1991 storm) would be `[weather] wind_db`; there is no sourced
  level for it, so it is not asked for.
- `light`, `light_change`, `[[flare]]`, `sun`: as they are.

### 9.2 The path through the air, finished (O2)

What 509f682 left: the law (`optics`), the sensor table, the vehicle look reading it; the person
look reading it only for the eye and plain optical ports; the atmosphere from interim pack keys
that no pack sets. What O2 added:

1. **The scenario's weather is read.** `optics::Atmosphere::of_world(w)` takes rb-core
   `Weather.visibility_m / obscurant / sgr` (the reader's `[weather]` keys, K4), `sgr` 0 meaning
   `WEATHER_SGR` (3); without a visibility it falls back to the interim pack keys. Both looks
   (rb-senses `Look`, rb-sim `platform_senses`) call it once a step.
2. **One sight choice for both looks.** `optics::best_sight(ports, bearing, atm, light, r, dt0,
   smoke_t)`: of the sights on the bearing (rb-core `view_sights`, a port's fourth element names
   its row), the one with the largest `gain x sqrt(light)` (the vehicle law's own factor). The
   person look now uses it (it used `port_mag`, magnification only): a crewman sees men through a
   thermal sight at `DT0_MAN_K` 5 K and needs no light for it, and through an active-IR sight
   within its lamp's reach. With plain optical sights in clear air it is `port_mag` exactly, at
   any light (unit test `best_sight_is_the_old_port_mag_in_clear_air`).
3. **Night sights as a second port.** A night sight is a second port on the same arc naming its
   row; by day the day sight always scores higher, so a day battle is unchanged (unit test
   `a_night_sight_beside_a_day_sight_wins_only_in_the_dark`). 1973: the T-55 and T-62 gunner's
   `ir-tpn1-l2` (TPN-1 family with the L-2G: 800 m, FM 100-2-3, A; 5.5x, C). The commander's
   OU-3 channel is not given (his cupola port is 2.5x; the TKN-1's day channel is 5x and giving
   the row would also move the day battle: a data question for the 1973 pack, not a sense one).

### 9.3 What 509f682 switched on: fingerprints (O2)

509f682 put `HEAR_MOVE`, `HEAR_FOE_VOICE` and `CANOPY_LIGHT` at 1 in the compiled-in
calibration on the strength of a panel of 1944, 1916, 1973 and 1943-pacific whose two sides were
different commits (A 63ba382 against B = a later HEAD with O1's files: §8.9 says so), and no
other pack was measured. O2's measure: the same commit (e91d170) with the three switches at 0
(scratch commit `refs/rb-agents/O2/offh`) against itself as committed, `fingerprint --runs 1
--limit 300`, a sample of 32 scenarios over every pack (job 6269):

- **differ (23 of 24 measured):** 1863 little-round-top, vedette-marsh-creek, drill-vedette; 1916
  raid, flers-d1; 1944 lanzerath, singling, kommerscheidt, brecourt, la-fiere, omaha-dog-white,
  hedgerow, drill-dawn-patrol, bocage, drill-tank-dust; 1973 valley-of-tears; 1991 73 Easting;
  classical thyrea, ridge-open; napoleonic maida, quatre-bras-69th, drill-cavalry-square,
  drill-musketry-rain.
- **identical:** jungle-patrol-night (1943-pacific sets the three switches itself: the control).
- **not run (8):** the scenarios of the packs not built into the binary (1415, 1811, 1879, 1904,
  1914, 1940, 1982: they run with `--pack`): to be measured by the held-out score.

So the switches move every pack that has men in it: they are a change of the whole model, and
were landed measured on four packs with a confounded base.

### 9.4 Drills of the path, and a defect of the old vehicle law at night

Drills (wip, `RB_WIP=1`; seed 1, `run --log`), each against its clear twin on the same build:

- `1944/drill-sight-fog` (drill-tank-range in radiation fog, V 450 m: ARL-MR-35, B). Clear twin:
  all six targets knocked out between 3:09 and 5:21, the first at 400 m. Fog: one target only,
  the 300 m one, at 20:41 (the tank's contrast edge for the eye at SGR 3 is ~310 m, §9.2; the
  300 m target sits on it, so it is found late; no other target is found in 30 minutes). As the
  law says: a magnified sight resolves more but cannot pass the contrast edge.
- `1944/drill-sight-smoke`. First design (three HC clouds, the default wind) identical to the
  clear twin to the half-second: the lines to the targets passed between and beside the drifting
  clouds, whose edges only thin the contrast. Now a screen (16 HC clouds every 80 m across the
  range, 180 m in front of the firing line, light air along it): the five targets behind the
  screen are not engaged in 30 minutes; the one off to the right, outside the screen (750 m
  abeam), is knocked out at 2:38 (landed binary 8ac7b4a, seed 1). Clear twin: all six by 5:21.
- `1944/drill-tank-dust` (existing): the section's own dust between it and the targets.
- `1973/drill-sight-night-ir` (dark night, 600 m: a T-62 with its IR gunner's sight against a
  Centurion without; a control pair of Centurions). First run: the *control* pair engaged each
  other at 600 m within 5 s. That is the defect: the vehicle law took the light only as
  `sqrt(light)` on r0 (light clamped at 0.02), with the 1/(1+(r/r0)^2) tail and no edge, so a
  6x sight on a dark night found a tank at 600 m at once (r0 = 700 x 6 x 0.2 = 840 m). The person
  law has an edge (`lit_ranges`: nothing beyond MAX_VISUAL_RANGE x light: 48 m for a man on a
  dark night, 150 m under the moon, the anchors of LIGHT_DARK_NIGHT and LIGHT_MOON).
  **Fix, general:** `optics::night_edge_m(light, crit)`: the same edge for any target, scaled by
  its critical dimension over a man's (Johnson: range of a task scales with the root of the area
  shown; B for the law; man 1.75 x 0.5 m, D): a tank of ~3 m is not found beyond ~150 m on a dark
  night and ~480 m under a full moon (docs/42 §1.3 proposes 2-3 times a man: D, consistent);
  magnification does not move it (as for men); a thermal sight, a lamp within its reach or an
  intensifier's gain lift the light the edge reads; a vehicle that has fired in the last 10 s
  shows its flash and has no edge. By day (light 1) there is no edge: every day battle is
  unchanged by construction. Night and dusk battles with vehicles move (flers-d1-1916 at dawn).

### 9.5 The switches, measured on one commit: the panel

The panel of 1944, 1916 and 1973 (4 runs; 54.6 CPU-minutes a side), the same commit e91d170
with the switches as committed (on) against the scratch commit with the three at 0 (off),
`tools/panel diff`: **bands met 28 -> 30 of 44 (held-out 9 -> 10 of 16, fitted 19 -> 20); no band
leaves its range.**

| battle | band | off -> on | |
|---|---|---|---|
| Lanzerath | attacker/defender losses [4, 100] | 2.64 -> 11.08 | MISS -> ok |
| Lanzerath | US incapacitated in the frontal phase [0, 1] (held out) | 11.25 -> 3.00 | MISS, toward the band |
| Kommerscheidt | median range of US rounds through German armour [183, 274] | 274.07 -> 268.58 | MISS -> ok (at the edge: noise-sized) |
| Kommerscheidt | German tanks lost [1, 5] | 1.75 -> 3.25 | ok |
| Brécourt | Germans who gave themselves up [3, 12] | 0.50 -> 0.75 | MISS both: **not** the switches |
| Singling | Germans who gave up [5, 40] | 10.25 -> 11.75 | ok |
| Omaha | half the platoon at the bluff [600, 1800] s | 830 -> 950 | ok |
| raid-1916 | the party back out (share) [0.5, 1] | 1.00 -> 0.50 | ok, at the edge |
| Valley of Tears | Israeli tanks knocked out [5, 15]; exchange [2, 6] | 8 -> 12; 3.75 -> 2.50 | ok |

Against §8.9: the Lanzerath and Kommerscheidt moves are confirmed on a clean base; Omaha's two
bands were already met with the switches off on this commit (the §8.9 move was the other commits
between its A and B); and Brécourt's surrenders, which §8.9 put on the switches, miss with them off
too (0.50): its loss belongs to something landed between 63ba382 and e91d170, not to hearing. So
hearing stays on by default, as O1 left it, now measured on the three packs with banded battles.
**Not measured:** napoleonic, 1863 and classical moved in the fingerprints (§9.3) and have bands
(napoleonic: drills and Maida; the panel there is ~190 CPU-minutes for both sides at 2 runs: a
request), and the packs not built into the binary (1415, 1811, 1879, 1904, 1914, 1940, 1982)
are measured only by the held-out score (`tools/panel heldout`). The raid's "back out" share at
the band's edge (1.00 -> 0.50 in 4 runs) is the one move to watch.

### 9.6 73 Easting with the storm read from the scenario; what remains (O2)

The storm is now the scenario's own `[weather]` (visibility 500 m, dust, SGR 1.4; §9.2), not a
scratch pack. 4 runs each, `validate --only eagle-troop-73-easting` (jobs 6640, 6641; the clear
case is the same build with the scenario as it was):

| case | US vehicles lost (0-1) | Iraqi armour lost (40-61) | through (0.75-1) | first round through armour, m (1,000-2,000) | Iraqi vehicle-gun rounds (2-15) |
|---|---|---|---|---|---|
| clear (as frozen) | 20.50 | 32.50 | 0 | 3,025 | 363 |
| storm (now in the scenario) | 19.75 | 34.75 | 0 | 315 | 87 |

Both rows equal O1's scratch-pack runs (§8.6) to the hundredth: the scenario keys reproduce the
interim pack keys exactly, and the person look reading a crewman's sights (§9.2) moves nothing
here. Every band still misses: the berms (2.2 m, the T-72 hidden whole) and the crews all aboard
are the scenario's layout, not the senses (§8.6); the senses give the eye ~300 m and the thermal
sight its range in the storm, as the sources say.

What remains, in order:

1. **A crew shares what one of them sees.** A vehicle perceives and decides by its commander
   (rb-sim `platform.rs` `crew_rep`); the gunner's sight (the T-62's IR, the M1A1's TIS) feeds
   only the gunner's belief, and nothing tells the commander (drill-sight-night-ir). The general
   rule: a crewman's sighting is reported on the intercom to the commander within a few seconds
   (as a man calls a target to his leader). Owner: the platform/crew model (P2's successor or
   A-stream); it moves every vehicle battle by day too, so it needs its own panel.
2. **The night edge keeps no memory.** A vehicle found by its flash is lost again 10 s after it
   stops firing if it is beyond the edge; crews at night lay on the last flash. The track should
   decay, not vanish (the person law's tracks have the same shape: `TRACK_TAU_S`).
3. **The napoleonic, 1863 and classical panels** for the hearing switches (§9.5; a request).
4. **The commander's IR channel** (TKN-1 / OU-3, `ir-tkn1-ou3`, 350 m) on the 1973 T-55 and T-62:
   the pack's cupola port is 2.5x, the TKN-1's day channel 5x; a data question for the pack.
5. **Thermal through smoke for men**: the person look drops a pair at SMOKE_OPAQUE whatever the
   sight; a thermal sight should see through fog oil and HC (the vehicle look already does).
6. **The lamp seen.** An active-IR lamp in use is a signature to any IR or intensifier viewer at
   `lamp_seen_m`; nothing reads it yet.
7. §8.11 (knowing the enemy as the enemy): not started by O2.

### 9.7 The vehicle continuation rule: behind a switch, off (O2)

26cd825 also made a vehicle in view stay in view only while a sight still finds it (smoke, fog,
the night edge). Its fingerprint against its parent (job 6914, seed 1, 300 s, 14 scenarios):
identical on drill-tank-range, lanzerath, flers-d1-1916 (dawn, with tanks: the night edge does not
bite there), raid-1916, omaha-dog-white, jungle-patrol-night and maida-1806; different on the seven
with clouds (la-fiere, brecourt, valley-of-tears, drill-tank-he, drill-tank-dust, kommerscheidt,
singling). Not measured on bands when O2's time ended, so it now sits behind the switch
`VEHICLE_LOST_IN_OBSCURANT` (rb-senses params), **off**: the continuation is the old one again
(acquisition through smoke, O1's, and the night edge stay on). To switch it on: the panel of
1944/1916/1973 with it at 1 against 0 on one commit (~55 CPU-minutes a side). The smoke drill's
screen result (§9.4) was taken with it on; with it off the drill should be re-run.

## 10. Surprise: readiness before the alarm, and knowing the enemy as the enemy (agent O3, 2026-12-13)

Three held-out encounters failed for one reason no rule could say: Haukila 1940 (docs/48: "a
defend order is alert at t = 0"), Bénouville 1944 (docs/51 §5: the garrison awake in 5 s, the
record's asleep), Rorke's Drift 1879 (docs/45: opening range 195 m against 320-550, every
formed body's fire capped by `IDENT_RANGE` 150 m, §8.11). Two general things were missing; the
sources are docs/42 §30.

### 10.1 Readiness: a state of a man (rb-core `Readiness`, rb-senses `readiness`)

| state | perceives | acts (doctrine stepped) | leaves it when |
|---|---|---|---|
| `posts` (default) | all | yes | never: every file before O3, bit for bit |
| `rest`: awake, not at his post (round a fire, in a dug-out, at work) | all | no | an **alarm** -> turning out (rest delay) |
| `asleep` | only what wakes him | no | an **alarm** -> turning out (sleep delay); footfalls at his ear -> `rest` |
| turning out | all | from `ready_at` | `ready_at` -> `posts` |

- **The alarm** (the same cues for every army and era; nothing scripted): rounds at him (hit,
  near miss, blast, a burst or a grenade landing near); **a shot heard** (any report heard at all
  is far above a sleeper's waking level, docs/42 §30); **a comrade's voice**: awake, anything his
  own side says to him (an order, "enemy!", a report); asleep, only a shout, a whistle or a
  runner (a man shaking him); and, for a man awake at rest, **an enemy he knows as the enemy**
  (a contact of the other side, seen or heard this step: §10.2). A figure or a noise of unknown
  side is no alarm: that is the crash at Bénouville taken for falling wreckage.
- **Waking without alarm**: a man asleep hears footfalls only where their level at his ear
  passes `WAKE_DB` (with `MOVE_WALK_DB_1M` 60 dB at 1 m and 55 dB(A): within ~1.8 m); he wakes
  to `rest` (not yet alarmed) and then is alarmed by what he perceives.
- **The time to turn out**, uniform per man between the sheet's bounds (`TURN_OUT_REST_*`,
  `TURN_OUT_ASLEEP_*`): his doctrine is not stepped until then (the kernel gives him no acts);
  then he is at his post with the orders he holds and what he has perceived meanwhile.
- **Passing the alarm** needs no rule of its own: a sentry at his post acts by his doctrine
  (shouts, fires), and both are alarms to the men in earshot; a man turned out does the same.
- **Data**: one key, `readiness = "posts" | "rest" | "asleep"`, on a `[[force]]` (every man), a
  `[[force.subunit]]` (its men) or a `[[force.man]]` (his own); the inner wins. Absent = `posts`.
  Read only while `READINESS` (rb-senses, a pack `[params]` switch) is on: with it off the
  stated file runs as the frozen one (the measure of §10.5).

### 10.2 Knowing the enemy: a state of a contact

| state of a contact | in the model | permits |
|---|---|---|
| perceived | a `Saw` or `HeardMove` contact with `side = None` | watch it; it is no alarm to a man at rest; (1944 doctrine: also fire: see below) |
| known hostile | `side = Some(enemy)` | alarm, fire by the doctrine's rules, close order's volley |

What makes a perceived man known (lib.rs person look; formations.rs for a body):
1. **His detail read** (`IDENT_RANGE`, 150 m by day, as calibrated). With `IDENT_BY_LIGHT` the
   range is read as detection reads it: r / light / magnification < 150 m (the law formed bodies
   already used: `range + radius < IDENT_RANGE x light`): ~19 m under a full moon, ~6 m by
   starlight, ~900 m through a 6x glass by day.
2. **His coat** (mounted, `IDENT_RANGE_MOUNTED`) and **his fire** from inside the enemy cone: as
   before.
3. **Where he comes from** (`IDENT_BY_FRONT`, §8.11 rule 4): inside the observer's enemy cone
   (`ENEMY_CONE_RAD` about his threat, watch or facing) and where none of his own is believed
   to be (the test already used for a shot heard from friends: `friends_there`, a friend mark
   or a group under 2 min old at that bearing and range). He is taken for the enemy: the side
   given is the observer's belief, not the truth, so a friend where none is expected is shot at
   (fratricide by the same rule).
4. A heard foreign voice made out (`HEAR_FOE_VOICE`, `Reception::Partial`) and a report of
   contact: as before.

Not built (doctrine, I6's file; the exact request is §10.6): **the challenge**. Today the 1944
individual doctrine fires at any perceived man (`Belief::hostiles` includes `side = None`), so
outside close order identification decides only alarms and volleys, not a rifleman's fire. The
rule: a man at his post who perceives a man not known hostile within his challenge range
challenges ("Halt! Who goes there?", a shout: itself an alarm to his comrades), and fires if
there is no answer within the sheet's time or the man runs or fires; beyond it he watches and
reports. Perceived-only contacts are then targets only for area fire on an order.

### 10.3 What it is not

No number was chosen to meet a band; the delays and the waking level are the sheet's (§30). No
per-scenario switch: the key states a fact of the record, the switches are model-wide. One
mechanism for day and night: by day a man at rest is alarmed at the range his senses give him
a known enemy (150 m by detail, farther by the front rule), by night the same law at night's
ranges.

### 10.4 A crew shares what one of them sees (design only; O2's first open item)

Today a vehicle decides by its commander (rb-sim `platform.rs` `crew_rep`), and each crewman's
belief is fed by his own port (`platform_senses`): the gunner's sight (the T-62's IR, the M1A1's
TIS) reaches only the gunner. The general rule, any vehicle and era: **a crewman who acquires a
contact his commander does not hold reports it on the intercom; the commander's belief gets it
as a report** (`ContactSource::Reported(gunner)`, position at the reporter's error, side as the
reporter has it), after the report's time. The report is the same act as a man calling a target
to his leader (`Report::Contact`, `Channel::Vehicle { phone: true }` within the hull, no range
limit, no garbling inside a buttoned vehicle; the engine noise that deafens the crew to outside
sounds, §8.1, does not touch the intercom). The time: a target call is a fixed form ("Gunner,
sabot, tank, ..."); FM 17-12 gives 5 s or less for ranging and 35-45 s for the whole engagement
from halt (docs/42 §3): take 2-5 s (D) until a crew drill sheet is read. Where: rb-sim
`platform_senses` after each crewman's look: for every vehicle with an intercom (all tanks after
1940; data: a `PlatformType` flag, absent = none, so 1916 tanks and every older pack are
identical), push into the commander's inbox the reports of contacts any other crewman made this
step that the commander's belief lacks. It moves day tank battles (the commander's choice of
target and his halts), so it needs its own switch and the panel of 1944/1973/1991; not built.

### 10.5 Measured

All at the binary f691106 (the code commit), packs staged from it (`tools/stage-pack --rev
f691106`), the switches put on in the staged copy's `[params]` only. Held out: no number was
moved after a run.

- **Identity.** 16 scenarios (raid-1916, lanzerath, singling, brecourt, drill-dawn-patrol,
  maida-1806, hedgerow, la-fiere, omaha-dog-white, bocage, quatre-bras-1815-69th, ridge-open,
  thyrea, little-round-top-1863, valley-of-tears, eagle-troop-73-easting), seed 1, 300 s, state
  mode, f691106 plus the fingerprint's cut of `readiness: Posts` (b74e0e8) against the parent's
  binary (8e9e365 = c16d8d9): IDENTICAL, 16 of 16 (job 7622). Without the cut every run differs
  by the new field's text alone (job 7464). The three stated files against their frozen copies at f691106 (300 s): equal
  (haukila-night-cut a9baa7c6, benouville-canal-bridge aa941d9b, rorke-first-assaults 61e444c8).
- **drill-surprise-night** (1940, 4 runs): first shot 130 m off, 125 m with READINESS and with all
  three (band 0-150: met either way); time to it 85 s off, 87 s on (band 120-600: missed either
  way). The sentries at their posts see the squad at the moonlit edge and fire; the sleepers wake on
  that shot. What the band asked for (the sentry's challenge first, fire later) is I6's challenge,
  not built (§10.6).
- **drill-open-ground-1879** (4 runs): opening range 149 m off, 549 m with all three (band
  320-550: missed off, met on). IDENT_BY_FRONT moves it; 549 m is the pack's own `first_volley_m`,
  the close-order doctrine's hold, now the limit instead of the 150 m of IDENT_RANGE.
- **Haukila 1940** (4 runs, 3600 s): frozen (docs/48 §6.1): the post alert at t = 0, the road not
  taken. Stated, off: road taken 0.00 (0.6-1.0 MISS), Finnish losses 0.37 (0-0.1 MISS), time 3600
  (ok), guns 0 (ok), first fire range NaN / first Soviet shot 139 m (0-150 ok). READINESS on: 0.00,
  0.33, 3600, 0, NaN / 148 m: the same bands met and missed. The Finnish support-by-fire opens at
  3 s and the shots wake the bivouac (a shot heard is an alarm, §10.1): the surprise is spent by
  the attacker's own fire plan, not by the defender's readiness.
- **Bénouville 1944** (4 runs): frozen (docs/51 §8): first German shot 4.7 s, bridge held 0 of 8.
  Stated, off: bridge 0.00 (MISS), time to hold 1809 s (300-900 MISS), first German shot 3.25 s
  (10-120 MISS), British killed 37 (0-3 MISS), British K+W 48.5 (3-12 MISS), per man 0.45
  (0.03-0.11 MISS), garrison breaks 0.00 (MISS), prisoners 3.0 (1-15 ok), PIAT range NaN (MISS),
  vehicles 0 (MISS), PIAT bombs 0 (MISS), German K+W 14.5 (3-20 ok). READINESS on: 0.00, NaN,
  3.25, 34.5, 52.0, 0.49, 0.00, 0.75 (MISS), NaN, 0, 0, 13.0 (ok): one band lost (prisoners).
  The first shot is the two sentries' at their posts, who are awake by the record; the record's
  sentries took the gliders for a crashed bomber (an identification by expectation), which no rule
  here makes.
- **Rorke's Drift 1879** (2 seeds, 900 s): frozen (docs/45 §4): opening range 195 m. Stated, off
  at f691106: post held 1.00 (ok), opening range 349 m (320-550 ok: moved since docs/45 by others'
  commits), check gap 72 m (30-60 MISS), first line time NaN (MISS), hospital 0 (MISS), no break 0
  (ok), Zulu recoil 0 (ok). All three on: 1.00 (ok), 298 m (MISS), NaN (MISS), NaN, 0, 0 (ok), Zulu
  rout 1.00 (0-0.3 MISS). Two seeds: noise not separated; IDENT_BY_FRONT lets volleys begin
  farther but the rush now breaks before the wall.
- **Merville** (merville-paths, the coordinator's fourth test): at f691106 nothing moves in either
  column (no paths, 0 s, no losses): the scenario needs commits after f691106; not measured. The
  flak post that kills a prone man at 80-90 m by 0.02 lux is detection, not identification: the
  1944 doctrine fires at a contact whose side is unknown (`Belief::hostiles` includes `None`), and
  no rule here changes what is detected. Missing: a sourced table of men lying still or crawling
  seen by night (docs/42 §30: not reached) and I6's challenge.

The switches stay off: no panel was run. Wanted before any goes on: `tools/panel run --rev CAND
--runs 4 --only-pack 1944,1916,1973` with READINESS and IDENT_BY_FRONT on against its parent.
Haukila's and Bénouville's "before" here is with hearing on, as HEAD has it (G5, docs/57 §5).
`VEHICLE_LOST_IN_OBSCURANT` (G5's verdict: on, docs/57 §4) was not switched by O3: no build was
left; it goes to the next senses agent.

### 10.6 Lines needed from other owners

- **I6 (infantry doctrine, `crates/doctrine/src/individual.rs`)**: the challenge (§10.2). In
  `Individual::assess`'s contact loop (`for c in b.hostiles(me.side)`), under a doctrine switch
  `IDENT_CHALLENGE` (off): a contact with `side == None` that is not firing (`t - c.last_fired >
  10`) is a target only within `challenge_m` (doctrine key, 27 m: FM 26-5 1940 par. 27j "about 30
  paces", A) and only after a challenge: the man at his post says `Command::Halt`-like shout
  (`Act::Say { Voice { shout: true } }`) once, and fires if after `challenge_wait_s` (doctrine
  key; the third "halt", FM 21-100 1941 par. 223b, A: ~5 s D) the contact still closes; beyond
  `challenge_m` he watches it (`plan.watch` toward it) and reports it to his leader. Unchanged
  when off. This is what keeps Bénouville's sentries from firing at shapes at 68 m.
- **K5 (scenario reader)**: `readiness` on `[[force]]`, `[[force.subunit]]`, `[[force.man]]`
  (landed by O3 in `crates/data/src/scenario.rs` and `crates/sim/src/scenario_data.rs`: four
  small hunks; please keep them, and mention the key in docs/11).
- **Measures (T)**: an event "turned out" (man, time) and a metric "share of a side acting at
  time t" would let a band read the surprise itself (Bénouville: the garrison not stood to when
  25 Pln reached the bridge); today only the first shot can be read.

## 11. Why surprise still did not happen: the sentry's side (agent O4, 2026-12-13)

O3's readiness (§10) moved almost nothing in the three night attacks it was built for, for three
reasons it named: the sentries are at their posts by the record and fire at once at whatever
they detect (the 1944 doctrine fires at a contact of unknown side); the attacker's own fire is
the alarm; and a still or prone man by night was found at whatever the general sight law gave.
O4 built the sentry's half, each rule behind its own switch, off, identical with it off; the
sources are docs/42 §30.3-§30.5. The attacker's half (an attack by surprise holds its fire) is
I8's and I9's (§11.7).

### 11.1 The challenge (`IDENT_CHALLENGE`, rb-doctrine; `IDENT_FRONT_NIGHT`, rb-senses)

- **Rule.** A man at a post (holding, defending, or with no task), before the fight (no fire at
  or near him noticed, no enemy shot heard, no enemy known for one), does not fire at a figure of
  unknown side that is not firing. Beyond `CHALLENGE_M` 27 m (FM 26-5 1940 par. 27j "about 30
  paces", A) he watches it; within it he challenges once ("Halt! Who is there?": a shout, his
  comrades in earshot hear it, rb-senses readiness takes it for a comrade's alarm) and fires only
  if the figure is still within 27 m `CHALLENGE_WAIT_S` 5 s later (the third "halt", FM 21-100
  1941 par. 223b, A; the seconds D). A contact known for the enemy is a target as before ("You
  do not need to challenge if you are certain you have recognized the enemy", FM 21-100). Men on
  an attack are not at a post: "all persons met should be considered unfriendly" (FM 21-75 1944
  par. 19k, A). Where: `Individual::assess`'s contact loop (the target is not chosen) and
  `acknowledge` (the shout). A challenge is remembered `CHALLENGE_FORGET_S` 120 s (D).
- **With the front rule.** O3's `IDENT_BY_FRONT` takes a figure in the enemy's cone, where none of
  one's own is believed, for the enemy; a sentry facing the landing zone at Bénouville, or the
  squad's line of approach in the drill, then "knows" every figure as the enemy and the challenge
  never comes. `IDENT_FRONT_NIGHT` (rb-senses, off): by night (the light on the man under 1) the
  front presumption holds only once the observer is in the fight (fire at or near him, or an
  enemy he knows); before it, at night "he cannot depend upon details" and objects are known "by
  silhouette or outline" (FM 21-75 1944 par. 14; *Japanese Night Combat* 1955 p. 105: A). By day
  the front rule is O3's.
- **With the light.** Without `IDENT_BY_LIGHT` a man's detail is read to 150 m whatever the
  light, so a figure at 65 m under the moon is known and the challenge does not arise: the
  challenge needs `IDENT_BY_LIGHT` (detail to ~19 m under a full moon).

### 11.2 What is not yet an alarm (`READINESS_ROUSE`, rb-senses `readiness`)

A man awake at rest who perceives what he cannot place (a figure of no known side, a movement
heard) is roused (`Readiness::Roused`: listening, not acting), not alarmed; the cue becomes the
alarm when it persists or comes again at least `ROUSE_REPEAT_S` 20 s (D, queued: no source gives
the interval) after the first; with nothing more he settles back after `ROUSE_WINDOW_S` 120 s:
"On hearing a suspicious sound a sentry should become doubly alert, but he usually waits for a
repetition of the sound before taking action. If nothing recurs inside of one or two minutes his
attention is relaxed" (Armstrong 1941 p. 149, B/C). A known enemy, a shot, rounds at him or a
comrade's alarm turn him out at once, as before. A sentry at his post is governed by the
challenge (§11.1). Unit test `readiness::an_unplaced_cue_rouses_and_only_its_repetition_alarms`.

### 11.3 Still and prone men by night (`NIGHT_EDGE_POSTURE`, rb-senses)

The sourced table (docs/42 §30.3, the Japanese Infantry School's trials, full moon, single
soldier): standing 115-190 m, kneeling 69-128 m, **prone 41-79 m**; in motion 5-17 % farther. The
person law's night edge (nothing found beyond MAX_VISUAL_RANGE x light: 150 m under a full moon)
agreed for a standing man and was the same for a prone one. The correction: the edge scales with
the critical dimension the man shows, the root of his frontal area (the model's own 0.15 and 0.75
m², the measure `size_response` already reads; Johnson 1958, B, as O2's vehicle edge
`optics::night_edge_m`): prone 0.45 of standing (table 0.36-0.42), kneeling 0.82 (table
0.60-0.67: 20 % long). Under a full moon a prone man is not found beyond 67 m, under Merville's
overcast moon (light 0.076) beyond 41 m. No new number; nothing changes by day (light 1: no edge),
for a standing man, or for a friend (the friend pass is unchanged). Unit test
`the_night_edge_scales_with_the_man_shown`.

### 11.4 `VEHICLE_LOST_IN_OBSCURANT` on by default

On, from G5's measure on one binary (docs/57 §5: 16 of 28 bands either way; La Fière's first
round 155 -> 113 m and the Valley's nearest perforation 601 -> 283 m toward their bands;
Singling's mediums lost 2.25 -> 3.50 away, inside its band).

### 11.5 Measured (O4)

One binary for the columns (candidate `3d35a44`: the code of §11.1-§11.3 with every new switch
off, on a05f8f5), packs staged from it with switches set in the staged `[params]` only
(G5's `stage.py`); `ROUSE_WINDOW_S` 120 s set in the staged pack where READINESS_ROUSE is on.
Columns: **base** (as HEAD), **O3** (READINESS, IDENT_BY_LIGHT, IDENT_BY_FRONT), **mine**
(READINESS, IDENT_BY_LIGHT, IDENT_CHALLENGE, READINESS_ROUSE, IDENT_FRONT_NIGHT,
NIGHT_EDGE_POSTURE, VEHICLE_LOST_IN_OBSCURANT: everything but the front rule), **all** (O3's three
and mine). Held out: no band, scenario or number was touched after a run.

- **Identity** (fingerprint state, seed 1, 300 s): O3's 16 scenarios against ed4fcae's binary 13
  of 16 identical (rbq 7946; maida-1806, ridge-open and little-round-top-1863 differ by N4's pack
  data of 46c5637, which ed4fcae lacks); against the true parent's binary 6 of 6 identical (rbq
  8258: those three, quatre-bras-1815-69th, thyrea, lanzerath). Tests rb-core, rb-senses,
  rb-doctrine pass (rbq 7926).
- **The vehicle switch on** (B against A, the same code but the default; rbq 8008): 11 of 18
  identical (raid-1916, lanzerath, drill-dawn-patrol, maida, hedgerow, omaha, bocage, quatre-bras,
  ridge-open, thyrea, little-round-top); the 7 with clouds, dust or the storm differ (singling,
  brécourt, la-fière, valley-of-tears, 73 Easting, kommerscheidt, drill-tank-dust), as O2's job 6914.

**drill-surprise-night (1940, 4 runs)**, the first test (its band "time to the first shot
120-600 s" assumed a challenge):

| band | base | O3 | mine | all |
|---|---|---|---|---|
| range of the section's first shot, m [0, 150] | 130 ok | 125 ok | 130 ok | 130 ok |
| s to the section's first shot [120, 600] | 85 MISS | 87 MISS | 95 MISS | 95 MISS |

The challenge holds the sentries; the first shot is the attackers'. Seed 1 traced (mine): the
Finnish squad leader shouts "Enemy!" at 1:28 on seeing the standing sentries at the moonlit edge
(~130 m), "Advance" at 1:32, and the squad's fire pins the sentries at 1:38; the sentries answer
fire that is now at them (in the fight: no challenge). The band misses because the attack does
not hold its fire (§11.7), not because the sentries fire.

**drill-open-ground-1879 (4 runs)**, opening range [320, 550] m: base 149 MISS, O3 549 ok, mine
149 MISS, all 549 ok (by day the new rules do nothing; the front rule is O3's).

**Haukila 1940 (4 runs, 3,600 s)**: every column the same within noise: road taken 0.00 (0.6-1
MISS), Finnish losses 0.37 / 0.33 / 0.34 / 0.34 (0-0.1 MISS), time NaN (MISS), guns 0 (ok), first
Soviet shot 139 / 148 / 148 / 148 m (0-150 ok). The Finnish support by fire opens at 3 s: the
alarm is the attacker's.

**Bénouville 1944 (4 runs)**:

| band | base | O3 | mine | all |
|---|---|---|---|---|
| bridge held [0.7, 1] | 0.00 MISS | 0.00 MISS | 0.00 MISS | 0.00 MISS |
| s to the west end held [300, 900] | 1809 MISS | NaN MISS | NaN MISS | NaN MISS |
| **s to the first German shot or flare [10, 120]** | 3.25 MISS | 3.25 MISS | **24.62 ok** | **24.62 ok** |
| British killed [0, 3] | 37.0 | 23.5 | 25.25 | 23.5 (MISS all) |
| British K+W [3, 12] | 48.5 | 34.5 | 34.75 | 33.0 (MISS all) |
| K+W per man [0.03, 0.11] | 0.45 | 0.32 | 0.32 | 0.31 (MISS all) |
| leaders hit in 900 s [2, 4] | 0.25 | 0.25 | 0.50 | 0.50 (MISS all) |
| 25 Pln reaches its objective, officer fallen [0.8, 1] | 0.00 MISS | 0.00 MISS | **1.00 ok** | **1.00 ok** |
| 24 Pln / 14 Pln the same | 0.00 / NaN | NaN / 0.00 | NaN / 0.00 | NaN / 0.00 (MISS all) |
| garrison breaks [0.6, 1] | 0 MISS | 0 MISS | 0 MISS | 0 MISS |
| prisoners [1, 15] | 3.0 ok | 0.50 MISS | 0.75 MISS | 0.75 MISS |
| PIAT range, vehicles, bombs | NaN, 0, NaN (MISS all) | | | |
| German K+W [3, 20] | 14.5 ok | 13.0 ok | 12.25 ok | 12.25 ok |
| bands met | 2 of 16 | 1 | 3 | 3 |

Seed 1 traced (all): no German fires at a figure for 22 s; a sentry throws a grenade at 22.5 s at
men he now knows (inside the 19 m of detail by moonlight) and shoots 25 Pln's officer at 3 m at
27.5 s, the record's Brotheridge. The bridge is still not taken: the assault's own faults
(I8's traces: sections rushing in place) are not the senses'.

**Merville paths (8 runs, 10,800 s)**: 1 of 3 in every column (no path in 3 h: the parties never
come within any sentry's sight). Seed 1 carried on to 14,000 s without fidelity switching: base:
the flak post's first shot at 12,009 s (the prone prodder at ~90 m, docs/56 §5.3); mine: no shot
by 14,000 s; NIGHT_EDGE_POSTURE alone: none (a prone man is not found beyond 41 m at light
0.076); IDENT_CHALLENGE with IDENT_BY_LIGHT alone: none (found, not fired on beyond 27 m).

**Rorke's Drift**: not run (day: the night rules are inert by construction, and the close-order
doctrine does not pass through `Individual::assess`).

**The panel** (1944, 1916, 1973; 4 runs; B = the landed code with every surprise switch off,
`21aa174`, against C = the same with READINESS, IDENT_BY_LIGHT, IDENT_BY_FRONT, IDENT_CHALLENGE,
READINESS_ROUSE, IDENT_FRONT_NIGHT and NIGHT_EDGE_POSTURE on in the compiled defaults, `51c8b4f`;
started 21:31 UTC, ~57 CPU-minutes a side; files ~/.cache/rb-agents/O4/panel-off-B.json,
panel-on-C.json; the Valley of Tears ran apart as one-seed one-core jobs, seeds 1-4, at the
coordinator's word): **bands met 27 -> 29 of 46 without the Valley (held-out 9 -> 10 of 18,
fitted 18 -> 19 of 28); the Valley 4 of 6 either way** (holds 1.00, Israeli tanks out 8.5 -> 7.75,
Syrian 24.5 -> 25.75, exchange 3.1 -> 3.7; both perforation ranges miss either way). Moves:
La Fière's first round on a tank 113 -> 42 m (MISS -> ok), Omaha's platoon losses 6.5 -> 6.0 (MISS
-> ok); away from the bands or toward their edges: Kommerscheidt's median range through German
armour 277 -> 39 m (MISS both), Singling's US mediums lost 3.25 -> 5.25 (MISS both) and Germans who
gave up 13.25 -> 5.75 (ok, at the edge), Lanzerath's US frontal losses 3.0 -> 2.25 (MISS both).
**Attributed** by single switches (one-core seeds 1-4, staged 1944 pack on B): the day moves are
O3's identification rules, not the challenge: with IDENT_BY_LIGHT and IDENT_BY_FRONT alone
La Fière 43 m (ok), Singling mediums 5.25 and surrenders 5.75, Kommerscheidt 240 m (ok); with
IDENT_CHALLENGE alone La Fière 102 m, Singling mediums 2.50 and surrenders 17.75, Kommerscheidt
183 m (at the band's edge). The night edge alone (NIGHT_EDGE_POSTURE, 1916 staged): raid-1916
"back out" 0.70 -> 0.40 over 20 seeds (ok -> MISS, ~2 sd), prisoners 8.05 -> 9.25, raiders lost
0.41 -> 0.39; Flers (4 seeds) KOYLI bombers lost 17.0 -> 15.0 (MISS -> ok, at the edge). Not traced.

### 11.6 What is on by default, and why

- `VEHICLE_LOST_IN_OBSCURANT`: **on** (G5's panel; landed in bec76b6).
- `IDENT_CHALLENGE`, `IDENT_FRONT_NIGHT`, `READINESS_ROUSE`: **off**. They act only before the
  fight; they moved the first German shot at Bénouville into its band (3 -> 25 s) and 25 Pln's
  band with it, and kept the Merville prodder alive, but drill-surprise-night and Haukila stay
  where they were because the attacker fires first, and no panel was run with them alone. On
  only with READINESS and IDENT_BY_LIGHT (without the light rule a man's detail is read to 150 m
  by night and nobody is unknown at 65 m); with IDENT_BY_FRONT only together with
  IDENT_FRONT_NIGHT.
- `NIGHT_EDGE_POSTURE`: **off**: sourced and day-inert, but the 1916 raid loses its "back out"
  band over 20 seeds and the cause is not traced.
- O3's three: off (O3's call stands; the panel above shows IDENT_BY_LIGHT with IDENT_BY_FRONT
  move the day tank battles, two toward and two away).

### 11.7 What surprise needs from the attack and the fire order (I8, I9)

The sentry's side now holds its fire at what it cannot name. In every test the surprise is then
spent by the attacker's own fire: Haukila's support by fire opens at 3 s; the drill's squad
opens on the standing sentries at ~130 m the moment its leader sees them. Wanted, under the
attack's own switch: **a surprise attack holds its fire until it is discovered** (fire at it, a
challenge heard, a flare) **or until the assault position** (the rush distance, I8's RUSH_M 91 m),
and its support by fire opens on a signal or on discovery, not at H-hour (the night-attack
chapters of FM 7-10 1944 and FM 21-75 1944 are where to look; O4 did not read them for this:
its owner should source the rule). FM 21-100 1941 par. 233 already says a patrol fires "only in
self defense or to give the alarm" (docs/42 §30.4). The order's `trigger` (rb-core `Trigger`) can carry it: the
support-by-fire task's trigger "on discovery" (the first enemy shot, or the challenge heard by any
man of the attacking unit). The sentry's challenge is a shout (`Command::Halt` to the figure),
heard by the attacker as a foe voice: that is the discovery event.

### 11.8 What remains

1. The raid's lost band under NIGHT_EDGE_POSTURE: trace seed pairs (raiders lying prone in the
   wire unseen longer: does the raid then stay too long?).
2. Kneeling is 20 % long against the table (0.82 against 0.60-0.67): a posture-specific critical
   dimension (the kneeling man's silhouette, not his frontal area) if the table is to be met.
3. A man at rest who is roused does nothing but listen; the record's NCO goes to look. A roused
   sentry's report to his commander (FM 21-100 par. 223b: "call your commander") is the next rule.
4. The 1944 doctrine's grenade (`throw` targets) and the pinned man's return fire read
   `Belief::hostiles` directly: they do not pass the challenge (a figure within throwing range is
   inside 27 m anyway; noted, not changed).
5. Time from alarm to a manned post: no source (docs/42 §30.5).

## 12. Repeated gunfire and attention

**Default.** Sound energy determines what gets through. Background noise,
overlapping impulses and temporary changes in hearing can make a second sound
harder to pick out. Multiple shots by the same shooter in a listening pass can
already yield one directional cue. That grouping ends with the pass. The default
listener does not learn that a recurring noise has become familiar.

**Why try a second model?** A response to a repeated stimulus can diminish and
recover after a break. The effect can be specific to the stimulus.
[Rankin et al.](https://pmc.ncbi.nlm.nih.gov/articles/PMC2754195/) distinguish
habituation from sensory adaptation and fatigue. A [human study of auditory
distraction](https://pubmed.ncbi.nlm.nih.gov/22231726/) also found
variation between individuals. Neither study supplies field estimates for these
scenarios. In particular, important gunfire can remain important through hundreds
of repetitions.

**Experiment.** Use **Try habituation** in Belief or Details, or add
`--variant auditory_habituation` to a run. The switch affects simulated attention.
It does not change speaker volume. The Belief inspector shows the latest such
impression for ten seconds without giving it a map position. This display time
has no effect on the listener's decisions. The rules in
[habituation.rs](../crates/senses/src/habituation.rs) are Grade D assumptions.

1. Apply the usual propagation, masking, detection, direction and recognition
   calculations. Keep the signal available for the independent near-miss pass.
2. Protect a recognised enemy, an existing tracked source, a watched sector,
   a recognised light or general-purpose machine gun and fire estimated within
   `HEARD_FIRE_NEAR_M` (normally 200 m). A nearby source misjudged as distant
   can still be mistaken. Use only what this listener perceived.
3. Remember up to eight recurring patterns per listener. Match the apparent class
   and side, a bearing within 22.5° of the first estimate and perceived range
   within a factor of 1.8. No shooter ID crosses listening passes in this memory.
   Several noises in one volley count as a single exposure to that pattern.
4. After three previous passes and at least 1.5 s since first exposure, familiar
   reports can contribute a single general fire cue with no new location. It
   still counts for readiness. A 3 s gap or a 6 dB rise in signal relative to
   noise starts a fresh pattern. Even a steady pattern gets an individual
   assessment at least every 3 s when heard continuously. A different direction
   can attract attention immediately.
5. Leave speech, footsteps, alarms, vehicles, explosions and near misses on
   their own paths. The listener can still have trouble hearing a voice over
   the same noise. There is no automatic fade of all ambient sound.

**How to judge it.** Keep the scenario and seed fixed. Compare the listener's
first changed estimate, subsequent choice and downstream effects. Inspect a new
sound hidden in an old pattern as well as a genuine repetition.
`rb run --profile` reports audible and background counts. One count is one
listener's detected shot report in a listening pass, after grouping by shooter.
Many listeners can hear one shot. Once decisions diverge the two runs may
produce different numbers of shots. See the [paired runs and performance
budget](69-real-time-design.md#repeated-sound).

## 13. Shared attention

Try [Lanzerath at 0:40.2](http://127.0.0.1:8765/?scene=lanzerath&seed=7&sel=0&belief=1&camera=aerial&t=40.2&play=0&attention=shared).
The platoon leader takes in a contact report at 0:39.5. At 0:40 he hears
distant firing without getting a bearing. His warning about incoming fire
at 0:35 remains. These are separate observations. **Shared attention** reruns
this seed with the setting toggled. Both runs open on the same person.

Enable the experiment with `--variant shared_attention`. It works
independently of [repetition](#12-repeated-gunfire-and-attention).
The default leaves both off.

### How a person chooses a focus

The [kernel](../crates/sim/src/kernel/attention.rs) makes one choice after
a person decides. It uses that person's percepts, vehicle marks, understood
receipts and active order. There is no lookup of a real shooter, original
message or hidden vehicle. A commitment first affects *subsequent* listening
and search. A newly seen person cannot change the chance of seeing a vehicle
on that same pass.

- A noticed hit, incoming object, close blast or near miss breaks the
  commitment. The ordinary reactions have already had their turn.
- A clear, substantive message addressed to the person or their unit
  takes precedence. This includes a new order or a report about contacts,
  armour, a formation, a sighting or a place. An acknowledgement, a shouted
  drill command, a code, an overheard conversation or a garbled receipt
  doesn't claim this slot. Delivery, readiness and order adoption keep
  their existing rules. The separate internal crew warning path is outside
  this experiment.
- Changing the active order can take the slot once. Starting with a task,
  resuming it after a pause or switching while taking in a message doesn't
  charge a second interval.
- Otherwise a new sight or localisable sound can draw attention for 0.75 s,
  with 0.5 s of recovery before another incidental cue. A newly seen person
  firing has priority over a single uncertain report. When the evidence
  ties within a channel, prefer the closer estimate, then sector number.
  No extra random draw is needed.

Three histories cover sights, firing sounds and movement sounds. Each holds
only the last observation time for 16 directions. Sound also refreshes the
neighbouring sectors, two on either side when the bearing error exceeds
22.5°. This prevents noise around a sector boundary from continually
recapturing attention. Four seconds without evidence makes a sector fresh
again. The time is updated even for cues that lose the contest. Footsteps
can stand out inside an established pattern of firing. This memory is
separate from the eight recurring patterns of §12.

### What gets less time

| Current focus | Effect |
|---|---|
| Sight or sound | Bias unassigned visual search toward the estimated sector. At full overlap the multiplier ranges from 0.65 opposite the cue to 1.35 along it. The mean around a full circle stays one. |
| Processing a message or changing tasks | For 1.25 s, reduce the free search rate by 40%. The prior still allocates what remains. |
| Sight, message or task | Distant, faint, unrecognised gunfire may remain unplaced. While watching a sector, sounds within 45° of it keep their bearing. |
| Any active commitment | A squad leader may wait briefly before sending a fresh position-reached, task-complete or casualty-count report. Urgent reports can pass it in the queue. |

[Search](../crates/core/src/belief/attention.rs) integrates only the fraction
of the previous observation interval actually occupied. A directional cue
replaces the corresponding share of the briefing bias. This changes the
search for new people and vehicles. Explicit watches, the additive near-field
response, established tracks, ports, recognition and group observers
representing several pairs of eyes retain their old rules. A focus does
not turn the body or aim a weapon.

[Hearing](../crates/senses/src/habituation.rs) still computes detection,
masking and recognition. After any habituation decision, the shared
attention rule can withhold a fresh bearing only below 10 dB signal to
noise, the existing low-precision region. It protects tracked sources,
recognised sides and weapon classes, the assigned watch, and fire judged
within `HEARD_FIRE_NEAR_M`. An unplaced report has its listening time and
the cause of distraction. It conveys no position, identity, side or count.
It can still wake the listener. A separate near miss keeps its own bearing.

The [report queue](../crates/doctrine/src/squad.rs) applies the attention
delay only at an otherwise possible speaking opportunity and only during
the first second after preparation. A refusal does not restart the delay.
Actual transmission still needs a free speaker and a reachable superior.
No controller step, delivery, acknowledgement or warning is suppressed
by this gate.

### Evidence and limits

[Dual-task research](https://pubmed.ncbi.nlm.nih.gov/7972591/) points to
interference when choosing actions. [Molloy and colleagues](https://pubmed.ncbi.nlm.nih.gov/26658858/)
found reduced sensitivity to incidental tones under high visual load.
[Wickens](https://pubmed.ncbi.nlm.nih.gov/18689052/) describes multiple
resources with different kinds of interference. The durations, priorities,
angle widths, search effects and translation to battlefield sounds here
are **grade D modelling assumptions**. Laboratory results do not establish
those values. This pilot leaves much perception and action in parallel
and puts a limit on deliberate orientation. It does not simulate individual
eye movements, comprehension word by word or lasting auditory injury.

[Paired results, performance and reproduction](69-real-time-design.md#shared-attention)
separate a change in behaviour from evidence for its historical accuracy.
