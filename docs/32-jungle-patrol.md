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

(to come)
