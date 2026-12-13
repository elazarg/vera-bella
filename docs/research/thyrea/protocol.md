# Thyrea | First-run protocol

Selected for an unusually explicit paired headcount and a test of scaling beyond the existing Classical drill. Purposeful sample, known story, no previous Thyrea simulation found in the project. Keep this family out of future untouched evaluation sets. Do not use the reported ending to tune the setup, select a seed, or grade the model.

| Input | Basis |
| --- | --- |
| Two groups of 300, Argos and Sparta, no other participants | [Herodotus, Histories I.82](https://www.koxkollum.nl/herodotus/HerodotusI.pdf#page=130), narrative claim, no independent roster. Only the initial contest. |
| People and organization | D, borrowed fifth-century Classical templates from hoplites.toml at bcecfde. This is a later proxy for an Archaic setting. Count the two generated leaders within each 300. No faction adjustment. |
| Terrain and movement | D, authored neutral field. Retain the ridge-open map dimensions and approximate starting separation, remove relief and wind, mirror starts across the midpoint and give both groups the same task. No local survey or known starting layout. |
| Duration | D, reuse the drill's 240-second gallery window. The scenario schema assigns side labels but only the clock ends the sample. |

Freeze the scenario and these choices in Git before stepping the clock. Use the committed engine without local pack changes. Publish the first seed (1) even if it looks poor. No search or reroll. Only roster and load checks before the run.

    RB_WIP=1 RBQ_REMOTE=none tools/rbq run -q --cpus 1 --rev <freeze> -- replay --scenario thyrea --seed 1 --limit 240 --hz 2 --out <absolute-output-path>

Check the recorded totals, report the first one-second snapshot with an opposing pair within two metres (a proximity marker only), and show each side's recorded status counts at cutoff. Keep the entire time series available. Do not assign victory, extrapolate to the narrative ending, or infer historical validity from one realization.
