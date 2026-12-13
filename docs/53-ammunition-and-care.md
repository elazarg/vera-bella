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

**Expenditure the model produces today** (seed 1, rev 2738572, from the replays' shots and
counts: `~/.cache/rb-agents/C2/ammo.py`): §1.1.

### 1.1 Rounds fired per man, against the sheet

The sheet (docs/42 §25.1): an open fight 6-50 rounds a man over a whole battle; a close defence
under pressure 60-160 over hours (Gettysburg, with resupply and rotation); a company's basic load
lasts 2-8 h under close pressure (Korea).

| scenario (30 min unless stated) | side | men | rounds a man | a man who fired | out of rounds at the end | the sheet |
|---|---|---|---|---|---|---|
| hedgerow | US (attack) | 41 | 24 | 27 | 0 | 6-50 (open): in |
| hedgerow | German (defence) | 34 | 134 | 182 (MG 42: 950) | **22 of 34** | 60-160 over hours: the amount in, the time **4-6 times too short** |
| lanzerath | US (defence) | 22 | 136 | 177 | **13 of 22** | as above: **too fast** |
| lanzerath | German (attack) | 140 | 46 | 60 | 9 | 6-50: in |
| raid-1916 (night, 23 min) | British | 52 | 3 | 5 | 0 | low (a raid with bombs): plausible |
| raid-1916 | German | 31 | 7 | 12 | 0 | low: plausible |
| maida-1806 (5 min) | British | 395 | 3.1 | 3.5 | 0 | a few volleys: plausible for a 5-minute action (Vitoria ~20 over a day) |
| maida-1806 | French | 802 | 0.3 | 1.1 | 0 | the column broke before it fired: as the record |
| little-round-top-1863 | Union | 174 | 28 | 36 (max 60) | 16 of 174 | the 4th Maine's ~25 before falling back (A); the 20th Maine out of its 60 and refilling from casualties (A): the amount in; the refill not modelled |
| little-round-top-1863 | Confederate | 290 | 9 | 13 | 0 | 6-50: in |

**The result in itself:** the attackers' expenditure is within the sheet; **the defenders in
the two 1944 defences run dry within the half hour** that the sheet says a close defence takes
one to three hours over (two thirds of the hedgerow Germans and over half of the US platoon at Lanzerath fire their
last round before the 30 minutes are out). Since no man in the
model takes a casualty's rounds, levels with a comrade or is resupplied, every round fired is
one of his own load; the time to empty is then the rate. The rate a man fires at an enemy in
sight is the doctrine's `fire_interval_s` (US rifle 2-4 s, D, "sustained rates of fire from the
1944 manuals"), with nothing to slow it but the target going out of sight: the drill (§4) shows
the same rate against a target that stays in view, a whole load in five minutes.

**Night.** The sheet's night expenditure (2-4 times the day's, ORO13, B) should come from men
firing at what they cannot see. In the model a man fires only at a contact he believes in or at
an area on an order: at night he sees less and fires less (raid-1916: 3-7 rounds a man). The
model does not produce the higher night rate, and no multiplier was added: it would need men
who fire at sounds and flashes, the leader's area fire on a front at night (FM 7-10's final
protective fires), a mechanism of its own (§6).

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

**Second run** (the rule as landed in ba36380, seed 1, 3 h): the squad's mean count comes down
to 5 at about 1,500 s and holds there to the end (the last 5 rounds kept for an enemy within
50 m, who never comes); the first hand-over 85 s after the first call; the carriers bring the
whole reserve (1,000 rounds) forward in about 25 minutes, without firing a shot of it; no man of
the squad leaves the line; the squad fires 198 rounds a man in the three hours, 1,983 in all,
nearly all of it in the first half hour.

| read | band | first result | second | status |
|---|---|---|---|---|
| time to mean count under 5, no resupply | 1-3 h | < 300 s | (not rerun: the model without the table is unchanged) | **out**: the rate (§1.1) |
| first call to first hand-over | ≤ 30 min | 85 s | 85 s | in |
| squad men going back for ammunition | 0 | 0 | 0 | in |
| rounds a man in the first hour, table against none | no more | 105 / 110 | 198 / 110 (refilled) | **out** as written: with a reserve to draw on the squad fires more, not less; the band was the wrong question (economy cuts the rate only from 30 rounds; refilling adds rounds to fire) |
| mean count at 3 h with carriers | above 5 | 4.5 | 5.0 (held) | **out**: the reserve of 1,000 rounds lasts 25 min at this rate |

### 4.1 What the drill says

The rule does what the sheet's manuals say (carriers come forward, nobody goes back, the
casualties' and the reserve's rounds reach the line, the last rounds are held), and the time
from call to hand-over at a platoon point is minutes. What it cannot fix is the rate: a squad
that sees its enemy fires at the doctrine's sustained rate until it is empty. The missing piece
is the leader's fire control (FM 7-10: rates of fire set by the leader; IDR 1911 ¶551 fire held
for the officer's order): I6's.

### 4.2 Identity

The table is in no pack: every run is unchanged by construction (the layer returns at once
without it: `Soldier::step` reads `self.doc.supply`, None). Checked by `rb fingerprint` of
hedgerow, lanzerath, raid-1916, maida-1806, valley-of-tears-crisis, seed 1, de83206 (the rule)
against its parent 2738572 (state mode, the first 300 s, queue jobs 6886 and 6887):
**identical**, every scenario and the total (ee0cf753297ab669cf6ad34e1fc15787).

### 4.3 Switched on in the 1944 pack (measured, not landed)

The table of §2 with the values in `~/.cache/rb-agents/C2/us-supply.toml`, appended to
data/eras/1944/doctrine/us.toml in a commit that was built and run but not landed (40bec04,
on ba36380). The German doctrine of the pack takes every US key it does not state
(`parent = "us"`), so the table switches the rule on for both armies; a German table of its
own, or `drop = ["supply"]`, would be needed to keep them apart. `carrier_roles` has no effect
in any 1944 battle: none has a man of an AmmoBearer role in a headquarters.

| | hedgerow, seed 1 | lanzerath, seed 1 |
|---|---|---|
| defenders out of rounds at 30 min, off → on | 22 of 34 → 1 of 34 | 13 of 22 → 3 of 22 |
| defenders' rounds a man, off → on | 134 → 110 | 136 → 208 |
| rounds passed man to man (counts that rose in the replay) | German 128 (15 hand-overs, mostly an MG's assistant to its gunner), US 83 | US 219 (6), German 317 (16) |
| `validate --only`, 4 runs: incapacitated attacker / defender, off → on | 10.8 / 0.8 → 9.8 / 1.2 | 33.2 / 3.0 → 33.8 / 2.8 |
| bands | (none of its own under `--only`) | frontal assaults fail ok → ok; losses ratio ok → ok; US incapacitated in the frontal phase (held out) MISS 3.00 → MISS 2.75 |

What moved it: mostly the economy and the hold (fire only at an enemy seen now, at half the
rate, below 30 rounds; the last 5 held for 50 m), which keep the hedgerow Germans in rounds;
at Lanzerath the US gunners took the rounds of their casualties and fired more. No band
changed status. **Not switched on**: two battles and four runs each are not the panel the
rule must pass (docs/27 §1.4); the panel of the 1944 pack (and 1916, 1973) before and after was
started and cancelled when the queue held 60-110 jobs and the listing job alone had not started
after 15 minutes. The request is in §6.

## 5. What La Haye Sainte would need

Read: docs/43 §16 up to the end of §16.1 only (the slice); none of its numbers is a parameter
here. What its builder can state in the files, so that the ammunition failure comes out of data
and the general rule, not out of a script:

1. **The weapons as the pack has them.** The napoleonic pack's Baker rifle (`bullet_kg` 0.0227)
   and the muskets (Brown Bess 0.0312, Charleville 0.0234) differ in bullet mass, so
   rb-sim `same_round` already refuses rifle men the musket rounds of the Nassauers, the
   1st Light's musket companies if any, and the French dead (OR 27/1 p. 603's "friend or foe"
   works only where the calibre matches). Nothing to add; the builder should check every
   weapon the garrison and its reinforcements carry.
2. **The load on the man**: `spare` per man of the 2nd Light Battalion from a source on the
   KGL rifleman's pouch (not from the battle's account); the sheet's Napoleonic middle value is
   50 (French, C).
3. **The supply table for the army the KGL fights in** (`[doctrine.<id>.supply]` in the
   napoleonic pack; `british` today): casualty-taking and levelling as for any army (the
   practice is attested from 1863 at the latest; for 1815, grade D: "the intervals of the
   struggle" is Chamberlain's), `call_rounds` and the hold as in §2.
4. **No carrier and no reserve inside the farm**, because the record has none: the one cart of
   rifle rounds for both light battalions was in the ditch on the Brussels road (Siborne). In
   the file: a reserve holder and carriers only if the builder puts the cart's place on the map;
   the honest file has none, and then nothing comes, by the rule, without a switch.
5. **The requests going back**: Baring sent officers to the rear five times. The model's call
   reaches only carriers who hear it (§2 "not built"); a request carried by a runner to a
   headquarters behind the ridge is the missing piece (the 1944 runner exists, rb-doctrine
   `messenger`; what it would carry is a `Report::Ammo`, and who answers it is a carrier party
   at that headquarters). For La Haye Sainte it changes nothing as long as the cart is in the
   ditch; it matters for any action where the supply did work (Hougoumont's tumbril, Culp's
   Hill).
6. **The close-order side**: the French columns' cartridges are already counted
   (`regiment` calls), and a man of the garrison who is out is "disarmed" for the giving-up
   rules (docs/31 §9.4); the giving up of the post as a body (I5/I6's `post_gives_up`) is
   what the dossier's end would test.

The drill of one company at a wall (the brief's last item) was not built in this pass (§6).

## 6. What is left

In order:

1. **The panel, then the switch.** `tools/panel run --rev <HEAD with the 1944 table> --runs 4
   --budget-cpu-min 0 --only-pack 1944,1916,1973,1943-pacific` against the same at HEAD (about
   45 CPU-minutes each, docs/27 §5); the 1944 table is ready (§4.3); 1916 and 1973 need their own
   values (FSPB 1914 §33 for the British carriers; no held reserve is sourced for 1916 or 1973,
   so `economy_rounds` there is D).
2. **The rate of fire by order** (I6, infantry doctrine): the drill shows a squad with a target
   in view fires its whole load in five minutes at the doctrine's sustained interval; the
   leader's rate of fire (slow, deliberate, rapid; held for a target worth the round) is the
   missing rule, and the defences of hedgerow and lanzerath run dry within the half hour
   because of it (§1.1).
3. **A request carried to the rear** by a runner (`Report::Ammo` to a headquarters, a carrier
   party there answering) and the delay of an echelon (docs/42 §25.4 `resupply_delay_s`):
   needed for Culp's Hill, Goose Green, Hougoumont's tumbril; not for La Haye Sainte.
4. **The reorganisation's "redistribute ammunition"** (FM 7-10 1949 ¶48): the lines for I6 are
   in the final report of C2: the squad or platoon leader's reorganisation sets a time during
   which `Supply::step` levels at any count instead of `level_below`.
5. **Care:** the decision rule of docs/42 §24.4 rules 2-5 on top of the other session's
   `Act::Carry` (C1's draft in `~/.cache/rb-agents/C2/c1-care.rs`); the litter speed and the
   round trip read in a drill against 1.1 m/s and ≥ 20 min; the aid post's distance as a
   doctrine key replacing the 200 m of docs/17 §7.
6. **La Haye Sainte**: the wall drill of one KGL company (§5) and the scenario, built blind.
7. **Night**: men firing at sounds and muzzle flashes, and area fire on a front at night, so
   that the night rate of docs/42 §25.1 (2-4 times the day's) can come out (§1.1).
