# Behaviour study 01 | Paired movement onset

## Question

Does context help predict individual response time? Once individual timing is fixed, does preserving common variation help predict group timing? These are separate tests. The result concerns a controlled civilian movement task only.

## Exposure and sampling

[Bode, Holl, Mehner and Seyfried (2015)](https://doi.org/10.1371/journal.pone.0121227) and [S1](https://doi.org/10.1371/journal.pone.0121227.s001), SHA-256 `cc46f7b887436ad91cc1ced83a7ee92d540da8c40bf8673ca2f920ea0d1d5fb8`. The article, including aggregate treatment findings, and the archive layout, README and opening coordinates have been seen. This is a retrospective method test. Freeze these choices before extracting times. No blind external claim.

Hold out one whole numbered cohort at a time, both sessions together. Nine pairs of sessions, twelve people each. Do not match participant columns across sessions. The tenth cohort was unrecorded. Group instructions, prior conversation and initial layout vary together. Treat them as a bundle. No participant-level significance test.

## Measurement

Use the supplied smoothed trajectories. Scale by the distance between the midpoints of D2 and D5 in the README, taken as 10 m. Record first speed above 0.75 m/s between consecutive observations 1/16 s apart. Use the earlier helper crossing minus 8 frames as the common time origin. Preserve negative times if observed. Require observed crossings for all fourteen tracks per session. Never silently discard a cohort. Describe paired cohort contrasts without interpreting them as causal peer effects.

## Forecasts

Predict the whole cumulative response curve at each 1/16 s from 0 through 5 s. Compare three training distributions. Use all sixteen remaining sessions equally, use only the eight with the same instruction bundle, or mix those two distributions equally. These are fixed comparison weights. No tuning or model selection. Use the individual empirical distribution to forecast whether a participant has started by each time. Then compare three joint forecasts with that exact same individual distribution.

* Independent sampling of twelve people with replacement.
* Draw a complete training session once, preserving all twelve times.
* An equal mixture of those two laws for the whole session.

The complete-session draw means a shared realization, without assuming social influence. These laws apply only at the observed group size. Evaluate the probability that at least k of 12 have moved for every k from 1 to 12. Score individual and count forecasts separately with mean squared probability error over the grid, averaging equally over people or count cutoffs, then equally over sessions and cohorts. Lower is better. Primary contrasts are matching versus pooled individual timing and complete versus independent joint forecasts with matching timing. Report all cells, paired fold differences and wins. No thresholds fitted to this experiment. The full-data curves are descriptive only. No parameter may be activated in a historical simulation from this study.
