# 20. Obstacles, mines and engineers

Wire, mines and the men who get through them, for any era with barbed wire or buried charges
(the 1916 and 1944 packs so far). Everything here is a mechanism with its parameters in the pack
(`engineering.toml`), the scenario (`[[map.wire]] kind`, `[[minefield]]`, a man's `tools`) and a
few constants in code, each with a grade and a source. Nothing scripts an outcome: a lane opens
when a man has cut through, a mine fires when a foot or a track passes over it and its fuze
works, and men slow, stop, go round or probe because of what they believe.

Code: rb-core `engineering` (types, the believed-route rule `mine_route`), rb-data
`engineering` (the pack file) and `scenario_eng` (scenario keys), rb-sim `scenario_eng` (laying
the mines, issuing tools) and `kernel/engineering` (the mechanisms), rb-doctrine `engineer`
(decisions), harness `export/engineering` (the replay). The kernel part is inert unless the
world has a wire belt with a kind, a mine, an engineer's tool or a measured crossing
(`EngState::on`): every run without them steps exactly as before (the 1916 raid's plain belts
keep their pass speed and are cut by every shell, as in docs/06).

## 1. Truth and belief (P3)

- **Wire** is terrain: `Obstacle` with an optional `WireSpec` (kind, height, catch chance,
  freeing time, cutting rate, lane width). Gaps are terrain mutations (`Terrain::alter_obstacle`),
  so with `[map] believed_maps = true` (set by any belt with a kind) each man's map has the gaps
  he has seen (in view within 200 m, docs/01 believed maps) or been told of (a lane report
  credits him with what the teller knew).
- **Mines** are not terrain. They live in `World::eng.mines` (position, type, field, state)
  and are never in an observation. What a man knows is `Belief::mines` (`MineMark`: a strip or a
  disc, and the cue: a sign read, a blast perceived, a mine found, told) and `Belief::lanes`
  (`LaneMark`: a lane believed clear).
- He learns of mines from (a) the signs of a marked field read within 60 m by day with a clear
  sight line (the whole field, as signed), or the mines themselves of a field laid on the
  surface (`surface = true`: a road necklace) within 40 m (`SURFACE_SEE_M`, grade D; cue `Seen`;
  a row is kept 1.5 m either side); (b) a mine going off within 40 m, or seen within 150 m
  by day: the ground within 20 m of it; (c) a mine he finds clearing; (d) a shout `Report::Mines`
  from a man who learnt it himself; (e) a scenario's `known = true` field (briefed). Of lanes:
  his own; the white tape of a marked lane of his side within 50 m in sight; a `Report::Lane`.
- A mark records whether he knows the mines for anti-tank mines (`MineMark::at_only`: a field
  of AT mines only, signed, seen, briefed or found): a man on foot then ignores it (a Teller
  needs ~80 kg), a vehicle's driver keeps off it (`believed_mined_by`, `mine_route_by`).

## 2. Wire

A belt of a kind (pack `[wire.<kind>]`, scenario `kind = "..."`; depth and pass speed default
to the kind's) acts on a man in it:

- **Crossing**: speed capped at 1 / `cross_s_per_m` (the old `pass_speed_mps` law).
- **Caught**: per metre crossed, chance 1 − exp(−`catch_per_m`·d) of being snagged; held
  (speed 0) for an exponential time of mean `free_s`. In uncut wire he stands (to pick his way
  through), so he is exposed and slow.
- **Cutters** (`Act::Engineer(Cut)`): kneeling at the edge, he cuts straight across at
  `cut_s_per_m / rate`; when he is out on the far side a gap `lane_m` wide opens where he went in.
- **Bangalore** (`PlaceBangalore`): prone at the edge for `place_s`, then the torpedo lies
  across the belt from his edge; it fires `fuse_s` later at its middle (the munition's burst and
  fragments on everyone near, through rb-effects `detonate_with`), opens a gap `gap_m` wide if
  its length reaches across the belt (else logs "bangalore short"), and sets off the mines within
  `mine_clear_m` of it. It **misfires** with chance `misfire_p` (1944: 0.15, grade D, no rate
  found; at Omaha Lambert's igniter failed and Schwartz re-primed it [OB]): logged, it lies there
  unfired (`Charge::failed`). The placer, or an engineer within 30 m whose mate who placed it is
  down, waits `MISFIRE_WAIT_S` (30 s, D) for a hang-fire, goes back to it (crawling under fire),
  fits a new igniter (`EngAct::Reprime`, prone, `reprime_s` 20 s, D), shouts "get down" and gets
  back as before; it fires `fuse_s` later, and may misfire again. He leaves the dud if he knows
  a gap within `GAP_NEAR_M` of it (the breach is made), and does not re-prime it while friends he
  sees are within `MISFIRE_CLEAR_M` (20 m, D) of it (Omaha seed 1 without these rules: a dud
  re-fired 9 m from the other torpedo's gap hit nine men going through it). A pack without `misfire_p`
  (1916) never misfires.
- **Shells**: a round of area fire bursting in a belt of a kind opens a gap `wire_gap_m` wide
  with chance `area_m2 / (gap × depth)` (`[[shell_cut]]`): the ground of wire one round cuts.
  1916: [SS98] asks ~6 rounds of 18-pdr a yard of front at 1800 yd for a belt ~10 yd deep, i.e.
  ~1.4 m² a round (grade C). A munition not listed, or a plain belt, cuts with every round (as
  before).

Parameters and sources: `data/eras/1944/engineering.toml` (double apron after the Seabee manual
[B], concertina and low wire [D]); `data/eras/1916/engineering.toml` (German belt 3-5.5 yd deep
[AWM, B], Somme belts ~30 yd [OH via secondary, C]). The crossing, catching and cutting rates
have no source found (grade D estimates: 1-3 man-minutes a metre of depth for a hand-cut lane).

## 3. Mines

A `[[minefield]]` (strip from/to, depth, side, `marked`, `known`, `surface`, `row`,
`mines = [{type, count}]`) is laid at setup from its own random stream (uniform in the strip),
or with `row = true` at even intervals along from-to (a necklace, a daisy chain). A mine type (`[[mine]]`) has a
class (AP / AT), an effect, `trigger_w_m`, `fire_p`, `fire_kg`, and for bursts a `munition`.

- **Encounter**: a man's step whose path passes within `trigger_w_m / 2` of a live AP mine,
  weighing (body + load) at least `fire_kg`, is decided once per (man, mine): fires with
  `fire_p`. For a field of density ρ this gives P(meet) = 1 − exp(−ρ·w·L) over a path L (the
  usual encounter law; w ~0.25 m for a Schu-mine lid, ~0.15 m for S-mine prongs, docs/20
  derivation, grade D). A vehicle's tracks (its Track components' lateral positions, or the hull
  edges) over an AT mine within `trigger_w_m / 2`: one decision per (vehicle, mine).
- **Blast** (Schu-mine): the man on it is wounded in a leg at AIS `foot_ais` through the docs/17
  wound model (`BodyModel::apply_wound`: a given severity, a traumatic amputation at 3), then the
  munition's small burst on those beside him.
- **Bounding** (S-mine): the burst `delay_s` (4.5 s [TME]) later, ~1 m up, with its ball load
  (`S-mine 35 burst`: lethal radius ~20 m, casualties to 100 m [TME]).
- **Track** (Teller): the track component nearest the plate destroyed (a mobility kill), the
  vehicle stopped; one crewman wounded with chance 0.2 (docs/13).
- Every firing is heard (`Sound`, `Stimulus::Blast`), logged (`Event::Detonation`, `Hit`), and
  marks the ground for those who perceive it (§1).

## 4. Men and mines, men and wire (rb-doctrine `engineer`)

Every man, on his beliefs:

- Caught in wire: works himself free (no other act).
- His way crosses uncut wire of a kind with no gap he knows of: halts `WIRE_HALT_M` short of it
  and waits up to `WIRE_WAIT_S` (300 s, T) for a gap, then picks his way in. A gap he knows is
  taken (`Terrain::obstacle_detour`, unchanged).
- A place he is sent to (a bound, an objective) that he believes mined is not taken: the
  nearest clear place within 40 m instead (rings a metre apart, the point nearest him).
- His way crosses ground he believes mined: through a lane he believes in if it is not much
  longer; round the end of the mark if that is at most 1.6 × the direct way; else he halts 3 m
  short (`mine_route`). Into a lane he goes by its mouth, then along its axis: more than
  `LANE_AXIS_M` (0.3 m) off it, he steers back onto it 2 m on; in a lane, his way out is the end
  nearer his goal. A way is planned only through a lane's inner part (`LANE_KEEP_M`, 0.15 m in
  from its edge); where he stands, a quarter metre outside it still counts as in it.
- A tank's driver (rb-doctrine `tank`, the commander's belief) does the same with every mark,
  anti-tank ones included: round mines he has seen if that is short, else he halts ~7 m short
  (`MINE_HALT_EXTRA_M`).
- On ground he believes mined: freezes `FREEZE_S` (10 s), then probes his way out (forward if
  that is not much longer than back) at the probing rate, prone.
- First learning of mines himself (a blast, a find): shouts "Mines!" (`Report::Mines`), once
  for that ground: not for a mark inside ground he has shouted already, and not when he has
  heard it shouted (a shout about ground he already believes mined marks his own mark told; a
  shout he could not make out within 10 s of a blast he perceived counts as "Mines!"). The man
  nearest the blast shouts first: one who sees k mates nearer it waits k × `SHOUT_DEFER_S` (3 s,
  D). (A shout in the blast's own second is drowned by it, so the next man shouts.)
- A casualty on ground he believes mined lies still (the kernel refuses him clearing work).
- Probing out of mined ground, an ordinary man knows his own path (a believed lane), but it is
  not logged as a lane nor shouted: only an engineer's lane is (`Lane`, the replay's `lanes`).

An **engineer** (billet trait `engineer`, role `Engineer`) with tools, whose order's way crosses
a belt with no known gap within 40 m: goes to its edge (quick, or rushing under fire), places a
Bangalore and gets 12 m back and lies down, or cuts through; with a detector or a probe, at
ground he believes mined: clears a lane to its far side (`Sweep` upright at the detector's
rate, `Probe` prone), lifting what he finds (`lift_s`), and tapes it if he carries tape. Then he
shouts the lane (its width as cleared). That is the "reduce" of a breach; suppress, obscure and secure are other units'
orders (support by fire, smoke, a team through first) in the scenario's plan, so the period
drill (SOSRA in modern terms) is composed, not coded.

Kit weighs: each tool's `mass_kg` is added to the man's carried load and role load (docs/19).

## 5. Tools (1944)

| tool | key figures | grade, source |
|---|---|---|
| wire cutters | rate 1 (the kind's cut_s_per_m) | D |
| Bangalore torpedo M1A1 (2 sections) | 1.52 m sections, gap 3.5 m, place 40 s, fuse 15 s, 11.8 kg | B [OSI], FM 5-250 gap; times D |
| SCR-625 detector | lane 1.5 m, 0.04 m/s, finds metal 0.85 / wooden 0.05, lift 60 s, 3.4 kg | B lane [TTT]; rate D from 100-200 m²/h; C wooden mines |
| probe | lane 0.9 m, 0.02 m/s, finds 0.95, lift 60 s | B lane [TTT]; D |
| marking tape | 2 kg | D |

## 6. Drills (1944 pack)

| scenario | what | bands (validation.toml) |
|---|---|---|
| drill-wire-cutters | an engineer cuts a lane through a 3 m double apron, the squad goes through | see §9 |
| drill-wire-bangalore | the same with a Bangalore | see §9 |
| drill-mine-lane | an engineer sweeps and tapes a lane through a marked field 40 m deep, the squad passes | see §9 |
| drill-mine-blunder | a squad walks into an unmarked field of S- and Schu-mines | see §9 |
| drill-tank-mines | two Shermans in column drive into a buried, unmarked Teller belt across a track | none (read the replay) |

## 7. Battle: Omaha, Dog White (omaha-dog-white)

Sources: Omaha Beachhead (War Department Historical Division 1945, CMH 100-11) pp. 55-61 and
99-103 [B]; the C/116th combat interview (as transcribed on dday-overlord.com) [C]. A platoon of
C/116th at the timber sea wall; a double apron along the promenade road; 150 yd of flat marsh;
a 40 m bluff with signed minefields either side of a fold; five riflemen in pits on the crest
and a flanking MG 42. Lambert's Bangalore (fired by Schwartz) made one gap; the company went up
"feeling for mines" in a narrow column, no mine casualties, ~5-6 lost wall to crest of ~180,
the crest 35-50 min after leaving the wall. See the scenario file for the simplifications.

## 8. Replay fields

The replay JSON gets an `engineering` object (written only when the world has engineering):

- `wire`: `[{belt, kind, a:[x,y], b:[x,y], depth_m, height_m}]`, belts with a kind (index
  `belt` into `obstacles`, which the replay already writes).
- `gaps`: `[[t, belt, along_m, width_m, how, x, y]]`, each gap as it opens (`how`: "cutters",
  "bangalore", "shell"; "bangalore short" with width 0: a torpedo too short for the belt).
- `caught`: `[[t, until, person, x, y]]`, a man held in wire from t to until.
- `minefields`: `[{field, label, a, b, depth_m, side, marked, surface, shown_from,
  known:[[t, side]], mines:[[x, y]]}]`, only fields some side came to believe in or in which a
  mine fired; `shown_from` is the first such time (draw from then); `known` lists when each side
  first believed in it; `surface` true for mines laid on top of the ground, whose positions are
  then in `mines` (in plain sight: draw each; empty for buried fields).
- `mines_fired`: `[[t, x, y, type, person, vehicle]]` (person / vehicle −1 when none).
- `mines_found`: `[[t, x, y, person]]`, mines lifted by a clearing man.
- `lanes`: `[[t, ax, ay, bx, by, width_m, side, marked]]`, lanes cleared through mines (marked
  = taped).
- `charges`: `[[t, fires_t, ax, ay, bx, by, person]]`, a Bangalore placed at t across the belt
  from a to b, firing at fires_t; a re-primed one appears again with the new t and fires_t
  (person: who re-primed it).
- `misfires`: `[[t, x, y, person]]`, a Bangalore that failed to fire when due (at its near
  end; person: who placed it). Draw the charge as lying unfired from t until its next entry in
  `charges`.
- `work`: `[[t, person, what, start, x, y]]`, engineer work begun (start 1) or ended (0):
  what = "cut", "place", "probe", "sweep", "clear", "reprime".

Mines nobody knows of and that never fired are never written. Explosions are also in the
existing `events` (Detonation) and hits.

## 9. Results

Runs of 2026-12-10 (`rb validate --only ...`; drills 12 runs, Omaha 8 runs at 3600 s on 5cf08dc with the smoke contrast of 4aa96e7, 1916 drill 4 runs).

| scenario | metric | value | band | |
|---|---|---|---|---|
| drill-wire-bangalore | first_gap_s | 84 (84-90 with misfires, 476f0ad-ef889b0) | 60-240 (D) | ok |
| drill-wire-cutters | first_gap_s | 302 | 180-600 (D) | ok |
| drill-wire-cutters | crossed_share | 0.71 | 0.6-1 (T) | ok |
| drill-mine-lane | first_lane_s | 1154 | 900-2700 (D) | ok |
| drill-mine-lane | mine_casualties | 0.50 → 0.00 (ef889b0) | 0-0.3 (D) | ok |
| drill-mine-blunder | mine_casualties | 1.25 | 0.5-4 (D) | ok |
| drill-wire-shelling-1916 | gaps_shelled | 29 | 15-60 (C) | ok |
| drill-wire-shelling-1916 | crossed_share | 1.00 | 0.75-1 (T) | ok |
| omaha-dog-white | gap_opened | 1.00 | 0.7-1 (B) | ok |
| omaha-dog-white | mine_casualties | 0.00 | 0-0.5 (C) | ok |
| omaha-dog-white | crossed_s | 723 | 600-1800 (C) | ok |
| omaha-dog-white | attacker_incapacitated | 9.9 | 0-6 (C) | MISS |

What the runs show:

- **Bangalore.** The engineer places it in about 40 s and it fires 15 s later. The squad, halted 20 m short and lying down on the shout, takes no harm. The squad goes through the 3.5 m gap within about 2 minutes.
- **Cutters.** The engineer cuts a 1 m lane through 3 m of double apron in about 4 minutes of kneeling work. A file 10 m apart is 120 m long, so its tail is still short of the belt when the head reaches the objective; that is why the crossed share is 0.7.
- **Mine lane.** A detector team takes about 19 minutes to sweep a 1.5 m by 40 m lane. Before 476f0ad a mine fired under one man in two runs: a man past the lane's middle took the end behind him as its "mouth" and walked off its side toward his goal, froze, probed out (logged as a lane), re-entered and looped; and a man bound for a point beyond the lane walked its last metres 0.8 m off its axis, inside the believed lane but outside the 0.75 m swept band (seed 8). Now the way out of a lane is its end toward the goal, men walk its axis, and ways are planned 0.15 m inside its tape: 0 mine casualties in 12 runs, one lane logged a run (the engineer's).
- **Blunder.** The first Schu-mine stops the file. Everyone within sight or earshot believes there are mines, and about 1.25 men are hurt before they have probed out. "Mines!" was shouted by 7-9 men at once after every blast (seeds 1, 3); now by the nearest man, and by the next one when the first shout is drowned by the blast (1-2 shouts a blast). A man hurt on mined ground re-started probing every 0.5 s (894 probe starts in seed 3); now he lies still (57).
- **Misfires** (476f0ad). With `misfire_p` 0.15 a Bangalore fails about one time in seven; the placer waits 30 s, goes back and re-primes it (~70 s lost). Omaha seed 1 showed the danger: a dud re-fired 9 m from the other torpedo's gap hit nine men going through; now a dud next to a known gap is left, and none is re-primed with friends within 20 m.
- **Tellermines** (drill-tank-mines, seed 1). The lead Sherman runs onto the belt at 35 s: both tracks broken (`mines_fired` with vehicle 0, `pstat` components X), it stops dead; the second tank's crew see the blast 20 m off and halt short. La Fière: see docs/21 §6-7.
- **1916 shelling.** 600 rounds of 18-pdr on 100 m of belt cut about 29 separate 2 m lanes, and the section finds one.
- **Omaha.**
  - Both Bangalores fire at about 63 s and the gap is always blown.
  - Mines cost nothing: the signed fields are seen and the platoon goes round them by the fold.
  - Trace of the casualties (before 4aa96e7): 891 of 1214 rounds of the flanking MG 42, and every one of its hits after ~370 s, went at prone men 650 m off behind the sea wall, on lines of smoke transmittance ~0.15. It was aimed fire at tracked men, not area fire: once a man was tracked he stayed seen through any smoke above SMOKE_OPAQUE whatever his range. Now a man seen through smoke needs an apparent contrast C0·T above a threshold that rises as his angular size falls (Koschmieder; Blackwell 1946 and Ricco's law; rb-senses `smoke_contrast_seen`), so a prone man is lost in thin smoke beyond ~200 m while a near one is still seen. On 5cf08dc, 8 runs: incapacitated 13.0 → 9.9, crossed_s 753 → 723, success 12.5 % → 25 %.
  - The toll is still about 1.6 times the historical one: ~3 men a run on the open beach in the first two minutes (the MG at 570-650 m before the smoke builds, riflemen at 280-360 m) and ~3-4 on the crest from the pits' riflemen and MP 40 at 20-60 m. Packing the platoon against the wall (placement y 60-67) was tried and was worse in every metric (8 runs: incap 11.6, crossed_s 502, success 0 %), so it is not used.
  - The attack now reaches the crest in most runs and takes the objective in about a quarter to a half of them (1,500-3,150 s). Where it holds, one German rifleman (or two) is still unhurt in a pit 40-50 m from men consolidating on the crest; nobody clears him, and the outcome needs no able defender within 120 m.
  - Consolidation, clearing and the base of fire (later on 2026-12-10, 12 runs at 3600 s; before on 1549f87, after with these changes). What the 12 per-seed logs showed before: of ~9.6 men lost a run, ~1.3 fell to the flanking MG 42 on the beach, ~0.7 to the pits at 250-360 m, ~5.3 at the crest pits at 20-60 m, and ~0.7 to their own side "at 0 m". The changes:
    - **Fire at the muzzle** (rb-sim kernel, friend in the line of fire). A comrade lying across the line just in front of the shooter, his box over the muzzle point, was not counted in the way (the check took his axis points beyond the muzzle only), and the round struck him at the muzzle: an assistant BAR man hit his ammunition bearer 7 times in 90 s (seed 2). Body points up to 0.3 m short of the muzzle now count. Own-side casualties 0.67 → 0.25 a run.
    - **"Done" means the assault** (platoon, `Report::Complete`). The wire team's report that its move to the road was done reached the platoon leader as the platoon left the wall, and he took it for the crest taken: the whole platoon was ordered to consolidate on the crest at ~2:20 and the squads walked up 280 m at the quick time to their places in the line (7 of 12 runs). A squad's report now counts only when its leader is believed within 25 m of the objective of the assault order it holds. The squads now go up by fire and movement: crossed_s 669 → 840 s.
    - **Mopping up** (platoon `mop_up`): consolidated on the objective, the platoon leader sends one squad at a time at the nearest position he believes the enemy still holds within 150 m of it (`clearing::CLEAR_REACH_M`), and takes it back into the line when its leader reports the assault done, the enemy is no longer believed there, or after 10 min.
    - **No round left** (individual `give_up`): a man holding a position with no round for either weapon and no grenade gives himself up when the enemy is on him, whatever his nerve, unless he can get away along the work (Shils & Janowitz 1948: surrender once the means of resistance were gone was accepted in the Wehrmacht's own units; grade C).
    - **The base of fire bounds forward** (platoon `displace_base`, FM 7-10 1942/1944, grade C): once every assault squad leader is `base_displace_m` (100 m) nearer the objective than the base, it is ordered to a place ~30 m behind the rearmost of them from which the objective is in view, not on ground believed mined, at most every 90 s, until the fire is shifted. The squad leader passes such an order on under fire too (a full briefing waits for the fire to stop, and the beach was never quiet).
    - **A successor on a taken objective reorganizes** (platoon `make_plan`): a platoon sergeant taking over with squad leaders already within 15 m of the objective consolidates instead of launching the plan again.
  - Result (12 runs, seeds 1-12): incapacitated 9.58 → 9.42 (MISS, band 0-6), success 25 % → 17 % (3 → 2 of 12), crossed_s 669 → 840 s (ok), defenders incapacitated 3.2 → 2.3. The losses did not fall: the crest losses (~5 a run) come before the objective is reached, while the assault squads bound and lie 40-60 m below the pits, and the riflemen in them shoot them one by one; consolidation (and so mopping up) is reached in few runs. The base of fire was ordered forward in 4 of 12 runs, once each, then the shift stopped it. A rule "the assault goes in at once when men go down at the assault position" was tried and changed no run (the squads were hit before they reached it) and is not kept.
  - The same platoon code in hedgerow and bocage, paired on seeds 1-12 (1549f87 against these changes, 1800 s): hedgerow held 12/12 → 12/12, US incapacitated 8.33 → 7.92 (paired difference -0.42 ± 0.78 s.e.), German 0.92 → 1.25 (+0.33 ± 0.41); bocage broken 3 → 4 of 12, US 12.00 → 11.67 (-0.33 ± 1.27), German 20.25 → 20.58 (+0.33 ± 1.88). No change beyond the noise.

Open issues:

1. Omaha: casualties ~9.4 against 0-6, success 17-25 %. Mopping up, surrender without rounds and the base's bound forward now exist (above), but the losses come earlier: ~5 a run at 20-60 m from the crest pits while the assault squads bound up the last 60 m and lie below them, ~1.3 to the MG 42 on the beach before the smoke covers it. Leads: (a) the base of fire is placed on the open beach 64 m behind the wall (`Ground::support_position` weighs the view from the objective only, not the flanking MG) and, once the fire is shifted, no longer moves; (b) the 2nd assault squad's objective, 35 m to the side of the crest point, lies past the west minefield's corner, and its leader often halts at the field's edge; (c) a squad leader still cannot brief a new order under fire except a base's displacement. A "go back for rounds" reflex (tried before) and an immediate assault on losses at the assault position (tried here) were dropped.
2. (fixed, ef889b0) The swept lane's casualties; (fixed, 476f0ad) the probing loop and lanes logged by ordinary men; (fixed, ef889b0) the repeated Mines shout; (476f0ad) Bangalore misfires and the re-prime drill; (476f0ad) Tellermines under tracks in drill-tank-mines.
3. The misfire rate (0.15) is an estimate: no wartime figure for the M1A1's igniter was found.
4. A tank that has seen a mine blast near it stops where it is; it does not back out along its own tracks, and nobody clears the mines for it.
5. La Fière's necklace is never reached: the 57 mm stops the lead tank ~375 m out (docs/21 §7).

