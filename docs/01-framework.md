# Vera Bella: simulation and control framework

Draft 0.3 · 2026-12-07 (adds P8, P9, section 13a, calibration method in 14)

This document fixes the era-independent skeleton: what exists in the simulated world, how time advances, how anyone (human or AI) is allowed to influence it, and where logistics and force generation attach. It stops short of the tactical models themselves (ballistics, perception, wounding, drills). Those belong to the next document, the platoon engagement, and must fit the interfaces defined here.

## 1. The game in one paragraph

A real-time strategy game presented as a top-down sprite battlefield in the C&C tradition, running on an entity-level combat simulation of the kind used in military operations research. Soldiers are individuals with bodies, nerves, skills and kit rather than hit points. The player is one person in a chain of command: they see what that person sees and has been told, and they can make happen only what that person could make happen, by the means of communication that person has. Armies are institutions that must be raised, trained, fed, armed, repaired and evacuated by units that exist on the map for that purpose.

Nearest neighbours, for orientation: Close Combat and Combat Mission (individual soldiers, no health bars), Command Ops and Scourge of War (orders through a delayed chain of command), Radio Commander (knowing only what you are told), Foxhole (logistics as play), and the professional constructive simulations (Janus, JCATS, OneSAF, COMBATXXI). None of them combines all three commitments, and none spans eras.

### Scope and a person's interpretation

Wars are the near-term subject. A historical name, date, result and description belong to
the scenario or its observers. Shared simulation code should be able to describe a person
waiting for a reply or handing over responsibility without consulting a global `war` flag.
The exercise in [the guided relay](59-project-review.md#one-event-three-accounts) works
with three people and nobody opposing them.

Today there is a single assumed context, so it takes **zero bits** to represent. If a
decision eventually depends on whether someone thinks “I'm in the middle of a war”,
represent that interpretation among the alternatives that person considers. The same
event could mean an exercise to one person and a real emergency to another. Specify how
each learned it, what would change their mind, and which choice depends on it. Until a
case needs the distinction, leave it implicit.

## 2. Invariants

Every later design decision is tested against these.

| # | Invariant | Consequence |
|---|---|---|
| P1 | **No abstract state.** Every stored quantity on a simulated thing is physical or measurable, with a unit and a source. | No hit points, no "morale bar" as a primitive. Unit strength, readiness and supply level are derived summaries. |
| P2 | **No input without a body.** Every command enters the world as an act by one simulated person. | The player cannot do anything their person could not do: no orders to units outside their authority, no message without a channel, no knowledge without a source. |
| P3 | **Truth is private to the kernel.** Controllers receive observations and beliefs, never ground truth. | Fog of war is epistemic, not a visibility mask. The AI cannot cheat by construction. |
| P4 | **Human and AI are interchangeable.** Both drive a person through the same interface. | Any seat can be held by either. A run with no humans is a valid simulation; several humans in one hierarchy is co-op. |
| P5 | **Era is data.** The engine knows bodies, terrain, energy, projectiles, messages, items and organisations. | A legion and a rifle platoon differ in data packs (equipment, organisation, doctrine, signal codes), not in code paths. |
| P6 | **Outcomes emerge and are checked.** Inputs are sourced measurements; historical outcome statistics are validation targets, not inputs. | No "rifle does 12 damage". If casualty rates come out wrong, a model is wrong, and the fix is in the model. |
| P7 | **Deterministic and headless.** Same build, scenario, seed and inputs give an identical event log. | Replay, after-action review, Monte Carlo calibration, lockstep multiplayer. Rendering is a client. |
| P8 | **Everything is refinable.** Every simulated thing is a node in one composition tree (army → … → squad → person → body, kit → weapon → …). A node is seen by its parent only through a port; any model of that node, from a parametric atom to a composite of finer nodes, can be swapped in. | A vehicle can start as one atom and later become hull, engine, gun and crew without its platoon noticing. The army is a system of systems at every scale. |
| P9 | **Fidelity follows attention.** Each node's model is chosen at run time by a fidelity policy: finest around human seats and wherever opponents can interact, coarse elsewhere. | Scale is planned for from the first line of code; switching fidelity conserves declared invariants. |

## 3. How the real-world layers map onto the simulation

| Real-world layer | What it covers | Where it lives |
|---|---|---|
| Techniques and procedures | How a soldier or crew performs a task: a rush, a crawl, a fire command, clearing a stoppage, dressing a wound | Skill-executed actions in the kernel; leaf actions of drills |
| Tactics | Arranging elements against the enemy and the ground: formations, fire and movement, overwatch, envelopment, defence in depth | Controller decisions; drill methods that decompose a task among sub-elements |
| Doctrine | The codified "how we fight" of one army at one time | Data pack: organisation tables, drill library, formations, signal codebooks, order templates, planning factors, command style |
| Planning | Estimate, orders, control measures, signals, rehearsal, contingencies | Plan objects produced before contact, at a cost in time; carried in subordinates' heads |
| Operations | Sequencing engagements, reserves, lines of communication | Higher seats and their staffs; coarser simulation tier |
| Strategy and institution | Raising, training, equipping, sustaining; campaign aims | Ledger tier: camps, depots, hospitals, workshops, the campaign clock |
| Communication | Shouts, horns, standards, runners, wire, radio | Comms system: messages are simulated things that travel, fail and can be overheard |

## 4. Architecture

```
 ┌───────────────────────────────────────────────────────────────────────┐
 │ Clients      seat UI (RTS view)   observer   after-action   batch CLI │
 ├───────────────────────────────────────────────────────────────────────┤
 │ Controllers  human (via seat UI)  │  AI (doctrine interpreter)        │
 │              Observation ─────────▶ [Act]        one per person       │
 ├───────────────────────────────────────────────────────────────────────┤
 │ Kernel       clock · scheduler · RNG streams · state store · event log│
 │ Systems      environment · perception · comms · cognition ·           │
 │              arbitration · movement · engagement · effects ·          │
 │              physiology · organisation · sustainment · force gen.     │
 ├───────────────────────────────────────────────────────────────────────┤
 │ Data         equipment · organisation · doctrine · codebooks ·        │
 │              terrain · scenarios        (every value carries a source)│
 └───────────────────────────────────────────────────────────────────────┘
```

### 4.1 Kernel contract

- The kernel is a pure step function: `(state, acts) → (state', events)`. No rendering, no wall clock, no I/O.
- The only way to change the world is an `Act` issued by a controller on behalf of the person it drives. Editor and sandbox commands exist as a separate, explicitly flagged input class; a run that uses them is marked non-canonical.
- Randomness comes from counter-based streams keyed by (seed, system, entity, event index), so results do not depend on iteration order, and two runs that differ in one parameter share all unrelated random draws (common random numbers, which makes A/B comparison far cheaper).
- Everything that happens is appended to the event log: shot fired, round arrived, message sent, heard, misheard or lost, wound inflicted, order accepted or refused and why. Replay is re-simulation from (scenario, seed, acts). Statistics, after-action review and validation all read the log.
- A canonical run is fully described by `(build, data pack hashes, scenario, seed, timestamped acts)`.

### 4.2 Time

A hybrid clock: a fixed tick (100 ms at the finest tier) for continuous processes, plus an event queue with sub-tick timestamps for discrete ones (a round leaves the muzzle, a round arrives, a transmission ends). Each system declares its own period and entities are staggered across ticks: perception a few times a second, physiology once a second, supply accounting once a minute. Wall-clock speed (pause, 1×, n×) is a client matter the kernel does not know about.

### 4.3 One tick

1. **Environment**: light, weather, ambient noise field, smoke and dust.
2. **Comms delivery**: messages whose transmission has ended reach, partly reach, or miss their receivers; runners hand over what they carry.
3. **Perception**: each person's senses against the world produce percepts (seen, heard, felt).
4. **Cognition**: percepts and received messages update each person's belief state and stress. An order that enters a belief here is logged as adopted; one overheard and rightly ignored is not.
5. **Controllers**: every controller reads its observation, and all observations are built from the same post-cognition world before any act is applied. No controller sees the effect of another's act from the same step, whatever the roster order.
6. **Arbitration**: the proposed acts are checked against body, nerve, skill and authority, and started, degraded or refused, in a fixed order: (a) claims on another person (a messenger taken to carry a message) go to the most senior billet, ties to a seeded draw; (b) the actor's own body (move, posture, facing, reload, treatment); (c) speech, one utterance per person at a time, unless he breaks off the one in progress; (d) weapons, whose effects on the men they hit wait until every weapon act of the step is resolved.
7. **Action resolution**: movement, firing (creating projectiles), speaking and signalling (creating messages), handling items, work tasks.
8. **Effects and physiology**: impacts and blasts become wounds and damage; bleeding, fatigue, consumption advance.
9. **Organisation**: casualties vacate billets; succession and reorganisation proceed.
10. **Commit**: events are logged, including each controller's reason when it changes and every refusal with its reason (verbose logs).

Steps 3 to 6 run at the perception period (every 0.5 s), the others every tick. A message is delivered when its transmission ends, so it is integrated at the next perception step, in the same tick if that tick is one.

### 4.4 Space

Continuous positions in metres over a heightmap, raster layers (surface, vegetation density, trafficability) and vector features (walls, buildings, roads, water). Line of sight and line of fire are queries against this, with posture and height taken into account; concealment is accumulated along the line rather than being a yes/no. Ground scale is true. That has a visual cost the client must absorb: at a zoom wide enough to show a rifle engagement, a soldier at true scale is a pixel or two, so sprites are drawn oversized at wide zoom while positions stay exact.

## 5. What the framework models

This table describes the intended records at every scale. The current engine implements
battlefield people, platforms, mounts, terrain, communications, and organisation. Supply
lots and the institutional systems in §12 are part of the longer-term design. See the
[README](../README.md) for the current feature and scenario map.

| Thing | State instead of hit points |
|---|---|
| **Person** | Anthropometry; wounds (body region, mechanism, severity) and the functional capacities they leave (consciousness, mobility, use of each arm, sight, hearing); blood loss over time; fatigue, sleep debt, hydration, nutrition; stress and suppression; skills; what they carry and its weight; what they believe |
| **Vehicle, crew-served weapon** | Components with functional states, giving mobility, firepower and catastrophic kills rather than a damage total; fuel; ammunition by type; wear and failures; crew are persons |
| **Animal** | A simplified person: load, fatigue, fodder and water, wounds, panic |
| **Projectile, blast, fragment** | Mass, velocity, drag; a trajectory resolved against terrain, cover and bodies |
| **Item / lot** | Type, quantity, mass, volume, condition; always located in a container (a pouch, a cart, a depot, the ground) |
| **Structure, fieldwork** | Materials and thicknesses per face, giving cover and penetration; damage by section; capacity |
| **Message** | Content, sender, channel, time and place of emission; propagates and can fail |
| **Organisation** | Units, billets, command links. A unit has no physical state of its own: it is a roster, its billets, its orders and its cohesion |

Three terms carry the control model:

- A **unit** is a node in the organisation tree (team, squad, platoon, century, battery, supply column, training company).
- A **billet** is a position in a unit with a role and authority: leader, second-in-command, machine-gunner, signaller, standard-bearer, medic, quartermaster. Billets define who may order whom and who succeeds whom.
- A **seat** is a person driven by a human controller. Every other person is driven by an AI controller.

Units stop functioning the way real ones do: individuals cease to act as a group, through casualties among leaders, accumulated stress, exhaustion or loss of communication. There is no strength threshold at which a unit "breaks" (the historical record does not support one either; cf. Clark, ORO-T-289, 1954).

## 6. The control framework

### 6.1 Controllers

```rust
trait Controller {
    fn step(&mut self, obs: &Observation) -> Vec<Act>;
}

struct Observation<'a> {
    time:     PerceivedTime,       // as this person can tell it
    body:     &'a SelfView,        // own condition and kit, as felt
    percepts: &'a [Percept],       // what the senses delivered since last step
    inbox:    &'a [Receipt],       // what this person understood
    belief:   &'a BeliefState,     // this person's persistent picture of the world
    billet:   &'a BilletView,      // superior, subordinates, standing orders, current plan, signal codes
}

enum Act {
    Body(BodyAct),                 // move, change posture, aim, fire, reload, use item, treat, carry, mount
    Say { channel: ChannelId, to: Addressee, msg: Message },
    Attend(AttentionAct),          // observe a sector, study the map, plan, write an order: occupies attention for a time
}
```

The observation type is the enforcement point for P3: a controller is never handed anything else.

The kernel keeps the original delivery (`Received`) for perception. The AI and a seat get
the same `Receipt` containing the understood content, reception time and quality, and an
explicit header. Sender, affiliation, channel, addressee and emission time are currently
assumed recognizable. The controller must get any location from its own evidence. The
initial locations in memory depend on the [scenario briefing](11-scenario-authoring.md#2-template).

The type restricts what a controller reads; the code that builds the observation decides whose
knowledge each field is (review 938cc52 §1). Every field is the person's own: his body and kit as
felt, what his senses delivered, the messages that reached him, his beliefs, and a billet view
built from the briefed roster (units, their succession lists and roles) and his beliefs. Who
leads another unit, which of its men can still act, and which runners are within call come from
his friend marks and from the successions reported to him; a successor's first report upward is
"I have command" (`Report::Command`). If the speaker previously reported being wounded,
listeners who understand the later claim can still recognize that person as leader of the
named unit. They remember the wound. The reports are compared by when they were spoken,
so a delayed message or a fresh sighting of the same person cannot reverse their order.
A subsequent wound report or seeing the speaker down can change the decision again.
See [the La Fière handover](research/judgment/succession/README.md).

The kernel's succession rule determines whether a person takes command.
It waits until that person believes those ahead of them are out. The action menu is part of
the observation too: an act is a request (§6.2), and a refusal reveals only what he could see (a
runner within call; comrades within 40 m, believed ones beyond). The check is a pair of worlds
that differ in one remote fact: his observations and choices must be identical until something
he perceives or receives differs, and the difference must trace to that receipt
(`crates/sim/tests/observations.rs`). Known remaining truth in the observation: the true map
unless the terrain rules turn believed maps on (docs/09 D9), the crew state inside his own
vehicle (seen from inside), and message ids (a running count of utterances, used only to pair a
reply with its message). Comrades reach the percepts only through a sense (fixed 2026-12-10,
docs/23 §1): heard within 20 m, seen with a sight line, placed where they spoke, or reported;
before, every comrade within 60 m (150 m upright) was given with his true position and fall
whatever the sight line.

With [personal maps](61-personal-maps.md) enabled, the shared starting layout, observations
of later edits and reports about places are distinct sources. Learning about one place
must leave unrelated places unchanged. In particular, delivery of an old message cannot
grant knowledge the speaker acquired in the meantime.

The [witness exercise](62-witnesses.md) separates a named witness from the person
speaking. The witness and observation time travel in the words and can be lost.
A second voice repeating an account adds a speaker. It supplies a second observation
only when the speaker describes one. Two different names alone cannot establish
that their observations were independent.

### 6.2 Three layers inside one person

| Layer | Owned by | Examples |
|---|---|---|
| Reflex and physiology | Kernel, always | Flinching, going to ground under close fire, freezing, collapse, flight past a stress threshold |
| Skill execution | Kernel, from the person's skills and condition | How well a shot is aimed, how fast a reload goes, how quietly a man moves, how accurately a message is relayed |
| Decision | Controller (human or AI) | What to do: where to go, whom to engage, what to order, what to report |

The player supplies decisions; the person supplies body, nerve and skill. An act is a request. A player seated in a pinned-down lieutenant can ask him to stand up and run, and arbitration may answer no. This is P2 applied to the player's own person.

### 6.3 Selecting a unit

Selecting a unit means taking its leader's seat. From there the player has exactly that leader's repertoire:

- act with their own body (move, observe, fight);
- address the people they command, through a channel that currently reaches them;
- report to and request from their own superior, who may be an AI and who gives the player orders in turn;
- spend attention on planning.

In the client this still looks like an RTS: pick a subordinate squad, pick a task, click the ground. But the click compiles to a `Say` act carrying an order, which takes time to transmit, may not arrive, is interpreted by the squad leader, and is carried out by the squad's own drill. The player then sees the order's status (sent, acknowledged, under way, reported complete, or silence) instead of immediate obedience. Seated in a single rifleman, the player controls a single rifleman.

Doctrinal rule of thumb for what a seat is offered: orders one echelon down, awareness two echelons down. A leader can physically shout at anyone in earshot, so skipping an echelon is possible, and has the real cost of cutting across the intermediate leader's own plan.

### 6.4 Moving between seats

The player's own memory cannot be reset when they change seats, so free movement leaks knowledge between people who never spoke. Seat policy is therefore a scenario setting:

| Policy | Rule | Use |
|---|---|---|
| Locked | One seat for the whole scenario | The game as intended; multiplayer |
| Chain | Any seat at or below the player's appointed command | Default. Lets the player step down to do a job personally; the vacated seat reverts to AI and keeps executing the orders in force |
| Free | Any seat on the player's side | Sandbox, teaching, debugging |

A separate **observer** view shows ground truth and accepts no acts. It is for analysis, replay and development, and for after-action review, where belief and truth are played back side by side.

### 6.5 Authority, compliance, succession

Whether an order is acted on depends on the receiver: was it received and understood (channel, noise, skill), does it come from someone with authority over this billet, is it feasible given what the receiver believes, and is the receiver in a state to comply. Outcomes are comply, comply late, comply in part, query back ("say again", "unable"), or ignore. Each is logged with its reason, so a subordinate's behaviour can always be explained afterwards.

When a billet's holder becomes a casualty, the successor takes over only after learning of it and taking stock, and inherits whatever the predecessor passed on. A platoon whose leader dies silently behind a hedge keeps executing a dead man's last order for a while.

## 7. Knowledge

Each person holds a **belief state**, maintained by the cognition system from that person's percepts and received messages only:

- contacts: estimated kind, number, position with error, time last observed, source (own eyes, or reported by whom), confidence;
- friendly picture: where own and neighbouring elements were last known to be, their last reported condition;
- own orders, plan and signal table;
- terrain knowledge (a map, a guide's description, or only what has been walked).

Consequences:

- The seat UI draws the belief state, not the world. Friendly icons sit where they were last reported, with their age shown. An enemy seen four minutes ago is a mark four minutes old.
- Reports upward are how a commander's picture is built. They arrive late, are wrong in honest ways (over-counting under stress, position error), and stop when the reporter is dead or out of contact.
- Misidentification, fratricide, surprise, deception and getting lost need no special rules. They are differences between belief and truth.
- Every panel in the UI is someone's report. Ammunition state is what the squad leaders last told the platoon sergeant. At higher seats, the logistics board is the product of a staff section, with its delays and errors.

## 8. Communication

Each transmission that starts gets a global ID for logging and replies, plus a sequence
number local to the sender. Reception draws use the seed, sender, sequence and listener,
with separate tags for different uses. A refusal consumes neither number. Interrupting a
transmission leaves its number spent. This changes which draws a seed selects compared
with builds through `b1f8c9f`. Compare fixed histories separately from runs in which
changed decisions can feed back into later events.

A message is created at a place and time by a `Say` act and propagates through a **channel**. Channels are defined by data:

| Property | Meaning |
|---|---|
| Medium | Acoustic, visual, physical carrier, wire, radio, data link |
| Reach | A function of emitter, environment and receiver: ambient noise for sound; light, smoke and line of sight for visual; terrain masking for radio |
| Codebook | The set of message templates the channel can carry: its bandwidth |
| Duration | Time to transmit, growing with message size; the sender is occupied meanwhile |
| Addressing | Directed, or broadcast to everyone in reach, the enemy included |
| Contention | A shared half-duplex net carries one speaker at a time |
| Reliability | Probability of reception; probability of garbling into a different valid message |
| Prerequisites | Equipment, operator, line of sight, power, the receiver's attention |

Receivers matter as much as senders. A man under fire does not see a hand signal; a leader on the radio cannot take a second call. Acknowledgement is itself a message: until it returns, the sender does not know.

A speaker has one voice. He cannot start a second utterance (voice, whistle, or briefing a runner) while one is in progress, shouted or not: he waits, or he breaks the first off, and its listeners get only the part already said (under a quarter of it nothing usable, under half a garbled message, else at best a partial one). A voice order given in combat is a short fragmentary order of 10 to 20 words (15 in M1, about 6 s spoken or 7.5 s shouted; grade D); the full order belongs in a briefing before contact. A man given an order by name acknowledges it, or asks for it again if he could not make it out, when the sender is within reach of a short report.

Channels across eras (reach is qualitative here; the values are data with sources):

| Channel | Carries | Typical failure | Needs |
|---|---|---|---|
| Voice, spoken or shouted | Short commands from the drill vocabulary | Battle noise, distance | Nothing |
| Whistle, horn, trumpet, drum | A handful of pre-arranged codes | Noise, wind, a dead signaller, similar enemy calls | Signaller billet, instrument |
| Hand and arm signals | The doctrine's fixed set | Darkness, smoke, receiver not looking | Line of sight |
| Standards, flags, flares, smoke, beacons | A few codes; "rally here" and "follow" by position | Dust, fog, wrong time of day | Bearer billet or pyrotechnics |
| Runner, courier, dispatch rider | Anything: verbal (lossy), written, a marked map | Killed, lost, slow | Messenger billets, mounts or vehicles |
| Orders group, face to face | A full order, questions, back-brief | Pulls leaders from their units and gathers them in one spot | Co-location, minutes |
| Field telephone | Full voice | Wire cut by shelling or traffic; time to lay | Signal unit, wire stock |
| Radio voice net | Full voice, one speaker at a time | Range, masking, batteries, congestion, jamming, interception | Sets, operators, batteries |
| Data link | Structured tracks and orders | Electronic attack, outage, trust in stale data | Terminals |

Two consequences drive most of the gameplay.

**Bandwidth shapes command.** A trumpet cannot say "wheel the third cohort left and take them in the flank". It can say "code 4". What code 4 means is fixed beforehand in the plan. So complex action under low-bandwidth communication must be arranged in advance, when leaders can still be gathered and spoken to at length, and bound to signals. Once battle is joined the commander is down to a few codes, his own voice and whoever he can send on a horse. That is why pre-battle deployment and reserves decide ancient battles, and it comes out of the channel model with no special rule.

**Training substitutes for communication.** A drilled unit reacts to events without being told. The more a unit has trained together, the less command traffic it needs and the less it degrades when communication fails. This is the mechanical link from the training camp to the battlefield.

Signals are events in the world. Anyone in reach perceives them, so interception, direction-finding and false signals come for free.

## 9. Orders, reports, plans, doctrine

### 9.1 Orders

An order is structured data with the shape real orders have:

```
Order #17    from: 1 Platoon leader    to: 2 Squad leader    via: runner    issued 09:14
  task      SUPPORT BY FIRE
  purpose   suppress the enemy at OBJ OAK so that 1 Squad can assault from the east
  where     position SBF-1 (stone wall); sector from TRP 1 to TRP 2
  when      occupy now; open fire on my signal, or at once if 1 Squad is engaged
  control   shift fire west on GREEN FLARE; cease fire on three whistle blasts
  limits    sustained rate; keep a third of ammunition for the reorganisation
  report    when in position; ammunition state at cease fire
```

- **Task** is a verb from the doctrine's tactical task list (attack, defend, support by fire, seize, clear, screen, delay, withdraw, move, resupply, evacuate).
- **Purpose** is the "in order to". It is what lets a subordinate act sensibly when the task as given has become impossible, and how much latitude they take is a doctrine and leader parameter, which is the difference between detailed command and mission command.
- **Control measures** are geometry: objectives, routes, boundaries, phase lines, sectors, target reference points, limits of advance.
- **Triggers** bind actions to times, events or signals.

The order a channel can carry is limited by its codebook. A full order like the above needs a runner with a written message, a face-to-face briefing, or airtime on a radio. A hand signal carries one verb and a direction.

### 9.2 Reports

Reports are the same kind of object flowing upward: contact (size, activity, location, time, equipment), situation, ammunition-casualties-equipment state, casualty evacuation request, supply request. Doctrine says when they are due; whether they are sent depends on the leader's attention and survival.

### 9.3 Plans

A plan is a set of orders to subordinates sharing control measures, a signal table, a timeline, and branches for foreseen contingencies. Producing one costs the planner's time, and briefing it costs the subordinates' time. Real procedure appears as mechanics:

- Reconnaissance before planning improves the belief state the plan is built on.
- The one-third/two-thirds norm (keep a third of the available time, leave two thirds to subordinates) is what AI commanders follow; a player who plans for too long sends squads into the attack unbriefed.
- A back-brief catches misunderstanding before it matters. A rehearsal raises the unit's proficiency for that specific plan.
- A subordinate who missed the briefing, or a replacement leader, holds an incomplete plan and may read a signal wrongly.

### 9.4 Doctrine as data

A doctrine pack contains:

- organisation tables (units, billets, equipment issue, succession);
- the drill library: methods that decompose a task into subtasks assigned to billets and sub-elements, with preconditions and triggers (a hierarchical task network). "Squad attack" becomes a base of fire by one team, a covered approach by the other, shift and lift on signal, assault, reorganise and report;
- formations and movement techniques;
- signal codebooks and report formats;
- planning factors: march rates, frontages, ammunition loads, consumption rates. Real staffs plan with such tables (the US Army's was FM 101-10-1). AI commanders plan with them too, and the kernel then decides what actually happens. The gap between the two is where plans fail;
- command style: how detailed orders are, how much initiative subordinates take, where leaders place themselves.

AI controllers are interpreters of this data at three depths: the individual (immediate actions, a few times a second), the small-unit leader (choosing and running drills, on events), and the commander with a plan (terrain analysis, courses of action, on events and at leisure). All use the same order language the player uses. Each decision logs the drill chosen and the beliefs it rested on.

### 9.5 Life of an order

A 1944 rifle platoon, the player seated as platoon leader, no radio below company:

```
09:14:05  Platoon leader sees muzzle flashes at the treeline. Own percept; contact marked, ±30 m.
09:14:20  Player picks 2 Squad, SUPPORT BY FIRE, the stone wall. Compiles to Order #17.
          2 Squad leader is 70 m away under fire: voice will not carry, he is not looking this way.
          The client offers: runner, or go yourself. Player sends the runner.
09:14:25  Runner receives the order verbally (5 s; a long order may lose detail), sets off.
09:14:58  Runner arrives, delivers (8 s). Squad leader accepts.
09:15:06  Squad leader shouts to his team leaders (voice, 10 m). Drill "occupy support position" runs.
09:15:50  Squad in place. Squad leader sends the runner back: "in position".
09:16:25  Platoon leader's picture of 2 Squad updates. It is 35 s old on arrival.
```

A second-century legion, the player seated as the commander:

```
Commander decides to commit the second line.
  → tells the trumpeter beside him (voice, 2 m).
  → trumpeter sounds code 4. It carries to the nearest cohorts over the din.
  → centurions who hear it, and were briefed that code 4 means "second line advance",
    order their men by voice; the standards move.
  → soldiers follow the standard and the men beside them.
  → cohorts out of earshot see their neighbours go; doctrine says conform. They follow, late and ragged.
  → the far flank, in the dust, sees and hears nothing and stands until a rider reaches it.
```

Same engine, same message and order objects, different data.

## 10. Friction

Nothing in the framework adds a "friction penalty". It accumulates from mechanisms that each have a real counterpart:

| Source | Mechanism |
|---|---|
| Delay | Transmission time, travel time of carriers, time to understand and brief |
| Loss and error | Unreceived and garbled messages, relays that degrade content |
| Ignorance | Stale and wrong beliefs; navigation error, more so at night and without maps |
| Fear | Stress from close fire, casualties nearby, isolation; offset by training, cohesion and leaders present |
| Exhaustion | Energy cost of load, slope and pace; sleep debt; heat |
| Materiel | Stoppages, breakdowns, flat batteries, cut wire |
| Attention | One leader, one thing at a time |

The human-performance layer deserves a note because it carries most of the realism. Weapons on a range are far more effective than weapons in battle. Field trials and historical analysis put the gap at an order of magnitude or more, mostly from human behaviour under fire (Rowland, *The Stress of Battle*, 2006). The design models weapons from engineering data and puts the gap where it belongs, in stress, suppression and participation, and does not scale weapon effectiveness down by a constant.

## 11. Effects without hit points

Detailed in the platoon document. The framework fixes only the chain and its hand-offs, each of which has a body of real method behind it:

```
detect → identify → decide to engage → aim → fly → strike → penetrate → wound → incapacitate → care → outcome
```

- Detection and identification are probabilistic in range, exposure, contrast, movement, light and observer state (the target-acquisition literature: Johnson criteria and successors).
- Aim error is a distribution depending on skill, posture, support, fatigue, stress, time taken and target exposure.
- Flight is a point-mass trajectory with drag, resolved against terrain and cover.
- Penetration is projectile against material: cover, body armour, vehicle plate.
- A wound has a body region, a mechanism and a severity (on a scale mappable to the Abbreviated Injury Scale), and reduces functional capacities, at once and over time. Incapacitation follows the approach of military casualty-assessment models (Kokinakis and Sperrazza 1965; ORCA).
- Care is a race against time, mostly against bleeding (Eastridge et al. 2012): self-aid, buddy aid, medic, evacuation. Outcomes are returned to duty, evacuated, died of wounds, killed.
- Near misses are not nothing. They are the main input to suppression.

Melee uses the same body, wound, fatigue and stress models with different strike mechanics, which is what lets P5 hold. In pre-gunpowder combat fatigue and nerve dominate, and most killing happens after one side breaks.

## 12. Sustainment

Sustainment is not a resource counter. It is three flows moved by units that exist on the map, have organisation tables and billets, run drills, can be attacked, and can be sat in by the player.

```
 MATERIEL    source ──▶ depot ──▶ forward dump ──▶ unit trains ──▶ the man, the gun, the vehicle
             (road/rail/port head, factory, or the countryside)

 PEOPLE      manpower ──▶ training camp ──▶ replacement depot ──▶ unit
             unit ──▶ aid post ──▶ field hospital ──▶ back to duty, or out of the army

 INFORMATION status and requests go up, allocations and schedules come down, by the comms of section 8
```

### 12.1 Materiel

- Everything consumable is an item lot with mass and volume in a container with a capacity: ammunition by type, water, food, fodder, fuel, batteries, medical stores, spares, wire, arrows and javelins.
- Consumption is a by-product of simulated activity. Firing spends rounds. People need water and food as a function of exertion and climate. Animals need fodder. Vehicles burn fuel per distance and per hour and accumulate wear.
- A soldier's load is the sum of what he carries, and it costs him: energy expenditure as a function of load, slope, surface and speed (Pandolf et al. 1977), hence speed and fatigue. Doctrinal load limits such as FM 21-18's are planning factors, not enforced caps.
- Movement of supply is physical: carrying parties, pack animals, carts, trucks, on routes with real travel times. A convoy is a unit on the map. Interdiction, congestion and mud need no special rules.
- Pre-industrial armies add foraging: the countryside is a supply source that depletes, varies by season, and must be collected by detached parties. Pack animals eat part of what they carry, which bounds how far an army can go from its depots (Engels 1978). That bound should emerge, not be set.
- Push or pull is a doctrine choice: scheduled delivery of standard loads, or delivery on request. Requests are messages and can be late or lost like any other.

### 12.2 Casualties and repair

- The medical chain is a sequence of facilities with capacity, staff and stores, connected by evacuation assets. Time to treatment changes outcomes. Carrying a wounded man takes others out of the fight.
- Maintenance is the same shape for materiel: recovery, workshops, spares, time.
- Prisoners and stragglers consume escorts and rations.

### 12.3 Force generation

Replacing the RTS barracks:

- A recruit is a person with untrained skills. A **training camp** is a facility with capacity, cadre (instructors are experienced soldiers who are therefore not at the front), a curriculum (data: stages, durations, skills taught, ammunition and fuel consumed in training) and time.
- Individual skills rise along learning curves with diminishing returns. Cutting a course short yields soldiers who shoot and move worse, by the same models used in battle.
- Collective proficiency belongs to a unit: how well this squad runs this drill, built by training together and by shared operations, diluted by replacements. Cohesion likewise.
- Raising a unit means allocating recruits, cadre, an equipment set and time. Equipment comes from stock or production at the source.
- Experience improves skill, but sustained combat wears men down (Swank and Marchand 1946), so rotation and rest are part of force management.

Training takes weeks and a firefight takes minutes. That mismatch is handled by the tiers of section 13, and by the campaign structure: battles are short windows of fine-grained time inside a coarse campaign clock.

## 13. Resolution tiers

One world, one roster, three fidelities of dynamics.

| Tier | What is stepped | Step | Where |
|---|---|---|---|
| Entity | Every person, vehicle and projectile individually | 0.1 s | Wherever opposing forces could perceive or hit each other, and around any human seat |
| Element | A team, squad or convoy moves as one body along a route. Fatigue, consumption and wear are still booked per person and per vehicle, with closed-form updates | 1–60 s | Marches, convoys, units at rest or at work out of contact |
| Ledger | No spatial simulation. Rates applied to rosters and stockpiles | Minutes to hours | Training, depots, hospitals, production, strategic movement |

Rules:

- The persistent record is always per person and per item lot. Only the dynamics change tier, so roster, wounds, loads and stocks are conserved across transitions by construction.
- Element to entity places individuals deterministically from the unit's formation and seed. Entity to element collapses positions and keeps everything else.
- The entity tier is the reference. Coarser models are fitted to Monte Carlo runs of it and tested against it.
- Combat is resolved only at the entity tier for now. Aggregated combat, needed once battles outgrow what the entity tier can afford, is deferred; when it comes it will be a statistical surrogate fitted to entity-tier runs.

## 13a. Composition and refinement (P8, P9)

Section 13's three tiers are one instance of a general rule.

**Node, port, model.** Each node type declares a *port*: the interface its parent may use. A platoon uses a squad's port (position estimate, frontage, accept an order, report, effective fire it can deliver, casualties); it never reads the squad's soldiers. A squad uses a soldier's port; a soldier uses a weapon's port (fire, reload, malfunction, mass). A *model* implements a port at some fidelity. An atom model holds a few parameters; a composite model holds child nodes, each with their own model, and computes the port from them.

**Record and state.** Every node keeps a persistent *record* (identity, roster, item lots, wounds, skills, mass) shared by all its models, plus model-local *state* that a model may throw away. Swapping a model rebuilds state from the record: `disaggregate(record, coarse_state, rng) → fine_state` and `aggregate(record, fine_state) → coarse_state`. Each port declares its *conserved invariants* (headcount by condition, item quantities, mass, energy spent, last known position), and the harness checks after every switch that they hold.

**Fidelity policy.** A scheduler assigns a fidelity to every node each policy period (say 5 s), from:

- distance to any human seat and that seat's sensor and communication horizon;
- whether opponents could perceive or engage it within the look-ahead (a conservative bound: max detection range plus distance moved in the period);
- a scenario budget (entity count, CPU time per tick).

Hysteresis prevents flapping. Refinement happens *before* an interaction can occur, so a coarse model never has to resolve contact. A node not yet modelled finely enough for that is forced up, and the policy logs it.

**Consistency.** Coarse models are fitted to Monte Carlo runs of the finer ones and tested against them: the same scenario run at both fidelities must agree on the port's outputs within tolerance. A new refinement is accepted only with that test.

**Rules learned in M1** (each found by the consistency test, `rb lodcheck`):

1. *Decisions are never coarsened.* A coarse unit's leader keeps running his full controller; only body acts are replaced, and his own movement decisions steer the element. An element that reads its orders directly ignores triggers (it marched before the whistle).
2. *Independent tasks detach.* A member doing something the element does not represent (a runner carrying a message) is simulated individually while his unit stays coarse.
3. *Coarse dynamics carry the record, not a template.* The element moves its members rigidly; it does not snap them to formation slots, and refinement keeps posture and layout. Otherwise a defensive line collapses into a column on aggregation and stands up on refinement.
4. *Refinement before interaction* holds by policy distance (refine at the 1200 m detection bound plus look-ahead, 1284 m; coarsen beyond 1484 m; 120 s quiet), checked by the test, not assumed (docs/05 §11).

**What this is not.** Refinement is not optional detail added for looks. The finer model is the reference; the coarser one is a fitted, tested approximation that exists to make scale affordable.

## 14. Data and validation

"Real-world statistics" are of very different quality, and the framework records which is which.

| Grade | Kind | Examples | Quality |
|---|---|---|---|
| A | Engineering measurement | Mass, muzzle velocity, rate of fire, fuel consumption, armour thickness | Good |
| B | Trials and controlled studies | Hit probability against range, detection times, march rates, metabolic cost of load | Good under trial conditions |
| C | Derived from combat records | Casualty rates, rounds per casualty, wound distributions, combat degradation | Sparse, noisy, often disputed |
| D | Informed estimate | Most pre-modern quantities; anything reconstructed | State the reasoning |
| T | Tuned | Calibration parameters with no direct measurement | Kept few, named, in one place |

Every parameter is a record, not a bare number:

```toml
# schema illustration; values are placeholders until entered against the cited source
[rifle.m1.muzzle_velocity]
value = 853.0
unit  = "m/s"
grade = "A"
source = "TM 9-1005-222-12"
note  = "M2 ball"
```

Method:

1. **Model from A and B.** Mechanisms take engineering and trial data as inputs.
2. **Validate against C.** Combat-record statistics are targets with tolerance bands. Where a figure is disputed (S.L.A. Marshall's ratio of fire is the famous case), the target is a wide band or is dropped.
3. **Tune only T**, and only to close the gap to C through the human-factors layer.

Validation is automated in three rungs, run as statistical tests over many seeds:

- component: ballistic tables, march rates, energy cost, detection ranges, each against its source;
- engagement: ammunition expended per casualty, casualty causes and locations, suppression, duration, against operations-research findings;
- vignette: well-documented small actions re-run many times. The historical result should lie inside the distribution, not necessarily at its centre.

Calibration method for the T parameters. The entity tier is discrete and branching (detections, hits, nerve states, drill phases), so gradients of a run with respect to a parameter are zero almost everywhere, and smoothed estimators over thousands of chained events are biased or noisy. The fine simulation is therefore not differentiated. Instead:

- the T parameters, deliberately few, are calibrated black-box on common random numbers: Bayesian optimisation or CMA-ES on paired seeds, and, because grade C targets are bands, simulation-based inference (ABC) or history matching, giving a posterior over parameters, not a single value;
- paired finite differences on common random numbers supply sensitivities at low variance;
- coarse models and emulators (element tier, ledger tier, any future aggregated combat) are fitted *to* Monte Carlo runs of the entity tier; these may be differentiable (parametric curves, small networks, Gaussian processes) and fitted by gradient descent, with the fine simulator as data generator;
- smooth components (drag, Pandolf, bleeding, detection hazard, analytic hit probability) are calibrated directly against their grade A/B sources.

Fidelity rule: each mechanism is modelled at the lowest fidelity that reproduces its validation target. A point-mass trajectory that matches the firing table is enough. Monte Carlo needs thousands of runs, so the entity tier has a speed budget: a platoon engagement should run at least 100× real time per core, headless.

## 15. Client consequences

The visuals come later, but the framework already constrains them:

- The map shows the seat's belief state, with age and confidence drawn. Only the seat's own field of view is live.
- The order composer offers what the chosen channel can carry. With only a horn available, the player gets the horn's codes.
- Issued orders are tracked: sent, acknowledged, under way, reported, or silent.
- True ground scale with oversized sprites at wide zoom. Continuous zoom from one soldier to the theatre, since the "base" (depots, camps, hospitals) is real and far behind the fighting.
- Pause and time compression in single-player. Whether orders can be composed while paused is a realism option.
- After-action review plays belief against truth, with each subordinate's logged reasons.

## 16. Implementation shape

Recommended: a Rust workspace with the kernel as a library that has no I/O, a command-line harness first, and a debug viewer before any real client.

```
crates/
  kernel     clock, scheduler, RNG streams, state store, event log, snapshots
  world      terrain, weather, light, sight and fire queries, routes
  model      persons, kit, weapons, projectiles, wounds, physiology, stress, vehicles
  c2         organisation, billets, orders, reports, plans, channels, belief
  doctrine   drill interpreter, AI controllers
  sustain    items, containers, supply network, medical chain, maintenance, training
  data       schemas, loaders, units of measure, provenance
  harness    run, replay, batch Monte Carlo, statistics, validation suites
  viewer     observer view for development; grows into the seat client
data/        eras/<era>/{equipment,organisation,doctrine,codebooks}/, sources
scenarios/
docs/
```

Reasons for Rust: control over determinism, speed for Monte Carlo, type-level enforcement of the truth/belief boundary, and a WebAssembly route to a browser client. Determinism is promised for the same build on the same platform first; bit-exact results across platforms are a later goal, kept reachable by confining floating-point-sensitive mathematics to one module.

## 17. Risks

| Risk | Why it matters | Mitigation |
|---|---|---|
| Subordinate AI quality | The player cannot micro-manage around a bad squad leader. The AI is the game | Drills are data, tested in the harness. Every decision is logged with reasons. Under the Chain policy the player can step down and do it personally |
| Disputed calibration data | Grade C figures vary by source by large factors | Wide bands, sources recorded, the T parameters kept few and visible |
| Waiting | Real command involves long stretches of nothing | Time compression; the planning phase as play; stepping down a seat |
| Scope across eras | Each era needs equipment, organisation and doctrine research | One era to a playable slice first, then a second early to test P5 before the engine hardens around the first |
| Perception cost | Sight queries between all pairs dominate the entity tier | Staggered updates, spatial indexing, cached visibility. Measure at the first milestone |
| Tier consistency | Coarse and fine models can disagree | Per-individual records always; coarse models fitted to and tested against the entity tier |

## 18. Sequence

| Step | Content | Tests |
|---|---|---|
| M1 | Platoon against platoon at the entity tier: one terrain patch, small arms, perception, stress and suppression, wounds, voice, hand signals, whistle and runner, a handful of drills, harness and observer viewer | P1, P3, P6, P7 |
| M2 | Seat client: belief map, order composer, order tracking, after-action review | P2, P4 |
| M3 | Second era data pack at the same scale (a century or maniple), with melee | P5 |
| M4 | Support weapons, indirect fire, vehicles with component damage | |
| M5 | Tactical sustainment: ammunition resupply, casualty evacuation, the platoon sergeant and company trains as real billets | |
| M6 | Company and battalion; element tier; staffs | |
| M7 | Ledger tier: depots, lines of communication, training camps, the campaign clock | |

This is the original sequence. Era packs, vehicles, scheduled indirect fire, company
command, and the Element tier arrived ahead of the live seat. Observer-directed fire,
tactical sustainment, and the Ledger tier remain growth work. See the
[growth plan](18-growth-plan.md) for current status.

## 19. Decisions (settled 2026-12-07)

1. First era: 1944 rifle platoon, as the initial calibration set only (plentiful data). The target is any time and place in history; era-specific facts (weapons, doctrine, drills, comms, wound data) live in data with provenance, not in the kernel or generic controller code.
2. Default seat policy: Chain; Locked is the intended way to play.
3. Implementation language: Rust.

## Sources named above

- Clark, D. K. (1954). *Casualties as a Measure of the Loss of Combat Effectiveness of an Infantry Battalion.* ORO-T-289.
- Eastridge, B. J. et al. (2012). "Death on the battlefield (2001–2011)." *Journal of Trauma and Acute Care Surgery* 73(6).
- Engels, D. W. (1978). *Alexander the Great and the Logistics of the Macedonian Army.*
- Kokinakis, W. and Sperrazza, J. (1965). *Criteria for Incapacitating Soldiers with Fragments and Flechettes.* BRL Report 1269.
- Pandolf, K. B., Givoni, B. and Goldman, R. F. (1977). "Predicting energy expenditure with loads while standing or walking very slowly." *Journal of Applied Physiology* 43(4).
- Rowland, D. (2006). *The Stress of Battle: Quantifying Human Performance in Combat.*
- Swank, R. L. and Marchand, W. E. (1946). "Combat neuroses: development of combat exhaustion." *Archives of Neurology and Psychiatry* 55(3).
- US Army. FM 21-18 *Foot Marches*; FM 101-10-1 *Staff Officers' Field Manual: Organizational, Technical, and Logistical Data*; FM 7-8 *Infantry Rifle Platoon and Squad* and successors.

Citations here identify where a method or finding comes from. Specific values enter the data packs only when checked against the source itself.
