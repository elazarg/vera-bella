# Does the split itself add information?

The Guy's comparison prompted this additional test. A grouped prediction
can win simply by shifting the average forecast. We inspected the St
Bartholomew's admission-year counts (29,634 rows, two with dates missing
or outside the initial screen) without decoding any discharge cells.
This hospital is a fresh test within the same [archive](README.md) and
shares its sampling process. Belfast and Guy's are retrospective checks.

Use the same pinned archive, sibling member barts_hospital_admissions.dta.
Keep integer admissions from January 1870 through November 1902. Use the
same date validity, follow-up through December 1902, day-30 endpoint,
unknown handling, batch split and fixed Belfast probabilities as in
[the Guy's protocol](protocol.md). Do not estimate parameters here.

Primary diagnostic at St Bartholomew's is the grouped Brier loss minus the
loss of giving every scored date the **mean grouped forecast** across
scored dates. This constant uses group frequencies only. No discharge
values enter its calculation, though missingness affects which days
contribute. Give each observed admission date equal weight. A negative
value means assigning the different probabilities improved the score
beyond shifting the mean. This comparator is a retrospective diagnostic,
not a forecast available before the admissions took place.

Also report equal weight per known entry with its corresponding mean,
pooled losses, indexed and known counts, empirical rates by group, and
the range of primary differences deleting each calendar year in turn.
Compute worst-case bounds for the grouped-minus-constant difference
including every unknown, with the constant computed over all indexed
dates or records. The loss difference is linear in the event indicator,
so assigning unknowns the better or worse endpoint by group gives exact
bounds. Check both the direction of the observed group contrast and
the score. A correct direction alone need not justify the gap in forecasts.
