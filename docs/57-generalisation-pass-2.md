# 57. Generalisation pass 2: today's switches, measured from the side of the battles that stood (agent G5, 2026-12-13)

Rules were switched on by default today, or landed off, by agents who each measured their own
corner. This pass measures what nobody measured, finds what broke and why, and says which
switches should move and who owns each. It tunes nothing and edits no code, data or band.

**How it was measured.** One binary for everything but §2: `9d36863` (build `8c201c1`: every
commit of code and data to 17:59, N3's classical switches and K5's walls flip included). A
switch is set or cleared in a **copy of the pack** (`[params]`: every rb-senses tunable is a pack
parameter, rb-sim `pack::apply_params`), the copy and the packs it stands on as committed at the
revision (`git archive`; `tools/stage-pack` for the bases), run with `--pack DIR`, so the two
sides of every comparison are the same binary and the same seeds and differ in one line of one
pack. Maida (§2) uses the builds of `e91d170` and of O2's `refs/rb-agents/O2/offh` (= `e91d170`
with the three hearing switches at 0 in params.rs) and copies of the napoleonic pack at
`e91d170`. Every number below is the queue job's stdout (job ids given); the band values are in
`docs/panel/g5-pass2-9d36863.json` and `docs/panel/g5-maida-e91d170.json`. CPU: about 250
minutes, almost all on the remote workers.

## 1. Is the model getting more general? (one page)

**The overfit count** (docs/27 §4; §7 below). Rows of the ledger that are queued (a rule built
on one battle, on in one pack) or suspect (a number with no source, or fitted to the bands that
judge it): 77 of 205 on 12 December at 00:00, 81 of 240 when the run resumed on 13 December,
95 of 310 now (97 counting two rows that lost their state word). The number went up by 14
today; the share went down from 0.34 to 0.31 because most new rows are sourced equipment and
organisation of the new packs. Five rows were resolved today, all by O2's measure of senses switches
already on (hearing, canopy light, the weather keys). No queued rule was turned on everywhere by a measured pass. The run's own test
("it should fall wave by wave") is not met.

**The held-out score** (T4, docs/38 §15.1; nothing re-run here). Bands written from the sources
before any run, on battles with no fitted band: 5 of 16 met (5 of 18 with 73 Easting). Fitted
bands in the same panels: about 2 of 3. The gap between the two is the measure of overfit; it
rests on seven battles, one per pack, and four seeds a battle. Today's new encounters, held out,
met on their frozen files: Bénouville 2 of 12, Beersheba 4 of 15, Merville's paths 1 of 3,
Lechaeum 4 of 8 (E14: only one of them meaningful, and met for the wrong cause); Agincourt meets 0 of 11
now against 2 of 11 on 12 December.

**What happened to the battles that stood, when general rules changed** (this pass):
- Hearing as physics (on by default since `509f682`): Maida, a fitted battle, 8 of 8 -> 5 of 8.
  The cause is a fitted constant (the volleys' shock) that relied on the old perception law. On
  the held-out battles it moves one band each way (Haukila +1, Bénouville -1), nothing on
  Agincourt, 73 Easting and Darwin Hill. On the 1944, 1916 and 1973 packs O2 measured 28 -> 30 of 44.
- The classical contact rules (`bb17af4`): the two ridge scenarios now end on their 240 s clock
  with nobody broken in 4 of 4 runs; the clock was a number that fitted the old rule. Agincourt
  0 of 11 with or without them.
- The vehicle continuation rule (off): 16 of 28 bands either way on six vehicle battles.

**What the numbers say, in plain words.** Rules are becoming more general: hearing as physics was measured
and kept on everywhere, walls block by default everywhere but Little Round Top, the contact rules are on for the
classical packs, and the packs built on a base this week restate
no number of their base (D4, docs/06 §3.14: 1811, 1904 and 1914 state no number at all).
Fits are being named (`fit_on`) and held-out bands that read them are no longer counted as
held out. But the measures of the run do not yet show the model getting more accurate on what
it has not seen: held-out battles meet about a third of their bands against two thirds for
fitted ones; the count of queued and suspect rows rose; and a general law, where it changed the
result of a fitted battle, made it worse, because the fit had absorbed a defect of the old law.
That last case is the useful kind: it names a mechanism (a man in the ranks knows when the man
beside him falls) whose absence a constant was covering.

## 2. Maida: 8 of 8 to 5 of 8, found

**The commit: `509f682`** (O1, 12 December 00:37: "HEAR_MOVE / HEAR_FOE_VOICE / CANOPY_LIGHT ON
in the compiled-in calibration"), and within it **`HEAR_MOVE` alone**. No bisection was needed past
the first suspect:

- `e91d170` with the three switches at 0 (O2's `offh` build, otherwise the same commit) meets
  **8 of 8** on each of seeds 1-4 (jobs 7181, 7045, 7182, 7183), where `e91d170` as committed
  meets 5 of 8 (N3's seeds 1-4, jobs 6816, 6869, 6871, 6873: the same pack, read from a copy).
- Seed 2, 300 s, one switch at a time in a copy of the napoleonic pack on the `e91d170` binary:
  `HEAR_MOVE` = 0 alone gives a run **byte-identical** to `offh` (job 7186 against 7046: 0 lines
  differ); `HEAR_FOE_VOICE` = 0 alone leaves the melee (job 7187: French line breaks at 293 s,
  165 Frenchmen give themselves up by 300 s); `CANOPY_LIGHT` = 0 alone gives a run byte-identical to
  `e91d170` as committed (job 7188).
- `509f682` itself, seed 2 (job 7184): **4 of 8**, the melee (1.00), gap at the break 0 m, British
  K+W 0.17; its parent `78f111a`, seed 2 (job 7384):
  **8 of 8** (no melee, gap 32 m, British K+W 0.05, ratio 9.4). The commit is the step.
- The panel that last gave 8 of 8 was the coordinator's at `ca868e6` (docs/panel/n1-final-ca868e6.json,
  00:00 on 12 December). Between it and `e91d170` lie 47 commits of code or data (J1's missile
  physics, T2's measures, the walls reader, the infantry rules, the other session's care, march
  and replay work, ...); with `HEAR_MOVE` off at `e91d170`, which has all of them, Maida meets 8
  of 8 on the four seeds, so none of the others is needed to explain the fall. Nothing before
  `509f682` turned the switches on (they were 0 in params.rs; only 1943-pacific set them in its
  `[params]`).

**The bands**, seeds 1-4 (fitted bands; per-seed validate jobs, the mean of the four):

| band (range) | `e91d170`, hearing on | `e91d170` hearing off (`offh`) |
|---|---|---|
| attacker breaks (0.6-1) | 1.00 ok | 1.00 ok |
| sustained melee (0-0.2) | **0.25 MISS** (seed 2) | 0.00 ok |
| volleys before the break (2-4) | 4.00 ok (4, 3, 4, 5) | 3.00 ok (3, 3, 3, 3) |
| range of the first volley, m (90-150) | 107.6 ok | 107.6 ok |
| gap at the break, m (10-35) | 34.0 ok (16, 36, 17, 67) | 20.0 ok (18, 13, 32, 17) |
| British killed and wounded, share (0.03-0.15) | **0.18 MISS** (0.14, 0.17, 0.27, 0.15) | 0.105 ok (0.12, 0.13, 0.07, 0.10) |
| French killed and wounded, share (0.15-0.35) | 0.32 ok | 0.315 ok |
| loss ratio (4-20) | **3.80 MISS** (5.0, 3.8, 2.5, 4.0) | 6.5 ok (5.3, 4.7, 9.1, 7.0) |
| **met** | **5 of 8** | **8 of 8** |

(The brief asked for `validate --runs 4` at the commit and its parent. The pair above is the
same commit with and without the switch, which isolates it better than `509f682` against
`78f111a` (that commit also brought the optics path and vehicle sound); the four seeds were run
one per job so that each finished on whichever worker was awake.)

**The cause, from the trace** (seed 2, `run --log --limit 300`, jobs 7032 and 7046): the two runs
are identical to 2:49, the first musketry; with `HEAR_MOVE` on, the French line breaks at
**294 s instead of 263 s**, the British close on it, **25 hits at under 5 m instead of 5**, and
**214 Frenchmen give themselves up** by 300 s instead of 1: the line that should have broken at
20-30 yd under the third volley stands to the bayonet. The reason is in the code path: the volleys'
shock (`CO_DOWN_SHOCK` 0.03 per friend, tuned to Maida, ledger N4) counts the comrades a man
*perceives* falling within `CO_SHOCK_R_M` 10 m (rb-senses integrate.rs, `friends_fell_near`);
with `HEAR_MOVE` off a fall within the flat `FRIEND_HEAR_M` 20 m is always perceived, with it
on the physics hears a walker under heavy fire only within about 3 m (sound.rs,
`ranges_by_the_rule`), so in the noise and powder smoke of a volley most falls 3-10 m away go
unperceived, the shock is smaller, and the break comes later and closer.

**What it means.** Neither law is the culprit alone: hearing physics is sourced (docs/37 §1) and
is right that a man in a firefight cannot hear a comrade fall 8 m away; but a man in close
order does not need to hear it, he *feels and sees* the files beside him go (the shoulder, the
gap, the man stepping up). `CO_DOWN_SHOCK` was fitted with a perception law that gave him that by
accident (20 m of "hearing"). The general repair is a perception rule, not a new number: **in a
formed body, the falls of the files and ranks adjacent to a man (within one or two intervals,
`file_m`/`rank_m` of his doctrine) are perceived by touch and sight whatever the noise**; then
`CO_DOWN_SHOCK` is measured again on Maida, Quatre Bras and the square drill and kept if it still
fits. Owner: the senses stream (O3 now) for the rule, the close-order stream (N3's successor)
for the re-measure. Until then the napoleonic pack meets 5 of 8 at Maida with hearing on, and
**every fitted close-order nerve constant of ledger N1, N4, N5 was fitted under the old law**:
this is the clearest case today of a fit that did not survive a general change.

## 3. The classical pack after `bb17af4`; Agincourt; the ridge's clock

The classical pack has **no band** (validation.toml: "None yet"), and all three of its scenarios
are `wip`; so "every band side by side" is the outcome of each run. 4 seeds, `batch --pack`,
`RB_WIP=1`, binary `9d36863`; "off" is the same pack with the two lines of `bb17af4`
(`BODY_UNDERFOOT`, `CO_CONTACT_HOLD`) removed: everything else as at `9d36863` (jobs 7061-7063
on, 7065-7067 off).

| scenario | off: ends | off: incapacitated, median (over the ridge / on the plain) | on: ends | on: incapacitated |
|---|---|---|---|---|
| ridge-open | a side broken 4 of 4 (defender 3, attacker 1) at 202-229 s | 22 / 46 | **the 240 s clock, 4 of 4** | 5 / 2 |
| ridge-outcrop | a side broken 4 of 4 (attacker 3, defender 1) at 194-231 s | 45 / 28 | **the 240 s clock, 4 of 4** | 5 / 3 |
| thyrea (clock only) | the clock, 4 of 4 | 141 / 127; routed 36 % / 35 % | the clock, 4 of 4 | 54 / 86; routed 22 % / 30 % |

**So the ridges now run out their clock with nobody broken, in every run.** Contact comes at about
120 s (docs/29 §1); N3 measured the break with the rules at 391-567 s on a copy run to 600 s
(7 of 8 broke). The shipped 240 s ends the sample inside the fight.

**Agincourt** (held out; `validate --pack` of 1415 staged at `9d36863`, classical beside it with
and without the two lines; 4 seeds; jobs 7064 on, 7068 off): **0 of 11 either way**. Moved:
English killed and wounded share 0.17 -> **0.26** (band 0.01-0.15: further out), French 0.06 ->
0.08 (0.35-0.85), ratio 0.16 -> 0.13 (4-100), prisoners 0.02 -> 0.01 (0.03-0.3); arrows per
archer 2.48 -> 2.55 (24-100); the English centre breaks in 4 of 4 either way. **Agincourt had 2 of 11 at `693c8c5`** (T3's
proof, docs/panel/heldout-693c8c5-proof.json: English K+W 0.11 and French prisoners 0.03, both
just in): both were lost between `693c8c5` and `9d36863`, and neither of today's two suspects
brings them back (0 of 11 without the classical switches; with hearing off, §4, every value the
same as with it): some third change of 12 or 13 December; not bisected (a request, §9). Held out: nothing is to be tuned to it.

**The ridge's clock: what the sources give, and the change for the scenario's owner.** The 240 s
is `[gallery] limit_s` and an `[[outcome.end]] after_s = 240` copied from the gallery window
(docs/research/thyrea/protocol.md says so for Thyrea: "D, reuse the drill's 240-second gallery
window"). No source gives a length for a hoplite contact in minutes: Thucydides 5.73.4 has the
Lacedaemonians "fighting long and stubbornly until the rout" (docs/42, the hoplite sheet, B);
Delium was ended by nightfall (Thuc. 4.96, docs/42); Herodotus 1.82 has the 600 at Thyrea fight
until three were left (docs/research/thyrea/README.md); docs/29 §9.5's "a minute and a half to
two minutes, not seconds" cites only "minutes" and the long pushing of Delium, and its figure is
the contact-to-break time the old rule gave (about 120 s to 193-231 s), not a source's. **The
clock was a number that fitted the old rule.** The ridges' end rules already say what ends the
fight (a side below 0.4 able); the clock is only a cap and should lie well past any break the
model gives. Change for the owner (the classical stream, N3's successor; K5 holds uncommitted
`walls_block` hunks in ridge-outcrop.toml, so the owner lands this with or after them), in both
`data/eras/classical/scenarios/ridge-open.toml` and `ridge-outcrop.toml`:

```toml
[gallery]
limit_s = 900          # was 240: the break with the classical rules comes at 391-567 s (docs/41 §11)

[[outcome.end]]
result = "time_limit"
after_s = 900          # was 240; a cap, not a band: no source gives the length of a contact
```

and docs/29 §9.5's sentence "the fight lasts a minute and a half to two minutes" should read
"lasts minutes, long and stubbornly (Thuc. 5.73.4); no source gives a figure". Thyrea's 240 s is
a sampling window by protocol and can stay; its record is a fight to near annihilation, which no
clock of minutes measures. The gallery cost of 900 s is about four times today's (a ridge run is
a few CPU-seconds a simulated minute).

## 4. Hearing on the packs nobody measured

`509f682` switched `HEAR_MOVE`, `HEAR_FOE_VOICE` and `CANOPY_LIGHT` on for every pack; O2
measured 1944, 1916 and 1973 (28 -> 30 of 44). Here the rest. **Off** = a copy of the pack with
the three at 0 in its `[params]`, **on** = the same copy unchanged; binary `9d36863`, 2 seeds
(4 for classical), `validate --pack` (jobs 7160-7174, 7279-7280). First a fingerprint of every scenario of
each pack, off against on (seed 1, 300 s, state; jobs 7072-7094): **all 20 scenarios read
differ**, in every pack, so the choice of what to run was by bands and cost, not by the
fingerprint.

| pack | scenario (seeds) | bands met off -> on | bands that changed status; what moved |
|---|---|---|---|
| napoleonic | maida-1806 (4) | 8/8 -> **5/8** | melee, British K+W, loss ratio: ok -> MISS (§2) |
| 1940 | haukila-night-cut (2), held out | 2/6 -> **3/6** | first Soviet shot at 264 m -> **4.4 m** (0-150: MISS -> ok); the road taken 0.50 -> **0.00** (0.6-1, MISS both); Finnish losses 0.33 -> 0.41 (0-0.1); the "time to the road held" is met both ways, at 6,855 s and at 10,800 s, the run's end when nobody holds it (a reading T4 should look at) |
| 1944-british | benouville-canal-bridge (2), held out | 3/12 -> **2/12** | PIAT bombs before the first vehicle kill 1.0 -> 0.0 (1-2: ok -> MISS); vehicles knocked out at the junction 0.5 -> 0.0; British K+W 36.5 -> 40.0 (3-12) |
| 1991 | eagle-troop-73-easting (2), held out | 0/5 -> 0/5 | US vehicles lost 18.0 -> 19.5; Iraqi armour 34.5 -> 34.0; first round through armour 251 -> 237 m; Iraqi gun rounds 80 -> 91 |
| 1415 | agincourt-centre (2), held out | 0/11 -> 0/11 | none: every value the same to the printed digit |
| classical | ridge-open, ridge-outcrop, thyrea (4; no bands) | — | ridges: the same ends and the same medians; Thyrea incapacitated 48/85 -> 54/86 |
| 1863 | vedettes x3 (no band read by validate); little-round-top-1863 and -real | not run | fingerprints differ; LRT is ~12 CPU-min a run (48 for both sides at 2 seeds): a request |
| 1982 | goose-green-darwin-hill (2), held out | 1/12 -> 1/12 | none; gap to the trenches while pinned 85 -> 61 m (90-500); A Coy and Tac HQ killed and wounded 36 -> 41 (12-24); Argentine K+W 9 -> 11 (25-60); surrendered 1.5 -> 0.5 (30-74) (jobs 7280 off, 7279 on) |
| 1879 | rorke-first-assaults | skipped (brief) | fingerprint differs |
| 1811, 1904, 1914 | barrosa, nanshan, göritten (no bands) | — | fingerprints differ; nothing to score |
| 1943-pacific | — | unchanged by construction | its `[params]` set all three on before `509f682` |

**Read together:** of the 54 bands scored here (14 met off, 11 on), hearing moves **5** across a
status line, 1 towards the record and 4 away; 3 of the 4 are Maida's, fitted under the old law
(§2); the two held-out battles it moves (Haukila, Bénouville) move one band each, one each way,
within the noise of two seeds. O2's 1944/1916/1973 panel (28 -> 30 of 44) and this table (14 ->
11 of 54, Maida's three included; 6 -> 6 of 46 without Maida) do not say hearing is wrong; they say the close-order nerve was fitted
on top of a perception law that hearing replaced. Keep it on; repair the formed body's
perception of its own files (§2, §8).

At Haukila the same switch makes the Soviet outpost fire first at 4 m instead of 264 m: the night
ski assault arrives unheard (the record's surprise, held-out band met) and then fails to take the
road at all (0 of 2 against 1 of 2). That is the shape O3's readiness rule was built for (docs/37
§10: a defender alert at t = 0 is the gap); its measure is O3's, with this as the off column.

## 5. `VEHICLE_LOST_IN_OBSCURANT`: the verdict

O2's rule (docs/37 §9.7): a vehicle that had a target in view keeps it only while a sight still
finds it through smoke, fog or the night edge. Off (0) against on (1) in a copy of the 1944 and
1973 packs, binary `9d36863`, 4 seeds (the Valley 2: one run is ~7 CPU-min); jobs 7137-7148.
Measured only where it can act: O2's fingerprint (job 6914) found the seven sampled battles with
clouds moved and Lanzerath, the raid, Omaha, Flers and Maida identical; Lanzerath and Brécourt
were run here as checks and are identical on every band. The 1944 infantry battles and drills
without vehicles cannot move (the rule is in `platform_senses`).

| scenario (seeds) | met 0 -> 1 | what moved (band) |
|---|---|---|
| kommerscheidt (4) | 2/4 -> 2/4 | German tanks lost 1.75 -> 2.50 (1-5, ok); median range of US rounds through German armour 277 -> 286 m (183-274, MISS both, held out); German men incapacitated 33.2 -> 44.0 |
| singling (4) | 6/7 -> 6/7 | US mediums lost 2.25 -> **3.50** (0-2, MISS both); German AFVs lost 1.75 -> 1.50; US men incapacitated 8.75 -> 13.25 (5-20); crewmen hit per tank lost 2.11 -> 2.50 (1.5-3.5) |
| la-fiere (4) | 2/3 -> 2/3 | first US round to strike a tank 155 -> **113 m** (25-60, MISS both, held out) |
| valley-of-tears (2) | 4/6 -> 4/6 | Israeli tanks out 12.5 -> 9.5 (5-15); Syrian 30.0 -> 26.5 (20-45); exchange 2.40 -> 2.79 (2-6); nearest perforation 601 -> **283 m** (0-46, MISS both); median 1,307 -> 1,364 m (300-915, MISS both) |
| lanzerath, brecourt (4) | 2/3, 0/5 both | identical |
| **total** | **16/28 -> 16/28** | |

**Verdict: switch it on** (docs/37 §9.7 for the rule; owner: the senses stream, O3). No band
changes status in 28; the two range measures it should move by its physics (a target lost in
the burst smoke is found again nearer) move toward their bands (La Fière 155 -> 113 m, the
Valley's nearest 601 -> 283 m); one moves 9 m away (Kommerscheidt's median). The one count that
moves away is Singling's US tank losses (+1.25 tanks a run, 5 of 28 tank-runs; already out of
its band, fitted): to be traced when the armour stream is back, not a reason to keep a
physically wrong continuation (a crew that kept a tank in view through a smoke screen it could
not see through). The smoke drill of docs/37 §9.4 was taken with the rule on and stands.

## 6. The other switches that landed off today, and their state

Listed, not measured here (each has an owner at work or a stated reason):

| switch | where | state at `b1049fd` | evidence; owner |
|---|---|---|---|
| `SUPP_LAW` (suppression by near misses) | rb-core person, pack `[params]` | off in every pack (`8e9e365`) | costs three bands and gains none because the doctrine does not use the hold (docs/27 §10, 18:34; docs/50); U2 (done), the next infantry agent for the hold |
| `I5_PLAN_PASSES` | rb-doctrine util.rs | **off** (`afbb9af`) | helps Omaha (platoon incapacitated 6.75 -> 4.25, MISS -> ok), worsens Darwin Hill (gap while pinned ok -> MISS; surrendered 9 -> 0.5): incomplete, to trace; I6 (done) -> I7 |
| `I5_GO_ON_SILENCED`, `I5_FIRE_ANSWER`, `I5_WITHDRAW`, `I5_FLANK_SAFETY`, `I5_POST_GIVES_UP`, `I5_ORDER_IN_FORCE` | rb-doctrine | on (`I5_POST_GIVES_UP` queued in the ledger, I32: to trace) | docs/31 §10.4, measured alone; panel 28 -> 30 of 44 (docs/panel/i6-*-a7e01e0.json) |
| `I6_LAUNCHER_WORKS` | rb-doctrine individual.rs | off | built, not measured; I7 |
| `WALLS_BLOCK_DEFAULT` | rb-data scenario.rs | **on** (`4dbe46c`), Little Round Top excepted with a reason | K5 (done): LRT-real loses three bands with walls blocking (charge 0.75 -> 0.25); the twin keeps its four; K6 |
| `[doctrine.<id>.supply]` (ammunition) | pack doctrine | absent = off in every pack | thresholds are round counts read for every weapon: tank battles move (Singling US mediums 2.25 -> 6.00); stays off until they are shares of a weapon's own load or a rifleman's only (docs/27 §10, 17:52); I7 (rate of fire by order) |
| `BODY_UNDERFOOT`, `CO_CONTACT_HOLD` | classical `[params]` (1415, 390bc inherit) | on (`bb17af4`) | §3: the ridges now end on their clock; Agincourt 0/11 either way |
| `CROWD_PRESS`, `CONTACT_SCREEN`, `CAV_SQUARE_ORDER` | `[params]` | off everywhere | N3 (done): the press never acts; the screen takes the opposite side of du Picq; the square costs Quatre Bras two bands |
| `READINESS`, `IDENT_BY_LIGHT`, `IDENT_BY_FRONT` | rb-senses, pack `[params]` | off (`f691106`) | O3 at work: Haukila, Bénouville, Rorke's Drift in three columns |
| `VEHICLE_LOST_IN_OBSCURANT` | rb-senses | off | §5: on |
| `SPENT_BY_ENERGY` | 1415 `[params]` | on in 1415 only | J1: queued for the firearm packs (docs/49 §7); not measured today |
| `frame_slope` (C12) | close-order | off everywhere | older; docs/29 §9.6 |

## 7. The ledger's count

docs/27 §4: "The count of queued and suspect rows is the run's measure of overfit; it should fall
wave by wave." Counted from the rows themselves (the state word of the last cell, as
`tools/ledger` reads it), at three commits:

| When | Rows | queued | suspect | queued + suspect | share |
|---|---:|---:|---:|---:|---:|
| `a4a10fd`, 12 Dec 00:00 | 205 | 48 | 29 | 77 | 0.38 |
| `1e4a04f`, 13 Dec 14:57 (the run resumed) | 240 | 50 | 31 | 81 | 0.34 |
| this pass's commit | 310 | 54 (+2 with no state word) | 41 | 95 (97) | 0.31 |

(The §1 table said 235 and 45 queued at `1e4a04f`, and 279 / 53 / 36 when this pass began: it was
behind the rows, and N27 and N29 lost their state word in N3's edit.)

**Today, by agent** (rows added; states changed): O2 resolved five queued rows to sourced (H1-H4,
H14: hearing and canopy light measured on one commit) and added two sourced; D4 added three
suspect (W11-W13: old fits now named with `fit_on`), one sourced, one general; I6 three queued,
four general; X2 seven sourced, two general; C2 five queued, one general, one sourced; E13 and
E16 eleven sourced, three suspect (B7 the British doctrine is the US one; B9 the canal as a wall;
B11); E15 four sourced, three suspect (the Waler, the bayonet in the hand, the Ottoman platoon),
one queued; E14 six sourced; U2 nine sourced, one queued (SUPP_LAW); this pass M1 (queued) and
M2 (suspect). **Resolved: 5** (all O2's, queued -> sourced). **Added: 11 queued, 10 suspect.**
Defects of the ledger itself: U2's P1-P6 and E14's P1-P6 share their IDs (two sections "8o");
N27 and N29 have no state word.

**The ten most likely overfits** are brought up to date in docs/28 §1. New at the top: the
close-order nerve constants fitted on Maida (N1, N4, N5), which a general change of perception
undid (§2). New in the list: the 1944 US tank opening range 1,400 m (G8), fitted on singling-lite
and taken by five packs' doctrines through `parent` (T4, docs/38 §15.2); the ridges' 240 s clock
(M2, §3). Left the list: the 1944 infantry numbers I1-I5 (one value for both armies since I2).

## 8. Switches that should move, with their evidence and owner

| # | switch or number | move | evidence | owner |
|---|---|---|---|---|
| 1 | `VEHICLE_LOST_IN_OBSCURANT` | off -> **on** (every pack) | §5: 16/28 -> 16/28; two ranges toward their bands; Singling US tank loss +1.25 to trace | senses (O3) |
| 2 | a formed body perceives its adjacent files' falls by touch and sight, whatever the noise | **new rule**, then re-measure `CO_DOWN_SHOCK` (N4) | §2: `HEAR_MOVE` alone takes Maida 8/8 -> 5/8, through `friends_fell_near` | senses (O3) builds; close order (N3's successor) measures Maida, Quatre Bras, the square drill |
| 3 | `HEAR_MOVE`, `HEAR_FOE_VOICE`, `CANOPY_LIGHT` | **stay on** | §4: 6 -> 6 of 46 bands outside Maida; the Maida loss is the fit's, not the law's | — |
| 4 | classical ridges' `after_s`/`limit_s` | 240 -> **900 s** | §3: 4 of 4 end on the clock with the classical rules | classical stream (after K5's walls_block hunks) |
| 5 | `BODY_UNDERFOOT`, `CO_CONTACT_HOLD` (classical, 1415) | **stay on**, but measured on no band | §3: Agincourt 0/11 either way; English K+W 0.17 -> 0.26 (further out); the ridges have no bands | N3's successor: N27/N29 need a state word ("queued") |
| 6 | the Haukila band "time from step-off to the road held" | **reading**, not a switch | met at 10,800 s, the run's end, when nobody takes the road (§4) | T4 (measures) |
| 7 | ledger IDs P1-P6 (two sections "8o") | renumber one | §7 | U2's or E14's successor |

## 9. What remains; requests

In order:

1. **Hearing on Little Round Top** (not run: over this pass's budget): little-round-top-1863 and
   -real, 2 seeds each side, about 96 CPU-minutes (the 1863 pack stands on the napoleonic and reads
   the same `CO_DOWN_SHOCK`). The copies are made by `~/.cache/rb-agents/G5/bin/stage.py REV PACK OUT --set
   PACK:HEAR_MOVE=0.0 ...` (a pack and its bases at REV; a `[params]` line set or dropped).
2. **The napoleonic panel with hearing on and off** (with the user, about 190 CPU-minutes): Quatre
   Bras and the cavalry drills read the same `CO_DOWN_SHOCK`; §2's rule should be built first, so
   that the panel measures the repair and not only the loss.
3. **Agincourt 2 of 11 at `693c8c5`, 0 of 11 at `9d36863`**, and neither the classical switches
   nor hearing brings the two back: a third change of 12-13 December moved a held-out battle; a bisection
   (seed 1-4, `validate --pack` staged at each commit: 5.2 CPU-minutes a seed) is cheap once the
   builds are free.
4. Done: `509f682` 4 of 8 and `78f111a` 8 of 8 on seed 2 (§2).
