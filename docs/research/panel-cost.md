# Offline panel inventory cost

Reading the historical panel inventory now takes two Git processes for a nonempty inventory. `git ls-tree -rz` supplies paths and blob IDs. A single `git cat-file --batch` reads the immediate TOML files in pack-then-file order. Reading blobs directly retains files marked `export-ignore` and avoids unpacking scenario, terrain, and other files outside the inventory. Working-tree mode still reads the local TOML files. [Implementation](../../tools/panel)

## Measurements

The baseline was the panel reader in `06700c6`. Both readers operated on the same repository and revisions on one pinned CPU. Each cell is the median of seven calls, with call order alternated after an initial equality check. CPU time is user plus system time from the Python process and its Git children. Wall time includes scheduling on the shared host. Subprocess counts were collected in a separate pass.

| Revision | TOML files | Bands | Git calls, before → after | CPU ms, before → after | Wall ms, before → after |
| --- | ---: | ---: | ---: | ---: | ---: |
| `c7f1270` | 23 | 86 | 30 → 2 | 155.94 → 65.49 | 215.73 → 130.01 |
| `b53ba3e` | 20 | 86 | 26 → 2 | 150.03 → 65.73 | 299.54 → 159.64 |
| `0468b7b` | 45 | 171 | 59 → 2 | 282.26 → 95.65 | 527.36 → 216.46 |
| `3406d62` | 49 | 171 | 63 → 2 | 302.16 → 102.38 | 626.26 → 192.55 |
| `06700c6` | 49 | 171 | 63 → 2 | 293.09 → 102.83 | 489.49 → 211.57 |

CPU time fell **56–66%** across the sampled revisions. These measurements cover Git reads and TOML parsing for the inventory. A separate equivalence check ran the stored baseline panel through the offline rescore operation at all five revisions. Parsed files, band records, rescore JSON, stdout and stderr matched exactly. The regression fixture covers ordering across similarly named packs, nested-file exclusion, CRLF input, malformed TOML warnings, revision errors, archive exclusions and separation from working-tree edits. No build or simulation ran. [Saved panel](../panel/baseline-c7f1270.json) · [Regression test](../../tools/test_panel_band_files.py)
