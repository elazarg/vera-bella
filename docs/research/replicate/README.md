# Transferring the Belfast forecast to two London hospitals

The authors of the [childhood health replication package](https://github.com/anthonywray/lifetime-consequences-child-health) transcribed historical inpatient registers held by the London Metropolitan Archives and Barts Health NHS Trust Archives. This extract uses the Guy’s Hospital transcription from their versioned replication materials. It is a civilian inpatient sample from a different institution and period than the Belfast register. The publication’s sampling and transcription choices govern its coverage. [Replication instructions and archival provenance](https://github.com/anthonywray/lifetime-consequences-child-health) · [Versioned replication archive](https://doi.org/10.5281/zenodo.7117306)

The Guy’s file has separate Stata daily date columns named `admitdate` and `dischdate`. The initial admission-frame extractor validates the pinned archive digest, reads the Stata file metadata, and decodes only the admission date cell of each record. The scoring script reads the discharge date after the protocol freeze. The outputs contain aggregate counts and scores.

All 6,375 indexed rows have valid admission dates, from 1 February 1870 through 31 December 1902. The CSV covers all 395 calendar months between those dates. There are indexed admissions in 376 months. A zero means zero dated rows in this transcription for that month. Coverage at the hospital itself may differ.

## Reproduce

Run from the repository root with Python 3.11 or later. The source ZIP is 25,829,231 bytes and stays outside the repository. The extractor checks SHA-256 `2ce9e8094169638679a9c5e89ef2072983574e0713ead1da0049c840b35cbe5c`.

```sh
mkdir -p "$HOME/.cache/rb-agents/replicate"
(
  umask 077
  curl --fail --location --max-filesize 30000000 \
    'https://zenodo.org/api/records/7117307/files/anthonywray/lifetime-consequences-child-health-1.0.zip/content' \
    --output "$HOME/.cache/rb-agents/replicate/wray-historic-hospital.zip"
)
frame_check=$(mktemp -d)
python3 docs/research/replicate/admission_frame.py --out "$frame_check"
cmp docs/research/replicate/guys-monthly-admissions.csv "$frame_check/guys-monthly-admissions.csv"
cmp docs/research/replicate/guys-admission-frame.json "$frame_check/guys-admission-frame.json"
```

The publication defines its combined hospital study population as patients born in 1870–1902 and admitted at ages 0–11 during that period. The present scorer takes all eligible indexed rows in the raw Guy’s member, without applying that age filter or the publication’s census-linkage criteria. The exact coverage of the raw member is not established by the published analysis criteria. [Published online appendix, Table A2](https://journals.uwpress.wisc.edu/JHR/supp/0321-11542R3_supp.pdf#page=17)

## Frozen external score

The [protocol](protocol.md) was frozen at `6cba0d4` before decoding discharge values. The analysis includes all indexed admissions from February 1870 through November 1902 and uses December 1902 for follow-up. Five December admissions are outside the scoring cohort. A discharge is known only when the recorded day is an integer from the admission date through 31 December 1902. Each day’s batch includes all of its indexed starts, including records with unknown discharge. The original Belfast forecast and its threshold of two starts come from commit `be2b36c`. [Aggregate results](results.json)

The cohort has 6,370 records across 4,300 dates. Of these, 6,295 records on 4,269 dates have known discharges. There were 4,471 discharges within 30 days, including same-day discharge. Counting the 75 unknowns as all late or all within 30 days gives prevalence bounds of 70.19% to 71.37%.

| Weighting | Grouped Brier | Pooled Brier | Difference | Observed capped days | Grouped capped days | Pooled capped days |
|---|---:|---:|---:|---:|---:|---:|
| Equal weight per date | 0.22643 | 0.28116 | −0.05474 | 17.144 | 17.602 | 24.040 |
| Equal weight per known row | 0.23572 | 0.28156 | −0.04584 | 17.099 | 18.593 | 24.040 |

All 33 leave-one-year-out date-weighted differences favor the grouped forecast, ranging from −0.05586 to −0.05306. Belfast also favored grouping on Brier loss. The observed Guy’s event rates reverse the ordering of the fitted Belfast probabilities. Among known discharges, 70.40% of records from dates with one or two indexed admissions and 73.06% from dates with three or more were discharged within 30 days. Both observed rates exceed all frozen forecast probabilities. The score comparison supports the grouped forecast against the specified pooled baseline on this sample. It leaves open whether batch size has a predictive relationship across register samples. This civilian register comparison addresses forecast transport across institutions, eras and sampling schemes.

To reproduce the score after downloading the ZIP, run the following in a checkout that contains the frozen Belfast forecast commit.

```sh
score_check=$(mktemp -d)
python3 -B docs/research/replicate/score.py --out "$score_check/results.json"
cmp docs/research/replicate/results.json "$score_check/results.json"
```

## Was the improvement due to grouping?

**Keep the Belfast split out of the simulation.** The comparison below
uses a constant with exactly the same average prediction as the grouped
model. That isolates the value of assigning different probabilities to
different dates. The [protocol](discrimination.md) was frozen at
`34c2d13` before looking at St Bartholomew’s discharge fields. This is
the only fresh test of this particular question. Both London hospitals
share the same replication project. The Belfast and Guy’s comparisons
below are retrospective. [All scores, counts and bounds](contrast.json)

| Equal weight per observed date | Original pooled loss | Grouped loss | Same-mean constant loss | Grouped minus constant |
|---|---:|---:|---:|---:|
| Belfast, 1916 | 0.27950 | 0.23536 | 0.23578 | −0.00042 |
| Guy’s | 0.28116 | 0.22643 | 0.22281 | +0.00362 |
| St Bartholomew’s | 0.27941 | 0.25432 | 0.24793 | +0.00639 |

St Bartholomew’s contributed 29,634 indexed rows. Two lacked in-range
integer admission dates and 48 were reserved for December 1902 follow-up.
Of the remaining 29,584 entries on 9,452 dates, 28,600 had known
discharge intervals on 9,329 dates. The grouped forecast averaged
50.54% across those dates, above the original pooled 43.5%. Holding
that average fixed, the group split **worsened** the score. The smaller
and larger dates recorded mean event rates of 70.06% and 68.80%.
The ordering agreed with Belfast, but the assigned gap of 17.37 percentage
points was far larger than the observed 1.26 points.

Omitting each calendar year in turn left differences of +0.00615 to
+0.00666. Including all 984 unknowns and varying their outcomes arbitrarily
gave +0.00341 to +0.01004. Those bounds address missing labels among
indexed admissions only. Weighting known entries equally also favored
the constant by 0.00457. No individual records are redistributed.

For future evaluations, report a fixed baseline and a comparison controlling
for shifts in the mean prediction. Keep the two weighting schemes separate.
A richly described event can document which processes existed while
a calendar sample with explicit omissions tests how frequently they occurred.
None of these registers measures treatment minutes at a dressing station.

```sh
python3 -B docs/research/replicate/test_contrast.py
python3 -B docs/research/replicate/contrast.py --out "$score_check/contrast.json"
cmp docs/research/replicate/contrast.json "$score_check/contrast.json"
```
