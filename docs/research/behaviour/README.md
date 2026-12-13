# Evidence for individual and collective behaviour

**Model three processes separately.** A person can act, a group can decide, and an observer can record some part of either process. A group decision is one event even when hundreds of people respond. A synchronized response can occur without any group decision. Treat these as competing explanations to test.

[Process register](registry.toml) · [Parameter audit](inventory.json) · [Measurement audit](observations.json) · [Frozen study](protocol.md) · [Paired predictions](results.json)

## Parameterization

Use a separate clock and population at risk for each endpoint. A spell is one subject's uninterrupted period in a defined state. The subject can be a person, group, message–recipient pair or organization. Each spell belongs to one source family and episode. Personal history persists across episodes when identity is documented. Group membership has dates. When it changes, preserve the previous group and start a new membership interval. Never infer stable identity from a reused roster position.

| Layer | Candidate quantities to estimate | Observation needed to distinguish them |
| --- | --- | --- |
| Individual | Distribution of response delay, interruption and recovery by elapsed time | Repeated starts, pauses, returns and censored follow-up with identity |
| Membership | Stable person variation, shared episode variation, lagged peer association | Dated membership, changes in composition, independent common-cue timing |
| Communication | Issue, receipt, acknowledgement and adoption delays | Sender, intended recipients, relay lineage and a timestamp or interval for each observed step |
| Collective choice | Probability of changing, renewing or ending a directive by time in force | Decisions and intervals where the same authority could have changed course but did not |
| Organization | Succession delay, delegation, resumption of responsibility | Distinct vacancy, awareness, assumption of authority and first decision records |
| Observation | Coverage, selection and clock precision by source type | Independently dated intervals, explicit negative reports, overlapping accounts and known gaps |

The [register](registry.toml) defines 11 processes. Each entry states the evidence, eligible use and what it cannot identify. Scope includes the setting, level, clock and endpoint. A source grade describes provenance. Predictive validity in a new setting needs a separate comparison.

### A common calculation

[transitions.py](transitions.py) implements a discrete-time model with time since state entry. At elapsed interval a in context c, count every observed transition j and the people or groups that stay. The estimates sum to one.

```text
p(c,a,j) = [count(c,a,j) + w × reference(a,j)] / [at_risk(c,a) + w]
P(first change is j at a) = P(still in prior state before a) × p(c,a,j)
```

The reference is the fraction in the other eligible training contexts at the same elapsed time. Supply only comparable contexts. The pooling weight w is in equivalent observations. Zero gives local counts. Without a reference the estimator uses the local counts alone. This is a transparent starting estimator. It does not fit a population distribution of individual traits. An unseen context or an exhausted risk set supplies no local estimate. A zero count in a sparse cell gives no proof of impossibility.

* Mark the last complete interval before right censoring. A missing interval gives no stay. An event known only between dates remains an interval in the source ledger. This implementation excludes such events from point-time fits. Never assign them a midpoint by default. Informative loss to follow-up requires sensitivity bounds or a separate observation model.
* Use one process per table and one resolution per clock. Re-entry after recovery starts a new spell. Conditions that change during a spell need a time-varying extension. A change of context alone must not reset the elapsed clock.
* For simulation use, draw a waiting time and next state once from the fitted distribution conditional on history. Reconsider on a material change in context. Keep one shared group event and individual response times. A smaller simulation tick should only refine when a scheduled change is executed. This keeps work proportional to changes and avoids resampling every person each tick.
* Use group draws to represent common variation only when supported. Start with common cues, role and organizational context. Test a shared episode effect against conditionally independent responses. Add stable person effects only with identifiable repeat observations. A peer coefficient requires stronger identification than synchronized movement, as discussed by [Manski](https://users.econ.umn.edu/~holmes/class/2003f8601/papers/manksi_reflection.pdf). The transition approach follows the distinction between event types, elapsed time and state occupancy in [Putter, Fiocco and Geskus](https://doi.org/10.1002/sim.2712).

### What should vary across eras?

Share the definitions of observable events, clock semantics, nesting and competing outcomes wherever compatible. Measure the context before seeing the result. Candidate differences include assignment, continuity of membership, experience, prior workload, communication arrangements, authority to decide, group size and source coverage. Estimate only the terms with independent variation. Keep an unknown value for undocumented inputs.

A pack identifier is useful for grouping a test. It cannot tell us which attribute caused a difference. The [coverage analysis](../context/README.md) found no two periods observed in the same two theatres. Historical era and theatre offsets would be difficult to separate. Hold out whole families, including variant scenarios and overlapping sources. Compare one common law, partial pooling and separate estimates at equal scoring horizons. Choose model complexity in inner folds. Test a second population, scale or source type in an outer holdout. A random seed measures simulation variation and adds no historical family.

## What the project actually shares

At revision `d1f24a013392`, [inventory.py](inventory.py) resolves 18 selected settings through the base-pack chain in 12 committed packs. Of 216 slots, 207 use the compiled value. Fifteen names have one value across all packs. Seventeen compiled values are graded T (tuned) and one D (estimated). Only three names vary. The two direct sets of collective declarations, Classical and Napoleonic, match on all seven selected values and units. This comparison covers declarations. The controls applicable to a particular person depend on the active controller and state. Uncommitted packs and unrelated parameters are outside the audit.

The [Thyrea diagnostic](../thyrea/README.md) is an example of a shared assumption failing a plausibility check. Its decision rule treats a withdrawal as final. Duration, cancellation and renewal are testable properties. Future data collection should record when an instruction was reconsidered and when observation stopped. A record that ends early cannot establish irreversibility. This exposed case has no role in estimating its own replacement.

## Trial 01 | Does joint timing add anything beyond context?

The [experiment](https://doi.org/10.1371/journal.pone.0121227) by Bode, Holl, Mehner and Seyfried used the same participants under two sets of instructions and starting arrangements. [S1](https://doi.org/10.1371/journal.pone.0121227.s001) contains nine recorded cohorts of twelve, 108 people and 216 movement observations. Identity is unavailable across sessions. The authors' aggregate findings were known. I froze the [protocol](protocol.md) before extracting response times. This is internal cross-validation of a method in one study.

Each test excludes both sessions of one cohort. The table reports mean squared probability errors. The individual target is whether a person has started by a given time. The collective target is whether at least k people have started, scored over every k from 1 to 12. Lower is better within a column. Compare the last three columns within a row to isolate dependence at fixed individual timing.

| Training context | Individual | Group, independent draws | Group, 50% joint draws | Group, whole sessions |
| --- | ---: | ---: | ---: | ---: |
| All sessions | 0.07559 | 0.05999 | 0.05546 | 0.05442 |
| Equal mixture of all and matched | 0.06825 | 0.04440 | 0.04175 | 0.04165 |
| Matched conditions | **0.06601** | **0.03770** | 0.03772 | 0.03876 |

**Omit context and a collective effect looks useful.** Under pooling, preserving complete sessions improves the group score. Once matched, it worsens the mean by 2.8% and improves just four of nine held-out pairs. Matching improved individual prediction by 12.7% and helped all nine pairs. The evidence favors keeping the conditions distinct here. It is too limited to rule out shared influences. These folds have overlapping training sets. They do not constitute nine independent studies.

Mean reconstructed onset was 1.152 s in the independent condition and 1.823 s in the grouped condition. The published means are 1.21 s and 1.88 s. The paired difference agrees to 0.01 s. The absolute discrepancy of roughly one video frame remains unresolved. A post hoc shift of all onsets by one frame in either direction leaves both mean score differences unchanged because the scoring window contains the full response curves. No corrected offset was applied. The task bundles instructions, initial placement and prior interaction. It supplies no estimate of historical distress, obedience or peer contagion.

## Evidence beyond movement

* **Responsibility and authority.** The [succession evidence](../../42-source-sheets.md#21-command-passing-on-in-action) distinguishes learning of a vacancy, assuming authority and physical arrival. One account can support their order while leaving delays unresolved. Pooling timestamps for those three endpoints into an average replacement delay would change the quantity being estimated.
* **Individual and collective participation.** [Shils and Janowitz](../../42-source-sheets.md#20-a-position-that-gives-itself-up) describe individual, agreed and authorized decisions. Interviews selected after capture supply no denominator for estimating their population rates. [Costa and Kahn](https://www.nber.org/system/files/working_papers/w8627/w8627.pdf) examine longer-term service outcomes and company characteristics. That evidence motivates recording membership history. It cannot supply an instantaneous response coefficient.
* **Coverage.** In the [1914 diary](../duty/README.md), 19 of 31 days record patient work, five record its absence and seven are unknown. The data permit 19–26 days with activity. Neither endpoint measures motivation. The missing dates cannot be counted as inactivity.
* **Message observability.** [Eight saved traces](observations.json) illustrate the difference between deliveries and distinct subjects. Thyrea has three messages, 892 unique message–recipient pairs with addressed receipts, and 594 distinct recipients. Its code messages have no formal order IDs. No adoption can be linked by ID. In the two Flers clips, 176 and 100 receipt pairs each yield 46 linked adoption pairs. The clips differ in message mix and cover only 90 seconds. These are export diagnostics. Neither ratio measures willingness to comply. See the [trace schema](../../../render/SCHEMA.md#order-trace-v3).

## What could justify changing the simulator?

The next useful sample is a consecutive record of organizational decisions across ordinary and exceptional periods. Sample the calendar before reading outcomes. Pair the issuer's record with recipients' accounts when available. Keep unchanged intervals, reversals, missing addressees and uncertain times. Link each new record to a family and its source lineage. Score issue times, receipt coverage, response delay, reversals and group synchrony separately. Forecasting the final aggregate alone can reward an incorrect sequence.

For a runtime candidate, freeze its scope, source exclusions, independent test families and comparison law before fitting. Check calibration by time, the complete count distribution, return times and unresolved follow-up. Compare across group sizes and source quality. Carry uncertainty across a whole episode rather than redrawing parameter uncertainty every tick. Record execution cost per simulated hour. No historical coefficient was changed in this study.

## Reproduction

Python 3.11+ with the standard library. From this directory, run the following. The tests use the checked-in onset frames and need no network. The archive is needed only to repeat the extraction. The final command uses local saved replays. The JSON includes their hashes.

```sh
python3 -B test_behaviour.py
python3 -B inventory.py | cmp - inventory.json
curl -fsSL 'https://journals.plos.org/plosone/article/file?type=supplementary&id=10.1371/journal.pone.0121227.s001' -o /tmp/bode-s1.zip
python3 -B study.py /tmp/bode-s1.zip | cmp - results.json
python3 -B observations.py ../../../out/thyrea-first.json ../../../out/viewer-publication/gallery/*-s1.g*.json | cmp - observations.json
```

The derived frame counts in [results.json](results.json) are sorted within each session. The original [data and attribution](https://doi.org/10.1371/journal.pone.0121227.s001) accompany the PLOS ONE article. No raw identities or tracks are included.

## Trial 02 | Do nearby people add information?

[Protocol](../gumbinnen/clocks.md) · [Extraction and scoring](local_onset.py) · [All folds](local_onset.json) · [Bode et al. study](https://doi.org/10.1371/journal.pone.0121227) · [S1 data](https://doi.org/10.1371/journal.pone.0121227.s001)

The next half-second is the forecast target. In each of nine folds the model sees neither session of the held cohort while fitting. At prediction time it can use earlier observations in the held session. The first complete frame of twelve positions precedes or coincides with the time origin in each session. Some recordings start with entirely missing frames. Distances at that first complete frame define neighbours, with no use of subsequent paths. The 216 observed starts in 726 eligible intervals are repeated observations of 108 participants. No identities are linked across sessions.

Mean Brier score, lower is better. The last two columns each add one predictor to room progress, the difference between the selected pair's progress and that of the eleven other people. Middle uses the sixth and seventh closest. Each time bin has its own intercept. Fits are separate by instruction condition. The implementation uses a unit ridge penalty including intercepts. Each held session has equal weight.

| Instructions and observation delay | Elapsed time | Room progress | Two nearest | Middle pair |
| --- | ---: | ---: | ---: | ---: |
| Individual, current | 0.19630 | 0.19543 | 0.19689 | 0.19548 |
| Group, current | 0.14327 | 0.14322 | 0.13991 | 0.13989 |
| Both, current | 0.16978 | 0.16933 | 0.16840 | 0.16769 |
| Individual, 0.5 s | 0.19630 | 0.19595 | 0.19638 | 0.19686 |
| Group, 0.5 s | 0.14327 | 0.14211 | 0.14161 | 0.14285 |
| Both, 0.5 s | 0.16978 | 0.16903 | 0.16900 | 0.16985 |

The nearest pair improved the mean score by 0.000923 across conditions and helped seven of nine held cohorts. Under individual instructions seven folds improved but the losses outweighed the gains. With half a second of extra delay the pooled improvement shrank to 0.0000345 and five folds improved. S1 trajectories were smoothed over five frames. The delayed check limits the influence of very recent movement and smoothing. Changes in information age also change the amount of information available.

The middle pair predicted about as well as the nearest pair in the group condition. The fitted coefficients there have opposite signs in every current-information fold. Holding the room total fixed means movement among one subset leaves fewer starts elsewhere. Similar scores can therefore reflect different explanations. The comparison cannot establish imitation, group membership, who could observe whom, or a transferable lag. Keep these results separate from the assumed five-minute parameters in Gumbinnen.

To reproduce, use the S1 download above and run `python3 -B local_onset.py /tmp/bode-s1.zip | cmp - local_onset.json` in this directory. The new extraction preserves the published trial 01 report byte for byte.
