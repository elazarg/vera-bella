# 69. A faster-than-real-time battle with playable roles

**Design recommendation · 30 December 2026**

[Explore the measured workloads](http://127.0.0.1:8765/design.html) ·
[Performance budget](#what-faster-than-real-time-means) · [Knowledge](#what-a-person-knows) · [Hearing](#repeated-sound) · [Attention](#shared-attention) · [Movement](#how-much-of-a-body-to-simulate) · [Role sequence](#which-roles-to-build-first) · [Measurements](#measurement-notes)

A person should be able to get a perfectly reasonable order wrong, arrive late at a
blocked crossing, miss a cue, or wait for a truck that someone else already sent.
Keep the detail that can cause those differences. A fingertip adjusting on a rifle
can be rendered locally. A change of grip that makes someone drop a stretcher needs
a duration, an outcome and a record in the simulation.

I would build towards **4× continuous observation on a laptop, 1× through a busy
engagement, and fast advance to the next decision when playing**. Those are proposed
targets. The division-scale test remains the [two-hour Schmidt exercise](18-growth-plan.md#5-division-milestone-long-term).
Today's measurements cover much smaller problems. Keep the
[current review priority](18-growth-plan.md) while improving the engine. The
sequence below is a proposal for when the held-out behaviour reviews pass.

## One clock, three kinds of work

Keep the existing [experiment clock](../crates/sim/src/experiment.rs) as the authority.
Use integral ticks, independent random streams keyed by event or participant, and stable
arbitration of conflicting actions. A tick sets the order of events. It needn't make
every person replan, every vehicle search, or every hospital check its queue.

| Representation | Detail that must survive | When to spend more |
|---|---|---|
| **Person or crew in contact** | Identity, body, occupied space, stance, aim and field of view, intent, current task and remaining effort, equipment, private evidence and orders | A sighting, sound, hit, obstacle, interrupted action, new order, human decision or imminent physical contact |
| **Group on an uneventful leg** | Actual roster and gaps, route progress, stragglers, fatigue, supplies, unresolved reports and promises | Before an interaction can change the order of arrival, perception, exposure or access to a shared resource |
| **Scheduled work** | Named people, vehicles and payloads, capacity, location or travel leg, job state, deadlines and explicit receipts | A handover, breakdown, diversion, shortfall, interruption or encounter along the route |

The [kernel](../crates/sim/src/kernel.rs) already has a 0.1 s tick in the measured
runs, with 0.5 s alert/contact and 2 s quiet perception defaults. The existing
[Element model](../crates/sim/src/fidelity.rs) carries quiet squads along a leader's
route. Its policy runs every five seconds with earlier wakes for important events.
The service exercises have their own clocks. Connecting them to the battle clock is
proposed work. Do it first for one contested trip.

**Use the earliest plausible interaction as a deadline.** For a moving group, subtract
its possible reach by the next update, including positional uncertainty, from the
distance to a relevant boundary. Include line of sight, audibility, weapon reach,
a bridge queue, a delivery point and any scheduled message or decision. Reconsider by
the earliest deadline. A fast aircraft can create a deadline between ground updates.
Use its swept corridor over that interval. If the bound is uncertain, wake early.
The scheduler may consult physical truth to refine the calculation. It may
not thereby create another decision, button, cue or pause. Keep the person's
perception and decision deadlines on the schedule they would otherwise have.
Only an actual percept, message or interruption can change those opportunities.

On promotion, reconstruct people from their actual positions and remaining work.
Settle elapsed fatigue, fuel and unfinished tasks once. Deliver only due messages.
Do not place a fresh formation, reroll an observation or refill a vehicle. Require
a quiet interval before coarsening again. Keep a busy group detailed until tested
equivalence exists for its particular task.

**Keep camera quality independent.** The browser can cull meshes, change shadows,
reduce distant animation or skip visual frames. A person at the edge of the map still
gets the same decision. A real human seat may require a detailed region ahead of
time. A spectator panning the camera must never change the simulated battle.
The existing simulation's explicit observer-focus option is a separate experimental
input and should stay out of ordinary camera controls.

## What faster than real time means

At speed `s`, one simulated second has `1000 / s` milliseconds of wall time.
At 4× that is **250 ms**. A proposed working budget is 150 ms for perception,
decisions and effects, 40 ms for movement and interactions, 25 ms for publishing
updates and 35 ms of slack. Allow these shares to move with the load. At 16×
there are just 62.5 ms total. Show the *achieved* speed and slow the clock visibly
if the queue is empty. Never discard simulated events to satisfy the speed control.

The main thread has its own deadline of 16.7 ms per frame at 60 Hz, or 33.3 ms at
30 Hz. A 100 ms decode every few seconds hurts even when the worker has a minute
in hand. Measure initial readiness, sustained advance, p95 and worst single
advance, longest main-thread stall, peak memory and input-to-visible response
separately. A full-run average cannot pass these checks by itself.

### Laptop measurements

The [interactive chart](real-time.html) changes the budget with the chosen speed.
The table shows medians of three trials. The serial rate includes the simulation,
document production, window closures, track decoding and a selected belief view.
The busy rate uses the slowest ten consecutive simulated seconds. The final two
columns give the maximum document read in a trial and allocated Wasm memory.
Graphics and browser scheduling are outside this test.

| Sample · seed 1 | People | Simulated s | Serial | Busy | p95 of 1 s advances | Largest read | Wasm MiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| Brécourt | 66 | 180 | 71.65× | 15.07× | 45 ms | 32 ms | 18 |
| Walled position | 75 | 180 | 106.96× | 46.95× | 4 ms | 46 ms | 27 |
| Bénouville | 139 | 60 | 146.26× | 90.25× | 12 ms | 8 ms | 15 |
| El Firdan | 548 | 360 | 6.68× | 3.22× | 217 ms | 103 ms | 83 |
| Maida | 1,197 | 30 | 1.60× | 1.49× | 638 ms | 101 ms | 1,156 |
| Maida with formation perception | 1,197 | 30 | 2.53× | 2.38× | 395 ms | 126 ms | 738 |
| Hougoumont | 1,696 | 30 | 1.09× | 0.85× | 2,248 ms | 108 ms | 1,669 |

**What is playable?** El Firdan has spare time on average at 4×. The busiest
ten seconds take about 3.1 wall seconds and consume about 2.4 simulated seconds
of buffer at that speed. Hougoumont can fall behind even at 1×. Its 1.09×
opening average includes quiet moments. In the busiest stretch a ten-second
advance takes 11.7 seconds. The current opening tests say little about later
phases of these battles or about low-memory machines.

**What improved?** In an earlier Maida run the same 30 s workload produced
a 234.1 MiB document and allocated 3,123 MiB of Wasm memory. After packing
observer histories, reusing recorder storage and cutting shorter windows, the
largest document is 56.5 MiB and the heap ends at 1,156 MiB. The new programme
keeps observer histories available when switching people. The earlier timing
probe omitted some reading and window-closing work, so it is unsuitable for
a precise speedup claim.

**Where to work next.** In single-thread native profiles, vehicle perception
uses 67% of kernel time in El Firdan. In Maida, person perception and belief
integration use 56% and 32%. In Hougoumont they use 67% and 25%. These
fractions are from one native profile per scene, separate from the Wasm rates.
A quiet 1,107-person march delivered 36× with the current mixed detail policy
and 33× with individual detail throughout. The policy carried only 17% of
person-time in groups. Optimising that march first would miss the limiting
work in the two crowded scenes.

For the next iteration I would **first** divide long worker calls at tick
boundaries and move the bulk of decoding off the main thread. Measure response
to a pause or a new selection during the busiest interval. **Then** compare
the formation model with full individual attention in the same decisions.
Meanwhile, keep improving exact visibility tests. The current implementation
checks whether a strike can be seen in clear air and through terrain before
tracing smoke. It can stop accumulating smoke depth as soon as the remaining
visibility is insufficient. A paired Hougoumont check preserved the same
recorded tracks, events and observer data through 30 seconds.

### What the viewer actually delivered

I also ran the packaged simulator with drawing enabled. These are baseline
measurements with the faster opening, before prefetching across closed windows.
Each row starts at zero in a fresh Chrome session. Start time is measured from navigation to the playback
request. Advance rate includes waits **after** that request. A clock update
requires a new time and matching positions in the viewer. It does not tell us
whether the display presented that frame.

| Aerial view · seed 1 | First simulated s | Requested | Achieved | Start | Clock updates per wall s | Longest gap |
|---|---:|---:|---:|---:|---:|---:|
| Brécourt | 60 | 4× | 4.00× | 5.09 s | 60.0 | 25 ms |
| El Firdan | 360 | 4× | 3.97× | 6.67 s | 41.3 | 522 ms |
| Maida | 30 | 1× | 0.98× | 6.06 s | 28.4 | 562 ms |
| Hougoumont | 30 | 1× | 0.98× | 5.82 s | 11.6 | 538 ms |

Brécourt and El Firdan are single observations. The denser rows are medians
of three runs **per column**. Maida ranged from 0.97× to 0.99×. Hougoumont
ranged from 0.91× to 0.98×, with one gap of 1.26 s. Other work ran on this
laptop during the tests. These are short samples, unsuitable for promising
smooth playback or a particular rate on another device.

The viewer now asks for the first movement sample while building the scene.
The worker can deliver a ready sample before starting another slow advance.
In all six dense trials the longest gap came near the first 15 s window
change. A camera can feel jerky at nearly perfect clock speed.

**A closer look at the pause.** When the worker is already ahead, the viewer
now prepares one adjacent display window. The inspector, timeline and camera
keep using the current window until the exact boundary. To isolate the effect
I crossed the same 60 s boundary in El Firdan three times per build at 1×,
with the following twenty seconds already computed. The median gap on the
boundary fell from 135 ms to 18 ms, with no measured buffer waits in the
second build. The longest gap anywhere in the three trials with prefetching was 67 ms. Preparing the data can still hold up a frame earlier in the interval.

This costs up to one extra decoded window. It cannot rescue a simulation
that is behind. One further 30 s Hougoumont check under load reached only
0.74×, with its longest pause near second ten, before any such prefetch.
In a later El Firdan run with this change, 360 simulated seconds at a 4×
setting took 107.4 s (3.35×), including about 18 s waiting for samples.
Other builds were active. The load and viewer version both differed from
the table. Only the test on the cached boundary isolates the handoff.
The next target is the cost of crowded perception and long advances.

### Spend the next millisecond where it matters

1. **Share geometry, keep individual outcomes.** Index nearby bodies and smoke once
   per phase. Reuse terrain visibility only while endpoints and relevant geometry
   match. For a new vehicle sighting, a draw that fails even with a completely clear
   view can skip the terrain ray. A previously tracked vehicle still gets its keep
   test. Each observer retains their own sight, attention, error, hearing and reports.
2. **Make observation cheap.** A recording is optional. Watching needs bounded
   position windows and events. It rarely needs every observer's history expanded.
   Large live windows now store person marks grouped by observer, decoded on selection.
   Next, send terrain and roster once, append changed tracks in transferable blocks,
   and retain a small rewind buffer under a byte budget. Separate a selected person's
   history from the public frame. A full archive stays an explicit export.
3. **Treat dense contact as a separate workload.** Count candidate pairs, exact
   sight traces, changes to each person's memory, moving bodies with neighbours
   and bytes emitted. Cross two busy areas in the same run. An economy measured
   on a peaceful column cannot be multiplied by the size of an army.
4. **Parallelize independent reads first.** Grid queries and perception can read the
   same immutable tick. Merge in stable order before any act resolves. Partition by
   observed work, including dense cells. Keep shared commitments, transfers and
   resource arbitration ordered. Verify the same outcomes with different thread
   counts. Provide a single-worker path for an offline browser.
5. **Budget responsiveness inside an advance.** The worker currently looks up to
   120 simulated seconds ahead, reduced to 30 in dense runs. It shows the opening
   positions immediately for large scenes and checks its time between advances.
   Expose a resumable, tick-bounded advance with separate limits for wall time,
   the next input boundary and the next display update. Check time between ticks.
   If a single tick is too slow, split its read-only stages into batches and commit
   once. Give pause, change of run and a seat decision priority over look-ahead.

## What a person knows

A useful first approximation has four distinct layers. Keep one record per holder.
Information travels by seeing, hearing, reading or receiving something. A shared
headquarters map is a document with authors, revision times and recipients.

| Layer | Smallest useful representation | What it can change |
|---|---|---|
| Prior | Broad sector, broad class, source, strength and time | Search direction and caution. No located mark, identity or firing authority |
| Cue | Direction or area, time, modality, uncertainty and salience | Attention, cover, warning or a request for confirmation |
| Contact | Local track key, estimated position and error, last observation, apparent identity, motion and condition, with separate confidence in each | Tracking, reporting and actions permitted by the current order |
| Report and commitment | Sender, original witness, observation time, receipt time, claimed fact, order or promise, status and expiry | Decisions about what to believe, what remains due and what is free to allocate |

**Implemented starting point.** A briefing or an active assault, defence or support
order can supply a single coarse expectation. It redistributes free search effort.
The [weights and decay](../crates/core/src/belief/expectation.rs) are assumptions.
They are deliberately cheap to vary. The same westward warning goes to the attacking
crews in both [El Firdan cases](65-el-firdan-1973.md). Knowing that resistance is
possible cannot reveal which teams were removed. Incoming fire or a seen threat
takes precedence. The Belief overlay distinguishes the sources.

**Existing experiment.** The [formation perception pilot](05-performance.md#formation-perception-pilot)
already models distant compact formations, ambiguous size and affiliation, screens
by the ranks in front and reports. Use `--variant formation_perception` to test it.
Keep it opt-in until paired trials establish which decisions it changes and why.

**Keep the cost proportional to active relationships.** The current [pair
rows](../crates/senses/src/rows.rs) already switch between sparse and dense
indices. Simply making rows sparse does little when a thousand people can see
most of the others. With 1,700 people there are 2,888,300 directed pairs.
Even 64 bytes per pair would cost 176 MiB before the time history. Budget four
different things separately. Keep a spatial index over physical objects, a short
cache of geometric tests, a person's evolving memory and a bounded stream of
changes for the viewer. Evicting a cached ray can cost a recalculation. Evicting
a belief changes behaviour and needs a forgetting rule. Closing a display window
must do neither.

**Next approximation.** Keep a handful of competing hypotheses per active sector,
including an alternative direction. Represent a formation by an area and apparent
strength until someone resolves individuals. Allocate precise private tracks to
immediate interactions, named people, unresolved duties and recent evidence.
Age the rest towards wider areas with growing position error. Preserve contradictory
reports and their origin. Three relays of one witness still count as one observation.
Clear ground is evidence only where a person actually looked and had a chance to
see. Never fill a stale mark from the current position of its true subject.

The [shared attention experiment](#shared-attention) gives recent cues, messages
and changes of task a brief claim on free search. It protects assigned watches.
A later version could test the added cost of surprise. Use coarse
levels for confidence. Introduce a probability model only when observations can
distinguish it from the simple rule. The visible labels, explanations and controller
must use the same evidence cutoff. A private track key must not expose the opposing
roster to a human.

**Experiments.** Move a hidden force while holding the briefing fixed. The person's
actions, display, enabled controls, decision times, pauses and receipts must
agree until a percept could differ. Give the same scene a
correct, absent and misleading briefing over paired seeds. Compare time to first
detection, false alarms, reports and hesitation, including the cost of looking the
wrong way. Repeat with a late correction and with a duplicate report. Inspect the
outliers from the person's view.

### Repeated sound

An important distinction for both realism and performance is **what reaches
the ear, what catches attention and what changes a decision**. A recurring
sound can become less distracting while still masking an unfamiliar one.
The [listening experiment](37-senses.md#12-repeated-gunfire-and-attention)
changes only the response to familiar distant gunfire. Its matching rules and
timings are provisional. Standard hearing remains the default.

[Open the experiment](http://127.0.0.1:8765/?scene=hedgerow&seed=2&sel=39&belief=1&camera=aerial&t=197&play=0&hearing=adaptive)
and [open standard hearing](http://127.0.0.1:8765/?scene=hedgerow&seed=2&sel=39&belief=1&camera=aerial&t=197&play=0).
The links share scenario, seed, observer, time and camera. In **Attack on a
walled position** (`hedgerow`), seed 2, Rifleman 39 registered familiar fire
at 3:13.5. In the experimental view this fact appears without a bearing. At
3:17 a separate sound estimate differs between runs by 21 m on a position
uncertain by about 144 m. The first recorded position difference in the 2 Hz
export is a tenth of a metre at 4:11. Over 30 minutes, the runs record 4,600
and 5,092 individual weapon rounds respectively, standard then experimental.
Both end with the defender holding. A difference demonstrates sensitivity.
It cannot tell us which estimate or decision was better.

The browser engine reproduced the same document through 252 s after restoring
at 190 s and advancing in 1, 2, 5, 12 and 60 s calls. Starting fresh display
windows at 191, 194, 196, 197, 199, 203 or 204 s also preserved the sampled
contacts, warnings, priors and background notice for all 75 observers.

| Same-seed pairs | Seed | Background / audible reports in the experiment | End time and outcome agree |
|---|---:|---:|---|
| Brécourt | 1, 2 | 50 / 108,575 · 27 / 109,347 | Both |
| Walled position | 1, 2 | 63 / 155,893 · 83 / 155,711 | Both |
| 1916 raid | 1, 2 | 0 / 26,610 · 0 / 28,476 | Both |
| Lanzerath | 1 | 3,539 / 654,750 | Yes |
| Hougoumont, opening 30 s | 1 | 5,932 / 817,955 | Yes at the cutoff |

Counts are per listener per detected report, after grouping by shooter within a
listening pass. Across the eight experimental runs 9,694 of 2,057,317 reports
became background (0.47%). Hougoumont and Lanzerath account for 9,471 of
those. The highest share in any one run was **0.73%**. These listener counts
are correlated. Eight runs are a small sample, even with millions of reports.
Since the model still computes audibility and recognition, this is a behavioural
experiment with little computational leverage. To save time, share work earlier
in the calculation. The engine already reuses the current impulsive noise level
across hearing paths and shares a listener's masking level between simultaneous
messages. Keep each reception draw independent. For larger battles, index likely
arrival intervals and reject sources that cannot rise above the masker even on
a clear path. Retain weak sounds' contribution to the noise floor. Verify the
same individual cues before considering approximate sound fields.

### Shared attention

[Gunner 47 in the walled position, 2:24](http://127.0.0.1:8765/?scene=hedgerow&seed=2&sel=47&belief=1&camera=aerial&t=144&play=0&attention=shared) gives a visible
comparison. Both runs have two unknown people in sight at 2:23. After
his attention shifts south at 2:22.5, the shared attention run adds two
more by 2:24. Turn the setting off to see the original pair. The same
bodies are moving through the field in both runs. The extra observations
give no affiliation.

[Lanzerath, 0:41.2](http://127.0.0.1:8765/?scene=lanzerath&seed=1&sel=0&belief=1&camera=aerial&t=41.2&play=0&attention=shared) is a useful first check.
At 0:40 the platoon leader receives a contact report. Half a second later
his decision changes to getting down. At 0:41 he hears some distant
gunfire he cannot place while taking in that report. The warning about
incoming fire remains. The two sounds need not have the same source.

Other short checks show [a sight drawing attention at Brécourt](http://127.0.0.1:8765/?scene=brecourt&seed=1&sel=64&belief=1&camera=aerial&t=80&play=0&attention=shared),
[a change of task](http://127.0.0.1:8765/?scene=brecourt&seed=1&sel=6&belief=1&camera=aerial&t=61&play=0&attention=shared) and [both experiments together](http://127.0.0.1:8765/?scene=hedgerow&seed=2&sel=39&belief=1&camera=aerial&t=199&play=0&hearing=adaptive&attention=shared).
Select **Shared attention** to compare the same person, time and seed.
A sector is a direction the observer found interesting. It does not give
away the position of a missed contact.

The [pilot](37-senses.md#13-shared-attention) has one short commitment per person
and three small histories of recent directions. In a first pass, noisy gunfire
could cross a sector boundary and repeatedly claim attention. In the walled
position, seed 2, broadening the sector memory with bearing error and
keeping movement separate from gunfire reduced sound-driven shifts from 25,410 to 13,008. Consecutive sound
commitments at most four seconds apart and one sector apart fell from 5,608
to 181. These are comparisons of two designs on the same input. Once choices
diverge the two soldiers may hear different things.

**Matched runs.** Six scenarios, nine scenario and seed pairs, four settings
each. The table compares standard behaviour with shared attention alone.
Each entry in the middle columns counts listener reports. The last columns
are total rounds fired by both sides. These totals describe downstream
behaviour and cannot establish that a given shot was caused by a distraction.

| Scenario | Seed | Audible | Unplaced while occupied | Standard rounds | Shared attention rounds |
|---|---:|---:|---:|---:|---:|
| Walled position | 1 | 159,708 | 17 | 4,697 | 4,642 |
| Walled position | 2 | 160,013 | 12 | 4,600 | 5,256 |
| Brécourt | 1 | 128,687 | 13 | 3,161 | 3,412 |
| Brécourt | 2 | 109,347 | 8 | 3,298 | 3,298 |
| Raid, 1916 | 1 | 26,610 | 0 | 484 | 484 |
| Raid, 1916 | 2 | 28,476 | 1 | 676 | 676 |
| Lanzerath | 1 | 680,363 | 175 | 8,913 | 9,804 |
| El Firdan, first 300 s | 1 | 52,228 | 5 | 69 | 69 |
| Hougoumont, first 30 s | 1 | 820,521 | 2,085 | 494 | 500 |

Shared attention left 2,316 of 2,165,953 reports without a bearing (0.11%).
Hougoumont accounts for 90% of them. In the other eight runs the rate was
231 of 1,345,432 (0.017%). With both settings enabled, 11,035 reports
remained familiar background and another 2,361 were unplaced during a
competing task out of 2,196,903 audible reports. The categories are disjoint.
Many observers can hear a single shot. These are correlated counts.

Only Brécourt seed 1 changed end category. Without the pilot the attack broke
at 1,669 s. With it the defenders held to the 1,800 s deadline. This happened
with either hearing setting. Messages sent changed in four of the nine pairs.
No historical conclusion follows from a small development sample. More
useful tests would compare the timing of first reports, response to
competing demands, missed low-priority evidence and recovery against
independent accounts. Keep the experiment off by default until then.

**Cost.** The selection visits only delivered percepts, local vehicle marks
and receipts. Three 16-direction histories are allocated only for this
experiment. Compute the search adjustment once per observer before the
existing pair loops. Stepping, recording a compressed display window and
drawing a frame have different costs. The following measurements use
[the Node harness](../tools/benchmark-live.mjs) with the actual WebAssembly
engine. They include producing and decoding viewer data. They exclude
rendering, worker messages and checkpoints.

| Scenario | Simulated seconds | Standard average | Shared attention average | Shared attention busiest 10 s |
|---|---:|---:|---:|---:|
| Brécourt | 180 | 72.85× | 70.97× | 14.80× |
| Walled position | 240 | 115.28× | 112.74× | 45.69× |
| Lanzerath | 120 | 40.48× | 37.54× | 23.22× |
| El Firdan | 120 | 11.54× | 11.30× | 4.86× |
| Hougoumont | 30 | 1.14× | 1.03× | 0.85× |

Medians of three trials per column, seed 1, one efficiency core, 12 s
updates. The model pair alternated order between trials. Timing preceded
the addition of more specific cue labels and a fix for tracking vehicles
in haze. Repeating all 36 runs after those changes gave the same counts
and outcomes as before.

Other work on the laptop overlapped some trials. Hougoumont with attention
ranged from 0.73× to 1.14× overall. The standard model also fell behind during its
busiest ten seconds (0.92× median). There is no reliable real-time margin
in that scene. Treat small timing differences as noise until repeated on
an isolated system. A changed run can also have different work to do.

## How much of a body to simulate

Plan at the level of **a few feasible next actions**. Avoid solving a full skeleton
for every soldier on every tick. A person should reach a firing place, occupy it,
choose an orientation they can maintain, and be able to get out again.

| Question | Simulation owns | Viewer owns |
|---|---|---|
| Where can I go? | Destination, route, known risks, expected queue, alternative cover and a commitment to the current choice | Camera, route annotation when permitted |
| Can I take this step? | Support posture, body orientation, footprint, speed, carried load, clearance along the step or turn, reason for waiting | Gait phase from distance, planted foot, lean, boot height and weight shift |
| Can I see or act? | Eye and muzzle height, sector, support, time to turn, interruption and recovery, exposure | Head versus torso motion, recoil, elbow and hand placement within the permitted action |
| Are we doing something together? | Participants, shared object, occupied handles or seats, task phase and abort path | Hands meeting handles, relative animation phase, doorway or hatch motion |

**At a crowded wall** a soldier who has seen a friend take a spot considers
another place along that same wall. The useful space depends on cover, visibility
and task. Someone with a stretcher or an assigned gun has fewer choices. A person
can miss an approaching friend. A local occupancy check can still stop a physically
impossible step without telling the controller who or what is behind the wall.

**Within a step** consider the intended path first. Only a likely conflict needs
alternatives. Predict relative motion over a short horizon, prefer queuing behind
someone moving the same way, and commit briefly to a passing side when crossing.
A prone person needs space along the torso and legs. An upright person needs
shoulder width but can turn sideways. Sweeping those shapes over translation and
rotation avoids treating a person as an exclusion circle. If no legal candidate
exists, slow, wait or choose a different goal. Give a prolonged wait a visible
reason and a finite point at which to reconsider it.

**Implemented pilot.** The [foot traffic solver](../crates/sim/src/kernel/traffic.rs)
is enabled by the 1916, 1944 and 1973 packs and inherited by their derivatives.
It applies to people moving independently at full detail. Close order, riders,
crew aboard and attached carriers retain their own rules. The parameters are
estimates. A 4 m grid finds bodies. Visual evidence from the last 1.1 s supports
a prediction up to 0.65 s ahead. A passing preference lasts 0.55 s. Separate
shoulder, torso and leg capsules sample the proposed translation and turn at
intervals of at most 10 cm. A blocked walker reports a failed move after 1.5 s
near the goal or 6 s farther away. The file drill queues people before the trench
and uses a waypoint at a bend. During the one-second drop, a person can
shift up to 0.35 m to reduce contact. They can lie across an earth bank already
underfoot. Solid walls still block a step. A hurried drop can still overlap
another person. There is no general solver for arms, packs, fallen bodies or a litter.

**How much it helped.** These pairs use the same seed, doctrine and binary,
changing only `FOOT_TRAFFIC` in copies of the three base packs. A sustained
episode needs at least 10 cm of projected torso overlap for two seconds.
Pair-seconds add the exposure across all pairs, weighted by the sample interval.

| 2 Hz comparison | Episodes, off → on | Pair-seconds, off → on | Possible passages, off → on | Course reversals per 100 m, off → on |
|---|---:|---:|---:|---:|
| Five opening or contact samples | 11 → 0 | 268 → 0 | 20 → 0 | 0.75 → 0.70 |
| Brécourt, seeds 1–10 through 930 s or end | 60 → 1 | 1,027.5 → 4.5 | 59 → 0 | 0.89 → 1.10 |

The two sets overlap. Do not sum them. The remaining episode is at the bank
in seed 2, people 6 and 10, from 624 through 628 s. For a rough check on
progress, at least one member of the seven-person file reached x = 150 m in
three of ten control runs and four of ten with traffic. That difference is too
small to infer an improvement. In the longer sample **sharp turns increased**.
The audit counts changes of course over 120° between two successive movements
of at least 20 cm. This includes legitimate reversals. Inspect the approach and
aborted moves before making turns more expensive. A logical next test is to let
a person keep a reachable alternate spot briefly after the original one frees up.

**Escalate selectively.** Reserve clearance for a small set of tasks whose
interruption has consequences, such as going prone in a narrow recess, turning
while prone, carrying a patient, mounting a vehicle or moving a gun. A prone turn
should be able to pivot in stages or first draw in the legs. A sweeping limb or
weapon that can hit a wall must constrain the action before the viewer animates
it. Keep ordinary finger and toe motion cosmetic. Preserve the distinct close-order
rules for ranks, pressure and fallen people.

**Checks.** Count sustained intersections, possible pass-throughs, reciprocal
left-right corrections, stationary drift, waits without progress, arrival time
and queue throughput. Watch both aerial and shoulder views. [The spacing
audit](../tools/measure-spacing.mjs) measures projected torso overlap from
recordings. It misses limbs, height and contact between samples. It excludes riders,
attached carers and casualties. Check shared tasks in the simulation itself. Audit matched
unthinned runs at the same sampling rate. Include an occupied trench, a narrow
door with opposing traffic, a litter, a protected gun crew, a bailout and close order.
Zero overlap accompanied by a permanent queue is a failure.

## Which roles to build first

A role sits with a particular person, their authority, information sources, reachable
controls and ongoing responsibilities. Separate the role from the person who holds
it and the human or AI driving them. A truck, aircraft, gun or radio is a resource
with its own state. Multiple roles may need the same resource. One owner must
arbitrate conflicting claims.

**The common contract** is a dated request, acceptance or refusal, assignment,
work in progress, completion or interruption, receipt and eventual release.
Keep the physical state and the records held at each end separate. A truck can be
on the road after a cancellation was sent. A missing receipt leaves a disputed
commitment. Preserve identity, cargo, capacity, time and responsibility across
handover. A timeout can trigger a query. It cannot conjure a second truck.

| Order | Playable decision to build | Existing foothold | Evidence to require before extending it |
|---|---|---|---|
| 1 · Relief officer | Take over at minute 60 and dispatch one load or wait | [Battalion field exercise](research/field/README.md) and [Day Office](research/day/README.md) | The same incoming journal yields the same choices under AI and human control. A hidden delay changes nothing until news arrives |
| 2 · Signals and ground support | Relay, prioritize or hold a request. Allocate a driver, fuel, supplies, a medical team or a recovery vehicle | [Field dispatch](../crates/sim/src/battalion/field/mod.rs), [orders](16-command.md) and [care](17-wounds.md) | A vehicle cannot serve two jobs. Reconcile both ledgers, travel time, the patient and the queue displaced by the choice |
| 3 · Engineer and local leader | Open a route, report its state and release waiting traffic. Hand a team or vehicle back to its AI | [Obstacles](20-obstacles-engineers.md), crew and movement systems | A blocked crossing delays both support and manoeuvre. Another unit learns of reopening through its own observation or a report |
| 4 · Observer and support desk | Request, reschedule, correct or cancel a limited support job | [Existing scheduled support and growth plan](18-growth-plan.md#2-coverage-after-hougoumont) | A mistaken report, busy resource, broken channel or late cancellation has a consequence. Existing scenario-timed effects remain clearly labelled |
| 5 · Air dispatcher | Choose between two pickup requests for one aircraft, then manage diversion, turnaround or cancellation | [Single air ambulance exercise](63-air-ambulance.md) | Interrupted loading preserves the same patient and frees the right crew. A second booking waits for confirmed availability |
| 6 · Air operations, aircrew and ground liaison | Schedule a reconnaissance or transport flight, receive an incomplete report, then add competing support missions and airspace restrictions | The dispatch contract above, private tracks and a timed route | Air and ground clocks agree. An unreported sighting stays with its observer. A diverted aircraft, lost link or closed field leaves a real gap elsewhere |

### The first playable slice

The [minute-60 comparison](research/field/README.md#minute-60) is a useful test
of the design. In the individual runs the arriving officer sees queues of 14 and
15. The books show 32 and 48 units dispatched but unconfirmed. Only the first
desk sends another load. The timetable approximation reverses that decision.
The workload is synthetic. It demonstrates how a cheaper clock can change a
decision even when totals look plausible.

1. Turn the [field exercise loop](../crates/sim/src/battalion/field/mod.rs)
   into a resumable transition. Stop after delivery, relief and `report`, immediately
   before `dispatch`. Reuse the exercise's service and decision intervals.
2. Give both drivers the same dated journal and allowed requests. Validate
   owner, tick, availability and capacity on submission. Log acceptance,
   refusal, cancellation, handover and the eventual receipt. A handover
   inherits desk records and pending jobs, with private memories retained
   separately by their owners.
3. Present **dispatch**, **wait** and **advance to decision**. Lock the first
   seat. Later, test handback with an AI that received the same desk journal.
   Show the evidence for the current choice, the commitment it creates and
   what remains unknown. A watch session may speculate. An interactive run
   stops before consuming a human decision. The observer's full document
   must never be the input to the seat UI.
4. Replay all inputs, including refusals and seat changes, with different pacing. Compare the journal,
   vehicle identities, queue history and first consequential difference
   against the AI. Check that random variation in another part of the world
   cannot consume this person's random draws.

### The degree of flight simulation

Start with operations and availability. A sortie needs a named aircraft, crew,
task, fuel and load, a feasible route with altitude and speed, weather constraints,
arrival windows, communications, turnaround and a place to recover. Off-scene
travel can be a timed job. Near the battle, advance a continuous trajectory with
bounded acceleration, climb and turns. Schedule crossings and local interactions
at their own times, even between two infantry decisions. Add airspace coordination,
detection and air defence as independent roles with their own imperfect pictures.

Use a pilot-level flight model when handling changes whether the task is possible.
Keep rotor appearance, vibration and camera shake in the viewer. No aircraft
should grant a side-wide reveal. A ground request, the dispatcher's decision,
the crew's local observation and the return report can all disagree. Begin with
a controlled exercise before introducing flights into a historical engagement.

## What would justify the next increase in detail

* For a speed improvement that is intended to be exact, compare **all** observer
  changes, actions, events and positions on the same seed. Include window cuts,
  pause, restore, camera changes and different pacing. Report the first divergence.
* For a new approximation, compare paired runs with full detail around the same
  interaction. Check who knew first, order of arrival, blocked time, first refusal,
  lost work and final accounting. Include rare reversals. Choose tolerances for
  that decision before evaluating the held-out scenarios.
* For a new role, require one choice that costs somebody else an opportunity, one
  interruption, a plausible wrong decision and a clean handover. A map overlay
  alone does not exercise the role.
* Keep historical agreement separate from software correctness. Follow the
  [review cases](research/judgment/README.md) before calling a new behaviour
  historically credible.

## Measurement notes

The timing panel used Linux, an Intel Core Ultra 7 155U, CPU 6, Node 20.20.1,
the locked release Wasm build, local packs and 1 Hz display samples. Other work
was running on this laptop. Each trial started a fresh Node process. The three
small cases shared a process in the order below. The first workload bears more
cold-start cost. Each of the larger cases ran separately. Compile, file loading
and initialisation time are outside the serial and busy rates. A read includes
JSON parsing, track decoding, observation indexing and one picture. It excludes
copying to the main thread, rendering and input. Wasm memory is the final linear
memory length, excluding JavaScript, the browser, graphics and caches.

To repeat the panel use a free CPU on your machine. Drop `taskset -c 6` if CPU 6
is unavailable. [The measurement tool](../tools/benchmark-live.mjs) also takes
`--repeats` for warm repetitions in a single process.

```sh
cargo build --locked --release --bin rb
cargo build --locked --release --target wasm32-unknown-unknown -p rb-harness --example browser
node tools/gallery-live.mjs catalogue --out out/budget \
  --wasm target/wasm32-unknown-unknown/release/examples/browser.wasm
for i in 1 2 3
do
  taskset -c 6 node tools/benchmark-live.mjs --json out/budget \
    brecourt:180 hedgerow:180 benouville-canal-bridge:60 > "out/budget/small-$i.json"
  for w in hougoumont-1815:30 maida-1806:30 el-firdan:360
  do
    taskset -c 6 node tools/benchmark-live.mjs --json out/budget "$w" > "out/budget/${w%:*}-$i.json"
  done
  taskset -c 6 node tools/benchmark-live.mjs --json --variant formation_perception \
    out/budget maida-1806:30 > "out/budget/group-$i.json"
done
```

**Rates.** Take the median of each reported quantity across the three trials.
The busy rate is `1000 / busiest.ms_per_s`. The requested buffer for that
interval is `max(0, speed × busiest.ms_per_s / 1000 − 1) × busiest.span_s`
simulated seconds, assuming no concurrent work. Inspection requests occur
every 12 simulated seconds, on cuts and on the final sample, independently of
wall time. A real session requests windows as needed and can reuse a cached
one. A timing change cannot affect simulated decisions.

**Live playback.** The [browser probe](../tools/benchmark-playback.mjs)
used Chrome 159 in headless mode with Intel Mesa OpenGL at 1280 × 720 on
this laptop. It samples the page clock at animation callbacks. It stops
when a usable pose reaches or passes the requested time, or the run ends.
Check the reported renderer. Omit `RB_DEVICE_GL=1` for the software renderer.
The measurements above allowed CPUs 0–11 and ran at low scheduling priority.
For the two dense scenes repeat the corresponding commands three times.

```sh
tools/watch --build-only
export CHROME_BIN=/usr/bin/google-chrome RB_DEVICE_GL=1
node tools/benchmark-playback.mjs out/watch/index.html brecourt 4 60
node tools/benchmark-playback.mjs out/watch/index.html el-firdan 4 360
node tools/benchmark-playback.mjs out/watch/index.html el-firdan 1 60 --boundary
node tools/benchmark-playback.mjs out/watch/index.html maida-1806 1 30
node tools/benchmark-playback.mjs out/watch/index.html hougoumont-1815 1 30
```

**Native profiles and matched inputs.** Use one thread, the same inputs and the
same limits. Stop earlier if the scenario ends. The hearing comparison goes
to 1,800 s or the end of the run, except for Hougoumont. For the movement
comparison copy the pack tree to a scratch location and remove just the
`FOOT_TRAFFIC` entry from the 1916, 1944 and 1973 base pack files there. The
default is zero. Use the same executable for both trees. The five shorter
samples are Brécourt seeds 1 and 2 through 360 s, Flers D1 seed 1 through
240 s, walled position seed 1 through 780 s and Valley of Tears crisis seed 1
through 60 s. The progress check follows people 6–12 in the Brécourt file.
These are development samples, separate from the historical review.

```sh
export RB_WIP=1 RB_SIM_THREADS=1 RB_THREADS=1
target/release/rb run --pack data/eras/1973-sinai --scenario el-firdan --seed 1 --limit 360 --profile --quiet
target/release/rb scale --platoons 27 --minutes 2 --profile
target/release/rb scale --platoons 27 --minutes 2 --profile --no-lod
target/release/rb run --pack data/eras/1944 --scenario hedgerow --seed 2 --limit 1800 --profile --quiet
target/release/rb run --pack data/eras/1944 --scenario hedgerow --seed 2 --limit 1800 --profile --quiet \
  --variant auditory_habituation
target/release/rb replay --pack data/eras/1944 --scenario brecourt --seed 2 --limit 930 \
  --hz 2 --no-legacy --out out/budget/br-2.json
node tools/measure-spacing.mjs --json out/budget/br-2.json
```

For shared attention use the same hearing runs plus El Firdan through
300 s. Run with neither flag, each separately and both. The two shorter
cases stop at 30 s for Hougoumont and 300 s for El Firdan. A profile counts
the starts of each kind of focus, audible reports, familiar background and
unplaced reports. Compare the same executable and packs in all four runs.

```sh
target/release/rb run --pack data/eras/1944 --scenario lanzerath --seed 1 --limit 1800 \
  --variant shared_attention --profile --quiet
node tools/benchmark-live.mjs --json --variant shared_attention out/budget \
  brecourt:180 hedgerow:240 lanzerath:120 el-firdan:120 hougoumont-1815:30
```

Before the catalogue expansion, the browser check opened all 145 live templates for 124 scenarios in
21 packs, advanced one second and decoded their first documents. It establishes
startup coverage only. The two El Firdan seed 1 runs were also followed to
completion, comparing vehicle tracks, motion and each holder's picture at window
cuts. At a shared boundary, the pose is continuous but an event resolved on
the new tick can change the state immediately. An exact seek uses the newer
window.
