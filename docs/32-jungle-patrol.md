# 32. A jungle patrol at night: who knows where the rest of the patrol is?

Status: WIP, 2026-12-11 (expansion run, agent E6; docs/27). The held-out test of docs/26's
last row: "Pacific jungle, WWII: foot patrol, light machine-gun group, signaller and stretcher
bearers. When vegetation separates people by only a short distance, who actually knows where the
rest of the patrol is?" Built from data only: no doctrine, senses or kernel code was changed.

Pack `1943-pacific` (`data/eras/1943-pacific/`), scenarios `jungle-patrol-day`,
`jungle-patrol-dusk` and `jungle-patrol-night` (status wip). The pack is not yet in the
built-in list (two shared files, §5), so run it from its directory:

```
RB_WIP=1 tools/rbq run -q -- check-pack data/eras/1943-pacific
tools/rbq run -q -- run --pack data/eras/1943-pacific --scenario jungle-patrol-night --seed 1 --log
tools/rbq run -q -- friend-track --pack data/eras/1943-pacific --scenario jungle-patrol-day --seed 1 --every 30
```

`rb friend-track` (`crates/harness/src/cmd/friend_track.rs`) is in the command table (0cffc02).

## 1. The kind of action

A US Army patrol in single file on a trail through primary jungle meets a small Japanese party
lying beside the trail: the patrols toward Munda, New Georgia (43rd and 37th Divisions, July
1943), and the Guadalcanal patrols of autumn 1942, whose first-hand notes are the main source.
Not a reconstruction of one action. Authored ground: a level map 160 x 420 m, primary
rainforest everywhere, a 3 m track winding 12 m either side of its line.

## 2. Claims table

| # | Claim | Source | Status | Sets |
|---|---|---|---|---|
| 1 | Most targets in the jungle fights lay under 50 yd | [Miller] ch. XIII (verified, 2026-12-11) | attested | the vegetation's extinction (with 3) |
| 2 | Troops not fixed on their neighbours by daylight "were apt to fire on each other during the night"; men fired at the sounds of birds, land crabs, branches | [Miller] ch. XIII (verified) | attested | the measure of friendly fire (§4); no setting |
| 3 | Sight in primary jungle by day 5-20 m | the brief; [Bergerud] (not re-read); FM 90-5's "about 50 m" is jungle in general, later | inferred | extinction 0.26 /m = 2 % transmittance at 15 m |
| 4 | At night under the canopy men move by touch and sound, an arm's length to a few metres apart | FM 21-75 (1944) night patrols; [Bergerud] (not re-read) | inferred | night light 0.003 (a standing man seen to ~4 m); interval 2 m at night |
| 5 | Daylight on the rainforest floor is 1-2 % of open sun, still bright to the adapted eye | Chazdon & Fetcher 1984, J Ecol 72:553 (from memory, grade B for the fraction) | inferred | `light = "day"` by day |
| 6 | Japanese reconnaissance parties small (5-10), day patrols 6-10, ~5 yd apart | [IB-Oct43], [TTT26] (secondary transcriptions) | attested (secondary) | the party of 6; the 5 m day interval |
| 7 | The Japanese 6.5 mm rifle's bolt is not heard beyond ~15 ft in the jungle | [IB-Oct43] (secondary) | attested (secondary) | nothing: the model has no sound of a man's movement or handling (§6) |
| 8 | On the trails troops marched at about 1 mile an hour; off them "a mile or two a day" | [Miller] ch. XIII (verified) | attested | going: brush 0.6, ground 0.8 off the track; the track kind `track` |
| 9 | Type 38 rifle, Type 96 LMG, Type 97 grenade figures | TM-E 30-480 as commonly quoted (not verified on the page) | inferred | weapons.toml |
| 10 | Pacific aid men and litter bearers went armed | [Bergerud] (not re-read), common in memoirs | inferred | the two bearers carry carbines |
| 11 | Ambient noise: the jungle 45 dB by day, 55 dB at night | estimate | authored | `ambient_db` |
| 12 | The patrol: point of two scouts, leader, signaller with SCR-536, squad leader, BAR group of 3, riflemen, two stretcher bearers, assistant leader at the tail (16) | [Miller]: patrols usually of reinforced platoon strength (larger); the composition is the brief's | authored | the written-out patrol |

## 3. Claim record (docs/18 §7)

Frozen before the first run (this commit):

- **Expected by day:** the point or the scouts see the ambush party first, at 5-15 m; the
  patrol leader, 2 places behind, knows within seconds (sight or the first shots); every man
  holds a fresh belief about the 2-4 men next to him and stale ones about the rest; the patrol
  stays one body until contact.
- **Expected at night:** the ambush party, lying still, sees the point first only when it is
  within ~4 m; the first knowledge on either side is by sound (shots); beliefs about men more
  than ~20 m off age from the start (only FRIEND_HEAR_M, 20 m, keeps them fresh); after contact
  the patrol splits into those near the shots and the rest, and friendly fire is possible.
- **What the model is expected NOT to do** (read from the code before running, §6): no man hears
  another move except a friend within 20 m (flat, whatever the noise and pace); no enemy is
  heard moving at all; no-one slows down in the dark; the stretcher bearers act as medics
  (go to a wounded man within 80 m) but carry no one; the signaller's radio is used only if a
  leader sends by it.

**First result** (commit 05b9b9e's data, seeds 1-4, `rb batch --runs 4` and `rb friend-track`
on a scratch build with the pack embedded; §4.1). **What changed after** (§4.2): (1) three
Japanese doctrine keys without a source removed (docs/27 §1.3); (2) the patrol leader written
first, because the first man written leads a written-out unit (rb-core `World::unit_leader`): in
the first result the point (a scout) was the patrol's leader and the lieutenant kept station on
him. Both are corrections of the description; no number was moved.

## 4. Results

Measures (`rb friend-track --every 30`, per man of the patrol at each clock time): **fresh**,
the comrades of whom he holds a mark under 30 s old (of 15); **err**, the mean distance between
where he believes each comrade is and where that comrade is (every mark, however old);
**fresh-err** the same over fresh marks; **groups**, the patrol's men chained within 20 m;
**length**, the patrol's extent along the track. First knowledge of the enemy per man and by
which sense; the patrol leader's delay after the first man.

### 4.1 First result (frozen data, 4 seeds)

| | day | night |
|---|---|---|
| outcome | Japanese broken 2/4, time limit 2/4 | time limit 4/4: **no contact at all** |
| first shot | 340-358 s, at 11-15 m (median 14) | none: the patrol's head walked past the six men lying 5-9 m off the track |
| losses US / Japanese (median) | 3 / 4 | 0 / 0 |
| fratricide hits | 0 | 0 |
| patrol groups (chain 20 m) at 3 min | [12, 4]: the point, the lieutenant, the signaller and one more 100 m ahead, 12 left near the start | [11, 5] |
| length at 5 min | 240 m (75 m at the start) | 212 m (30 m at the start) |
| fresh marks per man at 3 min | 5.0 of 15 | 5.7 of 15 |
| mean error of all marks at 3 / 5 / 10 min | 24 / 36 / 48 m | 24 / 39 / 74 m |
| error of fresh marks | 0.1-0.7 m | 0.2-0.6 m |
| first to know of the enemy | the point or second scout by sight at 13-18 m (3 seeds); the lieutenant by the shots (1) | nobody, ever |
| patrol leader's delay | 0, 0, 11.5, 29.5 s; by the sound of the shots, never by a report | — |

Read: (a) by day the patrol split in the first 30 s, not because of the jungle but because the
men keep station on the unit's leader (the point, written first) and those 20 m or more behind
him lost him at once (15 m sight, 20 m hearing) and stood still where they last knew him to be:
a mechanism of the model, made visible by the short sight lines. (b) A mark is either fresh and
exact (0.1-0.7 m) or stale and growing with the distance walked; nothing between (no estimate
of where a comrade has gone since, no heard bearing). (c) At night the two parties never
perceive each other: neither sight (4 m) nor any sound (§6.1) reaches across the 5-9 m.

### 4.2 The result now (patrol leader written first; 4 seeds, day / dusk / night, same seeds)

| | day | dusk (day to night in 15 min) | night |
|---|---|---|---|
| outcome | Japanese broken 2/4, time limit 2/4 | Japanese broken 1/4, time limit 3/4 | time limit 4/4, no contact |
| first shot | 332-341 s (median 338) | 338-356 s (median 344) | none |
| opening range | 12-20 m (median 18) | 5-8 m (median 8) | — |
| US / Japanese incapacitated (median) | 3 / 4 | 3 / 3 | 0 / 0 |
| fratricide hits | 0 | 0 | 0 |
| groups at 1 / 3 / 5 min (largest, count) | 12 of 2 / 12 of 2 / 12 of 2.8 | the same as day (identical runs until the light differs) | 12 of 1.8 / 11 of 2 / 11 of 3 |
| patrol length at 0 / 3 / 5 / 10 min | 75 / 174 / 240 / 142 m | 75 / 174 / 240 / 304 m | 30 / 151 / 220 / 377 m |
| fresh marks per man (of 15) at 0 / 1 / 3 / 5 min | 15 / 4.8 / 4.6 / 4.5 | 15 / 4.8 / 4.6 / 4.5 | 15 / 5.6 / 4.6 / 4.4 |
| mean error of all marks at 1 / 3 / 5 / 10 min | 9 / 22 / 35 / 44 m | 9 / 22 / 35 / 54 m | 12 / 26 / 41 / 73 m |
| error of fresh marks | 0.0-0.4 m | 0.0-0.4 m | 0.1-1.0 m |
| first to know of the enemy | the second scout by sight at 10-20 m (3 seeds); the lieutenant by the shots at 25 m (1) | the second scout by sight at 5-8 m (3); the signaller by the shots (1) | nobody |
| the lieutenant knew after the first man | 0, 32, 44, 58 s; by his own eyes when he came up (3), by the shots (1); never by a report or the scout's shout | 8, 50, 59 s, never (1) | — |
| men who never knew of the enemy | 0-1 | 0-2 (the lieutenant once) | 16 of 16 |

Day against night, same seeds: by day a man holds fresh marks of 4.5 comrades of 15 after the
first minute, at night 4.4-5.6: the same, because both are set by the 20 m earshot
(`FRIEND_HEAR_M`), not by sight (15 m by day, 4 m at night): the number of comrades within 20 m.
The error of the stale marks grows with the distance walked, faster at night (73 against 44 m at
10 min) only because the head walked on unopposed. The patrol does not stay one body in either:
it splits in the first minute into the head (lieutenant, scouts, signaller; 4-5 men) and the
rest, who stop where they last knew the leader to be. The patrol loses its body, not its tail.

### 4.3 Tried and not kept: the patrol in parts

Written as a headquarters (lieutenant, signaller) with the point, the main body and the rear as
sub-units each holding the patrol's order (`commands = false`; FM 21-75's patrol formation), the
parts walked to the destination each at its own pace: the headquarters got ~100 m ahead of the
point and met the enemy first (seeds 1-4: contact at 206-215 s; the lieutenant saw the enemy
at 10 m first or within 3 s in 3 of 4, and never in 1), and the patrol broke into 4-5 groups by 3 minutes (fresh marks 2.7 of 15,
mean error 56 m at 3 min). No description in the data keeps the parts in touch: the same missing
mechanism (§6.8). The single unit is kept (generator: `PARTS=1` writes the parted version).

### 4.4 Roles: stretcher bearers and signaller

Over 4 day seeds (`rb trace`): the two bearers (`Medic`) never went to a wounded man: every
casualty was with the head, 100-250 m ahead and beyond the medic's 80 m, and unknown to them;
the wounded were given buddy aid by the riflemen next to them (9-30 "buddy aid" steps a run).
The signaller sent nothing and the radio carried no message in any run: he is a rifleman who
kept near the lieutenant. Neither role did anything a rifleman would not (§6.6).

## 5. Diary of cost (wall clock, 2026-12-11)

| step | time | notes |
|---|---|---|
| reading the docs and the code that decides the question (friend pass, `FriendMark`, vegetation optics and going, roles, medic) | 15:32-15:42, 10 min | most of §6 was visible here, before any run |
| sources | 3 min of searching, 1 page read | thin: Miller ch. XIII verified; the Intelligence Bulletin and TTT 26 through transcriptions; TM-E 30-480 and Bergerud not re-read (grades say so) |
| the pack (8 files) | 5 min | one error: a defaults table copied twice. **Copied, not stated as a difference:** 4 US weapons and the field defaults (`[defaults.weapon]`, `.frag`, `.smoke`), the US doctrine's top-level keys and 7 weapon-class tables (~130 lines), the role table and the load tables (133 lines), the three physique tables; the Japanese army record needed a smoke grenade it never throws (placeholder `M8 HC`) |
| the scenarios | 2 min | written from one generator (`data/eras/1943-pacific/gen_scenarios.py`): the format has no variants, so day, dusk and night are three files differing in 3-6 lines |
| claim record frozen, commit | 2 min of work, then ~10 min in the queue | |
| first runs | seed 1 at 15:43 (`--pack`), 4 seeds at ~16:35 | `--pack` jobs cannot go to the remote pool and waited 15-20 min for a local core; registering the pack needs two shared files (`crates/harness/src/packs.rs` and `crates/data/src/lib.rs` `BUILTIN`), both holding other agents' uncommitted lines, so the 4-seed runs used scratch commits (not on any branch) with the pack embedded |
| the measuring tool `rb friend-track` | ~15 min | none existed: beliefs about friends were reachable only one man at a time (`rb probe`); a first version missed knowledge from heard shots (contacts with no man behind them) |
| the description fixed twice, the parted patrol tried | 16:40-17:00 | each cycle ~10-15 min of queue for seconds of simulation |
| write-up | ~20 min | |

The runs themselves cost nothing (0.1-0.3 s a run, 18 MB). The cost of standing up a theatre
was the copying (avoidable with pack inheritance, docs/28 §8) and the queue.

## 6. What the model cannot express (missing general mechanisms)

Read from the code before the first run (rb-senses `lib.rs` friend pass, `params.rs`,
`integrate.rs`; rb-core `Percept`) and confirmed by the runs (§4). Each is general: it is what
any soldier anywhere perceives or does, and each names two other encounters that need it.

1. **The sound of a man moving (friend or foe).** Today a comrade within `FRIEND_HEAR_M` (20 m,
   rb-senses `params.rs`) is "heard" whatever the noise, his pace or the ground, and beyond it
   must be seen; an enemy man is never heard at all (rb-core `Percept` has `HeardShot` and
   `HeardPlatform`, no heard man). Wanted: a source level per man from his pace and posture
   (walking, crawling, still) and the going he is in (brush, a track, wet ground; `Going.brush`
   is already in the terrain), handling noise (a bolt, kit), spreading loss plus an excess
   attenuation in vegetation, masked by `ambient_db` and the din (the machinery of `HeardShot`
   and of voice reception already does the masking); heard, a friend's mark is refreshed with a
   bearing error, an enemy becomes a `heard_only` contact with an error. `FRIEND_HEAR_M` becomes
   the result in battle noise, not a constant. Where: rb-senses (a heard-person pass beside the
   friend pass, `lib.rs` ~1145; params), rb-core `Percept::HeardMove`, `integrate.rs`. Sources:
   [IB-Oct43] "bolt noise ... not heard more than 15 feet away"; FM 21-75 (1944) and Dawkins
   (1916) on night listening. Who else needs it: the 1944 `drill-dawn-patrol` (a listening post
   that today can only see), the 1916 raid (listening posts in no man's land), the 1863 vedette
   at night, any night defence.
2. **Light under a canopy.** The world has one light level; vegetation only hides along the
   sight line. Under a closed canopy the light on the floor is a few per cent of the open, which
   matters little by day (the adapted eye) and decides everything at dusk and at night. Wanted:
   the light at the target's (and the observer's) cell scaled by the canopy cover above it (a
   cell's `height_m` over ~5 m with extinction), with the eye's adaptation (a log response, as
   `light_change` already treats twilight). Where: rb-senses `lit_ranges` taking a per-cell
   factor; rb-core terrain (a canopy flag or fraction per vegetation entry). Here the whole map is
   under canopy, so the scenario sets the light to the light under it (0.003, §2 claim 4).
   Who else: Kommerscheidt and the Hürtgen woods at dusk, Hougoumont's wood, any forest edge at
   night (a man in the open seen from the dark wood, not the reverse).
3. **Pace and interval in the dark.** Men walk at the same speed and keep the same interval in
   a moonless jungle as by day. Wanted: walking speed falling with light and going (a man feeling
   his way), and a file closing up so that each man keeps the man ahead in sight or touch (the
   interval a function of the distance at which the next man is still perceived). Where:
   rb-sim kernel movement (speed by light) and rb-doctrine formation keeping (`individual.rs`,
   interval). Here the night interval is set to 2 m in the data instead (claim 4). Who else: the
   1916 raid crossing no man's land, the dawn patrol, Napoleonic and 1863 night marches.
4. **The enemy's voice.** A voice of the other side is dropped unheard (`integrate.rs`,
   `if r.msg.sender_side != my_side { continue }`): a Japanese order or a US whisper never gives
   a contact. Wanted: an enemy voice heard and not understood is a heard contact (bearing, error).
   Who else: the 1916 raid, every listening post, the Napoleonic outposts.
5. **A weapon's flash and smoke.** The Japanese 6.5 mm gave little flash and smoke; the model
   shows every firer at night by his flash alike (`LIGHT_FLASH`). Planned as docs/06 step 8
   (weapon signatures); this encounter is its evidence. Who else: smokeless against black
   powder (1863, Napoleonic), the 1916 raid.
6. **Roles a patrol has that a rifleman has not.** Stretcher bearers: the `Medic` role goes to a
   wounded man within 80 m and treats him (rb-doctrine `individual.rs`), but no one carries a
   casualty; a litter needs two (four in the jungle) men, slows them to a crawl and takes them
   out of the fight (E7's casualty-evacuation encounter). Signaller: the SCR-536 is given to the
   signaller (`radio`), but a radio in the model is used by the leader who holds it; a set
   carried by another man, a net to an off-map headquarters and a contact report sent back are
   not in the model (what the patrol was for). Who else: casualty evacuation (E7), the 1863
   courier (E2), the observer with indirect fire (E4).
7. **Packs and scenarios that state only their differences.** (a) A pack cannot inherit another
   pack's weapons, doctrine or roles (docs/28 §8): the US weapons (4 entries and the field
   defaults), the US doctrine's top-level keys and weapon-class tables (~130 lines), the role
   table (133 lines), the physique and the frag and smoke defaults were copied from 1944. (b) The
   physique is one table per pack, not per army: Japanese soldiers ~52-55 kg could not be given.
   (c) A scenario has no variants: the day and night files are two copies from one template
   (`data/eras/1943-pacific/gen_scenarios.py`), differing in 3-6 lines.
8. **Keeping touch in a file.** A man keeps his place on where he believes his unit's leader is
   (rb-doctrine `individual.rs`, "keeping place and interval in formation"); when the leader is
   out of sight and earshot his mark goes stale and the man holds station on a stale point: he
   stops. In the jungle (sight 15 m by day, 4 m at night) every man more than ~20 m behind the
   leader stopped in the first minute (§4.2: 11-12 of 16 left behind). A file is kept by each man
   following the man in front, whom he can see or touch, and by the leader halting or sending
   back when he loses the rear (FM 21-75, 1944: contact is kept from front to rear; the "halt,
   pass the word" of every night patrol). Wanted: in file (and column) each man keeps station on
   the man ahead of him in the order of march, as he perceives him; a man who has lost the man
   ahead halts and calls (voice) or closes up faster; a leader who has lost touch with his rear
   halts. Where: rb-doctrine formation keeping (`individual.rs`, owned by I1 now) and the order of
   march as data of a unit. Who else: the 1944 approach march and the dawn patrol in file, the
   1916 raiding party crossing no man's land, any night move, the 1863 column on a road at
   night. This is the mechanism the encounter's question turns on.

## 7. Ledger rows (docs/28 §8, IDs J1-J7)

| ID | Where | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| J1 | `1943-pacific` `jungle-patrol-*` `map.vegetation` primary rainforest: extinction 0.26 /m (2 % transmittance at 15 m), height 30 m; the track 0.13 /m, 3 m wide, winding | one value (scenario) | D | sight 5-20 m in primary jungle by day (brief; Bergerud); [Miller] "most targets lay less than fifty yards"; derived ln(50)/15 | sources, before the first run (docs/32 §3) | those scenarios | sourced (scenario fact) |
| J2 | `jungle-patrol-night` `light = 0.003` (a standing man seen to ~4 m): the light under a closed canopy on a moonless night; `jungle-patrol-dusk` day to 0.003 in 900 s (log-linear) | — | D | "by touch and sound, an arm's length to a few metres" (FM 21-75, 1944; Bergerud); stands in for the missing canopy-light mechanism (docs/32 §6.2) | sources, before the first run | that scenario | queued (replace by canopy light per cell when built) |
| J3 | `jungle-patrol-*` `ambient_db` 45 by day, 50 at dusk, 55 at night | — | D | rainforest insects and frogs, estimate; [Miller] men firing at night noises | sources | those scenarios | sourced (scenario fact, weak) |
| J4 | `jungle-patrol-*` patrol `interval_m` 5 by day, 2 at night | — | D | Japanese patrols ~5 yd apart ([IB-Oct43]); FM 21-75 night patrols close up | sources | those scenarios | queued (stands in for pace and interval by light, docs/32 §6.3) |
| J5 | `1943-pacific` doctrine/us.toml: every top-level key and weapon-class table copied from 1944 US ("as 1944"); company, tank, anti_tank, gun_drill, coop absent (code defaults) | 1944 = 1943-pacific | as 1944 | as 1944 | 1944 | 1943-pacific | general (copy: evidence for pack inheritance, §8 above) |
| J6 | `1943-pacific` doctrine/japanese.toml: `fire_interval_s.rifle` [3, 5] (Type 38 bolt action), everything else the US table (parent) | us [2,4] · japanese [3,5] | D | as the 1944 German Kar 98k entry (a fact of the weapon) | sources | 1943-pacific | sourced |
| J7 | `1943-pacific` weapons: Type 38 rifle, Type 96 LMG (6.5 mm, 9 g, 762 / 735 m/s, 550 rpm, 30 rd), Type 97 grenade (0.45 kg); bc 0.36 and report 157 dB estimates | — | A (as commonly quoted) / D | TM-E 30-480 as commonly quoted, not verified on the page | sources | 1943-pacific | sourced (equipment) |

## 8. Open

- Register the pack: `("1943-pacific", P1943_PACIFIC)` in `crates/harness/src/packs.rs` (the
  file list as in `~/.cache/rb-agents/E6/packs_block.py`) and `"1943-pacific"` in
  `crates/data/src/lib.rs` `BUILTIN`. Not committed here: packs.rs holds other agents'
  uncommitted lines. (`rb friend-track` was registered by the coordinator, 0cffc02.)
- Bands: none yet. The defining outcome (a patrol that keeps or loses touch, and contact by sound
  at night) is not reachable without §6.1 and §6.8; the scenarios stay `wip`.
- With §6.1 and §6.8 built, rerun the day/dusk/night triple with `rb friend-track` (same seeds) as
  the before-and-after: the expected change is a patrol of one group, fresh marks set by the
  noise and the pace rather than a fixed 20 m, and at night first knowledge by sound on both sides.

## 9. After: the senses as physics (S1, docs/37)

§6.1 (the sound of a man moving, friend or foe), §6.2 (light under a canopy) and §6.4 (the
enemy's voice) are built as general rules behind the pack switches `HEAR_MOVE`, `CANOPY_LIGHT` and
`HEAR_FOE_VOICE`, on in this pack (docs/37 §1-3; rows H1-H6). The night and dusk scenarios now give
the open sky's light (`dark_night`); the canopy's share is the model's (row J2 is replaced by H4-H6).
The triple before and after is docs/37 §5: fresh marks per man now differ by day and night (4.0
against 1.1-1.6 of 15, before 4.5 against 4.4-5.6), the patrol still splits in the first minute
(§6.8 is doctrine: designed in docs/37 §4), and at night nobody hears the ambush: the head of the
file is heard at 4-6 m in the 55 dB chorus (row J3) and the ambush lies 5-9 m off; at 45 dB the
Japanese hear it at 6-8 m in 4 runs of 4 and do nothing with it.
