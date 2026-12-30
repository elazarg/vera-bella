#!/usr/bin/env python3
"""Compare the recorded destinations of person 62 at La Fière, with one clock per seed."""
import argparse
import csv
import gzip
from itertools import pairwise
import json
import math
from pathlib import Path
import runpy
import sys

HERE = Path(__file__).resolve().parent
TOOLS = HERE.parents[3] / "tools"
sys.path.insert(0, str(TOOLS))
review = runpy.run_path(str(TOOLS / "battle-review"))
from panel_audit import digest, require  # noqa: E402

SEEDS = (7, 10, 11, 12, 13, 14, 15, 16)
START, END = 300, 1800
WHO = 62
CORNERS = [(680, 430), (680, 445), (720, 445), (720, 430)]


def inside(point):
    return point is not None and 680 < point[0] < 720 and 430 < point[1] < 445


def collect(folder, seed):
    """Keep the two observers' measurements and the identity of both raw files."""
    name = f"la-fiere.{seed}.json"
    raw = (folder / name).read_bytes()
    recording = (folder / ("replay-" + name)).read_bytes()
    run, data = json.loads(raw), json.loads(recording)
    meta = data["meta"]
    require(meta["seed"] == run["options"]["seed"] == seed and
            meta["pack"] == run["pack"] == "1944" and meta["pack_hash"] == run["hash"] and
            meta["scenario"] == run["options"]["scenario"] == "la-fiere" and
            meta["options"] == run["options"] and meta["build"] == run["build"] and
            data["duration"] == run["end_s"] == END and
            data["outcome"] == run["end"] == "TimeLimit" and
            data["stop"] == run["stop"] and run["stop"]["at_limit"] and
            run["travel_from_s"] == START and run["leader_every_s"] == 60,
            f"seed {seed} has a different run or window")
    require([p["id"] for p in run["people"]] == list(range(len(run["people"]))) and
            run["people"][WHO]["unit"] == "507th group" and run["motion"]["person"] == WHO,
            f"seed {seed} has a different roster")
    walls = data["terrain"]["walls"]
    for a, b in pairwise(CORNERS + [CORNERS[0]]):
        require(any({tuple(w[:2]), tuple(w[2:4])} == {a, b} and w[4:] == ["Stone", 7, .7] for w in walls),
                f"seed {seed} lacks an intact manor wall")
    require(not any(e[1] == "wall" for e in data["events2"]), f"check wall damage in seed {seed}")
    review["check_leaders"](run, name)
    review["check_motion"](run, name)
    return dict(build=run["build"], pack_hash=run["hash"], options=run["options"],
                chronology_sha256=digest(raw), replay_sha256=digest(recording),
                motion=run["motion"], travel=run["travel"][WHO],
                driver=[[s["t"], s["people"][165]] for s in run["leader_samples"]])


def measure(record):
    """Use the state at the end of each tick when attributing a movement."""
    seed = record["options"]["seed"]
    trace, travel = record["motion"], record["travel"]
    require(trace["person"] == WHO and travel["start_s"] == START and travel["ticks"] == 15000,
            f"seed {seed} has a different observer or tick count")
    review["check_motion"](dict(motion=trace, people=range(WHO+1), end_s=END), str(seed))
    samples = trace["samples"]
    start = max(i for i, row in enumerate(samples) if row["t"] <= START)
    # A missing change between the previous boundary and 300 s means the state persisted.
    rows = [dict(samples[start], t=START), *samples[start+1:]]
    require(all(r["present"] and r["platform"] is None and not inside(r["pos"]) for r in rows),
            f"seed {seed} needs a different movement analysis")
    total = towards = 0.
    goals = cover = moves = 0
    for a, b in pairwise(rows):
        dist = math.dist(a["pos"], b["pos"])
        total += dist
        moves += dist > 0
        if inside(b["goal"]):
            towards += dist
            if a["goal"] != b["goal"]:
                goals += 1
                cover += "cover" in b["reason"]
    # Coordinates round to micrometres. A step has two rounded ends.
    require(abs(total - travel["path_m"]) <= .000501 + moves * 1.5e-6 and
            abs(math.dist(rows[0]["pos"], rows[-1]["pos"]) - travel["displacement_m"]) < .000503,
            f"seed {seed} differs from --travel-from")
    summary = dict(seed=seed, path_m=travel["path_m"], displacement_m=travel["displacement_m"],
                   inside_goals=goals, inside_cover=cover, m_with_inside_goal=round(towards, 3),
                   casualty_at_stop=rows[-1]["casualty"], orders=len({r["order"] for r in rows if r["order"]}))
    return summary, rows


def compare(before, after):
    require(all([r["options"]["seed"] for r in group] == list(SEEDS) and
                len({r["build"] for r in group}) == 1 for group in (before, after)),
            "expected eight seeds from one build per series")
    reference = before[0]
    require(before[0]["build"] == after[0]["build"], "different builds")
    for group, switch in ((before, ""), (after, "AVOID_SEALED_COVER")):
        for r in group:
            options = dict(r["options"], seed=0)
            require(options.pop("doctrine_on", "") == switch and not options.pop("doctrine_off", ""),
                    "unexpected doctrine switches")
            require(options == dict(reference["options"], seed=0) and
                    r["pack_hash"] == reference["pack_hash"], "different pack or options")
    table, views = [], []
    for old, new in zip(before, after):
        pair = []
        for label, record in (("before", old), ("after", new)):
            summary, rows = measure(record)
            table.append(dict(series=label, **summary))
            pair.append(dict(summary=summary, samples=rows))
        views.append(pair)
    return table, views


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--runs", nargs=2, type=Path, metavar=("BEFORE", "AFTER"),
                   help="directories with chronologies and replays, in place of the archived excerpts")
    p.add_argument("--out", type=Path, required=True, help="folder for the chart and paired measurements")
    args = p.parse_args()
    archives = ("before.json.gz", "after.json.gz")
    if args.runs:
        groups = [[collect(folder, seed) for seed in SEEDS] for folder in args.runs]
    else:
        groups = [json.loads(gzip.decompress((HERE / name).read_bytes())) for name in archives]
    table, views = compare(*groups)
    args.out.mkdir(parents=True, exist_ok=True)
    if args.runs:
        for name, runs in zip(archives, groups):
            data = json.dumps(runs, ensure_ascii=False, separators=(",", ":"), allow_nan=False)
            (args.out / name).write_bytes(gzip.compress(data.encode(), mtime=0))
    with (args.out / "positions.csv").open("w", encoding="utf-8", newline="") as out:
        writer = csv.DictWriter(out, table[0].keys(), lineterminator="\n")
        writer.writeheader()
        writer.writerows(table)
    source = (HERE / "chart.html").read_text(encoding="utf-8")
    payload = json.dumps(views, ensure_ascii=False, separators=(",", ":"), allow_nan=False)
    (args.out / "index.html").write_text(source.replace("/*DATA*/[]", payload.replace("<", r"\u003c")), encoding="utf-8")
    print(f"Checked {len(table)} traces. Open {args.out / 'index.html'}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError) as e:
        sys.exit(f"La Fière: {e}")
