# The Day Office

You have two couriers and three bags on the counter at 08:00. Which bag can afford to wait? Until the receiving registers open at 16:00, all you have to go on is the mail in front of you and what the couriers tell you.

This is a fictional field post. It tests one continuous day of work and one live role. The [measurement plan](protocol.md) was committed at `3573f9c` before the comparison. Both runs of each pair used the same arrivals and service times. We kept all eight pairs and left the movement model unchanged.

## Play a shift

Open the [offline build](#build-and-repeat) in a browser. Choose a bag, then send Ellis or Noor. A deadline is for the signature at the destination. The courier has to walk back and report before you can send them again. Waiting five minutes holds the desk while work already in progress continues.

* **Hand to AI** leaves your journal and pending calls with the relief clerk. **Take the desk** returns control with any new reports. Use **New shift** to change the day number or the relief policy.
* The clock stops at a choice. Between choices, pause and step a second to see a call and a reply arrive separately. The browser runs the Rust simulation in a local worker. Pause and takeover take effect at the end of the current request, up to five simulated minutes during normal play.
* At closing, compare **Assigned**, **Called**, **Pickup** and **Reply**. A decision reserves the courier. A received call actually starts the trip. **At office** records physical return. **Reported** records the clerk hearing about it.
* **Trace a bag** at closing shows how long it sat in the tray, the call and trip out, time at the receiving desk and the delay between signature and report. The diamond marks the deadline. The bar begins when the ticket opens. An unfinished stage runs to closing. Open **Full ledger** for each step to a tenth of a second.
* **Replay choices** runs your inputs again and compares the entire closing record. **Save shift** downloads the JSON. **Try this day again** keeps the incoming work and receiving times fixed so you can change one choice.
* **Open shift** checks a saved file locally, including in a new browser session. The current desk pauses. A second worker starts at 08:00 and replays the choices, then compares every field with the file. If only the version or pack label differs, it says so. Close the dialog to cancel the check or return to the desk. The file never replaces your shift.
* With both shifts complete, open a save for the same day. The comparison checks that the incoming bags match and lists only changed signatures. Earlier and later refer to the shift on your desk relative to the file. This checks reproducibility. It cannot establish who played a shift or where a file came from.

### Read an example

In [day 1, earliest deadline first](shift.json), ticket 10 came from bird 6 at 11:31. It waited almost ten minutes for Ellis. The Bridge signed at 11:56:43.1, after the 11:53 deadline. News reached the office at 12:05:37.6.

The last bag, ticket 18, left the tray at 15:44. The Bridge signed at 15:58:54.3, with 65.7 seconds to spare. Ellis was still on the way back at closing. From the desk you could count 17 reports. From the registers you can count 18 signatures, 17 on time. Those two counts of 17 describe different bags.

In the [browser run](played.json) we sent Ellis to the Bridge, handed over, paused, stepped a second, reclaimed the desk, waited five minutes at the next choice and handed it back. The wait delayed ticket 1's signature by five minutes. It still met its deadline. To see this in the browser, start day 1 with the earliest-deadline clerk and immediately choose **Hand to AI**. At closing use **Open shift** to check [played.json](played.json). Both shifts have 17 on time. Only the Harbour signature for ticket 1 changed. It was five minutes earlier on the uninterrupted shift.

## What persists through the day

The [office](../../../crates/sim/src/day.rs) reuses the three people and unit hierarchy of the second relay exercise on a flat map. All three are unarmed. Movement, carried mass, exertion, speech and hearing run through the same kernel for 288,000 ticks of a tenth of a second each. The office keeps a separate register of custody. Nobody resets between rounds. There is no global war or training switch.

The two rounds have independent walking space. The couriers still compete for
work and queue at the same receiving desk. They do not negotiate passing room on
the way there. This keeps the archived walking times reproducible when the
borrowed 1944 roster enables [battlefield foot traffic](../../69-real-time-design.md#how-much-of-a-body-to-simulate).
A shared, congested route would be a separate experiment.

The [pigeon post](../post/README.md) runs with ordinary conditions and an even allocation. Only the first transcribed copy of each bundle ready before closing adds work. Its old estimate of final delivery is discarded. Those bags and regular post draw on the same two people. Each destination has one abstract receiving desk. It serves arrivals in order, breaking ties by ticket number. Service takes 3–11 minutes, drawn by seed, opening minute, destination and bird, independent of dispatch order.

| Destination | One way from office | Regular bag | Time allowed | Time for a 1 kg transcription |
|---|---:|---:|---:|---:|
| Harbour | 1,800 m | 8 kg | 62 min | 33 min |
| Bridge | 800 m | 17 kg | 27 min | 22 min |
| Mill | 1,350 m | 22 kg | 37 min | 28 min |

Regular batches open at 08:00, 09:36, 11:12, 12:48 and 14:30 in table order. The final Bridge bag weighs 6 kg. Deadlines are capped at closing. The timetable, names, routes, loads, staffing and service durations are exercise assumptions.

The human and the AI can consult the same issued tickets, acknowledgments and spoken reports. During play the [worker](../../../render/day/worker.js) returns only the [desk record](../../../crates/harness/src/cmd/day.rs), including public distances and the local clock. Future mail, remote service, signatures, positions and physiology stay out of it. This is a restriction on the player interface. Anyone with the offline program and seed can independently simulate the day.

## What the choices changed

[All runs](comparison.txt) used the first available courier. Both policies break ties by ticket number. Signed but unreported bags are already included in the signature counts.

| Policy | Bags | On time | Late | Unsigned | Signed but unreported | Time waiting for a stamp to free up |
|---|---:|---:|---:|---:|---:|---:|
| Oldest first | 143 | 91 | 50 | 2 | 6 | 0 s |
| Earliest deadline first | 143 | 134 | 7 | 2 | 6 | 0 s |

The paired gains were 5, 5, 6, 6, 6, 5, 5 and 5 on-time bags. The mean gain was 5.375 per shift with a paired standard error of 0.183 across seeds. The timetable gives the longest trip the most slack and puts it first in every regular batch. That disadvantages the oldest-first tie break. The result measures the cost of that choice in this schedule. It gives little evidence about other schedules.

Couriers were scarce. No two couriers needed the same stamp at once in these pairs. A separate test forces two arrivals at one busy desk and checks that the second service waits for the first signature. There is no observed congestion effect here.

## How credible is the movement?

The [measurements](bench.txt) compare two different things. The speed comes from actual movement ticks. The extra power per kilogram comes directly from the existing walking equation. Both external values were known when we picked the checks.

* **Ordinary pace.** Both people on all eight seeds took the middle 20 m of a 30 m level walk at 1.500 m/s. This is 0.066 m/s faster than the 1.434 m/s mean for men aged 40–49 in [Bohannon and Andrews](https://pubmed.ncbi.nlm.nih.gov/21820535/). It lies inside the 1.25–1.55 m/s prediction interval for study means in the [updated review](https://pubmed.ncbi.nlm.nih.gov/36528509/). The pace is commanded and identical in all 16 trials. Age matching and variation in self-selected pace remain untested.
* **Cost of a load.** At 1.25 m/s on level ground, the model adds 3.2262 W/kg with the treadmill setting against 7.62 W/kg in [Huang and Kuo, methods and figure 5B](https://pmc.ncbi.nlm.nih.gov/articles/PMC3922835/). That is about 42% of the measured increase. Ordinary simulated ground gives 3.6950 W/kg. The calculation fits a line with an intercept to power at zero load and at a 3.8 kg frame plus 15, 25, 35 and 45 lb. Using the mean body mass of 71.1 kg approximates the eight participants. This comparison concerns the extra cost of load alone. It cannot establish a percentage error for total energy or an entire day's fatigue.

Treat the closing energy numbers as model outputs. The discrepancy deserves an independent load series before changing the equation. Neither check establishes how historical couriers performed.

## Build and repeat

Use a checkout with the Rust `wasm32-unknown-unknown` target installed, Python 3 for packaging and Node 20 or newer for the worker test and Chromium for the [browser test](../../../tools/test-office-ui.mjs). From the repository root, on a standalone machine, run the following. On a shared checkout follow the [development loop](../../08-dev-loop.md).

```sh
cargo build --release --locked -p rb-harness --bin rb
cargo build --release --locked -p rb-harness --example day_office --target wasm32-unknown-unknown
tools/day-office --out /tmp/day.html
node tools/test-day-office.mjs /tmp/day.html target/release/rb
node tools/test-office-ui.mjs /tmp/day.html
target/release/rb day --bench
target/release/rb day --compare
target/release/rb day --seed 1
target/release/rb day --seed 1 --oldest
target/release/rb day --seed 1 --tape '0:3,1:200'
```

The last example assigns the Bridge bag to Ellis, then hands over while the call is pending. To replay a save, supply its `seed`, its `review.tape` and `--oldest` if its policy was `Oldest`. Use the same build and pack. Without a tape the relief clerk starts immediately. The archived outputs used the `fast` profile. For that profile replace `--release` with `--profile fast`, use `target/fast/rb` and pass `--wasm target/wasm32-unknown-unknown/fast/examples/day_office.wasm` to the bundler.

Each accepted input records a tick and a code at the clerk's seat. Zero holds five minutes, 200 hands over and 201 takes back control. Assignment codes are twice the zero-based ticket index plus 1 for Ellis or 2 for Noor. Times in the file are ticks since 08:00. Ticket indices in JSON start at zero and the display starts at one. A missing stage is null. A stale choice, another seat, an unavailable courier or a skipped human decision is refused.

The [Rust tests](../../../crates/sim/src/day.rs) cover refusal, unseen service delays, an unsent call, a call in flight across handover, a shared stamp, matching human and AI decisions and replay of the shift. The [worker test](../../../tools/test-day-office.mjs) runs the bundled program, inspects the live journal and optionally checks the saved choice sequence against the native executable.

For the archived results we built commit `6876d8ec3408` with pack `32658a732ddd87d4`. Chromium opened the file offline, replayed the shift, switched policies and showed a new shift at 392 pixels wide. Replaying the following inputs in the native build matched the full parsed [browser record](played.json), including the closing register. This is a check on one version, pack and input history.

```sh
target/fast/rb day --seed 1 --tape '0:3,20:200,6030:201,12486:0,15486:200'
```

## Stopping point

This completes one shift, one restricted role, two external comparisons and a replayable review. The next useful check is a short first-time playtest. Can a player identify a bag they have heard about, a bag still awaiting word and a choice they would change? The role has no incapacity or succession, no alternate billets and no continuity to another day. There is no historical outcome score for this exercise.
