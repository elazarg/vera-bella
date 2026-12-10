# 23 — Known faults fixed and cheap realism wins

Status: December 2026. A round of fixes to known faults (docs/09 §5, the calibration notes in
the scenarios) and of cheap realism improvements, each graded (docs/12 §3). Numbers are paired
seeds (`rb xab`, common random numbers) or cropped validations (`rb validate --only S`), before
→ after, unless said otherwise.

## 1. Comrades are perceived by sight, hearing and reports only (the senses leak)

**Fault** (docs/09 §5, docs/01 §6.1). rb-senses `friend_pass` gave every comrade within
FRIEND_RANGE (60 m; 150 m for a man upright) as a `SawFriend` percept with his true position
and whether he had fallen, whatever the sight line ("known by sight and sound"); within
FRIEND_NEAR_M (50 m) his cues were read without a sight line too. A man knew of a fall behind a
bank at once (the "deputy saw through a bank" note), and his friend marks were the truth for
everyone within 60-150 m. A P3 leak in the senses.

**Fix.** The friend ranges now only bound the candidates. Each comrade is perceived through a
sense, decided at each reading (every FRIEND_REFRESH_S = 2 s; 1 s for a neighbour within
FRIEND_NEAR_M or a man in the watched sector) and followed between readings:

| sense | when | gives | grade |
|---|---|---|---|
| hearing | within FRIEND_HEAR_M = 20 m, any sight line | presence, position, a fall; no cues | D: a man moving is heard at ~20-40 m at night in quiet (FM 21-75, 1944; Dawkins 1916), battle noise shortens it |
| sight | beyond 20 m: a sight line (the same clearance trace as for enemies), light enough for the range (`lit_ranges`, as for an enemy), no screening smoke | presence, position, fall, cues | as for enemies (docs/04 §2) |
| voice | a voice message (order, report, shout) heard from him, not garbled | his friend mark moved to where he spoke, unless seen or heard since | B: the message itself is simulated (rb-comms) |
| reports | as before (`Report::Position`, `InPosition`, `Pinned`, `Wounded`, `Command`) | his mark and status | — |

A comrade out of sight and earshot gives no percept: his friend mark keeps its last position
and status until he is seen, heard or reported. The coarse path keeps the same invariant: the
leader of an Element (P9, docs/05 §12) reads his own members through the same gate (sight line,
light, smoke, or earshot) and sees another Element as a group only if within earshot of its
edge or with a sight line to its centre (one trace per Element instead of one per man).

Test: `rb-senses tests::comrades_are_perceived_by_sight_or_hearing_only` (a wall between: the
man 40 m off is neither seen nor heard and his fall is not known; the man 12 m off is heard, his
fall known, no cues; the wall gone: seen). `smoke_blocks_friend_cues_and_what_they_tell` now
expects no percept of a comrade 30 m off behind smoke (before: his presence without cues).

Measured: see §1.1.

### 1.1 Measured (paired seeds, `rb xab`, 2836fc7 → 8de6e53)

| scenario (seeds) | metric | before | after | z |
|---|---|---:|---:|---:|
| lanzerath (16) | US incapacitated | 2.00 | 4.75 | +2.4 |
| | German incapacitated | 37.6 | 33.9 | −1.9 |
| | attacker/defender loss ratio (of means) | 18.8 | 7.1 | |
| | acts refused | 431 | 254 | −2.5 |
| | US rounds fired | 4382 | 3413 | −3.6 |
| | hit range, m | 165 | 106 | −3.3 |
| brecourt (16)\* | German incapacitated | 5.81 | 4.31 | −2.2 |
| | US incapacitated | 8.75 | 8.88 | +0.3 |
| raid-1916 (16)\* | German incapacitated | 19.3 | 14.2 | −3.1 |
| | British wounded | 18.5 | 14.9 | −3.1 |
| | Germans who gave themselves up | 6.3 | 4.3 | −2.7 |
| maida-1806 (8)\* | every casualty metric | | | \|z\| < 1.7 |

\* measured on the first version of the fix, which still read the cues of a comrade within
20 m through a wall (corrected before the commit; the Lanzerath row is the committed code).

Lanzerath (fault 7 of this round): the loss ratio had gone to ~18 after the observation fix
(ec07721) against ~6 historically (Wijers: 92 German against ~15 US over the day). With comrades
known only by sense, the US men in their log-covered holes no longer know at once where every
neighbour is, and the German base of fire and assault platoons no longer refresh one another's
true positions over the pasture: fewer refusals, more fire reaching the holes, and the ratio is
back to ~7 (band 4-100 met before and after). See §7 for the refusals themselves.

## 4. Singling: defenders give themselves up to a tank at the wall

**Fault.** Singling's "Germans who gave themselves up" band (5-40 a run, docs/13 §6.1: 56
historically, halved) was missed at 4.62. `Individual::give_up` needs an enemy "on him": an
enemy man seen within 10 m (CLOSE_ASSAULT_ENEMY_M). In Singling the US infantry seldom gets that
close to the houses (hit range median ~70 m); the Shermans do, and their machine guns did most
of the killing (US hits 84 % by MG), so a shaken grenadier in a house died rather than gave up.

**Fix** (rb-doctrine `Individual::tank_on_me`). An enemy fighting vehicle, not knocked out,
seen in the last 10 s within 30 m is "on him" for giving up, as an enemy infantryman within
10 m is; the rest of `give_up` is unchanged (a shaken or worse man holding a position, no way
out along a trench). Grade C for the behaviour (Singling: the grenadiers in the houses gave up
once the Shermans were at the walls with the infantry; docs/13 §6.1), D for 30 m and 10 s.

**Measured** (`rb xab`, singling, 8 paired seeds, 8de6e53 → this): Germans who gave themselves
up 3.25 → 7.5 a run (z 3.0; band 5-40), US rounds fired 128 → 215 (z 3.0), German incapacitated 64.5 → 67.4 (z 1.4), other
metrics |z| < 2.2.
