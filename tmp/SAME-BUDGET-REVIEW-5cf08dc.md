# What would take Real Bellum up a level on the same machine?

**My bet is continuity. Give the player a second scene in which something an individual learned, misunderstood, or promised in the first scene still matters.** Real Bellum already spends CPU establishing who heard what and when. Today that work pays off in the current encounter, its statistics and its replay. Letting the next encounter depend on it buys a different kind of game with approximately the same number of simulated person-minutes. It also creates a reason to care about a particular person across scenarios.

I reviewed committed code at `5cf08dc`. I also read the existing gallery manifest and two small saved replays from build `6c4db3d16e7e`. The examples from those files describe that gallery generation. No simulation, benchmark or build was run.

## 1. Give yesterday a consequence

Consider two scenes on a training field. In the first, three people agree to meet at a collection point and a revised time is sent. In the second, one person is late. Does somebody wait for them, go looking, or tell the coordinator that the group is complete? The interesting part is whether the person making the decision received the revision and what they last heard from the missing person. An author can write both scenes. The engine can determine which version of the second scene actually occurs.

The repository already represents three of the hard parts. People have dated beliefs and held orders. A message has an identity separate from its receipt. The communication model can have a message in flight while the controller still lacks its contents. What the engine calls “start a scenario” is a different operation: builders allocate person and unit IDs from vector positions, and `Sim::new` seeds friend marks and initializes inboxes. Copying a few `Person` records into a new scenario would silently change the history. [Belief records](../crates/core/src/belief.rs) · [Scenario builder](../crates/sim/src/scenario.rs) · [Simulation initialization](../crates/sim/src/kernel.rs) · [In-flight messages](../crates/comms/src/lib.rs)

**The smallest convincing version is one running simulation with two authored chapters.** Keep the same three people, the same map, the same clock and the same controllers. The second chapter issues the same routine check-in request in both runs. Vary one earlier, legitimate choice about passing on the revised time, keeping the seed fixed. The later response should differ because of the recipient's actual history. A chapter title that simply picks a prewritten ending would miss the point. The test is whether the difference survives after both participants arrive at the same place and can be traced to an earlier receipt.

Replace one six-minute demonstration with two three-minute chapters. That keeps the actor and tick budget comparable and adds one authored transition. It requires neither save-game serialization nor a campaign scheduler. If the later scene is interesting, the next experiment is a handoff across an explicitly quiet interval, carrying named people, dated knowledge and outstanding obligations. That is when stable cross-scenario IDs and rules for pending messages earn their engineering cost. The framework already envisions a campaign clock. This gives the project a way to find out which parts of it players value before building it. [Run lifecycle](../crates/sim/src/experiment.rs) · [Campaign and persistent records](../docs/01-framework.md)

## 2. Make an existing replay playable as an inquiry

Here is a question the saved `relay2` replay can answer today: **at 12 seconds, whose acknowledgement has the sender actually heard?**

| Time | What the file records |
|---|---|
| 7.5 s | Person 1 receives and adopts the first order. Person 2 overhears it. |
| 8.0 s | The sender begins a second order, addressed to person 2. |
| 10.0 s | The sender hears person 1's acknowledgement. |
| 15.5 s | Person 2 receives and adopts their own order. |
| 18.0 s | The sender hears person 2's acknowledgement. |

The answer is person 1. Pausing at 12 seconds puts the reader in a real gap between what was said, what somebody else heard and what the sender can confirm. The underlying 145-second replay is **51,302 bytes**. The inspector already distinguishes an acknowledgement as heard from the observer's delivery history. What is missing is the authored pause, the question, and a reveal pointing to the decisive receipt. [Relay scenario](../crates/sim/src/scenarios/1944/relay2.rs) · [Trace export](../crates/harness/src/export/trace.rs) · [Existing inspector](../render/js/ui.js)

I would ship one such question before building a separate tutorial engine. Anchor it to the build and event it depends on. Offer the evidence available to the selected person at that time, then let the reader reveal the observer's timeline. A second question can use the same file from the bystander's perspective. This adds editorial and UI work with **zero additional simulation runs**. Limit the first version to facts the file explicitly records. The compact export omits some overheard traffic and short-lived reasons, so silence in that file cannot establish everything a person knew. A reader should be able to support their answer with a specific receipt even when the map is hidden.

## 3. Let a batch choose which replays deserve watching

The gallery I inspected contains **49 replays across 40 scenarios**, totaling **120,670,875 bytes**. Its two saved Brécourt runs end at 550 and 1,800 simulated seconds. Either is a legitimate example. Watching one gives a radically different impression of duration from watching the other, and two samples cannot say which is usual. Elsewhere the harness already pays for many seeds and collects their summaries in seed order. The batch report prints quantiles. The gallery picks seeds consecutively from `seed0`. The missing connection is the identity of an actual run behind a distribution. [Batch collection](../crates/harness/src/pool.rs) · [Aggregate report](../crates/harness/src/report.rs) · [Gallery selection](../crates/harness/src/cmd/gallery.rs)

For a batch already being run, retain one small row per seed with the resolved experiment identity, outcome, duration and a few named measures. Keep the current number of full replay slots. For a duration question, use one slot for the seed nearest the median and the other for a contrasting example whose frequency is labeled. Show the sample count, ties at the time limit and how each example was selected. A seed near median duration can still be unusual in other respects. Where events matter more than elapsed time, link to the event in the selected replay.

The economics are straightforward. An existing 24-seed batch plus two gallery exports still costs **24 ordinary runs plus two exports**. The selected exports can run longer, so measure wall time as well as counting jobs. At a design allowance of 2 KiB per summary row, 1,000 rows cost about 2 MiB. Store rows for scheduled batches and keep the export budget fixed. Match build, pack hash, effective time limit, fidelity and interventions before attaching a replay to a batch. This matters here because validation can set its own per-scenario limit and the gallery also has time-limit defaults. The proof of value is that a reviewer can answer “how unusual was the run I just watched?” without ordering another batch. [Validation limits](../crates/harness/src/validate.rs) · [Per-seed summaries](../crates/sim/src/stats.rs) · [Replay metadata](../render/SCHEMA.md)

**Where I would spend the next unit of effort:** use the existing relay recording for the inquiry first. It is the cheapest way to see whether another person enjoys reasoning from incomplete information. If they do, build the two-chapter experiment so their own choices create that history. Add the batch-to-gallery link during the next validation cycle that already has a replay budget. The first change makes the current archive more valuable, the second changes the game itself, and the third gives both developers and players a way to tell an ordinary story from an exceptional one.
