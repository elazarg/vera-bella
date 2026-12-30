# Repeating the engine comparison

30 December 2026 · [Project review](../../68-project-review.md) · [Development loop](../../08-dev-loop.md)

These measurements compare the clean parent `97d6a808879d22e4cac0ebff8e4d13a906c5a2dd`
and the revised working tree. Both were Linux release builds with Rust 1.100.1.
The pack definitions and default doctrine settings were unchanged.

## Timed runs

[All twelve measurements](timings.csv) come from a Core Ultra 7 155U.
One simulation ran at a time, pinned to logical CPU 10, with a single worker.
Each case used seed 1. In pairs one and three the parent ran first. In pair
two the revised build ran first. The summaries, pack identity, options,
decision counts and calls to each measured stage agreed across all six
invocations of each case. Timing and memory figures are machine dependent.

The wall times cover the whole process, including startup, loading the pack
and writing the report. The stage times cover only the named section of the
simulation. Memory is peak resident set size reported by GNU time in KiB.
Divide by 1,024 for MiB. The [review](../../68-project-review.md) uses the
median of three observations in each column. With this few measurements,
a small difference is inconclusive.

For a standalone checkout, build both release binaries. On a shared machine,
follow the [queue instructions](../../08-dev-loop.md) for exclusive access.
In the commands below choose a logical CPU available to your account.

```sh
parent_dir=$(mktemp -d)
git archive 97d6a808879d | tar -x -C "$parent_dir"
(
  cd "$parent_dir" || exit
  RB_BUILD_ID=97d6a808879d CARGO_TARGET_DIR=target cargo build --locked --release -p rb-harness --bin rb
)
parent="$parent_dir/target/release/rb"
cargo build --locked --release -p rb-harness --bin rb
revised=target/release/rb
unset RB_DOCTRINE_ON RB_DOCTRINE_OFF
export RB_WIP=1 RB_THREADS=1 RB_SIM_THREADS=1
cpu=10
(
  set -eu
  for pair in 1 2 3
  do
    set -- "$parent" "$revised"
    if [ "$pair" -eq 2 ]; then set -- "$revised" "$parent"; fi
    for binary in "$@"
    do
      /usr/bin/time -f '%U,%S,%e,%M' nice -n 17 taskset -c "$cpu" "$binary" run \
        --pack data/eras/1940-france --scenario montcornet --limit 120 --seed 1 --profile
    done
    for binary in "$@"
    do
      /usr/bin/time -f '%U,%S,%e,%M' nice -n 17 taskset -c "$cpu" "$binary" run \
        --pack data/eras/1815-kgl --scenario la-haye-sainte-1815 --limit 60 --seed 1 --profile
    done
  done
)
```

The parent build uses a clean archive with that revision's label. The
development queue can reuse the equivalent build inputs at `f2f94c6`,
which reports an earlier label. Use the archive when an evidence packet
checks the exact revision.

Outside this comparison, running several large simulations at once made timings highly variable.
In particular, a contended revised La Haye Sainte run took more than
300 seconds. Use separate resources for bulk throughput measurements.

## Simulation state

[Saved comparisons](states.csv) include a one-second startup check
for seed 1 of all 124 scenarios and 22 completed longer comparisons.
The first 124 rows are the startup checks. The other rows include four
full Montcornet runs and 18 runs with a 300-second limit. All completed
comparisons agreed on the four reported fields. The full long sweep
below was interrupted. Only completed results are included.

The [fingerprint command](../../../crates/harness/src/cmd/fingerprint.rs)
compares the final clock and tick, people, units, events and selected fields
in the summary. It strips timing, some default values and derived fields
for compatibility with older versions. Vehicle and engineering summaries,
for example, are excluded. Equal fingerprints give evidence for the
specified runs and fields. They do not establish equality of every internal
cache, rendered frame or export. The [Montcornet study](../montcornet/README.md)
checks vehicle reports against the event records separately.

Use the same binaries and environment as above. To inspect one comparison
before starting a long job, use the first command. The loop specifies the
on-disk pack and every scenario in it, including unfinished work. The
long Montcornet run takes the place of its short comparison.

```sh
"$revised" fingerprint --vs "$parent" --mode state --jobs 1 \
  --pack data/eras/1944 --scenario brecourt --runs 3 --limit 300

(
  set -eu
  for file in data/eras/*/scenarios/*.toml
  do
    pack=${file%/scenarios/*}
    name=${file##*/}
    name=${name%.toml}
    runs=3
    limit=300
    if [ "$name" = montcornet ]; then runs=4; limit=2400; fi
    "$revised" fingerprint --vs "$parent" --mode state --jobs 1 \
      --pack "$pack" --scenario "$name" --runs "$runs" --limit "$limit"
  done
)
```

A limit is a ceiling. The scenario can stop earlier. Use `--no-cache`
for a fresh comparison, or omit `--vs` to print each run's state digest.
Keep the two experimental settings in [the cover study](../judgment/positions/README.md)
separate. Enabling the switch on a command that launches two children
would set the environment for both.

## Build identity

The revised binary reports `97d6a808879d-dirty`. More than one working
tree can have that label. The SHA-256 digests for this comparison were

| File | SHA-256 |
|---|---|
| Parent release | `e70a7ef446cd2f027f3f6cfbd81ec1d587d745d8300450f97c6c71542bcbe6f3` |
| Revised timing build | `b44227a9809b5adcf00cac1dfcafa8c427f4a81bc465ac3c41772de9766cca02` |
| Revised state comparison | `4b65d7e4503a00ba726f144663421020e4d8cd1fc0250322ec819c0c6811f2f2` |

The timing build predates the last changes to perception and the
additional observers. It is the one used for the [paired La Fière runs](../judgment/positions/README.md#repeat-the-paired-runs).
Build metadata, paths and compilers can change these file digests.
