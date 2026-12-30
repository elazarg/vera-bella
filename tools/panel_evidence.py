"""Build a self-contained scenario report from the full-precision validation log."""
import argparse
import json
import math
from pathlib import Path
import re
import sys

from panel_audit import check_contributions, contribution_value, require

TEMPLATE = Path(__file__).with_name("panel-evidence.html")


def check_quantile(band):
    # report::q uses the nearest sample, rounding half a rank upward. The
    # samples are appended in run order, even if the workers finish out of order.
    samples = band.pop("samples")
    p = band["quantile"]
    require(0 <= p <= 1 and all(math.isfinite(x) for x in samples), "invalid quantile statistic")

    def value(xs):
        return sorted(xs)[math.floor((len(xs) - 1) * p + 0.5)] if xs else None

    require(value(samples) == band["value"], "pooled quantile differs from its samples")
    offset = 0
    for row in band.get("evidence", {}).get("seeds", []):
        size = row["observations"]
        require(value(samples[offset:offset+size]) == row["value"],
                f"quantile differs from samples for seed {row['seed']}")
        offset += size


def read_experiments(text, parse_validate, source):
    """Keep batches separate, even for the same scenario, seed range or build."""
    blocks = re.split(r"(?m)(?=^== validation over )", text)
    require(len(blocks) > 1, f"{source}: expected rb validate --stats output")
    for block in blocks[1:]:
        header = re.match(r"== validation over (\d+) .*× (\d+) runs", block)
        require(header, f"{source}: malformed validation header")
        expected = int(header[1])
        parsed = parse_validate(block, keep_samples=True)
        require(len(parsed["scenarios"]) == expected, f"{source}: incomplete validation block")
        for name, record in parsed["scenarios"].items():
            if not record["bands"]:
                continue
            exp = record.get("experiment")
            require(exp and exp["seeds"], f"{name}: rerun validate with --stats and at least one run")
            require(exp["pack"] and exp["pack_hash"] and exp["build"], f"{name}: missing run identity")
            for key in (exp["options"]["time_limit_s"], exp["reference_limit_s"]):
                require(math.isfinite(key) and key >= 0, f"{name}: invalid time limit")
            for row in exp["seeds"]:
                require(math.isfinite(row["duration_s"]) and row["duration_s"] >= 0
                        and row["observation"] and row["outcome"], f"{name}: invalid run record")
            for band in record["bands"]:
                label = band["label"]
                require("fin" in band and math.isfinite(band["lo"]) and math.isfinite(band["hi"])
                        and band["lo"] <= band["hi"], f"{name}: incomplete statistic for {label}")
                rows = band.get("evidence", {}).get("seeds")
                if rows is not None:
                    check_contributions(band, rows)
                    for row in rows:
                        observed = row["status"] in ("observed", "used_end")
                        require((observed or row["status"] in ("missing_reference", "event_absent", "ineligible",
                                                               "missing_window", "zero_denominator", "no_observation"))
                                and observed == (row["value"] is not None),
                                f"{name}: inconsistent observation status for {label}")
                if band["fin"] == "quantile":
                    check_quantile(band)
                elif rows is None:
                    # Older releases and non-additive summaries can omit seed rows.
                    # Verify what is available without fabricating contributions.
                    sums = band.get("stat_sums")
                    require(sums and all(math.isfinite(x) for x in sums)
                            and len(sums) == (3 if band["fin"] == "means-ratio" else 2)
                            and contribution_value(band["fin"], sums) == band["value"],
                            f"{name}: inconsistent pooled statistic for {label}")
            # JavaScript cannot represent every u64 as a Number. Keep the
            # original decimal identifier in the display and the download.
            exp["options"]["seed0"] = str(exp["options"]["seed0"])
            for row in exp["seeds"]:
                row["seed"] = str(row["seed"])
            for band in record["bands"]:
                for row in band.get("evidence", {}).get("seeds", []):
                    row["seed"] = str(row["seed"])
            yield dict(scenario=name, source=source, experiment=exp, bands=record["bands"])


def document(batches):
    require(batches, "no measured scenario bands found in the supplied files")
    data = json.dumps(batches, ensure_ascii=True, allow_nan=False, separators=(",", ":"))
    # Labels and source notes are arbitrary pack text. Keep them inert inside
    # the script element, then assign them only with textContent.
    return TEMPLATE.read_text(encoding="utf-8").replace("__BATCHES__", data.replace("<", r"\u003c"))


def main(args, parse_validate):
    parser = argparse.ArgumentParser(prog="tools/panel evidence", description=__doc__)
    parser.add_argument("logs", nargs="+", help="rb validate --stats output files, or - for stdin")
    parser.add_argument("--out", required=True, type=Path, help="destination HTML file")
    opts = parser.parse_args(args)
    batches = []
    for path in opts.logs:
        require(path == "-" or Path(path).resolve() != opts.out.resolve(), "output would replace an input")
        text = sys.stdin.read() if path == "-" else Path(path).read_text(encoding="utf-8")
        batches.extend(read_experiments(text, parse_validate, Path(path).name))
    html = document(batches)
    opts.out.parent.mkdir(parents=True, exist_ok=True)
    opts.out.write_text(html, encoding="utf-8")
    print(f"{len(batches)} scenario batches · {opts.out}")
