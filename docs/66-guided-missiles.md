# 66. Wire-guided missiles flown by the kernel

The general mechanism asked for in docs/35 §7.4 item 4: an anti-tank guided missile is not a
round resolved as a ray at the instant of the shot, but a body the kernel flies tick by tick
under its operator's control, whose hit does not depend on a range estimate and whose operator
must keep watching the target, exposed, until it strikes. First user: the 9M14 Malyutka (AT-3
Sagger) and its 9K11 man-pack team in the 1973 pack. Proven on a training-field drill against the
1975 trials (TRADOC Bulletins 1 and 2), not fitted on a battle (docs/27 §1).

## 1. What is modelled

**Data.** A round may carry `guidance = { kind, min_m, max_m, sd_settled_m, sd_gather_m,
settle_s, response_s, lead_s }` (rb-core `Guidance`; every number a `{ value, unit, grade, source
}` record; the loader rejects unknown keys). Its cruise speed is the round's `muzzle_v`. A mount
whose loaded round has `guidance` launches a missile instead of firing a ray; the gun armament's
stowage, loading (`load_s`: the next missile ready that long after the previous one *ended*)
and laying (`lay_s`) are reused, no new `Armament` variant. A man-pack launcher is a platform of
class `gun` served on foot by its team (docs/21), its `gun` spec the fire discipline; its
minimum range is the round's `min_m` (one place for it; the drill reads it through `GunView`).

**Flight** (rb-sim `kernel/guided.rs`; rb-core `guided.rs`, `World::missiles`, empty in every
scenario without missiles). Each tick is integrated in sub-steps of 0.05 s. The missile advances
at cruise speed along the operator's line of sight from his eye to the target (the centre of
what he sees of it: the whole vehicle, or the turret over a berm, rb-sim `exposed`). Its offset
from that line, across and in height, is the sum of:

- the **gather**: off the rails (geometry: the gunner sits up to 15 m from them) plus a scatter
  of sd `sd_gather_m` (across either way; in height from above, the missile climbs off the rails
  and is brought down), decaying with time constant `settle_s` while he can see;
- his **steering** across the line: he perceives the target's place late (first-order lag
  `response_s`), estimates its crossing speed with a lag `lead_s`, leads by that estimate over
  `response_s` with an error drawn per missile (the launcher's `gunnery.lead_err`, a share of
  the lead, as the gun layer's), and moves the missile at his estimated rate plus a correction
  toward his commanded point with time constant `settle_s`. A steady crosser is therefore hit a
  little less often (the lead error), and a sharp turn in the last seconds throws the missile off
  (the missile follows his estimate, which is late);
- his **tracking noise**: a stationary Ornstein-Uhlenbeck error per axis, sd `sd_settled_m` times
  his state (as the gun layer's: hands `weapon_handling`, × (1 + 0.5 suppression), training
  months through the launcher's `gunnery.skill_k`), correlation time `response_s`.

If he **cannot see** the target (the test of §1.1) he flies at his reckoning of it: the line he
last had, carried on across at the crossing speed he last judged; if he still sees the missile's
flare he steers it onto that reckoned line by the same law (the gather corrected), else his hand
holds its last rate and the missile keeps its offset from that line; either way his tracking error
wanders as a random walk. What he flies against is never where the hidden target truly is (§1.1).
If he is **pinned,
falls back, breaks, is down, leaves his post** (a served launcher) **or his vehicle** (a
vehicle's), or the missile has flown its wire's length (`max_m`), **control is lost** for good:
the missile flies on along its last velocity, falling, until it strikes the ground (docs/42 §2.1:
fire at the launch point "could distract the missile controller and cause the missile to go
astray"). The path strikes rising ground (the gather and steering offsets put it below the
ground) or a wall it meets below the wall's top. The tracking noise in height counts in the strike
but not as a graze in mid-course (the operator keeps the missile above the ground he sees; the
replay's point is kept 0.3 m above it).

**Strike.** At `TERMINAL_M` = 30 m short of the target's range (its range as he sees it; unseen,
its true range: the missile flies on past where he reckons it to be, §1.1) the flight ends in a
ray of the round's own code (rb-effects `fire_mount` with no dispersion and the exact range) from the
missile through the offset aim point, resolved as a gun's round (`resolve_rounds`): vehicle boxes,
plates, HEAT penetration, behind-armour effects, men hit or passed close, walls. Nothing about
armour is duplicated. The strike's range is reported from the rails. A missile that ends on the
ground or a wall bursts there (the round's fragments if it has any; else the report and blast).

**Doctrine** (rb-doctrine `GunDrill`, docs/21): the team takes as its target a tank its
operator himself sees (`GunView::operator_sees`), and the kernel launches only at one he sees
(§1.1); one missile in flight per operator (the kernel refuses a second launch, the mount is not
ready); not below `min_m`, not beyond the gun's
`effective_m` (the kernel also refuses below `min_m` and beyond `max_m`); while a missile flies
the gunner does nothing but guide it and the team leader neither shifts nor moves the launcher;
hold fire and `open_fire_m` as for guns.

### 1.1 The operator's own sight (2026-12-16; docs/65 §65.18.4)

"The operator must observe both missile and target and guide the one towards the other" (FM
100-2-3, docs/42 §2.2, A). One test, rb-sim `guided::operator_sees`, from the operator's eye, is
used at launch (rb-sim `fire_mount` refuses "the operator cannot see the target"), for the team's
choice of target (`atgun::gun_view` lists the tanks of the leader's belief its operator sees) and
in every tick of the flight. For a vehicle it is the vehicle senses' test of one held in view
(rb-sim `platform_senses::sees_vehicle`): the terrain lets more than `KEEP_TR` = 0.1 through to
its top or its hull middle, a port or sight of his holds the bearing, and the sight finds it
through the air, the smoke and the dark (rb-senses `vehicle_scale`; smoke under `SMOKE_OPAQUE`
= 0.05 hides it). For a point on the ground: terrain and smoke along the line at least 0.1. His
sight of the missile's flare: the same point test from his eye to the missile.

Before: a missile was launched on the believed contact of the man ordering fire, whatever the
operator 10 m behind the rails saw (El Firdan: ten of twelve rampart missiles at a tank he could
not see); the sight test of the flight was a separate one (one ray to the centre of what shows,
light and smoke together at least 0.1); unseen, the line froze while the offset still followed
the hidden target's true place (he was fed what he could not see: the miss was the crossing
speed times the time unseen, whatever the tank did), and the flight ended at the range he last
saw (95 m short of a tank 11 m off the line).

The scrape of a dug-in missile launcher is the launcher's size, 0.5 m about it, its spoil a low
ring (rb-sim `scenario_data`): the operator sights over it from his post away from the rails.
The 6 m gun pit with its 0.25 m parapet of a towed gun (docs/21) hid the field from a kneeling
operator behind it by 5 cm (two El Firdan missiles flown blind).

**Perception of the launch.** A shot stimulus and sound of the round's `report_db`; the launcher's
signature is its `gun.blast_mult` for `blast_s` (3× for 3 s: "almost never" seen, TB2 p. 13).
The missile in flight is not yet seen by anyone (queued, §6).

**Events and replay.** `Event::Missile { serial, platform, by, what, at }`: "launched", "control
lost: <why>", and the end ("hit", "miss", "ground", "wall"). The launch is also a
`PlatformShot` (so rounds-fired counts and fire cues see it). The replay's `missiles` list
(render/SCHEMA.md) holds each flight: launch time and point, operator, target, a sample every
0.5 s, when control was lost and why, how and where it ended.

**Deterministic:** draws only from the kernel's tagged streams (`tag::PLATFORM`, 0x4D15, the
missile's serial, the tick); missiles are flown in launch order; no hash-map order.

## 2. Parameters (1973 pack, `9M14 Malyutka`)

| key | value | grade | source / what it was built on |
|---|---|---|---|
| `muzzle_v` (cruise) | 115 m/s | C | Zaloga; gives 26.1 s to 3,000 m against 25 (FM 100-2-3, A) and 27 (TB2 p. 5, A) |
| `kind` | mclos | A | FM 100-2-3: "the operator must observe both missile and target" |
| `min_m` | 500 m | A | TB2, FM 100-2-3 (docs/42 §2.1) |
| `max_m` | 3,000 m | A | TB2 p. 5 |
| `sd_settled_m` | 0.8 m | D | **fitted** on TB1 p. 11, "better than 80%" hit, skilled operator, exposed tank, 1-3 km |
| `settle_s` | 1.8 s | D | **fitted** on TB2 p. 12, kill "over 60%" from 1,000 m and "falls off rapidly" closer |
| `sd_gather_m` | 15 m | D | estimate (the shape of the fall-off is `settle_s` and this together) |
| `response_s` | 0.5 s | D | operator's effective delay in compensatory tracking, 0.3-0.5 s (McRuer and Jex 1967, as commonly cited) |
| `lead_s` | 1.5 s | D | estimate; makes TB2 p. 25's "violent turn ... at the last few seconds" work |
| launcher `gunnery.lead_err` | 0.3 | D | the gun layer's (docs/21 §2) |
| launcher `gunnery.skill_ref_months`, `skill_exp` | 12, 0.5 | D | the trials' "skilled operator" taken as 12 months (the `veteran` preset); exponent an estimate |
| launcher `gun` | crew 3, min 1, emplace 300 s, blast ×3 for 3 s, open/effective 3,000 m | A/D | TB2 pp. 8-13 (team, set-up 5 min a missile, signature); the rest D |
| gunner's post | 10 m behind the rails, 4 m to the side | D | TB2: "Up to 15 METERS away from a suitcase SAGGER Launcher" |

## 3. Calibration on the trials

The anchors (docs/42 §2.2, grade A; the trials' tank an M60A1, front 3.63 × 3.27 m; the pack's
Centurion is 3.38 m wide, 3.0 m high): hit "better than 80%" for a skilled operator (TB1 p. 11);
first-round kill of a stationary, fully exposed tank at 1,000-3,000 m "over 60%"; hull defilade
at 1,500 m "only half as effective (31%)"; "At close ranges its effectiveness falls off rapidly"
(TB2 p. 12).

With independent Gaussian errors per axis and the aim at the centre of what shows: sd 0.8 m
against the Centurion's front (hull 3.38 × 1.65 m with the turret 2.7 × 0.85 m on it) gives
0.84; against the turret alone (2.7 × 0.85 m) 0.36. So **one fitted number** (`sd_settled_m`,
on the exposed anchor) gives the hull-down figure, which is **held out**: its ratio 0.36/0.84 =
0.43 against the trials' "half as effective" (31 % against "over 60 %", ≤ 0.52). With the
missile's 400 mm against at most ~146 mm of the Centurion's front, every hit on the front
perforates, so the model's kill (the range target's knock-out at the first perforation) equals its
hit; the trials' kill/hit of ~0.75 (60/80) is the behind-armour effect the umpire's rule does not
read, and the band on kills is therefore the hit band (§4). `settle_s` 1.8 s with the 15 m gather
gives ~0.4 at 500 m (4.4 s of flight) and ~0.83 from 1,000 m (8.8 s): fitted on the shape, A
for "falls off rapidly", D for the figure. Flight time is a consequence (held out): 26.1 s to
3,000 m.

## 4. The drill: `drill-atgm-range` (1973 pack)

Six lanes 800 m wide between 40 m ridges, a 9K11 team of skilled operators (`veteran`) in each,
four Centurion range targets per lane facing the team: exposed at 500, 1,000, 1,500, 2,000 and
2,950 m, and hull down at 1,500 m behind a berm (turret showing; 2.4 m when the expected values were
written, 2.2 m after the first runs, §4.1). Each team fires its four
missiles, one at a time: four first-round samples per lane per run.

**Expected values, written before the counted runs** (a Monte Carlo of the model as specified,
the gather's geometry included; one smoke run of seed 1 was made first to check the plumbing),
hit per missile:

| lane | expected hit | trials |
|---|---:|---|
| 500 m | 0.41 | "falls off rapidly" |
| 1,000 m | 0.83 | > 0.8 hit, > 0.6 kill |
| 1,500 m | 0.83 | > 0.8, > 0.6 |
| 2,000 m | 0.84 | > 0.8, > 0.6 |
| 2,950 m | 0.84 | > 0.8, > 0.6 |
| 1,500 m hull down | 0.36 | 0.31 kill |
| flight time to 2,950 m | 25.7 s | 25-27 s to 3,000 m |

**Results:** §4.1.

### 4.1 Results

Hits per missile (four a lane a run; `rb validate --era 1973 --only drill-atgm-range`, and the
first eight seeds read from `rb run` timelines):

| lane | expected | first 8 seeds (2.4 m berm) | `--runs 8` (2.2 m) | `--runs 24` (2.2 m) | band |
|---|---:|---:|---:|---:|---|
| 500 m | 0.41 | 0.25 | 0.31 | 0.30 | 0.15-0.6 (D, fitted) |
| 1,000 m | 0.83 | 0.84 | 0.84 | 0.84 | 0.65-0.97 (A, fitted) |
| 1,500 m | 0.83 | 0.75 | 0.78 | 0.85 | 0.65-0.97 |
| 2,000 m | 0.84 | 0.75 | 0.78 | 0.86 | 0.65-0.97 |
| 2,950 m | 0.84 | 0.91 | 0.91 | 0.86 | 0.65-0.97 |
| perforated, 1,000 m / 2,950 m | = hit | | 0.84 / 0.88 | 0.84 / 0.84 | 0.6-0.97 |
| 1,500 m hull down (perforated) | 0.36 | 0.25 | 0.47 | 0.40 | 0.2-0.45 (A, **held out**) |

Mean time of flight to impact (first 8 seeds): 4.1 s at 500 m, 8.5 s at 1,000, 12.8 s at 1,500,
17.2 s at 2,000, 25.4 s at 2,950 m; the test's flight (seed 3) 25.4 s over 2,946 m, 25.9 s to
3,000 m (sources 25-27 s). Over 24 seeds the operator's tracking error at the target, measured
from the strike points, has sd 0.76-0.86 m (0.8 specified).

What moved, and why:

- **The hull-down berm** (a scenario fix, not a fit). At 2.4 m it hid the lowest 0.24 m of the
  Centurion's turret as well as the hull (hull top 2.16 m on its 0.05 m sink): 0.27 over 24
  seeds. The trials' case is hull defilade, the turret wholly showing; the berm was lowered to
  2.2 m, after which 0.41 over the same 24 debug seeds, 0.40 in `validate --runs 24`. The band
  was not changed. At `--runs 8` (32 missiles) the lane reads 0.47, just over the band's top:
  **the bands are to be read with `--runs 24`** (96 missiles a lane; the binomial sd at 0.4 is
  0.05), as their sources say.
- **500 m** is below the expected 0.41 (0.30). The expectation's Monte Carlo ended the flight at
  the target's range; as built, the terminal ray takes over 30 m short, so the gather has 0.26 s
  less to decay; that Monte Carlo redone with the built timing gives 0.35. The rest (0.05) is
  within two binomial sd of 96 missiles. Left as it is: "falls off rapidly" is all the source
  says (D band).
- **The targets face their team.** In the first smoke run the targets faced north, and those
  off the lane's axis at 500 m were struck at a grazing angle on the side; they now face the team
  (`facing.toward`), as the trials' tank did. Done before the expected values were written.
- The strike's range in the events was the terminal ray's 30 m; it is now the distance from the
  rails (plumbing, before the counted runs).

## 5. Tests (`crates/sim/tests/guided.rs`, all pass)

| test | what it checks | result |
|---|---|---|
| `flight_time_to_3000_m_is_the_sources_and_runs_repeat` | the 2,950 m team's first missile reaches the target in 25-27 s scaled to 3,000 m; the same seed flies the same missile | 25.4 s over 2,946 m (25.9 s to 3,000 m); identical |
| `control_is_lost_when_the_operator_is_pinned_in_flight` | the operator pinned (suppression 4) 10 s into a 2,950 m flight: "control lost: operator pinned" at once, the missile strikes the ground short of 2,000 m, the event is logged (seeds 1-3) | all three |
| `a_sharp_turn_in_the_last_3_s_throws_the_missile_off` | the target turns across the line at 7 m/s 3 s before impact (seeds 1-12): at most half the stationary hits and at most 5 of 12; the operator keeps control | 4 of 12 against 11 of 12 |
| `the_missile_drifts_when_the_operator_loses_sight_of_the_target` | a dense smoke cloud 150 m in front of the operator from 8 s after launch (seeds 1-12): at most 3 of 12 hit, control not lost (it drifts) | 2 of 12 against 11 of 12 |
| `not_fired_inside_the_minimum_range` | no launch at a target nearer than `min_m` | holds |
| `not_launched_at_a_target_the_operator_cannot_see` (2026-12-16) | dense smoke over the 2,950 m team from the start (seed 1, 120 s): it launches nothing; a team in clear air launches | holds |
| `unseen_the_missile_flies_on_to_where_the_target_is` (2026-12-16) | the 2,000 m team's target drives straight away at 6 m/s while the operator is blinded from 8 s (seeds 1-4): control kept, the flight ends at the tank's true range (a hit or a miss), not at the range last seen | holds |

The drift test now holds its smoke cloud as laid (place, size, density): left to the smoke
model it spread and thinned, and with the one sight test of §1.1 (a vehicle seen again through
smoke over `SMOKE_OPAQUE`, 0.05, where the old test wanted 0.1) the operator saw the tank again in
the last seconds and brought the missile back: 6 of 12 hits where the test allows 3.

The turned tank shows its 7.6 m side to a missile 3-4 m behind it, so some still strike (4 of
12): a sharp turn throws the missile off the point aimed at, not off a long target. Python Monte
Carlo of the same law (a point target 3.4 m wide): a turn 1, 2 or 3 s before impact 0-0.02 hit,
5 s 0.48, 8 s 0.70; a steady crosser at 7 m/s 0.64.

Identity: `rb fingerprint --vs` the HEAD binary on valley-of-tears, valley-of-tears-crisis,
singling, kommerscheidt, la-fiere and eagle-troop-73-easting, seeds 1-3, state mode: IDENTICAL,
18 of 18.

## 6. Not modelled, and the rules queued

Not modelled: the missile seen in flight by the target's crew; the wire caught or cut (trees,
water, power lines: the 9M14's wire is not checked against anything); the launch-rail team
reloading under fire beyond the gun drill's existing rules; jamming and night (no night sight on
the 9K11: TB2 p. 29); several launchers controlled in turn by one operator (the 9K11's control box
takes up to four); misfires and missile failures (dud rate); a missile hitting a man; the
missile's own report and smoke trail as a cue for anyone but the shot stimulus at the launch;
vehicle-mounted launchers (BMP-1, BRDM-2: the mount and an aboard operator are supported, nothing
is entered).

Queued rules (the target's countermeasures; each to be built as a general rule with its source,
not for one scenario):

1. **The Sagger watch** (TB2 p. 23): a crewman or infantryman detailed to watch for launches; a
   launch seen from a vehicle within its range is a cue to react.
2. **The violent turn** (TB2 p. 25): a tank that sees a missile coming turns sharply or drives
   behind cover in the last seconds of its flight (the kernel already makes the turn effective:
   §5).
3. **Fire at the launch point** within 5-10 s (TB2 p. 26; CIA SR IR 75-16 p. 16): machine-gun or
   main-gun fire on the launch signature, to pin the operator (the kernel already loses control
   when he is pinned: §5).
4. **The missile seen in flight** by about 70 % of crews looking that way (TB2 p. 13), from its
   flare and the sound; it is what triggers 2 and 3.
5. **Artillery on likely launch sites** (TB2 p. 21): planned fire on ridges and tree lines the
   team must use.
6. **Smoke** (HC lasting 5-6 min, WP 1-1.5 min) between the launcher and the target, which the
   kernel already turns into a blind drift (§5) and, laid before the launch, into no launch
   (§1.1).
7. **Distraction by a near miss**: an operator who perceives a round strike near him in the last
   5-10 s of the flight loses accuracy (D: an inference from 3, no figure).
8. For SACLOS (the TOW, §7): the operator need only hold the cross-hair in the final 2-4 s; the
   same law with smaller `sd_settled_m`, `settle_s` and `response_s`.

## 7. Entering the TOW (not entered)

The BGM-71 TOW (1970; Israel received them during the 1973 war) enters as data: a round with
`guidance = { kind = "saclos", min_m 65, max_m 3000 (3,750 for TOW 2), ... }`, `muzzle_v` about
183-200 m/s (13-15 s to 3,000 m), `sd_settled_m` fitted on TB1's 0.88 hit at range, `response_s`
and `settle_s` shorter (the sight's tracker flies the missile: the operator only holds the
cross-hair), and FM 23-34's 1.5 s launch delay as the mount's `lay_s`. On foot as a `gun`
platform (the M151 or tripod team); on a vehicle (the M901, a Bradley) as a mount whose operator
sits aboard: the kernel loses control when he leaves the vehicle or it is destroyed. No kernel
change is needed for SACLOS as specified here; the difference is in the numbers.

