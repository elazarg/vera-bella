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
