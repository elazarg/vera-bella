# 16 — Command above platoon: the company commander

Status: first cut (December 2026). Before this, every platoon in a scenario was a force of its
own with its own order and, for a second wave, a timer (`at_s`). Nobody above the platoon
leaders decided anything: in Lanzerath two of the four German platoons lay in the assembly
area for twenty minutes until their timer fired, and each platoon assaulted frontally on its
own. That is unfocused effort, not German doctrine. Some clumsiness is right for a raw
regiment (three frontal assaults hours apart, docs/03 V1); idle reserves are not.

This adds an echelon above platoon: a commander who holds his unit's plan, judges the fight
from what reaches him, and acts through orders that go down the normal order path.

## 1. Shape: echelon as depth (docs/09 WP 2.2, P8/P9)

The company is a node in the composition tree (docs/01 §13a). Its port to the battalion is the
platoon's port one level up: accept an order, report, a position and a strength. This first
model is the **fine** one: a commander person with his headquarters (a second in command, two
runners), his own senses and beliefs, his orders carried by voice or runner. A coarse model
(the company as a parametric atom: plan by parameters, attack as an outcome) is for later and
must agree with this one on the port's outputs (docs/01 §13a, consistency).

The layer (`crates/doctrine/src/company.rs`, `Commander`) is not written for one echelon. It
runs for any leader who holds a plan for his sub-units: orders in his belief addressed to the
units under him. Its sub-units only have to be units with leaders who accept orders and report.
A battalion of companies would use the same layer once a company leader's layer reports upward
as a platoon leader's does. It is idle for every leader without such a plan, so scenarios
without one are unchanged (§6).

Dispatch (`crates/doctrine/src/lib.rs`, `Soldier::step`): `company::holds_plan(obs)` is checked
before the platoon leader's layer. It holds when the man is a leader, has sub-units, and holds
an order addressed to one of them.

## 2. The plan as data

### 2.1 In the commander's head

The plan is what docs/04 §5.1 calls a phase's `tasks`: the orders he gave or will give. It is
held in his belief as ordinary orders, so it is visible in the replay's order trace like any
other order:

| order in his belief | means |
|---|---|
| to his own unit, `Assault { obj }`, `Now` | his mission from above; `obj` is the **point of main effort** (Schwerpunkt) |
| to his own unit, `Rally { at }`, on order | the **rally point**, where the men of a failed attack are collected |
| to a sub-unit, `Assault { obj }`, `Now` | an **assaulting** platoon and its objective |
| to a sub-unit, `SupportByFire { pos, target }`, `Now` | the **base of fire** (or the reserve's covering fire, see below) |
| to a sub-unit, any task, on order | that sub-unit is the **reserve**; the tasks it is held for (a covered approach as `Move`s, then its assault) |

"On order" is `Trigger::OnCode(company::ON_ORDER)`: no whistle or word carries that code, so
the order is never in force by itself. The commander gives it when he decides. A plan order
with `issued_at < 0` was given at the orders group before the start and is already held by the
platoon leader. Any other plan order he sends when the run begins.

Succession: a man who succeeds him holds the plan only if he was briefed (`briefed = true` on
the force gives every man of the headquarters the plan). Otherwise he has no plan and the
platoons go on with the orders they have. That is what happened when a commander fell.

### 2.2 In a scenario file (`[force.plan]`)

A force written out man by man (its headquarters, `echelon = "company"`) whose sub-units are
platoons (`unit = "german_platoon"`, or written out) takes a plan instead of an order:

```toml
[force.plan]
rally = [260, 60]        # where the men of a failed attack are collected (default: the force's at)
briefed = true           # first tasks given before the start (the platoon leaders hold them)

[[force.plan.task]]
unit = "FJ Zug 2"        # a sub-unit's name (or its 1-based index)
role = "assault"         # assault | base_of_fire | reserve
obj = [320, 424]
main_effort = true       # the Schwerpunkt: its objective is the company's (default: the first assault)

[[force.plan.task]]
unit = "FJ Zug 3"
role = "base_of_fire"
pos = [170, 118]
target = [260, 426]

[[force.plan.task]]
unit = "FJ Zug 4"
role = "reserve"
pos = [390, 122]         # optional: covering fire while held back (else the commander picks a place)
target = [330, 426]
# obj = [x, y]           # optional: the objective it is held for (default: the main effort's)
# via = [[x, y], ...]    # optional: a covered approach it takes when committed (a flank)
```

Fire control (§2.3) adds three optional keys to a task:

```toml
phase_line = [[0, 274], [520, 274]]  # assault only: crossing it, its leader fires the lift flare
shift = [260, 500]                   # base_of_fire / reserve with fire: where the fire lifts to
lift_s = 600                         # ... and a time at which it lifts in any case
```

A force with a plan takes no `order` or timetable, and the sub-units named in it take no orders
of their own. Every other force, and `at_s` / `on_code` orders, work as before. The plan is
compiled into the orders of §2.1 by rb-sim `scenario_data::plan`.

### 2.3 Lifting the fire: phase lines, flares, the shift target

Supporting fire lifts on a signal, on a phase line reached, or at a time (FM 7-10 1944; H.Dv.
130/2a: "Feuer vorverlegen", a green star). It is part of the plan:

- every task with a fire position gets a held **lift order**: `SupportByFire { pos, target:
  shift }` (no `shift`: 100 m beyond its target), on the army's `ShiftFire` flare code, or at
  `lift_s`. The commander and (briefed) the platoon leader hold it.
- an assault with a `phase_line` gets a held `Signal { cmd: ShiftFire }` order on
  `Trigger::OnLine`. Its platoon leader fires the flare when he or his men are within 5 m of the
  line or past it, once per order he is carrying out, and only while assaulting or moving.

Phase lines work for any order: `on_line = [[x, y], [x, y]]` on a scenario order is a trigger as
`at_s` and `on_code` are (one of the three). The far side is the side away from where the unit
stands when it gets the order. A unit has reached it when the holder believes that he, his
leader, a man of his unit or a sub-unit's leader is there (seen within a minute; a sub-unit
leader within 3 minutes).

The **flare** is a new comms channel (`Channel::Flare`, rb-comms). It carries a code only, is
fired by a leader (a signal pistol), and is seen by every man within 2 km whose sight line to a
star 60 m up is clear: 0.9 if facing that way, 0.5 if not, times the air's transmittance, smoke
and his vision, halved when he is suppressed, misread 3 % of the time (grade C/D, FM 23-30;
H.Dv. 130/3). The pack gives each army's flare codes (`[signals] flare = [[10, "ShiftFire"]]`
in the doctrine file), the same command names as whistles. Every friend who sees the
`ShiftFire` star lifts his fire 100 m (the command's existing meaning), and a unit that holds a
lift order on that code adopts it.

## 3. What he does (rb-doctrine `company.rs`)

He knows only what reaches him (P3). He knows the men of his company he sees or has seen: their
places, and whether they are down or pinned (`Belief::friends`). Comrades are seen within 60 m
(150 m standing), so once the platoons are out in front he sees little of them: what comes back
past him, and his platoon leaders' reports. He knows the enemy he believes in, and hears whether
it still fires. He gets the reports of his platoon leaders, by voice or runner: a platoon leader
with a superior now passes up `Pinned` when one of his assault squads reports it, the platoon's
`Casualties` when its squads' reported losses have grown by three (at most once a minute), and
`Complete` when his platoon is on its objective (`platoon.rs`). Every report also tells him where
its sender was. Every `update_s` he looks at the fight and judges the attack:

- **the attack**: his men (up, seen in the last minute) within `assault_zone_m` of the
  objective or the enemy;
- **front**: the least distance from one of them, or from an attacking platoon's leader as last
  known (seen or reported, within 180 s), to the enemy; **gaining ground**: the front closed by
  10 m since he last saw it close;
- **break-in**: one of them within `break_in_m` of the enemy, or a platoon reports its
  objective taken;
- **stalled**: men forward and no ground gained for `stall_s` (half that with half of those
  forward pinned, or a `Pinned` report);
- **fallen back**: men of the attack seen going back (each farther from the objective than at
  his last look) to `fallen_back_share` of the attack's strength as he reckons it (his men up,
  times the share of his platoons in the attack); or those forward down to that share of the
  most there were; or half the attacking platoons' leaders known 40 m back from their nearest;
- **bled**: losses in this attack (seen down, or reported) of `losses_share` of its strength;
- **no word**: the enemy at the objective still firing (seen or heard in the last 2 min) and no
  platoon reporting it taken.

He gives every attack `first_look_s` before judging it. Then, in this order:

1. **Reserve to the break-in.** A break-in and a reserve not yet committed: the reserve assaults
   there. This follows H.Dv. 300: the reserve is committed where success shows.
2. **Reserve to keep a stalled attack going** (only with `reserve_to_stalled`; false for the
   1944 German, who by H.Dv. 300 do not feed the reserve into a failing attack). Stalled but neither fallen back nor bled, and a
   reserve in hand: he commits it. It takes its covered approach if the plan gives one or the
   map has one. The approach is found by the platoon leader's terrain survey (`Ground::
   assault_route`) and counts if it is seen from the objective at most `flank_gain` as much as
   the straight line. Otherwise it goes straight at the point of main effort.
   With **no word** `stall_s` after the first look, the reserve goes in as well: he cannot see
   the attack, but he hears it has not got in.
3. **Break off and reorganise.** Fallen back, bled, stalled for twice `stall_s`, or no word
   twice `stall_s` after the first look, with no reserve left: every platoon in the attack is ordered to rally at the rally
   point. Their leaders collect the men (`Rally`: the squad leaders go there shouting "rally",
   and men follow). He goes to the rally point himself.
4. **Renew.** After at least `reorganise_s.0`, once no more men have come in for a minute (or
   after `reorganise_s.1` in any case), the rallied platoons assault again with what is left.
   The base of fire is put back on the objective. On the last attempt the reserve goes in with
   them, at the main effort. After `attempts` attacks he holds what he has (`Defend` at the
   rally point).

The base of fire lifts once per attack, at the first of: the `ShiftFire` flare seen since the
attack began, an attacking platoon's leader known past its phase line, the lift time (first
attack only), or the front within `shift_m` of the enemy. He re-orders the base (and the reserve,
while not committed) onto its shift target, else the enemy farthest from our men, else 100 m
beyond. When he renews the attack he puts them back on their first fire orders. The reserve gives covering fire while
held back (`reserve_fires`). It fires from the place the plan gives or from the nearest place
the terrain survey finds that sees the objective (`Ground::support_position`). He stays at his
command post during the attack (where the scenario puts his headquarters, central to his
platoons: from beside a flank base of fire his runners took minutes to reach the far platoon, or
never did), and stands at the rally point while the company reorganises.

Orders go down as any order does (`next_send`): by voice to a platoon leader within reach, else
by one of his runners (the `Messenger`s of his headquarters, not reused within 90 s), else he
walks to the platoon leader if he is within 120 m, else he waits for a runner. A new order to a
platoon voids the older ones not yet delivered. A refused runner or an undelivered order is tried again. A new
acting platoon leader (succession) gets the order again.

### 3.1 Fire past friends (`individual.rs`)

Every firer (not only the base of fire) now holds fire past friends he believes in, which takes
the beaten zone and the burst's spread into account (FM 23-55 1940 and H.Dv. 130/3 on overhead
fire: not over troops nearer than ~30 m below the line at the target, nor into a lane around
them; grade C for the rule, D for the figures). Beyond 40 m (nearer, the kernel's own cone
check applies), a friend stops the shot if he is in the firer's lane (automatic 2 m + 0.02 per
m, aimed 1.5 m + 0.012 per m) at or up to 30 m (automatic) or 10 m (aimed) beyond the aim, or
short of it where the line passes less than 2 m + 0.01 per m above the ground at him.

Comrades out of sight are not forgotten: a man last seen moving, and not down, is presumed
anywhere along his heading since then at 1 m/s up to 300 m (for 10 minutes), and to either side
of it by 0.05 m/s up to 25 m. This is what a base of fire knows of an assault 150-300 m out,
which it cannot see (comrades are seen within 60 m, 150 m standing); without it, every
fratricide hit at Lanzerath was a base MG or rifle firing along the line of an assault 150-320 m
ahead.

### 3.2 Runners (`messenger.rs`)

A runner goes straight to the addressee if he sees him, else to his believed place. Not finding
him there, he goes among the nearest groups of men of other units he believes in, within 250 m,
each once, to see from there (the asking itself is not modelled: what the men there know of the
addressee is not passed to him by word). Then he
follows the addressee's last heading, or the direction he was sent in, in legs of 50, 100, 150
m. After 4 minutes he goes back to his own leader and reports the order undelivered
(`Report::Unable`); the sender re-sends it (a minute later he searches again if still holding
it). Under fire he moves in 20 m rushes from cover to cover, 3 s down between; he crawls when
pinned. Before, he stood at the believed point.

### 3.3 Covered approach for a renewal

When a frontal attack has failed and he renews it, he looks for a covered approach to the
objective or to either end of the enemy line he believes in (at least 40 m from the objective),
from the rally point, on the map as he believes it (`Ground::survey`, `assault_route`). The best
route whose exposure is at most `flank_gain` of the straight line's is taken: the platoons go by
it as `Move`s, then assault. The reserve's commitment uses the same search. Otherwise they go in
frontally as before.

### 3.4 Doctrine data (`[doctrine.<id>.company]`)

The numbers are doctrine parameters, `data/eras/1944/doctrine/german.toml`, each with unit, grade
and source. Packs without the table get the same values as defaults
(`CompanyDoctrine::default`).

| key | 1944 German | grade | what |
|---|---|---|---|
| `update_s` | 5 s | D | how often he re-reads the fight |
| `first_look_s` | 180 s | D | an attack's time before it is judged |
| `stall_s` | 120 s | D | no ground gained: stalled |
| `pinned_share` | 0.5 | D | share forward pinned: stalled |
| `fallen_back_share` | 0.4 | D | those forward down to this share of the most: fallen back |
| `losses_share` | 0.4 | D | losses of this share of the most forward: bled |
| `break_in_m` | 30 m | D | a man this close to the enemy: break-in |
| `assault_zone_m` | 200 m | D | who counts as the attack |
| `shift_m` | 80 m | D | the base of fire lifts off ground this close to our men |
| `reorganise_min_s`, `reorganise_max_s` | 300, 600 s | D | time to reorganise before a renewed attack |
| `rally_radius_m` | 60 m | D | gathered at the rally point |
| `attempts` | 3 | D | attacks before he holds (Lanzerath saw three) |
| `reserve_fires` | true | D | the reserve gives covering fire while held back |
| `reserve_to_stalled` | false | C | the reserve also goes in to keep a stalled attack going (H.Dv. 300: no) |
| `flank_gain` | 0.5 | D | a covered approach worth taking |

Sources for the principles (grade C: they are the doctrine's, read from the translated texts,
and paragraph numbers were not checked against the German):
- H.Dv. 300/1 *Truppenführung* (1933): the attack has a point of main effort with the most fire
  behind it; the reserve is the commander's means of influencing the fight, committed where
  success shows or at the Schwerpunkt, never fed piecemeal into a failed attack; a failed attack
  is renewed only after reorganising and fresh fire preparation.
- H.Dv. 130/2a, *Ausbildungsvorschrift für die Infanterie, Heft 2a: Die Schützenkompanie*
  (1941/42): the company attacks with its machine guns as the base of fire, assaulting platoons,
  and a platoon held back.
- FM 7-10, *Rifle Company, Rifle Regiment* (1944), and FM 100-5 (1944) for the US table
  `[doctrine.us.company]` (grade C for the principles, D for the figures): the support platoon
  is used to exploit success or to envelop, not to reinforce a frontal failure
  (`reserve_to_stalled = false`); it may support by fire while held (`reserve_fires`);
  envelopment is preferred to the frontal attack, so a covered approach is taken more readily
  (`flank_gain` 0.7 against the German 0.5); supporting fires lift as the assault nears the
  objective. The other values are the German ones, as estimates: nothing in FM 7-10 gives the
  times. No 1944 scenario has a US company plan yet, so the table is not exercised.

## 4. Lanzerath (fit by feel, docs/12 §2)

The German side is now one company, "2./FJR 9": a headquarters (commander, second in command,
two runners) at the centre of the start line and four FJ platoons. Zug 1 and Zug 2 assault the
west and east halves of the wood edge (Zug 2 the main effort). Zug 3, the base of fire, fires
from the fold crest from the start. Zug 4, the reserve, gives covering fire from the east end of
the fold. The rally point is behind the fold. Zug 3 and 4 start in their fire positions, so the
commander's picture of where their leaders are is right when he first sends a runner (from the
assembly area 40 m back they moved off it, and the runner searched the empty assembly area). The
US side is unchanged.

Before: HEAD 5facda1 (four platoon forces; Zug 1 and 2 at once, Zug 3 and 4 on `at_s = 1200`).
After: this commit. Replays of seeds 1-6 (before) and 1-10 (after), 30 min. "Engaged" is the
share of the German men up who fired or closed on the objective by 10 m in the 2 minutes; waves
are the times a platoon leader adopted an Assault (the reserve committed, or a renewal):

| | before | after |
|---|---|---|
| engaged share, 2-min bins 0-30 min | .16 .43 .40 .34 .25 .17 .09 .06 .07 .07 .70 .74 .79 .76 .63 | .38 .68 .63 .58 .47 .38 .35 .30 .27 .22 .21 .21 .22 .22 .26 |
| attacks | Zug 1+2 at 0, Zug 3+4 at 1200 s by the timer (every run) | Zug 1+2 at 0; renewed in 9 of 10 runs, 1.7 renewals per run |
| first renewal | (none: the second wave is the timer's) | median 880 s (750-1450) |
| second renewal | | median 1580 s (1350-1730), in 7 runs |
| defender held (10 runs, `rb run`) | 10/10 | 10/10 |
| German / US incapacitated, mean | 40.7 / 11.1 (ratio 3.7) | 30.7 / 9.8 (ratio 3.1) |
| German fratricide hits per run | 2.5 | 9.7 |

The fight now looks like the sources' account: two platoons go in under the fire of the other
two, are stopped 150-200 m short of the wood edge, fall back to the fold. The commander sees men
coming back and gets the platoons' losses, calls the attack off and rallies them behind the
fold, and sends them in again 5-10 minutes later with the base of fire back on the objective. No
platoon idles: the uncommitted ones fire from the first minute.

Bands (validation.toml): `attacker_fails` 0.8-1.0 holds (1.0). `attacker_defender_losses` 4-100
fails at 3.1, as it did before at 3.7. The US lose about as many as before; the Germans lose
fewer, since fewer of them walk into the open at once, and a third of their losses are now their
own base of fire's overhead fire on the assaulting platoons (§7). The band is for the whole day
(92 to ~15), and these 30 minutes see two or three attacks, not the day's.

Tried and dropped:
- The base of fire and the reserve on the flanks, firing obliquely on the ends of the wood edge:
  fratricide fell to 5.9 per run, but the US broke in 3 to 8 runs of 10.
- The reserve committed to a stalled attack, and when no word came: the reserve went in at
  ~300-450 s, and the US broke in up to 8 runs of 10. H.Dv. 300 is against it anyway
  (`reserve_to_stalled = false`).
- Commander's post beside the flank base of fire: his runners took minutes to reach the far
  platoon or never did.

### 4.1 Fire control (lift on a phase line, fire past friends, runners, flank)

Zug 1 and 2 carry a phase line 200 m short of the wood edge (y = 224); Zug 3 lifts onto
[260, 500] and Zug 4 onto [330, 500], 75 m into the wood. The line is set by rule, 200 m short of
the objective, the same in hedgerow-company.

Before: 422551e/6456f52. After: this work. `rb batch` (seeds from 1, 30 min) and `rb validate
--runs 24`; the replay signs (engaged share, waves, flares, lifts) from replays of seeds 1-10 at
1 Hz (`rb replay --hz 1`, the same script for both).

| | before | after |
|---|---|---|
| frontal assaults fail, validate 24 runs (band 0.8-1.0) | 1.00 | 0.88 |
| German / US incapacitated, validate mean (ratio; band 4-100) | 29.5 / 10.0 (2.93) | 36.2 / 9.6 (3.76) |
| German fratricide hits per run, batch | 12.8 (rifle 5.0, MG 42 7.8; 6 runs) | 1.2 (24 runs) |
| same, replays (counted per hit record) | 12.7 | 5.8 |
| engaged share, 2-min bins 0-30 min (replays) | .44 .73 .70 .66 .36 .22 .15 .10 .09 .08 .07 .09 .11 .14 .17 | .37 .72 .55 .39 .27 .19 .19 .27 .28 .31 .27 .26 .28 .29 .33 |
| new assaults after the first (replays, platoon leaders adopting an Assault) | 0.4 per run | 0.9 per run |
| flares fired per run | (none) | 2.6: the two assault leaders at ~140-230 s, and on renewals |
| base of fire lifted (Zug 3 and 4 adopting the lift order) | never by signal | every run, 40-50 s after the flares |
| covered approach taken on a renewal | (not modelled) | 0 of 10: the pasture has no fold or hedge the survey accepts |

At the 150 m line the attack broke in more often (attacker success 0.25 over 24 runs, 0.33 over
12): with its own base of fire no longer hitting it, the assault reached the wood edge in
strength. With the line at 200 m it broke in 0.125 (24 runs). The base of fire now lifts within a
minute of the flares; the fire then falls into the wood behind the US line, and the US fire on the
last 200 m is unsuppressed, as happened.

Tried and dropped: a lift 100 m short (attacker success 0.33, 12 runs).

The loss ratio rose from 2.93 to 3.76 and still misses the band (4-100, the whole day's). Other
1944 bands that moved (validate, 24 runs, before -> after): hits under 300 yd 0.79 MISS -> 0.81
ok; small-arms rounds per hit 106 -> 78 (band 75-300: men hold fire past friends); rifle
Ph/P(hit) highest 102 -> 73; Singling US mediums lost 4.17 -> 4.04 (MISS), Germans who gave
themselves up 3.88 -> 3.67 (MISS); Brécourt German incapacitated 6.0 -> 5.3, loss ratio 0.87 ->
0.73 (both MISS before and after); raid party back out 0.46 MISS -> 0.58 ok. The others moved by
less than 0.1 of their value. Not refitted on any of them.

Still fratricide: men of an assaulting platoon hitting their own men within 10-40 m (inside the
kernel's own cone check), and base fire on men who moved out of their presumed corridor.

## 5. Held out: hedgerow-company

No existing attack scenario has more than one platoon on a side, so the check is a new one,
`hedgerow-company` (status wip), on the hedgerow map: the US platoon of `hedgerow` defends the
wall, and a German company of three platoons (trained) attacks it. 1. Zug assaults (main
effort), 2. Zug is the base of fire, 3. Zug the reserve with no fire position given (the
commander picks one from the terrain survey). Nothing was tuned on it.

Seeds 1-6: the US held 6/6. German lost 6-14 men, US 11-20 of 41. The reserve picks its own
fire position ~340 m from the wall and fires from 30 s. The commander calls off the attack at
~520 s and renews at ~720 s. His rally orders by runner mostly arrive late, so the renewal is
seen as the base re-tasked rather than a new assault. The reserve is never committed: no
break-in, and the third attack (with the reserve) falls after 30 minutes. It looks reasonable for
one platoon against a dug-in hedge, though too cautious for a 3:1 company.

### 5.1 Fire control, held out

The 200 m rule puts the 1. Zug's line at y = 900; 2. Zug lifts onto [300, 1175]. It was not tuned
on this scenario. `rb batch --runs 24`: the US held 24/24 (6/6 before); German fratricide 2.7 per
run before (6 runs), 1.6 after (1.8 with the line at 150 m); US incapacitated median 16 before (6
runs), 13 after; German 13 before, 9 after. The assault leader fires the flare late (1080-1450 s
in replays, when he reaches the line) and the commander's lift on the front closing comes
earlier. In replays at the 150 m line, one in six took a covered approach on the renewal (a `Move` adopted at 1036 s).
No refit was needed.

## 6. Bit-identity

`rb fingerprint` of this build against 5facda1 (the start): 36 scenarios × seeds 1-3, 300 s: only Lanzerath differs (3 of 108 runs), all others IDENTICAL. The plan layer
runs only for a leader who holds a plan. A platoon leader passes `Pinned` and `Casualties` up
only when he has a superior, and none had one before.

Fire control (this work), `rb fingerprint` against 6456f52, 36 scenarios × seeds 1-3, 300 s
(`SignalPlan::flare` is cut from the digest as other added fields are): 78 of 108 IDENTICAL.
The 30 that differ are scenarios where men fire past friends beyond 40 m or send runners:
approach, bocage, brecourt, counterattack, hedgerow, kommerscheidt, lanzerath, singling,
drill-tank-he (3 seeds each), cqb-team-supported (2), raid-1916 (1). The fire check is meant to
change behaviour. Drills without a friend in the line of fire, the relays, the march, meeting
and Maida are IDENTICAL.

Fratricide hits per run, all sides, `rb batch --runs 6` before -> after (with the 150 m line):
hedgerow 1.0 -> 0.6, bocage 1.7 -> 0.9, counterattack 0.2 -> 0.7, lanzerath 12.8 -> 1.4,
singling 12.0 -> 15.2 (vehicle MGs and grenades, not covered: §7), kommerscheidt 6.2 -> 6.9,
brecourt 2.1 -> 1.3, meeting 0.5 -> 0.5, raid-1916 1.1 -> 1.3. Six runs: differences under ~1
are noise.

## 7. Gaps

- No coarse company model yet (P9): the company is always run fine.
- The commander reads his platoons from the men he sees and three reports (`Pinned`,
  `Casualties`, `Complete`). Platoon leaders do not yet report position, ammunition or "falling
  back" on their own, and he does not ask them. A comrade is seen within 60 m (150 m standing),
  so a commander with field glasses sees far less of his attack than he should.
- Fire past friends is a doctrine-side rule over believed friends (§3.1). Vehicle weapons
  (`platform.rs`) do not use it: Singling's MG fratricide did not fall (gpmg 3.2 -> 4.8 hits per
  run, 6 runs each; grenades 5.8 -> 7.3, not touched by this). A man out of sight is presumed
  along one straight heading; one who turned is not covered.
- The phase line is a scenario's, set by a rule (200 m short of the objective). Nobody chooses
  it from the ground, and the flare is the only lift signal (no runner or telephone to the base).
- A runner who searches does not ask: men he passes do not tell him where the addressee went
  (beliefs are not shared by word). He reports "not found" with `Report::Unable(MsgId(0))`, a
  reserved id.
- The covered approach is taken only from the rally point and to the objective or the ends of
  the believed enemy line. At Lanzerath there is none (0 of 10 replays); the US table's
  `flank_gain` (0.7) is not yet exercised by any scenario.
- No company weapons (heavy MGs, mortars) in the 1944 organisation tables. The base of fire is
  a rifle platoon's three MG 42.
- The plan is the scenario's. A commander does not yet make his own plan from an order and the
  map, as the platoon leader does (`PlatoonLeaderPlan::make_plan`). That is the next step for
  battalion orders and for the US side.
- Without a covered approach, a renewed attack goes in where the first did. Shifting the main effort to a weaker part of
  the enemy line is not modelled.
