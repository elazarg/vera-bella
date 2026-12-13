#!/usr/bin/env python3
"""Replay a pinned, offline workload comparison from archived queue records."""

import argparse
from collections import Counter, defaultdict
import hashlib
import io
import json
import math
import os
from pathlib import Path
import re
import statistics
import subprocess
import tarfile
import tomllib

REPO = Path(__file__).resolve().parents[4]
REV = "c7f12704ce1eebe841caf924be6288a234304422"
PANEL_SHA256 = "2e3f9a1040405707bee12257ac022b256c30548e49966286b8df12e6e2ebc6b6"
FAMILIES_REV = "77e4a4d1c8bb73f5bb029358c5cad768733c370b"
SHRINKAGE = 4


# The private queue records the original commit IDs. Pin their digests to
# the corresponding public revisions so the source checks survive redaction.
QUEUE_SOURCES = {
    "c7f1270": "4e948cda706b4d011c368ff2e1ba9c9579a77f0b597053ff24a5362876610768",
    "d21d277": "6df119b7ea9a95937e0d3437b8838c7e373d1083bf61c763781134a788101c96",
    "baf6484": "dccc6ff0bcf09280b1d760ffc8f134351542e1063a237631d5e1e8294034f493",
}


def matches_source(job, revision):
    return hashlib.sha256(job["source"]["sha"].encode()).hexdigest() == QUEUE_SOURCES[revision[:7]]


def require(condition, message):
    if not condition:
        raise ValueError(message)


def git(*args):
    return subprocess.check_output(["git", "-C", str(REPO), *args])


def pack_files(rev, pack):
    prefix = f"data/eras/{pack}/"
    tar = git("archive", rev, prefix)
    with tarfile.open(fileobj=io.BytesIO(tar)) as archive:
        return {m.name.removeprefix(prefix): archive.extractfile(m).read()
                for m in archive if m.isfile() and m.name.endswith(".toml") and "/drafts/" not in m.name}


def pack_hash(files):
    h = 0xCBF29CE484222325
    for name, raw in sorted(files.items()):
        for byte in name.encode() + b"\0" + len(raw).to_bytes(8, "little") + raw:
            h = ((h ^ byte) * 0x100000001B3) & ((1 << 64) - 1)
    return f"{h:016x}"


def differences(a, b):
    return {k for k in a.keys() | b.keys() if a.get(k) != b.get(k)}


def source_delta(rev):
    return set(git("diff", "--name-only", REV, rev, "--", "crates/core", "crates/data", "crates/sim")
               .decode().splitlines())


def load_job(jobs, job_id):
    with (jobs / str(job_id) / "job.json").open() as f:
        return json.load(f)


def archived_counts(jobs, job_id, pack, files, source_rev, counts_source):
    job = load_job(jobs, job_id)
    require(job["exit"] == 0 and job["source"]["type"] == "rev", f"unmatched roster evidence {job_id}")
    require(matches_source(job, source_rev), f"roster revision mismatch {job_id}")
    stdout = (jobs / str(job_id) / "stdout").read_text()
    require(re.search(fr"^check-pack {pack} .*hash {pack_hash(files)} · {len(files)} files$", stdout, re.M),
            f"roster archive hash mismatch {job_id}")
    row = re.search(r"^  ok +scenarios: \d+ built \(men: (.*)\)$", stdout, re.M)
    require(row, f"missing setup-only counts {job_id}")
    return {name: (int(count), counts_source) for name, count in re.findall(r"([^ ,]+) (\d+)", row[1])}


def roster_counts(jobs, saved_packs):
    rosters = {}
    for pack, job_id in [("1916", 3313), ("napoleonic", 3314)]:
        src = saved_packs / pack
        files = {p.relative_to(src).as_posix(): p.read_bytes()
                 for p in src.rglob("*.toml") if "drafts" not in p.relative_to(src).parts}
        require(differences(files, pack_files(REV, pack)) == {"validation.toml", f"scenarios/test-{pack}.toml"},
                f"selected {pack} input mismatch")
        require(source_delta("d21d277") == {"crates/sim/src/kernel/platform.rs"},
                "constructor code differs from reviewed sibling revision")
        rosters[pack] = archived_counts(jobs, job_id, pack, files, "d21d277", f"check-pack {job_id}")

    # The archived job used the 1944 pack as published at 28f4a42,
    # with the roster code of its base revision baf6484.
    archived = pack_files("28f4a42", "1944")
    committed = pack_files(REV, "1944")
    allowed = {"doctrine/us.toml", "platforms.toml", "scenarios/kommerscheidt-real.toml",
               "scenarios/lanzerath-real.toml", "terrain/kommerscheidt.toml", "terrain/lanzerath.toml",
               "validation.toml"}
    require(differences(archived, committed) == allowed, "1944 input differs beyond reviewed scope")
    require(all(name not in committed for name in allowed if name.startswith(("scenarios/", "terrain/"))),
            "1944 fixture edits are not limited to added variants")
    def seats(files):
        return {p["name"]: len(p["slots"])
                for p in tomllib.loads(files["platforms.toml"].decode())["platform"]}
    require(seats(archived) == seats(committed), "1944 platform seat counts changed")
    require(source_delta("baf6484") == {"crates/core/src/belief.rs", "crates/core/src/c2.rs",
                                       "crates/data/src/formed.rs"}, "1944 roster code mismatch")
    rosters["1944"] = archived_counts(jobs, 3847, "1944", archived, "baf6484", "check-pack 3847")

    committed = pack_files(REV, "1973")
    source = tomllib.loads(committed["scenarios/valley-of-tears.toml"].decode())
    require(len(source["force"]) == 1 and set(source["force"][0]) ==
            {"label", "side", "name", "echelon", "at", "facing", "order", "man"}, "unsupported force shape")
    require(len(source["platform"]) == 88, "platform roster changed")
    counts = seats(committed)
    passengers = sum(0 if p.get("target") else min(p.get("crew", counts[p["type"]]), counts[p["type"]])
                     for p in source["platform"])
    rosters["1973"] = {"valley-of-tears": (len(source["force"][0]["man"]) + passengers, "committed roster")}
    return rosters


def analysis_rows(jobs, saved_packs):
    path = REPO / "docs/panel/baseline-c7f1270.json"
    raw = path.read_bytes()
    require(hashlib.sha256(raw).hexdigest() == PANEL_SHA256, "the saved panel has changed")
    panel = json.loads(raw)
    require(panel["rev"] == REV and panel["with"] is None and panel["limit"] is None, "unexpected panel source")
    registry = tomllib.loads(git("show", f"{FAMILIES_REV}:docs/panel/families.toml").decode())["family"]
    families = {case: family for family, record in registry.items() for case in record["members"]}
    families.update({"1944/relay": "relay-drills", "1944/relay2": "relay-drills",
                     "1944/hedgerow": "hedgerow-approach-march", "1944/approach": "hedgerow-approach-march",
                     "1944/march": "hedgerow-approach-march", "1944/meeting": "crest-fixtures",
                     "1944/counterattack": "crest-fixtures"})
    counts = roster_counts(jobs, saved_packs)
    rows = []
    seen = set()
    # Compare private queue aliases only in memory. The pinned panel uses a
    # pseudonym and every timing in this study must come from one worker.
    workers = set()
    for s in panel["scenarios"]:
        pack, scenario, jid = (s[k] for k in ("pack", "scenario", "job"))
        require(jid not in seen, f"duplicate job {jid}")
        seen.add(jid)
        j = load_job(jobs, jid)
        require(j["state"] == "done" and j["exit"] == 0 and not j.get("cached")
                and not s["cached"] and matches_source(j, REV) and j["source"]["type"] == "rev",
                f"job source or completion mismatch {jid}")
        args = ["validate", "--era", pack, "--only", scenario, "--runs", "4", "--seed0", "1"]
        workers.add(j.get("remote"))
        require(j["args"] == args and s["runs"] == 4 and j["cpus_remote"] == 4 and not j["exclusive"]
                and j.get("remote") and len(workers) == 1 and s["remote"] == "worker-2" and j["wall"] == s["wall_s"] > 0,
                f"worker, job options or wall time mismatch {jid}")
        n, evidence = counts[pack][scenario]
        require(type(n) is int and n > 0, f"missing roster {pack}/{scenario}")
        key = f"{pack}/{scenario}"
        rows.append(dict(job=jid, case=key, family=families.get(key, key), pack=pack,
                         people=n, roster_evidence=evidence, wall_s=j["wall"]))
    return rows


def regress(x, y):
    mx, my = statistics.mean(x), statistics.mean(y)
    sumsq = sum((v - mx) ** 2 for v in x)
    slope = sum((v - mx) * (w - my) for v, w in zip(x, y)) / sumsq if sumsq else 0
    return my - slope * mx, slope


def compare(rows, group):
    groups = sorted({r[group] for r in rows})
    scored = []
    for key in groups:
        train = [r for r in rows if r[group] != key]
        test = [r for r in rows if r[group] == key]
        x = [math.log(r["people"]) for r in train]
        y = [math.log(r["wall_s"]) for r in train]
        const = statistics.mean(y)
        intercept, slope = regress(x, y)
        offsets = defaultdict(list)
        for row, a, b in zip(train, x, y):
            offsets[row["pack"]].append(b - intercept - slope*a)
        for row in test:
            roster = intercept + slope * math.log(row["people"])
            residuals = offsets[row["pack"]]
            predicted = [const, roster, roster + sum(residuals) / (len(residuals) + SHRINKAGE)]
            truth = math.log(row["wall_s"])
            scored.append({"job": row["job"], "fold": key,
                           "roster_outside_train_range": not min(x) <= math.log(row["people"]) <= max(x),
                           "error": [abs(v-truth) for v in predicted]})
    folds = {}
    for key in groups:
        errors = [r["error"] for r in scored if r["fold"] == key]
        folds[key] = [statistics.mean(column) for column in zip(*errors)]
    return dict(fold_count=len(groups), fold_errors=folds, rows=scored,
                row_mean_absolute_log_error=[statistics.mean(c) for c in zip(*(r["error"] for r in scored))],
                fold_mean_absolute_log_error=[statistics.mean(c) for c in zip(*folds.values())])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jobs", type=Path, default=Path(os.environ.get("RBQ_HOME", Path.home()/".cache/rbq"))/"jobs")
    parser.add_argument("--saved-packs", type=Path, default=Path.home()/".cache/rb-agents/K1/packs")
    args = parser.parse_args()
    try:
        rows = analysis_rows(args.jobs, args.saved_packs)
        require(len(rows) == 28, "panel job count mismatch")
        result = {key: compare(rows, key) for key in ("family", "pack")}
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        parser.exit(2, f"no elapsed-time prediction: {error}\n")
    print(json.dumps(dict(panel_rev=REV, panel_sha256=PANEL_SHA256, registry_rev=FAMILIES_REV,
                          target="archived elapsed seconds on one remote worker", cpu_prediction=False,
                          sample_size=len(rows), families=len({r["family"] for r in rows}),
                          packs=dict(Counter(r["pack"] for r in rows)),
                          models=["constant", "log_roster", "log_roster_plus_shrunken_pack_residual"],
                          records=rows, comparisons=result), indent=2))


if __name__ == "__main__":
    main()
