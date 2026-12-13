# Which simulation assumptions travel?

[Explore the comparisons offline](report.html) · [Family classifications](selection.md) · [All splits and counts](design.json)

**Use a shared rule when the process is the same. Estimate local inputs
from evidence available before the test.** Require a held-out comparison
before giving a period, theatre or pack its own correction. A label such
as 1973 may stand in for a particular dataset, setting or authoring choice.

## What can be separated today?

The roster snapshot has 26 scenario definitions grouped into 19 historical
or representative families. They cover six period groups and eight theatres.
Eleven families come from northwest Europe. Six theatres have a single family.
The [classification rules](selection.md) are research choices.

| Crossed factors | Occupied / possible | Complete 2 × 2 comparisons | Independent interaction contrasts | Contrasts among named cases | Contrasts without recorded fits |
|---|---:|---:|---:|---:|---:|
| Period and theatre | 11 / 48 | 0 | 0 | 0 | 0 |
| Period and scale | 10 / 24 | 1 | 1 | 0 | 0 |
| Theatre and scale | 12 / 32 | 1 | 1 | 1 | 0 |

Scale uses the larger initial side and the [existing headcount bins](../README.md).
Grouping every variant in its family protects the training split. Multiple
scales in one family would put all its variants in each relevant test set.
Such a family is omitted from scale contrast counts to prevent one event
filling two cells. No family in the current sample spans two bins.

**The key limitation is the pattern of the gaps.** No pair of periods
shares two theatres. Even an indirect comparison through a longer chain
cannot recover a missing period–theatre cell from the other occupied cells
under an additive model. Three disconnected groups remain. The post-1945
cases cover the Middle East and South Atlantic, with neither theatre
represented in earlier periods. A separate 1973 case in Sinai would test
another setting within the broad Middle East group. It would leave this
particular gap unchanged. The coarseness of the geographic labels matters.

The period–scale comparison spans 1914–18 and 1939–45 in the two smaller
bins. It disappears among named events. The theatre–scale comparison
spans northwest Europe and the Middle East in the two middle bins,
but the period groups differ too. These are opportunities to compare
matched measures. They do not by themselves isolate causes.

### How to improve the sample

1. **Add a missing comparison.** Try the 1914–18 northern Europe cell
   in the interactive grid. Together with northwest Europe and 1939–45
   this makes a first period–theatre comparison possible. A 1939–45
   Mediterranean case would also complete a comparison with the Napoleonic
   period. These are proposed sampling cells. They carry no result.
2. **Connect the more recent periods.** A single new link between isolated
   groups helps estimate relative averages, but a second distinct link
   is needed to test whether the period difference changes by theatre.
   For example, the combination of 1939–45 Middle East and post-1945
   northwest Europe would complete that rectangle.
3. **Match what is observed.** Start with comparable administrative or
   movement records, identical timing definitions, and explicit ordinary
   observation windows. Preserve missing values. Separate synthetic checks
   from named cases. Keep the [Sinai review](../sinai/README.md) retrospective.

## Shared mechanisms and measured variation

| Question | Evidence | Decision |
|---|---|---|
| Do twelve era packs implement the same underlying pedestrian rules? | [Code and inheritance audit](movement/README.md). Six profiles originate locally, six inherit. Identical values and common code are evidence about implementation. | Keep the equations shared. Check overrides against independent measurements before changing them. |
| Does cheaper simulation change the weather rule? | The walking test failed on wet ground before the fix. The group model still used 1.4178 m/s in the test where the detailed rule implied 1.2760 m/s. | [Correction at ddcab03](../../../crates/sim/src/fidelity.rs) applies the live factor once to pedestrians, including followers. The group model still approximates route slope and posture. |
| Can local environmental rates improve a shared model? | [Daily weather study](climate/README.md) on 28 station-years. Local seasonality with shared persistence lowered region-balanced Brier loss from 0.16079 to 0.15597. | Keep local seasonality separate from persistence. Fully local and partially pooled estimates were close. No station observations were turned into movement parameters. |
| How much elapsed job time generalizes? | [Archived workload study](cost/README.md) on a separate 28-job panel, including nonhistorical fixtures. Roster size improved error in 22 of 23 family splits and four of four pack splits. | Use size in runtime estimates. The extra pack adjustment was small and unavailable for an unseen pack. These records do not measure CPU seconds. |

### Statistical interpretation

Represent the two classifications as two lists of levels. Each occupied
cell joins one level on each list. The rank of a model with a separate
additive effect for each level is the total number of represented levels
minus the number of connected groups. The number of occupied cells above
that rank counts linearly independent differences the additive model cannot
absorb. A 2 × 2 rectangle supplies a difference of differences. A longer
cycle also supplies a contrast. Independence in this calculation is
algebraic. The observations may still share sources and authors.

The [tool](../../../tools/context-audit) reports whether a cell's mean
could be estimated after removing the whole cell, assuming additive
effects and a comparable response. This requires an alternate path between
its two levels. It also exports explicit train and test family lists for
family, pack, period, theatre and scale splits. Historical labels and fit
flags remain retrospective. A row with no recorded fit can still be exposed.

## Reproduce

From the repository root, Python 3.11 or later suffices for the design,
saved workload refit tests and climate analysis. The movement audit uses
Git history. See each report for input provenance.

```sh
tools/context-audit | cmp - docs/research/context/design.json
python3 -B tools/test_context_audit.py
python3 -B docs/research/context/climate/weather.py | cmp - docs/research/context/climate/results.json
RBQ_REMOTE=none tools/rbq test --cpus 2 --rev ddcab03 -- -p rb-sim --test foot_weather
```
