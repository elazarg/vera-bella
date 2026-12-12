#!/usr/bin/env python3
"""Reproduce the 1973 family audit and journal coverage without running scenarios."""
import argparse
from collections import Counter
import csv
import hashlib
import json
from pathlib import Path
import re
import runpy
import sys
import tomllib

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / "tools"))
import panel_audit as panel

MODEL = "eb9a57d1a7f25383c90f386117051a98865a92ec"
PROOF = "693c8c5022f78b472d2466b5cd9fe4f353d483f9"
PROTOCOL = "a0ef50c878f021d7c22ffab195a9834347e2e6c6"
DATE = "1973-10-14"
START, STOP = 375, 960
SCANS = {
    "14.10.73.pdf": "c6e51c811f8e8e2a23dc5ffd7f56588dc1e8f477a9c61bcb92a0fc49d362b823",
    "12-23.10.73.pdf": "8cfe13f1ed91a969224183cc2f88504b9eba3fa3ccec49cc5eb058892f1ba590",
}


def clock(t):
    return f"{t//60:02}:{t%60:02}"


def minutes(value):
    panel.require(re.fullmatch(r"(?:[01]\d|2[0-3]):[0-5]\d", value), f"invalid clock {value!r}")
    return 60 * int(value[:2]) + int(value[3:])


def read_pages(name, numbers):
    with (HERE / name).open() as f:
        rows = list(csv.DictReader(f))
    panel.require([int(r["page"]) for r in rows] == list(numbers), f"{name}: missing or duplicate page")
    for row in rows:
        for key in ("first", "second", "time"):
            if row.get(key):
                minutes(row[key])
        if "first" in row and len({row["first"], row["second"], row["time"]}) > 1:
            panel.require(row["note"].strip(), f"unexplained reading on {row['page']}")
    return rows


def spread(rows, column="time"):
    dated = [r for r in rows if r["date"] == DATE]
    times = [minutes(r[column]) for r in dated if r[column]]
    inside = [t for t in times if START <= t < STOP]
    slots = {START + (t-START)//30*30 for t in inside}
    return dict(pages_reviewed=len(rows), undated=sum(not r["date"] for r in rows),
                dated_target=len(dated), dated_without_clock=len(dated)-len(times),
                dated_in_window=len(inside), dated_outside_window=len(times)-len(inside),
                intervals=len(slots), interval_starts=list(map(clock, sorted(slots))))


def journals():
    radio = read_pages("radio.csv", range(1, 35))
    ops = read_pages("operations.csv", range(2, 12))
    agreed = [r for r in radio if r["first"] == r["second"] and r["first"]]
    return dict(date=DATE, start=clock(START), stop_exclusive=clock(STOP),
                interval_count=len(range(START, STOP, 30)),
                clock_agreements=len(agreed), both_blank=sum(not r["first"] and not r["second"] for r in radio),
                review_pages=[int(r["page"]) for r in radio if r["first"] != r["second"]],
                radio=spread(radio), operations=spread(ops), union=spread(radio + ops),
                agreements_only_intervals=spread(agreed)["intervals"],
                all_first_readings_intervals=spread(radio, "first")["intervals"],
                all_second_readings_intervals=spread(radio, "second")["intervals"])


def by_case(rows):
    results = {}
    for case in sorted({r["case"] for r in rows if r["case"].startswith("1973/")}):
        subset = [r for r in rows if r["case"] == case]
        results[case] = {}
        for role in ("fitted", "held_out"):
            counts = Counter(r["status"] for r in subset if r["role"] == role)
            results[case][role] = dict(checks=sum(counts.values()), met=counts["met"], miss=counts["miss"],
                                       undefined=counts["undefined"],
                                       absent=sum(counts[k] for k in ("unrun", "missing", "failed")))
    return results


def report():
    protocol = (HERE / "protocol.md").read_bytes()
    panel.require(protocol == panel.git("show", PROTOCOL+":docs/research/sinai/protocol.md"),
                  "protocol differs from frozen copy")
    registry = panel.git("show", MODEL+":docs/panel/families.toml")
    families = tomllib.loads(registry.decode())["family"]
    bands_of = runpy.run_path(str(panel.ROOT / "tools/panel"))["bands_of"]
    bands, fits = panel.inventory(MODEL, bands_of)
    inventory = panel.audit(bands, fits, families, {})
    proof = panel.ROOT / "docs/panel/heldout-693c8c5-proof.json"
    saved, _, digest = panel.panel_data(proof, PROOF)
    panel.require(digest == panel.digest(panel.git("show", MODEL+":"+str(proof.relative_to(panel.ROOT)))),
                  "saved results differ from frozen copy")
    older, tags = panel.inventory(PROOF, bands_of)
    rows = panel.audit(older, tags, families, saved)
    pack = tomllib.loads(panel.git("show", MODEL+":data/eras/1973/pack.toml").decode())
    paths = panel.git("ls-tree", "-r", "--name-only", MODEL, "--", "data/eras/1973/scenarios").decode().splitlines()
    cases = {}
    for path in paths:
        if path.endswith(".toml"):
            config = tomllib.loads(panel.git("show", MODEL+":"+path).decode())
            cases["1973/"+Path(path).stem] = dict(gallery_seconds=config["gallery"]["limit_s"],
                                                 wip=config.get("status") == "wip")
    scope = panel.family_coverage(inventory)
    saved_scope = panel.family_coverage(rows)
    missing = sorted({"israel", "egypt"} - set(pack["sides"]))
    target = "1973/hamutal-talisman"
    return dict(
        model=MODEL, protocol_commit=panel.revision(PROTOCOL), registry_sha256=panel.digest(registry),
        scenarios=cases, sides=pack["sides"], definition_counts=by_case(inventory),
        historical_held_out=scope["packs"]["1973"],
        shared_fit_only_packs=[k for k, v in scope["packs"].items()
                               if v["checks"] and not v["without_recorded_fit"]],
        archived=dict(revision=PROOF, sha256=digest, seeds=saved["runs"], seed0=saved["seed0"],
                      results=by_case(rows), historical_held_out=saved_scope["packs"]["1973"]),
        journals=journals(), scan_sha256=SCANS,
        comparison=dict(target=target, scenario_present=target in cases, missing_parties=missing,
                        clock_mapping="unverified", independent_brigade_endpoint="unavailable",
                        denominator_match="unverified", transfer_score=None))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--scans", type=Path, help="verify both original journal hashes before analysis")
    args = parser.parse_args()
    if args.scans:
        for name, expected in SCANS.items():
            with (args.scans / name).open("rb") as f:
                panel.require(hashlib.file_digest(f, "sha256").hexdigest() == expected, "wrong scan "+name)
    print(json.dumps(report(), indent=2, allow_nan=False))
