# 18. Growth plan: battles, eras, aspects

**Current priority, 15 December 2026.** New gameplay waits for positive agent reviews of sensible behavior across multiple runs of the held-out battles. See the [review record and remaining cases](research/judgment/README.md). Use new seeds to investigate concerns. Historical outcomes and numerical bands serve as context only.

See the [proposed computational budget and role sequence](69-real-time-design.md) for
how the current simulator, dispatch exercises and planned seats can share one clock.

What to add next and in what order, decided on 2026-12-09. The method is docs/12: fit the
current battles, add the next one with the parameters frozen, and judge whether the result is
"reasonably possible". Adding a battle is not an attempt to re-enact it. This plan draws on an
external planning pass (Codex, `tmp/DIVERSIFICATION-*.md`, at `4cd2430`). Everything from that
pass that we keep is restated here, because `tmp/` is scratch space.

## 1. Adopted

| Item | Why | Exit check |
|---|---|---|
| **Hougoumont, 18 June 1815** (wood, orchard, walled farm): a bounded episode at company to battalion scale, 10–30 min | Held-out test of the Napoleonic model fitted on Maida, in enclosed ground for the first time | Maida's parameters frozen. Record what carried over and what did not. Write a few wide, sourced bands. Where the formed-body model cannot express the fighting, record it as a gap; that is a result, not a failure |
| **Kommerscheidt roster reconciliation** | The scenario has its infantry at half strength and its tanks at full strength. It cannot be nested in a larger formation as it is: scaling everything by one factor would count the vehicles twice | A strength reconstructed from a dated return, with attached, absent and uncertain men kept apart |
| **A live seat** on the message-relay scenario (docs/01 P2, P4) | Human and AI must be interchangeable. Building the seat early keeps the interfaces honest | See §3 |
| **Claims tables** for every new case | Keeps sources independent and makes a result challengeable | See §4 |

## 2. Coverage after Hougoumont

Hougoumont is implemented. The held-out wood action still misses its defender-break
band. Field engineering has landed with drills and the Omaha Dog White scenario.
Valley of Tears is the first 1973 slice and has a provisional outcome check. The
indirect fire already in the simulator is scheduled by the scenario. One live
support role is playable in [The Day Office](research/day/README.md).

[Hougoumont results](07-napoleonic.md) · [Engineering and Omaha](20-obstacles-engineers.md) ·
[Valley of Tears](24-golan-1973.md)

The original sequence below records the remaining coverage goals and the work already
started. Use one bounded battle to test each new mechanism (docs/12 §5).

1. **Indirect fire with observers.** Mortar and artillery fire missions called through a forward
   observer over a channel, adjusted onto the target. Battle: a mortar-supported 1944 company
   attack.
2. **Other ground.** A village or street fight; then woods and mountains.
3. **Engineering.** Mines, wire, obstacles, and breaching are implemented. The Omaha
   results identify remaining gaps in the battle model.
4. **Other fronts.** A Pacific night infiltration; an Eastern Front combined-arms assault.
5. **Modern coverage.** The 1973 armour slice is in progress. Wider radio coverage,
   night vision, and body armour remain goals.
6. **Division scale.** See §5. This depends on the performance work (docs/05) and on running
   coarse detail away from the action (P9).

Deferred: the non-combat "desk" scenes proposed in the planning pass (Vindolanda tablet 343,
1865 City Point–Washington telegraph, the Fustat merchant letter, the Red Cross enquiry,
Tlatelolco water carrying, the Lemnos shore reception). What they test — who knows what, who
holds what, receipts, custody, forwarded rumours — is needed. We test it first inside military
scenes we already have: ammunition resupply at Kommerscheidt, runner chains, casualty
evacuation through an aid station. The cases stay listed in the planning files in case a
non-military era needs them.

## 3. Live seat: acceptance checks

**15 December 2026.** [The Day Office](research/day/README.md) uses the relay roster for
one continuous shift. The clerk can pause, step, dispatch a courier, hand over with a call
pending and take the desk back. The browser and native harness can replay the same inputs.
The office tests changing a remote delay without changing the live journal until a report
arrives. The original relay remains AI driven. Incapacity, succession and the first-time
playtest below are still open.

These are the original acceptance checks for the relay scenario (`crates/sim/tests/relay.rs`,
controller contract in `crates/core/src/control.rs`, seat hook in `crates/sim/src/kernel.rs`).

1. **Restricted live view and a pause/step loop.** The view holds the person's own position,
   condition, task, observed people, received messages and available actions; nothing from truth.
   Check: change a fact the person cannot see, and the two views must be identical up to the
   first moment the person could observe it.
2. **Input.** Each input is tagged with its seat and tick and goes through the normal action path.
   It is shown as pending, accepted or refused, with a reason the person could know. Idle and
   late inputs are defined. Check: the same recorded choices fed through a human adapter and
   through a scripted adapter give the same events.
3. **Takeover and release.** On takeover, park the AI controller. On release, reconcile the
   messages and commitments made in between; the AI gets no observer's reconstruction of events.
   Loss of the role or incapacity ends or transfers control visibly. Check: take over with a
   message pending, release after it arrives, replay. Every message has exactly one recipient
   history.

Playtest: a new player gets three minutes of instruction, then is asked who knows what, what they
are waiting for, and which action they regret. Good answers cite something the player's person
saw or received. If understanding the scene needs the omniscient replay, the seat display is the
next work item.

## 4. Evidence discipline (complements docs/12 §3)

- **One claims table per case:** the claim, its source (creator, audience, date of writing and of
  event, page), its status (attested, inferred, authored assumption), the competing reading, and
  the field of the simulation it affects.
- **Independence:** a diary copying a subordinate's return is one chain of evidence, not two. A
  message forwarded through three offices is not three witnesses.
- **Construction and test kept apart:** one source sets the scene, a second constrains behaviour,
  and a third, reserved, tests it.
- **Disagreements:** where sources disagree, run both defensible settings and report the
  difference. Where a record resolves only to the day or the hour, the second-by-second detail
  is conjecture and is labelled as such.
- **A famous result reached through impossible local knowledge is a failed reconstruction.**
- **Credibility by claim:** report what was tested independently — terrain, reporting, choices,
  group behaviour, machines, end state — and what remains speculative.

## 5. Division milestone (long term)

Target: the US 28th Infantry Division near Schmidt, November 1944, grown outward from
Kommerscheidt. Start from a local event: the 112th Infantry medical detachment report (Morrison),
with an attested arrival at 18:00 and departure at 19:00 on 4 November. The window is two hours,
17:30–19:30. Add battalion and regimental staffs, then the division with its attachments.

Acceptance run:

- **Speed and size.** 120 consecutive simulated minutes at 1× real time or faster, on this
  machine, leaving headroom for others. The roster is from the sources, with support services and
  activity in two separate areas. Publish the seed, the headcount, how many men are at full
  detail over time, the wall time, peak memory, and the time spent running slower than real time.
- **Seats.** Start as an individual, hand back to AI, take a headquarters seat, then a second
  distant individual. No seat ever gains information its person could not have.
- **Bookkeeping.** Reconcile every person and every transfer at both ends of the window. Show
  three linked traces of one event: the local observation, the report sent, and the
  headquarters' reading of it.
- **Detail.** Compare one small region at full detail with the same region at mixed detail over
  paired seeds. Publish the differences in arrival order, delays, losses and knowledge.

Rough sizing today: about 57 µs per man per simulated second (Lanzerath, docs/05). For 15,000
men all at full detail that is about 0.85 core-seconds per simulated second. That looks
affordable, but the cost per man rises with how many others he can see and hear, and Lanzerath
has only 162 men. Measure a dense case before relying on it. Expect the run to need most of the
division at coarse detail as well as the speed work.

## 6. Maturity levels

Label each scenario and subsystem by the claim it has actually demonstrated:

- playable sketch;
- source-grounded mechanism;
- independently reviewed encounter;
- demonstrated scale.

A credible message chain earns credit for communications only. It says nothing about combat,
machines or scale.

## 7. Architecture decisions (review of `938cc52`, 2026-12-10)

From an external architecture review (`tmp/ARCHITECTURE-REVIEW-938cc52.md`). The review ranked the
live relay seat first. The project owner decided that human players are not this round's work,
so the seat stays at §3. The points below hold regardless and are kept here.

**Do now (they fix behaviour for AI as well as for a future seat):**

- **Done 2026-12-10 (`ec07721`): observations must not leak truth.** `Controller::step(&Observation)` restricts what a
  controller reads, but whoever builds the observation decides whose knowledge it is.
  `Views::billet_view` takes a subordinate unit's acting leader and its able roles from the world
  (the "M1 shortcut"), so a parent learns of a distant succession before any report arrives.
  Fix: build those fields from the person's beliefs (briefed roster, then reports). Test with
  paired worlds: change a remote fact in one world only. The two observations — including the
  action menu, since availability also reveals facts — must be identical until a receipt or
  observation could carry the change, and the difference must then trace to that receipt.
  *Done:* the billet view's leaders of other units, their able roles and the runners on offer
  come from the briefed roster and the person's beliefs; a successor reports "I have command"
  (`Report::Command`); refusals reveal only what he could see. Paired-world test
  `crates/sim/tests/observations.rs`; audit and what remains in docs/01 §6.1 and docs/09 §5.
  Behaviour (xab 16 seeds, validate 4-8 runs, all bands as before): Lanzerath refusals +130 a
  run (z 2.7; mostly "friend in line of fire": a comrade fallen unseen still blocks fire),
  messages -46 (z -2.6), US incapacitated 3.0 → 2.0 (z -1.8); hedgerow-company US
  incapacitated 11.3 → 8.8 (z -2.0), German rounds -9 % (z -2.1); Kommerscheidt and Maida
  within noise (Maida's sustained-melee MISS is unchanged; its gap-at-break 8.4 → 11.6 m, now
  inside the band).
- **Done 2026-12-10 (`7529836`): one owner for "advance a tick and check the end".** `Experiment::run`, the replay loop and the
  facing diagnostic each re-implement the end check. Give `Experiment` one advance-and-check
  operation; callers sample the completed tick at their own rate. Raw stepping stays for probes.
  Extend the run/batch/replay parity test with a last-tick intervention and a terminal sample.
  *Done:* `Experiment::advance`; run, replay, facing, drill and exercise loops use it;
  `Experiment::step` stays for probes. Fingerprint IDENTICAL; test
  `a_last_tick_intervention_reaches_every_runner_and_the_terminal_sample`.
- **Results say how a fact got there.** For a claim about knowledge, record whether the fact was
  briefed at setup, observed or received, and when. The trace already marks setup adoptions with
  a sentinel message id. Example: formed bodies are briefed at setup, while the relay drill
  receives its order during the run. Both end with everyone holding an order; only the drill
  tests delivery.
- **A claim record per new case** (extends §4), next to its write-up:
  - what was frozen before the first run;
  - what was authored;
  - what observation could challenge the claim;
  - what changed after anyone saw a result.

  Keep the first result next to any correction. Keep it as prose until a second report needs to
  query it. Use the right tool for each question:
  - a fresh seed tests sampling variability;
  - a fresh scenario tests transfer;
  - a reserved source tests the historical claim;
  - more seeds answer only the first.

**Decided now, built later:**

- **Inputs are explicit and recorded.** A seat's tick-stamped choices, including refused ones,
  and its seat changes form a small ordered input record, separate from the visual replay. The
  replay is for watching; the record is for re-simulation.
- **The camera is not a simulation input.** In a live client, camera motion affects drawing only.
  If explicit focus ever drives fidelity (`Sim::set_focus`), its changes go into the input
  record. Check: the same recorded choices with two different camera paths give the same events.
- **Handback rule.** The first seat is locked: no handback. Settle the handback rule (fresh AI,
  revived AI, or an AI that kept observing) when takeover becomes a playable feature.

**Watch, at the next consumer:**

- **Replay memory.** The v2 decoder (`render/js/decode.js`) allocates six 4-byte arrays per person
  per retained sample. A division at 15,000 men over 2 h at 1 Hz is about 2.6 GB before anything
  else. Before a division-sized gallery, prototype a bounded time window with restart points.
  Those must restore cumulative fields (distance, current leadership), not only positions. A live
  seat keeps only the person's view and the history it displays.
- **Latency.** For a playable seat, measure the wall time from an input becoming eligible to the
  next displayed observation during a busy interval, not only batch throughput.
- **Echelon labels.** Formed infantry now uses the battalion and company levels, with
  explicit parents. Preserve the pack's display names. A staff label alone says nothing
  about which decisions the staff can take. See the [support test](research/battalion/protocol.md).
- **Where data earns its cost.** Promote a construct to the file format when an author can
  explain what it means in two cases, what invalid input looks like, and how both run through one
  implementation. The map expression language is the model. A scripting engine, a universal
  entity tree and hot-swappable packs wait for a consumer (compare docs/12 §7).
- **Keep `Sim::step` explicit.** Do not turn the tick into a generic list of registered systems.
  The order (whether a delivery can affect a decision this tick; every controller sees the state
  before application; fixed merge order) must stay readable in one place. Cut the kernel at the
  observation builder first.

## 8. Same-budget ideas (review of `5cf08dc`, 2026-12-10; tmp/SAME-BUDGET-REVIEW-5cf08dc.md)

Three ideas that raise the value of the simulation without more CPU. All three are adopted for
later iterations, in this order:

1. **Batch picks the gallery seeds (next gallery regeneration).** When a batch is already being
   run, keep one small row per seed: the resolved experiment identity, the outcome, the duration
   and a few named measures. Then export the seed nearest the median as a full replay, plus one
   contrasting seed labelled with its frequency. Show the sample count, the runs that hit the time
   limit, and how each replay was chosen. Before attaching a replay to a batch, check that the
   build, the pack hash, the effective time limit, the fidelity and the interventions all match.
   The validate time limit and the gallery time limit can differ. The cost stays the same number
   of runs and exports. Without this, Brécourt's two gallery runs, ending at 550 s and 1,800 s,
   cannot say which is usual.
2. **Replay inquiry.** This is editorial and viewer work, with no new runs. Pause a recorded
   replay at a point where knowledge is unequal, ask a question, then reveal the receipt that
   decides it. The first example: relay2 at 12 s, "whose acknowledgement has the sender
   actually heard?" (person 1's at 10 s; person 2's only at 18 s). Use only facts the file
   records, since the compact export omits some overheard traffic.
3. **Two chapters in one run (continuity).** Keep one simulation with the same people, map,
   clock and controllers, and add an authored transition. The second chapter issues the same
   request in both versions. One earlier legitimate choice varies, such as passing on a revised
   time, and the seed stays fixed. The test is that the later behaviour differs because of who
   received what, and that the difference can be traced to that receipt. Cross-scenario
   hand-off, meaning stable IDs, pending messages and campaign records (docs/01), waits until
   this proves interesting, because the scenario builders and `Sim::new` reassign IDs and seed
   beliefs.

## 9. Backlog (found, not yet scheduled)

- **Men walk through vehicles** (reported from the viewer, 2026-12-10). The viewer draws each
  hull at its true size from the replay's `hull.length_m` and `width_m` (render/js/models.js), so
  what is drawn is what the simulation holds.
  - Movement of men on foot (`kernel.rs`, the step after `base_speed`) caps speed for slope,
    vegetation, wire or lanes (`eng_cap` / `obstacle_speed`), walls (`walls::wall_cap`) and
    cadence. It never checks a vehicle's footprint.
  - Only the vehicle side handles it: a moving hull makes a man step aside, halts for a helpless
    friend, or runs him over (kernel/platform.rs, "Men in its path"). Vehicles also keep apart
    from each other.
  - So a man's own route and step go straight through a halted or slow tank, an AT gun, or a
    limber.
  - Fix:
    - treat each platform as a moving obstacle for men on foot: a capsule with its hull's length
      and width plus ~0.3 m, the same `cap()` shape vehicles use against each other. Route round
      it, and slide along it when blocked;
    - keep the deliberate exceptions: crews mounting and dismounting at their door or hatch,
      riders on the deck, a man at the hull to bang on the turret (reach 0.5 L + 2 m), and the
      detachment at an AT gun's posts;
    - a cheap path: test each man's step against the few platforms within ~10 m.
  - Hull cover already counts for fire. This is the movement half.
  - Check at the same time whether men keep any spacing from each other (docs/12 §1, "no men
    packed like electrons").
  - **Done (2026-12-10, rb-sim `kernel/hulls.rs`, test `crates/sim/tests/hulls.rs`).**
    - Footprint: a capsule along the hull's longer dimension (a towed gun's carriage box is
      wider than long), radius half the narrower one plus `HULL_CLEAR_M` = 0.3 m (D).
    - A man on foot whose way (to his destination, or to the next waypoint round a wall) runs
      into one within `LOOK_M` = 6 m turns along the edge of its silhouette grown by 0.4 m, round
      the end that makes the shorter way; touching it he slides along its side; a step deeper
      into it is turned along it, held for the tick only when he is wedged between two hulls.
      A destination inside a footprint (a man sent to the vehicle itself) becomes the spot at its
      side nearest it, where he has arrived.
    - Exceptions by mechanism: men aboard (crew, riders) are not on foot; the boarding reach
      (0.5 diagonal + 2 m), the hull-talk reach (0.5 L + 2 m, the leader's errand spot 3.8 m
      behind), the bail-out spot (4 m) and a placed charge's spot (2 m off the flank) all lie
      outside the footprint; dismounted men are put 1.2 m beyond the side. A towed gun's own
      detachment ignore its footprint (their posts are inside the carriage box). A knocked-out
      or destroyed hull still blocks; men sheltering behind it stop at its side.
    - Cost: each platform's footprint once a tick, then a distance test per man per platform
      within 10 m (no spatial index: a few dozen platforms at most). Kommerscheidt, 1800 s,
      `rb run --profile`: Movement 2.31 -> 2.46 s of an 89 s kernel (0.2 %).
    - Paired, 8 seeds, bf22e4f against a331694 (`rb xab`): no metric with |z| >= 3. Kommerscheidt
      US wounded 27.4 -> 24.8 (z -2.3), the rest |z| < 1.2; La Fière German vehicles knocked
      out 1.38 -> 1.75 (z 2.0), German wounded 9.8 -> 6.3 (z -2.0); Singling Germans giving
      themselves up 9.1 -> 11.7 (z 2.6), German incapacitated 66.8 -> 60.4 (z -1.9);
      drill-atgun-assault none above |z| 1.5 (3 of 8 seeds identical). With ~30 metrics a few
      |z| ~ 2 come by chance; none repeats across scenarios. Hedgerow (no platforms): state
      fingerprints identical.
    - Not done: horses (the same step, but no scenario mixes them with vehicles yet), men of
      a unit carried as an Element (coarse, away from the player; P8), and vehicles against
      guns: `platform.rs`'s `cap()` takes the axis along the heading with length L - W, which
      for a gun's carriage (L < W) is the wrong axis (small: 0.8 m of a 2 m box).
  - Spacing between men (finding): the kernel keeps none. Men pass through each other, and two
    men may stand on one spot; spacing comes only from what doctrine chooses: formation slots at
    the unit's interval (`formation_offset`), cover spots searched from each man's own slot,
    the clearing drill's "do not bunch", the defending squad spread along a wall (doctrine test
    `defending_squad_leader_takes_the_wall_and_holds_without_bunching`). Where several men are
    sent to the same point (a rally, a cover spot found from neighbouring slots, a vehicle) they
    can overlap. Not changed here: a separation step for every man would change every scenario,
    and close order (files at ~0.55 m frontage, docs/07) needs its own rule; a cheap first step
    would be a per-destination offset in doctrine rather than kernel repulsion.
- **Running people over: vehicles and horses** (asked 2026-12-10). What exists:
  - In `kernel/platform.rs` ("Men in its path"), an able man in a moving hull's path is moved
    aside at once, with no perception, reaction time or movement. The hull halts for a helpless
    friend, which is truth the driver may not have. Anyone else is crushed (a 20 kJ blunt thorax
    wound) unless he is in a hole. There is no deliberate overrun and no steering round men.
  - In `kernel/cavalry.rs` (`ride_down`), a horse above 3 m/s knocks over a lone man, with the
    injury chance growing with speed. Two men or more make a front the horse refuses.

  Plan:
  - A dodge act gated by perception (noise, sight), a reaction time and the man's own movement.
    Prone, wounded, pinned and caught men often cannot dodge.
  - The driver's field of view, including the periscope blind zone of a buttoned-up driver.
    He avoids or halts for friends he sees, not for the truth.
  - Deliberate overruns of known positions (pivoting on a foxhole) as tank doctrine. A pivot can
    collapse a shallow hole; a deep slit trench protects. Infantry stay down under an overrun
    (the "tank overrun" training of 1943–44).
  - Horses shy from men lying down except at the gallop.

  The run-time cost is negligible: the same swept-box check, a few vehicles. The work is in
  behaviour. Re-check the tank battles afterwards.
