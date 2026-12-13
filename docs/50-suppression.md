# 50. Suppression by fire that does not hit

Status: December 2026 (agent U1 of the expansion run, docs/27; finished and landed by its successor U2, 2026-12-13). The source is docs/42 §19 (the
US field trials of 1975-78 as reported at the Fort Sill symposium, 1979). Code: rb-effects
`suppress` (the law), rb-sim `kernel/suppress.rs` (events to men), rb-core `person::Nerve`
(`down_until`, `down_bearing`, the switch `SUPP_LAW`), rb-senses `integrate::update_nerve` (the
Pinned test). Ledger rows P1-P14 (docs/28 §8o). §7 (U3): the hold's source corrected (it was
measured for shell bursts), the drawn hold and the shield, the passing-round drill, Kommerscheidt
traced, the battles off / on / plus and the verdict per pack.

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
fixed 0.2-0.3 m). A man aboard an armoured vehicle with his hatch shut is reached by no event
(U2: the trials measured "reasoned suppression", taking cover from perceived physical danger,
BRYSON p. III-C-10; under armour a passing round or a shell at tens of metres is none; grade D):
head out of his hatch he is the trials' man exactly, head and shoulders above his cover. Men in a
truck or at a towed gun are reached as men in the open. Data gap: the 1916 18-pdr HE has no `filler_kg` (its burst_db source says
~0.37 kg), so with the law on its bursts read as a grenade's (R0 54 m instead of ~123 m): the 1916
weapons file should state it (it also arms the wall-blast rule, so it is not added here).

## 4. The law on the training field (drills, 1944 pack)

Two drills, blank fire as the trials were safe (the bang and the sight, no fragments), 105 mm HE
M1 (2.18 kg, the trials' own round) by scripted area fire, men of a trained US squad in
foxholes facing the fire; bands in the 1944 `validation.toml`.

- `drill-supp-trial-105` (fitted: Table I is what the law was fitted to): a pair of men to a
  lane, single bursts about every 20 s (Poisson, 3 a minute: the CDEC design of single events
  10-20 s apart) at 35, 85 and 200 m in front of them, lanes 600 m apart. Read: men of the pair
  put down per burst (twice the share). Bands: each end one trial column read as a log curve
  through its own d50 and d90.
- `drill-supp-volume-105` (held out: Table II was not used in the fit, nothing is tuned to it):
  ten men on a 500 m front, bursts at random along it (30 m across), 7.5 and 20 a minute on two
  fronts 1.2 km apart. Read: the share of the men down at 300 s and 500 s, against 50 % at 5-10
  rounds a minute and 90 % at 15-25.

Measured (U2, 4 runs each, commit bc34bb6 = the law on e91d170; with the switch off neither
drill puts anyone down beyond the old 10 m, so every band but the 200 m one misses, as it should):

| band | trials | law off | law on | status (on) |
|---|---|---|---|---|
| put down per burst at 35 m (x2) | 1.34-2.00 | 0.00 | 1.66 | ok (fitted) |
| at 85 m | 0.54-1.34 | 0.00 | 1.12 | ok (fitted) |
| at 200 m | 0.00-0.44 | 0.00 | 0.31 | ok (fitted) |
| share down, 7.5 a minute, 300 s / 500 s | 0.30-0.75 | 0 / 0 | 0.00 / 0.00 | MISS (held out) |
| share down, 20 a minute, 300 s / 500 s | 0.75-1.00 | 0 / 0 | 0.30 / 0.38 | MISS (held out) |

Over the whole of seed 1 (the log's Pinned spells), the men were down 9 % of the time at 7.5 a
minute and 24 % at 20 (the arithmetic of §2 with half the bursts behind the men, x0.25: 11 % and
27 %); the two instants of the 7.5 band happened to find nobody down.

The single events come out as the trials (the law's own arithmetic: 2.0, 1.23 and 0.32; the
35 m lane loses a little to men already Shaken by the blasts' stress, which outranks Pinned).
The volume of shell fire does not: the law holds a man 3 s per event, and with bursts spread
over 500 m that leaves him down a sixth to a third of the time, where the trials found a half
at 5-10 rounds a minute and nine tenths at 15-25. For small arms the same arithmetic (§2) falls
inside Table II with the same 3 s. **Finding (held out, not tuned): a shell holds a man down
several times longer than a passing round** (the volume table asks for about 10-15 s a burst,
in the range of the 1970s model inputs, 10-60 s, ALLEN; KUBALA's "tens of seconds"), as the
doctrine of 1944 says the defender stays down "during the hostile artillery preparation"
(FM 7-10 par. 132a). MUELLER's 3 s was measured for rounds. A hold that grows with the cue (one
law: hold = 3 s x (R0 / R0 of a rifle round)^c, or a hold by class) needs a source for the shell
case before it is built; none is in §19. Left as the law's first open gap.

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

## 6. Switched on: what moves in the battles (U2, 2026-12-13)

**Identity with the switch off.** `rb fingerprint --mode text` (the `run --log` output; state mode
would differ by the two new `Nerve` fields alone) of 7115229 (the law, off) against its parent
e91d170: hedgerow, lanzerath, brecourt, brecourt-real, raid-1916, maida-1806,
valley-of-tears-crisis, hougoumont-1815-wall, eagle-troop-73-easting, seeds 1-2, 300 s:
**IDENTICAL, 18 of 18 runs** (five packs: 1944, 1916, napoleonic, 1973, 1991; close and open order, vehicles).

**The battles, law on against off.** One binary (7115229, the law on e91d170), each scenario 4
runs (seeds 1-4) with its own pack (off) and with the same pack plus `SUPP_LAW = 1` (on): the only
difference is the switch. 22 jobs, about 98 CPU-minutes (wall x cpus; most on the remote pool). (U1's full panels at cbd658e, base and on, 1944,
1916, 1973, 1943-pacific: 28 -> 26 bands of 45, held out 9 -> 9 of 15; there Valley of Tears lost
two bands at their edges, 14.5 -> 15.75 tanks and 2.03 -> 1.89: with U2's armour rule, §3, and
these seeds, it loses none.)

In all: three bands change status, all ok -> MISS (one held out: Kommerscheidt's range; two
fitted: Brécourt-real's German losses at the band's edge, Omaha's losses wall to crest), none
MISS -> ok; the raid's and Lanzerath's attackers lose less, the defenders in holes more
(Lanzerath) or less (Brécourt, Singling: 65 -> 42 Germans down).

| battle | band (role) | off | on | |
|---|---|---|---|---|
| brecourt | attacker takes the position (f) | 0.00 | 0.00 | |
| | US incapacitated of 13, 1-5 (f) | 8.00 | 7.50 | |
| | German incapacitated of 53, 15-40 (f) | 4.50 | 4.75 | |
| | Germans who gave themselves up, 3-12 (held out) | 0.75 | 0.75 | |
| brecourt-real (wip) | two or more guns destroyed (f) | 0.00 | 0.00 | |
| | US incapacitated, 1-5 (f) | 6.25 | 6.25 | |
| | German incapacitated, 15-40 (f) | 16.75 | 14.75 | ok -> MISS |
| | loss ratio 2-15; gave themselves up 3-12 (f) | 2.68; 3.50 | 2.36; 4.00 | |
| lanzerath | frontal assaults fail; loss ratio 4-100 (f) | 1.00; 11.08 | 1.00; 6.60 | |
| | US incapacitated in the frontal phase, 0-1 (held out) | 3.00 | 3.75 | |
| lanzerath-real (wip) | loss ratio (f) | 15.00 | 4.50 | |
| | US incapacitated in the frontal phase, 0-1 (held out) | 1.25 | 4.00 | |
| omaha-dog-white | half the platoon at the bluff foot, 600-1,800 s (f) | 950 | 1,377 | |
| | platoon incapacitated wall to crest, 0-6 (f) | 4.25 | 7.25 | ok -> MISS |
| | gap in the wire; men hurt by mines (held out) | 1.00; 0.00 | 1.00; 0.00 | |
| kommerscheidt | US tanks lost, 0-1 (f) | 1.75 | 2.00 | |
| | German tanks lost, 1-5 (f) | 3.25 | 2.00 | |
| | median range of US rounds through German armour, 183-274 m (held out) | 269 | 61 | ok -> MISS |
| la-fiere | bridge holds (held out); French tanks lost 1.5-3 (f) | 1.00; 2.75 | 1.00; 1.75 | |
| | range of the first US round to strike a tank, 25-60 m (held out) | 155 | 145 | |
| singling | US mediums lost, 0-2 (f) | 3.25 | 5.00 | |
| | Germans incapacitated (no band) | 65.0 | 42.2 | |
| | the other five bands (f, one held out) | ok | ok | |
| raid-1916 | raiders incapacitated or taken, 0-0.25 (f) | 0.45 | 0.36 | |
| | party back out 0.5-1; prisoners 1-15 (f) | 0.50; 10.0 | 0.75; 5.25 | |
| drill-wire-shelling-1916 | (no change: wire, not men) | 29; 1.00 | 29; 1.00 | |
| valley-of-tears | Israeli tanks knocked out 5-15; exchange 2-6 (f) | 12.0; 2.50 | 11.5; 2.63 | |
| | the other four bands (two out in both) | | | no change |

**Brécourt (seed 1 traced, brecourt-real).** The base of fire now suppresses the crews it fires
at: men going Pinned in the gun crews 158 -> 971 times, the battery 0 -> 300, the two MG crews 21 -> 164. The
outcome does not move (US 8 of 13 down in both, DefenderHeld): the US men fall to MG West at
0-14 m as the assault team reaches it (63 of the 76 hits on US men), and the MG gunner was up again:
the base had pinned him five times between 1:31 and 2:19, each for the 3 s hold, and nothing
fired at him in the 3.5 s before the assault team reached his hole at 2:23. The law did its part;
the assault did not go in while he was down, nor fire as it closed. That is the doctrine request of
§5 (1), not a number of the law. The German loss band (15-40) falls from 16.8 to 14.8: men down
are hit less.

**Lanzerath (lanzerath-real, seed 1 traced).** The defenders' fire holds the Fallschirmjäger down
(their men went Pinned 408 -> 4,990 times) and the attackers' losses fall (lanzerath 33.2 -> 24.8); the I&R
platoon in its holes is also held down by the German MGs at 300 m (its men went Pinned 62 ->
2,508 times), so it fires less, and its losses rise (held out, frontal phase, 0-1: 1.25 -> 4.0 on the
real ground, 3.0 -> 3.75 on the old one). A man pinned in a hole kneels below his parapet
(rb-doctrine `individual`): he stops firing, as the trials' men did, but in a shallow hole
kneeling is not out of sight. Both sides now pay for suppression in fire and only the side in
deep cover gains in safety.

**Omaha (Dog White).** The platoon is held down at the shingle longer (half at the bluff foot
950 -> 1,377 s, band 600-1,800) and loses more from the wall to the crest (4.25 -> 7.25, band
0-6, fitted): pinned in the open, men stay where the fire reaches them.

**The raid (1916).** The raiders lose less (share incapacitated or taken 0.45 -> 0.36, band 0-0.25,
still out) and come back out more often (0.50 -> 0.75), with half the prisoners: the sentries and
bombers on both sides are held down; nearer the band, not in it. The 18-pdr's bursts in the
box barrage read as a grenade's (no `filler_kg` in the 1916 file, §3).

**Kommerscheidt.** The held-out range band moves out: the median range of US rounds through
German armour falls from 269 m to 61 m, and German tanks lost from 3.25 to 2.0. Not traced; the
likely reading is that the crews of the US towed 57 mm guns (a gun is not armoured, so its crew
is reached as men in the open, §3) are now held down by the German infantry's fire at range,
and the kills that remain are bazookas at short range. A gun shield is cover in front of the
crew (the trials' parapet: x0.38); the law has no such factor for a shield: named, not built.

**Maida (napoleonic, U1's run, seed 1 at cbd658e).** With the law on, the British line was ever
Pinned 100 % (off: 8 %), the French lost 20 killed against 12, the result the same (the French
column broken at 271 s against 259 s): open-order musketry from skirmishers now puts formed men
down at 80 m, which the foxhole trials do not support for men standing in ranks (formed bodies'
volleys are not reached at all, §3). Left off in the close-order packs.

**Where it is on.** Nowhere by default (`SUPP_LAW` = 0 in every pack). The law reproduces the
trials' single events on the training field (§4), and with it a base of fire does suppress the
men it fires at (Brécourt). But in the battles the panel is not better: the defenders in cover
are hit less, the attackers' assaults are not timed to the suppression, and men pinned in the
open stay exposed. What is missing is not a number of the law but what reads it:
1. an assault that goes in while the position is down and fires as it closes (I5, §5 (1));
2. a pinned man in a shallow hole going below his parapet, and a pinned man in the open crawling
   to cover more often (I5: posture under the hold, not the threshold);
3. the hold of a shell (§4: the held-out volume table asks for several times the 3 s of a round).
No compensating number was found in the ledger that stood in for the missing suppression: the
old pin threshold's T-grade numbers (PIN_ON 1.5, PIN_OFF 0.5, SUPP_TAU_S 5 s, the near-miss
weights) are the pin rule itself, not a calibration of something else, and they are what the
law replaces when on.

## 7. The law completed from the sources (U3, 2026-12-13)

**What the sources say** (docs/42 §19.6). The ~3 s hold was measured after single *shell
bursts* (MUELLER & PIETSCH 1978, CDEC SUPEX II: 81 mm 3.17 s, 105 mm 2.94 s, 155 mm 4.41 s, gamma
fits, N 894, men under overhead cover, bursts 10-20 s apart), not after passing rounds, as §1-§4
and docs/42 §15 (e) had it. No time down after a passing round was measured (the 1960s target rule
of 3.6 s is a rule). No source scales the hold with the shell (105 mm is the shortest of the
three; the 1979 symposium knew "of no evidence" that a more lethal weapon takes longer to
recover from; British OR found neutralisation went with the number of rounds, not their
lethality). The WW II recoveries after a bombardment lifted (3 minutes to 1-2 hours, C) are
neutralisation of positions, a different state (docs/42 §19.3: stress). No number for a gun
shield, a crew head out, men in ranks under passing balls, or habituation.

**So §4's finding is withdrawn**: the volume drill does not miss because a shell holds a man
longer than a round; the measured hold of a shell is the 3 s the law already had. The gap lies
between the single events (Table I, MUELLER) and the volumes (Table II), and no source in hand
closes it (docs/42 §19.6: a man under a continuing rate staying down between events is the
doctrine of every period, unmeasured; how Table II was obtained is not said).

**Additions** (each its own key, each off by default, each identical with `SUPP_LAW` off: nothing
in the law runs then):
- `SUPP_HOLD_DRAW`: a burst's hold drawn from MUELLER's gamma, pooled by sample (mean
  `BURST_HOLD_MEAN_S` 3.22 s, shape `BURST_HOLD_SHAPE` 1.91, A), from a stream of its own
  (`(seed, NERVE, "SUPP" ^ "HOLD", tick, man, source point)`: drawn from only when on); a
  passing round keeps `HOLD_S` 3 s (D). For a Poisson stream of events the share of time down is
  1 - exp(-rate x E[hold]), whatever the spread, so this moves the volume drill by the mean only
  (3.0 -> 3.22 s): it is the measured distribution, not a remedy.
- `SUPP_SHIELD`: a man within `SHIELD_R_M` (4 m, D) of his towed gun, the event in front of the
  gun (within 90 deg of its heading), has the parapet factor `PARAPET_K` 0.38 (SASE II's frontal
  parapet, A) read for the shield (D: an analogy; no trial of a shield).
- Not built, for want of a number: a hold growing with the cue; overhead cover; habituation;
  men in ranks.
- The run's record now carries one note per man the law puts down ("supp down: pass" or
  "supp down: burst", renewals included), with the law on only (§5's request to T): the
  passing-round drill reads it.

**The passing-round drill** (`drill-supp-trial-pass`, fitted, bands written before its first
run): live bursts of an M1919A4 (.30-06, 3.5 kJ: the M60's energy) and of an M2 HB (.50, 16.8 kJ)
at a point 300 m out, in the dark (so the guns fire at the place and not at the men), pairs of
men in foxholes beside the point at 6 and 30 m (.30) and 25, 50 and 100 m (.50); read: the law's
put-downs of a pair per trigger pull. The trials' own events were 10-20 s apart; the guns fire
every 2-2.5 s (US doctrine's area interval), so a count of `pinned` transitions would miss the
men already down: the note counts the draw, as the trials counted the periscope going down.

**Identity.** `rb fingerprint --mode text` of HEAD 8138e98 + these files against 3fe81b3 (the law
as U2 left it): hedgerow, lanzerath, brecourt-real, raid-1916, maida-1806, kommerscheidt,
valley-of-tears-crisis, seeds 1-2, 300 s: **IDENTICAL, 14 of 14** (rbq 7799). The rb-effects and
rb-sim tests pass (rbq 7756; a new test of the drawn hold's mean).

**The drills** (4 runs each; "on" = `SUPP_LAW`; "plus" = `SUPP_LAW` + `SUPP_HOLD_DRAW` +
`SUPP_SHIELD`; one binary, rbq 7793-7798):

| drill, band | role | trials | on | plus |
|---|---|---|---|---|
| trial-105: per burst at 35 / 85 / 200 m (x2) | fitted | 1.34-2.00 / 0.54-1.34 / 0-0.44 | 1.66 / 1.12 / 0.31 ok | 1.68 / 1.02 / 0.27 ok |
| volume-105: share down, 7.5 a min, 300 / 500 s | held out | 0.30-0.75 | 0.00 / 0.00 MISS | 0.00 / 0.03 MISS |
| volume-105: share down, 20 a min, 300 / 500 s | held out | 0.75-1.00 | 0.30 / 0.38 MISS | 0.22 / 0.38 MISS |
| trial-pass: .30 at 6 / 30 m (x2) | fitted | 0.74-1.18 / 0.15-0.60 | 0.95 / 0.33 ok | same |
| trial-pass: .50 at 25 / 50 / 100 m (x2) | fitted | 0.88-1.12 / 0.46-0.72 / 0-0.38 | 0.98 / 0.69 / **0.39 MISS** | same |

The passing-round drill reproduces the law (its arithmetic: .50 at 100 m, 2 x ln(254/100)/4.80 =
0.39) and so shows the law's own residual: one slope for the pass class (4.80) is shallower than
the .50's own (ALLEN 3.74; Table I's d90 5-8 m), so the .50's tail at 100 m is 0.19 against the
trials' 0.04-0.14 (docs/50 §2: the .50 d90 was the worst point). Not tuned. The volume drill
stays **held out** (nothing in this section was fitted to Table II; the drawn hold is the single
events' measurement and moves it by its mean only) and misses 0 of 4 as before.

**Kommerscheidt traced** (seed 1, `run --log`, 3fe81b3, rbq 7734 off, 7736 on). The scenario has
no towed guns: the US rounds through German armour are the three Shermans' (Fleig, Barton,
Spooner). Off: at 5:14 the whole crew of Pz IV 2, buttoned up, goes Pinned for 4.5 s under the old
near-miss level (rounds and bursts about the tanks reach men aboard in the old weights), and Barton
puts the first round through it at 269 m (5:18.5), then Panther 1 at 274 m; Fleig Pz IV 1 at 283 m
at 19:21. On: a crew with its hatches shut is reached by no event (P10) and the old level no
longer pins anyone, so Pz IV 2 is not held down; it fires first and knocks out Barton (5:30.5, 286
m) and Fleig (5:47.5, 440 m); the only US kill is Spooner's on Panther 1 at 46 m (7:28). The median
falls because the first long-range duels change hands, not because anyone is held down at range
by infantry fire. Who the law holds down there: the infantry of both sides (Pinned transitions
677 -> 3,995 in the six squads and Gruppen: US squads 467 -> 2,185, German Gruppen 210 -> 1,810)
and head-out tank commanders (crew Pinned 16 -> 69); 6,798 put-downs in the run (5 by bursts).
The same seed with `SUPP_SHIELD` and the drawn hold (rbq 7800): the same duels at the same
seconds. **Finding: the held-out range band was met with the law off by an artefact of the old
rule (a buttoned-up crew pinned by fire it cannot feel; docs/50 §3, P10), and at HEAD it misses
off too (274.45 against 183-274, 4 seeds).** The gun shield was not the cause (§6's reading
withdrawn).

**The battles** (4 seeds each, off / on / plus, one binary per row: HEAD 8138e98 + these files,
Brécourt-real HEAD a4d2dbd + these files; rbq 7775-7792, 7873-7875; started 20:39, about 160
CPU-minutes in all with the drills, traces, fingerprint and tests). U2's table (§6) is at an
older HEAD: the off column moved since (Omaha 4.25 -> 6.50, Singling's mediums 3.25 -> 2.00).

| battle | band (role) | off | on | plus | |
|---|---|---|---|---|---|
| brecourt-real (wip) | two or more guns destroyed (f) | 0.00 | 0.00 | 0.00 | MISS all |
| | US incapacitated, 1-5 (f) | 5.50 | 7.00 | 6.75 | MISS all |
| | German incapacitated, 15-40 (f) | 15.75 | 10.25 | 9.00 | ok -> MISS |
| | loss ratio, 2-15 (f) | 2.86 | 1.46 | 1.33 | ok -> MISS |
| | gave themselves up, 3-12 (f) | 3.25 | 3.50 | 1.50 | ok, ok, MISS |
| omaha-dog-white | gap; mines; half at the bluff foot (held out, held out, f) | 1.00; 0.25; 932 | 1.00; 0.25; 1,152 | 1.00; 0.25; 1,152 | ok all |
| | incapacitated wall to crest, 0-6 (f) | 6.50 | 10.50 | 10.25 | MISS all |
| kommerscheidt | holds; German tanks lost 1-5 (f) | 1.00; 2.00 | 1.00; 1.50 | 1.00; 1.25 | ok all |
| | US tanks lost, 0-1 (f) | 2.00 | 2.50 | 2.75 | MISS all |
| | median range of US rounds through armour, 183-274 (held out) | 274.45 | 53.98 | 45.60 | MISS all |
| lanzerath | frontal assaults fail (f) | 1.00 | 1.00 | 1.00 | ok all |
| | loss ratio, 4-100 (f) | 11.00 | 4.94 | 3.89 | ok, ok, MISS |
| | US incapacitated in the frontal phase, 0-1 (held out) | 3.00 | 4.25 | 4.75 | MISS all |
| singling | US mediums lost, 0-2 (f) | 2.00 | 4.25 | 3.25 | ok -> MISS |
| | US men incapacitated 5-20; gave themselves up 5-40 (f) | 6.75; 14.25 | 14.50; 6.50 | 11.00; 13.00 | ok all |
| | the other four bands (f) | ok | ok | ok | |
| raid-1916 | back out; prisoners (f) | 0.75; 7.75 | 1.00; 4.50 | 0.75; 6.00 | ok all |
| | raiders incapacitated or taken, 0-0.25 (f) | 0.43 | 0.39 | 0.44 | MISS all |

Off -> on: three bands ok -> MISS (Brécourt-real's German losses and ratio, Singling's mediums),
none MISS -> ok; held-out bands: none changes status (Kommerscheidt's range and Lanzerath's
frontal losses miss either way). On -> plus: two more at their edges (Lanzerath's ratio 4.94 ->
3.89, Brécourt-real's surrenders 3.50 -> 1.50): the drawn hold changes the draws, not the mean
(4 seeds); no measured battle has a towed gun facing the fire, so the shield did not act.
No rule of I8's that reads the hold had landed by 21:19 (`git log --grep I8`): no column with it.

**Verdict, pack by pack.** Nothing decided by one battle; the law does what the trials did on
the training field (fitted drills 7 of 8 in band, the eighth the fit's own residual), and in the
battles it moves losses from the side in cover to the side in the open, because nothing reads the
hold.
- 1944, 1944-british: **off**. On only with I8's rules that read `down_until` (the assault goes in
  while the position is down; a man pinned in the open goes to cover; a pinned man in a shallow
  hole goes below its lip), then measured again on these six battles.
- 1916: **off**: no band gains, the raid's loss band misses both ways, and the 18-pdr's filling is
  not in the data (docs/50 §3).
- 1973, 1991, 1943-pacific: **off** (not measured here; inherit 1944's rules and the same lack).
- napoleonic, 1863, classical, 1415, 1917-palestine: **off**: no source for men standing in ranks
  (docs/42 §19.6), and Maida's line at 80 m (§6) is what the foxhole trials do not cover.
- `SUPP_HOLD_DRAW`: to come on with `SUPP_LAW` wherever that comes on (the measured distribution,
  the mean unchanged in effect). `SUPP_SHIELD`: off until a battle with a towed gun under frontal
  fire is measured (grade D).
