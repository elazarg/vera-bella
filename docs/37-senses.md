# 37. The senses as physics: a man moving heard, the other side's voices, light under a canopy, keeping touch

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
queued at the time of writing. rb-senses tests: 56 pass.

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
