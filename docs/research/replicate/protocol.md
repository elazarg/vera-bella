# External test of the Belfast forecasts

Freeze before decoding any Guy's discharge values. We saw the admission
calendar and file schema. Test one archive member, Guy's Hospital, pinned
by the hash and member path in admission_frame.py. Keep all indexed starts
from February 1870 through November 1902, reserving December 1902 for
follow-up. The sample may represent a subset of the hospital. An indexed
batch is a count of rows, never an estimate of actual daily workload.

Use the [Belfast forecasts](../rvh/forecast.json) from be2b36c unchanged.
Count all starts on each calendar date, including unknown endpoints. At
close of day use 0.6 and 16.8 capped days for one or two starts,
0.4263157894736842 and 24.42105263157895 days otherwise. The pooled
baseline always uses 0.435 and 24.04 days. No fitting or deduplication.

Use the recorded dischdate field. A valid integer daily date from
admission through 1902-12-31 inclusive is known. All other values,
including Stata missing and reversed pairs, are unknown. Score whether
elapsed calendar days are at most 30, including day zero. Also compare
the mean elapsed time capped at 30 against the forecasts.

Primary score is grouped minus pooled Brier loss, averaging known records
within each date then weighting those dates equally. Also report equal
weight per known row, counts per group, bounds on event prevalence with
unknown records, and the primary difference omitting each calendar year
in turn. A negative difference favors grouping. Report any reversal from
Belfast without changing the split. This is a test of transport across
different register sampling schemes, places and periods. It cannot
validate field-station timing, clinical care or battle outcomes.
