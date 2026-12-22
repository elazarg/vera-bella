# Live Rust simulation in the main viewer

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

`render/js/sim-worker.js` is the worker. The page asks for a time; the worker answers with the document of a window that holds it. Between requests it simulates up to 120 seconds beyond the requested time. The bright rail shows the current window and the pale rail shows additional simulated time. A run whose recorder holds more than 6 MB begins a new window on a whole minute: the person, vehicle, horse and belief tracks of a window begin at its start, while events, messages, the trace, care and vehicle hits always cover the run from its beginning. Closed windows are kept and served again, so going back needs no simulation.

### Saved points

A copy of the engine's memory between calls is a point the run can resume from. The worker keeps such copies as it closes windows. A gallery entry can also name published ones (`sim.snapshots`): each is the gzip of the memory at that time as its difference from the memory at the start, which the page has anyway once the run is opened. With the engine built with `--features zeroing` (freed memory is zeroed) a saved point is roughly the live state: 0.2 MB for a platoon drill at 5:00, 0.7 MB for Brécourt at 7:30, 1.8 MB for Nanshan at 15:00, 3.3 MB for Kommerscheidt at 5:00 (without zeroing 0.35, 1.9, 5.4 and 6.4 MB). `tools/gallery-live.mjs` publishes a saved point only after the run resumed from its file reached the next saved point with the same memory, byte for byte, and from the last one the same end (result and log) as the uninterrupted run.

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
