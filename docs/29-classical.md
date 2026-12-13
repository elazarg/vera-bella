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

## 9. Contact between bodies: the rules of the second pass (agent M1, from 16:25)

Built as general mechanisms (docs/27 §1.2), each behind a `[params]` switch (off = the rules
as they were, so every other pack is unchanged until measured), on in `classical`, then tried
in `napoleonic` and `1863` on the panel. The classical scenarios stay the held-out test: no
value below was set by looking at them.

### 9.1 The fear of an enemy close, as one rule for a trench and for two lines (proposal, written before it was built)

**What N8 does now** (rb-senses `integrate::enemy_close`, `STRESS_ENEMY_CLOSE_RATE` 0.005/s,
ledger N8, suspect): a man *under a Defend order* gains stress at the rate times
(1 - d/30 m)² for the nearest enemy seen (or placed by his fire) within 30 m; a man under any
other order feels nothing. With it, `STRESS_ASSAULTED_RATE` (0.015/s, N10) times the evidence
that the enemy is assaulting him (men rushing at him, grenades) once an enemy is seen within
30 m: felt by whoever holds that evidence, in practice the defender. Between two formed bodies
this makes the waiting body break 16-20 s after the fronts meet and the advancing one feel
nothing (§5.5): the order, not the situation, decides who is afraid.

**The rule** (`CONTACT_FEAR` = 1). Every man, whatever his order, weighs the enemies close to
him against the friends beside him, from his own beliefs (P3):

- E = sum over the enemies he believes within 30 m (seen in the last 10 s, or placed by their
  fire, as now), not down and not seen turning to flee this step, not on a horse (horse has
  its own rule, `cavalry_fear`), of (1 - d/30)². What they can do to him: many enemies close
  are worse than one; an enemy running away can do nothing.
- F = sum over the friends he has seen in the last 10 s within 30 m, up (not down or
  wounded) and not seen fleeing this step, of (1 - d/30)². What stands with him: the files
  beside and behind him in a formed body weigh almost 1 each; a man alone in a hole has
  none. Not a flag on the unit: a man whose neighbours have fallen or run has a smaller F.
- T = E / (1 + F), at most 3 (a man alone with three enemies at his throat).
- Stress per second: `STRESS_ENEMY_CLOSE_RATE` x T (replacing (1 - d/30)² of the nearest,
  defender only), and the assault evidence term `STRESS_ASSAULTED_RATE` x evidence x min(1, T)
  (being rushed weighs what is rushing him against what stands with him).

For a man alone against one enemy, T is today's (1 - d/30)² exactly, so the rate keeps its
meaning. "Already hurting us or being hurt" is carried by the rules that exist: friends seen
falling near him (`CO_DOWN_SHOCK`, the appraisal's friends down) and the enemy seen going back
(momentum). What he can do back (armed, his reach, a shield) is not in T: it is in the fight
itself (who goes down), which these terms already read; a term for "my weapon reaches him and
his does not" is a candidate, not built.

**Checked against the cases N8 serves now** (what the rule predicts before running it):
- Brécourt's Germans in the trench: two to four men to a gun pit (F 1.5-3) and four to seven of
  Easy Company within 15 m once the team is in (E 1.5-3): T about 0.5-1, today's 0.3-0.7 at
  10-15 m. About the same. The attacker in the trench now feels his enemies too, but sees few
  of them (men below the parapet) and has his team beside him: T small.
- Lanzerath: the US platoon in pits on the crest, the Fallschirmjäger coming up the slope in
  numbers: T for the Americans as today or higher; the Germans see few Americans (in holes)
  and have many friends round them: small.
- raid-1916: the raiders in the German trench are many to the bay; the defenders few and
  apart: defenders T high, raiders low; the shape of today's.
- Hougoumont's wall: the defenders behind the wall in loose order, the French massing at it:
  T high for the defenders as today; the French, in numbers, low.
- Maida's French line broke at 10-35 m under volleys before contact: the volleys' shock
  (`CO_DOWN_SHOCK`) breaks it, not N8. At 20 m both bodies weigh about one enemy in three
  against their own deep ranks: T about 0.3-0.4 for both, a small rise each side (today: the
  British, Defend, feel 0.4 at 12 m and the French nothing).
- Two phalanxes in contact: E and F both large and alike, T about 1 for both sides: the same
  steady fear each side, a few minutes to the break, and the side whose men fall or turn
  first breaks (friends down, friends fleeing, both already rules).

Where it may move a band: Brécourt (the defenders' fear is now graded by the men they have
round them; band missed before) and Lanzerath (the assault's fear on the attackers). Measured
on the panel before it is switched on anywhere but `classical`.

### 9.2 Body space (`BODY_SPACE`; rb-sim `kernel/bodyspace.rs`)

A man on foot, standing or walking, occupies an ellipse `BODY_W_M` (0.5 m) across the
shoulders and `BODY_D_M` (0.33 m; classical 0.45 m with the aspis before the chest) chest to
back, turned to his facing. The kernel's movement step, after every other cap (walls, hulls,
wire, cadence), cuts his step against the men round its end (a grid of 1 m cells rebuilt each
tick; each mover reads 3 x 3 cells):
- **an enemy cannot be walked through**: the part of the step closing on him is dropped (the man
  slides along him into a gap, or stops);
- **a friend can be passed only where there is room**: a friend at rest or on the move is passed
  at `SQUEEZE_M_S` (0.4 m/s: he turns to let the man by), a friend who is himself *pressed*
  (held this tick by an enemy or by a pressed friend) not at all. So a body in contact closes up
  behind its front rank by rank, and its rear ranks cannot pass through its front (the press);
  a man walking back through a line at rest, or a skirmisher through the intervals, goes slowly.
- **who takes no part**: men down, unconscious, out of action or prone (men pass a casualty or a
  man lying in a trench by stepping over him), men on a horse as movers and as obstacles (horse
  against foot stays the cavalry rule: men ridden down per man, refusals at a square,
  docs/22); the 1944 trench (open order, men a few metres apart and often kneeling or prone)
  is not affected while men stand apart; the switch is off in 1944 anyway.
- an open-order section (5-10 m between men) never meets it; a file 0.9 m wide does.

### 9.3 Reach and the fight at the front (`MELEE_REACH`)

The close-order controllers thrust at the nearest enemy believed in front within the weapon's
reach (`Strike::reach_m`: dory 2.2 m, musket and bayonet 1.9 m, rifle and sword bayonet 1.7 m)
instead of a constant 2.0 m. A thrust passes over the shoulder of one friend in its line (within
0.3 m of it), not two (`THRUST_PAST`, kernel arbitration and the controller's own check from
his beliefs): the second rank reaches past the first when the fronts touch, the third does not.
With the bodies' depth as modelled (rank 0.9 m, a man and his shield 0.45 m deep) both the
spear's second rank (0.9 + 0.45 = 1.35 m to the enemy's chest < 2.2 m) and the bayonet's (0.65
+ 0.33 = 1.0 m < 1.9 m) reach: the brief's "the bayonet's does not" is not what the geometry
gives once the bodies touch; a lunge that needs room to step (the bayonet's reach is "lunging")
is not modelled. A man steps into the place of the man in front who falls (the drill's rule,
`Formed::place`, already there); a man held by an enemy slides along him into a gap.

### 9.4 Protection by region (`[protection.<item>]`, rb-core `body::Cover`)

An item covers body regions within an arc about his facing, meets that share of the blows and
missiles reaching them, and takes out of a blade (thrust or cut) and of a missile the energy
it stops: a blow of energy E lands with E x U(0.5, 1.5) (how square it lands) and wounds only
with what is left past every item it meets. The thrust (kernel `musket::strike`) weighs it
before the hit is counted; a bullet or fragment is weighed in the body model
(`rb-effects body::through_cover`). Worn by every man of the pack (per army or role: not yet).
No table = nothing worn, and not one random draw changes (every pack but classical).
The hoplite's: aspis (trunk and left arm from the front, 0.85; legs to the knee, 0.35),
corslet (0.6: two in three men, 70 J), helmet (0.8, 80 J), greaves (0.4, 60 J). The cuirassier's
breastplate (1815) is the next data for it. The steel helmets of 1916 and 1944 are already inside
the wound tables: the head row was fitted to Reister's figures for helmeted men ("helmet-deflected
hits are mostly AIS 2-4", rb-effects body.rs), so a helmet item there would count it twice; it
would need the head row refitted to bare heads first.

### 9.5 Results, mechanism by mechanism (held-out: nothing above was set on these runs)

Seeds 1-4 of both scenarios unless said; measured from replays (`tools`-less script
`contact.py` in the run notes: contact = an able front man within 2.5 m of an able enemy; a side
breaks when half of it is routed or taken; "fight" = contact to the first break).

| Rules (commit) | Contact | Fight at the front | Who breaks | Thrust wounds in the fight (adv / wait) | Where the rout starts |
|---|---|---|---|---|---|
| E1's first result (d21d277) | 120 s | 16-23 s | the waiting body, 8 of 8 (93-96 of 96 routed) | 3-7 / 14-34 | everywhere at once (the bodies inside each other) |
| + body space, reach, contact fear (e68187c), seed 1 open | 119.5 s | 27.5 s | waiting | 11 / 31 | its front rank |
| + protection, thrust past one friend (2dc1034) | 119.5 s | 34-39 s | waiting, 8 of 8 | 2-15 / 8-14 | its front rank |
| + assault weighed by the enemies coming on (this commit) | 119.5 s | 75-111 s | waiting 4, advancing 3, neither by 240 s 1 | 12-28 / 9-26 | the front rank of the side that breaks |

Ablation (ridge-open seed 1, 2dc1034, scratch copies of the pack): without the assault-evidence
term (`STRESS_ASSAULTED_RATE` 0) the advancing body broke instead (203 s); without
`CO_DOWN_SHOCK`, the waiting one at 199 s; without the severity term, at 160 s. The evidence of
being rushed, still felt after the fronts had stopped against each other, was what broke the
waiting body first in every run: the third rule now weighs it by the enemies seen *coming on*,
not by all the enemies close.

Against the bands the sources give (wide; docs/27 §1.5): the fight lasts minutes, long and
stubbornly (Thuc. 5.73.4), not seconds; no source gives a figure (the long pushing of Delium,
Thucydides 4.96; Xenophon's Coronea; the "minute and a half to two minutes" once written here
was the old rule's contact-to-break time, not a source's: docs/57 §3); who breaks follows who loses more, not the order. Still wrong or
unmeasured: losses in the fight are 12-29 % of a body (Krentz 1985 gives ~5 % killed for the
winner and ~14 % for the loser over whole battles, most of the loser's in the pursuit: our runs
end at the break, so the pursuit is not measured, and our "wounds" include light ones); the
rout starts in the front rank, where the men fall and the fear is, not from a wing or the rear
(attested for hoplite battles: the rear ranks and the wings give way first, Thucydides 5.72,
the Spartan left at Mantinea); the press (rear ranks closing up to 0.45 m) happens on the
advancing side only, because only its frame goes on forward; the literal push (othismos) needs
force between bodies, not modelled.

### 9.6 Frame on a grade, and what I2's trench fights ask of the contact rule

**frame_slope** (C12, G2's finding on C1): built, off everywhere. Tried with it on in napoleonic
and 1863 and the Confederate ordinary pace back to Hardee's 1.07 m/s (validate --runs 4):

| Scenario | HEAD | frame_slope on, C1 at 1.07 |
|---|---|---|
| maida-1806 | 6/8 (baseline c7f1270) | 8/8 |
| quatre-bras-1815 | 3/3 | 3/3 |
| hougoumont-1815-wall | 3/4 | 3/4 |
| little-round-top-1863 | 2/6 (breaks 0.75, charges 0.75) | 1/6 (breaks 0.75, never charges) |
| little-round-top-1863-real | 1/6 (breaks 0.50) | 2/6 (breaks 0.00, losses 0.59) |

The slope rule alone does not give back C1: at the drill pace the Alabamians close faster and the
20th Maine breaks on the authored hill as often as before. C1 stays as it is; frame_slope stays off.
(Maida's 6 -> 8 is on flat ground, so it comes from the run-to-run spread, not from the rule.)

**I2's trench evidence** (docs/31 §6.6-6.8) for the contact rule, as it stands:
1. The defender in a bay feels the enemy at the lip or in the next bay: T = E/(1+F) counts every
   enemy within 30 m seen or placed by fire, so a lip 2-8 m off weighs ~0.5-0.9 each against the
   one or two friends in his bay. A grenade burst in his own bay comes through suppression and
   CO_DOWN_SHOCK, not through T.
2. The attacker at the lip feels it less: his team is beside him (F) and the defenders are not
   coming on at him, so the assault-evidence term (weighted by enemies seen coming) is near zero
   for him. This is the asymmetry I2 found necessary, given by the rule, not by a side flag.
3. Surrender when bombed in the bay is untouched (the rule changes only the stress rise; the
   surrender decision is the same code).
4. The rule is off in 1944 and 1916: Brécourt and the raid are unchanged (identity runs).

**A wound's effect on a man's fire** (asked by I2): today only an arm wound changes it
(`Capacities::weapon_handling`: slower reload, wider aim by `ARM_FACTOR`, shorter range, none
below 0.2). A torso or leg wound that leaves him conscious changes neither rate nor aim; his
will rises by `STRESS_WOUND_RATE` only. The medical histories (the British Official History,
Medical Services, Casualties and Medical Statistics 1931; Beebe and DeBakey 1952) give
incapacitation by region and the time to it (shock and blood loss over minutes for torso wounds),
not rates of fire; to model it: bleeding to a slowing of hand and aim as blood volume falls
(the body model already tracks it), and a torso wound's pain as a cut in rate. Not built.

### 9.7 The panel: the contact rules on in napoleonic (and through `base`, in 1863)

`tools/panel run --rev b83a5ee` (HEAD then, plus BODY_SPACE, MELEE_REACH, CONTACT_FEAR on in
napoleonic and 1863), `--runs 4`, against docs/panel/baseline-c7f1270.json: napoleonic bands
21 of 22 against 19 of 22; 2 status changes, both MISS -> ok (maida-1806: sustained melee
0.25 -> 0.00, gap at the break 8.7 -> 26.2 m); none lost; 16 values moved, all inside their
bands (Quatre Bras defender incap 87 -> 119 and the 42nd's colour 0.25 -> 0.00; the cavalry
square's defender incap 27 -> 81 with men ridden down 0.00 -> 0.01; the cavalry line's men
ridden down 0.55 -> 0.38). 1863 and classical have no ready scenario. The two Little Round Tops
(wip, `validate --runs 4`):

| Scenario | HEAD | rules on |
|---|---|---|
| little-round-top-1863 | 2/6: the 20th Maine breaks 0.75 | 3/6: breaks 0.00, losses 0.39, charges 0.75; Alabamians lose 0.83 (MISS), prisoners 0.04, rounds 27/man |
| little-round-top-1863-real | 1/6: breaks 0.50 | 4/6: breaks 0.00, losses 0.40, prisoners 0.08, charges 1.00; Alabamians lose 0.87 (MISS), rounds 26/man |

So the rules stay on in napoleonic (1863 inherits them through `base = "napoleonic"`). What
still misses at Little Round Top is the other side of the same fight: the Alabamians, no longer
breaking the 20th Maine, stay to be shot down and lose 83-87 % (band 20-50 %).

What happened to the things that passed through men (body space on): cavalry riding down still
happens (a mounted man does not occupy ground in the rule, so the ride-down kernel is unchanged:
men ridden down stay in band); skirmishers passing through their own line squeeze through at
0.4 m/s where the line is not pressed and are held where it is (no band on the panel moved
out; not yet looked at in a replay); a casualty occupies no ground;
the 1944 trench is unchanged (off in 1944).

Performance (maida-1806 seed 1, `--profile`, same machine, one after the other): movement 1.1 s
of 334 s kernel time with the rules off, 5.0 s of 328 s with them on (0.3 % -> 1.5 % of the
tick); 0.74 and 0.77 simulated s per wall s (noise: the perceive and integrate stages dominate).
