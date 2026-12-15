# How deep are the saved rosters?

The largest historical replay in this gallery contains **1,696 people in 26
groups, with two levels at most**. Its six roots have no declared parent.
On its larger side each of the two roots covers 602 people. The builds that produced
these files had four echelon labels through Company. New runs
of formed infantry use the [Battalion level](../../../crates/core/src/org.rs)
above Company as of `4a184eb`. They keep the same parent links. See the
[medical battalion study](../battalion/README.md) for a separate test of four
companies working through a shared office.

## Measured structure

The [report](rosters.json) covers all 17 entries in the local manifest's
`history` section, across 14 scenario IDs. Twelve entries for nine scenarios
have complete parent and echelon metadata. The other five have valid membership
lists but omit those fields. Their depth remains unknown.

The table pairs side 0 and side 1 in that order. Each person belongs to one
group. A root has `parent = -1`. Levels count the groups on the longest
root-to-group path, including both ends. Tree size sums direct membership
through all descendants. Separate roots remain separate even within one side.

| Scenario | People | Groups | Roots | Levels | Largest tree, people |
|---|---:|---:|---:|---:|---:|
| Hougoumont | 492 / 1,204 | 12 / 14 | 4 / 2 | 2 / 2 | 189 / 602 |
| Maida | 395 / 802 | 5 / 9 | 1 / 1 | 2 / 2 | 395 / 802 |
| Quatre Bras | 593 / 274 | 11 / 3 | 1 / 1 | 2 / 2 | 593 / 274 |
| Quatre Bras, 69th | 534 / 282 | 12 / 3 | 1 / 1 | 3 / 2 | 534 / 282 |
| Hougoumont, wall | 189 / 602 | 3 / 7 | 1 / 1 | 2 / 2 | 189 / 602 |
| Valley of Tears | 112 / 242 | 28 / 61 | 28 / 61 | 1 / 1 | 4 / 4 |
| Lanzerath | 22 / 140 | 4 / 17 | 1 / 1 | 2 / 3 | 22 / 140 |
| Flers, no vehicle | 41 / 31 | 5 / 4 | 1 / 1 | 2 / 2 | 41 / 31 |
| Brécourt | 13 / 53 | 3 / 6 | 1 / 1 | 2 / 2 | 13 / 53 |

Across these nine IDs one has maximum depth one, six have depth two and two
have depth three. Maida, Lanzerath and Brécourt each have two seeds with
identical structural counts. The table counts each ID once. Paired variants
can still represent the same historical encounter. One Quatre Bras variant
repeats the Company label along a single chain. Counting levels and counting
distinct echelon labels answer different questions.

These are declarations in the [initial roster](../../../crates/harness/src/export/replay.rs).
The audit does not observe later changes, parent behavior or historical
accuracy. The local gallery mixes builds, so the results describe these
saved files only. The wider [pack inventory](../coverage.json) uses
different inclusion rules and a later revision.

## Reproduce offline

Use the same original local gallery. Its generated replay files are ignored by
Git. The report includes the exact manifest SHA-256, individual build, scenario,
seed and SHA-256 of each decoded header prefix up to the comma before `frames`.

```sh
python3 -I tools/test_roster_depth.py
tools/roster-depth render/gallery/index.json | cmp - docs/research/structure/rosters.json
```

The [reader](../../../tools/roster-depth) follows the manifest's ordered parts,
including gzip, with [replay-audit](../../../tools/replay-audit) transport helpers.
All five entries missing hierarchy metadata specify compressed parts. Their
raw siblings refer to older builds. The reader checks file sizes, header identity
and any supplied side totals. It validates references, sides, unique direct
membership in both directions and the absence of parent cycles. Partial
hierarchies are rejected. It reads in 16 KiB blocks up to an 8 MiB decoded
prefix ceiling and stops at the exporter's compact `frames` boundary.
The tail and full payload digest are outside the scope of this check.
