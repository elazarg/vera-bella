#!/usr/bin/env python3
"""Reproduce the winter 1939–40 Karelia station sample from NOAA GHCN-Daily."""
import argparse
import calendar
from collections import Counter
import csv
from datetime import date, datetime, timedelta, timezone
import hashlib
import json
import math
from pathlib import Path
from statistics import mean, median
from urllib.request import urlopen

HERE = Path(__file__).resolve().parent
BASE = "https://www.ncei.noaa.gov/pub/data/ghcn/daily"
STATIONS = ("RSM00022408", "RSM00022602")
FIRST, LAST = date(1939, 12, 1), date(1940, 2, 29)
DAYS = [FIRST + timedelta(days=i) for i in range((LAST - FIRST).days + 1)]
MONTHS = {(day.year, day.month) for day in DAYS}
# CSV field name and divisor for physical units. Snow elements are requested
# even when no source record exists, to make their missingness explicit.
ELEMENTS = {
    "TMIN": ("tmin_c", 10),
    "TMAX": ("tmax_c", 10),
    "TAVG": ("tavg_c", 10),
    "PRCP": ("prcp_mm", 10),
    "SNOW": ("snow_mm", 1),
    "SNWD": ("snwd_mm", 1),
}
REFERENCE = (64.8516, 29.29)


def fetch(name, local):
    if local:
        return (local / Path(name).name).read_bytes()
    with urlopen(f"{BASE}/{name}", timeout=30) as response:
        return response.read()


def get_source(local):
    listing = fetch("ghcnd-stations.txt", local).decode("ascii").splitlines()
    version = fetch("readme.txt", local).decode("utf-8", errors="replace").splitlines()[1].strip()
    stations = {}
    for station in STATIONS:
        raw = fetch(f"all/{station}.dly", local)
        stations[station] = {
            "station_line": next(line for line in listing if line[:11] == station),
            "record_url": f"{BASE}/all/{station}.dly",
            "full_station_sha256": hashlib.sha256(raw).hexdigest(),
            "monthly_lines": [
                line for line in raw.decode("ascii").splitlines()
                if line[:11] == station and (int(line[11:15]), int(line[15:17])) in MONTHS
                and line[17:21] in ELEMENTS
            ],
        }
    return {
        "retrieved_utc_date": datetime.now(timezone.utc).date().isoformat(),
        "definition_version": version,
        "station_metadata_url": f"{BASE}/ghcnd-stations.txt",
        "stations": stations,
    }


def parse(snapshot):
    data = {}
    for station, source in snapshot["stations"].items():
        if station not in STATIONS or source["station_line"][:11] != station:
            raise ValueError(f"Unexpected station {station}")
        for line in source["monthly_lines"]:
            year, month, element = int(line[11:15]), int(line[15:17]), line[17:21]
            if len(line) != 269 or line[:11] != station or element not in ELEMENTS:
                raise ValueError(f"Invalid fixed-width record {line[:21]}")
            for day in range(1, calendar.monthrange(year, month)[1] + 1):
                key = (station, date(year, month, day), element)
                if key in data:
                    raise ValueError(f"Duplicate daily value: {key}")
                start = 21 + (day - 1) * 8
                value = int(line[start:start + 5])
                flags = tuple(flag.strip() for flag in line[start + 5:start + 8])
                data[key] = (None if value == -9999 else value, *flags)
    return data


def distance_km(lat, lon):
    lat1, lon1 = map(math.radians, REFERENCE)
    lat2, lon2 = map(math.radians, (lat, lon))
    h = math.sin((lat2 - lat1) / 2)**2 + math.cos(lat1) * math.cos(lat2) * math.sin((lon2 - lon1) / 2)**2
    return round(6371 * 2 * math.asin(math.sqrt(h)), 1)


def export(data, snapshot, out):
    headers = ["station_id", "date"]
    for name, _ in ELEMENTS.values():
        headers.extend([name, name + "_mflag", name + "_qflag", name + "_sflag"])
    stats = {}
    accepted = {}
    with (out / "daily.csv").open("w", newline="", encoding="ascii") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(headers)
        for station in STATIONS:
            info = snapshot["stations"][station]["station_line"]
            lat, lon = float(info[12:20]), float(info[21:30])
            stats[station] = {
                "name": info[41:71].strip(),
                "latitude_deg": lat,
                "longitude_deg": lon,
                "elevation_m": float(info[31:37]),
                "distance_from_reference_km": distance_km(lat, lon),
                "elements": {},
            }
            daily = {element: [] for element in ELEMENTS}
            for day in DAYS:
                row = [station, day.isoformat()]
                for element, (_, divisor) in ELEMENTS.items():
                    value, mflag, qflag, sflag = data.get((station, day, element), (None, "", "", ""))
                    row.extend([None if value is None else value / divisor, mflag, qflag, sflag])
                    daily[element].append((value, mflag, qflag, sflag))
                    if value is not None and not qflag and mflag != "P":
                        accepted[(station, day, element)] = value / divisor
                writer.writerow(row)
            for element, values in daily.items():
                usable = [accepted[(station, day, element)] for day in DAYS
                          if (station, day, element) in accepted]
                present = [(m, q, s) for v, m, q, s in values if v is not None]
                stats[station]["elements"][element] = {
                    "present": len(present),
                    "missing": len(DAYS) - len(present),
                    "quality_flagged": sum(bool(q) for _, q, _ in present),
                    "accepted": len(usable),
                    "measurement_flags": dict(Counter(m for m, _, _ in present if m)),
                    "quality_flags": dict(Counter(q for _, q, _ in present if q)),
                    "source_flags": dict(Counter(s for _, _, s in present if s)),
                    "min": min(usable, default=None),
                    "max": max(usable, default=None),
                    "mean": round(mean(usable), 2) if usable else None,
                }
            valid = lambda day, element: accepted.get((station, day, element))
            extremes = [(valid(day, "TMIN"), valid(day, "TMAX")) for day in DAYS]
            complete = [(lo, hi) for lo, hi in extremes if lo is not None and hi is not None]
            stats[station]["paired_temperature_days"] = len(complete)
            stats[station]["tmin_exceeds_tmax_days"] = sum(lo > hi for lo, hi in complete)
            stats[station]["tmax_below_zero_days"] = sum(hi < 0 for _, hi in complete)
            stats[station]["tmin_below_minus_20_days"] = sum(lo < -20 for lo, _ in complete)
            precipitation = [valid(day, "PRCP") for day in DAYS]
            seen = [amount for amount in precipitation if amount is not None]
            stats[station]["days_positive_prcp"] = sum(amount > 0 for amount in seen)
            stats[station]["sum_observed_prcp_mm"] = round(sum(seen), 1) if seen else None
    paired = [(accepted[(STATIONS[0], day, "TMIN")], accepted[(STATIONS[1], day, "TMIN")])
              for day in DAYS if all((station, day, "TMIN") in accepted for station in STATIONS)]
    differences = [a - b for a, b in paired]
    stats["calendar"] = {"first": FIRST.isoformat(), "last": LAST.isoformat(), "days_per_station": len(DAYS)}
    stats["paired_daily_tmin"] = {
        "days": len(paired),
        "median_kalevala_minus_reboly_c": round(median(differences), 2) if differences else None,
        "mean_absolute_difference_c": round(mean(abs(d) for d in differences), 2) if differences else None,
        "days_both_below_minus_20_c": sum(a < -20 and b < -20 for a, b in paired),
    }
    (out / "statistics.json").write_text(json.dumps(stats, indent=2) + "\n", encoding="ascii")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    inputs = parser.add_mutually_exclusive_group()
    inputs.add_argument("--download", action="store_true", help="retrieve current NOAA station records")
    inputs.add_argument("--noaa-dir", type=Path, help="use a directory of downloaded NOAA files")
    parser.add_argument("--out", type=Path, default=HERE)
    args = parser.parse_args()
    snapshot = get_source(args.noaa_dir) if args.download or args.noaa_dir else json.loads(
        (HERE / "source.json").read_text(encoding="ascii")
    )
    data = parse(snapshot)
    args.out.mkdir(parents=True, exist_ok=True)
    if args.download or args.noaa_dir:
        (args.out / "source.json").write_text(json.dumps(snapshot, indent=2) + "\n", encoding="ascii")
    export(data, snapshot, args.out)


if __name__ == "__main__":
    main()
