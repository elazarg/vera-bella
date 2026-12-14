# 19. Physique: body mass, fitness, load and fatigue

Status: December 2026. Who carries what, how fit each man is, what his work costs him and how
he recovers. Code: `crates/sim/src/physique.rs` (model, pack data, force generation), called
from the kernel (`movement`, `book_energy`, `change_posture`, firing) and the element tier
(`fidelity::element_step`). Record: rb-core `Physio` and `Load` (`crates/core/src/person.rs`).
Data: `[physique.<quality>]` in each pack's `pack.toml`, `[load]` in its `org/roles.toml`.
Drills and checks: `crates/sim/tests/physique.rs`, scenarios `drill-march-us`,
`drill-march-ger`.

## 1. What there was, and what was wrong

- Every man: body mass 70 ± 7 kg; load 15 kg + weapon + spare rounds + grenades (+ radio,
  second weapon); energy by Pandolf (1977) at every speed; one "fatigue" 0..1 that filled at
  (P − 450 W)/120 kJ and decayed with τ = 120 s only while he stood still (< 0.2 m/s,
  rb-effects `body.rs`).
- Fatigue did recover at rest (the doc comment was true), but **only at a standstill**: a man
  walking with 30 kg (Pandolf ~550 W) filled it, so a loaded walk of ~20 min exhausted
  everyone, and nothing below the 450 W line ever recovered on the move.
- Pandolf's walking equation was used for the 4.2 m/s rush, where its v² term doubles the
  cost (3.3 kW for a man with 30 kg against ~1.8 kW for running).
- No individual fitness; the same 450 W and 120 kJ for a 55-kg green replacement and a 90-kg
  veteran; the MG 42 gunner carried all 900 rounds of his team (49 kg), his two mates nothing
  of it; roles ignored physique.

## 2. The model

**Per man** (rb-core `Physio`): body mass; VO2max (ml/kg/min); W' (anaerobic work capacity
above critical power, metabolic kJ); `fatigue` = W' used (0..1); `endurance` = the share of the
time he could keep up his work rate already spent at it (0..1); energy (kJ).

**Metabolic rate** (`metabolic_w`): Pandolf, Givoni & Goldman (1977) walking with the load,
terrain factor 1.2; above the walk-run transition (2.2 m/s) the speed term becomes a running
cost of 3.3 J/(kg·m) joined to Pandolf at the transition; crawling ×3; lying still 1.2 W/kg
(≈1 MET, load on the ground); standing or kneeling still, only the worn equipment bears on him
(weapons, boxes and role kit are set down or on their mounts).

**Critical power and W'** (`book`): CP = 0.75 × VO2max (as metabolic power, 20.9 kJ per litre
of O2). Above CP, W' is spent at P − CP. Below it, W' recovers as Skiba et al. (2015):
dW'/dt = (CP − P)·(W' − W'bal)/W', i.e. τ = W'/(CP − P). So recovery is faster the further
below CP he works: lying recovers faster than standing under a load, and a slow walk still
recovers. Stress and cold: no source found that gives a size; not modelled.

**Endurance** (`book`): a rate that is the fraction a of VO2max can be kept up for
t(a) = 5700 · 10^(−3.1 a) min (Bink 1962: 8 h at 35 %, 1 h at 64 %, 9 min at 90 %).
`endurance` fills at 1/t(a), with the rate capped at CP (the excess is W''s; extrapolated past
VO2max, Bink's law spent a sixth of a man's endurance in one 5-s rush, which in the first
validation crop slowed every attacker within minutes); below 30 % of VO2max it recovers with
τ = 40 min.

Both updates are exact for a constant rate over the step, so a 1-s element step books what ten
0.1-s entity steps book (unit test `coarse_step_matches_fine`).

**Effects** (`speed_factor`, `agility_factor`):

| Effect | Law |
|---|---|
| Speed (every pace but the crawl) | × (1 − 0.56 · (load/mass − 0.29)⁺), clamped 0.5..1 (the old −0.8 %/kg above 20 kg at 70 kg, made relative to body mass) |
| Speed, fatigue | × (1 − 0.4 · fatigue) (as before) |
| Speed, endurance | × (1 − 0.4 · ((endurance − 0.5)/0.5)⁺): a spent man walks at 60 % of his pace, and straggles |
| Rush length | 6 + 4 (1 − fatigue) s, as before; fatigue now builds at the man's own CP and W' |
| Rising from prone (1.5 s; to kneeling 0.7 s) | × agility = (1 + (load/mass − 0.29)⁺) / (1 − 0.4 · fatigue) |
| Climbing a wall (`Terrain::climb_cap`) | the speed cap ÷ agility |
| Aim | hold error × (1 + fatigue) (rb-effects, unchanged) |
| Carrying a casualty | not modelled (no casualty carrying exists) |

**Load** (rb-core `Load`, all in `Kit::carried_kg`): `equipment_kg` (clothing and personal
equipment, fighting load, plus the pack's `approach_kg` when a scenario marches with the
approach-march load: `Builder::approach_load`), `role_kg` (spare-barrel case, magazines for the
team's automatic rifle, aid pouches), `crew_ammo_kg` (a crew mate's share of his gunner's
spare rounds), `mates_ammo_kg` (the gunner's rounds his mates carry). When a gunner fires, the
rounds' mass leaves his mates' loads first (belts handed up), then his own.

**Force generation** (`physique::assign`, after every scenario build through `scenario::all`):
men are drawn by troop quality from the pack (`--quality` presets `trained`, `green`,
`veteran`); in each unit, crew mates take their `crew_ammo_share`; then the physiques of the
men not `exempt` (leaders, runners, medics, vehicle crews) are handed out by load, heaviest load
to the highest score mass_weight·z(mass) + vo2max_weight·z(VO2max) + N(0, noise_sd). The body
mass draw stays where it was in the setup stream; VO2max and W' come from a stream of their own.

## 3. Parameters and grades

| Parameter | Value | Grade | Source |
|---|---|---|---|
| O2 energy | 20.9 kJ/L | A | mixed-diet RQ |
| CP_FRACTION | 0.75 of VO2max | D | Poole et al. 2016; Jones et al. 2010 (70-80 % in active men) |
| Bink t(a) | 5700 · 10^(−3.1a) min | B | Bink 1962 (industrial/laboratory work) |
| ENDURANCE_REST_FRACTION, _TAU | 0.30, 2400 s | D | estimate (FM 21-18's 10-min hourly halt gives back ~1/5 of an hour's use) |
| ENDURANCE_SLOW_FROM, _SLOW | 0.5, 0.4 | D | estimate |
| W' recovery τ = W'/(CP − P) | — | B (adapted D) | Skiba et al. 2015 (cycling; metabolic for mechanical power: the efficiency cancels) |
| WALK_RUN_MPS | 2.2 m/s | B | Hreljac 1993; Pandolf's range |
| RUN_COST | 3.3 J/(kg·m) | D | joins Pandolf; Margaria et al. 1963, di Prampero 1986 give 3.3-4.2 |
| LYING_W_PER_KG | 1.2 W/kg | B | Ainsworth et al. 2011 compendium |
| TERRAIN_ETA | 1.2 | B | Soule & Goldman 1972 / Pandolf 1977 (light brush) |
| CRAWL_COST | 3 | D | kept |
| LOAD_FREE_FRACTION, LOAD_SLOW | 0.29, 0.56 | T | the old law at 70 kg; Lothian 1921's one-third rule via Knapik et al. 2004 for the form |
| LOAD_AGILITY | 1.0 | D | direction from loaded rush and obstacle trials (Knapik et al. 2004; Treloar & Billing 2011); size estimated |
| FATIGUE_SLOW | 0.4 | D | kept |
| 1944 mass | 70 ± 7 kg | C | Karpinos 1958 (inductees ~68-70 kg) |
| 1944 VO2max trained / green / veteran | 50 ± 5 / 47 ± 6 / 51 ± 5 | D | modern US Army data as proxy (Knapik et al. 2004; Patton, Daniels & Vogel 1980) |
| 1944 W' trained / green | 80 ± 16 / 72 ± 16 kJ | D | Jones et al. 2010 (15-25 kJ mechanical) / 0.25 |
| 1916 mass, VO2max, W' | 63 ± 6.5 kg, 48 ± 5, 72 ± 15 kJ | D | stature series (Floud, Wachter & Gregory 1990); proxy |
| Napoleonic mass, VO2max, W' | 60 ± 6 kg, 48 ± 5, 68 ± 14 kJ | D | conscript stature series (Komlos; Floud et al.); proxy |
| 1944 equipment (fighting) / approach | 15 / +12 kg | D | FM 21-15 items; Knapik et al. 2004 historical loads; Marshall 1950 with care |
| 1916 equipment (raid, light order) | 9 kg | D | [7Bn], [SS-Bombers] |
| Napoleonic equipment (packs on) | 19 kg | D | ~60 lb with musket and 60 rounds (Haythornthwaite, secondary) |
| MG crew ammunition shares | gunner 0.2, Nr 2 0.4, Nr 3 0.4 (1916 MG 08: 0.3/0.35/0.35) | D | H.Dv. 130/2a as described in secondary works |
| BAR / Lewis helpers' magazines | 4 / 6 kg each | D | FM 7-10 (1944) |
| Selection weights, noise | 1, 1, 1 | D | memoir pattern, not measured |

## 4. What the pack says and what is code

Data: every distribution, the fighting and approach loads, role loads, crew shares, the
selection rule. Code (docs/12 §7): the laws themselves (Pandolf + running, CP/W' with Skiba
recovery, Bink endurance, the speed and agility factors), and two rules: at a standstill only
worn equipment bears on a man; a gunner's rounds leave his mates' loads first.

## 5. Gaps

- No hourly halts in the march doctrine; no dropping packs before an assault (the approach load
  is per scenario); no casualty carrying; ammunition carried by the BAR and Lewis helpers is dead
  weight (not fireable), and rounds cannot be handed between men.
- One physique table per pack (not per army): Napoleonic British and French draw alike.
- The MG 08 (69 kg with sled) and the MG 34/42 tripod are the gunner's alone if he moves.
- Stress and cold do not slow recovery (no sourced size).
- Per-man mass, fitness and load are in `rb probe` (the inspector), not in the replay: the
  viewer shows no per-person physiology yet, so the replay schema was not changed.

## 6. Drills and results

All from `crates/sim/tests/physique.rs` (seed 1 unless said; `-- --nocapture` prints them).

**Force generation** (`heavy_roles_go_to_the_stronger_men`, 30 seeds of the German Zug): MG team
and BAR team 73.4 kg, VO2max 52.6; riflemen 67.6 kg, 48.7. MG 42 team loads: gunner 34.9 kg
(18 kg of his rounds carried by his mates), Nr 2 35.4 kg, Nr 3 31.4 kg (was 49 / 22 / 22).

**Rush drill** (`rush_drill`; a rifleman 65 kg with 23 kg, a BAR gunner 75 kg with 31 kg):

| | rifleman | BAR gunner |
|---|---:|---:|
| rush speed, metabolic rate | 4.04 m/s, 1.54 kW | 3.92 m/s, 1.80 kW |
| getting up into it (all of it energy; above CP from W') | 5.8 kJ | 6.8 kJ |
| one long run: fatigue 0.5 / 0.9 after | 77 s / 217 s | 75 s / 299 s |
| 20 bounds of 5 s, 25 s down between: fatigue | 0.24 | 0.19 |
| 20 bounds of 5 s, 10 s down between: fatigue | 0.50 | 0.42 |
| fatigue 0.8 → 0.2, lying / standing | 120 s / 124 s | 85 s / 87 s |

Before: a rush cost 3.3 kW (Pandolf's v²), the same for every man; walking with the load filled
fatigue. The BAR gunner tires less than the rifleman because the selection gave him a fitter
man (CP 1170 W against 914 W).

**March drill** (`march_drill`; `drill-march-us`, `drill-march-ger`, approach-march load, 8 km in
column at the walk, no halts): median arrival 99-101 min, **4.8 km/h**, against FM 21-18's
2.5 mph with a 10-min halt each hour (~4.8 km/h on the move); the German Zug all in within
97-101 min. Endurance used at arrival: riflemen 0.58, MG team 0.79-0.84 (past 0.5 they slow);
across the men it follows (body + load)/(VO2max × body mass), r = 0.75 (German), 0.48 (US).
~390 kJ/km for a rifleman with 36 kg, ~470 kJ/km for the MG team with 43-47 kg.
Found on the way (doctrine, not changed here): the US platoon HQ (leader, sergeant, guide,
messengers) halts for good at ~3.6 km, ~48 min, with its Move order still held; one man
stops 60 m short. The same on level and rolling ground.

**Coarse and fine** (`coarse_and_fine_book_the_same_energy_and_fatigue`, company march, 1500 s,
12 switches, 172 000 element man-s): mean energy 764.0 coarse / 766.6 kJ fine, fatigue 0.021 /
0.019, endurance 0.122 / 0.122. Every switch conserves energy, fatigue, endurance and load
exactly (`fidelity::invariants`, asserted).

**Local ground in a column.** At every element step the leader's speed reflects current
load, fatigue, endurance and mobility. Each follower samples the grade and vegetation
underfoot along the local route, even when the leader has rounded a bend or crested a hill.
Velocity and metabolic work use the distance actually covered, including a shorter path
around a corner. A change of leader away from the head resumes individual movement.
The slope law and fatigue parameters are unchanged.

In the split-grade test in `crates/sim/tests/foot_weather.rs` the leader is on level
ground and a follower is climbing a 10% grade. In one second the follower now walks
1.032 m (formerly 1.464 m) and pays the uphill energy cost. In a separate test the
leader's fatigue changes to 0.8 between orders. The next step covers 0.964 m
(formerly 1.418 m). These are checks of consistency with the individual speed law.
They do not establish its empirical accuracy.

**Validation crops** (8 runs each, reference a943725 → this model; `rb validate --only`):

| | before | after |
|---|---:|---:|
| Lanzerath: attacker / defender incap | 36.8 / 7.6 | 33.5 / 3.8 |
| Lanzerath: frontal assaults fail (0.8-1.0) | 0.75 MISS | 1.00 ok |
| Kommerscheidt: German / US incap | 31.0 / 59.1 | 16.0 / 60.2 |
| Kommerscheidt: German tanks lost (1-6) | 0.88 MISS | 1.12 ok |
| Singling: US mediums lost (1-4) | 4.25 MISS | 4.00 ok |
| Singling: Germans who gave themselves up (5-40) | 5.38 ok | 3.12 MISS |
| Brécourt: German incap (15-40) | 5.1 MISS | 3.4 MISS |
| raid-1916: raiders incap or taken (0-0.25) | 0.57 MISS | 0.60 MISS |
| Maida: gap at the break (10-35 m) | 8.4 MISS | 13.7 ok |
| MISS count (1944 / 1916 / Maida) | 8 / 1 / 2 | 5 / 1 / 1 |

**Full validation** (`rb validate --runs 24`, a943725 → 5e0a885; the 39 bands both have): MISS
13 → 9. Now ok: survivor thorax 0.13, rounds per small-arms hit 72 → 88, Lanzerath frontal
assaults fail 0.79 → 1.00 and losses 3.9 → 14.6, Singling US mediums lost 4.25 → 3.92,
Kommerscheidt German tanks lost 0.96 → 1.12. Now MISS: hits under 274 m 0.82 → 0.79 (band
0.80), Maida sustained melee 0.17 → 0.25 (band 0.20; 0.38 in both 8-run crops, so noisy).
Still MISS: bullet lethality 0.44 → 0.42, Singling crewmen per vehicle and surrenders (3.9 →
2.7), Brécourt ×3, raid losses. (Hougoumont's bands are new in 5e0a885's tree and not compared.)

Why the attacks changed: men who bound often now tire. Getting up from the prone with a load is
5-7 kJ, most of it above critical power; German attackers at Kommerscheidt, bounding every
15-20 s, hold fatigue at 0.5-0.6 (speed × 0.77, hold error × 1.6) and come on slower and
shoot worse, so they lose fewer men and the defenders at Lanzerath fewer too. With the rising
work left out (ablation, 8 runs) the battles come back to the reference (Lanzerath defender incap
8.8, Kommerscheidt attacker 26.9). A first version booked the whole rise against W' and let
Bink's law run above VO2max (a 5-s rush spent a sixth of a man's endurance); both were fixed
before these numbers (§2).
