# Which parts of a weather rule travel?

The model that borrowed a persistence term from earlier years in other
regions did better when it used the target station’s own seasonal rates.
The gain appeared in 21 of 28 station-years. Local persistence also proved
competitive. The study does not establish a universal persistence value.

[Plan fixed at ebfe6b1](protocol.md) · [Daily data in monthly records](stations.json) · [Scores, exclusions and fitted values](results.json) · [Code](weather.py)

## What was forecast

On each eligible day we asked whether recorded precipitation reached
1 mm, given yesterday’s observed indicator. For example, the 1973 test
uses only 1900, 1915 and 1943 to estimate shared values outside the target
region. Local estimates use just 1972 at that station. No target year
enters any training set. A target station without enough local history
is excluded for every model so they face the same observations.

The seasonal rate is the local or shared frequency for a calendar
quarter. Persistence measures the difference between the chance of a wet
day following a wet day and that following a dry day. The forecast
moves from the seasonal rate toward yesterday’s indicator by this
fraction. A zero fraction ignores yesterday. A fraction of one repeats
yesterday. This is a one-step statistical model. Persistence can also
capture unmodeled seasonality.

| Model | Seasonal rate | Persistence | Balanced Brier | Equal day pairs |
|---|---|---|---:|---:|
| Fully shared | Other regions | Other regions | 0.16079 | 0.14872 |
| Local mean | Local | Zero | 0.16769 | 0.15799 |
| Adapted | Local | Other regions | 0.15597 | 0.14413 |
| Fully local | Local | Local | 0.15474 | 0.14338 |
| Partial pooling | Local | Half local and half shared | 0.15491 | 0.14332 |

Lower is better. The primary mean first weights pairs equally within
each station-year, then years within each station, then stations within
each region, then regions. Adapted minus fully shared was −0.00483.
Omitting one evaluation region at a time gave −0.00556 to −0.00419.
Each omitted region could still contribute earlier donor observations
to other forecasts. This check varies scoring weights only.

The fully local and half-pooled models switch order under day weighting.
The difference is too small here to motivate a simulator default. The
common structure performed useful work even with local rates fixed.
Adding shared persistence beat the local mean by 0.01172.

## What the archive supports

| Test year | Eligible stations | Regions | Fully shared | Adapted |
|---|---:|---:|---:|---:|
| 1916 | 2 | 2 | 0.1725 | 0.1637 |
| 1944 | 6 | 4 | 0.1352 | 0.1350 |
| 1973 | 10 | 6 | 0.1581 | 0.1528 |
| 1991 | 10 | 5 | 0.1538 | 0.1493 |

Fourteen stations and four target years gave 56 candidate station-years.
Exactly 28 cleared the local, test and donor coverage requirements. They
supply 10,108 adjacent day pairs at 11 stations in six regions. Missing
data removed the Pacific and South Atlantic groups entirely. In 1916
the eligible donor pool was particularly small. Year comparisons change
sample composition, so these rows cannot establish a historical trend.
The additional check dropping H and I measurement flags left admitted
counts and scores unchanged. Consecutive days are dependent.

This addresses one environmental input across places and dates.
Station groups are separate from the historical family labels. The
stations are geographic examples. No record establishes the weather of
a particular engagement. A daily precipitation measurement does not
establish mud, terrain passability or the hour when conditions changed.
The experiment makes no change to simulated weather or speed parameters.

## Source and reproduction

Menne et al., [Global Historical Climatology Network Daily, version 3](https://doi.org/10.7289/V5D21VHZ),
NOAA NCEI, accessed 13 December 2026. See the [methods article](https://doi.org/10.1175/JTECH-D-11-00103.1),
[format guide, version 3.35](https://www.ncei.noaa.gov/pub/data/ghcn/daily/readme.txt),
[station list](https://www.ncei.noaa.gov/pub/data/ghcn/daily/ghcnd-stations.txt) and
[inventory](https://www.ncei.noaa.gov/pub/data/ghcn/daily/ghcnd-inventory.txt).
The selected PRCP rows preserve identifiers, quality, source and
measurement flags in the original fixed-width fields. The snapshot
includes SHA-256 for the downloaded station files. NOAA updates them,
so reproduce the frozen result using the supplied snapshot.

From the repository root with Python 3.11 or newer, run

```sh
python3 -B docs/research/context/climate/weather.py | cmp - docs/research/context/climate/results.json
```

To inspect newer records separately, store the station list and
`<station ID>.dly` files from the [NOAA directory](https://www.ncei.noaa.gov/pub/data/ghcn/daily/all/)
in one directory. Run `weather.py --extract DIRECTORY --snapshot NEW.json`.
The protocol itself remains fixed.
