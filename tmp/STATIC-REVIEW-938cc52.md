# Real Bellum static code review

Reviewed revision `938cc52` on 10 December 2026. This is a source review of the shared-checkout workflow, experiment harness, pack handling, replay export and viewer. The in-progress model and rendering edits are outside the findings. The checks below are proposed regression cases. No build, test, simulation or queue job was run.

**Fix the commit check and the result-cache key first.** Both can give a successful result for different inputs from the ones a developer believes were checked. The remaining changes can be made independently.

## Findings

### 1. High — The commit helper validates and commits different trees

`commit.sh` builds the queued snapshot of selected files, then passes the **live** pack directory to that binary. Another contributor's unfinished pack edit can block a valid commit, or supply a definition missing from the candidate. The history already records the former at `5e0a885`. Deleted paths are omitted from the build input, and the final path-limited commit reads the live files again after the queue wait. A passing build therefore says little about a deletion, a selected file edited during the wait, or a changed parent commit. [Commit helper](../tools/commit.sh) lines 38–57. [Queued snapshot](../tools/rbq) lines 203–241.

Use one candidate tree for the build, directory-pack check and commit, including deletion records. Bind the commit to the checked parent and selected contents. If either moves, report which input changed and recheck the new candidate. Keep the path-limited workflow, queue budget, and ordinary archive-based source copies. Use a disposable fixture to check an unrelated edit in the same pack, a deleted required file, and a selected file edited while the build waits. Only the candidate's contents should determine its verdict.

### 2. High — Cached validation can use the wrong scenario roster

`RB_WIP=1` changes the registry used by validation and `batch --scenario all`. The current 1944 pack contains two WIP battle entries, `singling-lite` and `hedgerow-company`. Both the Python queue and Rust cache key results by binary and arguments, omitting this setting. A default-roster validation can therefore satisfy a WIP request, or vice versa. The output can look entirely plausible. [Registry](../crates/sim/src/scenario.rs) lines 325–334. [Queue cache](../tools/rbq) lines 165–181 and 296–299. [Rust cache](../crates/harness/src/devtools.rs) lines 53–64.

Include the effective WIP boolean in a versioned key shared by both implementations. Versioning matters because an existing entry could have been produced in either mode. Keep directory-pack runs uncached and preserve reuse between the queue and `rb memo`. A small shared key fixture should match across languages for the same inputs and differ when only the WIP policy changes.

### 3. High — Quick validation drops a requested time limit

`validate-quick --limit 60` looks like a short validation run. The common parser consumes the limit into `o.limit`, but the command assembles each child invocation using only `o.rest`. The child runs with its default limit, and its cache key matches the invocation without the requested limit. There is a second budget issue here. With `--chunk 6 --max-runs 2`, the first six-seed chunk starts before the cap is checked. [Option parser](../crates/harness/src/devtools.rs) lines 149–165. [Child construction and stop condition](../crates/harness/src/cmd/validate_quick.rs) lines 80–104.

Forward the effective validation flags explicitly and reject a budget smaller than one full chunk before launching a child, or define how partial chunks contribute to the interval. A child-argument capture test can verify the limit and seed ranges without running the simulation. Preserve full-precision pooled statistics and equal-sized chunks for the existing interval calculation.

### 4. High — A comparison can finish successfully without usable measurements

`xab` prints a child failure, drops the pair and returns success, even if every pair failed. Failures concentrated on particular seeds could change the reported mean. The single-build `fingerprint` path also hashes child error messages into the total and returns success. In two-build state mode a successful child response with no digest becomes the literal `?`, so two missing digests can compare equal. [Paired comparison](../crates/harness/src/cmd/xab.rs) lines 52–69 and 80–87. [Fingerprint handling](../crates/harness/src/cmd/fingerprint.rs) lines 48–80.

Keep partial diagnostics and report requested, completed and failed pairs. Return failure for an incomplete comparison and validate each digest before caching it. Exercise one failed seed among successful seeds, a successful child that emits no digest, and a successful comparison of equal runs. Preserve the existing text fallback for older binaries and the distinction between an unavailable numerical metric and a failed child process.

### 5. Medium — Accepted text can produce unreadable replay JSON

`--variant` accepts arbitrary text and unknown variants only produce a note. The options writer wraps each variant in quotes without escaping it. A quote in a variant can therefore invalidate the replay, the options header and any gallery manifest carrying those options. The replay's separate escape helper also changes double quotes to apostrophes and leaves control characters untreated. The gallery already has a JSON string writer that handles these cases. [Option handling](../crates/harness/src/opts.rs) lines 89–91 and 195–202. [Options export](../crates/harness/src/export/mod.rs) lines 23–32. [Replay export](../crates/harness/src/export/replay.rs) line 27. [Gallery encoder](../crates/harness/src/cmd/gallery.rs) lines 58–71.

Share that writer across exported text fields. Round-trip a quote, backslash, newline and non-ASCII character through a real JSON reader and compare the decoded strings. Keep existing keys, legacy aliases, numeric precision and the current bytes for ordinary names. This change fits the project's dependency-free exporter.

### 6. Medium — Several replay sampling rates produce the wrong number of frames

With the normal 0.1-second simulation tick, the exporter computes the stride using integer division. At `--hz 4` it takes every second tick, producing five samples per second. At `--hz 6` it takes every tick, producing ten. The header records the requested rate. This increases file size and decoded memory even though timestamp-based playback still has the right duration. [Replay sampling](../crates/harness/src/export/replay.rs) lines 88–89, 113–114 and 172–173. [Schema](../render/SCHEMA.md) lines 114–127.

Schedule samples with an integer phase accumulator. In a ten-second unthinned fixture, check the timestamp sequence and count at 4 and 6 Hz, alongside the existing 1, 2, 5 and 10 Hz schedules. Preserve exact event timestamps, the final sample, the independent 1 Hz legacy track, and the viewer's use of each recorded timestamp.

### 7. Medium — A gallery refresh exposes a mixture of generations

Gallery workers write directly to stable replay filenames before the parent finishes collecting every pack. A reader can fetch an old manifest alongside a newly overwritten or partially written replay. A failed later child leaves that mismatch in place. The final manifest is also written directly to its public path. [Worker writes](../crates/harness/src/cmd/gallery.rs) lines 117–128. [Child results and manifest publication](../crates/harness/src/cmd/gallery.rs) lines 146–174.

Write a generation to a fresh directory, point its manifest entries to those files, and atomically replace the public index after all children succeed. Keep the previous generation available while its manifest is in use. Preserve relative entry URLs, manifest ordering and per-entry build and pack stamps. A failure injected in the last child should leave every file referenced by the previous index readable with its original contents.

### 8. Medium — A superseded replay download still consumes memory and updates the UI

The load token prevents an old request from installing its model, but the check happens after the response has been buffered, converted to text and parsed. A large replay can keep downloading after the user switches to a smaller one. Its progress callback can even put the old loading message back after the new replay has opened. [Replay loading](../render/js/loading.js) lines 68–87.

Abort the previous URL request on each new open, including when the replacement is a local file. Guard progress and expensive parse work with the current token. Keep the token check for local reads and history navigation. A delayed response A followed by a fast response B should leave B visible with a clear status, one successful history update and no subsequent progress from A.

## Contracts to preserve during later refactors

- **A seed identifies the same experiment across entry points.** Keep the tagged random streams, fixed merge order across worker counts, and the intervention applied after each kernel step. The existing run/batch/replay test is a starting point for changes to scheduling or export. [Random streams](../crates/core/src/rng.rs) · [Parallel merge](../crates/senses/src/par.rs) · [Experiment parity test](../crates/harness/src/experiment_tests.rs)
- **State fingerprints have a defined scope.** The legacy digest covers selected person, unit, event and summary state. It omits the final platform collection and deliberately strips the vehicle summary. A change confined to final platform state can escape this check. If exact identity of that state matters, add a versioned digest or focused assertion and keep the legacy comparison available for archived binaries. [Digest construction](../crates/harness/src/cmd/fingerprint.rs) lines 85–113.
- **Controller inputs, pack identity and replay compatibility are public boundaries.** Keep controllers behind the observation interface. Keep pack loading outside the tick loop, one selected pack per process, and file-order-independent pack hashes. Keep the test comparing embedded pack bytes with the directory version and check v1/v2 reader compatibility with small fixtures when changing the v3 exporter. [Controller interface](../crates/core/src/control.rs) · [Pack parsing and hashing](../crates/data/src/lib.rs) · [Embedded-pack test](../crates/harness/src/main.rs) · [Replay schema](../render/SCHEMA.md)
