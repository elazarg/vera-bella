# 50. Suppression by fire that does not hit

Status: December 2026 (agent U1 of the expansion run, docs/27). The source is docs/42 §19 (the
US field trials of 1975-78 as reported at the Fort Sill symposium, 1979). Code: rb-effects
`suppress` (the law), rb-sim `kernel/suppress.rs` (events to men), rb-core `person::Nerve`
(`down_until`, `down_bearing`, the switch `SUPP_LAW`), rb-senses `integrate::update_nerve` (the
Pinned test). Ledger rows W1-W9 (docs/28 §8).

## 1. The path as it was (before `SUPP_LAW`)

**From a round to a percept.** rb-effects `ballistics::fly` follows each round in 7.5 m steps
and reports every man whose body centre the round's path passes within `NEAR_MISS_RADIUS` =
10 m (grade D, "platoon doc 3.3"), once per round, with the nearest distance and whether the
round was supersonic there. A grenade or shell burst (`detonate_with`) reports a near miss for
every man within `BLAST_NEAR` = 5 m (D) whom no fragment struck. The kernel turns each of these
into `Stimulus::NearMiss`; every burst is also a `Stimulus::Blast`, felt by every man within
`BLAST_RANGE_M` = 50 m (D) as `Percept::Blast { dist_m }`, whatever the charge.

**From percepts to a level.** rb-senses `integrate::update_nerve`, each nerve step:
`suppression <- suppression x exp(-dt / SUPP_TAU_S) + susceptibility x sum(w)`, where
- a passing round weighs `min((NM_REF_M / miss)^NM_EXP, NM_CAP)` = `(2 m / miss)^1.43`, capped at
  2 (T: "crack at 2 m = one unit", "gives 0.1 at 10 m"), half that (`NM_SUBSONIC` 0.5, T) if
  subsonic or a strike;
- a burst weighs `min((BLAST_REF_M / d)^1.5, 3)` = `(15 m / d)^1.5` (T: "grenade at 15 m = one
  unit"), 0.2 of that if he expected it (`BLAST_EXPECTED_K`, D); a grenade and a 155 mm shell weigh
  the same at the same distance;
- a hit adds `HIT_SUPP` = 3 (T);
- susceptibility = 1.15 - 0.3 x training (0.85 for a trained man); `SUPP_TAU_S` = 5 s (T,
  "Rowland/DSTL: seconds"), shortened by a leader rallying (`RALLY_SUPP_DECAY_K`, T).

**From the level to a state.** Pinned when the level passes `PIN_ON` = 1.5 (raised by leadership,
rallying and the assault, all T), released below `PIN_OFF` = 0.5 (T): a man pinned at 1.5 comes up
5 x ln 3 = 5.5 s after the fire stops. In the close-order packs the fine appraisal (`PIN_FINE`,
docs/10 §6) scales the level first. Pinned makes him stay down or crawl (rb-doctrine `individual`
reflex; the kernel refuses standing), fire unaimed (`PINNED_UNAIMED` 0.7, rb-effects), and is what
the squad counts as "pinned" (rb-doctrine `squad`: the checked section, docs/31 §8).

**Who else reads the level.** Aim (`unaimedness`: u = s / (s + `SUPPRESSION_HALF` 1.5) + 0.3 x
stress, rb-effects); stress (`STRESS_SUPP_RATE` 0.003/s x s, less in a hole), so fire held long
enough turns into Shaken and Falling back; the fine pin appraisal; the replay (the level is drawn
and counted: docs/27 22:50, 183,000 changes at Hougoumont).

**What that gives, against the trials.** The model's answer is deterministic (all or none), the
trials' a share:

| one event at | model (trained man): pinned? | trials: share down (docs/42 §19.1) |
|---|---|---|
| rifle round, 1 / 3 / 6 / 10 / 30 m | yes / no (0.48) / no / no / cut off | 0.74 / 0.52 / 0.39 / 0.29 / 0.07 (M16A1) |
| MG burst of 7, 1 / 3 / 6 / 10 / 30 m | yes / yes / no (1.24) / cut off / cut off | 0.83 / 0.63 / 0.50 / 0.41 / 0.20 (M60) |
| .50 burst at 30 m | cut off | 0.45 |
| burst, 10 / 15 / 50 / 100 m | yes / no / no (0.14) / not felt | 60 mm d50 35-48 m; 105 mm d50 51-118 m; 155 mm 104-144 m |

So the model pins within a few metres and nowhere else; the trials have a logarithmic fall-off
whose reach grows with the weapon (a .50 or a mortar puts men down at 25-100 m). What the model
holds is a *level*, decaying over 5 s, with a threshold; what the trials measured is the *share
of men who stop the task and take cover* after one event at a distance, and (MUELLER) about 3 s
down per event. A base of fire striking 30 m from a crew (Brécourt, docs/27 23:25) suppresses
nobody in the model, a fifth of the men per burst in the trials. The repeated-fire side agrees
better: rounds within a few metres add up quickly to a pin.

## 2. The law (`SUPP_LAW`)

Each event a man perceives at radial miss distance d puts him down with

    p = clamp(ln(R0 / d) / k, 0, 1) x parapet x alone x behind,      R0 = a x Q^b

one law for every weapon, its two numbers set by the cue's physical size Q in two cue classes:

| cue class | Q | a | b | k | rms of ln d (factor) |
|---|---|---|---|---|---|
| pass: a round or missile going by or striking | kinetic energy at the muzzle, kJ | 32.20 m | 0.731 | 4.802 | 0.317 (x1.37) |
| burst: HE | filling, kg TNT equivalent | 191.36 m | 0.447 | 1.883 | 0.306 (x1.36) |

**The fit.** Least squares on ln d (linear in ln a, b, k) over the trials only: each weapon's
Table I distances for P = 0.5 and 0.9 (every column: DAR, SUPEX I/II, SUPEX III), and ALLEN's
fitted curves read at P = 0.1 ... 0.9. Pass class: M3 .45 (0.58 kJ), M16A1 (1.75), M60 (3.47),
M2 .50 (16.8). Burst class: 60 mm (0.154 kg), 81 mm (0.95), 4.2 in (3.6), 105 mm (2.18), 155 mm
(6.6), 8 in (16.6). Script: `~/.cache/rb-agents/U1/fit.py` (kept in docs/50 §7 below). The
energies and fillings are the service rounds' (TM 9-1300-200 era values, from memory, not re-read:
grade C for Q). One reading of the OCR: ALLEN's 60 mm slope "-11.2799" gives a d50 of 0.2 m; read
as -1.2799 it gives 34.5 m, Table I's DAR value, as every other ALLEN fit reproduces its DAR
column: taken so.

| weapon | Q | law d50 | trials d50 | law d90 | trials d90 |
|---|---|---|---|---|---|
| M3 .45 SMG | 0.58 kJ | 2.0 | 3 (1-3) | 0.3 | <1 |
| M16A1 | 1.75 kJ | 4.4 | 3 (1-3) | 0.6 | <1 |
| M60 burst | 3.47 kJ | 7.2 | 6 | 1.1 | 0.7 |
| M2 .50 burst | 16.8 kJ | 23.0 | 24-26 | 3.4 | 5-8 |
| 60 mm | 0.154 kg | 32.4 | 35-48 | 15.2 | 16-24 |
| 81 mm | 0.95 kg | 73.0 | 58-87 | 34.4 | 15-41 |
| 105 mm | 2.18 kg | 105.8 | 51-118 | 49.8 | 21-55 |
| 155 mm | 6.6 kg | 173.5 | 104-144 | 81.7 | 63-77 |
| 8 in | 16.6 kg | 262.0 | 257-392 | 123.4 | 126-169 |
| *held out: 2.75 in rocket* | 1.38 kg | 86 | 83-84 | 41 | 43-44 |
| *held out: 105 mm HEP-T* | 3.8 kg | 135 | 93 | 64 | 43-49 |
| *held out: 20 mm burst* | 0.011 kg | 10 | 30-39 | 5 | 7-14 |
| *held out: 40 mm Mk19 burst* | 0.054 kg | 20 | 59-70 | 9.5 | 9-20 |

Worst residuals: the 155 mm d50 (x1.2 over the top of its range), the .50 d90 (x1.5 under), the
M16A1 d50 (x1.5 over). A slope that falls with Q (k = c Q^-g) improves the pass class only to
x1.31 for one more number: not taken. The fall-off the symposium quotes holds: an M60 burst at
30 m puts down 0.20 (ALLEN's fit 0.20), a .50 burst at 30 m 0.45 (0.45). The direct-fire HE bursts
(20 mm, 40 mm, five-round bursts of flat-trajectory rounds) are under-predicted 3x by the
indirect-fire law: a burst of HE rounds coming straight at the man is more than one shell's
burst. Not in the model today (no such weapon in a pack); named as the gap.

**Volume of fire (held out: Table II was not used in the fit).** With events spread at random
over a 100 m front and 3 s held per event, the share of a man's time down is 1 - exp(-rate x
mean p x 3 s). The law then needs, per minute on 100 m: M16A1 69 rounds for 50 %, 230 for 90 %
(Table II: 68-128, 293-413); .45 SMG 154 / 513 (103-135 / 342-450); .50 26 / 86 (23-25 /
75-100). Within the table for the rifle and the .50 at 50 %, a little too suppressive at 90 % for
the rifle and not enough for the SMG. (Arithmetic here; the drill of §4 measures it in the model.)

**Hold.** A man put down stays down `HOLD_S` = 3 s (MUELLER, gamma means 2.9-4.4 s, B), renewed
(never shortened) by each event that puts him down; while it lasts he is Pinned (unless Shaken,
Falling back or Broken, which stress decides as before). Fixed, not drawn: one draw per event,
not two.

**Factors.** A hole with a parapet at least 0.3 m high (a trench, a weapon pit; a foxhole's
0.15 m spoil is the trials' standard hole): x0.38 (SASE II: 62 % less, A; the 0.3 m threshold D).
Alone, no able comrade within 20 m: x1.8 (SASE II: 43-115 % more, A, the middle). A burst behind
him (more than 90 deg off his facing): x0.25 (SUPEX IIIB, 0.11 against 0.47 at 50 m for 60 mm: one
point, A); bursts only. A man in the open, standing or moving: x1 (the trials had none: D, an
extrapolation). Troop quality: not applied. §19 has only "indoctrinated 40 % more" (no model state)
and Marshall's veterans (C); the old susceptibility (training) and the threshold's leadership,
rally and assault factors (all T) do not act on the law.

**One event.** The rounds of one trigger pull are one event per man, at the nearest miss of the
pull (the trials' "single rounds and five-round bursts"; SASE II: rounds per burst "little or no
effect"; docs/42 §19.3). A shell or grenade burst is one event for every man within its reach.
A round that hits a man is an event at 0 m for him. A man's own side's fire going out past him
(he within 3 m of the muzzle line's start) is not an event (the near-miss rule's
`OUTGOING_SLACK_M`).

**Extrapolations (grade D).** Through the same Q: a musket ball (31 g at 300 m/s, 1.4 kJ) R0 41 m,
d50 3.7 m, as a modern rifle round; a Kar 98k (3.7 kJ) d50 7.6 m; an arrow (70 g at 55 m/s, 0.1 kJ)
R0 6 m, d50 0.6 m; a javelin (0.8 kg at 20 m/s) d50 0.8 m; a hand grenade (0.06 kg, `GRENADE_FILLER_KG`,
also any munition without a filling in its data) R0 54 m, d50 21 m (the old rule: 10 m).

**Determinism.** One uniform draw per (man, event), from its own counter-based stream
`Rng::stream(seed, [NERVE, "SUPP", tick, man, source point])`. No other stream is touched, so
every other chance event draws the same numbers with the law on or off; with it off nothing is
drawn and nothing is searched farther (§6).

**Cost.** With the law on, a round is searched for men out to where p falls to 0.02
(`P_MIN`): R0 e^(-0.02 k), at most 250 m (`REACH_MAX_M`): a rifle round 75 m, an MG round 77 m,
the .50 232 m. The flight step still goes by the old 10 m (so trajectories are integrated as
before until the round has passed everyone within 10 m). Measured in §6.

**What reads it.** Only the Pinned test (rb-senses `integrate`): with the law on, Pinned while
`t < down_until`. The level `suppression` keeps its inputs from rounds within the old 10 m,
bursts and hits, for aim, stress and the replay; near-miss stimuli to the senses are unchanged.

## 3. Where the law reaches, and where not

Events with the law on: every trigger pull of a man's own weapon (rb-sim `fire`: rifles,
carbines, pistols, SMGs, LMGs and MGs, bows and muskets of open-order men); every hand-grenade
burst (`detonations`, filling `GRENADE_FILLER_KG`); every round of scripted area fire (`area_fire`,
the munition's `filler_kg`). Not reached (they still suppress by the near-miss weights only, and
search no farther): rounds of vehicle and towed guns and vehicle MGs (rb-sim `platform`; no owner
today), rocket and tank HE bursts (`he_burst`), demolitions and mines (`engineering`), musket
volleys and cavalry contact of formed bodies (`musket`, `cavalry`: they emit near misses at a
fixed 0.2-0.3 m). Data gap: the 1916 18-pdr HE has no `filler_kg` (its burst_db source says
~0.37 kg), so with the law on its bursts read as a grenade's (R0 54 m instead of ~123 m): the 1916
weapons file should state it (it also arms the wall-blast rule, so it is not added here).

## 5. For doctrine (I5 open order, N2 close order) and the run record (T3): requests

State to read, all in `Person::nerve` (rb-core), set only with `SUPP_LAW` on:
- `down_until: Time`: the man is down (stopped firing and observing, in cover) until then; the
  nerve step shows it as `Pinned`. A unit's **share down** at t is the share of its able men with
  `t < down_until` (a leader sees it as his men's `FriendStatus::Pinned`, as today).
- `down_bearing: Option<f64>`: the bearing from him to the source of the last event that put
  him down (the shooter or the burst): the believed direction of the fire that holds him.
Decisions that should use it (requests, not edits):
1. **An assault goes in while the position is down** (I5): the assault element leaves its last
   cover when the support's target is held down (share down of the men it sees at the objective
   above a half, or no fire from it for a few seconds) and closes while the base keeps it down;
   the base lifts or shifts only when the assault is within grenade range. Today the timing is
   by distance and orders.
2. **A base of fire keeps the rate that holds the target down** (I5): the rate per metre of
   front from the law (§2: rifle fire ~0.7 rounds per m per min for half the men down, ~2.3 for
   90 %; a .50 0.26 and 0.86), i.e. the base of fire's gunners fire bursts at intervals no longer
   than the hold (3 s) times the men they must hold divided by the events a burst gives; a base
   that cannot reach that rate is not a base of fire, and the platoon leader should know it.
3. **A man down returns fire toward `down_bearing` when he comes up** (I5, N2: 48 % of the men
   who hit the ground fired toward the sound within 2.5 s, KUSHNICK); a section leader counts
   his men down to judge "checked" (docs/31 §8) from the share, not from the level.
For T3: the run's record should carry one event per man put down by the law ("down": t, man,
source kind pass/burst, miss distance, p): then the trials' drills can be read as shares of events
directly, and a battle's band can ask how long the defenders stayed down after a base of fire
lifted (docs/42 §19.5).
