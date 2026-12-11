# 29. Greek hoplites on broken ground (the classical pack)

Started 2026-12-11 (expansion run, docs/27, wave 1, agent E1). The first encounter of docs/26:
"Greek ridge, fifth century BCE". A held-out test of the close-order and nerve models built on
Maida 1806, Hougoumont and Quatre Bras 1815 and Little Round Top 1863 (docs/07, docs/25,
docs/10). Its question: **does a formed body of spearmen stay together on broken ground?**

Pack id `classical` (`data/eras/classical/`). Scenarios `ridge-open` and `ridge-outcrop`
(status `wip`):

```
tools/rbq run -q -- run --scenario ridge-outcrop --seed 1
tools/rbq run -q -- replay --scenario ridge-outcrop --seed 1 --out OUT.json
```

**Authored and representative, not a named battle.** The men, their arms and their drill are the
pack's sourced facts (§2); the ground, the distance, the outcrop, the sizes and the orders are
authored. Every source below is cited from memory (not read for this pack): grade D unless said.

## 1. The encounter

Two bodies of 96 hoplites, 12 files of 8, one per side, identical men and drill. A low ridge (4 m,
crest at y = 100) lies across a 200 x 240 m field. The body "over the ridge" starts 40 m behind the
crest and walks over it (assault to y = 182); the body "on the plain" stands 82 m beyond the crest
(defend). Contact comes after ~2 minutes. `ridge-outcrop` adds one rock, 1.6 m across the advance,
3 m deep and 2.5 m high, just over the crest, square in the path of the two centre files (files at
0.9 m: it divides them; the files beside them pass it clear by ~0.25 m). Same people, orders and
seed in both.

## 2. Claims table

| Claim | Source | Status | Sets |
|---|---|---|---|
| Spear (dory) 2.0-2.5 m, ash, iron head, bronze butt-spike; held overhand at the balance point ~0.9-1.0 m from the butt | Matthew 2012 ch. 1-2; the Met's collection (spear heads, butt-spikes) | attested (memory) | weapons.toml `bayonet_reach_m` 2.2 m (derived: ~1.6 m of shaft ahead of the hand + ~0.5 m of thrust) |
| Shield (aspis) ~0.9 m, wood faced with bronze, 6-8 kg, porpax and antilabe | Schwartz 2009; the Met, hoplite equipment | attested (memory) | weapon mass 8.5 kg with the spear; **coverage not expressible yet** (§5) |
| Panoply ~20-22 kg (helmet ~2, corslet 4-6, greaves ~2, sword ~1, kit) | Schwartz 2009; Krentz 2010 lighter (13-20 kg); Hanson 1989 heavier (23-32 kg) | inferred, contested | roles.toml `[load] equipment_kg` 12 kg + weapon 8.5 kg |
| File interval 2 cubits (~0.9 m), the shield's width | Asclepiodotus 4.1-3 (open 4 cubits, close 2, locked 1); Polybius 18.29 (3 ft a man) | attested for the later phalanx, inferred for hoplites | `file_m` 0.9, `rank_m` 0.9 |
| Alternative: ~1.8 m, room to wield the spear | Krentz 1985; van Wees 2004 ch. 12 (a looser, more fluid order) | contested | named, not run yet |
| Eight deep | Thucydides 5.68.3 (Spartans at Mantinea); Thebans 25 deep at Delium (4.93.4) | attested | `line_ranks` 8 |
| Advance at the walk, in step to the pipes, to keep the order | Thucydides 5.70 | attested | `ordinary_m_s` 1.0 (pace not stated: estimate), `charge_pace_m` 0 |
| Alternative: the run over the last stretch | Herodotus 6.112 (Marathon); Xenophon Anabasis 1.8.18 (Cunaxa) | attested for those battles | named (`charge_pace_m` ~150, `charge_m_s` 2.5), not run yet |
| The leader stands at the right of the front rank | Herodotus 6.111; general Greek practice | attested | the close-order drill's own place for the commanding officer (`CloseOrder::places`) |
| File closer (ouragos) is the last man of the file; no supernumerary rank | Asclepiodotus 2; Xenophon Cyropaedia | attested | no sergeants in the formed body; **no role marks the file leader or closer** (§5) |
| Short pursuit | Thucydides 5.73.4 | attested | `pursue_m` 30 |
| Files break and close up again to pass broken ground | Xenophon Anabasis 4.8.10-13 (a line broken into files to cross rough ground); the obstacle drill of Dundas 1798 and the Règlement of 1791 | attested (drill), inferred for the phalanx | `pass_m` 3 m (§5) |
| Thrust wound chance 0.08 per thrust at a man on guard; 100 J | the bayonet's figure (docs/07); docs/06 §2.3 | authored (carried) | `bayonet_p_wound`, `bayonet_energy_j` |
| Stature ~1.68 m, ~63 kg | Attic skeletal series (memory) | inferred | `[physique]` |
| Nerve thresholds (ROUT_ON 0.9, PIN_FINE on) | the napoleonic pack (tuned on Maida) | carried unchanged (held-out) | `[params]` |
| The ridge, the rock, the distance, the sizes, the orders | — | authored | the scenarios |

## 3. The claim record (docs/18 §7)

**Frozen before the first run** (commit d21d277): the pack as in §2; no rule changed. Only the
staff had to be added to the formed bodies (the formed-body builder needs a unit leader over the
companies, a schema need, not a choice).

**Measures** (from the replay, `tools`-less script kept with the run notes; the advancing body's
front rank): gaps between neighbouring files' front men; the head of each file (its foremost able
man); men more than 3 m behind their place in file; front speed; first contact (a front man within
2.2 m of an enemy); then strikes, wounds and the breaking of a body.

**First result** (seed 1, the rules of d21d277):

| | ridge-open | ridge-outcrop |
|---|---|---|
| front-rank neighbour gap over 1.35 m (1.5 intervals) | 29-35.5 s (on the slope of the ridge), max 1.66 m | from 29 s to contact; max 67.7 m |
| file heads' largest gap | 1.41 m | 4.43 m (32-70.5 s) |
| men > 3 m behind their place in file | 0 | up to 6, until contact |
| at contact (120 s): front spread along the advance / largest gap | 0.10 m / 0.91 m | 68.2 m / 68.2 m (two file leaders left at the rock) |
| contact | 120 s; the waiting body broke at 136 s (95 of 96 routed, 44 gave themselves up); 26 thrust wounds | 120 s; broke at 137 s (94 routed); 32 wounds |
| advancing body routed | 0 | 0 |

What happened at the outcrop: the two file leaders of the centre files walked into the rock and
stayed at its corners for the rest of the run, 68 m behind at contact; the other 14 men of the two
files went round the rock *through the places of the files beside them* (men have no body space:
they pass through each other) and closed up into their own places after it, so the centre files
reached contact led by their second-rank men. Neither "the files part, pass and close up" nor
"the body halts to dress": half of it is a line marching into the rock and stopping, the other
half a crowd that passes through itself. The defining question fails.

**What changed after**, in order:

1. The rock's drawing. A wall is a line with a footprint; movement and routes test crossings of
   the line, the footprint only caps speed. Drawn as one thick segment *along* the advance (seed 1,
   rules of HEAD): the files meet it end-on, no route sees it, and all 16 men of the two centre
   files stop at its end for the rest of the run (largest gap 67.9 m at contact). Drawn *across*
   the advance (the scenario now): the same, 16 men held (front gap 68.4 m at contact). Every
   drawing leaves files stuck: a kernel finding (§6), not changed here.
2. A general rule, passing an obstacle by files (§5, `pass_m`, off in every other pack). With it
   (seed 1, the across drawing): the two centre files part at the rock at ~52 s, each doubling
   behind the file on its own side (largest front gap 7.2 m at 60 s); all 16 men are back in their
   places at 80.5 s (28 s after the rock); the front is dressed (largest gap <= 1.0 m) from ~90 s;
   at contact (120 s) the front's spread is 0.10 m and its largest gap 0.91 m, as on open ground.
   The body did not pause to dress and did not give ground before contact. Contact as before: the
   waiting body broke at 137 s (94 routed, 45 down), 32 thrust wounds.
   Seeds 2-4 (same rules): the passage is the same to the half second (files part 51.5-52 s, largest
   front gap 7.4 m, all men back in place at 79.5-80.5 s, front dressed at contact at 120 s); the
   waiting body breaks at 138-143 s with 93-96 of 96 routed and 14-34 thrust wounds; the advancing
   body loses 3-7 men hurt and none routed. Open ground, seeds 2-4: largest front gap before
   contact 1.08-1.35 m, the same contact. The passage is a drill: almost no variation between seeds.
3. In the viewer (render/, era `classical`): the hoplites carry spears upright and round shields
   in their side's colour; at 60 s the two centre files stand behind their neighbours and the gap at
   the rock is plain; at contact the two bodies walk into each other (no body space).

## 4. What the model can express

- A pack with no firearm loads and runs: the spear is a weapon whose firearm fields say "not a
  missile weapon" and which carries no rounds (capacity 0, spare 0); its thrust is the bayonet's
  strike (`Strike`: reach, interval, wound chance, energy), which already serves the bayonet, the
  sabre and the lance (docs/22).
- The phalanx as a close-order table: intervals, depth, paces, the leader's place, pursuit.
- Files that part round an obstacle, double behind their neighbours and close up again (`pass_m`).
- Nerve: the close-order inputs (formation comfort, shock of friends falling within 10 m, flight
  contagion) with no officer or colour party: they come from the formed body itself.

## 5. What it cannot express yet (and the rules built)

**Built: passing an obstacle by files** (`[doctrine.<id>.close_order] pass_m`, rb-doctrine
`close_order::Formed::pass_by_files`; 0 = off, today's behaviour; on only in `classical`). A man of
the ranks on the march who sees, within `pass_m` ahead of his place in the frame, ground he cannot
cross (a wall he cannot climb, on a map where walls block; the test is the line of his place and
the lines half an interval either side of it) falls in behind the nearest file whose way is clear,
on the side his own file stands from the centre, one body's depth back per file crossed; he moves up
into his own place when the way ahead of it and the way from where he stands to it are both clear.
It is the drill of any close-order infantry (Napoleonic battalions passed obstacles by files the
same way), so it is queued for generalisation: turned on for the napoleonic and 1863 packs, it would
change Hougoumont (walls block there) and nothing on open ground.

Not built (the gaps, in order of what the encounter needs):

1. **Shield and armour by region.** The thrust's wound chance and region table are one for every
   target (`THRUST_REGION_CUM`, 0.08 at a man on guard). A large shield covering the front-left
   (thorax, abdomen, left arm, upper legs) against a strike or missile from the front, a helmet and
   a corslet reducing the energy that reaches head and thorax, greaves the shins: facts of
   equipment for the pack's data, read by the strike and by ballistics alike. Needs a field on the
   man's kit (rb-core, not this wave's to edit): request.
2. **Body space.** Men pass through each other. The pass rule makes the files part *by drill*; a
   man pushed aside by a neighbour, a press of ranks, the othismos (literal shove: Hanson 1989,
   Schwartz 2009; or a figure of speech: Krentz 1985, van Wees 2004) all need persons that occupy
   room.
3. **Rear ranks in the fight.** Only a man with an enemy within 2.0 m in front thrusts (a constant
   in `close_order`, not the weapon's reach); the second rank's spears over the first's shoulders
   (Matthew 2012) and the rear ranks' weight are not modelled.
4. **File leader and file closer as roles.** The nerve model reads leaders by role; the protostates
   and the ouragos are hoplites in this schema, so a file has no steadying man in front or behind.
5. **The contact itself.** The two bodies walk into each other (no body space; the advancing
   body's frame goes to the waiting body's line), and the waiting body broke ~16 s after the fronts met, almost to a man, and
   surrendered. The stress that broke it comes from rules made on 1944 trenches: an enemy within
   30 m frightens a man holding a position (a Defend order; STRESS_ENEMY_CLOSE_RATE, Brécourt) and
   the evidence of being assaulted (STRESS_ASSAULTED_RATE); the attacker feels neither. Between two
   formed bodies of spearmen the waiting one is not in a trench and the advancing one is as close
   to the enemy's spears: a candidate general rule (§7).

## 6. Findings for other streams

- **Walls as obstacles cannot be passed when the destination moves beyond them** (kernel
  `walls.rs`, rb-core `nav`): a man whose place in a moving frame lies just beyond a short
  unclimbable wall stops short of it ("at the wall": `NEAR_M`, `SHORT_M`) and, once the place has
  moved on, does not route round it: he stays (three drawings of the rock, §3). Corners of a closed
  outline also hold men. Crossings are tested against the wall's centre line, so a thick wall met
  end-on is invisible to routing and blocks movement. Request: a route round an obstacle that a
  moving formation slot lies beyond.

## 7. Candidate general rules seen, not built

- Close-assault fear for formed bodies: the trench-assault stress (enemy within 30 m felt only by
  a man holding a position) should weigh what the enemy can do to him and what he can do back; a
  man in a formed body facing spears with his own spear and shield is not a man in a hole facing
  grenades. Evidence here: the waiting body breaks in ~16 s at contact in both variants.
- Strike range from the weapon: the thrust distance in `close_order` (2.0 m) should be the
  weapon's reach (2.2 m for the spear, 1.9 m for the bayonet).
- Close-order comfort from neighbours actually beside him (docs/10): a man whose file neighbours are
  gone (a gap at an obstacle, a file shot away) is not "shoulder to shoulder"; today the comfort is
  a flag of the unit.

## 8. Ledger rows (for docs/28 §7)

docs/28 had another agent's uncommitted rows when this was committed, so these two rows wait here
for the ledger (one queued, one suspect):

| ID | Key | Values | Grade | Source (as given) | Built / fitted on | On / off | State |
|---|---|---|---|---|---|---|---|
| C7 | `close_order.pass_m` (rb-doctrine `close_order::Formed::pass_by_files`): passing an obstacle by files | classical 3 m; every other pack 0 (off: a man walks round to his place through the files beside it) | D | "a few paces, enough to step behind the next file at the walk"; the drill of Dundas 1798 / Règlement 1791 (memory), Xenophon Anabasis 4.8.10-13 | ridge-outcrop seed 1 (docs/29 §3: 16 men held at the rock to contact without it; all back in place 28 s after the rock with it, front dressed at contact) | on: classical; off elsewhere. Identity with it compiled in: maida-1806, hougoumont-1815, little-round-top-1863, drill-cavalry-square seed 1 --limit 200 identical to HEAD apart from timing lines. To generalise: turn on in napoleonic and 1863 and run the panel; Hougoumont (walls block) is the battle it can move | queued |
| C8 | classical `[params]` ROUT_ON 0.9, PIN_FINE 1; `bayonet_p_wound` 0.08 and the thrust region table for a spear against a shield and armour | carried unchanged from napoleonic (Maida-tuned) | T / D | "the napoleonic pack's value, carried unchanged as the 1863 pack did"; "the bayonet's figure" | maida-1806 (held-out on ridge-open/ridge-outcrop: the waiting body breaks ~16 s after the fronts meet, 94-95 of 96 routed, docs/29 §5.5) | classical | suspect (no hoplite source; shield and armour not expressible) |
