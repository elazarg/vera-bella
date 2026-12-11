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
scenarios and terrain excluded): the pack's own files are 421 lines, of which the band file is 155 (the copied bands) and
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

(to come: §6.1 first result; §6.2 the seed-1 log against the record; §6.3 pairs.)
