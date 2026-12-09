# 18. Growth plan: battles, eras, aspects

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

## 2. Order after Hougoumont

Following docs/12 §5, one battle per step, each needing the mechanism it adds:

1. **Indirect fire with observers.** Mortar and artillery fire missions called through a forward
   observer over a channel, adjusted onto the target. Battle: a mortar-supported 1944 company
   attack.
2. **Other ground.** A village or street fight; then woods and mountains.
3. **Engineering.** Mines, wire, obstacles, breaching.
4. **Other fronts.** A Pacific night infiltration; an Eastern Front combined-arms assault.
5. **A modern slice.** Radios at every level, night vision, body armour.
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

Build these in order on the relay scenario (`crates/sim/tests/relay.rs`, controller contract in
`crates/core/src/control.rs`, seat hook in `crates/sim/src/kernel.rs`).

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
