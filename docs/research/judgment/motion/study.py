"""Compare tick-level distances for matching people and observation windows."""
import argparse
import csv
import gzip
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
# The original examples and their window starts in seconds. Each has a second seed.
CASES = [("kommerscheidt", 5, 1800), ("kommerscheidt-real", 4, 600), ("la-fiere", 7, 300)]
FIELDS = ("path_m", "width_m", "height_m", "displacement_m")
ROUNDS = ("before", "review", "retest", "after")


def require(ok, message):
    if not ok:
        raise ValueError(message)


def packet(folder, build, name, seeds):
    case = "1944/" + name
    manifest = "manifest.json" if folder == HERE / "check" else "reviews.json"
    book = json.loads((folder / manifest).read_bytes())
    hashes = {c["case"]: c["sha256"] for c in book["cases"]}
    raw = gzip.decompress((folder / (case + ".json.gz")).read_bytes())
    require(hashlib.sha256(raw).hexdigest() == hashes[case], f"{case} packet changed")
    data = json.loads(raw)
    require(data["revision"] == book["revision"] and data["revision"][:12] == build
            and data["case"] == case, f"{case} wrong revision or scenario")
    require(data["seeds"] == [r["options"]["seed"] for r in data["runs"]]
            == seeds, f"{case} unexpected seeds")
    require(all(r["build"] == build for r in data["runs"]), f"{case} wrong build")
    return data


def rows():
    baselines = json.loads((HERE / "before" / "hashes.json").read_bytes())
    for name, original, start in CASES:
        seeds = [original, 10]
        review = packet(HERE, "33344c65b2c8", name, seeds)["runs"]
        retest = packet(HERE / "retest", "3eae244bc112", name, seeds)["runs"]
        after = packet(HERE / "check", "6c9db3a53eef", name, seeds)["runs"]
        for seed, mid, assessed, new in zip(seeds, review, retest, after, strict=True):
            src = HERE / "before" if seed == 10 else HERE.parent / "decisions" / "direct"
            key = f"{name}.{seed}"
            raw = gzip.decompress((src / (key + ".json.gz")).read_bytes())
            require(hashlib.sha256(raw).hexdigest() == baselines[key], f"{key} baseline changed")
            old = json.loads(raw)
            require(old["build"] == ("803eb1ccdae3" if seed == 10 else "80e92bab66b6"),
                    f"{key} unexpected baseline")
            require(old["options"]["scenario"] == name and old["pack"] == "1944"
                    and old["travel_from_s"] == start
                    and old["end_s"] == old["options"]["time_limit_s"]
                    and all(old[k] == mid[k] == assessed[k] == new[k] for k in
                            ("schema", "options", "hash", "pack", "travel_from_s", "end_s")),
                    f"{key} unmatched settings")
            runs = (old, mid, assessed, new)
            people = zip(*(r["people"] for r in runs), strict=True)
            tracks = zip(*(r["travel"] for r in runs), strict=True)
            for i, (group, paths) in enumerate(zip(people, tracks, strict=True)):
                require(all(p["id"] == i for p in group) and
                        all(len({p[k] for p in group}) == 1 for k in ("unit", "root", "entered")),
                        f"{key} roster mismatch at {i}")
                require(all(p and p["start_s"] == start and p["ticks"] == paths[0]["ticks"] > 0
                            for p in paths), f"{key} unequal exposure at {i}")
                yield dict(case=name, seed=seed, person=i, start_s=start, end_s=old["end_s"],
                           **{label + "_first_wound_s": p["wounded"]
                              for label, p in zip(ROUNDS, group, strict=True)},
                           **{label + "_" + k: p[k] for label, p in zip(ROUNDS, paths, strict=True)
                              for k in FIELDS})


def show(group, label):
    width, height, path = (f"{label}_{k}_m" for k in ("width", "height", "path"))
    local = [r for r in group if max(r[width], r[height]) <= 25]
    longest = sorted(local, key=lambda r: -r[path])[:3]
    wide = [r for r in group if max(r[width], r[height]) >= 100]
    print(label, len(local), "within 25 x 25 m", [(r["person"], r[path]) for r in longest],
          len(wide), "spanning at least 100 m")


def late_return(folder, build):
    """The reviewer found this shorter stretch in a five-minute replay summary."""
    data = packet(folder, build, "kommerscheidt", [5, 10])
    samples = [s for s in data["runs"][0]["samples"] if s["t"] > 3000]
    require([s["t"] for s in samples] == [3300, 3600], "unexpected replay intervals")
    length = data["sample_columns"].index("track_length_m")
    path = sum(s["people"][140][length] for s in samples)
    left, right, bottom, top = zip(*(s["extent"][140] for s in samples), strict=True)
    status = data["sample_columns"].index("status")
    print(build, f"{path:.1f} m in {max(right)-min(left):.1f} by {max(top)-min(bottom):.1f} m",
          [s["people"][140][status] for s in samples])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--csv", type=Path, help="write matched data for everyone")
    args = parser.parse_args()
    data = list(rows())
    if args.csv:
        with args.csv.open("w", newline="") as f:
            writer = csv.DictWriter(f, fieldnames=data[0].keys())
            writer.writeheader()
            writer.writerows(data)
    print(f"{len(data)} matched person windows")
    for scenario, first, _ in CASES:
        for number in (first, 10):
            print(scenario, number)
            selected = [r for r in data if r["case"] == scenario and r["seed"] == number]
            for phase in ROUNDS:
                show(selected, phase)
    print("Kommerscheidt seed 5, person 140, replay from 3000 to 3600 s")
    late_return(HERE / "retest", "3eae244bc112")
    late_return(HERE / "check", "6c9db3a53eef")
