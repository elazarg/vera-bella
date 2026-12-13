# 53. Ammunition in action, and the care of casualties held against the sheet

Agent C2 (successor of C1), 13 December 2026. Sources: docs/42 §24 (care and evacuation of
casualties) and §25 (ammunition in action). La Haye Sainte (docs/43 §16) is the held-out test
of the ammunition rule: no number of that action is a parameter here (§5).

## 1. What existed before this pass

**Rounds.** A man's rounds are already a count per man and weapon: rb-core
`WeaponState { loaded, spare }`, set from the org tables (`spare` per member) or the scenario
(`[[force.man]] spare`), spent one per shot or a burst's length by the kernel, reloaded from
`spare` (`Act::Reload`). The mass of the spare rounds is in the man's load
(`cartridge_kg`); a machine-gun team's spare belts are shared in mass only
(`crew_ammo_share`, rb-sim `physique`), not in rounds: the gunner's spare is his alone.
First-line loads in the packs: 1944 US M1 riflemen 8 + 88, German Kar 98k 5 + 60, BAR 20 + 220;
1916 British SMLE 10 + 30/50, German Gew 98 5 + 60; 1944 British No. 4 10 + 100; 1982 FAL
20 + 140; the close-order packs 30-60 cartridges a man (napoleonic, 1863). The sheet's range
is 60-150 on the man (docs/42 §25.1): the packs are within it but for the British 1916 raid
load (40-60, light order, docs/42 §25 does not cover raids).

**At zero.** A man with no rounds and no grenades counts as disarmed in the surrender and
post-gives-up rules (rb-doctrine `individual`, `disarmed`); otherwise he simply stops firing.
Nobody passes rounds to anybody; the roles AmmoBearer, AsstAutoRifleman, MgAssistant, MgAmmo
carry mass only. The close-order bodies (rb-doctrine `regiment`, `[doctrine.<id>.regiment]`,
1863 union only) already have the call: a man calls for cartridges at `call_rounds` (20) and
when out, officers report their men's share upward, and the colonel charges with the bayonet
when he believes half the cartridges are gone and the enemy is within 90 m (Little Round Top).

**Expenditure the model produces today** (seed 1, HEAD af8d7d1, `rb run`): §1.1.

### 1.1 Rounds fired per man, against the sheet

PENDING

## 2. Ammunition as a general rule (`[doctrine.<id>.supply]`)

Built from C1's unfinished `supply.rs` (rb-doctrine) and `kernel/supply.rs` (rb-sim), finished,
wired and tested in this pass. One table per army; **absent, nothing of it runs** and every
run is what it was (§4.2: identity). The keys, with their defaults when the table is present
(the 1944 US values in data/eras/1944/doctrine/us.toml carry grade and source):

| rule | keys (default) | source, grade |
|---|---|---|
| (a) a count per man and weapon | none new: `WeaponState { loaded, spare }` (§1) | — |
| (b) from casualties: a man at `refill_below` (0.5) of his first load or less takes all the rounds that fit his weapon from a casualty within reach (2.5 m), friend or enemy, when not under heavy fire; he goes up to `gather_m` (15 m) for one when no fire came in the last 3 s (crawling if fire came in the last 30 s); busy `take_s` (30 s), then he loads | `refill_below`, `gather_m`, `take_s` | IDR 1911 ¶550, FM 7-10 1949 ¶48, OR 27/1 pp. 249, 603, 624 (A for the practice); the times and distances D (docs/42 §25.4 `redistribute_time_s` 30, none measured) |
| (b) levelling: at `level_below` (0.25) or less, in a lull (no fire for 30 s), he takes from a comrade within reach: never more than levels the two, from spare only | `level_below` | FM 7-10 1949 ¶48 "redistribute ammunition" on reorganisation (A for the practice), threshold D |
| same round only: a man takes or is given only rounds of his own weapon's type, or of a small arm whose bullet weighs the same and leaves within 10 % of the speed (M1, BAR, M1919; Kar 98k, MG 42) | none (rb-sim `same_round`) | La Haye Sainte's rifles could not use musket rounds (docs/42 §25, A); the rule is D (no calibre key: docs/12 §7) |
| (c) the call: a man calls "ammunition" (`Report::Ammo`, shouted to his unit) once at `call_rounds` (30) and again when out | `call_rounds` | D |
| (c) carriers: a man of `carrier_roles` in a headquarters above the squads (not a squad's own ammunition bearer, who serves his gun as before) fills up to `carrier_load_rounds` (1,000) from the man holding the reserve at his first position (levelling: half the difference each time), goes to the oldest call heard from within `carrier_reach_m` (300 m), hands the man `carrier_issue_rounds` (48, a bandoleer; `Act::GiveRounds`, busy `take_s`) and goes to the next; back to the reserve below `carrier_refill_below` (48) when `carrier_returns` is 1, else he stays in the line (IDR 1911) | `carrier_roles`, `carrier_returns`, `carrier_load_rounds`, `carrier_issue_rounds`, `carrier_refill_below`, `carrier_reach_m` | FSPB 1914 §33 "troops in action should never have to go back to fetch ammunition"; IDR 1911 ¶552 "Men sent forward with ammunition remain with the firing line"; FM 7-10 1949 ¶357e hand carry from the company point (A for the practices); the bandoleer C (ROTT); the man-load D |
| (d) fire control as rounds run low: from `economy_rounds` (30) he fires only at an enemy he sees now (not a mark, a sound or an area) and at `economy_interval_k` (2) times the doctrine's interval; from `hold_rounds` (5) only at an enemy within `hold_range_m` (50 m) | `economy_rounds`, `economy_interval_k`, `hold_rounds`, `hold_range_m` | IDR 1911 ¶551 (30 rounds held "to be expended only when ordered by an officer", A for 1911, D carried to 1944); `hold_rounds` 5 from Trepp, OR 27/1 p. 517 "not more than about 5 rounds per man" (A for one case; docs/42 §25.4 `fire_slackens_below_rounds` 5, 3-10); **not** from La Haye Sainte (held out) |
| (d) out: a man with none acts as before: he is disarmed for the surrender and post rules (docs/31 §9.4), the close-order colonel charges with the bayonet (rb-doctrine `regiment`, 1863) | none new | docs/42 §25.4 rule 6 (20th Maine, Tobruk, La Haye Sainte) |
| (e) close order | the regiment's existing calls and reports (`[doctrine.<id>.regiment]`); the man-to-man rules above run for a close-order army too when its doctrine has the table | — |

Kernel acts (rb-core `Act`, rb-sim kernel `supply`): `TakeRounds { from, n, s }` (from a
casualty: everything that fits; from an able man: his spare, no more than half the difference)
and `GiveRounds { to, n, s }` (a carrier's issue, from his spare). Both refuse beyond 2.5 m, a
busy man, a different round; the mass moves with the rounds; the event log gets
`resupplied: N rounds from #k`.

**Not built:** a request passed up the chain to a company or battalion point and the delay of
an echelon (docs/42 §25.4 `resupply_delay_s` 45-60 min): here a carrier answers only calls he
hears himself; `resupply_fails_p`; night expenditure as a multiplier (deliberately: it should
come from fire at what men cannot see, §6); the leader's own "redistribute ammunition" order
on reorganisation (the lines for I6 are in §6).

## 3. The care of casualties: what the other session built, held against the sheet

After C1 stopped, another session (not of this run) built the carrying of casualties its own
way: c058657, 757b057, 053aaec (titled "C1: ..."), e9d7cb3, 3406d62, 98b6cbd, c36dcca,
eb9a57d, with the viewer in d80fc10, 71b11ef. What it is: a kernel act `Act::Carry(Some(p))`
(lift a casualty within 3 m; `None`: put him down), the patient's body mass shared among the
carriers as load, so that their speed and fatigue come from the existing load and energy model;
a two-man practice litter that moves as one; a scripted training exercise
(`[casualty_transfer]` in a scenario: named roles, a pick-up time, an aid post point; the
drills `drill-casualty-transfer` and `drill-team-patient-transfer`) whose controllers are
scripts, not doctrine; and an unarmed discrete-event exercise of a dressing station
(`rb aid-station`, data/support/ward-1916.toml) whose numbers are stated in the file to be
"authored test inputs, not historical estimates". No doctrine calls `Act::Carry`: in a battle
nobody carries anybody, and the walking wounded still walk 200 m back (rb-doctrine
`individual::AID_BACK_M`).

| docs/42 §24 | stated by the sheet | modelled | not modelled | modelled without a source |
|---|---|---|---|---|
| who may carry (24.4 rule 2) | fighting men do not leave the ranks with the wounded where bearers exist (USREG 1861 ¶734, LETT GO 85 1863, FM 21-11 1943: A) | nobody carries in battle (true by default, not as a rule) | the rule as a choice: no controller decides to carry | — |
| comrades carry where no bearers are organised, in a static position, on patrol (24.4 rule 3) | `care_carry_p` 0.05 / 0.5 / 0.7 (D, qualitative) | no | yes | — |
| escorts per casualty, and how many return | `care_carry_escorts` 2 (1-6, D); `care_escort_return_p` 0.3 (0.1-0.7, D: "seldom return") | no | yes | — |
| men a litter takes out of the line | 4 on firm ground (A), 2 for < 200 m, 6 (6-8) mud or slope (B) | 1 or 2 carriers on a casualty (any number may share the mass) | the number by ground; a squad short of men waiting for more | the two-man team of the drill (the sheet's 2 is for very short carries only, FM 8-10) |
| litter speed | firm 1.1 m/s moving (0.8-1.33, A/B), mud 0.13-0.30 (B), slope 0.1-0.3 | speed from the load model: walking pace with the shared mass, slowed by ground and slope as any loaded man | — | the speed is not checked against 1.1 / 0.2 m/s: no drill reads it |
| loading time | `litter_load_s` 120 (60-300, D) | lift 1.15 s, lower 1.0 s ("no historical time calibration", kernel `care`) | the sheet's 2 min to reach, dress, lift, secure | 1.15 s and 1.0 s (animation intervals) |
| round trip, trips per hour | 500 yd: ≥ 20 min round trip, ≤ 2 trips/h (A, FM 8-10) | one carry, no return trip | the round trip; the second trip | — |
| two-man hand carry tires | 2.7 ± 1.4 min to fatigue for 80 kg (A, KNAP) | fatigue from the shared load through the energy model (not read against 2.7 min) | the stop at fatigue | — |
| relays, rest after a long carry, bearers' shift | 330 m (B), "several hours" (B), 12 h (A) | no | yes | — |
| aid post distance | 300-800 yd, 500 m (A/B) | the exercise's named point (any distance); walking wounded 200 m back | the doctrine distance | 200 m for the walking wounded (docs/17 §7, a fixed figure) |
| carry waits under fire | yes (B) | no fire in the exercises | yes | — |
| aid men per company | 2 (US 1942, A); 4 + 1 (German 1914-18, B) | the Medic role (US 1944 platoon); buddy aid and medic treatment (5 m / 80 m, 60 s / 180 s) | Krankenträger, litter squads as roles | — |
| the dressing station | (§24 is about company scale and below) | the discrete-event station: phones, runners, teams, bays, ambulances | — | every number of ward-1916.toml (stated synthetic) |

**C1's `care.rs`.** C1 had begun the missing half: a doctrine layer (`[doctrine.<id>.care]`:
`aid_post_m` 500, `carry_p_attack` 0.05, `carry_p_static` 0.5, `escorts` 2,
`escort_return_p` 0.3, `escort_stay_s` 300, `bearer_roles`, `bearers_per_litter` 4,
`litter_load_s` 120, `carry_wait_under_fire`), the decision who carries a casualty, when and to
where, written against a `Act::Carry` it expected to add. It was never compiled, its hooks were
not written, and the other session's kernel carry differs from the one it assumed (lift and
set-down timing, team litter). It still adds the one thing nothing else has, the decision
rule of 24.4 rules 2-5; but finishing it is building care again, which this pass was told not
to do. It is removed from the tree and kept as
`~/.cache/rb-agents/C2/c1-care.rs` for whoever takes the decision rule up (§6).

## 4. Drills, bands written before the first run

Written at 15:20 UTC on 13 December, before any run of the drill.

**drill-ammo-hold** (1944, `status = "wip"`): "hold with what you carry" (docs/42 §25.5).
Training field with blank fire: a US rifle squad (10 men, M1 8 + 88, BAR 20 + 220) in the
defend, fire at will, on a German squad kneeling in the open 300 m off; 100 m behind it the
platoon's ammunition point (the guide with 1,000 rounds; two AmmoBearers with none, who fill up
there). Runs: the built-in 1944 pack (no `[doctrine.us.supply]`: today's model) and the same
pack with the table (`~/.cache/rb-agents/C2/packs/1944`, `rb run --pack`), seed 1, limit 3 h.

| read | band | grade | source |
|---|---|---|---|
| time to the squad's mean count under 5 rounds, without resupply (today's model) | 1-3 h | B | docs/42 §25.5 (ORO13: the basic load lasts 2-8 h under close pressure; the sheet's drill band 1-3 h by day) |
| time from the first call for ammunition to the first hand-over by a carrier | ≤ 30 min | D | the sheet's battalion figure is 30-60 min (Culp's Hill 45 min, Goose Green ~1 h); a platoon point 100 m back must not be slower than its lower edge |
| men of the squad who go back for ammunition (more than 30 m behind the line at any time) | 0 | A | IDR 1911 ¶552 "Men will never be sent back from the firing line for ammunition"; FSPB 1914 §33 |
| rounds a man fires in the first hour, with the table against without | no more | T | the rule's own statement (economy from 30 rounds) |
| the squad's mean count at 3 h with carriers | above 5 rounds | T | the rule's own statement: the reserve (1,000 rounds) outlasts the drill's rate |

**First result** (seed 1, HEAD 66c829f + the files of b0f8657's first draft, 15:50 UTC; kept
next to any later one):

| read | today's model (no table) | with the table (first draft) | band |
|---|---|---|---|
| time to the squad's mean count under 5 | **< 300 s**: every man of the squad empty within 5 min (110 rounds a man fired; 1,104 for the squad) | 2,400 s | 1-3 h: **both outside** |
| first call to first hand-over | — | ~85 s (calls at 160 s, a carrier hands over at 245 s) | ≤ 30 min: in |
| squad men > 30 m from their place | 0 | 0 | 0: in |
| rounds a man in the first hour | 110 (all) | ~105 (economy from 30 rounds; refilled) | no more: in |
| mean count at 3 h with carriers | 0 | 4.5 (held: the last 5 for 50 m) | above 5: **out** |

What the first result shows: (1) **the model's rate of fire at a target in sight is a sustained
maximum**, not the sheet's: the 1944 US doctrine fires a rifle every 2-4 s
(`fire_interval_s`, D) at any enemy in sight within the opening range, so a squad with a target
that stays in view spends its whole load in five minutes. In a battle the enemy goes to ground
and out of sight, which is why the battles' expenditure (§1.1) is far lower; but nothing in the
doctrine sets a rate by order (slow, deliberate, rapid fire) or holds fire for a target worth
the round. That is the leader's fire control, I6's (infantry doctrine), and the economy rule
here only bites from 30 rounds. (2) Two faults of the first draft, found in the trace, not
fitted: a carrier who saw the targets stopped to fight with the rounds he carried (his
movement ranked below "enemy in sight: down and engaging"), and a carrier sent back to the
reserve went to where the reserve had been while its holder, a leader, had moved. Fixed as
rules (a carrier carrying or fetching rounds holds his fire; the reserve is where its holder
is), then run again (below).

## 5. What La Haye Sainte would need

PENDING

## 6. What is left

PENDING
