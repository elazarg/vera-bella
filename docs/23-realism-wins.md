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

## 2. Brécourt: the stall at the trench entry, and trench fighting generally

**Fault** (scenario notes in `brecourt.toml`, round of 2026-12-10). The assault team stalls at
the western end of the trench: it bunches at the lip in a file, the men behind the first cannot
fire past him (friend-in-line refusals), the Germans throw ~5 grenades to every US one, and the
German nerve never goes (shaken 0 %).

**Diagnosis** (`rb trace --scenario brecourt --seed 2`). The final assault lasts ~9 s; the
clearing drill (`clear_drill`) then put every man but the lead pair in file in the cut behind
the leader, where only the front man can fire along a bay and one grenade takes several. The
Germans, below their parapet, saw an enemy lying at the lip a few metres off, but nothing in
the nerve model answered to that: the close-assault shock (STRESS_ASSAULTED_RATE) needs
evidence of an assault (men rushing at him, grenades), which stops as soon as the team is
pinned at the lip.

**Change kept.** A man holding a position (Defend order) gains stress from an enemy at grenade
range, whatever the enemy is doing: STRESS_ENEMY_CLOSE_RATE (0.005/s, T) × (1 − d/30 m)² for the
nearest hostile seen in the last 10 s, or heard firing and placed within CLOSE_HEARD_ERR_M (8 m,
D). His parapet does not lessen it (rb-senses `enemy_close`; Rowland 2006 via docs/03, Stouffer
1949: the enemy at close quarters is what breaks a defender, more than his fire). Commit below.

**Measured** (`rb xab`, 16 paired seeds, HEAD de80e33 → with it):

| | brecourt | raid-1916 |
|---|---|---|
| German gave themselves up | n/s | 4.2 → 7.4 (z 3.3) |
| attacker incapacitated | 9.12 → n/s | 25.8 → 23.3 (z −2.2) |
| defender incapacitated | 4.38 → n/s | 15.6 → 17.9 (z 2.1) |
| German rounds fired | 1281 → 1055 (z −1.7) | n/s |
| raid withdrew | — | 0.38 → 0.31 (n/s) |

**Tried and dropped.**
- The same stress on both sides (the attacker at the lip feels it too): Brécourt's team broke in
  75 % of 16 paired seeds instead of 50 %.
- Lip men: two of the clearing party along the lip abreast of the lead pair, kneeling and firing
  down into the bays (SS 143, 1917; Winters 2006), and the final rush spread along the lip
  instead of converging on the entry. No significant change at Brécourt (the lip men are
  grenaded and pinned in turn, trace seed 2); in the raid more Germans hit (15.6 → 20.0, z 2.0)
  but the party stayed in the trench past its signal (withdrew 0.38 → 0.12 with the stress
  change, raid band 0.5-1.0). Not committed.

**Still open at Brécourt.** The team still stalls at the entry (attacker takes the position 0 of
16; US incapacitated 9.1 of 13 against the band 2-8). The German grenade advantage is the core:
the defenders below the parapet throw at the men they see at the lip. Not yet traced: why the
attackers throw so few (whether their grenade needs a bay in sight, or their stocks). That is
the next thing to look at, with the German grenade stocks in the scenario.

**Grenades traced (round of 2026-12-10, later).** The US men carry 4 grenades each (the Germans
2-3), so stocks are not the cause. They throw few because: the entry grenade is thrown once per
man per order, only from 8-25 m, not when pinned, never from inside the cut, at most two per
point and none after the first burst; in the trench only the lead pair throws, and only at an
enemy at least 8 m off in the same bay (3 m round a traverse); otherwise `grenade_target` needs
a contact seen within 15 s and placed within 8 m, and a German crouched below his parapet is
not seen. The Germans in the cut see the US men at the lip and the entry and throw at them.
Trace seed 2: the team halted on the lip, outside the cut, could not see the Gruppe leader
(MP 40) crouched 5 m along the first bay, and he shot them: 15 hits at 4-8 m, none back.

**Changes kept** (doctrine only; grade and source at each constant):
- The pair rushing along a bay fires on the move at a visible enemy within CLEAR_RUSH_FIRE_M
  (20 m, D; FM 7-10 and FM 21-100: assault fire), instead of running past him unable to fire.
- The assistant leader goes last in the clearing roster (FM 7-10: he brings up the rear).
- A clearing spot is reached when the man is in the cut, not on its lip 1.5 m from the spot
  (`at_spot`); clearing and entry spots are the centre of the cut (`LinearWork::point_in`,
  `ground::step_into_cut`), not 0.1 m inside its far edge, where the 0.3 m arrival margin left
  men "rushing" on the lip.
- A man outside a cut grenades a defender in it whom he heard fire within the close-return
  window and placed within HEARD_GRENADE_ERR_M (4 m, D), if within his prone reach: the answer
  to a man firing from below a parapet is a grenade (FM 21-100).
- Prone throwing reach is scaled by the thrower's weapon handling everywhere it is checked
  (`prone_reach`): a wounded prone man retried an out-of-reach throw every step (274 refusals
  in seed 4).
- The final assault goes straight for the objective when the way to the entry would follow a
  wall higher than 1.5 m crossed more than 8 m from the objective (`wall_short_of`, D): in seed 2
  a rifleman ran north along the wrong side of the N-S hedgerow, held short of it by the kernel.

**Measured** (`rb validate --only brecourt`, 32 runs, HEAD a331694 → with all the above):
taken 0.00 → 0.00 (band ≥ 0.5), US incapacitated 8.75 → 8.66 (2-8), German incapacitated
5.41 → 4.78 (15-40), ratio 0.62 → 0.55 (≥ 2). No significant change. The traces show each fix
doing its work (seed 4: the team gets into the trench and kills the Gruppe leader, the MG 42
gunner and his number 2; seed 1: the cascade of shaken Germans who give up), but in most seeds
the team is still ground down at the entry by the Gruppe leader and the MG 42 crew at 2-13 m.
raid-1916 (16 runs): back out 0.06 → 0.44, prisoners 8.4 → 5.4, raiders' loss 0.42 → 0.44,
defenders incapacitated 22.2 → 17.4 (noisy). cqb (16 runs): duels and traverse unchanged; pair
88 → 81 %, pair-grenade 88 → 100 %, pair-supported 75 → 56 %, team 56 → 50 %, team-supported
69 → 62 %.

**Tried and dropped.** Grenade, then rush: no assault-fire pauses in the final assault until
6 s after the entry grenades burst (the team took 13-20 s over the last 20 m and came in one
at a time after the burst). Seed 2: the Gruppe leader killed at 1:33, US 7 / German 4
incapacitated, but the MG 42 gunner then shot the men at 9-14 m as before; not measured at 32 runs
(the queue was full); not committed.

**Still open.** The entry is a 4 m gate in the N-S hedgerow from an assault position behind it,
so the team arrives in file whatever the drill; the base of fire never suppresses the MG pit at
the trench's western end; the German 1944 doctrine's prone_throw_m (17 m) exceeds the M24's
prone reach (~15 m). Next: the approach (a second gap, or the team abreast along the hedge) and
the base of fire's target at the MG pit, rather than the drill in the trench.

## 3. Weather, light and barrel heat (realism survey)

A world now carries weather (`World::weather`: rain in mm/h; ground normal, dusty, wet or mud) and
the light can change during a run (`Light::change`: dawn or dusk, log-linear). Both default to
nothing, and MG barrel heat is weapon data, so a scenario without them runs as before
(fingerprint against 76e4647 identical 12/12). Code: rb-sim `kernel/weather.rs`,
`kernel/barrel.rs`. Data: `[weather]`, `[light_change]` (docs/11 §2.3); `barrel_hot_rounds`,
`barrel_cool_s`, `barrel_change_s` on a weapon. Already present and not redone: stoppages by
weapon type, fatigue in aim, black-powder smoke banks, night light levels and flares. Skipped as
not cheap: ammunition resupply runs, casualty evacuation. Commit be4253f.

| item | mechanism | grade, source | measured |
|---|---|---|---|
| Rain → flintlock misfires | +0.25 a pull at 4 mm/h, with the rain, at most 0.6 | D: Katzbach, Dresden 1813; Hughes 1974 | `drill-musketry-rain`, 6 seeds, dry → 6 mm/h: British rounds 188 → 160; British company broke 17 % → 33 % |
| Rain noise | 45 dB at 1 mm/h, +10 dB a decade of rate, added to the ambient | D | ~53 dB at 6 mm/h (words of command masked) |
| Wet and muddy ground | foot speed ×0.9 wet, ×0.65 mud | D: Pandolf 1977 | used in the rain and dawn drills |
| Dawn and dusk | ambient light log-linear over a set time | D: civil twilight 30-40 min | `drill-dawn-patrol`, 6 seeds, dark → dawn over 900 s: first shot 936 → 656 s; patrol broke the post 17 % → 83 % |
| Vehicle dust | a puff every 8 m on dusty ground, 12 m² a metre, settles in ~60 s | D: FM 17-10; Stokes settling | `drill-tank-dust`: transmittance of the sight line to the 300 m target 1.000 → 0.866 |
| MG barrel heat | hot past 250 rounds (BAR 200), cools with a 300-400 s time constant, stoppages ×10 when hot; quick-change barrels swapped in 7-8 s | C/D: TM-E 30-451; FM 23-45 | `drill-mg-sustained`: 1-2 barrel changes per 600 s; Lanzerath and hedgerow, 8 paired seeds: no metric with abs(z) > 1.6 |

Drills (training field): `drill-musketry-rain` (napoleonic), `drill-mg-sustained`,
`drill-dawn-patrol`, `drill-tank-dust`. Replay fields: `meta.light.change {from, to, from_s,
to_s}`, `meta.weather {rain_mm_h, ground}`, smoke key `k` kind 4 = dust (render/SCHEMA.md).
Open: the ×10 hot-barrel stoppage factor has no source; mud costs no extra energy; dust hides but
does not reveal the vehicle raising it.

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

## 5. Hougoumont: skirmish order (docs/07 §11.8)

The French stood formed 30-60 m behind the hedge because the pack had no open order: a formed body
could only stand in its ranks or break. A battalion's light company (`[formed.*] light`) is now
dressed 80 m ahead of the column as a chain of pairs (rb-doctrine `close_order::skirmish`,
`[doctrine.french.close_order.skirmish]`, all grade D). It halts on contact; each man goes to the
cover nearest his place and fires at will. It goes on by bounds after a quiet minute and falls
back 30 m at the run (`close`) when an enemy comes on within 50 m. The other companies are its
supports: they halt when they hear fire in front, lie down when rounds reach them, go on when the
front has gone quiet, and do not take the charge step meanwhile. A formed company in loose order
forms again when an enemy closes within 50 m. Men in loose order lie flat without cover and kneel
behind it. Paired on 7138af2:

- hougoumont-1815-wall (4 runs): attacker killed and wounded 0.50 MISS → 0.34 ok; loss ratio
  18.4 → 11.8; incapacitated attacker/defender 173/21 → 105/11.8.
- hougoumont-1815 (cut at 600 s, 2 runs): attacker killed and wounded 0.27 → 0.19; loss ratio
  3.5 → 13.4; the wood garrison is still not driven out (MISS: nothing sends the supports forward).
- Maida: fingerprint identical.

Open: ~60 % of French hits in the wall file fall on the supports 100 m inside the wood, overs from
the garden's fire, because tree trunks do not stop balls (only hedges do); the two men of a pair
do not take turns firing; the Nassauers have no screen. Replay: `units[k].formation =
"skirmish"`. Commits fee6707, 56494fb.

## 6. Smoke and WP rounds (1944), and Kommerscheidt at 60 min

A `[[munition]]` may carry `smoke = { kind = "wp" | "hc" | "nb39", grenades = PARAM }` (rb-core
`ShellSmoke`). Where such a round lands its small burster's fragments fly as for HE (a few
hundred fragments, 15-20 m, D) and the kernel calls `ObscurantModel::shell`; in rb-effects
`FieldSmoke` that puts round(grenades) grenade clouds of the kind with the existing smoke model
(WP: instant cloud of ~60 s; HC/Nb39: burning sources), scattered round the burst with
SHELL_SMOKE_SPREAD_M = 6 m sd (D). WP burns men within WP_BURN_RADIUS × √grenades (81 mm: 6.4 m).

| round | filling | grade |
|---|---|---|
| 81 mm WP M57 | ~1.8 kg WP, 4.5 M15 fillings | C |
| 75 mm WP M64 | ~0.9 kg, 2.0 fillings | C |
| 8 cm Wgr. 34 Nb | 2.0 Nb39 fillings | D |
| 7.5 cm Nbgr. | 1.5 Nb39 fillings | D |

No 60 mm smoke round: the US 60 mm M2 fired HE and illuminating in 1944; its WP round (M302)
came after the war (C, from the field-manual lists; not re-checked at a primary source).

Fire is still scripted (`[[fire]]`): hedgerow-company now has the battalion's 8 cm smoke on the
US wall, 300-1500 s, 4 rounds/min. 8 seeds, before → after (medians): US rounds fired 2409 →
864 (the defenders blinded), hit range 239 → 20 m (the assault reaches the wall), US
incapacitated 11 → 14, German 8 → 11, US surrenders 1 → 4; the wall still held in 8 of 8.
Open: German acid smoke modelled as Nb39 burning sources (no burst-type kind); shell clouds are
whole grenade multiples; no doctrine calls for smoke yet. Commit 198288b.

Kommerscheidt is validated over 60 min, as the gallery (`validation.toml` `[[run_limit]]`;
`rb validate` uses it unless `--limit` is given; commit ed69b62). Since the physique (docs/19)
the grenadiers need ~30 min to cross the slope, so 30-min runs ended as the village fight
began. ~128 CPU-s a run instead of ~64. 8 seeds, 30 → 60 min: village holds 1.00 → 1.00,
German tanks lost 1.75 → 1.75, US tanks lost 2.00 → 2.12, attacker incapacitated 19.4 → 45.2,
defender 56.1 → 64.9; every band ok.

## 7. Lanzerath: the loss ratio and the "friend in line of fire" refusals

**Fault.** After the observation fix (ec07721) the attacker/defender loss ratio went to ~18
(band 4-100, historical ~6: Wijers, 92 German against ~15 US over the whole day), with more
"friend in line of fire" refusals (8 runs: 226 → 273 a run).

**Who refuses, and is it right?** `rb trace --scenario lanzerath --seed 2` before the
observation fix (7529836), after it (2836fc7) and after the senses fix (8de6e53): 156, 196 and
244 refusals, all but 4 of 592 by German riflemen of the assault Gruppen (FJ 1-4, 2. and 3.
Gruppe most); 4 were by the US. By their units
(not traced man by man) they are men of the assault waves crossing the open pasture whose muzzle has a comrade of the
leading wave in front of it: the kernel refuses a shot through a comrade within 40 m whom the
firer sees in front of his muzzle (truth: his own sight picture, which is legitimate), and the
doctrine's own check (`friend_in_line`, by his friend marks) did not foresee it because his marks
of those comrades are a second or two old, or (since the senses fix) were last refreshed when
he could see them. The refusals are right in effect (a man does not fire through his comrade);
they cost the firer the decision step, and he then stays off that target a while
(`fire_refused`). They are not what moved the loss ratio: the extra refusals after the senses
fix come with a ratio back near history.

**Fix.** None to the refusals; the ratio came back with §1 (18.8 → 7.1 over 16 paired seeds).
Open: a German in the second wave could hold fire by himself instead of trying and being
refused (doctrine reading the comrades in front of him at the moment of the shot, as the kernel
does); it changes no result that matters here.
