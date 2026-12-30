# Scale and performance evidence

The largest documented roster is a **3,321-person synthetic march** with 81 platoons, 324 elements, one side and no contact. The benchmark measures movement and the transition from entity to element fidelity. The project has evidence above company scale under those conditions. Dense perception, concurrent replications and viewer payload processing have separate cost profiles. [Benchmark implementation](../crates/harness/src/cmd/scale.rs) · [Original measurements](05-performance.md#126-cost)

The [real-time design](69-real-time-design.md#what-faster-than-real-time-means) adds
one-core browser-engine measurements, a dense engagement and a role roadmap.

## Simulation evidence

The historic benchmarks below cover different reporting windows. The simulated-seconds-per-wall-second figures include the initial period at entity fidelity. The two-minute runs show the effect of switching from dense pair tables to per-observer sparse rows, then using four threads.

| Synthetic roster | People | Earlier whole run / steady | Later two-minute measurement |
| --- | ---: | --- | --- |
| Company, 3 platoons | 123 | 5,300× over 30 min, 6,000–9,700× steady | — |
| Battalion, 9 platoons | 369 | 382× over 30 min, 770–840× steady | — |
| Regiment, 27 platoons | 1,107 | 90× over 30 min, 148–164× steady | 247 to 49 MB peak RSS, 2.2 to 1.6 s |
| Division, 81 platoons | 3,321 | 16× over 20 min, 29–31× steady | 2,048 to 120 MB peak RSS, 6.85 to 5.5 s on one thread, then 2.45 s on four |

The company figure comes from round 4 and the other whole-run figures from round 5, which ran on a heavily loaded host. Whole-run comparisons across these rows are indicative. The steady-state regiment profile still spent 40% of time in perception, 23% stepping elements and 15% integrating beliefs. Dense rows can grow even with the sparse representation. In a separate documented 1,197-person dense case, the measured peak rose from 585 to 687 MB, including per-thread scratch. The size of an active observation set, how long it stays dense, and the number of simultaneous replications all matter when estimating memory. [Round 4](05-performance.md#113-cost) · [Round 5](05-performance.md#126-cost) · [Pair storage and threading](05-performance.md#14-sparse-pair-storage-and-threads-inside-a-run-december-2026-docs09-wp-13-14)

### Current single-core march measurements

Local RBQ jobs at `3406d62` each ran a five-minute, single-side synthetic march with one allocated core and level of detail enabled. The jobs ran on a shared host. Simulator wall time measures the simulation loop. Queue wall and child CPU include startup and other process overhead.

| Job | Roster | Simulated duration | Simulator wall | Real-time factor | Queue wall | CPU time | Queue peak RSS | Element share |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 6025 | 3 platoons, 123 people | 300 s | 0.69 s | 433× | 1.09 s | 0.47 s | 43.0 MB | 66.6% |
| 6027 | 9 platoons, 369 people | 300 s | 2.55 s | 118× | 3.40 s | 1.27 s | 59.3 MB | 66.8% |
| 6028 | 27 platoons, 1,107 people | 300 s | 20.75 s | 14× | 21.34 s | 4.23 s | 89.0 MB | 66.9% |

All three reached their requested duration with every unit at element fidelity. The regiment recorded one refinement before coarsening again. The regiment took about 3.3 times the CPU time of the battalion for three times the roster. Its greater elapsed-time increase occurred alongside a much larger CPU-to-wall gap. These are individual shared-host measurements. They establish completion at regiment headcount on the inspected revision. The earlier 81-platoon record remains the largest documented march and comes from a different revision and time window. The job records and stdout are in `~/.cache/rbq/jobs/{6025,6027,6028}/`.

### Largest completed multi-side historical replays found

The largest roster found in the saved gallery manifests and their linked replay files is **Hougoumont, 1,696 people**. The generated manifest and replay agree on 492 on one side and 1,204 on the other. The saved seed-1 run at `b53ba3e` spans the full configured 1,800 seconds, with 1,800 replay samples from 1 through 1,800 seconds at 1 Hz. The queue job that generated the gallery, 3169, matches the revision and generation start time. Its wall and CPU totals are for the entire gallery. A separate older 1,690-person replay gives an individual-run cost for the same scenario family. [Gallery manifest](../render/gallery/index.json) · [Historical scenario documentation](07-napoleonic.md#11-hougoumont-18-june-1815-the-held-out-test)

| Saved case | People by side | Run coverage and sampling | Allocated cores | Queue wall | CPU time | Peak RSS |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Hougoumont, `b53ba3e`, job 3169 | 492 + 1,204 = 1,696 | Full 1,800 s limit, 1,800 replay samples, 1 Hz | 4 | 2,964.94 s | 4,180.64 s | 3,321.2 MB |
| Hougoumont, `a4843bf`, job 2618 | 486 + 1,204 = 1,690 | Full 1,800 s limit, 1,799 retained sample records at nominal 1 Hz, thinned export | 1 | 2,228.98 s | 2,171.34 s | 1,808.0 MB |
| Hougoumont, `e17cc5b`, job 2929 | 486 + 1,204 = 1,690 | Full 1,800 s limit, 1,800 replay samples, 1 Hz | 4 | 293.17 s | 1,056.47 s | 1,548.3 MB |
| Hougoumont, `226cf85` overlay, job 2726 | 486 + 1,204 = 1,690 | Explicit 60 s excerpt, 120 replay samples, 2 Hz | 4 | 15.61 s | 44.03 s | 1,247.6 MB |
| Maida, `b53ba3e`, job 3169 | 395 + 802 = 1,197 | Seed 1 reached its scenario end at 249 s under a 1,800 s cap, 112 retained sample records | Same gallery job | Same gallery job | Same gallery job | Same gallery job |

Side counts come from the source replays' `persons[].side` rosters. A thinned replay can span the complete simulation clock. A 60-second excerpt covers only its requested limit. The job totals measure process execution and export under each revision and configuration. They give workload examples, with per-replay timing available only for standalone jobs. The 300-second paired perception measurements in jobs 2717 and 2718 also cover the 1,690-person Hougoumont roster, with two observers in each process and a profiling cap rather than full-run coverage. [Profiling workload and limits](arch-review/perception.md#running-two-observers-on-the-same-history)

Headcount measures aggregate workload across sides. For example, two company-sized sides could have twice a company's roster while both still use company-level organization. The saved Hougoumont runs predate the explicit `Battalion` echelon. New formed infantry runs use it. The [medical battalion study](research/battalion/README.md) measures a separate two-hour support workload with shared headquarters. The run demonstrates a multi-side historical workload at the reported roster size through the scenario endpoint. Evidence for native battalion or regiment command behavior and sustained larger engagements would require separate measurements. [Generic echelon enum](../crates/core/src/org.rs) · [Authored formation data](../data/eras/napoleonic/org/french.toml)

### Saved queue costs

The retained job records quantify replay preparation costs. The queue measures wall time and child CPU time. It reports the highest RSS from its sampled process tree, the child resource record, and the simulator's printed peak when available. These figures include work outside the simulation clock and vary with requested output, revision and host load. [Queue measurement](../tools/rbq)

| Saved job | Work | CPUs allocated | Elapsed | CPU time | Peak RSS |
| --- | --- | ---: | ---: | ---: | ---: |
| 5992 | Directory-pack gallery plan | 1 | 0.29 s | 0.21 s | 38 MB |
| 5976 | One 90-second preview export | 4 | 4.61 s | 2.45 s | 60 MB |
| 2617 | Earlier gallery run | 5 | 37.5 min | 59.0 min | 3,782 MB |

All listed queue jobs completed with exit 0 and have execution measurements. Their local evidence is in `~/.cache/rbq/jobs/<id>/job.json`. The longest jobs include payload export and write costs. The queue accounts for build time separately.

## Streaming audit of staged galleries

`tools/replay-audit` reads a local manifest, opens one fragment at a time, and hashes the decoded payload in 128 KiB blocks. It handles plain payloads, ordered split files, and gzip detected from its first two bytes even if the signature is split. It checks the decoded length and any declared transfer length. With the raw originals available, `--source-dir` also compares the decoded and source SHA-256 digests. The command reads artifacts without generating extracted copies. It audits byte integrity; a browser run still checks rendering.

```sh
tools/replay-audit /path/to/staged/gallery/index.json --source-dir render/gallery
```

On one CPU, the test joined eight gzip parts for a saved 32,801,040-byte replay. The parts totalled 4,093,201 bytes. Both implementations verified the transfer length and decoded length, hashed the decoded payload, and matched it to the hash of the original. The whole-buffer baseline joined and inflated the fragments in memory and read the source whole.

| Implementation | Median elapsed over 3 runs | Median peak RSS |
| --- | ---: | ---: |
| Whole-buffer Python | 1.62 s | 89,352 KiB |
| Streaming audit | 1.53 s | 21,652 KiB |

The observed memory reduction was **76%**. The elapsed samples overlapped (1.24–2.15 s buffered, 1.21–1.55 s streaming). The useful gain is the lower working set when checking large files. The three trials produced byte-identical digest reports. The staged publication gallery also passed all seven entries. A temporary fixture exercised raw files, a single gzip file, raw and gzip multipart, an empty fragment, truncated gzip, missing fragments, incorrect declared sizes, source mismatch, and path escape rejection. No build or simulation was run for this audit.

### Streaming staging

`tools/viewer-stage` now copies raw and compressed payloads in blocks of at most 128 KiB. It writes a deterministic gzip candidate to a temporary file and keeps it only when smaller. The temporary file is removed when that replay finishes staging. The output still uses the same original filenames, fragment names, transfer sizes and batch order. The memory needed for payload copying is bounded by the block size and the gzip buffers. The temporary candidate adds disk use while a replay is staged. [Staging implementation](../tools/viewer-stage)

On one CPU, the production CLI staged a fixture containing only the saved 32,801,040-byte Marsh Creek replay. The 1 MiB file cap produced three fragments, totalling 3,087,794 transfer bytes. Across three runs per implementation on Python 3.14.4, the streaming implementation cut median peak RSS by **69%**.

| Staging implementation | Median elapsed | Elapsed range | Median peak RSS |
| --- | ---: | ---: | ---: |
| Original whole-buffer staging | 3.14 s | 2.14–10.67 s | 56,968 KiB |
| Streaming staging | 4.00 s | 3.38–4.08 s | 17,500 KiB |

The elapsed samples overlap on the shared host. The staged files, gallery manifest and served list were byte-identical across implementations, and the streaming audit matched both outputs to the original SHA-256. The small automated fixture covers plain and empty files, single-file gzip, both fragment naming conventions, fallback when gzip grows the payload, deterministic output and publication order. The benchmark and test used scratch galleries. [Staging regression test](../tools/test_viewer_stage.py)

### Trading upload size for CPU time

The optional `tools/viewer-stage --gzip-level 1` keeps the same packaging and
integrity checks. On the saved 12,937,230-byte Hougoumont wall fixture,
alternating levels 6 and 1 over three trials per level with 1 MiB fragments
gave median process CPU times of 0.547 and 0.140 seconds for `stage_replay`.
Level 1 used about 74% less compression and staging CPU time. Transfer size
rose from 2,161,099 to 3,174,288 bytes (47%). Each decoded replay matched
the source digest. The default remains level 6. These measurements concern
export processing only. Simulation stepping and simulation accuracy are
unchanged by the packaging options.

### Restaging mixed galleries

A later audit found six entries in the local 77-entry manifest with both
explicit compressed parts and older, differently sized files at their logical
names. The previous staging path opened those older files. This could replace
a current replay with a stale one. The new staging path honors ordered parts,
checks their lengths and decoded sizes, and retains verified gzip bytes.
A missing part fails staging even when a raw sibling exists. The gzip level
option applies to fresh compression only.

A full scratch stage using level 1 matched the manifest-directed source on
all 77 decoded lengths and SHA-256 digests (215,620,150 decoded bytes).
`tools/replay-audit --source-dir` now honors source manifest parts in addition
to raw originals. This is a local verification of the staging pipeline.
No hosted viewer was modified.
