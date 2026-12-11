# 32. A jungle patrol at night: who knows where the rest of the patrol is?

Status: WIP, 2026-12-11 (expansion run, agent E6; docs/27). The held-out test of docs/26's
last row: "Pacific jungle, WWII: foot patrol, light machine-gun group, signaller and stretcher
bearers. When vegetation separates people by only a short distance, who actually knows where the
rest of the patrol is?" Built from data only: no doctrine, senses or kernel code was changed.

Pack `1943-pacific` (`data/eras/1943-pacific/`), scenarios `jungle-patrol-day` and
`jungle-patrol-night` (status wip). Run:

```
RB_WIP=1 tools/rbq run -q -- check-pack data/eras/1943-pacific
tools/rbq run -q -- run --pack data/eras/1943-pacific --scenario jungle-patrol-night --seed 1 --log
```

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

First result: §4 (to come). What changed after: §4.

## 4. Results

(to come: the day/night pair over 4 seeds)

## 5. Diary of cost

(to come)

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
   (`gen.py`), differing in 3 lines.
