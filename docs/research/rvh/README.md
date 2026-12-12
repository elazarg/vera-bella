# Do admission-day groups transfer to later months?

[Open the interactive comparison](report.html) · [Frozen protocol](protocol.md) · [Prediction ledger](forecast.json) · [Score](results.json) · [Calendar](calendar.csv)

The [Public Record Office of Northern Ireland](https://www.proni.gov.uk/publications/index-royal-victoria-hospital-register-1914-1916)
published an [index workbook](https://www.proni.gov.uk/files/proni/2025-12/RVH%20Spreadsheet%20%281%29.xlsx)
for the Royal Victoria Hospital, Belfast, reference HOS/2/1/4/1. The catalogue
describes roughly 700 soldiers. The extractor counted 704 rows with page
references, including 703 with admission dates. We never count those rows as
unique people. The published extracts here contain no names or service numbers.

The admission dates were inspected to choose a split. Commit `be2b36c`
recorded all forecasts before decoding the later discharge dates. A training
sample of 200 entries on just 17 active dates through November 1915 set the
pooled forecast at 43.5% discharged within 30 days. The median active date
had two arrivals. The alternate model predicted 60% on smaller dates
(one or two arrivals) and 42.6% on larger ones. Only ten training records
supported that first figure. The December 1915 gap had 30 admissions.
A final 43 admissions in November 1916 fell outside the test window.

## Locked comparison

All 430 January–October 1916 entries had usable date pairs. Of those, 277
(64.4%) recorded discharge by day 30. A dated discharge need not imply a
particular clinical outcome. The target is the index field itself.

| Unit receiving equal weight | Pooled Brier | Grouped Brier | Relative reduction |
|---|---:|---:|---:|
| Active admission date, primary | 0.2795 | 0.2354 | 15.8% |
| Register entry | 0.2730 | 0.2702 | 1.0% |

Lower is better. Omitting one test month at a time gave primary score
differences from −0.0511 to −0.0374. These are sensitivity checks with
overlapping samples. They cannot establish transfer to another institution.

**Why the difference?** Small days count for 31 of the 47 active dates but
only 37 of 430 entries. They recorded 27 discharges by day 30. The larger
days recorded 250 of 393. The grouped forecast actually moved further from
the observed fraction for larger days. The apparent improvement on smaller
days dominates the primary result. Both forecasts underestimated the later
fraction overall. The grouped estimate of mean elapsed days capped at 30 was
19.39, compared with 24.04 pooled and 19.86 observed, giving each active
admission date equal weight.

## Exploratory checks after opening the test outcomes

The frozen pooled and group forecasts both fitted individual entries. As
a sensitivity check we also refitted on the **same earlier months**, giving
each active date equal weight. On the primary metric this changed the baseline
to 0.2420 and the grouped result to 0.2370. The relative gain shrank to
about 2%. The main lesson is to align training weights with the intended
measurement unit before attributing gains to scale.

The [administrative replay](flow.csv) asks how many of these records should
remain open at each day close. It is conditional on actual admission dates.
For each arrival group the engine advances the empirical fractions retained
at ages 0 through 29 days. This computes expected counts directly, without
random seeds. Observed intervals are half-open and discharge on the same
date contributes zero days. The 335-day trace includes November follow-up,
excludes pre-window records, and ends at zero. A conservation check requires
the sum of observed counts to equal the sum of capped stays (9,956 days).
[Daily mean absolute error](flow.json) fell from 5.11 to 5.06 records.

The admissions series alone cannot establish daily hospital operations,
the number of available beds, service quality or actual population demand.
This tests an offline support model. The test outcomes are now exposed
and cannot independently validate a later revision.

## Reproduce

Use a fresh output directory. The commands verify the workbook hash and
read the pinned forecast from the first commit at its path. A local copy
of the original workbook can be supplied using `--local PATH`.

```sh
dir=$(mktemp -d "$HOME/.cache/rb-agents/rvh-check.XXXXXXXX")
tools/register-study freeze --out "$dir"
tools/register-study score --out "$dir"
tools/register-flow --out "$dir"
python3 -B tools/test_register_study.py
```
