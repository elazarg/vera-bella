# Can a daily weather rule travel between settings?

Fixed after inspecting only NOAA GHCN-Daily v3.35 station and element
inventory metadata for this study. The repository previously examined
two Karelian stations for December 1939 through February 1940. Those
dates are excluded from this design. This is an environmental test,
separate from simulated engagement outcomes. The study unit is a
weather station and year, never a battle.

Use the following purposeful panel. The named regions group broadly
similar geographic areas for exclusion, with no presumption that their
climates are identical. They are not site-level reconstructions.

| Region | GHCN-Daily station IDs |
|---|---|
| Channel | FRE00104937 UKE00105920 |
| Northern Europe | RSM00022602 SW000002196 |
| Mediterranean | ITE00105250 CYE00100074 |
| Middle East | IS000004640 IS000051690 EGM00062318 IRM00040831 |
| North America | USC00363662 |
| Southern Africa | SF003348250 |
| Pacific | BP000091517 |
| South Atlantic region | AR000087925 |

Use PRCP in the complete calendar years 1900, 1915, 1943, 1972 and 1990
for learning only. Forecast 1916, 1944, 1973 and 1991. Use only earlier
learning years than the local reference year to estimate shared terms,
excluding **every station in the target region**. Never use any forecast
year for training. The local adjustment uses only the immediately
preceding calendar year at the target station. No per-battle information.

A wet day has at least 1 mm of recorded precipitation, including water
equivalent. Reject missing or negative measurements, nonblank quality
flags and measurement flag P. Keep reported traces below threshold.
Only adjacent pairs within a calendar year with both observations
usable contribute. Require at least 270 pairs in each admitted year
and at least two donor regions. List every excluded target and why.
If a station download fails, retry and record the failure. No replacement.

Predict today's wet indicator given yesterday's observed indicator.
This is a one-day conditional check. Use a seasonal mean q per calendar
quarter with (wet days + 1)/(usable days + 2). Compute persistence r
per station-year as the difference in wet-day frequencies after wet
and dry days, each with the same add-one smoothing, clipped to [0,1].
An entirely missing quarter gets its station-year smoothed annual mean.
For donors average station-years within regions then regions equally.

Forecast q + r × (yesterday − q) for these models.

1. Shared seasonal means and shared persistence.
2. Local seasonal means alone, r = 0.
3. Local seasonal means and shared persistence.
4. Local seasonal means and local persistence.
5. Local seasonal means and a fixed 50/50 average of local and shared persistence.

Primary comparison is model 3 minus model 1 in mean squared probability
error (Brier). Secondary comparisons use model 3 against 2, 4 and 5.
Negative favors model 3. Give each pair equal weight within a station-year,
each year equal weight within a station, stations equal weight within a
region and regions equal weight overall. Also show year results, pooled
daily scores, and the range of primary differences leaving one evaluation
region out at a time. These are descriptive sensitivity checks. Record
outcomes and availability regardless of result. Do not use the scores
to select simulator defaults.
