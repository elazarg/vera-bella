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
  so with `believed_maps = true` in `[map]` each person's map includes the starting geometry
  and the later changes they observed. A report adds a separate `LaneMark` with the route
  as understood. The listener receives no other part of the sender's map. See the
  [paired observations](61-personal-maps.md).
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
- **Shells**: the cuts of area fire in a belt of a kind add up (X2, 2026-12-13). The belt is
  taken as strips of front `wire_gap_m` wide; a round bursting in a strip cuts `area_m2 /
  wire_gap_m` metres of its depth (`[[shell_cut]] area_m2`: the ground of wire one round makes
  passable); when a strip's cuts reach the belt's depth, a lane `wire_gap_m` wide opens there. A
  rate is thus rounds per metre of front, as [SS98] states it (~6 rounds of 18-pdr shrapnel a
  yard of front at 1800 yd for a belt ~10 yd deep, i.e. ~1.4 m² a round, A). Before, each round
  opened a whole lane with chance `area_m2 / (gap × depth)`, which made lanes out of scattered
  rounds. Rates by munition and fuze: §10 (1916 HE 0.1, 1944 105 mm HE 1.5, both D). A munition
  not listed, or a plain belt, cuts with every round (as before).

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
| SCR-625 detector | lane 1.5 m, 11 m² a man-hour of the party (up to 11 men), night 0.67, finds metal 0.95 / wooden 0.05, lift 60 s (alone), 3.4 kg | B lane [TTT]; B rate FM 5-34 T.19 (§10-§11); C wooden mines |
| probe | lane 0.9 m, 5 m² a man-hour of the party (up to 11), night 0.67, finds 0.95, lift 60 s (alone) | B lane [TTT]; B rate FM 5-34 T.19; D find |
| marking tape | 2 kg | D |

## 6. Drills (1944 pack)

| scenario | what | bands (validation.toml) |
|---|---|---|
| drill-wire-cutters | an engineer cuts a lane through a 3 m double apron, the squad goes through | see §9 |
| drill-wire-bangalore | the same with a Bangalore | see §9 |
| drill-mine-lane | an engineer sweeps and tapes a lane through a marked field 40 m deep, the squad passes | see §9 |
| drill-mine-blunder | a squad walks into an unmarked field of S- and Schu-mines | see §9 |
| drill-mine-probe-path | a lane party of 11 (an NCO, ten engineers, one probe) probes and tapes a 0.9 m footpath through a marked field 100 m deep, by day (X1) | §14 |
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


## 10. The engineers' numbers against the sources (agent X1, 2026-12-12)

Every engineering number the model uses, against the sheets written on 2026-12-11/12 (docs/42
§26 "Engineers' tasks as times and rates", §4 "Wire and shells", §16 "Trenches"). The ratio is
model / source (above 1: the model is faster or stronger than the manual). "After" is this
commit's value.

| number | where | model before (grade) | source value (page) | ratio before | after |
|---|---|---|---|---|---|
| probed lane, party rate | 1944 `[[tool]] probe` | 0.02 m/s over 0.9 m = 65 m²/h for one man (D) | 4.5-6.3 m² per man-hour of the party: footpath "by probing" 16-22 man-h per 100 m (FM 5-34 1962 T.19 p. 70; A 1962, B for 1944) | 10-14 | `m2_per_man_h` 5 (B), `party_max` 11, `night_factor` 0.67: 1.0 |
| detector lane, party rate | 1944 `[[tool]] SCR-625` | 0.04 m/s over 1.5 m = 216 m²/h for one man (D, "100-200 m²/h a team", IEEE Spectrum) | 9.3-13.5 m²/man-h: "by detector, assisted by probing" 27-33 man-h per 100 m of a 3.65 m lane (FM 5-34 1962 T.19) | 16-23 | `m2_per_man_h` 11 (B), `party_max` 11, night 0.67: 1.0 |
| a man probing his own way (bayonet) | rb-sim `PROBE` (was `PROBE_MPS`) | 0.03 m/s over 0.9 m = 97 m²/h (D) | as the probed footpath, alone | 15-22 | 5 m²/man-h (B), alone, night 0.67: 1.0 |
| lane party size | tool `party_max` | one man (implicit) | "one noncommissioned officer, eight prodders who also mark mines found, and two lifters" (FM 5-31 1943 para 43.12, A) | — | 11 (A for the probe, C for the detector) |
| night | tool `night_factor` | none | "Night work is two-thirds as effective as day work" (FM 5-35 1941 T.XCI p. 209, digging, A); +50 % labour at night (FM 5-34 1962 pp. 79-80, clearing and entrenching, A) | — | 0.67 (C: applied to lane clearing by analogy; T.19 is for "average conditions of visibility") |
| detector operator relief | — | none | ≤ 20 min continuous (FM 5-31 1943 para 44.13, A) | — | inside the party rate (the relief is in the party) |
| lifting a found mine | tools `lift_s` 60 s, bayonet 30 s | D | no time found (docs/42 §26) | — | unchanged, D, for a man alone; with a mate at the lane the lift is inside the party rate (the lifters take it; X2: no pause) |
| Bangalore gap | 1944 tool `gap_m` | 3.5 m (B, FM 5-250 via Wikipedia) | ~3 kg/m opens 3-5 m (PDAW-36 p. 105, A); 2 lb/ft clears 10-15 ft (FM 5-25 1959 para 17, A); the law L/m = W²·c·d (PDAW-36 para 76) gives 3.8 m for 2.7 kg/m | 0.9 | 3.5 kept, the law in its source |
| Bangalore gap 1916 | 1916 tool `gap_m` | 3.0 m "as the 1944 M1A1" (D) | the same law for 1.85 kg/m of ammonal (taken as TNT): 3.1 m | 1.0 | 3.1 (C) |
| Bangalore placing | tools `place_s` 40 s (1944), 90 s (1916) | D | none for a torpedo; a ready line charge on a wall: 5 min, 3 men (PDAW-36 pp. 68-69, A); a Bangalore footpath through a minefield 3.5-4.5 man-h per 100 m (FM 5-34 T.19) | — | unchanged, D (one man pushing one torpedo is not the German wall charge) |
| Bangalore fuse | tools `fuse_s` 15 s / 20 s | D | safety fuse burns ~40 s a foot, 131 s/m (FM 5-25 1959, A): 15 s is 0.11 m of fuse; no length stated for the M1A1 drill | — | unchanged, D |
| misfire | 1944 `misfire_p` 0.15 | D | none found | — | unchanged, D |
| hand wire-cutting | wire kinds `cut_s_per_m` 45-120 s/m | D | none in any manual reached; one case: a gap cut in ~40 min through a gully "choked" with wire, Puys 1942, under fire (ATB, C as cited) | — | unchanged, D |
| crossing, catching, freeing in wire | wire kinds | D | none | — | unchanged, D |
| wire cut by 18-pdr HE, 1916 | 1916 `[[shell_cut]]` | 1.4 m² a round (C: [SS98], which is shrapnel's rate) | 0-0.2 m² a round before the No. 106 fuze: "practically no effect" (June 1916 notes, AWM RCDIG0000613, A-); "comparatively valueless" (Hist. Min. Munitions X pt II p. 5, B); shrapnel 1.4 (A) | 7-∞ | 0.1 (D, from the A quotations) |
| wire cut by 105 mm HE, 1944 | 1944 `[[shell_cut]]` | 8.0 (US), 7.0 (German) m² a round (D, "scaled from the 18-pdr", i.e. shrapnel) | no 1944 rate: "poor ... extravagant use of ammunition" (FM 6-40 1945 par. 18, A); French 1917 instantaneous HE 75 mm 0.6-1.25, 155 mm 2.1-5.0 (AWC Doc. 696 T.I, A) | ~5 | 1.5 both (D, between the French 75 and 155) |
| mine laying | — | not a run's act (fields are laid at setup) | ~800 man-s a mine for the party (FM 5-31 1943 para 33.10; FM 5-34 1962 T.16, A) | — | not built (§11 states the key) |
| digging | — | not a run's act (holes are given: `foxhole_cover_m`, trenches) | Table XCI (FM 5-35 1941): hour by hour, three soils; small tool 0.67; prone "fair protection" in ~10 min | — | designed, not built (§12) |
| charges against walls | — | none (no breaching charge in the model) | P = R³KC (FM 5-25 1959 para 125, T.X); L = W³·c·d, line L/m = W²·c·d (PDAW-36) | — | not built (§11) |

Sourced now: the two lane rates and the bayonet's, the party size, the Bangalore gaps (checked by
the law), the shell rates' order of magnitude (from quotations, still D in value). Estimates still:
hand cutting, wire crossing and catching, lifting a mine, placing and fusing a Bangalore, its
misfires, the 1944 shell rate. What would source them: a hand wire-cutting rate in a 1914-1945
manual or an Engineer Board trial (not reached: docs/42 §26 "Not reached"); the M1A1's drill in TM
9-1375 or FM 5-25 (1943/1945); after-action reports of the 121st/146th Engineer Combat Battalions
at Omaha; the US Engineer Board wire tests of 1943-44 for the shell rate.

## 11. The general form of a task (X1, X2; 2026-12-12/13)

What is built (rb-core `TaskRate`, rb-data `engineering`, rb-sim `kernel/engineering`):

- **A lane cleared by hand is a task of its party.** A `[[tool]]` of kind `probe` or `detector`
  states `lane_m` (the width cleared), `m2_per_man_h` (area of lane per man-hour of the *whole*
  party: prodders, markers, lifters, the NCO, as FM 5-34 1962 Table 19 counts it), `party_max`
  (the men who can be at it at once, the task's front: FM 5-31 1943 para 43.12, 1 + 8 + 2 = 11),
  `night_factor` (the share of the day's output in the dark), and as before `p_find` /
  `p_metal` / `p_other` and `lift_s`. The lane goes forward at
  `m2_per_man_h × men × light factor / lane_m`. `party_max` absent: one man; `night_factor`
  absent: night as day (a pack without the keys keeps what it had only in form: the old
  `speed_mps` key is gone, and the 1944 pack is the only one with these tools).
- **The party** is the clearing man and the able engineers of his side within `PARTY_M` (15 m,
  D) of the lane cleared so far, or within `PARTY_UNIT_M` (50 m, D) if of his own unit, who have
  no engineer work of their own and are not going anywhere (halted short of the field, waiting),
  up to `party_max`. An engineer counts as an
  engineer by his billet (role `Engineer`); a scenario makes any man a member of a breaching
  party by giving him that role (Omaha does so for the assault sections' wire teams).
- **Light**: `night_factor` at ambient light at or below full moonlight (0.125 of day), the day
  rate from 0.5, linear between (grade D for the interpolation). 0.67 from FM 5-35 (1941) Table
  XCI ("Night work is two-thirds as effective as day work") and FM 5-34 (1962) (+50 % labour at
  night): grade C for lane clearing (by analogy with digging and clearing brush).
- **Lifting**: a man alone pauses `lift_s` at each mine he finds; with a mate at the lane he does
  not (the party's lifters take it; docs/42 §26.4 rule 3: the lift is inside the party rate).
- **A man probing his own way out** with his bayonet (no tool): the probed footpath's 5 m² a
  man-hour, alone, 0.67 at night (rb-sim `PROBE`; was 0.03 m/s over 0.9 m, 97 m²/h, 19 times
  the manual).
- **Fire**: no separate factor. Table 19's rates are for "average conditions of visibility and
  moderate enemy activity", so they already carry some fire; no source reached gives a rate
  under heavy fire. An engineer at work keeps working when pinned (rb-doctrine `engineer`: the
  pinned state stops an ordinary man's acts, not an engineer's breach), prone with a probe,
  upright with a detector. A factor for heavy fire would be grade D; it is not built.

What is designed and not built (the keys of docs/42 §26.4, for whoever builds them):

- **Laying mines** in a run: `mine_lay_man_s` 800 (700-1,000, A: FM 5-31 1943 para 33.10, FM 5-34
  1962 T.16) for the party, all tasks together; time = mines × 800 / men. Fields are laid at
  setup today, which is right for every scenario so far.
- **Charges by the formula**: a concentrated breaching charge P = R³·K·C (FM 5-25 1959 para 125,
  K by material from Table X, +50 % for walls up to 1 ft, +10 % under 50 lb), a line charge per
  metre W²·c·d (Pionierdienst aller Waffen 1936 para 76); placing a ready charge
  `charge_place_s` 300 s for 3 men (PDAW-36 pp. 68-69, A); the fuse `fuse_s_per_m` 131 s/m
  (FM 5-25 1959, A). The Bangalore's lane is the line-charge law's: 3 kg/m opens 3-5 m in wire
  (PDAW-36 p. 105; FM 5-25 1959 para 17); the 1944 M1A1's 2.7 kg/m gives 3.8 m against the 3.5 m
  stated; the 1916 pipe's 1.85 kg/m gives 3.1 m (now its `gap_m`, C). The model has no charge
  against a wall or a hedge bank yet: with one, its size would come from the target's material
  and thickness (rb-core `Material`), not from the scenario. Hedgerow gaps: two charges of 6.8
  kg in holes or 11.3 kg buried and tamped (Doubler, B); the hole's time (`hedge_hole_s`) has no
  source (D).
- **Crossings** (`xing_man_s` per unit: a one-man float 2 men × 20 min; a board mat 4 men × 10
  min a metre; a kapok footbridge 30 men × 35 min and 90 × 20-40 min to launch; PDAW-36, FM 5-35
  1941 T.XXV, A): no water in the map format that a man can cross by a bridge yet (K5).

## 12. Digging in action: the design (X2, 2026-12-13)

The sources carry it (docs/42 §26.1, §16): FM 5-35 (1941) Table XCI hour by hour in three soils,
the small tool at 0.67 (FM 21-45 1942), night 0.67, "fair protection" lying down in about 10
minutes and a skirmisher's trench in under an hour (FM 21-45), the German prone hollow 0.50 m³
and kneeling pit 0.70 m³ in an hour (PDAW-36). Not built in this pass; the parts exist:

- **The cover** is an `Excavation` (rb-core terrain): a cut with a floor depth, a parapet and a
  width, read by line of sight and by the cover law through the ground's own material (earth).
  `Terrain::alter_excavation` changes one during a run and bumps `sight_version`, so the senses'
  sight cache follows. A scrape is a foxhole-shaped excavation at the man's place whose
  `depth_m` (and parapet, from the spoil) grows with the volume dug.
- **The rate**: volume in hour h of one relief = `dig_m3_per_h[soil]` (0.42 hard, 0.65
  average, 0.85 light, m³ in the first hour, A) × `dig_fatigue[h]` (1, .61, .52, .48, .48, .43,
  .43, .39, A derived) × `dig_tool_factor` (small tool 0.67, A) × `dig_night_factor` (0.67, A).
  Pack data per period (`[dig]` in engineering.toml), soil per map cell or per scenario (`soil`
  absent: average).
- **The act**: `EngAct::Dig` at his place, prone with the small tool while under fire (FM 21-45:
  he digs lying down), kneeling or standing otherwise; the depth updated every 60 s or every
  0.05 m (not every tick: each change invalidates the sight cache).
- **Who digs, when**: a man holding a place (an order to hold, a halt of more than a few minutes,
  a defence of hours: Rorke's Drift, Goose Green, Outpost Snipe) with a tool. That is a decision
  of infantry doctrine (I6's file), and a scenario key (`dig = true` on a man or a force, or a
  `task = "dig in"`) is the scenario reader's (K5).
- **Smallest step**: the kernel act and the `[dig]` table, a man told to dig by his scenario line;
  test (docs/42 §26.5 test 1-2): a squad digging 8 hours in average soil by day and by night,
  volumes at hours 1, 4 and 8 within ±20 % of Table XCI and night 0.6-0.75 of day; a rifleman
  prone with the small tool "fairly" covered in 5-15 min.

## 13. What the Merville builder can state (X2, 2026-12-13)

The Merville Battery (docs/43 §14) is the held-out test of these rates: paths made by hand through
a minefield at night by infantry without the sappers' detectors or tape, and Bangalores under
fire. With the rules as they stand a scenario states:

- **The party**: the men who probe, as `role = "Engineer"` (the breaching billet: they breach and
  shout the lane; the role carries no sapper skill in the model) with `tools = { "probe" = 1 }`
  for the man in front (a bayonet: the 1944 pack's `probe`, 0.9 m lane, 5 m² a man-hour of the
  party, B) and nothing for the rest of the party, who count in its rate while they wait within
  50 m of the lane if in the prodder's unit (15 m if not), up to 11. No `"marking tape"`: the lane is shouted, not taped, so men who did
  not hear the shout do not know it. Bangalores: `tools = { "Bangalore torpedo" = 1 }` for each
  man who carries one (1944 pack: place 40 s, fuse 15 s, misfire 0.15, all D).
- **The night**: the scenario's time of day and moon give the ambient light; at moonlight or
  darker the lane goes at 0.67 of the day rate (C).
- **The field**: `[[minefield]]` with `marked`, `known`, its density and mine types; the wire as
  `[[map.wire]] kind = "double_apron"` or `"concertina"` (pack kinds).
- **The start**: the party's `[[force.timetable]]` or order (a move through the field toward the
  objective: an engineer whose way crosses ground he believes mined goes to its edge and clears
  a lane to its far side).

What it cannot state yet: a lane made by several prodders abreast (one man clears; the others
are his party's rate), a party that clears and then hands the lane over to guides at its mouth,
the "creeping" (feeling for trip wires by hand) as distinct from probing, and a rate under heavy
fire (§11). A lane's rate is the manuals' (B); the first result must be recorded before
anything moves.

## 14. Results of the rates (X2, 2026-12-13)

`rb validate --only ...`, 8 runs a drill, 4 for Omaha; before: HEAD a7e01e0 (the 1916 drill at
af8d7d1), after: the same plus this change. Bands unchanged.

| scenario | metric | before | after | band | |
|---|---|---|---|---|---|
| drill-mine-probe-path (new) | first_lane_s | — | 6562 (with `--limit 10800`; at the default 1800 s no lane: its `[[run_limit]]` waits on the harness accepting one for a drill) | 5340-7340 (B, fitted) | ok |
| drill-mine-lane | first_lane_s | 1124 | none by 1800 s; 20811 with a 25000 s limit (4 runs) | 900-2700 (D, held out) | MISS |
| drill-mine-lane | attacker_wins | 1.00 | 0.00 at 1800 s; 1.00 at 25000 s | 0.75-1 (T) | MISS (run length) |
| drill-mine-lane | mine_casualties | 0.00 | 0.00 | 0-0.3 (D) | ok |
| drill-mine-blunder | mine_casualties | 0.88 | 0.75 | 0.5-4 (D, held out) | ok |
| drill-wire-cutters | first_gap_s / crossed_share | 306 / 0.72 | unchanged | 180-600 / 0.8-1 | ok / MISS (not this change) |
| drill-wire-bangalore | first_gap_s | 104 | 104 | 60-240 (D) | ok |
| drill-wire-shelling-1916 | gaps_shelled | 28.6 | 2.5 with 0.1 m² a round (X1's data, the old lottery); 0.0 with the cuts adding up | 0-1 (C, held out) | ok |
| drill-wire-shelling-1916 | crossed_share | 1.00 | 0.80 (success 100 % -> 50 %) | 0.75-1 (T) | ok |
| omaha-dog-white | gap, mine casualties, crossed_s, incapacitated | 1.00, 0.00, 950, 4.25 | identical | | ok (no lane is cleared there) |
| raid-1916 | all three | 0.62, 6.25, 0.47 | identical (its belts are plain) | | as before (loss share MISS, not this change) |

What the runs show:

- **The probed footpath** (a party of an NCO and ten engineers in file behind the prodder): the
  ten engineers count (the NCO's billet is not an engineer's), 10 × 5 m² a man-hour over a 0.9 m
  lane, 102 m in 1.82 h. The first try had the party in line, men 3.5 m apart and up to 18 m off
  the lane, and only those within 15 m counted (9373 s); in file 3.5 m apart, only the nearest 3-4
  counted (the run did not finish). Engineers of the clearer's own unit now count within 50 m of
  the lane (`PARTY_UNIT_M`, D): a party waits in its unit's formation, not on the lane.
- **drill-mine-lane** fields one engineer with a detector and a rifle squad. At the manuals'
  party rate he is a party of one: 60 m² at 11 m² a man-hour is 5.5 h, and he takes 5.8 h. The
  band's 18-36 min came from "100-200 m²/h a detector team" (IEEE Spectrum, C/D): that is a
  team's rate (11 men at 11 m²/man-h make 121 m²/h), given to one man. Either the drill fields a
  team of engineers (its band then follows from the manuals) or the band is drawn for one man
  (5-6 h, B); the measures stream's call. Nothing was tuned.
- **1916 shelling.** The pack's 18-pdr HE rate was shrapnel's (1.4 m² a round); with the A
  quotations' 0.1 the old lottery (each round a whole lane with chance area / (gap × depth))
  still gave 2.5 lanes from 600 scattered rounds. With the cuts adding up per strip of front
  (§2), 600 rounds over 100 m are ~12 to a 2 m strip, 0.6 m of a ~9 m belt: no lane, as the
  texts say of HE before the No. 106 fuze. Shrapnel's 1.4 would give ~8.4 m a strip, close to
  [SS98]'s "6 rounds a yard" by construction. The section still gets through in half the runs by
  picking its way through uncut wire after `WIRE_WAIT_S`.
- **drill-wire-cutters.** The audit (docs/38 §14.1) read the 0.72 as the run ending before the
  file is through. A run-on of 300 s after the end rule (K4's `run_on_s`) changed nothing (0.73):
  the squad halts in file on its objective 90 m past the wire, its file ~110 m long, so the last
  four men (two riflemen, the grenadier and the engineer) stand short of the crossing line at rest.
  What the file needs: an objective more than the file's length past the wire, or the squad
  deploying on its objective (infantry doctrine); not a longer run.
- **Battles without lane clearing** do not move (Omaha identical on 4 seeds; the 1916 raid
  identical). Omaha's engineers carry Bangalores, not probes; the platoon goes round the signed
  fields.

## 15. A lane is the party's; methods of clearing by hand; ways made before the start (X3, 2026-12-13)

The Merville Battery (docs/56) was the held-out test of §10-§14's rates. It showed two faults of
the kernel and one thing the files could not say. What is built:

- **The task outlives its man** (rb-core `LeftLane`, rb-sim `kernel/engineering` `leave_lane`,
  `take_up`; rb-doctrine `engineer`). When the man at a lane falls, breaks or goes, the lane as
  cleared (from its start to where he lay) is the party's: he and the men of his side within the
  party's reach (`PARTY_UNIT_M` of his unit, `PARTY_M` of another) believe it, and the lane stays
  open for `LEFT_OPEN_S` (900 s, D). Whoever of the party begins to probe at its head (within 2 m)
  goes on with it from where it began, toward where it was going, with the party's tool and method.
  The nearest able engineer of the party is sent up the lane to its head `take_up_s` after the fall (pack `[clearing] take_up_s`,
  30 s, D: no figure; FM 5-31 1943 para 43.13's prodders are eight abreast and relieve in turn, A).
  Before, the tool was the prodder's: the others of his party had none, and nobody went on (docs/56
  §5.3). A pinned engineer already went on with his work (§11); a broken one stops, and that is now a
  lane left too. A lane that ends in ground a man believes mined is a way only to a place in it, not
  through (rb-core `mine_route`): before, a lane was taken as crossing the field, and the party,
  told of the half-made lane, walked up it and a metre off its head into the uncleared ground
  (found by the test of the take-up: the man who came to the head froze and probed his way out,
  back down the lane).
- **A unit at a task is not gathered into an Element** (rb-sim `fidelity::at_task`). A member at
  engineer work (a lane, wire cut, a charge placed or re-primed), a lane of the unit left open, or a
  wound being treated keeps the unit at the man level, and an Element in that state is refined
  ("task"). The Element carries its men rigidly and lapses their own moves, which ended every lane at
  Merville at 13,190 s. The same line held already for a casualty carry. Other long acts: digging
  (not built; when it is an engineer `Work` it is held by the same line), mine laying (not built),
  ammunition carriers (C2's rule, off: a carrier going back for rounds is a move of his own and an
  Element at rest does not stop it; on the march it would carry him with it: not the same line, not
  fixed), a man treating (fixed here: an Element on the move would carry him off his patient).
- **Methods of clearing by hand are data.** Every `[[tool]]` of kind `probe` is a method: its lane
  width, party rate, night factor, the chance of finding a mine with nothing above ground (`p_find`)
  and, new, the chance of finding one with something a hand feels (`p_cue`: the S-mine's prongs, a
  trip wire; `[[mine]] cue = true`; absent: as `p_find`, so every pack and scenario is unchanged).
  The 1944 pack (and 1944-british by base) has two: `probe` (the deliberate prodding of FM 5-31, as
  before) and `feeling` (on hands and knees, feeling ahead for wires and prongs, probing only where
  the earth feels soft: TT&T No. 33 1943's "walking stick method"; 9 Para's "by feeling forward with
  their hands"). The method is chosen by the means the order issues (a scenario issues `tools = {
  "feeling" = 1 }`: the order's means, a statement of the record); a choice by what the party
  believes it faces (a field it knows for trip-wire mines) is not built. `feeling`'s rate and miss
  chances are not sourced (§15.1): 15 m² a man-hour (three times the probe's: the hand sweeps the
  surface instead of prodding 2-4 in deep every few inches), 0.3 of mines without a cue found, 0.9
  with one; all D, its ledger row queued. Its width 1.2 m is FM 5-31 para 42.02's 4-ft path (A).
- **Ways made before the start** (`[[minefield]] lanes = [{ from, to, width_m, cleared, marked,
  side }]`, rb-data `scenario_eng`, rb-sim `scenario_eng`): believed by the side that made them
  (default: every side but the field's) from t = 0, so men keep to them by the lane rules of §4
  (along the axis; a quarter metre outside still counts as in); `cleared` (default true): its mines
  were lifted (drawn and marked lifted, so the field's stream is unchanged); `marked`: taped, seen as
  a lane by its side. This is what a sub-slice that starts with the paths made needs (docs/56 §4: the
  paths were ground left unmined between believed strips, and men in file drifted centimetres into a
  strip, froze and probed). The men keep to a marked way within its width by the existing lane rule;
  nothing new was needed for that once the way is a lane.
- **A side knows its own fields** (`[clearing] own_fields_known`, absent: off). TM-E 30-451 (1945)
  ch. IV sec. VII: fields marked on the friendly edge, "Mine lanes are left open for patrols, and
  passage lanes for assault troops", "A mine-free safety strip is provided on the Germans' side"; a
  German order of 1943: S-mine fields "must, at all times, be fenced against accidental entry by our
  own troops" (IB43; A). On: the laying side's men are told of the field at t = 0 as of a charted one
  of the enemy's, so they go round it or by a lane given to their side (`lanes ... side`), or halt
  short. What the defender's own gaps were is the scenario's to state.
- **What makes a man leave a marked way under fire** (the record's British dead on mines at
  Merville): no source reached gives it (§15.1). Named, not built: a man rushing or routed across a
  believed mark; a file closing up in the dark off a way marked only by heel furrows (a mark seen
  within a few metres, not tape).

### 15.1 Making a way through mines by hand: the sources (X3, 2026-12-13)

Read for X3 by a read-only sub-agent (one hour); grades as docs/03 (A: the document itself read and
quoted). Keys: FM531 = FM 5-31 *Land Mines and Booby Traps* (1 Nov 1943, archive.org `FM5-31`); TTT33 =
*Tactical and Technical Trends* No. 33 (9 Sep 1943) "Methods of Clearing Minefields"; TTT46 = TT&T No. 46
(1 May 1944) "Enemy Mine Clearance"; TTT14 = TT&T No. 14 (17 Dec 1942) "German methods of clearing
minefields" (lonesentry.com); TME = TM-E 30-451 (1945) ch. IV sec. VII; IB43 = *Intelligence Bulletin*
I/12 (Aug 1943) pp. 16-18 (a German training document); CODY = J. F. Cody, *New Zealand Engineers,
Middle East* (1961) pp. 341-345, 384; NDRC = *Summary Technical Report of Division 17, NDRC*, vol. 1
(1946); WD2123 = WD Pamphlet 21-23 *Mines and Booby Traps* (1944) ~p. 74; FM2175 = FM 21-75 (1944)
paras 25, 141; WO223 = TNA WO 223/20, 9th Bn notes with the war diary (transcript p. 10).

| quantity | value | conditions | grade | source |
|---|---|---|---|---|
| prodding: probe angle, depth | 45°, 2-4 in | bayonet | A | FM531 43.12b(1): "The bayonet is inserted 2 to 4 inches in the ground at a 45° angle" |
| prodding: men abreast | 8 prodders at 1-yard intervals, 2 lifters and an NCO behind | an 8-yd lane, a platoon of 39 in three parties relieving in turn | A | FM531 43.12-43.13 |
| prodding: interval | "every few inches" | NZ sappers shoulder to shoulder | B | CODY p. 343 ("slow work and primitive, used only as a last resort") |
| prodding: reliability | "almost 100 per cent reliable"; "slow, yet quite reliable" | | A | NDRC p. 3 and ~p. 24 |
| footpath width | 4 ft | the reconnaissance party's No. 1 man "locating mines and trip wires on a 4-foot path. Prods for mines, if detectors are not available" | A | FM531 42.02 |
| footpaths first, by night | "One foot path per assault company is a minimum"; "normally ... under cover of darkness" | | A | FM531 43.01c-e |
| German gap widths | 2 yd infantry, 5 yd vehicles, 10 yd two-way; German prodders standing, a 3-ft lane | | A | TTT46 |
| feeling on hands and knees | "A man crawling uses the walking stick held horizontally and flat on the ground"; swung, it "will detect any trip wires in the orbit of the swing"; "If the earth feels soft the stick is pushed into it and used as a probe" | North Africa, infantry | A (fragments) | TTT33 |
| the same, as an order | "carefully prod a path with your bayonet ... As you move forward, feel for trip wires" | | A | WD2123 |
| the same, at Merville | four lanes "by feeling forward with their hands"; "Several trip wires were located and neutralised"; "marked by guides and by scraping furrows in the earth with entrenching tools and boot-heels" | night 5/6 June 1944, no detector | A (the record, not a rate) | WO223 |
| what a quick search misses | "two mines overlooked by the infantry who had already reported the area clear"; "A careful search with a detector to insure 100 per cent clearance is necessary" | | A | TTT33 |
| marking: tape | white tape on the centre line "remains in place as a guide to troops passing through the lane" | | A | FM531 43.01h(2) |
| marking: lights | coloured lights at 25-yd intervals, green safe side, amber mine side, shaded to the rear | night | A / B | FM531 43.09c; CODY p. 344 |
| the defender's own fields | marked on the friendly edge ("Such stakes are used only on the friendly edges"); "Mine lanes are left open for patrols, and passage lanes for assault troops"; "A mine-free safety strip is provided on the Germans' side"; "'Wild' minelaying may hinder our own troops"; S-mine fields "must, at all times, be fenced against accidental entry by our own troops"; mine plans handed over to relieving units | | A | TME paras 3a, 4; IB43 |
| lifting (not search) | 25-60 mines a man a day | North Africa | A | TTT33 |
| detector party (the only area rate) | 200 × 70 yd in 4-5 h, three detectors | NZ, desert, Dec 1942 | B | CODY p. 384 |

**Not sourced** (searched: FM531, WD2123, FM 5-6 (1943), FM2175, NDRC, TTT14/33/46, IB Jan/Aug 1943,
CODY chs 12-13, TME; MTP No. 40 parts 1-2 on archive.org are unreadable OCR; MTP No. 40 part III
"The breaching of minefields", Field Engineering (All Arms) beyond part VI, FM 5-32 and TM 9-1940
not reached): **any rate of prodding** in the period (FM 5-34 1962 T.19 stays the source, B for
1944); **any rate of crawling and feeling**; **any night factor** for clearing (TTT14 only: the
Axis waited for moonrise); **any share of mines missed** by either method; heel marks outside
the Merville record. No source ties a faster method to more mines missed in numbers; that
feeling finds wires and prongs and misses mines buried flush is an inference (D), consistent with
TTT33 (the stick probes only where the earth feels soft).

### 15.2 The method table (the 1944 pack, `engineering.toml`; 1944-british by base)

| Method (`[[tool]]`, kind probe) | Width m | Rate m²/man-h | Party max | Night | Find: no cue / cue | Lift s | Grades | Ledger |
|---|---|---|---|---|---|---|---|---|
| `probe` (deliberate prodding, FM 5-31; the default: every scenario that issues a probe) | 0.9 (B) | 5 (B) | 11 | 0.67 (C) | 0.95 / 0.95 (D; `p_cue` absent) | 60 (D) | E1 | E1 |
| `feeling` (on hands and knees, feeling for wires and prongs; TT&T 33, 9 Para) | 1.2 (A) | 15 (D) | 11 | 0.67 (C) | 0.3 / 0.9 (D) | 60 (D) | width A, the rest D/C | E15, queued |

A mine with something above ground (`[[mine]] cue`): the S-mine 35 (prongs, trip wires; [TME], B).
`[clearing] take_up_s` 30 s (D, E11). `own_fields_known` absent (off). A scenario names the method by
issuing its tool; no shipped scenario issues `feeling`, none states `lanes`, so every existing
scenario stays as it was.

### 15.3 Results (9493ced; 2026-12-13)

**Tests** (rbq 7727, rb-sim / rb-doctrine / rb-core / rb-data all pass): `crates/sim/tests/
engineering.rs`: `the_party_takes_up_the_lane_of_its_fallen_prodder` (drill-mine-probe-path seed 1:
the prodder killed 4 m in; another man of the party starts at least `TAKE_UP_S` later, with the lane's
own start, within 2.5 m of its head, a taken `LeftLane`; 600 s later he is more than 2 m past the
head); `a_unit_at_a_lane_is_not_gathered_into_an_element` (the unit kept steady past the policy's
time stays Entity while its man works and coarsens once the work and the left lanes are cleared).

**Identity** (state fingerprints against the parent b386d9b): omaha-dog-white, raid-1916,
drill-wire-cutters, drill-wire-bangalore, drill-mine-probe-path, hedgerow, drill-mine-lane,
drill-mine-blunder, seed 1, 300 s: IDENTICAL 8 of 8 (rbq 7739). At full length, seeds 1-2:
omaha-dog-white, raid-1916, drill-mine-probe-path IDENTICAL; **drill-mine-lane seed 1 differs**
(rbq 7804): a man of T5's lane party falls on a mine and the party takes the lane up (validate, 4
seeds: 1,887 -> 1,947 s against 900-2,700, ok; squad through 0.75 ok; men hurt 0.25 ok; rbq 7806 vs
7807). merville-battery-breach as frozen, seeds 1-2 to its end, with the parent's pack: IDENTICAL
(rbq 7819). So Omaha's and the raid's validates are the parent's, and were not rerun.

**drill-mine-probe-path** (8 seeds, rbq 7805): 6,562 s against 5,340-7,340, ok (fitted).

**merville-paths** (held out, bands frozen; 8 seeds, staged at 9493ced, rbq 7740 / 7741):

| Band | Range | Before (docs/56 §5.1) | Faults fixed, `probe` (the file) | `feeling` issued (a statement of the record, scratch copy) |
|---|---|---|---|---|
| s to the first path at the inner wire | 1,800-10,800 | no path by 10,800: MISS | no path: MISS | no path: MISS |
| recce + taping men hit | 0-1 | 0.00 ok | 0.00 ok | 1.00 ok (16 of the 17 wounds of the 8 runs bullets: the quicker parties come into the flak post's sight, docs/56 §5.3) |
| paths made to the inner wire | 2-4 | 0 MISS | 0 MISS | 0 MISS |

As the arithmetic said: the faults did not bind inside three hours with the probe (nobody was hit;
the parties coarsened only at 13,190 s, past the limit). `feeling` at the D value of 15 m²/man-h makes
the 110 m² of a path in 110 / (3 x 15 x 0.67) = 3.6 h for the recce party of 3 and 5.5 h for a pair:
still past the band. The band itself implies a rate of at least ~18 m²/man-h for 3 men or ~27 for
2 (and ~164 for the half hour at its lower end), so the record says feeling went at least 4-5 times
the probe; that is what the band says about the queued rate (E15), and the rate was not moved to it.

**merville-battery-breach** (held out, bands frozen; staged at 9493ced):

| Band | Range | Frozen file, 8 seeds (rbq 7761; identical to the parent) | B's paths as `lanes`, `own_fields_known` on, 4 seeds (rbq 7762, scratch) |
|---|---|---|---|
| battery overrun by 05:00 | 0.6-1.0 | 0.00 MISS | 0.00 MISS |
| s from 04:00 to both gaps | 600-2,400 | 416.5 MISS | 253.5 MISS |
| gaps in the inner wire | 1.5-2.0 | 2.62 MISS | 3.00 MISS |
| s from first gap to overrun | 600-2,400 | none MISS | none MISS |
| British k+w+m | 30-75 | 59.4 ok | 58.2 ok |
| British hit by mines | 1-10 | 1.75 ok | 0.75 MISS |
| Germans surrendering | 15-45 | 8.6 MISS | 8.3 MISS |
| German garrison k/w/c, share | 0.5-1.0 | 0.35 MISS | 0.29 MISS |

The variant merges B's four strips into one field with three cleared 1.2 m lanes at the paths' x
(a scratch copy of the staged pack, made by X3's `breach_lanes.py`: 1,729 S-mines, the same density a metre of front, depth 91.4 m): the men keep to the ways and the Germans, knowing their own
field, go round it; British mine losses fall below the record's (Parry: men lost on mines going
through), so what put the British on mines at Merville is not men in file drifting off a way they
keep to (the leaving of a marked way under fire, §15, not sourced). Four seeds: not a result to switch
`own_fields_known` on by; it stays off, and the scenario is E16's to restate.

**What remains**: the rate of feeling and its finds (queued, E15); a choice of method by what the
party believes (not built); a man leaving a marked way under fire (no source); digging as engineer
work (K6's reader); a supply carrier carried by his Element on the march (not the same line); the
night sight of the flak post (O3) and the assault inside the wire (I8), which decide sub-slice B.
