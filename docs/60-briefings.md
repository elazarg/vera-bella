# 60. Who knows the starting positions?

15 December 2026 · [Project review](59-project-review.md) · [Authoring](11-scenario-authoring.md#2-template) · [Comparison command](../crates/harness/src/cmd/briefings.rs)

A change of briefing can alter the first decision even when a person's stated reason and spoken words stay the same. The clearest example was a small edit to the [two-listener relay](../data/eras/1944/scenarios/relay2.toml). We moved the first listener from [230, 100] to [390, 100] in a temporary copy. The leader started at [200, 100].

| Seed 1, first decision at 0 s | Organization | Unit | None |
|---|---|---|---|
| First listener's starting position supplied to the leader | Yes | No | No |
| Leader's requested destination, metres | [304.1, 100.7] | [219.7, 111.3] | [219.7, 111.3] |
| Requested pace | Quick | Walk | Walk |
| Same spoken instruction to the other listener | Yes | Yes | Yes |

The leader's reason in all three runs was “giving an order by voice”. Comparing the text of the explanation alone would have missed the change. The [regression test](../crates/harness/tests/comparison_inputs.rs) builds this variant in a temporary pack. The repository's scenario stays unchanged.

**Keep the existing default while authors document who attended each briefing.** An organizational link alone is weak evidence that two people had exchanged exact positions. Choose the narrowest scope the exercise or sources support. More selective briefings could eventually name the actual attendees, or give a shared destination with an uncertain last position. A scenario can test that distinction before the engine acquires another option.

## Three unchanged exercises

The [kernel](../crates/sim/src/kernel.rs) gives each person one starting record per other person in the group, skipping those still waiting to arrive. `organization` groups everyone under a shared root, `unit` groups direct members and `none` supplies zero records. Later observations can update memories under all three policies. Each of the following comparisons ran all three policies for the same scenario and seed. Each row lists seeds 1 through 4 in order.

| Exercise | People | Decisions compared per seed | End times in seconds |
|---|---:|---|---|
| [Two listeners](../data/eras/1944/scenarios/relay2.toml) | 3 | 265, 271, 264, 264 | 145, 149, 144, 144 |
| [Two bearers and a practice patient](../data/eras/1944/scenarios/drill-team-patient-transfer.toml) | 3 | 71, 67, 70, 70 | 35, 33, 34, 34 |
| [Company road march](../data/eras/1944/scenarios/march.toml) | 123 | 20,805, 21,465, 20,829, 20,987 | 2,325, 2,411, 2,334, 2,363 |

The three policies agreed at **85,428 decision points** across twelve comparisons, including each ending and its time. This is a count of baseline calls. A matching pair of alternatives counts once. The relay has three single-person units. The support exercise has one three-person team with [assigned roles and destinations](../crates/sim/src/drills/care.rs). The road march lets quiet groups advance together. These are useful controls with limited demands on memories of distant colleagues. The results leave open how priorities change on a larger active roster.

## Storage at initialization

A group of size *n* gets *n* × (*n* − 1) directed records. The old implementation filtered out the reader and grew each vector in steps. The new one reserves exactly the known count and copies the two slices on either side of the reader. Roster order and the contents of the records stay the same.

| Case | Organization records | Previous bytes | Current bytes | Unit records | Previous bytes | Current bytes |
|---|---:|---:|---:|---:|---:|---:|
| Two listeners | 6 | 384 | 192 | 0 | 0 | 0 |
| Practice patient | 6 | 384 | 192 | 6 | 384 | 192 |
| Road march | 4,920 | 251,904 | 157,440 | 1,248 | 57,216 | 39,936 |
| [Hougoumont roster](research/structure/README.md), setup only | 789,436 | 42,242,048 | 25,261,952 | 150,988 | 6,300,160 | 4,831,616 |

With the same 1,696 people and the same organization briefing, reserved space fell by **40.2%**. Changing to a unit briefing would remove **80.9% of the records**, a separate decision that changes what people know. All four cases showed zero records and zero reserved bytes with `none`.

Each value sums the capacities of the personal position vectors multiplied by the native size of a `FriendMark` (32 bytes here). These figures exclude vector headers, allocator overhead, temporary groups, later growth and the rest of the simulation. Whole-process peak memory needs a separate measurement. Large shared briefings still grow quadratically.

## What an unseen edit can reveal

The paired [map reader test](../crates/sim/tests/observations.rs) runs two copies with `[map]` option `believed_maps = true`. One world adds a partition far from the reader. Before the fix the two maps showed the same geometry, yet one reported versions (0, 1) while the other reported (0, 0). A controller could discover that something had changed. A reader who knew an earlier edit could also see the world's edit log disappear on the next unseen change.

The personal map now keeps the feature and sight counters from the last known state and omits internal history, including when the reader is fully up to date. The test compares geometry, counters, log length and requests, then moves the reader to the site. Only the reader who encounters the partition requests a stop. It repeats with an earlier known edit. A [separate test](../crates/core/src/terrain.rs) covers a feature change that leaves the sight counter unchanged.

Two limitations matter. Scenarios still supply current terrain by default. With believed maps enabled, a person learns edits in order, so one missed edit can delay learning an unrelated later one. The cache can also hold a full copy of the terrain arrays for each distinct state in use. A useful next test would place a second, clearly visible change after an unseen one and track what the reader should learn about each place independently.

## Reproduction

Use a native `fast` build of `797f81e` with the built-in 1944 pack `5cf1857f3844d286` and Napoleonic pack `d7235dd1579dadeb`. The previous allocation was measured with the same counter on the growing vectors in the earlier kernel (`git show 1ef7daa:crates/sim/src/kernel.rs`). For a shared checkout follow the [development loop](08-dev-loop.md). On a standalone checkout with `rb` on the path, run the following.

```sh
export RB_WIP=1 RB_THREADS=2 RB_SIM_THREADS=1
rb briefings --scenario hougoumont-1815 --seed 1
for seed in 1 2 3 4; do
  rb briefings --scenario relay2 --seed "$seed" --compare
  rb briefings --scenario drill-team-patient-transfer --seed "$seed" --compare
  rb briefings --scenario march --seed "$seed" --limit 3000 --compare
done
cargo test --locked --profile fast -p rb-harness --test comparison_inputs briefing
cargo test --locked --profile fast -p rb-sim --test observations
```

The command prints the authored scope, options, seed, build and pack. Without `--compare` it stops after setup. With the flag it keeps all three worlds in memory, advances one tick at a time and checks in roster order. It compares requests before arbitration, stated reasons and active order IDs. A controller returning no requests is distinguishable from one that never ran on that tick. The comparison stops on the first difference or the first ending. Matching results establish agreement on these outputs over that window. Personal memories can differ throughout.
