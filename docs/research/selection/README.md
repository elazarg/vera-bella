# What makes it into a historical register?

This is an exploratory study of **reporting**, using the same broad register
for both comparison groups. It measures whether a numerical total is available.
It does not estimate the probability of an event, the size of a loss or the
accuracy of the simulator.

## Scope and provenance

The [Civil War Sites Advisory Commission report, p. 16](https://irma.nps.gov/DataStore/FileSource/Get/2274482?filename=Civil+War+Sites+Advisory+Commission+Report.pdf#page=16)
describes how significance criteria narrowed roughly 10,500 conflicts to 384
principal battles. The selection served preservation research. The designation
is an observable proxy for historical selection. Individual fame was not coded.

Contains information from Jeffrey B. Arnold's [American Civil War Battle Data,
version 11.0.0](https://github.com/jrnold/acw_battle_data/tree/ac4ec7822aa8fe92fe9aa4d011c88c02eca00131/build/acw_battle_data),
made available under the [Open Data Commons Attribution License v1.0](https://opendatacommons.org/licenses/by/1-0/).
The [pinned package metadata](https://github.com/jrnold/acw_battle_data/blob/ac4ec7822aa8fe92fe9aa4d011c88c02eca00131/build/acw_battle_data/datapackage.json)
identifies the sources, license and fields. This derivative retains dates,
classification, completeness indicators and links. It omits narratives,
individual names, actual casualty counts and results.

The [Dyer register](https://acw-battle-data.readthedocs.io/en/latest/resources/dyer_engagements.html)
covers different kinds of entries, including campaigns, operations and minor
events. It includes four 1860 starts. The unit here is a **register row**.
Entries can overlap or nest. The [crosswalk](https://acw-battle-data.readthedocs.io/en/latest/resources/dyer_to_cwsac.html)
is many-to-many. Each Dyer row is counted once, even if it matches multiple
principal battles. Nonempty links cover 377 of the 384 principal identifiers.
No link can also mean a mapping gap.

## How much more information do we get?

[register.csv](register.csv) uses the first 16 hex digits of SHA-256 on the
source slug as a key, checked for collisions. The total-present bit records
whether Dyer's Union casualty total field is populated, including explicit zero.
A blank may arise from incomplete reporting or inclusion in a broader return.
The comparison uses the Dyer field on both sides to avoid changing the source
with the selection criterion.

| Dyer rows | Linked to principal list | No recorded link |
|---|---:|---:|
| Any entry with a numerical total | 285 / 431 (66.1%) | 1,118 / 9,541 (11.7%) |
| Same start and end date | 209 / 316 (66.1%) | 924 / 7,575 (12.2%) |
| Literal singular “Skirmish” class | 9 / 26 (34.6%) | 593 / 5,449 (10.9%) |

A total is about 5.6 times as likely to be recorded in the linked group.
Even restricting to one-day records leaves a large gap. The narrowest
comparison has only 26 linked rows. No causal interpretation follows. Filtering
to complete records increases the linked share from 431 / 9,972 (4.3%) to
285 / 1,403 (20.3%). Training and validation selected on completeness alone
would both inherit this shift.

Only 59 of 384 principal rows supply the numeric total strength field in the
[CWSAC table](https://acw-battle-data.readthedocs.io/en/stable/resources/cwsac_battles.html).
Other descriptions may contain figures. That field cannot stand in for a
largest-side initial roster or an organizational echelon.

## Calendar comparison

[virginia-1863.csv](virginia-1863.csv) enumerates all 365 dates in a year
already represented in the project. Counts are **recorded starts** under
the respective Virginia state labels. Dyer has 564 on 244 days, the
[Phisterer chronology](https://acw-battle-data.readthedocs.io/en/latest/resources/phisterer_engagements.html)
has 102 precisely dated starts on 83 days, and the principal list has 18
on 15 days. The other 15 Phisterer entries give only a month and remain in
[statistics.json](statistics.json). Different records on a date can concern
different events. The sources may depend on common reports.

Seven dates have a precisely dated Phisterer start and no Dyer start.
On 114 dates no list supplies a precise start. Such dates are useful when
auditing coverage. They cannot be labeled uneventful without an independent
continuous log. This frame is already exposed for development. A predictive
study still needs separately withheld observations and an exposure denominator.

## Rebuild

From the project root run the following in a fresh output directory.

```sh
python3 -I docs/research/selection/extract.py --out ~/.cache/rb-agents/selection-recheck
```

Use `--local DIRECTORY` for four already downloaded source files. The extractor
checks every SHA-256, source keys, link targets and date order. It does not
download or execute source code. Compare the two CSV files and JSON against
the files here.
