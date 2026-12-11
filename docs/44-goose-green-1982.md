# 44. Darwin Hill, Goose Green, 28 May 1982: when an attack stops, held out

Status: WIP, 2026-12-11 (expansion run, agent E8; docs/27). A data-first encounter and a held-out
test of the infantry rules (built on 1944 and 1916 battles). No Rust changed. Dossier: docs/43 §5
(sources, ground, forces, sequence, quantities, with quotations and grades); this file does not
repeat it.

Pack `1982` (`data/eras/1982/`, on `base = "1973"`), scenario `goose-green-darwin-hill` (status
wip). **The pack is not registered** (crates/harness/src/packs.rs and BUILTIN are being replaced
by generated lists today): run it with `--pack`:

```
RB_WIP=1 tools/rbq run -q -- check-pack data/eras/1982
RB_WIP=1 tools/rbq run -q -- run --pack data/eras/1982 --scenario goose-green-darwin-hill --seed 1 --limit 14400 --log
RB_WIP=1 tools/rbq run -q -- batch --pack data/eras/1982 --scenario goose-green-darwin-hill --runs 8 --limit 14400
python3 -I tools/gen/1982-darwin-hill/gen.py --out FILE [--daylight] [--roof 0.3]   # the scenario and its variants
```

## 1. The pack: what it states and what it takes

Base 1973, not 1991: 1973 carries the 7.62 mm NATO FN FAL and FN MAG, the infantry drill tables,
roles, loads and physique; 1991 adds thermal sights and armour that Goose Green did not have
(docs/43 §5.9). `rb check-pack`: **states 10 entries with 95 numbers, takes 70 entries with 433
numbers** from 1973.

| File | Stated here | Taken from 1973 |
|---|---|---|
| pack.toml | id, sides, base, `[take]` (5 weapons, 2 throwables, 1 round, no platform, no munition), `[drop]` doctrines israel, syria | physique (3 builds), defaults of weapons, grenades, smoke |
| weapons.toml | L2A3 Sterling, FN FAP (FAL 50.41), M72 LAW (C engineering, D dispersion/intervals) | FN FAL (= L1A1 SLR and Argentine FAL 50.00), FN MAG (= L7A2 GPMG and Argentine MAG), M26 (= L2 and FMK-2 class), M18 smoke |
| platforms.toml | the 66 mm M72A2 rocket (the catalogue joins an AT weapon to its round) | nothing else (no vehicle) |
| doctrine/uk.toml | `parent = "1973:israel"`, name, `scouts_lead = false`, `scout_team = false` (British section: gun group and rifle group, no scouts; C) | every drill, fire, company and anti-tank table (1944 US, carried in 1973's Israeli doctrine) |
| doctrine/argentina.toml | `parent = "1973:israel"`, name | everything (Argentine manuals followed US models: D) |
| org/uk.toml | army record; `[unit.uk_para_platoon]`: HQ 5, three sections of 8 (Cpl, L/Cpl, GPMG gunner and No. 2, four riflemen, two with a LAW), 140 rounds a rifle, 600 a GPMG, 2 grenades (C organisation, D counts) | the 22 roles and the loads by role |
| org/argentina.toml | army record (no table: the positions are written out) | roles |
| validation.toml | 8 bands + 5 commented (§2) | — |

**Lines stated against lines inherited** (the measure of "simpler"; TOML, comments included,
scenarios and terrain excluded): the pack's own files are 421 lines, of which the band file is 177 (the copied bands) and
about half the rest comments; what it takes from 1973 is the content of about 560 lines of 1973 (physique 20,
defaults 40, two weapons and two grenades 50, roles and loads 133, the Israeli doctrine's
infantry tables ~170, its tank/anti-tank/gun/coop tables ~140 that no fight here reads). In
numbers: 95 stated, 433 taken. Before packs on a base (docs/06 §3.10) this pack would have been
about 900 lines.

Left out of the catalogue, and why: the L4 Bren, the 84 mm Carl Gustav and a .50 Browning (no
source reached puts one in the Darwin Hill fight); MILAN (used at Boca House, outside the slice;
the format now has guided missiles on vehicles (`mount guided`, 1973 Sagger), not a man-pack
MILAN team); the 81 mm mortars and 105 mm guns (§4).

## 2. The bands (copied unchanged from docs/panel/claims-next.toml, all `role = "held_out"`)

| # | Band | Range | Grade | Metric | As a band? |
|---|---|---|---|---|---|
| 1 | position taken the same morning | 0.6-1.0 | A | attacker_wins | yes |
| 2 | A Coy does not break | 0-0.2 | B | attacker_breaks | yes, but **vacuous**: the metric reads the close-order line log, 0 in any open-order run (§6) |
| 3 | time pinned before the restart | 3,600-10,800 s | B | attack_stall_s (new) | comment; read by hand from the log |
| 4 | gap to the trenches while pinned | 90-500 m | C | halt_gap_m (new) | comment; by hand |
| 5 | restart to the white flags | 300-1,800 s | C | restart_to_surrender_s (new) | comment; by hand |
| 6 | Argentine killed + wounded | 25-60 | D | defender_incapacitated | yes (counts incapacitated, not k+w) |
| 7 | their share of the defenders | 0.35-0.65 | D | defender_kw_share | yes |
| 8 | A Coy + Tac HQ killed + wounded | 12-24 | D | attacker_incapacitated | yes |
| 9 | share of A Coy + Tac HQ lost | 0.08-0.22 | D | attacker_loss_share | yes |
| 10 | attacker / defender losses | 0.15-0.6 | D | attacker_defender_losses | yes |
| 11 | defenders surrendered | 30-74 | D | prisoners_taken | yes |
| 12 | trenches taken in the first rush | 4-9 | D | lead_rush_trenches_taken (new) | comment; by hand |
| 13 | the 81 mm run dry before the restart | 0.5-1.0 | C | attacker_mortar_dry_share (new) | comment; **cannot be tested**: the mortars would be a timetable (§4) |

## 3. The scenario (tools/gen/1982-darwin-hill/gen.py writes it)

**Ground.** SRTM 1" (S52W059) at 10 m spacing, 1,600 x 1,300 m centred -51.8050, -58.9630,
north up (`tools/real-ground`, 5 s). The ridge stands 40-42 m (relative), the memorial (OSM node
12360038344, map [309, 735]) at 27 m on its north face, the gully floor 4-13 m from the inlet head
(~[750, 1110]) west-south-west to ~[320, 850]: a fold 100-150 m across and 10-20 m deep in the data.
What 30 m data cannot show: the gully's own banks and cuts, peat hags, the "bank" by the inlet
that sheltered Tac HQ ([BRA] p. 49), the tussock; the convex slope is there (the line on the
north face sees the gully floor from 22 m; the spur sees part of it with the eye 1-3.5 m up).
OSM land cover dropped: Darwin settlement (108 buildings, 15 walls) 700 m east of the fight,
modern roads. **Water** (no model, docs/11 §6): the inlet and the harbour as the SRTM cells at
most ~2 m above the sea east of x = 700, open ground with `ground = 0.05` (nearly impassable;
sight and fire pass). **Gorse**: a 25 m strip along the gully floor, 1.5 m high, extinction 0.3/m
(D): scrub that hides and does not stop rounds; it cannot burn.

**Light.** t = 0 is 06:30 FKT ("first light (0630)", [BRA] p. 48; nautical twilight 06:25):
`light = "dark_night"` (moonless: the moon set 20:57 the evening before), log-linear to `day` at
sunrise 07:47 (4,620 s). `sun` for the place and clock (the viewer and glare: the sun rises in the
north-east, behind A Company, never in Argentine eyes before 10:30 by `site report`). Fog
("foggy, blowy night", [FH]) has no key. Wind 7 m/s westerly (Stanley mean, C/D). Ground wet.

**Argentines (92, as [FH]).** One company force under the senior officer (Manresa) with four
groups in 22 positions ("some twenty well sited strong points", [MC]), each man in an open
one-man hole, all briefed, `defend` facing the gully:
- the forward position at the gully base: 7 two-man trenches (14), taken in the first rush by
  [FH]'s count; one MAG, one FAP; green;
- the line on the crest of the convex north face: 6 positions of 5 (30), 2 MAG, 2 FAP; green
  (RI 12, Peluffo); the memorial trench at its west end;
- the spur west of the gully, on A Company's right as it faced the hill: 5 positions of 5 (25),
  2 MAG, 1 FAP; green (inferred: "an enemy machine gunner located several hundred meters to the
  right", [BRA] p. 52; the line "along the gorse hedge from Darwin Hill to Boca House", WP-en);
- Estévez's platoon of RI 25 on the ridge to the west: 4 positions (23), 1 MAG, 3 FAP; trained.

Every place is D (inferred from the narrative, 100-150 m). Quality: RI 12 "green" (conscripts
called up early in 1982, worn out: [BAL]); RI 25 "trained" (the better regiment, [BOTE]). Rounds
100 a FAL, 200 a FAP, 500 a MAG (D; short: [BOTE], [BAL]).

**British (110).** A Company as a company force (Coy HQ 12, three `uk_para_platoon`, 99 men;
[FH]'s 112 includes attached men no source places), "veteran", starting round the head of the
inlet 520-690 m from the line on the hill (the 700 m from Coronation Point compressed: a plan
task takes no route). Plan: 1 and 2 Platoons assault the line (two up), 3 Platoon reserve at the
gully mouth with fire on the objective, rally at the inlet bank; the company commander's own
doctrine (1973 `company`: judges a stall after 2 min without ground, 3 attempts, a flank if
covered) decides the rest. Tac HQ (11: Jones with a Sterling, Wood, Rice, Worsley-Tonks and
seven others) ordered to the inlet bank. End: the built-in attack rules, limit 14,400 s (10:30).

**Left out** (each D): the indirect fire of both sides (§4), the 2-inch mortars, smoke and WP
grenades, the burning gorse, the fog, B/C/D Companies and Boca House, Estévez's counter-attack,
the resupply with Keeble, the night (approach march, Burntside, fatigue).

## 4. Indirect fire: why it is not on the map

The format has area fire only as a timetable (`[[fire]]`: a munition, a line, start and end, a
rate; docs/11 §2.3). Every number of such a timetable here would be invented: no source reached
gives when or how fast the British 2 x 81 mm and 3 x 105 mm fired in the slice (960 HE for the
whole battle, [BRA] p. 47; "insufficient to neutralise", [DSO]), nor the Argentine 105 mm and
mortars ("increasingly heavy artillery fire", [VC]). A timetable would also script band 13 (the
mortars running dry would be its end time). So both sides' indirect fire is left out, and what
the run tests is the direct-fire fight. What this costs: the Argentine fire that "caught [the
lead platoons] in the open" ([BRA] p. 48) is missing (fewer British losses, perhaps a later halt);
the British fire that suppressed nothing much ([DSO]) is missing too.

## 5. Claim record (docs/18 §7), frozen before the first run

**Expected of the model** (written before any run, from what the rules are known to do: docs/27
§7, I3's 21:01 entry and the coordinator's decision after it, docs/42 §6):
1. The leading platoons are fired on from 400-600 m as the light grows, by the MAGs of the north
   face and the spur; they go to ground (the suppression rules) somewhere in the gully.
2. The forward position at the gully base (14 green men) is overrun or surrenders within the
   first 10-20 minutes: 4-9 of its 7 positions cleared.
3. Then the doubt: the company doctrine judges a stall after 120 s without ground gained and
   renews the attack up to three times after 5-10 min of reorganising (I3, 1944 values). Nothing
   lets a section that cannot advance say so and stay down for an hour (the missing rule of
   docs/27 §7, 21:01). So I expect **either** the attack to go on in short cycles and carry the
   line within 15-60 minutes (too short a stall: band 3 missed low), **or** three attempts spent
   and the company holding the gully until the time limit (no restart: band 1 missed, band 5
   unmeasurable).
4. The LAWs are never fired (anti-tank weapons fire only at vehicles): whatever restarts the
   attack in the model is not what restarted it in the record.
5. Losses: the British fight veteran against green men in open holes with no indirect fire on
   either side; I expect British losses at or above the band (12-24) if the attack is pressed
   repeatedly up a slope against MAGs, and Argentine prisoners only if the surrender rules fire
   trench by trench (1944's Brécourt had 0.25-6 prisoners against a band of 3-12).

**What would count against the rules** (not against the data): a stall of under 15 minutes
followed by a successful assault in most runs (nothing holds an attack down: the "cannot
advance" rule is missing); an attack that breaks (band 2, by the outcome, not the vacuous
metric) against a defender a third its quality; an attack carried by the British with fewer than
4 British incapacitated (fire up a slope at 100-500 m ineffective); no surrenders at all (the
surrender rules do not reach men in holes).

**What would count against the data**: the positions are D, and the Argentines on the spur and
west ridge may be too many or too far forward; the start compresses the approach.

## 6. Results

### 6.1 First result (08e0ac3, seeds 1-8, nothing changed; kept whatever follows)

`batch --runs 8 --limit 14400` (job 5086). The `validate` job for the band means (5175) waited
37 minutes in the queue and was cancelled: the values below are the batch's medians (p10, p90),
read against the bands; every miss is far outside the band at p10 and p90 alike except band 6. **Cost: 400-440 s of CPU per run** (204 men, 14,400 s simulated, 34
simulated s per wall s on the remote pool; 300 s alone on one core): 8 seeds = 56 CPU-minutes.

**Every run ends `DefenderHeld` at the time limit.** No run restarts the attack; none breaks.

| # | Band | Range | Model, 8 seeds | |
|---|---|---|---|---|
| 1 | position taken the same morning | 0.6-1.0 | 0.00 (0 of 8) | MISS |
| 2 | A Coy does not break (`attacker_breaks`) | 0-0.2 | 0 (metric) (vacuous metric; by the outcome too: 0 of 8 broke) | ok |
| 3 | time pinned before the restart (by hand) | 3,600-10,800 s | no restart in 14,400 s (seed 1: stalled from ~5 min) | MISS |
| 4 | gap to the trenches while pinned (by hand) | 90-500 m | seed 1: 10-75 m to the gully-base trenches until ~63 min, then ~250-450 m to the line on the hill | ok (as read) |
| 5 | restart to the white flags (by hand) | 300-1,800 s | no restart | not measured |
| 6 | Argentine incapacitated | 25-60 | ~23 (median 23, p10 16, p90 34) | MISS (low; p90 in) |
| 7 | their killed+wounded share | 0.35-0.65 | ~0.23 (k+w median 21 of 92; p90 0.40) | MISS (low) |
| 8 | A Coy + Tac HQ incapacitated | 12-24 | ~46 (median 46, p10 40, p90 52; 34 of them killed) | MISS |
| 9 | share of A Coy + Tac HQ lost | 0.08-0.22 | ~0.42 (46 of 110) | MISS |
| 10 | attacker / defender losses | 0.15-0.6 | ~2.0 (46 / 23) | MISS |
| 11 | defenders surrendered | 30-74 | ~6 (median 6, p90 11) | MISS |
| 12 | trenches taken in the first rush (by hand) | 4-9 | seed 1: ~4 of 7 by 63 min, not "in short order" | ok in count, not in time |
| 13 | the 81 mm dry before the restart | 0.5-1.0 | not on the map (§4) | not testable |

Other signs (medians of 8): British rounds fired 8,509, 266 a hit; Argentine 7,775 rounds, 87 a
hit; hits on men at a median 288 m (p10 9 m, p90 571 m); British fratricide 2 hits a run; the
British refused 1,248 shots a run for a friend in the line of fire; 93 % of the British were
pinned at some time, 29 % fell back, none routed; 11 % of the Argentines routed.

### 6.2 Seed 1 against the record, minute by minute (`run --log`, job 5085; `trace`, job 5133)

| t (FKT) | The record (docs/43 §5.5) | The model, seed 1 |
|---|---|---|
| 06:30 | first light; A Coy ordered on to Darwin Hill | A Coy starts round the inlet head in the dark; the plan's orders reach the sections by voice and runner in 8-60 s |
| 06:31 | — | first shot at 75 s, 232 m, from the forward position at the gully base |
| 06:31-06:45 | the lead platoons "caught in the open ... approximately 500 meters from Darwin Hill" by MG, mortar and artillery fire; go to ground in the gully | 55 hits on the British in 15 minutes, from the line on the hill and Estévez's platoon at a median ~470-510 m and from the gully base at ~250 m; 15-30 men pinned at a time. **The first check is in the right place and at the right range, from direct fire alone** |
| 06:35 | — | the OC judges the first assault stalled (company doctrine: 180 s to develop + 120 s without ground) and orders a rally at the inlet bank; reorganises 10-12 min |
| 06:50-06:54 | — | second assault (2 Platoon) at 20:43; called back to the rally after 3 minutes |
| 06:57 | (Dent, Wood and Hardman were killed in the local charge at ~08:30-09:15) | the OC is wounded at the rally point (27:34). His second-in-command takes the company (`COMMAND ... now led by ... PlatoonSergeant`) and then does nothing: his trace reads "platoon leader: awaiting orders" for the rest of the run. **The company plan dies with the company commander** |
| 06:58-07:33 | "six or seven trenches at the base of the gully in short order" | the sections fight the gully-base position at 10-75 m on their own: grenades both ways, its men give up one and two at a time (6 surrender, 4 die); by 63 min ~4 of its 7 trenches are cleared. One Argentine MG No. 2 fights on through 16 wounds (AIS 2-3) before he goes down: the wounds-and-function rules let a man hit in both arms keep firing |
| 07:35-10:30 | **the stall**: 1-3 h in the gully; Dent's charge; Jones's charge; then LAWs and GPMGs on the key trenches and the white flags within 20 min | after ~80 min no one fires: the company lies in and about the gully 250-450 m from the line on the hill, which watches it; the wounded die through the morning (35 British dead by the end, 7 Argentine). **The stall is reproduced in kind and goes on for ever: nothing restarts it** |

Losses by cause (seed 1): of 158 hits, the British took 114 (Argentine FAL 59 %, MAG 26 %, FAP
13 %, grenades 2 %) and fired 48 (rifle 97 %); 12 hits on British men were British (fratricide:
a GPMG gunner hit his own section commander eight times at 12 m when the section closed on the
gully-base trench). By phase: 78 % of the hits on British men in the first 30 minutes, under fire
from 300-550 m while they were in the open and the light was still growing. Ammunition: the
British fired 7,555 rounds, the Argentines 7,384; neither ran short.

### 6.3 Pairs (seeds 1-8, the same seeds; scratch copies of the pack, deleted afterwards)

| Pair (the fact in the dossier) | Outcome | UK incap. (median) | Arg. incap. | Arg. surrendered |
|---|---|---|---|---|
| as built (dawn from 06:30, open holes) | held 8 of 8 | 46 | 23 | 6 |
| full daylight from t = 0 (the attack began in the dark and stalled at dawn: [BRA] p. 48) | held 8 of 8 | 39 | 24 | 5 |
| 0.3 m of overhead cover on every Argentine hole (none attested) | held 8 of 8 | 46 | 16 | 5 |

The dawn costs the British ~7 men and buys them nothing (the first shot comes at 75 s instead of
1.5 s); overhead cover saves 7 Argentines and changes nothing else. Neither the light nor the
cover is what decides the run: the stall comes from the company's loss of its commander and the
absence of any rule that restarts a pinned attack.

### 6.4 Verdict

The model stops the attack where and roughly when the record does, from direct fire alone, and
holds it there; it never restarts it, so the position is never taken, the stall has no end, and
the British lose two to three times the record's men (mostly in the first half hour, in the open
under fire from 300-550 m). Against the claim record (§5): the second branch came true (attempts
cut short, the company holding the gully to the limit), for a reason not foreseen (traced in seed
1 only): the company plan is not taken over when the company commander falls; and the surrender rules reach men in
holes only at grenade range, one or two at a time.

## 7. What the data could not say: the missing general mechanisms, ranked

Ranked by what they cost this encounter's bands, each with where it would live and who else
needs it. None was built here (data only); none is a per-scenario switch.

1. **The company plan survives its commander.** When the OC fell (27:34 in seed 1), the
   second-in-command became the unit's leader but ran no company controller: "awaiting orders"
   to the end. A company whose commander is hit should be taken over by the next in the chain
   with the plan, its attempt count and its rally (rb-doctrine `company`, the controller's owner:
   whoever leads the company unit runs it; rb-sim leader succession, which already renames the
   leader). Needed by every company attack with a plan: Lanzerath (the German company commander
   is often hit), Omaha, Kommerscheidt, Darwin Hill; it is the record here (Farrar-Hockley's
   company went on after Dent fell, Keeble after Jones). Without it bands 1, 3, 5 cannot be met.
2. **What restarts a stalled attack** (docs/42 §6, docs/27 §7 21:01: "cannot advance" is the
   missing half; this is the other). The record's restart is a burst of close fire on the key
   trenches by a small group (LAWs, GPMGs, a commander's charge) after hours down. A general
   rule: a pinned section that gains fire superiority over the one trench that holds it (its
   fire on that trench sustained, the trench's fire on it falling) goes forward by bounds on
   that trench alone; the company's attempt count is then not spent by a frontal rally. Lives in
   rb-doctrine (section fire and movement, the company's stall judgement). Needed by Lanzerath
   (the "cannot advance" band), Omaha (the platoon at the bluff), Brécourt (the base of fire on
   the hedge line), Little Round Top's renewed attacks.
3. **Light anti-armour weapons against positions** ("bunker busting"). An anti-tank weapon fires
   only at vehicles (rb-doctrine `tank`, `demolition`); the M72's HEAT warhead against a trench,
   its embrasure or its parapet, and its effect on the crew (blast and fragments inside an
   excavation; the shock that makes men come out with their hands up: [BRA] p. 53), is not a
   target the doctrine chooses nor an effect rb-effects computes for an excavation. Needed by
   every modern infantry fight against dug-in men: the M72, Carl Gustav and MILAN at Goose Green
   and Boca House, the bazooka and rifle grenade against pillboxes and houses in 1944 (Omaha,
   Brécourt's gun pits), the RPG against bunkers (Long Tan's enemy, 1973 infantry). Data sheet
   needed: light anti-armour weapons in the bunker role (M72 FT/TM; not reached, docs/43 §5.8).
4. **Indirect fire called by an observer** (docs/42 §15): call, adjustment, fire for effect,
   ammunition by the bomb; both sides' fire here, and the mortars running dry (band 13). Only a
   timetable exists now (docs/11 §2.3). rb-sim area fire plus an observer role in rb-doctrine.
   Needed by Long Tan (the encounter is that), Goose Green, Kommerscheidt, Singling, Brécourt.
5. **Surrender of a position as a body** (not man by man): men in holes gave up one or two at a
   time at grenade range (6 a run against 30-74); the record has whole trenches and then the
   position surrendering within 20 minutes of the key trenches falling. A rule on what the men in
   a position perceive (neighbouring trenches taken or silent, the enemy inside the position,
   their leader gone, ammunition nearly spent: [BAL] Peluffo) would carry Brécourt's prisoners
   band too (docs/38 §12: 0.25-6 against 3-12). rb-morale / rb-doctrine.
6. **Wounds and function in a hole.** An Argentine MG No. 2 fought on through 16 hits of AIS
   2-3 to both arms and legs (seed 1): a man hit in both arms should not keep firing (docs/42
   §5, rb-core `body`). Every battle with men in holes.
7. **Fratricide in the assault on a trench** (12 hits on British men in seed 1, 8 by one gunner
   on his own section commander at 12 m): the line-of-fire check (5,609 refusals in seed 1)
   holds most shots, but a gunner firing at a trench his section is closing on still hits it.
   rb-doctrine fire control: the check exists for men (the refusals are counted) but misses a
   friend between the gunner and a target he cannot see well, at arm's length.
8. **Water** (docs/11 §6): the inlet is "ground 0.05", not water with a bank to shelter behind
   (Tac HQ's hour in the inlet). Wanted by the Waal crossing, Rorke's Drift (none), Agincourt
   (mud), here.
9. **Burning scrub** (gorse set alight by WP and HE: concealment lost, smoke): a vegetation fire
   process; and **fog** as a visibility key (73 Easting's dust too, docs/35 §4).
10. **Metrics**: an outcome share (`attacker_broken`) for open-order battles (the band's
    `attacker_breaks` reads only the close-order line log); `attack_stall_s`, `halt_gap_m`,
    `restart_to_surrender_s`, `lead_rush_trenches_taken` (T1's general metrics, rb-harness
    `validate/general.rs`): the stall needs an event when a company judges its attack stalled
    and when it next gains ground (rb-sim stats).
11. **The night before** (fatigue, sleep loss after a 14-mile approach and a night fight): no
    carried-in state for a body's fatigue (rb-sim `physique`).

**What the data could say**: everything else in the pack and scenario is stated from sources
(grades in the files and the ledger rows Z1-Z7): the weapons of both sides, the organisation of
a British platoon, the light by the minute, the ground from SRTM. The positions of the
Argentine trenches are the weakest data (D, inferred from the narrative); moving them 100-150 m
would change the ranges of the first check, not the absence of a restart.

## 8. Cost (minutes of hand-work per step; the queue apart)

| Step | Minutes |
|---|---|
| reading the brief, docs/08, 27, 43 §5, 42 §2/§6/§15/§16, 06 §3.10, 11, the 1973 and 1991 packs | 25 |
| the pack (`new-pack`, weapons, round, doctrines, org table) | 20 |
| the ground (`real-ground`: 5 s) and reading it (height maps, the water mask) | 10 |
| the scenario generator (positions, gorse, water, plan) and `check-pack` fixes | 35 |
| the claim record (bands, docs/44 §1-§5) and commit | 20 |
| reading the log and trace (scripts for the timeline) | 25 |
| docs/44 §6-§8, ledger | 25 |
| waiting on the queue | ~75 (check-pack 4 min; run and batch 10-25 min each) |

What was faster than before: the pack on a base (10 entries stated, 70 taken: 1973's tables did
not have to be copied), `real-ground` (ground, frame, sun and skeleton in 5 s). What was still by
hand: the positions (a script; K3's `tools/place` arrived mid-task and was not used), reading a
run (no event for the company's decisions in `--log`: `trace` was needed), the by-hand bands.
