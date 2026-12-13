# Can roster size predict archived job elapsed time?

On this panel, a roster-only model predicts elapsed time better than a constant when entire families or packs are held out. The target is wall-clock duration on the same remote worker. Actual CPU time on that worker was unavailable, so this analysis makes **no CPU-time prediction**.

## Sample and results

The [saved panel](../../../panel/baseline-c7f1270.json) contains 28 completed, uncached jobs at revision `c7f1270`. Each job requested four seeds, with four remote cores allocated, and contributes one elapsed-time observation. The jobs span 23 families and four packs. Pack sizes are 18, 2, 7 and 1 for 1944, 1916, Napoleonic and 1973, respectively. Elapsed times range from 4.56 to 812.68 seconds.

The constant is the training mean log elapsed time. The roster model fits ordinary least squares of log elapsed time on log initial headcount. The third model adjusts the roster prediction by the mean residual in the job's pack, shrunk toward zero with four fixed pseudo-observations. An unseen pack receives zero adjustment. Each model is refit using only the training rows of each fold. Family splits use the pinned [family registry](../../../panel/families.toml), with conservative grouping of the two relay jobs, the shared crest fixtures, and the linked hedgerow, approach and march fixtures. Unregistered jobs without a documented link form their own folds.

| Holdout | Folds | Constant | Log roster | Log roster with pack shrinkage |
| --- | ---: | ---: | ---: | ---: |
| Whole family | 23 | 1.668 | 0.638 | 0.617 |
| Whole pack | 4 | 2.335 | 0.894 | 0.894 |

These are mean absolute natural-log errors, averaged equally over folds. The family roster model improved 22 of 23 folds and reduced the multiplicative error factor from 5.30 to 1.89. Pack shrinkage brought it to 1.85. The roster model improved all four pack folds, but the corresponding factor was still 2.45. There were three held-out jobs beyond the training roster range in the family splits and nine in the pack splits. The results file also gives job-weighted results, which give larger folds more influence. [Full results](results.json)

## Evidence and limits

- The saved panel uses an anonymous worker label. The analysis checks the original queue records for a single worker, matching revision, job arguments, completion and elapsed time. On remote jobs the panel computes its CPU field as elapsed time multiplied by allocated worker cores, capped at the run count. The local queue CPU measurement covers its SSH wrapper. Job 3435, for example, records 12.8 elapsed seconds, 51.2 estimated panel CPU seconds, and 0.12 measured local CPU seconds. Neither CPU field measures the worker's CPU use. [Panel collector](../../../../tools/panel) · [Queue measurement](../../../../tools/rbq)
- Initial headcounts come from archived setup-only `check-pack` output and committed inputs. The 1916 and Napoleonic receipts match the hashes of saved pack snapshots. Compared with the panel revision, those snapshots differ only in the validation file and a test fixture outside the panel. Their source revision differs in one downstream simulation-step file. The 1944 receipt matches the archive of the checked commit, and the intervening changes preserve its selected scenario files, organization, crew seat counts, and constructor behavior. Its loader edit only broadens acceptance of a staff-only formation. The 1973 count comes directly from two declared individuals and the crew counts for 88 four-seat platforms at the panel revision. [Reproduction and checks](analyze.py)
- The same worker and equivalent submission options improve comparability. These jobs shared that worker with other jobs and were submitted without exclusive allocation. Elapsed time can include startup and transfer overhead. Hardware, contention, host placement and future job options can shift the relation. Realized duration, outcomes and other post-run observations were excluded as predictors.
- The panel is a selected development sample. The four pack folds include a two-job pack and a singleton. The benchmark measures retrospective transfer within this archive, with some extrapolation beyond observed training roster sizes. Use it as evidence of an association with elapsed workload, with substantial remaining forecast error.

For job 3847, the archived 1944 pack matches `28f4a42` byte for byte. The roster code matches `baf6484`. The script checks the original queue revision by its SHA-256 digest.

## Reproduce

Run the following from the repository root using Python 3.11 or later. It reads the committed panel and archives under `~/.cache/rbq/jobs` and `~/.cache/rb-agents/K1/packs`. Override those directories with `--jobs` and `--saved-packs` if needed. A missing or mismatched archive exits without producing predictions.

```sh
taskset -c 0 python3 docs/research/context/cost/analyze.py > /tmp/panel-elapsed-results.json
cmp docs/research/context/cost/results.json /tmp/panel-elapsed-results.json
```
