# 21. Towed anti-tank guns

A towed anti-tank gun is a platform of class `gun` (docs/14) served by a detachment **on foot**:
the men are not aboard, they kneel at posts behind the shield, and the kernel counts who is at
his post. Everything a gun does (its rate of fire, coming into action, swinging the trail, being
pushed) follows from how many men are serving it and from their bodies (docs/19). The 1944 pack
has the German 7.5 cm Pak 40, the US 57 mm M1 (the British 6-pounder) and the US 3-inch M5, and,
for La Fière, the captured French Renault R35 and Hotchkiss H39 light tanks.

## 1. The guns (data/eras/1944/platforms.toml)

| | Pak 40 | 57 mm M1 | 3-inch M5 |
|---|---|---|---|
| mass in action | 1,425 kg | 1,215 kg | 2,210 kg |
| traverse (carriage) | 65° (±32.5°) | 90° (±45°) | 45° (±22.5°) |
| detachment serving / full | 6 | 6 (of a 10-man squad) | 9 |
| rate (practical) | 14/min → load 4.0 s | 15/min → 3.5 s | 12/min → 4.5 s |
| rounds | Pzgr. 39 (790 m/s), Pzgr. 40 APCR, Sprgr. 34 HE | M86 APC (823 m/s), no HE in June 1944 | M62 APC, M42A1 HE (the 76 mm M1's) |
| penetration | 108/96/80/64 mm at 100/500/1000/1500 m, 30° (German criterion) | 110/98/85/73/64 mm at 100-2000 m, 0° | as the pack's 76 mm M62 |
| shield | 8 mm, 20° (two 4 mm spaced plates in fact) | 6 mm | 8 mm |

Sources and grades are on each entry: mass, traverse, crew, rate, muzzle velocity and penetration
from the guns' standard references (Wikipedia's articles, which cite Hogg, Gander and Chamberlain,
and the US TM 9-1900 / FM 23-75), grade B; the Pak 40 dispersion (0.4 mrad sd) from the H.Dv.
119/324 50 % zones for the KwK 40 (panzerworld.com, B). The German penetration criterion is
stricter than the US/UK 50 % one by about 10 %; it is not converted (the Pz IV's KwK 40 tables
are in the same form). The 57 mm had no HE in Normandy: the M303 HE was authorised in March 1944
and reached units after the campaign.

**The box.** The hull box is the shield, cradle and top carriage (~1.2 m deep, 2 m wide, 0.95 m
high, 0.25 m off the ground, so its top is at 1.2 m: the Pak 40's height). Its front plate is the
shield: rifle and MG fire from in front stops on it (`Ballistics` tests every vehicle box on every
ray; a man kneeling behind it is screened), from the side or behind it is open. The trail legs
are not a body. Components: breech and recoil system (`main_gun`), the sight (`optics`), the
barrel and the two wheels (external). A bullet does not put a gun out; a shell or a charge does
(the leFH 18's rule, docs/14).

**The posts.** `slots` are posts in the hull frame, in the order the detachment is numbered:
commander (No. 1), layer (gunner), loader, then ammunition numbers. A man is "at his post"
within 2.5 m of it.

## 2. The gun in the kernel (crates/sim/src/kernel/atgun.rs)

`GunSpec` (data, `gun = {...}` on the platform) and `GunState` (per gun: mode, dug in,
camouflaged, servers, pushing, shifting since):

- **Modes.** `Limbered` (trail closed: it can be pushed, not fired), `Emplacing` (coming into
  action), `InAction`, `Limbering`. `Act::Emplace(true/false)` from the man leading the detachment
  starts the change; it takes `emplace_s` / `limber_s` (60 s Pak 40, 45 s 57 mm, 90 s 3-inch,
  grade D: "about a minute" with a trained detachment) × crew_full / men at their posts, and
  limbering a dug-in gun × 1.5 (getting the spades and the trail out of the pit). Below `min_men`
  (2, 3 for the 3-inch) the clock stops.
- **Lead.** A mount laying on a vehicle seen moving tracks it in the sight: it aims at the
  vehicle's present place (not the last perception, up to a second old), and the lead the layer
  gives it enters as an error, 30 % (1 sd, per lay) of velocity × flight time (`LEAD_ERR`, grade
  D; manuals taught leads by apparent speed, FM 17-12, 1943), because rounds here are rays
  resolved at the instant of the shot. A kernel change for every vehicle gun: before, 40 rounds of
  Pak 40 and 57 mm at tanks crossing at 600-700 m (5-7 m/s) all missed (drill-atgun-column, seed 1).
- **Rate of fire.** The loading time is the mount's `load_s` × a factor of the men at their posts:
  4+ men 1.0, three 1.2, two 1.6, one man alone 3.0 (he loads and lays; grade D, after the 6-pdr
  drill's numbers). The layer is the man in the Gunner billet if he serves, else whoever serves.
  Losing loaders slows the gun; losing the layer moves the sight to another man.
- **Traverse and the trail.** A target beyond `arc_half` of the trail's line needs the trail
  swung: `Act::Traverse(bearing)`. After `SPADES_OUT_S` (5 s, ×2 dug in) the gun turns at
  `shift_deg_s` × men/full (×0.5 in a pit), the men serving going round with it, until the target
  is within half the carriage's traverse; it cannot fire while shifting. Pak 40: 3°/s with six men, a 90° switch in ~35 s.
- **Manhandling** (`Act::Drive` while limbered). The men's push: 300 N each sustained (Snook &
  Ciriello 1991, push forces men sustain at walking pace; grade B), less 40 % at full fatigue,
  times their mobility (wounds), and 1.5 times that to start it (their initial force). The
  resistance: m g (C_rr + upslope), C_rr 0.03 road, 0.05 track, 0.08 grass (Wong 2001,
  pneumatic tyres; D), × 1.2 to start it from rest. Not enough: it does not move ("too heavy to
  move here"; the No. 1 brings it into action where it stands after 30 s without headway).
  Moving, the speed is the power the men give (0.8 of their critical power at 25 % efficiency)
  over the resistance, at most 1 m/s, and each man is debited the work (docs/19 `book_work`),
  so a long push tires them. A Pak 40 with six fresh men: ~1,100 N to roll on grass against
  1,800 N of push; with three men it does not start, and a 5 % upslope stops six. Six fresh men
  give ~200 W each of mechanical work (0.8 × 0.75 VO2max × 0.25), so on the level the gun goes at
  the 1 m/s cap (drill-atgun-column seed 1: the Pak 40 pushed 59 m in 63 s, §7.2); the 3-inch
  (2.2 t) with nine likewise. A first version (grass 0.10, the 1.5 breakaway on the resistance,
  half the critical power) left a Pak 40 with six fresh men unable to start on a level field.
  The gun is moved only here (`guns_step`): until §7.2 the vehicle step (`platform_move`) also
  carried it along its heading at the pushed speed (no driver, `accel_mps2` 0, so the speed
  never decayed); pushed trail first, that undid the men's push every tick and the gun crept
  2-3 m before the No. 1 gave it up as too heavy.
- **Dug in.** A gun placed `dug_in` sits `dug_sink_m` (0.3 m; 0.35 m the 3-inch) down in a
  shallow pit ~6 m across with a 0.25 m parapet, its spoil spread low so the barrel clears it over
  the whole traverse (FM 5-15, 1944: the gun "just clear of the ground"; grade D). Its box and
  sight are lowered (the frame's `sink_m`). A first version put it 0.5 m down in a field-gun pit
  (0.6 m parapet): every round went into the parapet.
- **Being seen** (`platform_senses.rs`). A gun's detection rate is a tank's × `conceal_open` (0.2:
  its frontal area ~1.5 m² against ~5 m², and still; 0.3 the 3-inch), × `conceal_dug` (0.1) in a
  pit, × `conceal_camo` (0.03) under nets and branches; firing, the rate is × `blast_mult` (25-30)
  for `blast_s` (5-6 s): the muzzle blast and the dust raised by the muzzle brake give it away.
  A dug-in, camouflaged gun is ~1/1,700 of a still tank to find (a tank platoon's ~15 pairs of
  eyes: mean ~4 min at 400 m, ~15 min at 1 km), unseen until it fires; after a round, about as
  visible as a tank. Grade T: the first values (0.3 each, 1/40) let tanks find a dug-in gun at
  1.1 km within 30 s, before it had fired. That estimate counted only a tank platoon's still
  eyes; the hazard is per observer, and in drill-atgun-assault the ~35 grenadiers walking up and
  the crews driving on add up (traced, seeds 1-4: every early find was of the gun itself, by
  `platform_senses`, never through its crew: a grenadier at 1.0-1.3 km or a tank commander at
  850-900 m, before the gun had fired; the tank then put HE on the gun). Searching for a still,
  concealed gun on the move goes at `MOVING_SEARCH` (0.2) of the rate of a still observer (a man
  walking or running, a crewman in a moving vehicle; grade D: "halt to observe" in FM 17-12 and
  FM 17-30, 1942-43), the muzzle blast excepted: the tanks' overwatch halts are when they find it.
- **A kill as the enemy reads it** (`platform_senses.rs::seen_dead`). Seen, a vehicle is
  believed knocked out when it is (wrecked, burning, gun out, crew gone) and also when most of
  its crew seats are seen empty, its men having bailed out (grade C: the bail-out and the
  brew-up were how gunners read a kill). Before, a gun went on putting rounds into a tank whose
  crew had bailed while one wounded man stayed inside (drill-atgun-column: 13 such hits in 8
  runs, now 0). Not for towed guns or crewless range targets.

A gun is knocked out when wrecked, burning or its gun destroyed, not when its men leave it (it
can be served again). The men are persons on foot: they are hit by small arms (except through
the shield), fragments and blast like anyone, and their nerve is their own.

## 3. The detachment's drill (crates/doctrine/src/atgun.rs)

A man whose unit owns a gun (and who is not aboard anything) gets the gun drill (`GunDrill`):

- **To his post**, rushing under fire; there he kneels facing the line of fire (the No. 1 stands in
  a pit to see over the parapet).
- **Nerve.** Pinned: flat at his post (not serving: the gun slows or stops). Falling back or
  broken: he leaves the gun, and the infantry layers take him. A crew under HE and MG "bails out"
  by its men's nerve, not by a rule.
- **The No. 1** (the man leading the unit, by succession) brings the gun into action at its
  order's place (pushing it there if it is limbered; given up after 30 s without headway), then:
  - **Fire discipline.** Under a hold-fire order (`fire_at_will = false`) he opens on a tank
    showing its flank within `effective_m` (1,200 m Pak 40, 900 m 57 mm) or on any tank inside
    `open_fire_m` (600 m / 400 m), grade D after German Pak teaching and FM 23-75. Once the gun has
    fired (or is spotted) it engages every tank in range, except that under hold fire, or once
    located, it does not take on a tank showing its front beyond `open_fire_m`: having fired does
    not free it for a long frontal duel it would lose to the tanks' HE (German teaching: the Pak's
    main strength opens at 150-300 yd, armour engaged at no more than 800 yd; US Intelligence
    Bulletin, Feb. 1944, "Notes on German Antitank Tactics"; grade C). Targets: the nearest, a
    front weighted ×1.5; faces its rounds do not beat are not fired at beyond 300 m. APCR first
    under 500 m.
  - Beyond the carriage's traverse he has the trail swung.
  - **Covering a place.** A gun whose order is `support_by_fire` with a `target` (the place it
    was sited to cover: a bridge, an obstacle, a road's exit) and under hold fire opens only on
    armour within `COVER_AREA_M` (40 m) of that place or nearer the gun than that, flank or
    front (grade C for the practice: anti-tank guns sited to cover obstacles and the likely
    approaches held fire until the tanks were at the obstacle at short range, FM 7-35 and FM
    18-5, 1944; German teaching the same, Intelligence Bulletin, Feb. 1944; D for the figure).
  - **Spotted.** After firing, rounds on the gun or a tank's gun turned on it (within 0.25 rad)
    mean it has been found (every man of the detachment judges it from what he perceives).
    With fire coming in (fire near him within `COVER_LULL_S`, 30 s, or a tank's gun seen laid on
    the gun within that time) and nothing it may shoot at, the detachment gets down in the pit
    beside the gun (prone at their posts: not serving) and waits for the lull; a limbering
    under way stops while they are down (below `min_men` the clock stands). In the lull the No.
    1 limbers up and displaces 60 m back from the threat to cover within 30 m of that point,
    then comes into action again (grade C for the practice: crews took cover in the slits by
    the gun while shelled and changed position in a lull or after dark, FM 18-5, 1944, FM 23-75,
    1943; D for the figure). Before, a located gun limbered at once, under the tanks' HE, and
    took 90-135 s to get out of its pit (§7.1).
  - **The attack beaten off.** A gun that has fired from where it stands, and has seen no armour
    it may engage for `LULL_S` (30 s), changes to an alternate position the same way, once for
    each place it fought from (grade C for the practice: "As soon as an attack has been
    repelled, these guns change position", two or three alternate positions prepared for each
    gun: Intelligence Bulletin, Feb. 1944; US towed tank destroyers the same, primary and
    alternate positions with routes between them, FM 18-12, 1944). What crews did not manage was
    the textbook rotation under fire (one gun drawing fire, then withdrawing while another took
    over): a captured Pak crewman called it unworkable when fire opened at 400 yd (Intelligence
    Bulletin, Feb. 1945, as summarised on lonesentry.com), so nothing here moves a gun in the
    middle of a fight it can still fight.
  - At will and with no armour in range, HE at groups of enemy infantry (three within 15 m) within
    800 m.
- **Guarding the gun** (`GunDrill::guard`). Riflemen and gunners defending within 120 m of a
  friendly gun they know of turn their fire on enemy infantry seen within 100 m of it.

## 4. Tanks against an anti-tank gun (crates/doctrine/src/tank.rs)

The tank crew's drill (docs/14, docs/15) is extended, not replaced: when no enemy armour is the
target and an enemy gun is believed within HE range (seen, or seen in the last 60 s):

- seen: the turret is put on it, the tank halts, turns its front to it (more than 0.4 rad off),
  fires HE (AP if it has no HE) and its machine guns at it (within MG range);
- not seen now, but we are within its arc (0.7 rad of its line of fire) and it beats our front:
  the tank reverses 30 m back and 30 m out of the arc, front kept to it, searching its place with
  HE, and holds that position 60 s (the existing back-off); not in a defile (below).

**Defiles** (`in_defile`, `DEFILE_*`). The way ahead is a defile when on both sides, 12 m off
it, every point for the next 40 m (every 20 m) has ground a vehicle can barely use (going
`ground` under 0.35: flood, marsh, river; grade D): a causeway, a road between bogs, a bridge.
A defile under fire is passed at once, not halted in (FM 100-5, 1941, on the passage of
defiles; Truppenführung, 1933, the same for "Engen"; grade C): the column cannot deploy or leave
the road, every halt holds it in the enemy's sight, and its infantry cannot come up past it. In
a defile a tank does not wait for its infantry (`TANK_LEAD_OPEN_M`) nor make overwatch halts,
and it does not back sideways out of an anti-tank gun's arc (there is no ground to back onto);
it still keeps the line with its own tanks, halts for mines it sees and fights what it sees.

Gun crews are persons, so the old rules (HE on infantry, MG at men) still apply to them.

## 5. Drills (training field)

1. `drill-atgun-column`: a dug-in, camouflaged Pak 40 and 57 mm M1 under hold fire; a column of
   three tanks (Shermans, Pz IV H) crosses 600 m ahead on a road, flank on. Reads: time to the
   first shot, rounds to the first hit, tanks lost, whether the column finds the gun.
2. `drill-atgun-assault`: three Pz IV and a platoon advance 1,200 m on a dug-in, camouflaged 57
   mm with a rifle squad beside it; opening range 400 m. Expected (grade D, practice: a concealed gun opening at
   400 m gets one or two tanks before it is found): at least one tank more often than not
   (drills are not in the validation registry; read with `rb run --log`).
3. `drill-atgun-displace`: a Pak 40 and a 3-inch M5 in shallow pits (not camouflaged), under hold
   fire, fire on a side-on target at 900 m; their blast shows them to two tanks 1-1.2 km off
   (frontal: M4A3(76)W against the Pak 40, Panthers against the 3-inch), which answer with HE and
   MG; with nothing left it may shoot at, the detachment limbers up and pushes back to cover ~60 m
   behind. Reads: time to limber, push speed, men hit, crew staying.

Measured numbers: see §7.

## 6. La Fière, 6 June 1944 (`la-fiere`)

Co. A, 1/505th PIR (Dolan) with men of the 507th holds the east end of the La Fière bridge over
the flooded Merderet against the first German counter-attack from Cauquigny: two R35 and a
Hotchkiss of Pz.Ers.Abt. 100 leading a company of the 1057th Grenadier Regiment along the ~450 m
causeway. A 57 mm gun dug in at the bend of the road ~140 m behind the bridge, bazooka teams on
both sides of the road at the bridge, riflemen along the bank and in the manoir. Historically all
three tanks were knocked out (accounts differ between bazookas and the 57 mm) and the attack
failed. Bands (validation.toml, grade C): the bridge holds (attacker fails ≥ 0.5), German tanks
lost 1.5-3 of 3. Run limit 30 min.

**Mines.** The anti-tank necklace across the road 17 m west of the bridge (Dolan: "50-60 feet
beyond the bridge") is in: eight Tellermine 35 standing in for the Hawkins grenades and captured
Tellers, strung across the causeway (`row = true`) and lying on the surface (`surface = true`,
docs/20 §1, §3), so a German crew sees them within 40 m and its driver halts short of them or goes
round them (docs/20 §4). Historically the lead tank "stopped at the line of mines" and the second
"wandered to the side of the causeway, trying to avoid the mines" (Historynet, "Capturing the La
Fière causeway", after Marshall). Until §7.2 no tank reached them.

**The 57 mm** at the bend of the road ~150 yd (500 ft) behind the bridge had "a direct line of
fire down the causeway" (Historynet, "La Fière bridge"; Armchair General, "Walk where they
fought: La Fière": "at the bend in the road above the manor overlooking the causeway"): the
long view was there, but it was sited to cover the bridge, and on 7 June its crew held fire
until the lead tank "geared onto the bridge" (same). Its order is `support_by_fire` on the
bridge's west end (632, 400) under hold fire (§3, covering a place): it opens at ~210 m, when
the tanks reach the necklace. The 6 June tanks came over the causeway to the mine line, their
infantry behind them; none reversed (Historynet; the 82nd's accounts as told by Marshall and
Dolan): §4's defile rule.

The R35 and H39 (grade C): cast armour 40-45 mm (quality 0.9), a one-man turret (the commander
lays, loads and fires the 37 mm and its coaxial MG, whose MAC 31 the MG 34 stands in for), the
R35's short SA 18 (12 mm at 500 m: it cannot hurt a tank, it fires HE at men) and the H39's SA 38.

## 7. Results (8 seeds each, `rb batch --runs 8`, commit 5f0731f)

- **drill-atgun-column.** Seed 1, before the lead fix: 0 hits in 40 rounds (Pak 40 19, 57 mm 21)
  at tanks crossing at 600-700 m. After: the Pak 40 knocks out the three Shermans at ~700 m with 8
  rounds, the 57 mm a Pz IV with 5. Over 8 seeds: Shermans lost to the Pak 40 median 3 (p10 1),
  Pz IV lost to the 57 mm median 3 (p10 1); each column finds its gun only after it has fired
  (turn front, HE and MG from ~140-190 s), and the 57 mm (6 mm shield) is usually knocked out by
  Pz IV HE, the Pak 40 survives more often. The 57 mm detachment limbered and displaced in seed 1.
  Plausible for a surprise flank engagement at 700 m by a hidden gun (grade D reading; Pak 40
  first-round hit chances at 500-1,000 m on a stationary target are ~70-90 % in German trials,
  panzerworld/H.Dv. 119/324).
- **drill-atgun-assault.** The 57 mm opening at 400 m takes median 1 Pz IV (p10 0, p90 2), but
  the Pz IV often find it before it opens (at ~900 m after ~150 s, seed 1) and silence it with
  HE; the German platoon then takes the position (8/8). Open: how the tanks find it so early
  (see §9).
- **drill-atgun-displace.** First version (guns in the open, tanks ordered to shell the gun's
  place from the start): both guns knocked out or deserted within a minute. Second (tanks at
  1.5 km holding the line): the guns kill their targets (Pak 40 2 rounds, 3-inch 1) and are never
  seen over the field's undulations at 1.5 km. Third (as now, seed 1): the guns kill their
  targets, the crews judge they can beat the answering tanks' fronts (Pak 40 the M4A3(76)W at
  1,150 m, the 3-inch the Panthers at 1,000 m, and the 3-inch does knock one out frontally) and
  fight on until tank HE knocks them out (Pak 40 at 38 s, 3-inch at 156 s). Displacement itself is
  seen in drill-atgun-column (the 57 mm, seed 1: limbered at 102-116 s, pushed from 176 s) but this
  drill does not yet show it reliably (§9).
- **la-fiere.** The bridge holds 8/8 (time limit, attacker short of the objective); German tanks
  knocked out median 2 of 3 (p10 0, p90 2; the 57 mm destroys the lead R35 at ~370 m in seed 1,
  the Hotchkiss backs out of its arc and shells it); US incapacitated median 42 (37-70) of 166,
  German 10 of ~70: the tanks' MG and 37 mm HE do the damage, the grenadiers wading the marsh
  barely close. Bands: holds (≥ 0.5) met; tanks lost 1.5-3 at the edge.
  Re-checked with 16 runs (2026-12-10): tanks lost 1.25 on 8ea0876 (no mines) and 1.31 on
  ef889b0 (with the necklace): below the band (MISS). Seeds 1-2: the 57 mm opens at ~375 m
  (inside its `open_fire_m` 400 m) and knocks out the lead R35 at x ≈ 424; its wreck blocks the
  causeway and the two others, at x 416-420, back out of the gun's arc and survive. No tank comes
  within reach of the bazookas or of the mine necklace (x 624), so the mines change nothing yet.
  Historically the tanks reached the necklace and the bazookas at the bridge.

## 8. Replay fields (render/SCHEMA.md)

- `platforms[k].gun` (static, towed guns only): `{arc_deg, crew_full, detachment: [person
  index, …]}`: the carriage's traverse either side of the trail and the men of its detachment in
  post order (No. 1, layer, loader, ammunition numbers). The detachment are drawn as figures (they
  are never listed in a `pstat` seat).
- `pgun` = `[[t, k, mode, trail_bearing, dug_in, sink_m, [serving person indices], last_fired,
  pushing, slew_to], …]`, written at the 1 s samples when anything changes: `mode` 0 limbered, 1
  emplacing, 2 in action, 3 limbering; `trail_bearing` (rad) the direction the trail points (the
  barrel's line is `ptrack`'s heading, the trail opposite); `sink_m` how far down in its pit;
  `last_fired` the time of its last round (-1 none: the muzzle flash and dust are drawn for
  `blast_s` after it; shots are also in `pshots`); `pushing` 1 while the men push it; `slew_to`
  the bearing the trail is being swung to, or null.
- Its task and target are in `ptask` (the No. 1's: "gun: hold fire", "gun: flank shot", "gun:
  swing the trail", "gun: spotted: limber up and displace", "gun: located and shelled: down in the pit", …). No new
  replay field: a crew down in the pit is drawn from the men's posture (prone) and `pgun`'s
  serving list (empty).

### 7.1 Displacement, the early find, firing on a dead tank (8 seeds each, `rb run --log`)

Before: HEAD 8ea0876; after: the changes of §2 (`MOVING_SEARCH`, `seen_dead`) and §3 (far fronts
barred under hold fire or once located, the attack beaten off), and drill-atgun-displace under
hold fire.

| drill | measure | before | after |
|---|---|---|---|
| displace | runs with a gun limbering / limberings | 0 / 0 | 8 / 16 |
| displace | guns knocked out (of 16) | 16 | 16 |
| displace | runs in which a gun fired on the tanks (1-1.15 km, frontal) | 8 | 0 |
| column | limberings (8 runs, 16 guns) | 13 | 23 |
| column | gun hits on a tank most of whose crew had bailed | 13 | 0 |
| column | tanks knocked out (of 48) | 37 | 40 |
| assault | 57 mm hit before its first shot | 4 of 8 | 2 of 8 |
| assault | Pz IV knocked out by the 57 mm (total) | 7 | 9 |
| la-fiere (16 runs, on e067187) | tanks lost of 3 (band 1.5-3) / bridge holds | 1.31 MISS / 1.00 | 1.19 MISS / 1.00 |

Reading. drill-atgun-displace: every gun now kills its target and then, located (the tanks'
guns on it, HE coming), limbers up instead of duelling the fronts; but limbering in a pit takes
90-135 s and the tanks' HE at 1-1.15 km wrecks every gun before it is out (14-136 s): changing
position under accurate fire fails, as the 1945 bulletin says it did. The beaten-off rule is the
one that moves guns (drill-atgun-column: both guns limber after the column is shot up). The
2 remaining early finds in drill-atgun-assault are by halted observers (seed 7: Pz IV 1's
commander at 1,176 m at 18 s, before the tanks move off). La Fière moves within noise (one
tank fewer in 16 runs; the 57 mm already opened inside 400 m). Fingerprint (300 s, seeds 1-2):
kommerscheidt, singling, lanzerath and drill-tank-range identical; drill-atgun-column differs.

### 7.2 Manhandling, cover in the pit, La Fière (8 seeds each, `rb run --log`; la-fiere 16 runs)

Before: e2bce85 (= ec9518b for the simulation); after: 1549f87 (§2 manhandling, §3 covering a
place and cover in the pit, §4 defiles, §6 the 57 mm's order).

| drill | measure | before | after |
|---|---|---|---|
| column | limberings (16 guns) / guns moved by hand | 23 / 0 | 13 / 9 |
| column | tanks knocked out (of 48) | 40 | 39 |
| assault | limberings / moved by hand / Pz IV knocked out by the 57 mm | 6 / 0 / 9 | 3 / 2 / 11 |
| displace | limberings (16 guns) / guns knocked out while limbering | 16 / 16 | 2 / 2 |
| displace | guns knocked out (of 16), at the same times | 16 | 16 |
| displace | men of the detachments down (of 120) | 65 | 48 |
| la-fiere (16 runs) | tanks lost of 3 (band 1.5-3) / bridge holds | 1.19 MISS / 1.00 | 1.94 ok / 1.00 |

Reading.
- **Manhandling.** Traced (drill-atgun-column seed 1, the Pak 40 changing position after the
  column was shot up): before, the men did not go flat; all six served, the push was ample, and
  the gun still moved 4 m in 30 s: `platform_move` carried it back along its heading every tick
  (§2). After, it goes 59 m in 63 s to its alternate position and comes into action there.
- **Cover in the pit.** In drill-atgun-displace both guns are found by their blast and the
  tanks' HE comes at once; the detachments now get down instead of limbering (16 → 2), and
  fewer of their men are hit (65 → 48 down), but the guns are wrecked in the pit at the same
  moments as before: one HE hit on the shield always wrecks the gun (§9). In drill-atgun-column
  the crews go down under the Pz IV's fire and limber in the lull.
- **La Fière.** The tanks no longer wait at ~420 m for grenadiers who cannot come up across the
  marsh, and the 57 mm holds its fire until they reach the necklace. Seed 1: the second R35 is
  knocked out by Bolderson's bazooka at 76 m, the lead R35 at the mines by the 57 mm (195-175
  m) and Heim's bazooka, the Hotchkiss by both bazookas; seed 2: the 57 mm knocks out both R35
  at 190-170 m, the Hotchkiss wanders off the road by the mines and survives. Then the 57 mm
  changes position in the lull (moved by hand to its alternate position, seed 2). As in the
  accounts: the tanks came to the mine line and were knocked out there by bazookas and the gun.
- Fingerprint (`run --log` text, 300 s, seeds 1-2, e2bce85 against 1549f87's simulation):
  kommerscheidt and singling identical (no towed guns; their tanks never find a defile).

## 9. Open issues

- La Fière (traced, fixed in §7.2): the tanks waited at ~420 m for grenadiers held in the marsh
  and at Cauquigny (`TANK_LEAD_OPEN_M`), the 57 mm opened at its type's 400 m on the halted lead
  tank, and its wreck shielded the two others (4-5 m behind it) for the rest of the run, the gun
  firing into the wreck at the tank behind. Left: the three tanks close up nose to tail (no
  interval kept in a column of separate move orders), and a tank blocked by a wreck on a road
  does not go round it (the hulls' capsule check only stops it).
- Drill-atgun-assault, traced (§2): the gun, not its crew, gave it away, to many observers on
  the move; now 2 of 8 runs (halted observers) against 4 of 8.
- One HE hit on the shield (6-8 mm against an HE round's 15 mm "penetration") always perforates
  and usually puts the breech out; plausible for a direct hit, but there is no partial damage.
- Firing on a dead tank: fixed for a bail-out or a fire seen (§2 `seen_dead`); a tank perforated
  with its crew dead inside is knocked out at once, but one with its crew alive and still aboard
  is fired on until they bail out or it burns. Kept on purpose (checked 2026-12-10): a perforated
  tank whose crew stays in can still fire and move, and gunners of both sides kept firing until
  it burned or the crew were seen to bail out (the practice in the accounts; grade C, no manual
  wording found). What the gunner sees decides it, as now.
- Manhandling (fixed, §7.2): the gun was moved back by the vehicle step. The push now reaches
  the 1 m/s cap with six fresh men on grass (~200 W of work each, `PUSH_CP_SHARE` 0.8 of their
  critical power, D): perhaps fast for a 1.4 t gun over a field; not checked against a source.
- Cover in the pit (§3, §7.2) saves men, not guns: the tanks' HE still wrecks the gun in its pit
  within a minute in drill-atgun-displace (the shield rule above).
- The R35 commander fires his own MP 40 from the hatch at 600 m (existing crew rules).
- No 57 mm HE (historically right for June 1944), so the 57 mm cannot answer infantry.
- The lead change in `fire_mount` alters all vehicle gunnery at moving vehicles (Kommerscheidt,
  Singling and the tank drills): their bands and fingerprints were not rerun here (a full
  validate is needed; ~10-15 CPU-min for the vehicle battles).
