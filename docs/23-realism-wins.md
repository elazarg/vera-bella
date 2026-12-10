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
