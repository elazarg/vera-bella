# Winter 1939–40 daily weather in Karelia

This sample contains 91 consecutive calendar days, from 1 December 1939 through leap day, 29 February 1940. It provides an independent regional record of daily cold and precipitation for the winter represented by the repository's 1940 Finland setting. The two stations are regional comparators. Their daily summaries cannot resolve conditions at the reference site or at a given hour.

## Source and station choice

NOAA's National Centers for Environmental Information (NCEI) publishes GHCN-Daily, version 3. The archive was retrieved on 2026-12-12 and the accompanying format guide identified itself as version 3.35. The guide maps source flag `r`, the source of every present value in this sample, to the All-Russian Research Institute of Hydrometeorological Information–World Data Center. [NOAA product](https://www.ncei.noaa.gov/products/land-based-station/global-historical-climatology-network-daily) · [Dataset DOI](https://doi.org/10.7289/V5D21VHZ) · [Format and flags](https://www.ncei.noaa.gov/pub/data/ghcn/daily/readme.txt)

The station inventory was used to find nearby temperature and precipitation archives covering 1940. The actual daily records determine coverage in this sample. Distances are great-circle distances from the reference location at 64.8516° N, 29.29° E, using the coordinates in NOAA's station list. [Station list](https://www.ncei.noaa.gov/pub/data/ghcn/daily/ghcnd-stations.txt) · [Inventory](https://www.ncei.noaa.gov/pub/data/ghcn/daily/ghcnd-inventory.txt)

| Station as catalogued | Coordinates | Elevation | Distance | Role |
| --- | --- | ---: | ---: | --- |
| UKHTA KALEVALA (`RSM00022408`) | 65.20° N, 31.17° E | 118 m | 96.4 km | Primary consecutive series |
| REBOLY (`RSM00022602`) | 63.82° N, 30.82° E | 180 m | 136.3 km | Comparison for overlapping dates |

These coordinates are station-list metadata. The export does not establish their exact 1939–40 instrument locations or any station moves. The retained data are a subset and transformation of the NOAA archive. [Kalevala station file](https://www.ncei.noaa.gov/pub/data/ghcn/daily/all/RSM00022408.dly) · [Reboly station file](https://www.ncei.noaa.gov/pub/data/ghcn/daily/all/RSM00022602.dly) · [Methods article](https://doi.org/10.1175/JTECH-D-11-00103.1)

## Data and checks

[daily.csv](daily.csv) contains one row per station and calendar date, including blank observations. Temperatures are in degrees Celsius. Precipitation, snowfall and snow depth are in millimetres. `TAVG` is the source's daily average. `PRCP` is precipitation amount. The dates are NOAA's reported observation dates. The fixed-width archive does not supply observation hours for these records.

Each element retains its measurement, quality and source flags in the corresponding `mflag`, `qflag` and `sflag` columns. Missing values are blank. Summary statistics omit missing values, observations with a nonblank quality flag, and measurements marked `P` for missing presumed zero. No values in this snapshot carried either exclusion flag. Precipitation traces retain their `T` flag and archive value of `0.0`. They record precipitation occurrence without a positive quantitative amount. [NOAA units, missing marker and flag definitions](https://www.ncei.noaa.gov/pub/data/ghcn/daily/readme.txt)

| Check | Kalevala | Reboly |
| --- | ---: | ---: |
| Accepted days each for TMIN, TAVG, TMAX and PRCP | 91/91 | 62/91 |
| Dates with all four elements absent | 0 | 29 |
| Nonblank quality flags on present observations | 0 | 0 |
| Daily minimum greater than daily maximum | 0 | 0 |
| Daily maximum strictly below 0 °C | 87 | 57 |
| Daily minimum strictly below −20 °C | 40 | 25 |
| Lowest daily minimum | −41.4 °C on 14 February | −32.9 °C on 16 January |
| Sum of reported precipitation, trace amounts counted as zero | 50.9 mm | 42.5 mm over available dates |
| Days with a positive precipitation amount | 44 | 38 |
| Days flagged as trace precipitation | 17 | 12 |

Reboly's gap is all of February. Both stations lack snowfall and snow depth for the full sample. Precipitation values do not establish snowfall amounts, snow depth or precipitation phase. [Generated statistics](statistics.json)

Across the 62 overlapping daily minimums, the mean absolute station difference was 3.35 °C. Both daily lows fell below −20 °C on 22 overlapping dates. For 2 January 1940, Kalevala reported a minimum and maximum of −18.8 and −8.5 °C with 0.9 mm precipitation. Reboly reported −27.3 and −8.6 °C with 0.5 mm. The spread in minimums illustrates the uncertainty in using one station to represent the region. The series can test daily availability, missingness handling and regional winter conditions at daily resolution. [Daily records](daily.csv)

## Reproduce

Run from the repository root with Python 3. The default input is [source.json](source.json), which preserves the original fixed-width monthly records, the station list rows, retrieval date, source links and hashes of the full downloaded station files.

```sh
python3 docs/research/weather/extract.py --out /tmp/karelia-1939-40
diff -q docs/research/weather/daily.csv /tmp/karelia-1939-40/daily.csv
diff -q docs/research/weather/statistics.json /tmp/karelia-1939-40/statistics.json
```

Add `--download` to retrieve fresh copies from NOAA or `--noaa-dir DIRECTORY` to extract from locally downloaded files. Both modes write a fresh source snapshot to the output directory. The live archive can change through updates and quality review.
