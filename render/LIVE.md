# Live Rust simulation in the main viewer

## Full local simulator

Run `tools/watch` from the root after installing the Rust
`wasm32-unknown-unknown` target. It builds the browser engine, reads the
local packs, writes `out/watch/index.html` and serves the simulator on
loopback. Use `tools/watch --port 8080` to select another port. With a
prebuilt module, the equivalent standalone export is

```sh
python3 -B tools/viewer-offline --watch \
  --catalogue target/wasm32-unknown-unknown/release/examples/browser.wasm \
  --out out/watch/index.html
```

`tools/gallery-live.mjs catalogue --wasm FILE --out DIR` is the indexing
step. Use a fresh output directory. It calls the engine's `shelf()` on
all local packs, including those outside the built-in list and those
borrowing tables from a third pack. It includes unfinished scenarios and
labels them. Outcomes and trajectories are unknown at launch. The
`sim.pending` flag distinguishes these entries from the measured gallery
described below. The displayed duration is a ceiling until the worker
reports an end.

Scroll, pinch or use **+** to descend from the aerial camera. At close
range the view tilts down behind the person or vehicle in focus. Zoom
out to reverse the move. Empty ground stays aerial. Use **P** for a
direct switch. Aerial range depends on map size and screen shape, with
an upper limit of 460 m. **J** gives a separate full-map view. A copied
link can also resume partway through a descent.

Where a scenario specifies roads or tracks, the ground shows those
routes before anyone moves. The viewer estimates the centre and width of
each strip from the simulation grid. A fork may resolve into one area
of worn soil at coarse resolution. The paired ruts are old traffic.
They are also visible in Belief. A vehicle's new tracks come from its
movement during this run and are hidden in Belief. The Lanzerath setups
use the finer ditch and village geometry where available.

For a crossing, try [Remagen](http://127.0.0.1:8765/?scene=remagen-span&seed=1).
Follow the first file between the towers and zoom in under the truss.
The deck and the people on it use the same grade. On the tactical map
the overhead steel disappears. The canopy controls can also cut it away
in the field. [Crossing geometry and sources](../docs/bridge-viewer.md).

The **Scenarios** control opens the live catalogue. A row starts with a
random seed. Its details accept a nonnegative integer, including zero.
A URL such as `?scene=el-firdan&seed=7` reruns that experiment.
Use `?library=all` for the complete list, `?library=history` for the atlas,
`?library=first` for the new approximations and `?library=command` for
battalion duty. A campaign name also works, for example
`?campaign=American+Civil+War`. [Browse by theatre](../docs/battle-catalogue.md).
**New run** draws another seed.
When served over HTTP the URL records the selected scenario, variant and
seed. Rerunning at twice the time limit adds `extended=1` to that URL.
Back and Forward rerun the selected experiments. A seed link needs
the same engine and inputs to reproduce a run. The chain icon, **Copy view
link**, captures the current time, selection, camera and Belief mode.
The browser runs the same seed to that time and pauses. This can take a
while in a large battle. A loopback link works on the machine running
the server. Opening an HTML file directly leaves this button hidden.

The catalogue groups related setups on one row. The setup picker
accepts a custom seed. During playback the alternate setup buttons under
**Details** retain the seed and hearing options. **El Firdan** has one entry
with two variants. Choose **With missile teams** or **Without missile
teams**. The links `?scene=el-firdan` and `?scene=el-firdan-no-missiles`
still launch the corresponding variant. The **Historical background**
button appears in the catalogue details and on the battlefield. It opens a schematic map with a narrative and sources. Closing
it returns to the same filters or resumes the simulation at the same time.

A large simulation without published snapshots avoids duplicating
a starting memory image above the 192 MiB checkpoint budget. A rewind
beyond the cached windows then recreates the starting state from the
original module, pack and arguments.

### What a track means

On snow, marks on the ground follow the person's recorded distance and
estimated gait. Running, walking and crawling leave different impressions.
They fade between 65 and 180 simulated seconds. They do not affect what
the soldiers know. The tactical map and Belief hide them.

The live viewer retains up to 12 MiB of earlier snow marks per session
for infantry windows of up to 131,072 person-samples. A direct jump to a
checkpoint or a very large window can leave a shorter trail. Markers over
a dense formation thin out on screen. The people remain selectable.

## Taking the watch

The two [battalion exercises](../docs/battalion-roles.md) and the fictional
[Crossroads engagement](../docs/battalion-engagement.md) offer a live
decision. **Take the watch** pauses a tenth of a second before dispatch.
The browser enables each named post only after its request reaches the duty
book. Choosing a different priority restarts that seed with the matching
`relief_left`, `relief_right` or `relief_wait` variant and resumes from
the decision. The default takes the oldest accepted request. Use
`dispatch=left`, `dispatch=right` or `dispatch=wait` to share a choice.
Back returns to the earlier priority at the same clock time. The controls
use the unit names from the scenario. At Crossroads, `left` is West and
`right` is East. Choose **Stay with squad** before dispatch to keep the
reserve scout with the rifle squad. Links preserve that choice with
`scout=reserve` (the `relief_keep_scout` variant). The relief officer
must be on duty to make the change. The scout normally escorts the first
load. Click the highlighted status to follow the bearer. At a
handoff, the scout takes over the load and becomes the new follow target
for that button. The camera stays with the person you already chose.

## Reading Belief

Pause with **Space**, select a person or vehicle and press **B**. A
vehicle selection follows the acting commander or gun leader. Pick a
crew seat for one person's observations. **Fit** frames their contacts.
Select a mark to locate the estimate. Press **B** again to compare with
the full scene. **P** follows the subject in third person from either
view. Drag to orbit. **P** or **Esc** restores the previous camera.

- Teal marks are friendly, yellow unknown and orange hostile. Solid marks
  are current impressions. Open marks show earlier or indirect evidence.
  The list gives the source, age and estimated distance. Dotted circles
  show position error.
- A broad dashed blue arc shows where the observer expects opposition.
  **Briefing** means someone gave them that warning at the start.
  **From orders** means they inferred it from their own task. *Possible*
  and *likely* describe how much weight the expectation carries. It can
  be wrong. It gives no position or distance and leaves the counts unchanged.
- A recent warning or an unknown or hostile mark takes precedence over
  the expectation. A short solid orange arc shows a suspected threat
  direction. Someone can notice incoming fire without knowing its origin.
  Both arcs stay close to the observer in Aerial and Map.
- A visible shape may have an identity supplied by a report. Crew members
  can pass delayed, fallible warnings. The recipient must acquire a target
  through their own sights to engage it directly. A conscious wounded
  observer can keep receiving information. Once observation ends, the
  picture stays at that location with the evidence available at that time.
- The terrain is shared map context. Other actors, their effects and
  global combat statistics are hidden. **Order in force** refers to the
  order that controller is acting on. **Last order** is the latest one
  held when no active order is available. The inspector shows sampled
  evidence. The model also contains information that this view omits,
  including estimates of mines and safe lanes. Older recordings can only
  show the observations they saved.

Try [El Firdan at the start](http://127.0.0.1:8765/?scene=el-firdan&seed=1&veh=32&camera=aerial&belief=1&t=0&play=0).
The commander expects possible resistance to the west and has no contact
marks. Both variants use the same [opening estimates](../docs/11-scenario-authoring.md#210-expecting-opposition).
The scenario author chose the confidence and who heard the briefing.
The order specifies an objective near the canal.

At [30 seconds](http://127.0.0.1:8765/?scene=el-firdan&seed=1&veh=32&camera=aerial&belief=1&t=30&play=0),
compare **Commander** with **Gunner**. Distant armour
can be detected while the smaller, stationary missile teams go
unrecognized. Visibility, recognition, reporting delays and responses
to warnings are model assumptions. Neither the placement of individual
vehicles nor the appearance of the sand is an aerial reconstruction of
the historical battle. The [scenario notes](../docs/65-el-firdan-1973.md)
explain the historical evidence and limits.

## Three-sector export

The offline live export runs the observer simulation in a single dedicated Web Worker. The browser receives the Rust module, the selected scenario packs and the viewer assets. There are no recorded trajectories. Press **G** to select Nanshan, Stallupönen or Barrosa. Use the timeline to seek or the chapter buttons to change view. A green segment marks the buffered interval and diamonds mark saved restart points.

## Build and check

Install the project's pinned Rust toolchain with the [wasm32-unknown-unknown target](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html). The packer uses Python 3.11+ and Node 22 was used for the restart tests. From the repository root, with the changes committed, run

```bash
rustup target add wasm32-unknown-unknown
export RBQ_REMOTE=none
dir="$PWD/out/wasm"
tools/rbq test --cpus 2 -- --browser-wasm "$dir" 1904 1800
tools/viewer-live "$dir" --out "$dir/live.html"
tools/viewer-live "$dir" --snapshots 1904 --out "$dir/seek.html"
```

The first HTML builds checkpoints locally. The second includes two compressed Nanshan checkpoints. A fresh instance is constructed when switching scenarios, so local checkpoints disappear on switching or reload. Both files work from disk in Chromium with WebGL 2. The loader uses a classic Blob worker and built-in gzip decompression. Other browsers and phones have not been tested.

The build command also runs a test in Node. It advances the engine once a second and hashes the complete display samples of each third. It restores both saved states in reverse order, decompresses each into a fresh instance and checks the next third against the original hash. The duration must be a multiple of three, at most 1800. The default 90-second smoke test produces 30- and 60-second checkpoints. Short tests do not qualify for bundling as 10- and 20-minute jumps. Keep the same compiled module and inputs throughout, since rebuilding with a different build identifier can invalidate saved states.

For a native comparison on a clean checkout using the same era data, run

```bash
RB_WIP=1 tools/rbq run --cpus 1 -- replay --pack "$PWD/data/eras/1904" \
  --scenario nanshan-1904 --seed 1 --limit 1800 --hz 1 --no-legacy --thin 0 \
  --out "$dir/native.json"
tools/compare-browser "$dir/native.json" "$dir/1904-samples.json"
```

## How seeking works

Rust creates the same experiment as the native CLI and advances it through `Experiment::advance`. The browser uses one simulation thread and observes once per second. The live path shares the native exporter for terrain, people, per-person observations and visual effects. After an end check it releases consumed events and resets the inactivity cursor. The ordinary native log and full replay export remain available.

The worker keeps up to 46 display samples and asks the simulation to run ahead of playback. For a seek outside that window it chooses the latest available state at or before the requested time, restores it if appropriate and simulates the remainder. At most two checkpoints are saved at 600 and 1200 seconds. A first seek in the compact file can require the entire simulation up to that point. Even with both checkpoints included, a seek can require nearly ten minutes of simulated time. The viewer holds the clock while the worker catches up. A final outcome takes precedence over the nominal 30-minute horizon.

Checkpoints are copies of [WebAssembly linear memory](https://developer.mozilla.org/en-US/docs/WebAssembly/Reference/JavaScript_interface/Memory) between calls. A fresh instance restores the original page count and memory, then checks the engine tick. This relies on the current single-threaded module having no host imports or other mutable state needed across calls. A memory image does not generally capture arbitrary Wasm globals, tables or host resources. Package only trusted snapshots created with the identical module and inputs. The packer checks their digests. This format is private to the build and has no user-facing snapshot importer.

## Evidence and limits

* Nanshan, seed 1, 112 people. All 1,800 one-second arrays of quantized person records matched native Rust. The comparison includes position, facing, packed condition and count fields. It does not establish equivalence of all hidden state, targets, platforms, seeds or scenarios.
* Both restored Nanshan sections matched the corresponding uninterrupted WebAssembly samples. Retaining the complete event history produced 5,994,803 bytes of gzip checkpoints. Discarding consumed events reduced this to 3,388,079 bytes with identical segment hashes. For comparison, the earlier 1 Hz Nanshan recording with keyed tracks occupied 900,657 bytes at gzip level 6. This makes local checkpoint creation preferable when delivery size matters.
* The browser integration tests used the main viewer in headless Chromium with no network access required. The checkpoint file ran forward from 10:00, jumped past 20:00, returned to the earlier checkpoint and restarted. The 90-second tests of the other sectors restored from 30 and 60 seconds. They cover startup and seeking, with no claim of full-run native equivalence.
* Scope is the three dismounted [experimental sectors](../docs/research/three-sectors/README.md) with the same terrain and historical limitations. The current display keeps local action and condition changes. The log, timeline activity and inspector have limited history. Use the existing recorded viewer for a complete event trace. There is no human command interface.

## Any scenario, in the published viewer

The gallery of the published viewer simulates most of its entries in the page instead of holding their recordings. It uses a second set of entry points of the same engine and a second worker, beside the offline export above.

### What runs

`crates/harness/examples/browser.rs` exports `open`, `advance`, `emit`, `restart`, `result` and `shelf` beside `start` and `sample`. `open` takes a pack with the packs it stands on and the arguments `rb replay` takes, and builds the same experiment as the native command. The run is recorded by `Recorder` (`crates/harness/src/export/replay.rs`), which is the exporter of `rb replay` split into steps: `emit` returns the replay document of the run so far in the recorded format ([SCHEMA.md](SCHEMA.md)), so the page shows vehicles, guns, horses, wire and mines, beliefs, the order trace, care, moments and the whole log exactly as it shows a recording. The event log is kept, because drills, vehicles and the end-of-run statistics read it.

`render/js/sim-worker.js` answers time requests with a window of samples.
The bright rail shows the current window and the pale rail shows additional
simulated time. In runs with at least 768 people the worker returns the real
initial positions before advancing. The viewer requests the first movement
sample while setting up the scene. Other runs can send up to 12 simulated
seconds on opening. A seek needs a sample beyond the requested whole second
for interpolation, unless the simulation has ended. Once those samples are
ready, the worker checks the cost of the last advance before spending more
of a 330 ms look-ahead budget. A single advance may itself take longer. Under load the
page holds the clock while the worker catches up.

While paused the worker normally advances up to 120 seconds beyond the request.
It reduces that to 30 seconds for runs with at least 768 people or after closing
a document larger than 24 MiB of text. Look-ahead affects scheduling only.
The simulation applies the same ticks regardless of machine speed.

The recorder checks retained history at whole minutes (over 6 MiB) and every
15 seconds (over 24 MiB). At a cut, the next window carries current observations,
recent poses, stride distances and vehicle tracks forward. Messages, trace,
care, hits and the event log cover the run from the beginning. Marks for large
live runs are [grouped by observer](SCHEMA.md#beliefs-v3-additive).
A seek can reuse a closed document. If the worker is ahead, the viewer
can decode one adjacent window up to 1.5 wall seconds (at most 6 simulated
seconds) before reaching it. The visible model, inspector and activity
spans switch together at the shared sample. A seek outside both windows
releases the prefetched one. The worker cache retains at most 256 Mi units of
JavaScript string length. The count is in UTF-16 code units, independent of
the engine's internal storage. Oversized windows can be delivered directly.

### Comparing hearing on one seed

In **Belief** or **Details**, highlighted buttons show which experiments are on.
Changing either setting reruns this scenario and seed. It keeps the other
setting, observer and camera, then pauses at the same time or the earlier
end of the new run. Select a person to keep that individual across runs.
Selecting a vehicle follows its commander, who may change. The scenario
picker also offers both settings before launch.

- **Habituation** (`hearing=adaptive`) can leave a familiar pattern of
  distant fire in the background. The noise still masks other sounds.
- **Shared attention** (`attention=shared`) gives a person one brief focus.
  A sight or sound can direct free search. A message or a new task can
  temporarily take time from scanning. A dated notice of distant fire
  without a bearing says nothing about where it came from.

[Try both together](http://127.0.0.1:8765/?scene=hedgerow&seed=2&sel=39&belief=1&camera=aerial&t=199&play=0&hearing=adaptive&attention=shared).
At 3:19 Rifleman 39 has heard a familiar pattern and is now listening
north. Those are separate observations. A warning or a contact may give
a different direction. [How the experiments work](../docs/37-senses.md#13-shared-attention).

### Saved points

A copy of the engine's memory between calls is a point the run can resume from. The worker retains up to 192 MiB of checkpoint images including the initial copy. Larger runs can replay from the start. This budget excludes the live simulation, log, documents and UI. When loading a published point the worker applies its decompressed difference directly to Wasm memory, recreating the initial state if necessary. A gallery entry can also name published ones (`sim.snapshots`): each is the gzip of the memory at that time as its difference from the memory at the start, which is reproducible from the same inputs. With the engine built with `--features zeroing` (freed memory is zeroed) a saved point is roughly the live state: 0.2 MB for a platoon drill at 5:00, 0.7 MB for Brécourt at 7:30, 1.8 MB for Nanshan at 15:00, 3.3 MB for Kommerscheidt at 5:00 (without zeroing 0.35, 1.9, 5.4 and 6.4 MB). `tools/gallery-live.mjs` publishes a saved point only after the run resumed from its file reached the next saved point with the same memory, byte for byte, and from the last one the same end (result and log) as the uninterrupted run.

### Which entries are simulated

`tools/gallery-live.mjs measure` lists every pack's gallery runs with the engine itself and runs each to its end in Node on one core. `publish` then decides: a run is simulated in the page when it ran at 3 times real time or better where it was measured; where simulating the whole run takes more than a minute there, one or two saved points are added on whole minutes (one over 8 MB is left out). In the gallery of the morning of 13 December that was 88 of 111 runs simulated, and 27 saved points for 17 of them, 117 MiB: more than the compressed recordings of those runs would be, so the points buy the jump, not the storage. Slower runs keep their recordings. The gallery published at 21:04 UTC that day (engine at `aa5c213`) has 121 entries, 104 simulated (`publish --no-make --min-speed 1.2`: measured four at a time beside other work, so the bar was lowered and no points were made) and 17 recorded; it has no saved points, because a saved point is a copy of one engine build's memory and every rebuild of the engine makes them all again: a jump far into a long run waits for the simulation. Nothing in the page needs the measuring pass to simulate; the pass gives the list each run's outcome and length and finds the runs too slow or too large for the page. The measured speed, memory and saved points are in each entry's `sim`.

```bash
export RBQ_REMOTE=none
dir="$PWD/out/live"
tools/rbq test --cpus 5 -- --live-wasm "$dir" --features zeroing     # writes $dir/rb.wasm from the last commit
tools/gallery-live.mjs measure --wasm "$dir/rb.wasm" --work "$dir"   # packs as committed, never the working tree
tools/gallery-live.mjs publish --wasm "$dir/rb.wasm" --work "$dir"   # render/sim/, saved points, render/gallery/index.json
python3 -I tools/viewer-stage --json-names --out "$PWD/target/viewer-stage"   # then publish as docs/08-dev-loop.md §10
```

### Evidence and limits

* The recorder is the native exporter. Eight native replays (guns, tanks, horses, wire, mines, walls, umpire casualties; thinned and not) written before and after the split are byte-identical apart from the build id.
* The simulated runs are WebAssembly runs. Their outcomes, durations and losses in the gallery index come from the same engine in Node, not from the native binary; the two have been compared only for Nanshan (person records, above). A native run of the same scenario can differ where floating-point library functions differ.
* The page was checked in headless Chromium for an infantry action with guns (Brécourt), a tank action (Kommerscheidt) and a cavalry drill. Whether the frame that claude.ai shows an artifact in allows WebAssembly and workers had not been confirmed when this was written: a refusal is reported in the status line of the page.
* A window that begins after the start of the run has no tracks before its start: going back before it uses a kept window or simulates again from a saved point or from the beginning.
* Speeds were measured on the build machine with five runs at a time. A slower device plays the same run with more waiting; the page never skips simulation.


The inspector totals personal rounds and vehicle shot events separately.
When a recording window closes, the worker sends a compact event list to
the viewer. The viewer adds only windows that lead up to the displayed
window, so rewinding excludes later activity. A jump via a saved point may
leave an earlier interval unobserved. In that case the inspector labels
both counts with the time from which the history is continuous.
