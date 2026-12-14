# 27. The expansion run (started 2026-12-11)

A day of coordinated work, about 24 hours of wall time, widening the simulator to other arenas,
technologies and battlefield roles, with the refactoring that makes each next encounter cheaper.
One coordinator session briefs agents in waves; this file is the plan, the rules every agent
works under, and the log. The encounters proposed in [docs/26](26-next-expansion.md) are the first
ones; the method is [docs/12](12-coverage.md); the growth order is [docs/18](18-growth-plan.md).

## 1. The aim: general rules, not fitted battles

Each new encounter should be simpler to add and more accurate out of the box than the one before.
That only happens if what an encounter teaches goes into rules and numbers that every encounter
uses. So, for every piece of work in this run:

1. **A new encounter is a held-out test.** Author it from sources, run it with the rules and
   numbers as they are, and record the first result before changing anything (docs/18 §7, the
   claim record). The first result is kept next to any later one.
2. **A gap is closed by a general mechanism or not at all.** If the encounter looks wrong, find
   what a soldier, crew or commander of any army would do differently, and model that (examples
   from the Golan: no shot with a friend in the line of fire; back off to ground the enemy
   cannot see; get onto the firing position before a long-range duel). A number moved to make
   one battle's bands pass, with no source of its own, is overfit; do not add one.
3. **Era and army differences are facts with sources.** Equipment (a gun's depression), training
   (months), organisation, doctrine a manual or an account states. A pack that differs from
   another pack in a number nobody can source is a defect to be listed in the ledger (§4).
4. **New rules arrive switched off for the packs they were not built on** (so parallel work stays
   comparable and the calibrated battles do not move under other agents), **and are queued for
   generalisation**: the ledger records the key, what it was built on and the evidence. A
   generalisation pass each wave turns queued rules on everywhere they are true, measures every
   battle with the panel (§5), and keeps what stays reasonably possible. A rule that helps one
   battle and makes two others implausible is wrong or incomplete, and that is the finding.
5. **Bands are wide and come from sources; plausibility is judged over several signs**
   (docs/12 §1). Do not narrow a band to the model or move it to meet the model.
6. **Scenario data describes the situation, not the answer.** Positions, strengths, ground,
   time, orders as the sources give them. No scripted outcomes; avoid per-scenario switches.

## 2. Rules for agents (read docs/08 §0 first)

- Builds, tests and simulations only through `tools/rbq` (`run|build|test`, your change as
  `--with FILE...`, `-q` goes before `--with`). Commit only your own files with
  `tools/commit.sh -m MSG FILE...`; never `git add -A`, `git add .`, `git commit -a`; no git
  worktrees. Other agents' half-done edits are in the tree: leave them, keep your hunks in shared
  files small, and if a build fails on someone else's file, wait and retry.
- One job at most about 10 minutes. No full `validate`; use `validate --era E --only NAME
  --runs 4`. Anything larger goes in your report as a request with a CPU estimate.
- Wait for jobs in the foreground (`tools/rbq run`, `tools/rbq wait ID`). No polling loops, no
  background shells. When your work is committed, report and stop; leave nothing running
  (`tools/rbq status`).
- Scratch files under `~/.cache/rb-agents/<your-name>/`, not in the repo and not in `/tmp`.
  Disk is tight (about 7 GB free): check `df -h /` before any download; downloaded data is
  untrusted (its own empty directory, `python3 -I`).
- Commit every step that builds, WIP included, with what is WIP said in the message.
- A scenario is *ready for the viewer* or `status = "wip"`. Nothing is called finished.
- Code that names a particular weapon, vehicle or army because data could not say it: add a
  line to docs/12 §7.
- Every new or changed number: value, unit, grade, source in the data file, and a line in the
  ledger (§4) saying what it was built or fitted on.
- Each new encounter gets a claims table in its write-up (docs/18 §4): claim, source, status
  (attested, inferred, authored), what it sets in the simulation; and the claim record of
  docs/18 §7 (what was frozen before the first run, the first result, what changed after).
- Report format: what you did; commits; the evidence (numbers, not adjectives); what is left;
  candidate general rules you saw but did not build; requests for the coordinator.

## 3. Workstreams

| Stream | What | Owns (files) |
|---|---|---|
| **G: generality** | The ledger (§4) and the panel (§5); the generalisation pass each wave; nerve and morale across eras; pack defaults so a new pack states only its sourced differences | `docs/28-calibration-ledger.md`, `tools/panel`, pack defaults |
| **A: armour** | The Golan on real ground: hull-down exposure, the defender's return to his position, the attacker's deployment from a defile; the 1973 tank rules tried on the 1944 tank battles; then BMP-1 with dismounts and Sagger teams; a second defensive battle on real ground | `crates/doctrine/src/tank.rs`, `crates/sim/src/kernel/platform*.rs`, `data/eras/1973/**`, 1944 tank doctrine |
| **K: scenario kit** | Real ground for any place (`tools/dem-crop`, land cover), siting helpers (crest, hull-down, dead ground), scaffolding and the checklist for adding an encounter in an hour | `tools/*` (new), `docs/11` |
| **E: encounters** | New arenas, technologies and roles, one bounded encounter each: Greek spearmen on broken ground; cavalry scouting and a courier, 1863; a Mark I tank on the Somme; indirect fire with an observer; a village; jungle at night; casualty evacuation | their pack directories, the doctrine file each needs |
| **R: refactoring** | The static-review fixes (tmp/STATIC-REVIEW), docs/09 work packages that unblock encounters, splitting oversized files where two streams collide | as briefed |

At most one agent edits `crates/sim/src/kernel.rs` or `crates/core` at a time; the brief says who.

## 4. The ledger

`docs/28-calibration-ledger.md` (stream G owns it; every agent appends). One row per parameter
or rule that is not plain equipment data: where it lives, its value per pack, grade, source,
**what it was built or fitted on**, where it is on and off, and its state: *general* (on
everywhere, measured on the panel), *sourced difference*, *queued* (built on one battle, to be
generalised), *suspect* (differs between packs with no source). The count of queued and suspect
rows is the run's measure of overfit; it should fall wave by wave.

## 5. The panel

`tools/panel`: every ready battle and a few drills, a few seeds each, through the queue, one
line per scenario (bands met, the main rates). It is the before-and-after instrument for a
general rule. The coordinator runs it between waves and logs it below. Usage: docs/08 §11.
It skips Hougoumont 1815 (one run is about 27 CPU-minutes, over the job cap; `--force` runs it),
and a per-scenario job leaves out the bands computed over a whole pack (wounds, hit ranges,
rounds per hit): those come only with `--whole-packs`. `tools/panel diff A.json B.json` shows
what moved (a band whose range was edited is marked BAND); `tools/panel rescore` puts a saved
panel's values against the ranges as they stand. `rb doctrine-diff` lists how the packs'
doctrine tables differ (the ledger's raw material).

Cost: 243 CPU-minutes for everything, of which the Napoleonic pack is 200 (Hougoumont-wall 54,
Quatre Bras 53 and 30, Maida 25, the cavalry drills). The remote pool is shared, so an agent
first fingerprints maida-1806, quatre-bras-1815 and hougoumont-1815-wall (seed 1) with and
without its change: identical means the battle cannot have moved and is left out; the panel is
then `--only-pack 1944,1916,1973` (43 CPU-minutes) plus the Napoleonic scenarios that changed.
Jobs go in at the default priority. Baselines: `docs/panel/baseline-c7f1270.json` (all packs),
`baseline-c7f1270-audited.json` (the same values under the audited bands, 46 of 63),
`baseline-223d1aa-no-napoleonic.json` (after A2's and I2's rules).

## 6. Waves (plan; the log below says what happened)

| Wave | Hours | Agents |
|---|---|---|
| 1 | 0-4 | G1 ledger, panel and baseline · A1 armour: real-ground defence and the 1973 rules on 1944 · K1 scenario kit · E1 Greek spearmen on broken ground |
| 2 | 4-8 | G2 generalisation pass 1 · E2 cavalry scouting and a courier, 1863 · E3 Mark I on the Somme · R1 static-review fixes |
| 3 | 8-12 | A2 BMP-1, dismounts, Sagger teams on the Golan · E4 indirect fire with an observer · E5 a village on real ground · G3 nerve and morale across eras |
| 4 | 12-16 | G4 generalisation pass 2 · E6 jungle patrol at night · E7 casualty evacuation and resupply · R2 as the ledger and collisions show |
| 5 | 16-20 | A3 second defensive tank battle on real ground (held-out) · E8 as chosen from results · K2 kit from what the encounters needed |
| 6 | 20-24 | Integration: panel, gallery rebuild and viewer publish, docs, the next plan |

## 7. Log

- **2026-12-11, before wave 1.** Valley of Tears stands on SRTM ground with the sun and gun
  elevation limits; four general tank rules came out of it (docs/24 §7); bands not met on the
  real ground (4 seeds: holds 0.25, exchange 1.5). Handed to stream A.
- **15:20, G1 done in 25 minutes** (`10c5097`, `cf9f339`): the ledger (72 rows: 15 general, 14
  sourced, 13 queued, 30 suspect), `tools/panel`, `rb doctrine-diff`, the baseline
  `docs/panel/baseline-6ec2661.json`: 48 of 63 bands met; Brécourt 0/4 (never taken, on every
  run on record), Valley of Tears 2/5, Singling 5/7, Omaha 3/4, raid-1916 2/3, and single-run
  misses in the Napoleonic battles. Panel cost: 110 CPU-minutes, 12 minutes of wall time on
  the remote workers.
- **The agents work faster than the wave table assumed**, so slots are refilled as they free
  rather than in fixed waves. Started at 15:25: **E2** cavalry scouting and a courier, 1863 (on
  real ground with the kit); **I1** the open-order infantry assault as general rules (Brécourt,
  Omaha Dog White and the 1916 raid miss together); **R1** the Rust-built 1944 scenarios into
  data files, bit-identical (docs/09 WP 2.7). The static-review fixes planned as R1 were
  already in (`1c6601f`, `1a9a54f`, `4ac814f`).
- **Queued for the next free slots:** pack defaults in `doctrine_table!` (docs/28 §8, after
  A1 leaves tank.rs); walls that block movement as a general rule (now a per-scenario switch);
  nerve and morale across eras (ROUT_ON, FALLBACK_ON/OFF, CO_DOWN_SHOCK: fitted on Maida and
  Little Round Top), after E1 leaves the close-order code; Mark I on the Somme (after A1
  leaves the platform code); indirect fire with an observer; a village on real ground.
- **15:32, K1 done in 35 minutes** (`6ec2661`, `06b812f`, `64e1108`, `901a109`, `098fba3`,
  `576ae5a`): `tools/dem-crop --fetch`, `tools/site` (profile, sees, crest, dead-ground, carry),
  `tools/osm-crop`, `tools/new-scenario`, docs/11 §0 "Adding an encounter". Two proofs, about
  10 minutes of tool work each, and both found the authored ground wrong in ways that matter:
  at Little Round Top the 30 m data has the Alabamians starting 3-4 m above the Maine line
  (the scenario has them climbing 18 m); at Kommerscheidt the 160 m Kall gorge is missing and
  prone infantry see 11 % of the "900 m of open slope". Requests: a polygon or raster key for
  land cover (area formulas at every grid node are slow: 612 entries, 38 s to load), a water
  kind, a see-through fence material, `crest` along a polyline.
- **Started 15:35: V1** the viewer (the real-ground replay, large maps, relief and contours,
  the new eras' figures, a quality menu) and **E6** a jungle patrol by day and at night,
  data-first (a held-out test of the senses and of beliefs about friends, and of what a new
  theatre costs to stand up). Seven agents in flight: A1, E1, E2, I1, R1, V1, E6.
- **Added to the queue:** the existing battles onto real ground with the kit, as a held-out
  test of what their authored ground was hiding (Little Round Top, Kommerscheidt first);
  land cover as a raster with water and fences (after R1 leaves the scenario format).
- **15:40, A1 done in 50 minutes** (`90c94c4`, `c7f1270`; docs/24 §8). The Valley of Tears on
  the real ground: what moved the bands was a sourced description, not a rule: the Syrians
  starting as two columns at the ditch breaches (Rabinovich; Sahar) meets all five bands alone
  on both cohorts of four seeds (holds 0.75 and 1.00). One general rule built: a hull-down
  vehicle is judged and laid on by what shows (`platform::exposed`; the crews were laying on
  the berm), no key, on everywhere. `line_of_fire_m` on in 1944 (every band in the same
  state). `face_armour_rad` tried in 1944 and not flipped: it moves Singling's US mediums out
  of band. Gun elevation limits: no refusals logged (the crews never try); geometrically the
  Syrian -5/-6 deg binds for 3 % of pairs at 0.5-1 km and 7 % under 500 m. Found, not built:
  the berm does not stop or slow a gun round (and by FM 5-103 and Young 1997 it should not
  stop one; it should cost 10-20 % of the energy); detection ignores how much shows; crews
  stay up on the ramp and draw 20-50 rounds; the column fans out tank by tank.
- **Ruling on a rule with no key:** "judged and laid on what shows" is true of any crew in any
  year, so it stays on everywhere unless the panel shows a battle moved out of its bands
  (§1.4 is for rules built on one case's needs; a defect fixed is not one). The full panel at
  `c7f1270` is running (about 175 CPU-minutes, remote workers) and is the baseline for the
  agents now changing rules.
- **Started 15:50: A2** general armour rules, each measured on every tank battle: fire and
  shift (FM 5-103), deployment from column to line at doctrine distances (FM 100-2-1; FM
  17-33), detection by what shows, 1944 gun elevation limits, the Singling sign under the
  hull-down rule. **E3** a Mark I of 15 September 1916, data-first: the held-out test of the
  armour model at its other end. Eight agents in flight: A2, E1, E2, E3, E6, I1, R1, V1.
- **Queue:** round energy and yaw after passing earth (needs kernel.rs, after E1); indirect
  fire with an observer, the barrage lifting on what he sees (after E1); BMP-1 with dismounts
  and Sagger teams (after A2); archers and men-at-arms (after E1); a Bailey bridge and sappers;
  pack defaults; walls; nerve across eras; the existing battles onto real ground; land cover
  as a raster with water and fences.
- **16:01, panel at `c7f1270`** (`docs/panel/baseline-c7f1270.json`; 4 runs for every
  scenario; 243 CPU-minutes, 20 minutes of wall: more than estimated): 49 of 63 bands. Against
  `6ec2661` three battles moved for a code reason. Valley of Tears 2/5 -> 5/5. Kommerscheidt
  3/3 -> 3/3. Singling 5/7 -> 4/7: "Germans who gave themselves up" 10.25 -> 2.50 (band 5-40)
  went out, so one of A1's two rules moved a 1944 band; A2 has it as its first task (8 seeds
  at each of the three revisions, the mechanism from a trace, then fix, explain or switch the
  rule off in 1944). The Napoleonic differences in that diff are 2 runs against 4, not code:
  `tools/panel diff` now says so when the run counts differ.
- **16:05, E1 done in 70 minutes** (`d21d277`, `dca8258`; docs/29). The `classical` pack: two
  bodies of 96 hoplites, 12 files of 8; `ridge-open` and `ridge-outcrop`, both wip. The files
  part at a rock and close up 28 s later with one new close-order rule (`pass_m`: a man whose
  way is blocked falls in behind the next file; off in every other pack, queued: row C7). The
  held-out result: the contact between two formed bodies is not plausible. Men have no body
  space, so the bodies walk through each other; the thrust distance is a constant 2 m, not the
  weapon's reach; the fear that breaks the waiting body in 16-20 s is the 1944 trench-assault
  rule, and the attacker feels none; no shield or armour by region; no file leader or closer.
  Also found: a man whose place lies beyond a short unclimbable wall stops at the wall and
  never routes round it; men stick at the corners of a closed outline.
- **Shared tools fixed by the coordinator:** `tools/commit.sh` no longer rebuilds a checked
  candidate when HEAD moved only in files outside the build (`a6317e8`: E1 had four candidates
  overtaken by notes commits); `tools/ledger --write` recounts docs/28 §1, and the ledger may
  be committed with other agents' rows in it (rows A1 G14, T9b, T3b and E1 C7, C8 are in).
- **16:15, Valley of Tears, 16 seeds it was not developed on** (101-116, at `c7f1270`): all
  five bands met: holds 1.00, Israeli tanks knocked out 13.8 (5-15), Syrian 30.0 (20-45),
  exchange 2.17 (2-6), median Israeli perforation range 1,280 m (300-1,500). Ready stays.
- **16:25, M1 started** in E1's place (the only agent in `kernel.rs`): close combat between
  formed bodies as general mechanisms: body space, strike distance from the weapon's reach,
  one rule for the fear of an enemy in contact (replacing the trench-assault constant N8 where
  it serves two cases), protection by body region; measured on every close-order battle, the
  classical scenarios kept as the held-out test.
- **16:30, V1 done in 50 minutes** (`60d0c3f`, `75d532a`, `68162ed`). The viewer on large real
  ground: terrain in chunks at four levels of detail (Valley of Tears frame time 9.3 s -> 3.5 s
  in software GL), shadow map centred on the ground in view, the opening view frames the
  forces, hillshade at overview zoom, contours (`C`; 10 m, heavy at 50 m), true-north arrow,
  scale bar; a Quality plate (3D figures, tanks, shadows, trees; kept between visits); the
  1863 era's look (it was drawn as Napoleonic) and hoplite sprites. Not possible yet: the sun
  moving through a replay (the export gives its direction at t = 0 only; `meta.sun` needs the
  scenario's lat, lon, date, time, utc offset, north).
- **16:30, I1 done in 70 minutes** (`03e6c17`, `2dde33b`; docs/31). The three assault misses
  share a cause: the attack is lost at 1-8 m against men below cover whom the attackers do not
  see, with the usual answers blocked. Brécourt: the team files through a 4 m gate into a bay,
  masks its own fire, may not grenade at 6-8 m, and is shot down in 20 s by one MP 40. Omaha:
  the support position stays 310 m below the crest and falls silent; bounds point into the
  minefields and are turned back to where the man lies, so he stands and drops every 8 s for
  ten minutes. The 1916 raid: only the lead pair threw (2 bombs each of 48 in the squad).
  Kept: the throwers behind the lead pair throw (SS 107, SS 143, FM 21-100; row I11, general;
  every 1944 scenario identical, raid-1916 losses 0.44 -> 0.42). Tried and dropped: covering
  fire by the half that is down (it brought men up on a knee in the open; row I12, queued).
  None of the three battles is fixed.
- **16:35, I2 started** on I1's list as general mechanisms: a bound that follows a route and
  is not begun when it goes nowhere; the base of fire displaced forward (FM 7-10); the entry
  (bomb from outside the cut, spread along the lip, in on the burst); covering fire from a
  covered fire position; the 1-3 m duel round a traverse. **G2 started 16:30**: the existing
  battles on the real ground beside the authored ones (Little Round Top, Kommerscheidt,
  Brécourt), nothing else changed: a held-out test of the rules. Nine agents in flight: A2, E2,
  E3, E6, G2, I2, M1, R1 (and the coordinator's build-profile check).
- **16:35, the queue builds with the incremental `fast` profile** (`ba228b6`). At 16:33 sixty
  jobs were waiting on builds, each about 3 minutes, one at a time, on this machine (the
  remote workers run jobs, not builds). Measured under the same load: an rb-core edit rebuilds
  in 13 s, an rb-doctrine edit in 5 s. Results bit for bit those of `release` on six scenarios
  of five packs; the binary runs 15-30 % slower. Thirty minutes later the queue was at 20.
- **16:40, E2 done in 75 minutes** (`24dcdae`, `a7012f2`, `39a95e9`, `9d1ac85`; docs/30). The
  8th Illinois vedette at Marsh Creek on real ground, a courier and Gamble 3.2 km back, as a
  pair on the same seeds. First result with the rules as they were: no message was sent and
  the post was shot up as a halted squadron. Built as general mechanisms: the report as
  content (what, how many, heading, when SEEN; the receiver keeps the observation time; one
  witness is one witness), the outpost duty as doctrine data (count, when to report, fall
  back), the courier (any mounted man with a message rides to its addressee), `rb
  belief-track`. Result (4 seeds): sent at once, the first rider reaches Gamble at 11-13
  minutes with "1 to 14 men, heading unknown"; the full count (258-327 against a true 290)
  arrives at 21-22 minutes in both branches, nine minutes old, the column 400 m further on.
  Holding the report costs ten minutes of knowing something and gains nothing, because the
  corporal counts alone: the post does not pool what its men see. Not expressible yet:
  pooled observation, relay through the reserve, a courier following the road, dust, and a
  commander who acts on what he believes. The scenarios stay wip (not yet seen in the viewer).
- **Registry lines landed by the coordinator** (`0cffc02`): `packs.rs` and `main.rs` held
  three agents' lines, some for files not yet committed, so nobody could commit them. Queued
  as refactoring: no hand-kept registries (the pack file lists and BUILTIN generated from the
  tree), after R1.
- **16:42, viewer published** (version `1797007345-a8f7`): V1's changes and the Valley of
  Tears replay with the Syrian columns (seed 1 at `c7f1270`: the attack broken at 540 s).
- **Started 16:40: E7** 73 Easting, 26 February 1991, a new `1991` pack, data-first: thermal
  against optical sights in a sandstorm, stabilised guns firing on the move, long-rod rounds
  through sand berms, with Biddle's sourced counterfactuals as pairs. Nine agents in flight:
  A2, E3, E6, E7, G2, I2, M1, R1.
- **17:00, E3 done in 75 minutes** (`9a999ee`, `baf6484`; docs/33). A Mark I male, D1 at Hop
  Alley, 15 September 1916, from data only, with its no-tank twin. First result, frozen: the
  tank reaches the trench at 05:25-05:26 (the plan said about 05:30; the speed was not set
  from that) untouched by 6-50 bullets a run, and the Germans are shaken at 190-220 s instead
  of 720 s or never; but Hop Alley is never taken in 4 seeds (band 0.5-1), 16-20 of 31
  Germans stay, and the KOYLI lose as many with the tank as without (15-27 of 41). Not
  expressible: sponson arcs (every hull mount's arc is centred on the bow, so the starboard
  6-pounder never fires), two gunners in one role, ditching, breakdown, hulls crushing wire,
  bullet splash, the terror of a weapon never seen. Found on the way: a vehicle's machine
  guns have no friend check (95 hits on the infantry beside it in one run; sent to A2), and
  the 1944 tank-infantry drill is applied to 1916 Germans because it is code, not pack data.
- **Started 17:05: D1** a pack stands on a base pack and states only its differences (the
  loader side; three packs copied tables today); **W1** routing round walls for men on foot
  and `walls_block` as the measured default (E1's findings; the kit now writes real buildings
  as walls); **V2** the viewer for the new encounters (a report's journey, the Mark I, jungle
  and night), and whether each is ready to be seen. Ten agents in flight: A2, D1, E6, E7, G2,
  I2, M1, R1, V2, W1.
- **Queue:** platform generality (mount arcs with their own azimuth, every gun fought, gap
  crossing and ditching, wire crushing, splash, tank-infantry cooperation as pack doctrine),
  after A2; fear of the unfamiliar weapon with M1's contact rule; indirect fire with an
  observer, after R1 and M1; no hand-kept registries, after R1; land cover as a raster with
  water and fences; BMP-1 dismounts and Sagger teams; archers and men-at-arms; a commander
  who acts on a report (E2); doctrine defaults in code (docs/28 §8 (a)), after A2 and I2.
- **17:10, E6 done in 95 minutes** (`05b9b9e`, `d710c02`, `06691df`, `93caddf`; docs/32). A new
  pack `1943-pacific` from data only (registered `1ba0513`): a US patrol of 16 in file on a
  jungle trail against six Japanese lying beside it, by day, at dusk and at night; `rb
  friend-track` measures who holds a fresh mark of whom. Result: by day contact by sight at
  12-20 m; at night the head walks past six men 5-9 m off the track in 4 runs of 4 and nobody
  ever knows. How many comrades a man has a fresh mark of is the same by day and at night
  (about 5 of 15), because a flat 20 m "friend heard" constant sets it, not sight; an enemy
  man is never heard at all. The patrol loses its main body in the first minute in every
  light: each man keeps station on the leader's believed position, not on the man ahead.
  Bearers and signaller did nothing a rifleman would not. Copied rather than stated as a
  difference: 4 weapons, about 130 lines of doctrine, 133 lines of roles, the physique tables.
- **Started 17:15: S1** hearing as physics (the sound of a man moving, friend or foe, by
  pace, ground, vegetation and ambient noise; the other side's voices; light under a canopy),
  each behind a pack switch, on in the Pacific pack, measured on the panel with the switches
  on everywhere; and the design of keeping touch in a file for the infantry agent. Ten
  agents in flight: A2, D1, E7, G2, I2, M1, R1, S1, V2, W1.
- **Queue, added:** keeping touch in a file and pace by light (doctrine, after I2); a
  casualty carried by bearers and a signaller's set (roles); per-army physique; scenario
  variants in one file.
- **17:25, G2 done in 55 minutes** (`f15d384`, `27b3d90`, `28f4a42`, `4c2aaaf`, `447935a`,
  `31cc7e6`; docs/34). Three existing battles on real ground beside the authored ones, nothing
  else changed, all wip: `little-round-top-1863-real`, `kommerscheidt-real`, `lanzerath-real`.
  Every band is in the same state on both grounds, and the fights are not the same fights.
  Kommerscheidt: on the authored plane the Germans fire from the start at 760 m and the three
  Shermans are gone in six minutes; on the real ground the German start is dead ground, the
  first fire is at 514 m, one Sherman is lost and the fight is at the hedge at 25-35 minutes
  (US tanks lost 2.62 -> 1.12; the account has none lost). Lanzerath: 170 m of open field
  before the ditch where the authored ground had 76 m; the attackers go to ground at the
  shoulder and stay (median hit range 102 m -> 308 m): the missing rule is what a section does
  when the next cover is beyond a bound under fire (sent to I2). Little Round Top: the same on
  both grounds, and wrong on both (5 of 6 bands missed; it is wip, so the panel never showed
  it): nerve and close combat, not ground (sent to M1); the Confederate pace of 0.6 m/s
  (ledger C1) was compensating for a 10 % climb the real ground does not have: the frame of a
  formed body ignores slope (sent to M1). Brécourt not built: the ground is flat on both; it
  is the layout that contradicts the sources (the 2022 excavation: the attack came first from
  the north). Bands that look wrong against their own sources: Kommerscheidt's two tank bands.
- **Started 17:30: B1** an audit of every band against its source, blind to the model's
  results (it proposes changes with quotations; the coordinator applies them), and Brécourt's
  layout from the sources; **K2** the kit's second pass from its users' lists (locating named
  points, cutting from an old frame, carrying every coordinate, the canopy in radar elevation,
  creek widths, one command for the common case). Eleven agents in flight: A2, B1, D1, E7,
  I2, K2, M1, R1, S1, V2, W1.
- **17:45, B1 done in 20 minutes** (`588049d` .. `09bf320`; docs/38, docs/39,
  docs/panel/bands-proposed.toml). Every band of five packs against its source, by an agent
  that was not allowed to see a run: 88 bands, 57 sound, 7 too wide, 2 wrong, 6 measuring
  something the scenario does not model, 13 unsourced, 2 not reached, 1 no test (the Valley of
  Tears end rule stops the run at the count its band measures, S7). The 13 bands in the
  Napoleonic cavalry.toml were not in the audit. Brécourt laid out from the sources: the
  scenario has the base of fire and the field on the wrong side, lacks a second MG 42, and asks
  for three guns in 30 minutes where the record of the time has two.
- **17:59, the audit's changes applied** (`31c4a87`): seven ranges, none widened (Kommerscheidt
  US tanks lost 0-3 -> 0-1, German 1-6 -> 1-5; Singling crewmen per tank 0.4-2.0 -> 1.5-3.5
  and mediums lost in the first hour 1-4 -> 0-2; Brécourt US incapacitated 2-8 -> 1-5; the
  1916 wire drill 15-60 -> 0-10 lanes for HE; Valley of Tears median kill range 300-1500 ->
  300-915 m), and 18 source strings. The c7f1270 values under the audited ranges: **46 of 63**
  (was 49; `docs/panel/baseline-c7f1270-audited.json`, made by `tools/panel rescore`). The
  new misses name things: tanks lost too fast at Singling and Kommerscheidt, a wire rule that
  takes no account of shell and fuze, a Golan slice that opens too far out. `panel diff` marks
  an edited band, so a band's change is not read as the model's.
- **17:51, A2 done in 2 h 10** (`9e7a77e`, `f043bf3`, `6b76e9c`; docs/24 §9). Singling's
  regression explained: before "lay on what shows", US gunners laid on hulls hidden behind
  garden walls and house fronts and the shot went through, because the wall rule is linear in
  energy (a 75 mm shot passes about 110 m of stone): hull perforations 21 -> 14, turret hits
  5 -> 35 of which 34 stopped. The rule stays; the wall physics is the defect (A3). The
  line-of-fire rule had two faults (stale beliefs held the gun; a masked tank halted and fired
  nothing): fixed, and extended to men on foot and every mount (Flers: British bullets on
  their own tank's infantry 26 -> 0 in a scratch test). Built and measured: fire and shift
  (on in 1973; off in 1944, where one Singling band leaves), deployment from column (Syria,
  sourced distance), 1944 gun elevation limits (on), detection by the area a vehicle shows
  (off: it helps the Golan and moves a Singling band; needs 16 seeds). Held-out
  kommerscheidt-real: unchanged by A2's rules (1.00 / 1.12 / 1.25).
- **17:57, K2 done in 30 minutes** (`e3c9fad` .. `4ba250b`). The kit's second pass: `site
  locate` (named points), `dem-crop --frame` (cut from an old layout), `site carry` carries
  every coordinate and reports what it did not, `crest` along a polyline (Valley of Tears
  ramps: 361 m off -> 100 m), `sees-line`, `covered-route`, `osm-crop --along` (walls along a
  way), `dem-crop --canopy` (the radar surface under woods lowered 8 m: checked against the
  NRW bare-earth model: +7.8 m -> +0.4 m where fitted, +9.1 -> +2.0 m held out at Germeter),
  water at its mapped width with bridges listed, `site report`, and `tools/real-ground`: one
  command, 11 s, for elevation, land cover and a scenario skeleton. Hand work for an encounter
  on real ground: about an hour -> a few minutes, apart from the period-map review and the
  registry. The format still has no water, no fence, no building but walls, no polygons.
- **17:56, the queue.** Seventeen builds waiting, the remote workers idle, four commits each
  rebuilding whenever another landed (one waiting 16 minutes). Two changes (`4d68595`): a
  binary is keyed by the newest commit that changed `crates/`, `data/` or `Cargo.*`, not by
  the commit asked for (five docs commits in a row had each cost everyone a build and their
  cached results); and commits that need a build take a lock and go one at a time, each built
  once, ahead of experiments. The first commit under it landed in 80 seconds.
  *Coordinator's error, 17:57:* a here-document in my shell ended early and ran part of the
  commit test in the repository: two stray files (`crates/a.rs`, `crates/b.rs`, 18 and 14
  bytes, untracked, in no crate) existed for about a minute and were removed; nothing was
  committed or built from them.
- **Started 17:53-18:05: A3** one sourced rule for any round through any cover (Young's and
  the protective-design equations; residual velocity; the manuals' small-arms tables as the
  check), then the two decisions A2 left open on 16 seeds; **P2** vehicles as data (each mount
  with its own arc and crew, every gun fought, gap crossing and ditching, wire crushed,
  breakdown, a 1916 tank table, cooperation as pack doctrine); **G3** Brécourt and the Valley
  of Tears crisis laid out as their sources have them, as new wip scenarios beside the present
  ones, claim record first, with K2's kit (its first user). Eleven agents in flight: A3, D1,
  E7, G3, I2, M1, P2, R1, S1, V2, W1.
- **18:15, V2 done in 75 minutes** (`9213290`, `18b4d22`, `a7db3a4`). The viewer for the new
  encounters: a carried message is drawn on its way (the carrier's letter and trail, a line to
  the addressee, a ring and "report in at 11:12" on delivery; the Marsh Creek orderly's 3.2 km
  ride can be followed); a rhomboid tank for the Mark I-V with sponsons and the 1916 paint; a
  Pacific era with a rainforest look and a canopy that opens when the men are under it; the
  feed folds repeated nerve changes. Old replays unchanged (raid-1916 pixel-identical;
  Singling differs only in the folded feed lines). Its judgement: the jungle patrol by day can
  be followed; the vedette, Flers and the night patrol cannot yet be judged, because what the
  report said, what Gamble then believes and who believes what about his comrades are not in
  the replay, and Flers at 05:15 is too dark to tell the tank's shape. All stay wip.
  Screenshots looked at by the coordinator (`~/.cache/rb-agents/V2/ved-680.png`,
  `mk1-day2.png`, `flers-630.png`): as described.
- **18:17, viewer republished** (version `1797013019-3e86`, 112 files: the 11 viewer files
  V2 changed; replays and index as before).
- **Ruling, Flers' light:** the simulated light stays (05:15, before sunrise); the display
  adapts its exposure to the ambient level, as the eye does (V3).
- **Started 18:20: V3** the export of what a man believes (a report's content, sightings held,
  marks of comrades and enemies) and the viewer's "as he believes" view; exposure that adapts
  to the light; the sun from the scenario's place, date and hour; thinner gallery files; the
  vehicle model from data instead of a name pattern. Eleven agents in flight: A3, D1, E7, G3,
  I2, M1, P2, R1, S1, V3, W1.
- **18:35, I2 done in 2 h 05** (`914f6be`, `223d1aa`; docs/31 §6). Three assault rules, on
  everywhere, no band changing state. (1) A bound that mines close: at Omaha a squad's men lay
  at a minefield's corner rising and dropping every 4 s for ten minutes; a halted man now goes
  to the nearest place he can reach without crossing believed mines and does not rise for a
  step under 1.5 m. (2) The base of fire follows the assault: it never moved because the wire
  team at the road counted as the rearmost assault element and every new position had to see
  a crest no lying man can see through grass; now only squads that have gone on count, and a
  line of fire is enough. Omaha's crest taken 0.25 -> 0.75 of runs (losses still 9-10 against
  0-6). (3) Entry: a grenade from outside the cut into the stretch a man is about to enter,
  in on the burst (SS 143, FM 7-10); and a withdrawing man who has lost his leader goes back
  on his own. Brécourt German losses 6.75 -> 9.75 (still 0 of 4 bands, on a layout the sources
  contradict); raid prisoners 7.0 -> 8.25, raiders lost 0.44 -> 0.38 (band 0-0.25). Also: no
  rifle shot through a friendly vehicle; the German 1944 infantry numbers that differed from
  the US ones without a source now take the general values (rows I1-I5 general; one Singling
  band MISS -> ok). Tried and dropped again: covering fire by the half that is down (Omaha
  losses 9.25 -> 12.25). Unexplained: `drill-mine-lane` success 1.0 -> 0.5 (no band watches
  it): first task of I3. The raid's trench duel: 14 raiders put down at 3.5 m or less; 28 of
  66 German hits by men already wounded and still firing (sent to M1).
- **Started 18:40: I3** open ground under fire (what a section does when the next cover is
  beyond a rush: fire superiority, short rushes, the leader carries on, asks for support or
  reports he cannot advance), keeping touch in a file (each man on the man ahead), the
  near-corner way round a minefield, held-out quantities from the audit as bands, the 1916 and
  1973 suspect infantry numbers. Eleven agents in flight: A3, D1, E7, G3, I3, M1, P2, R1, S1,
  V3, W1.
- **18:40, a baseline panel at `223d1aa`** submitted by the coordinator (4 runs, every ready
  battle; about 250 CPU-minutes on the one remote pool online, which three agents' panels
  share: an hour of wall expected), so that agents' diffs stop showing one another's commits.
- **18:52, the queue again: compute this time.** The second remote pool is offline, so one
  worker serves every agent, and four panels were running at once. Of a full
  panel's 243 CPU-minutes, 200 are the Napoleonic pack. Rule from now (sent to A3, P2, S1,
  I3; in §5): fingerprint Maida, Quatre Bras and Hougoumont-wall seed 1 with and without the
  change; where identical the battle cannot have moved; panel `--only-pack 1944,1916,1973`
  (43 CPU-minutes) and add only the Napoleonic scenarios whose fingerprint changed. No agent
  raises its own jobs' priority (P2 had). The baseline at `223d1aa` is run for those three
  packs now (`docs/panel/baseline-223d1aa-no-napoleonic.json`); a panel of all packs follows
  when M1 and W1, who change the Napoleonic battles, have reported.
- **19:25, M1 done in 3 h 05** (`e68187c`, `2dc1034`, `836a0ed`, `ef0d6a6`, `02cdc2d`,
  `1ff352d`, `bdd242c`; docs/29 §9). Contact between formed bodies: a man occupies space (he
  cannot walk into an enemy or a pressed friend), a thrust reaches as far as the weapon and
  past one friend's shoulder, and the fear of an enemy close is one rule felt by both sides
  (enemies within 30 m against the friends up beside him; the assault evidence counts only
  enemies coming on), replacing the one-sided trench-assault row; protection by region for
  the hoplite. On in the classical and Napoleonic packs (1863 inherits). Napoleonic panel
  19 -> 21 of 22 bands, none lost (`docs/panel/napoleonic-b83a5ee-contact-rules.json`):
  Maida 6/8 -> 8/8 (no sustained melee; the French break at 26 m, not 9). Little Round Top:
  the 20th Maine no longer breaks (0.75 -> 0.00), 2/6 -> 3/6 and on the real ground 1/6 ->
  4/6; what misses now is the other side: the Alabamians lose 83-87 % (band 20-50 %). The
  hoplite fight lasts 75-111 s instead of 16-23 s and either side may break, but the rout
  starts in the front rank and losses in the fight are too high: classical stays wip. The
  frame-on-a-slope rule was built and does not free ledger C1: off. Unexplained: the charged
  square's infantry losses 27 -> 81 (bands still met). Wounds: only an arm wound changes a
  man's fire today.
- **The thread across the stragglers** (coordinator): Little Round Top's attackers at 85 %,
  Hougoumont's at 0.48, the raid's at 0.38, Omaha's 9-10 of 44, the Golan slice that needs a
  tank count to end, Lanzerath's paratroopers lying in a field all day: nothing makes an
  attack stop short of rout. Culmination (halt and fire, recoil and rally, the commander's
  order to retire) is the next general mechanism: N1 for formed bodies, I3 for dispersed
  infantry (a section that cannot advance reports it), armour after P2.
- **Started 19:35: N1** the culmination of an attack by a formed body, where a rout starts
  and what the pursuit costs, the square's losses, a wound's effect on a man's fire. Eleven
  agents in flight: A3, D1, E7, G3, I3, N1, P2, R1, S1, V3, W1.
- **19:28, E7 done in 2 h 50** (`3640311`, `322515c`, `832a583`; docs/35; registered
  `702f196`). A new pack `1991` from data only: Eagle Troop at 73 Easting on SRTM ground,
  9 M1A1 and 12 M3A2 against 36 T-72M1 and 16 BMP-1 behind berms with 18 T-72 in reserve;
  claim record before the first run. The model loses the battle the troop won: goes through
  0 of 4 (band 0.75-1), US vehicles lost 21 of 21 (band 0-2), Iraqi armour lost 44 (met).
  M829A1 kills 34 Iraqi vehicles at 2.0-2.6 km in three minutes, then the troop drives into
  the position and is shot in the sides at 80-860 m; no M1A1 is perforated through the front.
  M1A1 6.6 rounds a hit (the record: about 1.2); the Iraqis fire about 200 rounds (the
  record: 4 at Eagle Troop). Biddle's counterfactuals as pairs: no berms: no change (as
  Biddle found); every second forward vehicle unmanned: through 3 of 4, US lost 5; the storm
  as a light level blinds both sides and changes nothing. What the data could not say, each
  also wanted elsewhere: visibility and sensor channel (dust, fog, smoke; thermal against
  optical: the detection law's long tail defeats a light proxy), heat signature, KE and HEAT
  armour apart, guided missiles, crews away from their vehicles who man them on alarm (and an
  empty vehicle counted as knocked out from the start), any vehicle dug in, rangefinder type,
  firing on the move as doctrine. About 570 of the pack's 900 lines are copies of the 1973
  pack. The generator of the scenario and its variants: `tools/gen/1991-eagle-troop/`.
- **19:34, the 223d1aa baseline for 1944, 1916 and 1973** (`docs/panel/
  baseline-223d1aa-no-napoleonic.json`; 49 CPU-minutes, 44 minutes of wall in a full queue):
  28 of 38 bands. Against c7f1270 under the audited ranges: Singling 4/7 -> 6/7 (Germans who
  gave up 2.5 -> 6.25 and the share lost to infantry AT 0.28 -> 0.21, both MISS -> ok; US
  mediums lost 3.25 -> 5.0 against 0-2, worse), Kommerscheidt 2/3 (US tanks 2.75 against
  0-1), Omaha 3/4 (crest taken 0.25 -> 0.50; losses 9.0 -> 10.75 against 0-6), raid 2/3,
  Valley of Tears 4/5 (holds 1.00 -> 0.75, at the band's edge), Brécourt 0/4 (German losses
  6.75 -> 11.0 against 15-40), drill-mine-lane success 1.0 -> 0.5 (I3's first task). No band
  lost.
- **Started 19:45: B2** the sources (no simulation): data sheets for the mechanisms being
  built or queued (seeing through dust, fog and smoke by sensor; guided missiles; crews away
  from their vehicles; wire and shells by fuze; wounds and function; when attacks stop;
  vehicles and ground; gunnery by fire-control generation), 73 Easting from the primary
  reports, the ledger's suspect and unverified rows against sources, the bands the audit did
  not reach. Eleven agents in flight: A3, B2, D1, G3, I3, N1, P2, R1, S1, V3, W1.
- **19:50, V3 done in 95 minutes** (`67b863c`, `cb6c1e2`, `809ae05`, `f647580`, `d062d2f`).
  The replay now carries what the men believe: marks of comrades (`fbel`) and of the enemy
  (`ebel`: live, heard-only, reported, with place, age and error), the sightings each holder
  keeps, and the content of a carried report; written on change, thinned for the gallery
  (a 1944 battle's file grows by a quarter to a third: lanzerath 7.7 MB with 2.2 MB of
  beliefs). The viewer shows the battle "as he believes" for a selected man (key `b`):
  comrades and enemies where he has them, faded by age, a "?" in an error circle for a
  contact only heard; a headquarters shows the sightings it holds ("327 men, going SE, count
  complete"). Exposure follows the light as the eye does (key `l`: as lit); day battles
  unchanged. The sun is computed from the scenario's place, date and clock and moves through
  the battle (Valley of Tears at 10:00: azimuth 149°, 46° up: in nobody's eyes; at dawn it
  would have been in the Israelis'). Vehicle model from a `shape`/`look` key when the replay
  has one (the pack change is written for P2). The gallery's settings already thin; the two
  35 MB files (Hougoumont, Valley of Tears) need per-man keyframes, a format change, not
  done. Screenshots looked at by the coordinator (`~/.cache/rb-agents/V3/hedge-bel-0.png`,
  `cmp-flers.png`): as described.
- **19:52, viewer republished** (version `1797018709-522f`, 114 files: the 13 viewer files
  V3 changed). The replays in the gallery are still this morning's: the belief view needs
  replays made by the new export, so it appears with the next gallery rebuild, which waits
  for the behaviour changes now in hand (W1, S1, A3, I3, N1, P2) and a quieter queue.
  Ten agents in flight: A3, B2, D1, G3, I3, N1, P2, R1, S1, W1.
- **20:02, B2 done in 21 minutes** (eleven reading sub-agents; `f2bea06`, `f6d6b6e`,
  `f826054`, `f51671d`, `01123f7`; docs/42 source sheets, docs/35 §9, docs/38 §11,
  `docs/panel/bands-proposed-2.toml`). What changes the plan:
  - **73 Easting was decided by the sights, not by crews away.** The IDA Janus replication
    matched history with every Iraqi crew aboard; in clear weather the exchange was 1:1. In
    the storm the eye saw 400-600 m and thermal 1,500 m or more. Dust itself is about neutral
    between the channels: the difference is the target's contrast (hot engines). So the
    mechanism is extinction and contrast per sensor channel (Koschmieder with the sky-to-ground
    ratio, a Johnson resolution gate), and E7's "crews away" pair is not the explanation. The
    scenario also moves: the Iraqi line on the 70 Easting behind a cantonment, 30 tanks and
    14 BMPs opposite Eagle, 17 T-72 in an assembly area 2 km east, hulls 20-60° off west,
    berms too high to fire over.
  - **The eye's range error is 0.21-0.25 of range** (four primary sources; raw crews 0.30),
    not the packs' 0.11, which is a stadia reticle's or the best men's. Each rangefinder type
    has its own law (stadia 0.15-0.20; optical (10-20) x R_km^2 metres; laser +-10 m). The
    1944 Sherman on the move laid 5-27 mil off: `moving_mult` 4 is too small. A general
    correction to all tank gunnery: the next armour agent's first task (Kommerscheidt and
    Singling both lose too many US tanks today).
  - **No fixed loss threshold stops an attack** (Clark, HERO): battalions halted at a mean of
    6 % loss; the triggers are a flank or rear threat, a neighbour giving way, leaders lost,
    reserves spent. The 15th Alabama withdrew on a flank and rear threat. Sent to N1 and I3:
    culmination is a state reached from what the body perceives, not a loss fraction.
  - Sourced values against the packs' (docs/42 §10): StuG elevation +17 not +20; T-55/T-62
    [-5, +18]; Panther trench 2.45 m not 1.9; Mark I trench 3.5 m, step 1.52 m, 0.5 m/s over
    trenches; German rifle fire opened on the leader's order at 400-450 m (no source for
    200 m); Hardee: manoeuvre at quick time 1.30 m/s, not the fitted 1.07; Cooke's gaits;
    Napoleonic pursuit ~90 m. Wire: 18-pdr shrapnel 1.4 m^2 a round, HE before the 106 fuze
    "practically no effect" (the pack gives HE the shrapnel rate). Sagger: 25-27 s to 3 km,
    6.7-24.3 % of Israeli tank losses in 1973. Sent to P2, N1, I3 by subject.
  - Bands: seven applied by the coordinator (73 Easting US lost 0-2 -> 0-1; six source
    strings); the two in G3's scenario files sent to G3; four wait for a metric.
- **Started 20:04: T1** the measures: metrics for the sourced quantities no band reads
  (docs/38 §8 and §11, and B2's four), each a general metric with arguments, added as bands
  marked held-out; the panel to count held-out and fitted bands apart; no behaviour changed.
  Ten agents in flight: A3, D1, G3, I3, N1, P2, R1, S1, T1, W1. The queue: about 100 jobs
  waiting on one 16-cpu pool, waits to 70 minutes: the limit on the run tonight.
- **20:12, B2's quotations spot-checked** (coordinator, three of the ones the gunnery
  correction rests on, each read in the archive.org full text of the DTIC copy): HEL TM 11-76
  p. 48 "the RMS errors for each group are near the generally accepted value of 21 percent
  of range" and p. 53 "The RMS error is 7.4 percent of range" (a 2-to-1 target; 6.3 for the
  M60): found verbatim; TRADOC Bulletin 8 p. 3, the Second World War medium tank's 13 rounds
  for an even chance at 1,500 m: found verbatim; Freedman (AMRL Project 6-1) "The mean error
  for all 4472 estimates was 26.6%": found, median 20 % (the report is dated 1945, authority
  1942; docs/42 says c. 1943). Three of three as quoted.
- **20:25, D1 done in 3 h 20** (`5d26f6c`, `ca20198`, `2211f5b`, `b999880`, `250db52`,
  `31cb9e0`, `7701cc8`; docs/06 §3.10 as built). A pack stands on another: `base = "<id>"`;
  lists of entries inherited by name, keyed tables key by key, `[take]` and `[drop]` for
  order and omissions, a doctrine's `parent = "<pack>:<id>"`; identity, sides, bands,
  scenarios and terrain never inherited; a pack without a base hashes as before. Three packs
  converted as exact refactors (fingerprints identical): 1943-pacific 582 -> 185 lines
  (states 6 entries, takes 71), 1863 941 -> 832, 1991 1,084 -> 553 (its US doctrine is the
  1973 Israeli one with 12 keys of its own). `tools/new-pack DIR --base B --sides a,b`: a
  scratch 1940 pack on 1944 written in 0.7 s, checked, its first scenario running. Still
  open: a key added to a table must be restated by every pack with no base (defaults in
  code); `rbq test` hides compiler errors. A change to a base now reaches the packs on it
  (told P2: fingerprint 73 Easting when 1973 platforms change).
- **Started 20:28: D2** the "simpler" half of the direction: defaults in code for keys no
  pack states; the pack and scenario lists generated from the directory tree instead of
  kept by hand in Rust (after R1 lands); `tools/pack-lint` (the same entry stated in two
  packs with different numbers; fits carried from one pack into another; D-grade counts);
  the test runner to show compiler errors. Exact refactors only. Ten agents in flight:
  A3, D2, G3, I3, N1, P2, R1, S1, T1, W1.
- **20:26, W1 done in 5 h 30**, most of it waiting on the queue (`be7d74d`, `086967a`,
  `1973c029`, `ec07cba`; docs/36; registered `d2099cc`). The three wall defects of docs/29
  §6 had one cause: a wall nobody can climb was a line to the router and an area to the
  body. Now no leg of a route may enter such a wall's area, a waypoint is passed only when
  the way on is clear, a blocked leg replans at once, and a place inside a wall becomes the
  nearest point outside it. Eleven drills (`crates/sim/tests/walls_routing.rs`): men arrived
  before -> after: short wall 2/6 -> 6/6, closed house 0/6 -> 6/6, thick wall end-on 0/6 ->
  6/6, U dead end 5/6 -> 6/6, a village block of four OSM houses 5/8 -> 8/8, a line of 12
  past a rock 10/12 -> 12/12; longest stand-still 112-194 s -> 0-2 s. Cost: none measurable
  (Maida 8.2 -> 8.3 ticks/s). `walls_block` forced on everywhere (a scratch build): no band
  changes state; Singling's US mediums lost 5.0 -> 4.0, Omaha's platoon at the bluff 989 ->
  651 s (not traced), Hougoumont over 8 seeds unchanged; Little Round Top not measured.
  Buildings: outline walls with doors and windows built in rb-core, not yet in the scenario
  format. Open: the identity fingerprint was never run (107 minutes in the queue): the
  coordinator has submitted it as two remote jobs (4978, 4979: hedgerow, raid-1916,
  maida-1806 at 223d1aa and at W1's scratch commit); vehicle routes still test walls by
  centre line and ignore hull width; the default flip waits for R1 (the scenario reader) and
  an Omaha trace.
- **Started 20:36: B3** the sources for the next arenas (no simulation): six encounter
  dossiers with coordinates and claim records written before anything is built: Rorke's
  Drift 1879 (rifles behind barricades against a charge), Agincourt 1415 (archers and
  men-at-arms, a slice of the front), a Finnish ski attack on a column in January 1940,
  the Waal crossing in assault boats 1944, Darwin Hill at Goose Green 1982 (the attack that
  stalled for hours), and one action decided by an observer directing indirect fire; with
  data sheets for bows against armour, early breech-loaders, movement on snow, boats and
  river crossings, indirect fire at small scale, dugouts and overhead cover, barricades.
  Ten agents in flight: A3, B3, D2, G3, I3, N1, P2, R1, S1, T1.
- **20:55, G3 done in 2 h 55** (`8fd89b0`, `1e60ada`, `d1ae028`, `5088149`, `1463f66`;
  docs/39 §8, docs/34 §9-§10). Two encounters laid out from their sources, claim records
  frozen before the first run, nothing fitted: both fail, and both failures name general
  rules that are missing.
  - `brecourt-real` (13 men under Winters on SRTM ground, four leFH 18 in pits 52 m apart,
    the approach ditch from OSM): two or more guns destroyed in 0 of 8 runs (band 0.5-1), US
    incapacitated 8.25 of 13 (band 1-5). The team gets into the trench in 7 of 8 runs and is
    spent in 10-16 minutes fighting gunners and headquarters men at arm's length; the two
    M1919s score 5 hits in 8 runs. Missing: the will to fight of rear-arm troops at close
    quarters (they fight like infantry), and suppression by a base of fire into a hedge line
    at 150 m. (A first result had German losses in range because four men per gun stood
    inside the gun's hull and shot it: an error of description, corrected and recorded.)
  - `valley-of-tears-crisis` (15 Centurions 365 m behind their ramps, 60 Syrian tanks at
    46-914 m): the line holds in 0 of 8 (the main scenario: 0.75); the 77th is gone in
    64-90 s. 18 of 30 tanks moved less than 50 m: the doctrine's rule to halt and lay when
    armour is within 600 m stops them in the open behind the ramps (the claim record named
    this beforehand). Syrian crews need 3.0-3.3 rounds a hit, Israeli 4.3-5.2. Missing:
    going up to a fire position close by while under fire; whether crew quality reaches the
    chance to hit, and how an assaulting crew's fire is degraded; "back to resupply, then
    reoccupy".
  - Kommerscheidt on real ground without the modern wood: no band changes. Hand-work per
    encounter with the kit: about 75 minutes, and 90 minutes waiting on the queue.
  - Declined for now (coordinator): sending `--pack` and `--vs` jobs to the remote pool.
    Both pools are full; the change would move the wait, not shorten it, and it means a
    daemon restart with a hundred jobs queued. Worth doing when the second pool is back.
- **Started 20:58: K3** the kit, third round (tools only): features near a point; positions
  along a hedge, ditch or road as scenario lines; hedge to bank, dropping a modern wood,
  sight per subunit, the sun at the hour; a scenario skeleton from a dossier's points, tried
  on Rorke's Drift ground; what the map format must gain for water, buildings, land cover.
  Ten agents in flight: A3, B3, D2, I3, K3, N1, P2, R1, S1, T1.
- **20:59, B3 done in 26 minutes** (twelve reading sub-agents; `bd3a5eb` .. `a0701d2`;
  docs/43 six encounter dossiers with a ranking, docs/42 sheets §11-§18,
  `docs/panel/claims-next.toml`: 77 proposed bands, 28 of them needing a metric). In rank
  order, cheapest to build against most tested: **Darwin Hill at Goose Green 1982** (the
  attack that stalled for 1-3 hours and restarted: the held-out test of "when attacks stop";
  needs only a shoulder-fired rocket against a trench); **Rorke's Drift 1879**, the first
  assaults to the hospital's fall (fire against a rush from 500 yd to arm's length, contact
  at a barricade, ammunition; Chard's signed plan found; "20,000 rounds" is a 1979 estimate,
  about 900 left at dawn is Chard's); **Long Tan 1966** (the observer who decided it: call
  16:10, 2,638 rounds of 105 mm, fire 50-100 m from the platoon; needs the observer role);
  **Agincourt 1415**, 150 m of the centre (needs the bow, stakes, mud, the heaps); the
  **Haukila road cut** on the Raate road, 1-2 January 1940 (needs snow and skis); the **Waal
  crossing** 1944 (needs water and boats). Sheets: bows against plate (175 J for 2 mm square
  on; 5-6 shots a minute), early breech-loaders ("1 per cent. in war, or 10 per cent. in
  peace"), snow (on foot over 30 cm: 0.4-1.2 km/h; ski 1.6-5.6), boats, indirect fire (call
  to first round 30-180 s; lethal area standing 1, prone 1/3, in a trench 1/25 to 1/100;
  suppression about 3 s a round), dugouts, barricades; second tries: Krause's 73 Easting
  manuscript reached (visibility 200-1,400 m), ORO-T-289 first hand, M829A1 730 mm (C).
  Water, snow and arrival at a set time are each wanted by two of the six.
- **21:01, I3 done in 2 h 20** (`6d4793b`, `610d1a4`, `780dcbf`, `73faa4e`; docs/31 §7;
  ledger I18-I23). The mine lane's mouth (drill-mine-lane 0.5 -> 1.0; I2's stall rule had
  stopped the last step); the near corner of a mined strip; in fire and movement the leader
  does not rush more than 36 m ahead of his riflemen; the company judges an assault stalled
  only from the platoon leader's report that it went in (it had pulled the attack back 55 s
  after the first assault started); keeping touch in a file (a man who loses his leader
  keeps station on the man ahead; a halt for the man behind): the jungle patrol stays one
  group of 16 in all lights (it had split 12 and 4 in the first minute; file length at 5 min
  237 -> 124 m). Panel 1944/1916/1973: 28 -> 27 of 38: **lost: Lanzerath's loss ratio 8.85
  -> 3.32** (band 4-100): with the company no longer calling the assault off early, the
  paratroopers press home and US losses rise 3.2 -> 9.2 of 18; raid back out 0.5 -> 1.0;
  Omaha losses 10.75 -> 13.75 (missed before). Sourced opening ranges (300 / 457 m) tried:
  Lanzerath loses a band, Omaha gains one: not set, row suspect. drill-dawn-patrol breaks
  up worse (not explained). Three rb-doctrine clearing-drill tests fail at HEAD and failed
  before I3's change (cause not yet found).
- **Decision (coordinator): the rules stay; the Lanzerath band stays missed.** The company's
  early recall was a defect that happened to stand in for what is missing: nothing lets a
  section that cannot advance say so and stop. Taking the report rule back to regain the
  band would be keeping one error to cancel another. The missing rule is the next infantry
  agent's first task, on what the section perceives (docs/42 §6), with Darwin Hill as its
  held-out test.
- **21:05, the queue: fingerprints and `--pack`, `--vs`, `--bin` jobs may run on the pool**
  (`d1cbf0c`; docs/08 §0). Every fingerprint (the identity check agents are told to run
  first) and every job naming a pack directory or a second binary had been running on this
  machine's four cores only: 38 such jobs waiting here against 24 for the pool's sixteen;
  W1's and R1's identity checks waited over 100 minutes. Binaries go by hash, a pack
  directory with the packs it stands on into a directory of the job's own. Checked on the
  worker before the swap (a `--pack` run equal to the local one; `fingerprint --vs`:
  identical); the daemon restarted and adopted its seven running jobs. This reverses the
  20:55 refusal: the pools were not equally full.
- **Started 21:12: I4** infantry: the three failing clearing-drill tests; a section that
  cannot advance says so and the attack stops or changes (from what it perceives, not a loss
  share); the base of fire that does not suppress (Brécourt's two M1919s); the sourced
  opening ranges again; the dawn patrol's break-up. **E8** Darwin Hill at Goose Green 1982 and
  **E9** Rorke's Drift 1879, each a new pack on a base, from data only, the claim record
  (bands marked held-out) committed before the first run; both held-out tests of today's
  rules (when attacks stop; contact, walls, fire against a rush). Eleven agents in flight:
  A3, D2, E8, E9, I4, K3, N1, P2, R1, S1, T1.
- **21:17, K3 done in 18 minutes** (`33ba14b`, `2b4263d`, `9fb6e96`, `facd352`, `c12d209`,
  `1e8a295`; docs/11 §0 and §7). `tools/place`: the features near a point in one call;
  positions along a hedge, ditch or road written as scenario lines (guns, men, pits, trench
  traces); a block in wedge, line or column; a selection of entries moved by bearing and
  distance. Hedges to banks and dropping a modern wood are flags; `site report` gives a row
  per subunit and the sun (who has it in his eyes); `real-ground` and `new-scenario` read a
  dossier's own table of points and write the skeleton with the points, the features near
  each, and band stubs marked held-out. G3's hand-work again: finding the gun hedge 10 ->
  under 1 minute, placing along ways 15 -> 3, 75 tank positions 10 -> 2; the four gun bays
  come out within 0.1 m of G3's, the tanks within 0.5 m. Rorke's Drift ground in about
  12 minutes: the hospital fixed on an OSM building, the store not fixable from OSM, Chard's
  "south" magnetic (the riflemen's terrace is a bench SSE, 280-320 m out and 9 m up); 30 m
  ground cannot show the rock step under the north wall. What the map format must gain, in
  order of value: polygons as data, water, buildings, `via` points, fences, roads, an
  elevated observer, crops and snow (docs/11 §7). A fault in `tools/new-pack` on base 1863
  (sent to D2; the two builders told).
- **Started 21:20: E10** Agincourt 1415 (a new pack on classical, from data only: arrows
  against plate, mud, men-at-arms in close combat on 150 m of the centre; claim record
  first) and **V4** the viewer before the final gallery: a small dress rehearsal of the
  gallery with today's export (one scenario per pack and the new wip ones), per-man
  keyframes to bring the two 30-35 MB replays under 10 MB, the 1991 vehicles, local clock
  time, walls with thickness, a unit's state (halted, recoiling, checked), the browser's new
  eras. Twelve agents in flight: A3, D2, E8, E9, E10, I4, N1, P2, R1, S1, T1, V4. The queue
  after the 21:05 change: 21 jobs waiting (it was 100).
- **21:22, S1 done in 4 h 10** (`a22a800`, `183c199`, `3dc113c`; docs/37; ledger H1-H6).
  Hearing as physics, behind switches that are on in the Pacific pack only: the sound of a
  man moving (level from speed, crawling, brush, numbers; spreading and foliage loss;
  masking by ambient noise, battle din and the listener's own movement), the other side's
  voices by the same path, and light under a canopy from the map's vegetation. A walker is
  heard by a halted man at 44 m in quiet, 14 m in countryside, 8 m in moderate fire, 3 m in
  a firefight: the old flat 20 m "in battle noise" was 2-7 times too generous. A heard
  enemy is a contact of unknown side with a bearing; a heard friend refreshes his mark.
  With the switches off every battle fingerprints identical. The night patrol: nobody
  hears the ambush (the file is audible at 4-6 m in a 55 dB jungle chorus; the ambush lies
  5-9 m off); the patrol still splits (doctrine: I3's keeping touch has since fixed it).
  With all three on everywhere, three 1944 bands go to MISS (Lanzerath's loss ratio 8.85 ->
  2.12, Singling's surrenders, Kommerscheidt's German tank losses): not traced, so not
  switched on elsewhere. Cost with the switches on: +11 % on Maida.
- **Started 21:26: O1** the senses, continued: make hearing general (one switch at a time,
  the Lanzerath trace, then on by default); one transmittance path for every observer and
  obscurant by sensor channel (weather visibility, fog, dust, smoke, canopy; eye, optics,
  image intensifier, active infrared, thermal: contrast at range and a resolution gate,
  docs/42 §1), identical where nothing obscures; 73 Easting laid out again from the
  primary reports and run with the storm and the sights as the sources give them.
  Twelve agents in flight: A3, D2, E8, E9, E10, I4, N1, O1, P2, R1, T1, V4.
- **21:26, W1's identity check, run by the coordinator** (jobs 4978, 4979 on the pool):
  hedgerow, raid-1916 and maida-1806, seed 1 to 300 s, at 223d1aa and at W1's scratch commit
  d46c2e68 (its wall files on that base): the three hashes are identical (total
  `5260e6953ae7a6c92c5add15796ea6fb` both). The wall-routing change does not touch a battle
  without walls nobody can climb, as W1 expected.
- **22:14, T1 done in 2 h 10** (`94424fa`, `6547058`, `e3f9b26`; docs/38 §12). A band can
  say how it was used: `role = "held_out"` (set blind from a source) or `"fitted"`;
  `rb validate` and `tools/panel` print the split. Seven general metrics that take their
  arguments from the band (`side_count`, `vehicle_kill_range_q`,
  `first_vehicle_kill_range_m`, `first_vehicle_hit_range_m`, `vehicle_gun_rounds`,
  `side_crew_hit_per_vehicle_lost`, `hit_range_q`), and 19 held-out bands committed before
  any run. **The first honest score: of the 11 held-out bands run, 3 are met** (1944 2 of 5,
  1973 0 of 1, 1863 1 of 3, 1991 0 of 2), where the fitted bands on the same runs meet 8 of
  11. The misses, each a known gap: anti-tank weapons do not hold their fire for a close
  shot (La Fière: first strike at 181 m, band 25-60); the tank duel happens at the wrong
  range (Kommerscheidt 48 m for 183-274; the Valley's nearest kill 586 m for 0-46); attacks
  do not stop (Lanzerath: 9.25 defenders lost for 0-1; Little Round Top: 222 Alabamians
  killed and wounded for 96-150, and 0.40 killed per man hit for 0.24); 73 Easting opens at
  2,520 m (1,000-2,000) and the Iraqis fire 208 rounds (2-15). 85 older bands are still
  unstated. Simulation unchanged (fingerprint identical 6 of 6). Could not measure, and
  where each would be recorded: docs/38 §12.5 (knock-out times, rounds by type, strikes per
  knock-out, the range and number of charges, word reaching a commander, guns destroyed).
  Forwarded to N1, I4, O1 and P2.
- **22:16, the queue**: one local fingerprint (R1's, all scenarios against a reference
  binary) carried a memory estimate of 6.3 GB while using 0.7 GB and held every local build
  and test for 50 minutes (36 jobs waiting, some for 70 minutes). The coordinator set the
  running job's estimate to 3.5 GB and restarted the daemon (it adopts running jobs); the
  local queue moved at once. The estimate is 1.25 times the highest peak ever seen for an
  all-scenario fingerprint (4,990 MB with 4 children on the Napoleonic battles), is not
  scaled down for 3 cores, and is charged for the whole run though the peak lasts minutes:
  a long all-scenario job is better sent to the pool or split by pack (open; `tools/rbq`).
- **Started 22:18: T2** measures, second pass: general metrics that read events (time of
  the n-th event, counts and rates by class, distance at an event, state at a time) so that
  the 29 bands the three new encounters left as comments can be written as TOML; the
  fields `Stats` lacks, cut from the fingerprint digest; roles for the 85 unstated bands
  from the commit history; the panel's report by mechanism. Twelve agents in flight: A3,
  D2, E8, E9, E10, I4, N1, O1, P2, R1, T2, V4.
- **22:25, P2 done in 4 h 25** (`ccb3175`, `0b337e7`, `2a44a5e`; docs/33 §8; ledger V1-V9).
  Vehicles as data, every key absent = behaviour as it was: a hull mount's arc centre and
  named seats (the commander directs one gun; every other manned gun fights what is in its
  own arc; a hull gun laid beyond its arc turns the hull, on any vehicle: both of the Mark
  I's sponson guns now fire; a scratch M3 Lee fights its hull 75 and turret 37 with no
  Rust); `trench_m` and `step_m` (a cut wider than the span stops the hull at the lip and
  the route goes round); `wire_lane_m` and `track_gauge_m` (driving through wire opens
  lanes under the tracks); `mtbf_km` (breakdown per metre driven); every tank-doctrine key
  optional, with cooperation keys (`with_infantry` 0 for 1916). B2's sourced figures
  applied for the Mark I and for trench widths. Identity: 60 of 60 runs on 20 scenarios,
  8 of 8 at full length on the four armour battles, 73 Easting, Maida, Quatre Bras. Flers:
  British hit by British fire 4.6 -> 0.1-0.6 a run; Hop Alley still not taken (the tank
  stops at the same place in every run: the route and orders). Panel 28 of 38 before and
  after. Not applied: the StuG, T-55 and T-62 elevation corrections (to A4). Still Rust:
  the order in which the commander directs guns, round choice by the target's armour,
  guided flight, ditching, crew roles as an enum. Requests: a map trench's width and depth
  (the Golan ditch is off the map until then), the infantry side of cooperation (patch
  left for I4), `step_m` and `mtbf_km` generalised (to A4).
- **Started 22:28: A4** armour gunnery and the duel: read the Kommerscheidt, Valley and
  crisis traces first; ranging and the first round by fire-control generation as data (eye
  error 0.21-0.25, stadia, coincidence, laser; battlesight; stabilisers; sensing a miss),
  identical with today's numbers and then the sourced rows; crew quality as data; going to
  a fire position under fire (`position_first_m`); the elevation corrections. Twelve agents
  in flight: A3, A4, D2, E8, E9, E10, I4, N1, O1, R1, T2, V4.
- **22:30, the queue** (`af76f21`, the coordinator): a `--vs` reference binary is now
  copied into the queue's store by content at submit, as `--bin` already was. The reference
  cache keeps its newest 32 builds, which twelve agents turn over in under two hours; two
  of P2's fingerprint jobs lost their reference that way while they waited.
- **22:32, E8 done in 1 h 22** (`08e0ac3`, `61e6978`, `4cd171c`; docs/44; pack
  `data/eras/1982` on 1973, not registered; ledger Z1-Z7). **Darwin Hill, Goose Green 1982,
  held out: the model stops the attack in the right place and at the right time, from
  direct fire alone, and then never restarts it**: the position is taken in 0 of 8 runs in
  four hours, British losses 46 for a record of 12-24, prisoners 6 for 30-74. Of 13 bands:
  2 met, 1 met in count only, 7 missed, 3 not measurable. The trace of seed 1: the company
  commander judges the first assault stalled at 5 minutes and rallies; a second assault is
  recalled; he is wounded at 27 minutes and **the company's plan dies with him** (his
  second-in-command "awaits orders" to the end); sections clear the nearest position on
  their own with grenades; after 80 minutes nobody fires. Missing, in E8's order: the plan
  passing to the next in command; a rule that restarts a stalled attack (fire superiority
  over the one trench that holds a section); light anti-armour weapons on trenches and
  bunkers (the M72 is carried and never fired); observer-called indirect fire with counted
  rounds; a position surrendering as a body; wounds that stop a man firing; fratricide by
  a gunner firing on a trench his own section closes on (12 hits); water with a bank;
  fog. The pack states 10 entries with 95 numbers and takes 70 entries with 433 from 1973;
  hand-work 3 h, 75 minutes of it waiting on the queue. Forwarded to I4, T2, N1.
- **Started 22:31: F1** fire support, a new role: indirect fire called by an observer (who
  may call and over what net; a target as the caller believes it; the battery's response
  time, rounds on hand and rate; mean point of impact error and dispersion along the
  gun-target line; adjustment by observed bursts; danger close), one mechanism for a 1916
  SOS line, 1944 mortars, a 1966 battery and 1982 mortars with era differences as data;
  scripted fire unchanged; five drills against docs/42 §15; the hand-over for Long Tan.
  Twelve agents in flight: A3, A4, D2, E9, E10, F1, I4, N1, O1, R1, T2, V4.
- **22:33, F1 did not start**: the agent was stopped at its first message by the model's
  safeguards (an API refusal, category "general harms"; request
  `req_011ChvjT7mfqFWnwJudPYxNn`). Nothing was written. The coordinator has not retried it
  and is not doing that work itself: observer-called indirect fire, and with it the Long
  Tan encounter, are set aside until the user says how to proceed. Eleven agents in
  flight: A3, A4, D2, E9, E10, I4, N1, O1, R1, T2, V4.
- **22:35, housekeeping**: ten background wait loops left by an agent that finished five
  hours ago were stopped by task id (each `until ! pgrep -f "tools/commit.sh"` matched its
  own shell and could never end; one polled `rbq status` for a job long since pruned).
  For briefs: wait for a commit by the command's own exit and for a job with
  `tools/rbq wait` under `timeout`, never with a pgrep or status-grep loop.
- **22:40, A3 done in 4 h 45** (`de79021`, `809d16b`; docs/40; ledger G17-G20, G16 and T14
  updated). **One law for any projectile against cover** (Young 1997: depth from mass,
  section, speed and a number per material), the material numbers fitted once to FM 5-15's
  table of proof thicknesses (every column within a factor of 1.7) and checked held out
  against Mahan's 1862 measurements (roundshot in earth, limestone and brick within
  0.79-1.12; musket ball in earth 0.98-1.11; in oak 2.2, the ball flattens) and the 1892
  Pionier-Taschenbuch (0.99-1.01). A round that passes leaves slower and turned; HE and
  HEAT burst at the face (HEAT used to pass walls as a kinetic round); long rods stay whole
  in earth. A rifle bullet at 100 m is stopped within -12 % to +7 % of the old figures; at
  600 m it now goes further, as the manuals say. On (`COVER_PEN = 1`) in 1944, 1916, 1973,
  classical and 1863; off in napoleonic (Hougoumont's defender losses moved 16.5 -> 30 on
  two runs, no wall crossed: unexplained) and in 1991 (unmeasured). Switch off: identical
  21 of 21. Panel 28 -> 29 of 38, none leaves. **The armour model never reads a round's
  speed**, so a round slowed by a wall still penetrates as at its range: fix measured in
  scratch (De Marre), handed to A4. A2's two open decisions, on 16 seeds: detection by the
  area a vehicle shows: on everywhere (the Valley holds in every run; the earlier Singling
  loss was noise); fire-and-shift in 1944: on, small effect: both handed to A4. Open: 16
  paired runs of Hougoumont-wall to decide napoleonic (about 200 CPU-min: with the final
  panel); 73 Easting with the law on (to O1); rod dimensions as round data.
- **Started 22:41: E11** the Haukila road cut, Raate road, 1-2 January 1940 (a new pack
  on 1944, from data only; a new arena: snow, skis, cold, a forest at night; claim record
  first). Eleven agents in flight: A4, D2, E9, E10, E11, I4, N1, O1, R1, T2, V4.
- **22:43, E10 done in 1 h 25** (`a598c94`, `9902db6`, `63ba382`; docs/46; pack
  `data/eras/1415` on classical, not registered; ledger Q1-Q7). **Agincourt, held out: the
  model does not fight this battle.** 3 of 9 bands met, and only because nothing happens:
  no arrow ever hits (rb-effects ends any round slower than 90 m/s, a rifle bullet's
  floor; an arrow leaves at 50-60 m/s); only the front rank shoots (the line-of-fire check
  is a straight line: 60,000 refusals); and on mud the French column recoils at 150 s with
  nobody hit: the formation marches at the drill's pace, mud lets a man walk 0.65 of it,
  every man falls behind his place and N1's culmination rule reads that as hanging back.
  When the column does reach the line (dry ground) the English four ranks break against
  sixteen and 93-98 of 140 give themselves up: depth plus the fear of an enemy close
  decides, with no force between bodies and no crowd limit: the reverse of the sources.
  Missing, in E10's order: a spent energy per projectile; a formed body's march on the
  ground it stands on; aiming by elevation and shooting over friends; protection and load
  per body (the archers wear the men-at-arms' plate); angle of arrival against armour;
  fallen men as ground; push between bodies; mud with depth; armour's own cost. The pack
  states 15 entries with 62 numbers and takes 41 with 541 from classical; hand-work 2 h,
  plus 75 minutes waiting on the queue; 8.4 CPU-minutes a run. Forwarded to N1.
- **Started 22:47: J1** slow, arcing missiles as general physics: spent by what a
  projectile can still do, not by a speed; drag for arrows, bolts, javelins, sling
  bullets against measured speeds at range; aiming by elevation with the range error on
  the ground; shooting over friends by the arc's height; arrival angle and region against
  plate, mail and padding by the published tests; protection and load per body; drills
  from docs/42 §11; then Agincourt unchanged, before and after. Eleven agents in flight:
  A4, D2, E9, E11, I4, J1, N1, O1, R1, T2, V4.
- **22:50, V4 done in 1 h 37** (`81c011b`, `1f71430`, `64f006b`, `ee1cd55`; render/SCHEMA.md).
  A small rehearsal of the gallery with today's export (11 scenarios): 73 Easting was
  drawn as a green 1944 field with olive boxes: now desert, with M1A1, Bradley, T-72 and
  BMP-1 by name; the Pacific and classical packs never entered the gallery (fixed); the
  walls drill starts 9 of 12 men off the map (the scenario's fault); the jungle patrol's
  close camera shows only foliage (not fixed); the crisis slice ends at 64 s (to A4).
  **Keyed tracks**: a thinned replay keeps a man's positions as keys with a stated bound
  (0.3 m, checked on six files; state and ammunition exact); old replays still load.
  Hougoumont 35.1 -> 15.6 MB (the viewer's memory 83 -> 14 MB), the Valley 35.3 -> 19.6 MB,
  73 Easting 19.6 -> 14.4 MB: not yet under 10 MB (suppression changes 183,000 times at
  Hougoumont and counts as a state; dust clouds in the Valley): next step named, not
  built. The viewer shows the hour at the place (local mean time), a unit's state beside
  its label (halt, recoil, rally, checked: once N1 and I4 report them through
  `Controller::formation_state()`: told), and a scenario's "what to look for" line.
  **The full gallery will cost about 80 minutes of wall time and 215 CPU-minutes** (69
  replays 172 CPU-min, the wip set 40), if Hougoumont starts first. The last commit's
  build on its final parent was not run by V4: the coordinator built HEAD (ok) and loaded
  an old gallery replay in the new viewer (ok).
- **22:58, the viewer published** (the coordinator): the nine viewer files V4 changed, over
  version 1797018709-522f, now 1797029899-7369. The gallery's replays are still the
  morning's; the new eras appear when the gallery is rebuilt at the end of the run. Ten
  agents in flight: A4, D2, E9, E11, I4, J1, N1, O1, R1, T2.
- **23:09, the queue** (the coordinator; commit after this entry): tests were starving:
  five test jobs had waited 30 to 124 minutes. A test needs the build lock and two free
  cores; with eleven agents building, builds follow one another without a gap, one-core
  jobs take the cores between them, and R1's all-scenario fingerprint has held three of
  the five local cores for 100 minutes. Now a test that has waited five minutes holds
  everything else back on this machine (the pool goes on) until it starts, for at most
  five minutes. Seen: the oldest senses test started as soon as the build under way
  ended. Also seen: two agents (I4, T2) keep private build trees (400 MB each) and run
  the compiler outside the queue to get its errors without the wait: against docs/08 §0,
  and it takes cores the queue counts as free; left alone for this run, to be replaced by
  a quick compile-check job in the queue (D2's test.sh work covers the errors).
- **23:12, N1 done in 3 h 44** (`9807486`, `75b84c6`, `4a575b3`, `7ad7e72`, `374ce73`,
  `6c80e79`; docs/41; ledger N21-N26). **The culmination of an attack by a formed body**,
  as pack data (`[doctrine.*.close_order.culminate]`; no table = today's behaviour): the
  officer halts to fire when a quarter of his men falter; at a half the body falls back
  100 m in order and after 300 s steady goes forward again; it retires for good on
  triggers taken from B2's sheet, not on a loss threshold alone: an enemy seen level with
  or behind its centre (180 m: Oates's "not 200 yards"), three repulses, or, after a
  repulse, seen losses of 0.26 (Clark via HERO). "Hanging back" is measured against the
  company's median man (the fix for Agincourt's recoil on mud). The states show in the
  viewer. Measured before the last three changes: Little Round Top 3 -> 4 of 6 on the
  authored ground and 4 -> 4 on the real ground (the Alabamians still lose 0.73-0.80 for
  0.2-0.5: a 30-minute firefight at 80 m that never falls back); Maida fell from 8 of 8 to
  4-5 under a give-ground rule that N1 then removed. **The last three change sets were
  never measured**: see the next entry. Also: the wound rule (`WOUND_WILL`, off
  everywhere; on, it moves the raid's and Lanzerath's missed bands toward their ranges
  without reaching them); the rout starts in the front rank and the pursuit costs 0.04-0.07
  against 0.36-0.39 in the fight (the sources have it the other way); the square routs by
  nerve to horsemen who never close; the trial of quick time 1.30 m/s (the real ground
  drops to 2 of 6: left at 0.6). Requests forwarded to T2, I4, A4; the close-order gaps to
  N2.
- **23:15, a fault of the coordinator's, and its repair** (`3860ddf`). The stale wait
  loops stopped at 22:36 included a status poll that had restarted the queue daemon
  twenty minutes earlier; stopping its process tree took the daemon and, through it, four
  running jobs and a build (N1's two Little Round Top runs and its benchmark, a Pacific
  validate, the build for I4's panel). N1 resubmitted twice into a starved queue and ran
  out of time: that is why its last changes are unmeasured. The daemon is now started
  through a short-lived middle process and belongs to no client's tree (checked: its
  parent is the user's systemd). The coordinator is running N1's missing measurement
  (Maida and both Little Round Tops at HEAD `3860ddf`, 4 runs, about 40 CPU-minutes on
  the pool; result in ~/.cache/rb-agents/coord/n1-final.json).
- **23:17, the full test run at d1cbf0c** (queued at 21:05, run at 23:13): all crates and
  integration tests pass but the three clearing-drill tests, which I4 has fixed since
  (`7560d29`). A fresh run at HEAD is queued.
- **Started 23:17: N2** bodies in close order, second pass: first where N1 left the tree
  (repair or revert if Maida lost bands); then fallen men as ground, a crowd limit and
  pressure between ranks, the weight of armour, who breaks first (the rear and the wings,
  not the front rank) and what a pursuit costs, horsemen against a formed square, file
  closers and the colour party as data; held-out checks on Agincourt, the classical ridge
  and Little Round Top. Ten agents in flight: A4, D2, E9, E11, I4, J1, N2, O1, R1, T2.
- **23:25, I4 done in 2 h 17** (`7560d29`, `847f256`, `c9fc250`, `f020c4e`, `db5a72b`,
  `3ebb000`, `926ea20`; docs/31 §8; ledger I23-I27). **The checked section**: a squad
  leader judges his rushes two bounds at a time from what he perceives; after two failed
  cycles the section is down, returns fire and reports "unable" by voice; the platoon
  leader answers once (another covered route, or the base of fire onto the nearest enemy
  and "go again" after 60 s); every assault squad unable = the platoon unable; the
  company's judge takes it from there. The same values in every pack. Panel (4 runs,
  four packs, 1df0920 -> 847f256): **no band changed status, 29 of 44**; the napoleonic
  fingerprint identical. Lanzerath's held-out miss (US incapacitated in the frontal
  phase, 0-1) moves in opposite directions on the two grounds (6.1 -> 4.0, 2.6 -> 4.1):
  the rule is not what sets it. **The base of fire at Brécourt**: the guns' traverse
  started on a part of the target they had no line of fire to and never moved off it;
  the traverse now passes over a part it cannot reach (German incapacitated 14.1 -> 16.1,
  into its band; guns destroyed still 0); before the shift nothing can be seen from the
  ordered support position (the scenario), and fire landing 30 m from the crews
  suppresses nobody (the effects count near misses within a few metres only: open).
  **Opening ranges set**: rifle [300, 457] m for both 1944 armies: Omaha's platoon
  incapacitated 9.25 -> 5.12 (into 0-6), no band lost. **Keeping touch** on the dawn
  patrol: file length 507 -> 138 m. Watch: raid-1916 "party back out" 1.00 -> 0.50 on
  the band's edge. Not done: infantry with tanks (P2's patch), the merge with N1's
  culmination, surrender as a body: to I5. Its Rust commits were tested in a private
  build outside the queue while the queue was jammed.
- **23:26, D2 done in 3 h 00** (`8835d08`, `0259ee2`, `8797cf4`, `91fcce6`, `fb2af9f`,
  `3c30a8f`; docs/06 §3.9, §3.11, §3.12; docs/28 §8d-§8e). **No hand-kept registries**:
  the pack order lives in data/eras/packs.toml and nowhere else; the binary's table of
  files is generated from the tree: adding a scenario, a terrain or a pack file is
  adding the file; building a pack in is one id at the end of `order`. **General
  defaults for pack keys** (crates/data/src/defaults.rs: value, unit, grade, source;
  filled at load into tables that exist; shown as `default` by `check-pack --origins`);
  the seven grenade keys restated in three packs are gone. **tools/pack-lint**: 194
  pairs of the same thing stated differently in unrelated packs, 9 dead restatements,
  262 carried fits (the ones that matter: the 1944 tank gunnery fitted on a drill and
  carried to the 1916 Mark I; ROUT_ON 0.9 tuned to Maida and carried to the classical
  pack; FALLBACK_ON 0.9 tuned on Little Round Top; the Baker rifle's dispersion), 1,454
  weak numbers. test.sh prints the compiler's errors; new-pack drops the base's formed
  bodies of armies not fielded. Identity: check-pack, `rb list`, the gallery plan and a
  fingerprint of 15 scenarios x 3 seeds from all eight packs
  (`806436622da12031b1c26518e0035899`) are the same before and after. Cost: a TOML edit
  now recompiles rb-harness (13 s in release). Forwarded: the carried fits to their
  owners (N2, A4); tools/panel must read packs.toml (T2).
- **Started 23:26: I5** infantry in open order, third pass: an order in execution passes
  with the command (the plan must not die with its commander); one rule for an attack
  that stops and renews at company level (I4's "unable" with N1's triggers), and a
  checked section going forward on a position it has silenced; lifting fire for one's
  own assault; a position giving itself up as a body, rear-arm crews included; launchers
  against works; the raid's withdrawal; Brécourt's support position. Tests: Darwin Hill
  (held out), Lanzerath, Omaha, Brécourt. Nine agents in flight: A4, E9, E11, I5, J1,
  N2, O1, R1, T2.
- **23:30, the full test run at HEAD `ca868e6`**: all pass but one in rb-doctrine,
  `german_rifleman_holds_fire_beyond_200m_unless_fired_on`: stale since I4's opening
  ranges (`db5a72b`, committed without the queue's tests); to I5 as its first fix.
- **Started 23:31: D3** one value per thing across packs, from D2's lint: reconcile the
  same weapon, load or role stated differently in unrelated packs (a source decides, or
  the pair is marked as different things); remove dead restatements; a machine-readable
  `fit_on` beside every fitted number, and a report of which held-out bands read a number
  fitted on their own battle; 1916 on a 1944 base if runs stay identical; the twenty weak
  numbers most bands depend on. **B4** sources and dossiers (documents only, no queue
  load): sheets for the rules today's held-out battles showed missing (suppression by
  fire that does not hit; a position giving itself up; command passing on; fire past
  one's own troops; pursuit and the losses of a broken body) and four to six dossiers
  for the next encounters, each a new arena, technology or role with bands written
  before anybody runs it (candidates: Outpost Snipe 1942, the Bénouville bridge 1944,
  Lechaeum 390 BC, Beersheba 1917, Villers-Bocage 1944, a house-to-house fight, an
  early-firearms action). Eleven agents in flight: A4, B4, D3, E9, E11, I5, J1, N2, O1,
  R1, T2.
- **23:33, R1 done in 8 h 13** (`3aa813d`, `468d497`, `c2ea074`; docs/11 §2.5, §6;
  docs/09 WP 2.7; ledger S13-S16). **Every 1944 scenario but four drills is a data
  file**: relay, relay2, march, approach, meeting, counterattack, eight CQB exercises
  and seven drills; their Rust builders are deleted. One new construct: `load =
  "approach"` on a force (men fight with their packs on). Identity: 18 of 18, 45 of 45
  (state) and 63 of 63 (text) on the converted scenarios; the whole registry after the
  format change 183 of 183 runs (6,837 CPU-s: the long job that held the local queue).
  Not checked: the wip and held-out files (cancelled at my request to finish): to K4.
  Still in Rust: four mixed-field drills (their ground adds a fold to stored f32
  heights: a file's formula differs in the last place on 10 % of nodes): accepted, K4
  converts them. No simulation code is keyed on a scenario's name. Knob found: `meeting`
  had `walls_block` silently; eleven scenarios with walls leave it out (S13).
- **23:33, a duplicate of the coordinator's**: the measurement of N1's last state had
  started twice (the first start at 23:17 was running after all); the second copy was
  stopped before any run started.
- **Started 23:33: K4** the map reader, now that R1 has landed: walls block by default
  (a physical fact, not a scenario's switch; before and after on the eleven scenarios
  that leave it out); buildings with openings and loopholes, barricades of a material
  and thickness, water with depth and a bank, a trench's width and depth, fog and
  ambient noise as the situation; `run_on_s` on an end rule so that a pursuit can be
  measured; the four drills left in Rust; R1's unchecked identity. Eleven agents in
  flight: A4, B4, D3, E9, E11, I5, J1, K4, N2, O1, T2.
- **23:36, T2 done in 1 h 17** (`2663595`, `89ddc30`, `796f40c`, `593d12b`, `bdb7c72`;
  docs/38 §13). **A band for any battle from TOML**: the run now keeps a record (shots
  with weapon class; hits with cause, range and an own-fire flag; wounds, deaths,
  surrenders, nerve changes; first sight of each enemy; rounds on vehicles; knock-outs;
  bursts; boarding; messages; a sampled track of every man), and ten metrics read it by
  arguments: times (`event_time`, `event_share`, `stall_s`), counts (`event_count`),
  distances (`event_value`, `distance_m`, `displacement_m`), states (`share_at`,
  `units_lost`, `outcome_share`, `side_broke`), selected by kind, side, weapon, cause,
  place and time window. No kernel change; identical 9 of 9. Of the 28 bands of the new
  encounters that had no metric, 22 are writable now (Rorke's Drift 1-6, Agincourt 7, 8,
  10, Haukila 11-14, Goose Green 18-21); missing: heaps of bodies and the striker's rank
  (N2), boats, an ammunition-exhausted event, always-logged events for "stalled" and
  "renewed" (I5, N2). **Roles for the 95 unstated bands**: 35 fitted, 30 held out, 30
  left unstated. **The score, rescored**: held out 8 of 9, fitted 29 of 38, unstated 12
  of 13 on the stored panels; T1's hard held-out set stays 3 of 11: "fitted bands meet
  about 3 in 4; held-out bands that test anything new about 1 in 4". The panel now lists
  the held-out misses by what they point at (tank-duel acquisition 2, culmination 1,
  anti-tank fire discipline 1). **Bands that look wrong**: a wire-cutter band whose
  lower edge moved to the model, Singling's crew-hit range, the 1944 "hits under" bands,
  the 1916 wire-shelling range: to T3. Held-out set at 4 seeds: about 260 CPU-minutes
  (napoleonic 124). T2 ran its tests in a private build outside the queue.
  Forwarded: the §13.4 band texts to E9, E11, J1 (1415) and I5 (1982); events wanted to
  N2 and I5; the run-on key and areas to K4; a failing check-pack of 1991 to O1.
- **Started 23:37: T3** measures, third pass: ranges that followed the model put back
  to their sources (T2's four and a sweep of every validation file's history); the
  classical and Pacific bands audited; one reading of "a side broke"; the held-out score
  for every pack, new ones included, as one command with a cost plan (`tools/panel
  heldout`; not run: the coordinator runs it at the end); the score as a history in one
  currency. Eleven agents in flight: A4, B4, D3, E9, E11, I5, J1, K4, N2, O1, T3.
- **23:49, A4 stopped by the model's safeguards** (the second agent today, after F1): "API
  Error: Opus 5.5's safeguards flagged this message ... Details: `[general_harms]`",
  request id req_011ChvqMsEcQWdJpLHEEPUtE, with the instruction to pass it on to the user
  and not to do the agent's work in the coordinator's place. Not retried, not reworded,
  not taken over. What A4 left: one commit in HEAD (`35b4750`, docs/33 §9: the duels
  read before any change); one candidate commit that it had built and not yet landed
  (`3e1ce58` on parent `5a407a9`: 11 files in rb-core, rb-data, rb-doctrine tank.rs,
  rb-effects armour.rs, the kernel's platform code and four packs' platform data), kept
  from garbage collection under `refs/rb-agents/A4/commit-c` and NOT landed: it is
  unreviewed; its scratch in ~/.cache/rb-agents/A4/ (59 MB) is kept. The working tree
  holds none of A4's edits (checked file by file: A4's own files equal HEAD; the shared
  platform files hold other agents' hunks only). No queue job of A4's is left. **Set
  aside until the user says how to proceed**: the armour stream's open list (gunnery by
  fire-control generation and crew, fire positions, the armour model reading a round's
  speed, the two switch-ons decided after A3, elevation corrections, culmination for a
  tank company, the La Fière and Kommerscheidt traces), with observer-called indirect
  fire and Long Tan from F1. Findings that other agents address to A4 are collected in
  their reports.
- **Started 23:54: V5** the viewer for the end of the run: a new pack looks right from
  its own data (a small `look` per platform, role, wall and ground kind, carried in the
  replay; unknown things as neutral markers, never another era's model); the four new
  packs drawn (Agincourt, Rorke's Drift, Haukila, Goose Green); the gallery for packs
  not built in, each scenario labelled ready or work in progress; what happened as marks
  on the timeline from T2's record and the unit states; the three big replays under
  10 MB; the plan and cost of the final gallery. Eleven agents in flight: B4, D3, E9,
  E11, I5, J1, K4, N2, O1, T3, V5.
- **23:55, B4 done in 24 minutes** (sheets `e9499fa`, `c6c6c42`, `4e02f15`, `6fdb1e8`,
  `32de8e4`; dossiers `59dee22`, `e8b4f6b`, `c833838`, `d06b2e5`, `ddca73b`, ranking
  `cbd658e`; ten reading sub-agents; docs/42 §19-§23, docs/43 §8-§13; 81 new proposed
  bands, 158 in all). **Sheets**: §19 suppression by fire that does not hit: the field
  trials of 1975-78 give the distance at which half the men in holes go down after one
  event (rifle 3 m, 7.62 mm burst 6 m, .50 burst 24-26 m, 60 mm 35-48 m, 81 mm 58-87 m,
  105 mm 51-118 m), a logarithmic fall-off, about 3 s down per event, a parapet -62 %, a
  man alone +43-115 %, and volumes of fire per metre of front: the model's few metres
  for every weapon is the rifle's value (to U1); §20 a position that gives itself up
  (entered and no way out: taken about twice as often as killed; the decision in the
  group with the NCO; 16 keys) and §21 command passing on (the successor takes the
  current order when he learns of the fall; none "awaited orders") and §22 fire past
  one's own troops (flanking fire 3 degrees off the friends' flank: the model's fixed
  6 m is right only at 115 m) (to I5); §23 pursuit: **a correction**: Krentz counts dead
  only (loser about 14 %, winner 5 %) and does not put most losses in the pursuit; the
  loser's excess is prisoners; the rout starts in the rear ranks (to N2: the
  coordinator's brief had overstated it). **Dossiers**, ranked cheapest against most
  tested: the Bénouville canal bridge 1944 (night, command passing on, surrender, a
  launcher at close range); Lechaeum 390 BC (javelins against heavy infantry, rout and
  pursuit; needs a sourced javelin: to J1 and B5); Beersheba 1917 (a mounted charge
  against rifles with sights left at 800 m); Outpost Snipe 1942 (an anti-tank gun line,
  ammunition running out); Ortona 1943 (house to house). Villers-Bocage dropped: no
  good record of its first minutes was reached.
- **Started 23:57: U1** suppression by fire that does not hit: one law for every weapon
  from the trials' table (probability of going down by miss distance and the cue's
  size, a hold time, cover and alone factors), behind a switch, tested on the training
  field against the trials and, held out, against their volume-of-fire table; then on,
  pack by pack, with the panel and Brécourt, Lanzerath, Omaha and the raid read for
  what moves. **B5** sources, second round (documents only): care and evacuation of
  casualties, ammunition in action, engineers' tasks as times and rates, early firearms
  1500-1700, hand-thrown missiles and the sling, sights and ranging under stress; two
  or three dossiers for those roles. Twelve agents in flight: B5, D3, E9, E11, I5, J1,
  K4, N2, O1, T3, U1, V5.
- **00:00, N1's final state measured** (the coordinator; 85 CPU-minutes on the pool;
  docs/panel/n1-final-ca868e6.json; 4 runs): **Maida 8 of 8**: the three unmeasured
  change sets cost it nothing. Little Round Top on the real ground 4 of 9 (nine bands
  now, five held out and missed): Alabamians killed and wounded 187.5 for 96-150 (222
  before the culmination rule), lost as a share 0.67 for 0.2-0.5, killed 66 for 21-50
  (points at wound lethality), prisoners 0.02 for 0.05-0.3, rounds fired by the 20th
  Maine 27 per man for 30-65. The authored ground was skipped by the panel's 10-minute
  job cap. To N2: no repair needed.
- **00:14, J1 done in 1 h 27** (`a432bcb`, `a1db801`, `8bab9ef`; docs/49; ledger G21-G26,
  Q8-Q9). **Slow and arcing missiles as general physics**: a projectile is spent when it
  can no longer break skin (energy over frontal area; rifle 32, musket 39, arrow 17 m/s),
  not at 90 m/s; form drag for slow missiles (the arrow's flight matches the sheet at
  25-250 m); aim by elevation with the range error carried through the arc (the spread is
  longer along the line of fire than across it); a friend in the line of fire judged by
  the arc's height over him; arrival against armour by the angle of descent with a glance
  chance on rigid plate; protection stated per body (`armies`, `rigid`, `mass_kg`: the
  harness is load). With the new switch off every firearm pack is identical (12 of 12);
  on, only 1863 moves (balls through trees fly on: Little Round Top hits 86 -> 94 in
  300 s): recommended on in 1863 and napoleonic after a band check (to N2 or the final
  integration). **Agincourt, unchanged scenario and bands, 8 seeds**: arrows now hit (0
  -> 63 on seed 1; French incapacitated 5 -> 17) and the score is still 1 of 11: the
  French column breaks the English centre at about 320 s in every run: the encounter now
  waits on the press and fallen men (N2). Found on the way: only the front rank of the
  archers shoots (0.9 m between ranks inherited from the classical pack: a rank interval
  as doctrine data: to N2); no arrow at 200 m and openings at 149 m in three encounters
  because friend is told from foe only within 150 m (`IDENT_RANGE`: to O1); the arrow
  wound still uses the bullet table. Not built: the javelin (no source reached: to B5).
- **Started 00:16: E12** the canal bridge at Bénouville, 6 June 1944, from B4's dossier
  (docs/43 §10): a glider company's coup de main at night and the first counter-attack;
  a new pack `1944-british` on 1944 (the British army as data, reusable for Ortona and
  Outpost Snipe); bands written before the first run, all held out; measured on HEAD at
  its start and again at its end, to see whether tonight's rules (command passing on,
  surrender, hearing by night, suppression) help an encounter they never saw. Twelve
  agents in flight: B5, D3, E9, E11, E12, I5, K4, N2, O1, T3, U1, V5.
- **00:27, B5 done in 30 minutes** (sheets `2a6895a`, `50c8c2a`, `d66ee43`, `7be7a20`,
  `b972ec7`, `c00311f`, `001a247`; dossiers `8af7510`, `ba4ca85`, `aa2f748`; ranking
  `33b3645`; docs/42 §24-§29, docs/43 §14-§17; 44 new held-out bands, 202 in all).
  **Sheets**: §24 care and evacuation (orders from 1861 to 1943 forbid fighting men to
  leave the ranks with the wounded; where no bearers were organised they left and
  "seldom return"; four bearers to a litter, a 500-yard carry 20 minutes the round
  trip; no study of the share who leave); §25 ammunition (60-150 rounds a man for two
  centuries; 6-50 fired in an open fight, 60-160 in a close defence; resupply 45-60
  minutes; never men sent back); §26 engineers' rates (digging by the hour; a probed
  path through mines 16-22 man-hours per 100 m: **the model's probe and detector are
  7-20 times too fast**); §27 early firearms 1500-1700 (the Graz trials: 454 m/s mean,
  33-83 % hits on a man-sized target at 100 m from a fixed gun); §28 javelin and sling
  (a 0.35 kg javelin 32 m by hand, 49 m with the loop; a pilum needs 3 m between
  ranks); §29 sights and ranging (range misjudged by a median 20 %: the model's 0.30 is
  supported; **the sight stays where the leader set it**: the model's return to the
  battle sight inside 350 m contradicts the drill books). **Dossiers**: Merville
  Battery 1944 (paths through a minefield by hand at night; needs the British pack),
  Ostend 1602 (a night storm of a rampart; needs a 1600 pack), La Haye Sainte 1815 (a
  post lost for want of ammunition). **Ranking now**: La Haye Sainte, Merville,
  Lechaeum, Beersheba, Snipe, Ortona, Ostend. One caution for blindness: §25 takes its
  "fire slackens at 3-5 rounds a man" from La Haye Sainte itself: C1 is told not to use
  it.
- **Started 00:29: C1** ammunition in action and the care of the wounded, two roles the
  model has not had (the carrier and the bearer): rounds redistributed and brought
  forward, the leader's fire control as they run low; the wounded left for the bearers
  or carried by comrades who seldom return, litters, the aid post at a distance; drills
  on the training field with bands from the sheets; identical where the keys are
  absent; then on, with the panel. Twelve agents in flight: C1, D3, E9, E11, E12, I5,
  K4, N2, O1, T3, U1, V5.
- **00:31, T3 done in 54 minutes** (`8fdf1fb`, `cdacc19`; docs/38 §14;
  docs/panel/heldout-693c8c5-proof.json, t1-heldout-94424fa.json). **Ranges that
  followed the model**: of 16 changes to a band after it first existed, one followed a
  run (drill-wire-cutters: back to 0.8-1.0, now a miss at 0.71) and 12 were sourced;
  Singling's crew-hit band counted both sides (the US-only band carries the source's
  quantity and is met); the 1944 "hits under 183 / 274 m" bands now read rounds fired,
  as their source means; the 1916 wire-shelling range is the texts' 0-1 (the model: 29).
  No band deleted. **Every band in the built-in packs has a role**: the 30 unstated are
  fitted (each battle's rules were built on its runs); the classical pack can have no
  band of its own; one Pacific band added. **`tools/panel heldout`**: every scenario
  with a held-out band, wip and the packs not built in included, from a clean copy of
  the revision's data; proof on 1916, 1415 and 1973: 7 of 24 held-out bands met.
  **The score in one currency**: counting every held-out band with a stored value, **21
  of 51 met**; fitted bands about 4 in 5. **Held-out misses by what they point at (30)**:
  tank-duel acquisition 6 (set aside with A4), close-order contact 5 (N2), missile
  volume 4 (the archers' ranks and the 150 m identification: N2, O1), attack
  culmination 4 (I5, N2, U1), wound lethality 2, tank-infantry cooperation 2 (Flers),
  anti-tank fire discipline 1 (La Fière), obscurants 1 and crews away 1 (O1), surrender
  as a body 1 (I5), rate of fire in line 1 (to C1), wire-cutting by munition 1 and the
  drill's end rule 1 (to X1, K4). **The final run**: `tools/panel heldout --rev FINAL
  --runs 4 --force`: about 606 CPU-minutes (Rorke's Drift alone 284 as an upper bound;
  322 without it; 133 under the 10-minute job cap), and the 1944 whole-pack run for the
  two fire bands, 40. Not done: D3's contamination report had not arrived; events of I5
  and N2 not yet committed: for a later measures agent.
- **Started 00:33: X1** engineers' work as sourced rates: every engineering number
  against the sheets (the probe and the detector are 7-20 times too fast; the 1916
  high-explosive rate against wire is shrapnel's); a task as an amount, a front, a rate
  per man-hour by tool, light and fire; charges by the manuals' formula; digging in
  action if the sources carry it; the drills, Omaha, the raid before and after, nothing
  tuned back. Twelve agents in flight: C1, D3, E9, E11, E12, I5, K4, N2, O1, U1, V5, X1.

## 8. Work resumed on 12 December

The three ground encounters in the original brief had landed before this pass. The outstanding viewer check now covers all six WIP variants. At seed 1, two independent exports of each 90-second excerpt were byte-identical and Chromium drew all six. The [implementation check](26-next-expansion.md#implementation-check-12-december-2026) names the cases, the local preview and the difference between the Flers control and the original proposal.

**Viewer and gallery.** `6d1cc39` completed the exporter and appearance definitions for 1415, 1879, 1940 and 1982. `3397322` fixed a first-load failure and stale labels when switching replays. `64fc9e9` made gallery guidance work for scenarios that use their filename as their ID. `dbc497f` excluded appearance metadata from the pack audit. `db3f9f6` added lossless compression for staged gallery downloads. All 70 files in the existing local gallery round-tripped byte for byte, including with a forced 2 MiB part limit. The largest default transfer was 8,154,036 bytes. Chromium played the four-part Hougoumont replay through the original manifest URL. These measurements apply to the staged gallery; raw JSON sizes are unchanged.

**Casualty care.** `c058657`, `757b057` and `053aaec` add carrying, sharing a patient's weight, release, and a non-combat aid-post exercise. The scenario data identifies the assigned participants. The same exercise worked under another filename, and a scenario without the assignment kept its ordinary behavior. In the checked run the bearer put the patient down at 32 seconds and the exercise ended at 33 seconds. Reproduce from the repository root with `RB_WIP=1 tools/rbq run -- run --scenario drill-casualty-transfer --seed 1 --log --limit 90`.

**March regressions and workspace checks.** The untouched starting revision `0468b7b` had four failing tests (queue job 5997). On a non-combat march, a platoon leader overheard its own subordinate relay a movement order and switched to the company controller. Restricting inherited orders to the previous headquarters resolved all three march failures, including the coarse/fine route and load checks. On the combined source, job 6011 recorded 314 passed, one failed and five ignored. The remaining failure, `grenades_help_the_pair`, also failed on the untouched starting revision. The six-replay browser preview above predates the march fix.

**Other outstanding work.** The Bénouville directory pack and write-up, ammunition supply, and changes to sensing, field engineering and wall routing have separate implementation or validation work in the checkout. The last cross-pack held-out score above was recorded by T3 before this pass. It is distinct from an executable replay or a passing software test.

## 9. The run's stop, and the gallery simulated in the page (13 December)

**The stop.** The twelve agents in flight at 00:33 on 12 December (C1, D3, E9, E11, E12, I5, K4, N2, O1, U1, V5, X1) all ended at about 00:35 with the account's weekly usage limit, 9 h 50 min into the 24 hours. None of them reported. What they had committed is in the history above; what they had not is the uncommitted work in the checkout and the candidates under `refs/rb-agents/` (U1's four, and A4's `commit-c`, which waits for the user's word with the armour list, like F1's observed indirect fire). The second half of the run, waves and the final held-out panel included, has not been done.

**The gallery.** The published viewer still showed the 72 recordings of 10 December (no pack after 1973 except Valley of Tears, 260 MB). The step-by-step recorder (`1a09b10`), the worker in the page (`e205cc0`) and `tools/gallery-live.mjs` (`e205cc0`, `664e2fd`) replace most of them by simulation in the page: render/LIVE.md, "Any scenario".

- **Listed and measured**: 111 gallery runs of 15 packs at `1a09b10`, every pack as committed, each run to its end in the WebAssembly engine in Node, five at a time on the shared machine (92 runs in 23 minutes, the 19 work-in-progress ones of the built-in packs after them).
- **Simulated in the page: 88.** All of 1944 (69 runs: 9 to 600 times real time here; Kommerscheidt 6.9, Singling 5.1, Lanzerath 10, La Fière 9.4), 1916, 1904 Nanshan (35), 1914 Göritten (16), 1940 Haukila (33 over three hours), 1943 jungle patrols, 1982 Goose Green (28 over four hours), 1991 73 Easting (13), the 1863 vedettes (7), two classical ridges (8).
- **Recorded: 23**, the runs under 3 times real time: the close-order battles (Maida 0.1, Hougoumont 0.04 and 1.7 GB of memory, Quatre Bras, the cavalry and square drills, Thyrea, Barrosa, Agincourt and its volley drills, Rorke's Drift 0.4 and 1.2 GB, Little Round Top) and Valley of Tears. Eleven of them had no recording and were recorded natively through the queue (seven of the jobs on the remote workers).
- **Saved points**: 27 for the 17 runs whose whole simulation took over a minute here, one or two each on whole minutes, 1.6 to 7.8 MB, 117 MiB together. Each was kept only after the run resumed from its file reached the next point with the same memory, byte for byte, and the last one the same end. They are the larger part of what the simulated entries cost: the engine is 1.1 MB compressed and the eleven packs 1 MB.
- **Published** at 14:50 on 13 December: 114 files, 219 MiB (recordings 97, saved points 117, viewer, engine and packs 5), against 260 MB for 72 recordings before. The five ground films of `render/gallery/ground-films/` are not in it (`tools/viewer-stage --no-films`): they were filmed from the earlier recordings of runs that are now simulated again, and nothing on this machine could show them for a check before publishing.
- **Checked in headless Chromium**: Brécourt (guns, a jump to 25:00 through the saved point at 20:00) and a cavalry drill on a test copy; on the staged files Kommerscheidt (tanks, a jump to 41:40 through the saved point at 40:00), the compressed Barrosa recording, and the landing page (Göritten, simulated, with its chapters).
- **Not known**: whether the frame claude.ai shows the artifact in runs WebAssembly and workers. The page says so in its status line if it does not.
- **Limits found**: the measurement and the saved points run in Node on this machine only; under the load of the day each took about three times its own time. A saved point is about the size of the live state, so two of them cost more than the compressed recording of the same run: they buy the jump, not the storage.


## 10. The run resumed (13 December, 14:57 UTC)

The usage limit that stopped the run reset at 13:00 on 13 December. 9 h 50 min of the 24 hours
were used; 14 h 10 min remain, so the run ends at about 05:10 on 14 December. The coordinator
holds nine agents in flight, not twelve: twelve for ten hours is what met the limit.

**What the twelve stopped agents left** (read from the history and the checkout at `1e4a04f`):

| Stopped | State at the stop | Now |
|---|---|---|
| E9 Rorke's Drift 1879 | landed (`336e9ed`, `000f178`; docs/45): held out, 8 seeds, the post holds 1.00, the garrison never breaks, the Zulu break 0.25 at the edge of its band, opening range 195 m against 320-550 missed; its report was all that was missing | no successor; the gap it names (the opening range) is §8.11 of docs/37, with O2 |
| E11 Haukila 1940 | landed (`b31bd8c`, `4d028a4`, `0468b7b`; docs/48): held out, 0 of 3 tested bands (the road never taken; no surprise is possible because a defend order is alert at t = 0); missing mechanisms ranked there | no successor; its list goes to the next wave |
| V5 the viewer | `50298af` (WIP); another session completed the looks, the export and the gallery metadata on 12 December (`6d1cc39`, `3397322`, `64fc9e9`) | done by that session and by §9 |
| K4 the map reader | `3716a44` (WIP); walls blocking by default switched on in the checkout, unmeasured, 21 scenario files edited | **K5** |
| U1 suppression by near misses | docs/50 (`248d891`); four unlanded candidates under `refs/rb-agents/U1/` | **U2** |
| X1 engineers' rates | nothing committed; the probe rate and its drill in the checkout | **X2** |
| D3 one value per thing | `78f111a`; the next reconciliation in the checkout | **D4** |
| N2 close order | `e4b2aa9` (four rules, off), `f7398c7`; a fifth (the screen of the front rank) and pack switches in the checkout; docs/41 §10-§13 unwritten | **N3** |
| C1 ammunition and the wounded | nothing committed; three untracked files; another session built carrying, the litter and the aid post on 12 December (§8) | **C2**, ammunition only |
| E12 Bénouville 1944 | nothing committed; the pack, the write-up and the ground generator untracked | **E13** |
| I5 open order | `8b49bec` (WIP, unmeasured); another session narrowed the inheritance of orders (`7d9aa72`) | **I6** |
| O1 senses | `509f682` (WIP: hearing on by default, no panel logged) | **O2** |

Each successor has its predecessor's brief (kept in `~/.cache/rb-agents/briefs/`, taken from
the coordinator's record) and one common sheet (`RESUME-COMMON.md` there): take stock in half
an hour, land or put back what was left in the checkout, then the brief's tasks; three and a
half hours.

- **Started 14:57: K5, U2, X2, D4, N3, C2, E13, I6, O2.** K5 measures the walls flip first and
  puts buildings with openings next (Ortona and La Haye Sainte wait on them). D4 adds the
  seven directory packs to the lint: what each new pack had to restate is the run's measure of
  "simpler". C2 holds the other session's care model against the sheet (docs/42 §24) and
  builds ammunition. O2 measures what `509f682` switched on before anything else.
- **14:58, a fault of the coordinator's, and its repair** (`e91d170`). `1a09b10` (the browser
  host, 13 December) exported a function named `open`; the native build of that example, which
  the test run compiles, rejects it, so no test could run at any commit since. Found by the
  baseline test run at the start of this resumption (job 6232, 27 s); the exports now keep
  their plain names only in the WebAssembly build. The test run at `e91d170` is in the queue.
- **15:12, the test run at `e91d170`** (job 6238, 3.4 minutes): every crate builds and all tests
  pass but one, `grenades_help_the_pair` (crates/sim/tests/cqb.rs), which was failing on
  12 December before that day's work (§8). It is I6's first task.
- **15:30, the pool**: one worker timed out. Every
  remote job ran on the remaining worker, and 115 jobs waited. Compute is this wave's limit: slots
  that free up go to work that needs few runs.
- **16:04, D4 done in 1 h 07** (`29ca99c`, `bd2283f`, `f2d05fa`; docs/06 §3.13-§3.14;
  ledger W11-W15). D3's last reconciliation was complete in the checkout and is landed as it
  was: weapon calibres from their cartridges in 1944 (the cover law reads them), the 1973
  M1919A4 heats as the 1944 one, the smoke grenade's standing throw 30 m as a general default.
  It is a change of behaviour: 9 of 45 fingerprint runs differ (Lanzerath, Brécourt, Singling,
  the 1916 raid); on D3's own panel of 1944, 1916 and 1973 the bands met went from 28 to 30 of
  45, held-out 9 of 15 unchanged, no band left its range (not run again at HEAD). A fit now
  stays with its value: a doctrine that restates a number no longer reports its parent's
  `fit_on`. **What each new pack had to say** (`tools/pack-lint`, section (f)): numbers stated
  / restated from the base / unsourced: 1415 67/0/2, 1879 87/1/4, 1940 66/0/5, 1944-british
  70/0/4, 1982 52/0/3; 1811, 1904 and 1914 state none; against 1863 210/5/54 and 1991 498/3/3
  for the older packs on a base. The new packs restate nothing and state nothing a general
  default would carry; what they leave unsourced is almost all magazine capacity. **Held-out
  bands that are not held out**: Little Round Top's `side_count` (two) and `hit_range_q` and
  the Valley's `vehicle_kill_range_q` read numbers fitted on their own scenario; the nine bands
  of little-round-top-1863-real and the six of valley-of-tears-crisis read numbers fitted on
  the same battle's other ground; the 1879 Zulu doctrine carries a pace fitted on Little Round
  Top through its parent. Not done: 1916 on a 1944 base (30 lines saved against tying 1916 to
  every 1944 edit); the order of the twenty weak numbers (all are read by the same 77 bands:
  it needs a sensitivity run). The coordinator runs the identity check D4 could not get
  through the queue (`bd2283f` against `29ca99c`, eleven scenarios).
- **Started 16:07: T4** the measures, so that the final score is honest and affordable: the
  contaminated bands marked by one stated rule and the stored panels rescored; the plan of the
  final held-out run for sixteen packs on a 16-cpu pool, with cheaper variants; the metric for
  what a pursuit costs (K4's end rule that runs on); events of the infantry and close-order
  agents mapped; the builders' bands that no metric could read. D4's notes went to N3 (four
  close-order items) and E13 (the calibre change under its pack). Nine agents in flight: C2,
  E13, I6, K5, N3, O2, T4, U2, X2.
- **17:15, X2 done in 2 h 18** (`b8f1a0e`; docs/20 §2, §5, §10-§14; ledger E1-E9). X1's
  hunks were coherent and are finished and landed: a lane through mines is a party's task at
  the manuals' rate (FM 5-34: 5 m² a man-hour by probing; the party counted by unit within
  50 m; lifting inside the rate when a mate is at the lane; 0.67 of the rate by moonlight or
  darker), and **shell cuts in wire add up**: a belt is strips of front one gap wide, a round
  cuts its area over the gap in depth, and a lane opens when the cuts reach the belt's depth
  (the source's own form, "6 rounds a yard of front"), in place of a whole lane per round by
  chance. The 1916 high-explosive rate is its own (0.1 m², not shrapnel's 1.4). Eight runs a
  drill, no band changed: the 1916 wire-shelling drill, held out, 28.6 lanes -> 0.0 against
  0-1 (**a miss closed by the source's rule**); the probed footpath 6,562 s against
  5,340-7,340; **drill-mine-lane, held out, now misses** (20,811 s against 900-2,700): its
  one engineer is a party of one at the manuals' rate, and the band's 18-36 minutes is a
  detector team's rate. Omaha and the raid identical. Not built: digging in action (designed,
  docs/20 §12), charges by formula, mine laying. Its requests went to T4 (a drill's
  `[[run_limit]]` is refused by validate; the mine-lane band's text), K5 (a key for who digs)
  and I6 (a squad halts in file on its objective: the wire-cutters drill misses "crossed
  share" for that alone; who digs).
- **Started 17:17: E14** Lechaeum, 390 BC (docs/43 §8): javelin men who will not be met against
  a Spartan regiment on the march; a new pack `390bc` on classical, from data only, the
  javelin from docs/42 §28, twelve bands frozen before the first run, held out; the pairs
  without javelins and without sallies. Nine agents in flight: C2, E13, E14, I6, K5, N3, O2,
  T4, U2.
- **17:24, C2 done in 2 h 26** (`ba36380`, `969c5c7`, `33d0e18`; docs/53; ledger L1-L7).
  **Ammunition in the firing line as a doctrine rule**, off unless a doctrine has a `supply`
  table (no pack has one): a man low on rounds takes them from a casualty within reach or
  levels with a comrade in a lull, only the same round; he calls when low and when out;
  carriers of a headquarters answer the calls they hear with a bandoleer each and go back
  for more; from 30 rounds a man fires only at an enemy he sees now, at half the rate, and
  from 5 only within 50 m. Identical with the table absent (five scenarios). **What the
  model fires today against the sheet** (docs/42 §25): attackers are inside the sheet's 6-50
  rounds a man; **defenders run dry in the half hour the sheet gives one to three hours
  for** (hedgerow's Germans 134 rounds a man, 22 of 34 out; Lanzerath's Americans 136, 13 of
  22 out); in the blank-fire drill every man is empty in 5 minutes without the rule, and
  with it the first hand-over comes 85 s after the first call but the 1,000-round reserve is
  gone in 25 minutes. The cause is not supply: **every man fires every 2-4 s at any enemy in
  sight, and nothing sets a rate by order**. That is the finding, and it went to I6. With
  the 1944 table on (a candidate, not landed): out of rounds at 30 minutes 22/34 -> 1/34 and
  13/22 -> 3/22, no band changed status on two battles at four runs. Of the care the other
  session built (§8): a man can be lifted and carried, but no doctrine carries anybody in
  battle, and the lift and lower times, the two-man litter at any distance and the 200 m
  walk of the walking wounded have no source (docs/53 §3). C1's `care.rs` is out of the tree;
  the stray `c1/` held D3's hunks and is deleted. La Haye Sainte's drill was not built;
  docs/53 §5 says what its file must state.
- **17:25, the coordinator's panel for C2** (in the queue): 1944 and the Pacific pack at four
  runs with the supply table off (`ba36380`) and on (`40bec04`), about 80 CPU-minutes.
- **Started 17:25: E15** Beersheba, 31 October 1917 (docs/43 §11): 800 mounted riflemen
  charging trenches at dusk; a new pack `1917-palestine` on 1916, from data only, eighteen
  bands frozen before the first run; the sights that stayed at long range as a finding if no
  construct can say them; the pairs at a walk and dismounted, by daylight, without the guns.
  C2's lines went to I6 (the rate of fire by order; ammunition levelled at a
  reorganisation) and T4 (events of supply). Nine agents in flight: E13, E14, E15, I6, K5,
  N3, O2, T4, U2.
- **17:37, the queue, on the user's word that agents were waiting on remote work that was
  stuck** (`a5cda2a`). One worker repeatedly disconnected. Its jobs were lost at 15:24,
  15:38-15:42, 16:56 and 17:35 (25 losses in the daemon's log) and queued again each time,
  which is as designed. Two things were wrong. **Orphans**: a worker that slept does not see
  its ssh connection die, so the lost copy ran on when the worker woke, for nobody, on cpus
  the queue counted as free; three such sessions were on the worker (two fingerprints 1.9
  hours old, a Goose Green validate 39 minutes old) and are stopped. Every remote job now
  gets a byte every 20 s through its ssh and the worker stops a job that has had none for
  90 s (tried on a copy: a normal run; silence: lost after 11 s, nothing left; bytes past the
  limit: runs on; the local side killed: nothing left). **Waiting**: with one worker for
  most of the wave and up to 115 jobs queued, the long jobs waited longest (K5's two Little
  Round Top validates 131 minutes, the coordinator's fingerprint 68, I6's 45): the order
  favours short jobs, and a job lost to a sleeping worker starts again from nothing. Not
  changed; the queue is at 34.
- **17:52, the supply table on the 1944 panel: not to be switched on as it is** (the
  coordinator; 1944 and the Pacific pack, four runs, `ba36380` against C2's candidate
  `40bec04`; docs/panel/supply-off-ba36380.json, supply-on-40bec04.json). Bands met 22 -> 20
  of 33, held-out 8 of 13 unchanged, fitted 14 -> 12. The infantry fights barely move
  (Lanzerath, Brécourt, hedgerow), which is what C2 saw on two battles. **The tank battles
  move a great deal**: Singling's US mediums lost 2.25 -> 6.00 of 7 (0-2), US men
  incapacitated 8.75 -> 21.25 (5-20: ok -> miss), German losses 76 -> 42; Kommerscheidt's
  median range of US rounds through German armour 277 m -> 72 m (183-274); Omaha's platoon
  loss 4.25 -> 6.5 (0-6: ok -> miss). The likely cause, to be confirmed in a trace: the
  rule's thresholds are counts of rounds (economy from 30, hold from 5 and then only within
  50 m), read for every weapon: a tank or anti-tank gun starts a fight near or under 30
  rounds of a nature and a launcher under 5, so the crews fire at half rate from the first
  shot and the launchers hold their fire to 50 m. The sources (IDR 1911 ¶551) speak of a
  rifleman's pouches. The rule needs its thresholds as shares of a weapon's own first load,
  or to be the rifleman's alone; it stays off, and this goes to the next agent on fire
  control with the rate of fire by order.
- **17:54, E13 done in 2 h 57** (`af8d7d1`, `b72cd47`, `68fcf69`, `004bcd3`, `2315fdc`,
  `3d9d519`; docs/51; pack `1944-british`; ledger B1-B9). **Bénouville, held out: 2 of 12
  bands on the frozen file, 3 of 12 at `c073a38`, and the bridge is held in none of 8 runs.**
  E12's file had never loaded (two keys); the bands were frozen in `af8d7d1` before any run.
  The pack states 11 entries and 119 numbers and takes 147 entries and 3,331 numbers from
  1944. What the general rules do on a night coup de main, from a traced seed: **the garrison
  is alert from the first second** (a sentry hits a man at 68 m by moonlight at 2.5 s; the
  first German shot comes at 4.7 s against 10-120; in the record the crash was taken for
  falling wreckage); **nobody rushes the bridge** (at the first shot every section goes to
  ground, and the inherited US drill makes a deliberate attack of it: a section sent 220 m
  to a support position, the rest waiting for a signal; a platoon lies 50 m from the bridge
  for half an hour); so the British lose 52 of 107 against 3-12, the garrison never breaks,
  and the anti-tank bands fail downstream of the bridge fight. Two faults of the file were
  corrected after the first result was recorded (the waiting tanks fired from 500 m an hour
  early; a gap in the wire where the record has the glider's nose) and changed no band's
  status. 29ca99c (D4's calibres) is the only change of behaviour between its second and
  third columns and moved nothing but one chance value. Mechanisms it names: a defender's
  state of alert (asleep, the time to wake and man a post; a noise not taken for the enemy)
  and night sight of still men (O, I): **the same gap Haukila named**; a hasty assault when
  the objective is within a rush and the men are briefed for it (I); how long men stay down
  under fire that misses (U). The map could not say: water that refuses a man except at a
  bridge, a bunker with an embrasure and a door, an arrival at a time and place. **A hazard
  it found**: a `--pack DIR` run takes DIR's base packs from the directories beside it in
  the checkout, with whatever is uncommitted there; E13 staged each commit's 1944 beside a
  copy of its pack. E14 and E15 are told; the queue should do the staging.
- **Started 17:57: E16** the Merville Battery, 6 June 1944 (docs/43 §14), in the British
  pack: paths made by hand through a minefield under a clock (the held-out test of X2's
  rates: three bands, run first and alone), then the Bangalore breach and the assault on
  the casemates (eleven bands, run once as the rules stand). E13's notes for the measures
  went to T4. Nine agents in flight: E14, E15, E16, I6, K5, N3, O2, T4, U2.
- **17:58, O2 done in 3 h 01** (`5686630`, `26cd825`, `e893454`, `a3ab7df`, `eb5532e`,
  `781daa2`; docs/37 §9; ledger H14-H16). **Hearing on by default, measured at last on one
  commit** (`e91d170`, off against on): 23 of 24 sampled runs differ, every pack with men in
  it; on 1944, 1916 and 1973 at four runs the bands met go 28 -> 30 of 44 (held-out 9 -> 10
  of 16), no band leaves its range; Lanzerath's loss ratio 2.64 -> 11.08 (miss -> met), its
  frontal-phase losses 11.25 -> 3.0 (still out, towards the band); the raid's "party back
  out" 1.00 -> 0.50, on its band's edge. Two of O1's claims for it were artefacts of a panel
  across two commits. It stays on; **the napoleonic, 1863 and classical packs and the seven
  directory packs moved with it and are not measured**. The path through the air is finished
  and identical where nothing obscures (0 of 23 runs differ): a scenario's `[weather]` is
  read by men and vehicles, one choice of sight for both. A defect of the old vehicle law
  found by a drill: two tanks without night sights killed each other at 600 m on a dark
  night within 5 s (light entered as its square root, with no edge); vehicles now have the
  men's night edge scaled by the target's size (a tank about 150 m on a dark night, 480 m
  under the moon). Fog at 450 m: one target of six, at 20:41, against all six by 5:21 in
  clear air. Vehicles losing a target in smoke is behind a switch, off, unmeasured. 73
  Easting with the storm read from the scenario: first round through armour 3,025 m -> 315 m
  (1,000-2,000), Iraqi gun rounds 363 -> 87 (2-15); every band still misses, for the layout
  (berms that hide a T-72 whole; every crew aboard), not for sensing. Open: a crew does not
  share what its gunner sees (the T-62's infrared sight never fires at night); identification
  (§8.11) not started.
- **The coordinator will not run one of O2's requests**: O2 says its panel of hearing on the
  napoleonic pack (about 190 CPU-minutes for both sides) was refused by the permission
  system as a heavy run and asks the coordinator to run it. A run refused to an agent is not
  run for it by another hand; it is put to the user.
- **17:59, the coordinator**: `bd2283f` (D4's fits) against `29ca99c`: identical, 5 of 5
  runs (Little Round Top, the Valley, Maida, hedgerow, 73 Easting; seed 1, 200 s; job 6979
  on the worker; the first attempt, eleven scenarios on four local cores, was cancelled
  after 37 minutes for holding the build cores). `tools/stage-pack` (`225700d`): a pack
  directory with its base packs as a commit has them, for `--pack` runs (E13's hazard).
- **Started 17:59: O3** surprise, the gap three held-out encounters name (Haukila, Bénouville,
  the opening range at Rorke's Drift): a body's readiness (who is awake and at his post, the
  time from alarm to fighting) and identification (perceived, suspected, known hostile: what
  each permits), sources first, behind switches, then the three encounters in three columns
  each (the frozen result; readiness stated from the dossier with the switch off; on). Nine
  agents in flight: E14, E15, E16, I6, K5, N3, O3, T4, U2.
- **18:00, N3 done in 3 h 03** (`2738572`, `bb17af4`, `3f6b821`, `741e780`, `7793b64`;
  docs/41 §10-§13; ledger N27-N31). N2's four rules were cleanly gated and are kept; its
  fifth (the screen of the front rank) is landed, off. Each rule measured alone on copies of
  the packs. **On for the classical pack (1415 inherits): the fallen as ground and the hold
  in contact.** On the ridge (4 seeds, two grounds, the clock lengthened to 600 s in the
  copy) the first men to break stand 1.4-2.4 m behind their front, the second and third
  ranks, as du Picq and Thucydides have it, where they were the front rank (0.0-0.6 m), and
  the break comes at 391-567 s, not 193-231 s; with all five rules nobody breaks in 600 s.
  **The press is exactly zero everywhere**: an assault's frame stops at its objective, so
  the rear ranks never close up on a held front. **Nothing on for the napoleonic pack**: the
  hold turns Maida into a sustained melee, the fallen raise the British loss to 0.24; the
  square rule makes the drill's square stand in 3 of 4 (it routs in 4 of 4 at HEAD, visible
  now that the band reads `side_broke`) but costs Quatre Bras two bands, because the 42nd's
  faces are open while it forms. Agincourt, held out: the English still break in every run
  (319 s -> 337 s with the classical choice). Little Round Top on the real ground: 5 of 9,
  unchanged. **Two things for others**: Maida meets only 5 of 8 at `e91d170` with every rule
  off, against 8 of 8 at `a4a10fd`: something between moved a fitted battle unseen; and the
  shipped ridge scenarios end on a 240 s clock, so with the classical choice on they may now
  end with nobody broken. Next for the stream (docs/41 §13): a hold only while a man is
  fighting; the open face of a forming square; the drive that makes a press; the pursuit.
- **Started 18:02: G5** the generalisation pass, from the side of the battles that stood:
  Maida's fall bisected to its commit (hearing on by default is the first suspect) and the
  cause from a trace; the classical pack and Agincourt before and after `bb17af4`, and the
  ridge's clock against the sources; hearing on the packs nobody measured (not the
  napoleonic panel, which is with the user); the vehicle switch O2 left off; the ledger's
  count of queued and suspect rows then and now. It edits no code or data. Nine agents in
  flight: E14, E15, E16, G5, I6, K5, O3, T4, U2.
- **18:11, K5 done in 3 h 14** (`4dbe46c`, `8c201c1`; docs/36 §10-§12; docs/11 §7; ledger
  K1). **Walls block movement by default.** K4's flip was in the checkout unmeasured; K5
  measured it and landed it. The brief's list of eleven scenarios was stale (they all said
  `walls_block = true` already): the flip really changes sixteen, and the 23 files that only
  lose a line, with Maida and Hougoumont, are identical. Omaha: 5 of 5 bands before and
  after (men climb the sea wall). The five close-quarters beds move by 6-12 points of 48
  runs (the pair climbs a 1 m bank in 3 s where it walked through it): the pair's losses
  come inside their expectation, the supported team meets its own, the supported pair
  misses before and after. Agincourt identical. **One exception, with its reason in the
  file: Little Round Top**: on the real ground 5 of 9 -> 2 of 9 bands with walls blocking
  (the Maine's charge 0.75 -> 0.25 of runs), on the other ground the same 4 of 9; four runs,
  no trace, so no verdict: the candidate cause is that a formed body cannot pass the ledges
  by files (`close_order.pass_m` is off in 1863). K4's reader work (3716a44: buildings with
  openings, loopholes and roofs; water with depth, banks and fords; a trench's width;
  `[weather]`; `run_on_s`; four drills from Rust to data) is identical on the 17 scenarios
  that could be measured. Not built: sight and fire through loopholes (the reader carries
  them, the senses and the ballistics do not read them: the lines are in docs/36 §10);
  arrivals at a time; `via`; digging in (designed). `check-pack` now warns of men placed
  off the map: ten files.
- **Started 18:13: K6** the map reader from the builders' lists: an arrival at a time or an
  event (four encounters worked around it; Bénouville's tanks sat on the map an hour
  early); water that refuses a man, a bridge, the sea as an exit; sight and fire through
  openings (Rorke's Drift, La Haye Sainte and Ortona wait on it); `via`; the men off the
  map; K4's unchecked drill conversion. K5's lines for the harness went to T4. Nine agents
  in flight: E14, E15, E16, G5, I6, K6, O3, T4, U2.
- **18:13, I6 done in 3 h 16** (`66c829f`, `a7e01e0`, `fe54bdf`, `afbb9af`; docs/31
  §9-§10; ledger I28-I34; docs/panel/i6-off-a7e01e0.json, i6-on-a7e01e0.json). I5's rules
  had never been measured; **each now has a switch and was measured alone** (and a named
  rule can be switched without a rebuild: `RB_DOCTRINE_OFF`, `RB_DOCTRINE_ON`). The failing
  test was broken by hearing coming on by default (the bare pair now wins 79-85 %); it
  asserts what grenades still do. All of I5's rules off -> on, the 1944, 1916, 1973 and
  Pacific panel: 28 -> 30 of 44 bands (held-out 9 -> 10). Singly: **the checked section
  going on at a silenced position** moves Lanzerath's frontal losses on the real ground
  3.00 -> 1.25 (0-1, held out): on. **A post giving itself up** is what lets the bocage
  attack succeed (0.25 -> 0.75; 0.00 without it) but gives fewer prisoners where it should
  give more (Brécourt 2.00 -> 0.75 against 3-12): on, its row queued. **An order in force**
  keeps Brécourt's loss ratio on the real ground in its band: on. **The plan passing with
  the command** helps Omaha (losses 6.25 -> 4.25, into 0-6) and makes Darwin Hill, held
  out, worse (Argentine losses 22.5 -> 11, prisoners 9 -> 0.5, the gap while pinned out of
  its band): **off, as incomplete**, so Omaha's band is expected to miss again. Three
  sourced rules changed nothing in any run. Darwin Hill at four seeds: A Company's losses
  36.8 against 12-24 with the rules on or off; **the main gap there is a company that
  holds at about 43 minutes and nothing renews its attack** (designed, docs/31 §10.6, not
  built). A launcher fired at a work: built, off, changes little. Of 7d9aa72 (the other
  session's): right in general. Designs written, not built: a squad deploying on its
  objective; who digs; the rate of fire by order (§10.9). Not done: lifting fire for one's
  own assault, rear-arm crews in a surrender, the raid's withdrawal, Brécourt's support
  position.
- **Started 18:14: I7** fire control: the rate of fire by order (a sheet of the manuals'
  rates first; a leader's fire order sets the rate and may hold fire to a range; behind a
  switch), C2's supply rule repaired (its thresholds as shares of a weapon's own load, after
  a trace confirms the coordinator's reading of the tank battles), ammunition levelled at a
  reorganisation; the blank-fire drill and the defenders' rounds against the sheet; the
  panel off and on. Nine agents in flight: E14, E15, E16, G5, I7, K6, O3, T4, U2.
- **18:25, E15 done in 1 h 00** (`7dcedb2`, `b97889f`; docs/55; ledger R1-R8). **Beersheba
  1917, held out: 4 of 15 bands** on 8 seeds, the bands frozen before any full run. The
  general rules put the riders into the town in every run (band 0.6-1), nobody breaks, and
  the share killed among the hit is the record's (0.49 against 0.38-0.60), as is the share
  killed at the works (0.74). Losses are twice the record's (61 killed against 26-40; 148
  killed and wounded against 52-85). The causes, from the trace: **the sight is judged anew
  at every shot**, so 97 % of the approach's hits fall inside 800 m (0-0.35) where the
  record is that the sights were never lowered below 800 m (docs/55 §5 writes the mechanism:
  a sight set by a fire order and kept; docs/42 §29 holds its sourced keys); **the 1916
  doctrine's opening ranges are a night raid's** (rifle 100 m, MG 08 400 m), inherited by
  day: first fire at 384 m against 800-2000 m; **a trench is no obstacle to a horse** and
  nobody dismounts (10 Ottoman killed against 70-200); **a gallop of 3.5 km costs the horse
  nothing** (the town in 749 s against 1200-3600 s); **a squadron's shouted word does not
  carry along a 490 m line** (no trumpet, no conforming by sight), so the lines are clumps
  by 200 s. The pairs that the record says should differ do not (daylight; the guns on Hill
  1180; a walk against a gallop: speed saves no one). **For the pack schema**: a pack on
  1916 cannot `take` a horse, so 70 of its 120 numbers are restated from the napoleonic
  pack, among them a close-order table nothing reads. Two bands were measured wrongly
  (`defender_breaks` on an open-order garrison: the third builder to fall into it today; a
  condition counting the fallen) and are corrected, not re-run: the final panel runs them.
- **Started 18:27: I8** the attack carried through, from three held-out encounters that
  miss alike: the renewal of an attack after a hold (Darwin Hill), the rush on an unready
  enemy within a short distance (Bénouville; on O3's readiness, not a second model of
  surprise), a squad deploying on its objective, the plan passing with the command
  repaired or explained; traces first, then a sheet of the manuals, then rules behind
  switches. Beersheba's sight and opening range went to I7 (one fire order names a range
  and a rate), the `defender_breaks` trap to T4, the trench against a mount to K6. Nine
  agents in flight: E14, E16, G5, I7, I8, K6, O3, T4, U2.
- **18:30, an agent's script wrote docs/42 whole and lost another's uncommitted section**
  (I7 erased O3's §30, the sheet on surprise; I7 reported it at once). The coordinator put
  it back at 18:32 from O3's own tool call in the session's record (60 lines and the
  contents line), and both were told. New briefs say: never write a shared file whole from
  a script; edit by exact replacement.
- **18:33, U2 done in 3 h 35** (`8e9e365`; docs/50; ledger P1-P10 in §8o). **The law of
  suppression by fire that does not hit is landed, off in every pack**, identical with the
  switch off (18 of 18 runs, text fingerprints). The chance that a passing round or a burst
  puts a man down falls with the logarithm of the miss distance, with a reach that grows
  with the round's energy or the shell's filling, fitted only on the trials' table: the
  distance at which half go down is 7.2 m for a 7.62 mm burst (trials 6), 23 m for a .50
  (24-26), 106 m for a 105 mm shell (51-118), 174 m for a 155 mm (104-144, the worst
  point). On the training field the fitted drill meets 3 of 3; **the held-out drill, the
  share of men kept down by a rate of shells, meets 0 of 4** (0.30-0.38 at 20 shells a
  minute against 0.75-1.0): a shell holds a man down several times the 3 s measured for a
  passing round, and no source for a shell's hold was found, so none was built. **In the
  battles the law costs three bands and gains none** (4 seeds, off against on, one binary):
  Brécourt on the real ground (German losses 16.75 -> 14.75 against 15-40), Omaha (the
  platoon's losses 4.25 -> 7.25 against 0-6), Kommerscheidt, held out (the median range of
  US rounds through German armour 269 -> 61 m against 183-274). The traces say why: **the
  doctrine does not use the suppression.** At Brécourt the crews fired at are now pinned
  six times as often, and the assault team is still shot from a hole whose gunner was
  pinned five times and at whom nobody fired in the 3.5 s before the team reached him: the
  assault neither waits for the position to be down nor fires as it closes; a pinned man
  in the open stays where the fire reaches him (Omaha); a pinned man kneeling in a shallow
  hole is still seen (Lanzerath). Men in ranks: the foxhole trials do not support the law
  there; it stays off in the musket packs. Not built: a shell's hold, a gun shield as a
  parapet, the law for vehicle weapons and volleys.
- **Started 18:34: D5** the pack schema, measured by what a new pack must state: `take`
  across packs (Beersheba restated 70 of its 120 numbers from the napoleonic pack because
  1916 has no horse), general defaults for what no source distinguishes between armies (a
  mount's physiology, drill keys and words stated twice, shared cartridges), no table that
  nothing reads, a load per army (Lechaeum's peltasts carry the hoplite's bronze); identity
  on every pack is the test. U2's findings went to I8 (the assault reads who is held down)
  and I7 (the rate a base of fire must keep: 0.7 rounds per metre of front per minute to
  hold half the men). Nine agents in flight: D5, E14, E16, G5, I7, I8, K6, O3, T4.
- **18:42, E14 done in 1 h 26** (`60e6ba5`, `5b35b89`, `6b29d81`, `6455747`, `b42ce3f`;
  docs/54; ledger P1-P6 in §8o). **Lechaeum 390 BC, held out: 4 of 8 readable bands** on 8
  seeds (four more, the sallies, cannot be read: there is no sally), and only one of the
  four means anything. **The javelin behaves as the record has it**: the hits fall on the
  unshielded right (right arm 30 against left 9; put the chain on the shielded left and
  they move to the left), and before the break the mora loses about 150 killed an hour
  against the record's 50-250. **The mora breaks 157 s after the first javelin with 6.6
  killed**, where the record has hours and 200-300: 86 % of the men go from steady to
  broken in 54-152 s from friends falling and missiles arriving; nothing weighs that the
  enemy cannot close or that the wounds are light. With no javelins nothing happens (the
  contact rules invent no fight). The slice was cut for cost before any long run (at the
  full 2,699 men a second of battle takes four of the clock): 600 s, the 750 m of chain
  the mora meets, Callias not fielded. Of the pack's 124 stated numbers 52 are classical
  protection tables restated only to add `armies`; 72 are new and sourced. The format
  could not say: a sally by part of a body, a keep-out in any direction, a javelin picked
  up again, a load per army, an arrival on an event, a year before Christ, the sea as an
  exit.
- **Started 18:44: N4** when a formed body breaks: every held-out encounter with a formed
  body breaks it far too soon (Lechaeum 157 s; Agincourt's English in every run; the ridge
  before today's hold), on nerve constants tuned on Maida alone (three of the ledger's ten
  most likely overfits). Traces of the nerve's terms across Maida, Lechaeum and Agincourt
  first; a sheet of what the record gives on bodies standing under missiles they cannot
  answer; one rule behind a switch; every encounter off and on. Lechaeum's schema finding
  went to D5, its notes on two metrics to T4. Nine agents in flight: D5, E16, G5, I7, I8,
  K6, N4, O3, T4.
- **18:45, T4 done in 2 h 39** (ten commits, `dfb2153` to `8f29028`; docs/38 §15;
  docs/panel/families.toml, heldout-0c7ffcf-proof.json). **The held-out score is in an
  honest currency**: 23 bands called held out read a number fitted on their own battle
  (Little Round Top 12, the Valley of Tears 7, Singling 1, Kommerscheidt on the real
  ground 3) and are now `fitted`; a number fitted on another battle and carried over leaves
  a band held out, since that carrying over is what the test measures. 1863 and 1973 now
  have no held-out band at all. **The latest stored value of each held-out band: 13 of 29
  met; 46 of the 76 held-out bands have no stored value yet.** By what the model had seen:
  no fitted band on the battle 5 of 16 (Flers 3 of 4, Agincourt 2 of 11, Bénouville 0 of
  1); a fitted band on the battle 4 of 7; drills 5 of 7. **The final run**: 76 held-out
  bands on 22 scenarios in nine packs, about 470 CPU-minutes at four runs, 57 minutes on
  16 cpus, nearly all of it Rorke's Drift's one job (228 CPU-minutes, never measured at
  full length); without 1879 about 204 CPU-minutes and 13 minutes. Measures added, each
  with a test and identical fingerprints: losses after an end rule was met, a selection by
  billet, `given` on a share of events, a casualty carried, horses killed, a drill's run
  limit, a scenario found by its file's name. **`defender_breaks` and `attacker_breaks`
  now give no value where no body in close order was logged**: Agincourt's "collapses" was
  a miss by construction, Goose Green's and Beersheba's "do not break" met by
  construction. The sweep of measurement code changed under unchanged bands found seven
  cases, none silently repaired (the front redefined in the commit that made Maida pass;
  quiet runs ending early; `run_on_s` adding to every loss count); and Haukila's time
  band counts a failed run as its own upper limit, so a failure meets it. One test failed
  at HEAD on the 390bc look file; the coordinator corrected the line (`b90af9c`, a head
  colour, presentation only), unconfirmed until the next test run.
- **Started 18:47: T5** the measures before the final run: the test run at HEAD; T4's
  corrections of readings applied for the builders who have finished (the breaks trap in
  1415, 1982 and 1917; Haukila's failed runs dropped; Bénouville's, Beersheba's and
  Lechaeum's bands as T4 wrote them; the mine-lane drill fielding the party its band's
  source describes), each recorded as a correction and not re-run; the score per battle
  beside the score per band, as a report the final log can carry; the final-run plan
  re-made, with Rorke's Drift's cost from the queue's records. Nine agents in flight: D5,
  E16, G5, I7, I8, K6, N4, O3, T5.
- **19:23, E16 done in 1 h 27** (`af9684f`, `0d9827e`, `3e4ae83`, `b1049fd`, `fb136d7`,
  `b6bda2c`; docs/56; ledger B10-B14). **The Merville Battery 1944, held out, in two
  slices, both frozen before any run. The paths (01:00-04:00): 1 of 3 bands**: no path
  reaches the inner wire in three hours in any of 8 runs; run on, the paths take 8.4 h
  (the party of three) and 12.1 h (each pair). That is X2's probe rate working exactly as
  specified, to within 3 % of the arithmetic, and **three to four times slower than the
  record**: the record's men crawled and felt for trip wires, they did not prod every
  hand's breadth; that method is not in the model, and no rate for it was sourced. In
  the trace: a lane dies with its prodder (nobody of the party takes up the probe); the
  fidelity switch to an Element stops every lane; a prone man is seen and killed at
  80-90 m under an overcast moon where the record has one unseen at 30 yd for half an
  hour. **The breach and assault (04:00-05:00): 3 of 11**, one of them by construction:
  the battery is overrun in no run (0.6-1); the gaps are blown about 100 s after the
  start where the record has 15-30 minutes (nothing holds a body for its orders or a
  signal); the assault crosses 200-300 m inside the wire by fire and movement and dies
  before the casemates; British losses are right in number (60 against 30-75); prisoners
  7-8 against 15-45 (a garrison in a closed work never gives in as a body); men in file
  drift off a 1.2 m path into strips they believe mined; a side's own men walk through
  the field it laid; the mine metric counts both sides and so passed falsely. The
  counterfactuals (8 seeds each): paths 3 m wide, prisoners 13.5; the breach held to the
  plan's time, worse; the men at the quarters put in the casemates, British losses 45
  and still no overrun. The pack states 164 numbers and takes 3,345; the .303 cartridge
  is stated a fifth time. The screenshot timed out twice (headless browser processes of
  9 December, not this run's, hold more than two cores).
- **Started 19:25: X3** the engineers: a party's task that outlives its man and survives
  the fidelity switch (two faults of the kernel, general to any act that takes time); a
  sheet of the methods of making a way through mines by hand and their rates; the method
  as data (rate, width, night, the share of mines it leaves); men keeping to a marked
  way and a side's own men keeping out of its own field; Merville's two slices as the
  test. Merville's other findings went to I8 (orders take time; the rush in the dark; a
  work that gives in), K6 (an order that waits on another's event; a shut door;
  concrete), T5 (the mine metric by side; a metric that reads 0 when nothing happened),
  O3 (the prone man by night) and D5 (the cartridge stated five times). Nine agents in
  flight: D5, G5, I7, I8, K6, N4, O3, T5, X3.
- **19:44, the user's word on two questions.** Yes to stopping the three headless
  browsers left from 9 December (one process of theirs held 2.2 of the six cores): stopped
  by process id at 19:45, none left. The napoleonic hearing panel: to wait until the
  viewer is published with the recent gallery; the gallery was begun at once (the engine
  built at `aa5c213`, then every pack's runs measured, the saved points remade, the
  artifact republished).
- **19:48, G5 done in 1 h 46** (`abc715f`, `9d0a535`, `ff84668`, `2f31df6`; docs/57;
  docs/panel/g5-pass2-9d36863.json, g5-maida-e91d170.json; ledger §1 and M1-M2). Every
  comparison on one binary and the packs as committed, one `[params]` line changed.
  **Maida's fall from 8 of 8 to 5 of 8 is `509f682`, hearing on by default, and inside it
  `HEAR_MOVE` alone** (with it off the run is byte-identical to hearing off: 8 of 8 on
  seeds 1-4). The cause is not hearing but a constant fitted under the old rule:
  `CO_DOWN_SHOCK` counts the falls a man perceives within 10 m; a flat 20 m hearing of
  friends perceived all of them, and hearing by physics hears a man fall under heavy fire
  within about 3 m: the volleys' shock shrank, the French break at 294 s where they broke
  at 263 s, and the British close to the bayonet. **The classical pack after `bb17af4`**:
  both ridges now end on their 240 s clock with nobody broken in 4 of 4 (a side broke in
  4 of 4 at 194-231 s before); the clock fitted the old rule, and no source gives a
  length ("long and stubbornly"); Agincourt 0 of 11 either way (it met 2 of 11 at
  `693c8c5`: a third change, unexplained). **Hearing on the packs nobody had measured**
  (2 seeds): 14 -> 11 of 54 bands, all of the loss Maida's; Haukila 2 -> 3 of 6 (the
  first Soviet shot at 4.4 m where it was 264 m), Bénouville 3 -> 2 of 12, 73 Easting,
  Agincourt and Darwin Hill unchanged; Little Round Top not run (96 CPU-minutes).
  **`VEHICLE_LOST_IN_OBSCURANT`: on**, by 16 of 28 bands either way, two ranges moving
  toward their bands (La Fière's first round 155 -> 113 m; the Valley's nearest
  perforation 601 -> 283 m), Singling's mediums lost 2.25 -> 3.50 away. **The ledger,
  counted from its rows**: queued and suspect 48 + 29 of 205 at `a4a10fd`, 50 + 31 of
  240 when the run resumed, **54 + 41 of 310 now**: today added 11 queued and 10 suspect
  and resolved 5. The list of the ten most likely overfits now begins with the Maida
  close-order constants.
- **Started 19:52: H1** mounted troops, from Beersheba: leading by sight and signal (a
  shouted word does not carry along a squadron's line), what a gallop costs the horse,
  dismounting (the Light Horse were mounted riflemen; nobody dismounts), a trench
  against a horse; a sheet first; the cavalry drills and Quatre Bras as the fitted side,
  Beersheba as the test. G5's findings went to N4 (what a man in the ranks knows of the
  men falling round him; the ridges' clock; Agincourt's two lost bands), O3 (the vehicle
  switch on) and T5 (ledger ids used twice). Nine agents in flight: D5, H1, I7, I8, K6,
  N4, O3, T5, X3.
- **20:01, T5 done in 1 h 14** (`3fe81b3`, `e3c4001`; docs/38 §16). The tests at HEAD
  (`b90af9c`): 379 passed, none failed (the look test passes with the coordinator's
  line). **Twenty-two corrections of readings**, each with a dated comment in its file
  and a row in docs/38 §16.1, none re-run: the breaks trap in Agincourt, Goose Green and
  Beersheba; Haukila's failed runs dropped (it was "met" at 10,800 s only because a
  failed run counted as the band's upper limit); Bénouville's, Beersheba's, Lechaeum's and
  Merville's bands as T4 wrote them (the mine metric by side: 3.25-3.50 a run had passed
  falsely, British only 0.25-0.38; three of Merville's commented bands readable from a
  new gap event); a time that read 0 when nothing happened now reads no value.
  **drill-mine-lane fields the party its band's source describes** (an NCO and ten
  engineers: a scenario change, said as one): no lane -> a lane in 1,887 s, inside
  900-2,700. **Agincourt's two lost bands are the model's, not the measure's** (the
  English loss share 0.11 -> 0.26; the prisoners at the band's edge). Beersheba #16's
  missing value is the model's too (about 46 defenders stand where no rider comes).
  **`tools/panel report`**: the score per battle beside the score per band, the
  battle's outcome band first, bands with no value counted apart, and every stored panel
  in the same currency. The latest stored value of each held-out band: 13 of 31; each
  battle counted once: 0.33 over 3 battles with no fitted band, 0.30 over 5 with one,
  0.58 over 6 drills; 86 held-out bands have no stored value. **The final run re-planned
  at `3fe81b3`**: 11 packs, 29 scenarios, 120 held-out bands, about 480 CPU-minutes at
  four runs, 51 minutes on 16 cpus; Rorke's Drift at full length about 116 CPU-minutes
  (its job 46 minutes here, 87 on the worker): recommended at full length, since the cut
  reads 4 of its 7 bands. Ledger ids used twice: Lechaeum's are A1-A6 now.
- **Started 20:03: U3** the suppression law completed: a sheet on how long a man stays
  down after a burst (the law's held-out drill misses 0 of 4 on the 3 s measured for a
  passing round), behind a shield, in ranks, and under repetition; the hold by what put
  him down; a trial drill for passing rounds; Kommerscheidt traced; the battles off
  against on, with I8's rules that read the hold if they have landed. Nine agents in
  flight: D5, H1, I7, I8, K6, N4, O3, U3, X3.
- **20:47, I7 done in 2 h 33** (`a200fd0`, `aa5c213`, `8138e98`, `d074524`; docs/31
  §11; docs/42 §31; ledger I35-I39; docs/panel/i7-off-438994c.json, i7-on-17808d1.json).
  **The rate of fire set by order is built, off by default** (`I7_FIRE_RATE`): the squad
  leader orders slow or rapid from what he believes (rapid while his own men rush, while
  the element he supports closes, or against an enemy inside a stated range; at most two
  minutes; slow otherwise), the men who hear it keep to it until a new order or close
  quarters, and under a rate fire ceases when the enemy disappears. The rates are the
  manuals' (rifle 5 and 25 a minute; automatic rifle and light machine gun 40 and 120;
  medium machine gun 60 and 150); no army's own ordered rate was found for the Germans.
  Identical with the switch off (12 of 12, twice). Defenders' rounds in the first half
  hour: the hedgerow's Germans 134 -> 105 a man (22 -> 15 of 34 out), Lanzerath's
  Americans 136 -> 121 (13 -> 3 of 22 out): toward the sheet, not at it. The blank-fire
  drill: empty in 219 s -> 1,077 s against one to three hours: the hours would have to
  come from targets going to ground, which the drill does not have. The panel (1944,
  1916, 1973, Pacific; 4 runs): 30 -> 31 of 52, held-out 8 of 18 either way; Brécourt's
  US losses 9.5 -> 5.0 and Omaha's platoon 6.5 -> 3.5 come into their bands; **Singling's
  US mediums lost 2.00 -> 5.25 leaves its band** by a path not traced: so nothing is on.
  **The coordinator's reading of the supply panel (17:52) was wrong**: tank and gun
  crews never fired at half rate; what the table touched was the launcher men, whose
  load is under the 30-round threshold, so each called for ammunition at his first step
  and went for casualties' rounds after one rocket. The repair is general: the rule runs
  only for small arms carried by the man, and its thresholds are shares of his first
  load; with it the tank battles are as without the table (Singling 2.00 and 2.00).
  Doctrine switches can now be set in a pack's `[params]`. Designed, not built: the sight
  set by the fire order; the opening range from light, weapon and order.
- **Started 20:49: I9** the sight and the opening of fire at range (Beersheba's two
  findings, on I7's fire order and docs/42 §29's sourced keys): Singling traced first,
  since it decides the rate rule's default; the sight kept between shots and set by
  order; the opening range from what can be seen, the weapon and the order, with the
  1916 night raid as its first test; Beersheba, Flers and the panel off and on. Nine
  agents in flight: D5, H1, I8, I9, K6, N4, O3, U3, X3.
- **20:51, O3 done in 2 h 52** (`f691106`, `d009762`, `522561b`, `bd1da13`, `94a1c1e`,
  `63e908e`; docs/37 §10; docs/42 §30; ledger H17-H20). **Surprise is built behind three
  switches, all off**, identical with them off (16 of 16): a man's readiness (at his
  post, at rest, asleep, turning out), stated per force in the scenario with "at his
  post" the default; what wakes him (a shot, rounds at him, a blast, a comrade; a sleeper
  only by a shout or a runner, or footsteps within 1.8 m); the turn-out drawn per man
  (10-60 s from rest, 30-180 s from sleep); a man's detail read at the light on him; a
  figure inside the enemy's cone, where none of one's own is believed to be, taken for
  the enemy. The sheet: one sentry to four men, 95 % awake within 32 s of an alarm,
  clear-headed in about three minutes, the challenge at about 30 paces; no military time
  from alarm to post was found, nor a table of still men seen by night. **Measured, it
  moves almost nothing in the encounters it was built for.** Bénouville (4 runs): the
  first German shot at 3.25 s either way (10-120), the bridge held in no run; prisoners
  3.0 -> 0.75 leaves its band. Haukila (4 runs, 3,600 s): the road not taken either way.
  The causes, said exactly: **the sentries are at their posts by the record and fire at
  once at what they detect** (the record's challenged, or took the gliders for a crashed
  bomber); **the attacker's own support by fire opens at 3 s and is the alarm**. The
  Zulu-war training drill: the opening range 149 -> 549 m (320-550: miss -> met), the
  identification cap gone and the doctrine's hold the limit; Rorke's Drift (2 seeds,
  900 s): the opening range 349 -> 298 m leaves its band, the Zulu recoil 0 -> 1.00
  leaves its band: not separated from noise. Nothing switched on. Not done: the panel
  with the switches on; the vehicle switch (no build left).
- **Started 20:53: O4** why surprise still does not happen, on the sentry's side: the
  challenge (an unknown contact is not a target until known), a cue that is not yet an
  alarm, still and prone men by night from a sourced table, the vehicle switch on;
  Bénouville, Haukila and the Merville paths in three columns; the panel. The attacker's
  side (an attack by surprise holds its fire) went to I8. Nine agents in flight: D5, H1,
  I8, I9, K6, N4, O4, U3, X3.
- **20:57, the viewer republished with the gallery at `aa5c213`** (the user's word at
  19:44: before the napoleonic panel). The engine built for WebAssembly at `aa5c213`;
  121 gallery runs of 18 packs, each to its end in the engine in Node (51 minutes, four
  at a time beside the agents' builds; a first pass started at low priority was getting
  a third of a core a run and was stopped and begun again): 104 run, 16 slower than real
  time, one failed (Barrosa: an offset past 2 GiB read as negative). **In the page: 104
  simulated** (every run at 1.2 times real time or better as measured under load),
  Bénouville, the two Merville slices and five new drills among them, and Agincourt, its
  volley drills and Thyrea now simulated where they were recordings of the rules before
  today's; **15 recorded** as before. **No saved points**: the 27 of the last publish
  were copies of the old engine's memory (117 MiB) and are removed; a jump far into a
  long run waits for the simulation; they follow in a later publish if wanted. The user
  asked why a simulator in the page needs runs prepared ahead: it does not, to simulate;
  the pass gives the list its outcomes and lengths and checks each run in the engine,
  the saved points buy the jump, and only the battles slower than real time need a
  recording. Published as 16 files (engine, 14 packs, the index), 35 stale paths
  removed, 82 files in the artifact. Lechaeum and Beersheba, slower than real time in
  the engine, were recorded natively from the packs as committed (jobs 7811, 7812: 20
  and 61 MB) for a second publish.
- **20:56, X3 done in 1 h 31** (`9493ced`, `25fe772`, `237beff`, `d6f55c9`; docs/20 §15;
  ledger E10-E16). **Both faults fixed, each with a test**: a lane left by a fallen man
  passes to his party and the nearest engineer takes it up after 30 s (and a half-made
  lane no longer counts as a way through: men walked off its head into the mines); a
  unit at an engineer's task, or treating a wound, is not gathered into an Element.
  Identical where neither happens (8 of 8; Omaha and the raid at full length). **The
  sheet found no rate**: FM 5-31 (1943) gives the 4 ft path and eight prodders abreast,
  the pamphlets describe feeling for wires and prongs, and no text of 1940-45 reached
  gives a rate for prodding or for feeling, a night factor, or a share of mines missed.
  The method is data now (`probe` as it was; `feeling`: 1.2 m, 15 m² a man-hour graded
  D and queued, a mine with a visible cue found at 0.9); ways made before the start can
  be stated (`lanes`). **Merville is unchanged**: with `feeling` issued the paths take
  3.6 h (three men) and 5.5 h (two) against the band's three hours, and the quicker
  parties come under the flak post's fire; the rate would have to be 18 to 27 to meet
  the band and was not moved. The breach with the paths stated as ways and a side's own
  fields known: no band changes for the better, and British mine losses fall below the
  record (1.75 -> 0.75): drift off a way is not what put them on mines.
- **Started 21:02: E17** La Haye Sainte 1815 (docs/43 §16), a pack `1815-kgl` on the
  napoleonic one: the first test of ammunition as a rule (the record's end is the
  garrison's cartridges), of a walled farm with openings, and of the pack schema as D5
  leaves it; cut for cost before any long run. Nine agents in flight: D5, E17, H1, I8,
  I9, K6, N4, O4, U3.
- **21:03, N4 done in 2 h 19** (`9a70316`, `46c5637`, `f506570`; docs/41 §14; docs/42
  §33; ledger N32-N34). **One cause for a formed body breaking too soon, from the
  nerve's terms traced on three battles**: stress is a dose with no rate in it, a steady
  shower of missiles takes nothing off, and at the rout gate in close order no trigger
  is needed, so a body breaks on the dose Maida's volleys set, whatever delivers it. At
  Maida 57 % of a first breaker's stress is friends seen to fall (0.65 falls a second
  near him); at Lechaeum 37 % (0.17 a second: real falls, checked against the replay);
  at Agincourt 11 %, and 40 % is the enemy at his face: a different fault, the balance
  of the close fight. **The sheet**: no source gives a share of loss at which a body
  breaks under missiles it cannot answer, and no case breaks within minutes from
  missiles alone (Lechaeum 17-25 % over 3-5 h; Sphacteria a quarter over most of a day;
  the 27th at Waterloo 64-68 % in two hours, not broken); the trigger the texts name is
  a threat that can close ("seeing the Athenian hoplites also coming against them").
  **Three rules behind switches. On in the classical pack (390bc and 1415 inherit):
  the close-order drive counts only when something can close with the man** (an enemy on
  foot within 30 m, horsemen, being rushed, friends fleeing): Lechaeum's mora breaks in
  1 of 8 runs where it broke in 8 of 8 at 157 s, and loses about 100 killed an hour (the
  record's 50-250); its break band now misses, because the slice has no Athenian
  hoplites, whom the record names as the cause: it was met before for the wrong cause
  (readable bands 4 -> 2 of 8); the ridge identical, Agincourt unmoved. **On in the
  napoleonic pack (1863 and 1879 inherit): a man in the ranks perceives the men of his
  body falling round him whatever the din** (G5's finding built): Maida 5 -> 7 of 8, no
  band lost on Quatre Bras, the square drill, Little Round Top or Rorke's Drift. No
  Maida-fitted constant moved: the rule makes its fitted condition true again. Off: the
  hold only while fighting (gains nothing). The first rule cannot come on in the
  napoleonic pack (Little Round Top loses a band; with the second Maida falls to 3 of
  8): "can close" is a distance and should be the enemy's ability to charge. The ridges'
  clock is 900 s (G5's change).
- **21:04, the viewer's second publish**: Lechaeum and Beersheba as recordings (4 and 15
  MiB compressed), the index (121 entries: 104 simulated, 17 recorded), and the worker
  with an address past 2 GiB read as unsigned (Barrosa's failure). Checked before it in
  a headless browser on a copy laid out as the artifact: the new night drill, simulated
  in the page by the new engine, opened and shown at 5:00 (33 s to load here). 84 files.
- **Started 21:04: N5** the close fight and what can close: Agincourt's commit and cause
  (0 of 11, the English broken by the enemy at their faces; two bands lost on 12-13
  December), the rule its trace points at (the drive that makes a press is the first
  candidate), "can close" as the ability to charge so that the napoleonic pack can take
  it, the sally (Lechaeum's four unreadable bands). Nine agents in flight: D5, E17, H1,
  I8, I9, K6, N5, O4, U3.
- **21:21, U3 done in 1 h 19** (`e53f54b`, `0a0812c`; docs/50 §7; docs/42 §19.6; ledger
  P4 corrected, P11-P14). **U2's "a shell holds several times longer" is withdrawn**:
  the 3 s hold of the law was itself measured after single shell bursts (Mueller &
  Pietsch 1978: means 3.17, 2.94 and 4.41 s for 81, 105 and 155 mm; 894 trials), not
  after passing rounds; no source scales it with the shell, none measures time down
  after a passing round, and the 1975 Ad Hoc Group wrote "no data ... on the duration
  of suppression". Not found: any number for a gun shield, overhead cover, men in
  ranks, habituation. Landed off: a burst's hold drawn from the measured distribution
  (`SUPP_HOLD_DRAW`), a towed gun's shield as the trials' parapet (`SUPP_SHIELD`, D), a
  note in the record per man put down, and a drill of passing rounds with bands written
  before its first run (4 of 5; the .50 at 100 m is the law's own residual, not tuned).
  The held-out volume drill: still 0 of 4. **Kommerscheidt traced: the scenario has no
  towed guns; its held-out range band was met with the law off through an artefact of
  the old rule** (a buttoned-up tank crew pinned 4.5 s by a near miss, so the American
  shot first), and at today's HEAD it misses with the law off too (274.45 against
  183-274). Six battles off, on and with both additions (4 seeds): three fitted bands
  go from ok to MISS with the law on, none the other way; no held-out band changes.
  The law stays off in every pack until doctrine reads the hold (I8's; sent to I8).
- **21:22, K6 done in 3 h 10** (`a4d2dbd`, `180f962`; docs/11 §2.6-§2.7, §7; docs/36
  §13; ledger K10-K12). **Built, each absent by default and identical where a file does
  not use it** (14 of 15 built-in fingerprints, the fifteenth its own drill; six
  directory packs): a force or vehicle that arrives at a time or on a cue (`arrive_s`,
  `arrive_on`, `[[cue]]`), an order given on a cue (`on_cue`), water deeper than 1.5 m
  (C) that refuses a man and a hull, bridges, `via` on orders (the reader only is
  tested). The lines that let sight and a round pass a wall through a loophole, and a
  roof stop sight from above, are in. **A loophole changes nothing yet: the riflemen go
  prone at once under `defend`, their eyes below every sill, and nobody looks through
  it**: the man's part is missing (to K7). Seven 1944 drills whose file's tail began
  off the map moved 5-25 m in (no band changed); la-fiere, Goose Green and
  drill-mine-lane left to owners (to E18). Lines for builders: Bénouville's canal as
  water with a bridge and its tanks as arrivals; Callias's hoplites at Lechaeum on a
  cue; Agincourt's side walls are 3 m of earth, which a man climbs (to N5: inside its
  bisect range). Not built: the sea as a way off the field, the trench against a horse
  (design; to H1), a shut door, digging in. The replay export draws a waiting unit at
  the map's corner (to K7). K6 broke the one-build-waiting rule several times by
  mistake and cancelled the extra jobs.
- **Started 21:25: K7** the man at an opening (the posture and place that put his eye
  and weapon in a loophole, a window or over a parapet: one rule for every era, off by
  default; Hougoumont, Rorke's Drift, Merville and La Haye Sainte as its measure), the
  export of a waiting unit, the bridge drill (a squad files over at 4 of 12 by 1,500
  s), `via` run in a drill. **E18** the encounters restated with the kit, each against
  its frozen bands and in scratch copies until landed as one commit: Bénouville (the
  canal as water, the bridge, the tanks at their hour), a new longer Lechaeum slice
  with Callias's hoplites on a cue (the test of N4's rule; bands before its first
  run), the three slips of placing. Nine agents in flight: D5, E17, E18, H1, I8, I9,
  K7, N5, O4.
- **21:31, D5 done in 2 h 58** (`ed4fcae`, `209c256`, `7d87c48`; docs/06 §3.15 with a
  nine-step checklist for a new pack; ledger F5-F10). **One value in one place across
  packs**: an entry, or a table inside a doctrine, may say `like = "<pack>:<entry>"` and
  write only what differs (every other key comes with its unit, grade, source and
  `fit_on`; expanded in the loader, so no reader knows); a cartridge is stated once and
  named by its weapons (the .303 was stated five times); general defaults for what no
  source distinguishes between armies now cover the horse's physiology (8 keys), the
  cavalry drill (11) and the words of command; a doctrine with a cavalry table alone
  gets the close-order controller (Beersheba's 25 unread keys removed); a load per
  army. **Numbers a pack states, all 18 packs: 5,142 -> 4,919; restated 44 -> 30;
  unsourced 403 -> 341; alike between packs 500 -> 328.** Beersheba's pack 110 -> 19
  numbers of its own (its builder's estimate was 25); 1863 210 -> 173; Lechaeum's 16
  restated -> 0 (E14's finding). **No value changed**: fingerprints identical on 24
  scenarios of the 8 built-in packs and on 12 scenarios of the directory packs;
  `check-pack --dump` before and after equal on every value of all 18. Listed, kept:
  ten numbers that should be one and have two sources. **A fault of D5's own**: a
  script emptied docs/06 and with it three uncommitted hunks of another session (10
  lines added, 3 removed); the coordinator found them in a transcript of 15:00 and put
  them back, uncommitted as they were.
- **Started 21:34: T6** the readiness of HEAD for the final run: the tests of HEAD
  whole (a dozen agents committed from private indexes today; nobody has built the
  combination since about 18:00), every pack checked from the commit, every held-out
  band added today read once, the final run's plan rewritten with tonight's costs and
  pools, the working tree's hunks by owner. A second pass at about 00:45. Nine agents
  in flight: E17, E18, H1, I8, I9, K7, N5, O4, T6.
- **21:53, I8 done in 3 h 32** (`5694c1d`; docs/31 §12; docs/42 §32; ledger I40-I44;
  docs/panel/i8-off-766b20b.json, i8-on-e3aa2c9.json). **Five rules for carrying an
  attack through, all off; none is switched on, because neither the panel nor the
  held-out battles support any.** The sheet: a platoon that is held waits "for the
  first change in the situation" and the company commits its reserve on a flank (FM
  7-10, FM 7-20, A); no source gives a waiting time, a number of attempts or a charge
  range. The rules: the attack renewed after a hold once the front has been quiet 120 s
  (D), the immediate assault inside 91 m (the night attack's 100 yd, C), the squad that
  deploys into line at the end of its move, I5's plan passing repaired, a bound whose
  straight line cannot be walked. **Three traces**: (a) Darwin Hill worse with the plan
  rule was a defect (an Argentine messenger who takes over inherits the defence's plan
  and with it the attack's hold), repaired; (b) at Brécourt the post rule never fires
  (the logs are identical line for line: the attack breaks before anyone enters a
  post), and the "2.00 -> 0.75" of docs/31 §10.4 was the column with every rule off;
  (c) **at Bénouville the sections rush in place for ten minutes**: half-squads
  alternate "my half rushes" and "covering" every 4 s within 10 m, nerve steady, their
  objective across the canal: a fault of movement that no decision reaches (to I10).
  Measured, 4 seeds: Darwin Hill 1 -> 2 of 12 with the renewal at the cost of seven more
  of A Company (36.8 -> 43.5 against 12-24), the hill never taken; Bénouville 2 of 12
  either way (British K+W 48.5 against 3-12, the bridge at 1,809 s against 300-900),
  with O3's readiness on 2 -> 1 of 15 (the sentries still fire at 3 s); Merville 2 of 6
  either way; drill-wire-cutters' share through the wire 0.71 -> 0.98 (met) with the
  deploying squad. The panel with the three repairs on: 30 of 52 either way (held out
  8 -> 9 of 18): the wire drill gained, Singling's mediums lost (2.00 -> 2.25, the band
  I7's switch also moved). No rule of I8's reads the suppression hold: U3's column was
  not run, and the law stays off. Not built: an assault order that says how it is made
  (at once and silent until discovered), orders that take time, renewal from a new
  direction.
- **Started 21:58: I10** the rush that does not move (Bénouville's sections; K6's
  bridge drill, taken from K7), which of I8's three repairs moved Singling and what
  each one's default should be, Bénouville with the repair on HEAD's file and on
  E18's, the design of the assault order made by surprise that reads the time a
  defender is down. Nine agents in flight: E17, E18, H1, I9, I10, K7, N5, O4, T6.
- **22:15, the user's word: an agent was stalled and is stopped** (I8: its report was in
  and logged at 21:53; what still showed was a call of its own that the coordinator's
  forwarded message had moved to the background). The user cleared the session's
  standing goal at the same time; the run goes on to its end as planned unless the user
  says otherwise. **The queue, looked at then: 63 jobs waiting, 40 of them asking for 4
  cpus, the oldest 52 minutes.** The cause is in tools/rbq's admission: a job of 4 cpus
  goes to a worker only when 4 slots are free on one host at once, a job blocked too
  long stops backfilling on this machine but not on the remote workers, and 1-cpu jobs keep
  filling them, so every 4-cpu job is in effect served one at a time by the
  local queue. Not repaired now (it needs the daemon restarted under nine agents'
  jobs): H1, I9, E17, K7, I10 and O4 were told to cancel their waiting 4-cpu jobs and
  submit them again at 1 cpu, a seed or a scenario a job. To repair before the final
  run, when the queue is empty: a remote-eligible job blocked past the backfill time
  reserves the remote workers too.
- **22:28, N5 done in 1 h 24** (`0ce4fe6`, `245311c`, `a49698b`; docs/41 §15; ledger
  N35-N37). **No default changed; three rules built, each off unless its key is given,
  none earned a default.** **Agincourt's two lost bands are found: commit `f7398c7`,
  the 1415 pack's own change of the archers' rank interval from 0.9 to 2.0 m** (bisected
  by fingerprint with each commit's packs, one build; 2 of 11 at its parent, 0 of 11 at
  it). The cause, from the trace: since then the archers' rear ranks shoot through
  their own front rank (16 English hits on English men, 12-13 English down before
  contact: the arc rule of docs/49 §3 does not make an arrow clear the man in front),
  and with ranks 2.0 m apart nobody stands within the 1.5 m the hold in contact reaches,
  so the hold never applies (8 of the first 12 to break have no friend behind); the
  French at their faces are fresh at 0.4-1.4 men a square metre, so no press forms, and
  400 French within 30 m of 120 English put the fear of contact at its cap. K6's walls
  are not it (nobody leaves the lane; the wall commit is later). The rules: the drive
  that makes a press (N2's design: an assault at its objective keeps stepping while an
  enemy stands within 3 m of its front): Agincourt 0 -> 1 of 11 but English losses 0.26
  -> 0.37 (it carries the French through a line that gives way), the ridges break in 3
  of 8 runs where they broke in 8 of 8; "can close" as a formed body within 100 m not
  moving away: gains no band over the ranks-felt rule in the napoleonic pack and loses
  Quatre Bras's prisoners, and in the classical pack reads the peltasts' formed support
  as able to charge; the sally: the mora breaks in 7 of 8 runs with it (untraced), the
  chase reaches 28 m against 40-300. Left, in order: an arrow must clear the man in
  front (the missiles' owner); the hold's reach as the drill's own rank interval; what
  the fear of contact counts; the sally's faults.
- **22:30, the slot left empty: eight agents in flight** (E17, E18, H1, I9, I10, K7, O4,
  T6). No building agent started after 22:30 can land before the final run; the queue
  holds 160 one-core jobs of the agents already at work; and the user cleared the
  standing goal at 22:15. N5's two small general faults (the arrow over the man in
  front; the hold's reach) open the next plan.
- **22:33, O4 done in 2 h 37** (`bec76b6`, `921d971`; docs/37 §11; docs/42 §30.3-§30.5;
  ledger H21-H25). **Why surprise did not happen, the sentry's side: four rules behind
  switches, all off, and `VEHICLE_LOST_IN_OBSCURANT` on by default** (G5's measure;
  the seven scenarios with smoke, dust or the storm change fingerprint). **The sheet
  found the numbers for men seen by night, grade A** (Japanese Infantry School tables,
  full moon, one soldier: standing 115-190 m, kneeling 69-128, prone 41-79; Taylor
  1960: identification at about 28 m with no moon, 85 m under a full one) and the
  sentry's rule (FM 21-100: halt them and call your commander; no challenge needed if
  certain; a sentry who hears a sound "waits for a repetition" a minute or two); no
  time from alarm to a manned post anywhere. The rules: the challenge (a man at a post
  before the fight does not fire at a figure of unknown side: he watches it, within 27
  m calls once and fires 5 s later if it is still there); the front names the enemy by
  night only once a man is in the fight; a cue a man at rest cannot place rouses him
  and only its repetition is the alarm; the night's edge of sight scaled by the figure
  shown (prone 0.45: within 10 % of the table). **Bénouville, 4 runs: the first German
  shot 3.25 -> 24.6 s (band 10-120: met), 25 Platoon reaches its objective after losing
  its officer 0 -> 1.00 (met), 2 -> 3 of 16**; British killed 37 -> 25 against 0-3; the
  bridge held in no run. Merville's prodders are no longer shot at at 12,009 s. Haukila
  and the surprise drill do not move: there the attacker fires first (the drill's
  sentries hold their fire; the Finnish leader sees them standing at 130 m and the
  squad opens). The panel with every surprise switch on: 27 -> 29 of 46 (held out 9 ->
  10 of 18: La Fière's first round 113 -> 42 m and Omaha's platoon losses into their
  bands), Kommerscheidt's range 277 -> 39 m and Singling's mediums 3.25 -> 5.25 moving
  away, both from O3's light and front rules by day. Off: the posture edge too, because
  raid-1916's "back out" falls 0.70 -> 0.40 over 20 seeds with it, untraced. Asked of
  the attack's owner: a surprise attack that holds its fire until discovered (to I10's
  design). Seven agents in flight: E17, E18, H1, I9, I10, K7, T6.
- **22:37, T6's first pass done in 1 h 03** (`b6f2187`, `d9c447d`: docs/38 §17).
  **HEAD is ready for the final run: no test fails** (394 passed at `1fa8890`, 395 at
  `2e64367` after I8's and I9's code; nothing needed repair), **all 19 packs load from
  the commit** (8 built in, 10 directory packs, 1815-kgl; four warnings of men placed
  off the map, K6's list), pack-lint clean, **and no held-out band misreads**: the six
  new ones (La Haye Sainte 2, lechaeum-hill 4) read a number; every "no value" in
  recent runs is an event the model does not produce (the platoons and the PIAT at
  Bénouville, the road time at Haukila, the path time and the garrison overcome at
  Merville, the outer line at Rorke's Drift, the times to the break at Lechaeum and
  Agincourt, Beersheba's #16). **The plan of the final run is docs/38 §17.3**: 30
  scenarios, 126 held-out bands, about 457 CPU-minutes at 4 runs (420-560), the
  largest Lechaeum's two slices (73 and 52-128), Quatre Bras 54 and 45, La Haye
  Sainte 54; 45-60 minutes on the clock with the build and the 1944 whole-pack job,
  on an empty queue. Stale in tonight's interim tables: every stored held-out value
  predates one of today's changes, and `report --latest` takes I8's switched-on panel
  as the latest value of 18 bands. The working tree's hunks by owner are in its
  report; two orphans with no effect (a swap of two match arms in core/control.rs;
  O4's switch lines removed and added again in util.rs).
- **22:38, two repairs by the coordinator.** The working tree's docs/28 had lost I8's
  committed rows I40-I44 (T6's warning: a commit of the whole file would have deleted
  them): put back in the working tree. **tools/rbq (`4347176`): a remote-eligible job
  blocked past the backfill time reserves the remote workers too**; the daemon takes it when
  it next starts (it exits after five idle minutes), so before the final run. Six
  agents in flight: E17, E18, H1, I9, I10, K7; T6's second pass at about 00:45.
- **23:08, I9 done in 3 h 07** (`1fa8890`, `2e64367`, `dcd8d3a`, `40d84cd`, `d2aa769`,
  `88549b1`; docs/31 §13; ledger I45-I50; docs/panel/i9-on-c2a4708.json). **Nothing
  switched on: the sight kept set (`I9_SIGHT`) and the opening range by light and order
  (`I9_OPEN_RANGE`) landed off, I7's rate stays off.** **Singling traced: the first
  difference under the rate rule is a message, not a shot**: the German leaders' two
  rate orders take ids from the one global message counter, every later message is
  renumbered and every later reception drawn again; the American "Forward" then
  reaches a squad at 1:25 instead of 1:34 and the tanks breach the hedges earlier.
  **The fitted band (0-2 mediums lost) misses with the rule off too: 3.12 on 8 seeds,
  3.83 on 24; I7's 2.00 on 4 seeds was a lucky draw.** The rule still adds about 1.5
  mediums on the same 8 seeds, cause not found; the extra tanks fall to German armour
  and launchers, not to riflemen kept slow. Two faults of the rate repaired (it stayed
  in force through the assault; rapid and slow were called by turns every 15 s). The
  sight: a setting held on the weapon, ordered by the leader beyond the individual
  range (549 m British, 400 m German, 1909 regulations), set again only on an order or
  seldom by the man. **Beersheba, held out, 8 seeds: the first rifle fire 384 -> 1,149 m
  (band 800-2,000: met); sights left high on shots within 400 m 0.00 -> 0.13, 0.26
  with the fast-closer fix (band 0.5-1); the Light Horse's losses do not move** (141
  -> 144 against 52-85): the sight is not what kills them. The walk against the
  gallop does not answer whether speed saves men (the walking regiment never comes
  within 400 m). Flers loses a held-out band with the opening range on (the bombers
  hit 14.5 -> 18.5 against 0-15). The panel with all three on: even on the rules' own
  count. A fault of I9's own: its ledger commit dropped five rows of N5's and K7's
  from a stale copy, put back in its next commit; the coordinator checked all 368 row
  ids ever committed since 11 December: all present. For the next plan: message ids
  from one global counter make any added order reshuffle every later draw, so a rule
  that adds a message cannot be told from noise on four seeds: ids by sender. Five
  agents in flight: E17, E18, H1, I10, K7.
- **23:15, E18 done in 1 h 50** (`c1f99b0`, `d451d41`, `fef9f49`; docs/51 §6.1; docs/54
  §11). **Bénouville restated with the kit and NOT landed**: the canal as 3.0 m of
  water with a 6 m bridge in place of the trough and 13 walls, the late loads, 17
  Platoon and the three tanks as arrivals (149 lines removed, 39 added: the kit lets a
  file say less). Four seeds before and after: 2 of 12 either way; the west end held in
  1 seed of 4 before and in none after; British killed and wounded 48.5 -> 76.8. In the
  traced seed no British man reaches the west bank in either file (the furthest to the
  middle of the deck): the movement fault (I10), not the ground; HEAD keeps the frozen
  file. **A waiting vehicle makes a run 25 times dearer while it waits** (simulated
  seconds a wall second, first 600 s: frozen 33, water and bridge 20, men's arrivals
  34, the tanks' arrivals 1.3): to K7. **lechaeum-hill, the new slice (held out, wip;
  bands frozen before its first run): the mora's last 400 m to the hill and Callias's
  600 hoplites arriving on a cue. 2 of 4, both met trivially: the mora does not break
  (0 of 4; the record 0.7-1.0, A).** The cause: Callias's line orders the retreat the
  second it arrives, because its culmination counts 83 Spartans within 180 m, most of
  them men already broken away from the mora, as an enemy on its flank; it stands 150 m
  off, nothing closes with the mora, and under N4's rule the mora stands. The flank
  test should count only an enemy who can close, as the break now does (stream N). The
  three slips of placing landed (la-fiere, drill-mine-lane, Goose Green): no band in
  or out. Four agents in flight: E17, H1, I10, K7.
- **23:19, local work suspended.** At 23:22 we enabled `tools/rbq local off` (new, `864a0e5`: a flag the daemon reads
  each pass: nothing new starts on this machine; simulation jobs go to the remote workers only;
  builds, tests and jobs that cannot go to a worker are held and reserve nothing; the
  state shows in `rbq status`), the daemon restarted to take it and the reservation
  repair of `4347176` (it adopted its ten running jobs; one test that failed just after
  was a compile error of a candidate, not the restart), H1's drill job on a local core
  cancelled (to be run again on a worker), K7's 44-minute La Haye Sainte run left its
  last minute. Local work stopped at 23:22. The four agents were told: measure
  with the binaries they have, no builds or tests, land code only if it was built and
  tested before 23:19, the rest stays in candidate refs. What it holds back: any new
  build (so the final run takes the newest commit whose crates and data have a binary:
  `71847c4` has one and equals HEAD in both at 23:22) and the gallery's measuring pass
  (Node, on this machine: the published gallery stays at `aa5c213`). Seen on the
  machine then: two Lean processes of another project of the user's, twelve hours old,
  holding a third of the memory, with 3.8 GB in swap an hour before.
- **23:25, E17 done in 2 h 23** (`583ff4b`, `e76003b`, `6adee65`, `767a941`, `d5dc4ef`,
  `6c32766`, `ba745bb`; docs/58; ledger §8r E17-E21). **La Haye Sainte, held out, the
  first assault as a 360 s slice (the dossier's five hours would cost about 16
  CPU-hours a seed: 1,608 men at 2-3 CPU-seconds a simulated second); bands frozen
  before any full run.** **The pack states 16 numbers and takes 849 from the napoleonic
  one** (an army and doctrine of its own, four bodies by Baring's posting, the Baker
  rifle already in the base; nothing of the French stated). Ammunition as a rule is
  on for the KGL (60 rounds a man, D, an analogue; no resupply, the record's input):
  in 360 s it cannot act (a man fires at most 8 of his 61 rounds). **Two bands of 14
  read: the orchard abandoned during the first assault 0.25 (1 of 4; the record
  0.7-1.0, A): missed; the buildings held 8 of 8: met trivially (no Frenchman nears
  them in 360 s).** The cause from the trace: the French skirmish chains halt 58 m
  from the hedge and hit the three orchard companies 255 times for 23 hits back; the
  riflemen stand two deep in close order behind the hedge, fire 1.2 rounds a man under
  volley control and 25,000 "friend in the line of fire" refusals a run, and are shot
  or taken where they stand instead of falling back on the barn: a light battalion
  has no defending open order in the drill it takes from the base (the next plan).
  The loopholes are stated as the record gives them and nobody at a wall fires or is
  hit in the slice: ready for K7's switch on a longer one. What the farm needed and no
  file can say: a gate that is shut and can be broken, roofs men climb, fire in a
  building, a firing step inside, a request for ammunition carried back, rounds left
  a man as a metric. Two faults found: a one-company body with no staff passes
  check-pack and panics at the build; a skirmish screen is built 80 m ahead of its
  column unseen by check-pack. Cost about 20 one-core minutes a seed. No replay made
  (held by the server's rest). Three agents in flight: H1, I10, K7.
- **23:26, H1 done in 3 h 34** (`c622e76`, `364e581`, `e0b09f4`, `b8d11c0` reverted by
  `3581ba9`, `258c894`; docs/22 §10; ledger H26-H30; candidate `refs/h1/cand7`, built,
  its tests not run before the server's rest, so not on main). **Mounted troops: three
  rules behind switches, all off, none supported.** The sheet: a trooper conforms to
  his guide's gait and direction (Cavalry Drill Regulations 1916 par. 323), the trot
  to 250 yd and the charge at 80 or 50 yd, one man in four holds the horses, fire in
  3-4 s of dismounting (Parker 1916), a jump schooled to 8 ft broad and 3 ft high; not
  sourced: a trumpet's range, a rate of falls, a horse's fording depth. **The cost of
  pace needs no correction**: the Waler at 6.7 m/s under 135 kg runs at 0.63 of its
  aerobic limit, below critical power, in agreement with the physiology's own
  sources; Beersheba's speed is the pack's gallop. The rules: leading by sight
  (`CAV_CONFORM`: the line drill's "ridden down" 0.54 -> 0.03 as landed, repaired in
  the candidate to 0.53; Quatre Bras's held-out prisoners 0.01 -> 0.14 and 0.33: lost
  either way, cause not found); dismounted action (`CAV_DISMOUNT` with a table in the
  pack: the word at a stated range, No. 3 of each four holds and leads the horses
  back, the rest fight under the foot doctrine and mount again; at Beersheba on a
  stated copy the garrison's break is lost, 1.00 -> 0.25: the riders get off 20 m
  short instead of riding over first); the jump (`CAV_JUMP`: a cut up to 2.4 m broad
  under a 0.9 m parapet at the canter or faster, a fall at 0.01, D: no band gained,
  Light Horse killed 55 -> 66). Beersheba off, 8 seeds: 5 of 16. Deep water refuses a
  horse as it does a man (read in the code, not run). About 400 CPU-minutes against
  200 allowed, most of it lost to the queue's stall. Two agents in flight: I10, K7.
- **23:27, I10 done in 1 h 29** (`5b35efd`, `dd7392b`, `86f08f8`; docs/31 §14; ledger
  I51; the code's tests ran in the minute before the server's rest and passed).
  **Why Bénouville's sections rush in place: a rush does not carry.** A bound lasts 4 s
  and getting up from prone takes 1.5 s times the man's agility: in the seconds a man
  is rushing he averages 0.78 m/s, 39 % of them spent getting up, and each rush covers
  3-5 m of its 18: **this is every fire and movement in the model, not this battle.**
  Besides: the frozen file draws the canal's 66 m of water as ground of going 0.05 and
  the lane of attack runs into it (five of twelve men wading by 600 s), nothing routes
  round slow ground (the route graph knows walls only), and reactions to fire take 23 %
  of the men's time. It is not the stop-short rule K7 found, which holds only one
  bound there. Landed off: `I10_WALL_PLACE` (the "at the wall" rule no longer applies
  to a wall no man can climb: deep water's edge, a building, stone over 2.2 m; he goes
  round by the bridge, gap or door): six men rushing to points beyond such a line, 0
  of 6 arrive off and 6 of 6 on; brecourt-real's fingerprint moves with it (its houses)
  and no band of it changes. The bridge drill: 5 of 12 across off, 5-6 on: the file's
  places behind the leader fall in the water (untested reading). **I8's three repairs
  each alone: the plan repair is what moves Singling (off); the deploying squad gains
  the wire drill and worsens nothing (a candidate to be on); the bound's route is
  neutral.** Bénouville, frozen file, 4 seeds: 2 of 12 off, 2 with the repair, 3 with
  I8's rush and route, **5 with O4's sentries as well** (the first German shot at 19 s,
  both platoons reach their objectives; the bridge held in no run, British killed and
  wounded 43-59 against 3-12). On E18's restated file nobody stops short any more:
  five men reach the deck by 363 s and are hit or pinned there by the west bank's
  machine gun: the fight is lost on the deck. The restated file's cost: every man whose
  line meets a wall replans every 2 s over about 300 route nodes. Designed, not built
  (docs/31 §14.6): an assault's manner (deliberate, immediate, by surprise: fire held
  until discovered). First for the next plan: a rush as a distance to the next fire
  position, so that it carries. One agent in flight: K7.
- **23:28, the queue's daemon was itself half a core of the server**: it read all 6,000
  kept job directories every 0.3 s; it now reads a finished one once (`tools/rbq`,
  restarted, no job running then): 1.5 % after.
- **23:28, K7 done in 2 h 03** (`21afc32`, `71847c4`, `69436bb`, `b7ccdb7`, `df693f3`;
  docs/36 §14; docs/11 §2.7, §7; ledger K13-K14; not landed for want of a build:
  `refs/rb-agents/K7/held-platform`). **The man at an opening, behind `WALL_POSTURE`,
  off in every pack**: a man given a place to defend at a wall takes the lowest posture
  whose eye clears its top by 0.1 m (D; "breast height" 1.30-1.37 m in Mahan 1836 as a
  check), or a loophole within 1 m whose sill and top hold a posture's eye, and stands
  to fire only with a wall between him and his target; which posture fits is geometry.
  **The drill shows it** (expectation written first: the first shot at 11 s and 167 m
  where it was at 406 s and 31 m; 8 Germans out of action where none was hit), **and
  no measured battle moves**: Hougoumont's wall, Rorke's Drift, Merville's breach and La
  Haye Sainte are identical on and off, because their defenders are formed bodies and
  the rule does not reach close order (a first version that made men stand in a trench
  changed Merville and was confined to a wall). To come on only once a battle with men
  in loose order at a wall is measured. Not behind the switch: on maps that state
  loopholes a blocked sight line is tried again at the target's eye height (La Haye
  Sainte's seed 1 moves by it). Built and tested: a waiting man is left out of the
  replay (the viewer's JavaScript changed: to republish); cues met by a first shot
  into a circle and by a breach; `via` repaired (legs changed on the line across the
  incoming leg) and run in a drill (14.9 and 18.7 m from its two points; the file
  behind still cuts the corner). **The waiting vehicle's cost found**: every man due
  to perceive traces a sight line to each held hull 50 km off the map (43.5 s of 47.9
  in the vehicle senses); the repair is written, never built, in the candidate ref.
  **No agent is in flight.** T6's second pass (the tests of the final commit) waits
  with every build and test on the user's word of 23:19.

**The plan for the remaining hours** (the log below says what happened):

| Hours of the run | Clock, UTC | What |
|---|---|---|
| 9:50-13:30 | 14:57-18:30 | the nine successors |
| 13:30-17:30 | 18:30-22:30 | new encounters from the dossiers of docs/43, each data first and held out (Lechaeum 390 BC: javelin men against a column of spearmen; Beersheba 1917: a mounted charge on trenches; Ostend 1602: matchlock and pike at a breach; La Haye Sainte and Ortona when ammunition and openings have landed); G5, the generalisation pass: every rule that landed switched off, tried on every pack with the panel; second rounds where a successor's report asks |
| 17:30-21:30 | 22:30-02:30 | the gaps the new encounters and Haukila showed, as general mechanisms; D5 pack defaults from D4's table; the kit from what the builders needed |
| 21:30-24:00 | 02:30-05:10 | integration: the held-out panel of every pack at the final commit (`tools/panel heldout --runs 4 --force`, about 650 CPU-minutes, most of it on the remote workers), the gallery measured and published again, docs/28's count of queued and suspect rows, the next plan |

Not in the plan until the user decides: indirect fire called by an observer and Long Tan (F1),
the armour gunnery work (A4, its candidate under `refs/rb-agents/A4/`), and Outpost Snipe 1942
(guns against tanks, next to A4's subject).

## 11. Where the run stood when its agents ended (13 December, 23:30 UTC), and the next plan

### 11.1 How it ended

Every agent had reported by 23:28. Local builds and tests were on hold from
23:19, so measurements used existing binaries. Thirty-two agents ran in the resumed stretch (14:57-23:28).
What was planned for 02:30-05:10 (the final held-out run, the gallery measured and published
again) had not been run when this was written: §11.3.

### 11.2 What HEAD does that it did not on the morning of 13 December

On by default, each measured (its entry in §10 says on what):

| Rule or change | Where | Agent |
|---|---|---|
| a stated wall blocks movement (what a man climbs is decided by material and height) | every pack; Little Round Top excepted with its reason | K5 |
| bodies underfoot, the hold in contact | classical (390bc and 1415 inherit) | N3 |
| the close-order drive counts only what can close with the man | classical | N4 |
| a man in the ranks perceives his body's falls whatever the din | napoleonic (1863, 1879, 1815-kgl inherit) | N4 |
| a vehicle is lost from sight in smoke or dust | every pack | O4 (G5's measure) |
| a lane is its party's and is taken up; a unit at a task stays at the man level | every pack | X3 |
| one value in one place across packs (`like`, cartridges, general defaults) | the loader; 5,142 -> 4,919 stated numbers | D5 |
| arrivals and cues, water that refuses, bridges, `via`, loopholes read by sight and fire | the scenario reader | K6, K7 |
| readings of bands corrected (45), the score per battle, the final run's plan | tools/panel, docs/38 §15-§17 | T4, T5, T6 |

Landed off, with what each needs before it can come on:

| Switch | What it showed | Needs |
|---|---|---|
| `I8_DEPLOY` | the wire drill's band gained, nothing worse (4 seeds) | the whole panel at 8 seeds: the first candidate |
| `I8_BOUND_ROUTE`, `I10_WALL_PLACE` | men go round a wall no man can climb | a map whose water refuses men; brecourt-real re-read |
| `IDENT_CHALLENGE`, `IDENT_FRONT_NIGHT`, `READINESS_ROUSE` with `READINESS`, `IDENT_BY_LIGHT` | Bénouville 2 -> 5 of 12 with I8's rush and route | the panel with these alone; the attack that holds its fire |
| `NIGHT_EDGE_POSTURE` | within 10 % of the measured table | the raid's lost band traced |
| `SUPP_LAW` (+ `SUPP_HOLD_DRAW`, `SUPP_SHIELD`) | fits the trials; three fitted bands lost in battles | an attack that uses the seconds a defender is down |
| `I7_FIRE_RATE`, `I9_OPEN_RANGE` | level on the panel; Flers loses a held-out band | message ids by sender, then eight seeds |
| `I9_SIGHT` | Beersheba's first rifle fire into its band | the leader's correction from the fall of shot |
| `WALL_POSTURE` | the drill; no formed body moves | a battle with loose-order men at a wall |
| `I8_RENEW`, `I8_RUSH`, `I8_PLAN_HEARD` | Darwin Hill +1 band at seven more men; Singling's mediums | renewal from a new direction; the rush that carries |
| `CAV_CONFORM`, `CAV_DISMOUNT`, `CAV_JUMP` | each loses or gains no band | `refs/h1/cand7` tested; the dismount word on contact |
| the drive (`drive_m`), `CO_CLOSE_CHARGE`, the sally, `CO_HOLD_FIGHTING`, `CONTACT_SCREEN` | none supported | §11.4 items 3-4 |
| `feeling`, `own_fields_known` | Merville unchanged | a sourced rate (none found) |

The ledger (docs/28): 374 rows, 93 general, 144 sourced, 93 queued, 44 suspect: 137 of 374
queued or suspect (95 of 310 at G5's pass of the afternoon, 77 of 205 before the run): the
share rose because rules landed off are queued by rule, not because fitted numbers grew.

No held-out score was stored for most of these bands before the final run (§11.5): 94 of the
126 had never been measured into a panel file.

### 11.3 What waits on the user's word

1. **The final held-out run, on the remote workers only**: run at the user's word of 23:34, at
   `71847c4` (§11.5).
2. **Every build and test** (they run on this machine only): the tests of the final commit
   (the last whole run: 395 passed at `2e64367`; later code was tested by crate by its
   authors); `refs/rb-agents/K7/held-platform` (a waiting vehicle costs 25 times; written,
   never built); `refs/h1/cand7` (built, not tested).
3. **The gallery measured again and the viewer published again**: the measuring pass is
   Node on this machine (about 50 minutes of four cores); K7's change to the viewer's
   JavaScript (a waiting man is not drawn) needs one browser check. The published gallery
   is the one of 21:04 (`aa5c213`); La Haye Sainte and lechaeum-hill have no replay.
4. As before: observer-called indirect fire and Long Tan (F1), the armour work (A4),
   Outpost Snipe; Node on the remote workers; the films; replays at 4 Hz.

### 11.4 The next plan, in order

General mechanisms first; each names the held-out battle that tests it.

1. **A rush that carries** (I10, docs/31 §14): a bound is 4 s, getting up takes 1.5 s times
   agility, and a rush covers 3-5 m of its 18: every fire and movement in the model. A bound
   as a distance to the next fire position. Test: Bénouville, Darwin Hill, Omaha; the panel.
2. **Message ids by sender** (I9, docs/31 §13): one global counter makes any added order
   reshuffle every later draw, so a rule that adds a message cannot be told from noise on
   four seeds. Then eight seeds as the panel's rule for a band near its edge: Singling's
   fitted band (0-2 mediums) reads 3.12 on 8 seeds and 3.83 on 24 with nothing switched on.
3. **The arrow over the man in front; the hold's reach as the drill's own rank interval**
   (N5, docs/41 §15): Agincourt's 0 of 11 since the archers' ranks went to 2.0 m.
4. **The culmination's flank test counts only an enemy who can close** (E18, docs/54 §11):
   lechaeum-hill, where Callias's line retires from routed men; then the sally's faults.
5. **A defending open order for light infantry**, and the posture at a wall reaching loose
   order (E17, K7): La Haye Sainte's orchard; then Ortona.
6. **The assault's manner** (I10's design §14.6; O4; U3): by surprise, fire held until
   discovered, the last rush in the seconds the defenders are down; then the suppression
   law and the sentries' rules measured together: Bénouville, Haukila, Merville.
7. **A route that weighs slow going; a file's places along its leader's track** (I10, K7):
   the bridge drill; then E18's restated Bénouville can land.
8. **The switch pass**: `I8_DEPLOY` on the whole panel at eight seeds; the sentries' set
   alone; the light and front rules by day traced on Kommerscheidt and Singling.
9. **The kit**: a gate that is shut and can be broken, roofs men climb, fire in a building,
   a firing step inside, the sea as a way off the field; check-pack warnings for a body
   without staff and for a screen built on the enemy; the held platform (item 2 of §11.3).
10. **Mounted troops**: the dismount word on contact, the trumpet, a horse's `condition`.
11. **Encounters**: Ortona 1943 (after item 5), Ostend 1602 (a pack of its own).

### 11.5 The final held-out run (13 December 23:35 - 14 December 00:05 UTC)

Run at `71847c4`, the newest commit with a binary (HEAD differs from it by `I10_WALL_PLACE`,
off, and a wip drill's file), every job on remote workers (local work remained disabled):
`tools/panel heldout --rev 71847c4 --runs 4 --force` and the 1944 whole pack beside it.
30 scenarios, 4 runs each, seeds 1-4, wip scenarios included; 30 jobs done, none failed;
29.9 minutes of wall, 571 CPU-minutes (the plan said 484). Stored:
`docs/panel/heldout-71847c4.json`, `docs/panel/whole-1944-71847c4.json`; the tables:
`tools/panel report docs/panel/heldout-71847c4.json --rev 71847c4`.

**36 of 126 held-out bands met** (113 read a value, 13 gave none: an event that never
happened in any run). On the same scenarios 18 of 25 fitted bands are met.

| By what the model had seen of the battle | Bands met / read | Each battle once (mean share met) |
|---|---|---|
| no fitted band on the battle (12 battles) | 26 / 88 (+13 no value) | 0.34 |
| a fitted band on the battle (6 battles) | 3 / 11 | 0.25 |
| drills (8) | 7 / 14 | 0.62 |

| Pack | Scenario | Outcome band | Held-out met / read |
|---|---|---|---|
| 1916 | flers-d1-1916 | missed (Hop Alley taken in 0 of 4) | 2 / 4 |
| 1991 | eagle-troop-73-easting | missed | 0 / 5 |
| 1415 | agincourt-centre | missed | 0 / 10 (+1) |
| 1815-kgl | la-haye-sainte-1815 | met (buildings held 4 of 4) | 1 / 2 |
| 1879 | rorke-first-assaults | met (post held 4 of 4) | 3 / 6 (+1) |
| 1917-palestine | beersheba-charge | met | 5 / 15 (+1) |
| 1940 | haukila-night-cut | missed | 2 / 4 (+1) |
| 1944-british | benouville-canal-bridge | missed | 2 / 12 (+4) |
| 1944-british | merville-battery-breach | missed | 3 / 7 (+1) |
| 1944-british | merville-paths | - | 1 / 2 (+1) |
| 1982 | goose-green-darwin-hill | missed | 3 / 11 (+1) |
| 390bc | lechaeum-hill | - (the mora breaks in 0 of 4) | 2 / 4 |
| 390bc | lechaeum-mora | - | 2 / 6 (+2) |
| 1944 | brecourt, kommerscheidt, -real, lanzerath, -real | - | 0 / 1 each |
| 1944 | la-fiere; omaha-dog-white | - | 1 / 2; 2 / 2 |
| napoleonic | quatre-bras-1815, -69th | - | 0 / 1 each (prisoners 0.06, 0.07 for 0-0.01) |
| drills | mine-blunder, mine-lane, wire-bangalore, wire-shelling-1916 | | all met (1, 1, 1, 2) |
| drills | wire-cutters; surprise-night; open-ground-1879; supp-volume-105 | | 1 / 2; 1 / 2; 0 / 1; 0 / 4 (the law is off) |

The 1944 whole pack: 32 of 58 bands (held-out 7 of 16, fitted 25 of 42).

**Against what was stored before**: 32 of the 126 bands had an earlier value in a panel file;
29 keep their status, **3 are lost and none gained**: Flers's KOYLI bombers hit (13.5 ->
17.0 for 0-15), Agincourt's English losses (0.11 -> 0.26 for 0.005-0.15) and French
prisoners (0.03 -> 0.01 for 0.03-0.3): Agincourt is the lost reach of the hold N5 traced
(§11.4 item 3); Flers's is not traced. 73 Easting's 0 of 5 is as O2 measured it in the
afternoon (17 US vehicles lost for 0-1: the berms and the crews aboard, the armour work set
aside), not a change of the evening.

**What the table says**: a third of the held-out bands, and the whole-battle outcome in 3 of
the 10 battles that state one. The misses are not spread evenly: the attack that does not
carry (Bénouville, Darwin Hill, Haukila, Flers, Merville: objectives not taken, the
attackers' losses over their bands: British killed and wounded 42.75 for 3-12 at Bénouville,
42.25 for 12-24 at Darwin Hill) is items 1 and 6 of §11.4, the formed body in
contact (Agincourt, lechaeum-hill, Rorke's rushes that rout where they recoiled) items 3-4;
71 of the 90 misses name no mechanism in `points_at` yet: naming them is the first job of
the next audit. This table is the base line the next rule is measured against.

