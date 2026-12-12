#!/usr/bin/env python3
"""Distinguish group assignment from a shift in the average probability."""
import argparse
import csv
from collections import defaultdict
from datetime import date, timedelta
import json
from math import fsum
from pathlib import Path
from zipfile import ZipFile

from admission_frame import ARCHIVE, MEMBER, STATA_EPOCH, projected_date_cells, verify_archive
from score import load_forecast, load_days

HERE = Path(__file__).resolve().parent
BARTS = MEMBER.replace("guys_hospital", "barts_hospital")


def barts(path):
    verify_archive(path)
    days = defaultdict(list)
    start, end, last = [(d - STATA_EPOCH).days for d in
                        (date(1870, 1, 1), date(1902, 11, 30), date(1902, 12, 31))]
    excluded, followup = 0, 0
    with ZipFile(path) as z, z.open(BARTS) as stream:
        for a, d in projected_date_cells(stream, b"admitdate", b"dischdate"):
            if not (a.is_integer() and start <= a <= last):
                excluded += 1
            elif a > end:
                followup += 1
            else:
                days[int(a)].append(int(d-a) if d.is_integer() and a <= d <= last else None)
    return days, excluded, followup


def london(days):
    for day, values in days.items():
        known = [x for x in values if x is not None]
        yield (STATA_EPOCH + timedelta(days=day)).year, len(values), len(known), sum(x <= 30 for x in known)


def belfast():
    with (HERE.parent / "rvh/calendar.csv").open() as f:
        for r in csv.DictReader(f):
            if r["phase"] == "test" and int(r["indexed_starts"]):
                yield int(r["date"][:4]), int(r["indexed_starts"]), int(r["known"]), int(r["within_30_days"])


def compare(rows, forecast, per_date):
    # Each row contains indexed, known, positive counts for one active date.
    groups = {"small": [], "large": []}
    for year, total, known, yes in rows:
        groups["small" if total <= forecast["split"] else "large"].append((total, known, yes))
    stats = {}
    for group, days in groups.items():
        weight = lambda n: int(n > 0) if per_date else n
        observed = sum(weight(k) for _, k, _ in days)
        total = sum(weight(n) for n, _, _ in days)
        positives = fsum(weight(k) * y / k for _, k, y in days if k)
        stats[group] = dict(
            p=forecast["models"][group]["p"], weight=observed, indexed_weight=total,
            rate=positives/observed if observed else None,
            min_events=fsum(weight(n) * y / n for n, _, y in days),
            max_events=fsum(weight(n) * (y+n-k) / n for n, k, y in days))
    items = list(stats.values())
    w = sum(g["weight"] for g in items)
    n = sum(g["indexed_weight"] for g in items)
    p = fsum(g["weight"] * g["p"] for g in items) / w
    full = fsum(g["indexed_weight"] * g["p"] for g in items) / n

    def loss(prob=None):
        def brier(g):
            q = g["p"] if prob is None else prob
            return q*q + (1-2*q)*g["rate"]
        return fsum(g["weight"] * brier(g) for g in items if g["weight"]) / w

    # Loss(p,y) - loss(full,y) = p² - full² + 2y(full-p).
    def bound(g, extreme):
        return (g["indexed_weight"] * (g["p"]**2 - full**2)
                + extreme(2 * (full-g["p"]) * g[k] for k in ("min_events", "max_events")))
    return dict(grouped=loss(), pooled=loss(forecast["pooled"]["p"]),
                matched_probability=p, matched_loss=loss(p), delta=loss()-loss(p),
                all_indexed_bounds=[fsum(bound(g, fn) for g in items)/n for fn in (min, max)],
                groups={key: {k: g[k] for k in ("indexed_weight", "weight", "rate")}
                        for key, g in stats.items()})


def study(rows, forecast):
    rows = list(rows)
    years = sorted(set(r[0] for r in rows))
    omit = [compare([r for r in rows if r[0] != year], forecast, True)["delta"]
            for year in years] if len(years) > 1 else []
    return dict(by_date=compare(rows, forecast, True), by_record=compare(rows, forecast, False),
                omit_year_range=[min(omit), max(omit)] if omit else None)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path, default=ARCHIVE)
    parser.add_argument("--out", type=Path, default=HERE / "contrast.json")
    args = parser.parse_args()
    forecast = load_forecast()
    days, excluded, followup = barts(args.archive)
    result = dict(protocol="34c2d13", barts_excluded_admissions=excluded, barts_followup=followup,
                  barts=study(london(days), forecast), guys=study(london(load_days(args.archive)), forecast),
                  belfast=study(belfast(), forecast))
    args.out.write_text(json.dumps(result, indent=2, allow_nan=False)+"\n")
