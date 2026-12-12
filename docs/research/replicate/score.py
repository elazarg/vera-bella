#!/usr/bin/env python3
"""Score the frozen Belfast forecasts on the Guy's Hospital admission sample."""
import argparse
from collections import defaultdict
from datetime import date
import json
from pathlib import Path
from statistics import mean
import subprocess
from zipfile import ZipFile

from admission_frame import ARCHIVE, MEMBER, STATA_EPOCH, projected_date_cells, verify_archive

HERE = Path(__file__).resolve().parent
FORECAST_COMMIT = "be2b36cbe302fc029c64418d828563bab978c9e1"
PROTOCOL_COMMIT = "6cba0d4"
START = (date(1870, 2, 1) - STATA_EPOCH).days
END = (date(1902, 11, 30) - STATA_EPOCH).days
LAST_ENDPOINT = (date(1902, 12, 31) - STATA_EPOCH).days


def load_forecast():
    raw = subprocess.check_output(
        ["git", "show", f"{FORECAST_COMMIT}:docs/research/rvh/forecast.json"], cwd=HERE
    )
    return json.loads(raw)


def load_days(archive):
    verify_archive(archive)
    days = defaultdict(list)
    with ZipFile(archive) as source, source.open(MEMBER) as stream:
        for admission, discharge in projected_date_cells(stream, b"admitdate", b"dischdate"):
            if START <= admission <= END and admission.is_integer():
                elapsed = (int(discharge - admission)
                           if admission <= discharge <= LAST_ENDPOINT and discharge.is_integer()
                           else None)
                days[int(admission)].append(elapsed)
    return days


def summarize(days, horizon):
    known = [elapsed for day in days for elapsed in day if elapsed is not None]
    indexed = sum(map(len, days))
    event_count = sum(elapsed <= horizon for elapsed in known)
    unknown = indexed - len(known)
    return {
        "indexed_dates": len(days),
        "observed_dates": sum(any(elapsed is not None for elapsed in day) for day in days),
        "indexed_records": indexed,
        "known_records": len(known),
        "unknown_records": unknown,
        "within_30_days": event_count,
        "prevalence_bounds": [event_count / indexed, (event_count + unknown) / indexed],
    }


def metrics(rows):
    pooled, grouped, actual_days, pooled_days, grouped_days = map(mean, zip(*rows))
    return {
        "brier": {"pooled": pooled, "grouped": grouped, "grouped_minus_pooled": grouped - pooled},
        "capped_days": {"observed": actual_days, "pooled": pooled_days, "grouped": grouped_days},
    }


def score(days, forecast):
    horizon = forecast["horizon"]
    groups = {"small": [], "large": []}
    date_scores = defaultdict(list)
    row_scores = []
    for day_index, elapsed_values in sorted(days.items()):
        group = "small" if len(elapsed_values) <= forecast["split"] else "large"
        groups[group].append(elapsed_values)
        pooled = forecast["pooled"]
        grouped = forecast["models"][group]
        rows = [
            ((pooled["p"] - (elapsed <= horizon)) ** 2,
             (grouped["p"] - (elapsed <= horizon)) ** 2,
             min(elapsed, horizon), pooled["capped_days"], grouped["capped_days"])
            for elapsed in elapsed_values if elapsed is not None
        ]
        if rows:
            year = date.fromordinal(STATA_EPOCH.toordinal() + day_index).year
            date_scores[year].append(tuple(map(mean, zip(*rows))))
            row_scores.extend(rows)
    return {
        "protocol_commit": PROTOCOL_COMMIT,
        "forecast_commit": FORECAST_COMMIT,
        "cohort": summarize(list(days.values()), horizon),
        "groups": {name: summarize(group_days, horizon) for name, group_days in groups.items()},
        "by_date": metrics([row for rows in date_scores.values() for row in rows]),
        "by_record": metrics(row_scores),
        "omit_year_date_weighted_brier_delta": {
            str(excluded): metrics([
                row for year, rows in date_scores.items() if year != excluded for row in rows
            ])["brier"]["grouped_minus_pooled"]
            for excluded in range(1870, 1903)
        },
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path, default=ARCHIVE)
    parser.add_argument("--out", type=Path, default=HERE / "results.json")
    args = parser.parse_args()
    result = score(load_days(args.archive), load_forecast())
    args.out.write_text(json.dumps(result, indent=2) + "\n", encoding="ascii")


if __name__ == "__main__":
    main()
