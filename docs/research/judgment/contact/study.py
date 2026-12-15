"""Reproduce the paired observations. Judgments live in reviews.json."""
import gzip
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
CASE = "1944/kommerscheidt-real"
PEOPLE = (168, 169, 170, 171, 178, 179, 180, 181)


def load(folder, name, build, case=CASE):
    book = json.loads((folder / name).read_bytes())
    raw = gzip.decompress((folder / (case + ".json.gz")).read_bytes())
    entry, = [c for c in book["cases"] if c["case"] == case]
    packet = json.loads(raw)
    if not (hashlib.sha256(raw).hexdigest() == entry["sha256"]
            and packet["case"] == case and packet["revision"] == book["revision"]
            and packet["revision"][:12] == build):
        raise ValueError(f"Check {folder} packet identity")
    return {r["options"]["seed"]: r for r in packet["runs"]}


def describe(run, person):
    samples = run["leader_samples"]
    if [s["t"] for s in samples] != list(range(60, 3601, 60)):
        raise ValueError("Missing minute samples")
    positions = [s["people"][person] for s in samples]
    # Keep an unavailable final position empty even if earlier marks exist.
    last = positions[-1] or {}
    updates = [p["mark_s"] for p in positions if p and "mark_s" in p]
    t = run["travel"][person]
    if t["start_s"] != 600:
        raise ValueError("Unmatched travel window")
    return [person, run["people"][person]["m50"], run["people"][person]["wounded"],
            (positions[9] or {}).get("mark_s"),
            round(t["path_m"], 1), round(t["displacement_m"], 1),
            max(updates, default=None), last.get("leader"), last.get("believed_gap_m"),
            last.get("actual_gap_m")]


def main():
    previous = load(HERE.parent / "motion/check", "manifest.json", "6c9db3a53eef")
    baseline = load(HERE / "before", "manifest.json", "3a5e091e7466")
    changed = load(HERE, "reviews.json", "631011282401")
    retest = load(HERE / "retest", "reviews.json", "e6fff70f17fd")
    for seed in (4, 10):
        a, b, c = baseline[seed], changed[seed], retest[seed]
        if any(a[k] != previous[seed][k] for k in a
               if k not in ("build", "chronology_sha256", "replay_sha256", "leader_samples", "leader_every_s")):
            raise ValueError("Sampling changed existing evidence")
        for k in ("options", "hash", "end_s", "travel_from_s", "leader_every_s"):
            if not a[k] == b[k] == c[k]:
                raise ValueError(f"Unmatched {k}")
        for i, (p, q, r) in enumerate(zip(a["people"], b["people"], c["people"], strict=True)):
            if p["id"] != i or any(not p[k] == q[k] == r[k] for k in ("id", "unit", "root", "entered")):
                raise ValueError(f"Different roster at {i}")
    for group, runs in (("before", baseline), ("first", changed), ("retest", retest)):
        for seed, run in runs.items():
            print(group, seed)
            print("person 50m_s wound_s mark_at_600_s path_m net_m latest_mark_s final_leader believed_m actual_m")
            for person in PEOPLE:
                print(*describe(run, person))

    print("Alternate terrain retest, six followers")
    for seed, run in retest.items():
        print("Seed", seed)
        for name, column in (("50 m at", 1), ("Position update at minute ten", 3),
                             ("Path", 4), ("Net", 5)):
            values = [describe(run, i)[column] for i in PEOPLE if i not in (171, 181)]
            known = [v for v in values if v is not None]
            print(name, (min(known), max(known)) if known else None, len(known), "observed")

    for case, seeds, people in (("1944/kommerscheidt", (5, 10), (125, 126)),
                                ("1944/la-fiere", (7, 10), (20, 62))):
        first = load(HERE, "reviews.json", "631011282401", case)
        second = load(HERE / "retest", "reviews.json", "e6fff70f17fd", case)
        print(case, "seed person start_s wound_s path_m width_m height_m net_m")
        for seed in seeds:
            a, b = first[seed], second[seed]
            if any(a[k] != b[k] for k in ("options", "hash", "end_s", "travel_from_s")):
                raise ValueError(f"Unmatched {case} {seed}")
            for person in people:
                for label, run in (("first", a), ("retest", b)):
                    t = run["travel"][person]
                    print(label, seed, person, t["start_s"], run["people"][person]["wounded"],
                          t["path_m"], t["width_m"], t["height_m"], t["displacement_m"])


if __name__ == "__main__":
    main()
