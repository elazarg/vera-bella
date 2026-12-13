"""Historical daily precipitation transfer. No simulation or combat outcomes."""
from collections import defaultdict
from datetime import date, timedelta
import argparse
import calendar
import hashlib
import json
from pathlib import Path
from statistics import mean

HERE = Path(__file__).resolve().parent
TRAIN = (1900, 1915, 1943, 1972, 1990)
TEST = (1916, 1944, 1973, 1991)
MODELS = ("shared", "local_mean", "adapted", "local", "half")
PROTOCOL = "ebfe6b1ff419775eb4bbab2dfb31929657952aa2"
PLAN = (HERE / "protocol.md").read_bytes()
if hashlib.sha256(PLAN).hexdigest() != "8f2cb7d7ffb01224ee0d6e6594ec2512541b49555020143f6f2ca38a9327c16a":
    raise ValueError("protocol differs from frozen study")
REGIONS = {}
for line in PLAN.decode().splitlines():
    if line.startswith("| ") and line.count("|") == 3:
        _, region, names, _ = line.split("|")
        if region.strip() in {"Region", "---"}:
            continue
        for name in names.split():
            if len(name) != 11 or name in REGIONS:
                raise ValueError("invalid or duplicate station")
            REGIONS[name] = region.strip()


def extract(cache):
    """Retain selected monthly PRCP lines with all original measurement flags."""
    result = {}
    with (cache / "ghcnd-stations.txt").open(encoding="ascii") as f:
        metadata = {row[:11]:row[41:71].strip() for row in f if row[:11] in REGIONS}
    for station in REGIONS:
        raw = (cache / (station+".dly")).read_bytes()
        months = [s for s in raw.decode("ascii").splitlines()
                  if s[17:21] == "PRCP" and int(s[11:15]) in TRAIN+TEST]
        result[station] = dict(name=metadata[station], region=REGIONS[station],
                               full_sha256=hashlib.sha256(raw).hexdigest(), months=months)
    return result


def obs(value, flag, quality, strict=False):
    if value < 0 or quality.strip() or flag == "P" or (strict and flag in ("H", "I")):
        return None
    return int(value >= 10)


def parse(station, series, strict):
    days = {}
    for line in series["months"]:
        if len(line) != 269 or line[:11] != station or line[17:21] != "PRCP":
            raise ValueError("malformed station row")
        year, month = int(line[11:15]), int(line[15:17])
        for i in range(calendar.monthrange(year, month)[1]):
            d = date(year, month, i+1)
            if d in days or year not in TRAIN+TEST:
                raise ValueError("duplicate or unexpected record")
            j = 21+8*i
            days[d] = obs(int(line[j:j+5]), line[j+5], line[j+6], strict)
    return days


def smooth(values):
    return (sum(values)+1)/(len(values)+2)


def annual(days, year):
    quarters = [[] for _ in range(4)]
    pairs = []
    for i in range(365+calendar.isleap(year)):
        day = date(year, 1, 1)+timedelta(days=i)
        q = (day.month-1)//3
        y = days.get(day)
        if y is None:
            continue
        quarters[q].append(y)
        prev = days.get(day-timedelta(days=1)) if i else None
        if prev is not None:
            pairs.append((q, prev, y))
    overall = smooth([y for q in quarters for y in q])
    p = [smooth(q) if q else overall for q in quarters]
    dry, wet = [smooth([y for _, prev, y in pairs if prev == flag]) for flag in (0, 1)]
    return pairs, p+[max(0.0, wet-dry)]


def average(vectors):
    return [mean(col) for col in zip(*vectors, strict=True)]


def donors(learning, target, year):
    by_region = defaultdict(list)
    for (station, ref), params in learning.items():
        if ref not in TRAIN:
            raise ValueError("evaluation year in training data")
        if ref < year-1 and REGIONS[station] != REGIONS[target]:
            by_region[REGIONS[station]].append(params)
    return {r:average(rows) for r, rows in by_region.items()}


def forecast(shared, local, quarter, yesterday):
    a, b, r, t = shared[quarter], local[quarter], shared[-1], local[-1]
    return (a+r*(yesterday-a), b, b+r*(yesterday-b), b+t*(yesterday-b),
            b+(r+t)/2*(yesterday-b))


def weighted(rows):
    if not rows:
        return None
    means = dict(zip(MODELS, average([r["loss"] for r in rows]), strict=True))
    return dict(loss=means, adapted_minus={m:means["adapted"]-means[m] for m in MODELS if m!="adapted"})


def equal_regions(rows):
    stations = defaultdict(list)
    for row in rows:
        stations[row["station"]].append(row["loss"])
    regions = defaultdict(list)
    for s, values in stations.items():
        regions[REGIONS[s]].append(average(values))
    return weighted([dict(loss=average(v)) for v in regions.values()])


def study(snapshot, strict=False):
    if {k:v["region"] for k,v in snapshot.items()} != REGIONS:
        raise ValueError("regions differ from protocol")
    learning, tests, available = {}, {}, {}
    for s, series in snapshot.items():
        days = parse(s, series, strict)
        available[s] = {}
        for year in TRAIN+TEST:
            pairs, params = annual(days, year)
            available[s][year] = len(pairs)
            if year in TRAIN and len(pairs) >= 270:
                learning[s,year] = params
            if year in TEST:
                tests[s,year] = pairs
    rows, skipped = [], []
    for (s,year), pairs in tests.items():
        pool = donors(learning,s,year)
        missing = []
        if (s, year-1) not in learning:
            missing.append("reference")
        if len(pairs) < 270:
            missing.append("test")
        if len(pool) < 2:
            missing.append("donors")
        if missing:
            skipped.append(dict(station=s, year=year, insufficient=missing))
            continue
        shared = average(pool.values())
        local = learning[s, year-1]
        errors = [[(p-y)**2 for p in forecast(shared, local, q, prev)] for q,prev,y in pairs]
        rows.append(dict(station=s, year=year, region=REGIONS[s], donors=sorted(pool),
                         n=len(pairs), wet=sum(p[2] for p in pairs), local=local, shared=shared,
                         loss=average(errors)))
    n = sum(r["n"] for r in rows)
    regions = sorted({r["region"] for r in rows})
    if len(regions)<2:
        raise ValueError("too few regions for sensitivity check")
    daily = {m:sum(r["n"]*r["loss"][i] for r in rows)/n for i,m in enumerate(MODELS)}
    omit = {k:equal_regions([r for r in rows if r["region"]!=k])["adapted_minus"]["shared"]
            for k in regions}
    return dict(station_years=len(rows), stations=len({r["station"] for r in rows}),
                regions=len(regions), pairs=n, balanced=equal_regions(rows), daily_loss=daily,
                by_year={y:equal_regions([r for r in rows if r["year"]==y]) for y in TEST},
                by_region={k:equal_regions([r for r in rows if r["region"]==k]) for k in regions},
                omit_region_delta=omit, admitted=rows, excluded=skipped, pair_counts=available)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--extract", type=Path, help="local directory of NOAA files")
    parser.add_argument("--snapshot", type=Path, default=HERE/"stations.json")
    args = parser.parse_args()
    if args.extract:
        args.snapshot.write_text(json.dumps(extract(args.extract), indent=2)+"\n")
    raw = args.snapshot.read_bytes()
    snapshot = json.loads(raw)
    primary = study(snapshot)
    alt = study(snapshot, True)
    print(json.dumps(dict(protocol=PROTOCOL, source_sha256=hashlib.sha256(raw).hexdigest(),
                          models=MODELS, **primary, sensitivity_without_H_I={
                              key:alt[key] for key in ("station_years","regions","pairs","balanced")}),
                     indent=2, allow_nan=False))


if __name__ == "__main__":
    main()
