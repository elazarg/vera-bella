# Family selection for transfer checks

The 26 scenario rows in [coverage.json](../coverage.json) at `01b2e7c` give 19 distinct family IDs. [families.csv](families.csv) keeps one row per family in first-appearance order. The pack is the first component of each case ID. The source is the first scenario file per family at the coverage revision `e9d7cb358b6c08064366e8bbffc6982378aefe57`. All variants share their family's pack and must stay together in each split.

## Coding rules

We assigned these labels from the frozen pack IDs and scenario descriptions before comparing groups. For each leave-one-group-out check, reserve every family with the selected period or theatre. Evaluate the two partitions separately.

| Period | Packs | Families |
|---|---|---:|
| medieval | 1415 | 1 |
| napoleonic | napoleonic | 3 |
| late-19th | 1863, 1879 | 2 |
| 1914-18 | 1916 | 2 |
| 1939-45 | 1940, 1943-pacific, 1944 | 8 |
| post-1945 | 1973, 1982, 1991 | 3 |

Theatre groups follow the location depicted. We group France, Belgium and western Germany together, separate Finland as northern Europe, and assign Calabria to the Mediterranean. The Western Front label for `raid` supports only a broad northwest European assignment. For `jungle-patrol`, the pack supplies the Pacific setting. The Golan and Iraq share the Middle East group. East Falkland falls in the South Atlantic.

A named family refers to a specific historical event or part of one, even with a schematic portrayal. Two families describe representative situations. The generic `raid` has section `battle`, and `jungle-patrol` has section `drill`. We include both because they appear in the frozen family list. Section labels alone would misclassify these cases. Naming says nothing about fame or documentation quality.

## Limits

Northwest Europe accounts for 11 families. Six of eight theatre groups contain one family each. The medieval period has one family, and the post-1945 grouping spans several decades. A singleton result cannot separate the family from its setting. Restricting the sample to the 17 named families removes the Pacific entirely. Report group sizes alongside each estimate and treat these comparisons as exploratory.
