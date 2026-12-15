# 52. What the historical panel can tell us

A detailed account can narrow the time of a handover to a few minutes. If the
account exists because the handover was extraordinarily late, it gives little
basis for estimating how often handovers run late. A second witness can improve
the timing estimate. The number of independent opportunities remains one.

Record three separate judgments for each claim.

* **Measurement.** Do the record and the simulated quantity cover the same
  people, start, stop, units and denominator? Is the source independent of
  the inputs? A value copied from an account into setup cannot corroborate
  that setup. Two accounts copying the same diary provide one line of evidence.
* **Exposure.** Were the outcome and related variants hidden when the model,
  scenario, primary question and analysis were fixed? A source reviewer who
  has never seen the simulation can still reveal the answer to the builder.
* **Selection.** Why did this opportunity enter the record and the panel?
  A case chosen for unusual conditions can test a conditional prediction.
  The rate in a defined population requires a defensible denominator, including
  uneventful windows. An obscure anecdote can be as selective as a famous one.

Use unusually detailed cases to check chronology, internal consistency and the
limits of a proposed general rule. For a richer case, specify the same minimal
inputs available in sparse records, lock a prediction, then reveal the extra
observations. This tests the value of the added information within the same
case. Keep that comparison separate from transfer to new families. Avoid
weighting by fame, page count or source grade.

The [chronology study](research/chronology/README.md) applies this distinction
to four historical openings. A landing imposes a constraint on who can be
present. A dated order can apply to someone already waiting. A witness's first
sighting tells us little about the time someone started moving. The study
keeps these observations separate and preserves the earlier runs for comparison.

## Reproduce the baseline

From the repo root, these commands use Git and stored results only.

```sh
tools/panel audit --rev a8d72df
tools/panel audit docs/panel/heldout-693c8c5-proof.json --out /tmp/proof-audit.json
python3 -B tools/test_panel_audit.py
```

The baseline is a8d72df9fb02b4ed8fe403bee4a13137fdd2b440. The audit reads the
pack definitions and fit annotations at that revision. It applies the reviewed
[family register](panel/families.toml) in the checkout, with its SHA-256 in
the export. Keep the register version alongside comparisons. An unlisted
scenario is unregistered even if its name resembles a known one. Review aliases,
shared sources and common inputs before adding a family.

The [December review](59-project-review.md#reading-the-evidence) reconciles later aliases.
Use `--registry-rev REV` to reproduce the register from a particular commit. The scenario
section and readiness always come from the revision under audit. Use `--strict-families`
to fail on missing scenario files or unregistered fitted and held-out cases. A prospective
instrument with no declared role can still be frozen before its outcome is disclosed.

| Scenario checks labeled held out | Checks | Scenarios | Families |
|---|---:|---:|---:|
| Exercises | 8 | 6 | 6 |
| Historical family with a fitted check or explicit fit | 34 | 14 | 9 |
| Historical family without a recorded fit | 45 | 6 | 6 |
| Total | 87 | 26 | 21 |

17 checks share their exact scenario with fitted checks. Including variants
and exercises raises overlap to 36. The six other historical families have
no verified blind status. The current register records purposeful selection
where [the dossiers](43-encounter-dossiers.md) document it. The other historical
cases have unknown selection for this purpose. The register covers the proposed
claims in `claims-next.toml` too. Unbuilt cases can have public outcomes.

There are 22 raw `fit_on` records, two with unknown origin. Each annotated
table counts once, even if several numbers share it. This measures
documented provenance. The number of independent free parameters remains unknown. A
matching scenario name anywhere triggers review. Use the resolved inheritance
audit in `tools/pack-lint` and [the ledger](28-calibration-ledger.md) to
establish actual dependencies. Pack-wide checks have no single family and are
excluded from this report. Source grades are reported separately.

## Read the diagnostic results

The saved proof ran at **693c8c5**, four seeds per scenario, 1,697 recorded CPU
seconds. It covers 24 of that revision's 84 held-out checks. Seven met the
band, 15 missed numerically, two returned undefined values. The other 60 have
no result in this file. Counting each check gives 7/24. Giving each complete
family one vote gives the mean of 1/2, 2/4, 2/11 and 2/7, or 36.7%. This
includes a drill. Both figures describe this selected regression suite. Only
one family has complete results under both roles. Its fitted and held-out
checks measure different things. The paired gap cannot isolate overfitting.

The export distinguishes failed jobs, unrun cases, absent checks and undefined
values. Undefined results fail the legacy check, with no invented numerical
distance. Incomplete families stay out of the mean. Signed misses use the
metric's own units and the nearest interval edge. Legacy results preserve the
original verdict because the CLI rounded after deciding. New runs request
`--stats` on compatible revisions. The audit rejects rescoring, custom limits,
uncommitted overlays and mismatched bounds, roles or sources. Repeated misses
under one metric in distinct packs flag a question for review. The cause and
even the meaning of the metric can differ.

Two checks illustrate why the measurement matters.

* **Time until an event.** Three of the four held-out `event_time` checks
  omit runs without the requested timestamps. The fourth substitutes the end
  time for a missing endpoint. A plausible mean among two completed runs out
  of ten says little about the other eight. The new report shows the divisor.
  With end substitution, the divisor includes imputed times. Record occurrence
  separately. When observation ends first, mark the outcome unknown unless a
  fixed deadline was itself the question.
* **Whether an event occurred.** Seventeen checks use simulated run shares.
  One recorded occurrence does not establish a probability interval. Score
  a forecast against one observation per independent family. Extra seeds
  refine the forecast only. Four seeds resolve shares in steps of 0.25.

The patient-transfer exercise is a concrete outcome check. Reaching the post
alone used to pass. Delivery now requires the assigned bearer to set down the
assigned living patient at the post. The test clears the event log before each
outcome check. This is an engineering test and adds no historical observations.

## A prospective study

Start with one record series whose index lists every eligible window, including
entries with no event. Choose the series, observation unit, consecutive range,
exclusions and endpoint before reading outcomes. Count gaps in the index.
Restrict the claim to the enumerated frame. Archive survival and record keeping
can still select unusual conditions. Use a separate purposeful series to test
rare circumstances. A case chosen because of its result cannot measure forecast
calibration for the original population. Keep such cases diagnostic.

Have an independent reviewer hold the outcome key. Give builders only common
pre-window inputs. Check family aliases, prior trials, disclosed targets,
outcome-dependent setup, source reuse, local adjustments and the meaning of
each simulated endpoint. Reject or revise the protocol before opening labels
if those do not match. The software checks declared identities and records.
It cannot prove blindness, independence or completeness of an archive.

The following is a synthetic schema example. The study supports a single
binary endpoint and one scenario per family. Commit the protocol and neutral
measurement definitions with the model before running. Each scenario needs
one band with the declared metric, the relevant metric arguments, bounds
`[0, 1]`, source `"prospective"`, no role and no historical answer. Its band
verdict is uninformative. Only its forecast enters the study.

```toml
population = "Shifts in the named service register"
frame = "All consecutive entries on the prespecified register page"
selection = "consecutive" # or "purposeful"
endpoint = "Handover recorded by shift close"
metric = "event_share"
window = "Shift start through recorded close"
exclusions = "None"
blind_review = "Reference to independent review of inputs, aliases and withheld labels"
baseline = 0.5 # prespecified constant comparator
runs = 4
seed0 = 1

[[case]]
family = "shift01"
case = "example/shift01"
record = "register page 1, row 1"
local_fits = 0
```

Use a dedicated panel at that commit with exactly the prespecified cases,
runs and seeds. A small local batch of up to four workers fits the five-core
planning budget. Count all concurrent jobs. Check cost before scheduling.
If the budget cannot cover every family, shrink the frame by a rule fixed
before opening results. Never select extra seeds only after seeing a miss.

```sh
tools/panel study freeze docs/panel/plan.toml /tmp/panel.json --out docs/panel/predictions/study01.json
tools/commit.sh -m 'Record study01 before opening outcomes' docs/panel/predictions/study01.json
tools/panel study score docs/panel/predictions/study01.json /tmp/outcomes.toml
```

Only open the outcome key after the forecast commit. Scoring reads the first
committed version at that path. Freeze rejects reuse of previously recorded
families and cases. Archive the original panel as well as the prediction file,
which records the source commit, protocol, hashes, seeds, CPU and probabilities.
The history protects against ordinary edits. It cannot detect unreported
earlier runs or rewritten Git history.

```toml
[outcome.shift01]
observed = "unknown" # use true or false for an observed outcome
source = "Register page missing"
```

Include an entry for every family. Report the mean squared probability error
(Brier score, lower is better) alongside the same score for the prespecified
constant. Both cover observed labels only. Missingness can bias both scores.
For consecutive frames only, also show the fraction of events if all unknowns
were negative and if all were positive. These are missing-data bounds within
the frame. They do not quantify sampling error or simulation noise.

After revealing a study, move its cases to the development register. For a
shared rule change, compare the same cases and seeds at fixed definitions,
separate results by pack and source quality, and check for regressions outside
the motivating family. Treat that as a regression check. Reserve the next
unopened group for the next claim of transfer.
