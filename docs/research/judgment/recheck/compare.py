"""Check the matched records for this study and build a portable evidence viewer."""
import argparse
from pathlib import Path
import gzip
import json
import runpy
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[3] / "tools"))
from panel_audit import require, revision

review = runpy.run_path(str(HERE.parents[3] / "tools/battle-review"))
STAGES = {"before": "92efeec", "after": "43c1b72", "settled": "57b447d"}
CASES = {
    "1944/brecourt": ("Brécourt", 6, [1, 4, 5, 6]),
    "1916/flers-d1-1916": ("Flers D1", 20, [1, 2, 3, 4, 5, 6]),
    "1944/la-fiere": ("La Fière", 160, [1, 4, 5, 6]),
}


def check_samples(run, columns):
    times = [row["t"] for row in run["samples"]]
    require(times == [300, 600, 900, 1200, 1500, 1800], "different observation times")
    for sample in run["samples"]:
        require(len(sample["people"]) == len(run["people"]), "incomplete sample")
        for row in sample["people"]:
            # All people in these three cases enter at the beginning.
            require(row is not None and len(row) == len(columns), "missing person or field")
            r = dict(zip(columns, row))
            address = sum(r[k + "_receipts"] for k in ("personal", "unit", "broadcast", "redirected"))
            quality = sum(r[k + "_receipts"] for k in ("clear", "partial", "garbled"))
            require(address == quality == r["addressed_receipts"] and r["order_receipts"] <= address,
                    "receipt subtotals disagree")
            require(r["track_length_m"] >= 0 and r["nearest_recorded_marker_m"] <=
                    r["distance_from_scenario_marker_m"], "inconsistent track")


def assemble():
    data = {}
    for key, (title, initial, seeds) in CASES.items():
        builds = {}
        data[title] = dict(initial=initial, builds=builds)
        expected = None
        for stage, ref in STAGES.items():
            packet = json.loads(gzip.decompress((HERE / stage / (key + ".json.gz")).read_bytes()))
            require(packet["case"] == key and packet["revision"] == revision(ref), "case or revision mismatch")
            planned = seeds + ([7, 8, 9] if stage == "settled" and title == "Brécourt" else [])
            require(packet["seeds"] == planned and len(packet["runs"]) == len(planned), "changed seed set")
            builds[ref] = {}
            for seed, run in zip(planned, packet["runs"]):
                review["check_run"](run, packet, packet["revision"], seed, packet["runs"][0])
                columns = packet["sample_columns"]
                check_samples(run, columns)
                config = (run["hash"], dict(review["options"](run), seed=None), columns,
                          [(p["id"], p["root"], p["unit"]) for p in run["people"]])
                if expected is None:
                    expected = config
                require(config == expected, "changed pack, experiment settings, fields or roster")
                builds[ref][seed] = [sample["people"] for sample in run["samples"]]
            data[title]["columns"] = columns
    return data


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    raw = json.dumps(assemble(), allow_nan=False, separators=(",", ":")).replace("<", r"\u003c")
    page = (HERE / "template.html").read_text().replace("/*PACKETS*/", raw)
    args.out.write_text(page)
